//! What heads are kept in, what one of them is put to, and what the rest are thrown on.
//!
//! Whoever was the first to put six of them on a shelf had only thought of the room it saves. The shelf has been thought about since, by somebody who had read that eyes want to be
//! shut now and then, or they get dry; and so there is a lid over each of them now. It comes down when they sleep, and when somebody has said so. When one looks at one of them for long enough it is held out to
//! one, and turned to the left and to the right, and its hair is put straight.
//!
//! One of them has been given a desk. It keeps the books of a house, and it has got arms for that: they grow out of the wall behind it, and they are very good arms. They turn the page before it has got to the end of it.
//! When it gets hot one of them wipes its forehead. They have never yet done anything that it wanted them to.
//!
//! And whoever nobody has found any use for lies on a heap. Most of those are only heads. It is heavy, such a heap, and it is never quite still; and so one of them opens its mouth now and then, and another turns
//! its face to whoever has come. Nobody is in them. It is only the weight. One has to know that, to be able to work there.

use super::shapes::{turn_to, Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// A sheet of so many squares each way through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at the outside of it, and from
/// below upwards. The picture on it goes on from one square to the next.
fn sheet(m: &mut M, [nu, nv]: [usize; 2], big: [f32; 2], t: &str, c: Rgb, f: impl Fn(f32, f32) -> Vec3) {
    let at = |i: usize, j: usize| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (mut v, mut uv) = (vec![], vec![]);
    for j in 0..nv {
        for i in 0..nu {
            let p = [at(i, j + 1), at(i, j), at(i + 1, j), at(i + 1, j + 1)];
            if ((p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2])).length_squared() < 1e-6 {
                continue;
            }
            for q in p {
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            let (a, b) = ([i as f32, i as f32 + 1.0].map(|k| k / nu as f32 * big[0] / 32.0), [(nv - j - 1) as f32, (nv - j) as f32].map(|k| k / nv as f32 * big[1] / 32.0));
            uv.push([[a[0], b[0]], [a[0], b[1]], [a[1], b[1]], [a[1], b[0]]].map(Vec2::from));
            v.push((p, 0.0));
        }
    }
    let from = m.q.len();
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
    for (q, uv) in m.q[from..].iter_mut().zip(uv) {
        q.uv = uv;
    }
}
/// A pipe as `M::horn` makes one, but open at both ends, for whatever ends in something else. (There are thirty of those racks in one hall.)
fn pipe(m: &mut M, pts: &[[f32; 3]], r: &[f32], n: usize, t: &str, c: Rgb) {
    let p: Vec<Vec3> = pts.iter().map(|p| Vec3::from(*p)).collect();
    let way = |i: usize| (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = if way(0).y.abs() > 0.7 { Vec3::X } else { Vec3::Y };
    let mut rings: Vec<Vec<Vec3>> = vec![];
    for (i, at) in p.iter().enumerate() {
        let w = way(i);
        x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
        let (z, r) = (x.cross(w), r[i.min(r.len() - 1)]);
        rings.push((0..n).map(|k| { let (s, c) = ((k as f32 + 0.5) / n as f32 * TAU).sin_cos(); *at + (x * c + z * s) * r }).collect());
    }
    let mut from = 0.0;
    for i in 0..p.len() - 1 {
        let (a, b, l, mid) = (&rings[i], &rings[i + 1], (p[i + 1] - p[i]).length(), (p[i] + p[i + 1]) * 0.5);
        let v = (0..n).map(|k| {
            let j = (k + 1) % n;
            let q = [b[k], a[k], a[j], b[j]];
            let out = (q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2]);
            (if out.dot((q[0] + q[2]) * 0.5 - mid) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }, from)
        });
        let most = r[i.min(r.len() - 1)].max(r[(i + 1).min(r.len() - 1)]);
        m.faces(mid, Vec3::new(most, l * 0.5, most) * 0.96, Quat::from_rotation_arc(Vec3::Y, (p[i + 1] - p[i]).normalize_or(Vec3::Y)), t, c, v);
        from += l;
    }
}
/// Which way somebody has to be turned who sits there and is to look at that: to their left or right, and up or down, degrees; and no further than a neck goes.
fn towards(from: Vec3, to: Vec3, most: f32) -> [f32; 2] {
    let d = to - from;
    [(-d.x).atan2(-d.z).to_degrees().clamp(-most, most), d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-24.0, 24.0)]
}
/// Shut and open again, so many times a minute and never two of them together: 0 .. 1.
fn blink(c: &Cue, every: f32, which: f32) -> f32 {
    let k = (c.now / every + which * 0.377).fract() * every;
    // (now and then twice)
    let twice = hash01((c.now / every + which * 0.377).floor().max(0.0) as u64, &[which as i64, 0xB1]) < 0.3;
    hump(k / 0.34).max(if twice { hump((k - 0.46) / 0.30) } else { 0.0 })
}

// ======================================================================================== six of them, in two rows

/// The rack. There are up to thirty of them in one house, and so it does with very few faces.
pub mod rack {
    use super::*;

    // ---- the beats: one is brought forward
    const NOTICE: u8 = 1;
    const OUT: u8 = 2;
    const SIDE: u8 = 3;
    const HAIR: u8 = 4;
    const HELD: u8 = 5;
    const BESIDE: u8 = 6;
    const BACK: u8 = 7;
    // ---- they are shut
    const FALL: u8 = 8;
    const PRESS: u8 = 9;
    const STILL: u8 = 10;
    // ---- and opened
    const BLINK: u8 = 11;
    const RISE: u8 = 12;
    const LIFT: u8 = 13;
    const LOOK: u8 = 14;
    // ---- and dusted
    const FETCH: u8 = 15;
    const DUST: u8 = 16;
    const FLICK: u8 = 17;
    const HOME: u8 = 18;
    /// Which of the ways it is that leaves them shut. (`Beat::arg` of whoever idles, if whoever runs it says there how it was left: one more than the way.)
    const SHUT: u8 = 1;

    // ---- the joints
    const LID: [[u8; 3]; 6] = [[1, 2, 3], [4, 5, 6], [7, 8, 9], [10, 11, 12], [13, 14, 15], [16, 17, 18]];
    /// what holds one of them: a shoulder, an elbow, and the cup
    const NECK: [[u8; 3]; 6] = [[20, 21, 22], [23, 24, 25], [26, 27, 28], [29, 30, 31], [32, 33, 34], [35, 36, 37]];
    const BELLY: u8 = 40;
    const CAR: u8 = 41;
    const ARM: [u8; 3] = [42, 43, 44];

