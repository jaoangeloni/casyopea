use std::path::{Path, PathBuf};

use casyopea_sky::{Effort, Host, Setup, Tier};
use serde_json::Value;

use super::files::{Files, entry_of, from_root_to, is_same, project_root, stem, with_extension};
use super::library::{
    AgentFile, Skill, agents, commands, skill_in, skills, subagents, unique_by_name,
};
use super::plugin::{Defaults, Plugin};
use super::{hooks, servers, setting, user_home};

const FAMILIES: [&str; 4] = ["haiku", "sonnet", "opus", "fable"];
const FIRST_VERSION_WITH_OWN_EFFORT: [u32; 2] = [5, 5];

struct Claude<'a> {
    files: &'a Files,
    home: PathBuf,
    root: &'a Path,
    project_folders: Vec<PathBuf>,
    state: Value,
    user_settings: Value,
    project_settings: Vec<Value>,
    managed_settings: Vec<Value>,
    plugins: Vec<Plugin>,
}

pub fn read(files: &Files, home: PathBuf, folder: &Path) -> Setup {
    Claude::open(files, home, folder).setup()
}

impl<'a> Claude<'a> {
    fn open(files: &'a Files, home: PathBuf, folder: &'a Path) -> Self {
        let root = project_root(folder);
        let state_folder = match setting("CLAUDE_CONFIG_DIR") {
            Some(_) => home.clone(),
            None => user_home(),
        };
        let project_folders: Vec<_> = from_root_to(folder, root)
            .into_iter()
            .map(|folder| folder.join(".claude"))
            .filter(|folder| !is_same(folder, &home))
            .collect();
        let project_files = project_folders.iter().flat_map(|folder| {
            ["settings.json", "settings.local.json"].map(|file| folder.join(file))
        });
        let managed = managed_folder();
        let managed_files = std::iter::once(managed.join("managed-settings.json"))
            .chain(with_extension(&managed.join("managed-settings.d"), "json"));
        let mut claude = Self {
            files,
            root,
            state: files.json(&state_folder.join(".claude.json")),
            user_settings: files.json(&home.join("settings.json")),
            project_settings: project_files.map(|path| files.json(&path)).collect(),
            managed_settings: managed_files.map(|path| files.json(&path)).collect(),
            plugins: Vec::new(),
            project_folders,
            home,
        };
        claude.plugins = claude.enabled_plugins();
        claude
    }

    fn setup(&self) -> Setup {
        let model = self.model();
        let tier = model.as_deref().and_then(Tier::of_model);
        let skills = self.skills();
        let agents = self.agents();
        Setup {
            model: model.as_deref().map_or("Default".into(), label),
            effort: self.effort(model.as_deref()),
            hooks: self.hooks(),
            skills: skills.into_iter().map(|skill| skill.name).collect(),
            subagents: subagents(agents, tier.unwrap_or_default()),
            workflows: self.workflows(),
            plugins: self.plugins.iter().map(|p| p.name.clone()).collect(),
            mcps: self.servers(),
            ..Setup::new(Host::Claude)
        }
    }

    fn settings(&self) -> impl Iterator<Item = &Value> {
        std::iter::once(&self.user_settings)
            .chain(&self.project_settings)
            .chain(&self.managed_settings)
    }

    fn strongest(&self, key: &str) -> &Value {
        self.settings()
            .map(|settings| &settings[key])
            .filter(|value| !value.is_null())
            .last()
            .unwrap_or(&Value::Null)
    }

    fn variable(&self, name: &str) -> Option<String> {
        setting(name).or_else(|| {
            let saved = self.settings().filter_map(|s| s["env"][name].as_str());
            saved.last().map(Into::into)
        })
    }

    fn folders(&self) -> impl Iterator<Item = PathBuf> {
        [managed_folder().join(".claude"), self.home.clone()]
            .into_iter()
            .chain(self.project_folders.clone())
    }

