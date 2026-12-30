use gpui::{point, px, size, Bounds, LineLayout, Pixels, TextRun, UnderlineStyle, WrappedLine};
use std::ops::Range;
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct LogicalLineGeometry {
    pub(super) line_layout: Arc<LineLayout>,
    pub(super) wrap_boundaries: Vec<gpui::WrapBoundary>,
    pub(super) display_range: Range<usize>,
    pub(super) top: Pixels,
    pub(super) height: Pixels,
}

#[derive(Clone)]
pub(super) struct TextLayoutGeometry {
    pub(super) lines: Vec<LogicalLineGeometry>,
    pub(super) line_height: Pixels,
    pub(super) content_version: u64,
}

pub(super) struct PositionedLogicalLine {
    pub(super) line: WrappedLine,
    pub(super) top: Pixels,
    pub(super) height: Pixels,
}

pub(super) fn wrapped_row_ranges(line: &LogicalLineGeometry) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    let mut start = 0;
    for boundary in &line.wrap_boundaries {
        let end = line
            .line_layout
            .runs
            .get(boundary.run_ix)
            .and_then(|run| run.glyphs.get(boundary.glyph_ix))
            .map(|glyph| glyph.index.min(line.line_layout.len));
        if let Some(end) = end {
            if end > start {
                rows.push(start..end);
                start = end;
            }
        }
    }
    rows.push(start..line.line_layout.len);
    if rows.is_empty() {
        rows.push(0..0);
    }
    rows
}

pub(super) fn visual_row_count(layout: &TextLayoutGeometry) -> usize {
    layout
        .lines
        .iter()
        .map(|line| wrapped_row_ranges(line).len())
        .sum()
}

pub(super) fn visual_row_at_index(
    layout: &TextLayoutGeometry,
    target_row: usize,
) -> Option<(&LogicalLineGeometry, Range<usize>)> {
    let mut row_index = 0;
    for line in &layout.lines {
        for row_range in wrapped_row_ranges(line) {
            if row_index == target_row {
                return Some((line, row_range));
            }
            row_index += 1;
        }
    }
    None
}

pub(super) fn visual_row_for_display_offset(
    layout: &TextLayoutGeometry,
    display_offset: usize,
) -> Option<(usize, Pixels)> {
    let mut visual_row = 0;
    for line in &layout.lines {
        let rows = wrapped_row_ranges(line);
        if display_offset < line.display_range.start || display_offset > line.display_range.end {
            visual_row += rows.len();
            continue;
        }
        let index_in_line = display_offset
            .saturating_sub(line.display_range.start)
            .min(line.line_layout.len);
        for (row_index, row_range) in rows.iter().enumerate() {
            let at_start_of_row = index_in_line == row_range.start && row_index > 0;
            let inside_row = index_in_line >= row_range.start && index_in_line < row_range.end;
            let at_end_of_last_row = row_index + 1 == rows.len()
                && index_in_line == line.line_layout.len
                && row_range.end == line.line_layout.len;
            let empty_row = row_range.is_empty() && index_in_line == row_range.start;
            if at_start_of_row || inside_row || at_end_of_last_row || empty_row {
                let row_start_x = line.line_layout.x_for_index(row_range.start);
                let x = line.line_layout.x_for_index(index_in_line) - row_start_x;
                return Some((visual_row + row_index, x));
            }
        }
    }
    None
}

pub(super) fn display_index_for_x_in_row(
    line: &LogicalLineGeometry,
    row_range: &Range<usize>,
    x: Pixels,
) -> usize {
    let row_start_x = line.line_layout.x_for_index(row_range.start);
    let row_end_x = if row_range.end == line.line_layout.len {
        line.line_layout.width
    } else {
        line.line_layout.x_for_index(row_range.end)
    };
    let x_in_unwrapped_line = x + row_start_x;
    if x_in_unwrapped_line <= row_start_x {
        row_range.start
    } else if x_in_unwrapped_line >= row_end_x {
        row_range.end
    } else {
        line.line_layout
            .closest_index_for_x(x_in_unwrapped_line)
            .clamp(row_range.start, row_range.end)
    }
}

