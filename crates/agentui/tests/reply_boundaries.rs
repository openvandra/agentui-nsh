//! Native link routing and transient counts in a streaming code block.
use agentui::{components, ui};
use nsh_base::text_view::{TextViewLinkPressEvent, TextViewLinks};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use std::sync::Mutex;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut cfg = EngineConfig::new(root);
    cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
    cfg.environment.os = nsh_core::platform::Os::MacOs;
    cfg.viewport = Size::new(px(800.), px(1000.));
    Headless::start(cfg).unwrap()
}

#[component]
fn LinkRouting() -> impl IntoElement {
    let last = signal(SharedString::default());
    view().w(px(660.)).child(text(move || last.get())).child(
        components::markdown()
            .links(TextViewLinks::Report)
            .link_protocols(vec!["example".into()])
            .on_link_press(move |e: &TextViewLinkPressEvent| last.set(e.url.clone()))
            .children(concat!(
                "# [HeadingTarget](https://example.test/heading)\n\n",
                "[BodyTarget](https://example.test/body)\n\n",
                "- [ListTarget](https://example.test/list)\n\n",
                "| Name |\n| --- |\n| [TableTarget](https://example.test/table) |\n\n",
                "Read this[^1].\n\n[^1]: [NoteTarget](https://example.test/note)"
            )),
    )
}

#[test]
fn all_markdown_positions_report_their_link_to_the_same_callback() {
    let mut app = start::<LinkRouting>();
    app.wait_for("text:BodyTarget").unwrap();
    let mut missed = Vec::new();
    for (name, path) in [
        ("Body", "body"),
        ("List", "list"),
        ("Table", "table"),
        ("Note", "note"),
        ("Heading", "heading"),
    ] {
        let label = format!("text:{name}Target");
        let url = format!("text:https://example.test/{path}");
        if app.press(&label).is_err()
            || app
                .wait_for_within(&url, std::time::Duration::from_millis(500))
                .is_err()
        {
            missed.push(name);
        }
        println!("{name} {:?}", app.screen().texts());
    }
    assert!(missed.is_empty(), "unreported presses: {missed:?}");
}

static COUNTS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

#[component]
fn GrowingCode() -> impl IntoElement {
    let code = signal(SharedString::from("const answer = 42;\r\n".repeat(1200)));
    let labels = ui::CodeBlockLabels {
        lines: agentui::func::Func(std::rc::Rc::new(|n: f64| {
            COUNTS.lock().unwrap().push(n as usize);
            SharedString::from(format!("rows={n}"))
        }) as std::rc::Rc<dyn Fn(f64) -> SharedString>),
        ..Default::default()
    };
    view()
        .w(px(520.))
        .child(
            nsh_base::button()
                .on_press(move || {
                    code.update(|s| *s = format!("{s}next\n").into());
                })
                .child("Append"),
        )
        .child(
            nsh_base::button()
                .on_press(move || {
                    code.set("a\r\nb\n".into());
                })
                .child("Replace"),
        )
        .child(
            ui::code_block().labels(labels).lines(Some(5)).child(
                ui::code_block_content()
                    .wrap(true)
                    .line_numbers(true)
                    .max_height(Some(180.0))
                    .text(move || Some(code.get())),
            ),
        )
}

#[test]
fn large_code_keeps_its_count_across_show_all_and_live_updates() {
    let mut app = start::<GrowingCode>();
    app.wait_for("text:rows=1200").unwrap();
    COUNTS.lock().unwrap().clear();
    app.press("text:Show all").unwrap();
    app.wait_for("text:Show less").unwrap();
    app.wait_for("text:rows=1200").unwrap();
    let on_open = COUNTS.lock().unwrap().clone();
    for _ in 0..16 {
        app.press("text:Append").unwrap();
    }
    app.wait_for("text:rows=1216").unwrap();
    let counts = COUNTS.lock().unwrap().clone();
    println!("on open {on_open:?}, including appends {counts:?}");
    app.press("text:Replace").unwrap();
    app.wait_for_gone("text:Show less", std::time::Duration::from_secs(2))
        .unwrap();
    assert!(
        counts.iter().all(|&n| n >= 1200) && counts.windows(2).all(|pair| pair[0] <= pair[1]),
        "line count regressed: {counts:?}"
    );
}

static UNMOUNTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[component]
fn ObserveFold() -> impl IntoElement {
    let block = use_context::<ui::CodeBlockState>().unwrap();
    effect(move || {
        if block.open.get() && !block.long.get() {
            UNMOUNTED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    });
    view()
}

#[component]
fn UnwrappedCode() -> impl IntoElement {
    view().w(px(520.)).child(
        ui::code_block().lines(Some(5)).child(observe_fold()).child(
            ui::code_block_content()
                .wrap(false)
                .line_numbers(true)
                .max_height(Some(180.0))
                .text(Some(SharedString::from(
                    "unwrapped line content\n".repeat(1300),
                ))),
        ),
    )
}

#[test]
fn opening_large_unwrapped_code_never_unmounts_the_fold_bar() {
    let mut app = start::<UnwrappedCode>();
    app.wait_for("text:1300 lines").unwrap();
    app.press("text:Show all").unwrap();
    app.wait_for("text:Show less").unwrap();
    app.wait_for("text:1300 lines").unwrap();
    assert!(!UNMOUNTED.load(std::sync::atomic::Ordering::Relaxed));
}

#[component]
fn ChipOnlyFocus() -> impl IntoElement {
    let focused = signal(false);
    view()
        .w(px(660.))
        .child(
            components::markdown()
                .chips_only(true)
                .links(TextViewLinks::Report)
                .children("# [Join](https://example.test/#/invites/sample)"),
        )
        .child(
            components::markdown()
                .chips_only(true)
                .children("## WWW.example.test"),
        )
        .child(
            components::markdown()
                .chips_only(true)
                .link_protocols(vec!["example".into()])
                .chip_urls(Some(Vec::<SharedString>::new()))
                .children("- [Pair](example://pair) [Site](https://example.test/)"),
        )
        .child(
            view()
                .focusable(true)
                .on_focus(move || focused.set(true))
                .child(text(move || {
                    if focused.get() {
                        "Reached stop"
                    } else {
                        "Stop"
                    }
                })),
        )
}

#[test]
fn disabled_links_have_no_tab_stops_or_press_actions() {
    let mut app = start::<ChipOnlyFocus>();
    app.wait_for("text:Join").unwrap();
    app.wait_for("text:WWW.example.test").unwrap();
    app.press_key("tab").unwrap();
    app.wait_for("text:Reached stop").unwrap();
    assert!(app.press("text:Join").is_err());
    assert!(app.press("text:WWW.example.test").is_err());
}