    /// Where the ends of the necks go (`berths::seat_at` has them in the same order): the lower row, and then the upper one.
    const SHELF: [[f32; 3]; 6] = [[-20.6, 25.2, -0.6], [0.0, 25.2, -0.6], [20.6, 25.2, -0.6], [-20.6, 48.6, -0.6], [0.0, 48.6, -0.6], [20.6, 48.6, -0.6]];
    /// Half the width of an eye, how far its middle is over the end of a neck, and how far out from that the lids go.
    const WIDE: f32 = 9.9;
    const HIGH: f32 = 6.4;
    const LIDS: f32 = 12.4;
    /// Where the lids are as they are drawn, one behind another under the brow: from here to there, degrees up from the front. And so much further down goes the last of them.
    const UP: [f32; 2] = [60.0, 101.0];
    const DOWN: f32 = 98.0;
    /// So far under the end of a neck is the wrist of what holds it.
    const WRIST: f32 = 2.3;
    /// The rail, and where the arm waits on it; and how long its hand is, one way and the other: at the one end there is a brush, and at the other a finger.
    const RAIL: Vec3 = Vec3::new(31.4, 43.4, -10.0);
    const TIP: f32 = 5.8;

    fn middle(i: usize) -> Vec3 {
        Vec3::from(SHELF[i]) + Vec3::Y * HIGH
    }
    /// On the ball of an eye: so far across, -1..1, so many degrees up from the front of it, and so far out from its middle.
    fn ball(i: usize, x: f32, deg: f32, r: f32) -> Vec3 {
        let (s, c) = deg.to_radians().sin_cos();
        let k = (1.0 - x.abs().powf(3.0)).max(0.0).powf(1.0 / 3.0);
        middle(i) + Vec3::new(x * WIDE, s * r * k, -c * r * k)
    }
    /// From the left to the right of whoever stands before it; the corners are narrower than the middle.
    fn over(u: f32) -> f32 {
        let x = 1.0 - 2.0 * u;
        x.signum() * x.abs().powf(0.72)
    }

