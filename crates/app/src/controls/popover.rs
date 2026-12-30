use super::button::pressable;
use crate::icons::{icon, Icon};
use crate::theme::Theme;
use gpui::{
    anchored, deferred, div, point, prelude::*, px, Anchor, AnyElement, App, BoxShadow, ClickEvent,
    Div, FocusHandle, MouseButton, SharedString, Stateful, Window,
};

pub(crate) fn popover(
    theme: Theme,
    focus_handle: &FocusHandle,
    anchor: Anchor,
    content: AnyElement,
    close: impl Fn(&(), &mut Window, &mut App) + 'static,
) -> AnyElement {
    deferred(
        anchored()
            .anchor(anchor)
            .snap_to_window_with_margin(px(8.0))
            .child(
                div()
                    .track_focus(focus_handle)
                    .occlude()
                    .my_1()
                    .p(px(6.0))
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(theme.border_default)
                    .bg(theme.panel)
                    .shadow(vec![BoxShadow {
                        color: theme.shadow.into(),
                        offset: point(px(0.0), px(8.0)),
                        blur_radius: px(28.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }])
                    .text_color(theme.text_primary)
                    .text_size(theme.body_text_size())
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_mouse_down_out(move |_, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                        close(&(), window, cx);
                    })
                    .child(content),
            ),
    )
    .with_priority(1)
    .into_any_element()
}

pub(crate) fn menu_row(
    theme: Theme,
    id: impl Into<SharedString>,
    leading_icon: Option<Icon>,
    label: impl Into<SharedString>,
    selected: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let element = div()
        .id(id.into())
        .min_h(theme.control_size(32.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap_3()
        .rounded(px(8.0))
        .whitespace_nowrap()
        .hover(move |style| style.bg(theme.elevated))
        .children(
            leading_icon.map(|name| icon(name, theme.control_size(16.0), theme.text_secondary)),
        )
        .child(div().flex_1().child(label.into()))
        .when(selected, |element| {
            element.child(icon(
                Icon::Check,
                theme.control_size(16.0),
                theme.accent_text,
            ))
        });
    pressable(element, theme, true, handler)
}
