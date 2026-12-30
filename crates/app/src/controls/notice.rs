use super::tooltip::tooltip;
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Div, Rgba, SharedString};

pub(crate) struct Notice {
    pub icon: Icon,
    pub color: Rgba,
    pub message: String,
    pub detail: Option<String>,
    pub buttons: Vec<AnyElement>,
}

pub(crate) fn notice_bar(theme: Theme, notice: Notice) -> Div {
    div()
        .flex_none()
        .w_full()
        .px_4()
        .py(px(10.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .rounded(px(12.0))
        .bg(with_alpha(notice.color, 0.1))
        .child(icon(notice.icon, theme.control_size(20.0), notice.color))
        .child(
            div()
                .flex_1()
                .min_w(theme.panel_size(180.0))
                .child(
                    div()
                        .text_size(theme.body_text_size())
                        .line_height(theme.body_text_size() * 1.4)
                        .child(notice.message),
                )
                .children(notice.detail.map(|detail| {
                    div()
                        .id("notice-detail")
                        .line_clamp(2)
                        .text_size(theme.small_text_size())
                        .line_height(theme.small_text_size() * 1.45)
                        .text_color(theme.text_secondary)
                        .tooltip(tooltip(theme, SharedString::from(detail.clone())))
                        .child(detail)
                })),
        )
        .children(notice.buttons)
}
