use std::sync::LazyLock;

use crate::bitmap::Bitmap;
use crate::canvas::{Canvas, Point};
use crate::color::Rgb;
use crate::theme::Ink;

static LOGOS: LazyLock<Vec<Logo>> = LazyLock::new(|| {
    include_str!("../assets/logos.txt")
        .split("@ ")
        .filter_map(Logo::parse)
        .collect()
});

#[derive(Debug, PartialEq, Eq)]
pub struct Logo {
    names: Vec<&'static str>,
    colors: Vec<Rgb>,
    bitmap: Bitmap,
}

impl Logo {
    pub fn all() -> &'static [Self] {
        &LOGOS
    }

    pub fn of_server(server: &str) -> Option<&'static Self> {
        let server = server.to_lowercase();
        let words: Vec<_> = server
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|word| !matches!(*word, "" | "ai" | "mcp"))
            .collect();
        let pairs = words.windows(2).map(|pair| pair.concat());
        let singles = words.iter().filter(|word| **word != "claude");
        pairs
            .chain(singles.map(ToString::to_string))
            .find_map(|name| Self::named(&name))
    }

    pub fn named(name: &str) -> Option<&'static Self> {
        LOGOS.iter().find(|logo| logo.names.contains(&name))
    }

    pub fn name(&self) -> &'static str {
        self.names[0]
    }

    pub fn color(&self) -> Rgb {
        self.colors[0]
    }

    pub fn draw(&self, canvas: &mut Canvas, center: Point) {
        self.bitmap.draw(canvas, center, |mark| {
            Some(Ink::Brand(self.color_of(mark)?))
        });
    }

    fn color_of(&self, mark: char) -> Option<Rgb> {
        let index = match mark {
            '#' => 0,
            _ => mark.to_digit(10)?.checked_sub(1)?,
        };
        self.colors.get(index as usize).copied()
    }

    fn parse(entry: &'static str) -> Option<Self> {
        let (header, art) = entry.split_once('\n')?;
        let (colors, names): (Vec<_>, Vec<_>) =
            header.split(' ').partition(|word| word.starts_with('#'));
        let colors: Vec<_> = colors.into_iter().filter_map(Rgb::parse).collect();
        (!names.is_empty() && !colors.is_empty()).then(|| Self {
            names,
            colors,
            bitmap: Bitmap::parse(art),
        })
    }
}
