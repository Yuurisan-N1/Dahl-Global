use crate::hatch::jar::imprint::Device;
use crate::hatch::jar::session::Session;
use crate::net::client::HttpClient;
use crate::net::proxy::Proxy;
use crate::support::cfg::loader::Setup;
use crate::support::consts::app::GRANT_TOKENS;
use crate::support::error::{AppError, AppResult};
use crate::support::log::format::{clean_text, lg, ly, mask_key};

pub async fn once(setup: &Setup, route: Option<&Proxy>, site: &HttpClient) -> AppResult<()> {
    if let Some(route) = route {
        ly(&format!("Using proxy {}", route.masked()));
    }

    let device = Device::fresh();
    let gate = crate::net::gate::Gate::open().await?;

    let username = crate::hatch::fresh_username();
    let born = crate::hatch::signup(site, &gate, &username).await?;
    lg(&format!(
        "The account {} was created and its key is ready",
        clean_text(&born.username, "dahl")
    ));

    crate::hatch::signin(site, &born.fingerprint).await?;
    lg(&format!(
        "Login session was established for the account {}",
        clean_text(&born.username, "dahl")
    ));

    let ledger = crate::ledger::fund(site, born.key_id).await?;
    lg(&format!(
        "The key {} received {} extra tokens",
        mask_key(&born.key_token),
        ledger
    ));

    let state = crate::ledger::key_state(site, born.key_id).await?;
    if !state.active || state.available == 0 {
        return Err(AppError::api(
            "the new key was not active with a funded balance",
        ));
    }

    match crate::gauge::verify_key(&born.key_token, route).await? {
        crate::gauge::Proved::Answered => lg("The new api key was accepted by the endpoint"),
        crate::gauge::Proved::Busy => {
            ly("The model is full right now so the key was proved by the account")
        }
    }

    crate::support::cfg::loader::append_key(&setup.apikey_path(), &born.key_token)?;

    let row = Session {
        username: born.username.clone(),
        fingerprint: born.fingerprint.clone(),
        key: born.key_token.clone(),
        key_id: born.key_id,
        user_id: born.user_id.clone(),
        created_at: chrono::Utc::now().timestamp(),
        device,
    };
    Session::append(&setup.session_path(), &row)?;

    lg(&format!(
        "The key {} was written to apikey.txt right away",
        mask_key(&born.key_token)
    ));

    if ledger != GRANT_TOKENS {
        ly(&format!(
            "The balance was {} instead of the full grant",
            ledger
        ));
    }

    Ok(())
}
