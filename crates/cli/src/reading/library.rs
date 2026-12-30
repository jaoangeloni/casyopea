use std::collections::HashSet;
use std::path::{Path, PathBuf};

use casyopea_sky::{Subagent, Tier};

use super::files::{self, resolved, stem, visible_entries, with_extension, with_extension_deep};
use super::frontmatter::{self, Fields};

pub struct Skill {
    pub name: String,
    pub path: PathBuf,
}

pub struct AgentFile {
    pub name: String,
    pub model: Option<String>,
}

pub fn skills(folder: &Path, prefix: &str) -> Vec<Skill> {
    let entries = visible_entries(folder).into_iter();
    entries
        .filter_map(|entry| skill_in(&entry, prefix))
        .collect()
}

pub fn skill_in(folder: &Path, prefix: &str) -> Option<Skill> {
    let path = folder.join("SKILL.md");
    let fields = frontmatter::parse(&files::text(&path)?);
    let name = filled(&fields, "name").unwrap_or_else(|| files::name(folder));
    Some(Skill {
        name: format!("{prefix}{name}"),
        path,
    })
}

pub fn commands(folder: &Path, prefix: &str) -> Vec<Skill> {
    let paths = with_extension_deep(folder, "md").into_iter();
    paths
        .map(|path| {
            let inner = path.strip_prefix(folder).unwrap_or(&path);
            let folders = inner.parent().into_iter().flatten();
            let namespace: String = folders
                .map(|folder| format!("{}:", folder.to_string_lossy()))
                .collect();
            command(&path, &format!("{prefix}{namespace}"))
        })
        .collect()
}

pub fn prompts(folder: &Path) -> Vec<Skill> {
    let paths = with_extension(folder, "md").into_iter();
    paths.map(|path| command(&path, "")).collect()
}

fn command(path: &Path, prefix: &str) -> Skill {
    Skill {
        name: format!("{prefix}{}", stem(path)),
        path: path.to_owned(),
    }
}

pub fn agents(folder: &Path, prefix: &str) -> Vec<AgentFile> {
    let paths = with_extension_deep(folder, "md").into_iter();
    paths
        .filter_map(|path| {
            let mut fields = frontmatter::parse(&files::text(&path)?);
            let name = filled(&fields, "name")?;
            filled(&fields, "description")?;
            Some(AgentFile {
                name: format!("{prefix}{name}"),
                model: fields.remove("model").filter(|model| model != "inherit"),
            })
        })
        .collect()
}

pub fn unique_by_name<T>(items: Vec<T>, name: impl Fn(&T) -> &str) -> Vec<T> {
    let mut seen = HashSet::new();
    let mut unique: Vec<_> = items
        .into_iter()
        .rev()
        .filter(|item| seen.insert(name(item).to_owned()))
        .collect();
    unique.reverse();
    unique
}

pub fn unique_by_path(skills: Vec<Skill>) -> Vec<Skill> {
    let mut seen = HashSet::new();
    skills
        .into_iter()
        .filter(|skill| seen.insert(resolved(&skill.path)))
        .collect()
}

pub fn subagents(files: Vec<AgentFile>, fallback: Tier) -> Vec<Subagent> {
    files
        .into_iter()
        .map(|file| Subagent {
            tier: file
                .model
                .as_deref()
                .and_then(Tier::of_model)
                .unwrap_or(fallback),
            name: file.name,
        })
        .collect()
}

fn filled(fields: &Fields, key: &str) -> Option<String> {
    fields.get(key).filter(|value| !value.is_empty()).cloned()
}
