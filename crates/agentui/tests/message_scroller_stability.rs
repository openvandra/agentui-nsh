//! Regression tests for MessageScroller scroll stability across consecutive
//! frames: mid-reading stability, bottom following under large growth,
//! cancellation of pending scroll_to_end timers, delayed initial_position,
//! above-viewport height growth, and reconnect window replacement.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use agentui::ui::message_scroller::{
    MessageScrollerMethods, MessageScrollerPosition, MessageScrollerRow, MessageScrollerState,
};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start_desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(640.0), px(400.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[derive(Clone, Debug)]
struct FrameSample {
    offset: f64,
    distance: f64,
    at_end: bool,
    id: Option<String>,
}

fn format_samples(samples: &[FrameSample]) -> String {
    samples
        .iter()
        .map(|s| {
            format!(
                "y={:.1},d={:.1},end={},id={}",
                s.offset,
                s.distance,
                s.at_end,
                s.id.as_deref().unwrap_or("-")
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn summary_line(app: &Headless) -> String {
    app.screen()
        .texts()
        .iter()
        .find(|t| t.starts_with("SUMMARY:"))
        .map(|t| (*t).to_string())
        .unwrap_or_default()
}

#[component]
fn StabilityFixture() -> impl IntoElement {
    let me = component_ref::<agentui::ui::MessageScroller>();
    let keys = signal(
        (0..30)
            .map(|i| SharedString::from(format!("m-{i}")))
            .collect::<Vec<_>>(),
    );
    let tail_extra = signal(0.0f32);
    let above_extra = signal(0.0f32);
    let samples = Rc::new(RefCell::new(Vec::<FrameSample>::new()));
    let summary = signal(SharedString::from("SUMMARY:none"));
    // A late position event must not overwrite a requested sample snapshot.
    let snapshot = signal(None::<SharedString>);

    let record = {
        let samples = samples.clone();
        move |st: &MessageScrollerState| {
            let mut log = samples.borrow_mut();
            log.push(FrameSample {
                offset: st.scroll_offset,
                distance: st.distance,
                at_end: st.at_end,
                id: st.position.as_ref().map(|p| p.id.to_string()),
            });
            summary.set(SharedString::from(format!(
                "SUMMARY:count={} last_y={:.1} end={} id={}",
                log.len(),
                st.scroll_offset,
                st.at_end,
                st.position
                    .as_ref()
                    .map(|p| p.id.as_ref())
                    .unwrap_or("none")
            )));
        }
    };

    let clear_samples = {
        let samples = samples.clone();
        move || {
            samples.borrow_mut().clear();
            snapshot.set(None);
            summary.set(SharedString::from("SUMMARY:cleared"));
        }
    };

    let any_not_end = {
        let samples = samples.clone();
        move || {
            let log = samples.borrow();
            let dropped = log.iter().filter(|s| !s.at_end).count();
            let trace = if dropped == 0 {
                String::new()
            } else {
                format_samples(&log)
            };
            snapshot.set(Some(SharedString::from(format!(
                "SUMMARY:dropped={dropped} samples={} [{trace}]",
                log.len()
            ))));
        }
    };

    let btn = |id: &'static str, press: Box<dyn Fn()>| {
        nsh_base::button()
            .test_id(id)
            .on_press(press)
            .child(text(id))
    };

    view()
        .size_full()
        .flex_col()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(btn(
                    "jump-race",
                    Box::new(move || {
                        if let Some(m) = me.api::<MessageScrollerMethods>() {
                            m.scroll_to_end();
                            m.scroll_to_message("m-10".into(), None);
                        }
                    }),
                ))
                .child(btn(
                    "jump-m12",
                    Box::new(move || {
                        if let Some(m) = me.api::<MessageScrollerMethods>() {
                            m.scroll_to_message("m-12".into(), None);
                        }
                    }),
                ))
                .child(btn(
                    "jump-m25",
                    Box::new(move || {
                        if let Some(m) = me.api::<MessageScrollerMethods>() {
                            m.scroll_to_message("m-25".into(), None);
                        }
                    }),
                ))
                .child(btn(
                    "stream-grow",
                    Box::new(move || {
                        tail_extra.update(|h| *h += 120.0);
                    }),
                ))
                .child(btn(
                    "append-row",
                    Box::new(move || {
                        keys.update(|k| {
                            let next = k.len();
                            k.push(SharedString::from(format!("m-extra-{next}")));
                        });
                    }),
                ))
                .child(btn(
                    "grow-above",
                    Box::new(move || {
                        above_extra.update(|h| *h += 180.0);
                    }),
                ))
                .child(btn(
                    "reset-initial",
                    Box::new(move || {
                        keys.set(
                            (0..30)
                                .map(|i| SharedString::from(format!("m-{i}")))
                                .collect(),
                        );
                    }),
                ))
                .child(btn(
                    "reset-overlap",
                    Box::new(move || {
                        keys.set(
                            (10..40)
                                .map(|i| SharedString::from(format!("m-{i}")))
                                .collect(),
                        );
                    }),
                ))
                .child(btn(
                    "reset-forward",
                    Box::new(move || {
                        keys.set(
                            (20..50)
                                .map(|i| SharedString::from(format!("m-{i}")))
                                .collect(),
                        );
                    }),
                ))
                .child(btn(
                    "reset-disjoint",
                    Box::new(move || {
                        keys.set(
                            (60..90)
                                .map(|i| SharedString::from(format!("m-{i}")))
                                .collect(),
                        );
                    }),
                ))
                .child(btn(
                    "reset-truncate",
                    Box::new(move || {
                        keys.set(
                            (0..20)
                                .map(|i| SharedString::from(format!("m-{i}")))
                                .collect(),
                        );
                    }),
                ))
                .child(btn("clear-log", Box::new(clear_samples)))
                .child(btn("dump-log", Box::new(any_not_end))),
        )
        .child(view().test_id("summary").child(text(move || {
            snapshot.get().unwrap_or_else(|| summary.get())
        })))
        .child(
            view().flex_1().min_h_0().test_id("box").child(
                agentui::ui::message_scroller()
                    .component_ref(&me)
                    .test_id(Some("transcript".into()))
                    .keys(move || keys.get())
                    .reports_position(true)
                    .on_position_change(record)
                    .render_item(move |row: &MessageScrollerRow| {
                        let key = row.key.clone();
                        let h = move || {
                            let mut base = 80.0f32;
                            if key.as_ref() == "m-29" {
                                base += tail_extra.get();
                            }
                            if key.as_ref() == "m-10" {
                                base += above_extra.get();
                            }
                            px(base)
                        };
                        view()
                            .h(h)
                            .child(text(format!("Row {}", row.key)))
                            .into_element()
                    }),
            ),
        )
}

#[test]
fn scroll_to_end_timer_does_not_override_subsequent_jump_to_middle() {
    let mut app = start_desktop::<StabilityFixture>();
    app.wait_for("text:Row m-29").unwrap();

    // Schedule scroll_to_end() and immediately jump to m-10 in the same turn.
    app.press("id:jump-race").unwrap();
    app.wait_for("text:Row m-10").unwrap();
    // Wait for any stale zero-delay scroll_to_end timer to fire across several frames.
    std::thread::sleep(Duration::from_millis(200));
    app.wait_for("text:Row m-10").unwrap();
    let s = app.screen();
    assert!(
        s.matches("text:Row m-10").unwrap(),
        "stale scroll_to_end timer yanked viewport away from m-10; summary={}",
        summary_line(&app)
    );
    assert!(
        !s.matches("text:Row m-29").unwrap(),
        "viewport jumped back to m-29; summary={}",
        summary_line(&app)
    );
}

#[test]
fn at_bottom_large_streaming_growth_keeps_at_end_without_flicker() {
    let mut app = start_desktop::<StabilityFixture>();
    app.wait_for("text:Row m-29").unwrap();
    std::thread::sleep(Duration::from_millis(100));

    app.press("id:clear-log").unwrap();
    for _ in 0..5 {
        app.press("id:stream-grow").unwrap();
        std::thread::sleep(Duration::from_millis(40));
    }
    app.wait(Duration::from_millis(100)).unwrap();
    let screen = app.screen();
    let viewport = screen.layout("id:box").unwrap().unwrap().bounds;
    let last = screen
        .layout("id:transcript:message:m-29")
        .unwrap()
        .unwrap()
        .bounds;
    let gap = last.origin.y.0 + last.size.height.0 - viewport.origin.y.0 - viewport.size.height.0;
    assert!(gap.abs() <= 1.0, "the last message drifted by {gap}");
    app.press("id:dump-log").unwrap();
    app.wait_until("dumped", Duration::from_secs(3), |s| {
        s.texts().iter().any(|t| t.starts_with("SUMMARY:dropped="))
    })
    .unwrap();
    let summary = summary_line(&app);
    assert!(
        summary.starts_with("SUMMARY:dropped=0 ") && !summary.contains("samples=0 "),
        "at_end flickered false while following bottom during streaming growth: {summary}"
    );
    assert!(app.screen().matches("text:Row m-29").unwrap());
}

#[test]
fn mid_reading_stays_stable_when_above_row_grows_and_tail_streams() {
    let mut app = start_desktop::<StabilityFixture>();
    app.wait_for("text:Row m-29").unwrap();

    app.press("id:jump-m12").unwrap();
    app.wait_for("text:Row m-12").unwrap();
    app.wait(Duration::from_millis(120)).unwrap();

    let box_top = app
        .screen()
        .layout("id:box")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0;
    let initial_y = app
        .screen()
        .layout("id:transcript:message:m-12")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0
        - box_top;

    // Stream at bottom and expand a row above the viewport across consecutive steps.
    app.press("id:stream-grow").unwrap();
    app.press("id:append-row").unwrap();
    app.press("id:grow-above").unwrap();
    app.wait(Duration::from_millis(200)).unwrap();

    let after = app
        .screen()
        .layout("id:transcript:message:m-12")
        .unwrap()
        .expect("m-12 should still be visible in the viewport");
    let after_y = after.bounds.origin.y.0 - box_top;
    assert!(
        (after_y - initial_y).abs() <= 4.0,
        "mid-reading row m-12 shifted from {initial_y:.1} to {after_y:.1} ({})",
        summary_line(&app)
    );
}

#[test]
fn reconnect_reset_lands_on_nearest_remaining_row() {
    let mut app = start_desktop::<StabilityFixture>();
    app.wait_for("text:Row m-29").unwrap();

    // Case 1: paused at m-12, reset replaces window with m-10..m-39 (m-12 survives).
    app.press("id:jump-m12").unwrap();
    app.wait_for("text:Row m-12").unwrap();
    std::thread::sleep(Duration::from_millis(100));
    app.press("id:reset-overlap").unwrap();
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        app.screen().matches("text:Row m-12").unwrap(),
        "surviving anchor m-12 lost after overlapping reset: {}",
        summary_line(&app)
    );

    // Case 2: still paused at m-12, reset shifts window forward to m-20..m-49 (m-12 vanished).
    // Nearest remaining row is m-20 (start of the new window).
    app.press("id:reset-forward").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        app.screen().matches("text:Row m-20").unwrap(),
        "expected nearest remaining row m-20 after forward reset; {}",
        summary_line(&app)
    );
    assert!(
        !app.screen().matches("text:Row m-49").unwrap(),
        "forward reset yanked scrolled-up reader to the end m-49; {}",
        summary_line(&app)
    );

    // Case 3: completely disjoint forward reset to m-60..m-89 (lagging > tail).
    // Nearest remaining row is m-60 (start of the new window).
    app.press("id:reset-disjoint").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        app.screen().matches("text:Row m-60").unwrap(),
        "expected nearest remaining row m-60 after disjoint reset; {}",
        summary_line(&app)
    );
    assert!(
        !app.screen().matches("text:Row m-89").unwrap(),
        "disjoint reset yanked scrolled-up reader to the end m-89; {}",
        summary_line(&app)
    );

    // Case 4: restore m-0..m-29, pause at m-25, then truncate tail to m-0..m-19.
    // Nearest remaining row is m-19 (end of the remaining window).
    app.press("id:reset-initial").unwrap();
    std::thread::sleep(Duration::from_millis(120));
    app.press("id:jump-m25").unwrap();
    app.wait_for("text:Row m-25").unwrap();
    std::thread::sleep(Duration::from_millis(100));
    app.press("id:reset-truncate").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        app.screen().matches("text:Row m-19").unwrap(),
        "expected nearest remaining row m-19 after tail truncation; {}",
        summary_line(&app)
    );
}

