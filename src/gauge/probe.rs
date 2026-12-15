use serde_json::json;

use crate::net::client::HttpClient;
use crate::net::endpoint;
use crate::support::consts::app::{
    CHAT_MODELS, CHAT_PAUSE_SECS, CHAT_PROMPT, CHAT_ROUNDS, CHAT_TOKENS,
};
use crate::support::error::{refusal, AppError, AppResult};

pub struct Proved {
    pub answer: String,
    pub model: String,
}

pub async fn verify_key(key: &str, proxy: Option<&crate::net::proxy::Proxy>) -> AppResult<Proved> {
    let mut site = HttpClient::new(proxy)?;
    site.adopt(key);

    let mut last = String::new();
    for round in 0..CHAT_ROUNDS {
        if round > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(CHAT_PAUSE_SECS)).await;
        }
        for model in CHAT_MODELS {
            let reply = site
                .post_json(
                    endpoint::CHAT,
                    &json!({
                        "model": model,
                        "messages": [{ "role": "user", "content": CHAT_PROMPT }],
                        "max_tokens": CHAT_TOKENS,
                    }),
                )
                .await?;

            if !reply.is_success() && busy(&reply.text) {
                last = format!("{} is full", model);
                continue;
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
            let answer = value
                .pointer("/choices/0/message/content")
                .and_then(|row| row.as_str())
                .or_else(|| {
                    value
                        .pointer("/choices/0/message/reasoning")
                        .and_then(|row| row.as_str())
                })
                .unwrap_or_default()
                .trim()
                .to_string();

            if answer.is_empty() {
                last = format!("{} sent an empty answer", model);
                continue;
            }

            return Ok(Proved {
                answer: first_line(&answer),
                model: model.to_string(),
            });
        }
    }

    Err(AppError::api(format!(
        "no model answered the api key: {}",
        last
    )))
}

fn busy(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    text.contains("concurrency") || text.contains("capacity") || text.contains("rate limit")
}

fn strip_reasoning(answer: &str) -> String {
    let mut kept = String::new();
    let mut rest = answer;
    while let Some(start) = rest.find("<think") {
        kept.push_str(&rest[..start]);
        let after = &rest[start..];
        let opened = match after.find('>') {
            Some(stop) => &after[stop + 1..],
            None => {
                rest = "";
                break;
            }
        };
        match opened.find("</think") {
            Some(close) => {
                let tail = &opened[close..];
                match tail.find('>') {
                    Some(stop) => rest = &tail[stop + 1..],
                    None => {
                        rest = "";
                        break;
                    }
                }
            }
            None => {
                rest = "";
                break;
            }
        }
    }
    kept.push_str(rest);
    kept
}

fn first_line(answer: &str) -> String {
    let plain = strip_reasoning(answer);
    let line = plain
        .lines()
        .map(|row| row.trim())
        .find(|row| !row.is_empty())
        .unwrap_or_default();
    let line = line.trim_matches(|mark: char| mark == '"' || mark == '\'' || mark == '`');
    let words: Vec<&str> = line.split_whitespace().take(4).collect();
    let short: String = words.join(" ").chars().take(32).collect();
    if short.trim().is_empty() {
        "an answer".to_string()
    } else {
        short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_in_the_list_carries_a_name() {
        assert!(CHAT_MODELS.iter().all(|model| model.contains('/')));
    }

    #[test]
    fn a_full_model_counts_as_busy() {
        assert!(busy("{\"code\":\"model_concurrency\"}"));
        assert!(busy("This model is at concurrency capacity"));
        assert!(busy(
            "{\"error\":{\"message\":\"all hosts are at capacity\"}}"
        ));
        assert!(!busy("{\"code\":\"invalid_api_key\"}"));
    }

    #[test]
    fn the_answer_is_cut_to_one_short_line() {
        assert_eq!(first_line("OK\nand more"), "OK");
        assert_eq!(first_line("\"PONG\""), "PONG");
        assert_eq!(first_line("   "), "an answer");
    }

    #[test]
    fn a_reasoning_block_is_dropped_before_the_answer() {
        assert_eq!(first_line("<think>we should answer</think>OK"), "OK");
        assert_eq!(first_line("<think>only thinking"), "an answer");
    }

    #[test]
    fn a_refusal_never_echoes_the_endpoint() {
        assert_eq!(
            refusal("{\"detail\":\"nope\"}"),
            "the endpoint refused the request"
        );
    }

    #[test]
    fn the_chat_body_carries_one_message_and_a_token_cap() {
        let body = json!({
            "model": CHAT_MODELS[0],
            "messages": [{ "role": "user", "content": CHAT_PROMPT }],
            "max_tokens": CHAT_TOKENS,
        });
        assert_eq!(body["messages"].as_array().unwrap().len(), 1);
        assert_eq!(body["max_tokens"], json!(CHAT_TOKENS));
    }
}
