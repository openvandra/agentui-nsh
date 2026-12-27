//! Measure mounted text, including the live summary of a folded run.
use agentui::components::{self, AgentPartStatus, AgentTurnPart, AgentTurnStatus};
use agentui::conversation::turn::{AgentTurnLabels, tool_title};
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_core::{ApproxTextEngine, EllipsizeMode, TextEngine};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn command(id: &str, value: &str, status: AgentPartStatus) -> AgentTurnPart {
    AgentTurnPart {
        id: id.to_owned().into(),
        status: Some(status),
        kind: Some("command".into()),
        command: Some(value.to_owned().into()),
        ..Default::default()
    }
}

#[test]
fn command_words_follow_the_action_and_keep_the_script_for_details() {
    use AgentPartStatus::*;
    let labels = AgentTurnLabels::default();
    let script = "  make build\nmake check\n";
    for (value, state, expected) in [
        (script, Running, "Running a script"),
        (script, Done, "Ran a script"),
        (script, Waiting, "Wants to run make build"),
        (script, Error, "Ran a script"),
        ("cd app && make", Running, "Running make"),
        ("make", Done, "Ran make"),
        ("cat src/main.rs", Done, "Read main.rs"),
        ("rg needle src", Running, "Searching for needle"),
    ] {
        let part = command("step", value, state);
        assert_eq!(tool_title(&part, &labels, false).as_ref(), expected);
        assert_eq!(part.command.as_deref(), Some(value));
    }
}

fn samples() -> [String; 4] {
    [
        format!("make {}", "build check ".repeat(40)),
        format!("make {}\nmake check", "build ".repeat(65)),
        format!("echo {}", "x".repeat(500)),
        format!("echo {}", "查找文件".repeat(60)),
    ]
}

#[component]
fn CommandRows() -> impl IntoElement {
    let mut rows = view().test_id("column");
    for (i, value) in samples().iter().enumerate() {
        for state in [AgentPartStatus::Running, AgentPartStatus::Done] {
            let id = format!("step-{i}-{state:?}");
            let mut part = command(&id, value, state);
            // Explicit titles must still fit when the command would be summarized.
            part.title = Some(format!("{id} {value}").into());
            rows = rows.child(
                components::agent_turn()
                    .id(SharedString::from(format!("turn-{id}")))
                    .status(if state == AgentPartStatus::Running {
                        AgentTurnStatus::Running
                    } else {
                        AgentTurnStatus::Done
                    })
                    .parts(vec![part]),
            );
        }
        let first = command(&format!("first-{i}"), "make", AgentPartStatus::Done);
        let mut live = command(&format!("live-{i}"), value, AgentPartStatus::Running);
        live.title = Some(format!("summary-{i} {value}").into());
        rows = rows.child(
            components::agent_turn()
                .id(SharedString::from(format!("group-{i}")))
                .status(AgentTurnStatus::Running)
                .parts(vec![first, live]),
        );
    }
    components::agent_app_column().child(rows)
}

#[test]
fn long_command_titles_fit_the_column_with_a_tail_ellipsis() {
    let mut failures = Vec::new();
    for width in [1200.0, 600.0, 390.0] {
        let root =
            nsh_testing::windowed_root::<CommandRows>().tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.viewport = Size::new(px(width), px(3000.0));
        config.environment.idiom = if width == 390.0 {
            Idiom::Phone
        } else {
            Idiom::Desktop
        };
        config.environment.os = nsh_core::platform::Os::MacOs;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:first-3:run").unwrap();
        let nodes = app.screen().layout_nodes();
        let bounds = |id: &str| {
            nodes
                .iter()
                .find(|n| n.test_id.as_deref() == Some(id))
                .unwrap()
                .bounds
        };
        let column = bounds("column");
        assert!((column.size.width.0 - (width.min(784.0) - 32.0)).abs() <= 1.0);
        for i in 0..4 {
            for name in [
                format!("step-{i}-Running"),
                format!("step-{i}-Done"),
                format!("summary-{i}"),
            ] {
                let line = nodes
                    .iter()
                    .filter_map(|n| n.text.as_ref())
                    .find(|t| t.text.text.starts_with(&name) && t.content.size.width.0 > 0.0)
                    .unwrap_or_else(|| panic!("missing {name}"));
                let natural = ApproxTextEngine.measure(&ApproxTextEngine.prepare(&line.text), None);
                let box_ = line.content;
                let right = box_.origin.x.0 + box_.size.width.0;
                let end = column.origin.x.0 + column.size.width.0;
                let parent = if name.starts_with("summary") {
                    bounds(&format!("first-{i}:run"))
                } else {
                    bounds(&format!("{name}:title"))
                };
                let limit = end.min(parent.origin.x.0 + parent.size.width.0);
                let lines = line.text.max_lines;
                let mode = line.text.ellipsize;
                println!(
                    "{width} {name} natural={} right={right} limit={limit} lines={lines} {mode:?}",
                    natural.width.0
                );
                if natural.width <= box_.size.width
                    || right > limit + 1.0
                    || lines != 1
                    || mode != EllipsizeMode::Tail
                {
                    failures.push((width, name));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[component]
fn TraceTitles() -> impl IntoElement {
    use agentui::ui::{self, TraceLineStatus};
    let mut rows = view().w(px(320.0)).test_id("traces");
    for status in [Some(TraceLineStatus::Running), None] {
        rows = rows.child(
            ui::trace_line()
                .status(status)
                .child(ui::trace_icon())
                .child(ui::trace_title().child(format!("long {}", "a".repeat(200))))
                .child(ui::trace_description().child("5 files")),
        );
    }
    rows
}

#[test]
fn trace_titles_leave_room_for_their_description_with_or_without_shaders() {
    let mut failures = Vec::new();
    for shaders in [true, false] {
        let root =
            nsh_testing::windowed_root::<TraceTitles>().tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.shaders = shaders;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:traces").unwrap();
        let nodes = app.screen().layout_nodes();
        let titles: Vec<_> = nodes
            .iter()
            .filter_map(|n| n.text.as_ref())
            .filter(|t| t.text.text.starts_with("long "))
            .collect();
        assert_eq!(titles.len(), 2);
        for title in titles {
            let right = title.content.origin.x.0 + title.content.size.width.0;
            println!("shaders={shaders} trace right={right}");
            if right >= 320.0
                || title.text.max_lines != 1
                || title.text.ellipsize != EllipsizeMode::Tail
            {
                failures.push((shaders, right));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
