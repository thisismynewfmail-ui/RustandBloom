//! The clothes, in blocks and in layers: shoes, what is on the legs, what is over the trunk and the arms, a jacket over that, and gloves, belts, scarves and packs.
//!
//! Each lies on its own cloth (`tailor`), so any of them can come off, and what is under it is there. How far each of them goes is the wardrobe's business (`wardrobe::Cut`), so that what
//! somebody is seen to have on is what keeps them warm, and what a knife goes through; how it is made is a matter of `cut`; and the years on it are in the cloth itself (`dye::Cloth`).

use super::cut::*;
use super::dye::*;
use super::maker::*;
use super::measure::lerp;
use super::rings::*;
use super::sheet::*;
use super::strand::{keep, Hang};
use super::tailor::*;
use super::trim;
use crate::body::drape::Drape;
use crate::body::shape::Shape;
use crate::body::wardrobe::*;
use glam::Vec3;
use std::rc::Rc;

const BOTH: [f32; 2] = [1.0, -1.0];
/// How far off the skin something lies that fits like that.
const SKIN: f32 = 0.07;

/// Everything that is worn from the neck down.
pub fn dress(k: &mut Maker, s: &Shape) {
    let p = k.look;
    let own = Custom::of(p.outfit.custom);
    let [low, top, coat, shoes] = [Slot::OuterBottom, Slot::OuterTop, Slot::Jacket, Slot::FeetOuter].map(|s| p.shown(s));
    let long = top.is_some_and(|g| g.def().cut.skirt > 13.0);
    // (nobody sees one skirt under another that is longer)
    if let Some(g) = low.filter(|g| !(long && g.def().cut.skirt > 0.0)) { bottom(k, s, g, custom(g, own), shoes, top); }
    k.slim = false;
    if let Some(g) = shoes { on_feet(k, g, custom(g, own)); }
    if let Some(g) = top { over(k, s, g, custom(g, own), low, coat); }
    if let Some(g) = coat { jacket(k, s, g, custom(g, own)); }
    if let Some(g) = p.outfit.get(Slot::Hands) { gloves(k, g); }
    let g = k.head.stands;
    if let Some(x) = p.outfit.get(Slot::Waist) {
        let c = of(x.a);
        if x.def().id == "toolbelt" { trim::toolbelt(k, g + 0.14, c); } else { belt(k, 7.5, 8.35, g + 0.12, c, of(x.b)); }
    }
    if let Some(x) = p.outfit.get(Slot::Neck) { neck_wear(k, x, g); }
    if let Some(x) = p.outfit.get(Slot::Back) { on_back(k, x, g); }
}
/// Whose make something is: its own, if that has been written down, and otherwise that of whoever wears it.
fn custom(g: &Garment, own: Custom) -> Custom {
    if g.by > 0 { Custom::of(g.by) } else { own }
}
fn metal(c: Custom) -> Tint {
    shop(c).metal.map_or(BRASS, hex)
}
fn lie(g: f32) -> Lie {
    Lie { g, ..LIE }
}
fn tilted(g: f32, tilt: f32) -> Lie {
    Lie { g, tilt, ..LIE }
}
fn behind(g: f32) -> Lie {
    Lie { g, back: true, ..LIE }
}
/// The colour a second colour is to have, if it is to be seen on the first.
fn second(cp: &Cloth) -> Tint {
    if (lum(cp.base) - lum(cp.second)).abs() > 0.12 { cp.second } else { against(cp.base, 0.4) }
}
/// Is anybody going to see what is on them? (A small child has no belts to its trousers, and nobody rivets anything to it.)
fn small(k: &Maker) -> bool {
    k.m().grow < 0.6
}

// ------------------------------------------------------------------------------------------------- the legs
fn bottom(k: &mut Maker, shape: &Shape, g: &Garment, c: Custom, shoes: Option<&Garment>, top: Option<&Garment>) {
    let d = g.def();
    let (s, q, sh) = (sewn(d), d.cut, shop(c));
    let kid = small(k);
    let high = if s.hakama { 6.4 } else if s.tight && !s.plate { trunk_row(q.top).clamp(6.3, 7.7) } else { 7.7 };
    let weave = match d.fabric { Fabric::Stretch => Weave::Rib, f => super::skin::weave(f) };
    let cp = super::skin::cloth(g, Way { span: [32.0, 34.0], hem: Some(24.0), weave, loose: if s.loose { 1.0 } else { 0.4 }, low: 8.0, lively: 0.085, ..Way::default() });
    let e = if s.tight { if d.fabric == Fabric::Stretch { SKIN } else { 0.13 } } else if s.loose { 0.34 } else { 0.18 };
    let lo = ramp(cp.base, -0.3);
    let slot = Slot::OuterBottom;
    // round the hips; a waistband, and what holds it
    let Some(seat) = Bolt::new(k, 8.0, 6.0, 4.0, 6.0) else { return };
    seat.lay(k, high, 12.0, |t, r| {
        let mut col = cp.at(t)?;
        let (f, b, m) = (t.side == Side::Front, t.side == Side::Back, (t.fx as f32 - 7.5).abs());
        if f && m < 0.6 && r > 17 { col = ramp(col, -0.14); }
        if s.seams && f && r > 17 && r < 21 && (t.fx == 3 || t.fx == 12) { col = ramp(col, 0.3); }
        if b && s.seams && r > 18 && r < 23 && m > 2.0 && m < 6.0 && (r == 19 || !(2.8..=5.2).contains(&m)) { col = ramp(col, 0.2); }
        Some(col)
    });
    seat.lid(k, Side::Bottom, |t| cp.at(t));
    shell(k, slot, On::Trunk, &seat, high, 12.0, &|r| { let g = if r < 8.4 { e * 0.7 } else { e }; [g, g, g, 0.0] }, Around { bottom: true, ..AROUND });
    k.head.stands = k.head.stands.max(e);
    let metal = metal(c);
    if q.skirt > 0.0 {
        k.slim = false;
        hoop(k, On::Trunk, high, high + 0.8, &|_| e + 0.12, lo, BAND);
        if s.hakama {
            for r in [6.9, 7.9] { hoop(k, On::Trunk, r, r + 0.4, &|_| e + 0.24, lo, BAND); }
            let f = plain(k, 1.6, 1.3, 0.4, lo);
            on(k, 0.0, 7.5, 1.6, 1.3, 0.4, &f, lie(e + 0.2));
        }
        hang(k, shape, g, c, &cp, e + 0.06, 0.0);
        if s.tied == Tied::Belt && !kid { belt(k, high, high + 0.8, e + 0.2, sh.belt.map_or(HIDE, hex), metal); }
        if !kid { trim::sew(k, c, g, &Work { cp: Rc::new(cp), g: e, slot, gown: false, len: 12.0, arm: 0.0, seed: g.seed }); }
        return;
    }
    let len = leg_row(q.legs).min(11.6);
    let boot = shoes.filter(|x| matches!(sewn(x.def()).shoe, Some(Shoe::Boot))).map_or(99.0, |x| leg_row(x.def().cut.legs));
    let tuck = if len > boot && (!s.loose || sh.tuck || s.gathered) { boot + 0.5 } else { len };
    let wide = s.loose && !s.gathered && !s.cargo;
    let grow = |r: f32| -> [f32; 4] {
        if s.gathered && r > len - 1.3 { let g = if r > len - 0.4 { 0.1 } else { e + 0.34 }; return [g, g, g, 0.0]; }
        let t = (r / 11.0).clamp(0.0, 1.0);
        let g = e + if wide { t * 0.45 } else { 0.0 };
        [g * if r < 1.0 { 0.7 } else { 1.0 }, g, g + if wide { t * 0.2 } else { 0.0 }, 0.0]
    };
    let hemmed = tuck == len;
    for i in 0..2 {
        let (b, out, leg) = (Bolt::over(k.s.plots.legs[i]), if i == 0 { Side::Left } else { Side::Right }, On::Leg(i));
        b.lay(k, 0.0, len, |t, r| {
            let mut col = cp.at(t)?;
            let (f, o) = (t.side == Side::Front, t.side == out);
            if s.crease && f && t.fx == 3 { col = ramp(col, 0.16); }
            if s.stripe && o && t.fx > 2 && t.fx < 5 { col = second(&cp); }
            if s.seams && o && t.fx == 4 { col = ramp(col, 0.2); }
            if s.gathered && r as f32 >= len * 2.0 - 3.0 && t.fx % 2 == 1 { col = ramp(col, -0.24); }
            if s.plate { col = ramp(col, if r % 7 == 0 { 0.3 } else if r % 7 == 6 { -0.34 } else { 0.0 }); }
            if t.side.flat() && r == 12 { col = ramp(col, 0.14); } else if f && r == 13 { col = ramp(col, -0.12); }
            if s.torn && f && r > 9 && r < 14 && noise(t.fx, r, cp.seed + 3) < 0.4 { return None; }
            Some(col)
        });
        shell(k, slot, leg, &b, 0.0, tuck, &grow, Around { ao: Some(&|f, r| if !f.flat() && f != out && r < 7.0 { 0.82 } else { 1.0 }), ..AROUND });
        if hemmed && !s.gathered && !s.torn && !(s.tight && d.fabric == Fabric::Stretch) {
            hoop(k, leg, (len - if len < 7.0 { 0.7 } else { 0.55 }).max(0.4), len, &|r| grow(r)[0] + 0.07, if s.stripe { second(&cp) } else { ramp(cp.base, -0.18) }, Band { lively: 0.06, ..BAND });
        }
        if s.cargo {
            let f = cut_from(k, &cp, 2.2, 2.4, 0.5, 0.0, Some(&|t| (t.fy == 1 && t.side != Side::Top).then(|| Some(ramp(cp.base, -0.36)))));
            on_limb(k, leg, 3.9, 2.2, 2.6, 0.55, &f, Stuck { g: e, ..STUCK });
        }
        if s.patches && (cp.q > 2 || s.torn) {
            let f = tile(k, 2.0, 2.0, 0.5, mix(cp.base, tint(150.0, 118.0, 76.0), 0.6), 0.1, Some(&|t| (t.side == Side::Front && (t.fx == 0 || t.fy == 0 || t.fx == t.fw - 1 || t.fy == t.fh - 1) && (t.fx + t.fy) % 2 == 1).then_some(Some(tint(226.0, 214.0, 186.0)))));
            if (g.seed as usize + i) % 3 != 0 { on_limb(k, leg, 6.0, 1.9, 1.9, 0.16, &f, Stuck { g: e + 0.02, side: 0.0, ..STUCK }); }
        }
        if s.plate {
            // greaves: a plate before the thigh, one over the knee and one down the shin
            let m = of(g.a);
            for (r, h, w) in [(3.0, 3.4, 2.7), (8.6, 4.2, 2.6)] { let f = tile(k, w, h, 0.5, m, 0.12, Some(&|t| (t.side == Side::Front && t.fx == 0).then(|| Some(ramp(m, 0.6))))); on_limb(k, leg, r, w, h, 0.4, &f, Stuck { g: e, side: 0.0, ..STUCK }); }
            let f = plain(k, 2.4, 1.4, 0.7, ramp(m, 0.14));
            on_limb(k, leg, 6.0, 2.4, 1.5, 0.7, &f, Stuck { g: e + 0.05, side: 0.0, ..STUCK });
        }
    }
    if s.bib {
        let (f, p) = (cut_from(k, &cp, 5.0, 4.6, 0.3, 0.0, None), cut_from(k, &cp, 2.4, 1.7, 0.3, -0.12, None));
        let st = strip(k, 3.0, cp.base, 0.1, "bib", None);
        on(k, 0.0, 4.6, 5.0, 4.7, 0.3, &f, lie(0.42));
        on(k, 0.0, 4.7, 2.4, 1.6, 0.25, &p, lie(0.72));
        on(k, 0.0, 6.6, 6.2, 2.2, 0.28, &f, behind(0.36));
        let (ch, cd, b) = (k.m().chest_h, k.m().chest_d, swatch(k, BRASS, 0.6));
        for q in BOTH {
            on(k, q * 1.9, 1.3, 0.9, 2.6, 0.28, &st, lie(0.46));
            on(k, q * 1.8, 2.8, 0.9, 5.6, 0.28, &st, Lie { tilt: q * -6.0, ..behind(0.42) });
            on(k, q * 1.9, 2.55, 0.55, 0.55, 0.2, &b, lie(0.74));
            k.piece(J::Chest, Vec3::new(q * 1.9, ch + 0.32, 0.0), Vec3::new(0.9, 0.3, cd * 0.95), &st, Set::default());
        }
        k.head.stands = k.head.stands.max(0.72);
    } else {
        // a belt goes with trousers unless something else will be tied there
        let tied = top.is_some_and(|t| sewn(t.def()).tied != Tied::None);
        hoop(k, On::Trunk, high, high + 0.75, &|_| e + 0.1, lo, BAND);
        if !tied && !kid && !(s.tight && d.fabric == Fabric::Stretch) && (s.seams || s.crease || s.cargo || s.tied == Tied::Belt || sh.belt.is_some()) {
            belt(k, high + 0.05, high + 0.85, e + 0.2, sh.belt.map_or(if lum(cp.base) < 0.25 { tint(92.0, 66.0, 46.0) } else { HIDE }, hex), metal);
        }
    }
    if !kid { trim::sew(k, c, g, &Work { cp: Rc::new(cp), g: e, slot, gown: false, len: 12.0, arm: 0.0, seed: g.seed }); }
}

