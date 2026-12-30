use casyopea_sky::{Ink, Kind, Logo, Palette, Rgb, Theme};

const DARK_TERMINALS: [Rgb; 6] = [
    Rgb(0, 0, 0),
    Rgb(14, 15, 17),
    Rgb(30, 30, 30),
    Rgb(48, 10, 36),
    Rgb(40, 42, 54),
    Rgb(0, 43, 54),
];
const LIGHT_TERMINALS: [Rgb; 3] = [Rgb(255, 255, 255), Rgb(250, 250, 250), Rgb(253, 246, 227)];
const READABLE: f32 = 4.5;
const VISIBLE: f32 = 3.0;
const DISTINCT: f32 = 0.06;

fn terminals(theme: Theme) -> &'static [Rgb] {
    match theme {
        Theme::Dark => &DARK_TERMINALS,
        Theme::Light => &LIGHT_TERMINALS,
    }
}

fn looks() -> impl Iterator<Item = (Palette, Theme)> {
    let themes = [Theme::Dark, Theme::Light];
    themes
        .into_iter()
        .flat_map(|theme| Palette::ALL.map(|palette| (palette, theme)))
}

fn worst_contrast(palette: Palette, theme: Theme, ink: Ink) -> f32 {
    let color = palette.color(ink, theme);
    terminals(theme)
        .iter()
        .map(|&ground| color.contrast(ground))
        .fold(f32::INFINITY, f32::min)
}

fn star_and_kinds() -> impl Iterator<Item = Ink> {
    [Ink::Star].into_iter().chain(Kind::ALL.map(Ink::Body))
}

#[test]
fn text_is_readable_on_common_terminals() {
    for (palette, theme) in looks() {
        for ink in star_and_kinds().chain([Ink::Text, Ink::Muted]) {
            let contrast = worst_contrast(palette, theme, ink);
            assert!(
                contrast >= READABLE,
                "{palette:?} {theme:?} {ink:?}: {contrast}"
            );
        }
    }
}

#[test]
fn every_logo_is_visible_on_common_terminals() {
    for (palette, theme) in looks() {
        for logo in Logo::all() {
            let contrast = worst_contrast(palette, theme, Ink::Brand(logo.color()));
            assert!(contrast >= VISIBLE, "{theme:?} {}: {contrast}", logo.name());
        }
    }
}

#[test]
fn star_and_kinds_are_easy_to_tell_apart() {
    for (palette, theme) in looks() {
        let inks: Vec<_> = star_and_kinds().collect();
        for (index, &ink) in inks.iter().enumerate() {
            for &other in &inks[index + 1..] {
                let color = palette.color(ink, theme);
                let distance = color.distance(palette.color(other, theme));
                assert!(
                    distance > DISTINCT,
                    "{palette:?} {theme:?} {ink:?} {other:?}: {distance}"
                );
            }
        }
    }
}
