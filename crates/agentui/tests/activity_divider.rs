//! A live divider under a phone-sized message viewport.

use std::sync::{Arc, Mutex};

use agentui::{activity_divider::activity_divider, components::clamp::ClampScroll};
use nsh_core::{
    MountItem,
    animation::Animator,
    element::Idiom,
    platform::{Lifecycle, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Progress() -> impl IntoElement {
    let viewport = element_ref();
    let offset = signal(0.0f64);
    let running = signal(true);
    let paused = signal(false);
    provide_context(ClampScroll {
        viewport,
        offset: computed(move || offset.get()),
    });
    view()
        .child(
            view()
                .h_8()
                .test_id("connection")
                .on_press(move |_: &()| paused.update(|v| *v = !*v)),
        )
        .child(
            view()
                .h_8()
                .test_id("finish")
                .on_press(move |_: &()| running.set(false)),
        )
        .child(
            scroll()
                .element_ref(&viewport)
                .test_id("viewport")
                .w(px(288.0))
                .h(px(100.0))
                .on_scroll(move |e: &ScrollEvent| offset.set(e.offset.y.0 as f64))
                .child(
                    activity_divider()
                        .test_id("divider")
                        .running(running)
                        .paused(paused)
                        .started_at(Some(nsh_core::time::unix_ms() - 98000.0))
                        .label(move || {
                            SharedString::from(if running.get() {
                                "Preparing conversation"
                            } else {
                                "Conversation ready"
                            })
                        }),
                )
                .child(view().h(px(800.0)).test_id("following")),
        )
}

#[test]
fn native_motion_and_clock_follow_visibility_connection_and_completion() {
    let root = nsh_testing::windowed_root::<Progress>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Phone;
    config.environment.os = Os::Ios;
    let mut app = Headless::start(config).unwrap();
    let host = Arc::new(Mutex::new((Animator::default(), None)));
    let seen = host.clone();
    app.observe(move |_, batch| {
        let mut record = seen.lock().unwrap();
        for item in &batch.items {
            record.0.apply(item);
            if let MountItem::Shader {
                layer: Some(layer), ..
            } = item
            {
                record.1 = Some(layer.paused);
            }
        }
    });
    let motion = |active: bool| {
        let state = host.lock().unwrap();
        assert_eq!(state.1, Some(!active));
        assert_eq!(state.0.animating(), active);
    };
    let clock = |app: &Headless| app.screen().texts().iter().any(|t| t.starts_with("· "));
    app.wait_for("text:Preparing conversation").unwrap();
    app.settle();
    let bounds = |app: &Headless, id: &str| app.screen().layout(id).unwrap().unwrap().bounds;
    let following = bounds(&app, "id:following");
    assert_eq!(bounds(&app, "id:divider").size.height, px(24.0));
    motion(true);
    assert!(clock(&app));
    // Replay the native graph well beyond the first loop, without a rerender.
    let sample = |time| {
        let mut state = host.lock().unwrap();
        state.0.tick(time);
        let mut phase = None;
        state.0.write(Some, |_, _, slots| {
            if let [(_, progress)] = slots {
                phase = Some(progress.number());
            }
        });
        phase.unwrap()
    };
    for tick in 0..9800 {
        sample(f64::from(tick) / 100.0);
    }
    assert_ne!(sample(98.0), sample(98.4));
    app.scroll("id:viewport", px(300.0)).unwrap();
    app.settle();
    motion(false);
    app.scroll("id:viewport", px(-300.0)).unwrap();
    app.settle();
    motion(true);
    for lifecycle in [
        Lifecycle::Background,
        Lifecycle::Inactive,
        Lifecycle::Active,
    ] {
        app.set_environment("lifecycle", |env| env.lifecycle = lifecycle)
            .unwrap();
        app.settle();
        motion(lifecycle == Lifecycle::Active);
    }
    for reduced in [true, false] {
        app.set_environment("motion", |env| env.reduce_motion = reduced)
            .unwrap();
        app.settle();
        motion(!reduced);
        assert!(clock(&app));
    }
    for online in [false, true] {
        app.press("id:connection").unwrap();
        app.settle();
        motion(online);
        assert_eq!(clock(&app), online);
    }
    app.press("id:finish").unwrap();
    app.wait_for("text:Conversation ready").unwrap();
    app.settle();
    motion(false);
    assert!(!clock(&app));
    assert_eq!(bounds(&app, "id:following"), following);
}
