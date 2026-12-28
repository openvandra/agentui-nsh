//! agentui's AgentAppSidebar as rows: the app's projects, groups and
//! conversations, where the reader is and what they folded, made into the
//! one flat list of rows the sidebar draws (its headings, projects,
//! conversations a level in or more, "Show all", empty notes). Computed
//! once per change of any of them, in one pass (O(n) in the rows, never
//! a row's work per row): a keyed virtualized list then rebinds only the
//! rows whose data differ. Pure, tested here; crate::components::
//! agent_app_sidebar draws the rows.

use std::collections::HashMap;

use nsh_core::prelude::SharedString;

use crate::components::agent_app_sidebar::{
    AppConversation, AppCurrent, AppProjectOpen, AppSidebarGroup, AppSidebarProject, AppTarget,
    ConversationStatus,
};
use crate::components::project_picker::{AppProject, ProjectNameParts, project_names};
use crate::ui::icon::IconName;

/// agentui's `pressing`: the most pressing status first.
pub const PRESSING: [ConversationStatus; 4] = [
    ConversationStatus::Waiting,
    ConversationStatus::Error,
    ConversationStatus::Running,
    ConversationStatus::Unread,
];

/// Rollup priority for collapsed subconversations:
/// waiting > running > unviewed error > unread.
pub const SUBCONVERSATION_PRESSING: [ConversationStatus; 4] = [
    ConversationStatus::Waiting,
    ConversationStatus::Running,
    ConversationStatus::Error,
    ConversationStatus::Unread,
];

/// A section's heading of the flat sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    /// "Projects", with the add button where the app adds them.
    Projects,
    /// "Conversations": those in no project, or the app's.
    Conversations,
}

/// What a row says where a list is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    /// A project with no conversations: "No conversations yet".
    NoConversations,
    /// A group with nothing in it: "Nothing here yet".
    GroupEmpty,
}

/// Under another conversation: ├ with more after it, └ the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    /// More follow it.
    Middle,
    /// The last.
    Last,
}

/// A section's heading.
#[derive(Debug, Clone, PartialEq)]
pub struct Heading {
    /// Which.
    pub section: Section,
    /// The add button (the projects' heading, where the app adds them).
    pub add: bool,
    /// The sidebar's first row.
    pub first: bool,
}

/// A group's heading, which folds it.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupHead {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Its icon.
    pub icon: Option<IconName>,
    /// Why it cannot be used.
    pub unavailable: Option<SharedString>,
    /// Open.
    pub open: bool,
    /// Its most pressing status (shown while it is closed).
    pub status: Option<ConversationStatus>,
    /// Its add button.
    pub add: bool,
    /// Room for an add button: some group has one.
    pub room: bool,
    /// The sidebar's first row.
    pub first: bool,
}

/// A project's row.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectHead {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub name: SharedString,
    /// What tells it apart from another of its name.
    pub hint: Option<SharedString>,
    /// Why it cannot be used.
    pub unavailable: Option<SharedString>,
    /// A `tree`'s row, which folds its conversations; else a link to its page.
    pub tree: bool,
    /// Open (a tree's).
    pub open: bool,
    /// The reader is on its page.
    pub page: bool,
    /// Its conversations' most pressing status.
    pub status: Option<ConversationStatus>,
    /// At its end: its count or the app's `meta`, where no status takes its place.
    pub count: Option<SharedString>,
    /// Its new conversation button.
    pub new_here: bool,
    /// Its menu button.
    pub menu: bool,
    /// The first of its list (no 16pt before it).
    pub first: bool,
}

/// A conversation's row.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Its id.
    pub id: SharedString,
    /// Its title.
    pub title: SharedString,
    /// Its icon.
    pub icon: Option<IconName>,
    /// Drawn by the sidebar's `render_icon`, in place of a named one.
    pub drawn_icon: bool,
    /// Its second line.
    pub detail: Option<SharedString>,
    /// When it was last active.
    pub time: Option<SharedString>,
    /// The app's mark before its time: an icon and its name.
    pub mark: Option<(IconName, SharedString)>,
    /// Its own status (never overwritten by collapsed descendants).
    pub status: Option<ConversationStatus>,
    /// Rolled-up status from collapsed subconversations
    /// (`waiting > running > unviewed error > unread`), skipping `local_status`.
    pub folded_status: Option<ConversationStatus>,
    /// How deep: 0 at the top.
    pub depth: u8,
    /// Its elbow, under another.
    pub branch: Option<Branch>,
    /// The levels (bit `l` for level `l`, from 1) whose line goes on past it.
    pub rails: u32,
    /// In a project: its title under the project's name.
    pub nested: bool,
    /// Its list has times: a column for one.
    pub timed: bool,
    /// The reader is in it.
    pub active: bool,
    /// It has conversations of its own.
    pub parent: bool,
    /// Direct children behind the inline disclosure, if using compact mode.
    pub more: Option<u32>,
    /// Draw a stem only when at least one child follows.
    pub stem: bool,
    /// All its own shown.
    pub open: bool,
    /// How many are under it, at any depth.
    pub descendants: u32,
    /// Its menu button.
    pub menu: bool,
}

/// A collapsed group of completed child conversations under a parent.
#[derive(Debug, Clone, PartialEq)]
pub struct CompletedToggle {
    /// Its parent conversation's id.
    pub parent: SharedString,
    /// How many completed direct children are grouped here.
    pub count: u32,
    /// Whether those completed children are currently expanded.
    pub open: bool,
    /// How deep: parent's depth + 1.
    pub depth: u8,
    /// Its elbow: `Middle` while expanded (children follow), `Last` while collapsed.
    pub branch: Branch,
    /// The levels (bit `l` for level `l`, from 1) whose line goes on past it.
    pub rails: u32,
}

/// "Show all (N)".
#[derive(Debug, Clone, PartialEq)]
pub struct ShowAll {
    /// Whose list it ends (a project's id, or the group's).
    pub of: SharedString,
    /// Where it goes.
    pub target: AppTarget,
    /// How many there are.
    pub total: f64,
    /// The reader is on that page.
    pub here: bool,
    /// Under a project's name.
    pub nested: bool,
}

/// An empty list's words.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    /// Whose (a project's id, a group's).
    pub of: SharedString,
    /// What it says.
    pub kind: NoteKind,
    /// Under a project's name.
    pub nested: bool,
}

