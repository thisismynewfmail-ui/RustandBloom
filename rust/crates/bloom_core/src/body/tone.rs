//! Skin, hair and iris colour from pigment.

use crate::color::{Ramp, Rgb};
use crate::genome::Pheno;

/// Skin range, sampled from `NPC_refs/skin_base_example.png`: the reference tones
/// and lighter variants of them. Widening the cast is a matter of moving `SKIN_DEEP`.
pub const SKIN_LIGHT: Rgb = Rgb(251, 236, 227);
pub const SKIN_MID: Rgb = Rgb(236, 210, 196);
pub const SKIN_DEEP: Rgb = Rgb(214, 180, 164);

/// `t` 0 lightest .. 1 deepest.
pub fn skin(t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        SKIN_LIGHT.mix(SKIN_MID, t * 2.0)
    } else {
        SKIN_MID.mix(SKIN_DEEP, t * 2.0 - 1.0)
    }
}

/// Skin shades blush toward blood rather than grey.
pub fn skin_ramp(base: Rgb) -> Ramp {
    let deep = Rgb(150, 74, 70);
    let lift = Rgb(255, 249, 240);
    Ramp([
        base.mix(deep, 0.52),
        base.mix(deep, 0.33),
        base.mix(deep, 0.15),
        base,
        base.mix(lift, 0.24),
        base.mix(lift, 0.46),
        base.mix(lift, 0.68),
    ])
}

/// Natural hair colour from the two melanins, greyed by age.
pub fn hair(p: &Pheno, age: f32) -> Rgb {
    let e = p.eumelanin;
    let stops = [
        (0.00, Rgb::hex(0xEFDDB2)),
        (0.18, Rgb::hex(0xDDB877)),
        (0.36, Rgb::hex(0xB5854A)),
        (0.55, Rgb::hex(0x7D5230)),
        (0.74, Rgb::hex(0x4C3022)),
        (0.88, Rgb::hex(0x2C1F1B)),
        (1.00, Rgb::hex(0x18141A)),
    ];
    let mut c = stops[stops.len() - 1].1;
    for w in stops.windows(2) {
        if e <= w[1].0 {
            c = w[0].1.mix(w[1].1, (e - w[0].0) / (w[1].0 - w[0].0));
            break;
        }
    }
    // Pheomelanin shows only where eumelanin leaves room for it.
    let red = Rgb::hex(0xDB7730).mix(Rgb::hex(0x8E3A1C), (e * 1.05).min(1.0));
    c = c.mix(red, p.pheomelanin * (1.0 - e * 0.55));
    let g = ((age - p.grey_age) / 22.0).clamp(0.0, 1.0);
    c.mix(Rgb::hex(0xD5D3D0), g * 0.92)
}

pub fn iris(mel: f32, yel: f32) -> Rgb {
    let blue = Rgb::hex(0x5B92C4).mix(Rgb::hex(0x8FA3AD), (yel - 0.2).abs().min(0.4));
    let green = Rgb::hex(0x5C9A62);
    let hazel = Rgb::hex(0x9A7A3C);
    let brown = Rgb::hex(0x6E4022);
    let dark = Rgb::hex(0x36201A);
    let light = blue.mix(green, ((yel - 0.28) * 1.9).clamp(0.0, 1.0));
    if mel < 0.22 {
        light
    } else if mel < 0.40 {
        light.mix(hazel, (mel - 0.22) / 0.18)
    } else if mel < 0.60 {
        hazel.mix(brown, (mel - 0.40) / 0.20)
    } else {
        brown.mix(dark, ((mel - 0.60) / 0.35).min(1.0))
    }
}
