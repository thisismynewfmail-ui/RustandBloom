//! What one stands in, stands at, and is laid down in: a frame, a post, and three beds in a row.
//!
//! All of them look after people. The **frame** is made of the jaws of a whale, and one stands in it as one stood in a door once, with one's heels to the
//! wall. For that is what it is as well: somebody has screwed one side of a door to it, out of some house, with pencil marks on it, six of them, and a
//! name to each; that was a child. Above the child it has gone on by itself. There are a great many marks there, and they are all at the same height. It
//! knocks on people, and listens to them, and looks into their mouth. Then it tears off a strip of paper and reads what it has written, from the top to
//! the bottom; and then it raises its head, and looks at them, for quite some time. There is a jar of sweets for whoever has been brave.
//!
//! The **post** is where they stand at night. It is a lamp, with a shade, and a fringe to that, and it bends over them. It puts its arms round them from
//! behind. It has a cord, and that finds the place by itself. When they have had enough it pats them on the back until something comes up. Of the two
//! things that it can do the one is to feed them, and the other is to let them go, and it is much better at the first. When there is nobody there it
//! rocks its arms.
//!
//! In the **waking frame** there are three heads, and over each of them a bonnet, on a neck as long as a goose's. It sits on them. Whoever is asleep in
//! there has a ring of light over their head, as people have in churches. When they are woken it is let down, past the brow, past the eyes, and when it
//! has got as far as the neck they are awake, and it is a collar.
//!
//! None of these hurts. One gets used to it. That may be what there is to be afraid of: that one would go there oneself, in the end, and stand under the
//! lamp.

use super::shapes::{Skin, OILED};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// What it is done in where it can be seen: over the same bones.
#[derive(Clone, Copy)]
struct Coat {
    k: Skin,
    shell: &'static str,
    white: Rgb,
    trim: &'static str,
    gilt: Rgb,
    /// whatever is padded
    hide: Rgb,
    lamp: Rgb,
    neon: Rgb,
}
impl Coat {
    fn of(s: &Look) -> Coat {
        let k = Skin::of(s);
        let (shell, white, trim, gilt) = match (s.tier, k.kuro) {
            (0, _) => ("rust_plate", W, "rust_heavy", W),
            (1, false) => ("plastic", s.one(710, &[hx(0x8E9C88), hx(0xAAA28A), hx(0x8797A2)]), "steel_dark", W),
            (2, false) => ("ceramic", s.one(710, &[hx(0xBFD0BE), hx(0xDAD2B8), hx(0xB4C4CE)]), "brass", OILED),
            (3, false) => ("ceramic", hx(0xF2EEE2), "brass", hx(0xE8DCC8)),
            (_, false) => ("ceramic", W, "gold", hx(0xE8DCC8)),
            (1, true) => ("steel_dark", W, "brushed", OILED),
            (2 | 3, true) => ("cladding_black", W, "brushed", W),
            (_, true) => ("cladding_black", W, "gold", hx(0xE0D0B8)),
        };
        Coat { k, shell, white, trim, gilt, hide: if k.kuro { hx(0x6E6880) } else { [hx(0xB89A80), hx(0xA89C90), hx(0xD89A80), hx(0xD88878), hx(0xD87C74)][s.tier.min(4) as usize] }, lamp: if k.kuro { hx(0xC8F0FF) } else { hx(0xFFEFD0) }, neon: s.one(711, &[hx(0x40F0F8), hx(0xA878FF), hx(0xFF5CA8)]) }
    }
}
/// Something flat and round, that looks `out`, with the middle of a picture in the middle of it.
fn disc(m: &mut M, o: Vec3, out: Vec3, r: f32, n: usize, t: &str, c: Rgb, big: f32) {
    let w = out.normalize_or(Vec3::NEG_Z);
    let up = (Vec3::Y - w * w.y).normalize_or(Vec3::NEG_Z);
    let x = up.cross(w);
    let at = |k: usize| { let (s, c) = ((k % n) as f32 / n as f32 * TAU).sin_cos(); o + (x * c + up * s) * r };
    let from = m.q.len();
    m.faces(o, Vec3::splat(r * 0.7), Quat::IDENTITY, t, c, (0..n).step_by(2).map(|k| ([o, at(k), at(k + 1), at(k + 2)], 0.0)));
    for q in &mut m.q[from..] {
        if q.n.dot(w) < 0.0 {
            q.p.reverse();
            q.n = -q.n;
        }
        q.uv = q.p.map(|v| Vec2::new(0.5 - (v - o).dot(x) / r * big, 0.5 - (v - o).dot(up) / r * big));
    }
}
/// A tube with light in it, of one colour from end to end.
fn neon(m: &mut M, a: [f32; 3], b: [f32; 3], w: f32, c: Rgb) {
    let from = m.q.len();
    m.glow = true;
    m.bar(a, b, w, "lamp_white", c);
    m.glow = false;
    for q in &mut m.q[from..] {
        q.uv = [Vec2::splat(0.5); 4];
    }
}
/// A row of bones along whatever line `f` says, 0..1: thick where the one sits on the next, thin in the middle, and there a spike to each that looks `out`.
fn chine(m: &mut M, n: usize, big: f32, t: &str, c: Rgb, f: impl Fn(f32) -> Vec3, out: impl Fn(f32) -> Vec3) {
    let pts: Vec<[f32; 3]> = (0..=2 * n).map(|i| f(i as f32 / (2 * n) as f32).into()).collect();
    let r: Vec<f32> = (0..=2 * n).map(|i| big * if i % 2 == 0 { 1.12 } else { 0.72 }).collect();
    m.horn(&pts, &r, 4, t, c);
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let (o, w, d) = (f(k), out(k).normalize_or(Vec3::Y), (f(k + 0.01) - f(k - 0.01)).normalize_or(Vec3::X));
        let s = big * (0.92 + 0.12 * (i as f32 * 2.4).sin());
        m.taper((o + w * s * 0.5).into(), (o + w * s * 2.0 + d * s * 0.4).into(), [s * 0.8, s * 1.0], [s * 0.3, s * 0.34], 0.0, t, c.scale(0.9));
    }
}

/// A hand: where the wrist of it is, which way the fingers point and the palm looks, and how far it is shut. (As they are drawn, all of them, the fingers
/// point down and the palm looks to the front.)
#[derive(Clone, Copy)]
struct Tip {
    at: Vec3,
    turn: Quat,
    shut: f32,
}
impl Tip {
    fn of(at: Vec3, fingers: Vec3, palm: Vec3, shut: f32) -> Tip {
        Tip { at, turn: both(Vec3::NEG_Y, Vec3::NEG_Z, fingers, palm), shut }
    }
    fn to(self, o: Tip, k: f32) -> Tip {
        Tip { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), shut: self.shut + (o.shut - self.shut) * k }
    }
    /// The same, but not straight there: over there by `out` in the middle.
    fn by(self, o: Tip, k: f32, out: Vec3) -> Tip {
        let t = self.to(o, k);
        Tip { at: t.at + out * hump(k), ..t }
    }
    /// The same, for a hand that comes to lie the other way up: by way of `mid`, or it would turn now to one side and now to the other.
    fn past(self, mid: Quat, o: Tip, k: f32, out: Vec3) -> Tip {
        let turn = self.turn.slerp(mid, k).slerp(mid.slerp(o.turn, k), k).normalize();
        Tip { turn, ..self.by(o, k, out) }
    }
}
/// Its hand goes there; and an arm that is too short for that comes to the end of itself gently, or the elbow would snap straight.
fn stretch(j: &mut Joints, arm: [u8; 3], drawn: [Vec3; 3], to: Vec3, elbow: Vec3) {
    const SOFT: f32 = 1.6;
    let (from, long) = (j.pivot(arm[0]), (drawn[1] - drawn[0]).length() + (drawn[2] - drawn[1]).length() - 0.05);
    let d = to - from;
    let over = d.length() - long + SOFT;
    let to = if over > 0.0 { from + d.normalize_or(Vec3::NEG_Y) * (long - SOFT * (-over / SOFT).exp()) } else { to };
    j.reach(arm, to, elbow);
}
/// Its own clock goes at less than half its pace when it has nothing to do. That is no pace to breathe at.
fn lively(c: &Cue) -> Cue {
    Cue { t: c.t * if c.is(IDLE) { 2.4 } else { 1.0 }, ..*c }
}

// ================================================================================================ the frame

/// The frame. One stands in it as one stood in a door once, with one's heels to the wall.
mod jaws {
    use super::*;

    // ---- the joints: what they stand on; the hoop that goes up and down, and the other in it that goes round, with a hammer, an ear and a finger; two arms, each with fingers that
    // shut; the lamp on its own; and what there is besides
    pub(super) const PLATE: u8 = 1;
    pub(super) const HOOP: u8 = 2;
    pub(super) const INNER: u8 = 3;
    pub(super) const HAMMER: [u8; 2] = [4, 5];
    pub(super) const EAR: [u8; 2] = [6, 7];
    pub(super) const FINGER: [u8; 2] = [8, 9];
    pub(super) const ARM: [[u8; 3]; 2] = [[10, 11, 12], [13, 14, 15]];
    pub(super) const GRIP: [u8; 2] = [16, 17];
    pub(super) const LAMP: [u8; 3] = [18, 19, 20];
    pub(super) const ROD: u8 = 21;
    pub(super) const PENCIL: u8 = 22;
    pub(super) const STRIP: u8 = 23;
    pub(super) const CURL: u8 = 24;
    pub(super) const SLIP: u8 = 25;
    pub(super) const BEATER: u8 = 26;
    pub(super) const SKIN: u8 = 27;
    pub(super) const NEEDLE: u8 = 28;
    pub(super) const MARK: u8 = 29;
    pub(super) const SWEET: u8 = 30;

    /// Where the soles go.
    pub(super) const FEET: Vec3 = Vec3::new(0.0, 3.0, 0.0);
    /// The hoop as it is drawn, and as it rests: round their ankles, like something they have let fall.
    pub(super) const LOW: f32 = 8.0;
    pub(super) const WIDE: f32 = 16.0;
    /// The arms: shoulder, elbow and wrist of the one to their right. (Both lengths of an arm are the same, or it would turn over.)
    pub(super) const RIGHT: [Vec3; 3] = [Vec3::new(21.4, 64.0, 8.6), Vec3::new(22.5763, 50.742, 15.9404), Vec3::new(20.0, 36.6, 11.0)];
    /// The lamp: where it comes out of the bone, the joint, and the head of it.
    pub(super) const STALK: [Vec3; 3] = [Vec3::new(-6.5, 85.6, 0.2), Vec3::new(-19.4447, 82.1653, -8.5543), Vec3::new(-8.0, 72.4, -14.0)];
    /// The drum at the top; the slit the paper comes out of; the jar; the jamb with the marks on it.
    pub(super) const DRUM: Vec3 = Vec3::new(0.0, 82.0, -3.4);
    pub(super) const SLIT: Vec3 = Vec3::new(23.4, 47.6, -12.4);
    pub(super) const JAR: Vec3 = Vec3::new(21.6, 57.4, -8.4);
    pub(super) const JAMB: Vec3 = Vec3::new(-23.2, 3.0, -10.4);

    /// The left one is the right one seen in a glass.
    fn arm(i: usize) -> [Vec3; 3] {
        RIGHT.map(|p| if i == 0 { p } else { p * Vec3::new(-1.0, 1.0, 1.0) })
    }
    fn way(a: f32) -> Vec3 {
        Quat::from_rotation_y(a.to_radians()) * Vec3::NEG_Z
    }

    pub fn diagnostic_frame(m: &mut M, s: &Look, f: f32) {
        let c = Coat::of(s);
        let on = f > 0.2;
        bones(m, &c, on);
        jamb(m, s, &c);
        prints(m, s, &c, on);
        hoop(m, &c, on);
        for i in 0..2 {
            hand(m, &c, i);
        }
        lamp(m, &c, on);
    }

