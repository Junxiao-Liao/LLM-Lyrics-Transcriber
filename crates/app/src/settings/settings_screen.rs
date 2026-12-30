use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::controls::{icon_button, view_title, IconButton};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context};

const SETTINGS_WIDTH: f32 = 760.0;

impl LyricsTranscriberApp {
    pub(crate) fn settings_screen(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.settings_header(theme, cx))
            .child(
                div()
                    .id("settings-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .max_w(theme.panel_size(SETTINGS_WIDTH))
                            .mx_auto()
                            .p_6()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .children(self.available_update_card(theme, cx))
                            .child(self.model_connection_settings(theme, cx))
                            .child(self.general_settings(theme, cx))
                            .child(self.update_settings(theme, cx))
                            .child(self.storage_settings(theme, cx)),
                    ),
            )
            .into_any_element()
    }

    fn settings_header(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_none()
            .min_h(theme.control_size(60.0))
            .px_4()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(theme.border_subtle)
            .child(view_title(theme, self.text("settings")).flex_1().min_w_0())
            .child(icon_button(
                theme,
                IconButton::new("close-settings", Icon::X, self.text("close")).shortcut("escape"),
                cx.listener(|this, _, window, cx| {
                    this.show_screen(AppScreen::Main, cx);
                    this.focus_main_screen(window, cx);
                }),
            ))
            .into_any_element()
    }
}
