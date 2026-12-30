use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use super::files::Files;
use super::{hooks, servers};

pub struct Plugin {
    pub name: String,
    pub root: PathBuf,
    pub manifest: Value,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Defaults {
    Kept,
    Replaced,
}

impl Plugin {
    pub fn prefix(&self) -> String {
        format!("{}:", self.name)
    }

    pub fn paths(&self, key: &str, usual: &str, defaults: Defaults) -> Vec<PathBuf> {
        let declared = self.declared(key);
        let mut paths = Vec::new();
        if defaults == Defaults::Kept || declared.is_empty() {
            paths.push(self.root.join(usual));
        }
        for path in declared.iter().filter_map(Value::as_str) {
            paths.extend(self.inside(path).filter(|path| !paths.contains(path)));
        }
        paths
    }

    pub fn hooks(&self, files: &Files, defaults: Defaults) -> Vec<String> {
        self.contents(files, "hooks", "hooks/hooks.json", defaults)
            .iter()
            .flat_map(|file| match &file["hooks"] {
                Value::Null => hooks::names(file),
                events => hooks::names(events),
            })
            .collect()
    }

    pub fn servers(&self, files: &Files, usual: &str, defaults: Defaults) -> Vec<String> {
        self.contents(files, "mcpServers", usual, defaults)
            .iter()
            .flat_map(servers::names_in_file)
            .map(|server| format!("plugin:{}:{server}", self.name))
            .collect()
    }

    fn contents(&self, files: &Files, key: &str, usual: &str, defaults: Defaults) -> Vec<Value> {
        let paths = self.paths(key, usual, defaults).into_iter();
        let inline = self.declared(key).iter().filter(|entry| entry.is_object());
        paths
            .map(|path| files.json(&path))
            .chain(inline.cloned())
            .collect()
    }

    fn declared(&self, key: &str) -> &[Value] {
        match &self.manifest[key] {
            Value::Null => &[],
            Value::Array(entries) => entries,
            entry => std::slice::from_ref(entry),
        }
    }

    fn inside(&self, path: &str) -> Option<PathBuf> {
        let mut inside = self.root.clone();
        for component in Path::new(path).components() {
            match component {
                Component::Normal(name) => inside.push(name),
                Component::CurDir => {}
                _ => return None,
            }
        }
        Some(inside)
    }
}
