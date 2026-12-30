use crate::application::LyricsTranscriberApp;
use crate::controls::{body_text, button_with_id, section_title, ButtonTone};
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{deferred, div, prelude::*, px, AnyElement, Context, MouseButton, Window};
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Departure {
    CloseWindow,
    InstallUpdate,
}

impl Departure {
    fn title_key(self) -> &'static str {
        match self {
            Self::CloseWindow => "close-app-question",
            Self::InstallUpdate => "restart-app-question",
        }
    }

    fn confirm_key(self) -> &'static str {
        match self {
            Self::CloseWindow => "close-anyway",
            Self::InstallUpdate => "restart-anyway",
        }
    }
}

impl LyricsTranscriberApp {
    fn songs_not_exported_count(&self) -> usize {
        self.songs
            .iter()
            .filter(|song| has_unexported_lyrics(song))
            .count()
    }

    pub(crate) fn closing_loses_work(&self) -> bool {
        self.work_is_running() || self.songs_not_exported_count() > 0
    }

    pub(crate) fn window_can_close(&mut self, cx: &mut Context<Self>) -> bool {
        self.commit_lyric_line_edit(cx);
        let can_close = !self.closing_loses_work();
        if !can_close {
            self.departure_to_confirm = Some(Departure::CloseWindow);
            cx.notify();
        }
        can_close
    }

    pub(crate) fn request_departure(&mut self, departure: Departure, cx: &mut Context<Self>) {
        if departure == Departure::InstallUpdate && !self.closing_loses_work() {
            self.install_waiting_update(cx);
        } else {
            self.departure_to_confirm = Some(departure);
        }
        cx.notify();
    }

    fn depart(&mut self, departure: Departure, window: &mut Window, cx: &mut Context<Self>) {
        self.departure_to_confirm = None;
        match departure {
            Departure::CloseWindow => window.remove_window(),
            Departure::InstallUpdate => self.install_waiting_update(cx),
        }
    }

    pub(crate) fn departure_confirmation(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let departure = self.departure_to_confirm?;
        let song_count = self.songs_not_exported_count();
        let reasons = [
            (song_count > 0).then(|| self.counted_text("lyrics-will-be-lost", song_count)),
            self.work_is_running()
                .then(|| self.text("work-will-stop").to_string()),
        ]
        .into_iter()
        .flatten()
        .map(|reason| body_text(theme, reason));
        let card = div()
            .w(theme.panel_size(400.0))
            .max_w_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .rounded(px(12.0))
            .border_1()
            .border_color(theme.border_default)
            .bg(theme.panel)
            .shadow_lg()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon(
                        Icon::Warning,
                        theme.control_size(20.0),
                        theme.status_warning,
                    ))
                    .child(
                        section_title(theme, self.text(departure.title_key()))
                            .flex_1()
                            .min_w_0(),
                    ),
            )
            .children(reasons)
            .child(
                div()
                    .pt_2()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap_2()
                    .child(button_with_id(
                        theme,
                        "cancel-departure".into(),
                        self.text("cancel").into(),
                        ButtonTone::Secondary,
                        true,
                        cx.listener(|this, _, _, cx| {
                            this.departure_to_confirm = None;
                            cx.notify();
                        }),
                    ))
                    .child(
                        button_with_id(
                            theme,
                            "confirm-departure".into(),
                            self.text(departure.confirm_key()).into(),
                            ButtonTone::Secondary,
                            true,
                            cx.listener(move |this, _, window, cx| {
                                this.depart(departure, window, cx)
                            }),
                        )
                        .text_color(theme.status_error),
                    ),
            );
        Some(
            deferred(
                div()
                    .track_focus(&self.floating_layer_focus_handle)
                    .occlude()
                    .absolute()
                    .inset_0()
                    .p_4()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(with_alpha(theme.canvas, 0.8))
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .child(card),
            )
            .with_priority(2)
            .into_any_element(),
        )
    }
}

fn has_unexported_lyrics(song: &SongQueueItem) -> bool {
    song.generated_lyrics.is_some() && song.status != SongQueueStatus::Exported
}
