//! agentui's ComposerQueue from Rust, headless: the app
//! owns the queue and the shelf asks for changes by its events; a long
//! queue folds to its first row, a row moves to the top, and the manager
//! removes a selection.

use agentui::components::{QueuedAttachment, QueuedAttachmentKind, QueuedMessage, composer_queue};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    start_wide::<C>(800.0)
}

fn start_wide<C: Component<Props = ()>>(width: f32) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    config.viewport = Size::new(px(width), px(600.0));
    Headless::start(config).expect("the engine starts")
}

fn message(id: &'static str, text: &'static str) -> QueuedMessage {
    QueuedMessage {
        id: id.into(),
        text: text.into(),
        ..Default::default()
    }
}

#[component]
fn Queue() -> impl IntoElement {
    let items = signal(vec![
        message("one", "Update the notes"),
        message("two", "Run the tests"),
        message("three", "Tag the release"),
        message("four", "Check the example"),
    ]);
    let order = move || {
        items.with(|i| {
            i.iter()
                .map(|m| m.id.to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
    };
    view()
        .p_4()
        .w(px(720.0))
        .child(
            composer_queue()
                .items(move || items.get())
                .reorderable(true)
                .removable(true)
                .clearable(true)
                .on_reorder(move |ids: &Vec<SharedString>| {
                    let ids = ids.clone();
                    items.update(|i| i.sort_by_key(|m| ids.iter().position(|id| *id == m.id)));
                })
                .on_remove(move |ids: &Vec<SharedString>| {
                    let ids = ids.clone();
                    items.update(|i| i.retain(|m| !ids.contains(&m.id)));
                })
                .on_clear(move || items.set(Vec::new())),
        )
        .child(text(move || format!("Order: {}", order())))
}

#[test]
fn a_long_queue_folds_and_a_row_moves_to_the_top() {
    let mut app = start::<Queue>();
    app.wait_for("role:region[4 queued]").unwrap();
    assert!(app.screen().count("id:queue:one").unwrap_or(0) > 0);
    assert_eq!(app.screen().count("id:queue:two").unwrap_or(0), 0);
    app.press("role:button[3 more]").unwrap();
    app.press("id:queue:three >> label:Move to top").unwrap();
    app.wait_for("Order: three,one,two,four").unwrap();
}

#[test]
fn the_manager_disables_handles_without_reordering() {
    #[component]
    fn FixedQueue() -> impl IntoElement {
        composer_queue()
            .collapse_after(1.0)
            .items(vec![message("one", "Notes"), message("two", "Example")])
    }
    let mut app = start::<FixedQueue>();
    app.wait_for("role:region[2 queued]").unwrap();
    app.press("role:button[Manage queue]").unwrap();
    app.wait_for("id:queue:manager:one").unwrap();
    assert!(!app.screen().enabled("id:queue:manager:handle:one").unwrap());
}

#[test]
fn the_manager_removes_a_selection() {
    let mut app = start::<Queue>();
    app.wait_for("role:region[4 queued]").unwrap();
    app.press("role:button[Manage queue]").unwrap();
    app.wait_for("role:dialog[Queue]").unwrap();
    app.press("label:Select message 2").unwrap();
    app.press("label:Select message 4").unwrap();
    app.wait_for("role:toolbar[2 selected]").unwrap();
    app.press("role:toolbar[2 selected] >> text:Remove")
        .unwrap();
    app.wait_for("Order: one,three").unwrap();
}

/// One message with two files before its two pictures.
#[component]
fn Pictures() -> impl IntoElement {
    let attachment = |id: &'static str, src: Option<&'static str>| QueuedAttachment {
        id: id.into(),
        name: id.into(),
        kind: if src.is_some() {
            QueuedAttachmentKind::Image
        } else {
            QueuedAttachmentKind::File
        },
        src: src.map(Into::into),
    };
    let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let items = vec![QueuedMessage {
        attachments: vec![
            attachment("notes", None),
            attachment("log", None),
            attachment("front", Some(png)),
            attachment("back", Some(png)),
        ],
        ..message("one", "Compare these")
    }];
    composer_queue()
        .items(move || items.clone())
        .reorderable(true)
}

#[test]
fn a_queued_message_shows_its_pictures_first_at_any_width() {
    for width in [800.0, 390.0] {
        let mut app = start_wide::<Pictures>(width);
        app.wait_for("id:queue:thumb:front").unwrap();
        app.wait_for("id:queue:thumb:back").unwrap();
        assert_eq!(app.screen().matches("id:queue:thumb:notes"), Ok(false));
        // A phone's shelf is itself the button.
        app.press(if width < 640.0 {
            "role:button[Compare these]"
        } else {
            "role:button[Manage queue]"
        })
        .unwrap();
        app.wait_for("role:image[front]").unwrap();
        app.wait_for("role:image[back]").unwrap();
    }
}

#[component]
fn SenderQueue() -> impl IntoElement {
    let mut sent = message("sent", "Check the guide");
    sent.from = Some("Review team".into());
    sent.editable = false;
    composer_queue()
        .items(vec![sent, message("mine", "Ordinary draft")])
        .reorderable(true)
        .saves_edits(true)
        .removable(true)
        .on_remove(|_: &Vec<SharedString>| {})
}

#[test]
fn sender_filter_keeps_matching_read_only_rows() {
    let mut app = start::<SenderQueue>();
    app.wait_for("role:region[2 queued]").unwrap();
    app.press("role:button[Manage queue]").unwrap();
    app.wait_for("label:Filter").unwrap();
    app.type_text("label:Filter", "rEvIeW").unwrap();
    assert_eq!(app.screen().count("id:queue:manager:mine").unwrap(), 0);
    assert_eq!(app.screen().count("id:queue:manager:sent").unwrap(), 1);
    assert_eq!(
        app.screen()
            .count("id:queue:manager:sent >> label:Edit")
            .unwrap(),
        0
    );
}

#[test]
fn sender_and_body_are_read_when_removing_a_message() {
    let mut app = start::<SenderQueue>();
    app.wait_for("role:region[2 queued]").unwrap();
    app.press("id:queue:sent >> label:Remove").unwrap();
    app.wait_for("Removed from the queue: Review team Check the guide")
        .unwrap();
}
