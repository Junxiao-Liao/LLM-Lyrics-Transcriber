use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThinkingEffort {
    Off,
    Minimal,
    Low,
    Medium,
    High,
    ExtraHigh,
    Maximum,
}

impl ThinkingEffort {
    pub const ALL: &'static [Self] = &[
        Self::Off,
        Self::Minimal,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::ExtraHigh,
        Self::Maximum,
    ];

    pub fn api_value(self) -> &'static str {
        match self {
            Self::Off => "none",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::ExtraHigh => "xhigh",
            Self::Maximum => "max",
        }
    }

    pub fn from_api_value(value: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|effort| effort.api_value() == value)
    }

    pub fn localization_key(self) -> &'static str {
        match self {
            Self::Off => "thinking-effort-off",
            Self::Minimal => "thinking-effort-minimal",
            Self::Low => "thinking-effort-low",
            Self::Medium => "thinking-effort-medium",
            Self::High => "thinking-effort-high",
            Self::ExtraHigh => "thinking-effort-extra-high",
            Self::Maximum => "thinking-effort-maximum",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelThinkingSupport {
    pub supported_efforts: Vec<ThinkingEffort>,
    pub default_effort: Option<ThinkingEffort>,
}

impl ModelThinkingSupport {
    pub fn supports(&self, effort: ThinkingEffort) -> bool {
        self.supported_efforts.contains(&effort)
    }
}

pub fn gemini_thinking_support(model_id: &str) -> Option<ModelThinkingSupport> {
    use ThinkingEffort::{ExtraHigh, High, Low, Medium, Minimal};
    let (supported_efforts, default_effort) = match model_id {
        "gemini-4-carbon" | "gemini-3.8-flash" => (vec![Low, Medium, High], Medium),
        "gemini-4-neon" | "gemini-4-hydrogen" => (vec![Low, Medium, High, ExtraHigh], High),
        "gemini-helium" => (vec![Minimal, Low, Medium, High, ExtraHigh], High),
        _ => return None,
    };
    Some(ModelThinkingSupport {
        supported_efforts,
        default_effort: Some(default_effort),
    })
}
