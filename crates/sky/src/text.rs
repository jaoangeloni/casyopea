use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn shorten(text: &str, widest: usize) -> String {
    let text = printable(text);
    if text.width() < widest {
        return text;
    }
    let mut short = String::new();
    for character in text.chars() {
        if short.width() + character.width().unwrap_or(0) >= widest {
            break;
        }
        short.push(character);
    }
    short + "…"
}

pub fn printable(text: &str) -> String {
    const ESCAPE: char = '\u{1b}';
    let mut clean = String::new();
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character == ESCAPE {
            characters.by_ref().find(char::is_ascii_alphabetic);
        } else if character.width().is_some_and(|width| width > 0) {
            clean.push(character);
        }
    }
    clean
}

pub fn server_name(name: &str) -> &str {
    let name = name
        .strip_prefix("claude.ai ")
        .or_else(|| name.strip_prefix("claude_ai_"))
        .unwrap_or(name);
    name.strip_prefix("plugin:")
        .and_then(|scoped| scoped.split_once(':'))
        .map_or(name, |(_, server)| server)
}
