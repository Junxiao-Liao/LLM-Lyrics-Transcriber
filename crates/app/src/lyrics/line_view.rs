use super::line_editing::{timestamp_label, LyricLineField};
use crate::application::LyricsTranscriberApp;
use crate::controls::{icon_button, pressable, tabular_digits, tooltip, IconButton};
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{
    div, prelude::*, px, AnyElement, Context, CursorStyle, Div, MouseButton, MouseDownEvent,
    ScrollEvent, SharedString, Stateful,
};
use lyrics_core::synced_lyrics::SyncedLyricLine;

pub(super) const LYRICS_MAXIMUM_WIDTH: f32 = 820.0;

pub(super) struct LyricLineState {
    pub line_index: usize,
    pub playing: bool,
    pub editable: bool,
    pub problem: Option<String>,
}

pub(super) fn lyric_row_frame(theme: Theme) -> Div {
    div()
        .w_full()
        .max_w(theme.panel_size(LYRICS_MAXIMUM_WIDTH))
        .mx_auto()
        .flex_none()
        .min_h(theme.control_size(44.0))
        .px_3()
        .py(px(4.0))
        .flex()
        .items_center()
        .gap_2()
        .rounded(px(10.0))
}

pub(super) fn lyric_line_text(theme: Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .text_size(theme.lyric_text_size())
        .line_height(theme.lyric_text_size() * 1.4)
}

pub(super) fn timestamp_text(theme: Theme, milliseconds: u64) -> Div {
    div()
        .flex_none()
        .min_w(theme.control_size(72.0))
        .h(theme.control_size(26.0))
        .px_2()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.0))
        .text_size(theme.small_text_size())
        .font_features(tabular_digits())
        .text_color(theme.text_secondary)
        .child(timestamp_label(milliseconds))
}

