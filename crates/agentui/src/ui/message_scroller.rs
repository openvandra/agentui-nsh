//! MessageScroller, MessageScrollerPart and MessageScrollerNear: agentui's
//! `src/components/ui/message-scroller.tsx` (over
//! `src/lib/message-scroller-primitive.tsx`), written by hand. agentui keeps
//! the reader's place by hand: a pin holding the end, windowing, scroll
//! compensation, a sent message's anchor and the space kept under it for
//! its reply. Here nsh's virtualized List does what it can natively (rows
//! near the viewport only, keys keeping rows' sizes and places when history
//! comes above, following the end), and the component adds agentui's
//! decisions on top, as the TSX library's scroller does:
//!
//! - the end is held (followed) until the reader moves away from it (a drag
//!   up, the wheel up, ArrowUp/PageUp/Home, a jump), and held again when
//!   they come back to it;
//! - a newly sent message (`scroll_anchor`) goes to the top, with space kept
//!   under it that its reply takes as it grows;
//! - `scroll_to_message` takes the reader to a message, a part of it 16pt
//!   below the viewport's start (agentui's `partMargin`), or marks it a
//!   moment (the accent fading out over `--motion-mark`);
//! - `MessageScrollerNear` tells when a view comes within a margin of the
//!   viewport (agentui's lazy media).
//!
//! A row is the app's renderer's content for its message's key, made again
//! only when a recycled cell shows another message: a prepend or an append
//! renders nothing again.
// tsx2rs-override: src/components/ui/message-scroller.tsx#MessageScroller
// source-sha256: f78f91435036eca67f3981b858bf1e8a56e84ead5025dd8a561693957956b3cd
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/message-scroller.tsx#MessageScrollerItem
// source-sha256: 2d05482448adb1468b8b04c2eab3b289cb3f068398b9a6583c568424af52a57b
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/message-scroller.tsx#useMessageScroller
// source-sha256: e44a2f94856e5968b2ceb6953db4b6209ce2dd5b8713540cf8f600fb666192ea
// source-rev: 00d0a93

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};
use std::time::Duration;

use nsh_core::prelude::*;

use crate::theme::{color, ease, motion, number};

/// agentui's `partMargin`: a part scrolled to is this far below the
/// viewport's start.
const PART_MARGIN: f32 = 16.0;
/// Within this of the end, the reader is at it (`atEnd`).
const AT_END: f64 = 24.0;
/// agentui's `highlightTime`: how long a message is marked.
const HIGHLIGHT_MS: u64 = 1200;

/// Where the reader is in a conversation: the message at the viewport's
/// start and how far into it (agentui's `MessageScrollerPosition`). Kept
/// to put them back there (`restore`, `initial_position`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerPosition {
    /// The message's key.
    pub id: SharedString,
    /// How far into it the viewport starts, in points.
    pub offset: f64,
    /// The input this measured row belongs to. Omitted for initial positions.
    pub intent: Option<f64>,
}

/// What the scroller tells of the reader's place (`onPositionChange`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerState {
    /// Monotonic for the lifetime of the scroller, across both UI runtimes.
    #[prop(default)]
    pub intent: f64,
    /// The message at the viewport's start.
    pub position: Option<MessageScrollerPosition>,
    /// The visible part and the same viewport origin relative to it.
    pub item: Option<MessageScrollerPosition>,
    /// Within 24pt of the end.
    pub at_end: bool,
    /// Following output, independently of the end button's proximity threshold.
    #[prop(default)]
    pub following: bool,
    /// At the start.
    pub at_start: bool,
    /// How far the end is, in points.
    pub distance: f64,
    /// How far it is scrolled, in points.
    pub scroll_offset: f64,
    /// The content's height, in points.
    pub content_height: f64,
    /// The viewport's height, in points.
    pub viewport_height: f64,
    /// Whether all current rows have been measured and their combined height is
    /// strictly less than the viewport's height.
    pub underfilled: bool,
}

/// What a [`MessageScroller`] asks its renderer for: a message's key.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerRow {
    /// The message's key.
    pub key: SharedString,
}

/// How `scroll_to_message` goes.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerJump {
    /// How far into the message (the part) the viewport starts, in points.
    pub offset: Option<f64>,
    /// Scrolls there rather than jumping.
    pub animated: Option<bool>,
    /// A part of the message (a `MessageScrollerPart`) to put 16pt below the
    /// viewport's start.
    pub part: Option<SharedString>,
    /// Marks the message a moment, the accent fading out.
    pub highlight: Option<bool>,
}

/// Where a scroller opens without a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MessageScrollerEdge {
    /// At the end, following it.
    #[default]
    End,
    /// At the start.
    Start,
}

/// A view watched for coming near the viewport.
struct Watcher {
    node: ElementRef,
    margin: f32,
    near: Cell<bool>,
    change: Box<dyn Fn(bool)>,
}

/// A jump to a part, done once the part and its row are laid out.
#[derive(Clone)]
struct PendingPart {
    id: SharedString,
    part: SharedString,
    owner: Option<SharedString>,
    row_offset: Option<f32>,
    offset: f32,
    version: u32,
}

#[derive(Default)]
struct Places {
    disposed: bool,
    restored: bool,
    viewport_height: f32,
    footer_height: f32,
    pending_anchor: bool,
    dragging: bool,
    check_up: bool,
    pending_jump: bool,
    jump_version: u32,
    mark_version: u32,
    serial: u32,
    reading_anchor: Option<MessageScrollerPosition>,
    reading_intent: bool,
    prev_keys: Vec<SharedString>,
    pending_part: Option<PendingPart>,
    rows: HashMap<SharedString, ElementRef>,
    parts: HashMap<SharedString, RowParts>,
    heights: HashMap<SharedString, f32>,
    positions: HashMap<SharedString, usize>,
    /// Rows inserted in this turn, whose anchor may still be on its way.
    added: Vec<SharedString>,
    watchers: Vec<Rc<Watcher>>,
    checking: bool,
    recheck: bool,
}

#[derive(Default)]
struct RowParts {
    nodes: HashMap<SharedString, (ElementRef, Option<i32>)>,
    // Mounted items in row coordinates. A scroll report needs one range
    // lookup even when the reply has hundreds of parts.
    spans: BTreeMap<i32, (SharedString, f32)>,
}

impl RowParts {
    fn get(&self, part: &str) -> Option<&ElementRef> {
        self.nodes.get(part).map(|(node, _)| node)
    }

    fn clear_span(&mut self, part: &str) {
        if let Some((_, top)) = self.nodes.get_mut(part)
            && let Some(y) = top.take()
            && self.spans.get(&y).is_some_and(|(id, _)| id == part)
        {
            self.spans.remove(&y);
        }
    }

    fn place(&mut self, part: SharedString, node: ElementRef, y: f32, height: f32) {
        if self.get(&part) != Some(&node) {
            return;
        }
        self.clear_span(&part);
        if height > 0.0 {
            let top = (y * 64.0).round() as i32;
            self.nodes.insert(part.clone(), (node, Some(top)));
            self.spans.insert(top, (part, y + height));
        }
    }
}

impl Places {
    fn visible_part(&self, row: &MessageScrollerPosition) -> Option<MessageScrollerPosition> {
        let spans = &self.parts.get(&row.id)?.spans;
        let start = (row.offset * 64.0).round() as i32;
        let (&top, (id, _)) = spans
            .range(..=start)
            .next_back()
            .filter(|(_, (_, end))| *end as f64 > row.offset)
            .or_else(|| spans.range(start..).next())?;
        let offset = row.offset - top as f64 / 64.0;
        (offset > -(self.viewport_height as f64)).then(|| MessageScrollerPosition {
            id: id.clone(),
            offset,
            intent: None,
        })
    }
}

/// Finds the index in `next` closest to `anchor` given the previous key order
/// `prev`. Returns `None` if `next` is empty or `anchor` still exists in
/// `next` (in which case the native list preserves it by key).
fn nearest_remaining_index(
    prev: &[SharedString],
    next: &HashMap<SharedString, usize>,
    anchor: &str,
) -> Option<usize> {
    if next.is_empty() || next.contains_key(anchor) {
        return None;
    }
    let Some(old_idx) = prev.iter().position(|k| k == anchor) else {
        return Some(0);
    };
    for step in 1..prev.len() {
        if let Some(after) = prev.get(old_idx + step)
            && let Some(&idx) = next.get(after)
        {
            return Some(idx);
        }
        if let Some(before_idx) = old_idx.checked_sub(step)
            && let Some(before) = prev.get(before_idx)
            && let Some(&idx) = next.get(before)
        {
            return Some(idx);
        }
    }
    // Disjoint window replacement (for example after reconnecting past the
    // tail window): land at the start of the new window, closest to older rows.
    Some(0)
}

/// A scroller's state, shared by its rows, parts and near watchers.
struct Scroller {
    list: ElementRef,
    footer: ElementRef,
    keys: Memo<Vec<SharedString>>,
    estimate: Prop<f64>,
    auto_scroll: Prop<bool>,
    follow_on_disjoint: Prop<bool>,
    holding_end: Signal<bool>,
    active_anchor: Signal<Option<SharedString>>,
    spacer: Signal<f32>,
    highlighted: Signal<Option<SharedString>>,
    mark: AnimatedValue,
    state: Signal<MessageScrollerState>,
    reports: Prop<bool>,
    emit: Box<dyn Fn(MessageScrollerEvent)>,
    places: RefCell<Places>,
}

thread_local! {
    /// The scrollers by their `instance`, for parts a TSX row makes (TSX
    /// rows cannot read a Rust context).
    static SCROLLERS: RefCell<HashMap<u64, Weak<Scroller>>> = RefCell::new(HashMap::new());
    static NEXT: Cell<u64> = const { Cell::new(1 << 40) };
    /// Who waits on the scroller an `instance` names (`ScrollerLink::watch`).
    static WATCHERS: RefCell<Vec<LinkWatcher>> = const { RefCell::new(Vec::new()) };
}

/// One who waits on a scroller: its `instance` and what it calls.
type LinkWatcher = (u64, Weak<dyn Fn()>);

/// The scroller `instance` names was made, replaced or dropped: its
/// watchers look again.
fn notify(instance: u64) {
    let due: Vec<Rc<dyn Fn()>> = WATCHERS.with(|w| {
        let mut w = w.borrow_mut();
        w.retain(|(_, f)| f.strong_count() > 0);
        w.iter()
            .filter(|(id, _)| *id == instance)
            .filter_map(|(_, f)| f.upgrade())
            .collect()
    });
    for changed in due {
        changed();
    }
}

/// The scroller a part or a watcher means: `instance`, else the one around.
fn scroller_of(instance: Option<f64>) -> Option<Rc<Scroller>> {
    match instance {
        Some(id) => SCROLLERS.with(|s| s.borrow().get(&(id as u64)).and_then(Weak::upgrade)),
        None => use_context::<ScrollerContext>().and_then(|c| c.0.upgrade()),
    }
}

/// A scroller seen from a control floating over it (`MessageScrollerLoadEarlier`):
/// agentui's `useMessageScrollerScrollable()` and its viewport to focus.
#[derive(Clone)]
pub(crate) struct ScrollerLink(Weak<Scroller>);

impl PartialEq for ScrollerLink {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}

impl ScrollerLink {
    /// The scroller `instance` names, else the one around.
    pub(crate) fn of(instance: Option<f64>) -> Option<Self> {
        scroller_of(instance).map(|s| Self(Rc::downgrade(&s)))
    }

    /// The reader is at its start (tracked).
    pub(crate) fn at_start(&self) -> bool {
        self.0
            .upgrade()
            .is_some_and(|s| s.state.with(|st| st.at_start))
    }

    /// The scroller's current state (tracked).
    pub(crate) fn state(&self) -> Option<MessageScrollerState> {
        self.0.upgrade().map(|s| s.state.get())
    }

    /// Calls `changed` whenever the scroller `instance` names is made,
    /// replaced under it or dropped, while the caller holds `changed`.
    pub(crate) fn watch(instance: f64, changed: &Rc<dyn Fn()>) {
        WATCHERS.with(|w| {
            w.borrow_mut()
                .push((instance as u64, Rc::downgrade(changed)))
        });
    }

    /// Stops following its end and drops its pending jumps: the reader's
    /// own jump comes next.
    pub(crate) fn release(&self) {
        if let Some(s) = self.0.upgrade()
            && !s.places.borrow().disposed
        {
            s.release_end();
            s.new_intent(false);
        }
    }

    /// Scrolls its viewport to `y` as a reader's jump: it stops following
    /// the end and drops pending jumps first, so a reply still streaming
    /// does not pull the reader back down.
    pub(crate) fn jump_to(&self, y: f64) {
        if let Some(s) = self.0.upgrade() {
            if s.places.borrow().disposed {
                return;
            }
            s.release_end();
            s.new_intent(false);
            s.list
                .scroll_to(Point::new(px(0.0), px(y.max(0.0) as f32)), false);
        }
    }

    /// Focuses its viewport, where the keys scroll on.
    pub(crate) fn focus(&self) {
        if let Some(s) = self.0.upgrade()
            && !s.places.borrow().disposed
        {
            s.list.focus();
        }
    }
}

/// Context holding the enclosing [`MessageScroller`]'s viewport width in points,
/// used by `Markdown` to break wide tables out past the reading column (up to `72rem`).
#[derive(Clone, Copy)]
pub(crate) struct MessageScrollerWidth(pub Signal<f32>);

/// The scroller around a Rust row.
#[derive(Clone)]
struct ScrollerContext(Weak<Scroller>);

impl Scroller {
    fn index_of(&self, id: &str) -> Option<usize> {
        let cached = self.places.borrow().positions.get(id).copied();
        self.keys.with_untracked(|keys| {
            cached
                .filter(|&i| keys.get(i).is_some_and(|k| k == id))
                .or_else(|| keys.iter().position(|k| k == id))
        })
    }

    // Invalidate both deferred commands and measurements of the previous position.
    fn cancel_jump(&self) {
        let mut p = self.places.borrow_mut();
        p.jump_version += 1;
        p.serial += 1;
        p.pending_part = None;
        p.pending_anchor = false;
        p.check_up = false;
        p.pending_jump = false;
        p.reading_anchor = None;
        p.reading_intent = false;
    }

