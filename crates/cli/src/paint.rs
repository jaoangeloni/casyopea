use std::collections::HashMap;

use casyopea_sky::{Element, Ink, Kind, Oklch, Palette, Rgb, Theme};
use crossterm::style::{Color, available_color_count};

const CUBE_STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const FIRST_CUBE_INDEX: u8 = 16;
const FIRST_GRAY_INDEX: u8 = 232;
const GRAYEST_HUE: f32 = 0.05;

#[derive(Clone, Copy)]
enum Depth {
    Basic,
    Indexed,
    True,
}

pub struct Painter {
    theme: Theme,
    palette: Palette,
    depth: Depth,
    mixed: HashMap<Ink, Color>,
}

impl Painter {
    pub fn new(theme: Theme, palette: Palette) -> Self {
        let depth = match available_color_count() {
            u16::MAX => Depth::True,
            256.. => Depth::Indexed,
            _ => Depth::Basic,
        };
        Self {
            theme,
            palette,
            depth,
            mixed: HashMap::new(),
        }
    }

    pub fn switch_to(&mut self, palette: Palette) {
        self.palette = palette;
        self.mixed.clear();
    }

    pub fn color(&mut self, ink: Ink) -> Color {
        let (theme, palette, depth) = (self.theme, self.palette, self.depth);
        *self.mixed.entry(ink).or_insert_with(|| match depth {
            Depth::Basic => basic(theme, ink),
            Depth::Indexed => Color::AnsiValue(closest_index(palette.color(ink, theme))),
            Depth::True => {
                let Rgb(r, g, b) = palette.color(ink, theme);
                Color::Rgb { r, g, b }
            }
        })
    }
}

fn closest_index(color: Rgb) -> u8 {
    let cube = (0..216).map(|index| {
        let channel = |place: u8| CUBE_STEPS[usize::from(index / place % 6)];
        (
            FIRST_CUBE_INDEX + index,
            Rgb(channel(36), channel(6), channel(1)),
        )
    });
    let grays = (0..24).map(|index| {
        let level = 8 + index * 10;
        (FIRST_GRAY_INDEX + index, Rgb(level, level, level))
    });
    cube.chain(grays)
        .min_by(|(_, a), (_, b)| color.distance(*a).total_cmp(&color.distance(*b)))
        .map_or(FIRST_GRAY_INDEX, |(index, _)| index)
}

fn basic(theme: Theme, ink: Ink) -> Color {
    match (ink, theme) {
        (Ink::Star | Ink::Swatch(_, Element::Star), Theme::Dark) => Color::Yellow,
        (Ink::Star | Ink::Swatch(_, Element::Star), Theme::Light) => Color::DarkYellow,
        (Ink::StarCore | Ink::SubagentCore, Theme::Dark) => Color::White,
        (Ink::StarCore | Ink::SubagentCore, Theme::Light) => Color::Black,
        (Ink::Muted, Theme::Dark) | (Ink::Track | Ink::Dust, Theme::Light) => Color::Grey,
        (Ink::Muted, Theme::Light) | (Ink::Track | Ink::Dust, Theme::Dark) => Color::DarkGrey,
        (Ink::Body(kind) | Ink::Swatch(_, Element::Body(kind)), _) => basic_body(theme, kind),
        (Ink::Brand(brand), _) => basic_brand(theme, brand),
        (Ink::Text, _) => Color::Reset,
    }
}

fn basic_body(theme: Theme, kind: Kind) -> Color {
    match (kind, theme) {
        (Kind::Hook, Theme::Dark) => Color::Red,
        (Kind::Hook, Theme::Light) => Color::DarkRed,
        (Kind::Skill, _) => Color::Reset,
        (Kind::Subagent, Theme::Dark) => Color::Cyan,
        (Kind::Subagent, Theme::Light) => Color::DarkCyan,
        (Kind::Workflow, Theme::Dark) => Color::Magenta,
        (Kind::Workflow, Theme::Light) => Color::DarkMagenta,
        (Kind::Plugin, Theme::Dark) => Color::Blue,
        (Kind::Plugin, Theme::Light) => Color::DarkBlue,
        (Kind::Mcp, Theme::Dark) => Color::Green,
        (Kind::Mcp, Theme::Light) => Color::DarkGreen,
    }
}

fn basic_brand(theme: Theme, brand: Rgb) -> Color {
    let brand = Oklch::from(brand);
    if brand.chroma < GRAYEST_HUE {
        return Color::Reset;
    }
    match (brand.hue.rem_euclid(360.0), theme) {
        (70.0..115.0, Theme::Dark) => Color::Yellow,
        (70.0..115.0, Theme::Light) => Color::DarkYellow,
        (115.0..175.0, _) => basic_body(theme, Kind::Mcp),
        (175.0..225.0, _) => basic_body(theme, Kind::Subagent),
        (225.0..310.0, _) => basic_body(theme, Kind::Plugin),
        (310.0..355.0, _) => basic_body(theme, Kind::Workflow),
        _ => basic_body(theme, Kind::Hook),
    }
}
