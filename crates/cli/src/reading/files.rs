use std::cell::RefCell;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;

const LARGEST_FILE: u64 = 32_000_000;
const DEEPEST_FOLDER: usize = 4;

#[derive(Default)]
pub struct Files {
    unreadable: RefCell<Vec<PathBuf>>,
}

impl Files {
    pub fn json(&self, path: &Path) -> Value {
        self.parse(path, |text| serde_json::from_str(text).ok())
    }

    pub fn toml(&self, path: &Path) -> Value {
        self.parse(path, |text| toml::from_str(text).ok())
    }

    pub fn into_unreadable(self) -> Vec<PathBuf> {
        self.unreadable.into_inner()
    }

    fn parse(&self, path: &Path, parser: impl Fn(&str) -> Option<Value>) -> Value {
        let parsed = match read(path) {
            Ok(text) if text.trim().is_empty() => Some(Value::Null),
            Ok(text) => parser(&text),
            Err(error) if is_absent(&error) => Some(Value::Null),
            Err(_) => None,
        };
        parsed.unwrap_or_else(|| {
            self.unreadable.borrow_mut().push(path.to_owned());
            Value::Null
        })
    }
}

pub fn text(path: &Path) -> Option<String> {
    read(path).ok()
}

fn read(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > LARGEST_FILE {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut text = String::new();
    File::open(path)?
        .take(LARGEST_FILE)
        .read_to_string(&mut text)?;
    Ok(text)
}

fn is_absent(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

pub fn visible_entries(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| !name(path).starts_with('.'))
        .collect();
    paths.sort();
    paths
}

pub fn with_extension(folder: &Path, extension: &str) -> Vec<PathBuf> {
    visible_entries(folder)
        .into_iter()
        .filter(|path| path.is_file() && path.extension().is_some_and(|found| found == extension))
        .collect()
}

pub fn with_extension_deep(folder: &Path, extension: &str) -> Vec<PathBuf> {
    if folder.is_file() {
        return vec![folder.to_owned()];
    }
    fn search(folder: &Path, extension: &str, depth: usize) -> Vec<PathBuf> {
        let mut found = with_extension(folder, extension);
        if depth < DEEPEST_FOLDER {
            for entry in visible_entries(folder) {
                if entry.is_dir() {
                    found.extend(search(&entry, extension, depth + 1));
                }
            }
        }
        found
    }
    search(folder, extension, 0)
}

pub fn name(path: &Path) -> String {
    lossy(path.file_name())
}

pub fn stem(path: &Path) -> String {
    lossy(path.file_stem())
}

pub fn is_same(a: &Path, b: &Path) -> bool {
    resolved(a) == resolved(b)
}

pub fn resolved(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

pub fn project_root(folder: &Path) -> &Path {
    folder
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
        .unwrap_or(folder)
}

pub fn from_root_to<'a>(folder: &'a Path, root: &Path) -> Vec<&'a Path> {
    let mut folders: Vec<_> = folder
        .ancestors()
        .take_while(|ancestor| ancestor.starts_with(root))
        .collect();
    folders.reverse();
    folders
}

pub fn entry_of<'a>(projects: &'a Value, root: &Path) -> &'a Value {
    let native = root.to_string_lossy();
    let portable = native.replace('\\', "/");
    [native.as_ref(), &portable]
        .into_iter()
        .map(|key| &projects[key])
        .find(|project| project.is_object())
        .unwrap_or(&Value::Null)
}

fn lossy(name: Option<&std::ffi::OsStr>) -> String {
    name.unwrap_or_default().to_string_lossy().into_owned()
}
