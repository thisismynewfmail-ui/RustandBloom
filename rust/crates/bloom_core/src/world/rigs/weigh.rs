//! Where they are weighed, and given a number.
//!
//! It is the only machine of the yard that anybody is meant to see, and somebody has taken trouble over it. It stands in the hall, in a good
//! light: white enamel, brass, and over it a dial like the clock of a station, with the hundredweights round the edge of it. What stands
//! open under the dial is a chair, if one does not look twice, and a rib cage if one does. It holds out a hand to whoever is brought. The
//! hand is china; it has been broken once, and was mended with gold. It waits until it is taken.
//!
//! It leads them in backwards, so that they need not see where they are going, and helps them up the step. It lifts their arms for them, and
//! the ribs close under those, one pair after another, and take the weight off their feet. Nothing about it is rough. It measures what there
//! is to be measured, it looks into each eye in turn, it taps on the breastbone and puts its ear to that, it ties a number to their wrist
//! and straightens their collar. Then what they stood on opens, and it lets them down through the floor, and holds their hand for as long
//! as it can be reached. After that it wipes the plate.
//!
//! It is the last thing in the building that is polite to them. The enamel is only on the front.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::droid::{Class, Seat};
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::PI;

// ---- the beats
const OFFER: u8 = 1;
const LEAD: u8 = 2;
const FETCH: u8 = 3;
const CLOSE: u8 = 4;
const LIFT: u8 = 5;
const MEASURE: u8 = 6;
const EYES: u8 = 7;
const TAP: u8 = 8;
const MOUTH: u8 = 9;
const PALM: u8 = 10;
const PUNCH: u8 = 11;
const WIRE: u8 = 12;
const TIDY: u8 = 13;
const WAIT: u8 = 14;
const OPEN: u8 = 15;
const LOWER: u8 = 16;
const RISE: u8 = 17;
const WIPE: u8 = 18;
const DOWN: u8 = 19;
const BACK: u8 = 20;

// ---- the joints
const NEEDLE: u8 = 1;
const WORTH: u8 = 2;
const BEAM: u8 = 3;
const POISE: u8 = 4;
const BOB: u8 = 5;
const PENDULUM: u8 = 6;
/// the telescope the cage hangs on, from the thick end to the thin one
const TUBE: [u8; 4] = [7, 8, 9, 10];
const CAGE: u8 = 11;
const PAD: u8 = 12;
/// ribs, six pairs of them: the near length of each (left, right, left, right), and the far one
const RIB: u8 = 20;
const FAR: u8 = 40;
const BLADE: u8 = 56;
const RING: u8 = 68;
/// the arm with the hand: what it climbs the column on, the cog of that, the arm, and four fingers and a thumb of two joints each
const SLED: u8 = 72;
const COG: u8 = 73;
const ARM: [u8; 3] = [74, 75, 76];
const FINGER: u8 = 80;
const CLOTH: u8 = 92;
const PEG: u8 = 93;
/// and the one with the callipers
const SLED2: u8 = 95;
const COG2: u8 = 96;
const ARM2: [u8; 3] = [97, 98, 99];
const JAW: [u8; 2] = [100, 101];
/// what it looks with, and listens with, and taps with
const NECK: [u8; 3] = [105, 106, 107];
const LID: [u8; 2] = [108, 109];
const KNOCK: u8 = 110;
const LEVER: u8 = 112;
const TAG: u8 = 113;

/// The top of what they stand on, and how wide the hole is under it.
const PLATE: f32 = 3.9;
const HOLE: f32 = 24.6;
const BLADES: usize = 12;
/// The end of the neck of whoever is in the cage, as it is drawn; and where the telescope comes out that it hangs on.
const HUNG: Vec3 = Vec3::new(0.0, 56.0, 0.0);
const MAST: [f32; 2] = [101.0, 14.5];
const PORT: Vec3 = Vec3::new(0.0, 52.0, -50.0);
const BELOW: f32 = -60.0;
/// A rib from above: where it is hinged, where it bends, and where it ends, as it lies round somebody of the usual size.
const HINGE: Vec2 = Vec2::new(3.4, 12.0);
const BEND: Vec2 = Vec2::new(10.1, 1.45);
const TIP: Vec2 = Vec2::new(2.0, -6.0);
const PAIRS: usize = 6;
fn pair(i: usize) -> f32 {
    -8.6 - 4.5 * i as f32
}
/// The dial; and where the two arms begin, how they are bent as they are drawn, and where the neck does.
const DIAL: [f32; 3] = [0.0, 117.0, -9.0];
const ARMS: [[f32; 3]; 3] = [[-37.5, 62.0, 0.0], [-42.5, 35.0, -12.0], [-26.5, 23.0, -34.0]];
const ARMS2: [[f32; 3]; 3] = [[37.5, 62.0, 0.0], [42.0, 37.0, -11.5], [28.0, 27.0, -33.0]];
const NECKS: [[f32; 3]; 3] = [[0.0, 98.0, -14.0], [0.0, 77.0, -34.5], [0.0, 49.5, -24.0]];
/// The slot the numbers come out of, and the hook the cloth hangs on.
const SLOT: Vec3 = Vec3::new(36.0, 41.0, -8.0);
const HOOK: Vec3 = Vec3::new(-41.0, 27.0, -1.0);

/// What it is made of on the side that is meant to be seen.
#[derive(Clone, Copy)]
struct Fine {
    white: &'static str,
    tint: Rgb,
    /// round things of brass, and flat ones
    gold: Rgb,
    face: Rgb,
    ink: Rgb,
    lamp: Rgb,
    pad: Rgb,
}
impl Fine {
    fn of(s: &Look) -> Fine {
        let kuro = s.culture == 3;
        let (white, tint) = match (s.tier, kuro) {
            (0, _) => ("crackle", hx(0xB4A688)),
            (1, false) => ("crackle", hx(0xDCD4C0)),
            (_, false) => ("ceramic", hx(0xF6F2E8)),
            (1, true) => ("cladding_black", hx(0xD8D8E4)),
            // (black china, and that is dearer than white)
            (_, true) => ("ceramic", hx(0x3C3A48)),
        };
        let gold = match s.tier { 0 => hx(0x9A7A50), 1 => hx(0xC09A58), 2 => hx(0xE0B25C), _ => hx(0xF6C860) };
        let (face, ink) = if kuro { (hx(0x1C3038), hx(0xA8F4FF)) } else { (hx(0xA89E84), hx(0x181410)) };
        Fine { white, tint, gold, face, ink, lamp: if kuro { hx(0xB8F0FF) } else { hx(0xFFE6B4) }, pad: if kuro { hx(0x5A2A6A) } else { hx(0x7A2430) } }
    }
}

