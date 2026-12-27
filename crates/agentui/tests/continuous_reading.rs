//! Reader regressions at the boundaries of large inputs.
use agentui::{components, ui};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut cfg = EngineConfig::new(root);
    cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
    cfg.environment.os = nsh_core::platform::Os::MacOs;
    cfg.viewport = Size::new(px(800.), px(2600.));
    Headless::start(cfg).unwrap()
}
#[component]
fn EditorFile() -> impl IntoElement {
    components::code_viewer()
        .name(Some("file.rs".into()))
        .code(format!("fn open() {{\n{}}}\n", "    run();\n".repeat(60)))
}
#[test]
fn files_use_one_editor_with_global_lines_and_folds() {
    let mut app = start::<EditorFile>();
    app.wait_for("id:code-editor").unwrap();
    assert_eq!(app.screen().count("id:file-next").unwrap(), 0);
}
#[component]
fn Code() -> impl IntoElement {
    view().w_full().child(
        ui::code_block().test_id("large").lines(Some(12)).child(
            ui::code_block_content()
                .line_numbers(true)
                .text(Some(SharedString::from("run();\n".repeat(900)))),
        ),
    )
}
#[test]
fn one_fold_control_then_a_continuous_virtual_list() {
    let mut app = start::<Code>();
    app.wait_for("Show all").unwrap();
    assert_eq!(app.screen().count("id:source-next").unwrap(), 0);
    app.press("text:Show all").unwrap();
    app.wait_for("id:large:chunks:chunk-0").unwrap();
}
#[component]
fn Prose() -> impl IntoElement {
    components::markdown().children(format!(
        "## North\n\nA | B\n\n{}\n## South",
        "more\n\n".repeat(40)
    ))
}
#[test]
fn a_pipe_does_not_turn_headings_into_source() {
    let mut app = start::<Prose>();
    app.wait_for("North").unwrap();
    assert_eq!(app.screen().count("id:source-next").unwrap(), 0);
    app.wait_for("text:South").unwrap();
}
#[component]
fn Fence() -> impl IntoElement {
    components::markdown().children(format!(
        "## North\n\n```ts\n{}```\n\n## South",
        "const distance = 3;\n".repeat(800)
    ))
}
#[test]
fn prose_around_a_long_fence_keeps_heading_structure() {
    let mut app = start::<Fence>();
    app.wait_for("text:/800 lines/").unwrap();
    app.wait_for("text:North").unwrap();
    app.wait_for("text:South").unwrap();
}
#[component]
fn AutoLink() -> impl IntoElement {
    components::markdown()
        .render_link(|_: &components::MarkdownLinkNode| text("Open document"))
        .children("<https://example.com>")
}
#[test]
fn angle_links_use_the_supplied_renderer() {
    let mut app = start::<AutoLink>();
    app.wait_for("text:Open document").unwrap();
}
#[component]
fn Output() -> impl IntoElement {
    components::agent_turn()
        .id("report")
        .status(components::AgentTurnStatus::Done)
        .parts(vec![components::AgentTurnPart {
            id: "build".into(),
            kind: Some("command".into()),
            command: Some("make".into()),
            status: Some(components::AgentPartStatus::Done),
            output: Some(format!("{}fatal: missing source", "compiling\n".repeat(80)).into()),
            ..Default::default()
        }])
}
#[test]
fn folded_output_keeps_the_diagnostic_at_the_end() {
    let mut app = start::<Output>();
    app.wait_for("id:build").unwrap();
    app.press("id:build").unwrap();
    app.wait_until(
        "last four output lines",
        std::time::Duration::from_secs(4),
        |screen| {
            screen.texts().iter().any(|text| {
                text.lines().last() == Some("fatal: missing source") && text.lines().count() == 4
            })
        },
    )
    .unwrap();
    assert_eq!(app.screen().count("id:source-next").unwrap(), 0);
}
#[component]
fn Changes() -> impl IntoElement {
    let diff = format!(
        "--- a/one.rs\n+++ b/one.rs\n@@ -0,0 +1,80 @@\n{}--- a/two.rs\n+++ b/two.rs\n@@ -1 +1 @@\n-old\n+new\n",
        "+sample\n".repeat(80)
    );
    components::agent_turn_changes_provider()
        .diff(diff)
        .child(components::agent_turn_changes().openable(true))
        .child(components::agent_turn_changes_trigger().test_id("edits"))
}
#[test]
fn large_changes_still_offer_their_files_and_totals() {
    let mut app = start::<Changes>();
    app.wait_for("id:edits").unwrap();
    app.wait_for("2 files changed").unwrap();
    app.press("id:edits").unwrap();
    app.wait_for("text:one.rs").unwrap();
    app.wait_for("text:two.rs").unwrap();
}
#[component]
fn TightDialog() -> impl IntoElement {
    ui::dialog()
        .test_id("outer")
        .class(Some(SharedString::from("gap-0 p-0")))
        .default_open(true)
        .show_close_button(false)
        .child(view().h(px(16.)).test_id("first"))
        .child(view().h(px(16.)).test_id("second"))
}
#[test]
fn dialog_respects_inner_padding_and_gap_classes() {
    let mut app = start::<TightDialog>();
    app.wait_for("id:second").unwrap();
    let rect = |i: &str| app.screen().layout(i).unwrap().unwrap().bounds;
    let first = rect("id:first");
    assert_eq!(rect("id:second").origin.y.0 - first.origin.y.0, 16.);
    assert!(first.origin.x.0 - rect("id:outer").origin.x.0 < 2.);
}
