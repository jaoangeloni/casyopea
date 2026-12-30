use std::path::PathBuf;
use std::process::{self, Command, Output};
use std::{env, fs};

struct Home {
    root: PathBuf,
}

impl Home {
    fn new(name: &str) -> Self {
        let root = env::temp_dir().join(format!("casyopea-{}-{name}", process::id()));
        let home = Self { root };
        fs::create_dir_all(home.root.join("project/.git")).expect("project folder");
        home
    }

    fn with(self, path: &str, content: &str) -> Self {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().expect("parent folder")).expect("folders");
        fs::write(
            path,
            content.replace("$HOME", &self.root.to_string_lossy().replace('\\', "/")),
        )
        .expect("file");
        self
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in("project", args)
    }

    fn run_in(&self, folder: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_casyopea"))
            .args(args)
            .current_dir(self.root.join(folder))
            .env_clear()
            .env("HOME", &self.root)
            .env("USERPROFILE", &self.root)
            .env("USER", "ana")
            .output()
            .expect("casyopea runs")
    }

    fn panel(&self, args: &[&str]) -> String {
        self.panel_in("project", args)
    }

    fn panel_in(&self, folder: &str, args: &[&str]) -> String {
        let output = self.run_in(folder, args);
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).expect("text")
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn assert_shows(panel: &str, expected: &[&str]) {
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let panel = words(panel);
    for expected in expected {
        assert!(panel.contains(expected), "missing {expected:?} in {panel}");
    }
}

fn claude_home(name: &str) -> Home {
    Home::new(name)
        .with(
            ".claude/settings.json",
            r#"{
              "model": "claude-fable-5-2[1m]",
              "modelSettings": { "claude-fable-5-2": { "effortLevel": "high" } },
              "env": { "TOKEN": "secret-env" },
              "permissions": { "allow": ["Bash(secret-rule)", "Read"], "deny": ["Write"] },
              "enabledPlugins": { "kit@market": true, "missing@market": true, "off@market": false },
              "hooks": {
                "Stop": [{ "hooks": [
                  { "command": "curl -H secret-header https://example.com" },
                  { "command": "~/bin/notify.sh secret-argument" },
                  { "command": "curl https://bot:secret-password@status.example.sh/ping" }
                ] }]
              }
            }"#,
        )
        .with(
            ".claude.json",
            r#"{
              "mcpServers": { "github": { "headers": { "Authorization": "secret-header" } }, "off": {} },
              "projects": { "$HOME/project": {
                "mcpServers": { "internal": { "env": { "KEY": "secret-key" } } },
                "disabledMcpServers": ["off"]
              } }
            }"#,
        )
        .with(
            ".claude/plugins/installed_plugins.json",
            r#"{ "plugins": { "kit@market": [{ "installPath": "$HOME/kit" }] } }"#,
        )
        .with(
            "kit/.claude-plugin/plugin.json",
            r#"{ "hooks": "./hooks/custom.json", "mcpServers": { "stripe": {} } }"#,
        )
        .with(
            "kit/hooks/custom.json",
            r#"{ "hooks": { "PreToolUse": [{ "hooks": [{ "command": "node guard.js" }] }] } }"#,
        )
        .with("kit/skills/ship/SKILL.md", "---\nname: ship\n---\n")
        .with(
            ".claude/skills/review/SKILL.md",
            "---\nname: review\ndescription: >\n  Reads the diff\n  and comments.\n---\n",
        )
        .with(".claude/commands/git/commit.md", "Commit everything.")
        .with(".claude/agents/scout.md", "---\nname: scout\ndescription: Looks around\nmodel: haiku\n---\n")
}

#[test]
fn draws_a_claude_setup() {
    let panel = claude_home("claude").panel(&[]);
    assert_shows(
        &panel,
        &[
            "ana@claude",
            "model Fable 5.2, high",
            "hooks 4 Stop, notify, Stop, guard",
            "skills 3 review, git:commit, kit:ship",
            "subagents 1 scout",
            "plugins 1 kit",
            "mcps 3 github, internal, stripe",
        ],
    );
}

