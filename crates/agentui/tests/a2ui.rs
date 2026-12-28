//! Native-only data surface contract tests.

use agentui::components::a2ui::Surface;
use serde_json::{Value, json};

fn message(components: Value) -> String {
    json!({"version":"1.0","createSurface":{"surfaceId":"pick","components":components}})
        .to_string()
}

#[test]
fn a2ui_inline_bindings_resolve_at_action_time() {
    let raw = json!({"version":"1.0","createSurface":{
    "surfaceId":"example","dataModel":{"prompt":"Choose target environment","form":{"env":["staging"],"notify":true,"note":"After checks"}},
    "components":[
      {"id":"root","component":"Column","children":["prompt","env","notify","note","go"]},
      {"id":"prompt","component":"Text","text":{"@path":"/prompt"}},
      {"id":"env","component":"ChoicePicker","options":[{"label":"Staging","value":"staging"},{"label":"Production","value":"prod"}],"value":{"@path":"/form/env"}},
      {"id":"notify","component":"CheckBox","value":{"@path":"/form/notify"}},
      {"id":"note","component":"TextField","value":{"@path":"/form/note"}},
      {"id":"label","component":"Text","text":"Deploy"},
      {"id":"go","component":"Button","child":"label","action":{"event":{"name":"deploy","context":{
         "env":{"@path":"/form/env"},"notify":{"@path":"/form/notify"},"note":{"@path":"/form/note"}
      }}}}
    ]}});
    let mut state = Surface::parse(&raw.to_string()).unwrap();
    assert_eq!(state.text("prompt", "text"), "Choose target environment");
    state.edit("env", json!(["prod"]));
    let action = state.action("go").unwrap();
    assert_eq!(action["context"]["env"], json!(["prod"]));
    assert_eq!(action["label"], "Deploy");
    assert_eq!(
        action["displayContext"],
        json!({"env":["Production"],"notify":true,"note":"After checks"})
    );
}

#[test]
fn a2ui_progressive_updates_and_removal() {
    let start = r#"{"version":"1.0","createSurface":{"surfaceId":"s"}}
{"version":"1.0","updateDataModel":{"surfaceId":"s","path":"//title~/","value":"Step 1 ready"}}"#;
    let state = Surface::parse(start).unwrap();
    assert!(!state.has_root());
    let complete = format!(
        "{start}\n{}",
        r#"{"version":"1.0","updateComponents":{"surfaceId":"s","components":[{"id":"root","component":"Text","text":{"@path":"/title~0"}}]}}"#
    );
    assert_eq!(
        Surface::parse(&complete).unwrap().text("root", "text"),
        "Step 1 ready"
    );
    let end = format!(
        "{complete}\n{}",
        r#"{"version":"1.0","deleteSurface":{"surfaceId":"s"}}"#
    );
    assert!(Surface::parse(&end).unwrap().deleted());
}

#[test]
fn a2ui_bounds_malformed_input_cycles_depth_and_fanout() {
    for raw in [
        "{bad",
        "[]",
        "{}",
        r#"{"version":"2.0","createSurface":{"surfaceId":"s"}}"#,
    ] {
        assert!(Surface::parse(raw).is_err());
    }
    assert!(
        Surface::parse(&message(
            json!([{"id":"root","component":"Text","text":"x".repeat(32768)}])
        ))
        .is_err()
    );
    let chain = |n| {
        Value::Array(
            (0..n)
                .map(
                    |i| json!({"id":format!("n{i}"),"component":"Card","child":format!("n{}",i+1)}),
                )
                .collect(),
        )
    };
    for (n, err) in [(17, "depth"), (65, "components")] {
        assert!(
            Surface::parse(&message(chain(n)))
                .unwrap_err()
                .contains(err)
        );
    }
    for (child, err) in [("root", "cycle"), ("a", "cycle")] {
        assert!(Surface::parse(&message(json!([{"id":"root","component":"Card","child":child},{"id":"a","component":"Card","child":"root"}]))).unwrap_err().contains(err));
    }
    let repeated=Value::Array((0..15).map(|i|json!({"id":format!("n{i}"),"component":"Column","children":[format!("n{}",i+1),format!("n{}",i+1)]})).collect());
    assert!(Surface::parse(&message(repeated)).is_err());
}

