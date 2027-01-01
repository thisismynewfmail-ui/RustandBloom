//! A nest: what cuckoos live in, and keep people in (`life/nest`).
//!
//! From outside there is a wall of tusks with skin between them, a gate, two rows of cages, a round place where something comes down, and a head with its mouth open, as high as a house, that one walks into. All the rest is
//! under that. Nobody dug it: it was eaten out, and lined with whatever came out behind; and where there is metal in it, that was brought along.
//!
//! * `nest/numbers.rs`: where everything is ([`plan`]); `nest/walk.rs`: how one gets about in it;
//! * here: the rock with its rooms, the hall, the bays and the lofts over them; `nest/yard.rs`: what stands over the ground; `nest/under.rs`: the stoke and the combs.
//!
//! Whatever moves in it, and whatever anybody has been made into, is no part of the house: that is drawn by those who draw machines (`bloom_mill/src/nest`), at the places that stand in the plan.

use super::kit::{v, Lump, Rect, Work};
use super::own;
use crate::civ::canvas::KEEP;
use crate::noise::fbm3;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::props::p;
use glam::Vec3;
use numbers::*;

pub mod faults;
pub mod numbers;
pub mod site;
pub mod walk;
mod under;
pub mod yard;
pub use numbers::{plan, Form, Plan, Works};

own! {
    crate::civ::own::great::END, crate::civ::style::HUSK;
    NEST "alien nest" Husk (96, 96) (112, 112) (1, 1) (0, 4) "one:nest", "", "", HUSK_ARCHIVE (60_000, 1) Outer draw;
}

/// Is that a nest?
pub fn is_nest(a: u16) -> bool {
    a == NEST
}

/// What one of its rooms is lined with: down to a hand's reach, over that, the ribs, the floor, and what is let into it.
#[derive(Clone, Copy)]
struct Skin { low: Id, high: Id, rib: Id, floor: Id, seam: Id }
const HALLS: Skin = Skin { low: NEST_TUBES, high: NEST_RIBBED, rib: NEST_SPINE, floor: NEST_KEY, seam: NEST_KEY_LIT };
const BAYS: Skin = Skin { low: NEST_RIBBED, high: NEST_TUBES, rib: NEST_SPINE, floor: NEST_KEY, seam: NEST_SCALE };
const LOFTS: Skin = Skin { low: NEST_HIDE, high: NEST_RESIN, rib: NEST_SPINE, floor: NEST_SCALE, seam: NEST_KEY };
const HEATED: Skin = Skin { low: NEST_STOKE, high: NEST_STOKE, rib: IRON_WEEP, floor: NEST_STOKE, seam: NEST_KEY };

