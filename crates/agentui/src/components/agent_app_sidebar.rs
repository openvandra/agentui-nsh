//! AgentAppSidebar and its parts: agentui's `src/components/agent-app/agent-app-sidebar.tsx`,
//! written by hand. The
//! rows are one flat list (crate::shell::sidebar_rows: headings, projects,
//! conversations a level in or more, "Show all", empty notes), a memo of
//! the app's data, where the reader is and what they folded, made once per
//! change in one pass; the list is nsh's virtualized list keyed by each
//! row's id, a cell reading its row through a memo of it, so a change
//! rebinds only the rows whose data differ (an equal row is not
//! rebound). Folds are crate::shell::fold's store, by id. Row actions show
//! on hover or focus by their row's group state, with no state per row.
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AgentAppSidebar
// source-sha256: c9b87f387656b5e7b52afa1ec66bd5609ff69677115cdfc6793d2767f3291e16
// source-rev: 936d32b
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#SidebarShell
// source-sha256: e8ffd817199684179c81982752a2ef559f19ffa8a494f02ea1b29efcad9b899a
// source-rev: 936d32b
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#SidebarEdge
// source-sha256: c64ccb0b48f81cbc8f10e9fa95f35663027ca4c52711edd3cdb8dafb9082e0ad
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AgentAppAreaSidebar
// source-sha256: 0176cf0b3bcf33ddc14db3778186e824d16e56fd26602954d326dbe56287c852
// source-rev: 936d32b
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AreaRow
// source-sha256: 149b3de58d1a80b0018ecb8579dcead3fa14617b479f24e779b255aee6c991ed
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AgentAppSidebarTitle
// source-sha256: 722fe2d772cb391f5054259eaca3d245cfaa50ae2fadacf13b598bd6e83d205e
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectRows
// source-sha256: 7b21e9d9c98bcd5b90f56ab451ee78169020979769b5c16512b299544c82b13c
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectRow
// source-sha256: 17da6b47ea039254b48e67f05a00191275b9212809c38252c96d6e1e3dbd497f
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectListRow
// source-sha256: 95ff4d799430cab373e80117c76b687ee0ad402032743264c3abb2bddcc49145
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectRowName
// source-sha256: 40c314233696325f0a8e4f3cb1f683f3ce24998f8837cf8db62ae07e493377b8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#LooseRows
// source-sha256: 939dca1bd2429cbeb2f778a45cf52ec3a9c5a320fea263c64a1b125babe45fa7
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#GroupSection
// source-sha256: 382562e955ac7cccf925a910f34df4c5f7cc641b28d47871d16ed0e2bfb7f440
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ConversationRow
// source-sha256: 1f0badd31ae998082ba81d00e659545b15dd5407d79e4f88ca3b0febcc01ba86
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ShowAllRow
// source-sha256: 7dec5db63b4fc44f6c9df035d869a0198bfe5f8d37d4080a5bd3cab6d9134dae
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#RowMenu
// source-sha256: aa865cca405f8359881e98caffa81679f47e5ab7545defbc7c5e48248418d638
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#RowAction
// source-sha256: 9b338835e11d67a98da29adb09424dd02ebfb92b0c740ea30773727638891d03
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#useGo
// source-sha256: e9f903d4b2e8bc30706cb945c95588984d05f755a7010d97491dc1263778ad83
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#isAt
// source-sha256: fe1bc5a1335ca121b14e7891c62162c9bec0d7e192241498ea9706b4fd9efdae
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#projectFacts
// source-sha256: 51b3042987d8650ce925c0042cd62ecc949e1e021a3f25309caa2d868c0d538a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#hasMeta
// source-sha256: cbaa6aded15be40253e417b0431e1cbc1850eb726f76f0fc847c8d5b164cd981
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#statusesBelow
// source-sha256: 203a62ad4f26d5118471ce4a748275a238ee75393c13dd6174c8344732aff3a0
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#holds
// source-sha256: 1aa0ef0f4d4bfe22f8aa114abd5123db6b330984c42ccbdb8c288db632af9bd8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#showing
// source-sha256: 755babdb8e8b7d9e7047dbf5bc06cb04acf6f926961911d8d2fe72c09f8a327c
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#descendants
// source-sha256: d8d344c2e8436c066905a01cff35beb8c8259ad1c0d8947a2ee90f24060d95a5
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#stands
// source-sha256: 69409427125eb687d40f302d2244eaa2dc3e2656737d4602b38099c45a1c3141
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#defaultLabels
// source-sha256: fd0968cf39264f3684b8cc5f64a7f268d2026674a78a2a3ed7212ace96463f34
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    AccessibilityValue, TouchEvent, TouchPhase,
    element::{Idiom, StyleRefinement},
    keymap::When,
    platform::Os,
    prelude::*,
};
// The idiom JS sees: over the prelude's.
use crate::platform::idiom;
use crate::scroll::{page_list, page_scroll};

use super::agent_app::{SidebarAction, SidebarActions, use_agent_app_layout, use_sidebar_width};
use super::agent_app_rail::agent_app_rail_menu;
use super::conversation_status::conversation_status_mark;
use super::project_picker::AppProject;
use crate::func::Func;
use crate::shared::Shared;
use crate::shell::fold::use_fold_store;
use crate::shell::sidebar_rows::{
    self as model, Branch, CompletedToggle, GroupHead, Heading, Line, Note, NoteKind, ProjectHead,
    Row, Section, ShowAll,
};
use crate::ui::{
    button::{ButtonSize, ButtonVariant},
    icon::{IconName, IconTone, glyph_stroked},
    sheet::SheetSide,
    sidebar::{SidebarCollapsible, SidebarContext, SidebarVariant, State},
};

pub use super::conversation_status::ConversationStatusMarkStatus as ConversationStatus;

/// The app's mark before a conversation's time (agentui's `mark`, a node):
/// an icon, named.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppConversationMark {
    /// Its icon (14pt, in grey).
    pub icon: IconName,
    /// What it means, for screen readers.
    pub label: SharedString,
}

/// agentui's `AppConversation`. Its nodes are data here:
/// an icon by name, text for `detail`, `time` and `description`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppConversation {
    /// Its id.
    pub id: SharedString,
    /// Its title.
    pub title: SharedString,
    /// What the reader should know of it from the list.
    #[prop(skip_none)]
    pub status: Option<ConversationStatus>,
    /// On a project's page, under its title.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// On a project's page, its facts in columns; `None` leaves one empty.
    #[prop(default)]
    pub meta: Vec<Option<SharedString>>,
    /// Before its title: what it is (16pt, in grey).
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// On a project's page, its icon drawn by the list's `renderIcon`
    /// (agentui's `icon` a node: an agent's mark), in place of a named one.
    #[prop(default)]
    pub drawn_icon: bool,
    /// In the sidebar, a second line under its title.
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// When it was last active, short, at its row's end.
    #[prop(skip_none)]
    pub time: Option<SharedString>,
    /// A mark of the app's before its time.
    #[prop(skip_none)]
    pub mark: Option<AppConversationMark>,
    /// Completed with nothing pending (from Node status): eligible to collapse
    /// under its parent when `collapse_completed_children` is enabled.
    #[prop(default)]
    pub completed: bool,
    /// Last stop in Unix milliseconds, zero when unknown.
    #[prop(default)]
    pub stopped_ms: f64,
    /// Always keep this row visible when compacting children.
    #[prop(default)]
    pub keep_visible: bool,
    /// Keep this row's status on the row itself instead of rolling it up to
    /// collapsed ancestors.
    #[prop(default)]
    pub local_status: bool,
    /// The conversations started from it, under it.
    #[prop(default)]
    pub children: Vec<AppConversation>,
}

/// agentui's `AppSidebarProject`: an [`AppProject`] with its latest
/// conversations.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppSidebarProject {
    /// Its id, unique across groups.
    pub id: SharedString,
    /// Its directory.
    pub path: SharedString,
    /// Its name, if not its directory's.
    #[prop(skip_none)]
    pub name: Option<SharedString>,
    /// What tells it apart.
    #[prop(skip_none)]
    pub hint: Option<SharedString>,
    /// Why it cannot be used now.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// What the app knows of it (the picker's row end).
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// Its latest conversations, newest first.
    #[prop(default)]
    pub conversations: Vec<AppConversation>,
    /// How many it has, if more than are given.
    #[prop(skip_none)]
    pub count: Option<f64>,
    /// At its row's end in place of its count; `""` for nothing.
    #[prop(skip_none)]
    pub meta: Option<SharedString>,
    /// Its conversations' most pressing status, where not all are given.
    #[prop(skip_none)]
    pub status: Option<ConversationStatus>,
}

impl AppSidebarProject {
    /// The project it is.
    pub fn project(&self) -> AppProject {
        AppProject {
            id: self.id.clone(),
            path: self.path.clone(),
            name: self.name.clone(),
            hint: self.hint.clone(),
            unavailable: self.unavailable.clone(),
            detail: self.detail.clone(),
        }
    }
}

/// agentui's `AppSidebarGroup`: a place projects live.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppSidebarGroup {
    /// Its unique id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Before its name.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Why it cannot be used now.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// Its projects.
    #[prop(default)]
    pub projects: Vec<AppSidebarProject>,
    /// Its conversations in no project.
    #[prop(default)]
    pub conversations: Vec<AppConversation>,
    /// How many of those it has, if more than are given.
    #[prop(skip_none)]
    pub conversation_count: Option<f64>,
}

/// agentui's `AppTarget`: a conversation, a project's page, or the page of
/// the conversations in no project (a group's with `group`).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppTarget {
    /// A conversation's id.
    #[prop(skip_none)]
    pub conversation: Option<SharedString>,
    /// A project's id.
    #[prop(skip_none)]
    pub project: Option<SharedString>,
    /// The conversations in no project.
    #[prop(default)]
    pub no_project: bool,
    /// With `noProject`: the group's.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
}

/// agentui's `Current`: where the reader is.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppCurrent {
    /// A conversation.
    #[prop(skip_none)]
    pub conversation: Option<SharedString>,
    /// A project's page.
    #[prop(skip_none)]
    pub project: Option<SharedString>,
    /// The page of the conversations in no project.
    #[prop(default)]
    pub no_project: bool,
    /// With `noProject`: the group whose page it is.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
}

/// One of `projectsOpen` (agentui's record by id): a project open or not.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppProjectOpen {
    /// The project's id.
    pub project: SharedString,
    /// Open.
    pub open: bool,
}

/// agentui's `statusLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct StatusLabels {
    /// `"Running"`.
    #[prop(default = "Running".into())]
    pub running: SharedString,
    /// `"Needs you"`.
    #[prop(default = "Needs you".into())]
    pub waiting: SharedString,
    /// `"Failed"`.
    #[prop(default = "Failed".into())]
    pub error: SharedString,
    /// `"Unread"`.
    #[prop(default = "Unread".into())]
    pub unread: SharedString,
}

impl Default for StatusLabels {
    fn default() -> Self {
        Self {
            running: "Running".into(),
            waiting: "Needs you".into(),
            error: "Failed".into(),
            unread: "Unread".into(),
        }
    }
}

impl StatusLabels {
    /// A status's word.
    pub fn of(&self, status: ConversationStatus) -> SharedString {
        match status {
            ConversationStatus::Running => self.running.clone(),
            ConversationStatus::Waiting => self.waiting.clone(),
            ConversationStatus::Error => self.error.clone(),
            ConversationStatus::Unread => self.unread.clone(),
        }
    }
}

type Says = Func<dyn Fn(SharedString) -> SharedString>;
/// A target's address (agentui's `href: (target) => string`). Rust gives
/// the function ([`Href::new`]); TSX gives the addresses of the targets it
/// shows, `{ target, href }[]` (nsh calls a JS function only inside a call
/// from JS, so a row cannot ask JS for its address as it is drawn: the
/// TSX face calls the app's function over its rows first). Equal by
/// pointer.
#[derive(Clone)]
pub struct Href(Rc<dyn Fn(AppTarget) -> Option<SharedString>>);

impl Href {
    /// The address of each target, by `href`.
    pub fn new(href: impl Fn(AppTarget) -> Option<SharedString> + 'static) -> Self {
        Self(Rc::new(href))
    }
}

impl PartialEq for Href {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for Href {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Href")
    }
}

impl std::ops::Deref for Href {
    type Target = dyn Fn(AppTarget) -> Option<SharedString>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

/// A target's address as TSX gives it (see [`Href`]).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AppAddress {
    /// The row's target.
    pub target: AppTarget,
    /// Its address.
    pub href: SharedString,
}

impl nsh_core::element::JsValue for Href {
    fn ts_type(types: &mut nsh_core::element::TsTypes) -> String {
        <Vec<AppAddress> as nsh_core::element::JsValue>::ts_type(types)
    }

    fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        let table = <Vec<AppAddress> as nsh_core::element::JsValue>::from_js(value)?;
        Ok(Self::new(move |target| {
            table
                .iter()
                .find(|a| a.target == target)
                .map(|a| a.href.clone())
        }))
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        Ok(nsh_core::element::JsOwned::new(host, host.undefined()))
    }
}
type Counts = Func<dyn Fn(f64) -> SharedString>;
type SaysCount = Func<dyn Fn(SharedString, f64) -> SharedString>;

/// agentui's `AgentAppSidebarLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppSidebarLabels {
    /// The sidebar's landmark.
    #[prop(default = AgentAppSidebarLabels::default().navigation)]
    pub navigation: SharedString,
    /// `"New conversation"`.
    #[prop(default = AgentAppSidebarLabels::default().new_conversation)]
    pub new_conversation: SharedString,
    /// A project's own new conversation.
    #[prop(default = AgentAppSidebarLabels::default().new_conversation_in)]
    pub new_conversation_in: Says,
    /// `"Search"`.
    #[prop(default = AgentAppSidebarLabels::default().search)]
    pub search: SharedString,
    /// `"Projects"`.
    #[prop(default = AgentAppSidebarLabels::default().projects)]
    pub projects: SharedString,
    /// The grouping tabs' list.
    #[prop(default = AgentAppSidebarLabels::default().group_by)]
    pub group_by: SharedString,
    /// The tab for the projects.
    #[prop(default = AgentAppSidebarLabels::default().group_by_project)]
    pub group_by_project: SharedString,
    /// The tab for the groups.
    #[prop(default = AgentAppSidebarLabels::default().group_by_group)]
    pub group_by_group: SharedString,
    /// A group with nothing in it.
    #[prop(default = AgentAppSidebarLabels::default().group_empty)]
    pub group_empty: SharedString,
    /// A group's own add button.
    #[prop(default = AgentAppSidebarLabels::default().add_project_in)]
    pub add_project_in: Says,
    /// `"Add project"`.
    #[prop(default = AgentAppSidebarLabels::default().add_project)]
    pub add_project: SharedString,
    /// `"Conversations"`.
    #[prop(default = AgentAppSidebarLabels::default().conversations)]
    pub conversations: SharedString,
    /// `"Show all (12)"`.
    #[prop(default = AgentAppSidebarLabels::default().show_all)]
    pub show_all: Counts,
    /// A project with none.
    #[prop(default = AgentAppSidebarLabels::default().no_conversations)]
    pub no_conversations: SharedString,
    /// A project's menu button.
    #[prop(default = AgentAppSidebarLabels::default().project_menu)]
    pub project_menu: Says,
    /// A conversation's menu button.
    #[prop(default = AgentAppSidebarLabels::default().conversation_menu)]
    pub conversation_menu: Says,
    /// A folded conversation's "+2", said in full.
    #[prop(default = AgentAppSidebarLabels::default().child_count)]
    pub child_count: Counts,
    /// The button folding a conversation's own.
    #[prop(default = AgentAppSidebarLabels::default().hide_children)]
    pub hide_children: SaysCount,
    /// The button showing them.
    #[prop(default = AgentAppSidebarLabels::default().show_children)]
    pub show_children: SaysCount,
    /// Collapsed completed child conversations row template (default `"{n} completed"`).
    #[prop(default = AgentAppSidebarLabels::default().completed_children)]
    pub completed_children: SharedString,
    /// Accessible name of the inline disclosure, with its direct child count.
    #[prop(default = AgentAppSidebarLabels::default().more_conversations)]
    pub more_conversations: SharedString,
    /// The statuses' words.
    #[prop(default)]
    pub status: StatusLabels,
    /// Status words when a row's mark is rolled up from collapsed subconversations.
    #[prop(default = AgentAppSidebarLabels::default().subconversation_status)]
    pub subconversation_status: StatusLabels,
    /// Why a project cannot be used.
    #[prop(default = AgentAppSidebarLabels::default().unavailable)]
    pub unavailable: Says,
    /// Its edge.
    #[prop(default = AgentAppSidebarLabels::default().resize)]
    pub resize: SharedString,
}

