//! Wearing an ordinary player skin.
//!
//! A 64x64 picture, slim-armed or classic, as people have drawn them for years. Its
//! clothes are painted straight onto the body, texel for texel; its outer layer becomes
//! real cloth standing off the first; and its skin, hair and eyes are read out of it and
//! handed to the parts of a person that are alive, so the face still moves.

use super::paint::{each, unwrap, Layer, Part, Tx, HAIR};
use super::tone;
use crate::color::{Canvas, Rgb};
use crate::rng::splitmix;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guise {
    pub name: String,
    /// texels to a skin pixel: 1 for 64x64, 2 for 128x128
    pub scale: u16,
    /// arms three pixels wide instead of four
    pub slim: bool,
    #[serde(with = "packed")]
    pub px: Vec<[u8; 4]>,
    pub id: u64,
    /// what the living parts take from it
    pub tone: Option<f32>,
    pub hair: Option<Rgb>,
    pub eyes: Option<Rgb>,
    flesh: Rgb,
}

/// A box of the skin: corner of its unfolded strip, width, height, depth.
pub(super) type Limb = (i32, i32, i32, i32, i32);

pub(super) const HEAD: Limb = (0, 0, 8, 8, 8);
pub(super) const CROWN: Limb = (32, 0, 8, 8, 8);
pub(super) const TRUNK: Limb = (16, 16, 8, 12, 4);
pub(super) const OVER_TRUNK: Limb = (16, 32, 8, 12, 4);
pub(super) const ARM_R: Limb = (40, 16, 4, 12, 4);
pub(super) const OVER_ARM_R: Limb = (40, 32, 4, 12, 4);
pub(super) const ARM_L: Limb = (32, 48, 4, 12, 4);
pub(super) const OVER_ARM_L: Limb = (48, 48, 4, 12, 4);
pub(super) const LEG_R: Limb = (0, 16, 4, 12, 4);
pub(super) const OVER_LEG_R: Limb = (0, 32, 4, 12, 4);
pub(super) const LEG_L: Limb = (16, 48, 4, 12, 4);
pub(super) const OVER_LEG_L: Limb = (0, 48, 4, 12, 4);

