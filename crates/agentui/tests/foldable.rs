//! AgentApp on a foldable phone: a phone's layout on the outer screen, the
//! sidebar and the conversation each on their half of the inner one, and
//! nothing lost as it opens, bends, turns and closes. Beside it, what must
//! stay as it was: an iPhone on its side, an iPad and screens without side insets.

use agentui::{components, ui};
use nsh_core::platform::{
    Idiom, Os, ReservedRegion, ReservedRegionKind, ReservedRegions, SizeClass,
};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// The screens, in points.
const OUTER: (f32, f32) = (466.0, 678.0);
const INNER: (f32, f32) = (890.0, 626.0);

fn start<C: Component<Props = ()>>(idiom: Idiom, os: Os, size: (f32, f32)) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.os = os;
    config.viewport = Size::new(px(size.0), px(size.1));
    let mut app = Headless::start(config).expect("the engine starts");
    app.settle();
    app
}

/// The app moves to a screen of this size.
fn screen(app: &mut Headless, size: (f32, f32)) {
    app.set_viewport(Size::new(px(size.0), px(size.1))).unwrap();
    for _ in 0..5 {
        app.settle();
    }
}

/// The phone bends or lies flat: the fold as the system reports it.
fn bend(app: &mut Headless, fold: Option<(f32, f32, f32, f32)>) {
    app.set_environment("the hinge", |env| {
        env.reserved_regions = match fold {
            Some((x, y, w, h)) => ReservedRegions::new([ReservedRegion::new(
                ReservedRegionKind::Division,
                Bounds::new(Point::new(px(x), px(y)), Size::new(px(w), px(h))),
            )]),
            None => ReservedRegions::NONE,
        };
    })
    .unwrap();
    for _ in 0..5 {
        app.settle();
    }
}

/// Its start, top, end and bottom in the window.
fn at(app: &Headless, selector: &str) -> (f32, f32, f32, f32) {
    let b = app
        .screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no layout for {selector}"))
        .bounds;
    (
        b.origin.x.0,
        b.origin.y.0,
        b.origin.x.0 + b.size.width.0,
        b.origin.y.0 + b.size.height.0,
    )
}

const MAIN: &str = "role:group[Main]";
const SIDEBAR: &str = "role:navigation[Projects and conversations]";
const TOGGLE: &str = "role:button[Toggle Sidebar]";

/// A page as the app has it: a rail, a sidebar, a panel, a menu in the
/// header, a long conversation and a draft.
#[component]
fn Page() -> impl IntoElement {
    let panel = signal(false);
    let draft = signal(SharedString::from(""));
    let mut lines = view().gap_2();
    for i in 0..60 {
        lines = lines.child(text(format!("Line {i}")).h_8());
    }
    view().size_full().child(
        components::agent_app()
            .titlebar(true)
            .rail(|_: &components::RailMode| {
                components::agent_app_rail().label("Areas").child(
                    components::agent_app_rail_item()
                        .icon(ui::IconName::Folder01)
                        .label("Projects")
                        .current(true),
                )
            })
            .sidebar(|_: &components::SidebarAt| {
                components::agent_app_sidebar().projects(Some(
                    vec![components::AppSidebarProject {
                        id: "app".into(),
                        path: "~/code/app".into(),
                        ..Default::default()
                    }]
                    .into(),
                ))
            })
            .child(
                components::agent_app_panels()
                    .title("Preview")
                    .open(panel)
                    .on_open_change(move |o: &bool| panel.set(*o))
                    .min_size(400.0)
                    .panel(|_: &components::PanelAt| view().test_id("preview").flex_1())
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Review app")))
                            .actions(|_: &components::ActionsPlace| {
                                // Center actions of different heights as the app does.
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_1()
                                    .child(components::agent_app_panel_trigger())
                                    .child(
                                        ui::dropdown_menu()
                                            .trigger(ui::button().test_id("more").child("More"))
                                            .child(ui::dropdown_menu_item().child("Rename")),
                                    )
                            }),
                    )
                    .child(
                        agentui::scroll::scroll()
                            .test_id("thread")
                            .flex_1()
                            .min_h_0()
                            .child(lines),
                    )
                    .child(
                        components::agent_app_dock().child(
                            ui::input()
                                .test_id("composer")
                                .value(move || Some(draft.get()))
                                .on_value_change(move |v: &SharedString| draft.set(v.clone())),
                        ),
                    ),
            ),
    )
}