    fn release_end(&self) {
        self.cancel_jump();
        self.holding_end.set(false);
    }

    fn new_intent(&self, end: bool) {
        {
            let mut p = self.places.borrow_mut();
            p.restored = true;
            // The reader went elsewhere: no late anchor takes them back.
            p.added.clear();
        }
        let intent = self.state.with_untracked(|s| s.intent + 1.0);
        self.state.update(|s| {
            s.intent = intent;
            if !end {
                s.following = false;
                s.at_end = s.distance <= AT_END;
            }
        });
        (self.emit)(MessageScrollerEvent::ReaderInput(intent, end));
    }

    // A key or a wheel at the boundary need not produce a scroll event.
    // A real scroll, another input or a layout already supersedes this read.
    fn measure_if_still(self: &Rc<Self>) {
        if !self.reports.get_untracked() || self.holding_end.get_untracked() {
            return;
        }
        let serial = self.places.borrow().serial;
        let me = Rc::downgrade(self);
        set_timeout(Duration::ZERO, move || {
            let Some(me) = me.upgrade() else { return };
            if me.places.borrow().serial == serial {
                me.measure(None);
            }
        });
    }

    fn reader_input(self: &Rc<Self>, up: bool) {
        self.cancel_jump();
        if self.state.with_untracked(|s| {
            s.distance > 0.5
                || (up
                    && ((s.content_height == 0.0 && !s.underfilled)
                        || (s.content_height > s.viewport_height + 0.5 && s.distance >= 0.0)))
        }) {
            self.holding_end.set(false);
        }
        self.new_intent(self.holding_end.get_untracked());
        self.measure_if_still();
    }

    fn start_drag(&self) {
        self.places.borrow_mut().dragging = true;
        // Native list follow also moves on growth without a scroll event.
        self.release_end();
        self.new_intent(false);
    }

    fn clear_stale_end(&self) {
        self.holding_end.set(false);
        self.state.update(|s| {
            if s.distance <= AT_END {
                s.distance = AT_END + 1.0;
            }
            s.at_end = false;
            s.following = false;
        });
    }

    fn end_drag(self: &Rc<Self>) {
        self.places.borrow_mut().dragging = false;
        if self.reports.get_untracked() {
            self.measure(None);
        }
        if !self.auto_scroll.get_untracked() || self.spacer.get_untracked() > 0.0 {
            return;
        }
        // The last scroll event can predate an append while held. Only a
        // visible tail, including the footer, can resume following on lift.
        let id = self.keys.with_untracked(|keys| keys.last().cloned());
        let p = self.places.borrow();
        let tail = match &id {
            Some(id) => match p.rows.get(id) {
                Some(&tail) => tail,
                None => {
                    // Other rows are mounted while the tail is not (and was not
                    // just inserted this turn), so the viewport is away from the end.
                    let unmounted_tail = !p.rows.is_empty() && !p.added.contains(id);
                    drop(p);
                    if unmounted_tail {
                        self.clear_stale_end();
                    }
                    return;
                }
            },
            None => self.footer,
        };
        // A layout can remeasure the same position without moving it.
        let version = p.jump_version;
        let offset = self.state.with_untracked(|s| s.scroll_offset);
        drop(p);
        let me = Rc::downgrade(self);
        let list = self.list;
        spawn(async move {
            let viewport = list.measure();
            let last = tail.measure();
            let (viewport, last, Some(me)) = (viewport.await, last.await, me.upgrade()) else {
                return;
            };
            let (Some(viewport), Some(last)) = (viewport, last) else {
                let p = me.places.borrow();
                let unmounted_tail = !p.disposed
                    && p.jump_version == version
                    && !p.rows.is_empty()
                    && id
                        .as_ref()
                        .is_some_and(|id| !p.rows.contains_key(id) && !p.added.contains(id));
                drop(p);
                if unmounted_tail {
                    me.clear_stale_end();
                }
                return;
            };
            let p = me.places.borrow();
            if p.disposed
                || p.jump_version != version
                || me.state.with_untracked(|s| s.scroll_offset != offset)
                || id.as_ref().is_some_and(|id| p.rows.get(id) != Some(&tail))
            {
                return;
            }
            let distance = last.page.y.0
                + last.frame.size.height.0
                + if id.is_some() { p.footer_height } else { 0.0 }
                - viewport.page.y.0
                - viewport.frame.size.height.0;
            if !me.keys.with_untracked(|keys| keys.last() == id.as_ref()) {
                // If rows were appended after the prior tail during confirmation,
                // honor the confirmed end position instead of dropping follow on
                // the newly appended row.
                let appended = id
                    .as_ref()
                    .is_none_or(|prior| p.positions.contains_key(prior));
                drop(p);
                if appended {
                    if id.is_none() || distance <= 0.5 {
                        if me.pin_end() {
                            me.state.update(|s| {
                                s.distance = 0.0;
                                s.at_end = true;
                                s.following = true;
                            });
                            if me.reports.get_untracked() {
                                me.measure(None);
                            }
                        }
                    } else {
                        me.holding_end.set(false);
                        me.state.update(|s| {
                            s.distance = (distance as f64).max(s.distance);
                            s.at_end = s.distance <= AT_END;
                            s.following = false;
                        });
                        if me.reports.get_untracked() {
                            me.measure(None);
                        }
                    }
                } else {
                    me.end_drag();
                }
                return;
            }
            drop(p);
            if distance <= 0.5 {
                let mut p = me.places.borrow_mut();
                p.reading_intent = false;
                p.reading_anchor = None;
            }
            me.holding_end.set(distance <= 0.5);
            me.state.update(|s| {
                s.distance = distance as f64;
                s.at_end = s.distance <= AT_END;
                s.following = distance <= 0.5;
            });
            if me.reports.get_untracked() {
                me.measure(None);
            }
        });
    }

    fn update_spacer(&self) {
        let id = self.active_anchor.get_untracked();
        let index = id.as_deref().and_then(|id| self.index_of(id));
        let Some(index) = index else {
            if self.spacer.get_untracked() != 0.0 {
                self.spacer.set(0.0);
            }
            return;
        };
        let p = self.places.borrow();
        let estimate = self.estimate.get_untracked() as f32;
        let viewport = p.viewport_height;
        let mut occupied = p.footer_height;
        self.keys.with_untracked(|keys| {
            for key in &keys[index..] {
                occupied += p.heights.get(key).copied().unwrap_or(estimate);
                if occupied >= viewport {
                    break;
                }
            }
        });
        drop(p);
        let next = (viewport - occupied).max(0.0);
        if self.spacer.get_untracked() != next {
            self.spacer.set(next);
        }
    }

    fn align_anchor(&self) {
        let p = self.places.borrow();
        if !p.pending_anchor || p.disposed || p.viewport_height <= 0.0 {
            return;
        }
        drop(p);
        let Some(id) = self.active_anchor.get_untracked() else {
            return;
        };
        if let Some(index) = self.index_of(&id) {
            self.list
                .scroll_to_index(index as u32, Percentage(0.0), px(0.0), false);
        }
    }

    // Only the current key order owns indices. Commands that outlive this turn
    // keep the key and resolve it again immediately before scrolling.
    fn reconcile_keys(self: &Rc<Self>, initial: Option<MessageScrollerPosition>) -> bool {
        let (target, pin) = self.keys.with_untracked(|keys| {
            let mut p = self.places.borrow_mut();
            if p.disposed {
                return (None, false);
            }
            let mut positions = HashMap::with_capacity(keys.len());
            let settled = p.added.is_empty();
            for (i, key) in keys.iter().enumerate() {
                if !p.positions.contains_key(key) {
                    p.added.push(key.clone());
                }
                positions.insert(key.clone(), i);
            }
            if settled && !p.added.is_empty() {
                let me = Rc::downgrade(self);
                set_timeout(Duration::ZERO, move || {
                    if let Some(me) = me.upgrade() {
                        me.places.borrow_mut().added.clear();
                    }
                });
            }
            p.serial += 1;
            let holding = self.holding_end.get_untracked();
            let pin = (holding
                || (self.follow_on_disjoint.get_untracked() && !p.dragging && !p.pending_jump))
                && !p.prev_keys.is_empty()
                && !keys.is_empty()
                && !p.prev_keys.iter().any(|id| positions.contains_key(id));
            let target = if !p.restored && initial.is_some() && !keys.is_empty() {
                p.restored = true;
                initial
                    .filter(|at| positions.contains_key(&at.id))
                    .map(|mut at| {
                        // A saved position may carry a previous scroller instance's intent;
                        // clear it on initial restore while preserving same-instance checks.
                        at.intent = None;
                        at
                    })
            } else if !holding && !pin && !p.dragging {
                p.reading_anchor.as_ref().and_then(|at| {
                    nearest_remaining_index(&p.prev_keys, &positions, &at.id).map(|idx| {
                        MessageScrollerPosition {
                            id: keys[idx].clone(),
                            offset: 0.0,
                            intent: at.intent,
                        }
                    })
                })
            } else {
                None
            };
            p.heights.retain(|id, _| positions.contains_key(id));
            p.positions = positions;
            p.prev_keys.clone_from(keys);
            (target, pin)
        });
        if let Some(at) = target {
            self.queue_position(at);
            return true;
        }
        if pin && self.spacer.get_untracked() <= 0.0 {
            self.pin_end();
        }
        self.places.borrow().pending_jump
    }

    // A repeated jump to the short last row can be a no-op. Avoid issuing
    // it after growth has started, or relying on a scroll event to re-pin.
    fn place_row(self: &Rc<Self>, id: &str, index: usize, offset: f32, animated: bool) {
        let stays_at_end = self.auto_scroll.get_untracked()
            && self.spacer.get_untracked() <= 0.0
            && self
                .state
                .with_untracked(|s| s.content_height > 0.0 && s.distance <= 0.5)
            && {
                let p = self.places.borrow();
                p.pending_part.is_none()
                    && p.prev_keys.last().is_some_and(|k| k == id)
                    && p.heights
                        .get(id)
                        .is_some_and(|h| h - offset + p.footer_height <= p.viewport_height + 0.5)
            };
        if stays_at_end {
            self.pin_end();
        } else {
            self.holding_end.set(false);
            self.list
                .scroll_to_index(index as u32, Percentage(0.0), px(-offset), animated);
        }
    }

    fn queue_position(self: &Rc<Self>, at: MessageScrollerPosition) {
        self.queue_reading(at, None);
    }

    fn queue_reading(
        self: &Rc<Self>,
        at: MessageScrollerPosition,
        item: Option<(MessageScrollerPosition, Option<SharedString>)>,
    ) {
        if self.places.borrow().dragging || at.intent.is_some_and(|i| !self.current_intent(i)) {
            return;
        }
        self.release_end();
        let version = {
            let mut p = self.places.borrow_mut();
            p.pending_jump = true;
            p.pending_part = item.map(|(item, owner)| PendingPart {
                owner: owner.filter(|id| id != &item.id),
                id: at.id.clone(),
                part: item.id,
                row_offset: Some(at.offset as f32),
                offset: item.offset as f32 + PART_MARGIN,
                version: p.jump_version,
            });
            p.reading_anchor = Some(at.clone());
            p.jump_version
        };
        let me = Rc::downgrade(self);
        set_timeout(Duration::ZERO, move || {
            let Some(me) = me.upgrade() else { return };
            {
                let mut p = me.places.borrow_mut();
                if p.disposed || p.jump_version != version {
                    return;
                }
                p.pending_jump = false;
            }
            // A mounted item can be aligned directly. Otherwise bring its
            // row into the window first and finish when the item lays out.
            if !me.align_part()
                && let Some(index) = me.index_of(&at.id)
            {
                // A mounted row without that part is the final fallback.
                // Do not jump later just because the reader opens a fold.
                let mut p = me.places.borrow_mut();
                if p.rows.contains_key(&at.id) && p.heights.contains_key(&at.id) {
                    p.pending_part = None;
                }
                drop(p);
                me.place_row(&at.id, index, at.offset as f32, false);
            }
            me.update_layout_state(true);
        });
    }

    fn queue_end(self: &Rc<Self>) {
        let version = self.places.borrow().jump_version;
        let me = Rc::downgrade(self);
        set_timeout(Duration::ZERO, move || {
            let Some(me) = me.upgrade() else { return };
            let mut p = me.places.borrow_mut();
            if p.disposed || p.jump_version != version {
                return;
            }
            p.pending_jump = false;
            let pin = !p.pending_anchor
                && !p.dragging
                && me.holding_end.get_untracked()
                && me.spacer.get_untracked() <= 0.0;
            drop(p);
            if pin {
                me.list.scroll_to_end(false);
            }
        });
    }

    fn current_intent(&self, intent: f64) -> bool {
        self.state.with_untracked(|s| s.intent == intent)
    }

    fn scroll_to_end(self: &Rc<Self>) {
        if self.pin_end() {
            self.new_intent(true);
        }
    }

    fn pin_end(self: &Rc<Self>) -> bool {
        if self.places.borrow().disposed || self.places.borrow().dragging {
            return false;
        }
        self.cancel_jump();
        // The list needs follow enabled during the replacement layout itself.
        // While off the edge, defer position reports until the command runs.
        // Cancelling it leaves the reader at the measured position.
        self.places.borrow_mut().pending_jump = self.state.with_untracked(|s| s.distance > 0.5);
        self.holding_end.set(true);
        self.active_anchor.set(None);
        self.spacer.set(0.0);
        self.queue_end();
        true
    }

    fn scroll_to_start(self: &Rc<Self>) {
        if self.places.borrow().disposed {
            return;
        }
        self.release_end();
        self.new_intent(false);
        let first = self.keys.with_untracked(|k| k.first().cloned());
        {
            let mut p = self.places.borrow_mut();
            p.reading_anchor = first.map(|id| MessageScrollerPosition {
                id,
                offset: 0.0,
                intent: None,
            });
        }
        self.list.scroll_to_offset(px(0.0), false);
        self.measure_if_still();
    }

