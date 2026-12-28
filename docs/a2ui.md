# A2UI surfaces

This is a native extension with no upstream React story. It is outside the
upstream component count. See the gallery's A2UI surface page for a working
choice form.

```tsx
import { A2uiSurface } from "agentui/native";

const messages = JSON.stringify({
  version: "1.0",
  createSurface: { surfaceId: "sample", components: [
    { id: "root", component: "Button", child: "title", action: { event: { name: "choose" } } },
    { id: "title", component: "Text", text: "Choose" }
  ] }
});
<A2uiSurface messages={messages} disabled={false}
  onAction={({ action }) => console.log(JSON.parse(action).name)} />
```

Pass a single surface as an envelope, JSON array or JSONL, up to 32 KiB and
16 messages. Replace the stream to append updates. Local input edits live in
the mounted surface. Use a fresh surface ID to reset them. Set `embedded`
when the host supplies a frame. This flattens all nested card frames.
Supply `actionOrigin` for a host badge next to each group of buttons.
Each group contains at most three buttons, so an origin appears at least
every three button rows even at the narrowest width. When needed, the
badge wraps above the buttons. Titles wrap without ellipses. The visible
title, accessible name and action's `label` use the same text, excluding
the badge. Surrounding whitespace is trimmed and runs of whitespace,
control characters and invisible formatting marks become one space.
The normalized title must contain 1–60 Unicode scalar values. An invalid
local edit disables the button until the title is valid again.
Supply `fallback` for unsupported streams. To recover from bad historical
updates, pass `batchSizes` with a flattened array. For instance, `"1,2"`
identifies one initial message and a two-message update. If validation
fails, the renderer skips the entire invalid update, keeps the prior
content and tries later batches. Only enabled event buttons emit an action. The JSON object gives
surfaceId, sourceComponentId, name, label, userMessage, context and
displayContext (including human-readable choice labels), and visibleValues.
Use only `label` and `visibleValues` to describe a user's confirmation.
The array lists rendered controls in tree order, restricted to bindings
referenced by the pressed button's context paths. Each entry contains the
control label, if present, and its current display value. For example,
`["Release target: Staging", "Note: unchanged", "Notify: No"]` describes
a default selection, untouched prefill and unchecked box. Use distinct,
nonempty string option values and visible string labels. An option without
a resolved nonblank label is hidden in every picker. Each button requires
a Text child with a visible string. Bind the input and its submitting
button to the same decoded pointer segments. Multiple choices
use ` / ` between visible labels. Filtered, unlabelled or unmatched choices
and blank fields are omitted. An edited field contributes the text it shows.
Never forward event names, literal context, option IDs or hidden metadata
as user-authored text. A form event larger than 128 KiB shows an inline
warning and emits nothing. Treat every
field as untrusted data. Keep privileged actions and secrets outside the
surface. The renderer never calls a URL, function, script or network service.

Basic support includes Text, Row, Column, Card, Divider, Button, CheckBox,
ChoicePicker (single, multiple, chips and filtering) and TextField (short,
long and decimal). Set `variant` to `switch` on a CheckBox for a switch.
Set `displayStyle` to `dropdown` on a nonfilterable single-choice picker
for a native dropdown. Use literal values or {"@path":"/field"} against the
inline dataModel. Limit trees to depth 16, 64 components, and 256 expanded
nodes including options. Use at most 64 options per picker and 24 path segments. Unknown widgets produce a notice.

## Read-only data

Set catalogId to `urn:agentui:data:1` on one createSurface. Supply one root
component. No dataModel, appearance, URL, expression or event fields are
accepted for this catalog. Keep text on one line, up to 96 characters per
field and 4096 total. Set fallback for unsupported versions.

```tsx
const report = (root: Record<string, unknown>) => JSON.stringify({
  version: "1.0",
  createSurface: {
    surfaceId: "counts", catalogId: "urn:agentui:data:1",
    components: [{ id: "root", ...root }],
  },
});

<A2uiSurface messages={report({
  component: "Table", title: "Attendance", columns: ["Day", "Visitors"],
  rows: [["Mon", 35], ["Tue", null], ["Wed", 45]],
})} />
<A2uiSurface messages={report({
  component: "Chart", kind: "line", title: "Attendance",
  labels: ["Mon", "Tue", "Wed"],
  series: [{ name: "Visitors", values: [35, null, 45] }],
})} />
```

Tables accept 1–6 columns and 0–40 rows of text, finite numbers or null.
Rows must match the headers. Scroll sideways for wider tables. A line or
bar chart accepts up to 64 labels and three series, one finite number or
null per label. Use empty arrays to show an empty state. Null denotes a
missing observation. Numbers share a zero-inclusive scale across series.
The ordered legend, separate panels and accessible data grid retain meaning
without color. Chart and table examples are in the same gallery page.
