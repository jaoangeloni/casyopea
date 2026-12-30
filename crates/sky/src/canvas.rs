use std::f32::consts::TAU;

use crate::theme::Ink;

const DOTS_PER_CELL: usize = 8;
const FIRST_BRAILLE: u32 = 0x2800;
const BRAILLE_BITS: [u32; DOTS_PER_CELL] = [1, 8, 2, 16, 4, 32, 64, 128];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn around(self, angle: f32, radius: f32) -> Self {
        Self::new(self.x + angle.cos() * radius, self.y + angle.sin() * radius)
    }

    pub fn dot_center(self) -> Self {
        Self::new(self.x.floor() + 0.5, self.y.floor() + 0.5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub symbol: char,
    pub ink: Ink,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    cells: Vec<Option<Cell>>,
}

impl Grid {
    pub fn rows(&self) -> impl Iterator<Item = &[Option<Cell>]> {
        self.cells.chunks(self.width)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.cells.len() / self.width
    }
}

pub struct Canvas {
    width: usize,
    height: usize,
    backdrop: Vec<Option<Ink>>,
    dots: Vec<Option<Ink>>,
}

impl Canvas {
    pub fn new(columns: usize, rows: usize) -> Self {
        let (width, height) = (columns * 2, rows * 4);
        Self {
            width,
            height,
            backdrop: vec![None; width * height],
            dots: vec![None; width * height],
        }
    }

    pub fn center(&self) -> Point {
        Point::new(self.width as f32 / 2.0, self.height as f32 / 2.0)
    }

    pub fn at(&self, across: f32, down: f32) -> Point {
        Point::new(across * self.width as f32, down * self.height as f32)
    }

    pub fn speck(&mut self, at: Point, ink: Ink) {
        if let Some(index) = self.index(at) {
            self.backdrop[index] = Some(ink);
        }
    }

    pub fn dot(&mut self, at: Point, ink: Ink) {
        if let Some(index) = self.index(at) {
            self.dots[index] = Some(ink);
        }
    }

    pub fn track(&mut self, center: Point, radius: f32) {
        let specks = (radius * 1.25).round();
        for step in 0..specks as usize {
            let angle = step as f32 / specks * TAU;
            self.speck(center.around(angle, radius), Ink::Track);
        }
    }

    pub fn fill(&mut self, center: Point, reach: f32, ink: Ink, covers: impl Fn(f32, f32) -> bool) {
        self.paint(center, reach, |dx, dy| covers(dx, dy).then_some(ink));
    }

    pub fn paint(&mut self, center: Point, reach: f32, ink_at: impl Fn(f32, f32) -> Option<Ink>) {
        let (left, top) = (center.x - reach - 1.0, center.y - reach - 1.0);
        let side = (reach * 2.0 + 3.0) as usize;
        for row in 0..side {
            for column in 0..side {
                let dot = Point::new(left + column as f32, top + row as f32).dot_center();
                if let Some(ink) = ink_at(dot.x - center.x, dot.y - center.y) {
                    self.dot(dot, ink);
                }
            }
        }
    }

    pub fn grid(&self) -> Grid {
        let columns = self.width / 2;
        let cells = (0..columns * self.height / 4)
            .map(|cell| self.cell(cell % columns, cell / columns))
            .collect();
        Grid {
            width: columns,
            cells,
        }
    }

    fn cell(&self, column: usize, row: usize) -> Option<Cell> {
        let corner = row * 4 * self.width + column * 2;
        let index = |dot: usize| corner + dot / 2 * self.width + dot % 2;
        let front: [_; DOTS_PER_CELL] = std::array::from_fn(|dot| self.dots[index(dot)]);
        let back: [_; DOTS_PER_CELL] = std::array::from_fn(|dot| self.backdrop[index(dot)]);
        let is_free = front.iter().all(Option::is_none);
        let shown = if is_free { back } else { front };
        let pattern: u32 = (0..DOTS_PER_CELL)
            .filter(|&dot| shown[dot].is_some())
            .map(|dot| BRAILLE_BITS[dot])
            .sum();
        Some(Cell {
            ink: dominant(shown)?,
            symbol: char::from_u32(FIRST_BRAILLE + pattern)?,
        })
    }

    fn index(&self, at: Point) -> Option<usize> {
        let inside =
            at.x >= 0.0 && at.y >= 0.0 && at.x < self.width as f32 && at.y < self.height as f32;
        inside.then(|| at.y as usize * self.width + at.x as usize)
    }
}

fn dominant(inks: [Option<Ink>; DOTS_PER_CELL]) -> Option<Ink> {
    let votes = |ink: &Ink| inks.iter().flatten().filter(|other| *other == ink).count();
    inks.iter().flatten().copied().max_by_key(votes)
}
