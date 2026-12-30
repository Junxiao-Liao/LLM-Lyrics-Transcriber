#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureRemedy {
    CheckApiKey,
    TryAgain,
}

impl FailureRemedy {
    pub(crate) fn for_message(message: &str) -> Self {
        let message = message.to_ascii_lowercase();
        let key_problem = [
            "api key",
            "api_key",
            "401",
            "403",
            "unauthorized",
            "unauthenticated",
            "permission_denied",
        ]
        .iter()
        .any(|sign| message.contains(sign));
        if key_problem {
            Self::CheckApiKey
        } else {
            Self::TryAgain
        }
    }
}
