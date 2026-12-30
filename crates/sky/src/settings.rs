use crate::detail::Detail;
use crate::palette::Palette;
use crate::setup::{Host, Kind};
use crate::shape::{Element, Shape, Shapes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Host,
    Detail,
    Palette,
    Shape(Element),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Host(Host),
    Detail(Detail),
    Palette(Palette),
    Shape(Element, Shape),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub host: Host,
    pub detail: Detail,
    pub palette: Palette,
    pub shapes: Shapes,
}

impl Section {
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Host, Self::Detail, Self::Palette]
            .into_iter()
            .chain(Element::ALL.map(Self::Shape))
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Host => "agent",
            Self::Detail => "detail",
            Self::Palette => "palette",
            Self::Shape(element) => element.label(),
        }
    }

    pub fn title(self) -> String {
        match self {
            Self::Shape(Element::Body(Kind::Mcp)) => "MCPs".into(),
            _ => capitalized(self.label()),
        }
    }

    pub fn choices(self) -> Vec<Choice> {
        match self {
            Self::Host => Host::ALL.map(Choice::Host).into(),
            Self::Detail => Detail::ALL.map(Choice::Detail).into(),
            Self::Palette => Palette::ALL.map(Choice::Palette).into(),
            Self::Shape(element) => {
                let shapes = element.shapes().iter();
                shapes.map(|&shape| Choice::Shape(element, shape)).collect()
            }
        }
    }
}

impl Choice {
    pub fn name(self) -> &'static str {
        match self {
            Self::Host(host) => host.handle(),
            Self::Detail(detail) => detail.name(),
            Self::Palette(palette) => palette.name(),
            Self::Shape(_, shape) => shape.name(),
        }
    }

    pub fn title(self) -> String {
        match self {
            Self::Host(host) => host.name().into(),
            Self::Detail(_) | Self::Palette(_) | Self::Shape(..) => capitalized(self.name()),
        }
    }
}

impl Settings {
    pub fn of(&self, section: Section) -> Choice {
        match section {
            Section::Host => Choice::Host(self.host),
            Section::Detail => Choice::Detail(self.detail),
            Section::Palette => Choice::Palette(self.palette),
            Section::Shape(element) => Choice::Shape(element, self.shapes.of(element)),
        }
    }

    pub fn choose(&mut self, choice: Choice) {
        match choice {
            Choice::Host(host) => self.host = host,
            Choice::Detail(detail) => self.detail = detail,
            Choice::Palette(palette) => self.palette = palette,
            Choice::Shape(element, shape) => self.shapes.choose(element, shape),
        }
    }
}

fn capitalized(text: &str) -> String {
    let (initial, rest) = text.split_at(1);
    initial.to_uppercase() + rest
}
