//! Measure engine work from the signal write through the same render commit.
//! Platform settlement (which may time out) is deliberately outside the sample.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use agentui::{components, ui};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

static CASE: AtomicUsize = AtomicUsize::new(0);
static MICROS: AtomicUsize = AtomicUsize::new(0);

#[component]
fn Update() -> impl IntoElement {
    let case = CASE.load(Ordering::Relaxed);
    let data = signal(SharedString::default());
    let count = signal(false);
    let fixture: SharedString = match case {
        0..=2 => "let x = 1;\n".repeat([100, 300, 600][case]),
        3 => format!(r#"{{"items":[{}0]}}"#, "123456789,".repeat(200000)),
        4 => format!("{} | b\n\n", "word ".repeat(20)).repeat(1000),
        5 => "pub fn x() {}\n".repeat(10000),
        _ => String::new(),
    }
    .into();
    let rows = stored(Some(
        (0..500)
            .map(|i| vec![SharedString::from(i.to_string())])
            .collect::<Vec<_>>(),
    ));
    let table = signal(Vec::<Vec<SharedString>>::new());
    let body = match case {
        0..=2 => ui::code_block()
            .child(
                ui::code_block_content()
                    .line_numbers(true)
                    .wrap(true)
                    .text(move || Some(data.get())),
            )
            .into_element(),
        3 => components::tool_call_data().value(data).into_element(),
        4 => components::markdown()
            .streaming(true)
            .children(data)
            .into_element(),
        5 => components::code_viewer()
            .name(Some("main.rs".into()))
            .code(data)
            .into_element(),
        _ => components::table_preview()
            .columns(vec!["Count".into()])
            .rows(table)
            .into_element(),
    };
    view()
        .size_full()
        .child(
            nsh_base::button()
                .test_id("update")
                .on_press(move || {
                    let start = Instant::now();
                    if case == 6 {
                        table.set(rows.replace(None).unwrap());
                    } else {
                        data.set(fixture.clone());
                    }
                    count.set(true);
                    nsh_core::element::after_render(move || {
                        MICROS.store(start.elapsed().as_micros() as usize + 1, Ordering::Release);
                    });
                })
                .child("Update"),
        )
        .child(text(move || if count.get() { "Updated" } else { "Ready" }))
        .child(body)
}

#[test]
fn bounded_render_commits() {
    let mut worst = 0;
    for case in 0..=6 {
        CASE.store(case, Ordering::Relaxed);
        let mut samples = [0; 3];
        for sample in &mut samples {
            MICROS.store(0, Ordering::Relaxed);
            let root = Root::of::<Update>().tokens(agentui::theme::snapshot_tokens());
            let mut app = Headless::start(EngineConfig::new(root)).unwrap();
            app.wait_for("Ready").unwrap();
            app.press("id:update").unwrap();
            app.wait_for("Updated").unwrap();
            *sample = MICROS.load(Ordering::Acquire);
            assert!(*sample > 0);
        }
        println!("RENDER case={case} us={samples:?}");
        samples.sort();
        worst = worst.max(samples[1]);
    }
    // A shared CI machine names a wider limit, as in frame_budget.
    let limit = std::env::var("AGENTUI_FRAME_BUDGET_MS").map_or(16.0, |ms| {
        ms.parse::<f64>()
            .expect("AGENTUI_FRAME_BUDGET_MS is milliseconds")
    });
    assert!(
        (worst as f64) < limit * 1000.0,
        "slowest median {worst} us, limit {limit} ms"
    );
}
