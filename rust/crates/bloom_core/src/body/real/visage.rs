//! A face in this mode: what it is made of, for whoever draws it (`person_real_face.gdshader`).
//!
//! Nothing of it is painted beforehand but what lies on the skin for good: freckles, a mole, a beard's shadow, a scar, whatever somebody has painted on themselves ([`marks`]). Eyes, lids, brows,
//! nose and mouth are lines that are worked out dot by dot, out of numbers that stand still ([`Drawn`]: these come out of the genes) and numbers that do not ([`moves`]: those are a
//! `FaceState`, the same that a face of blocks is painted from). Whatever anybody feels is therefore felt in the same words in both.

use super::frame::Frame;
use crate::body::build::{Mark, PersonLook};
use crate::body::face::{FaceLook, FaceState, Glint};
use crate::body::folk::measure::lerp;
use crate::body::folk::mien::{Features, Shadow};
use crate::color::{Canvas, Rgb};
use bloom_sculpt::math::{ease, hash, rough};
use bloom_sculpt::paint::{blend, lum, tone, Hue};
use bloom_sculpt::skin::Flesh;
use glam::Vec3;

pub fn hue(c: Rgb) -> Hue {
    Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32) / 255.0
}
pub fn rgb(c: Hue) -> [u8; 3] {
    (c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0 + Vec3::splat(0.5)).to_array().map(|v| v as u8)
}

/// Skin, from the lightest to the deepest there is, as it is drawn here: clearer than in blocks, where a good deal of it is shade.
pub fn skin(t: f32) -> Hue {
    const AT: [(f32, u32); 3] = [(0.0, 0xFFF0E7), (0.45, 0xFBE3D6), (1.0, 0xEDC6B0)];
    let t = t.clamp(0.0, 1.0);
    let i = (t > AT[1].0) as usize;
    let (a, b) = (AT[i], AT[i + 1]);
    hue(Rgb::hex(a.1)).lerp(hue(Rgb::hex(b.1)), (t - a.0) / (b.0 - a.0))
}

/// What of a face stands still: numbers by the name the shader has for them. Colours are four of them, 0..1.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub colours: Vec<(&'static str, [f32; 4])>,
    pub lines: Vec<(&'static str, [f32; 4])>,
    /// what lies on it, [`WIDE`] centimetres of it each way from between the eyes; nothing, if nothing does
    pub marks: Option<Canvas>,
}
/// How far what lies on a face reaches, centimetres to each side, and how many dots that are.
const WIDE: f32 = 10.0;
const DOTS: i32 = 256;

/// A face, out of whoever has it.
pub fn drawn(p: &PersonLook, f: &Frame, look: &FaceLook, flesh: &Flesh) -> Drawn {
    let (g, m) = (&p.pheno, &f.m);
    let q = Features::of(g, m);
    let z = |v: f32| (v * 0.62).clamp(-1.3, 1.3);
    let (size, round, kid, mk) = (z((g.eye_w + g.eye_h) * 0.5), z(g.eye_w - g.eye_h) * 0.5, q.kid, look.liner);
    // as a woman has it, or a child; and as a man does. (Lashes come to a girl as she grows up, and to nobody else)
    let of = |hers: f32, his: f32| lerp(his, hers, q.soft);
    let lash = lerp(0.74, 0.95, q.fem.max((1.0 - q.soft) * 0.3)) + z(g.lash) * 0.10 + mk * 0.10 - kid * 0.12;
    let eye_a = [4.02 + z(g.eye_gap) * 0.20 - (1.0 - q.soft) * 0.12 - kid * 0.06, of(2.20, 2.04) + size * 0.12 + round * 0.08, of(1.46, 1.06) + size * 0.13 - round * 0.10 + kid * 0.14, of(1.26, 1.00) + size * 0.08 - round * 0.06 + kid * 0.08];
    let eye_b = [(of(0.15, 0.10) + z(g.eye_tilt) * 0.18).clamp(-0.22, 0.50), of(1.50, 1.32) + size * 0.07 + kid * 0.12, of(1.78, 1.46) + size * 0.10 + kid * 0.12, lash];
    let eye_c = [((0.10 + 0.42 * q.fem) + z(g.lash) * 0.14 * q.fem + mk * 0.16).clamp(0.04, 0.95), of(0.80, 0.62), 0.7 * q.fem, (mk - 0.45).max(0.0)];
    let brow_a = [of(3.10, 2.46) + kid * 0.10, (of(0.20, 0.33) + z(g.brow) * 0.05).max(0.11), of(0.40, 0.26) + z(g.brow_arch) * 0.14, of(3.9, 4.4)];
    let mouth_a = [of(-5.52, -5.86) + kid * 0.50, of(1.08, 1.36) + z(g.more.mouth) * 0.12 - kid * 0.10, (of(0.35, 0.16) + z(g.lip) * 0.24 + mk * 0.10).clamp(0.0, 1.0), 1.0 - q.soft];
    let nose_a = [of(-3.12, -3.42) - z(g.nose) * 0.24 + kid * 0.34, (of(0.42, 0.70) + z(g.nose) * 0.10).clamp(0.2, 1.0), m.old, kid];
    let hair = hue(look.hair);
    // (a brow is a little darker than the hair over it, and lashes are darker still and keep something of it)
    let brow = tone(hair, if lum(hair) > 0.6 { -0.42 } else { -0.22 });
    let lashes = blend(hue(Rgb::hex(0x2E1A16)), tone(hair, -0.66), 0.22);
    let c = |h: Hue, a: f32| [h.x, h.y, h.z, a];
    let lip = look.lipstick.map_or([0.86, 0.47, 0.45, of(0.35, 0.14)], |l| c(hue(l), 0.78));
    let shade = look.shadow.map_or([0.80, 0.42, 0.40, 0.18 * q.soft], |l| c(hue(l), 0.50));
    Drawn {
        colours: vec![("skin", c(flesh.base, 1.0)), ("deep", c(flesh.deep, 1.0)), ("rose", c(flesh.rose, 1.0)), ("line", c(flesh.line, 1.0)), ("lash", c(lashes, 1.0)), ("hair", c(brow, 1.0)), ("iris_r", c(iris(look.iris[0]), 1.0)), ("iris_l", c(iris(look.iris[1]), 1.0)), ("lip", lip), ("shadow", shade)],
        lines: vec![("eye_a", eye_a), ("eye_b", eye_b), ("eye_c", eye_c), ("brow_a", brow_a), ("mouth_a", mouth_a), ("nose_a", nose_a)],
        marks: marks(p, f, look, flesh, &q),
    }
}
/// An iris that is to be seen from across a room has more colour in it than one in a passport.
fn iris(c: Rgb) -> Hue {
    let h = hue(c);
    let l = lum(h);
    (Vec3::splat(l) + (h - Vec3::splat(l)) * 1.22).clamp(Vec3::ZERO, Vec3::ONE)
}

