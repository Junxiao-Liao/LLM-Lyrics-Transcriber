use super::button::pressable;
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, App, ClickEvent, Div, SharedString, Stateful, Window};

fn checkbox_mark(theme: Theme, checked: bool, enabled: bool) -> Div {
    let size = theme.control_size(18.0);
    let mark_color = if enabled {
        theme.accent_text
    } else {
        with_alpha(theme.text_secondary, 0.4)
    };
    div()
        .size(size)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .border_1()
        .border_color(if checked {
            mark_color
        } else {
            theme.border_default
        })
        .when(checked, |element| {
            element
                .bg(mark_color)
                .child(icon(Icon::Check, size * 0.8, theme.canvas))
        })
}

pub(crate) fn checkbox(
    theme: Theme,
    id: impl Into<SharedString>,
    checked: bool,
    content: AnyElement,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let element = div()
        .id(id.into())
        .min_h(theme.control_size(34.0))
        .px_2()
        .flex()
        .items_center()
        .gap_3()
        .rounded(px(8.0))
        .hover(move |style| style.bg(theme.elevated))
        .child(checkbox_mark(theme, checked, true))
        .child(content);
    pressable(element, theme, true, handler)
}
