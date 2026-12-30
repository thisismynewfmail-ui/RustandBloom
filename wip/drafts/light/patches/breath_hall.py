P=[
("""/// What the air of a hall is full of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haze {""","""impl Hearth {
    /// The same in one of the great houses, where the blowers go on the beat of the house (`pulse.rs`) and are as large as a room: with every beat a push, and all fires at once. `beat`: how many there have been, with
    /// what is left over of the last.
    pub fn blown(&self, clock: f32, beat: f64, calm: bool) -> f32 {
        let s = self.seed as u64;
        let waver = if calm { 0.0 } else { stir(clock * 2.6, s) * 0.075 + stir(clock * 6.3, s ^ 91) * 0.045 + stir(clock * 0.45, s ^ 17) * 0.05 };
        // (it is in the fire a moment after it has been heard, and dies away before the next)
        let u = (beat - 0.12).rem_euclid(1.0) as f32;
        let push = if calm { 0.0 } else { 0.105 * (u * 9.0).min(1.0) * (-u * 3.2).exp() - 0.028 };
        ((0.94 + waver * 0.8 + push) * (0.22 + 0.78 * self.open) + 0.40 * self.pour * (1.0 + waver)).max(0.0)
    }
}

/// What the air of a hall is full of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haze {"""),
]