/// From one point to another on something flat that looks to the front, about `o` and turned so many degrees on, as one reads a clock: to the
/// right of whoever reads it, and outwards.
#[allow(clippy::too_many_arguments)]
fn stroke(m: &mut M, o: [f32; 3], deg: f32, a: [f32; 2], b: [f32; 2], w: f32, t: &str, c: Rgb) {
    let (s, k) = deg.to_radians().sin_cos();
    let d = (Vec2::from(b) - Vec2::from(a)).normalize_or(Vec2::Y) * w * 0.5;
    let at = |x: f32, y: f32| [o[0] - k * x - s * y, o[1] - s * x + k * y, o[2]];
    m.decal([at(b[0] - d.y, b[1] + d.x), at(a[0] - d.y, a[1] + d.x), at(a[0] + d.y, a[1] - d.x), at(b[0] + d.y, b[1] - d.x)], t, c);
}
/// A number as they are on the clocks of stations, its foot to the middle.
fn figure(m: &mut M, o: [f32; 3], deg: f32, r: f32, big: f32, what: &str, c: Rgb) {
    let wide = |q: char| if q == 'I' { 0.62 } else { 1.25 };
    let mut x = -what.chars().map(wide).sum::<f32>() * 0.5;
    for q in what.chars() {
        let w = wide(q);
        let (l, mid, h) = ((x + 0.12) * big, (x + w * 0.5) * big, big);
        let e = (x + w - 0.12) * big;
        match q {
            'I' => stroke(m, o, deg, [mid, r - h], [mid, r + h], big * 0.30, "plaster_white", c),
            'V' => { stroke(m, o, deg, [mid, r - h], [l, r + h], big * 0.32, "plaster_white", c); stroke(m, [o[0], o[1], o[2] - 0.04], deg, [mid, r - h], [e, r + h], big * 0.18, "plaster_white", c) }
            _ => { stroke(m, o, deg, [e, r - h], [l, r + h], big * 0.32, "plaster_white", c); stroke(m, [o[0], o[1], o[2] - 0.04], deg, [l, r - h], [e, r + h], big * 0.18, "plaster_white", c) }
        }
        x += w;
    }
}
/// A flat piece with four corners, as one sees them from above, x and z: so thick, its top at `y`.
fn leaf(m: &mut M, at: [Vec2; 4], y: f32, thick: f32, t: &str, c: Rgb) {
    let p = |i: usize, d: f32| Vec3::new(at[i % 4].x, y - d, at[i % 4].y);
    let mid = (0..4).map(|i| p(i, thick * 0.5)).sum::<Vec3>() * 0.25;
    let mut v = vec![[p(0, 0.0), p(1, 0.0), p(2, 0.0), p(3, 0.0)], [p(3, thick), p(2, thick), p(1, thick), p(0, thick)]];
    v.extend((0..4).map(|i| [p(i, 0.0), p(i, thick), p(i + 1, thick), p(i + 1, 0.0)]));
    let half = (0..4).map(|i| (p(i, 0.0) - mid).abs()).fold(Vec3::splat(thick * 0.5), Vec3::max);
    m.faces(mid, half, Quat::IDENTITY, t, c, v.into_iter().map(|q| {
        let n = (q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2]);
        (if n.dot((q[0] + q[1] + q[2] + q[3]) * 0.25 - mid) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }, 0.0)
    }));
}
/// So far out from the middle, at so many degrees, from above.
fn round_at(r: f32, deg: f32) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec2::new(s * r, c * r)
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let n = Fine::of(s);
    let on = f > 0.5;
    let up = [0.0, 1.0, 0.0];
    let brass = |m: &mut M, pts: &[[f32; 3]], r: &[f32], sides: usize| m.horn(pts, r, sides, "brushed", n.gold);

    // ---- what they step up on to: a round of enamel with a rim of brass, and a ring with teeth under that
    m.lathe([0.0; 3], up, &[[41.4, 0.0], [41.4, 1.3], [38.4, 1.5], [38.4, 2.9], [39.6, 3.1]], 30, k.joint, W);
    m.lathe([0.0; 3], up, &[[39.6, 3.0], [40.4, 3.4], [40.0, 4.1], [38.0, 4.3]], 30, "brushed", n.gold);
    m.lathe([0.0; 3], up, &[[38.0, 4.3], [27.0, 4.3]], 30, n.white, n.tint);
    m.lathe([0.0; 3], up, &[[34.6, 4.33], [33.6, 4.33]], 30, "brushed", n.gold);
    m.lathe([0.0; 3], up, &[[27.0, 4.3], [HOLE, 4.45], [HOLE, 3.95]], 30, "brushed", n.gold);
    m.joint(RING, [0.0, 2.2, 0.0], |m| for i in 0..30 {
        let (a, w) = (i as f32 * 12.0, 3.1);
        leaf(m, [round_at(37.6, a - w), round_at(41.2, a - w * 0.62), round_at(41.2, a + w * 0.62), round_at(37.6, a + w)], 2.8, 1.2, "brushed", n.gold);
    });
    // where to stand, for whoever cannot be told: two soles of brass, let into the enamel, and worn
    for q in LR {
        m.t(q * 3.4, 4.28, -31.5, 3.0, 0.10, 5.6, "brushed", n.gold);
        m.t(q * 3.5, 4.28, -36.0, 2.4, 0.10, 2.2, "brushed", n.gold);
    }
    // ---- and what is under it. For as far as anybody could look down there it is tiled
    m.lathe([0.0; 3], up, &[[HOLE, 2.9], [HOLE, -8.0]], 24, if k.kuro { "cladding_black" } else { "tile_white" }, n.tint.scale(0.9));
    m.lathe([0.0; 3], up, &[[HOLE, -8.0], [27.4, -9.2], [27.4, -34.0]], 24, "bio_rib", hx(0xA89890));
    for y in [-13.0f32, -21.0, -29.0] {
        m.lathe([0.0, y, 0.0], up, &[[27.6, 2.2], [24.4, 1.0], [24.0, -0.8], [27.6, -2.6]], 18, k.bone, k.tint.scale(0.72));
    }
    for i in 0..6 {
        let p = round_at(HOLE - 0.1, 30.0 + 60.0 * i as f32);
        if on { m.glow(p.x, -6.6, p.y, 2.2, 1.3, 2.2, "lamp_warm", hx(0xFF9048)) } else { m.b(p.x, -6.6, p.y, 2.2, 1.3, 2.2, "glass_dark") }
    }
    // the lid of that: twelve blades, each on a pin of its own
    for i in 0..BLADES {
        let a = i as f32 * 30.0;
        let pin = round_at(25.9, a);
        m.joint(BLADE + i as u8, [pin.x, 3.4, pin.y], |m| {
            let y = PLATE - 0.16 * (i % 2) as f32;
            let end = round_at(0.5, a + 195.0);
            leaf(m, [pin, round_at(26.4, a + 16.0), round_at(25.7, a + 32.4), end], y, 0.7, n.white, n.tint.scale(if i % 2 == 0 { 1.0 } else { 0.93 }));
            // (a line of brass down one edge of each: shut, they make a star)
            let (e, side) = (pin * 0.95, round_at(0.55, a + 90.0));
            leaf(m, [e, e + side, end + side * 0.5, end], y + 0.05, 0.2, "brushed", n.gold);
        });
    }

    // ---- two columns: a thigh bone each, stood on end. In front they have been given a coat of enamel, and behind nobody has troubled
    for q in LR {
        let line = [[q * 41.0, 2.0, 18.0], [q * 41.4, 14.0, 19.0], [q * 41.0, 44.0, 20.0], [q * 40.0, 64.0, 19.5], [q * 37.6, 88.0, 17.0], [q * 31.0, 105.0, 9.0], [q * 19.0, 114.0, -3.0]];
        let thick = [6.2, 4.4, 3.4, 4.5, 3.8, 3.4, 3.0];
        m.horn(&line, &thick, 8, k.bone, k.tint.scale(0.8));
        let front: Vec<[f32; 3]> = line.iter().map(|p| [p[0], p[1] + 0.5, p[2] - 1.9]).collect();
        m.horn(&front[0..4], &[6.0, 4.3, 3.3, 4.2], 8, n.white, n.tint);
        m.horn(&front[3..], &[4.2, 3.6, 3.2, 2.9], 8, n.white, n.tint);
        for (p, r) in [(1, 4.9), (3, 5.0), (4, 4.3), (5, 3.9)] {
            let (a, d) = (Vec3::from(line[p]) - Vec3::Z * 1.2, (Vec3::from(line[(p + 1).min(6)]) - Vec3::from(line[p - 1])).normalize());
            brass(m, &[(a - d * 0.9).into(), (a + d * 0.9).into()], &[r], 8);
        }
        // the knee of it
        for d in LR {
            m.horn(&[[q * 40.0 + d * 1.2, 66.6, 17.2], [q * 40.0 + d * 3.3, 63.4, 16.4], [q * 40.0 + d * 1.9, 59.6, 17.0]], &[2.6, 3.0, 2.2], 7, n.white, n.tint);
        }
        // the foot of it
        m.lathe([q * 41.0, 0.0, 17.0], up, &[[6.9, 0.0], [6.9, 2.4], [6.0, 3.4], [4.6, 5.8]], 10, n.white, n.tint);
        m.lathe([q * 41.0, 0.0, 17.0], up, &[[7.0, 1.9], [7.3, 2.4], [6.9, 2.9]], 10, "brushed", n.gold);
        // behind: sinew, and what feeds it
        m.gut(&[[q * 38.0, 3.0, 23.0], [q * 36.0, 28.0, 27.0], [q * 40.0, 58.0, 27.0], [q * 34.0, 86.0, 25.0], [q * 20.0, 101.0, 22.0]], 1.7, k.hose, RUB);
        m.gut(&[[q * 44.0, 3.0, 23.0], [q * 45.0, 34.0, 25.0], [q * 43.0, 70.0, 24.0], [q * 37.0, 95.0, 19.0]], 1.2, "bio_sinew", hx(0xB8988C));
        // what the arm climbs: a rail with teeth on it, held off the column by brackets
        let x = q * 37.5;
        m.b(x, 12.0, 7.4, 2.6, 82.0, 1.6, "brushed");
        for y in 0..20 {
            m.t(x + q * 1.9, 14.0 + y as f32 * 4.0, 7.4, 1.6, 1.9, 1.2, "brushed", n.gold);
        }
        for y in [18.0f32, 50.0, 84.0] {
            brass(m, &[[x, y, 7.6], [x + q * 1.5, y, 16.0]], &[1.1, 1.7], 6);
        }
        // a globe of milk glass on a stalk, for the good light
        let [gx, gy, gz] = [q * 43.0, 93.0, 3.0];
        brass(m, &[[q * 39.0, 80.0, 14.0], [q * 43.4, 82.0, 8.0], [gx, 87.0, gz], [gx, 89.2, gz]], &[1.0, 0.8, 0.8, 1.9], 6);
        m.glow = on;
        m.lathe([gx, gy, gz], up, &[[1.6, -4.0], [3.6, -2.4], [4.2, 0.0], [3.6, 2.4], [1.6, 4.0], [0.0, 4.4]], 10, if on { "plaster_white" } else { "glass_frost" }, if on { n.lamp.scale(0.62) } else { hx(0xB8B4A8) });
        m.glow = false;
    }
    // ---- over the top, from the one to the other: what the telescope hangs in
    m.horn(&[[-37.0, 92.0, 17.0], [-24.0, 100.0, 17.5], [-8.0, 103.5, 16.5], [8.0, 103.5, 16.5], [24.0, 100.0, 17.5], [37.0, 92.0, 17.0]], &[3.2, 2.8, 3.8, 3.8, 2.8, 3.2], 8, k.bone, k.tint.scale(0.86));
    m.lathe([0.0, MAST[0], MAST[1]], up, &[[4.0, -1.6], [6.4, -0.8], [6.4, 2.0], [5.0, 3.4]], 12, "brushed", n.gold);
    brass(m, &[[0.0, MAST[0], MAST[1]], [0.0, 138.0, MAST[1]]], &[4.5], 10);
    for y in [112.0f32, 124.0, 136.0] {
        brass(m, &[[0.0, y, MAST[1]], [0.0, y + 1.6, MAST[1]]], &[5.2], 10);
    }
    brass(m, &[[0.0, 136.0, MAST[1]], [0.0, 139.6, MAST[1]], [0.0, 141.4, MAST[1]]], &[3.6, 2.4, 0.8], 8);
    for (i, id) in TUBE.into_iter().enumerate() {
        let (r, y) = (3.9 - 0.62 * i as f32, MAST[0] - 10.0 * (i + 1) as f32);
        m.joint(id, [0.0, y, MAST[1]], |m| {
            brass(m, &[[0.0, y, MAST[1]], [0.0, y + 40.5, MAST[1]]], &[r], 8);
            brass(m, &[[0.0, y - 0.5, MAST[1]], [0.0, y + 1.0, MAST[1]]], &[r + 0.55], 8);
        });
    }

    // ---- the dial. The hundredweights stand round it like the hours
    {
        let [x, y, z] = DIAL;
        let out = [0.0, 0.0, -1.0];
        m.lathe(DIAL, out, &[[0.1, -5.0], [14.0, -4.6], [20.4, -1.0], [20.9, 0.0]], 24, k.plate, k.coat);
        m.lathe(DIAL, out, &[[20.9, 0.0], [20.9, 2.6], [19.8, 4.2], [18.2, 4.4], [17.6, 3.2]], 24, "brushed", n.gold);
        m.glow = on;
        m.lathe(DIAL, out, &[[17.6, 3.1], [0.0, 3.1]], 24, "plaster_white", if on { n.face } else { n.face.scale(0.8) });
        m.glow = false;
        let o = [x, y, z - 3.16];
        for i in 0..=50 {
            let (a, long) = (-135.0 + 5.4 * i as f32, i % 5 == 0);
            stroke(m, o, a, [0.0, if long { 14.6 } else { 15.6 }], [0.0, 16.9], if long { 0.62 } else { 0.3 }, "plaster_white", if i > 40 { hx(0x9A2A1E) } else { n.ink });
        }
        for (i, w) in ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"].into_iter().enumerate() {
            figure(m, o, -135.0 + 27.0 * (i + 1) as f32, 12.2, 1.75, w, n.ink);
        }
        // whoever made it has put a name there. It has been rubbed out
        m.decal([[4.2, y - 7.4, z - 3.2], [4.2, y - 10.0, z - 3.2], [-4.2, y - 10.0, z - 3.2], [-4.2, y - 7.4, z - 3.2]], "engraved", n.gold);
        m.joint(NEEDLE, [x, y, z - 4.0], |m| {
            m.taper([x, y - 5.2, z - 4.0], [x, y + 9.0, z - 4.0], [0.9, 0.4], [1.5, 0.4], 0.0, "steel_dark", hx(0x30303C));
            m.taper([x, y + 9.0, z - 4.0], [x, y + 16.2, z - 4.0], [1.5, 0.4], [0.25, 0.3], 0.0, "steel_dark", hx(0x30303C));
            m.horn(&[[x, y - 5.0, z - 3.7], [x, y - 5.0, z - 4.4]], &[1.9], 8, "steel_dark", hx(0x30303C));
            brass(m, &[[x, y, z - 3.2], [x, y, z - 5.0]], &[1.7, 1.2], 8);
        });
        // a crest on it: a pelvis, if one has seen one, and a shell if one has not
        for q in LR {
            m.horn(&[[q * 1.0, y + 21.0, z + 2.0], [q * 6.0, y + 23.6, z + 1.0], [q * 11.0, y + 21.4, z + 0.6], [q * 14.6, y + 15.8, z + 0.6]], &[1.6, 1.7, 1.4, 0.7], 6, n.white, n.tint);
        }
    }
    // ---- and the small one, on a bracket: what they are worth
    {
        let o = [-32.0, 107.0, -6.0];
        brass(m, &[[-33.0, 98.0, 11.0], [-37.0, 99.0, 3.0], [-34.0, 98.5, -3.0], [-32.0, 100.5, -4.0]], &[1.1, 0.9, 0.8, 0.8], 6);
        m.lathe(o, [0.0, 0.0, -1.0], &[[0.1, -3.0], [7.4, -2.4], [8.4, 0.0], [8.4, 1.4], [7.6, 2.2], [7.0, 1.5]], 14, "brushed", n.gold);
        m.glow = on;
        m.lathe(o, [0.0, 0.0, -1.0], &[[7.0, 1.4], [0.0, 1.4]], 14, "plaster_white", n.face);
        m.glow = false;
        let d = [o[0], o[1], o[2] - 1.46];
        for i in 0..=16 {
            stroke(m, d, -120.0 + 15.0 * i as f32, [0.0, if i % 4 == 0 { 5.1 } else { 5.8 }], [0.0, 6.6], if i % 4 == 0 { 0.4 } else { 0.24 }, "plaster_white", if i < 5 { hx(0x9A2A1E) } else { n.ink });
        }
        m.decal([[o[0] + 1.9, o[1] - 2.0, d[2]], [o[0] + 1.9, o[1] - 5.0, d[2]], [o[0] - 1.9, o[1] - 5.0, d[2]], [o[0] - 1.9, o[1] - 2.0, d[2]]], "gilt", W);
        m.joint(WORTH, [o[0], o[1], o[2] - 2.0], |m| {
            m.taper([o[0], o[1] - 1.8, o[2] - 2.0], [o[0], o[1] + 5.9, o[2] - 2.0], [0.8, 0.3], [0.2, 0.3], 0.0, "plaster_white", hx(0x9A2A1E));
            brass(m, &[[o[0], o[1], o[2] - 1.4], [o[0], o[1], o[2] - 2.6]], &[0.8], 6);
        });
    }
    // ---- the beam of the scales, behind the dial. It is that which weighs: a stone at one end, and a poise that finds its place on the other
    m.joint(BEAM, [0.0, 109.0, 21.0], |m| {
        m.taper([-1.0, 109.0, 21.0], [-44.0, 107.6, 21.0], [2.2, 4.4], [1.6, 2.2], 90.0, "brushed", n.gold);
        m.taper([1.0, 109.0, 21.0], [45.0, 107.6, 21.0], [2.2, 4.4], [1.6, 2.2], 90.0, "brushed", n.gold);
        for i in 0..11 {
            m.b(14.0 + 2.8 * i as f32, 109.4 - i as f32 * 0.1, 21.0, 0.5, 1.2, 2.5, "steel_dark");
        }
        m.joint(POISE, [18.0, 108.6, 21.0], |m| {
            brass(m, &[[16.4, 108.6, 21.0], [19.6, 108.6, 21.0]], &[2.9], 8);
            m.horn(&[[18.0, 106.4, 21.0], [18.0, 104.6, 21.0], [18.0, 101.6, 21.0], [18.0, 100.4, 21.0]], &[0.6, 2.4, 2.9, 1.2], 8, "brushed", n.gold);
        });
        m.joint(BOB, [-42.0, 107.4, 21.0], |m| {
            m.chain([-42.0, 107.6, 21.0], [-42.0, 92.0, 21.0], 2.0, OILED);
            for i in 0..4 {
                m.round([-42.0, 92.4 - 2.6 * i as f32, 21.0], [-42.0, 90.2 - 2.6 * i as f32, 21.0], 4.6 + 0.3 * i as f32, 4.8 + 0.3 * i as f32, 10, "cast_iron", W);
            }
        });
    });
    m.horn(&[[0.0, 103.0, 20.0], [0.0, 107.4, 21.0]], &[3.0, 1.4], 6, k.joint, W);
    brass(m, &[[0.0, 109.0, 18.0], [0.0, 109.0, 24.0]], &[1.5], 8);

    // ---- behind: a case without a front, black, and a pendulum in it. One is not supposed to come round here
    m.taper([0.0, 0.0, 33.0], [0.0, 17.0, 33.5], [20.0, 13.0], [10.0, 9.0], 0.0, k.plate, k.coat);
    for q in LR {
        m.horn(&[[q * 3.0, 15.0, 33.0], [q * 10.0, 21.0, 33.0], [q * 18.0, 19.0, 31.0], [q * 21.5, 11.0, 29.5], [q * 17.0, 2.0, 31.0]], &[3.0, 3.4, 2.8, 2.6, 3.4], 7, k.bone, k.tint.scale(0.86));
        m.horn(&[[q * 18.0, 18.0, 31.0], [q * 10.0, 13.0, 27.0], [q * 3.0, 11.0, 28.0]], &[2.0, 1.4, 1.8], 6, k.bone, k.tint.scale(0.8));
    }
    m.spine([0.0, 14.0, 33.0], [0.0, 100.0, 26.0], 11, 6.0, [0.0, 0.0, 1.0], 2.0, k.bone, k.tint.scale(0.86));
    for (i, y) in [34.0f32, 47.0, 60.0, 73.0].into_iter().enumerate() {
        m.rib([0.0, y, 35.0 - i as f32 * 1.4], 16.0 + 2.0 * (i as f32 * 1.1).sin(), 12.0, 7.0, 1.5, 100.0, k.bone, k.tint.scale(0.8));
    }
    for q in LR {
        m.gut(&[[q * 9.0, 16.0, 35.0], [q * 13.0, 40.0, 38.5], [q * 7.0, 64.0, 36.0], [q * 9.0, 92.0, 27.0], [q * 4.0, 102.0, 20.0]], 1.8, "bio_conduit", W);
        m.horn(&[[q * 17.0, 3.0, 31.0], [q * 30.0, 2.6, 26.0], [q * 40.0, 4.0, 20.0]], &[2.6, 2.0, 2.4], 6, k.bone, k.tint.scale(0.8));
    }
    m.joint(PENDULUM, [0.0, 92.0, 24.0], |m| {
        brass(m, &[[0.0, 92.0, 24.0], [0.0, 34.0, 24.0]], &[0.5], 5);
        m.lathe([0.0, 32.0, 24.0], [0.0, 0.0, -1.0], &[[0.1, -1.4], [5.4, -0.7], [6.2, 0.0], [5.4, 0.7], [0.0, 1.4]], 12, "brushed", n.gold);
        brass(m, &[[0.0, 24.5, 24.0], [0.0, 27.0, 24.0]], &[0.6, 1.0], 6);
    });
    brass(m, &[[0.0, 92.0, 22.0], [0.0, 92.0, 30.0]], &[1.3], 6);

    cage(m, &k, &n);
    arms(m, &k, &n, on);
    clerk(m, &k, &n, on, s);
}

/// What closes round them: a backbone of its own, a cushion, and six pairs of ribs of two lengths each.
fn cage(m: &mut M, k: &Skin, n: &Fine) {
    m.joint(CAGE, HUNG.into(), |m| {
        let (y, z) = (HUNG.y, MAST[1]);
        m.horn(&[[0.0, y + 6.0, z], [0.0, y + 2.0, z]], &[2.0, 2.8], 8, "brushed", n.gold);
        m.spine([0.0, y + 4.0, z + 0.4], [0.0, y - 37.0, z + 0.4], 9, 3.7, [0.0, 0.0, 1.0], 0.6, k.bone, k.tint.scale(0.86));
        m.horn(&[[0.0, y + 3.0, z - 1.2], [0.0, y - 10.0, z - 1.4], [0.0, y - 35.0, z - 1.2], [0.0, y - 38.0, z - 0.6]], &[1.6, 2.2, 2.0, 0.8], 6, n.white, n.tint);
        for i in 0..PAIRS {
            let y = y + pair(i);
            m.horn(&[[-3.9, y, HINGE.y], [3.9, y, HINGE.y]], &[1.15], 6, "brushed", n.gold);
        }
        // the cushion comes forward until there is somebody against it
        m.joint(PAD, [0.0, y - 16.0, 8.0], |m| {
            for y in [y - 9.0, y - 24.0] {
                m.horn(&[[0.0, y, 8.0], [0.0, y, 15.0]], &[0.8], 6, "brushed", n.gold);
            }
            m.taper([0.0, y - 30.0, 7.4], [0.0, y - 3.4, 7.4], [6.0, 1.6], [7.0, 1.6], 0.0, k.plate, k.coat);
            for i in 0..6 {
                let y = y - 28.6 + 4.4 * i as f32;
                m.taper([0.0, y, 6.2], [0.0, y + 4.1, 6.2], [5.5, 1.5], [5.6, 1.5], 0.0, "leather", n.pad);
                for q in LR {
                    m.b(q * 1.4, y + 3.8, 5.42, 0.6, 0.6, 0.3, "brass");
                }
            }
        });
        for i in 0..PAIRS {
            for (o, q) in LR.into_iter().enumerate() {
                let y = y + pair(i);
                let at = |x: f32, d: f32, z: f32| [q * x, y - d, z];
                let id = 2 * i as u8 + o as u8;
                m.joint(RIB + id, at(HINGE.x, 0.0, HINGE.y), |m| {
                    m.horn(&[at(HINGE.x, 0.0, HINGE.y), at(6.9, 0.1, 10.4), at(9.9, 0.5, 6.4), at(BEND.x, 1.0, BEND.y)], &[1.2, 1.5, 1.3, 1.1], 6, n.white, n.tint);
                    m.horn(&[at(4.4, -0.7, 11.0), at(8.4, -0.4, 7.6), at(9.4, 0.4, 2.4)], &[0.34], 4, "bio_sinew", hx(0xC0A098));
                    m.joint(FAR + id, at(BEND.x, 1.0, BEND.y), |m| {
                        m.horn(&[at(BEND.x, -0.7, BEND.y), at(BEND.x, 2.7, BEND.y)], &[1.35, 1.2], 6, "brushed", n.gold);
                        m.horn(&[at(BEND.x, 1.0, BEND.y), at(9.8, 1.3, -1.8), at(7.4, 1.8, -5.0), at(4.4, 2.1, -6.2), at(TIP.x, 2.2, TIP.y)], &[1.0, 1.1, 0.95, 0.75, 0.5], 6, n.white, n.tint);
                        m.horn(&[at(TIP.x + 0.9, 2.2, TIP.y), at(TIP.x - 0.5, 2.2, TIP.y + 0.1)], &[0.85, 0.5], 6, "brushed", n.gold);
                        // (what goes under the arms has been covered, so that it does not mark them)
                        if i == 0 {
                            m.horn(&[at(9.7, 0.3, 0.2), at(9.1, 0.6, -2.4), at(7.2, 0.9, -4.6)], &[1.0, 1.1, 0.8], 5, "leather", n.pad);
                        }
                    });
                });
            }
        }
    });
}

