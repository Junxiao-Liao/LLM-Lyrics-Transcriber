use crate::icons::Icon;
use lyrics_core::api_provider::ApiProviderPreset;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProviderGroup {
    Gemini,
    OpenRouter,
    OpenAi,
    Groq,
    Custom,
}

impl ProviderGroup {
    pub(super) const ALL: [Self; 5] = [
        Self::Gemini,
        Self::OpenRouter,
        Self::OpenAi,
        Self::Groq,
        Self::Custom,
    ];

    pub(super) fn of(preset: ApiProviderPreset) -> Self {
        Self::ALL
            .into_iter()
            .find(|group| group.presets().contains(&preset))
            .unwrap_or(Self::Custom)
    }

    pub(super) fn presets(self) -> &'static [ApiProviderPreset] {
        match self {
            Self::Gemini => &[ApiProviderPreset::GoogleGemini],
            Self::OpenRouter => &[ApiProviderPreset::OpenRouter],
            Self::OpenAi => &[
                ApiProviderPreset::OpenAiChatAudio,
                ApiProviderPreset::OpenAiTranscription,
            ],
            Self::Groq => &[ApiProviderPreset::GroqTranscription],
            Self::Custom => &[
                ApiProviderPreset::CustomOpenAiChatAudio,
                ApiProviderPreset::CustomOpenAiTranscription,
                ApiProviderPreset::CustomGemini,
            ],
        }
    }

    pub(super) fn name_key(self) -> &'static str {
        match self {
            Self::Gemini => "provider-gemini",
            Self::OpenRouter => "provider-openrouter",
            Self::OpenAi => "provider-openai",
            Self::Groq => "provider-groq",
            Self::Custom => "provider-custom",
        }
    }

    pub(super) fn description_key(self) -> &'static str {
        match self {
            Self::Gemini => "provider-gemini-tooltip",
            Self::OpenRouter => "provider-openrouter-tooltip",
            Self::OpenAi => "provider-openai-tooltip",
            Self::Groq => "provider-groq-tooltip",
            Self::Custom => "provider-custom-tooltip",
        }
    }

    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Gemini => Icon::FourPointStar,
            Self::OpenRouter => Icon::Branches,
            Self::OpenAi => Icon::Hexagon,
            Self::Groq => Icon::Bolt,
            Self::Custom => Icon::Server,
        }
    }

    pub(super) fn is_recommended(self) -> bool {
        self == Self::Gemini
    }
}

pub(super) fn provider_kind_key(preset: ApiProviderPreset) -> &'static str {
    match preset {
        ApiProviderPreset::OpenAiChatAudio | ApiProviderPreset::CustomOpenAiChatAudio => {
            "provider-kind-chat"
        }
        ApiProviderPreset::OpenAiTranscription
        | ApiProviderPreset::GroqTranscription
        | ApiProviderPreset::CustomOpenAiTranscription => "provider-kind-whisper",
        ApiProviderPreset::GoogleGemini | ApiProviderPreset::CustomGemini => "provider-kind-gemini",
        ApiProviderPreset::OpenRouter => "provider-openrouter",
    }
}
