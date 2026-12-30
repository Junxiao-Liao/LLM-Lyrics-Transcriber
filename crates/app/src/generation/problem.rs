use serde_json::Value;

const KEY_PROBLEM_SIGNS: [&str; 7] = [
    "api key",
    "api_key",
    "401",
    "403",
    "unauthorized",
    "unauthenticated",
    "permission_denied",
];

const CONNECTION_PROBLEM_SIGNS: [&str; 5] = [
    "error sending request",
    "http request failed",
    "connection refused",
    "dns error",
    "timed out",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureRemedy {
    CheckApiKey,
    CheckConnection,
    TryAgain,
}

impl FailureRemedy {
    pub(crate) fn for_message(message: &str) -> Self {
        let message = message.to_ascii_lowercase();
        let has_any = |signs: &[&str]| signs.iter().any(|sign| message.contains(sign));
        if has_any(&KEY_PROBLEM_SIGNS) {
            Self::CheckApiKey
        } else if has_any(&CONNECTION_PROBLEM_SIGNS) {
            Self::CheckConnection
        } else {
            Self::TryAgain
        }
    }
}

pub(crate) fn readable_failure_reason(reason: &str) -> String {
    let provider_message = reason.find('{').and_then(|start| {
        let body = serde_json::from_str::<Value>(&reason[start..]).ok()?;
        let error = body.get("error").unwrap_or(&body);
        error
            .get("message")
            .unwrap_or(error)
            .as_str()
            .map(|message| {
                format!(
                    "{}: {message}",
                    reason[..start].trim_end_matches([':', ' '])
                )
            })
    });
    provider_message.unwrap_or_else(|| reason.to_string())
}
