import { expect, open, test, type App } from "nsh/test";
import { isHeadless } from "./target";

const touchTest = (await isHeadless()) ? test : test.skip;

const allRowIds = [
  "folded-parent",
  "folded-own-status",
  "folded-quiet-error",
  "running-long",
  "selected-idle",
  "plain-idle",
  "unread-row",
  "nested-parent",
  "nested-child",
  "nested-grandchild",
  "nested-grandchild-idle",
  "folded-timed",
  "marked-row",
  "toggle-row",
] as const;

// Expected status mark label per row:
// - Own status uses its own label (and takes priority over collapsed children).
// - Rollup from collapsed children uses the subconversation label.
// - Viewed child failures (localStatus) do not roll up to the parent.
const statusMarks: Record<string, string> = {
  "folded-parent": "A subconversation needs you",
  "folded-own-status": "Running",
  "running-long": "Running",
  "unread-row": "Unread",
  "nested-parent": "Failed",
  "nested-child": "Running",
  "nested-grandchild": "Needs you",
  "folded-timed": "Needs you",
  "marked-row": "Running",
};

function rightEdge(box: { x: number; width: number }) {
  return box.x + box.width;
}

function assertStatusColumnAligned(app: App) {
  const firstSlot = app.layout(`id:sidebar-status:${allRowIds[0]}`)!;
  expect(firstSlot).toBeDefined();
  const expectedRight = rightEdge(firstSlot);

  for (const id of allRowIds) {
    const slot = app.layout(`id:sidebar-status:${id}`)!;
    expect(slot).toBeDefined();
    expect(Math.abs(rightEdge(slot) - expectedRight)).toBeLessThanOrEqual(0.5);

    const title = app.layout(`id:sidebar-title:${id}`)!;
    expect(title).toBeDefined();
    expect(title.width).toBeGreaterThan(0);
    expect(rightEdge(title)).toBeLessThanOrEqual(slot.x);

    const markLabel = statusMarks[id];
    if (markLabel) {
      const mark = app.layout(`id:sidebar-status:${id} >> role:image[${markLabel}]`)!;
      expect(mark).toBeDefined();
      expect(Math.abs(rightEdge(mark) - expectedRight)).toBeLessThanOrEqual(0.5);
    } else {
      expect(app.count(`id:sidebar-status:${id} >> role:image`)).toBe(0);
    }
  }

  // Folded disclosures remain separate from the status, mark and time columns.
  for (const id of ["folded-parent", "folded-own-status", "folded-quiet-error", "folded-timed"]) {
    const foldedStatus = app.layout(`id:sidebar-status:${id}`)!;
    const foldedMore = app.layout(`id:sidebar-more:${id}`)!;
    const foldedTitle = app.layout(`id:sidebar-title:${id}`)!;
    expect(foldedMore).toBeDefined();
    expect(foldedMore.clipped).toBe(false);
    expect(rightEdge(foldedTitle)).toBeLessThanOrEqual(foldedMore.x);
    expect(rightEdge(foldedMore)).toBeLessThan(foldedStatus.x);
  }

  // From the title outwards: disclosure, status, optional mark, time.
  const timedText = app.layout("text:12/28 18:30")!;
  expect(timedText.x).toBeGreaterThan(expectedRight);
  const locMark = app.layout("id:sidebar-mark:marked-row")!;
  const locStatus = app.layout("id:sidebar-status:marked-row")!;
  expect(locMark.x).toBeGreaterThan(rightEdge(locStatus));
  expect(rightEdge(locMark)).toBeLessThan(timedText.x);

  return expectedRight;
}

