//! What a people puts on itself that is not a garment: earrings, beads, bangles, flowers in the hair, paint on a face. Each has its own few, and who wears which of them is a matter of the
//! number they were born with, by the very rolls that settle it in the other mode (`folk::token`): so a face from the desert is known from one out of the snow in both, and by the same things.

use super::outfit::hex;
use super::visage::Film;
use crate::body::build::PersonLook;
use crate::body::folk::cut::Custom;
use crate::body::folk::dye::noise;
use crate::body::folk::measure::lerp;
use crate::body::wardrobe::*;
use bloom_sculpt::math::{ease, rough};
use bloom_sculpt::paint::{stroke, Hue};
use bloom_sculpt::wear::hat::Token;
use bloom_sculpt::wear::token::Worn;

const BRASS: u32 = 0xD0A44C;
const STEEL: u32 = 0xA8AEB8;
const HIDE: u32 = 0x54382A;
const SEA: u32 = 0x40A0AA;
const CYAN: u32 = 0x4CE6E0;
const PINK: u32 = 0xFF5CA8;

fn roll(p: &PersonLook, k: i32) -> f32 {
    noise((p.seed % 99_991) as i32 + 7, k, 17)
}

/// What there is of that on somebody: on the body; in the hair; and on the ears, in two colours and so long.
#[derive(Default)]
pub struct Signs {
    pub body: Vec<Worn>,
    pub head: Vec<Token>,
    pub ears: Option<(Hue, Hue, usize)>,
}
pub fn of(p: &PersonLook, grow: f32, bald: bool) -> Signs {
    let mut out = Signs::default();
    if grow < 0.62 { return out; }
    let (hat, face) = (p.outfit.get(Slot::Hat), p.outfit.get(Slot::Face));
    let top = p.shown(Slot::OuterTop);
    let covered = p.shown(Slot::Jacket).is_some_and(|g| g.def().cut.sleeve > 0.0);
    let high = covered || p.guise.is_some() || top.is_some_and(|g| matches!(g.def().cut.neck, Neckline::Turtle | Neckline::High | Neckline::Collar | Neckline::Wrap | Neckline::Cowl)) || p.outfit.get(Slot::Neck).is_some();
    let sleeves = covered || p.guise.is_some() || top.is_some_and(|g| g.def().cut.sleeve > 8.0) || p.outfit.get(Slot::Hands).is_some();
    let hooded = hat.is_some_and(|g| matches!(g.def().form, Form::HoodUp | Form::Bonnet | Form::Coif)) || face.is_some_and(|g| matches!(g.def().form, Form::Mask | Form::Bandana | Form::Respirator));
    let (f, t, r) = (!p.pheno.male, p.outfit.means, |i: i32| roll(p, i));
    let bare = hat.is_none() && !bald;
    let beads = |out: &mut Signs, n: usize, low: f32, wide: f32, a: u32, b: u32| if !high { out.body.push(Worn::Beads { n: n * 2 + 1, low: low * 3.4, wide: wide * 3.1, a: hex(a), b: hex(b) }); };
    let bangle = |out: &mut Signs, side: usize, row: f32, wide: f32, c: u32, metal: bool| if !sleeves { out.body.push(Worn::Bangle { side, at: if row < 6.0 { lerp(0.20, 0.54, row / 6.0) } else { lerp(0.54, 0.97, ((row - 6.0) / 3.7).min(1.0)) }, wide, c: hex(c), metal }); };
    let drop = |out: &mut Signs, a: u32, b: u32, long: usize| if !hooded { out.ears = Some((hex(a), hex(b), long)); };
    match Custom::of(p.outfit.custom) {
        Custom::Hearth => {
            if f && r(1) < 0.4 && bare { out.head.push(Token::Flower(hex([0xE87882, 0xF6EEE2, 0xEEC454, 0x8496DC][(p.seed % 4) as usize]))); }
            if r(2) < 0.3 { beads(&mut out, 5, 1.1, 1.6, HIDE, 0xAA7846); }
            if !f && r(3) < 0.4 { bangle(&mut out, 0, 8.6, 2.6, HIDE, false); }
        }
        Custom::Grau => {
            if r(1) < 0.18 && hat.is_none() && face.is_none() { out.head.push(Token::Goggles(hex(BRASS), hex(0x76A496))); }
            if r(2) < 0.5 { bangle(&mut out, 1, 8.4, 3.0, HIDE, false); }
            if t > 1 && r(3) < 0.4 { out.body.push(Worn::Brooch { c: hex(STEEL) }); }
        }
        Custom::Ossu => {
            drop(&mut out, BRASS, SEA, if f { 2 } else { 1 });
            if f || t > 2 { beads(&mut out, 7, 1.7, 2.1, BRASS, SEA); }
            for s in 0..2 { bangle(&mut out, s, 2.8, 1.3, BRASS, true); if f || t > 1 { bangle(&mut out, s, 8.7, 1.0, BRASS, true); bangle(&mut out, s, 9.4, 1.0, BRASS, true); } }
        }
        Custom::Yuki => {
            if r(1) < 0.4 { beads(&mut out, 5, 1.3, 1.7, 0xE2DAC8, STEEL); }
            if !f && r(2) < 0.5 { bangle(&mut out, 1, 8.3, 3.4, HIDE, false); }
            if f && r(4) < 0.4 && bare { out.head.push(Token::Pin(hex([0xF2A8C0, 0xD63C46, 0xF4F0EC][(p.seed % 3) as usize]), hex(BRASS))); }
        }
        Custom::Wild => {
            if r(1) < 0.65 && bare { out.head.push(Token::Leaves); }
            for s in 0..2 { if r(2 + s as i32) < 0.6 { bangle(&mut out, s, 3.0, 1.2, 0x7E623C, false); bangle(&mut out, s, 8.8, 1.2, 0x608C40, false); } }
            if r(6) < 0.6 { beads(&mut out, 7, 1.4, 1.9, 0x963C2E, 0xE2D6BA); }
        }
        Custom::Crown => {
            if t > 0 && f { drop(&mut out, BRASS, 0xA8283C, if t > 2 { 2 } else { 1 }); }
            if f && t > 1 { beads(&mut out, 7, 1.6, 2.0, BRASS, 0xECE8E0); }
            if t > 2 && hat.is_none() && r(1) < 0.3 { out.head.push(Token::Laurel(hex(BRASS))); }
            if t > 1 && f { for s in 0..2 { bangle(&mut out, s, 9.2, 1.2, BRASS, true); } }
        }
        Custom::Metro => {
            if f && r(1) < 0.6 { drop(&mut out, 0xD6D8E0, 0xD6D8E0, 1); }
            if r(2) < 0.6 && !sleeves { out.body.push(Worn::Watch { side: 0 }); }
            if f && r(3) < 0.35 { beads(&mut out, 3, 1.2, 0.8, 0xD6D8E0, BRASS); }
        }
        Custom::Salt => {
            bangle(&mut out, 0, 7.6, 4.0, 0x5C5040, false);
            if r(3) < 0.5 { bangle(&mut out, 1, 8.6, 1.7, 0x786C5C, true); }
            if r(4) < 0.4 { beads(&mut out, 5, 1.2, 1.7, 0xE2D8C4, 0x6E4A34); }
            if r(5) < 0.4 { drop(&mut out, 0x968C7E, 0x968C7E, 1); }
            if r(6) < 0.14 && !covered { out.body.push(Worn::Spikes); }
        }
        Custom::Deep => {
            for s in 0..2 { if r(1) < if s == 1 { 0.5 } else { 0.4 } { bangle(&mut out, s, 8.0, 3.8, 0x605444, false); } }
            if r(2) < 0.4 { beads(&mut out, 3, 1.2, 0.9, 0x78828C, 0xB27846); }
            if r(3) < 0.24 && hat.is_none() && face.is_none() { out.head.push(Token::Lamp(hex(STEEL))); } else if r(5) < 0.3 && hat.is_none() && face.is_none() { out.head.push(Token::Goggles(hex(BRASS), hex(0x76A496))); }
        }
        Custom::Kuro => {
            let l = if p.seed % 2 == 1 { CYAN } else { PINK };
            if r(1) < 0.4 && !hooded { out.head.push(Token::Port(hex(l))); }
            if r(3) < 0.4 { bangle(&mut out, 0, 9.0, 1.0, l, true); }
        }
        Custom::Elder => {
            drop(&mut out, BRASS, 0x40AA80, 2);
            if f || t > 1 { beads(&mut out, 5, 1.5, 1.8, 0x40AA80, BRASS); }
            for s in 0..2 { bangle(&mut out, s, 9.1, 1.2, BRASS, true); }
        }
        _ => {}
    }
    out
}

