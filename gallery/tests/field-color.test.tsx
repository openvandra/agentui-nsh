import { expect, open, test } from "nsh/test";

// Fields and a page's title take the colour of what they are in. The runner
// does not tell a field's colour, so the title stands for both.
test("what sets no colour of its own reads on a dark page", async () => {
  using app = await open("./fixtures/field-color.tsx", {
    platform: "macos",
    colorScheme: "dark",
    width: 1100,
    height: 760,
  });
  await app.waitFor("id:anonymous-link");
  const { color } = app.spanStyle("text:Shared conversations");
  expect(Number.parseInt(color?.slice(1, 3) ?? "00", 16)).toBeGreaterThan(200);
});