impl Guise {
    /// From raw pixels, row by row.
    pub fn new(name: &str, w: usize, h: usize, rgba: &[u8]) -> Result<Guise, &'static str> {
        if w < 64 || w % 64 != 0 || w > 512 || (h != w && h * 2 != w) {
            return Err("A skin is 64 by 64, or a whole multiple of that.");
        }
        if rgba.len() != w * h * 4 {
            return Err("That picture is not all there.");
        }
        let n = w / 64;
        let mut px = vec![[0u8; 4]; w * w];
        for (o, q) in px.iter_mut().zip(rgba.chunks_exact(4)) {
            o.copy_from_slice(q);
        }
        let mut g = Guise { name: name.into(), scale: n as u16, slim: false, px, id: 0, tone: None, hair: None, eyes: None, flesh: Rgb(0, 0, 0) };
        if h < w {
            // the old layout has one arm and one leg, worn on both sides
            g.mirror((0, 16, 4, 12, 4), (16, 48, 4, 12, 4));
            g.mirror((40, 16, 4, 12, 4), (32, 48, 4, 12, 4));
        } else {
            g.slim = (20..32).all(|y| (54..56).all(|x| g.get(x * n as i32, y * n as i32)[3] == 0));
        }
        g.id = g.px.iter().fold(w as u64, |k, p| splitmix(k ^ u32::from_le_bytes(*p) as u64)) | 1;
        g.read();
        Ok(g)
    }

    fn get(&self, x: i32, y: i32) -> [u8; 4] {
        let w = self.scale as i32 * 64;
        if (0..w).contains(&x) && (0..w).contains(&y) { self.px[(y * w + x) as usize] } else { [0; 4] }
    }
    fn mirror(&mut self, from: Limb, to: Limb) {
        let n = self.scale as i32;
        let w = n * 64;
        for v in 0..to.3 * n {
            for face in 0..4u8 {
                let across = if face % 2 == 0 { to.2 } else { to.4 } * n;
                for u in 0..across {
                    let twin = [0, 3, 2, 1][face as usize];
                    let p = self.at(from, twin, (across - 1 - u) as f32 / across as f32 + 0.5 / across as f32, (v as f32 + 0.5) / (to.3 * n) as f32);
                    let x = strip(to, face) * n + u;
                    let y = (to.1 + to.4) * n + v;
                    self.px[(y * w + x) as usize] = p;
                }
            }
        }
    }
    /// A pixel by where it is on the limb: across and down its face, 0..1.
    fn at(&self, l: Limb, face: u8, u: f32, v: f32) -> [u8; 4] {
        let n = self.scale as f32;
        let w = if face % 2 == 0 { l.2 } else { l.4 } as f32 * n;
        let x = strip(l, face) * n as i32 + ((u * w) as i32).clamp(0, w as i32 - 1);
        let h = l.3 as f32 * n;
        self.get(x, (l.1 + l.4) * n as i32 + ((v * h) as i32).clamp(0, h as i32 - 1))
    }
    fn limb(&self, p: Part, outer: bool) -> Option<Limb> {
        let a = if self.slim { 3 } else { 4 };
        Some(match (p, outer) {
            (Part::Torso, false) => (16, 16, 8, 12, 4),
            (Part::Torso, true) => (16, 32, 8, 12, 4),
            (Part::Arm(1) | Part::Hand(1), false) => (40, 16, a, 12, 4),
            (Part::Arm(1) | Part::Hand(1), true) => (40, 32, a, 12, 4),
            (Part::Arm(_) | Part::Hand(_), false) => (32, 48, a, 12, 4),
            (Part::Arm(_) | Part::Hand(_), true) => (48, 48, a, 12, 4),
            (Part::Leg(1) | Part::Foot(1), false) => (0, 16, 4, 12, 4),
            (Part::Leg(1) | Part::Foot(1), true) => (0, 32, 4, 12, 4),
            (Part::Leg(_) | Part::Foot(_), false) => (16, 48, 4, 12, 4),
            (Part::Leg(_) | Part::Foot(_), true) => (0, 48, 4, 12, 4),
            _ => return None,
        })
    }
    /// The pixel that belongs on a texel of the body.
    fn on(&self, t: &Tx, outer: bool) -> [u8; 4] {
        let Some(l) = self.limb(t.part, outer) else { return [0; 4] };
        // hands and feet are the ends of the limbs they belong to
        let (from, rows, span) = match t.part {
            Part::Arm(_) => (0.0, 20.0, 0.77),
            Part::Hand(_) => (0.77, 6.0, 0.23),
            Part::Leg(_) => (0.0, 26.0, 0.88),
            Part::Foot(_) => (0.88, 5.0, 0.12),
            _ => (0.0, 20.0, 1.0),
        };
        self.at(l, t.face, (t.ux as f32 + 0.5) / t.fw as f32, from + (t.row as f32 + 0.5) / rows * span)
    }

    /// Every solid pixel on some faces of a limb, between two heights.
    fn every(&self, l: Limb, faces: &[u8], from: f32, to: f32) -> Vec<Rgb> {
        let n = self.scale as i32;
        let h = (l.3 * n) as f32;
        let mut v = vec![];
        for f in faces {
            let w = if f % 2 == 0 { l.2 } else { l.4 } * n;
            for y in (from * h) as i32..(to * h) as i32 {
                for x in 0..w {
                    let p = self.at(l, *f, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h);
                    if p[3] > 128 {
                        v.push(Rgb(p[0], p[1], p[2]));
                    }
                }
            }
        }
        v
    }
    /// Find the skin, the hair and the eyes in it.
    fn read(&mut self) {
        let lum = |c: &Rgb| c.0 as u32 * 3 + c.1 as u32 * 6 + c.2 as u32;
        let middle = |mut v: Vec<Rgb>| -> Option<Rgb> {
            v.sort_by_key(lum);
            v.get(v.len() / 2).copied()
        };
        // cheeks and chin
        let face = self.every(HEAD, &[0], 0.62, 1.0);
        let flesh = middle(face.into_iter().filter(human).collect());
        self.flesh = flesh.unwrap_or(Rgb(0, 0, 0));
        self.tone = flesh.map(|c| {
            (0..=20).map(|i| i as f32 / 20.0).min_by(|a, b| {
                let d = |t: f32| { let s = tone::skin(t); (s.0 as i32 - c.0 as i32).pow(2) + (s.1 as i32 - c.1 as i32).pow(2) + (s.2 as i32 - c.2 as i32).pow(2) };
                d(*a).cmp(&d(*b))
            }).unwrap_or(0.5)
        });
        // what stands off the head may be a hat; what is drawn on it is hair
        self.hair = [self.every(HEAD, &[1, 2, 3], 0.0, 0.45), self.every(CROWN, &[0, 1, 2, 3], 0.0, 0.5)].into_iter().find_map(|mut v| {
            v.retain(|c| !self.bare(*c));
            (v.len() > 12).then(|| middle(v)).flatten()
        });
        // whatever is neither skin, white nor hair, about where the eyes go
        let near = |a: Rgb, b: Rgb| (a.0 as i32 - b.0 as i32).abs() + (a.1 as i32 - b.1 as i32).abs() + (a.2 as i32 - b.2 as i32).abs();
        let hue = |c: &Rgb| c.0.max(c.1).max(c.2) as i32 - c.0.min(c.1).min(c.2) as i32;
        let hair = self.hair;
        self.eyes = self
            .every(HEAD, &[0], 0.40, 0.76)
            .into_iter()
            .filter(|c| !self.bare(*c) && lum(c) < 2050 && hair.is_none_or(|h| near(h, *c) > 60))
            .max_by_key(|c| hue(c) * 2 + (lum(c) / 24) as i32);
    }
    /// A pixel by where it is on one of the six sides of a limb: across it and down it, 0..1. Nothing, where nothing is drawn.
    pub(super) fn pick(&self, l: Limb, side: super::folk::dye::Side, u: f32, v: f32) -> Option<Rgb> {
        use super::folk::dye::Side as S;
        let n = self.scale as f32;
        let q = match side {
            S::Front => self.at(l, 0, u, v), S::Left => self.at(l, 1, u, v), S::Back => self.at(l, 2, u, v), S::Right => self.at(l, 3, u, v),
            S::Top | S::Bottom => { let x = l.0 + l.4 + if side == S::Bottom { l.2 } else { 0 }; self.get((x as f32 * n + u.clamp(0.0, 0.999) * l.2 as f32 * n) as i32, (l.1 as f32 * n + v.clamp(0.0, 0.999) * l.4 as f32 * n) as i32) }
        };
        (q[3] > 128).then_some(Rgb(q[0], q[1], q[2]))
    }
    /// The colour there is most of on some limbs, from one of their twelve rows to another, before and behind, that is not skin.
    pub(super) fn common(&self, on: &[Limb], from: i32, to: i32) -> Option<Rgb> {
        let mut m: std::collections::BTreeMap<(u8, u8, u8), (u32, [u32; 3])> = Default::default();
        for l in on { for c in self.every(*l, &[0, 2], from as f32 / 12.0, to as f32 / 12.0) {
            if self.bare(c) { continue; }
            let e = m.entry((c.0 >> 4, c.1 >> 4, c.2 >> 4)).or_default();
            e.0 += 1;
            for (a, b) in e.1.iter_mut().zip([c.0, c.1, c.2]) { *a += b as u32; }
        } }
        m.into_values().max_by_key(|e| e.0).map(|(n, s)| Rgb((s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8))
    }
    /// Is there hair painted on its head? (More than half of the crown and of the back of it is not skin.)
    pub(super) fn has_hair(&self) -> bool {
        let v = self.every(HEAD, &[1, 2, 3], 0.0, 0.4);
        !v.is_empty() && v.iter().filter(|c| !self.bare(**c)).count() as f32 > v.len() as f32 * 0.55
    }
    /// And does anything stand off it: a hat, or more hair?
    pub(super) fn has_crown(&self) -> bool {
        self.every(CROWN, &[0, 1, 2, 3], 0.0, 1.0).len() > 14 * (self.scale as usize).pow(2)
    }
    /// Is this pixel bare skin, whatever the light on it? Those are left to the body itself.
    pub(super) fn bare(&self, c: Rgb) -> bool {
        let f = self.flesh;
        let (a, b) = ((f.0 as f32 + f.1 as f32 + f.2 as f32).max(1.0), (c.0 as f32 + c.1 as f32 + c.2 as f32).max(1.0));
        let d = (f.0 as f32 / a - c.0 as f32 / b).abs() + (f.1 as f32 / a - c.1 as f32 / b).abs() + (f.2 as f32 / a - c.2 as f32 / b).abs();
        a > 1.0 && d < 0.034 && (0.60..1.35).contains(&(b / a))
    }

    /// Lay its clothes on the body and its outer layer over them.
    pub fn paint(&self, c: &mut Canvas) {
        for p in [Part::Torso, Part::Arm(1), Part::Arm(-1), Part::Hand(1), Part::Hand(-1), Part::Leg(1), Part::Leg(-1), Part::Foot(1), Part::Foot(-1)] {
            let l = Self::layer(p);
            let (ox, oy) = l.at();
            each(p, |t, x, y| {
                let q = self.on(&t, false);
                let k = Rgb(q[0], q[1], q[2]);
                if q[3] > 128 && !self.bare(k) {
                    c.set(x, y, grain(k, self.id, x, y));
                }
                let q = self.on(&t, true);
                let k = Rgb(q[0], q[1], q[2]);
                // bare skin drawn on the outer layer is not cloth
                let on = q[3] > 128 && !self.bare(k);
                c.put(ox + x, oy + y, if on { grain(k, self.id ^ 7, x, y).a(255) } else { [0; 4] });
            });
        }
        debug_assert!(unwrap(Part::Leg(-1)).y < HAIR.1 as f32);
    }
    /// Where a part's outer layer is kept.
    pub fn layer(p: Part) -> Layer {
        if matches!(p, Part::Leg(_) | Part::Foot(_)) { Layer::Bottom } else { Layer::Top }
    }
    /// Has it anything on that part's outer layer?
    pub fn covers(&self, p: Part) -> bool {
        let mut any = false;
        each(p, |t, _, _| any |= self.on(&t, true)[3] > 128);
        any
    }
}