pub(super) fn text_runs_for_line(
    display_line_len: usize,
    display_line_range: Range<usize>,
    marked_display_range: Option<Range<usize>>,
    base_run: &TextRun,
) -> Vec<TextRun> {
    let local_marked_range = marked_display_range.and_then(|range| {
        let start = range.start.max(display_line_range.start);
        let end = range.end.min(display_line_range.end);
        (start < end).then(|| {
            start.saturating_sub(display_line_range.start)
                ..end.saturating_sub(display_line_range.start)
        })
    });
    let Some(marked_range) = local_marked_range else {
        return if display_line_len == 0 {
            Vec::new()
        } else {
            vec![TextRun {
                len: display_line_len,
                ..base_run.clone()
            }]
        };
    };
    let marked_end = marked_range.end.min(display_line_len);
    let marked_start = marked_range.start.min(marked_end);
    [
        (0..marked_start, None),
        (
            marked_start..marked_end,
            Some(UnderlineStyle {
                color: Some(base_run.color),
                thickness: px(1.0),
                wavy: false,
            }),
        ),
        (marked_end..display_line_len, None),
    ]
    .into_iter()
    .filter(|(range, _)| !range.is_empty())
    .map(|(range, underline)| TextRun {
        len: range.end - range.start,
        underline,
        ..base_run.clone()
    })
    .collect()
}

pub(super) fn selection_bounds_in_layout(
    layout: &TextLayoutGeometry,
    display_range: Range<usize>,
    bounds: Bounds<Pixels>,
    horizontal_scroll_offset: Pixels,
    vertical_scroll_offset: Pixels,
) -> Vec<Bounds<Pixels>> {
    if display_range.start >= display_range.end {
        return Vec::new();
    }
    let mut output = Vec::new();
    for line in &layout.lines {
        let intersection_start = display_range.start.max(line.display_range.start);
        let intersection_end = display_range.end.min(line.display_range.end);
        if intersection_start >= intersection_end {
            continue;
        }
        let local_start = intersection_start - line.display_range.start;
        let local_end = intersection_end - line.display_range.start;
        for (row_index, row_range) in wrapped_row_ranges(line).into_iter().enumerate() {
            let start = local_start.max(row_range.start);
            let end = local_end.min(row_range.end);
            if start >= end {
                continue;
            }
            let row_start_x = line.line_layout.x_for_index(row_range.start);
            let start_x = line.line_layout.x_for_index(start) - row_start_x;
            let end_x = line.line_layout.x_for_index(end) - row_start_x;
            let y = line.top + layout.line_height * row_index as f32;
            output.push(Bounds::new(
                point(
                    bounds.left() + start_x - horizontal_scroll_offset,
                    bounds.top() + y - vertical_scroll_offset,
                ),
                size(end_x - start_x, layout.line_height),
            ));
        }
    }
    output
}

pub(super) fn cursor_bounds_in_layout(
    layout: &TextLayoutGeometry,
    display_cursor: usize,
    bounds: Bounds<Pixels>,
    horizontal_scroll_offset: Pixels,
    vertical_scroll_offset: Pixels,
) -> Option<Bounds<Pixels>> {
    let (visual_row, x) = visual_row_for_display_offset(layout, display_cursor)?;
    let (line, row_range) = visual_row_at_index(layout, visual_row)?;
    let row_index = wrapped_row_ranges(line)
        .iter()
        .position(|range| *range == row_range)
        .unwrap_or(0);
    let y = line.top + layout.line_height * row_index as f32;
    Some(Bounds::new(
        point(
            bounds.left() + x - horizontal_scroll_offset,
            bounds.top() + y - vertical_scroll_offset,
        ),
        size(px(2.0), layout.line_height),
    ))
}