    /// The jaws of something that lived on small things, stood on end: they meet over whoever stands between them. And a spine at the back, that one is measured against.
    fn bones(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        // ---- a plate that is a scale, and two soles on it, worn into the rubber by everybody
        m.taper([0.0, 0.0, 1.0], [0.0, 2.2, 1.0], [54.0, 36.0], [47.0, 32.0], 0.0, k.joint, W);
        for q in LR {
            m.taper([q * 20.4, 0.4, -4.0], [q * 20.0, 2.9, -4.0], [12.0, 24.0], [8.6, 21.0], 0.0, c.shell, c.white);
        }
        m.joint(PLATE, [0.0, 2.0, 0.0], |m| {
            m.round([0.0, 1.9, 0.0], [0.0, 3.0, 0.0], 12.8, 12.4, 14, "tread_plate", hx(0xB0B0AC));
            for q in LR {
                m.b(q * 3.3, 3.0, -0.8, 3.6, 0.16, 8.0, "rubber");
            }
            // (and something to put one's heels to)
            m.b(0.0, 3.0, 4.6, 11.0, 0.9, 0.8, c.trim);
        });
        // ---- the jaws
        for q in LR {
            m.horn(&[[q * 21.6, 1.6, 9.6], [q * 24.0, 9.0, 9.4], [q * 25.6, 28.0, 8.2], [q * 25.4, 48.0, 6.4], [q * 23.4, 65.0, 4.2], [q * 16.6, 78.0, 2.2], [q * 7.0, 86.0, 1.0], [q * -1.6, 87.6, 0.6]], &[4.8, 3.6, 2.9, 2.6, 2.9, 2.6, 2.0, 1.0], 6, k.bone, k.tint);
            // (it had no teeth. It had this, to comb the sea with)
            for i in 0..10 {
                let t = i as f32 / 9.0;
                let (x, y) = (q * (20.6 - 13.4 * t), 71.0 + 11.6 * (t * PI * 0.5).sin());
                let l = 4.6 + 4.4 * hump(t) + 1.2 * (i as f32 * 2.3).sin();
                m.taper([x, y, 2.6 - 0.6 * t], [x - q * 1.2, y - l, 2.0 - 0.6 * t], [0.9, 3.4], [0.3, 1.5], 0.0, "bio_sinew", if k.kuro { hx(0x5A5466) } else { hx(0x8A7868) });
            }
            // (there are sockets in them where there were teeth, and in every other one is a bolt)
            for i in 0..6 {
                let y = 14.0 + 9.4 * i as f32;
                let x = q * (25.0 + 0.7 * ((y - 10.0) / 50.0 * PI).sin() - 0.06 * (y - 50.0).max(0.0));
                let z = 8.6 - 0.066 * (y - 20.0).max(0.0);
                if i % 2 == 0 {
                    m.taper([x - q * 1.4, y, z - 1.2], [x - q * 3.8, y + 0.4, z - 2.0], [2.0, 1.8], [1.2, 1.1], 0.0, k.bone, k.tint.scale(1.06));
                } else {
                    m.round([x - q * 1.4, y, z - 1.4], [x - q * 3.0, y, z - 1.8], 0.9, 0.7, 5, c.trim, c.gilt);
                }
            }
            // a sinew along the back of it; and the rail the hoop goes up on
            m.horn(&[[q * 22.4, 4.0, 13.0], [q * 27.0, 30.0, 11.0], [q * 25.4, 60.0, 7.6], [q * 12.0, 82.0, 4.6]], &[0.9, 0.7, 0.7, 0.9], 3, "bio_sinew", if k.kuro { hx(0x8A7E90) } else { hx(0xC8A898) });
            m.bar([q * 20.2, 3.0, 3.0], [q * 20.2, 72.0, 3.0], 1.0, "brushed", W);
            m.taper([q * 20.2, 71.0, 3.0], [q * 20.6, 74.0, 3.2], [2.0, 2.0], [3.0, 2.6], 0.0, c.trim, c.gilt);
        }
        if on && k.kuro {
            for q in LR {
                neon(m, [q * 22.6, 6.0, 4.6], [q * 22.6, 62.0, 4.6], 0.6, c.neon);
            }
        }
        // ---- the spine, and a rule in front of it, with a mark for every hand's breadth
        chine(m, 9, 1.4, k.bone, k.tint, |t| Vec3::new(0.0, 3.0 + 80.0 * t, 17.5 - 14.0 * (t - 0.86).max(0.0)), |_| Vec3::Z);
        m.b(0.0, 5.0, 16.4, 3.4, 72.0, 0.5, "teak_planks");
        for i in 0..17 {
            let (y, w) = (8.0 + 4.0 * i as f32, if i % 2 == 0 { 1.2 } else { 0.7 });
            m.decal([[1.6 - 2.0 * w + w, y + 0.12, 16.1], [1.6 - 2.0 * w + w, y - 0.12, 16.1], [-1.6, y - 0.12, 16.1], [-1.6, y + 0.12, 16.1]], "plastic", hx(0x2A2220));
        }
        m.joint(ROD, [0.0, 79.0, 16.4], |m| {
            m.b(0.0, 77.6, 16.0, 4.6, 2.8, 2.6, "brass");
            m.b(0.0, 78.6, 6.6, 1.8, 1.0, 17.0, "teak_planks");
            m.b(0.0, 77.9, -0.6, 7.4, 0.8, 7.0, "teak_planks");
        });
        // ---- and where they meet, a drum. It has nothing to say as long as nobody stands under it
        let o = DRUM;
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[0.05, -1.7], [4.4, -1.6], [5.2, 0.6], [4.5, 1.0], [4.4, 0.6]], 12, c.trim, c.gilt);
        m.joint(SKIN, [o.x, o.y, o.z - 0.6], |m| disc(m, Vec3::new(o.x, o.y, o.z - 0.7), Vec3::NEG_Z, 4.5, 12, "wax", hx(0xF0D8B8), 0.4));
        for i in 0..6 {
            let (n, e) = (i as f32 / 6.0 * TAU).sin_cos();
            m.bar([o.x + n * 5.0, o.y + e * 5.0, o.z - 0.6], [o.x + n * 4.0, o.y + e * 4.0, o.z + 1.6], 0.4, "rope", W);
        }
        m.joint(BEATER, [o.x + 5.6, o.y + 4.4, o.z - 1.4], |m| {
            let (a, b) = (Vec3::new(o.x + 5.6, o.y + 4.4, o.z - 1.4), Vec3::new(o.x + 0.9, o.y + 0.6, o.z - 3.0));
            m.bar(a.into(), b.into(), 0.5, "brass", W);
            m.round((b + Vec3::Z * 0.8).into(), (b - Vec3::Z * 0.8).into(), 1.1, 1.0, 6, "velvet", hx(0xB04038));
        });
        m.round([o.x + 5.6, o.y + 4.4, o.z - 2.2], [o.x + 5.6, o.y + 4.4, o.z + 3.4], 0.8, 0.8, 5, c.trim, c.gilt);
    }

    /// One side of a door, out of some house. Somebody has been measured at it, for years; and it has gone on with that.
    fn jamb(m: &mut M, s: &Look, c: &Coat) {
        let o = JAMB;
        m.t(o.x, o.y, o.z, 5.2, 70.0, 1.4, "peel", s.one(7100, &[hx(0xF0EADC), hx(0xDCE4DC), hx(0xE8DAC4)]));
        for y in [o.y + 12.0, o.y + 56.0] {
            m.bar([o.x, y, o.z + 0.6], [o.x - 1.2, y, 6.6], 1.3, c.trim, c.gilt);
        }
        let front = |m: &mut M, a: [f32; 2], b: [f32; 2], up: f32, t: &str, col: Rgb| {
            let z = o.z - 0.72 - up;
            m.decal([[o.x + a[0], a[1], z], [o.x + a[0], b[1], z], [o.x + b[0], b[1], z], [o.x + b[0], a[1], z]], t, col);
        };
        // a child, twice a year, until they stopped
        let pen = hx(0x3A4A6E);
        for (i, y) in [20.6f32, 23.4, 25.6, 28.2, 30.0, 31.2].into_iter().enumerate() {
            front(m, [2.4, y + 0.13], [-0.2 - 0.5 * s.h(7110 + i as i64), y - 0.13], 0.06, "plastic", pen);
            front(m, [-0.6, y + 0.55], [-2.4, y - 0.35], 0.07, "scroll_ink", hx(0xB8C0D8));
        }
        // and since then the others. They are all as tall as one another
        for i in 0..9 {
            let y = 58.45 + 0.34 * (s.h(7120 + i) - 0.5);
            front(m, [2.5, y + 0.06], [-0.9 - 1.3 * s.h(7130 + i), y - 0.06], 0.08 + 0.004 * i as f32, "plastic", hx(0x2A2420));
        }
        for i in 0..5 {
            let (x, y) = (-0.2 - 1.1 * (i % 2) as f32, 59.4 + 0.92 * i as f32);
            front(m, [x + 1.2, y + 0.42], [x - 1.0, y - 0.36], 0.12, "scroll_ink", hx(0xD0C8B8));
        }
        m.joint(MARK, [o.x + 2.6, 58.0, o.z - 0.86], |m| {
            front(m, [2.6, 58.2], [-2.4, 57.8], 0.14, "plastic", hx(0xB03028));
        });
        // a pencil on a string, for that
        m.bar([o.x - 2.0, 66.0, o.z - 0.9], [o.x - 2.2, 48.6, o.z - 1.1], 0.2, "rope", W);
        m.joint(PENCIL, [o.x - 2.2, 47.0, o.z - 1.2], |m| {
            m.bar([o.x - 2.2, 49.4, o.z - 1.2], [o.x - 2.2, 45.6, o.z - 1.2], 0.7, "plastic", hx(0xB03028));
            m.taper([o.x - 2.2, 45.7, o.z - 1.2], [o.x - 2.2, 44.7, o.z - 1.2], [0.7, 0.7], [0.12, 0.12], 0.0, "oak_planks", W);
        });
    }

    /// The box that writes: a roll of paper, a dial for what they weigh, a slit; a jar of sweets on top of it, for whoever has been brave; and what it has written about others.
    fn prints(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        let o = Vec3::new(23.4, 47.6, -8.6);
        m.taper([o.x, o.y, o.z], [o.x, o.y + 9.8, o.z + 0.6], [8.0, 7.4], [7.2, 6.0], 0.0, c.shell, c.white);
        m.b(o.x, o.y - 0.4, o.z, 8.6, 0.8, 8.0, c.trim);
        m.bar([o.x + 1.4, o.y + 4.0, o.z + 3.0], [o.x + 1.8, o.y + 3.0, 6.4], 1.8, k.joint, W);
        m.gauge([o.x, o.y + 5.6, o.z - 3.5], [0.0, 0.1, -1.0], 2.4, NEEDLE);
        m.b(SLIT.x, SLIT.y + 0.1, SLIT.z + 0.2, 4.6, 0.9, 0.9, "cast_black");
        m.round([o.x + 1.2, o.y + 11.4, o.z + 1.4], [o.x + 4.2, o.y + 11.4, o.z + 1.4], 1.9, 1.9, 7, "paper", W);
        if on {
            m.glow = true;
            m.b(o.x - 3.0, o.y + 1.4, o.z - 3.76, 0.9, 0.9, 0.3, "lamp_warm");
            m.glow = false;
        }
        // ---- the strip, and the end of it, that curls
        let p = SLIT;
        m.joint(STRIP, p.into(), |m| {
            m.film([[p.x + 1.7, p.y, p.z], [p.x + 1.7, p.y - 10.0, p.z], [p.x - 1.7, p.y - 10.0, p.z], [p.x - 1.7, p.y, p.z]], "ledger_page", W);
        });
        m.joint(CURL, [p.x, p.y - 10.0, p.z], |m| {
            let at = |a: f32, r: f32| [p.y - 10.0 - a.sin() * r, p.z - 1.3 + a.cos() * 1.3 * r];
            for i in 0..4 {
                let ([ya, za], [yb, zb]) = (at(i as f32 * 1.05, 1.0 - 0.10 * i as f32), at((i + 1) as f32 * 1.05, 0.9 - 0.10 * i as f32));
                m.film([[p.x + 1.7, ya, za], [p.x + 1.7, yb, zb], [p.x - 1.7, yb, zb], [p.x - 1.7, ya, za]], "paper", W);
            }
        });
        m.joint(SLIP, [p.x, p.y - 1.0, p.z + 0.1], |m| {
            m.film([[p.x + 1.7, p.y - 0.8, p.z + 0.1], [p.x + 1.7, p.y - 13.0, p.z + 0.1], [p.x - 1.7, p.y - 13.6, p.z + 0.1], [p.x - 1.7, p.y - 0.5, p.z + 0.1]], "ledger_page", W);
        });
        // ---- a spike, and on it whoever came before
        let n = Vec3::new(26.6, 34.0, -7.0);
        m.bar([n.x - 0.8, n.y, 7.6], [n.x, n.y, n.z - 3.6], 0.6, "brushed", W);
        for i in 0..4 {
            let (z, l) = (n.z - 0.4 - 0.9 * i as f32, 9.0 + 5.0 * s.h(7140 + i));
            let x = n.x + 0.8 * (s.h(7150 + i) - 0.5);
            m.film([[x + 1.7, n.y + 0.9, z], [x + 1.9, n.y - l, z - 0.5], [x - 1.5, n.y - l - 0.5, z - 0.5], [x - 1.7, n.y + 0.9, z]], "ledger_page", hx(0xE8DCC4).scale(1.0 - 0.05 * i as f32));
        }
        // ---- the jar
        let o = JAR;
        for (i, (x, y, z)) in [(-1.2f32, 0.9f32, -1.0f32), (1.1, 0.8, -0.9), (0.0, 0.9, 1.1), (-0.8, 2.4, 0.3), (1.0, 2.3, 0.2), (0.1, 2.3, -1.2)].into_iter().enumerate() {
            m.r(o.x + x, o.y + y - 0.8, o.z + z, 1.5, 1.5, 1.5, [20.0 * i as f32, 33.0 * i as f32, 0.0], "wax", [hx(0xD84848), hx(0xE8B030), hx(0x58A860), hx(0xE88098), hx(0xD8D0C0), hx(0xD07030)][i]);
        }
        m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.7, 0.0], [2.8, 4.4], [2.0, 5.4], [2.0, 6.0]], 8, "glass", hx(0xD8E8E4));
        m.round([o.x, o.y + 6.0, o.z], [o.x, o.y + 7.2, o.z], 2.3, 2.1, 8, "cork", W);
        m.joint(SWEET, [o.x, o.y + 2.6, o.z], |m| {
            m.r(o.x, o.y + 1.8, o.z, 1.5, 1.5, 1.5, [30.0, 40.0, 0.0], "wax", hx(0xD84848));
            for q in LR {
                m.taper([o.x + q * 0.6, o.y + 2.6, o.z], [o.x + q * 2.0, o.y + 2.6, o.z], [0.5, 0.2], [1.5, 0.2], 0.0, "paper", hx(0xF0D8D0));
            }
        });
    }

    /// What goes up and down them.
    fn hoop(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        let y = LOW;
        m.joint(HOOP, [0.0, y, 0.0], |m| {
            m.lathe([0.0, y - 1.1, 0.0], [0.0, 1.0, 0.0], &[[WIDE + 0.2, 0.0], [WIDE + 1.6, 0.4], [WIDE + 1.6, 1.8], [WIDE + 0.2, 2.2], [WIDE + 0.2, 0.0]], 16, c.shell, c.white);
            for q in LR {
                m.taper([q * 16.8, y, 2.6], [q * 20.2, y, 3.0], [1.8, 3.4], [2.8, 3.8], 90.0, k.joint, W);
                m.round([q * 20.2, y - 2.2, 3.0], [q * 20.2, y + 2.2, 3.0], 1.5, 1.5, 6, c.trim, c.gilt);
            }
            m.taper([0.0, y, 16.6], [0.0, y, 17.9], [5.0, 2.4], [3.4, 2.0], 0.0, k.joint, W);
            m.joint(INNER, [0.0, y, 0.0], |m| {
                m.lathe([0.0, y - 0.8, 0.0], [0.0, 1.0, 0.0], &[[WIDE + 0.2, 1.6], [WIDE - 1.0, 1.6], [WIDE - 1.0, 0.0], [WIDE + 0.2, 0.0]], 16, c.trim, c.gilt);
                if on {
                    m.glow = true;
                    for i in 0..3 {
                        let (a, b) = (way(28.0 + 120.0 * i as f32) * (WIDE - 1.1), way(92.0 + 120.0 * i as f32) * (WIDE - 1.1));
                        m.bar([a.x, y - 0.1, a.z], [b.x, y - 0.1, b.z], 0.5, "lamp_white", c.lamp);
                    }
                    m.glow = false;
                }
                let at = |a: f32, r: f32, up: f32, side: f32| { let d = way(a); let x = Vec3::Y.cross(d); (d * r + x * side + Vec3::Y * (y + up)).to_array() };
                // ---- the hammer: it knocks
                m.joint(HAMMER[0], at(0.0, WIDE - 1.0, 0.0, 0.0), |m| {
                    m.taper(at(0.0, WIDE - 0.4, 0.0, 0.0), at(0.0, WIDE - 3.0, 0.0, 0.0), [2.6, 2.6], [1.8, 1.8], 0.0, k.joint, W);
                    m.joint(HAMMER[1], at(0.0, WIDE - 3.0, 0.0, 0.0), |m| {
                        m.round(at(0.0, WIDE - 3.0, 0.0, -1.3), at(0.0, WIDE - 3.0, 0.0, 1.3), 0.9, 0.9, 6, c.trim, c.gilt);
                        m.bar(at(0.0, WIDE - 3.0, 0.0, 0.0), at(0.0, WIDE - 3.4, 6.6, 0.0), 0.6, "teak_planks", W);
                        m.round(at(0.0, WIDE - 1.6, 6.8, 0.0), at(0.0, WIDE - 4.4, 6.8, 0.0), 0.8, 1.0, 6, "brushed", W);
                        m.round(at(0.0, WIDE - 4.4, 6.8, 0.0), at(0.0, WIDE - 5.6, 6.8, 0.0), 1.05, 0.7, 6, "rubber", hx(0x9A4038));
                    });
                });
                // ---- the ear: a cup, with a rim of leather, on a stem
                m.joint(EAR[0], at(120.0, WIDE - 1.0, 0.0, 0.0), |m| {
                    m.taper(at(120.0, WIDE - 0.4, 0.0, 0.0), at(120.0, WIDE - 3.4, 0.0, 0.0), [2.2, 2.2], [1.2, 1.2], 0.0, c.trim, c.gilt);
                    m.horn(&[at(120.0, WIDE - 1.6, 1.0, 0.0), at(120.0, WIDE - 1.4, 3.0, 1.2), at(120.0, WIDE - 0.6, 1.4, 3.2), at(120.0, WIDE - 0.4, 0.0, 4.4)], &[0.4], 4, "cable_red", W);
                    m.joint(EAR[1], at(120.0, WIDE - 3.4, 0.0, 0.0), |m| {
                        let d = -way(120.0);
                        m.lathe(at(120.0, WIDE - 3.2, 0.0, 0.0), d.into(), &[[0.5, 0.0], [0.8, 0.9], [2.4, 2.4], [2.6, 3.0]], 8, c.trim, c.gilt);
                        m.lathe(at(120.0, WIDE - 3.2, 0.0, 0.0), d.into(), &[[2.7, 2.8], [2.5, 3.5], [1.7, 3.4], [0.4, 1.4]], 8, "leather", c.hide);
                    });
                });
                // ---- the finger: two joints, and a small light at the tip
                m.joint(FINGER[0], at(240.0, WIDE - 1.0, 0.0, 0.0), |m| {
                    m.horn(&[at(240.0, WIDE - 0.4, 0.0, 0.0), at(240.0, WIDE - 2.6, 0.8, 0.0), at(240.0, WIDE - 4.6, 0.6, 0.0)], &[1.3, 0.9, 1.0], 5, k.bone, k.tint);
                    m.joint(FINGER[1], at(240.0, WIDE - 4.6, 0.6, 0.0), |m| {
                        m.horn(&[at(240.0, WIDE - 4.4, 0.6, 0.0), at(240.0, WIDE - 6.4, 0.5, 0.0), at(240.0, WIDE - 8.0, 0.0, 0.0)], &[0.9, 0.65, 0.5], 5, k.bone, k.tint.scale(1.05));
                        m.glow = on;
                        m.round(at(240.0, WIDE - 7.9, 0.0, 0.0), at(240.0, WIDE - 8.7, -0.2, 0.0), 0.62, 0.3, 5, if on { "lamp_white" } else { "glass_dark" }, if on { c.lamp } else { W });
                        m.glow = false;
                    });
                });
            });
        });
    }

    /// Two arms, and at the end of each a hand such as gloves are sold on.
    fn hand(m: &mut M, c: &Coat, i: usize) {
        let k = c.k;
        let [a, b, w] = arm(i);
        let q = if i == 0 { 1.0 } else { -1.0 };
        m.round([a.x + q * 3.4, a.y, a.z - 3.0], [a.x, a.y, a.z], 1.6, 1.9, 6, k.joint, W);
        m.joint(ARM[i][0], a.into(), |m| {
            m.round((a - Vec3::X * 1.3).into(), (a + Vec3::X * 1.3).into(), 1.5, 1.5, 6, c.trim, c.gilt);
            m.horn(&[a.into(), a.lerp(b, 0.5).into(), b.into()], &[1.4, 0.8, 1.2], 5, k.bone, k.tint);
            m.joint(ARM[i][1], b.into(), |m| {
                m.round((b - Vec3::X * 1.1).into(), (b + Vec3::X * 1.1).into(), 1.2, 1.2, 6, c.trim, c.gilt);
                m.horn(&[b.into(), b.lerp(w, 0.5).into(), w.into()], &[1.0, 0.7, 0.9], 5, k.bone, k.tint);
                // (turned on a lathe, and polished by whoever has been held by it. The fingers point down, as it is drawn, and the palm looks to the front)
                m.joint(ARM[i][2], w.into(), |m| {
                    const B: f32 = 1.24;
                    let p = |x: f32, y: f32, z: f32| [w.x + q * x * B, w.y - y * B, w.z + z * B];
                    m.round(p(0.0, -0.8, 0.0), p(0.0, 0.8, 0.0), 1.3, 1.5, 6, c.trim, c.gilt);
                    m.taper(p(0.0, 0.6, 0.0), p(0.0, 4.4, 0.0), [2.9, 1.9], [5.0, 1.8], 0.0, "ceramic", hx(0xF0E4D0));
                    m.taper(p(-1.4, 1.8, -0.2), p(-3.2, 4.6, -1.0), [1.6, 1.4], [1.0, 1.0], 0.0, "ceramic", hx(0xF0E4D0));
                    m.joint(GRIP[i], p(0.0, 4.3, 0.0), |m| {
                        for n in 0..4 {
                            let x = 1.5 - 1.0 * n as f32;
                            let l = [2.9, 3.7, 3.9, 3.4][n];
                            m.taper(p(x * 0.98, 4.1, 0.0), p(x * 1.08, 4.3 + l, -0.3), [1.17, 1.5], [0.82, 1.0], 0.0, "ceramic", hx(0xF0E4D0));
                        }
                    });
                });
            });
        });
    }

    /// A lamp such as dentists have, on a neck of its own. It is what looks.
    fn lamp(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        let [a, b, w] = STALK;
        m.joint(LAMP[0], a.into(), |m| {
            m.round((a - Vec3::X * 1.4).into(), (a + Vec3::X * 1.4).into(), 1.4, 1.4, 6, c.trim, c.gilt);
            m.horn(&[a.into(), a.lerp(b, 0.5).into(), b.into()], &[1.1, 0.7, 0.9], 5, k.bone, k.tint);
            m.joint(LAMP[1], b.into(), |m| {
                m.round((b - Vec3::Y * 0.9).into(), (b + Vec3::Y * 0.9).into(), 1.0, 1.0, 6, c.trim, c.gilt);
                m.horn(&[b.into(), b.lerp(w, 0.5).into(), w.into()], &[0.8, 0.6, 0.7], 5, k.bone, k.tint);
                // (it looks to the back, as it is drawn: at whoever stands there)
                m.joint(LAMP[2], w.into(), |m| {
                    m.lathe(w.into(), [0.0, 0.0, 1.0], &[[0.8, -1.0], [2.2, -0.4], [4.4, 1.2], [4.6, 2.0], [4.0, 1.9]], 10, c.shell, c.white);
                    m.glow = on;
                    m.lathe(w.into(), [0.0, 0.0, 1.0], &[[4.1, 1.8], [2.1, 1.0]], 10, if on { "lamp_white" } else { "glass_dark" }, if on { c.lamp } else { W });
                    m.glow = false;
                    disc(m, w + Vec3::Z * 1.3, Vec3::Z, 2.0, 8, "lens", W, 0.42);
                });
            });
        });
    }
