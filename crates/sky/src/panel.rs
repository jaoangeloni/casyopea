use unicode_width::UnicodeWidthStr;

use crate::detail::Detail;
use crate::setup::{Kind, Setup};
use crate::text::{server_name, shorten};
use crate::theme::Ink;
use crate::twinkle::twinkle;

const APP_NAME_AROUND_STAR: [&str; 2] = ["casy", "pea"];
const APP_NAME_WIDTH: usize = APP_NAME_AROUND_STAR[0].len() + 1 + APP_NAME_AROUND_STAR[1].len();
const LABEL_WIDTH: usize = 13;
const LIST_WIDTH: usize = 37;
const LINES_OF_NAMES: usize = 2;
const NARROWEST_SETUP: usize = 31;
const LONGEST_NAME: usize = 24;
const LONGEST_VALUE: usize = 44;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub ink: Ink,
    pub bold: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line(pub Vec<Span>);

#[derive(Clone, Debug, Default)]
pub struct Panel {
    pub lines: Vec<Line>,
    pub star_in_name: Option<Spot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub row: usize,
    pub column: usize,
}

impl Line {
    pub fn width(&self) -> usize {
        self.0.iter().map(|span| span.text.width()).sum()
    }

    pub fn plain(mut self, text: impl Into<String>, ink: Ink) -> Self {
        self.0.push(Span {
            text: text.into(),
            ink,
            bold: false,
        });
        self
    }

    pub fn bold(mut self, text: impl Into<String>, ink: Ink) -> Self {
        self = self.plain(text, ink);
        if let Some(span) = self.0.last_mut() {
            span.bold = true;
        }
        self
    }
}

impl Panel {
    pub fn new(setup: &Setup, detail: Detail) -> Self {
        let user = shorten(&setup.user, LONGEST_NAME);
        let title = Line::default()
            .bold(user, Ink::Star)
            .plain("@", Ink::Muted)
            .bold(setup.host.handle(), Ink::Star);
        let facts = facts(setup, detail);
        let mut bodies = Vec::new();
        for kind in Kind::ALL {
            let names = setup.names(kind);
            if !names.is_empty() {
                bodies.extend(section(setup, kind, &names, detail));
                bodies.extend((detail == Detail::Normal).then(Line::default));
            }
        }
        if detail == Detail::Compact {
            bodies.push(Line::default());
        }
        let width = inner_width(&title, facts.iter().chain(&bodies));
        bodies.push(swatches(setup, width.max(NARROWEST_SETUP)));
        Self::framed(title, vec![facts, bodies])
    }

    pub fn framed(title: Line, groups: Vec<Vec<Line>>) -> Self {
        let width = inner_width(&title, groups.iter().flatten());
        let rule = "─".repeat(width - title.width() - 1);
        let mut top = Line::default().plain("╭─ ", Ink::Track);
        top.0.extend(title.0);
        let mut lines = vec![top.plain(format!(" {rule}╮"), Ink::Track)];
        for (index, group) in groups.into_iter().enumerate() {
            if index > 0 {
                let rule = "─".repeat(width + 2);
                lines.push(Line::default().plain(format!("├{rule}┤"), Ink::Track));
            }
            lines.extend(group.into_iter().map(|line| {
                let gap = " ".repeat(width - line.width());
                let mut framed = Line::default().plain("│ ", Ink::Track);
                framed.0.extend(line.0);
                framed.plain(format!("{gap} │"), Ink::Track)
            }));
        }
        let rule = "─".repeat(width - APP_NAME_WIDTH - 1);
        let [before_star, after_star] = APP_NAME_AROUND_STAR;
        let bottom = Line::default()
            .plain(format!("╰{rule} "), Ink::Track)
            .plain(before_star, Ink::Muted);
        let star_in_name = Spot {
            row: lines.len(),
            column: bottom.width(),
        };
        let bottom = bottom
            .plain(twinkle(0.0).to_string(), Ink::Star)
            .plain(after_star, Ink::Muted)
            .plain(" ─╯", Ink::Track);
        lines.push(bottom);
        Self {
            lines,
            star_in_name: Some(star_in_name),
        }
    }

