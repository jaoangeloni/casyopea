use crate::color::{Oklch, Rgb};
use crate::setup::Kind;
use crate::shape::Element;
use crate::theme::{Ink, Theme};

const GRAYEST_BRAND: f32 = 0.05;
const SUBAGENT_GLOW: f32 = 0.59;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Palette {
    #[default]
    Starlight,
    Neon,
    Catppuccin,
    Hubble,
}

struct Colors {
    star: Oklch,
    bodies: [Oklch; Kind::ALL.len()],
    neutrals: Neutrals,
}

struct Neutrals {
    text: Oklch,
    muted: Oklch,
    track: Oklch,
    dust: Oklch,
}

const fn color(lightness: f32, chroma: f32, hue: f32) -> Oklch {
    Oklch::new(lightness, chroma, hue)
}

const ON_DARK: Neutrals = Neutrals {
    text: color(0.94, 0.008, 232.0),
    muted: color(0.74, 0.018, 232.0),
    track: color(0.42, 0.018, 232.0),
    dust: color(0.34, 0.015, 232.0),
};

const ON_LIGHT: Neutrals = Neutrals {
    text: color(0.27, 0.02, 232.0),
    muted: color(0.49, 0.02, 232.0),
    track: color(0.8, 0.012, 232.0),
    dust: color(0.87, 0.01, 232.0),
};

const STARLIGHT_ON_DARK: Colors = Colors {
    star: color(0.86, 0.15, 74.0),
    bodies: [
        color(0.71, 0.13, 32.0),
        color(0.955, 0.04, 74.0),
        color(0.76, 0.11, 48.0),
        color(0.91, 0.075, 136.0),
        color(0.73, 0.1, 169.0),
        color(0.85, 0.095, 108.0),
    ],
    neutrals: ON_DARK,
};

const STARLIGHT_ON_LIGHT: Colors = Colors {
    star: color(0.55, 0.12, 70.0),
    bodies: [
        color(0.52, 0.15, 30.0),
        color(0.36, 0.045, 70.0),
        color(0.46, 0.105, 48.0),
        color(0.5, 0.11, 136.0),
        color(0.42, 0.075, 172.0),
        color(0.53, 0.1, 105.0),
    ],
    neutrals: ON_LIGHT,
};

const NEON_ON_DARK: Colors = Colors {
    star: color(0.93, 0.19, 106.0),
    bodies: [
        color(0.71, 0.2, 5.0),
        color(0.92, 0.21, 130.0),
        color(0.85, 0.16, 165.0),
        color(0.75, 0.24, 328.0),
        color(0.69, 0.175, 292.0),
        color(0.87, 0.13, 212.0),
    ],
    neutrals: ON_DARK,
};

const NEON_ON_LIGHT: Colors = Colors {
    star: color(0.54, 0.13, 85.0),
    bodies: [
        color(0.55, 0.22, 12.0),
        color(0.53, 0.17, 135.0),
        color(0.47, 0.12, 165.0),
        color(0.53, 0.25, 328.0),
        color(0.46, 0.24, 292.0),
        color(0.5, 0.11, 225.0),
    ],
    neutrals: ON_LIGHT,
};

const CATPPUCCIN_ON_DARK: Colors = Colors {
    star: color(0.919, 0.07, 87.0),
    bodies: [
        color(0.756, 0.13, 3.0),
        color(0.858, 0.109, 143.0),
        color(0.858, 0.079, 183.0),
        color(0.87, 0.075, 336.0),
        color(0.766, 0.111, 260.0),
        color(0.817, 0.04, 273.0),
    ],
    neutrals: Neutrals {
        text: color(0.879, 0.043, 272.0),
        muted: color(0.817, 0.04, 273.0),
        track: color(0.477, 0.034, 279.0),
        dust: color(0.404, 0.032, 280.0),
    },
};

const CATPPUCCIN_ON_LIGHT: Colors = Colors {
    star: color(0.55, 0.13, 62.0),
    bodies: [
        color(0.53, 0.2, 17.0),
        color(0.52, 0.16, 140.0),
        color(0.47, 0.085, 196.0),
        color(0.56, 0.17, 340.0),
        color(0.5, 0.22, 262.0),
        color(0.42, 0.04, 279.0),
    ],
    neutrals: Neutrals {
        text: color(0.435, 0.043, 279.0),
        muted: color(0.492, 0.038, 279.0),
        track: color(0.758, 0.02, 273.0),
        dust: color(0.857, 0.014, 268.0),
    },
};

