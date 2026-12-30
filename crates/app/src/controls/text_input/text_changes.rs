use super::text_layout::{
    display_index_for_x_in_row, visual_row_at_index, visual_row_count,
    visual_row_for_display_offset, TextLayoutGeometry,
};
use super::text_ranges::{
    clamp_offset_to_text, clamp_range_to_text, normalize_text_for_mode, utf16_offset_from_utf8,
    utf8_offset_from_utf16,
};
use super::{TextInput, TextInputEvent, TextSnapshot};
use gpui::{Context, SharedString, Window};
use std::ops::Range;
use std::time::Instant;
use unicode_segmentation::UnicodeSegmentation;

impl TextInput {
    pub(super) fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        let offset = clamp_offset_to_text(&self.content, offset);
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.preferred_cursor_x = None;
        cx.notify()
    }

    pub(super) fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    pub(super) fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        let offset = clamp_offset_to_text(&self.content, offset);
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.preferred_cursor_x = None;
        cx.notify()
    }

    pub(super) fn move_cursor_vertically(
        &mut self,
        row_delta: isize,
        selecting: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(layout) = self.current_layout().cloned() else {
            return;
        };
        let display_cursor = self.display_offset_from_content_offset(self.cursor_offset());
        let Some((visual_row, cursor_x)) = visual_row_for_display_offset(&layout, display_cursor)
        else {
            return;
        };
        let preferred_x = self.preferred_cursor_x.unwrap_or(cursor_x);
        let row_count = visual_row_count(&layout);
        if row_count == 0 {
            return;
        }
        let target_row =
            (visual_row as isize + row_delta).clamp(0, row_count as isize - 1) as usize;
        let Some((line, row_range)) = visual_row_at_index(&layout, target_row) else {
            return;
        };
        let display_index_in_line = display_index_for_x_in_row(line, &row_range, preferred_x);
        let content_offset = self
            .content_offset_from_display_offset(line.display_range.start + display_index_in_line);
        if selecting {
            self.select_to(content_offset, cx);
        } else {
            self.move_to(content_offset, cx);
        }
        self.preferred_cursor_x = Some(preferred_x);
        cx.notify();
    }

    pub(super) fn visible_row_count(&self) -> usize {
        let Some(bounds) = self.last_bounds else {
            return 1;
        };
        (f32::from(bounds.size.height) / (self.text_line_height()))
            .floor()
            .max(1.0) as usize
    }

    pub(super) fn current_layout(&self) -> Option<&TextLayoutGeometry> {
        self.last_layout.as_ref().filter(|layout| {
            layout.content_version == self.content_version && !layout.lines.is_empty()
        })
    }

    pub(super) fn offset_from_utf16(&self, offset: usize) -> usize {
        utf8_offset_from_utf16(&self.content, offset)
    }

    pub(super) fn offset_to_utf16(&self, offset: usize) -> usize {
        utf16_offset_from_utf8(&self.content, offset)
    }

    pub(super) fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    pub(super) fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    pub(super) fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    pub(super) fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub(super) fn displayed_content(&self) -> SharedString {
        if self.mask_display {
            "•".repeat(self.content.chars().count()).into()
        } else {
            self.content.clone()
        }
    }

    pub(super) fn display_offset_from_content_offset(&self, offset: usize) -> usize {
        let offset = clamp_offset_to_text(&self.content, offset);
        if self.mask_display {
            self.content[..offset].chars().count() * "•".len()
        } else {
            offset
        }
    }

    pub(super) fn content_offset_from_display_offset(&self, offset: usize) -> usize {
        if !self.mask_display {
            return clamp_offset_to_text(&self.content, offset);
        }
        let character_index = offset / "•".len();
        self.content
            .char_indices()
            .nth(character_index)
            .map(|(index, _)| index)
            .unwrap_or(self.content.len())
    }

    pub(super) fn current_snapshot(&self) -> TextSnapshot {
        TextSnapshot {
            content: self.content.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        }
    }

    pub(super) fn push_undo_snapshot(&mut self, coalesce_character_insertion: bool) {
        let now = Instant::now();
        let coalesce = coalesce_character_insertion
            && self.last_edit_was_character_insertion
            && self
                .last_edit_at
                .is_some_and(|last| now.duration_since(last).as_millis() < 500);
        if !coalesce {
            if self.undo_stack.len() >= 100 {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(self.current_snapshot());
        }
        self.redo_stack.clear();
        self.last_edit_at = Some(now);
        self.last_edit_was_character_insertion = coalesce_character_insertion;
    }

    pub(super) fn apply_snapshot(
        &mut self,
        snapshot: TextSnapshot,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.content = snapshot.content;
        self.selected_range = clamp_range_to_text(&self.content, snapshot.selected_range);
        self.selection_reversed = snapshot.selection_reversed;
        self.marked_range = None;
        self.content_version = self.content_version.wrapping_add(1);
        self.preferred_cursor_x = None;
        self.last_edit_at = None;
        self.last_edit_was_character_insertion = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
        cx.emit(TextInputEvent::Edited);
    }

    pub(super) fn replace_content_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        marked: bool,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            return;
        }
        let range = clamp_range_to_text(&self.content, range);
        let normalized_text = normalize_text_for_mode(new_text, self.mode);
        let character_insertion = range.is_empty()
            && normalized_text.chars().count() == 1
            && normalized_text
                .chars()
                .next()
                .is_some_and(|character| !character.is_whitespace());
        self.push_undo_snapshot(character_insertion);
        self.content = (self.content[0..range.start].to_owned()
            + &normalized_text
            + &self.content[range.end..])
            .into();
        if marked && !normalized_text.is_empty() {
            self.marked_range = Some(range.start..range.start + normalized_text.len());
        } else {
            self.marked_range = None;
        }
        self.selected_range = new_selected_range_utf16
            .as_ref()
            .map(|selection_utf16| {
                let selection_start = utf8_offset_from_utf16(
                    &normalized_text,
                    selection_utf16.start.min(selection_utf16.end),
                );
                let selection_end = utf8_offset_from_utf16(
                    &normalized_text,
                    selection_utf16.end.max(selection_utf16.start),
                );
                range.start + selection_start..range.start + selection_end
            })
            .unwrap_or_else(|| {
                range.start + normalized_text.len()..range.start + normalized_text.len()
            });
        self.selected_range = clamp_range_to_text(&self.content, self.selected_range.clone());
        self.selection_reversed = false;
        self.content_version = self.content_version.wrapping_add(1);
        self.preferred_cursor_x = None;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
        cx.emit(TextInputEvent::Edited);
    }
}
