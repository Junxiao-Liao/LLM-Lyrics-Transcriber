use super::text_layout::{cursor_bounds_in_layout, selection_bounds_in_layout};
use super::text_ranges::clamp_range_to_text;
use super::TextInput;
use gpui::{px, Bounds, Context, EntityInputHandler, Pixels, UTF16Selection, Window};
use std::ops::Range;

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = clamp_range_to_text(&self.content, self.range_from_utf16(&range_utf16));
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.replace_content_range(range, new_text, false, None, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.replace_content_range(range, new_text, true, new_selected_range_utf16, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.current_layout()?.clone();
        let range = clamp_range_to_text(&self.content, self.range_from_utf16(&range_utf16));
        let display_start = self.display_offset_from_content_offset(range.start);
        let display_end = self.display_offset_from_content_offset(range.end);
        let selection_bounds = selection_bounds_in_layout(
            &layout,
            display_start..display_end,
            bounds,
            px(self.horizontal_scroll_offset),
            px(self.vertical_scroll_offset),
        );
        if !selection_bounds.is_empty() {
            let mut union = selection_bounds[0];
            for bounds in selection_bounds.iter().skip(1) {
                union = union.union(bounds);
            }
            return Some(union);
        }
        cursor_bounds_in_layout(
            &layout,
            display_start,
            bounds,
            px(self.horizontal_scroll_offset),
            px(self.vertical_scroll_offset),
        )
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let bounds = self.last_bounds?;
        bounds.localize(&point)?;
        let content_index = self.index_for_mouse_position(point);
        Some(self.offset_to_utf16(content_index))
    }
}
