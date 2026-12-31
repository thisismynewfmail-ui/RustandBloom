//! Hats, hoods, and what is worn on the face.
//!
//! They are blocks on the head, made to the hair that is under them (`locks` takes it down to the brim: `HeadRoom`); nothing of a hat is painted on the head, so that when it comes off
//! the hair is simply there. Spectacles sit where that person's eyes are, wherever that is; goggles are pushed up on the brow; a mask is over the mouth.

use super::cut::*;
use super::dye::*;
use super::maker::*;
use super::rings::*;
use super::sheet::*;
use super::strand::{keep, Hang};
use super::tailor::*;
use super::trim::{glow, GEMS, LEAF, RUST, WINE};
use crate::body::wardrobe::*;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const BOTH: [f32; 2] = [1.0, -1.0];
const TURN: f32 = std::f32::consts::FRAC_PI_4;
const SEA: Tint = tint(64.0, 160.0, 170.0);
const GLASS: Tint = tint(118.0, 164.0, 150.0);

/// The head a hat goes on, hair and all: half as wide as that is, its front and its back, where the brim is, and how far the hair stands off.
#[derive(Clone, Copy)]
struct Crown { w: f32, f: f32, b: f32, base: f32, v: f32 }
impl Crown {
    fn wide(&self) -> f32 { self.w * 2.0 }
    fn deep(&self) -> f32 { self.b - self.f }
    fn mid(&self) -> f32 { (self.f + self.b) * 0.5 }
}
fn put(k: &mut Maker, at: [f32; 3], size: [f32; 3], f: &Faces, o: Set) {
    k.piece(J::Head, Vec3::from(at), Vec3::from(size), f, o);
}
fn turned(rot: [f32; 3]) -> Set<'static> {
    Set { rot, ..Set::default() }
}
fn tapered(taper: [f32; 2]) -> Set<'static> {
    Set { taper, ..Set::default() }
}
fn sw(k: &mut Maker, c: Tint, g: f32) -> Faces {
    swatch(k, c, g)
}
/// A band round the hat, from one height to another.
fn band(k: &mut Maker, h: &Crown, y: [f32; 2], g: f32, c: Tint, o: Band) {
    let f = strip(k, y[1] - y[0], c, o.lively, o.key, o.f);
    let r = |i: f32, y: f32| Ring::new(i, y, h.wide() + g * 2.0, h.f - g, h.b + g, J::Head.w());
    k.loft(&Loft { top: o.top, bottom: true, ..Loft::new(J::Head, &[r(0.0, y[1]), r(1.0, y[0])], Skin::Faces(f)) });
}
/// So many round the crown, all the way: which, how far round, and where.
fn about(h: &Crown, n: usize, y: f32) -> impl Iterator<Item = (usize, f32, Vec3)> {
    let (w, d, zc) = (h.w + 0.35, h.deep() * 0.5 + 0.35, h.mid());
    (0..n).map(move |i| { let a = i as f32 / n as f32 * TAU; (i, a, Vec3::new(a.sin() * w, y, zc - a.cos() * d)) })
}

pub fn hat(k: &mut Maker) {
    let Some(g) = k.look.outfit.get(Slot::Hat) else { return };
    let d = g.def();
    let own = if g.by > 0 { Custom::of(g.by) } else { Custom::of(k.look.outfit.custom) };
    let v = k.head.volume.max(0.3);
    let w = k.m().head_w * 0.5 + v * 0.46 + 0.32;
    let h = Crown { w, f: -4.5, b: 4.35 + v * 0.95, base: 8.0 - k.head.cover, v };
    let weave = match d.form { Form::Straw => Weave::Straw, Form::Beanie => Weave::Rib, Form::Cap | Form::TopHat | Form::Fedora | Form::Beret => Weave::Wool, Form::Helmet => Weave::Plate, _ => super::skin::weave(d.fabric) };
    let cp = super::skin::cloth(g, Way { span: [40.0, 14.0], whole: g.quality < 5, weave, lively: 0.08, ..Way::default() });
    let bare = if k.m().grow > 0.4 { on_hat(own, d, g.seed).is_some_and(|(o, instead)| { deck(k, o, &h, &cp, own); instead }) } else { false };
    if !bare { shape(k, g, &h, &cp, own); }
}