// ------------------------------------------------------------------------------------ what it does

    // ---- it looks them over
    const RISE: u8 = 1;
    const KNEE: u8 = 2;
    const ITSELF: u8 = 3;
    const KNOCK: u8 = 4;
    const WARM: u8 = 5;
    const HEAR: u8 = 6;
    const COUNT: u8 = 7;
    const MOUTH: u8 = 8;
    const READS: u8 = 9;
    const FILE: u8 = 10;
    const BRAVE: u8 = 11;
    // ---- it listens
    const HUSH: u8 = 12;
    const OWN: u8 = 13;
    const DRUMS: u8 = 14;
    // ---- it stands them up straight
    const TAKE: u8 = 15;
    const PULL: u8 = 16;
    const MEASURE: u8 = 17;
    const WRITE: u8 = 18;
    const LET: u8 = 19;
    const DUST: u8 = 20;

    /// `Beat::arg`: the other side of them (their left, or their back); and, from the fourth bit up, how much it has written already.
    const OTHER: u8 = 1;
    fn page(b: &Beat) -> f32 {
        (b.arg >> 3) as f32
    }

    fn of_use(l: &Cargo) -> bool {
        matches!(l.sort, Sort::Body | Sort::Head)
    }
    /// Whoever cannot stand is held, by both hands, as high as they would be; and then there is no hand left for anything else.
    fn stands(l: &Cargo) -> bool {
        l.sort == Sort::Body && (l.has(Seat::LegL) || l.has(Seat::LegR))
    }
    fn over(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.76 };
        let mut v = vec![Beat::of(RISE, 0, r.range(2.8, 3.4) * slow)];
        // what there is to be looked into; and in no particular order, or in one that it does not say
        let mut things: Vec<u8> = if l.soul { vec![0, 1, 2, 3, 4] } else { vec![1, 3, 4] };
        if !stands(l) {
            things.retain(|t| *t != 0);
        }
        for i in (1..things.len()).rev() {
            things.swap(i, r.below(i + 1));
        }
        if things.len() > 3 && r.chance(0.6) {
            things.pop();
        }
        for t in things {
            let side = r.below(2) as u8;
            match t {
                // (when they kick it tries itself in the same place; and waits)
                0 => {
                    let side = if l.has(if side == 0 { Seat::LegR } else { Seat::LegL }) { side } else { 1 - side };
                    v.push(Beat::of(KNEE, side, r.range(1.8, 2.2)));
                    v.push(Beat::of(ITSELF, side, r.range(2.0, 2.6)));
                }
                1 => v.push(Beat::of(KNOCK, side, r.range(1.8, 2.3) * slow)),
                2 => {
                    if r.chance(0.6) {
                        v.push(Beat::of(WARM, 0, r.range(1.8, 2.3)));
                    }
                    v.push(Beat::of(HEAR, side, r.range(2.3, 3.0)));
                }
                3 => v.push(Beat::of(COUNT, 0, r.range(2.4, 3.0) * slow)),
                _ => v.push(Beat::of(MOUTH, 0, r.range(2.2, 2.8) * slow)),
            }
        }
        for (i, b) in v.iter_mut().enumerate() {
            b.arg |= (i as u8 + 1).min(15) << 3;
        }
        let n = (v.len() as u8 + 1).min(15) << 3;
        v.push(Beat::of(READS, n, r.range(4.6, 5.6) * if l.soul { 1.0 } else { 0.6 }));
        v.push(Beat::of(FILE, n, r.range(1.6, 2.0) * slow));
        if stands(l) && l.soul && l.awake && l.has(Seat::ArmR) && r.chance(0.25 + 0.7 * l.fear) {
            v.push(Beat::of(BRAVE, 0, r.range(3.6, 4.4)));
        }
        v
    }
    fn listen(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let mut v = vec![Beat::of(HUSH, 0, r.range(1.7, 2.3))];
        if l.soul {
            v.push(Beat::of(WARM, 0, r.range(1.9, 2.5)));
        }
        let first = r.below(2) as u8;
        v.push(Beat::of(HEAR, first, r.range(2.8, 3.6)));
        if r.chance(0.6) {
            v.push(Beat::of(KNOCK, 1 - first, r.range(1.8, 2.3)));
        }
        if r.chance(0.7) {
            v.push(Beat::of(HEAR, 1 - first, r.range(2.6, 3.4)));
        }
        v.push(Beat::of(OWN, 0, r.range(2.8, 3.5)));
        v.push(Beat::of(DRUMS, 0, r.range(2.4, 3.0)));
        v
    }
    fn straight(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.8 };
        let mut v = vec![Beat::of(TAKE, 0, r.range(1.5, 2.0) * slow), Beat::of(PULL, 0, r.range(1.5, 2.0) * slow)];
        for i in 0..1 + r.chance(0.5) as u8 {
            if i > 0 {
                // they have let themselves go again
                v.push(Beat::of(LET, 1, r.range(1.3, 1.7)));
                v.push(Beat::of(TAKE, 1, r.range(0.9, 1.2)));
                v.push(Beat::of(PULL, 1, r.range(1.2, 1.6)));
            }
            v.push(Beat::of(MEASURE, i, r.range(1.7, 2.2) * slow));
        }
        // (that cannot be right)
        if r.chance(0.4) {
            v.push(Beat::of(MEASURE, 2, r.range(1.3, 1.7) * slow));
        }
        v.push(Beat::of(WRITE, 0, r.range(2.0, 2.6)));
        v.push(Beat::of(LET, 0, r.range(1.5, 2.0) * slow));
        if l.soul && stands(l) && r.chance(0.7) {
            v.push(Beat::of(DUST, r.below(2) as u8, r.range(1.8, 2.4)));
        }
        v
    }
    pub(super) const WAYS: &[Way] = &[
        Way { calls: "look them over", says: "It knocks, it listens, it counts, it looks into their mouth. Then it reads what it has written. Then it looks at them.", plan: over },
        Way { calls: "listen", says: "It has to be quiet for that. What it hears goes up to the drum, where everybody can hear it.", plan: listen },
        Way { calls: "stand them up straight", says: "Shoulders back, chin up, heels to the wall. It makes a mark. They have not grown.", plan: straight },
    ];
    pub(super) fn feels(b: &Beat) -> Touch {
        match b.what {
            RISE | MOUTH | READS | DUST => Touch::Looked,
            KNEE => Touch::Slipped(if b.arg & OTHER > 0 { Seat::LegL } else { Seat::LegR }),
            ITSELF | HUSH | OWN | DRUMS => Touch::Waits,
            KNOCK | HEAR | COUNT | MEASURE | WRITE => Touch::Judged,
            WARM | FILE | LET => Touch::LetGo,
            BRAVE => Touch::Mended,
            TAKE | PULL => Touch::Held,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------------------------------ how everything stands

    /// Where the tips of its fingers are, less or more.
    fn end(t: &Tip) -> Vec3 {
        t.at + t.turn * Vec3::new(0.0, -8.4, -1.0 - 2.0 * t.shut)
    }
    #[derive(Clone, Copy)]
    struct Stand {
        /// how much they have let themselves go, how far they are bent back, degrees, and how far a shin has gone up
        sag: f32,
        lean: f32,
        kick: [f32; 2],
        hoop: f32,
        round: f32,
        /// how far each of the three has been put out; how far the hammer is swung, the ear is turned round, and the finger is bent, degrees
        out: [f32; 3],
        swing: f32,
        ear: f32,
        bent: f32,
        hand: [Tip; 2],
        lamp: Vec3,
        look: Vec3,
        /// how high the rule is; how much paper has come; how loud the drum is, and whether it is its own beat
        rod: f32,
        paper: f32,
        loud: f32,
        own: f32,
        /// the slip in its hand (nothing, all of it), the pencil, the sweet; and how much of a line there is on the jamb
        slip: f32,
        pencil: f32,
        sweet: f32,
        mark: f32,
    }
    fn usual(l: &Cargo) -> Cargo {
        if l.sort == Sort::Body && l.hip[1] > 8.0 && l.arm > 3.0 { *l } else { Cargo { half: Vec3::new(9.0, 21.0, 4.8), shoulder: [6.7, 3.2], hip: [2.9, 17.6], arm: 15.6, leg: 21.6, ..*l } }
    }
    fn load(c: &Cue) -> Option<Cargo> {
        c.load.or(c.seats[0].here.then(|| Cargo { fear: c.seats[0].fear, awake: c.seats[0].awake > 0.5, ..Cargo::only_head() })).map(|l| usual(&l))
    }
    fn neck(l: &Cargo) -> Vec3 {
        FEET + Vec3::Y * l.long()
    }
    fn face(l: &Cargo) -> Vec3 {
        // (of the tallest it sees the collar)
        let p = neck(l) + Vec3::new(0.0, 0.5 * l.head[0], -0.5 * l.head[1]);
        p.with_y(p.y.min(65.0))
    }
    /// How high the line comes on the jamb. (It ends there, for the tallest: they are as tall as that.)
    fn tall(l: &Cargo) -> f32 {
        (neck(l).y + l.head[0] + 0.9).min(71.4)
    }
    /// How far out they go there, to the front, and how high that is: a chest; and of whoever has none, the brow.
    fn chest(l: &Cargo) -> (f32, f32) {
        if l.sort == Sort::Body { (l.half.z * 0.94, neck(l).y - 0.42 * l.hip[1]) } else { (l.head[1] * 0.5, neck(l).y + 0.66 * l.head[0]) }
    }
    /// Where the lamp is when it looks into their face from quite near.
    fn over_them(l: &Cargo) -> Vec3 {
        Vec3::new(-1.0, (neck(l).y + l.head[0] + 4.6).min(72.0), -17.0)
    }
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 76.0) / 60.0).clamp(0.0, 1.0)))
    }
    /// Where a hand is that has nothing to do.
    fn hangs(c: &Cue, i: usize) -> Tip {
        let w = arm(i)[2];
        let late = 0.27 * i as f32;
        Tip::of(w + Vec3::new(0.4 * c.sway(0.13, late), 0.5 * c.sway(0.21, late), 0.8 * c.sway(0.11, late + 0.2)), Vec3::new(0.05 * c.sway(0.17, late), -1.0, 0.04 * c.sway(0.11, late)), Vec3::new(0.0, 0.0, -1.0), 0.22 + 0.10 * c.sway(0.21, late + 0.3))
    }
    /// How a hand is turned on its way from there to a shoulder: thumb up.
    fn midway(i: usize) -> Quat {
        let x = if i == 0 { 1.0 } else { -1.0 };
        both(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::new(-x * 0.1, -0.6, -0.8), Vec3::new(-x, 0.0, 0.0))
    }
    /// Under their arms, or, if there is nothing but a head, round the jaw.
    fn holds(c: &Cue, l: &Cargo, i: usize) -> Tip {
        let x = if i == 0 { 1.0 } else { -1.0 };
        let n = neck(l) + Vec3::Y * 0.3 * c.sway(0.25, 0.0);
        if l.sort == Sort::Body {
            Tip::of(n + Vec3::new(x * (l.shoulder[0] + 2.0), -l.shoulder[1] - 5.6, 6.0), Vec3::new(-x * 0.5, 0.26, -1.0), Vec3::new(-x, 0.5, 0.0), 0.3)
        } else {
            Tip::of(n + Vec3::new(x * (l.head[1] * 0.5 + 1.2), -0.6, 5.0), Vec3::new(-x * 0.08, 0.16, -1.0), Vec3::new(-x, 0.30, 0.0), 0.12)
        }
    }
    fn rests(c: &Cue, l: Option<&Cargo>) -> Stand {
        let e = near(c);
        let up = STALK[2];
        let about = Vec3::new(0.7 * c.sway(0.07, 0.0), 0.5 * c.sway(0.12, 0.2), 0.0);
        let base = Stand {
            sag: 0.0, lean: 0.0, kick: [0.0; 2], hoop: LOW + 0.3 * c.sway(0.16, 0.0), round: 4.0 * c.sway(0.05, 0.0), out: [0.0; 3], swing: 0.0, ear: 0.0, bent: 6.0 * c.sway(0.19, 0.0), hand: [hangs(c, 0), hangs(c, 1)], lamp: up + about, look: Vec3::new(0.0, 48.0, 0.0),
            rod: 77.9, paper: 0.55 + 0.03 * c.sway(0.09, 0.0), loud: 0.0, own: 0.0, slip: 0.0, pencil: 0.0, sweet: 0.0, mark: 0.0,
        };
        let Some(l) = l else {
            // ---- nobody. It looks at the jamb, from the lowest of the marks to the highest, and begins again. If somebody comes, it holds out both hands to them, as one does to
            // somebody who is learning to walk
            let u = (c.t / 24.0).fract();
            let y = 20.0 + 11.0 * ease((u / 0.46).clamp(0.0, 1.0)) + 27.0 * ease(((u - 0.52) / 0.20).clamp(0.0, 1.0)) - 38.0 * ease(((u - 0.86) / 0.14).clamp(0.0, 1.0));
            let marks = Vec3::new(JAMB.x, y, JAMB.z);
            let you = c.eye.unwrap_or(marks);
            let open = |i: usize| {
                let x = if i == 0 { 1.0 } else { -1.0 };
                let beckon = 0.5 + 0.5 * c.sway(0.22, 0.0);
                Tip::of(Vec3::new(x * 12.0, 41.0 + 0.6 * c.sway(0.17, 0.1 * i as f32), -8.6), Vec3::new(-x * 0.10, 0.10 + 0.10 * beckon, -1.0), Vec3::new(-x * 0.25, 1.0, 0.1), 0.08 + 0.34 * beckon.powi(3))
            };
            return Stand { hand: std::array::from_fn(|i| base.hand[i].by(open(i), e, Vec3::Y * 3.0)), lamp: base.lamp.lerp(Vec3::new(-11.0, 65.0, -16.0), 1.0 - e), look: marks.lerp(you, e), ..base };
        };
        // ---- somebody. It looks at them, and now and then at whoever has come; and the drum has their beat
        let glance = e * ease((2.6 * c.sway(0.06, 0.0) - 1.2).clamp(0.0, 1.0));
        let them = face(l) + Vec3::new(1.5 * c.sway(0.031, 0.0), 1.2 * c.sway(0.043, 0.3), 0.0);
        let near_them = c.voice.max(c.seats[0].voice);
        Stand {
            sag: 0.25 + 0.15 * c.sway(0.12, 0.0) + if l.awake { 0.0 } else { 0.35 },
            hand: if stands(l) { base.hand } else { [holds(c, l, 0), holds(c, l, 1)] },
            lamp: base.lamp + Vec3::new(1.6, -2.4, 0.0) * near_them,
            look: them.lerp(c.eye.unwrap_or(them), glance),
            loud: if l.soul { 0.6 } else { 0.0 }, mark: 1.0, ..base
        }
    }

    /// The rails have an end, up there, and down there.
    const TOP: f32 = 70.0;
    /// Where the hoop is when a beat is over, and how far round the inner one: so that the next begins there.
    fn ends(l: &Cargo, b: &Beat) -> [f32; 2] {
        let [y, a] = wanted(l, b);
        [y.clamp(6.0, TOP), a]
    }
    fn wanted(l: &Cargo, b: &Beat) -> [f32; 2] {
        let n = neck(l).y;
        let (_, y) = chest(l);
        let back = b.arg & OTHER > 0;
        match b.what {
            RISE | MOUTH => [n + 0.20 * l.head[0], 120.0],
            KNEE => [FEET.y + 3.0 + 0.5 * l.leg - 5.4, if back { 34.0 } else { -34.0 }],
            ITSELF => [FEET.y + 3.0 + 0.5 * l.leg - 5.4, if back { 34.0 } else { -34.0 }],
            KNOCK => [y - 6.0, if back { 180.0 } else { 0.0 }],
            WARM => [(n + 6.0).min(60.0), 180.0],
            HEAR => [y, if back { 60.0 } else { -120.0 }],
            COUNT => [n - if l.sort == Sort::Body { 0.92 * l.hip[1] } else { -1.0 }, -60.0],
            HUSH => [LOW + 6.0, 0.0],
            OWN => [y + 2.0, -120.0],
            _ => [LOW, 0.0],
        }
    }
    /// One stroke of the hammer: back, and there, and off again. Nought is where it hits.
    fn stroke(k: f32) -> f32 {
        let (a, b) = (((k - 0.0) / 0.55).clamp(0.0, 1.0), ((k - 0.55) / 0.12).clamp(0.0, 1.0));
        let c = ((k - 0.67) / 0.33).clamp(0.0, 1.0);
        -26.0 * ease(a) * (1.0 - b * b) - 16.0 * hump(c) * 0.5
    }

    fn doing(c: &Cue, l: Option<&Cargo>) -> Stand {
        let rest = rests(c, l);
        let Some(l) = l else { return rest };
        let b = c.beat;
        if c.is(IDLE) {
            return rest;
        }
        let ([y0, a0], [y1, a1]) = (ends(l, &c.was), ends(l, &b));
        // (the shorter way round)
        let far = (a1 - a0 + 540.0).rem_euclid(360.0) - 180.0;
        let there = |a: f32, z: f32| { let k = c.from(a, z); Stand { hoop: y0 + (y1 - y0) * k, round: a0 + far * k, paper: 0.55 + 0.17 * page(&b), ..rest } };
        let (deep, high) = chest(l);
        let n = neck(l);
        let free = stands(l);
        // what is left between the end of each of the three and whatever is so far out
        let gap = |i: usize, r: f32| ([WIDE - 7.2, WIDE - 6.8, WIDE - 8.9][i] - r).max(-2.4);
        let them = face(l);
        match b.what {
            RISE => {
                // slowly, and all the way round them, with the light on; and the lamp goes with it
                let k = 0.6 * c.from(0.06, 0.96) + 0.4 * ((c.k - 0.06) / 0.90).clamp(0.0, 1.0);
                let y = y0 + ((n.y + 1.1 * l.head[0]).min(TOP) - y0) * c.from(0.04, 0.86);
                let y = y + (y1 - y) * c.from(0.84, 1.0);
                Stand { hoop: y, round: a0 + (360.0 + far) * k, look: Vec3::new(0.0, y + 2.0, -4.0), bent: 14.0 * (c.since() * 2.4).sin() * hump(c.k), out: [0.0, 0.0, gap(2, 8.0).max(0.0) * hump(c.k)], paper: 0.55 + 0.17 * (page(&b) - 1.0 + c.k), ..rest }
            }
            KNEE => {
                let d = there(0.02, 0.30);
                let side = (b.arg & OTHER) as usize;
                // (it finds the place first, and goes back a little)
                let out = gap(0, 4.7) * c.over(0.28, 0.40, 0.70, 0.86);
                let hit = ((c.k - 0.36) / 0.24).clamp(0.0, 1.0);
                let kick = ((c.k - 0.525) / 0.10).clamp(0.0, 1.0);
                let down = ((c.k - 0.625) / 0.20).clamp(0.0, 1.0);
                let mut up = [0.0; 2];
                up[1 - side] = 52.0 * ease(kick) * (1.0 - ease(down));
                Stand { out: [out, 0.0, 0.0], swing: if hit > 0.0 && hit < 1.0 { stroke(hit) } else { 0.0 }, kick: up, look: Vec3::new(if side == 0 { 3.0 } else { -3.0 }, 0.5 * l.leg, -6.0), sag: rest.sag + 0.5 * hump(kick), ..d }
            }
            ITSELF => {
                // and on the rim it sits on. Nothing comes. It tries it again, harder; and looks up
                let d = there(0.0, 0.1);
                let one = |a: f32| ((c.k - a) / 0.22).clamp(0.0, 1.0);
                let hit = |k: f32| if k > 0.0 && k < 1.0 { -stroke(k) } else { 0.0 };
                let wait = c.over(0.66, 0.76, 0.92, 1.0);
                let p = Vec3::new(if b.arg & OTHER > 0 { -8.0 } else { 8.0 }, d.hoop + 4.0, -10.0);
                Stand { swing: 38.0 * c.over(0.02, 0.12, 0.58, 0.70) + 0.7 * hit(one(0.10)) + 1.1 * hit(one(0.36)), look: p.lerp(them, wait), ..d }
            }
            KNOCK => {
                // three times; and with its ear beside that. (`ear` is a third of the way round from it)
                let d = there(0.0, 0.24);
                let out = c.over(0.20, 0.32, 0.84, 0.98);
                let n = ((c.k - 0.30) / 0.17).clamp(0.0, 2.999);
                let hit = if c.k > 0.30 && c.k < 0.81 { stroke(n.fract()) } else { 0.0 };
                Stand { out: [gap(0, deep) * out, gap(1, if l.sort == Sort::Body { 0.9 * l.half.x.min(l.shoulder[0] + 2.0) } else { l.head[1] * 0.5 }).max(0.0) * out * 0.8, 0.0], hoop: d.hoop - 1.4 * n.floor() * out, swing: hit, look: Vec3::new(0.0, high, if b.arg & OTHER > 0 { -4.0 } else { -8.0 }), ..d }
            }
            WARM => {
                // it is cold, that thing. It is rubbed warm first, in the palm of a hand, and held up to the lamp
                let d = there(0.0, 0.26);
                let k = c.over(0.12, 0.36, 0.78, 0.98);
                let cup = Vec3::Y * d.hoop + way(-60.0) * (WIDE - 7.0);
                let r = c.since() * 7.0;
                let rub = Tip::of(cup + Vec3::new(3.6 + 0.8 * r.sin(), -2.6 + 0.8 * r.cos(), 1.6), Vec3::new(-0.25, 0.9, -0.5), way(-60.0), 0.24);
                let mut hand = rest.hand;
                // (there is no room for that beside the broadest of them)
                if free && l.shoulder[0] < 9.0 {
                    hand[0] = hand[0].by(rub, k, Vec3::new(-2.0, 0.0, -2.0));
                }
                Stand { hand, lamp: rest.lamp.lerp(Vec3::new(3.0, d.hoop + 13.0, -16.0), c.over(0.10, 0.40, 0.76, 1.0)), look: rest.look.lerp(cup, c.over(0.06, 0.3, 0.8, 1.0)), ..d }
            }
            HEAR => {
                // nothing moves. The lamp looks at nothing, as they do who listen
                let d = there(0.0, 0.24);
                let on = c.over(0.22, 0.36, 0.86, 0.98);
                let far = Vec3::new(30.0, 74.0, -70.0);
                Stand { out: [0.0, gap(1, deep) * on, 0.0], loud: 0.6 + 0.5 * on, look: rest.look.lerp(far, on), ..d }
            }
            COUNT => {
                // one after another, from the top. It loses count, now and then, and begins again there
                let top = (n.y - if l.sort == Sort::Body { 0.14 * l.hip[1] } else { -0.9 * l.head[0] }).min(TOP);
                let d = there(0.0, 0.22);
                let k = c.over(0.16, 0.26, 0.90, 1.0);
                let i = ((c.k - 0.24) / 0.66).clamp(0.0, 1.0) * 6.0;
                let tap = (0.5 - 0.5 * (i.fract() * TAU).cos()).powi(2) * c.over(0.24, 0.28, 0.86, 0.90);
                let y = d.hoop + (top - d.hoop) * c.from(0.0, 0.22);
                let y = if c.k > 0.24 { top + (y1 - top) * (i.floor() + ease((i.fract() * 3.0).min(1.0))) / 6.0 } else { y };
                let back = if l.sort == Sort::Body { deep } else { l.head[1] * 0.5 };
                Stand { hoop: if c.k > 0.90 { y1 } else { y }, out: [0.0, 0.0, gap(2, back + 1.0) * k + tap], bent: -10.0 * tap, look: Vec3::new(0.0, y, -3.0), ..d }
            }
            MOUTH => {
                let d = there(0.0, 0.26);
                let on = c.over(0.24, 0.42, 0.84, 0.98);
                // (up, and to one side, and to the other)
                let about = (c.since() * 2.6).sin() * c.over(0.42, 0.5, 0.78, 0.84);
                Stand { out: [0.0, 0.0, gap(2, l.head[1] * 0.5 + 0.7) * on], round: d.round + 9.0 * about, bent: 10.0 * on + 5.0 * (c.since() * 3.7).cos() * on, lean: 4.0 * on, lamp: rest.lamp.lerp(over_them(l) + Vec3::X * -6.0, on), look: them - Vec3::Y * 2.0, ..d }
            }
            READS => {
                let d = there(0.0, 0.20);
                let long = 0.55 + 0.17 * page(&b);
                let torn = c.from(0.21, 0.24);
                let pinch = Tip::of(Vec3::new(17.6, 40.4, -10.6), Vec3::new(1.0, 0.0, -0.25), Vec3::new(0.1, 0.2, -1.0), 0.75);
                let up = Tip::of(Vec3::new(13.0, 62.0, -9.4), Vec3::new(0.70, 0.50, -0.6), Vec3::new(0.3, -0.5, -0.8), 0.75);
                let mut hand = rest.hand;
                let mut paper = Vec3::new(SLIT.x, 34.0, SLIT.z);
                if free {
                    hand[0] = hand[0].by(pinch, c.from(0.02, 0.20), Vec3::new(-3.0, 0.0, 0.0)).by(up, c.from(0.24, 0.40), Vec3::new(-2.0, 0.0, -5.0));
                    paper = paper.lerp(Vec3::new(17.4, 55.0, -13.0), c.from(0.24, 0.40));
                }
                // line by line; and then it raises its head, and looks at them. It takes its time
                let line = c.from(0.40, 0.66);
                let reads = paper + Vec3::Y * (5.0 - 10.0 * line) + Vec3::X * 1.2 * (c.since() * 9.0).sin() * c.over(0.40, 0.44, 0.62, 0.66);
                let at = if free { Vec3::new(8.6, 64.0, -15.4) } else { Vec3::new(6.0, 62.0, -16.0) };
                let look = rest.look.lerp(reads, c.from(0.10, 0.34)).lerp(them, c.from(0.68, 0.80));
                let close = c.over(0.80, 0.88, 0.95, 1.0);
                Stand { hand, slip: torn, paper: if free { long + (0.32 - long) * torn } else { long }, lamp: rest.lamp.lerp(at, c.from(0.14, 0.40)).lerp(over_them(l), c.from(0.67, 0.86)), look: look - Vec3::Y * 0.6 * close, ..d }
            }
            FILE => {
                let mut hand = rest.hand;
                let long = 0.55 + 0.17 * page(&b);
                if free {
                    let up = Tip::of(Vec3::new(13.0, 62.0, -9.4), Vec3::new(0.70, 0.50, -0.6), Vec3::new(0.3, -0.5, -0.8), 0.75);
                    let nail = Tip::of(Vec3::new(21.2, 37.0, -11.0), Vec3::new(0.9, -0.2, 0.2), Vec3::new(0.2, -0.2, 1.0), 0.75);
                    hand[0] = up.by(nail, c.from(0.02, 0.50), Vec3::new(-3.0, 0.0, -4.0)).by(hangs(c, 0), c.from(0.58, 1.0), Vec3::new(-3.0, 0.0, -2.0));
                }
                Stand { hand, slip: 1.0 - c.from(0.62, 0.72), paper: if free { 0.32 } else { long + (0.32 - long) * c.from(0.1, 0.9) }, lamp: over_them(l).lerp(rest.lamp, c.from(0.30, 1.0)), look: them.lerp(rest.look, c.from(0.5, 1.0)), ..rest }
            }
            BRAVE => {
                // one is given to them. They cannot eat it. Their fingers are shut round it, one hand over the other
                let jar = Tip::of(JAR + Vec3::new(-2.6, 8.4, 5.6), Vec3::new(0.35, -0.55, -0.9), Vec3::new(0.0, -0.9, -0.4), 0.75);
                let give = Tip::of(Vec3::new(9.4, 44.0, -14.6), Vec3::new(-0.5, 0.1, 0.10), Vec3::new(0.1, 1.0, 0.1), 0.42);
                let palm = n + l.socket(Seat::ArmR) + Vec3::new(1.2, -l.arm - 1.0, -2.4);
                let shut = Tip::of(palm + Vec3::new(3.0, 4.6, 0.6), Vec3::new(-0.35, -1.0, -0.1), Vec3::new(-1.0, 0.1, 0.2), 0.8);
                let mut hand = rest.hand;
                hand[0] = hand[0].by(jar, c.from(0.02, 0.20), Vec3::new(-4.0, 2.0, -2.0)).by(give, c.from(0.25, 0.42), Vec3::new(-2.0, 5.0, -4.0)).by(shut, c.from(0.58, 0.74), Vec3::new(3.0, 0.0, -3.0)).by(hangs(c, 0), c.from(0.84, 1.0), Vec3::new(1.0, 0.0, -2.0));
                Stand { hand, sweet: c.from(0.20, 0.25) - c.from(0.74, 0.80), look: rest.look.lerp(end(&hand[0]), c.over(0.05, 0.16, 0.36, 0.46)), ..rest }
            }
            HUSH => {
                let d = there(0.10, 0.9);
                let k = c.over(0.06, 0.30, 0.78, 1.0);
                let mut hand = rest.hand;
                if free {
                    hand[1] = hand[1].by(Tip::of(Vec3::new(-13.0, 52.0, -10.0), Vec3::new(0.08, 1.0, -0.2), Vec3::new(0.0, 0.2, -1.0), 0.0), k, Vec3::new(2.0, 0.0, -4.0));
                }
                Stand { hand, look: rest.look.lerp(c.eye.unwrap_or(Vec3::new(0.0, 52.0, -90.0)), k), loud: rest.loud * (1.0 - 0.8 * k), ..d }
            }
            OWN => {
                // it turns its ear round, and lays that to itself
                let d = there(0.0, 0.22);
                let on = c.over(0.22, 0.42, 0.84, 1.0);
                Stand { ear: 180.0 * on, out: [0.0, 2.6 * hump(c.from(0.2, 0.46)) + 1.5 * on + 2.6 * hump(c.from(0.82, 1.0)) * 0.6, 0.0], loud: 0.6 + 0.4 * c.over(0.36, 0.44, 0.84, 0.94), own: c.over(0.34, 0.40, 0.86, 0.96), look: rest.look.lerp(Vec3::new(0.0, d.hoop, -13.0), on), ..d }
            }
            DRUMS => {
                // (it looks round to it by its own right. Straight up it would have to turn over)
                let k = c.over(0.06, 0.24, 0.5, 0.7);
                Stand { loud: 0.6 + 0.5 * c.over(0.0, 0.1, 0.8, 1.0), look: rest.look.lerp(DRUM, k) + Vec3::X * 26.0 * hump(k), ..there(0.10, 0.94) }
            }
            TAKE | PULL | MEASURE | WRITE | LET => {
                let again = b.arg & 1 > 0;
                // ---- their shoulders, from behind; how far they have been pulled up; the rule on their head; and what is written down
                let on = |i: usize, back: f32| {
                    let x = if i == 0 { 1.0 } else { -1.0 };
                    Tip::of(Vec3::new(x * (l.shoulder[0] - 0.6), (n.y + 3.4 - l.shoulder[1]).min(59.0) + 1.2 * back, 7.0 + 1.2 * back), Vec3::new(-x * 0.10, -0.24, -1.0), Vec3::new(x * 0.10, -1.0, 0.2), 0.18 + 0.3 * back)
                };
                let (has, pulled, down) = match b.what {
                    TAKE => (c.from(0.10, 0.74), 0.0, 0.0),
                    PULL => (1.0, c.from(0.06, 0.50) + 0.16 * hump(c.from(0.56, 0.80)), 0.0),
                    MEASURE if b.arg & 2 > 0 => (1.0, 1.0, 1.0 - 0.45 * c.over(0.04, 0.36, 0.40, 0.70) - 0.05 * hump(c.from(0.72, 0.84))),
                    MEASURE => (1.0, 1.0, c.from(0.04, 0.56) - 0.06 * hump(c.from(0.60, 0.74))),
                    WRITE => (1.0, 1.0, 1.0),
                    _ => (1.0 - c.from(0.40, if again { 0.86 } else { 1.0 }), 1.0 - c.from(0.10, 0.44), 1.0 - c.from(0.0, 0.5)),
                };
                let mut hand = rest.hand;
                if free {
                    for i in 0..2 {
                        hand[i] = hangs(c, i).past(midway(i), on(i, pulled), has, Vec3::new(0.0, 6.0, 3.0));
                    }
                }
                let crown = n.y + l.head[0] + 0.9 + 0.3 * pulled;
                let mut d = Stand { hand, sag: (rest.sag + if b.what == LET { 0.45 * hump(c.from(0.10, 0.9)) } else { 0.0 }) * (1.0 - pulled) - 0.25 * pulled, lean: 2.4 * pulled * hump(if b.what == PULL { c.from(0.06, 0.9) } else { 0.0 }), rod: rest.rod + (crown - rest.rod) * down, look: rest.look, ..rest };
                if b.what == PULL && free && !again && l.shoulder[0] < 9.0 {
                    // (a finger under the chin, and up. It does not get round the broadest of them)
                    let k = c.over(0.30, 0.58, 0.76, 1.0);
                    d.hand[1] = d.hand[1].by(Tip::of(n + Vec3::new(-7.4, -4.0, -l.head[1] * 0.5 - 1.4), Vec3::new(0.86, 0.5, 0.05), Vec3::new(-0.4, 0.9, 0.0), 0.10), k, Vec3::new(-8.0, 1.0, -4.0));
                    d.lean += 1.6 * k;
                }
                if b.what == WRITE {
                    // with the red one. It moistens the tip of it on nothing; and draws a line, and there is one like it there already
                    let y = tall(l);
                    let take = Tip::of(PENCILS + Vec3::new(6.0, 2.6, 2.4), Vec3::new(-0.9, -0.3, -0.4), Vec3::new(-0.1, 0.3, -1.0), 0.8);
                    let at = |k: f32| Tip::of(Vec3::new(JAMB.x + 9.0 - 4.6 * k, y - 1.0, JAMB.z - 3.4), Vec3::new(-1.0, 0.18, 0.06), Vec3::new(-0.1, 0.1, 1.0), 0.8);
                    if free {
                        d.hand[1] = on(1, 1.0).by(take, c.from(0.04, 0.26), Vec3::new(-6.0, 4.0, -8.0)).to(at(0.0), c.from(0.30, 0.46)).to(at(1.0), c.from(0.50, 0.66)).to(take, c.from(0.70, 0.84)).by(on(1, 1.0), c.from(0.86, 1.0), Vec3::new(-6.0, 4.0, -8.0));
                    }
                    d.pencil = c.over(0.26, 0.30, 0.82, 0.86) * free as u8 as f32;
                    d.mark = if free { 1.0 - c.over(0.0, 0.10, 0.50, 0.66) } else { 1.0 };
                    d.look = rest.look.lerp(Vec3::new(JAMB.x + 2.0, y, JAMB.z), c.over(0.16, 0.36, 0.80, 0.98));
                }
                d
            }
            DUST => {
                // and there was something on their shoulder
                let i = (b.arg & 1) as usize;
                let x = if i == 0 { 1.0 } else { -1.0 };
                let k = c.over(0.06, 0.30, 0.76, 1.0);
                let stroke = (c.since() * 6.4).sin() * c.over(0.30, 0.36, 0.66, 0.72);
                let on = Tip::of(Vec3::new(x * (l.shoulder[0] + 1.8 + 1.8 * stroke), (n.y + 3.0 - l.shoulder[1]).min(59.0) + 0.8 * stroke.abs(), 6.4), Vec3::new(-x * 0.2, -0.16, -1.0), Vec3::new(-x * 0.2, -1.0, 0.1), 0.06);
                let mut hand = rest.hand;
                hand[i] = hand[i].past(midway(i), on, k, Vec3::new(0.0, 6.0, 3.0));
                Stand { hand, look: rest.look.lerp(on.at, k), ..rest }
            }
            _ => rest,
        }
    }
    /// Where the pencil hangs, on its string.
    const PENCILS: Vec3 = Vec3::new(-25.4, 47.0, -11.6);

    pub(super) fn pose(c: &Cue, j: &mut Joints) {
        let c = &lively(c);
        let l = load(c);
        let d = doing(c, l.as_ref());
        j.slide(PLATE, Vec3::Y * if l.is_some() { -0.35 } else { 0.0 });
        // ---- the hoop, and the three that go round in it
        j.slide(HOOP, Vec3::Y * (d.hoop - LOW));
        if let Some(l) = &l {
            let k = ((l.shoulder[0] + 9.4) / WIDE).clamp(1.0, 1.10);
            j.size(INNER, Vec3::new(k, 1.0, k)).size(HOOP, Vec3::new(1.0 + 0.5 * (k - 1.0), 1.0, 1.0 + 0.5 * (k - 1.0)));
        }
        j.turn(INNER, Vec3::Y, d.round);
        for (i, id) in [HAMMER[0], EAR[0], FINGER[0]].into_iter().enumerate() {
            j.slide(id, -way(120.0 * i as f32) * d.out[i]);
        }
        let side = |i: usize| Vec3::Y.cross(way(120.0 * i as f32));
        j.turn(HAMMER[1], side(0), -d.swing);
        j.turn(EAR[1], Vec3::Y, d.ear);
        // (it is curled up as long as nobody wants anything of it)
        let idle = 1.0 - (d.out[2].abs() / 1.5).min(1.0) * if matches!(c.beat.what, RISE | COUNT | MOUTH) { 1.0 } else { 0.0 };
        j.turn(FINGER[1], side(2), d.bent - 68.0 * ease(idle));
        // ---- the hands
        for i in 0..2 {
            let x = if i == 0 { 1.0 } else { -1.0 };
            stretch(j, ARM[i], RIGHT, d.hand[i].at, Vec3::new(x * 0.35, -0.55, 1.0));
            j.face(ARM[i][2], d.hand[i].turn, 1.0);
            j.turn(GRIP[i], Vec3::X, 62.0 * d.hand[i].shut);
        }
        // ---- the lamp. (It looks to the back as it is drawn. From there it is turned by way of straight down, for it never looks straight up)
        stretch(j, LAMP, STALK, d.lamp, Vec3::new(-1.0, 0.45, -0.2));
        let look = (d.look - j.pivot(LAMP[2])).normalize_or(Vec3::NEG_Y);
        j.face(LAMP[2], Quat::from_rotation_arc(Vec3::NEG_Y, look) * Quat::from_rotation_x(PI * 0.5), 1.0);
        // ---- the rule, the paper, and the end of that
        j.slide(ROD, Vec3::Y * (d.rod - 77.9));
        j.size(STRIP, Vec3::new(1.0, d.paper, 1.0)).slide(CURL, Vec3::Y * 10.0 * (1.0 - d.paper)).turn(CURL, Vec3::X, 7.0 * c.sway(0.23, 0.0) + 24.0 * (d.paper - 0.55));
        // ---- what it weighs. (It trembles a little before it knows)
        let kilos = l.as_ref().map_or(0.0, |l| l.kilos);
        j.turn(NEEDLE, Vec3::Z, 128.0 - 256.0 * (kilos / 420.0).min(1.0).powf(0.6) + 1.6 * c.sway(0.9, 0.0) * (kilos > 0.0) as u8 as f32);
        // ---- whatever is in a hand: a slip, the pencil, a sweet
        let tip = |i: usize| end(&d.hand[i]);
        let slit = Vec3::new(SLIT.x, SLIT.y - 1.0, SLIT.z + 0.1);
        let held = d.slip.clamp(0.0, 1.0);
        if held > 0.0 || matches!(c.beat.what, READS | FILE) {
            let free = l.as_ref().is_some_and(stands);
            // (it hangs from its fingers by the upper end; and is put on the spike, and is one of those)
            let from = match c.beat.what { READS => c.from(0.21, 0.40), FILE => 1.0, _ => 0.0 } * free as u8 as f32;
            let home = if c.is(FILE) { c.from(0.72, 1.0) } else { 0.0 };
            let at = slit.lerp(tip(0) + Vec3::Y * 5.6, from).lerp(slit, home);
            j.slide(SLIP, at - slit).size(SLIP, Vec3::splat((held * free as u8 as f32).max(0.001))).turn(SLIP, Vec3::Y, -24.0 * from * (1.0 - home)).turn(SLIP, Vec3::X, 5.0 * c.sway(0.5, 0.0) * from);
        } else {
            j.size(SLIP, Vec3::splat(0.001));
        }
        let hung = PENCILS;
        j.slide(PENCIL, (tip(1) - hung) * d.pencil).turn(PENCIL, Vec3::Z, 74.0 * d.pencil + 3.0 * c.sway(0.21, 0.0) * (1.0 - d.pencil));
        let o = JAR + Vec3::Y * 2.6;
        let much = d.sweet.clamp(0.0, 1.0);
        let go = if c.is(BRAVE) { 1.0 - c.from(0.82, 1.0) } else { 0.0 } * if c.is(BRAVE) { c.from(0.0, 0.20) } else { 0.0 };
        j.slide(SWEET, (tip(0) + Vec3::Y * 0.6 - o) * go).size(SWEET, Vec3::splat(much.max(0.001)));
        // ---- how tall they are
        j.slide(MARK, Vec3::Y * (l.as_ref().map_or(58.0, tall) - 58.0)).size(MARK, Vec3::new(d.mark.max(0.001), 1.0, 1.0));
        // ---- the drum: two strokes, and a rest. The more they are afraid, the less of a rest
        let (rate, soul) = l.as_ref().map_or((0.0, false), |l| (if l.awake { 1.0 + 1.1 * l.fear } else { 0.62 }, l.soul));
        let pace = if c.is(IDLE) { 1.0 / (0.4 * 2.4) } else { 1.0 };
        let (u, v) = ((c.t * rate * pace).fract(), (c.t * 0.7).fract());
        let theirs = hump(u / 0.12) + 0.6 * hump((u - 0.24) / 0.12);
        let beat = d.loud * if soul || d.own > 0.5 { theirs * (1.0 - d.own) + hump(v / 0.16) * d.own } else { 0.0 };
        j.turn(BEATER, Vec3::Y, -20.0 + 22.0 * beat).size(SKIN, Vec3::new(1.0, 1.0, 1.0 + 1.4 * beat));
    }

    pub(super) fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
        if hand != 0 {
            return None;
        }
        let c = &lively(c);
        let was = c.load.unwrap_or(Cargo::only_head());
        let l = usual(&was);
        let d = doing(c, Some(&l));
        // (they lean from the soles of their feet)
        let turn = Quat::from_rotation_x(d.lean.to_radians());
        let at = FEET + turn * (neck(&l) - FEET) - Vec3::Y * 1.5 * d.sag.max(-0.2);
        let mut h = Held::hung();
        if was.sort == Sort::Body {
            h.curl = 0.05 * d.sag.max(0.0);
            for i in [2usize, 3] {
                let s = Seat::LIMBS[i];
                if was.has(s) && stands(&l) {
                    // a shin that goes up goes round its knee
                    let k = d.kick[i - 2].to_radians();
                    let (half, x) = (l.leg * 0.5, s.side() * (l.hip[0] + 0.5));
                    let knee = Vec3::new(x, FEET.y + 3.0 + half, -1.0);
                    let foot = knee + Vec3::new(0.0, -half * k.cos(), 1.0 - (half + 1.0) * k.sin());
                    let from = l.socket(s);
                    h.at[i] = Some(from + (turn.inverse() * (foot - at) - from).clamp_length_max(l.leg * 0.99));
                }
            }
        }
        h.shake = match c.beat.what { MOUTH | READS => 0.10 * l.fear, KNEE => 0.0, _ => 0.05 * l.fear };
        Some(Grip { at: place(at, turn), held: h })
    }

    pub(super) fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        if c.full < 0.2 {
            return;
        }
        let c = &lively(c);
        let l = load(c);
        let d = doing(c, l.as_ref());
        let w = (d.look - d.lamp).normalize_or(Vec3::Z);
        out.push(Fx { what: Stuff::Glow, at: d.lamp + w * 5.0, way: Vec3::X * 62.0, much: if c.is(HEAR) { 0.35 } else { 0.7 }, hue: 0xFFEFD0 });
        if matches!(c.beat.what, RISE | MOUTH | COUNT) {
            let tip = way(240.0) * (WIDE - 8.7) + Vec3::Y * LOW;
            out.push(Fx { what: Stuff::Glow, at: j.point(FINGER[1], tip.into()), way: Vec3::X * 22.0, much: 0.6, hue: 0xFFFFFF });
        }
        if c.is(DUST) && c.k > 0.34 && c.k < 0.7 {
            out.push(Fx { what: Stuff::Dust, at: end(&d.hand[(c.beat.arg & 1) as usize]), way: Vec3::new(0.0, -8.0, -2.0), much: 0.25, hue: 0xC8C0B0 });
        }
    }
    pub(super) fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            RISE => &[Heard(0.03, "trolley", 0.25), Heard(0.30, "print_head", 0.2), Heard(0.62, "print_head", 0.2), Heard(0.90, "print_head", 0.2)],
            KNEE => &[Heard(0.05, "trolley", 0.2), Heard(0.51, "tock", 0.4), Heard(0.86, "print_head", 0.2)],
            ITSELF => &[Heard(0.245, "clink", 0.3), Heard(0.505, "clink", 0.4), Heard(0.92, "print_head", 0.2)],
            KNOCK => &[Heard(0.40, "tock", 0.35), Heard(0.57, "tock", 0.35), Heard(0.74, "tock", 0.35), Heard(0.90, "print_head", 0.2)],
            WARM => &[Heard(0.36, "wipe", 0.15), Heard(0.56, "wipe", 0.15)],
            HEAR => &[Heard(0.34, "skin_tap", 0.4), Heard(0.40, "skin_tap", 0.3), Heard(0.56, "skin_tap", 0.4), Heard(0.62, "skin_tap", 0.3), Heard(0.78, "skin_tap", 0.4)],
            COUNT => &[Heard(0.30, "tick", 0.25), Heard(0.41, "tick", 0.25), Heard(0.52, "tick", 0.25), Heard(0.63, "tick", 0.25), Heard(0.74, "tick", 0.25), Heard(0.85, "tick", 0.25), Heard(0.95, "print_head", 0.2)],
            MOUTH => &[Heard(0.26, "reach", 0.15), Heard(0.90, "print_head", 0.2)],
            READS => &[Heard(0.21, "tear_strip", 0.35), Heard(0.42, "page", 0.2)],
            FILE => &[Heard(0.62, "punch", 0.2)],
            BRAVE => &[Heard(0.20, "clink", 0.2), Heard(0.26, "page", 0.15), Heard(0.62, "porcelain", 0.2)],
            HUSH => &[Heard(0.10, "porcelain", 0.15)],
            OWN => &[Heard(0.24, "creak_brass", 0.2), Heard(0.42, "skin_tap", 0.35), Heard(0.70, "skin_tap", 0.35)],
            DRUMS => &[Heard(0.10, "skin_tap", 0.45), Heard(0.18, "skin_tap", 0.35), Heard(0.36, "skin_tap", 0.45), Heard(0.44, "skin_tap", 0.35), Heard(0.62, "skin_tap", 0.4), Heard(0.70, "skin_tap", 0.3)],
            TAKE => &[Heard(0.10, "reach", 0.2), Heard(0.72, "porcelain", 0.2)],
            PULL => &[Heard(0.10, "cloth", 0.25), Heard(0.44, "vertebra", 0.3)],
            MEASURE => &[Heard(0.05, "wire_run", 0.15), Heard(0.55, "tock", 0.35)],
            WRITE => &[Heard(0.52, "scribble", 0.35)],
            LET => &[Heard(0.05, "wire_run", 0.12), Heard(0.42, "cloth", 0.2)],
            DUST => &[Heard(0.34, "brush_stroke", 0.2), Heard(0.50, "brush_stroke", 0.2)],
            _ => &[],
        }
    }
}
pub use jaws::diagnostic_frame;

