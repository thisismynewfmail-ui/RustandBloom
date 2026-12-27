//! Hair, built the way the reference builds it: a painted cap hugging the skull with
//! chunky overlapping slabs laid over it in locks. Every lock samples one shared
//! strata texture by height, so shading runs continuously from crown to tips.

use super::mesh::*;
use super::paint::{Layer, HAIR, HEAD, HEAD_BOT, HEAD_TOP};
use super::shape::Shape;
use super::skeleton::B;
use super::wardrobe::Form;
use crate::color::Rgb;
use crate::rng::Rng;
use glam::{Mat3, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fringe { Swept, Curtain, Blunt, Wispy, Spiky, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Back { Ponytail, HighTail, Long, Bob, Pixie, Twin, Bun, Braid, Curly, Short, Topknot, Mohawk, Shaved, Bald }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Beard { None, Stubble, Goatee, Full, Long, Moustache }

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
}

impl Default for HairStyle {
    /// The reference look.
    fn default() -> Self {
        HairStyle { fringe: Fringe::Swept, back: Back::Ponytail, len: 0.55, volume: 0.5, part: 1.0, locks: true, ahoge: true, beard: Beard::None, dye: None, seed: 1 }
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
        }
    }
}

pub struct HairKit<'a> {
    pub b: &'a mut Builder,
    pub s: &'a Shape,
    rng: Rng,
    /// texels per head row
    k: f32,
    top: f32,
    span: f32,
}

type Bw<'a> = &'a dyn Fn(Vec3) -> W;

impl<'a> HairKit<'a> {
    pub fn new(b: &'a mut Builder, s: &'a Shape, seed: u64) -> Self {
        let k = s.head_h / 13.0;
        HairKit { b, s, rng: Rng::new(seed ^ 0x4A1), k, top: s.chin + s.head_h, span: 27.0 * k }
    }

    /// Head space: x right, y up from the chin, z back; units are head rows.
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x * self.s.head_w / 13.0, self.s.chin + y * self.k, z * self.s.head_d / 13.0 - 0.35 * self.k)
    }

    fn uv(&mut self, y: f32, w: f32) -> Vec2 {
        let (hx, hy, hw, hh) = HAIR;
        let (ox, oy) = Layer::Bottom.at();
        let v = ((self.top - y) / self.span).clamp(0.0, 0.93) * hh as f32;
        let u = (self.rng.f32() * (hw as f32 - w - 6.0).max(1.0)).floor();
        Vec2::new((ox + hx) as f32 + u + 0.05, (oy + hy) as f32 + v.min(hh as f32 - 8.0))
    }

    /// One slab from `a` (root) to `b` (tip). `out` is the direction its face points.
    #[allow(clippy::too_many_arguments)]
    fn seg(&mut self, a: Vec3, b: Vec3, out: Vec3, w: f32, taper: f32, thick: f32, tint: f32, bw: Bw) {
        let up = (a - b).normalize_or(Vec3::Y);
        let z = -(out - up * out.dot(up)).normalize_or(Vec3::NEG_Z);
        let x = up.cross(z).normalize_or(Vec3::X);
        let rot = Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up)));
        let len = (a - b).length() + 0.55 * self.k;
        let uv = self.uv(a.y.max(b.y), w);
        let c = (255.0 * tint).clamp(0.0, 255.0) as u8;
        self.b.slab((a + b) * 0.5, Vec3::new(w, len, thick), rot, Vec2::new(taper, 0.9), uv, [c, c, c, 255], bw);
    }

    /// A lock: chained slabs along a path, narrowing to the tip.
    #[allow(clippy::too_many_arguments)]
    fn lock(&mut self, pts: &[Vec3], out: Vec3, w0: f32, w1: f32, thick: f32, tint: f32, bw: Bw) {
        let n = pts.len() - 1;
        for i in 0..n {
            let t = i as f32 / n.max(1) as f32;
            let w = w0 + (w1 - w0) * t;
            let shade = tint * (1.0 - 0.05 * ((i % 2) as f32));
            self.seg(pts[i], pts[i + 1], out, w, 0.92, thick * (1.0 - 0.18 * t), shade, bw);
        }
    }
}