impl LyricsTranscriberApp {
    pub(super) fn lyric_line_row(
        &self,
        theme: Theme,
        line: &SyncedLyricLine,
        state: LyricLineState,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let line_index = state.line_index;
        let selected = self.selected_line_index == Some(line_index);
        let edited_field = self
            .lyric_line_edit
            .filter(|edit| edit.line_index == line_index)
            .map(|edit| edit.field);
        let menu_open = self.timestamp_offset_line() == Some(line_index);
        let group = SharedString::from(format!("lyric-line-{line_index}"));
        let editable = state.editable;
        let controls_visible = selected || menu_open;
        let row = lyric_row_frame(theme)
            .id(("lyric-line", line_index))
            .group(group.clone())
            .when(selected, |element| element.bg(theme.elevated))
            .when(state.playing, |element| element.bg(theme.accent_subtle))
            .when(!selected && !state.playing, |element| {
                element.hover(move |style| style.bg(with_alpha(theme.elevated, 0.6)))
            })
            .child(self.playing_mark(theme, state.playing))
            .child(self.timestamp_chip(
                theme,
                line,
                line_index,
                editable,
                edited_field == Some(LyricLineField::Timestamp),
                cx,
            ))
            .when(edited_field != Some(LyricLineField::Timestamp), |element| {
                element.child(
                    self.offset_menu_button(theme, line_index, menu_open, cx)
                        .when(!controls_visible || !editable, |element| {
                            element.invisible().when(editable, |element| {
                                element.group_hover(group.clone(), |style| style.visible())
                            })
                        }),
                )
            })
            .child(self.lyric_line_text_or_input(
                theme,
                line,
                edited_field == Some(LyricLineField::Text),
            ))
            .children(
                state
                    .problem
                    .map(|problem| line_problem_mark(theme, line_index, problem)),
            )
            .when(self.tap_to_sync_active && selected, |element| {
                element.child(self.tap_key(theme, cx))
            })
            .when(editable && edited_field.is_none(), |element| {
                element.child(self.line_buttons(theme, line_index, group, cx))
            });
        if edited_field.is_some() {
            return row
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .into_any_element();
        }
        row.cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    if event.click_count() >= 2 {
                        this.begin_lyric_line_edit(
                            line_index,
                            LyricLineField::Text,
                            false,
                            window,
                            cx,
                        );
                    } else {
                        this.select_lyric_line(line_index, cx);
                        this.focus_main_screen(window, cx);
                    }
                }),
            )
            .into_any_element()
    }

    fn playing_mark(&self, theme: Theme, playing: bool) -> AnyElement {
        div()
            .flex_none()
            .w(px(3.0))
            .h(theme.control_size(20.0))
            .rounded_full()
            .when(playing, |element| element.bg(theme.accent_text))
            .into_any_element()
    }

    fn timestamp_chip(
        &self,
        theme: Theme,
        line: &SyncedLyricLine,
        line_index: usize,
        editable: bool,
        being_typed: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if being_typed {
            return div()
                .flex_none()
                .w(theme.control_size(100.0) + px(8.0))
                .child(self.text_inputs.lyric_timestamp.clone())
                .into_any_element();
        }
        let dragged_start = self.dragged_line_start(line_index);
        let dragging = self
            .timestamp_drag
            .as_ref()
            .is_some_and(|drag| drag.line_index == line_index && drag.offset_milliseconds != 0);
        let selected = self.selected_line_index == Some(line_index);
        let chip = timestamp_text(theme, dragged_start.unwrap_or(line.start_milliseconds))
            .id(("lyric-timestamp", line_index))
            .bg(if dragging {
                theme.accent_subtle
            } else {
                with_alpha(theme.selected, 0.6)
            })
            .when(dragging, |element| element.text_color(theme.accent_text));
        if !editable {
            return chip.into_any_element();
        }
        chip.cursor(CursorStyle::ResizeLeftRight)
            .hover(move |style| style.bg(theme.selected).text_color(theme.text_primary))
            .when(self.timestamp_drag.is_none(), |element| {
                element.tooltip(tooltip(theme, self.text("timestamp-tooltip")))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.begin_timestamp_drag(line_index, event.position.x.into(), cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.toggle_timestamp_offset_menu(line_index, cx);
                }),
            )
            .when(selected, |element| {
                element
                    .tab_index(0)
                    .focus_visible(move |style| style.border_2().border_color(theme.border_focus))
                    .on_click(
                        cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                            if event.is_keyboard() {
                                cx.stop_propagation();
                                this.begin_timestamp_edit(line_index, window, cx);
                            }
                        }),
                    )
                    .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
                        let distance = event.delta.pixel_delta(px(20.0)).y;
                        if distance != px(0.0) {
                            cx.stop_propagation();
                            this.scroll_timestamp(line_index, distance > px(0.0), cx);
                        }
                    }))
            })
            .into_any_element()
    }

    fn offset_menu_button(
        &self,
        theme: Theme,
        line_index: usize,
        menu_open: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex_none()
            .child(
                icon_button(
                    theme,
                    IconButton::new(
                        format!("offset-menu-{line_index}"),
                        Icon::ClockShift,
                        self.text("shift-times"),
                    )
                    .selected(menu_open)
                    .tooltip_hidden(menu_open),
                    cx.listener(move |this, _, _, cx| {
                        this.toggle_timestamp_offset_menu(line_index, cx)
                    }),
                )
                .size(theme.control_size(28.0))
                .tab_stop(self.selected_line_index == Some(line_index)),
            )
            .when(menu_open, |element| {
                element.child(
                    div()
                        .size_0()
                        .child(self.timestamp_offset_menu(theme, line_index, cx)),
                )
            })
    }

    fn lyric_line_text_or_input(
        &self,
        theme: Theme,
        line: &SyncedLyricLine,
        being_edited: bool,
    ) -> AnyElement {
        if being_edited {
            return div()
                .flex_1()
                .min_w_0()
                .border_b_1()
                .border_color(theme.accent_text)
                .child(self.text_inputs.lyric_line.clone())
                .into_any_element();
        }
        lyric_line_text(theme)
            .child(if line.text.trim().is_empty() {
                "♪".to_string()
            } else {
                line.text.clone()
            })
            .when(line.text.trim().is_empty(), |element| {
                element.text_color(with_alpha(theme.text_secondary, 0.7))
            })
            .into_any_element()
    }

    fn tap_key(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        pressable(
            div()
                .id("tap-key")
                .size(theme.control_size(32.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .border_1()
                .border_b_3()
                .border_color(theme.accent_text)
                .text_color(theme.accent_text)
                .text_size(theme.body_text_size())
                .font_weight(gpui::FontWeight::BOLD)
                .hover(move |style| style.bg(theme.accent_subtle))
                .tooltip(tooltip(theme, self.text("tap-key-tooltip")))
                .child("T"),
            theme,
            true,
            cx.listener(|this, _, _, cx| this.stamp_tap_to_sync_line(cx)),
        )
        .into_any_element()
    }

    fn line_buttons(
        &self,
        theme: Theme,
        line_index: usize,
        group: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.selected_line_index == Some(line_index);
        div()
            .flex_none()
            .flex()
            .when(!selected, |element| {
                element
                    .invisible()
                    .group_hover(group, |style| style.visible())
            })
            .child(
                icon_button(
                    theme,
                    IconButton::new(
                        format!("insert-line-{line_index}"),
                        Icon::LineBelow,
                        self.text("insert-line-below"),
                    ),
                    cx.listener(move |this, _, window, cx| {
                        this.insert_line_below(line_index, window, cx)
                    }),
                )
                .tab_stop(selected),
            )
            .child(
                icon_button(
                    theme,
                    IconButton::new(
                        format!("delete-line-{line_index}"),
                        Icon::Bin,
                        self.text("delete-line"),
                    )
                    .shortcut("delete"),
                    cx.listener(move |this, _, _, cx| this.delete_line(line_index, cx)),
                )
                .tab_stop(selected),
            )
            .into_any_element()
    }
}

fn line_problem_mark(theme: Theme, line_index: usize, problem: String) -> Stateful<Div> {
    div()
        .id(("lyric-line-problem", line_index))
        .flex_none()
        .tooltip(tooltip(theme, problem))
        .child(icon(
            Icon::Warning,
            theme.control_size(16.0),
            theme.status_warning,
        ))
}
