use casyopea_sky::{Ink, Line, Panel, Section};

const KEY_WIDTH: usize = 9;
const WIDEST_STRETCH: usize = 8;

#[derive(Clone, Copy)]
pub enum Side {
    Setup,
    Settings(Section),
    Help,
}

pub fn keys(side: Side, width_above: usize) -> Panel {
    let hints: &[_] = match side {
        Side::Setup => &[("C", "Customize"), ("H", "Help"), ("Q", "Quit")],
        Side::Settings(_) => &[("↑ ↓", "Move"), ("← →", "Pick"), ("Backspace", "Back")],
        Side::Help => &[("Backspace", "Back")],
    };
    let narrowest: usize = hints
        .iter()
        .map(|(key, label)| button(key, label, 0).width())
        .sum();
    let spare = width_above
        .checked_sub(narrowest)
        .filter(|spare| *spare <= WIDEST_STRETCH)
        .unwrap_or(0);
    let buttons = hints.iter().enumerate().map(|(index, (key, label))| {
        let share = (spare + index) / hints.len();
        button(key, label, share)
    });
    buttons.reduce(Panel::beside).unwrap_or_default()
}

pub fn help() -> Panel {
    let title = Line::default().bold("Help", Ink::Star);
    let keys = vec![fact("C", "Customize"), fact("H", "Help")];
    let sky = vec![
        fact("Star", "Main agent"),
        fact("Orbits", "Its setup"),
        fact("Dots", "Crowded orbit"),
    ];
    Panel::framed(title, vec![keys, sky])
}

fn button(key: &str, label: &str, spare: usize) -> Panel {
    let before = " ".repeat(1 + spare / 2);
    let after = " ".repeat(1 + spare.div_ceil(2));
    let hint = Line::default()
        .bold(format!("{before}{key} "), Ink::Star)
        .plain(format!("{label}{after}"), Ink::Muted);
    Panel::boxed(vec![hint], Ink::Track)
}

fn fact(label: &str, value: &str) -> Line {
    Line::default()
        .bold(format!("{label:KEY_WIDTH$}"), Ink::Star)
        .plain(value, Ink::Text)
}

#[cfg(test)]
mod tests {
    use casyopea_sky::{Detail, Host, Picker, Settings, Setup};

    use super::*;

    const SMALL_TERMINAL_ROWS: usize = 24;
    const COLUMNS_BESIDE_A_COMPACT_SKY: usize = 42;

    #[test]
    fn everything_fits_in_a_small_terminal() {
        let sections: Vec<_> = Section::all().collect();
        let picker = |focus| Picker {
            settings: Settings::default(),
            sections: &sections,
            focus,
            fitting_details: &[Detail::Compact],
        };
        let settings = sections.iter().map(|&focus| {
            let panel = picker(focus).panel();
            (Side::Settings(focus), panel)
        });
        for (side, panel) in settings.chain([(Side::Help, help())]) {
            let keys = keys(side, panel.width());
            assert!(panel.lines.len() + keys.lines.len() < SMALL_TERMINAL_ROWS);
            assert!(panel.width() <= COLUMNS_BESIDE_A_COMPACT_SKY);
            assert_eq!(keys.width(), panel.width());
        }
    }

    #[test]
    fn the_keys_end_where_a_compact_setup_ends() {
        let mut setup = Setup::new(Host::Claude);
        for names in [vec![], vec!["one".to_owned()]] {
            setup.hooks = names.clone();
            setup.skills = names.clone();
            setup.plugins = names;
            let width = Panel::new(&setup, Detail::Compact).width();
            assert_eq!(keys(Side::Setup, width).width(), width);
        }
    }
}