#[test]
fn open_flat_the_sidebar_and_the_conversation_are_each_on_a_half() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, INNER);
    app.wait_for(SIDEBAR).unwrap();
    let main = at(&app, MAIN);
    assert!(main.0 >= 445.0 && main.2 <= 890.0, "{main:?}");
    assert!(at(&app, SIDEBAR).2 <= 445.0, "{:?}", at(&app, SIDEBAR));
    let composer = at(&app, "id:composer");
    assert!(composer.0 >= 445.0, "{composer:?}");
    // Beside for good: no button for it. No window's titlebar on a phone.
    assert_eq!(app.screen().count(TOGGLE).unwrap(), 0);
    assert_eq!(app.screen().count("id:agent-app-titlebar").unwrap(), 0);
}

#[test]
fn bent_as_a_book_both_keep_clear_of_the_fold() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, INNER);
    app.wait_for(SIDEBAR).unwrap();
    bend(&mut app, Some((425.0, 0.0, 40.0, 626.0)));
    let row = at(&app, &format!("{SIDEBAR} >> role:button[app]"));
    assert!(row.2 <= 425.0, "{row:?}");
    assert!(at(&app, MAIN).0 >= 465.0, "{:?}", at(&app, MAIN));
    // The panel takes the second half, the conversation the first.
    app.press("role:button[Preview]").unwrap();
    app.wait_for("id:preview").unwrap();
    app.settle();
    assert!(
        at(&app, "id:preview").0 >= 465.0,
        "{:?}",
        at(&app, "id:preview")
    );
    assert!(
        at(&app, "id:composer").2 <= 425.0,
        "{:?}",
        at(&app, "id:composer")
    );
    assert_eq!(app.screen().count("role:dialog").unwrap(), 0);
}

#[test]
fn open_it_keeps_clear_of_what_the_system_has_at_its_sides() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, INNER);
    app.wait_for(SIDEBAR).unwrap();
    app.set_environment("a column at the end", |env| {
        env.safe_area.right = px(64.0);
        env.safe_area.top = px(20.0);
    })
    .unwrap();
    app.settle();
    let main = at(&app, MAIN);
    assert!(
        main.0 >= 445.0 && main.2 <= 826.0 && main.1 >= 20.0,
        "{main:?}"
    );
    app.press("role:button[Preview]").unwrap();
    app.wait_for("id:preview").unwrap();
    app.settle();
    let preview = at(&app, "id:preview");
    assert!(preview.0 >= 445.0 && preview.2 <= 826.0, "{preview:?}");
    // The column on the other side: the halves are still the phone's.
    app.set_environment("the column at the start", |env| {
        env.safe_area.right = px(0.0);
        env.safe_area.left = px(64.0);
    })
    .unwrap();
    app.settle();
    let preview = at(&app, "id:preview");
    assert!(preview.0 >= 445.0 && preview.2 <= 890.0, "{preview:?}");
    assert!(
        at(&app, "id:composer").0 >= 64.0,
        "{:?}",
        at(&app, "id:composer")
    );
}

/// What the system keeps at the sides: (left, right).
fn sides(app: &mut Headless, left: f32, right: f32) {
    app.set_environment("what the system keeps at the sides", |env| {
        env.safe_area.top = px(20.0);
        env.safe_area.bottom = px(34.0);
        env.safe_area.left = px(left);
        env.safe_area.right = px(right);
    })
    .unwrap();
    for _ in 0..5 {
        app.settle();
    }
}

/// `selector` is between `start` and `end`, and there is something of it.
#[track_caller]
fn between(app: &Headless, selector: &str, start: f32, end: f32) {
    let b = at(app, selector);
    assert!(
        b.0 >= start && b.2 <= end && b.2 > b.0,
        "{selector} is not between {start} and {end}: {b:?}"
    );
}

