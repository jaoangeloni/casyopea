use std::sync::LazyLock;

use crate::bitmap::Bitmap;
use crate::canvas::{Canvas, Point};
use crate::theme::Ink;

const UNKNOWN: char = '?';

static LETTERS: LazyLock<Vec<(char, Bitmap)>> = LazyLock::new(|| {
    include_str!("../assets/letters.txt")
        .split("\n\n")
        .filter_map(|entry| {
            let (name, art) = entry.split_once('\n')?;
            Some((name.chars().next()?, Bitmap::parse(art)))
        })
        .collect()
});

pub fn initial_of(name: &str) -> char {
    name.chars()
        .find(char::is_ascii_alphanumeric)
        .map_or(UNKNOWN, |initial| initial.to_ascii_uppercase())
}

pub fn draw_letter(canvas: &mut Canvas, center: Point, letter: char, ink: Ink) {
    if let Some((_, bitmap)) = LETTERS.iter().find(|(name, _)| *name == letter) {
        bitmap.draw(canvas, center, |mark| (mark == '#').then_some(ink));
    }
}
