// Source unfolded navigation opens after the rail without resizing the underlying main card.
import { test, open, expect } from "nsh/test";
test("Unfolded sidebar sheet starts after the retained rail and preserves main width", async () => {
  const app = await open("fixtures/shell-unfolded.tsx", { platform: "macos", width: 690, height: 880 });
  const main = app.layout("role:group[Main]")!;
  expect(main.x).toBe(48);
  expect(main.width).toBe(634);
  // agentui's rail column holds the sidebar's button before its `<nav>` of areas (RailControls).
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  expect(app.layout("role:navigation[Projects and conversations]")!.x).toBe(48);
  expect(app.layout("role:group[Main]")!.width).toBe(main.width);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog[Projects and conversations]")).toBe(0);
});

test("desktop navigation uses three quarters of the window up to the sheet limit", async () => {
  const app = await open("fixtures/shell-unfolded.tsx", { platform: "macos", width: 650, height: 760 });
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  const navigation = "role:navigation[Projects and conversations]";
  await app.waitFor(navigation);
  for (const width of [650, 480, 650]) {
    await app.setViewport(width, 760);
    const panel = app.layout(navigation)!;
    expect(panel.x).toBe(48);
    // The navigation is inside the sheet's one-point trailing border.
    expect(panel.width + 1).toBe(Math.min(width * 0.75, 384));
    expect(panel.x + panel.width).toBeLessThan(width);
  }
});