    fn scroll_to_message(self: &Rc<Self>, id: &str, jump: MessageScrollerJump) -> bool {
        if self.places.borrow().disposed {
            return false;
        }
        let Some(index) = self.index_of(id) else {
            return false;
        };
        self.cancel_jump();
        let offset = jump.offset.unwrap_or(0.0) as f32;
        {
            let mut p = self.places.borrow_mut();
            p.reading_anchor = Some(MessageScrollerPosition {
                id: SharedString::from(id.to_owned()),
                offset: offset as f64,
                intent: None,
            });
            if let Some(part) = jump.part.clone() {
                p.pending_part = Some(PendingPart {
                    id: SharedString::from(id.to_owned()),
                    part,
                    owner: None,
                    row_offset: None,
                    offset,
                    version: p.jump_version,
                });
            }
            p.mark_version += 1;
        }
        if jump.highlight.unwrap_or(false) {
            self.highlight(SharedString::from(id.to_owned()));
        }
        self.place_row(id, index, offset, jump.animated.unwrap_or(false));
        self.align_part();
        true
    }

    /// Marks a message: the accent fading out over `--motion-mark`; with
    /// less motion, held while marked (agentui's `animate-highlight`).
    fn highlight(self: &Rc<Self>, id: SharedString) {
        let version = self.places.borrow().mark_version;
        self.mark.set(1.0);
        self.highlighted.set(Some(id));
        let ms = if reduce_motion() {
            HIGHLIGHT_MS as f32
        } else {
            let [a, b, c, d] = ease::UI;
            let _ = self
                .mark
                .timing(0.0, motion::MARK, Easing::Bezier(a, b, c, d));
            motion::MARK
        };
        let me = Rc::downgrade(self);
        set_timeout(Duration::from_millis(ms as u64), move || {
            if let Some(me) = me.upgrade() {
                let p = me.places.borrow();
                if !p.disposed && p.mark_version == version {
                    drop(p);
                    me.highlighted.set(None);
                }
            }
        });
    }

    /// Puts a pending part 16pt below the viewport's start, once it and its
    /// row are laid out.
    fn align_part(self: &Rc<Self>) -> bool {
        let p = self.places.borrow();
        let Some(request) = p.pending_part.clone() else {
            return false;
        };
        if p.disposed || p.pending_jump {
            return false;
        }
        let (Some(&row), Some(parts)) = (p.rows.get(&request.id), p.parts.get(&request.id)) else {
            return false;
        };
        let part = parts.get(&request.part).copied();
        let owner = request.owner.as_ref().and_then(|id| parts.get(id)).copied();
        if part.is_none() && owner.is_none() {
            return false;
        }
        drop(p);
        let me = Rc::downgrade(self);
        spawn(async move {
            // A folded file can still have a node, but no visible bounds.
            // Capture the original edit together with its file in that case.
            let row_at = row.measure();
            let part_at = part.as_ref().map(|node| node.measure());
            let owner_at = owner.as_ref().map(|node| node.measure());
            let Some(row_at) = row_at.await else { return };
            let mut at = if let Some(bounds) = part_at {
                bounds.await
            } else {
                None
            };
            let folded = request.row_offset.is_some()
                && at
                    .as_ref()
                    .is_none_or(|rect| rect.frame.size.height.0 <= 0.0);
            if folded {
                at = if let Some(bounds) = owner_at {
                    bounds.await
                } else {
                    None
                };
            }
            let Some(me) = me.upgrade() else { return };
            let mut p = me.places.borrow_mut();
            let Some(parts) = p.parts.get(&request.id) else {
                return;
            };
            let current = p.pending_part.as_ref().is_some_and(|r| {
                r.id == request.id
                    && r.part == request.part
                    && r.version == request.version
                    && r.version == p.jump_version
            });
            if p.disposed
                || !current
                || p.rows.get(&request.id) != Some(&row)
                || parts.get(&request.part).copied() != part
                || request.owner.as_ref().and_then(|id| parts.get(id)).copied() != owner
            {
                return;
            }
            p.pending_part = None;
            drop(p);
            let Some(index) = me.index_of(&request.id) else {
                return;
            };
            // The offset into a long file has no meaning on its title.
            let within = if folded {
                0.0
            } else {
                request.offset - PART_MARGIN
            };
            let Some(offset) = at
                .filter(|rect| !folded || rect.frame.size.height.0 > 0.0)
                .map(|rect| rect.page.y.0 - row_at.page.y.0 + within)
                .or(request.row_offset)
            else {
                return;
            };
            me.place_row(&request.id, index, offset, false);
            me.measure(None);
        });
        true
    }

    /// Measures where the reader is; tells the app when it listens.
    fn measure(self: &Rc<Self>, then: Option<Box<dyn FnOnce(Option<MessageScrollerPosition>)>>) {
        let serial = {
            let mut p = self.places.borrow_mut();
            p.serial += 1;
            p.serial
        };
        let me = Rc::downgrade(self);
        let list = self.list;
        spawn(async move {
            let at = list.measure_scroll_position().await;
            let Some(me) = me.upgrade() else { return };
            if me.places.borrow().disposed {
                return;
            }
            let mut position = at.and_then(|at| {
                me.keys
                    .with_untracked(|k| k.get(at.index as usize).cloned())
                    .map(|id| MessageScrollerPosition {
                        id,
                        offset: at.offset.0 as f64,
                        intent: Some(me.state.with_untracked(|s| s.intent)),
                    })
            });
            if me.places.borrow().serial == serial && !me.places.borrow().pending_jump {
                // Virtualized height corrections move the scroll offset even
                // when the viewport stays on exactly the same text.
                let check_up = std::mem::take(&mut me.places.borrow_mut().check_up);
                if check_up
                    && let Some(now) = &mut position
                    && me.state.with_untracked(|s| {
                        s.position.as_ref().is_some_and(|old| {
                            if old.id == now.id {
                                return now.offset < old.offset - 0.5;
                            }
                            let p = me.places.borrow();
                            p.positions
                                .get(&old.id)
                                .zip(p.positions.get(&now.id))
                                .is_some_and(|(from, to)| to < from)
                        })
                    })
                {
                    me.release_end();
                    me.new_intent(false);
                    now.intent = Some(me.state.with_untracked(|s| s.intent));
                }
                if !me.holding_end.get_untracked()
                    && let Some(pos) = &position
                {
                    me.places.borrow_mut().reading_anchor = Some(pos.clone());
                }
                let following = me.holding_end.get_untracked() && me.spacer.get_untracked() <= 0.0;
                let item = position
                    .as_ref()
                    .and_then(|row| me.places.borrow().visible_part(row));
                me.state.update(|s| {
                    s.item = item;
                    s.position = position.clone();
                    s.following = following;
                    s.at_end = following || s.distance <= AT_END;
                });
                if me.reports.get_untracked() {
                    (me.emit)(MessageScrollerEvent::PositionChange(
                        me.state.get_untracked(),
                    ));
                }
            }
            if let Some(then) = then {
                then(position);
            }
        });
    }

    // A virtual row may have been measured before its parts mounted.
    // Complete that report exactly once, using the same row and offset.
    fn complete_position(&self, id: &str) {
        if !self.reports.get_untracked() || self.holding_end.get_untracked() {
            return;
        }
        let item = self.state.with_untracked(|state| {
            let row = state.position.as_ref()?;
            if state.item.is_some() || row.id != id || row.intent != Some(state.intent) {
                return None;
            }
            let p = self.places.borrow();
            if p.pending_jump || p.reading_anchor.as_ref() != Some(row) {
                return None;
            }
            p.visible_part(row)
        });
        if item.is_some() {
            self.state.update(|s| s.item = item);
            (self.emit)(MessageScrollerEvent::PositionChange(
                self.state.get_untracked(),
            ));
        }
    }

    /// Measures the watched views against the viewport, one pass at a time;
    /// a request during a pass runs one more.
    fn check_near(self: &Rc<Self>) {
        {
            let mut p = self.places.borrow_mut();
            if p.checking {
                p.recheck = true;
                return;
            }
            if p.disposed || p.watchers.is_empty() {
                return;
            }
            p.checking = true;
        }
        let me = Rc::downgrade(self);
        let list = self.list;
        spawn(async move {
            // Capture viewport and watched nodes together, before scroll or layout can move them.
            let Some(this) = me.upgrade() else { return };
            let viewport = list.measure();
            let watchers: Vec<_> = this
                .places
                .borrow()
                .watchers
                .iter()
                .map(|watcher| (watcher.clone(), watcher.node.measure()))
                .collect();
            drop(this);
            if let Some(viewport) = viewport.await {
                let top = viewport.page.y.0;
                let bottom = top + viewport.frame.size.height.0;
                for (watcher, bounds) in watchers {
                    let at = bounds.await;
                    let Some(this) = me.upgrade() else { return };
                    let live = {
                        let p = this.places.borrow();
                        !p.disposed && p.watchers.iter().any(|w| Rc::ptr_eq(w, &watcher))
                    };
                    let Some(at) = at.filter(|_| live) else {
                        continue;
                    };
                    let near = at.page.y.0 + at.frame.size.height.0 >= top - watcher.margin
                        && at.page.y.0 <= bottom + watcher.margin;
                    if near != watcher.near.get() {
                        watcher.near.set(near);
                        (watcher.change)(near);
                    }
                }
            }
            let Some(this) = me.upgrade() else { return };
            let again = {
                let mut p = this.places.borrow_mut();
                p.checking = false;
                std::mem::take(&mut p.recheck) && !p.disposed
            };
            if again {
                this.check_near();
            }
        });
    }

    fn on_scroll(self: &Rc<Self>, e: &ScrollEvent) {
        if self.places.borrow().disposed {
            return;
        }
        let distance = e.content_size.height.0 - e.size.height.0 - e.offset.y.0;
        let y = e.offset.y.0 as f64;
        let (moved, up, same_size) = self.state.with_untracked(|s| {
            (
                y != s.scroll_offset,
                y < s.scroll_offset,
                (s.content_height - e.content_size.height.0 as f64).abs() <= 0.5
                    && (s.viewport_height - e.size.height.0 as f64).abs() <= 0.5,
            )
        });
        let end_like = e.content_size.height.0 <= e.size.height.0 + 0.5 || distance <= 0.5;
        let (dragging, pending, reading_anchored) = {
            let mut p = self.places.borrow_mut();
            let reading_anchored = p.reading_anchor.is_some() || p.reading_intent;
            if moved && !p.pending_jump && !end_like {
                // A fresh measurement may not arrive before the keys change.
                p.reading_intent = reading_anchored;
                p.reading_anchor = None;
            }
            (p.dragging, p.pending_jump, reading_anchored)
        };
        // A jump can report just once or not at all. Decide from the actual
        // edge, including clamping and bounce, never from the 24pt button zone.
        let short = e.content_size.height.0 <= e.size.height.0 + 0.5;
        let mut verify_end = false;
        if !dragging && !pending && e.size.height.0 > 0.0 && (short || distance <= 0.5) {
            self.places.borrow_mut().check_up = false;
            if self.auto_scroll.get_untracked()
                && !self.holding_end.get_untracked()
                && self.spacer.get_untracked() <= 0.0
                && self.places.borrow().pending_part.is_none()
            {
                if reading_anchored {
                    // A queued end report can predate the current reading position.
                    verify_end = true;
                } else {
                    self.cancel_jump();
                    self.holding_end.set(true);
                }
            }
        } else if !pending && up && (dragging || same_size) && self.holding_end.get_untracked() {
            // Wheel, key and drag inputs have already released the end.
            // For a possible scrollbar move, verify the measured position.
            if self.reports.get_untracked() && self.state.with_untracked(|s| s.position.is_some()) {
                // A smaller reverse delta can supersede this measurement.
                // Keep the comparison until the latest measurement completes.
                self.places.borrow_mut().check_up = true;
            } else if self.state.with_untracked(|s| s.distance <= 0.5) {
                self.release_end();
                self.new_intent(false);
            }
        }
        let holding = self.holding_end.get_untracked()
            && self.spacer.get_untracked() <= 0.0
            && (!pending || distance <= 0.5);
        let distance = distance as f64;
        self.state.update(|s| {
            if !verify_end {
                s.distance = distance;
                s.at_end = distance <= AT_END || holding;
            }
            s.scroll_offset = y;
            s.content_height = e.content_size.height.0 as f64;
            s.viewport_height = e.size.height.0 as f64;
            s.following = holding;
            s.at_start = e.offset.y.0 <= 1.0;
        });
        if verify_end {
            self.end_drag();
        } else if self.reports.get_untracked() {
            self.measure(None);
        }
        self.check_near();
    }

    fn update_layout_state(self: &Rc<Self>, force: bool) {
        let (viewport, underfilled) = {
            let p = self.places.borrow();
            if p.disposed {
                return;
            }
            let viewport = p.viewport_height;
            if viewport <= 0.0 {
                (0.0, false)
            } else {
                let fits = self.keys.with_untracked(|keys| {
                    let mut sum = 0.0;
                    keys.iter().all(|key| {
                        p.heights.get(key).is_some_and(|h| {
                            sum += h;
                            sum < viewport
                        })
                    })
                });
                (viewport as f64, fits)
            }
        };
        let changed = self.state.with_untracked(|s| {
            (s.viewport_height - viewport).abs() > 0.5 || s.underfilled != underfilled
        });
        if changed {
            self.state.update(|s| {
                s.viewport_height = viewport;
                s.underfilled = underfilled;
            });
        }
        if (changed || force) && self.reports.get_untracked() {
            self.measure(None);
        }
    }

    fn on_layout(self: &Rc<Self>, height: f32, initial: Option<MessageScrollerPosition>) {
        let resized = {
            let mut p = self.places.borrow_mut();
            let resized = p.viewport_height != height;
            p.viewport_height = height;
            resized
        };
        if resized
            && self.holding_end.get_untracked()
            && self.active_anchor.get_untracked().is_none()
        {
            self.queue_end();
        }
        self.update_spacer();
        self.update_layout_state(false);
        let should_restore = {
            let p = self.places.borrow();
            if p.disposed {
                return;
            }
            !p.restored
        };
        if should_restore {
            if let Some(at) = initial {
                if self.scroll_to_message(
                    &at.id,
                    MessageScrollerJump {
                        offset: Some(at.offset),
                        ..Default::default()
                    },
                ) || !self.keys.with_untracked(Vec::is_empty)
                {
                    self.places.borrow_mut().restored = true;
                }
            } else {
                self.places.borrow_mut().restored = true;
            }
        }
        if self.reports.get_untracked() {
            self.measure(None);
        }
        self.check_near();
    }
}

