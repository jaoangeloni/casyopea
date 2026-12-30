use std::collections::HashMap;

const FENCE: &str = "---";
const BLOCK_MARKERS: [&str; 6] = [">", ">-", ">+", "|", "|-", "|+"];

pub type Fields = HashMap<String, String>;

pub fn parse(text: &str) -> Fields {
    let mut fields = Fields::new();
    let mut current = None;
    for line in fenced_lines(text) {
        if line.starts_with(char::is_whitespace) {
            if let Some(value) = current.as_ref().and_then(|key| fields.get_mut(key)) {
                append(value, line.trim());
            }
        } else if let Some((key, value)) = line.split_once(':') {
            let value = value.trim();
            let value = if BLOCK_MARKERS.contains(&value) {
                ""
            } else {
                unquoted(value)
            };
            fields.insert(key.to_owned(), value.to_owned());
            current = Some(key.to_owned());
        }
    }
    fields
}

fn fenced_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    let is_fenced = lines.next().is_some_and(|line| line.trim_end() == FENCE);
    lines.take_while(move |line| is_fenced && line.trim_end() != FENCE)
}

fn append(value: &mut String, line: &str) {
    if !value.is_empty() && !line.is_empty() {
        value.push(' ');
    }
    value.push_str(line);
}

fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(value)
}
