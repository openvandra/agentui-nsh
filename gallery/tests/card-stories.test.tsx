// Card source size stories verify shared insets and header actions beside long content.
// agentui's card edge is a ring (`ring-1`), which takes no room: the insets are the spacing
// alone, where the TSX library's 1pt border added one.
import { test, open, expect } from "nsh/test";
for (const [size, inset] of [
  ["default", 16],
  ["sm", 12],
] as const) {
  test(`${size} card shares header content and footer insets`, async () => {
    const app = await open("fixtures/card-stories.tsx", { platform: "macos" });
    const card = app.layout(`id:card-${size}`)!,
      title = app.layout(`text:${size} card`)!,
      content = app.layout(`text:${size} content`)!,
      action = app.layout(`id:action-${size}`)!;
    expect(Math.round(title.x - card.x)).toBe(inset);
    expect(content.x).toBe(title.x);
    expect(action.x).toBe(title.x);
    expect(Math.round(card.x + card.width - action.x - action.width)).toBe(inset);
    expect(content.y).toBeGreaterThan(title.y + title.height);
    expect(action.y).toBeGreaterThan(content.y + content.height);
    await app.press(`id:action-${size}`);
    expect(app.texts()).toContain(`Result: ${size}`);
  });
}
test("card content sizes an inline button to its label but respects a full-width button", async () => {
  const app = await open("fixtures/card-stories.tsx", { platform: "macos" });
  const button = app.layout("id:settings")!;
  const label = app.layout("id:settings >> text:Settings")!;
  const full = app.layout("id:full-settings")!;
  expect(button.x).toBe(app.layout("text:Card with action")!.x);
  expect(button.width - label.width).toBeGreaterThanOrEqual(24);
  expect(button.width - label.width).toBeLessThanOrEqual(28);
  expect(full.x).toBe(button.x);
  expect(full.width).toBe(384 - 2 * 16);
  expect(app.layout("id:card-block")!.width).toBe(full.width);
  await app.press("id:settings");
  expect(app.texts()).toContain("Result: Settings opened");
});
test("card header action clears long title and description and remains operable", async () => {
  const app = await open("fixtures/card-stories.tsx", { platform: "macos" });
  const action = app.layout("id:details")!,
    title = app.layout("text:A long title for the workspace configuration card")!,
    description = app.layout("text:Review the configuration before continuing with this workspace.")!;
  expect(title.x + title.width).toBeLessThanOrEqual(action.x);
  expect(description.x + description.width).toBeLessThanOrEqual(action.x);
  expect(action.y).toBeLessThan(title.y + title.height);
  await app.press("id:details");
  expect(app.texts()).toContain("Result: Details opened");
});