/// The props of [`MessageScroller`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerProps {
    /// The messages' keys, in order: rows, their sizes and the reader's
    /// place follow them.
    #[prop(default = vec![])]
    pub keys: Prop<Vec<SharedString>>,
    /// Renders a message.
    pub render_item: Prop<Option<Renderer<MessageScrollerRow>>>,
    /// A message's height before it is measured, in points (default 120).
    #[prop(default = 120.0)]
    pub estimated_item_size: Prop<f64>,
    /// Where it opens without `initial_position` (default the end).
    #[prop(default)]
    pub initial_edge: Prop<MessageScrollerEdge>,
    /// Where it opens: a place kept from before (`measure_scroll_position`).
    pub initial_position: Prop<Option<MessageScrollerPosition>>,
    /// Holds the end again when the reader comes back to it (default yes).
    #[prop(default = true)]
    pub auto_scroll: Prop<bool>,
    /// When the entire window is replaced, follow the new end instead of
    /// choosing its first row as the nearest neighbor of a missing key.
    #[prop(default)]
    pub follow_on_disjoint: Prop<bool>,
    /// A newly inserted message to put at the top, with room kept under it
    /// for its reply.
    pub scroll_anchor: Prop<Option<SharedString>>,
    /// What screen readers call it (default "Messages").
    pub label: Prop<Option<SharedString>>,
    /// Earlier messages are loading: no second `LoadMoreAtStart`.
    #[prop(default)]
    pub loading_earlier: Prop<bool>,
    /// Tells `PositionChange` (the app listens).
    #[prop(default)]
    pub reports_position: Prop<bool>,
    /// Optional content rendered before the first message.
    pub header: Prop<Option<Slot>>,
    /// Optional content rendered after the last message (above the anchor spacer).
    pub footer: Prop<Option<Slot>>,
    /// Optional content rendered when `keys` is empty.
    pub empty: Prop<Option<Slot>>,
    /// Which scroller this is, for the parts a TSX row makes (TSX's
    /// `MessageScrollerPart` `scroller`); made up when not given.
    pub instance: Prop<Option<f64>>,
    /// Its test id; a message's row is `<testID>:message:<key>`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`MessageScroller`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerEvent {
    /// A reader gesture supersedes any pending restoration.
    #[args(intent, end)]
    ReaderInput(f64, bool),
    /// The reader came near the start (`onLoadMoreAtStart`).
    LoadMoreAtStart,
    /// The reader's place changed (`onPositionChange`; with
    /// `reports_position`).
    #[args(state)]
    PositionChange(MessageScrollerState),
    /// What `measure_scroll_position` found.
    #[args(position)]
    Measured(Option<MessageScrollerPosition>),
}

/// The methods of a [`MessageScroller`]'s ref (agentui's
/// `useMessageScroller()`).
pub struct MessageScrollerMethods {
    scroller: Rc<Scroller>,
}

#[methods]
impl MessageScrollerMethods {
    /// Focuses the list (the keys then scroll it).
    pub fn focus(&self) {
        if !self.scroller.places.borrow().disposed {
            self.scroller.list.focus();
        }
    }

    /// To the end, following it again.
    pub fn scroll_to_end(&self) {
        self.scroller.scroll_to_end();
    }

    /// Follow only if the page still speaks for the current input.
    pub fn follow_end(&self, intent: f64) {
        if self.scroller.current_intent(intent) {
            self.scroller.pin_end();
        }
    }

    /// To the start.
    pub fn scroll_to_start(&self) {
        self.scroller.scroll_to_start();
    }

    /// To the message `id` (nothing when there is none).
    pub fn scroll_to_message(&self, id: SharedString, jump: Option<MessageScrollerJump>) {
        self.scroller
            .scroll_to_message(&id, jump.unwrap_or_default());
    }

    /// Back to a place kept from before.
    pub fn restore(&self, position: MessageScrollerPosition) {
        self.scroller.queue_position(position);
    }

    /// Back to an item within a row whose earlier content may have changed.
    pub fn restore_item(
        &self,
        position: MessageScrollerPosition,
        item: MessageScrollerPosition,
        owner: Option<SharedString>,
    ) {
        self.scroller.queue_reading(position, Some((item, owner)));
    }

    /// Measures where the reader is: `Measured` tells it.
    pub fn measure_scroll_position(&self) {
        let me = Rc::downgrade(&self.scroller);
        self.scroller.measure(Some(Box::new(move |position| {
            if let Some(me) = me.upgrade() {
                (me.emit)(MessageScrollerEvent::Measured(position));
            }
        })));
    }
}

/// agentui's `MessageScroller`: a conversation's messages, keyed and
/// recycled. Opens at the end and holds it as replies stream in; scrolled
/// up, what is read stays where it is, history coming above included.
/// Remake it to change conversations; keep its position to come back.
#[component(methods = MessageScrollerMethods)]
pub fn MessageScroller(
    props: MessageScrollerProps,
    cx: Scope<MessageScrollerEvent>,
) -> impl IntoElement {
    let list = element_ref();
    let footer = element_ref();
    let keys = computed(move || props.keys.get());
    let initial_end = untracked(|| {
        props.initial_position.get().is_none()
            && props.initial_edge.get() == MessageScrollerEdge::End
    });
    let scroller = Rc::new(Scroller {
        list,
        footer,
        keys,
        estimate: props.estimated_item_size,
        auto_scroll: props.auto_scroll,
        follow_on_disjoint: props.follow_on_disjoint,
        holding_end: signal(initial_end),
        active_anchor: signal(None),
        spacer: signal(0.0),
        highlighted: signal(None),
        mark: animated_value(0.0),
        // Opened at its start, it is there before any scroll is reported.
        state: signal(MessageScrollerState {
            at_end: initial_end,
            following: initial_end,
            at_start: untracked(|| {
                props.initial_position.get().is_none()
                    && props.initial_edge.get() == MessageScrollerEdge::Start
            }),
            ..Default::default()
        }),
        reports: props.reports_position,
        emit: Box::new(move |e| cx.emit(e)),
        places: RefCell::new(Places::default()),
    });
    let instance = untracked(|| props.instance.get())
        .map_or_else(|| NEXT.with(|n| n.replace(n.get() + 1)), |id| id as u64);
    SCROLLERS.with(|s| s.borrow_mut().insert(instance, Rc::downgrade(&scroller)));
    notify(instance);
    provide_context(ScrollerContext(Rc::downgrade(&scroller)));
    let scroller_width = signal(0.0f32);
    provide_context(MessageScrollerWidth(scroller_width));
    provide_context(super::code_chunks::ParentList(Some(scroller.list)));
    {
        let state = scroller.state;
        provide_context(crate::components::clamp::ClampScroll {
            viewport: scroller.list,
            offset: computed(move || state.with(|s| s.scroll_offset)),
        });
    }
    {
        let scroller = scroller.clone();
        cleanup(move || {
            let mut p = scroller.places.borrow_mut();
            p.disposed = true;
            p.serial += 1;
            p.mark_version += 1;
            p.rows.clear();
            p.parts.clear();
            p.heights.clear();
            p.prev_keys.clear();
            p.reading_anchor = None;
            p.watchers.clear();
            let removed = SCROLLERS.with(|s| {
                let mut s = s.borrow_mut();
                let mine = s
                    .get(&instance)
                    .is_some_and(|w| w.ptr_eq(&Rc::downgrade(&scroller)));
                if mine {
                    s.remove(&instance);
                }
                mine
            });
            drop(p);
            if removed {
                notify(instance);
            }
        });
    }
    cx.methods(MessageScrollerMethods {
        scroller: scroller.clone(),
    });
    // Rows and their anchor can come in either order within one update.
    {
        let scroller = scroller.clone();
        effect(move || {
            keys.with(|_| ());
            let anchor = props.scroll_anchor.get();
            untracked(|| {
                let fresh = anchor.filter(|id| {
                    let p = scroller.places.borrow();
                    !p.positions.contains_key(id) || p.added.contains(id)
                });
                let relocated = scroller.reconcile_keys(props.initial_position.get());
                scroller.update_spacer();
                if !relocated {
                    scroller.update_layout_state(true);
                }
                if let Some(id) = fresh {
                    let version = scroller.places.borrow().jump_version;
                    let me = Rc::downgrade(&scroller);
                    set_timeout(Duration::ZERO, move || {
                        let Some(me) = me.upgrade() else { return };
                        let p = me.places.borrow();
                        if p.disposed
                            || p.jump_version != version
                            || !p.positions.contains_key(&id)
                            || props.scroll_anchor.get_untracked().as_ref() != Some(&id)
                        {
                            return;
                        }
                        drop(p);
                        me.places.borrow_mut().pending_anchor = true;
                        me.active_anchor.set(Some(id));
                        me.update_spacer();
                        me.align_anchor();
                    });
                }
            });
        });
    }
    let row = {
        let scroller = scroller.clone();
        let render = props.render_item;
        let test_id = untracked(|| props.test_id.get());
        move |at: Position| message_row(scroller.clone(), render, test_id.clone(), at)
    };
    let s = scroller.clone();
    let holding = scroller.holding_end;
    let spacer = scroller.spacer;
    let spacer_view = {
        let s = s.clone();
        view()
            .h(move || px(spacer.get()))
            .on_layout(move |_: &Bounds<Points>| {
                s.align_anchor();
                let anchor = s.active_anchor.get_untracked();
                let mut p = s.places.borrow_mut();
                if anchor.is_some_and(|a| p.heights.contains_key(&a)) {
                    p.pending_anchor = false;
                }
            })
    };
    let footer_view = {
        let s_layout = s.clone();
        view()
            .element_ref(&footer)
            .child(when(
                move || props.footer.with(Option::is_some),
                move || {
                    let s_layout = s_layout.clone();
                    view()
                        .on_layout(move |b: &Bounds<Points>| {
                            let h = b.size.height.0;
                            let changed = {
                                let mut p = s_layout.places.borrow_mut();
                                if (p.footer_height - h).abs() > 0.5 {
                                    p.footer_height = h;
                                    true
                                } else {
                                    false
                                }
                            };
                            if changed {
                                s_layout.update_spacer();
                            }
                        })
                        .child(props.footer.place(|e| e))
                },
            ))
            .child(spacer_view)
    };
    // A held end survives geometry changes while rows are rebuilt; not held,
    // nothing is followed (TSX's `autoscrollToBottomThreshold: undefined`).
    // Explicitly restore the non-following base config when `on` becomes false
    // so `follow_end(f32::MAX)` can never remain active while scrolled up.
    let mut base = crate::scroll::page_list(|| 0usize, |_: Position| view());
    if initial_end {
        base = base.initial_scroll_at_end();
    }
    let no_follow = *base.config();
    let follow = *base.follow_end(px(f32::MAX)).config();
    let mut list_el = crate::scroll::page_list(move || keys.with(Vec::len), row);
    list_el = list_el.layout(
        move || spacer.get() <= 0.0 && holding.get(),
        move |c, on: bool| {
            *c = if on { follow } else { no_follow };
        },
    );
    let mut list_el = list_el
        .keys(move || keys.get())
        .element_ref(&list)
        .focusable(true)
        .focus_visible(|s| {
            s.ring(px(3.0))
                .ring_inset()
                .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
        })
        .optional_label(move || Some(props.label.get().unwrap_or_else(|| "Messages".into())))
        .estimated_item_size(move || px(props.estimated_item_size.get() as f32))
        .footer(footer_view)
        .on_load_more_at_start({
            let s = s.clone();
            move || {
                if !s.places.borrow().disposed && !props.loading_earlier.get_untracked() {
                    cx.emit(MessageScrollerEvent::LoadMoreAtStart);
                }
            }
        })
        .on_scroll({
            let s = s.clone();
            move |e: &ScrollEvent| s.on_scroll(e)
        })
        .on_wheel({
            let s = s.clone();
            move |e: &WheelEvent| {
                let dy = match e.delta {
                    WheelDelta::Points(p) => p.y.0,
                    WheelDelta::Lines(l) => l.y,
                };
                if dy != 0.0 {
                    s.reader_input(dy < 0.0);
                }
            }
        })
        .on_key_down({
            let s = s.clone();
            move |e: &KeyEvent| match e.key.as_ref() {
                "ArrowUp" | "PageUp" | "Home" => s.reader_input(true),
                "ArrowDown" | "PageDown" => s.reader_input(false),
                "End" => s.scroll_to_end(),
                _ => {}
            }
        })
        .on_scroll_drag_start({
            let s = s.clone();
            move |_: &Point<Points>| s.start_drag()
        })
        .on_scroll_drag_end({
            let s = s.clone();
            move |_: &Point<Points>| s.end_drag()
        })
        .on_layout({
            let s = s.clone();
            move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if (scroller_width.get_untracked() - w).abs() > 0.5 {
                    scroller_width.set(w);
                }
                let initial = untracked(|| props.initial_position.get());
                s.on_layout(b.size.height.0, initial)
            }
        })
        .flex_1()
        .min_h_0();
    if untracked(|| props.header.with(Option::is_some)) {
        list_el = list_el.header(props.header.place(|e| e));
    }
    if untracked(|| props.empty.with(Option::is_some)) {
        list_el = list_el.empty(props.empty.place(|e| e));
    }
    if initial_end {
        list_el = list_el.initial_scroll_at_end();
    }
    if let Some(id) = untracked(|| props.test_id.get()) {
        list_el = list_el.test_id(&id);
    }
    list_el
}