/// A row of the sidebar.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// A section's heading.
    Heading(Heading),
    /// A group's heading.
    Group(GroupHead),
    /// A project.
    Project(ProjectHead),
    /// A conversation.
    Line(Line),
    /// "Show all (N)".
    ShowAll(ShowAll),
    /// An empty list's words.
    Note(Note),
    /// Collapsed completed child conversations under a parent.
    CompletedToggle(CompletedToggle),
}

/// A row's identity among the rows: its kind and its id.
pub type RowKey = (u8, SharedString);

impl Row {
    /// Its identity among the rows.
    pub fn key(&self) -> RowKey {
        match self {
            Row::Heading(h) => (
                0,
                if h.section == Section::Projects {
                    "p"
                } else {
                    "c"
                }
                .into(),
            ),
            Row::Group(g) => (1, g.id.clone()),
            Row::Project(p) => (2, p.id.clone()),
            Row::Line(l) => (3, l.id.clone()),
            Row::ShowAll(s) => (4, s.of.clone()),
            Row::Note(n) => (5, n.of.clone()),
            Row::CompletedToggle(t) => (6, t.parent.clone()),
        }
    }
}

/// What the rows are made of: the AgentAppSidebar's props as they are.
pub struct Input<'a> {
    /// `projects`.
    pub projects: Option<&'a [AppSidebarProject]>,
    /// `groups`.
    pub groups: Option<&'a [AppSidebarGroup]>,
    /// `conversations`.
    pub conversations: Option<&'a [AppConversation]>,
    /// `conversationCount`.
    pub conversation_count: Option<f64>,
    /// `conversationsTarget`.
    pub conversations_target: &'a AppTarget,
    /// By group (more than one group, and `groupBy` "group").
    pub grouped: bool,
    /// `layout="tree"`.
    pub tree: bool,
    /// `shown`.
    pub shown: f64,
    /// `current`.
    pub current: Option<&'a AppCurrent>,
    /// `projectsOpen`.
    pub projects_open: Option<&'a [AppProjectOpen]>,
    /// `defaultProjectsOpen`.
    pub default_open: bool,
    /// The reader's folds by key (agentui's `useFold`), with the default.
    pub fold: &'a dyn Fn(&str, bool) -> bool,
    /// The app takes new conversations.
    pub new_conversation: bool,
    /// The app adds projects.
    pub addable: bool,
    /// The app gives projects a menu.
    pub project_menu: bool,
    /// The app gives conversations a menu.
    pub conversation_menu: bool,
    /// Collapse completed, non-pending child conversations under a toggle row.
    /// Ignored when `compact` is `Some(_)`.
    pub collapse_completed_children: bool,
    /// When present, keep active and recent children beside the parent.
    /// Takes precedence over `collapse_completed_children`.
    pub compact: Option<&'a ChildLayout>,
}

/// Projects' names by id (agentui's `projectNames`, one O(n) pass): of
/// the flat list, or of each group's own.
pub fn names(
    projects: Option<&[AppSidebarProject]>,
    groups: Option<&[AppSidebarGroup]>,
    grouped: bool,
) -> HashMap<SharedString, ProjectNameParts> {
    let mut out = HashMap::new();
    let mut add = |list: &mut dyn Iterator<Item = &AppSidebarProject>| {
        let list: Vec<&AppSidebarProject> = list.collect();
        let plain: Vec<AppProject> = list.iter().map(|p| p.project()).collect();
        for (p, n) in list.iter().zip(project_names(&plain)) {
            out.insert(p.id.clone(), n);
        }
    };
    match (projects, groups) {
        (_, Some(groups)) if grouped => {
            for g in groups {
                add(&mut g.projects.iter());
            }
        }
        (Some(projects), _) => add(&mut projects.iter()),
        (None, Some(groups)) => add(&mut groups.iter().flat_map(|g| g.projects.iter())),
        (None, None) => {}
    }
    out
}

/// Whether a list holds a conversation, at any depth.
pub fn holds(conversations: &[AppConversation], id: Option<&str>) -> bool {
    let Some(id) = id else { return false };
    conversations
        .iter()
        .any(|c| c.id == id || holds(&c.children, Some(id)))
}

/// Whether a conversation in a list, or one under it, has a status that rolls up.
fn showing(conversations: &[AppConversation], status: ConversationStatus) -> bool {
    conversations
        .iter()
        .any(|c| (!c.local_status && c.status == Some(status)) || showing(&c.children, status))
}

/// How many conversations are under one, at any depth.
pub fn descendants(conversation: &AppConversation) -> u32 {
    conversation
        .children
        .iter()
        .map(|c| 1 + descendants(c))
        .sum()
}

/// agentui's `projectFacts`: how many conversations a project has, their
/// most pressing status and what its row ends with.
pub fn facts(
    project: &AppSidebarProject,
) -> (f64, Option<ConversationStatus>, Option<SharedString>) {
    let total = project.count.unwrap_or(project.conversations.len() as f64);
    let status = project.status.or_else(|| {
        PRESSING
            .into_iter()
            .find(|s| showing(&project.conversations, *s))
    });
    let meta = match &project.meta {
        None => (total != 0.0).then(|| SharedString::from(format!("{total}"))),
        // `null`, `""`: nothing.
        Some(m) if m.is_empty() => None,
        Some(m) => Some(m.clone()),
    };
    (total, status, meta)
}

/// Whether the reader is at a target: its row is the current one.
pub fn is_at(current: Option<&AppCurrent>, target: &AppTarget) -> bool {
    if let Some(c) = &target.conversation {
        return current.and_then(|c| c.conversation.as_ref()) == Some(c);
    }
    if let Some(p) = &target.project {
        return current.and_then(|c| c.project.as_ref()) == Some(p);
    }
    current.is_some_and(|c| c.no_project && c.group == target.group)
}

