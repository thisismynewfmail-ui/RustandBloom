//! Where it is decided what becomes of them.
//!
//! It is a room, and a round one, as far as anything there is round. The rail goes through the middle of it. On the floor there is a ring of track, and on that
//! stand three who go round whoever hangs there: each on one foot, bent, under a cape of oilcloth that somebody put over the works to keep the dust out.
//! One listens. It has hammers no longer than a finger, and an ear trumpet. One takes hold. One looks. They have done this for so long that they no
//! longer do it one after the other, and when they come to the rail they bow, for it is low.
//!
//! Round the walls stands what they report to: dials, a drum with a pen, a counting frame, and an organ with a pipe for every part there is of anybody. For each
//! part five steps of light. One can see it coming. Then they put their heads together, close over whoever it is, and one hears that something is said. Then
//! nothing at all happens, for as long as it takes. Then the bell.
//!
//! There is a mirror, hung so that whoever is in the middle can see the organ too. Nobody needs it for the work.

use super::shapes::{Skin, OILED};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const COME: u8 = 1;
const CIRCLE: u8 = 2;
const TAP: u8 = 3;
const PINCH: u8 = 4;
const LOOK: u8 = 5;
const LOOK2: u8 = 6;
const PLAY: u8 = 7;
const GRADE: u8 = 8;
const CONFER: u8 = 9;
const DOUBT: u8 = 10;
const HUSH: u8 = 11;
const TELL: u8 = 12;
const PRINT: u8 = 13;
const PART: u8 = 14;
const GLANCE: u8 = 15;

// ---- the joints. The three first: the one that listens, the one that takes hold, the one that looks
const WALK: [u8; 3] = [1, 2, 3];
const STOOP: [u8; 3] = [4, 5, 6];
const CAPE: [u8; 3] = [7, 8, 9];
const NECK: [[u8; 3]; 3] = [[10, 11, 12], [13, 14, 15], [16, 17, 18]];
const HAMMER: [u8; 3] = [20, 21, 22];
const JAW: [u8; 2] = [24, 25];
const PINS: u8 = 26;
const LID: [u8; 2] = [27, 28];
const LOUPE: u8 = 29;
const COMB: u8 = 30;
/// Overhead: what goes round as they go round.
const ORBIT: [u8; 3] = [31, 32, 33];
/// The light in the pipes, in the order of `Seat::ALL`.
const PIPE: [u8; 6] = [34, 35, 36, 37, 38, 39];
const BLADE: [u8; 3] = [40, 41, 42];
const BELL: u8 = 43;
const TONGUE: u8 = 44;
const STAMP: u8 = 45;
const BLOCK: u8 = 46;
const PRISM: u8 = 47;
const PINION: u8 = 48;
const BEAD: [u8; 4] = [50, 51, 52, 53];
const DRUM: u8 = 54;
const PEN: [u8; 3] = [55, 56, 57];
const NEEDLE: [u8; 8] = [60, 61, 62, 63, 64, 65, 66, 67];

/// How far out they go round. (Whoever is next on the rail hangs eighty out, and is not to be brushed against.)
const ROUND: f32 = 58.0;
/// Where they stand when there is nobody there: degrees from the front, to the right.
const PARK: [f32; 3] = [-33.0, 153.0, 206.0];
const SHOULDER: f32 = 112.0;
/// What the arm with the stamp turns in; and which way it points until it is wanted: out over the heads of whoever is looking on.
const HINGE: Vec3 = Vec3::new(0.0, 158.0, -51.0);
const REST: Vec3 = Vec3::new(0.0, 0.06, -0.998);

/// A place in a ring round the middle, and which way is out from there: 0 degrees is in front, 90 to the right. What stands there looks inward.
#[derive(Clone, Copy)]
struct Spot {
    o: Vec3,
    side: Vec3,
    out: Vec3,
    turn: f32,
}
impl Spot {
    fn at(a: f32, r: f32) -> Spot {
        let (s, c) = a.to_radians().sin_cos();
        let out = Vec3::new(s, 0.0, -c);
        Spot { o: out * r, side: Vec3::new(-c, 0.0, -s), out, turn: 180.0 - a }
    }
    /// So far to the side, so high, and so far outward.
    fn v(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + self.side * x + Vec3::Y * y + self.out * z
    }
    fn p(&self, x: f32, y: f32, z: f32) -> [f32; 3] {
        self.v(x, y, z).to_array()
    }
    fn line(&self, v: &[[f32; 3]]) -> Vec<[f32; 3]> {
        v.iter().map(|[x, y, z]| self.p(*x, *y, *z)).collect()
    }
    /// A box, by the middle of its foot.
    #[allow(clippy::too_many_arguments)]
    fn b(&self, m: &mut M, [x, y, z]: [f32; 3], [w, h, d]: [f32; 3], t: &str, c: Rgb) {
        let o = self.v(x, y + h * 0.5, z);
        m.r(o.x, o.y, o.z, w, h, d, [0.0, self.turn, 0.0], t, c);
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let brass = if s.tier == 0 { ("rust_plate", W) } else { ("brass", OILED) };
    // ---- the floor: a dial, let into it, with the ring of track where the figures would be
    let disc = |m: &mut M, r0: f32, r1: f32, y: f32, t: &str, c: Rgb| m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[r1, y], [r0, y]], 20, t, c);
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[74.0, 0.0], [74.0, 1.2], [66.0, 1.2]], 20, "steel_dark", W);
    disc(m, 50.0, 66.0, 1.0, "scorched", W);
    disc(m, 28.0, 50.0, 1.0, k.plate, k.coat.scale(0.8));
    disc(m, 0.1, 28.0, 1.0, "scorched", hx(0xC8C0B8));
    for r in [ROUND - 4.0, ROUND + 4.0] {
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[r + 0.8, 1.0], [r + 0.8, 2.2], [r - 0.8, 2.2], [r - 0.8, 1.0]], 20, "brushed", W);
    }
    disc(m, ROUND - 2.0, ROUND + 2.0, 1.4, "ribbed", W);
    for i in 0..12 {
        let q = Spot::at(i as f32 * 30.0, 0.0);
        let w = if i % 3 == 0 { 1.4 } else { 0.7 };
        flat(m, [q.v(w, 1.15, 49.0), q.v(w, 1.15, 30.0), q.v(-w, 1.15, 30.0), q.v(-w, 1.15, 49.0)], brass.0, brass.1);
    }

    // ---- four pillars, and what they carry: ribs that meet over the middle, a ring of lamps, and the works
    for (n, a) in [45.0f32, 135.0, 225.0, 315.0].into_iter().enumerate() {
        let q = Spot::at(a, 137.0);
        m.taper(q.p(0.0, 0.0, 0.0), q.p(0.0, 16.0, 0.0), [25.0, 25.0], [17.0, 17.0], 45.0 - q.turn, k.plate, k.coat);
        m.horn(&q.line(&[[0.0, 12.0, 1.0], [0.0, 26.0, 1.0], [0.0, 66.0, 1.0], [0.0, 106.0, 1.0], [0.0, 120.0, 1.0]]), &[7.6, 5.4, 4.6, 5.6, 7.8], 7, k.bone, k.tint.scale(1.0 - 0.05 * n as f32));
        m.horn(&q.line(&[[-8.0, 8.0, -3.0], [-9.0, 60.0, -4.0], [-6.0, 112.0, -6.0], [-3.0, 150.0, -22.0]]), &[2.2, 1.9, 1.9, 1.5], 6, k.bone, k.tint.scale(0.9));
        m.gut(&q.line(&[[8.0, 6.0, -2.0], [10.0, 44.0, -3.0], [6.0, 84.0, -6.0], [9.0, 118.0, -7.0], [4.0, 150.0, -24.0], [2.0, 170.0, -56.0]]), 2.3, k.hose, hx(0x70727C));
        for y in [40.0, 96.0] {
            m.round(q.p(0.0, y, -1.0), q.p(0.0, y + 6.0, -1.0), 9.4, 9.0, 7, k.joint, W);
        }
        for (i, [y0, y1, z]) in [[14.0, 41.0, -6.2], [46.0, 97.0, -6.0], [14.0, 41.0, 7.8], [46.0, 97.0, 7.4]].into_iter().enumerate() {
            m.taper(q.p(0.0, y0, z), q.p(0.0, y1, z + z.signum() * 0.8), [13.0, 3.0], [11.0, 1.8], -q.turn, k.plate, k.coat.scale(1.0 - 0.07 * (i % 2) as f32));
        }
        // the rib, up and over
        m.horn(&q.line(&[[0.0, 116.0, 1.0], [0.0, 140.0, -7.0], [0.0, 160.0, -28.0], [0.0, 174.0, -60.0], [0.0, 181.0, -96.0], [0.0, 182.0, -124.0]]), &[6.6, 5.6, 4.8, 4.4, 4.2, 5.2], 7, k.bone, k.tint);
        m.horn(&[q.p(0.0, 176.0, 60.0 - 137.0), q.p(0.0, 157.0, 60.0 - 137.0)], &[1.5], 6, k.joint, W);
    }
    m.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[16.0, 178.0], [17.0, 184.0], [12.0, 188.0], [5.0, 189.6], [0.0, 190.0]], 12, k.plate, k.coat);
    m.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[7.6, 154.6], [9.0, 156.0], [9.0, 180.0], [16.0, 180.0]], 12, "brushed", OILED);
    m.glow = on;
    m.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.05, 153.0], [5.0, 153.6], [7.6, 155.0]], 10, if on { "lamp_warm" } else { "glass_dark" }, if on { hx(0xFFF0D0) } else { W });
    m.glow = false;
    m.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[64.0, 152.0], [64.0, 156.6], [56.0, 156.6], [56.0, 152.0], [64.0, 152.0]], 20, k.joint, W);
    for i in 0..12 {
        let q = Spot::at(i as f32 * 30.0 + 15.0, 60.0);
        if on {
            m.glow = true;
            q.b(m, [0.0, 149.4, 0.0], [5.0, 2.6, 3.0], "lamp_white", if k.kuro { hx(0xC8F0FF) } else { hx(0xFFF0D0) });
            m.glow = false;
        } else {
            q.b(m, [0.0, 149.4, 0.0], [5.0, 2.6, 3.0], "glass_dark", W);
        }
    }
    // (what goes round up there does it as they do, one ring over the other: a hand that points to where each of them is, and on the other end a ball. The higher
    // the longer, and what hangs from one hangs outside the reach of the next, for the three of them do not wait for one another)
    for (i, id) in ORBIT.into_iter().enumerate() {
        let q = Spot::at(PARK[i], 0.0);
        let y = 173.0 - i as f32 * 3.6;
        let [hand, far, r] = [[49.0, 43.4, 5.0], [37.0, 31.4, 4.4], [26.0, 20.6, 3.6]][i];
        m.joint(id, [0.0, y, 0.0], |m| {
            m.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[13.4, y - 1.6], [13.4, y + 1.6], [9.4, y + 1.6], [9.4, y - 1.6], [13.4, y - 1.6]], 14, brass.0, brass.1);
            m.taper(q.p(0.0, y, 12.0), q.p(0.0, y, hand - 9.0), [1.4, 2.6], [1.0, 1.6], 0.0, brass.0, brass.1);
            m.taper(q.p(0.0, y, hand - 10.0), q.p(0.0, y, hand), [1.0, 5.4], [0.5, 0.3], 0.0, brass.0, brass.1.scale(1.1));
            m.horn(&[q.p(0.0, y, -12.0), q.p(0.0, y, -far), q.p(0.0, y - 2.6, -far)], &[0.9, 0.9, 0.7], 6, brass.0, brass.1);
            m.lathe(q.p(0.0, y - 1.6 - r, -far), [0.0, 1.0, 0.0], &[[0.0, -r], [r * 0.7, -r * 0.7], [r, 0.0], [r * 0.7, r * 0.7], [0.0, r]], 10, brass.0, brass.1);
        });
    }
    organ(m, &k, brass, on, s);
    semaphore(m, &k, brass, on);
    dials(m, &k, brass);
    drum(m, &k, brass, s);
    abacus(m, &k);
    desk(m, &k, brass, on);
    // ---- the stamp, on an arm that sticks out over everybody's heads as long as nobody needs it
    let [_, hy, hz] = HINGE.to_array();
    m.joint(STAMP, HINGE.to_array(), |m| {
        let at = |d: f32, y: f32| (HINGE + REST * d + Vec3::Y * y).to_array();
        m.horn(&[[-5.0, hy, hz], [8.0, hy, hz]], &[3.4], 9, k.joint, W);
        m.cog([7.4, hy, hz], [1.0, 0.0, 0.0], 5.6, 2.0, 14, brass.0, brass.1);
        m.horn(&[at(0.0, 0.0), at(6.0, 0.0), at(14.0, 0.0), at(35.0, 0.0), at(41.0, 0.0)], &[3.2, 3.9, 2.9, 2.5, 3.4], 7, k.bone, k.tint);
        m.taper(at(6.0, 2.5), at(34.0, 1.9), [4.6, 2.2], [2.8, 1.6], 0.0, k.plate, k.coat);
        m.taper(at(9.0, -2.7), at(37.0, -1.9), [3.6, 2.0], [2.4, 1.4], 0.0, k.plate, k.coat.scale(0.9));
        m.hose(at(4.0, -3.0), at(41.0, -3.0), 4.0, 0.8, "cable_red", W);
        m.round(at(-7.4, 0.0), at(-2.6, 0.0), 3.4, 3.4, 9, "cast_iron", W);
        m.joint(BLOCK, at(46.0, 0.0), |m| {
            // (what is in the sleeve comes out as far as it is wanted)
            m.horn(&[at(-4.0, 0.0), at(50.0, 0.0)], &[1.2], 6, "brushed", W);
            let [_, wy, wz] = at(51.0, 0.0);
            m.horn(&[[-3.2, wy, wz], [3.2, wy, wz]], &[2.0], 8, k.joint, W);
            m.joint(PRISM, at(51.0, 0.0), |m| {
                m.lathe(at(51.0, 0.0), REST.to_array(), &[[0.0, 0.0], [3.4, 0.4], [4.4, 3.0], [3.0, 5.4], [6.4, 7.0], [6.8, 11.0], [6.0, 11.8]], 10, brass.0, brass.1);
                m.lathe(at(51.0, 0.0), REST.to_array(), &[[6.0, 11.4], [0.05, 11.5]], 10, "velvet", hx(0x5A1828));
                for i in 0..3 {
                    let (s, c) = (i as f32 / 3.0 * TAU).sin_cos();
                    let [_, y0, z0] = at(62.2, c * 1.4);
                    let [_, y1, z1] = at(62.6, c * 4.6);
                    m.taper([s * 1.4, y0, z0], [s * 4.6, y1, z1], [1.6, 1.4], [2.2, 1.4], 0.0, "velvet", hx(0x8A2030));
                }
            });
        });
    });
    // what it hangs in, on the inside of the ring; and what turns it
    for x in LR {
        m.taper([x * 4.4, 155.0, -60.0], [x * 4.4, hy, hz], [2.4, 7.0], [2.0, 6.0], 0.0, k.plate, k.coat);
    }
    m.joint(PINION, [7.4, hy, hz - 8.6], |m| m.cog([7.4, hy, hz - 8.6], [1.0, 0.0, 0.0], 2.4, 2.0, 7, "steel", W));
    m.round([8.8, hy, hz - 8.6], [16.0, hy, hz - 8.6], 3.4, 3.0, 9, k.plate, k.coat);
    m.taper([12.0, 154.0, hz - 9.0], [12.0, hy - 1.0, hz - 8.6], [6.0, 6.0], [5.0, 4.0], 0.0, k.joint, W);
    // ---- and the mirror
    let (o, n) = (Vec3::new(-30.0, 128.0, -66.0), Vec3::new(0.30, -0.30, 0.90).normalize());
    let y = n.cross(Vec3::Y.cross(n).normalize());
    m.lathe(o.to_array(), n.to_array(), &[[8.6, -1.4], [10.6, -0.6], [10.6, 0.8], [9.0, 1.0]], 12, brass.0, brass.1);
    m.lathe(o.to_array(), n.to_array(), &[[9.2, 0.6], [0.05, 0.6]], 12, "glass_frost", hx(0xC0D4DC));
    m.horn(&[(o + y * 9.0 - n).to_array(), (o + y * 18.0 - n * 6.0).to_array(), [-40.0, 154.0, -45.0]], &[0.9, 0.8, 1.2], 5, k.joint, W);
    for i in 0..3 {
        figure(m, i, &k, brass, on);
    }
}