fn says(f: fn(SharedString) -> String) -> Says {
    Func(Rc::new(move |s: SharedString| SharedString::from(f(s)))
        as Rc<dyn Fn(SharedString) -> SharedString>)
}

fn counts(f: fn(f64) -> String) -> Counts {
    Func(Rc::new(move |n: f64| SharedString::from(f(n))) as Rc<dyn Fn(f64) -> SharedString>)
}

fn says_count(f: fn(SharedString, f64) -> String) -> SaysCount {
    Func(
        Rc::new(move |s: SharedString, n: f64| SharedString::from(f(s, n)))
            as Rc<dyn Fn(SharedString, f64) -> SharedString>,
    )
}

fn under(n: f64) -> String {
    if n == 1.0 {
        "the conversation".into()
    } else {
        format!("{n} conversations")
    }
}

impl Default for AgentAppSidebarLabels {
    fn default() -> Self {
        Self {
            navigation: "Projects and conversations".into(),
            new_conversation: "New conversation".into(),
            new_conversation_in: says(|p| format!("New conversation in {p}")),
            search: "Search".into(),
            projects: "Projects".into(),
            group_by: "Group by".into(),
            group_by_project: "Projects".into(),
            group_by_group: "Locations".into(),
            group_empty: "Nothing here yet".into(),
            add_project_in: says(|g| format!("Add project in {g}")),
            add_project: "Add project".into(),
            conversations: "Conversations".into(),
            show_all: counts(|n| format!("Show all ({n})")),
            no_conversations: "No conversations yet".into(),
            project_menu: says(|p| format!("More for {p}")),
            conversation_menu: says(|c| format!("More for {c}")),
            child_count: counts(|n| {
                if n == 1.0 {
                    "1 conversation".into()
                } else {
                    format!("{n} conversations")
                }
            }),
            hide_children: says_count(|c, n| format!("Hide {} under {c}", under(n))),
            show_children: says_count(|c, n| format!("Show {} under {c}", under(n))),
            completed_children: "{n} completed".into(),
            more_conversations: "{n} more conversations".into(),
            status: StatusLabels::default(),
            subconversation_status: StatusLabels {
                running: "A subconversation is running".into(),
                waiting: "A subconversation needs you".into(),
                error: "A subconversation failed".into(),
                unread: "A subconversation has a new reply".into(),
            },
            unavailable: says(|r| format!("Unavailable: {r}")),
            resize: "Sidebar width".into(),
        }
    }
}

/// An AgentAppSidebar's `layout`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppSidebarLayout {
    /// The projects flat, to their pages, then the conversations.
    #[default]
    List,
    /// Each project opening to its conversations.
    Tree,
}

/// An AgentAppSidebar's `groupBy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppSidebarGroupBy {
    /// The projects of all groups, merged.
    #[default]
    Project,
    /// A section each.
    Group,
}

/// Where a new conversation from the top starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppSidebarNewConversationProject {
    /// The project of where the reader is.
    #[default]
    Current,
    /// In no project.
    None,
}

/// The props of [`AgentAppSidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppSidebarProps {
    /// The projects, in the order to show them; the groups' by default.
    /// Shared, not copied (crate::shared): the app gives a new list when
    /// anything in it changes, as agentui's are React props.
    pub projects: Prop<Option<Shared<AppSidebarProject>>>,
    /// The places projects live.
    pub groups: Prop<Option<Shared<AppSidebarGroup>>>,
    /// By project or by group, where the app keeps it.
    pub group_by: Prop<Option<AgentAppSidebarGroupBy>>,
    /// By project or by group at first.
    #[prop(default)]
    pub default_group_by: Prop<AgentAppSidebarGroupBy>,
    /// The "Conversations" group's; the groups' by default.
    pub conversations: Prop<Option<Shared<AppConversation>>>,
    /// How many their page has, if more than are given.
    pub conversation_count: Prop<Option<f64>>,
    /// Where the group's "Show all" goes (default: the conversations in no project).
    #[prop(default = AppTarget { no_project: true, ..Default::default() })]
    pub conversations_target: Prop<AppTarget>,
    /// `list` or `tree`.
    #[prop(default)]
    pub layout: Prop<AgentAppSidebarLayout>,
    /// Where the reader is.
    pub current: Prop<Option<AppCurrent>>,
    /// A target's address, to make its row a link.
    pub href: Prop<Option<Href>>,
    /// The app takes new conversations (agentui's `onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// Where a new conversation from the top starts.
    #[prop(default)]
    pub new_conversation_project: Prop<AgentAppSidebarNewConversationProject>,
    /// The app searches (agentui's `onSearch` given).
    #[prop(default)]
    pub searchable: Prop<bool>,
    /// The app adds projects (agentui's `onAddProject` given).
    #[prop(default)]
    pub addable: Prop<bool>,
    /// A project's menu items, made as it opens.
    pub project_menu: Prop<Option<Renderer<AppSidebarProject>>>,
    /// A conversation's menu items, made as it opens.
    pub conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    /// Draws a conversation's custom icon when `drawn_icon` is true.
    pub render_icon: Prop<Option<Renderer<AppConversation>>>,
    /// Collapse completed, non-pending child conversations under a toggle row.
    /// Ignored when `compact_children` is also enabled.
    #[prop(default)]
    pub collapse_completed_children: Prop<bool>,
    /// Keep active, current and up to three recent children in view. Reveal the rest inline.
    /// Takes precedence over `collapse_completed_children` when both are enabled.
    #[prop(default)]
    pub compact_children: Prop<bool>,
    /// The conversations a project or the group lists: `f64::INFINITY` for all.
    #[prop(default = 5.0)]
    pub shown: Prop<f64>,
    /// Which projects are open, where the app keeps it.
    pub projects_open: Prop<Option<Vec<AppProjectOpen>>>,
    /// Whether projects are open at first.
    #[prop(default = true)]
    pub default_projects_open: Prop<bool>,
    /// In its top bar.
    pub header: Prop<Option<Slot>>,
    /// Below.
    pub footer: Prop<Option<Slot>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentAppSidebarLabels>,
    /// The sidebar's variant (default: flat under a titlebar, else inset).
    pub variant: Prop<Option<SidebarVariant>>,
    /// Its side.
    #[prop(default = SheetSide::Left)]
    pub side: Prop<SheetSide>,
    /// How it collapses.
    #[prop(default)]
    pub collapsible: Prop<SidebarCollapsible>,
}

/// The events of an [`AgentAppSidebar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppSidebarEvent {
    /// The reader goes to a target (`onSelect`).
    #[args(target)]
    Select(AppTarget),
    /// A new conversation, in a project or none (`onNewConversation`).
    #[args(project)]
    NewConversation(Option<SharedString>),
    /// Search, by its row or ⌘K (`onSearch`).
    Search,
    /// Add a project, in a group or none (`onAddProject`).
    #[args(group)]
    AddProject(Option<SharedString>),
    /// The grouping changed (`onGroupByChange`).
    #[args(group_by)]
    GroupByChange(AgentAppSidebarGroupBy),
    /// A project opened or closed (`onProjectOpenChange`).
    #[args(project, open)]
    ProjectOpenChange(SharedString, bool),
}

fn phone() -> bool {
    matches!(idiom(), Idiom::Phone)
}

fn touch() -> bool {
    !matches!(idiom(), Idiom::Desktop)
}

/// agentui's `row`: 32pt and 14px on desktop; uniformly 44pt on touch screens
/// (16px on phones, 14px on larger touch screens) across all depths.
fn row_size() -> &'static str {
    match idiom() {
        Idiom::Desktop => "h-8 text-sm",
        Idiom::Phone => "h-11 text-base",
        _ => "h-11 text-sm",
    }
}

/// A row's button (agentui's SidebarMenuButton, `sidebarRow` and `row`):
/// the current one on the page's colour, raised.
const ROW: &str = "flex-row w-full items-center gap-2 overflow-hidden rounded-md px-2 text-left text-sidebar-foreground outline-none hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 ring-sidebar-ring";
const CURRENT: &str = "bg-background dark:bg-sidebar-accent";
/// A project's row over its conversations: its name smaller, medium and muted.
const PROJECT_HEAD: &str = "font-medium text-muted-foreground hover:text-sidebar-foreground";
/// A row's facts at its end: small, in the faintest grey.
const ROW_META: &str = "ms-auto shrink-0 ps-1 text-xs text-subtle-foreground";
const ROW_TIME: &str = "ps-1 truncate text-xs text-subtle-foreground text-end tabular-nums";
// A verbose timestamp must not take the title's space from the entire list.
const MAX_TIME_WIDTH: f32 = 96.0;

/// Center the label's line box within the same height as its sibling action.
fn group_label(label: impl Fn() -> SharedString + 'static) -> AnyElement {
    view()
        .h_8()
        .justify_center()
        .child(
            text(label)
                .role(AccessibilityRole::Header)
                .px_2()
                .number_of_lines(1)
                .app_class(Some(SharedString::from(
                    "text-xs font-medium text-subtle-foreground",
                ))),
        )
        .into_element()
}

/// The list clips both sides of a full-width row. Paint the raised outline
/// inside the row while keeping the theme's soft shadow outside.
fn row_shadow(s: StyleRefinement, current: bool) -> StyleRefinement {
    if !current {
        return s;
    }
    let mut layers = crate::theme::shadow::RAISED.layers();
    if let Some(outline) = layers.first_mut() {
        outline.inset = true;
    }
    s.shadow(layers)
}

fn class(parts: &[&str]) -> Option<SharedString> {
    Some(SharedString::from(
        parts
            .iter()
            .filter(|p| !p.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" "),
    ))
}

/// The vertical offset of a 24pt row action so its centre lines up with the
/// row's first line (4pt on 32pt desktop rows, 10pt on 44pt single-line touch
/// rows, 8pt on two-line touch rows).
fn row_action_top(two: bool) -> f32 {
    if two {
        if touch() { 8.0 } else { 4.0 }
    } else if touch() {
        10.0
    } else {
        4.0
    }
}

fn row_action_end(inset: bool, second: bool) -> &'static str {
    match (inset, second) {
        (true, false) => "end-1",
        (true, true) => "end-8",
        (false, false) => "end-3",
        (false, true) => "end-10",
    }
}

/// The button inside a row's action or menu trigger: 24pt (44pt touch hit
/// area), shown on hover or focus (always on a touch screen, or while its menu
/// is open).
fn row_action_button(
    label: impl Fn() -> SharedString + 'static,
    icon: IconName,
    shown: Option<Signal<bool>>,
    extra: impl Fn() -> &'static str + 'static,
) -> nsh_base::ButtonElement {
    let b = crate::press::button()
        .accessibility_label(label)
        .size_6()
        .items_center()
        .justify_center()
        .rounded(px(crate::theme::number::radius_md()))
        .app_class(move || {
            class(&[
                "text-sidebar-foreground hover:bg-sidebar-accent focus-visible:ring-2 ring-sidebar-ring aria-expanded:bg-muted",
                extra(),
            ])
        })
        .child(glyph_stroked(move || icon, None, "2").size_4());
    if touch() {
        b.hit_slop(px(10.0))
    } else {
        b.style_with(move |s| {
            if shown.is_some_and(|o| o.get()) {
                s.opacity(1.0)
            } else {
                s.opacity(0.0)
            }
        })
        .group_hover(|s| s.opacity(1.0))
        .group_focus_within(|s| s.opacity(1.0))
    }
}

/// A row's standalone button shown on hover or focus (always on a touch
/// screen), at its row's logical end: 24pt, `second` before another.
fn row_action(
    cx: Cx,
    label: impl Fn() -> SharedString + 'static,
    icon: IconName,
    second: bool,
    two: bool,
) -> nsh_base::ButtonElement {
    let top = row_action_top(two);
    row_action_button(label, icon, None, move || {
        row_action_end(cx.inset.get(), second)
    })
    .absolute()
    .top(px(top))
}

/// What a row's end shows at rest gives way to its buttons as they show.
fn gives_way<E: Element>(e: E, has_actions: bool) -> E {
    if has_actions && !touch() {
        e.group_hover(|s| s.hidden())
            .group_focus_within(|s| s.hidden())
    } else if has_actions {
        e.hidden()
    } else {
        e
    }
}

/// Reserve the same space after every status mark in a list. A time uses
/// at least the source's 36pt column, including 4pt of leading padding.
#[derive(Clone, Copy, Default, PartialEq)]
struct RowColumns {
    mark: bool,
    time: f32,
}

impl RowColumns {
    fn for_rows(rows: &[Row]) -> Self {
        let mut columns = Self::default();
        let mut times = std::collections::HashSet::new();
        for row in rows {
            let Row::Line(line) = row else { continue };
            columns.mark |= line.mark.is_some();
            if line.timed || line.time.is_some() {
                columns.time = columns.time.max(36.0);
            }
            if columns.time < MAX_TIME_WIDTH
                && let Some(time) = &line.time
                && times.insert(time)
            {
                let width =
                    crate::shell::rail_fit::name_width(time, crate::theme::number::text_xs());
                columns.time = columns.time.max(width.ceil() + 4.0).min(MAX_TIME_WIDTH);
            }
        }
        columns
    }

    /// Including the 8pt gap before each column.
    fn after_status(self) -> f32 {
        let mark = if self.mark { 24.0 } else { 0.0 };
        mark + if self.time > 0.0 {
            self.time + 8.0
        } else {
            0.0
        }
    }
}

/// Only the last column gives way to the menu. Keep its layout box so
/// revealing the button never moves the other marks or the title.
fn fade_for_menu(
    e: View,
    has_hover_menu: bool,
    menu_open: Signal<bool>,
    last: impl Fn() -> bool + Copy + 'static,
) -> View {
    if !has_hover_menu {
        return e;
    }
    let fade = move |s: StyleRefinement| if last() { s.opacity(0.0) } else { s };
    e.style_with(move |s| if menu_open.get() { fade(s) } else { s })
        .group_hover(|s| s.style_with(fade))
        .group_focus_within(|s| s.style_with(fade))
}

/// The props a cell reads.
#[derive(Clone, Copy)]
struct Data {
    href: Prop<Option<Href>>,
    projects: Prop<Option<Shared<AppSidebarProject>>>,
    groups: Prop<Option<Shared<AppSidebarGroup>>>,
    conversations: Prop<Option<Shared<AppConversation>>>,
    project_menu: Prop<Option<Renderer<AppSidebarProject>>>,
    conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    render_icon: Prop<Option<Renderer<AppConversation>>>,
}

// All input methods feed the same placement hold. The trailing pause
// bridges touch-up to a press or momentum scroll, and brief pointer exits.
#[derive(Clone, Copy)]
struct Interaction {
    owner: Owner,
    over: Signal<bool>,
    down: Signal<bool>,
    recent: Signal<bool>,
    timer: Stored<Option<Spawned<()>>>,
    pressed: Stored<Option<SharedString>>,
}

impl Interaction {
    fn pause(self) {
        if let Some(timer) = self.timer.replace(None) {
            timer.cancel();
        }
        self.recent.set(true);
        let timer = self.owner.run(|| {
            set_timeout(std::time::Duration::from_millis(300), move || {
                self.recent.set(false);
            })
        });
        self.timer.replace(Some(timer));
    }

    fn touch(self, e: &TouchEvent) {
        match e.phase {
            TouchPhase::Start => self.down.set(true),
            TouchPhase::End | TouchPhase::Cancel => {
                self.pause();
                self.down.set(e.points.iter().any(|p| !p.changed));
            }
            TouchPhase::Move => {}
        }
    }
}

