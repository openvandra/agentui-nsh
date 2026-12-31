// Conversation row keeps the status column pinned at the end and crossfades More in place
// on keyboard focus and pointer hover without shifting row contents.
import { test, open, expect } from "nsh/test";
test("MarkAtTheEnd reveals More on keyboard focus and pointer hover without shifting status", async () => {
  const app = await open("fixtures/sidebar-row-actions.tsx", { platform: "macos", width: 1000, height: 800 });
  const row = "role:button[Review app · Running]",
    more = "role:button[More for Review app]";
  await app.press("role:button[Outside]");
  expect(app.count(more)).toBe(0);
  const resting = app.layout("label:Running")!;
  const bounds = app.layout(row)!;
  expect(bounds.x + bounds.width - resting.x - resting.width).toBeLessThanOrEqual(12);
  await app.keyboard.press("tab");
  await app.waitFor(more);
  expect(app.count(more)).toBe(1);
  const status = app.layout("label:Running")!;
  expect(status.x).toBe(resting.x);
  expect(app.viewStyle("id:sidebar-status:run")?.effectiveOpacity).toBe(0);
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.count("role:menuitem[Rename]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.keyboard.press("tab");
  await app.hover("role:button[Outside]");
  expect(app.count(more)).toBe(0);
  await app.hover(row);
  expect(app.count(more)).toBe(1);
  await app.hover(more);
  await app.waitFor("text:Running");
  expect(app.count("text:Running")).toBe(1);
});
