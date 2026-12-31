//! How somebody wears their hair, as it is written down with them. (How it is built is a matter of `folk::locks`; and a wig is somebody else's, `droid::wig`.)

use super::wardrobe::Form;
use crate::color::Rgb;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fringe { Swept, Curtain, Blunt, Wispy, Spiky, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Back { Ponytail, HighTail, Long, Bob, Pixie, Twin, Bun, Braid, Curly, Short, Topknot, Mohawk, Shaved, Bald }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Beard { None, Stubble, Goatee, Full, Long, Moustache, Short, Braided, Forked, Chops }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HairStyle {
    pub fringe: Fringe,
    pub back: Back,
    /// 0 cropped .. 1 waist length
    pub len: f32,
    pub volume: f32,
    /// +1 sweeps over their right eye, -1 their left
    pub part: f32,
    pub locks: bool,
    pub ahoge: bool,
    pub beard: Beard,
    pub dye: Option<Rgb>,
    pub seed: u64,
    /// which of all the ways of wearing it (`folk::locks::STYLES`), counted from one; nought, when nobody has said: then it is the one that comes nearest to the rest of this
    #[serde(default, skip_serializing_if = "unsaid")]
    pub style: u8,
}
fn unsaid(v: &u8) -> bool {
    *v == 0
}

impl Default for HairStyle {
    /// The reference look.
    fn default() -> Self {
        HairStyle { fringe: Fringe::Swept, back: Back::Ponytail, len: 0.55, volume: 0.5, part: 1.0, locks: true, ahoge: true, beard: Beard::None, dye: None, seed: 1, style: 0 }
    }
}

impl HairStyle {
    /// A plausible everyday style. Culture and persona narrow this further.
    pub fn random(male: bool, age: f32, r: &mut Rng) -> HairStyle {
        let (fr, bk): (&[(Fringe, f32)], &[(Back, f32)]) = if male {
            (
                &[(Fringe::Swept, 2.0), (Fringe::Spiky, 2.0), (Fringe::Wispy, 2.0), (Fringe::Curtain, 1.0), (Fringe::None, 1.5)],
                &[(Back::Short, 5.0), (Back::Pixie, 2.0), (Back::Shaved, 1.0), (Back::Ponytail, 0.6), (Back::Long, 0.5), (Back::Topknot, 0.4), (Back::Mohawk, 0.15), (Back::Bald, if age > 45.0 { 2.0 } else { 0.15 })],
            )
        } else {
            (
                &[(Fringe::Swept, 3.0), (Fringe::Curtain, 2.5), (Fringe::Blunt, 2.0), (Fringe::Wispy, 2.0), (Fringe::None, 0.6)],
                &[(Back::Ponytail, 3.0), (Back::Long, 4.0), (Back::Bob, 2.5), (Back::HighTail, 1.5), (Back::Twin, 1.0), (Back::Bun, 1.5), (Back::Braid, 1.5), (Back::Pixie, 1.0), (Back::Curly, 1.5)],
            )
        };
        let w = |v: &[f32], r: &mut Rng| r.weighted(v);
        let f = fr[w(&fr.iter().map(|x| x.1).collect::<Vec<_>>(), r)].0;
        let b = bk[w(&bk.iter().map(|x| x.1).collect::<Vec<_>>(), r)].0;
        let beards = [(Beard::None, 5.0), (Beard::Stubble, 2.5), (Beard::Goatee, 0.7), (Beard::Full, 1.2), (Beard::Long, if age > 50.0 { 1.0 } else { 0.2 }), (Beard::Moustache, 0.7)];
        HairStyle {
            fringe: if b == Back::Bald || b == Back::Shaved { Fringe::None } else { f },
            back: b,
            len: r.f32(),
            volume: r.f32(),
            part: if r.chance(0.5) { 1.0 } else { -1.0 },
            locks: !male && r.chance(0.75),
            ahoge: r.chance(0.25),
            beard: if male && age >= 18.0 { beards[w(&beards.map(|x| x.1), r)].0 } else { Beard::None },
            dye: None,
            seed: r.next_u64(),
            style: 0,
        }
    }
    /// What a child does with its hair one day: what it has seen at home. A girl mostly wears it as her mother does and a boy as his father, a little longer, a little fuller, parted on the other
    /// side; and one in ten times each of these is after nobody at all. (What colour it is, and whether it curls, and whether he is going to lose it, is in the genes.)
    pub fn after(mother: &HairStyle, father: &HairStyle, male: bool, r: &mut Rng) -> HairStyle {
        let own = HairStyle::random(male, 25.0, r);
        let (same, other) = if male { (father, mother) } else { (mother, father) };
        let mut from = |k: f32| if r.chance(0.10) { None } else { Some(if r.chance(k) { same } else { other }) };
        let (cut, front, long, full, side, tuft) = (from(1.0), from(0.75), from(0.6), from(0.5), from(0.5), from(0.5));
        // (one that is bald was not born so, and somebody who has been told by a barber what to wear wears something of the kind)
        let kind = |h: &HairStyle| if h.style > 0 { super::folk::manner::kind(h.style) } else { h.back };
        let mut near = |v: Option<f32>, or: f32, by: f32| v.map_or(or, |v| (v + r.normal(0.0, by)).clamp(0.0, 1.0));
        HairStyle {
            back: cut.map(kind).filter(|b| *b != Back::Bald).unwrap_or(own.back),
            fringe: front.map_or(own.fringe, |h| h.fringe),
            len: near(long.map(|h| h.len), own.len, 0.10),
            volume: near(full.map(|h| h.volume), own.volume, 0.10),
            part: side.map_or(own.part, |h| h.part),
            ahoge: tuft.map_or(own.ahoge, |h| h.ahoge),
            // (his beard, when he comes to have one)
            beard: if male { cut.map_or(own.beard, |h| h.beard) } else { Beard::None },
            ..own
        }
    }
}

/// What a hat hides, on a head thirteen texels high: how far the roots of the fringe go down
/// to be under its edge, where hair begins to show round the sides, and whether it grips the
/// skull so closely that hair beneath it must lie flat.
pub(crate) fn hidden(hat: Option<Form>) -> Option<(f32, f32, bool)> {
    Some(match hat? {
        Form::Headset | Form::Crown | Form::Lobes | Form::Folded => return None,
        // sits on top, and tilts
        Form::Beret => (1.6, 0.0, false),
        // everything above the brim is inside the hat
        Form::WideBrim | Form::Straw | Form::Fedora | Form::Tricorn | Form::TopHat => (2.8, 1.6, false),
        Form::Beanie => (4.5, 2.8, true),
        // round the sides and the back, and open in front
        Form::Bonnet | Form::Coif | Form::HoodUp => (1.6, 0.6, true),
        _ => (3.4, 2.0, true),
    })
}
