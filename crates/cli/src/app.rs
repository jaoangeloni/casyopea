use std::io::{self, BufWriter, stdout};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use casyopea_sky::{Choice, Detail, Host, Picker, Scene, Section, Settings};
use crossterm::event::{Event, poll, read};
use crossterm::terminal::size;

use crate::hints::{self, Side};
use crate::keys::Key;
use crate::paint::Painter;
use crate::reading::{self, Reading};
use crate::screen::Screen;
use crate::settings;
use crate::terminal::{RawMode, Termination};

const FRAME: Duration = Duration::from_millis(83);
const TIME_BETWEEN_READINGS: Duration = Duration::from_secs(5);

pub struct App {
    host: Host,
    reading: Reading,
    settings: Settings,
    sections: Vec<Section>,
    side: Side,
    wanted_detail: Detail,
    fitting_details: Vec<Detail>,
    size: (u16, u16),
    scene: Scene,
    saved: io::Result<()>,
}

enum Change {
    Quit,
    Redraw,
}

impl App {
    pub fn new(hosts: &[Host], settings: Settings) -> io::Result<Self> {
        let host = settings.host;
        let detail = settings.detail;
        let sections: Vec<_> = Section::all()
            .filter(|section| *section != Section::Host || hosts.len() > 1)
            .collect();
        let reading = reading::read(host);
        let mut app = Self {
            host,
            settings,
            side: Side::Setup,
            sections,
            wanted_detail: detail,
            fitting_details: Vec::new(),
            size: size()?,
            scene: Scene::new(&reading.setup, settings.shapes, detail),
            reading,
            saved: Ok(()),
        };
        app.recompose();
        Ok(app)
    }

    pub fn run(mut self, painter: Painter, termination: &Termination) -> io::Result<Vec<PathBuf>> {
        let started = Instant::now();
        let mut last_reading = started;
        let mut screen = Screen::new(BufWriter::new(stdout()), painter, self.size);
        let _raw_mode = RawMode::enable()?;
        while !termination.was_requested() {
            let frame_started = Instant::now();
            if frame_started - last_reading > TIME_BETWEEN_READINGS {
                last_reading = frame_started;
                if self.has_changed_on_disk() {
                    screen.restart(self.size, self.settings.palette);
                }
            }
            let seconds = started.elapsed().as_secs_f32();
            screen.draw(&self.scene, self.scene.frame(seconds), seconds)?;
            match self.wait_until(frame_started + FRAME)? {
                Some(Change::Quit) => break,
                Some(Change::Redraw) => screen.restart(self.size, self.settings.palette),
                None => {}
            }
        }
        let detail = self.scene.detail();
        let last_scene = Scene::new(&self.reading.setup, self.settings.shapes, detail);
        screen.restart(self.size, self.settings.palette);
        let seconds = started.elapsed().as_secs_f32();
        screen.draw(&last_scene, last_scene.frame(seconds), seconds)?;
        screen.leave()?;
        self.saved?;
        Ok(self.reading.unreadable)
    }

    fn wait_until(&mut self, deadline: Instant) -> io::Result<Option<Change>> {
        while poll(deadline.saturating_duration_since(Instant::now()))? {
            let change = match read()? {
                Event::Key(event) => Key::of(&event).and_then(|key| self.press(&key)),
                Event::Resize(..) => {
                    self.size = size()?;
                    Some(self.recompose())
                }
                _ => None,
            };
            if change.is_some() {
                return Ok(change);
            }
        }
        Ok(None)
    }

    fn press(&mut self, key: &Key) -> Option<Change> {
        match (key, self.side) {
            (Key::Interrupt, _) => Some(Change::Quit),
            (Key::Back | Key::Quit, Side::Settings(_) | Side::Help) => Some(self.show(Side::Setup)),
            (_, Side::Settings(section)) => self.press_on_settings(key, section),
            (Key::Quit, Side::Setup) => Some(Change::Quit),
            (Key::Customize, Side::Setup) => Some(self.show(Side::Settings(self.sections[0]))),
            (Key::Help, Side::Setup) => Some(self.show(Side::Help)),
            _ => None,
        }
    }