/// What of a garment hangs about the legs: with its folds, and with whatever is woven into its edge.
fn hang(k: &mut Maker, shape: &Shape, g: &Garment, c: Custom, body: &Cloth, at: f32, open: f32) {
    let d = g.def();
    let (s, q) = (sewn(d), d.cut);
    let len = Drape::long(shape, q.hem.min(14.0), q.skirt);
    let long = len * crate::body::drape::row(shape) / k.st.k;
    let h = (long.round().clamp(2.0, 18.0) * U as f32) as i32;
    let cp = super::skin::cloth(g, Way { span: [48.0, h as f32], hem: Some(h as f32), loose: 0.9, low: 10.0, weave: super::skin::weave(d.fabric), ..Way::default() });
    let (folds, deep) = s.fall.folds();
    let hem = if small(k) { None } else { hem(c, d, g.seed) };
    let (seed, stole) = (k.seed, if lum(cp.base) > 0.6 { tint(40.0, 66.0, 128.0) } else { second(&cp) });
    let paint = |t: &Tx, h: i32| -> Option<Tint> {
        let mut col = cp.at(t)?;
        let (f, m, low) = (t.side == Side::Front, (t.fx as f32 - 7.5).abs(), h - 1 - t.sy);
        if let Some(x) = hem { col = trim::hem(x, t, col, h, &cp, seed)?; } else if low == 0 { col = ramp(col, -0.16); }
        if s.fall == Fall::Pleated && t.sx % 2 == 0 { col = ramp(col, -0.10); }
        if s.fall == Fall::Wrap && f && (t.fx as f32 - 11.0 + t.sy as f32 * 0.12).abs() < 0.8 { col = ramp(col, -0.3); }
        if s.apron && f && m < 5.2 && (t.sy as f32) < h as f32 * 0.72 { return Some(ramp(IVORY, if m > 4.4 || t.sy as f32 > h as f32 * 0.72 - 2.0 { -0.14 } else { 0.0 } + patch(t.fx, t.sy, 5, 2, 2) * 0.03)); }
        if s.stole && f && m > 1.6 && m < 4.0 && low > 1 { return Some(stole); }
        if s.neck == Nk::Cross && f && t.fx > 9 && t.fx < 11 { col = ramp(col, -0.28); }
        if s.tabard && t.side.flat() && m < 4.7 { return Some(if m > 3.7 || low == 1 { second(&cp) } else { ramp(second(&cp), -0.12) }); }
        Some(col)
    };
    let cut = Drape { from: q.hem.min(14.0), len, flare: q.flare, ..Drape::default() };
    skirt(k, shape, &Skirt { slot: g.slot(), cut, rows: q.skirt, g: at, folds, deep, open, paint: &paint });
    let _ = body;
}

