const SMALL: char = '·';
const LARGE: char = '+';
const SECONDS_PER_STEP: f32 = 0.1;
const STEPS: [char; 13] = [
    SMALL, LARGE, LARGE, LARGE, LARGE, LARGE, LARGE, LARGE, LARGE, LARGE, SMALL, SMALL, SMALL,
];

pub fn twinkle(seconds: f32) -> char {
    let step = (seconds.max(0.0) / SECONDS_PER_STEP) as usize;
    STEPS[step % STEPS.len()]
}

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthChar;

    use super::*;

    #[test]
    fn every_step_is_one_column_wide() {
        for star in STEPS {
            assert_eq!(star.width(), Some(1));
        }
    }

    #[test]
    fn grows_and_shrinks_again() {
        let seen: Vec<_> = (0..14)
            .map(|step| twinkle(step as f32 * 0.1 + 0.05))
            .collect();
        assert_eq!(seen[0], SMALL);
        assert_eq!(seen[3], LARGE);
        assert_eq!(seen[8], LARGE);
        assert_eq!(seen[13], SMALL);
    }
}