/// The context a cell needs: the sidebar's own handles.
#[derive(Clone, Copy)]
struct Cx {
    columns: Memo<RowColumns>,
    interaction: Interaction,
    current: Prop<Option<AppCurrent>>,
    props: Data,
    events: Scope<AgentAppSidebarEvent>,
    labels: Memo<AgentAppSidebarLabels>,
    inset: Memo<bool>,
    fold: crate::shell::fold::FoldStore,
    sidebar: Option<crate::ui::sidebar::SidebarContextProps>,
}

impl Cx {
    /// Going to a target: the app's, and a phone's sheet closes.
    fn go(&self, target: AppTarget) {
        self.interaction
            .pressed
            .replace(target.conversation.clone());
        self.interaction.pause();
        self.events.emit(AgentAppSidebarEvent::Select(target));
        if let Some(s) = self.sidebar {
            (s.set_open_mobile.get())(false);
        }
    }

    fn href(&self, target: &AppTarget) -> Option<SharedString> {
        self.props
            .href
            .with(|h| h.as_ref().and_then(|h| h(target.clone())))
    }

    /// Sets a project open or not, as the reader does (agentui's `setOpen`).
    fn set_project(&self, id: SharedString, open: bool) {
        self.fold.set(format!("{id}:project"), open);
        self.events
            .emit(AgentAppSidebarEvent::ProjectOpenChange(id, open));
    }

    fn px(&self) -> &'static str {
        if self.inset.get() { "" } else { "px-2" }
    }
}

/// Touch menu hook for a row button/link: long-press and screen-reader action
/// open the row's menu while keeping the visible "…" button off touch screens.
#[derive(Clone)]
struct TouchMenuHook {
    enabled: Rc<dyn Fn() -> bool>,
    label: Rc<dyn Fn() -> SharedString>,
    open: Signal<bool>,
}

impl TouchMenuHook {
    fn actions(&self) -> Vec<nsh_core::AccessibilityActionDef> {
        if touch() && (self.enabled)() {
            let text: std::sync::Arc<str> = std::sync::Arc::from((self.label)().as_str());
            vec![
                nsh_core::AccessibilityActionDef {
                    name: std::sync::Arc::from("more"),
                    label: Some(text.clone()),
                },
                nsh_core::AccessibilityActionDef {
                    name: std::sync::Arc::from("longpress"),
                    label: Some(text),
                },
            ]
        } else {
            Vec::new()
        }
    }

    // A hold can land on the button itself or its padding. The button must
    // receive both events, since events do not descend to an inner label.
    fn button(&self) -> View {
        let actions = self.clone();
        let access = self.clone();
        let hold = self.clone();
        view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .accessibility_actions(move || actions.actions())
            .on_accessibility_action(move |name: &str| {
                if (name == "more" || name == "longpress") && (access.enabled)() {
                    access.open.set(true);
                }
            })
            .on_long_press(move |_: &PressEvent| {
                if (hold.enabled)() {
                    hold.open.set(true);
                }
            })
    }

    fn wrap_children(&self, children: Vec<AnyElement>) -> Vec<AnyElement> {
        if !touch() {
            return children;
        }
        let enabled = self.enabled.clone();
        let open = self.open;
        vec![
            view()
                .flex_row()
                .flex_1()
                .min_w_0()
                .self_stretch()
                .items_center()
                .gap_2()
                .on_long_press(move |_: &PressEvent| {
                    if enabled() {
                        open.set(true);
                    }
                })
                .children(children)
                .into_element(),
        ]
    }
}

/// A row's button or link: pressing it goes to `target`.
fn go_button(
    cx: Cx,
    target: impl Fn() -> AppTarget + Copy + 'static,
    label: impl Fn() -> SharedString + Copy + 'static,
    current: impl Fn() -> bool + Copy + 'static,
    class_of: impl Fn() -> Option<SharedString> + Copy + 'static,
    touch_menu: Option<TouchMenuHook>,
    children: impl Fn() -> Vec<AnyElement> + Clone + 'static,
) -> AnyElement {
    // A link where the app gives the target an address (agentui's `href(target)`), else a button.
    let has_href = move || cx.href(&target()).is_some();
    let more = children.clone();
    let tm_link = touch_menu.clone();
    let tm_btn = touch_menu;
    when(has_href, move || {
        let mut el = nsh_base::link()
            .href(move || cx.href(&target()))
            .open_with(nsh_base::LinkOpenWith::App)
            .current(current)
            .accessibility_label(move || Some(label()))
            .on_open(move |_: &SharedString| cx.go(target()))
            .style_with(move |s| row_shadow(s, current()))
            .app_class(class_of);
        if let Some(tm) = tm_link.clone() {
            let tm_a = tm.clone();
            let tm_b = tm.clone();
            el = el
                .accessibility_actions(move || tm_a.actions())
                .on_accessibility_action(move |name: &str| {
                    if (name == "more" || name == "longpress") && (tm_b.enabled)() {
                        tm_b.open.set(true);
                    }
                })
                .children(tm.wrap_children(more()));
        } else {
            el = el.children(more());
        }
        el.into_element()
    })
    .otherwise(move || {
        // agentui's `aria-current="page"`: nsh-base's button has no current state; selected
        // is how it says "the current tab" (React Native's `accessibilityState.selected`).
        if touch()
            && let Some(tm) = &tm_btn
        {
            return tm
                .button()
                .label(label)
                .accessibility_state(move || AccessibilityState {
                    selected: current(),
                    ..AccessibilityState::default()
                })
                .on_press(move |_: &PressEvent| cx.go(target()))
                .style_with(move |s| row_shadow(s, current()))
                .app_class(class_of)
                .children(children())
                .into_element();
        }
        crate::press::button()
            .accessibility_label(move || Some(label()))
            .selected(current)
            .on_press(move || cx.go(target()))
            .style_with(move |s| row_shadow(s, current()))
            .app_class(class_of)
            .children(children())
            .into_element()
    })
    .into_element()
}

fn folder(open: impl Fn() -> bool + 'static) -> AnyElement {
    glyph_stroked(
        move || {
            if open() {
                IconName::FolderOpen
            } else {
                IconName::Folder01
            }
        },
        Some(IconTone::Muted),
        "2",
    )
    .size_4()
    .into_element()
}

/// The status mark at a row's end.
fn status_mark(
    cx: Cx,
    status: impl Fn() -> Option<ConversationStatus> + Copy + 'static,
) -> AnyElement {
    conversation_status_mark()
        .status(status)
        .label(move || {
            let s = status().unwrap_or(ConversationStatus::Unread);
            cx.labels.with(|l| l.status.of(s))
        })
        .into_element()
}

/// A row's menu: on desktop its hover/focus "…" button at the row's end and
/// secondary click; on touch opened by long-pressing the row (or via screen
/// reader actions) with the row's full title at the top of the menu.
#[allow(clippy::too_many_arguments)]
fn row_menu(
    cx: Cx,
    open: Signal<bool>,
    label: impl Fn() -> SharedString + 'static,
    status_hint: impl Fn() -> Option<SharedString> + Copy + 'static,
    full_title: impl Fn() -> SharedString + Copy + 'static,
    title_test_id: SharedString,
    two: bool,
    items: impl Fn() -> Option<AnyElement> + Copy + 'static,
) -> AnyElement {
    let (side, align) = if phone() {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Bottom,
            crate::ui::dropdown_menu::DropdownMenuAlign::End,
        )
    } else {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Right,
            crate::ui::dropdown_menu::DropdownMenuAlign::Start,
        )
    };
    let top = row_action_top(two);
    let trigger: AnyElement = if touch() {
        view()
            .size_6()
            .pointer_events(PointerEvents::None)
            .focusable(false)
            .accessible(false)
            .into_element()
    } else {
        // The row's final column gives way to its hover menu.
        row_action_button(label, IconName::MoreHorizontal, Some(open), || "")
            .tooltip(
                crate::ui::tooltip::tooltip()
                    .disabled(move || open.get() || status_hint().is_none())
                    .child(text(move || status_hint().unwrap_or_default())),
            )
            .into_element()
    };
    let host = view()
        .absolute()
        .size_6()
        .top(px(top))
        .app_class(move || Some(SharedString::from(row_action_end(cx.inset.get(), false))));
    let host = if touch() {
        host.pointer_events(PointerEvents::None)
    } else {
        host
    };
    host.child(
        crate::ui::dropdown_menu::dropdown_menu()
            .side(side)
            .align(align)
            .open(move || Some(open.get()))
            .on_open_change(move |o: &bool| open.set(*o))
            .trigger(trigger)
            .child(dynamic(move || {
                let Some(menu_items) = untracked(items) else {
                    return view().into_element();
                };
                if touch() {
                    let heading = full_title();
                    view()
                        .child(
                            view()
                                .test_id(&format!("sidebar-menu-title:{title_test_id}"))
                                .px_2()
                                .py_1p5()
                                .style_with(move |s| {
                                    if phone() {
                                        s.w_full()
                                    } else {
                                        s.max_w(px(280.0))
                                    }
                                })
                                .child(text(move || heading.clone()).app_class(Some(
                                    SharedString::from("text-xs font-medium text-muted-foreground"),
                                ))),
                        )
                        .child(crate::ui::dropdown_menu::dropdown_menu_separator())
                        .child(menu_items)
                        .into_element()
                } else {
                    menu_items
                }
            })),
    )
    .into_element()
}

/// The row of a heading ("Projects", "Conversations") with the add button.
fn heading_cell(cx: Cx, row: impl Fn() -> Option<Heading> + Copy + 'static) -> AnyElement {
    let projects = move || row().is_some_and(|h| h.section == Section::Projects);
    view()
        .relative()
        .app_class(move || {
            class(&[
                cx.px(),
                if row().is_some_and(|h| h.first) {
                    "pt-2"
                } else {
                    "pt-4"
                },
            ])
        })
        .child(group_label(move || {
            cx.labels.with(|l| {
                if projects() {
                    l.projects.clone()
                } else {
                    l.conversations.clone()
                }
            })
        }))
        .child(when(
            move || row().is_some_and(|h| h.add),
            move || {
                group_action(
                    cx,
                    move || cx.labels.with(|l| l.add_project.clone()),
                    move || None,
                )
            },
        ))
        .into_element()
}

/// A group's add button beside its label: 24pt, its plus on the trailing line.
fn group_action(
    cx: Cx,
    label: impl Fn() -> SharedString + 'static,
    group: impl Fn() -> Option<SharedString> + 'static,
) -> AnyElement {
    crate::press::button()
        .accessibility_label(label)
        .absolute()
        .bottom_1()
        .size_6()
        .items_end()
        .justify_center()
        .rounded(px(crate::theme::number::radius_md()))
        .style_with(move |s| if cx.inset.get() { s.right(px(4.0)) } else { s.right(px(12.0)) })
        .app_class(Some(SharedString::from(
            "pe-1 text-subtle-foreground hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
        )))
        .on_press(move || {
            cx.events
                .emit(AgentAppSidebarEvent::AddProject(untracked(&group)))
        })
        .child(glyph_stroked(|| IconName::PlusSign, None, "2").size(px(14.0)))
        .into_element()
}

