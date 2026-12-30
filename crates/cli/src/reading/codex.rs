use std::path::{Path, PathBuf};

use casyopea_sky::{Effort, Host, Setup, Tier};
use serde_json::{Map, Value};

use super::files::{
    Files, entry_of, from_root_to, is_same, name, project_root, visible_entries, with_extension,
};
use super::library::{
    AgentFile, Skill, prompts, skills, subagents, unique_by_name, unique_by_path,
};
use super::plugin::{Defaults, Plugin};
use super::{hooks, servers, user_home};

const INSTALLED_BY_ACCOUNT: &str = ".codex-remote-plugin-install.json";

struct Codex<'a> {
    files: &'a Files,
    home: PathBuf,
    folder: &'a Path,
    root: &'a Path,
    layers: Vec<PathBuf>,
    configs: Vec<Value>,
    plugins: Vec<Plugin>,
}

pub fn read(files: &Files, home: PathBuf, folder: &Path) -> Setup {
    Codex::open(files, home, folder).setup()
}

impl<'a> Codex<'a> {
    fn open(files: &'a Files, home: PathBuf, folder: &'a Path) -> Self {
        let root = project_root(folder);
        let user_config = files.toml(&home.join("config.toml"));
        let trust = &entry_of(&user_config["projects"], root)["trust_level"];
        let mut layers = vec![system_folder(), home.clone()];
        if *trust == "trusted" {
            let project = from_root_to(folder, root).into_iter();
            layers.extend(
                project
                    .map(|folder| folder.join(".codex"))
                    .filter(|layer| !is_same(layer, &home)),
            );
        }
        let configs = layers
            .iter()
            .map(|layer| files.toml(&layer.join("config.toml")))
            .collect();
        let mut codex = Self {
            files,
            home,
            folder,
            root,
            layers,
            configs,
            plugins: Vec::new(),
        };
        codex.plugins = codex.enabled_plugins();
        codex
    }

    fn setup(&self) -> Setup {
        let model = self.text("model");
        let skills = self.skills();
        let agents = self.agents();
        Setup {
            model: model.map_or("Default".into(), label),
            effort: self.text("model_reasoning_effort").and_then(Effort::parse),
            hooks: self.hooks(),
            skills: skills.into_iter().map(|skill| skill.name).collect(),
            subagents: subagents(agents, self.default_tier(model)),
            plugins: self.plugins.iter().map(|p| p.name.clone()).collect(),
            mcps: self.servers(),
            ..Setup::new(Host::Codex)
        }
    }

    fn strongest(&self, key: &str) -> &Value {
        self.configs
            .iter()
            .map(|config| &config[key])
            .rfind(|value| !value.is_null())
            .unwrap_or(&Value::Null)
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.strongest(key).as_str()
    }

    fn table(&self, key: &str) -> Value {
        let mut merged = Map::new();
        for table in self.configs.iter().filter_map(|c| c[key].as_object()) {
            merged.extend(table.clone());
        }
        Value::Object(merged)
    }

    fn enabled_plugins(&self) -> Vec<Plugin> {
        let choices = self.table("plugins");
        let is_on_by_default = choices["_default"]["enabled"] != false;
        self.layers
            .iter()
            .flat_map(|layer| visible_entries(&layer.join("plugins/cache")))
            .flat_map(|market| {
                visible_entries(&market)
                    .into_iter()
                    .map(move |p| (market.clone(), p))
            })
            .filter(|(market, plugin)| {
                let choice = &choices[format!("{}@{}", name(plugin), name(market))];
                match choice["enabled"].as_bool() {
                    Some(enabled) => enabled,
                    None => {
                        let is_installed =
                            choice.is_object() || plugin.join(INSTALLED_BY_ACCOUNT).exists();
                        is_installed && is_on_by_default
                    }
                }
            })
            .filter_map(|(_, plugin)| {
                let root = latest_version(&plugin)?;
                Some(Plugin {
                    name: name(&plugin),
                    manifest: self.files.json(&manifest_of(&root)?),
                    root,
                })
            })
            .collect()
    }

    fn skills(&self) -> Vec<Skill> {
        let shared = std::iter::once(user_home().as_path())
            .chain(from_root_to(self.folder, self.root))
            .map(|folder| folder.join(".agents/skills"))
            .collect::<Vec<_>>();
        let own = self.layers.iter().map(|layer| layer.join("skills"));
        let mut all: Vec<_> = shared
            .into_iter()
            .chain(own)
            .flat_map(|folder| skills(&folder, ""))
            .collect();
        all.extend(prompts(&self.home.join("prompts")));
        for plugin in &self.plugins {
            for folder in plugin.paths("skills", "skills", Defaults::Replaced) {
                all.extend(skills(&folder, &plugin.prefix()));
            }
        }
        let silenced = self.silenced_skills();
        unique_by_path(all)
            .into_iter()
            .filter(|skill| !silenced.iter().any(|choice| concerns(choice, skill)))
            .collect()
    }