/// What is laid on somebody's face: war paint, a clan's marks, kohl, soot.
pub(super) fn paint(film: &mut Film, p: &PersonLook) {
    if p.cond.age < 14.0 { return; }
    let (r, odd, jar) = (|i: i32| roll(p, i), p.seed % 2 == 1, p.outfit.get(Slot::Face).is_some_and(|g| g.def().form == Form::Makeup));
    let all = |film: &mut Film, c: u32, f: &dyn Fn(f32, f32) -> f32| { let h = hex(c); film.lay([0.0, 0.0], 9.8, &|x, y| Some((h, f(x, y)))); };
    match Custom::of(p.outfit.custom) {
        Custom::Grau | Custom::Deep => if r(4) < if Custom::of(p.outfit.custom) == Custom::Grau { 0.2 } else { 0.3 } && p.outfit.means < 2 {
            let s = if odd { 1.0 } else { -1.0 };
            all(film, 0x342C2C, &|x, y| 0.42 * ease(0.46, 0.66, rough(x * 0.9 + 3.0, y * 0.8, 9)) * ease(2.7, 1.2, (x - s * 4.6).hypot((y + 2.6) * 1.3)));
        },
        Custom::Ossu => if r(2) < 0.6 || jar {
            // a line from the corner of each eye out to the temple, and under it
            all(film, 0x2C1E22, &|x, y| { let u = (x.abs() - 6.0) / 2.6; 0.86 * ease(-0.10, 0.06, u) * ease(1.06, 0.92, u) * stroke(y - 0.05 - 0.75 * u.max(0.0), lerp(0.34, 0.08, u.clamp(0.0, 1.0)), 0.09) });
        },
        Custom::Yuki => if r(3) < 0.22 { all(film, 0x3A5C8C, &|x, y| { let a = x.abs(); 0.72 * ease(3.9, 4.1, a) * ease(7.4, 6.9, a) * (stroke(y + 3.5 - 0.10 * a, 0.42, 0.08) + stroke(y + 4.6 - 0.10 * a, 0.42, 0.08)).min(1.0) }) },
        Custom::Wild => if r(5) < 0.55 { all(film, 0xE2D6B0, &|x, y| (0..4).map(|i| { let i = i as f32; 0.92 * ease(0.30, 0.22, (x.abs() - 1.5 - i * 1.75).hypot(y - 4.9 - 0.35 * (i - 1.5).abs() * -1.0)) }).fold(0.0, f32::max)) },
        Custom::Salt => if r(1) < 0.3 {
            if r(2) < 0.5 { all(film, 0x2C2628, &|x, y| 0.62 * ease(-2.2, -1.6, y + 0.5 * (rough(x * 1.1, 2.0, 4) - 0.5)) * ease(2.9, 2.3, y + 0.6 * (rough(x * 0.9, 7.0, 5) - 0.5)) * (0.7 + 0.3 * rough(x * 3.0, y * 3.0, 3))) } else {
                all(film, 0x2C2628, &|x, y| (0..3).map(|i| { let i = i as f32; 0.78 * stroke(x.abs() - 3.0 - i * 1.25, 0.42, 0.10) * ease(-1.6, -1.9, y) * ease(-5.4 + i * 0.5, -4.6 + i * 0.5, y) }).fold(0.0, f32::max));
            }
        },
        Custom::Kuro => if r(2) < 0.35 {
            // a wire under the skin, down one side
            all(film, if odd { CYAN } else { PINK }, &|x, y| { let x = -x; 0.92 * (stroke(x - 6.4, 0.16, 0.07) * ease(-5.2, -5.1, y) * ease(3.4, 3.3, y)).max(stroke(y + 5.2, 0.16, 0.07) * ease(4.4, 4.5, x) * ease(6.5, 6.4, x)).max(ease(0.34, 0.26, (x - 4.3).hypot(y + 5.2))).max(ease(0.34, 0.26, (x - 6.4).hypot(y - 3.5))) });
        },
        Custom::Elder => if r(1) < 0.7 {
            all(film, if odd { 0x9CE0C8 } else { 0x5AC8A0 }, &|x, y| { let d = x.hypot(y - 6.6); let a = x.abs(); 0.92 * stroke(d - 0.95, 0.20, 0.07).max(ease(0.34, 0.26, d)).max(stroke(x, 0.20, 0.07) * ease(5.7, 5.6, y) * ease(4.2, 4.3, y)).max(stroke(a - 5.9 - (y + 4.4) * 0.35, 0.18, 0.07) * ease(-5.6, -5.5, y) * ease(-3.0, -3.1, y)) });
        },
        _ => {}
    }
}