    fn enabled_plugins(&self) -> Vec<Plugin> {
        let mut choices = serde_json::Map::new();
        for enabled in self
            .settings()
            .filter_map(|s| s["enabledPlugins"].as_object())
        {
            choices.extend(enabled.clone());
        }
        let installed = self
            .files
            .json(&self.home.join("plugins/installed_plugins.json"));
        choices
            .into_iter()
            .filter(|(_, enabled)| *enabled != false)
            .filter_map(|(id, _)| {
                let root = installed["plugins"][&id]
                    .as_array()?
                    .iter()
                    .filter_map(|record| record["installPath"].as_str())
                    .map(PathBuf::from)
                    .find(|path| path.is_dir())?;
                Some(Plugin {
                    name: id.split('@').next().unwrap_or(&id).to_owned(),
                    manifest: self.files.json(&root.join(".claude-plugin/plugin.json")),
                    root,
                })
            })
            .collect()
    }

    fn model(&self) -> Option<String> {
        self.variable("ANTHROPIC_MODEL")
            .or_else(|| self.strongest("model").as_str().map(Into::into))
    }

    fn effort(&self, model: Option<&str>) -> Option<Effort> {
        let named = |value: &Value| value.as_str().and_then(Effort::parse);
        self.variable("CLAUDE_CODE_EFFORT_LEVEL")
            .and_then(|name| Effort::parse(&name))
            .or_else(|| {
                let closer = self.project_settings.iter().chain(&self.managed_settings);
                closer
                    .rev()
                    .map(|settings| &settings["effortLevel"])
                    .find_map(named)
            })
            .or_else(|| saved_effort(self.strongest("modelSettings"), model?))
            .or_else(|| {
                let version = version(model?);
                let is_older =
                    !version.is_empty() && version.as_slice() < &FIRST_VERSION_WITH_OWN_EFFORT[..];
                is_older.then(|| named(&self.user_settings["effortLevel"]))?
            })
    }

    fn skills(&self) -> Vec<Skill> {
        let own = self.folders().flat_map(|folder| {
            let mut found = skills(&folder.join("skills"), "");
            found.extend(skills(&folder.join("skills/synced"), ""));
            found.extend(commands(&folder.join("commands"), ""));
            found
        });
        let bundled = self.plugins.iter().flat_map(plugin_skills);
        let all = unique_by_name(own.chain(bundled).collect(), |skill| &skill.name);
        let overrides = self.strongest("skillOverrides");
        all.into_iter()
            .filter(|skill| overrides[&skill.name] != "off")
            .collect()
    }

    fn agents(&self) -> Vec<AgentFile> {
        let own = self
            .folders()
            .flat_map(|folder| agents(&folder.join("agents"), ""));
        let bundled = self.plugins.iter().flat_map(|plugin| {
            let folders = plugin.paths("agents", "agents", Defaults::Replaced);
            let found = folders.iter().map(|path| agents(path, &plugin.prefix()));
            found.flatten().collect::<Vec<_>>()
        });
        unique_by_name(own.chain(bundled).collect(), |agent| &agent.name)
    }

    fn hooks(&self) -> Vec<String> {
        let names = |settings: &Value| hooks::names(&settings["hooks"]);
        if *self.strongest("disableAllHooks") == true {
            return Vec::new();
        }
        if *self.strongest("allowManagedHooksOnly") == true {
            return self.managed_settings.iter().flat_map(names).collect();
        }
        let bundled = self
            .plugins
            .iter()
            .flat_map(|plugin| plugin.hooks(self.files, Defaults::Kept));
        self.settings().flat_map(names).chain(bundled).collect()
    }

    fn workflows(&self) -> Vec<String> {
        if *self.strongest("disableWorkflows") == true {
            return Vec::new();
        }
        let own = self
            .folders()
            .map(|folder| (folder.join("workflows"), String::new()));
        let bundled = self.plugins.iter().flat_map(|plugin| {
            let folders = plugin.paths("workflows", "workflows", Defaults::Replaced);
            folders.into_iter().map(|path| (path, plugin.prefix()))
        });
        let names = own.chain(bundled).flat_map(|(folder, prefix)| {
            let scripts = with_extension(&folder, "js").into_iter();
            scripts.map(move |path| format!("{prefix}{}", stem(&path)))
        });
        unique_by_name(names.collect(), |name| name)
    }

