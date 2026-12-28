import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";

const touchTest = (await isHeadless()) ? test : test.skip;
const longTitle = "项目构建流水线自动回归测试与端到端性能基线核对任务记录完整标题测试";

touchTest("A+B+C on Duo inner screen (951x669): no ellipsis button, long-press menu with full title, >=44pt rows, inline child disclosure", async () => {
  const app = await open("fixtures/sidebar-duo-optimizations.tsx", {
    platform: "ios",
    width: 951,
    height: 669,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.waitFor("id:sidebar-row:long-zh");

  // A: No visible "..." button on touch for conversations or projects.
  expect(app.count(`role:button[More for ${longTitle}]`)).toBe(0);
  expect(app.count("role:button[More for acme-web]")).toBe(0);

  // B: Touch row height >= 44pt and uniform across project, top-level, child, and parent rows.
  const hProject = app.layout("id:sidebar-row:acme-web")!.height;
  const hTop = app.layout("id:sidebar-row:long-zh")!.height;
  const hChild = app.layout("id:sidebar-row:child-running")!.height;
  const hParent = app.layout("id:sidebar-row:parent-row")!.height;
  expect(hProject).toBeGreaterThanOrEqual(44);
  expect(hTop).toBeGreaterThanOrEqual(44);
  expect(hChild).toBeGreaterThanOrEqual(44);
  expect(hParent).toBeGreaterThanOrEqual(44);
  expect(hTop).toBe(hChild);
  expect(hChild).toBe(hParent);

  // C: Active/waiting/failed/unread children stay visible; two older children collapse.
  expect(app.count("id:sidebar-row:child-running")).toBe(1);
  expect(app.count("id:sidebar-row:child-waiting")).toBe(1);
  expect(app.count("id:sidebar-row:child-failed")).toBe(1);
  expect(app.count("id:sidebar-row:child-unread")).toBe(1);
  expect(app.count("id:sidebar-row:child-done-1")).toBe(0);
  expect(app.count("id:sidebar-row:child-done-2")).toBe(0);
  expect(app.count("role:button[2 more conversations]")).toBe(1);

  // Expand and re-collapse older children; persisted via FoldProvider,
  // without jumping scroll position or rebuilding unrelated sibling rows.
  const yBefore = app.layout("id:sidebar-row:long-zh")!.y;
  const siblingRenders = () => app.texts().find((t) => t.startsWith("renders:"));
  const rendersBefore = siblingRenders();
  expect(Number(rendersBefore?.split(":")[1])).toBeGreaterThan(0);
  const more = "id:sidebar-more:parent-row";
  expect(app.accessibility(more)?.expanded).toBe(false);
  expect(app.layout(more)!.height).toBeGreaterThanOrEqual(44);
  expect(app.layout(more)!.y).toBe(app.layout("id:sidebar-row:parent-row")!.y);
  await app.press(more);
  expect(app.accessibility(more)?.expanded).toBe(true);
  expect(app.texts()).toContain("no-action");
  expect(app.count("id:sidebar-row:child-done-1")).toBe(1);
  expect(app.count("id:sidebar-row:child-done-2")).toBe(1);
  expect(app.layout("id:sidebar-row:long-zh")!.y).toBe(yBefore);
  expect(siblingRenders()).toBe(rendersBefore);
  expect(app.texts().some((t) => t.includes('"parent-row:more":true'))).toBe(true);
  await app.press("id:sidebar-more:parent-row");
  expect(app.count("id:sidebar-row:child-done-1")).toBe(0);
  expect(app.layout("id:sidebar-row:long-zh")!.y).toBe(yBefore);
  expect(siblingRenders()).toBe(rendersBefore);
  expect(app.texts().some((t) => t.includes('"parent-row:more":false'))).toBe(true);

  await app.press("id:sidebar-title:parent-row");
  expect(app.texts()).toContain("parent-row");
  expect(app.accessibility(more)?.expanded).toBe(false);

  // A: Long-press on conversation row opens menu with full title at top.
  await app.longPress("id:sidebar-title:long-zh");
  await app.waitFor("id:sidebar-menu-title:long-zh");
  expect(app.count(`id:sidebar-menu-title:long-zh >> text:${longTitle}`)).toBe(1);
  expect(app.count("text:Rename")).toBe(1);
  await app.press("text:Rename");
  expect(app.texts()).toContain("rename-clicked");

  // A: Long-press on project row opens project menu with project name at top.
  await app.longPress("id:sidebar-project-name:acme-web");
  await app.waitFor("id:sidebar-menu-title:acme-web");
  expect(app.count("text:Open project")).toBe(1);
  await app.press("text:Open project");
  expect(app.texts()).toContain("project-menu-clicked");
});

touchTest("A+B+C on Duo outer screen (466x678): sheet sidebar long-press menu, 44pt rows, compact child list", async () => {
  const app = await open("fixtures/sidebar-duo-optimizations.tsx", {
    platform: "ios",
    width: 466,
    height: 678,
  });
  await app.press("role:button[Toggle Sidebar]");
  await app.waitFor("id:sidebar-row:long-zh");
  expect(app.count(`role:button[More for ${longTitle}]`)).toBe(0);
  expect(app.layout("id:sidebar-row:long-zh")!.height).toBeGreaterThanOrEqual(44);
  expect(app.layout("id:sidebar-row:child-running")!.height).toBe(
    app.layout("id:sidebar-row:long-zh")!.height,
  );
  expect(app.count("role:button[2 more conversations]")).toBe(1);
  await app.longPress("id:sidebar-title:long-zh");
  await app.waitFor("id:sidebar-menu-title:long-zh");
  expect(app.count(`id:sidebar-menu-title:long-zh >> text:${longTitle}`)).toBe(1);
});

test("Mac desktop preserves hover ellipsis button, 32pt rows, and no extra touch menu heading", async () => {
  const app = await open("fixtures/sidebar-duo-optimizations.tsx", {
    platform: "macos",
    width: 1024,
    height: 640,
  });
  await app.waitFor("id:sidebar-row:long-zh");
  expect(app.count(`role:button[More for ${longTitle}]`)).toBe(1);
  expect(app.layout("id:sidebar-row:long-zh")!.height).toBe(32);
  await app.hover("id:sidebar-row:long-zh");
  await app.press(`role:button[More for ${longTitle}]`);
  await app.waitFor("text:Rename");
  expect(app.count("id:sidebar-menu-title:long-zh")).toBe(0);
});