/// What goes on in a face just now, as the shader wants to be told of it: pairs are their right, their left.
pub fn moves(look: &FaceLook, st: &FaceState) -> [(&'static str, [f32; 4]); 9] {
    // (hearts are for people who are grown up. A child that is fond of somebody is glad, and shows it like that)
    let (glint, blush) = if look.age < 18.0 && st.glint == Glint::Heart { (Glint::Normal, st.blush.min(0.45)) } else { (st.glint, st.blush) };
    let two = |a: [f32; 2], b: [f32; 2]| [a[0], a[1], b[0], b[1]];
    [
        ("gaze", [st.gaze[0][0], st.gaze[0][1], st.gaze[1][0], st.gaze[1][1]]), ("lids", two(st.lid, st.squint)), ("brows", two(st.brow, st.furrow)), ("lips", [st.smile, st.open, st.wide, st.teeth]), ("more", [st.smirk, st.jaw, st.pupil[0], st.pupil[1]]),
        ("blood", [blush, st.pallor, st.cyanosis, st.jaundice]), ("signs", [st.tired, st.tears, st.sweat, st.clock]), ("harm", two(st.bruise, st.ruined)),
        ("runs", [st.nosebleed, st.mouth_blood, match glint { Glint::Normal => 0.0, Glint::Heart => 1.0, Glint::Swirl => 2.0, Glint::None => 3.0 }, st.dirt]),
    ]
}

/// A picture that is only laid over something: every dot has a colour, and how much of it there is.
pub struct Film { pub c: Canvas }
impl Film {
    /// Lay something over a place and everything round it: told how far from it a dot is (centimetres, their right and up), which colour and how much.
    pub fn lay(&mut self, at: [f32; 2], r: f32, f: &dyn Fn(f32, f32) -> Option<(Hue, f32)>) {
        let to = |v: f32| (v + WIDE) / (2.0 * WIDE) * DOTS as f32;
        let (x0, x1, y0, y1) = (to(at[0] - r) as i32 - 1, to(at[0] + r) as i32 + 1, to(-at[1] - r) as i32 - 1, to(-at[1] + r) as i32 + 1);
        for y in y0.max(0)..=y1.min(DOTS - 1) {
            for x in x0.max(0)..=x1.min(DOTS - 1) {
                let cm = |v: i32| (v as f32 + 0.5) / DOTS as f32 * 2.0 * WIDE - WIDE;
                let Some((h, a)) = f(cm(x) - at[0], -cm(y) - at[1]) else { continue };
                if a <= 0.004 { continue; }
                let was = self.c.get(x, y);
                let b = was[3] as f32 / 255.0;
                // (one film over the other)
                let all = a + b * (1.0 - a);
                let old = Vec3::new(was[0] as f32, was[1] as f32, was[2] as f32) / 255.0;
                let [r, g, b_] = rgb((h * a + old * b * (1.0 - a)) / all.max(1e-4));
                self.c.put(x, y, [r, g, b_, (all * 255.0 + 0.5) as u8]);
            }
        }
    }
}

/// What lies on the skin of a face for good.
fn marks(p: &PersonLook, f: &Frame, look: &FaceLook, flesh: &Flesh, q: &Features) -> Option<Canvas> {
    let mut film = Film { c: Canvas::new(DOTS, DOTS) };
    let n = (p.seed % 9973) as i32;
    let r = |i: i32, k: i32| hash(i, k, n);
    if look.freckle > 0.15 {
        let c = blend(flesh.rose, hue(Rgb::hex(0xA65E36)), 0.55);
        for i in 0..(14.0 + look.freckle * 52.0) as i32 {
            // (most over the nose and high on the cheeks, no two alike)
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = s * (r(i, 1).powf(0.8) * 6.2 + 0.2);
            let y = -1.9 - 1.7 * r(i, 2) + 0.05 * x.abs();
            let (w, a) = (0.06 + 0.07 * r(i, 3), 0.30 + 0.34 * r(i, 4));
            film.lay([x, y], 0.3, &|u, v| Some((c, a * (1.0 - ease(w, w + 0.06, u.hypot(v))))));
        }
    }
    if let Some((x, _)) = look.mole {
        // (under an eye, or beside the mouth)
        let (s, low) = (if x % 2 == 0 { 1.0 } else { -1.0 }, x % 3 == 0);
        let at = if low { [s * 1.95, -6.5] } else { [s * 5.5, -2.05] };
        film.lay(at, 0.4, &|u, v| Some((hue(Rgb::hex(0x3E2420)), 0.92 * (1.0 - ease(0.11, 0.17, u.hypot(v))))));
    }
    if look.stubble > 0.02 && look.age >= 16.0 {
        // the shadow of a beard, along the jaw, round the mouth and over it
        let c = blend(tone(hue(look.hair), -0.35), hue(Rgb::hex(0x54504E)), 0.35);
        let (mouth, much) = (-5.86, look.stubble);
        let shade = p.hair.beard;
        let _ = shade;
        film.lay([0.0, -5.0], 9.5, &|x, y| {
            let y = y - 5.0;
            let ax = x.abs();
            // (up before the ear at the sides, and under the cheek)
            let line = lerp(-4.4, -1.6, ease(4.4, 7.4, ax)) - 0.9 * ease(2.6, 0.4, ax) * ease(1.0, 3.0, ax);
            let jaw = ease(line + 0.5, line - 1.0, y) * ease(1.7, 2.9, ax.max((mouth - 0.55 - y) * 3.0));
            let lip = ease(3.0, 2.2, ax) * ease(mouth + 0.42, mouth + 0.62, y) * ease(mouth + 1.75, mouth + 1.35, y) * ease(0.10, 0.35, ax);
            let chin = ease(2.4, 1.2, ax) * ease(mouth - 1.05, mouth - 1.45, y);
            let d = jaw.max(lip).max(chin);
            let fine = 0.55 + 0.75 * (rough(x * 7.0, y * 7.0, 5) - 0.3);
            Some((c, d * much * 0.40 * fine.clamp(0.2, 1.2)))
        });
    }
    let _ = (f, q, Shadow::None);
    for m in &look.marks { scar(&mut film, m, flesh); }
    super::signs::paint(&mut film, p);
    film.c.px.iter().any(|q| q[3] > 0).then_some(film.c)
}
/// Something that has been done to the front of a head, where it is: the old layout counts thirteen rows down from the crown, and the eyes were in the middle of it.
fn scar(film: &mut Film, m: &Mark, flesh: &Flesh) {
    use crate::body::paint::{unwrap, Part};
    const ROWS: [(f32, f32); 7] = [(0.0, 13.0), (4.0, 7.0), (6.6, 2.8), (8.5, 0.1), (10.0, -2.9), (11.5, -5.5), (13.0, -8.4)];
    let u = unwrap(Part::Head);
    let x = (m.x as f32 + 0.5) / u.front;
    if !(0.0..=1.0).contains(&x) { return; }
    let y = m.y as f32 + 0.5;
    let i = ROWS.windows(2).position(|w| y <= w[1].0).unwrap_or(ROWS.len() - 2);
    let (a, b) = (ROWS[i], ROWS[i + 1]);
    let at = [(0.5 - x) * 14.5, a.1 + (b.1 - a.1) * (y - a.0) / (b.0 - a.0)];
    let size = 0.85 * m.size.max(0.5);
    film.lay(at, size * 3.2 + 1.0, &|u, v| super::harm::stain(m, u / size, v / size, flesh));
}