// ---------------------------------------------------------------------------------------- what stands round the walls

/// A pipe to every part there is of anybody, in the order of `Seat::ALL`: where it stands (degrees from the back), and how high a step of it is.
const COLUMN: [[f32; 2]; 6] = [[17.0, 9.0], [-17.0, 13.0], [27.0, 10.6], [-27.0, 10.6], [37.0, 12.0], [-37.0, 12.0]];
const SILL: f32 = 36.0;
fn organ(m: &mut M, k: &Skin, brass: (&str, Rgb), on: bool, s: &Look) {
    for (n, [a, step]) in COLUMN.into_iter().enumerate() {
        let q = Spot::at(180.0 + a, 101.0);
        let h = step * 5.0;
        // what it stands on: drawers, for everybody who has been here is in there on a card
        q.b(m, [0.0, 0.0, 3.0], [18.4, 17.0, 15.0], k.plate, k.coat);
        q.b(m, [0.0, 17.0, 2.0], [18.0, 1.4, 17.0], k.joint, W);
        for i in 0..2 {
            for j in 0..2 {
                let (x, y) = (-4.3 + i as f32 * 8.6, 1.6 + j as f32 * 7.6);
                let out = if s.h(400 + (n * 4 + i * 2 + j) as i64) > 0.8 { 3.4 } else { 0.0 };
                let f = -5.0 - out;
                let v = |a: f32, b: f32, z: f32| q.v(x + a, y + b, z);
                if out > 0.0 {
                    q.b(m, [x, y, -4.6 - out * 0.5], [7.8, 6.6, out], if s.tier == 0 { "rust_plate" } else { "steel" }, hx(0xA8A49C));
                }
                flat(m, [v(3.8, 6.6, f), v(3.8, 0.0, f), v(-3.8, 0.0, f), v(-3.8, 6.6, f)], if s.tier == 0 { "rust_plate" } else { "steel" }, hx(0xA8A49C));
                flat(m, [v(2.2, 5.2, f - 0.1), v(2.2, 2.8, f - 0.1), v(-2.2, 2.8, f - 0.1), v(-2.2, 5.2, f - 0.1)], "paper", W);
            }
        }
        // the pipe itself, its foot, its lip, and as much of it as is cut away for one to see how far it is lit
        m.horn(&q.line(&[[0.0, 18.0, 1.0], [0.0, 25.0, 0.0], [0.0, SILL + h + 7.0, 0.0], [0.0, SILL + h + 9.0 + 2.0 * step, 0.0]]), &[2.0, 6.2, 6.2, 6.0], 8, brass.0, brass.1);
        m.taper(q.p(0.0, 25.4, -5.0), q.p(0.0, 32.4, -6.8), [8.4, 1.6], [6.4, 0.7], 0.0, brass.0, brass.1.scale(1.08));
        q.b(m, [0.0, SILL - 0.6, -5.4], [7.2, h + 1.2, 2.2], "glass_dark", hx(0x707078));
        m.joint(PIPE[n], q.p(0.0, SILL, -6.4), |m| {
            m.glow = on;
            q.b(m, [0.0, SILL, -6.4], [5.0, h, 0.8], if on { "lamp_warm" } else { "glass_dark" }, if k.kuro { hx(0x80F0FF) } else { hx(0xFFB860) });
            m.glow = false;
        });
        for x in LR {
            q.b(m, [x * 3.7, SILL - 1.0, -6.4], [1.4, h + 2.0, 2.4], brass.0, brass.1.scale(0.92));
        }
        for i in 0..6 {
            let v = |x: f32, y: f32, z: f32| q.v(x, SILL + i as f32 * step + y, z);
            flat(m, [v(3.6, 0.8, -7.7), v(3.6, -0.8, -7.7), v(-3.6, -0.8, -7.7), v(-3.6, 0.8, -7.7)], brass.0, brass.1);
            flat(m, [v(3.6, 0.8, -6.6), v(3.6, 0.8, -7.7), v(-3.6, 0.8, -7.7), v(-3.6, 0.8, -6.6)], brass.0, brass.1.scale(1.1));
        }
        // and which part that is: a little man out of enamel, and one piece of him is red
        let y = SILL + h + 10.0;
        q.b(m, [0.0, y, -6.6], [9.4, 13.0, 0.9], "plaster_cream", hx(0xE8E0D0));
        for (j, [x, dy, w, hh]) in [[0.0f32, 9.2, 2.6, 2.6], [0.0, 4.9, 3.0, 4.1], [2.4, 4.7, 1.1, 4.2], [-2.4, 4.7, 1.1, 4.2], [0.85, 0.7, 1.3, 4.0], [-0.85, 0.7, 1.3, 4.0]].into_iter().enumerate() {
            let (c, t) = if j == n { (hx(0xE04030), "plaster_red") } else { (hx(0x505058), "steel_dark") };
            let v = |a: f32, b: f32| q.v(x + a * w * 0.5, y + dy + b * hh, -7.15);
            flat(m, [v(1.0, 1.0), v(1.0, 0.0), v(-1.0, 0.0), v(-1.0, 1.0)], t, c);
        }
    }
    // behind them the rest of it, that never sounds
    for i in 0..10 {
        let a = 180.0 + (i as f32 - 4.5) * 8.8;
        let h = 112.0 + 26.0 * ((i as f32 - 4.5) * 0.5).cos() + 5.0 * s.h(430 + i as i64);
        m.horn(&Spot::at(a, 109.0).line(&[[0.0, 14.0, 0.0], [0.0, h, 0.0]]), &[2.9], 6, if i % 2 == 0 { "blued" } else { brass.0 }, brass.1.scale(0.72));
    }
}
/// The bell, and over it the arms: whole, in pieces, down.
fn semaphore(m: &mut M, k: &Skin, brass: (&str, Rgb), on: bool) {
    let q = Spot::at(180.0, 106.0);
    m.taper(q.p(0.0, 0.0, 0.0), q.p(0.0, 60.0, 0.0), [20.0, 15.0], [14.0, 11.0], 0.0, k.plate, k.coat);
    m.spine(q.p(0.0, 58.0, 0.0), q.p(0.0, 128.0, 1.0), 6, 7.8, [0.0, 0.0, -1.0], 0.0, k.bone, k.tint);
    for x in LR {
        m.horn(&q.line(&[[x * 2.6, 124.0, 1.0], [x * 2.0, 189.0, 1.0]]), &[1.3, 1.0], 6, k.joint, W);
    }
    for i in 0..5 {
        let y = 130.0 + i as f32 * 12.0;
        m.taper(q.p(-2.6, y, 1.0), q.p(2.4, y + 9.0, 1.0), [0.9, 0.9], [0.9, 0.9], 0.0, k.joint, W);
    }
    // how sure it is of all this
    dial(m, &q, [0.0, 44.0, -9.0], 7.6, NEEDLE[7], brass);
    for x in LR {
        m.horn(&q.line(&[[x * 8.0, 58.0, -2.0], [x * 11.4, 74.0, -3.0], [x * 10.0, 88.0, -5.0], [0.0, 95.4, -6.0]]), &[2.6, 1.6, 2.0, 1.6], 7, k.bone, k.tint.scale(0.94));
    }
    m.joint(BELL, q.p(0.0, 93.0, -6.0), |m| {
        m.horn(&[q.p(0.0, 94.0, -6.0), q.p(0.0, 88.0, -6.0)], &[1.0], 6, k.joint, W);
        m.lathe(q.p(0.0, 71.0, -6.0), [0.0, 1.0, 0.0], &[[7.8, 0.0], [6.6, 2.4], [5.4, 8.0], [4.6, 14.0], [2.4, 17.4], [0.0, 18.0]], 11, brass.0, brass.1.scale(1.1));
        m.lathe(q.p(0.0, 71.0, -6.0), [0.0, 1.0, 0.0], &[[0.1, 14.0], [4.6, 12.0], [6.8, 0.0], [7.8, 0.0]], 11, "cast_black", W);
        m.joint(TONGUE, q.p(0.0, 86.0, -6.0), |m| m.horn(&[q.p(0.0, 86.0, -6.0), q.p(0.0, 73.0, -6.0), q.p(0.0, 70.0, -6.0)], &[0.5, 0.8, 1.8], 6, k.joint, W));
    });
    for (i, id) in BLADE.into_iter().enumerate() {
        let y = 181.0 - i as f32 * 17.0;
        let l = 42.0 - i as f32 * 3.0;
        let c = [hx(0xE8E0C8), hx(0xD8A040), hx(0xD04030)][i];
        q.b(m, [-8.4, y - 3.0, -2.0], [5.4, 6.4, 5.0], "steel_dark", W);
        if on {
            m.glow = true;
            q.b(m, [-8.4, y - 1.8, -4.6], [3.6, 4.0, 0.6], "lamp_white", c);
            m.glow = false;
        }
        m.joint(id, q.p(0.0, y, -4.0), |m| {
            m.round(q.p(0.0, y, -1.0), q.p(0.0, y, -7.0), 3.0, 2.6, 8, k.joint, W);
            m.taper(q.p(2.0, y, -5.4), q.p(l, y, -5.4), [4.0, 1.2], [6.4, 1.0], 0.0, "plaster_white", c);
            m.taper(q.p(l * 0.52, y, -5.4), q.p(l * 0.66, y, -5.4), [5.2, 1.5], [5.6, 1.5], 0.0, "steel_dark", W);
            // (what covers the lamp as long as it is not that)
            q.b(m, [-8.4, y - 3.0, -6.0], [6.0, 6.6, 0.8], k.plate, k.coat);
            m.taper(q.p(-2.0, y, -6.0), q.p(-6.0, y, -6.0), [2.4, 1.0], [2.0, 1.0], 0.0, k.joint, W);
            // and on the end of it, for whoever cannot read colours, a man; a man in pieces; what is left of a man
            let man: &[[f32; 4]] = match i {
                0 => &[[0.0, 9.0, 3.4, 3.4], [0.0, 2.6, 4.2, 6.0], [3.3, 2.8, 1.5, 5.8], [-3.3, 2.8, 1.5, 5.8], [1.2, -4.0, 1.8, 6.4], [-1.2, -4.0, 1.8, 6.4]],
                1 => &[[0.0, 11.0, 3.4, 3.4], [0.0, 2.6, 4.2, 6.0], [6.2, 4.0, 1.5, 5.8], [-6.2, 4.0, 1.5, 5.8], [2.8, -7.2, 1.8, 6.4], [-2.8, -7.2, 1.8, 6.4]],
                _ => &[[0.0, -4.6, 8.6, 8.6]],
            };
            for [x, dy, w, h] in man {
                q.b(m, [l + 5.0 + x, y + dy, -5.4], [*w, *h, 1.2], if i == 2 { "crushed" } else { brass.0 }, if i == 2 { W } else { brass.1.scale(1.15) });
            }
            m.horn(&[q.p(l - 1.0, y, -5.4), q.p(l + 5.0, y, -5.4)], &[0.8], 5, k.joint, W);
        });
    }
}
/// Something round with an enamel face and a pointer. It looks to the middle, and the pointer goes straight up as it is drawn.
fn dial(m: &mut M, q: &Spot, [x, y, z]: [f32; 3], r: f32, needle: u8, brass: (&str, Rgb)) {
    let f = (-q.out).to_array();
    m.lathe(q.p(x, y, z), f, &[[r * 0.6, -r * 0.6], [r * 1.18, r * 0.1], [r * 0.98, r * 0.14]], 10, brass.0, brass.1);
    m.lathe(q.p(x, y, z), f, &[[r * 1.0, 0.0], [0.05, 0.02]], 10, "plaster_white", hx(0xF4ECDC));
    for i in 0..7 {
        let a = (i as f32 * 40.0 - 120.0f32).to_radians();
        let (s, c) = a.sin_cos();
        let v = |d: f32, w: f32| q.v(x - s * r * d + c * w * r, y + c * r * d + s * w * r, z - r * 0.05);
        flat(m, [v(0.86, 0.035), v(0.62, 0.035), v(0.62, -0.035), v(0.86, -0.035)], if i > 4 { "plaster_red" } else { "steel_dark" }, W);
    }
    m.joint(needle, q.p(x, y, z - r * 0.1), |m| {
        m.taper(q.p(x, y - r * 0.2, z - r * 0.1), q.p(x, y + r * 0.76, z - r * 0.1), [r * 0.13, r * 0.05], [r * 0.05, r * 0.05], q.turn, "plaster_red", hx(0xE0D0D0));
        m.round(q.p(x, y, z), q.p(x, y, z - r * 0.18), r * 0.13, r * 0.1, 6, brass.0, brass.1);
    });
}
/// Seven dials on a back of its own, as fruit is trained along a wall.
fn dials(m: &mut M, k: &Skin, brass: (&str, Rgb)) {
    let q = Spot::at(118.0, 101.0);
    m.taper(q.p(0.0, 0.0, 1.0), q.p(0.0, 12.0, 2.0), [40.0, 18.0], [28.0, 11.0], 0.0 - q.turn, k.plate, k.coat);
    m.spine(q.p(0.0, 10.0, 3.0), q.p(0.0, 104.0, 1.0), 8, 8.0, (-q.out).to_array(), 5.0, k.bone, k.tint);
    const AT: [[f32; 4]; 7] = [[0.0, 66.0, -10.0, 9.6], [-17.0, 44.0, -7.0, 5.6], [17.0, 42.0, -7.0, 5.6], [-19.0, 64.0, -6.0, 5.0], [19.0, 66.0, -6.0, 5.0], [-14.0, 86.0, -6.0, 5.4], [14.0, 88.0, -6.0, 5.4]];
    for (i, [x, y, z, r]) in AT.into_iter().enumerate() {
        let up = if i == 0 { 0.0 } else { 7.0 };
        m.horn(&q.line(&[[x * 0.08, y + up, 0.0], [x * 0.55, y + up + 1.0, 1.0 + z * 0.1], [x, y + up * 0.5, z + 4.6], [x, y, z + 2.0]]), &[2.4, 2.0, 1.7, 1.5], 6, k.bone, k.tint.scale(0.94));
        dial(m, &q, [x, y, z], r, NEEDLE[i], brass);
        if i % 2 == 1 {
            m.gut(&q.line(&[[x, y - 3.0, z + 3.0], [x * 1.1, y - 16.0, z + 6.0], [x * 0.5, y * 0.4, 5.0], [x * 0.7, 6.0, 5.0]]), 1.0, if i == 3 { "cable_red" } else { "cable_black" }, W);
        }
    }
    m.round(q.p(0.0, 104.0, -1.0), q.p(0.0, 110.0, -2.0), 4.0, 1.4, 8, brass.0, brass.1);
}
/// A drum with paper on it, three pens, and what has come off it since this morning.
fn drum(m: &mut M, k: &Skin, brass: (&str, Rgb), s: &Look) {
    let q = Spot::at(242.0, 101.0);
    for x in LR {
        // (its legs are an insect's, and it has four)
        for z in LR {
            m.horn(&q.line(&[[x * 16.0, 34.0, z * 3.0 + 2.0], [x * 21.0, 20.0, z * 9.0 + 2.0], [x * 19.0, 0.0, z * 11.0 + 2.0]]), &[2.6, 1.8, 1.0], 6, k.bone, k.tint);
        }
        m.taper(q.p(x * 16.0, 32.0, 2.0), q.p(x * 16.0, 54.0, 0.0), [5.0, 10.0], [3.4, 6.0], -q.turn, k.plate, k.coat);
        m.round(q.p(x * 14.4, 52.0, 0.0), q.p(x * 18.6, 52.0, 0.0), 2.6, 2.2, 8, brass.0, brass.1);
        m.horn(&q.line(&[[x * 16.0, 54.0, 0.0], [x * 15.0, 66.0, -2.0]]), &[1.3, 1.0], 6, k.joint, W);
    }
    m.taper(q.p(-18.0, 33.0, 2.0), q.p(18.0, 33.0, 2.0), [5.0, 11.0], [5.0, 11.0], 0.0, k.joint, W);
    let ax = |x: f32, y: f32, z: f32| q.p(x, y, z);
    m.joint(DRUM, ax(0.0, 52.0, 0.0), |m| {
        m.horn(&[ax(-13.6, 52.0, 0.0), ax(13.6, 52.0, 0.0)], &[9.0], 12, "paper", hx(0xF0E8D8));
        for x in LR {
            m.round(ax(x * 13.0, 52.0, 0.0), ax(x * 14.4, 52.0, 0.0), 9.8, 9.8, 12, brass.0, brass.1);
        }
        m.taper(ax(15.0, 52.0, 0.0), ax(15.0, 61.0, 0.0), [1.4, 2.0], [1.2, 1.6], 0.0, brass.0, brass.1);
    });
    m.horn(&[ax(-15.0, 66.0, -2.0), ax(15.0, 66.0, -2.0)], &[1.1], 6, "brushed", W);
    for (i, id) in PEN.into_iter().enumerate() {
        let x = -8.0 + 8.0 * i as f32;
        m.joint(id, ax(x, 66.0, -2.0), |m| {
            m.horn(&[ax(x, 66.0, -2.0), ax(x, 63.6, -7.4), ax(x, 58.0, -8.2)], &[0.9, 0.6, 0.2], 5, "brushed", W);
            m.round(ax(x, 65.4, -4.0), ax(x, 62.6, -6.6), 1.4, 1.2, 6, "glass_dark", [hx(0x8060C0), hx(0xC04040), hx(0x505860)][i]);
        });
    }
    // it runs down in front, and lies there in folds
    let w = 12.4;
    let line = [[49.0, -8.6], [36.0, -9.6], [16.0, -10.6], [6.0, -13.0], [4.0, -19.0], [5.4, -11.0], [2.4, -18.0], [3.6, -8.0], [0.8, -21.0], [1.0, -7.0]];
    for (i, v) in line.windows(2).enumerate() {
        let lean = if i > 2 { 2.2 * (s.h(450 + i as i64) - 0.5) } else { 0.0 };
        m.film([ax(w + lean, v[0][0], v[0][1]), ax(w - lean, v[1][0], v[1][1]), ax(-w - lean, v[1][0], v[1][1]), ax(-w + lean, v[0][0], v[0][1])], "paper", hx(0xF0E8D8).scale(1.0 - 0.09 * (i % 2) as f32));
    }
    // and behind, rolled up and tied, everybody before
    for i in 0..5 {
        let (x, up) = (-10.0 + (i % 3) as f32 * 11.0 + 1.6 * s.h(460 + i as i64), (i / 3) as f32);
        m.round(q.p(x - 5.4, 37.6 + 3.0 * up, 8.0 + 1.6 * up), q.p(x + 4.6, 37.6 + 3.0 * up, 8.0 + 1.6 * up), 1.7, 1.7, 6, "paper", hx(0xE0D4BC));
    }
}
/// A counting frame, for what they are worth. The beads are knuckles.
fn abacus(m: &mut M, k: &Skin) {
    let q = Spot::at(298.0, 100.0);
    for x in LR {
        m.taper(q.p(x * 21.0, 0.0, 0.0), q.p(x * 21.0, 8.0, 0.0), [9.0, 16.0], [6.0, 8.0], -q.turn, k.plate, k.coat);
        m.horn(&q.line(&[[x * 21.0, 6.0, 0.0], [x * 21.6, 16.0, 0.0], [x * 21.0, 46.0, 0.0], [x * 20.4, 78.0, 0.0], [x * 20.0, 88.0, 0.0]]), &[3.8, 2.3, 2.0, 2.4, 3.4], 6, k.bone, k.tint);
    }
    m.horn(&q.line(&[[-20.0, 87.0, 0.0], [-10.0, 93.0, 0.0], [0.0, 95.0, 0.0], [10.0, 93.0, 0.0], [20.0, 87.0, 0.0]]), &[2.4, 2.0, 1.9, 2.0, 2.4], 7, k.bone, k.tint);
    m.taper(q.p(-20.0, 24.0, 0.0), q.p(20.0, 24.0, 0.0), [2.6, 3.4], [2.6, 3.4], 0.0, k.joint, W);
    for (i, id) in BEAD.into_iter().enumerate() {
        let y = 36.0 + i as f32 * 14.0;
        let c = [hx(0xF0E4CC), hx(0xC8B89C), hx(0x5A4848), hx(0xB04038)][i];
        m.horn(&[q.p(-20.0, y, 0.0), q.p(20.0, y, 0.0)], &[0.45], 4, "brushed", W);
        let bead = |m: &mut M, x: f32| m.horn(&[q.p(x - 1.7, y, 0.0), q.p(x, y, 0.0), q.p(x + 1.7, y, 0.0)], &[1.7, 3.4, 1.7], 6, if i == 2 { "cast_black" } else { "plaster_cream" }, c);
        for j in 0..2 {
            bead(m, -16.4 + j as f32 * 3.7);
        }
        m.joint(id, q.p(-4.0, y, 0.0), |m| {
            for j in 0..2 {
                bead(m, -4.0 + j as f32 * 3.7);
            }
        });
    }
}
/// Where somebody sits who writes it down as well, for the firm does not trust it. Just now there is nobody.
fn desk(m: &mut M, k: &Skin, brass: (&str, Rgb), on: bool) {
    let q = Spot::at(62.0, 101.0);
    for x in LR {
        m.taper(q.p(x * 15.0, 0.0, 1.0), q.p(x * 15.0, 25.0, 0.0), [4.0, 14.0], [3.0, 10.0], -q.turn, k.plate, k.coat);
    }
    q.b(m, [0.0, 25.0, 0.0], [38.0, 2.0, 18.0], "strips", hx(0xB89878));
    q.b(m, [0.0, 27.0, 7.6], [38.0, 7.0, 2.0], "strips", hx(0xA08468));
    // a ledger, open; a pen across it; a mug; a row of stamps; a pair of spectacles; and a photograph, propped against the lamp
    let page = |x0: f32, x1: f32| [q.v(x1, 28.6, 4.6), q.v(x1, 27.4, -6.6), q.v(x0, 27.4, -6.6), q.v(x0, 28.6, 4.6)];
    q.b(m, [0.0, 27.0, -1.0], [19.6, 0.4, 12.4], "leather", hx(0x7A3A34));
    flat(m, page(-9.0, 0.0), "paper", W);
    flat(m, page(0.0, 9.0), "paper", hx(0xE8E0D0));
    m.horn(&[q.p(-3.0, 28.6, -2.0), q.p(5.0, 29.4, 0.6)], &[0.3], 5, "cast_black", W);
    m.round(q.p(-14.0, 27.0, -4.0), q.p(-14.0, 30.6, -4.0), 1.9, 1.9, 8, "plaster_white", W);
    for i in 0..4 {
        m.round(q.p(8.0 + i as f32 * 2.8, 34.0, 7.6), q.p(8.0 + i as f32 * 2.8, 37.6, 7.6), 0.9, 1.1, 6, "strips", hx(0xC09070));
    }
    m.horn(&q.line(&[[-13.0, 27.0, 5.0], [-14.0, 38.0, 6.0], [-10.0, 44.0, 2.0], [-6.0, 42.0, -1.0]]), &[0.9, 0.7, 0.7, 0.8], 5, brass.0, brass.1);
    m.lathe(q.p(-6.0, 38.4, -1.0), [0.0, 1.0, 0.0], &[[4.8, 0.0], [2.4, 3.4], [1.0, 4.6]], 8, "plaster_green", hx(0x70A080));
    if on {
        let o = q.v(-6.0, 38.0, -1.0);
        m.glow(o.x, o.y, o.z, 3.0, 1.6, 3.0, "lamp_warm", hx(0xFFD890));
    }
    m.film([q.p(-1.6, 34.0, 5.6), q.p(-1.8, 28.4, 3.6), q.p(-7.0, 28.2, 3.8), q.p(-6.8, 33.8, 5.8)], "plaster_cream", W);
    flat(m, [q.v(-2.2, 33.2, 5.1), q.v(-2.3, 29.4, 3.7), q.v(-6.4, 29.2, 3.9), q.v(-6.3, 33.0, 5.3)], "masks", hx(0xC8B090));
    for x in [11.6f32, 14.4] {
        m.lathe(q.p(x, 27.4, -3.0), [0.0, 1.0, 0.0], &[[1.2, -0.2], [1.2, 0.2], [0.9, 0.2]], 7, brass.0, brass.1);
    }
    // the stool, and a coat over it
    m.round(q.p(2.0, 17.0, -17.0), q.p(2.0, 19.0, -17.0), 6.0, 6.0, 9, "leather", hx(0xB0948C));
    m.horn(&[q.p(2.0, 0.0, -17.0), q.p(2.0, 2.0, -17.0), q.p(2.0, 17.0, -17.0)], &[5.0, 1.4, 1.4], 7, k.joint, W);
    m.film([q.p(7.6, 19.4, -14.0), q.p(8.6, 5.0, -13.0), q.p(6.0, 3.6, -22.0), q.p(5.6, 19.4, -21.0)], "cloth_twill", hx(0x4A5468));
    m.film([q.p(1.0, 19.6, -13.0), q.p(7.6, 19.4, -14.0), q.p(5.6, 19.4, -21.0), q.p(0.0, 19.6, -20.0)], "cloth_twill", hx(0x546078));
}