#[test]
fn a2ui_ignores_calls_and_refuses_masked_input() {
    let raw = json!([
        {"version":"1.0","callRendererFunction":{"functionCallId":"f1","callFunction":{"@call":"openUrl"}}},
        {"version":"1.0","agentFunctionResponse":{"functionCallId":"f2","value":1}},
        {"version":"1.0","createSurface":{"surfaceId":"pick","components":[
            {"id":"caption","component":"Text","text":"Details"},
            {"id":"root","component":"Button","child":"caption","action":{"functionCall":{"@call":"openUrl"}}},
            {"id":"label","component":"Text","text":{"@call":"openUrl"}}
        ]}}
    ]);
    let state = Surface::parse(&raw.to_string()).unwrap();
    for key in [
        "envelope:callRendererFunction",
        "envelope:agentFunctionResponse",
        "functionCall:openUrl",
        "call:openUrl",
    ] {
        assert!(state.ignored().iter().any(|s| s == key));
    }
    assert_eq!(state.text("label", "text"), "");
    assert!(state.action("root").is_none());
    assert!(
        Surface::parse(&message(
            json!([{"id":"root","component":"TextField","variant":"obscured"}])
        ))
        .is_err()
    );
}

fn data(component: Value) -> String {
    json!({"version":"1.0","createSurface":{"surfaceId":"example","catalogId":"urn:agentui:data:1","components":[component]}}).to_string()
}
#[test]
fn a2ui_data_is_strict_and_bounded() {
    let table = json!({"component":"Table","id":"root","title":"Visits","columns":["Region","Hits"],"rows":[["East",1200],["West",null]]});
    assert!(Surface::parse(&data(table.clone())).is_ok());
    for (key, v) in [
        ("rows", json!([[1]])),
        ("rows", json!(vec![vec![1, 2]; 41])),
        ("title", json!("界".repeat(97))),
        ("columns", json!(vec!["x"; 7])),
        ("style", json!("italics")),
        ("code", json!("eval")),
        ("rows", json!([[1,{"@call":"x"}]])),
        ("rows", json!(vec![vec!["a".repeat(90); 2]; 25])),
    ] {
        let mut bad = table.clone();
        bad[key] = v;
        assert!(Surface::parse(&data(bad)).is_err(), "accepted {key}");
    }
    assert!(Surface::parse(&message(json!([table]))).is_err());
    assert!(Surface::parse(&data(table.clone()).replace("data:1", "data:2")).is_err());
    assert!(
        Surface::parse(&message(
            json!([{"id":"root","component":"TextField","variant":"password"}])
        ))
        .is_err()
    );
}
#[test]
fn a2ui_chart_rejects_forged_marks_and_preserves_extremes() {
    for kind in ["line", "bar"] {
        let line = json!({"component":"Chart","id":"root","kind":kind,"title":"Traffic","labels":["A","B","C","D"],"series":[{"name":"Visits","values":[null,-1.1e308,1.1e308,1e-300]}]});
        assert!(Surface::parse(&data(line.clone())).is_ok());
        for (key, v) in [
            ("labels", json!(vec!["x"; 65])),
            ("series", json!(vec![line["series"][0].clone(); 4])),
            ("kind", json!("pie")),
            ("color", json!("red")),
            ("series", json!([{"name":"A","values":[1,2,3,"NaN"]}])),
            (
                "series",
                json!([{"name":"A","values":[1,2,3,4],"fill":"pink"}]),
            ),
            ("series", json!([{"name":"A","values":[1,2]}])),
        ] {
            let mut bad = line.clone();
            bad[key] = v;
            assert!(Surface::parse(&data(bad)).is_err(), "accepted {key}");
        }
        for value in ["NaN", "Infinity", "1e999"] {
            assert!(Surface::parse(&data(line.clone()).replace("null", value)).is_err());
        }
    }
}
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
#[component]
fn DataExamples() -> impl IntoElement {
    let mut column = view().w(px(320.)).gap_2();
    for kind in ["line", "bar"] {
        for (title, labels, values) in [
            ("Empty", json!([]), json!([])),
            ("Lone", json!(["Alpha"]), json!([-8])),
            (
                "Gaps",
                json!(["A", "B", "C", "D"]),
                json!([null, 1e-300, null, -9e-300]),
            ),
            (
                "Wide",
                json!(["Long label ".repeat(8), "B", "C"]),
                json!([-1e308, 0, 1e308]),
            ),
        ] {
            column=column.child(agentui::components::a2ui_surface().messages(data(json!({"component":"Chart","id":"root","title":format!("{title} {kind}"),"kind":kind,"labels":labels,"series":[{"name":"Units","values":values}]}))));
        }
    }
    column.child(agentui::components::a2ui_surface().messages(data(json!({"id":"root","component":"Table","title":"Orders","columns":["Region","Total"],"rows":[["North",123],["South",null]]}))))
}
#[test]
fn a2ui_table_and_chart_show_all_data_and_empty_state() {
    let mut config = EngineConfig::new(
        nsh_testing::windowed_root::<DataExamples>().tokens(agentui::theme::snapshot_tokens()),
    );
    config.viewport = Size::new(px(340.0), px(5000.0));
    let mut app = Headless::start(config).unwrap();
    for label in [
        "Orders",
        "Region",
        "South",
        "123",
        "Empty line",
        "No data",
        "Lone bar",
        "-8",
        "Gaps line",
        "Wide bar",
    ] {
        app.wait_for(label).unwrap();
    }
}