    fn servers(&self) -> Vec<String> {
        let managed = self.files.json(&managed_folder().join("managed-mcp.json"));
        if managed.is_object() {
            return servers::names_in_file(&managed);
        }
        let project = entry_of(&self.state["projects"], self.root);
        let shared = self.files.json(&self.root.join(".mcp.json"));
        let mut all = servers::names(&self.state["mcpServers"]);
        all.extend(servers::names(&project["mcpServers"]));
        all.extend(servers::names_in_file(&shared));
        for plugin in &self.plugins {
            all.extend(plugin.servers(self.files, ".mcp.json", Defaults::Kept));
        }
        for settings in &self.managed_settings {
            all.extend(servers::names(&settings["managedMcpServers"]));
        }
        all.extend(strings(&self.state["claudeAiMcpEverConnected"]));

        let mut refused = strings(&project["disabledMcpServers"]);
        refused.extend(strings(&project["disabledMcpjsonServers"]));
        for settings in self.settings() {
            refused.extend(strings(&settings["disabledMcpjsonServers"]));
            let denied = settings["deniedMcpServers"]
                .as_array()
                .into_iter()
                .flatten();
            refused.extend(denied.filter_map(|entry| entry["serverName"].as_str().map(Into::into)));
        }
        unique_by_name(all, |name| name)
            .into_iter()
            .filter(|name| !refused.contains(name))
            .collect()
    }
}

fn plugin_skills(plugin: &Plugin) -> Vec<Skill> {
    let prefix = plugin.prefix();
    let folders = plugin.paths("skills", "skills", Defaults::Kept);
    let mut found: Vec<_> = folders
        .iter()
        .flat_map(|folder| skills(folder, &prefix))
        .collect();
    if found.is_empty() {
        found.extend(skill_in(&plugin.root, &prefix));
    }
    for path in plugin.paths("commands", "commands", Defaults::Replaced) {
        found.extend(commands(&path, &prefix));
    }
    found
}

fn managed_folder() -> PathBuf {
    let folder = if cfg!(windows) {
        r"C:\Program Files\ClaudeCode"
    } else {
        "/etc/claude-code"
    };
    PathBuf::from(folder)
}

fn saved_effort(models: &Value, model: &str) -> Option<Effort> {
    let family = family(model)?;
    let exact = model.split('[').next().unwrap_or(model);
    let (_, settings) = models
        .as_object()?
        .iter()
        .filter(|(name, _)| name.contains(family))
        .max_by_key(|(name, _)| (name.as_str() == exact, version(name)))?;
    Effort::parse(settings["effortLevel"].as_str()?)
}

fn label(model: &str) -> String {
    let Some(family) = family(model) else {
        return model.to_owned();
    };
    let version: Vec<_> = version(model).iter().map(ToString::to_string).collect();
    let (initial, rest) = family.split_at(1);
    format!("{}{rest} {}", initial.to_uppercase(), version.join("."))
        .trim_end()
        .to_owned()
}

fn family(model: &str) -> Option<&'static str> {
    FAMILIES.into_iter().find(|family| model.contains(family))
}

fn version(model: &str) -> Vec<u32> {
    let parts = model.split(|character: char| !character.is_ascii_alphanumeric());
    let number = |part: &str| part.parse().ok().filter(|_| part.len() <= 2);
    parts
        .map(number)
        .skip_while(Option::is_none)
        .map_while(|number| number)
        .collect()
}

fn strings(list: &Value) -> Vec<String> {
    let entries = list.as_array().into_iter().flatten();
    entries
        .filter_map(|entry| entry.as_str().map(Into::into))
        .collect()
}
