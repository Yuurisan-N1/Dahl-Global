use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hatch::jar::imprint::Device;
use crate::support::consts::app::SESSION_FILE;
use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub username: String,
    pub fingerprint: String,
    #[serde(rename = "api_key")]
    pub key: String,
    pub key_id: i64,
    pub user_id: String,
    #[serde(deserialize_with = "read_time")]
    pub created_at: i64,
    pub device: Device,
}

impl Session {
    pub fn read_all(path: &Path) -> AppResult<Vec<Session>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => {
                return Err(AppError::config(format!(
                    "{} could not be read: {}",
                    SESSION_FILE, err
                )))
            }
        };
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<Session> = serde_json::from_str(&text).map_err(|err| {
            AppError::config(format!("{} is not a row list: {}", SESSION_FILE, err))
        })?;
        Ok(rows)
    }

    pub fn append(path: &Path, row: &Session) -> AppResult<()> {
        let mut rows = Session::read_all(path)?;
        rows.retain(|known| known.username != row.username);
        rows.push(row.clone());
        Session::write_all(path, &rows)
    }

    pub fn write_all(path: &Path, rows: &[Session]) -> AppResult<()> {
        let text = serde_json::to_string_pretty(rows)
            .map_err(|_| AppError::config("the session rows could not be written"))?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .map_err(|err| {
                AppError::config(format!("{} could not be opened: {}", SESSION_FILE, err))
            })?;
        use std::io::Write;
        file.write_all(text.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|err| {
                AppError::config(format!("{} could not be written: {}", SESSION_FILE, err))
            })
    }
}

fn read_time<'de, D>(input: D) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    let raw = serde_json::Value::deserialize(input).map_err(D::Error::custom)?;
    if let Some(number) = raw.as_i64() {
        return Ok(number);
    }
    if let Some(text) = raw.as_str() {
        if let Ok(number) = text.trim().parse::<i64>() {
            return Ok(number);
        }
        if let Ok(stamp) = chrono::NaiveDateTime::parse_from_str(text.trim(), "%d %m %Y %H:%M:%S") {
            return Ok(stamp.and_utc().timestamp());
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dahl-jar-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        dir.join(SESSION_FILE)
    }

    fn row(username: &str, secret: &str) -> Session {
        Session {
            username: username.to_string(),
            fingerprint: "0123456789abcdef0123456789abcdef".to_string(),
            key: secret.to_string(),
            key_id: 7,
            user_id: "user-placeholder".to_string(),
            created_at: 1_700_000_000,
            device: Device::plain(),
        }
    }

    #[test]
    fn an_old_row_with_a_written_date_is_still_read() {
        let path = scratch("legacy");
        std::fs::write(
            &path,
            r#"[{"username":"dhl0001","fingerprint":"0123456789abcdef0123456789abcdef","api_key":"dahl-one","key_id":7,"user_id":"user-placeholder","created_at":"14 12 2026 20:04:01","device":{"agent":"Mozilla/5.0","brands":"Chromium","platform":"Windows","language":"en-US","mobile":"?0"}}]"#,
        )
        .unwrap();
        let rows = Session::read_all(&path).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].created_at > 1_700_000_000);
    }

    #[test]
    fn a_missing_file_reads_as_no_rows() {
        assert!(Session::read_all(&scratch("missing")).unwrap().is_empty());
    }

    #[test]
    fn the_same_username_is_replaced_not_repeated() {
        let path = scratch("replace");
        Session::append(&path, &row("dhl0001", "dahl-one")).unwrap();
        Session::append(&path, &row("dhl0001", "dahl-two")).unwrap();
        let rows = Session::read_all(&path).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].key, "dahl-two");
        assert_eq!(rows[0].device.platform, "\"Windows\"");
    }

    #[test]
    fn a_second_account_is_added_beside_the_first() {
        let path = scratch("beside");
        Session::append(&path, &row("dhl0001", "dahl-one")).unwrap();
        Session::append(&path, &row("dhl0002", "dahl-two")).unwrap();
        assert_eq!(Session::read_all(&path).unwrap().len(), 2);
    }

    #[test]
    fn the_row_carries_the_api_key_field_name() {
        let path = scratch("field");
        Session::append(&path, &row("dhl0005", "dahl-five")).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"api_key\""));
        assert!(!text.contains("\"key\": \"dahl-five\""));
    }
}
