// Native extension, independent of the upstream port inventory.
import { A2uiSurface, Text } from "agentui/native";
import { signal } from "nsh";
import { type Page, Section } from "../page";

const messages = JSON.stringify({
  version: "1.0",
  createSurface: {
    surfaceId: "plan",
    dataModel: { target: ["preview"] },
    components: [
      { id: "root", component: "Column", children: ["heading", "target", "go"] },
      { id: "heading", component: "Text", text: "Where should the sample appear?" },
      {
        id: "target",
        component: "ChoicePicker",
        label: "Destination",
        options: [
          { value: "preview", label: "Staging" },
          { value: "gallery", label: "Gallery" },
        ],
        value: { "@path": "/target" },
      },
      { id: "label", component: "Text", text: "Choose" },
      { id: "go", component: "Button", child: "label", action: { event: { name: "choose", context: { target: { "@path": "/target" } } } } },
    ],
  },
});

function report(surfaceId: string, fields: Record<string, unknown>) {
  return JSON.stringify({
    version: "1.0",
    createSurface: {
      catalogId: "urn:agentui:data:1",
      surfaceId,
      components: [{ id: "root", ...fields }],
    },
  });
}

function trend(kind: "bar" | "line") {
  return report(kind, {
    component: "Chart",
    kind,
    title: kind === "line" ? "New visits" : "Net change",
    labels: ["Mon", "Tue", "Wed", "Thu", "Fri"],
    series: [
      { name: "Search", values: [12, 9, null, 15, 20] },
      { name: "Direct", values: [4, -2, 6, 10, 7] },
    ],
  });
}

const table = report("sales", {
  component: "Table",
  title: "Order volume",
  columns: ["Channel", "Orders", "Change"],
  rows: [["Search", 342, "+4%"], ["Direct", 158, null]],
});

const multiChoice = JSON.stringify({
  version: "1.0",
  createSurface: {
    surfaceId: "checks",
    dataModel: { checks: ["unit", "lint"] },
    components: [
      { id: "root", component: "Column", children: ["heading", "checks", "apply"] },
      { id: "heading", component: "Text", text: "Which checks should run before release?" },
      {
        id: "checks",
        component: "ChoicePicker",
        label: "Checks",
        variant: "multipleSelection",
        options: [
          { value: "unit", label: "Unit tests" },
          { value: "lint", label: "Static checks" },
          { value: "e2e", label: "End-to-end" },
        ],
        value: { "@path": "/checks" },
      },
      { id: "apply_lbl", component: "Text", text: "Run selected" },
      {
        id: "apply",
        component: "Button",
        variant: "primary",
        child: "apply_lbl",
        action: { event: { name: "run", context: { checks: { "@path": "/checks" } } } },
      },
    ],
  },
});

const textFields = JSON.stringify({
  version: "1.0",
  createSurface: {
    surfaceId: "notes",
    dataModel: { title: "", summary: "" },
    components: [
      { id: "root", component: "Column", children: ["title", "summary", "save"] },
      {
        id: "title",
        component: "TextField",
        label: "Release title",
        placeholder: "v1.0.0",
        value: { "@path": "/title" },
      },
      {
        id: "summary",
        component: "TextField",
        variant: "longText",
        label: "Notes",
        placeholder: "Short summary of changes",
        value: { "@path": "/summary" },
      },
      { id: "save_lbl", component: "Text", text: "Save notes" },
      {
        id: "save",
        component: "Button",
        variant: "primary",
        child: "save_lbl",
        action: {
          event: {
            name: "save",
            context: { title: { "@path": "/title" }, summary: { "@path": "/summary" } },
          },
        },
      },
    ],
  },
});

const mixed = JSON.stringify({
  version: "1.0",
  createSurface: {
    surfaceId: "mixed",
    dataModel: { env: ["staging"], note: "", notify: true },
    components: [
      { id: "root", component: "Column", children: ["heading", "env", "note", "notify", "actions"] },
      { id: "heading", component: "Text", text: "Confirm deployment settings" },
      {
        id: "env",
        component: "ChoicePicker",
        label: "Environment",
        variant: "mutuallyExclusive",
        options: [
          { value: "staging", label: "Staging" },
          { value: "prod", label: "Production" },
        ],
        value: { "@path": "/env" },
      },
      {
        id: "note",
        component: "TextField",
        label: "Release note",
        placeholder: "Optional note",
        value: { "@path": "/note" },
      },
      {
        id: "notify",
        component: "CheckBox",
        label: "Notify team channel",
        value: { "@path": "/notify" },
      },
      { id: "actions", component: "Row", justify: "end", children: ["skip", "deploy"] },
      { id: "skip_lbl", component: "Text", text: "Skip" },
      {
        id: "skip",
        component: "Button",
        variant: "borderless",
        child: "skip_lbl",
        action: { event: { name: "skip" } },
      },
      { id: "deploy_lbl", component: "Text", text: "Deploy" },
      {
        id: "deploy",
        component: "Button",
        variant: "primary",
        child: "deploy_lbl",
        action: {
          event: {
            name: "deploy",
            context: {
              env: { "@path": "/env" },
              note: { "@path": "/note" },
              notify: { "@path": "/notify" },
            },
          },
        },
      },
    ],
  },
});

export const page: Page = {
  id: "a2ui",
  title: "A2UI surface",
  group: "components",
  render() {
    const result = signal("");
    return (
      <>
        <Section title="Native extension">
          <A2uiSurface messages={messages} onAction={({ action }) => result.set(JSON.parse(action).displayContext.target.join(", "))} />
          <Text>{`Destination: ${result()}`}</Text>
        </Section>
        <Section title="Multiple selection">
          <A2uiSurface messages={multiChoice} actionOrigin="AI card" />
        </Section>
        <Section title="Text fields">
          <A2uiSurface messages={textFields} actionOrigin="AI card" />
        </Section>
        <Section title="Mixed form">
          <A2uiSurface messages={mixed} actionOrigin="AI card" />
        </Section>
        <Section title="Read only">
          <A2uiSurface disabled messages={messages.replace('"plan"', '"locked"')} />
        </Section>
        <Section title="Data catalog">
          <A2uiSurface messages={table} />
          <A2uiSurface messages={trend("line")} />
          <A2uiSurface messages={trend("bar")} />
        </Section>
      </>
    );
  },
};
