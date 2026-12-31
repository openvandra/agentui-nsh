import { expect, open, test } from "nsh/test";

const desktop = { platform: "macos", width: 1100, height: 800 } as const;
const search = "id:gallery:search";

test("gallery search stays visible and filters both groups without changing the open page", async () => {
  const app = await open("../App.tsx", desktop);
  await app.press("id:page:checkbox");
  await app.press("id:check");
  const top = app.layout(search)!.y;
  await app.scroll("id:gallery:pages", 600);
  expect(app.layout(search)!.y).toBe(top);
  expect(app.layout("id:page:accordion")!.clipped).toBe(true);
  await app.type(search, "a");
  expect(app.layout("id:page:accordion")!.clipped).toBe(false);
  await app.clear(search);
  await app.type(search, "  BuTToN");
  expect(app.count("id:page:button")).toBe(1);
  expect(app.count("id:page:button-group")).toBe(1);
  expect(app.count("id:page:copy-button")).toBe(1);
  expect(app.count("id:page:checkbox")).toBe(0);
  expect(app.texts()).toContain("Checked: true");

  await app.type(search, "Group");
  expect(app.count("id:page:button")).toBe(0);
  expect(app.count("id:page:button-group")).toBe(1);
  expect(app.texts()).not.toContain("components");
  await app.press("id:page:button-group");
  expect(app.texts()).toContain("With text");
});

test("gallery searches page IDs and clears an empty result set", async () => {
  const app = await open("../App.tsx", desktop);
  await app.type(search, "composer-extras");
  expect(app.count("id:page:composer-extras")).toBe(1);
  expect(app.texts()).toContain("Composer states");
  expect(app.texts()).not.toContain("ui");
  await app.type(search, "xyz");
  expect(app.texts()).toContain("No components found");
  expect(app.count("id:page:composer-extras")).toBe(0);
  await app.press("role:button[Clear search]");
  expect(app.value(search)).toBe("");
  expect(app.texts()).not.toContain("No components found");
  expect(app.count("id:page:button")).toBe(1);
  expect(app.count("id:page:composer")).toBe(1);
  await app.type(search, "Composer states");
  expect(app.count("id:page:composer-extras")).toBe(1);
});

test("gallery keyboard search prefers an exact match and Escape restores the list", async () => {
  const app = await open("../App.tsx", desktop);
  await app.keyboard.press("mod+p");
  await app.keyboard.press("d");
  expect(app.value(search)).toBe("d");
  await app.type(search, "ialog");
  expect(app.count("id:page:alert-dialog")).toBe(1);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Open dialog");
  await app.keyboard.press("mod+p");
  await app.keyboard.press("x");
  expect(app.value(search)).toBe("x");
  await app.keyboard.press("escape");
  expect(app.value(search)).toBe("");
  expect(app.count("id:page:button")).toBe(1);
  expect(app.texts()).toContain("Open dialog");
});
