use super::api_key_view::field_with_problem;
use super::provider_groups::ProviderGroup;
use super::ConnectionTestState;
use crate::application::LyricsTranscriberApp;
use crate::controls::{
    body_text, button_with_icon, caption_text, icon_button, pressable, segmented_control,
    separator, setting_row, settings_card, ButtonTone, IconButton,
};
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context, SharedString};
use lyrics_core::api_provider::{ApiKeyPersistenceMode, ApiProviderProfile};
use std::rc::Rc;

impl LyricsTranscriberApp {
    pub(crate) fn model_connection_settings(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let cards = ProviderGroup::ALL
            .into_iter()
            .map(|group| self.provider_card(theme, group, cx, Rc::new(|_, _, _| {})))
            .collect::<Vec<_>>();
        let card = settings_card(theme).child(div().flex().gap_2().pb_2().children(cards));
        let Some(profile) = self.settings.active_api_profile() else {
            return card.into_any_element();
        };
        let custom_address = profile.preset.has_custom_address();
        card.children(self.provider_kind_choice(theme, cx))
            .when(custom_address, |element| {
                element.child(setting_row(
                    theme,
                    Icon::Globe,
                    self.text("server-address"),
                    self.server_address_field(theme, cx),
                ))
            })
            .child(setting_row(
                theme,
                Icon::Key,
                self.text("api-key"),
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.api_key_field(theme, cx))
                    .children(self.api_key_page_button(theme, cx))
                    .into_any_element(),
            ))
            .child(setting_row(
                theme,
                Icon::Waveform,
                self.text("model"),
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(self.model_menu(theme, cx)))
                    .children(self.price_page_button(theme, cx))
                    .into_any_element(),
            ))
            .children(self.thinking_effort_control(theme, cx).map(|control| {
                setting_row(theme, Icon::Bubble, self.text("thinking-effort"), control)
            }))
            .child(separator(theme))
            .child(self.connection_test_row(theme, custom_address, cx))
            .when(
                custom_address || self.model_connection.advanced_details_open,
                |element| element.children(self.advanced_details(theme, profile, cx)),
            )
            .into_any_element()
    }

    fn connection_test_row(
        &self,
        theme: Theme,
        custom_address: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let ConnectionTestState::Failed(reason) = &self.model_connection.connection_test {
            return div()
                .flex()
                .flex_col()
                .gap_2()
                .child(self.connection_test_problem_notice(theme, reason, cx))
                .when(!custom_address, |element| {
                    element.child(div().flex().child(self.advanced_details_toggle(theme, cx)))
                })
                .into_any_element();
        }
        let testing = self.model_connection.connection_test == ConnectionTestState::Testing;
        div()
            .flex()
            .items_center()
            .gap_3()
            .when(!custom_address, |element| {
                element.child(self.advanced_details_toggle(theme, cx))
            })
            .child(div().flex_1())
            .children(self.connection_test_mark(theme))
            .child(button_with_icon(
                theme,
                "test-connection",
                Icon::Bolt,
                self.text("test-connection"),
                ButtonTone::Secondary,
                !testing && self.connection_can_be_tested(cx),
                cx.listener(|this, _, _, cx| this.start_connection_test(cx)),
            ))
            .into_any_element()
    }

    fn connection_test_mark(&self, theme: Theme) -> Option<AnyElement> {
        let size = theme.control_size(20.0);
        match &self.model_connection.connection_test {
            ConnectionTestState::Testing => {
                Some(turning_ring(size, theme.accent_text).into_any_element())
            }
            ConnectionTestState::Passed(duration) => Some(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(Icon::CheckCircle, size, theme.status_success))
                    .child(
                        body_text(
                            theme,
                            self.text_with(
                                "connection-works",
                                &[("seconds", &format!("{:.1}", duration.as_secs_f32()))],
                            ),
                        )
                        .text_color(theme.status_success),
                    )
                    .into_any_element(),
            ),
            ConnectionTestState::NotTested | ConnectionTestState::Failed(_) => None,
        }
    }

    fn advanced_details_toggle(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self.model_connection.advanced_details_open;
        button_with_icon(
            theme,
            "advanced-details",
            if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            },
            self.text("advanced-details"),
            ButtonTone::Ghost,
            true,
            cx.listener(|this, _, _, cx| {
                this.model_connection.advanced_details_open =
                    !this.model_connection.advanced_details_open;
                cx.notify();
            }),
        )
        .px_2()
        .into_any_element()
    }

    fn advanced_details(
        &self,
        theme: Theme,
        profile: &ApiProviderProfile,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let address_row = (!profile.preset.has_custom_address()).then(|| {
            setting_row(
                theme,
                Icon::Globe,
                self.text("server-address"),
                self.server_address_field(theme, cx),
            )
            .into_any_element()
        });
        let timeout_problem = self
            .typed_request_timeout(cx)
            .is_none()
            .then(|| self.text("request-timeout-invalid"));
        let timeout_row = setting_row(
            theme,
            Icon::Clock,
            self.text("request-timeout"),
            field_with_problem(
                theme,
                self.text_inputs.request_timeout.clone().into_any_element(),
                timeout_problem,
            ),
        )
        .into_any_element();
        let key_storage_row = setting_row(
            theme,
            Icon::Lock,
            self.text("api-key-storage"),
            segmented_control(
                theme,
                "api-key-storage",
                vec![
                    (
                        ApiKeyPersistenceMode::Encrypted,
                        self.text("api-key-storage-encrypted").into(),
                        None,
                    ),
                    (
                        ApiKeyPersistenceMode::SessionOnly,
                        self.text("api-key-storage-session").into(),
                        None,
                    ),
                ],
                profile.api_key_persistence,
                true,
                cx.listener(|this, persistence: &ApiKeyPersistenceMode, _, cx| {
                    this.change_api_key_storage(*persistence, cx)
                }),
            ),
        )
        .into_any_element();
        address_row
            .into_iter()
            .chain([
                timeout_row,
                key_storage_row,
                separator(theme).into_any_element(),
                self.provider_profile_list(theme, cx),
            ])
            .collect()
    }

    fn provider_profile_list(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let rows = self
            .settings
            .api_profiles
            .iter()
            .map(|profile| self.provider_profile_row(theme, profile, cx))
            .collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(rows)
            .into_any_element()
    }

    fn provider_profile_row(
        &self,
        theme: Theme,
        profile: &ApiProviderProfile,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let profile_id = profile.id;
        let selected = self.settings.active_api_profile_id == Some(profile_id);
        let row = div()
            .id(SharedString::from(format!("connection-{profile_id}")))
            .min_h(theme.control_size(40.0))
            .pl_3()
            .pr_1()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(8.0))
            .when(selected, |element| element.bg(theme.accent_subtle))
            .when(!selected, |element| {
                element.hover(move |style| style.bg(theme.elevated))
            })
            .child(icon(
                ProviderGroup::of(profile.preset).icon(),
                theme.control_size(18.0),
                if selected {
                    theme.accent_text
                } else {
                    theme.text_secondary
                },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(body_text(theme, self.provider_profile_name(profile)).flex_none())
                    .child(
                        caption_text(theme, profile.selected_model_id.clone())
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                    ),
            );
        pressable(
            row,
            theme,
            true,
            cx.listener(move |this, _, _, cx| this.use_provider_profile(profile_id, cx)),
        )
        .child(icon_button(
            theme,
            IconButton::new(
                format!("remove-connection-{profile_id}"),
                Icon::Bin,
                self.text("remove-connection"),
            ),
            cx.listener(move |this, _, _, cx| this.remove_provider_profile(profile_id, cx)),
        ))
        .into_any_element()
    }
}
