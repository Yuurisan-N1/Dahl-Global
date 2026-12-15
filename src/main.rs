mod cli;
mod gauge;
mod hatch;
mod job;
mod ledger;
mod net;
mod support;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::support::banner::print_banner;
use crate::support::consts::app::CONFIG_FILE;
use crate::support::error::{AppError, AppResult};
use crate::support::log::format::{finish_status, lr};

#[tokio::main]
async fn main() -> ExitCode {
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        finish_status();
    });

    crate::support::log::init::arm();
    print_banner();
    let root = match project_root() {
        Ok(root) => root,
        Err(err) => {
            lr(&format!("The project root was not found: {}", err));
            return ExitCode::FAILURE;
        }
    };
    if !root.join(CONFIG_FILE).is_file() {
        lr(&format!("The setup file {} is missing here", CONFIG_FILE));
        return ExitCode::FAILURE;
    }
    match cli::dispatch::execute(&root).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            lr(&format!("The run stopped because {}", err));
            ExitCode::FAILURE
        }
    }
}

fn project_root() -> AppResult<PathBuf> {
    if let Ok(raw) = std::env::var("DAHL_ROOT") {
        let path = PathBuf::from(raw);
        if path.join(CONFIG_FILE).is_file() {
            return Ok(path);
        }
    }
    let cwd = std::env::current_dir()
        .map_err(|_| AppError::config("the working directory is not readable"))?;
    if cwd.join(CONFIG_FILE).is_file() {
        return Ok(cwd);
    }
    let here = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .ok_or_else(|| AppError::config("the binary path is not readable"))?;
    for candidate in [here.clone(), here.parent().unwrap_or(&here).to_path_buf()] {
        if candidate.join(CONFIG_FILE).is_file() {
            return Ok(candidate);
        }
    }
    Err(AppError::config("config.json was not found beside the bot"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_root_always_has_a_value() {
        let root = std::env::current_dir().unwrap();
        assert!(root.is_absolute());
    }

    #[test]
    fn the_setup_file_name_is_stable() {
        assert_eq!(CONFIG_FILE, "config.json");
    }
}
