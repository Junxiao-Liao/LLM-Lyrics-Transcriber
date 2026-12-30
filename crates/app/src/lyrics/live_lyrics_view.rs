use super::line_view::{lyric_line_text, lyric_row_frame, timestamp_text, LYRICS_MAXIMUM_WIDTH};
use crate::application::LyricsTranscriberApp;
use crate::controls::pressable;
use crate::generation::{answer_text, partial_lyrics, reasoning_text};
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{
    div, ease_in_out, prelude::*, px, relative, Animation, AnimationExt, AnyElement, Context,
};
use lyrics_core::song_queue::SongQueueItem;
use std::time::Duration;

const PLACEHOLDER_LINE_WIDTHS: [f32; 7] = [0.52, 0.68, 0.44, 0.6, 0.36, 0.57, 0.48];

impl LyricsTranscriberApp {
    pub(super) fn live_lyric_rows(&self, theme: Theme, song: &SongQueueItem) -> Vec<AnyElement> {
        let Some(lyrics) = partial_lyrics(song) else {
            return self
                .unformatted_answer(theme, song)
                .map(|answer| vec![answer])
                .unwrap_or_else(|| placeholder_rows(theme, true));
        };
        let generating = song.status.is_actively_generating();
        let last_line = lyrics.lines.len() - 1;
        lyrics
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                lyric_row_frame(theme)
                    .child(div().w(px(3.0)).flex_none())
                    .child(timestamp_text(theme, line.start_milliseconds))
                    .child(div().w(theme.control_size(28.0)).flex_none())
                    .child(lyric_line_text(theme).child(line.text.clone()))
                    .when(generating && index == last_line, |element| {
                        element.child(turning_ring(theme.control_size(16.0), theme.accent_text))
                    })
                    .with_animation(
                        ("live-lyric-line", index),
                        Animation::new(Duration::from_millis(260)).with_easing(ease_in_out),
                        |element, progress| element.opacity(progress),
                    )
                    .into_any_element()
            })
            .collect()
    }

    pub(super) fn unformatted_answer(
        &self,
        theme: Theme,
        song: &SongQueueItem,
    ) -> Option<AnyElement> {
        let answer = self
            .generation_transcripts
            .get(&song.id)
            .map(|transcript| answer_text(transcript).concat())
            .filter(|answer| !answer.trim().is_empty())
            .or_else(|| {
                Some(song.partial_streamed_lyrics.clone()).filter(|text| !text.trim().is_empty())
            })?;
        Some(
            div()
                .w_full()
                .max_w(theme.panel_size(LYRICS_MAXIMUM_WIDTH))
                .mx_auto()
                .p_4()
                .text_size(theme.body_text_size())
                .line_height(theme.body_text_size() * 1.6)
                .text_color(theme.text_secondary)
                .child(answer)
                .into_any_element(),
        )
    }

    pub(super) fn thinking_strip(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let generating = song.status.is_actively_generating();
        let thinking = self
            .generation_transcripts
            .get(&song.id)
            .map(|transcript| reasoning_text(transcript).concat())
            .filter(|thinking| !thinking.trim().is_empty())
            .filter(|_| generating || self.thinking_expanded || song.editable_lyrics().is_none())?;
        let expanded = self.thinking_expanded;
        let latest_line = thinking
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default()
            .trim_matches(['*', '#', ' '])
            .to_string();
        let header = pressable(
            div()
                .id("thinking-strip")
                .min_h(theme.control_size(36.0))
                .px_3()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(10.0))
                .hover(move |style| style.bg(theme.elevated))
                .text_size(theme.body_text_size())
                .child(icon(
                    Icon::Bubble,
                    theme.control_size(16.0),
                    theme.accent_text,
                ))
                .child(div().flex_none().child(self.text("model-thinking")))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(theme.text_secondary)
                        .when(!expanded, |element| element.child(latest_line)),
                )
                .child(icon(
                    if expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    theme.control_size(16.0),
                    theme.text_secondary,
                )),
            theme,
            true,
            cx.listener(|this, _, _, cx| {
                this.thinking_expanded = !this.thinking_expanded;
                this.thinking_scroll_handle.scroll_to_bottom();
                cx.notify();
            }),
        );
        Some(
            div()
                .flex_none()
                .w_full()
                .max_w(theme.panel_size(LYRICS_MAXIMUM_WIDTH))
                .mx_auto()
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.border_subtle)
                .bg(theme.panel)
                .child(header)
                .when(expanded, |element| {
                    element.child(
                        div()
                            .id("thinking-text")
                            .max_h(theme.panel_size(180.0))
                            .overflow_y_scroll()
                            .track_scroll(&self.thinking_scroll_handle)
                            .px_4()
                            .pb_3()
                            .text_size(theme.small_text_size())
                            .line_height(theme.small_text_size() * 1.6)
                            .text_color(theme.text_secondary)
                            .child(thinking),
                    )
                })
                .into_any_element(),
        )
    }
}

pub(super) fn placeholder_rows(theme: Theme, moving: bool) -> Vec<AnyElement> {
    PLACEHOLDER_LINE_WIDTHS
        .into_iter()
        .enumerate()
        .map(|(index, width)| {
            let bar_color = with_alpha(theme.selected, 0.55);
            let row = lyric_row_frame(theme)
                .child(div().w(px(3.0)).flex_none())
                .child(
                    div()
                        .flex_none()
                        .w(theme.control_size(72.0))
                        .h(theme.control_size(14.0))
                        .rounded_full()
                        .bg(bar_color),
                )
                .child(div().w(theme.control_size(28.0)).flex_none())
                .child(
                    div().flex_1().child(
                        div()
                            .w(relative(width))
                            .h(theme.control_size(14.0))
                            .rounded_full()
                            .bg(bar_color),
                    ),
                );
            if moving {
                row.with_animation(
                    ("placeholder-line", index),
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    move |element, progress| {
                        let phase = progress - index as f32 * 0.09;
                        let wave = (phase * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                        element.opacity(0.35 + wave * 0.65)
                    },
                )
                .into_any_element()
            } else {
                row.opacity(1.0 - index as f32 * 0.12).into_any_element()
            }
        })
        .collect()
}
