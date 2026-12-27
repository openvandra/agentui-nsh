//! Headless update latency including input dispatch, reconciliation and layout.
use std::time::Instant;

use agentui::{components, ui};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[component]
fn Frames() -> impl IntoElement {
    let count = signal(0usize);
    let data = signal(SharedString::default());
    let cases = [
        "let x = 1;\n".repeat(100),
        "let x = 1;\n".repeat(1000),
        "let x = 1;\n".repeat(10000),
        format!(r#"{{"items":[{}0]}}"#, "123456789,".repeat(200000)),
        format!("{} | b\n\n", "word ".repeat(20)).repeat(1000),
    ];
    let tail: SharedString = format!("{}next", cases[4]).into();
    let cases: Vec<SharedString> = cases.into_iter().map(Into::into).collect();
    view()
        .size_full()
        .child(
            nsh_base::button()
                .test_id("step")
                .on_press(move || {
                    let n = count.get_untracked();
                    data.set(cases.get(n).cloned().unwrap_or_else(|| tail.clone()));
                    count.set(n + 1);
                })
                .child("Step"),
        )
        .child(when(
            move || count.get() < 4,
            move || {
                ui::code_block().child(
                    ui::code_block_content()
                        .text(move || Some(data.get()))
                        .line_numbers(true)
                        .wrap(true),
                )
            },
        ))
        .child(when(
            move || count.get() == 4,
            move || components::tool_call_data().value(data),
        ))
        .child(when(
            move || count.get() >= 5,
            move || components::markdown().streaming(true).children(data),
        ))
}

#[test]
fn frame_budget() {
    let mut runs = [[0.0; 3]; 6];
    for run in 0..3 {
        let root = Root::of::<Frames>().tokens(agentui::theme::snapshot_tokens());
        let mut app = Headless::start(EngineConfig::new(root)).unwrap();
        app.wait_for("id:step").unwrap();
        for (i, samples) in runs.iter_mut().enumerate() {
            let start = Instant::now();
            app.press("id:step").unwrap();
            samples[run] = start.elapsed().as_secs_f64() * 1000.0;
            println!("FRAME case={i} run={run} ms={:.3}", samples[run]);
        }
    }
    // Shared CI machines are slower than a desktop and set their own limit.
    let limit = std::env::var("AGENTUI_FRAME_BUDGET_MS")
        .map_or(16.0, |ms| ms.parse().expect("a number of milliseconds"));
    for mut samples in runs {
        samples.sort_by(f64::total_cmp);
        assert!(samples[1] < limit, "{samples:?}");
    }
}

#[component]
fn ManyRows() -> impl IntoElement {
    components::table_preview()
        .columns(vec!["Count".into()])
        .rows(
            (0..500)
                .map(|i| vec![SharedString::from(format!("Row {i}"))])
                .collect::<Vec<_>>(),
        )
}

#[test]
fn large_table_pages_keep_the_rest_accessible() {
    let root = Root::of::<ManyRows>().tokens(agentui::theme::snapshot_tokens());
    let mut app = Headless::start(EngineConfig::new(root)).unwrap();
    app.wait_for("text:Row 0").unwrap();
    assert!(app.screen().count("text:Row 499").unwrap() == 0);
    app.press("id:table-next").unwrap();
    app.wait_for("text:Row 20").unwrap();
    app.press("id:table-previous").unwrap();
    app.wait_for("text:Row 0").unwrap();
}
