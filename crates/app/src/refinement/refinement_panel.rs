use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::controls::{body_text, button_with_icon, caption_text, ButtonTone};
use crate::generation::{readable_failure_reason, FailureRemedy};
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Context};
use lyrics_core::refinement::{LyricRefinementTurn, RefinementRole};

impl LyricsTranscriberApp {
    pub(crate) fn refinement_panel(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        if !self.active_model_can_refine() {
            return self.refinement_unavailable_notice(theme, cx);
        }
        let Some(song) = self.selected_song() else {
            return div().into_any_element();
        };
        let refining = self.refining_song_id == Some(song.id);
        let can_send = !self.work_is_running() && self.selected_lyrics_are_editable();
        let request_written = !self
            .text_inputs
            .refinement_request
            .read(cx)
            .content_text()
            .trim()
            .is_empty();
        let turns = song
            .refinement_history
            .iter()
            .map(|turn| refinement_message(theme, turn))
            .collect::<Vec<_>>();
        let examples = (turns.is_empty() && !refining).then(|| self.example_requests(theme, cx));
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(turns)
            .children(refining.then(|| self.refinement_live_output(theme, song)))
            .children(self.refinement_error_notice(theme, song.id, cx))
            .when(!refining, |element| {
                element
                    .child(self.text_inputs.refinement_request.clone())
                    .children(examples)
                    .child(button_with_icon(
                        theme,
                        "send-refinement",
                        Icon::Sparkles,
                        self.text("refine"),
                        ButtonTone::Secondary,
                        can_send && request_written,
                        cx.listener(|this, _, _, cx| this.start_refinement(cx)),
                    ))
            })
            .into_any_element()
    }

    fn example_requests(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .children(
                ["refine-example-words", "refine-example-times"].map(|example_key| {
                    let example = self.text(example_key);
                    crate::controls::pressable(
                        div()
                            .id(example_key)
                            .px_3()
                            .py_2()
                            .rounded(px(10.0))
                            .bg(with_alpha(theme.elevated, 0.6))
                            .hover(move |style| style.bg(theme.elevated))
                            .text_size(theme.small_text_size())
                            .line_height(theme.small_text_size() * 1.45)
                            .text_color(theme.text_secondary)
                            .child(example),
                        theme,
                        true,
                        cx.listener(move |this, _, window, cx| {
                            this.text_inputs.refinement_request.update(cx, |input, cx| {
                                input.set_content(example);
                                input.focus_and_select_all(window, cx);
                            })
                        }),
                    )
                }),
            )
            .into_any_element()
    }

    fn refinement_live_output(
        &self,
        theme: Theme,
        song: &lyrics_core::song_queue::SongQueueItem,
    ) -> AnyElement {
        div()
            .id("refinement-output")
            .max_h(theme.panel_size(260.0))
            .overflow_y_scroll()
            .track_scroll(&self.refinement_scroll_handle)
            .p_3()
            .rounded(px(10.0))
            .bg(theme.elevated)
            .flex()
            .flex_col()
            .gap_2()
            .child(turning_ring(theme.control_size(18.0), theme.accent_text))
            .when(
                !song.refinement_streamed_output.trim().is_empty(),
                |element| {
                    element.child(caption_text(theme, song.refinement_streamed_output.clone()))
                },
            )
            .into_any_element()
    }

    fn refinement_error_notice(
        &self,
        theme: Theme,
        song_id: uuid::Uuid,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (_, error) = self
            .refinement_error
            .as_ref()
            .filter(|(failed_song_id, _)| *failed_song_id == song_id)?;
        let key_rejected = FailureRemedy::for_message(error) == FailureRemedy::CheckApiKey;
        Some(
            div()
                .p_3()
                .rounded(px(10.0))
                .bg(with_alpha(theme.status_error, 0.1))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon(
                            Icon::ExclamationCircle,
                            theme.control_size(18.0),
                            theme.status_error,
                        ))
                        .child(body_text(
                            theme,
                            self.text(if key_rejected {
                                "api-key-rejected"
                            } else {
                                "refinement-failed"
                            }),
                        )),
                )
                .child(caption_text(theme, readable_failure_reason(error)).line_clamp(4))
                .when(key_rejected, |element| {
                    element.child(button_with_icon(
                        theme,
                        "check-api-key-for-refinement",
                        Icon::Key,
                        self.text("check-api-key"),
                        ButtonTone::Secondary,
                        true,
                        cx.listener(|this, _, window, cx| this.edit_api_key(window, cx)),
                    ))
                })
                .into_any_element(),
        )
    }

    fn refinement_unavailable_notice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(body_text(theme, self.text("refinement-unavailable")))
            .child(button_with_icon(
                theme,
                "choose-refinement-model",
                Icon::Gear,
                self.text("change-model"),
                ButtonTone::Secondary,
                true,
                cx.listener(|this, _, _, cx| this.show_screen(AppScreen::Settings, cx)),
            ))
            .into_any_element()
    }
}

fn refinement_message(theme: Theme, turn: &LyricRefinementTurn) -> AnyElement {
    match turn.role {
        RefinementRole::User => div()
            .flex()
            .justify_end()
            .child(
                body_text(theme, turn.message.clone())
                    .max_w(theme.panel_size(260.0))
                    .px_3()
                    .py_2()
                    .rounded(px(12.0))
                    .bg(theme.selected),
            )
            .into_any_element(),
        RefinementRole::Assistant => div()
            .flex()
            .items_center()
            .gap_2()
            .child(icon(
                Icon::CheckCircle,
                theme.control_size(16.0),
                theme.status_success,
            ))
            .child(caption_text(theme, turn.message.clone()))
            .into_any_element(),
    }
}
