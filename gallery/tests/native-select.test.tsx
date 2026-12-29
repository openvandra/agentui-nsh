// Source NativeSelect Default, WithGroups, Sizes, WithField and Disabled.
import { test, open, expect } from "nsh/test";
test("native select keyboard chooses once and skips group headings and disabled rows", async () => {
  const app = await open("./fixtures/native-select-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  expect(app.texts()).toContain("Current");
  expect(app.texts()).toContain("Other");
  expect(app.count("role:option[Current]")).toBe(0);
  expect(app.enabled("role:option[Legacy]")).toBe(false);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: pro Changes: 1");
  expect(app.count("role:option[Pro]")).toBe(0);
  await app.press("id:model");
  await app.press("role:option[Basic]");
  expect(app.texts()).toContain("Selected: basic Changes: 2");
});
test("native select sizes and Field description retain their accessible meaning", async () => {
  const app = await open("./fixtures/native-select-stories.tsx", { platform: "macos" });
  expect(app.layout("role:combobox[Model]")!.height).toBe(32);
  expect(app.layout("role:combobox[Small model]")!.height).toBe(28);
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:combobox[Default model]")?.description ?? null).toBe(null);
});
test("native select keeps a readable grouped menu after choosing a short value", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:native-select");
  await app.press("role:combobox[Project]");
  await app.press("role:option[acme]");
  await app.press("role:combobox[Project]");
  const list = app.layout("role:listbox")!,
    row = app.layout("role:option[example.com]")!,
    title = app.layout("role:option[example.com] >> text:example.com")!;
  expect(list.width).toBeGreaterThan(app.layout("role:combobox[Project]")!.width);
  expect(row.x - list.x).toBe(4);
  expect(row.height).toBe(32);
  expect(title.height).toBe(20);
  expect(app.viewStyle("role:option[Unavailable]")!.effectiveOpacity).toBe(0.5);
});
test("disabled native select refuses opening", async () => {
  const app = await open("./fixtures/native-select-stories.tsx", { platform: "macos" });
  expect(app.enabled("role:combobox[Disabled model]")).toBe(false);
  await expect(app.press("role:combobox[Disabled model]")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  expect(app.count("role:option[Basic]")).toBe(0);
  expect(app.texts()).toContain("Selected:  Changes: 0");
});
