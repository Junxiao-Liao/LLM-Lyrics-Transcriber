use crate::model_pricing::ModelTokenPrices;
use crate::thinking_effort::{gemini_thinking_support, ModelThinkingSupport, ThinkingEffort};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ApiProviderPreset {
    OpenRouter,
    GoogleGemini,
    OpenAiChatAudio,
    OpenAiTranscription,
    GroqTranscription,
    CustomOpenAiChatAudio,
    CustomOpenAiTranscription,
    CustomGemini,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioApiProtocol {
    OpenAiCompatibleChatAudio,
    GoogleGeminiNative,
    OpenAiCompatibleTranscription,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApiKeyPersistenceMode {
    Encrypted,
    SessionOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiProviderProfile {
    pub id: Uuid,
    pub display_name: String,
    pub preset: ApiProviderPreset,
    pub protocol: AudioApiProtocol,
    pub base_url: String,
    pub selected_model_id: String,
    #[serde(default = "default_request_timeout_seconds")]
    pub request_timeout_seconds: u64,
    #[serde(default = "default_api_key_persistence_mode")]
    pub api_key_persistence: ApiKeyPersistenceMode,
    #[serde(default)]
    pub thinking_effort: Option<ThinkingEffort>,
    #[serde(default)]
    pub discovered_thinking_support: Option<DiscoveredThinkingSupport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredThinkingSupport {
    pub model_id: String,
    pub thinking_support: ModelThinkingSupport,
}

fn default_request_timeout_seconds() -> u64 {
    180
}

fn default_api_key_persistence_mode() -> ApiKeyPersistenceMode {
    ApiKeyPersistenceMode::Encrypted
}

impl ApiProviderProfile {
    pub fn new(preset: ApiProviderPreset) -> Self {
        Self {
            id: Uuid::new_v4(),
            display_name: preset.label().to_string(),
            preset,
            protocol: preset.protocol(),
            base_url: preset.default_base_url().to_string(),
            selected_model_id: String::new(),
            request_timeout_seconds: 180,
            api_key_persistence: ApiKeyPersistenceMode::Encrypted,
            thinking_effort: None,
            discovered_thinking_support: None,
        }
    }

    pub fn has_endpoint(&self) -> bool {
        !self.base_url.trim().is_empty()
    }

    pub fn is_configured(&self) -> bool {
        self.has_endpoint() && !self.selected_model_id.trim().is_empty()
    }

    pub fn persists_api_keys(&self) -> bool {
        matches!(self.api_key_persistence, ApiKeyPersistenceMode::Encrypted)
    }

    pub fn selected_model_thinking_support(&self) -> Option<ModelThinkingSupport> {
        match self.protocol {
            AudioApiProtocol::GoogleGeminiNative => {
                gemini_thinking_support(&self.selected_model_id)
            }
            AudioApiProtocol::OpenAiCompatibleChatAudio
                if self.preset == ApiProviderPreset::OpenRouter =>
            {
                self.discovered_thinking_support
                    .as_ref()
                    .filter(|discovered| discovered.model_id == self.selected_model_id)
                    .map(|discovered| discovered.thinking_support.clone())
            }
            AudioApiProtocol::OpenAiCompatibleChatAudio
            | AudioApiProtocol::OpenAiCompatibleTranscription => None,
        }
    }

    pub fn effective_thinking_effort(&self) -> Option<ThinkingEffort> {
        let support = self.selected_model_thinking_support()?;
        self.thinking_effort
            .filter(|effort| support.supports(*effort))
    }

    pub fn remember_selected_model_thinking_support(&mut self, models: &[AudioModelDescriptor]) {
        if let Some(model) = models
            .iter()
            .find(|model| model.model_id == self.selected_model_id)
        {
            self.discovered_thinking_support =
                model
                    .thinking_support
                    .clone()
                    .map(|thinking_support| DiscoveredThinkingSupport {
                        model_id: model.model_id.clone(),
                        thinking_support,
                    });
        }
    }
}

impl ApiProviderPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::OpenRouter => "OpenRouter",
            Self::GoogleGemini => "Google Gemini",
            Self::OpenAiChatAudio => "OpenAI Audio Chat",
            Self::OpenAiTranscription => "OpenAI Transcription",
            Self::GroqTranscription => "Groq Whisper",
            Self::CustomOpenAiChatAudio => "Custom Chat Audio",
            Self::CustomOpenAiTranscription => "Custom Whisper",
            Self::CustomGemini => "Custom Gemini",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::OpenRouter => "https://openrouter.ai/api/v1",
            Self::GoogleGemini => "https://generativelanguage.googleapis.com/v1beta",
            Self::OpenAiChatAudio | Self::OpenAiTranscription => "https://api.openai.com/v1",
            Self::GroqTranscription => "https://api.groq.com/openai/v1",
            Self::CustomOpenAiChatAudio | Self::CustomOpenAiTranscription | Self::CustomGemini => {
                ""
            }
        }
    }

    pub fn api_key_page(self) -> Option<&'static str> {
        match self {
            Self::GoogleGemini => Some("https://aistudio.google.com/apikey"),
            Self::OpenRouter => Some("https://openrouter.ai/settings/keys"),
            Self::OpenAiChatAudio | Self::OpenAiTranscription => {
                Some("https://platform.openai.com/api-keys")
            }
            Self::GroqTranscription => Some("https://console.groq.com/keys"),
            Self::CustomOpenAiChatAudio | Self::CustomOpenAiTranscription | Self::CustomGemini => {
                None
            }
        }
    }

    pub fn price_page(self) -> Option<&'static str> {
        match self {
            Self::GoogleGemini => Some("https://ai.google.dev/gemini-api/docs/pricing"),
            Self::OpenAiChatAudio | Self::OpenAiTranscription => {
                Some("https://platform.openai.com/docs/pricing")
            }
            Self::GroqTranscription => Some("https://console.groq.com/docs/models"),
            Self::OpenRouter
            | Self::CustomOpenAiChatAudio
            | Self::CustomOpenAiTranscription
            | Self::CustomGemini => None,
        }
    }

    pub fn has_custom_address(self) -> bool {
        self.default_base_url().is_empty()
    }

    pub fn protocol(self) -> AudioApiProtocol {
        match self {
            Self::OpenRouter | Self::OpenAiChatAudio | Self::CustomOpenAiChatAudio => {
                AudioApiProtocol::OpenAiCompatibleChatAudio
            }
            Self::GoogleGemini | Self::CustomGemini => AudioApiProtocol::GoogleGeminiNative,
            Self::OpenAiTranscription
            | Self::GroqTranscription
            | Self::CustomOpenAiTranscription => AudioApiProtocol::OpenAiCompatibleTranscription,
        }
    }

    pub fn ordered() -> &'static [Self] {
        &[
            Self::GoogleGemini,
            Self::OpenRouter,
            Self::OpenAiChatAudio,
            Self::OpenAiTranscription,
            Self::GroqTranscription,
            Self::CustomOpenAiChatAudio,
            Self::CustomOpenAiTranscription,
            Self::CustomGemini,
        ]
    }

    pub fn supports_follow_up_refinement(self) -> bool {
        matches!(
            self.protocol(),
            AudioApiProtocol::OpenAiCompatibleChatAudio | AudioApiProtocol::GoogleGeminiNative
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioModelDescriptor {
    pub model_id: String,
    pub display_name: String,
    pub protocol: AudioApiProtocol,
    pub verified_audio_input: bool,
    pub supports_follow_up_refinement: bool,
    pub context_length: Option<u64>,
    pub prices: ModelTokenPrices,
    pub thinking_support: Option<ModelThinkingSupport>,
    pub is_latest_gemini: bool,
}