/// A message's row: its key's content, its height told to the scroller,
/// marked while highlighted.
fn message_row(
    scroller: Rc<Scroller>,
    render: Prop<Option<Renderer<MessageScrollerRow>>>,
    test_id: Option<SharedString>,
    at: Position,
) -> AnyElement {
    let keys = scroller.keys;
    let key = computed(move || {
        keys.with(|k| k.get(at.index()).cloned())
            .unwrap_or_default()
    });
    let node = element_ref();
    {
        let s = Rc::downgrade(&scroller);
        effect(move || {
            let id = key.get();
            let Some(me) = s.upgrade() else { return };
            me.places.borrow_mut().rows.insert(id.clone(), node);
            let s = s.clone();
            cleanup(move || {
                if let Some(me) = s.upgrade() {
                    let mut p = me.places.borrow_mut();
                    if p.rows.get(&id).is_some_and(|n| *n == node) {
                        p.rows.remove(&id);
                    }
                }
            });
        });
    }
    let highlighted = scroller.highlighted;
    let mark = scroller.mark;
    let marked = move || highlighted.with(|h| h.as_ref() == Some(&key.get()));
    let weak = Rc::downgrade(&scroller);
    // A recycled cell showing another message is that message's row.
    dynamic(move || {
        let id = key.get();
        let s = weak.clone();
        let mut row = view()
            .element_ref(&node)
            .relative()
            .min_w_0()
            .flex_shrink_0()
            .on_layout(move |b: &Bounds<Points>| {
                let Some(me) = s.upgrade() else { return };
                let id = key.get_untracked();
                let height = b.size.height.0;
                {
                    let mut p = me.places.borrow_mut();
                    if p.heights.get(&id) == Some(&height) {
                        return;
                    }
                    p.heights.insert(id, height);
                }
                me.update_spacer();
                me.update_layout_state(false);
                me.align_part();
            })
            // agentui's `data-highlighted:bg-accent animate-highlight`, under the content.
            .child(when(marked, move || {
                view()
                    .absolute()
                    .inset_0()
                    .rounded(px(number::radius_xl()))
                    .bg(color::accent())
                    .bind_opacity(&mark)
                    .pointer_events(PointerEvents::None)
            }))
            .child(
                untracked(|| render.get())
                    .map(|r| r.render(id.clone(), MessageScrollerRow { key: id.clone() })),
            );
        if let Some(t) = &test_id {
            row = row.test_id(&format!("{t}:message:{id}"));
        }
        row
    })
}

fn register_part(s: &Rc<Scroller>, id: SharedString, part: SharedString, node: ElementRef) {
    let mut p = s.places.borrow_mut();
    let entries = p.parts.entry(id.clone()).or_default();
    entries.clear_span(&part);
    entries.nodes.insert(part.clone(), (node, None));
    let s = Rc::downgrade(s);
    cleanup(move || {
        let Some(s) = s.upgrade() else { return };
        let mut p = s.places.borrow_mut();
        if let Some(entries) = p.parts.get_mut(&id)
            && entries.get(&part) == Some(&node)
        {
            entries.clear_span(&part);
            entries.nodes.remove(&part);
            if entries.nodes.is_empty() {
                p.parts.remove(&id);
            }
        }
    });
}

// The original turn node provides the reading anchor without a layout wrapper.
pub(crate) fn track_part(
    instance: f64,
    id: SharedString,
    part: SharedString,
    node: ElementRef,
) -> impl Fn(&Bounds<Points>) {
    let weak = scroller_of(Some(instance)).map(|s| {
        register_part(&s, id.clone(), part.clone(), node);
        Rc::downgrade(&s)
    });
    move |bounds: &Bounds<Points>| {
        let Some(s) = weak.as_ref().and_then(Weak::upgrade) else {
            return;
        };
        if bounds.size.height.0 <= 0.0 {
            if let Some(entries) = s.places.borrow_mut().parts.get_mut(&id) {
                entries.place(part.clone(), node, 0.0, 0.0);
            }
            return;
        }
        let Some(row) = s.places.borrow().rows.get(&id).copied() else {
            return;
        };
        if s.places.borrow().pending_part.as_ref().is_some_and(|jump| {
            jump.id == id && (jump.part == part || jump.owner.as_ref() == Some(&part))
        }) {
            s.align_part();
        }
        let (id, part, weak) = (id.clone(), part.clone(), Rc::downgrade(&s));
        spawn(async move {
            let row_at = row.measure();
            let part_at = node.measure();
            let (Some(row_at), Some(part_at)) = (row_at.await, part_at.await) else {
                return;
            };
            let Some(s) = weak.upgrade() else { return };
            let mut p = s.places.borrow_mut();
            if p.rows.get(&id) == Some(&row)
                && let Some(entries) = p.parts.get_mut(&id)
            {
                let y = part_at.page.y.0 - row_at.page.y.0;
                entries.place(part, node, y, part_at.frame.size.height.0);
                drop(p);
                s.complete_position(&id);
            }
        });
    }
}

/// The props of [`MessageScrollerPart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerPartProps {
    /// The scroller's `instance` (TSX rows); without one, the scroller
    /// around it.
    pub scroller: Prop<Option<f64>>,
    /// The message it is part of.
    #[prop(default)]
    pub message_id: Prop<SharedString>,
    /// Its name, for `scroll_to_message`'s `part`.
    #[prop(default)]
    pub part: Prop<SharedString>,
    /// What it shows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// agentui's `[data-part-id]`: a part of a message `scroll_to_message` can
/// take the reader to (an AgentTurn's step). Open the folds around it
/// before jumping.
#[component]
pub fn MessageScrollerPart(props: MessageScrollerPartProps) -> impl IntoElement {
    let node = element_ref();
    let scroller = scroller_of(untracked(|| props.scroller.get())).map(|s| Rc::downgrade(&s));
    effect(move || {
        let id = props.message_id.get();
        let part = props.part.get();
        let Some(s) = scroller.as_ref().and_then(Weak::upgrade) else {
            return;
        };
        register_part(&s, id, part, node);
        s.align_part();
    });
    view().element_ref(&node).child(props.children)
}

/// The props of [`MessageScrollerNear`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerNearProps {
    /// What it shows now (a recycled row's message): when it changes, the
    /// previous one is told it left.
    pub id: Prop<Option<SharedString>>,
    /// How near counts, in points (default 400, agentui's lazy media).
    #[prop(default = 400.0)]
    pub margin: Prop<f64>,
    /// Assumed proximity until the first measurement. A host already
    /// displaying its content can opt in to hear when it starts offscreen.
    #[prop(default)]
    pub initially_near: Prop<bool>,
    /// The scroller's `instance`; without one, the scroller around it.
    pub scroller: Prop<Option<f64>>,
    /// What it shows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`MessageScrollerNear`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerNearEvent {
    /// It came within `margin` of the viewport, or left (`onNearChange`).
    #[args(near, id)]
    NearChange(bool, Option<SharedString>),
}

/// Tells when its content comes within `margin` points of the viewport of
/// the scroller around it, and when it leaves; outside a scroller it is
/// near at once. For loading what a reader is about to see.
#[component]
pub fn MessageScrollerNear(
    props: MessageScrollerNearProps,
    cx: Scope<MessageScrollerNearEvent>,
) -> impl IntoElement {
    let node = element_ref();
    let scroller = scroller_of(untracked(|| props.scroller.get())).map(|s| Rc::downgrade(&s));
    let check = scroller.clone();
    effect(move || {
        let id = props.id.get();
        let margin = props.margin.get() as f32;
        let Some(s) = scroller.as_ref().and_then(Weak::upgrade) else {
            set_timeout(Duration::ZERO, move || {
                cx.emit(MessageScrollerNearEvent::NearChange(true, id))
            });
            return;
        };
        let told = id.clone();
        let watcher = Rc::new(Watcher {
            node,
            margin,
            near: Cell::new(props.initially_near.get()),
            change: Box::new(move |near| {
                cx.emit(MessageScrollerNearEvent::NearChange(near, told.clone()))
            }),
        });
        s.places.borrow_mut().watchers.push(watcher.clone());
        s.check_near();
        let s = Rc::downgrade(&s);
        cleanup(move || {
            if let Some(s) = s.upgrade() {
                s.places
                    .borrow_mut()
                    .watchers
                    .retain(|w| !Rc::ptr_eq(w, &watcher));
            }
            if watcher.near.get() {
                cx.emit(MessageScrollerNearEvent::NearChange(false, id));
            }
        });
    });
    view()
        .element_ref(&node)
        .on_layout(move |_: &Bounds<Points>| {
            if let Some(s) = check.as_ref().and_then(Weak::upgrade) {
                s.check_near();
            }
        })
        .child(props.children)
}

/// The props of [`MessageScrollerButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerButtonProps {
    /// The scroller's `instance`; without one, reads the enclosing scroller context.
    pub scroller: Prop<Option<f64>>,
    /// Explicit scroller position state (when passed from outside a scroller).
    pub state: Prop<Option<MessageScrollerState>>,
    /// `"end"` (default) or `"start"`.
    #[prop(default)]
    pub direction: Prop<crate::conversation::scroller::MessageScrollerDirection>,
    /// Optional summary of what waits past the edge (e.g. `"2 queued"`).
    pub summary: Prop<Option<SharedString>>,
    /// Accessible & visible button labels.
    #[prop(default)]
    pub labels: Prop<crate::conversation::scroller::MessageScrollerButtonLabels>,
    /// Optional explicit visibility override.
    pub visible: Prop<Option<bool>>,
    /// Optional test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of [`MessageScrollerButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerButtonEvent {
    /// The button was pressed.
    Press,
}

