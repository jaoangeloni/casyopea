use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

pub enum Key {
    Interrupt,
    Quit,
    Back,
    Pick(usize),
    Up,
    Down,
    Left,
    Right,
    Customize,
    Help,
}

impl Key {
    pub fn of(event: &KeyEvent) -> Option<Self> {
        if event.kind == KeyEventKind::Release {
            return None;
        }
        match event.code {
            KeyCode::Char('c' | 'C') if event.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(Self::Interrupt)
            }
            KeyCode::Char('h') if event.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(Self::Back)
            }
            KeyCode::Backspace => Some(Self::Back),
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => Some(Self::Quit),
            KeyCode::Char('c' | 'C') => Some(Self::Customize),
            KeyCode::Char('h' | 'H' | '?') => Some(Self::Help),
            KeyCode::Char(digit) => {
                let position = digit.to_digit(10)?.checked_sub(1)?;
                Some(Self::Pick(position as usize))
            }
            KeyCode::Up => Some(Self::Up),
            KeyCode::Down => Some(Self::Down),
            KeyCode::Left => Some(Self::Left),
            KeyCode::Right => Some(Self::Right),
            _ => None,
        }
    }
}
