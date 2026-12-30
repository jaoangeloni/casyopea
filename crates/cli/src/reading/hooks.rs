use serde_json::Value;

const SCRIPT_EXTENSIONS: [&str; 9] = ["sh", "bash", "py", "js", "mjs", "cjs", "ts", "rb", "ps1"];

pub fn names(events: &Value) -> Vec<String> {
    let Some(events) = events.as_object() else {
        return Vec::new();
    };
    events
        .iter()
        .flat_map(|(event, groups)| {
            let groups = groups.as_array().into_iter().flatten();
            groups
                .filter_map(|group| group["hooks"].as_array())
                .flatten()
                .map(|hook| script_name(hook).unwrap_or(event).to_owned())
        })
        .collect()
}

fn script_name(hook: &Value) -> Option<&str> {
    hook["command"]
        .as_str()?
        .split(|character: char| character.is_whitespace() || "'\"".contains(character))
        .map(|word| word.trim_end_matches([';', ')']))
        .filter(|word| is_plain_path(word))
        .filter_map(|path| path.rsplit(['/', '\\']).next()?.rsplit_once('.'))
        .find(|(_, extension)| SCRIPT_EXTENSIONS.contains(extension))
        .map(|(name, _)| name)
}

fn is_plain_path(word: &str) -> bool {
    let is_allowed =
        |character: char| character.is_alphanumeric() || "/\\._-~:${}".contains(character);
    !word.contains("://") && word.chars().all(is_allowed)
}
