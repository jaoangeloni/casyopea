use std::f32::consts::{PI, TAU};

use crate::canvas::{Canvas, Point};
use crate::noise::noise;
use crate::theme::Ink;

#[derive(Debug)]
pub struct Sketch {
    pub radius: f32,
    draw: fn(&mut Brush),
}

struct Brush<'a> {
    canvas: &'a mut Canvas,
    at: Point,
    ink: Ink,
    seconds: f32,
    index: usize,
}

pub static DEBRIS: Sketch = Sketch {
    radius: 3.5,
    draw: debris,
};
pub static ORBITER: Sketch = Sketch {
    radius: 5.0,
    draw: orbiter,
};
pub static PULSAR: Sketch = Sketch {
    radius: 4.2,
    draw: pulsar,
};
pub static PHASES: Sketch = Sketch {
    radius: 3.6,
    draw: phases,
};
pub static SWIRL: Sketch = Sketch {
    radius: 4.5,
    draw: swirl,
};
pub static PHOBOS: Sketch = Sketch {
    radius: 3.2,
    draw: phobos,
};

impl Sketch {
    pub fn draw(&self, canvas: &mut Canvas, at: Point, ink: Ink, seconds: f32, index: usize) {
        (self.draw)(&mut Brush {
            canvas,
            at,
            ink,
            seconds,
            index,
        });
    }
}

impl Brush<'_> {
    fn turn(&self, radians_per_second: f32) -> f32 {
        self.seconds * radians_per_second + self.index as f32
    }

    fn fill(&mut self, reach: f32, covers: impl Fn(f32, f32) -> bool) {
        self.canvas.fill(self.at, reach, self.ink, covers);
    }

    fn disc(&mut self, angle: f32, distance: f32, radius: f32) {
        let (x, y) = (angle.cos() * distance, angle.sin() * distance);
        self.fill(distance + radius, |dx, dy| (dx - x).hypot(dy - y) <= radius);
    }
}

fn debris(brush: &mut Brush) {
    const PIECES: u32 = 6;
    const LARGE_PIECES: u32 = 2;
    let turn = brush.turn(0.5);
    for piece in 0..PIECES {
        let angle = turn + noise(piece * 2 + 5) * TAU;
        let distance = 1.0 + noise(piece * 2 + 6) * 2.4;
        let radius = if piece < LARGE_PIECES { 1.0 } else { 0.55 };
        brush.disc(angle, distance, radius);
    }
}

fn orbiter(brush: &mut Brush) {
    const PLANET: f32 = 2.6;
    const ORBIT: f32 = 4.0;
    let moon = brush.at.around(brush.turn(1.4), ORBIT).dot_center();
    brush.fill(PLANET, |dx, dy| dx.hypot(dy) <= PLANET);
    brush.at = moon;
    brush.fill(1.0, |dx, dy| dx.abs() + dy.abs() < 1.5);
}

fn pulsar(brush: &mut Brush) {
    const TEETH: f32 = 6.0;
    let direction = if brush.index.is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let spin = brush.seconds * 0.5 * direction;
    brush.fill(PULSAR.radius, |dx, dy| {
        let distance = dx.hypot(dy);
        let turn = (dy.atan2(dx) - spin) / TAU * TEETH;
        let is_tooth = (turn - turn.round()).abs() < 0.24;
        distance > 1.2 && (distance < 3.0 || (is_tooth && distance <= PULSAR.radius))
    });
}

fn phases(brush: &mut Brush) {
    let phase = (brush.seconds * 0.35 + brush.index as f32 * 0.2).fract();
    brush.fill(PHASES.radius, |dx, dy| {
        let distance = dx.hypot(dy);
        let limb = (PHASES.radius.powi(2) - dy * dy).max(0.0).sqrt();
        let shadow = (phase * TAU).cos() * limb;
        let is_lit = if phase < 0.5 {
            dx >= shadow
        } else {
            dx <= -shadow
        };
        let is_outline = distance > 2.9 && (dx + dy).rem_euclid(2.0) == 0.0;
        distance <= PHASES.radius && (is_lit || is_outline)
    });
}

fn swirl(brush: &mut Brush) {
    const GRAINS: usize = 13;
    let turn = brush.turn(1.1);
    brush.disc(0.0, 0.0, 1.5);
    for arm in [0.0, PI] {
        for grain in 0..GRAINS {
            let along = grain as f32 / (GRAINS - 1) as f32;
            brush.disc(
                turn + arm - along * 3.4,
                1.8 + along * 2.4,
                0.95 - along * 0.5,
            );
        }
    }
}

fn phobos(brush: &mut Brush) {
    let (sin, cos) = brush.turn(0.5).sin_cos();
    brush.fill(PHOBOS.radius, |dx, dy| {
        let (x, y) = (dx * cos + dy * sin, dy * cos - dx * sin);
        let is_crater = (x + 1.2).hypot(y + 0.5) <= 1.05 || (x - 1.4).hypot(y - 0.6) <= 0.7;
        x.hypot(y * 1.22) <= PHOBOS.radius && !is_crater
    });
}