#[test]
fn finds_what_claude_keeps_in_less_usual_places() {
    let home = Home::new("claude-places")
        .with(
            ".claude/settings.json",
            r#"{
              "env": { "ANTHROPIC_MODEL": "us.anthropic.claude-opus-5-6-v1:0" },
              "enabledPlugins": { "kit@market": true, "solo@market": true },
              "skillOverrides": { "muted": "off" },
              "deniedMcpServers": [{ "serverName": "denied" }]
            }"#,
        )
        .with(
            ".claude.json",
            r#"{ "mcpServers": { "allowed": {}, "denied": {} } }"#,
        )
        .with(
            ".claude/plugins/installed_plugins.json",
            r#"{ "plugins": {
              "kit@market": [{ "installPath": "$HOME/kit" }],
              "solo@market": [{ "installPath": "$HOME/solo" }]
            } }"#,
        )
        .with(
            "kit/.claude-plugin/plugin.json",
            r#"{ "skills": "./extra", "agents": ["./people/critic.md"], "workflows": "./flows" }"#,
        )
        .with("kit/skills/one/SKILL.md", "")
        .with("kit/extra/two/SKILL.md", "")
        .with(
            "kit/agents/ignored.md",
            "---\nname: ignored\ndescription: x\n---\n",
        )
        .with(
            "kit/people/critic.md",
            "---\nname: critic\ndescription: x\n---\n",
        )
        .with("kit/flows/nightly.js", "")
        .with("solo/SKILL.md", "---\nname: alone\n---\n")
        .with(".claude/skills/synced/cloud/SKILL.md", "")
        .with(".claude/skills/muted/SKILL.md", "")
        .with(".claude/agents/notes.md", "Not an agent.")
        .with("project/.claude/skills/shared/SKILL.md", "")
        .with("project/app/.claude/workflows/ship.js", "")
        .with("project/app/.claude/skills/local/SKILL.md", "");
    assert_shows(
        &home.panel_in("project/app", &[]),
        &[
            "model Opus 5.6",
            "skills 6 cloud, shared, local, kit:one,",
            "kit:two, solo:alone",
            "subagents 1 kit:critic",
            "workflows 2 ship, kit:nightly",
            "plugins 2 kit, solo",
            "mcps 1 allowed",
        ],
    );
}

#[test]
fn finds_what_codex_keeps_in_less_usual_places() {
    let home = Home::new("codex-places")
        .with(
            ".codex/config.toml",
            r#"
            [projects."$HOME/project"]
            trust_level = "trusted"

            [agents.critic]
            description = "Reads the diff"

            [plugins."kit@store"]
            enabled = true
            "#,
        )
        .with(".codex/prompts/draft.md", "Write it.")
        .with(".codex/prompts/old/ignored.md", "Write it.")
        .with("project/.codex/config.toml", "[mcp_servers.shared]")
        .with("project/app/.codex/config.toml", "[mcp_servers.local]")
        .with("project/app/.agents/skills/review/SKILL.md", "")
        .with(".codex/plugins/cache/store/kit/local/plugin.json", "{}")
        .with(
            ".codex/plugins/cache/store/kit/local/mcp.json",
            r#"{ "mcpServers": { "post": {} } }"#,
        )
        .with(
            ".codex/plugins/cache/store/kit/local/skills/ship/SKILL.md",
            "",
        );
    assert_shows(
        &home.panel_in("project/app", &[]),
        &[
            "skills 3 review, draft, kit:ship",
            "subagents 1 critic",
            "plugins 1 kit",
            "mcps 3 local, shared, post",
        ],
    );
}

#[test]
fn never_shows_secrets() {
    let panel = claude_home("secrets").panel(&[]);
    assert!(!panel.contains("secret"), "{panel}");
}

