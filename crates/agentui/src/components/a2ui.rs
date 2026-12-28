//! Native-only A2UI 1.0 surface. This component has no React counterpart.
//! All content is data. The host decides how to handle an emitted event.
mod actions;
mod data;
mod model;
use crate::ui;
pub use model::Surface;
use model::{MAX_EXPANDED, list, string, take_expanded};
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};

/// The props of [`A2uiSurface`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct A2uiSurfaceProps {
    /// Single-surface JSON stream, including the initial state.
    pub messages: Prop<SharedString>,
    /// Opaque JSON from EditsChange, applied once when mounting the same surface.
    pub initial_edits: Prop<Option<SharedString>>,
    /// Disable editing and event dispatch.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Number of messages per atomic batch, comma separated, in array order.
    pub batch_sizes: Prop<Option<SharedString>>,
    /// Host-supplied origin badge beside or above each action group. Never read from messages.
    pub action_origin: Prop<Option<SharedString>>,
    /// Flatten all Card frames inside a host-supplied frame.
    #[prop(default)]
    pub embedded: Prop<bool>,
    /// Plain text for an unsupported or invalid stream.
    pub fallback: Prop<Option<SharedString>>,
}

/// Events carry resolved data only.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum A2uiSurfaceEvent {
    /// The serialized event, including context and displayContext.
    #[args(action)]
    Action(SharedString),
    /// Local control values, independent of actions and the initial data model.
    #[args(edits)]
    EditsChange(SharedString),
}

fn notice(s: impl Into<SharedString>) -> AnyElement {
    ui::text()
        .size(ui::TextSize::Xs)
        .tone(ui::TextTone::Muted)
        .child(s.into())
        .into_element()
}

/// Render a declarative native surface with local input bindings.
#[component]
pub fn A2uiSurface(props: A2uiSurfaceProps, cx: Scope<A2uiSurfaceEvent>) -> impl IntoElement {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let instance = NEXT.fetch_add(1, Ordering::Relaxed);
    let edits = signal(
        props
            .initial_edits
            .get_untracked()
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Edits>(raw).ok())
            .unwrap_or_default(),
    );
    view().min_w_0().child(dynamic(move || {
        let raw = props.messages.get();
        let embedded = props.embedded.get();
        let (mut state, skipped) =
            match Surface::for_display(&raw, props.batch_sizes.get().as_deref()) {
                Ok(s) => s,
                Err(e) => {
                    return view()
                        .gap_1()
                        .child(notice(format!("Could not display interactive card ({e})")))
                        .child(ui::text().child(props.fallback.get().unwrap_or_default()))
                        .into_element();
                }
            };
        // An incomplete preview cannot decide that a field has been removed.
        if props.disabled.get() {
            state.restore(&mut edits.get_untracked());
        } else {
            let mut removed = false;
            edits.update(|saved| {
                let before = saved.1.len();
                state.restore(saved);
                removed = saved.1.len() < before;
            });
            if removed {
                publish_edits(cx, edits);
            }
        }
        if state.deleted() {
            return view().hidden().into_element();
        }
        if !state.has_root() {
            return notice("Waiting for card content…");
        }
        let renderer = RendererState {
            state: signal(state.clone()),
            origin: props.action_origin,
            disabled: props.disabled,
            cx,
            instance,
            edits,
        };
        let mut left = MAX_EXPANDED;
        let node = renderer.node(&state, "root", embedded, &mut left);
        if let Some(reason) = skipped {
            view()
                .min_w_0()
                .gap_2()
                .child(node)
                .child(notice(format!("Update skipped. {reason}")))
                .into_element()
        } else {
            node
        }
    }))
}

// Keep the last writer per binding, in edit order. Unbound controls
// have independent local state even when their values are identical.
type Edit = (Option<Vec<String>>, String, Value);
type Edits = (String, Vec<Edit>);

impl Surface {
    fn edits_for<'a>(&self, saved: &'a mut Edits) -> &'a mut Vec<Edit> {
        if saved.0 != self.id || self.deleted() {
            saved.0.clone_from(&self.id);
            saved.1.clear();
        }
        &mut saved.1
    }

    fn restore(&mut self, saved: &mut Edits) {
        let edits = self.edits_for(saved);
        if edits.is_empty() {
            return;
        }
        let visible = self.visible_controls();
        let mut active = Vec::new();
        edits.retain(|(path, key, value)| {
            let matches = |id: &str| {
                (path.is_some() || id == key.as_str())
                    && self.binding(id) == *path
                    && match string(&self.components[id]["component"]) {
                        "TextField" => value.is_string(),
                        "CheckBox" => value.is_boolean(),
                        "ChoicePicker" => value
                            .as_array()
                            .is_some_and(|a| a.iter().all(Value::is_string)),
                        _ => false,
                    }
            };
            // Only visible writers can affect the model or an action's context.
            if let Some(id) = visible
                .iter()
                .copied()
                .filter(|id| matches(id))
                .min_by_key(|id| *id != key.as_str())
            {
                active.push((id.to_owned(), value.clone()));
                return true;
            }
            self.components.keys().any(|id| matches(id))
        });
        for (id, value) in active {
            self.edit(&id, value);
        }
    }
}

