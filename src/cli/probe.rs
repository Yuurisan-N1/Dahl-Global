use crate::support::cfg::loader::Setup;
use crate::support::error::{AppError, AppResult};
use crate::support::log::format::{lg, ly};

pub async fn run(setup: &Setup) -> AppResult<()> {
    let proxy = setup.proxy_for(0);
    if let Some(proxy) = proxy {
        ly(&format!("Using proxy {}", proxy.masked()));
    }

    crate::gauge::boot::boot(proxy).await?;
    lg("The public model list answered with two hundred");

    let signup_config = crate::net::client::HttpClient::new(proxy)?
        .get(crate::net::endpoint::SIGNUP_CONFIG)
        .await?;
    if !signup_config.is_success() {
        return Err(AppError::network("the signup config was not readable"));
    }
    let value = signup_config
        .json()
        .ok_or_else(|| AppError::network("the signup config was not understood"))?;
    let required = value
        .get("turnstile_required")
        .and_then(|row| row.as_bool())
        .unwrap_or(false);
    let sitekey = value
        .get("turnstile_site_key")
        .and_then(|row| row.as_str())
        .unwrap_or_default();
    if !required || sitekey.is_empty() {
        ly("The signup gate does not ask for a human check right now");
    } else {
        lg("The signup gate asks for a human check and a site key");
    }

    if let Some(key) = setup.keys.first() {
        crate::gauge::verify_key(key, proxy).await?;
        lg("The stored api key was accepted by the endpoint");
    } else {
        ly("No api key is stored yet so only the public paths were probed");
    }

    Ok(())
}