// ------------------------------------------------------------------------------------------------- the feet
fn on_feet(k: &mut Maker, g: &Garment, c: Custom) {
    let d = g.def();
    let (s, sh) = (sewn(d), shop(c));
    let st = s.shoe.unwrap_or(Shoe::Flat);
    let boot = st == Shoe::Boot;
    let slot = Slot::FeetOuter;
    let weave = if s.fur { Weave::Fur } else if s.plate { Weave::Plate } else { super::skin::weave(d.fabric) };
    let cp = super::skin::cloth(g, Way { span: [18.0, 18.0], weave, whole: g.quality < 5, lively: 0.07, ..Way::default() });
    let dark = lum(cp.base) < 0.2;
    let sole = match st { Shoe::Sneaker => tint(236.0, 234.0, 228.0), Shoe::Clog | Shoe::Geta => tint(156.0, 114.0, 66.0), Shoe::Oxford | Shoe::Heel => tint(34.0, 28.0, 27.0), _ if dark => ramp(cp.base, -0.45), _ => tint(62.0, 46.0, 36.0) };
    let bare = matches!(st, Shoe::Sandal | Shoe::Geta);
    let (high, grow): (f32, f32) = (match st { Shoe::Geta => 0.7, Shoe::Heel => 0.3, _ => 0.44 }, if bare { 0.12 } else { 0.24 });
    let q = k.m().foot();
    let w = q.wide + grow * 2.0;
    // the sole, in two so that it bends where the foot does; and its teeth, or a heel under it. (It is worked into the floor: nobody grows by it)
    let (split, fore) = (q.heel - q.ball + grow, q.ball - q.toe + grow);
    let f = tile(k, 4.0, f32::max(high, 0.5), 5.0, sole, 0.1, Some(&|t| (t.side == Side::Top).then(|| Some(ramp(sole, -0.1)))));
    let cp2 = Rc::new(cp.clone());
    for i in 0..2 {
        let (ankle, toe) = (J::Ankle(i), J::Toe(i));
        k.piece(ankle, Vec3::new(0.0, high * 0.5 - 0.02, q.ball + split * 0.5), Vec3::new(w + 0.12, high, split), &f, Set::default());
        k.piece(toe, Vec3::new(0.0, high * 0.5 - 0.02, -fore * 0.5), Vec3::new(w + 0.12, high, fore), &f, Set::default());
        if st == Shoe::Heel { let f = swatch(k, ramp(cp.base, -0.2), 0.25); k.piece(ankle, Vec3::new(0.0, 0.3, q.heel + 0.1), Vec3::new(w * 0.5, 0.6, 0.6), &f, Set { taper: [0.7; 2], ..Set::default() }); }
    }
    if st == Shoe::Geta {
        let c2 = if (lum(cp.base) - lum(cp.second)).abs() > 0.18 { cp.second } else { tint(176.0, 40.0, 46.0) };
        let f = swatch(k, c2, 0.25);
        for i in 0..2 { for e in BOTH { k.piece(J::Toe(i), Vec3::new(e * w * 0.24, q.low + 0.08, -0.5), Vec3::new(0.42, 0.24, 1.7), &f, Set { rot: [0.0, e * -0.5, 0.0], ..Set::default() }); } }
        return;
    }
    if st == Shoe::Sandal {
        let f = strip(k, 0.8, cp.base, 0.1, "sandal", None);
        for i in 0..2 {
            k.piece(J::Toe(i), Vec3::new(0.0, q.low * 0.5, -0.75), Vec3::new(w + 0.1, q.low + 0.24, 0.75), &f, Set::default());
            k.piece(J::Ankle(i), Vec3::new(0.0, q.high * 0.55, q.ball + 0.7), Vec3::new(w + 0.1, q.high + 0.3, 0.7), &f, Set::default());
            hoop(k, On::Leg(i), 10.4, 10.95, &|_| 0.12, cp.base, BAND);
            if matches!(c, Custom::Ossu | Custom::Wild) { for r in [9.3, 8.2] { hoop(k, On::Leg(i), r, r + 0.45, &|_| 0.1, cp.base, BAND); } }
        }
        if let Some(t) = on_shoe(c, d, g.seed).filter(|_| !small(k)) { trim::shoe(k, t, grow); }
        return;
    }
    // the foot of it
    let lace = if lum(cp.base) > 0.6 { tint(70.0, 60.0, 60.0) } else { tint(226.0, 218.0, 200.0) };
    let cap = if st == Shoe::Sneaker { tint(240.0, 238.0, 232.0) } else { ramp(cp.base, if dark { 0.16 } else { -0.12 }) };
    let upper = |k: &mut Maker, toe: bool| {
        let cp = cp2.clone();
        cut_from(k, &cp2, q.wide, if toe { q.low } else { q.high }, if toe { 2.0 } else { 3.0 }, 0.0, Some(&|t| {
            let (x, y, w, h) = (t.fx, t.fy, t.fw, t.fh);
            if st == Shoe::Sneaker {
                if !toe && t.side == Side::Top && x > 1 && x < w - 2 && y % 2 == 0 { return Some(Some(lace)); }
                if toe && (t.side == Side::Front || t.side != Side::Top && y > h - 3) { return Some(Some(cap)); }
                if !toe && !t.side.flat() && !t.side.end() && (x + y) % 4 == 1 { return Some(Some(cp.second)); }
            }
            if st == Shoe::Wraps && (y + (x >> 1)) % 3 == 0 { return Some(Some(ramp(cp.base, -0.24))); }
            if s.plate && y % 2 == 0 { return Some(Some(ramp(cp.base, 0.22))); }
            (toe && t.side == Side::Top && y == h - 1 && !dark).then(|| Some(ramp(cp.base, 0.2)))
        }))
    };
    let (heel, toe) = (upper(k, false), upper(k, true));
    for i in 0..2 {
        super::skin::feet(k, i, grow, 0.2, Some([heel, toe]));
        if matches!(st, Shoe::Loafer | Shoe::Flat) { let f = swatch(k, if st == Shoe::Flat { cp.second } else { ramp(cp.base, 0.25) }, 0.25); k.piece(J::Toe(i), Vec3::new(0.0, q.low + 0.25, -0.35), Vec3::new(w * 0.62, 0.22, 0.6), &f, Set::default()); }
    }
    if matches!(st, Shoe::Flat | Shoe::Loafer | Shoe::Heel) { if let Some(t) = on_shoe(c, d, g.seed).filter(|_| !small(k)) { trim::shoe(k, t, grow); } return; }
    // (a tongue, so that nobody sees a sock when a foot is stretched)
    let f = swatch(k, ramp(cp.base, -0.12), 0.1);
    for i in 0..2 { k.piece(J::Ankle(i), Vec3::new(0.0, q.high + 0.42, -k.m().ankle_w * 0.12), Vec3::new(q.wide * 0.96, 1.5, k.m().ankle_w * 0.92), &f, Set { rot: [-0.12, 0.0, 0.0], ..Set::default() }); }
    // the shaft
    let first = if boot { leg_row(d.cut.legs).clamp(6.2, 9.8) } else { 10.4 };
    let gs = if boot { 0.27 } else { 0.2 };
    let laces = s.laced || st == Shoe::Boot && !s.plate && !s.fur && !s.buttons && g.seed % 2 == 0;
    let shaft = |k: &mut Maker| -> Option<Bolt> {
        let b = Bolt::new(k, 4.0, 12.0 - first.floor(), 4.0, first.floor())?;
        b.lay(k, first, 12.0, |t, r| {
            let mut col = cp.at(t)?;
            if laces && t.side == Side::Front && t.fx > 2 && t.fx < 5 { col = if t.sy % 2 == 1 { lace } else { ramp(cp.base, -0.4) }; }
            if st == Shoe::Wraps && (t.sy + (t.sx >> 2)) % 3 == 0 { col = ramp(col, -0.24); }
            if r == (first * 2.0).round() as i32 { col = ramp(col, 0.14); }
            Some(col)
        });
        Some(b)
    };
    let Some(mut b) = shaft(k) else { return };
    let fur = if s.fur { Some(FUR) } else { sh.fur.filter(|_| boot).map(hex) };
    for i in 0..2 {
        if i == 1 && marked(k, g) { b = shaft(k).unwrap_or(b); }
        shell(k, slot, On::Leg(i), &b, first, 11.25, &|r| { let g = gs + if r < first + 0.5 { 0.05 } else { 0.0 }; [g, g, g, 0.0] }, Around { top: true, ..AROUND });
        if boot {
            hoop(k, On::Leg(i), first, first + if fur.is_some() { 1.0 } else { 0.6 }, &|_| gs + if fur.is_some() { 0.3 } else { 0.07 }, fur.unwrap_or_else(|| ramp(cp.base, if dark { 0.12 } else { -0.16 })), Band { lively: if fur.is_some() { 0.34 } else { 0.06 }, ..BAND });
            if s.buttons { hoop(k, On::Leg(i), 10.1, 10.6, &|_| gs + 0.12, ramp(cp.base, -0.3), BAND); }
            if s.plate || d.id == "shinplates" {
                let m = if s.plate { of(g.a) } else { STEEL };
                let f = tile(k, 2.4, 10.8 - first, 0.5, m, 0.14, Some(&|t| (t.side == Side::Front && t.fy % 5 == 4).then(|| Some(ramp(m, -0.34)))));
                on_limb(k, On::Leg(i), (first + 10.6) * 0.5, 2.5, (10.4 - first) * 1.1, 0.4, &f, Stuck { g: gs + 0.04, side: 0.0, ..STUCK });
            }
        }
    }
    if let Some(t) = on_shoe(c, d, g.seed).filter(|_| !small(k)) { trim::shoe(k, t, grow); }
}

// ------------------------------------------------------------------------------------------------- the trunk and the arms
fn cross_top(y: f32) -> f32 {
    10.5 - y * 0.45
}
fn cross_under(y: f32) -> f32 {
    4.5 + y * 0.55
}
fn obi_colour(cp: &Cloth) -> Tint {
    if (lum(cp.base) - lum(cp.second)).abs() > 0.2 { cp.second } else if lum(cp.base) > 0.5 { tint(150.0, 40.0, 60.0) } else { tint(214.0, 176.0, 72.0) }
}

