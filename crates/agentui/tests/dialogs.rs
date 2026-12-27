//! agentui's Dialog and AlertDialog from Rust, headless: the dialog layer
//! is named by its Title and described by its Description, its content is
//! made only while open, Escape closes it, a press on the backdrop closes a
//! dialog but not an alert dialog, a Close part closes it, and the keyboard
//! focus goes back to the trigger.

use std::time::Duration;

use agentui::ui;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Dialogs() -> impl IntoElement {
    view()
        .p_4()
        .gap_2()
        .child(
            ui::dialog()
                .test_id("rename-dialog")
                .trigger(nsh_base::button().test_id("rename").child(text("Rename")))
                .child(
                    ui::dialog_header()
                        .child(ui::dialog_title().text("Rename item"))
                        .child(ui::dialog_description().text("Choose a new name.")),
                )
                .child(ui::dialog_body().child(text("Body text")))
                .child(
                    ui::dialog_footer().child(
                        ui::dialog_close()
                            .render(nsh_base::button().test_id("done").child(text("Done"))),
                    ),
                ),
        )
        .child(
            ui::alert_dialog()
                .test_id("confirm")
                .trigger(nsh_base::button().test_id("delete").child(text("Delete")))
                .child(
                    ui::alert_dialog_header()
                        .child(ui::alert_dialog_title().text("Delete file?"))
                        .child(ui::alert_dialog_description().text("This cannot be undone.")),
                )
                .child(
                    ui::alert_dialog_footer()
                        .child(ui::alert_dialog_cancel().child(text("Cancel")))
                        .child(ui::alert_dialog_action().child(text("Delete file"))),
                ),
        )
}

#[test]
fn a_dialog_is_named_described_and_made_while_open() {
    let mut app = start::<Dialogs>();
    app.wait_for("id:rename").unwrap();
    assert_eq!(
        app.screen().count("text:Body text").unwrap(),
        0,
        "closed, its content is not made"
    );
    app.press("id:rename").unwrap();
    app.wait_for("role:dialog[Rename item]").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let dialog = app
        .screen()
        .accessibility(Some("role:dialog[Rename item]"))
        .unwrap()
        .unwrap();
    assert_eq!(dialog.description.as_deref(), Some("Choose a new name."));
    assert_eq!(app.screen().count("text:Body text").unwrap(), 1);
    assert_eq!(
        app.screen().count("role:button[Close]").unwrap(),
        1,
        "agentui's close button"
    );
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:dialog[Rename item]", Duration::from_secs(1))
        .unwrap();
    assert_eq!(app.screen().count("text:Body text").unwrap(), 0);
}

#[test]
fn close_parts_and_the_backdrop_close_a_dialog() {
    let mut app = start::<Dialogs>();
    app.wait_for("id:rename").unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("role:dialog[Rename item]").unwrap();
    app.press("id:done").unwrap();
    app.wait_for_gone("role:dialog[Rename item]", Duration::from_secs(1))
        .unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("role:dialog[Rename item]").unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog[Rename item]", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn a_press_on_the_backdrop_closes_a_dialog() {
    let mut app = start::<Dialogs>();
    app.wait_for("id:rename").unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("role:dialog[Rename item]").unwrap();
    app.press_at("id:rename-dialog:backdrop", point(px(4.0), px(4.0)))
        .unwrap();
    app.wait_for_gone("role:dialog[Rename item]", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn an_alert_dialog_stays_on_a_press_outside() {
    let mut app = start::<Dialogs>();
    app.wait_for("id:delete").unwrap();
    app.press("id:delete").unwrap();
    app.wait_for("role:alertdialog[Delete file?]").unwrap();
    app.press_at("id:confirm:backdrop", point(px(4.0), px(4.0)))
        .unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(
        app.screen()
            .count("role:alertdialog[Delete file?]")
            .unwrap(),
        1
    );
    app.press("role:button[Cancel]").unwrap();
    app.wait_for_gone("role:alertdialog[Delete file?]", Duration::from_secs(1))
        .unwrap();
}

#[component]
fn PhoneFullDialog() -> impl IntoElement {
    view().p_4().child(
        ui::dialog()
            .test_id("phone-full-dialog")
            .size(ui::DialogSize::Full)
            .trigger(nsh_base::button().test_id("open-full").child(text("Open")))
            .child(ui::dialog_header().child(ui::dialog_title().text("Long sheet")))
            .child(view().gap_3().children((0..40).map(|i| {
                view()
                    .h(px(48.0))
                    .test_id(&format!("line-{i}"))
                    .child(text(format!("Line {i}")))
            }))),
    )
}

#[test]
fn phone_fullscreen_dialog_keeps_close_button_pinned_while_scrolling() {
    let root =
        nsh_testing::windowed_root::<PhoneFullDialog>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Phone;
    config.environment.os = Os::Ios;
    config.viewport = Size::new(px(390.0), px(760.0));
    let mut app = Headless::start(config).expect("the engine starts");

    app.wait_for("id:open-full").unwrap();
    app.press("id:open-full").unwrap();
    app.wait_for("role:dialog[Long sheet]").unwrap();
    app.wait_for("role:button[Close]").unwrap();

    let close_before = app
        .screen()
        .layout("role:button[Close]")
        .unwrap()
        .expect("close button laid out")
        .bounds
        .origin
        .y
        .0;
    let line0_before = app
        .screen()
        .layout("id:line-0")
        .unwrap()
        .expect("line-0 laid out")
        .bounds
        .origin
        .y
        .0;

    // Scroll content down far enough that top lines move off-screen.
    app.scroll("id:line-5", px(800.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();

    let line0_after = app
        .screen()
        .layout("id:line-0")
        .unwrap()
        .map(|l| l.bounds.origin.y.0);
    assert!(
        line0_after.is_none_or(|y| y < line0_before - 100.0),
        "content should have scrolled up (before={line0_before}, after={line0_after:?})"
    );

    let close_after = app
        .screen()
        .layout("role:button[Close]")
        .unwrap()
        .expect("close button stays mounted")
        .bounds
        .origin
        .y
        .0;
    assert!(
        (close_after - close_before).abs() < 1.0,
        "close button must stay pinned at top on phone fullscreen scroll (before={close_before}, after={close_after})"
    );

    // Show the software keyboard while scrolled: close button must stay pinned and closable.
    app.set_environment("keyboard", |env| env.keyboard_height = px(336.0))
        .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    let close_with_kb = app
        .screen()
        .layout("role:button[Close]")
        .unwrap()
        .expect("close button stays mounted with keyboard")
        .bounds
        .origin
        .y
        .0;
    assert!(
        (close_with_kb - close_before).abs() < 1.0,
        "close button must stay pinned with software keyboard (before={close_before}, with_kb={close_with_kb})"
    );

    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog[Long sheet]", Duration::from_secs(1))
        .unwrap();
}