impl Input<'_> {
    fn open_project(&self, id: &SharedString) -> bool {
        self.projects_open
            .and_then(|o| o.iter().find(|o| &o.project == id).map(|o| o.open))
            .unwrap_or_else(|| (self.fold)(&format!("{id}:project"), self.default_open))
    }

    fn current_conversation(&self) -> Option<&str> {
        self.current.and_then(|c| c.conversation.as_deref())
    }

    /// The flat projects: `projects`, else the groups'.
    fn all_projects(&self) -> Vec<&AppSidebarProject> {
        match (self.projects, self.groups) {
            (Some(p), _) => p.iter().collect(),
            (None, Some(g)) => g.iter().flat_map(|g| g.projects.iter()).collect(),
            (None, None) => Vec::new(),
        }
    }

    /// The conversations in no project: `conversations`, else the groups'.
    fn loose(&self) -> Vec<&AppConversation> {
        match (self.conversations, self.groups) {
            (Some(c), _) => c.iter().collect(),
            (None, Some(g)) => g.iter().flat_map(|g| g.conversations.iter()).collect(),
            (None, None) => Vec::new(),
        }
    }

    fn loose_total(&self, loose: usize) -> f64 {
        self.conversation_count
            .unwrap_or_else(|| match (self.conversations, self.groups) {
                (None, Some(groups)) => groups
                    .iter()
                    .map(|g| g.conversation_count.unwrap_or(g.conversations.len() as f64))
                    .sum(),
                _ => loose as f64,
            })
    }
}

/// Shown of a list of `len` given: the first `shown` of them.
fn take(shown: f64, len: usize) -> usize {
    if shown.is_finite() {
        (shown.max(0.0) as usize).min(len)
    } else {
        len
    }
}

/// The sidebar's rows.
pub fn rows(input: &Input<'_>, names: &HashMap<SharedString, ProjectNameParts>) -> Vec<Row> {
    let mut out = Vec::new();
    if input.grouped
        && let Some(groups) = input.groups
    {
        for (i, g) in groups.iter().enumerate() {
            group(input, names, g, i == 0, &mut out);
        }
        return out;
    }
    out.push(Row::Heading(Heading {
        section: Section::Projects,
        add: input.addable,
        first: true,
    }));
    for (i, p) in input.all_projects().into_iter().enumerate() {
        project(input, names, p, i == 0, false, &mut out);
    }
    let loose = input.loose();
    let total = input.loose_total(loose.len());
    if total > 0.0 {
        out.push(Row::Heading(Heading {
            section: Section::Conversations,
            add: false,
            first: false,
        }));
        lines_of(input, loose.iter().copied(), false, &mut out);
        if total > take(input.shown, loose.len()) as f64 {
            out.push(Row::ShowAll(ShowAll {
                of: "\u{0}conversations".into(),
                target: input.conversations_target.clone(),
                total,
                here: is_at(input.current, input.conversations_target),
                nested: false,
            }));
        }
    }
    out
}

fn group(
    input: &Input<'_>,
    names: &HashMap<SharedString, ProjectNameParts>,
    g: &AppSidebarGroup,
    first: bool,
    out: &mut Vec<Row>,
) {
    let target = AppTarget {
        no_project: true,
        group: Some(g.id.clone()),
        ..Default::default()
    };
    let conversation = input.current_conversation();
    let here = is_at(input.current, &target)
        || holds(&g.conversations, conversation)
        || g.projects.iter().any(|p| {
            input.current.and_then(|c| c.project.as_ref()) == Some(&p.id)
                || holds(&p.conversations, conversation)
        });
    // Where the reader is, it stays open (agentui's effect opens it again).
    let open = here || (input.fold)(&format!("{}:group", g.id), true);
    let status = PRESSING.into_iter().find(|s| {
        g.projects.iter().any(|p| facts(p).1 == Some(*s)) || showing(&g.conversations, *s)
    });
    out.push(Row::Group(GroupHead {
        id: g.id.clone(),
        label: g.label.clone(),
        icon: g.icon,
        unavailable: g.unavailable.clone(),
        open,
        status,
        add: input.addable && g.unavailable.is_none(),
        room: input.addable,
        first,
    }));
    if !open {
        return;
    }
    for (i, p) in g.projects.iter().enumerate() {
        project(input, names, p, i == 0, g.unavailable.is_some(), out);
    }
    let total = g.conversation_count.unwrap_or(g.conversations.len() as f64);
    lines_of(input, g.conversations.iter(), false, out);
    if total > take(input.shown, g.conversations.len()) as f64 {
        out.push(Row::ShowAll(ShowAll {
            of: format!("\u{0}group:{}", g.id).into(),
            here: is_at(input.current, &target),
            target,
            total,
            nested: false,
        }));
    }
    if g.projects.is_empty() && total == 0.0 && g.conversations.is_empty() {
        out.push(Row::Note(Note {
            of: format!("\u{0}group:{}", g.id).into(),
            kind: NoteKind::GroupEmpty,
            nested: false,
        }));
    }
}

fn project(
    input: &Input<'_>,
    names: &HashMap<SharedString, ProjectNameParts>,
    p: &AppSidebarProject,
    first: bool,
    unavailable_group: bool,
    out: &mut Vec<Row>,
) {
    let name = names
        .get(&p.id)
        .cloned()
        .unwrap_or_else(|| ProjectNameParts {
            name: p.name.clone().unwrap_or_else(|| p.path.clone()),
            hint: None,
        });
    let (total, status, meta) = facts(p);
    let page = input.current.and_then(|c| c.project.as_ref()) == Some(&p.id);
    let open = input.tree && input.open_project(&p.id);
    let count = if input.tree {
        // Closed, its status in the count's place.
        meta.filter(|_| !(!open && status.is_some()))
    } else {
        meta.filter(|_| status.is_none())
    };
    out.push(Row::Project(ProjectHead {
        id: p.id.clone(),
        name: name.name,
        hint: name.hint,
        unavailable: p.unavailable.clone(),
        tree: input.tree,
        open,
        page,
        status,
        count,
        new_here: input.tree
            && input.new_conversation
            && !unavailable_group
            && p.unavailable.is_none(),
        menu: input.project_menu,
        first,
    }));
    if !open {
        return;
    }
    lines_of(input, p.conversations.iter(), true, out);
    if total == 0.0 {
        out.push(Row::Note(Note {
            of: p.id.clone(),
            kind: NoteKind::NoConversations,
            nested: true,
        }));
    }
    if total > take(input.shown, p.conversations.len()) as f64 {
        out.push(Row::ShowAll(ShowAll {
            of: p.id.clone(),
            target: AppTarget {
                project: Some(p.id.clone()),
                ..Default::default()
            },
            total,
            here: page,
            nested: true,
        }));
    }
}

/// A list's first `shown` conversations, each with its own under it.
fn lines_of<'a>(
    input: &Input<'_>,
    list: impl Iterator<Item = &'a AppConversation> + Clone,
    nested: bool,
    out: &mut Vec<Row>,
) {
    let mut all: Vec<&AppConversation> = list.collect();
    if let Some(layout) = input.compact {
        layout.order(&mut all);
    }
    let timed = all.iter().any(|c| c.time.is_some());
    for c in all.iter().take(take(input.shown, all.len())) {
        line(input, c, 0, None, 0, nested, timed, out);
    }
}