/// The hand, the callipers, and what it looks with.
fn arms(m: &mut M, k: &Skin, n: &Fine, on: bool) {
    // a sleeve of black, a cuff, and the hand: it might be a footman
    let sleeve = Skin { bone: "cast_black", tint: hx(0xD0CCD0), plate: n.white, coat: n.tint, joint: "brass", ..*k };
    for (sled, cog, at) in [(SLED, COG, ARMS[0]), (SLED2, COG2, ARMS2[0])] {
        m.joint(sled, at, |m| {
            let [x, y, _] = at;
            let q = x.signum();
            m.t(x, y - 5.0, 6.4, 5.6, 10.0, 5.6, "steel_dark", W);
            m.taper([x, y - 6.0, 2.6], [x, y + 6.0, 2.6], [4.6, 2.0], [5.6, 2.0], 0.0, n.white, n.tint);
            m.bolts([x, y - 4.4, 1.5], [x, y + 4.4, 1.5], 2, 1.2, [0.0, 0.0, -1.0]);
            m.horn(&[[x, y, 3.0], [x, y, -1.0]], &[2.8, 2.2], 8, "steel_dark", W);
            let c = [x + q * 4.6, y, 7.4];
            m.joint(cog, c, |m| m.cog(c, [0.0, 0.0, 1.0], 2.6, 1.4, 8, "brushed", n.gold));
            m.horn(&[[c[0], y, 5.6], [c[0], y, 9.4]], &[0.8], 6, "steel_dark", W);
            m.b(x + q * 3.4, y - 0.8, 5.4, 3.0, 1.6, 0.8, "steel_dark");
        });
    }
    let c = ARMS[2];
    m.limbed(ARM, ARMS, 2.5, &sleeve, |m| {
        const G: f32 = LARGE;
        let at = |x: f32, y: f32, z: f32| [c[0] + x * G, c[1] - y * G, c[2] + z * G];
        let white = |m: &mut M, pts: &[[f32; 3]], r: &[f32]| m.horn(pts, &r.iter().map(|r| r * G).collect::<Vec<_>>(), 6, n.white, n.tint);
        m.horn(&[at(0.0, -2.0, 0.0), at(0.0, 0.7, 0.0)], &[1.7 * G, 2.0 * G], 8, "cloth", W);
        m.horn(&[at(0.0, 0.5, 0.0), at(0.0, 1.9, 0.0)], &[1.25 * G, 1.1 * G], 8, n.white, n.tint);
        m.b(c[0] + 1.75 * G, c[1] - 0.3, c[2], 0.9, 0.9, 1.0, "gold");
        // the back of it, the ball of the thumb; and where it has been mended
        let hand = |m: &mut M, a: [f32; 3], b: [f32; 3], wa: [f32; 2], wb: [f32; 2]| m.taper(a, b, wa.map(|w| w * G), wb.map(|w| w * G), 0.0, n.white, n.tint);
        hand(m, at(0.0, 1.5, 0.0), at(0.0, 3.4, 0.0), [2.2, 1.5], [3.6, 1.6]);
        hand(m, at(0.0, 3.4, 0.0), at(0.1, 5.7, 0.05), [3.6, 1.6], [4.2, 1.2]);
        hand(m, at(1.1, 1.9, -0.3), at(1.6, 4.3, -0.7), [1.4, 1.3], [1.6, 1.1]);
        for (a, b) in [((-1.0, 1.7), (0.2, 3.1)), ((0.2, 3.1), (-0.5, 4.4)), ((-0.5, 4.4), (0.8, 5.6)), ((0.2, 3.1), (1.7, 3.7))] {
            m.horn(&[at(a.0, a.1, 0.80), at(b.0, b.1, 0.78)], &[0.2], 4, "gold", W);
        }
        for i in 0..4usize {
            let x = -1.59 + 1.06 * i as f32;
            let (l1, l2) = ([2.5, 3.0, 2.8, 2.2][i], [2.3, 2.8, 2.6, 2.1][i]);
            let id = FINGER + 2 * i as u8;
            let y = 5.5 - 0.35 * (i as f32 - 1.4).abs();
            m.joint(id, at(x, y, 0.0), |m| {
                white(m, &[at(x, y - 0.3, 0.0), at(x, y + l1 * 0.5, 0.05), at(x, y + l1, 0.0)], &[0.58, 0.45, 0.50]);
                m.joint(id + 1, at(x, y + l1, 0.0), |m| {
                    let tip = [at(x, y + l1 - 0.2, 0.0), at(x, y + l1 + l2 * 0.6, -0.05), at(x, y + l1 + l2, -0.1)];
                    // (one of them could not be found again, and is gold)
                    if i == 1 { m.horn(&tip, &[0.52 * G, 0.40 * G, 0.18 * G], 6, "brushed", n.gold) } else { white(m, &tip, &[0.50, 0.39, 0.17]) }
                });
            });
        }
        let id = FINGER + 8;
        m.joint(id, at(1.8, 3.6, -0.6), |m| {
            white(m, &[at(1.6, 3.4, -0.5), at(2.7, 5.1, -1.0)], &[0.72, 0.54]);
            m.joint(id + 1, at(2.7, 5.1, -1.0), |m| white(m, &[at(2.65, 5.0, -1.0), at(3.1, 6.5, -1.3), at(3.1, 7.5, -1.5)], &[0.54, 0.45, 0.2]));
        });
        // a cloth, when it has one
        m.joint(CLOTH, at(0.0, 5.0, -1.3), |m| {
            m.taper(at(0.0, 1.6, -1.4), at(0.0, 9.0, -1.4), [7.4, 1.5], [8.0, 1.1], 0.0, "cloth", hx(0xA8C2D4));
            m.taper(at(0.3, 2.4, -2.3), at(0.0, 8.2, -2.3), [6.4, 1.1], [6.8, 0.8], 0.0, "cloth", hx(0x8EACC2));
        });
    });
    m.limbed(ARM2, ARMS2, 2.2, &sleeve, |m| {
        let c = ARMS2[2];
        let at = |x: f32, y: f32, z: f32| [c[0] + x, c[1] - y, c[2] + z];
        m.horn(&[at(0.0, -0.4, 0.0), at(0.0, 2.2, 0.0)], &[1.3, 0.9], 8, "brushed", n.gold);
        m.horn(&[at(0.0, 2.6, 1.0), at(0.0, 2.6, -1.0)], &[1.7], 8, "brushed", n.gold);
        m.horn(&[at(0.0, 2.6, 1.4), at(0.0, 2.6, -1.4)], &[0.7], 6, "steel_dark", W);
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(JAW[i], at(0.0, 2.6, 0.0), |m| {
                let z = q * 0.24;
                m.horn(&[at(0.0, 2.6, z), at(q * 3.0, 4.6, z), at(q * 4.5, 7.4, z), at(q * 3.9, 10.6, z), at(q * 2.0, 13.0, z), at(q * 0.5, 13.9, z)], &[0.8, 0.75, 0.65, 0.55, 0.45, 0.2], 6, "brushed", W);
                m.horn(&[at(q * 3.0, 4.6, z), at(q * 1.0, 7.4, z)], &[0.26, 0.2], 4, "brushed", n.gold);
            });
        }
        // an arc with the inches on it
        for i in 0..7 {
            let (s, k) = (-42.0 + 14.0 * i as f32).to_radians().sin_cos();
            m.r(c[0] + s * 4.2, c[1] - 2.6 - k * 4.2, c[2], 1.1, 0.7, 0.3, [0.0, 0.0, 14.0 * i as f32 - 42.0], "brushed", if i % 2 == 0 { n.gold } else { hx(0x8A6A30) });
        }
    });

    // ---- a lily on a long neck, that is a lamp, a mirror and a lens; and at the side of it an ear
    let [a, b, c] = NECKS;
    m.joint(NECK[0], a, |m| {
        m.horn(&[[-2.4, a[1], a[2]], [2.4, a[1], a[2]]], &[2.0], 8, "brushed", n.gold);
        m.horn(&[[0.0, a[1] - 0.4, a[2]], [0.0, a[1] + 5.0, a[2] + 4.0]], &[1.6, 2.4], 6, "brushed", n.gold);
        m.spine(a, b, 8, 2.0, [0.0, 0.6, -1.0], 2.0, n.white, n.tint);
        m.joint(NECK[1], b, |m| {
            m.horn(&[[-1.9, b[1], b[2]], [1.9, b[1], b[2]]], &[1.5], 8, "brushed", n.gold);
            m.spine(b, c, 8, 1.6, [0.0, 0.0, -1.0], 1.4, n.white, n.tint);
            m.joint(NECK[2], c, |m| {
                let [x, y, z] = c;
                let ax = [0.0, 0.0, 1.0];
                m.horn(&[[x, y + 1.2, z - 1.0], [x, y, z - 2.4], [x, y, z + 1.0]], &[1.0, 2.0, 2.6], 8, "brushed", n.gold);
                // (six petals, and a throat)
                m.lathe([x, y, z], ax, &[[2.4, -1.4], [3.6, 0.6], [4.2, 2.8]], 10, n.white, n.tint);
                m.lathe([x, y, z], ax, &[[4.1, 2.8], [3.3, 1.2], [2.6, 0.6]], 10, "brushed", hx(0xC8C8D0));
                for i in 0..6 {
                    let (s, q) = (i as f32 * 60.0f32).to_radians().sin_cos();
                    // (every other one lies behind its neighbours; and the one on top is longer, like the peak of a cap)
                    let (long, low) = (if i == 0 { 1.5 } else { 1.0 }, if i % 2 == 0 { 0.0 } else { -0.35 });
                    let p = |r: f32, h: f32, w: f32| { let r = 4.0 + (r - 4.0) * long; [x + s * r + q * w, y + q * r - s * w, z + h + low] };
                    for side in LR {
                        let line = [(3.9, 2.7, 2.3, 2.7), (6.2, 5.0, 3.7, 4.4), (8.8, 6.6, 3.0, 5.9), (11.0, 5.9, 0.05, 5.8)];
                        for w in line.windows(2) {
                            m.film([p(w[1].0, w[1].1, 0.0), p(w[1].0, w[1].3, side * w[1].2), p(w[0].0, w[0].3, side * w[0].2), p(w[0].0, w[0].1, 0.0)], n.white, n.tint);
                        }
                    }
                }
                m.lathe([x, y, z], ax, &[[2.7, 0.5], [0.0, 0.5]], 10, "cast_black", W);
                m.horn(&[[x, y, z + 0.2], [x, y, z + 1.5]], &[3.0, 2.8], 10, "brushed", n.gold);
                m.decal([[x - 2.5, y + 2.5, z + 1.56], [x - 2.5, y - 2.5, z + 1.56], [x + 2.5, y - 2.5, z + 1.56], [x + 2.5, y + 2.5, z + 1.56]], "lens", W);
                for (i, q) in LR.into_iter().enumerate() {
                    m.joint(LID[i], [x, y + q * 3.0, z + 1.7], |m| m.taper([x, y + q * 3.4, z + 1.7], [x, y + q * 1.6, z + 1.95], [3.6, 0.3], [4.8, 0.3], 0.0, n.white, n.tint));
                }
                // three stamens, and they are lamps
                for i in 0..3 {
                    let (s, q) = (60.0 + i as f32 * 120.0f32).to_radians().sin_cos();
                    m.horn(&[[x + s * 2.9, y + q * 2.9, z + 0.9], [x + s * 3.3, y + q * 3.3, z + 4.4]], &[0.24], 4, "brushed", n.gold);
                    if on { m.glow(x + s * 3.3, y + q * 3.3 - 0.45, z + 4.8, 0.9, 0.9, 1.0, "lamp_white", n.lamp) } else { m.b(x + s * 3.3, y + q * 3.3 - 0.45, z + 4.8, 0.9, 0.9, 1.0, "glass_dark") }
                }
                // the ear, for what cannot be seen
                m.horn(&[[x + 2.2, y - 0.6, z - 0.6], [x + 4.6, y - 1.0, z - 1.0], [x + 6.8, y - 1.0, z - 1.0], [x + 8.6, y - 1.0, z - 1.0]], &[0.6, 0.7, 1.4, 3.0], 8, "brushed", n.gold);
                m.joint(KNOCK, [x - 1.6, y - 3.4, z + 0.2], |m| {
                    m.horn(&[[x - 1.6, y - 3.0, z + 0.2], [x - 1.6, y - 4.4, z + 4.2], [x - 1.6, y - 4.4, z + 6.6]], &[0.5, 0.3, 0.3], 5, "brushed", n.gold);
                    m.horn(&[[x - 1.6, y - 4.4, z + 6.0], [x - 1.6, y - 4.4, z + 7.8]], &[0.9, 0.8], 6, "leather", n.pad);
                });
            });
        });
    });
}