/// Each thing over the page that a finger has to reach.
#[component]
fn Overlays() -> impl IntoElement {
    let shown = |id: &'static str| ui::button().test_id(id).child(text(id));
    view()
        .size_full()
        .child(
            ui::dialog()
                .test_id("dialog")
                .trigger(shown("open-dialog"))
                .child(ui::dialog_header().child(ui::dialog_title().text("Rename")))
                .child(
                    ui::dialog_footer()
                        .child(ui::button().test_id("save").w_full().child(text("Save"))),
                ),
        )
        .child(
            ui::dialog()
                .test_id("whole")
                .size(ui::DialogSize::Full)
                .trigger(shown("open-whole"))
                .child(ui::dialog_header().child(ui::dialog_title().text("Files"))),
        )
        .child(
            ui::alert_dialog()
                .test_id("alert")
                .trigger(shown("open-alert"))
                .child(ui::alert_dialog_header().child(ui::alert_dialog_title().text("Delete?"))),
        )
        .child(
            components::cover_page()
                .test_id("cover")
                .trigger(shown("open-cover"))
                .child(view().test_id("covered").flex_1()),
        )
        .child(
            ui::select()
                .test_id("choice")
                .placeholder("Choose one")
                .items(vec![nsh_base::SelectItem::new("git", "Git")]),
        )
}

#[test]
fn folded_everything_is_clear_of_the_column_at_the_end() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, OUTER);
    app.wait_for("id:composer").unwrap();
    sides(&mut app, 0.0, 68.0);
    for part in [MAIN, "id:more", "role:button[Preview]", "id:composer"] {
        between(&app, part, 0.0, 398.0);
    }
    // The menu is a sheet across the screen; its rows are not.
    app.press("id:more").unwrap();
    app.wait_for("role:menuitem[Rename]").unwrap();
    app.settle();
    between(&app, "role:menuitem[Rename]", 0.0, 398.0);
    app.press("role:menuitem[Rename]").unwrap();
    app.wait(std::time::Duration::from_millis(700)).unwrap();
    // The panel, a drawer here, reaches the edge; what it holds does not.
    app.press("role:button[Preview]").unwrap();
    app.wait_for("id:preview").unwrap();
    app.wait(std::time::Duration::from_millis(700)).unwrap();
    between(&app, "id:preview", 0.0, 398.0);
}

#[test]
fn folded_the_sidebar_is_clear_of_a_column_at_the_start() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, OUTER);
    app.wait_for("id:composer").unwrap();
    sides(&mut app, 68.0, 0.0);
    between(&app, MAIN, 68.0, 466.0);
    app.press(TOGGLE).unwrap();
    app.wait_for(SIDEBAR).unwrap();
    app.wait(std::time::Duration::from_millis(700)).unwrap();
    between(&app, SIDEBAR, 68.0, 466.0);
}

#[test]
fn folded_dialogs_and_pages_are_clear_of_the_column() {
    for (open, part) in [
        ("id:open-dialog", "id:save"),
        ("id:open-dialog", "role:button[Close]"),
        ("id:open-whole", "role:button[Close]"),
        ("id:open-alert", "id:alert"),
        ("id:open-cover", "id:covered"),
        ("id:choice", "role:option[Git]"),
    ] {
        let mut app = start::<Overlays>(Idiom::Phone, Os::Ios, OUTER);
        app.wait_for("id:open-dialog").unwrap();
        sides(&mut app, 0.0, 68.0);
        app.press(open).unwrap();
        app.wait_for(part).unwrap();
        app.wait(std::time::Duration::from_millis(700)).unwrap();
        between(&app, part, 0.0, 398.0);
    }
}

#[test]
fn an_iphone_on_its_side_is_clear_of_its_camera_and_corners() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, (956.0, 440.0));
    app.set_environment("its size classes", |env| {
        env.horizontal_size_class = Some(SizeClass::Regular);
        env.vertical_size_class = Some(SizeClass::Compact);
    })
    .unwrap();
    app.wait_for(TOGGLE).unwrap();
    sides(&mut app, 62.0, 62.0);
    for part in [TOGGLE, MAIN, "id:more", "id:composer"] {
        between(&app, part, 62.0, 894.0);
    }
}

