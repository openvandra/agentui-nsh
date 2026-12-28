//! An inline activity with an optional elapsed time and trailing actions.

use std::time::Duration;

use nsh_core::{LineHeight, platform::Lifecycle, prelude::*};

use crate::{
    shimmer::{activity_band, in_view},
    theme::{color, motion, number},
    ui,
};

/// The props of [`ActivityDivider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActivityDividerProps {
    /// The current status, also used when motion is reduced.
    pub label: Prop<SharedString>,
    /// Whether the operation is still in progress.
    pub running: Prop<bool>,
    /// Keep the pending label without implying further progress.
    #[prop(default)]
    pub paused: Prop<bool>,
    /// Start of this operation in Unix milliseconds, if known.
    pub started_at: Prop<Option<f64>>,
    /// Optional inline actions.
    pub children: Prop<Children>,
}

fn elapsed(start: f64, now: f64) -> SharedString {
    let seconds = ((now - start) / 1000.0) as u64;
    // Keep the fixed column within eight monospaced characters even
    // when minutes reach double digits.
    match seconds / 60 {
        0 => format!("· {seconds}s"),
        m @ 1..=9 => format!("· {m}m {:02}s", seconds % 60),
        m @ 10..=99 => format!("· {m}m{:02}s", seconds % 60),
        m => format!("· {}h{:02}m", m / 60, m % 60),
    }
    .into()
}

fn rule() -> impl IntoElement {
    view()
        .h(px(1.0))
        .min_w_4()
        .flex_1()
        .style_with(|s| s.bg(color::border()))
}

/// A single-line divider. Only its label is sampled by the shader. The
/// spinner turns natively and only the clock text changes each second.
#[component]
pub fn ActivityDivider(props: ActivityDividerProps) -> impl IntoElement {
    crate::ink::provide_size(12.0);
    crate::ink::provide_fixed(ui::IconTone::Muted);
    let row = element_ref();
    let layout = signal(0u64);
    let owner = nsh_core::element::desktop::current_window();
    let running = move || props.running.get() && !props.paused.get();
    let foreground = computed(move || {
        running()
            && lifecycle() == Lifecycle::Active
            && owner.state().is_none_or(|s| s.visible && !s.minimized)
    });
    let shown = in_view(row, layout, move || foreground.get());
    let visible = move || foreground.get() && shown.get();
    let moving = move || visible() && !reduce_motion();
    let now = signal(nsh_core::time::unix_ms());
    let start = computed(move || {
        props
            .started_at
            .get()
            .filter(|s| running() && s.is_finite() && *s > 0.0)
    });
    effect(move || {
        if start.get().is_some() && visible() {
            now.set(nsh_core::time::unix_ms());
            let clock = set_interval(Duration::from_secs(1), move || {
                now.set(nsh_core::time::unix_ms());
            });
            cleanup(move || clock.cancel());
        }
    });
    let title = text(move || props.label.get())
        .min_w_0()
        .flex_shrink(1.0)
        .truncate()
        .transition_colors()
        .style_with(move |s| {
            s.duration(if reduce_motion() { 0.0 } else { motion::FADE })
                .text_color(if props.running.get() {
                    color::muted_foreground()
                } else {
                    color::foreground()
                })
        });
    view()
        .element_ref(&row)
        .on_layout(move |_: &Bounds<Points>| layout.update(|n| *n += 1))
        .accessibility_state(move || AccessibilityState {
            busy: running(),
            ..AccessibilityState::default()
        })
        .flex_row()
        .min_h_6()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2()
        .style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .child(rule())
        .child(
            view()
                .flex_row()
                .min_w_0()
                .flex_shrink(1.0)
                .items_center()
                .gap_1()
                .child(when(
                    move || running() && !reduce_motion(),
                    move || {
                        // Reserve the slot through visibility changes so measuring
                        // the row never moves its own label.
                        view()
                            .size(px(14.0))
                            .flex_shrink_0()
                            .accessibility_elements_hidden(true)
                            .child(when(moving, || ui::spinner().size(px(14.0))))
                    },
                ))
                .child(
                    view()
                        .min_w_0()
                        .flex_shrink(1.0)
                        .child(activity_band(moving, title)),
                )
                .child(when(
                    move || start.get().is_some(),
                    move || {
                        text(move || elapsed(start.get().unwrap_or_default(), now.get()))
                            .font_family(ui::text::mono_family())
                            .flex_shrink_0()
                            .w(px(62.0))
                            .truncate()
                    },
                ))
                .children_each(props.children, |child, _| child.into_element()),
        )
        .child(rule())
}

#[cfg(test)]
mod tests {
    use super::elapsed;

    #[test]
    fn the_elapsed_time_fits_the_same_column_past_ten_minutes() {
        for (seconds, expected) in [
            (-1, "· 0s"),
            (59, "· 59s"),
            (60, "· 1m 00s"),
            (98, "· 1m 38s"),
            (600, "· 10m00s"),
            (5999, "· 99m59s"),
            (6000, "· 1h40m"),
        ] {
            let text = elapsed(1000.0, 1000.0 + f64::from(seconds) * 1000.0);
            assert_eq!(&*text, expected);
            assert!(text.chars().count() <= 8);
        }
    }
}