/// A group's heading: folds it; its add button.
fn group_cell(cx: Cx, row: impl Fn() -> Option<GroupHead> + Copy + 'static) -> AnyElement {
    let g = move |f: fn(&GroupHead) -> bool| row().is_some_and(|g| f(&g));
    let id = move || row().map(|g| g.id).unwrap_or_default();
    let label = move || {
        row().map_or_else(SharedString::default, |g| match &g.unavailable {
            Some(u) => format!("{} · {u}", g.label).into(),
            None => g.label.clone(),
        })
    };
    view()
        .relative()
        .app_class(move || class(&[cx.px(), if g(|g| g.first) { "pt-2" } else { "pt-4" }]))
        .child(
            crate::press::button()
                .accessibility_label(label)
                .expanded(move || Some(g(|g| g.open)))
                .on_press(move || {
                    let open = untracked(move || g(|g| g.open));
                    crate::shell::motion::animate_fold();
                    cx.fold.set(format!("{}:group", untracked(id)), !open);
                })
                .app_class(move || {
                    class(&[
                        "flex-row h-8 min-w-0 items-center gap-2 rounded-md px-2 text-start text-xs text-muted-foreground outline-none focus-visible:ring-2 ring-sidebar-ring",
                        if g(|g| g.room) { "me-7" } else { "" },
                    ])
                })
                .child(when(
                    move || row().is_some_and(|g| g.icon.is_some()),
                    move || {
                        glyph_stroked(
                            move || row().and_then(|g| g.icon).unwrap_or(IconName::Folder01),
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4()
                    },
                ))
                .child(
                    text(move || row().map(|g| g.label).unwrap_or_default())
                        .min_w_0()
                        .flex_shrink(1.0)
                        .app_class(Some(SharedString::from("truncate")))
                        .child(when(
                            move || row().is_some_and(|g| g.unavailable.is_some()),
                            move || {
                                text(move || {
                                    format!(" · {}", row().and_then(|g| g.unavailable).unwrap_or_default())
                                })
                                .app_class(Some(SharedString::from("text-subtle-foreground")))
                            },
                        )),
                )
                .child(
                    view()
                        .ms(Length::Auto)
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap_2()
                        .child(when(
                            move || row().is_some_and(|g| !g.open && g.status.is_some()),
                            move || status_mark(cx, move || row().and_then(|g| g.status)),
                        ))
                        .child(
                            glyph_stroked(|| IconName::ArrowDown01, None, "2")
                                .size_4()
                                .style_with(move |s| if g(|g| g.open) { s } else { s.rotate(deg(-90.0)) }),
                        ),
                ),
        )
        .child(when(
            move || g(|g| g.add),
            move || {
                group_action(
                    cx,
                    move || {
                        let label = untracked(move || row().map(|g| g.label).unwrap_or_default());
                        cx.labels.with(|l| (l.add_project_in)(label))
                    },
                    move || Some(id()),
                )
            },
        ))
        .into_element()
}

/// The name of a project with its hint, and why it cannot be used.
fn project_name(cx: Cx, row: impl Fn() -> Option<ProjectHead> + Copy + 'static) -> [AnyElement; 2] {
    [
        text(move || row().map(|p| p.name).unwrap_or_default())
            .test_id(&format!(
                "sidebar-project-name:{}",
                untracked(move || row().map(|p| p.id).unwrap_or_default())
            ))
            .min_w_0()
            .flex_shrink(1.0)
            .app_class(Some(SharedString::from("truncate")))
            .child(when(
                move || row().is_some_and(|p| p.hint.is_some()),
                move || {
                    text(move || format!(" {}", row().and_then(|p| p.hint).unwrap_or_default()))
                        .app_class(Some(SharedString::from("text-muted-foreground")))
                },
            ))
            .into_element(),
        when(
            move || row().is_some_and(|p| p.unavailable.is_some()),
            move || {
                view()
                    .test_id(&format!(
                        "sidebar-project-warning:{}",
                        untracked(move || row().map(|p| p.id).unwrap_or_default())
                    ))
                    .flex_row()
                    .flex_shrink_0()
                    .tooltip(crate::ui::tooltip::tooltip().child(text(move || {
                        row().and_then(|p| p.unavailable).unwrap_or_default()
                    })))
                    .label(move || {
                        let r = row().and_then(|p| p.unavailable).unwrap_or_default();
                        cx.labels.with(|l| (l.unavailable)(r))
                    })
                    .role(AccessibilityRole::Image)
                    .child(glyph_stroked(|| IconName::Alert02, Some(IconTone::Muted), "2").size_4())
            },
        )
        .into_element(),
    ]
}

fn project_label(p: &ProjectHead) -> SharedString {
    match &p.hint {
        Some(h) => format!("{} {h}", p.name).into(),
        None => p.name.clone(),
    }
}

/// A project's row: a tree's folds its conversations, a list's goes to its page.
fn project_cell(cx: Cx, row: impl Fn() -> Option<ProjectHead> + Copy + 'static) -> AnyElement {
    let p = move |f: fn(&ProjectHead) -> bool| row().is_some_and(|p| f(&p));
    let id = move || row().map(|p| p.id).unwrap_or_default();
    let status = move || row().and_then(|p| p.status);
    // Its name with its status, as a screen reader hears the row.
    let label = move || {
        row().map_or_else(SharedString::default, |p| {
            let mut s = project_label(&p).to_string();
            if let Some(u) = &p.unavailable {
                s.push(' ');
                s.push_str(&cx.labels.with(|l| (l.unavailable)(u.clone())));
            }
            let shown = if p.tree { !p.open } else { true };
            if let (true, Some(st)) = (shown, p.status) {
                s.push(' ');
                s.push_str(&cx.labels.with(|l| l.status.of(st)));
            }
            s.into()
        })
    };
    let menu_open = signal(false);
    let visible_menu = move || p(|p| p.menu) && !touch();
    let actions = move || p(|p| p.new_here) || visible_menu();
    let room = move || {
        let two_btns = p(|p| p.new_here) && visible_menu();
        if !actions() {
            ""
        } else if touch() {
            // The only visible action shares the conversation mark column.
            "pe-8"
        } else if menu_open.get() {
            if two_btns { "pe-[60px]" } else { "pe-9" }
        } else if two_btns {
            "group-hover:pe-[60px] group-focus-within:pe-[60px]"
        } else {
            "group-hover:pe-9 group-focus-within:pe-9"
        }
    };
    let button_class = move || {
        let tree = p(|p| p.tree);
        let stands = matches!(
            status(),
            Some(
                ConversationStatus::Running
                    | ConversationStatus::Waiting
                    | ConversationStatus::Error
            )
        );
        let room = room();
        class(&[
            ROW,
            row_size(),
            if tree { PROJECT_HEAD } else { "" },
            if tree && !touch() {
                "text-(length:--text-2sm) leading-(--leading-2sm)"
            } else {
                ""
            },
            if p(|p| p.page) { CURRENT } else { "" },
            if p(|p| p.page) && tree {
                "text-sidebar-foreground"
            } else {
                ""
            },
            if tree && !p(|p| p.open) && stands {
                "text-sidebar-foreground"
            } else {
                ""
            },
            room,
        ])
    };
    let count = move || {
        gives_way(
            text(move || row().and_then(|p| p.count).unwrap_or_default())
                .test_id(&format!("sidebar-project-count:{}", untracked(id)))
                .accessible(false)
                .app_class(Some(SharedString::from(ROW_META))),
            actions(),
        )
    };
    let content = move || -> Vec<AnyElement> {
        let [name, unavailable] = project_name(cx, row);
        vec![
            folder(move || p(|p| p.tree && p.open)),
            name,
            unavailable,
            when(
                move || {
                    if p(|p| p.tree) {
                        !p(|p| p.open) && status().is_some()
                    } else {
                        true
                    }
                },
                move || status_mark(cx, status),
            )
            .into_element(),
            when(move || row().is_some_and(|p| p.count.is_some()), count).into_element(),
        ]
    };
    let project_touch_menu = TouchMenuHook {
        enabled: Rc::new(move || p(|p| p.menu)),
        label: Rc::new(move || {
            let name = untracked(move || row().map(|p| project_label(&p)).unwrap_or_default());
            cx.labels.with(|l| (l.project_menu)(name))
        }),
        open: menu_open,
    };
    let tm_tree = project_touch_menu.clone();
    let head = when(
        move || p(|p| p.tree),
        move || {
            let toggle = move || {
                let open = untracked(move || p(|p| p.open));
                crate::shell::motion::animate_fold();
                cx.set_project(untracked(id), !open);
            };
            if touch() {
                return tm_tree
                    .button()
                    .label(label)
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(p(|p| p.open)),
                        ..AccessibilityState::default()
                    })
                    .on_press(move |_: &PressEvent| toggle())
                    .app_class(button_class)
                    .children(content())
                    .into_element();
            }
            crate::press::button()
                .accessibility_label(label)
                .expanded(move || Some(p(|p| p.open)))
                .on_press(toggle)
                .app_class(button_class)
                .children(content())
                .into_element()
        },
    )
    .otherwise(move || {
        go_button(
            cx,
            move || AppTarget {
                project: Some(untracked(id)),
                ..Default::default()
            },
            label,
            move || p(|p| p.page),
            button_class,
            Some(project_touch_menu.clone()),
            content,
        )
    });
    // Row context menu opens the menu (on desktop via secondary click / keyboard,
    // on touch via long-press or contextmenu).
    view()
        .test_id(&format!("sidebar-row:{}", untracked(id)))
        .group()
        .relative()
        .when(touch(), |row| {
            row.on_long_press(move |_: &PressEvent| {
                if p(|p| p.menu) {
                    menu_open.set(true);
                }
            })
        })
        .on_context_menu(move |_e: &nsh_core::ContextMenuEvent| {
            if p(|p| p.menu) {
                menu_open.set(true);
            }
        })
        .app_class(move || {
            class(&[
                cx.px(),
                if p(|p| p.tree) && !p(|p| p.first) {
                    "mt-4"
                } else {
                    ""
                },
            ])
        })
        .child(head)
        .child(when(
            move || p(|p| p.new_here),
            move || {
                row_action(
                    cx,
                    move || {
                        let name =
                            untracked(move || row().map(|p| project_label(&p)).unwrap_or_default());
                        cx.labels.with(|l| (l.new_conversation_in)(name))
                    },
                    IconName::PencilEdit02,
                    untracked(move || p(|p| p.menu)) && !touch(),
                    false,
                )
                .on_press(move || {
                    cx.events
                        .emit(AgentAppSidebarEvent::NewConversation(Some(untracked(id))));
                    if let Some(s) = cx.sidebar {
                        (s.set_open_mobile.get())(false);
                    }
                })
            },
        ))
        .child(when(
            move || p(|p| p.menu),
            move || {
                row_menu(
                    cx,
                    menu_open,
                    move || {
                        let name =
                            untracked(move || row().map(|p| project_label(&p)).unwrap_or_default());
                        cx.labels.with(|l| (l.project_menu)(name))
                    },
                    move || None,
                    move || row().map(|p| project_label(&p)).unwrap_or_default(),
                    untracked(id),
                    false,
                    move || {
                        let renderer = cx.props.project_menu.get()?;
                        let id = id();
                        let project = find_project(&cx.props, &id)?;
                        Some(
                            renderer
                                .render(format!("project:{id}"), project)
                                .into_element(),
                        )
                    },
                )
            },
        ))
        .into_element()
}

fn find_project(props: &Data, id: &str) -> Option<AppSidebarProject> {
    let own = props.projects.with_untracked(|p| {
        p.as_ref()
            .and_then(|p| p.iter().find(|p| p.id == id).cloned())
    });
    own.or_else(|| {
        props.groups.with_untracked(|g| {
            g.as_ref()?
                .iter()
                .flat_map(|g| g.projects.iter())
                .find(|p| p.id == id)
                .cloned()
        })
    })
}

fn find_conversation(props: &Data, id: &str) -> Option<AppConversation> {
    fn find(list: &[AppConversation], id: &str) -> Option<AppConversation> {
        list.iter().find_map(|c| {
            if c.id == id {
                Some(c.clone())
            } else {
                find(&c.children, id)
            }
        })
    }
    let in_projects = |ps: &[AppSidebarProject]| ps.iter().find_map(|p| find(&p.conversations, id));
    props
        .projects
        .with_untracked(|p| p.as_deref().and_then(in_projects))
        .or_else(|| {
            props
                .conversations
                .with_untracked(|c| c.as_deref().and_then(|c| find(c, id)))
        })
        .or_else(|| {
            props.groups.with_untracked(|g| {
                g.as_ref()?
                    .iter()
                    .find_map(|g| in_projects(&g.projects).or_else(|| find(&g.conversations, id)))
            })
        })
}

/// A conversation's row: its icon, title (and second line), status, mark
/// and time; its fold over its icon where it has its own; its menu.
fn line_cell(cx: Cx, row: impl Fn() -> Option<Line> + Copy + 'static) -> AnyElement {
    let l = move |f: fn(&Line) -> bool| row().is_some_and(|l| f(&l));
    let id = move || row().map(|l| l.id).unwrap_or_default();
    let active = computed(move || {
        cx.current
            .with(|current| current.as_ref().and_then(|c| c.conversation.as_ref()) == Some(&id()))
    });
    let depth = move || row().map_or(0, |l| l.depth);
    let more = move || row().and_then(|l| l.more).unwrap_or(0);
    let hidden = move || {
        row().map_or(0, |l| {
            if l.parent && !l.open {
                l.descendants
            } else {
                0
            }
        })
    };
    let own_status = move || row().and_then(|l| l.status);
    let folded_status = move || row().and_then(|l| l.folded_status);
    let status = move || own_status().or_else(folded_status);
    let status_from_child = move || own_status().is_none() && folded_status().is_some();
    let status_word = move |st: ConversationStatus| {
        if status_from_child() {
            cx.labels.with(|x| x.subconversation_status.of(st))
        } else {
            cx.labels.with(|x| x.status.of(st))
        }
    };
    let two = move || l(|l| l.detail.is_some());
    let has_drawn = move || l(|l| l.drawn_icon) && cx.props.render_icon.with(Option::is_some);
    let has_icon = move || has_drawn() || l(|l| l.icon.is_some());
    let has_fold = move || l(|l| l.parent && l.more.is_none());
    let label = move || {
        row().map_or_else(SharedString::default, |l| {
            let mut s = l.title.to_string();
            let h = if l.parent && !l.open {
                l.descendants
            } else {
                0
            };
            if h > 0 {
                s.push_str(", ");
                s.push_str(&cx.labels.with(|x| (x.child_count)(f64::from(h))));
            }
            if let Some(st) = l.status {
                s.push(' ');
                s.push_str(&cx.labels.with(|x| x.status.of(st)));
            } else if let Some(st) = l.folded_status {
                s.push(' ');
                s.push_str(&cx.labels.with(|x| x.subconversation_status.of(st)));
            }
            s.into()
        })
    };
    // Where it is in the row: past the project's icon, a level in, or two lines.
    let menu_open = signal(false);
    let button_class = move || {
        let d = depth();
        let stands = matches!(
            status(),
            Some(
                ConversationStatus::Running
                    | ConversationStatus::Waiting
                    | ConversationStatus::Error
            )
        );
        class(&[
            ROW,
            if two() {
                match idiom() {
                    Idiom::Desktop => "h-auto items-start py-1",
                    _ => "h-auto items-start py-2",
                }
            } else {
                row_size()
            },
            if two() && phone() {
                "text-base"
            } else if two() {
                "text-sm"
            } else {
                ""
            },
            // A fold replaces an icon on hover. Without an icon it needs
            // its own leading slot, independent of the tree indentation.
            if !has_icon() && (has_fold() || (d == 0 && l(|l| l.nested))) {
                "ps-8"
            } else if d > 0 {
                "ps-2"
            } else {
                ""
            },
            if active.get() { CURRENT } else { "" },
            if stands {
                "text-sidebar-foreground"
            } else {
                ""
            },
        ])
    };
    let line_box = move || {
        if two() {
            "flex h-6 items-center"
        } else {
            "flex items-center"
        }
    };
    let content = move || -> Vec<AnyElement> {
        vec![
            when(has_icon, move || {
                let icon: AnyElement = when(has_drawn, move || {
                    let el = view()
                        .size_4()
                        .items_center()
                        .justify_center()
                        .test_id(&format!("sidebar-icon:{}", untracked(id)))
                        .child(dynamic(move || {
                            let render = cx.props.render_icon.get()?;
                            let cid = id();
                            let conv = find_conversation(&cx.props, &cid)?;
                            Some(render.render(SharedString::from(format!("icon:{cid}")), conv))
                        }));
                    if untracked(has_fold) && !touch() {
                        el.group_hover(|s| s.opacity(0.0)).into_element()
                    } else {
                        el.into_element()
                    }
                })
                .otherwise(move || {
                    let icon = glyph_stroked(
                        move || row().and_then(|l| l.icon).unwrap_or(IconName::Folder01),
                        Some(IconTone::Muted),
                        "2",
                    )
                    .size_4()
                    .test_id(&format!("sidebar-icon:{}", untracked(id)));
                    if untracked(has_fold) && !touch() {
                        icon.group_hover(|s| s.opacity(0.0)).into_element()
                    } else {
                        icon.into_element()
                    }
                })
                .into_element();
                view()
                    .flex_shrink_0()
                    .app_class(move || class(&[line_box()]))
                    .child(icon)
            })
            .into_element(),
            view()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(
                    view()
                        .flex_row()
                        .min_w_0()
                        .overflow_hidden()
                        .items_center()
                        .gap_1()
                        .app_class(move || class(&[if two() { "h-6" } else { "" }]))
                        .child(
                            text(move || row().map(|l| l.title).unwrap_or_default())
                                .test_id(&format!("sidebar-title:{}", untracked(id)))
                                .min_w_0()
                                .flex_shrink(1.0)
                                .app_class(Some(SharedString::from("truncate"))),
                        )
                        .child(when(
                            move || hidden() > 0,
                            move || {
                                text(move || format!("+{}", hidden()))
                                    .accessible(false)
                                    .flex_shrink_0()
                                    .app_class(Some(SharedString::from(
                                        "text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground",
                                    )))
                            },
                        )),
                )
                .child(when(two, move || {
                    text(move || row().and_then(|l| l.detail).unwrap_or_default())
                        .min_w_0()
                        .app_class(Some(SharedString::from(if touch() {
                            "h-4 truncate text-xs text-subtle-foreground"
                        } else {
                            "h-4 truncate text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground"
                        })))
                }))
                .into_element(),
            {
                let has_menu_hover = untracked(move || l(|l| l.menu)) && !touch();
                let has_time = move || cx.columns.get().time > 0.0;
                let has_mark = move || cx.columns.get().mark;
                let status_slot = view()
                    .test_id(&format!("sidebar-status:{}", untracked(id)))
                    .size_4()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(when(
                        move || status().is_some(),
                        move || {
                            conversation_status_mark()
                                .status(status)
                                .label(move || {
                                    status_word(status().unwrap_or(ConversationStatus::Unread))
                                })
                        },
                    ));
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .app_class(move || class(&[if two() { "h-6" } else { "" }]))
                    .child(when(
                        move || more() > 0,
                        move || {
                            // Leave room for the separate disclosure button before the status.
                            view()
                                .flex_row()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .opacity(0.0)
                                .pointer_events(PointerEvents::None)
                                .accessible(false)
                                .app_class(move || {
                                    class(&[
                                        "gap-0.5 px-1 text-xs h-4",
                                        if touch() { "min-w-11" } else { "min-w-8" },
                                    ])
                                })
                                .child(view().size(px(14.0)).flex_shrink_0())
                                .child(text(move || more().to_string()).accessible(false))
                        },
                    ))
                    .child(fade_for_menu(status_slot, has_menu_hover, menu_open, move || {
                        !has_time() && !has_mark()
                    }))
                    .child(when(has_mark, move || {
                        let slot = view().size_4().flex_shrink_0().child(when(
                            move || l(|l| l.mark.is_some()),
                            move || {
                                glyph_stroked(
                                    move || row().and_then(|l| l.mark).map_or(IconName::Folder01, |m| m.0),
                                    Some(IconTone::Muted),
                                    "2",
                                )
                                .size_4()
                                .test_id(&format!("sidebar-mark:{}", untracked(id)))
                                .accessible(true)
                                .role(AccessibilityRole::Image)
                                .label(move || row().and_then(|l| l.mark).map(|m| m.1).unwrap_or_default())
                            },
                        ));
                        fade_for_menu(slot, has_menu_hover, menu_open, move || !has_time())
                    }))
                    .child(when(has_time, move || {
                        let slot = view()
                            .test_id(&format!("sidebar-time:{}", untracked(id)))
                            .w(move || px(cx.columns.get().time))
                            .h_4()
                            .flex_shrink_0()
                            .child(
                                text(move || row().and_then(|l| l.time).unwrap_or_default())
                                    .accessible(false)
                                    .number_of_lines(1)
                                    .app_class(Some(SharedString::from(ROW_TIME))),
                            );
                        fade_for_menu(slot, has_menu_hover, menu_open, || true)
                    }))
                    .into_element()
            },
        ]
    };
    let target = move || AppTarget {
        conversation: Some(untracked(id)),
        ..Default::default()
    };
    let line_touch_menu = TouchMenuHook {
        enabled: Rc::new(move || l(|l| l.menu)),
        label: Rc::new(move || {
            let title = untracked(move || row().map(|l| l.title).unwrap_or_default());
            cx.labels.with(|x| (x.conversation_menu)(title))
        }),
        open: menu_open,
    };
    view()
        .test_id(&format!("sidebar-row:{}", untracked(id)))
        .group()
        .relative()
        .when(touch(), |row| {
            row.on_long_press(move |_: &PressEvent| {
                if l(|l| l.menu) {
                    menu_open.set(true);
                }
            })
        })
        .on_context_menu(move |_e: &nsh_core::ContextMenuEvent| {
            if l(|l| l.menu) {
                menu_open.set(true);
            }
        })
        .app_class(move || class(&[cx.px()]))
        // A level in past the list's own `px-2` (beside a flat sidebar), which a
        // start padding of its own would replace.
        .style_with(move |s| {
            let own = if cx.inset.get() { 0.0 } else { 8.0 };
            s.ps(px(own + f32::from(depth()) * 24.0))
        })
        .child(branch_lines_of(
            depth,
            move || row().map_or(0, |l| l.rails),
            move || row().and_then(|l| l.branch),
            move || l(|l| l.stem),
            two,
            untracked(id),
            move || if cx.inset.get() { 0.0 } else { 8.0 },
        ))
        .child(go_button(
            cx,
            target,
            label,
            move || active.get(),
            button_class,
            Some(line_touch_menu),
            content,
        ))
        .child(when(move || more() > 0, move || {
            let open = move || l(|l| l.open);
            crate::press::button()
                .test_id(&format!("sidebar-more:{}", untracked(id)))
                .accessibility_label(move || {
                    cx.labels.with(|x| {
                        SharedString::from(
                            x.more_conversations.replace("{n}", &more().to_string()),
                        )
                    })
                })
                .expanded(move || Some(open()))
                .on_press(move || {
                    let next = !untracked(open);
                    crate::shell::motion::animate_fold();
                    cx.fold.set(format!("{}:more", untracked(id)), next);
                })
                .absolute()
                .style_with(move |s| {
                    s.top(px(if touch() {
                        if two() { 2.0 } else { 0.0 }
                    } else if two() {
                        4.0
                    } else {
                        2.0
                    }))
                })
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                // The end inset includes the status and its gap. Allow
                // for the optional mark and time in either writing direction.
                .me(move || px(cx.columns.get().after_status()))
                .app_class(move || {
                    class(&[
                        "gap-0.5 px-1 rounded-md text-xs text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
                        if touch() {
                            "min-w-11 h-11"
                        } else {
                            "min-w-8 h-7"
                        },
                        if cx.inset.get() { "end-8" } else { "end-10" },
                    ])
                })
                .child(
                    glyph_stroked(
                        move || {
                            if open() {
                                IconName::ArrowDown01
                            } else {
                                IconName::ArrowRight01
                            }
                        },
                        None,
                        "2",
                    )
                    .size(px(14.0)),
                )
                .child(text(move || more().to_string()).accessible(false))
        }))
        .child(when(
            move || l(|l| l.menu),
            move || {
                row_menu(
                    cx,
                    menu_open,
                    move || {
                        let title = untracked(move || row().map(|l| l.title).unwrap_or_default());
                        cx.labels.with(|x| (x.conversation_menu)(title))
                    },
                    move || status().map(status_word),
                    move || row().map(|l| l.title).unwrap_or_default(),
                    untracked(id),
                    untracked(two),
                    move || {
                        let renderer = cx.props.conversation_menu.get()?;
                        let id = id();
                        let c = find_conversation(&cx.props, &id)?;
                        Some(renderer.render(format!("conversation:{id}"), c).into_element())
                    },
                )
            },
        ))
        .child(when(
            has_fold,
            move || {
                let fold = crate::press::button()
                    .accessibility_label(move || {
                        let (title, n, open) = row().map_or_else(Default::default, |l| {
                            (l.title, f64::from(l.descendants), l.open)
                        });
                        cx.labels.with(|x| {
                            if open {
                                (x.hide_children)(title, n)
                            } else {
                                (x.show_children)(title, n)
                            }
                        })
                    })
                    .expanded(move || Some(l(|l| l.open)))
                    .on_press(move || {
                        let open = untracked(move || l(|l| l.open));
                        crate::shell::motion::animate_fold();
                        cx.fold.set(format!("{}:children", untracked(id)), !open);
                    })
                    .absolute()
                    .size_6()
                    .items_center()
                    .justify_center()
                    .rounded(px(crate::theme::number::radius_md()))
                    .app_class(Some(SharedString::from(
                        "text-muted-foreground hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
                    )))
                    .style_with(move |s| {
                        let start = if depth() > 0 { 2.0 } else { 4.0 }
                            + f32::from(depth()) * 24.0
                            + if cx.inset.get() { 0.0 } else { 8.0 };
                        s.left(px(start)).top(px(row_action_top(two())))
                    })
                    .child(glyph_stroked(
                        move || if l(|l| l.open) { IconName::ArrowDown01 } else { IconName::ArrowRight01 },
                        None,
                        "2",
                    )
                    .size(px(14.0)));
                // Over its icon: shown where the pointer or the keys are on the row.
                // On touch, keep the 44pt tap target over the icon without drawing the
                // chevron on top of the conversation icon.
                if untracked(has_icon) {
                    if touch() {
                        fold.opacity(0.0)
                            .focus_visible(|s| s.opacity(1.0))
                            .hit_slop(px(10.0))
                    } else {
                        fold.opacity(0.0)
                            .group_hover(|s| s.opacity(1.0))
                            .focus_visible(|s| s.opacity(1.0))
                    }
                } else if touch() {
                    fold.hit_slop(px(10.0))
                } else {
                    fold
                }
            },
        ))
        .into_element()
}