struct Draw<'p, 'w> { k: &'p mut Work<'w>, seed: u32 }
impl Draw<'_, '_> {
    fn h(&self, a: i32, b: i32, c: i32) -> f32 {
        hash01(self.seed as u64 ^ 0xE57, &[a as i64, b as i64, c as i64])
    }
    fn n(&self, x: i32, y: i32, z: i32, k: f32) -> f32 {
        fbm3(self.seed, x as f32 * k, y as f32 * k, z as f32 * k, 2)
    }
    /// What a wall is made of at one place, `h` over the floor and `a` along it.
    fn lining(&self, q: &Skin, x: i32, y: i32, z: i32, h: i32, a: i32) -> Id {
        if a.rem_euclid(5) == 0 { return q.rib }
        let n = self.n(x, y, z, 0.13);
        if n > 0.34 && q.low != NEST_STOKE { return if self.h(x, y, z) < 0.10 { NEST_FACES } else { NEST_RESIN } }
        if h <= 3 { q.low } else if n < -0.36 && q.low != NEST_STOKE { HIDE_BLACK } else { q.high }
    }
    /// A room: the air in it, its floor, and its four walls with ribs that stand out of them half a block and go over into the ceiling.
    fn room(&mut self, r: Rect, f: i32, top: i32, q: &Skin) {
        self.k.hollow(r, f + 1, top);
        for z in r.1..=r.3 { for x in r.0..=r.2 {
            let line = (x - r.0) % 9 == 4 || (z - r.1) % 9 == 4;
            let old = self.n(x, f, z, 0.17) > 0.40;
            self.k.put(x, f, z, if line { q.seam } else if old { NEST_RESIN } else { q.floor });
        } }
        let sides = (r.1..=r.3).flat_map(|z| [(r.0 - 1, z, z, E), (r.2 + 1, z, z, W)]).chain((r.0..=r.2).flat_map(|x| [(x, r.1 - 1, x, S), (x, r.3 + 1, x, N)])).collect::<Vec<_>>();
        for (x, z, a, inn) in sides {
            for y in f + 1..=top {
                let m = self.lining(q, x, y, z, y - f, a);
                self.k.put(x, y, z, m);
                // (a rib is half a block deeper than the wall it stands in, and comes out over the room at its head)
                if a.rem_euclid(5) == 0 {
                    let (dx, dz) = DIR[inn];
                    self.k.put(x + dx, y, z + dz, st(q.rib, shape::PANEL + ((inn + 2) % 4) as u16));
                    if y == top { self.k.put(x + dx * 2, y, z + dz * 2, st(q.rib, shape::STAIR_TOP + ((inn + 2) % 4) as u16)); }
                }
            }
        }
    }
    /// A slit with a light in it, on a wall that looks along `d`.
    fn slit(&mut self, x: i32, y: i32, z: i32, high: i32) {
        for i in 0..high { self.k.put(x, y + i, z, NEST_SLIT); }
    }
    /// An opening through a wall as thick as from `x0` to `x1`, between `z0` and `z1`, with a head like a rib: `rim` all round it.
    fn arch(&mut self, (x0, x1): (i32, i32), (z0, z1): (i32, i32), f: i32, high: i32, rim: Id) {
        let (mid, half) = ((z0 + z1 + 1) as f32 * 0.5, (z1 - z0 + 1) as f32 * 0.5);
        let up = |z: i32| { let t = ((z as f32 + 0.5 - mid) / half).abs(); if t >= 1.0 { 0 } else { (high as f32 * (1.0 - t.powf(3.2)).powf(0.42)).round() as i32 } };
        for x in x0..=x1 { for z in z0 - 1..=z1 + 1 {
            let u = up(z);
            for y in 1..=high + 1 { if y <= u { self.k.put(x, f + y, z, AIR); } else if y <= u.max(up(z - 1)).max(up(z + 1)) + 1 && (y == u + 1 || u == 0 || y <= up(z - 1).max(up(z + 1))) { self.k.put(x, f + y, z, rim); } }
        } }
    }
    /// Something like an arm that goes from one place to another in a curve, as smooth as blocks can be.
    fn bow(&mut self, pts: &[(Vec3, f32)], m: Id) {
        let v: Vec<Lump> = super::kit::lumps(pts, m).collect();
        self.k.model(&v, 0.6);
    }
}

fn draw(k: &mut Work) {
    let seed = (crate::rng::hash(k.o.seed, &[0x4E57]) & 0xFFFF) as u32;
    k.sheet(26, -BOTTOM);
    let mut d = Draw { k, seed };
    d.k.fill((0, BOTTOM, 0), (WIDE - 1, -1, DEEP - 1), NEST_RIBBED);
    under::draw(&mut d);
    bays(&mut d);
    hall(&mut d);
    lofts(&mut d);
    receiving(&mut d);
    yard::draw(&mut d);
    stairs(&mut d);
    rails(&mut d);
    furnish(&mut d);
    d.k.storeys = 1;
    d.k.entry(WIDE / 2, 0);
}

/// Ten bays, five to a side: each is one machine's own, and there is a way along behind it.
fn bays(d: &mut Draw) {
    for side in 0..2 { for (n, (a, b)) in BAY_Z.into_iter().enumerate() {
        let (x0, x1) = BAY_X[side];
        d.room((x0, a, x1, b), NAVE, BAY_TOP, &BAYS);
        // light: two slits in the wall at the back, and something that ripens over them
        let back = if side == 0 { x0 - 1 } else { x1 + 1 };
        for z in [a + 3, b - 3] { d.slit(back, NAVE + 4, z, 3); }
        for x in [x0 + 6, x1 - 6] { for z in [a - 1, b + 1] { if d.h(x, z, n as i32) < 0.7 { d.slit(x, NAVE + 5, z, 2); } } }
        // and something over the machine that is never quite out
        for x in [(x0 + x1) / 2 - 5, (x0 + x1) / 2 + 6] { d.k.put(x, BAY_TOP + 1, (a + b) / 2, NEST_AMBER); d.k.put(x, BAY_TOP, (a + b) / 2, st(NEST_MESH, shape::CEIL)); }
        // and four panes in the ceiling, for whoever has to see what they are doing: every other one of another light
        for (i, (x, z)) in [(-6, 3), (6, 3), (-6, 10), (6, 10)].into_iter().enumerate() {
            let x = (x0 + x1) / 2 + x;
            for (dx, dz) in [(0, 0), (1, 0)] { d.k.put(x + dx, BAY_TOP + 1, a + z + dz, if (n + i + side) % 2 == 0 { NEST_LAMP } else { NEST_AMBER }); }
        }
        // pipes under its ceiling, all from the back towards the hall
        for z in [a + 2, a + 6, b - 5, b - 1] {
            let m = if (z - a) % 3 == 0 { NEST_RIBBED } else { NEST_TUBES };
            d.k.limb(v(x0 as f32 - 0.5, BAY_TOP as f32 + 0.6, z as f32 + 0.5), v(x1 as f32 + 1.5, BAY_TOP as f32 + 0.6, z as f32 + 0.5), 0.75, 0.75, m);
        }
    } }
}