fn over(k: &mut Maker, shape: &Shape, g: &Garment, c: Custom, low: Option<&Garment>, coat: Option<&Garment>) {
    let d = g.def();
    let (mut s, q, sh, kid) = (sewn(d), d.cut, shop(c), small(k));
    let grown = k.m().grow > 0.5;
    // (what the people of the woods and fields do to every shirt they lay hands on)
    if sh.flaps && !kid && matches!(d.id, "tunic" | "henley" | "shirt" | "plaid") && g.seed % 5 < 3 { (s.neck, s.yoke, s.cuffs) = (Nk::Flaps, g.seed % 5 < 2, true); }
    if sh.cuffs && !kid && matches!(s.kind, Kind::Shirt | Kind::Tunic) { s.cuffs = true; }
    let loose = s.loose || matches!(s.kind, Kind::Robe | Kind::Sweater | Kind::Tunic);
    let gown = q.skirt > 9.0;
    let weave = match s.kind { Kind::Sweater => Weave::Knit, _ if s.quilted => Weave::Quilt, _ => super::skin::weave(d.fabric) };
    let cp = Rc::new(super::skin::cloth(g, Way { span: [48.0, 24.0], weave, loose: if loose { 1.0 } else { 0.4 }, lively: 0.08, ..Way::default() }));
    let (c2, hi, lo, me) = (cp.second, ramp(cp.base, 0.42), ramp(cp.base, -0.3), metal(c));
    let e = if s.tight { 0.13 } else if matches!(s.kind, Kind::Tee | Kind::Tank) { 0.17 } else if loose { 0.3 } else { 0.2 };
    let skirted = low.is_some_and(|x| x.def().cut.skirt > 0.0);
    let len = trunk_row(q.hem.max(1.0)).min(12.0).max(4.4);
    let tail_ = s.tied == Tied::Knot && !kid;
    let tucked = !gown && skirted && len > 8.6;
    let end = if tail_ { len.min(8.2) } else if tucked { 8.6 } else { len };
    let off = s.neck == Nk::Off;
    let r0 = if off { 1.6 } else if s.kind == Kind::Wrap { trunk_row(q.top) } else { 0.0 };
    let slot = Slot::OuterTop;
    let under = tint(240.0, 238.0, 230.0);
    let hem_t = len * 2.0;
    let seed = cp.seed;
    let cloth = cp.clone();
    // ---- the cloth: necklines cut from the front; what is only drawn is drawn
    let paint = move |t: &Tx, r: i32| -> Option<Tint> {
        let (x, f, b) = (t.fx, t.side == Side::Front, t.side == Side::Back);
        let (m, y) = ((x as f32 - 7.5).abs(), r as f32);
        if f {
            let gone = match s.neck {
                Nk::V => y < 6.0 - m * 1.1, Nk::Scoop | Nk::Lace | Nk::Ruffle => r < 4 && m < 5.0 - y, Nk::Laced => y < 6.0 - m * 1.6, Nk::Torn => y < 2.0 + noise(x, 1, seed) * 2.0 && m < 4.4, Nk::Crew => r < 1 && m < 2.5, Nk::Square => r < 4 && m < 4.4,
                Nk::Strap => r < 4 && (m > 5.6 || m < 3.4 && r < 3), _ => false,
            };
            if gone { return None; }
            if s.neck == Nk::Cross && r < 6 && x as f32 > cross_under(y) + 0.4 && (x as f32) < cross_top(y) - 0.4 { return Some(under); }
        }
        if s.neck == Nk::Strap && r < 4 && (!t.side.flat() || b && !(3.4..=5.6).contains(&m)) && s.kind != Kind::Wrap { return None; }
        let mut col = cloth.at(t)?;
        if s.mesh && (x + r) % 2 == 0 && r > 2 { return None; }
        if s.torn && cloth.q > 2 && y >= hem_t - 2.0 && noise(t.sx >> 1, 7, seed) < 0.4 { return None; }
        if (8..16).contains(&r) && t.side.flat() { col = ramp(col, if r < 10 { -0.1 } else { -0.07 }); }
        if y >= hem_t - 1.0 { col = ramp(col, -0.16); }
        if s.pocket && f && (12..16).contains(&r) && m < 5.0 { col = ramp(col, if r == 12 { -0.3 } else { -0.1 }); }
        if s.laced && f && m < 1.6 && r > 6 && r < 15 { col = if r % 2 == 1 { ramp(col, -0.3) } else { cloth.second }; }
        if s.zip && f && x == 7 { col = if r % 2 == 1 { tint(196.0, 196.0, 202.0) } else { tint(128.0, 128.0, 136.0) }; }
        if s.kind == Kind::Robe && s.neck != Nk::Cross && f && m < 1.0 { col = ramp(col, -0.3); }
        if s.tag && f && (8..12).contains(&r) && m < 5.0 && noise(x, 0, seed + 5) < 0.55 { col = INK; }
        if s.tabard && t.side.flat() && m < 4.7 { col = if m > 3.7 { second(&cloth) } else { ramp(second(&cloth), -0.12) }; }
        // (panels, a yoke, a brocade's border: what the old patterns were for)
        match g.pat {
            Pattern::Panel if !t.side.flat() => col = mix(col, cloth.second, 0.75),
            Pattern::Hazard if f && (8..12).contains(&r) && m < 5.0 && noise(x, 0, seed) < 0.55 => col = cloth.second,
            _ => {}
        }
        Some(col)
    };
    let body = Bolt::over(k.s.plots.body);
    body.lay(k, r0, len, paint);
    if !off && s.kind != Kind::Wrap { body.lid(k, Side::Top, |t| if s.neck == Nk::Strap && !((2..5).contains(&t.fx) || (11..14).contains(&t.fx)) { None } else { cp.at(t) }); }
    if len >= 11.9 && !gown { body.lid(k, Side::Bottom, |t| cp.at(t)); }
    let grow = |r: f32| -> [f32; 4] {
        let g = e + if loose && r > 5.0 { 0.12 } else { 0.0 } + if gown || r < 7.5 { 0.0 } else { (r - 7.5) * if loose { 0.05 } else { 0.02 } } + if tail_ && r > 6.0 { 0.04 } else { 0.0 };
        [g, g, g, 0.0]
    };
    let to = if q.skirt > 0.0 { len.min(8.6) } else { end };
    shell(k, slot, On::Trunk, &body, r0, to, &grow, Around { top: !off && s.kind != Kind::Wrap, bottom: len >= 11.9 && !gown && q.skirt <= 0.0, ..AROUND });
    k.head.stands = k.head.stands.max(e + 0.1);
    if q.skirt <= 0.0 && !tail_ && !tucked && len < 11.9 { hoop(k, On::Trunk, len - 0.55, len, &|r| grow(r)[0] + 0.07, if s.kind == Kind::Sweater { lo } else { ramp(cp.base, -0.14) }, Band { lively: 0.06, top: false, ..BAND }); }

    // ---- the arms
    let rows = if q.sleeve <= 0.0 { 0.0 } else { match s.sleeve { Sl::Puff => arm_row(q.sleeve).max(3.4), Sl::Wide => arm_row(q.sleeve).min(7.4), _ => arm_row(q.sleeve).max(1.2) } };
    let long = rows > 8.0;
    if rows > 0.0 {
        let ga = e + if loose { 0.05 } else { 0.0 };
        let up = |r: f32| -> [f32; 4] { let g = ga + if s.sleeve == Sl::Puff { if r > 0.4 && r < rows - 0.7 { 0.62 } else { 0.2 } } else if r > rows - 1.5 { 0.06 } else { 0.0 } + if r < 0.2 { 0.02 } else { 0.0 }; [g, g, g, 0.0] };
        let first = if off { 1.2 } else { 0.0 };
        for i in 0..2 {
            let a = Bolt::over(k.s.plots.arms[i]);
            a.lay(k, first, rows, |t, r| {
                let mut col = cp.at(t)?;
                if s.mesh && (t.fx + r) % 2 == 0 { return None; }
                if s.sleeve == Sl::Puff && t.fx % 2 == 1 { col = ramp(col, -0.12); }
                if s.torn && cp.q > 2 && r as f32 >= rows * 2.0 - 2.0 && noise(t.sx >> 1, 9, seed) < 0.4 { return None; }
                if g.pat == Pattern::Panel && !t.side.flat() && t.fx == t.fw / 2 { col = cp.second; }
                Some(col)
            });
            if !off { a.lid(k, Side::Top, |t| cp.at(t).map(|c| ramp(c, 0.14))); }
            shell(k, slot, On::Arm(i), &a, first, rows, &up, Around { top: !off, ..AROUND });
            if s.sleeve == Sl::Wide { bell(k, i, &cp, slot, rows - 0.3, ga, 1.0); } else if !s.torn {
                let rolled = s.sleeve == Sl::Rolled;
                let w = if rolled { 1.0 } else if long { 0.75 } else if s.cuffs { 0.85 } else { 0.5 };
                let r = rows - if long { 0.3 } else { 0.1 };
                let col = if rolled { ramp(cp.base, 0.16) } else if s.cuffs { if lum(c2) < 0.3 { c2 } else { INK } } else { ramp(cp.base, if s.kind == Kind::Sweater { -0.22 } else { -0.14 }) };
                hoop(k, On::Arm(i), r, r + w, &|_| ga + 0.13, col, Band { lively: 0.07, ..BAND });
                if long && s.cuffs { let f = swatch(k, me, 0.6); on_limb(k, On::Arm(i), rows, 0.4, 0.4, 0.2, &f, Stuck { g: ga + 0.13, ..STUCK }); }
            }
        }
    } else if s.kind != Kind::Wrap && s.neck != Nk::Strap {
        for i in 0..2 { hoop(k, On::Arm(i), 0.1, 0.7, &|_| e + 0.16, lo, BAND); }
    }
    let w = Work { cp: cp.clone(), g: e, slot, gown, len, arm: rows, seed: g.seed };
    let covered = coat.is_some_and(|x| x.def().id != "cloak");
    neckline(k, &s, &w, c, [hi, lo, c2], covered, grown);
    front(k, &s, &w, c, covered);

    // ---- from the waist down
    if q.skirt > 0.0 { hang(k, shape, g, c, &cp, e + 0.08, 0.0); }
    // ---- round the waist
    let waist = q.hem.min(14.0) / 20.0;
    let at = if waist <= 0.71 { trunk_row(q.hem.min(14.0)) } else { 7.4 };
    match s.tied {
        Tied::Obi if kid => { let ob = obi_colour(&cp); hoop(k, On::Trunk, 6.4, 7.4, &|_| e + 0.24, ob, BAND); }
        Tied::Obi => {
            let ob = obi_colour(&cp);
            let taiko = gown && !k.m().male;
            let a = if taiko { [5.3, 8.2] } else if !k.m().male { [5.7, 8.0] } else { [6.4, 7.9] };
            hoop(k, On::Trunk, a[0], a[1], &|_| e + 0.26, ob, BAND);
            if taiko { hoop(k, On::Trunk, 6.55, 6.95, &|_| e + 0.38, tint(214.0, 70.0, 92.0), BAND); }
            knot_behind(k, taiko, ob);
        }
        Tied::Sash => { let x = second(&cp); hoop(k, On::Trunk, 6.6, 8.1, &|_| e + 0.2, x, BAND); tie(k, -1.9, 7.5, x, Bow { g: e + 0.24, len: 4.2, ..BOW }); }
        Tied::Belt if !kid => belt(k, at - 0.5, at + 0.45, e + 0.24, sh.belt.map_or(HIDE, hex), me),
        Tied::Belt => hoop(k, On::Trunk, at - 0.4, at + 0.3, &|_| e + 0.2, HIDE, BAND),
        Tied::Knot if !kid => {
            // the wanderers' knot: a dark sash wound round and tied at the hip, the shirt's tail under it
            let x = if lum(c2) < 0.34 { c2 } else { INK };
            if !tucked {
                let f = cut_from(k, &cp, 4.6, 2.5, 0.3, 0.0, Some(&|t| (t.side == Side::Front && (t.fy >= t.fh - 1 && (t.fx < 2 || t.fx > 6) || t.fy >= t.fh - 2 && t.fx < 1)).then_some(None)));
                on(k, 0.1, 9.9, 4.6, 2.5, 0.28, &f, lie(0.26));
                let f = cut_from(k, &cp, 5.0, 1.7, 0.3, 0.0, None);
                on(k, 0.0, 9.4, 5.2, 1.7, 0.28, &f, behind(0.26));
            }
            hoop(k, On::Trunk, 6.75, 8.45, &|_| e + 0.2, x, Band { lively: 0.2, ..BAND });
            hoop(k, On::Trunk, 7.0, 7.9, &|_| e + 0.3, ramp(x, 0.06), Band { lively: 0.2, ..BAND });
            tie(k, -2.0, 7.9, x, Bow { g: e + 0.24, len: 3.2, ..BOW });
        }
        _ => {}
    }
    if s.tied != Tied::None { k.head.stands = k.head.stands.max(e + 0.34); }
    // the workers' harness: a strap from the shoulder to the hip, its buckle
    if let Some(b) = sh.brace.map(hex).filter(|_| !gown && !covered && !kid && matches!(s.kind, Kind::Shirt | Kind::Tee | Kind::Tunic | Kind::Sweater) && d.formal < 0.5 && g.seed % 3 == 1) {
        let f = strip(k, 5.0, b, 0.1, "brace", None);
        let q = if g.seed % 2 == 1 { 1.0 } else { -1.0 };
        on(k, q * 0.55, 2.0, 0.85, 3.4, 0.26, &f, tilted(e + 0.06, q * -30.0));
        on(k, q * -1.3, 5.3, 0.85, 4.6, 0.26, &f, tilted(e + 0.06, q * -22.0));
        on(k, q * -0.2, 3.4, 0.85, 8.2, 0.26, &f, Lie { tilt: q * 30.0, ..behind(e + 0.08) });
        let f = swatch(k, me, 0.5);
        on(k, q * -0.35, 3.5, 1.1, 1.0, 0.34, &f, tilted(e + 0.24, q * -28.0));
    }
    // what this people's makers put on it, as far as nothing is worn over it
    if !covered && !kid { trim::sew(k, c, g, &w); }
    if s.scarf { let x = Garment { a: g.b, ..g.clone() }; scarf(k, &x, e); }
}

/// Has anything been done to them, or to that? (Then the two sides of it are no longer alike, and each is painted by itself.)
fn marked(k: &Maker, g: &Garment) -> bool {
    !g.torn.is_empty() || !k.look.marks.is_empty() || !k.look.severed.is_empty()
}

/// A wide sleeve from the elbow: it opens towards the hand and hangs down behind it.
fn bell(k: &mut Maker, i: usize, cp: &Cloth, slot: Slot, r0: f32, g: f32, wide: f32) {
    let apart = k.look.shown(slot).is_some_and(|g| marked(k, g));
    let key = (rgb(cp.base), 1000 + cp.seed, 7, if apart { i as i32 } else { 0 });
    let b = match k.strips.get(&key) {
        Some(f) => { let q = f[Side::Right.i()].unwrap_or([0.0; 4]); Bolt { p: Plot { base: [q[0], q[1] - 5.0], over: [q[0], q[1] - 5.0], w: 5.0, h: 5.0, d: 5.0 }, over: false, r0: 7.0 } }
        None => {
            let Some(b) = Bolt::new(k, 5.0, 5.0, 5.0, 7.0) else { return };
            b.lay(k, 7.0, 12.0, |t, _| cp.at(&Tx { sy: t.sy + 14, ..*t }).map(|c| if t.sy >= 9 { ramp(c, -0.16) } else { c }));
            k.strips.insert(key, b.p.faces(false));
            b
        }
    };
    shell(k, slot, On::Arm(i), &b, r0.max(7.0), 11.3, &|r| { let t = ((r - 7.0) / 4.3).clamp(0.0, 1.0); [g + 0.14 + t * 0.75 * wide, g + 0.14 + t * 0.35 * wide, g + 0.14 + t * 2.0 * wide, t * -0.4] }, AROUND);
}

