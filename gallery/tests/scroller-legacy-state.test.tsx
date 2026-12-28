import { expect, open, test } from "nsh/test";

test("native MessageScrollerButton accepts 0.1.42 state objects without intent or following", async () => {
  using app = await open("./fixtures/scroller-legacy-state.tsx", {
    platform: "macos",
    width: 640,
    height: 400,
  });
  await app.waitFor("role:button[Scroll to end]");
  await app.press("role:button[Scroll to end]");
  await app.waitFor("text:pressed:1");
  expect(app.texts()).toContain("pressed:1");
});