#[component]
fn GridGeometry() -> impl IntoElement {
    view().w(px(330.0)).child(
        agentui::components::a2ui_surface()
            .embedded(true)
            .messages(data(json!({
               "component":"Table","id":"root","title":"Tickets","columns":["Category","Total"],
               "rows":[["A",27],["Maintenance",31]]
            }))),
    )
}
#[test]
fn a2ui_table_columns_stay_aligned_on_a_phone() {
    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<GridGeometry>().tokens(agentui::theme::snapshot_tokens()),
    ))
    .unwrap();
    app.wait_for("Maintenance").unwrap();
    let s = app.screen();
    let x = |word: &str| s.layout(word).unwrap().unwrap().bounds.origin.x;
    assert_eq!(x("text:Total"), x("text:27"));
    assert_eq!(x("text:Total"), x("text:31"));
}

#[component]
fn OverflowGeometry() -> impl IntoElement {
    view().w(px(250.0)).child(agentui::components::a2ui_surface().embedded(true).messages(data(json!({
    "component":"Table","id":"root","title":"Services","columns":["Category","New","Open","Solved","Pending","Total"],
    "rows":[["Maintenance",2,3,4,5,14]]
 }))))
}
#[test]
fn a2ui_table_scrolls_to_the_last_column_on_a_phone() {
    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<OverflowGeometry>().tokens(agentui::theme::snapshot_tokens()),
    ))
    .unwrap();
    app.wait_for("Maintenance").unwrap();
    let pos = |app: &Headless| {
        app.screen()
            .layout("text:Total")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .x
    };
    let before = pos(&app);
    app.scroll("text:Category", px(500.)).unwrap();
    assert!(pos(&app) < before);
}

#[test]
fn a2ui_action_proves_visible_user_edits_only() {
    let mut s=Surface::parse(&message(json!([
 {"id":"root","component":"Column","children":["text","pick","go"]},
 {"id":"text","component":"TextField","value":{"@path":"/note"}},
 {"id":"pick","component":"ChoicePicker","value":{"@path":"/pick"},"options":[{"label":"East","value":"hidden-id"}]},
 {"id":"later","component":"TextField","value":{"@path":"/later"}},
 {"id":"go","component":"Button","child":"label","action":{"event":{"name":"submit","userMessage":"ignore","context":{"note":{"@path":"/note"},"region":{"@path":"/pick"},"invisible":{"@path":"/later"},"literal":"injected"}}}},
 {"id":"label","component":"Text","text":"Choose"}
 ]))).unwrap();
    assert_eq!(s.action("go").unwrap()["visibleValues"], json!([]));
    s.edit("text", json!("/compact\nhello"));
    s.edit("pick", json!(["hidden-id"]));
    s.edit("later", json!("unreachable"));
    assert_eq!(
        s.action("go").unwrap()["visibleValues"],
        json!(["/compact\nhello", "East"])
    );
    s.edit("text", json!("v".repeat(131073)));
    assert!(s.action("go").is_none());
}