/// What is round the neck, and lies on the breast.
fn neckline(k: &mut Maker, s: &Sewn, w: &Work, c: Custom, [hi, lo, c2]: [Tint; 3], covered: bool, grown: bool) {
    let (cp, g) = (w.cp.clone(), w.g);
    let m = k.m().clone();
    let light = if lum(cp.base) > 0.72 { ramp(cp.base, -0.12) } else { ramp(cp.base, 0.72) };
    let fur = shop(c).fur.map_or(FUR, hex);
    match s.neck {
        Nk::Flaps => {
            // over a dark collar two pale flaps from the neck to the breastbone; and where there is a yoke a pale band across the breast in two halves, stepped at its ends, a patch of light
            // on each, and a tongue of cloth between
            let dk = if lum(c2) < 0.3 { c2 } else { INK };
            neck_ring(k, -0.62, 0.86, 0.3, dk, 0.0, BAND);
            let f = swatch(k, dk, 0.03);
            on(k, 0.0, 0.75, 2.9, 1.5, 0.2, &f, Lie { taper: [0.45, 1.0], ..lie(g * 0.8) });
            let f = plain(k, 1.35, 2.5, 0.4, ramp(cp.base, 0.34));
            for q in BOTH { on(k, q * 1.74, 0.86, 1.35, 2.3, 0.36, &f, tilted(g + 0.02, q * -44.0)); }
            let f = plain(k, 5.0, 2.0, 0.5, ramp(cp.base, 0.24));
            on(k, 0.0, 1.0, 5.2, 1.9, 0.3, &f, behind(g + 0.02));
            if s.yoke && grown && !covered {
                let y = tile(k, 3.0, 2.0, 0.5, light, 0.045, Some(&|t| (t.side == Side::Front && t.fx > 1 && t.fx < 4 && t.fy > 0 && t.fy < 3).then(|| Some(ramp(light, 0.3)))));
                let (e, n) = (tile(k, 0.5, 1.0, 0.5, light, 0.045, None), m.chest_w / 5.3);
                for q in BOTH { on(k, q * 1.5 * n, 2.85, 3.0 * n, 2.1, 0.5, &y, lie(g + 0.12)); on(k, q * 3.1 * n, 2.7, 0.42, 0.95, 0.4, &e, lie(g + 0.07)); }
                let f = plain(k, 0.6, 1.8, 0.5, ramp(cp.base, 0.1));
                on(k, -0.05, 3.9, 0.62, 1.8, 0.3, &f, lie(g + 0.36));
            }
        }
        Nk::Collar => {
            let col = if s.tie || s.bow { tint(244.0, 242.0, 236.0) } else { ramp(cp.base, if lum(cp.base) > 0.7 { -0.05 } else { 0.22 }) };
            let f = plain(k, 2.0, 1.0, 0.4, col);
            neck_ring(k, -0.6, 0.8, 0.26, col, 0.0, BAND);
            for q in BOTH { on(k, q * 1.2, 0.72, 2.0, 1.0, 0.36, &f, tilted(g + 0.04, q * -34.0)); }
        }
        Nk::Stand | Nk::High => {
            let high = s.neck == Nk::High;
            neck_ring(k, -0.62, if high { 1.05 } else { 0.85 }, 0.28, ramp(cp.base, -0.16), 0.0, BAND);
            if high { let f = plain(k, 2.2, 1.0, 0.5, lo); on(k, 0.0, 0.9, 2.2, 1.0, 0.24, &f, lie(g + 0.02)); }
        }
        Nk::Turtle => { neck_ring(k, -0.65, 1.0, 0.34, ramp(cp.base, 0.08), 0.0, BAND); neck_ring(k, -0.65, 0.5, 0.46, lo, 0.0, BAND); }
        Nk::Hood => hood_down(k, &cp, g),
        Nk::Ruffle => {
            neck_ring(k, -0.55, 0.85, 0.42, ramp(IVORY, 0.05), 0.25, Band { key: "ruff", f: Some(&|t| (t.fx % 2 == 1).then(|| Some(ramp(IVORY, -0.16)))), ..BAND });
            let f = tile(k, 2.0, 1.1, 0.5, IVORY, 0.1, Some(&|t| if t.side != Side::Front || t.fx % 2 == 0 { None } else { Some((t.fy < t.fh - 1).then(|| ramp(IVORY, -0.12))) }));
            for i in 0..3 { on(k, 0.0, 1.0 + i as f32 * 1.05, 2.1 - i as f32 * 0.42, 1.15, 0.5, &f, lie(g + 0.1 + i as f32 * 0.07)); }
        }
        Nk::V => { let f = plain(k, 0.7, 3.3, 0.5, if s.stole { second(&cp) } else { ramp(cp.base, 0.18) }); for q in BOTH { on(k, q * 1.2, 1.35, 0.7, 3.4, 0.26, &f, tilted(g + 0.02, q * 38.0)); } }
        Nk::Laced => {
            let f = plain(k, 0.6, 2.8, 0.5, ramp(cp.base, 0.18));
            for q in BOTH { on(k, q * 0.85, 1.3, 0.6, 2.9, 0.26, &f, tilted(g + 0.02, q * 16.0)); }
            let f = swatch(k, IVORY, 0.25);
            for i in 0..3 { on(k, 0.0, 1.0 + i as f32 * 0.75, 1.5 - i as f32 * 0.35, 0.28, 0.2, &f, tilted(g + 0.2, if i % 2 == 1 { 14.0 } else { -14.0 })); }
        }
        Nk::Cross => {
            // the left over the right, always: a band from beside the neck to the other hip, and one from the other side that goes under it
            let e = if lum(cp.base) > 0.5 { ramp(cp.base, -0.3) } else { ramp(cp.base, 0.24) };
            let f = plain(k, 0.95, 4.0, 0.5, e);
            on(k, -1.35, 1.2, 0.95, 2.9, 0.24, &f, tilted(g + 0.03, -36.0));
            on(k, 1.15, 1.7, 0.95, 3.9, 0.28, &f, tilted(g + 0.08, 34.0));
            on(k, -1.35, 4.9, 0.95, 3.6, 0.28, &f, tilted(g + 0.08, 28.0));
            neck_ring(k, -0.6, 0.75, 0.24, e, 0.0, Band { skip: &[Side::Front], ..BAND });
        }
        Nk::Off => {
            let e = if lum(cp.base) > 0.7 { ramp(cp.base, -0.08) } else { hi };
            let fr = |t: &Tx| if t.fy == t.fh - 1 && t.fx % 3 == 0 { Some(Some(ramp(e, -0.3))) } else if t.fx % 2 == 1 { Some(Some(ramp(e, -0.08))) } else { None };
            hoop(k, On::Trunk, 1.5, 3.0, &|_| g + 0.32, e, Band { f: Some(&fr), key: "frill", ..BAND });
            for i in 0..2 { hoop(k, On::Arm(i), 1.3, 3.0, &|_| g + 0.4, e, Band { f: Some(&fr), key: "frill", ..BAND }); }
        }
        Nk::Crew if s.kind != Kind::Wrap => neck_ring(k, -0.55, 0.5, 0.3, ramp(cp.base, -0.12), 0.0, BAND),
        Nk::Scoop | Nk::Lace | Nk::Square => { let f = plain(k, 3.0, 0.5, 0.5, ramp(cp.base, 0.2)); on(k, 0.0, if s.neck == Nk::Square { 2.2 } else { 1.95 }, 3.2, 0.45, 0.24, &f, lie(g + 0.02)); }
        _ => {}
    }
    if s.fur { neck_ring(k, -0.9, 1.2, 0.9, fur, 0.2, Band { lively: 0.34, ..BAND }); }
}
/// Thrown back: a roll about the neck, the bag of it between the shoulders, and its strings.
fn hood_down(k: &mut Maker, cp: &Cloth, g: f32) {
    let m = k.m().clone();
    let (f, i) = (cut_from(k, cp, 5.0, 2.4, 2.0, 0.05, None), cut_from(k, cp, 3.6, 1.2, 1.0, -0.45, None));
    let set = Set::default();
    k.piece(J::Chest, Vec3::new(0.0, m.chest_h - 0.55, m.chest_d * 0.5 + 0.75 + g), Vec3::new(m.chest_w * 0.9, 2.5, 1.7), &f, Set { taper: [0.7, 0.6], ..set });
    k.piece(J::Chest, Vec3::new(0.0, m.chest_h + 0.5, m.chest_d * 0.5 + 0.4 + g), Vec3::new(m.chest_w * 0.66, 0.5, 1.6), &i, set);
    for q in BOTH {
        k.piece(J::Chest, Vec3::new(q * (m.neck_w * 0.5 + 0.75), m.chest_h + 0.12, 0.1), Vec3::new(1.0, 0.95, m.chest_d + 0.7), &f, Set { rot: [0.12, 0.0, q * -0.3], ..set });
        on(k, q * 0.95, 0.75, 1.9, 0.9, 0.6, &f, tilted(g, q * -30.0));
        let b = k.strand(J::Chest, Vec3::new(q * 0.8, m.chest_h - 1.05, -m.chest_d * 0.5 - 0.75 - g), &[Vec3::new(0.0, -0.95, 0.0), Vec3::new(0.0, -0.85, 0.0)], Hang { stiff: 0.1, weight: 0.7, keep: keep::CHEST, thick: 0.12, ..Hang::default() });
        for (i, j) in b.iter().enumerate() { let f = swatch(k, if i > 0 { ramp(IVORY, -0.1) } else { IVORY }, 0.25); k.piece(*j, Vec3::new(0.0, -0.42, 0.0), Vec3::new(0.22, 0.95, 0.22), &f, set); }
    }
}

