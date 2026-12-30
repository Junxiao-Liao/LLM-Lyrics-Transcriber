use super::provider_profiles::ServerAddressProblem;
use super::ActiveApiKey;
use crate::application::LyricsTranscriberApp;
use crate::controls::{button_with_icon, icon_button, tooltip, ButtonTone, IconButton};
use crate::icons::{icon, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context, Rgba};
use lyrics_runtime::api_keys::ApiKeySource;

impl LyricsTranscriberApp {
    pub(super) fn api_key_field(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let typed = self.typed_api_key(cx).is_some();
        let masked = self.text_inputs.api_key.read(cx).is_masked();
        let removable = self
            .model_connection
            .active_api_key
            .as_ref()
            .is_some_and(|key| !key.comes_from_environment());
        div()
            .w_full()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.text_inputs.api_key.clone()),
            )
            .when(typed, |element| {
                element.child(icon_button(
                    theme,
                    if masked {
                        IconButton::new("show-api-key", Icon::Eye, self.text("show-api-key"))
                    } else {
                        IconButton::new("hide-api-key", Icon::EyeOff, self.text("hide-api-key"))
                    },
                    cx.listener(move |this, _, _, cx| {
                        this.text_inputs
                            .api_key
                            .update(cx, |input, _| input.set_mask_display(!masked));
                        cx.notify();
                    }),
                ))
            })
            .when(!typed, |element| {
                element.children(self.api_key_state_mark(theme))
            })
            .when(!typed && removable, |element| {
                element.child(icon_button(
                    theme,
                    IconButton::new("remove-api-key", Icon::Bin, self.text("remove-api-key")),
                    cx.listener(|this, _, _, cx| this.remove_active_api_key(cx)),
                ))
            })
            .into_any_element()
    }

    fn api_key_state_mark(&self, theme: Theme) -> Option<AnyElement> {
        let key = self.model_connection.active_api_key.as_ref()?;
        let (state_icon, color, explanation) = api_key_state(theme, key);
        Some(
            div()
                .id("api-key-state")
                .size(theme.control_size(32.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .tooltip(tooltip(theme, self.text(explanation)))
                .child(icon(state_icon, theme.control_size(18.0), color))
                .into_any_element(),
        )
    }

    pub(super) fn api_key_page_button(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let page = self.settings.active_api_profile()?.preset.api_key_page()?;
        Some(self.web_page_button(
            theme,
            "open-api-key-page",
            self.text("get-api-key"),
            page,
            cx,
        ))
    }

    pub(super) fn price_page_button(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let page = self.settings.active_api_profile()?.preset.price_page()?;
        Some(self.web_page_button(
            theme,
            "open-price-page",
            self.text("model-prices"),
            page,
            cx,
        ))
    }

    fn web_page_button(
        &self,
        theme: Theme,
        id: &'static str,
        label: &'static str,
        page: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        button_with_icon(
            theme,
            id,
            Icon::ExternalLink,
            label,
            ButtonTone::Secondary,
            true,
            cx.listener(move |this, _, _, cx| this.open_web_page(page, cx)),
        )
        .tooltip(tooltip(theme, page))
        .into_any_element()
    }

    pub(super) fn server_address_field(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let problem_key = self
            .server_address_problem(cx)
            .map(|problem| match problem {
                ServerAddressProblem::NotAnAddress => "server-address-invalid",
                ServerAddressProblem::NotEncrypted => "server-address-not-encrypted",
            });
        field_with_problem(
            theme,
            self.text_inputs.server_address.clone().into_any_element(),
            problem_key.map(|key| self.text(key)),
        )
    }
}

pub(super) fn field_with_problem(
    theme: Theme,
    field: AnyElement,
    problem: Option<&'static str>,
) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_1()
        .child(field)
        .children(problem.map(|problem| {
            div()
                .text_size(theme.small_text_size())
                .line_height(theme.small_text_size() * 1.45)
                .text_color(theme.status_error)
                .child(problem)
        }))
        .into_any_element()
}

fn api_key_state(theme: Theme, key: &ActiveApiKey) -> (Icon, Rgba, &'static str) {
    match key.source {
        ApiKeySource::OsKeychain => (
            Icon::Lock,
            theme.status_success,
            "api-key-in-system-keychain",
        ),
        ApiKeySource::EncryptedLocalVault => (
            Icon::Lock,
            theme.status_success,
            "api-key-in-encrypted-file",
        ),
        ApiKeySource::SessionMemory => (
            Icon::Clock,
            theme.status_warning,
            "api-key-until-app-closes",
        ),
        ApiKeySource::EnvironmentVariable(_) => {
            (Icon::Check, theme.status_success, "api-key-from-system")
        }
    }
}
