use super::ModelListState;
use crate::application::{LyricsTranscriberApp, OpenMenu};
use crate::controls::{body_text, caption_text, popover, pressable, tooltip};
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, Anchor, AnyElement, Context, SharedString};
use lyrics_core::api_provider::AudioModelDescriptor;
use lyrics_core::model_pricing::{format_usd_per_million_tokens, ModelTokenPrices};

const MENU_WIDTH: f32 = 480.0;
const MENU_LIST_HEIGHT: f32 = 320.0;

impl LyricsTranscriberApp {
    pub(super) fn model_menu(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let menu_open = self.open_menu == Some(OpenMenu::Model);
        let selected_id = self
            .settings
            .active_api_profile()
            .map(|profile| profile.selected_model_id.clone())
            .unwrap_or_default();
        let selected_model = self
            .model_connection
            .models
            .iter()
            .find(|model| model.model_id == selected_id);
        let label = match selected_model {
            Some(model) => model.display_name.clone(),
            None if selected_id.is_empty() => self.text("choose-model").to_string(),
            None => selected_id.clone(),
        };
        let price = selected_model.and_then(|model| self.model_price_summary(&model.prices));
        let trigger = pressable(
            div()
                .id("model-menu")
                .w_full()
                .min_h(theme.control_size(36.0))
                .px_3()
                .py(px(6.0))
                .flex()
                .items_center()
                .gap_3()
                .rounded(px(9.0))
                .border_1()
                .border_color(if menu_open {
                    theme.accent_text
                } else {
                    theme.border_default
                })
                .bg(theme.canvas)
                .hover(move |style| style.bg(theme.elevated))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            body_text(theme, label)
                                .truncate()
                                .when(selected_id.is_empty(), |element| {
                                    element.text_color(theme.text_secondary)
                                }),
                        )
                        .children(price.map(|price| caption_text(theme, price).truncate())),
                )
                .child(
                    if self.model_connection.model_list == ModelListState::Loading {
                        turning_ring(theme.control_size(16.0), theme.accent_text)
                    } else {
                        icon(
                            Icon::ChevronDown,
                            theme.control_size(16.0),
                            theme.text_secondary,
                        )
                    },
                ),
            theme,
            true,
            cx.listener(|this, _, window, cx| {
                this.commit_typed_api_key(cx);
                this.load_models_when_possible(cx);
                this.open_menu = Some(OpenMenu::Model);
                this.focus_model_search(window, cx);
                cx.notify();
            }),
        );
        div()
            .w_full()
            .child(trigger)
            .when(menu_open, |element| {
                element.child(div().size_0().child(popover(
                    theme,
                    Anchor::TopLeft,
                    self.model_menu_content(theme, cx),
                    cx.listener(|this, _, window, cx| {
                        this.open_menu = None;
                        this.focus_main_screen(window, cx);
                    }),
                )))
            })
            .into_any_element()
    }

    fn model_menu_content(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .w(theme.panel_size(MENU_WIDTH))
            .child(self.model_search_and_list(theme, MENU_LIST_HEIGHT, cx))
            .into_any_element()
    }

    pub(super) fn model_search_and_list(
        &self,
        theme: Theme,
        list_height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let models = self.searched_models(cx);
        let rows = models
            .iter()
            .map(|model| self.model_row(theme, model, cx))
            .collect::<Vec<_>>();
        let nothing_listed = rows.is_empty();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pl_2()
                    .child(icon(
                        Icon::Search,
                        theme.control_size(18.0),
                        theme.text_secondary,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(self.text_inputs.model_search.clone()),
                    ),
            )
            .child(
                div()
                    .id("model-list")
                    .max_h(theme.panel_size(list_height))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(rows)
                    .children(self.typed_model_row(theme, cx))
                    .when(nothing_listed, |element| {
                        element.children(self.model_list_state_view(theme, cx))
                    }),
            )
            .into_any_element()
    }

    fn model_list_state_view(&self, theme: Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        match &self.model_connection.model_list {
            ModelListState::Loading => Some(
                div()
                    .h(theme.control_size(96.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(turning_ring(theme.control_size(28.0), theme.accent_text))
                    .into_any_element(),
            ),
            ModelListState::Failed(reason) => {
                Some(self.model_list_problem_notice(theme, reason, cx))
            }
            ModelListState::Loaded if self.typed_unlisted_model_id(cx).is_none() => Some(
                caption_text(theme, self.text("no-matching-models"))
                    .p_3()
                    .into_any_element(),
            ),
            ModelListState::NotLoaded if self.typed_unlisted_model_id(cx).is_none() => Some(
                caption_text(theme, self.text("add-api-key-first"))
                    .p_3()
                    .into_any_element(),
            ),
            _ => None,
        }
    }

    fn typed_model_row(&self, theme: Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let model_id = self.typed_unlisted_model_id(cx)?;
        let label = self.text_with("use-typed-model", &[("model", &model_id)]);
        Some(
            pressable(
                model_row_frame(theme, "use-typed-model".into(), false)
                    .child(icon(
                        Icon::ArrowRight,
                        theme.control_size(16.0),
                        theme.text_secondary,
                    ))
                    .child(body_text(theme, label).flex_1().min_w_0().truncate()),
                theme,
                true,
                cx.listener(move |this, _, window, cx| {
                    this.choose_model_and_continue(&model_id, window, cx)
                }),
            )
            .into_any_element(),
        )
    }

    fn model_row(
        &self,
        theme: Theme,
        model: &AudioModelDescriptor,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let model_id = model.model_id.clone();
        let selected = self
            .settings
            .active_api_profile()
            .is_some_and(|profile| profile.selected_model_id == model.model_id);
        let details = [
            self.model_price_summary(&model.prices),
            model.context_length.map(|tokens| {
                self.text_with("context-length", &[("size", &short_token_count(tokens))])
            }),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("  ·  ");
        let row = model_row_frame(theme, format!("model-{model_id}").into(), selected)
            .child(div().flex_none().w(theme.control_size(16.0)).when(
                model.is_latest_gemini,
                |element| {
                    element.child(icon(
                        Icon::Star,
                        theme.control_size(16.0),
                        theme.accent_text,
                    ))
                },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(body_text(theme, model.display_name.clone()).truncate())
                    .when(!details.is_empty(), |element| {
                        element.child(caption_text(theme, details).truncate())
                    }),
            )
            .when(!model.verified_audio_input, |element| {
                element.child(
                    div()
                        .id(SharedString::from(format!("unverified-{model_id}")))
                        .tooltip(tooltip(theme, self.text("audio-input-unverified")))
                        .child(icon(
                            Icon::Warning,
                            theme.control_size(18.0),
                            theme.status_warning,
                        )),
                )
            })
            .when(selected, |element| {
                element.child(icon(
                    Icon::Check,
                    theme.control_size(18.0),
                    theme.accent_text,
                ))
            });
        pressable(
            row,
            theme,
            true,
            cx.listener(move |this, _, window, cx| {
                this.choose_model_and_continue(&model_id, window, cx)
            }),
        )
        .into_any_element()
    }

    fn model_price_summary(&self, prices: &ModelTokenPrices) -> Option<String> {
        if prices.is_free() {
            return Some(self.text("model-price-free").to_string());
        }
        let known_prices = [
            (prices.input, "model-price-input"),
            (prices.output, "model-price-output"),
            (prices.audio_input, "model-price-audio-input"),
        ]
        .into_iter()
        .filter_map(|(price, label_key)| {
            price.map(|price| {
                self.text_with(
                    label_key,
                    &[("price", &format_usd_per_million_tokens(price))],
                )
            })
        })
        .collect::<Vec<_>>()
        .join(" / ");
        (!known_prices.is_empty()).then(|| {
            self.text_with(
                "model-price-per-million-tokens",
                &[("prices", &known_prices)],
            )
        })
    }
}

fn model_row_frame(theme: Theme, id: SharedString, selected: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .min_h(theme.control_size(40.0))
        .px(px(10.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .gap_3()
        .rounded(px(8.0))
        .when(selected, |element| element.bg(theme.accent_subtle))
        .when(!selected, |element| {
            element.hover(move |style| style.bg(theme.elevated))
        })
}

fn short_token_count(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        format!("{}M", tokens / 1_000_000)
    } else if tokens >= 1_000 {
        format!("{}K", tokens / 1_000)
    } else {
        tokens.to_string()
    }
}