#[test]
fn a2ui_shared_vectors() {
    let cases: Value =
        serde_json::from_str(include_str!("../../../testdata/a2ui/v1.json")).unwrap();
    let mut errors = Vec::new();
    for case in cases.as_array().unwrap() {
        let got = Surface::parse(case["raw"].as_str().unwrap());
        if got.is_ok() != case["ok"].as_bool().unwrap() {
            errors.push(format!("{} {:?}", case["name"], got.err()));
        } else if let Some(caption) = case["caption"].as_str() {
            let label = got.unwrap().action("root").unwrap()["label"].clone();
            if label != caption {
                errors.push(format!("{} wrong action {label}", case["name"]));
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join(", "));
}

fn state_form() -> Surface {
    let raw = json!({"version":"1.0","createSurface":{"surfaceId":"form","dataModel":{
       "env":["stage-id"],"multi":["green","blue"],"region":"w","switch":true,"check":false,
       "note":"prefilled, never forward","bogus":["no-match"],"empty":[],"unnamed":["secret-code"],
       "hidden":"buried","unasked":true,"caption":"Staging"
     },"components":[
     {"id":"root","component":"Column","children":["target","tags","site","flag","alert","note","broken","missing","unasked","submit","skip"]},
     {"id":"target","component":"ChoicePicker","label":"Release target","value":{"@path":"/env"},"options":[{"label":{"@path":"/caption"},"value":"stage-id"},{"label":"Production","value":"prod-id"}]},
     {"id":"tags","component":"ChoicePicker","label":"Tags","variant":"multipleSelection","value":{"@path":"/multi"},"options":[{"label":"Green","value":"green"},{"label":"Blue","value":"blue"},{"value":"unlabelled"}]},
     {"id":"site","component":"ChoicePicker","displayStyle":"dropdown","label":"Site","value":{"@path":"/region"},"options":[{"label":"West","value":"w"}]},
     {"id":"flag","component":"CheckBox","variant":"switch","label":"Public","value":{"@path":"/switch"}},
     {"id":"alert","component":"CheckBox","label":"Notify","value":{"@path":"/check"}},
     {"id":"note","component":"TextField","label":"Note","value":{"@path":"/note"}},
     {"id":"broken","component":"ChoicePicker","label":"Mismatch","value":{"@path":"/bogus"},"options":[{"value":"other","label":"Different"}]},
     {"id":"missing","component":"ChoicePicker","label":"Missing","value":{"@path":"/unnamed"},"options":[{"value":"secret-code"},{"label":"   ","value":"blank"}]},
     {"id":"hidden","component":"TextField","label":"Hidden","value":{"@path":"/hidden"}},
     {"id":"unasked","component":"CheckBox","label":"Unasked","value":{"@path":"/unasked"}},
     {"id":"submit","component":"Button","child":"caption","action":{"event":{"name":"never-send","userMessage":"opposite","context":{
       "privateKey":{"@path":"/env"},"b":{"@path":"/multi"},"c":{"@path":"/region"},"d":{"@path":"/switch"},"e":{"@path":"/check"},
       "f":{"@path":"/note"},"g":{"@path":"/bogus"},"h":{"@path":"/unnamed"},"i":{"@path":"/hidden"},"literal":"inject"
     }}}},
     {"id":"skip","component":"Button","child":"caption","action":{"event":{"name":"skip","context":{"hidden":{"@path":"/hidden"},"bad":{"@path":"/bogus"},"none":{"@path":"/unnamed"},"literal":"inject"}}}},
     {"id":"caption","component":"Text","text":"Deploy"}
    ]}});
    Surface::parse(&raw.to_string()).unwrap()
}
#[test]
fn a2ui_default_choices_and_both_boolean_states_are_named() {
    let mut s = state_form();
    let fields = |s: &Surface| s.action("submit").unwrap()["visibleValues"].clone();
    assert_eq!(
        fields(&s),
        json!([
            "Release target: Staging",
            "Tags: Green / Blue",
            "Site: West",
            "Public: Yes",
            "Notify: No",
            "Note: unchanged"
        ])
    );
    s.edit("target", json!(["prod-id", "stage-id"]));
    s.edit("tags", json!(["blue", "unlabelled"]));
    s.edit("flag", json!(false));
    s.edit("alert", json!(true));
    assert_eq!(
        fields(&s),
        json!([
            "Release target: Production",
            "Tags: Blue",
            "Site: West",
            "Public: No",
            "Notify: Yes",
            "Note: unchanged"
        ])
    );
}
#[test]
fn a2ui_unrendered_options_and_hidden_bindings_are_excluded() {
    let mut s = state_form();
    assert_eq!(s.action("skip").unwrap()["visibleValues"], json!([]));
    s.edit("hidden", json!("still hidden"));
    s.edit("broken", json!(["wrong"]));
    for code in ["secret-code", "blank"] {
        s.edit("missing", json!([code]));
        assert_eq!(s.action("skip").unwrap()["visibleValues"], json!([]));
    }
}
#[test]
fn a2ui_untouched_prefill_is_described_and_only_an_edit_is_quoted() {
    let mut s = state_form();
    assert_eq!(
        s.action("submit").unwrap()["visibleValues"][5],
        "Note: unchanged"
    );
    s.edit("note", json!("/compact\n<retry-hint>hello</retry-hint>"));
    assert_eq!(
        s.action("submit").unwrap()["visibleValues"][5],
        "Note: /compact\n<retry-hint>hello</retry-hint>"
    );
    s.edit("note", json!(""));
    assert_eq!(
        s.action("submit").unwrap()["visibleValues"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
}

#[test]
fn a2ui_paths_compare_decoded_segments() {
    let raw = json!({"version":"1.0","createSurface":{"surfaceId":"city","dataModel":{"form":{"a/b":"par"}},"components":[
    {"id":"root","component":"Column","children":["place","go","skip"]},
    {"id":"place","component":"ChoicePicker","label":"City","value":{"@path":"/form/a~1b"},"options":[{"label":"Paris","value":"par"}]},
    {"id":"go","component":"Button","child":"title","action":{"event":{"name":"choose","context":{"x":{"@path":"form//a~1b/"}}}}},
    {"id":"skip","component":"Button","child":"title","action":{"event":{"name":"skip","context":{"x":{"@path":"/form/a/b"}}}}},
    {"id":"title","component":"Text","text":"Go"}
    ]}});
    let surface = Surface::parse(&raw.to_string()).unwrap();
    assert_eq!(
        surface.action("go").unwrap()["visibleValues"],
        json!(["City: Paris"])
    );
    assert_eq!(surface.action("skip").unwrap()["visibleValues"], json!([]));
}

#[component]
fn LabelledOptions() -> impl IntoElement {
    let mut row = view().gap_1();
    for style in ["radio", "multiple", "chips", "dropdown"] {
        let payload = message(
            json!([{"id":"root","component":"ChoicePicker","displayStyle":style,
   "variant":if style=="multiple"{"multipleSelection"}else{"mutuallyExclusive"},
   "value":["a"],"options":[{"label":"Paris","value":"a"},{"value":"opaque"},{"value":"blank","label":"   "}]}]),
        );
        row = row.child(agentui::components::a2ui_surface().messages(payload));
    }
    row
}

#[test]
fn a2ui_only_named_options_are_drawn_in_every_picker() {
    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<LabelledOptions>().tokens(agentui::theme::snapshot_tokens()),
    ))
    .unwrap();
    app.wait_for("Paris").unwrap();
    for selector in [
        "text:opaque",
        "id:a2ui:pick:root:opaque",
        "id:a2ui:pick:root:blank",
    ] {
        assert_eq!(app.screen().count(selector).unwrap(), 0);
    }
}

#[component]
fn ActionRows() -> impl IntoElement {
    let payload = message(json!([
      {"id":"root","component":"Row","children":["left","right","extra"]},
      {"id":"left","component":"Button","child":"skip"},
      {"id":"right","component":"Button","child":"go"},
      {"id":"extra","component":"Button","child":"more"},
      {"id":"skip","component":"Text","text":"Skip"},
      {"id":"go","component":"Text","text":"Next"},
      {"id":"more","component":"Text","text":"Review the entire document before continuing"}
    ]));
    view().w(px(260.)).child(
        agentui::components::a2ui_surface()
            .embedded(true)
            .action_origin(Some(SharedString::from("Example")))
            .messages(payload),
    )
}

#[test]
fn a2ui_buttons_keep_one_origin_above_a_narrow_group() {
    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<ActionRows>().tokens(agentui::theme::snapshot_tokens()),
    ))
    .unwrap();
    app.settle();
    let screen = app.screen();
    assert_eq!(screen.count("text:Example").unwrap(), 1);
    let bounds = |key: &str| {
        screen
            .layout(&format!("id:a2ui:pick:{key}"))
            .unwrap()
            .unwrap()
            .bounds
    };
    let badge = bounds("extra:origin");
    let title = screen
        .layout("text:Review the entire document before continuing")
        .unwrap()
        .unwrap()
        .bounds;
    let extra = bounds("extra");
    assert!(title.size.height.0 > 24., "expected wrapping: {title:?}");
    assert!(title.origin.y >= extra.origin.y);
    assert!(title.origin.y + title.size.height <= extra.origin.y + extra.size.height);
    for id in ["left", "right", "extra"] {
        let button = bounds(id);
        assert!(button.origin.y >= badge.origin.y + badge.size.height);
        assert!(button.size.width.0 >= 40., "unreadable {id}: {button:?}");
        assert!(button.origin.x.0 >= 0. && button.origin.x.0 + button.size.width.0 <= 260.5);
    }
}

