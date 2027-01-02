//! How somebody wears their hair, told to the sculptor: out of the same table as in the other mode (`folk::locks::STYLES`), with the same genes in it.

use super::frame::Frame;
use super::visage::hue;
use crate::body::build::PersonLook;
use crate::body::folk::locks::{self, Bun, Fr, Plait, Tail};
use crate::body::folk::measure::lerp;
use crate::body::hair::Beard;
use crate::body::wardrobe::{Form, Slot};
use crate::color::Rgb;
use bloom_sculpt::hair as h;
use bloom_sculpt::paint::Hue;

/// How many centimetres a square of a head of blocks is on one of these; the crown, over the eyes.
const SQUARE: f32 = 2.85;
const CROWN: f32 = 13.75;
/// What it is tied with, by a number of theirs; beads; and what the ends of it have been dipped in, by whoever does such things.
const TIES: [u32; 7] = [0xC83A4E, 0x2E2C36, 0x4D4D59, 0x568AD6, 0x468A60, 0xE8E4DA, 0x965296];
const BEADS: [u32; 4] = [0xD9AF4E, 0xB23C34, 0x529296, 0xE2DCCC];
const DIPS: [u32; 4] = [0xEE5CA8, 0x5CD6EC, 0xA870F0, 0x78ECAA];
/// Whoever wears it like one of these has nothing standing up from the crown.
const LIES: [&str; 11] = ["buzz", "crew", "receding", "slick_back", "mohawk", "topknot", "crop_fade", "elder_fall", "updo", "long_tied", "warrior_braid"];

fn fringe(f: Fr) -> h::Fringe {
    use h::Fringe as F;
    match f { Fr::Blunt => F::Blunt, Fr::Swept => F::Swept, Fr::Parted => F::Parted, Fr::Side => F::Side, Fr::Wispy => F::Wispy, Fr::Edge => F::Edge, Fr::Crop => F::Crop, Fr::SideM => F::SideM, Fr::Messy => F::Messy, Fr::Slick => F::Slick, Fr::Curls => F::Curls, Fr::Recede => F::Recede, Fr::Rolls => F::Rolls, Fr::Waves => F::Waves, Fr::Locs => F::Locs, Fr::Hawk => F::Hawk }
}
fn beard(b: Beard) -> h::Beard {
    use h::Beard as B;
    match b { Beard::None | Beard::Stubble => B::None, Beard::Goatee => B::Goatee, Beard::Full => B::Full, Beard::Long => B::Long, Beard::Moustache => B::Moustache, Beard::Short => B::Short, Beard::Braided => B::Braided, Beard::Forked => B::Forked, Beard::Chops => B::Chops }
}

/// All of it. `skin`: what it grows out of.
pub fn of(p: &PersonLook, f: &Frame, skin: Hue) -> h::Comb {
    let st = &locks::STYLES[locks::style(&p.hair, p.pheno.male)];
    let (own, hat) = (p.pheno.curl, p.outfit.get(Slot::Hat).map(|g| g.def().form));
    let (curl, coil) = (own > 0.70, own > 0.88);
    let wave = if st.wave > 0.0 { st.wave } else if own > 0.46 && !curl { 0.6 } else { 0.0 };
    let thick = 0.5 * p.hair.volume + 0.5 * p.pheno.hair_thick;
    let seed = (p.hair.seed % 99_991) as usize;
    let hood = hat.is_some_and(|f| matches!(f, Form::HoodUp | Form::Bonnet | Form::Coif));
    let brim = hat.and_then(super::outfit::hat_form).and_then(bloom_sculpt::wear::hat::brim);
    let low = |squares: f32| CROWN - squares * SQUARE;
    let masked = p.outfit.get(Slot::Face).is_some_and(|g| matches!(g.def().form, Form::Mask | Form::Bandana | Form::Respirator));
    h::Comb {
        fringe: fringe(st.fringe), side: low(st.side), back: low(st.back), full: (st.full * (0.72 + thick * 0.56) * lerp(0.9, 1.0, f.m.grow)).min(1.15), locks: if p.hair.locks || st.locks > 4.0 { st.locks * SQUARE } else { 0.0 }, curtain: st.curtain * SQUARE, bob: st.bob * SQUARE, wave,
        curl: if st.curls > 0 { 0.8f32.max(own) } else if curl && !st.shaved && st.braid.is_none() && !st.locs { lerp(0.45, 1.0, (own - 0.70) / 0.30) } else { 0.0 }, coil: coil && !st.shaved,
        tail: st.tail.map(|t| match t { Tail::Low => h::Tail::Low, Tail::High => h::Tail::High, Tail::Side => h::Tail::Side, Tail::Twin => h::Tail::Twin }),
        braid: st.braid.map(|t| match t { Plait::Back => h::Plait::Back, Plait::Twin => h::Plait::Twin, Plait::Many => h::Plait::Many }),
        bun: st.bun.map(|t| match t { Bun::Back => h::Bun::Back, Bun::Top => h::Bun::Top, Bun::Twin => h::Bun::Twin, Bun::Sticks => h::Bun::Sticks, Bun::Messy => h::Bun::Messy }),
        tufts: st.tufts, bald: st.bald, beads: st.beads, crown: st.crown, flick: st.flick, half: st.half, hawk: st.hawk, hime: st.hime, locs: st.locs, loops: st.loops, ringlets: st.ringlets, sharp: st.sharp, shaved: st.shaved,
        ahoge: p.hair.ahoge && f.m.grow > 0.4 && !curl && hat.is_none() && !LIES.contains(&st.name),
        part: if p.hair.part < 0.0 { -1.0 } else { 1.0 }, long: lerp(0.78, 1.22, p.hair.len), grow: f.m.grow, seed: p.hair.seed, brim, hood,
        beard: if p.cond.age < 18.0 || !p.pheno.male || masked { h::Beard::None } else { beard(p.hair.beard) },
        hair: hue(locks::colour(p)), skin, dip: st.dip.then(|| hue(Rgb::hex(DIPS[seed % 4]))), tie: hue(Rgb::hex(TIES[(seed + if st.tail == Some(Tail::Low) || st.bun.is_some() { 1 } else if st.braid.is_some() { 2 } else { 0 }) % 7])), bead: hue(Rgb::hex(BEADS[seed % 4])),
    }
}
