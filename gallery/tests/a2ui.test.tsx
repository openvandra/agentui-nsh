import { expect, open, test } from "nsh/test";

test("a surface edits locally, emits only on submit and respects read-only mode", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:a2ui");
  await app.press("id:a2ui:plan:target:gallery");
  expect(app.texts()).not.toContain("Destination: Gallery");
  await app.press("id:a2ui:plan:go");
  await app.waitFor("text:Destination: Gallery");
  expect(app.enabled("id:a2ui:locked:go")).toBe(false);
});
