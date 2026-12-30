use super::text_layout::{display_index_for_x_in_row, wrapped_row_ranges};
use super::text_ranges::{line_range_at_offset, word_range_at_offset};
use super::{MouseSelectionKind, TextInput};
use gpui::{
    px, Context, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent, Window,
};
use std::ops::Range;

impl TextInput {
    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
        cx.stop_propagation();
        self.is_selecting = true;
        let index = self.index_for_mouse_position(event.position);
        match event.click_count {
            2 => {
                let range = word_range_at_offset(&self.content, index);
                self.mouse_selection_kind = MouseSelectionKind::Word;
                self.mouse_selection_anchor_range = range.clone();
                self.selected_range = range;
                self.selection_reversed = false;
                cx.notify();
            }
            click_count if click_count >= 3 => {
                let range = if self.mode.is_multiline() {
                    line_range_at_offset(&self.content, index)
                } else {
                    0..self.content.len()
                };
                self.mouse_selection_kind = MouseSelectionKind::Line;
                self.mouse_selection_anchor_range = range.clone();
                self.selected_range = range;
                self.selection_reversed = false;
                cx.notify();
            }
            _ => {
                self.mouse_selection_kind = MouseSelectionKind::Character;
                self.mouse_selection_anchor_range = index..index;
                if event.modifiers.shift {
                    self.select_to(index, cx);
                } else {
                    self.move_to(index, cx)
                }
            }
        }
    }

    pub(super) fn on_mouse_up(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.is_selecting = false;
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.continue_mouse_selection(event.position, cx);
        }
    }

    pub(super) fn continue_mouse_selection(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.auto_scroll_for_drag_position(position);
        let index = self.index_for_mouse_position(position);
        match self.mouse_selection_kind {
            MouseSelectionKind::Character => self.select_to(index, cx),
            MouseSelectionKind::Word => {
                let current = word_range_at_offset(&self.content, index);
                self.select_unit_range(current, cx);
            }
            MouseSelectionKind::Line => {
                let current = if self.mode.is_multiline() {
                    line_range_at_offset(&self.content, index)
                } else {
                    0..self.content.len()
                };
                self.select_unit_range(current, cx);
            }
        }
    }

    pub(super) fn select_unit_range(&mut self, current: Range<usize>, cx: &mut Context<Self>) {
        let anchor = self.mouse_selection_anchor_range.clone();
        let reversed = current.start < anchor.start;
        self.selected_range = if reversed {
            current.start..anchor.end
        } else {
            anchor.start..current.end.max(anchor.end)
        };
        self.selection_reversed = reversed;
        cx.notify();
    }

    pub(super) fn vertical_scroll_limit(&self) -> f32 {
        let Some((layout, bounds)) = self.last_layout.as_ref().zip(self.last_bounds) else {
            return 0.0;
        };
        let content_height = layout
            .lines
            .last()
            .map(|line| line.top + line.height)
            .unwrap_or_default();
        (f32::from(content_height) - f32::from(bounds.size.height)).max(0.0)
    }

    pub(super) fn on_scroll(
        &mut self,
        event: &ScrollEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.mode.is_multiline() {
            return;
        }
        let delta = event.delta.pixel_delta(px(self.text_line_height()));
        let previous_offset = self.vertical_scroll_offset;
        let next_offset =
            (previous_offset - f32::from(delta.y)).clamp(0.0, self.vertical_scroll_limit());
        if next_offset == previous_offset {
            return;
        }
        self.vertical_scroll_offset = next_offset;
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(layout)) = (self.last_bounds.as_ref(), self.current_layout())
        else {
            return 0;
        };
        let horizontal_scroll = if self.mode.is_multiline() {
            0.0
        } else {
            self.horizontal_scroll_offset
        };
        let vertical_scroll = if self.mode.is_multiline() {
            self.vertical_scroll_offset
        } else {
            0.0
        };
        let x = position.x - bounds.left() + px(horizontal_scroll);
        let y = position.y - bounds.top() + px(vertical_scroll);
        if y <= px(0.0) {
            return self.content_offset_from_display_offset(
                layout
                    .lines
                    .first()
                    .map(|line| line.display_range.start)
                    .unwrap_or(0),
            );
        }
        let mut target_line_index = layout.lines.len().saturating_sub(1);
        for (line_index, line) in layout.lines.iter().enumerate() {
            if y < line.top + line.height {
                target_line_index = line_index;
                break;
            }
        }
        let Some(line) = layout.lines.get(target_line_index) else {
            return self.content.len();
        };
        let y_inside_line = (y - line.top).max(px(0.0));
        let row_index = ((y_inside_line / layout.line_height) as usize)
            .min(wrapped_row_ranges(line).len().saturating_sub(1));
        let rows = wrapped_row_ranges(line);
        let Some(row_range) = rows.get(row_index).cloned() else {
            return self.content.len();
        };
        let display_index_in_line = display_index_for_x_in_row(line, &row_range, x);
        self.content_offset_from_display_offset(line.display_range.start + display_index_in_line)
    }

    pub(super) fn auto_scroll_for_drag_position(&mut self, position: Point<Pixels>) {
        let Some(bounds) = self.last_bounds else {
            return;
        };
        if self.mode.is_multiline() {
            let line_height = self.text_line_height();
            if position.y < bounds.top() + px(4.0) {
                self.vertical_scroll_offset = (self.vertical_scroll_offset - line_height).max(0.0);
            } else if position.y > bounds.bottom() - px(4.0) {
                self.vertical_scroll_offset += line_height;
            }
        } else {
            if position.x < bounds.left() + px(4.0) {
                self.horizontal_scroll_offset = (self.horizontal_scroll_offset - 16.0).max(0.0);
            } else if position.x > bounds.right() - px(4.0) {
                self.horizontal_scroll_offset += 16.0;
            }
        }
    }
}
