pub fn noise(seed: u32) -> f32 {
    let mut value = seed.wrapping_add(1).wrapping_mul(0x9e37_79b9);
    value = (value ^ (value >> 15)).wrapping_mul(0x85eb_ca6b);
    value = (value ^ (value >> 13)).wrapping_mul(0xc2b2_ae35);
    value ^= value >> 16;
    value as f32 / u32::MAX as f32
}