fn head(_: Vec3) -> W {
    W::one(B::Head)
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

pub fn build(b: &mut Builder, s: &Shape, h: &HairStyle, curl: f32, hat: Option<Form>) {
    let mut m = HairKit::new(b, s, h.seed);
    let k = m.k;
    let under = hidden(hat);
    let covered = under.is_some();
    if h.back != Back::Bald {
        cap(&mut m, h, under);
    }
    let vol = 0.75 + 0.5 * h.volume;
    // part side: the sweep crosses toward +x when `p` is positive
    let p = if h.part >= 0.0 { 1.0f32 } else { -1.0 };
    let front = Vec3::new(0.0, 0.10, -1.0);

    let crowned = !covered && !matches!(h.back, Back::Shaved | Back::Bald);
    let lift = -under.map_or(0.0, |u| u.0);
    match h.fringe {
        Fringe::Swept => {
            // the big sweep: root at the parting, down past the brow, clear of the cheek
            let pts = [
                m.at(-1.0 * p, 14.6 + lift, -5.4),
                m.at(1.7 * p, 12.2 + lift, -7.7),
                m.at(4.3 * p, 8.9 + lift * 0.4, -8.2),
                m.at(6.4 * p, 5.4, -7.6),
            ];
            m.lock(&pts, front + Vec3::X * 0.18 * p, 4.7 * k * vol, 3.4 * k * vol, 1.5 * k, 1.0, &head);
            // a thinner lock tucked under it
            let pts = [m.at(-0.2 * p, 12.6 + lift, -6.9), m.at(3.0 * p, 9.2f32.min(11.6 + lift), -7.1), m.at(4.9 * p, 6.3, -6.9)];
            m.lock(&pts, front, 2.6 * k, 1.7 * k, 0.9 * k, 0.84, &head);
            // stepped mass at the temple
            let side = Vec3::new(p, 0.0, -0.35);
            for (x, y0, y1, z, w) in [(6.4, 13.4, 9.6, -4.4, 4.4), (7.1, 10.8, 6.6, -4.9, 4.2), (7.5, 7.6, 3.4, -4.6, 3.6)] {
                m.seg(m.at(x * p, (y0 + lift).max(y1 + 0.6).min(y0), z), m.at((x + 0.25) * p, y1.min(13.0 + lift), z - 0.2), side, w * k, 0.92, 1.7 * k * vol, 0.93, &head);
            }
            // the short side of the parting
            let pts = [m.at(-0.9 * p, 14.2 + lift, -5.8), m.at(-3.7 * p, 12.6 + lift, -7.1), m.at(-6.1 * p, 9.9f32.min(11.2 + lift), -7.0)];
            m.lock(&pts, front - Vec3::X * 0.25 * p, 3.9 * k * vol, 3.3 * k, 1.3 * k, 0.97, &head);
            // stray wisps at the hairline
            m.seg(m.at(-0.6 * p, 12.4 + lift, -6.75), m.at(-0.1 * p, 9.9f32.min(11.4 + lift), -6.85), front, 1.1 * k, 0.8, 0.45 * k, 1.05, &head);
        }
        Fringe::Curtain => {
            for q in [1.0f32, -1.0] {
                let pts = [m.at(0.5 * q, 14.5 + lift, -5.6), m.at(3.0 * q, 11.9 + lift, -7.4), m.at(5.3 * q, 8.6f32.min(10.9 + lift), -7.6), m.at(6.7 * q, 5.0, -6.9)];
                m.lock(&pts, front + Vec3::X * 0.2 * q, 4.2 * k * vol, 2.6 * k, 1.35 * k, if q == p { 1.0 } else { 0.94 }, &head);
            }
        }
        Fringe::Blunt => {
            for i in 0..5 {
                let x = -4.9 + 2.45 * i as f32;
                let drop = 7.0 - if i % 2 == 0 { 0.5 } else { 0.0 };
                let pts = [m.at(x * 0.8, 14.0 + lift, -5.9), m.at(x, 11.4 + lift * 0.5, -7.25), m.at(x, drop, -7.35)];
                m.lock(&pts, front, 2.75 * k, 2.5 * k, 1.05 * k, 1.0 - 0.05 * (i % 2) as f32, &head);
            }
        }
        Fringe::Wispy => {
            for i in 0..4 {
                let x = -4.4 + 2.9 * i as f32;
                let pts = [m.at(x * 0.6, 14.1 + lift, -5.6), m.at(x, 11.6 + lift * 0.5, -7.1), m.at(x + 0.9 * p, 8.2 + (i % 2) as f32 * 0.9, -7.2)];
                m.lock(&pts, front, 2.7 * k, 1.5 * k, 0.9 * k, 0.98 - 0.04 * (i % 2) as f32, &head);
            }
        }
        Fringe::Spiky => {
            for i in 0..5 {
                let x = -4.8 + 2.4 * i as f32;
                let y = 13.0 + [0.6, 1.8, 2.4, 1.6, 0.7][i] + lift;
                let pts = [m.at(x * 0.8, 12.4 + lift, -4.8), m.at(x + 0.6 * p, y, -7.0), m.at(x + 1.6 * p, y - 1.6, -8.1)];
                m.lock(&pts, Vec3::new(0.0, 0.8, -0.6), 2.7 * k, 1.5 * k, 1.2 * k, 1.0, &head);
            }
        }
        Fringe::None => {}
    }

    // side locks framing the face, free to sway
    if h.locks && !matches!(h.back, Back::Shaved | Back::Bald | Back::Mohawk) {
        for q in [1.0f32, -1.0] {
            let (a, c) = if q > 0.0 { (B::LockR1, B::LockR2) } else { (B::LockL1, B::LockL2) };
            let y5 = m.at(0.0, 5.0, 0.0).y;
            let sway = move |v: Vec3| {
                let t = ((y5 + 1.5 * k - v.y) / (5.0 * k)).clamp(0.0, 1.0);
                if t < 0.5 { W::mix(B::Head, a, t * 2.0) } else { W::mix(a, c, t * 2.0 - 1.0) }
            };
            let tip = 3.2 - 9.0 * (h.len - 0.55).max(0.0);
            let short = h.fringe == Fringe::Swept && q == p;
            let pts = [m.at(6.0 * q, 11.6 + lift * 0.5, -5.9), m.at(6.75 * q, 7.6, -6.1), m.at(6.7 * q, if short { 4.4 } else { tip }, -5.9)];
            m.lock(&pts, Vec3::new(0.65 * q, 0.0, -1.0), 3.3 * k, 2.8 * k, 1.35 * k * vol, 0.95, &sway);
        }
    }
    back(&mut m, h, curl, crowned, vol);

    if h.ahoge && crowned {
        let sway = |v: Vec3| W::mix(B::Head, B::Ahoge, if v.y > 0.0 { 1.0 } else { 0.0 });
        let r = m.at(-0.5 * p, 13.9, -4.6);
        let t = r + Vec3::new(0.55 * p, 3.6, 0.2) * k;
        m.seg(t, r, front, 1.35 * k, 1.0, 1.0 * k, 0.86, &sway);
        let c = t + Vec3::new(1.55 * p, 0.95, 0.0) * k;
        let d = Vec3::new(0.42, 0.62, 0.0) * k;
        m.seg(c + d, c - d, front, 1.15 * k, 1.0, 0.85 * k, 0.74, &sway);
    }
    beard(&mut m, h);
}

/// Painted shell over the skull. Its texture is cut to a hairline.
fn cap(m: &mut HairKit, h: &HairStyle, under: Option<(f32, f32, bool)>) {
    // under a hat the crown disappears and only the lower shell shows
    let (from, flat) = under.map_or((0.0, false), |u| (u.1, u.2));
    let s = m.s;
    let k = m.k;
    let shaved = matches!(h.back, Back::Shaved | Back::Mohawk);
    let t = if shaved { 0.10 } else { 0.62 + 0.25 * h.volume } * k * if flat { 0.35 } else { 1.0 };
    let uv = Layer::Bottom.uv(HEAD);
    let bw = |_: f32, _: Vec3| W::one(B::Head);
    m.b.loft(&rows(from, 13.0, 1.0), &|r| s.head(r).lifted(r, t), &|_| t, &bw, uv, None);
    let (ox, oy) = Layer::Bottom.at();
    let v = |p: (i32, i32)| Vec2::new((ox + p.0) as f32, (oy + p.1) as f32);
    if under.is_none() {
        m.b.cap(&s.head(0.0).lifted(0.0, t), t, true, W::one(B::Head), v(HEAD_TOP), Vec2::splat(13.0));
    }
    if !shaved {
        // the underside only behind the ears, so it never covers the throat
        let mut low = s.head(12.6);
        low.cz += low.hb * 0.55;
        low.hf *= 0.42;
        low.hb *= 0.45;
        m.b.cap(&low, t * 0.6, false, W::one(B::Head), v(HEAD_BOT), Vec2::splat(13.0));
    }
}

fn back(m: &mut HairKit, h: &HairStyle, curl: f32, crowned: bool, vol: f32) {
    let k = m.k;
    let rear = Vec3::Z;
    // The tail chain hangs from Tail1; each segment blends into the next.
    let chain = |m: &HairKit| {
        let y0 = m.at(0.0, 3.2, 0.0).y;
        move |v: Vec3| -> W {
            let t = ((y0 - v.y) / (3.6 * k)).clamp(0.0, 3.0);
            let i = (t as usize).min(2);
            let bones = [B::Tail1, B::Tail2, B::Tail3, B::Tail4];
            W::mix(bones[i], bones[i + 1], ((t - i as f32) * 1.6 - 0.3).clamp(0.0, 1.0))
        }
    };
    // little flips along the nape, as on the reference
    if matches!(h.back, Back::Ponytail | Back::Bob | Back::Twin | Back::Braid | Back::HighTail | Back::Bun) {
        for (x, w) in [(-4.6f32, 3.8f32), (0.0, 4.4), (4.6, 3.8)] {
            let y = if x == 0.0 { 2.6 } else { 2.1 };
            m.seg(m.at(x, y + 2.4, 6.9), m.at(x * 1.06, y - 0.4, 7.5), rear, w * k, 1.0, 1.4 * k, if x == 0.0 { 1.04 } else { 0.92 }, &head);
        }
    }
    match h.back {
        Back::Ponytail | Back::HighTail => {
            let high = h.back == Back::HighTail;
            let len = 5.0 + 13.0 * h.len;
            let y0 = if high && crowned { 9.5 } else { 2.9 };
            let sway = chain(m);
            // the tie
            let c = m.at(0.0, y0, 7.9);
            m.b.slab(c, Vec3::new(2.5, 1.5, 2.0) * k, Quat::IDENTITY, Vec2::ONE, super::paint::Sw::Black.uv(Layer::Skin), WHITE, &sway);
            let n = 4;
            let pts: Vec<Vec3> = (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    m.at(0.0, y0 - len * t, 8.6 + 1.1 * (t * 3.0).sin() * if high { 1.8 } else { 0.7 })
                })
                .collect();
            for i in 0..n {
                let w = [3.3, 4.2, 3.7, 2.4][i] * vol * k;
                m.seg(pts[i], pts[i + 1], rear, w, if i == n - 1 { 0.72 } else { 0.96 }, [2.2, 2.7, 2.3, 1.6][i] * k, [1.0, 0.96, 0.92, 0.86][i], &sway);
            }
            // a split tip, longer on one side
            let e = pts[n];
            m.seg(e + Vec3::new(0.8 * k, 1.2 * k, 0.0), e + Vec3::new(1.0 * k, -1.8 * k, 0.1), rear, 1.5 * k * vol, 0.7, 1.2 * k, 0.84, &sway);
        }
        Back::Long | Back::Curly => {
            let len = 3.0 + 17.0 * h.len;
            let sway = chain(m);
            let n = 5;
            for (col, x) in [-5.0f32, -2.5, 0.0, 2.5, 5.0].into_iter().enumerate() {
                let wob = |i: usize| if h.back == Back::Curly || curl > 0.6 { if (i + col) % 2 == 0 { 0.9 } else { -0.9 } } else { 0.0 };
                let end = len * (1.0 - 0.06 * (x / 2.5).abs()) + if col % 2 == 0 { 0.0 } else { 0.9 };
                let pts: Vec<Vec3> = (0..=n)
                    .map(|i| {
                        let t = i as f32 / n as f32;
                        m.at(x * (1.0 + 0.10 * t) + wob(i) * 0.6, 6.5 - end * t, 7.1 + 0.5 * (t * 3.1).sin() + wob(i).abs() * 0.5)
                    })
                    .collect();
                let w = if h.back == Back::Curly { 3.3 } else { 2.85 };
                m.lock(&pts, rear, w * k * vol.max(0.9), (w - 0.7) * k, 1.5 * k * vol, if col % 2 == 0 { 0.97 } else { 0.90 }, &sway);
            }
            if h.back == Back::Curly && crowned {
                for i in 0..14 {
                    let a = i as f32 / 14.0 * std::f32::consts::TAU;
                    let y = 12.5 - (i % 3) as f32 * 2.1;
                    if a.cos() > 0.25 && y < 11.0 {
                        continue; // keep the face clear
                    }
                    let c = m.at(a.sin() * 7.1, y, -a.cos() * 7.1);
                    let d = Vec3::new(a.sin(), 0.35, -a.cos());
                    m.seg(c + Vec3::Y * 1.7 * k, c - Vec3::Y * 1.7 * k, d, 3.6 * k, 1.0, 2.4 * k * vol, 0.92 + 0.08 * (i % 2) as f32, &head);
                }
            }
        }
        Back::Bob => {
            for q in [1.0f32, -1.0] {
                for (z, y1) in [(-2.4f32, 1.4f32), (1.2, 1.0), (4.6, 1.2)] {
                    m.seg(m.at(6.7 * q, 8.5, z), m.at(7.3 * q, y1, z), Vec3::X * q, 3.7 * k, 1.0, 1.5 * k * vol, if z == 1.2 { 0.98 } else { 0.92 }, &head);
                }
            }
        }
        Back::Twin => {
            let len = 5.0 + 13.0 * h.len;
            for q in [1.0f32, -1.0] {
                let (a, c) = if q > 0.0 { (B::LockR1, B::LockR2) } else { (B::LockL1, B::LockL2) };
                let y = m.at(0.0, 5.0, 0.0).y;
                let sway = move |v: Vec3| W::mix(a, c, ((y - v.y) / (6.0 * k)).clamp(0.0, 1.0));
                let c0 = m.at(7.4 * q, 9.2, 3.2);
                m.b.slab(c0, Vec3::new(1.6, 1.8, 1.8) * k, Quat::IDENTITY, Vec2::ONE, super::paint::Sw::Black.uv(Layer::Skin), WHITE, &sway);
                let pts: Vec<Vec3> = (0..=4).map(|i| { let t = i as f32 / 4.0; m.at((8.6 + 1.2 * (t * 3.1).sin()) * q, 9.6 - len * t, 3.4) }).collect();
                m.lock(&pts, Vec3::new(q, 0.0, 0.2), 3.6 * k * vol, 2.0 * k, 2.4 * k, 0.96, &sway);
            }
        }
        Back::Bun | Back::Topknot => {
            let (y, z) = if h.back == Back::Topknot { (14.6, 1.8) } else { (8.6, 8.2) };
            if crowned || h.back == Back::Bun {
                let c = m.at(0.0, y, z);
                for (i, r) in [0.0f32, 0.5, 1.0].into_iter().enumerate() {
                    let rot = Quat::from_rotation_z(r) * Quat::from_rotation_y(r * 0.6);
                    let uv = m.uv(c.y + 2.0 * k, 5.0);
                    m.b.slab(c, Vec3::new(4.4, 4.0, 3.6) * k * vol * (1.0 - 0.08 * i as f32), rot, Vec2::ONE, uv, [255 - i as u8 * 14; 4].map(|v| v), &head);
                }
            }
        }
        Back::Braid => {
            let sway = chain(m);
            let n = 4 + (h.len * 5.0) as usize;
            for i in 0..n {
                let t = i as f32 / n as f32;
                let c = m.at(if i % 2 == 0 { 0.35 } else { -0.35 }, 2.6 - 2.1 * i as f32, 8.5);
                let rot = Quat::from_rotation_z(if i % 2 == 0 { 0.42 } else { -0.42 });
                let uv = m.uv(c.y, 4.0);
                m.b.slab(c, Vec3::new(3.3 - 1.2 * t, 2.7, 2.2 - 0.6 * t) * k, rot, Vec2::new(0.82, 0.9), uv, [if i % 2 == 0 { 255 } else { 232 }; 4], &sway);
            }
        }
        Back::Pixie | Back::Short => {
            for (x, z, d) in [(-6.7f32, 1.5f32, Vec3::NEG_X), (6.7, 1.5, Vec3::X), (-3.2, 6.9, Vec3::Z), (3.2, 6.9, Vec3::Z)] {
                m.seg(m.at(x, 9.5, z), m.at(x * 1.03, 4.6, z * 1.03), d, 4.6 * k, 0.9, 1.1 * k * vol, 0.95, &head);
            }
        }
        Back::Mohawk => {
            for i in 0..5 {
                let z = -5.6 + 2.9 * i as f32;
                let hgt = [3.0, 4.4, 5.0, 4.2, 2.8][i] * (0.7 + 0.6 * h.volume);
                m.seg(m.at(0.0, 13.2 + hgt, z + 0.7), m.at(0.0, 12.6, z), Vec3::X, 3.2 * k, 1.0, 1.8 * k, if i % 2 == 0 { 1.0 } else { 0.92 }, &head);
            }
        }
        Back::Shaved | Back::Bald => {}
    }
}