const HUBBLE_ON_DARK: Colors = Colors {
    star: color(0.85, 0.165, 78.0),
    bodies: [
        color(0.8, 0.075, 40.0),
        color(0.9, 0.1, 190.0),
        color(0.7, 0.11, 48.0),
        color(0.94, 0.035, 88.0),
        color(0.72, 0.11, 228.0),
        color(0.82, 0.14, 170.0),
    ],
    neutrals: ON_DARK,
};

const HUBBLE_ON_LIGHT: Colors = Colors {
    star: color(0.55, 0.125, 68.0),
    bodies: [
        color(0.5, 0.09, 25.0),
        color(0.54, 0.085, 200.0),
        color(0.43, 0.1, 48.0),
        color(0.36, 0.035, 85.0),
        color(0.45, 0.1, 238.0),
        color(0.49, 0.105, 165.0),
    ],
    neutrals: ON_LIGHT,
};

impl Palette {
    pub const ALL: [Self; 4] = [Self::Starlight, Self::Neon, Self::Catppuccin, Self::Hubble];

    pub fn name(self) -> &'static str {
        match self {
            Self::Starlight => "starlight",
            Self::Neon => "neon",
            Self::Catppuccin => "catppuccin",
            Self::Hubble => "hubble",
        }
    }

    pub fn color(self, ink: Ink, theme: Theme) -> Rgb {
        let colors = self.colors(theme);
        match ink {
            Ink::Star => colors.star.to_rgb(),
            Ink::StarCore => core_of(colors.star, theme).to_rgb(),
            Ink::Body(kind) => colors.bodies[kind as usize].to_rgb(),
            Ink::SubagentCore => {
                let subagent = colors.bodies[Kind::Subagent as usize].to_rgb();
                subagent.mix(core_of(colors.star, theme).to_rgb(), SUBAGENT_GLOW)
            }
            Ink::Brand(brand) => harmonized(brand, theme).unwrap_or(colors.neutrals.text.to_rgb()),
            Ink::Swatch(palette, Element::Star) => palette.color(Ink::Star, theme),
            Ink::Swatch(palette, Element::Body(kind)) => palette.color(Ink::Body(kind), theme),
            Ink::Text => colors.neutrals.text.to_rgb(),
            Ink::Muted => colors.neutrals.muted.to_rgb(),
            Ink::Track => colors.neutrals.track.to_rgb(),
            Ink::Dust => colors.neutrals.dust.to_rgb(),
        }
    }

    fn colors(self, theme: Theme) -> &'static Colors {
        match (self, theme) {
            (Self::Starlight, Theme::Dark) => &STARLIGHT_ON_DARK,
            (Self::Starlight, Theme::Light) => &STARLIGHT_ON_LIGHT,
            (Self::Neon, Theme::Dark) => &NEON_ON_DARK,
            (Self::Neon, Theme::Light) => &NEON_ON_LIGHT,
            (Self::Catppuccin, Theme::Dark) => &CATPPUCCIN_ON_DARK,
            (Self::Catppuccin, Theme::Light) => &CATPPUCCIN_ON_LIGHT,
            (Self::Hubble, Theme::Dark) => &HUBBLE_ON_DARK,
            (Self::Hubble, Theme::Light) => &HUBBLE_ON_LIGHT,
        }
    }
}

fn core_of(star: Oklch, theme: Theme) -> Oklch {
    match theme {
        Theme::Dark => color(
            (star.lightness + 0.12).min(0.985),
            star.chroma * 0.25,
            star.hue,
        ),
        Theme::Light => color(0.36, star.chroma * 0.7, star.hue),
    }
}

fn harmonized(brand: Rgb, theme: Theme) -> Option<Rgb> {
    let brand = Oklch::from(brand);
    let (darkest, lightest, strongest) = match theme {
        Theme::Dark => (0.68, 0.86, 0.17),
        Theme::Light => (0.42, 0.54, 0.115),
    };
    let harmonized = color(
        brand.lightness.clamp(darkest, lightest),
        brand.chroma.min(strongest),
        brand.hue,
    );
    (brand.chroma >= GRAYEST_BRAND).then(|| harmonized.to_rgb())
}