/// The hall itself. Whoever stands at the head of the stair sees all of it at once, and it was made for that.
fn hall(d: &mut Draw) {
    let (x0, z0, x1, z1) = HALL;
    let f = NAVE;
    d.k.hollow(HALL, f + 1, HALL_TOP);
    // ---- the floor: the pattern, a line of light down the middle of it, and where it has broken towards the pool
    let (px, pz, _) = STEM;
    for z in z0..=z1 { for x in x0..=x1 {
        let far = (x as f32 + 0.5 - px).hypot(z as f32 + 0.5 - pz) + d.n(x, 0, z, 0.35) * 2.2;
        let mid = (x - 47).min(48 - x).abs();
        let s = if mid == 0 && far > POOL + 2.0 { NEST_KEY_LIT } else if (z - z0) % 15 == 14 || (x - x0) % 7 == 3 { NEST_SCALE } else { NEST_KEY };
        d.k.put(x, f, z, s);
        if far < POOL {
            for y in f - 3..=f { d.k.put(x, y, z, if y < f { NEST_BLACK } else { AIR }); }
            d.k.put(x, f - 4, z, NEST_RUNES);
        } else if far < POOL + 1.6 && d.h(x, z, 1) < 0.55 {
            // (what is left of it at the brink lies as it broke)
            d.k.put(x, f, z, st(NEST_KEY, if d.h(x, z, 2) < 0.5 { shape::SLAB } else { shape::STAIR + (d.h(x, z, 3) * 4.0) as u16 % 4 }));
        }
    } }
    // ---- the two long walls between it and the bays, with an arch to each; and the ribs that go from the floor over the roof to the other side
    for side in 0..2 {
        let (w0, w1) = if side == 0 { (32, 33) } else { (62, 63) };
        let face = if side == 0 { w1 } else { w0 };
        for z in z0 - 1..=z1 + 1 { for y in f + 1..=HALL_TOP { for x in w0..=w1 {
            let m = d.lining(&HALLS, x, y, z, y - f, z + 2);
            d.k.put(x, y, z, m);
        } } }
        // (as far as the ribs go that stand out of the wall on the other side)
        for (a, b) in BAY_Z { d.arch(if side == 0 { (w0 - 1, w1) } else { (w0, w1 + 1) }, (a + 2, b - 2), f, 9, NEST_SPINE); }
        // slits, high up between the arches, one over another: that is what one sees by
        for (n, (a, b)) in BAY_Z.into_iter().enumerate() {
            for z in [a, b] { d.slit(face, f + 3, z, 5); }
            let _ = n;
        }
    }
    for z in [z0 - 1, z1 + 1] { for x in x0..=x1 { for y in f + 1..=HALL_TOP { let m = d.lining(&HALLS, x, y, z, y - f, x); d.k.put(x, y, z, m); } } }
    // the end wall, behind the altar: signs in a fan, and an eye in the middle of them
    for x in x0..=x1 { for y in f + 1..=HALL_TOP {
        let (a, b) = (x as f32 + 0.5 - 48.0, (y - f) as f32 - 9.0);
        let (r, t) = (a.hypot(b), b.atan2(a));
        let ray = ((t * 9.0 / std::f32::consts::PI).rem_euclid(1.0) - 0.5).abs() < 0.17 * (6.0 / r.max(3.0));
        if r < 1.8 { d.k.put(x, y, z0 - 1, NEST_GLARE); } else if r < 9.5 && r > 2.8 && ray { d.k.put(x, y, z0 - 1, NEST_RUNES); } else if r < 10.6 && r > 9.5 { d.k.put(x, y, z0 - 1, NEST_SPINE); }
    } }
    // ---- the roof: it is a back, seen from within
    for x in x0 - 1..=x1 + 1 { for z in z0 - 1..=z1 + 1 {
        let m = if (x - 47).abs().min((x - 48).abs()) == 0 { NEST_SPINE } else if z % 5 == 0 { NEST_SPINE } else if d.n(x, 9, z, 0.16) > 0.28 { NEST_RESIN } else { NEST_SCALE };
        d.k.put(x, HALL_TOP + 1, z, m);
    } }
    let top = HALL_TOP as f32 + 1.0;
    for (n, z) in [22, 37, 52, 67].into_iter().enumerate() {
        let z = z as f32 + 0.5;
        let r = 1.15 + 0.1 * (n % 2) as f32;
        for s in [-1.0f32, 1.0] {
            let x = |a: f32| 48.0 + s * a;
            d.bow(&[(v(x(14.6), f as f32 + 11.6, z), r * 1.25), (v(x(13.4), f as f32 + 14.6, z), r), (v(x(9.6), top - 1.4, z), r * 0.86), (v(x(4.6), top - 0.5, z), r * 0.8), (v(x(0.0), top - 0.2, z), r * 0.9)], NEST_SPINE);
            // (and between two of them, what holds them together)
            if n < 3 { for a in [4.0, 9.0] { d.k.limb(v(x(a), top - 0.6, z), v(x(a), top - 0.6, z + 15.0), 0.55, 0.55, if a < 5.0 { NEST_TUBES } else { NEST_RIBBED }); } }
        }
    }
    // pipes that go all the way through under the roof, of every bore
    for (x, y, r, m) in [(43.0, 0.2, 0.95, NEST_TUBES), (46.2, 0.5, 0.6, NEST_RIBBED), (50.0, 0.4, 0.7, NEST_TUBES), (53.2, 0.2, 0.95, NEST_RIBBED), (36.4, -0.2, 1.1, NEST_TUBES), (59.6, -0.2, 1.1, NEST_TUBES)] {
        for (a, b) in [(z0 as f32, STEM.1 - 7.5), (STEM.1 + 7.5, 72.0)] { d.k.limb(v(x, top - y, a), v(x, top - y, b), r, r, m); }
    }
    // ---- what hangs from the ribs, and ripens
    for z in [22, 37, 52, 67] { for (x, n) in [(41, 5), (54, 6)] { d.k.hang(x, HALL_TOP - n, z, n, NEST_AMBER); } }
    // ---- the hole in the roof. Behind it there is no more rock, but something with stars in it
    let (sx, sz, sr) = STEM;
    for y in HALL_TOP + 1..=-5 { for z in (sz - 13.0) as i32..=(sz + 13.0) as i32 { for x in (sx - 13.0) as i32..=(sx + 13.0) as i32 {
        let up = (y - HALL_TOP - 1) as f32;
        let far = (x as f32 + 0.5 - sx).hypot(z as f32 + 0.5 - sz);
        let r = if up < 3.0 { sr + d.n(x, y, z, 0.30) * 2.4 } else { sr + 2.6 - ((up - 3.0) / 10.0).powi(2) * 5.0 };
        if far < r { d.k.put(x, y, z, AIR); } else if far < r + 1.6 { d.k.put(x, y, z, if up < 3.0 { if d.h(x, y, z) < 0.35 { NEST_RUNES } else { NEST_SCALE } } else { NEST_VOID }); }
    } } }
    for z in (sz - 10.0) as i32..=(sz + 10.0) as i32 { for x in (sx - 10.0) as i32..=(sx + 10.0) as i32 { if (x as f32 + 0.5 - sx).hypot(z as f32 + 0.5 - sz) < 10.0 { d.k.put(x, -4, z, NEST_VOID); } } }
    // ---- the altar before the end wall, three steps up
    for (n, r) in [(0, 7), (1, 5), (2, 3)] { for x in 48 - r..=47 + r { for z in z0..=z0 + 7 - n * 2 {
        let e = x == 48 - r || x == 47 + r || z == z0 + 7 - n * 2;
        if n == 0 { d.k.put(x, f + 1, z, if e { st(NEST_SCALE, shape::SLAB) } else { NEST_SCALE }); } else if n == 1 && z <= z0 + 5 { d.k.put(x, f + 2, z, if e { st(NEST_KEY_LIT, shape::SLAB) } else { NEST_KEY }); }
    } } }
}

