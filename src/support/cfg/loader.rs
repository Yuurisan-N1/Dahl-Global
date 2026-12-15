use std::path::Path;

use crate::net::proxy::Proxy;
use crate::support::cfg::schema::Config;
use crate::support::consts::app::{APIKEY_FILE, CONFIG_FILE, PROXY_FILE, SESSION_FILE};
use crate::support::error::{AppError, AppResult};

pub struct Setup {
    pub root: std::path::PathBuf,
    pub config: Config,
    pub keys: Vec<String>,
    pub proxies: Vec<Proxy>,
}

impl Setup {
    pub fn proxy_for(&self, index: usize) -> Option<&Proxy> {
        if self.proxies.is_empty() {
            return None;
        }
        self.proxies.get(index % self.proxies.len())
    }

    pub fn apikey_path(&self) -> std::path::PathBuf {
        self.root.join(APIKEY_FILE)
    }

    pub fn session_path(&self) -> std::path::PathBuf {
        self.root.join(SESSION_FILE)
    }
}

pub fn load(root: &Path) -> AppResult<Setup> {
    let config = Config::load(&root.join(CONFIG_FILE))?;
    let keys = read_keys(&root.join(APIKEY_FILE))?;
    let proxies = read_proxies(&root.join(PROXY_FILE))?;

    Ok(Setup {
        root: root.to_path_buf(),
        config,
        keys,
        proxies,
    })
}

pub fn read_lines(path: &Path, label: &str) -> AppResult<Vec<String>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            return Err(AppError::config(format!(
                "{} could not be read: {}",
                label, err
            )));
        }
    };

    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !lines.iter().any(|known| known == trimmed) {
            lines.push(trimmed.to_string());
        }
    }
    Ok(lines)
}

pub fn read_keys(path: &Path) -> AppResult<Vec<String>> {
    read_lines(path, APIKEY_FILE)
}

pub fn append_key(path: &Path, key: &str) -> AppResult<()> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|err| AppError::config(format!("{} could not be opened: {}", APIKEY_FILE, err)))?;
    writeln!(file, "{}", key.trim())
        .map_err(|err| AppError::config(format!("{} could not be written: {}", APIKEY_FILE, err)))
}

pub fn read_proxies(path: &Path) -> AppResult<Vec<Proxy>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(AppError::config(format!(
                "{} could not be read: {}",
                PROXY_FILE, err
            )))
        }
    };

    let mut proxies: Vec<Proxy> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let proxy = Proxy::parse(trimmed).map_err(|err| {
            AppError::config(format!("{} line {}: {}", PROXY_FILE, index + 1, err))
        })?;
        proxies.push(proxy);
    }
    Ok(proxies)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dahl-loader-{}-{}", std::process::id(), name));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn a_missing_apikey_file_is_an_empty_list() {
        let dir = scratch("missing");
        let keys = read_keys(&dir.join("nothing.txt")).unwrap();
        assert!(keys.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn comments_and_repeats_are_dropped() {
        let dir = scratch("keys");
        let path = dir.join("apikey.txt");
        std::fs::write(
            &path,
            "# one key per line\notk_v1_us_a\n\notk_v1_us_b\notk_v1_us_a\n",
        )
        .unwrap();
        let keys = read_keys(&path).unwrap();
        assert_eq!(keys, vec!["otk_v1_us_a", "otk_v1_us_b"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_key_is_appended_on_its_own_line() {
        let dir = scratch("append");
        let path = dir.join("apikey.txt");
        std::fs::write(&path, "otk_v1_us_first\n").unwrap();
        append_key(&path, "otk_v1_us_second\n").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "otk_v1_us_first\notk_v1_us_second\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_proxy_file_means_direct() {
        let dir = scratch("proxies");
        let path = dir.join("proxy.txt");
        std::fs::write(&path, "# one proxy per line\n").unwrap();
        assert!(read_proxies(&path).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_proxy_is_paired_by_position() {
        let setup = Setup {
            root: std::path::PathBuf::from("."),
            config: Config::defaults(),
            keys: Vec::new(),
            proxies: vec![
                Proxy::parse("socks5://127.0.0.1:1080").unwrap(),
                Proxy::parse("socks5://127.0.0.1:1081").unwrap(),
            ],
        };
        assert_eq!(setup.proxy_for(0).map(|p| p.port), Some(1080));
        assert_eq!(setup.proxy_for(1).map(|p| p.port), Some(1081));
        assert_eq!(setup.proxy_for(2).map(|p| p.port), Some(1080));
    }
}