/// agentui's `MessageScrollerButton`: floating jump button that scrolls its
/// [`MessageScroller`] to the end or start and focuses the list.
#[component]
pub fn MessageScrollerButton(
    props: MessageScrollerButtonProps,
    cx: Scope<MessageScrollerButtonEvent>,
) -> impl IntoElement {
    use crate::conversation::scroller::MessageScrollerDirection;
    use crate::ui::icon::{IconName, glyph_stroked};
    use crate::ui::text::{TextSize, TextTone, TextWeight, text as ui_text};

    let around = ScrollerLink::of(None);
    let link = signal(None::<ScrollerLink>);
    effect(move || match props.scroller.get() {
        None => link.set(around.clone()),
        Some(instance) => {
            link.set(ScrollerLink::of(Some(instance)));
            let changed: Rc<dyn Fn()> = Rc::new(move || {
                let next = ScrollerLink::of(Some(instance));
                if link.with_untracked(|l| *l != next) {
                    link.set(next);
                }
            });
            ScrollerLink::watch(instance, &changed);
            cleanup(move || drop(changed));
        }
    });
    let start = move || props.direction.get() == MessageScrollerDirection::Start;
    let visible = computed(move || {
        if let Some(v) = props.visible.get() {
            return v;
        }
        let state = props
            .state
            .get()
            .or_else(|| link.with(|l| l.as_ref().and_then(ScrollerLink::state)));
        match state {
            Some(st) => {
                if start() {
                    !st.at_start
                } else {
                    !st.at_end
                }
            }
            None => false,
        }
    });
    let label = computed(move || {
        let l = props.labels.get();
        if start() {
            l.scroll_to_start
        } else {
            l.scroll_to_end
        }
    });
    let accessible_name = computed(move || match props.summary.get() {
        Some(s) if !s.is_empty() => SharedString::from(format!("{} {s}", label.get())),
        _ => label.get(),
    });
    crate::components::floating_button::floating_button()
        .visible(move || Some(visible.get()))
        .accessibility_label(move || Some(accessible_name.get()))
        .when_some(untracked(|| props.test_id.get()), |e, id| e.test_id(&id))
        .max_w(relative(0.9))
        .min_w_0()
        .overflow_hidden()
        .on_press(move || {
            // While a message is typed, the tap only puts the keyboard away.
            if untracked(crate::scroll::typing) {
                return dismiss_keyboard();
            }
            if let Some(s) = link.get_untracked().and_then(|l| l.0.upgrade()) {
                if start() {
                    s.scroll_to_start();
                } else {
                    s.scroll_to_end();
                }
                if !s.places.borrow().disposed {
                    s.list.focus();
                }
            }
            cx.emit(MessageScrollerButtonEvent::Press);
        })
        .child(
            glyph_stroked(
                move || {
                    if start() {
                        IconName::ArrowUp02
                    } else {
                        IconName::ArrowDown02
                    }
                },
                None,
                "2",
            )
            .flex_shrink_0()
            .size_3p5(),
        )
        .child(
            ui_text()
                .size(TextSize::Xs)
                .tone(TextTone::Inherit)
                .weight(TextWeight::Medium)
                .flex_shrink_0()
                .child(text(move || label.get())),
        )
        .child(when(
            move || {
                props
                    .summary
                    .with(|s| s.as_deref().is_some_and(|t| !t.is_empty()))
            },
            move || {
                ui_text()
                    .size(TextSize::Xs)
                    .tone(TextTone::Muted)
                    .flex_shrink(1.0)
                    .min_w_0()
                    .truncate()
                    .child(text(move || {
                        SharedString::from(format!("· {}", props.summary.get().unwrap_or_default()))
                    }))
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(ids: &[&str]) -> Vec<SharedString> {
        ids.iter()
            .map(|s| SharedString::from(s.to_string()))
            .collect()
    }

    #[test]
    fn nearest_remaining_index_handles_overlap_disjoint_and_truncation() {
        let nearest_remaining_index = |prev: &[SharedString], ids: &[SharedString], id: &str| {
            let current = ids
                .iter()
                .cloned()
                .enumerate()
                .map(|(i, k)| (k, i))
                .collect();
            super::nearest_remaining_index(prev, &current, id)
        };
        // Surviving anchor returns None (native list preserves it by key).
        let prev = keys(&["m-0", "m-1", "m-2", "m-3", "m-4"]);
        assert_eq!(
            nearest_remaining_index(&prev, &keys(&["m-1", "m-2", "m-3"]), "m-2"),
            None
        );

        // Forward overlap: m-1 vanished, nearest surviving is m-2 at index 0.
        assert_eq!(
            nearest_remaining_index(&prev, &keys(&["m-2", "m-3", "m-4", "m-5"]), "m-1"),
            Some(0)
        );

        // Tail truncation: m-4 vanished, nearest surviving is m-2 at index 2.
        assert_eq!(
            nearest_remaining_index(&prev, &keys(&["m-0", "m-1", "m-2"]), "m-4"),
            Some(2)
        );

        // Completely disjoint forward reset: lands at start of new window (index 0).
        assert_eq!(
            nearest_remaining_index(&prev, &keys(&["m-20", "m-21", "m-22"]), "m-2"),
            Some(0)
        );

        // With a new row before the surviving neighbor its new index is one.
        assert_eq!(
            nearest_remaining_index(&prev, &keys(&["m-pre", "m-1", "m-2"]), "m-0"),
            Some(1)
        );

        // Empty replacement returns None.
        assert_eq!(nearest_remaining_index(&prev, &[], "m-2"), None);
    }

    #[component]
    fn ReadingFixture() -> impl IntoElement {
        let ids = signal(
            (0..30)
                .map(|i| SharedString::from(format!("m-{i}")))
                .collect::<Vec<_>>(),
        );
        let extra = signal(0.0_f32);
        let after_jump = signal(SharedString::from("ready"));
        let late = signal(false);
        let reported = signal(0u32);
        let saved = signal(None::<MessageScrollerPosition>);
        let original = signal(0.0_f64);
        let get = || scroller_of(Some(42.0)).unwrap();
        let btn = |id: &'static str, press: Box<dyn Fn()>| {
            nsh_base::button().test_id(id).on_press(press).child(text(
                if id == "append-during-confirmation" {
                    "+"
                } else {
                    id
                },
            ))
        };
        view()
            .size_full()
            .flex_col()
            .child(
                view()
                    .flex_row()
                    .child(btn(
                        "middle",
                        Box::new(move || {
                            get().scroll_to_message("m-12", Default::default());
                        }),
                    ))
                    .child(btn(
                        "last",
                        Box::new(move || {
                            get().scroll_to_message("m-29", Default::default());
                        }),
                    ))
                    .child(btn(
                        "grow",
                        Box::new(move || {
                            let s = get();
                            let following = s.state.with_untracked(|st| st.following);
                            after_jump.set(
                                format!(
                                    "before growth: following={following} held={}",
                                    s.holding_end.get_untracked()
                                )
                                .into(),
                            );
                            extra.set(580.0);
                        }),
                    ))
                    .child(btn(
                        "repeat",
                        Box::new(move || {
                            let s = get();
                            let at_edge = s.state.with_untracked(|st| {
                                st.distance.abs() <= 0.5 && st.content_height > st.viewport_height
                            });
                            let before = s.holding_end.get_untracked();
                            s.scroll_to_message("m-29", Default::default());
                            // Growth can arrive before any more scroll events.
                            let after = s.holding_end.get_untracked();
                            after_jump.set(format!("edge={at_edge} held={before}/{after}").into());
                            extra.set(580.0);
                        }),
                    ))
                    .child(btn(
                        "drag",
                        Box::new(move || {
                            let s = get();
                            s.places.borrow_mut().dragging = true;
                            s.queue_position(MessageScrollerPosition {
                                id: "m-3".into(),
                                offset: 0.0,
                                intent: None,
                            });
                        }),
                    ))
                    .child(btn(
                        "replace",
                        Box::new(move || {
                            let s = get();
                            // Start exactly at the boundary between [gone, m-0, ...]
                            // and [m-0, ...]. Two writes to one signal can coalesce.
                            s.release_end();
                            {
                                let mut p = s.places.borrow_mut();
                                p.prev_keys.insert(0, "gone".into());
                                p.reading_anchor = Some(MessageScrollerPosition {
                                    id: "gone".into(),
                                    offset: 0.0,
                                    intent: None,
                                });
                            }
                            assert!(s.reconcile_keys(None));
                            assert_eq!(
                                s.places
                                    .borrow()
                                    .reading_anchor
                                    .as_ref()
                                    .unwrap()
                                    .id
                                    .as_ref(),
                                "m-0"
                            );
                            ids.update(|v| v.insert(0, "inserted".into()));
                        }),
                    ))
                    .child(btn(
                        "trim",
                        Box::new(move || {
                            ids.update(|v| {
                                v.drain(..13);
                                v.insert(0, "inserted".into());
                            });
                        }),
                    ))
                    .child(btn("clear", Box::new(move || ids.set(Vec::new()))))
                    .child(btn(
                        "shrink",
                        Box::new(move || ids.update(|v| v.truncate(14))),
                    ))
                    .child(btn(
                        "append",
                        Box::new(move || {
                            ids.update(|v| {
                                v.extend((30..42).map(|i| SharedString::from(format!("m-{i}"))));
                            })
                        }),
                    )),
            )
            .child(
                view()
                    .flex_row()
                    .child(btn("hold", Box::new(move || get().start_drag())))
                    .child(btn("lift", Box::new(move || get().end_drag())))
                    .child(btn(
                        "empty-lift",
                        Box::new(move || {
                            let s = get();
                            assert!(s.keys.with_untracked(|keys| keys.is_empty()));
                            s.start_drag();
                            s.end_drag();
                        }),
                    ))
                    .child(btn(
                        "following",
                        Box::new(move || {
                            after_jump.set(
                                format!("empty-following={}", get().holding_end.get_untracked())
                                    .into(),
                            );
                        }),
                    ))
                    .child(btn(
                        "settle",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            // A size estimate is corrected without moving the visible row.
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.content_height as f32)),
                                offset: Point::new(px(0.0), px(st.scroll_offset as f32 - 36.0)),
                                ..Default::default()
                            });
                        }),
                    ))
                    .child(btn("late", Box::new(move || late.set(true))))
                    .child(btn(
                        "inspect",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            let row = st.position.unwrap();
                            let indexed = s.places.borrow().visible_part(&row).is_some();
                            after_jump.set(
                                format!(
                                    "row={} indexed={indexed} reported={}",
                                    row.id,
                                    reported.get_untracked()
                                )
                                .into(),
                            );
                        }),
                    ))
                    .child(btn(
                        "end-first",
                        Box::new(move || {
                            let s = get();
                            let saved = s.state.get_untracked().position.unwrap();
                            s.scroll_to_end();
                            // The older page completes before the next position report.
                            s.queue_position(saved);
                        }),
                    ))
                    .child(btn(
                        "up-first",
                        Box::new(move || {
                            let s = get();
                            let saved = s.state.get_untracked().position.unwrap();
                            s.reader_input(true);
                            s.list.scroll_to_offset(px(640.0), false);
                            s.queue_position(saved);
                        }),
                    ))
                    .child(btn(
                        "page",
                        Box::new(move || {
                            let s = get();
                            let started = s.state.with_untracked(|st| st.intent);
                            s.reader_input(true);
                            s.list.scroll_to_offset(px(640.0), false);
                            // Auto-fill started while pinned and completes now.
                            MessageScrollerMethods { scroller: s }.follow_end(started);
                        }),
                    )),
            )
            .child(
                view()
                    .flex_row()
                    .child(btn(
                        "top",
                        Box::new(move || {
                            let s = get();
                            s.scroll_to_start();
                            s.list.focus();
                        }),
                    ))
                    .child(btn(
                        "focus",
                        Box::new(move || {
                            let s = get();
                            original.set(s.state.with_untracked(|st| st.intent));
                            s.list.focus();
                        }),
                    ))
                    .child(btn(
                        "away",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            let at = st.position.filter(|row| row.intent == Some(st.intent));
                            after_jump.set(
                                format!(
                                    "confirmed={} changed={}",
                                    at.is_some(),
                                    st.intent != original.get_untracked()
                                )
                                .into(),
                            );
                            saved.set(at);
                            ids.set(keys(&["other"]));
                            s.scroll_to_end();
                        }),
                    ))
                    .child(btn(
                        "return",
                        Box::new(move || {
                            let s = get();
                            ids.set(
                                (0..30)
                                    .map(|i| SharedString::from(format!("m-{i}")))
                                    .collect(),
                            );
                            if let Some(mut at) = saved.get_untracked() {
                                at.intent = Some(s.state.with_untracked(|st| st.intent));
                                s.queue_position(at);
                            }
                        }),
                    ))
                    .child(btn(
                        "earlier",
                        Box::new(move || {
                            let s = get();
                            let at = s.state.get_untracked().position.unwrap();
                            ids.update(|v| v.insert(0, "earlier".into()));
                            s.queue_position(at);
                        }),
                    ))
                    .child(btn(
                        "short-tail",
                        Box::new(move || ids.set(keys(&["m-28"]))),
                    ))
                    .child(btn(
                        "append-during-confirmation",
                        Box::new(move || {
                            let s = get();
                            s.start_drag();
                            s.end_drag();
                            ids.update(|v| v.push("m-29".into()));
                        }),
                    ))
                    .child(btn(
                        "lift-layout",
                        Box::new(move || {
                            let s = get();
                            let height = s.places.borrow().viewport_height;
                            s.end_drag();
                            s.on_layout(height, None);
                        }),
                    ))
                    .child(btn(
                        "stale-end",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            s.scroll_to_message("m-12", MessageScrollerJump::default());
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.content_height as f32)),
                                offset: Point::new(
                                    px(0.0),
                                    px((st.content_height - st.viewport_height) as f32),
                                ),
                                ..Default::default()
                            });
                            s.places.borrow_mut().pending_jump = false;
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.content_height as f32)),
                                offset: Point::new(px(0.0), px(100.0)),
                                ..Default::default()
                            });
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.content_height as f32)),
                                offset: Point::new(
                                    px(0.0),
                                    px((st.content_height - st.viewport_height) as f32),
                                ),
                                ..Default::default()
                            });
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.content_height as f32)),
                                offset: Point::new(
                                    px(0.0),
                                    px((st.content_height - st.viewport_height) as f32),
                                ),
                                ..Default::default()
                            });
                            after_jump.set(
                                format!("stale-following={}", s.holding_end.get_untracked()).into(),
                            );
                        }),
                    ))
                    .child(btn(
                        "stale-last",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            s.scroll_to_message("m-29", MessageScrollerJump::default());
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.content_height as f32)),
                                offset: Point::new(
                                    px(0.0),
                                    px((st.content_height - st.viewport_height) as f32),
                                ),
                                ..Default::default()
                            });
                            after_jump.set(
                                format!("stale-following={}", s.holding_end.get_untracked()).into(),
                            );
                        }),
                    ))
                    .child(btn(
                        "stale-short",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            s.scroll_to_message("m-12", MessageScrollerJump::default());
                            s.on_scroll(&ScrollEvent {
                                size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                content_size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                offset: Point::new(px(0.0), px(0.0)),
                                ..Default::default()
                            });
                            after_jump.set(
                                format!("stale-following={}", s.holding_end.get_untracked()).into(),
                            );
                        }),
                    ))
                    .child(btn(
                        "jitter",
                        Box::new(move || {
                            let s = get();
                            let st = s.state.get_untracked();
                            s.list.scroll_to_offset(px(640.0), false);
                            for y in [639.0, 640.0] {
                                s.on_scroll(&ScrollEvent {
                                    size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                    content_size: Size::new(
                                        px(600.0),
                                        px(st.content_height as f32),
                                    ),
                                    offset: Point::new(px(0.0), px(y)),
                                    ..Default::default()
                                });
                            }
                        }),
                    )),
            )
            .child(text(move || after_jump.get()))
            .child(
                view().flex_1().min_h_0().test_id("viewport").child(
                    message_scroller()
                        .instance(Some(42.0))
                        .test_id(Some("list".into()))
                        .keys(move || ids.get())
                        .reports_position(true)
                        .estimated_item_size(80.0)
                        .on_position_change(move |s: &MessageScrollerState| {
                            if s.item
                                .as_ref()
                                .is_some_and(|at| at.id.as_ref() == "late-item")
                            {
                                reported.update(|n| *n += 1);
                            }
                        })
                        .render_item(move |row: &MessageScrollerRow| {
                            let middle = row.key.as_ref() == "m-12";
                            let last = row.key.as_ref() == "m-29";
                            view()
                                .h(move || px(80.0 + if last { extra.get() } else { 0.0 }))
                                .child(text(format!("Row {}", row.key)))
                                .child(when(
                                    move || middle && late.get(),
                                    move || {
                                        let node = element_ref();
                                        view().absolute().inset_0().element_ref(&node).on_layout(
                                            track_part(
                                                42.0,
                                                "m-12".into(),
                                                "late-item".into(),
                                                node,
                                            ),
                                        )
                                    },
                                ))
                                .into_element()
                        }),
                ),
            )
    }

    fn reader() -> nsh_testing::Headless {
        reader_on(nsh_core::platform::Os::MacOs)
    }

    fn reader_on(os: nsh_core::platform::Os) -> nsh_testing::Headless {
        let root =
            nsh_testing::windowed_root::<ReadingFixture>().tokens(crate::theme::snapshot_tokens());
        let mut config = nsh_engine::EngineConfig::new(root);
        config.viewport = Size::new(px(680.0), px(400.0));
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        config.environment.os = os;
        let mut app = nsh_testing::Headless::start(config).unwrap();
        app.wait_for("text:Row m-29").unwrap();
        app.press("id:middle").unwrap();
        app.wait_for("text:Row m-12").unwrap();
        app.wait(Duration::from_millis(100)).unwrap();
        app
    }

    fn check_stationary_input(action: &str) {
        // The headless driver dispatches raw key events in Linux mode.
        let mut app = match action {
            "horizontal" | "wheel" | "start" => reader(),
            _ => reader_on(nsh_core::platform::Os::Linux),
        };
        let horizontal = action == "horizontal";
        let row = if horizontal {
            "id:list:message:m-12"
        } else {
            "id:list:message:m-0"
        };
        let y = |app: &mut nsh_testing::Headless| {
            app.screen()
                .layout(row)
                .unwrap()
                .map_or(f32::NAN, |r| r.bounds.origin.y.0)
        };
        if !horizontal {
            app.press("id:top").unwrap();
            app.wait_for("text:Row m-0").unwrap();
        }
        app.wait(Duration::from_millis(160)).unwrap();
        let before = y(&mut app);
        assert!(before.is_finite());
        for command in ["id:away", "id:earlier"] {
            app.press("id:focus").unwrap();
            app.wait(Duration::from_millis(80)).unwrap();
            match action {
                "horizontal" => app.wheel("id:list", Point::new(px(48.0), px(0.0))).unwrap(),
                "start" => app.press("id:top").unwrap(),
                "wheel" => app.wheel("id:list", Point::new(px(0.0), px(-8.0))).unwrap(),
                key => app.press_key(key).unwrap(),
            }
            app.wait(Duration::from_millis(160)).unwrap();
            app.press(command).unwrap();
            app.wait(Duration::from_millis(160)).unwrap();
            if command == "id:away" {
                let screen = app.screen();
                let expected = if horizontal {
                    "confirmed=true changed=false"
                } else {
                    "confirmed=true changed=true"
                };
                assert!(
                    screen.texts().contains(&expected),
                    "{action}: {:?}",
                    screen.texts()
                );
                app.press("id:return").unwrap();
                app.wait(Duration::from_millis(240)).unwrap();
            }
            let drift = y(&mut app) - before;
            assert!(drift.abs() <= 1.0, "{action} then {command}: drift={drift}");
        }
    }

    #[test]
    fn stationary_home_preserves_the_first_row() {
        check_stationary_input("Home");
    }

    #[test]
    fn stationary_page_up_preserves_the_first_row() {
        check_stationary_input("PageUp");
    }

    #[test]
    fn stationary_arrow_up_preserves_the_first_row() {
        check_stationary_input("ArrowUp");
    }

    #[test]
    fn stationary_start_preserves_the_first_row() {
        check_stationary_input("start");
    }

    #[test]
    fn stationary_up_at_the_boundary_preserves_the_first_row() {
        check_stationary_input("wheel");
    }

    #[test]
    fn stationary_horizontal_wheel_preserves_the_middle_row() {
        check_stationary_input("horizontal");
    }

    #[test]
    fn stationary_layout_during_lift_resumes_following() {
        check_follow_after("id:lift-layout");
    }

    #[test]
    fn stationary_measurement_survives_a_one_point_reverse_scroll() {
        check_up("id:jitter", true);
    }

    #[test]
    fn lifting_at_the_end_resumes_following() {
        check_follow_after("id:hold");
    }

    #[test]
    fn unchanged_visible_position_keeps_following_after_layout_compensation() {
        check_follow_after("id:settle");
    }

    fn check_follow_after(action: &str) {
        let mut app = reader();
        app.press("id:last").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        if action == "id:lift-layout" {
            app.press("id:hold").unwrap();
            app.wait(Duration::from_millis(80)).unwrap();
        }
        app.press(action).unwrap();
        if action == "id:hold" {
            app.wait(Duration::from_millis(80)).unwrap();
            app.press("id:lift").unwrap();
        }
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:append").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let last = screen
            .layout("id:list:message:m-41")
            .unwrap()
            .unwrap()
            .bounds;
        let gap = last.origin.y.0 + last.size.height.0 - view.origin.y.0 - view.size.height.0;
        assert!(gap.abs() <= 1.0, "bottom drifted by {gap}");
    }

    #[test]
    fn intent_holding_the_end_still_keeps_the_same_row_across_an_append() {
        let mut app = reader();
        app.press("id:last").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        let y = |app: &mut nsh_testing::Headless| {
            app.screen()
                .layout("id:list:message:m-29")
                .unwrap()
                .map_or(f32::NAN, |row| row.bounds.origin.y.0)
        };
        let before = y(&mut app);
        app.press("id:hold").unwrap();
        app.wait(Duration::from_millis(80)).unwrap();
        app.press("id:append").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        let held = y(&mut app);
        app.press("id:lift").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        let lifted = y(&mut app);
        assert!(
            (held - before).abs() <= 1.0 && (lifted - before).abs() <= 1.0,
            "row before={before} held={held} lifted={lifted}"
        );
    }

    #[test]
    fn intent_part_arriving_after_the_row_reports_once_without_another_scroll() {
        let mut app = reader();
        app.press("id:late").unwrap();
        app.wait(Duration::from_millis(220)).unwrap();
        app.press("id:inspect").unwrap();
        app.wait(Duration::from_millis(80)).unwrap();
        let screen = app.screen();
        assert!(
            screen.texts().contains(&"row=m-12 indexed=true reported=1"),
            "{:?}",
            screen.texts()
        );
    }

    #[test]
    fn intent_end_wins_over_a_restore_created_after_the_press() {
        let mut app = reader();
        app.press("id:end-first").unwrap();
        app.wait(Duration::from_millis(140)).unwrap();
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let last = screen
            .layout("id:list:message:m-29")
            .unwrap()
            .expect("end was displaced by an older position")
            .bounds;
        let gap = last.origin.y.0 + last.size.height.0 - view.origin.y.0 - view.size.height.0;
        assert!(gap.abs() <= 1.0, "end drifted by {gap}");
    }

    #[test]
    fn intent_up_wins_over_a_restore_created_before_the_new_report() {
        check_up("id:up-first", false);
    }

    #[test]
    fn intent_page_up_wins_over_automatic_fill_before_measurement() {
        check_up("id:page", true);
    }

    fn check_up(action: &str, start_at_end: bool) {
        let mut app = reader();
        if start_at_end {
            app.press("id:last").unwrap();
            app.wait(Duration::from_millis(160)).unwrap();
        }
        app.press(action).unwrap();
        app.wait(Duration::from_millis(120)).unwrap();
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        let screen = app.screen();
        if action == "id:jitter" {
            assert!(
                screen
                    .texts()
                    .contains(&"before growth: following=false held=false"),
                "unexpected follow after reversal: {:?}",
                screen.texts()
            );
        }
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let row = screen
            .layout("id:list:message:m-8")
            .unwrap()
            .unwrap()
            .bounds;
        let drift = row.origin.y.0 - view.origin.y.0;
        assert!(drift.abs() <= 1.0, "reader displaced by {drift}");
    }

    #[test]
    fn reading_boundary_restore_cannot_interrupt_a_drag() {
        let mut app = reader();
        let row_y = |app: &mut nsh_testing::Headless| {
            app.screen()
                .layout("id:list:message:m-12")
                .unwrap()
                .unwrap()
                .bounds
                .origin
                .y
                .0
        };
        let before = row_y(&mut app);
        app.press("id:drag").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        let drift = row_y(&mut app) - before;
        assert!(drift.abs() <= 1.0, "drag interrupted by {drift}");
    }

    #[test]
    fn reading_boundary_repeated_last_jump_follows_growth_without_a_scroll_event() {
        let mut app = reader();
        app.press("id:last").unwrap();
        app.wait_for("text:Row m-29").unwrap();
        app.wait(Duration::from_millis(120)).unwrap();
        app.press("id:repeat").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let last = screen
            .layout("id:list:message:m-29")
            .unwrap()
            .unwrap()
            .bounds;
        let gap = last.origin.y.0 + last.size.height.0 - view.origin.y.0 - view.size.height.0;
        assert!(
            screen.matches("text:edge=true held=true/true").unwrap(),
            "at growth: {:?}, gap={gap}",
            screen.texts()
        );
        assert!(gap.abs() <= 1.0, "repeated jump drifted by {gap}");
    }

    #[test]
    fn stale_end_event_does_not_override_a_jump_to_middle() {
        let mut app = reader();
        app.press("id:stale-end").unwrap();
        assert!(
            app.screen().matches("text:stale-following=false").unwrap(),
            "stale end event resumed following"
        );
        app.wait_for("text:Row m-12").unwrap();
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        assert!(app.screen().matches("text:Row m-12").unwrap());
    }

    #[test]
    fn stale_end_event_does_not_override_a_tall_last_row() {
        let mut app = reader();
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        app.press("id:stale-last").unwrap();
        assert!(
            app.screen().matches("text:stale-following=false").unwrap(),
            "stale end event resumed following"
        );
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:following").unwrap();
        assert!(
            app.screen().matches("text:empty-following=false").unwrap(),
            "deferred end confirmation resumed following on tall last row: {:?}",
            app.screen().texts()
        );
        app.wait_for("text:Row m-29").unwrap();
    }

    #[test]
    fn stale_end_event_does_not_override_a_short_content_report() {
        let mut app = reader();
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        app.press("id:stale-short").unwrap();
        assert!(
            app.screen().matches("text:stale-following=false").unwrap(),
            "stale end event resumed following"
        );
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:following").unwrap();
        assert!(
            app.screen().matches("text:empty-following=false").unwrap(),
            "deferred end confirmation resumed following after short report: {:?}",
            app.screen().texts()
        );
        app.wait_for("text:Row m-12").unwrap();
    }

    #[test]
    fn visible_append_during_end_confirmation_follows_later_growth() {
        let mut app = reader();
        app.press("id:short-tail").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:append-during-confirmation").unwrap();
        app.wait_for("text:Row m-29").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:following").unwrap();
        assert!(app.screen().matches("text:empty-following=true").unwrap());
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let last = screen
            .layout("id:list:message:m-29")
            .unwrap()
            .unwrap()
            .bounds;
        let gap = last.origin.y.0 + last.size.height.0 - view.origin.y.0 - view.size.height.0;
        assert!(gap.abs() <= 1.0, "appended bottom drifted by {gap}");
    }

    #[test]
    fn landing_on_a_short_last_row_follows_later_growth() {
        let mut app = reader();
        app.press("id:last").unwrap();
        app.wait_for("text:Row m-29").unwrap();
        app.wait(Duration::from_millis(100)).unwrap();
        app.press("id:grow").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let last = screen
            .layout("id:list:message:m-29")
            .unwrap()
            .unwrap()
            .bounds;
        let gap = last.origin.y.0 + last.size.height.0 - view.origin.y.0 - view.size.height.0;
        assert!(gap.abs() <= 1.0, "bottom drifted by {gap}");
    }

    #[test]
    fn clearing_then_appending_resumes_following() {
        let mut app = reader();
        app.press("id:clear").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:append").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        assert!(app.screen().matches("text:Row m-41").unwrap());
    }

    #[test]
    fn clearing_while_dragging_then_appending_resumes_following() {
        let mut app = reader();
        app.press("id:hold").unwrap();
        app.press("id:clear").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:lift").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:append").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        assert!(app.screen().matches("text:Row m-41").unwrap());
    }

    #[test]
    fn lifting_after_empty_layout_resumes_following() {
        let mut app = reader();
        app.press("id:clear").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:empty-lift").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:following").unwrap();
        assert!(app.screen().matches("text:empty-following=true").unwrap());
        app.press("id:append").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        assert!(app.screen().matches("text:Row m-41").unwrap());
    }

    #[test]
    fn clamping_to_the_shorter_end_resumes_following() {
        let mut app = reader();
        app.press("id:shrink").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:append").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        assert!(app.screen().matches("text:Row m-41").unwrap());
    }

    #[test]
    fn queued_relocation_tracks_its_key_across_another_prepend() {
        let mut app = reader();
        app.press("id:replace").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let target = screen
            .layout("id:list:message:m-0")
            .unwrap()
            .unwrap_or_else(|| panic!("the target disappeared: {:?}", screen.texts()))
            .bounds;
        let dy = target.origin.y.0 - view.origin.y.0;
        assert!(
            dy.abs() <= 1.0,
            "relocated to an obsolete index, offset {dy}"
        );
    }

    #[test]
    fn the_first_surviving_neighbor_stays_visible_after_a_batched_trim() {
        let mut app = reader();
        app.press("id:trim").unwrap();
        app.wait(Duration::from_millis(200)).unwrap();
        let screen = app.screen();
        assert!(
            screen.matches("text:Row m-13").unwrap(),
            "lost the first remaining row: {:?}",
            screen.texts()
        );
    }

    // Drive exact native event sequences, including cases a desktop mouse cannot produce.
    #[component]
    fn InteractionProbe() -> impl IntoElement {
        let following = signal(None::<Signal<bool>>);
        let report = signal(SharedString::from("ready"));
        let first = move || {
            let s = scroller_of(Some(43.0)).unwrap();
            s.state.update(|st| {
                st.viewport_height = 300.0;
                st.content_height = 0.0;
                st.underfilled = false;
            });
            s.reader_input(true);
            report.set(format!("first held {}", s.holding_end.get_untracked()).into());
        };
        let inertia = move |stop: bool| {
            let s = scroller_of(Some(43.0)).unwrap();
            let move_to = |y| {
                s.on_scroll(&ScrollEvent {
                    size: Size::new(px(600.0), px(300.0)),
                    content_size: Size::new(px(600.0), px(1000.0)),
                    offset: Point::new(px(0.0), px(y)),
                    ..Default::default()
                })
            };
            s.release_end();
            move_to(300.0);
            s.scroll_to_end();
            if stop {
                move_to(320.0);
            }
            s.reader_input(false);
            if !stop {
                move_to(320.0);
            }
            let state = s.state.get_untracked();
            report.set(format!("inertia held {} button {}", state.following, !state.at_end).into());
        };
        let run = move || {
            let s = scroller_of(Some(43.0)).unwrap();
            let report_scroll = |y: f32, height: f32| {
                s.on_scroll(&ScrollEvent {
                    size: Size::new(px(600.0), px(300.0)),
                    content_size: Size::new(px(600.0), px(height)),
                    offset: Point::new(px(0.0), px(y)),
                    ..Default::default()
                });
            };
            let held = || s.holding_end.get_untracked();
            report_scroll(700.0, 1000.0);
            report_scroll(730.0, 1000.0);
            s.places.borrow_mut().dragging = true;
            report_scroll(720.0, 1000.0);
            s.places.borrow_mut().dragging = false;
            report_scroll(700.0, 1000.0);
            let bounce = held();
            // No scroll notification for a command already at the end.
            s.scroll_to_end();
            report_scroll(400.0, 1000.0);
            let single = held();
            report_scroll(0.0, 200.0);
            s.reader_input(true);
            let short = held();
            s.scroll_to_start();
            report_scroll(0.0, 1000.0);
            report_scroll(690.0, 1000.0);
            let near = held();
            report_scroll(700.0, 1000.0);
            for i in 1..=12 {
                report_scroll(700.0 - i as f32 * 0.25, 1000.0);
            }
            let slow = held();
            report_scroll(700.0, 1000.0);
            s.list.scroll_to_end(false);
            report.set(
                format!("bounce={bounce} near={near} slow={slow} single={single} short={short}")
                    .into(),
            );
        };
        let layout = move || {
            let s = scroller_of(Some(43.0)).unwrap();
            let report_scroll = |y: f32, height: f32| {
                s.on_scroll(&ScrollEvent {
                    size: Size::new(px(600.0), px(300.0)),
                    content_size: Size::new(px(600.0), px(height)),
                    offset: Point::new(px(0.0), px(y)),
                    ..Default::default()
                });
            };
            let held = || s.holding_end.get_untracked();
            report_scroll(680.0, 1200.0);
            let layout = held();
            // The replacement can settle over two notifications. The
            // second has the same new size but still starts far from the end.
            report_scroll(660.0, 1200.0);
            let settling = held();
            s.scroll_to_message("m-12", Default::default());
            report_scroll(500.0, 1000.0);
            report_scroll(610.0, 1000.0);
            let stale = s.places.borrow().reading_anchor.is_some();
            report.set(
                report
                    .get_untracked()
                    .replace(
                        " single=",
                        &format!(" layout={layout} settling={settling} stale={stale} single="),
                    )
                    .into(),
            );
        };
        view()
            .size_full()
            .flex_col()
            .child(
                nsh_base::button()
                    .test_id("run")
                    .on_press(run)
                    .child(text("run")),
            )
            .child(
                nsh_base::button()
                    .test_id("first")
                    .on_press(first)
                    .child(text("First")),
            )
            .child(
                nsh_base::button()
                    .test_id("inertia")
                    .on_press(move || inertia(false))
                    .child(text("Inertia")),
            )
            .child(
                nsh_base::button()
                    .test_id("stop")
                    .on_press(move || inertia(true))
                    .child(text("Stop")),
            )
            .child(
                nsh_base::button()
                    .test_id("confirm")
                    .on_press(move || {
                        let s = scroller_of(Some(43.0)).unwrap();
                        following.set(Some(s.holding_end));
                        s.end_drag();
                    })
                    .child(text("Confirm")),
            )
            .child(
                nsh_base::button()
                    .test_id("layout")
                    .on_press(layout)
                    .child(text("Layout")),
            )
            .child(text(move || {
                if following.get().is_some_and(|held| held.get()) {
                    "confirmed"
                } else {
                    "reading"
                }
            }))
            .child(text(move || report.get()))
            .child(
                view().flex_1().min_h_0().child(
                    message_scroller()
                        .instance(Some(43.0))
                        .keys(keys(&["m-12", "m-25", "m-last"]))
                        .render_item(|_: &MessageScrollerRow| view().h(px(400.0)).into_element()),
                ),
            )
    }

    fn check_input(name: &str, expected: &str) {
        let root = nsh_testing::windowed_root::<InteractionProbe>()
            .tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        let id = format!("id:{name}");
        app.wait_for(&id).unwrap();
        app.press(&id).unwrap();
        app.wait(Duration::from_millis(100)).unwrap();
        let screen = app.screen();
        assert!(
            screen.texts().contains(&expected),
            "state: {:?}",
            screen.texts()
        );
    }

    #[test]
    fn intent_cancelled_end_does_not_need_a_later_scroll_event_to_show_the_button() {
        check_input("stop", "inertia held false button true");
    }

    #[test]
    fn reading_up_before_the_first_scroll_report_releases_the_end() {
        check_input("first", "first held false");
    }

    #[test]
    fn reading_inertia_cancelling_a_queued_end_keeps_the_button() {
        check_input("inertia", "inertia held false button true");
    }

    #[test]
    fn interaction_keeps_bounce_and_layout_separate_from_reader_motion() {
        let root = nsh_testing::windowed_root::<InteractionProbe>()
            .tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        app.wait_for("id:run").unwrap();
        app.press("id:run").unwrap();
        app.press("id:confirm").unwrap();
        app.wait_for("text:confirmed").unwrap();
        app.press("id:layout").unwrap();
        let screen = app.screen();
        let values = screen
            .texts()
            .into_iter()
            .find(|t| t.starts_with("bounce="))
            .unwrap();
        assert_eq!(
            values,
            "bounce=true near=false slow=false layout=true settling=true stale=false single=false short=true"
        );
    }

    #[test]
    fn button_mounted_before_scroller_tracks_late_instance() {
        #[component]
        fn LateScrollerProbe() -> impl IntoElement {
            let mounted = signal(false);
            view()
                .size_full()
                .flex_col()
                .child(
                    nsh_base::button()
                        .test_id("mount")
                        .on_press(move || mounted.set(true))
                        .child(text("Mount")),
                )
                .child(
                    message_scroller_button()
                        .scroller(Some(44.0))
                        .test_id("late-btn"),
                )
                .child(when(
                    move || mounted.get(),
                    move || {
                        view().flex_1().min_h_0().child(
                            message_scroller()
                                .instance(Some(44.0))
                                .test_id("late-list")
                                .keys(keys(&[
                                    "m-0", "m-1", "m-2", "m-3", "m-4", "m-5", "m-6", "m-7", "m-8",
                                    "m-9",
                                ]))
                                .render_item(|r: &MessageScrollerRow| {
                                    view()
                                        .h(px(120.0))
                                        .child(text(r.key.clone()))
                                        .into_element()
                                }),
                        )
                    },
                ))
        }

        let root = nsh_testing::windowed_root::<LateScrollerProbe>()
            .tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        app.wait_for("id:mount").unwrap();
        assert!(!app.screen().matches("role:button[Scroll to end]").unwrap());
        app.press("id:mount").unwrap();
        app.wait_for("id:late-list").unwrap();
        app.scroll("id:late-list", px(-400.0)).unwrap();
        app.wait_for("role:button[Scroll to end]").unwrap();
        app.press("role:button[Scroll to end]").unwrap();
        app.wait_until("button hides", Duration::from_secs(2), |s| {
            !s.matches("role:button[Scroll to end]").unwrap()
        })
        .unwrap();
    }

    #[test]
    fn full_height_append_during_end_confirmation_follows_new_tail() {
        #[component]
        fn FullHeightAppendProbe() -> impl IntoElement {
            let ids = signal(
                (0..30)
                    .map(|i| SharedString::from(format!("m-{i}")))
                    .collect::<Vec<_>>(),
            );
            let status = signal(SharedString::from("ready"));
            view()
                .size_full()
                .flex_col()
                .child(
                    view()
                        .flex_row()
                        .child(
                            nsh_base::button()
                                .test_id("confirm-append")
                                .on_press(move || {
                                    let s = scroller_of(Some(45.0)).unwrap();
                                    s.start_drag();
                                    s.end_drag();
                                    ids.update(|v| {
                                        let next = format!("m-{}", v.len());
                                        v.push(next.into());
                                    });
                                })
                                .child(text("ConfirmAppend")),
                        )
                        .child(
                            nsh_base::button()
                                .test_id("check")
                                .on_press(move || {
                                    let s = scroller_of(Some(45.0)).unwrap();
                                    status.set(
                                        format!("following={}", s.holding_end.get_untracked())
                                            .into(),
                                    );
                                })
                                .child(text("Check")),
                        )
                        .child(text(move || status.get())),
                )
                .child(
                    view().test_id("viewport").h(px(300.0)).w(px(600.0)).child(
                        message_scroller()
                            .instance(Some(45.0))
                            .test_id("list")
                            .keys(move || ids.get())
                            .render_item(|r: &MessageScrollerRow| {
                                view()
                                    .h(px(80.0))
                                    .child(text(format!("Row {}", r.key)))
                                    .into_element()
                            }),
                    ),
                )
        }

        let root = nsh_testing::windowed_root::<FullHeightAppendProbe>()
            .tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        app.wait_for("text:Row m-29").unwrap();
        app.wait(Duration::from_millis(120)).unwrap();
        app.press("id:confirm-append").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        app.press("id:check").unwrap();
        assert!(
            app.screen().matches("text:following=true").unwrap(),
            "lost follow after full-height append during end confirmation: {:?}",
            app.screen().texts()
        );
        app.wait_for("text:Row m-30").unwrap();
        let screen = app.screen();
        let view = screen.layout("id:viewport").unwrap().unwrap().bounds;
        let last = screen
            .layout("id:list:message:m-30")
            .unwrap()
            .unwrap()
            .bounds;
        let gap = last.origin.y.0 + last.size.height.0 - view.origin.y.0 - view.size.height.0;
        assert!(gap.abs() <= 1.0, "appended row m-30 drifted by {gap}");

        // Away from the tail, appending during confirmation must keep following off.
        app.scroll("id:list", px(-120.0)).unwrap();
        app.wait(Duration::from_millis(120)).unwrap();
        app.press("id:confirm-append").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        app.press("id:check").unwrap();
        assert!(
            app.screen().matches("text:following=false").unwrap(),
            "append away from tail unexpectedly resumed following: {:?}",
            app.screen().texts()
        );
    }

    #[test]
    fn stale_end_event_with_unmounted_tail_keeps_button_visible() {
        #[component]
        fn UnmountedTailProbe() -> impl IntoElement {
            let ids = signal(
                (0..50)
                    .map(|i| SharedString::from(format!("m-{i}")))
                    .collect::<Vec<_>>(),
            );
            let status = signal(SharedString::from("ready"));
            view()
                .size_full()
                .flex_col()
                .child(
                    view()
                        .flex_row()
                        .child(
                            nsh_base::button()
                                .test_id("jump-m5")
                                .on_press(move || {
                                    let s = scroller_of(Some(46.0)).unwrap();
                                    s.scroll_to_message("m-5", MessageScrollerJump::default());
                                })
                                .child(text("JumpM5")),
                        )
                        .child(
                            nsh_base::button()
                                .test_id("stale-unmounted")
                                .on_press(move || {
                                    let s = scroller_of(Some(46.0)).unwrap();
                                    assert!(
                                        !s.places.borrow().rows.contains_key("m-49"),
                                        "expected tail row m-49 to be unmounted"
                                    );
                                    // Simulate stale zero distance before the stale end report.
                                    s.state.update(|st| {
                                        st.distance = 0.0;
                                        st.at_end = true;
                                    });
                                    let st = s.state.get_untracked();
                                    s.on_scroll(&ScrollEvent {
                                        size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                        content_size: Size::new(
                                            px(600.0),
                                            px(st.content_height as f32),
                                        ),
                                        offset: Point::new(
                                            px(0.0),
                                            px((st.content_height - st.viewport_height) as f32),
                                        ),
                                        ..Default::default()
                                    });
                                    let after = s.state.get_untracked();
                                    status.set(
                                        format!(
                                            "at_end={} following={}",
                                            after.at_end, after.following
                                        )
                                        .into(),
                                    );
                                })
                                .child(text("StaleUnmounted")),
                        )
                        .child(text(move || status.get())),
                )
                .child(message_scroller_button().scroller(Some(46.0)))
                .child(
                    view().h(px(300.0)).w(px(600.0)).child(
                        message_scroller()
                            .instance(Some(46.0))
                            .test_id("list")
                            .keys(move || ids.get())
                            .render_item(|r: &MessageScrollerRow| {
                                view()
                                    .h(px(80.0))
                                    .child(text(format!("Row {}", r.key)))
                                    .into_element()
                            }),
                    ),
                )
        }

        let root = nsh_testing::windowed_root::<UnmountedTailProbe>()
            .tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        app.wait_for("text:Row m-49").unwrap();
        app.press("id:jump-m5").unwrap();
        app.wait_for("text:Row m-5").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:stale-unmounted").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        assert!(
            app.screen()
                .matches("text:at_end=false following=false")
                .unwrap(),
            "stale end state was not cleared with unmounted tail: {:?}",
            app.screen().texts()
        );
        app.wait_for("role:button[Scroll to end]").unwrap();
    }

    #[test]
    fn repeated_stale_end_reports_without_position_reporting_stay_in_middle() {
        #[component]
        fn NoReportsStaleProbe() -> impl IntoElement {
            let ids = signal(
                (0..30)
                    .map(|i| SharedString::from(format!("m-{i}")))
                    .collect::<Vec<_>>(),
            );
            let status = signal(SharedString::from("ready"));
            view()
                .size_full()
                .flex_col()
                .child(
                    view()
                        .flex_row()
                        .child(
                            nsh_base::button()
                                .test_id("jump-and-stale")
                                .on_press(move || {
                                    let s = scroller_of(Some(47.0)).unwrap();
                                    let st = s.state.get_untracked();
                                    s.scroll_to_message("m-12", MessageScrollerJump::default());
                                    let end = ScrollEvent {
                                        size: Size::new(px(600.0), px(st.viewport_height as f32)),
                                        content_size: Size::new(
                                            px(600.0),
                                            px(st.content_height as f32),
                                        ),
                                        offset: Point::new(
                                            px(0.0),
                                            px((st.content_height - st.viewport_height) as f32),
                                        ),
                                        ..Default::default()
                                    };
                                    s.on_scroll(&end);
                                    s.on_scroll(&ScrollEvent {
                                        offset: Point::new(px(0.0), px(100.0)),
                                        ..end
                                    });
                                    s.on_scroll(&end);
                                    s.on_scroll(&end);
                                })
                                .child(text("JumpStale")),
                        )
                        .child(
                            nsh_base::button()
                                .test_id("check")
                                .on_press(move || {
                                    let s = scroller_of(Some(47.0)).unwrap();
                                    status.set(
                                        format!("following={}", s.holding_end.get_untracked())
                                            .into(),
                                    );
                                })
                                .child(text("Check")),
                        )
                        .child(text(move || status.get())),
                )
                .child(
                    view().h(px(300.0)).w(px(600.0)).child(
                        message_scroller()
                            .instance(Some(47.0))
                            .test_id("list")
                            .keys(move || ids.get())
                            .render_item(|r: &MessageScrollerRow| {
                                view()
                                    .h(px(80.0))
                                    .child(text(format!("Row {}", r.key)))
                                    .into_element()
                            }),
                    ),
                )
        }

        let root = nsh_testing::windowed_root::<NoReportsStaleProbe>()
            .tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        app.wait_for("text:Row m-29").unwrap();
        app.press("id:jump-and-stale").unwrap();
        app.wait_for("text:Row m-12").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        app.press("id:check").unwrap();
        assert!(
            app.screen().matches("text:following=false").unwrap(),
            "repeated stale end reports resumed following without position reporting: {:?}",
            app.screen().texts()
        );
    }
}