/// Sidebar interaction pins placement, never the live row content.
/// No second conversation tree is retained.
#[derive(Default)]
pub struct ChildLayout {
    now: f64,
    pinned: HashMap<SharedString, Placement>,
}

struct Placement {
    index: usize,
    attention: bool,
    stopped: f64,
    expanded: bool,
}

impl ChildLayout {
    /// Take a new placement snapshot on entry, a disclosure or a catalog
    /// change. When the pointer leaves, use the live order and time again.
    pub fn update(&mut self, input: &Input<'_>, held: bool, now: f64) {
        if !held {
            self.pinned.clear();
            self.now = now;
            return;
        }
        if self.pinned.is_empty() && self.now == 0.0 {
            self.now = now;
        }
        // Compare membership before refreshing fold rules. An insertion may
        // update the counts, but must not flush pending sibling moves.
        let mut all = input.loose();
        for project in input.all_projects() {
            all.extend(&project.conversations);
        }
        let mut i = 0;
        while i < all.len() {
            let c = all[i];
            all.extend(&c.children);
            i += 1;
        }
        let expanded = |c: &AppConversation| {
            !c.children.is_empty() && (input.fold)(&format!("{}:more", c.id), false)
        };
        if all.len() == self.pinned.len()
            && all.iter().all(|c| {
                self.pinned
                    .get(&c.id)
                    .is_some_and(|p| p.expanded == expanded(c))
            })
        {
            return;
        }
        let mut next = HashMap::with_capacity(all.len());
        if !self.pinned.is_empty() {
            self.now = now;
        }
        let mut pin = |mut list: Vec<&AppConversation>| {
            self.order(&mut list);
            for (index, c) in list.into_iter().enumerate() {
                next.insert(
                    c.id.clone(),
                    Placement {
                        index,
                        attention: c.keep_visible
                            || (c.status.is_some() && !c.local_status)
                            || Some(c.id.as_str()) == input.current_conversation()
                            || holds(&c.children, input.current_conversation()),
                        stopped: c.stopped_ms,
                        expanded: expanded(c),
                    },
                );
            }
        };
        pin(input.loose());
        for project in input.all_projects() {
            pin(project.conversations.iter().collect());
        }
        for parent in all {
            if !parent.children.is_empty() {
                pin(parent.children.iter().collect());
            }
        }
        self.pinned = next;
    }

    fn order(&self, list: &mut [&AppConversation]) {
        if self.pinned.is_empty() || list.len() < 2 {
            return;
        }
        // New rows occupy their live slots. Only permute the survivors.
        let rank = |c: &AppConversation| self.pinned.get(&c.id).map(|p| p.index);
        if list.iter().filter_map(|c| rank(c)).is_sorted() {
            return;
        }
        let mut prior: Vec<_> = list.iter().copied().filter(|c| rank(c).is_some()).collect();
        prior.sort_by_key(|c| rank(c));
        let slots = list.iter_mut().filter(|c| rank(c).is_some());
        for (slot, old) in slots.zip(prior) {
            *slot = old;
        }
    }

    fn select(
        &self,
        children: &mut Vec<&AppConversation>,
        current: Option<&str>,
        expanded: bool,
        folded_status: &mut Option<ConversationStatus>,
    ) -> u32 {
        if children.len() < 2 {
            return 0;
        }
        self.order(children);
        // Never spend one of the three places on a mandatory row. A deep
        // selection needs its ancestor path, other deep activity gets a mark.
        let mut visible = Vec::with_capacity(children.len());
        let mut recent = Vec::with_capacity(4);
        for (i, child) in children.iter().enumerate() {
            let (attention, stopped) = self.pinned.get(&child.id).map_or(
                (
                    child.keep_visible || (child.status.is_some() && !child.local_status),
                    child.stopped_ms,
                ),
                |p| (p.attention, p.stopped),
            );
            let keep =
                attention || current == Some(child.id.as_str()) || holds(&child.children, current);
            visible.push(keep);
            if !keep && stopped > 0.0 && (0.0..86_400_000.0).contains(&(self.now - stopped)) {
                let at = recent.partition_point(|&(_, t)| t >= stopped);
                recent.insert(at, (i, stopped));
                recent.truncate(3);
            }
        }
        for (i, _) in recent {
            visible[i] = true;
        }
        let count = visible.iter().filter(|&&v| !v).count();
        if count < 2 {
            return 0;
        }
        if !expanded {
            let mut flags = visible.into_iter();
            children.retain(|child| {
                let keep = flags.next().unwrap();
                if !keep {
                    *folded_status = SUBCONVERSATION_PRESSING.into_iter().find(|s| {
                        *folded_status == Some(*s)
                            || (!child.local_status && child.status == Some(*s))
                            || showing(&child.children, *s)
                    });
                }
                keep
            });
        }
        count as u32
    }
}

/// Whether a conversation and its entire subtree are completed with nothing
/// pending, unread, failed, or currently open.
fn is_completed_subtree(c: &AppConversation, current: Option<&str>) -> bool {
    c.completed
        && c.status.is_none()
        && current != Some(c.id.as_str())
        && c.children
            .iter()
            .all(|child| is_completed_subtree(child, current))
}