fn shape(k: &mut Maker, g: &Garment, h: &Crown, cp: &Cloth, c: Custom) {
    let d = g.def();
    let (c2, hi, lo) = (cp.second, ramp(cp.base, 0.2), ramp(cp.base, -0.28));
    let (w, f, b, base, zc, wide, deep, v) = (h.w, h.f, h.b, h.base, h.mid(), h.wide(), h.deep(), h.v);
    let set = Set::default();
    let kid = k.m().grow < 0.6;
    let own = |k: &mut Maker, a: f32, b: f32, c: f32, l: f32| cut_from(k, cp, a.min(9.0), b.min(6.0), c.min(5.0), l, None);
    let seed = g.seed as usize;
    match (d.form, d.id) {
        // a war hat is a shallow cone of lacquered straw, with a ring at the top of it
        (_, "jingasa") => {
            let y = base + 0.1;
            let f_ = own(k, 9.0, 1.2, 5.0, 0.0);
            for (i, s, t) in [(0, 6.0, 0.72), (1, 3.4, 0.62), (2, 0.6, 0.4)] { let i = i as f32; put(k, [0.0, y + 0.35 + i * 1.15, zc], [(wide + s) * t, 1.2, (deep + s) * t], &f_, Set { taper: [1.0 / t * if i < 1.0 { 1.0 } else { 0.86 }; 2], sh: 0.94 + i * 0.03, ..set }); }
            let (m, s) = (sw(k, c2, 0.7), sw(k, IVORY, 0.1));
            put(k, [0.0, y + 3.6, zc], [1.0, 0.6, 1.0], &m, set);
            put(k, [0.0, y + 1.4, f - 1.5], [1.5, 1.5, 0.3], &m, turned([-0.7, 0.0, TURN]));
            for q in BOTH { put(k, [q * (w + 0.05), base - 2.2, -0.6], [0.18, 4.4, 0.4], &s, set); }
        }
        (Form::Straw | Form::WideBrim | Form::Fedora | Form::Tricorn, _) => {
            let (r, hh) = match d.form { Form::Fedora => (1.9, 2.9), Form::WideBrim => (3.0, 3.0), _ => (2.7, 2.8) };
            let y = base + 0.2;
            let f_ = own(k, 9.0, 0.5, 5.0, 0.0);
            put(k, [0.0, y, zc], [wide + r * 1.2, 0.5, deep + r * 1.2], &f_, set);
            put(k, [0.0, y - 0.22, zc], [wide + r * 2.0, 0.4, deep + r * 1.3], &f_, Set { sh: 0.94, ..set });
            put(k, [0.0, y - 0.22, zc], [wide + r * 1.3, 0.4, deep + r * 2.0], &f_, Set { sh: 0.94, ..set });
            let f_ = own(k, 8.0, hh, 5.0, 0.0);
            let up = if d.form == Form::Straw { 1.08 } else { 1.16 };
            put(k, [0.0, y + hh * 0.5 + 0.1, zc], [wide * 0.92 * if d.form == Form::Straw { 1.0 } else { 0.92 }, hh, deep * 0.92], &f_, tapered([up, 1.08]));
            // (a felt one is pinched along the top, where a hand takes hold of it)
            if d.form != Form::Straw { for q in BOTH { put(k, [q * wide * 0.22, y + hh + 0.22, zc + 0.2], [wide * 0.3, 0.55, deep * 0.72], &f_, turned([0.05, 0.0, q * -0.1])); } }
            band(k, h, [y + 0.15, y + 1.05], if d.form == Form::Straw { -0.12 } else { -0.08 }, if (lum(c2) - lum(cp.base)).abs() > 0.15 { c2 } else { tint(150.0, 52.0, 48.0) }, BAND);
            if d.form == Form::Straw && seed % 3 == 0 {
                let (p, y_) = (sw(k, tint(236.0, 226.0, 210.0), 0.1), sw(k, tint(236.0, 186.0, 70.0), 0.2));
                put(k, [w * 0.82, y + 0.9, f + 0.5], [1.3, 1.3, 0.8], &p, turned([0.0, -0.7, 0.3]));
                put(k, [w * 0.82, y + 0.9, f + 0.2], [0.55, 0.55, 0.6], &y_, turned([0.0, -0.7, 0.3]));
            }
            if d.form == Form::Straw && !kid { let s = sw(k, ramp(c2, 0.1), 0.1); for q in BOTH { put(k, [q * (w + 0.05), base - 2.2, -0.6], [0.18, 4.4, 0.4], &s, set); } }
        }
        // a peaked cap: a stiff band, a crown that stands out over it, a shining peak and a badge
        (Form::Cap, "kepi" | "peakedcap") => {
            band(k, h, [base - 0.1, base + 1.1], 0.04, tint(34.0, 34.0, 42.0), BAND);
            let f_ = own(k, 9.0, 1.6, 5.0, 0.0);
            put(k, [0.0, base + 1.8, zc], [wide + if d.id == "kepi" { 0.1 } else { 1.0 }, 1.6, deep + if d.id == "kepi" { 0.1 } else { 1.0 }], &f_, tapered(if d.id == "kepi" { [1.06; 2] } else { [0.88; 2] }));
            let (p, m) = (sw(k, tint(24.0, 24.0, 28.0), 0.6), sw(k, c2, 0.6));
            put(k, [0.0, base + 0.15, f - 1.0], [wide * 0.8, 0.35, 2.2], &p, turned([0.26, 0.0, 0.0]));
            put(k, [0.0, base + 1.5, f - 0.62], [1.2, 1.2, 0.35], &m, turned([0.1, 0.0, TURN]));
            for q in BOTH { put(k, [q * w * 0.7, base + 0.35, f - 0.15], [0.4, 0.4, 0.3], &m, set); }
        }
        (Form::Cap, _) if matches!(c, Custom::Crown | Custom::Grau | Custom::Hearth | Custom::Salt) => {
            // a flat cap: broad behind, drawn down to a short peak
            let y = base + 0.2;
            band(k, h, [base - 0.15, base + 0.75], 0.02, lo, BAND);
            let (a, e, p, s) = (own(k, 9.0, 1.5, 5.0, 0.0), own(k, 8.0, 1.3, 4.0, 0.0), own(k, 7.0, 0.5, 2.0, -0.12), sw(k, lo, 0.1));
            put(k, [0.0, y + 1.15, zc + 0.2], [wide + 0.9, 1.5, deep + 0.8], &a, tapered([0.94; 2]));
            put(k, [0.0, y + 1.0, zc - 0.6], [wide + 0.4, 1.3, deep * 0.7], &e, turned([0.1, 0.0, 0.0]));
            put(k, [0.0, base + 0.15, f - 1.0], [wide * 0.78, 0.4, 2.3], &p, turned([0.18, 0.0, 0.0]));
            put(k, [0.0, y + 2.0, zc + 0.2], [0.7, 0.4, 0.7], &s, set);
        }
        (Form::Cap, _) => {
            let a = cut_from(k, cp, 8.0, 3.1, 5.0, 0.0, Some(&|t| (t.side == Side::Front && (t.fx as f32 - t.fw as f32 * 0.5 + 0.5).abs() < 2.0 && t.fy > 1 && t.fy < 5).then_some(Some(c2))));
            put(k, [0.0, base + 1.5, zc], [wide, 3.1, deep], &a, tapered([1.05; 2]));
            let (p, s) = (own(k, 7.0, 0.5, 4.0, -0.1), sw(k, c2, 0.2));
            put(k, [0.0, base + 0.2, f - 1.6], [wide * 0.76, 0.4, 3.6], &p, turned([0.14, 0.0, 0.0]));
            put(k, [0.0, base + 3.15, zc], [0.8, 0.35, 0.8], &s, set);
        }
        // in the snow it is a fur hat as often as a knitted one, with flaps to it
        (Form::Beanie, _) if c == Custom::Yuki && seed % 5 < 2 && d.id == "beanie" => {
            let fur = shop(c).fur.map_or(FUR, hex);
            let f_ = tile(k, 8.0, 3.4, 5.0, ramp(cp.base, -0.08), 0.16, None);
            put(k, [0.0, base + 2.0, zc], [wide * 0.98, 3.4, deep * 0.98], &f_, tapered([1.04; 2]));
            band(k, h, [base - 0.6, base + 1.5], 0.55, fur, Band { lively: 0.34, ..BAND });
            let (f_, s) = (tile(k, 0.9, 3.6, 3.0, fur, 0.34, None), sw(k, HIDE, 0.1));
            for q in BOTH { put(k, [q * (w + 0.25), base - 2.2, 0.4], [0.9, 3.6, 3.0], &f_, tapered([1.0, 0.7])); put(k, [q * (w + 0.25), base - 4.4, -0.2], [0.25, 1.4, 0.25], &s, set); }
        }
        (Form::Beanie, _) => {
            let (a, e) = (own(k, 8.0, 3.4, 5.0, 0.0), own(k, 7.0, 1.0, 5.0, 0.0));
            put(k, [0.0, base + 2.1, zc], [wide, 3.4, deep], &a, tapered([1.06; 2]));
            put(k, [0.0, base + 3.9, zc], [wide * 0.8, 0.8, deep * 0.8], &e, set);
            let r = ramp(cp.base, -0.3);
            band(k, h, [base - 0.5, base + 0.95], 0.16, ramp(cp.base, -0.1), Band { key: "rib", f: Some(&|t| (t.fx % 2 == 1).then_some(Some(r))), ..BAND });
            let toque = c == Custom::Yuki;
            if toque || seed % 3 == 0 && d.id == "beanie" { let f_ = tile(k, 2.0, 2.0, 2.0, if toque { IVORY } else { c2 }, 0.3, None); put(k, [0.0, base + 5.1, zc], [2.1, 1.9, 2.1], &f_, turned([0.0, 0.4, 0.0])); put(k, [0.0, base + 5.1, zc], [1.8, 2.2, 1.8], &f_, turned([0.0, 1.1, 0.0])); }
        }
        (Form::TopHat, _) => {
            let y = base + 0.3;
            let (a, e) = (own(k, 9.0, 0.5, 5.0, 0.0), own(k, 7.0, 6.0, 5.0, 0.0));
            put(k, [0.0, y, zc], [wide + 3.2, 0.45, deep + 2.6], &a, set);
            for q in BOTH { put(k, [q * (w + 1.6), y + 0.28, zc], [0.5, 0.5, deep + 2.0], &a, set); }
            put(k, [0.0, y + 3.2, zc], [wide * 0.86, 6.0, deep * 0.86], &e, tapered([0.93; 2]));
            band(k, h, [y + 0.3, y + 1.5], -0.42, c2, BAND);
            if matches!(c, Custom::Grau | Custom::Deep) { let (m, n) = (sw(k, BRASS, 0.6), sw(k, tint(70.0, 60.0, 50.0), 0.4)); put(k, [w * 0.62, y + 1.2, f + 0.3], [1.6, 1.6, 0.5], &m, set); put(k, [w * 0.62, y + 1.2, f + 0.02], [0.8, 0.8, 0.3], &n, set); }
        }
        // a kettle helm: an iron bowl with a brim to it, a ridge along the top and rivets round it
        (Form::Helmet, _) => {
            let m = cp.base;
            let a = tile(k, 8.0, 4.0, 5.0, m, 0.12, Some(&|t| (!t.side.end() && (t.fy == 7 || t.fx == 0)).then(|| Some(ramp(m, -0.34))).or_else(|| (t.side.flat() && (t.fx as f32 - t.fw as f32 * 0.5 + 0.5).abs() < 1.0).then(|| Some(ramp(m, 0.34))))));
            put(k, [0.0, base + 1.9, zc], [wide + 0.1, 3.8, deep + 0.1], &a, tapered([1.07; 2]));
            let t = sw(k, ramp(m, 0.3), 0.5);
            put(k, [0.0, base + 3.95, zc], [0.8, 0.6, deep * 0.8], &t, set);
            let e = tile(k, 9.0, 0.5, 5.0, ramp(m, -0.06), 0.1, None);
            put(k, [0.0, base + 0.1, zc], [wide + 2.4, 0.4, deep + 2.4], &e, set);
            put(k, [0.0, base - 0.08, zc], [wide + 3.5, 0.34, deep + 1.4], &e, Set { sh: 0.95, ..set });
            put(k, [0.0, base - 0.08, zc], [wide + 1.4, 0.34, deep + 3.5], &e, Set { sh: 0.95, ..set });
            for (_, a, p) in about(h, 12, base + 0.62) { put(k, [p.x, p.y, p.z], [0.32, 0.32, 0.2], &t, turned([0.0, -a, 0.0])); }
            let s = sw(k, HIDE, 0.1);
            for q in BOTH { put(k, [q * (w + 0.02), base - 2.4, -0.8], [0.18, 4.4, 0.5], &s, set); }
        }
        (Form::Hard, "shellhelm") => {
            // a black shell down over the ears, with a lit line where a face would look out
            let l = glow(k, c2);
            let a = tile(k, 8.0, 4.0, 5.0, cp.base, 0.06, Some(&|t| (t.side == Side::Top && t.fx == t.fw / 2).then_some(Some(c2))));
            put(k, [0.0, base + 1.7, zc], [wide + 0.3, 3.8, deep + 0.3], &a, tapered([1.08; 2]));
            band(k, h, [base - 0.5, base + 0.5], 0.36, ramp(cp.base, 0.12), BAND);
            put(k, [0.0, base + 0.05, f - 0.46], [wide * 0.86, 0.3, 0.2], &l, set);
            let e = tile(k, 0.6, 4.2, 3.4, ramp(cp.base, 0.08), 0.06, None);
            for q in BOTH { put(k, [q * (w + 0.2), base - 1.9, 0.4], [0.6, 4.0, 3.4], &e, tapered([1.0, 0.72])); put(k, [q * (w + 0.54), base - 1.4, 0.4], [0.12, 1.2, 1.2], &l, set); }
        }
        (Form::Hard, _) => {
            let a = own(k, 8.0, 3.0, 5.0, 0.0);
            put(k, [0.0, base + 1.6, zc], [wide + 0.2, 3.0, deep + 0.2], &a, tapered([1.12, 1.1]));
            let r = sw(k, hi, 0.4);
            for x in [0.0, 1.7, -1.7] { put(k, [x, base + 3.1, zc], [0.8, 0.5, deep * 0.86], &r, set); }
            let e = own(k, 9.0, 0.5, 5.0, -0.06);
            put(k, [0.0, base + 0.15, zc - 0.7], [wide + 1.1, 0.4, deep + 2.3], &e, set);
            if d.id == "firehelm" {
                // (long behind, so that what drips off it does not go down a neck; and a plate in front with a number on it)
                put(k, [0.0, base - 0.5, b + 1.3], [wide * 0.86, 0.4, 3.0], &e, turned([0.42, 0.0, 0.0]));
                let m = tile(k, 2.4, 2.8, 0.4, c2, 0.1, Some(&|t| (t.side == Side::Front && t.fx == 2 && t.fy > 0 && t.fy < 4).then_some(Some(INK))));
                put(k, [0.0, base + 2.0, f - 0.3], [2.3, 2.7, 0.35], &m, Set { rot: [-0.12, 0.0, 0.0], taper: [0.8, 1.0], ..set });
            } else {
                let (m, l) = (sw(k, tint(60.0, 58.0, 62.0), 0.3), glow(k, tint(255.0, 240.0, 190.0)));
                put(k, [0.0, base + 1.3, f - 0.35], [1.6, 1.2, 0.8], &m, set);
                put(k, [0.0, base + 1.3, f - 0.8], [0.95, 0.8, 0.3], &l, set);
            }
        }
        (Form::Kabuto, _) => {
            // a ridged bowl, a neck guard in plates one under the other, wings turned back before the ears and two horns of gilt over the brow
            let m = cp.base;
            let a = tile(k, 8.0, 4.0, 5.0, m, 0.08, Some(&|t| (!t.side.end() && t.fx % 4 == 0).then(|| Some(ramp(m, 0.24)))));
            put(k, [0.0, base + 1.9, zc], [wide + 0.2, 4.0, deep + 0.2], &a, tapered([1.12; 2]));
            band(k, h, [base - 0.4, base + 0.5], 0.3, c2, BAND);
            for i in 0..3 {
                let v = i as f32;
                let e = tile(k, 8.0, 1.2, 0.6, ramp(m, if i % 2 == 0 { -0.12 } else { 0.06 }), 0.06, Some(&|t| (t.side != Side::Top && t.fy == t.fh - 1).then_some(Some(BRASS))));
                put(k, [0.0, base - 0.9 - v * 1.0, b + 0.35 + v * 0.36], [wide + 0.4 + v * 0.7, 1.15, 0.5], &e, turned([-0.3, 0.0, 0.0]));
                for q in BOTH { put(k, [q * (w + 0.35 + v * 0.36), base - 0.9 - v * 1.0, 1.4], [0.5, 1.15, deep * 0.62], &e, turned([0.0, 0.0, q * 0.3])); }
            }
            let (p, g_) = (tile(k, 0.5, 2.4, 1.8, ramp(m, 0.05), 0.06, None), sw(k, BRASS, 0.75));
            for q in BOTH {
                put(k, [q * (w + 0.5), base - 0.3, -3.0], [0.5, 2.4, 1.8], &p, turned([0.0, q * -0.7, 0.0]));
                put(k, [q * 1.7, base + 2.6, f - 0.5], [0.8, 3.2, 0.35], &g_, Set { rot: [0.0, 0.0, q * -0.5], taper: [1.5, 1.0], ..set });
                put(k, [q * 3.0, base + 4.7, f - 0.5], [0.6, 2.4, 0.3], &g_, Set { rot: [0.0, 0.0, q * -0.24], taper: [1.4, 1.0], ..set });
            }
            put(k, [0.0, base + 1.2, f - 0.5], [1.6, 1.6, 0.4], &g_, turned([0.0, 0.0, TURN]));
        }
        (Form::Beret, _) => {
            // a band round the head, and the rest of it pulled over to one side
            let (a, s) = (own(k, 9.0, 1.7, 5.0, 0.0), sw(k, lo, 0.1));
            band(k, h, [base - 0.1, base + 0.7], 0.0, lo, BAND);
            put(k, [0.7, base + 1.4, zc + 0.1], [wide + 1.9, 1.7, deep + 1.3], &a, Set { rot: [0.0, 0.0, -0.13], taper: [0.88; 2], ..set });
            put(k, [1.0, base + 2.35, zc + 0.1], [wide * 0.7, 0.6, deep * 0.72], &a, turned([0.0, 0.0, -0.13]));
            put(k, [1.1, base + 2.85, zc + 0.1], [0.4, 0.7, 0.4], &s, set);
        }
        (Form::Bonnet | Form::Coif, id) => {
            if matches!(c, Custom::Ossu) && id != "headcloth" && id != "hindsight" { return turban(k, cp, h); }
            if id == "headcloth" { return nemes(k, cp, h); }
            let bonnet = d.form == Form::Bonnet;
            around(k, cp, wide + 0.2, -4.35, b + 0.1, [8.7 + v * 0.45, if id == "hindsight" { 2.2 } else { 0.6 }], bonnet.then(|| ramp(cp.base, 0.12)));
            if id == "hindsight" { return; }
            let f_ = own(k, 2.0, 1.6, 1.0, 0.0);
            put(k, [0.0, 1.2, b + 0.5], [1.9, 1.6, 1.0], &f_, set);
            for q in BOTH {
                let dir = Vec3::new(q * 0.25, -0.9, 0.2).normalize();
                let e = k.strand(J::Head, Vec3::new(q * 0.4, 0.8, b + 0.6), &[dir * 1.5, dir * 1.3], Hang { stiff: 0.06, drag: 0.09, weight: 0.8, keep: keep::HEAD | keep::BACK, thick: 0.2, back: true, ..Hang::default() });
                for j in e { let f_ = own(k, 1.0, 1.5, 0.5, 0.0); k.piece(j, Vec3::new(q * 0.15, -0.65, 0.0), Vec3::new(1.0, 1.5, 0.25), &f_, set); }
            }
        }
        (Form::HoodUp, _) => {
            let top = 9.0 + v * 0.3;
            around(k, cp, wide + 0.7, -4.9, b + 0.6, [top, -0.3], Some(shop(c).fur.map_or_else(|| ramp(cp.base, 0.12), hex)));
            let f_ = own(k, 3.4, 2.4, 1.4, 0.0);
            put(k, [0.0, top - 1.3, b + 0.9], [3.4, 2.4, 1.4], &f_, Set { taper: [0.8, 0.6], rot: [-0.2, 0.0, 0.0], ..set });
            let (m, f_) = (k.m().clone(), strip(k, 1.4, cp.base, 0.1, "hood", None));
            let rings = [Ring::new(0.0, m.chest_h + 0.9, m.neck_w + 2.6, -m.chest_d * 0.5 - 0.5, m.chest_d * 0.5 + 0.7, of_two(J::Neck, 0.5, J::Chest, 0.5)), Ring::new(1.0, m.chest_h - 0.7, m.chest_w + 1.0, -m.chest_d * 0.5 - 0.75, m.chest_d * 0.5 + 0.75, J::Chest.w())];
            k.loft(&Loft::new(J::Chest, &rings, Skin::Faces(f_)));
        }
        (Form::Crown, _) => {
            // a circlet, and what stands up from it before
            let (y, gem) = (5.7, if (lum(c2) - lum(cp.base)).abs() > 0.1 { c2 } else { GEMS[seed % 5] });
            let (f_, r) = (strip(k, 0.5, BRASS, 0.1, "circlet", None), |i: f32| Ring::new(i, y + 0.3 - i * 0.6, wide + 0.2, f - 0.9, b + 0.12, J::Head.w()));
            k.loft(&Loft { top: true, bottom: true, ..Loft::new(J::Head, &[r(0.0), r(1.0)], Skin::Faces(f_)) });
            let (m, j) = (tile(k, 1.2, 1.2, 0.5, BRASS, 0.1, None), sw(k, gem, 0.95));
            put(k, [0.0, y, f - 1.05], [1.3, 1.3, 0.4], &m, turned([0.0, 0.0, TURN]));
            put(k, [0.0, y, f - 1.2], [0.8, 0.8, 0.4], &j, turned([0.0, 0.0, TURN]));
            put(k, [0.0, y + 1.5, f - 0.95], [1.0, 1.9, 0.35], &m, tapered([1.5, 1.0]));
            for q in BOTH {
                put(k, [q * 1.4, y + 0.95, f - 0.9], [0.8, 1.5, 0.35], &m, Set { taper: [1.5, 1.0], rot: [0.0, 0.0, q * -0.22], ..set });
                put(k, [q * 2.6, y + 0.65, f - 0.85], [0.7, 1.0, 0.35], &m, Set { taper: [1.5, 1.0], rot: [0.0, 0.0, q * -0.4], ..set });
            }
        }
        (Form::Lobes, _) => {
            // starched, in five lobes over a band
            let y = 8.6 + v * 0.6;
            let (a, s) = (tile(k, 1.2, 1.3, 0.8, cp.base, 0.04, None), sw(k, cp.base, 0.05));
            for i in -3..4 { let i = i as f32; put(k, [i * 1.25, y + 0.35 - i.abs() * 0.12, -1.6], [1.15, 1.3, 0.8], &a, Set { rot: [0.0, 0.0, i * -0.06], sh: if i as i32 % 2 != 0 { 0.94 } else { 1.0 }, ..set }); }
            for q in BOTH { put(k, [q * (w + 0.02), 5.9, -1.6], [0.3, 5.0, 0.8], &s, set); }
        }
        (Form::Folded, _) => {
            let y = base.min(7.6) + 0.2;
            let (a, r) = (tile(k, 6.0, 1.7, 2.5, cp.base, 0.04, None), sw(k, tint(206.0, 48.0, 52.0), 0.1));
            let y = y.max(8.0 + v * 0.4);
            put(k, [0.0, y + 0.9, -1.4], [wide * 0.72, 1.7, 2.4], &a, tapered([0.86, 1.0]));
            put(k, [0.0, y + 0.9, -2.72], [0.5, 1.1, 0.12], &r, set);
            put(k, [0.0, y + 0.9, -2.72], [1.1, 0.45, 0.12], &r, set);
        }
        (Form::Headset, _) => {
            let l = glow(k, c2);
            let (y, x, a) = (8.8 + v * 0.85, w + 0.34 + v * 0.24, sw(k, cp.base, 0.3));
            put(k, [0.0, y, 0.3], [x * 2.0 + 0.5, 0.6, 1.3], &a, set);
            for q in BOTH { put(k, [q * x, y - 2.0, 0.3], [0.6, 4.2, 1.2], &a, set); put(k, [q * (x + 0.2), 3.7, 0.3], [1.1, 2.4, 2.4], &a, set); put(k, [q * (x + 0.78), 3.7, 0.3], [0.14, 1.3, 1.3], &l, set); }
        }
        _ => { let a = own(k, 8.0, 3.2, 5.0, 0.0); put(k, [0.0, base + 1.6, zc], [wide, 3.2, deep], &a, tapered([1.05; 2])); }
    }
}
/// Cloth all round the head but the face: a roof, two sides and a back, and a rim before. `y`: its top, and how low it goes.
fn around(k: &mut Maker, cp: &Cloth, w: f32, f: f32, b: f32, y: [f32; 2], rim: Option<Tint>) {
    let cloth = cut_from(k, cp, 9.0, 9.0, 5.0, 0.0, None);
    let (top, low) = (y[0], y[1]);
    let r = |y: f32, s: f32, d: f32, sh: f32| Ring { sh, ..Ring::new((top - y) / (top - low) * 9.0, y, w * s, f * d, b * (0.6 + 0.4 * s), J::Head.w()) };
    k.loft(&Loft { top: true, skip: &[Side::Front], ..Loft::new(J::Head, &[r(top, 0.8, 0.8, 1.0), r(top - 0.9, 1.0, 1.0, 1.0), r(3.5f32.max(low + 0.5), 1.02, 1.0, 1.0), r(low, 0.96, 0.92, 0.94)], Skin::Faces(cloth)) });
    let (e, f_) = match rim { Some(c) => (0.95, strip(k, 6.0, c, 0.12, "rim", None)), None => (0.7, cloth) };
    put(k, [0.0, top - 0.75, f + 0.1], [w * 0.94, 1.15, e], &f_, Set::default());
    for q in BOTH { put(k, [q * (w * 0.5 - 0.22), (top + low) * 0.5 - 0.4, f + 0.15], [0.75, top - low - 1.3, e], &f_, Set::default()); }
}
/// Wound in courses, each a little further round than the last, and one end hanging behind.
fn turban(k: &mut Maker, cp: &Cloth, h: &Crown) {
    let (w, zc, d, wide, base) = (h.w, h.mid(), h.deep(), h.wide(), h.base);
    // (it goes round the head, not over it: the hair is taken up into it)
    let base = base.max(5.6);
    for i in 0..4 {
        let (s, odd) = (1.0 - (i as f32 - 1.2).abs() * 0.07, i % 2 == 1);
        let f = cut_from(k, cp, 9.0, 1.4, 5.0, if odd { -0.08 } else { 0.04 }, None);
        put(k, [0.0, base - 0.2 + i as f32 * 1.12, zc], [wide * s + 1.3, 1.35, d * s + 1.2], &f, Set { rot: [if odd { 0.05 } else { -0.05 }, 0.0, if odd { 0.09 } else { -0.09 }], sh: if odd { 0.95 } else { 1.0 }, ..Set::default() });
    }
    let f = cut_from(k, cp, 6.0, 1.0, 5.0, 0.0, None);
    put(k, [0.0, base + 4.0, zc], [wide * 0.66, 0.9, d * 0.66], &f, Set::default());
    let (m, j) = (sw(k, BRASS, 0.6), sw(k, SEA, 0.9));
    put(k, [0.0, base + 1.0, h.f - 0.95], [1.1, 1.1, 0.4], &m, turned([0.0, 0.0, TURN]));
    put(k, [0.0, base + 1.0, h.f - 1.15], [0.6, 0.6, 0.4], &j, turned([0.0, 0.0, TURN]));
    let e = k.strand(J::Head, Vec3::new(-w * 0.5, base - 0.6, h.b + 0.7), &[2.2, 2.1, 1.8].map(|l| Vec3::new(0.0, -l, 0.0)), Hang { stiff: 0.06, drag: 0.08, weight: 0.8, keep: keep::HEAD | keep::BACK, thick: 0.25, back: true, ..Hang::default() });
    for (i, j) in e.into_iter().enumerate() { let f = cut_from(k, cp, 1.7, 2.3, 0.5, 0.0, None); k.piece(j, Vec3::new(0.0, -1.0, 0.0), Vec3::new(1.7 - i as f32 * 0.1, 2.35, 0.3), &f, Set::default()); }
}
/// The striped cloth of whoever guards the river's towns: tight over the brow, wide behind the ears, two ends down on the breast, and a head of brass that looks at one.
fn nemes(k: &mut Maker, cp: &Cloth, h: &Crown) {
    let (wide, b, top) = (h.wide(), h.b, 8.7 + h.v * 0.45);
    let two = cp.second;
    let striped = |t: &Tx| (!t.side.end() && t.fy % 4 < 2).then_some(Some(two));
    let f = cut_from(k, cp, 9.0, 9.0, 5.0, 0.0, Some(&striped));
    let r = |y: f32, s: f32, f: f32, b: f32| Ring::new((top - y) / (top + 0.4) * 9.0, y, wide * s, f, b, J::Head.w());
    k.loft(&Loft { top: true, skip: &[Side::Front], ..Loft::new(J::Head, &[r(top, 0.84, h.f * 0.84, b * 0.8), r(top - 1.0, 1.02, h.f - 0.12, b + 0.1), r(3.6, 1.3, -2.6, b + 0.7), r(-0.4, 1.16, -1.4, b + 0.5)], Skin::Faces(f)) });
    let m = strip(k, 0.9, BRASS, 0.1, "nemes", None);
    put(k, [0.0, top - 1.5, h.f - 0.2], [wide * 1.02, 1.0, 0.6], &m, Set::default());
    let (g, j) = (sw(k, BRASS, 0.75), sw(k, SEA, 0.9));
    put(k, [0.0, top - 0.4, h.f - 0.7], [0.6, 1.9, 0.6], &g, tapered([1.5, 1.2]));
    put(k, [0.0, top + 0.7, h.f - 0.95], [0.7, 0.5, 0.9], &g, Set::default());
    put(k, [0.0, top - 0.8, h.f - 1.05], [0.4, 0.4, 0.2], &j, turned([0.0, 0.0, TURN]));
    let (cd, ch) = (k.m().chest_d, k.m().chest_h);
    for q in BOTH {
        let e = k.strand(J::Chest, Vec3::new(q * (wide * 0.5 - 0.7), ch + 0.5, -cd * 0.5 - 0.5), &[Vec3::new(q * -0.16, -1.7, 0.0), Vec3::new(q * -0.1, -1.6, 0.0)], Hang { stiff: 0.3, drag: 0.1, weight: 0.8, keep: keep::CHEST, thick: 0.25, ..Hang::default() });
        for j in e { let f = cut_from(k, cp, 1.7, 2.0, 0.5, 0.0, Some(&striped)); k.piece(j, Vec3::new(0.0, -0.85, 0.0), Vec3::new(1.7, 1.95, 0.4), &f, Set::default()); }
    }
}

