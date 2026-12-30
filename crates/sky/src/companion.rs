use crate::burst::Burst;
use crate::canvas::{Canvas, Point};
use crate::setup::{Kind, Tier};
use crate::theme::Ink;

const SMALLEST: f32 = 2.2;
const SMALLEST_SPINNING: f32 = 2.5;
const SMALLEST_GLOWING: f32 = 3.8;
const RADIANS_PER_SECOND: f32 = 0.23;

pub fn companion_radius(largest: f32, tier: Tier) -> f32 {
    let size = match tier {
        Tier::Small => 0.8,
        Tier::Medium => 0.86,
        Tier::Large => 0.94,
        Tier::Frontier => 1.0,
    };
    (largest * size).max(SMALLEST)
}

pub fn draw_companion(
    canvas: &mut Canvas,
    center: Point,
    radius: f32,
    tier: Tier,
    seconds: f32,
    index: usize,
) {
    let spins = radius >= SMALLEST_SPINNING;
    let (rays, valley) = match tier {
        _ if !spins => (4, 0.36),
        Tier::Small => (4, 0.36),
        Tier::Medium => (5, 0.44),
        Tier::Large => (6, 0.44),
        Tier::Frontier => (8, 0.56),
    };
    let direction = if index.is_multiple_of(2) { -1.0 } else { 1.0 };
    let valley = radius * valley;
    let burst = Burst {
        rays,
        spin: if spins {
            seconds * RADIANS_PER_SECOND * direction + index as f32
        } else {
            0.0
        },
        valley,
        tips: (0..rays)
            .map(|ray| 0.94 + 0.06 * (seconds * 2.0 + ray as f32 * 2.4).sin())
            .map(|breath| radius * breath)
            .collect(),
        sharpness: 1.15,
        fullness: 1.0,
    };
    let core = if radius > SMALLEST_GLOWING {
        (valley * 0.62).max(1.0)
    } else {
        0.0
    };
    canvas.paint(center, radius, |dx, dy| {
        if dx.hypot(dy) <= core {
            Some(Ink::SubagentCore)
        } else {
            burst.covers(dx, dy).then_some(Ink::Body(Kind::Subagent))
        }
    });
}
