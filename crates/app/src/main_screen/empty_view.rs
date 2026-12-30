use crate::application::LyricsTranscriberApp;
use crate::controls::pressable;
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Context, Rgba};

const DROP_TARGET_GROUP: &str = "drop-target";
const ILLUSTRATED_LINES: [(f32, f32); 4] = [(96.0, 0.5), (132.0, 1.0), (84.0, 0.65), (112.0, 0.35)];

impl LyricsTranscriberApp {
    pub(super) fn empty_view(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_1()
            .min_h_0()
            .p_6()
            .flex()
            .items_center()
            .justify_center()
            .child(pressable(
                div()
                    .id("drop-target")
                    .group(DROP_TARGET_GROUP)
                    .size_full()
                    .max_w(theme.panel_size(880.0))
                    .max_h(theme.panel_size(560.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_8()
                    .rounded(px(20.0))
                    .border_2()
                    .border_dashed()
                    .border_color(theme.border_default)
                    .hover(move |style| {
                        style
                            .border_color(theme.accent_text)
                            .bg(with_alpha(theme.accent_subtle, 0.06))
                    })
                    .child(songs_to_lyrics_illustration(theme))
                    .child(
                        div()
                            .px_4()
                            .text_center()
                            .text_size(theme.heading_text_size())
                            .line_height(theme.heading_text_size() * 1.35)
                            .child(self.text("drop-songs-here")),
                    ),
                theme,
                true,
                cx.listener(|this, _, _, cx| this.open_file_picker(cx)),
            ))
            .into_any_element()
    }
}

fn songs_to_lyrics_illustration(theme: Theme) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_6()
        .child(illustration_tile(theme, theme.text_secondary).child(icon(
            Icon::MusicNote,
            theme.control_size(48.0),
            theme.accent_text,
        )))
        .child(icon(
            Icon::ArrowRight,
            theme.control_size(28.0),
            theme.text_secondary,
        ))
        .child(
            illustration_tile(theme, theme.text_secondary)
                .w(theme.control_size(196.0))
                .items_start()
                .flex_col()
                .gap_3()
                .px_5()
                .children(ILLUSTRATED_LINES.map(|(width, opacity)| {
                    let color = if opacity == 1.0 {
                        theme.accent_text
                    } else {
                        with_alpha(theme.text_secondary, opacity)
                    };
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().size(theme.control_size(8.0)).rounded_full().bg(color))
                        .child(
                            div()
                                .w(theme.control_size(width))
                                .h(theme.control_size(8.0))
                                .rounded_full()
                                .bg(color),
                        )
                })),
        )
        .into_any_element()
}

fn illustration_tile(theme: Theme, border: Rgba) -> gpui::Div {
    div()
        .size(theme.control_size(116.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(22.0))
        .border_1()
        .border_color(with_alpha(border, 0.25))
        .bg(theme.panel)
}
