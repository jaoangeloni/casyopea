mod claude;
mod codex;
pub mod files;
mod frontmatter;
mod hooks;
mod library;
mod plugin;
mod servers;

use std::env;
use std::path::PathBuf;

use casyopea_sky::{Host, Setup};

use files::Files;

pub struct Reading {
    pub setup: Setup,
    pub unreadable: Vec<PathBuf>,
}

pub fn installed() -> Vec<Host> {
    Host::ALL
        .into_iter()
        .filter(|&host| home_of(host).is_dir())
        .collect()
}

pub fn read(host: Host) -> Reading {
    let files = Files::default();
    let home = home_of(host);
    let folder = env::current_dir().unwrap_or_default();
    let mut setup = match host {
        Host::Claude => claude::read(&files, home, &folder),
        Host::Codex => codex::read(&files, home, &folder),
    };
    setup.user = user_name();
    Reading {
        setup,
        unreadable: files.into_unreadable(),
    }
}

fn home_of(host: Host) -> PathBuf {
    let (variable, folder) = match host {
        Host::Claude => ("CLAUDE_CONFIG_DIR", ".claude"),
        Host::Codex => ("CODEX_HOME", ".codex"),
    };
    match setting(variable) {
        Some(home) => PathBuf::from(home),
        None => user_home().join(folder),
    }
}

pub fn user_home() -> PathBuf {
    env::home_dir().unwrap_or_default()
}

fn user_name() -> String {
    setting("USER")
        .or_else(|| setting("USERNAME"))
        .unwrap_or_else(|| "me".into())
}

pub fn setting(variable: &str) -> Option<String> {
    env::var(variable).ok().filter(|value| !value.is_empty())
}