#[component]
fn DelayedInitialPositionFixture() -> impl IntoElement {
    let keys = signal(Vec::<SharedString>::new());
    view()
        .size_full()
        .flex_col()
        .child(
            nsh_base::button()
                .test_id("populate")
                .on_press(move || {
                    keys.set(
                        (0..30)
                            .map(|i| SharedString::from(format!("m-{i}")))
                            .collect(),
                    );
                })
                .child(text("populate")),
        )
        .child(
            view().flex_1().min_h_0().child(
                agentui::ui::message_scroller()
                    .test_id(Some("transcript".into()))
                    .keys(move || keys.get())
                    .initial_position(Some(MessageScrollerPosition {
                        id: "m-12".into(),
                        offset: 0.0,
                        intent: None,
                    }))
                    .render_item(|row: &MessageScrollerRow| {
                        view()
                            .h(px(80.0))
                            .child(text(format!("Row {}", row.key)))
                            .into_element()
                    }),
            ),
        )
}

#[test]
fn initial_position_restores_when_keys_arrive_after_first_layout() {
    let mut app = start_desktop::<DelayedInitialPositionFixture>();
    app.wait_for("id:populate").unwrap();
    std::thread::sleep(Duration::from_millis(100));

    app.press("id:populate").unwrap();
    app.wait_for("text:Row m-12").unwrap();
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        app.screen().matches("text:Row m-12").unwrap(),
        "delayed initial_position failed to restore to m-12"
    );
    assert!(
        !app.screen().matches("text:Row m-0").unwrap(),
        "delayed initial_position stayed stuck at m-0"
    );
}

