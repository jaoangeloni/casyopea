use std::f32::consts::TAU;

use crate::body::{Body, Form};
use crate::companion::companion_radius;
use crate::detail::Detail;
use crate::shape::{Element, Shape, Shapes};
use crate::sketch::{DEBRIS, ORBITER, PHASES, PHOBOS, PULSAR, SWIRL, Sketch};

pub const LANE_WIDTH: f32 = 1.7;

const LOGOS_WORTH_KEEPING: usize = 8;
const BELT_SPACING: f32 = 2.6;
const TIGHTEST_BELT_SPACING: f32 = 2.1;

#[derive(Clone, Debug)]
pub struct Seat {
    pub body: Body,
    pub form: Form,
}

#[derive(Clone, Debug)]
pub enum Layout {
    Seats(Vec<Seat>),
    Belt { bodies: Vec<Body>, lanes: usize },
}

impl Seat {
    pub fn width(&self) -> f32 {
        let radius = self.form.radius();
        radius * 2.0 + 1.0 + radius / 4.0
    }
}

impl Layout {
    pub fn seats(bodies: &[Body], shapes: Shapes, detail: Detail, step: usize) -> Option<Self> {
        let mut logos_left = match (detail, step) {
            (Detail::Compact, _) => 0,
            (_, 0) => usize::MAX,
            _ => LOGOS_WORTH_KEEPING,
        };
        let seats = bodies
            .iter()
            .map(|body| {
                let form = match body.logo {
                    Some(logo) if logos_left > 0 => {
                        logos_left -= 1;
                        Form::Logo(logo)
                    }
                    _ => *forms(shapes.of(Element::Body(body.kind)), detail).get(step)?,
                };
                let form = match form {
                    Form::Companion { radius } => Form::Companion {
                        radius: companion_radius(radius, body.tier),
                    },
                    form => form,
                };
                Some(Seat {
                    body: body.clone(),
                    form,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let (logos, others) = seats
            .into_iter()
            .partition(|seat| matches!(seat.form, Form::Logo(_)));
        Some(Self::Seats(interleave([logos, others])))
    }

    pub fn belt(bodies: &[Body], detail: Detail, orbit_radius: f32) -> Self {
        let around = TAU * orbit_radius;
        let widest = detail.pick(3, 4);
        let room = (around * widest as f32 / TIGHTEST_BELT_SPACING) as usize;
        let shown = bodies.len().min(room);
        let lanes = (shown as f32 * BELT_SPACING / around).ceil() as usize;
        Self::Belt {
            bodies: (0..shown)
                .map(|slot| bodies[slot * bodies.len() / shown].clone())
                .collect(),
            lanes: lanes.clamp(1, widest),
        }
    }

    pub fn radius(&self) -> f32 {
        match self {
            Self::Seats(seats) => seats
                .iter()
                .map(|seat| seat.form.radius())
                .fold(0.0, f32::max),
            Self::Belt { lanes, .. } => *lanes as f32 * LANE_WIDTH / 2.0,
        }
    }

    pub fn fits(&self, orbit_radius: f32) -> bool {
        match self {
            Self::Seats(seats) => seats.iter().map(Seat::width).sum::<f32>() <= TAU * orbit_radius,
            Self::Belt { .. } => true,
        }
    }
}

pub fn interleave<T>(groups: impl IntoIterator<Item = Vec<T>>) -> Vec<T> {
    let mut placed: Vec<_> = groups
        .into_iter()
        .flat_map(|group| {
            let size = group.len() as f32;
            group
                .into_iter()
                .enumerate()
                .map(move |(index, item)| ((index as f32 + 0.5) / size, item))
        })
        .collect();
    placed.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    placed.into_iter().map(|(_, item)| item).collect()
}

fn forms(shape: Shape, detail: Detail) -> Vec<Form> {
    match shape {
        Shape::Star => companions(detail.pick(3.2, 4.8)),
        Shape::Logo => detail.pick(
            vec![Form::Chip, Form::Dot],
            vec![Form::Initial, Form::Chip, Form::Dot],
        ),
        _ => {
            let large = match sketch_of(shape) {
                Some(sketch) => Some(Form::Sketch(sketch)),
                None => shape.animation().map(Form::Animation),
            };
            let small = shape.small_animation().map(Form::Animation);
            let drawn = detail.pick([small.or(large), None], [large, small]);
            drawn.into_iter().flatten().chain([Form::Dot]).collect()
        }
    }
}

fn sketch_of(shape: Shape) -> Option<&'static Sketch> {
    match shape {
        Shape::Debris => Some(&DEBRIS),
        Shape::Orbiter => Some(&ORBITER),
        Shape::Pulsar => Some(&PULSAR),
        Shape::Phases => Some(&PHASES),
        Shape::Swirl => Some(&SWIRL),
        Shape::Phobos => Some(&PHOBOS),
        _ => None,
    }
}

fn companions(largest: f32) -> Vec<Form> {
    let sizes = [1.0, 0.84, 0.68, 0.52, 0.0].into_iter();
    sizes
        .map(|size| Form::Companion {
            radius: largest * size,
        })
        .chain([Form::Plus, Form::Dot])
        .collect()
}
