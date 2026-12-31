// Line-list geometry and mixed icon labels complement the source keyboard plays.
import { test, open, expect } from "nsh/test";
test("line tabs select the next panel by keyboard without a filled pill", async () => {
  const app = await open("fixtures/tabs-variants.tsx", { platform: "macos", reducedMotion: true });
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.accessibility("id:line-Runs")?.selected).toBe(true);
  expect(app.texts()).toContain("Line Runs panel");
  expect(app.texts()).not.toContain("Line Chat panel");
  expect(app.viewStyle("id:line-Runs")?.backgroundColor).toBe(app.viewStyle("id:line-Chat")?.backgroundColor);
});
test("line tabs on a rule fill 384 points while labels remain at the leading inset", async () => {
  const app = await open("fixtures/tabs-variants.tsx", { platform: "macos", reducedMotion: true });
  const list = app.layout("role:tablist[Rule tabs]")!,
    first = app.layout("id:rule-Chat")!,
    last = app.layout("id:rule-Tools")!;
  expect(list.width).toBe(384);
  expect(first.x - list.x).toBe(4);
  expect(last.x + last.width).toBeLessThan(list.x + list.width - 100);
  await app.press("id:rule-Tools");
  expect(app.accessibility("id:rule-Tools")?.selected).toBe(true);
  expect(app.texts()).toContain("Rule Tools panel");
});
test("default tabs leave room for long disabled labels inside the list", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:tabs");
  const group = "role:tablist[default sections]",
    list = app.layout(group)!,
    last = app.layout(`${group} >> role:tab[Unavailable]`)!,
    label = app.layout(`${group} >> text:Unavailable`)!;
  expect(last.width).toBeGreaterThan(app.layout(`${group} >> role:tab[Files]`)!.width);
  expect(list.x + list.width - last.x - last.width).toBe(4);
  expect(last.x + last.width - label.x - label.width).toBeGreaterThanOrEqual(8);
});
test("tabs with icons retain text names and reserve space before their labels", async () => {
  const app = await open("fixtures/tabs-variants.tsx", { platform: "macos" });
  for (const [id, label] of [
    ["preview", "Preview"],
    ["code", "Code"],
  ]) {
    expect(app.accessibility(`id:${id}`)?.name).toBe(label);
    const tab = app.layout(`id:${id}`)!,
      text = app.layout(`text:${label}`)!;
    // Leave room for the leading icon and the trailing inset even on the longer label.
    expect(text.x - tab.x).toBeGreaterThanOrEqual(29);
    expect(tab.x + tab.width - text.x - text.width).toBeGreaterThanOrEqual(8);
    expect(tab.height).toBe(24);
  }
  await app.press("id:code");
  expect(app.accessibility("id:code")?.selected).toBe(true);
  expect(app.texts()).toContain("Code panel");
});
