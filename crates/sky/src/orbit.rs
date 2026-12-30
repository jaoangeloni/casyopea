use std::f32::consts::TAU;

use crate::body::Body;
use crate::canvas::Canvas;
use crate::detail::Detail;
use crate::letter::initial_of;
use crate::logo::Logo;
use crate::noise::noise;
use crate::seating::{LANE_WIDTH, Layout, Seat, interleave};
use crate::setup::{Kind, Setup, Tier};
use crate::shape::{Element, Shape, Shapes};
use crate::sun::sun_radius;
use crate::text::server_name;

const BELT_SCATTER: f32 = 0.9;
const RADIANS_BETWEEN_RINGS: f32 = 0.8;
const GAP_STEP: f32 = 1.0;

struct Ring {
    kinds: &'static [Kind],
    radians_per_second: f32,
}

const RINGS: [Ring; 5] = [
    Ring {
        kinds: &[Kind::Hook],
        radians_per_second: 0.2,
    },
    Ring {
        kinds: &[Kind::Skill],
        radians_per_second: -0.12,
    },
    Ring {
        kinds: &[Kind::Subagent],
        radians_per_second: 0.075,
    },
    Ring {
        kinds: &[Kind::Workflow, Kind::Plugin],
        radians_per_second: -0.055,
    },
    Ring {
        kinds: &[Kind::Mcp],
        radians_per_second: 0.04,
    },
];

#[derive(Clone, Debug)]
pub struct Orbit {
    pub radius: f32,
    pub layout: Layout,
    radians_per_second: f32,
    phase: f32,
}

struct Crowd {
    ring: &'static Ring,
    bodies: Vec<Body>,
    layout: Layout,
    step: usize,
}

impl Orbit {
    pub fn all(setup: &Setup, shapes: Shapes, detail: Detail) -> Vec<Self> {
        let mut crowds: Vec<_> = RINGS
            .iter()
            .filter_map(|ring| Crowd::gather(ring, setup, shapes, detail))
            .collect();
        let radii = loop {
            let radii = roomiest(&crowds, detail);
            let mut placed = crowds.iter_mut().zip(&radii);
            match placed.find(|(crowd, radius)| !crowd.layout.fits(**radius)) {
                Some((crowd, radius)) => crowd.shrink(shapes, detail, *radius),
                None => break radii,
            }
        };
        crowds
            .into_iter()
            .zip(radii)
            .enumerate()
            .map(|(index, (crowd, radius))| Self {
                radius,
                layout: crowd.layout,
                radians_per_second: crowd.ring.radians_per_second,
                phase: index as f32 * RADIANS_BETWEEN_RINGS,
            })
            .collect()
    }

    pub fn draw(&self, canvas: &mut Canvas, seconds: f32) {
        let center = canvas.center();
        let turn = self.phase + self.radians_per_second * seconds;
        match &self.layout {
            Layout::Seats(seats) => {
                let around: f32 = seats.iter().map(Seat::width).sum();
                let mut taken = 0.0;
                for seat in seats {
                    let angle = turn + (taken + seat.width() / 2.0) / around * TAU;
                    let at = center.around(angle, self.radius).dot_center();
                    seat.body.draw(canvas, at, seat.form, seconds);
                    taken += seat.width();
                }
            }
            Layout::Belt { bodies, lanes } => {
                let middle = (*lanes as f32 - 1.0) / 2.0;
                for (index, body) in bodies.iter().enumerate() {
                    let angle = turn + index as f32 / bodies.len() as f32 * TAU;
                    let lane = ((index % lanes) as f32 - middle) * LANE_WIDTH;
                    let scatter = (noise(index as u32) - 0.5) * BELT_SCATTER;
                    let at = center.around(angle, self.radius + lane + scatter);
                    canvas.dot(at, body.ink());
                }
            }
        }
    }
}

impl Crowd {
    fn gather(ring: &'static Ring, setup: &Setup, shapes: Shapes, detail: Detail) -> Option<Self> {
        let bodies = interleave(
            ring.kinds
                .iter()
                .map(|&kind| bodies_of(setup, kind, shapes)),
        );
        if bodies.is_empty() {
            return None;
        }
        Some(Self {
            layout: Layout::seats(&bodies, shapes, detail, 0)?,
            ring,
            bodies,
            step: 0,
        })
    }

    fn shrink(&mut self, shapes: Shapes, detail: Detail, orbit_radius: f32) {
        self.step += 1;
        self.layout = Layout::seats(&self.bodies, shapes, detail, self.step)
            .unwrap_or_else(|| Layout::belt(&self.bodies, detail, orbit_radius));
    }
}

fn roomiest(crowds: &[Crowd], detail: Detail) -> Vec<f32> {
    let inner = sun_radius(detail);
    let filled: f32 = crowds.iter().map(|crowd| crowd.layout.radius() * 2.0).sum();
    let widest = (detail.radius() - inner - filled) / crowds.len() as f32;
    let comfortable = detail.pick(5.0, 8.0);
    let everyone_fits = |radii: &Vec<f32>| {
        let mut placed = crowds.iter().zip(radii);
        placed.all(|(crowd, radius)| crowd.layout.fits(*radius))
    };
    std::iter::successors(Some(comfortable), |gap| Some(gap + GAP_STEP))
        .take_while(|gap| *gap < widest)
        .map(|gap| evenly_spaced(crowds, inner, gap))
        .find(everyone_fits)
        .unwrap_or_else(|| evenly_spaced(crowds, inner, widest.max(0.0)))
}

fn evenly_spaced(crowds: &[Crowd], inner: f32, gap: f32) -> Vec<f32> {
    let mut edge = inner;
    crowds
        .iter()
        .map(|crowd| {
            let radius = crowd.layout.radius();
            let orbit = edge + gap + radius;
            edge = orbit + radius;
            orbit
        })
        .collect()
}

fn bodies_of(setup: &Setup, kind: Kind, shapes: Shapes) -> Vec<Body> {
    let shows_logos = shapes.of(Element::Body(kind)) == Shape::Logo;
    setup
        .names(kind)
        .into_iter()
        .enumerate()
        .map(|(index, name)| Body {
            kind,
            index,
            tier: match kind {
                Kind::Subagent => setup.subagents[index].tier,
                _ => Tier::default(),
            },
            initial: initial_of(server_name(name)),
            logo: Logo::of_server(name).filter(|_| shows_logos),
        })
        .collect()
}
