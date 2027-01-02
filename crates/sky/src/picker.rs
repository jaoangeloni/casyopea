use crate::body::Body;
use crate::canvas::{Canvas, Cell, Grid, Point};
use crate::detail::Detail;
use crate::logo::Logo;
use crate::panel::{Line, Panel, Span};
use crate::seating::Layout;
use crate::settings::{Choice, Section, Settings};
use crate::setup::{Kind, Tier};
use crate::shape::{Element, Shape, Shapes};
use crate::sun::draw_sun;
use crate::theme::Ink;

const WIDTH: usize = 38;
const WIDTH_OF_TILES: usize = 36;
const SAMPLE_HEIGHT: usize = 4;
const SAMPLE_SECONDS: f32 = 0.6;
const STAR_RADIUS: f32 = 6.8;
const FAMOUS_SERVER: &str = "figma";

pub struct Picker<'a> {
    pub settings: Settings,
    pub sections: &'a [Section],
    pub focus: Section,
    pub fitting_details: &'a [Detail],
}

impl Picker<'_> {
    pub fn panel(&self) -> Panel {
        let title = Line::default().bold("Customize", Ink::Star);
        let (shapes, general): (Vec<Section>, Vec<_>) = self
            .sections
            .iter()
            .partition(|section| matches!(section, Section::Shape(_)));
        let rows = |sections: Vec<Section>| {
            let rows = sections.into_iter().flat_map(|section| self.rows(section));
            rows.collect()
        };
        Panel::framed(title, vec![rows(general), rows(shapes)])
    }

    pub fn available(&self, section: Section) -> Vec<Choice> {
        let mut choices = section.choices();
        choices.retain(|choice| self.is_available(*choice));
        choices
    }

    fn is_available(&self, choice: Choice) -> bool {
        match choice {
            Choice::Detail(detail) => self.fitting_details.contains(&detail),
            Choice::Host(_) | Choice::Palette(_) | Choice::Shape(..) => true,
        }
    }

    fn rows(&self, section: Section) -> Vec<Line> {
        let (title, chosen) = (section.title(), self.settings.of(section).title());
        let gap = " ".repeat(WIDTH - title.len() - chosen.len());
        if section != self.focus {
            let line = Line::default().plain(title, Ink::Muted);
            return vec![line.plain(gap + &chosen, Ink::Text)];
        }
        let title = Line::default()
            .bold(title, self.ink_of(section))
            .bold(gap + &chosen, Ink::Text);
        let choices = section.choices();
        let width = WIDTH_OF_TILES / choices.len();
        let tiles = choices.into_iter().map(|choice| {
            let content = self.sample(section, choice, width - 2);
            let is_chosen = choice == self.settings.of(section);
            let ink = if is_chosen {
                self.ink_of(section)
            } else {
                Ink::Track
            };
            Panel::boxed(content, ink)
        });
        let margin = Panel {
            lines: vec![Line::default().plain(" ", Ink::Track); SAMPLE_HEIGHT + 2],
            star_in_name: None,
        };
        let tiles = tiles.fold(margin, Panel::beside);
        std::iter::once(title).chain(tiles.lines).collect()
    }

    fn sample(&self, section: Section, choice: Choice, width: usize) -> Vec<Line> {
        let span = |cell: &Option<Cell>| Span {
            text: cell.map_or(' ', |cell| cell.symbol).into(),
            ink: cell.map_or(Ink::Track, |cell| self.ink_in_sample(section, choice, cell)),
            bold: false,
        };
        let grid = draw(choice, width);
        let rows = grid
            .rows()
            .map(|cells| Line(cells.iter().map(span).collect()));
        rows.collect()
    }

    fn ink_in_sample(&self, section: Section, choice: Choice, cell: Cell) -> Ink {
        if !self.is_available(choice) {
            return Ink::Track;
        }
        let is_chosen = choice == self.settings.of(section);
        match section {
            Section::Palette => cell.ink,
            _ if !is_chosen => Ink::Muted,
            Section::Detail => self.ink_of(section),
            Section::Host | Section::Shape(_) => cell.ink,
        }
    }

    fn ink_of(&self, section: Section) -> Ink {
        match section {
            Section::Shape(Element::Body(kind)) => Ink::Body(kind),
            _ => Ink::Star,
        }
    }
}

fn draw(choice: Choice, width: usize) -> Grid {
    let mut canvas = Canvas::new(width, SAMPLE_HEIGHT);
    let center = canvas.center();
    match choice {
        Choice::Host(host) => {
            if let Some(logo) = Logo::named(host.handle()) {
                logo.draw(&mut canvas, center);
            }
        }
        Choice::Detail(detail) => {
            let radius = detail.pick(3.8, 7.0);
            canvas.track(center, radius);
            canvas.fill(center, radius / 2.5, Ink::Text, |x, y| {
                x.hypot(y) <= radius / 2.5
            });
        }
        Choice::Palette(palette) => {
            for (column, element) in Element::ALL.into_iter().enumerate() {
                let middle = Point::new(column as f32 * 2.0 + 1.0, center.y);
                let ink = Ink::Swatch(palette, element);
                canvas.fill(middle, 4.0, ink, |x, y| x.abs() < 1.0 && y.abs() < 4.0);
            }
        }
        Choice::Shape(Element::Star, shape) => {
            draw_sun(&mut canvas, center, STAR_RADIUS, shape, SAMPLE_SECONDS);
        }
        Choice::Shape(Element::Body(kind), shape) => draw_body(&mut canvas, kind, shape),
    }
    canvas.grid()
}

fn draw_body(canvas: &mut Canvas, kind: Kind, shape: Shape) {
    let body = Body {
        kind,
        index: 0,
        tier: Tier::default(),
        initial: 'A',
        logo: Logo::named(FAMOUS_SERVER).filter(|_| shape == Shape::Logo),
    };
    let mut shapes = Shapes::default();
    shapes.choose(Element::Body(kind), shape);
    let center = canvas.center().dot_center();
    if let Some(Layout::Seats(seats)) = Layout::seats(&[body], shapes, Detail::Normal, 0) {
        seats[0]
            .body
            .draw(canvas, center, seats[0].form, SAMPLE_SECONDS);
    }
}
