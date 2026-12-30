pub const HELP: &str = "\
casyopea: your Claude Code or Codex setup as a solar system

Usage: casyopea [options]

  -h, --help          show this help
  -V, --version       show the version

While it runs, the keys are listed on the screen.
Press C to choose the agent, the detail, the colors and the shapes.
";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Draw,
    Help,
    Version,
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    match args.into_iter().next().as_deref() {
        None => Ok(Command::Draw),
        Some("-h" | "--help") => Ok(Command::Help),
        Some("-V" | "--version") => Ok(Command::Version),
        Some(arg) => Err(format!("Unknown option: {arg}\n\n{HELP}")),
    }
}