    fn press_on_settings(&mut self, key: &Key, section: Section) -> Option<Change> {
        let picker = self.picker(section, self.scene.detail());
        let choices = picker.available(section);
        let current = picker.settings.of(section);
        let choice = match key {
            Key::Up => return Some(self.show(Side::Settings(before(&self.sections, section)))),
            Key::Down => return Some(self.show(Side::Settings(after(&self.sections, section)))),
            Key::Left => before(&choices, current),
            Key::Right => after(&choices, current),
            Key::Pick(position) => *choices.get(*position)?,
            _ => return None,
        };
        self.settings.choose(choice);
        self.saved = settings::save(self.settings);
        match choice {
            Choice::Host(host) => return Some(self.switch_to(host)),
            Choice::Detail(detail) => self.wanted_detail = detail,
            Choice::Palette(_) | Choice::Shape(..) => {}
        }
        Some(self.recompose())
    }

    fn switch_to(&mut self, host: Host) -> Change {
        self.host = host;
        self.reading = reading::read(host);
        self.recompose()
    }

    fn show(&mut self, side: Side) -> Change {
        self.side = side;
        self.recompose()
    }

    fn has_changed_on_disk(&mut self) -> bool {
        let reading = reading::read(self.host);
        let is_half_written = reading.unreadable.len() > self.reading.unreadable.len();
        if is_half_written || reading.setup == self.reading.setup {
            return false;
        }
        self.reading = reading;
        self.recompose();
        true
    }

    fn recompose(&mut self) -> Change {
        let mut fitting: Vec<_> = Detail::ALL.into();
        fitting.retain(|detail| *detail == Detail::Compact || self.has_room_for(*detail));
        let largest = fitting
            .iter()
            .filter(|detail| **detail <= self.wanted_detail)
            .max();
        let detail = largest.copied().unwrap_or(Detail::Compact);
        self.fitting_details = fitting;
        self.scene = self.compose(self.side, detail);
        Change::Redraw
    }

    fn compose(&self, side: Side, detail: Detail) -> Scene {
        let mut scene = Scene::new(&self.reading.setup, self.settings.shapes, detail);
        match side {
            Side::Setup => {}
            Side::Settings(section) => scene.panel = self.picker(section, detail).panel(),
            Side::Help => scene.panel = hints::help(),
        }
        let keys = hints::keys(side, scene.panel.width());
        let (columns, rows) = self.room();
        if scene.panel_left() + keys.width() <= columns
            && scene.panel.lines.len() + keys.lines.len() < rows
        {
            scene.panel.lines.extend(keys.lines);
        }
        scene
    }

    fn has_room_for(&self, detail: Detail) -> bool {
        let (columns, rows) = self.room();
        let sides = [Side::Setup, Side::Settings(self.sections[0]), Side::Help];
        let mut scenes = sides.into_iter().map(|side| self.compose(side, detail));
        scenes.all(|scene| scene.width() <= columns && scene.height() < rows)
    }

    fn room(&self) -> (usize, usize) {
        (self.size.0.into(), self.size.1.into())
    }

    fn picker(&self, focus: Section, detail: Detail) -> Picker<'_> {
        Picker {
            settings: Settings {
                host: self.host,
                detail,
                ..self.settings
            },
            sections: &self.sections,
            focus,
            fitting_details: &self.fitting_details,
        }
    }
}

fn before<T: Copy + PartialEq>(options: &[T], current: T) -> T {
    neighbour(options, current, options.len() - 1)
}

fn after<T: Copy + PartialEq>(options: &[T], current: T) -> T {
    neighbour(options, current, 1)
}

fn neighbour<T: Copy + PartialEq>(options: &[T], current: T, steps: usize) -> T {
    let position = options.iter().position(|option| *option == current);
    options[(position.unwrap_or(0) + steps) % options.len()]
}