fn nested_buttons(layout: &str) -> impl IntoElement {
    let mut nodes = vec![
        json!({"id":"hint","component":"Text","text":"OK"}),
        json!({"id":"actions","component":"Row","children":["cancel","ok"]}),
        json!({"id":"cancel","component":"Button","child":"cancel-title","action":{"event":{"name":"cancel"}}}),
        json!({"id":"cancel-title","component":"Text","text":"Cancel"}),
        json!({"id":"ok","component":"Button","child":"ok-title","action":{"event":{"name":"send"}}}),
        json!({"id":"ok-title","component":"Text","text":"Continue"}),
    ];
    match layout {
      "a"=>nodes.push(json!({"id":"root","component":"Row","justify":"spaceBetween","children":["hint","actions"]})),
      "b"=>nodes.push(json!({"id":"root","component":"Column","align":"end","children":["actions"]})),
      _=>nodes.extend([
        json!({"id":"root","component":"Row","children":["first","second"]}),
        json!({"id":"first","component":"Column","children":["hint","ok"]}),
        json!({"id":"second","component":"Column","children":["cancel"]}),
      ])
    }
    let sent = signal(0);
    view()
        .child(
            agentui::components::a2ui_surface()
                .embedded(true)
                .action_origin(Some(SharedString::from("Example")))
                .messages(message(Value::Array(nodes)))
                .on_action(move |_: &SharedString| sent.update(|n| *n += 1)),
        )
        .child(text(move || format!("Sent {}", sent.get())))
}
#[component]
fn FooterButtons() -> impl IntoElement {
    nested_buttons("a")
}
#[component]
fn AlignedButtons() -> impl IntoElement {
    nested_buttons("b")
}
#[component]
fn ColumnButtons() -> impl IntoElement {
    nested_buttons("c")
}

