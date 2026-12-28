//! AgentRequest and its review from Rust, headless: what
//! each shows and does as agentui's does.

use std::time::Duration;

use agentui::components::{
    self, AgentRequestAction, AgentRequestDecision, AgentRequestReviewFact, AgentRequestReviewItem,
};
use agentui::ui::button::ButtonVariant;
use agentui::ui::{
    self, QuestionnaireAnswer, QuestionnaireItemDefinition, QuestionnaireShortcuts, questionnaire,
    questionnaire_actions, questionnaire_choice, questionnaire_choices, questionnaire_input,
    questionnaire_item, questionnaire_navigation,
};
use nsh_core::keymap::{OverFocused, When};
use nsh_core::platform::{Idiom, Os};
use nsh_core::{Checked, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// On a desktop (agentui's fine pointer), 800pt wide.
fn start_desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(800.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

fn action(label: &'static str, variant: Option<ButtonVariant>) -> AgentRequestAction {
    AgentRequestAction {
        label: label.into(),
        variant,
        ..AgentRequestAction::default()
    }
}

#[component]
fn Approval() -> impl IntoElement {
    let decision = signal(None::<AgentRequestDecision>);
    view().w(px(640.0)).p_4().gap_4().child(
        components::agent_request()
            .test_id("approve")
            .title("Allow the sample command?")
            .description(Some("It runs acme publish.".into()))
            .actions(vec![
                action("Deny", Some(ButtonVariant::Outline)),
                action("Allow once", None),
            ])
            .decision(decision)
            .on_action(move |index: &f64| {
                let summary = if *index == 1.0 {
                    "Allowed acme publish"
                } else {
                    "Denied acme publish"
                };
                decision.set(Some(AgentRequestDecision {
                    summary: summary.into(),
                    meta: Some("Once · by you".into()),
                }));
            })
            .child(text("acme publish")),
    )
}

#[test]
fn an_action_decides_and_the_card_becomes_a_row() {
    let mut app = start_desktop::<Approval>();
    app.wait_for("role:group[Allow the sample command?]")
        .unwrap();
    let s = app.screen();
    assert_eq!(
        s.accessibility_description("id:approve")
            .unwrap()
            .as_deref(),
        Some("It runs acme publish.")
    );
    app.press("role:button[Allow once]").unwrap();
    app.wait_for("label:Allowed acme publish Once · by you")
        .unwrap();
    let s = app.screen();
    assert_eq!(
        s.layout("id:approve:decision")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        28.0
    );
    assert!(!s.shows("Allow once"));
    // Opened, the card as it was, without its choices.
    app.press("id:approve:decision").unwrap();
    app.wait_for("text:acme publish").unwrap();
    assert!(app.screen().count("role:button[Deny]").unwrap() == 0);
}

#[component]
fn OneRow() -> impl IntoElement {
    view().w(px(640.0)).p_4().child(
        components::agent_request()
            .test_id("compact")
            .title("Working in another app")
            .actions(vec![action("Take over", None)]),
    )
}

#[test]
fn a_title_and_one_choice_are_one_44pt_row() {
    let mut app = start_desktop::<OneRow>();
    app.wait_for("role:button[Take over]").unwrap();
    let s = app.screen();
    let card = s.layout("id:compact").unwrap().unwrap().bounds;
    let button = s.layout("role:button[Take over]").unwrap().unwrap().bounds;
    assert_eq!(card.size.height.0, 44.0);
    assert_eq!(button.size.height.0, 28.0);
    let card_end = card.origin.x.0 + card.size.width.0;
    assert_eq!(card_end - button.origin.x.0 - button.size.width.0, 16.0);
    assert_eq!(s.count("id:compact:collapse").unwrap(), 0);
}

#[component]
fn Folding() -> impl IntoElement {
    view().w(px(640.0)).p_4().child(
        components::agent_request()
            .test_id("fold")
            .title("Allow the sample command?")
            .description(Some("Review it first.".into()))
            .actions(vec![action("Allow once", None)])
            .child(text("acme check")),
    )
}

#[test]
fn the_chevron_folds_the_card_to_its_title() {
    let mut app = start_desktop::<Folding>();
    app.wait_for("label:Collapse").unwrap();
    app.press("id:fold:collapse").unwrap();
    app.wait_for("label:Expand").unwrap();
    app.wait_until("folded", Duration::from_secs(2), |s| {
        s.layout("id:fold")
            .ok()
            .flatten()
            .is_some_and(|l| l.bounds.size.height.0 == 48.0)
    })
    .unwrap();
    // Folded, its title opens it.
    app.press("role:button[Allow the sample command?]").unwrap();
    app.wait_for("label:Collapse").unwrap();
    app.wait_for("text:acme check").unwrap();
}

fn items() -> Vec<AgentRequestReviewItem> {
    (1..=4)
        .map(|i| AgentRequestReviewItem {
            id: format!("call-{i}").into(),
            title: format!("Read step {i}").into(),
            meta: vec![AgentRequestReviewFact {
                label: Some("Source".into()),
                value: "linux-box".into(),
            }],
            disabled: Some(i == 3),
        })
        .collect()
}

#[component]
fn Review() -> impl IntoElement {
    let selected = signal(vec![
        SharedString::from("call-1"),
        SharedString::from("call-3"),
    ]);
    view().w(px(640.0)).p_4().child(
        components::agent_request()
            .title("Allow 4 tool calls?")
            .actions(vec![action("Allow", None)])
            .child(
                components::agent_request_review()
                    .test_id("list")
                    .label("Tool calls")
                    .items(items())
                    .selected(move || Some(selected.get()))
                    .on_selected_change(move |next: &Vec<SharedString>| selected.set(next.clone())),
            ),
    )
}

#[test]
fn the_review_chooses_all_but_the_disabled_and_counts() {
    let mut app = start_desktop::<Review>();
    app.wait_for("text:2 of 4 selected").unwrap();
    let s = app.screen();
    assert_eq!(
        s.accessibility_state("id:list:all").unwrap().checked,
        Some(Checked::Mixed)
    );
    assert_eq!(
        s.accessibility_description("id:list:call-1")
            .unwrap()
            .as_deref(),
        Some("Source: linux-box")
    );
    app.press("id:list:all").unwrap();
    app.wait_for("text:4 of 4 selected").unwrap();
    app.press("id:list:all").unwrap();
    // The disabled item keeps its state.
    app.wait_for("text:1 of 4 selected").unwrap();
    app.press("id:list:call-2").unwrap();
    app.wait_for("text:2 of 4 selected").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("id:list:call-2")
            .unwrap()
            .checked,
        Some(Checked::True)
    );
    // Roving focus moves onto the active row itself (not the list); Down and Space choose it.
    let call2 = app.screen().id("id:list:call-2").unwrap();
    let call4 = app.screen().id("id:list:call-4").unwrap();
    let list = app.screen().id("id:list").unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == call2 && format!("{c:?}") == "Focus"),
        "call-2 row should receive focus"
    );
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == call4 && format!("{c:?}") == "Focus"),
        "Down should move focus onto call-4 row"
    );
    assert!(
        !app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == list && format!("{c:?}") == "Focus"),
        "the list container should not receive focus in choosing mode"
    );
    app.press_key("space").unwrap();
    app.wait_for("text:3 of 4 selected").unwrap();
}

