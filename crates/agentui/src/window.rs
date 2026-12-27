//! Bound both bytes and rows before splitting, shaping or highlighting.
//! Keep the original for copy/export. Only visited boundaries are remembered.
use nsh_core::prelude::*;

use crate::ui::{ButtonVariant, button};

fn end_of_page(source: &str, start: usize) -> usize {
    let end = source.floor_char_boundary((start + 4096).min(source.len()));
    let mut breaks = source[start..end].match_indices('\n');
    if let Some((at, _)) = breaks.nth(19) {
        return start + at + 1;
    }
    if end < source.len()
        && let Some(at) = source[start..end].rfind('\n')
    {
        return start + at + 1;
    }
    end
}

pub(crate) fn large(source: &str) -> bool {
    source.len() > 8192 || source.matches('\n').nth(63).is_some()
}

#[derive(Clone, Copy)]
pub(crate) struct Pages {
    pub text: Memo<SharedString>,
    pub paged: Memo<bool>,
    start: Signal<(usize, usize)>,
    end: Memo<usize>,
    length: Memo<usize>,
    previous: Stored<Vec<(usize, usize)>>,
}

impl Pages {
    pub(crate) fn new(source: impl Fn() -> SharedString + Copy + 'static) -> Self {
        let start = signal((0usize, 0usize));
        let previous = stored(Vec::new());
        effect(move || {
            let _ = source();
            previous.replace(Vec::new());
            start.set((0, 0));
        });
        let paged = computed(move || large(&source()));
        let length = computed(move || source().len());
        let from = computed(move || {
            let s = source();
            s.floor_char_boundary(start.get().0.min(s.len()))
        });
        let end = computed(move || {
            if paged.get() {
                end_of_page(&source(), from.get())
            } else {
                length.get()
            }
        });
        let text = computed(move || {
            let s = source();
            if paged.get() {
                SharedString::from(s[from.get()..end.get()].to_string())
            } else {
                s
            }
        });
        Self {
            text,
            paged,
            start,
            end,
            length,
            previous,
        }
    }

    pub(crate) fn controls(self) -> AnyElement {
        when(
            move || self.paged.get(),
            move || {
                controls(
                    "source",
                    move || self.start.get().0 > 0,
                    move || self.end.get() < self.length.get(),
                    move || {
                        let mut stack = self.previous.replace(Vec::new());
                        self.start.set(stack.pop().unwrap_or_default());
                        self.previous.replace(stack);
                    },
                    move || {
                        let mut stack = self.previous.replace(Vec::new());
                        let current = self.start.get_untracked();
                        stack.push(current);
                        self.previous.replace(stack);
                        let lines = self.text.with_untracked(|s| s.matches('\n').count());
                        self.start
                            .set((self.end.get_untracked(), current.1 + lines));
                    },
                    move || {
                        format!(
                            "{}–{} / {} B",
                            self.start.get().0 + 1,
                            self.end.get(),
                            self.length.get()
                        )
                    },
                )
            },
        )
        .into_element()
    }
}

pub(crate) fn controls(
    id: &'static str,
    back: impl Fn() -> bool + 'static,
    more: impl Fn() -> bool + 'static,
    previous: impl Fn() + 'static,
    next: impl Fn() + 'static,
    label: impl Fn() -> String + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(
            button()
                .test_id(&format!("{id}-previous"))
                .variant(ButtonVariant::Ghost)
                .disabled(move || !back())
                .on_press(previous)
                .child("Previous"),
        )
        .child(
            text(move || SharedString::from(label()))
                .flex_1()
                .text_center(),
        )
        .child(
            button()
                .test_id(&format!("{id}-next"))
                .variant(ButtonVariant::Ghost)
                .disabled(move || !more())
                .on_press(next)
                .child("Next"),
        )
}

/// Link a blocking job to the effect that requested it. Check also inside
/// loops, since dropping a JoinHandle cannot interrupt an executing call.
#[derive(Clone)]
pub(crate) struct Cancel(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Cancel {
    pub(crate) fn scoped() -> Self {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let other = flag.clone();
        cleanup(move || other.store(true, std::sync::atomic::Ordering::Relaxed));
        Self(flag)
    }

    pub(crate) fn stopped(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }
}

pub(crate) fn worker<R: Send + 'static>(
    work: impl FnOnce(&Cancel) -> R + Send + 'static,
    done: impl FnOnce(R) + 'static,
) {
    let cancel = Cancel::scoped();
    let check = cancel.clone();
    let task = nsh_core::element::blocking(move || (!check.stopped()).then(|| work(&check)));
    let handle = task.abort_handle();
    cleanup(move || handle.abort());
    spawn(async move {
        if let Ok(Some(value)) = task.await
            && !cancel.stopped()
        {
            done(value);
        }
    });
}
/// For a live source, finish the in-flight snapshot instead of aborting it
/// at every token. There is one pending value and no queue of stale work.
/// The effect running the worker tracks only wake, not the producer's props.
pub(crate) fn streaming_worker<T: Send + 'static, R: Send + 'static>(
    work: impl Fn(T, Option<&Cancel>) -> R + Send + Copy + 'static,
    publish: impl Fn(R) + Copy + 'static,
) -> impl Fn(T, bool) + Copy {
    let pending = stored(None::<T>);
    let running = stored(false);
    let wake = signal(0usize);
    let revision = stored(0usize);
    effect(move || {
        let _ = wake.get();
        let Some(input) = pending.replace(None) else {
            return;
        };
        let epoch = revision.get();
        worker(
            move |cancel| work(input, Some(cancel)),
            move |out| {
                if epoch == revision.get() {
                    publish(out);
                }
                if pending.with(|v| v.is_some()) {
                    wake.update(|n| *n += 1);
                } else {
                    running.replace(false);
                }
            },
        );
    });
    move |value, small| {
        if small {
            revision.with(|v| *v += 1);
            pending.replace(None);
            publish(work(value, None));
        } else {
            pending.replace(Some(value));
            if !running.replace(true) {
                wake.update(|n| *n += 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_partition_long_lines_and_blank_lines_on_scalar_boundaries() {
        let source = format!(
            "{}🌱{}{}",
            "x".repeat(4095),
            "中".repeat(5000),
            "\r\n".repeat(97)
        );
        let mut result = String::new();
        while result.len() < source.len() {
            let at = result.len();
            let end = end_of_page(&source, at);
            assert!(end > at && end - at <= 4096);
            result.push_str(&source[at..end]);
        }
        assert_eq!(result, source);
    }
}
