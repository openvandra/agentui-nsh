// The front end on real agentui components (from the agentui checkout beside
// this repository; skipped without one): badge (useRender and cva),
// copy-button (state, an effect on its deps), collapsible (state set during
// render), separator (a primitive), and the answer key's pairing.
import assert from "node:assert/strict";
import { join } from "node:path";
import { before, describe, test } from "node:test";
import type { ComponentIR, FileIR, JsxIR, VariantsIR } from "../src/core/ir.ts";
import { createProject } from "../src/core/program.ts";
import { analyzeFile } from "../src/core/react.ts";
import { agentuiPack, agentuiTokens, agentuiUtilities, agentuiVariants } from "../src/packs/agentui/index.ts";
import { counterpart, reactConfig } from "../src/packs/agentui/project.ts";
import { shadcnPack } from "../src/packs/shadcn/index.ts";
import { agentuiRoot, skipTs } from "./setup.ts";

const files = ["src/components/ui/badge.tsx", "src/components/copy-button.tsx", "src/components/ui/collapsible.tsx", "src/components/ui/separator.tsx"];

describe("front end on agentui", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  const irs = new Map<string, FileIR>();
  const component = (file: string, name: string) => irs.get(file)!.decls.find((d) => d.name === name) as ComponentIR;
  before(() => {
    const config = reactConfig(agentuiRoot);
    const project = createProject(config, files.map((f) => join(agentuiRoot!, f)));
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    for (const f of project.files) irs.set(project.rel(f.fileName), analyzeFile(project, f, { packs }));
  });

  test("badge: cva variants and a useRender element", () => {
    const v = irs.get(files[0])!.decls.find((d) => d.kind === "variants") as VariantsIR;
    assert.ok(Object.keys(v.variants.variant).includes("success"));
    const badge = component(files[0], "Badge");
    const el = badge.returns[0].jsx as Extract<JsxIR, { k: "el" }>;
    assert.equal(el.tag, "span");
    assert.ok(el.attrs.some((a) => a.name === "render" && a.form === "render"));
    assert.ok(badge.blockers.some((b) => b.key === "polymorphic-render"));
    assert.ok(badge.blockers.every((b) => b.severity === "rule"));
  });

  test("copy-button: state becomes a signal, the reset an effect on its deps", () => {
    const c = component(files[1], "CopyButton");
    const state = c.hooks.find((h) => h.hook === "useState")!;
    assert.equal(state.scheme, "signal");
    assert.deepEqual(state.binds, ["result", "setResult"]);
    const effect = c.hooks.find((h) => h.hook === "useEffect")!;
    assert.deepEqual(effect.deps, ["result"]);
    assert.ok(c.locals.some((l) => l.name === "copied" && l.form === "derived"));
    assert.ok(c.blockers.some((b) => b.key === "dom-clipboard" && b.severity === "rule"));
  });

  test("collapsible: state set during render is the previous-value rule", () => {
    const c = component(files[2], "CollapsibleContent");
    assert.ok(c.blockers.some((b) => b.key === "render-phase-set-state" && b.severity === "rule"));
  });

  test("separator: a base-ui primitive mapped to a view", () => {
    const s = component(files[3], "Separator");
    const el = s.returns[0].jsx as Extract<JsxIR, { k: "el" }>;
    assert.equal(el.tagKind, "primitive");
    assert.equal(el.rule, "element:view() hairline");
  });

  test("each React file finds its port by name", () => {
    const ports = ["src/ui/badge.tsx", "src/components/copy-button.tsx", "src/ui/collapsible.tsx", "src/ui/separator.tsx", "src/components/agent-app.tsx"];
    assert.equal(counterpart("src/components/ui/badge.tsx", ports), "src/ui/badge.tsx");
    assert.equal(counterpart("src/components/copy-button.tsx", ports), "src/components/copy-button.tsx");
    assert.equal(counterpart("src/components/agent-app/agent-app.tsx", ports), "src/components/agent-app.tsx");
  });
});

describe("agentui's ContextMenu parts (api.json `held: \"menu\"`, `context`)", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  test("base-ui's ContextMenu parts are its Menu's; the Content is a context menu held by its element", async () => {
    const { emitFile } = await import("../src/core/rust/emit.ts");
    const { agentuiTarget } = await import("../src/packs/agentui/target.ts");
    const file = "src/components/ui/context-menu.tsx";
    const project = createProject(reactConfig(agentuiRoot), [join(agentuiRoot!, file)]);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === file)!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.filter((g) => g.kind === "todo").map((g) => g.what), []);
    assert.ok(!r.components.includes("ContextMenuTrigger") && !r.components.includes("ContextMenuPortal"));
    assert.ok(r.rust.includes("crate::popup::held_context_menu(crate::popup::HeldMenu { trigger: props.trigger,"));
    // Placed where it was asked for: the Content's side, align and offsets are not its props.
    assert.ok(!/pub side: Prop<ContextMenuSide>/.test(r.rust.split("pub fn ContextMenu(")[0].split("pub struct ContextMenuProps")[1]));
    assert.ok(r.rust.includes("nsh_base::menu_item()"));
  });
});

