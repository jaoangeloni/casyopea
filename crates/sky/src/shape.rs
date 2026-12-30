use std::sync::LazyLock;

use crate::animation::Animation;
use crate::setup::Kind;

type Animations = LazyLock<Vec<(&'static str, Animation)>>;

static ANIMATIONS: Animations =
    LazyLock::new(|| Animation::read_all(include_str!("../assets/shapes.txt")));
static SMALL_ANIMATIONS: Animations =
    LazyLock::new(|| Animation::read_all(include_str!("../assets/small_shapes.txt")));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    Star,
    Body(Kind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Burst,
    Nebula,
    Eclipse,
    Blackhole,
    Nova,
    Block,
    Cross,
    Debris,
    Spark,
    Twinkle,
    Cluster,
    Polaris,
    Star,
    Orbiter,
    Ufo,
    Pulsar,
    Phases,
    Swirl,
    Moon,
    Phobos,
    Station,
    Ringed,
    Logo,
    Ship,
    Sputnik,
    Voyager,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shapes([Shape; Element::ALL.len()]);

impl Element {
    pub const ALL: [Self; 7] = [
        Self::Star,
        Self::Body(Kind::Hook),
        Self::Body(Kind::Skill),
        Self::Body(Kind::Subagent),
        Self::Body(Kind::Workflow),
        Self::Body(Kind::Plugin),
        Self::Body(Kind::Mcp),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Star => "star",
            Self::Body(kind) => kind.label(),
        }
    }

    pub fn shapes(self) -> &'static [Shape] {
        use Shape::*;
        match self {
            Self::Star => &[Burst, Nebula, Eclipse, Blackhole],
            Self::Body(Kind::Hook) => &[Nova, Block, Cross, Debris],
            Self::Body(Kind::Skill) => &[Spark, Twinkle, Cluster, Polaris],
            Self::Body(Kind::Subagent) => &[Star, Orbiter, Ufo],
            Self::Body(Kind::Workflow) => &[Pulsar, Phases, Swirl],
            Self::Body(Kind::Plugin) => &[Moon, Phobos, Station, Ringed],
            Self::Body(Kind::Mcp) => &[Logo, Ship, Sputnik, Voyager],
        }
    }

    fn position(self) -> usize {
        match self {
            Self::Star => 0,
            Self::Body(kind) => 1 + kind as usize,
        }
    }
}

impl Shape {
    pub fn name(self) -> &'static str {
        match self {
            Self::Burst => "burst",
            Self::Nebula => "nebula",
            Self::Eclipse => "eclipse",
            Self::Blackhole => "blackhole",
            Self::Nova => "nova",
            Self::Block => "block",
            Self::Cross => "cross",
            Self::Debris => "debris",
            Self::Spark => "spark",
            Self::Twinkle => "twinkle",
            Self::Cluster => "cluster",
            Self::Polaris => "polaris",
            Self::Star => "star",
            Self::Orbiter => "orbiter",
            Self::Ufo => "ufo",
            Self::Pulsar => "pulsar",
            Self::Phases => "phases",
            Self::Swirl => "swirl",
            Self::Moon => "moon",
            Self::Phobos => "phobos",
            Self::Station => "station",
            Self::Ringed => "ringed",
            Self::Logo => "logo",
            Self::Ship => "ship",
            Self::Sputnik => "sputnik",
            Self::Voyager => "voyager",
        }
    }

    pub(crate) fn animation(self) -> Option<&'static Animation> {
        self.find_in(&ANIMATIONS)
    }

    pub(crate) fn small_animation(self) -> Option<&'static Animation> {
        self.find_in(&SMALL_ANIMATIONS)
    }

    fn find_in(self, animations: &'static Animations) -> Option<&'static Animation> {
        let mut animations = animations.iter();
        animations
            .find(|(name, _)| *name == self.name())
            .map(|(_, animation)| animation)
    }
}

impl Shapes {
    pub fn of(self, element: Element) -> Shape {
        self.0[element.position()]
    }

    pub fn choose(&mut self, element: Element, shape: Shape) {
        self.0[element.position()] = shape;
    }
}

impl Default for Shapes {
    fn default() -> Self {
        Self(Element::ALL.map(|element| element.shapes()[0]))
    }
}