// ================================================================================================ the post

/// The post. It is a lamp, such as one's grandmother had; somebody has put a shawl round it.
mod nurse {
    use super::*;

    // ---- the joints: the neck and the shade; two arms, that are stuffed; a thinner one with springs, that has the end of the cord, and the four lips of
    // that; the cord itself, piece by piece; what is in the bottle; and the middle one of the cushions
    pub(super) const NECK: u8 = 1;
    pub(super) const SHADE: u8 = 2;
    pub(super) const ARM: [[u8; 3]; 2] = [[3, 4, 5], [6, 7, 8]];
    pub(super) const SPRUNG: [u8; 3] = [9, 10, 11];
    pub(super) const LIP: u8 = 12;
    pub(super) const CORD: u8 = 16;
    pub(super) const MILK: u8 = 24;
    pub(super) const PAT: u8 = 25;
    const PARTS: usize = 8;

    /// Where the soles go; where the neck of it begins, and the shade hangs.
    pub(super) const FEET: Vec3 = Vec3::new(0.0, 1.8, -3.0);
    pub(super) const NAPE: Vec3 = Vec3::new(0.0, 62.0, 8.6);
    pub(super) const HANGS: Vec3 = Vec3::new(0.0, 78.6, -4.8);
    /// Its arm to their right, and the one with the springs: the shoulder, the elbow, the wrist. (Both lengths of each are the same, or it would turn over.)
    pub(super) const RIGHT: [Vec3; 3] = [Vec3::new(5.4, 49.5, 7.4), Vec3::new(10.5548, 35.6147, 9.7722), Vec3::new(9.2, 21.6, 4.6)];
    pub(super) const THIN: [Vec3; 3] = [Vec3::new(-6.4, 22.0, 8.4), Vec3::new(-10.1067, 10.7018, 1.7991), Vec3::new(-10.4, 23.0, -4.0)];
    /// The mouth of the bottle: there the cord begins. So long is a piece of it as it is drawn.
    pub(super) const TEAT: Vec3 = Vec3::new(-9.4, 50.8, 8.6);
    const PIECE: f32 = 6.0;