/// Tree connector stroke width: 1.5pt snapped to whole device pixels so filled
/// rails, horizontal stubs, and bordered elbows share identical thickness across
/// 1x, 2x, 2.625x, and 3x displays without subpixel seams or alpha doubling.
fn tree_stroke() -> f32 {
    let ratio = pixel_ratio().max(1.0);
    (1.5 * ratio).round().max(1.0) / ratio
}

/// Height from a row's top edge to the bottom of its branch horizontal stroke.
fn branch_elbow_height(two: bool) -> f32 {
    if two {
        if touch() { 20.0 } else { 16.0 }
    } else if touch() {
        22.0
    } else {
        16.0
    }
}

/// Vertical start of an expanded parent row's downward connector stem: leaves a
/// 2pt gap below the 16pt icon box and runs flush to the row's bottom edge.
fn parent_stem_top(two: bool) -> f32 {
    if two {
        if touch() { 30.0 } else { 26.0 }
    } else if touch() {
        32.0
    } else {
        26.0
    }
}

/// Tree connectors for a sidebar row: ancestor pass-through rails, this row's
/// own branch (`├` as one continuous vertical rail plus a non-overlapping
/// horizontal stub; `└` as a single rounded elbow), and for an expanded parent
/// row a downward stem from below its icon to the row's bottom edge.
#[allow(clippy::too_many_arguments)]
fn branch_lines_of(
    depth: impl Fn() -> u8 + Copy + 'static,
    rails: impl Fn() -> u32 + Copy + 'static,
    branch: impl Fn() -> Option<Branch> + Copy + 'static,
    parent_open: impl Fn() -> bool + Copy + 'static,
    two: impl Fn() -> bool + Copy + 'static,
    branch_id: SharedString,
    own: impl Fn() -> f32 + Copy + 'static,
) -> AnyElement {
    let line_x = move |n: u8| own() + f32::from(n) * 24.0 - 8.0;
    let level = move |n: u8, id: SharedString| {
        // The line of level n: 8pt before the start of that level's rows.
        view()
            .test_id(&format!("sidebar-rail:{id}:{n}"))
            .absolute()
            .top_0()
            .bottom_0()
            .accessible(false)
            .app_class(Some(SharedString::from("bg-sidebar-tree")))
            .style_with(move |s| s.left(px(line_x(n))).w(px(tree_stroke())))
    };
    let stem_id = branch_id.clone();
    let mid_id = branch_id.clone();
    let last_id = branch_id.clone();
    let rail_id = branch_id;
    view()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .child(when(
            move || depth() > 0,
            move || {
                let mut parts: Vec<AnyElement> = (1..8u8)
                    .map(|n| {
                        let id = rail_id.clone();
                        when(
                            move || n < depth() && rails() & (1 << n) != 0,
                            move || level(n, id.clone()),
                        )
                        .into_element()
                    })
                    .collect();
                // ├: one full-height vertical rail plus a horizontal stub starting strictly
                // after the rail's right edge so semi-transparent colors never double-paint.
                let mid_id = mid_id.clone();
                parts.push(
                    when(
                        move || branch() == Some(Branch::Middle),
                        move || {
                            let id = mid_id.clone();
                            vec![
                                view()
                                    .test_id(&format!("sidebar-branch-rail:{id}"))
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .accessible(false)
                                    .app_class(Some(SharedString::from("bg-sidebar-tree")))
                                    .style_with(move |s| {
                                        s.left(px(line_x(depth()))).w(px(tree_stroke()))
                                    })
                                    .into_element(),
                                view()
                                    .test_id(&format!("sidebar-branch:{id}"))
                                    .absolute()
                                    .accessible(false)
                                    .app_class(Some(SharedString::from("bg-sidebar-tree")))
                                    .style_with(move |s| {
                                        let stroke = tree_stroke();
                                        let h = branch_elbow_height(two());
                                        s.left(px(line_x(depth()) + stroke))
                                            .top(px(h - stroke))
                                            .w(px((8.0 - stroke).max(0.0)))
                                            .h(px(stroke))
                                    })
                                    .into_element(),
                            ]
                        },
                    )
                    .into_element(),
                );
                // └: single element with left + bottom border and rounded bottom-left corner.
                let last_id = last_id.clone();
                parts.push(
                    when(
                        move || branch() == Some(Branch::Last),
                        move || {
                            let id = last_id.clone();
                            view()
                                .test_id(&format!("sidebar-branch:{id}"))
                                .absolute()
                                .top_0()
                                .w_2()
                                .accessible(false)
                                .border_l(move || px(tree_stroke()))
                                .border_b(move || px(tree_stroke()))
                                .app_class(Some(SharedString::from(
                                    "border-sidebar-tree rounded-bl-md",
                                )))
                                .style_with(move |s| {
                                    s.left(px(line_x(depth())))
                                        .h(px(branch_elbow_height(two())))
                                })
                        },
                    )
                    .into_element(),
                );
                parts
            },
        ))
        // Expanded parent row: downward stem from below the parent's icon to the
        // bottom edge of the row so the first child's line meets it seamlessly.
        .child(when(parent_open, move || {
            let id = stem_id.clone();
            view()
                .test_id(&format!("sidebar-branch-stem:{id}"))
                .absolute()
                .bottom_0()
                .accessible(false)
                .app_class(Some(SharedString::from("bg-sidebar-tree")))
                .style_with(move |s| {
                    s.left(px(line_x(depth().saturating_add(1))))
                        .top(px(parent_stem_top(two())))
                        .w(px(tree_stroke()))
                })
        }))
        .into_element()
}

/// "N completed" toggle row for collapsed completed child conversations.
fn completed_toggle_cell(
    cx: Cx,
    row: impl Fn() -> Option<CompletedToggle> + Copy + 'static,
) -> AnyElement {
    let parent = move || row().map(|t| t.parent).unwrap_or_default();
    let depth = move || row().map_or(1, |t| t.depth);
    let open = move || row().is_some_and(|t| t.open);
    let label = move || {
        let count = row().map_or(0, |t| t.count);
        cx.labels
            .with(|l| SharedString::from(l.completed_children.replace("{n}", &count.to_string())))
    };
    let parent_id = untracked(parent);
    view()
        .test_id(&format!("sidebar-completed-row:{parent_id}"))
        .relative()
        .app_class(move || class(&[cx.px()]))
        .style_with(move |s| {
            let own = if cx.inset.get() { 0.0 } else { 8.0 };
            s.ps(px(own + f32::from(depth()) * 24.0))
        })
        .child(branch_lines_of(
            depth,
            move || row().map_or(0, |t| t.rails),
            move || row().map(|t| t.branch),
            || false,
            || false,
            SharedString::from(format!("completed:{parent_id}")),
            move || if cx.inset.get() { 0.0 } else { 8.0 },
        ))
        .child(
            crate::press::button()
                .test_id(&format!("sidebar-completed-toggle:{parent_id}"))
                .accessibility_label(label)
                .expanded(move || Some(open()))
                .on_press(move || {
                    let is_open = untracked(open);
                    crate::shell::motion::animate_fold();
                    cx.fold
                        .set(format!("{}:completed", untracked(parent)), !is_open);
                })
                .app_class(move || class(&[ROW, row_size(), "ps-2 text-muted-foreground"]))
                .child(
                    glyph_stroked(
                        move || {
                            if open() {
                                IconName::ArrowDown01
                            } else {
                                IconName::ArrowRight01
                            }
                        },
                        Some(IconTone::Muted),
                        "2",
                    )
                    .size_4()
                    .flex_shrink_0(),
                )
                .child(
                    text(label)
                        .min_w_0()
                        .flex_shrink(1.0)
                        .app_class(Some(SharedString::from("truncate"))),
                ),
        )
        .into_element()
}

/// "Show all (N)".
fn show_all_cell(cx: Cx, row: impl Fn() -> Option<ShowAll> + Copy + 'static) -> AnyElement {
    let label = move || {
        let total = row().map_or(0.0, |s| s.total);
        cx.labels.with(|l| (l.show_all)(total))
    };
    let here = move || row().is_some_and(|s| s.here);
    view()
        .app_class(move || class(&[cx.px()]))
        .child(go_button(
            cx,
            move || untracked(row).map(|s| s.target).unwrap_or_default(),
            label,
            here,
            move || {
                class(&[
                    ROW,
                    row_size(),
                    if row().is_some_and(|s| s.nested) {
                        "ps-8"
                    } else {
                        ""
                    },
                    if here() { CURRENT } else { "" },
                ])
            },
            None,
            move || {
                vec![
                    text(label)
                        .min_w_0()
                        .flex_shrink(1.0)
                        .app_class(Some(SharedString::from("truncate")))
                        .into_element(),
                ]
            },
        ))
        .into_element()
}

/// An empty list's words.
fn note_cell(cx: Cx, row: impl Fn() -> Option<Note> + Copy + 'static) -> AnyElement {
    view()
        .test_id(&format!(
            "sidebar-empty:{}",
            untracked(move || row().map(|n| n.of).unwrap_or_default())
        ))
        .app_class(move || class(&[cx.px()]))
        .child(
            text(move || {
                let kind = row().map(|n| n.kind);
                cx.labels.with(|l| match kind {
                    Some(NoteKind::GroupEmpty) => l.group_empty.clone(),
                    _ => l.no_conversations.clone(),
                })
            })
            .app_class(move || {
                class(&[
                    "flex items-center text-subtle-foreground",
                    row_size(),
                    if row().is_some_and(|n| n.nested) {
                        "ps-8"
                    } else {
                        "px-2"
                    },
                ])
            }),
        )
        .into_element()
}

/// Which kind of row a cell shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading,
    Group,
    Project,
    Line,
    ShowAll,
    Note,
    CompletedToggle,
    None,
}

fn kind(row: Option<&Row>) -> Kind {
    match row {
        Some(Row::Heading(_)) => Kind::Heading,
        Some(Row::Group(_)) => Kind::Group,
        Some(Row::Project(_)) => Kind::Project,
        Some(Row::Line(_)) => Kind::Line,
        Some(Row::ShowAll(_)) => Kind::ShowAll,
        Some(Row::Note(_)) => Kind::Note,
        Some(Row::CompletedToggle(_)) => Kind::CompletedToggle,
        None => Kind::None,
    }
}