// ---------------------------------------------------------------------------------------- the three

/// One of the three. What they have in common: a foot that runs on the ring, a back of vertebrae, a cape, a hood, and a long neck out of that.
fn figure(m: &mut M, i: usize, k: &Skin, brass: (&str, Rgb), on: bool) {
    let q = Spot::at(PARK[i], ROUND);
    let k = *k;
    // (three oilcloths, and none of them was bought for this)
    let cloth = if k.kuro { [hx(0x5C6078), hx(0x6E4268), hx(0x44646C)] } else { [hx(0x767480), hx(0x8E5048), hx(0x66746A)] }[i];
    m.joint(WALK[i], [0.0, 0.0, 0.0], |m| {
        m.taper(q.p(0.0, 2.4, 0.0), q.p(0.0, 8.0, 0.0), [17.0, 14.0], [12.0, 10.0], 90.0 - q.turn, k.plate, k.coat);
        for (x, z) in [(-6.4f32, -4.0f32), (6.4, -4.0), (-6.4, 4.0), (6.4, 4.0)] {
            m.round(q.p(x - 1.2, 3.6, z), q.p(x + 1.2, 3.6, z), 2.4, 2.4, 8, "brushed", OILED);
        }
        m.joint(STOOP[i], q.p(0.0, SHOULDER, 2.0), |m| {
            // shoulders, a collar, and the hood behind that, which is empty
            m.taper(q.p(-10.5, SHOULDER - 3.0, 3.0), q.p(10.5, SHOULDER - 3.0, 3.0), [8.0, 9.0], [8.0, 9.0], 0.0, k.plate, k.coat);
            for x in LR {
                m.round(q.p(x * 9.0, SHOULDER - 2.0, 3.0), q.p(x * 13.6, SHOULDER - 4.0, 3.0), 4.6, 2.8, 8, k.plate, k.coat.scale(0.92));
            }
            hood(m, &q, cloth);
            // (when it stoops, everything under that is pressed together, the back too)
            m.joint(CAPE[i], q.p(0.0, SHOULDER, 2.0), |m| {
                m.spine(q.p(0.0, 7.0, 1.0), q.p(0.0, SHOULDER + 5.0, 0.0), 10, 7.0, q.out.to_array(), 12.0, k.bone, k.tint.scale(1.0 - 0.05 * i as f32));
                cape(m, &q, cloth, i);
            });
            // (both lengths of it are the same, or it would not know which way to bend when it is folded up)
            let (a, b, c) = (q.v(0.0, SHOULDER + 1.0, -4.0), q.v(0.0, SHOULDER + 13.0, -29.0), q.v(0.0, SHOULDER - 9.6, -45.06));
            stalk(m, NECK[i], [a, b, c], q.side, &k, |m| match i {
                0 => ear(m, &q, c, &k, brass),
                1 => hand(m, &q, c, &k, brass),
                _ => eye(m, &q, c, &k, brass, on),
            });
        });
    });
}
/// Oilcloth over the shoulders and down to the ground, open in front; and over that a shorter one, for the seams let the dust through.
fn cape(m: &mut M, q: &Spot, c: Rgb, n: usize) {
    let ring = |[y, w, d]: [f32; 3], i: usize, fold: f32| {
        let a = (-128.0 + i as f32 * 32.0f32).to_radians();
        // (it falls in folds, deeper the lower)
        let r = 1.0 + if i.is_multiple_of(2) { fold } else { -fold };
        q.p(a.sin() * w * r, y, 2.0 + a.cos() * d * r)
    };
    const ROWS: [[f32; 3]; 5] = [[SHOULDER + 1.0, 12.0, 6.0], [SHOULDER - 13.0, 15.6, 12.0], [76.0, 13.4, 15.4], [38.0, 12.8, 13.4], [5.0, 16.6, 15.4]];
    const FOLD: [f32; 5] = [0.0, 0.03, 0.09, 0.13, 0.15];
    for j in 0..4 {
        for i in 0..8 {
            m.film([ring(ROWS[j], i, FOLD[j]), ring(ROWS[j + 1], i, FOLD[j + 1]), ring(ROWS[j + 1], i + 1, FOLD[j + 1]), ring(ROWS[j], i + 1, FOLD[j])], "leather", c.scale(if i % 2 == 0 { 0.92 } else { 0.68 }));
        }
    }
    const OVER: [[f32; 3]; 3] = [[SHOULDER + 2.6, 12.4, 6.6], [SHOULDER - 11.0, 17.0, 13.4], [SHOULDER - 26.0, 17.4, 17.2]];
    for j in 0..2 {
        for i in 0..8 {
            let low = |i: usize| { let mut v = OVER[j + 1]; if j == 1 { v[0] -= [0.0, 5.0, 1.0, 7.0, 2.0, 6.0, 0.0, 4.0, 1.0][(i + n * 2) % 9]; } v };
            m.film([ring(OVER[j], i, 0.0), ring(low(i), i, 0.05), ring(low(i + 1), i + 1, 0.05), ring(OVER[j], i + 1, 0.0)], "leather", c.scale(if i % 2 == 0 { 1.25 } else { 1.0 }));
        }
    }
    // (a patch, and a number in chalk, that says which of them it is; whoever keeps them in order has to call them something)
    let on = |x: f32, y: f32, off: f32, over: bool| {
        let (rows, n): (&[[f32; 3]], usize) = if over { (&OVER, 0) } else { (&ROWS, 1) };
        let j = (0..rows.len() - 1).find(|j| y >= rows[j + 1][0]).unwrap_or(rows.len() - 2);
        let (k, i) = ((rows[j][0] - y) / (rows[j][0] - rows[j + 1][0]), (x as usize).min(7));
        let at = |j: usize, i: usize| Vec3::from(ring(rows[j], i, if n == 1 { FOLD[j] } else if j > 0 { 0.05 } else { 0.0 }));
        let (a, b) = (at(j, i).lerp(at(j + 1, i), k), at(j, i + 1).lerp(at(j + 1, i + 1), k));
        let p = a.lerp(b, x - i as f32);
        (p + (p - q.v(0.0, p.y, 0.0)).normalize_or(q.out) * off).to_array()
    };
    let (x, y) = [(4.12, 50.0), (3.1, 60.0), (5.12, 44.0)][n];
    m.film([on(x + 0.72, y + 8.0, 0.3, false), on(x + 0.76, y - 6.0, 0.3, false), on(x + 0.04, y - 5.0, 0.3, false), on(x, y + 7.0, 0.3, false)], "sailcloth", c.scale(1.7));
    for i in 0..=n {
        let x = 4.2 + i as f32 * 0.16;
        m.film([on(x + 0.06, 97.0, 0.35, true), on(x + 0.03, 90.4, 0.35, true), on(x, 90.4, 0.35, true), on(x + 0.02, 97.0, 0.35, true)], "plaster_white", W);
    }
}
fn hood(m: &mut M, q: &Spot, c: Rgb) {
    let ring = |y: f32, w: f32, d: f32, z: f32, i: usize| {
        let a = (-120.0 + i as f32 * 40.0f32).to_radians();
        q.p(a.sin() * w, y, z + a.cos() * d)
    };
    const ROWS: [[f32; 4]; 4] = [[SHOULDER - 1.0, 12.4, 7.0, 2.0], [SHOULDER + 7.0, 9.6, 7.4, 1.0], [SHOULDER + 13.0, 6.0, 6.0, -1.0], [SHOULDER + 15.6, 1.4, 2.0, -3.0]];
    for w in ROWS.windows(2) {
        for i in 0..6 {
            let (a, b) = (w[0], w[1]);
            m.film([ring(b[0], b[1], b[2], b[3], i), ring(a[0], a[1], a[2], a[3], i), ring(a[0], a[1], a[2], a[3], i + 1), ring(b[0], b[1], b[2], b[3], i + 1)], "leather", c.scale(if i % 2 == 0 { 1.0 } else { 0.84 }));
        }
    }
}
/// A neck: two rows of vertebrae, one on the end of the other, and a hose that is let hang beside them. `side` is what they bend about.
fn stalk(m: &mut M, [a, b, c]: [u8; 3], [p, q, r]: [Vec3; 3], side: Vec3, k: &Skin, head: impl FnOnce(&mut M)) {
    let k = *k;
    let up = |u: Vec3, v: Vec3| { let n = side.cross(v - u).normalize_or(Vec3::Y); (if n.y < 0.0 { -n } else { n }).to_array() };
    let ax = |v: Vec3, l: f32| [(v - side * l).to_array(), (v + side * l).to_array()];
    m.joint(a, p.to_array(), |m| {
        m.horn(&ax(p, 4.6), &[3.6], 8, k.joint, W);
        m.spine(p.to_array(), q.to_array(), 5, 4.0, up(p, q), 2.4, k.bone, k.tint);
        m.hose((p + side * 3.6).to_array(), (q + side * 2.6).to_array(), 5.0, 0.9, k.hose, hx(0x70727C));
        m.joint(b, q.to_array(), |m| {
            m.horn(&ax(q, 3.6), &[3.0], 8, k.joint, W);
            m.horn(&ax(q, 4.3), &[1.2], 6, "brass", W);
            m.spine(q.to_array(), r.to_array(), 5, 3.4, up(q, r), 1.6, k.bone, k.tint.scale(1.04));
            m.hose((q - side * 2.8).to_array(), (r - side * 2.0).to_array(), 4.0, 0.8, "cable_red", W);
            m.joint(c, r.to_array(), |m| {
                m.horn(&ax(r, 2.8), &[2.4], 8, k.joint, W);
                head(m);
            });
        });
    });
}
/// The one that listens: a trumpet of brass, and three little hammers under it.
fn ear(m: &mut M, q: &Spot, c: Vec3, k: &Skin, brass: (&str, Rgb)) {
    let f = -q.out;
    let at = |x: f32, y: f32, z: f32| (c + q.side * x + Vec3::Y * y + f * z).to_array();
    m.lathe(c.to_array(), f.to_array(), &[[2.6, -1.0], [2.8, 4.0], [3.4, 8.0], [5.2, 11.0], [8.4, 13.4]], 10, brass.0, brass.1);
    m.lathe(c.to_array(), f.to_array(), &[[8.4, 13.4], [7.8, 13.3], [4.4, 10.4], [2.2, 6.0], [0.1, 5.0]], 10, "cast_black", W);
    m.taper(at(0.0, -2.0, 1.0), at(0.0, -6.0, 3.0), [3.0, 4.0], [8.0, 3.4], 0.0, k.plate, k.coat);
    m.horn(&[at(-5.0, -6.4, 3.4), at(5.0, -6.4, 3.4)], &[1.3], 7, k.joint, W);
    for (i, id) in HAMMER.into_iter().enumerate() {
        let x = -3.4 + i as f32 * 3.4;
        let l = [11.0, 12.4, 10.4][i];
        m.joint(id, at(x, -6.4, 3.4), |m| {
            m.horn(&[at(x, -6.4, 3.4), at(x, -5.6, 3.4 + l * 0.6), at(x, -6.4, 3.4 + l)], &[0.55, 0.4, 0.4], 5, "brushed", W);
            m.round(at(x, -8.6, 3.4 + l), at(x, -4.8, 3.4 + l), 1.1, 0.8, 7, if i == 1 { "rubber" } else { "brushed" }, if i == 1 { hx(0x705048) } else { OILED });
        });
    }
}
/// The one that takes hold: callipers, a scale to read them by, and two needles between.
fn hand(m: &mut M, q: &Spot, c: Vec3, k: &Skin, brass: (&str, Rgb)) {
    let f = -q.out;
    let at = |x: f32, y: f32, z: f32| (c + q.side * x + Vec3::Y * y + f * z).to_array();
    m.taper(at(0.0, 0.0, -1.0), at(0.0, 0.0, 5.0), [5.0, 6.0], [7.0, 4.4], 0.0, k.plate, k.coat);
    m.horn(&[at(0.0, -3.0, 4.0), at(0.0, 3.4, 4.0)], &[2.6], 8, brass.0, brass.1);
    for i in 0..6 {
        let e = |i: usize, r: f32| { let (s, c) = ((-54.0 + i as f32 * 18.0f32).to_radians()).sin_cos(); at(s * r, 3.0, 1.6 + c * r) };
        m.film([e(i, 8.4), e(i, 6.4), e(i + 1, 6.4), e(i + 1, 8.4)], brass.0, brass.1.scale(1.0 - 0.16 * (i % 2) as f32));
    }
    for (i, x) in LR.into_iter().enumerate() {
        m.joint(JAW[i], at(x * 1.4, 0.0, 4.0), |m| {
            m.horn(&[at(x * 1.4, 0.0, 4.0), at(x * 6.2, 0.2, 8.0), at(x * 8.4, 0.2, 13.0), at(x * 7.6, 0.0, 18.0), at(x * 4.0, -0.2, 21.6), at(x * 2.0, -0.2, 22.2)], &[1.6, 1.3, 1.1, 0.9, 0.7, 0.3], 6, "brushed", OILED);
            m.round(at(x * 2.4, -0.2, 22.2), at(x * 1.2, -0.2, 22.2), 1.0, 0.8, 7, "leather", hx(0x8A6A58));
        });
    }
    m.joint(PINS, at(0.0, -1.6, 4.0), |m| {
        m.taper(at(0.0, -1.6, 2.0), at(0.0, -1.6, 8.0), [2.0, 4.0], [1.6, 3.4], 0.0, k.joint, W);
        for x in LR {
            m.horn(&[at(x * 1.1, -1.6, 7.0), at(x * 1.0, -1.6, 13.0), at(x * 0.9, -1.6, 20.0)], &[0.5, 0.3, 0.06], 5, "brushed", W);
        }
    });
}
/// The one that looks: a lens as large as a face, lamps round it, a second glass that it can let down before the first, and under it a comb.
fn eye(m: &mut M, q: &Spot, c: Vec3, k: &Skin, brass: (&str, Rgb), on: bool) {
    let f = -q.out;
    let at = |x: f32, y: f32, z: f32| (c + q.side * x + Vec3::Y * y + f * z).to_array();
    m.lathe(c.to_array(), f.to_array(), &[[2.6, -2.0], [5.4, 0.0], [5.8, 6.0], [7.8, 8.0], [7.8, 10.6], [6.4, 10.6]], 10, k.plate, k.coat);
    m.lathe(c.to_array(), f.to_array(), &[[6.6, 10.4], [6.6, 11.4], [5.6, 11.4], [5.0, 9.6]], 10, brass.0, brass.1);
    m.decal([at(-4.6, 4.6, 10.0), at(-4.6, -4.6, 10.0), at(4.6, -4.6, 10.0), at(4.6, 4.6, 10.0)], "lens", W);
    for i in 0..8 {
        let (s, n) = ((i as f32 + 0.5) / 8.0 * TAU).sin_cos();
        let (a, b) = (at(s * 7.2, n * 7.2, 10.4), at(s * 7.2, n * 7.2, 11.4));
        m.glow = on;
        m.taper(a, b, [1.7, 1.7], [1.3, 1.3], 0.0, if on { "lamp_white" } else { "glass_dark" }, if on { hx(0xFFF4DC) } else { W });
        m.glow = false;
    }
    for (i, y) in LR.into_iter().enumerate() {
        m.joint(LID[i], at(0.0, y * 7.4, 10.2), |m| m.taper(at(0.0, y * 7.8, 10.3), at(0.0, y * 2.9, 10.5), [11.0, 0.8], [12.4, 0.5], if f.x.abs() > f.z.abs() { 90.0 } else { 0.0 }, k.plate, k.coat));
    }
    m.joint(LOUPE, at(0.0, 7.6, 6.0), |m| {
        m.horn(&[at(0.0, 7.6, 6.0), at(0.0, 9.6, 11.0), at(0.0, 5.4, 15.0)], &[0.7, 0.6, 0.6], 5, "brushed", W);
        m.lathe(at(0.0, 0.0, 15.0), f.to_array(), &[[5.4, -0.7], [5.4, 0.7], [4.6, 0.7], [4.6, -0.7], [5.4, -0.7]], 10, brass.0, brass.1);
        m.decal([at(-3.9, 3.9, 15.0), at(-3.9, -3.9, 15.0), at(3.9, -3.9, 15.0), at(3.9, 3.9, 15.0)], "glass", W);
    });
    m.joint(COMB, at(0.0, -7.0, 2.0), |m| {
        m.horn(&[at(0.0, -7.0, 2.0), at(0.0, -9.0, 7.0), at(0.0, -9.4, 12.0)], &[1.0, 0.8, 0.9], 6, k.joint, W);
        m.horn(&[at(0.0, -16.0, 12.6), at(0.0, -3.4, 12.6)], &[0.9], 6, "ribbed", W);
        m.teeth(at(0.0, -16.0, 13.0), at(0.0, -3.4, 13.0), 8, 3.6, 0.7, f.to_array(), brass.0, brass.1);
    });
}
/// One face that lies flat, or hangs, and is seen from one side only.
fn flat(m: &mut M, v: [Vec3; 4], t: &str, c: Rgb) {
    let mid = (v[0] + v[1] + v[2] + v[3]) * 0.25;
    let half = v.iter().map(|q| (*q - mid).abs()).fold(Vec3::splat(0.2), Vec3::max);
    m.faces(mid, half, Quat::IDENTITY, t, c, [(v, 0.0)]);
}

