use casyopea_sky::{
    Detail, Element, Form, Host, Kind, Layout, Orbit, Seat, Setup, Shapes, Subagent, Tier,
    sun_radius,
};

const LARGEST_CROWD: usize = 1500;
const ROUNDING: f32 = 0.01;

fn setup_with(kind: Kind, count: usize) -> Setup {
    let names = (0..count).map(|index| format!("item-{index}")).collect();
    let mut setup = Setup::new(Host::Claude);
    match kind {
        Kind::Skill => setup.skills = names,
        Kind::Plugin => setup.plugins = names,
        Kind::Mcp => setup.mcps = names,
        _ => setup.hooks = names,
    }
    setup
}

fn full_setup(count: usize) -> Setup {
    let names = || (0..count).map(|index| format!("item-{index}")).collect();
    let subagent = Subagent {
        name: "scout".into(),
        tier: Tier::Frontier,
    };
    Setup {
        hooks: names(),
        skills: names(),
        subagents: vec![subagent; count],
        workflows: names(),
        plugins: names(),
        mcps: names(),
        ..Setup::new(Host::Claude)
    }
}

fn every_shape() -> [Shapes; 4] {
    std::array::from_fn(|option| {
        let mut shapes = Shapes::default();
        for element in Element::ALL {
            let options = element.shapes();
            shapes.choose(element, options[option % options.len()]);
        }
        shapes
    })
}

fn every_combination() -> Vec<Shapes> {
    Element::ALL
        .into_iter()
        .fold(vec![Shapes::default()], |combinations, element| {
            let choose = |shapes: &Shapes| {
                let shapes = *shapes;
                element.shapes().iter().map(move |&shape| {
                    let mut shapes = shapes;
                    shapes.choose(element, shape);
                    shapes
                })
            };
            combinations.iter().flat_map(choose).collect()
        })
}

fn every_look() -> impl Iterator<Item = (Shapes, Detail)> {
    every_shape()
        .into_iter()
        .flat_map(|shapes| Detail::ALL.map(|detail| (shapes, detail)))
}

fn crowds() -> impl Iterator<Item = (Orbit, usize)> {
    let kinds = [Kind::Hook, Kind::Skill, Kind::Plugin, Kind::Mcp];
    let counts = || (1..100).step_by(3).chain((100..LARGEST_CROWD).step_by(211));
    every_shape().into_iter().flat_map(move |shapes| {
        kinds.into_iter().flat_map(move |kind| {
            Detail::ALL.into_iter().flat_map(move |detail| {
                counts().map(move |count| {
                    let mut orbits = Orbit::all(&setup_with(kind, count), shapes, detail);
                    (orbits.remove(0), count)
                })
            })
        })
    })
}

#[test]
fn everyone_gets_a_seat() {
    for (orbit, count) in crowds() {
        if let Layout::Seats(seats) = &orbit.layout {
            assert_eq!(seats.len(), count);
        }
    }
}

#[test]
fn seats_never_need_more_than_the_whole_orbit() {
    for (orbit, count) in crowds() {
        if let Layout::Seats(seats) = &orbit.layout {
            let needed: f32 = seats.iter().map(Seat::width).sum();
            let available = orbit.radius * std::f32::consts::TAU;
            assert!(needed <= available + ROUNDING, "{count} seats");
        }
    }
}

#[test]
fn neighbouring_orbits_never_touch() {
    for count in [1, 3, 8, 20, 45, 90, 300, 1500] {
        let setup = full_setup(count);
        for (shapes, detail) in every_look() {
            let mut edge = sun_radius(detail);
            for orbit in Orbit::all(&setup, shapes, detail) {
                let half = orbit.layout.radius();
                assert!(
                    orbit.radius - half >= edge - ROUNDING,
                    "{shapes:?} {detail:?} x{count}"
                );
                edge = orbit.radius + half;
            }
        }
    }
}

#[test]
fn orbits_move_apart_before_shapes_become_dots() {
    let orbits = Orbit::all(
        &setup_with(Kind::Skill, 42),
        Shapes::default(),
        Detail::Normal,
    );
    let Layout::Seats(seats) = &orbits[0].layout else {
        panic!("42 skills need no belt");
    };
    assert!(seats.iter().all(|seat| !matches!(seat.form, Form::Dot)));
}

#[test]
fn everyday_setups_stay_inside_the_sky() {
    let setups = [1, 5, 14].map(full_setup);
    for shapes in every_combination() {
        for detail in Detail::ALL {
            for setup in &setups {
                let last = Orbit::all(setup, shapes, detail).pop();
                let edge = last.map_or(0.0, |orbit| orbit.radius + orbit.layout.radius());
                assert!(
                    edge <= detail.radius() + ROUNDING,
                    "{shapes:?} {detail:?} x{}: {edge}",
                    setup.skills.len()
                );
            }
        }
    }
}

#[test]
fn empty_kinds_have_no_orbit() {
    assert!(Orbit::all(&Setup::new(Host::Codex), Shapes::default(), Detail::Normal).is_empty());
}