#[component]
fn CrossInstanceRestoreFixture() -> impl IntoElement {
    let keys: Vec<SharedString> = (0..30)
        .map(|i| SharedString::from(format!("m-{i}")))
        .collect();
    let generation = signal(0u32);
    let saved = signal(None::<MessageScrollerPosition>);
    let current_ref = stored(None::<ComponentRef<agentui::ui::MessageScroller>>);
    let status = signal(SharedString::from("SAVED:none"));
    let with_api = move |f: fn(&MessageScrollerMethods)| {
        let api = current_ref.with(|r| r.as_ref()?.api::<MessageScrollerMethods>());
        if let Some(m) = api {
            f(&m);
        }
    };

    let btn = |id: &'static str, press: Box<dyn Fn()>| {
        nsh_base::button()
            .test_id(id)
            .on_press(press)
            .child(text(id))
    };

    view()
        .size_full()
        .flex_col()
        .child(
            view()
                .flex_row()
                .gap_1()
                .child(btn(
                    "jump",
                    Box::new(move || with_api(|m| m.scroll_to_message("m-12".into(), None))),
                ))
                .child(btn(
                    "start",
                    Box::new(move || with_api(MessageScrollerMethods::scroll_to_start)),
                ))
                .child(btn(
                    "measure",
                    Box::new(move || with_api(MessageScrollerMethods::measure_scroll_position)),
                ))
                .child(btn(
                    "remount",
                    Box::new(move || generation.update(|g| *g += 1)),
                ))
                .child(btn(
                    "stale-restore",
                    Box::new(move || {
                        with_api(|m| {
                            m.restore(MessageScrollerPosition {
                                id: "m-2".into(),
                                offset: 0.0,
                                intent: Some(0.0),
                            });
                        });
                    }),
                ))
                .child(text(move || status.get())),
        )
        .child(view().flex_1().min_h_0().child(dynamic(move || {
            let _gen = generation.get();
            let initial = saved.get_untracked();
            let me = component_ref::<agentui::ui::MessageScroller>();
            let keys = keys.clone();
            let scroller = agentui::ui::message_scroller()
                .component_ref(&me)
                .test_id(Some("transcript".into()))
                .keys(keys)
                .initial_position(initial)
                .on_measured(move |pos: &Option<MessageScrollerPosition>| {
                    saved.set(pos.clone());
                    let label = match pos {
                        Some(p) => format!("SAVED:{}:{}", p.id, p.intent.unwrap_or(-1.0)),
                        None => "SAVED:empty".to_owned(),
                    };
                    status.set(SharedString::from(label));
                })
                .render_item(|row: &MessageScrollerRow| {
                    view()
                        .h(px(80.0))
                        .child(text(format!("Row {}", row.key)))
                        .into_element()
                })
                .into_element();
            current_ref.replace(Some(me));
            scroller
        })))
}

