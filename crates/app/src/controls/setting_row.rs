use super::text::body_text;
use crate::icons::{icon, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Div, SharedString};

const LABEL_WIDTH: f32 = 148.0;

pub(crate) fn settings_card(theme: Theme) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(theme.control_size(12.0))
        .p(px(20.0))
        .rounded(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .bg(theme.panel)
}

pub(crate) fn setting_row(
    theme: Theme,
    row_icon: Icon,
    label: impl Into<SharedString>,
    control: AnyElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap_4()
        .min_h(theme.control_size(36.0))
        .child(
            div()
                .flex_none()
                .w(theme.panel_size(LABEL_WIDTH))
                .flex()
                .items_center()
                .gap_3()
                .child(icon(
                    row_icon,
                    theme.control_size(18.0),
                    theme.text_secondary,
                ))
                .child(body_text(theme, label).flex_1().min_w_0()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .justify_end()
                .child(control),
        )
}

pub(crate) fn separator(theme: Theme) -> Div {
    div().h(px(1.0)).w_full().bg(theme.border_subtle)
}