/// A cell of the list: the row at its position, read through a memo of it
/// (an equal row wakes nothing), drawn by its kind.
fn cell(cx: Cx, rows: Memo<Vec<Row>>, at: Position) -> AnyElement {
    let row = computed(move || rows.with(|r| r.get(at.index()).cloned()));
    // A recycled slot may receive another row of the same kind. Rebind
    // mount-time IDs and local state only when its identity changes.
    let identity = computed(move || row.with(|r| (kind(r.as_ref()), r.as_ref().map(Row::key))));
    macro_rules! of {
        ($v:ident) => {
            move || {
                row.with(|r| {
                    if let Some(Row::$v(x)) = r {
                        Some(x.clone())
                    } else {
                        None
                    }
                })
            }
        };
    }
    dynamic(move || match identity.get().0 {
        Kind::Heading => untracked(|| heading_cell(cx, of!(Heading))),
        Kind::Group => untracked(|| group_cell(cx, of!(Group))),
        Kind::Project => untracked(|| project_cell(cx, of!(Project))),
        Kind::Line => untracked(|| line_cell(cx, of!(Line))),
        Kind::ShowAll => untracked(|| show_all_cell(cx, of!(ShowAll))),
        Kind::Note => untracked(|| note_cell(cx, of!(Note))),
        Kind::CompletedToggle => untracked(|| completed_toggle_cell(cx, of!(CompletedToggle))),
        Kind::None => view().into_element(),
    })
}

/// agentui's `AgentAppSidebar`: its name and a new conversation, a search
/// row with its keys, then its projects and conversations (`list`: flat,
/// to their pages; `tree`: each opening to its latest conversations), by
/// group with more than one of `groups`.
#[component]
pub fn AgentAppSidebar(
    props: AgentAppSidebarProps,
    cx: Scope<AgentAppSidebarEvent>,
) -> impl IntoElement {
    let fold = use_fold_store();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let labels = computed(move || props.labels.get());
    let grouping = signal(untracked(|| props.default_group_by.get()));
    let group_by = computed(move || props.group_by.get().unwrap_or_else(|| grouping.get()));
    let can_group = computed(move || {
        props
            .groups
            .with(|g| g.as_ref().is_some_and(|g| g.len() > 1))
    });
    let grouped =
        computed(move || can_group.get() && group_by.get() == AgentAppSidebarGroupBy::Group);
    let inset = signal(false);
    // Project names: one O(n) pass per change of the projects (agentui's memo).
    let names = computed(move || {
        props.projects.with(|p| {
            props
                .groups
                .with(|g| model::names(p.as_deref(), g.as_deref(), grouped.get()))
        })
    });
    let interaction = Interaction {
        owner: Owner::current(),
        over: signal(false),
        down: signal(false),
        recent: signal(false),
        timer: stored(None),
        pressed: stored(None),
    };
    let held = computed(move || {
        interaction.over.get() || interaction.down.get() || interaction.recent.get()
    });
    // Going to a visible row only changes its highlight. Keep the original
    // path and recent slots until release. External navigation must still
    // reveal a hidden destination.
    let path = stored(None::<AppCurrent>);
    let layout_current = computed(move || {
        let current = props.current.get();
        if props.compact_children.get() && held.get() {
            if let Some(id) = current.as_ref().and_then(|c| c.conversation.as_ref())
                && interaction
                    .pressed
                    .with(|pressed| pressed.as_ref() == Some(id))
            {
                return path.get();
            }
        } else {
            interaction.pressed.replace(None);
        }
        path.replace(current.clone());
        current
    });
    let placement = stored(std::cell::RefCell::new(model::ChildLayout::default()));
    let rows = computed(move || {
        let fold_of = |key: &str, d: bool| fold.open(key, d);
        props.projects.with(|projects| {
            props.groups.with(|groups| {
                props.conversations.with(|conversations| {
                    layout_current.with(|current| {
                        props.projects_open.with(|open| {
                            props.conversations_target.with(|target| {
                                let input = model::Input {
                                    projects: projects.as_deref(),
                                    groups: groups.as_deref(),
                                    conversations: conversations.as_deref(),
                                    conversation_count: props.conversation_count.get(),
                                    conversations_target: target,
                                    grouped: grouped.get(),
                                    tree: props.layout.get() == AgentAppSidebarLayout::Tree,
                                    shown: props.shown.get(),
                                    current: current.as_ref(),
                                    projects_open: open.as_deref(),
                                    default_open: props.default_projects_open.get(),
                                    fold: &fold_of,
                                    new_conversation: props.new_conversations.get(),
                                    addable: props.addable.get(),
                                    project_menu: props.project_menu.with(Option::is_some),
                                    conversation_menu: props
                                        .conversation_menu
                                        .with(Option::is_some),
                                    collapse_completed_children: props
                                        .collapse_completed_children
                                        .get(),
                                    compact: None,
                                };
                                names.with(|n| {
                                    if !props.compact_children.get() {
                                        return model::rows(&input, n);
                                    }
                                    placement.with(|state| {
                                        let mut layout = state.borrow_mut();
                                        layout.update(
                                            &input,
                                            held.get(),
                                            nsh_core::time::unix_ms(),
                                        );
                                        model::rows(
                                            &model::Input {
                                                compact: Some(&layout),
                                                ..input
                                            },
                                            n,
                                        )
                                    })
                                })
                            })
                        })
                    })
                })
            })
        })
    });
    // Arriving somewhere opens what holds it (agentui's effects on `arrived`).
    let arrived = stored(None::<AppCurrent>);
    effect(move || {
        let current = layout_current.get();
        if arrived.with(|a| *a == current) {
            return;
        }
        arrived.replace(current.clone());
        untracked(|| {
            let (projects, parents) = props.projects.with(|p| {
                props.groups.with(|g| {
                    props.conversations.with(|c| {
                        let fold_of = |key: &str, d: bool| fold.open(key, d);
                        let target = AppTarget::default();
                        let input = model::Input {
                            projects: p.as_deref(),
                            groups: g.as_deref(),
                            conversations: c.as_deref(),
                            conversation_count: None,
                            conversations_target: &target,
                            grouped: false,
                            tree: true,
                            shown: 0.0,
                            current: current.as_ref(),
                            projects_open: None,
                            default_open: true,
                            fold: &fold_of,
                            new_conversation: false,
                            addable: false,
                            project_menu: false,
                            conversation_menu: false,
                            collapse_completed_children: false,
                            compact: None,
                        };
                        model::arrivals(&input)
                    })
                })
            });
            let controlled = |id: &SharedString| {
                props.projects_open.with(|o| {
                    o.as_ref()
                        .and_then(|o| o.iter().find(|o| &o.project == id).map(|o| o.open))
                })
            };
            for id in projects {
                let open = controlled(&id).unwrap_or_else(|| {
                    fold.open(&format!("{id}:project"), props.default_projects_open.get())
                });
                if !open {
                    fold.set(format!("{id}:project"), true);
                    cx.emit(AgentAppSidebarEvent::ProjectOpenChange(id, true));
                }
            }
            if !props.compact_children.get() {
                for id in parents {
                    fold.set(format!("{id}:children"), true);
                }
            }
        });
    });
    let c = Cx {
        columns: computed(move || rows.with(|rows| RowColumns::for_rows(rows))),
        interaction,
        current: props.current,
        props: Data {
            href: props.href,
            projects: props.projects,
            groups: props.groups,
            conversations: props.conversations,
            project_menu: props.project_menu,
            conversation_menu: props.conversation_menu,
            render_icon: props.render_icon,
        },
        events: cx,
        labels,
        inset: computed(move || inset.get()),
        fold,
        sidebar,
    };
    let keys = move || rows.with(|r| r.iter().map(Row::key).collect::<Vec<_>>());
    let list = page_list(move || rows.with(Vec::len), move |at| cell(c, rows, at))
        .test_id("sidebar-conversations")
        .on_scroll(move |_: &ScrollEvent| interaction.pause())
        .keys(keys)
        .estimated_item_size(px(if touch() { 44.0 } else { 32.0 }))
        .flex_1()
        .min_h_0()
        .footer(view().h_2());
    // The project of where the reader is, for a new conversation from the top.
    let current_project = move || {
        if props.new_conversation_project.get() == AgentAppSidebarNewConversationProject::None {
            return None;
        }
        let current = props.current.get()?;
        if let Some(p) = current.project {
            return Some(p);
        }
        let conversation = current.conversation.as_deref();
        let held = |p: &AppSidebarProject| model::holds(&p.conversations, conversation);
        props
            .projects
            .with(|ps| {
                ps.as_ref()
                    .and_then(|ps| ps.iter().find(|p| held(p)).map(|p| p.id.clone()))
            })
            .or_else(|| {
                props.groups.with(|g| {
                    g.as_ref()?
                        .iter()
                        .flat_map(|g| g.projects.iter())
                        .find(|p| held(p))
                        .map(|p| p.id.clone())
                })
            })
    };
    let tabs = move || {
        when(can_group, move || {
            view()
                .py_2()
                .app_class(move || class(&[if inset.get() { "" } else { "px-2" }]))
                .child(
                    crate::ui::tabs::tabs()
                        .value(move || {
                            Some(SharedString::from(match group_by.get() {
                                AgentAppSidebarGroupBy::Project => "project",
                                AgentAppSidebarGroupBy::Group => "group",
                            }))
                        })
                        .on_value_change(move |v: &SharedString| {
                            let next = match v.as_str() {
                                "project" => AgentAppSidebarGroupBy::Project,
                                "group" => AgentAppSidebarGroupBy::Group,
                                _ => return,
                            };
                            if props.group_by.get_untracked().is_none() {
                                grouping.set(next);
                            }
                            cx.emit(AgentAppSidebarEvent::GroupByChange(next));
                        })
                        .child(
                            crate::ui::tabs::tabs_list()
                                .accessibility_label(move || {
                                    Some(labels.with(|l| l.group_by.clone()))
                                })
                                .w_full()
                                .child(crate::ui::tabs::tabs_trigger().value("project").child(
                                    text(move || labels.with(|l| l.group_by_project.clone())),
                                ))
                                .child(crate::ui::tabs::tabs_trigger().value("group").child(text(
                                    move || labels.with(|l| l.group_by_group.clone()),
                                ))),
                        ),
                )
        })
        .into_element()
    };
    shell(Shell {
        header: props.header,
        footer: props.footer,
        variant: props.variant,
        side: props.side,
        collapsible: props.collapsible,
        navigation: computed(move || labels.with(|l| l.navigation.clone())),
        new_label: computed(move || labels.with(|l| l.new_conversation.clone())),
        search_label: computed(move || labels.with(|l| l.search.clone())),
        resize: computed(move || labels.with(|l| l.resize.clone())),
        has_new: computed(move || props.new_conversations.get()),
        has_search: computed(move || props.searchable.get()),
        new: Rc::new(move || {
            cx.emit(AgentAppSidebarEvent::NewConversation(untracked(
                current_project,
            )))
        }),
        search: Rc::new(move || cx.emit(AgentAppSidebarEvent::Search)),
        inset,
        interaction: Some(interaction),
        before: Some(Rc::new(tabs)),
        content: list.into_element(),
    })
}

/// What a sidebar's shell shows, the same in each.
struct Shell {
    header: Prop<Option<Slot>>,
    footer: Prop<Option<Slot>>,
    variant: Prop<Option<SidebarVariant>>,
    side: Prop<SheetSide>,
    collapsible: Prop<SidebarCollapsible>,
    navigation: Memo<SharedString>,
    new_label: Memo<SharedString>,
    search_label: Memo<SharedString>,
    resize: Memo<SharedString>,
    has_new: Memo<bool>,
    has_search: Memo<bool>,
    new: Rc<dyn Fn()>,
    search: Rc<dyn Fn()>,
    /// Set to whether it is inset, for its rows' padding.
    inset: Signal<bool>,
    interaction: Option<Interaction>,
    before: Option<Rc<dyn Fn() -> AnyElement>>,
    content: AnyElement,
}

#[derive(Debug, Clone, PartialEq, Props)]
struct NavigationSlotProps {
    closed: Prop<bool>,
    children: Prop<Children>,
}

/// AppKit tests each key view's own disabled state. Detach the whole slot
/// while offcanvas so its descendants leave both Tab and the accessible tree.
#[component]
fn NavigationSlot(props: NavigationSlotProps) -> impl IntoElement {
    when(move || !props.closed.get(), move || props.children)
}