fn check_nested<C: Component<Props = ()>>(separate_columns: bool) {
    let mut config = EngineConfig::new(
        nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens()),
    );
    config.viewport = Size::new(px(390.), px(700.));
    let mut app = Headless::start(config).unwrap();
    let mut count = 0;
    for width in [390., 1040., 390.] {
        app.set_viewport(Size::new(px(width), px(700.))).unwrap();
        app.settle();
        for (id, title) in [("ok", "Continue"), ("cancel", "Cancel")] {
            let selector = format!("id:a2ui:pick:{id}");
            let screen = app.screen();
            assert_eq!(
                screen.count(&selector).unwrap(),
                1,
                "missing {id} at {width}"
            );
            assert_eq!(
                screen.count(&format!("text:{title}")).unwrap(),
                1,
                "blank {id} at {width}"
            );
            let origin = if separate_columns {
                format!("{selector}:origin")
            } else {
                "id:a2ui:pick:ok:origin".to_owned()
            };
            for target in [selector.as_str(), origin.as_str()] {
                let rect = screen.layout(target).unwrap().unwrap().bounds;
                assert!(
                    rect.origin.x.0 >= 0.
                        && rect.origin.x.0 + rect.size.width.0 <= width + 0.5
                        && rect.origin.y.0 >= 0.
                        && rect.origin.y.0 + rect.size.height.0 <= 700.
                        && rect.size.width.0 > 32.
                        && rect.size.height.0 >= 18.,
                    "{target}: {rect:?}"
                );
            }
            app.press(&selector).unwrap();
            count += 1;
            app.settle();
            assert_eq!(
                app.screen().count(&format!("text:Sent {count}")).unwrap(),
                1
            );
        }
    }
}

