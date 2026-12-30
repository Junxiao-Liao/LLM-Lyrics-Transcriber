mod editing_commands;
mod key_bindings;
mod platform_input;
mod pointer_selection;
mod text_changes;
mod text_element;
mod text_layout;
mod text_ranges;

pub(crate) use key_bindings::{bind_text_input_keys, key_binding};

use crate::theme::Theme;
use gpui::{
    div, prelude::*, px, App, Bounds, Context, CursorStyle, EntityInputHandler, EventEmitter,
    FocusHandle, Focusable, MouseButton, Pixels, SharedString, Window,
};
use std::ops::Range;
use std::time::Instant;
use text_element::TextElement;
use text_layout::TextLayoutGeometry;
use text_ranges::{logical_line_ranges, normalize_text_for_mode};

pub enum TextInputEvent {
    Edited,
    Submitted,
    Cancelled,
}

impl EventEmitter<TextInputEvent> for TextInput {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextInputMode {
    SingleLine,
    Multiline {
        min_lines: usize,
        max_height_px: f32,
        submits_on_enter: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextInputAppearance {
    Framed,
    LyricLine,
}

impl TextInputMode {
    fn is_multiline(self) -> bool {
        matches!(self, Self::Multiline { .. })
    }
}

#[derive(Clone)]
struct TextSnapshot {
    content: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MouseSelectionKind {
    Character,
    Word,
    Line,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    mask_display: bool,
    read_only: bool,
    mode: TextInputMode,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<TextLayoutGeometry>,
    last_bounds: Option<Bounds<Pixels>>,
    horizontal_scroll_offset: f32,
    vertical_scroll_offset: f32,
    preferred_cursor_x: Option<Pixels>,
    is_selecting: bool,
    mouse_selection_kind: MouseSelectionKind,
    mouse_selection_anchor_range: Range<usize>,
    undo_stack: Vec<TextSnapshot>,
    redo_stack: Vec<TextSnapshot>,
    last_edit_at: Option<Instant>,
    last_edit_was_character_insertion: bool,
    content_version: u64,
    last_presented_cursor_state: Option<(usize, u64)>,
    theme: Theme,
    appearance: TextInputAppearance,
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, content: &str, placeholder: &str) -> Self {
        Self::new_with_mode(cx, content, placeholder, TextInputMode::SingleLine)
    }

    pub fn new_multiline(cx: &mut Context<Self>, content: &str, placeholder: &str) -> Self {
        Self::new_with_mode(
            cx,
            content,
            placeholder,
            TextInputMode::Multiline {
                min_lines: 6,
                max_height_px: 180.0,
                submits_on_enter: false,
            },
        )
    }

    pub fn new_message(cx: &mut Context<Self>, content: &str, placeholder: &str) -> Self {
        Self::new_with_mode(
            cx,
            content,
            placeholder,
            TextInputMode::Multiline {
                min_lines: 3,
                max_height_px: 140.0,
                submits_on_enter: true,
            },
        )
    }

    fn new_with_mode(
        cx: &mut Context<Self>,
        content: &str,
        placeholder: &str,
        mode: TextInputMode,
    ) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            content: normalize_text_for_mode(content, mode).into(),
            placeholder: placeholder.to_string().into(),
            mask_display: false,
            read_only: false,
            mode,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            horizontal_scroll_offset: 0.0,
            vertical_scroll_offset: 0.0,
            preferred_cursor_x: None,
            is_selecting: false,
            mouse_selection_kind: MouseSelectionKind::Character,
            mouse_selection_anchor_range: 0..0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit_at: None,
            last_edit_was_character_insertion: false,
            content_version: 0,
            last_presented_cursor_state: None,
            theme: Theme::dark(),
            appearance: TextInputAppearance::Framed,
        }
    }

    pub fn new_masked(cx: &mut Context<Self>, content: &str, placeholder: &str) -> Self {
        let mut input = Self::new(cx, content, placeholder);
        input.mask_display = true;
        input
    }

    pub fn set_placeholder(&mut self, placeholder: &str) {
        self.placeholder = placeholder.to_string().into();
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn with_appearance(self, appearance: TextInputAppearance) -> Self {
        Self { appearance, ..self }
    }

    pub fn insert_at_cursor(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text_in_range(None, text, window, cx);
        window.focus(&self.focus_handle, cx);
    }

    pub fn focus_and_select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    fn text_line_height(&self) -> f32 {
        let text_size = match self.appearance {
            TextInputAppearance::Framed => self.theme.body_text_size(),
            TextInputAppearance::LyricLine => self.theme.lyric_text_size(),
        };
        f32::from(text_size) * 1.4
    }

    pub fn is_masked(&self) -> bool {
        self.mask_display
    }

    pub fn set_mask_display(&mut self, mask_display: bool) {
        self.mask_display = mask_display;
    }

    pub fn content(&self) -> String {
        self.content.to_string()
    }

    pub fn content_text(&self) -> &str {
        &self.content
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = normalize_text_for_mode(content, self.mode).into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.preferred_cursor_x = None;
        self.horizontal_scroll_offset = 0.0;
        self.vertical_scroll_offset = 0.0;
        self.content_version = self.content_version.wrapping_add(1);
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let multiline = self.mode.is_multiline();
        let framed = self.appearance == TextInputAppearance::Framed;
        let font_scale = self.theme.font_scale;
        let text_size = if framed {
            self.theme.body_text_size()
        } else {
            self.theme.lyric_text_size()
        };
        let line_height = self.text_line_height();
        let frame_height = match self.mode {
            TextInputMode::SingleLine if framed => f32::from(self.theme.control_size(34.0)),
            TextInputMode::SingleLine => line_height + 2.0,
            TextInputMode::Multiline {
                min_lines,
                max_height_px,
                ..
            } => {
                let content_lines = logical_line_ranges(&self.displayed_content()).len();
                let minimum_height = min_lines as f32 * line_height + 8.0;
                let desired_height = content_lines.max(min_lines) as f32 * line_height + 8.0;
                desired_height
                    .min((max_height_px * font_scale.max(0.85)).max(minimum_height))
                    .max(minimum_height)
            }
        };
        div()
            .flex()
            .key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::delete_word_right))
            .on_action(cx.listener(Self::delete_to_line_start))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::page_up))
            .on_action(cx.listener(Self::page_down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::insert_line_break))
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::document_start))
            .on_action(cx.listener(Self::document_end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_scroll(cx.listener(Self::on_scroll))
            .h(px(frame_height))
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .when(framed, |element| {
                element.px(px(10.0)).py_1().rounded(px(8.0)).border_1()
            })
            .flex()
            .when(!multiline, |element| element.items_center())
            .when(multiline, |element| element.items_start())
            .border_color(if self.focus_handle.is_focused(window) && !self.read_only {
                self.theme.accent_text
            } else if self.read_only {
                self.theme.border_subtle
            } else {
                self.theme.border_default
            })
            .when(framed, |element| {
                element.bg(if self.read_only {
                    self.theme.elevated
                } else {
                    self.theme.canvas
                })
            })
            .text_color(if self.read_only {
                self.theme.text_secondary
            } else {
                self.theme.text_primary
            })
            .line_height(px(line_height))
            .text_size(text_size)
            .child(
                div()
                    .w_full()
                    .when(multiline, |element| element.h_full())
                    .child(TextElement { input: cx.entity() }),
            )
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
