use crate::api_keys::ResolvedApiKey;
use crate::http::{blocking_client, endpoint_url, execute_with_retries, expect_success};
use anyhow::{Context, Result};
use lyrics_core::api_provider::{ApiProviderPreset, ApiProviderProfile, AudioModelDescriptor};
use lyrics_core::model_pricing::{ModelTokenPrices, UsdPerMillionTokens};
use lyrics_core::thinking_effort::{gemini_thinking_support, ModelThinkingSupport, ThinkingEffort};
use serde::Deserialize;
use serde_json::Value;

const OPENROUTER_BATCH_ONLY_SUFFIX: &str = ":batch";

pub fn discover_audio_models(
    profile: &ApiProviderProfile,
    api_key: Option<&ResolvedApiKey>,
) -> Result<Vec<AudioModelDescriptor>> {
    match profile.protocol {
        lyrics_core::api_provider::AudioApiProtocol::GoogleGeminiNative => {
            discover_gemini_models(profile, api_key)
        }
        lyrics_core::api_provider::AudioApiProtocol::OpenAiCompatibleChatAudio => {
            discover_openai_compatible_models(profile, api_key, false)
        }
        lyrics_core::api_provider::AudioApiProtocol::OpenAiCompatibleTranscription => {
            discover_openai_compatible_models(profile, api_key, true)
        }
    }
}

fn discover_gemini_models(
    profile: &ApiProviderProfile,
    api_key: Option<&ResolvedApiKey>,
) -> Result<Vec<AudioModelDescriptor>> {
    let client = blocking_client(30)?;
    let endpoint = endpoint_url(&profile.base_url, "models")?;
    let mut request = client.get(endpoint);
    if let Some(api_key) = api_key {
        request = request.header("x-goog-api-key", &api_key.secret);
    }
    let response = execute_with_retries(None, || request.try_clone().expect("retryable request"))?;
    let body = expect_success(response, "Gemini model discovery")?
        .json::<Value>()
        .context("failed to parse Gemini model discovery response")?;
    Ok(sorted_models(
        body.get("models")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|model| {
                model
                    .get("supportedGenerationMethods")
                    .and_then(Value::as_array)
                    .map(|methods| {
                        methods
                            .iter()
                            .any(|method| method.as_str() == Some("generateContent"))
                    })
                    .unwrap_or(false)
            })
            .filter_map(|model| {
                let full_name = model.get("name")?.as_str()?.to_string();
                let id = full_name
                    .strip_prefix("models/")
                    .unwrap_or(&full_name)
                    .to_string();
                if !is_audio_capable_gemini_model(&id) {
                    return None;
                }
                Some(AudioModelDescriptor {
                    model_id: id.clone(),
                    display_name: model
                        .get("displayName")
                        .and_then(Value::as_str)
                        .unwrap_or(&id)
                        .to_string(),
                    protocol: profile.protocol,
                    verified_audio_input: true,
                    supports_follow_up_refinement: true,
                    context_length: model.get("inputTokenLimit").and_then(Value::as_u64),
                    prices: ModelTokenPrices::default(),
                    thinking_support: gemini_thinking_support(&id),
                    is_latest_gemini: false,
                })
            })
            .collect(),
    ))
}

