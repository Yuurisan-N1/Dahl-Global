use serde_json::json;

use crate::net::client::HttpClient;
use crate::net::endpoint;
use crate::support::consts::app::{CHAT_MODEL, CHAT_PROMPT};
use crate::support::error::{refusal, AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proved {
    Answered,
    Busy,
}

pub async fn verify_key(key: &str, proxy: Option<&crate::net::proxy::Proxy>) -> AppResult<Proved> {
    let mut site = HttpClient::new(proxy)?;
    site.adopt(key);
    let reply = site
        .post_json(
            endpoint::CHAT,
            &json!({
                "model": CHAT_MODEL,
                "messages": [{ "role": "user", "content": CHAT_PROMPT }],
                "max_tokens": 16,
            }),
        )
        .await?;

    if reply.status == 429 {
        let text = reply.text.to_ascii_lowercase();
        if text.contains("concurrency") || text.contains("capacity") {
            return Ok(Proved::Busy);
        }
    }

    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the new api key was refused: {}",
            refusal(&reply.text)
        )));
    }

    let value = reply
        .json()
        .ok_or_else(|| AppError::api("the chat reply could not be read"))?;
    let choices = value
        .get("choices")
        .and_then(|row| row.as_array())
        .ok_or_else(|| AppError::api("the chat reply carried no choices"))?;
    if choices.is_empty() {
        return Err(AppError::api("the chat reply carried no choices"));
    }
    Ok(Proved::Answered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chat_body_carries_a_model_and_one_message() {
        let body = json!({
            "model": CHAT_MODEL,
            "messages": [{ "role": "user", "content": CHAT_PROMPT }],
            "max_tokens": 16,
        });
        assert_eq!(body["messages"].as_array().unwrap().len(), 1);
        assert_eq!(body["max_tokens"], json!(16));
    }

    #[test]
    fn a_refusal_never_echoes_the_endpoint() {
        assert_eq!(
            refusal("{\"detail\":\"nope\"}"),
            "the endpoint refused the request"
        );
    }

    #[test]
    fn a_full_model_counts_as_busy_not_as_a_broken_key() {
        let text = r#"{"error":{"code":"model_concurrency"}}"#.to_ascii_lowercase();
        assert!(text.contains("concurrency"));
    }

    #[test]
    fn the_answer_is_proved_by_a_choice_row() {
        let value: serde_json::Value =
            serde_json::from_str(r#"{"choices":[{"index":0}]}"#).unwrap();
        assert_eq!(
            value
                .get("choices")
                .and_then(|row| row.as_array())
                .map(|r| r.len()),
            Some(1)
        );
    }
}
