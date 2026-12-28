//! Keep host attribution with its actions, including in auto-sized containers.
use super::{Control, RendererState, Surface, notice, string, ui};
use nsh_core::{element::ComponentBuilder, prelude::*};

impl RendererState {
    pub(super) fn buttons(self, keys: &[&str], justify: &str) -> AnyElement {
        // Even if every button needs its own row, attribution repeats after
        // at most three rows. Keep groups stacked when there is room to spare.
        if keys.len() > 3 && self.origin.get().is_some() {
            let mut stack = view().min_w_0().max_w(relative(1.)).gap_2();
            for group in keys.chunks(3) {
                stack = stack.child(self.buttons(group, justify));
            }
            return stack.into_element();
        }
        let too_large = signal(false);
        // Both flex items contribute intrinsic size on the first layout. When
        // they cannot share a line, the entire group wraps below the badge.
        let row = || {
            let line = view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .min_w_0()
                .max_w(relative(1.))
                .gap_2();
            match justify {
                "end" => line.justify_end(),
                "center" => line.justify_center(),
                "spaceBetween" => line.justify_between(),
                "spaceAround" => line.justify_around(),
                "spaceEvenly" => line.justify_evenly(),
                _ => line.justify_start(),
            }
        };
        let mut line = row();
        if let Some(origin) = self.origin.get() {
            let tid = self
                .state
                .with_untracked(|s| format!("a2ui:{}:{}:origin", s.id, keys.last().unwrap()));
            line = line.child(
                view().flex_shrink_0().child(
                    ui::badge()
                        .variant(ui::BadgeVariant::Secondary)
                        .test_id(tid)
                        .child(origin),
                ),
            );
        }
        let mut group = row().flex_shrink(1.);
        for &key in keys {
            let (tid, variant, enabled) = self.state.with_untracked(|s| {
                let c = &s.components[key];
                let variant = match string(&c["variant"]) {
                    "primary" => ui::ButtonVariant::Default,
                    "borderless" => ui::ButtonVariant::Ghost,
                    _ => ui::ButtonVariant::Outline,
                };
                (
                    format!("a2ui:{}:{key}", s.id),
                    variant,
                    !string(&c["action"]["event"]["name"]).trim().is_empty(),
                )
            });
            let field = Control {
                host: self,
                id: stored(key.to_owned()),
            };
            let title = computed(move || {
                field.read(|s, id| SharedString::from(s.button_title(&s.components[id])))
            });
            let caption = move || {
                let value = title.get();
                if value.is_empty() {
                    SharedString::from("Enter a title of 1–60 characters")
                } else {
                    value
                }
            };
            group = group.child(
                ui::button()
                    .min_w(px(48.))
                    .max_w(relative(1.))
                    .flex_shrink(1.)
                    .h(Length::Auto)
                    .min_h_7()
                    .py_1()
                    .whitespace_normal()
                    .variant(variant)
                    .size(ui::ButtonSize::Sm)
                    .test_id(&tid)
                    .accessibility_label(move || Some(caption()))
                    .disabled(move || self.disabled.get() || !enabled || title.get().is_empty())
                    .on_press(move || {
                        if self.disabled.get_untracked() || !enabled || title.get().is_empty() {
                            return;
                        }
                        let action = field.read(Surface::action);
                        too_large.set(action.is_none());
                        if let Some(action) = action {
                            self.cx
                                .emit(super::A2uiSurfaceEvent::Action(action.to_string().into()));
                        }
                    })
                    .child(
                        view()
                            .min_w_0()
                            .flex_shrink(1.)
                            .whitespace_normal()
                            .child(text(caption).min_w_0().whitespace_normal().text_center()),
                    ),
            );
        }
        view()
            .min_w_0()
            .max_w(relative(1.))
            .gap_1()
            .child(line.child(group))
            .child(when(
                move || too_large.get(),
                || notice("Form exceeds 128 KiB. Shorten your answers and try again."),
            ))
            .into_element()
    }
}