    fn silenced_skills(&self) -> Vec<Value> {
        self.configs
            .iter()
            .filter_map(|config| config["skills"]["config"].as_array())
            .flatten()
            .filter(|choice| choice["enabled"] == false)
            .cloned()
            .collect()
    }

    fn agents(&self) -> Vec<AgentFile> {
        let files = self
            .layers
            .iter()
            .flat_map(|layer| with_extension(&layer.join("agents"), "toml"));
        let mut agents: Vec<_> = files
            .map(|path| self.files.toml(&path))
            .filter_map(|agent| agent_file(agent["name"].as_str()?, &agent))
            .collect();
        if let Some(entries) = self.table("agents").as_object() {
            let roles = entries.iter().filter(|(_, entry)| entry.is_object());
            agents.extend(roles.filter_map(|(name, role)| agent_file(name, role)));
        }
        unique_by_name(agents, |agent| &agent.name)
    }

    fn default_tier(&self, main_model: Option<&str>) -> Tier {
        let defaults = self.table("agents");
        let model = defaults["default_subagent_model"].as_str();
        let tier = model.and_then(Tier::of_model);
        tier.or_else(|| main_model.and_then(Tier::of_model))
            .unwrap_or_default()
    }

    fn hooks(&self) -> Vec<String> {
        let features = self.table("features");
        if features["hooks"] == false || features["codex_hooks"] == false {
            return Vec::new();
        }
        let files = self
            .layers
            .iter()
            .map(|layer| self.files.json(&layer.join("hooks.json")));
        let mut all: Vec<_> = files
            .flat_map(|file| hooks::names(&file["hooks"]))
            .collect();
        for config in &self.configs {
            all.extend(hooks::names(&config["hooks"]));
        }
        for plugin in &self.plugins {
            all.extend(plugin.hooks(self.files, Defaults::Replaced));
        }
        all
    }

    fn servers(&self) -> Vec<String> {
        let mut all = servers::names(&self.table("mcp_servers"));
        for plugin in &self.plugins {
            let usual = if plugin.root.join("mcp.json").is_file() {
                "mcp.json"
            } else {
                ".mcp.json"
            };
            all.extend(plugin.servers(self.files, usual, Defaults::Replaced));
        }
        unique_by_name(all, |name| name)
    }
}

fn agent_file(name: &str, fields: &Value) -> Option<AgentFile> {
    fields["description"].as_str()?;
    Some(AgentFile {
        name: name.to_owned(),
        model: fields["model"].as_str().map(Into::into),
    })
}

fn concerns(choice: &Value, skill: &Skill) -> bool {
    match choice["path"].as_str() {
        Some(path) => is_same(Path::new(path), &skill.path),
        None => choice["name"] == skill.name.as_str(),
    }
}

fn latest_version(plugin: &Path) -> Option<PathBuf> {
    visible_entries(plugin)
        .into_iter()
        .filter(|version| manifest_of(version).is_some())
        .max_by_key(|version| {
            let name = name(version);
            name.split('.')
                .map(|part| part.parse::<u32>().unwrap_or(0))
                .collect::<Vec<_>>()
        })
}

fn manifest_of(root: &Path) -> Option<PathBuf> {
    [".codex-plugin/plugin.json", "plugin.json"]
        .map(|manifest| root.join(manifest))
        .into_iter()
        .find(|manifest| manifest.is_file())
}

fn system_folder() -> PathBuf {
    PathBuf::from(if cfg!(windows) {
        r"C:\ProgramData\OpenAI\Codex"
    } else {
        "/etc/codex"
    })
}

fn label(model: &str) -> String {
    let mut label = String::new();
    for (index, part) in model.split('-').enumerate() {
        let is_name = part.starts_with(|first: char| first.is_ascii_alphabetic());
        if index > 0 {
            label.push(if is_name { ' ' } else { '-' });
        }
        match part {
            "gpt" => label.push_str("GPT"),
            _ => {
                let mut characters = part.chars();
                label.extend(characters.next().map(|first| first.to_ascii_uppercase()));
                label.push_str(characters.as_str());
            }
        }
    }
    label
}
