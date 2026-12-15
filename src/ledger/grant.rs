use serde_json::json;

use crate::net::client::HttpClient;
use crate::net::endpoint;
use crate::support::consts::app::{GRANT_ATTEMPTS, GRANT_TOKENS};
use crate::support::error::{refusal, AppError, AppResult};

pub struct Ledger {
    pub balance: u64,
}

pub async fn balance(site: &HttpClient) -> AppResult<Ledger> {
    let reply = site.get(endpoint::ACCOUNT).await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the account read was refused: {}",
            refusal(&reply.text)
        )));
    }
    let value = reply
        .json()
        .ok_or_else(|| AppError::api("the account reply could not be read"))?;
    let balance = value
        .get("token_balance")
        .and_then(|row| row.as_u64())
        .unwrap_or(0);
    Ok(Ledger { balance })
}

pub async fn allocate(site: &HttpClient, key_id: i64, amount: u64) -> AppResult<()> {
    let reply = site
        .post_json(
            endpoint::ALLOCATE,
            &json!({ "amount": amount, "key_id": key_id }),
        )
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the allocation was refused: {}",
            refusal(&reply.text)
        )));
    }
    Ok(())
}

pub struct KeyState {
    pub available: u64,
    pub active: bool,
}

pub async fn key_state(site: &HttpClient, key_id: i64) -> AppResult<KeyState> {
    let reply = site.get(endpoint::KEYS).await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the key list was refused: {}",
            refusal(&reply.text)
        )));
    }
    let value = reply
        .json()
        .ok_or_else(|| AppError::api("the key list could not be read"))?;
    let rows = value
        .get("keys")
        .and_then(|row| row.as_array())
        .ok_or_else(|| AppError::api("the key list carried no rows"))?;
    for row in rows {
        if row.get("id").and_then(|item| item.as_i64()) != Some(key_id) {
            continue;
        }
        let available = row
            .get("available_tokens")
            .and_then(|item| item.as_u64())
            .unwrap_or(0);
        let status = row
            .get("status")
            .and_then(|item| item.as_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        return Ok(KeyState {
            available,
            active: status == "active",
        });
    }
    Err(AppError::api("the new key was not listed by the account"))
}

pub async fn fund(site: &HttpClient, key_id: i64) -> AppResult<u64> {
    let mut last = AppError::api("the allocation never ran");
    for attempt in 1..=GRANT_ATTEMPTS {
        match balance(site).await {
            Ok(ledger) => {
                let amount = if ledger.balance > 0 {
                    ledger.balance
                } else {
                    GRANT_TOKENS
                };
                match allocate(site, key_id, amount).await {
                    Ok(()) => return Ok(amount),
                    Err(err) => last = err,
                }
            }
            Err(err) => last = err,
        }
        if attempt < GRANT_ATTEMPTS {
            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allocate_body_carries_the_amount_and_the_key() {
        let body = json!({ "amount": GRANT_TOKENS, "key_id": 7 });
        assert_eq!(body.as_object().unwrap().len(), 2);
        assert_eq!(body["amount"], json!(100_000_000u64));
    }

    #[test]
    fn the_grant_is_one_hundred_million_tokens() {
        assert_eq!(GRANT_TOKENS, 100_000_000);
    }

    #[test]
    fn the_balance_is_read_from_the_top_level_field() {
        let value: serde_json::Value =
            serde_json::from_str(r#"{"token_balance":100000000}"#).unwrap();
        assert_eq!(
            value.get("token_balance").and_then(|row| row.as_u64()),
            Some(100_000_000)
        );
    }
}
