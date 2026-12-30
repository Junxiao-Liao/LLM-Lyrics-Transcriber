use super::tooltip::{tooltip, tooltip_with_shortcut};
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{
    div, prelude::*, px, App, ClickEvent, CursorStyle, Div, MouseButton, SharedString, Stateful,
    Window,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonTone {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub(crate) fn pressable(
    element: Stateful<Div>,
    theme: Theme,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    element
        .cursor(if enabled {
            CursorStyle::PointingHand
        } else {
            CursorStyle::Arrow
        })
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .when(enabled, |element| {
            element
                .tab_index(0)
                .focus_visible(move |style| style.border_2().border_color(theme.border_focus))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    handler(event, window, cx);
                })
        })
}

pub(crate) fn button_with_handler(
    theme: Theme,
    label: impl Into<SharedString>,
    tone: ButtonTone,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    button_with_id(theme, label.clone(), label, tone, enabled, handler)
}

pub(crate) fn button_with_id(
    theme: Theme,
    id: SharedString,
    label: SharedString,
    tone: ButtonTone,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    button_frame(theme, id, tone, enabled, handler).child(label)
}

pub(crate) fn button_with_icon(
    theme: Theme,
    id: impl Into<SharedString>,
    icon_name: Icon,
    label: impl Into<SharedString>,
    tone: ButtonTone,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let color = button_colors(theme, tone, enabled).text;
    button_frame(theme, id.into(), tone, enabled, handler)
        .gap_2()
        .child(icon(icon_name, theme.control_size(16.0), color))
        .child(label.into())
}

struct ButtonColors {
    background: gpui::Rgba,
    hover_background: gpui::Rgba,
    border: gpui::Rgba,
    text: gpui::Rgba,
}

fn button_colors(theme: Theme, tone: ButtonTone, enabled: bool) -> ButtonColors {
    let transparent = with_alpha(theme.canvas, 0.0);
    if !enabled {
        return ButtonColors {
            background: if matches!(tone, ButtonTone::Ghost) {
                transparent
            } else {
                theme.elevated
            },
            hover_background: transparent,
            border: transparent,
            text: with_alpha(theme.text_secondary, 0.6),
        };
    }
    match tone {
        ButtonTone::Primary => ButtonColors {
            background: theme.accent_fill,
            hover_background: theme.accent_fill_hover,
            border: transparent,
            text: theme.accent_ink,
        },
        ButtonTone::Secondary => ButtonColors {
            background: transparent,
            hover_background: theme.elevated,
            border: theme.border_default,
            text: theme.text_primary,
        },
        ButtonTone::Ghost => ButtonColors {
            background: transparent,
            hover_background: theme.elevated,
            border: transparent,
            text: theme.text_primary,
        },
        ButtonTone::Danger => ButtonColors {
            background: transparent,
            hover_background: with_alpha(theme.status_error, 0.12),
            border: with_alpha(theme.status_error, 0.5),
            text: theme.status_error,
        },
    }
}

fn button_frame(
    theme: Theme,
    id: SharedString,
    tone: ButtonTone,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let colors = button_colors(theme, tone, enabled);
    let element = div()
        .id(id)
        .h(theme.control_size(34.0))
        .flex_none()
        .whitespace_nowrap()
        .px(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(9.0))
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_color(colors.text)
        .text_size(theme.body_text_size())
        .line_height(theme.body_text_size() * 1.4)
        .when(matches!(tone, ButtonTone::Primary), |element| {
            element.font_weight(gpui::FontWeight::SEMIBOLD)
        })
        .when(enabled, |element| {
            element.hover(move |style| style.bg(colors.hover_background))
        });
    pressable(element, theme, enabled, handler)
}

pub(crate) struct IconButton {
    pub id: SharedString,
    pub icon: Icon,
    pub tooltip: SharedString,
    pub shortcut: Option<&'static str>,
    pub enabled: bool,
    pub selected: bool,
}

impl IconButton {
    pub(crate) fn new(
        id: impl Into<SharedString>,
        icon: Icon,
        tooltip: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            tooltip: tooltip.into(),
            shortcut: None,
            enabled: true,
            selected: false,
        }
    }

    pub(crate) fn shortcut(self, shortcut: &'static str) -> Self {
        Self {
            shortcut: Some(shortcut),
            ..self
        }
    }

    pub(crate) fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    pub(crate) fn selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }
}

pub(crate) fn icon_button(
    theme: Theme,
    button: IconButton,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let color = match (button.enabled, button.selected) {
        (false, _) => with_alpha(theme.text_secondary, 0.4),
        (true, true) => theme.accent_text,
        (true, false) => theme.text_secondary,
    };
    let element = div()
        .id(button.id)
        .size(theme.control_size(32.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .when(button.selected, |element| element.bg(theme.accent_subtle))
        .when(button.enabled, |element| {
            element.hover(move |style| style.bg(theme.elevated))
        })
        .child(icon(button.icon, theme.control_size(18.0), color));
    let element = match button.shortcut {
        Some(shortcut) => element.tooltip(tooltip_with_shortcut(theme, button.tooltip, shortcut)),
        None => element.tooltip(tooltip(theme, button.tooltip)),
    };
    pressable(element, theme, button.enabled, handler)
}

pub(crate) fn chip_with_handler(
    theme: Theme,
    label: impl Into<SharedString>,
    selected: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    chip_with_id(
        theme,
        format!("chip-{label}").into(),
        label,
        selected,
        handler,
    )
}

pub(crate) fn chip_with_id(
    theme: Theme,
    id: SharedString,
    label: SharedString,
    selected: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let element = div()
        .id(id)
        .h(theme.control_size(30.0))
        .flex_none()
        .whitespace_nowrap()
        .px_3()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .border_1()
        .border_color(if selected {
            theme.accent_text
        } else {
            theme.border_default
        })
        .when(selected, |element| element.bg(theme.accent_subtle))
        .text_color(theme.text_primary)
        .text_size(theme.body_text_size())
        .hover(move |style| {
            style.bg(if selected {
                theme.accent_subtle
            } else {
                theme.elevated
            })
        })
        .child(label);
    pressable(element, theme, true, handler)
}
