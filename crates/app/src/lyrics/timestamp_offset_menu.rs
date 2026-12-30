use super::OffsetScope;
use crate::application::{LyricsTranscriberApp, OpenMenu};
use crate::controls::{button_with_id, menu_row, popover, segmented_control, ButtonTone};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{div, prelude::*, Anchor, AnyElement, Context};

const OFFSET_STEPS_MILLISECONDS: [i64; 4] = [-500, -100, 100, 500];

impl LyricsTranscriberApp {
    pub(crate) fn timestamp_offset_line(&self) -> Option<usize> {
        match self.open_menu {
            Some(OpenMenu::TimestampOffset { line_index }) => Some(line_index),
            _ => None,
        }
    }

    pub(crate) fn toggle_timestamp_offset_menu(
        &mut self,
        line_index: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(line_index) = self.line_index_after_closing_edit(line_index, cx) else {
            return;
        };
        self.offset_input_invalid = false;
        self.selected_line_index = Some(line_index);
        let menu = OpenMenu::TimestampOffset { line_index };
        self.open_menu = (self.open_menu != Some(menu)).then_some(menu);
        cx.notify();
    }

    pub(super) fn timestamp_offset_menu(
        &self,
        theme: Theme,
        line_index: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = div()
            .w(theme.panel_size(296.0))
            .p_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(segmented_control(
                theme,
                "offset-scope",
                vec![
                    (OffsetScope::ThisLine, self.text("this-line").into(), None),
                    (
                        OffsetScope::FromHere,
                        self.text("from-here-on").into(),
                        None,
                    ),
                    (OffsetScope::AllLines, self.text("all-lines").into(), None),
                ],
                self.offset_scope,
                true,
                cx.listener(|this, scope: &OffsetScope, _, cx| {
                    this.offset_scope = *scope;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .children(OFFSET_STEPS_MILLISECONDS.into_iter().map(|offset| {
                        button_with_id(
                            theme,
                            format!("offset-{offset}").into(),
                            offset_label(offset).into(),
                            ButtonTone::Secondary,
                            true,
                            cx.listener(move |this, _, _, cx| {
                                this.shift_timestamps(this.offset_scope, line_index, offset, cx)
                            }),
                        )
                        .flex_1()
                        .px_1()
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .rounded(gpui::px(8.0))
                            .when(self.offset_input_invalid, |element| {
                                element.border_1().border_color(theme.status_error)
                            })
                            .child(self.text_inputs.timestamp_offset.clone()),
                    )
                    .child(button_with_id(
                        theme,
                        "apply-typed-offset".into(),
                        self.text("shift").into(),
                        ButtonTone::Secondary,
                        true,
                        cx.listener(|this, _, _, cx| this.apply_typed_offset(cx)),
                    )),
            )
            .child(menu_row(
                theme,
                "line-to-playback-time",
                Some(Icon::Playhead),
                self.text("line-to-playback-time"),
                false,
                cx.listener(move |this, _, _, cx| {
                    this.set_line_to_playback_time(line_index, cx);
                    this.open_menu = None;
                }),
            ))
            .into_any_element();
        popover(
            theme,
            &self.floating_layer_focus_handle,
            Anchor::TopLeft,
            content,
            cx.listener(|this, _, window, cx| {
                this.open_menu = None;
                this.focus_main_screen(window, cx);
            }),
        )
    }
}

fn offset_label(offset_milliseconds: i64) -> String {
    let sign = if offset_milliseconds < 0 { "−" } else { "+" };
    format!(
        "{sign}{:.1} s",
        offset_milliseconds.unsigned_abs() as f32 / 1000.0
    )
}