    pub fn boxed(content: Vec<Line>, ink: Ink) -> Self {
        let rule = "─".repeat(content.first().map_or(0, Line::width));
        let mut lines = vec![Line::default().plain(format!("╭{rule}╮"), ink)];
        lines.extend(content.into_iter().map(|line| {
            let mut boxed = Line::default().plain("│", ink);
            boxed.0.extend(line.0);
            boxed.plain("│", ink)
        }));
        lines.push(Line::default().plain(format!("╰{rule}╯"), ink));
        Self {
            lines,
            star_in_name: None,
        }
    }

    pub fn beside(mut self, right: Self) -> Self {
        for (line, more) in self.lines.iter_mut().zip(right.lines) {
            line.0.extend(more.0);
        }
        self
    }

    pub fn width(&self) -> usize {
        self.lines.iter().map(Line::width).max().unwrap_or(0)
    }
}

fn inner_width<'a>(title: &Line, lines: impl Iterator<Item = &'a Line>) -> usize {
    let narrowest = title.width().max(APP_NAME_WIDTH) + 2;
    lines.map(Line::width).fold(narrowest, usize::max)
}

fn facts(setup: &Setup, detail: Detail) -> Vec<Line> {
    let model = match setup.effort {
        Some(effort) if detail != Detail::Compact => format!("{}, {}", setup.model, effort.name()),
        _ => setup.model.clone(),
    };
    vec![fact("model", &model)]
}

fn fact(label: &str, value: &str) -> Line {
    Line::default()
        .bold(format!("{label:LABEL_WIDTH$}"), Ink::Star)
        .plain(shorten(value, LONGEST_VALUE), Ink::Text)
}

fn section(setup: &Setup, kind: Kind, names: &[&str], detail: Detail) -> Vec<Line> {
    let count_width = count_width(setup);
    let names: Vec<_> = names.iter().map(|name| display_name(kind, name)).collect();
    let (mut rows, hidden) = match detail {
        Detail::Compact => (Vec::new(), 0),
        Detail::Normal => wrap(&names),
    };
    if hidden > 0
        && let Some(last) = rows.last_mut()
    {
        *last = format!("{} +{hidden}", last.trim_end_matches(','));
    }

    let mut rows = rows.into_iter();
    let head = Line::default()
        .bold(format!("{:LABEL_WIDTH$}", kind.label()), Ink::Body(kind))
        .plain(format!("{:<count_width$}", names.len()), Ink::Text)
        .plain(rows.next().unwrap_or_default(), Ink::Muted);
    let indent = " ".repeat(LABEL_WIDTH + count_width);
    let rest = rows.map(|row| Line::default().plain(format!("{indent}{row}"), Ink::Muted));
    std::iter::once(head).chain(rest).collect()
}

fn count_width(setup: &Setup) -> usize {
    let largest = Kind::ALL.map(|kind| setup.names(kind).len());
    let digits = largest
        .iter()
        .max()
        .map_or(1, |most| most.to_string().len());
    (digits + 2).max(4)
}

fn swatches(setup: &Setup, width: usize) -> Line {
    let kinds = Kind::ALL.into_iter();
    let bodies = kinds.filter(|&kind| !setup.names(kind).is_empty());
    let inks: Vec<_> = std::iter::once(Ink::Star)
        .chain(bodies.map(Ink::Body))
        .collect();
    let swatch = "⣿".repeat(width.div_ceil(inks.len()));
    inks.into_iter()
        .fold(Line::default(), |line, ink| line.plain(&swatch, ink))
}

fn wrap(names: &[String]) -> (Vec<String>, usize) {
    let mut lines = Vec::new();
    let mut next = 0;
    while next < names.len() && lines.len() < LINES_OF_NAMES {
        let is_last_line = lines.len() + 1 == LINES_OF_NAMES;
        let mut line = String::new();
        while next < names.len() {
            let remaining = names.len() - next - 1;
            let separator = if remaining > 0 { ", " } else { "" };
            let piece = format!("{}{separator}", names[next]);
            let counter = if is_last_line && remaining > 0 {
                format!(" +{remaining}").len()
            } else {
                0
            };
            if !line.is_empty() && line.width() + piece.trim_end().width() + counter > LIST_WIDTH {
                break;
            }
            line.push_str(&piece);
            next += 1;
        }
        lines.push(line.trim_end().to_owned());
    }
    (lines, names.len() - next)
}

fn display_name(kind: Kind, name: &str) -> String {
    let name = match kind {
        Kind::Mcp => server_name(name),
        _ => name,
    };
    shorten(name, LONGEST_NAME)
}