/// The rest of it: what strikes the numbers, and what somebody has put there who comes in every morning.
fn clerk(m: &mut M, k: &Skin, n: &Fine, on: bool, s: &Look) {
    let brass = |m: &mut M, pts: &[[f32; 3]], r: &[f32], sides: usize| m.horn(pts, r, sides, "brushed", n.gold);
    // a till, more or less: keys, a drum with the numbers on it, a lever, and a slot
    let [x, y, z] = SLOT.to_array();
    m.b(x, y - 13.0, z + 2.0, 11.0, 2.0, 11.0, "steel_dark");
    brass(m, &[[x + 2.0, y - 13.0, z + 4.0], [x + 3.0, y - 20.0, z + 14.0], [x + 4.0, y - 26.0, z + 24.0]], &[1.6, 1.2, 1.8], 6);
    m.taper([x, y - 11.0, z + 2.0], [x, y - 2.0, z + 3.0], [10.0, 9.6], [9.0, 6.0], 0.0, n.white, n.tint);
    m.taper([x, y - 2.4, z + 3.0], [x, y - 0.4, z + 2.6], [9.6, 6.8], [7.0, 4.2], 0.0, "brushed", n.gold);
    m.decal([[x + 3.8, y - 6.2, z - 2.6], [x + 4.2, y - 10.6, z - 2.96], [x - 4.2, y - 10.6, z - 2.96], [x - 3.8, y - 6.2, z - 2.6]], "keys", W);
    m.r(x, y - 4.0, z - 0.6, 6.6, 2.6, 0.6, [-6.0, 0.0, 0.0], "ledger_page", W);
    m.b(x, y - 0.5, z + 0.2, 4.6, 0.8, 1.2, "steel_dark");
    m.joint(LEVER, [x - 5.6, y - 7.0, z + 3.0], |m| {
        brass(m, &[[x - 4.6, y - 7.0, z + 3.0], [x - 6.4, y - 7.0, z + 3.0]], &[1.4], 8);
        brass(m, &[[x - 6.0, y - 7.0, z + 3.0], [x - 6.2, y - 1.0, z + 1.4], [x - 6.2, y + 1.6, z + 0.8]], &[0.6, 0.5, 0.5], 6);
        m.horn(&[[x - 6.2, y + 1.2, z + 0.9], [x - 6.2, y + 3.4, z + 0.4]], &[1.1, 0.9], 8, n.white, n.tint);
    });
    // a number. There is always one in the slot, for the next
    m.joint(TAG, [x, y, z], |m| {
        m.b(x, y - 1.0, z, 3.4, 4.6, 0.3, "paper");
        m.decal([[x + 1.7, y + 3.4, z - 0.2], [x + 1.7, y - 0.9, z - 0.2], [x - 1.7, y - 0.9, z - 0.2], [x - 1.7, y + 3.4, z - 0.2]], "bio_tag", W);
        m.horn(&[[x, y + 3.2, z], [x + 1.3, y + 4.4, z], [x + 0.6, y + 5.8, z], [x - 0.8, y + 5.4, z], [x - 0.9, y + 4.2, z], [x, y + 3.2, z]], &[0.13], 4, "copper", W);
    });
    // a roll of wire for them, and yesterday's
    brass(m, &[[x + 3.0, y - 11.6, z + 6.0], [x + 7.6, y - 11.6, z + 6.0]], &[0.5], 5);
    m.horn(&[[x + 5.8, y - 11.6, z + 6.0], [x + 8.4, y - 11.6, z + 6.0]], &[2.4], 9, "copper", OILED);

    // ---- the cloth on its peg
    let h = HOOK.to_array();
    brass(m, &[[h[0], h[1] + 5.6, 14.0], [h[0], h[1] + 5.2, h[2] + 2.0], [h[0], h[1] + 6.2, h[2]]], &[0.9, 0.6, 0.7], 6);
    m.joint(PEG, h, |m| {
        m.taper([h[0], h[1] - 5.0, h[2] + 0.8], [h[0], h[1] + 5.8, h[2] + 0.8], [5.2, 1.0], [3.4, 1.5], 0.0, "cloth", hx(0xA8C2D4));
        m.taper([h[0] + 0.7, h[1] - 2.4, h[2] - 0.4], [h[0] + 0.2, h[1] + 5.7, h[2] - 0.2], [4.2, 0.8], [2.8, 1.4], 0.0, "cloth", hx(0x8EACC2));
    });
    // ---- three lilies in a glass, fresh. Whoever does that has never been asked to
    let v = [-46.4, 50.0, 13.0];
    brass(m, &[[-41.0, v[1] - 1.5, 19.0], [v[0], v[1] - 0.6, v[2] + 1.0], [v[0], v[1] - 0.6, v[2] - 1.4]], &[0.9, 0.8, 1.7], 6);
        m.lathe([v[0], v[1], v[2]], [0.0, 1.0, 0.0], &[[0.1, -0.6], [1.7, -0.4], [2.1, 2.0], [1.5, 5.0], [2.0, 7.0], [1.4, 6.6], [0.0, 6.2]], 8, if k.kuro { "lacquer_black" } else { "ceramic" }, hx(0xB8D0D8));
    if s.tier > 0 {
        for (i, [dx, dy, dz]) in [[-1.6f32, 9.5, -2.4], [2.4, 12.5, -1.0], [0.4, 7.8, -4.4]].into_iter().enumerate() {
            let e = Vec3::new(v[0] + dx, v[1] + 5.0 + dy, v[2] + dz);
            let way = Vec3::new(dx * 0.3, 0.35 - 0.2 * i as f32, -1.0).normalize();
            m.horn(&[[v[0], v[1] + 6.0, v[2]], [v[0] + dx * 0.5, v[1] + 5.0 + dy * 0.7, v[2] + dz * 0.3], e.into()], &[0.26, 0.22, 0.3], 4, "plaster_green", hx(0x9AB080));
            m.lathe(e.into(), way.into(), &[[0.3, -0.4], [0.8, 0.9], [2.2, 2.6]], 6, "plaster_white", W);
            m.lathe(e.into(), way.into(), &[[2.1, 2.55], [0.6, 0.8], [0.0, 0.7]], 6, "plaster_cream", W);
            m.horn(&[(e + way * 0.8).into(), (e + way * 2.9).into()], &[0.24, 0.4], 4, "plaster_yellow", W);
        }
    } else {
        // (here it is only the water)
        m.horn(&[[v[0], v[1] + 6.0, v[2]], [v[0] - 1.6, v[1] + 11.0, v[2] - 1.0], [v[0] - 3.6, v[1] + 9.0, v[2] - 3.0]], &[0.24, 0.2, 0.3], 4, "plaster_green", hx(0x6A5A40));
    }
    // ---- and some hats. It is only polite to take off a hat. They have not been asked for since
    for (i, (y, z)) in [(73.0f32, 15.0f32), (60.0, 17.0), (47.0, 16.0)].into_iter().enumerate() {
        let way = Vec3::new(1.0, -0.12 + 0.1 * i as f32, -0.45).normalize();
        let (a, e) = (Vec3::new(41.0, y, z + 2.0), Vec3::new(45.0, y, z));
        brass(m, &[a.into(), (e + way).into()], &[0.8, 0.6], 5);
        match i {
            0 => {
                m.lathe(e.into(), way.into(), &[[0.1, 0.0], [5.0, 0.0], [5.4, 0.7], [3.4, 0.9], [3.3, 2.6], [2.4, 3.9], [0.0, 4.3]], 10, "cloth", hx(0x2A2628));
                m.lathe(e.into(), way.into(), &[[3.5, 0.9], [3.46, 1.9]], 10, "velvet", hx(0x5A5458));
            }
            1 => {
                m.lathe(e.into(), way.into(), &[[0.1, 0.0], [5.4, 0.1], [5.4, 0.5], [3.3, 0.6], [3.3, 2.4], [0.0, 2.5]], 10, "wicker", W);
                m.lathe(e.into(), way.into(), &[[3.42, 0.6], [3.42, 1.6]], 10, "cloth", hx(0x9A3040));
            }
            _ => {
                m.lathe(e.into(), way.into(), &[[0.1, 0.0], [3.2, 0.0], [3.4, 1.0], [3.0, 2.8], [1.4, 4.0], [0.0, 4.2]], 9, "knit", hx(0x4A6A5A));
                m.lathe(e.into(), way.into(), &[[3.5, 0.0], [3.7, 0.6], [3.5, 1.2]], 9, "knit", hx(0xC8B070));
            }
        }
    }
    // a small light to say that it is ready
    m.pilot([-37.5, 97.0, 5.2], 1.2, if k.kuro { n.lamp } else { hx(0x90E0A0) }, on);
}

/// What it does with whatever there is of somebody. `close` is how closely it looks, and `keep` is whether they go down with it.
fn weighing(load: &Cargo, r: &mut Rng, close: f32, keep: bool) -> Vec<Beat> {
    let l = load;
    if !matches!(l.sort, Sort::Body | Sort::Head | Sort::Limb) {
        return vec![];
    }
    let body = l.sort == Sort::Body;
    let who = l.soul && l.awake;
    // whoever is nobody has not to be asked, and is not waited for
    let quick: f32 = if l.soul { 1.0 } else { 0.56 };
    let sort = match l.sort { Sort::Head => 1, Sort::Limb => 2, _ => 0 };
    let mut v = vec![];
    if walks(l) {
        v.push(Beat::of(OFFER, r.below(4) as u8, r.range(3.2, 4.4)));
        v.push(Beat::of(LEAD, r.below(4) as u8, r.range(3.6, 4.6)));
    } else {
        v.push(Beat::of(FETCH, r.below(4) as u8, r.range(2.8, 3.4) * quick.max(0.7)));
    }
    v.push(Beat::of(CLOSE, r.below(4) as u8, r.range(3.0, 3.8) * quick.max(0.62)));
    v.push(Beat::of(LIFT, r.below(4) as u8, r.range(3.0, 3.8) * quick.max(0.62)));
    // ---- what there is to be measured: a skull, an arm, a leg; not always all of it, and in no order
    let mut what: Vec<u8> = if body { (0..6).filter(|i| match i { 0 => l.has(Seat::Head), 5 => true, i => l.has(Seat::LIMBS[*i as usize - 1]) }).collect() } else { vec![0] };
    let most = if !l.soul { 1 + r.below(2) } else { (2 + r.below(2) + (close * 2.4) as usize).min(what.len()) };
    let mut n = 0u8;
    let mut order = vec![];
    while order.len() < most.min(what.len()) {
        let w = what.remove(r.below(what.len()));
        // (one of the arms it holds out for them, and that takes longer. Whoever is nobody is measured as they hang)
        let long = if w == 1 && l.soul && body { 1.45 } else { 1.0 };
        order.push(Beat::of(MEASURE, w, r.range(1.9, 2.7) * quick * long));
        // (it has slipped, or it does not believe it)
        if r.chance(0.16 + 0.3 * close) {
            order.push(Beat::of(MEASURE, w, r.range(1.5, 2.0) * quick * long));
        }
    }
    if l.has(Seat::Head) && l.sort != Sort::Limb && (l.soul || r.chance(0.3)) {
        order.insert(r.below(order.len() + 1), Beat::of(EYES, r.below(2) as u8, r.range(3.0, 4.2) * quick));
        if close > 0.5 {
            order.insert(r.below(order.len() + 1), Beat::of(MOUTH, r.below(2) as u8, r.range(3.2, 4.2)));
        }
    }
    if body && l.soul && r.chance(0.72 + close) {
        order.insert(r.below(order.len() + 1), Beat::of(TAP, 1 + r.below(3) as u8, r.range(3.4, 4.6)));
    }
    if body && close > 0.5 {
        for a in [Seat::ArmL, Seat::ArmR].into_iter().filter(|a| l.has(*a)) {
            order.insert(r.below(order.len() + 1), Beat::of(PALM, a.i() as u8, r.range(2.6, 3.4)));
        }
    }
    if who && r.chance(0.35 + 0.4 * close) {
        order.insert(r.below(order.len() + 1), Beat::of(WAIT, r.below(3) as u8, r.range(1.6, 3.0)));
    }
    // (how often it has looked by then goes along with each of them: what they are worth goes by that)
    for b in &mut order {
        b.arg |= n.min(15) << 4;
        n += 1;
    }
    v.extend(order);
    v.push(Beat::of(PUNCH, n.min(15) << 4 | r.below(2) as u8, r.range(1.9, 2.4) * quick.max(0.7)).does(Does::Books).at(0.34));
    v.push(Beat::of(WIRE, n.min(15) << 4 | sort, r.range(2.8, 3.4) * quick.max(0.7)));
    if l.soul && l.sort != Sort::Limb && r.chance(0.8) {
        v.push(Beat::of(TIDY, n.min(15) << 4 | r.below(3) as u8, r.range(2.4, 3.4)));
    }
    if !keep {
        v.push(Beat::of(DOWN, sort, r.range(3.0, 3.6) * quick.max(0.7)));
        v.push(Beat::of(BACK, sort, r.range(3.8, 4.6) * quick.max(0.7)).does(Does::Gives(0, 0)).at(0.94));
        return v;
    }
    // (whose hand has been held is one thing, and what has only been let down is another)
    let sort = sort | if who { 4 } else { 0 };
    v.push(Beat::of(OPEN, sort, r.range(2.4, 3.2) * quick.max(0.62)));
    if who && r.chance(0.3 + 0.3 * close) {
        v.push(Beat::of(WAIT, 3, r.range(1.4, 2.4)));
    }
    v.push(Beat::of(LOWER, sort, r.range(5.0, 6.2) * quick.max(0.6)).does(Does::Gives(0, 1)).at(0.97));
    v.push(Beat::of(RISE, sort, r.range(4.2, 5.0) * quick.max(0.8)));
    // (what was nobody has left more behind)
    v.push(Beat::of(WIPE, if l.soul { r.below(2) as u8 } else { 2 }, r.range(4.4, 5.6)));
    v
}
fn take_in(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    weighing(load, r, 0.0, true)
}
fn only_weigh(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    weighing(load, r, 0.0, false)
}
fn look_over(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    weighing(load, r, 1.0, true)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        OFFER | WAIT => Touch::Waits,
        LEAD | FETCH => Touch::Taken,
        CLOSE | TIDY | DOWN => Touch::Held,
        LIFT | LOWER => Touch::Carried,
        MEASURE | TAP | PALM => Touch::Judged,
        EYES | MOUTH | OPEN => Touch::Looked,
        WIRE => Touch::Fitted(Seat::ArmR),
        BACK => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// Can they be led? They have legs, they are long enough to walk up a step, and they are at home.
fn walks(l: &Cargo) -> bool {
    l.sort == Sort::Body && l.soul && l.awake && l.has(Seat::LegL) && l.has(Seat::LegR) && l.long() > 33.0
}
/// Where the end of the neck is of whoever stands on the plate, or the middle of a limb over it, before anything is lifted; and where that is from the
/// place of a neck in the cage, for what has none is put lower down.
fn level(l: &Cargo) -> f32 {
    match l.sort { Sort::Body => (PLATE + l.long()).max(43.0), Sort::Head => 46.0, _ => 44.0 }
}
fn seat(sort: u8) -> f32 {
    match sort { 1 => -22.4, 2 => -19.0, _ => 0.0 }
}
fn sort(l: &Cargo) -> u8 {
    match l.sort { Sort::Head => 1, Sort::Limb => 2, _ => 0 }
}
/// And so much higher when the ribs have them.
const UP: f32 = 6.4;
/// The ground, for whoever comes up the step.
fn ground(z: f32) -> f32 {
    4.2 * ease(((z + 41.5) / 4.0).clamp(0.0, 1.0))
}
/// They are led in backwards, so many steps: where the end of the neck is, and where both ankles are. 0 before it .. 1 on the plate.
fn walk(l: &Cargo, k: f32) -> (Vec3, [Vec3; 2]) {
    const N: f32 = 6.0;
    let s = k.clamp(0.0, 1.0) * (N + 1.0);
    let at = |j: f32| PORT.z * (1.0 - (j / N).clamp(0.0, 1.0));
    let foot = |f: i32| {
        let n = s.floor();
        if (n as i32) % 2 == f {
            // (this one is in the air)
            let (a, b, t) = (at(n - 1.0), at(n + 1.0), s - n);
            let (z, far) = (a + (b - a) * ease(t), (b - a).abs());
            (z, ground(a).max(ground(b)) * hump(t).max(ease(t)) + ground(a) * (1.0 - ease(t)).min(1.0 - hump(t)) + hump(t) * 2.4 * (far / 8.0).min(1.0))
        } else { let z = at(n); (z, ground(z)) }
    };
    let (a, b) = (foot(0), foot(1));
    let z = 0.5 * (0.5 * (a.0 + b.0) + PORT.z * (1.0 - k.clamp(0.0, 1.0)));
    let hip = l.hip[0] * 1.15;
    let y = l.long() + ground(z - 1.5) - 0.7 * hump(k * 1.4) - 0.35 * (s * PI).sin().abs();
    (Vec3::new(0.0, y, z), [Vec3::new(-hip, a.1 + 3.0, a.0), Vec3::new(hip, b.1 + 3.0, b.0)])
}
/// How far they have got with being led. (They stop in the middle of it, if they are frightened, and it waits, and then it draws them on.)
fn led(c: &Cue, l: &Cargo, k: f32) -> f32 {
    let stop = (0.55 * l.fear + 0.25 * c.die(4) - 0.2).clamp(0.0, 0.5) * if c.is(BACK) { 0.0 } else { 1.0 };
    let (a, b) = (0.30 + 0.2 * c.die(5), stop * 0.5);
    let e = |x: f32| x.clamp(0.0, 1.0);
    let q = 1.0 - b;
    // so far, a rest, and the other half of it
    if k < a { ease(e(k / a)) * a / q * 0.96 } else if k < a + b { a / q * (0.96 + 0.04 * (k - a) / b.max(1e-3)) } else { let t = e((k - a - b) / (1.0 - a - b)); a / q + (1.0 - a / q) * ease(t) }
}
/// Where an ankle hangs, and that it does not hang through the floor.
fn ankle(l: &Cargo, neck: Vec3, side: f32, lag: f32) -> Vec3 {
    let p = neck + Vec3::new(side * (l.hip[0] + 0.05 * l.leg), -l.hip[1] - l.leg * 0.985, -0.6 - lag);
    Vec3::new(p.x, p.y.max(ground(p.z) + 3.0), p.z)
}

/// How a rib lies round something so wide and so deep, from above: where its near length points, and its far one, in degrees outwards from straight ahead.
fn round(w: f32, d: f32) -> [f32; 2] {
    let (l1, l2) = ((BEND - HINGE).length(), (TIP - BEND).length());
    // out behind it, along the side of it, and in before it, as far as there is any rib
    let back = Vec2::new(w + 1.5, d);
    let mut left = 21.7 - (back - HINGE).length();
    let along = (2.0 * d + 1.6).min(left.max(0.0));
    left = (left - along).max(0.0);
    let v = Vec2::new(back.x - left, d - along) - HINGE;
    let l = v.length().clamp(2.4, l1 + l2 - 0.05);
    let a = v.x.atan2(-v.y) + ((l1 * l1 + l * l - l2 * l2) / (2.0 * l1 * l)).clamp(-1.0, 1.0).acos();
    let bend = HINGE + Vec2::new(a.sin(), -a.cos()) * l1;
    let e = HINGE + v - bend;
    [a.to_degrees(), e.x.atan2(-e.y).to_degrees()]
}
/// The same for a rib that has nothing to hold: spread, each pair a little differently.
fn spread(c: &Cue, i: usize) -> [f32; 2] {
    let a = i as f32;
    [100.0 - 5.0 * (a - 2.0).abs() + 2.2 * c.sway(0.11, a * 0.09), 38.0 + 5.0 * a + 3.0 * c.sway(0.11, a * 0.09 + 0.12)]
}
/// How far that pair is shut, on that side.
fn shut(c: &Cue, i: usize, o: usize) -> f32 {
    let b = c.beat;
    // from below upwards, or from above downwards; and one side a little before the other
    let late = |arg: u8| if arg & 1 == 0 { i as f32 } else { (PAIRS - 1 - i) as f32 } * 0.075 + if (arg >> 1 & 1) as usize == o { 0.035 } else { 0.0 };
    match b.what {
        IDLE | OFFER | LEAD | FETCH | WIPE | BACK => 0.0,
        CLOSE => { let a = 0.26 + late(b.arg); c.from(a, a + 0.26) }
        DOWN => { let a = 0.36 + late(b.arg >> 1); 1.0 - c.from(a, a + 0.22) }
        RISE => { let a = 0.58 + late(0) * 0.6; 1.0 - c.from(a, a + 0.24) }
        _ => 1.0,
    }
}
/// How high the cage hangs: where the end of a neck is in it.
fn height(c: &Cue, l: &Cargo) -> f32 {
    let what = sort(l);
    let at = level(l) - seat(what);
    let rest = HUNG.y + 2.0 + 0.7 * c.sway(0.07, 0.0);
    match c.beat.what {
        IDLE | WIPE => rest,
        OFFER | FETCH => rest + (at - rest) * c.from(0.1, 0.8),
        LEAD | CLOSE => at,
        // (it takes up the slack, and then it takes up them)
        LIFT => at + 0.5 * c.from(0.02, 0.12) + (UP - 0.5) * ease(thud(c.from(0.2, 0.9)).clamp(0.0, 1.0)),
        DOWN => at + UP * (1.0 - c.from(0.02, 0.32)),
        BACK => at + (rest - at) * c.from(0.3, 1.0),
        LOWER => { let (a, b) = (at + UP, BELOW - seat(c.beat.arg & 3)); let k = c.k; a + (b - a) * (0.16 * c.from(0.0, 0.22) + 0.84 * ease(((k - 0.12) / 0.84).clamp(0.0, 1.0))) }
        RISE => { let a = BELOW - seat(c.beat.arg & 3); a + (rest - a) * c.from(0.04, 0.60) }
        _ => at + UP + 0.25 * c.sway(0.21, 0.0) + 0.12 * l.fear * c.sway(2.3, 0.0),
    }
}
/// How far the plate is open.
fn opened(c: &Cue) -> f32 {
    match c.beat.what { OPEN => thud(((c.k - 0.22) / 0.6).clamp(0.0, 1.0)), LOWER => 1.0, WAIT if c.beat.arg == 3 => 1.0, RISE => 1.0 - c.from(0.66, 0.92), _ => 0.0 }
}
/// Where their arms hang when the ribs are under them, from the end of the neck.
fn laid(l: &Cargo, side: f32) -> Vec3 {
    let w = (l.shoulder[0] + 0.24 * l.arm).max(13.0f32.min(l.shoulder[0] + 0.45 * l.arm));
    let x = w - l.shoulder[0];
    Vec3::new(side * w, -l.shoulder[1] - (l.arm * l.arm * 0.90 - x * x).max(4.0).sqrt(), -1.6)
}
/// And how they are lifted, so that something can go under them.
fn raised(l: &Cargo, side: f32) -> Vec3 {
    Vec3::new(side * (l.shoulder[0] + 0.80 * l.arm), -l.shoulder[1] + 0.20 * l.arm, -0.42 * l.arm)
}
/// Hanging straight down.
fn loose(l: &Cargo, side: f32) -> Vec3 {
    Vec3::new(side * (l.shoulder[0] + 0.16 * l.arm), -l.shoulder[1] - 0.95 * l.arm, -0.09 * l.arm)
}
/// Held out behind them, by whoever leads them.
fn lent(l: &Cargo) -> Vec3 {
    let out = (0.52 * l.arm).min(9.5);
    Vec3::new(-l.shoulder[0] - out, -l.shoulder[1] - (0.80 * l.arm * l.arm - out * out).max(4.0).sqrt(), (0.36 * l.arm).min(7.0))
}

/// A hand: where the hollow of it is, which way the fingers go and which way the palm looks, and how far it is closed.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    way: Vec3,
    palm: Vec3,
    curl: f32,
}
impl Hand {
    fn new(at: Vec3, way: [f32; 3], palm: [f32; 3], curl: f32) -> Hand {
        Hand { at, way: Vec3::from(way).normalize_or(Vec3::NEG_Y), palm: Vec3::from(palm).normalize_or(Vec3::NEG_Z), curl }
    }
    fn to(self, o: Hand, k: f32) -> Hand {
        Hand { at: self.at.lerp(o.at, k), way: self.way.lerp(o.way, k).normalize_or(o.way), palm: self.palm.lerp(o.palm, k).normalize_or(o.palm), curl: self.curl + (o.curl - self.curl) * k }
    }
    fn by(self, d: Vec3) -> Hand {
        Hand { at: self.at + d, ..self }
    }
}
/// How much larger it is than anybody's; and the hollow of it as it is drawn, from the wrist.
const LARGE: f32 = 1.38;
const HOLLOW: Vec3 = Vec3::new(0.0, -5.2 * LARGE, -LARGE);
/// So far it is from the wrist of the other to where its points meet.
const POINTS: Vec3 = Vec3::new(0.0, -13.6, 0.0);