fn publish_edits(cx: Scope<A2uiSurfaceEvent>, edits: Signal<Edits>) {
    if let Ok(data) = edits.with_untracked(serde_json::to_string) {
        cx.emit(A2uiSurfaceEvent::EditsChange(data.into()));
    }
}

#[derive(Clone, Copy)]
struct RendererState {
    state: Signal<Surface>,
    origin: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
    cx: Scope<A2uiSurfaceEvent>,
    instance: u64,
    edits: Signal<Edits>,
}

impl RendererState {
    fn node(self, s: &Surface, key: &str, embedded: bool, left: &mut usize) -> AnyElement {
        if take_expanded(left, 1).is_err() {
            return view().hidden().into_element();
        }
        let Some(c) = s.components.get(key) else {
            return notice("Waiting for content…");
        };
        if take_expanded(left, list(&c["options"]).len()).is_err() {
            return view().hidden().into_element();
        }
        let tid = format!("a2ui:{}:{key}", s.id);
        let field = Control {
            host: self,
            id: stored(key.to_owned()),
        };
        let label = field.prop("label");
        let disabled = self.disabled;
        let kind = string(&c["component"]);
        match kind {
            "Chart" | "Table" => data::render(c),
            "Text" => {
                let caption = c["variant"] == "caption";
                ui::text()
                    .size(if caption {
                        ui::TextSize::Xs
                    } else {
                        ui::TextSize::Sm
                    })
                    .tone(if caption {
                        ui::TextTone::Muted
                    } else {
                        ui::TextTone::Default
                    })
                    .test_id(&tid)
                    .child(text(field.prop("text")))
                    .into_element()
            }
            "Divider" => ui::separator()
                .orientation(if c["axis"] == "vertical" {
                    ui::SeparatorOrientation::Vertical
                } else {
                    ui::SeparatorOrientation::Horizontal
                })
                .into_element(),
            "Card" => {
                let inner = match c["child"].as_str() {
                    Some(id) => self.node(s, id, embedded, left),
                    None => notice("Waiting for content…"),
                };
                if embedded {
                    inner
                } else {
                    ui::card()
                        .size(ui::CardSize::Sm)
                        .child(ui::card_content().child(inner))
                        .into_element()
                }
            }
            "Row" | "Column" => {
                let mut row = view().gap_2().min_w_0().max_w(relative(1.));
                if kind == "Row" {
                    row = row.flex_row().flex_wrap()
                }
                row = match string(&c["justify"]) {
                    "end" => row.justify_end(),
                    "center" => row.justify_center(),
                    "spaceBetween" => row.justify_between(),
                    "spaceAround" => row.justify_around(),
                    "spaceEvenly" => row.justify_evenly(),
                    _ => row.justify_start(),
                };
                row = match string(&c["align"]) {
                    "start" => row.items_start(),
                    "center" => row.items_center(),
                    "end" => row.items_end(),
                    _ => row.items_stretch(),
                };
                let mut children = list(&c["children"])
                    .iter()
                    .filter_map(Value::as_str)
                    .peekable();
                let button = |id: &str| {
                    s.components
                        .get(id)
                        .is_some_and(|x| x["component"] == "Button")
                };
                while let Some(id) = children.next() {
                    if button(id) {
                        let mut ids = vec![id];
                        if kind == "Row" {
                            while let Some(next) = children.next_if(|next| button(next)) {
                                ids.push(next);
                            }
                        }
                        let mut allowed = Vec::with_capacity(ids.len());
                        for id in ids {
                            let cost = 1 + usize::from(s.components[id]["child"].is_string());
                            if take_expanded(left, cost).is_err() {
                                break;
                            }
                            allowed.push(id);
                        }
                        if !allowed.is_empty() {
                            let justify = if kind == "Row" {
                                string(&c["justify"])
                            } else {
                                string(&c["align"])
                            };
                            row = row.child(self.buttons(&allowed, justify));
                        }
                        continue;
                    }
                    let child = self.node(s, id, embedded, left);
                    if s.components
                        .get(id)
                        .and_then(|x| x["weight"].as_f64())
                        .is_some_and(|x| x > 0.0)
                    {
                        row = row.child(view().flex_1().min_w_0().child(child));
                    } else {
                        row = row.child(child)
                    }
                }
                row.into_element()
            }
            "Button" => {
                if c["child"].is_string() && take_expanded(left, 1).is_err() {
                    return view().hidden().into_element();
                }
                self.buttons(&[key], "start")
            }
            "CheckBox" => {
                let link = format!("surface-{}-{key}", self.instance);
                let checked = move || Some(field.read(|s, id| s.checked(id)));
                let change = move |v: &bool| field.set(json!(v));
                let control = if c["variant"] == "switch" {
                    ui::switch()
                        .id(link.clone())
                        .test_id(&tid)
                        .disabled(disabled)
                        .accessibility_label(move || Some(label()))
                        .checked(checked)
                        .on_checked_change(change)
                        .into_element()
                } else {
                    ui::checkbox()
                        .id(link.clone())
                        .test_id(&tid)
                        .disabled(disabled)
                        .accessibility_label(move || Some(label()))
                        .checked(checked)
                        .on_checked_change(change)
                        .into_element()
                };
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(control)
                    .child(ui::label().html_for(link).text(move || Some(label())))
                    .into_element()
            }
            "ChoicePicker" => field.choices(c, tid),
            "TextField" => {
                let value =
                    move || Some(field.read(|s, id| SharedString::from(s.display(s.value(id)))));
                let placeholder = field.prop("placeholder");
                let edit = move |v: &SharedString| field.set(json!(v.to_string()));
                let input = if c["variant"] == "longText" {
                    ui::textarea()
                        .test_id(&tid)
                        .value(value)
                        .placeholder(move || Some(placeholder()))
                        .accessibility_label(move || Some(label()))
                        .disabled(disabled)
                        .on_change(edit)
                        .into_element()
                } else {
                    ui::input()
                        .size(ui::InputSize::Sm)
                        .test_id(&tid)
                        .value(value)
                        .placeholder(move || Some(placeholder()))
                        .input_mode(
                            (c["variant"] == "number").then(|| SharedString::from("decimal")),
                        )
                        .accessibility_label(move || Some(label()))
                        .disabled(disabled)
                        .on_value_change(edit)
                        .into_element()
                };
                ui::field()
                    .child(when(
                        move || !label().is_empty(),
                        move || ui::field_label().text(move || Some(label())),
                    ))
                    .child(input)
                    .into_element()
            }
            _ => notice(format!("Unsupported component: {kind}")),
        }
    }
}

