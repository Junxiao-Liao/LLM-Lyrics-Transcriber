use super::{format_duration, MAXIMUM_VOLUME};
use crate::application::{DraggedSlider, LyricsTranscriberApp};
use crate::controls::{
    icon_button, slider, tabular_digits, tooltip, IconButton, SliderEvent, SliderTrack,
};
use crate::icons::{icon, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context};

impl LyricsTranscriberApp {
    pub(crate) fn player_bar(
        &self,
        theme: Theme,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let playing = self.is_playing();
        let lyrics_available = self.selected_lyrics_are_editable();
        div()
            .flex_none()
            .h(theme.control_size(64.0))
            .px_4()
            .flex()
            .items_center()
            .gap_2()
            .border_t_1()
            .border_color(theme.border_subtle)
            .bg(theme.panel)
            .child(icon_button(
                theme,
                IconButton::new(
                    "play-from-start",
                    Icon::Rewind,
                    self.text("play-from-start"),
                ),
                cx.listener(|this, _, _, cx| this.return_playback_to_start(cx)),
            ))
            .child(
                icon_button(
                    theme,
                    IconButton::new(
                        "toggle-playback",
                        if playing { Icon::Pause } else { Icon::Play },
                        self.text(if playing { "pause" } else { "play" }),
                    )
                    .shortcut("space"),
                    cx.listener(|this, _, _, cx| this.toggle_playback(cx)),
                )
                .size(theme.control_size(40.0))
                .rounded_full()
                .bg(theme.selected),
            )
            .children(self.playback_error_mark(theme))
            .child(self.playback_time(theme, self.playback_position_milliseconds))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.position_slider(theme, cx)),
            )
            .child(self.playback_time(theme, self.playback_duration_milliseconds()))
            .child(icon_button(
                theme,
                IconButton::new("tap-to-sync", Icon::Tap, self.text("tap-to-sync"))
                    .shortcut("t")
                    .enabled(lyrics_available)
                    .selected(self.tap_to_sync_active),
                cx.listener(|this, _, _, cx| this.toggle_tap_to_sync(cx)),
            ))
            .child(icon_button(
                theme,
                IconButton::new(
                    "follow-playing-line",
                    Icon::Scroll,
                    self.text("follow-playing-line"),
                )
                .selected(self.follow_playing_line),
                cx.listener(|this, _, _, cx| {
                    this.follow_playing_line = !this.follow_playing_line;
                    this.last_followed_line = None;
                    cx.notify();
                }),
            ))
            .child(icon_button(
                theme,
                IconButton::new(
                    "toggle-mute",
                    if self.playback_volume > 0.0 {
                        Icon::Volume
                    } else {
                        Icon::VolumeOff
                    },
                    self.text(if self.playback_volume > 0.0 {
                        "mute"
                    } else {
                        "unmute"
                    }),
                ),
                cx.listener(|this, _, _, cx| this.toggle_playback_mute(cx)),
            ))
            .when(!narrow, |element| {
                element.child(self.volume_slider(theme, cx))
            })
            .into_any_element()
    }

    fn playback_time(&self, theme: Theme, milliseconds: u64) -> AnyElement {
        div()
            .flex_none()
            .min_w(theme.control_size(38.0))
            .text_center()
            .text_size(theme.small_text_size())
            .font_features(tabular_digits())
            .text_color(theme.text_secondary)
            .child(format_duration(milliseconds))
            .into_any_element()
    }

    fn playback_error_mark(&self, theme: Theme) -> Option<AnyElement> {
        self.playback_error.as_ref().map(|error| {
            div()
                .id("playback-error")
                .flex_none()
                .tooltip(tooltip(
                    theme,
                    self.text_with("playback-failed", &[("reason", error)]),
                ))
                .child(icon(
                    Icon::Warning,
                    theme.control_size(18.0),
                    theme.status_error,
                ))
                .into_any_element()
        })
    }

    fn position_slider(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let duration = self.playback_duration_milliseconds();
        let fraction_at = |milliseconds: u64| milliseconds as f32 / duration.max(1) as f32;
        let tick_fractions = self
            .selected_song()
            .and_then(|song| song.editable_lyrics())
            .map(|lyrics| {
                lyrics
                    .lines
                    .iter()
                    .map(|line| fraction_at(line.start_milliseconds))
                    .filter(|fraction| *fraction <= 1.0)
                    .collect()
            })
            .unwrap_or_default();
        slider(
            theme,
            SliderTrack {
                fraction: fraction_at(self.playback_position_milliseconds),
                tick_fractions,
                dragging: self.dragged_slider == Some(DraggedSlider::PlaybackPosition),
                enabled: duration > 0,
            },
            cx.listener(|this, event: &SliderEvent, _, cx| match *event {
                SliderEvent::Started(fraction) | SliderEvent::Moved(fraction) => {
                    this.dragged_slider = Some(DraggedSlider::PlaybackPosition);
                    this.seek_playback_to_fraction(fraction, cx);
                }
                SliderEvent::Finished => {
                    this.dragged_slider = None;
                    cx.notify();
                }
            }),
        )
    }

    fn volume_slider(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("playback-volume")
            .flex_none()
            .w(theme.panel_size(96.0))
            .tooltip(tooltip(
                theme,
                format!("{:.0}%", self.playback_volume * 100.0),
            ))
            .child(slider(
                theme,
                SliderTrack {
                    fraction: self.playback_volume / MAXIMUM_VOLUME,
                    tick_fractions: Vec::new(),
                    dragging: self.dragged_slider == Some(DraggedSlider::PlaybackVolume),
                    enabled: true,
                },
                cx.listener(|this, event: &SliderEvent, _, cx| match *event {
                    SliderEvent::Started(fraction) | SliderEvent::Moved(fraction) => {
                        this.dragged_slider = Some(DraggedSlider::PlaybackVolume);
                        this.set_playback_volume(fraction * MAXIMUM_VOLUME, cx);
                    }
                    SliderEvent::Finished => {
                        this.dragged_slider = None;
                        this.persist_settings(cx);
                        cx.notify();
                    }
                }),
            ))
            .into_any_element()
    }
}