/// Buttons, a tie, a bow, a waistcoat, pockets, badges, a bib.
fn front(k: &mut Maker, s: &Sewn, w: &Work, c: Custom, covered: bool) {
    let (cp, g, m) = (w.cp.clone(), w.g, k.m().clone());
    let button = swatch(k, shop(c).metal.map_or_else(|| against(cp.base, 0.5), hex), 0.5);
    if s.waistcoat && !covered {
        let vc = Cloth::new(cp.second, cp.base, Print::None, cp.q, w.seed ^ 5, Way { span: [48.0, 18.0], weave: Weave::Wool, lively: 0.08, ..Way::default() });
        if let Some(b) = Bolt::new(k, 8.0, 9.0, 4.0, 0.0) {
            b.lay(k, 0.4, 8.4, |t, r| if t.side == Side::Front && (t.fx as f32 - 7.5).abs() < 3.4 - r as f32 * 0.32 || !t.side.flat() && r < 3 { None } else { vc.at(t) });
            shell(k, w.slot, On::Trunk, &b, 0.4, 8.4, &|_| [g + 0.14, g + 0.14, g + 0.14, 0.0], AROUND);
            let f = swatch(k, metal(c), 0.6);
            for i in 0..3 { on(k, -0.15, 5.2 + i as f32, 0.4, 0.4, 0.18, &f, lie(g + 0.14)); }
            let f = swatch(k, ramp(vc.base, -0.3), 0.25);
            for q in BOTH { on(k, q * 2.0, 6.5, 1.3, 0.35, 0.16, &f, lie(g + 0.14)); }
        }
    } else if s.buttons && s.neck != Nk::Flaps && !covered {
        let n = if w.len > 8.0 { 4 } else { 3 };
        for i in 0..n { on(k, 0.0, 2.2 + i as f32 * 1.5, 0.4, 0.4, 0.18, &button, lie(g)); }
        let f = cut_from(k, &cp, 0.9, 6.0, 0.5, 0.1, None);
        on(k, 0.0, 4.5, 0.9, 6.6, 0.08, &f, lie(g - 0.02));
    }
    if s.tie { necktie(k, cp.second, g); }
    if s.bow {
        let l = lum(cp.second);
        let e = if l > 0.2 && l < 0.85 { cp.second } else { tint(204.0, 56.0, 78.0) };
        let (f, n) = (plain(k, 1.5, 1.2, 0.5, e), plain(k, 0.7, 0.8, 0.5, ramp(e, -0.12)));
        for q in BOTH { on(k, q * 1.05, 1.3, 1.5, 1.2, 0.42, &f, tilted(g + 0.14, q * 14.0)); on(k, q * 0.5, 2.5, 0.6, 1.4, 0.2, &f, tilted(g + 0.12, q * 14.0)); }
        on(k, 0.0, 1.3, 0.75, 0.8, 0.55, &n, lie(g + 0.14));
    }
    if s.apron {
        let col = if w.gown { IVORY } else { mix(IVORY, cp.second, 0.55) };
        let (f, st, sw) = (tile(k, 4.4, 3.6, 0.3, col, 0.04, None), strip(k, 3.0, col, 0.1, "apron", None), swatch(k, col, 0.25));
        on(k, 0.0, 4.8, 4.2, 3.6, 0.22, &f, lie(g + 0.08));
        for q in BOTH {
            on(k, q * 1.9, 1.7, 0.75, 3.0, 0.22, &st, lie(g + 0.08));
            k.piece(J::Chest, Vec3::new(q * 1.9, m.chest_h + 0.34 + g, 0.0), Vec3::new(0.75, 0.24, m.chest_d), &sw, Set::default());
        }
        hoop(k, On::Trunk, 7.0, 7.8, &|_| g + 0.2, col, BAND);
        tie(k, 0.0, 7.4, col, Bow { back: true, g: g + 0.22, len: 4.0, k: 1.15, ..BOW });
        // (over trousers it hangs by itself: over a skirt it is painted on that, and moves with it)
        if !w.gown { let seed = k.seed; tail(k, Tail { r: 7.6, w: [5.6, 6.4], len: 5.4, g: g + 0.26, back: false, links: 3 }, &|t| Some(ramp(col, patch(t.fx, t.fy, seed + 3, 2, 2) * 0.05 - if t.fy == t.fh - 1 || t.fx == 0 || t.fx == t.fw - 1 { 0.2 } else { 0.0 }))); }
    }
    if s.pocket { let f = cut_from(k, &cp, 3.8, 1.9, 0.5, -0.06, None); on(k, 0.0, 7.0, 3.8, 1.9, 0.3, &f, lie(g + 0.04)); }
    if s.badge && !covered { let f = swatch(k, metal(c), 0.6); on(k, -1.7, 2.6, 0.9, 0.9, 0.2, &f, tilted(g + 0.02, 45.0)); on(k, -1.7, 2.6, 0.45, 0.45, 0.2, &button, lie(g + 0.16)); }
    if s.tag { let f = tile(k, 1.5, 1.0, 0.5, tint(246.0, 244.0, 238.0), 0.02, Some(&|t| (t.side == Side::Front && t.fy == 1 && t.fx > 0).then_some(Some(tint(60.0, 60.0, 70.0))))); on(k, -1.6, 2.6, 1.5, 0.95, 0.18, &f, tilted(g + 0.02, 5.0)); }
    if s.stole {
        let e = if lum(cp.base) > 0.6 { tint(40.0, 66.0, 128.0) } else { second(&cp) };
        let (a, b) = (plain(k, 1.1, 3.4, 0.5, e), tile(k, 1.1, 3.6, 0.5, e, 0.1, Some(&|t| (t.side == Side::Front && t.fy == 5).then_some(Some(BRASS)))));
        for q in BOTH { on(k, q * 1.55, 1.8, 1.15, 3.4, 0.24, &a, lie(g + 0.1)); on(k, q * 1.45, 5.4, 1.15, 3.8, 0.24, &b, lie(g + 0.1)); }
    }
    if s.plate {
        let me = cp.base;
        let f = tile(k, 2.7, 3.0, 0.5, me, 0.1, Some(&|t| (t.side == Side::Front && t.fx == 0).then(|| Some(ramp(me, 0.6)))));
        for q in BOTH { on(k, q * m.chest_w * 0.24, 2.8, m.chest_w * 0.46, 3.0, 0.4, &f, lie(g)); }
        for i in 0..2 {
            hoop(k, On::Arm(i), 0.0, 1.8, &|_| 0.5, me, BAND);
            hoop(k, On::Arm(i), 6.6, 8.8, &|_| 0.3, me, BAND);
        }
        hoop(k, On::Trunk, 5.4, 7.2, &|_| g + 0.16, ramp(me, -0.16), BAND);
        hoop(k, On::Trunk, 6.4, 7.2, &|_| g + 0.24, HIDE, BAND);
    }
}
fn necktie(k: &mut Maker, e: Tint, g: f32) {
    let st = move |t: &Tx| (t.side == Side::Front && (t.fx + t.fy) % 4 == 0).then(|| Some(ramp(e, 0.34)));
    let (a, b, c) = (plain(k, 0.9, 0.8, 0.5, e), tile(k, 1.0, 2.5, 0.5, e, 0.1, Some(&st)), tile(k, 1.1, 2.0, 0.5, e, 0.1, Some(&st)));
    on(k, 0.0, 0.95, 0.85, 0.75, 0.4, &a, Lie { taper: [0.7, 1.0], ..lie(g + 0.2) });
    on(k, 0.0, 2.5, 0.95, 2.6, 0.24, &b, lie(g + 0.1));
    on(k, 0.0, 4.7, 1.15, 2.0, 0.22, &c, lie(g + 0.1));
}
fn knot_behind(k: &mut Maker, taiko: bool, col: Tint) {
    let mut put = |k: &mut Maker, x: f32, r: f32, s: [f32; 3], l: f32, g: f32, tilt: f32| { let f = plain(k, s[0], s[1], s[2].max(0.5), ramp(col, l)); on(k, x, r, s[0], s[1], s[2], &f, Lie { tilt, ..behind(g) }) };
    if k.m().male {
        put(k, 0.6, 7.1, [2.2, 1.1, 0.7], 0.0, 0.4, 0.0);
        put(k, 0.2, 7.5, [1.0, 1.2, 0.5], -0.12, 0.5, 20.0);
    } else if taiko {
        put(k, 0.0, 6.2, [4.4, 3.8, 1.2], 0.0, 0.6, 0.0);
        put(k, 0.0, 8.6, [2.2, 1.8, 0.5], -0.1, 0.7, 0.0);
        let f = swatch(k, tint(214.0, 70.0, 92.0), 0.25);
        on(k, 0.0, 7.0, 4.6, 0.5, 1.4, &f, behind(0.6));
    } else {
        for q in BOTH { put(k, q * 2.1, 6.3, [3.0, 2.0, 0.7], 0.0, 0.6, q * 12.0); put(k, q * 0.85, 8.6, [1.3, 3.2, 0.35], -0.08, 0.7, q * 8.0); }
        put(k, 0.0, 6.4, [1.3, 1.5, 1.1], -0.12, 0.6, 0.0);
    }
}