/// agentui's `SidebarShell`: its top bar (the app's `header` and a new
/// conversation), a search row with its keys (⌘K or Ctrl+K), the rows,
/// the app's `footer`, its edge, the rail's menu on a phone; folded, its
/// new conversation and search the rail's.
fn shell(s: Shell) -> AnyElement {
    let Shell {
        header,
        footer,
        variant: variant_prop,
        side,
        collapsible,
        navigation,
        new_label,
        search_label,
        resize,
        has_new,
        has_search,
        new,
        search,
        inset,
        interaction,
        before,
        content,
    } = s;
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let layout = use_agent_app_layout();
    // On a phone with a host's bar at the screen's end, from the end.
    let from_bar = computed(move || layout.phone.get() && layout.shell_bar.get());
    let side = computed(move || {
        if from_bar.get() {
            SheetSide::Right
        } else {
            side.get()
        }
    });
    let variant = computed(move || {
        variant_prop.get().unwrap_or(if layout.titlebar.get() {
            SidebarVariant::Sidebar
        } else {
            SidebarVariant::Inset
        })
    });
    // Where the rail has them, the sidebar's name stands alone.
    let in_rail = computed(move || {
        layout.rail_controls.get()
            && !layout.folded.get()
            && !layout.rail_in_sidebar.get()
            && !layout.phone.get()
    });
    // Inset, the main area is a card on it, while it is folded too.
    // Its rows take the inset's places (agentui's `group-data-[variant=inset]:`) only beside the
    // main area: a sheet's content is not under the desktop container that says the variant.
    effect(move || {
        let is_inset = variant.get() == SidebarVariant::Inset;
        let mobile = sidebar.is_some_and(|s| s.is_mobile.get());
        inset.set(is_inset && !mobile);
        layout.sidebar_inset.set(Some(is_inset));
    });
    cleanup(move || layout.sidebar_inset.set(None));
    let mac = matches!(os(), Os::MacOs | Os::Ios);
    let keys: SharedString = if mac { "Meta+K" } else { "Control+K" }.into();
    // ⌘K or Ctrl+K: the app's search, where it searches.
    for key in ["meta+k", "ctrl+k"] {
        let search = search.clone();
        on_key_with(
            key,
            KeyOptions {
                when: When::Always,
                over_focused: nsh_core::keymap::OverFocused::Always,
                ..Default::default()
            },
            move |_| {
                if has_search.get_untracked() {
                    search()
                }
            },
        );
    }
    // Folded, its new conversation and search are the rail's too.
    {
        let (new, search, keys) = (new.clone(), search.clone(), keys.clone());
        effect(move || {
            let (new, search) = (new.clone(), search.clone());
            let actions = SidebarActions {
                new_conversation: has_new.get().then(|| SidebarAction {
                    label: new_label.get(),
                    keys: None,
                    run: Func(Rc::new(move || new()) as Rc<dyn Fn()>),
                }),
                search: has_search.get().then(|| SidebarAction {
                    label: search_label.get(),
                    keys: Some(keys.clone()),
                    run: Func(Rc::new(move || search()) as Rc<dyn Fn()>),
                }),
            };
            untracked(|| layout.sidebar_actions.set(Some(actions)));
        });
        cleanup(move || layout.sidebar_actions.set(None));
    }
    let collapsed_away = computed(move || {
        sidebar.is_some_and(|s| !s.is_mobile.get() && s.state.get() == State::Collapsed)
            && collapsible.get() == SidebarCollapsible::Offcanvas
    });
    let bar_class = move || {
        let phone = layout.phone.get();
        let titled = layout.titlebar.get();
        let inset = inset.get();
        let mobile = sidebar.is_some_and(|s| s.is_mobile.get());
        class(&[
            "flex-row shrink-0 items-center gap-1 border-sidebar-border ps-4 pe-2",
            if phone {
                "h-12"
            } else if titled {
                "mt-1 h-10"
            } else if inset {
                if touch() {
                    "mt-2 h-9 ps-2 pe-0"
                } else {
                    "mt-2 h-8 ps-2 pe-0"
                }
            } else if touch() {
                "h-13"
            } else {
                "h-12"
            },
            if !phone && !titled && !inset && !mobile {
                "border-b"
            } else {
                ""
            },
        ])
    };
    let new_button = {
        let new = new.clone();
        move || {
            let new = new.clone();
            crate::ui::button::button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .accessibility_label(move || Some(new_label.get()))
                .tooltip(crate::ui::tooltip::tooltip().child(text(move || new_label.get())))
                .on_press(move || {
                    new();
                    if let Some(s) = sidebar {
                        (s.set_open_mobile.get())(false);
                    }
                })
                .app_class(Some(SharedString::from(
                    "relative me-0.5 text-muted-foreground",
                )))
                .child(glyph_stroked(|| IconName::PencilEdit02, None, "2").size_4())
        }
    };
    let search_row = {
        let search = search.clone();
        move || {
            let search = search.clone();
            crate::scroll::shield(view())
                .pt_2()
                .pb_2()
                .app_class(move || class(&[if inset.get() { "" } else { "px-2" }]))
                .child(
                    crate::press::button()
                        .accessibility_label(move || search_label.get())
                        .on_press(move || search())
                        .app_class(Some(SharedString::from(format!(
                            "{ROW} {} text-subtle-foreground{}",
                            row_size(),
                            if phone() {
                                " rounded-xl bg-background inset-ring inset-ring-sidebar-border"
                            } else {
                                ""
                            }
                        ))))
                        .child(
                            glyph_stroked(|| IconName::Search01, Some(IconTone::Subtle), "2")
                                .size_4(),
                        )
                        .child(text(move || search_label.get()))
                        .child(when(
                            move || !touch(),
                            move || {
                                text(if mac { "⌘K" } else { "Ctrl K" })
                                    .accessible(false)
                                    .ms(Length::Auto)
                                    .app_class(Some(SharedString::from(
                                        "text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground",
                                    )))
                            },
                        )),
                )
        }
    };
    let sheet_class = move || {
        if layout.folded.get() {
            // A folded app uses the desktop Sheet width (including its cap).
            // The standalone phone Sidebar keeps its own 18rem default.
            if layout.rail_in_sidebar.get() {
                return Some(SharedString::from("w-3/4"));
            }
            let (left, right) = layout.sides.get();
            let start = left + layout.rail_width.get() as f32;
            let width = window().width.0;
            let room = (width - start - right).max(0.0);
            // A labelled rail can take up over a quarter of a narrow window.
            Some(SharedString::from(if room < width * 0.75 {
                format!("left-[{start}px] w-[{room}px]")
            } else {
                format!("left-[{start}px] w-3/4")
            }))
        } else if from_bar.get() {
            // All of the page, for the bar's button closes it: it keeps clear
            // of the bar, which stays on the page's own colour (`bar_ground`).
            let safe = safe_area();
            Some(SharedString::from(format!(
                "right-0 w-full border-l-0 pt-[{}px] pb-[{}px]{}",
                safe.top.0,
                safe.bottom.0,
                crate::style::clear_sides(true, true, 0.0)
            )))
        } else if layout.phone.get() {
            let safe = safe_area();
            let left = side.get() == SheetSide::Left;
            // From the very edge ([`crate::popup::sheet_modal`] keeps other
            // sheets off it), its rows clear of what the system has there.
            Some(SharedString::from(format!(
                "{} w-4/5 pt-[{}px] pb-[{}px]{}",
                if left { "left-0" } else { "right-0" },
                safe.top.0,
                safe.bottom.0,
                crate::style::clear_sides(left, !left, 0.0)
            )))
        } else {
            None
        }
    };
    // What a host's bar is on, in the sheet: outside its padding, to the screen's edges.
    let bar_ground = move || {
        view()
            .test_id("agent-app-sidebar-bar-ground")
            .absolute()
            .style_with(move |s| {
                let safe = safe_area();
                let (left, right) = crate::style::safe_sides();
                let s = s
                    .bg(crate::theme::color::background())
                    .top(px(-safe.top.0))
                    .bottom(px(-safe.bottom.0));
                if right > 0.0 {
                    s.right(px(-right)).w(px(right))
                } else {
                    s.left(px(-left)).w(px(left))
                }
            })
    };
    let body = navigation_slot()
        .closed(collapsed_away)
        .child(
            view()
                .test_id("agent-app-sidebar-navigation")
                .on_mouse_enter(move |_: &MouseEvent| {
                    if let Some(input) = interaction {
                        input.over.set(true);
                    }
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    if let Some(input) = interaction {
                        input.over.set(false);
                    }
                })
                .on_touch(move |e: &TouchEvent| {
                    if let Some(input) = interaction {
                        input.touch(e);
                    }
                })
                .role(AccessibilityRole::Navigation)
                .label(move || navigation.get())
                // Under a titlebar, beside the main area: the card's start on
                // the page's colour (agentui's sidebar-inner `bg-background
                // rounded-ss-xl` there); the frame shows around it.
                .app_class(move || {
                    (layout.titlebar.get() && !sidebar.is_some_and(|s| s.is_mobile.get()))
                        .then(|| SharedString::from("bg-background rounded-ss-xl"))
                })
                // Pinned as a book's first screen: rows clear of the hinge and
                // of the second screen's edge (`--agent-app-pinned-end`; inset
                // sidebar-container already has `p-2` = 8pt).
                .style_with(move |s| match layout.pinned_end.get() {
                    Some(end) => {
                        let extra = if inset.get() {
                            (end - 8.0).max(0.0)
                        } else {
                            end
                        };
                        s.pe(px(extra as f32))
                    }
                    None => s,
                })
                .flex_1()
                .min_h_0()
                .flex_col()
                .child(
                    crate::scroll::shield(view())
                        .test_id("agent-app-sidebar-bar")
                        .app_class(bar_class)
                        .child(
                            view()
                                .min_w_0()
                                .flex_1()
                                .app_class(Some(SharedString::from(if touch() {
                                    "truncate text-base font-semibold"
                                } else {
                                    "truncate text-sm font-semibold"
                                })))
                                .child(header.place(|h| h)),
                        )
                        .child(when(move || has_new.get() && !in_rail.get(), new_button)),
                )
                .child(when(move || has_search.get() && !in_rail.get(), search_row))
                .child(match before {
                    Some(b) => b(),
                    None => view().into_element(),
                })
                .child(content)
                .child(when(
                    move || footer.with(Option::is_some),
                    move || {
                        crate::scroll::shield(view())
                            .p_2()
                            .app_class(move || class(&[if inset.get() { "px-0" } else { "" }]))
                            .child(footer.place(|f| f))
                    },
                ))
                .child(agent_app_rail_menu()),
        )
        .into_element();
    crate::ui::sidebar::sidebar()
        .variant(move || variant.get())
        .side(move || side.get())
        .collapsible(collapsible)
        .sheet_title(move || navigation.get())
        .sheet_description(None)
        .sheet_class_name(sheet_class)
        .child(body)
        .child(when(from_bar, bar_ground))
        .child(sidebar_edge().label(move || resize.get()))
        .into_element()
}

/// The props of [`SidebarEdge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarEdgeProps {
    /// Its name: the sidebar's width.
    #[prop(default = "Sidebar width".into())]
    pub label: Prop<SharedString>,
}

/// agentui's `SidebarEdge`, in an AgentApp: dragged, the sidebar wider or
/// narrower; pressed (or Enter, Space), it closes the sidebar; a
/// splitter whose arrow keys change the width, Home and End to its
/// narrowest and widest. Out of an AgentApp, the ui sidebar's rail.
#[component]
pub fn SidebarEdge(props: SidebarEdgeProps) -> impl IntoElement {
    let width = use_sidebar_width();
    let layout = use_agent_app_layout();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let mobile = move || sidebar.is_some_and(|s| s.is_mobile.get()) || layout.pinned.get();
    let open = move || sidebar.is_some_and(|s| s.open.get());
    let toggle = move || {
        if let Some(s) = sidebar {
            (s.toggle_sidebar.get())();
        }
    };
    let make =
        move || -> AnyElement {
            when(
                move || !mobile() && (width.is_none() || (open() && !layout.folded.get())),
                move || {
                    let Some(w) = width else {
                        return crate::ui::sidebar::sidebar_rail()
                            .label(move || layout.toggle_label.get())
                            .into_element();
                    };
                    // A drag ends with a press, which is not one.
                    let dragged = stored(false);
                    let from = stored(0.0_f64);
                    let moved = stored(false);
                    let commit = move |v: f64| (w.commit.get())(v);
                    let resize = move |v: f64| (w.resize.get())(v);
                    let set_dragging = move |d: bool| (w.set_dragging.get())(d);
                    view()
                        .role(AccessibilityRole::Adjustable)
                        .focusable(true)
                        .label(move || props.label.get())
                        .accessibility_value(move || AccessibilityValue {
                            min: Some(0.0),
                            max: Some(w.max.get() as f32),
                            now: Some(if open() { w.width.get() as f32 } else { 0.0 }),
                            ..Default::default()
                        })
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .z_index(20)
                        .items_center()
                        .justify_center()
                        .style_with(move |s| {
                            let s = s.cursor(Cursor::ColResize);
                            if touch() {
                                s.w_6().right(px(-24.0))
                            } else {
                                s.w_4().right(px(-16.0))
                            }
                        })
                        .claim_touches(TouchClaim::on_start().ask(move |r: &ClaimRequest| {
                            if open() {
                                r.claim();
                            }
                        }))
                        .keep_touches(true)
                        .on_responder_grant(move |_: &ResponderEvent| {
                            from.replace(w.width.get_untracked());
                            moved.replace(false);
                        })
                        .on_responder_move(move |e: &ResponderEvent| {
                            let dx = f64::from(e.gesture.delta.x.0);
                            if !moved.get() && dx.abs() < 4.0 {
                                return;
                            }
                            if !moved.get() {
                                set_dragging(true);
                            }
                            moved.replace(true);
                            resize(from.get() + dx);
                        })
                        .on_responder_release(move |e: &ResponderEvent| {
                            if !moved.get() {
                                return;
                            }
                            set_dragging(false);
                            dragged.replace(true);
                            commit(from.get() + f64::from(e.gesture.delta.x.0));
                        })
                        .on_responder_terminate(move |_: &ResponderEvent| {
                            if moved.get() {
                                set_dragging(false);
                                resize(from.get());
                            }
                        })
                        .on_press(move || {
                            // A finger's tap does not close it: its button does.
                            if dragged.replace(false) || touch() {
                                return;
                            }
                            toggle();
                        })
                        .on_key_down(move |e: &KeyEvent| {
                            if !open() {
                                return;
                            }
                            let step = if e.modifiers.shift { 64.0 } else { 16.0 };
                            let now = w.width.get_untracked();
                            let to = match e.key.as_str() {
                                "ArrowLeft" => now - step,
                                "ArrowRight" => now + step,
                                "Home" => w.min.get_untracked(),
                                "End" => w.max.get_untracked(),
                                _ => return,
                            };
                            commit(to);
                        })
                        .child(when(
                            move || touch() && open(),
                            || {
                                view().h_8().w_1().rounded_full().app_class(Some(
                                    SharedString::from("bg-foreground/20 active:bg-foreground/40"),
                                ))
                            },
                        ))
                        .into_element()
                },
            )
            .into_element()
        };
    // In an AgentApp, AgentApp draws it after the main area (`Layout::edge`).
    if width.is_some() {
        layout
            .edge
            .set(Some(super::agent_app::Place(Rc::new(make))));
        cleanup(move || {
            let _ = layout.edge.try_set(None);
        });
        return view().hidden().into_element();
    }
    make()
}

/// An area's row (agentui's `AppAreaItem`): a place in it.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppAreaItem {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Its icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Its icon drawn by the sidebar's `renderIcon` (agentui's `icon` a
    /// node: a brand mark), in place of a named one.
    #[prop(default)]
    pub drawn_icon: bool,
    /// At its end: how many it has.
    #[prop(skip_none)]
    pub count: Option<SharedString>,
    /// The reader is there.
    #[prop(default)]
    pub current: bool,
    /// Its address: the row is a link.
    #[prop(skip_none)]
    pub href: Option<SharedString>,
}

/// A group of an area's rows (agentui's `AppAreaSection`).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppAreaSection {
    /// Its id.
    pub id: SharedString,
    /// Its label.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
    /// Its rows.
    #[prop(default)]
    pub items: Vec<AppAreaItem>,
}

/// agentui's `AgentAppAreaSidebarLabels`: the shell's words.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppAreaSidebarLabels {
    /// The landmark.
    #[prop(default = "Projects and conversations".into())]
    pub navigation: SharedString,
    /// `"New conversation"`.
    #[prop(default = "New conversation".into())]
    pub new_conversation: SharedString,
    /// `"Search"`.
    #[prop(default = "Search".into())]
    pub search: SharedString,
    /// Its edge.
    #[prop(default = "Sidebar width".into())]
    pub resize: SharedString,
}

impl Default for AgentAppAreaSidebarLabels {
    fn default() -> Self {
        Self {
            navigation: "Projects and conversations".into(),
            new_conversation: "New conversation".into(),
            search: "Search".into(),
            resize: "Sidebar width".into(),
        }
    }
}

/// The props of [`AgentAppAreaSidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppAreaSidebarProps {
    /// Its sections of rows.
    #[prop(default)]
    pub sections: Prop<Vec<AppAreaSection>>,
    /// In its top bar.
    pub header: Prop<Option<Slot>>,
    /// Below.
    pub footer: Prop<Option<Slot>>,
    /// The app takes new conversations (`onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// The app searches (`onSearch` given).
    #[prop(default)]
    pub searchable: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentAppAreaSidebarLabels>,
    /// The sidebar's variant.
    pub variant: Prop<Option<SidebarVariant>>,
    /// Its side.
    #[prop(default = SheetSide::Left)]
    pub side: Prop<SheetSide>,
    /// How it collapses.
    #[prop(default)]
    pub collapsible: Prop<SidebarCollapsible>,
    /// Draws the icons of the items with `drawn_icon` (agentui's `icon`
    /// node): a TSX app's node placed in a row would not be (nsh), a
    /// renderer's content is.
    pub render_icon: Prop<Option<Renderer<AppAreaItem>>>,
}

/// The events of an [`AgentAppAreaSidebar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppAreaSidebarEvent {
    /// The reader goes to an item (its `onSelect`), by id.
    #[args(item)]
    Select(SharedString),
    /// A new conversation (`onNewConversation`).
    NewConversation,
    /// Search (`onSearch`).
    Search,
}

/// agentui's `AgentAppAreaSidebar`: the shell with the app's sections of
/// rows, each a place to go.
#[component]
pub fn AgentAppAreaSidebar(
    props: AgentAppAreaSidebarProps,
    cx: Scope<AgentAppAreaSidebarEvent>,
) -> impl IntoElement {
    let labels = computed(move || props.labels.get());
    let inset = signal(false);
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let content = page_scroll().flex_1().min_h_0().child(each(
        move || props.sections.get(),
        |s: &AppAreaSection| s.id.clone(),
        move |section, _| {
            view()
                .test_id("agent-app-area-section")
                .p_2()
                .app_class(move || class(&[if inset.get() { "px-0" } else { "" }]))
                .child(when(
                    move || section.with(|s| s.label.is_some()),
                    move || {
                        group_label(move || section.with(|s| s.label.clone().unwrap_or_default()))
                    },
                ))
                .child(view().role(AccessibilityRole::List).child(each(
                    move || section.with(|s| s.items.clone()),
                    |i: &AppAreaItem| i.id.clone(),
                    move |item, _| area_row(cx, sidebar, props.render_icon, item),
                )))
        },
    ));
    shell(Shell {
        header: props.header,
        footer: props.footer,
        variant: props.variant,
        side: props.side,
        collapsible: props.collapsible,
        navigation: computed(move || labels.with(|l| l.navigation.clone())),
        new_label: computed(move || labels.with(|l| l.new_conversation.clone())),
        search_label: computed(move || labels.with(|l| l.search.clone())),
        resize: computed(move || labels.with(|l| l.resize.clone())),
        has_new: computed(move || props.new_conversations.get()),
        has_search: computed(move || props.searchable.get()),
        new: Rc::new(move || cx.emit(AgentAppAreaSidebarEvent::NewConversation)),
        search: Rc::new(move || cx.emit(AgentAppAreaSidebarEvent::Search)),
        inset,
        interaction: None,
        before: None,
        content: content.into_element(),
    })
}