fn beard(m: &mut HairKit, h: &HairStyle) {
    let k = m.k;
    let front = Vec3::new(0.0, 0.0, -1.0);
    let stache = |m: &mut HairKit| {
        for q in [1.0f32, -1.0] {
            m.seg(m.at(0.4 * q, 2.6, -6.9), m.at(2.9 * q, 1.7, -6.8), front, 0.9 * k, 0.7, 0.8 * k, 0.9, &head);
        }
    };
    match h.beard {
        Beard::None | Beard::Stubble => {}
        Beard::Moustache => stache(m),
        Beard::Goatee => {
            m.seg(m.at(0.0, 0.7, -6.7), m.at(0.0, -1.9, -6.5), front, 3.0 * k, 0.7, 1.2 * k, 0.9, &head);
        }
        Beard::Full | Beard::Long => {
            stache(m);
            let d = if h.beard == Beard::Long { 6.0 } else { 2.0 };
            for (x, w) in [(-4.2f32, 3.4f32), (0.0, 5.0), (4.2, 3.4)] {
                let e = if x == 0.0 { d } else { d * 0.55 };
                m.seg(m.at(x, 1.5, -6.6), m.at(x * 0.9, -e, -6.2), front, w * k, 0.75, 1.5 * k, if x == 0.0 { 0.95 } else { 0.86 }, &head);
            }
            for q in [1.0f32, -1.0] {
                m.seg(m.at(6.4 * q, 5.0, -4.6), m.at(6.0 * q, 0.2, -4.9), Vec3::X * q, 2.6 * k, 0.9, 0.9 * k, 0.86, &head);
            }
        }
    }
}
