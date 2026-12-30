use super::LyricsTranscriberApp;
use crate::controls::text_input::{TextInput, TextInputAppearance};
use crate::theme::Theme;
use gpui::{App, AppContext, Context, Entity, WindowAppearance};
use lyrics_storage::app_settings::font_scale_multiplier;

pub(crate) struct ApplicationTextInputs {
    pub(crate) api_endpoint: Entity<TextInput>,
    pub(crate) api_key: Entity<TextInput>,
    pub(crate) model_id: Entity<TextInput>,
    pub(crate) model_filter: Entity<TextInput>,
    pub(crate) request_timeout: Entity<TextInput>,
    pub(crate) refinement_request: Entity<TextInput>,
    pub(crate) reference_lyrics: Entity<TextInput>,
    pub(crate) lyric_line: Entity<TextInput>,
    pub(crate) lyric_timestamp: Entity<TextInput>,
    pub(crate) timestamp_offset: Entity<TextInput>,
    pub(crate) output_file_name_pattern: Entity<TextInput>,
}

impl ApplicationTextInputs {
    pub(crate) fn new(cx: &mut App) -> Self {
        let single_line = |cx: &mut App| cx.new(|cx| TextInput::new(cx, "", ""));
        Self {
            api_endpoint: single_line(cx),
            api_key: cx.new(|cx| TextInput::new_masked(cx, "", "")),
            model_id: single_line(cx),
            model_filter: single_line(cx),
            request_timeout: single_line(cx),
            refinement_request: cx.new(|cx| TextInput::new_message(cx, "", "")),
            reference_lyrics: cx.new(|cx| TextInput::new_multiline(cx, "", "")),
            lyric_line: cx.new(|cx| {
                TextInput::new(cx, "", "").with_appearance(TextInputAppearance::LyricLine)
            }),
            lyric_timestamp: single_line(cx),
            timestamp_offset: single_line(cx),
            output_file_name_pattern: single_line(cx),
        }
    }

    pub(crate) fn all(&self) -> [&Entity<TextInput>; 11] {
        [
            &self.api_endpoint,
            &self.api_key,
            &self.model_id,
            &self.model_filter,
            &self.request_timeout,
            &self.refinement_request,
            &self.reference_lyrics,
            &self.lyric_line,
            &self.lyric_timestamp,
            &self.timestamp_offset,
            &self.output_file_name_pattern,
        ]
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn apply_input_placeholders(&mut self, cx: &mut Context<Self>) {
        let placeholders = [
            (&self.text_inputs.api_endpoint, "endpoint-placeholder"),
            (&self.text_inputs.api_key, "api-key-placeholder"),
            (&self.text_inputs.model_id, "model-id-placeholder"),
            (&self.text_inputs.model_filter, "search-models"),
            (
                &self.text_inputs.request_timeout,
                "request-timeout-placeholder",
            ),
            (&self.text_inputs.refinement_request, "refine-placeholder"),
            (
                &self.text_inputs.reference_lyrics,
                "reference-lyrics-placeholder",
            ),
            (
                &self.text_inputs.timestamp_offset,
                "timestamp-offset-placeholder",
            ),
            (
                &self.text_inputs.output_file_name_pattern,
                "output-file-name-pattern-placeholder",
            ),
        ];
        for (input, placeholder_key) in placeholders {
            let placeholder = self.text(placeholder_key);
            input.update(cx, |input, _| input.set_placeholder(placeholder));
        }
    }

    pub(crate) fn apply_input_theme(&mut self, cx: &mut Context<Self>) {
        self.apply_input_theme_for_appearance(cx.window_appearance(), cx);
    }

    pub(crate) fn apply_input_theme_for_appearance(
        &mut self,
        appearance: WindowAppearance,
        cx: &mut Context<Self>,
    ) {
        let theme = Theme {
            font_scale: font_scale_multiplier(self.settings.ui.font_scale_percent),
            ..Theme::resolve(self.settings.ui.theme, appearance)
        };
        for input in self.text_inputs.all() {
            input.update(cx, |input, _| input.set_theme(theme));
        }
    }
}