/// What a people puts on a hat, or wears instead of one.
fn deck(k: &mut Maker, o: OnHat, h: &Crown, cp: &Cloth, c: Custom) {
    let (w, f, b, base, zc, wide, deep, v) = (h.w, h.f, h.b, h.base, h.mid(), h.wide(), h.deep(), h.v);
    let set = Set::default();
    let seed = k.seed as usize;
    let thread = if lum(cp.base) > 0.55 { [tint(164.0, 44.0, 48.0), tint(52.0, 74.0, 132.0), tint(70.0, 104.0, 60.0)][seed % 3] } else { IVORY };
    match o {
        OnHat::Wheat => {
            let g = tint(224.0, 188.0, 96.0);
            let e = [g, ramp(g, -0.16), ramp(g, 0.2)].map(|c| sw(k, c, 0.05));
            let up = base + 1.7;
            for (i, a, p) in about(h, 18, up) { put(k, [p.x, up + (i % 2) as f32 * 0.35, p.z], [1.8, 0.7, 0.6], &e[i % 3], turned([0.0, -a, if i % 2 == 1 { 0.5 } else { -0.3 }])); }
            let e = [tint(204.0, 52.0, 44.0), tint(84.0, 110.0, 190.0)].map(|c| sw(k, c, 0.1));
            for (i, a, p) in about(h, 7, up + 0.5) { if a.cos() > 0.2 { put(k, [p.x, p.y, p.z - 0.3], [0.95, 0.95, 0.5], &e[1 - i % 2], turned([0.0, -a, 0.6])); } }
        }
        OnHat::Ribbon => {
            let (e, l) = (sw(k, thread, 0.1), sw(k, ramp(thread, -0.1), 0.1));
            for q in BOTH { put(k, [q * (w + 0.5), 3.4, -1.6], [0.3, 6.6, 1.2], &e, turned([0.12, 0.0, q * 0.06])); }
            put(k, [0.0, -0.15, -3.5], [2.6, 0.95, 0.7], &e, set);
            let j = k.strand(J::Head, Vec3::new(0.0, -0.2, -3.4), &[Vec3::new(0.0, -1.3, 0.0)], Hang { stiff: 0.06, drag: 0.09, weight: 0.7, keep: keep::CHEST, thick: 0.2, ..Hang::default() });
            for q in BOTH { k.piece(j[0], Vec3::new(q * 0.5, -0.8, 0.0), Vec3::new(0.7, 1.5, 0.24), &l, turned([0.0, 0.0, q * 0.2])); }
        }
        OnHat::Gauges => {
            let (m, l, i) = (sw(k, BRASS, 0.6), sw(k, GLASS, 0.9), sw(k, IVORY, 0.2));
            for q in BOTH { put(k, [q * 1.75, base + 1.25, f - 0.5], [2.3, 1.9, 0.7], &m, set); put(k, [q * 1.75, base + 1.25, f - 0.88], [1.5, 1.15, 0.2], &l, set); }
            put(k, [w + 0.5, base + 1.4, -1.0], [0.6, 1.8, 1.8], &m, set);
            put(k, [w + 0.84, base + 1.4, -1.0], [0.14, 1.2, 1.2], &i, set);
        }
        OnHat::SunDisc => {
            let (m, j, y, z) = (sw(k, BRASS, 0.75), sw(k, SEA, 0.9), 6.6, f - 1.0);
            for t in [0.0, TURN] { put(k, [0.0, y, z], [1.7, 1.7, 0.4], &m, turned([0.0, 0.0, t])); }
            put(k, [0.0, y, z - 0.24], [0.8, 0.8, 0.3], &j, turned([0.0, 0.0, TURN]));
            for i in 0..7 { let a = -1.35 + i as f32 * 0.45; put(k, [a.sin() * 1.6, y + a.cos() * 1.6, z], [0.3, if i % 2 == 1 { 1.0 } else { 1.5 }, 0.24], &m, turned([0.0, 0.0, -a])); }
            for q in BOTH {
                let e = k.strand(J::Head, Vec3::new(q * (w + 0.35), 5.4, -1.8), &[Vec3::new(0.0, -1.1, 0.0); 2], Hang { stiff: 0.05, drag: 0.08, keep: keep::ARMS, thick: 0.15, ..Hang::default() });
                for j in e { k.piece(j, Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.18, 0.9, 0.18), &m, set); k.piece(j, Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.24, 0.6, 0.6), &m, set); }
            }
        }
        OnHat::Antlers => {
            let e = tile(k, 1.0, 3.0, 1.0, tint(176.0, 152.0, 118.0), 0.2, None);
            let up = v * 0.6;
            for q in BOTH {
                let x = w * 0.62;
                for (dx, y, z, s, r) in [(0.0, 9.6, 0.2, [0.75, 3.2, 0.75], [0.1, 0.0, -0.5]), (1.7, 11.9, 0.5, [0.62, 3.0, 0.62], [0.2, 0.0, -0.16]), (0.5, 11.6, -0.6, [0.5, 1.9, 0.5], [-0.5, 0.0, 0.36]), (2.4, 13.2, -0.3, [0.45, 1.7, 0.45], [-0.6, 0.0, -0.3]), (2.3, 10.7, 0.7, [0.42, 1.4, 0.42], [0.3, 0.0, -1.1])] {
                    put(k, [q * (x + dx), y + up, z], s, &e, turned([r[0], 0.0, q * r[2]]));
                }
            }
            let e = sw(k, shop(c).fur.map_or(FUR, hex), 0.02);
            for (i, a, p) in about(h, 16, 7.4) { put(k, [p.x, p.y, p.z], [1.5, 1.2, 0.7], &e, turned([0.0, -a, if i % 2 == 1 { 0.2 } else { -0.2 }])); }
        }
        OnHat::Flowers => {
            const HUES: [Tint; 5] = [tint(226.0, 90.0, 110.0), tint(244.0, 224.0, 214.0), tint(240.0, 186.0, 74.0), tint(150.0, 110.0, 200.0), tint(232.0, 130.0, 60.0)];
            let g = [0.0, 0.24].map(|l| sw(k, ramp(LEAF, l), 0.08));
            let y = 7.4f32.min(base + 1.2).max(6.6);
            for (i, a, p) in about(h, 16, y) { put(k, [p.x, p.y, p.z], [1.5, 0.75, 0.4], &g[i % 2], turned([0.2, -a, if i % 2 == 1 { 0.5 } else { -0.5 }])); }
            let m = sw(k, tint(250.0, 214.0, 100.0), 0.1);
            for (i, a, p) in about(h, 9, y + 0.4) {
                let e = sw(k, HUES[(i + seed) % 5], 0.08);
                for t in [0.0, TURN] { put(k, [p.x * 1.02, p.y, p.z - a.cos() * 0.2], [1.35, 1.35, 0.36], &e, turned([0.0, -a, t])); }
                put(k, [p.x * 1.05, p.y, p.z - a.cos() * 0.5], [0.5, 0.5, 0.4], &m, turned([0.0, -a, 0.0]));
            }
        }
        OnHat::Plume => {
            let c = if lum(cp.base) > 0.4 { tint(150.0, 40.0, 56.0) } else { IVORY };
            let way = [Vec3::new(0.2, 0.75, 0.62), Vec3::new(0.14, 0.2, 0.97), Vec3::new(0.05, -0.5, 0.86)];
            let e = k.strand(J::Head, Vec3::new(w * 0.7, base + 1.6, 1.4), &[way[0].normalize() * 2.0, way[1].normalize() * 2.0, way[2].normalize() * 1.8], Hang { stiff: 0.42, drag: 0.1, weight: 0.5, keep: keep::BACK, thick: 0.2, ..Hang::default() });
            let q = tile(k, 0.6, 2.0, 1.6, c, 0.16, Some(&|t| (!t.side.flat() && !t.side.end() && (t.fx + t.fy) % 3 == 0).then(|| Some(ramp(c, -0.24)))));
            for (i, j) in e.into_iter().enumerate() { k.piece(j, way[i], Vec3::new(0.55, 1.5 - i as f32 * 0.2, 2.5), &q, turned([-way[i].y.atan2(way[i].z), 0.0, 0.0])); }
            let m = sw(k, BRASS, 0.7);
            put(k, [w * 0.72, base + 1.3, 1.0], [0.8, 1.2, 1.2], &m, set);
        }
        OnHat::Tiara => {
            let m = sw(k, BRASS, 0.75);
            for i in 0..7usize {
                let (a, s) = (-1.05 + i as f32 * 0.35, 1.0 - (i as f32 - 3.0).abs() / 4.4);
                put(k, [a.sin() * (w + 0.45), 7.5 + v * 0.4 + s * 0.8, zc - a.cos() * (deep * 0.5 + 0.95 + v * 0.3)], [0.7, 0.9 + s * 1.9, 0.3], &m, Set { rot: [0.1, -a, 0.0], taper: [0.5, 1.0], ..set });
                let e = sw(k, GEMS[(seed + i % 2) % 5], 0.95);
                put(k, [a.sin() * (w + 0.5), 7.3 + v * 0.4, zc - a.cos() * (deep * 0.5 + 1.18 + v * 0.3)], [0.42, 0.42, 0.2], &e, turned([0.0, -a, TURN]));
            }
        }
        OnHat::Phones => {
            let c = [tint(44.0, 46.0, 56.0), tint(240.0, 240.0, 244.0), tint(214.0, 96.0, 120.0), tint(90.0, 150.0, 170.0)][seed % 4];
            let (a, e) = (sw(k, c, 0.3), sw(k, ramp(c, if lum(c) > 0.5 { -0.24 } else { 0.3 }), 0.2));
            let (y, x) = (8.8 + v * 0.85, w + 0.34 + v * 0.24);
            put(k, [0.0, y, 0.3], [x * 2.0 + 0.5, 0.8, 1.7], &a, set);
            for q in BOTH { put(k, [q * x, y - 2.0, 0.3], [0.7, 4.2, 1.5], &a, set); put(k, [q * (x + 0.2), 3.7, 0.3], [1.3, 3.1, 3.1], &a, set); put(k, [q * (x - 0.3), 3.7, 0.3], [0.8, 3.6, 3.6], &e, set); put(k, [q * (x + 0.88), 3.7, 0.3], [0.14, 1.5, 1.5], &e, set); }
        }
        OnHat::Horns => {
            let (a, r) = (sw(k, tint(92.0, 84.0, 78.0), 0.35), sw(k, RUST, 0.2));
            for q in BOTH {
                put(k, [q * (w + 0.8), base + 2.2, -0.6], [1.9, 0.85, 0.85], &a, turned([0.0, 0.0, q * 0.3]));
                put(k, [q * (w + 1.9), base + 3.4, -0.6], [0.7, 2.2, 0.7], &a, turned([0.0, 0.0, q * -0.2]));
                put(k, [q * (w + 0.1), base + 2.0, -0.6], [0.5, 1.6, 1.6], &r, set);
            }
            put(k, [0.0, base + 2.4, f - 0.2], [1.1, 2.6, 0.4], &r, set);
        }
        OnHat::Candle => {
            let (m, l, t, s) = (sw(k, BRASS, 0.6), glow(k, tint(255.0, 228.0, 150.0)), sw(k, tint(120.0, 92.0, 60.0), 0.3), sw(k, HIDE, 0.1));
            put(k, [0.0, base + 1.7, f - 0.8], [1.9, 2.0, 1.1], &m, set);
            put(k, [0.0, base + 1.7, f - 1.4], [1.2, 1.3, 0.24], &l, set);
            put(k, [0.0, base + 3.1, f - 0.8], [1.2, 0.8, 0.8], &t, set);
            for q in BOTH { put(k, [q * (w + 0.1), base + 0.6, 0.0], [0.3, 0.8, deep], &s, set); }
        }
        OnHat::Cat => {
            let (a, e) = (sw(k, tint(34.0, 34.0, 42.0), 0.4), glow(k, cp.second));
            let y = 9.0 + v;
            put(k, [0.0, y, 0.0], [wide + 0.8, 0.6, 1.3], &a, set);
            for q in BOTH {
                put(k, [q * w * 0.62, y + 1.2, 0.0], [2.0, 2.2, 0.8], &a, Set { rot: [0.0, 0.0, q * -0.24], taper: [3.0, 1.0], ..set });
                put(k, [q * w * 0.62, y + 1.0, -0.42], [1.0, 1.3, 0.2], &e, Set { rot: [0.0, 0.0, q * -0.24], taper: [2.6, 1.0], ..set });
                put(k, [q * (w + 0.4), 3.8, 0.0], [1.0, 2.6, 2.6], &a, set);
                put(k, [q * (w + 0.95), 3.8, 0.0], [0.14, 1.5, 1.5], &e, set);
                put(k, [q * (w + 0.2), y - 2.0, 0.0], [0.5, 3.6, 0.9], &a, set);
            }
        }
        OnHat::Halo => {
            let (m, l, r) = (sw(k, BRASS, 0.75), glow(k, tint(150.0, 244.0, 216.0)), w + 2.1);
            for i in 0..13 {
                let a = -2.1 + i as f32 * 0.35;
                put(k, [a.sin() * r, 6.2 + a.cos() * r, b + 1.1], [1.75, 0.5, 0.4], &m, turned([0.0, 0.0, -a]));
                if i % 2 == 0 { put(k, [a.sin() * (r + 0.75), 6.2 + a.cos() * (r + 0.75), b + 1.1], [0.42, 1.1, 0.34], if i % 4 != 0 { &m } else { &l }, turned([0.0, 0.0, -a])); }
            }
        }
    }
}

