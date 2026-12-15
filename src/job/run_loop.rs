use crate::hatch::jar::session::Session;
use crate::net::client::HttpClient;
use crate::support::banner::print_banner;
use crate::support::cfg::loader::Setup;
use crate::support::error::AppResult;
use crate::support::log::format::{clean_text, countdown, gap, lg, lr, ly, mask_key};

pub async fn run(setup: &Setup) -> AppResult<()> {
    let rows = Session::read_all(&setup.session_path())?;
    if rows.is_empty() {
        ly("No account was stored yet so nothing can be refreshed");
        ly("Run create with a count to mint the first account");
        return Ok(());
    }

    let mut round = 0usize;
    let mut slot = 0usize;

    loop {
        round += 1;
        ly(&format!("Starting automation cycle number {}", round));

        for (index, row) in rows.iter().enumerate() {
            if index > 0 {
                gap();
            }
            let route = setup.proxy_for(slot);
            slot += 1;
            match refresh(row, route).await {
                Ok(proved) => lg(&format!(
                    "The key {} answered {} on {}",
                    mask_key(&row.key),
                    clean_text(&proved.answer, "the endpoint"),
                    proved.model
                )),
                Err(err) => lr(&format!(
                    "The account {} stopped {}",
                    index + 1,
                    clean_text(&err.to_string(), "for an unknown reason")
                )),
            }
        }

        gap();
        countdown(setup.config.sleep_seconds(), "Next cycle starts in").await;
        print_banner();
    }
}

async fn refresh(
    row: &Session,
    route: Option<&crate::net::proxy::Proxy>,
) -> AppResult<crate::gauge::Proved> {
    if let Some(route) = route {
        ly(&format!("Using proxy {}", route.masked()));
    }

    let client = HttpClient::new(route)?;
    crate::hatch::signin(&client, &row.fingerprint).await?;

    let state = crate::ledger::key_state(&client, row.key_id).await?;
    if state.available == 0 {
        crate::ledger::fund(&client, row.key_id).await?;
    }

    crate::gauge::verify_key(&row.key, route).await
}
