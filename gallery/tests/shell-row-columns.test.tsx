// Mixed rows keep trailing columns stable in both reading directions:
// project actions share the row-end column with conversation marks and status,
// and revealing a conversation's "More" menu on desktop never shifts other items.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const modes = (await isHeadless()) ? ["hover", "focus", "touch"] : ["hover", "focus"];
for (const rtl of [false, true]) {
  for (const mode of modes)
    test(`Tree RowEndsInColumns${rtl ? "RightToLeft" : ""} keeps trailing columns aligned without shifting conversation items under ${mode}`, async () => {
      const app = await open(`fixtures/shell-row-columns${rtl ? "-rtl" : ""}.tsx`, {
        platform: "macos",
        width: 1200,
        height: 800,
        ...(mode === "touch" ? { modules: { nsh: { platform: { os: "ios", idiom: "pad" } } } } : {}),
      });
      // Keep DOM tab order so keyboard focus advances sequentially without wrapping.
      const rows = [
        { id: "web", name: "web", project: true },
        { id: "ship", name: "Ship the web app", status: "Running" },
        { id: "tests", name: "Run the web tests", status: "Needs you" },
        { id: "docs", name: "Write the docs", status: "Unread" },
        { id: "plain", name: "Plan the release" },
        { id: "api", name: "api", project: true, status: "Running" },
        { id: "app", name: "app", project: true },
        { id: "sync", name: "Review cache sync" },
      ];
      const distance = (box: { x: number; width: number }, b: { x: number; width: number }) =>
        rtl ? b.x + b.width / 2 - box.x : box.x + box.width - b.x - b.width / 2;

      const moreColumn: number[] = [];
      const markColumn: number[] = [];
      const statusColumn: number[] = [];

      for (const row of rows) {
        const box = app.layout(`id:sidebar-row:${row.id}`)!;
        const markBefore = row.project ? undefined : app.layout(`id:sidebar-mark:${row.id}`)!;
        const statusBefore = row.project ? undefined : app.layout(`id:sidebar-status:${row.id}`)!;
        const titleBefore = row.project ? undefined : app.layout(`id:sidebar-title:${row.id}`)!;
        if (markBefore && statusBefore) {
          const time = app.layout(`id:sidebar-time:${row.id}`)!;
          expect(distance(box, statusBefore)).toBeGreaterThan(distance(box, markBefore));
          expect(distance(box, markBefore)).toBeGreaterThan(distance(box, time));
          markColumn.push(distance(box, markBefore));
          statusColumn.push(distance(box, statusBefore));
          expect(
            Math.abs(markBefore.y + markBefore.height / 2 - statusBefore.y - statusBefore.height / 2),
          ).toBeLessThanOrEqual(1);
        }

        if (mode === "touch") {
          expect(app.count(`role:button[More for ${row.name}]`)).toBe(0);
          continue;
        }
        if (mode === "hover") await app.hover(`id:sidebar-row:${row.id}`);
        if (mode === "focus") {
          for (
            let steps = 0;
            (app.viewStyle(`role:button[More for ${row.name}]`)?.opacity ?? 0) < 0.5 && steps < 80;
            steps++
          )
            await app.keyboard.press("tab");
        }
        const more = app.layout(`role:button[More for ${row.name}]`)!;
        moreColumn.push(distance(box, more));
        if (row.project) {
          const second = app.layout(`role:button[New conversation in ${row.name}]`)!;
          expect(Math.abs(more.y + more.height / 2 - second.y - second.height / 2)).toBeLessThanOrEqual(1);
          expect(Math.round(distance(box, second) - distance(box, more))).toBe(28);
        } else {
          const markAfter = app.layout(`id:sidebar-mark:${row.id}`)!;
          const statusAfter = app.layout(`id:sidebar-status:${row.id}`)!;
          const titleAfter = app.layout(`id:sidebar-title:${row.id}`)!;
          // The time gives way to the action without moving the title or covering either mark.
          expect(markAfter.x).toBe(markBefore!.x);
          expect(statusAfter.x).toBe(statusBefore!.x);
          expect(titleAfter.x).toBe(titleBefore!.x);
          expect(titleAfter.width).toBe(titleBefore!.width);
          expect(distance(box, more) + more.width / 2).toBeLessThan(distance(box, markAfter) - markAfter.width / 2);
          expect(app.viewStyle(`id:sidebar-time:${row.id}`)?.effectiveOpacity).toBe(0);
          expect(app.viewStyle(`id:sidebar-status:${row.id}`)?.effectiveOpacity).toBe(1);
          expect(Math.abs(more.y + more.height / 2 - statusAfter.y - statusAfter.height / 2)).toBeLessThanOrEqual(1);
        }
      }

      for (const column of [moreColumn, markColumn, statusColumn]) {
        for (const value of column) expect(Math.abs(value - column[0]!)).toBeLessThanOrEqual(1);
      }
    });
}
