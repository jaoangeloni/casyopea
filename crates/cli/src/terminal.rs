use std::io::{self, IsTerminal, stdin, stdout};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use casyopea_sky::Theme;
use crossterm::cursor::{Hide, Show};
use crossterm::execute;
use crossterm::terminal::{DisableLineWrap, EnableLineWrap, disable_raw_mode, enable_raw_mode};
use terminal_colorsaurus::{QueryOptions, ThemeMode, theme_mode};

pub struct RawMode;

pub struct Termination(Arc<AtomicBool>);

impl Termination {
    pub fn watch() -> io::Result<Self> {
        let requested = Arc::new(AtomicBool::new(false));
        #[cfg(unix)]
        signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&requested))?;
        Ok(Self(requested))
    }

    pub fn was_requested(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

impl RawMode {
    pub fn enable() -> io::Result<Self> {
        enable_raw_mode()?;
        let guard = Self;
        execute!(stdout(), Hide, DisableLineWrap)?;
        Ok(guard)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = execute!(stdout(), Show, EnableLineWrap);
        let _ = disable_raw_mode();
    }
}

pub fn is_interactive() -> bool {
    stdin().is_terminal() && stdout().is_terminal()
}

pub fn detect_theme() -> Theme {
    match theme_mode(QueryOptions::default()) {
        Ok(ThemeMode::Light) => Theme::Light,
        Ok(ThemeMode::Dark) | Err(_) => Theme::Dark,
    }
}