/// What lies over the bays: ten rooms, with a balcony along the hall before them.
fn lofts(d: &mut Draw) {
    for side in 0..2 {
        for (n, (a, b)) in BAY_Z.into_iter().enumerate() {
            let (x0, x1) = if side == 0 { (6, 30) } else { (65, 89) };
            d.room((x0, a, x1, b), LOFT, LOFT_TOP, &LOFTS);
            for x in [x0 + 5, x1 - 5] { d.k.put(x, LOFT_TOP + 1, (a + b) / 2, NEST_AMBER); d.k.put(x, LOFT_TOP, (a + b) / 2, st(NEST_MESH, shape::CEIL)); }
            for (i, x) in [x0 + 4, x0 + 12, x1 - 4].into_iter().enumerate() { for z in [a + 2, b - 2] { d.k.put(x, LOFT_TOP + 1, z, if (i + n + side) % 2 == 0 { NEST_LAMP } else { NEST_AMBER }); } }
            let back = if side == 0 { x0 - 1 } else { x1 + 1 };
            for z in [a + 3, b - 3] { d.k.put(back, LOFT + 4, z, NEST_AMBER); }
            // (a doorway; somebody hangs in it, who knows who goes through)
            let (w, z) = (if side == 0 { 31 } else { 64 }, (a + b) / 2);
            for y in LOFT + 1..=LOFT_TOP { for q in a - 1..=b + 1 { let m = d.lining(&HALLS, w, y, q, y - LOFT, q + 2); d.k.put(w, y, q, m); } }
            d.arch(if side == 0 { (w - 1, w) } else { (w, w + 1) }, (z - 1, z + 2), LOFT, 4, NEST_SPINE);
            // ---- the one they play in: a ring in the floor with a light in it, a light over it, and two steps along the wall for whoever only looks on
            if side == 0 && n == 2 {
                for x in x0..=x1 { for z in a..=b {
                    let r = (x as f32 + 0.5 - PLAYS.x).hypot(z as f32 + 0.5 - PLAYS.z);
                    if r < 4.4 { d.k.put(x, LOFT, z, if r < 0.95 { NEST_RUNES } else if r < 3.4 { NEST_SCALE } else { NEST_KEY_LIT }); }
                } }
                for x in 15..=17 { for z in 43..=45 { d.k.put(x, LOFT_TOP + 1, z, if x == 16 || z == 44 { NEST_LAMP } else { NEST_AMBER }); } }
                for x in x0 + 6..=x1 - 8 { d.k.put(x, LOFT + 1, b - 1, st(NEST_SCALE, shape::SLAB)); d.k.put(x, LOFT + 1, b, NEST_SPINE); d.k.put(x, LOFT + 2, b, st(NEST_SCALE, shape::SLAB)); }
            }
        }
        // ---- the balcony: the floor of it, what holds it, and an edge to lean on
        let (bx0, z0, bx1, z1) = BALCONY[side];
        for z in z0..=z1 {
            for x in bx0..=bx1 {
                let edge = if side == 0 { x == bx1 } else { x == bx0 };
                for y in LOFT + 1..=LOFT + 5 { d.k.put(x, y, z, AIR); }
                d.k.put(x, LOFT, z, if edge { NEST_SPINE } else if (z - z0) % 9 == 4 { NEST_KEY_LIT } else { NEST_KEY });
                // (from under it signs shine down on whoever goes along the wall)
                d.k.put(x, LOFT - 1, z, if edge { st(NEST_SPINE, shape::SLAB_TOP) } else if (z - z0) % 7 == 3 && x == if side == 0 { bx0 + 2 } else { bx1 - 2 } { NEST_RUNES } else { NEST_SCALE });
            }
        }
        // (the wall over the arches begins again behind it)
        let w = if side == 0 { 31 } else { 64 };
        for z in z0 - 1..=z1 + 1 { for y in LOFT_TOP + 1..=HALL_TOP { d.k.put(w, y, z, NEST_RIBBED); } }
        for z in z0..=z1 { for x in bx0..=bx1 { for y in LOFT + 6..=HALL_TOP { if !(d.k.c.is_solid(x, y, z) && matches!(id(d.k.c.get(x, y, z)), NEST_SPINE)) { d.k.put(x, y, z, AIR); } } } }
        for z in [22, 37, 52, 67] {
            let s = if side == 0 { 1.0 } else { -1.0 };
            let x = if side == 0 { 33.6 } else { 62.4 };
            d.bow(&[(v(x, LOFT as f32 - 6.0, z as f32 + 0.5), 0.9), (v(x + s * 1.0, LOFT as f32 - 3.0, z as f32 + 0.5), 0.8), (v(x + s * 2.8, LOFT as f32 - 1.0, z as f32 + 0.5), 0.6)], NEST_SPINE);
        }
        d.k.verge((bx0, z0, bx1, z1), LOFT + 1, NEST_MESH);
    }
}

