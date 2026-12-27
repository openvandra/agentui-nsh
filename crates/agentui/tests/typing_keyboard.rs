//! While a message is typed with the software keyboard up, a tap outside the
//! composer only puts the keyboard away: the page's scroll views turn
//! `Never`, chrome that does not scroll takes the tap itself, and the lists
//! the composer opens stay as they were. The platform's part (what `Never`
//! does) is nsh's, and is walked on a simulator.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use agentui::components;
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_core::{MountItem, NodeId, ViewKind};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

type Taps = Arc<Mutex<BTreeMap<NodeId, KeyboardTaps>>>;

#[component]
fn Page() -> impl IntoElement {
    let on = signal(false);
    let pressed = signal(0u32);
    view()
        .size_full()
        .child(
            nsh_base::button()
                .test_id("show")
                .on_press(move || on.set(true))
                .child("Show"),
        )
        .child(when(on, move || {
            view()
                .flex_1()
                .child(
                    components::agent_app_header()
                        .title(Some("A title".into()))
                        .actions(move |_| {
                            nsh_base::button()
                                .test_id("act")
                                .on_press(move || pressed.update(|n| *n += 1))
                                .child("Act")
                                .into_element()
                        }),
                )
                .child(
                    components::agent_app_page()
                        .title(Some("Home".into()))
                        .footer(components::composer().child(components::composer_editor()))
                        .child(text("In the page")),
                )
                .child(agentui::scroll::popup_scroll().child(text("A popup's list")))
                .child(text(move || format!("Pressed {}", pressed.get())))
        }))
}

fn start(idiom: Idiom) -> (Headless, Taps) {
    let root = nsh_testing::windowed_root::<Page>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.os = if idiom == Idiom::Desktop {
        nsh_core::platform::Os::MacOs
    } else {
        nsh_core::platform::Os::Ios
    };
    config.viewport = Size::new(px(390.0), px(844.0));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:show").unwrap();
    let taps: Taps = Default::default();
    let seen = taps.clone();
    app.observe(move |_, batch| {
        let mut seen = seen.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Create {
                    id,
                    kind: ViewKind::Scroll,
                } => {
                    seen.entry(*id).or_insert(KeyboardTaps::Never);
                }
                MountItem::ScrollBehavior { id, behavior } => {
                    seen.insert(*id, behavior.keyboard_taps);
                }
                _ => {}
            }
        }
    });
    app.press("id:show").unwrap();
    app.wait_for("In the page").unwrap();
    app.settle();
    (app, taps)
}

fn keyboard(app: &mut Headless, height: f32) {
    app.set_environment("keyboard", move |env| env.keyboard_height = px(height))
        .unwrap();
    app.settle();
}

fn count(taps: &Taps, mode: KeyboardTaps) -> usize {
    taps.lock()
        .unwrap()
        .values()
        .filter(|t| **t == mode)
        .count()
}

fn scrolls(taps: &Taps) -> usize {
    taps.lock().unwrap().len()
}

#[test]
fn typing_turns_the_page_never_and_leaves_popups() {
    let (mut app, taps) = start(Idiom::Phone);
    // The keyboard alone, another field's, changes nothing.
    keyboard(&mut app, 336.0);
    assert_eq!(count(&taps, KeyboardTaps::Never), 0, "{taps:?}");
    app.type_text("id:composer:editor", "a").unwrap();
    app.settle();
    // The page alone: the popup's list and the editor's own view stay.
    assert_eq!(count(&taps, KeyboardTaps::Never), 1, "{taps:?}");
    assert!(count(&taps, KeyboardTaps::Handled) >= 1, "{taps:?}");
    keyboard(&mut app, 0.0);
    assert_eq!(count(&taps, KeyboardTaps::Never), 0, "{taps:?}");
    assert!(scrolls(&taps) >= 3, "{taps:?}");
}

#[test]
fn a_hardware_keyboards_bar_changes_nothing() {
    let (mut app, taps) = start(Idiom::Pad);
    app.type_text("id:composer:editor", "a").unwrap();
    keyboard(&mut app, 55.0);
    assert_eq!(count(&taps, KeyboardTaps::Never), 0, "{taps:?}");
    app.press("id:act").unwrap();
    app.wait_for("Pressed 1").unwrap();
}

#[test]
fn the_header_takes_the_tap_while_typing() {
    let (mut app, _) = start(Idiom::Phone);
    app.press("id:act").unwrap();
    app.wait_for("Pressed 1").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    keyboard(&mut app, 336.0);
    // The finger lands on the header, not on the button in it.
    let _ = app.press("id:act");
    app.settle();
    assert!(app.shows("Pressed 1"));
}

#[test]
fn the_footers_composer_is_not_the_pages() {
    // On a touch screen the foot stands under the page's scroll view, where
    // its own buttons act while the page is `Never`.
    let (app, _) = start(Idiom::Phone);
    assert!(app.screen().id("id:agent-app-page-footer").is_ok());
}
