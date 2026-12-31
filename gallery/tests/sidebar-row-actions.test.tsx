// The last item gives way to More without moving the preceding columns.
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

test("a standalone row keeps status, mark and time in order when More appears", async () => {
  const app = await open("fixtures/sidebar-row-actions.tsx", { platform: "macos", width: 1000, height: 800 });
  const row = "id:sidebar-row:review";
  const status = "id:sidebar-status:review";
  const mark = row + " >> role:image[Local]";
  const time = row + " >> text:刚刚";
  const more = "role:button[More for Review changes]";
  for (const timed of [true, false]) {
    const before = app.layout(status)!;
    const icon = app.layout(mark)!;
    expect(before.x + before.width).toBeLessThan(icon.x);
    if (timed) expect(icon.x + icon.width).toBeLessThan(app.layout(time)!.x);
    await app.hover(row);
    await app.waitFor(more);
    expect(app.layout(status)!.x).toBe(before.x);
    expect(app.viewStyle(status)?.effectiveOpacity).toBe(1);
    expect(app.viewStyle(mark)?.effectiveOpacity).toBe(timed ? 1 : 0);
    if (timed) expect(icon.x + icon.width).toBeLessThan(app.layout(more)!.x);
    await app.hover("id:toggle-time");
    await app.press("id:toggle-time");
    await app.waitUntil(() => app.count(time) === (timed ? 0 : 1));
  }
});
