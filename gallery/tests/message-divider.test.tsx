// Divider actions stay operable and running is an accessible busy state.
import { expect, open, test } from "nsh/test";
test("message divider action acts and running is busy", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:message-divider");
  // A plain label inherits the divider's subtle foreground across its shimmer wrapper.
  expect(app.spanStyle("text:Yesterday")!.color).not.toBe(app.spanStyle("text:Opened 0")!.color);
  await app.press("id:divider:summary");
  expect(app.texts()).toContain("Opened 1");
  expect(app.accessibility("id:divider:running")?.busy).toBe(true);
});