#[test]
fn initial_position_restores_saved_position_with_nonzero_intent_across_instances() {
    let mut app = start_desktop::<CrossInstanceRestoreFixture>();
    app.wait_for("text:Row m-29").unwrap();

    // Going to the start is the reader's own move, so it raises the intent.
    app.press("id:start").unwrap();
    app.wait_for("text:Row m-0").unwrap();
    app.press("id:jump").unwrap();
    app.wait_for("text:Row m-12").unwrap();
    std::thread::sleep(Duration::from_millis(100));

    app.press("id:measure").unwrap();
    app.wait_until("measured saved position", Duration::from_secs(2), |s| {
        s.texts()
            .iter()
            .any(|t| t.starts_with("SAVED:") && *t != "SAVED:none")
    })
    .unwrap();

    let saved_text = app
        .screen()
        .texts()
        .into_iter()
        .find(|t| t.starts_with("SAVED:"))
        .unwrap()
        .to_owned();
    let mut parts = saved_text.split(':');
    assert_eq!(parts.next(), Some("SAVED"));
    let saved_id = parts.next().unwrap().to_owned();
    let saved_intent: f64 = parts.next().unwrap().parse().unwrap();
    assert!(
        saved_intent > 0.0,
        "expected non-zero intent from the reader, got {saved_text}"
    );
    assert_ne!(saved_id, "m-0");
    assert_ne!(saved_id, "m-29");

    app.press("id:remount").unwrap();
    let expected_row = format!("text:Row {saved_id}");
    app.wait_for(&expected_row).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        app.screen().matches(&expected_row).unwrap(),
        "new scroller instance failed to restore {saved_text}"
    );
    assert!(
        !app.screen().matches("text:Row m-0").unwrap(),
        "new scroller instance stayed at m-0 instead of restoring {saved_text}"
    );
    assert!(
        !app.screen().matches("text:Row m-29").unwrap(),
        "new scroller instance jumped to end instead of restoring {saved_text}"
    );

    // Within the same instance, a stale restore carrying an older intent is still ignored.
    app.press("id:start").unwrap();
    app.wait_for("text:Row m-0").unwrap();
    app.press("id:jump").unwrap();
    app.wait_for("text:Row m-12").unwrap();
    app.press("id:stale-restore").unwrap();
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        !app.screen().matches("text:Row m-2").unwrap(),
        "stale same-instance restore with old intent should have been rejected"
    );
}