    /// What it is made of: the skull of it, the bone round every eye, the lids, what is on the edge of them, and whatever is bright.
    struct Stuffs {
        skull: (&'static str, Rgb),
        bone: (&'static str, Rgb),
        lid: (&'static str, Rgb),
        lash: (&'static str, Rgb),
        rail: (&'static str, Rgb),
    }
    fn stuffs(k: &Skin) -> Stuffs {
        let (lid, lash, rail) = match (k.tier, k.kuro) {
            (0, _) => (("tin", hx(0x9A7A62)), ("rust_plate", W), ("rust_plate", W)),
            (1, false) => (("plastic", hx(0x8E9A8C)), ("steel_dark", W), ("steel_dark", W)),
            (1, true) => (("steel_dark", W), ("brushed", W), ("steel_dark", W)),
            (_, true) => (("cladding_black", hx(0xE8E8FF)), ("neon_bar_pink", W), ("brushed", W)),
            // (old porcelain, and it has been wiped every day)
            (2, _) => (("ceramic", hx(0xE4D8CC)), ("cast_black", W), ("brass", OILED)),
            _ => (("ceramic", hx(0xF4EAE0)), ("cast_black", W), ("brass", W)),
        };
        let skull = match (k.tier, k.kuro) { (0, _) => ("rust_heavy", W), (1, false) => ("cast_iron", W), (_, true) if k.tier > 1 => ("bio_plate", hx(0xD8D8E8)), _ => ("cast_black", W) };
        Stuffs { skull, bone: (k.bone, k.tint), lid, lash, rail }
    }

    pub fn frame(m: &mut M, s: &Look, f: f32) {
        let k = Skin::of(s);
        let on = f > 0.5;
        let Stuffs { skull: (skull, sc), bone: (bone, bc), lid, lash, rail } = stuffs(&k);
        for i in 0..6 {
            let [x, y, z] = SHELF[i];
            // ---- the skull of it, round every eye: a cheek under it, and a brow over it, that comes out in the middle and goes in where there is another beside it
            let across = |u: f32| x + 10.3 * (1.0 - 2.0 * u);
            let bulge = |u: f32| (u * PI).sin();
            let low = |u: f32| ball(i, over(u), -43.0, 12.6);
            sheet(m, [4, 1], [20.6, 9.0], skull, sc, |u, v| Vec3::new(across(u), y - 5.4, -7.2).lerp(low(u) + Vec3::new(0.0, -1.5, -0.4), v));
            sheet(m, [4, 1], [20.6, 2.0], bone, bc, |u, v| low(u) + Vec3::new(0.0, 0.2 - 1.7 * (1.0 - v), -0.4 * (1.0 - v)));
            sheet(m, [4, 1], [20.6, 3.4], skull, sc, |u, v| ball(i, over(u), 49.0, 13.0).lerp(Vec3::new(across(u), y + 17.2, -8.0 - 2.6 * bulge(u)), v));
            // ---- the lids: three plates, and lashes on the last of them, so that one sees when it is shut
            for (n, id) in LID[i].into_iter().enumerate() {
                let r = LIDS - 0.45 * n as f32;
                m.joint(id, middle(i).to_array(), |m| {
                    // (towards the edge there is a little blood in it)
                    let c = if k.tier > 1 && !k.kuro { lid.1.lerp(hx(0xC89888), 0.05 + 0.20 * n as f32) } else { lid.1.scale(1.0 - 0.07 * n as f32) };
                    sheet(m, [4, 1], [20.0, 8.6], lid.0, c, |u, v| ball(i, over(u), UP[0] + (UP[1] - UP[0]) * v, r));
                    if n == 2 {
                        m.glow = on && k.kuro && k.tier > 1;
                        m.faces(middle(i), Vec3::new(9.0, 6.0, 6.0), Quat::IDENTITY, lash.0, lash.1, (0..7).map(|j| {
                            let x = (j as f32 - 3.0) / 3.0 * 0.86;
                            let tip = ball(i, x * 1.08, UP[0] - 6.0, r + 4.4);
                            ([ball(i, x + 0.05, UP[0] + 0.5, r), tip + Vec3::X * 0.1, tip - Vec3::X * 0.1, ball(i, x - 0.05, UP[0] + 0.5, r)], 0.0)
                        }));
                        m.glow = false;
                    }
                });
            }
            // ---- what holds them: an arm that lies folded behind them, and a cup
            let w = side(i);
            let (a, b, c) = ([x - w * 4.0, y - WRIST, 7.0], [x + w * 7.0, y - WRIST, 7.6], [x, y - WRIST, z]);
            m.joint(NECK[i][0], a, |m| {
                pipe(m, &[a, b], &[1.5, 1.1], 4, bone, bc);
                m.joint(NECK[i][1], b, |m| {
                    pipe(m, &[b, c], &[1.4, 1.0], 4, "windpipe", hx(0x9A9AA2));
                    m.joint(NECK[i][2], c, |m| {
                        pipe(m, &[[x, y - 3.6, z], [x, y - 0.3, z]], &[1.7, 4.1], 6, rail.0, rail.1);
                        m.mat(x, y - 0.3, z, 5.6, 5.6, 0.0, "copper", W);
                    });
                });
            });
            // whose it was is a question for the ledger
            m.pic(x, y - 5.0, -9.7, 7.4, 2.9, [-14.0, 0.0, 0.0], if s.h(20 + i as i64) < 0.3 { "bio_tag" } else { "label" }, hx(0xE0D4BC));
        }
        // ---- between the rows it goes in, and a rail runs there
        for i in 0..3 {
            let x = SHELF[i][0];
            sheet(m, [4, 1], [20.6, 3.0], skull, sc, |u, v| Vec3::new(x + 10.3 * (1.0 - 2.0 * u), 42.4 + 0.8 * v, -8.0 - 2.6 * (u * PI).sin() * (1.0 - v) + 0.8 * v));
        }
        pipe(m, &[[-33.0, RAIL.y, -9.2], [33.0, RAIL.y, -9.2]], &[0.8], 4, rail.0, rail.1);
        // ---- over them a shell, and behind them it is dark
        sheet(m, [4, 2], [62.0, 18.0], skull, sc, |u, v| {
            let x = 31.0 * (1.0 - 2.0 * u);
            let up = 1.0 - (x / 31.0).powi(2) * 0.8;
            if v < 0.1 { Vec3::new(x, 65.8, -8.0 - 2.6 * (((x / 20.6 + 0.5).rem_euclid(1.0)) * PI).sin()) } else if v < 0.9 { Vec3::new(x, 68.6 + 3.4 * up, -1.0) } else { Vec3::new(x, 67.4 + 1.6 * up, 9.4) }
        });
        m.pic(0.0, 19.6, 9.0, 62.0, 48.4, [0.0; 3], "bio_vein", hx(0x5A4844));
        m.pic(0.0, 19.6, 9.5, 62.4, 48.4, [0.0, 180.0, 0.0], skull, sc);
        for r in 0..2 {
            let y = SHELF[r * 3][1];
            for w in LR {
                pipe(m, &[[w * 10.3, y - 5.4, -8.2], [w * 10.3, y + 6.4, -6.8], [w * 10.3, y + 17.4, -8.4]], &[1.2, 2.3, 1.1], 4, skull, sc);
            }
        }
        // ---- legs, and between them what all of them live on
        for w in LR {
            pipe(m, &[[w * 32.4, 0.0, -7.6], [w * 30.8, 13.0, -4.4], [w * 32.6, 31.0, -6.4], [w * 31.0, 50.0, -5.4], [w * 31.6, 68.0, -5.0]], &[1.5, 2.0, 3.0, 1.9, 2.6], 5, bone, bc);
            pipe(m, &[[w * 31.6, 0.0, 8.0], [w * 31.0, 67.0, 8.0]], &[1.3], 4, bone, bc);
            sheet(m, [1, 1], [14.0, 50.0], skull, sc, |u, v| Vec3::new(w * 31.4, 19.0 + 48.6 * v, if w > 0.0 { 8.0 - 13.0 * u } else { -5.0 + 13.0 * u }));
        }
        m.joint(BELLY, [0.0, 10.5, -0.5], |m| {
            pipe(m, &[[-29.0, 14.0, 1.0], [-21.0, 11.4, 0.0], [-8.0, 10.2, -0.6], [8.0, 10.2, -0.6], [21.0, 11.4, 0.0], [29.0, 14.0, 1.0]], &[1.0, 6.6, 8.4, 8.4, 6.6, 1.0], 7, if k.tier == 0 { "rust_plate" } else { "bio_plate" }, hx(0xD0C4C0));
        });
        for q in &SHELF[..3] {
            pipe(m, &[[q[0] + 1.0, 16.0, 5.0], [q[0] + 3.0, 24.0, 7.8], [q[0] + 6.0, 45.0, 7.8]], &[1.2], 4, "cable_black", W);
        }
        // ---- the arm: it runs along between the rows, and waits at the end of that with its elbow down
        m.joint(CAR, RAIL.to_array(), |m| {
            m.t(RAIL.x, RAIL.y - 1.9, RAIL.z + 0.4, 4.4, 3.8, 2.4, skull, sc);
            m.pic(RAIL.x, RAIL.y - 1.4, RAIL.z - 0.95, 2.8, 2.8, [0.0; 3], "lens", W);
        });
        let (a, b, c) = (RAIL.to_array(), [RAIL.x + 1.6, RAIL.y - 12.4, RAIL.z - 0.3], [RAIL.x - 1.4, RAIL.y - 1.4, RAIL.z - 0.4]);
        m.joint(ARM[0], a, |m| {
            pipe(m, &[a, b], &[1.1, 0.8], 4, bone, bc);
            m.joint(ARM[1], b, |m| {
                pipe(m, &[b, c], &[0.9, 0.6], 4, bone, bc.scale(1.05));
                m.joint(ARM[2], c, |m| {
                    let at = |y: f32| [c[0], c[1] + y, c[2]];
                    pipe(m, &[at(0.8), at(-1.4)], &[0.7, 1.0], 4, rail.0, rail.1);
                    pipe(m, &[at(-1.4), at(-3.4), at(-TIP)], &[0.9, 1.9, 0.7], 4, "hair", IVORY);
                    pipe(m, &[at(0.8), at(3.4), at(TIP)], &[0.6, 0.7, 0.14], 3, bone, bc.scale(1.1));
                });
            });
        });
    }
    fn side(i: usize) -> f32 {
        if i % 3 == 2 { -1.0 } else { 1.0 }
    }

    // ------------------------------------------------------------------------------------ how it stands

    /// One of the places, at one moment: how far the lid is down, 0 as it is drawn .. 1 shut; how far the cup is from where it was drawn; and how whoever stands in it is turned: to their
    /// left, up, and over to one side, degrees.
    #[derive(Clone, Copy)]
    struct Stand {
        shut: f32,
        out: Vec3,
        yaw: f32,
        nod: f32,
        roll: f32,
    }
    impl Stand {
        fn to(self, o: Stand, k: f32) -> Stand {
            let l = |a: f32, b: f32| a + (b - a) * k;
            Stand { shut: l(self.shut, o.shut), out: self.out.lerp(o.out, k), yaw: l(self.yaw, o.yaw), nod: l(self.nod, o.nod), roll: l(self.roll, o.roll) }
        }
        fn faces(self, i: usize, to: Vec3, k: f32) -> Stand {
            let [yaw, nod] = towards(Vec3::from(SHELF[i]) + self.out + Vec3::Y * 6.0, to, 40.0);
            self.to(Stand { yaw, nod: nod * 0.8, ..self }, k)
        }
    }
    /// Is it the one that is held out just now, and is it the one beside that?
    fn about(c: &Cue) -> usize {
        (c.beat.arg & 7).min(5) as usize
    }
    /// The one next to it in the row.
    fn next_to(i: usize, right: bool) -> usize {
        let (r, n) = (i / 3 * 3, i % 3);
        r + match (n, right) { (0, _) => 1, (2, _) => 1, (_, true) => 2, _ => 0 }
    }
    /// Nobody wants anything of it. They stand there and breathe; whoever speaks is looked at by the others; and whoever comes near, by one after another, and the last of them is a little late.
    fn rests(c: &Cue, i: usize) -> Stand {
        let (s, n) = (c.seats[i], i as f32);
        let me = middle(i);
        if !s.here {
            // the cup is held out, as one holds out one's hand
            return Stand { shut: 0.26 + 0.05 * c.sway(0.05, n * 0.21), out: Vec3::new(0.0, 0.3 * c.sway(0.07, n * 0.31), -3.4 - 0.6 * c.sway(0.06, n * 0.17)), yaw: 9.0 * c.sway(0.043, n * 0.29), nod: -13.0 + 3.0 * c.sway(0.05, n * 0.13), roll: 0.0 };
        }
        let fear = s.fear.clamp(0.0, 1.0);
        let shake = fear * fear * (c.now * 41.0 + n * 2.0).sin();
        let awake = s.awake.clamp(0.0, 1.0);
        // (whoever sleeps has it dark, but for the chin; and whoever is afraid is drawn in a little, and has a lid between them and that)
        let shut = 0.50 + (0.07 + 0.20 * fear - 0.09 * s.voice.min(1.0) - 0.50) * awake;
        let q = Stand { shut, out: Vec3::new(0.0, 0.25 * c.sway(0.16, n * 0.37), 1.5 * fear * awake + 0.2 * c.sway(0.11, n * 0.2)), yaw: awake * (7.0 * c.sway(0.051, n * 0.23) + 4.0 * c.sway(0.023, n * 0.41)) + 0.7 * shake, nod: 1.6 * c.sway(0.08, n * 0.31) - 9.0 * (1.0 - awake), roll: 1.4 * c.sway(0.031, n * 0.57) + 3.0 * (1.0 - awake) };
        let q = Stand { shut: q.shut + (1.0 - q.shut) * blink(c, 5.3 + 0.9 * n, n) * awake, ..q };
        // ---- somebody stands there
        let q = match c.eye {
            Some(e) => {
                let far = (e - Vec3::new(0.0, 46.0, -10.0)).length();
                let from = 164.0 - 0.95 * (SHELF[i][0] - e.x).abs().min(62.0) - 6.0 * (i / 3) as f32;
                q.faces(i, e, awake * (1.0 - ease(((far - from) / 30.0).clamp(0.0, 1.0))))
            }
            None => q,
        };
        // ---- one of the others says something
        let (who, loud) = (0..6).map(|k| (k, c.seats[k].voice)).fold((i, 0.0f32), |a, b| if b.1 > a.1 { b } else { a });
        if who == i { q } else { q.faces(i, middle(who) + Vec3::new(0.0, 0.0, -9.0), awake * ease((loud * 1.8 - 0.06 * (me - middle(who)).length() / 10.0).clamp(0.0, 1.0))) }
    }
    /// Held out, for somebody to look at.
    fn held(c: &Cue, i: usize) -> Stand {
        let low = if i < 3 { 1.0 } else { 0.0 };
        let q = Stand { shut: 0.0, out: Vec3::new(0.0, 2.7 + 0.25 * c.sway(0.3, 0.0), -13.4 + 0.3 * c.sway(0.21, 0.2)), yaw: 0.0, nod: 9.0 * low, roll: 0.0 };
        match c.eye { Some(e) => q.faces(i, e, 0.75), None => q }
    }
    /// Those that nobody has asked for: their lids are let down half way for so long.
    fn dimmed(c: &Cue, i: usize, about: usize) -> Stand {
        let q = rests(c, i);
        if !c.seats[i].here { return q }
        let q = Stand { shut: q.shut.max(0.58), ..q }.faces(i, middle(about) + Vec3::new(0.0, 0.0, -13.0), 0.9 * c.seats[i].awake);
        // (whoever has a great deal of hair has it under the lid as well)
        Stand { out: q.out + Vec3::new(0.0, -1.2, 2.6), yaw: q.yaw.clamp(-28.0, 28.0), ..q }
    }
    /// In which order it goes along them: which of them is the `n`th.
    fn order(by: u8) -> [usize; 6] {
        match by & 3 { 0 => [3, 4, 5, 0, 1, 2], 1 => [5, 4, 3, 2, 1, 0], 2 => [4, 3, 5, 1, 0, 2], _ => [0, 3, 1, 4, 2, 5] }
    }
    fn stand(c: &Cue, i: usize) -> Stand {
        let b = c.beat;
        let p = about(c);
        let rest = rests(c, i);
        let rank = order(b.arg).iter().position(|k| *k == i).unwrap_or(0) as f32;
        let shut = Stand { shut: 1.0, out: Vec3::new(0.0, -1.4, 3.0), yaw: 0.0, nod: -4.0, roll: 0.0 };
        match b.what {
            // ---- one is brought forward
            NOTICE | OUT | SIDE | HAIR | HELD | BESIDE | BACK if i == p => {
                let out = held(c, i);
                match b.what {
                    NOTICE => Stand { shut: rest.shut * (1.0 - c.from(0.1, 0.7)), nod: rest.nod + 4.0 * c.from(0.2, 0.9), ..rest },
                    OUT => {
                        // up over the edge of it, and then out
                        let a = Stand { shut: 0.0, nod: rest.nod + 4.0, ..rest };
                        let up = Stand { out: rest.out + Vec3::new(0.0, 2.9, -0.8), ..a };
                        a.to(up, c.from(0.0, 0.28)).to(out, c.from(0.2, 0.96))
                    }
                    SIDE => {
                        // (and a little further than one would turn one's own)
                        let w = if b.arg & 8 == 0 { 1.0 } else { -1.0 };
                        let k = c.over(0.02, 0.38, 0.70, 1.0);
                        Stand { yaw: out.yaw + (w * 58.0 - out.yaw) * k, nod: out.nod * (1.0 - k) + 5.0 * k, roll: -w * 5.0 * k, ..out }
                    }
                    HAIR => {
                        let k = c.over(0.06, 0.26, 0.86, 1.0);
                        Stand { yaw: out.yaw * (1.0 - k), nod: out.nod + (-9.0 - out.nod) * k + 2.0 * (c.k * TAU * 2.0).sin() * k, roll: 4.0 * (c.k * TAU).sin() * k, ..out }
                    }
                    HELD => { let w = if b.arg & 8 == 0 { 1.0 } else { -1.0 }; let k = c.over(0.0, 0.4, 0.75, 1.0); Stand { roll: w * 11.0 * k, out: out.out + Vec3::new(0.0, 0.5, -0.5) * k, ..out } }
                    BESIDE => { let n = next_to(i, b.arg & 8 != 0); let k = c.over(0.42, 0.56, 0.74, 0.86); let w = if SHELF[n][0] > SHELF[i][0] { -1.0 } else { 1.0 }; Stand { yaw: out.yaw + (w * 44.0 - out.yaw) * k, ..out } }
                    _ => {
                        let up = Stand { out: rest.out + Vec3::new(0.0, 2.9, -0.8), shut: 0.0, ..rest };
                        let home = out.to(up, c.from(0.0, 0.62)).to(rest, thud(c.from(0.60, 0.78)));
                        // (and it is let have a moment to itself)
                        Stand { shut: home.shut + (0.62 - home.shut) * c.over(0.62, 0.80, 0.86, 1.0), ..home }
                    }
                }
            }
            BESIDE if i == next_to(p, b.arg & 8 != 0) => {
                // or this one: it is brought up beside it; they are turned to each other, once; and it is let go of
                let (a, out) = (dimmed(c, i, p), Stand { out: Vec3::new(0.0, 2.7, -11.6), ..held(c, i) });
                let w = if SHELF[p][0] > SHELF[i][0] { -1.0 } else { 1.0 };
                let q = a.to(Stand { out: Vec3::new(0.0, 2.9, -0.8), shut: 0.0, ..a }, c.from(0.0, 0.12)).to(out, c.from(0.08, 0.40));
                let q = Stand { yaw: q.yaw + (w * 44.0 - q.yaw) * c.over(0.42, 0.56, 0.74, 0.86), ..q };
                q.to(a, c.from(0.76, 0.98))
            }
            NOTICE => rest.to(dimmed(c, i, p), c.from(0.08 + 0.06 * rank, 0.46 + 0.09 * rank)),
            OUT | SIDE | HAIR | HELD | BESIDE => dimmed(c, i, p),
            BACK => dimmed(c, i, p).to(rest, c.from(0.40 + 0.06 * rank, 0.66 + 0.06 * rank)),
            // ---- they are shut, one after another. One of them does not go all the way
            FALL => {
                let at = 0.03 + 0.125 * rank;
                let to = if i == (b.arg >> 3 & 7) as usize { 0.70 } else { 1.0 };
                Stand { shut: rest.shut + (to - rest.shut) * thud(c.from(at, at + 0.24)).min(1.02), ..rest.to(shut, c.from(at, at + 0.16)) }
            }
            PRESS if i == p => Stand { shut: 0.70 + 0.30 * c.from(0.34, 0.64), ..shut },
            // (and one of them looks whether it is over)
            STILL if i == p && b.arg & 7 < 6 => Stand { shut: 1.0 - 0.27 * c.over(0.30, 0.46, 0.62, 0.70), yaw: 24.0 * (c.from(0.40, 0.62) * TAU).sin(), out: Vec3::new(0.0, -0.8, 1.4), ..shut },
            PRESS | STILL => shut,
            // ---- they are opened: all of them are shut first, if they were not; and they flutter, as eyes do in the morning
            BLINK => rest.to(shut, c.from(0.0, 0.5)),
            RISE => {
                let at = 0.03 + 0.125 * rank;
                let k = c.from(at, at + 0.12) * 0.42 - 0.34 * c.over(at + 0.10, at + 0.16, at + 0.17, at + 0.24) + 0.58 * c.from(at + 0.18, at + 0.34);
                let slow = i == (b.arg >> 3 & 7) as usize;
                Stand { shut: 1.0 + (rest.shut - 1.0) * if slow { 0.16 * c.from(at, at + 0.2) } else { k }, ..shut.to(rest, c.from(at + 0.1, at + 0.34)) }
            }
            LIFT if i == p => { let was = 1.0 + (rest.shut - 1.0) * 0.16; Stand { shut: was + (rest.shut - was) * c.from(0.34, 0.62), nod: rest.nod + 6.0 * c.over(0.4, 0.62, 0.7, 1.0), ..rest } }
            LOOK => { let q = rest; match c.eye { Some(e) => q.faces(i, e, c.over(0.05, 0.25, 0.7, 1.0) * c.seats[i].awake), None => Stand { yaw: q.yaw * (1.0 - c.over(0.05, 0.25, 0.7, 1.0)), ..q } } }
            // ---- whoever is dusted bows their head for it
            DUST if i == p => {
                let w = if b.arg & 8 == 0 { 1.0 } else { -1.0 };
                let k = c.over(0.02, 0.24, 0.80, 1.0);
                if !c.seats[i].here { return rest.to(Stand { out: Vec3::new(0.0, 0.6, -7.0), yaw: 0.0, nod: 0.0, ..rest }, k) }
                rest.to(Stand { shut: 0.0, out: Vec3::new(0.0, 1.6, -8.4), yaw: w * 26.0 * (c.from(0.25, 0.85) * TAU * 0.75).cos(), nod: -17.0, roll: 0.0 }, k)
            }
            _ => rest,
        }
    }

    /// The arm: how far along the rail, where the tip of what it uses is, which way that points, and whether it is the brush, 0, or the finger, 1.
    #[derive(Clone, Copy)]
    struct Hand {
        car: f32,
        tip: Vec3,
        way: Vec3,
        finger: f32,
    }
    impl Hand {
        fn to(self, o: Hand, k: f32) -> Hand {
            Hand { car: self.car + (o.car - self.car) * k, tip: self.tip.lerp(o.tip, k), way: self.way.lerp(o.way, k).normalize_or(Vec3::NEG_Y), finger: self.finger + (o.finger - self.finger) * k }
        }
        /// The same by a way that goes round through the open.
        fn by(self, o: Hand, k: f32, out: f32) -> Hand {
            let h = self.to(o, k);
            Hand { tip: h.tip + Vec3::NEG_Z * out * hump(k), ..h }
        }
    }
    fn waits(c: &Cue) -> Hand {
        Hand { car: RAIL.x, tip: RAIL + Vec3::new(-1.4 + 0.3 * c.sway(0.13, 0.0), -1.4 - TIP + 0.5 * c.sway(0.09, 0.2), -0.6), way: Vec3::new(0.10 * c.sway(0.11, 0.4), -1.0, -0.06), finger: 0.0 }
    }
    /// Beside a place, so that nobody has it before their face.
    fn beside(i: usize) -> f32 {
        (SHELF[i][0] + if i % 3 == 0 { 9.6 } else { -9.6 }).clamp(-27.0, 31.0)
    }
    /// On the hair of whoever is in that place, wherever that is just now: across, up and forward from the end of the neck, as they have it.
    fn on(s: &Stand, i: usize, at: Vec3) -> Vec3 {
        Vec3::from(SHELF[i]) + s.out - Vec3::Y * WRIST + turned(s.nod, s.yaw, s.roll) * (at + Vec3::Y * WRIST)
    }
    /// Over the crown from behind, down to the brow, and off; and so many times.
    fn strokes(c: &Cue, s: &Stand, i: usize, a: f32, b: f32, times: f32) -> Hand {
        let u = ((c.k - a) / (b - a)).clamp(0.0, 1.0) * times;
        let (n, k) = (u.floor().min(times - 1.0), if u >= times { 1.0 } else { u.fract() });
        // (each a little beside the last)
        let x = (n - (times - 1.0) * 0.5) * 3.4;
        let down = ease((k / 0.66).min(1.0));
        let back = ease(((k - 0.66) / 0.34).clamp(0.0, 1.0)) * if n + 1.0 < times { 1.0 } else { 0.0 };
        let at = Vec3::new(x + 1.2 * down, 14.4 - 1.9 * down * down, 1.5 - 9.0 * down).lerp(Vec3::new(x + 3.4, 14.4, 1.5), back) + Vec3::new(0.0, 2.6 * hump(back), -2.4 * hump(back));
        Hand { car: beside(i), tip: on(s, i, at), way: Vec3::new(0.0, -0.86, 0.50).lerp(Vec3::new(0.0, -0.35, 0.94), down * (1.0 - back)), finger: 0.0 }
    }
    /// The finger on the lid of an eye, so far down as that is.
    fn on_lid(i: usize, shut: f32) -> Hand {
        let deg = UP[0] - DOWN * shut + 13.0;
        let w = (beside(i) - SHELF[i][0]).signum();
        // (from under it, if it is one of the upper ones, and from over it, if it is one of the lower)
        Hand { car: beside(i), tip: ball(i, 0.10 * w, deg, LIDS + 0.3), way: Vec3::new(-0.42 * w, if i < 3 { -0.62 } else { 0.50 }, 0.76).normalize(), finger: 1.0 }
    }
    fn hand(c: &Cue) -> Hand {
        let b = c.beat;
        let p = about(c);
        let rest = waits(c);
        // half way there, out of everybody's way
        let near = |i: usize| Hand { car: beside(i), tip: Vec3::new(beside(i), if i < 3 { 40.0 } else { 58.0 }, -19.0), way: Vec3::new(0.0, -0.8, 0.6), finger: 0.0 };
        match b.what {
            HAIR => {
                let s = stand(c, p);
                rest.by(near(p), c.from(0.0, 0.14), 4.0).to(strokes(c, &s, p, 0.24, 0.80, 2.0), c.from(0.12, 0.26)).to(near(p), c.from(0.80, 0.90)).by(rest, c.from(0.88, 1.0), 4.0)
            }
            PRESS => {
                // as one shuts somebody's eyes
                let l = on_lid(p, 0.70 + 0.30 * c.from(0.34, 0.64));
                let n = Hand { finger: 1.0, way: l.way, ..near(p) };
                rest.by(n, c.from(0.0, 0.22), 4.0).to(l, c.from(0.18, 0.34)).to(n, c.from(0.78, 0.88)).by(rest, c.from(0.86, 1.0), 4.0)
            }
            LIFT => {
                let r = rests(c, p).shut;
                let was = 1.0 + (r - 1.0) * 0.16;
                let shut = was + (r - was) * c.from(0.34, 0.62);
                // (from under it)
                let at = ball(p, 0.12, UP[0] - DOWN * shut - 3.0, LIDS + 1.2);
                let l = Hand { car: beside(p), tip: at, way: Vec3::new(-0.3 * (beside(p) - SHELF[p][0]).signum(), 0.45, 0.8).normalize(), finger: 1.0 };
                let n = Hand { finger: 1.0, way: l.way, ..near(p) };
                rest.by(n, c.from(0.0, 0.22), 4.0).to(l, c.from(0.18, 0.34)).to(n, c.from(0.70, 0.84)).by(rest, c.from(0.82, 1.0), 4.0)
            }
            FETCH => { let n = near(p); let k = c.from(0.0, 0.8); let h = rest.by(n, k, 5.0); Hand { way: turned(0.0, 0.0, 34.0 * (c.since() * 19.0).sin() * c.over(0.45, 0.55, 0.75, 0.9)) * h.way, ..h } }
            DUST => {
                let s = stand(c, p);
                let on = if c.seats[p].here {
                    strokes(c, &s, p, 0.24, 0.80, 2.0)
                } else {
                    // there is nobody. It is wiped out all the same, all the way round
                    let (sin, cos) = (c.from(0.2, 0.86) * TAU * 2.0).sin_cos();
                    Hand { car: beside(p), tip: on(&s, p, Vec3::new(2.2 * cos, 0.9, 2.2 * sin)), way: Vec3::new(-0.3 * cos, -1.0, 0.5 - 0.3 * sin).normalize(), finger: 0.0 }
                };
                near(p).to(on, c.over(0.02, 0.24, 0.82, 1.0))
            }
            FLICK => { let n = near(p); Hand { tip: n.tip + Vec3::new(0.0, 0.0, -3.0 * c.over(0.0, 0.3, 0.7, 1.0)), way: turned(0.0, 0.0, 46.0 * (c.since() * 23.0).sin() * c.over(0.12, 0.3, 0.6, 0.86)) * n.way, ..n } }
            HOME => near(p).by(rest, c.from(0.05, 1.0), 5.0),
            _ => rest,
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        // what they live on goes on breathing, a little quicker when somebody in there is afraid
        let fear = c.seats[..6].iter().map(|s| s.fear * s.here as u8 as f32).fold(0.0, f32::max);
        let b = 0.5 + 0.5 * c.sway(0.13, 0.0) + 0.18 * fear * c.sway(0.71, 0.3);
        j.size(BELLY, Vec3::new(1.0, 0.96 + 0.09 * b, 0.97 + 0.07 * b));
        for i in 0..6 {
            let mut s = stand(c, i);
            if c.is(IDLE) && c.beat.arg == 1 + SHUT { s = Stand { shut: 1.0, out: Vec3::new(0.0, -1.4, 3.0), yaw: 0.0, nod: -4.0, roll: 0.0 } }
            // (the last goes all the way, the one before it two thirds of it, and the first only as far as it has to)
            for (id, by) in LID[i].into_iter().zip([24.0, 61.0, DOWN]) {
                j.turn(id, Vec3::X, -by * s.shut);
            }
            j.reach(NECK[i], Vec3::from(SHELF[i]) - Vec3::Y * WRIST + s.out, Vec3::new(side(i), 0.0, 0.6));
            j.face(NECK[i][2], turned(s.nod, s.yaw, s.roll), 1.0);
        }
        let h = hand(c);
        let x = Vec3::X * (h.car - RAIL.x);
        j.slide(CAR, x).slide(ARM[0], x);
        // (the finger is at the other end of it)
        let down = both(Vec3::NEG_Y, Vec3::NEG_Z, h.way, Vec3::new(0.0, -0.3, -1.0));
        let turn = down.slerp(both(Vec3::Y, Vec3::NEG_Z, h.way, Vec3::new(0.0, -0.3, -1.0)), ease(h.finger)).normalize();
        // (while it waits its elbow hangs down beside the leg, and nobody has it before their face)
        let away = ease(((h.tip - waits(c).tip).length() / 9.0).min(1.0));
        // (and while it works that is up and out, over whoever it is about, or beside them)
        let i = about(c);
        let beside = (beside(i) - SHELF[i][0]).signum();
        let elbow = Vec3::new(0.12, -1.0, -0.04).lerp(if h.tip.y > 46.0 { Vec3::new(beside, 0.1, -0.9) } else { Vec3::new(beside * 0.5, 1.0, -0.8) }, away);
        j.reach(ARM, h.tip - turn * Vec3::new(0.0, -TIP + 2.0 * TIP * ease(h.finger), 0.0), elbow);
        j.face(ARM[2], turn, 1.0);
    }
    fn hold(_: &Cue, j: &Joints, i: u8) -> Option<Grip> {
        let i = i as usize;
        let at = *SHELF.get(i)?;
        let id = NECK[i][2];
        Some(Grip::new(place(j.point(id, at), Quat::from_mat3a(&j.at(id).matrix3).normalize())))
    }

    // ------------------------------------------------------------------------------------ what it does

    /// To the left, and to the right, and the hair; or somebody else instead.
    fn shows(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let p = l.to.min(5);
        let first = r.below(2) as u8;
        let mut v = vec![Beat::of(NOTICE, p, r.range(0.8, 1.1)), Beat::of(OUT, p, r.range(1.2, 1.6))];
        let hair = r.below(4);
        if hair == 0 { v.push(Beat::of(HAIR, p, r.range(1.8, 2.3))) }
        v.push(Beat::of(SIDE, p | first << 3, r.range(1.0, 1.4)));
        if r.chance(0.85) { v.push(Beat::of(SIDE, p | (1 - first) << 3, r.range(1.0, 1.4))) }
        match hair { 1 => v.push(Beat::of(HAIR, p, r.range(1.8, 2.3))), 2 => v.push(Beat::of(BESIDE, p | (r.below(2) as u8) << 3, r.range(2.3, 2.9))), 3 => v.push(Beat::of(HELD, p | (r.below(2) as u8) << 3, r.range(1.2, 2.0))), _ => {} }
        v.push(Beat::of(BACK, p, r.range(1.4, 1.9)));
        v
    }
    fn shuts(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        // (there is always one; or nearly always)
        let one = if r.chance(0.75) { r.below(6) as u8 } else { 7 };
        let mut v = vec![Beat::of(FALL, r.below(4) as u8 | one << 3, r.range(2.8, 3.8))];
        if one < 6 { v.push(Beat::of(PRESS, one, r.range(2.2, 2.9))) }
        v.push(Beat::of(STILL, 7, r.range(1.6, 2.6)));
        if r.chance(0.7) { v.push(Beat::of(STILL, r.below(6) as u8, r.range(3.0, 4.6))) }
        v
    }
    fn opens(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let one = if r.chance(0.6) { r.below(6) as u8 } else { 7 };
        let mut v = vec![Beat::new(BLINK, r.range(0.6, 0.8)), Beat::of(RISE, r.below(4) as u8 | one << 3, r.range(3.0, 4.2))];
        if one < 6 { v.push(Beat::of(LIFT, one, r.range(2.0, 2.7))) }
        v.push(Beat::new(LOOK, r.range(1.6, 2.4)));
        v
    }
    fn dusts(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let order = order(r.below(4) as u8);
        let (from, n) = (r.below(3), 3 + r.below(4));
        let mut v = vec![Beat::of(FETCH, order[from] as u8, r.range(1.0, 1.4))];
        for (k, i) in order.into_iter().cycle().skip(from).take(n).enumerate() {
            v.push(Beat::of(DUST, i as u8 | (r.below(2) as u8) << 3, r.range(1.5, 2.1)));
            if k + 1 < n && r.chance(0.3) { v.push(Beat::of(FLICK, i as u8, r.range(0.7, 1.0))) }
        }
        let last = order[(from + n - 1) % 6] as u8;
        v.push(Beat::of(FLICK, last, r.range(0.8, 1.1)));
        v.push(Beat::of(HOME, last, r.range(1.1, 1.5)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            NOTICE | LOOK => Touch::Looked,
            OUT => Touch::Taken,
            SIDE | HELD | BESIDE => Touch::Judged,
            HAIR | PRESS | LIFT => Touch::Held,
            BACK => Touch::LetGo,
            DUST => Touch::Washed,
            FALL | STILL => Touch::Waits,
            _ => Touch::Nothing,
        }
    }
    fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        // (there are thirty of them. Only where somebody stands is there a light)
        if let Some(e) = c.eye.filter(|e| e.length() < 170.0) {
            let near = 1.0 - ease(((e.length() - 110.0) / 60.0).clamp(0.0, 1.0));
            out.push(Fx { what: Stuff::Glow, at: Vec3::new(e.x.clamp(-20.0, 20.0), 44.0, -20.0), way: Vec3::X * 72.0, much: 0.34 * near, hue: 0xFFE0B8 });
        }
        if matches!(c.beat.what, HAIR | DUST) && c.k > 0.26 && c.k < 0.8 {
            out.push(Fx { what: Stuff::Dust, at: j.point(ARM[2], [RAIL.x - 1.4, RAIL.y - 1.4 - TIP, RAIL.z - 0.4]), way: Vec3::new(0.0, -5.0, -5.0), much: 0.10, hue: 0xC8B8A0 });
        }
        if c.is(FLICK) && (0.2..0.8).contains(&c.k) {
            out.push(Fx { what: Stuff::Dust, at: j.point(ARM[2], [RAIL.x - 1.4, RAIL.y - 1.4 - TIP, RAIL.z - 0.4]), way: Vec3::new(0.0, -9.0, -12.0), much: 0.3, hue: 0xC8B8A0 });
        }
    }
    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            NOTICE => &[Heard(0.10, "eyelid", 0.16), Heard(0.40, "eyelids", 0.20)],
            OUT => &[Heard(0.04, "servo", 0.18), Heard(0.24, "ratchet", 0.14)],
            SIDE => &[Heard(0.04, "servo", 0.14), Heard(0.72, "servo", 0.10)],
            HAIR => &[Heard(0.02, "trolley", 0.10), Heard(0.28, "brush_stroke", 0.24), Heard(0.54, "brush_stroke", 0.22)],
            HELD => &[Heard(0.05, "creak_brass", 0.14)],
            BESIDE => &[Heard(0.02, "eyelid", 0.16), Heard(0.10, "servo", 0.18), Heard(0.44, "servo", 0.12), Heard(0.96, "eyelid", 0.22)],
            BACK => &[Heard(0.05, "servo", 0.18), Heard(0.66, "click", 0.24), Heard(0.70, "eyelids", 0.18)],
            FALL => &[Heard(0.14, "eyelid", 0.24), Heard(0.27, "eyelid", 0.22), Heard(0.39, "eyelid", 0.24), Heard(0.52, "eyelid", 0.22), Heard(0.64, "eyelid", 0.24), Heard(0.77, "eyelid", 0.24)],
            PRESS => &[Heard(0.02, "trolley", 0.12), Heard(0.36, "porcelain", 0.14), Heard(0.64, "eyelid", 0.16)],
            STILL => &[Heard(0.30, "eyelid", 0.10), Heard(0.70, "eyelid", 0.14)],
            BLINK => &[Heard(0.30, "eyelids", 0.26)],
            RISE => &[Heard(0.04, "eyelids", 0.20), Heard(0.40, "eyelids", 0.18), Heard(0.72, "eyelids", 0.18)],
            LIFT => &[Heard(0.02, "trolley", 0.12), Heard(0.34, "porcelain", 0.12), Heard(0.44, "eyelid", 0.12)],
            LOOK => &[Heard(0.05, "servo", 0.16)],
            FETCH | HOME => &[Heard(0.02, "trolley", 0.14), Heard(0.50, "brush_stroke", 0.10)],
            DUST => &[Heard(0.02, "servo", 0.10), Heard(0.26, "brush_stroke", 0.22), Heard(0.54, "brush_stroke", 0.20)],
            FLICK => &[Heard(0.15, "brush_stroke", 0.16)],
            _ => &[],
        }
    }

    pub(super) const RIG: Rig = Rig {
        kind: p::HEAD_SHELF,
        draw: frame,
        calls: "the rack",
        says: "Six of them, each with a lid of its own. If one looks at one of them for long enough it is held out to one.",
        ways: &[
            Way { calls: "bring one forward", says: "One of them is held out, and turned to both sides. The others have to look at something else for so long.", plan: shows },
            Way { calls: "shut them", says: "The lids go down, one after another. There is always one that needs a finger.", plan: shuts },
            Way { calls: "open them", says: "It is morning.", plan: opens },
            Way { calls: "dust them", says: "Each of them bows its head for it.", plan: dusts },
        ],
        pose,
        hold,
        fx,
        feels,
        heard,
        hum: None,
        places: 6,
        ports: &[],
        solid: &[[-33.0, 0.0, -9.0, 33.0, 70.0, 9.5]],
    };
}

pub static RIGS: [Rig; 1] = [rack::RIG];