/// Where whoever has been fetched is set down for the first time: a low wide room, a pair of scales on one side of it, a table on the other.
fn receiving(d: &mut Draw) {
    let (x0, z0, x1, z1) = RECEIVING;
    d.room(RECEIVING, SILL, RECEIVING_TOP, &HALLS);
    for x in [x0 + 4, x0 + 13, x1 - 13, x1 - 4] { d.slit(x, SILL + 3, z1 + 1, 3); }
    for z in [z0 + 6, z0 + 14, z0 + 22] { for x in [x0 - 1, x1 + 1] { d.slit(x, SILL + 3, z, 3); } }
    for z in [84, 91, 98, 105] {
        for s in [-1.0f32, 1.0] { d.bow(&[(v(48.0 + s * 21.6, SILL as f32 + 1.0, z as f32), 1.0), (v(48.0 + s * 19.6, SILL as f32 + 5.0, z as f32), 0.8), (v(48.0 + s * 12.0, RECEIVING_TOP as f32 + 0.6, z as f32), 0.7), (v(48.0, RECEIVING_TOP as f32 + 0.8, z as f32), 0.7)], NEST_SPINE); }
    }
    for x in [44, 51] { d.k.put(x, RECEIVING_TOP + 1, 95, NEST_GLARE); }
    for (x, z) in [(32, 88), (32, 99), (63, 88), (63, 99)] { d.k.put(x, RECEIVING_TOP + 1, z, NEST_AMBER); d.k.put(x, RECEIVING_TOP, z, st(NEST_MESH, shape::CEIL)); }
    // the drain
    for z in 88..=104 { for x in 46..=49 { d.k.put(x, SILL, z, BIO_GRATE); d.k.put(x, SILL - 1, z, NEST_BLACK); } }
}

