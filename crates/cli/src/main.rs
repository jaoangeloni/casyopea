mod app;
mod args;
mod hints;
mod keys;
mod paint;
mod reading;
mod screen;
mod settings;
mod terminal;

use std::env;
use std::error::Error;
use std::io::{self, ErrorKind, Write, stdout};
use std::path::PathBuf;
use std::process::ExitCode;

use casyopea_sky::{Scene, Settings, printable};

use crate::app::App;
use crate::args::{Command, HELP};
use crate::paint::Painter;
use crate::reading::files::Files;
use crate::terminal::Termination;

const STILL_MOMENT: f32 = 2.0;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if is_closed_pipe(error.as_ref()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = env::args_os().skip(1);
    match args::parse(args.map(|arg| arg.to_string_lossy().into_owned()))? {
        Command::Help => write!(stdout(), "{HELP}")?,
        Command::Version => writeln!(stdout(), "casyopea {}", env!("CARGO_PKG_VERSION"))?,
        Command::Draw => draw()?,
    }
    Ok(())
}

fn draw() -> Result<(), Box<dyn Error>> {
    let hosts = reading::installed();
    let first = *hosts
        .first()
        .ok_or("Could not find Claude Code or Codex.")?;
    let files = Files::default();
    let mut settings = settings::load(&files);
    report(&files.into_unreadable());
    if !hosts.contains(&settings.host) {
        settings.host = first;
    }
    if !terminal::is_interactive() {
        return print_still(settings);
    }

    let termination = Termination::watch()?;
    let theme = terminal::detect_theme();
    let app = App::new(&hosts, settings)?;
    let unreadable = app.run(Painter::new(theme, settings.palette), &termination)?;
    report(&unreadable);
    Ok(())
}

fn print_still(settings: Settings) -> Result<(), Box<dyn Error>> {
    let reading = reading::read(settings.host);
    let scene = Scene::new(&reading.setup, settings.shapes, settings.detail);
    let grid = scene.frame(STILL_MOMENT);
    screen::print_plain(&mut stdout().lock(), &scene, &grid)?;
    report(&reading.unreadable);
    Ok(())
}

fn report(unreadable: &[PathBuf]) {
    for path in unreadable {
        eprintln!("Could not read {}", printable(&path.to_string_lossy()));
    }
}

fn is_closed_pipe(error: &(dyn Error + 'static)) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == ErrorKind::BrokenPipe)
}
