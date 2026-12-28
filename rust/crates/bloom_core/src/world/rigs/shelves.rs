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

use super::shapes::{Skin, IVORY, OILED, RUB};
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
    const RAIL: Vec3 = Vec3::new(31.4, 43.4, -9.4);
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
            // (lacquer, nine coats of it)
            (_, true) => (("plastic", hx(0x7E1824)), ("neon_bar_cyan", W), ("brushed", W)),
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
                        let from = m.q.len();
                        m.glow = on && k.kuro && k.tier > 1;
                        m.faces(middle(i), Vec3::new(9.0, 6.0, 6.0), Quat::IDENTITY, lash.0, lash.1, (0..7).map(|j| {
                            let x = (j as f32 - 3.0) / 3.0 * 0.86;
                            let tip = ball(i, x * 1.08, UP[0] - 6.0, r + 4.4);
                            ([ball(i, x + 0.05, UP[0] + 0.5, r), tip + Vec3::X * 0.1, tip - Vec3::X * 0.1, ball(i, x - 0.05, UP[0] + 0.5, r)], 0.0)
                        }));
                        if m.glow {
                            // (the middle of the picture is what is lit)
                            for q in &mut m.q[from..] { q.uv = [Vec2::new(0.5, 0.41); 4] }
                        }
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
        for [x, ..] in SHELF.into_iter().take(3) {
            sheet(m, [4, 1], [20.6, 3.0], skull, sc, |u, v| Vec3::new(x + 10.3 * (1.0 - 2.0 * u), 42.4 + 0.8 * v, -8.0 - 2.6 * (u * PI).sin() * (1.0 - v) + 0.8 * v));
        }
        pipe(m, &[[-33.0, RAIL.y, -8.8], [33.0, RAIL.y, -8.8]], &[0.8], 4, rail.0, rail.1);
        // ---- over them a shell, and behind them it is dark
        sheet(m, [4, 2], [62.0, 18.0], skull, sc, |u, v| {
            let x = 31.0 * (1.0 - 2.0 * u);
            let up = 1.0 - (x / 31.0).powi(2) * 0.8;
            if v < 0.1 { Vec3::new(x, 65.8, -8.0 - 2.6 * (((x / 20.6 + 0.5).rem_euclid(1.0)) * PI).sin()) } else if v < 0.9 { Vec3::new(x, 68.6 + 3.4 * up, -1.0) } else { Vec3::new(x, 67.4 + 1.6 * up, 9.4) }
        });
        // (a hat, that nobody has come back for)
        m.lathe([-15.0, 71.2, -1.6], [0.06, 1.0, 0.05], &[[4.4, 0.3], [2.6, 0.7], [2.2, 3.2]], 6, "wool", hx([0x5A3A34, 0x3A4458, 0x6A6048][(s.h(40) * 3.0) as usize % 3]));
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
        for w in LR {
            pipe(m, &[[w * 9.0, 15.0, 3.0], [w * 10.3, 24.0, 5.0], [w * 10.3, 46.0, 5.0]], &[1.5], 4, "cable_black", W);
        }
        // ---- the arm: it runs along between the rows, and waits at the end of that with its elbow down
        m.joint(CAR, RAIL.to_array(), |m| {
            m.t(RAIL.x, RAIL.y - 1.9, RAIL.z + 0.4, 4.4, 3.8, 2.4, skull, sc);
            m.pic(RAIL.x, RAIL.y - 1.4, RAIL.z - 0.95, 2.8, 2.8, [0.0; 3], "lens", W);
        });
        // (both lengths of it are the same: it folds up over itself, and does not have to turn over for that)
        let (a, b, c) = (RAIL.to_array(), [RAIL.x + 1.8, RAIL.y - 14.6, RAIL.z + 0.2], [RAIL.x - 1.4, RAIL.y - 0.25, RAIL.z + 0.2]);
        m.joint(ARM[0], a, |m| {
            pipe(m, &[a, b], &[1.1, 0.8], 4, bone, bc);
            m.joint(ARM[1], b, |m| {
                pipe(m, &[b, c], &[0.9, 0.6], 4, bone, bc.scale(1.05));
                m.joint(ARM[2], c, |m| {
                    let at = |y: f32| [c[0], c[1] + y, c[2]];
                    pipe(m, &[at(0.8), at(-1.4)], &[0.7, 1.0], 4, rail.0, rail.1);
                    pipe(m, &[at(-1.4), at(-3.4), at(-TIP)], &[0.9, 1.7, 0.7], 4, "hair", IVORY);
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
        let q = Stand { shut, out: Vec3::new(0.0, 0.25 * c.sway(0.16, n * 0.37), 0.9 * fear * awake + 0.2 * c.sway(0.11, n * 0.2)), yaw: awake * (7.0 * c.sway(0.051, n * 0.23) + 4.0 * c.sway(0.023, n * 0.41)) + 0.7 * shake, nod: 1.6 * c.sway(0.08, n * 0.31) - 9.0 * (1.0 - awake), roll: 1.4 * c.sway(0.031, n * 0.57) + 3.0 * (1.0 - awake) };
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
        Stand { out: q.out + Vec3::new(0.0, -1.4, 1.9), yaw: q.yaw.clamp(-22.0, 22.0), ..q }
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
        let shut = Stand { shut: 1.0, out: Vec3::new(0.0, -1.4, 2.6), yaw: 0.0, nod: -4.0, roll: 0.0 };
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
                        Stand { out: out.out - Vec3::Y * if i > 2 { 2.4 } else { 0.0 } * k, yaw: out.yaw * (1.0 - k), nod: out.nod + (-11.0 - out.nod) * k + 2.0 * (c.k * TAU * 2.0).sin() * k, roll: 4.0 * (c.k * TAU).sin() * k, ..out }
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
            PRESS if i == p => Stand { shut: 0.70 + 0.30 * c.from(0.22, 0.50), ..shut },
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
            LIFT if i == p => { let was = 1.0 + (rest.shut - 1.0) * 0.16; Stand { shut: was + (rest.shut - was) * c.from(0.22, 0.50), nod: rest.nod + 6.0 * c.over(0.3, 0.52, 0.7, 1.0), ..rest } }
            LOOK => { let q = rest; match c.eye { Some(e) => q.faces(i, e, c.over(0.05, 0.25, 0.7, 1.0) * c.seats[i].awake), None => Stand { yaw: q.yaw * (1.0 - c.over(0.05, 0.25, 0.7, 1.0)), ..q } } }
            // ---- whoever is dusted bows their head for it
            DUST if i == p => {
                let w = if b.arg & 8 == 0 { 1.0 } else { -1.0 };
                let k = c.over(0.08, 0.32, 0.84, 1.0);
                if !c.seats[i].here { return rest.to(Stand { out: Vec3::new(0.0, 0.6, -7.0), yaw: 0.0, nod: 0.0, ..rest }, k) }
                rest.to(Stand { shut: 0.0, out: Vec3::new(0.0, if i > 2 { 0.8 } else { 1.6 }, -8.4), yaw: w * 26.0 * (c.from(0.25, 0.85) * TAU * 0.75).cos(), nod: -17.0, roll: 0.0 }, k)
            }
            _ => rest,
        }
    }

    /// The arm: how far along the rail, where the tip of what it uses is, which way that points, and whether it is the brush, 0, or the finger, 1.
    /// And how far round the elbow goes, degrees: nought is along the rail, 90 up and -90 down. (One number, so that it always goes round and never through.)
    #[derive(Clone, Copy)]
    struct Hand {
        car: f32,
        tip: Vec3,
        way: Vec3,
        finger: f32,
        elbow: f32,
    }
    impl Hand {
        fn to(self, o: Hand, k: f32) -> Hand {
            Hand { car: self.car + (o.car - self.car) * k, tip: self.tip.lerp(o.tip, k), way: self.way.lerp(o.way, k).normalize_or(Vec3::NEG_Y), finger: self.finger + (o.finger - self.finger) * k, elbow: self.elbow + (o.elbow - self.elbow) * k }
        }
        /// The same by a way that goes round through the open.
        fn by(self, o: Hand, k: f32, out: f32) -> Hand {
            let h = self.to(o, k);
            Hand { tip: h.tip + Vec3::NEG_Z * out * hump(k), ..h }
        }
    }
    fn waits(c: &Cue) -> Hand {
        Hand { car: RAIL.x, tip: RAIL + Vec3::new(-2.2 + 0.3 * c.sway(0.13, 0.0), -0.5 - TIP + 0.4 * c.sway(0.09, 0.2), -2.7), way: Vec3::new(0.10 * c.sway(0.11, 0.4), -1.0, 0.03), finger: 0.0, elbow: -90.0 }
    }
    /// Beside a place, so that nobody has it before their face.
    fn beside(i: usize) -> f32 {
        (SHELF[i][0] + if i % 3 == 0 { 9.6 } else { -9.6 }).clamp(-27.0, 31.0)
    }
    /// Out to one side of whoever it is busy with, if that is one of the upper ones; and otherwise before the post between two of them, where nobody has it before their face.
    fn elbow(i: usize, busy: bool) -> f32 {
        let a = if i < 3 { 172.0 } else if busy { 75.0 } else { 16.0 };
        if beside(i) > SHELF[i][0] { a - 90.0 } else { -a - 90.0 }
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
        let at = Vec3::new(x + 1.2 * down, 14.4 - 1.7 * down * down, 1.5 - 7.4 * down).lerp(Vec3::new(x + 3.4, 14.4, 1.5), back) + Vec3::new(0.0, 2.6 * hump(back), -2.4 * hump(back));
        Hand { car: beside(i), tip: on(s, i, at), way: Vec3::new(0.0, -0.80, 0.60).lerp(Vec3::new(0.0, -0.35, 0.94), down * (1.0 - back)), finger: 0.0, elbow: elbow(i, true) }
    }
    /// The finger on the lid of an eye, so far down as that is.
    fn on_lid(i: usize, shut: f32) -> Hand {
        let deg = UP[0] - DOWN * shut + 13.0;
        let w = (beside(i) - SHELF[i][0]).signum();
        // (from under it, if it is one of the upper ones, and from over it, if it is one of the lower)
        Hand { car: beside(i), tip: ball(i, 0.10 * w, deg, LIDS + 0.3), way: Vec3::new(-0.42 * w, if i < 3 { -0.62 } else { 0.50 }, 0.76).normalize(), finger: 1.0, elbow: elbow(i, true) }
    }
    /// Not far from somebody, and out of everybody's way.
    fn near(i: usize) -> Hand {
        Hand { car: beside(i), tip: Vec3::new(beside(i), if i < 3 { 40.0 } else { 57.0 }, -19.0), way: Vec3::new(0.0, -0.8, 0.6), finger: 0.0, elbow: elbow(i, false) }
    }
    fn hand(c: &Cue) -> Hand {
        let b = c.beat;
        let p = about(c);
        let rest = waits(c);
        // (it does not keep quite still while it waits)
        let by = |i: usize| { let n = near(i); Hand { tip: n.tip + Vec3::new(0.5 * c.sway(0.5, 0.0), 0.7 * c.sway(0.37, 0.3), 0.0), way: turned(0.0, 0.0, 7.0 * c.sway(0.9, 0.0)) * n.way, ..n } };
        // the one that will need a finger
        let one = (b.arg >> 3 & 7) as usize;
        match b.what {
            // ---- it comes along with whoever is brought forward, and stays beside them
            OUT => rest.by(by(p), c.from(0.0, 0.94), 11.0),
            SIDE | HELD | BESIDE => by(p),
            HAIR => { let s = stand(c, p); by(p).to(strokes(c, &s, p, 0.20, 0.86, 2.0), c.over(0.02, 0.20, 0.86, 1.0)) }
            BACK => by(p).by(rest, c.from(0.0, 0.84), 11.0),
            // ---- as one shuts somebody's eyes
            FALL | RISE if one < 6 => { let n = by(one); rest.by(Hand { finger: 1.0, way: on_lid(one, 0.7).way, ..n }, c.from(0.46, 1.0), 11.0) }
            PRESS => {
                let l = on_lid(p, 0.70 + 0.30 * c.from(0.22, 0.50));
                let n = Hand { finger: 1.0, way: l.way, ..by(p) };
                n.to(l, c.over(0.0, 0.20, 0.58, 0.72)).by(rest, c.from(0.68, 1.0), 11.0)
            }
            // ---- and as one looks whether somebody is asleep: from under it
            LIFT => {
                let (r, w) = (rests(c, p).shut, (beside(p) - SHELF[p][0]).signum());
                let was = 1.0 + (r - 1.0) * 0.16;
                let shut = was + (r - was) * c.from(0.22, 0.50);
                let l = Hand { car: beside(p), tip: ball(p, 0.10 * w, UP[0] - DOWN * shut - 4.0, LIDS + 0.8), way: Vec3::new(-0.42 * w, 0.42, 0.80).normalize(), finger: 1.0, elbow: elbow(p, true) };
                let n = Hand { finger: 1.0, way: on_lid(p, 0.7).way, ..by(p) };
                n.to(l, c.over(0.0, 0.20, 0.52, 0.70)).by(rest, c.from(0.66, 1.0), 11.0)
            }
            // ---- it shakes out the brush, and goes along them
            FETCH => { let h = rest.by(by(p), c.from(0.0, 0.82), 11.0); Hand { way: turned(0.0, 0.0, 30.0 * (c.since() * 17.0).sin() * c.over(0.5, 0.62, 0.8, 0.96)) * h.way, ..h } }
            DUST => {
                let s = stand(c, p);
                let on = if c.seats[p].here {
                    strokes(c, &s, p, 0.36, 0.88, 2.0)
                } else {
                    // there is nobody. It is wiped out all the same, all the way round
                    let (sin, cos) = (c.from(0.3, 0.90) * TAU * 2.0).sin_cos();
                    Hand { car: beside(p), tip: on(&s, p, Vec3::new(2.2 * cos, 0.9, 2.2 * sin)), way: Vec3::new(-0.3 * cos, -1.0, 0.5 - 0.3 * sin).normalize(), finger: 0.0, elbow: elbow(p, true) }
                };
                let from = if matches!(c.was.what, FETCH | DUST | FLICK) { (c.was.arg & 7).min(5) as usize } else { p };
                // (it does not set out before it has quite come to rest)
                by(from).by(by(p), c.from(0.17, 0.33), 2.0).to(on, c.over(0.22, 0.38, 0.88, 1.0))
            }
            FLICK => { let n = by(p); Hand { tip: n.tip + Vec3::new(0.0, 0.0, -3.0 * c.over(0.0, 0.3, 0.7, 1.0)), way: turned(0.0, 0.0, 38.0 * (c.since() * 19.0).sin() * c.over(0.16, 0.36, 0.6, 0.9)) * n.way, ..n } }
            HOME => by(p).by(rest, c.from(0.0, 1.0), 11.0),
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
            if c.is(IDLE) && c.beat.arg == 1 + SHUT { s = Stand { shut: 1.0, out: Vec3::new(0.0, -1.4, 2.6), yaw: 0.0, nod: -4.0, roll: 0.0 } }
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
        // (the finger is at the other end of it, and is turned round to whatever it is wanted for)
        let turn = (both(Vec3::NEG_Y, Vec3::X, h.way, Vec3::X) * Quat::from_rotation_x(PI * ease(h.finger))).normalize();
        let wrist = h.tip - turn * Vec3::new(0.0, -TIP + 2.0 * TIP * ease(h.finger), 0.0);
        let up = (wrist - RAIL - x).normalize_or(Vec3::NEG_Z);
        let (sin, cos) = h.elbow.to_radians().sin_cos();
        j.reach(ARM, wrist, Vec3::X * cos + Vec3::new(0.0, -up.z, up.y).normalize_or(Vec3::Y) * sin);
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
        let mut v = vec![Beat::of(NOTICE, p, r.range(0.75, 1.0)), Beat::of(OUT, p, r.range(1.1, 1.45))];
        let hair = r.below(4);
        if hair == 0 { v.push(Beat::of(HAIR, p, r.range(1.7, 2.1))) }
        v.push(Beat::of(SIDE, p | first << 3, r.range(1.0, 1.3)));
        if r.chance(0.85) { v.push(Beat::of(SIDE, p | (1 - first) << 3, r.range(1.0, 1.3))) }
        match hair { 1 => v.push(Beat::of(HAIR, p, r.range(1.7, 2.1))), 2 => v.push(Beat::of(BESIDE, p | (r.below(2) as u8) << 3, r.range(2.1, 2.5))), 3 => v.push(Beat::of(HELD, p | (r.below(2) as u8) << 3, r.range(1.2, 2.0))), _ => {} }
        v.push(Beat::of(BACK, p, r.range(1.3, 1.65)));
        v
    }
    fn shuts(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        // (there is always one; or nearly always)
        let one = if r.chance(0.75) { r.below(6) as u8 } else { 7 };
        let mut v = vec![Beat::of(FALL, r.below(4) as u8 | one << 3, r.range(2.8, 3.8))];
        if one < 6 { v.push(Beat::of(PRESS, one, r.range(2.8, 3.5))) }
        v.push(Beat::of(STILL, 7, r.range(2.2, 3.4)));
        if r.chance(0.7) { v.push(Beat::of(STILL, r.below(6) as u8, r.range(3.0, 4.6))) }
        v
    }
    fn opens(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let one = if r.chance(0.6) { r.below(6) as u8 } else { 7 };
        let mut v = vec![Beat::new(BLINK, r.range(0.6, 0.8)), Beat::of(RISE, r.below(4) as u8 | one << 3, r.range(3.0, 4.2))];
        if one < 6 { v.push(Beat::of(LIFT, one, r.range(2.8, 3.4))) }
        v.push(Beat::new(LOOK, r.range(1.6, 2.4)));
        v
    }
    fn dusts(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let order = order(r.below(4) as u8);
        let (from, n) = (r.below(3), 3 + r.below(3));
        let mut v = vec![Beat::of(FETCH, order[from] as u8, r.range(1.0, 1.4))];
        for (k, i) in order.into_iter().cycle().skip(from).take(n).enumerate() {
            v.push(Beat::of(DUST, i as u8 | (r.below(2) as u8) << 3, r.range(2.1, 2.6)));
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
            out.push(Fx { what: Stuff::Dust, at: j.point(ARM[2], [RAIL.x - 1.4, RAIL.y - 0.25 - TIP, RAIL.z + 0.2]), way: Vec3::new(0.0, -5.0, -5.0), much: 0.10, hue: 0xC8B8A0 });
        }
        if c.is(FLICK) && (0.2..0.8).contains(&c.k) {
            out.push(Fx { what: Stuff::Dust, at: j.point(ARM[2], [RAIL.x - 1.4, RAIL.y - 0.25 - TIP, RAIL.z + 0.2]), way: Vec3::new(0.0, -9.0, -12.0), much: 0.3, hue: 0xC8B8A0 });
        }
    }
    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            NOTICE => &[Heard(0.10, "eyelid", 0.16), Heard(0.40, "eyelids", 0.20)],
            OUT => &[Heard(0.02, "trolley", 0.12), Heard(0.06, "servo", 0.18), Heard(0.24, "ratchet", 0.14)],
            SIDE => &[Heard(0.04, "servo", 0.14), Heard(0.72, "servo", 0.10)],
            HAIR => &[Heard(0.24, "brush_stroke", 0.24), Heard(0.56, "brush_stroke", 0.22)],
            HELD => &[Heard(0.05, "creak_brass", 0.14)],
            BESIDE => &[Heard(0.02, "eyelid", 0.16), Heard(0.10, "servo", 0.18), Heard(0.44, "servo", 0.12), Heard(0.96, "eyelid", 0.22)],
            BACK => &[Heard(0.05, "servo", 0.18), Heard(0.66, "click", 0.24), Heard(0.70, "eyelids", 0.18)],
            FALL => &[Heard(0.14, "eyelid", 0.24), Heard(0.27, "eyelid", 0.22), Heard(0.39, "eyelid", 0.24), Heard(0.52, "eyelid", 0.22), Heard(0.64, "eyelid", 0.24), Heard(0.77, "eyelid", 0.24)],
            PRESS => &[Heard(0.22, "porcelain", 0.14), Heard(0.50, "eyelid", 0.16), Heard(0.70, "trolley", 0.12)],
            STILL => &[Heard(0.30, "eyelid", 0.10), Heard(0.70, "eyelid", 0.14)],
            BLINK => &[Heard(0.30, "eyelids", 0.26)],
            RISE => &[Heard(0.04, "eyelids", 0.20), Heard(0.40, "eyelids", 0.18), Heard(0.72, "eyelids", 0.18)],
            LIFT => &[Heard(0.20, "porcelain", 0.12), Heard(0.34, "eyelid", 0.12), Heard(0.68, "trolley", 0.12)],
            LOOK => &[Heard(0.05, "servo", 0.16)],
            FETCH | HOME => &[Heard(0.02, "trolley", 0.14), Heard(0.50, "brush_stroke", 0.10)],
            DUST => &[Heard(0.10, "servo", 0.10), Heard(0.38, "brush_stroke", 0.22), Heard(0.64, "brush_stroke", 0.20)],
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

// ======================================================================================== and one of them at a desk

/// The terminal. It has arms, and they are not whose one would think.
pub mod terminal {
    use super::*;

    // ---- the beats: the books are read out
    const OPENS: u8 = 1;
    const LINE: u8 = 2;
    const TURN: u8 = 3;
    const ASK: u8 = 4;
    const WIPE: u8 = 5;
    const CHIN: u8 = 6;
    const SUM: u8 = 7;
    // ---- it reckons
    const KNUCKLES: u8 = 8;
    const RUN: u8 = 9;
    const AGAIN: u8 = 10;
    const PULL: u8 = 11;
    const SLIP: u8 = 12;
    const PAT: u8 = 13;
    // ---- and somebody has a letter written
    const FEED: u8 = 14;
    const TYPE: u8 = 15;
    const READ: u8 = 16;
    const SIGN: u8 = 17;
    const SEAL: u8 = 18;
    const SEND: u8 = 19;

    // ---- the joints
    /// ten of them, and two keys to each
    const KEY: u8 = 1;
    const PAGE: u8 = 12;
    const LAMP: [u8; 3] = [13, 14, 15];
    const REEL: [u8; 2] = [16, 17];
    /// the row of vertebrae they stand on, and the collar
    const STEM: u8 = 18;
    const COLLAR: u8 = 19;
    /// the leather behind them, that breathes
    const BACK: u8 = 20;
    const SHEET: u8 = 21;
    const NEEDLE: u8 = 22;
    const LEVER: u8 = 23;
    const CLOTH: u8 = 24;
    const BELL: u8 = 25;
    /// the left arm and the right: shoulder, elbow, wrist, three fingers, and the first by itself
    const ARM: [[u8; 5]; 2] = [[30, 31, 32, 33, 34], [35, 36, 37, 38, 39]];

    /// The end of the neck of whoever has the post.
    const SEAT: Vec3 = Vec3::new(0.0, 35.0, 1.6);
    /// Where the right arm begins, where its elbow is, and where its hand lies as it is drawn. The left is the same the other way round. (Both lengths of it are the same.)
    const SHOULDER: Vec3 = Vec3::new(15.2, 50.0, 6.4);
    const ELBOW: Vec3 = Vec3::new(18.5, 33.6, 9.9);
    const WRIST: Vec3 = Vec3::new(9.6, 26.8, -3.0);
    /// From the wrist to the knuckles, and from there to the tip of the first finger.
    const PALM: f32 = 4.2;
    const FINGER: f32 = 4.8;
    /// How high the desk is, and the page on it. The sheet in its slot; and how large that is.
    const DESK: f32 = 21.6;
    const PAPER: f32 = 25.0;
    const SLOT: Vec3 = Vec3::new(0.0, 15.4, -11.4);
    const LEAF: [f32; 2] = [8.4, 9.0];
    /// The lamp as it is drawn: its foot, its elbow, and what it burns under.
    const FOOT: Vec3 = Vec3::new(18.4, 22.6, 6.0);
    const CROOK: Vec3 = Vec3::new(20.8, 35.0, 3.4);
    const SHADE: Vec3 = Vec3::new(12.6, 39.0, -8.4);

    /// What it is made of: the wood, or whatever they have for wood; what the back is covered with; what is bright; what is white; and what sleeves they give it.
    struct Stuffs {
        wood: (&'static str, Rgb),
        hide: (&'static str, Rgb),
        bright: (&'static str, Rgb),
        white: (&'static str, Rgb),
        sleeve: (&'static str, Rgb),
        glass: (&'static str, Rgb),
    }
    fn stuffs(k: &Skin, s: &Look) -> Stuffs {
        let (wood, hide, sleeve) = match (k.tier, k.kuro) {
            (0, false) => (("crate", W), ("leather", hx(0x8A7468)), ("sackcloth", hx(0x8A8070))),
            (0, true) => (("rust_plate", W), ("rubber", RUB), ("sackcloth", hx(0x6A6A70))),
            (1, false) => (("birch_planks", hx(0xB0A090)), ("velvet", hx(0x6E3A34)), ("cloth_twill", hx(0x5A5A60))),
            (_, true) => (("lacquer_black", W), ("velvet", hx(0x2A2C3A)), ("cloth_twill", hx(0x2A2A32))),
            (2, _) => (("dark_planks", hx(0xE8D8C8)), ("velvet", s.one(720, &[hx(0x702C2A), hx(0x702C2A), hx(0x34523E)])), ("cloth_twill", hx(0x3C3E48))),
            _ => (("dark_planks", W), ("velvet", s.one(720, &[hx(0x7A2A2A), hx(0x7A2A2A), hx(0x2E5240)])), ("cloth_twill", hx(0x2E3038))),
        };
        let bright = match (k.tier, k.kuro) { (0, _) => ("rust_plate", W), (1, _) => ("steel_dark", W), (_, true) => ("brushed", W), (2, _) => ("brass", OILED), _ => ("brass", W) };
        let white = match (k.tier, k.kuro) { (0, _) => ("sackcloth", hx(0xE0D8C8)), (_, true) => ("plastic", hx(0xE8F0FF)), _ => ("cloth", hx(0xF0EAE0)) };
        Stuffs { wood, hide, bright, white, sleeve, glass: if k.kuro { ("glass_dark", W) } else { ("plastic", hx(0x2E7A54)) } }
    }
    /// The edge of the desk, seen from above: it goes round whoever sits at it like a jaw.
    fn edge(x: f32) -> f32 {
        -15.0 + 0.0175 * x * x
    }

    pub fn frame(m: &mut M, s: &Look, f: f32) {
        let k = Skin::of(s);
        let t = stuffs(&k, s);
        let on = f > 0.2;
        desk(m, s, &k, &t);
        keys(m, &k, on);
        back(m, s, &k, &t);
        lamp(m, &k, &t, on);
        // ---- what they stand on: three vertebrae, and a stiff collar
        m.joint(STEM, [0.0, DESK, 3.0], |m| {
            for i in 0..3 {
                let y = 22.0 + 3.2 * i as f32;
                let z = 3.6 - 0.6 * i as f32;
                pipe(m, &[[0.0, y, z], [0.0, y + 2.9, z - 0.5]], &[2.6 - 0.2 * i as f32, 1.7], 5, k.bone, k.tint);
                for q in LR {
                    pipe(m, &[[q * 1.0, y + 1.6, z], [q * 4.4, y + 0.6, z + 0.4]], &[1.2, 0.5], 3, k.bone, k.tint.scale(0.94));
                }
                pipe(m, &[[0.0, y + 1.6, z + 1.0], [0.0, y + 0.2, z + 4.6]], &[1.1, 0.4], 3, k.bone, k.tint.scale(0.9));
            }
            m.joint(COLLAR, [0.0, 32.2, SEAT.z], |m| {
                m.lathe([0.0, 0.0, SEAT.z], [0.0, 1.0, 0.0], &[[3.2, 31.0], [4.5, 34.0], [3.8, 34.3], [2.8, 33.4]], 7, t.white.0, t.white.1);
                m.mat(0.0, 34.6, SEAT.z, 5.0, 5.0, 0.0, "copper", W);
                pipe(m, &[[0.0, 32.6, SEAT.z - 3.4], [0.0, 32.6, SEAT.z - 4.7]], &[0.8, 0.2], 3, t.bright.0, t.bright.1);
            });
        });
        for (i, q) in LR.into_iter().enumerate() {
            arm(m, i, q, &k, &t);
        }
    }

    fn desk(m: &mut M, s: &Look, k: &Skin, t: &Stuffs) {
        let (wood, wc) = t.wood;
        // ---- the top of it; the edge, that is padded, so that nobody hurts themselves; and what is under that, which is a chin
        sheet(m, [8, 1], [42.0, 26.0], wood, wc, |u, v| { let x = 21.0 * (1.0 - 2.0 * u); Vec3::new(x, DESK, edge(x) + (12.0 - edge(x)) * v) });
        sheet(m, [8, 2], [44.0, 4.0], t.hide.0, t.hide.1, |u, v| { let x = 21.4 * (1.0 - 2.0 * u); Vec3::new(x, DESK + [-2.6, -0.7, 0.3][(v * 2.0) as usize], edge(x) + [-0.1, -0.7, 0.4][(v * 2.0) as usize]) });
        sheet(m, [6, 3], [30.0, 14.0], wood, wc.scale(0.9), |u, v| {
            let n = (v * 3.0).round() as usize;
            let x = 14.4 * (1.0 - 2.0 * u) * [0.50, 0.80, 0.96, 1.0][n];
            Vec3::new(x, [8.4, 11.4, 15.2, DESK - 2.4][n], edge(x * 1.02) + [7.0, 2.6, 0.7, 0.2][n])
        });
        sheet(m, [2, 1], [16.0, 9.0], wood, wc.scale(0.6), |u, v| Vec3::new(7.2 * (1.0 - 2.0 * u), 8.4, edge(0.0) + 7.0 + 15.0 * (1.0 - v)));
        for q in LR {
            // ---- drawers to each side, and it stands on bones
            let x = q * 17.4;
            m.t(x, 4.6, 2.4, 7.0, 16.6, 17.2, wood, wc.scale(0.8));
            for n in 0..3 {
                let y = 5.4 + 5.2 * n as f32;
                m.pic(x, y, -6.4, 6.0, 4.8, [0.0; 3], if k.kuro { "steel_dark" } else { "panel_dark" }, wc);
                pipe(m, &[[x, y + 2.4, -6.2], [x, y + 2.4, -7.4]], &[0.9, 0.5], 3, t.bright.0, t.bright.1);
            }
            for (z, w) in [(-7.6f32, -1.0f32), (10.6, 1.0)] {
                pipe(m, &[[q * 20.4, 0.8, z + w * 1.6], [q * 17.4, 4.8, z - w * 0.6], [q * 18.8, 12.0, z + w * 0.4], [q * 17.6, 20.6, z - w * 0.6]], &[1.5, 1.2, 1.9, 1.4], 4, k.bone, k.tint);
            }
        }
        // (somebody's shoes. They have been polished, and they stand where one's feet would be)
        for q in LR {
            let c = hx(0x4A3028);
            m.taper([q * 2.5, 0.9, 1.4], [q * 2.9, 0.8, -4.0], [2.4, 1.7], [2.0, 1.2], 0.0, "leather", c);
            pipe(m, &[[q * 2.5, 0.2, 2.2], [q * 2.45, 3.6, 2.4]], &[1.8, 1.6], 4, "leather", c);
        }
        // ---- the book, on a rest, and the page that is being read
        m.t(0.0, DESK, -7.4, 16.0, 2.0, 6.4, t.bright.0, t.bright.1);
        m.t(0.0, DESK + 2.0, -7.4, 20.6, 0.5, 9.4, t.hide.0, t.hide.1.scale(0.8));
        for q in LR {
            m.t(q * 4.9, DESK + 2.5, -7.4, 9.6, 0.86, 8.8, "paper", hx(0xE8DCC0));
            m.mat(q * 4.9, PAPER, -7.4, 9.4, 8.6, 0.0, "ledger_page", W);
        }
        m.joint(PAGE, [0.0, PAPER + 0.1, -7.4], |m| {
            let y = PAPER + 0.12;
            m.decal([[9.6, y, -3.1], [9.6, y, -11.7], [0.1, y, -11.7], [0.1, y, -3.1]], "ledger_page", W);
            m.decal([[0.1, y - 0.05, -3.1], [0.1, y - 0.05, -11.7], [9.6, y - 0.05, -11.7], [9.6, y - 0.05, -3.1]], "ledger_page", hx(0xF0E8E0));
        });
        // (what a letter is written on; it lies ready in the chin)
        m.joint(SHEET, SLOT.to_array(), |m| {
            let [w, h] = [LEAF[0] * 0.5, LEAF[1] * 0.5];
            let at = |x: f32, y: f32, z: f32| (SLOT + Vec3::new(x, y, z)).to_array();
            m.decal([at(-w, h, 0.03), at(-w, -h, 0.03), at(w, -h, 0.03), at(w, h, 0.03)], "paper", W);
            m.decal([at(w, h, -0.03), at(w, -h, -0.03), at(-w, -h, -0.03), at(-w, h, -0.03)], "plaster_white", hx(0xF4EEE0));
        });
        m.joint(CLOTH, [-WRIST.x + 1.2, PAPER + 0.4, -7.4], |m| m.t(-WRIST.x + 1.2, PAPER + 0.12, -7.4, 5.2, 0.55, 4.8, "cloth", hx(0xF4F0EC)));
        // ---- what else there is on it: ink; what has been paid, on a spike; and a picture of somebody, turned to them
        pipe(m, &[[-17.0, DESK, -4.6], [-17.0, DESK + 1.8, -4.6], [-17.0, DESK + 2.6, -4.6]], &[1.9, 1.8, 0.8], 5, "glass_dark", W);
        pipe(m, &[[-15.4, DESK, 2.0], [-15.4, DESK + 6.4, 2.0]], &[0.36, 0.1], 3, t.bright.0, t.bright.1);
        for i in 0..3 {
            m.r(-15.4, DESK + 1.0 + 0.9 * i as f32, 2.0, 5.0, 0.24, 3.4, [4.0 - 5.0 * i as f32, 30.0 * i as f32 - 14.0, 5.0 - 4.0 * i as f32], "label", hx([0xF0E8D8, 0xE8D8C8, 0xE0E0E8][i]));
        }
        m.r(14.6, DESK + 2.9, -6.4, 4.6, 5.8, 0.7, [-14.0, -140.0, 0.0], t.bright.0, t.bright.1);
        // whose it is, on a plate
        m.pic(0.0, 14.4, edge(0.0) - 0.2, 7.6, 2.6, [9.0, 0.0, 0.0], "label", hx(0xE8D8A8));
        let _ = s;
    }

    /// They press themselves. There are twenty of them, and somebody who sees them from the other side of the counter thinks of something else.
    fn keys(m: &mut M, k: &Skin, on: bool) {
        let ivory = if k.kuro { ("plastic", hx(0x2C2E38)) } else { ("ceramic", if k.tier == 0 { hx(0xA89878) } else { hx(0xE8DCC0) }) };
        for n in 0..10usize {
            let spot = |i: usize, row: usize| { let x = 14.6 * ((i as f32 + 0.5 + 0.25 * row as f32) / 10.0 * 2.0 - 1.0); let z = edge(x) + 0.9 + 2.5 * row as f32; Vec3::new(x, DESK + 0.1 + 0.9 * row as f32, z) };
            let at = spot(n, 0);
            m.joint(KEY + n as u8, at.to_array(), |m| {
                for (i, row) in [(n, 0usize), ((n + 5) % 10, 1)] {
                    let o = spot(i, row);
                    // (narrower at the top, and it leans out a little: those at the sides are broader)
                    let (x, w) = (o.x, 1.15 + 0.030 * o.x.abs());
                    let (h, d) = (3.0 - 0.05 * x.abs(), 0.85);
                    let p = |a: f32, b: f32, c: f32| o + Vec3::new(a * w * (1.0 - 0.24 * b), b * h, c * d * (1.0 - 0.3 * b) - 0.9 * b);
                    let c = ivory.1.scale(0.92 + 0.08 * ((i * 7 + row * 3) % 5) as f32 / 4.0);
                    let (mid, half) = (o + Vec3::Y * h * 0.5, Vec3::new(w, h * 0.5, d));
                    m.faces(mid, half, Quat::IDENTITY, ivory.0, c, [([p(1.0, 1.0, -1.0), p(1.0, 0.0, -1.0), p(-1.0, 0.0, -1.0), p(-1.0, 1.0, -1.0)], 0.0), ([p(-1.0, 1.0, -1.0), p(-1.0, 0.0, -1.0), p(-1.0, 0.0, 1.0), p(-1.0, 1.0, 1.0)], 0.0), ([p(1.0, 1.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 0.0, -1.0), p(1.0, 1.0, -1.0)], 0.0)]);
                    // (where they have it dark, there is a light in each)
                    m.glow = on && k.kuro && k.tier > 0;
                    m.faces(mid, half, Quat::IDENTITY, if m.glow { "lamp_white" } else { ivory.0 }, if m.glow { hx(0x3AA8C0) } else { c }, [([p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0), p(-1.0, 1.0, 1.0)], 0.0)]);
                    m.glow = false;
                }
            });
        }
    }

    /// How broad it is behind them, from the desk up, and how far back.
    fn wing(u: f32, v: f32) -> Vec3 {
        const W: [f32; 7] = [12.4, 11.0, 13.6, 17.0, 17.4, 14.6, 8.6];
        let (n, k) = ((v * 6.0).floor().min(5.0) as usize, v * 6.0 - (v * 6.0).floor().min(5.0));
        let x = 1.0 - 2.0 * u;
        let w = W[n] + (W[n + 1] - W[n]) * k;
        // (it comes round them on both sides)
        Vec3::new(x * w, 21.6 + 38.0 * v, 12.4 - 7.4 * x * x * (0.45 + 0.55 * (v * PI).sin()) - 2.4 * v * v)
    }
    /// It is a good chair, or was: the back of one, with ears to it, and it has grown a good deal.
    fn back(m: &mut M, s: &Look, k: &Skin, t: &Stuffs) {
        m.joint(BACK, [0.0, 38.0, 12.0], |m| sheet(m, [6, 6], [34.0, 40.0], t.hide.0, t.hide.1, wing));
        // what is behind that
        sheet(m, [3, 6], [40.0, 40.0], t.wood.0, t.wood.1.scale(0.85), |u, v| {
            let e = wing(0.0, v);
            let x = e.x * [-1.0, -0.78, 0.78, 1.0][(u * 3.0).round() as usize];
            Vec3::new(x, e.y, if u > 0.1 && u < 0.9 { 14.8 - 3.0 * v * v } else { e.z })
        });
        // ---- the bone it is stretched on, up the one side and down the other; and brass nails
        let rim: Vec<[f32; 3]> = (0..=6).map(|i| wing(0.0, i as f32 / 6.0)).chain((0..=6).rev().map(|i| wing(1.0, i as f32 / 6.0))).map(|p| (p + Vec3::NEG_Z * 0.3).to_array()).collect();
        pipe(m, &rim, &[1.3, 1.2, 1.4, 1.9, 1.7, 1.5, 1.7, 1.7, 1.5, 1.7, 1.9, 1.4, 1.2, 1.3], 4, k.bone, k.tint);
        for q in LR {
            // ribs, that come round from there
            for i in 0..3 {
                let v = 0.20 + 0.15 * i as f32;
                let (a, b) = (wing(0.0, v), wing(0.0, v + 0.03));
                pipe(m, &[[q * a.x * 0.80, a.y + 1.0, 14.4], [q * (a.x + 1.6), a.y, 10.4], [q * (b.x - 2.6), b.y - 2.0, 5.2]], &[1.3, 1.2, 0.3], 3, k.bone, k.tint.scale(0.95));
            }
            // what feeds it: up out of the desk and in at the shoulder
            pipe(m, &[[q * 12.6, DESK, 9.6], [q * 14.4, 33.0, 12.0], [q * 15.6, 48.0, 9.6]], &[1.0], 3, "cable_black", W);
        }
        // ---- two reels: a full one, and one that is waiting for it; and from the one to the other, by way of the neck of whoever sits there, a tape
        for (i, (x, y, r)) in [(-6.8f32, 55.0f32, 5.6f32), (7.6, 53.6, 4.3)].into_iter().enumerate() {
            let o = [x, y, 5.0];
            pipe(m, &[[x, y, 5.4], [x, y, 10.8]], &[1.3], 4, t.bright.0, t.bright.1);
            m.joint(REEL[i], o, |m| {
                m.lathe(o, [0.0, 0.0, -1.0], &[[r - 0.5, 0.5], [r, 0.5], [r, -0.6]], 8, t.bright.0, t.bright.1);
                if i == 0 {
                    m.pic(x, y - r + 0.3, 4.6, r * 2.0 - 0.6, r * 2.0 - 0.6, [0.0; 3], "reel", W);
                } else {
                    // (three spokes, and what there is on it so far)
                    for n in 0..3 {
                        let (s, c) = (n as f32 * TAU / 3.0 + 0.4).sin_cos();
                        let p = |a: f32, b: f32| [x + c * a - s * b, y + s * a + c * b, 4.7];
                        m.faces(Vec3::new(x + c * 2.0, y + s * 2.0, 4.7), Vec3::new(2.0, 2.0, 0.2), Quat::IDENTITY, t.bright.0, t.bright.1.scale(0.9), [([p(0.0, 0.8), p(0.0, -0.8), p(r - 0.3, -0.4), p(r - 0.3, 0.4)].map(Vec3::from), 0.0)]);
                    }
                    m.pic(x, y - 1.7, 4.6, 3.4, 3.4, [0.0; 3], "reel", W);
                }
            });
            m.film([[x.signum() * 1.6, y - r * 0.6, 8.0], [x.signum(), 35.0, 9.4], [x.signum(), 35.0, 10.0], [x.signum() * 1.6, y - r * 0.6, 8.6]], "cast_black", W);
        }
        // (and what is in the books by now)
        for (i, (y, w, a)) in [(59.0f32, 13.0f32, 4.0f32), (61.3, 11.6, -7.0), (63.4, 12.2, 2.0)].into_iter().enumerate() {
            m.r(-1.5 + i as f32, y + 1.0, 9.0, w, 2.1, 7.6, [0.0, a, 0.0], ["leather", "cloth", "leather"][i], hx([0x9A5A48, 0x5A6A62, 0x7A7468][i]));
        }
        // ---- a bell over all of it; how hard it is thinking; and a lever, for when it is to come to an end with that
        m.joint(BELL, [1.2, 59.4, 5.4], |m| {
            m.lathe([1.2, 57.0, 5.4], [0.0, 1.0, 0.0], &[[2.4, 0.0], [2.0, 1.4], [0.6, 2.4]], 6, t.bright.0, t.bright.1);
        });
        pipe(m, &[[1.2, 59.2, 5.4], [1.0, 58.6, 9.0]], &[0.5, 0.7], 4, k.bone, k.tint);
        let o = Vec3::new(-19.0, 27.0, 1.6);
        pipe(m, &[(o + Vec3::Z * 1.8).into(), o.into()], &[2.2, 3.1], 6, t.bright.0, t.bright.1);
        m.pic(o.x, o.y - 2.15, o.z, 4.3, 4.3, [0.0; 3], "gauge_face", W);
        m.joint(NEEDLE, (o + Vec3::NEG_Z * 0.2).into(), |m| m.faces(o, Vec3::new(0.5, 2.0, 0.2), Quat::IDENTITY, "fruit_red", W, [([Vec3::new(0.1, 1.9, -0.2), Vec3::new(0.35, -0.5, -0.2), Vec3::new(-0.35, -0.5, -0.2), Vec3::new(-0.1, 1.9, -0.2)].map(|p| o + p), 0.0)]));
        pipe(m, &[[-19.0, DESK, 3.4], [-19.0, 26.0, 3.2]], &[1.0, 0.8], 4, t.bright.0, t.bright.1);
        pipe(m, &[[19.6, 16.6, 0.0], [22.2, 16.6, 0.0]], &[1.6, 1.2], 4, t.bright.0, t.bright.1);
        m.joint(LEVER, [21.8, 16.6, 0.0], |m| {
            pipe(m, &[[21.8, 16.6, 0.0], [22.2, 23.0, -1.0], [22.0, 28.0, -0.6]], &[0.7, 0.5, 0.5], 4, t.bright.0, t.bright.1);
            pipe(m, &[[22.0, 27.6, -0.6], [21.9, 29.4, -0.6], [21.9, 30.6, -0.6]], &[0.6, 1.3, 0.3], 4, "cast_black", W);
        });
        let _ = s;
    }

    /// A lamp for reading by, on a neck of its own.
    fn lamp(m: &mut M, k: &Skin, t: &Stuffs, on: bool) {
        pipe(m, &[[FOOT.x, DESK, FOOT.z], [FOOT.x, DESK + 1.4, FOOT.z]], &[2.8, 0.8], 5, t.bright.0, t.bright.1);
        m.joint(LAMP[0], FOOT.into(), |m| {
            pipe(m, &[FOOT.into(), FOOT.lerp(CROOK, 0.5).into(), CROOK.into()], &[1.1, 0.7, 0.8], 4, "vertebrae", W);
            m.joint(LAMP[1], CROOK.into(), |m| {
                pipe(m, &[CROOK.into(), CROOK.lerp(SHADE, 0.5).into(), SHADE.into()], &[0.8, 0.6, 0.7], 4, "vertebrae", W);
                m.joint(LAMP[2], SHADE.into(), |m| {
                    // a trough of green glass with the light in it
                    let o = SHADE + Vec3::Y * 0.4;
                    let at = |x: f32, a: f32, r: f32| { let (s, c) = a.to_radians().sin_cos(); o + Vec3::new(x, c * r - 2.0, -s * r) };
                    sheet(m, [1, 5], [8.4, 9.0], t.glass.0, t.glass.1, |u, v| at(4.0 * (1.0 - 2.0 * u), 84.0 - 168.0 * v, 2.6));
                    for q in LR {
                        m.faces(at(q * 4.0, 0.0, 1.0), Vec3::new(0.3, 1.4, 2.6), Quat::IDENTITY, t.bright.0, t.bright.1, [([at(q * 4.0, 40.0, 2.6), at(q * 4.0, 84.0, 2.6), at(q * 4.0, -84.0, 2.6), at(q * 4.0, -40.0, 2.6)], 0.0)]);
                    }
                    let y = o.y - 1.4;
                    if on { m.glow(o.x, y, o.z, 7.0, 0.8, 1.6, "lamp_warm", if k.kuro { hx(0xC0E8FF) } else { hx(0xFFE4B0) }) } else { m.b(o.x, y, o.z, 7.0, 0.8, 1.6, "glass_dark") }
                });
            });
        });
    }

    /// An arm in a sleeve, as clerks have them, with a white cuff to it. It comes out of the wall.
    fn arm(m: &mut M, i: usize, q: f32, k: &Skin, t: &Stuffs) {
        let on = |v: Vec3| Vec3::new(v.x * q, v.y, v.z);
        let (a, b, c) = (on(SHOULDER), on(ELBOW), on(WRIST));
        let [s, e, w, f, first] = ARM[i];
        let at = |p: Vec3, r: Vec3, k: f32| p.lerp(r, k).to_array();
        pipe(m, &[(a + Vec3::new(-q * 1.8, 0.4, 5.0)).into(), (a + Vec3::new(q * 0.6, 0.0, 0.6)).into(), (a + Vec3::new(q * 1.4, 0.0, -1.6)).into()], &[3.0, 3.5, 1.2], 6, t.bright.0, t.bright.1);
        m.joint(s, a.into(), |m| {
            pipe(m, &[at(a, b, -0.10), at(a, b, 0.06), at(a, b, 0.5), at(a, b, 0.94)], &[1.6, 2.8, 2.6, 2.2], 5, t.sleeve.0, t.sleeve.1);
            m.joint(e, b.into(), |m| {
                // (there is a patch on the elbow. It leans on it a good deal)
                pipe(m, &[at(b, c, -0.13), at(b, c, 0.02), at(b, c, 0.20)], &[1.2, 2.5, 2.3], 5, "leather", hx(0x9A7A60));
                pipe(m, &[at(b, c, 0.12), at(b, c, 0.5), at(b, c, 0.84)], &[2.3, 2.3, 1.8], 5, t.sleeve.0, t.sleeve.1.scale(1.08));
                pipe(m, &[at(b, c, 0.80), at(b, c, 0.95)], &[1.95, 2.1], 6, t.white.0, t.white.1);
                m.joint(w, c.into(), |m| hand(m, q, c, k, t, f, first));
            });
        });
    }
    /// Drawn with the palm down and the fingers pointing to whoever comes. They are long, and very clean; and the first one of the right hand has a nib to it.
    fn hand(m: &mut M, q: f32, c: Vec3, k: &Skin, t: &Stuffs, f: u8, first: u8) {
        let at = |x: f32, y: f32, z: f32| (c + Vec3::new(x * q, y, z)).to_array();
        let (skin, sc) = match (k.tier, k.kuro) { (0, _) => ("wax", hx(0xA89880)), (_, true) => ("plastic", hx(0x34363E)), (1, _) => ("wax", hx(0xD0C0A8)), _ => ("ceramic", hx(0xF0E2D4)) };
        pipe(m, &[at(0.0, 0.0, 1.6), at(0.0, 0.0, -0.4)], &[1.0, 1.1], 4, t.bright.0, t.bright.1);
        m.taper(at(0.0, 0.0, 0.0), at(0.0, 0.1, -PALM), [2.3, 1.5], [4.0, 1.3], 0.0, skin, sc);
        pipe(m, &[at(-1.9, 0.15, -PALM), at(1.9, 0.15, -PALM)], &[0.62], 4, t.bright.0, t.bright.1);
        // the thumb
        pipe(m, &[at(-1.1, -0.2, -0.9), at(-2.7, -0.5, -2.8), at(-3.1, -1.0, -4.8)], &[0.75, 0.62, 0.36], 4, skin, sc);
        // and four fingers
        let one = |m: &mut M, j: usize| {
            let x = -1.48 + 0.98 * j as f32;
            let l = [1.0, 1.10, 1.02, 0.80][j] * FINGER;
            pipe(m, &[at(x, 0.1, -PALM), at(x * 1.06, 0.35, -PALM - l * 0.52), at(x * 1.08, -0.35, -PALM - l * if j == 0 && q > 0.0 { 0.84 } else { 1.0 })], &[0.60, 0.52, 0.30], 4, skin, sc);
            if j == 0 && q > 0.0 {
                pipe(m, &[at(x * 1.07, -0.05, -PALM - l * 0.76), at(x * 1.08, -0.5, -PALM - l * 1.08)], &[0.42, 0.06], 4, "steel_dark", W);
            }
            if j == 1 && q < 0.0 {
                // (and there is a ring on the left one, with a seal in it)
                pipe(m, &[at(x, 0.25, -PALM - 1.1), at(x * 1.02, 0.3, -PALM - 1.9)], &[0.85], 4, t.bright.0, t.bright.1);
                pipe(m, &[at(x, 0.8, -PALM - 1.5), at(x, 1.5, -PALM - 1.5)], &[0.9, 0.7], 4, t.bright.0, t.bright.1);
            }
        };
        m.joint(f, at(0.0, 0.1, -PALM), |m| for j in 1..4 { one(m, j) });
        m.joint(first, at(-1.48, 0.1, -PALM), |m| one(m, 0));
    }

    // ------------------------------------------------------------------------------------ how it stands

    /// A hand of its own: where the wrist is, which way the fingers go and which way the palm looks; and how far they are bent, the first by itself, degrees.
    #[derive(Clone, Copy)]
    struct Hand {
        at: Vec3,
        to: Vec3,
        palm: Vec3,
        bent: f32,
        first: f32,
    }
    impl Hand {
        fn turn(&self) -> Quat {
            both(Vec3::NEG_Z, Vec3::NEG_Y, self.to, self.palm)
        }
        /// With the tip of the first finger there. `q`: which hand it is.
        fn tip(q: f32, tip: Vec3, to: Vec3, palm: Vec3) -> Hand {
            let h = Hand { at: tip, to, palm, bent: -34.0, first: 0.0 };
            Hand { at: tip - h.turn() * Vec3::new(-1.6 * q, -0.45, -PALM - FINGER * 1.06), ..h }
        }
        fn blend(self, o: Hand, k: f32) -> Hand {
            let l = |a: f32, b: f32| a + (b - a) * k;
            // (the way it is turned goes round and not through)
            let t = self.turn().slerp(o.turn(), k).normalize();
            Hand { at: self.at.lerp(o.at, k), to: t * Vec3::NEG_Z, palm: t * Vec3::NEG_Y, bent: l(self.bent, o.bent), first: l(self.first, o.first) }
        }
        /// The same, and in the middle of it so much further up and to the front, so that nothing is swept off the desk.
        fn by(self, o: Hand, k: f32, up: f32) -> Hand {
            let h = self.blend(o, k);
            Hand { at: h.at + Vec3::new(0.0, up, -0.6 * up) * hump(k), ..h }
        }
    }
    fn mirror(q: f32, v: Vec3) -> Vec3 {
        Vec3::new(v.x * q, v.y, v.z)
    }
    /// Flat on the page, as it is drawn.
    fn flat(c: &Cue, q: f32) -> Hand {
        Hand { at: mirror(q, WRIST) + Vec3::Y * (0.3 + 0.12 * c.sway(0.12, 0.0)), to: Vec3::new(-0.16 * q, -0.05, -1.0), palm: Vec3::NEG_Y, bent: -4.0, first: -3.0 }
    }
    /// A place on one of the two pages: which hand's page that is, which line, and how far along it.
    fn entry(q: f32, line: f32, k: f32) -> Vec3 {
        // (one reads from the left to the right, on both of them: that is to the right of whoever sits there)
        Vec3::new(4.9 * q - 3.6 + 7.2 * k, PAPER + 0.25, -10.6 + 1.05 * line)
    }
    fn points(q: f32, at: Vec3) -> Hand {
        Hand::tip(q, at, Vec3::new(-0.34 * q, -0.40, -0.85), Vec3::new(-0.30 * q, -1.0, 0.30))
    }
    /// How large whoever it is is: how high their head is over the end of the neck, and how broad.
    fn head(c: &Cue) -> [f32; 2] {
        c.load.map_or([12.6, 11.0], |l| [l.head[0].clamp(8.0, 16.0), l.head[1].clamp(8.0, 14.0)])
    }
    fn here(c: &Cue) -> bool {
        c.seats[0].here || c.load.is_some()
    }
    /// Is there anybody to do it for?
    fn awake(c: &Cue) -> f32 {
        if c.seats[0].here { c.seats[0].awake } else { c.load.is_some_and(|l| l.awake) as u8 as f32 }
    }
    fn fear(c: &Cue) -> f32 {
        c.seats[0].fear.max(c.load.map_or(0.0, |l| if c.is(IDLE) { 0.0 } else { l.fear * 0.6 })).clamp(0.0, 1.0) * awake(c)
    }
    /// How near whoever looks on is, 0..1.
    fn near(c: &Cue, far: f32) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease((((e - Vec3::new(0.0, 40.0, 0.0)).length() - far) / 40.0).clamp(0.0, 1.0)))
    }

    /// Where the two hands are that has nothing to do but keep the books.
    fn rests(c: &Cue, i: usize) -> Hand {
        let q = LR[i];
        let flat = flat(c, q);
        if !here(c) {
            // ---- nobody sits there. They wait, and drum; and if somebody comes, the right one is held out: do sit down
            let n = c.t * 0.9;
            let drum = (n.fract() < 0.42 && hash01(n.floor().max(0.0) as u64, &[i as i64]) < 0.6) as u8 as f32;
            let beat = |late: f32| hump(((n.fract() / 0.42 - late) / 0.45).clamp(0.0, 1.0)) * drum;
            let waits = Hand { bent: -14.0 + 9.0 * beat(0.0), first: -10.0 + 11.0 * beat(0.4), ..flat };
            let asks = Hand { at: Vec3::new(9.6, 31.4 + 0.4 * c.sway(0.2, 0.0), -9.0), to: Vec3::new(-0.78, 0.10, 0.55), palm: Vec3::new(0.12, 1.0, -0.30), bent: -16.0, first: -2.0 };
            return if q > 0.0 { waits.by(asks, near(c, 84.0), 2.0) } else { waits };
        }
        if q > 0.0 {
            // ---- one line after another, and at the foot of the page it begins again
            let n = c.t / 3.1;
            let (line, k) = (n.floor().rem_euclid(7.0), n.fract());
            let next = ease(((k - 0.76) / 0.24).clamp(0.0, 1.0));
            let at = entry(1.0, line, 0.05 + 0.85 * (k / 0.76).min(1.0)).lerp(entry(1.0, (line + 1.0).rem_euclid(7.0), 0.05), next);
            points(1.0, at + Vec3::Y * (0.9 * hump(next) + 0.10 * (c.t * 9.0).sin().max(0.0)))
        } else {
            // ---- and the other lies there; or, if they are afraid, along their cheek
            let k = ease(((fear(c) - 0.45) / 0.25).clamp(0.0, 1.0));
            flat.by(cheek(c, 0.5 + 0.5 * c.sway(0.13, 0.0)), k, 3.0)
        }
    }
    /// The left hand along the left cheek, the fingers up past the ear, and so far down.
    fn cheek(c: &Cue, down: f32) -> Hand {
        let [h, w] = head(c);
        Hand { at: SEAT + Vec3::new(-w * 0.5 - 2.4, h * 0.10 - 2.6 * down, -4.4), to: Vec3::new(0.05, 0.90, 0.42), palm: Vec3::new(1.0, 0.0, 0.10), bent: 6.0, first: 3.0 }
    }

    /// The sheet of paper: where its middle is, and how it is turned from how it lies in the slot. (What is written on it looks to them.)
    #[derive(Clone, Copy)]
    struct Leaf {
        at: Vec3,
        turn: Quat,
    }
    impl Leaf {
        fn to(self, o: Leaf, k: f32) -> Leaf {
            Leaf { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize() }
        }
        fn p(&self, x: f32, y: f32) -> Vec3 {
            self.at + self.turn * Vec3::new(x, y, 0.0)
        }
        /// Between the thumb and the fingers, by the edge on the side of that hand. How far down one looks at the back of it: 0 it is held up from behind .. 1 it is laid down from above.
        fn held(&self, q: f32, to: Vec3, down: f32) -> Hand {
            let h = Hand { at: Vec3::ZERO, to, palm: Vec3::new(0.0, 0.10, 1.0).lerp(Vec3::new(0.0, -1.0, 0.20), down), bent: -10.0, first: -6.0 };
            Hand { at: self.p(LEAF[0] * 0.5 * q, 1.2) - h.turn() * Vec3::new(0.0, -0.7, -PALM - FINGER * 0.62), ..h }
        }
    }
    fn risen(by: f32) -> Leaf {
        Leaf { at: SLOT + Vec3::new(0.0, by, -0.05 * by), turn: Quat::IDENTITY }
    }
    /// So far out of the slot, when so many lines have been written on it.
    fn written(lines: u8) -> f32 {
        3.0 + 1.35 * lines as f32
    }
    /// Before their eyes, a little under them, as one holds a letter for somebody who has no hands.
    fn shown(c: &Cue) -> Leaf {
        Leaf { at: SEAT + Vec3::new(0.4, head(c)[0] * 0.42 + 0.3 * c.sway(0.4, 0.0), -15.2), turn: turned(12.0, 0.0, 2.0) }
    }
    fn on_the_book() -> Leaf {
        Leaf { at: Vec3::new(1.4, PAPER + 0.5, -7.2), turn: turned(-90.0, 0.0, 0.0) * turned(0.0, 0.0, -7.0) }
    }
    /// Held out over the desk, for whoever has come for it.
    fn sent(c: &Cue) -> Leaf {
        let to = c.eye.unwrap_or(Vec3::new(20.0, 52.0, -110.0));
        let d = (to - Vec3::new(0.0, 36.0, -10.0)).normalize_or(Vec3::NEG_Z);
        // (tipped over towards them, so that they can read it, if they can read upside down)
        Leaf { at: Vec3::new(2.4 + 7.0 * d.x.clamp(-0.6, 0.6), 33.6, -21.0), turn: Quat::from_rotation_y(-0.5 * d.x.clamp(-0.6, 0.6)) * turned(-128.0, 0.0, -4.0) }
    }
    fn leaf(c: &Cue) -> Leaf {
        let up = |by: f32| risen(by);
        let clear = up(12.6);
        let n = c.beat.arg & 7;
        match c.beat.what {
            // (now and then it comes out crooked, and has to be put straight)
            FEED => { let q = up(written(0) * thud(c.from(0.16, 0.5))); Leaf { turn: turned(0.0, 0.0, [0.0, 9.0, -7.0][n.min(2) as usize] * c.over(0.2, 0.44, 0.58, 0.72)), ..q } }
            TYPE => {
                // it goes along with what is written, to the left, and back with a bell, and up by one
                let (along, back) = (((c.k - 0.04) / 0.76).clamp(0.0, 1.0), c.from(0.84, 0.94));
                let q = up(written(n) + 1.35 * c.from(0.86, 0.96));
                Leaf { at: q.at + Vec3::X * 1.8 * (1.0 - 2.0 * along) * (1.0 - back) * c.from(0.0, 0.05), ..q }
            }
            READ => up(written(n)).to(clear, c.from(0.18, 0.40)).to(shown(c), c.from(0.36, 0.62)),
            SIGN => shown(c).to(on_the_book(), c.from(0.02, 0.34)),
            SEAL => on_the_book(),
            SEND => {
                let out = on_the_book().to(sent(c), c.from(0.06, 0.34));
                out.to(clear, c.from(0.62, 0.84)).to(up(0.0), slam(c.from(0.84, 1.0)))
            }
            // what it comes to
            SLIP => up(0.0).to(clear, thud(c.from(0.0, 0.16))).to(shown(c), c.from(0.22, 0.38)).to(clear, c.from(0.70, 0.86)).to(up(0.0), slam(c.from(0.86, 1.0))),
            _ => up(0.0),
        }
    }

    fn hands(c: &Cue, i: usize) -> Hand {
        let q = LR[i];
        let right = q > 0.0;
        let rest = rests(c, i);
        let flat = flat(c, q);
        // (from the cheek it goes to the page first, and not through somebody's face)
        let base = if right { rest } else { flat };
        let b = c.beat;
        let [h, w] = head(c);
        match b.what {
            // ---- it looks for the place: down the column, and up again to where it was
            OPENS if right => {
                let to = entry(1.0, 1.0, 0.1);
                let down = entry(1.0, 0.0, 0.1).lerp(entry(1.0, 6.6, 0.1), c.from(0.16, 0.52)).lerp(to, c.from(0.60, 0.86));
                rest.by(points(1.0, down), c.from(0.0, 0.18), 1.6)
            }
            LINE => {
                let mine = (b.arg & 8 == 0) == right;
                let line = (b.arg & 7) as f32;
                if mine {
                    let along = entry(q, line, 0.02 + 0.96 * c.from(0.14, 0.86));
                    base.by(points(q, along), c.over(0.0, 0.16, 0.92, 1.0), 1.6)
                } else { flat }
            }
            // ---- by the corner, and over with it; and the other one strokes it flat
            TURN if right => {
                let a = overleaf(c).min(128.0).to_radians();
                let corner = Vec3::new(9.4 * a.cos(), PAPER + 0.2 + 9.4 * a.sin(), -11.0);
                let to = Vec3::new(-0.84, -0.34, 0.42);
                let g = Hand { at: Vec3::ZERO, to, palm: Vec3::new(-0.3, -0.9, 0.2), bent: -18.0, first: -12.0 };
                let g = Hand { at: corner - g.turn() * Vec3::new(-0.6, -0.8, -PALM - FINGER * 0.8), ..g };
                rest.by(g, c.over(0.0, 0.20, 0.60, 0.92), 2.4)
            }
            TURN => {
                let k = c.over(0.60, 0.72, 0.90, 1.0);
                let s = Hand { at: flat.at + Vec3::new(3.8 - 5.6 * c.from(0.70, 0.88), 0.5, 0.4), ..flat };
                // (it is taken away from there first, for there is a page coming)
                let off = Hand { at: flat.at + Vec3::new(-4.6, 2.4, 1.4), ..flat };
                flat.by(off, c.over(0.10, 0.28, 0.56, 0.66), 0.6).by(s, k, 1.0)
            }
            // ---- is that so?
            ASK if right => {
                let at = entry(1.0, (b.arg & 7) as f32, 0.86);
                let tap = hump((c.k - 0.40) / 0.07) + hump((c.k - 0.50) / 0.07) + 0.8 * hump((c.k - 0.80) / 0.07);
                let p = points(1.0, at + Vec3::Y * 0.15);
                rest.by(Hand { first: 15.0 * tap, ..p }, c.over(0.0, 0.16, 0.92, 1.0), 1.2)
            }
            // ---- it wipes their forehead, from one side to the other, and dabs at the temple
            WIPE if !right => {
                let over = |x: f32, y: f32, z: f32| Hand { at: SEAT + Vec3::new(x, y, z), to: Vec3::new(0.95, 0.10, 0.10), palm: Vec3::new(-0.05, -0.12, 1.0), bent: 7.0, first: 5.0 };
                let (y, z) = (h * 0.76, -w * 0.5 - 2.9);
                let a = over(-w * 0.5 - 7.4, y, z);
                let s = Hand { at: a.at + Vec3::X * (w * 0.62) * c.over(0.30, 0.48, 0.52, 0.66) + Vec3::NEG_Z * 0.8 * hump(c.from(0.30, 0.66)), ..a };
                let t = Hand { at: SEAT + Vec3::new(-w * 0.5 - 8.6, h * 0.60, -w * 0.5 + 0.6 - 1.2 * hump((c.k - 0.72) / 0.05).max(hump((c.k - 0.78) / 0.05))), to: Vec3::new(0.86, 0.12, 0.50), palm: Vec3::new(0.45, -0.1, 0.9), ..a };
                let off = Hand { at: t.at + Vec3::new(-4.0, -1.0, -2.0), ..t };
                flat.by(s, c.from(0.06, 0.28), 1.0).blend(t, c.from(0.64, 0.71)).blend(off, c.from(0.79, 0.86)).by(flat, c.from(0.83, 0.99), 1.0)
            }
            // ---- two fingers under their chin: this gentleman would like to know
            CHIN if !right => {
                let m = mind(c);
                let t = turned(m.nod, m.yaw, 0.0);
                let chin = SEAT + t * Vec3::new(-1.0, 0.2, -w * 0.42);
                let g = Hand { at: Vec3::ZERO, to: Vec3::new(0.72, 0.56, 0.30), palm: Vec3::new(-0.30, 0.86, 0.30), bent: 8.0, first: 4.0 };
                let g = Hand { at: chin - g.turn() * Vec3::new(1.0, -0.8, -PALM - FINGER * 0.86), ..g };
                base.by(g, c.over(0.06, 0.32, 0.80, 0.98), 1.4)
            }
            // ---- that is what it comes to
            SUM => { let slap = Vec3::Y * 2.6 * c.over(0.0, 0.20, 0.22, 0.30); Hand { at: flat.at + slap, bent: flat.bent + 6.0 * c.over(0.05, 0.2, 0.24, 0.32), ..flat } }
            // ---- the fingers in one another, turned out, and stretched
            KNUCKLES => {
                let k = c.over(0.0, 0.30, 0.78, 1.0);
                let push = c.over(0.34, 0.56, 0.62, 0.78);
                // (the palms look to them, and then away from them: they are turned about the fingers)
                let to = Vec3::new(-q * 0.93, 0.22, -0.26).normalize();
                let g = Hand { at: Vec3::new(q * (8.2 - 0.6 * push), 29.0 + 1.0 * push, -9.0 - 4.0 * push), to, palm: Quat::from_axis_angle(to, q * 2.7 * push) * Vec3::new(0.0, -0.3, 0.9), bent: -22.0 + 40.0 * push, first: -22.0 + 40.0 * push };
                base.by(g, k, 1.0)
            }
            // ---- over the page as if they were playing; and it is not they who press anything
            RUN => {
                let k = c.over(0.0, 0.16, 0.88, 1.0);
                let r = |late: f32| (c.since() * 15.0 + late + q).sin();
                let x = 7.6 + 1.8 * (c.since() * 3.1 + q).sin();
                base.by(Hand { at: Vec3::new(q * x, 29.4 + 0.5 * r(2.0), -5.0), to: Vec3::new(-0.10 * q, -0.24, -1.0), palm: Vec3::NEG_Y, bent: -16.0 + 13.0 * r(0.0), first: -14.0 + 15.0 * r(1.4) }, k, 0.8)
            }
            // ---- no. Once more; and it knocks, there, where one thinks
            AGAIN if right => {
                let tap = hump((c.k - 0.36) / 0.08) + hump((c.k - 0.50) / 0.08);
                let t = Hand::tip(1.0, SEAT + Vec3::new(w * 0.5 + 1.0 - 0.9 * tap, h * 0.62, -1.4), Vec3::new(-0.92, -0.05, 0.10), Vec3::new(0.0, -0.8, 0.5));
                rest.by(t, c.over(0.02, 0.28, 0.68, 0.96), 3.0)
            }
            PULL if right => {
                let knob = Vec3::new(21.8, 16.6, 0.0) + Quat::from_rotation_x(-lever(c).to_radians()) * Vec3::new(0.1, 12.8, -0.6);
                let g = Hand { at: Vec3::ZERO, to: Vec3::new(0.30, -0.46, -0.84), palm: Vec3::new(0.62, -0.72, 0.30), bent: -34.0, first: -30.0 };
                let g = Hand { at: knob - g.turn() * Vec3::new(0.0, -1.7, -PALM - 1.6), ..g };
                rest.by(g, c.over(0.0, 0.26, 0.82, 1.0), 2.4)
            }
            SLIP if !right => {
                let l = leaf(c);
                base.by(l.held(-1.0, Vec3::new(0.86, 0.06, -0.34), 0.0), c.over(0.02, 0.22, 0.88, 1.0), 1.6)
            }
            // ---- well done
            PAT if right => {
                let p = hump((c.k - 0.36) / 0.13) + hump((c.k - 0.52) / 0.13);
                let g = Hand { at: SEAT + Vec3::new(9.0, h + 4.9 - 1.5 * p.min(1.0), -2.4), to: Vec3::new(-0.97, -0.20, -0.02), palm: Vec3::new(-0.16, -1.0, 0.0), bent: -8.0, first: -8.0 };
                // (up beside them first, and then over)
                let up = Hand { at: SEAT + Vec3::new(14.0, h + 3.0, -5.0), to: Vec3::new(-0.50, 0.50, -0.70), palm: Vec3::new(-0.8, -0.5, 0.2), bent: -6.0, first: -4.0 };
                rest.by(up, c.over(0.0, 0.24, 0.78, 1.0), 2.0).blend(g, c.over(0.20, 0.32, 0.70, 0.82))
            }
            FEED if !right => {
                let l = leaf(c);
                flat.by(l.held(-1.0, Vec3::new(0.86, -0.20, -0.46), 0.0), c.over(0.30, 0.56, 0.74, 1.0), 1.4)
            }
            // (it beats time)
            TYPE if !right => Hand { first: -3.0 + 13.0 * (c.since() * TAU * 1.4).sin().max(0.0), ..flat },
            READ if right => rest.by(leaf(c).held(1.0, Vec3::new(-0.86, 0.10, 0.12), 0.0), c.from(0.0, 0.18), 2.0),
            SIGN if right => {
                let l = leaf(c);
                let held = l.held(1.0, Vec3::new(-0.86, 0.10, 0.12).lerp(Vec3::new(-0.78, -0.36, -0.40), c.from(0.02, 0.34)), c.from(0.02, 0.34));
                // a name, with a loop under it. (It is not always theirs)
                let u = c.from(0.52, 0.88);
                let (s, o) = (u * TAU * 3.5).sin_cos();
                let pen = l.p(-2.6 + 5.4 * u - 0.5 * o, -2.9 + 0.75 * s * (1.0 - 0.5 * u)) + Vec3::Y * 0.2;
                held.by(points(1.0, pen), c.from(0.36, 0.52), 1.4)
            }
            SEAL => {
                let l = leaf(c);
                if right {
                    points(1.0, l.p(2.8, -2.9) + Vec3::Y * 0.2).by(l.held(1.0, Vec3::new(-0.78, -0.36, -0.40), 1.0), c.from(0.10, 0.60), 1.4)
                } else {
                    // the ring, and the whole of its weight on that
                    let press = c.from(0.42, 0.54) * (1.0 - c.from(0.66, 0.74));
                    let g = Hand { at: l.p(-1.6, -2.6) + Vec3::new(-1.2, 5.6 - 2.0 * press, 3.9), to: Vec3::new(0.18, -0.62, -0.76), palm: Vec3::new(0.0, -0.76, 0.62), bent: -86.0, first: -80.0 };
                    flat.by(g, c.over(0.06, 0.38, 0.72, 1.0), 2.0)
                }
            }
            SEND if right => leaf(c).held(1.0, Vec3::new(-0.78, -0.36, -0.40).lerp(Vec3::new(-0.80, 0.10, -0.56), c.over(0.06, 0.34, 0.62, 0.84)), 1.0 - 0.45 * c.from(0.06, 0.34) - 0.55 * c.from(0.62, 0.84)).by(rest, c.from(0.86, 1.0), 2.0),
            _ if matches!(b.what, SUM | SEAL | SIGN | SEND | READ | TYPE | CHIN | WIPE) => if right { rest } else { flat },
            _ => rest,
        }
    }
    /// How far the page is over that is being turned, degrees. At the end of that it lies on the others, and is one of them; and the next is on the other side.
    fn overleaf(c: &Cue) -> f32 {
        if !c.is(TURN) || c.k > 0.93 { 0.0 } else { 128.0 * c.from(0.22, 0.56) + 51.0 * slam(c.from(0.56, 0.68)) }
    }
    fn lever(c: &Cue) -> f32 {
        if c.is(PULL) { 54.0 * c.from(0.30, 0.52) * (1.0 - thud(c.from(0.62, 0.90)).min(1.0)) } else { 1.0 + 0.6 * c.sway(0.07, 0.3) }
    }

    /// How whoever sits there is turned: to their left, up, and over to one side, degrees; and how far they are lifted.
    #[derive(Clone, Copy)]
    struct Mind {
        yaw: f32,
        nod: f32,
        roll: f32,
        up: f32,
    }
    fn mind(c: &Cue) -> Mind {
        let b = c.beat;
        if !here(c) {
            // the collar, by itself: it leans out a little
            return Mind { yaw: 7.0 * c.sway(0.05, 0.0), nod: -12.0 + 2.0 * c.sway(0.07, 0.2), roll: 0.0, up: 0.8 + 0.3 * c.sway(0.09, 0.0) };
        }
        let (on, f) = (awake(c), fear(c));
        let shake = f * f * (c.now * 39.0).sin();
        // over the book; and up, at whoever has come
        let mut m = Mind { yaw: 4.0 * c.sway(0.06, 0.0) + 0.6 * shake, nod: -9.0 + 1.4 * c.sway(0.11, 0.3) - 5.0 * (1.0 - on), roll: 1.2 * c.sway(0.04, 0.6) + 4.0 * (1.0 - on), up: 0.2 * c.sway(0.13, 0.0) };
        let at = |to: Vec3, most: f32| towards(SEAT + Vec3::Y * 6.0, to, most);
        let to = |m: Mind, [yaw, nod]: [f32; 2], k: f32| Mind { yaw: m.yaw + (yaw - m.yaw) * k, nod: m.nod + (nod - m.nod) * k, ..m };
        let you = c.eye.map(|e| at(e, 36.0));
        if let Some(e) = you { m = to(m, e, 0.9 * on * near(c, 96.0) * if c.is(IDLE) { 1.0 } else { 0.35 }) }
        m.nod += 3.0 * c.voice.min(1.0) * (c.now * 7.0).sin();
        match b.what {
            OPENS => to(m, [-8.0, -15.0], c.over(0.0, 0.2, 0.8, 1.0)),
            LINE => { let k = c.over(0.0, 0.14, 0.88, 1.0); let w = if b.arg & 8 == 0 { -1.0 } else { 1.0 }; to(m, [w * 9.0 + 5.0 - 10.0 * c.from(0.14, 0.86), -15.0 + 0.5 * (b.arg & 7) as f32], k) }
            TURN => to(m, [6.0 - 14.0 * c.from(0.2, 0.7), -13.0], c.over(0.0, 0.2, 0.8, 1.0)),
            ASK => Mind { roll: m.roll + 3.0 * c.over(0.4, 0.6, 0.8, 1.0), ..to(m, at(light(c).0, 30.0), 0.8 * c.over(0.16, 0.36, 0.74, 0.94) * on) },
            WIPE => Mind { roll: m.roll - 5.0 * c.over(0.28, 0.46, 0.60, 0.8), ..to(m, [0.0, 2.0], c.over(0.10, 0.26, 0.82, 1.0)) },
            CHIN => { let k = c.over(0.24, 0.52, 0.78, 1.0); let [y, n] = you.unwrap_or([-10.0, 6.0]); to(m, [y, n + 7.0], k) }
            // it shakes them a little. That is only the machine
            RUN => { let k = c.over(0.0, 0.2, 0.9, 1.0); Mind { yaw: m.yaw + 1.1 * (c.since() * 43.0).sin() * k, nod: m.nod + 6.0 * k + 0.8 * (c.since() * 51.0).sin() * k, ..m } }
            AGAIN => { let tap = hump((c.k - 0.38) / 0.10) + hump((c.k - 0.52) / 0.10); Mind { roll: m.roll + 2.6 * tap, ..to(m, at(light(c).0, 30.0), 0.5 * c.over(0.1, 0.3, 0.7, 0.96) * on) } }
            PULL => Mind { nod: m.nod + 4.0 * c.over(0.4, 0.52, 0.56, 0.8), ..m },
            SLIP | READ => { let k = c.over(if c.is(READ) { 0.40 } else { 0.24 }, if c.is(READ) { 0.62 } else { 0.38 }, if c.is(READ) { 2.0 } else { 0.70 }, if c.is(READ) { 3.0 } else { 0.86 }); to(m, [5.0 * (c.since() * 4.6).sin(), 1.0 - 4.0 * c.k], k) }
            SIGN => to(m, [-8.0, -15.0], c.over(0.1, 0.4, 0.9, 1.0)),
            PAT => { let p = hump((c.k - 0.38) / 0.15) + hump((c.k - 0.54) / 0.15); Mind { nod: m.nod - 3.6 * p, up: m.up - 0.3 * p, ..m } }
            SEND => match you { Some(e) => to(m, e, on * c.over(0.1, 0.34, 0.62, 0.9)), None => m },
            _ => m,
        }
    }

    /// The lamp: where it burns, and what on.
    fn light(c: &Cue) -> (Vec3, Vec3) {
        let page = Vec3::new(1.0, PAPER, -7.6);
        let face = SEAT + Vec3::new(0.0, 6.5, -4.0);
        let rest = SHADE + Vec3::new(0.3 * c.sway(0.05, 0.1), 0.5 * c.sway(0.08, 0.0), 0.3 * c.sway(0.06, 0.4));
        let to = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k));
        // every now and then it looks up, at whoever stands there: one is dazzled, and then one is not worth it any more
        let k = (c.t * 0.055).fract();
        let glance = ease((k / 0.05).min(1.0)) * (1.0 - ease(((k - 0.22) / 0.06).clamp(0.0, 1.0)));
        let you = c.eye.unwrap_or(Vec3::new(0.0, 50.0, -120.0));
        let up = (SHADE + Vec3::new(-0.6, 3.0, -1.6), you);
        let own = if !here(c) { to((rest, SEAT + Vec3::NEG_Y * 1.0), up, 0.9 * glance * near(c, 110.0)) } else { to((rest, page), up, glance * near(c, 90.0) * c.is(IDLE) as u8 as f32) };
        // (and when they speak: it wants to see whether they mean it)
        let own = to(own, (SHADE + Vec3::new(-1.0, 4.0, -3.4), face), 0.85 * ease((c.voice * 1.4).min(1.0)) * here(c) as u8 as f32);
        let bright = (SHADE + Vec3::new(-2.4, 6.6, -6.4), face);
        match c.beat.what {
            OPENS => to(own, (rest + Vec3::new(-2.0, -4.0, 0.0), entry(1.0, 3.0, 0.3)), c.over(0.0, 0.24, 0.8, 1.0)),
            LINE => to(own, (rest + Vec3::new(-1.0, -3.6, 0.0), entry(if c.beat.arg & 8 == 0 { 1.0 } else { -1.0 }, (c.beat.arg & 7) as f32, c.from(0.14, 0.86))), c.over(0.0, 0.2, 0.9, 1.0)),
            ASK => to(own, bright, c.over(0.10, 0.34, 0.74, 0.96)),
            AGAIN => to(own, bright, c.over(0.02, 0.24, 0.72, 0.96)),
            SLIP | READ => { let l = leaf(c); to(own, (rest + Vec3::new(0.6, 6.0, -8.0), l.at), c.over(0.24, 0.44, if c.is(READ) { 2.0 } else { 0.70 }, if c.is(READ) { 3.0 } else { 0.9 })) }
            SIGN | SEAL => (rest + Vec3::new(-1.6, -3.0, 0.0), leaf(c).at),
            TYPE | FEED => to(own, (rest, leaf(c).p(0.0, 3.0)), 0.8),
            _ => own,
        }
    }

    /// How far down a key is, 0..1. Somebody is playing, and one does not see who.
    fn press(c: &Cue, n: usize) -> f32 {
        let hit = |t: f32, rate: f32, seed: i64| { let x = (t * rate).max(0.0); if (hash01(x.floor() as u64, &[seed, 0x4B]) * 10.0) as usize == n { hump(x.fract()) } else { 0.0 } };
        let t = c.since();
        match c.beat.what {
            // up all of them, and down, and up
            RUN => { let x = (t * 1.35).fract() * 2.0; let at = -1.0 + 11.0 * if x < 1.0 { x } else { 2.0 - x }; let two = -1.0 + 11.0 * (t * 0.9 + 0.3).fract(); (1.0 - (at - n as f32).abs() / 1.5).max(1.0 - (two - n as f32).abs() / 1.1).max(0.0) * c.over(0.02, 0.10, 0.92, 0.99) }
            TYPE => (hit(t, 9.5, c.dice as i64 & 0xFFFF).max(hit(t + 0.03, 6.1, 17))) * c.over(0.0, 0.04, 0.80, 0.83),
            LINE => hit(t, 6.0, 5 + c.beat.arg as i64) * c.over(0.12, 0.18, 0.84, 0.9),
            SUM | PULL => { let at = if c.is(SUM) { 0.25 } else { 0.52 }; hump(((c.k - at) / 0.14).clamp(0.0, 1.0)) }
            _ => {
                // a few of them now and then, by themselves; and more of it when somebody speaks
                let w = c.now / 2.9;
                let some = hash01(w.floor().max(0.0) as u64, &[3]) < 0.42 * here(c) as u8 as f32 + 0.5 * c.voice.min(1.0);
                if some { hit(c.now, 7.0, 3) * hump((w.fract() / 0.55).min(1.0)).min(1.0) } else { 0.0 }
            }
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let b = c.beat;
        let f = fear(c);
        for n in 0..10 {
            let k = press(c, n);
            j.slide(KEY + n as u8, Vec3::new(0.0, -0.9 * k, 0.15 * k)).turn(KEY + n as u8, Vec3::X, -9.0 * k);
        }
        // ---- the leather breathes, and a little faster than they do
        let breath = 0.5 + 0.5 * c.sway(0.15 + 0.0 * f, 0.0);
        j.size(BACK, Vec3::new(1.0 + 0.012 * breath, 1.0, 1.0 + 0.09 * breath));
        // ---- the reels: whole turns, whenever it has something to look for
        let own = c.t * 21.0 + 26.0 * (c.t * 0.37).sin();
        let more = match b.what { RUN => 1080.0 * c.from(0.0, 1.0) * if b.arg & 1 == 0 { 1.0 } else { -1.0 }, TYPE | LINE => 360.0 * c.k, TURN => -360.0 * c.from(0.2, 0.9), PULL => -720.0 * c.from(0.54, 1.0), _ => 0.0 };
        j.turn(REEL[0], Vec3::Z, own + more).turn(REEL[1], Vec3::Z, own * 1.36 + more);
        // ---- how hard it thinks; and the bell
        let hard = match b.what { RUN => 20.0 + 24.0 * (b.arg & 3) as f32 + 34.0 * c.from(0.1, 0.9) + 3.0 * (c.since() * 29.0).sin(), AGAIN => 30.0, PULL => 60.0 - 120.0 * c.from(0.5, 0.8), TYPE | LINE => -20.0 + 9.0 * (c.since() * 5.0).sin(), _ => -64.0 + 7.0 * c.sway(0.19, 0.0) + 40.0 * c.voice.min(1.0) };
        j.turn(NEEDLE, Vec3::Z, hard.min(118.0));
        let rung = match b.what { SUM => 0.26, PULL => 0.54, TYPE => 0.85, SEND => 0.99, _ => 2.0 };
        let after = (c.k - rung) * b.secs;
        j.turn(BELL, Vec3::Z, 1.0 * c.sway(0.2, 0.1) + if after > 0.0 { 15.0 * (after * 31.0).sin() * (-3.4 * after).exp() } else { 0.0 });
        j.turn(LEVER, Vec3::X, -lever(c));
        // ---- the page
        let a = overleaf(c);
        j.turn(PAGE, Vec3::Z, a);
        if c.is(TURN) {
            // (what has been turned over is not there any more, and then there is another; nobody sees the difference)
            j.size(PAGE, Vec3::new(1.0 - c.over(0.86, 0.925, 0.935, 1.0), 1.0, 1.0).max(Vec3::new(0.001, 1.0, 1.0)));
        }
        let l = leaf(c);
        j.slide(SHEET, l.at - SLOT).face(SHEET, l.turn, 1.0);

        // ---- whoever sits there
        let m = mind(c);
        j.turn(STEM, Vec3::X, 0.5 * c.sway(0.13, 0.2)).turn(STEM, Vec3::Z, 0.6 * c.sway(0.07, 0.0));
        j.slide(COLLAR, Vec3::Y * m.up).face(COLLAR, turned(m.nod, m.yaw, m.roll), 1.0);
        j.size(COLLAR, if here(c) { Vec3::new(1.0 - 0.05 * f, 1.0, 1.0 - 0.05 * f) } else { Vec3::new(1.12, 1.0, 1.12) });

        // ---- the arms
        let mut left = Hand { at: Vec3::ZERO, to: Vec3::NEG_Z, palm: Vec3::NEG_Y, bent: 0.0, first: 0.0 };
        for (i, q) in LR.into_iter().enumerate() {
            let h = hands(c, i);
            if i == 0 { left = h }
            // (the elbows are kept in, as one is told to)
            j.reach([ARM[i][0], ARM[i][1], ARM[i][2]], h.at, Vec3::new(q * 0.50, -0.75, 0.45));
            j.face(ARM[i][2], h.turn(), 1.0);
            j.turn(ARM[i][3], Vec3::X, h.bent).turn(ARM[i][4], Vec3::X, h.first);
        }
        // ---- the cloth is under the hand that lies there; and in it, when it is wanted
        if c.is(WIPE) {
            let own = Vec3::new(-WRIST.x + 1.2, PAPER + 0.4, -7.4);
            // (as it lay under it, but for so much as the hand has been turned since)
            let t = left.turn();
            let k = c.over(0.02, 0.10, 0.92, 0.98);
            let at = left.at + t * Vec3::new(0.4, -1.3, -7.4);
            j.slide(CLOTH, (at - own) * k);
            j.face(CLOTH, Quat::IDENTITY.slerp(t, k), 1.0);
        }
        // ---- and the lamp
        let (at, to) = light(c);
        j.reach(LAMP, at, Vec3::new(1.0, 0.1, 0.5));
        let d = (to - at).normalize_or(Vec3::NEG_Y);
        // (it burns lengthwise, and hangs level as long as it can)
        j.face(LAMP[2], both(Vec3::NEG_Y, Vec3::X, d, Vec3::new(0.55 - d.z, 0.0, d.x)), 1.0);
    }
    fn hold(_: &Cue, j: &Joints, i: u8) -> Option<Grip> {
        (i == 0).then(|| Grip::new(place(j.point(COLLAR, SEAT.to_array()), Quat::from_mat3a(&j.at(COLLAR).matrix3).normalize())))
    }

    // ------------------------------------------------------------------------------------ what it does

    /// What there is to be read out. With nobody awake there it only leafs through it.
    fn reads(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let kind = l.soul && l.awake;
        let (first, last) = (Beat::new(OPENS, r.range(1.7, 2.3)), Beat::new(SUM, r.range(1.3, 1.8)));
        // (it is warm work, for whoever is at it)
        let after = match r.below(3) { 0 if kind => Some(Beat::new(WIPE, r.range(2.8, 3.4))), 1 if kind => Some(Beat::new(CHIN, r.range(1.9, 2.6))), _ => None };
        let mut left = r.range(11.6, 16.0) - first.secs - last.secs - after.map_or(0.0, |b| b.secs);
        let (mut v, mut side, mut asked, mut n) = (vec![first], r.below(2) as u8, !kind, 0);
        while left > 0.9 || n < 2 {
            let line = r.below(7) as u8;
            v.push(Beat::of(LINE, line | side << 3, r.range(1.3, 2.0)));
            (left, n) = (left - v[v.len() - 1].secs, n + 1);
            // (and once somebody would like to know something about it)
            if !asked && (left < 3.4 || r.chance(0.35)) {
                asked = true;
                v.push(Beat::of(ASK, line, r.range(1.8, 2.6)));
                left -= v[v.len() - 1].secs;
            }
            if left > 2.8 && r.chance(0.42) {
                v.push(Beat::new(TURN, r.range(2.0, 2.6)));
                left -= v[v.len() - 1].secs;
                side = 1;
            } else if r.chance(0.5) {
                side ^= 1;
            }
        }
        v.extend(after);
        v.push(last);
        v
    }
    /// So long as it comes out differently it is done again.
    fn reckons(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let kind = l.soul && l.awake;
        let mut v = vec![];
        if r.chance(0.7) { v.push(Beat::new(KNUCKLES, r.range(1.5, 2.0))) }
        let n = 1 + r.below(3);
        for i in 0..n {
            v.push(Beat::of(RUN, i as u8 | (r.below(2) as u8) << 2, r.range(1.6, 2.6)));
            if kind && i + 1 < n { v.push(if r.chance(0.65) { Beat::new(AGAIN, r.range(1.7, 2.2)) } else { Beat::new(WIPE, r.range(2.6, 3.2)) }) }
        }
        v.push(Beat::new(PULL, r.range(1.7, 2.2)));
        v.push(Beat::new(SLIP, r.range(2.8, 3.8)));
        if kind && r.chance(0.7) { v.push(Beat::new(PAT, r.range(2.0, 2.5))) }
        v
    }
    fn writes(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let kind = l.soul && l.awake;
        let mut v = vec![Beat::of(FEED, r.below(3) as u8, r.range(1.3, 1.7))];
        let n = 2 + r.below(4) as u8;
        for i in 0..n {
            v.push(Beat::of(TYPE, i, r.range(1.3, 2.1)));
            if kind && i + 1 < n && r.chance(0.16) { v.push(Beat::of(CHIN, i, r.range(1.8, 2.4))) }
        }
        v.push(Beat::of(READ, n, if kind { r.range(2.6, 3.6) } else { r.range(1.8, 2.2) }));
        v.push(Beat::new(SIGN, r.range(2.0, 2.6)));
        v.push(Beat::new(SEAL, r.range(1.5, 2.0)));
        v.push(Beat::new(SEND, r.range(2.6, 3.4)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            OPENS | FEED => Touch::Waits,
            LINE | TYPE | RUN => Touch::Read,
            ASK | SLIP | READ => Touch::Looked,
            WIPE => Touch::Washed,
            CHIN | PAT => Touch::Held,
            AGAIN | SIGN => Touch::Judged,
            _ => Touch::Nothing,
        }
    }
    fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        let (at, to) = light(c);
        let d = (to - at).normalize_or(Vec3::NEG_Y);
        let hot = match c.beat.what { ASK | AGAIN => 1.0, _ => 0.55 };
        out.push(Fx { what: Stuff::Glow, at: at + d * 4.0, way: Vec3::X * 46.0, much: hot, hue: 0xFFDCA0 });
        if c.is(SEAL) && (0.5..0.8).contains(&c.k) {
            out.push(Fx { what: Stuff::Smoke, at: j.pivot(SHEET) + Vec3::Y, way: Vec3::new(0.0, 9.0, -1.0), much: 0.22, hue: 0xB8A8A0 });
        }
    }
    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            OPENS => &[Heard(0.06, "creak_brass", 0.16), Heard(0.20, "silk", 0.16), Heard(0.62, "tock", 0.12)],
            LINE => &[Heard(0.14, "print_head", 0.10), Heard(0.50, "button", 0.14)],
            TURN => &[Heard(0.24, "page", 0.34), Heard(0.72, "wipe", 0.14)],
            ASK => &[Heard(0.12, "creak_brass", 0.20), Heard(0.43, "tock", 0.22), Heard(0.53, "tock", 0.22), Heard(0.83, "tock", 0.18)],
            WIPE => &[Heard(0.06, "cloth", 0.16), Heard(0.32, "wipe", 0.20), Heard(0.54, "wipe", 0.18), Heard(0.72, "cloth", 0.12)],
            CHIN => &[Heard(0.10, "cloth", 0.12), Heard(0.34, "porcelain", 0.12)],
            SUM => &[Heard(0.24, "thud", 0.18), Heard(0.26, "bell", 0.30)],
            KNUCKLES => &[Heard(0.10, "cloth", 0.14), Heard(0.50, "vertebra", 0.26), Heard(0.56, "vertebra", 0.20)],
            RUN => &[Heard(0.04, "print_head", 0.30), Heard(0.34, "print_head", 0.30), Heard(0.64, "print_head", 0.30), Heard(0.80, "ratchet", 0.14)],
            AGAIN => &[Heard(0.08, "creak_brass", 0.20), Heard(0.40, "tock", 0.26), Heard(0.54, "tock", 0.26)],
            PULL => &[Heard(0.30, "ratchet", 0.30), Heard(0.52, "clunk", 0.34), Heard(0.54, "bell", 0.34)],
            SLIP => &[Heard(0.02, "tape", 0.24), Heard(0.24, "page", 0.16), Heard(0.94, "drawer", 0.14)],
            PAT => &[Heard(0.42, "cloth", 0.16), Heard(0.58, "cloth", 0.16)],
            FEED => &[Heard(0.20, "ratchet", 0.26), Heard(0.60, "page", 0.14)],
            TYPE => &[Heard(0.02, "print_head", 0.28), Heard(0.24, "print_head", 0.28), Heard(0.48, "print_head", 0.28), Heard(0.85, "bell", 0.18), Heard(0.88, "ratchet", 0.26)],
            READ => &[Heard(0.20, "page", 0.28), Heard(0.44, "silk", 0.12)],
            SIGN => &[Heard(0.30, "page", 0.16), Heard(0.54, "scribble", 0.26)],
            SEAL => &[Heard(0.52, "stamp", 0.40)],
            SEND => &[Heard(0.10, "page", 0.22), Heard(0.70, "page", 0.14), Heard(0.98, "drawer", 0.20)],
            _ => &[],
        }
    }

    pub(super) const RIG: Rig = Rig {
        kind: p::HEAD_CRADLE,
        draw: frame,
        calls: "the clerk",
        says: "It keeps the books of the house. The arms belong to the desk.",
        ways: &[
            Way { calls: "read out the books", says: "Entry by entry, with a finger under it. When it says something that is not there, the lamp goes up.", plan: reads },
            Way { calls: "reckon", says: "It is done until it comes out the same twice.", plan: reckons },
            Way { calls: "take a letter", says: "One says it, and it is written. It is signed as well.", plan: writes },
        ],
        pose,
        hold,
        fx,
        feels,
        heard,
        hum: Some(("reel", 0.07)),
        places: 1,
        ports: &[],
        solid: &[[-21.0, 0.0, -12.0, 21.0, 24.0, 13.0], [-18.0, 24.0, 4.0, 18.0, 60.0, 15.0]],
    };
}

// ======================================================================================== and the rest

/// The heap. It is not a machine, and nobody runs it. It goes by its own weight.
pub mod heap {
    use super::*;

    // ---- the beats: one looks more closely
    const SLIP: u8 = 1;
    const PART: u8 = 2;
    const DEEP: u8 = 3;
    const ROUND: u8 = 4;
    const SHUT: u8 = 5;
    // ---- one puts a hand in
    const STIR: u8 = 6;
    const OFFER: u8 = 7;
    const LIES: u8 = 8;
    const BACK: u8 = 9;

    // ---- the joints
    const HEAD: u8 = 1;
    const JAW: u8 = 21;
    /// those that lie among them who are somebody
    const PLACE: u8 = 41;
    /// the three on the inside
    const INNER: u8 = 44;
    const PLAIT: u8 = 47;
    const CLOTH: u8 = 48;
    /// what the three on the inside have over their eyes
    const LIDS: u8 = 49;

    /// Where whoever is still on lies among them (`berths::seat_at`): on a cheek, on the other, and as it was meant to be.
    const PLACES: [([f32; 3], [f32; 3]); 3] = [([-13.0, 12.6, -20.0], [0.0, 8.0, 78.0]), ([19.4, 13.4, -14.6], [0.0, -24.0, -84.0]), ([2.0, 21.0, -7.0], [-14.0, 12.0, 6.0])];
    /// The middle of what nobody sees until it gives way; and from there to whoever bends down to it.
    const GAP: Vec3 = Vec3::new(1.6, 8.6, -7.0);
    const OUT: Vec3 = Vec3::new(0.0, 0.552, -0.834);
    /// How far over the three lie that look in at that, radians.
    const INWARD: [f32; 3] = [0.10, 2.15, -2.10];
    /// Where they are, and how they lie.
    fn inner(i: usize) -> (Vec3, Quat) {
        let (sin, cos) = [94.0f32, 212.0, 330.0][i].to_radians().sin_cos();
        (GAP + (Vec3::X * cos + OUT.cross(Vec3::NEG_X) * sin) * 4.9, both(Vec3::NEG_Z, Vec3::Y, OUT, Vec3::Y) * Quat::from_rotation_z(INWARD[i]))
    }
    /// Where the one is put that it would rather part with.
    const GIVEN: Vec3 = Vec3::new(4.6, 18.8, -24.0);

    /// One that nobody is in: where its middle is; which way it looks, round from the front to its left hand side, and up; how far over it lies; what sort it is; and how large.
    struct Dead {
        at: [f32; 3],
        looks: [f32; 2],
        over: f32,
        sort: u8,
        big: f32,
    }
    #[allow(clippy::too_many_arguments)]
    const fn dead(x: f32, y: f32, z: f32, round: f32, up: f32, over: f32, sort: u8, big: f32) -> Dead {
        Dead { at: [x, y, z], looks: [round, up], over, sort, big }
    }
    /// Round the foot of it, round the shoulder, and two that hold up whoever is on top.
    const DEAD: [Dead; 17] = [
        dead(-25.4, 6.0, -9.6, -52.0, 12.0, 70.0, 0, 1.0), dead(-8.8, 6.2, -20.4, -16.0, 14.0, -24.0, 1, 0.96), dead(3.6, 5.8, -20.8, 8.0, 56.0, -16.0, 0, 1.0), dead(16.2, 6.0, -19.2, 24.0, 10.0, -98.0, 2, 1.0), dead(25.6, 6.2, 0.2, 74.0, 12.0, 62.0, 3, 1.02),
        dead(20.4, 6.0, 12.6, 122.0, 15.0, -40.0, 1, 0.98), dead(4.6, 6.0, 19.4, 163.0, 12.0, 100.0, 0, 1.0), dead(-11.6, 6.2, 18.4, 200.0, 16.0, 22.0, 2, 1.0), dead(-24.6, 6.0, 5.8, 262.0, 10.0, -74.0, 1, 1.0),
        dead(-6.6, 14.8, -13.6, -14.0, 18.0, 34.0, 0, 1.0), dead(11.0, 15.0, -13.2, 16.0, 8.0, -58.0, 1, 1.0), dead(17.6, 15.4, 2.4, 72.0, 24.0, 82.0, 0, 0.98), dead(5.4, 16.4, 10.6, 168.0, 18.0, 178.0, 1, 1.0), dead(-9.8, 16.2, 6.8, 222.0, 16.0, 52.0, 3, 0.96), dead(-17.2, 15.2, -5.8, -58.0, 24.0, -72.0, 2, 1.0),
        dead(-6.4, 22.6, 0.6, -34.0, 34.0, 26.0, 1, 1.0), dead(10.4, 22.0, 0.8, 44.0, 30.0, -118.0, 0, 1.0),
    ];
    /// The two that lie over the hole. One of them is what one gets, if one takes from it.
    const LID: [usize; 2] = [9, 10];
    /// And those that go first, when something slides.
    const FIRST: [usize; 4] = [14, 10, 3, 9];
    /// Where each of them goes when it gives way.
    fn parts(i: usize) -> Vec3 {
        Vec3::from(match i { 0 => [-2.0, 0.0, 1.0], 1 => [-8.0, 0.0, -1.6], 2 => [6.6, 0.0, -2.2], 3 => [5.6, 0.0, 0.4], 4 => [2.4, 0.0, 1.2], 9 => [-5.6, 4.0, 3.2], 10 => [5.2, 4.4, 3.0], 11 => [2.6, 1.0, 2.0], 14 => [-4.6, 1.4, 3.0], 15 => [-2.6, 1.4, 1.4], 16 => [2.6, 1.4, 1.0], _ => [0.0; 3] })
    }
    fn way(d: &Dead) -> Quat {
        turned(d.looks[1], -d.looks[0], 0.0) * Quat::from_rotation_z(d.over.to_radians())
    }
    /// (it lies on the ground and not in it, whichever way round it lies)
    fn lies(i: usize) -> Vec3 {
        let (d, q) = (&DEAD[i], way(&DEAD[i]));
        let low = ((q * Vec3::X).y.abs() * 5.0 + (q * Vec3::Y).y.abs() * 5.8 + (q * Vec3::Z).y.abs() * 5.0) * d.big;
        Vec3::new(d.at[0], if d.at[1] < 10.0 { low } else { d.at[1] }, d.at[2])
    }

    pub fn frame(m: &mut M, s: &Look, f: f32) {
        let k = Skin::of(s);
        // ---- what it lies on: others, that have been there for so long that they have grown together
        bed(m, s);
        for i in 0..DEAD.len() {
            let (o, d) = (lies(i), &DEAD[i]);
            m.joint(HEAD + i as u8, o.into(), |m| husk(m, s, &k, i as i64, o, way(d), d.big, d.sort, JAW + i as u8));
        }
        // ---- there is somebody in these; or there is a hole
        for (i, (at, _)) in PLACES.into_iter().enumerate() {
            m.joint(PLACE + i as u8, at, |_| {});
        }
        // ---- a plait, that has come down from up there. And somebody has laid a handkerchief over the face of one of them
        let o = lies(15) + Vec3::new(-4.0, -1.0, -3.6);
        m.joint(PLAIT, o.into(), |m| {
            let c = hx([0xA86A34, 0x6A3A26, 0xB89A68, 0x3A3634][(s.h(50) * 4.0) as usize % 4]);
            pipe(m, &[o.into(), (o + Vec3::new(-2.2, -2.4, -3.4)).into(), (o + Vec3::new(-2.6, -7.6, -6.4)).into(), (o + Vec3::new(-1.8, -13.0, -8.6)).into(), (o + Vec3::new(-2.4, -16.6, -9.6)).into()], &[1.6, 1.3, 1.5, 1.2, 0.3], 3, "hair", c);
        });
        let (o, q) = (lies(2), way(&DEAD[2]));
        m.joint(CLOTH, (o + q * Vec3::new(0.0, 0.0, -4.0)).into(), |m| {
            // over the brow and the nose, and in where the eyes are; and down at the sides
            let at = |u: f32, v: f32| {
                let (n, r) = ((u * 4.0).round() as usize, (v * 4.0).round() as usize);
                let edge = [2.2f32, 1.4, 2.6, 2.0, 0.4][r] + if n % 4 == 0 { 0.3 * r as f32 } else { 0.0 };
                let z = match n { 0 | 4 => -5.2 + edge, 2 => [-5.6, -6.7, -6.6, -6.5, -4.4][r], _ => [-5.3, -6.1, -5.75, -6.3, -4.2][r] };
                o + q * Vec3::new([6.5, 3.2, 0.0, -3.2, -6.2][n], [-6.2, -2.4, 1.0, 3.6, 6.7][r] - if n == 0 { 0.6 } else { 0.0 }, z)
            };
            sheet(m, [4, 4], [12.0, 12.0], "cloth", hx(0xE8E4DC), at);
        });
        let _ = f;
    }

    /// A mound of faces, and in the front of it a hole.
    fn bed(m: &mut M, s: &Look) {
        let c = if s.culture == 3 { hx(0x4E4A52) } else { hx(0x6A5444) };
        // so many of fourteen from the middle of the front of it, to the right of whoever stands there, and so high of three
        let mound = |i: f32, j: f32| {
            let (sin, cos) = (i / 14.0 * TAU).sin_cos();
            let (a, b, y) = [(28.0, 24.0, 0.0), (25.0, 21.0, 6.4), (16.0, 13.6, 13.6), (5.0, 4.6, 19.0)][j.round() as usize];
            Vec3::new(-sin * a, y, -cos * b)
        };
        sheet(m, [12, 3], [130.0, 40.0], "hair", c, |u, v| mound(1.0 + 12.0 * u, 3.0 * v));
        // ---- it goes down there: from the edge of that inwards, round by the left. It is all hair, and it is quite dry
        sheet(m, [10, 3], [96.0, 34.0], "hair", c.scale(0.55), |u, v| {
            let (k, r) = ((u * 10.0).round() as usize % 10, (v * 3.0).round() as usize);
            if r == 0 {
                let (i, j) = [(0.0, 3.0), (-1.0, 3.0), (-1.0, 2.0), (-1.0, 1.0), (-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (1.0, 2.0), (1.0, 3.0)][k];
                return mound(i, j);
            }
            let (sin, cos) = (k as f32 / 10.0 * TAU).sin_cos();
            let (d, a, b) = [(3.0, 11.0, 9.6), (-3.0, 8.6, 7.6), (-7.0, 4.0, 3.0)][r - 1];
            GAP + OUT * d + Vec3::X * sin * a + OUT.cross(Vec3::NEG_X) * cos * b
        });
        let end = |x: f32, y: f32| GAP - OUT * 6.6 + Vec3::X * x + OUT.cross(Vec3::NEG_X) * y;
        m.faces(end(0.0, 0.0), Vec3::new(4.4, 3.4, 0.4), Quat::IDENTITY, "cast_black", hx(0x181416), [([end(4.4, 3.4), end(4.4, -3.4), end(-4.4, -3.4), end(-4.4, 3.4)], 0.0)]);
        // ---- and down there are three more. They are quite clean
        for i in 0..3 {
            let (o, q) = inner(i);
            let p = |x: f32, y: f32, z: f32| o + q * Vec3::new(x, y, z);
            let (t, c) = ("ceramic", hx(0xD8CEC0).scale(0.94 + 0.03 * i as f32));
            sheet(m, [3, 3], [11.0, 11.0], t, c, |u, v| {
                let (n, r) = ((u * 3.0).round() as usize, (v * 3.0).round() as usize);
                p([4.0, 2.2, -2.2, -4.0][n] * [0.86, 1.04, 1.0, 0.78][r], [-1.9, 0.0, 2.7, 4.9][r], [-0.8, -3.4, -3.4, -0.8][n] + if n % 3 == 0 { 0.0 } else { [0.2, -0.1, -0.4, 0.9][r] })
            });
            hollows(m, &p, -3.92, 0.95, 1.2, 0.95);
            nose(m, &p, -3.6, t, c);
            m.faces(p(0.0, -3.2, -2.6), Vec3::new(2.0, 1.8, 0.3), Quat::IDENTITY, "cast_black", hx(0x181416), [([p(2.4, -1.6, -3.0), p(1.6, -5.4, -2.0), p(-1.6, -5.4, -2.0), p(-2.4, -1.6, -3.0)], 0.0)]);
            m.joint(LIDS + i as u8, p(0.0, 1.0, -2.3).into(), |m| {
                for q in LR {
                    let x = q * 1.7;
                    sheet(m, [1, 2], [2.8, 2.4], t, c.scale(0.90), |u, v| p(x + (1.0 - 2.0 * u) * 1.42, 2.1 - 2.1 * v, [-3.7, -4.24, -4.02][(v * 2.0).round() as usize]));
                    m.faces(p(x, 0.0, -4.1), Vec3::new(1.4, 0.3, 0.3), Quat::IDENTITY, "hair", hx(0x3A2C24), [([p(x + 1.42, 0.0, -4.0), p(x + 1.62, -0.5, -4.3), p(x - 1.62, -0.5, -4.3), p(x - 1.42, 0.0, -4.0)], 0.0)]);
                }
            });
            m.joint(INNER + i as u8, p(0.0, -1.4, 1.0).into(), |m| {
                sheet(m, [3, 1], [8.0, 3.4], t, c.scale(0.95), |u, v| {
                    let n = (u * 3.0).round() as usize;
                    p([3.4, 1.8, -1.8, -3.4][n] * (0.78 + 0.22 * v), -4.6 + 2.8 * v, [-0.6, -3.2, -3.2, -0.6][n] - 0.3 * v)
                });
            });
        }
    }
    /// Two hollows: so far out, so far from the middle, so wide and so high.
    fn hollows(m: &mut M, p: &impl Fn(f32, f32, f32) -> Vec3, z: f32, x: f32, w: f32, h: f32) {
        for q in LR {
            let x = q * (x + 0.75);
            let at = |a: f32, b: f32| p(x + a * w, 1.0 + b * h, z);
            m.faces(p(x, 1.0, z), Vec3::new(w, h, 0.3), Quat::IDENTITY, "cast_black", hx(0x1C181C), [([at(1.0, 0.0), at(0.52, -1.0), at(-0.52, -1.0), at(-1.0, 0.0)], 0.0), ([at(0.52, 1.0), at(1.0, 0.0), at(-1.0, 0.0), at(-0.52, 1.0)], 0.0)]);
        }
    }
    /// And what is in them still: something dull and round, that has come to rest looking there. Over one or another a lid has come down half way.
    #[allow(clippy::too_many_arguments)]
    fn eyes(m: &mut M, p: &impl Fn(f32, f32, f32) -> Vec3, z: f32, x: f32, big: f32, look: [f32; 2], c: Rgb, lid: Option<(&str, Rgb, f32)>) {
        for q in LR {
            let x = q * (x + 0.75);
            let (a, b) = (x + look[0], 1.0 + look[1]);
            m.faces(p(a, b, z), Vec3::new(big, big, 0.3), Quat::IDENTITY, "milk", c, [([p(a + big, b + big, z), p(a + big, b - big, z), p(a - big, b - big, z), p(a - big, b + big, z)], 0.0)]);
            if let Some((t, c, h)) = lid {
                let (w, top) = (big * 2.3, 1.0 + big * 2.2);
                m.faces(p(x, top, z), Vec3::new(w, big, 0.3), Quat::IDENTITY, t, c, [([p(x + w * 0.8, top, z - 0.06), p(x + w, top - h, z - 0.14), p(x - w, top - h, z - 0.14), p(x - w * 0.8, top, z - 0.06)], 0.0)]);
            }
        }
    }
    fn nose(m: &mut M, p: &impl Fn(f32, f32, f32) -> Vec3, z: f32, t: &str, c: Rgb) {
        let (top, tip) = (p(0.0, 1.8, z), p(0.0, -0.8, z - 1.1));
        m.faces(p(0.0, 0.2, z), Vec3::new(0.8, 1.4, 0.6), Quat::IDENTITY, t, c.scale(1.06), [([top, p(0.9, -1.0, z), tip, top], 0.0), ([top, tip, p(-0.9, -1.0, z), top], 0.0)]);
    }

    /// Somebody's head, or what somebody's head was in. It has a jaw, and that is loose. (0 a doll of porcelain, 1 a shell that was meant to be taken for skin, 2 one with a slit to see by, 3 one for heavy
    /// work: how many there are of each on a heap is how many of them there are.)
    #[allow(clippy::too_many_arguments)]
    fn husk(m: &mut M, s: &Look, k: &Skin, i: i64, o: Vec3, q: Quat, big: f32, sort: u8, jaw: u8) {
        let h = |n: i64| s.h(7300 + i * 16 + n);
        let one = |n: i64, v: &[u32]| hx(v[(h(n) * v.len() as f32) as usize % v.len()]);
        let p = |x: f32, y: f32, z: f32| o + q * (Vec3::new(x, y, z) * big);
        // (all of it has been outside, or under something, for some time)
        let (t, c) = match sort { 0 => (if h(7) < 0.4 { "crackle" } else { "ceramic" }, one(1, &[0xC8C2BC, 0xBEB6B0, 0xB0988A, 0xC6BCAC])), 1 => ("plastic", one(1, &[0xA88C80, 0x988A86, 0x6E564C, 0xA49A94, 0x8C8E88])), 2 => ("plastic", one(1, &[0x8A9496, 0x9A8C5E, 0x5E6C74, 0xA09C94])), _ => ("rust_plate", one(1, &[0xC8A888, 0xA8A8A0])) };
        let hair = one(2, &[0x8A4A24, 0xA08438, 0x4A2A1E, 0x26242A, 0x8A8A90, 0x5E4A6A, 0xA89A78]);
        let wig = sort < 2 && h(3) > 0.18;
        let broad = if sort == 3 { 1.10 } else { 1.0 };
        // ---- the face, three broad: the lip, the cheeks, a brow, and where the hair begins
        sheet(m, [3, 3], [11.0, 9.4], t, c, |u, v| {
            let (n, r) = ((u * 3.0).round() as usize, (v * 3.0).round() as usize);
            let x = [4.9, 2.9, -2.9, -4.9][n] * [0.84, 1.02, 1.0, 0.90][r] * broad;
            p(x, [-2.6, -0.5, 2.9, 5.2][r], [-2.4, -5.1, -5.1, -2.4][n] + if n % 3 == 0 { 0.0 } else { [0.2, -0.1, -0.5, 0.7][r] })
        });
        // ---- and what is behind that, and over it
        let (st, sc, w) = if wig { ("hair", hair, 1.07) } else { (t, c.scale(0.90), 1.0) };
        sheet(m, [4, 2], [26.0, 11.0], st, sc, |u, v| {
            let (n, r) = ((u * 4.0).round() as usize, (v * 2.0).round() as usize);
            let (x, z) = [(-4.9, -2.4), (-5.3, 1.6), (0.0, 5.6), (5.3, 1.6), (4.9, -2.4)][n];
            let l = [0.88, 1.0, 0.86][r] * w * broad;
            p(x * l, [if wig { -4.8 } else { -3.6 }, 1.2, 5.2][r], z * if z > 0.0 { l } else { 1.0 })
        });
        let top = p(0.0, 6.9 * if wig { 1.04 } else { 1.0 }, 0.6);
        let round = [p(2.6 * broad, 5.2, -4.4), p(-2.6 * broad, 5.2, -4.4), p(-4.5 * w * broad, 5.2, 0.2), p(0.0, 5.2, 4.9 * w), p(4.5 * w * broad, 5.2, 0.2)];
        m.faces(p(0.0, 5.9, 0.0), Vec3::new(4.0, 1.0, 4.0) * big, q, st, sc.scale(1.06), [([top, round[0], round[1], top], 0.0), ([top, round[1], round[2], round[3]], 0.0), ([top, round[3], round[4], round[0]], 0.0)]);
        // ---- what it saw by
        let look = [(h(14) - 0.5) * 1.1, (h(15) - 0.35) * 0.9];
        let iris = one(13, &[0x5E6E78, 0x5A6654, 0x6A5444, 0x70707A, 0x8A8478]);
        match sort {
            // (somebody has seen to it that this one does not have to look)
            _ if i == 2 => {}
            0 => { hollows(m, &p, -5.62, 1.55, 2.0, 1.95); eyes(m, &p, -5.70, 1.55, 0.95, look, iris, (h(9) < 0.4).then_some((t, c.scale(0.92), 2.3))) }
            1 => { hollows(m, &p, -5.62, 1.35, 1.45, 0.95); eyes(m, &p, -5.70, 1.35, 0.52, look.map(|v| v * 0.6), iris, (h(9) < 0.5).then_some((t, c.scale(0.92), 1.1))) }
            2 => m.faces(p(0.0, 1.2, -5.5), Vec3::new(4.0, 1.0, 0.3) * big, q, "cast_black", hx(0x1C181C), [([p(4.3, 2.2, -5.0), p(4.3, 0.2, -5.0), p(0.0, 0.0, -5.75), p(0.0, 2.4, -5.85)], 0.0), ([p(0.0, 2.4, -5.85), p(0.0, 0.0, -5.75), p(-4.3, 0.2, -5.0), p(-4.3, 2.2, -5.0)], 0.0)]),
            _ => { hollows(m, &p, -5.62, 1.7, 1.2, 1.2); m.faces(p(0.0, 3.4, -5.9), Vec3::new(4.6, 0.8, 0.6) * big, q, "steel_dark", W, [([p(4.9, 4.3, -5.0), p(5.0, 2.6, -6.3), p(-5.0, 2.6, -6.3), p(-4.9, 4.3, -5.0)], 0.0)]) }
        }
        if sort < 2 { nose(m, &p, -5.3, t, c) }
        // (half of the face of one or another has come away, and there is something under it that was not meant to be seen)
        if h(4) < 0.26 && sort < 3 && i != 2 {
            let edge = [p(3.0, 3.7, -5.72), p(3.0, -2.0, -5.3)];
            m.faces(p(2.4, 0.6, -5.0), Vec3::new(2.0, 2.4, 1.0) * big, q, "greeble_dark", W, [([edge[0], edge[1], p(0.8, -1.3, -5.3), p(1.4, 3.3, -5.75)], 0.0), ([p(4.6, 3.1, -3.3), p(4.4, -1.6, -3.2), edge[1], edge[0]], 0.0)]);
            m.faces(p(2.1, 1.0, -6.0), Vec3::new(0.9, 0.9, 0.3) * big, q, "milk", hx(0xA8A098), [([p(2.9, 1.9, -5.95), p(3.0, 0.1, -5.9), p(1.3, 0.2, -5.9), p(1.4, 1.8, -5.95)], 0.0)]);
        }
        if wig && i != 2 {
            // a fringe, and what hangs down of it, whichever way down is
            let cut = 3.0 + 1.6 * h(5);
            m.faces(p(0.0, 4.0, -5.4), Vec3::new(5.0, 1.6, 1.0) * big, q, "hair", hair.scale(1.08), [([p(5.0, 5.5, -3.4), p(5.3, cut - 0.8, -3.4), p(0.2, cut, -6.3), p(0.0, 5.6, -5.0)], 0.0), ([p(0.0, 5.6, -5.0), p(0.2, cut, -6.3), p(-5.3, cut + 0.3, -3.4), p(-5.0, 5.5, -3.4)], 0.0)]);
            let (from, side) = (p(0.0, -3.0, 3.6), q * Vec3::X);
            let flat = Vec3::new(side.x, 0.0, side.z).normalize_or(Vec3::X) * 3.4;
            let out = Vec3::new(from.x, 0.0, from.z).normalize_or(Vec3::NEG_Z);
            let l = (3.0 + 6.0 * h(6)).min(from.y - 0.4).max(0.5);
            m.film([(from + flat).into(), (from + flat * 0.7 + out * 1.6 - Vec3::Y * l).into(), (from - flat * 0.8 + out * 1.8 - Vec3::Y * l * 0.86).into(), (from - flat).into()], "hair", hair.scale(0.92));
        }
        // ---- the neck: a ring, and what it was plugged in by
        pipe(m, &[p(0.0, -3.6, 1.0).into(), p(0.0, -6.2, 1.4).into()], &[2.3 * big, 1.9 * big], 4, k.joint, W);
        let (a, b) = (p(0.7, -5.6, 0.9), p(0.8 + (h(8) - 0.5) * 4.0, -8.6 - 2.4 * h(10), 1.2 + (h(12) - 0.5) * 4.0));
        pipe(m, &[a.into(), Vec3::new(b.x.clamp(-30.0, 30.0), b.y.max(0.4), b.z.clamp(-27.4, 26.0)).into()], &[0.5, 0.2], 3, if h(11) < 0.5 { "cable_red" } else { "copper" }, W);
        // ---- what teeth there are; and the jaw
        m.faces(p(0.0, -3.4, -4.4), Vec3::new(2.6, 0.8, 0.3) * big, q, "keys", hx(0xE0D8C8), [([p(2.6, -2.6, -4.7), p(2.4, -3.9, -4.5), p(-2.4, -3.9, -4.5), p(-2.6, -2.6, -4.7)], 0.0)]);
        m.joint(jaw, p(0.0, -2.2, 1.4).into(), |m| {
            sheet(m, [3, 1], [10.0, 3.6], t, c.scale(0.95), |u, v| {
                let n = (u * 3.0).round() as usize;
                p([4.4, 2.4, -2.4, -4.4][n] * (0.80 + 0.18 * v) * broad, -5.9 + 3.3 * v, [-1.4, -4.6, -4.6, -1.4][n] - 0.4 * v)
            });
            m.faces(p(0.0, -4.6, -2.0), Vec3::new(3.4, 1.0, 2.6) * big, q, "cast_black", hx(0x302828), [([p(3.4, -4.2, -1.4), p(1.9, -4.2, -4.3), p(-1.9, -4.2, -4.3), p(-3.4, -4.2, -1.4)], 0.0)]);
        });
    }

    // ------------------------------------------------------------------------------------ how it lies

    /// What slides comes all at once, and what goes back does so for so long that nobody sees it: 0 .. 1, once in so many seconds.
    fn slides(t: f32, every: f32, late: f32) -> f32 {
        let k = (t / every + late).rem_euclid(1.0);
        let on = (1.3 / every).min(0.2);
        if k < on { thud(k / on).min(1.04) } else { 1.0 - ease((k - on) / (1.0 - on)) }
    }
    /// How far it has given way: 0 .. 1.
    fn open(c: &Cue) -> f32 {
        match c.beat.what { PART => c.from(0.10, 0.92), DEEP | ROUND => 1.0, SHUT => 1.0 - thud(c.from(0.14, 0.62)).min(1.0), _ => 0.0 }
    }
    /// And how far they have turned round, all of them, while one was looking at something else.
    fn round(c: &Cue) -> f32 {
        match c.beat.what { DEEP => c.from(0.25, 1.0), ROUND => 1.0, SHUT => 1.0 - c.from(0.0, 0.34), _ => 0.0 }
    }
    /// Which one it is that is offered.
    fn chosen(c: &Cue) -> usize {
        LID[(c.beat.arg & 1) as usize]
    }
    /// How far that has come.
    fn offered(c: &Cue) -> f32 {
        match c.beat.what { OFFER => c.from(0.08, 0.92), LIES => 1.0, BACK => 1.0 - c.from(0.10, 0.80), _ => 0.0 }
    }
    /// Whoever speaks in there: how loudly.
    fn loud(c: &Cue) -> f32 {
        c.seats[..3].iter().map(|s| s.voice).fold(c.voice, f32::max).clamp(0.0, 1.0)
    }

    /// Where one of the dead has got to: moved so far, and turned like that, in the space of the heap.
    fn moved(c: &Cue, i: usize) -> (Vec3, Quat) {
        let (o, q0) = (lies(i), way(&DEAD[i]));
        let n = i as f32;
        let out = Vec3::new(o.x, 0.0, o.z).normalize_or(Vec3::NEG_Z);
        let roll = Vec3::Y.cross(out).normalize_or(Vec3::X);
        // (those at the foot of it stay on the ground)
        let high = ((o.y - 8.0) / 6.0).clamp(0.0, 1.0);
        // ---- by itself: now one of them, and now another; and all of them give a little when somebody speaks
        let every = 58.0 + 9.7 * (i % 7) as f32;
        let s = slides(c.t, every, n * 0.377);
        let way1 = if i % 3 == 0 { -1.0 } else { 1.0 };
        let v = loud(c);
        let mut by = out * (0.7 * s) * (0.4 + 0.6 * high) + Vec3::NEG_Y * 0.5 * s * high + out * 0.45 * v * (0.5 + 0.5 * (c.now * 2.3 + n).sin()) + Vec3::Y * 0.10 * c.sway(0.09, 0.0) * high;
        let mut turn = Quat::from_axis_angle(roll, (5.0 * s * way1 + 1.2 * v * (c.now * 3.1 + n * 1.7).sin()).to_radians()) * Quat::from_rotation_y((3.0 * s * way1).to_radians());
        // ---- one of them, never the same, turns its face to whoever has come. It is only the weight
        if let Some(e) = c.eye {
            let turns = |t: f32| { let (w, k) = ((t / 23.0).floor(), (t / 23.0).fract()); (hash01(w.max(0.0) as u64, &[0x4EA]) * 18.0, ease((k / 0.42).min(1.0)) * (1.0 - ease(((k - 0.90) / 0.10).clamp(0.0, 1.0)))) };
            let (which, k) = turns(c.t);
            let near = 1.0 - ease((((e - Vec3::new(0.0, 14.0, -10.0)).length() - 90.0) / 50.0).clamp(0.0, 1.0));
            let k = (if which as usize == i { 0.62 * k } else { 0.0 }).max(0.86 * round(c)) * near.max(round(c));
            if k > 0.0 {
                let to = Quat::from_rotation_arc((q0 * Vec3::NEG_Z).normalize(), (e - o).normalize_or(Vec3::NEG_Z));
                turn = Quat::IDENTITY.slerp(to, k) * turn;
            }
        }
        // ---- it holds on to whoever is afraid
        for (n, (at, e)) in PLACES.iter().enumerate() {
            let who = c.seats[n];
            let mid = Vec3::from(*at) + turned(e[0], e[1], e[2]) * Vec3::Y * 6.0;
            let d = mid - o;
            if who.here && d.length() < 17.0 { by += d.normalize_or(Vec3::Y) * 1.0 * who.fear.clamp(0.0, 1.0) * high.max(0.3) }
        }
        // ---- it gives way: they roll to one side and to the other
        let g = open(c);
        if g > 0.0 {
            let d = parts(i);
            by += d * g + Vec3::Y * 1.2 * high * hump(g);
            turn = Quat::from_axis_angle(Vec3::NEG_Z, (d.x * 5.4 * g).to_radians()) * turn;
        }
        // ---- before that one from up there comes down a little, and the others after it
        if c.is(SLIP) {
            let first = FIRST[(c.beat.arg & 3) as usize];
            let far = (lies(first) - o).length();
            let at = 0.06 + 0.012 * far;
            let much = (1.0 - far / 26.0).max(0.0) * c.from(at, at + 0.16) * (1.0 - c.from(0.62, 1.0));
            by += (out * 2.0 + Vec3::NEG_Y * 1.2 * high) * much;
            turn = Quat::from_axis_angle(roll, (-17.0 * much * way1).to_radians()) * turn;
        }
        if c.is(STIR) || c.is(SHUT) {
            let k = if c.is(STIR) { hump(c.k) } else { hump(((c.k - 0.5) / 0.5).clamp(0.0, 1.0)) };
            by += out * 0.9 * k * (0.5 + 0.5 * (c.since() * 17.0 + n * 2.1).sin());
            turn = Quat::from_axis_angle(roll, (3.4 * k * (c.since() * 21.0 + n * 1.3).sin()).to_radians()) * turn;
        }
        // ---- one of them is worked up through the others, over the edge of it, until it lies before one's hand
        let k = offered(c);
        if k > 0.0 {
            if i == chosen(c) {
                let to = GIVEN - o;
                by = by.lerp(to, k) + Vec3::Y * 2.4 * hump(k);
                let e = c.eye.unwrap_or(Vec3::new(10.0, 50.0, -90.0));
                // (it rolls as far as it goes; and then it looks up)
                let up = both(Vec3::NEG_Z, Vec3::Y, (e - GIVEN).normalize_or(Vec3::NEG_Z), Vec3::Y) * q0.inverse();
                turn = (Quat::IDENTITY.slerp(up, k) * Quat::from_axis_angle(Vec3::X, -1.1 * hump(k))).normalize() * Quat::IDENTITY.slerp(turn, 1.0 - k);
            } else if o.z < 0.0 {
                // the others make room, and lean in where it was
                let d = Vec3::new(o.x - GIVEN.x, 0.0, o.z - GIVEN.z);
                let low = (1.0 - d.length() / 22.0).max(0.0) * if o.y < 9.0 { 1.0 } else { 0.4 };
                by += Vec3::new(d.x, 0.0, 0.0).normalize_or(Vec3::X) * 2.2 * low * k;
            }
        }
        (by, turn)
    }
    /// How far a jaw hangs, 0..1.
    fn gapes(c: &Cue, i: usize) -> f32 {
        let n = i as f32;
        let k = (c.t / (31.0 + 4.3 * (i % 5) as f32) + n * 0.291).fract();
        // slowly, under the weight; and shut again at once
        let own = 0.62 * ease((k / 0.7).min(1.0)) * (1.0 - thud(((k - 0.93) / 0.03).clamp(0.0, 1.0)).min(1.0)) * if i % 4 == 1 { 1.0 } else { 0.35 };
        // whatever somebody says in there, they say it too
        let said = loud(c) * (0.30 + 0.30 * (c.now * 8.7 + n * 0.8).sin()).max(0.0);
        let fell = match c.beat.what { DEEP => 0.5 * c.from(0.3, 0.9), ROUND => 0.5 * (1.0 - c.from(0.2, 0.7)), LIES if i == chosen(c) => 0.9 * c.over(0.2, 0.55, 0.78, 0.86), SLIP | SHUT => 0.4 * hump(((c.k - 0.2 - 0.02 * n) / 0.3).clamp(0.0, 1.0)), _ => 0.0 };
        own.max(said).max(fell)
    }

    fn pose(c: &Cue, j: &mut Joints) {
        for i in 0..DEAD.len() {
            let (by, turn) = moved(c, i);
            j.slide(HEAD + i as u8, by).face(HEAD + i as u8, turn, 1.0);
            j.turn(JAW + i as u8, way(&DEAD[i]) * Vec3::X, -23.0 * gapes(c, i));
        }
        let g = open(c);
        for (i, (_, e)) in PLACES.into_iter().enumerate() {
            let (s, n) = (c.seats[i], i as f32);
            let v = 0.5 * loud(c) * (c.now * 2.1 + n * 2.0).sin() + 0.6 * s.voice.min(1.0) * (c.now * 3.7).sin();
            let shake = s.fear.clamp(0.0, 1.0).powi(2) * s.awake * (c.now * 37.0 + n).sin() * 0.5;
            // (they are moved along with the others, and there is nothing they can do about it)
            let d = Vec3::from([[-3.0, 4.8, 1.0], [2.8, 1.8, 0.6], [0.0, 1.8, 1.2]][i]);
            let up = turned(e[0], e[1], e[2]) * Vec3::Y;
            let by = d * g + Vec3::Y * (0.12 * c.sway(0.09, 0.1 * n) + 0.12 * v) + Vec3::NEG_Y * 0.4 * hump(offered(c));
            j.slide(PLACE + i as u8, by);
            j.turn(PLACE + i as u8, up, 1.4 * c.sway(0.03, 0.3 * n) + 1.3 * v + shake);
            j.turn(PLACE + i as u8, Vec3::Z, -2.4 * d.x * g + 0.8 * c.sway(0.021, 0.5 * n));
        }
        // ---- the three on the inside: they say it together, and it is not to be heard. They are asleep. And then they are not
        let wake = match c.beat.what { ROUND => thud(c.from(0.30, 0.42)).min(1.08), SHUT => 1.0 - c.from(0.40, 0.60), _ => 0.0 };
        let word = match c.beat.what { DEEP => [0.34f32, 0.55, 0.78].into_iter().map(|t| hump((c.k - t) / 0.17 + 0.5)).fold(0.0, f32::max).max(0.35 * c.from(0.1, 0.3)), ROUND => 1.0 * c.over(0.0, 0.2, 0.7, 0.9), _ => 0.12 + 0.12 * c.sway(0.06, 0.0) };
        for i in 0..3u8 {
            let x = inner(i as usize).1 * Vec3::X;
            j.turn(INNER + i, x, -34.0 * word);
            j.turn(LIDS + i, x, 62.0 * wake);
        }
        j.turn(PLAIT, Vec3::X, 2.2 * c.sway(0.17, 0.0) + 3.0 * g).turn(PLAIT, Vec3::Z, 2.6 * c.sway(0.11, 0.3) + 4.0 * loud(c) * (c.now * 2.9).sin());
        // ---- it goes up and down a little. There is a draught, where it stands
        let (by, turn) = moved(c, 2);
        let q = way(&DEAD[2]);
        let breath = { let k = (c.t * 0.11).fract(); if k < 0.4 { ease(k / 0.4) } else { 1.0 - ease(((k - 0.4) / 0.45).min(1.0)) } };
        let at = lies(2) + q * Vec3::new(0.0, 0.0, -4.0);
        let to = lies(2) + by + turn * (at - lies(2));
        j.slide(CLOTH, to - at + turn * q * Vec3::NEG_Z * (0.70 * breath + 0.02)).face(CLOTH, turn, 1.0);
    }
    fn hold(_: &Cue, j: &Joints, i: u8) -> Option<Grip> {
        let (at, e) = *PLACES.get(i as usize)?;
        let id = PLACE + i;
        Some(Grip::new(place(j.point(id, at), (Quat::from_mat3a(&j.at(id).matrix3) * turned(e[0], e[1], e[2])).normalize())))
    }

    // ------------------------------------------------------------------------------------ what happens

    fn looks(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let mut v = vec![Beat::of(SLIP, r.below(4) as u8, r.range(1.5, 2.3))];
        if r.chance(0.35) { v.push(Beat::of(SLIP, r.below(4) as u8, r.range(1.3, 1.9))) }
        v.push(Beat::new(PART, r.range(1.8, 2.6)));
        v.push(Beat::of(DEEP, r.below(3) as u8, r.range(3.0, 4.6)));
        v.push(Beat::new(ROUND, r.range(1.6, 2.8)));
        v.push(Beat::of(SHUT, r.below(3) as u8, r.range(1.8, 2.4)));
        v
    }
    fn gives(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let one = r.below(4) as u8;
        let mut v = vec![Beat::new(STIR, r.range(1.0, 1.6))];
        if r.chance(0.4) { v.push(Beat::of(SLIP, r.below(4) as u8, r.range(1.3, 1.9))) }
        v.push(Beat::of(OFFER, one, r.range(2.2, 3.0)));
        v.push(Beat::of(LIES, one, r.range(1.8, 3.0)));
        v.push(Beat::of(BACK, one, r.range(2.0, 2.7)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            SLIP | STIR => Touch::Carried,
            PART | SHUT => Touch::Pressed,
            DEEP | LIES => Touch::Waits,
            ROUND | OFFER => Touch::Looked,
            _ => Touch::Nothing,
        }
    }
    fn fx(c: &Cue, _: &Joints, out: &mut Vec<Fx>) {
        match c.beat.what {
            SLIP if (0.1..0.5).contains(&c.k) => out.push(Fx { what: Stuff::Dust, at: lies(FIRST[(c.beat.arg & 3) as usize]), way: Vec3::new(0.0, 7.0, -12.0), much: 0.45, hue: 0xA89C90 }),
            SHUT if (0.3..0.7).contains(&c.k) => out.push(Fx { what: Stuff::Dust, at: GAP + Vec3::NEG_Z * 14.0, way: Vec3::new(0.0, 9.0, -16.0), much: 0.8, hue: 0xA89C90 }),
            // (a little light falls in; and something comes out that was breathed in a long time ago)
            PART | DEEP | ROUND => {
                out.push(Fx { what: Stuff::Glow, at: GAP + OUT * 11.0, way: Vec3::X * 22.0, much: 0.34 * open(c), hue: 0xE8E0F0 });
                if c.is(DEEP) { out.push(Fx { what: Stuff::Steam, at: GAP + OUT * 5.0, way: OUT * 22.0, much: 0.30 * c.over(0.3, 0.5, 0.7, 0.95), hue: 0xB8B0A8 }) }
            }
            _ => {}
        }
    }
    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            SLIP => &[Heard(0.08, "husks_slide", 0.40), Heard(0.40, "tock", 0.20)],
            PART => &[Heard(0.08, "husks_slide", 0.34), Heard(0.50, "scrape", 0.22), Heard(0.80, "tock", 0.16)],
            DEEP => &[Heard(0.32, "old_breath", 0.36)],
            ROUND => &[Heard(0.32, "eyelid", 0.40)],
            SHUT => &[Heard(0.16, "husks_slide", 0.50), Heard(0.50, "jaws_shut", 0.44)],
            STIR => &[Heard(0.10, "husks_slide", 0.30)],
            OFFER => &[Heard(0.10, "scrape", 0.24), Heard(0.60, "tock", 0.22), Heard(0.88, "porcelain", 0.24)],
            LIES => &[Heard(0.30, "creak_lid", 0.12), Heard(0.80, "tock", 0.22)],
            BACK => &[Heard(0.12, "scrape", 0.24), Heard(0.74, "husks_slide", 0.36)],
            _ => &[],
        }
    }

    pub(super) const RIG: Rig = Rig {
        kind: p::HEAD_HEAP,
        draw: frame,
        calls: "the heap",
        says: "Nobody is in most of them. It is heavy, and it settles; and then one of them looks at one.",
        ways: &[
            Way { calls: "look closely", says: "It gives way a little, if one waits, and one can see into it.", plan: looks },
            Way { calls: "take from it", says: "One puts one's hand out. It is not always the one that one had in mind.", plan: gives },
        ],
        pose,
        hold,
        fx,
        feels,
        heard,
        hum: None,
        places: 3,
        ports: &[],
        solid: &[[-29.0, 0.0, -24.0, 29.0, 20.0, 24.0]],
    };
}

pub static RIGS: [Rig; 3] = [rack::RIG, terminal::RIG, heap::RIG];