// ------------------------------------------------------------------------------------------------- over it all
fn jacket(k: &mut Maker, shape: &Shape, g: &Garment, c: Custom) {
    let d = g.def();
    let (s, q, m, sh, me) = (sewn(d), d.cut, k.m().clone(), shop(c), metal(c));
    let slot = Slot::Jacket;
    let Some(st) = s.coat else { return cloak(k, g, c) };
    if st == Coat::Plate { return breast(k, g); }
    let weave = match st { Coat::Puffer => Weave::Puffer, _ if s.quilted => Weave::Quilt, _ => super::skin::weave(d.fabric) };
    let cp = Rc::new(super::skin::cloth(g, Way { span: [48.0, 24.0], weave, loose: 0.5, lively: 0.07, ..Way::default() }));
    let lo = ramp(cp.base, -0.3);
    let long = q.skirt > 0.0;
    let e = 0.56 + if st == Coat::Puffer { 0.24 } else if long { 0.06 } else { 0.0 };
    // an open front shows what is under it; lapels, a collar that stands behind, pockets with flaps, a hem
    let shut = s.zip || matches!(st, Coat::Denim | Coat::Mourning);
    let len = if long { 8.8 } else { trunk_row(q.hem).clamp(7.6, 11.0) };
    let gap = |r: f32| if r < 9.0 { 2.9 - r * 0.2 } else { 1.2 };
    let belted = s.tied == Tied::Belt;
    let trim_ = matches!(st, Coat::Haori | Coat::Gown);
    let edge = if lum(cp.base) < 0.32 { tint(222.0, 218.0, 206.0) } else { tint(40.0, 38.0, 46.0) };
    let Some(b) = Bolt::new(k, 8.0, 12.0, 4.0, 0.0) else { return };
    b.lay(k, 0.0, len, |t, r| {
        let (m, y, f) = ((t.fx as f32 - 7.5).abs(), r as f32, t.side == Side::Front);
        if !shut && f && m < gap(y) && !(belted && r > 13 && r < 17) || shut && f && y < 3.0 - m { return None; }
        let mut col = cp.at(t)?;
        if s.zip && f && t.fx == 7 { col = if r % 2 == 1 { tint(196.0, 196.0, 202.0) } else { tint(128.0, 128.0, 136.0) }; }
        if trim_ && f && m < gap(y) + 2.0 { col = edge; }
        if g.pat == Pattern::Yoke && r == 6 && t.side.flat() { col = ramp(col, 0.3); }
        if g.pat == Pattern::Panel && !t.side.flat() { col = mix(col, cp.second, 0.6); }
        if y >= len * 2.0 - 1.0 { col = ramp(col, -0.2); }
        Some(col)
    });
    b.lid(k, Side::Top, |t| cp.at(t));
    shell(k, slot, On::Trunk, &b, 0.0, len, &|r| { let g = e + if r > 7.0 { (r - 7.0) * 0.03 } else { 0.0 }; [g, g, g, 0.0] }, Around { top: true, ..AROUND });
    k.head.stands = k.head.stands.max(e + 0.08);
    let fur = if s.fur { Some(sh.fur.map_or(FUR, hex)) } else { None };
    if q.sleeve > 0.0 {
        let wide = s.sleeve == Sl::Wide;
        let rows = if wide { 7.4 } else { 10.3f32.min(arm_row(q.sleeve) + 1.3) };
        let arm = |k: &mut Maker| -> Option<Bolt> {
            let a = Bolt::new(k, 4.0, 11.0, 4.0, 0.0)?;
            a.lay(k, 0.0, rows, |t, _| { let c = cp.at(t)?; Some(if g.pat == Pattern::Panel && !t.side.flat() && t.fx == t.fw / 2 { cp.second } else { c }) });
            a.lid(k, Side::Top, |t| cp.at(t).map(|c| ramp(c, 0.12)));
            Some(a)
        };
        if let Some(mut a) = arm(k) {
            for i in 0..2 {
                if i == 1 && marked(k, g) { a = arm(k).unwrap_or(a); }
                shell(k, slot, On::Arm(i), &a, 0.0, rows, &|_| [e - 0.08, e - 0.08, e - 0.08, 0.0], Around { top: true, ..AROUND });
                if wide { bell(k, i, &cp, slot, 7.2, e, 1.15); } else {
                    hoop(k, On::Arm(i), rows - 1.0, rows + 0.1, &|_| e + 0.04, fur.unwrap_or_else(|| ramp(cp.base, -0.16)), Band { lively: if fur.is_some() { 0.34 } else { 0.07 }, ..BAND });
                    if matches!(st, Coat::Suit | Coat::Long | Coat::Mourning) { let f = swatch(k, sh.metal.map_or(lo, hex), 0.5); on_limb(k, On::Arm(i), 9.6, 0.35, 0.35, 0.14, &f, Stuck { g: e + 0.02, side: 0.0, back: true, ..STUCK }); }
                }
                if st == Coat::Biker { let f = swatch(k, lo, 0.3); k.piece(J::Shoulder(i), Vec3::new(way(i) * 0.1, 1.95, 0.0), Vec3::new(m.arm_w + 0.9, 0.3, m.arm_d * 0.66), &f, Set::default()); }
            }
        }
    }
    // ---- the collar
    let col = if trim_ { edge } else if matches!(st, Coat::Denim | Coat::Biker) { cp.base } else { ramp(cp.base, if lum(cp.base) > 0.5 { -0.12 } else { 0.1 }) };
    if s.neck == Nk::Hood { hood_down(k, &cp, e); if let Some(f) = fur { let t = tile(k, 1.5, 3.0, 0.7, f, 0.34, None); for q in BOTH { on(k, q * 1.5, 1.2, 1.5, 3.2, 0.7, &t, tilted(e, q * 24.0)); } } } else if let Some(f) = fur {
        neck_ring(k, -0.85, 1.2, 1.0, f, 0.15, Band { lively: 0.34, skip: &[Side::Front], ..BAND });
        let t = tile(k, 1.5, 3.0, 0.7, f, 0.34, None);
        for q in BOTH { on(k, q * 1.5, 1.2, 1.5, 3.2, 0.7, &t, tilted(e, q * 24.0)); }
    } else {
        neck_ring(k, -0.6, if q.neck == Neckline::High { 1.2 } else { 0.95 }, 0.55, col, 0.12, Band { skip: if q.neck == Neckline::High { &[] } else { &[Side::Front] }, ..BAND });
    }
    if matches!(st, Coat::Suit | Coat::Biker | Coat::Long | Coat::Lab) {
        let l = if lum(cp.base) > 0.5 { -0.14 } else { 0.14 };
        let (f, n) = (cut_from(k, &cp, 1.7, 3.2, 0.4, l, None), cut_from(k, &cp, 1.5, 0.9, 0.4, l, None));
        for q in BOTH { on(k, q * 1.75, 2.5, 1.5, 3.6, 0.3, &f, Lie { taper: [0.42, 1.0], ..tilted(e + 0.02, q * 20.0) }); on(k, q * 2.0, 0.95, 1.7, 0.85, 0.34, &n, tilted(e + 0.06, q * -22.0)); }
    } else if st == Coat::Denim {
        let f = cut_from(k, &cp, 1.9, 1.0, 0.4, 0.08, None);
        for q in BOTH { on(k, q * 1.25, 0.9, 2.0, 1.0, 0.34, &f, tilted(e + 0.03, q * -32.0)); }
    }
    if s.buttons {
        let f = swatch(k, sh.metal.map_or(if lum(cp.base) > 0.4 { tint(50.0, 40.0, 36.0) } else { BRASS }, hex), 0.5);
        let (n, two) = (if long { 3 } else { 2 }, matches!(st, Coat::Long | Coat::Mourning));
        for i in 0..n { let r = 4.9 + i as f32 * 1.4; on(k, if two || !shut { -0.95 } else { 0.0 }, r, 0.45, 0.45, 0.2, &f, lie(e + 0.02)); if two { on(k, 1.45, r, 0.45, 0.45, 0.2, &f, lie(e + 0.02)); } }
    }
    {
        let (f, p) = (cut_from(k, &cp, 1.9, 0.8, 0.4, 0.06, None), cut_from(k, &cp, 1.9, 1.7, 0.4, -0.05, None));
        for q in BOTH {
            if st == Coat::Denim { on(k, q * 1.95, 3.6, 1.8, 1.6, 0.3, &p, lie(e + 0.02)); on(k, q * 1.95, 2.9, 1.9, 0.6, 0.3, &f, lie(e + 0.14)); }
            if !trim_ && !long { on(k, q * 2.05, 7.4f32.min(len - 0.9), 1.9, 0.7, 0.26, &f, lie(e + 0.06)); }
        }
    }
    if belted { belt(k, 6.8, 7.8, e + 0.14, if trim_ { edge } else { lo }, me); }
    if !long { hoop(k, On::Trunk, len - 0.5, len, &|r| e + 0.06 + (r - 7.0) * 0.03, ramp(cp.base, -0.14), Band { top: false, skip: if shut { &[] } else { &[Side::Front] }, ..BAND }); }
    if s.badge { let f = tile(k, 1.0, 1.0, 0.5, me, 0.1, None); on(k, -1.8, 2.6, 0.95, 1.0, 0.22, &f, lie(e + 0.03)); }
    if long { hang(k, shape, g, c, &cp, e + 0.04, if shut || belted && trim_ { 0.0 } else { 0.05 }); }
    if !small(k) { trim::sew(k, c, g, &Work { cp, g: e, slot, gown: false, len, arm: if q.sleeve > 0.0 { 10.4 } else { 0.0 }, seed: g.seed }); }
}

/// Down the back in blocks that widen, each hung from the one above; and a mantle of the same over the shoulders.
fn cloak(k: &mut Maker, g: &Garment, c: Custom) {
    let m = k.m().clone();
    let (n, len) = (4usize, 0.74 * (m.trunk() + m.leg()));
    let (w0, w1, z, h) = (m.chest_w + 1.2, m.chest_w + 3.6, m.chest_d * 0.5 + 0.85, len / n as f32);
    let cp = super::skin::cloth(g, Way { span: [16.0, 28.0], hem: Some(28.0), weave: super::skin::weave(g.def().fabric), loose: 1.0, ..Way::default() });
    let edge = shop(c).fur.map(hex);
    let col = edge.unwrap_or_else(|| ramp(cp.base, -0.18));
    let Some(r) = k.s.rect(8.0, 14.0) else { return };
    let (two, band) = (second(&cp), g.pat == Pattern::Panel || edge.is_some());
    k.s.fill(r, |t| { let q = cp.at(&Tx { side: Side::Back, ..*t })?; Some(if band && (t.fx == 0 || t.fx == t.fw - 1 || t.fy >= t.fh - 2) { edge.unwrap_or(two) } else { q }) });
    let down = Vec3::new(0.0, -1.0, 0.09).normalize() * h;
    let b = k.strand(J::Chest, Vec3::new(0.0, m.chest_h - 0.5, z), &vec![down; n], Hang { stiff: 0.05, drag: 0.06, weight: 1.1, keep: keep::BACK | keep::LEGS, thick: 0.35, back: true, flat: true, ..Hang::default() });
    for (i, j) in b.iter().enumerate() {
        let (a, e) = (lerp(w0, w1, i as f32 / n as f32), lerp(w0, w1, (i + 1) as f32 / n as f32));
        let (y0, q) = (r[1] + i as f32 * r[3] / n as f32, r[3] / n as f32);
        let side = Some([r[0], y0, 0.5, q]);
        k.piece(*j, Vec3::new(0.0, -h * 0.5 + 0.12, -h * 0.045), Vec3::new(a, h + 0.3, 0.45), &[side, Some([r[0], y0, 8.0, q]), side, Some([r[0], y0, 8.0, q]), Some([r[0], r[1], 8.0, 0.5]), Some([r[0], r[1] + 13.0, 8.0, 0.5])], Set { taper: [e / a, 1.0], rot: [-0.09, 0.0, 0.0], sh: 1.0 - i as f32 * 0.02, ..Set::default() });
    }
    let over = edge.unwrap_or(cp.base);
    let rough = Band { lively: if edge.is_some() { 0.34 } else { 0.1 }, ..BAND };
    hoop(k, On::Trunk, 0.0, 1.5, &|r| 0.62 + r * 0.24, over, rough);
    for i in 0..2 { hoop(k, On::Arm(i), 0.0, 1.9, &|_| 0.62, over, rough); }
    neck_ring(k, -0.7, 0.95, 0.75, col, 0.2, rough);
    let f = swatch(k, metal(c), 0.6);
    on(k, 0.0, 1.0, 1.0, 1.0, 0.4, &f, tilted(1.0, 45.0));
    k.head.stands = k.head.stands.max(0.7);
}

