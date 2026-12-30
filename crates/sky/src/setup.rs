#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Host {
    #[default]
    Claude,
    Codex,
}

impl Host {
    pub const ALL: [Self; 2] = [Self::Claude, Self::Codex];

    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    pub fn handle(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Hook,
    Skill,
    Subagent,
    Workflow,
    Plugin,
    Mcp,
}

impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Hook,
        Self::Skill,
        Self::Subagent,
        Self::Workflow,
        Self::Plugin,
        Self::Mcp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hook => "hooks",
            Self::Skill => "skills",
            Self::Subagent => "subagents",
            Self::Workflow => "workflows",
            Self::Plugin => "plugins",
            Self::Mcp => "mcps",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
    Small,
    Medium,
    #[default]
    Large,
    Frontier,
}

impl Tier {
    pub fn of_model(model: &str) -> Option<Self> {
        let model = model.to_lowercase();
        let named = |families: &[&str]| families.iter().any(|family| model.contains(family));
        if named(&["haiku", "luna", "mini", "nano"]) {
            Some(Self::Small)
        } else if named(&["sonnet", "terra"]) {
            Some(Self::Medium)
        } else if named(&["opus", "sol"]) {
            Some(Self::Large)
        } else if named(&["fable", "astra"]) {
            Some(Self::Frontier)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
    Ultra,
}

impl Effort {
    pub const ALL: [Self; 6] = [
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Xhigh,
        Self::Max,
        Self::Ultra,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "none" | "minimal" => Some(Self::Low),
            _ => Self::ALL.into_iter().find(|effort| effort.name() == name),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
            Self::Ultra => "ultra",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subagent {
    pub name: String,
    pub tier: Tier,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    pub host: Host,
    pub user: String,
    pub model: String,
    pub effort: Option<Effort>,
    pub hooks: Vec<String>,
    pub skills: Vec<String>,
    pub subagents: Vec<Subagent>,
    pub workflows: Vec<String>,
    pub plugins: Vec<String>,
    pub mcps: Vec<String>,
}

impl Setup {
    pub fn new(host: Host) -> Self {
        Self {
            host,
            user: String::new(),
            model: String::new(),
            effort: None,
            hooks: Vec::new(),
            skills: Vec::new(),
            subagents: Vec::new(),
            workflows: Vec::new(),
            plugins: Vec::new(),
            mcps: Vec::new(),
        }
    }

    pub fn names(&self, kind: Kind) -> Vec<&str> {
        let names = match kind {
            Kind::Hook => &self.hooks,
            Kind::Skill => &self.skills,
            Kind::Workflow => &self.workflows,
            Kind::Plugin => &self.plugins,
            Kind::Mcp => &self.mcps,
            Kind::Subagent => return self.subagents.iter().map(|s| s.name.as_str()).collect(),
        };
        names.iter().map(String::as_str).collect()
    }
}
