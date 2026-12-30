use std::f32::consts::TAU;

use crate::burst::Burst;
use crate::canvas::{Canvas, Point};
use crate::detail::Detail;
use crate::shape::Shape;
use crate::theme::Ink;

const RADIANS_PER_SECOND: f32 = 0.23;
const FARTHEST_DOT: f32 = 1.05;

struct Spot {
    x: f32,
    y: f32,
    distance: f32,
    angle: f32,
    is_grain: bool,
}

impl Spot {
    fn new(dx: f32, dy: f32, radius: f32) -> Self {
        let (x, y) = (dx / radius, dy / radius);
        Self {
            x,
            y,
            distance: x.hypot(y),
            angle: y.atan2(x),
            is_grain: (dx + dy).rem_euclid(2.0) < 1.0,
        }
    }
}

pub fn sun_radius(detail: Detail) -> f32 {
    detail.pick(8.5, 15.0)
}

pub fn draw_sun(canvas: &mut Canvas, center: Point, radius: f32, shape: Shape, seconds: f32) {
    type InkOf = fn(&Spot, f32) -> Option<Ink>;
    let (scale, ink_of): (f32, InkOf) = match shape {
        Shape::Nebula => (0.9, nebula),
        Shape::Eclipse => (1.0, eclipse),
        Shape::Blackhole => (0.9, blackhole),
        _ => return draw_burst(canvas, center, radius, seconds),
    };
    canvas.paint(center, radius * FARTHEST_DOT, |dx, dy| {
        ink_of(&Spot::new(dx, dy, radius * scale), seconds)
    });
}

fn draw_burst(canvas: &mut Canvas, center: Point, radius: f32, seconds: f32) {
    const RAYS: usize = 10;
    let valley = radius * 0.56;
    let burst = Burst {
        rays: RAYS,
        spin: seconds * RADIANS_PER_SECOND - TAU / 4.0,
        valley,
        tips: (0..RAYS)
            .map(|ray| swing(seconds * 0.78 + (ray % 2) as f32))
            .map(|breath| radius * (1.0 - 0.1 * breath))
            .collect(),
        sharpness: 2.1,
        fullness: 1.08,
    };
    let core = valley * 0.42;
    canvas.paint(center, burst.reach(), |dx, dy| {
        if dx.hypot(dy) <= core {
            Some(Ink::StarCore)
        } else {
            burst.covers(dx, dy).then_some(Ink::Star)
        }
    });
}

fn nebula(spot: &Spot, seconds: f32) -> Option<Ink> {
    if spot.distance < 0.13 {
        return Some(Ink::StarCore);
    }
    if spot.distance > 1.1 {
        return None;
    }
    let across = (spot.x * 4.2 + seconds * 0.35 + (spot.y * 3.1).sin()).sin();
    let down = (spot.y * 4.6 - seconds * 0.28 + (spot.x * 2.7).cos()).cos();
    let around = (spot.angle * 3.0 + spot.distance * 5.0 - seconds * 0.3).sin();
    let density = 1.12 - spot.distance * 1.05 + (across + down + 0.7 * around) * 0.17;
    match density {
        1.12.. => Some(Ink::StarCore),
        0.62.. => Some(Ink::Star),
        0.2.. if spot.is_grain => Some(Ink::Star),
        _ => None,
    }
}

fn eclipse(spot: &Spot, seconds: f32) -> Option<Ink> {
    const FLARES: f32 = 14.0;
    const MOON: f32 = 0.56;
    const RIM: f32 = 0.652;
    const CORONA: f32 = 0.74;
    let turn = (spot.angle - seconds * RADIANS_PER_SECOND) / TAU * FLARES;
    let flare = turn.round().rem_euclid(FLARES);
    let longest = if flare % 2.0 == 0.0 { 1.0 } else { 0.84 };
    let breath = 0.95 - 0.05 * (seconds * 2.45 + flare * 2.4).sin();
    let closeness = 1.0 - (turn - turn.round()).abs() * 2.0;
    let edge = CORONA + (longest - CORONA) * closeness.powf(1.2) * breath;
    match spot.distance {
        ..MOON => None,
        ..RIM => Some(Ink::StarCore),
        distance => (distance <= edge).then_some(Ink::Star),
    }
}

fn blackhole(spot: &Spot, seconds: f32) -> Option<Ink> {
    const HORIZON: f32 = 0.3;
    const LIGHT_RING: f32 = 0.38;
    const PREY_ORBIT: f32 = 0.94;
    let prey_angle = seconds * 0.3;
    let (prey_x, prey_y) = (prey_angle.cos() * PREY_ORBIT, prey_angle.sin() * PREY_ORBIT);
    let to_prey = (spot.x - prey_x).hypot(spot.y - prey_y);
    match (spot.distance, to_prey) {
        (..HORIZON, _) => return None,
        (..LIGHT_RING, _) | (_, ..0.09) => return Some(Ink::StarCore),
        (_, ..0.19) => return Some(Ink::Star),
        (1.06.., _) => return None,
        _ => {}
    }
    let winding = 3.4 * (spot.distance / PREY_ORBIT).ln();
    let stream = (2.0 * (spot.angle - prey_angle + winding)).cos();
    let clump = (spot.angle * 3.0 - seconds * 2.2 / spot.distance + spot.distance * 9.0).sin();
    if stream > 0.45 + spot.distance * 0.25 {
        let is_hot = spot.distance < 0.5 && clump > 0.2;
        Some(if is_hot { Ink::StarCore } else { Ink::Star })
    } else {
        (stream > 0.1 && spot.is_grain && clump > -0.3).then_some(Ink::Star)
    }
}

fn swing(beat: f32) -> f32 {
    let phase = beat.rem_euclid(2.0);
    let progress = if phase < 1.0 { phase } else { 2.0 - phase };
    if progress < 0.5 {
        4.0 * progress.powi(3)
    } else {
        1.0 - (2.0 - 2.0 * progress).powi(3) / 2.0
    }
}