fn discover_openai_compatible_models(
    profile: &ApiProviderProfile,
    api_key: Option<&ResolvedApiKey>,
    transcription_only: bool,
) -> Result<Vec<AudioModelDescriptor>> {
    let custom_endpoint = matches!(
        profile.preset,
        ApiProviderPreset::CustomOpenAiChatAudio | ApiProviderPreset::CustomOpenAiTranscription
    );
    let client = blocking_client(30)?;
    let endpoint = endpoint_url(&profile.base_url, "models")?;
    let mut request = client.get(endpoint);
    if let Some(api_key) = api_key {
        request = request.bearer_auth(&api_key.secret);
    }
    let response = execute_with_retries(None, || request.try_clone().expect("retryable request"))?;
    let body = expect_success(response, "audio model discovery")?
        .json::<OpenAiModelList>()
        .context("failed to parse model discovery response")?;
    Ok(sorted_models(
        body.data
            .into_iter()
            .filter(|model| {
                profile.preset != ApiProviderPreset::OpenRouter
                    || !model.id.ends_with(OPENROUTER_BATCH_ONLY_SUFFIX)
            })
            .filter_map(|model| {
                let modalities_verify_audio = model
                    .architecture
                    .as_ref()
                    .map(|architecture| {
                        architecture
                            .input_modalities
                            .as_ref()
                            .map(|modalities| modalities.iter().any(|modality| modality == "audio"))
                            .unwrap_or_else(|| {
                                architecture.modality.as_deref().is_some_and(|modality| {
                                    modality.split("->").next().is_some_and(|inputs| {
                                        inputs.split('+').any(|input| input == "audio")
                                    })
                                })
                            })
                    })
                    .unwrap_or(false);
                let (audio_match, audio_verified) =
                    if matches!(profile.preset, ApiProviderPreset::OpenRouter) {
                        (modalities_verify_audio, true)
                    } else if transcription_only {
                        if custom_endpoint {
                            (is_transcription_model(&model.id), modalities_verify_audio)
                        } else {
                            (model.id.to_ascii_lowercase().contains("whisper"), true)
                        }
                    } else if custom_endpoint {
                        (
                            modalities_verify_audio || is_likely_custom_audio_chat_model(&model.id),
                            modalities_verify_audio,
                        )
                    } else {
                        (is_openai_audio_chat_model(&model.id), true)
                    };
                if !audio_match {
                    return None;
                }
                let is_openrouter = profile.preset == ApiProviderPreset::OpenRouter;
                Some(AudioModelDescriptor {
                    display_name: model.name.clone().unwrap_or_else(|| model.id.clone()),
                    model_id: model.id,
                    protocol: profile.protocol,
                    verified_audio_input: audio_verified,
                    supports_follow_up_refinement: !transcription_only,
                    context_length: model.context_length.map(|value| value as u64),
                    prices: model
                        .pricing
                        .as_ref()
                        .map(model_token_prices)
                        .unwrap_or_default(),
                    thinking_support: model
                        .reasoning
                        .as_ref()
                        .filter(|_| is_openrouter)
                        .and_then(openrouter_thinking_support),
                    is_latest_gemini: false,
                })
            })
            .collect(),
    ))
}

fn model_token_prices(pricing: &OpenAiPricing) -> ModelTokenPrices {
    let parse = |price: &Option<Value>| {
        price.as_ref().and_then(|price| match price {
            Value::String(text) => UsdPerMillionTokens::from_usd_per_token(text),
            Value::Number(number) => UsdPerMillionTokens::from_usd_per_token(&number.to_string()),
            _ => None,
        })
    };
    ModelTokenPrices {
        input: parse(&pricing.prompt),
        output: parse(&pricing.completion),
        audio_input: parse(&pricing.audio),
    }
}

fn openrouter_thinking_support(reasoning: &Value) -> Option<ModelThinkingSupport> {
    let listed_efforts = reasoning.get("supported_efforts")?;
    let mandatory = reasoning.get("mandatory").and_then(Value::as_bool) == Some(true);
    let supported_efforts = ThinkingEffort::ALL
        .iter()
        .copied()
        .filter(|effort| !(mandatory && *effort == ThinkingEffort::Off))
        .filter(|effort| {
            listed_efforts.is_null()
                || listed_efforts.as_array().is_some_and(|efforts| {
                    efforts
                        .iter()
                        .any(|listed| listed.as_str() == Some(effort.api_value()))
                })
        })
        .collect::<Vec<_>>();
    (!supported_efforts.is_empty()).then(|| ModelThinkingSupport {
        supported_efforts,
        default_effort: reasoning
            .get("default_effort")
            .and_then(Value::as_str)
            .and_then(ThinkingEffort::from_api_value),
    })
}

