use std::f32::consts::TAU;

use crate::canvas::{Canvas, Grid};
use crate::detail::Detail;
use crate::noise::noise;
use crate::orbit::Orbit;
use crate::panel::Panel;
use crate::setup::Setup;
use crate::shape::{Element, Shapes};
use crate::sun::{draw_sun, sun_radius};
use crate::theme::Ink;

const GAP: usize = 2;
const CELLS_PER_DUST: usize = 26;

#[derive(Clone, Debug)]
pub struct Scene {
    detail: Detail,
    pub panel: Panel,
    shapes: Shapes,
    orbits: Vec<Orbit>,
}

impl Scene {
    pub fn new(setup: &Setup, shapes: Shapes, detail: Detail) -> Self {
        Self {
            detail,
            panel: Panel::new(setup, detail),
            shapes,
            orbits: Orbit::all(setup, shapes, detail),
        }
    }

    pub fn detail(&self) -> Detail {
        self.detail
    }

    pub fn width(&self) -> usize {
        self.panel_left() + self.panel.width()
    }

    pub fn height(&self) -> usize {
        self.detail.height().max(self.panel.lines.len())
    }

    pub fn panel_left(&self) -> usize {
        self.detail.width() + GAP
    }

    pub fn panel_top(&self) -> usize {
        (self.height() - self.panel.lines.len()) / 2
    }

    pub fn frame(&self, seconds: f32) -> Grid {
        let mut canvas = Canvas::new(self.detail.width(), self.detail.height());
        self.draw_dust(&mut canvas, seconds);
        for orbit in &self.orbits {
            canvas.track(canvas.center(), orbit.radius);
        }
        let center = canvas.center();
        let radius = sun_radius(self.detail);
        let shape = self.shapes.of(Element::Star);
        draw_sun(&mut canvas, center, radius, shape, seconds);
        for orbit in &self.orbits {
            orbit.draw(&mut canvas, seconds);
        }
        canvas.grid()
    }

    fn draw_dust(&self, canvas: &mut Canvas, seconds: f32) {
        let specks = self.detail.width() * self.detail.height() / CELLS_PER_DUST;
        for speck in 0..specks as u32 {
            let [across, down, phase] = [0, 1, 2].map(|axis| noise(speck * 3 + axis));
            let blink = (seconds * 0.8 + phase * TAU).sin();
            if blink > -0.6 {
                let ink = if blink > 0.93 { Ink::Track } else { Ink::Dust };
                canvas.speck(canvas.at(across, down), ink);
            }
        }
    }
}
