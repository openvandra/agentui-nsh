// Source StatusColumn play: all five marks keep the same horizontal position.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const headless = await isHeadless();
// Short, long and absent times all leave the same space after the status.
test("Sidebar StatusColumn aligns status marks before the right-aligned times", async () => {
  const app = await open("fixtures/sidebar-status-columns.tsx", { platform: "macos", width: 1000, height: 800 });
  const rows = [
    "Check deploy Running",
    "Check cache Running",
    "Review limits Needs you",
    "Translate example Failed",
    "No time kept Running",
  ];
  const first = app.layout(`role:button[${rows[0]}] >> role:image`)!.x;
  for (const row of rows) expect(app.layout(`role:button[${row}] >> role:image`)!.x).toBe(first);
  const end = (t: string) => app.layout(`role:navigation >> text:${t}`)!;
  const now = end("now");
  for (const t of ["1m", "2 hours", "1d"]) expect(end(t).x + end(t).width).toBe(now.x + now.width);
  expect(now.x).toBeGreaterThan(first + 16);
  const noTime = app.layout("id:sidebar-time:e")!;
  expect(noTime.x).toBe(app.layout("id:sidebar-time:a")!.x);
  expect(noTime.width).toBeGreaterThanOrEqual(36);
});

test("Sidebar RunningRow uses current-row emphasis and a named busy mark", async () => {
  const app = await open("fixtures/sidebar-status-columns.tsx", { platform: "macos", width: 1000, height: 800 });
  expect(app.accessibility("role:button[Current example]")?.selected).toBe(true);
  expect(app.accessibility("role:button[Check deploy Running] >> role:image[Running]")?.busy).toBe(true);
  if (headless) {
    const running = app.spanStyle("text:Check deploy"),
      current = app.spanStyle("text:Current example");
    expect(running.color).toBe(current.color);
    expect(running.fontSize).toBe(14);
  }
});
