//! Bounded, single-surface A2UI reducer. No external catalog lookups.
use super::data;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub(super) fn string(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
pub(super) fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
const MAX_TITLE: usize = 60;
pub(super) const MAX_EXPANDED: usize = 256;
const MAX_ACTION_BYTES: usize = 131_072;

pub(super) fn take_expanded(left: &mut usize, count: usize) -> Result<(), String> {
    *left = left
        .checked_sub(count)
        .ok_or_else(|| format!("expanded surface exceeds {MAX_EXPANDED} nodes"))?;
    Ok(())
}

fn charge_json_value(v: &Value, left: &mut usize) -> Option<()> {
    match v {
        Value::Null => *left = left.checked_sub(4)?,
        Value::Bool(b) => *left = left.checked_sub(if *b { 4 } else { 5 })?,
        Value::Number(n) => *left = left.checked_sub(n.to_string().len())?,
        Value::String(s) => *left = left.checked_sub(2 + s.len())?,
        Value::Array(a) => {
            *left = left.checked_sub(2 + a.len().saturating_sub(1))?;
            for item in a {
                charge_json_value(item, left)?;
            }
        }
        Value::Object(m) => {
            *left = left.checked_sub(2 + m.len().saturating_sub(1))?;
            for (k, val) in m {
                *left = left.checked_sub(k.len() + 3)?;
                charge_json_value(val, left)?;
            }
        }
    }
    Some(())
}

// Treat invisible separators and direction controls like whitespace. Apply
// the same rule to validation, displayed text, accessibility and callbacks.
fn caption_space(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(c as u32,
            0xad | 0x34f | 0x61c | 0x115f | 0x1160 | 0x17b4..=0x17b5 | 0x180b..=0x180f |
            0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0x2800 | 0x3164 |
            0xfe00..=0xfe0f | 0xfeff | 0xffa0 | 0xe0000..=0xe007f | 0xe0100..=0xe01ef)
}

fn caption(title: &str) -> String {
    title
        .split(caption_space)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn identifier(v: &Value) -> Result<&str, String> {
    let s = string(v);
    if s.trim().is_empty() || s.len() > 128 {
        return Err("expected an identifier of 1–128 bytes".into());
    }
    Ok(s)
}

fn segments(path: &str) -> impl Iterator<Item = String> + '_ {
    path.trim()
        .split('/')
        .filter(|s| !s.is_empty())
        .take(25)
        .map(|s| s.replace("~1", "/").replace("~0", "~"))
}

fn set(root: &mut Value, path: &str, value: Value) {
    let mut it = segments(path).peekable();
    let mut at = root;
    while let Some(key) = it.next() {
        if let Value::Array(a) = at {
            let Some(i) = key.parse::<usize>().ok().filter(|i| *i < a.len()) else {
                return;
            };
            if it.peek().is_none() && value.is_null() {
                a.remove(i);
                return;
            }
            at = &mut a[i];
        } else {
            if !at.is_object() {
                *at = json!({});
            }
            if it.peek().is_none() && value.is_null() {
                at.as_object_mut().unwrap().remove(&key);
                return;
            }
            at = &mut at[key];
        }
    }
    *at = if value.is_null() { json!({}) } else { value };
}

// Container depth starts at one for an envelope. A batch array does
// not consume depth. Inspect ignored directives before discarding them.
fn shape(v: &Value, depth: usize) -> Result<(), String> {
    if (v.is_object() || v.is_array()) && depth > 24 {
        return Err("JSON nesting exceeds depth limit 24".into());
    }
    if let Some(path) = v["@path"].as_str()
        && segments(path).count() > 24
    {
        return Err("binding path exceeds depth 24".into());
    }
    if let Some(fields) = v.as_object() {
        for child in fields.values() {
            shape(child, depth + 1)?
        }
    }
    for child in list(v) {
        shape(child, depth + 1)?
    }
    Ok(())
}

fn inspect(v: &mut Value, ignored: &mut Vec<String>) -> Result<(), String> {
    match v {
        Value::Array(a) => {
            for c in a {
                inspect(c, ignored)?
            }
        }
        Value::Object(o) => {
            if let Some(name) = o.get("@call") {
                ignored.push(format!("call:{}", string(name)))
            }
            if let Some(call) = o.remove("functionCall") {
                ignored.push(format!("functionCall:{}", string(&call["@call"])))
            }
            if o.remove("@checks").is_some() {
                ignored.push("directive:@checks".into())
            }
            for c in o.values_mut() {
                inspect(c, ignored)?
            }
        }
        _ => (),
    }
    Ok(())
}

/// A parsed surface. Its lifetime is controlled by its owner.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Surface {
    pub(super) id: String,
    pub(super) components: HashMap<String, Value>,
    model: Value,
    local: HashMap<String, Value>,
    // Only the field that emitted the text edit can quote that text.
    edited_text: HashMap<Vec<String>, (String, Value)>,
    pub(super) filters: HashMap<String, String>,
    ignored: Vec<String>,
    deleted: bool,
}

