use crate::support::consts::net::{BASE_URL, SITE_ORIGIN};
use crate::support::error::{AppError, AppResult};

pub async fn boot(proxy: Option<&crate::net::proxy::Proxy>) -> AppResult<()> {
    if !BASE_URL.starts_with("https://") {
        return Err(AppError::config("the base url is not secure"));
    }
    if !SITE_ORIGIN.starts_with("https://") {
        return Err(AppError::config("the site origin is not secure"));
    }
    let site = crate::net::client::HttpClient::new(proxy)?;
    let reply = site.get(crate::net::endpoint::MODELS).await?;
    if reply.status != 200 {
        return Err(AppError::network("the host did not answer the model list"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_url_is_the_working_host() {
        assert_eq!(BASE_URL, "https://inference.dahl.global");
    }

    #[test]
    fn the_pages_share_one_origin() {
        assert_eq!(BASE_URL, SITE_ORIGIN.trim_end_matches('/'));
    }
}