// ---------------------------------------------------------------------------------------- what they do

/// Where they have got to with somebody. It has to fit into `Beat::arg`, for nothing else of what went before is remembered: how many parts have been
/// graded, in which order they take them, what it will come to, and whether this is the second time round.
#[derive(Clone, Copy)]
struct Page {
    step: usize,
    order: usize,
    verdict: usize,
    again: bool,
}
impl Page {
    fn of(b: &Beat) -> Page {
        Page { step: (b.arg & 7) as usize, order: (b.arg >> 3 & 3) as usize, verdict: ((b.arg >> 5 & 3) as usize).min(2), again: b.arg >> 7 == 1 }
    }
    fn arg(self) -> u8 {
        self.step as u8 | (self.order as u8) << 3 | (self.verdict as u8) << 5 | (self.again as u8) << 7
    }
}
/// What it comes to: 0 whole, 1 apart, 2 down. Every beat knows it from the first, for the arm that falls and what is printed have to say the same. Whoever
/// has not told them beforehand what it is to be (`Cargo::to`: 1, 2 or 3) can ask here what they have made of it, at the moment of `Does::Judges` or before.
pub fn verdict(b: &Beat) -> usize {
    Page::of(b).verdict
}
/// From the top down; from the feet up; round; and the trunk first, as somebody does it who is buying.
const ORDER: [[Seat; 6]; 4] = [
    [Seat::Head, Seat::Torso, Seat::ArmL, Seat::ArmR, Seat::LegR, Seat::LegL],
    [Seat::LegL, Seat::LegR, Seat::Torso, Seat::ArmR, Seat::ArmL, Seat::Head],
    [Seat::Torso, Seat::ArmR, Seat::LegR, Seat::LegL, Seat::ArmL, Seat::Head],
    [Seat::Head, Seat::ArmL, Seat::LegL, Seat::Torso, Seat::LegR, Seat::ArmR],
];
/// What there is to grade, in that order, and how many of those there are. (An arm by itself is an arm.)
fn parts(l: &Cargo, order: usize) -> ([Seat; 6], usize) {
    let mut v = [Seat::Torso; 6];
    if l.sort == Sort::Limb {
        v[0] = if l.half.y > 12.5 { Seat::LegL } else { Seat::ArmL };
        return (v, 1);
    }
    let mut n = 0;
    for s in ORDER[order & 3].into_iter().filter(|s| l.has(*s)) {
        v[n] = s;
        n += 1;
    }
    (v, n)
}
/// Out of five. What it comes to in the end is known by then, and this is only how it is arrived at.
fn grade(c: &Cue, s: Seat, verdict: usize, again: bool) -> f32 {
    let d = c.die(40 + s.i() as i64);
    let g = match verdict { 0 => 5.0 - (d * 1.7).floor(), 1 => 1.0 + (d * 4.99).floor(), _ => 1.0 + (d * 1.6).floor() };
    if again { (g + (c.die(60 + s.i() as i64) * 2.99).floor() - 1.0).clamp(1.0, 5.0) } else { g }
}