/// The throat, the great stair, and the four small ones in the outer walls.
fn stairs(d: &mut Draw) {
    // ---- down the throat: steps like the rings of a gullet
    let (x0, x1, z, n) = THROAT;
    for i in 0..n {
        let (y, z) = (SILL + 1 + i, z - i);
        for x in x0 - 1..=x1 + 1 { for q in 0..=7 { let wall = x < x0 || x > x1; let h = if wall { 5 } else { 6 - ((x as f32 + 0.5 - 48.0).abs() / 4.0).powi(3) as i32 }; d.k.put(x, y + q, z, if wall || q > h { if z % 3 == 0 { NEST_SPINE } else { BIO_FLESH } } else { AIR }); } }
        for x in x0..=x1 { d.k.put(x, y, z, st(if i % 3 == 0 { NEST_SPINE } else { NEST_SCALE }, shape::STAIR + N as u16)); d.k.put(x, y - 1, z, NEST_SCALE); }
        if i % 4 == 2 { d.k.put(x0 - 1, y + 3, z, NEST_AMBER); d.k.put(x1 + 1, y + 3, z, NEST_AMBER); }
    }
    for z in THROAT.2 + 1..=THROAT.2 + 2 { for x in x0..=x1 { for y in SILL + 1..=SILL + 6 { d.k.put(x, y, z, AIR); } } }
    // ---- over the great stair the roof goes up as high as the room it comes out of, so that whoever sets a foot on it has all of the hall before them
    for z in 46..=RECEIVING.1 - 1 {
        // (it begins low, and rises towards the stair like the inside of a throat)
        let t = ((z - 46) as f32 / 18.0).clamp(0.0, 1.0);
        let high = HALL_TOP as f32 + (RECEIVING_TOP as f32 - 1.0 - HALL_TOP as f32) * t * t * (3.0 - 2.0 * t);
        for x in HALL.0..=HALL.2 {
            let a = ((x as f32 + 0.5 - 48.0) / 13.5).abs();
            let top = (HALL_TOP as f32 + (high - HALL_TOP as f32) * (1.0 - a.powf(2.4)).max(0.0).sqrt()).floor() as i32;
            if top <= HALL_TOP { continue }
            for y in HALL_TOP - 3..=top { if y > HALL_TOP - 1 { d.k.put(x, y, z, AIR); } }
            d.k.put(x, top + 1, z, if z % 5 == 0 || (x - 47).abs().min((x - 48).abs()) == 0 { NEST_SPINE } else if (x + z) % 11 == 0 { NEST_RESIN } else { NEST_RIBBED });
            for y in top + 2..=(top + 3).min(RECEIVING_TOP) { if d.k.c.get(x, y, z) == AIR { d.k.put(x, y, z, NEST_RIBBED); } }
        }
    }
    for z in [57, 62, 67, 72, 77] { for s in [-1.0f32, 1.0] { let t = ((z - 46) as f32 / 18.0).clamp(0.0, 1.0); let h = HALL_TOP as f32 + (RECEIVING_TOP as f32 - 1.0 - HALL_TOP as f32) * t * t * (3.0 - 2.0 * t); d.bow(&[(v(48.0 + s * 13.6, HALL_TOP as f32 - 2.0, z as f32 + 0.5), 0.8), (v(48.0 + s * 12.4, HALL_TOP as f32 + (h - HALL_TOP as f32) * 0.40, z as f32 + 0.5), 0.75), (v(48.0 + s * 7.6, h - 1.0, z as f32 + 0.5), 0.7), (v(48.0, h + 0.7, z as f32 + 0.5), 0.7)], NEST_SPINE); } }
    // ---- the great stair: eight wide, between two backs
    let (x0, x1, z, n) = GREAT_STAIR;
    for i in 0..n {
        let (y, z) = (NAVE + 1 + i, z + i);
        for x in x0..=x1 { for q in 1..=6 { d.k.put(x, y + q, z, AIR); } }
        for x in x0..=x1 {
            d.k.put(x, y, z, st(if (47..=48).contains(&x) { NEST_KEY_LIT } else { NEST_KEY }, shape::STAIR + S as u16));
            d.k.put(x, y - 1, z, st(NEST_SCALE, shape::STAIR_TOP + N as u16));
        }
        for x in [x0 - 1, x1 + 1] {
            // (as thick below as a man, and at its head no more than a rail)
            for q in -2..=1 { if y + q > NAVE && y + q <= HALL_TOP { d.k.put(x, y + q, z, if q == 1 { st(NEST_SPINE, shape::STAIR + S as u16) } else { NEST_SPINE }); } }
        }
    }
    // the bridges from it to the balconies
    for z in BRIDGE_Z.0..=BRIDGE_Z.1 { for x in (37..=x0 - 1).chain(x1 + 1..=58) {
        d.k.put(x, LOFT, z, if z == BRIDGE_Z.0 || z == BRIDGE_Z.1 { NEST_SPINE } else { NEST_KEY });
        d.k.put(x, LOFT - 1, z, st(NEST_SCALE, shape::SLAB_TOP));
        for y in LOFT + 1..=LOFT + 4 { d.k.put(x, y, z, AIR); }
    } }
    for (a, b) in [(37, x0 - 1), (x1 + 1, 58)] { for x in a..=b { for (z, s) in [(BRIDGE_Z.0, N), (BRIDGE_Z.1, S)] { d.k.put(x, LOFT + 1, z, st(NEST_MESH, shape::PLATE + s as u16)); } } }
    // ---- the small ones
    for (x, z, run, low, high) in STAIRS {
        let side = if x < 48 { 0 } else { 1 };
        let (a, b) = (x - 1, x);
        d.k.fill((a - 1, low - 1, z - 1), (b + 1, high + 4, z + run + 2), NEST_RIBBED);
        d.k.switchback((x, z), S, run, low, high, NEST_SCALE, AIR);
        for y in [low, high] {
            // the way in from the room: two wide
            let xs = if side == 0 { b + 1..=6 } else { 89..=a - 1 };
            for x in xs { for q in z..=z + 1 { for u in 1..=3 { d.k.put(x, y + u, q, AIR); } d.k.put(x, y, q, NEST_KEY); d.k.put(x, y + 4, q, NEST_SPINE); } }
        }
        for i in 0..4 { let y = low + 3 + i * (high - low) / 4; d.k.put(if i % 2 == 0 { a - 1 } else { b + 1 }, y, z + 1 + i * 2 % (run + 1), NEST_GLARE); }
    }
}