#[component]
fn LateAnchorFixture() -> impl IntoElement {
    let me = component_ref::<agentui::ui::MessageScroller>();
    let keys = signal(
        (0..30)
            .map(|i| SharedString::from(format!("m-{i}")))
            .collect::<Vec<_>>(),
    );
    let anchor = signal(None::<SharedString>);
    // A handler or a timer applies its changes together; in a task each one
    // reaches the scroller on its own, as they do from a page.
    let send = move |leave: bool| {
        spawn(async move {
            keys.update(|k| k.push("sent-1".into()));
            anchor.set(Some("sent-1".into()));
            if leave {
                me.api::<MessageScrollerMethods>()
                    .expect("the scroller is mounted")
                    .scroll_to_start();
            }
            keys.update(|k| k.push("reply-1".into()));
        });
    };
    view()
        .size_full()
        .flex_col()
        .child(
            nsh_base::button()
                .test_id("send")
                .on_press(move || send(false))
                .child(text("send")),
        )
        .child(
            nsh_base::button()
                .test_id("send-and-leave")
                .on_press(move || send(true))
                .child(text("send-and-leave")),
        )
        .child(
            view().flex_1().min_h_0().child(
                agentui::ui::message_scroller()
                    .component_ref(&me)
                    .test_id(Some("transcript".into()))
                    .keys(move || keys.get())
                    .scroll_anchor(move || anchor.get())
                    .render_item(|row: &MessageScrollerRow| {
                        view()
                            .test_id(&row.key)
                            .h(px(80.0))
                            .child(text(format!("Row {}", row.key)))
                            .into_element()
                    }),
            ),
        )
}

/// How far below the top of the transcript `row` starts.
fn row_top(app: &Headless, row: &str) -> f32 {
    let y = |id: &str| {
        app.screen()
            .layout(id)
            .unwrap()
            .map_or(f32::INFINITY, |l| l.bounds.origin.y.0)
    };
    y(row) - y("id:transcript")
}

#[test]
fn an_anchor_set_after_its_row_is_followed() {
    let mut app = start_desktop::<LateAnchorFixture>();
    app.wait_for("id:send").unwrap();
    std::thread::sleep(Duration::from_millis(100));
    app.press("id:send").unwrap();
    app.wait_for("text:Row sent-1").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let top = row_top(&app, "id:sent-1");
    assert!(top.abs() < 2.0, "the sent row is {top} from the top");
}

#[test]
fn a_reader_who_left_a_new_anchor_is_not_pulled_back() {
    let mut app = start_desktop::<LateAnchorFixture>();
    app.wait_for("id:send-and-leave").unwrap();
    std::thread::sleep(Duration::from_millis(100));
    app.press("id:send-and-leave").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let top = row_top(&app, "id:m-0");
    assert!(top.abs() < 2.0, "the first row is {top} from the top");
}
