//! Where what they have on is taken off them, and what they have with them.
//!
//! It is a dummy, such as tailors have, without a head; and somebody has let out the seams of it to make room for eight arms. They have
//! shirt sleeves, and garters to hold those up, and white gloves that are washed every evening. It stands close behind whoever hangs there,
//! as one stands behind a customer, and reaches round them. When there is nobody it wipes its glass.
//!
//! It begins with their hands, which the rail holds up beside their ears: it takes those down, and gives them back to them. It loosens the
//! collar. It undoes the buttons, from the bottom up. It draws off a shoe with the heel of it in the hollow of its hand, and then the other,
//! and stands them in line. Whatever they have in their pockets it takes out, holds up to a glass, considers, and files: behind it there is
//! a wall of pigeonholes, and in each of those lies something that was somebody's, with a number to it. Photographs it looks at for longer.
//! There are none in the pigeonholes. There is a slit in the linen, on the left side, and corners of paper stand out of it.
//!
//! It folds everything. When it has done it brushes their hair, and the dust off their sleeve, and holds up a mirror, so that they can see. It
//! is the last time that anybody will do up or undo anything of theirs, and it knows how that ought to be done.

use super::shapes::{Skin, OILED};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::PI;

// ---- the beats
const TAKE: u8 = 1;
const LOOK: u8 = 2;
const COLLAR: u8 = 3;
const BUTTONS: u8 = 4;
const COAT: u8 = 5;
const FOLD: u8 = 6;
const SHOE: u8 = 7;
const POCKET: u8 = 8;
const FILE: u8 = 9;
const PHOTO: u8 = 10;
const GLASSES: u8 = 11;
const RING: u8 = 12;
const BUNDLE: u8 = 13;
const BRUSH: u8 = 14;
const MIRROR: u8 = 15;
const WAIT: u8 = 16;
const LET: u8 = 17;
const APRON: u8 = 18;
const NUMBER: u8 = 19;

/// What there is in pockets, and otherwise about them: the last three bits of what a beat is about.
const KEYS: u8 = 0;
const WATCH: u8 = 1;
const SPECS: u8 = 2;
const PAPER: u8 = 3;
const FACE: u8 = 4;
const BAND: u8 = 5;
const GLOVE: u8 = 6;
const TIE: u8 = 7;
/// And the others: their things lie folded on the stool; the left shoe stands in the row, and the right one.
const LIES: u8 = 8;
const SHOD: [u8; 2] = [16, 32];

// ---- the joints
const BUST: u8 = 1;
/// the arms, six numbers to each: shoulder, elbow, wrist, the fingers in two lengths, the thumb. Left and right, from above downwards
const ARMS: u8 = 10;
const fn arm(h: usize) -> [u8; 3] {
    let i = ARMS + 6 * h as u8;
    [i, i + 1, i + 2]
}
const NECK: [u8; 3] = [60, 61, 62];
const FLIP: [u8; 2] = [63, 64];
const CLOTH: u8 = 70;
const SLEEVE: [u8; 2] = [71, 72];
const TAIL: u8 = 73;
const PILE: u8 = 74;
const SHOES: [u8; 2] = [75, 76];
const THING: u8 = 80;
const BRISTLE: u8 = 90;
const GLASS: u8 = 91;
const BIB: u8 = 92;
const BADGE: u8 = 93;
const FLAP: u8 = 94;
const TREAD: u8 = 95;
const WHEEL: u8 = 96;

/// Where they hang, the end of the neck, and stay.
const RAILED: Vec3 = Vec3::new(0.0, 90.0, -48.0);
/// The middle of the dummy, and where the eight arms come out of it; how long each length of them is.
const WAIST: Vec3 = Vec3::new(0.0, 92.0, -12.0);
const LONG: f32 = 41.0;
fn root(h: usize) -> Vec3 {
    let (q, i) = (LR[h % 2], h / 2);
    Vec3::new(q * [8.4, 9.4, 8.8, 7.4][i], [112.0, 106.6, 101.0, 95.0][i], -12.0 + [-1.4, 0.4, 1.4, 1.0][i])
}
/// The same with the elbow and the wrist, as they are drawn.
fn limb(h: usize) -> [Vec3; 3] {
    let (q, i) = (LR[h % 2], h / 2);
    let a = root(h);
    let b = a + Vec3::new(q * 0.80, [0.50, 0.25, -0.05, -0.35][i], -0.42).normalize() * LONG;
    [a, b, b + Vec3::new(-q * 0.62, -0.62, -0.45).normalize() * LONG]
}
/// From the wrist to the hollow of the hand, and to where the thumb meets the fingers, as they are drawn: the fingers down, the palm to the front.
const HOLLOW: Vec3 = Vec3::new(0.0, -4.8, -1.0);
const NIP: Vec3 = Vec3::new(0.0, -8.6, -2.9);
/// The neck of brass: both lengths of it alike, or it would turn over when it is folded up close.
const NECKS: [[f32; 3]; 3] = [[0.0, 121.0, -12.0], [0.0, 148.0, -31.0], [0.0, 117.0, -42.4]];

/// The stool, the row of shoes, the hatch the bundle goes in by, and the hooks.
const STOOL: Vec3 = Vec3::new(-29.0, 23.4, -20.0);
const ROW: Vec3 = Vec3::new(28.0, 16.6, -9.0);
const CHUTE: Vec3 = Vec3::new(46.0, 34.0, 12.0);

/// One leaf of the screen: where it begins, which way it goes, how far it is turned.
#[derive(Clone, Copy)]
struct Leaf {
    o: Vec3,
    q: f32,
}
const FOLDED: f32 = 28.7;
impl Leaf {
    const MIDDLE: Leaf = Leaf { o: Vec3::new(0.0, 0.0, 33.0), q: 0.0 };
    fn side(q: f32) -> Leaf {
        Leaf { o: Vec3::new(q * 19.6, 0.0, 32.0), q }
    }
    fn turn(&self) -> Quat {
        Quat::from_rotation_y((self.q * FOLDED).to_radians())
    }
    /// So far along it, so high, and so far before it.
    fn at(&self, u: f32, y: f32, d: f32) -> Vec3 {
        let s = if self.q < 0.0 { -1.0 } else { 1.0 };
        self.o + self.turn() * Vec3::new(s * u, 0.0, -d) + Vec3::Y * y
    }
    fn b(&self, m: &mut M, [u, y, d]: [f32; 3], [w, h, t]: [f32; 3], tex: &str, c: Rgb) {
        let p = self.at(u, y, d);
        m.r(p.x, p.y, p.z, w, h, t, [0.0, self.q * FOLDED, 0.0], tex, c);
    }
    /// A picture on it, that looks to the front.
    fn card(&self, m: &mut M, [u, y, d]: [f32; 3], [w, h]: [f32; 2], tex: &str, c: Rgb) {
        let (o, x) = (self.at(u, y, d), self.turn() * Vec3::X * w * 0.5);
        let v = Vec3::Y * h * 0.5;
        m.decal([(o + x + v).into(), (o + x - v).into(), (o - x - v).into(), (o - x + v).into()], tex, c);
    }
}
/// The pigeonhole each of those things goes into that are taken off somebody: on which leaf, in which column and row.
const fn spot(kind: u8) -> (f32, usize, usize) {
    [(1.0, 0, 3), (-1.0, 1, 2), (1.0, 1, 2), (-1.0, 0, 1), (1.0, 9, 9), (1.0, 2, 3), (-1.0, 2, 1), (1.0, 1, 4)][(kind & 7) as usize]
}
/// And where in that it is held by, when it stands there.
fn hole(kind: u8) -> Vec3 {
    hole_on(kind, spot(kind).0)
}
/// (There are two for rings, one on either side.)
fn hole_on(kind: u8, q: f32) -> Vec3 {
    let (_, c, r) = spot(kind);
    let low = [6.0, 3.1, 6.6, 6.9, 0.0, 6.6, 6.9, 0.2][(kind & 7) as usize];
    Leaf::side(q).at(5.4 + 9.2 * c as f32, cell(q, r) - low, -1.4)
}
/// How high the middle of a row of them is.
fn cell(q: f32, r: usize) -> f32 {
    if q < 0.0 { 65.6 + 14.8 * r as f32 } else { 52.0 + 14.8 * r as f32 }
}
/// The slit in the linen; and where the brush hangs, the mirror, the apron, the number.
const SLIT: Vec3 = Vec3::new(-3.8, 103.4, -18.6);
fn hook(n: usize) -> Vec3 {
    match n { 0 => Leaf::side(-1.0).at(20.0, 53.0, 4.6), 1 => Leaf::side(-1.0).at(9.0, 53.0, 4.6), 2 => Leaf::side(1.0).at(9.0, 40.6, 3.4), _ => Leaf::side(1.0).at(19.0, 40.6, 2.6) }
}
/// Where a coat hangs that nobody has on.
fn peg() -> Vec3 {
    Leaf::side(-1.0).at(32.0, 53.4, 3.6)
}

