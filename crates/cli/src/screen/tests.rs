use std::collections::HashMap;

use casyopea_sky::{Detail, Host, Ink, Line, Palette, Scene, Setup, Shapes, Theme, twinkle};

use super::Screen;
use crate::paint::Painter;

type Pixels = HashMap<(usize, usize), (char, String)>;

fn busy_scene(detail: Detail) -> Scene {
    let names = |count: usize| (0..count).map(|index| format!("item-{index}")).collect();
    let setup = Setup {
        hooks: names(10),
        skills: names(90),
        plugins: names(6),
        mcps: vec!["github".into(), "figma".into(), "other".into()],
        ..Setup::new(Host::Claude)
    };
    Scene::new(&setup, Shapes::default(), detail)
}

#[derive(Default)]
struct Terminal {
    pixels: Pixels,
    row: usize,
    column: usize,
    saved: (usize, usize),
    lowest: usize,
    color: String,
}

impl Terminal {
    fn receive(&mut self, output: &[u8]) {
        let output = String::from_utf8_lossy(output);
        let mut characters = output.chars();
        while let Some(character) = characters.next() {
            match character {
                '\u{1b}' => match characters.next() {
                    Some('7') => self.saved = (self.row, self.column),
                    Some('8') => (self.row, self.column) = self.saved,
                    _ => {
                        let mut sequence = String::new();
                        for character in characters.by_ref() {
                            sequence.push(character);
                            if character.is_ascii_alphabetic() {
                                break;
                            }
                        }
                        self.obey(&sequence);
                    }
                },
                '\r' => self.column = 0,
                '\n' => self.row += 1,
                _ => self.print(character),
            }
            self.lowest = self.lowest.max(self.row);
        }
    }

    fn obey(&mut self, sequence: &str) {
        let (value, command) = sequence.split_at(sequence.len() - 1);
        let number = value.parse().unwrap_or(0);
        match command {
            "A" => self.row -= number,
            "B" => self.row += number,
            "E" => (self.row, self.column) = (self.row + number, 0),
            "G" => self.column = number - 1,
            "J" => self.pixels.retain(|&(row, _), _| row < self.row),
            "m" => self.color = value.to_owned(),
            _ => {}
        }
    }

    fn print(&mut self, character: char) {
        let position = (self.row, self.column);
        if character == ' ' {
            self.pixels.remove(&position);
        } else {
            self.pixels
                .insert(position, (character, self.color.clone()));
        }
        self.column += 1;
    }
}

fn screen(size: (u16, u16)) -> Screen<Vec<u8>> {
    Screen::new(
        Vec::new(),
        Painter::new(Theme::Dark, Palette::default()),
        size,
    )
}

#[test]
fn partial_updates_match_a_full_redraw() {
    for detail in Detail::ALL {
        let scene = busy_scene(detail);
        let size = (160, 48);
        let mut updated = Terminal::default();
        let mut living = screen(size);
        for frame in 0..30 {
            let seconds = frame as f32 / 12.0;
            living.out.clear();
            living
                .draw(&scene, scene.frame(seconds), seconds)
                .expect("draws");
            updated.receive(&living.out);
            assert_eq!(updated.row, 0);
            assert!(frame == 0 || !living.out.contains(&b'\n'));

            let mut redrawn = Terminal::default();
            let mut fresh = screen(size);
            fresh
                .draw(&scene, scene.frame(seconds), seconds)
                .expect("draws");
            redrawn.receive(&fresh.out);
            assert_eq!(updated.pixels, redrawn.pixels, "{detail:?} frame {frame}");
        }
    }
}

#[test]
fn the_star_in_the_name_twinkles_in_place() {
    let scene = busy_scene(Detail::Normal);
    let spot = scene
        .panel
        .star_in_name
        .expect("the panel carries the name");
    let at = (
        scene.panel_top() + spot.row,
        scene.panel_left() + spot.column,
    );
    let mut terminal = Terminal::default();
    let mut living = screen((160, 48));
    for seconds in [0.0, 0.35, 0.85, 1.25] {
        living
            .draw(&scene, scene.frame(seconds), seconds)
            .expect("draws");
        terminal.receive(&living.out);
        terminal.row = 0;
        living.out.clear();
        assert_eq!(terminal.pixels[&at].0, twinkle(seconds));
        assert_eq!(terminal.pixels[&(at.0, at.1 + 1)].0, 'p');
    }
}

#[test]
fn changing_scenes_leaves_nothing_behind() {
    let (large, small) = (busy_scene(Detail::Normal), busy_scene(Detail::Compact));
    let mut changed = Terminal::default();
    let mut living = screen((160, 48));
    living.draw(&large, large.frame(1.0), 1.0).expect("draws");
    living.restart((160, 48), Palette::default());
    living.draw(&small, small.frame(1.0), 1.0).expect("draws");
    changed.receive(&living.out);

    let mut expected = Terminal::default();
    let mut fresh = screen((160, 48));
    fresh.draw(&small, small.frame(1.0), 1.0).expect("draws");
    expected.receive(&fresh.out);
    assert_eq!(changed.pixels, expected.pixels);
}

#[test]
fn a_panel_taller_than_the_sky_is_drawn_whole() {
    let mut scene = busy_scene(Detail::Compact);
    let sky_height = scene.height();
    let last = Line::default().plain("q", Ink::Muted);
    scene.panel.lines.resize(sky_height + 3, last);
    let mut terminal = Terminal::default();
    let mut living = screen((160, 48));
    for seconds in [1.0, 2.0] {
        living
            .draw(&scene, scene.frame(seconds), seconds)
            .expect("draws");
    }
    living.leave().expect("leaves");
    terminal.receive(&living.out);
    let below_the_sky = (sky_height + 2, scene.panel_left());
    assert_eq!(terminal.pixels[&below_the_sky].0, 'q');
    assert_eq!(terminal.row, sky_height + 3);
}

#[test]
fn small_terminals_are_never_overflowed() {
    let scene = busy_scene(Detail::Normal);
    for (columns, rows) in [(40, 12), (40, 32), (1, 2), (0, 0)] {
        let mut terminal = Terminal::default();
        let mut living = screen((columns, rows));
        living.draw(&scene, scene.frame(1.0), 1.0).expect("draws");
        terminal.receive(&living.out);
        assert!(terminal.lowest < usize::from(rows).max(1));
        let widest = terminal.pixels.keys().map(|&(_, column)| column + 1).max();
        assert!(widest.unwrap_or(0) <= usize::from(columns));
    }
}