#[derive(Clone, Copy)]
struct Control {
    host: RendererState,
    id: Stored<String>,
}
impl Control {
    fn read<T>(self, f: impl FnOnce(&Surface, &str) -> T) -> T {
        self.host.state.with(|s| self.id.with(|id| f(s, id)))
    }
    fn prop(self, k: &'static str) -> impl Fn() -> SharedString + Copy {
        move || self.read(|s, id| s.text(id, k).into())
    }
    fn set(self, v: Value) {
        if self.host.disabled.get_untracked() {
            return;
        }
        // Updating the signal can synchronously read this control's label.
        // Release the Stored borrow before notifying any observer.
        let id = self.id.get();
        self.host.state.with_untracked(|s| {
            let path = s.binding(&id);
            self.host.edits.update(|saved| {
                let edits = s.edits_for(saved);
                edits.retain(|(other, key, _)| {
                    if path.is_some() {
                        other != &path
                    } else {
                        other.is_some() || key != &id
                    }
                });
                edits.push((path, id.clone(), v.clone()));
            });
        });
        self.host.state.update(|s| s.edit(&id, v));
        publish_edits(self.host.cx, self.host.edits);
    }
    fn selected(self) -> Vec<SharedString> {
        self.read(|s, id| {
            s.selected(id)
                .into_iter()
                .map(|s| SharedString::from(s.to_owned()))
                .collect()
        })
    }
    fn choices(self, c: &Value, tid: String) -> AnyElement {
        let multiple = c["variant"] == "multipleSelection";
        let chips = c["displayStyle"] == "chips";
        let disabled = self.host.disabled;
        let label = self.prop("label");
        let mut body = view().gap_2().child(when(
            move || !label().is_empty(),
            move || {
                ui::text()
                    .size(ui::TextSize::Xs)
                    .weight(ui::TextWeight::Medium)
                    .tone(ui::TextTone::Muted)
                    .child(text(label))
            },
        ));
        if c["displayStyle"] == "dropdown" && !multiple && c["filterable"] != true {
            return body
                .child(
                    ui::native_select()
                        .test_id(&tid)
                        .disabled(disabled)
                        .accessibility_label(move || Some(label()))
                        .items(move || {
                            self.read(|s, key| {
                                list(&s.components[key]["options"])
                                    .iter()
                                    .filter_map(|opt| {
                                        let key = opt["value"].as_str()?;
                                        let name = s.choice_title(opt)?;
                                        Some(nsh_base::SelectItem::new(
                                            key.to_owned(),
                                            name.to_owned(),
                                        ))
                                    })
                                    .collect::<Vec<_>>()
                            })
                        })
                        .value(move || self.selected().into_iter().next())
                        .on_change(move |v: &Option<SharedString>| {
                            self.set(json!(v.iter().map(ToString::to_string).collect::<Vec<_>>()))
                        }),
                )
                .into_element();
        }
        if c["filterable"] == true {
            body = body.child(
                ui::input()
                    .size(ui::InputSize::Sm)
                    .test_id(&format!("{tid}:filter"))
                    .placeholder("Filter options")
                    .accessibility_label("Filter options")
                    .value(move || {
                        Some(self.read(|s, key| {
                            SharedString::from(s.filters.get(key).cloned().unwrap_or_default())
                        }))
                    })
                    .disabled(disabled)
                    .on_value_change(move |v: &SharedString| {
                        if !disabled.get_untracked() {
                            let id = self.id.get();
                            self.host.state.update(|s| {
                                s.filters.insert(id, v.to_string());
                            });
                        }
                    }),
            );
        }
        let mut options = Vec::new();
        for (i, opt) in list(&c["options"]).iter().enumerate() {
            let Some(v) = opt["value"].as_str() else {
                continue;
            };
            let id = stored(SharedString::from(v.to_owned()));
            let test = stored(format!("{tid}:{v}"));
            let link = stored(format!("surface-{}-{tid}-{i}", self.host.instance));
            let name = move || {
                self.read(|s, key| {
                    let opt = &s.components[key]["options"][i];
                    SharedString::from(s.choice_title(opt).unwrap_or_default().to_owned())
                })
            };
            options.push(
                when(
                    move || {
                        let title = name();
                        !title.is_empty() && self.read(|s, key| s.matches_filter(key, &title))
                    },
                    move || {
                        if chips {
                            return ui::toggle_group_item()
                                .value(id.get())
                                .test_id(&test.get())
                                .disabled(disabled)
                                .child(text(name))
                                .into_element();
                        }
                        let item = if multiple {
                            ui::checkbox()
                                .id(link.get())
                                .test_id(&test.get())
                                .accessibility_label(move || Some(name()))
                                .disabled(disabled)
                                .checked(move || Some(self.selected().contains(&id.get())))
                                .on_checked_change(move |b: &bool| {
                                    let mut next = self.selected();
                                    next.retain(|x| x != &id.get());
                                    if *b {
                                        next.push(id.get())
                                    }
                                    self.set(json!(
                                        next.iter().map(ToString::to_string).collect::<Vec<_>>()
                                    ));
                                })
                                .into_element()
                        } else {
                            ui::radio_group_item()
                                .value(id.get())
                                .id(link.get())
                                .test_id(&test.get())
                                .accessibility_label(move || Some(name()))
                                .disabled(disabled)
                                .into_element()
                        };
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(item)
                            .child(ui::label().html_for(link.get()).text(move || Some(name())))
                            .into_element()
                    },
                )
                .into_element(),
            );
        }
        if chips {
            body.child(
                ui::toggle_group()
                    .variant(ui::ToggleVariant::Outline)
                    .size(ui::ToggleSize::Sm)
                    .multiple(multiple)
                    .disabled(disabled)
                    .value(move || Some(self.selected()))
                    .on_value_change(move |v: &Vec<SharedString>| {
                        self.set(json!(v.iter().map(ToString::to_string).collect::<Vec<_>>()))
                    })
                    .children(options),
            )
            .into_element()
        } else if multiple {
            body.child(view().gap_2().children(options)).into_element()
        } else {
            body.child(
                ui::radio_group()
                    .disabled(disabled)
                    .accessibility_label(move || Some(label()))
                    .value(move || Some(self.selected().into_iter().next().unwrap_or_default()))
                    .on_value_change(move |v: &SharedString| self.set(json!([v.to_string()])))
                    .children(options),
            )
            .into_element()
        }
    }
}
