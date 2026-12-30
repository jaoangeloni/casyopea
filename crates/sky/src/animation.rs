use crate::bitmap::Bitmap;

const CYCLES_BETWEEN_NEIGHBOURS: f32 = 0.43;

#[derive(Debug)]
pub struct Animation {
    frames: Vec<Bitmap>,
    order: Vec<usize>,
    frames_per_second: f32,
}

impl Animation {
    pub fn read_all(file: &'static str) -> Vec<(&'static str, Self)> {
        file.split("@ ").filter_map(Self::parse).collect()
    }

    pub fn frame(&self, seconds: f32, index: usize) -> &Bitmap {
        let length = self.order.len();
        let head_start = index as f32 * CYCLES_BETWEEN_NEIGHBOURS * length as f32;
        let beat = (seconds * self.frames_per_second + head_start) as usize;
        &self.frames[self.order[beat % length]]
    }

    pub fn radius(&self) -> f32 {
        self.frames.iter().map(Bitmap::radius).fold(0.0, f32::max)
    }

    fn parse(entry: &'static str) -> Option<(&'static str, Self)> {
        let (header, art) = entry.trim_end().split_once('\n')?;
        let [name, pace, order] = header.split(' ').collect::<Vec<_>>().try_into().ok()?;
        let animation = Self {
            frames: art.split("\n\n").map(Bitmap::parse).collect(),
            order: order
                .chars()
                .map(|digit| Some(digit.to_digit(10)? as usize))
                .collect::<Option<_>>()?,
            frames_per_second: pace.parse().ok()?,
        };
        Some((name, animation))
    }
}