#[test]
fn an_upright_iphone_an_android_phone_and_an_ipad_are_as_wide_as_before() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, (402.0, 874.0));
    app.wait_for(TOGGLE).unwrap();
    sides(&mut app, 0.0, 0.0);
    let main = at(&app, MAIN);
    assert_eq!((main.0, main.2), (0.0, 402.0));

    let mut app = start::<Page>(Idiom::Phone, Os::Android, (874.0, 402.0));
    app.wait_for(TOGGLE).unwrap();
    sides(&mut app, 0.0, 0.0);
    let main = at(&app, MAIN);
    assert_eq!((main.0, main.2), (0.0, 874.0));

    let mut app = start::<Page>(Idiom::Pad, Os::Ios, (1180.0, 820.0));
    app.wait_for(SIDEBAR).unwrap();
    sides(&mut app, 0.0, 20.0);
    assert_eq!(at(&app, MAIN).0, 316.0);
    assert!(at(&app, MAIN).2 > 1160.0, "{:?}", at(&app, MAIN));
}

#[test]
fn android_respects_system_insets_on_the_phone_and_the_inner_screen() {
    let mut phone = start::<Page>(Idiom::Phone, Os::Android, (874.0, 402.0));
    phone.wait_for(TOGGLE).unwrap();
    sides(&mut phone, 40.0, 40.0);
    let main = at(&phone, MAIN);
    assert_eq!((main.0, main.2), (40.0, 834.0));
    sides(&mut phone, 0.0, 0.0);
    let main = at(&phone, MAIN);
    assert_eq!((main.0, main.2), (0.0, 874.0));

    let mut inner = start::<Page>(Idiom::Pad, Os::Android, (800.0, 902.0));
    inner.wait_for("id:composer").unwrap();
    sides(&mut inner, 24.0, 40.0);
    for part in [MAIN, "id:agent-app-titlebar", "id:more", "id:composer"] {
        between(&inner, part, 24.0, 760.0);
        let bounds = at(&inner, part);
        assert!(bounds.1 >= 20.0 && bounds.3 <= 868.0, "{part}: {bounds:?}");
    }
}

#[component]
fn InsetPage() -> impl IntoElement {
    view().size_full().pt(px(20.0)).pb(px(34.0)).child(page())
}

#[test]
fn android_pad_does_not_apply_the_hosts_insets_twice() {
    let mut app = start::<InsetPage>(Idiom::Pad, Os::Android, (800.0, 902.0));
    app.wait_for("id:composer").unwrap();
    let before = at(&app, MAIN);
    assert!(before.1 >= 20.0 && before.3 <= 868.0, "{before:?}");
    sides(&mut app, 0.0, 0.0);
    assert_eq!(at(&app, MAIN), before);
}

#[test]
fn opening_bending_turning_and_closing_loses_nothing() {
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, OUTER);
    app.wait_for("id:composer").unwrap();
    // The outer screen: a phone's, the sidebar behind its button.
    assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0);
    assert_eq!(at(&app, MAIN).0, 0.0);
    app.type_text("id:composer", "An unsent draft").unwrap();
    app.scroll("id:thread", px(600.0)).unwrap();
    app.press("id:more").unwrap();
    app.wait_for("role:menuitem[Rename]").unwrap();
    app.settle();
    let thread = app.screen().id("id:thread").unwrap();
    let field = app.screen().id("id:composer").unwrap();
    let line = at(&app, "text:Line 20").1 - at(&app, "id:thread").1;

    screen(&mut app, INNER);
    bend(&mut app, Some((425.0, 0.0, 40.0, 626.0)));
    bend(&mut app, None);
    screen(&mut app, (INNER.1, INNER.0));
    bend(&mut app, Some((0.0, 425.0, 626.0, 40.0)));
    bend(&mut app, None);
    screen(&mut app, OUTER);

    // The same views all along, not new ones that look alike.
    assert_eq!(app.screen().id("id:thread").unwrap(), thread);
    assert_eq!(app.screen().id("id:composer").unwrap(), field);
    assert_eq!(
        app.screen().input_text("id:composer").unwrap(),
        Some("An unsent draft")
    );
    app.wait_for("role:menuitem[Rename]").unwrap();
    assert_eq!(at(&app, "text:Line 20").1 - at(&app, "id:thread").1, line);
}