    fn arm(i: usize) -> [Vec3; 3] {
        RIGHT.map(|p| if i == 0 { p } else { p * Vec3::new(-1.0, 1.0, 1.0) })
    }

    pub fn charging_post(m: &mut M, s: &Look, f: f32) {
        let c = Coat::of(s);
        let k = c.k;
        let on = f > 0.2;
        let cloth = if s.tier == 0 { hx(0xA89C84) } else if k.kuro { hx(0x9A94A8) } else { hx(0xF0EADC) };
        // ---- the foot of it. It is warm where one stands
        m.taper([0.0, 0.0, 0.0], [0.0, 1.5, 0.0], [25.8, 25.8], [22.4, 22.4], 0.0, k.joint, W);
        for q in LR {
            m.b(q * 3.6, 1.5, -3.4, 4.2, 0.3, 9.4, "rubber");
        }
        if on {
            m.glow(0.0, 1.5, 3.4, 11.0, 0.24, 1.8, if k.kuro { "lamp_white" } else { "lamp_warm" }, if k.kuro { c.neon } else { W });
        }
        m.taper([0.0, 1.5, 8.2], [0.0, 21.6, 8.2], [15.6, 8.8], [9.6, 7.2], 0.0, c.shell, c.white);
        m.b(0.0, 15.0, 8.2, 12.4, 1.2, 8.4, c.trim);
        m.pic(0.0, 7.2, 3.9, 6.4, 3.2, [10.0, 0.0, 0.0], "label", hx(0xE8DCC0));
        // ---- a back; and cushions, for theirs
        chine(m, 6, 1.5, k.bone, k.tint, |t| Vec3::new(0.0, 20.0 + 42.0 * t, 8.4 + 0.6 * (t * PI).sin()), |_| Vec3::Z);
        let pad = |m: &mut M, y: f32, h: f32| {
            let from = m.q.len();
            m.taper([0.0, y, 4.9], [0.0, y + h * 0.5, 4.8], [8.0, 3.4], [9.8, 4.8], 0.0, "ticking", cloth);
            m.taper([0.0, y + h * 0.5, 4.8], [0.0, y + h, 4.9], [9.8, 4.8], [8.0, 3.4], 0.0, "ticking", cloth);
            striped(m, from);
            m.b(0.0, y + h * 0.5 - 0.5, 2.3, 1.0, 1.0, 0.3, c.trim);
        };
        pad(m, 22.4, 11.6);
        pad(m, 47.0, 11.6);
        m.joint(PAT, [0.0, 40.4, 5.0], |m| pad(m, 34.4, 12.2));
        // ---- the shawl
        let wool = s.one(7200, &[hx(0x8A4A50), hx(0x5A6E58), hx(0x4E5E78), hx(0xA08A5A), hx(0x6E5670)]).lerp(hx(0x808080), if s.tier == 0 { 0.4 } else { 0.1 });
        for q in LR {
            // (in triangles, each with a fourth corner on one of its sides: a sheet that is not flat has another fold behind than in front)
            let p = |x: f32, y: f32, z: f32| Vec3::new(q * x, y, z);
            let (n, u, o, b, l) = (p(0.0, 61.0, 11.2), p(3.2, 60.6, 6.6), p(7.8, 50.0, 8.6), p(5.6, 42.4, 12.4), p(0.0, 37.0, 12.8));
            let (over, front) = (p(4.8, 51.0, 3.6), p(6.8, 43.0, 5.0));
            for (a, b, c, wear) in [(n, u, o, 1.0), (n, o, b, 0.97), (n, b, l, 0.92), (u, over, o, 1.06), (over, front, o, 1.02)] {
                m.film([a.into(), b.into(), c.into(), ((a + c) * 0.5).into()], "knit", wool.scale(wear));
            }
            m.film([[q * 5.6, 43.6, 4.4], [q * 5.9, 39.6, 4.6], [q * 7.4, 39.4, 5.2], [q * 6.9, 43.0, 5.0]], "knit", wool.scale(0.86));
        }
        shade(m, s, &c, on);
        // ---- the bottle, neck down. It is not milk
        let o = TEAT + Vec3::Y * 1.2;
        m.horn(&[[-1.0, 62.6, 9.0], [-5.6, 66.4, 9.2], [-9.4, 66.0, 8.6], [-9.4, 63.6, 8.6]], &[0.8, 0.6, 0.5, 0.7], 4, c.trim, c.gilt);
        m.lathe(o.into(), [0.0, 1.0, 0.0], &[[0.9, 0.0], [1.1, 1.4], [2.7, 3.2], [2.7, 10.4], [1.2, 12.0]], 7, "glass", hx(0xE0ECE8));
        for y in [3.6f32, 9.6] {
            m.lathe((o + Vec3::Y * y).into(), [0.0, 1.0, 0.0], &[[2.85, 0.0], [2.85, 0.7]], 7, c.trim, c.gilt);
        }
        m.joint(MILK, (o + Vec3::Y * 3.0).into(), |m| {
            m.glow = on;
            m.round((o + Vec3::Y * 3.0).into(), (o + Vec3::Y * 10.0).into(), 2.3, 2.3, 6, if on { "milk" } else { "glass_dark" }, if on { if k.kuro { c.neon.lerp(W, 0.5) } else { hx(0xFFF0C4) } } else { W });
            m.glow = false;
        });
        for i in 0..2 {
            stuffed(m, &c, i, cloth);
        }
        thin(m, &c);
        for i in 0..PARTS {
            let p = TEAT - Vec3::Y * PIECE * i as f32;
            m.joint(CORD + i as u8, p.into(), |m| m.round((p + Vec3::Y * 0.3).into(), (p - Vec3::Y * (PIECE + 0.3)).into(), 1.0, 1.0, 5, "wax", if k.kuro { hx(0xA898B8) } else { hx(0xE8B8A8) }.scale(if i % 2 == 0 { 1.0 } else { 0.90 })));
        }
    }

    /// The stripes of the stuff are closer together than those of the picture of it.
    fn striped(m: &mut M, from: usize) {
        for q in &mut m.q[from..] {
            q.uv = q.uv.map(|v| v * 1.8);
        }
    }

    /// A lamp shade, pleated, with a fringe. It hangs over them on a neck that bends.
    fn shade(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        let (a, z) = (NAPE, HANGS);
        let bend = |t: f32| { let u = 1.0 - t; a * u * u * u + Vec3::new(0.0, 76.0, 10.6) * 3.0 * u * u * t + Vec3::new(0.0, 84.4, 2.4) * 3.0 * u * t * t + (z + Vec3::Y * 1.0) * t * t * t };
        m.joint(NECK, a.into(), |m| {
            chine(m, 5, 1.4, k.bone, k.tint, bend, |t| { let d = bend(t + 0.02) - bend(t - 0.02); Vec3::new(0.0, -d.z, d.y) });
            m.joint(SHADE, z.into(), |m| {
                let silk = if k.kuro { hx(0x3A3444) } else { s.one(7210, &[hx(0xD8A890), hx(0xC8B070), hx(0xA8B898), hx(0xC898A8), hx(0xE0D4B8)]) }.lerp(hx(0x8A8478), if s.tier == 0 { 0.5 } else { 0.0 });
                m.round([z.x, z.y + 2.4, z.z], [z.x, z.y + 0.8, z.z], 0.7, 1.6, 6, c.trim, c.gilt);
                m.lathe(z.into(), [0.0, 1.0, 0.0], &[[7.2, -5.2], [5.0, -1.0], [2.0, 1.0]], 10, "cloth_rib", silk);
                m.glow = on;
                m.lathe(z.into(), [0.0, 1.0, 0.0], &[[1.8, 0.8], [4.8, -1.1], [7.0, -5.1]], 10, if on { "lamp_warm" } else { "glass_dark" }, if on { c.lamp } else { W });
                m.glow = false;
                let at = |i: usize, r: f32, y: f32| { let (n, e) = (i as f32 / 10.0 * TAU).sin_cos(); [z.x + n * r, z.y + y, z.z + e * r] };
                for i in 0..10 {
                    m.film([at(i, 7.25, -5.0), at(i, 7.4, -6.8 - 0.3 * (i % 3) as f32), at(i + 1, 7.4, -6.9), at(i + 1, 7.25, -5.0)], "rope", silk.scale(1.12));
                }
            });
        });
    }

    /// An arm with nothing in it but horsehair. It has a hand such as dolls have.
    fn stuffed(m: &mut M, c: &Coat, i: usize, cloth: Rgb) {
        let [a, b, w] = arm(i);
        let linen = cloth.lerp(hx(0xF4E4CC), 0.6);
        m.joint(ARM[i][0], a.into(), |m| {
            let from = m.q.len();
            m.horn(&[a.into(), a.lerp(b, 0.3).into(), b.into()], &[1.5, 2.1, 1.6], 5, "ticking", cloth);
            striped(m, from);
            m.joint(ARM[i][1], b.into(), |m| {
                // (a patch, where the elbow was through)
                m.round((b - Vec3::X * 1.5).into(), (b + Vec3::X * 1.5).into(), 1.8, 1.8, 6, "leather", c.hide);
                let from = m.q.len();
                m.horn(&[b.into(), b.lerp(w, 0.35).into(), w.into()], &[1.5, 1.9, 1.2], 5, "ticking", cloth);
                striped(m, from);
                m.joint(ARM[i][2], w.into(), |m| {
                    m.round([w.x, w.y + 0.9, w.z], [w.x, w.y - 0.5, w.z], 1.5, 1.5, 6, c.trim, c.gilt);
                    m.taper([w.x, w.y - 0.2, w.z], [w.x, w.y - 5.4, w.z], [2.6, 2.0], [3.8, 1.6], 0.0, "cloth", linen);
                    m.taper([w.x, w.y - 5.3, w.z], [w.x, w.y - 7.0, w.z], [3.8, 1.6], [2.0, 0.9], 0.0, "cloth", linen);
                    let q = if i == 0 { 1.0 } else { -1.0 };
                    m.taper([w.x - q * 1.2, w.y - 1.6, w.z], [w.x - q * 3.4, w.y - 3.6, w.z - 0.4], [1.8, 1.5], [1.0, 1.0], 0.0, "cloth", linen.scale(0.95));
                });
            });
        });
    }

    /// The other one: two rods and a spring, and two rods and a spring. What it has at the end of it is soft.
    fn thin(m: &mut M, c: &Coat) {
        let k = c.k;
        let [a, b, w] = THIN;
        let rods = |m: &mut M, a: Vec3, b: Vec3| {
            let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
            for q in LR {
                m.bar((a + side * q * 0.8).into(), (b + side * q * 0.7).into(), 0.45, "brushed", W);
            }
            let up = side.cross(b - a).normalize_or(Vec3::Y);
            let v: Vec<[f32; 3]> = (0..=6).map(|i| (a.lerp(b, 0.12 + 0.09 * i as f32) + up * if i == 0 || i == 6 { 0.0 } else if i % 2 == 0 { 0.7 } else { -0.7 }).into()).collect();
            m.horn(&v, &[0.24], 3, c.trim, c.gilt);
        };
        m.round([a.x - 0.4, a.y - 1.6, a.z], [a.x - 0.4, a.y + 0.6, a.z], 1.7, 1.3, 6, k.joint, W);
        m.joint(SPRUNG[0], a.into(), |m| {
            rods(m, a, b);
            m.joint(SPRUNG[1], b.into(), |m| {
                m.round((b - Vec3::X * 1.1).into(), (b + Vec3::X * 1.1).into(), 0.9, 0.9, 6, c.trim, c.gilt);
                rods(m, b, w);
                // ---- (it points down, as it is drawn)
                m.joint(SPRUNG[2], w.into(), |m| {
                    let skin = if k.kuro { hx(0xB09AC0) } else { hx(0xE89C8C) };
                    m.round([w.x, w.y + 3.2, w.z], [w.x, w.y - 0.2, w.z], 1.1, 1.7, 6, "wax", skin.scale(0.94));
                    m.lathe(w.into(), [0.0, -1.0, 0.0], &[[1.7, 0.0], [2.4, 1.1], [1.4, 0.8]], 6, "wax", skin);
                    m.round([w.x, w.y - 0.4, w.z], [w.x, w.y - 1.8, w.z], 0.5, 0.35, 5, c.trim, c.gilt);
                    for i in 0..4 {
                        let d = Quat::from_rotation_y(i as f32 * PI * 0.5) * Vec3::NEG_Z;
                        let p = w + d * 1.5 - Vec3::Y * 0.9;
                        let flat = |x: f32, y: f32| if i % 2 == 0 { [x, y] } else { [y, x] };
                        m.joint(LIP + i as u8, p.into(), |m| m.taper(p.into(), (p - Vec3::Y * 2.5 + d * 0.3).into(), flat(2.5, 0.9), flat(1.4, 0.6), 0.0, "wax", skin.scale(1.08)));
                    }
                });
            });
        });
    }
    // ------------------------------------------------------------------------------------ what it does

    // ---- it feeds them
    const FOLD: u8 = 1;
    const SEEK: u8 = 2;
    const FIND: u8 = 3;
    const DRINK: u8 = 4;
    const LOOKS: u8 = 5;
    const LAST: u8 = 6;
    const DONE: u8 = 7;
    const WIND: u8 = 8;
    const LOOSE: u8 = 9;
    // ---- it lets them go
    const HUG: u8 = 10;
    const OPEN: u8 = 11;
    const AGAIN: u8 = 12;
    const NOSE: u8 = 13;
    const TUCK: u8 = 14;
    const SINK: u8 = 15;

