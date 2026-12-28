import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";

const touchTest = (await isHeadless()) ? test : test.skip;

touchTest("collapseCompletedChildren renders custom label, >=44pt touch rows, and persists :completed folds", async () => {
  const app = await open("fixtures/sidebar-collapse-completed.tsx", {
    platform: "ios",
    width: 951,
    height: 669,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.waitFor("id:sidebar-row:long-zh");

  const hProject = app.layout("id:sidebar-row:acme-web")!.height;
  const hTop = app.layout("id:sidebar-row:long-zh")!.height;
  const hChild = app.layout("id:sidebar-row:child-running")!.height;
  const hToggle = app.layout("id:sidebar-completed-row:parent-row")!.height;
  expect(hProject).toBeGreaterThanOrEqual(44);
  expect(hTop).toBeGreaterThanOrEqual(44);
  expect(hChild).toBeGreaterThanOrEqual(44);
  expect(hToggle).toBeGreaterThanOrEqual(44);
  expect(hTop).toBe(hChild);
  expect(hChild).toBe(hToggle);

  expect(app.count("id:sidebar-row:child-running")).toBe(1);
  expect(app.count("id:sidebar-row:child-waiting")).toBe(1);
  expect(app.count("id:sidebar-row:child-failed")).toBe(1);
  expect(app.count("id:sidebar-row:child-unread")).toBe(1);
  expect(app.count("id:sidebar-row:child-done-1")).toBe(0);
  expect(app.count("id:sidebar-row:child-done-2")).toBe(0);
  expect(app.count("text:已完成 2 个")).toBe(1);

  const yBefore = app.layout("id:sidebar-row:long-zh")!.y;
  const siblingRenders = () => app.texts().find((text) => text.startsWith("Sibling renders: "));
  const rendersBefore = siblingRenders();
  expect(rendersBefore).toBeDefined();

  await app.press("id:sidebar-completed-toggle:parent-row");
  expect(app.count("id:sidebar-row:child-done-1")).toBe(1);
  expect(app.count("id:sidebar-row:child-done-2")).toBe(1);
  expect(app.layout("id:sidebar-row:long-zh")!.y).toBe(yBefore);
  expect(siblingRenders()).toBe(rendersBefore);
  expect(app.texts().some((t) => t.includes('"parent-row:completed":true'))).toBe(true);

  await app.press("id:sidebar-completed-toggle:parent-row");
  expect(app.count("id:sidebar-row:child-done-1")).toBe(0);
  expect(app.layout("id:sidebar-row:long-zh")!.y).toBe(yBefore);
  expect(siblingRenders()).toBe(rendersBefore);
  expect(app.texts().some((t) => t.includes('"parent-row:completed":false'))).toBe(true);
});

touchTest("compactChildren takes precedence when both collapseCompletedChildren and compactChildren are enabled", async () => {
  const app = await open("fixtures/sidebar-collapse-completed.tsx", {
    platform: "ios",
    width: 951,
    height: 669,
    storage: { both: "true" },
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.waitFor("id:sidebar-row:long-zh");
  expect(app.count("role:button[2 more conversations]")).toBe(1);
  expect(app.count("text:已完成 2 个")).toBe(0);
});
