use std::io::{self, Write};

use casyopea_sky::{Cell, Grid, Ink, Line, Palette, Scene, twinkle};
use crossterm::cursor::{
    MoveDown, MoveToColumn, MoveToNextLine, MoveUp, RestorePosition, SavePosition,
};
use crossterm::queue;
use crossterm::style::{Attribute, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate};

use crate::paint::Painter;

#[cfg(test)]
mod tests;

const NEXT_ROW: &str = "\r\n";

type Row<'a> = &'a [Option<Cell>];

pub struct Screen<W: Write> {
    out: W,
    painter: Painter,
    size: (u16, u16),
    shown: Option<Grid>,
    shown_star: Option<char>,
    used_rows: usize,
}

impl<W: Write> Screen<W> {
    pub fn new(out: W, painter: Painter, size: (u16, u16)) -> Self {
        Self {
            out,
            painter,
            size,
            shown: None,
            shown_star: None,
            used_rows: 0,
        }
    }

    pub fn restart(&mut self, size: (u16, u16), palette: Palette) {
        self.size = size;
        self.painter.switch_to(palette);
        self.shown = None;
        self.shown_star = None;
    }

    pub fn draw(&mut self, scene: &Scene, grid: Grid, seconds: f32) -> io::Result<()> {
        let (columns, rows) = (usize::from(self.size.0), usize::from(self.size.1));
        self.used_rows = scene.height().min(rows.saturating_sub(1));
        if self.used_rows == 0 {
            return Ok(());
        }

        queue!(self.out, BeginSynchronizedUpdate)?;
        let shown = self.shown.take();
        if shown.is_none() {
            queue!(
                self.out,
                Clear(ClearType::FromCursorDown),
                Print(NEXT_ROW.repeat(self.used_rows)),
                MoveUp(self.used_rows as u16)
            )?;
        }
        queue!(self.out, SavePosition)?;

        let blank = vec![None; grid.width()];
        let has_room_for_panel = scene.width() <= columns;
        for (index, (row, line)) in with_panel(scene, &grid).take(self.used_rows).enumerate() {
            let before = shown.as_ref().and_then(|grid| grid.rows().nth(index));
            self.draw_changes(&row[..row.len().min(columns)], before.unwrap_or(&blank))?;
            if shown.is_none()
                && has_room_for_panel
                && let Some(line) = line
            {
                self.draw_line(scene.panel_left(), line)?;
            }
            queue!(self.out, MoveToNextLine(1))?;
        }
        queue!(self.out, RestorePosition)?;
        if has_room_for_panel {
            self.draw_star_in_name(scene, seconds)?;
        }
        queue!(self.out, ResetColor, RestorePosition, EndSynchronizedUpdate)?;
        self.shown = Some(grid);
        self.out.flush()
    }

    pub fn leave(&mut self) -> io::Result<()> {
        queue!(self.out, Print(NEXT_ROW.repeat(self.used_rows)))?;
        self.out.flush()
    }

    fn draw_star_in_name(&mut self, scene: &Scene, seconds: f32) -> io::Result<()> {
        let star = twinkle(seconds);
        let Some(spot) = scene.panel.star_in_name else {
            return Ok(());
        };
        let row = scene.panel_top() + spot.row;
        if row >= self.used_rows || self.shown_star == Some(star) {
            return Ok(());
        }
        self.shown_star = Some(star);
        if row > 0 {
            queue!(self.out, MoveDown(row as u16))?;
        }
        queue!(
            self.out,
            MoveToColumn((scene.panel_left() + spot.column) as u16),
            SetForegroundColor(self.painter.color(Ink::Star)),
            Print(star)
        )
    }

    fn draw_line(&mut self, left: usize, line: &Line) -> io::Result<()> {
        queue!(self.out, MoveToColumn(left as u16))?;
        for span in &line.0 {
            if span.bold {
                queue!(self.out, SetAttribute(Attribute::Bold))?;
            }
            queue!(
                self.out,
                SetForegroundColor(self.painter.color(span.ink)),
                Print(&span.text),
                SetAttribute(Attribute::Reset)
            )?;
        }
        Ok(())
    }

    fn draw_changes(&mut self, row: Row, before: Row) -> io::Result<()> {
        let mut pen = None;
        let mut ink = None;
        for (x, (cell, old)) in row.iter().zip(before).enumerate() {
            if cell == old {
                continue;
            }
            if pen != Some(x) {
                queue!(self.out, MoveToColumn(x as u16))?;
            }
            if let Some(cell) = cell
                && ink != Some(cell.ink)
            {
                ink = Some(cell.ink);
                queue!(self.out, SetForegroundColor(self.painter.color(cell.ink)))?;
            }
            queue!(self.out, Print(cell.map_or(' ', |cell| cell.symbol)))?;
            pen = Some(x + 1);
        }
        Ok(())
    }
}

pub fn print_plain(out: &mut impl Write, scene: &Scene, grid: &Grid) -> io::Result<()> {
    for (row, line) in with_panel(scene, grid) {
        let sky: String = row
            .iter()
            .map(|cell| cell.map_or(' ', |cell| cell.symbol))
            .collect();
        let gap = " ".repeat(scene.panel_left() - row.len());
        let text: String = line
            .iter()
            .flat_map(|line| &line.0)
            .map(|span| span.text.as_str())
            .collect();
        writeln!(out, "{}", format!("{sky}{gap}{text}").trim_end())?;
    }
    Ok(())
}

fn with_panel<'a>(
    scene: &'a Scene,
    grid: &'a Grid,
) -> impl Iterator<Item = (Row<'a>, Option<&'a Line>)> {
    let top = scene.panel_top();
    (0..scene.height()).map(move |index| {
        let line = index
            .checked_sub(top)
            .and_then(|index| scene.panel.lines.get(index));
        (grid.rows().nth(index).unwrap_or_default(), line)
    })
}