fn assaying(l: &Cargo, r: &mut Rng, slow: f32) -> Vec<Beat> {
    if matches!(l.sort, Sort::Cube | Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let live = l.soul && l.awake;
    let limbs = l.limbs().count();
    let verdict = match l.to {
        1..=3 => l.to as usize - 1,
        _ => { let d = r.f32(); let (a, b) = if !live { (0.12, 0.6) } else if limbs == 4 { (0.46, 0.84) } else { (0.2, 0.66) }; if d < a { 0 } else if d < b { 1 } else { 2 } }
    };
    let mut at = Page { step: 0, order: r.below(4), verdict, again: false };
    // (whoever does not look back is gone through in half the time)
    let brisk = if live { slow } else { 0.62 };
    let mut v = vec![Beat::of(COME, at.arg(), r.range(2.9, 3.6) * brisk.clamp(0.85, 1.0))];
    if live {
        v.push(Beat::of(CIRCLE, at.arg(), r.range(8.2, 9.8)));
    }
    let (list, n) = parts(l, at.order);
    for round in 0..if slow > 1.0 { 2 } else { 1 } {
        (at.step, at.again) = (0, round == 1);
        for (i, s) in list.into_iter().take(n).enumerate() {
            v.push(Beat::of(TAP, at.arg(), r.range(3.4, 4.6) * brisk));
            match s {
                // (it comes to the face from the side that it will go on to)
                Seat::Head if live => { let left = match list.get(i + 1).filter(|_| i + 1 < n) { Some(Seat::ArmL | Seat::LegL) => true, Some(_) => false, None => r.chance(0.5) }; v.push(Beat::of(if left { LOOK } else { LOOK2 }, at.arg(), r.range(3.6, 5.0) * brisk)) }
                Seat::Torso if l.soul && r.chance(0.75) => v.push(Beat::of(PLAY, at.arg(), r.range(3.2, 4.4) * brisk)),
                Seat::Head | Seat::Torso => {}
                _ => if r.chance(0.4) { v.push(Beat::of(PINCH, at.arg(), r.range(1.8, 2.6) * brisk)) },
            }
            at.step += 1;
            // (from the face it has further to go)
            let far = v.last().is_some_and(|b| matches!(b.what, LOOK | LOOK2)) as u8 as f32;
            v.push(Beat::of(GRADE, at.arg(), r.range(1.6, 2.0) * brisk.max(0.85) + 1.2 * far));
        }
        if live {
            v.push(Beat::of(CONFER, at.arg(), r.range(4.0, 6.6)));
            if r.chance(0.35) {
                // one of them is not sure, and goes back, and knocks once more; and the others wait
                v.push(Beat::of(DOUBT, at.arg(), r.range(2.4, 3.4)));
                v.push(Beat::of(CONFER, at.arg(), r.range(2.2, 3.4)));
            }
        }
    }
    if live {
        v.push(Beat::of(HUSH, at.arg(), r.range(2.0, 3.8)));
    }
    ending(&at, r, if live { 1.0 } else { 0.7 }, &mut v);
    v
}
fn ending(at: &Page, r: &mut Rng, brisk: f32, v: &mut Vec<Beat>) {
    v.push(Beat::of(TELL, at.arg(), r.range(2.4, 3.2) * brisk));
    v.push(Beat::of(PRINT, at.arg(), r.range(2.9, 3.5)).does(Does::Judges).at(0.5));
    v.push(Beat::of(PART, at.arg(), r.range(3.2, 4.2) * brisk.max(0.8)).does(Does::Gives(0, 1)).at(0.96));
}
fn assay(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    assaying(l, r, 1.0)
}
fn again(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    assaying(l, r, 1.25)
}
fn glance(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Cube | Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let verdict = if (1..=3).contains(&l.to) { l.to as usize - 1 } else { r.below(3) };
    let at = Page { step: 0, order: r.below(4), verdict, again: false };
    let mut v = vec![Beat::of(COME, at.arg(), r.range(2.3, 2.7)), Beat::of(GLANCE, at.arg(), r.range(4.2, 5.2))];
    ending(&Page { step: parts(l, at.order).1, ..at }, r, 0.8, &mut v);
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        COME => Touch::Taken,
        CIRCLE | LOOK | LOOK2 => Touch::Looked,
        TAP | GRADE | CONFER | DOUBT | GLANCE | TELL | PRINT => Touch::Judged,
        PINCH => Touch::Charged,
        PLAY => Touch::Read,
        HUSH => Touch::Waits,
        PART => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// The end of their neck, or the middle of whatever else it is. It stays where it is: they are the ones who move.
fn neck(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, 90.0 + l.lift(), 0.0)
}
/// Which way a limb goes, and how far, from its root to the wrist or the ankle: hanging, and held out for them to get at it.
fn limb(l: &Cargo, s: Seat, up: f32) -> Vec3 {
    let q = s.side();
    let (a, b, long) = if s.arm() { (Vec3::new(q * 0.17, -1.0, -0.10), Vec3::new(q * 0.78, -0.16, -0.58), l.arm * 0.95) } else { (Vec3::new(q * 0.07, -1.0, -0.02), Vec3::new(q * 0.34, -0.80, -0.50), l.leg * 0.96) };
    a.normalize().lerp(b.normalize(), up).normalize() * long
}
/// The three places on a part at which they knock: `n` 0 is the far end.
fn place_on(l: &Cargo, s: Seat, up: f32, n: usize) -> Vec3 {
    let o = neck(l);
    if l.sort == Sort::Limb {
        return o + Vec3::Y * l.half.y * [-0.8, 0.0, 0.8][n];
    }
    match s {
        Seat::Head => o + Vec3::new([-0.54, -0.12, -0.34][n] * l.head[1], [0.66, 1.06, 0.50][n] * l.head[0], [-0.12, -0.10, -0.50][n] * l.head[1]),
        // (low, for the ear is held above the hammers, and it is to lie on the breast)
        Seat::Torso => o + Vec3::new([0.0, 3.4, -2.6][n], [-15.0, -17.4, -19.4][n] * l.hip[1] / 20.0, -l.half.z.max(3.0) + 1.0),
        _ => o + l.socket(s) + limb(l, s, up) * [0.94, 0.52, 0.06][n] + if s.arm() { Vec3::Y * 1.6 } else { Vec3::NEG_Z * [2.4, 2.4, l.half.z][n] },
    }
}
/// When in a beat it knocks, and at which of the places.
fn knocks(b: &Beat) -> &'static [(f32, usize)] {
    match b.what {
        TAP => &[(0.42, 0), (0.48, 0), (0.58, 1), (0.64, 1), (0.75, 2), (0.79, 2), (0.83, 2)],
        DOUBT => &[(0.46, 1), (0.66, 1), (0.72, 1)],
        GLANCE => &[(0.18, 0), (0.24, 0), (0.33, 1), (0.42, 0), (0.48, 1), (0.54, 2), (0.63, 0), (0.70, 2), (0.76, 1), (0.82, 1)],
        _ => &[],
    }
}
/// How a needle takes it: it jumps, and trembles, and is still.
fn jolt(c: &Cue) -> f32 {
    knocks(&c.beat).iter().map(|(k, _)| (c.k - k) * c.beat.secs).filter(|t| *t > 0.0).map(|t| (-5.5 * t).exp() * (t * 34.0).sin()).sum::<f32>()
        + match c.beat.what { PINCH => c.over(0.42, 0.46, 0.74, 0.8) * (c.since() * 39.0).sin() * 0.7, PLAY => keys(c).iter().sum::<f32>() * 0.8, _ => 0.0 }
}
/// The comb has a contact for each limb, and tries one after another: how far each of them has jumped.
fn keys(c: &Cue) -> [f32; 4] {
    std::array::from_fn(|i| {
        if !c.is(PLAY) {
            return 0.0;
        }
        let at = 0.36 + 0.13 * ((i + (c.die(70) * 3.99) as usize) % 4) as f32;
        let t = (c.k - at) * c.beat.secs;
        if t < 0.0 { 0.0 } else { (t * 9.0).min(1.0) * (-2.6 * (t - 0.11).max(0.0)).exp() * (1.0 - 0.3 * (t * 21.0).sin().abs()) }
    })
}
/// How far the light has gone up in each of the pipes: 0..1.
fn lights(c: &Cue, l: &Cargo) -> [f32; 6] {
    let b = &c.beat;
    let q = Page::of(b);
    let mut v = [0.0; 6];
    if c.is(IDLE) {
        return v;
    }
    let (list, n) = parts(l, q.order);
    for (i, s) in list.into_iter().take(n).enumerate() {
        let new = grade(c, s, q.verdict, q.again) / 5.0;
        let old = if q.again { grade(c, s, q.verdict, false) / 5.0 } else { 0.0 };
        // (a step at a time, and at every step it thinks about it)
        let climb = |k: f32| { let x = k.clamp(0.0, 1.0) * 5.0; (x.floor() + thud(x.fract() * 1.6)).min(5.0) / 5.0 };
        v[s.i()] = match b.what {
            GRADE if i + 1 == q.step => old + (new - old) * if new > old { climb(c.from(0.1, 0.9) * new.max(0.01)) / new.max(0.01) } else { c.from(0.2, 0.8) },
            GLANCE => new * climb((c.k - 0.14 - 0.12 * i as f32) / 0.16),
            _ if i < q.step => new,
            _ => old,
        } * if b.what == PART { 1.0 - c.from(0.4 + 0.08 * i as f32, 0.55 + 0.08 * i as f32) } else { 1.0 };
    }
    v
}