for (const windowWidth of [1024, 900]) {
  test(`desktop sidebar (window ${windowWidth}px) aligns status column, distinguishes own vs subconversation status, and keeps localStatus off parent`, async () => {
    const app = await open("fixtures/sidebar-status-alignment.tsx", {
      platform: "macos",
      width: windowWidth,
      height: 760,
    });
    await app.setColorScheme("dark");
    await app.waitFor("id:sidebar-status:toggle-row");
    expect(app.count("role:button[10 more conversations]")).toBe(1);
    expect(
      app.count(
        "role:button[Release checklist and autumn rollout A subconversation needs you]",
      ),
    ).toBe(1);
    expect(
      app.count("role:button[Coordinator running with waiting child Running]"),
    ).toBe(1);
    expect(app.count("role:button[Parent with viewed child failure]")).toBe(1);

    const expectedRight = assertStatusColumnAligned(app);

    // Expanding `folded-quiet-error` reveals the viewed failed child still showing Failed on itself.
    await app.press("id:sidebar-more:folded-quiet-error");
    await app.waitFor("id:sidebar-row:seen-error-child");
    const childFailMark = app.layout("id:sidebar-status:seen-error-child >> role:image[Failed]")!;
    expect(childFailMark).toBeDefined();
    expect(Math.abs(rightEdge(childFailMark) - expectedRight)).toBeLessThanOrEqual(0.5);
    await app.press("id:sidebar-more:folded-quiet-error");
    await app.waitUntil(() => app.count("id:sidebar-row:seen-error-child") === 0);

    // Toggling status on a long-title row must not move its title or status slot.
    const titleBefore = app.layout("id:sidebar-title:toggle-row")!;
    const slotBefore = app.layout("id:sidebar-status:toggle-row")!;
    await app.press("id:toggle-status");
    await app.waitFor("id:sidebar-status:toggle-row >> role:image[Running]");
    const titleAfter = app.layout("id:sidebar-title:toggle-row")!;
    const slotAfter = app.layout("id:sidebar-status:toggle-row")!;
    expect(titleAfter.x).toBe(titleBefore.x);
    expect(titleAfter.width).toBe(titleBefore.width);
    expect(rightEdge(slotAfter)).toBe(rightEdge(slotBefore));
    await app.press("id:toggle-status");
    await app.waitUntil(
      () => app.count("id:sidebar-status:toggle-row >> role:image[Running]") === 0,
    );

    // Hovering a row reveals "More" without shifting title, disclosure, or status column,
    // and hovering "More" displays the row's status text as its tooltip.
    for (const target of [
      {
        id: "folded-parent",
        title: "Release checklist and autumn rollout",
        hasMore: true,
        tooltip: "A subconversation needs you",
      },
      {
        id: "folded-own-status",
        title: "Coordinator running with waiting child",
        hasMore: true,
        tooltip: "Running",
      },
      {
        id: "running-long",
        title: "Merge pipeline artifacts, asset manifest, and deploy verification",
        hasMore: false,
        tooltip: "Running",
      },
      {
        id: "selected-idle",
        title: "Service configuration officer",
        hasMore: false,
        tooltip: undefined,
      },
    ]) {
      const restTitle = app.layout(`id:sidebar-title:${target.id}`)!;
      const restSlot = app.layout(`id:sidebar-status:${target.id}`)!;
      const restMore = target.hasMore ? app.layout(`id:sidebar-more:${target.id}`)! : undefined;

      const menuSel = `role:button[More for ${target.title}]`;
      await app.hover(menuSel);
      await app.wait(250);

      const hoverTitle = app.layout(`id:sidebar-title:${target.id}`)!;
      const hoverSlot = app.layout(`id:sidebar-status:${target.id}`)!;
      const menu = app.layout(menuSel)!;
      expect(hoverTitle.x).toBe(restTitle.x);
      expect(hoverTitle.width).toBe(restTitle.width);
      expect(Math.abs(rightEdge(hoverSlot) - expectedRight)).toBeLessThanOrEqual(0.5);
      expect(hoverSlot.x).toBe(restSlot.x);
      expect(app.viewStyle(`id:sidebar-status:${target.id}`)?.effectiveOpacity).toBe(1);
      expect(app.viewStyle(`id:sidebar-time:${target.id}`)?.effectiveOpacity).toBe(0);
      expect(rightEdge(hoverSlot)).toBeLessThan(menu.x);
      expect(app.viewStyle(menuSel)?.effectiveOpacity).toBe(1);
      expect(app.accessibility(menuSel)?.name).toBe(`More for ${target.title}`);
      if (target.tooltip) {
        await app.waitFor(`text:${target.tooltip}`);
        expect(app.count(`text:${target.tooltip}`)).toBe(1);
      } else {
        expect(app.count("role:tooltip")).toBe(0);
      }
      if (restMore) {
        const hoverMore = app.layout(`id:sidebar-more:${target.id}`)!;
        expect(hoverMore.x).toBe(restMore.x);
        expect(hoverMore.width).toBe(restMore.width);
        expect(rightEdge(hoverMore)).toBeLessThanOrEqual(menu.x);
      }
    }

    // Selecting the folded parent keeps the status column and disclosure aligned.
    await app.hover("id:outside-target");
    await app.press("id:select-folded");
    await app.wait(100);
    assertStatusColumnAligned(app);
  }, 60000);
}

test("a long time leaves room for other titles and the fold button", async () => {
  const app = await open("fixtures/sidebar-status-alignment.tsx", {
    platform: "macos",
    width: 1024,
    height: 760,
  });
  const time = () => app.layout("id:sidebar-time:folded-timed")!;
  const original = time().width;
  await app.press("id:toggle-time");
  await app.waitUntil(() => time().width > original);
  const title = app.layout("id:sidebar-title:folded-timed")!;
  const disclosure = app.layout("id:sidebar-more:folded-timed")!;
  expect(time().clipped).toBe(false);
  expect(time().width).toBe(96);
  expect(title.width).toBeGreaterThan(0);
  expect(rightEdge(title)).toBeLessThanOrEqual(disclosure.x);
  expect(rightEdge(disclosure)).toBeLessThan(app.layout("id:sidebar-status:folded-timed")!.x);
  expect(app.layout("id:sidebar-title:toggle-row")!.width).toBeGreaterThan(80);
  await app.press("id:toggle-time");
  await app.waitUntil(() => time().width === original);
});

touchTest("phone sidebar sheet keeps status column aligned and disclosure left of status", async () => {
  const app = await open("fixtures/sidebar-status-alignment.tsx", {
    platform: "ios",
    width: 390,
    height: 844,
  });
  await app.setColorScheme("dark");
  await app.press("role:button[Toggle Sidebar]");
  await app.waitFor("id:sidebar-status:toggle-row");
  assertStatusColumnAligned(app);
  expect(app.layout("id:sidebar-more:folded-parent")!.height).toBeGreaterThanOrEqual(44);
  expect(app.count("role:button[More for Release checklist and autumn rollout]")).toBe(0);
});