/// Does this look like anybody's skin at all?
fn human(c: &Rgb) -> bool {
    let (r, g, b) = (c.0 as i32, c.1 as i32, c.2 as i32);
    r > 60 && r > g && g + 12 > b && r - b > 12 && r - b < 130
}
/// Left edge of a face in the unfolded strip: right, front, left, back.
fn strip(l: Limb, face: u8) -> i32 {
    l.0 + match face { 3 => 0, 0 => l.4, 1 => l.4 + l.2, _ => l.4 * 2 + l.2 }
}
/// Flat colour looks like plastic beside everything else that has been painted by hand.
fn grain(c: Rgb, seed: u64, x: i32, y: i32) -> Rgb {
    let n = crate::rng::hash01(seed, &[(x / 2) as i64, (y / 3) as i64]) - 0.5;
    c.shift(n * 0.030, 1.0, 0.0)
}

/// Pixels as one line of text, so a person's file stays a file one can read.
mod packed {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[[u8; 4]], s: S) -> Result<S::Ok, S::Error> {
        // runs of the same colour: count then hex
        let mut o = String::new();
        let mut i = 0;
        while i < v.len() {
            let n = v[i..].iter().take_while(|p| **p == v[i]).count();
            let p = v[i];
            o += &format!("{n}x{:02x}{:02x}{:02x}{:02x} ", p[0], p[1], p[2], p[3]);
            i += n;
        }
        s.serialize_str(o.trim_end())
    }
    pub fn deserialize<'d, D: Deserializer<'d>>(d: D) -> Result<Vec<[u8; 4]>, D::Error> {
        let t = String::deserialize(d)?;
        let mut v = vec![];
        for r in t.split(' ').filter(|r| !r.is_empty()) {
            let bad = || serde::de::Error::custom("a skin has been garbled");
            let (n, h) = r.split_once('x').ok_or_else(bad)?;
            let (n, h) = (n.parse::<usize>().map_err(|_| bad())?, u32::from_str_radix(h, 16).map_err(|_| bad())?);
            if v.len() + n > 512 * 512 {
                return Err(bad());
            }
            v.extend(std::iter::repeat_n(h.to_be_bytes(), n));
        }
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A skin with a red shirt, blue sleeves over bare arms, black shoes, green eyes.
    fn draw(slim: bool, old: bool) -> (usize, usize, Vec<u8>) {
        let (w, h) = (64usize, if old { 32 } else { 64 });
        let mut v = vec![0u8; w * h * 4];
        let mut r = |x: i32, y: i32, a: i32, b: i32, c: u32| {
            for j in y..(y + b).min(h as i32) {
                for i in x..x + a {
                    let k = (j as usize * w + i as usize) * 4;
                    v[k..k + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
                }
            }
        };
        let skin = 0xEBC6AE;
        r(0, 0, 32, 16, 0x7A3C8C); // hair everywhere
        r(8, 11, 8, 5, skin);
        for x in [9, 13] { r(x, 12, 1, 1, 0xFFFFFF); r(x + 1, 12, 1, 1, 0x2E9A44); }
        r(16, 16, 24, 16, 0xC03028); // shirt
        let a = if slim { 3 } else { 4 };
        r(40, 20, 8 + a * 2, 12, skin);
        r(0, 20, 16, 10, 0x303A60);
        r(0, 30, 16, 2, 0x101014);
        if !old {
            r(40, 36, 8 + a * 2, 6, 0x2850C8); // sleeves over
            r(32, 52, 8 + a * 2, 12, skin);
            r(16, 52, 16, 10, 0x303A60);
            r(16, 62, 16, 2, 0x101014);
        }
        (w, h, v)
    }

    #[test]
    fn a_picture_becomes_a_person() {
        for (slim, old) in [(true, false), (false, false), (false, true)] {
            let (w, h, v) = draw(slim, old);
            let g = Guise::new("test", w, h, &v).expect("a skin");
            assert_eq!(g.slim, slim, "old layout {old}");
            let e = g.eyes.expect("eyes");
            assert!(e.1 > e.0 && e.1 > e.2, "green eyes, not {e:?}");
            let q = g.hair.expect("hair");
            assert!(q.2 > q.1 && q.0 > q.1, "violet hair, not {q:?}");
            assert!((0.0..=1.0).contains(&g.tone.expect("skin")));
            // both feet are shod, both arms bare, and only the new layout has sleeves
            let mut c = Canvas::new(256, 256);
            g.paint(&mut c);
            for s in [1, -1] {
                each(Part::Foot(s), |_, x, y| assert!(c.get(x, y)[0] < 40, "shoe {s}"));
                each(Part::Arm(s), |_, x, y| assert_eq!(c.get(x, y)[3], 0, "the arm is left to the body"));
                assert_eq!(g.covers(Part::Arm(s)), s == 1 && !old);
            }
            each(Part::Torso, |_, x, y| assert!(c.get(x, y)[0] > 150));
            // through a file and back
            let t = serde_json::to_string(&g).unwrap();
            assert!(t.len() < 9000, "{} bytes", t.len());
            assert_eq!(serde_json::from_str::<Guise>(&t).unwrap(), g);
        }
        assert!(Guise::new("no", 63, 64, &[]).is_err() && Guise::new("no", 64, 64, &[1, 2, 3]).is_err());
    }
}