describe("agentui control rendering", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  const controls = ["select", "native-select", "input", "textarea", "checkbox", "alert", "drawer", "sidebar", "card", "button"];
  const rust = new Map<string, string>();
  before(async () => {
    const { emitFile } = await import("../src/core/rust/emit.ts");
    const { agentuiTarget } = await import("../src/packs/agentui/target.ts");
    const files = controls.map((name) => `src/components/ui/${name}.tsx`);
    const project = createProject(reactConfig(agentuiRoot), files.map((file) => join(agentuiRoot!, file)));
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    for (const [i, file] of files.entries()) {
      const source = project.files.find((x) => project.rel(x.fileName) === file)!;
      rust.set(controls[i], emitFile(analyzeFile(project, source, { packs }), agentuiTarget("test")).rust);
    }
  });
  test("the native menu uses the themed Select list with its own trigger placement", () => {
    assert.match(rust.get("native-select")!, /super::select::select_menu\(/);
    assert.doesNotMatch(rust.get("native-select")!, /\.cover\(/);
    assert.match(rust.get("select")!, /bg-popover.*text-popover-foreground/);
    assert.match(rust.get("select")!, /\.align\(Align::Center\)/);
  });
  test("field values, alert outlines and drawer edges use their theme tokens", () => {
    for (const field of ["input", "textarea"]) assert.match(rust.get(field)!, /\.text_color\(color::foreground\(\)\)/);
    assert.match(rust.get("alert")!, /\.border_color\(color::border\(\)\)/);
    for (const edge of ["t", "b", "l", "r"]) assert.match(rust.get("drawer")!, new RegExp(`border-border[^"]*border-${edge}\\b`));
  });
  test("a mixed checkbox has a visible dash indicator on the unfilled surface", () => {
    const checkbox = rust.get("checkbox")!;
    assert.match(checkbox, /props\.indeterminate\.get\(\)\s*\|\|\s*props\.checked\.get\(\)/);
    assert.match(checkbox, /if props\.indeterminate\.get\(\)\s*\{\s*IconTone::Default/);
    assert.match(checkbox, /if props\.indeterminate\.get\(\)\s*\{\s*IconName::MinusSign\s*\}\s*else\s*\{\s*IconName::Tick02\s*\}/);
  });
  test("the provider clips the translated offcanvas panel at the story boundary", () => {
    const provider = rust.get("sidebar")!.split("pub fn SidebarProvider(")[1].split("pub fn Sidebar(")[0];
    assert.match(provider, /\.overflow_hidden\(\)/);
  });
  test("buttons take their intrinsic width inside a card without shrinking block content", () => {
    const content = rust.get("card")!.split("pub fn CardContent(")[1].split("pub fn CardFooter(")[0];
    assert.doesNotMatch(content, /\.items_start\(\)/);
    assert.match(rust.get("button")!, /if in_card_content\s*\{\s*s\.self_start\(\)/);
  });
});

async function shadcnSrcRoot(repoRoot: string): Promise<string> {
  const { execFileSync } = await import("node:child_process");
  const { dirname } = await import("node:path");
  const raw = execFileSync("cargo", ["metadata", "--locked", "--format-version", "1"], {
    cwd: repoRoot,
    encoding: "utf8",
    maxBuffer: 32 * 1024 * 1024,
  });
  const meta = JSON.parse(raw) as { packages: { name: string; manifest_path: string }[] };
  const pkg = meta.packages.find((p) => p.name === "shadcn-nsh");
  return pkg ? join(dirname(pkg.manifest_path), "src") : join(repoRoot, "crates", "agentui", "src");
}

describe("another module's held parts wrapped (agentui's Menubar on DropdownMenu's)", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  test("its Trigger the button it renders, its Content the held menu, its classes the popup's", async () => {
    const { readFileSync } = await import("node:fs");
    const { repoRoot } = await import("../src/packs/agentui/project.ts");
    const uiSrc = await shadcnSrcRoot(repoRoot);
    const text = readFileSync(join(uiSrc, "ui", "menubar.rs"), "utf8");
    // A generated module: compiled by the crate's build (cargo test), read here for its shape.
    const trigger = text.split("pub fn MenubarTrigger(")[1].split("\n}")[0];
    assert.match(trigger, /crate::press::button\(\)[\s\S]*?\.expanded\(\|s\| s\.bg\(color::muted\(\)\)\)/);
    const press = readFileSync(join(uiSrc, "press.rs"), "utf8");
    assert.match(press, /fn button\(\) -> nsh_base::ButtonElement \{\s*control\(nsh_base::button\(\)\)/);
    assert.ok(text.includes("super::dropdown_menu::dropdown_menu()"));
    assert.ok(text.includes('"min-w-36 rounded-lg bg-popover p-1 text-popover-foreground shadow-md {}"'));
    // `data-variant={variant}` over DropdownMenuItem's own `variant`: passed on.
    assert.ok(text.includes(".variant(props.variant)"));
    assert.ok(!text.includes("todo!("));
  });
});

describe("agentui's connection parts (area-shell.ts, api.json `rewrite`)", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  test("labels through a context, a line of facts, the icons' classes, a cut address", async () => {
    const { readFileSync } = await import("node:fs");
    const { repoRoot } = await import("../src/packs/agentui/project.ts");
    const uiSrc = await shadcnSrcRoot(repoRoot);
    const text = readFileSync(join(repoRoot, "crates", "agentui", "src", "components", "connection.rs"), "utf8");
    // A generated module: compiled by the crate's build (cargo test), read here for its shape.
    assert.ok(!text.includes("todo!("));
    assert.ok(text.includes("pub struct ConnectionContext(pub Memo<ConnectionLabels>);"));
    assert.ok(text.includes("pub labels: Prop<PartialConnectionLabels>,"));
    // `labels[status]`: a match on the status.
    assert.ok(text.includes("ConnectionStatusStatus::Rejected => o.rejected.clone(),"));
    // `React.Children.toArray(children).length === 0`: the app's `isEmpty`, or no children.
    assert.ok(text.includes("pub is_empty: Prop<bool>,") && text.includes("props.is_empty.get() || props.children.get().is_empty()"));
    // The icons' classes their holder gives.
    assert.ok(/glyph_stroked\(move \|\| IconName::Alert02, None, "2"\)\s*\.mt_0p5\(\)/.test(text));
    assert.ok(text.includes("glyph_stroked(move || IconName::SquareLock02, Some(IconTone::Muted), \"2\")"));
    // `<code>`: a text in the mono font, cut short unless whole; whether it is cut, its measured width.
    assert.ok(text.includes("crate::shell::text_cut::mono_cut("));
    assert.ok(text.includes(".on_layout(move |b: &Bounds<Points>| code_width.set(b.size.width.0))"));
    // The expand button: `aria-expanded` the Button's expanded state, `aria-controls` the address's ref.
    assert.ok(text.includes(".expanded(move || Some(whole.get()))") && text.includes(".accessibility_controls(Some(code))"));
    const button = readFileSync(join(uiSrc, "ui", "button.rs"), "utf8");
    // `aria-pressed` a toggle's pressed state (crate::press), `aria-current` selected.
    assert.ok(button.includes(".pressed(props.pressed)") && button.includes(".selected(props.current)") && button.includes(".expanded(props.expanded)"));
    // The toast's swipes by place, each place's list (the row takes the one along the stack).
    const toast = readFileSync(join(uiSrc, "ui", "toast.rs"), "utf8");
    assert.ok(/&\[\s*nsh_base::SwipeDirection::Down,\s*nsh_base::SwipeDirection::Right,?\s*\]/.test(toast));
    // NavigationMenuContent: delegates to runtime::navigation_menu for shared popup coordination (0ms hover switch while open, 50ms when closed).
    const nav = readFileSync(join(uiSrc, "ui", "navigation_menu.rs"), "utf8");
    assert.match(nav, /crate::(?:runtime|shell)::navigation_menu::provide\(\);/);
    assert.match(nav, /crate::(?:runtime|shell)::navigation_menu::content\(/);
    assert.match(nav, /crate::(?:runtime|shell)::navigation_menu::close_active\(\);/);
    // A named group's state (`group-hover/menu-item:`) is nsh's named group variant, its marker
    // on the part that names it; `pointer-fine:` the desktop's idiom.
    const sidebar = readFileSync(join(uiSrc, "ui", "sidebar.rs"), "utf8");
    assert.ok(sidebar.includes('.group_named("menu-item")'));
    assert.ok(sidebar.includes('.group_hover_named("menu-item", |s| s.opacity(1.0))'));
    assert.ok(sidebar.includes("props.show_on_hover.get() && matches!(idiom(), Idiom::Desktop)"));
    // `peer-data-[variant=inset]:` on the inset: the provider's count of its inset sidebars.
    assert.ok(sidebar.includes('let peer_variant_inset = crate::has::read("variant=inset");'));
    assert.ok(sidebar.includes("peer_variant_inset.is_some_and(|n| n.get() > 0)"));
    // A list item's label is one text its `truncate` cuts.
    assert.ok(/text\(""\)\s*\.flex_shrink\(1\.0\)\s*\.style_with\(move \|s\| \{\s*let s = s\s*\.w_full\(\)\s*\.truncate\(\)/.test(text));
  });
});
