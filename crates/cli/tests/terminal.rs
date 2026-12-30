use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use std::{fs, thread};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

const PATIENCE: Duration = Duration::from_secs(20);
const CURSOR_QUESTION: &str = "\u{1b}[6n";
const CURSOR_ANSWER: &str = "\u{1b}[1;1R";

struct Terminal {
    master: Box<dyn MasterPty + Send>,
    keyboard: Box<dyn Write + Send>,
    output: Receiver<String>,
    casyopea: Box<dyn Child + Send + Sync>,
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows,
        cols,
        ..PtySize::default()
    }
}

impl Terminal {
    fn open() -> Self {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("terminal");
        fs::create_dir_all(home.join(".claude")).expect("home folder");
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_casyopea"));
        command.cwd(&home);
        command.env("TERM", "xterm-256color");
        command.env("CLAUDE_CONFIG_DIR", home.join(".claude"));
        command.env("CODEX_HOME", home.join(".codex"));
        command.env("XDG_CONFIG_HOME", home.join("settings"));

        let pty = native_pty_system()
            .openpty(size(130, 40))
            .expect("terminal");
        let casyopea = pty.slave.spawn_command(command).expect("casyopea runs");
        let mut reader = pty.master.try_clone_reader().expect("reader");
        let (sender, output) = channel();
        thread::spawn(move || {
            let mut bytes = [0; 8192];
            while let Ok(count @ 1..) = reader.read(&mut bytes) {
                let text = String::from_utf8_lossy(&bytes[..count]).into_owned();
                if sender.send(text).is_err() {
                    break;
                }
            }
        });
        Self {
            keyboard: pty.master.take_writer().expect("keyboard"),
            master: pty.master,
            output,
            casyopea,
        }
    }

    fn press(&mut self, keys: &str) {
        self.keyboard.write_all(keys.as_bytes()).expect("key");
        self.keyboard.flush().expect("key");
    }

    fn wait_for(&mut self, expected: &str) {
        let mut seen = String::new();
        while !seen.contains(expected) {
            let text = self.output.recv_timeout(PATIENCE);
            let text = text.unwrap_or_else(|_| panic!("no {expected:?} in {seen:?}"));
            if text.contains(CURSOR_QUESTION) {
                self.press(CURSOR_ANSWER);
            }
            seen.push_str(&text);
        }
    }

    fn has_ended_well(&mut self) -> bool {
        let started = Instant::now();
        while started.elapsed() < PATIENCE {
            if let Some(status) = self.casyopea.try_wait().expect("status") {
                return status.success();
            }
            thread::sleep(Duration::from_millis(50));
        }
        self.casyopea.kill().expect("casyopea stops");
        false
    }
}

#[test]
fn keys_and_resizing_work_in_a_real_terminal() {
    let mut terminal = Terminal::open();
    terminal.wait_for("Quit");
    terminal.press("c");
    terminal.wait_for("Palette");
    terminal.press("q");
    terminal.wait_for("Quit");
    terminal.master.resize(size(90, 24)).expect("resize");
    terminal.wait_for("Quit");
    terminal.press("q");
    assert!(terminal.has_ended_well());
}