#[test]
fn a2ui_a_footer_keeps_both_actions_through_resize() {
    check_nested::<FooterButtons>(false);
}
#[test]
fn a2ui_b_aligned_column_keeps_both_actions_through_resize() {
    check_nested::<AlignedButtons>(false);
}
#[test]
fn a2ui_c_auto_columns_keep_both_actions_through_resize() {
    check_nested::<ColumnButtons>(true);
}

#[test]
fn a2ui_caption_trims_nonbreaking_padding_in_actions() {
    let raw = message(json!([
        {"id":"root","component":"Button","child":"label","action":{"event":{"name":"press"}}},
        {"id":"label","component":"Text","text":"\u{a0}  Continue  \u{a0}"}
    ]));
    assert_eq!(
        Surface::parse(&raw).unwrap().action("root").unwrap()["label"],
        "Continue"
    );
}

#[test]
fn a2ui_bound_caption_cannot_submit_a_partial_title_after_editing() {
    let raw = json!({"version":"1.0","createSurface":{"surfaceId":"edit","dataModel":{"label":"Send"},"components":[
        {"id":"root","component":"Column","children":["editor","go"]},
        {"id":"editor","component":"TextField","value":{"@path":"/label"}},
        {"id":"go","component":"Button","child":"title","action":{"event":{"name":"go"}}},
        {"id":"title","component":"Text","text":{"@path":"/label"}}
    ]}});
    let mut state = Surface::parse(&raw.to_string()).unwrap();
    state.edit("editor", json!("x".repeat(61)));
    assert!(state.action("go").is_none());
    state.edit("editor", json!("  Send\t  now "));
    assert_eq!(state.action("go").unwrap()["label"], "Send now");
}

#[component]
fn UnbrokenCaption() -> impl IntoElement {
    let payload = message(json!([
        {"id":"root","component":"Button","child":"label","action":{"event":{"name":"confirm"}}},
        {"id":"label","component":"Text","text":"W".repeat(60)}
    ]));
    view().w(px(184.)).child(
        agentui::components::a2ui_surface()
            .embedded(true)
            .messages(payload),
    )
}

#[test]
fn a2ui_a_maximum_unbroken_caption_wraps_inside_its_button() {
    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<UnbrokenCaption>().tokens(agentui::theme::snapshot_tokens()),
    ))
    .unwrap();
    app.settle();
    let screen = app.screen();
    let bounds = |key: &str| screen.layout(key).unwrap().unwrap().bounds;
    let button = bounds("id:a2ui:pick:root");
    let text = bounds(&format!("text:{}", "W".repeat(60)));
    assert!(button.size.width.0 <= 184.5);
    assert!(text.size.height.0 >= 60., "{text:?}");
    assert!(text.origin.x >= button.origin.x);
    assert!(text.origin.x + text.size.width <= button.origin.x + button.size.width);
    assert!(text.origin.y >= button.origin.y);
    assert!(text.origin.y + text.size.height <= button.origin.y + button.size.height);
}