fn sorted_models(models: Vec<AudioModelDescriptor>) -> Vec<AudioModelDescriptor> {
    let latest_version = models
        .iter()
        .filter_map(|model| released_gemini_version(&model.model_id))
        .max();
    let mut models = models
        .into_iter()
        .map(|model| AudioModelDescriptor {
            is_latest_gemini: latest_version.is_some()
                && released_gemini_version(&model.model_id) == latest_version
                || is_unnumbered_gemini_release(&model.model_id),
            ..model
        })
        .collect::<Vec<_>>();
    models.sort_by_key(|model| {
        (
            !model.is_latest_gemini,
            model.display_name.to_ascii_lowercase(),
            model.model_id.clone(),
        )
    });
    models
}

fn gemini_name(model_id: &str) -> Option<&str> {
    model_id
        .strip_prefix("google/")
        .unwrap_or(model_id)
        .strip_prefix("gemini-")
}

fn released_gemini_version(model_id: &str) -> Option<(u32, u32)> {
    let name = gemini_name(model_id).filter(|name| !name.contains("preview"))?;
    let version = name.split('-').next()?;
    let (major, minor) = version.split_once('.').unwrap_or((version, "0"));
    Some((major.parse().ok()?, minor.parse().ok()?))
}

fn is_unnumbered_gemini_release(model_id: &str) -> bool {
    released_gemini_version(model_id).is_none()
        && gemini_name(model_id)
            .is_some_and(|name| gemini_thinking_support(&format!("gemini-{name}")).is_some())
}

#[derive(Deserialize)]
struct OpenAiModelList {
    data: Vec<OpenAiModel>,
}

#[derive(Deserialize)]
struct OpenAiModel {
    id: String,
    name: Option<String>,
    context_length: Option<usize>,
    architecture: Option<OpenAiArchitecture>,
    pricing: Option<OpenAiPricing>,
    reasoning: Option<Value>,
}

#[derive(Deserialize)]
struct OpenAiArchitecture {
    input_modalities: Option<Vec<String>>,
    modality: Option<String>,
}

#[derive(Deserialize)]
struct OpenAiPricing {
    prompt: Option<Value>,
    completion: Option<Value>,
    audio: Option<Value>,
}

fn is_audio_capable_gemini_model(model_id: &str) -> bool {
    if gemini_thinking_support(model_id).is_some() {
        return true;
    }
    let normalized = model_id.to_ascii_lowercase();
    if !normalized.starts_with("gemini-")
        || [
            "embedding",
            "imagen",
            "aqa",
            "tts",
            "native-audio",
            "live",
            "lyria",
            "veo",
            "image",
        ]
        .iter()
        .any(|excluded| normalized.contains(excluded))
    {
        return false;
    }
    if normalized.contains("exp") {
        return true;
    }
    let Some(version_text) = normalized
        .strip_prefix("gemini-")
        .and_then(|suffix| suffix.split('-').next())
    else {
        return false;
    };
    let mut version_parts = version_text.split('.');
    let major = version_parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    let minor = version_parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    major >= 2 || (major == 1 && minor >= 5)
}

fn is_likely_custom_audio_chat_model(model_id: &str) -> bool {
    let normalized = model_id.to_ascii_lowercase();
    normalized.contains("audio") || normalized.contains("omni")
}

fn is_openai_audio_chat_model(model_id: &str) -> bool {
    let normalized = model_id.to_ascii_lowercase();
    normalized.contains("audio-preview") || normalized.starts_with("gpt-audio")
}

fn is_transcription_model(model_id: &str) -> bool {
    let normalized = model_id.to_ascii_lowercase();
    normalized.contains("whisper") || normalized.contains("transcribe")
}