impl Surface {
    /// Fold one envelope, an array, or a sequence of JSON messages.
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.len() > 32768 {
            return Err("messages exceed 32768 byte limit".into());
        }
        let mut s = Self::default();
        let mut count = 0;
        let mut total = 0;
        let mut report = false;
        let mut created = false;
        let mut wire_bytes = 0;
        for next in serde_json::Deserializer::from_str(raw).into_iter::<Value>() {
            let mut batch = next.map_err(|_| "invalid JSON")?;
            let envs = match &mut batch {
                Value::Array(v) => v.as_mut_slice(),
                v => std::slice::from_mut(v),
            };
            for env in envs {
                shape(env, 1)?;
                // Escaped strings share the encoded output budget with the host.
                let compact = env.to_string();
                wire_bytes += compact.len()
                    + compact
                        .chars()
                        .filter(|c| matches!(c, '<' | '>' | '&'))
                        .count()
                        * 5;
                if wire_bytes > 65536 {
                    return Err("encoded messages exceed 65536 bytes".into());
                }
                count += 1;
                if report {
                    return Err("expected one data message".into());
                }
                if count > 16 {
                    return Err("at most 16 messages allowed".into());
                }
                let o = env.as_object_mut().ok_or("expected a message object")?;
                if o.len() != 2 || o.remove("version") != Some(json!("1.0")) {
                    return Err("expected version 1.0 and one command".into());
                }
                let (kind, b) = o.iter_mut().next().unwrap();
                if matches!(
                    kind.as_str(),
                    "callRendererFunction" | "agentFunctionResponse"
                ) {
                    s.ignored.push(format!("envelope:{kind}"));
                    continue;
                }
                if let Some(catalog) = b.get("catalogId") {
                    match catalog.as_str() {
                        Some(data::BASIC | "basic") => (),
                        Some(data::CATALOG) if count == 1 && kind == "createSurface" => {
                            data::validate(b)?;
                            report = true;
                        }
                        _ => return Err("unsupported catalog or invalid stream".into()),
                    }
                }
                inspect(b, &mut s.ignored)?;
                let id = identifier(&b["surfaceId"])?;
                if !s.id.is_empty() && id != s.id {
                    return Err("expected a single surface".into());
                }
                s.id = id.to_owned();
                match kind.as_str() {
                    "deleteSurface" => {
                        s.deleted = true;
                        s.components.clear();
                        s.model = Value::Null;
                        continue;
                    }
                    "createSurface" => {
                        created = true;
                        s.components.clear();
                        s.model = b.get("dataModel").cloned().unwrap_or_else(|| json!({}));
                        if !s.model.is_object() {
                            return Err("dataModel must be an object".into());
                        }
                    }
                    "updateDataModel" => {
                        let path = match b.get("path") {
                            Some(p) => p.as_str().ok_or("expected path string")?,
                            None => "/",
                        };
                        if segments(path).count() > 24 {
                            return Err("path exceeds depth 24".into());
                        }
                        set(
                            &mut s.model,
                            path,
                            b.get("value").ok_or("missing value")?.clone(),
                        );
                        continue;
                    }
                    "updateComponents" => {}
                    _ => return Err("unknown message".into()),
                }
                s.deleted = false;
                if kind == "createSurface" && b.get("components").is_none() {
                    continue;
                }
                let comps = list(&b["components"]);
                total += comps.len();
                if comps.is_empty() || total > 64 {
                    return Err("expected 1–64 components".into());
                }
                for c in comps {
                    let key = identifier(&c["id"])?;
                    match identifier(&c["component"])? {
                        "Table" | "Chart" if !report => return Err("data catalog required".into()),
                        "TextField"
                            if c.get("variant").is_some()
                                && !matches!(
                                    string(&c["variant"]),
                                    "shortText" | "longText" | "number" | "obscured"
                                ) =>
                        {
                            return Err("unsupported TextField variant".into());
                        }
                        "Surface" => return Err("invalid component type".into()),
                        "TextField" if c["variant"] == "obscured" => {
                            return Err("obscured fields are not supported".into());
                        }
                        "ChoicePicker" => {
                            let options = list(&c["options"]);
                            if options.len() > 64 {
                                return Err("at most 64 options".into());
                            }
                            let mut keys = HashSet::new();
                            for option in options {
                                let value = string(&option["value"]);
                                if value.is_empty() || !keys.insert(value) {
                                    return Err(
                                        "choice values must be unique nonempty strings".into()
                                    );
                                }
                            }
                        }
                        _ => (),
                    }
                    s.components.insert(key.to_string(), c.clone());
                }
                s.validate_tree()?;
            }
        }
        if s.id.is_empty() {
            return Err("missing surface".into());
        }
        if created {
            for c in s.components.values().filter(|c| c["component"] == "Button") {
                let Some(title) = s
                    .components
                    .get(string(&c["child"]))
                    .filter(|t| t["component"] == "Text")
                    .and_then(|t| s.resolve(&t["text"]).as_str())
                    .map(caption)
                    .filter(|v| !v.is_empty())
                else {
                    return Err("a button needs a Text child with a visible label".into());
                };
                if title.chars().count() > MAX_TITLE {
                    return Err("a button title must be at most 60 characters".into());
                }
            }
        }
        Ok(s)
    }

    // Normal streams cost one parse. If a historical update would break the
    // surface, replay complete calls, skipping each bad call as one unit.
    pub(super) fn for_display(
        raw: &str,
        batches: Option<&str>,
    ) -> Result<(Self, Option<String>), String> {
        let error = match Self::parse(raw) {
            Ok(s) => return Ok((s, None)),
            Err(e) => e,
        };
        let Some(sizes) = batches.filter(|b| b.len() <= 48 && raw.len() <= 32768) else {
            return Err(error);
        };
        let Ok(messages) = serde_json::from_str::<Vec<Value>>(raw) else {
            return Err(error);
        };
        if messages.len() > 16 {
            return Err(error);
        }
        let mut accepted = Vec::new();
        let mut current = None;
        let mut offset = 0;
        let mut reason = None;
        for part in sizes.split(',') {
            let Ok(n) = part.parse::<usize>() else {
                return Err(error);
            };
            if n == 0 || n > messages.len() - offset {
                return Err(error);
            }
            let before = accepted.len();
            accepted.extend_from_slice(&messages[offset..offset + n]);
            offset += n;
            let candidate = serde_json::to_string(&accepted).map_err(|_| error.clone())?;
            match Self::parse(&candidate) {
                Ok(next) => current = Some(next),
                Err(e) if current.is_some() => {
                    reason = Some(e);
                    accepted.truncate(before);
                }
                Err(_) => return Err(error),
            }
        }
        if offset != messages.len() {
            return Err(error);
        }
        current.map(|state| (state, reason)).ok_or(error)
    }

    // Count expanded nodes, including repeated and undefined references.
    fn validate_tree(&self) -> Result<(), String> {
        fn visit<'a>(
            s: &'a Surface,
            key: &'a str,
            stack: &mut HashSet<&'a str>,
            left: &mut usize,
        ) -> Result<(), String> {
            if !stack.insert(key) {
                return Err("component cycle detected".into());
            }
            if stack.len() > 16 {
                return Err("component depth exceeds 16".into());
            }
            // Charge each expanded slot before component lookup so repeated
            // missing references cannot bypass the node budget.
            take_expanded(left, 1)?;
            let Some(c) = s.components.get(key) else {
                stack.remove(key);
                return Ok(());
            };
            take_expanded(left, list(&c["options"]).len())?;
            for id in [
                &c["child"],
                &c["trigger"],
                &c["content"],
                &c["children"]["componentId"],
            ]
            .into_iter()
            .chain(list(&c["children"]))
            .chain(list(&c["tabs"]).iter().map(|v| &v["child"]))
            {
                if let Some(id) = id.as_str() {
                    visit(s, id, stack, left)?
                }
            }
            stack.remove(key);
            Ok(())
        }
        for id in self.components.keys() {
            let mut left = MAX_EXPANDED;
            visit(self, id, &mut HashSet::new(), &mut left)?
        }
        Ok(())
    }

    /// Whether content can be drawn yet.
    pub fn has_root(&self) -> bool {
        self.components.contains_key("root")
    }
    /// True when the last command removed this surface.
    pub fn deleted(&self) -> bool {
        self.deleted
    }
    /// Unsupported functions and directives encountered.
    pub fn ignored(&self) -> &[String] {
        &self.ignored
    }

    fn resolve<'a>(&'a self, v: &'a Value) -> &'a Value {
        if v.get("@call").is_some() {
            return &Value::Null;
        }
        let Some(path) = v["@path"].as_str() else {
            return v;
        };
        let mut cur = &self.model;
        for seg in segments(path) {
            cur = if cur.is_array() {
                seg.parse::<usize>()
                    .ok()
                    .and_then(|i| cur.get(i))
                    .unwrap_or(&Value::Null)
            } else {
                &cur[seg]
            };
        }
        cur
    }
    pub(super) fn display(&self, v: &Value) -> String {
        match self.resolve(v) {
            Value::Null => String::new(),
            Value::String(t) => t.clone(),
            other => other.to_string(),
        }
    }
    /// Resolve a string property against the current data model.
    pub fn text(&self, id: &str, property: &str) -> String {
        self.components
            .get(id)
            .map(|c| self.display(&c[property]))
            .unwrap_or_default()
    }
    pub(super) fn value(&self, id: &str) -> &Value {
        self.local
            .get(id)
            .unwrap_or_else(|| self.resolve(&self.components[id]["value"]))
    }
    pub(super) fn binding(&self, id: &str) -> Option<Vec<String>> {
        self.components.get(id)?["value"]["@path"]
            .as_str()
            .map(|path| segments(path).collect())
    }
    // Use the same rendered controls for restoring edits and composing replies.
    pub(super) fn visible_controls(&self) -> Vec<&str> {
        fn visit<'a>(s: &'a Surface, id: &'a str, fields: &mut Vec<&'a str>) {
            let Some(c) = s.components.get(id) else {
                return;
            };
            match string(&c["component"]) {
                "Card" => visit(s, string(&c["child"]), fields),
                "Column" | "Row" => {
                    for child in list(&c["children"]).iter().filter_map(Value::as_str) {
                        visit(s, child, fields);
                    }
                }
                "TextField" | "CheckBox" | "ChoicePicker"
                    if c["value"].get("@call").is_none() && !fields.contains(&id) =>
                {
                    fields.push(id)
                }
                _ => (),
            }
        }
        let mut fields = Vec::new();
        visit(self, "root", &mut fields);
        fields
    }
    /// Apply a local control edit without emitting an event.
    pub fn edit(&mut self, id: &str, value: Value) {
        let Some(c) = self.components.get(id) else {
            return;
        };
        if let Some(path) = c["value"]["@path"].as_str() {
            let binding = segments(path).collect::<Vec<_>>();
            if c["component"] == "TextField" {
                self.edited_text.insert(binding, (id.into(), value.clone()));
            } else {
                self.edited_text.remove(&binding);
            }
            set(&mut self.model, path, value)
        } else {
            self.local.insert(id.into(), value);
        }
    }

    fn option_label(&self, binding: &Value, v: &Value, budget: &mut usize) -> Option<Value> {
        if let Value::Array(a) = v {
            *budget = budget.checked_sub(2 + a.len().saturating_sub(1))?;
            let mut out = Vec::with_capacity(a.len().min(64));
            for x in a {
                out.push(self.option_label(binding, x, budget)?);
            }
            return Some(Value::Array(out));
        }
        if v.is_string() {
            for c in self
                .components
                .values()
                .filter(|c| c["component"] == "ChoicePicker" && c["value"] == *binding)
            {
                for opt in list(&c["options"]) {
                    // Match the picker UI: only resolved nonblank string labels apply.
                    if opt["value"] == *v
                        && let Some(title) = self.choice_title(opt)
                    {
                        *budget = budget.checked_sub(2 + title.len())?;
                        return Some(json!(title));
                    }
                }
            }
        }
        charge_json_value(v, budget)?;
        Some(v.clone())
    }
    pub(super) fn checked(&self, id: &str) -> bool {
        match self.value(id) {
            Value::Bool(b) => *b,
            Value::String(v) => v.eq_ignore_ascii_case("true"),
            Value::Number(n) => n.as_f64() != Some(0.0),
            v => v["valid"] == true,
        }
    }

    pub(super) fn selected(&self, id: &str) -> Vec<&str> {
        let v = self.value(id);
        if let Some(t) = v.as_str() {
            return vec![t];
        }
        let mut selected: Vec<_> = list(v).iter().filter_map(Value::as_str).collect();
        if self.components[id]["variant"] != "multipleSelection" {
            selected.truncate(1);
        }
        selected
    }

    pub(super) fn matches_filter(&self, id: &str, name: &str) -> bool {
        self.filters
            .get(id)
            .is_none_or(|q| q.is_empty() || name.to_lowercase().contains(&q.to_lowercase()))
    }

    pub(super) fn choice_title<'a>(&'a self, opt: &'a Value) -> Option<&'a str> {
        self.resolve(opt.get("label")?)
            .as_str()
            .filter(|name| !name.trim().is_empty())
    }

    fn visible_value(&self, id: &str, paths: &HashSet<Vec<String>>) -> Option<String> {
        let c = &self.components[id];
        let kind = string(&c["component"]);
        let path = self.binding(id)?;
        if !paths.contains(&path) {
            return None;
        }
        let value = match kind {
            "CheckBox" => if self.checked(id) { "Yes" } else { "No" }.to_owned(),
            "TextField" => {
                let current = self.value(id);
                if self.display(current).trim().is_empty() {
                    return None;
                }
                match self.edited_text.get(&path) {
                    Some((writer, value)) if value == current => {
                        if writer != id {
                            return None;
                        }
                        let text = current.as_str()?;
                        text.to_owned()
                    }
                    _ => "unchanged".to_owned(),
                }
            }
            _ => {
                let selected = self.selected(id);
                let mut names = Vec::new();
                for opt in list(&c["options"]) {
                    let (Some(key), Some(name)) = (opt["value"].as_str(), self.choice_title(opt))
                    else {
                        continue;
                    };
                    if selected.contains(&key) && self.matches_filter(id, name) {
                        names.push(name);
                        if c["variant"] != "multipleSelection" {
                            break;
                        }
                    }
                }
                if names.is_empty() {
                    return None;
                }
                names.join(" / ")
            }
        };
        let label = self.text(id, "label");
        let label = label.trim();
        Some(if label.is_empty() {
            value
        } else {
            format!("{label}: {value}")
        })
    }

    pub(super) fn button_title(&self, c: &Value) -> String {
        // A local edit can grow a bound title after stream validation.
        let title = caption(&self.text(string(&c["child"]), "text"));
        if title.chars().count() > MAX_TITLE {
            return String::new();
        }
        title
    }

    /// Resolve an event and its display labels. No host action is invoked.
    pub fn action(&self, id: &str) -> Option<Value> {
        let c = self.components.get(id)?;
        let event = &c["action"]["event"];
        let name = string(&event["name"]);
        if c["component"] != "Button" || name.trim().is_empty() {
            return None;
        }
        let mut context = json!({});
        let mut display = json!({});
        let mut budget = MAX_ACTION_BYTES;
        if let Some(fields) = event["context"].as_object() {
            for (k, binding) in fields {
                let v = self.resolve(binding);
                if v.is_null() {
                    continue;
                }
                budget = budget.checked_sub(2 * (k.len() + 3))?;
                charge_json_value(v, &mut budget)?;
                let label = self.option_label(binding, v, &mut budget)?;
                context[k] = v.clone();
                display[k] = label;
            }
        }
        let paths = event["context"]
            .as_object()
            .into_iter()
            .flat_map(|f| f.values())
            .filter(|binding| binding.get("@call").is_none())
            .filter_map(|binding| binding["@path"].as_str())
            .map(|path| segments(path).collect::<Vec<_>>())
            .collect();
        let mut values = Vec::new();
        for control_id in self.visible_controls() {
            if let Some(val) = self.visible_value(control_id, &paths) {
                budget = budget.checked_sub(2 + val.len())?;
                values.push(val);
            }
        }
        let label = self.button_title(c);
        if label.trim().is_empty() {
            return None;
        }
        let user_message = self.display(&event["userMessage"]);
        budget.checked_sub(2 + user_message.len())?;
        let action = json!({"name":name,"visibleValues":values,"surfaceId":self.id,"sourceComponentId":id,
            "label":label,"userMessage":user_message,
            "context":context,"displayContext":display});
        (action.to_string().len() <= MAX_ACTION_BYTES).then_some(action)
    }
}
