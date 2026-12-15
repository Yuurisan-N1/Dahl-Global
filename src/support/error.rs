use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Config(String),
    #[error("{0}")]
    Network(String),
    #[error("{0}")]
    Api(String),
}

impl AppError {
    pub fn config(message: impl Into<String>) -> AppError {
        AppError::Config(message.into())
    }

    pub fn network(message: impl Into<String>) -> AppError {
        AppError::Network(message.into())
    }

    pub fn api(message: impl Into<String>) -> AppError {
        AppError::Api(message.into())
    }
}

impl AppError {
    pub fn limited(&self) -> bool {
        let text = self.to_string().to_ascii_lowercase();
        text.contains("rate limited") || text.contains("too many")
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> AppError {
        if err.is_timeout() {
            AppError::Network("the request timed out".to_string())
        } else if err.is_connect() {
            AppError::Network("the connection could not be established".to_string())
        } else if err.is_decode() {
            AppError::Network("the reply could not be read".to_string())
        } else {
            AppError::Network("the request failed".to_string())
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(_: serde_json::Error) -> AppError {
        AppError::Network("the reply could not be read".to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

pub fn refusal(message: &str) -> String {
    let text = message.to_ascii_lowercase();
    let known = if text.contains("browser_check_failed") || text.contains("invalid turnstile") {
        "the human check was refused"
    } else if text.contains("browser_required") {
        "the browser headers were missing"
    } else if text.contains("invalid fingerprint") {
        "the device fingerprint was refused"
    } else if text.contains("already taken") || text.contains("already exists") {
        "the username is already taken"
    } else if text.contains("rate limit") || text.contains("too many") {
        "the request was rate limited"
    } else if text.contains("not enough") || text.contains("insufficient") {
        "the balance is too thin for this allocation"
    } else if text.contains("unauthorized") || text.contains("not signed in") {
        "the session was refused"
    } else if text.contains("not found") {
        "the endpoint was not found"
    } else {
        "the endpoint refused the request"
    };
    known.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_refusal_is_written_for_a_human() {
        assert_eq!(
            refusal("{\"detail\":\"browser_check_failed\"}"),
            "the human check was refused"
        );
        assert_eq!(
            refusal("{\"detail\":\"browser_required\"}"),
            "the browser headers were missing"
        );
        assert_eq!(
            refusal("{\"detail\":\"invalid fingerprint\"}"),
            "the device fingerprint was refused"
        );
    }

    #[test]
    fn an_unknown_refusal_never_echoes_the_endpoint() {
        let text = refusal("SOMETHING_NEW from the gateway");
        assert_eq!(text, "the endpoint refused the request");
        assert!(!text.contains("SOMETHING_NEW"));
    }

    #[test]
    fn a_limited_sentence_is_recognised() {
        assert!(AppError::api("the signup was refused: the request was rate limited").limited());
        assert!(!AppError::api("the new key was not active").limited());
    }

    #[test]
    fn an_empty_refusal_still_reads() {
        assert_eq!(refusal("   "), "the endpoint refused the request");
    }
}