#[allow(clippy::too_many_arguments)]
fn line(
    input: &Input<'_>,
    c: &AppConversation,
    depth: u8,
    branch: Option<Branch>,
    rails: u32,
    nested: bool,
    timed: bool,
    out: &mut Vec<Row>,
) {
    let parent = !c.children.is_empty();
    let mut children: Vec<_> = c.children.iter().collect();
    let mut folded_status = None;
    let (more, open, below) = if let Some(layout) = input.compact {
        let open = parent && (input.fold)(&format!("{}:more", c.id), false);
        let count = layout.select(
            &mut children,
            input.current_conversation(),
            open,
            &mut folded_status,
        );
        (Some(count), open || count == 0, 0)
    } else {
        let open = !parent || (input.fold)(&format!("{}:children", c.id), true);
        if !open {
            folded_status = SUBCONVERSATION_PRESSING
                .into_iter()
                .find(|s| showing(&c.children, *s));
            children.clear();
        }
        (None, open, descendants(c))
    };
    out.push(Row::Line(Line {
        id: c.id.clone(),
        title: c.title.clone(),
        icon: c.icon,
        drawn_icon: c.drawn_icon,
        detail: c.detail.clone(),
        time: c.time.clone(),
        mark: c.mark.as_ref().map(|m| (m.icon, m.label.clone())),
        status: c.status,
        folded_status,
        depth,
        branch,
        rails,
        nested,
        timed,
        active: input.current_conversation() == Some(c.id.as_str()),
        parent,
        open,
        more,
        stem: !children.is_empty(),
        descendants: below,
        menu: input.conversation_menu,
    }));
    if children.is_empty() {
        return;
    }
    // Its line goes on past its own, to its next.
    let through = if (1..32).contains(&depth) && branch == Some(Branch::Middle) {
        rails | (1 << depth)
    } else {
        rails
    };
    if input.compact.is_none() && input.collapse_completed_children {
        let current = input.current_conversation();
        let mut active_children: Vec<&AppConversation> = Vec::new();
        let mut completed_children: Vec<&AppConversation> = Vec::new();
        for child in &children {
            if is_completed_subtree(child, current) {
                completed_children.push(child);
            } else {
                active_children.push(child);
            }
        }
        if !completed_children.is_empty() {
            let toggle_open = (input.fold)(&format!("{}:completed", c.id), false);
            for child in active_children {
                line(
                    input,
                    child,
                    depth.saturating_add(1),
                    Some(Branch::Middle),
                    through,
                    false,
                    timed,
                    out,
                );
            }
            let toggle_branch = if toggle_open {
                Branch::Middle
            } else {
                Branch::Last
            };
            out.push(Row::CompletedToggle(CompletedToggle {
                parent: c.id.clone(),
                count: completed_children.len() as u32,
                open: toggle_open,
                depth: depth.saturating_add(1),
                branch: toggle_branch,
                rails: through,
            }));
            if toggle_open {
                let n = completed_children.len();
                for (i, child) in completed_children.into_iter().enumerate() {
                    let b = if i + 1 == n {
                        Branch::Last
                    } else {
                        Branch::Middle
                    };
                    line(
                        input,
                        child,
                        depth.saturating_add(1),
                        Some(b),
                        through,
                        false,
                        timed,
                        out,
                    );
                }
            }
            return;
        }
    }
    let n = children.len();
    for (i, child) in children.into_iter().enumerate() {
        let b = if i + 1 == n {
            Branch::Last
        } else {
            Branch::Middle
        };
        line(
            input,
            child,
            depth.saturating_add(1),
            Some(b),
            through,
            false,
            timed,
            out,
        );
    }
}

