use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use casyopea_sky::{Section, Settings};
use serde_json::Value;

use crate::reading::files::Files;
use crate::reading::{setting, user_home};

const FILE: &str = "casyopea/settings.toml";

pub fn load(files: &Files) -> Settings {
    parse(&files.toml(&file()))
}

pub fn save(settings: Settings) -> io::Result<()> {
    let path = file();
    write(&path, &format(settings))
        .map_err(|error| io::Error::other(format!("Could not save {}: {error}", path.display())))
}

fn write(path: &Path, content: &str) -> io::Result<()> {
    let folder = path.parent().filter(|folder| folder.is_absolute());
    fs::create_dir_all(folder.ok_or(ErrorKind::NotFound)?)?;
    fs::write(path, content)
}

fn parse(saved: &Value) -> Settings {
    let mut settings = Settings::default();
    for section in Section::all() {
        let name = saved[section.label()].as_str();
        let mut choices = section.choices().into_iter();
        if let Some(choice) = choices.find(|choice| Some(choice.name()) == name) {
            settings.choose(choice);
        }
    }
    settings
}

fn format(settings: Settings) -> String {
    Section::all()
        .map(|section| {
            let name = settings.of(section).name();
            format!("{} = \"{name}\"\n", section.label())
        })
        .collect()
}

fn file() -> PathBuf {
    ["XDG_CONFIG_HOME", "APPDATA"]
        .into_iter()
        .filter_map(setting)
        .map(PathBuf::from)
        .find(|folder| folder.is_absolute())
        .unwrap_or_else(|| user_home().join(".config"))
        .join(FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_settings_come_back() {
        for position in 0..4 {
            let mut settings = Settings::default();
            for section in Section::all() {
                let choices = section.choices();
                settings.choose(choices[position % choices.len()]);
            }
            let saved = toml::from_str(&format(settings)).expect("valid file");
            assert_eq!(parse(&saved), settings);
        }
    }

    #[test]
    fn unknown_choices_fall_back_to_the_default() {
        let saved = toml::from_str("hooks = \"moon\"\nskills = 7").expect("valid file");
        assert_eq!(parse(&saved), Settings::default());
    }
}
