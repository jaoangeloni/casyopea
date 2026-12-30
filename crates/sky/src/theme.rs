use crate::color::Rgb;
use crate::palette::Palette;
use crate::setup::Kind;
use crate::shape::Element;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ink {
    Star,
    StarCore,
    Body(Kind),
    SubagentCore,
    Brand(Rgb),
    Swatch(Palette, Element),
    Text,
    Muted,
    Track,
    Dust,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
}
