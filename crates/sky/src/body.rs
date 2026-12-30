use crate::animation::Animation;
use crate::canvas::{Canvas, Point};
use crate::companion::draw_companion;
use crate::letter::draw_letter;
use crate::logo::Logo;
use crate::setup::{Kind, Tier};
use crate::sketch::Sketch;
use crate::theme::Ink;

#[derive(Clone, Debug)]
pub struct Body {
    pub kind: Kind,
    pub index: usize,
    pub tier: Tier,
    pub initial: char,
    pub logo: Option<&'static Logo>,
}

#[derive(Clone, Copy, Debug)]
pub enum Form {
    Animation(&'static Animation),
    Sketch(&'static Sketch),
    Companion { radius: f32 },
    Logo(&'static Logo),
    Initial,
    Plus,
    Chip,
    Dot,
}

impl Form {
    pub fn radius(self) -> f32 {
        match self {
            Self::Animation(animation) => animation.radius(),
            Self::Sketch(sketch) => sketch.radius,
            Self::Companion { radius } => radius,
            Self::Logo(_) => 4.5,
            Self::Initial => 3.5,
            Self::Plus | Self::Chip => 1.5,
            Self::Dot => 0.5,
        }
    }
}

impl Body {
    pub fn ink(&self) -> Ink {
        self.logo
            .map_or(Ink::Body(self.kind), |logo| Ink::Brand(logo.color()))
    }

    pub fn draw(&self, canvas: &mut Canvas, at: Point, form: Form, seconds: f32) {
        let ink = self.ink();
        match form {
            Form::Animation(animation) => {
                let frame = animation.frame(seconds, self.index);
                frame.draw(canvas, at, |mark| (mark == '#').then_some(ink));
            }
            Form::Sketch(sketch) => sketch.draw(canvas, at, ink, seconds, self.index),
            Form::Companion { radius } => {
                draw_companion(canvas, at, radius, self.tier, seconds, self.index);
            }
            Form::Logo(logo) => logo.draw(canvas, at),
            Form::Initial => draw_letter(canvas, at, self.initial, ink),
            Form::Plus => canvas.fill(at, 1.0, ink, |dx, dy| dx.abs() + dy.abs() < 1.5),
            Form::Chip => canvas.fill(at, 1.0, ink, |dx, dy| dx.abs().max(dy.abs()) < 1.5),
            Form::Dot => canvas.dot(at, ink),
        }
    }
}