/// Where whoever is in it is: the end of their neck, or the middle of what there is.
fn whom(c: &Cue, j: &Joints, l: &Cargo) -> Vec3 {
    let what = sort(l);
    let caged = Vec3::new(0.0, j.pivot(CAGE).y + seat(what), 0.0);
    match c.beat.what {
        IDLE => PORT,
        OFFER => Vec3::new(0.0, PORT.y + (l.long() - PORT.y) * c.from(0.0, 0.12), PORT.z),
        LEAD => walk(l, led(c, l, c.k)).0,
        FETCH => fetched(c, l),
        CLOSE if walks(l) => { let k = c.from(0.8, 1.0); walk(l, 1.0).0.lerp(caged, k) }
        CLOSE => brought(l).lerp(caged, c.from(0.55, 0.8)),
        LIFT if walks(l) => caged,
        DOWN if walks(l) => caged,
        BACK if walks(l) => { let p = walk(l, 1.0 - led(c, l, (c.k / 0.90).min(1.0))).0; Vec3::new(0.0, p.y + (PORT.y - p.y) * c.from(0.84, 0.93), p.z) }
        BACK => brought(l).lerp(PORT, c.from(0.16, 0.86)) + Vec3::Y * 5.0 * c.over(0.1, 0.4, 0.5, 0.86),
        DOWN => caged.lerp(brought(l), c.from(0.30, 0.6)),
        _ => caged,
    }
}
/// What cannot walk is carried: up from where it is held out, and in between the ribs.
fn fetched(c: &Cue, l: &Cargo) -> Vec3 {
    let k = c.from(0.40, 0.98);
    PORT.lerp(brought(l), k) + Vec3::Y * 5.0 * hump(k)
}
/// There it is let go of: a little over where it will be.
fn brought(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, level(l) + if l.sort == Sort::Head { 2.2 } else { 1.0 }, -0.4)
}
/// How the hand has hold of what cannot walk.
fn carries(l: &Cargo, at: Vec3) -> Hand {
    match l.sort {
        // under the jaw of it, as one carries a bowl
        Sort::Head => Hand::new(at - Vec3::Y * 1.3, [0.72, 0.05, 0.10], [0.0, 1.0, 0.0], 0.22),
        Sort::Limb => Hand::new(at + Vec3::new(-l.half.x * 0.5, 2.0, -l.half.z * 0.4), [0.5, 0.0, -0.85], [0.85, 0.0, 0.5], 0.8),
        // by the scruff
        _ => Hand::new(at + Vec3::new(-1.0, 0.4, 3.2), [0.96, 0.10, 0.10], [0.0, 0.1, -1.0], 0.66),
    }
}

