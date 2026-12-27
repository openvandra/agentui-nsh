import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";

const touchTest = (await isHeadless()) ? test : test.skip;

const cases = [
  { id: "short-row", title: "Quick check", running: false },
  { id: "long-zh", title: "项目构建流水线自动回归测试与端到端性能基线核对任务记录", running: false },
  {
    id: "long-en",
    title: "Investigate distributed cache invalidation across regional worker queues",
    running: false,
  },
  {
    id: "long-zh-run",
    title: "整页刷新滚动位置丢失与状态同步边界条件排查跟进记录",
    running: true,
  },
  {
    id: "long-en-run",
    title: "Streaming response backpressure recovery and reconnect checkpoint verification",
    running: true,
  },
  { id: "parent-row", title: "Acme Workspace", running: false },
  {
    id: "depth-3",
    title: "第三层缩进长标题：确认省略号与右侧转圈和更多按钮互不重叠",
    running: true,
  },
] as const;

async function assertNoOverlap(app: Awaited<ReturnType<typeof open>>) {
  for (const row of cases) {
    const title = app.layout(`id:sidebar-title:${row.id}`)!;
    const box = app.layout(`id:sidebar-row:${row.id}`)!;
    expect(app.count(`role:button[More for ${row.title}]`)).toBe(0);
    expect(title).toBeDefined();
    expect(box).toBeDefined();
    expect(title.width).toBeGreaterThan(0);
    // Touch rows reserve space for status, with the menu available on hold.
    expect(title.x + title.width).toBeLessThanOrEqual(box.x + box.width);
    if (row.running) {
      const status = app.layout(`id:sidebar-row:${row.id} >> role:image[Running]`)!;
      expect(status).toBeDefined();
      // Title box must end before the spinner, and the spinner inside the row.
      expect(title.x + title.width).toBeLessThanOrEqual(status.x);
      expect(status.x + status.width).toBeLessThanOrEqual(box.x + box.width);
    }
  }
  // Parent row with icon must not paint the fold chevron on top of its icon on touch,
  // while tapping the icon area still folds and unfolds its children.
  const foldSel = "role:button[Hide 3 conversations under Acme Workspace]";
  expect(app.count(foldSel)).toBe(1);
  expect(app.viewStyle(foldSel)?.effectiveOpacity).toBe(0);
  await app.press(foldSel);
  expect(app.count("id:sidebar-row:depth-3")).toBe(0);
  await app.press("role:button[Show 3 conversations under Acme Workspace]");
  expect(app.count("id:sidebar-row:depth-3")).toBe(1);
}

touchTest("Duo inner screen (951x669) truncates titles clear of spinner and row edge without overlapping fold chevron", async () => {
  const app = await open("fixtures/sidebar-touch-layout.tsx", {
    platform: "ios",
    width: 951,
    height: 669,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.waitFor("id:sidebar-title:depth-3");
  await assertNoOverlap(app);
});

touchTest("Duo outer screen (466x678) truncates titles clear of spinner and row edge without overlapping fold chevron", async () => {
  const app = await open("fixtures/sidebar-touch-layout.tsx", {
    platform: "ios",
    width: 466,
    height: 678,
  });
  await app.press("role:button[Toggle Sidebar]");
  await app.waitFor("id:sidebar-title:depth-3");
  await assertNoOverlap(app);
});