/// Wherever a floor ends over a drop, something to hold on to.
fn rails(d: &mut Draw) {
    let (x0, x1, z, _) = (GREAT_STAIR.0, GREAT_STAIR.1, THROAT.2, 0);
    // ---- and where the rails go through something, a slot as wide as whoever hangs on it, with an edge of bone
    let l = plan();
    let mut slot = rustc_hash::FxHashSet::default();
    let mut cut = |p: Vec3, way: Vec3, wide: i32, deep: i32| {
        let side = Vec3::new(way.z, 0.0, -way.x).normalize_or(Vec3::X);
        // (where it goes up or down there is no side to it)
        let steep = way.y.abs() > 0.5;
        for s in -wide..=wide { for t in if steep { -wide..=wide } else { 0..=0 } { for down in -1..=deep {
            let q = p + side * (s as f32 * 0.22) + Vec3::new(-side.z, 0.0, side.x) * (t as f32 * 0.22) - Vec3::Y * (down as f32 * 0.25);
            let c = (q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
            if d.k.c.get(c.0, c.1, c.2) != AIR { slot.insert(c); }
        } } }
    };
    for k in 0..(l.long * 4.0) as i32 { let (p, way) = l.along(k as f32 * 0.25); cut(p, way, 4, 13); }
    for i in 0..2 { for k in 0..(l.loops[i].1 * 4.0) as i32 { let (p, way) = l.along_the_loop(i, k as f32 * 0.25); cut(p, way, 3, 8); } }
    for (x, y, z) in &slot { for (a, b, c) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
        let q = (x + a, y + b, z + c);
        if !slot.contains(&q) && d.k.c.is_solid(q.0, q.1, q.2) && !matches!(id(d.k.c.get(q.0, q.1, q.2)), NEST_SLIT | NEST_AMBER | NEST_GLARE | NEST_KEY | NEST_KEY_LIT) { d.k.put(q.0, q.1, q.2, NEST_SPINE); }
    } }
    for (x, y, z) in slot { d.k.put(x, y, z, AIR); }
    // (round the head of the stair, on the floor of the room above)
    for q in RECEIVING.1..=z { for (x, s) in [(x0 - 1, E), (x1 + 1, W)] { if d.k.c.is_solid(x, SILL, q) && q < RECEIVING.1 + 1 { d.k.put(x, SILL + 1, q, st(NEST_MESH, shape::PLATE + s as u16)); } } }
}