/// Does something cover their mouth?
pub fn masked(p: &crate::body::build::PersonLook) -> bool {
    p.outfit.get(Slot::Face).is_some_and(|g| matches!(g.def().form, Form::Mask | Form::Bandana | Form::Respirator))
}

/// Spectacles, goggles, a patch, a mask.
pub fn face(k: &mut Maker) {
    let Some(g) = k.look.outfit.get(Slot::Face) else { return };
    let form = g.def().form;
    let own = if g.by > 0 { Custom::of(g.by) } else { Custom::of(k.look.outfit.custom) };
    let feats = super::mien::Features::of(&k.look.pheno, k.m());
    let (eye, w) = (feats.eye(1), k.m().head_w);
    let (c, seed) = (of(g.a), g.seed as usize);
    let set = Set::default();
    let z = -4.5;
    let hide = tint(70.0, 52.0, 40.0);
    match form {
        Form::Mask if own == Custom::Ossu => {
            // a veil hung with coins
            let f = tile(k, 7.0, 2.6, 0.3, c, 0.08, Some(&|t| (t.side == Side::Front && (t.fy == 0 || t.fy == 1 && t.fx % 2 == 1)).then_some(Some(BRASS))));
            let e = k.strand(J::Head, Vec3::new(0.0, 1.5, -4.75), &[Vec3::new(0.0, -1.5, 0.0), Vec3::new(0.0, -1.4, 0.0)], Hang { stiff: 0.12, drag: 0.09, weight: 0.5, keep: keep::CHEST, thick: 0.2, flat: true, ..Hang::default() });
            for (i, j) in e.into_iter().enumerate() { k.piece(j, Vec3::new(0.0, -0.7, 0.0), Vec3::new(6.6 - i as f32 * 0.7, 1.6, 0.24), &f, tapered([0.9, 1.0])); }
            let m = sw(k, BRASS, 0.7);
            for q in BOTH { put(k, [q * (w * 0.5 + 0.06), 1.7, -2.2], [0.16, 0.3, 4.8], &m, set); }
        }
        Form::Mask => {
            let f = tile(k, 5.4, 1.4, 0.4, c, 0.03, Some(&|t| (t.side == Side::Front && t.fy == 1).then(|| Some(ramp(c, -0.14)))));
            put(k, [0.0, 0.45, -4.32], [5.4, 1.3, 0.45], &f, set);
            put(k, [0.0, 0.45, -4.55], [3.4, 1.0, 0.3], &f, set);
            let s = sw(k, ramp(c, -0.12), 0.0);
            for q in BOTH { put(k, [q * (w * 0.5 + 0.03), 0.9, -2.2], [0.14, 0.2, 4.3], &s, set); }
        }
        Form::Bandana => {
            // a kerchief over the mouth, its corner hanging, tied behind
            let cp = super::skin::cloth(g, Way { span: [16.0, 8.0], whole: true, ..Way::default() });
            let f = cut_from(k, &cp, 8.0, 2.0, 5.0, 0.0, None);
            let rings = [Ring::new(0.0, 1.5, w + 0.5, -4.5, 4.4, J::Head.w()), Ring::new(2.0, -0.35, w + 0.3, -4.35, 4.3, J::Head.w())];
            k.loft(&Loft { top: true, bottom: true, ..Loft::new(J::Head, &rings, Skin::Faces(f)) });
            let f = cut_from(k, &cp, 4.0, 1.7, 0.5, -0.04, None);
            put(k, [0.0, -0.9, -4.4], [5.6, 1.6, 0.3], &f, Set { taper: [0.24, 1.0], rot: [-0.1, 0.0, 0.0], ..set });
            let f = cut_from(k, &cp, 1.0, 1.4, 0.4, 0.0, None);
            for q in BOTH { put(k, [q * 0.55, -0.3, 4.75], [0.9, 1.5, 0.3], &f, turned([0.15, 0.0, q * 0.4])); }
        }
        // on the tide's shore a whole gas mask pushed up, with its lenses over the brow
        Form::Respirator if own == Custom::Salt && seed % 2 == 0 => {
            let r = tint(70.0, 66.0, 58.0);
            let f = tile(k, 6.0, 3.0, 1.0, r, 0.12, None);
            put(k, [0.0, 0.2, -4.7], [5.8, 2.6, 1.0], &f, tapered([0.8, 1.0]));
            let (a, e, l, s, h) = (sw(k, tint(48.0, 46.0, 46.0), 0.3), sw(k, RUST, 0.3), sw(k, tint(120.0, 134.0, 110.0), 0.9), sw(k, r, 0.2), sw(k, HIDE, 0.1));
            put(k, [0.0, -0.3, -5.6], [1.9, 1.9, 1.4], &a, set);
            put(k, [0.0, -0.3, -6.35], [1.4, 1.4, 0.3], &e, set);
            for q in BOTH { put(k, [q * 2.0, 6.3, -4.9], [2.5, 2.1, 0.6], &s, set); put(k, [q * 2.0, 6.3, -5.25], [1.7, 1.4, 0.2], &l, set); put(k, [q * (w * 0.5 + 0.08), 0.6, -0.4], [0.24, 0.6, 8.6], &h, set); put(k, [q * (w * 0.5 + 0.3), 6.3, 0.0], [0.24, 0.6, 9.4], &h, set); }
        }
        Form::Respirator => {
            let f = tile(k, 4.4, 2.4, 1.2, tint(54.0, 50.0, 52.0), 0.1, None);
            let (a, m, i, h) = (sw(k, tint(84.0, 80.0, 84.0), 0.3), sw(k, if own == Custom::Kuro { STEEL } else { BRASS }, 0.6), sw(k, INK, 0.2), sw(k, HIDE, 0.1));
            put(k, [0.0, 0.25, -4.75], [4.4, 2.3, 1.1], &f, tapered([0.86, 1.0]));
            put(k, [0.0, 0.15, -5.45], [1.7, 1.5, 0.5], &a, set);
            for q in BOTH {
                put(k, [q * 2.4, -0.1, -4.9], [1.7, 1.7, 1.2], &m, turned([0.0, q * -0.5, 0.0]));
                put(k, [q * 2.72, -0.1, -5.42], [1.1, 1.1, 0.3], &i, turned([0.0, q * -0.5, 0.0]));
                put(k, [q * (w * 0.5 + 0.06), 0.95, -0.4], [0.2, 0.5, 8.4], &h, set);
            }
        }
        Form::Visor => {
            // a black bar across the brow, and the line in it that is lit; it comes down over the eyes as often as not
            let (y, l) = (if seed % 3 == 0 { eye.y + 0.1 } else { 6.3 }, glow(k, of(g.b)));
            let (a, e) = (sw(k, tint(36.0, 36.0, 44.0), 0.5), sw(k, tint(36.0, 36.0, 44.0), 0.4));
            put(k, [0.0, y, -5.35 + if y < 5.0 { 0.6 } else { 0.0 }], [w * 0.98, 1.7, 0.6], &a, set);
            put(k, [0.0, y, -5.68 + if y < 5.0 { 0.6 } else { 0.0 }], [w * 0.86, 0.62, 0.14], &l, set);
            for q in BOTH { put(k, [q * (w * 0.5 + 0.42), y, -0.6], [0.3, 1.0, 9.4], &e, set); }
        }
        Form::Patch => {
            let (a, s) = (sw(k, tint(28.0, 25.0, 28.0), 0.1), sw(k, tint(34.0, 30.0, 32.0), 0.1));
            put(k, [-eye.x, eye.y + 0.2, -4.42], [2.6, 2.3, 0.35], &a, set);
            put(k, [-0.4, 4.6, -4.35], [w, 0.45, 0.25], &s, turned([0.0, 0.0, 0.5]));
            for q in BOTH { put(k, [q * (w * 0.5 + 0.05), if q < 0.0 { 3.0 } else { 6.4 }, -0.2], [0.2, 0.45, 8.2], &s, set); }
        }
        // (a half mask, for a ball: on the brow, a little crooked, with a feather)
        Form::Makeup if own == Custom::Crown && g.quality <= 2 => {
            let f = tile(k, 3.6, 3.4, 0.4, tint(244.0, 238.0, 228.0), 0.04, Some(&|t| if t.side != Side::Front { None } else if t.fx == 0 || t.fy == 0 { Some(Some(BRASS)) } else if t.fy > 2 && t.fy < 5 && t.fx > 1 && t.fx < 5 { Some(Some(INK)) } else { None }));
            let (q, e) = (if seed % 2 == 1 { 1.0 } else { -1.0 }, sw(k, WINE, 0.1));
            put(k, [q * 2.3, 6.4, -5.0], [3.5, 3.2, 0.5], &f, turned([-0.24, q * 0.2, q * -0.24]));
            put(k, [q * 3.7, 8.4, -4.4], [0.7, 2.6, 0.24], &e, turned([0.0, 0.0, q * -0.5]));
        }
        Form::Makeup => {}
        _ => {
            let (up, one) = (form == Form::Goggles, form == Form::Monocle);
            let lens = match form { Form::Shades => Some(tint(28.0, 28.0, 38.0)), Form::Goggles => Some(tint(116.0, 160.0, 140.0)), _ => None };
            let y = eye.y + if up { 4.1 } else { 0.0 };
            let (lw, lh, t, zz) = if up { (2.6, 2.1, 0.5, -5.3) } else { ((feats.w as f32 / 8.0 + 0.7).clamp(2.2, 3.1), if form == Form::Round { 2.3 } else { 2.0 }, 0.22, z) };
            let frame = if one { BRASS } else if up { BRASS } else { c };
            let f = sw(k, frame, 0.5);
            let l = lens.map(|c| tile(k, lw, lh, 0.5, c, 0.03, Some(&|t| (t.side == Side::Front && matches!(t.fx + t.fy, 3 | 4)).then(|| Some(ramp(c, 0.45))))));
            for q in if one { &BOTH[1..] } else { &BOTH[..] } {
                let q = *q;
                let x = q * eye.x;
                for e in BOTH { put(k, [x, y + e * lh * 0.5, zz], [lw, t, t + 0.1], &f, set); put(k, [x + e * lw * 0.5, y, zz], [t, lh + t, t + 0.1], &f, set); }
                if let Some(l) = &l { put(k, [x, y, zz + 0.05], [lw, lh, 0.14], l, set); }
                if one { put(k, [x - lw * 0.5 - 0.1, y - 1.9, zz + 0.3], [0.14, 2.6, 0.14], &f, turned([0.0, 0.0, 0.14])); }
                else if up { let s = sw(k, hide, 0.1); put(k, [q * (w * 0.5 + 0.05 + k.head.volume * 0.4), y + 0.3, zz * 0.5 + 2.4], [0.22, 0.9, 9.4], &s, set); }
                else { put(k, [q * (w * 0.5 + 0.05), y + 0.5, zz * 0.5 - 1.0], [0.22, 0.24, 4.6], &f, set); }
            }
            if !one { put(k, [0.0, y + 0.2, zz], [eye.x * 2.0 - lw + 0.1, t, t + 0.05], &f, set); }
        }
    }
    let _ = Vec2::ZERO;
}