/// How much they mind whoever stands there and looks on: when they have nobody, and when they are done with somebody.
fn heeds(c: &Cue) -> f32 {
    match c.beat.what { IDLE => 1.0, PART => c.from(0.72, 1.0), _ => 0.0 }
}
/// Where one of the three stands and what it does with its head: degrees round the ring, where the head begins, and which way that looks.
#[derive(Clone, Copy)]
struct Stand {
    a: f32,
    c: Vec3,
    f: Vec3,
}
impl Stand {
    /// Seen from where it stands, so that it can be carried round with it.
    fn own(self) -> (f32, Vec3, Vec3) {
        let q = Spot::at(self.a, ROUND);
        let (c, d) = (self.c - q.o, |v: Vec3| Vec3::new(v.dot(q.side), v.y, v.dot(q.out)));
        (self.a, d(c), d(self.f))
    }
}
/// The front end of a head is so far from where the head begins, forward and up: the hammers, the jaws, the glass.
const TIP: [[f32; 2]; 3] = [[14.2, -8.4], [21.8, 0.0], [11.4, 0.0]];
/// It holds that end to `to`, looking along `f`, and keeps `off` away from it.
fn held_to(i: usize, a: f32, to: Vec3, f: Vec3, off: f32) -> Stand {
    let f = f.normalize_or(Vec3::NEG_Z);
    let u = (Vec3::Y - f * f.y).normalize_or(Vec3::Y);
    Stand { a, c: to - f * (TIP[i][0] + off) - u * TIP[i][1], f }
}
/// From looking one way to looking another, as a head turns: about the neck, and by the shorter way round, however far that is.
fn round_to(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    let yaw = |v: Vec3| v.x.atan2(-v.z);
    let (y0, p0, p1) = (yaw(a), a.y.clamp(-1.0, 1.0).asin(), b.y.clamp(-1.0, 1.0).asin());
    let d = (yaw(b) - y0 + PI).rem_euclid(TAU) - PI;
    let ((s, c), p) = ((y0 + d * k).sin_cos(), p0 + (p1 - p0) * k);
    Vec3::new(s * p.cos(), p.sin(), -c * p.cos())
}
/// In from the ring, and so much down.
fn inward(a: f32, down: f32) -> Vec3 {
    (Spot::at(a, 1.0).out * -1.0 + Vec3::NEG_Y * down).normalize()
}
fn stand(c: &Cue, b: &Beat, k: f32, i: usize, l: &Cargo) -> Stand {
    let q = Page::of(b);
    let own = Cue { beat: *b, k, ..*c };
    let o = neck(l);
    let live = l.awake as u8 as f32;
    let slow = |hz: f32, n: f32| c.sway(hz, n + i as f32 * 0.37);
    let mug = o + Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.5);
    let chest = o + Vec3::new(0.0, -8.0 * l.hip[1] / 20.0, -l.half.z);
    // (folded up over its own shoulder, as a heron stands)
    let folded = |a: f32, to: Option<Vec3>, near: f32| {
        let s = Spot::at(a, ROUND);
        let c = s.v(2.0 * slow(0.07, 0.0), 95.0 + 2.0 * slow(0.11, 0.3), -12.5);
        let ahead = inward(a, 0.5 + 0.2 * slow(0.05, 0.6));
        // (it turns its head as far as a head turns; for whatever is behind it, it does not trouble)
        let f = to.map_or(ahead, |t| (t - c).normalize_or(ahead));
        let far = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(ahead).dot(Vec3::new(f.x, 0.0, f.z).normalize_or(ahead));
        Stand { a, c, f: round_to(ahead, f, near * ((far + 0.80) / 0.5).clamp(0.0, 1.0)) }
    };
    // each in its place, and they look at whoever has come in; now and then at one another; and back
    let parked = |much: f32| {
        let turns = c.t * 0.11 + 0.4;
        let other = ((turns.floor() as i64 + i as i64).rem_euclid(3) as usize + 1) % 3;
        let to = if turns.fract() > 0.72 && other != i { Some(Spot::at(PARK[other], ROUND).v(0.0, 104.0, -10.0)) } else { c.eye };
        let away = [turns.fract(), 1.0 - turns.fract(), (turns.fract() - 0.72).abs()].into_iter().fold(0.06, f32::min) / 0.06;
        folded(PARK[i], to, 0.8 * ease(away) * much)
    };
    // where all three of them are when they are only near: two in front, to the sides, and one behind
    const NEAR: [f32; 3] = [-60.0, 60.0, 182.0];
    // to whichever side the work is, one of them gets out of the way
    let round = |s: Seat| if s.arm() || matches!(s, Seat::LegL | Seat::LegR) { if s.side() < 0.0 { [-84.0, -32.0, 148.0] } else { [32.0, 84.0, 212.0] } } else if s == Seat::Torso { [-34.0, 62.0, 190.0] } else { [-56.0, 58.0, 180.0] };
    let watching = |a: f32, off: f32| {
        // at the face, from where it is; a little to one side, a little to the other
        let from = (Spot::at(a, 1.0).out + Vec3::Y * 0.22 + Vec3::X * 0.10 * slow(0.13, 0.0)).normalize();
        held_to(i, a, o + Vec3::Y * (l.head[0] * 0.5 + slow(0.19, 0.2)) + from * l.head[1] * 0.56, -from, off)
    };
    let (list, n) = parts(l, q.order);
    let part = list[q.step.min(n.max(1) - 1)];
    // (a GRADE is on its way to the next)
    let last = b.what == GRADE && q.step >= n;
    match b.what {
        COME => watching(NEAR[i], 9.0 + 9.0 * live * 0.5),
        CIRCLE => watching(NEAR[i], 14.0 + 3.0 * slow(0.21, 0.0)),
        TAP | PINCH | DOUBT | GRADE if !last => {
            let s = if b.what == DOUBT { if c.die(81) < 0.5 || !l.has(Seat::Head) { list[0] } else { Seat::Head } } else { part };
            let a = round(s)[i];
            let limby = l.sort == Sort::Limb || !matches!(s, Seat::Head | Seat::Torso);
            let up = raised(&own, s, l);
            let calm = b.what == GRADE;
            match i {
                0 => {
                    let at = if calm { 0 } else { knocks(b).iter().rev().find(|x| k > x.0 - 0.07).map_or(0, |x| x.1) };
                    let was = if calm { 0 } else { knocks(b).iter().rev().find(|x| k > x.0 + 0.03).map_or(0, |x| x.1) };
                    let (p0, p1) = (place_on(l, s, up, was), place_on(l, s, up, at));
                    let t = if at == was { 1.0 } else { let x = knocks(b).iter().find(|x| x.1 == at).map_or(0.0, |x| x.0); ease(((k - x + 0.07) / 0.06).clamp(0.0, 1.0)) };
                    let off = match b.what { GRADE => 12.0, PINCH => 5.0, DOUBT => 10.0 * (1.0 - own.from(0.2, 0.38)) + 8.0 * own.from(0.8, 1.0), _ => 12.0 * (1.0 - own.from(0.24, 0.38)) + 9.0 * own.from(0.88, 1.0) };
                    let f = inward(a, match s { Seat::Head => 0.1, Seat::Torso => 0.0, _ => 0.42 });
                    // (a shoulder has something round it, and a breast; and whoever is large has more)
                    let thick = |n: usize| match s { Seat::Head => 0.0, Seat::Torso => 2.0, _ => [0.0, 0.6, 3.4][n] } + 0.5 * (l.half.z - 5.0).max(0.0);
                    held_to(0, a, p0.lerp(p1, t) + Vec3::Y * (2.6 * hump(t) + 0.3), f, off + thick(was) + (thick(at) - thick(was)) * t)
                }
                1 if limby => {
                    let f = inward(a, 0.12);
                    if b.what == PINCH {
                        // two needles, into the elbow, or the back of the knee
                        let to = place_on(l, s, 0.0, 1);
                        held_to(1, a, to, f, 3.6 + 10.0 * (1.0 - own.from(0.0, 0.3)) + 10.0 * own.from(0.84, 1.0))
                    } else {
                        let to = if l.sort == Sort::Limb { place_on(l, s, 0.0, 0) } else { o + l.socket(s) + limb(l, s, up) };
                        held_to(1, a, to, f, if calm { 13.0 } else { 13.0 * (1.0 - own.from(0.08, 0.24)) + 12.0 * own.from(0.93, 1.0) })
                    }
                }
                1 if s == Seat::Head => {
                    // how broad it is, over the ears; and it reads that off the scale
                    let on = if calm || b.what == DOUBT { 0.0 } else { own.over(0.24, 0.4, 0.86, 1.0) };
                    held_to(1, a, mug + Vec3::new(0.0, 2.4, l.head[1] * 0.5), inward(a, 0.34), -4.0 + 16.0 * (1.0 - on))
                }
                _ => watching(a, 14.0),
            }
        }
        LOOK | LOOK2 => {
            let a = if b.what == LOOK { [-112.0, -46.0, 38.0] } else { [46.0, 112.0, 322.0] }[i];
            if i < 2 {
                return watching(a, 18.0);
            }
            // first one eye and then the other, and it takes its time
            let side = if q.order.is_multiple_of(2) { 1.0 } else { -1.0 } * (1.0 - 2.0 * own.from(0.46, 0.60));
            let to = mug + Vec3::new(side * 2.8, 1.4, 0.0);
            held_to(2, a, to, to - (mug + Vec3::new(side * 5.0, 5.0, -24.0)), 5.2 + 8.0 * (1.0 - own.from(0.12, 0.34)) + 5.0 * own.over(0.42, 0.5, 0.56, 0.64) + 9.0 * own.from(0.9, 1.0))
        }
        PLAY => {
            let a = [-34.0, 62.0, 190.0][i];
            if i < 2 {
                return watching(a, 14.0);
            }
            let to = o + Vec3::new(0.0, -10.4 * l.hip[1] / 20.0, l.half.z.max(3.0) - 1.4);
            let f = Vec3::new(0.05, 0.0, -1.0).normalize();
            let on = own.over(0.12, 0.32, 0.90, 1.0);
            Stand { a, c: to - f * (16.8 + 9.0 * (1.0 - on)) + Vec3::Y * 9.7, f }
        }
        GLANCE => {
            // all at once: one knocks wherever it likes, one goes over them with its needles, one has already seen it
            let hop = |hz: f32, n: f32| { let x = own.k * b.secs * hz + n; let (a, z) = (x.floor(), ease(((x.fract() - 0.36) / 0.64).max(0.0))); (a as i64, z) };
            let at = |m: i64| place_on(l, list[(m.unsigned_abs() as usize * 5 + i) % n.max(1)], 0.0, (m.unsigned_abs() as usize * 7 + i) % 3);
            let (m, z) = hop([1.3, 0.9, 0.6][i], i as f32 * 0.3);
            let to = at(m).lerp(at(m + 1), z);
            let from = (Spot::at(NEAR[i], 1.0).out + Vec3::Y * 0.3).normalize();
            let on = own.over(0.0, 0.16, 0.82, 1.0);
            held_to(i, NEAR[i], to, -from, [1.0, 1.5, 9.0][i] + 4.0 * hump(z) + 14.0 * (1.0 - on))
        }
        CONFER | HUSH | GRADE => {
            // their heads together, so close that they would touch if they had anything to touch with; and one of them has the word, and then another
            let over = o + Vec3::new(0.0, l.head[0] * 1.06, -7.0);
            let from = [Vec3::new(-0.80, 0.42, -0.62), Vec3::new(0.84, 0.36, -0.58), Vec3::new(0.50, 0.86, 0.80)][i].normalize();
            let talks = ((c.t * 0.42 + c.die(83) * 3.0).floor() as i64).rem_euclid(3) as usize == i && b.what == CONFER;
            let nod = if talks { 1.5 * (c.t * 7.0).sin() * hump((c.t * 0.42 + c.die(83) * 3.0).fract()) } else { 0.5 * slow(0.23, 0.1) };
            let apart = match b.what { CONFER => [8.0, 6.5, 9.0][i] - 2.5 * hump(k), HUSH => 10.0 + 9.0 * own.from(0.0, 0.5), _ => 17.0 };
            // (whoever is being talked about has said something: they stop, and look)
            let heed = c.voice.min(1.0);
            let to = over + Vec3::Y * nod * (1.0 - heed);
            let look = (over - (over + from * 20.0)).normalize();
            let face = (mug - (over + from * 20.0)).normalize_or(look);
            let f = look.lerp(face, 0.35 + 0.65 * heed.max((b.what == HUSH) as u8 as f32)).normalize_or(look);
            held_to(i, NEAR[i], to, f, apart)
        }
        TELL => {
            // round to the board, as if they did not know
            let from = watching(NEAR[i], 20.0);
            let to = (Vec3::new(10.0, 166.0, 104.0) - from.c).normalize();
            Stand { a: [-62.0, 66.0, 186.0][i], c: from.c + Vec3::Y * 4.0, f: round_to(from.f, to, own.from(0.26, 0.66)) }
        }
        PRINT => {
            let a = [-64.0, 66.0, 184.0][i];
            let from = watching(a, 22.0);
            Stand { f: (chest - from.c).normalize_or(from.f), ..from }
        }
        PART if i == 0 && l.awake => {
            // one of them stays a moment longer, and puts its ear to where it was printed
            let a = -64.0;
            let near = held_to(0, a, chest + Vec3::new(-1.0, 7.0, -1.0), inward(a, 0.1), 0.4 + 0.3 * slow(0.6, 0.0));
            let away = parked(heeds(&own));
            let t = own.from(0.46, 0.92);
            Stand { a: a + (PARK[0] - a) * t, c: near.c.lerp(away.c, t), f: round_to(near.f, away.f, t) }
        }
        _ => parked(heeds(&own)),
    }
}
/// How far a limb is held out for them: 0 .. 1.
fn raised(c: &Cue, s: Seat, l: &Cargo) -> f32 {
    if !c.is(TAP) || matches!(s, Seat::Head | Seat::Torso) || l.sort != Sort::Body { 0.0 } else { c.over(0.27, 0.40, 0.84, 0.93) }
}
/// Degrees, and where its head begins and looks: where it was before, on the way to where it is to be. They keep their distance from one another without having to
/// look, because all three of them go the same share of their way in the same time.
fn figures(c: &Cue, l: &Cargo) -> [Stand; 3] {
    let share = match c.beat.what { COME | GRADE => 0.94, CIRCLE => 0.3, PART => 0.9, LOOK | LOOK2 => (3.0 / c.beat.secs).min(0.72), _ => (2.6 / c.beat.secs).clamp(0.16, 0.66) };
    // (back to where they rest they go by themselves: `Rig::posed`)
    let k = if c.is(IDLE) { 1.0 } else { c.from(0.0, share) };
    std::array::from_fn(|i| {
        let now = stand(c, &c.beat, c.k, i, l).own();
        let mut v = now;
        if k < 1.0 && c.was != c.beat {
            let was = stand(c, &c.was, 1.0, i, l).own();
            let mix = |a: f32, b: f32| a + (b - a) * k;
            v = (mix(was.0, now.0), was.1.lerp(now.1, k), round_to(was.2, now.2, k));
            // (and while it goes it draws its head in)
            let far = ((was.0 - now.0).abs() / 60.0).min(1.0) * hump(k);
            v.1.z = (v.1.z + 13.0 * far).min(v.1.z.max(-15.0));
            v.1.y += 5.0 * far;
        }
        if c.is(CIRCLE) {
            v.0 += 360.0 * c.from(0.04, 0.96) * if Page::of(&c.beat).order.is_multiple_of(2) { 1.0 } else { -1.0 };
        }
        let q = Spot::at(v.0, ROUND);
        let up = |p: Vec3| q.side * p.x + Vec3::Y * p.y + q.out * p.z;
        Stand { a: v.0, c: q.o + up(v.1), f: up(v.2) }
    })
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, ..Cargo::somebody() });
    let b = c.beat;
    let q = Page::of(&b);
    let hit = jolt(c);
    // ---- the three
    for (i, w) in figures(c, &l).into_iter().enumerate() {
        j.turn(WALK[i], Vec3::Y, PARK[i] - w.a);
        j.turn(ORBIT[i], Vec3::Y, PARK[i] - w.a);
        // under the rail they bow
        let under = 1.0 - ((w.a.to_radians().cos().abs() - 0.30) / 0.34).clamp(0.0, 1.0);
        let tall = (w.c.y + 14.0).clamp(64.0, SHOULDER + 1.5 * c.sway(0.12, i as f32 * 0.3));
        let tall = tall + (tall.min(88.0) - tall) * ease(under);
        j.slide(STOOP[i], Vec3::Y * (tall - SHOULDER));
        j.size(CAPE[i], Vec3::new(1.0 + 0.10 * (1.0 - tall / SHOULDER), (tall - 5.0) / (SHOULDER - 5.0), 1.0 + 0.22 * (1.0 - tall / SHOULDER)));
        let out = Spot::at(w.a, 1.0).out;
        let low = w.c.y + ((tall - 4.0).min(w.c.y) - w.c.y) * ease(under);
        // (the neck bends upward, square with wherever the head is: over it when that is far out, and in front of the breast when it hangs)
        let to = w.c.with_y(low);
        let d = to - Spot::at(w.a, ROUND).v(0.0, tall + 1.0, -4.0);
        j.reach(NECK[i], to, Vec3::Y * (3.0 - d.dot(out)) + out * d.y);
        let home = Spot::at(PARK[i], 1.0).out;
        j.face(NECK[i][2], both(-home, Vec3::Y, w.f, Vec3::Y), 1.0);
    }
    let axis = |i: usize| Spot::at(PARK[i], 1.0);
    // the hammers: up, and down, and each a little after the one before, like fingers on a table
    for (n, id) in HAMMER.into_iter().enumerate() {
        let mut up = 14.0 + (5.0 * c.sway(0.5, n as f32 * 0.21).max(0.0) - 5.0) * heeds(c);
        for (k, _) in knocks(&b) {
            let t = (c.k - k) * b.secs - 0.028 * n as f32;
            if (-0.16..0.22).contains(&t) {
                up = if t < -0.05 { 14.0 + 22.0 * ease((t + 0.16) / 0.11) } else if t < 0.0 { 36.0 * (-t / 0.05) } else { 14.0 * ease(t / 0.22) };
            }
        }
        j.turn(id, axis(0).side, up);
    }
    // the jaws, and what is between them
    let part = { let (v, n) = parts(&l, q.order); v[q.step.min(n.max(1) - 1)] };
    let limby = !matches!(part, Seat::Head | Seat::Torso);
    let gape = |w: f32| ((w - 2.0) / 18.4).clamp(-0.05, 0.6).asin().to_degrees();
    let open = match b.what {
        TAP if limby => 26.0 + (gape(if part.arm() { 1.9 } else { 2.8 }) - 26.0) * c.over(0.22, 0.28, 0.90, 0.95),
        TAP if part == Seat::Head => 34.0 + (gape(l.head[1] * 0.5 + 0.4) - 34.0) * c.over(0.36, 0.44, 0.82, 0.90),
        PINCH => 30.0,
        CONFER => 8.0 + 6.0 * c.sway(1.4, 0.0).max(0.0),
        _ => 12.0 + 7.0 * c.sway(0.13, 0.2),
    };
    for (i, x) in LR.into_iter().enumerate() {
        j.turn(JAW[i], Vec3::Y, -x * open);
    }
    let into = match b.what { PINCH => 5.6 * c.over(0.36, 0.44, 0.76, 0.84) + 0.4 * c.over(0.44, 0.5, 0.7, 0.76) * (c.since() * 31.0).sin(), GLANCE => 2.0 + 2.0 * (c.since() * 8.0).sin(), _ => -9.0 };
    j.slide(PINS, -axis(1).out * into);
    // the glass: it blinks when the others do not look, and lets the second one down for what matters
    let lid = match b.what { LOOK | LOOK2 | PLAY => -2.2, HUSH => 1.4, _ => -1.0 + 1.6 * heeds(c) };
    let blink = (1.0 - ((c.now * 0.23 + 0.3).fract() - 0.96).abs() / 0.03).max(0.0);
    let lid = lid + (2.8 - lid) * ease(blink);
    for (i, y) in LR.into_iter().enumerate() {
        j.slide(LID[i], Vec3::Y * -y * lid);
    }
    let glass = match b.what { LOOK | LOOK2 => c.over(0.14, 0.24, 0.92, 0.98), CONFER => 0.0, PRINT => 0.0, _ => 0.0 };
    j.turn(LOUPE, axis(2).side, 138.0 * (1.0 - thud(glass)));
    j.turn(COMB, axis(2).side, -96.0 * (1.0 - if b.what == PLAY { c.over(0.06, 0.24, 0.92, 1.0) } else { 0.0 }));

    // ---- the walls
    let lit = lights(c, &l);
    let sum = lit.iter().sum::<f32>() / 6.0;
    for (i, id) in PIPE.into_iter().enumerate() {
        j.size(id, Vec3::new(1.0, (lit[i] + 0.006 + 0.004 * c.sway(2.3, i as f32 * 0.3)).max(0.002), 1.0));
    }
    let quiet = if b.what == HUSH { 1.0 - c.from(0.0, 0.3) } else if b.what == TELL { c.from(0.4, 0.6) } else { 1.0 };
    for (i, id) in NEEDLE.into_iter().enumerate() {
        let own = 0.16 + 0.05 * c.sway(0.07 + 0.01 * i as f32, i as f32 * 0.23);
        let v = if i == 7 { sum } else { own + (0.12 + 0.03 * i as f32) * hit * if i % 2 == 0 { 1.0 } else { -1.0 } + 0.36 * lit[i % 6] + 0.10 * c.voice };
        let a = -120.0 + 240.0 * (v * (0.1 + 0.9 * quiet)).clamp(-0.02, 1.04);
        let out = if i == 7 { Vec3::Z } else { Spot::at(118.0, 1.0).out };
        j.turn(id, out, a);
    }
    let reel = Spot::at(242.0, 1.0);
    j.turn(DRUM, reel.side, c.t * 8.0);
    for (i, id) in PEN.into_iter().enumerate() {
        j.turn(id, Vec3::Y, (1.6 * c.sway(0.9 + 0.3 * i as f32, i as f32 * 0.4) + 16.0 * hit * [1.0, -0.8, 0.6][i] + 9.0 * c.voice * c.sway(5.0, 0.1 * i as f32)) * quiet);
    }
    let frame = Spot::at(298.0, 1.0);
    for (i, id) in BEAD.into_iter().enumerate() {
        let v = match i { 0 => lit[2] + lit[3], 1 => lit[4] + lit[5], 2 => lit[0] + lit[1], _ => sum * 2.0 } * 0.5;
        j.slide(id, frame.side * (19.0 * v + 0.3 * c.sway(0.3, i as f32 * 0.2)));
    }
    // ---- the bell, and the arms
    let rung = |at: f32| { let t = (c.k - at) * b.secs; if b.what == TELL && t > 0.0 { (-1.3 * t).exp() * (t * 7.4).sin() } else { 0.0 } };
    let swing = 24.0 * (rung(0.03) + 0.7 * rung(0.24)) + 0.5 * c.sway(0.21, 0.0);
    j.turn(BELL, Vec3::Z, swing).turn(TONGUE, Vec3::Z, -1.7 * swing);
    for (i, id) in BLADE.into_iter().enumerate() {
        let down = match b.what { TELL => thud((c.k - 0.42) / 0.40), PRINT => 1.0, PART => 1.0 - c.from(0.5, 0.8), _ => 0.0 };
        j.turn(id, Vec3::Z, -54.0 * down * (i == q.verdict) as u8 as f32 + 0.8 * c.sway(0.09, i as f32 * 0.4));
    }
    // ---- the stamp. It chooses which, and comes down in one long swing, and stays a moment
    let chest = neck(&l) + if l.sort == Sort::Body { Vec3::new(0.0, -10.0 * l.hip[1] / 20.0, -l.half.z + 0.4) } else { Vec3::new(0.0, if l.sort == Sort::Head { l.head[0] * 0.62 } else { 0.0 }, -l.half.z.max(2.0)) };
    let (swing, press) = if b.what == PRINT { let k = ((c.k - 0.14) / 0.30).clamp(0.0, 1.0); (k * k * (3.0 - 2.0 * k) * (1.0 - c.from(0.64, 0.99)), c.over(0.42, 0.5, 0.58, 0.68)) } else { (0.0, 0.0) };
    // (the wrist of it first, before the breast, and then the last hand's breadth, straight)
    let wrist = chest + Vec3::new(0.0, 5.0 * (1.0 - press), -11.6 - 15.0 * (1.0 - press));
    let to = wrist - HINGE;
    let turn = (to.y.atan2(-to.z).to_degrees() - REST.y.atan2(-REST.z).to_degrees()) * swing + 0.4 * c.sway(0.08, 0.5);
    j.turn(STAMP, Vec3::X, turn);
    j.turn(PINION, Vec3::X, -turn * 5.6 / 2.4);
    j.slide(BLOCK, REST * (to.length() - 51.0) * ease(swing));
    let choose = 120.0 * if b.what == PRINT { q.verdict as f32 * c.from(0.0, 0.14) } else if b.what == PART { q.verdict as f32 * (1.0 - c.from(0.3, 0.6)) } else { 0.0 };
    let arm = Quat::from_mat3a(&j.at(BLOCK).matrix3).normalize();
    let level = Quat::from_rotation_arc(REST, Vec3::new(0.0, -0.04, 1.0).normalize());
    j.face(PRISM, arm.slerp(level, c.over(0.28, 0.46, 0.66, 0.9) * (b.what == PRINT) as u8 as f32) * Quat::from_axis_angle(REST.normalize(), choose.to_radians()), 1.0);
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|_| hand == 0)?;
    let o = neck(&l);
    let mut h = Held::hung();
    let q = Page::of(&c.beat);
    let (list, n) = parts(&l, q.order);
    let part = list[q.step.min(n.max(1) - 1)];
    let keys = keys(c);
    if l.sort == Sort::Body {
        for (i, s) in Seat::LIMBS.into_iter().enumerate().filter(|x| l.has(x.1)) {
            let up = if s == part { raised(c, s, &l) } else { 0.0 };
            if up > 0.0 {
                // (by the hand of whoever has taken it, and it trembles when it is knocked on)
                h.at[i] = Some(l.socket(s) + limb(&l, s, up) + Vec3::Y * 0.5 * jolt(c));
            } else if keys[i] > 0.0 {
                h.at[i] = Some(l.socket(s) + limb(&l, s, (0.62 * keys[i]).min(1.0)));
            } else if c.is(PINCH) && s == part && c.k > 0.42 && c.k < 0.86 {
                let on = c.over(0.42, 0.46, 0.76, 0.86);
                h.at[i] = Some(l.socket(s) + limb(&l, s, on * (0.16 + 0.10 * (c.since() * 23.0).sin())));
            }
        }
    }
    h.shake = match c.beat.what { PINCH => 0.3 * c.over(0.42, 0.46, 0.76, 0.86), PLAY => 0.16 * c.over(0.34, 0.4, 0.86, 0.94), PRINT => 0.5 * c.over(0.49, 0.5, 0.52, 0.62), TAP | GLANCE => 0.10, _ => 0.0 };
    // (the stamp pushes them back, and they swing)
    let t = (c.k - 0.5) * c.beat.secs;
    let push = if c.is(PRINT) && t > 0.0 { (-2.2 * t).exp() * (t * 5.2).sin() } else { 0.0 };
    h.sway = [-13.0 * push, 0.0];
    Some(Grip { at: place(o + Vec3::Z * 1.8 * push, Quat::from_rotation_y((2.5 * c.sway(0.07, 0.2) * (!matches!(c.beat.what, PART | COME)) as u8 as f32).to_radians())), held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let run = 0.25 + 0.75 * c.run;
    // the ring of lamps; and when they are quiet it goes down, and one sees by the organ
    let dim = match c.beat.what { HUSH => 1.0 - 0.75 * c.from(0.0, 0.25), TELL => 0.25 + 0.75 * c.from(0.42, 0.6), COME => 0.7 + 0.3 * c.from(0.0, 0.3), _ => 1.0 - 0.3 * heeds(c) };
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 150.5, 0.0), way: Vec3::X * 170.0, much: 1.3 * dim * run, hue: 0xFFECC8 });
    let eye = j.pivot(NECK[2][2]);
    let l = c.load;
    if let Some(l) = l {
        let lit = lights(c, &l);
        for (i, [a, step]) in COLUMN.into_iter().enumerate().filter(|x| lit[x.0] > 0.05) {
            out.push(Fx { what: Stuff::Glow, at: Spot::at(180.0 + a, 92.0).v(0.0, SILL + 2.5 * step * lit[i], 0.0), way: Vec3::X * 60.0, much: 0.4 * lit[i], hue: 0xFFB050 });
        }
        // (the light beside the glass: it goes on when somebody comes, and gathers itself when it looks)
        let there = match c.beat.what { COME => c.from(0.0, 0.3), PART => 1.0 - c.from(0.6, 1.0), _ => 1.0 };
        let looks = if matches!(c.beat.what, LOOK | LOOK2) { c.over(0.0, 0.12, 0.92, 1.0) } else { 0.0 };
        out.push(Fx { what: Stuff::Glow, at: eye.lerp(neck(&l) + Vec3::Y * 6.0, 0.5), way: Vec3::X * (60.0 - 16.0 * looks), much: (0.4 + 0.5 * looks) * there, hue: 0xFFF6E0 });
        for (k, n) in knocks(&c.beat) {
            let t = (c.k - k) * c.beat.secs;
            if (0.0..0.09).contains(&t) {
                let q = Page::of(&c.beat);
                let (list, m) = parts(&l, q.order);
                let s = list[q.step.min(m.max(1) - 1)];
                if c.is(TAP) {
                    out.push(Fx { what: Stuff::Dust, at: place_on(&l, s, raised(c, s, &l), *n), way: Vec3::Y * 5.0, much: 0.4, hue: 0xD8D0C0 });
                }
            }
        }
        match c.beat.what {
            PINCH if c.k > 0.44 && c.k < 0.76 => {
                let q = Page::of(&c.beat);
                let (list, m) = parts(&l, q.order);
                let at = place_on(&l, list[q.step.min(m.max(1) - 1)], 0.0, 1);
                let much = (c.since() * 17.0).sin().max(0.0);
                out.push(Fx { what: Stuff::Arc, at, way: Vec3::new(1.5, 4.0, 1.0), much, hue: 0x9AD0FF });
                out.push(Fx { what: Stuff::Glow, at, way: Vec3::X * 60.0, much: 0.7 * much, hue: 0x9AD0FF });
            }
            PRINT if c.k > 0.5 => {
                let t = (c.k - 0.5) * c.beat.secs;
                let at = neck(&l) + Vec3::new(0.0, -9.0 * l.hip[1] / 20.0, -l.half.z);
                if t < 0.25 {
                    out.push(Fx { what: Stuff::Dust, at, way: Vec3::new(0.0, 10.0, -16.0), much: 1.0 - t * 4.0, hue: 0xD0C8B8 });
                }
                // (ink. It is red because red was cheaper)
                out.push(Fx { what: Stuff::Drip, at: at + Vec3::NEG_Y * 4.0, way: Vec3::NEG_Y * 26.0, much: 0.6, hue: 0x8A1418 });
            }
            PART if c.k < 0.7 => out.push(Fx { what: Stuff::Drip, at: neck(&l) + Vec3::new(0.0, -9.0 * l.hip[1] / 20.0 - 4.0, -l.half.z), way: Vec3::NEG_Y * 26.0, much: 0.3, hue: 0x8A1418 }),
            _ => {}
        }
    }
    let told = match c.beat.what { TELL => c.from(0.42, 0.48), PRINT => 1.0, PART => 1.0 - c.from(0.1, 0.5), _ => 0.0 };
    if told > 0.0 {
        let v = verdict(&c.beat);
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(-8.4, 181.0 - 17.0 * v as f32, 96.0), way: Vec3::X * 70.0, much: 0.8 * told, hue: [0xFFF4D8, 0xFFB040, 0xFF4030][v] });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME => &[Heard(0.02, "servo", 0.5), Heard(0.30, "ratchet", 0.3), Heard(0.70, "click", 0.3)],
        CIRCLE => &[Heard(0.0, "ratchet", 0.5), Heard(0.34, "ratchet", 0.4), Heard(0.66, "ratchet", 0.4), Heard(0.95, "clamp", 0.4)],
        TAP => &[Heard(0.26, "clamp", 0.3), Heard(0.42, "tick", 0.7), Heard(0.48, "tick", 0.6), Heard(0.58, "tick", 0.7), Heard(0.64, "tick", 0.6), Heard(0.75, "tick", 0.7), Heard(0.79, "tick", 0.6), Heard(0.83, "tick", 0.6)],
        DOUBT => &[Heard(0.46, "tick", 0.8), Heard(0.66, "tick", 0.7), Heard(0.72, "tick", 0.7)],
        PINCH => &[Heard(0.38, "needle", 0.6), Heard(0.44, "zap", 0.4), Heard(0.78, "needle", 0.4)],
        LOOK | LOOK2 => &[Heard(0.16, "aperture", 0.5), Heard(0.46, "servo", 0.3), Heard(0.60, "aperture", 0.4)],
        PLAY => &[Heard(0.30, "click", 0.4), Heard(0.36, "zap", 0.4), Heard(0.49, "zap", 0.4), Heard(0.62, "zap", 0.4), Heard(0.75, "zap", 0.4)],
        GRADE => &[Heard(0.12, "pipe_note", 0.5), Heard(0.30, "bead", 0.4), Heard(0.50, "bead", 0.4)],
        GLANCE => &[Heard(0.18, "tick", 0.7), Heard(0.24, "tick", 0.7), Heard(0.33, "tick", 0.6), Heard(0.42, "tick", 0.7), Heard(0.48, "pipe_note", 0.4), Heard(0.54, "tick", 0.7), Heard(0.70, "tick", 0.6), Heard(0.82, "tick", 0.6)],
        CONFER => &[Heard(0.08, "chitter", 0.4), Heard(0.34, "chitter", 0.4), Heard(0.60, "chitter", 0.4), Heard(0.84, "click", 0.3)],
        TELL => &[Heard(0.03, "bell", 0.9), Heard(0.24, "bell", 0.6), Heard(0.46, "thud", 0.8)],
        PRINT => &[Heard(0.02, "ratchet", 0.5), Heard(0.16, "hydraulic", 0.6), Heard(0.50, "stamp", 1.0), Heard(0.64, "hydraulic", 0.4)],
        PART => &[Heard(0.05, "servo", 0.4), Heard(0.55, "ratchet", 0.4), Heard(0.90, "clamp", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::ASSAYER,
    draw: frame,
    calls: "the assayer",
    says: "Three of them go round whoever hangs there, and knock, and listen. In the end a bell rings, and then it is known what they are good for.",
    ways: &[
        Way { calls: "assay", says: "Every part of them, one after another, out of five. Then they agree on something.", plan: assay },
        Way { calls: "assay again", says: "Somebody has doubts. The same, slower, and all of it twice.", plan: again },
        Way { calls: "at a glance", says: "Nine seconds, and the stamp. It comes to the same nearly always.", plan: glance },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("reel", 0.3)),
    places: 0,
    ports: &[Port { at: [0.0, 90.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [0.0, 90.0, 0.0], way: [1.0, 0.0, 0.0] }],
    solid: &[
        [-70.0, 0.0, 78.0, 70.0, 130.0, 115.0],
        [72.0, 0.0, 28.0, 112.0, 110.0, 74.0],
        [-112.0, 0.0, 28.0, -72.0, 70.0, 74.0],
        [-106.0, 0.0, -70.0, -72.0, 96.0, -26.0],
        [72.0, 0.0, -68.0, 108.0, 36.0, -28.0],
        [84.0, 0.0, 84.0, 110.0, 150.0, 110.0],
        [-110.0, 0.0, 84.0, -84.0, 150.0, 110.0],
        [84.0, 0.0, -110.0, 110.0, 150.0, -84.0],
        [-110.0, 0.0, -110.0, -84.0, 150.0, -84.0],
    ],
}];