#[test]
fn half_open_on_a_table_the_composer_is_under_the_fold_and_over_the_keyboard() {
    // On its side the inner screen is a phone's, as narrow as one.
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, (INNER.1, INNER.0));
    app.wait_for("id:composer").unwrap();
    assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0);
    bend(&mut app, Some((0.0, 425.0, 626.0, 40.0)));
    assert!(
        at(&app, "id:composer").1 >= 465.0,
        "{:?}",
        at(&app, "id:composer")
    );
    assert!(
        at(&app, "id:thread").3 <= 425.0,
        "{:?}",
        at(&app, "id:thread")
    );
    app.set_environment("the keyboard", |env| env.keyboard_height = px(330.0))
        .unwrap();
    for _ in 0..5 {
        app.settle();
    }
    let composer = at(&app, "id:composer");
    assert!(composer.1 >= 465.0 && composer.3 <= 560.0, "{composer:?}");
    assert!(
        at(&app, "id:thread").3 <= 425.0,
        "{:?}",
        at(&app, "id:thread")
    );
}

#[test]
fn an_iphone_on_its_side_and_an_android_phone_stay_phones() {
    // The largest iPhone on its side is regular in width, compact in height.
    let mut app = start::<Page>(Idiom::Phone, Os::Ios, (956.0, 440.0));
    app.set_environment("its size classes", |env| {
        env.horizontal_size_class = Some(SizeClass::Regular);
        env.vertical_size_class = Some(SizeClass::Compact);
    })
    .unwrap();
    app.wait_for(TOGGLE).unwrap();
    app.settle();
    assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0);
    assert_eq!(at(&app, MAIN).0, 0.0);

    let mut app = start::<Page>(Idiom::Phone, Os::Android, INNER);
    app.wait_for(TOGGLE).unwrap();
    assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0);
    assert_eq!(at(&app, MAIN).0, 0.0);
}

#[test]
fn an_ipad_keeps_its_sidebar_s_width_and_its_titlebar() {
    let mut app = start::<Page>(Idiom::Pad, Os::Ios, (1180.0, 820.0));
    app.wait_for(SIDEBAR).unwrap();
    app.settle();
    // The rail's 48 and the touch sidebar's 268.
    assert_eq!(at(&app, MAIN).0, 316.0);
    assert_eq!(app.screen().count("id:agent-app-titlebar").unwrap(), 1);
}

/// The page beside a bar the host has at the screen's end, as on an iPhone
/// Duo: the bar's button for the list is a button of the page here.
#[component]
fn Barred() -> impl IntoElement {
    let panel = signal(false);
    let over = signal(false);
    let docked = signal(true);
    let sheet = signal(false);
    let titled = signal(true);
    let draft = signal(SharedString::from(""));
    let mut lines = view().gap_2();
    for i in 0..60 {
        lines = lines.child(text(format!("Line {i}")).h_8());
    }
    view().size_full().child(
        components::agent_app()
            .titlebar(true)
            .shell_bar(true)
            .default_sidebar_width(Some(320.0))
            .min_main_width_beside_sidebar(Some(432.0))
            .min_touch_main_width(Some(368.0))
            .open(move || Some(docked.get()))
            .on_open_change(move |o: &bool| docked.set(*o))
            .sheet_open(move || Some(sheet.get()))
            .on_sheet_open_change(move |o: &bool| sheet.set(*o))
            .on_sidebar_sheet_change(move |s: &bool| over.set(*s))
            .sidebar(|_: &components::SidebarAt| {
                components::agent_app_sidebar().projects(Some(
                    vec![components::AppSidebarProject {
                        id: "app".into(),
                        path: "~/code/app".into(),
                        ..Default::default()
                    }]
                    .into(),
                ))
            })
            .child(
                components::agent_app_panels()
                    .title("Preview")
                    .open(panel)
                    .on_open_change(move |o: &bool| panel.set(*o))
                    .min_size(400.0)
                    .panel(|_: &components::PanelAt| view().test_id("preview").flex_1())
                    .child(
                        components::agent_app_header()
                            .title(move || titled.get().then(|| SharedString::from("Review app"))),
                    )
                    .child(
                        view()
                            .flex_row()
                            .child(
                                ui::button()
                                    .test_id("list")
                                    .child("List")
                                    .on_press(move || {
                                        if over.get() {
                                            sheet.set(!sheet.get());
                                        } else {
                                            docked.set(!docked.get());
                                        }
                                    }),
                            )
                            .child(
                                ui::button()
                                    .test_id("panel")
                                    .child("Panel")
                                    .on_press(move || panel.set(!panel.get())),
                            )
                            .child(
                                ui::button()
                                    .test_id("untitled")
                                    .child("Untitled")
                                    .on_press(move || titled.set(false)),
                            )
                            .child(text(move || format!("sheet {}", sheet.get()))),
                    )
                    .child(
                        agentui::scroll::scroll()
                            .test_id("thread")
                            .flex_1()
                            .min_h_0()
                            .child(lines),
                    )
                    .child(
                        components::agent_app_dock().child(
                            ui::input()
                                .test_id("composer")
                                .value(move || Some(draft.get()))
                                .on_value_change(move |v: &SharedString| draft.set(v.clone())),
                        ),
                    ),
            ),
    )
}