/// What stands about in it that one can put something into, sit on, or carry off.
fn furnish(d: &mut Draw) {
    let l = plan();
    for q in l.store.iter().chain(&l.gems) { d.k.prop(p::NEST_COFFER, q.x, q.y, q.z, 0.0); }
    for s in l.seats(Form::Shown) { let t = s.translation; let yaw = s.matrix3.z_axis; d.k.prop(p::DISPLAY_STAND, t.x, t.y, t.z, if yaw.z > 0.0 { 0.0 } else { 2.0 }); }
    for q in &l.niches { d.k.prop(p::NEST_NICHE, q.x, q.y, q.z, if q.z < 58.0 { 2.0 } else { 0.0 }); }
    // ---- the tables in the hall, two rows of them
    for x in TABLES { for z in TABLE_Z { d.k.prop(p::NEST_TABLE, x, NAVE as f32 + 1.0, z, 1.0); } }
    // ---- in the lofts: the table with the country on it, whose faces hang where, what has been written down
    d.k.prop(p::NEST_CHART, 18.5, LOFT as f32 + 1.0, 75.0, 0.0);
    for i in 0..6 { d.k.prop(p::NEST_VISAGES, 67.2 + i as f32 * 3.6, LOFT as f32 + 1.0, 23.6, 2.0); d.k.prop(p::NEST_LEDGER, 67.2 + i as f32 * 3.6, LOFT as f32 + 1.0, 8.7, 2.0); }
    for (i, x) in [10.0f32, 14.0, 22.0, 26.0].into_iter().enumerate() { d.k.prop(p::NEST_STOOL, x, LOFT as f32 + 1.0, 71.5 + (i % 2) as f32 * 7.0, i as f32); }
    // ---- and what stands about round the machines: racks of parts, drums, reels, valves, what has come off somebody; never where one walks
    let up = NAVE as f32 + 1.0;
    let kinds = [p::NEST_SHELF, p::NEST_VALVES, p::NEST_DRUM, p::NEST_REEL, p::NEST_HUSKS, p::NEST_SHELF, p::NEST_DRUM, p::NEST_VALVES];
    for side in 0..2 { for (n, (a, b)) in BAY_Z.into_iter().enumerate() {
        let out = if side == 0 { -1.0f32 } else { 1.0 };
        let (x, _) = bay(side, n);
        for i in 0..5 {
            // along the wall that nobody walks by, close together; and a few across from there
            let at = x - out * 8.6 + out * i as f32 * 3.3;
            // (four of the racks are always there: that is where whoever goes about under a helmet gets things from)
            let k = if i == 0 && RACKS.contains(&(side, n)) { p::NEST_SHELF } else { kinds[(d.h(side as i32 * 9 + n as i32, i, 77) * 8.0) as usize % 8] };
            if side == 0 && n == 0 && i > 3 || side == 1 && matches!(n, 0 | 1 | 3) && i > 3 { continue }
            d.k.prop(k, at, up, a as f32 + 0.62, 2.0);
            if i % 2 == 1 && !(side == 1 && n == 3) && !(side == 0 && n == 4) { let k = [p::NEST_VALVES, p::NEST_DRUM, p::NEST_HUSKS][(d.h(n as i32, i, 78 + side as i32) * 3.0) as usize % 3]; d.k.prop(k, at - out * 1.4, up, b as f32 + 0.45, 0.0); }
        }
    } }
    // the stoke: drums along the walls, heaps
    let low = LOW as f32 + 1.0;
    // (beside the two warm walls and not before them: whoever is let into those is to be got at)
    for (i, x) in [27.0f32, 56.0, 59.6, 63.2, 67.0, 71.0, 81.5, 85.0].into_iter().enumerate() { d.k.prop([p::NEST_DRUM, p::NEST_VALVES, p::NEST_DRUM][i % 3], x, low, 45.4, 2.0); }
    for (i, x) in [9.5f32, 13.5, 17.5, 23.0, 27.0, 58.0, 62.0, 66.0, 70.0, 84.0, 87.5].into_iter().enumerate() { d.k.prop([p::NEST_DRUM, p::NEST_HUSKS, p::NEST_VALVES, p::NEST_REEL][i % 4], x, low, 81.2, 0.0); }
    for q in lamps() { d.k.prop(p::NEST_LAMP, q.x, q.y, q.z, 0.0); }
    let _ = KEEP;
}

#[cfg(test)]
mod tests;
