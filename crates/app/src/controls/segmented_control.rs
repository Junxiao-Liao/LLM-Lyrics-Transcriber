use super::button::pressable;
use super::tooltip::tooltip;
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, App, SharedString, Window};
use std::rc::Rc;

pub(crate) fn segmented_control<Choice: Copy + PartialEq + 'static>(
    theme: Theme,
    id: &'static str,
    choices: Vec<(Choice, SharedString, Option<SharedString>)>,
    selected: Choice,
    enabled: bool,
    on_select: impl Fn(&Choice, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_select = Rc::new(on_select);
    div()
        .w_full()
        .p(px(3.0))
        .flex()
        .gap(px(2.0))
        .rounded(px(10.0))
        .bg(theme.elevated)
        .when(!enabled, |element| element.opacity(0.5))
        .children(
            choices
                .into_iter()
                .enumerate()
                .map(|(index, (choice, label, explanation))| {
                    let on_select = on_select.clone();
                    let is_selected = choice == selected;
                    let element = div()
                        .id((id, index))
                        .flex_1()
                        .min_w_0()
                        .h(theme.control_size(28.0))
                        .px_2()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(7.0))
                        .text_size(theme.body_text_size())
                        .text_color(if is_selected {
                            theme.text_primary
                        } else {
                            theme.text_secondary
                        })
                        .when(is_selected, |element| {
                            element.bg(theme.selected_segment).shadow_sm()
                        })
                        .hover(move |style| style.text_color(theme.text_primary))
                        .child(div().min_w_0().truncate().child(label))
                        .when_some(explanation, |element, explanation| {
                            element.tooltip(tooltip(theme, explanation))
                        });
                    pressable(element, theme, enabled, move |_, window, cx| {
                        on_select(&choice, window, cx)
                    })
                }),
        )
        .into_any_element()
}