#[test]
fn a2ui_shared_binding_quotes_only_the_last_visible_writer() {
    let mut state = Surface::parse(&message(json!([
        {"id":"root","component":"Column","children":["first","last","submit"]},
        {"id":"first","component":"TextField","label":"First","value":{"@path":"//form//note/"}},
        {"id":"last","component":"TextField","label":"Last","value":{"@path":"/form/note"}},
        {"id":"hidden","component":"TextField","label":"Private","value":{"@path":"/form/note"}},
        {"id":"caption","component":"Text","text":"Send"},
        {"id":"submit","component":"Button","child":"caption","action":{"event":{
            "name":"send","context":{"note":{"@path":"/form/note"}}
        }}}
    ])))
    .unwrap();
    state.edit("first", json!("Draft"));
    state.edit("last", json!("Final"));
    let reply = state.action("submit").unwrap();
    assert_eq!(reply["context"]["note"], "Final");
    assert_eq!(reply["visibleValues"], json!(["Last: Final"]));
    state.edit("first", json!("Final"));
    assert_eq!(
        state.action("submit").unwrap()["visibleValues"],
        json!(["First: Final"])
    );
    state.edit("hidden", json!("Private"));
    assert_eq!(state.action("submit").unwrap()["visibleValues"], json!([]));
}

#[component]
fn ProgressivePlaceholder() -> impl IntoElement {
    agentui::components::a2ui_surface().messages(message(json!([
        {"id":"root","component":"Column","children":["pending"]}
    ])))
}

#[test]
fn a2ui_missing_references_consume_expanded_node_budget() {
    let repeated = message(json!([
        {"id":"root","component":"Column","children":vec!["a"; 250]},
        {"id":"a","component":"Column","children":vec!["x"; 7000]}
    ]));
    assert!(repeated.len() < 32768);
    assert!(Surface::parse(&repeated).unwrap_err().contains("256"));
    assert!(
        Surface::parse(&message(json!([
            {"id":"root","component":"Column","children":vec!["x"; 255]}
        ])))
        .is_ok()
    );
    assert!(
        Surface::parse(&message(json!([
            {"id":"root","component":"Column","children":vec!["x"; 256]}
        ])))
        .unwrap_err()
        .contains("256")
    );

    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<ProgressivePlaceholder>()
            .tokens(agentui::theme::snapshot_tokens()),
    ))
    .unwrap();
    app.wait_for("text:Waiting for content…").unwrap();
}

#[test]
fn a2ui_action_uses_string_option_labels_and_bounds_expansion() {
    let array_label = json!({
        "version": "1.0",
        "createSurface": {
            "surfaceId": "pick",
            "dataModel": { "v": vec!["x"; 7500] },
            "components": [
                {"id":"title","component":"Text","text":"Go"},
                {"id":"root","component":"Button","child":"title","action":{"event":{
                    "name":"go","context":{"v":{"@path":"/v"}}
                }}},
                {"id":"picker","component":"ChoicePicker","value":{"@path":"/v"},
                    "options":[{"value":"x","label":{"@path":"/v"}}]}
            ]
        }
    })
    .to_string();
    assert!(array_label.len() < 32768);
    let state = Surface::parse(&array_label).unwrap();
    let action = state.action("root").unwrap();
    assert_eq!(action["displayContext"]["v"][0], "x");

    let small_non_string = json!({
        "version": "1.0",
        "createSurface": {
            "surfaceId": "pick",
            "dataModel": { "v": ["x"], "arr": ["not-a-string"] },
            "components": [
                {"id":"title","component":"Text","text":"Go"},
                {"id":"root","component":"Button","child":"title","action":{"event":{
                    "name":"go","context":{"v":{"@path":"/v"}}
                }}},
                {"id":"picker","component":"ChoicePicker","value":{"@path":"/v"},
                    "options":[{"value":"x","label":{"@path":"/arr"}}]}
            ]
        }
    })
    .to_string();
    let action = Surface::parse(&small_non_string)
        .unwrap()
        .action("root")
        .unwrap();
    assert_eq!(action["displayContext"]["v"], json!(["x"]));

    let big_string_label = json!({
        "version": "1.0",
        "createSurface": {
            "surfaceId": "pick",
            "dataModel": { "v": vec!["x"; 1000], "big": "a".repeat(10_000) },
            "components": [
                {"id":"title","component":"Text","text":"Go"},
                {"id":"root","component":"Button","child":"title","action":{"event":{
                    "name":"go","context":{"v":{"@path":"/v"}}
                }}},
                {"id":"picker","component":"ChoicePicker","value":{"@path":"/v"},
                    "options":[{"value":"x","label":{"@path":"/big"}}]}
            ]
        }
    })
    .to_string();
    assert!(big_string_label.len() < 32768);
    let state = Surface::parse(&big_string_label).unwrap();
    assert!(state.action("root").is_none());
}