/// Where the reader arrives (`current`): the projects to open (agentui's
/// ProjectRow effect: one folded there opens; folded again, it stays) and
/// the conversations whose own hold it (ConversationRow's).
pub fn arrivals(input: &Input<'_>) -> (Vec<SharedString>, Vec<SharedString>) {
    let mut projects = Vec::new();
    let mut parents = Vec::new();
    let Some(current) = input.current else {
        return (projects, parents);
    };
    let conversation = current.conversation.as_deref();
    fn ancestors(list: &[AppConversation], id: &str, out: &mut Vec<SharedString>) -> bool {
        for c in list {
            if c.id == id {
                return true;
            }
            if ancestors(&c.children, id, out) {
                out.push(c.id.clone());
                return true;
            }
        }
        false
    }
    for p in input.all_projects() {
        let held = conversation.is_some_and(|id| ancestors(&p.conversations, id, &mut parents));
        if held || current.project.as_ref() == Some(&p.id) {
            projects.push(p.id.clone());
        }
    }
    if let Some(id) = conversation {
        for c in input.loose() {
            ancestors(std::slice::from_ref(c), id, &mut parents);
        }
    }
    (projects, parents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::agent_app_sidebar::AppConversation as C;

    fn conv(id: &str, status: Option<ConversationStatus>, children: Vec<C>) -> C {
        C {
            id: SharedString::from(id.to_string()),
            title: format!("Title {id}").into(),
            status,
            children,
            ..Default::default()
        }
    }

    fn project(id: &str, conversations: Vec<C>) -> AppSidebarProject {
        AppSidebarProject {
            id: SharedString::from(id.to_string()),
            path: format!("~/code/{id}").into(),
            conversations,
            ..Default::default()
        }
    }

    fn input<'a>(
        projects: &'a [AppSidebarProject],
        target: &'a AppTarget,
        fold: &'a dyn Fn(&str, bool) -> bool,
    ) -> Input<'a> {
        Input {
            projects: Some(projects),
            groups: None,
            conversations: None,
            conversation_count: None,
            conversations_target: target,
            grouped: false,
            tree: true,
            shown: 5.0,
            current: None,
            projects_open: None,
            default_open: true,
            fold,
            new_conversation: true,
            addable: false,
            project_menu: false,
            conversation_menu: false,
            collapse_completed_children: false,
            compact: None,
        }
    }

    fn kinds(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|r| match r {
                Row::Heading(h) => format!("heading {:?}", h.section),
                Row::Group(g) => format!("group {}", g.id),
                Row::Project(p) => format!("project {} {}", p.id, p.open),
                Row::Line(l) => format!("line {} {}", l.id, l.depth),
                Row::ShowAll(s) => format!("all {} {}", s.of, s.total),
                Row::Note(n) => format!("note {}", n.of),
                Row::CompletedToggle(t) => format!("completed {} {} {}", t.parent, t.count, t.open),
            })
            .collect()
    }

    #[test]
    fn a_tree_lists_each_projects_first_conversations_then_show_all() {
        let projects = [
            project(
                "app",
                (0..7)
                    .map(|i| conv(&format!("a{i}"), None, vec![]))
                    .collect(),
            ),
            project("docs", vec![]),
        ];
        let target = AppTarget::default();
        let fold = |_: &str, d: bool| d;
        let i = input(&projects, &target, &fold);
        let rows = super::rows(&i, &names(i.projects, None, false));
        assert_eq!(
            kinds(&rows),
            [
                "heading Projects",
                "project app true",
                "line a0 0",
                "line a1 0",
                "line a2 0",
                "line a3 0",
                "line a4 0",
                "all app 7",
                "project docs true",
                "note docs",
            ]
        );
    }

    #[test]
    fn a_closed_project_shows_its_status_in_its_counts_place() {
        let projects = [project(
            "app",
            vec![
                conv("a", Some(ConversationStatus::Running), vec![]),
                conv(
                    "b",
                    None,
                    vec![conv("c", Some(ConversationStatus::Waiting), vec![])],
                ),
            ],
        )];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let i = input(&projects, &target, &open);
        let Row::Project(p) = &super::rows(&i, &HashMap::new())[1] else {
            panic!()
        };
        assert_eq!(p.count.as_deref(), Some("2"));
        assert_eq!(p.status, Some(ConversationStatus::Waiting));
        let closed = |k: &str, d: bool| if k == "app:project" { false } else { d };
        let i = input(&projects, &target, &closed);
        let rows = super::rows(&i, &HashMap::new());
        let Row::Project(p) = &rows[1] else { panic!() };
        assert_eq!(p.count, None);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn children_branch_and_fold_with_the_pressing_status() {
        let projects = [project(
            "app",
            vec![conv(
                "p",
                Some(ConversationStatus::Running),
                vec![
                    conv(
                        "c1",
                        None,
                        vec![conv("g", Some(ConversationStatus::Waiting), vec![])],
                    ),
                    conv("c2", None, vec![]),
                ],
            )],
        )];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let i = input(&projects, &target, &open);
        let rows = super::rows(&i, &HashMap::new());
        let lines: Vec<&Line> = rows
            .iter()
            .filter_map(|r| if let Row::Line(l) = r { Some(l) } else { None })
            .collect();
        assert_eq!(lines.len(), 4);
        assert_eq!((lines[1].depth, lines[1].branch), (1, Some(Branch::Middle)));
        // The grandchild: c1's line goes on past it to c2.
        assert_eq!((lines[2].depth, lines[2].rails), (2, 1 << 1));
        assert_eq!(lines[3].branch, Some(Branch::Last));
        assert_eq!(lines[0].descendants, 3);
        let folded = |k: &str, d: bool| if k == "p:children" { false } else { d };
        let i = input(&projects, &target, &folded);
        let rows = super::rows(&i, &HashMap::new());
        let Row::Line(p) = &rows[2] else { panic!() };
        // Parent keeps its own status separately from its folded descendants' rollup.
        assert_eq!(p.status, Some(ConversationStatus::Running));
        assert_eq!(p.folded_status, Some(ConversationStatus::Waiting));
        assert_eq!(rows.len(), 3);
        let idle_parent = [project(
            "app",
            vec![conv(
                "p",
                None,
                vec![
                    conv(
                        "c1",
                        None,
                        vec![conv("g", Some(ConversationStatus::Waiting), vec![])],
                    ),
                    conv("c2", None, vec![]),
                ],
            )],
        )];
        let i = input(&idle_parent, &target, &folded);
        let rows = super::rows(&i, &HashMap::new());
        let Row::Line(p) = &rows[2] else { panic!() };
        assert_eq!(p.status, None);
        assert_eq!(p.folded_status, Some(ConversationStatus::Waiting));
    }

    #[test]
    fn arriving_opens_the_project_and_the_conversations_above() {
        let projects = [project(
            "app",
            vec![conv(
                "p",
                None,
                vec![conv("c", None, vec![conv("g", None, vec![])])],
            )],
        )];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let current = AppCurrent {
            conversation: Some("g".into()),
            ..Default::default()
        };
        let mut i = input(&projects, &target, &open);
        i.current = Some(&current);
        let (p, parents) = arrivals(&i);
        assert_eq!(p, ["app"]);
        assert_eq!(parents, ["c", "p"]);
    }

    #[test]
    fn groups_say_why_they_are_unavailable_and_add_only_where_usable() {
        let groups = [
            AppSidebarGroup {
                id: "local".into(),
                label: "Local".into(),
                projects: vec![project("app", vec![])],
                ..Default::default()
            },
            AppSidebarGroup {
                id: "off".into(),
                label: "Offline place".into(),
                unavailable: Some("Offline".into()),
                ..Default::default()
            },
        ];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let mut i = input(&[], &target, &open);
        i.projects = None;
        i.groups = Some(&groups);
        i.grouped = true;
        i.addable = true;
        let rows = super::rows(&i, &names(None, Some(&groups), true));
        assert_eq!(
            kinds(&rows),
            [
                "group local",
                "project app true",
                "note app",
                "group off",
                "note \u{0}group:off"
            ]
        );
        let Row::Group(off) = &rows[3] else { panic!() };
        assert!(!off.add && off.room);
    }

    #[test]
    fn line_carries_drawn_icon_flag() {
        let mut custom = conv("c1", None, vec![]);
        custom.drawn_icon = true;
        let named = conv("c2", None, vec![]);
        let projects = [project("app", vec![custom, named])];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let i = input(&projects, &target, &open);
        let rows = super::rows(&i, &names(Some(&projects), None, false));
        let lines: Vec<&Line> = rows
            .iter()
            .filter_map(|r| match r {
                Row::Line(l) => Some(l),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].drawn_icon);
        assert!(!lines[1].drawn_icon);
    }

    #[test]
    fn compact_outline_counts_only_conversations() {
        let team = (0..13)
            .map(|i| {
                let tasks = (0..1 + (i + 1) % 6)
                    .map(|j| conv(&format!("task-{i}-{j}"), None, vec![]))
                    .collect();
                let status = (i == 1).then_some(ConversationStatus::Waiting);
                conv(&format!("worker-{i}"), status, tasks)
            })
            .collect();
        let projects = [project("app", vec![conv("lead", None, team)])];
        let current = AppCurrent {
            conversation: Some("worker-0".into()),
            ..Default::default()
        };
        let target = AppTarget::default();
        let mut counts = vec![];
        for expanded in [false, true] {
            let fold = |k: &str, d| if k == "lead:more" { expanded } else { d };
            let mut i = input(&projects, &target, &fold);
            i.current = Some(&current);
            let layout = ChildLayout::default();
            i.compact = Some(&layout);
            let outline = rows(&i, &names(Some(&projects), None, false));
            // Exclude the section and project headings.
            let count = outline.len() - 2;
            eprintln!("expanded={expanded} rows={count}");
            counts.push(count);
        }
        assert_eq!(counts, [3, 16]);
    }

    fn lines(input: &Input<'_>) -> Vec<Line> {
        rows(input, &names(input.projects, None, false))
            .into_iter()
            .filter_map(|r| match r {
                Row::Line(l) => Some(l),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn inline_count_excludes_attention_selection_and_three_latest_stops() {
        use ConversationStatus::*;
        let mut children = vec![
            conv("run", Some(Running), vec![]),
            conv("wait", Some(Waiting), vec![]),
            conv("err", Some(Error), vec![]),
            conv("new", Some(Unread), vec![]),
            conv("selected", None, vec![]),
        ];
        let now = 100_000_000.0;
        for age in [4, 1, 2, 3, 86_400_000, -1] {
            let mut c = conv(&age.to_string(), None, vec![]);
            c.stopped_ms = now - f64::from(age);
            children.push(c);
        }
        let projects = [project("app", vec![conv("lead", None, children)])];
        let target = AppTarget::default();
        let current = AppCurrent {
            conversation: Some("selected".into()),
            ..Default::default()
        };
        let mut i = input(&projects, &target, &|_, d| d);
        i.current = Some(&current);
        let layout = ChildLayout {
            now,
            ..Default::default()
        };
        i.compact = Some(&layout);
        let visible = lines(&i);
        assert_eq!(visible[0].more, Some(3));
        assert_eq!(
            visible.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
            [
                "lead", "run", "wait", "err", "new", "selected", "1", "2", "3"
            ]
        );
        assert_eq!(visible.last().unwrap().branch, Some(Branch::Last));
        assert!(
            visible[1..8]
                .iter()
                .all(|l| l.branch == Some(Branch::Middle))
        );
    }

    #[test]
    fn recent_window_uses_only_real_stops_in_the_last_day() {
        let now = 100_000_000.0;
        let children = [
            ("none", 0.0),
            ("older", now - 86_400_001.0),
            ("boundary", now - 86_400_000.0),
            ("recent", now - 86_399_999.0),
            ("future", now + 1.0),
        ]
        .into_iter()
        .map(|(id, stopped_ms)| C {
            stopped_ms,
            ..conv(id, None, vec![])
        })
        .collect();
        let projects = [project("app", vec![conv("lead", None, children)])];
        let target = AppTarget::default();
        let mut i = input(&projects, &target, &|_, d| d);
        let mut layout = ChildLayout::default();
        layout.update(&i, false, now);
        layout.update(&i, true, now + 2.0);
        i.compact = Some(&layout);
        let visible = lines(&i);
        assert_eq!(visible[0].more, Some(4));
        assert_eq!(visible.len(), 2);
        assert_eq!(visible[1].id, "recent");
        let mut after = input(&projects, &target, &|_, d| d);
        layout.update(&after, false, now + 2.0);
        after.compact = Some(&layout);
        let refreshed = lines(&after);
        assert_eq!(refreshed.len(), 2);
        assert_eq!(refreshed[1].id, "future");
    }

    #[test]
    fn one_level_at_a_time_with_live_urgency_and_current_path() {
        use ConversationStatus::*;
        let team = vec![
            conv(
                "a",
                None,
                vec![
                    conv("wait", Some(Waiting), vec![]),
                    conv("x", None, vec![]),
                    conv("y", None, vec![]),
                ],
            ),
            conv("b", None, vec![conv("run", Some(Running), vec![])]),
            conv("c", None, vec![]),
        ];
        let projects = [project("app", vec![conv("lead", Some(Error), team)])];
        let target = AppTarget::default();
        let mut i = input(&projects, &target, &|_, d| d);
        let layout = ChildLayout::default();
        i.compact = Some(&layout);
        let closed = lines(&i);
        assert_eq!(closed.len(), 1);
        // Own status stays in `status`; folded children's waiting stays in `folded_status`.
        assert_eq!(closed[0].status, Some(Error));
        assert_eq!(closed[0].folded_status, Some(Waiting));
        assert!(!closed[0].stem);
        let restored = HashMap::from([("lead:more", true), ("a:more", false)]);
        let fold = |key: &str, d| restored.get(key).copied().unwrap_or(d);
        i.fold = &fold;
        let open = lines(&i);
        assert_eq!(open.len(), 6);
        assert!(open[0].open && open[0].stem);
        assert_eq!(open[0].status, Some(Error));
        assert_eq!(open[0].folded_status, None);
        assert_eq!(open[1].more, Some(2));
        assert_eq!(open[2].branch, Some(Branch::Last));
        assert_eq!(open[2].rails, 2);
        assert_eq!(open[4].status, Some(Running));
        assert_eq!(open[4].folded_status, None);
        i.fold = &|_, d| d;
        let selected = AppCurrent {
            conversation: Some("x".into()),
            ..Default::default()
        };
        i.current = Some(&selected);
        let visible = lines(&i);
        assert_eq!(visible[0].more, Some(2));
        assert_eq!(visible[1].more, Some(0));
        assert!(visible[3].active);
        assert_eq!(visible[4].id, "y");
    }

    #[test]
    fn pointer_holds_positions_but_not_status_until_leave_insert_or_toggle() {
        use ConversationStatus::*;
        let mut projects = [project(
            "app",
            vec![conv(
                "lead",
                None,
                vec![
                    conv("a", Some(Running), vec![]),
                    conv("b", None, vec![]),
                    conv("c", None, vec![]),
                ],
            )],
        )];
        let target = AppTarget::default();
        let mut layout = ChildLayout::default();
        let mut draw = |projects: &[AppSidebarProject], hover, expand| {
            let fold = |k: &str, d| if k == "lead:more" { expand } else { d };
            let mut i = input(projects, &target, &fold);
            layout.update(&i, hover, 100.0);
            i.compact = Some(&layout);
            lines(&i)
        };
        assert_eq!(draw(&projects, true, false)[1].id, "a");
        let children = &mut projects[0].conversations[0].children;
        children[0].status = None;
        children[1].status = Some(Running);
        children.swap(0, 1);
        let held = draw(&projects, true, false);
        assert_eq!(held[1].id, "a");
        assert_eq!(held[1].status, None);
        assert_eq!(held[0].status, None);
        assert_eq!(held[0].folded_status, Some(Running));
        assert_eq!(draw(&projects, false, false)[1].id, "b");
        draw(&projects, true, false);
        projects[0].conversations[0].children[0].status = None;
        assert_eq!(draw(&projects, true, false).len(), 2);
        projects[0].conversations[0]
            .children
            .push(conv("d", None, vec![]));
        assert_eq!(draw(&projects, true, false).len(), 1);
        projects[0].conversations[0].children[1].status = Some(Waiting);
        let open = draw(&projects, true, true);
        assert_eq!(open.len(), 5);
        assert_eq!(open[0].more, Some(3));
    }

    #[test]
    fn a_new_row_does_not_release_pending_moves() {
        use ConversationStatus::*;
        let mut projects = [project(
            "app",
            vec![
                conv("first", None, vec![]),
                conv("second", Some(Running), vec![]),
                conv("last", None, vec![]),
            ],
        )];
        let target = AppTarget::default();
        let mut layout = ChildLayout::default();
        let mut draw = |p: &[AppSidebarProject], held| {
            let mut i = input(p, &target, &|_, d| d);
            layout.update(&i, held, 100.0);
            i.compact = Some(&layout);
            lines(&i)
                .into_iter()
                .map(|l| (l.id.to_string(), l.status))
                .collect::<Vec<_>>()
        };
        draw(&projects, true);
        let list = &mut projects[0].conversations;
        list.swap(0, 1);
        list[0].status = None;
        list[1].status = Some(Waiting);
        assert_eq!(draw(&projects, true)[0], ("first".into(), Some(Waiting)));
        projects[0]
            .conversations
            .insert(0, conv("new", None, vec![]));
        let mut order = |p: &[AppSidebarProject], held| {
            draw(p, held)
                .into_iter()
                .map(|(id, _)| id)
                .collect::<Vec<_>>()
        };

        assert_eq!(order(&projects, true), ["new", "first", "second", "last"]);
        projects[0].conversations[0].title = "Confirmed".into();
        assert_eq!(order(&projects, true), ["new", "first", "second", "last"]);
        projects[0].conversations.remove(3);
        assert_eq!(order(&projects, true), ["new", "first", "second"]);
        assert_eq!(order(&projects, false), ["new", "second", "first"]);
    }

    #[test]
    fn subconversation_rollup_respects_local_status_priority_and_own_status() {
        use ConversationStatus::*;
        let mut seen_error = conv("seen-err", Some(Error), vec![]);
        seen_error.local_status = true;
        let idle_peer = conv("idle-peer", None, vec![]);
        let projects = [project(
            "app",
            vec![
                // Viewed error stays on the child row, does not keep it expanded, and does not roll up.
                conv(
                    "parent-quiet",
                    None,
                    vec![seen_error.clone(), idle_peer.clone()],
                ),
                // Priority: running beats unviewed error; waiting beats running.
                conv(
                    "parent-run-over-err",
                    None,
                    vec![
                        conv("c-err", None, vec![conv("g-err", Some(Error), vec![])]),
                        conv("c-run", None, vec![conv("g-run", Some(Running), vec![])]),
                    ],
                ),
                // Own status (even unread) wins over collapsed child waiting.
                conv(
                    "parent-own-wins",
                    Some(Unread),
                    vec![
                        conv("c-wait", None, vec![conv("g-wait", Some(Waiting), vec![])]),
                        idle_peer,
                    ],
                ),
            ],
        )];
        let target = AppTarget::default();
        let fold = |k: &str, d| if k == "parent-quiet:more" { false } else { d };
        let mut i = input(&projects, &target, &fold);
        let layout = ChildLayout::default();
        i.compact = Some(&layout);
        let visible = lines(&i);
        assert_eq!(visible[0].id, "parent-quiet");
        assert_eq!(visible[0].status, None);
        assert_eq!(visible[0].folded_status, None);
        assert_eq!(visible[0].more, Some(2));
        assert_eq!(visible[1].id, "parent-run-over-err");
        assert_eq!(visible[1].status, None);
        assert_eq!(visible[1].folded_status, Some(Running));
        assert_eq!(visible[2].id, "parent-own-wins");
        assert_eq!(visible[2].status, Some(Unread));
        assert_eq!(visible[2].folded_status, Some(Waiting));

        // Expanding `parent-quiet` still shows the error mark on the child itself.
        let open_fold = |k: &str, d| if k == "parent-quiet:more" { true } else { d };
        i.fold = &open_fold;
        let expanded = lines(&i);
        assert_eq!(expanded[1].id, "seen-err");
        assert_eq!(expanded[1].status, Some(Error));
        assert_eq!(expanded[1].folded_status, None);
    }

    #[test]
    fn collapses_completed_children_while_keeping_active_and_current_visible() {
        let mut done_a = conv("done-a", None, vec![]);
        done_a.completed = true;
        let mut done_b = conv("done-b", None, vec![]);
        done_b.completed = true;
        let mut done_unread = conv("done-unread", Some(ConversationStatus::Unread), vec![]);
        done_unread.completed = true;
        let running = conv("running", Some(ConversationStatus::Running), vec![]);
        let waiting = conv("waiting", Some(ConversationStatus::Waiting), vec![]);
        let failed = conv("failed", Some(ConversationStatus::Error), vec![]);
        let parent = conv(
            "parent",
            None,
            vec![running, done_a, waiting, done_b, failed, done_unread],
        );
        let projects = [project("app", vec![parent])];
        let target = AppTarget::default();
        let collapsed = |_: &str, d: bool| d;
        let mut i = input(&projects, &target, &collapsed);
        i.collapse_completed_children = true;
        let rows = super::rows(&i, &names(Some(&projects), None, false));
        assert_eq!(
            kinds(&rows),
            [
                "heading Projects",
                "project app true",
                "line parent 0",
                "line running 1",
                "line waiting 1",
                "line failed 1",
                "line done-unread 1",
                "completed parent 2 false",
            ]
        );

        // Selecting a completed child keeps it exposed while the other stays collapsed.
        let cur = AppCurrent {
            conversation: Some("done-a".into()),
            ..Default::default()
        };
        i.current = Some(&cur);
        let rows = super::rows(&i, &names(Some(&projects), None, false));
        assert_eq!(
            kinds(&rows),
            [
                "heading Projects",
                "project app true",
                "line parent 0",
                "line running 1",
                "line done-a 1",
                "line waiting 1",
                "line failed 1",
                "line done-unread 1",
                "completed parent 1 false",
            ]
        );

        // Expanding the completed group shows its children below the toggle row.
        i.current = None;
        let expanded = |k: &str, d: bool| if k == "parent:completed" { true } else { d };
        i.fold = &expanded;
        let rows = super::rows(&i, &names(Some(&projects), None, false));
        assert_eq!(
            kinds(&rows),
            [
                "heading Projects",
                "project app true",
                "line parent 0",
                "line running 1",
                "line waiting 1",
                "line failed 1",
                "line done-unread 1",
                "completed parent 2 true",
                "line done-a 1",
                "line done-b 1",
            ]
        );
    }
}
