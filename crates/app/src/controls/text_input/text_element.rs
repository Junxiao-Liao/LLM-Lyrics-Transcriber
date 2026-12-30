use super::text_layout::{
    cursor_bounds_in_layout, selection_bounds_in_layout, text_runs_for_line, LogicalLineGeometry,
    PositionedLogicalLine, TextLayoutGeometry,
};
use super::text_ranges::{clamp_range_to_text, logical_line_ranges};
use super::TextInput;
use gpui::{
    fill, point, prelude::*, px, relative, size, App, Bounds, DispatchPhase, ElementId,
    ElementInputHandler, Entity, GlobalElementId, LayoutId, MouseMoveEvent, MouseUpEvent,
    PaintQuad, Pixels, Style, TextRun, Window,
};

pub struct TextElement {
    pub(super) input: Entity<TextInput>,
}

pub struct PrepaintState {
    pub(super) lines: Vec<PositionedLogicalLine>,
    pub(super) horizontal_scroll_offset: f32,
    pub(super) vertical_scroll_offset: f32,
    pub(super) cursor: Option<PaintQuad>,
    pub(super) selections: Vec<PaintQuad>,
    pub(super) scrollbar: Option<PaintQuad>,
    pub(super) geometry: TextLayoutGeometry,
    pub(super) cursor_offset: usize,
    pub(super) content_version: u64,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.input.read(cx);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = if input.mode.is_multiline() {
            relative(1.).into()
        } else {
            window.line_height().into()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let content_is_empty = input.content.is_empty();
        let selected_range = clamp_range_to_text(&input.content, input.selected_range.clone());
        let cursor = input.cursor_offset();
        let style = window.text_style();
        let (display_text, text_color) = if content_is_empty {
            (input.placeholder.clone(), input.theme.text_secondary.into())
        } else {
            (input.displayed_content(), style.color)
        };
        let base_run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let wrap_width = input.mode.is_multiline().then_some(bounds.size.width);
        let marked_display_range = input.marked_range.as_ref().map(|range| {
            input.display_offset_from_content_offset(range.start)
                ..input.display_offset_from_content_offset(range.end)
        });
        let display_ranges = logical_line_ranges(&display_text);
        let mut positioned_lines = Vec::new();
        let mut geometry_lines = Vec::new();
        let mut top = px(0.0);
        for display_range in display_ranges {
            let line_text = display_text[display_range.clone()].to_string();
            let runs = text_runs_for_line(
                display_range.end - display_range.start,
                display_range.clone(),
                marked_display_range.clone(),
                &base_run,
            );
            let shaped_lines = window.text_system().shape_text(
                line_text.into(),
                font_size,
                &runs,
                wrap_width,
                None,
            );
            let line = shaped_lines
                .ok()
                .and_then(|mut lines| lines.pop())
                .unwrap_or_default();
            let row_count = line.wrap_boundaries.len() + 1;
            let height = line_height * row_count as f32;
            let geometry_line = LogicalLineGeometry {
                line_layout: line.unwrapped_layout.clone(),
                wrap_boundaries: line.wrap_boundaries.iter().copied().collect(),
                display_range,
                top,
                height,
            };
            geometry_lines.push(geometry_line);
            positioned_lines.push(PositionedLogicalLine { line, top, height });
            top += height;
        }
        let content_height = top;
        let geometry = TextLayoutGeometry {
            lines: geometry_lines,
            line_height,
            content_version: input.content_version,
        };
        let display_cursor = input.display_offset_from_content_offset(cursor);
        let display_selection_start =
            input.display_offset_from_content_offset(selected_range.start);
        let display_selection_end = input.display_offset_from_content_offset(selected_range.end);
        let mut horizontal_scroll_offset = input.horizontal_scroll_offset;
        let mut vertical_scroll_offset = input.vertical_scroll_offset;
        let visible_width = f32::from(bounds.size.width);
        let visible_height = f32::from(bounds.size.height);
        let maximum_scroll = if input.mode.is_multiline() {
            (f32::from(content_height) - visible_height).max(0.0)
        } else {
            let text_width = geometry
                .lines
                .first()
                .map(|line| f32::from(line.line_layout.width))
                .unwrap_or(0.0);
            (text_width - visible_width).max(0.0)
        };
        if input.mode.is_multiline() {
            horizontal_scroll_offset = 0.0;
            vertical_scroll_offset = vertical_scroll_offset.clamp(0.0, maximum_scroll);
        } else {
            vertical_scroll_offset = 0.0;
            horizontal_scroll_offset = horizontal_scroll_offset.min(maximum_scroll);
        }
        let cursor_state_changed =
            input.last_presented_cursor_state != Some((cursor, input.content_version));
        let cursor_bounds = if cursor_state_changed {
            cursor_bounds_in_layout(
                &geometry,
                display_cursor,
                bounds,
                px(horizontal_scroll_offset),
                px(vertical_scroll_offset),
            )
        } else {
            None
        };
        if let Some(cursor_bounds) = cursor_bounds {
            if input.mode.is_multiline() {
                let cursor_top = f32::from(cursor_bounds.origin.y - bounds.origin.y);
                let cursor_bottom = cursor_top + f32::from(cursor_bounds.size.height);
                if cursor_top < 0.0 {
                    vertical_scroll_offset =
                        (vertical_scroll_offset + cursor_top).clamp(0.0, maximum_scroll);
                } else if cursor_bottom > visible_height {
                    vertical_scroll_offset = (vertical_scroll_offset + cursor_bottom
                        - visible_height)
                        .clamp(0.0, maximum_scroll);
                }
            } else {
                let cursor_x = f32::from(cursor_bounds.origin.x - bounds.origin.x);
                if cursor_x > visible_width - 8.0 {
                    horizontal_scroll_offset =
                        (horizontal_scroll_offset + cursor_x - visible_width + 8.0)
                            .clamp(0.0, maximum_scroll);
                } else if cursor_x < 0.0 {
                    horizontal_scroll_offset =
                        (horizontal_scroll_offset + cursor_x - 8.0).clamp(0.0, maximum_scroll);
                }
            }
        }
        let selection_color = if input.focus_handle.is_focused(window) {
            input.theme.text_selection
        } else {
            input.theme.text_selection_unfocused
        };
        let selections = if content_is_empty || selected_range.is_empty() {
            Vec::new()
        } else {
            selection_bounds_in_layout(
                &geometry,
                display_selection_start..display_selection_end,
                bounds,
                px(horizontal_scroll_offset),
                px(vertical_scroll_offset),
            )
            .into_iter()
            .map(|bounds| fill(bounds, selection_color))
            .collect()
        };
        let cursor_quad = if selected_range.is_empty() && input.focus_handle.is_focused(window) {
            cursor_bounds_in_layout(
                &geometry,
                display_cursor,
                bounds,
                px(horizontal_scroll_offset),
                px(vertical_scroll_offset),
            )
            .map(|cursor_bounds| fill(cursor_bounds, input.theme.accent_text))
        } else {
            None
        };
        let scrollbar = if input.mode.is_multiline()
            && f32::from(content_height) > visible_height
            && visible_height > 0.0
        {
            let content_height_f32 = f32::from(content_height);
            let thumb_height = (visible_height * visible_height / content_height_f32)
                .max(18.0)
                .min(visible_height);
            let maximum_scroll = (content_height_f32 - visible_height).max(1.0);
            let thumb_travel = (visible_height - thumb_height).max(0.0);
            let thumb_top =
                bounds.top() + px(thumb_travel * vertical_scroll_offset / maximum_scroll);
            Some(fill(
                Bounds::new(
                    point(bounds.right() - px(3.0), thumb_top),
                    size(px(2.0), px(thumb_height)),
                ),
                input.theme.border_default,
            ))
        } else {
            None
        };
        PrepaintState {
            lines: positioned_lines,
            horizontal_scroll_offset,
            vertical_scroll_offset,
            cursor: cursor_quad,
            selections,
            scrollbar,
            geometry,
            cursor_offset: cursor,
            content_version: input.content_version,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if self.input.read(cx).is_selecting {
            let input = self.input.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _window, cx| {
                if phase == DispatchPhase::Bubble {
                    input.update(cx, |input, cx| {
                        if input.is_selecting {
                            input.continue_mouse_selection(event.position, cx);
                        }
                    });
                }
            });
            let input = self.input.clone();
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _window, cx| {
                if phase == DispatchPhase::Bubble {
                    input.update(cx, |input, cx| {
                        input.is_selecting = false;
                        cx.notify();
                    });
                }
            });
        }
        let selections = std::mem::take(&mut prepaint.selections);
        let cursor = prepaint.cursor.take();
        let scrollbar = prepaint.scrollbar.take();
        let lines = std::mem::take(&mut prepaint.lines);
        let horizontal_scroll_offset = prepaint.horizontal_scroll_offset;
        let vertical_scroll_offset = prepaint.vertical_scroll_offset;
        let line_height = prepaint.geometry.line_height;
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            for selection in selections {
                window.paint_quad(selection);
            }
            for positioned_line in lines {
                let origin = point(
                    bounds.left() - px(horizontal_scroll_offset),
                    bounds.top() + positioned_line.top - px(vertical_scroll_offset),
                );
                if origin.y + positioned_line.height >= bounds.top() && origin.y <= bounds.bottom()
                {
                    let _ = positioned_line.line.paint(
                        origin,
                        line_height,
                        gpui::TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }
            }
            if focus_handle.is_focused(window) {
                if let Some(cursor) = cursor {
                    window.paint_quad(cursor);
                }
            }
        });
        if let Some(scrollbar) = scrollbar {
            window.paint_quad(scrollbar);
        }
        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(prepaint.geometry.clone());
            input.last_bounds = Some(bounds);
            input.horizontal_scroll_offset = horizontal_scroll_offset;
            input.vertical_scroll_offset = vertical_scroll_offset;
            input.last_presented_cursor_state =
                Some((prepaint.cursor_offset, prepaint.content_version));
        });
    }
}
