use crate::canvas::{Canvas, Point};
use crate::theme::Ink;

#[derive(Debug, PartialEq, Eq)]
pub struct Bitmap {
    rows: Vec<&'static str>,
}

impl Bitmap {
    pub fn parse(art: &'static str) -> Self {
        Self {
            rows: art.lines().filter(|row| !row.is_empty()).collect(),
        }
    }

    pub fn radius(&self) -> f32 {
        self.width().max(self.rows.len()) as f32 / 2.0
    }

    pub fn draw(&self, canvas: &mut Canvas, center: Point, ink: impl Fn(char) -> Option<Ink>) {
        let left = (center.x - self.width() as f32 / 2.0).round();
        let top = (center.y - self.rows.len() as f32 / 2.0).round();
        for (y, row) in self.rows.iter().enumerate() {
            for (x, mark) in row.chars().enumerate() {
                if let Some(ink) = ink(mark) {
                    canvas.dot(Point::new(left + x as f32, top + y as f32), ink);
                }
            }
        }
    }

    fn width(&self) -> usize {
        self.rows.iter().map(|row| row.len()).max().unwrap_or(0)
    }
}
