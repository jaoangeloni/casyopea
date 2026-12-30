#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    Compact,
    #[default]
    Normal,
}

impl Detail {
    pub const ALL: [Self; 2] = [Self::Normal, Self::Compact];

    pub fn width(self) -> usize {
        self.pick(36, 60)
    }

    pub fn height(self) -> usize {
        self.width() / 2
    }

    pub fn radius(self) -> f32 {
        self.width() as f32 - 1.0
    }

    pub fn name(self) -> &'static str {
        self.pick("compact", "normal")
    }

    pub fn pick<T>(self, compact: T, normal: T) -> T {
        match self {
            Self::Compact => compact,
            Self::Normal => normal,
        }
    }
}