/// An area's row: a link if it has an address, the current one lit.
fn area_row(
    cx: Scope<AgentAppAreaSidebarEvent>,
    sidebar: Option<crate::ui::sidebar::SidebarContextProps>,
    render_icon: Prop<Option<Renderer<AppAreaItem>>>,
    item: ReadSignal<AppAreaItem>,
) -> AnyElement {
    let current = move || item.with(|i| i.current);
    let go = move || {
        cx.emit(AgentAppAreaSidebarEvent::Select(
            item.with_untracked(|i| i.id.clone()),
        ));
        if let Some(s) = sidebar {
            (s.set_open_mobile.get())(false);
        }
    };
    let class_of = move || class(&[ROW, row_size(), if current() { CURRENT } else { "" }]);
    let content = move || -> Vec<AnyElement> {
        vec![
            when(
                move || item.with(|i| i.icon.is_some()),
                move || {
                    glyph_stroked(
                        move || item.with(|i| i.icon.unwrap_or(IconName::Folder01)),
                        Some(IconTone::Muted),
                        "2",
                    )
                    .size_4()
                },
            )
            .into_element(),
            dynamic(move || {
                let render = render_icon.get()?;
                let it = item.get();
                if !it.drawn_icon {
                    return None;
                }
                let key = SharedString::from(format!("icon:{}", it.id));
                Some(view().flex_shrink_0().child(render.render(key, it)))
            })
            .into_element(),
            text(move || item.with(|i| i.label.clone()))
                .min_w_0()
                .flex_shrink(1.0)
                .app_class(Some(SharedString::from("truncate")))
                .into_element(),
            when(
                move || item.with(|i| i.count.is_some()),
                move || {
                    text(move || item.with(|i| i.count.clone().unwrap_or_default()))
                        .test_id("agent-app-area-count")
                        .app_class(Some(SharedString::from(ROW_META)))
                },
            )
            .into_element(),
        ]
    };
    view()
        .test_id("agent-app-area-item")
        .child(
            when(
                move || item.with(|i| i.href.is_some()),
                move || {
                    nsh_base::link()
                        .href(move || item.with(|i| i.href.clone()))
                        .open_with(nsh_base::LinkOpenWith::App)
                        .current(current)
                        .accessibility_label(move || Some(item.with(|i| i.label.clone())))
                        .on_open(move |_: &SharedString| go())
                        .style_with(move |s| row_shadow(s, current()))
                        .app_class(class_of)
                        .children(content())
                        .into_element()
                },
            )
            .otherwise(move || {
                crate::press::button()
                    .accessibility_label(move || Some(item.with(|i| i.label.clone())))
                    .selected(current)
                    .on_press(go)
                    .style_with(move |s| row_shadow(s, current()))
                    .app_class(class_of)
                    .children(content())
                    .into_element()
            }),
        )
        .into_element()
}

/// The props of [`AgentAppSidebarTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppSidebarTitleProps {
    /// Its words.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// A chevron after them, where it opens a menu.
    #[prop(default)]
    pub chevron: Prop<bool>,
    /// What screen readers call it, if not its words.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The events of an [`AgentAppSidebarTitle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppSidebarTitleEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `AgentAppSidebarTitle`: the sidebar's `header` as a button,
/// its words as heavy as a title's, its hover's grey 8pt out.
#[component]
pub fn AgentAppSidebarTitle(
    props: AgentAppSidebarTitleProps,
    cx: Scope<AgentAppSidebarTitleEvent>,
) -> impl IntoElement {
    crate::press::button()
        .test_id("agent-app-sidebar-title")
        .accessibility_label(move || props.accessibility_label.get().unwrap_or_else(|| props.title.get()))
        .on_press(move || cx.emit(AgentAppSidebarTitleEvent::Press))
        .app_class(Some(SharedString::from(
            "relative -ms-2 flex-row h-8 max-w-full min-w-0 items-center gap-1 self-start rounded-md px-2 font-semibold outline-none hover:bg-sidebar-accent focus-visible:ring-2 ring-sidebar-ring aria-expanded:bg-sidebar-accent",
        )))
        .child(
            text(move || props.title.get())
                .min_w_0()
                .flex_shrink(1.0)
                .app_class(Some(SharedString::from("truncate"))),
        )
        .child(when(
            move || props.chevron.get(),
            || glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Muted), "2").size_4(),
        ))
}

/// Branch connector shape for a standalone [`AgentAppConversationRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum ConversationRowBranch {
    /// `"middle"`.
    Middle,
    /// `"last"`.
    Last,
}

/// Payload for [`AgentAppConversationRowEvent::Navigate`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ConversationRowNavigate {
    /// Link destination.
    pub href: SharedString,
    /// Target conversation.
    pub target: AppTarget,
}

/// The props of [`AgentAppConversationRow`]: a single standalone selectable
/// conversation row with hover/focus-revealed `More` menu and fold state.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppConversationRowProps {
    /// The conversation to render.
    pub conversation: Prop<AppConversation>,
    /// Current selection in the app.
    pub current: Prop<Option<AppCurrent>>,
    /// Optional native link address for the row.
    pub href: Prop<Option<SharedString>>,
    /// Whether `onNavigate` should be preferred over `onSelect`.
    #[prop(default)]
    pub has_navigate: Prop<bool>,
    /// Whether the row has a menu action (shown on hover, focus-within, or touch).
    #[prop(default)]
    pub has_menu: Prop<bool>,
    /// Menu items for the row's `More` dropdown menu.
    pub menu: Prop<Option<Slot>>,
    /// Accessible label for the `More` button (default `"More for <title>"`).
    pub menu_label: Prop<Option<SharedString>>,
    /// Optional tree branch connector.
    pub branch: Prop<Option<ConversationRowBranch>>,
    /// Indented under a project title.
    #[prop(default)]
    pub nested: Prop<bool>,
    /// Draws a conversation's custom icon when `drawn_icon` is true.
    pub render_icon: Prop<Option<Renderer<AppConversation>>>,
}

/// The events of [`AgentAppConversationRow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppConversationRowEvent {
    /// Row selected (`onSelect`).
    Select(AppTarget),
    /// Native link opened (`onNavigate`).
    Navigate(ConversationRowNavigate),
    /// Fired after selecting or navigating (`onSelected`).
    Selected,
}

fn count_descendants(list: &[AppConversation]) -> usize {
    list.iter()
        .map(|c| 1 + count_descendants(&c.children))
        .sum()
}

fn tree_folded_status(conv: &AppConversation) -> Option<ConversationStatus> {
    fn collect(c: &AppConversation, out: &mut Vec<ConversationStatus>) {
        if !c.local_status
            && let Some(s) = c.status
        {
            out.push(s);
        }
        for child in &c.children {
            collect(child, out);
        }
    }
    let mut found = Vec::new();
    for child in &conv.children {
        collect(child, &mut found);
    }
    [
        ConversationStatus::Waiting,
        ConversationStatus::Running,
        ConversationStatus::Error,
        ConversationStatus::Unread,
    ]
    .into_iter()
    .find(|urgent| found.contains(urgent))
}

fn status_display_label(status: ConversationStatus) -> &'static str {
    match status {
        ConversationStatus::Running => "Running",
        ConversationStatus::Waiting => "Needs you",
        ConversationStatus::Error => "Failed",
        ConversationStatus::Unread => "Unread",
    }
}

fn subconversation_status_display_label(status: ConversationStatus) -> &'static str {
    match status {
        ConversationStatus::Running => "A subconversation is running",
        ConversationStatus::Waiting => "A subconversation needs you",
        ConversationStatus::Error => "A subconversation failed",
        ConversationStatus::Unread => "A subconversation has a new reply",
    }
}

/// One selectable conversation row with optional folding and hover/focus
/// `More` action button (`AgentAppConversationRow`).
#[component]
pub fn AgentAppConversationRow(
    props: AgentAppConversationRowProps,
    cx: Scope<AgentAppConversationRowEvent>,
) -> impl IntoElement {
    let fold = use_fold_store();
    let hovered = signal(false);
    let focused = signal(false);
    let menu_open = signal(false);
    let has_menu = move || props.has_menu.get() || props.menu.with(Option::is_some);
    let show_menu =
        move || has_menu() && (touch() || hovered.get() || focused.get() || menu_open.get());
    let replace_last = move || show_menu() && !touch();
    let has_time = move || props.conversation.with(|c| c.time.is_some());
    let has_mark = move || props.conversation.with(|c| c.mark.is_some());
    let is_open = move || {
        let key = format!("{}:children", props.conversation.with(|c| c.id.clone()));
        fold.open(&key, true)
    };
    let descendants = move || props.conversation.with(|c| count_descendants(&c.children));
    let own_status = move || props.conversation.with(|c| c.status);
    let folded_status = move || {
        if is_open() {
            None
        } else {
            props.conversation.with(tree_folded_status)
        }
    };
    let mark = move || own_status().or_else(folded_status);
    let status_from_child = move || own_status().is_none() && folded_status().is_some();
    let mark_label = move || -> Option<SharedString> {
        mark().map(|st| {
            SharedString::from(if status_from_child() {
                subconversation_status_display_label(st)
            } else {
                status_display_label(st)
            })
        })
    };
    let active = move || {
        let id = props.conversation.with(|c| c.id.clone());
        props
            .current
            .with(|cur| cur.as_ref().and_then(|c| c.conversation.as_ref()) == Some(&id))
    };
    let row_label = move || -> SharedString {
        let title = props.conversation.with(|c| c.title.clone());
        let count = descendants();
        let open = is_open();
        let mut s = title.to_string();
        if !open && count > 0 {
            s.push_str(&format!(", {count} conversations"));
        }
        if let Some(word) = mark_label() {
            s.push_str(" · ");
            s.push_str(&word);
        }
        s.into()
    };
    let two = move || props.conversation.with(|c| c.detail.is_some());
    let button_class = move || {
        let stands = matches!(
            mark(),
            Some(
                ConversationStatus::Running
                    | ConversationStatus::Waiting
                    | ConversationStatus::Error
            )
        );
        class(&[
            ROW,
            if two() {
                match idiom() {
                    Idiom::Desktop => "h-auto items-start py-1",
                    _ => "h-auto items-start py-2",
                }
            } else {
                row_size()
            },
            if props.nested.get()
                && props.conversation.with(|c| {
                    c.icon.is_none() && !(c.drawn_icon && props.render_icon.with(Option::is_some))
                })
            {
                "ps-8"
            } else {
                ""
            },
            if active() { CURRENT } else { "" },
            if stands {
                "text-sidebar-foreground"
            } else {
                ""
            },
            if touch() && has_menu() {
                "pe-9"
            } else {
                "pe-2"
            },
        ])
    };
    let trigger_label = move || -> SharedString {
        props.menu_label.get().unwrap_or_else(|| {
            SharedString::from(format!(
                "More for {}",
                props.conversation.with(|c| c.title.clone())
            ))
        })
    };
    let on_activate = move || {
        let id = props.conversation.with_untracked(|c| c.id.clone());
        let target = AppTarget {
            conversation: Some(id),
            ..Default::default()
        };
        if let Some(href) = props.href.get_untracked()
            && props.has_navigate.get_untracked()
        {
            cx.emit(AgentAppConversationRowEvent::Navigate(
                ConversationRowNavigate { href, target },
            ));
        } else {
            cx.emit(AgentAppConversationRowEvent::Select(target));
        }
        cx.emit(AgentAppConversationRowEvent::Selected);
    };
    let id_for_test = untracked(|| props.conversation.with(|c| c.id.clone()));
    let row_button = crate::press::button()
        .accessibility_label(row_label)
        .on_press(on_activate)
        .style_with(move |s| row_shadow(s, active()))
        .app_class(button_class)
        .child(when(
            move || {
                props.conversation.with(|c| c.drawn_icon)
                    && props.render_icon.with(Option::is_some)
            },
            move || {
                view()
                    .size_4()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(dynamic(move || {
                        let render = props.render_icon.get()?;
                        let conv = props.conversation.get();
                        let key = SharedString::from(format!("icon:{}", conv.id));
                        Some(render.render(key, conv))
                    }))
            },
        ))
        .child(when(
            move || {
                props.conversation.with(|c| {
                    c.icon.is_some() && !(c.drawn_icon && props.render_icon.with(Option::is_some))
                })
            },
            move || {
                glyph_stroked(
                    move || {
                        props
                            .conversation
                            .with(|c| c.icon)
                            .unwrap_or(IconName::Folder01)
                    },
                    Some(IconTone::Muted),
                    "2",
                )
                .size_4()
                .flex_shrink_0()
            },
        ))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(
                    text(move || props.conversation.with(|c| c.title.clone()))
                        .min_w_0()
                        .app_class(Some(SharedString::from("truncate"))),
                )
                .child(when(two, move || {
                    text(move || {
                        props
                            .conversation
                            .with(|c| c.detail.clone().unwrap_or_default())
                    })
                    .app_class(Some(SharedString::from(
                        "h-4 truncate text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground",
                    )))
                })),
        )
        .child(
            view()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .test_id(&format!("sidebar-status:{id_for_test}"))
                        .size_4()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .style_with(move |s| {
                            if replace_last() && !has_time() && !has_mark() {
                                s.opacity(0.0)
                            } else {
                                s
                            }
                        })
                        .child(when(
                            move || mark().is_some(),
                            move || {
                                conversation_status_mark()
                                    .status(mark)
                                    .label(move || mark_label().unwrap_or_default())
                            },
                        )),
                )
                .child(when(
                    has_mark,
                    move || {
                        glyph_stroked(
                            move || {
                                props
                                    .conversation
                                    .with(|c| c.mark.as_ref().map(|m| m.icon))
                                    .unwrap_or(IconName::Folder01)
                            },
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4()
                        .flex_shrink_0()
                        .style_with(move |s| {
                            if replace_last() && !has_time() { s.opacity(0.0) } else { s }
                        })
                        .accessible(true)
                        .role(AccessibilityRole::Image)
                        .label(move || {
                            props
                                .conversation
                                .with(|c| c.mark.as_ref().map(|m| m.label.clone()))
                                .unwrap_or_default()
                        })
                    },
                ))
                .child(when(
                    has_time,
                    move || {
                        text(move || {
                            props
                                .conversation
                                .with(|c| c.time.clone().unwrap_or_default())
                        })
                        .accessible(false)
                        .min_w_9()
                        .max_w(px(MAX_TIME_WIDTH))
                        .flex_shrink_0()
                        .style_with(move |s| if replace_last() { s.opacity(0.0) } else { s })
                        .app_class(Some(SharedString::from(ROW_TIME)))
                    },
                )),
        );

    let (side, align) = if phone() {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Bottom,
            crate::ui::dropdown_menu::DropdownMenuAlign::End,
        )
    } else {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Right,
            crate::ui::dropdown_menu::DropdownMenuAlign::Start,
        )
    };
    let menu_slot = props.menu;
    let row_ref = element_ref();
    row_ref.on_focus_in(move || focused.set(true));
    row_ref.on_focus_out(move || focused.set(false));
    view()
        .element_ref(&row_ref)
        .test_id(&format!("sidebar-row:{id_for_test}"))
        .relative()
        .flex_row()
        .items_center()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(row_button)
        .child(when(show_menu, move || {
            view()
                .absolute()
                .size_6()
                .right(px(4.0))
                .style_with(move |s| s.top(px(row_action_top(two()))))
                .child(
                    crate::ui::dropdown_menu::dropdown_menu()
                        .side(side)
                        .align(align)
                        .open(move || Some(menu_open.get()))
                        .on_open_change(move |o: &bool| menu_open.set(*o))
                        .trigger(
                            crate::press::button()
                                .accessibility_label(trigger_label)
                                .tooltip(
                                    crate::ui::tooltip::tooltip()
                                        .disabled(move || menu_open.get() || mark_label().is_none())
                                        .child(text(move || mark_label().unwrap_or_default())),
                                )
                                .expanded(move || Some(menu_open.get()))
                                .size_6()
                                .items_center()
                                .justify_center()
                                .rounded(px(crate::theme::number::radius_md()))
                                .app_class(Some(SharedString::from(
                                    "text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
                                )))
                                .child(
                                    glyph_stroked(|| IconName::MoreHorizontal, None, "2").size_4(),
                                ),
                        )
                        .child(view().child(menu_slot.place(|e| e))),
                )
        }))
}
