import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";

const rail = "id:agent-app-rail";
const toggle = "role:button[Show labels]";
const desktop = () => open("./fixtures/rail-labels.tsx", { platform: "macos", width: 912, height: 768 });

test("Rail Labels moves the sidebar with the column and keeps the current area", async () => {
  const app = await desktop();
  await app.setViewport(1280, 768);
  const aligned = (width: number) => {
    const column = app.layout(rail)!;
    expect(column.width).toBe(width);
    expect(app.layout("id:agent-app-sidebar-bar")!.x).toBe(column.x + width + 8);
  };
  aligned(192);
  expect(app.count(`${rail} >> text:Acme`)).toBe(1);
  expect(app.layout("role:image[Acme]")!.width).toBe(24);
  expect(app.count("role:link[Chat] >> text:Chat")).toBe(1);
  expect(app.count("id:agent-app-rail-footer >> text:Settings")).toBe(1);
  const current = app.viewStyle("role:link[Chat]")?.backgroundColor;
  expect(current).toBeTruthy();
  await app.press("role:link[Files]");
  await app.press(toggle);
  aligned(48);
  expect(app.count("role:link[Chat] >> text:Chat")).toBe(0);
  expect(app.count("role:header[Files]")).toBe(1);
  expect(String(app.accessibility(toggle)?.pressed)).toBe("false");
  await app.press(toggle);
  aligned(192);
  expect(app.count("role:link[Files] >> text:Files")).toBe(1);
  expect(app.viewStyle("role:link[Files]")?.backgroundColor).toBe(current);
  expect(app.viewStyle("role:link[Chat]")?.backgroundColor === current).toBe(false);
});

test("Rail FoldedLabels opens the sheet at the column edge and restores the sidebar", async () => {
  const app = await desktop();
  const column = app.layout(rail)!;
  expect(column.width).toBe(192);
  expect(app.viewStyle(rail)!.backgroundColor).toBe(app.viewStyle("id:agent-app")!.backgroundColor);
  expect(app.count("id:agent-app-rail-controls >> text:New conversation")).toBe(1);
  await app.press("role:button[New conversation]");
  expect(app.texts()).toContain("Conversations created: 1");
  await app.press(`${rail} >> role:button[Toggle Sidebar]`);
  await app.waitFor("role:dialog");
  const navigation = app.layout("id:agent-app-sidebar-navigation")!;
  expect(navigation.x).toBe(column.x + column.width);
  expect(navigation.clipped).toBe(false);
  // Keep the open sheet inside the viewport even when the labelled rail
  // takes up more than a quarter of the window.
  for (const width of [650, 512, 480, 912]) {
    await app.setViewport(width, 768);
    const panel = app.layout("id:agent-app-sidebar-navigation")!;
    expect(panel.x).toBe(192);
    expect(panel.width + 1).toBe(Math.min(384, width - panel.x));
    expect(panel.clipped).toBe(false);
  }
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:dialog") === 0);
  await app.press(toggle);
  expect(app.layout(rail)!.width).toBe(48);
  expect(app.count("id:agent-app-rail-controls")).toBe(0);
  expect(app.layout("id:agent-app-sidebar-bar")!.x).toBe(56);
});

test("Rail LongLabels hints only clipped names on hover and keyboard focus", async () => {
  const app = await desktop();
  const files = "Files in the shared project folders";
  const create = "New conversation in this workspace";
  await app.hover("role:link[Files]");
  await app.wait(350);
  expect(app.count("text:Files")).toBe(1);
  expect(app.count("text:/files")).toBe(0);
  await app.press("role:button[Use long names]");
  await app.hover(`role:link[${files}]`);
  await app.waitFor(`text:${files}`);
  await app.waitUntil(() => app.count(`text:${files}`) === 2);
  expect(app.count("text:/files")).toBe(0);
  await app.hover("role:header[Chat]");
  await app.waitUntil(() => app.count(`text:${files}`) === 1);
  for (let i = 0; i < 10 && app.count(`text:${create}`) === 1; i++) {
    await app.keyboard.press("tab");
    await app.wait(250);
  }
  expect(app.count(`text:${create}`)).toBe(2);
  await app.keyboard.press("tab");
  await app.wait(250);
  expect(app.count(`text:${create}`)).toBe(1);
  expect(app.count(`${rail} >> text:Chat`)).toBe(1);
  await app.keyboard.press("tab");
  await app.waitUntil(() => app.count(`text:${files}`) === 2);
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count(`text:${files}`) === 1);
});

const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("Rail PhoneLabels keeps names below icons in the sheet and closes on navigation", async () => {
  const app = await open("./fixtures/rail-labels.tsx", { platform: "ios", width: 390, height: 844 });
  expect(app.count(rail)).toBe(0);
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:navigation[Areas]")).toBe(1);
  expect(app.layout("role:link[Files] >> text:Files")!.width).toBeGreaterThan(1);
  expect(app.count("role:image[Acme]")).toBe(0);
  await app.press("role:link[Files]");
  await app.waitFor("role:dialog", { state: "gone" });
  expect(app.count("role:header[Files]")).toBe(1);
});
