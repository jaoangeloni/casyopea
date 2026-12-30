use casyopea_sky::{Detail, Host, Line, Scene, Setup, Shapes, Subagent, Tier};

const WIDEST_PANEL: usize = 67;

fn crowded_setup(count: usize, name: &str) -> Setup {
    let names = || (0..count).map(|index| format!("{name}-{index}")).collect();
    Setup {
        user: name.into(),
        model: name.into(),
        hooks: names(),
        skills: names(),
        subagents: vec![
            Subagent {
                name: name.into(),
                tier: Tier::default(),
            };
            count
        ],
        workflows: names(),
        plugins: names(),
        mcps: names(),
        ..Setup::new(Host::Claude)
    }
}

fn panel_text(scene: &Scene) -> String {
    let lines = scene.panel.lines.iter();
    let spans = lines.flat_map(|line| &line.0);
    spans.map(|span| span.text.as_str()).collect()
}

fn swatch_widths(scene: &Scene) -> Vec<usize> {
    let lines = scene.panel.lines.iter();
    let spans = lines.flat_map(|line| &line.0);
    spans
        .filter(|span| span.text.starts_with('⣿'))
        .map(|span| span.text.chars().count())
        .collect()
}

#[test]
fn panels_fit_beside_the_sky() {
    let names = [
        "a",
        "very-long-name-that-goes-on-and-on-and-on",
        "日本語スキル",
    ];
    for name in names {
        for count in [0, 1, 7, 90, 2000] {
            for detail in Detail::ALL {
                let scene = Scene::new(&crowded_setup(count, name), Shapes::default(), detail);
                assert!(scene.panel.lines.len() <= detail.height());
                assert!(scene.panel.width() <= WIDEST_PANEL, "{name} x{count}");
                let mut widths = scene.panel.lines.iter().map(Line::width);
                assert!(widths.all(|width| width == scene.panel.width()));
                assert!(
                    swatch_widths(&scene)
                        .windows(2)
                        .all(|pair| pair[0] == pair[1])
                );
            }
        }
    }
}

#[test]
fn hostile_names_cannot_control_the_terminal() {
    let scene = Scene::new(
        &crowded_setup(3, "\u{1b}[31mred\u{7}\u{202e}"),
        Shapes::default(),
        Detail::Normal,
    );
    let text = panel_text(&scene);
    assert!(text.contains("red-0"));
    assert!(!text.contains(|character: char| character.is_control() || character == '\u{202e}'));
}

#[test]
fn hidden_names_are_counted() {
    let scene = Scene::new(
        &crowded_setup(50, "skill"),
        Shapes::default(),
        Detail::Normal,
    );
    assert!(panel_text(&scene).contains("skill-4, skill-5, skill-6 +43"));
}

#[test]
fn frames_have_the_size_they_promise() {
    for detail in Detail::ALL {
        let scene = Scene::new(&crowded_setup(20, "item"), Shapes::default(), detail);
        let grid = scene.frame(12.5);
        assert_eq!(grid.width(), detail.width());
        assert_eq!(grid.height(), scene.height());
        assert!(grid.rows().all(|row| row.len() == detail.width()));
    }
}

#[test]
fn the_sky_moves() {
    let scene = Scene::new(&crowded_setup(5, "item"), Shapes::default(), Detail::Normal);
    assert_eq!(scene.frame(1.0), scene.frame(1.0));
    assert_ne!(scene.frame(1.0), scene.frame(2.0));
}
