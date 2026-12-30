use super::button::pressable;
use crate::theme::Theme;
use gpui::{div, prelude::*, px, App, ClickEvent, Div, SharedString, Stateful, Window};

pub(crate) fn switch(
    theme: Theme,
    id: impl Into<SharedString>,
    on: bool,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let height = theme.control_size(20.0);
    let thumb = height - px(6.0);
    let element = div()
        .id(id.into())
        .w(height * 1.75)
        .h(height)
        .flex_none()
        .p(px(3.0))
        .flex()
        .items_center()
        .rounded_full()
        .when(on, |element| element.justify_end())
        .when(!enabled, |element| element.opacity(0.45))
        .bg(if on {
            theme.accent_text
        } else {
            theme.border_default
        })
        .child(div().size(thumb).rounded_full().bg(theme.canvas));
    pressable(element, theme, enabled, handler)
}