/// On a phone viewport with safe areas, for scroll and layout tests.
fn start_phone<C: Component<Props = ()>>(width: f32, height: f32) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(width), px(height));
    config.environment.idiom = Idiom::Phone;
    config.environment.os = Os::Ios;
    config.environment.safe_area.top = px(54.0);
    config.environment.safe_area.bottom = px(34.0);
    Headless::start(config).expect("the engine starts")
}

fn rect(app: &Headless, selector: &str) -> Bounds<Points> {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector} is not laid out"))
        .bounds
}

fn vertical(app: &Headless, selector: &str) -> (f32, f32) {
    let bounds = rect(app, selector);
    (bounds.origin.y.0, bounds.origin.y.0 + bounds.size.height.0)
}

#[component]
fn TallInDock() -> impl IntoElement {
    let decision = signal(None::<AgentRequestDecision>);
    view().size_full().min_h_0().child(
        components::agent_app()
            .child(components::agent_app_header().title(Some(SharedString::from("Sample session"))))
            .child(
                view()
                    .flex_1()
                    .min_h_0()
                    .child(
                        agentui::scroll::scroll()
                            .test_id("thread")
                            .flex_1()
                            .min_h_0()
                            .child(text("Earlier message")),
                    )
                    .child(
                        components::agent_app_dock().child(
                            components::composer_takeover()
                                .status(Some("Needs your approval".into()))
                                .request(
                                    components::agent_request()
                                        .test_id("tall")
                                        .title("Allow the long command?")
                                        .description(Some(
                                            "Review every line before running.".into(),
                                        ))
                                        .actions(vec![
                                            action("Deny", Some(ButtonVariant::Outline)),
                                            action("Allow once", None),
                                        ])
                                        .decision(decision)
                                        .on_action(move |index: &f64| {
                                            let summary = if *index == 1.0 {
                                                "Allowed long command"
                                            } else {
                                                "Denied long command"
                                            };
                                            decision.set(Some(AgentRequestDecision {
                                                summary: summary.into(),
                                                meta: Some("Once".into()),
                                            }));
                                        })
                                        .child(view().gap_1().children((0..40).map(|i| {
                                            text(format!("command line {i}"))
                                                .test_id(&format!("line-{i}"))
                                        }))),
                                )
                                .child(text("Composer")),
                        ),
                    ),
            ),
    )
}

