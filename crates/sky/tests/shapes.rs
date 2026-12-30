use casyopea_sky::{
    Body, Canvas, Detail, Element, Form, Grid, Host, Kind, Layout, Scene, Setup, Shape, Shapes,
    Subagent, Tier,
};

const FIRST_BRAILLE: u32 = 0x2800;
const DOTS_IN_A_CELL: [(usize, usize); 8] = [
    (0, 0),
    (0, 1),
    (0, 2),
    (1, 0),
    (1, 1),
    (1, 2),
    (0, 3),
    (1, 3),
];
const ROUNDING: f32 = 0.5;

fn one_of_each() -> Setup {
    let names = || vec!["github".to_owned()];
    Setup {
        hooks: names(),
        skills: names(),
        subagents: vec![Subagent {
            name: "scout".into(),
            tier: Tier::default(),
        }],
        workflows: names(),
        plugins: names(),
        mcps: names(),
        ..Setup::new(Host::Claude)
    }
}

fn moments() -> impl Iterator<Item = f32> {
    (0..200).map(|moment| moment as f32 * 0.07)
}

fn every_form() -> impl Iterator<Item = (Shape, Body, Form)> {
    let shapes = Kind::ALL.into_iter().flat_map(|kind| {
        let shapes = Element::Body(kind).shapes().iter();
        shapes.map(move |&shape| (kind, shape))
    });
    shapes.flat_map(|(kind, shape)| {
        let mut shapes = Shapes::default();
        shapes.choose(Element::Body(kind), shape);
        let body = Body {
            kind,
            index: 3,
            tier: Tier::Frontier,
            initial: 'W',
            logo: None,
        };
        Detail::ALL.into_iter().flat_map(move |detail| {
            let body = body.clone();
            (0..)
                .map_while(move |step| {
                    let layout = Layout::seats(std::slice::from_ref(&body), shapes, detail, step)?;
                    match layout {
                        Layout::Seats(seats) => seats.into_iter().next(),
                        Layout::Belt { .. } => None,
                    }
                })
                .map(move |seat| (shape, seat.body, seat.form))
        })
    })
}

fn picture(body: &Body, form: Form, seconds: f32) -> Grid {
    let mut canvas = Canvas::new(20, 10);
    let center = canvas.center().dot_center();
    body.draw(&mut canvas, center, form, seconds);
    canvas.grid()
}

fn reach(grid: &Grid) -> f32 {
    let middle = |cells: usize, dots: usize| (cells * dots / 2) as f32;
    let (center_x, center_y) = (middle(grid.width(), 2), middle(grid.height(), 4));
    let mut farthest: f32 = 0.0;
    for (row, cells) in grid.rows().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            let pattern = cell.map_or(0, |cell| u32::from(cell.symbol) - FIRST_BRAILLE);
            for (bit, (x, y)) in DOTS_IN_A_CELL.into_iter().enumerate() {
                if pattern >> bit & 1 == 1 {
                    let dx = (column * 2 + x) as f32 - center_x;
                    let dy = (row * 4 + y) as f32 - center_y;
                    farthest = farthest.max(dx.abs()).max(dy.abs());
                }
            }
        }
    }
    farthest
}

#[test]
fn every_choice_changes_the_sky() {
    let setup = one_of_each();
    for element in Element::ALL {
        let mut skies: Vec<[Grid; 3]> = Vec::new();
        for &shape in element.shapes() {
            let mut shapes = Shapes::default();
            shapes.choose(element, shape);
            let scene = Scene::new(&setup, shapes, Detail::Normal);
            let sky = [0.0, 0.6, 1.3].map(|seconds| scene.frame(seconds));
            assert!(!skies.contains(&sky), "{shape:?}");
            skies.push(sky);
        }
    }
}

#[test]
fn shapes_stay_within_the_room_they_ask_for() {
    for (shape, body, form) in every_form() {
        let farthest = moments()
            .map(|seconds| reach(&picture(&body, form, seconds)))
            .fold(0.0, f32::max);
        let room = form.radius() + ROUNDING;
        assert!(farthest <= room, "{shape:?} {form:?}: {farthest} of {room}");
    }
}

#[test]
fn every_drawn_shape_moves() {
    let is_drawn = |form: &Form| matches!(form, Form::Animation(_) | Form::Sketch(_));
    for (shape, body, form) in every_form().filter(|(_, _, form)| is_drawn(form)) {
        let first = picture(&body, form, 0.0);
        let mut later = moments().map(|seconds| picture(&body, form, seconds));
        assert!(later.any(|picture| picture != first), "{shape:?} {form:?}");
    }
}