/// What the hand does, whatever else goes on.
fn handed(c: &Cue, l: &Cargo, neck: Vec3) -> Hand {
    let b = c.beat;
    let idle = Vec3::new(1.1 * c.sway(0.08, 0.0), 1.3 * c.sway(0.10, 0.3), 0.8 * c.sway(0.06, 0.6));
    let rest = Hand::new(Vec3::new(-25.0, 34.0, -20.0) + idle, [0.24, -0.90, -0.30], [0.92, 0.20, 0.10], 0.34 + 0.05 * c.sway(0.17, 0.0));
    // (near whoever it is looking after)
    let waits = Hand::new(Vec3::new(-22.0, neck.y - 15.0, -19.0) + idle, [0.55, -0.62, 0.25], [0.55, 0.55, 0.40], 0.42 + 0.05 * c.sway(0.17, 0.0));
    let who = l.soul;
    let arm = l.has(Seat::ArmL);
    // under a wrist, that lies in it
    let under = |at: Vec3, way: [f32; 3]| Hand::new(neck + at, way, [0.0, 1.0, 0.0], 0.62);
    match b.what {
        // it holds itself out to whoever comes near
        IDLE => {
            let Some(e) = c.eye else { return rest };
            let d = Vec3::new(e.x, 0.0, e.z) - Vec3::new(-30.0, 0.0, 0.0);
            let near = 1.0 - ease(((d.length() - 78.0) / 60.0).clamp(0.0, 1.0));
            let w = d.normalize_or(Vec3::NEG_Z);
            let out = Vec3::new(-30.0, 38.0, 0.0) + w * 36.0;
            rest.to(Hand::new(Vec3::new(out.x.clamp(-40.0, 26.0), out.y, out.z.max(-32.0)) + idle, [w.x, 0.12, w.z], [0.0, 1.0, 0.05], 0.20 + 0.10 * c.sway(0.22, 0.0).max(0.0)), near)
        }
        OFFER => {
            // palm up, beside theirs; the fingers say come
            let to = PORT.with_y(l.long()) + if arm { lent(l) } else { Vec3::new(-l.shoulder[0] - 5.0, -14.0, 5.0) };
            let come = 0.10 * hump((c.k - 0.46) / 0.12) + 0.10 * hump((c.k - 0.60) / 0.12);
            let here = Hand::new(to + Vec3::new(-2.4, -1.6 - 1.5 * (1.0 - c.from(0.45, 0.7)), 1.4), [0.62, 0.10, -0.78], [0.0, 1.0, 0.0], 0.16 + 2.0 * come + 0.46 * c.from(0.88, 1.0));
            rest.to(here, c.from(0.04, 0.40)).by(Vec3::new(2.4, 1.2, -1.4) * c.from(0.62, 0.74))
        }
        LEAD => Hand { palm: Vec3::Y, ..under(if arm { lent(l) } else { Vec3::new(-l.shoulder[0] - 5.0, -14.0, 5.0) }, [0.62, 0.10, -0.78]) },
        FETCH => {
            let hold = carries(l, neck);
            let from = Hand { curl: 0.1, ..hold }.by(hold.palm * -7.0 + Vec3::new(-6.0, 0.0, 4.0));
            rest.to(from, c.from(0.0, 0.26)).to(hold, c.from(0.24, 0.36))
        }
        CLOSE | DOWN if !walks(l) => {
            let hold = carries(l, neck);
            let off = Hand { curl: 0.1, ..hold }.by(hold.palm * -4.0 + Vec3::new(-12.0, 0.0, -12.0));
            if b.what == CLOSE { hold.to(off, c.from(0.60, 0.74)).to(waits, c.from(0.74, 1.0)) } else { waits.to(off, c.from(0.0, 0.18)).to(hold, c.from(0.18, 0.30)) }
        }
        CLOSE => {
            // it lifts the arm for them, and lays it down again
            let up = lent(l).lerp(raised(l, -1.0), c.from(0.02, 0.26)).lerp(laid(l, -1.0), c.from(0.72, 0.92));
            let has = Hand { way: Vec3::new(0.62, 0.10, -0.78).lerp(Vec3::new(0.90, 0.0, -0.40), c.from(0.02, 0.26)).normalize(), ..under(up, [0.9, 0.0, -0.4]) };
            if arm { has.to(waits, c.from(0.92, 1.0)) } else { waits }
        }
        DOWN => {
            let to = laid(l, -1.0).lerp(raised(l, -1.0), c.from(0.16, 0.36)).lerp(lent(l), c.from(0.74, 0.98));
            if arm { waits.to(under(to, [0.9, 0.0, -0.4]), c.from(0.0, 0.16)) } else { waits }
        }
        BACK if walks(l) => {
            let has = under(if arm { lent(l) } else { Vec3::new(-l.shoulder[0] - 5.0, -14.0, 5.0) }, [0.62, 0.10, -0.78]);
            has.to(Hand { curl: 0.1, ..has }.by(Vec3::new(-3.0, -2.5, 3.0)), c.from(0.82, 0.92)).to(rest, c.from(0.92, 1.0) * 0.2)
        }
        BACK => {
            let hold = carries(l, neck);
            let off = Hand { curl: 0.1, ..hold }.by(hold.palm * -4.0 + Vec3::new(-6.0, 0.0, 5.0));
            hold.to(off, c.from(0.95, 1.0))
        }
        // an arm is held out for the callipers, or turned over to be looked at
        PALM if held_up(c, l) == Some(1.0) => {
            // that one the callipers hold out for it: it does not reach through anybody
            let rub = 0.7 * (c.since() * 3.0).sin() * c.over(0.44, 0.50, 0.62, 0.68);
            let there = Hand::new(neck + held_out(l, 1.0) + Vec3::new(-1.0, 1.9, -1.6 + rub), [0.86, -0.12, 0.42], [0.1, -1.0, 0.1], 0.30);
            let before = Hand::new(neck + Vec3::new(-l.shoulder[0] - 3.0, -7.0, -0.8 * l.arm - l.half.z), [0.95, 0.0, 0.1], [0.1, -1.0, 0.1], 0.30);
            waits.to(before, c.over(0.10, 0.32, 0.76, 0.96)).to(there, c.over(0.30, 0.44, 0.66, 0.80))
        }
        MEASURE | PALM if held_up(c, l).is_some() => {
            let there = under(lifted(c, l, held_up(c, l).unwrap_or(-1.0)), [0.9, 0.0, -0.4]);
            // (the thumb goes over it, once and again)
            let rub = if b.what == PALM { 0.7 * (c.since() * 3.0).sin() * c.over(0.34, 0.42, 0.66, 0.74) } else { 0.0 };
            waits.to(there, c.over(0.0, 0.16, 0.89, 1.0)).by(Vec3::Z * rub)
        }
        MOUTH => {
            // by the chin, with two fingers
            let there = Hand::new(neck + Vec3::new(-2.6, 0.2 - 0.8 * c.over(0.34, 0.5, 0.74, 0.84), -l.head[1] * 0.5 - 3.2), [0.94, 0.26, -0.04], [0.0, 0.30, 0.95], 0.30);
            waits.to(there, c.over(0.02, 0.28, 0.84, 1.0))
        }
        TIDY if l.sort == Sort::Body => match b.arg & 15 {
            // a collar; whatever hangs over their face; or only the cheek, with the back of two fingers
            0 => { let tug = 0.9 * hump((c.k - 0.40) / 0.14) + 0.9 * hump((c.k - 0.60) / 0.14); waits.to(Hand::new(neck + Vec3::new(-3.4, -5.4 - tug, -l.half.z - 2.6), [0.52, 0.85, -0.04], [0.0, 0.05, 1.0], 0.32), c.over(0.02, 0.32, 0.80, 1.0)) }
            // (up before them, and then over: it goes round people)
            1 => { let w = c.from(0.38, 0.70); waits.to(Hand::new(neck + Vec3::new(-l.head[1] * 0.5 - 9.0, l.head[0] + 5.0, -l.head[1] * 0.5 - 9.0), [0.5, 0.2, 0.8], [0.1, -1.0, 0.0], 0.2), c.over(0.0, 0.22, 0.84, 1.0)).to(Hand::new(neck + Vec3::new(-1.5, l.head[0] + 2.4 - 0.8 * w, -l.head[1] * (0.62 - 0.7 * w)), [0.36, 0.06 - 0.3 * w, 0.93], [0.0, -1.0, 0.0], 0.10), c.over(0.20, 0.38, 0.72, 0.86)) }
            _ => { let w = c.from(0.38, 0.72); waits.to(Hand::new(neck + Vec3::new(-l.head[1] * 0.5 - 8.0, 3.0, -l.half.z - 11.0), [0.1, 0.75, 0.65], [0.95, 0.0, 0.1], 0.2), c.over(0.0, 0.22, 0.84, 1.0)).to(Hand::new(neck + Vec3::new(-l.head[1] * 0.5 - 2.2, l.head[0] * (0.66 - 0.42 * w), -3.4), [-0.05, 0.60, 0.80], [0.98, 0.0, 0.05], 0.20), c.over(0.18, 0.36, 0.76, 0.88)) }
        },
        TIDY => { let w = c.from(0.3, 0.75); waits.to(Hand::new(neck + Vec3::new(-l.head[1] * 0.5 - 2.2, l.head[0] * (0.95 - 0.6 * w), -4.4), [-0.05, 0.60, 0.80], [0.98, 0.0, 0.05], 0.18), c.over(0.02, 0.3, 0.78, 1.0)) }
        WAIT => waits.by(Vec3::new(0.0, 1.0, 0.0) * c.sway(0.3, 0.0)),
        OPEN if arm && who && l.awake => waits.to(under(laid(l, -1.0), [0.85, -0.1, -0.5]), c.from(0.42, 0.9)),
        LOWER if arm && who && l.awake => {
            // their hand, for as long as there is any reaching it; and then it stays there
            let has = under(kept(l, neck.y), [0.85, -0.1, -0.5]);
            let free = c.from(0.62, 0.72);
            let at = Vec3::new(has.at.x, has.at.y.max(12.6), has.at.z);
            Hand { at, curl: 0.72 - 0.56 * free, ..has }
        }
        LOWER if who && l.awake => waits.to(over_it(), c.from(0.1, 0.5)),
        RISE => {
            // (it is still held out to them, and then it is only held out)
            let brink = Hand::new(Vec3::new(-14.0, 12.6, -2.0), [0.85, -0.1, -0.5], [0.0, 1.0, 0.0], 0.16 + 0.4 * c.from(0.0, 0.2));
            (match b.arg { 4 => brink, 5.. => over_it(), _ => rest }).to(rest, c.from(0.12, 0.40))
        }
        WIPE => {
            // the cloth off its peg; round, and round; a corner that it did not like; and the cloth back again
            let peg = Hand::new(HOOK + Vec3::new(1.6, 0.0, -2.6), [-0.35, -0.75, 0.55], [-0.40, -0.10, 0.90], 0.55);
            let k = c.from(0.30, 0.78);
            let a = k * PI * 2.0 * if b.arg == 2 { 3.6 } else { 2.4 } + 2.4;
            let r = 15.5 - 11.0 * k;
            let plate = Hand::new(Vec3::new(a.sin() * r, PLATE + 2.9, a.cos() * r - 2.0), [0.45, -0.34, -0.82], [0.12, -0.92, -0.34], 0.14);
            rest.to(peg, c.from(0.0, 0.14)).to(plate, c.from(0.17, 0.31)).to(peg, c.from(0.80, 0.91)).to(rest, c.from(0.94, 1.0) * 0.6)
        }
        LIFT | MEASURE | EYES | TAP | PUNCH | WIRE | OPEN => waits,
        _ => rest,
    }
}
/// Over the hole, a little open, when there was no hand to be held.
fn over_it() -> Hand {
    Hand::new(Vec3::new(-13.0, 15.0, -4.0), [0.60, -0.75, -0.20], [0.60, 0.60, 0.10], 0.3)
}
/// It takes hold of a wrist where that hangs, lifts it, and lays it down where it was.
fn lifted(c: &Cue, l: &Cargo, side: f32) -> Vec3 {
    laid(l, side).lerp(held_out(l, side), c.over(0.17, 0.36, 0.72, 0.87))
}
/// Which of their arms the hand holds up for the others just now, if it does that.
fn held_up(c: &Cue, l: &Cargo) -> Option<f32> {
    let n = c.beat.arg & 15;
    let s = match c.beat.what { MEASURE if n == 1 && l.soul => Seat::ArmL, PALM if n == Seat::ArmR.i() as u8 => Seat::ArmR, PALM => Seat::ArmL, _ => return None };
    (l.sort == Sort::Body && l.has(s)).then(|| s.side())
}
/// An arm held out to be measured.
fn held_out(l: &Cargo, side: f32) -> Vec3 {
    Vec3::new(side * (l.shoulder[0] + 0.62 * l.arm), -l.shoulder[1] - 0.16 * l.arm, -0.66 * l.arm)
}
/// Where the wrist is that it holds, while the rest of them goes down: no lower than the brink, for as long as the arm is long enough.
fn kept(l: &Cargo, neck: f32) -> Vec3 {
    let at = laid(l, -1.0);
    let y = (14.4 - neck).max(at.y);
    let k = ((y - at.y) / (l.arm * 1.7)).clamp(0.0, 1.0);
    // (outside the ribs all the way, and bent as far as it has to be)
    let to = Vec3::new(at.x + (-l.shoulder[0] - 3.0 - at.x) * k - 1.5 * hump(k), y, at.z - 2.4 * k);
    let from = Vec3::new(-l.shoulder[0], -l.shoulder[1], 0.0);
    from + (to - from).clamp_length_max(l.arm * 0.96)
}

/// What the callipers do: where the points of them meet, which way they go and which way the hinge looks, and how far they stand open.
fn gauged(c: &Cue, l: &Cargo, neck: Vec3) -> Hand {
    let b = c.beat;
    let idle = Vec3::new(1.0 * c.sway(0.07, 0.4), 1.2 * c.sway(0.09, 0.1), 0.0);
    let rest = Hand::new(Vec3::new(24.0, 27.0, -24.0) + idle, [-0.20, -0.95, -0.24], [0.3, 0.0, -1.0], 1.6 + 1.2 * c.sway(0.13, 0.0).max(0.0));
    let waits = Hand::new(Vec3::new(21.0, neck.y - 12.0, -22.0) + idle, [-0.62, 0.10, 0.55], [0.0, 1.0, 0.2], 1.2);
    // on, and a turn of the screw, and it reads what it says there
    let bite = |w: f32| w + 4.0 * (1.0 - c.from(0.38, 0.52)) + 4.0 * c.from(0.62, 0.72) - 0.12 * hump((c.k - 0.54) / 0.10);
    let on = c.over(0.10, 0.38, 0.68, 0.84);
    match b.what {
        CLOSE | DOWN if walks(l) && l.has(Seat::ArmR) => {
            let to = if b.what == CLOSE { loose(l, 1.0).lerp(raised(l, 1.0), c.from(0.10, 0.30)).lerp(laid(l, 1.0), c.from(0.72, 0.92)) } else { laid(l, 1.0).lerp(raised(l, 1.0), c.from(0.16, 0.36)).lerp(loose(l, 1.0), c.from(0.74, 0.96)) };
            let fork = Hand::new(neck + to, [-0.55, 0.62, 0.42], [0.2, 0.5, -0.85], 2.2);
            let near = fork.by(Vec3::new(5.0, -7.0, -6.0));
            if b.what == CLOSE { waits.to(near, c.from(0.0, 0.08)).to(fork, c.from(0.05, 0.12)).to(waits, c.from(0.92, 1.0)) } else { waits.to(near, c.from(0.0, 0.10)).to(fork, c.from(0.08, 0.16)).to(waits, c.from(0.95, 1.0)) }
        }
        PALM if held_up(c, l) == Some(1.0) => {
            let fork = Hand::new(neck + lifted(c, l, 1.0), [-0.55, 0.62, 0.42], [0.2, 0.5, -0.85], 2.2);
            waits.to(fork.by(Vec3::new(5.0, -7.0, -6.0)), c.over(0.0, 0.10, 0.90, 1.0)).to(fork, c.over(0.06, 0.15, 0.89, 0.96))
        }
        MEASURE => {
            let two = b.arg & 15;
            let to = match (l.sort, two) {
                (Sort::Limb, _) => Hand::new(neck + Vec3::new(0.0, l.half.y * 0.45, 0.0), [-0.55, 0.0, 0.83], [0.0, 1.0, 0.0], bite(l.half.x)),
                (_, 0) => Hand::new(neck + Vec3::new(0.0, l.head[0] * 0.62, -0.6), [-0.42, -0.22, 0.88], [0.0, 1.0, 0.24], bite(l.head[1] * 0.5 + 0.4)),
                (_, 1) => Hand::new(neck + if held_up(c, l).is_some() { held_out(l, -1.0) } else { laid(l, -1.0) } * 0.55 + Vec3::new(-l.shoulder[0], -l.shoulder[1], 0.0) * 0.45, [-0.74, 0.0, 0.67], [0.0, 1.0, 0.0], bite(1.7)),
                (_, 2) => Hand::new(neck + laid(l, 1.0) * 0.5 + Vec3::new(l.shoulder[0], -l.shoulder[1], 0.0) * 0.5, [-0.45, 0.0, 0.89], [0.0, 1.0, 0.0], bite(1.7)),
                (_, 3 | 4) => { let side = if two == 3 { -1.0 } else { 1.0 }; Hand::new(neck + Vec3::new(side * (l.hip[0] + 0.03 * l.leg), -l.hip[1] - l.leg * 0.62, -0.8), [-0.30, 0.0, 0.95], [0.0, 1.0, 0.0], bite(2.1)) }
                _ => Hand::new(neck + Vec3::new(0.0, -l.shoulder[1] - 1.0, -l.half.z * 0.2), [-0.30, -0.35, 0.89], [0.0, 1.0, 0.4], bite(l.shoulder[0] - 0.6)),
            };
            // (it comes up to it from in front)
            let near = to.by(to.way * -9.0);
            waits.to(near, c.from(0.0, 0.24)).to(to, on)
        }
        PUNCH => {
            // it knows where the slot is without looking
            let slot = Hand::new(SLOT + Vec3::new(0.0, 6.6, 0.0), [0.05, -0.97, 0.22], [0.0, 0.2, -1.0], 1.4 - 1.2 * c.from(0.74, 0.86));
            waits.to(slot.by(Vec3::new(0.0, 7.0, -3.0)), c.from(0.10, 0.50)).to(slot, c.from(0.50, 0.72)).by(Vec3::Y * 8.0 * c.from(0.88, 1.0))
        }
        WIRE => {
            let slot = Hand::new(SLOT + Vec3::new(0.0, 14.6, 0.0), [0.05, -0.97, 0.22], [0.0, 0.2, -1.0], 0.2);
            let to = Hand::new(neck + tied(l), [-0.62, 0.30, 0.72], [0.0, 0.9, -0.4], 0.2);
            // twice round, and it lets go
            let turn = Quat::from_axis_angle(to.way, PI * 3.0 * c.from(0.52, 0.74));
            let there = Hand { palm: turn * to.palm, curl: 0.2 + 1.6 * c.from(0.80, 0.86), ..to };
            slot.to(to.by(Vec3::new(5.0, 3.0, -8.0)), c.from(0.0, 0.34)).to(there, c.from(0.34, 0.48)).to(waits, c.from(0.86, 1.0))
        }
        IDLE | OFFER | LEAD | FETCH | LOWER | RISE | WIPE | BACK => rest,
        _ => waits,
    }
}
/// What the number is tied to: a wrist, if there is one; and if not, the neck.
fn tied(l: &Cargo) -> Vec3 {
    match l.sort {
        Sort::Body if l.has(Seat::ArmR) => laid(l, 1.0) + Vec3::new(0.0, 0.8, -1.4),
        Sort::Head => Vec3::new(l.head[1] * 0.40, 0.4, -l.head[1] * 0.30),
        Sort::Limb => Vec3::new(l.half.x * 0.6, -l.half.y * 0.55, -l.half.z * 0.5),
        _ => Vec3::new(3.0, -1.6, -l.half.z),
    }
}

