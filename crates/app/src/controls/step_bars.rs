use super::button::pressable;
use super::tooltip::tooltip;
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, App, SharedString, Window};
use std::rc::Rc;

const SHORTEST_BAR_HEIGHT: f32 = 8.0;
const TALLEST_BAR_HEIGHT: f32 = 24.0;

pub(crate) struct StepBars {
    pub labels: Vec<SharedString>,
    pub filled_up_to: Option<usize>,
    pub chosen: bool,
}

pub(crate) fn step_bars(
    theme: Theme,
    id: &'static str,
    bars: StepBars,
    on_choose: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_choose = Rc::new(on_choose);
    let last_index = bars.labels.len().saturating_sub(1).max(1) as f32;
    let filled_color = if bars.chosen {
        theme.accent_text
    } else {
        theme.text_secondary
    };
    div()
        .flex_none()
        .flex()
        .children(bars.labels.into_iter().enumerate().map(|(index, label)| {
            let on_choose = on_choose.clone();
            let height = SHORTEST_BAR_HEIGHT
                + (TALLEST_BAR_HEIGHT - SHORTEST_BAR_HEIGHT) * index as f32 / last_index;
            let filled = bars.filled_up_to.is_some_and(|filled| index <= filled);
            let element = div()
                .id((id, index))
                .h(theme.control_size(36.0))
                .px(px(3.0))
                .pb(px(6.0))
                .flex()
                .items_end()
                .rounded(px(6.0))
                .hover(move |style| style.bg(theme.elevated))
                .tooltip(tooltip(theme, label))
                .child(
                    div()
                        .w(theme.control_size(18.0))
                        .h(theme.control_size(height))
                        .rounded(px(4.0))
                        .bg(if filled {
                            filled_color
                        } else {
                            theme.border_default
                        }),
                );
            pressable(element, theme, true, move |_, window, cx| {
                on_choose(&index, window, cx)
            })
        }))
        .into_any_element()
}