#[test]
fn tall_request_in_dock_scrolls_and_keeps_header_and_actions_in_view() {
    let mut app = start_phone::<TallInDock>(390.0, 500.0);
    app.wait_for("role:button[Allow once]").unwrap();
    app.wait(Duration::from_millis(200)).unwrap();

    let header = vertical(&app, "id:tall:header");
    let allow = vertical(&app, "role:button[Allow once]");
    let deny = vertical(&app, "role:button[Deny]");
    let scroll_vp = vertical(&app, "id:tall:scroll");
    assert!(header.0 >= 54.0, "header above top safe area: {header:?}");
    assert!(allow.1 <= 500.0 - 34.0 + 1.0, "Allow clipped: {allow:?}");
    assert!(deny.1 <= 500.0 - 34.0 + 1.0, "Deny clipped: {deny:?}");
    assert!(
        scroll_vp.1 <= allow.0 + 1.0,
        "body scroll overlaps footer: scroll={scroll_vp:?} allow={allow:?}"
    );

    app.scroll("id:tall:scroll", px(3000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let last_line = vertical(&app, "id:line-39");
    assert!(
        last_line.1 <= scroll_vp.1 + 1.0 && last_line.0 >= scroll_vp.0 - 1.0,
        "last line did not scroll into view: last={last_line:?} scroll={scroll_vp:?}"
    );
    let header_after = vertical(&app, "id:tall:header");
    assert!((header_after.0 - header.0).abs() < 1.0);

    // Raising the software keyboard leaves too little room to pin header, body
    // and actions separately, so the whole card scrolls together and both
    // actions remain reachable above the keyboard.
    app.set_environment("keyboard", |env| env.keyboard_height = px(200.0))
        .unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    app.scroll("id:tall:card-scroll", px(3000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    assert!(
        vertical(&app, "role:button[Allow once]").1 <= 300.0 + 1.0,
        "Allow behind keyboard"
    );
    assert!(
        vertical(&app, "role:button[Deny]").1 <= 300.0 + 1.0,
        "Deny behind keyboard"
    );

    app.set_environment("keyboard", |env| env.keyboard_height = px(0.0))
        .unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    assert!(
        vertical(&app, "role:button[Allow once]").1 <= 500.0 - 34.0 + 1.0,
        "Allow clipped after closing keyboard"
    );
    app.press("role:button[Allow once]").unwrap();
    app.wait_for("label:Allowed long command Once").unwrap();
}

#[component]
fn ManyActions() -> impl IntoElement {
    let picked = signal(String::new());
    let actions: Vec<AgentRequestAction> = (0..10)
        .map(|i| AgentRequestAction {
            label: format!("Option {i}").into(),
            variant: (i != 9).then_some(ButtonVariant::Ghost),
            ..AgentRequestAction::default()
        })
        .collect();
    view()
        .size_full()
        .min_h_0()
        .p_2()
        .child(
            components::agent_request()
                .test_id("many")
                .title("Choose how to allow?")
                .actions(actions)
                .on_action(move |index: &f64| picked.set(format!("picked={}", *index as usize)))
                .child(
                    view().gap_1().children(
                        (0..20).map(|i| {
                            text(format!("detail line {i}")).test_id(&format!("detail-{i}"))
                        }),
                    ),
                ),
        )
        .child(text(move || picked.get()).flex_shrink_0())
}

#[test]
fn many_actions_on_short_viewport_keep_body_and_all_actions_reachable() {
    let mut app = start_phone::<ManyActions>(390.0, 420.0);
    app.wait_for("role:button[Option 9]").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();

    let card = rect(&app, "id:many");
    let card_vp = vertical(&app, "id:many:card-scroll");
    let mut saw_last_detail = false;
    for _ in 0..8 {
        let last_detail = vertical(&app, "id:detail-19");
        if last_detail.0 >= card_vp.0 - 1.0 && last_detail.1 <= card_vp.1 + 1.0 {
            saw_last_detail = true;
            break;
        }
        app.scroll("id:many:card-scroll", px(160.0)).unwrap();
        app.wait(Duration::from_millis(60)).unwrap();
    }
    assert!(
        saw_last_detail,
        "last detail line unreachable in card scroll: vp={card_vp:?}"
    );

    app.scroll("id:many:card-scroll", px(2000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let opt8 = rect(&app, "role:button[Option 8]");
    assert!(
        opt8.origin.y.0 + opt8.size.height.0 <= 420.0 + 1.0,
        "Option 8 clipped vertically: {opt8:?}"
    );
    assert!(
        opt8.origin.x.0 >= card.origin.x.0 - 1.0
            && opt8.origin.x.0 + opt8.size.width.0 <= card.origin.x.0 + card.size.width.0 + 1.0,
        "Option 8 clipped horizontally: opt8={opt8:?} card={card:?}"
    );
    app.press("role:button[Option 8]").unwrap();
    app.wait_for("text:picked=8").unwrap();
}

#[component]
fn TallQuestion() -> impl IntoElement {
    let submitted = signal(String::new());
    view()
        .size_full()
        .min_h_0()
        .p_2()
        .child(
            questionnaire()
                .items(vec![
                    QuestionnaireItemDefinition::new("pick").required(true),
                ])
                .on_submit(move |answers: &Vec<QuestionnaireAnswer>| {
                    let chosen = answers
                        .first()
                        .and_then(|a| a.values.first())
                        .map(|v| v.to_string())
                        .unwrap_or_default();
                    submitted.set(format!("chosen={chosen}"));
                })
                .child(
                    components::agent_request()
                        .test_id("ask")
                        .title("Question")
                        .footer(
                            questionnaire_actions()
                                .child(questionnaire_navigation().declinable(true)),
                        )
                        .child(questionnaire_item().name("pick").child(
                            questionnaire_choices().children((0..18).map(|i| {
                                questionnaire_choice()
                                    .test_id(Some(format!("choice-{i}").into()))
                                    .value(format!("choice-{i}"))
                                    .label(format!("Choice {i}"))
                            })),
                        )),
                ),
        )
        .child(text(move || submitted.get()).flex_shrink_0())
}

#[test]
fn questionnaire_with_pinned_footer_scrolls_choices_while_submit_stays_visible() {
    let mut app = start_phone::<TallQuestion>(390.0, 460.0);
    app.wait_for("role:button[Submit]").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();

    let submit = vertical(&app, "role:button[Submit]");
    let body = vertical(&app, "id:ask:scroll");
    assert!(submit.1 <= 460.0 + 1.0, "Submit clipped: {submit:?}");
    assert!(body.1 <= submit.0 + 1.0, "body overlaps Submit");

    app.scroll("id:ask:scroll", px(2000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let last_choice = vertical(&app, "id:choice-17");
    assert!(
        last_choice.1 <= body.1 + 1.0,
        "last choice unreachable: {last_choice:?} vs {body:?}"
    );
    app.press("id:choice-17").unwrap();
    app.press("role:button[Submit]").unwrap();
    app.wait_for("text:chosen=choice-17").unwrap();
}

#[component]
fn CollapsibleQuestion() -> impl IntoElement {
    let submitted = signal(String::from("none"));
    view()
        .w(px(640.0))
        .p_4()
        .gap_2()
        .child(
            questionnaire()
                .shortcuts(QuestionnaireShortcuts::Numbers)
                .items(vec![
                    QuestionnaireItemDefinition::new("pick").required(true),
                ])
                .on_submit(move |answers: &Vec<QuestionnaireAnswer>| {
                    let chosen = answers
                        .first()
                        .and_then(|a| a.values.first())
                        .map(|v| v.to_string())
                        .unwrap_or_default();
                    submitted.set(chosen);
                })
                .child(
                    components::agent_request()
                        .test_id("ask-fold")
                        .title("Question")
                        .footer(
                            questionnaire_actions()
                                .child(questionnaire_navigation().declinable(true)),
                        )
                        .child(
                            questionnaire_item().name("pick").child(
                                questionnaire_choices()
                                    .child(
                                        questionnaire_choice().value("choice-a").label("Choice A"),
                                    )
                                    .child(
                                        questionnaire_choice().value("choice-b").label("Choice B"),
                                    ),
                            ),
                        ),
                ),
        )
        .child(text(move || format!("submitted={}", submitted.get())))
}

#[test]
fn collapsed_questionnaire_ignores_shortcuts_and_restores_when_expanded() {
    let mut app = start_desktop::<CollapsibleQuestion>();
    app.wait_for("role:radio[Choice A]").unwrap();
    app.idle(Duration::from_millis(50)).unwrap();

    app.press("id:ask-fold:collapse").unwrap();
    app.wait_for("label:Expand").unwrap();
    app.press_key("1").unwrap();
    app.press_key("mod+enter").unwrap();
    app.idle(Duration::from_millis(200)).unwrap();
    assert!(
        app.screen().shows("submitted=none"),
        "collapsed question should ignore number and mod+enter shortcuts"
    );

    app.press("id:ask-fold:collapse").unwrap();
    app.wait_for("label:Collapse").unwrap();
    app.idle(Duration::from_millis(50)).unwrap();
    app.press_key("1").unwrap();
    app.press_key("mod+enter").unwrap();
    app.wait_for("text:submitted=choice-a").unwrap();
}

#[component]
fn ShortInputWithKeyboard() -> impl IntoElement {
    let token = signal(SharedString::default());
    let saved = signal(String::new());
    view().size_full().min_h_0().child(
        components::agent_app()
            .child(components::agent_app_header().title(Some(SharedString::from("Sample session"))))
            .child(
                view()
                    .flex_1()
                    .min_h_0()
                    .child(
                        agentui::scroll::scroll()
                            .flex_1()
                            .min_h_0()
                            .child(text("Earlier message")),
                    )
                    .child(
                        components::agent_app_dock().child(
                            components::composer_takeover()
                                .status(Some("Needs something only you have".into()))
                                .request(
                                    components::agent_request()
                                        .test_id("secret")
                                        .title("Enter synthetic token")
                                        .description(Some("Needed for the sample deploy.".into()))
                                        .actions(vec![
                                            action("Decline", Some(ButtonVariant::Ghost)),
                                            action("Save", None),
                                        ])
                                        .on_action(move |index: &f64| {
                                            if *index == 1.0 {
                                                saved.set(format!(
                                                    "saved={}",
                                                    token.get_untracked()
                                                ));
                                            }
                                        })
                                        .child(
                                            view()
                                                .gap_2()
                                                .child(text("Token"))
                                                .child(
                                                    ui::input()
                                                        .test_id("token-input")
                                                        .value(move || Some(token.get()))
                                                        .on_value_change(
                                                            move |v: &SharedString| {
                                                                token.set(v.clone())
                                                            },
                                                        ),
                                                )
                                                .child(text(move || saved.get())),
                                        ),
                                )
                                .child(text("Composer")),
                        ),
                    ),
            ),
    )
}

#[test]
fn keyboard_up_short_input_card_scrolls_whole_card_without_crushing_input() {
    let mut app = start_phone::<ShortInputWithKeyboard>(390.0, 480.0);
    app.wait_for("id:token-input").unwrap();
    app.set_environment("keyboard", |env| env.keyboard_height = px(200.0))
        .unwrap();
    app.wait(Duration::from_millis(200)).unwrap();

    let card_vp = vertical(&app, "id:secret:card-scroll");
    let field = rect(&app, "id:token-input");
    assert!(
        field.size.height.0 >= 32.0,
        "input should keep usable height when keyboard is up: {field:?}"
    );
    app.scroll("id:secret:card-scroll", px(60.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.type_text("id:token-input", "sample-secret").unwrap();
    assert_eq!(
        app.screen().input_text("id:token-input").unwrap(),
        Some("sample-secret")
    );

    app.scroll("id:secret:card-scroll", px(2000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    // The stacked buttons can be taller than what the keyboard leaves, so
    // each one is reached on its own.
    let decline = vertical(&app, "role:button[Decline]");
    assert!(
        decline.0 >= card_vp.0 - 1.0 && decline.1 <= 280.0 + 1.0,
        "Decline should scroll into view above keyboard: decline={decline:?} vp={card_vp:?}"
    );
    app.scroll("id:secret:card-scroll", px(-24.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let save = vertical(&app, "role:button[Save]");
    assert!(
        save.0 >= card_vp.0 - 1.0 && save.1 <= 280.0 + 1.0,
        "Save should scroll into view above keyboard: save={save:?} vp={card_vp:?}"
    );
    app.press("role:button[Save]").unwrap();
    app.scroll("id:secret:card-scroll", px(-2000.0)).unwrap();
    app.wait_for("text:saved=sample-secret").unwrap();
}

#[component]
fn LongTitleCard() -> impl IntoElement {
    let picked = signal(String::new());
    let long_title = "Allow running the multi-line synthetic workspace verification command across every repository package before publishing? ".repeat(3);
    view()
        .size_full()
        .min_h_0()
        .p_2()
        .child(
            components::agent_request()
                .test_id("long-title")
                .title(long_title)
                .actions(vec![
                    action("Deny", Some(ButtonVariant::Outline)),
                    action("Allow once", None),
                ])
                .on_action(move |index: &f64| picked.set(format!("picked={}", *index as usize)))
                .child(view().gap_1().children(
                    (0..12).map(|i| text(format!("body line {i}")).test_id(&format!("body-{i}"))),
                )),
        )
        .child(text(move || picked.get()).flex_shrink_0())
}

#[test]
fn long_multiline_title_on_short_viewport_scrolls_whole_card() {
    let mut app = start_phone::<LongTitleCard>(390.0, 420.0);
    app.wait_for("id:long-title:header").unwrap();
    app.wait(Duration::from_millis(150)).unwrap();

    let header = rect(&app, "id:long-title:header");
    assert!(
        header.size.height.0 > 100.0,
        "long title should wrap across lines: {header:?}"
    );
    app.scroll("id:long-title:card-scroll", px(2000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let allow = vertical(&app, "role:button[Allow once]");
    let deny = vertical(&app, "role:button[Deny]");
    assert!(allow.1 <= 420.0 + 1.0, "Allow once clipped: {allow:?}");
    assert!(deny.1 <= 420.0 + 1.0, "Deny clipped: {deny:?}");
    app.press("role:button[Allow once]").unwrap();
    app.wait_for("text:picked=1").unwrap();
}

#[component]
fn FourOptionsShort() -> impl IntoElement {
    view().w(px(390.0)).p_2().child(
        components::agent_request()
            .test_id("four")
            .title("Allow the sample command?")
            .description(Some("Runs acme check.".into()))
            .actions(vec![
                action("Deny", Some(ButtonVariant::Ghost)),
                action("Session", Some(ButtonVariant::Ghost)),
                action("Project", Some(ButtonVariant::Ghost)),
                action("Allow once", None),
            ])
            .child(text("acme check")),
    )
}

#[test]
fn four_options_short_card_keeps_primary_over_three_equal_secondaries() {
    let mut app = start_phone::<FourOptionsShort>(390.0, 844.0);
    app.wait_for("role:button[Allow once]").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();

    let primary = rect(&app, "role:button[Allow once]");
    let sec0 = rect(&app, "role:button[Deny]");
    let sec1 = rect(&app, "role:button[Session]");
    let sec2 = rect(&app, "role:button[Project]");

    assert!(
        primary.origin.y.0 + primary.size.height.0 < sec0.origin.y.0,
        "primary should sit above the secondary row: primary={primary:?} sec0={sec0:?}"
    );
    assert!(
        (sec0.origin.y.0 - sec1.origin.y.0).abs() < 1.0
            && (sec1.origin.y.0 - sec2.origin.y.0).abs() < 1.0,
        "three secondary buttons should share one row: {sec0:?} {sec1:?} {sec2:?}"
    );
    assert!(
        (sec0.size.width.0 - sec1.size.width.0).abs() <= 2.0
            && (sec1.size.width.0 - sec2.size.width.0).abs() <= 2.0,
        "three secondary buttons should split the row equally: {sec0:?} {sec1:?} {sec2:?}"
    );
    let row_span = sec2.origin.x.0 + sec2.size.width.0 - sec0.origin.x.0;
    assert!(
        (primary.size.width.0 - row_span).abs() <= 2.0,
        "primary should match the full row width: primary={primary:?} span={row_span}"
    );
}

#[component]
fn TwentyActions() -> impl IntoElement {
    let picked = signal(String::new());
    let actions: Vec<AgentRequestAction> = (0..20)
        .map(|i| AgentRequestAction {
            label: format!("Option {i}").into(),
            variant: (i != 19).then_some(ButtonVariant::Ghost),
            ..AgentRequestAction::default()
        })
        .collect();
    view()
        .size_full()
        .min_h_0()
        .p_2()
        .child(
            components::agent_request()
                .test_id("twenty")
                .title("Choose one of twenty options")
                .actions(actions)
                .on_action(move |index: &f64| picked.set(format!("picked={}", *index as usize)))
                .child(text("Review the options below.")),
        )
        .child(text(move || picked.get()).flex_shrink_0())
}

#[test]
fn twenty_actions_stack_vertically_within_card_width() {
    let mut app = start_phone::<TwentyActions>(390.0, 420.0);
    app.wait_for("role:button[Option 19]").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();

    let card = rect(&app, "id:twenty");
    let primary = rect(&app, "role:button[Option 19]");
    let first_secondary = rect(&app, "role:button[Option 0]");
    let second_secondary = rect(&app, "role:button[Option 1]");
    assert!(
        primary.origin.y.0 + primary.size.height.0 < first_secondary.origin.y.0
            && first_secondary.origin.y.0 + first_secondary.size.height.0
                < second_secondary.origin.y.0,
        "secondary actions beyond three should stack vertically"
    );

    app.scroll("id:twenty:card-scroll", px(4000.0)).unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let last_secondary = rect(&app, "role:button[Option 18]");
    assert!(
        last_secondary.origin.x.0 >= card.origin.x.0 - 1.0
            && last_secondary.origin.x.0 + last_secondary.size.width.0
                <= card.origin.x.0 + card.size.width.0 + 1.0,
        "Option 18 clipped horizontally: opt={last_secondary:?} card={card:?}"
    );
    assert!(
        last_secondary.origin.y.0 + last_secondary.size.height.0 <= 420.0 + 1.0,
        "Option 18 clipped vertically: {last_secondary:?}"
    );
    app.press("role:button[Option 18]").unwrap();
    app.wait_for("text:picked=18").unwrap();
}

#[component]
fn TwoQuestionnaires() -> impl IntoElement {
    let show_second = signal(false);
    on_key_with(
        "mod+shift+2",
        KeyOptions {
            when: When::Always,
            over_focused: OverFocused::Always,
            ..Default::default()
        },
        move |_| show_second.set(true),
    );
    view()
        .w(px(640.0))
        .p_4()
        .gap_4()
        .child(
            questionnaire()
                .items(vec![
                    QuestionnaireItemDefinition::new("first").required(true),
                ])
                .child(
                    questionnaire_item().name("first").child(
                        questionnaire_choices()
                            .child(questionnaire_choice().value("a").label("Alpha"))
                            .child(
                                questionnaire_input()
                                    .label(Some("First other".into()))
                                    .test_id(Some("q1-other".into())),
                            ),
                    ),
                ),
        )
        .child(when(
            move || show_second.get(),
            || {
                questionnaire()
                    .items(vec![
                        QuestionnaireItemDefinition::new("second").required(true),
                    ])
                    .child(
                        questionnaire_item().name("second").child(
                            questionnaire_choices().child(
                                questionnaire_input()
                                    .label(Some("Second answer".into()))
                                    .test_id(Some("q2-field".into())),
                            ),
                        ),
                    )
            },
        ))
}

#[test]
fn new_questionnaire_does_not_steal_focus_from_active_input() {
    let mut app = start_desktop::<TwoQuestionnaires>();
    app.wait_for("id:q1-other").unwrap();
    app.idle(Duration::from_millis(50)).unwrap();

    app.type_text("id:q1-other", "hello").unwrap();
    assert_eq!(
        app.screen().input_text("id:q1-other").unwrap(),
        Some("hello")
    );

    app.press_key("mod+shift+2").unwrap();
    app.wait_for("id:q2-field").unwrap();
    app.idle(Duration::from_millis(100)).unwrap();

    app.press_key("a").unwrap();
    assert_eq!(
        app.screen().input_text("id:q1-other").unwrap(),
        Some("helloa")
    );
    assert_eq!(app.screen().input_text("id:q2-field").unwrap(), Some(""));
}