/// The Duo's screens as measured, its column 84 wide.
const DUO_OUTER: (f32, f32) = (466.0, 678.0);
const DUO_INNER: (f32, f32) = (951.0, 669.0);

fn duo(app: &mut Headless, size: (f32, f32)) {
    screen(app, size);
    app.set_environment("the Duo's column", |env| {
        env.safe_area.top = px(0.0);
        env.safe_area.bottom = px(34.0);
        env.safe_area.left = px(0.0);
        env.safe_area.right = px(84.0);
    })
    .unwrap();
    for _ in 0..5 {
        app.settle();
    }
}

fn motion(app: &mut Headless) {
    app.wait(std::time::Duration::from_millis(700)).unwrap();
    app.settle();
}

#[test]
fn beside_a_host_s_bar_a_phone_s_list_fills_the_page_and_no_row_is_empty() {
    let mut app = start::<Barred>(Idiom::Phone, Os::Ios, DUO_OUTER);
    app.wait_for("id:composer").unwrap();
    duo(&mut app, DUO_OUTER);
    assert_eq!(app.screen().count(TOGGLE).unwrap(), 0);
    between(&app, MAIN, 0.0, 382.0);
    // The composer ends where the bar's last button does.
    let page = at(&app, MAIN);
    assert_eq!(page.3, 678.0);
    assert_eq!(at(&app, "id:composer").3, 654.0);

    let top = at(&app, "id:list").1;
    app.press("id:untitled").unwrap();
    app.settle();
    assert_eq!(at(&app, "id:list").1, top - 48.0);

    app.press("id:list").unwrap();
    app.wait_for(SIDEBAR).unwrap();
    motion(&mut app);
    let list = at(&app, SIDEBAR);
    assert_eq!((list.0, list.2), (0.0, 382.0));
    // The bar beside it is on the page's colour, from edge to edge.
    assert_eq!(
        at(&app, "id:agent-app-sidebar-bar-ground"),
        (382.0, 0.0, 466.0, 678.0)
    );
    // Closed by a row of its own, the app hears of it.
    app.press(&format!("{SIDEBAR} >> role:button[app]"))
        .unwrap();
    motion(&mut app);
    assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0);
    app.wait_for("text:sheet false").unwrap();
}

#[test]
fn beside_a_host_s_bar_the_open_phone_has_a_list_and_a_card() {
    let mut app = start::<Barred>(Idiom::Phone, Os::Ios, DUO_INNER);
    app.wait_for("id:composer").unwrap();
    duo(&mut app, DUO_INNER);
    assert_eq!(app.screen().count("id:agent-app-titlebar").unwrap(), 1);
    let (list, main) = (at(&app, SIDEBAR), at(&app, MAIN));
    // 320 with the line at its end.
    assert_eq!((list.0, list.2), (0.0, 319.0));
    assert_eq!((main.0, main.2, main.3), (320.0, 859.0, 669.0));

    // The panel has no room beside: over the main area, from the end.
    app.press("id:panel").unwrap();
    app.wait_for("id:preview").unwrap();
    motion(&mut app);
    between(&app, "id:preview", 320.0, 867.0);
    assert_eq!(at(&app, SIDEBAR).2, 319.0);
    app.press("role:button[Close]").unwrap();
    motion(&mut app);

    // The bar's button puts the list away and brings it back.
    app.press("id:list").unwrap();
    motion(&mut app);
    assert_eq!(at(&app, MAIN).0, 0.0);
    app.press("id:list").unwrap();
    motion(&mut app);
    assert_eq!(at(&app, MAIN).0, 320.0);
}

