use std::path::Path;

use crate::net::proxy::Proxy;
use crate::support::consts::app::GRANT_TOKENS;
use crate::support::error::{AppError, AppResult};
use crate::support::log::format::{clean_text, lg, ly, mask_key};

pub fn run(root: &Path) -> AppResult<()> {
    ly(&format!(
        "The project root was located at {}",
        root.display()
    ));

    let proxy = Proxy::parse("http://user:pass@203.0.113.1:1080")?;
    if !proxy.masked().contains("203*****1") {
        return Err(AppError::config("the proxy mask is not the canon shape"));
    }
    lg("The proxy parser masked a test address correctly");

    let key = mask_key("dahl_sk_live_0123456789abcdefghij");
    if key.contains("0123456789") || !key.contains("...") {
        return Err(AppError::config("the key mask leaked the middle"));
    }
    lg("The key mask kept the edges and hid the middle");

    let username = crate::hatch::fresh_username();
    if username.len() < 8 {
        return Err(AppError::config(
            "the username builder returned a short value",
        ));
    }
    lg("The username builder produced a fresh handle");

    let text = clean_text("Key Name #1", "none");
    if text.contains('#') {
        return Err(AppError::config("the text cleaner kept a banned symbol"));
    }
    lg("The text cleaner removed the banned symbols");

    let device = crate::hatch::jar::imprint::Device::fresh();
    if !device.agent.contains("Chrome/") {
        return Err(AppError::config("the device header is not a browser agent"));
    }
    lg("The device headers were built for this account");

    if GRANT_TOKENS != 100_000_000 {
        return Err(AppError::config("the grant is not one hundred million"));
    }
    lg("The grant is the full one hundred million tokens");

    Ok(())
}