#[test]
fn draws_a_codex_setup() {
    let home = Home::new("codex")
        .with(
            ".codex/config.toml",
            r#"
            model = "gpt-6.2-sol"
            model_reasoning_effort = "ultra"

            [mcp_servers.linear]
            bearer_token = "secret"

            [mcp_servers.off]
            enabled = false

            [[skills.config]]
            name = "muted"
            enabled = false

            [[hooks.Stop]]
            [[hooks.Stop.hooks]]
            command = "done.sh"
            "#,
        )
        .with(
            ".codex/agents/scout.toml",
            "name = \"scout\"\ndescription = \"Looks around\"\nmodel = \"gpt-6-luna\"",
        )
        .with(".agents/skills/review/SKILL.md", "---\nname: review\n---\n")
        .with(".agents/skills/muted/SKILL.md", "---\nname: muted\n---\n")
        .with(
            ".codex/plugins/cache/store/mail/1.9.0/.codex-plugin/plugin.json",
            "{}",
        )
        .with(
            ".codex/plugins/cache/store/mail/1.10.0/.codex-plugin/plugin.json",
            r#"{ "apps": "./.app.json" }"#,
        )
        .with(
            ".codex/plugins/cache/store/mail/1.10.0/.app.json",
            r#"{ "apps": { "gmail": {} } }"#,
        )
        .with(
            ".codex/plugins/cache/store/mail/1.10.0/.mcp.json",
            r#"{ "mcpServers": { "post": {} } }"#,
        )
        .with(
            ".codex/plugins/cache/store/mail/.codex-remote-plugin-install.json",
            "{}",
        );
    assert_shows(
        &home.panel(&[]),
        &[
            "ana@codex",
            "model GPT-6.2 Sol, ultra",
            "hooks 1 done",
            "skills 1 review",
            "subagents 1 scout",
            "plugins 1 mail",
            "mcps 2 linear, post",
        ],
    );
}

#[test]
fn saved_settings_are_used() {
    let saved = |name: &str, content: &str| {
        claude_home(name)
            .with(".codex/config.toml", "model = \"gpt-6-sol\"")
            .with(".config/casyopea/settings.toml", content)
    };
    let usual = saved("usual", "").panel(&[]);
    assert_eq!(
        saved("burst", "star = \"burst\"\npalette = \"neon\"").panel(&[]),
        usual
    );
    assert_ne!(saved("nebula", "star = \"nebula\"").panel(&[]), usual);

    let codex = saved("codex-first", "agent = \"codex\"\ndetail = \"compact\"");
    assert_shows(&codex.panel(&[]), &["ana@codex"]);
    assert_eq!(
        saved("claude-chosen", "agent = \"claude\"\ndetail = \"normal\"").panel(&[]),
        usual
    );
}

#[test]
fn a_missing_agent_falls_back_to_what_is_installed() {
    let home =
        claude_home("only-claude").with(".config/casyopea/settings.toml", "agent = \"codex\"");
    assert_shows(&home.panel(&[]), &["ana@claude"]);
}

#[test]
fn broken_files_are_reported_and_skipped() {
    let home = Home::new("broken")
        .with(".claude/settings.json", "{ broken")
        .with(".claude/skills/review/SKILL.md", "---\nname: review\n---\n");
    let output = home.run(&[]);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success());
    assert!(errors.contains("settings.json"), "{errors}");
    assert_shows(
        &String::from_utf8_lossy(&output.stdout),
        &["skills 1 review"],
    );
}

#[cfg(unix)]
#[test]
fn endless_files_are_not_read() {
    let home = Home::new("endless").with(".claude/CLAUDE.md", "Be brief.");
    std::os::unix::fs::symlink("/dev/zero", home.root.join(".claude/settings.json")).expect("link");
    let output = home.run(&[]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("settings.json"));
}

#[test]
fn explains_what_is_missing() {
    let nothing = Home::new("nothing").run(&[]);
    assert!(!nothing.status.success());
    assert!(String::from_utf8_lossy(&nothing.stderr).contains("Could not find"));

    let unknown = Home::new("unknown").run(&["--wat"]);
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("--wat"));
}