/// The leather that goes under what was once somebody's front. (What one sees of whoever that was is hung on it by whoever has it: `droid::wrought::worn_at`.)
fn breast(k: &mut Maker, g: &Garment) {
    let (m, c) = (k.m().clone(), of(g.a));
    hoop(k, On::Trunk, 1.2, 8.6, &|_| 0.34, ramp(c, -0.1), Band { lively: 0.14, ..BAND });
    let f = swatch(k, c, 0.12);
    for q in BOTH {
        k.piece(J::Chest, Vec3::new(q * m.chest_w * 0.3, m.chest_h + 0.42, 0.1), Vec3::new(1.15, 0.34, m.chest_d + 1.1), &f, Set::default());
        on(k, q * m.chest_w * 0.2, 4.4, 1.0, 9.0, 0.24, &f, Lie { tilt: q * 24.0, ..behind(0.42) });
    }
    neck_ring(k, -0.75, 0.9, 0.62, ramp(c, -0.1), 0.22, Band { skip: &[Side::Back], ..BAND });
    belt(k, 8.2, 9.1, 0.46, HIDE, BRASS);
    k.head.stands = k.head.stands.max(0.5);
}

fn gloves(k: &mut Maker, g: &Garment) {
    let d = g.def();
    let first = arm_row(d.cut.sleeve).min(9.4);
    let (iron, wraps) = (d.form == Form::Gauntlet && d.fabric == Fabric::Plate, d.form == Form::Wraps);
    let cp = super::skin::cloth(g, Way { span: [16.0, 12.0], weave: if wraps { Weave::Linen } else { super::skin::weave(d.fabric) }, whole: g.quality < 5, lively: 0.07, ..Way::default() });
    let e = if iron { 0.2 } else { 0.1 } + k.look.shown(Slot::OuterTop).or(k.look.shown(Slot::Jacket)).filter(|x| arm_row(x.def().cut.sleeve) > first).map_or(0.0, |_| 0.12);
    let one = |k: &mut Maker| -> Option<Bolt> {
        let b = Bolt::new(k, 4.0, 12.0 - first.floor(), 4.0, first.floor())?;
        b.lay(k, first, 12.0, |t, r| { let mut c = cp.at(t)?; if wraps && (r + (t.sx >> 1)) % 3 == 0 { c = ramp(c, -0.22); } if iron && r % 4 == 0 { c = ramp(c, 0.3); } if t.side == Side::Front && r > 21 && t.fx % 2 == 1 { c = ramp(c, -0.2); } Some(c) });
        b.lid(k, Side::Bottom, |t| cp.at(t));
        Some(b)
    };
    let Some(mut b) = one(k) else { return };
    let h = k.m().hand();
    for i in 0..2 {
        if i == 1 && marked(k, g) { b = one(k).unwrap_or(b); }
        shell(k, Slot::Hands, On::Arm(i), &b, first, 12.0, &|r| { let g = e + if r < first + 0.6 { 0.06 } else { 0.0 }; [g, g, g, if r > 11.9 { -0.06 } else { 0.0 }] }, Around { bottom: true, ..AROUND });
        hoop(k, On::Arm(i), first, first + if iron { 1.6 } else { 0.5 }, &|r| e + if iron { 0.36 - (r - first) * 0.16 } else { 0.1 }, ramp(cp.base, if iron { 0.1 } else { -0.18 }), Band { lively: 0.07, ..BAND });
        let f = swatch(k, cp.base, 0.1);
        k.piece(J::Thumb(i), Vec3::new(0.0, -h.palm * 0.4, 0.42), Vec3::new(h.wide * 0.42 + 0.12, h.palm + h.first * 0.9 + 0.08, 1.02), &f, Set { taper: [0.86; 2], ..Set::default() });
    }
}

fn scarf(k: &mut Maker, x: &Garment, g: f32) {
    let m = k.m().clone();
    let cp = super::skin::cloth(x, Way { span: [32.0, 8.0], whole: true, weave: super::skin::weave(x.def().fabric), ..Way::default() });
    let f = cut_from(k, &cp, 8.0, 2.0, 5.0, 0.0, None);
    let (d, w) = (m.neck_w * 0.5, m.neck_w + 2.4);
    let rings = [Ring::new(0.0, 0.75, w, -d - 1.1, d + 1.1, of_two(J::Neck, 0.6, J::Head, 0.4)), Ring::new(2.0, -1.0, w + 0.9, -m.chest_d * 0.5 - 0.5 - g, m.chest_d * 0.5 + 0.5 + g, of_two(J::Neck, 0.3, J::Chest, 0.7))];
    k.loft(&Loft { top: true, ..Loft::new(J::Neck, &rings, Skin::Faces(f)) });
    let f = cut_from(k, &cp, 1.6, 2.0, 0.5, 0.0, None);
    let b = k.strand(J::Chest, Vec3::new(-1.7, m.chest_h - 0.2, -m.chest_d * 0.5 - 0.7 - g), &[Vec3::new(0.0, -1.9, 0.0), Vec3::new(0.0, -1.8, 0.0)], Hang { stiff: 0.08, keep: keep::CHEST, thick: 0.25, ..Hang::default() });
    for j in b { k.piece(j, Vec3::new(0.0, -0.9, 0.0), Vec3::new(1.6, 2.1, 0.45), &f, Set::default()); }
}
fn neck_wear(k: &mut Maker, x: &Garment, g: f32) {
    match x.def().cut.extra {
        Extra::Scarf => scarf(k, x, g),
        Extra::Tie => { let e = of(x.a); neck_ring(k, -0.6, 0.5, 0.34, e, 0.0, BAND); necktie(k, e, g + 0.04); }
        _ => {
            let (m, c) = (of(x.a), of(x.b));
            let (f, j) = (swatch(k, m, 0.7), swatch(k, c, 0.95));
            for i in 0..7 { let u = (i as f32 / 6.0 - 0.5) * 2.0; on(k, u * 1.7, 0.6 + (1.0 - u * u) * 1.7, 0.3, 0.3, 0.2, &f, lie(g + 0.04)); }
            on(k, 0.0, 2.8, 0.95, 0.95, 0.28, &f, tilted(g + 0.06, 45.0));
            on(k, 0.0, 2.8, 0.58, 0.58, 0.3, &j, tilted(g + 0.22, 45.0));
        }
    }
}
fn on_back(k: &mut Maker, x: &Garment, g: f32) {
    let (m, a, b) = (k.m().clone(), of(x.a), of(x.b));
    let z = m.chest_d * 0.5 + g;
    let set = Set::default();
    let straps = |k: &mut Maker, c: Tint| { let f = strip(k, 5.0, c, 0.1, "strap", None); for q in BOTH { on(k, q * m.chest_w * 0.32, 2.4, 0.7, 5.0, 0.26, &f, lie(g + 0.04)); k.piece(J::Chest, Vec3::new(q * m.chest_w * 0.32, m.chest_h + 0.22 + g, 0.1), Vec3::new(0.7, 0.26, m.chest_d + g * 2.0), &f, set); } };
    if x.def().cut.extra == Extra::Quiver {
        let (f, r) = (tile(k, 1.9, 7.0, 1.8, a, 0.12, Some(&|t| (t.fy == 1 || t.fy == t.fh - 2).then(|| Some(ramp(a, -0.3))))), [0.0, 0.0, -0.42]);
        let c = Vec3::new(0.8, m.chest_h * 0.42, z + 1.0);
        k.piece(J::Chest, c, Vec3::new(1.9, 7.4, 1.8), &f, Set { rot: r, taper: [0.85; 2], ..set });
        let (w, v) = (swatch(k, tint(150.0, 116.0, 74.0), 0.1), swatch(k, tint(230.0, 226.0, 214.0), 0.1));
        let t = glam::Quat::from_rotation_z(-0.42);
        for (dx, dz) in [(-0.45, -0.3), (0.3, 0.25), (0.0, -0.05)] {
            k.piece(J::Chest, c + t * Vec3::new(dx, 4.4, dz), Vec3::new(0.22, 1.9, 0.22), &w, Set { rot: r, ..set });
            k.piece(J::Chest, c + t * Vec3::new(dx, 5.3, dz), Vec3::new(0.5, 0.9, 0.5), &v, Set { rot: r, ..set });
        }
        let f = strip(k, 5.0, ramp(a, -0.2), 0.1, "strap", None);
        on(k, 0.2, 3.0, 0.7, 7.0, 0.26, &f, tilted(g + 0.05, -30.0));
        return;
    }
    // a pack: the bag, its lid, a pocket, a roll of blanket under it
    let f = tile(k, 5.6, 6.2, 2.8, a, 0.1, Some(&|t| (t.side == Side::Back && (t.fx == 3 || t.fx == t.fw - 4) && t.fy > 2).then_some(Some(b))));
    k.piece(J::Chest, Vec3::new(0.0, m.chest_h * 0.36, z + 1.45), Vec3::new(5.6, 6.2, 2.7), &f, Set { taper: [1.04, 1.06], ..set });
    let f = plain(k, 5.9, 1.7, 3.1, ramp(a, -0.12));
    k.piece(J::Chest, Vec3::new(0.0, m.chest_h * 0.36 + 2.7, z + 1.55), Vec3::new(5.9, 1.6, 3.1), &f, Set { rot: [-0.06, 0.0, 0.0], ..set });
    let f = plain(k, 3.6, 2.5, 1.0, ramp(a, -0.06));
    k.piece(J::Chest, Vec3::new(0.0, m.chest_h * 0.36 - 1.5, z + 3.1), Vec3::new(3.6, 2.5, 0.9), &f, set);
    let f = tile(k, 6.4, 1.6, 1.6, mix(b, tint(150.0, 140.0, 116.0), 0.5), 0.14, Some(&|t| (!t.side.end() && t.fx % 5 == 2).then_some(Some(HIDE))));
    k.piece(J::Chest, Vec3::new(0.0, m.chest_h * 0.36 - 3.9, z + 1.3), Vec3::new(6.6, 1.6, 1.6), &f, set);
    straps(k, b);
}
