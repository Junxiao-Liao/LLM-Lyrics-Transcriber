use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, Div, FontFeatures, SharedString};
use std::sync::Arc;

pub(crate) fn tabular_digits() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]))
}

pub(crate) fn view_title(theme: Theme, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme.lyric_text_size())
        .line_height(theme.lyric_text_size() * 1.35)
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.text_primary)
        .child(text.into())
}

pub(crate) fn section_title(theme: Theme, text: impl Into<SharedString>) -> Div {
    body_text(theme, text).font_weight(gpui::FontWeight::SEMIBOLD)
}

pub(crate) fn body_text(theme: Theme, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme.body_text_size())
        .line_height(theme.body_text_size() * 1.4)
        .text_color(theme.text_primary)
        .child(text.into())
}

pub(crate) fn label_text(theme: Theme, text: impl Into<SharedString>) -> Div {
    body_text(theme, text).text_color(theme.text_secondary)
}

pub(crate) fn caption_text(theme: Theme, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme.small_text_size())
        .line_height(theme.small_text_size() * 1.45)
        .text_color(theme.text_secondary)
        .child(text.into())
}

pub(crate) fn status_badge(theme: Theme, text: impl Into<SharedString>, color: gpui::Rgba) -> Div {
    div()
        .h(theme.control_size(22.0))
        .flex_none()
        .whitespace_nowrap()
        .px_2()
        .flex()
        .items_center()
        .rounded(px(6.0))
        .bg(with_alpha(color, 0.12))
        .text_color(color)
        .text_size(theme.small_text_size())
        .child(text.into())
}
