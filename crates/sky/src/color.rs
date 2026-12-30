#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub lightness: f32,
    pub chroma: f32,
    pub hue: f32,
}

type Linear = [f32; 3];
type Oklab = [f32; 3];

impl Rgb {
    pub fn parse(hex: &str) -> Option<Self> {
        let value = u32::from_str_radix(hex.strip_prefix('#')?, 16).ok()?;
        let [_, red, green, blue] = value.to_be_bytes();
        (hex.len() == 7).then_some(Self(red, green, blue))
    }

    pub fn mix(self, other: Self, amount: f32) -> Self {
        let (from, to) = (self.to_oklab(), other.to_oklab());
        let blend = |axis: usize| from[axis] + (to[axis] - from[axis]) * amount;
        Oklch::from_oklab([blend(0), blend(1), blend(2)]).to_rgb()
    }

    pub fn distance(self, other: Self) -> f32 {
        let (a, b) = (self.to_oklab(), other.to_oklab());
        (0..3)
            .map(|axis| (a[axis] - b[axis]).powi(2))
            .sum::<f32>()
            .sqrt()
    }

    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn luminance(self) -> f32 {
        let [red, green, blue] = self.to_linear();
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    fn to_linear(self) -> Linear {
        [self.0, self.1, self.2].map(|channel| {
            let value = f32::from(channel) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        })
    }

    fn to_oklab(self) -> Oklab {
        let [r, g, b] = self.to_linear();
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        ]
    }
}

impl Oklch {
    pub const fn new(lightness: f32, chroma: f32, hue: f32) -> Self {
        Self {
            lightness,
            chroma,
            hue,
        }
    }

    pub fn to_rgb(self) -> Rgb {
        let mut color = self;
        while color.chroma > 0.0 && !color.is_displayable() {
            color.chroma = (color.chroma - 0.002).max(0.0);
        }
        let [red, green, blue] = color.to_linear().map(encode);
        Rgb(red, green, blue)
    }

    fn is_displayable(self) -> bool {
        self.to_linear()
            .iter()
            .all(|channel| (-0.0005..=1.0005).contains(channel))
    }

    fn from_oklab([lightness, a, b]: Oklab) -> Self {
        Self::new(
            lightness,
            a.hypot(b),
            b.atan2(a).to_degrees().rem_euclid(360.0),
        )
    }

    fn to_linear(self) -> Linear {
        let (sin, cos) = self.hue.to_radians().sin_cos();
        let (a, b) = (self.chroma * cos, self.chroma * sin);
        let l = (self.lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m = (self.lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s = (self.lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
            -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }
}

impl From<Rgb> for Oklch {
    fn from(color: Rgb) -> Self {
        Self::from_oklab(color.to_oklab())
    }
}

fn encode(linear: f32) -> u8 {
    let value = linear.clamp(0.0, 1.0);
    let encoded = if value <= 0.003_130_8 {
        12.92 * value
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}