#[test]
fn beside_a_host_s_bar_the_list_opens_where_the_open_phone_is_too_narrow_for_it() {
    // Upright it is 669 wide; from 640 it is laid out as open.
    for width in [650.0, 669.0] {
        let mut app = start::<Barred>(Idiom::Phone, Os::Ios, DUO_INNER);
        app.wait_for("id:composer").unwrap();
        duo(&mut app, DUO_INNER);
        assert_eq!(app.screen().count(SIDEBAR).unwrap(), 1);
        duo(&mut app, (width, DUO_INNER.0));
        assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0, "at {width}");

        app.press("id:list").unwrap();
        motion(&mut app);
        assert_eq!(app.screen().count(SIDEBAR).unwrap(), 1, "at {width}");
        app.press(&format!("{SIDEBAR} >> role:button[app]"))
            .unwrap();
        motion(&mut app);
        assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0, "at {width}");

        // On its side again the list is beside the page, as it was left.
        duo(&mut app, DUO_INNER);
        assert_eq!(at(&app, SIDEBAR).2, 319.0);
    }
}

#[test]
fn beside_a_host_s_bar_opening_and_closing_keeps_the_draft_and_the_place() {
    let mut app = start::<Barred>(Idiom::Phone, Os::Ios, DUO_OUTER);
    app.wait_for("id:composer").unwrap();
    duo(&mut app, DUO_OUTER);
    app.type_text("id:composer", "An unsent draft").unwrap();
    app.scroll("id:thread", px(600.0)).unwrap();
    app.settle();
    let thread = app.screen().id("id:thread").unwrap();
    let line = at(&app, "text:Line 20").1 - at(&app, "id:thread").1;
    duo(&mut app, DUO_INNER);
    duo(&mut app, DUO_OUTER);
    assert_eq!(app.screen().id("id:thread").unwrap(), thread);
    assert_eq!(
        app.screen().input_text("id:composer").unwrap(),
        Some("An unsent draft")
    );
    assert_eq!(at(&app, "text:Line 20").1 - at(&app, "id:thread").1, line);
    // Not opened by the way.
    assert_eq!(app.screen().count(SIDEBAR).unwrap(), 0);
}

#[component]
fn PopoverSheet() -> impl IntoElement {
    view().size_full().child(
        ui::popover()
            .test_id("popover")
            .default_open(true)
            .trigger(ui::button().test_id("popover-trigger").child("Popover"))
            .child(ui::popover_title().text(Some(SharedString::from("Rename"))))
            .child(ui::input().test_id("popover-field"))
            .child(ui::button().test_id("popover-save").child("Save")),
    )
}

#[test]
fn a_phone_popover_sheet_clears_the_home_indicator_and_the_keyboard() {
    let mut app = start::<PopoverSheet>(Idiom::Phone, Os::Ios, (402.0, 874.0));
    app.set_environment("home indicator", |env| {
        env.safe_area.bottom = px(34.0);
    })
    .unwrap();
    motion(&mut app);
    app.wait_for("id:popover-save").unwrap();
    let without_keyboard = at(&app, "id:popover-save");
    assert!(
        without_keyboard.3 <= 874.0 - 34.0 - 11.0,
        "without keyboard, Save should clear the home indicator: {without_keyboard:?}"
    );

    app.set_environment("software keyboard", |env| {
        env.keyboard_height = px(328.0);
    })
    .unwrap();
    motion(&mut app);
    let with_keyboard = at(&app, "id:popover-save");
    assert!(
        with_keyboard.3 <= 874.0 - 328.0 - 11.0,
        "with keyboard up, Save should stand above the keyboard: {with_keyboard:?}"
    );
}