/// How it holds its head: where, and what it looks at, and how far over it leans.
fn looks(c: &Cue, l: &Cargo, neck: Vec3) -> (Vec3, Vec3, f32) {
    let b = c.beat;
    let head = if l.sort == Sort::Limb { neck } else { neck + Vec3::new(0.0, l.head[0] * 0.55, -l.head[1] * 0.5) };
    let near = Vec3::new(5.0 * c.sway(0.10, 0.0), 0.0, 0.0);
    let hall = Vec3::new(60.0 * c.sway(0.031, 0.0), 58.0 + 14.0 * c.sway(0.047, 0.2), -150.0);
    let work = |to: Vec3| (Vec3::new(neck.x * 0.5 + 11.0, to.y + 16.0, neck.z - 26.0), to, 6.0);
    match b.what {
        IDLE => (Vec3::new(9.0 * c.sway(0.043, 0.0), 69.0 + 3.0 * c.sway(0.09, 0.0), -27.0), c.eye.unwrap_or(hall), 12.0 * c.sway(0.06, 0.4)),
        OFFER | FETCH => {
            // over their shoulder, from behind
            let k = c.from(0.10, 0.62);
            (Vec3::new(4.0, 70.0, -27.0).lerp(neck + Vec3::new(16.0, 12.0, 11.0), k), hall.lerp(head, c.from(0.05, 0.4)), 16.0 * k)
        }
        LEAD => (neck + Vec3::new(16.0, 14.0, 11.0).lerp(Vec3::new(10.0, 17.0, -25.0), c.from(0.1, 0.9)), head, 10.0),
        CLOSE => (neck + near + Vec3::new(6.0, 19.0, -25.0), neck - Vec3::Y * (10.0 + 14.0 * hump(c.k)), 0.0),
        // up at the dial, like anybody; and then at them
        LIFT => { let k = c.over(0.30, 0.46, 0.76, 0.92); (neck + Vec3::new(12.0, 17.0, -26.0), (neck - Vec3::Y * 8.0).lerp(Vec3::from(DIAL), k), -10.0 * k) }
        MEASURE => {
            let at = match b.arg & 15 { 0 => head, 1 => neck + if held_up(c, l).is_some() { held_out(l, -1.0) } else { laid(l, -1.0) } * 0.7, 2 => neck + laid(l, 1.0) * 0.7, 3 | 4 => neck - Vec3::Y * (l.hip[1] + l.leg * 0.5), _ => neck - Vec3::Y * 5.0 };
            let (p, _, t) = work(at);
            (p + near, at.lerp(head, c.from(0.72, 0.92)), t)
        }
        EYES => {
            // one, and the other; and then a little way off, to see both
            let first = if b.arg & 1 == 0 { -1.0 } else { 1.0 };
            let side = first * (1.0 - 2.0 * c.from(0.42, 0.56)) * (1.0 - c.from(0.82, 0.95));
            let eye = head + Vec3::new(side * l.head[1] * 0.22, 0.4, 0.0);
            let off = 27.0 - 14.5 * c.over(0.04, 0.24, 0.84, 1.0) + 2.0 * hump((c.k - 0.42) / 0.14);
            (eye + Vec3::new(side * 1.5, 1.0, -off), eye, 5.0 * side)
        }
        TAP => {
            // so many knocks, and then the ear
            let ear = c.from(0.40, 0.56) * (1.0 - c.from(0.88, 1.0));
            let bone = neck + Vec3::new(0.0, -l.shoulder[1] - 0.6, -l.half.z - 0.5);
            let at = (bone + Vec3::new(1.6, 4.6, -11.5)).lerp(bone + Vec3::new(-0.5, 1.2, -9.6), ear);
            ((neck + Vec3::new(0.0, 14.0, -27.0)).lerp(at, c.from(0.02, 0.20) * (1.0 - 0.6 * c.from(0.90, 1.0))), (bone + Vec3::Y * 4.0).lerp(at + Vec3::new(-40.0, 4.0, 2.0), ear), 8.0 * ear)
        }
        PALM => { let s = if b.arg & 15 == Seat::ArmR.i() as u8 { 1.0 } else { -1.0 }; let at = neck + held_out(l, s); (at + Vec3::new(-s * 5.0, 13.0 - 5.0 * c.over(0.3, 0.5, 0.7, 0.9), -11.0), at.lerp(head, c.from(0.80, 0.95)), 14.0 * s) }
        MOUTH => (head + Vec3::new(3.0, -4.0 + 1.5 * c.sway(0.4, 0.0), -27.0 + 15.0 * c.over(0.20, 0.44, 0.80, 0.96)), head - Vec3::Y * 3.4, -14.0 * c.over(0.3, 0.5, 0.7, 0.9)),
        PUNCH => (Vec3::new(18.0, neck.y + 11.0, -27.0), SLOT.lerp(head, c.from(0.78, 0.95)), 0.0),
        WIRE => { let at = neck + tied(l); (at + Vec3::new(-7.0, 17.0, -17.0), at.lerp(head, c.from(0.76, 0.92)), 10.0) }
        TIDY | WAIT => (head + Vec3::new(9.0, 4.0, -19.0) + near * 0.4, head, 16.0 * c.from(0.1, 0.5) - 26.0 * c.from(0.55, 0.9)),
        OPEN => (head + Vec3::new(9.0, 6.0, -20.0), head.lerp(Vec3::new(0.0, 0.0, -4.0), c.over(0.12, 0.3, 0.6, 0.85)), 8.0),
        LOWER => {
            // it goes down with them as far as its neck allows, and then it looks after them
            let k = c.from(0.52, 0.74);
            let y = (head.y + 7.0).max(39.0 - 6.0 * k);
            (Vec3::new(9.0 - 6.0 * k, y, -20.0 + 7.0 * k), if head.y > -58.0 { head } else { head.with_y(-58.0) }, 8.0)
        }
        RISE => { let k = c.from(0.16, 0.5); (Vec3::new(3.0, 33.0, -13.0).lerp(Vec3::new(6.0, 68.0, -28.0), k), Vec3::new(0.0, -58.0, -5.0).lerp(Vec3::new(0.0, 20.0, -4.0), k), 8.0 * (1.0 - k)) }
        WIPE => (Vec3::new(8.0, 50.0 - 8.0 * hump((c.k - 0.4) / 0.4), -29.0), Vec3::new(-3.0, PLATE, -3.0), 10.0 * c.sway(0.2, 0.0)),
        BACK => (neck + Vec3::new(17.0, 15.0, 12.0).lerp(Vec3::new(9.0, 17.0, -24.0), 1.0 - c.from(0.1, 0.8)), head, 8.0),
        _ => (neck + Vec3::new(9.0, 14.0, -26.0), head, 0.0),
    }
}
/// How high an arm has climbed its column to put its wrist there: so high that it comes down to it from above, and is neither folded up nor at full stretch.
fn climbed(wrist: Vec3, from: [f32; 3], low: f32) -> f32 {
    let far = Vec2::new(wrist.x - from[0], wrist.z - from[2]).length_squared();
    (wrist.y + 9.0 + 36.0 * (1.0 - far / 2300.0).max(0.0)).clamp(low, 79.0)
}
/// What they are worth, 0..1: by what they are and by what there is of them; and something comes off that each time it looks.
fn worth(c: &Cue, l: &Cargo, looks: u8) -> f32 {
    let of = match l.class { Class::Labor => 0.78, Class::Fembot => 0.86, Class::Nandroid => 0.80, Class::Misc => 0.42, _ => 0.66 };
    let whole = match l.sort { Sort::Body => 0.34 + 0.11 * l.limbs().count() as f32 + if l.has(Seat::Head) { 0.22 } else { 0.0 }, Sort::Head => 0.42, _ => 0.18 };
    let mut v = of * whole * if l.soul { 1.0 } else { 0.55 };
    for i in 0..looks {
        v *= 1.0 - 0.10 * c.die(60 + i as i64);
    }
    v.clamp(0.0, 1.0)
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, soul: false, awake: false, fear: 0.0, ..Cargo::somebody() });
    let b = c.beat;
    let what = sort(&l);

    // ---- the cage, and what it hangs on
    let y = height(c, &l);
    j.slide(CAGE, Vec3::Y * (y - HUNG.y));
    let ext = MAST[0] - (y + 5.0);
    for (i, id) in TUBE.into_iter().enumerate() {
        j.slide(id, Vec3::Y * (40.0 - ext) * (i + 1) as f32 / 4.0);
    }
    let (wide, deep) = match l.sort { Sort::Head => (l.head[1] * 0.5 + 1.4, l.half.z + 1.0), Sort::Limb => (l.half.x * 0.8, l.half.z * 0.9), _ => ((l.shoulder[0] - 1.6).max(4.0), (l.half.z - 0.6).min(10.0)) };
    let grip = round(wide, deep);
    // (a head stands on the fourth of them)
    let sill = round(0.4, 0.4);
    let (one, two) = ((BEND - HINGE), (TIP - BEND));
    let drawn = [one.x.atan2(-one.y).to_degrees(), two.x.atan2(-two.y).to_degrees()];
    let mut most: f32 = 0.0;
    for i in 0..PAIRS {
        for (o, q) in LR.into_iter().enumerate() {
            let s = shut(c, i, o);
            most = most.max(s);
            let (open, hold) = (spread(c, i), if what == 1 && i == 3 { sill } else { grip });
            // the near length first, and then it folds in the far one. They give, when somebody breathes
            let (a, e) = (ease((s * 1.25).min(1.0)), ease(((s - 0.22) / 0.78).clamp(0.0, 1.0)));
            let sigh = 0.8 * s * c.sway(0.23, i as f32 * 0.05);
            let (a, e) = (open[0] + (hold[0] - open[0]) * a - drawn[0] + sigh, open[1] + (hold[1] - open[1]) * e - drawn[1] + sigh);
            let id = 2 * i as u8 + o as u8;
            j.turn(RIB + id, Vec3::Y, -q * a).turn(FAR + id, Vec3::Y, -q * (e - a));
        }
    }
    let back = match l.sort { Sort::Body => l.half.z - 0.2, Sort::Head => l.half.z + 0.6, _ => l.half.z };
    j.slide(PAD, Vec3::Z * ((back - 5.4).clamp(-4.0, 5.0) * most + 3.4 * (1.0 - most)));

    // ---- what they stand on
    let open = opened(c);
    for i in 0..BLADES {
        j.turn(BLADE + i as u8, Vec3::Y, -76.0 * open);
    }
    j.turn(RING, Vec3::Y, 24.0 * open);

    // ---- the scales. They find what it is, and go past it, and come back; and they are never quite still while there is somebody in them
    let kilos = match b.what {
        LIFT => { let k = ((c.k - 0.22) / 0.74).max(0.0); 1.0 - (-6.0 * k).exp() * (k * 17.0).cos() }
        IDLE | OFFER | LEAD | FETCH | CLOSE | WIPE | BACK => 0.0,
        DOWN => 1.0 - c.from(0.02, 0.34),
        RISE => (1.0 - c.from(0.0, 0.12)) * 0.6 + 0.02,
        _ => 1.0 + 0.012 * (0.3 + l.fear) * (c.sway(2.9, 0.0) + c.sway(1.7, 0.3)) + 0.15 * if b.what == LOWER { hump((c.k - 0.1) / 0.12) - hump((c.k - 0.80) / 0.16) } else { 0.0 },
    };
    let share = |kg: f32| (kg.max(0.0) / 1000.0).sqrt().min(1.02);
    j.turn(NEEDLE, Vec3::Z, -135.0 + 270.0 * share(l.kilos * kilos.max(0.0)) + 0.35 * c.sway(0.9, 0.0));
    let tip = 3.4 * (kilos - match b.what { LIFT => c.from(0.42, 0.86), IDLE | OFFER | LEAD | FETCH | CLOSE | WIPE | BACK => 0.0, DOWN => 1.0 - c.from(0.2, 0.5), RISE => 0.6 * (1.0 - c.from(0.1, 0.3)), _ => 1.0 }) + 0.5 * c.sway(0.31, 0.0);
    j.turn(BEAM, Vec3::Z, tip).turn(BOB, Vec3::Z, -tip + 1.4 * c.sway(0.28, 0.2));
    let there = share(l.kilos) * match b.what { LIFT => c.from(0.40, 0.88) + 0.06 * hump((c.k - 0.6) / 0.2), IDLE | OFFER | LEAD | FETCH | CLOSE | WIPE | BACK => 0.0, DOWN => 1.0 - c.from(0.2, 0.5), RISE => 1.0 - c.from(0.1, 0.4), _ => 1.0 };
    j.slide(POISE, Vec3::X * 24.0 * there.min(1.0));
    // and what they are worth
    let n = match b.what { MEASURE | EYES | TAP | MOUTH | PALM | WAIT | PUNCH | WIRE | TIDY => b.arg >> 4, _ => 0 };
    let dear = match b.what {
        LIFT => worth(c, &l, 0) * c.from(0.55, 0.95),
        MEASURE | EYES | TAP | MOUTH | PALM => { let (a, e) = (worth(c, &l, n), worth(c, &l, n + 1)); a + (e - a) * c.from(0.70, 0.80) + 0.05 * hump((c.k - 0.62) / 0.12) }
        PUNCH | WIRE | TIDY => worth(c, &l, n),
        WAIT if b.arg < 128 && b.arg != 3 => worth(c, &l, n),
        _ => 0.0,
    };
    j.turn(WORTH, Vec3::Z, -120.0 + 240.0 * dear + 0.8 * c.sway(1.3, 0.0));
    j.turn(PENDULUM, Vec3::Z, 7.0 * (c.now * PI / 1.1).sin());

    // ---- the hand
    let neck = whom(c, j, &l);
    let h = handed(c, &l, neck);
    let hush = (c.voice * 1.6).min(1.0);
    let turn = both(Vec3::NEG_Y, Vec3::NEG_Z, h.way, h.palm);
    let wrist = h.at - turn * HOLLOW;
    let y = climbed(wrist, ARMS[0], 34.0);
    j.slide(SLED, Vec3::Y * (y - ARMS[0][1])).turn(COG, Vec3::Z, y * 19.0);
    j.slide(ARM[0], Vec3::Y * (y - ARMS[0][1]));
    j.reach(ARM, wrist, Vec3::new(-0.85, 0.35, -0.60));
    j.face(ARM[2], turn, 1.0);
    for i in 0..4u8 {
        // (they do not all close at once, and they are never all still)
        let a = h.curl + 0.05 * (i as f32 - 1.5) * (1.0 - h.curl) + 0.03 * c.sway(0.4, i as f32 * 0.21);
        let id = FINGER + 2 * i;
        j.turn(id, Vec3::X, 82.0 * a - 4.0).turn(id + 1, Vec3::X, 92.0 * a - 2.0);
        j.turn(id, Vec3::Z, (i as f32 - 1.5) * 4.0 * (1.0 - h.curl));
    }
    let thumb = (h.curl * 1.1).min(1.0);
    j.turn(FINGER + 8, Vec3::new(0.6, 0.0, 0.5), 38.0 * thumb - 10.0).turn(FINGER + 9, Vec3::new(0.8, 0.0, 0.5), 46.0 * thumb);
    let cloth = if b.what == WIPE { c.over(0.13, 0.15, 0.90, 0.92) } else { 0.0 };
    j.size(CLOTH, Vec3::splat(cloth.max(0.02))).size(PEG, Vec3::splat((1.0 - cloth).max(0.02)));

    // ---- the callipers
    let g = gauged(c, &l, neck);
    let turn = both(Vec3::NEG_Y, Vec3::NEG_Z, g.way, g.palm);
    let wrist = g.at - turn * POINTS;
    let y = climbed(wrist, ARMS2[0], 51.0);
    j.slide(SLED2, Vec3::Y * (y - ARMS2[0][1])).turn(COG2, Vec3::Z, -y * 19.0);
    j.slide(ARM2[0], Vec3::Y * (y - ARMS2[0][1]));
    j.reach(ARM2, wrist, Vec3::new(0.85, 0.35, -0.60));
    j.face(ARM2[2], turn, 1.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(JAW[i], Vec3::Z, q * ((g.curl - 0.4) / 11.3).clamp(-0.02, 0.9).asin().to_degrees());
    }

    // ---- its head. If they are speaking it stops, and listens, and thinks about that
    let (at, to, lean) = looks(c, &l, neck);
    let head = neck + Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.5);
    let (at, to) = (at + Vec3::new(1.5, 1.5, 2.0) * hush, to.lerp(head, 0.8 * hush * if b.what == IDLE { 0.0 } else { 1.0 }));
    j.reach(NECK, at, Vec3::new(0.3, 0.4, -1.0));
    let d = (to - j.pivot(NECK[2])).normalize_or(Vec3::Z);
    let face = Quat::from_rotation_y(d.x.atan2(d.z)) * Quat::from_rotation_x(-d.y.clamp(-1.0, 1.0).asin()) * Quat::from_rotation_z((lean + 17.0 * hush).to_radians());
    j.face(NECK[2], face, 1.0);
    let blink = (c.now * 0.21 + c.die(3)).fract();
    let lid = if blink > 0.972 { 1.0 } else { match b.what { EYES | MOUTH => -0.4, LOWER => -0.2, _ => 0.05 } };
    for (i, q) in LR.into_iter().enumerate() {
        j.slide(LID[i], Vec3::Y * -q * 1.7 * lid);
    }
    let knock = if b.what == TAP { let n = (b.arg & 3).max(1) as f32; let k = (c.k - 0.20) / 0.20 * n; if (0.0..n).contains(&k) { hump(k.fract()).powi(3) } else { 0.0 } } else { 0.0 };
    j.turn(KNOCK, Vec3::X, 62.0 * (1.0 - c.during(TAP).min(0.12) / 0.12) - 26.0 * knock);

    // ---- the number: struck, taken, and tied on; and it goes where they go
    let pull = if b.what == PUNCH { c.over(0.14, 0.33, 0.42, 0.62) } else { 0.0 };
    j.turn(LEVER, Vec3::X, -64.0 * ease(pull));
    let tag = j.pivot(TAG);
    let tied_on = matches!(b.what, TIDY | OPEN | LOWER | DOWN | BACK) || b.what == WAIT && b.arg == 3;
    match b.what {
        PUNCH => { j.slide(TAG, Vec3::Y * (2.6 * c.from(0.34, 0.40) + 8.0 * c.from(0.88, 1.0) - 3.6 * (1.0 - c.from(0.2, 0.36)))); }
        WIRE => {
            let has = j.at(ARM2[2]).transform_point3(Vec3::from(ARMS2[2]) + POINTS);
            j.slide(TAG, has.lerp(neck + tied(&l), c.from(0.78, 0.84)) + Vec3::Y * -5.4 - tag);
            j.turn(TAG, Vec3::Y, 200.0 * c.from(0.52, 0.74));
        }
        _ if tied_on => {
            j.slide(TAG, neck + if matches!(b.what, DOWN | BACK) { wrist_of(c, &l, 1.0) + Vec3::new(0.0, 0.6, -1.2) } else { tied(&l) } + Vec3::Y * -5.4 - tag);
            j.turn(TAG, Vec3::Y, 200.0 + 14.0 * c.sway(0.5, 0.0));
        }
        // (nobody has struck one yet, or it has gone down with whoever it belongs to)
        RISE => { j.slide(TAG, (Vec3::new(8.0, BELOW - 18.0, -3.0) - tag) * (1.0 - c.from(0.0, 0.8)) - Vec3::Y * 3.6); }
        _ => { j.slide(TAG, Vec3::Y * -3.6); }
    }
    if !(b.what == PUNCH && c.k > 0.3 || b.what == WIRE || tied_on && !(c.done() && matches!(b.does, Does::Gives(..)))) {
        j.size(TAG, Vec3::splat(0.02));
    }
}
/// Where the wrist is that nobody holds.
fn wrist_of(c: &Cue, l: &Cargo, side: f32) -> Vec3 {
    if !walks(l) || side < 0.0 {
        return laid(l, side);
    }
    match c.beat.what { DOWN => laid(l, side).lerp(raised(l, side), c.from(0.16, 0.36)).lerp(loose(l, side), c.from(0.74, 0.96)), BACK => loose(l, side), _ => laid(l, side) }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if hand != 0 {
        return None;
    }
    let neck = whom(c, j, &l);
    let here = place(neck, Quat::IDENTITY);
    if l.sort != Sort::Body {
        return Some(Grip::new(here));
    }
    let b = c.beat;
    let mut h = Held::hung();
    // ---- the wrists: in the hand, in the callipers, or over the ribs
    let mine = j.at(ARM[2]).transform_point3(Vec3::from(ARMS[2]) + HOLLOW) + Vec3::Y * 0.8 - neck;
    let fork = j.at(ARM2[2]).transform_point3(Vec3::from(ARMS2[2]) + POINTS) - neck;
    let nobody = if walks(&l) { 0.0 } else { 1.0 };
    let tug = |i: f32| Vec3::new(0.5 * c.sway(1.9, i * 0.3), 0.8 * c.sway(2.3, i * 0.37).max(0.0), 0.7 * c.sway(1.3, i * 0.5)) * if l.awake { l.fear } else { 0.0 };
    let slung = |k: f32, side: f32| loose(&l, side).lerp(raised(&l, side) * 0.8, k * 0.7);
    if l.has(Seat::ArmL) {
        h.at[0] = match b.what {
            // (they look at it for a while before they give it theirs)
            OFFER => Some(loose(&l, -1.0).lerp(mine, c.from(0.70, 0.92))),
            LEAD | BACK if nobody < 0.5 && (b.what == LEAD || c.k < 0.84) => Some(mine),
            BACK if nobody < 0.5 => Some(lent(&l).lerp(loose(&l, -1.0), c.from(0.84, 0.95))),
            CLOSE | DOWN if nobody < 0.5 => Some(if b.what == CLOSE && c.k < 0.92 || b.what == DOWN && c.k > 0.16 { mine } else { laid(&l, -1.0) }),
            CLOSE => Some(slung(c.over(0.1, 0.3, 0.6, 0.85), -1.0).lerp(laid(&l, -1.0), c.from(0.7, 0.92))),
            DOWN => Some(laid(&l, -1.0).lerp(raised(&l, -1.0) * 0.8, c.over(0.1, 0.3, 0.5, 0.8)).lerp(loose(&l, -1.0), c.from(0.6, 0.9))),
            IDLE | FETCH | BACK => Some(loose(&l, -1.0)),
            MEASURE | PALM if held_up(c, &l) == Some(-1.0) => Some(laid(&l, -1.0).lerp(mine, c.over(0.15, 0.17, 0.88, 0.90))),
            OPEN if l.soul && l.awake => Some(laid(&l, -1.0).lerp(mine, c.from(0.86, 0.96))),
            LOWER if l.soul && l.awake => Some(if c.k < 0.62 { kept(&l, neck.y) } else { kept(&l, neck.y).lerp(laid(&l, -1.0) + Vec3::Y * 6.0, c.from(0.86, 1.0)) }),
            _ => Some(laid(&l, -1.0) + tug(0.0)),
        };
    }
    if l.has(Seat::ArmR) {
        h.at[1] = match b.what {
            IDLE | OFFER | LEAD | FETCH => Some(loose(&l, 1.0)),
            CLOSE if nobody < 0.5 => Some(if c.k < 0.10 { loose(&l, 1.0) } else if c.k < 0.92 { loose(&l, 1.0).lerp(fork, c.from(0.10, 0.16)) } else { laid(&l, 1.0) }),
            CLOSE => Some(slung(c.over(0.14, 0.34, 0.6, 0.85), 1.0).lerp(laid(&l, 1.0), c.from(0.7, 0.92))),
            DOWN | BACK if nobody < 0.5 => Some(wrist_of(c, &l, 1.0)),
            DOWN => Some(laid(&l, 1.0).lerp(raised(&l, 1.0) * 0.8, c.over(0.1, 0.3, 0.5, 0.8)).lerp(loose(&l, 1.0), c.from(0.6, 0.9))),
            BACK => Some(loose(&l, 1.0)),
            PALM if held_up(c, &l) == Some(1.0) => Some(laid(&l, 1.0).lerp(fork, c.over(0.14, 0.17, 0.87, 0.90))),
            _ => Some(laid(&l, 1.0) + tug(1.0)),
        };
    }
    // ---- and the feet: on the ground, and over it; and nobody's foot goes through it
    let feet: [Vec3; 2] = match b.what {
        OFFER => { let p = walk(&l, 0.0).1; [p[0], p[1]] }
        LEAD => walk(&l, led(c, &l, c.k)).1,
        CLOSE if nobody < 0.5 => walk(&l, 1.0).1,
        BACK if nobody < 0.5 => { let p = walk(&l, 1.0 - led(c, &l, (c.k / 0.90).min(1.0))).1; [p[0], p[1]] }
        LIFT | DOWN if nobody < 0.5 => { let up = if b.what == LIFT { c.from(0.3, 0.7) } else { 1.0 - c.from(0.05, 0.3) }; let p = walk(&l, 1.0).1; [0usize, 1].map(|i| p[i].lerp(ankle(&l, neck, LR[i], 0.0), up)) }
        _ => LR.map(|q| ankle(&l, neck, q, if b.what == FETCH { 3.0 * c.over(0.4, 0.6, 0.8, 1.0) } else { 0.0 })),
    };
    let free = match b.what { IDLE | OFFER | LEAD | FETCH | CLOSE | BACK => false, LIFT => c.k > 0.96, DOWN => c.k < 0.02, _ => true };
    for (i, s) in [Seat::LegL, Seat::LegR].into_iter().enumerate() {
        if l.has(s) && !free {
            // (whoever is put down from higher up has not touched it yet)
            h.at[2 + i] = Some(feet[i] - neck);
        }
    }
    h.slack = match b.what { OFFER | LEAD => 0.75, TAP | EYES | MOUTH => 0.45, _ => 0.2 };
    // (whoever is too wide for the hole is helped through it)
    if b.what == LOWER && l.half.x > HOLE - 2.0 {
        let tight = 1.0 - (HOLE - 2.0) / l.half.x;
        let through = (1.0 - (neck.y - 0.0).abs() / 40.0).clamp(0.0, 1.0);
        h.size = Vec3::new(1.0 - tight * ease((through * 2.0).min(1.0)), 1.0, 1.0);
    }
    Some(Grip { at: here, held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // the good light: over whoever stands there, and it goes with what it looks at
    let eye = j.pivot(NECK[2]);
    let much = match c.beat.what { EYES => 0.8, MOUTH => 0.7, IDLE => 0.25, _ => 0.4 };
    out.push(Fx { what: Stuff::Glow, at: eye, way: Vec3::X * 62.0, much, hue: 0xFFEED0 });
    // and the other one, that comes up from under them
    let open = opened(c).clamp(0.0, 1.0);
    if open > 0.02 {
        let flicker = 0.85 + 0.15 * c.sway(3.7, 0.0) * c.sway(1.3, 0.4);
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, -8.0, 0.0), way: Vec3::X * 120.0, much: 1.5 * open * flicker, hue: 0xFF6A28 });
        out.push(Fx { what: Stuff::Steam, at: Vec3::new(7.0 * c.sway(0.2, 0.0), -10.0, 5.0 * c.sway(0.17, 0.3)), way: Vec3::new(0.0, 46.0, -6.0), much: 0.5 * open, hue: 0xE8C8B0 });
        out.push(Fx { what: Stuff::Embers, at: Vec3::new(0.0, -20.0, 0.0), way: Vec3::new(0.0, 60.0, 0.0), much: 0.22 * open, hue: 0xFF9040 });
    }
    if c.is(PUNCH) && (0.33..0.45).contains(&c.k) {
        out.push(Fx { what: Stuff::Dust, at: SLOT + Vec3::Y, way: Vec3::new(0.0, 7.0, -5.0), much: 0.3, hue: 0xF0E8D8 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        OFFER => &[Heard(0.04, "servo", 0.25), Heard(0.88, "porcelain", 0.35)],
        LEAD => &[Heard(0.10, "porcelain", 0.2), Heard(0.50, "cloth", 0.3)],
        FETCH => &[Heard(0.04, "servo", 0.3), Heard(0.34, "porcelain", 0.4), Heard(0.44, "cloth", 0.4)],
        CLOSE => &[Heard(0.05, "cloth", 0.3), Heard(0.40, "vertebra", 0.4), Heard(0.48, "vertebra", 0.4), Heard(0.56, "vertebra", 0.4), Heard(0.64, "vertebra", 0.4), Heard(0.72, "vertebra", 0.45), Heard(0.80, "vertebra", 0.5)],
        LIFT => &[Heard(0.12, "ratchet", 0.4), Heard(0.24, "strain", 0.25), Heard(0.52, "tick", 0.4), Heard(0.90, "ding", 0.5)],
        MEASURE => &[Heard(0.06, "servo", 0.2), Heard(0.46, "ratchet", 0.3), Heard(0.72, "tick", 0.5)],
        EYES => &[Heard(0.16, "click", 0.3), Heard(0.48, "click", 0.3), Heard(0.80, "aperture", 0.3)],
        TAP => &[Heard(0.24, "knock", 0.5), Heard(0.60, "pulse", 0.4), Heard(0.76, "pulse", 0.4)],
        MOUTH => &[Heard(0.28, "porcelain", 0.3), Heard(0.40, "breath", 0.3)],
        PALM => &[Heard(0.24, "porcelain", 0.3), Heard(0.50, "cloth", 0.2)],
        PUNCH => &[Heard(0.12, "ratchet", 0.4), Heard(0.34, "stamp", 0.6), Heard(0.40, "bell", 0.35)],
        WIRE => &[Heard(0.46, "click", 0.3), Heard(0.56, "wire_twist", 0.5), Heard(0.82, "snip", 0.4)],
        TIDY => &[Heard(0.34, "cloth", 0.4), Heard(0.60, "cloth", 0.3)],
        WAIT => &[Heard(0.4, "breath", 0.3)],
        OPEN => &[Heard(0.10, "ding", 0.6), Heard(0.24, "iris", 0.8), Heard(0.80, "breath", 0.4)],
        LOWER => &[Heard(0.02, "chain_taut", 0.3), Heard(0.10, "strain", 0.3), Heard(0.64, "porcelain", 0.25), Heard(0.96, "clamp", 0.35)],
        RISE => &[Heard(0.05, "servo", 0.3), Heard(0.68, "iris", 0.7), Heard(0.92, "thud", 0.4)],
        WIPE => &[Heard(0.14, "cloth", 0.3), Heard(0.34, "wipe", 0.4), Heard(0.56, "wipe", 0.4), Heard(0.92, "cloth", 0.3)],
        DOWN => &[Heard(0.05, "servo", 0.3), Heard(0.42, "vertebra", 0.4), Heard(0.58, "vertebra", 0.4), Heard(0.70, "vertebra", 0.4)],
        BACK => &[Heard(0.10, "cloth", 0.3), Heard(0.90, "porcelain", 0.3)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::WEIGH_CRADLE,
    draw: frame,
    calls: "the cradle",
    says: "It weighs whoever is brought, and measures them, and ties a number to them. It is very polite.",
    ways: &[
        Way { calls: "weigh and take in", says: "Weighed, measured, numbered, and down through the floor. It holds their hand.", plan: take_in },
        Way { calls: "only weigh", says: "The same, and then they are handed back. They have a number now.", plan: only_weigh },
        Way { calls: "look it over", says: "It takes longer over them. It opens their mouth, and turns their hands over.", plan: look_over },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("clockwork", 0.3)),
    places: 0,
    ports: &[Port { at: [0.0, 52.0, -50.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, -60.0, 0.0], way: [0.0, -1.0, 0.0] }],
    solid: &[[-48.0, 0.0, 2.0, -31.0, 134.0, 42.0], [31.0, 0.0, 2.0, 48.0, 134.0, 42.0], [-31.0, 0.0, 26.0, 31.0, 134.0, 42.0], [-41.0, 0.0, -41.0, 41.0, 4.0, 26.0]],
}];
