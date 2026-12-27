// Verifies AgentAppSidebar draws custom icons when drawnIcon + renderIcon are set, aligns titles identically to named icons, and keeps behavior unchanged when renderIcon is omitted.
import { expect, open, test } from "nsh/test";

test("AgentAppSidebar renders custom drawnIcon via renderIcon across project, child, and loose rows", async () => {
  using app = await open("./fixtures/sidebar-drawn-icons.tsx", {
    platform: "macos",
    width: 960,
    height: 640,
    storage: { mode: "with-renderer" },
  });
  await app.waitFor("text:Checkout flow");

  for (const id of ["c1", "c1-child", "c2", "c4"]) {
    expect(app.count(`id:sidebar-icon:${id}`)).toBe(1);
    expect(app.count(`id:drawn-icon:${id}`)).toBe(1);
    const box = app.layout(`id:drawn-icon:${id}`);
    expect(box).not.toBeNull();
    expect(box!.width).toBe(16);
    expect(box!.height).toBe(16);
    expect(box!.hidden).toBe(false);
  }
  // Named icon row still falls back to built-in glyph without calling renderIcon.
  expect(app.count("id:sidebar-icon:c3")).toBe(1);
  expect(app.count("id:drawn-icon:c3")).toBe(0);

  // Drawn icon row and named icon row align their titles at the exact same x (no extra ps-8).
  const drawnTitle = app.layout("id:sidebar-title:c2")!;
  const namedTitle = app.layout("id:sidebar-title:c3")!;
  expect(Math.abs(drawnTitle.x - namedTitle.x)).toBeLessThanOrEqual(1);
});

test("AgentAppSidebar preserves named icon behavior when renderIcon is omitted", async () => {
  using app = await open("./fixtures/sidebar-drawn-icons.tsx", {
    platform: "macos",
    width: 960,
    height: 640,
    storage: { mode: "without-renderer" },
  });
  await app.waitFor("text:Named robot");

  expect(app.count("id:sidebar-icon:c1")).toBe(1);
  expect(app.count("id:sidebar-icon:c2")).toBe(0);
});
