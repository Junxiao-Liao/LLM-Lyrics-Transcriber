use crate::theme::Theme;
use gpui::{
    div, point, prelude::*, px, AnyView, App, BoxShadow, Context, Render, SharedString, Window,
};

struct Tooltip {
    theme: Theme,
    text: SharedString,
    shortcut: Option<SharedString>,
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme;
        div().pt_2().pl_1().child(
            div()
                .max_w(theme.panel_size(320.0))
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.border_default)
                .bg(theme.elevated)
                .shadow(vec![BoxShadow {
                    color: theme.shadow.into(),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(16.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .flex()
                .items_center()
                .gap_3()
                .text_size(theme.small_text_size())
                .line_height(theme.small_text_size() * 1.45)
                .text_color(theme.text_primary)
                .child(div().min_w_0().child(self.text.clone()))
                .children(self.shortcut.clone().map(|shortcut| {
                    div()
                        .flex_none()
                        .text_color(theme.text_secondary)
                        .child(shortcut)
                })),
        )
    }
}

pub(crate) fn tooltip(
    theme: Theme,
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    build_tooltip(theme, text.into(), None)
}

pub(crate) fn tooltip_with_shortcut(
    theme: Theme,
    text: impl Into<SharedString>,
    keystrokes: &str,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    build_tooltip(theme, text.into(), Some(shortcut_label(keystrokes).into()))
}

fn build_tooltip(
    theme: Theme,
    text: SharedString,
    shortcut: Option<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |_, cx| {
        cx.new(|_| Tooltip {
            theme,
            text: text.clone(),
            shortcut: shortcut.clone(),
        })
        .into()
    }
}

fn shortcut_label(keystrokes: &str) -> String {
    let on_mac = cfg!(target_os = "macos");
    keystrokes
        .split('-')
        .map(|key| match key {
            "secondary" if on_mac => "⌘".to_string(),
            "secondary" => "Ctrl".to_string(),
            "shift" if on_mac => "⇧".to_string(),
            "shift" => "Shift".to_string(),
            "space" => "Space".to_string(),
            "comma" => ",".to_string(),
            "delete" => "Delete".to_string(),
            "escape" => "Esc".to_string(),
            "left" => "←".to_string(),
            "right" => "→".to_string(),
            "up" => "↑".to_string(),
            "down" => "↓".to_string(),
            other => other.to_uppercase(),
        })
        .collect::<Vec<_>>()
        .join(if on_mac { "" } else { "+" })
}