    fn of_use(l: &Cargo) -> bool {
        matches!(l.sort, Sort::Body | Sort::Head)
    }
    fn stands(l: &Cargo) -> bool {
        l.sort == Sort::Body && (l.has(Seat::LegL) || l.has(Seat::LegR))
    }
    /// `Beat::arg` of whatever has to do with the bottle: how full that is when it begins and when it is over, in eighths.
    fn sips(from: u8, to: u8) -> u8 {
        from << 4 | to
    }
    fn charge(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let who = l.soul;
        let mut v = vec![];
        if who {
            v.push(Beat::of(FOLD, 0, r.range(2.0, 2.6)));
        }
        v.push(Beat::of(SEEK, r.below(2) as u8, if who { r.range(2.6, 3.6) } else { r.range(1.4, 2.0) }));
        v.push(Beat::of(FIND, 0, if who { r.range(1.8, 2.4) } else { r.range(1.0, 1.4) }));
        // as slowly as it takes. Now and then it stops, and has a look whether they are asleep
        let n = if who { 3 + r.below(2) as u8 } else { 1 + r.below(3) as u8 };
        let at = |i: u8| 8 - (i * 7 + n / 2) / n;
        for i in 0..n {
            v.push(Beat::of(DRINK, sips(at(i), at(i + 1)), if who { r.range(4.0, 6.2) } else { r.range(2.6, 3.6) }).does(Does::Charges).at(0.9));
            if i + 1 < n && r.chance(0.5) {
                v.push(Beat::of(LOOKS, sips(at(i + 1), at(i + 1)), r.range(2.2, 3.0)));
            }
        }
        if who {
            v.push(Beat::of(LAST, sips(1, 0), r.range(2.0, 2.6)));
        }
        v.push(Beat::of(DONE, sips(if who { 0 } else { 1 }, 1), r.range(1.9, 2.5)));
        if who && l.sort == Sort::Body {
            v.push(Beat::of(WIND, sips(1, 5), r.range(3.0, 3.8)));
        }
        v.push(Beat::of(LOOSE, sips(if who && l.sort == Sort::Body { 5 } else { 1 }, 8), r.range(2.0, 2.6)));
        v
    }
    fn let_go(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        if !l.soul {
            // (it slips, and has to be caught; and there might be something left in it)
            let mut v = vec![Beat::of(OPEN, 0, r.range(1.2, 1.6))];
            if r.chance(0.5) {
                v.push(Beat::of(AGAIN, 0, r.range(1.5, 2.0)));
            }
            if r.chance(0.5) {
                v.push(Beat::of(NOSE, 0, r.range(1.8, 2.4)));
            }
            v.push(Beat::of(SINK, 0, r.range(1.4, 1.9)));
            return v;
        }
        let mut v = vec![Beat::of(HUG, 0, r.range(1.9, 2.5)), Beat::of(OPEN, 0, r.range(1.5, 2.0))];
        for _ in 0..1 + r.chance(0.35) as u8 {
            if r.chance(0.7) {
                v.push(Beat::of(AGAIN, r.below(2) as u8, r.range(2.0, 2.6)));
            }
        }
        if r.chance(0.8) {
            v.push(Beat::of(NOSE, 0, r.range(2.4, 3.0)));
        }
        if r.chance(0.6) {
            v.push(Beat::of(TUCK, 0, r.range(2.0, 2.6)));
        }
        v.push(Beat::of(SINK, 0, r.range(1.8, 2.4)));
        v
    }
    pub(super) const WAYS: &[Way] = &[
        Way { calls: "charge", says: "It takes half a minute, or all night. It holds them meanwhile. It does not say how much there is left in the bottle.", plan: charge },
        Way { calls: "let go", says: "It does, in the end.", plan: let_go },
    ];
    pub(super) fn feels(b: &Beat) -> Touch {
        match b.what {
            FOLD | HUG | AGAIN => Touch::Held,
            SEEK | LOOKS | NOSE => Touch::Looked,
            FIND => Touch::Fitted(Seat::Torso),
            DRINK | LAST => Touch::Charged,
            WIND | TUCK => Touch::Mended,
            DONE | LOOSE | OPEN | SINK => Touch::LetGo,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------------------------------ how everything stands

    #[derive(Clone, Copy)]
    struct Stand {
        hand: [Tip; 2],
        /// which way its elbows go
        elbow: [Vec3; 2],
        /// how far it bows, degrees; what it has its shade turned to, and how far
        bow: f32,
        look: Vec3,
        keen: f32,
        /// the end of the cord: where, which way it points, and how far its lips are apart
        mouth: Vec3,
        way: Vec3,
        lips: f32,
        /// how much runs along the cord, and how full the bottle is
        flow: f32,
        milk: f32,
        pat: f32,
        /// how far it rocks them, degrees
        rock: f32,
    }
    impl Stand {
        fn to(self, o: Stand, k: f32) -> Stand {
            let f = |a: f32, b: f32| a + (b - a) * k;
            Stand {
                hand: [self.hand[0].to(o.hand[0], k), self.hand[1].to(o.hand[1], k)], elbow: [self.elbow[0].lerp(o.elbow[0], k), self.elbow[1].lerp(o.elbow[1], k)], bow: f(self.bow, o.bow), look: self.look.lerp(o.look, k), keen: f(self.keen, o.keen),
                mouth: self.mouth.lerp(o.mouth, k), way: self.way.lerp(o.way, k).normalize_or(Vec3::X), lips: f(self.lips, o.lips), flow: f(self.flow, o.flow), milk: f(self.milk, o.milk), pat: f(self.pat, o.pat), rock: f(self.rock, o.rock),
            }
        }
        /// The same, but its hands go round whatever is in between: so far out.
        fn round(self, o: Stand, k: f32, out: f32) -> Stand {
            let mut s = self.to(o, k);
            for i in 0..2 {
                s.hand[i].at += Vec3::new(if i == 0 { out } else { -out }, 0.0, -0.35 * out) * hump(k);
            }
            s
        }
    }
    fn usual(l: &Cargo) -> Cargo {
        if l.sort == Sort::Body && l.hip[1] > 8.0 && l.arm > 3.0 { *l } else { Cargo { half: Vec3::new(9.0, 21.0, 4.8), shoulder: [6.7, 3.2], hip: [2.9, 17.6], arm: 15.6, leg: 21.6, ..*l } }
    }
    fn load(c: &Cue) -> Option<Cargo> {
        c.load.or(c.seats[0].here.then(|| Cargo { fear: c.seats[0].fear, awake: c.seats[0].awake > 0.5, ..Cargo::only_head() })).map(|l| usual(&l))
    }
    /// The end of their neck. A head has nothing to stand on, and lies in its arms, as one holds something that is a few days old.
    fn neck(l: &Cargo) -> Vec3 {
        if l.sort == Sort::Body { FEET + Vec3::Y * l.long() } else { Vec3::new(0.0, 37.0, -9.6) }
    }
    fn face(l: &Cargo) -> Vec3 {
        neck(l) + Vec3::new(0.0, 0.55 * l.head[0], -0.4 * l.head[1])
    }
    /// Where it goes in: the end of the cord there, and which way it points.
    fn navel(l: &Cargo) -> (Vec3, Vec3) {
        if l.sort != Sort::Body {
            let way = Vec3::new(0.86, 0.42, 0.28).normalize();
            return (neck(l) + Vec3::new(-3.4, -0.4, -0.6) - way * 3.2, way);
        }
        let way = Vec3::new(0.40, 0.10, 0.92).normalize();
        (neck(l) + Vec3::new(-0.4, -0.86 * l.hip[1], -0.90 * l.half.z) - way * 3.3, way)
    }
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 72.0) / 60.0).clamp(0.0, 1.0)))
    }
    fn mirrored(i: usize, v: Vec3) -> Vec3 {
        if i == 0 { v } else { v * Vec3::new(-1.0, 1.0, 1.0) }
    }
    /// Round them, one hand over the other, in front of them.
    fn holds(l: &Cargo, i: usize, tight: f32) -> Tip {
        let n = neck(l);
        if l.sort == Sort::Body {
            let over = if i == 0 { 0.0 } else { 1.3 };
            Tip::of(n + mirrored(i, Vec3::new(3.4 - 1.2 * tight, 0.0, 0.0)) + Vec3::new(0.0, -0.50 * l.hip[1] - 1.7 * over, -l.half.z - 1.6 - over + 0.5 * tight), mirrored(i, Vec3::new(-1.0, -0.10, 0.10)), Vec3::new(0.0, 0.0, 1.0), 0.0)
        } else {
            // (under the neck of it, one palm in the other)
            let over = if i == 0 { 0.0 } else { -1.8 };
            Tip::of(n + mirrored(i, Vec3::new(5.6, 0.0, 0.0)) + Vec3::new(0.0, -1.4 + over, 0.6), mirrored(i, Vec3::new(-1.0, 0.04, -0.10)), Vec3::Y, 0.0)
        }
    }
    /// Which way its elbows go meanwhile: over their shoulders, from behind; and under the arms of whoever is too tall for that.
    fn over(l: &Cargo, i: usize) -> Vec3 {
        let k = if l.sort == Sort::Body { ease(((48.0 - neck(l).y + l.shoulder[1]) / 4.0).clamp(0.0, 1.0)) } else { 0.0 };
        mirrored(i, Vec3::new(1.0, -0.08, 0.10).lerp(Vec3::new(0.62, 0.60, -0.62), k))
    }
    fn hangs(c: &Cue, i: usize) -> Tip {
        let late = 0.31 * i as f32;
        Tip::of(arm(i)[2] + Vec3::new(0.4 * c.sway(0.14, late), 0.4 * c.sway(0.24, late), 0.7 * c.sway(0.11, late + 0.2)), Vec3::new(0.0, -1.0, 0.05 * c.sway(0.11, late)), Vec3::new(0.0, 0.0, -1.0), 0.0)
    }
    fn rests(c: &Cue, l: Option<&Cargo>) -> Stand {
        let e = near(c);
        let down = |i: usize| mirrored(i, Vec3::new(0.35, -0.1, 1.0));
        let breath = c.sway(0.26, 0.0);
        let Some(l) = l else {
            // ---- nobody. It has its arms as if there were somebody in them, very small, and rocks that, and feeds it
            let slow = c.sway(0.21, 0.0);
            let lap = Vec3::new(1.5 * slow, 34.0 + 0.5 * slow * slow, -7.6);
            let cradle = Stand {
                hand: std::array::from_fn(|i| Tip::of(lap + mirrored(i, Vec3::new(5.4, 0.0, 0.0)) + Vec3::new(0.0, if i == 0 { -0.6 } else { -2.6 }, if i == 0 { 0.4 } else { -0.8 }), mirrored(i, Vec3::new(-1.0, 0.10, -0.15)), Vec3::Y, 0.0)),
                elbow: std::array::from_fn(|i| mirrored(i, Vec3::new(1.0, -0.55, 0.25))),
                bow: 30.0 + 2.0 * slow, look: lap, keen: 0.85, mouth: lap + Vec3::new(-7.0, 5.2, -1.4), way: Vec3::new(0.86, -0.50, 0.12).normalize(), lips: 0.5 + 0.3 * c.sway(0.34, 0.0), flow: 0.7, milk: 1.0, pat: 0.0, rock: 0.0,
            };
            // ---- somebody comes. It straightens up, and opens its arms; and the end of the cord goes and finds out who it is
            let you = c.eye.unwrap_or(Vec3::new(0.0, 50.0, -90.0));
            let to = Vec3::new((you.x * 0.25).clamp(-6.0, 6.0) - 3.0, 33.0 + 1.4 * c.sway(0.31, 0.0), (you.z + 12.0).clamp(-19.0, -12.0));
            let sniff = Vec3::new(1.8 * c.sway(0.23, 0.2), 1.2 * c.sway(0.37, 0.0), 0.8 * c.sway(0.5, 0.0));
            let greets = Stand {
                hand: std::array::from_fn(|i| Tip::of(mirrored(i, Vec3::new(12.6, 38.0 + 0.7 * c.sway(0.2, 0.2 * i as f32), -8.0)), mirrored(i, Vec3::new(-0.10, 0.16, -1.0)), mirrored(i, Vec3::new(-0.8, 0.6, 0.1)), 0.0)),
                elbow: std::array::from_fn(|i| mirrored(i, Vec3::new(0.55, -0.9, 0.3))),
                bow: 1.0 + 2.0 * c.sway(0.13, 0.0), look: you, keen: 0.8, mouth: to + sniff, way: (Vec3::new(you.x, 36.0, you.z) - to).normalize_or(Vec3::NEG_Z), lips: 0.6 + 0.4 * c.sway(0.8, 0.0), flow: 0.4, ..cradle
            };
            return cradle.round(greets, e, 4.0);
        };
        // ---- somebody. Whoever is asleep, or has nothing to stand on, is held all the time; and the others have the end of the cord in their hand, like the nose of a calf
        let n = neck(l);
        let carried = !l.awake || !stands(l);
        let hand = n + l.socket(Seat::ArmL) + Vec3::new(-0.8, -l.arm - 1.6, -0.8);
        let glance = e * ease((2.6 * c.sway(0.07, 0.0) - 1.3).clamp(0.0, 1.0));
        let them = face(l);
        let voice = c.voice.max(c.seats[0].voice);
        Stand {
            hand: std::array::from_fn(|i| if carried { holds(l, i, 0.2 + 0.12 * breath) } else { hangs(c, i) }),
            elbow: std::array::from_fn(|i| if carried { over(l, i) } else { down(i) }),
            bow: bows(l) * (0.44 + 0.06 * breath) * if carried { 1.8 } else { 1.0 } + 3.0 * voice, look: them.lerp(c.eye.unwrap_or(them), glance), keen: 0.7,
            mouth: if l.sort == Sort::Body { hand + Vec3::new(-0.4, -3.6 + 0.3 * breath, 0.4) } else { neck(l) + Vec3::new(-11.0, -6.0, 0.0) }, way: Vec3::new(0.14, 0.95, -0.25).normalize(), lips: 0.45 + 0.35 * c.sway(0.21, 0.3), flow: 0.25, milk: 1.0, pat: 0.0, rock: if carried { 1.2 * c.sway(0.21, 0.0) } else { 0.0 },
        }
    }
    /// How far it can bow to them without hitting their head.
    fn bows(l: &Cargo) -> f32 {
        (29.0 - 1.9 * (neck(l).y + l.head[0] - 57.0)).clamp(-4.0, 32.0)
    }

    fn doing(c: &Cue, l: Option<&Cargo>) -> Stand {
        let rest = rests(c, l);
        let Some(l) = l else { return rest };
        let b = c.beat;
        if c.is(IDLE) {
            return rest;
        }
        let who = l.soul;
        let (from, to) = ((b.arg >> 4) as f32 / 8.0, (b.arg & 15) as f32 / 8.0);
        let (at, way) = navel(l);
        let them = face(l);
        // (what is not there any more is held, so that it does not fall over, and that is all)
        let tight = if who { 0.55 + 0.45 * l.fear } else { 0.2 };
        let rocks = 2.6 * (c.t * 0.24 * TAU).sin() * if who { 1.0 } else { 0.0 };
        let held = Stand { hand: std::array::from_fn(|i| holds(l, i, tight)), elbow: std::array::from_fn(|i| over(l, i)), bow: if who { bows(l) } else { rest.bow }, look: them, keen: 0.8, ..rest };
        let full = |s: Stand| Stand { milk: from + (to - from) * c.k, ..s };
        let feeds = Stand { mouth: at, way, lips: 0.0, rock: rocks, ..held };
        match b.what {
            FOLD => {
                // round them, from both sides; the shade comes down; and it holds them a little tighter, and lets them have some air again
                let d = rest.round(held, c.from(0.06, 0.72), if l.awake && stands(l) { 9.0 } else { 0.0 });
                let squeeze = hump(c.from(0.70, 1.0));
                Stand { hand: std::array::from_fn(|i| Tip { at: d.hand[i].at + Vec3::Z * 0.7 * squeeze, ..d.hand[i] }), bow: d.bow + 1.5 * squeeze, ..d }
            }
            SEEK => {
                // out of their hand; and over the hip, and up along the ribs, and down again. It is never where it was
                let n = neck(l);
                let side = -(l.hip[0] + 4.6);
                let (hip, ribs) = if l.sort == Sort::Body {
                    (n + Vec3::new(side - 3.0, -1.02 * l.hip[1], -l.half.z - 4.0), n + Vec3::new(side * 0.7, -0.44 * l.hip[1] - 3.0, -l.half.z - 5.4))
                } else {
                    (n + Vec3::new(-9.0, -4.0, -4.0), n + Vec3::new(-8.6, 4.0, -5.0))
                };
                let (one, two) = if b.arg == 0 { (hip, ribs) } else { (ribs, hip) };
                let off = at - way * 4.4;
                let d = if who { held } else { Stand { hand: rest.hand, elbow: rest.elbow, ..held } };
                let k = |a: f32, z: f32| c.from(a, z);
                let mouth = rest.mouth.lerp(one, k(0.02, 0.26)).lerp(two, k(0.34, 0.56)).lerp(off, k(0.64, 0.92));
                // (it goes round, and not through)
                let out = Vec3::new(-3.4, -1.0, -2.6) * hump(k(0.02, 0.26));
                let nose = Vec3::new(0.6 * (c.since() * 8.0).sin(), 0.7 * (c.since() * 6.1).cos(), 0.5 * (c.since() * 11.0).sin()) * c.over(0.1, 0.2, 0.85, 0.95);
                let look = rest.way.lerp(Vec3::new(0.62, 0.1, 0.78), k(0.02, 0.26)).lerp(Vec3::new(0.3, if b.arg == 0 { 0.4 } else { -0.4 }, 0.9), k(0.34, 0.56)).lerp(way, k(0.64, 0.92)).normalize_or(way);
                Stand { mouth: mouth + out + nose, way: look, lips: 0.5 + 0.5 * (c.since() * 7.0).sin() * c.over(0.1, 0.2, 0.9, 1.0), look: them.lerp(mouth, 0.7 * c.over(0.1, 0.24, 0.8, 0.96)), rock: rocks * c.from(0.0, 0.3), flow: 0.25, ..d }
            }
            FIND => {
                // round it, and round it; and in; and then one can see that it is glad
                let a = c.since() * 5.6;
                let round = (1.0 - c.from(0.40, 0.54)) * c.from(0.0, 0.12);
                let off = at - way * 4.4 * (1.0 - c.from(0.40, 0.58)) + Vec3::new(1.5 * a.cos(), 1.3 * a.sin(), 0.0) * round - way * 0.8 * hump(((c.k - 0.58) / 0.12).clamp(0.0, 1.0));
                let glad = c.over(0.62, 0.68, 0.86, 1.0);
                let d = if who { held } else { Stand { hand: rest.hand, elbow: rest.elbow, ..held }.to(held, c.from(0.5, 1.0)) };
                Stand { mouth: off + Vec3::new(0.35, 0.3, 0.0) * (c.since() * 31.0).sin() * glad, way, lips: (0.5 + 0.5 * (a * 1.3).sin()) * round + 1.0 * c.over(0.40, 0.50, 0.55, 0.60), flow: 0.25 + 0.75 * c.from(0.62, 0.72), bow: held.bow + 2.0 * glad * who as u8 as f32, rock: rocks, look: them.lerp(at, 0.8 * (1.0 - c.from(0.62, 0.8))), ..d }
            }
            DRINK => {
                let deep = c.over(0.0, 0.2, 0.8, 1.0);
                full(Stand { flow: 1.0, bow: feeds.bow + 4.0 * deep * (0.5 + 0.5 * (c.t * 0.24 * TAU).cos()) * who as u8 as f32, ..feeds })
            }
            LOOKS => {
                // are they asleep? It comes quite near, with its head on one side. No
                let k = c.over(0.06, 0.34, 0.66, 0.94);
                let mut d = Stand { flow: 1.0 - 0.9 * c.over(0.0, 0.12, 0.84, 1.0), bow: feeds.bow + 8.0 * k, keen: 0.8 + 0.2 * k, look: them + Vec3::new(3.6 * k, 1.0, -3.0 * k), ..feeds };
                // (and there, there)
                let there = (hump(((c.k - 0.40) / 0.13).clamp(0.0, 1.0)) + hump(((c.k - 0.55) / 0.13).clamp(0.0, 1.0))) * 1.5;
                d.hand[1].at += Vec3::NEG_Z * there;
                full(d)
            }
            LAST => {
                // the last of it; and then, when there cannot be any more, a little more
                let k = c.over(0.0, 0.1, 0.44, 0.56) + 0.9 * c.over(0.66, 0.72, 0.80, 0.90);
                Stand { flow: k, milk: from * (1.0 - c.from(0.0, 0.5)), mouth: at + Vec3::new(0.2, 0.3, 0.0) * (c.since() * 19.0).sin() * c.over(0.66, 0.70, 0.80, 0.86), ..feeds }
            }
            DONE => {
                // out it comes. It dabs at the place, twice, and goes back to where it was
                let gone = at - way * 5.0;
                let dab = (hump(((c.k - 0.36) / 0.16).clamp(0.0, 1.0)) + hump(((c.k - 0.52) / 0.16).clamp(0.0, 1.0))) * 4.2;
                let mouth = at.lerp(gone, c.from(0.10, 0.24)) + way * dab;
                let k = c.from(0.72, 1.0);
                let back = Vec3::new(-4.0, -1.0, -2.6) * hump(k);
                full(Stand { mouth: mouth.lerp(rest.mouth, k) + back, way: way.lerp(rest.way, k).normalize_or(way), lips: 0.9 * c.over(0.08, 0.14, 0.30, 0.36) + rest.lips * k, flow: 0.25 * c.from(0.7, 1.0), look: them.lerp(at, c.over(0.1, 0.3, 0.6, 0.8)), rock: rocks * (1.0 - k), ..held })
            }
            WIND => {
                // that has to come up again. It pats them, between the shoulders: and once more; and there it is
                full(Stand { pat: pats(c), rock: 0.0, bow: held.bow + 1.4 * c.over(0.60, 0.70, 0.76, 0.90), look: them, ..held })
            }
            LOOSE => full(Stand { milk: from + (to - from) * c.k, ..held.round(rest, c.from(0.14, 0.96), if l.awake && stands(l) { 9.0 } else { 0.0 }) }),
            HUG => {
                let d = rest.round(held, c.from(0.04, 0.60), if l.awake && stands(l) { 9.0 } else { 0.0 });
                let k = c.over(0.56, 0.74, 0.86, 1.0);
                Stand { hand: std::array::from_fn(|i| Tip { at: d.hand[i].at + Vec3::Z * 0.9 * k, ..d.hand[i] }), bow: d.bow + 2.0 * k, ..d }
            }
            OPEN => {
                let from = if who { held } else { rest };
                from.round(ajar(l, held, 1.0), c.from(0.06, 0.94), 2.0)
            }
            AGAIN => {
                // no. Not yet
                let k = c.over(0.04, 0.38, 0.62, 0.98);
                let d = ajar(l, held, 1.0).round(held, k, 2.0);
                let mut s = Stand { look: them, bow: d.bow + 2.0 * k, ..d };
                s.hand[b.arg as usize & 1].at += Vec3::new(0.0, 1.2, 0.0) * (c.since() * 5.0).sin() * c.over(0.34, 0.42, 0.56, 0.64);
                s
            }
            NOSE => {
                // the end of the cord comes up once more, and lays itself to their cheek
                // (the broad ones have a shoulder there, and it comes from in front)
                let broad = ((l.shoulder[0] - 8.0) / 3.0).clamp(0.0, 1.0);
                let cheek = them + Vec3::new(-l.head[1] * 0.5 - 3.6, -1.6, 0.6).lerp(Vec3::new(-5.0, -5.0, -l.half.z - 1.0), broad);
                let k = c.over(0.06, 0.40, 0.70, 0.98);
                let d = ajar(l, held, 1.0);
                Stand { mouth: rest.mouth.lerp(cheek + Vec3::new(0.0, 1.1 * (c.since() * 3.4).sin(), 0.3 * (c.since() * 2.3).cos()) * c.over(0.36, 0.46, 0.64, 0.72), k) + Vec3::new(-4.6, 0.0, -2.0) * hump(k), way: rest.way.lerp(Vec3::new(1.0, 0.12, -0.2), k).normalize_or(Vec3::X), lips: 0.7 * k * (0.6 + 0.4 * (c.since() * 3.4).cos()), look: them, ..d }
            }
            TUCK => {
                // and their hair is stroked back for them, with a hand that has no fingers
                let mut d = ajar(l, held, 1.0);
                let k = c.over(0.06, 0.34, 0.74, 0.98);
                let run = c.from(0.36, 0.52) - c.from(0.54, 0.58) + c.from(0.58, 0.74);
                let [h, w] = l.head;
                let brow = neck(l) + Vec3::new(w * 0.5 + 1.6, h * 0.72 + 4.4 - 5.0 * run.clamp(0.0, 1.0), -1.6 + 2.2 * run.clamp(0.0, 1.0));
                d.hand[0] = d.hand[0].by(Tip::of(brow, Vec3::new(-0.30, -0.70, -0.55), Vec3::new(-1.0, 0.15, 0.1), 0.0), k, Vec3::new(7.0, 0.0, -2.0));
                d.elbow[0] = d.elbow[0].lerp(Vec3::new(1.0, -0.5, 0.1), k);
                d
            }
            SINK => {
                // it keeps its arms as they were round them, for a moment; and then there is no need for that
                let d = ajar(l, held, 1.0);
                (if who { d } else { rest }).round(rest, c.from(0.30, 1.0), 3.0)
            }
            _ => rest,
        }
    }
    /// How far along the swellings have got, that go down the cord: by one from one of them to the next. (How fast they are is the beat's own affair. It
    /// cannot be changed in the middle of one without all of them leaping.)
    fn runs(c: &Cue) -> f32 {
        match c.beat.what {
            // (when it has got hold of them there is a whole flight of them)
            FIND => 0.75 * c.t + if c.load.is_some_and(|l| l.soul) { 1.8 * c.from(0.50, 1.0) } else { 0.0 },
            DRINK | LOOKS => 0.75 * c.t,
            LAST => 0.75 * c.t + 1.4 * c.from(0.60, 0.95),
            _ => 0.55 * c.t,
        }
    }
    /// The arms open, but only just.
    fn ajar(l: &Cargo, held: Stand, k: f32) -> Stand {
        let wide = l.half.x + 5.0;
        let n = neck(l);
        if !stands(l) {
            return held;
        }
        Stand { hand: std::array::from_fn(|i| held.hand[i].to(Tip::of(Vec3::new(0.0, n.y - 0.46 * l.hip[1], -10.0) + mirrored(i, Vec3::new(wide, 0.0, 0.0)), mirrored(i, Vec3::new(-0.35, 0.10, -1.0)), mirrored(i, Vec3::new(-1.0, 0.1, 0.4)), 0.0), k)), bow: held.bow * 0.6, ..held }
    }
    /// Three pats, and a fourth when nothing has come of the three.
    fn pats(c: &Cue) -> f32 {
        [0.08f32, 0.22, 0.36, 0.56].into_iter().map(|a| hump(((c.k - a) / 0.09).clamp(0.0, 1.0))).sum()
    }

    pub(super) fn pose(c: &Cue, j: &mut Joints) {
        let c = &lively(c);
        let l = load(c);
        let d = doing(c, l.as_ref());
        // ---- the neck, and the shade: it is turned a little to whatever it looks at
        j.turn(NECK, Vec3::X, -d.bow).turn(NECK, Vec3::Z, 0.8 * d.rock + 0.6 * c.sway(0.13, 0.0));
        let from = j.pivot(SHADE);
        let look = (d.look - from).normalize_or(Vec3::NEG_Y);
        j.face(SHADE, Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::NEG_Y, look), 0.62 * d.keen), 1.0);
        // ---- its arms
        for i in 0..2 {
            let sway = Vec3::X * 0.55 * d.rock;
            stretch(j, ARM[i], RIGHT, d.hand[i].at + sway, d.elbow[i]);
            j.face(ARM[i][2], d.hand[i].turn, 1.0);
        }
        // ---- the thin one, and the end of the cord in it
        let mouth = d.mouth + Vec3::X * 0.4 * d.rock * if l.is_some() { 1.0 } else { 0.0 };
        stretch(j, SPRUNG, THIN, mouth, Vec3::new(-1.0, -0.75, 0.15));
        // (it is turned by way of their right, for it never points to their left)
        j.face(SPRUNG[2], Quat::from_rotation_arc(Vec3::X, d.way) * Quat::from_rotation_z(PI * 0.5), 1.0);
        for i in 0..4 {
            let out = Quat::from_rotation_y(i as f32 * PI * 0.5) * Vec3::NEG_Z;
            j.turn(LIP + i as u8, out.cross(Vec3::Y), -(-16.0 + 58.0 * d.lips));
        }
        // ---- the cord, from the one to the other, as it falls; and what goes along it
        let end = j.pivot(SPRUNG[2]) - d.way * 3.0;
        let far = (end - TEAT).length();
        let (p1, p2) = (TEAT + Vec3::new(-2.6, -0.62 * far, 1.4), end - d.way * (0.42 * far) + Vec3::new(-0.10 * far, -0.10 * far, 0.0));
        let at = |t: f32| { let u = 1.0 - t; TEAT * u * u * u + p1 * 3.0 * u * u * t + p2 * 3.0 * u * t * t + end * t * t * t };
        let run = runs(c);
        for i in 0..PARTS {
            let (a, b) = (at(i as f32 / PARTS as f32), at((i + 1) as f32 / PARTS as f32));
            let id = CORD + i as u8;
            let drawn = TEAT - Vec3::Y * PIECE * i as f32;
            let swell = hump(((run - i as f32 * 0.115).rem_euclid(1.0) / 0.34).clamp(0.0, 1.0));
            let fat = 1.0 + 0.62 * d.flow * swell;
            j.slide(id, a - drawn).aim(id, Vec3::NEG_Y, b, 1.0).size(id, Vec3::new(fat, (b - a).length() / PIECE, fat));
        }
        j.size(MILK, Vec3::new(1.0, d.milk.max(0.03), 1.0));
        j.slide(PAT, Vec3::NEG_Z * 1.9 * d.pat);
    }

    pub(super) fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
        if hand != 0 {
            return None;
        }
        let c = &lively(c);
        let was = c.load.unwrap_or(Cargo::only_head());
        let l = usual(&was);
        let d = doing(c, Some(&l));
        let n = neck(&l);
        if was.sort != Sort::Body {
            return Some(Grip::new(place(n + Vec3::X * 0.55 * d.rock, Quat::from_rotation_z((2.2 * d.rock).to_radians()))));
        }
        // (they are rocked, and that is from the soles of their feet; and patted)
        let turn = Quat::from_rotation_z((0.7 * d.rock).to_radians()) * Quat::from_rotation_x((-1.8 * d.pat).to_radians());
        let at = FEET + turn * (n - FEET);
        let mut h = Held::hung();
        for i in [2usize, 3] {
            let s = Seat::LIMBS[i];
            if was.has(s) {
                let from = l.socket(s);
                let foot = Vec3::new(s.side() * (l.hip[0] + 0.4), FEET.y + 3.0, FEET.z);
                h.at[i] = Some(from + (turn.inverse() * (foot - at) - from).clamp_length_max(l.leg * 0.99));
            }
        }
        h.slack = match c.beat.what { DRINK | LOOKS => 0.3, LAST => 0.2, _ => 0.0 };
        h.shake = match c.beat.what { SEEK => 0.10 * l.fear, FIND => 0.35 * c.over(0.54, 0.60, 0.70, 0.84), WIND => 0.5 * c.over(0.66, 0.68, 0.72, 0.78), _ => 0.0 };
        Some(Grip { at: place(at, turn), held: h })
    }

    pub(super) fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        if c.full < 0.2 {
            return;
        }
        let c = &lively(c);
        let l = load(c);
        let d = doing(c, l.as_ref());
        // (it goes with what runs through it)
        let swell = 0.5 + 0.5 * (runs(c) * TAU).sin();
        out.push(Fx { what: Stuff::Glow, at: j.pivot(SHADE) - Vec3::Y * 6.0, way: Vec3::X * 66.0, much: 0.62 - 0.12 * d.flow * swell, hue: 0xFFD8A0 });
        out.push(Fx { what: Stuff::Glow, at: TEAT + Vec3::new(0.0, 8.0, -4.0), way: Vec3::X * 26.0, much: 0.3 * d.milk, hue: 0xFFF0C4 });
        let Some(l) = l else { return };
        if c.is(DONE) && c.k > 0.14 && c.k < 0.34 {
            out.push(Fx { what: Stuff::Drip, at: j.pivot(SPRUNG[2]) + d.way * 3.0, way: Vec3::NEG_Y * 10.0, much: 0.3, hue: 0xFFF0C4 });
        }
        if c.is(FIND) && c.k > 0.56 && c.k < 0.66 {
            out.push(Fx { what: Stuff::Arc, at: j.pivot(SPRUNG[2]) + d.way * 3.0, way: Vec3::new(1.4, 1.6, 0.4), much: 0.25, hue: 0xFFF0C4 });
        }
        if c.is(WIND) && c.k > 0.66 && c.k < 0.70 {
            // there
            out.push(Fx { what: Stuff::Sparks, at: neck(&l) + Vec3::new(0.0, 0.22 * l.head[0], -0.5 * l.head[1] - 0.6), way: Vec3::new(0.0, 6.0, -16.0), much: 0.35, hue: 0xBFE0FF });
        }
    }
    pub(super) fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            FOLD | HUG => &[Heard(0.05, "cloth", 0.25), Heard(0.60, "cloth", 0.2)],
            SEEK => &[Heard(0.12, "snuffle", 0.2), Heard(0.40, "snuffle", 0.2), Heard(0.70, "snuffle", 0.22)],
            FIND => &[Heard(0.10, "snuffle", 0.2), Heard(0.57, "suckle", 0.35)],
            DRINK => &[Heard(0.06, "suckle", 0.22), Heard(0.24, "suckle", 0.2), Heard(0.42, "suckle", 0.22), Heard(0.60, "suckle", 0.2), Heard(0.78, "suckle", 0.22), Heard(0.94, "suckle", 0.18)],
            LOOKS => &[Heard(0.30, "creak_lid", 0.10), Heard(0.44, "cloth", 0.15), Heard(0.59, "cloth", 0.15)],
            LAST => &[Heard(0.10, "suckle", 0.2), Heard(0.30, "suckle", 0.16), Heard(0.70, "suckle", 0.24)],
            DONE => &[Heard(0.12, "pop", 0.25), Heard(0.44, "wipe", 0.12), Heard(0.60, "wipe", 0.12)],
            WIND => &[Heard(0.12, "cloth", 0.3), Heard(0.26, "cloth", 0.3), Heard(0.40, "cloth", 0.3), Heard(0.60, "cloth", 0.32), Heard(0.66, "zap", 0.18), Heard(0.80, "bubbles", 0.12)],
            LOOSE | OPEN | SINK => &[Heard(0.16, "cloth", 0.2)],
            AGAIN => &[Heard(0.08, "cloth", 0.2), Heard(0.66, "cloth", 0.15)],
            NOSE => &[Heard(0.42, "snuffle", 0.16)],
            TUCK => &[Heard(0.38, "silk", 0.15), Heard(0.60, "silk", 0.15)],
            _ => &[],
        }
    }
}
pub use nurse::charging_post;