/// What it is made of: wood, linen, shirts, gloves.
#[derive(Clone, Copy)]
struct Taste {
    wood: (&'static str, Rgb),
    dark: (&'static str, Rgb),
    linen: (&'static str, Rgb),
    shirt: Rgb,
    glove: Rgb,
    silk: &'static str,
    gold: Rgb,
    lamp: Rgb,
}
impl Taste {
    fn of(s: &Look) -> Taste {
        let kuro = s.culture == 3;
        let (wood, dark) = match (s.tier, kuro) {
            (0, _) => (("grey_planks", hx(0xC8B8A0)), ("grey_planks", hx(0x6A6058))),
            (1, false) => (("oak_planks", hx(0xC0A890)), ("dark_planks", W)),
            (_, false) => (("teak_planks", hx(0xB89078)), ("dark_planks", hx(0xD8C8C0))),
            (1, true) => (("dark_planks", W), ("cladding_black", W)),
            (_, true) => (("cladding_black", hx(0xE8E8F4)), ("cladding_black", hx(0xA0A0AC))),
        };
        let linen = if kuro { ("cloth", hx(0x3A3844)) } else { (["sackcloth", "sailcloth", "sailcloth", "cloth", "cloth"][s.tier.min(4) as usize], [hx(0xD8C8A8), hx(0xDCCCAC), W, hx(0xF0E0C4), hx(0xF4E8D4)][s.tier.min(4) as usize]) };
        Taste {
            wood,
            dark,
            linen,
            shirt: if kuro { hx(0x34343E) } else if s.tier == 0 { hx(0xC8BCA4) } else { hx(0xF4F0E8) },
            glove: if s.tier == 0 { hx(0xDCD4C4) } else { W },
            silk: if kuro { "damask_blue" } else if s.tier < 2 { "damask_faded" } else { "damask_red" },
            gold: [hx(0x8A6A44), hx(0xB48C50), hx(0xD8A858), hx(0xF0C060), hx(0xF6CC70)][s.tier.min(4) as usize],
            lamp: if kuro { hx(0xC0ECFF) } else { hx(0xFFDCA0) },
        }
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let t = Taste::of(s);
    let on = f > 0.5;
    screen(m, &k, &t, on);
    bench(m, &t, s);
    dummy(m, &k, &t, on);
    belongings(m, &t);
    behind(m, &k, &t);
}

/// On the other side of the screen, where customers do not go: what it really is hangs there by its ribs, and reaches through; and there is a basket.
fn behind(m: &mut M, k: &Skin, t: &Taste) {
    let z = 45.0;
    m.spine([0.0, 4.0, z], [0.0, 126.0, z], 10, 5.6, [0.0, 0.0, 1.0], 1.0, k.bone, k.tint.scale(0.9));
    for (i, y) in [58.0f32, 74.0, 90.0, 106.0].into_iter().enumerate() {
        // hooked into the boards, like something that means to stay
        let w = [12.0, 15.0, 16.0, 13.0][i];
        for q in LR {
            m.horn(&[[q * 1.6, y, z], [q * w * 0.5, y + 3.0, z + 1.6], [q * w * 0.9, y - 1.0, z - 0.4], [q * w, y - 4.6, z - 4.6]], &[1.5, 1.4, 1.2, 0.5], 6, k.bone, k.tint);
        }
    }
    // strands of it, one to each arm, through a hole somebody has sawn, and into the back of the linen
    m.r(0.0, 99.0, 41.8, 9.0, 11.0, 0.7, [0.0; 3], "cast_black", W);
    m.r(0.0, 99.0, 32.5, 10.0, 12.0, 0.7, [0.0; 3], "cast_black", hx(0x706A6C));
    // (two combs keep them apart)
    for (y, z) in [(97.6f32, 18.0f32), (98.2, 4.0)] {
        m.r(0.0, y, z, 10.6, 11.6, 1.3, [0.0; 3], k.plate, k.coat);
    }
    for i in 0..4 {
        for q in LR {
            let y = 95.0 + 2.8 * i as f32;
            let sag = 2.0 + 1.3 * ((i * 2) as f32 + q).sin();
            m.horn(&[[q * 2.4, y, 32.6], [q * (3.4 + 0.4 * i as f32), y - sag * 0.8, 18.0], [q * 3.0, y - sag * 0.6, 4.0], [q * 2.6, y + 1.0, -6.6]], &[0.62, 0.55, 0.6, 0.8], 4, "bio_sinew", hx(0xC4A8A0));
            m.horn(&[[q * 2.2, y, 41.6], [q * 1.6, y - 3.0, z + 1.0]], &[0.62, 0.8], 4, "bio_sinew", hx(0xC4A8A0));
        }
    }
    for q in LR {
        m.gut(&[[q * 6.0, 2.0, 43.6], [q * 9.0, 30.0, 45.0], [q * 5.0, 62.0, 47.0], [q * 3.0, 84.0, 46.0]], 1.5, if q < 0.0 { "bio_conduit" } else { "windpipe" }, if q < 0.0 { W } else { hx(0x3A3A40) });
    }
    // ---- where it all comes down that goes in at the hatch. It is emptied in the mornings
    let (x, z) = (41.0, 36.6);
    m.t(x, 0.0, z, 24.0, 1.6, 17.0, t.wood.0, t.wood.1);
    for q in LR {
        m.t(x + q * 11.6, 1.4, z, 0.9, 17.0, 17.0, "wicker", W);
        m.t(x, 1.4, z + q * 8.2, 24.0, 17.0, 0.9, "wicker", W);
        m.t(x + q * 12.0, 17.8, z, 1.5, 1.5, 18.6, t.dark.0, t.dark.1);
        m.t(x, 17.8, z + q * 8.8, 25.0, 1.5, 1.5, t.dark.0, t.dark.1);
    }
    for i in 0..7 {
        let h = |n: i64| m.s.h(1700 + 10 * i + n) - 0.5;
        let c = [hx(0x6A5A48), hx(0x4A5A6A), hx(0x8A3A3C), hx(0xC8C0A8), hx(0x4A5A44), hx(0x3A3440), hx(0x9A7A50)][i as usize];
        let (px, py, pz) = (x + 6.4 * ((i % 3) as f32 - 1.0) + 2.0 * h(0), [11.0, 12.0, 11.0, 17.4, 18.6, 17.6, 23.6][i as usize], z + 3.0 * h(1));
        let e = [14.0 * h(2), 70.0 * h(3), 16.0 * h(4)];
        m.r(px, py, pz, 9.6, 5.4, 8.0, e, if i % 2 == 0 { "cloth_twill" } else { "cloth_rib" }, c);
        m.r(px, py, pz, 9.9, 5.7, 0.5, e, "rope", W);
        m.r(px, py, pz, 0.5, 5.75, 8.3, e, "rope", W);
    }
}

/// A folding screen of three leaves, as they stand in rooms where people undress; and it is pigeonholes from top to bottom.
fn screen(m: &mut M, k: &Skin, t: &Taste, on: bool) {
    let post = |m: &mut M, l: Leaf, u: f32, r: f32| {
        let a = l.at(u, 0.0, 0.0);
        let at = |y: f32| [a.x, y, a.z];
        m.horn(&[at(0.0), at(5.0), at(9.0), at(40.0), at(44.0), at(92.0), at(136.0)], &[r * 1.6, r * 1.3, r * 0.9, r * 0.8, r * 1.2, r * 0.8, r], 7, k.bone, k.tint);
        m.horn(&[at(135.0), at(139.0), at(142.4), at(147.0)], &[r * 1.5, r * 1.0, r * 1.5, r * 0.2], 7, k.bone, k.tint);
        for y in [9.0f32, 40.0, 44.0, 92.0] {
            m.horn(&[at(y - 1.6), at(y + 1.6)], &[r * 1.35, r * 1.25], 7, k.bone, k.tint.scale(0.9));
        }
    };
    let mut n = 0i64;
    for (l, from, cols, rows, base, left) in [(Leaf::MIDDLE, -13.8, 4usize, 6usize, 52.0f32, 0.0f32), (Leaf::side(-1.0), 5.4, 4, 5, 65.6, -1.0), (Leaf::side(1.0), 5.4, 4, 6, 52.0, 1.0)] {
        let (w, h) = (9.2, 14.8);
        let mid = from + w * (cols as f32 - 1.0) * 0.5;
        let (wide, low) = (w * cols as f32, base - h * 0.5);
        let high = h * rows as f32;
        // behind, and the boards between them
        l.b(m, [mid, low + high * 0.5, -8.2], [wide + 1.0, high + 1.0, 0.9], t.dark.0, t.dark.1);
        for i in 0..=cols {
            l.b(m, [from + w * (i as f32 - 0.5), low + high * 0.5, -3.8], [0.8, high + 0.8, 8.0], t.wood.0, t.wood.1);
        }
        for i in 0..=rows {
            l.b(m, [mid, low + h * i as f32, -3.8], [wide + 0.6, 0.8, 7.9], t.wood.0, t.wood.1.scale(0.94));
        }
        // below them: panels, and silk where a screen has silk
        l.b(m, [mid, low * 0.5 + 2.0, -5.0], [wide + 0.6, low - 5.0, 2.0], t.silk, W);
        l.b(m, [mid, 4.0, -3.4], [wide + 1.0, 3.0, 4.0], t.wood.0, t.wood.1);
        l.b(m, [mid, low - 1.6, -3.4], [wide + 1.0, 2.4, 6.0], t.wood.0, t.wood.1);
        // over them a bow of bone, that ends in a curl at each end
        let y = low + high;
        let p = |u: f32, y: f32| l.at(mid + u, y, -3.0).to_array();
        m.horn(&[p(-wide * 0.5, y + 0.6), p(-wide * 0.36, y + 5.0), p(-wide * 0.14, y + 6.4), p(0.0, y + 8.6), p(wide * 0.14, y + 6.4), p(wide * 0.36, y + 5.0), p(wide * 0.5, y + 0.6)], &[1.6, 1.5, 1.2, 1.9, 1.2, 1.5, 1.6], 6, k.bone, k.tint);
        l.b(m, [mid, y + 2.6, -3.0], [wide * 0.72, 5.0, 1.0], t.silk, hx(0xD0C8C0));
        for r in 0..rows {
            for c in 0..cols {
                n += 1;
                let (u, y) = (from + w * c as f32, base + h * r as f32);
                // (these are kept free for what is still to come)
                if (0..8u8).any(|x| spot(x) == (left, c, r) || x == BAND && left < 0.0 && spot(x) == (1.0, c, r)) {
                    tag(m, l, u, y, n, t);
                    continue;
                }
                // whoever hangs before the middle of it hides the lowest of these
                if left != 0.0 || r > 0 {
                    keepsake(m, l, u, y - h * 0.5 + 0.36, n, t);
                    tag(m, l, u, y, n, t);
                }
            }
        }
    }
    for (l, u, r) in [(Leaf::side(-1.0), 0.0, 1.5), (Leaf::side(1.0), 0.0, 1.5), (Leaf::side(-1.0), 38.4, 1.7), (Leaf::side(1.0), 38.4, 1.7)] {
        post(m, l, u, r);
    }
    // ---- a rail with what it brushes and combs with; and the hooks for the others
    let l = Leaf::side(-1.0);
    m.horn(&[l.at(1.0, 55.0, 4.0).into(), l.at(37.4, 55.0, 4.0).into()], &[0.7], 7, "brushed", t.gold);
    for u in [1.6f32, 37.0] {
        m.horn(&[l.at(u, 55.0, 4.6).into(), l.at(u, 55.0, -2.0).into()], &[1.0, 1.4], 6, "brushed", t.gold);
    }
    let shears = l.at(27.0, 53.8, 4.8);
    for q in LR {
        m.taper((shears + Vec3::new(q * 0.3, 0.8, 0.0)).into(), (shears + Vec3::new(-q * 1.0, -4.0, 0.0)).into(), [1.0, 0.4], [1.2, 0.4], 0.0, "brushed", W);
        m.horn(&[(shears + Vec3::new(-q * 1.0, -4.0, 0.0)).into(), (shears + Vec3::new(-q * 2.2, -6.0, 0.0)).into(), (shears + Vec3::new(-q * 1.0, -7.6, 0.0)).into()], &[0.5], 4, "cast_black", W);
    }
    for (n, d) in [(2usize, 3.6f32), (3, 2.8)] {
        let h = hook(n);
        m.horn(&[(h + Vec3::Y * 1.0).into(), (h + Leaf::side(1.0).turn() * Vec3::Z * (d + 5.0) + Vec3::Y * 1.4).into()], &[0.5, 1.0], 5, "brushed", t.gold);
    }
    // ---- a brass mouth, where the bundles go. It has a lip, that has been polished by them
    let r = Leaf::side(1.0);
    for (dy, h) in [(8.0f32, 1.8f32), (-7.6, 2.2)] {
        r.b(m, [30.0, 34.0 + dy, 0.6], [17.0, h, 4.0], "brushed", t.gold);
    }
    for q in LR {
        r.b(m, [30.0 + q * 7.7, 34.2, 0.6], [1.8, 14.0, 3.8], "brushed", t.gold);
    }
    r.b(m, [30.0, 34.2, -2.8], [13.8, 13.6, 3.2], "cast_black", hx(0x606068));
    let hinge = r.at(30.0, 41.0, 0.9);
    m.joint(FLAP, hinge.into(), |m| {
        r.b(m, [30.0, 34.3, 0.9], [13.2, 13.0, 0.8], "brushed", t.gold.scale(0.86));
        r.b(m, [30.0, 29.6, 1.7], [6.0, 1.0, 1.2], "brushed", t.gold);
    });
    // ---- two lamps with shades of green glass, so that there is no shadow on the work
    for q in LR {
        let a = Leaf::side(q).at(1.0, 137.0, 1.0);
        let c = Vec3::new(q * 20.0, 138.0, -17.0);
        let line = [a, a + Vec3::new(0.0, 7.0, -10.0), c + Vec3::new(0.0, 9.0, 4.0), c + Vec3::Y * 4.6];
        m.horn(&line.map(|p| p.to_array()), &[1.0, 0.8, 0.8, 1.2], 6, "brushed", t.gold);
        for p in &line[1..3] {
            m.horn(&[(*p - Vec3::X * 1.3).into(), (*p + Vec3::X * 1.3).into()], &[1.3], 7, "brushed", t.gold);
        }
        m.lathe(c.into(), [0.0, 1.0, 0.0], &[[7.0, -2.4], [6.4, 0.6], [3.4, 3.6], [1.4, 5.2]], 12, "glazed_green", hx(0xA0D0B0));
        m.lathe(c.into(), [0.0, 1.0, 0.0], &[[1.3, 5.0], [3.1, 3.3], [6.0, 0.4], [6.7, -2.4]], 12, "plaster_cream", W);
        m.glow = on;
        m.lathe(c.into(), [0.0, 1.0, 0.0], &[[0.1, -2.0], [1.7, -1.2], [1.8, 1.0], [0.9, 3.4]], 8, if on { "lamp_warm" } else { "glass_dark" }, if on { t.lamp } else { W });
        m.glow = false;
    }
}
/// A number on a card, for each of them: it hangs from the edge of the board.
fn tag(m: &mut M, l: Leaf, u: f32, y: f32, n: i64, t: &Taste) {
    let lean = m.s.h(900 + n) - 0.5;
    l.card(m, [u + 2.5 + lean, y - 7.4, 0.62], [0.6, 0.6], "brushed", t.gold);
    l.card(m, [u + 2.5 + lean, y - 9.3, 0.50], [2.8, 3.4], if n % 5 == 0 { "label" } else { "bio_tag" }, hx(0xF0E8D8));
}
/// In which of them that drawing is: at the height of one's eyes, on the right as one comes in.
const TAILOR: i64 = 59;
/// Something that was somebody's. There are eleven sorts of them, and no two are the same.
fn keepsake(m: &mut M, l: Leaf, u: f32, y: f32, n: i64, t: &Taste) {
    let h = |i: i64| m.s.h(1000 + 17 * n + i);
    let what = if n == TAILOR { 4 } else { (h(0) * 12.6) as usize };
    let (a, c) = (h(1) - 0.5, [hx(0x8A3A30), hx(0x3A5A7A), hx(0x5A6A3A), hx(0xB08A40), hx(0x6A4A6A), hx(0x4A4038)][(h(2) * 5.99) as usize]);
    let (h3, h4) = (h(3), h(4));
    let u = u + a * 1.6;
    let gold = t.gold;
    let b = |m: &mut M, at: [f32; 3], w: [f32; 3], tx: &str, c: Rgb| l.b(m, [u + at[0], y + at[1], at[2]], w, tx, c);
    match what {
        // spectacles, folded and not
        0 => { for q in LR { b(m, [q * 1.7, 1.1, -1.6], [2.4, 2.2, 0.3], "glass_dark", W); b(m, [q * 2.9, 1.2, -3.3], [0.3, 0.4, 3.8], "brushed", gold) } b(m, [0.0, 1.5, -1.6], [1.2, 0.4, 0.4], "brushed", gold) }
        // keys
        1 => { for i in 0..3 { b(m, [-1.6 + 1.5 * i as f32, 0.2 + 0.1 * i as f32, -2.6 + 0.7 * i as f32], [0.7, 0.4, 4.0], "brushed", if i == 1 { gold } else { OILED }) } b(m, [0.0, 0.3, -5.0], [2.6, 0.6, 2.4], "brushed", gold) }
        // a pair of gloves, one on the other
        2 => { b(m, [0.0, 0.45, -3.2], [3.0, 0.9, 5.0], "leather", c); b(m, [0.5, 1.3, -3.0], [2.9, 0.9, 4.8], "leather", c.scale(1.1)); b(m, [-1.6, 1.2, -2.0], [1.4, 0.7, 2.2], "leather", c) }
        // a watch on its back
        3 => { b(m, [0.0, 1.9, -2.4], [3.2, 3.2, 1.0], "brushed", gold); l.card(m, [u, y + 1.9, -1.84], [2.7, 2.7], "clock", W); b(m, [0.0, 0.25, -3.6], [1.6, 0.5, 5.0], "leather", c) }
        // a drawing, that has been folded small and opened again. There is one of them on which somebody has drawn a tailor
        4 | 5 => { let tx = if n == TAILOR { "crayon_tall" } else if h3 > 0.36 { "crayon_home" } else { "sketch_map" }; l.card(m, [u, y + 3.75, -4.2], [7.2, 7.4], tx, W); b(m, [0.0, 3.75, -4.7], [7.3, 7.5, 0.4], "paper", W) }
        // two books
        6 => { b(m, [0.0, 0.7, -3.2], [5.4, 1.4, 4.4], "leather", c); b(m, [0.3, 1.95, -3.0], [4.6, 1.2, 4.0], "leather", hx(0x3A4438)); b(m, [0.0, 0.7, -1.02], [5.0, 1.0, 0.2], "paper", W) }
        // letters, with a ribbon
        7 => { b(m, [0.0, 1.3, -3.4], [5.6, 2.6, 3.8], "paper", W); b(m, [0.0, 1.35, -3.4], [0.9, 2.8, 4.0], "velvet", hx(0xB03A48)); l.card(m, [u, y + 4.9, -5.4], [5.0, 4.6], "bill_order", W); b(m, [0.0, 4.9, -5.7], [5.1, 4.7, 0.5], "paper", W) }
        // a cup without an ear
        8 => { let p = l.at(u, y, -3.0); m.lathe(p.into(), [0.0, 1.0, 0.0], &[[1.2, 0.0], [2.0, 1.8], [2.1, 4.0], [1.7, 3.8], [1.2, 1.0], [0.0, 0.8]], 7, "delft", W) }
        // a bird, of wood; it had wheels
        9 => { let p = l.at(u, y, -3.0); let s = if h4 > 0.5 { 1.0 } else { -1.0 }; m.taper((p + Vec3::new(-s * 2.0, 1.2, 0.0)).into(), (p + Vec3::new(s * 1.4, 2.8, 0.0)).into(), [1.4, 1.2], [2.0, 1.6], 0.0, "oak_planks", c); m.taper((p + Vec3::new(s * 1.2, 2.6, 0.0)).into(), (p + Vec3::new(s * 2.0, 4.8, 0.0)).into(), [1.5, 1.3], [1.0, 1.0], 0.0, "oak_planks", c); m.b(p.x, p.y, p.z, 1.8, 1.4, 1.0, "oak_planks") }
        // a purse; a mouth organ on it
        10 => { b(m, [0.0, 1.4, -3.4], [4.8, 2.8, 2.2], "leather", c); b(m, [0.0, 2.9, -3.4], [4.4, 0.5, 1.2], "brushed", gold); b(m, [0.4, 0.6, -1.4], [4.6, 1.2, 1.2], "brushed", W) }
        // a cap
        11 => { let p = l.at(u, y, -3.4); m.lathe(p.into(), [0.0, 1.0, 0.0], &[[2.7, 0.0], [3.0, 1.0], [2.4, 2.8], [0.0, 3.4]], 7, "knit", c); b(m, [0.0, 0.3, -0.8], [3.8, 0.5, 2.2], "cloth_twill", c) }
        // nothing yet, or not any more
        _ => {}
    }
}

/// What it stands on: a sewing table with a treadle that nobody treads, a stool for what has been folded, and the shoes.
fn bench(m: &mut M, t: &Taste, s: &Look) {
    let z = WAIST.z;
    m.t(0.0, 22.0, z, 37.0, 1.8, 15.0, t.wood.0, t.wood.1);
    m.t(0.0, 20.6, z, 34.0, 1.5, 12.6, t.dark.0, t.dark.1);
    for q in LR {
        // cast iron, with a good deal of trouble taken over it
        let x = q * 15.4;
        m.horn(&[[x, 20.8, z - 5.0], [x, 15.0, z - 1.0], [x, 9.0, z - 3.6], [x, 3.4, z - 7.0], [x, 0.1, z - 9.0]], &[1.0, 0.8, 0.9, 0.9, 1.2], 6, "cast_black", W);
        m.horn(&[[x, 20.8, z + 5.0], [x, 15.0, z + 1.0], [x, 9.0, z + 3.6], [x, 3.4, z + 7.0], [x, 0.1, z + 9.0]], &[1.0, 0.8, 0.9, 0.9, 1.2], 6, "cast_black", W);
        m.horn(&[[x, 9.0, z - 3.6], [x, 6.6, z], [x, 9.0, z + 3.6]], &[0.6], 5, "cast_black", W);
        m.horn(&[[x, 15.2, z - 1.4], [x, 15.2, z + 1.4]], &[1.3], 7, "cast_black", W);
    }
    m.horn(&[[-15.4, 6.0, z], [15.4, 6.0, z]], &[0.6], 5, "brushed", OILED);
    m.joint(TREAD, [0.0, 6.0, z], |m| {
        m.b(0.0, 5.2, z, 13.0, 0.8, 10.4, "bio_grate");
        for q in LR {
            m.b(q * 6.6, 5.0, z, 0.9, 1.3, 11.0, "cast_black");
            m.b(0.0, 5.0, z + q * 5.2, 14.0, 1.3, 0.9, "cast_black");
        }
    });
    m.joint(WHEEL, [18.0, 12.6, z + 1.0], |m| m.flywheel([18.0, 12.6, z + 1.0], [1.0, 0.0, 0.0], 8.2, 1.4, 5, "cast_black", W));
    m.horn(&[[15.0, 12.6, z + 1.0], [19.6, 12.6, z + 1.0]], &[1.0], 6, "brushed", OILED);
    for d in [-6.0f32, 7.4] {
        m.taper([18.0, 12.6, z + 1.0 + d], [17.2, 22.4, z + d * 0.4], [0.7, 0.5], [0.7, 0.5], 0.0, "leather", W);
    }
    // the post of the dummy, turned
    m.lathe([0.0, 23.6, z], [0.0, 1.0, 0.0], &[[5.4, 0.0], [5.0, 1.4], [2.6, 3.0], [2.0, 8.0], [3.0, 12.0], [2.2, 15.0], [1.7, 30.0], [1.6, 46.0], [2.9, 50.0], [2.0, 54.0], [3.4, 58.0], [4.0, 62.0]], 9, t.dark.0, t.dark.1);
    // on the table: a cushion with pins, reels, the book, and cards that have not got a number yet
    m.lathe([-13.0, 23.8, z - 3.0], [0.0, 1.0, 0.0], &[[2.6, 0.0], [3.0, 1.2], [2.0, 2.6], [0.0, 3.0]], 8, "velvet", hx(0x9A3038));
    for i in 0..5 {
        let (s, c) = (i as f32 * 1.26).sin_cos();
        m.horn(&[[-13.0 + s * 1.0, 25.6, z - 3.0 + c * 1.0], [-13.0 + s * 2.4, 28.4, z - 3.0 + c * 2.4]], &[0.12], 4, "brushed", W);
    }
    for (i, c) in [hx(0xF0F0F0), hx(0x9A2A30), hx(0x2A2A34)].into_iter().enumerate() {
        m.horn(&[[-15.4 + 3.2 * i as f32, 23.8, z + 4.6], [-15.4 + 3.2 * i as f32, 26.8, z + 4.6]], &[1.2], 7, "cloth_rib", c);
    }
    m.r(9.4, 24.2, z - 1.0, 7.4, 0.9, 9.0, [0.0, 7.0, 0.0], "paper", W);
    m.r(9.4, 24.72, z - 1.0, 6.8, 0.16, 8.2, [0.0, 7.0, 0.0], "ledger_page", W);
    m.r(14.6, 24.3, z - 4.0, 2.8, 1.1, 3.6, [0.0, -12.0, 0.0], "label", W);

    // ---- the stool
    let o = STOOL;
    m.lathe([o.x, 0.0, o.z], [0.0, 1.0, 0.0], &[[7.4, 18.4], [8.0, 19.4], [7.8, 21.6], [6.0, 23.2], [0.0, 23.6]], 12, "velvet", if s.culture == 3 { hx(0x4A3A7A) } else { hx(0x8A2A34) });
    m.lathe([o.x, 0.0, o.z], [0.0, 1.0, 0.0], &[[0.1, 17.4], [7.0, 17.4], [7.8, 18.6]], 12, t.wood.0, t.wood.1);
    for i in 0..3 {
        let (s, c) = (i as f32 * 2.094 + 0.4).sin_cos();
        m.horn(&[[o.x + s * 4.6, 18.0, o.z + c * 4.6], [o.x + s * 5.4, 11.0, o.z + c * 5.4], [o.x + s * 6.4, 5.0, o.z + c * 6.4], [o.x + s * 7.4, 0.1, o.z + c * 7.4]], &[1.3, 1.0, 1.2, 1.1], 6, t.dark.0, t.dark.1);
    }
    // ---- the shoes. They stand in line, and the line goes on
    let (x, y, z) = (40.0, ROW.y - 1.2, ROW.z + 1.0);
    for (dy, d) in [(0.0f32, 12.0f32), (-10.0, 12.0)] {
        m.t(x, y + dy - 0.9, z, 30.0, 1.0, d, t.wood.0, t.wood.1);
    }
    for (dx, dz) in [(-14.4f32, -5.4f32), (14.4, -5.4), (-14.4, 5.4), (14.4, 5.4)] {
        m.t(x + dx, 0.0, z + dz, 1.2, y + 1.6, 1.2, t.dark.0, t.dark.1);
    }
    for row in 0..2 {
        for i in 0..4 {
            // (the first place on the upper board is kept free)
            if row == 0 && i == 0 { continue }
            let n = (row * 4 + i) as i64;
            let (h0, h1, h2) = (m.s.h(1500 + n), m.s.h(1530 + n), m.s.h(1560 + n));
            let c = [hx(0x3A2A22), hx(0x7A4A2A), hx(0x2A2A30), hx(0x8A3038), hx(0xC8B890), hx(0x4A5A68)][(h0 * 5.99) as usize];
            let l = 6.0 + 1.6 * h1;
            for (q, side) in LR.into_iter().enumerate() {
                if n == 6 && q == 1 { continue }
                shoe(m, Vec3::new(x - 12.0 + 7.2 * i as f32 + side * 1.7, y - 10.0 * row as f32 + 0.1, z + 0.6), l, c, h2 > 0.55);
            }
        }
    }
}
/// One shoe, its toe to the front; its heel is over `o`.
fn shoe(m: &mut M, o: Vec3, l: f32, c: Rgb, high: bool) {
    m.taper([o.x, o.y + 0.9, o.z + 2.4], [o.x, o.y + 0.8, o.z + 2.4 - l], [2.5, 1.8], [2.1, 1.4], 0.0, "leather", c);
    m.taper([o.x, o.y + 1.4, o.z + 1.4], [o.x, o.y + if high { 5.6 } else { 3.0 }, o.z + 1.6], [2.4, 3.0], [2.1, 2.6], 0.0, "leather", c.scale(0.92));
}

/// The dummy: linen, sewn up the front and down both sides. Where the seams have been let out it is laced, and out of there come the arms.
fn dummy(m: &mut M, k: &Skin, t: &Taste, on: bool) {
    let o = WAIST;
    m.joint(BUST, o.into(), |m| {
        // how high, how broad, how deep, and how far forward the middle of it is
        let rings = [[-10.0, 7.6, 5.6, 0.0], [-6.0, 8.4, 6.2, 0.0], [2.0, 6.6, 5.0, 0.2], [10.0, 8.6, 6.8, -0.8], [17.0, 9.8, 6.2, -0.4], [21.4, 8.0, 5.0, 0.0], [24.4, 3.8, 3.4, 0.2], [27.4, 3.1, 3.0, 0.2]];
        const N: usize = 12;
        let at = |r: [f32; 4], i: usize| { let (s, c) = (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos(); o + Vec3::new(s * r[1], r[0], r[3] - c * r[2]) };
        let mut skin = vec![];
        for w in rings.windows(2) {
            for i in 0..N {
                let j = (i + 1) % N;
                let q = [at(w[1], i), at(w[0], i), at(w[0], j), at(w[1], j)];
                let out = (q[0] + q[1] + q[2] + q[3]) * 0.25 - o.with_y((q[0].y + q[1].y) * 0.5);
                let n = (q[1] - q[0]).cross(q[2] - q[1]);
                skin.push((if n.dot(out) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }, w[0][0] + 10.0));
            }
        }
        m.faces(o + Vec3::Y * 8.7, Vec3::new(8.4, 18.9, 6.0), Quat::IDENTITY, t.linen.0, t.linen.1, skin);
        m.lathe((o - Vec3::Y * 10.0).into(), [0.0, -1.0, 0.0], &[[7.4, 0.0], [5.0, 1.4], [0.0, 1.8]], 12, t.dark.0, t.dark.1);
        // the seam up the front, a cross-stitch at each end of it; and a number, in ink
        for i in 0..7 {
            let r = [-9.0 + 4.6 * i as f32, 0.0, 0.0, 0.0];
            let z = [5.9, 6.2, 5.4, 6.4, 7.8, 7.4, 6.2][i];
            m.r(0.0, o.y + r[0] + 1.2, o.z - z, 0.3, 3.4, 0.4, [0.0; 3], "cloth", hx(0x5A4A3A));
        }
        // the cap where the neck ends
        m.lathe((o + Vec3::new(0.0, 27.0, 0.2)).into(), [0.0, 1.0, 0.0], &[[3.6, 0.0], [3.7, 1.0], [2.4, 1.8], [1.6, 2.4]], 10, t.wood.0, t.wood.1);
        // a tape round its neck, both ends of it hanging down
        for q in LR {
            m.horn(&[(o + Vec3::new(0.0, 24.6, 4.4)).into(), (o + Vec3::new(q * 4.2, 23.6, 2.0)).into(), (o + Vec3::new(q * 4.8, 21.4, -3.6)).into(), (o + Vec3::new(q * 4.4, 14.0, -7.6)).into(), (o + Vec3::new(q * 4.6, if q > 0.0 { 1.0 } else { 6.0 }, -7.4)).into()], &[0.5], 4, "plaster_yellow", hx(0xF0D060));
        }
        // pins, wherever they were handy
        for (x, y, z) in [(3.0f32, 13.0f32, -7.2f32), (3.9, 12.0, -7.0), (4.6, 13.4, -6.8), (-1.8, 6.0, -6.0), (5.8, 5.0, -4.4), (-6.2, 9.0, -5.4)] {
            m.horn(&[(o + Vec3::new(x * 0.9, y - 0.4, z + 2.0)).into(), (o + Vec3::new(x * 1.06, y + 0.5, z - 1.5)).into()], &[0.12, 0.34], 4, "plaster_white", if x > 4.0 { hx(0xC03030) } else { hx(0x3050A0) });
        }
        // ---- on the left side, where one would have it, a slit; and in there it keeps the photographs, and they look out over the edge of it
        let tilt = Quat::from_rotation_y(0.36) * Quat::from_rotation_x(-0.10);
        for (i, (x, y, a)) in [(1.6f32, 1.9f32, -13.0f32), (-1.7, 2.5, 11.0), (0.2, 1.4, 3.0)].into_iter().enumerate() {
            let q = tilt * Quat::from_rotation_z(a.to_radians());
            let c = SLIT + tilt * v(x, y, 0.5 - 0.3 * i as f32);
            let at = |x: f32, y: f32, z: f32| (c + q * v(x, y, z)).to_array();
            m.taper(at(0.0, -2.6, 0.0), at(0.0, 2.6, 0.0), [4.4, 0.22], [4.4, 0.22], 0.0, "paper", W);
            m.decal([at(1.9, 2.3, -0.15), at(1.9, -1.6, -0.15), at(-1.9, -1.6, -0.15), at(-1.9, 2.3, -0.15)], if i == 1 { "bill_face" } else { "art_face" }, if i == 0 { hx(0xD8C8A8) } else { W });
        }
        let at = |x: f32, y: f32, z: f32| (SLIT + tilt * v(x, y, z)).to_array();
        m.taper(at(0.0, -4.4, 0.0), at(0.0, 0.0, -0.5), [6.6, 1.2], [6.8, 0.8], 0.0, t.linen.0, t.linen.1.scale(0.96));
        m.taper(at(-3.4, 0.0, -0.6), at(3.4, 0.0, -0.6), [0.5, 0.9], [0.5, 0.9], 0.0, "cloth", hx(0x5A2A28));
        for i in 0..6 {
            m.taper(at(-3.1 + 1.24 * i as f32, -1.1, -1.0), at(-2.9 + 1.24 * i as f32, 0.2, -1.1), [0.24, 0.24], [0.24, 0.24], 0.0, "cloth", hx(0x5A2A28));
        }
        // ---- the seams at the sides, let out, and laced
        for h in 0..8 {
            let (a, q) = (root(h), LR[h % 2]);
            m.horn(&[(a - Vec3::X * q * 3.4).into(), (a + Vec3::X * q * 0.2).into()], &[2.6, 3.0], 7, "cast_black", hx(0x60585C));
        }
        for q in LR {
            m.horn(&[(o + Vec3::new(q * 7.0, -4.0, 2.0)).into(), (o + Vec3::new(q * 7.6, 8.0, 5.2)).into(), (o + Vec3::new(q * 7.0, 19.0, 5.0)).into()], &[0.4], 4, "bio_sinew", hx(0xC0A098));
        }
        for h in 0..8 {
            sleeve(m, h, k, t);
        }
        loupe(m, k, t, on);
    });
}

/// An arm in a shirt sleeve, with a garter to it; a stiff cuff; and between that and the glove there is a finger's breadth of what it really is.
fn sleeve(m: &mut M, h: usize, k: &Skin, t: &Taste) {
    let [a, b, c] = limb(h);
    let id = arm(h);
    let along = |a: Vec3, b: Vec3, k: f32| a.lerp(b, k).to_array();
    m.joint(id[0], a.into(), |m| {
        m.horn(&[along(a, b, -0.05), along(a, b, 0.15), along(a, b, 0.55), along(a, b, 1.04)], &[2.0, 2.35, 1.65, 1.75], 6, "cloth", t.shirt);
        // (where it has been let into the linen, a seam; and further down a garter)
        m.horn(&[along(a, b, 0.12), along(a, b, 0.18)], &[2.55, 2.4], 6, "cloth_rib", t.shirt.scale(0.90));
        m.horn(&[along(a, b, 0.52), along(a, b, 0.58)], &[1.95], 6, "velvet", hx(0x7A2430));
        m.joint(id[1], b.into(), |m| {
            m.horn(&[along(b, c, -0.05), along(b, c, 0.42), along(b, c, 0.86)], &[1.8, 1.6, 1.25], 6, "cloth", t.shirt.scale(0.97));
            m.horn(&[along(b, c, -0.02), along(b, c, 0.09)], &[2.0, 1.95], 6, "leather", hx(0x8A6A4C));
            m.horn(&[along(b, c, 0.39), along(b, c, 0.46)], &[1.78, 1.68], 6, "cloth_rib", t.shirt.scale(0.95));
            m.horn(&[along(b, c, 0.84), along(b, c, 0.945)], &[1.62, 1.72], 8, "plaster_white", if k.kuro { t.shirt } else { W });
            m.horn(&[along(b, c, 0.93), along(b, c, 1.02)], &[0.8, 0.9], 5, "bio_sinew", hx(0xB89890));
            m.joint(id[2], c.into(), |m| glove(m, h, c, t));
        });
    });
}
/// A hand, narrow, in white cotton: it hangs, and the palm looks to the front.
fn glove(m: &mut M, h: usize, c: Vec3, t: &Taste) {
    let q = LR[h % 2];
    let at = |x: f32, y: f32, z: f32| [c.x + x, c.y - y, c.z + z];
    let id = arm(h)[2];
    m.horn(&[at(0.0, 0.2, 0.0), at(0.0, 2.4, 0.0)], &[1.62, 1.22], 7, "plaster_white", t.glove);
    m.taper(at(0.0, 2.0, 0.0), at(0.0, 6.2, 0.1), [2.3, 1.4], [3.5, 1.15], 0.0, "plaster_white", t.glove);
    // three seams down the back of it, and a button
    for i in 0..3 {
        let x = -0.9 + 0.9 * i as f32;
        m.decal([at(x - 0.1, 3.0, 0.86), at(x - 0.1, 5.8, 0.78), at(x + 0.1, 5.8, 0.78), at(x + 0.1, 3.0, 0.86)], "cloth", hx(0x9A9488));
    }
    m.b(c.x, c.y - 1.9, c.z + 1.3, 0.7, 0.7, 0.5, "brushed");
    m.joint(id + 1, at(0.0, 6.0, 0.0), |m| {
        let f = |i: usize| (-1.29 + 0.86 * i as f32, [2.5, 2.9, 2.8, 2.2][if q > 0.0 { i } else { 3 - i }]);
        for i in 0..4 {
            let (x, l) = f(i);
            m.horn(&[at(x, 5.8, 0.0), at(x * 1.08, 6.0 + l, 0.0)], &[0.50, 0.46], 5, "plaster_white", t.glove);
        }
        m.joint(id + 2, at(0.0, 8.6, 0.0), |m| for i in 0..4 {
            let (x, l) = f(i);
            m.horn(&[at(x * 1.08, 5.8 + l, 0.0), at(x * 1.06, 6.0 + l * 1.9, 0.0)], &[0.47, 0.30], 5, "plaster_white", t.glove);
        });
    });
    m.joint(id + 3, at(-q * 1.5, 3.4, -0.3), |m| {
        m.horn(&[at(-q * 1.3, 3.2, -0.2), at(-q * 2.5, 5.0, -0.7), at(-q * 2.7, 7.0, -1.3)], &[0.66, 0.55, 0.32], 5, "plaster_white", t.glove);
    });
}
/// What it has in place of a head: a watchmaker's glass on a bent neck of brass, with two more that swing in before it when it wants to be sure.
fn loupe(m: &mut M, k: &Skin, t: &Taste, on: bool) {
    let [a, b, c] = NECKS;
    let brass = |m: &mut M, p: &[[f32; 3]], r: &[f32], n: usize| m.horn(p, r, n, "brushed", t.gold);
    m.joint(NECK[0], a, |m| {
        brass(m, &[[0.0, a[1] - 1.8, a[2]], [0.0, a[1] + 1.4, a[2]]], &[1.8, 1.6], 8);
        let bow = |k: f32| Vec3::from(a).lerp(b.into(), k) + v(0.0, 0.8, 1.3) * hump(k);
        brass(m, &[a, bow(0.33).into(), bow(0.67).into(), b], &[0.9, 0.75, 0.75, 0.75], 6);
        for so_far in [0.17, 0.33, 0.50, 0.67, 0.84] {
            let p = bow(so_far) + v(0.0, 0.2, 0.3);
            m.horn(&[(p - Vec3::X * 1.5).into(), (p + Vec3::X * 1.5).into()], &[0.55], 5, k.bone, k.tint);
        }
        m.joint(NECK[1], b, |m| {
            brass(m, &[[-1.7, b[1], b[2]], [1.7, b[1], b[2]]], &[1.4], 8);
            brass(m, &[b, c], &[0.75, 0.6], 6);
            m.joint(NECK[2], c, |m| {
                let [x, y, z] = c;
                let ax = [0.0, 0.0, -1.0];
                brass(m, &[[x, y + 0.6, z + 1.4], [x, y, z - 0.6]], &[1.1, 1.5], 7);
                m.lathe(c, ax, &[[0.1, -0.6], [2.2, 0.2], [2.8, 3.0], [3.4, 3.6], [3.4, 6.4]], 12, "cast_black", hx(0xB8B0B4));
                m.lathe(c, ax, &[[3.4, 6.4], [3.9, 6.9], [3.2, 7.2], [2.9, 6.4]], 12, "brushed", t.gold);
                m.decal([[x + 2.9, y + 2.9, z - 6.5], [x + 2.9, y - 2.9, z - 6.5], [x - 2.9, y - 2.9, z - 6.5], [x - 2.9, y + 2.9, z - 6.5]], "lens", W);
                // a small lamp beside it, that looks where it looks
                brass(m, &[[x, y + 3.0, z - 3.0], [x, y + 5.4, z - 4.0]], &[0.5], 5);
                m.lathe([x, y + 6.0, z - 3.4], ax, &[[0.1, 0.0], [1.3, 0.6], [1.9, 3.0]], 8, "cast_black", hx(0xB8B0B4));
                if on { m.glow(x, y + 5.2, z - 6.0, 1.7, 1.7, 0.5, "lamp_white", t.lamp) } else { m.b(x, y + 5.2, z - 6.0, 1.7, 1.7, 0.5, "glass_dark") }
                for (i, q) in LR.into_iter().enumerate() {
                    let h = [x + q * 4.0, y, z - 6.6 - 0.8 * i as f32];
                    m.joint(FLIP[i], h, |m| {
                        brass(m, &[[h[0], y, h[2] + 0.9], [h[0], y, h[2] - 0.7]], &[0.7], 6);
                        m.lathe([x, y, h[2]], ax, &[[2.9, -0.3], [3.3, 0.0], [2.9, 0.3], [2.6, 0.0]], 12, "brushed", t.gold);
                        brass(m, &[[h[0], y, h[2]], [x + q * 2.9, y, h[2]]], &[0.4], 5);
                        m.lathe([x, y, h[2]], ax, &[[2.7, 0.0], [0.0, 0.05]], 10, "glass", W);
                    });
                }
            });
        });
    });
}

/// What goes from hand to hand: a coat, a pile, two shoes, eight small things, a brush, a mirror, an apron, a number.
fn belongings(m: &mut M, t: &Taste) {
    // ---- whatever they have on. It is only the coat of it that one sees taken off
    let o = peg();
    let tweed = hx(0x6A5A48);
    m.joint(CLOTH, o.into(), |m| {
        let at = |x: f32, y: f32, z: f32| [o.x + x, o.y - y, o.z + z];
        m.taper(at(0.0, 1.0, 0.4), at(0.0, -0.8, -0.4), [6.0, 2.6], [5.2, 2.0], 0.0, "cloth_twill", tweed.scale(0.7));
        m.taper(at(0.0, 12.6, 0.4), at(0.0, 0.8, 0.0), [13.4, 1.4], [14.6, 1.6], 0.0, "cloth_twill", tweed);
        for (i, q) in LR.into_iter().enumerate() {
            m.taper(at(q * 4.6, 12.4, -1.3), at(q * 4.0, 1.0, -1.4), [4.0, 0.7], [5.4, 0.8], 0.0, "cloth_twill", tweed.scale(1.08));
            m.taper(at(q * 3.0, 9.0, -1.9), at(q * 3.0, 0.4, -1.8), [0.8, 0.5], [3.0, 0.6], q * 8.0, "cloth_twill", tweed.scale(0.8));
            m.joint(SLEEVE[i], at(q * 7.0, 1.6, 0.0), |m| {
                m.taper(at(q * 9.6, 15.6, 0.0), at(q * 7.4, 1.2, 0.0), [3.2, 2.6], [4.4, 3.4], 0.0, "cloth_twill", tweed.scale(0.94));
                m.t(at(q * 9.6, 15.4, 0.0)[0], o.y - 15.4, o.z - 1.5, 0.6, 0.6, 0.5, "leather", hx(0x3A2A20));
            });
        }
        m.joint(TAIL, at(0.0, 12.4, 0.0), |m| {
            m.taper(at(0.0, 25.0, 0.4), at(0.0, 12.0, 0.2), [14.0, 1.2], [13.4, 1.5], 0.0, "cloth_twill", tweed.scale(0.97));
            for q in LR {
                m.taper(at(q * 4.7, 24.8, -1.2), at(q * 4.6, 12.2, -1.2), [4.4, 0.6], [4.0, 0.7], 0.0, "cloth_twill", tweed.scale(1.05));
                m.t(o.x + q * 4.7, o.y - 16.6, o.z - 1.7, 3.6, 1.2, 0.5, "cloth_twill", tweed.scale(0.7));
            }
        });
    });
    // ---- and all of it, folded, with a string round it
    let o = STOOL;
    m.joint(PILE, o.into(), |m| {
        for (i, (w, d, h, tx, c)) in [(13.6f32, 10.4f32, 2.4f32, "cloth_twill", tweed), (12.8, 10.0, 1.6, "cloth_rib", hx(0xD8D0C0)), (12.4, 9.6, 1.8, "cloth", hx(0x4A5A6A)), (11.0, 9.0, 1.2, "ticking", W)].into_iter().enumerate() {
            let y = o.y + [0.0, 2.3, 3.8, 5.5][i];
            m.r(o.x + 0.2 * i as f32, y + h * 0.5, o.z, w, h, d, [0.0, [3.0, -4.0, 2.0, -2.0][i], 0.0], tx, c);
            m.r(o.x + 0.2 * i as f32, y + h * 0.5, o.z - d * 0.5 - 0.1, w * 0.94, h * 0.5, 0.5, [0.0, [3.0, -4.0, 2.0, -2.0][i], 0.0], tx, c.scale(0.8));
        }
        m.b(o.x, o.y - 0.1, o.z, 0.5, 7.0, 11.0, "rope");
        m.b(o.x, o.y - 0.12, o.z, 14.2, 7.04, 0.5, "rope");
    });
    for (i, q) in LR.into_iter().enumerate() {
        let o = ROW + Vec3::X * (q * 1.7);
        m.joint(SHOES[i], o.into(), |m| shoe(m, o - Vec3::Y * 1.1, 6.6, hx(0x5A3422), false));
    }
    // ---- the small things: each of them stands on what it is held by
    let brass = t.gold;
    for n in 0..8u8 {
        let o = if n == FACE { SLIT } else { hole(n) };
        m.joint(THING + n, o.into(), |m| {
            let at = |x: f32, y: f32, z: f32| [o.x + x, o.y + y, o.z + z];
            match n {
                KEYS => {
                    m.horn(&[at(-0.9, 0.2, 0.0), at(0.0, -0.8, 0.0), at(0.9, 0.2, 0.0), at(0.0, 1.0, 0.0), at(-0.9, 0.2, 0.0)], &[0.2], 4, "brushed", brass);
                    for (i, q) in [-1.0f32, 0.1, 1.2].into_iter().enumerate() {
                        m.taper(at(q * 0.5, 0.8, 0.2 * i as f32), at(q * 1.6, 4.4, 0.2 * i as f32), [0.7, 0.3], [0.5, 0.3], 0.0, "brushed", if i == 1 { brass } else { W });
                        m.b(o.x + q * 1.7, o.y + 4.0, o.z + 0.2 * i as f32, 1.3, 0.9, 0.3, "brushed");
                    }
                }
                WATCH => {
                    m.horn(&[at(0.0, 3.2, 0.5), at(0.0, 3.2, -0.5)], &[2.2], 10, "brushed", brass);
                    m.decal([at(1.7, 4.9, -0.54), at(1.7, 1.5, -0.54), at(-1.7, 1.5, -0.54), at(-1.7, 4.9, -0.54)], "clock", W);
                    m.horn(&[at(0.0, 0.9, 0.0), at(0.4, -1.4, 0.2), at(1.4, -3.2, 0.0), at(2.6, -3.8, 0.3)], &[0.22], 4, "chain", W);
                }
                SPECS => {
                    for q in LR {
                        m.horn(&[at(q * 1.9, 1.4, 0.2), at(q * 1.9, 1.4, -0.1)], &[1.7], 8, "brushed", brass);
                        m.horn(&[at(q * 1.9, 1.4, 0.24), at(q * 1.9, 1.4, -0.14)], &[1.4], 8, "glass_dark", hx(0xB0C8D8));
                        m.horn(&[at(q * 3.6, 1.8, 0.0), at(q * 3.7, 1.8, 3.4), at(q * 3.5, 0.9, 4.6)], &[0.2], 4, "brushed", brass);
                    }
                    m.horn(&[at(-0.7, 1.9, 0.0), at(0.7, 1.9, 0.0)], &[0.24], 4, "brushed", brass);
                }
                PAPER => {
                    // (it has been folded in four, and carried about for years)
                    for q in LR {
                        m.r(o.x + q * 1.9, o.y + 3.8, o.z + 0.35, 3.8, 7.4, 0.24, [0.0, q * 11.0, 0.0], "paper", W);
                    }
                    let d = |x0: f32, x1: f32, z0: f32, z1: f32, u: [f32; 2], m: &mut M| {
                        let from = m.q.len();
                        m.decal([at(x1, 7.4, z1), at(x1, 0.2, z1), at(x0, 0.2, z0), at(x0, 7.4, z0)], "crayon_home", W);
                        if let Some(q) = m.q.get_mut(from) { q.uv = [[u[0], 0.0], [u[0], 1.0], [u[1], 1.0], [u[1], 0.0]].map(Vec2::from) }
                    };
                    d(0.0, 3.7, 0.16, -0.56, [0.0, 0.5], m);
                    d(-3.7, 0.0, -0.56, 0.16, [0.5, 1.0], m);
                }
                FACE => {
                    m.b(o.x, o.y - 0.4, o.z, 5.0, 6.4, 0.24, "paper");
                    m.decal([at(2.2, 5.6, -0.16), at(2.2, 0.4, -0.16), at(-2.2, 0.4, -0.16), at(-2.2, 5.6, -0.16)], "art_face", W);
                }
                BAND => {
                    m.horn(&[at(0.0, 0.0, 0.0), at(0.95, 0.8, 0.0), at(0.7, 1.9, 0.0), at(-0.7, 1.9, 0.0), at(-0.95, 0.8, 0.0), at(0.0, 0.0, 0.0)], &[0.32], 5, "gold", W);
                    m.horn(&[at(0.0, 1.9, 0.0), at(0.0, 2.7, 0.0)], &[0.55, 0.3], 5, "glass_blue", W);
                }
                GLOVE => {
                    m.taper(at(0.0, 0.0, 0.0), at(0.0, 3.0, 0.0), [2.2, 1.0], [3.0, 1.1], 0.0, "knit", hx(0xB04A3A));
                    for i in 0..4 {
                        let x = -1.05 + 0.7 * i as f32;
                        m.taper(at(x, 2.8, 0.0), at(x * 1.3, 5.2 - 0.3 * (i as f32 - 1.5).abs(), -0.3), [0.7, 0.8], [0.5, 0.6], 0.0, "knit", hx(0xB04A3A));
                    }
                    m.taper(at(1.2, 0.9, 0.0), at(2.4, 2.6, -0.3), [0.8, 0.8], [0.6, 0.6], 0.0, "knit", hx(0xB04A3A));
                }
                _ => {
                    m.taper(at(0.0, -0.6, 0.0), at(0.0, 1.0, 0.0), [1.4, 0.8], [2.0, 0.9], 0.0, "velvet", hx(0x3A4A8A));
                    m.taper(at(0.0, -0.4, 0.0), at(0.3, -7.0, 0.2), [1.2, 0.4], [2.4, 0.3], 0.0, "velvet", hx(0x3A4A8A));
                    m.taper(at(0.0, 0.8, 0.0), at(-0.6, 5.0, 0.8), [1.0, 0.4], [1.6, 0.3], 0.0, "velvet", hx(0x34427C));
                }
            }
        });
    }
    // ---- a clothes brush; a mirror, with a back to it that somebody has carved; and an apron, and a number, for whoever is to stay
    let o = hook(0);
    m.joint(BRISTLE, o.into(), |m| {
        let turn = Leaf::side(-1.0).turn();
        let at = |x: f32, y: f32, z: f32| (o + turn * Vec3::new(x, -y, z)).to_array();
        m.taper(at(0.0, -1.6, 0.0), at(0.0, 3.4, 0.0), [1.1, 0.9], [1.5, 1.0], 0.0, t.wood.0, t.wood.1);
        m.taper(at(0.0, 3.2, 0.0), at(0.0, 10.4, 0.0), [2.6, 1.1], [2.4, 1.0], 0.0, t.wood.0, t.wood.1);
        for i in 0..5 {
            m.taper(at(0.0, 4.0 + 1.35 * i as f32, -0.4), at(0.0, 4.0 + 1.35 * i as f32, -2.6), [2.2, 1.0], [2.5, 1.2], 0.0, "fur", hx(0x4A3A30));
        }
    });
    let o = hook(1);
    m.joint(GLASS, o.into(), |m| {
        let turn = Leaf::side(-1.0).turn();
        let at = |x: f32, y: f32, z: f32| (o + turn * Vec3::new(x, -y, z)).to_array();
        m.horn(&[at(0.0, -1.6, 0.0), at(0.0, 1.0, 0.0), at(0.0, 5.4, 0.0)], &[0.9, 0.7, 1.0], 7, "brushed", W);
        let ax = (turn * Vec3::Z).to_array();
        m.lathe(at(0.0, 11.4, 0.0), ax, &[[6.2, -0.5], [6.7, 0.0], [6.0, 0.7], [3.0, 1.3], [0.0, 1.5]], 14, "brushed", hx(0xE8E4EC));
        m.lathe(at(0.0, 11.4, 0.0), ax, &[[5.5, -0.46], [6.2, -0.5]], 14, "brushed", hx(0xE8E4EC));
        // (on the back of it, six petals and a bead)
        for i in 0..6 {
            let (s, k) = (i as f32 * PI / 3.0).sin_cos();
            m.horn(&[at(s * 1.2, 11.4 - k * 1.2, 1.3), at(s * 3.0, 11.4 - k * 3.0, 1.7), at(s * 4.8, 11.4 - k * 4.8, 1.0)], &[0.4, 0.9, 0.2], 5, "brushed", hx(0xF8F4FC));
        }
        m.horn(&[at(0.0, 11.4, 1.2), at(0.0, 11.4, 2.3)], &[1.0, 0.7], 7, "brushed", t.gold);
        m.lathe(at(0.0, 11.4, 0.0), ax, &[[0.0, -0.4], [5.6, -0.42]], 14, "glass_dark", hx(0xD8E8F0));
    });
    let o = hook(2);
    m.joint(BIB, o.into(), |m| {
        let at = |x: f32, y: f32, z: f32| [o.x + x, o.y - y, o.z + z];
        for q in LR {
            m.horn(&[at(q * 3.4, 0.6, 0.0), at(q * 2.4, -1.4, 1.2), at(0.0, -2.4, 2.0)], &[0.4], 4, "leather", hx(0x4A3426));
            m.taper(at(q * 6.0, 8.6, 0.0), at(q * 8.2, 9.2, 3.0), [1.0, 0.5], [0.9, 0.4], 0.0, "leather", hx(0x4A3426));
        }
        m.taper(at(0.0, 8.4, 0.0), at(0.0, 0.4, 0.0), [11.0, 0.8], [7.4, 0.8], 0.0, "apron", W);
        m.taper(at(0.0, 24.0, -0.4), at(0.0, 8.2, 0.0), [13.0, 0.8], [12.4, 0.9], 0.0, "apron", W);
        m.r(o.x, o.y - 15.0, o.z - 0.8, 7.6, 4.2, 0.5, [0.0; 3], "apron", hx(0xD8C8B8));
    });
    let o = hook(3);
    m.joint(BADGE, o.into(), |m| {
        m.horn(&[[o.x, o.y - 1.6, o.z + 0.2], [o.x, o.y - 1.6, o.z - 0.4]], &[2.3], 10, "brushed", brass);
        m.decal([[o.x + 1.5, o.y - 0.6, o.z - 0.44], [o.x + 1.5, o.y - 2.8, o.z - 0.44], [o.x - 1.5, o.y - 2.8, o.z - 0.44], [o.x - 1.5, o.y - 0.6, o.z - 0.44]], "label", hx(0xF0E0B0));
        m.b(o.x, o.y + 0.4, o.z, 1.0, 1.2, 0.4, "brushed");
    });
}

// ---------------------------------------------------------------------------------------- what it does

/// Everything off, or only what is in their pockets.
fn undressing(load: &Cargo, r: &mut Rng, all: bool) -> Vec<Beat> {
    let l = load;
    if l.sort != Sort::Body {
        return vec![];
    }
    let who = l.soul && l.awake;
    let quick = if l.soul { 1.0 } else { 0.62 };
    let mut v = vec![Beat::of(TAKE, r.below(3) as u8, r.range(2.6, 3.2) * quick)];
    if who || r.chance(0.3) {
        v.push(Beat::of(LOOK, r.below(4) as u8, r.range(2.0, 3.2)));
    }
    let mut lies = 0u8;
    let arm = l.has(Seat::ArmL) || l.has(Seat::ArmR);
    // ---- what is in the pockets, in whatever order it comes to hand; and what they have on their face, and on a finger
    let mut kinds: Vec<u8> = vec![KEYS, WATCH, PAPER, FACE, GLOVE];
    let legs = [Seat::LegL, Seat::LegR].into_iter().filter(|s| l.has(*s)).count();
    let (specs, band) = (l.has(Seat::Head) && r.chance(0.42), arm && r.chance(0.5));
    let least = if all { 6usize.saturating_sub(2 + legs + specs as usize + band as usize) } else { 3 };
    let n = (least + r.below(3)).clamp(2, 5);
    let mut some = vec![];
    while some.len() < n {
        some.push(kinds.remove(r.below(kinds.len())));
    }
    if specs {
        some.insert(0, SPECS);
    }
    if band {
        some.insert(r.below(some.len() + 1), BAND);
    }
    let one = |v: &mut Vec<Beat>, x: u8, lies: u8, r: &mut Rng| {
        v.push(match x {
            SPECS => Beat::of(GLASSES, x | lies, r.range(2.6, 3.2) * quick.max(0.8)).does(Does::Strips).at(0.44),
            BAND => Beat::of(RING, x | lies, r.range(3.8, 5.0) * quick).does(Does::Strips).at(0.80),
            _ => Beat::of(POCKET, x | lies, r.range(2.4, 3.1) * quick.max(0.7)).does(Does::Strips).at(0.50),
        });
        if x == FACE && l.soul {
            v.push(Beat::of(PHOTO, x | lies, r.range(3.4, 5.4)));
        }
        v.push(Beat::of(FILE, x | lies, r.range(3.3, 4.0) * quick.max(0.92)));
        if who && r.chance(0.12) {
            v.push(Beat::of(WAIT, x | lies, r.range(1.4, 2.4)));
        }
    };
    if !all {
        for x in some {
            one(&mut v, x, 0, r);
        }
    } else {
        // (some of it before the coat, and some of it afterwards)
        let before = r.below(some.len() + 1).max(specs as usize);
        let rest = some.split_off(before);
        for x in some {
            one(&mut v, x, 0, r);
        }
        v.push(Beat::of(COLLAR, r.below(3) as u8, r.range(2.4, 3.2) * quick).does(Does::Strips).at(0.62));
        v.push(Beat::of(BUTTONS, 4 + r.below(3) as u8, r.range(3.4, 4.6) * quick));
        v.push(Beat::of(COAT, r.below(2) as u8, r.range(3.0, 3.8) * quick).does(Does::Strips).at(0.56));
        v.push(Beat::of(FOLD, r.below(2) as u8, r.range(3.8, 4.6) * quick.max(0.75)));
        lies |= LIES;
        let mut shoes: Vec<u8> = [Seat::LegL, Seat::LegR].into_iter().filter(|s| l.has(*s)).map(|s| (s == Seat::LegR) as u8).collect();
        if shoes.len() == 2 && r.chance(0.5) {
            shoes.swap(0, 1);
        }
        // the shoes, with whatever is left coming in between
        let mut rest = rest;
        while !rest.is_empty() || !shoes.is_empty() {
            if !shoes.is_empty() && (rest.is_empty() || r.chance(0.55)) {
                let s = shoes.remove(0);
                v.push(Beat::of(SHOE, s | lies, r.range(3.6, 4.5) * quick.max(0.72)).does(Does::Strips).at(0.50));
                lies |= SHOD[s as usize];
            } else {
                let x = rest.remove(0);
                one(&mut v, x, lies, r);
            }
        }
        v.push(Beat::of(BUNDLE, r.below(2) as u8 | lies, r.range(4.8, 5.8) * quick.max(0.82)));
        lies &= !LIES;
    }
    if l.soul && (all || r.chance(0.5)) {
        v.push(Beat::of(BRUSH, r.below(3) as u8 | lies, r.range(4.4, 5.4)));
    }
    if who && r.chance(if all { 0.85 } else { 0.35 }) {
        v.push(Beat::of(MIRROR, r.below(3) as u8 | lies, r.range(4.6, 6.2)));
    }
    v.push(Beat::of(LET, r.below(3) as u8 | lies, r.range(2.8, 3.4) * quick.max(0.75)).does(Does::Gives(0, 1)).at(0.86));
    v
}
fn strip(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    undressing(load, r, true)
}
fn pockets(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    undressing(load, r, false)
}
/// The other way round, for whoever is to work here.
fn dress(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let l = load;
    if l.sort != Sort::Body {
        return vec![];
    }
    let mut v = vec![Beat::of(TAKE, r.below(3) as u8, r.range(2.6, 3.2)), Beat::of(LOOK, r.below(4) as u8, r.range(2.0, 3.0))];
    if r.chance(0.4) {
        v.push(Beat::of(BRUSH, r.below(3) as u8, r.range(4.4, 5.2)));
    }
    v.push(Beat::of(APRON, r.below(2) as u8, r.range(5.4, 6.4)).does(Does::Own(1)).at(0.88));
    v.push(Beat::of(NUMBER, r.below(2) as u8, r.range(4.0, 4.8)).does(Does::Own(2)).at(0.65));
    let mut last = vec![Beat::of(COLLAR, 3 + r.below(3) as u8, r.range(2.2, 2.8)), Beat::of(BRUSH, r.below(3) as u8, r.range(4.4, 5.2)), Beat::of(WAIT, r.below(3) as u8, r.range(1.6, 2.6))];
    for _ in 0..1 + r.below(3) {
        v.push(last.remove(r.below(last.len())));
    }
    v.push(Beat::of(MIRROR, r.below(3) as u8, r.range(4.6, 6.0)));
    v.push(Beat::of(LET, r.below(3) as u8, r.range(2.8, 3.4)).does(Does::Gives(0, 1)).at(0.86));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        COLLAR | BUTTONS | COAT | SHOE | POCKET | GLASSES | RING => Touch::Stripped,
        FILE | PHOTO => Touch::Judged,
        LOOK | MIRROR => Touch::Looked,
        BRUSH | BUNDLE | FOLD => Touch::Held,
        WAIT => Touch::Waits,
        APRON | NUMBER => Touch::Fitted(Seat::Torso),
        LET => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// Where they are, and how they have been turned: they stay on their hook, and it turns them on that.
fn placed(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let b = c.beat;
    let round = match b.what {
        LOOK => { let w = (c.from(0.10, 0.94) * 2.0 * PI).sin(); 48.0 * w * if b.arg & 1 == 0 { 1.0 } else { -1.0 } }
        POCKET => -17.0 * side(c, l) * c.over(0.06, 0.26, 0.46, 0.8),
        RING => 13.0 * side(c, l) * c.over(0.04, 0.24, 0.84, 1.0),
        SHOE => 10.0 * LR[(b.arg & 1) as usize] * c.over(0.06, 0.3, 0.6, 0.9),
        // (it turns the side to the light that it is brushing)
        BRUSH => -21.0 * c.over(0.14, 0.30, 0.68, 0.84),
        MIRROR => 9.0 * (c.from(0.30, 0.74) * 2.0 * PI).sin(),
        COAT => 5.0 * (c.from(0.1, 0.7) * 2.0 * PI).sin(),
        BUTTONS | COLLAR => 2.0 * c.sway(0.4, 0.0),
        _ => 1.2 * c.sway(0.2, 0.0) * c.over(0.0, 0.2, 0.7, 0.9),
    };
    (RAILED + Vec3::Y * l.lift(), Quat::from_rotation_y(round.to_radians()))
}
/// On which side of them it is that something is about. (It is the same for the whole of the way that thing goes.)
fn side(c: &Cue, l: &Cargo) -> f32 {
    match c.beat.arg & 7 {
        // on a hand, if there is one; and otherwise by the dice
        BAND => if l.has(Seat::ArmR) { 1.0 } else { -1.0 },
        FACE => if c.die(74) < 0.5 { -1.0 } else { 1.0 },
        // (the hand that finds it is the one that has not far to go with it)
        n => spot(n).0,
    }
}
/// Beside their ears, in the cuffs of what they hang in (`yoke.rs`); and at their sides, where a tailor would have them.
fn cuffed(l: &Cargo, q: f32) -> Vec3 {
    Vec3::new(q * (l.shoulder[0] + 0.24 * l.arm).max(l.head[1] * 0.5 + 4.4), (0.42 * l.head[0]).min(l.arm * 0.72 - l.shoulder[1]).max(1.0), 2.2 + 0.04 * l.arm)
}
fn hangs(l: &Cargo, q: f32) -> Vec3 {
    Vec3::new(q * (l.shoulder[0] + 0.30 * l.arm), -l.shoulder[1] - 0.90 * l.arm, -0.4)
}
/// Where the wrists are, as they have it.
fn wrist(c: &Cue, l: &Cargo, q: f32) -> Vec3 {
    let b = c.beat;
    let down = hangs(l, q);
    // (round by the side, and not through their own shoulder)
    let taken = |k: f32| { let m = Vec3::new(q * (l.shoulder[0] + 0.62 * l.arm), -l.shoulder[1] - 0.25 * l.arm, -0.40 * l.arm); cuffed(l, q).lerp(m, k).lerp(m.lerp(down, k), k) };
    match b.what {
        TAKE => taken(c.from(0.44, 0.84)),
        LET => taken(1.0 - c.from(0.12, 0.56)),
        COAT => { let back = Vec3::new(q * (l.shoulder[0] + 0.14 * l.arm), -l.shoulder[1] - 0.78 * l.arm, 0.50 * l.arm); down.lerp(back, c.over(0.18, 0.40, 0.56, 0.80)) }
        RING if q == side(c, l) => {
            let out = Vec3::new(q * (l.shoulder[0] + 0.30 * l.arm), -l.shoulder[1] - 0.42 * l.arm, -0.74 * l.arm);
            let tug = pulls(c);
            down.lerp(out, c.over(0.10, 0.28, 0.84, 0.98)) + Vec3::new(q * 0.7, -0.3, -0.7) * 1.6 * tug
        }
        APRON => down + Vec3::new(q * 0.24 * l.arm, 0.14 * l.arm, 0.0) * c.over(0.40, 0.54, 0.82, 0.96),
        _ => down,
    }
}
/// A ring that does not want to come off: three times, and each of them longer; and then it does.
fn pulls(c: &Cue) -> f32 {
    if !c.is(RING) { return 0.0 }
    c.over(0.36, 0.41, 0.43, 0.46) * 0.6 + c.over(0.50, 0.56, 0.58, 0.61) * 0.8 + c.over(0.66, 0.76, 0.79, 0.81)
}
/// Where the ankles are, if it has hold of one of them.
fn ankle(c: &Cue, l: &Cargo, i: usize) -> Option<Vec3> {
    let q = LR[i];
    let hang = Vec3::new(q * (l.hip[0] + 0.05 * l.leg), -l.hip[1] - 0.985 * l.leg, -0.2);
    let up = Vec3::new(q * (l.hip[0] + 0.02 * l.leg), -l.hip[1] - 0.72 * l.leg, -0.58 * l.leg);
    (c.is(SHOE) && (c.beat.arg & 1) as usize == i).then(|| hang.lerp(up, c.over(0.14, 0.34, 0.60, 0.80)))
}

/// A hand: where the hollow of it is, which way the fingers go, which way the palm looks, and how far it is closed.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    way: Vec3,
    palm: Vec3,
    curl: f32,
}
impl Hand {
    fn new(at: Vec3, way: Vec3, palm: Vec3, curl: f32) -> Hand {
        let way = way.normalize_or(Vec3::NEG_Y);
        Hand { at, way, palm: (palm - way * palm.dot(way)).normalize_or(way.any_orthonormal_vector()), curl }
    }
    fn turn(&self) -> Quat {
        both(Vec3::NEG_Y, Vec3::NEG_Z, self.way, self.palm)
    }
    /// The same, said from where its thumb meets the fingers.
    fn nips(at: Vec3, way: Vec3, palm: Vec3, curl: f32) -> Hand {
        let h = Hand::new(at, way, palm, curl);
        Hand { at: at + h.turn() * (HOLLOW - NIP), ..h }
    }
    /// It keeps hold of something with its fingers, and turns round it from the one way to the other.
    fn swaps(at: Vec3, a: [Vec3; 2], b: [Vec3; 2], k: f32) -> Hand {
        let q = Hand::new(at, a[0], a[1], 0.0).turn().slerp(Hand::new(at, b[0], b[1], 0.0).turn(), k);
        Hand::nips(at, q * Vec3::NEG_Y, q * Vec3::NEG_Z, 0.52)
    }
    fn to(self, o: Hand, k: f32) -> Hand {
        if k <= 0.0 { return self }
        if k >= 1.0 { return o }
        // (it turns over on its way; it does not go through itself)
        let q = self.turn().slerp(o.turn(), k);
        Hand { at: self.at.lerp(o.at, k), way: q * Vec3::NEG_Y, palm: q * Vec3::NEG_Z, curl: self.curl + (o.curl - self.curl) * k }
    }
    fn by(self, d: Vec3) -> Hand {
        Hand { at: self.at + d, ..self }
    }
    fn shut(self, curl: f32) -> Hand {
        Hand { curl, ..self }
    }
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Where it has its glass when there is nobody: low, before its chest, in both hands, and well out of the way of whoever goes by on the rail. And
/// where it looks with that: into the hall, or at whoever comes near.
fn bowed(c: &Cue) -> (Vec3, Vec3) {
    let hall = v(70.0 * c.sway(0.029, 0.0), 70.0 + 24.0 * c.sway(0.041, 0.3), -160.0);
    if c.is(IDLE) { (v(3.0 * c.sway(0.05, 0.0), 122.0 + 1.5 * c.sway(0.08, 0.2), -20.6), c.eye.unwrap_or(hall)) } else { (v(0.0, 122.0, -20.6), hall) }
}
/// What each of the eight does when there is nothing to do: at the glass, on its hips, at the tape, on the table. They are never all of them still.
fn rests(c: &Cue, h: usize) -> Hand {
    let q = LR[h % 2];
    let s = |hz: f32| c.sway(hz, h as f32 * 0.37);
    let tap = (c.t * 0.5 + h as f32 * 0.4).sin().max(0.0).powi(8);
    match h {
        // one holds the glass; and the other does as well, or wipes it, round and round
        0 | 1 => {
            let (o, to) = bowed(c);
            let d = (to - o).normalize_or(Vec3::NEG_Z);
            let look = Quat::from_rotation_y((-d.x).atan2(-d.z)) * Quat::from_rotation_x(d.y.clamp(-1.0, 1.0).asin());
            let holds = Hand::new(o + look * v(q * 4.3, -0.4, -3.0), look * v(-q * 0.30, 0.66, -0.68), look * v(-q, -0.2, 0.1), 0.40);
            let (sin, cos) = (c.t * 2.6).sin_cos();
            let wipes = Hand::new(o + look * v(2.2 + 0.9 * cos, -1.0 + 0.9 * sin, -8.2), look * v(-0.90, 0.42, 0.0), look * Vec3::Z, 0.10);
            holds.to(wipes, if h == 0 { 0.0 } else { ease(((c.sway(0.045, 0.15) + 0.3) * 1.8).clamp(0.0, 1.0)) })
        }
        // at its waist
        2 | 3 => Hand::new(v(q * 9.4, 93.0, -14.6) + Vec3::Y * 0.5 * s(0.1), v(-q * 0.55, -0.55, -0.62), v(-q * 0.9, 0.0, 0.3), 0.30),
        // one holds the end of its own tape, and one runs a thumb along it
        4 => Hand::nips(v(-6.0, 89.0 + 0.8 * s(0.09), -23.0), v(0.5, -0.4, 0.5), v(0.3, 0.4, 0.9), 0.55),
        5 => Hand::new(v(27.0, 72.0 + 1.2 * s(0.08), -21.0), v(0.1, -0.9, -0.2), v(-0.9, 0.0, -0.2), 0.32 + 0.10 * tap),
        // and two on the table
        6 => Hand::new(v(-11.0, 26.4 + 0.3 * s(0.2), -14.0), v(0.35, -0.35, -0.85), v(0.0, -1.0, 0.2), 0.16 + 0.16 * tap),
        _ => Hand::nips(v(9.4 + 1.6 * c.sway(0.9, 0.0) * c.sway(0.13, 0.0).max(0.0), 26.0, -13.4 + 1.2 * c.sway(0.21, 0.0)), v(-0.2, -0.8, -0.3), v(-0.2, -0.4, 0.9), 0.62),
    }
}

/// Where all the hands are.
fn hands(c: &Cue, l: &Cargo) -> [Hand; 8] {
    let b = c.beat;
    let mut all: [Hand; 8] = std::array::from_fn(|h| rests(c, h));
    if b.what == IDLE {
        // to whoever comes near it opens the first two: how may it help
        let near = c.eye.map_or(0.0, |e| 1.0 - ease((((e * v(1.0, 0.0, 1.0)).length() - 76.0) / 60.0).clamp(0.0, 1.0)));
        for (h, q) in LR.into_iter().enumerate() {
            all[h] = all[h].to(Hand::new(v(q * 15.0, 88.0 + 0.6 * c.sway(0.15, 0.0), -23.0), v(q * 0.55, 0.12, -0.80), v(0.0, 1.0, -0.25), 0.18), near);
        }
        return all;
    }
    let (at, turn) = placed(c, l);
    let p = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    let d = |x: f32, y: f32, z: f32| turn * v(x, y, z);
    let (w, front) = (l.shoulder[0].max(5.0), -(l.half.z - 0.6).clamp(3.0, 12.0));
    // ---- near them, each at its height, and ready
    let ready: [Hand; 8] = std::array::from_fn(|h| {
        let (q, i) = (LR[h % 2], h / 2);
        let s = v(0.9 * c.sway(0.13, h as f32 * 0.31), 0.8 * c.sway(0.17, h as f32 * 0.23), 0.6 * c.sway(0.11, h as f32 * 0.41));
        let (y, z) = ([-6.0, -1.0, -0.86 * l.hip[1], -l.hip[1] - 0.42 * l.leg][i], [front - 6.0, 6.0, -2.0, 2.0][i]);
        let out = w + 0.34 * l.arm + [4.0, 5.0, 6.0, 1.0][i];
        Hand::new(p(q * out, y, z) + s, d(-q * 0.72, [-0.1, -0.35, 0.05, 0.1][i], [-0.35, -0.6, -0.75, -0.7][i]), d(-q * 0.6, -0.1, 0.5), 0.30 + 0.05 * c.sway(0.21, h as f32 * 0.3))
    });
    let come = |h: usize| c.from(0.02 + 0.03 * h as f32, 0.34 + 0.03 * h as f32);
    for h in 0..8 {
        all[h] = match b.what { TAKE => all[h].to(ready[h], come(h)).by(Vec3::X * LR[h % 2] * [9.0, 0.0, 0.0, 0.0][h / 2] * hump(come(h))), LET => ready[h].to(all[h], c.from(0.60 + 0.03 * h as f32, 0.88 + 0.015 * h as f32)), _ => ready[h] };
    }
    // on a shoulder, from behind
    let shoulder = |q: f32, pat: f32| Hand::new(p(q * (w + 0.2), 0.6 - l.shoulder[1] * 0.45 + pat, 0.4), d(-q * 0.22, -0.30, -0.93), d(0.0, -1.0, 0.25), 0.34);
    // under a wrist
    let under = |q: f32| Hand::new(at + turn * (wrist(c, l, q) + v(0.0, -1.2, 0.0)), d(-q * 0.35, 0.15, -0.92), d(-q * 0.15, 1.0, 0.1), 0.62);
    let s = side(c, l);
    let mine = if s < 0.0 { 0 } else { 1 };
    // where a thing is held up beside their head, so that the glass can come to it
    let held_up = Hand::nips(p(s * (w + 9.5), 6.0, -5.0), d(-s * 0.12, 1.0, 0.05), d(s * 0.25, 0.25, -0.95), 0.52);
    match b.what {
        TAKE => for (i, q) in LR.into_iter().enumerate() {
            let has = [Seat::ArmL, Seat::ArmR].map(|a| l.has(a))[i];
            let on = c.over(0.06, 0.26, 0.86, 1.0);
            all[2 + i] = all[2 + i].to(shoulder(q, 0.0), on);
            if has {
                all[i] = all[i].to(under(q), c.over(0.12, 0.38, 0.86, 0.98)).shut(0.30 + 0.32 * c.over(0.34, 0.42, 0.84, 0.92));
            }
        },
        LOOK => {
            for (i, q) in LR.into_iter().enumerate() {
                all[2 + i] = all[2 + i].to(shoulder(q, 0.0), c.over(0.0, 0.12, 0.92, 1.0));
                all[4 + i] = all[4 + i].to(Hand::new(p(q * (l.hip[0] + 4.6), -l.hip[1] * 0.86, 1.0), d(-q * 0.4, -0.2, -0.85), d(-q * 0.9, 0.0, 0.35), 0.24), c.over(0.02, 0.16, 0.90, 1.0));
            }
            if b.arg > 1 && l.has(Seat::Head) {
                // one finger under the chin
                let chin = Hand::nips(p(1.0, 0.2 + 0.7 * c.over(0.3, 0.45, 0.6, 0.7), -l.head[1] * 0.42), d(-0.75, 0.55, 0.25), d(0.1, 0.7, 0.7), 0.30);
                all[1] = all[1].to(chin, c.over(0.14, 0.30, 0.74, 0.90));
            }
        }
        COLLAR => {
            // both sides of it, and a little to one and the other; and then whatever was tied there is drawn out
            let ease_it = |q: f32| 0.8 * (c.since() * 5.0 + q).sin() * c.over(0.24, 0.32, 0.46, 0.54);
            for (i, q) in LR.into_iter().enumerate() {
                let on = Hand::nips(p(q * (1.9 + 0.3 * ease_it(q)), -1.6 + 0.5 * ease_it(-q), front - 0.9), d(-q * 0.62, 0.30, 0.45), d(-q * 0.2, 0.55, 0.82), 0.50);
                all[i] = all[i].to(on, c.over(0.0, 0.24, 0.80, 1.0));
                all[2 + i] = all[2 + i].to(shoulder(q, 0.0), c.over(0.0, 0.20, 0.84, 1.0));
            }
            if c.way != 2 {
                let out = Hand::nips(p(-(w + 9.0), -5.0, front - 9.0), d(-0.5, 0.2, -0.8), d(0.0, 1.0, 0.1), 0.56);
                all[0] = all[0].to(out, c.from(0.60, 0.80)).to(Hand::nips(STOOL + v(4.0, 26.0, 0.0), v(-0.3, -0.9, 0.1), v(0.5, 0.0, 0.8), 0.5), c.from(0.80, 0.98));
            }
        }
        BUTTONS => {
            // from the bottom up. Each of them is found, turned, and let go of
            let n = (b.arg & 7).max(4) as f32;
            let k = ((c.k - 0.14) / 0.66).clamp(0.0, 1.0) * n;
            let i = k.floor().min(n - 1.0);
            let f = k - i;
            let step = i + ease(((f - 0.55) / 0.45).clamp(0.0, 1.0));
            let y = -l.hip[1] * 0.94 + (l.hip[1] * 0.94 - 3.0) * step / n;
            let twist = (f * 3.0 * PI).sin() * if f < 0.55 { 1.0 } else { 0.0 };
            let apart = c.over(0.80, 0.90, 0.95, 1.0);
            for (h, q) in LR.into_iter().enumerate() {
                let on = Hand::nips(p(q * (0.9 + 0.4 * twist + (w - 1.0) * apart), y + 0.35 * q * twist, front - 0.9), d(-q * 0.70, 0.22, 0.30), d(-q * 0.1, 0.3, 0.95), 0.52 + 0.06 * twist);
                all[h] = all[h].to(on, c.over(0.0, 0.14, 0.94, 1.0));
                all[2 + h] = all[2 + h].to(shoulder(q, 0.0), c.over(0.0, 0.14, 0.90, 1.0));
                // one of the lower ones keeps the hem straight
                all[4 + h] = all[4 + h].to(Hand::nips(p(q * (w - 0.6), -l.hip[1] * 0.98, front * 0.7), d(-q * 0.5, 0.5, 0.2), d(-q * 0.3, 0.4, 0.86), 0.5), c.over(0.06, 0.2, 0.84, 1.0));
            }
        }
        COAT | FOLD => {
            let (o, q0, fold) = coat(c, l);
            for (h, q) in LR.into_iter().enumerate() {
                // by the shoulders of it
                let hang = Hand::nips(o + q0 * v(q * 6.4, -0.8, 1.4), q0 * v(-q * 0.4, -0.75, -0.5), q0 * v(-q * 0.3, 0.0, -0.95), 0.52);
                if b.what == COAT {
                    // the first two open it, and put it back over the shoulders; the next have it already
                    let open = Hand::nips(p(q * (2.4 + (w - 1.0) * c.from(0.06, 0.26)), -3.0 - 1.0 * c.from(0.2, 0.34), front - 0.6 - front * 1.3 * c.from(0.16, 0.34)), d(q * 0.35, 0.3, 0.7), d(-q * 0.2, -0.5, 0.8), 0.5);
                    all[h] = all[h].to(open, c.over(0.0, 0.10, 0.36, 0.54));
                    all[2 + h] = all[2 + h].to(hang, c.from(0.10, 0.32));
                    all[4 + h] = all[4 + h].to(Hand::new(at + turn * (wrist(c, l, q) + v(q * 1.0, 0.6, -1.4)), d(-q * 0.3, -0.5, 0.8), d(-q * 0.6, 0.0, 0.8), 0.6), c.over(0.12, 0.24, 0.58, 0.74));
                } else {
                    let press = STOOL + v(q * 4.6, 8.4 - 0.9 * hump((c.k - 0.79) / 0.04) - 0.9 * hump((c.k - 0.84) / 0.04), -2.0);
                    all[2 + h] = hang.to(Hand::new(press, v(-q * 0.35, -0.25, -0.9), v(0.0, -1.0, 0.2), 0.12), c.from(0.56, 0.80)).to(all[2 + h], c.from(0.86, 1.0) * 0.6);
                    // two others lay the sleeves over, and bring up the tail of it
                    let cuff = o + q0 * (v(q * 7.0, -1.6, 0.0) + Quat::from_rotation_z(-q * 2.72 * fold[0]) * v(q * 2.6, -14.0, 0.0) + v(0.0, 0.0, -1.4));
                    let hem = o + q0 * (v(q * 4.6, -12.4, 0.0) + Quat::from_rotation_x(3.0 * fold[1]) * v(0.0, -12.0, 0.0));
                    let on = Hand::nips(cuff.lerp(hem, c.from(0.28, 0.36)), v(-q * 0.5, 0.25, 0.45), v(-q * 0.1, 0.7, 0.6), 0.5);
                    all[4 + h] = all[4 + h].to(on, c.over(0.0, 0.12, 0.52, 0.68));
                }
            }
        }
        SHOE => {
            let i = (b.arg & 1) as usize;
            let foot = at + turn * ankle(c, l, i).unwrap_or(Vec3::ZERO);
            // the heel of it in the hollow of one hand
            let heel = Hand::new(foot + d(0.0, -2.6, 2.0), d(0.35, -0.1, -0.93), d(0.0, 0.93, -0.3), 0.40);
            all[6] = all[6].to(heel, c.over(0.02, 0.17, 0.80, 1.0));
            let (o, q, _) = shod(c, l, i);
            let lace = 0.8 * (c.since() * 7.0).sin() * c.over(0.30, 0.34, 0.42, 0.46);
            let on = Hand::nips(o + q * v(0.6 * lace, 3.2, -1.4), q * v(-0.35, -0.55, 0.65), q * v(-0.2, -0.8, -0.5), 0.52);
            all[7] = all[7].to(on, c.over(0.08, 0.28, 0.85, 1.0));
        }
        POCKET => {
            let n = (c.die(80 + (b.arg & 7) as i64) * 2.99) as usize;
            // at the hip, in the breast of it, or behind
            let q = s;
            let mouth = match n { 0 => v(q * (l.hip[0] + 3.4), -l.hip[1] * 0.92, -1.6), 1 => v(q * 3.0, -7.2, front - 0.3), _ => v(q * (l.hip[0] + 0.8), -l.hip[1] * 0.98, -front * 0.92) };
            let palm = match n { 0 => v(-q, 0.0, 0.1), 1 => v(0.0, 0.0, 1.0), _ => v(0.0, 0.0, -1.0) };
            let deep = 3.2 * c.over(0.22, 0.34, 0.42, 0.50) + 0.5 * (c.since() * 9.0).sin() * c.over(0.30, 0.34, 0.38, 0.42);
            let into = Hand::nips(p(mouth.x, mouth.y + 2.0 - deep, mouth.z), d(-q * 0.12, -1.0, 0.0), turn * palm, 0.30 + 0.24 * c.from(0.36, 0.44));
            // (it is clear of them before it goes up: some of it is large)
            let clear = Vec3::Y * 3.0 + match n { 0 => d(q * 11.0, 0.0, -2.0), 1 => d(q * 7.0, 0.0, -9.0), _ => d(q * 13.0, 0.0, 3.0) };
            all[mine] = ready[mine].to(into.by(Vec3::Y * 4.0), c.from(0.02, 0.20)).to(into, c.from(0.16, 0.26)).to(into.by(clear), c.from(0.50, 0.68)).to(held_up, c.from(0.60, 0.96));
            // and one of the others holds the cloth
            all[4 + mine] = all[4 + mine].to(Hand::nips(p(mouth.x + q * 1.4, mouth.y - 5.0, mouth.z * 0.9), d(-q * 0.6, 0.6, 0.0), turn * palm, 0.5), c.over(0.08, 0.2, 0.46, 0.6));
        }
        GLASSES => {
            // off behind the ears first, and then away
            let eyes = p(0.0, l.head[0] * 0.52, -l.head[1] * 0.5 - 0.8);
            let off = c.from(0.36, 0.52);
            for (h, q) in LR.into_iter().enumerate() {
                let on = Hand::nips(eyes + d(q * (l.head[1] * 0.5 + 0.4), 0.0, 1.2) + d(0.0, 1.0, -7.0) * off, d(-q * 0.35, 0.1, -0.9), d(-q * 0.9, 0.0, 0.3), 0.46);
                all[h] = all[h].to(on, c.over(0.0, 0.26, if q > 0.0 { 2.0 } else { 0.54 }, if q > 0.0 { 3.0 } else { 0.74 }));
            }
            all[1] = all[1].to(held_up, c.from(0.56, 0.96));
        }
        RING => {
            let hand = at + turn * wrist(c, l, s);
            let down = turn * (wrist(c, l, s) - v(s * l.shoulder[0], -l.shoulder[1], 0.0)).normalize_or(Vec3::NEG_Y);
            // their hand lies in one of its hands
            let palm = Hand::new(hand + down * 1.2 - Vec3::Y * 1.3, down + d(-s * 0.3, 0.1, 0.0), Vec3::Y, 0.36);
            all[4 + mine] = all[4 + mine].to(palm, c.over(0.02, 0.16, 0.88, 1.0));
            let finger = hand + down * 4.4 + Vec3::Y * 0.4;
            let turns = 0.5 * (c.since() * 6.0).sin() * c.over(0.30, 0.34, 0.78, 0.80);
            let come = 1.9 * pulls(c) + 6.0 * c.from(0.79, 0.86);
            let on = Hand::nips(finger + down * come, -down * 0.7 + d(-s * 0.3, -0.5, 0.0), d(s * turns, -0.6, 0.5), 0.56);
            all[mine] = all[mine].to(on, c.from(0.08, 0.28)).to(held_up, c.from(0.86, 1.0));
            all[2 + mine] = all[2 + mine].to(shoulder(s, 0.0), c.over(0.05, 0.2, 0.8, 0.95));
        }
        PHOTO | FILE => {
            // it is held to the glass, and turned; and what is on it they are to see as well
            let tilt = 0.25 * (c.since() * 1.3).sin();
            let hold = Hand::nips(p(s * (w + 9.5), 6.0 + 0.4 * c.sway(0.5, 0.0), -5.0), d(-s * 0.12 + tilt, 1.0, 0.05), d(s * 0.25 + 0.5 * tilt, 0.25, -0.95), 0.52);
            if b.what == PHOTO {
                let show = Hand::nips(p(s * 3.0, l.head[0] * 0.30, -l.head[1] * 0.5 - 12.0), d(-s * 0.3, 1.0, 0.05), d(0.0, 0.10, 1.0), 0.52);
                all[mine] = hold.to(show, c.over(0.46, 0.60, 0.88, 1.0));
                // (the others have stopped)
                for x in &mut all[2..] { x.curl = 0.42 }
            } else {
                let kind = b.arg & 7;
                let to = if kind == FACE { SLIT + v(-0.4, 3.0, -1.6) } else { hole_on(kind, s) };
                let way = if kind == FACE { v(0.25, -0.9, 0.35) } else { v(s * 0.25, -0.05, 1.0) };
                // (it lies on the fingers, and is let slide off them)
                let palm = if kind == FACE { v(0.0, 0.3, 1.0) } else { v(0.0, 1.0, 0.1) };
                let put = Hand::nips(to, way, palm, 0.50);
                let near = put.by(-put.way * 9.0 + if kind == FACE { v(0.0, 0.0, -3.0) } else { Vec3::ZERO });
                let round = v(s * (w + 37.0), 101.0, -17.0);
                let via = Hand::nips(round, v(s * 0.3, 0.2, 0.9), v(-s * 0.2, 1.0, 0.0), 0.52);
                let go = hold.to(via, c.from(0.24, 0.42)).to(near, c.from(0.36, 0.60)).to(put, c.from(0.57, 0.67));
                all[mine] = go.to(near.shut(0.28), c.from(0.69, 0.79)).to(via.shut(0.30), c.from(0.74, 0.91)).to(ready[mine], c.from(0.83, 1.0));
            }
        }
        BUNDLE => {
            let (o, _) = heap(c);
            // two of them tie it, two carry it across, and the other two are there to take it
            let tie = 5.0 * (c.since() * 5.0).sin() * c.over(0.14, 0.18, 0.32, 0.38);
            for (i, q) in LR.into_iter().enumerate() {
                let left = Hand::new(o + v(q * (7.4 - 0.2 * tie.abs()), 3.4 + 0.3 * tie * q, -2.0 * (1 - i) as f32), v(-q * 0.35, -0.3, -0.88), v(-q, 0.0, 0.0), 0.34);
                let (first, second) = ([4usize, 6][i], [5usize, 7][i]);
                all[first] = all[first].to(left, c.over(0.0, 0.16, 0.54, 0.68));
                all[second] = all[second].to(left, c.over(0.38, 0.54, 0.85, 1.0));
            }
        }
        BRUSH => {
            let o = brushed(c, l);
            all[0] = o.0;
            // and the first on the other side has their head by the cheek, so that it keeps still
            if l.has(Seat::Head) {
                all[1] = all[1].to(Hand::new(p(l.head[1] * 0.5 + 0.9, l.head[0] * 0.30, -2.6), d(-0.15, 0.45, -0.85), d(-1.0, 0.0, 0.1), 0.18), c.over(0.12, 0.26, 0.76, 0.90));
            }
            all[3] = all[3].to(shoulder(1.0, 0.0), c.over(0.04, 0.2, 0.40, 0.56));
        }
        MIRROR => {
            // it holds it up to them; and all the others lie on them, quite lightly, and are still
            all[2] = shown(c, l).0;
            let on = c.over(0.12, 0.34, 0.78, 0.94);
            let pat = |a: f32| -0.7 * hump((c.k - a) / 0.05) - 0.7 * hump((c.k - a - 0.07) / 0.05);
            all[0] = all[0].to(shoulder(-1.0, pat(0.50)), on);
            all[1] = all[1].to(shoulder(1.0, pat(0.58)), on);
            all[3] = all[3].to(Hand::new(p(w + 1.6, -l.shoulder[1] - 0.34 * l.arm, 0.6), d(-0.3, -0.35, -0.88), d(-1.0, 0.0, 0.3), 0.40), on);
            all[4] = all[4].to(Hand::new(p(-w - 1.6, -l.shoulder[1] - 0.46 * l.arm, 0.4), d(0.3, -0.3, -0.9), d(1.0, 0.0, 0.3), 0.40), on);
            all[5] = all[5].to(Hand::new(p(l.hip[0] + 4.2, -l.hip[1] * 0.80, front * 0.4), d(-0.45, 0.1, -0.85), d(-0.9, 0.0, 0.45), 0.26), on);
            all[6] = all[6].to(Hand::new(p(-l.hip[0] - 4.2, -l.hip[1] * 0.92, front * 0.4), d(0.45, 0.1, -0.85), d(0.9, 0.0, 0.45), 0.26), on);
            all[7] = all[7].to(Hand::new(p(l.hip[0] + 3.4, -l.hip[1] - 0.20 * l.leg, front * 0.2), d(-0.40, 0.25, -0.85), d(-0.95, 0.0, 0.4), 0.24), on);
        }
        APRON => {
            let (o, q0) = bib(c, l);
            // one of the lower ones takes it off the hook, by the side of it, and brings it round
            let edge = Hand::swaps(o + q0 * v(5.4, -8.4, -0.2), [v(0.45, -0.30, 0.84), v(-0.2, 0.95, 0.1)], [v(-0.70, 0.10, -0.70), v(-0.1, 0.95, 0.2)], c.from(0.14, 0.38));
            all[5] = all[5].to(edge, c.over(0.0, 0.13, 0.40, 0.52));
            for (i, q) in LR.into_iter().enumerate() {
                // the first two have it by the upper corners; and then the strings, behind them
                let corner = Hand::nips(o + q0 * v(q * 3.4, -0.6, -0.6), q0 * v(-q * 0.6, -0.3, 0.6), q0 * v(0.0, 0.3, 0.95), 0.5);
                let wait = Hand::nips(p(q * 12.0, -1.0, front - 19.0), d(-q * 0.6, -0.1, 0.6), d(0.0, 0.3, 0.95), 0.36);
                all[i] = all[i].to(wait, c.from(0.12, 0.30)).to(corner, c.from(0.30, 0.41)).to(ready[i], c.from(0.60, 0.74));
                let k = c.from(0.56, 0.70);
                let (a, e) = (p(q * (l.half.x + 2.0), -9.0, front * 0.4), p(q * 1.6, -9.6, -front + 1.6));
                let knot = 1.2 * (c.since() * 6.0).sin() * c.over(0.70, 0.74, 0.86, 0.90);
                all[4 + i] = all[4 + i].to(Hand::nips(a.lerp(e, k) + d(q * (knot + 5.0 * hump(k)), 0.4 * knot * q, 0.0), d(-q * 0.6, 0.0, -0.6), d(0.0, 0.2, -1.0), 0.54), c.over(0.48, 0.58, 0.90, 1.0));
                all[2 + i] = all[2 + i].to(shoulder(q, 0.0), c.over(0.44, 0.58, 0.86, 1.0));
            }
        }
        NUMBER => {
            // this as well: one has it off its hook, and the next one has it from that
            let (o, _) = badge(c, l);
            let press = c.over(0.60, 0.65, 0.69, 0.74);
            all[5] = all[5].to(Hand::swaps(o + v(1.4, -1.0, -0.6), [v(0.45, -0.35, 0.82), v(-0.4, 0.9, 0.1)], [v(-0.70, 0.10, -0.70), v(-0.1, 0.95, 0.2)], c.from(0.15, 0.38)), c.over(0.0, 0.14, 0.38, 0.50));
            let wait = Hand::nips(p(l.half.x + 14.0, 0.0, front - 19.0), d(-0.5, -0.1, 0.8), d(-0.1, 0.4, 0.9), 0.36);
            all[1] = all[1].to(wait, c.from(0.06, 0.26)).to(Hand::nips(o + v(0.6, 0.4, -0.8), d(-0.6, 0.35, 0.6), d(-0.1, 0.4, 0.9), 0.52), c.from(0.27, 0.37)).to(ready[1], c.from(0.74, 0.90));
            all[0] = all[0].to(Hand::new(p(-4.6, -9.4, front - 1.8), d(0.75, 0.35, 0.2), d(0.2, 0.0, 1.0), 0.16).by(d(0.0, 0.0, 0.8 * press)), c.over(0.34, 0.56, 0.78, 0.96));
        }
        LET => for (i, q) in LR.into_iter().enumerate() {
            // up with their hands again, where they were; and it pats them on the shoulder, twice
            if l.has([Seat::ArmL, Seat::ArmR][i]) {
                all[i] = all[i].to(under(q), c.over(0.0, 0.12, 0.62, 0.76));
            }
            let pat = -0.9 * hump((c.k - 0.60) / 0.06) - 0.9 * hump((c.k - 0.69) / 0.06);
            all[2 + i] = all[2 + i].to(shoulder(q, if q > 0.0 { pat } else { 0.0 }), c.over(0.30, 0.48, 0.80, 0.94));
        },
        _ => {}
    }
    all
}
/// The coat: where the collar of it is, how it is turned, and how far the sleeves and the tail of it have been laid over.
fn coat(c: &Cue, l: &Cargo) -> (Vec3, Quat, [f32; 2]) {
    let (at, turn) = placed(c, l);
    let front = (l.half.z - 0.6).clamp(3.0, 12.0);
    let up = v(-31.0, 74.0, -30.0);
    if c.is(COAT) {
        let (on, off) = (at + turn * v(0.0, -2.0, front + 1.4), at + turn * v(0.0, -9.0, front + 9.0));
        let k = c.from(0.60, 0.98);
        // off the shoulders and down; and then round by the left of them
        return (on.lerp(off, c.from(0.34, 0.60)).lerp(up, k) + v(-6.0, 0.0, 4.0) * hump(k), turn.slerp(Quat::from_rotation_y(0.5), k), [0.0; 2]);
    }
    let fold = [c.from(0.09, 0.29), c.from(0.33, 0.50)];
    let lay = c.from(0.50, 0.74);
    (up.lerp(STOOL + v(0.0, 6.6, 5.0), lay), Quat::from_rotation_y(0.5 * (1.0 - lay)) * Quat::from_rotation_x(1.5 * lay), fold)
}
/// The shoe: the ankle in it, how it is turned, and how much there is to be seen of it.
fn shod(c: &Cue, l: &Cargo, i: usize) -> (Vec3, Quat, f32) {
    let (at, turn) = placed(c, l);
    let stands = ROW + Vec3::X * (LR[i] * 1.7);
    let foot = at + turn * ankle(c, l, i).unwrap_or(Vec3::ZERO);
    let on = turn * Quat::from_rotation_x(0.95 * c.over(0.14, 0.34, 0.60, 0.80));
    let off = c.from(0.45, 0.55);
    let k = c.from(0.54, 0.81);
    let from = foot + on * v(0.0, -2.4 - 5.0 * off, -3.0 * off);
    let q = on.slerp(Quat::IDENTITY, c.from(0.52, 0.80));
    (from.lerp(stands + Vec3::Y * 1.2 * (1.0 - c.from(0.80, 0.85)), k) + v(5.0, 7.0, -4.0) * hump(k), q, c.from(0.44, 0.47))
}
/// The pile: on the stool, across behind their back, and in by the hatch. And how far the flap of that is open.
fn heap(c: &Cue) -> (Vec3, f32) {
    let k = c.from(0.40, 0.80);
    let mid = v(4.0, 64.0, -30.0);
    let to = CHUTE + v(-2.0, -3.4, -2.6);
    let p = STOOL.lerp(mid, k).lerp(mid.lerp(to, k), k);
    let into = c.from(0.80, 0.90);
    // (it goes to and fro a while, when it has had something)
    let flap = c.from(0.70, 0.80) * (1.0 - c.from(0.88, 0.92)) + 0.3 * ((c.k - 0.92).max(0.0) * 60.0).sin() * (-(c.k - 0.92).max(0.0) * 26.0).exp() * if c.k > 0.92 { 1.0 } else { 0.0 };
    (p + v(2.6, 0.0, 7.6) * into, flap)
}
/// From when to when it brushes: where that begins in the beat, and how long it goes on.
const STROKES: [f32; 2] = [0.26, 0.46];
/// Four strokes: two down their hair as far as the collar, and two down the sleeve as far as the elbow, in whatever order. As they stand: where the
/// bristles touch, which way they look, which way the brush lies; and how much of a stroke it is just now.
fn stroke(c: &Cue, l: &Cargo) -> ([Vec3; 3], f32) {
    let k = ((c.k - STROKES[0]) / STROKES[1]).clamp(0.0, 1.0) * 4.0;
    let i = k.floor().min(3.0);
    let f = k - i;
    let end = |i: f32, k: f32| {
        if (i as u8 + (c.beat.arg & 3)) % 4 < 2 && l.has(Seat::Head) {
            [v(-l.head[1] * 0.5 - 1.8 - 0.4 * k, l.head[0] * (0.96 - 0.90 * k), 0.8 + 1.0 * k), v(1.0, -0.1, -0.12), v(0.04, -0.30 - 0.2 * k, -0.95)]
        } else {
            [v(-l.half.x - 0.5 - 0.19 * l.arm * k, -l.shoulder[1] * 0.6 - 0.58 * l.arm * k, -0.3), v(0.95, -0.30, 0.0), v(0.10, -0.40, -0.90)]
        }
    };
    // down; and off it, and up to where the next one begins
    let (a, b, next) = (end(i, 0.0), end(i, 1.0), end((i + 1.0).min(3.0), 0.0));
    let (down, back) = (ease((f / 0.60).min(1.0)), ease(((f - 0.60) / 0.40).clamp(0.0, 1.0)));
    let mut at: [Vec3; 3] = std::array::from_fn(|n| a[n].lerp(b[n], down).lerp(next[n], back));
    at[0] -= v(3.4, 0.0, 0.0) * hump(back);
    (at, if (0.0..0.60).contains(&f) && c.k > STROKES[0] && k < 4.0 { hump(f / 0.60) } else { 0.0 })
}
/// The hand with the brush, and whether it has got it.
fn brushed(c: &Cue, l: &Cargo) -> (Hand, f32) {
    let (at, turn) = placed(c, l);
    let p = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    let w = l.half.x.max(7.0);
    let peg = Hand::nips(hook(0) + v(0.0, 0.0, -0.6), v(-0.30, -0.35, 0.90), v(0.3, -0.9, -0.2), 0.62);
    let ([o, face, way], _) = stroke(c, l);
    let way = way.normalize();
    let on = Hand::nips(at + turn * (o - face.normalize() * 2.2 - way * 6.8), turn * way, turn * face, 0.62);
    let wait = Hand::nips(p(-w - 13.0, 6.0, 5.0), turn * v(0.35, -0.30, -0.88), turn * v(0.9, -0.3, 0.1), 0.62);
    let ready = Hand::new(p(-(w + 0.34 * l.arm + 1.0), -6.0, -8.0), turn * v(0.72, -0.1, -0.35), turn * v(0.6, -0.1, 0.5), 0.30);
    let has = c.over(0.13, 0.15, 0.855, 0.875);
    (ready.to(peg, c.from(0.0, 0.13)).to(wait, c.from(0.14, 0.24)).to(on, c.over(0.21, 0.26, 0.72, 0.78)).to(peg, c.from(0.75, 0.86)).to(ready, c.from(0.87, 1.0)), has)
}
/// The hand with the mirror, and whether it has got it.
fn shown(c: &Cue, l: &Cargo) -> (Hand, f32) {
    let (at, turn) = placed(c, l);
    let p = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    let w = l.shoulder[0].max(5.0);
    let peg = Hand::nips(hook(1) + v(0.0, 0.4, -0.4), v(-0.25, -0.35, 0.90), v(0.3, -0.9, -0.2), 0.60);
    // before their face, a little to the side, and it looks at them
    let up = Hand::nips(p(-7.0, l.head[0] * 0.5 - 7.4, -l.head[1] * 0.5 - 15.0 + 1.5 * c.sway(0.3, 0.0)), turn * v(0.42, 0.90, -0.10), turn * v(0.36, 0.0, 0.93), 0.58);
    let via = Hand::nips(p(-(w + 21.0), -4.0, -4.0), turn * v(0.1, 0.6, -0.8), turn * v(0.6, 0.6, 0.3), 0.60);
    let ready = Hand::new(p(-(w + 0.34 * l.arm + 5.0), -1.0, 6.0), turn * v(0.72, -0.35, -0.6), turn * v(0.6, -0.1, 0.5), 0.30);
    let has = c.over(0.12, 0.14, 0.885, 0.905);
    (ready.to(peg, c.from(0.0, 0.12)).to(via, c.from(0.14, 0.27)).to(up, c.from(0.23, 0.38)).to(via, c.from(0.70, 0.81)).to(peg, c.from(0.78, 0.89)).to(ready, c.from(0.90, 1.0)), has)
}
/// From the leaf on the right, out past their elbow, and round to the front of them.
fn round_them(l: &Cargo, a: Vec3, d: Vec3, k: f32) -> Vec3 {
    let (b, c) = (v(l.half.x + 38.0, 74.0, -20.0), v(l.half.x + 22.0, 90.0, -84.0));
    let (ab, bc, cd) = (a.lerp(b, k), b.lerp(c, k), c.lerp(d, k));
    ab.lerp(bc, k).lerp(bc.lerp(cd, k), k)
}
/// The apron: off its hook, held up before them, and against them.
fn bib(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let (at, turn) = placed(c, l);
    let front = -(l.half.z - 0.6).clamp(3.0, 12.0);
    let on = at + turn * v(0.0, -4.6, front - 0.7);
    if !c.is(APRON) {
        return (on, turn);
    }
    let held = at + turn * v(0.0, -3.0, front - 15.0);
    let k = c.from(0.13, 0.42);
    // (by one side it hangs askew)
    let askew = Quat::from_rotation_z(-0.30 * c.over(0.12, 0.20, 0.34, 0.42));
    (round_them(l, hook(2), held, k).lerp(on, c.from(0.48, 0.58)), Quat::IDENTITY.slerp(turn, k) * askew)
}
/// And the number, that is pinned to it on the left.
fn badge(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let (at, turn) = placed(c, l);
    let front = -(l.half.z - 0.6).clamp(3.0, 12.0);
    let on = at + turn * v(-2.6, -5.4, front - 1.5);
    if !c.is(NUMBER) {
        return (on, turn);
    }
    let k = c.from(0.14, 0.56);
    (round_them(l, hook(3), on + turn * v(0.0, 0.0, -2.0), k).lerp(on, c.from(0.58, 0.65)), Quat::IDENTITY.slerp(turn, k))
}
/// Which of the small things is in its fingers just now.
fn fingered(c: &Cue) -> Option<u8> {
    let n = c.beat.arg & 7;
    match c.beat.what {
        POCKET if c.k > 0.42 => Some(n),
        GLASSES if c.k > 0.30 => Some(SPECS),
        RING if c.k > 0.785 => Some(BAND),
        PHOTO => Some(FACE),
        FILE if c.k < 0.86 => Some(n),
        COLLAR if c.way != 2 && (0.56..0.99).contains(&c.k) => Some(TIE),
        _ => None,
    }
}

/// What it holds the glass before: from where, at what, and how many of the others it swings in.
fn peers(c: &Cue, l: &Cargo) -> (Vec3, Vec3, [f32; 2]) {
    let b = c.beat;
    let (at, turn) = placed(c, l);
    let p = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    let d = |x: f32, y: f32, z: f32| turn * v(x, y, z);
    let face = p(0.0, l.head[0] * 0.55, -l.head[1] * 0.45);
    let over = p(6.0 + 1.5 * c.sway(0.12, 0.0), 27.0, -5.0);
    let work = |to: Vec3| (at + v((to.x - at.x) * 0.4 + 9.0, 27.0, -20.0), to, [0.0; 2]);
    match b.what {
        IDLE => { let (o, to) = bowed(c); (o, to, [0.0; 2]) }
        TAKE => (bowed(c).0.lerp(p(15.0, 17.0, -9.0), c.from(0.1, 0.6)), face, [0.0; 2]),
        LOOK => {
            // from their head to their feet, and up again
            let k = c.over(0.12, 0.48, 0.56, 0.90);
            (p(13.0, 20.0 - 10.0 * k, -22.0), face - Vec3::Y * k * l.drop().min(58.0), [c.from(0.3, 0.4) * (1.0 - c.from(0.8, 0.9)), 0.0])
        }
        COLLAR => work(p(0.0, -2.0, -5.0)),
        BUTTONS => { let y = -l.hip[1] * 0.94 * (1.0 - c.from(0.14, 0.80)); work(p(0.0, y, -5.0)) }
        COAT => work(p(0.0, -4.0, 2.0)),
        FOLD => (v(-13.0, 112.0, -36.0), coat(c, l).0 - Vec3::Y * 6.0, [0.0; 2]),
        SHOE => { let foot = p(LR[(b.arg & 1) as usize] * 3.0, -l.hip[1] - 0.7 * l.leg, -9.0); (at + v(18.0, 16.0, -18.0), foot.lerp(face, c.over(0.04, 0.12, 0.16, 0.26)).lerp(ROW, c.from(0.50, 0.92)), [0.0; 2]) }
        POCKET | GLASSES | RING => {
            let s = side(c, l);
            let up = p(s * (l.shoulder[0].max(5.0) + 9.5), 8.0, -5.0);
            let (from, to, _) = work(if b.what == RING { at + turn * wrist(c, l, s) } else if b.what == GLASSES { face } else { p(s * 6.0, -l.hip[1] * 0.7, -3.0) });
            let late = if b.what == RING { 0.88 } else { 0.62 };
            (from.lerp(up + v(-s * 3.0, 13.0, -13.0), c.from(late, late + 0.12)), to.lerp(up + Vec3::Y * 2.0, c.from(late - 0.1, late + 0.1)), [0.0; 2])
        }
        PHOTO | FILE => {
            // close to it. One glass more; and another
            let s = side(c, l);
            let up = p(s * (l.shoulder[0].max(5.0) + 9.5), 8.0, -5.0);
            let near = up + v(-s * 2.0, 9.0 - 1.5 * c.sway(0.3, 0.0), -12.0);
            if b.what == PHOTO {
                let show = c.over(0.46, 0.60, 0.88, 1.0);
                let pic = p(s * 3.0, l.head[0] * 0.30 + 3.0, -l.head[1] * 0.5 - 12.0);
                (near.lerp(p(-s * 11.0, l.head[0] + 5.0, -8.0), show), (up + Vec3::Y * 2.0).lerp(pic, c.from(0.44, 0.54)).lerp(face, c.over(0.62, 0.70, 0.80, 0.90)), if s < 0.0 { [c.from(0.08, 0.16), c.from(0.22, 0.30) * (1.0 - show)] } else { [c.from(0.22, 0.30) * (1.0 - show), c.from(0.08, 0.16)] })
            } else {
                let away = c.from(0.30, 0.50);
                (near.lerp(over, away), (up + Vec3::Y * 2.0).lerp(if b.arg & 7 == FACE { SLIT } else { hole_on(b.arg, s) }, away).lerp(face, c.from(0.84, 0.98)), [c.over(0.05, 0.12, 0.28, 0.36), c.over(0.15, 0.20, 0.25, 0.32) * if c.die(40 + (b.arg & 7) as i64) > 0.4 { 1.0 } else { 0.0 }])
            }
        }
        BUNDLE => { let o = heap(c).0; (v(o.x * 0.35, 116.0, -34.0), o, [0.0; 2]) }
        BRUSH => { let o = stroke(c, l).0[0]; (p(-3.0, 24.0, -17.0), p(o.x, o.y, o.z), [0.0; 2]) }
        // beside their cheek: they look into it together
        MIRROR => {
            let k = c.over(0.20, 0.40, 0.74, 0.94);
            (over.lerp(p(l.head[1] * 0.5 + 7.0, l.head[0] * 0.62, -1.0), k) + d(8.0, 0.0, 0.0) * hump(k), face.lerp(p(-3.0, l.head[0] * 0.5, -l.head[1] * 0.5 - 15.0), k), [c.over(0.04, 0.16, 0.94, 1.0), 0.0])
        }
        APRON => { let o = bib(c, l).0; (p(12.0, 24.0, -20.0), o - Vec3::Y * 6.0, [0.0; 2]) }
        NUMBER => work(badge(c, l).0),
        WAIT => (p(4.0, 10.0, -24.0 - 2.0 * hump(c.k)), face, [c.from(0.4, 0.5), 0.0]),
        LET => (p(13.0, 18.0, -14.0).lerp(bowed(c).0, c.from(0.6, 1.0)), face, [0.0; 2]),
        _ => (over, face, [0.0; 2]),
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { soul: false, awake: false, fear: 0.0, ..Cargo::somebody() });
    let b = c.beat;
    let idle = b.what == IDLE;
    // ---- nobody treads it, and it goes: slowly when there is nothing to be done, and faster when there is
    let went = c.t * if idle { 0.22 } else { 0.7 } * 2.0 * PI;
    j.turn(TREAD, Vec3::X, 11.0 * went.sin()).turn(WHEEL, Vec3::X, went.to_degrees() % 360.0);
    // ---- it leans to whatever it is about, and it breathes, for that is polite
    let s = side(c, &l);
    let (lean, round) = match b.what {
        IDLE => (1.0 * c.sway(0.13, 0.0), 5.0 * c.sway(0.045, 0.2)),
        SHOE => (7.0 * c.over(0.0, 0.2, 0.8, 1.0), -8.0 * c.from(0.5, 0.8) * (1.0 - c.from(0.9, 1.0))),
        FILE => (3.0 * (1.0 - c.from(0.3, 0.5)), s * -20.0 * c.over(0.28, 0.52, 0.76, 0.98)),
        FOLD => (3.0, 15.0 * c.over(0.0, 0.2, 0.86, 1.0)),
        BUNDLE => (3.0, 15.0 * c.over(0.0, 0.1, 0.36, 0.5) - 20.0 * c.over(0.45, 0.7, 0.86, 1.0)),
        MIRROR | WAIT => (4.0 * c.over(0.1, 0.3, 0.86, 1.0), 0.0),
        _ => (2.0 + 0.8 * c.sway(0.21, 0.0), 2.0 * c.sway(0.13, 0.4)),
    };
    j.turn(BUST, Vec3::X, -lean).turn(BUST, Vec3::Y, round);
    j.size(BUST, Vec3::new(1.0, 1.0, 1.0 + 0.012 * c.sway(0.22, 0.0)));

    // ---- the hands. When somebody is speaking to it they stop, all of them, and it listens
    let all = hands(c, &l);
    for (h, x) in all.iter().enumerate() {
        let (q, i, id) = (LR[h % 2], h / 2, arm(h));
        let turn = x.turn();
        // (whichever goes round to the pigeonholes behind goes there with its elbow up)
        let out = if b.what == FILE && h == if s < 0.0 { 0 } else { 1 } { v(0.45 * q, 1.0, 0.0) } else { v(q, [0.75, 0.40, 0.05, -0.35][i], [if idle { 0.45 } else { 0.10 }, 0.25, 0.30, 0.20][i]) };
        j.reach(id, x.at - turn * HOLLOW, out);
        j.face(id[2], turn, 1.0);
        let play = 0.03 * c.sway(0.37, h as f32 * 0.29);
        let curl = (x.curl + play).clamp(0.0, 1.0);
        j.turn(id[2] + 1, Vec3::X, 78.0 * curl).turn(id[2] + 2, Vec3::X, 92.0 * curl);
        j.turn(id[2] + 3, v(0.75, 0.0, -q * 0.65), 46.0 * curl - 6.0);
    }
    let nip = |j: &Joints, h: usize| j.at(arm(h)[2]).transform_point3(limb(h)[2] + NIP);
    let hand = |j: &Joints, h: usize| Quat::from_mat3a(&j.at(arm(h)[2]).matrix3).normalize();

    // ---- the glass
    let (from, to, more) = peers(c, &l);
    let (at, turned) = placed(c, &l);
    let hush = (c.voice * 1.6).min(1.0) * if idle { 0.0 } else { 1.0 };
    let face = at + turned * v(0.0, l.head[0] * 0.55, -l.head[1] * 0.45);
    let to = to.lerp(face, 0.85 * hush);
    // (up and over, like a question mark)
    j.reach(NECK, from, v(0.25, 1.0, 0.1));
    let d = (to - j.pivot(NECK[2])).normalize_or(Vec3::NEG_Z);
    let look = Quat::from_rotation_y((-d.x).atan2(-d.z)) * Quat::from_rotation_x(d.y.clamp(-1.0, 1.0).asin()) * Quat::from_rotation_z((16.0 * hush + 4.0 * c.sway(0.07, 0.0)).to_radians());
    j.face(NECK[2], look, 1.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(FLIP[i], Vec3::Z, q * 152.0 * (1.0 - more[i].clamp(0.0, 1.0)));
    }

    // ---- the coat, and the pile that comes of it
    let gone = Vec3::splat(0.02);
    if matches!(b.what, COAT | FOLD) {
        let (o, q, fold) = coat(c, &l);
        j.slide(CLOTH, o - peg()).face(CLOTH, q, 1.0);
        // (there is not much of a coat to be seen until it is off their shoulders)
        let much = if b.what == COAT { c.from(0.30, 0.42) } else { 1.0 - c.from(0.75, 0.80) };
        j.size(CLOTH, Vec3::splat(much.max(0.02)) * v((l.shoulder[0] / 7.0).clamp(0.8, 1.7), 1.0, 1.0));
        for (i, s) in LR.into_iter().enumerate() {
            // back with their arms, first; and then they hang
            let back = if b.what == COAT { 34.0 * c.over(0.30, 0.42, 0.56, 0.72) } else { 0.0 };
            j.turn(SLEEVE[i], Vec3::X, -back).turn(SLEEVE[i], Vec3::Z, -s * 156.0 * fold[0]);
        }
        j.turn(TAIL, Vec3::X, 172.0 * fold[1]);
    } else {
        j.size(CLOTH, gone);
    }
    let lies = match b.what { FOLD => c.from(0.73, 0.80), BUNDLE => 1.0 - c.from(0.86, 0.92), IDLE | TAKE => 0.0, _ => if b.arg & LIES != 0 { 1.0 } else { 0.0 } };
    j.size(PILE, Vec3::splat(lies.max(0.02)));
    if b.what == BUNDLE {
        let (o, flap) = heap(c);
        j.slide(PILE, o - STOOL).turn(PILE, Vec3::Y, 62.0 * c.from(0.44, 0.78));
        j.turn(FLAP, Leaf::side(1.0).turn() * Vec3::X, 74.0 * flap);
    }
    for i in 0..2 {
        if b.what == SHOE && (b.arg & 1) as usize == i {
            let (o, q, much) = shod(c, &l, i);
            j.slide(SHOES[i], o - (ROW + Vec3::X * (LR[i] * 1.7))).face(SHOES[i], q, 1.0).size(SHOES[i], Vec3::splat(much.max(0.02)));
        } else {
            // it pushes them back into the row, at the end, and then there are no more of them than before
            let there = !idle && b.arg & SHOD[i] != 0;
            let k = if b.what == LET { c.from(0.4, 0.9) } else { 0.0 };
            j.size(SHOES[i], if there { Vec3::splat((1.0 - k).max(0.02)) } else { gone }).slide(SHOES[i], Vec3::Z * 5.0 * k);
        }
    }

    // ---- whatever it has between its fingers
    let has = fingered(c);
    for n in 0..8u8 {
        let home = if n == FACE { SLIT } else { hole(n) };
        if has != Some(n) {
            // (what is about to be found is on its way there already, and nobody sees it)
            let k = match b.what { POCKET if b.arg & 7 == n => c.from(0.0, 0.40), GLASSES if n == SPECS => c.from(0.0, 0.30), RING if n == BAND => c.from(0.1, 0.76), COLLAR if n == TIE && c.way != 2 => c.from(0.0, 0.54), _ => 0.0 };
            if k > 0.0 {
                let h = if n == TIE || s < 0.0 { 0 } else { 1 };
                let o = nip(j, h);
                j.slide(THING + n, (o - home) * k);
            } else if b.what == FILE && b.arg & 7 == n && n != FACE {
                j.slide(THING + n, hole_on(n, s) - home);
            }
            j.size(THING + n, gone);
            continue;
        }
        let h = if n == TIE || s < 0.0 { 0 } else { 1 };
        let (o, q) = (nip(j, h), hand(j, h) * Quat::from_rotation_z(PI));
        // (it comes out of the pocket small, as things do that have been folded; and goes back into the dark)
        let much = match b.what { POCKET => c.from(0.42, 0.52), FILE => 1.0 - c.from(0.74, 0.86), COLLAR => c.over(0.56, 0.66, 0.90, 0.99), GLASSES => c.from(0.30, 0.36), RING => c.from(0.785, 0.80), _ => 1.0 };
        let (o, q) = match b.what {
            // on their face, until it has been taken off
            GLASSES => { let k = c.from(0.50, 0.66); let eyes = at + turned * (v(0.0, l.head[0] * 0.52 - 1.4, -l.head[1] * 0.5 - 0.9) + v(0.0, 1.0, -7.0) * c.from(0.36, 0.52)); (eyes.lerp(o, k.max(1.0 - c.from(0.30, 0.36))), turned.slerp(q, k)) }
            // and in its hole from when it has been let go of
            FILE => { let k = c.from(0.62, 0.69); (o.lerp(if n == FACE { SLIT } else { hole_on(n, s) }, k), q.slerp(if n == FACE { Quat::from_rotation_y(0.36) } else { Quat::IDENTITY }, k)) }
            _ => (o, q),
        };
        j.slide(THING + n, o - home).face(THING + n, q, 1.0).size(THING + n, Vec3::splat(much.max(0.02)));
    }
    // ---- brush, mirror, apron and number, wherever they are
    for (id, n, h, on) in [(BRISTLE, 0usize, 0usize, if b.what == BRUSH { brushed(c, &l).1 } else { 0.0 }), (GLASS, 1, 2, if b.what == MIRROR { shown(c, &l).1 } else { 0.0 })] {
        if on > 0.0 {
            // (as it is drawn it hangs down from what holds it, and in the hand it stands up out of it)
            let q = hand(j, h) * Leaf::side(-1.0).turn().inverse();
            j.slide(id, (nip(j, h) - hook(n)) * on).face(id, Quat::IDENTITY.slerp(q, on), 1.0);
        } else {
            j.turn(id, Vec3::Z, 1.5 * c.sway(0.17, n as f32 * 0.4));
        }
    }
    let dressed = c.way == 2 && !matches!(b.what, IDLE | TAKE | LOOK) && !(b.what == BRUSH && c.was.what == LOOK);
    for (id, n, worn, (o, q)) in [(BIB, 2usize, dressed && worn(b.what, false), bib(c, &l)), (BADGE, 3, dressed && worn(b.what, true), badge(c, &l))] {
        if worn {
            // (from then on it is theirs)
            let off = if b.what == LET { ((c.k - b.when) / (1.0 - b.when)).clamp(0.0, 1.0) } else { 0.0 };
            j.slide(id, (o - hook(n)) * (1.0 - off)).face(id, q, 1.0).size(id, Vec3::splat(if off > 0.0 { (1.0 - 5.0 * off).max(0.02) } else { 1.0 }) * if id == BIB { v((l.shoulder[0] / 7.0).clamp(0.8, 1.9), 1.0, 1.0) } else { Vec3::ONE });
        } else {
            j.turn(id, Vec3::Z, 1.2 * c.sway(0.15, n as f32 * 0.3));
        }
    }
}
/// Have they got the apron on by then, or the number?
fn worn(what: u8, number: bool) -> bool {
    match what { APRON => !number, NUMBER | COLLAR | BRUSH | WAIT | MIRROR | LET => true, _ => false }
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|l| hand == 0 && l.sort == Sort::Body)?;
    let (at, turn) = placed(c, &l);
    let b = c.beat;
    let mut h = Held::hung();
    let live = if l.awake { l.fear } else { 0.0 };
    for (i, _) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|x| l.has(x.1)) {
        let q = LR[i];
        let tug = v(0.5 * c.sway(1.1, i as f32 * 0.4), 0.6 * c.sway(1.7, i as f32 * 0.3).max(0.0), 0.7 * c.sway(0.9, i as f32 * 0.6)) * live;
        h.at[i] = Some(wrist(c, &l, q) + if matches!(b.what, TAKE | LET | COAT | RING | IDLE) { Vec3::ZERO } else { tug });
    }
    for (i, s) in [Seat::LegL, Seat::LegR].into_iter().enumerate() {
        if l.has(s) {
            h.at[2 + i] = ankle(c, &l, i);
        }
    }
    h.shake = match b.what { RING => 0.30 * pulls(c), COAT => 0.12 * hump(c.k), COLLAR => 0.10 * c.over(0.24, 0.32, 0.46, 0.54), _ => 0.0 };
    // (it is so careful that one keeps still)
    h.slack = match b.what { MIRROR | PHOTO | GLASSES => 0.60, LOOK | WAIT => 0.40, _ => 0.25 };
    h.sway = match b.what { LOOK => [0.0, 5.0 * (c.from(0.10, 0.94) * 2.0 * PI).cos() * c.over(0.1, 0.2, 0.8, 0.94)], _ => [0.0; 2] };
    Some(Grip { at: place(at, turn), held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // two lamps, and a small one that goes with the glass
    for q in LR {
        out.push(Fx { what: Stuff::Glow, at: v(q * 20.0, 134.0, -17.0), way: Vec3::X * 104.0, much: 0.55, hue: 0xFFD8A0 });
    }
    let eye = j.at(NECK[2]).transform_point3(Vec3::from(NECKS[2]) + v(0.0, 5.6, -7.0));
    out.push(Fx { what: Stuff::Glow, at: eye, way: Vec3::X * 40.0, much: if c.is(IDLE) { 0.3 } else { 0.6 }, hue: 0xFFF0D8 });
    let Some(l) = c.load else { return };
    let (at, turn) = placed(c, &l);
    if c.is(BRUSH) {
        let ([o, ..], much) = stroke(c, &l);
        if much > 0.1 {
            out.push(Fx { what: Stuff::Dust, at: at + turn * o, way: turn * v(-7.0, -14.0, -3.0), much: 0.4 * much, hue: 0xD8C8B0 });
        }
    }
    if c.is(SHOE) && (0.80..0.88).contains(&c.k) {
        out.push(Fx { what: Stuff::Dust, at: ROW, way: v(0.0, 3.0, -5.0), much: 0.15, hue: 0xC0B0A0 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.10, "cloth", 0.3), Heard(0.40, "click", 0.4), Heard(0.60, "cloth", 0.3)],
        LOOK => &[Heard(0.10, "cloth", 0.3), Heard(0.36, "glass_flip", 0.3)],
        COLLAR => &[Heard(0.28, "button", 0.4), Heard(0.60, "silk", 0.5)],
        BUTTONS => &[Heard(0.18, "button", 0.4), Heard(0.32, "button", 0.4), Heard(0.46, "button", 0.4), Heard(0.60, "button", 0.4), Heard(0.74, "button", 0.4), Heard(0.88, "cloth", 0.4)],
        COAT => &[Heard(0.16, "cloth", 0.5), Heard(0.40, "silk", 0.5), Heard(0.66, "cloth", 0.5)],
        FOLD => &[Heard(0.14, "cloth", 0.4), Heard(0.38, "cloth", 0.4), Heard(0.78, "pop", 0.2), Heard(0.84, "pop", 0.2)],
        SHOE => &[Heard(0.32, "laces", 0.5), Heard(0.50, "pop", 0.3), Heard(0.84, "tick", 0.5)],
        POCKET => &[Heard(0.24, "cloth", 0.4), Heard(0.44, "rattle", 0.2)],
        FILE => &[Heard(0.10, "glass_flip", 0.4), Heard(0.18, "glass_flip", 0.3), Heard(0.66, "drawer", 0.4)],
        PHOTO => &[Heard(0.10, "glass_flip", 0.4), Heard(0.26, "glass_flip", 0.4), Heard(0.70, "breath", 0.2)],
        GLASSES => &[Heard(0.34, "click", 0.3), Heard(0.70, "click", 0.4)],
        RING => &[Heard(0.38, "strain", 0.2), Heard(0.54, "strain", 0.25), Heard(0.72, "strain", 0.3), Heard(0.80, "coin", 0.5)],
        BUNDLE => &[Heard(0.18, "rope_pull", 0.5), Heard(0.30, "rope_pull", 0.5), Heard(0.72, "creak_brass", 0.4), Heard(0.90, "bump", 0.4)],
        BRUSH => &[Heard(0.27, "brush_stroke", 0.5), Heard(0.385, "brush_stroke", 0.5), Heard(0.50, "brush_stroke", 0.5), Heard(0.615, "brush_stroke", 0.5)],
        MIRROR => &[Heard(0.12, "click", 0.3), Heard(0.44, "breath", 0.3)],
        APRON => &[Heard(0.13, "cloth", 0.5), Heard(0.36, "cloth", 0.3), Heard(0.56, "cloth", 0.4), Heard(0.78, "rope_pull", 0.4)],
        NUMBER => &[Heard(0.12, "tick", 0.3), Heard(0.34, "tick", 0.3), Heard(0.64, "click", 0.6)],
        LET => &[Heard(0.54, "clamp", 0.4), Heard(0.62, "cloth", 0.2), Heard(0.72, "cloth", 0.2)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::VALET,
    draw: frame,
    calls: "the valet",
    says: "It takes off them whatever they have on, and out of their pockets whatever there is. It folds everything.",
    ways: &[
        Way { calls: "strip", says: "Collar, buttons, shoes, pockets. Everything is looked at, and has its place.", plan: strip },
        Way { calls: "only the pockets", says: "They keep what they have on. What is in it they do not keep.", plan: pockets },
        Way { calls: "dress", says: "The other way round, for whoever is to work here: an apron, and a number.", plan: dress },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("treadle", 0.25)),
    places: 0,
    ports: &[Port { at: [0.0, 90.0, -48.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 90.0, -48.0], way: [-1.0, 0.0, 0.0] }, Port { at: [46.0, 34.0, 12.0], way: [0.0, 0.0, 1.0] }],
    solid: &[[-57.0, 0.0, 8.0, 57.0, 150.0, 42.0], [-19.0, 0.0, -20.0, 20.0, 118.0, -3.0], [-37.0, 0.0, -28.0, -21.0, 24.0, -12.0], [25.0, 0.0, -15.0, 55.0, 24.0, -1.0]],
}];
