//! Navigation never has to wait for a whole payload to be shaped.
use agentui::components;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[component]
fn LargeCells() -> impl IntoElement {
    let cell = signal(SharedString::from(format!(
        "{}🌱second page {}final page",
        "a".repeat(4095),
        "b".repeat(4080)
    )));
    view()
        .size_full()
        .child(
            nsh_base::button()
                .test_id("replace")
                .on_press(move || {
                    cell.set("Replacement".into());
                })
                .child("Replace"),
        )
        .child(
            components::table_preview()
                .columns(vec!["Payload".into()])
                .rows(move || vec![vec![cell.get()]]),
        )
}

#[test]
fn a_long_cell_can_be_read_in_order_then_replaced_on_a_later_page() {
    let root = Root::of::<LargeCells>().tokens(agentui::theme::snapshot_tokens());
    let mut app = Headless::start(EngineConfig::new(root)).unwrap();
    app.wait_for("text:Payload").unwrap();
    assert_eq!(app.screen().count("text:/second page/").unwrap(), 0);
    app.press("id:source-next").unwrap();
    app.wait_for("text:/second page/").unwrap();
    app.press("id:source-next").unwrap();
    app.wait_for("text:/final page/").unwrap();
    app.press("id:replace").unwrap();
    app.wait_for("text:Replacement").unwrap();
    assert_eq!(app.screen().count("text:/final page/").unwrap(), 0);
}

#[component]
fn ReplaceFile() -> impl IntoElement {
    let data = signal(SharedString::from(format!(
        "[{}0]",
        "123456789,".repeat(300000)
    )));
    view()
        .size_full()
        .child(
            nsh_base::button()
                .test_id("replace")
                .on_press(move || data.set("malformed [".into()))
                .child("Replace"),
        )
        .child(
            components::code_viewer()
                .name(Some("events.json".into()))
                .default_formatted(true)
                .code(data),
        )
}

#[test]
fn replacing_a_file_cancels_format_and_index_and_keeps_malformed_source() {
    let root = Root::of::<ReplaceFile>().tokens(agentui::theme::snapshot_tokens());
    let mut app = Headless::start(EngineConfig::new(root)).unwrap();
    app.wait_for("id:code-editor").unwrap();
    app.press("id:replace").unwrap();
    app.wait_for("malformed [").unwrap();
    app.press("role:button[Find]").unwrap();
    app.type_text("id:code-find", "malformed").unwrap();
    app.wait_for("malformed [").unwrap();
    assert_eq!(app.screen().count("id:file-next").unwrap(), 0);
}