// ================================================================================================ the waking frame

/// The waking frame. There are three of them in it, and over each of the three one that sits on them, as geese do.
mod brood {
    use super::*;

    // ---- the joints, three of each: the cup somebody sits in; the bonnet; two feelers on the rim of that; the ring; the dot on the glass; and the neck, in four pieces
    pub(super) const CUP: u8 = 1;
    pub(super) const BONNET: u8 = 4;
    pub(super) const FEELER: u8 = 7;
    pub(super) const RING: u8 = 13;
    pub(super) const DOT: u8 = 16;
    pub(super) const NECK: u8 = 19;
    const BONES: usize = 4;

    /// The three places. They are where they have always been.
    pub(super) const SEAT: [Vec3; 3] = [Vec3::new(-23.0, 34.0, 1.0), Vec3::new(0.0, 34.0, 1.0), Vec3::new(23.0, 34.0, 1.0)];
    /// From there: where the bonnet is as it is drawn, where the neck comes out of the cupboard, the ring, the glass.
    pub(super) const OVER: Vec3 = Vec3::new(0.0, 25.0, -0.6);
    pub(super) const ROOT: Vec3 = Vec3::new(5.6, -5.4, 7.6);
    pub(super) const LINE: Vec3 = Vec3::new(0.0, 17.0, 0.0);
    pub(super) const GLASS: Vec3 = Vec3::new(0.0, -19.0, -9.9);
    const BONE: f32 = 11.25;
    /// Where a feeler begins, from the bonnet; and how long it is.
    const CURL: Vec3 = Vec3::new(4.6, -4.4, -4.0);

    pub fn waking_frame(m: &mut M, s: &Look, f: f32) {
        let c = Coat::of(s);
        let k = c.k;
        let on = f > 0.2;
        // ---- a cupboard, that four claws have hold of
        m.taper([0.0, 2.4, 1.2], [0.0, 27.0, 1.2], [64.0, 17.0], [68.0, 19.0], 0.0, c.shell, c.white);
        m.b(0.0, 26.8, 0.4, 70.6, 1.7, 22.6, k.joint);
        m.b(0.0, 1.0, 1.2, 60.0, 1.6, 15.0, k.joint);
        for i in 0..4 {
            let x = -34.0 + 22.66 * i as f32;
            m.horn(&[[x * 0.98, 0.6, -9.4], [x * 0.99, 11.0, -9.0], [x * 1.01, 28.2, -11.0], [x, 30.8, -8.8]], &[2.4, 1.2, 1.6, 0.6], 4, k.bone, k.tint.scale(0.95 + 0.03 * (i % 2) as f32));
        }
        // (so that nobody rolls off)
        m.horn(&[[-33.0, 29.6, -9.6], [-11.3, 29.8, -9.9], [11.3, 29.8, -9.9], [33.0, 29.6, -9.6]], &[0.9, 1.3, 1.3, 0.9], 5, "ticking", if k.kuro { hx(0x9A94A8) } else { hx(0xF0EADC) });
        // ---- a rail at the back, and between the beds what somebody has stitched. It is meant well
        for q in LR {
            m.horn(&[[q * 34.2, 27.0, 10.2], [q * 34.4, 42.0, 10.7], [q * 33.8, 57.4, 10.2]], &[1.6, 1.0, 1.3], 4, k.bone, k.tint);
            m.taper([q * 11.5, 41.0, 10.0], [q * 11.5, 51.4, 10.2], [9.4, 0.8], [9.4, 0.8], 0.0, "oak_planks", W);
            m.decal([[q * 11.5 + 4.0, 50.7, 9.62], [q * 11.5 + 4.0, 41.7, 9.42], [q * 11.5 - 4.0, 41.7, 9.42], [q * 11.5 - 4.0, 50.7, 9.62]], "sampler", W);
            m.bar([q * 11.5, 51.2, 10.2], [q * 11.5, 55.6, 10.4], 0.3, "rope", W);
        }
        m.bar([-34.0, 55.8, 10.4], [34.0, 55.8, 10.4], 1.0, c.trim, c.gilt);
        for (i, o) in SEAT.into_iter().enumerate() {
            cot(m, s, &c, i, o, on);
        }
        // ---- a book. It is always open at the same page
        let (o, t) = (Vec3::new(11.6, 28.6, -5.4), 0.24);
        for q in LR {
            let p = |x: f32, y: f32, z: f32| [o.x + q * x, o.y + y, o.z + z + q * x * t];
            m.film([p(0.1, 0.5, 2.7), p(0.1, 0.5, -2.7), p(4.4, 0.9, -2.7), p(4.4, 0.9, 2.7)], if q > 0.0 { "menu" } else { "art_land" }, hx(0xF0E8D4));
            m.taper(p(0.0, 0.1, 0.0), p(4.7, 0.5, 0.0), [0.4, 6.0], [0.4, 6.0], 90.0, "leather", hx(0x6A4A3A));
        }
    }

