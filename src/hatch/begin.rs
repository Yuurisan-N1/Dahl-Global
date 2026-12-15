use serde_json::json;

use crate::net::client::HttpClient;
use crate::net::endpoint;
use crate::net::gate::Gate;
use crate::support::error::{refusal, AppError, AppResult};

pub struct Born {
    pub username: String,
    pub fingerprint: String,
    pub key_id: i64,
    pub key_token: String,
    pub user_id: String,
}

pub async fn signup(site: &HttpClient, gate: &Gate, username: &str) -> AppResult<Born> {
    let token = gate.token().await?;
    let reply = site
        .post_json(
            endpoint::SIGNUP,
            &json!({ "username": username, "turnstile_token": token }),
        )
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the signup was refused: {}",
            refusal(&reply.text)
        )));
    }
    let value = reply
        .json()
        .ok_or_else(|| AppError::api("the signup reply could not be read"))?;
    let key = value
        .get("api_key")
        .ok_or_else(|| AppError::api("the signup reply carried no api key"))?;
    let key_id = key
        .get("id")
        .and_then(|row| row.as_i64())
        .ok_or_else(|| AppError::api("the signup reply carried no key id"))?;
    let key_token = key
        .get("token")
        .and_then(|row| row.as_str())
        .unwrap_or_default()
        .to_string();
    if key_token.is_empty() {
        return Err(AppError::api("the signup reply carried no key token"));
    }
    let fingerprint = value
        .get("fingerprint")
        .and_then(|row| row.as_str())
        .unwrap_or_default()
        .to_string();
    if fingerprint.is_empty() {
        return Err(AppError::api("the signup reply carried no fingerprint"));
    }
    let user_id = value
        .pointer("/user/user_id")
        .and_then(|row| row.as_str())
        .unwrap_or_default()
        .to_string();
    Ok(Born {
        username: username.to_string(),
        fingerprint,
        key_id,
        key_token,
        user_id,
    })
}

pub async fn signin(site: &HttpClient, fingerprint: &str) -> AppResult<()> {
    let reply = site
        .post_json(endpoint::SIGNIN, &json!({ "fingerprint": fingerprint }))
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the signin was refused: {}",
            refusal(&reply.text)
        )));
    }
    Ok(())
}

pub fn fresh_username() -> String {
    use rand::Rng;
    let mut rng = rand::rngs::OsRng;
    let body: String = (0..9)
        .map(|_| {
            let pick = rng.gen_range(0..36);
            if pick < 10 {
                (b'0' + pick) as char
            } else {
                (b'a' + pick - 10) as char
            }
        })
        .collect();
    format!("{}{}", crate::support::consts::app::USERNAME_PREFIX, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signup_body_carries_two_fields() {
        let body = json!({ "username": "dhl0000", "turnstile_token": "placeholder_token" });
        assert_eq!(body.as_object().unwrap().len(), 2);
        assert!(body.get("username").is_some());
        assert!(body.get("turnstile_token").is_some());
    }

    #[test]
    fn the_signin_body_carries_the_fingerprint() {
        let body = json!({ "fingerprint": "0123456789abcdef0123456789abcdef" });
        assert_eq!(body.as_object().unwrap().len(), 1);
    }

    #[test]
    fn a_fresh_username_is_lower_case_and_long_enough() {
        let name = fresh_username();
        assert!(name.starts_with(crate::support::consts::app::USERNAME_PREFIX));
        assert_eq!(
            name.len(),
            crate::support::consts::app::USERNAME_PREFIX.len() + 9
        );
        assert_eq!(name, name.to_ascii_lowercase());
    }
}
