// Both platforms retain the theme overlay. The Rust mount test in ui_primitives.rs
// also checks the 4pt blur and the mask that prevents AppKit adding a material tint.
import { test, open, expect } from "nsh/test";
import { supportsIos } from "./target";
test("modal backdrops retain the overlay tint on macOS", async () => {
  using mac = await open("./fixtures/backdrop-tint.tsx", { platform: "macos" });
  expect(mac.viewStyle("id:dlg:backdrop")?.backgroundColor).toBeTruthy();
});
const phoneTest = (await supportsIos()) ? test : test.skip;
phoneTest("modal backdrops retain the overlay tint on iOS", async () => {
  using phone = await open("./fixtures/backdrop-tint.tsx", { platform: "ios" });
  expect(phone.viewStyle("id:dlg:backdrop")?.backgroundColor).toBeTruthy();
});
