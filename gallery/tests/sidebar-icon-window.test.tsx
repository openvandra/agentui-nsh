import { expect, open, test } from "nsh/test";

test("a sidebar with 3700 conversations mounts only visible icons", async () => {
  using app = await open("./fixtures/sidebar-icon-window.tsx", { platform: "macos", width: 960, height: 640 });
  await app.waitFor("id:sidebar-icon:a-0");
  await app.wait(200);
  await app.press("id:read-renders");
  await app.wait(50);
  const readCount = () => {
    const entry = app.texts().find((t) => t.startsWith("iconRenders:")) ?? "iconRenders:0";
    return Number(entry.slice("iconRenders:".length));
  };
  const initialRenders = readCount();
  expect(initialRenders).toBeGreaterThan(0);
  // Virtualized sidebar must only render visible rows, nowhere near all 3700 rows.
  expect(initialRenders).toBeLessThan(120);
});