    /// One of them: a glass, a cup, a ring, a neck, a bonnet.
    fn cot(m: &mut M, s: &Look, c: &Coat, i: usize, o: Vec3, on: bool) {
        let k = c.k;
        let id = i as u8;
        // ---- what goes on in there, on glass
        let g = o + GLASS;
        m.lathe(g.into(), [0.0, 0.0, -1.0], &[[6.0, -1.0], [5.8, 0.6], [4.8, 0.5]], 8, c.trim, c.gilt);
        disc(m, g - Vec3::Z * 0.46, Vec3::NEG_Z, 5.0, 8, "glass_dark", hx(0x9AB8A8), 0.4);
        m.glow = on;
        m.b(g.x, g.y - 0.12, g.z - 0.56, 8.0, 0.24, 0.1, if on { "lamp_white" } else { "glass_dark" });
        let n = m.q.len();
        for q in &mut m.q[n - 6..] {
            q.uv = [Vec2::splat(0.5); 4];
        }
        m.joint(DOT + id, [g.x + 3.8, g.y, g.z - 0.7], |m| m.r(g.x + 3.8, g.y - 0.55, g.z - 0.8, 1.1, 1.1, 0.3, [0.0; 3], if on { "lamp_white" } else { "glass_dark" }, if k.kuro { c.neon } else { hx(0x90FFC0) }));
        m.glow = false;
        // ---- a cup, with something soft in it
        m.joint(CUP + id, o.into(), |m| {
            m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.6, -5.4], [2.0, -3.4], [5.0, -0.8], [4.9, 0.9]], 7, "ceramic", if k.kuro { hx(0x5A5664) } else { hx(0xF4EEE2) });
            m.lathe(o.into(), [0.0, 1.0, 0.0], &[[4.9, 0.9], [3.4, 0.1], [0.05, -0.9]], 7, "fleece", if k.kuro { hx(0x9890A8) } else { hx(0xF0E4DC) });
        });
        // ---- a rail behind them; and on that a ring of light. That is the surface. Whoever has it over them is asleep
        m.bar([o.x, 28.4, o.z + 8.6], [o.x, 56.0, o.z + 8.6], 0.8, "brushed", W);
        let r = o + LINE;
        m.joint(RING + id, r.into(), |m| {
            m.b(r.x, r.y - 0.9, r.z + 8.5, 2.0, 1.8, 1.6, c.trim);
            m.glow = on;
            // (nobody sees anything of it but the edge, when it stands before a face)
            let from = m.q.len();
            m.lathe(r.into(), [0.0, 1.0, 0.0], &[[7.0, 0.35], [8.1, -0.1], [8.1, 0.8], [7.0, 0.35]], 10, if on { "lamp_white" } else { "glass_dark" }, if !on { W } else if k.kuro { c.neon } else { hx(0xC8F4FF) });
            for q in &mut m.q[from..] {
                q.uv = [Vec2::splat(0.5); 4];
            }
            m.glow = false;
        });
        // ---- the neck: bones, the thickest below
        for n in 0..BONES {
            let p = o + ROOT + Vec3::Y * BONE * n as f32;
            let r = 1.8 - 0.2 * n as f32;
            m.joint(NECK + id * BONES as u8 + n as u8, p.into(), |m| {
                m.horn(&[(p - Vec3::Y * 0.7).into(), (p + Vec3::Y * (BONE + 0.7)).into()], &[r * 1.25, r * 0.78], 4, k.bone, k.tint.scale(0.92 + 0.05 * (n % 2) as f32));
                m.taper((p + Vec3::new(0.0, BONE * 0.55, 0.4)).into(), (p + Vec3::new(0.0, BONE * 0.40, r * 1.7)).into(), [r * 0.8, r], [r * 0.3, r * 0.3], 0.0, k.bone, k.tint.scale(0.86));
            });
        }
        // ---- the bonnet, starched, on a frame of wire; an eye in the crown of it, and a light round that
        let b = o + OVER;
        let linen = if s.tier == 0 { hx(0xA8A090) } else if k.kuro { hx(0x3E3A4A) } else { hx(0xF6F2EA) };
        m.joint(BONNET + id, b.into(), |m| {
            m.round([b.x, b.y + 2.6, b.z], [b.x, b.y + 0.6, b.z], 0.9, 1.6, 4, c.trim, c.gilt);
            m.lathe(b.into(), [0.0, 1.0, 0.0], &[[7.4, -5.8], [6.1, -4.4], [4.9, -0.6], [1.6, 1.1]], 7, "cloth_rib", linen);
            m.glow = on;
            m.lathe(b.into(), [0.0, 1.0, 0.0], &[[1.9, 0.5], [4.7, -0.9], [5.9, -4.4], [7.3, -5.76]], 7, if on { "lamp_warm" } else { "glass_dark" }, if on { c.lamp } else { W });
            m.glow = false;
            disc(m, b - Vec3::Y * 0.2, Vec3::NEG_Y, 2.1, 6, "lens", W, 0.42);
            // two feelers, that lie back against it like curls
            for (j, q) in LR.into_iter().enumerate() {
                let a = b + CURL * Vec3::new(q, 1.0, 1.0);
                m.joint(FEELER + 2 * id + j as u8, a.into(), |m| {
                    let e = |y: f32, z: f32| (a + Vec3::new(0.0, y, z)).to_array();
                    m.horn(&[a.into(), e(1.0, 4.4), e(0.3, 8.6)], &[0.55, 0.4, 0.7], 3, "wax", if k.kuro { hx(0xB8A8C8) } else { hx(0xE8C0B0) });
                });
            }
        });
    }
    // ------------------------------------------------------------------------------------ what it does

    // ---- it wakes one of them
    const NEAR: u8 = 1;
    const DAWN: u8 = 2;
    const CALL: u8 = 3;
    const RISE: u8 = 4;
    const UNDER: u8 = 5;
    const OUT: u8 = 6;
    const WIPE: u8 = 7;
    const HOME: u8 = 8;
    // ---- it puts one of them out
    const BROW: u8 = 9;
    const LIDS: u8 = 10;
    const SINK: u8 = 11;
    const STAY: u8 = 12;
    const TUCK: u8 = 13;
    // ---- it holds one of them just under
    const PRESS: u8 = 14;
    const HOLD: u8 = 15;
    const GASP: u8 = 16;

    /// `Beat::arg`: which of the three it is about; and, from the third bit up, one way of doing it or another.
    fn place_of(b: &Beat) -> usize {
        (b.arg & 3).min(2) as usize
    }
    /// (Whoever has a body has no business in there.)
    fn of_use(l: &Cargo) -> bool {
        l.sort == Sort::Head
    }
    fn wake(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let p = l.to.min(2);
        let mut b = |what: u8, a: f32, z: f32| Beat::of(what, p | (r.below(4) as u8) << 2, r.range(a, z));
        let mut v = vec![b(NEAR, 1.6, 2.1), b(DAWN, 2.6, 3.4), b(CALL, 1.5, 2.0)];
        if v[1].arg & 4 > 0 {
            v.push(b(CALL, 1.4, 1.9));
        }
        if !l.soul {
            // (it goes on calling for a while)
            if v[0].arg & 4 > 0 {
                v.push(b(CALL, 1.8, 2.4));
            }
            v.push(b(HOME, 2.2, 3.0));
            return v;
        }
        v.push(b(RISE, 1.8, 2.3).does(Does::Wakes(p)).at(0.56));
        if (v[2].arg >> 2) as f32 * 0.25 < 0.25 + 0.4 * l.fear {
            // that was too quick
            v.push(b(UNDER, 2.2, 2.9));
        }
        v.push(b(OUT, 1.6, 2.1));
        if v[0].arg >> 2 > 0 {
            v.push(b(WIPE, 2.0, 2.6));
        }
        v.push(b(HOME, 1.4, 1.8));
        v
    }
    fn put_out(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let p = l.to.min(2);
        let mut b = |what: u8, a: f32, z: f32| Beat::of(what, p | (r.below(4) as u8) << 2, r.range(a, z));
        let mut v = vec![b(BROW, 1.8, 2.4), b(LIDS, 1.6, 2.2)];
        // (they open them again. They nearly all do)
        if l.soul && v[0].arg & 4 > 0 {
            v.push(b(LIDS, 1.5, 2.0));
        }
        v.push(b(SINK, 2.6, 3.4).does(Does::Sleeps(p)).at(0.8));
        if l.soul || v[0].arg & 8 > 0 {
            v.push(b(STAY, 2.0, 3.2));
        }
        if v[1].arg & 4 > 0 {
            v.push(b(TUCK, 1.4, 2.0));
        }
        v.push(b(HOME, 1.3, 1.7));
        v
    }
    fn less(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let p = l.to.min(2);
        let n = 2 + r.below(2);
        let more = r.chance(0.5);
        let mut b = |what: u8, a: f32, z: f32| Beat::of(what, p | (r.below(4) as u8) << 2, r.range(a, z));
        let mut v = vec![b(PRESS, 1.6, 2.2)];
        for _ in 0..n {
            v.push(b(HOLD, 1.6, 3.0));
            v.push(b(GASP, 1.9, 2.5));
        }
        if more {
            v.push(b(HOLD, 1.4, 2.2));
        }
        v.push(b(HOME, 1.6, 2.1));
        v
    }
    pub(super) const WAYS: &[Way] = &[
        Way { calls: "wake it", says: "It is done gently, from the crown down, as one lets water out. They come up all at once all the same.", plan: wake },
        Way { calls: "put it out", says: "It closes their eyes for them first. The other two are made to look elsewhere.", plan: put_out },
        Way { calls: "a little less", says: "Under, but only just. Every now and then they are let up, so that they do not forget how that is done.", plan: less },
    ];
    pub(super) fn feels(b: &Beat) -> Touch {
        match b.what {
            NEAR | CALL | BROW => Touch::Looked,
            RISE | GASP => Touch::Carried,
            UNDER | LIDS | SINK | PRESS | HOLD => Touch::Held,
            OUT | STAY | HOME => Touch::LetGo,
            WIPE | TUCK => Touch::Mended,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------------------------------ how everything stands

    /// One of the three, and all of it said from where they sit.
    #[derive(Clone, Copy)]
    struct Bed {
        /// where the bonnet is, and what it looks at
        bonnet: Vec3,
        look: Vec3,
        /// how high the surface is; how far up, or down, they are themselves, and how far back their head goes, degrees
        level: f32,
        up: f32,
        back: f32,
        /// the feelers, each: back against the bonnet, or down, and beyond; and how far apart
        feel: [f32; 2],
        apart: f32,
        /// how much goes on in there, and how much light there is
        wave: f32,
        light: f32,
    }
    impl Bed {
        fn to(self, o: Bed, k: f32) -> Bed {
            let f = |a: f32, b: f32| a + (b - a) * k;
            Bed { bonnet: self.bonnet.lerp(o.bonnet, k), look: self.look.lerp(o.look, k), level: f(self.level, o.level), up: f(self.up, o.up), back: f(self.back, o.back), feel: [f(self.feel[0], o.feel[0]), f(self.feel[1], o.feel[1])], apart: f(self.apart, o.apart), wave: f(self.wave, o.wave), light: f(self.light, o.light) }
        }
    }
    /// Who is in it. (Whoever it is about is, in any case.)
    fn sits(c: &Cue, i: usize) -> Sitter {
        let s = c.seats[i];
        match &c.load {
            Some(l) if !s.here && (if c.is(IDLE) { l.to.min(2) as usize } else { place_of(&c.beat) }) == i => Sitter { here: true, awake: l.awake as u8 as f32, voice: c.voice, fear: l.fear },
            _ => s,
        }
    }
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 80.0) / 70.0).clamp(0.0, 1.0)))
    }
    /// How high a head is.
    fn high(c: &Cue, i: usize) -> f32 {
        c.load.filter(|_| !c.is(IDLE) && place_of(&c.beat) == i).map_or(12.6, |l| l.head[0].clamp(9.0, 16.0))
    }
    /// Over the crown; and round the neck.
    fn over(h: f32) -> f32 {
        h + 4.4
    }
    const COLLAR: f32 = -0.6;

    fn rests(c: &Cue, i: usize) -> Bed {
        let s = sits(c, i);
        let e = near(c);
        let late = 0.29 * i as f32;
        let breath = c.sway(0.22, late);
        let h = high(c, i);
        let you = c.eye.map_or(Vec3::new(0.0, 10.0, -60.0), |v| v - SEAT[i]);
        if !s.here {
            // ---- nobody. It looks into the cup. The ring lies on the rim of that, and is lifted a little, now and then, as one lifts a cover to see whether there is anybody under it
            let u = c.sway(0.09, late).max(0.0).powi(2);
            let waits = Bed { bonnet: Vec3::new(0.0, 20.8 + 0.6 * breath, 0.6), look: Vec3::new(0.0, -3.0, -0.6), level: 0.2 + 1.3 * u, up: 0.0, back: 0.0, feel: [0.05 + 0.05 * c.sway(0.17, late), 0.05 + 0.05 * c.sway(0.17, late + 0.4)], apart: 0.0, wave: 0.0, light: 0.35 };
            return waits.to(Bed { bonnet: Vec3::new(0.0, 24.0 + 0.7 * breath, -1.0), look: you, level: 1.0, feel: [0.62 + 0.2 * c.sway(0.3, late); 2], apart: 1.6, light: 0.6, ..waits }, e);
        }
        // ---- somebody. Asleep they have it over them; awake they have it round their neck
        let asleep = Bed { bonnet: Vec3::new(0.0, over(h) + 7.0 + 0.5 * breath, -0.4), look: Vec3::new(0.0, 0.0, -0.4), level: over(h) + 0.35 * breath, up: 0.0, back: -2.0, feel: [0.0; 2], apart: 0.0, wave: 0.18, light: 0.15 };
        // (it turns to whoever speaks, and to whoever has come, and back to its own)
        let talks = (0..3).filter(|j| *j != i).map(|j| (c.seats[j].voice, j)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, i));
        let own = Vec3::new(0.0, 0.55 * h, -9.0);
        let glance = e * ease((2.6 * c.sway(0.055, late) - 1.3).clamp(0.0, 1.0));
        let look = own.lerp(you, glance).lerp(SEAT[talks.1] - SEAT[i] + Vec3::new(0.0, 6.0, -6.0), 0.7 * talks.0.min(1.0));
        let shy = 0.5 * s.fear * c.sway(0.9, late);
        let awake = Bed { bonnet: Vec3::new(1.2 * c.sway(0.13, late), 25.6 + 0.6 * breath - 2.0 * s.voice, 0.6 - 2.0 * s.voice), look, level: COLLAR, up: 0.15 * breath + 0.3 * shy, back: 0.0, feel: [0.0; 2], apart: 0.0, wave: 0.8 + 0.7 * s.fear, light: 0.55 };
        asleep.to(awake, s.awake)
    }
    /// How it stands when a beat is over, so that the next begins there.
    fn after(c: &Cue, b: &Beat, i: usize) -> Bed {
        let rest = rests(c, i);
        let h = high(c, i);
        let straight = |y: f32, z: f32, level: f32| Bed { bonnet: Vec3::new(0.0, y, z), look: Vec3::new(0.0, y - 20.0, z), level, up: 0.0, back: 0.0, feel: [0.0; 2], apart: 0.0, ..rest };
        match b.what {
            NEAR => Bed { wave: 0.18, light: 0.15, ..straight(over(h) + 6.4, -1.0, over(h)) },
            DAWN | CALL => Bed { wave: 0.4, light: 0.75, look: Vec3::new(0.0, 0.5 * h, -7.0), ..straight(over(h) + 7.4, 2.6, 0.80 * h) },
            RISE | UNDER => Bed { wave: 1.3, light: 0.8, look: Vec3::new(0.0, 0.5 * h, -6.0), up: 0.7, ..straight(over(h) + 8.4, 1.0, 0.18 * h) },
            OUT | WIPE => Bed { wave: 1.0, light: 0.7, look: Vec3::new(0.0, 0.5 * h, -6.0), ..straight(over(h) + 6.0, -5.0, COLLAR) },
            BROW | LIDS => Bed { wave: 0.8, light: 0.5, look: Vec3::new(0.0, 0.5 * h, -5.0), ..straight(h + 6.4, -7.0, COLLAR) },
            SINK | STAY | TUCK => Bed { wave: 0.14, light: 0.12, back: -2.0, ..straight(h + 8.8, -0.4, over(h) - 1.0) },
            PRESS | HOLD | GASP => Bed { wave: 0.45, light: 0.3, up: -1.3, ..straight(h + 6.6, -0.4, 0.70 * h) },
            _ => rest,
        }
    }
    fn bed(c: &Cue, i: usize) -> Bed {
        if c.is(IDLE) {
            return rests(c, i);
        }
        let b = c.beat;
        if place_of(&b) != i {
            // ---- the other two. They look on; but while one of them is put out, theirs are not made to
            let rest = rests(c, i);
            let s = sits(c, i);
            let hides = |b: &Beat| matches!(b.what, BROW | LIDS | SINK) && place_of(b) != i;
            let k = match (hides(&c.was), hides(&b)) { (true, true) => 1.0, (false, true) => c.from(0.1, 0.8), (true, false) => 1.0 - c.from(0.1, 0.7), _ => 0.0 } * s.awake * s.here as u8 as f32;
            let there = SEAT[place_of(&b)] - SEAT[i] + Vec3::new(0.0, 7.0, -3.0);
            let looks = Bed { look: rest.look.lerp(there, if b.what == HOME { 1.0 - c.from(0.2, 1.0) } else if c.was.what == IDLE { c.from(0.1, 0.8) } else { 1.0 }), ..rest };
            return looks.to(Bed { bonnet: Vec3::new(0.0, 14.6, -11.4), look: Vec3::new(0.0, 6.4, -3.0), feel: [0.0; 2], light: 0.3, ..rest }, k);
        }
        let (from, to) = (after(c, &c.was, i), after(c, &b, i));
        let h = high(c, i);
        let other = b.arg >> 2;
        let side = (other & 1) as usize;
        match b.what {
            NEAR => from.to(to, c.from(0.04, 0.80)),
            DAWN => {
                // from the crown down. There is a little red in it, at first
                let d = from.to(to, c.from(0.0, 0.3));
                Bed { level: from.level + (to.level - from.level) * c.from(0.10, 0.96), light: from.light + (to.light - from.light) * c.from(0.1, 0.9), wave: from.wave + (to.wave - from.wave) * c.from(0.3, 1.0), ..d }
            }
            CALL => {
                // up you get. Up you get
                let k = c.over(0.06, 0.30, 0.78, 0.98);
                let tap = hump(((c.k - 0.34) / 0.14).clamp(0.0, 1.0)) + hump(((c.k - 0.54) / 0.14).clamp(0.0, 1.0));
                let mut d = from.to(to, c.from(0.0, 0.3));
                d.feel[side] = 0.80 * k + 0.10 * tap;
                d.apart = 1.4 * k - 1.0 * tap;
                d.back = (if side == 0 { 1.0 } else { -1.0 }) * 1.2 * tap;
                d.wave += 0.5 * tap;
                d.level += 0.4 * (c.since() * 3.0).sin() * hump(c.k);
                d
            }
            RISE => {
                // all at once
                let k = thud(((c.k - 0.46) / 0.34).clamp(0.0, 1.0));
                let mut d = from.to(to, c.from(0.40, 0.70));
                d.level = from.level + (to.level - from.level) * c.from(0.42, 0.62) + 0.7 * (c.since() * 9.0).sin() * c.over(0.52, 0.60, 0.70, 0.95);
                d.up = to.up * k + 1.5 * c.over(0.46, 0.54, 0.60, 0.80);
                d.back = 7.0 * c.over(0.46, 0.55, 0.64, 0.90);
                d.wave = from.wave + 2.0 * c.over(0.46, 0.54, 0.70, 1.0) + (to.wave - from.wave) * c.from(0.5, 1.0);
                d
            }
            UNDER => {
                // no: once more, and slowly. It lays itself on them, and presses
                let k = c.over(0.06, 0.36, 0.60, 0.94);
                let held = Bed { bonnet: Vec3::new(0.0, h + 6.6, -0.4), look: Vec3::new(0.0, -8.0, -0.4), level: 0.72 * h, up: -1.3, wave: 0.5, light: 0.4, ..to };
                from.to(to, c.from(0.0, 0.2)).to(held, k)
            }
            OUT => {
                let d = from.to(to, c.from(0.10, 0.90));
                Bed { level: from.level + (to.level - from.level) * c.from(0.04, 0.50), ..d }
            }
            WIPE => {
                // what one has in the corners of one's eyes, when one has slept for a long time
                let k = c.over(0.06, 0.28, 0.78, 0.98);
                let run = 0.5 - 0.5 * (((c.k - 0.30) / 0.46).clamp(0.0, 1.0) * TAU * 2.0).cos();
                Bed { feel: [(0.86 + 0.03 * run) * k; 2], apart: k * (-1.05 + 0.75 * run), bonnet: from.bonnet.lerp(Vec3::new(0.0, h + 5.8, -7.4), k), ..from.to(to, c.from(0.0, 0.2)) }
            }
            BROW => {
                // brow to brow, as one does that to see whether somebody has a temperature
                let d = from.to(to, c.from(0.62, 1.0));
                let k = c.over(0.04, 0.44, 0.66, 1.0);
                Bed { bonnet: d.bonnet.lerp(Vec3::new(0.0, 0.62 * h + 4.0, -13.6), k), look: d.look.lerp(Vec3::new(0.0, 0.62 * h, 0.0), c.over(0.0, 0.36, 0.7, 1.0)), level: from.level + (to.level - from.level) * c.from(0.0, 0.5), back: -3.0 * k, ..d }
            }
            LIDS => {
                // over both eyes, from above; and again, if they are open
                let k = c.over(0.04, 0.26, 0.82, 1.0);
                let run = c.from(0.30, 0.56) * (1.0 - c.from(0.58, 0.64)) + c.from(0.64, 0.80);
                Bed { feel: [(0.70 + 0.14 * run) * k; 2], apart: -0.55 * k, bonnet: to.bonnet + Vec3::new(0.0, 2.6 * (1.0 - run) * k, 0.0), look: to.look, back: -2.0 * run * k, ..from.to(to, c.from(0.0, 0.2)) }
            }
            SINK => {
                // it comes up to the chin, and to the mouth. They hold their breath, all of them, who have not got any
                let k = 0.4 * c.from(0.04, 0.9) + 0.6 * ((c.k - 0.04) / 0.86).clamp(0.0, 1.0);
                let d = from.to(to, c.from(0.1, 0.9));
                Bed { level: from.level + (to.level - from.level) * k, wave: from.wave * (1.0 - c.from(0.4, 0.92)) + to.wave * c.from(0.6, 1.0) + 0.6 * hump(c.from(0.36, 0.74)), up: 0.9 * hump(c.from(0.2, 0.7)), back: 5.0 * hump(c.from(0.14, 0.78)) + to.back * c.from(0.7, 1.0), ..d }
            }
            STAY => {
                let d = from.to(to, c.from(0.0, 0.3));
                Bed { bonnet: to.bonnet - Vec3::Y * 1.6 * c.over(0.1, 0.4, 0.7, 1.0) + Vec3::Y * 0.3 * (c.since() * 2.0).sin() * hump(c.k), ..d }
            }
            TUCK => {
                // there
                let k = c.over(0.06, 0.32, 0.72, 0.96);
                let pat = (hump(((c.k - 0.36) / 0.14).clamp(0.0, 1.0)) + hump(((c.k - 0.54) / 0.14).clamp(0.0, 1.0))) * 0.10;
                let mut d = from.to(to, c.from(0.0, 0.2));
                d.feel[side] = 0.80 * k + pat;
                d.apart = 1.4 * k - 8.0 * pat;
                d
            }
            PRESS => {
                let d = from.to(to, c.from(0.06, 0.70));
                Bed { level: from.level + (to.level - from.level) * c.from(0.30, 0.94), ..d }
            }
            HOLD => {
                // it can be seen that they would like to
                let k = c.over(0.0, 0.2, 0.8, 1.0);
                let push = (c.since() * 2.7).sin().max(0.0) * k;
                Bed { level: to.level + 0.5 * (c.since() * 1.9).sin() * k, up: to.up + 0.6 * push, bonnet: to.bonnet + Vec3::Y * 0.6 * push, wave: to.wave + 0.5 * push, ..from.to(to, c.from(0.0, 0.2)) }
            }
            GASP => {
                // there: that is what it is like. And down again
                let k = c.over(0.08, 0.26, 0.52, 0.88);
                let d = from.to(to, c.from(0.0, 0.1));
                let free = Bed { bonnet: to.bonnet + Vec3::new(0.0, 5.0, 1.0), level: 0.16 * h, up: 1.4, back: 6.0, wave: 2.0, light: 0.7, ..to };
                d.to(free, k)
            }
            HOME => from.to(rests(c, i), c.from(0.06, 0.96)),
            _ => from.to(to, c.from(0.0, 0.8)),
        }
    }

    pub(super) fn pose(c: &Cue, j: &mut Joints) {
        let c = &lively(c);
        for (i, o) in SEAT.into_iter().enumerate() {
            let id = i as u8;
            let d = bed(c, i);
            // ---- whoever sits there; and the surface
            j.slide(CUP + id, Vec3::Y * d.up).turn(CUP + id, Vec3::X, d.back);
            j.slide(RING + id, Vec3::Y * (d.level - LINE.y));
            // ---- the bonnet, turned to what it looks at, as far as a neck like that turns
            let b = o + d.bonnet;
            let look = (d.look - d.bonnet).normalize_or(Vec3::NEG_Y);
            let turn = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::NEG_Y, look), 0.86);
            j.slide(BONNET + id, d.bonnet - OVER).face(BONNET + id, turn, 1.0);
            for (n, q) in LR.into_iter().enumerate() {
                // (outside of their ears, on the way)
                let k = d.feel[n];
                let at = FEELER + 2 * id + n as u8;
                j.turn(at, Vec3::Z, q * (16.0 * d.apart * ease(k.clamp(0.0, 1.0)) + 34.0 * hump(k.clamp(0.0, 1.0)))).turn(at, Vec3::X, 92.0 * k);
            }
            // ---- the neck: up out of the cupboard, over, and down into the crown of it
            let up = turn * Vec3::Y;
            let (p0, p3) = (o + ROOT, b + up * 2.2);
            let (p1, p2) = (p0 + Vec3::new(1.8, 27.0, 1.5), p3 + up * 12.0 + Vec3::new(1.0, 0.0, 2.4));
            let at = |t: f32| { let u = 1.0 - t; p0 * u * u * u + p1 * 3.0 * u * u * t + p2 * 3.0 * u * t * t + p3 * t * t * t };
            for n in 0..BONES {
                let (a, z) = (at(n as f32 / BONES as f32), at((n + 1) as f32 / BONES as f32));
                let bone = NECK + id * BONES as u8 + n as u8;
                j.slide(bone, a - (p0 + Vec3::Y * BONE * n as f32)).aim(bone, Vec3::Y, z, 1.0).size(bone, Vec3::new(1.0, (z - a).length() / BONE, 1.0));
            }
            // ---- and the glass: a dot that goes along, and jumps; and quickly back, when nobody can see it
            let run = (c.t * 0.42 + 0.31 * i as f32).fract();
            let back = ease(((run - 0.92) / 0.08).clamp(0.0, 1.0));
            let beat = hump((run - 0.30) / 0.07) * 1.9 - hump((run - 0.37) / 0.06) * 1.2 + hump((run - 0.66) / 0.08) * 0.8;
            let slow = 0.5 * (run * TAU * 1.5).sin();
            let much = d.wave.min(2.2);
            j.slide(DOT + id, Vec3::new(-7.6 * run + 7.6 * back, (beat * (much - 0.2).max(0.0) + slow * much.min(0.5)).clamp(-3.4, 3.6), 0.0)).size(DOT + id, Vec3::splat(1.0 - 0.9 * hump((run - 0.88) / 0.12)));
        }
    }
    /// They are in their cups, and the cups move.
    pub(super) fn hold(_: &Cue, j: &Joints, i: u8) -> Option<Grip> {
        (i < 3).then(|| Grip::new(j.grip(CUP + i)))
    }

    fn mix(a: u32, b: u32, k: f32) -> u32 {
        let one = |s: u32| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); ((x + (y - x) * k.clamp(0.0, 1.0)) as u32).min(255) << s };
        one(16) | one(8) | one(0)
    }
    pub(super) fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        if c.full < 0.2 {
            return;
        }
        let c = &lively(c);
        for i in 0..3 {
            let d = bed(c, i);
            // (red, to begin with, as one sees it through one's eyelids)
            let hue = if c.is(DAWN) && place_of(&c.beat) == i { mix(0xFF5028, 0xFFEFD0, c.from(0.35, 0.95)) } else { 0xFFEFD0 };
            out.push(Fx { what: Stuff::Glow, at: j.point(BONNET + i as u8, (SEAT[i] + OVER - Vec3::Y * 5.0).into()), way: Vec3::X * 40.0, much: d.light, hue });
            out.push(Fx { what: Stuff::Glow, at: j.pivot(RING + i as u8), way: Vec3::X * 22.0, much: 0.25, hue: 0xC8F4FF });
        }
    }
    pub(super) fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            NEAR | HOME => &[Heard(0.08, "cloth", 0.12)],
            DAWN => &[Heard(0.16, "bead", 0.10), Heard(0.40, "bead", 0.12), Heard(0.62, "bead", 0.14), Heard(0.84, "bead", 0.16)],
            CALL => &[Heard(0.40, "porcelain", 0.14), Heard(0.60, "porcelain", 0.16)],
            RISE => &[Heard(0.50, "gasp", 0.22), Heard(0.56, "porcelain", 0.2)],
            UNDER | PRESS => &[Heard(0.10, "cloth", 0.18), Heard(0.40, "creak_lid", 0.08)],
            OUT => &[Heard(0.30, "bead", 0.12)],
            WIPE => &[Heard(0.32, "silk", 0.12), Heard(0.54, "silk", 0.12)],
            BROW => &[Heard(0.06, "cloth", 0.14)],
            LIDS => &[Heard(0.32, "silk", 0.14), Heard(0.66, "silk", 0.12)],
            SINK => &[Heard(0.10, "bead", 0.16), Heard(0.32, "bead", 0.14), Heard(0.54, "bead", 0.12), Heard(0.76, "bead", 0.10)],
            TUCK => &[Heard(0.42, "cloth", 0.12), Heard(0.60, "cloth", 0.12)],
            GASP => &[Heard(0.12, "gasp", 0.2), Heard(0.60, "cloth", 0.16)],
            _ => &[],
        }
    }
}
pub use brood::waking_frame;

pub static RIGS: [Rig; 3] = [Rig {
    kind: p::DIAGNOSTIC_FRAME,
    draw: diagnostic_frame,
    calls: "the frame",
    says: "One side of it is out of somebody's house. There are marks on that, and a name to each of the lower ones.",
    ways: jaws::WAYS,
    pose: jaws::pose,
    hold: jaws::hold,
    fx: jaws::fx,
    feels: jaws::feels,
    heard: jaws::heard,
    hum: Some(("clockwork", 0.08)),
    places: 1,
    ports: &[],
    solid: &[[-28.0, 0.0, -13.0, -19.0, 74.0, 14.0], [19.0, 0.0, -13.0, 28.0, 74.0, 14.0], [-4.0, 0.0, 15.0, 4.0, 84.0, 21.0]],
}, Rig {
    kind: p::CHARGING_POST,
    draw: charging_post,
    calls: "the nurse",
    says: "It bends over whoever stands there, and holds them, and feeds them. Somebody has put a shawl round it.",
    ways: nurse::WAYS,
    pose: nurse::pose,
    hold: nurse::hold,
    fx: nurse::fx,
    feels: nurse::feels,
    heard: nurse::heard,
    hum: Some(("hum_coil", 0.06)),
    places: 1,
    ports: &[],
    solid: &[[-9.0, 0.0, 2.6, 9.0, 70.0, 13.0]],
}, Rig {
    kind: p::WAKING_FRAME,
    draw: waking_frame,
    calls: "the brood",
    says: "Three of them, and over each of them one that broods. Whoever is asleep has a ring of light over their head. Whoever wakes has it round their neck.",
    ways: brood::WAYS,
    pose: brood::pose,
    hold: brood::hold,
    fx: brood::fx,
    feels: brood::feels,
    heard: brood::heard,
    hum: Some(("hum_coil", 0.06)),
    places: 3,
    ports: &[],
    solid: &[[-35.0, 0.0, -10.0, 35.0, 40.0, 12.0]],
}];
