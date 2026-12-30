use std::f32::consts::TAU;

pub struct Burst {
    pub rays: usize,
    pub spin: f32,
    pub valley: f32,
    pub tips: Vec<f32>,
    pub sharpness: f32,
    pub fullness: f32,
}

impl Burst {
    pub fn covers(&self, dx: f32, dy: f32) -> bool {
        let distance = dx.hypot(dy);
        if distance <= self.valley {
            return true;
        }
        let turn = (dy.atan2(dx) - self.spin) / TAU * self.rays as f32;
        let nearest = turn.round();
        let ray = nearest.rem_euclid(self.rays as f32) as usize % self.rays;
        let closeness = ((1.0 - (turn - nearest).abs() * 2.0) * self.fullness).min(1.0);
        distance <= self.valley + (self.tips[ray] - self.valley) * closeness.powf(self.sharpness)
    }

    pub fn reach(&self) -> f32 {
        self.tips.iter().copied().fold(self.valley, f32::max)
    }
}
