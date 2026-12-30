use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::controls::{icon_button, segmented_control, IconButton};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context};

impl LyricsTranscriberApp {
    pub(crate) fn settings_screen(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let content = if self.active_screen == AppScreen::ModelsApi {
            self.models_api_view(theme, cx)
        } else {
            self.settings_view(theme, cx)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .min_h(theme.control_size(60.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border_subtle)
                    .child(div().w(theme.control_size(32.0)))
                    .child(div().w(theme.panel_size(360.0)).child(segmented_control(
                        theme,
                        "settings-section",
                        vec![
                            (AppScreen::ModelsApi, self.text("models-api").into(), None),
                            (AppScreen::Settings, self.text("settings").into(), None),
                        ],
                        self.active_screen,
                        true,
                        cx.listener(|this, screen: &AppScreen, _, cx| {
                            this.show_screen(*screen, cx)
                        }),
                    )))
                    .child(icon_button(
                        theme,
                        IconButton::new("close-settings", Icon::X, self.text("close"))
                            .shortcut("escape"),
                        cx.listener(|this, _, window, cx| {
                            this.show_screen(AppScreen::Main, cx);
                            this.focus_main_screen(window, cx);
                        }),
                    )),
            )
            .child(
                div().flex_1().min_h_0().flex().justify_center().child(
                    div()
                        .size_full()
                        .max_w(theme.panel_size(880.0))
                        .child(content),
                ),
            )
            .into_any_element()
    }
}
