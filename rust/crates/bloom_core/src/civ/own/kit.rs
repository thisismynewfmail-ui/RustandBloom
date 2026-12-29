//! The tools for drawing a structure by hand.
//!
//! A `Work` is a sheet of blocks with the front at z = 0 and the ground at y = 0. Whole buildings come from
//! `house` (walls, windows, roofs, stairs and rooms as the people do them); everything else is sculpted:
//! limbs and balls for what is grown or cast, drums, flights and decks for what is built, movers for what
//! turns. Call `sheet` first and `entry` last.

use crate::civ::arch::ARCHES;
use crate::civ::canvas::*;
use crate::civ::face;
use crate::civ::mover::{Motion, Mover};
use crate::civ::plan::{bulk_of, Bulk, Order};
use crate::civ::rooms;
use crate::civ::shell::{self, Front, Shell, Wing};
use crate::civ::special::Out;
use crate::civ::style::*;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::flora::{self, Tree};
use crate::world::props;
use crate::world::tex;
use glam::Vec3;

/// Corners of a rectangle on the ground, all inclusive: x0 z0 x1 z1.
pub type Rect = (i32, i32, i32, i32);

pub struct Work<'a> {
    pub c: Canvas,
    pub s: Style,
    pub r: &'a mut Rng,
    pub o: Order,
    pub w: i32,
    pub d: i32,
    pub storeys: i32,
    pub bulk: Vec<Bulk>,
}

/// Shorthand for a place.
pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl<'a> Work<'a> {
    pub fn new(o: &Order, st: &Style, w: i32, d: i32, r: &'a mut Rng) -> Work<'a> {
        Work { c: Canvas::new(w, d, 24, 4), s: st.clone(), r, o: *o, w, d, storeys: 1, bulk: vec![] }
    }
    /// A clean sheet, this many layers above the ground and this many below it.
    pub fn sheet(&mut self, high: i32, below: i32) {
        self.c = Canvas::new(self.w, self.d, high, below);
    }
    pub(crate) fn done(mut self) -> Out {
        if !self.c.marks.iter().any(|m| m.kind == MarkKind::Entry) {
            self.entry(self.w / 2, 0);
        }
        if self.bulk.is_empty() {
            self.guess();
        }
        (self.c, self.storeys, self.bulk)
    }
    /// What it looks like from miles away, if nobody has said: a few boxes round what is there.
    fn guess(&mut self) {
        let (w, d) = (self.w, self.d);
        let step = (self.c.h / 5).max(4);
        let mut y = 1;
        while y < self.c.h {
            let to = (y + step).min(self.c.h);
            let (mut lo, mut hi) = ([w, to, d], [0, y, 0]);
            let mut n = 0;
            let mut seen: rustc_hash::FxHashMap<Id, u32> = Default::default();
            for k in y..to {
                for z in 0..d {
                    for x in 0..w {
                        if self.c.is_solid(x, k, z) {
                            n += 1;
                            *seen.entry(id(self.c.get(x, k, z))).or_default() += 1;
                            lo = [lo[0].min(x), lo[1].min(k), lo[2].min(z)];
                            hi = [hi[0].max(x + 1), hi[1].max(k + 1), hi[2].max(z + 1)];
                        }
                    }
                }
            }
            // (thin things are not worth a box)
            if n > step * 6 {
                let m = seen.into_iter().max_by_key(|s| s.1).map_or(self.s.wall, |s| s.0);
                self.bulk.push(Bulk { lo, hi, taper: 0.12, wall: wash(m), roof: wash(self.s.roof), windows: false, glow: false });
            }
            y = to;
        }
    }
    /// Say what it looks like from far off: a box, how much narrower it is at the top, wall and roof.
    pub fn far(&mut self, lo: [i32; 3], hi: [i32; 3], taper: f32, wall: Id, roof: Id, windows: bool) {
        self.bulk.push(Bulk { lo, hi, taper, wall: wash(wall), roof: wash(roof), windows, glow: false });
    }
    /// The same, and it burns: behind tall windows, or, without any, by itself.
    pub fn burns(&mut self, lo: [i32; 3], hi: [i32; 3], taper: f32, wall: Id, roof: Id, windows: bool) {
        self.bulk.push(Bulk { lo, hi, taper, wall: wash(wall), roof: wash(roof), windows, glow: true });
    }

    /// Build the way one family of these people does (`FAMILIES` in their facade file, from nought),
    /// materials and all, whatever the purse would have chosen.
    pub fn family(&mut self, n: u8) {
        let seed = self.r.next_u64();
        let t = self.o.tier as i32;
        // some purse or other builds that way: the nearest to this one
        let mut tiers = [0i32, 1, 2, 3, 4];
        tiers.sort_by_key(|k| (k - t).abs());
        if let Some(s) = tiers.into_iter().map(|k| style_as(self.o.culture, k as u8, n + 1, seed)).find(|s| s.fam == n) {
            self.s = Style { tier: self.o.tier, ..s };
        }
    }

    // ---------------------------------------------------------------- small conveniences

    pub fn mid(&self) -> (i32, i32) {
        (self.w / 2, self.d / 2)
    }
    pub fn pick(&mut self, of: &[Id]) -> Id {
        of[self.r.below(of.len())]
    }
    pub fn put(&mut self, x: i32, y: i32, z: i32, s: State) {
        self.c.put(x, y, z, s);
    }
    /// Only where there is nothing yet.
    pub fn soft(&mut self, x: i32, y: i32, z: i32, s: State) {
        self.c.soft(x, y, z, s);
    }
    pub fn fill(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), s: State) {
        self.c.fill(a, b, s);
    }
    pub fn free(&self, x: i32, y: i32, z: i32) -> bool {
        matches!(self.c.get(x, y, z), KEEP | AIR)
    }
    /// A floor laid flat.
    pub fn floor(&mut self, (x0, z0, x1, z1): Rect, y: i32, m: impl Fn(i32, i32) -> State) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                self.c.put(x, y, z, m(x, z));
            }
        }
    }
    /// Air from the floor `y0` up to `y1`, over what was there.
    pub fn hollow(&mut self, (x0, z0, x1, z1): Rect, y0: i32, y1: i32) {
        self.c.fill((x0, y0, z0), (x1, y1, z1), AIR);
    }
    /// Four walls and nothing else.
    pub fn walls(&mut self, (x0, z0, x1, z1): Rect, y0: i32, y1: i32, m: State) {
        self.c.walls((x0, y0, z0), (x1, y1, z1), m);
    }
    /// A solid foot under a rectangle, right down through the bottom of the sheet: for sloping ground.
    pub fn footing(&mut self, (x0, z0, x1, z1): Rect, y1: i32, m: State) {
        self.c.fill((x0, -self.c.below, z0), (x1, y1, z1), m);
    }

    // ---------------------------------------------------------------- whole buildings

    /// A building like any other of theirs: wings, the heights of its floors (one more than there are
    /// storeys), a front, and plans for the ground floor and the rest. `twist` may change the shell first.
    pub fn house_with(&mut self, wings: Vec<Wing>, ys: Vec<i32>, front: Front, ground: &str, upper: &str, twist: impl FnOnce(&mut Shell)) -> Shell {
        let mut sh = Shell::new(self.s.clone(), wings, ys, front);
        sh.arch = self.o.arch;
        sh.back_door = false;
        twist(&mut sh);
        shell::raise(&mut self.c, &mut sh, self.r);
        face::crown_it(&mut self.c, &sh, self.o.arch, self.r);
        if !ground.is_empty() {
            rooms::furnish(&mut self.c, &sh, ground, upper, self.r);
        }
        self.bulk.extend(bulk_of(&sh));
        self.storeys = self.storeys.max(sh.storeys());
        sh
    }
    pub fn house(&mut self, wings: Vec<Wing>, ys: Vec<i32>, front: Front, ground: &str, upper: &str) -> Shell {
        self.house_with(wings, ys, front, ground, upper, |_| {})
    }
    /// One plain block of building: where, the height of its lowest floor, how many storeys, roof, rooms.
    pub fn block(&mut self, (x0, z0, x1, z1): Rect, y: i32, storeys: i32, roof: Roof, front: Front, ground: &str, upper: &str) -> Shell {
        let step = self.s.storey;
        self.house(vec![Wing::new(x0, z0, x1, z1, storeys, roof)], (0..=storeys).map(|f| y + if f == 0 { 0 } else { 5 + (f - 1) * step }).collect(), front, ground, upper)
    }
    /// A roof on nothing: over a yard, a bridge, a row of posts. `y` is the course the eaves rest on.
    pub fn roof(&mut self, (x0, z0, x1, z1): Rect, y: i32, kind: Roof, m: Id, eave: i32) {
        let mut st = self.s.clone();
        (st.roof, st.gable, st.eave) = (m, m, eave);
        let mut sh = Shell::new(st, vec![Wing { from: 1, ..Wing::new(x0, z0, x1, z1, 1, kind) }], vec![y, y], Front::Open);
        sh.lined = false;
        shell::roofs(&mut self.c, &sh, self.r);
    }
    /// Whatever is built inside here is taken for the common kind this structure stands in for, and wears what a stranger
    /// knows that kind by (`face::badge`): the picture in its frame, bars, a lookout.
    pub fn known(&mut self, f: impl FnOnce(&mut Self)) {
        let own = self.o.arch;
        self.o.arch = crate::civ::arch::kin(own);
        f(self);
        self.o.arch = own;
    }
    /// The same picture where one wants it, on a front that was drawn by hand: the middle of its foot, read from the street,
    /// `big` blocks to a square, in the frame these people put round their signs or cut to its outline. Something has to be there
    /// already to hold it. Says how wide and how high it came out.
    pub fn badge(&mut self, (x, y, z): (i32, i32, i32), big: i32, framed: bool) -> (i32, i32) {
        face::badge::hang(&mut self.c, &self.s, crate::civ::arch::kin(self.o.arch), (x, y, z), big, framed, self.r)
    }
    /// What the watch has over the door where there is no room for its badge: a shield seven across and nine high with a star
    /// on it, the middle of its foot at (x, y, z). Of what: the edge, the field, the star.
    pub fn shield(&mut self, (x, y, z): (i32, i32, i32), rim: Id, field: Id, star: Id) {
        for (row, l) in ["..rrr..", ".rfffr.", "rfffffr", "rfsfsfr", "rfsssfr", "rsssssr", "rffsffr", "rfffffr", "rrrrrrr"].iter().enumerate() {
            for (a, q) in l.bytes().enumerate() {
                match q { b'r' => self.put(x - 3 + a as i32, y + row as i32, z, rim), b'f' => self.put(x - 3 + a as i32, y + row as i32, z, field), b's' => self.put(x - 3 + a as i32, y + row as i32, z, star), _ => {} }
            }
        }
    }
    /// Take away what a house has stood in a place where a way is cut through it afterwards: furniture, and benches, on the
    /// floor one stands on at `y`. Before the door is hung.
    pub fn sweep(&mut self, (x0, z0, x1, z1): Rect, y: i32) {
        let within = |a: f32, lo: i32, hi: i32| a >= lo as f32 && a < hi as f32 + 1.0;
        self.c.props.retain(|q| !(within(q.pos[0], x0, x1) && within(q.pos[2], z0, z1) && within(q.pos[1] + 0.1, y, y + 1)));
        for z in z0..=z1 {
            for x in x0..=x1 {
                let s = self.c.get(x, y, z);
                if s != KEEP && fast()[id(s) as usize].kind == Kind::Model {
                    self.c.put(x, y, z, AIR);
                }
            }
        }
    }
    /// Furnish a room that was drawn by hand: what kind, the open floor, where the feet stand, the ceiling.
    pub fn room(&mut self, kind: &'static str, q: Rect, y: i32, top: i32) {
        let s = self.s.clone();
        rooms::fit(&mut self.c, &s, kind, q, y, top, self.r);
    }
    /// The same for a space with no door of its own: somebody comes into it at these places. They stay clear, and
    /// so does a way from there to everything else in it.
    pub fn room_from(&mut self, kind: &'static str, q: Rect, y: i32, top: i32, at: &[(i32, i32)]) {
        let was: Vec<State> = at.iter().map(|(x, z)| self.c.get(*x, y, *z)).collect();
        // (whoever furnishes a room knows to leave the foot of a ladder alone)
        at.iter().for_each(|(x, z)| self.c.put(*x, y, *z, st(LADDER, 0)));
        self.room(kind, q, y, top);
        at.iter().zip(was).for_each(|((x, z), s)| self.c.put(*x, y, *z, s));
    }
    /// Say what a space is for, without putting anything in it.
    pub fn place(&mut self, kind: &'static str, (x0, z0, x1, z1): Rect, y: i32) {
        self.c.rooms.push(Room { kind, x0, z0, x1, z1, y, unit: 0 });
    }

    // ---------------------------------------------------------------- doors, stairs, ways

    /// A door two blocks high, its foot at `y`, opening toward `dir`.
    pub fn door(&mut self, x: i32, y: i32, z: i32, dir: usize, d: Id) {
        self.c.put(x, y, z, st(d, dir as u16));
        self.c.put(x, y + 1, z, st(d, dir as u16 | 8));
    }
    /// The way in from the street. There is only ever one: the last one said.
    pub fn entry(&mut self, x: i32, z: i32) {
        self.c.marks.retain(|m| m.kind != MarkKind::Entry);
        self.c.mark(MarkKind::Entry, x, 1, z, N);
    }
    /// Stairs straight up toward `dir`: the first step at (x, y, z), `n` of them, `wide` across to the
    /// right of the climber, solid underneath, with headroom cleared above.
    pub fn flight(&mut self, (x, y, z): (i32, i32, i32), dir: usize, n: i32, wide: i32, m: Id, under: State) {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        for i in 0..n {
            for q in 0..wide {
                let (px, pz) = (x + dx * i + sx * q, z + dz * i + sz * q);
                self.c.put(px, y + i, pz, st(m, shape::STAIR + dir as u16));
                if under != KEEP {
                    for k in y..y + i {
                        self.c.put(px, k, pz, under);
                    }
                }
                for k in 1..=3 {
                    self.c.put(px, y + i + k, pz, AIR);
                }
            }
        }
    }
    /// A square stair winding up round a solid post (or an open well, if `post` is `KEEP`): the middle, half
    /// the width of the well, the floor it leaves from and the one it reaches. It turns clockwise from the
    /// north-west, one block wide, and says where it steps off and facing which way.
    pub fn winding(&mut self, (cx, cz): (i32, i32), half: i32, y0: i32, y1: i32, m: Id, post: State) -> (i32, i32, usize) {
        let r = half + 1;
        // the ring, corner by corner: east along the north side, south down the east, and so on
        let mut ring = vec![];
        for (sx, sz, d) in [(-r, -r, E), (r, -r, S), (r, r, W), (-r, r, N)] {
            for i in 0..2 * r {
                ring.push((cx + sx + DIR[d].0 * i, cz + sz + DIR[d].1 * i, d, i == 0));
            }
        }
        if post != KEEP {
            self.c.fill((cx - half, y0 + 1, cz - half), (cx + half, y1 + 3, cz + half), post);
        }
        let (mut y, mut i) = (y0 + 1, 0usize);
        let mut last = (cx - r, cz - r, E);
        while y <= y1 {
            let (x, z, d, corner) = ring[i % ring.len()];
            for k in 0..=3 {
                if self.c.get(x, y + k, z) != AIR {
                    self.c.put(x, y + k, z, AIR);
                }
            }
            if corner {
                // a landing to turn on, level with the last step
                if i > 0 {
                    self.c.put(x, y - 1, z, m);
                }
            } else {
                self.c.put(x, y, z, st(m, shape::STAIR + d as u16));
                self.c.soft(x, y - 1, z, st(m, shape::STAIR_TOP + (d as u16 + 2) % 4));
                y += 1;
            }
            last = (x, z, d);
            i += 1;
        }
        last
    }
    /// Stairs that turn back on themselves. The first flight climbs toward `dir` in the lane that starts at
    /// (x, z), the next comes back in the lane on the right of it, and there is a landing across both at each
    /// end: two wide and `run + 2` long. `run` steps to a flight, from the floor `y0` up to `y1`, which has to
    /// be a whole number of flights away. Says whether it arrives at the far end.
    pub fn switchback(&mut self, (x, z): (i32, i32), dir: usize, run: i32, y0: i32, y1: i32, m: Id, rail: Id) -> bool {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        let at = |i: i32, lane: i32| (x + dx * i + sx * lane, z + dz * i + sz * lane);
        let flights = (y1 - y0) / run;
        for i in 0..run + 2 {
            for lane in 0..2 {
                let (px, pz) = at(i, lane);
                self.c.fill((px, y0 + 1, pz), (px, y1 + 3, pz), AIR);
            }
        }
        let side = |lane: i32| if lane == 0 { (dir + 3) % 4 } else { (dir + 1) % 4 } as u16;
        for f in 0..flights {
            let (y, back) = (y0 + f * run, f % 2 == 1);
            let lane = back as i32;
            for i in 0..run {
                let (px, pz) = at(if back { run - i } else { 1 + i }, lane);
                self.c.put(px, y + 1 + i, pz, st(m, shape::STAIR + if back { (dir + 2) % 4 } else { dir } as u16));
                // closed underneath, so that it does not look like a drawing of a stair
                if i > 0 || f > 0 {
                    self.c.put(px, y + i, pz, st(m, shape::STAIR_TOP + if back { dir } else { (dir + 2) % 4 } as u16));
                }
                if rail != AIR {
                    self.c.put(px, y + 2 + i, pz, st(rail, shape::PLATE + side(lane)));
                }
            }
            let end = if back { 0 } else { run + 1 };
            for l in 0..2 {
                let (px, pz) = at(end, l);
                self.c.put(px, y + run, pz, m);
                if rail != AIR && f + 1 < flights {
                    // the corner of a landing is fenced on both its open sides
                    let far = if back { (dir + 2) % 4 } else { dir };
                    let (a, b) = (side(l), far as u16);
                    let corner = if (a + 1) % 4 == b { a } else { b };
                    self.c.put(px, y + run + 1, pz, st(rail, shape::PLATE_L + corner));
                }
            }
        }
        flights % 2 == 1
    }
    /// A ramp winding up round a middle in half steps, filling the ring from `r0` to `r1`: from the floor `y0`
    /// to the floor `y1`, up by `rise` (five or more) each time round. It sets out at the share `at` of the way
    /// round from the front and goes clockwise as a map would show it. `under` is what it stands on: one course
    /// of it, or solid down to the turn below with `solid`. Says at what share of the way round it arrives.
    #[allow(clippy::too_many_arguments)]
    pub fn spiral(&mut self, (cx, cz): (f32, f32), (r0, r1): (f32, f32), (y0, y1): (i32, i32), rise: f32, at: f32, m: Id, under: State, solid: bool) -> f32 {
        let turns = (y1 - y0) as f32 / rise;
        let r = r1.ceil() as i32 + 1;
        let (ix, iz) = (cx.round() as i32, cz.round() as i32);
        for n in 0..=turns.floor() as i32 {
            for z in iz - r..=iz + r {
                for x in ix - r..=ix + r {
                    let (dx, dz) = (x as f32 - cx, z as f32 - cz);
                    let q = dx.hypot(dz);
                    if q < r0 - 0.35 || q > r1 + 0.35 {
                        continue;
                    }
                    let t = (dx.atan2(-dz) / std::f32::consts::TAU - at).rem_euclid(1.0) + n as f32;
                    if t > turns + 0.02 {
                        continue;
                    }
                    // half blocks climbed so far, and the block the feet are on
                    let h = (t * rise * 2.0).round() as i32;
                    let y = y0 + 1 + h.div_euclid(2);
                    for k in 0..=3 {
                        self.c.put(x, y + k, z, AIR);
                    }
                    if h % 2 == 1 {
                        self.c.put(x, y, z, st(m, shape::SLAB));
                    }
                    let foot = if solid { y0 + 1 } else { y - 1 };
                    for k in foot..y {
                        self.c.put(x, k, z, if k == y - 1 && h % 2 == 0 { m } else { under });
                    }
                }
            }
        }
        (at + turns).rem_euclid(1.0)
    }
    /// A ladder on the face of whatever is on its `dir` side.
    pub fn ladder(&mut self, x: i32, z: i32, y0: i32, y1: i32, dir: usize) {
        for y in y0..=y1 {
            self.c.put(x, y, z, st(LADDER, dir as u16));
        }
    }
    /// A deck with a rail round it, open wherever something already stands at rail height.
    pub fn deck(&mut self, q: Rect, y: i32, m: State, rail: State) {
        self.floor(q, y, |_, _| m);
        self.rail(q, y + 1, rail);
    }
    pub fn rail(&mut self, (x0, z0, x1, z1): Rect, y: i32, rail: State) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if (x == x0 || x == x1 || z == z0 || z == z1) && self.free(x, y, z) {
                    self.c.put(x, y, z, rail);
                }
            }
        }
    }
    /// A gap in whatever is there: so many wide to the right of (x, z) and so many high from `y`.
    pub fn gap(&mut self, (x, y, z): (i32, i32, i32), dir: usize, wide: i32, high: i32) {
        let (sx, sz) = DIR[(dir + 1) % 4];
        for q in 0..wide {
            for k in 0..high {
                self.c.put(x + sx * q, y + k, z + sz * q, AIR);
            }
        }
    }

    /// A rail wherever the floor under one's feet at height `y` ends in the air. Where it is only a step down, or a
    /// stair begins, it stays open.
    pub fn verge(&mut self, (x0, z0, x1, z1): Rect, y: i32, m: Id) {
        let gone = |k: &Self, x: i32, h: i32, z: i32| match k.c.get(x, h, z) { AIR => true, KEEP => h > 0, _ => false };
        for z in z0..=z1 {
            for x in x0..=x1 {
                if gone(self, x, y - 1, z) || !self.free(x, y, z) {
                    continue;
                }
                let open: Vec<u16> = (0..4).filter(|d| (0..3).all(|q| gone(self, x + DIR[*d].0, y - q, z + DIR[*d].1))).map(|d| d as u16).collect();
                let s = match open[..] {
                    [d] => shape::PLATE + d,
                    [a, b, ..] if b == a + 1 => shape::PLATE_L + a,
                    [0, 3] => shape::PLATE_L + 3,
                    _ => continue,
                };
                self.c.put(x, y, z, st(m, s));
            }
        }
    }

    // ---------------------------------------------------------------- round things

    fn round(&mut self, cx: f32, cz: f32, r: f32, mut f: impl FnMut(&mut Canvas, i32, i32, f32)) {
        for z in (cz - r).floor() as i32..=(cz + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let q = (x as f32 - cx).hypot(z as f32 - cz);
                if q <= r + 0.35 {
                    f(&mut self.c, x, z, q);
                }
            }
        }
    }
    /// A round floor.
    pub fn disc(&mut self, cx: f32, cz: f32, r: f32, y: i32, m: State) {
        self.round(cx, cz, r, |c, x, z, _| c.put(x, y, z, m));
    }
    /// The part of a round floor further from the middle than `r0`.
    pub fn ring(&mut self, cx: f32, cz: f32, r0: f32, r1: f32, y: i32, m: State) {
        self.round(cx, cz, r1, |c, x, z, q| if q > r0 + 0.35 { c.put(x, y, z, m) });
    }
    /// A round wall one block thick, hollow, from `y0` to `y1`.
    pub fn drum(&mut self, cx: f32, cz: f32, r: f32, y0: i32, y1: i32, m: State) {
        self.round(cx, cz, r, |c, x, z, _| {
            let out = |a: i32, b: i32| (x as f32 + a as f32 - cx).hypot(z as f32 + b as f32 - cz) > r + 0.35;
            let edge = DIR.iter().any(|(a, b)| out(*a, *b));
            for y in y0..=y1 {
                c.put(x, y, z, if edge { m } else { AIR });
            }
        });
    }
    /// Something in every `n`th part of a round wall: windows, niches, lamps. `at` is where the first is,
    /// as a share of the way round from the front.
    pub fn about(&mut self, cx: f32, cz: f32, r: f32, n: i32, at: f32, mut f: impl FnMut(&mut Canvas, i32, i32, usize)) {
        for i in 0..n {
            let a = (i as f32 / n as f32 + at) * std::f32::consts::TAU;
            let (sx, sz) = (a.sin(), -a.cos());
            let (x, z) = ((cx + sx * r).round() as i32, (cz + sz * r).round() as i32);
            let d = if sx.abs() > sz.abs() { if sx > 0.0 { E } else { W } } else if sz > 0.0 { S } else { N };
            f(&mut self.c, x, z, d);
        }
    }
    /// A pointed roof on something round (or square, if `round` is nought).
    pub fn cone(&mut self, cx: f32, y: i32, cz: f32, r: f32, h: i32, round: f32, m: Id, tip: Option<State>) {
        self.c.turn(cx, y, cz, h, round, |k| r * (1.0 - k / h as f32).max(0.0), m, tip);
    }
    /// A dome, `h` high.
    pub fn dome(&mut self, cx: f32, y: i32, cz: f32, r: f32, h: i32, m: Id, tip: Option<State>) {
        self.c.turn(cx, y, cz, h, 1.0, |k| r * (1.0 - (k / h as f32).powi(2)).max(0.0).sqrt(), m, tip);
    }
    /// Any round solid: how wide it is at each height, from 0 to 1.
    pub fn turned(&mut self, cx: f32, y: i32, cz: f32, h: i32, m: Id, r: impl Fn(f32) -> f32) {
        self.c.turn(cx, y, cz, h, 1.0, |k| r(k / h as f32), m, None);
    }
    /// A skin laid in steps of half a block over whatever shape is asked for: thatch that swells, a hill, a wave, a
    /// tent. `h` is how high the top of it is over a column, if there is any of it there. (A straight roof is better
    /// as a `roof`, which has treads.)
    pub fn drape(&mut self, (x0, z0, x1, z1): Rect, m: Id, h: impl Fn(i32, i32) -> Option<f32>) {
        let at = |x: i32, z: i32| if x < x0 || z < z0 || x > x1 || z > z1 { None } else { h(x, z).map(|v| (v * 2.0).round() as i32) };
        for z in z0..=z1 {
            for x in x0..=x1 {
                let Some(t) = at(x, z) else { continue };
                let y = t.div_euclid(2);
                // down to the lowest beside it, or one would see in between the steps
                for k in DIR.iter().filter_map(|(a, b)| at(x + a, z + b)).fold(t, i32::min).div_euclid(2).min(y - 1)..y {
                    self.c.put(x, k, z, m);
                }
                if t & 1 == 1 {
                    self.c.put(x, y, z, st(m, shape::SLAB));
                }
            }
        }
    }
    /// A stair winding between two radii in steps of half a block, which can be taken any way one likes: from the floor
    /// `y0`, `from` so much of the way round from the front, up to the floor `y1`; `rise` blocks to a turn, sunwise if
    /// that is positive. Draw the floors first: it cuts its own way through them, and puts `rail` where there is a drop.
    #[allow(clippy::too_many_arguments)]
    pub fn snail(&mut self, (cx, cz): (f32, f32), (r0, r1): (f32, f32), (y0, y1): (i32, i32), from: f32, rise: f32, m: Id, rail: Id) {
        let on = |x: i32, z: i32| { let q = (x as f32 - cx).hypot(z as f32 - cz); q > r0 - 0.35 && q <= r1 + 0.35 };
        let (n, foot) = (r1.ceil() as i32 + 1, (y0 + 1) * 2);
        let mut treads = vec![];
        for z in cz as i32 - n..=cz as i32 + n {
            for x in cx as i32 - n..=cx as i32 + n {
                if !on(x, z) {
                    continue;
                }
                let turn = (x as f32 - cx).atan2(cz - z as f32) / std::f32::consts::TAU;
                let part = ((turn - from) * rise.signum()).rem_euclid(1.0);
                for lap in 0.. {
                    let up = ((part + lap as f32) * rise.abs() * 2.0).round() as i32;
                    if up > (y1 - y0) * 2 {
                        break;
                    }
                    treads.push((x, foot + up, z));
                }
            }
        }
        for (x, t, z) in &treads {
            // half a block, or a whole one; the same thickness either way
            let y = t.div_euclid(2);
            if *t > foot {
                if t & 1 == 1 {
                    self.c.put(*x, y - 1, *z, st(m, shape::SLAB_TOP));
                    self.c.put(*x, y, *z, st(m, shape::SLAB));
                } else {
                    self.c.put(*x, y - 1, *z, m);
                }
            }
            for k in 0..3 {
                self.c.put(*x, (t + 1).div_euclid(2) + k, *z, AIR);
            }
        }
        if rail == AIR {
            return;
        }
        for (x, t, z) in treads {
            let y = (t + 1).div_euclid(2);
            let open: Vec<u16> = (0..4).filter(|d| { let (a, b) = (x + DIR[*d].0, z + DIR[*d].1); !on(a, b) && (1..=2).all(|k| self.free(a, y - k, b)) && self.free(a, y, b) }).map(|d| d as u16).collect();
            match open[..] {
                [d] => self.c.put(x, y, z, st(rail, shape::PLATE + d)),
                [a, b] if (a + b) % 2 == 1 => self.c.put(x, y, z, st(rail, shape::PLATE_L + if (a, b) == (0, 3) { 3 } else { a })),
                _ => {}
            }
        }
    }
    /// A barrel vault a block thick, springing from `y` along both long sides, `rise` higher in the middle. `m` is told
    /// how far along it is and how far across, so that there can be ribs.
    pub fn barrel_vault(&mut self, (x0, z0, x1, z1): Rect, along_x: bool, y: i32, rise: f32, m: impl Fn(i32, i32) -> State) {
        let (span, long) = if along_x { (z1 - z0, x1 - x0) } else { (x1 - x0, z1 - z0) };
        let up = |c: i32| { let t = (c as f32 * 2.0 - span as f32) / (span as f32 + 1.0); (rise * (1.0 - t * t).max(0.0).sqrt()).round() as i32 };
        for c in 0..=span {
            let out = c.min(span - c) - 1;
            for k in (if out < 0 { 0 } else { up(out) + 1 }).min(up(c))..=up(c) {
                for i in 0..=long {
                    let (x, z) = if along_x { (x0 + i, z0 + c) } else { (x0 + c, z0 + i) };
                    self.c.put(x, y + k, z, m(i, c));
                }
            }
        }
    }
    /// The face of a clock on a wall that looks toward `dir`: its middle, its radius, what it is of, its edge, its hours.
    /// The `hands` go a block in front of it.
    pub fn dial(&mut self, (x, y, z): (i32, i32, i32), dir: usize, r: i32, face: State, rim: State, hours: State) {
        let (sx, sz) = DIR[(dir + 1) % 4];
        for a in -r..=r {
            for b in -r..=r {
                let q = (a as f32).hypot(b as f32);
                if q <= r as f32 + 0.35 {
                    self.c.put(x + sx * a, y + b, z + sz * a, if q > r as f32 - 0.65 { rim } else { face });
                }
            }
        }
        for h in (0..12).step_by(if r < 5 { 3 } else { 1 }) {
            let (a, q) = (h as f32 / 12.0 * std::f32::consts::TAU, r as f32 - 1.0);
            let (a, b) = ((a.sin() * q).round() as i32, (a.cos() * q).round() as i32);
            self.c.put(x + sx * a, y + b, z + sz * a, hours);
        }
    }

    // ---------------------------------------------------------------- sculpture

    /// Every block whose middle `f` says yes to, within a box.
    pub fn carve(&mut self, a: Vec3, b: Vec3, f: impl Fn(Vec3) -> bool, m: impl Fn(Vec3) -> State) {
        let (lo, hi) = (a.min(b).floor().as_ivec3(), a.max(b).ceil().as_ivec3());
        for y in lo.y.max(-self.c.below)..=hi.y.min(self.c.h - 1) {
            for z in lo.z.max(0)..=hi.z.min(self.d - 1) {
                for x in lo.x.max(0)..=hi.x.min(self.w - 1) {
                    let p = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
                    if f(p) {
                        self.c.put(x, y, z, m(p));
                    }
                }
            }
        }
    }
    /// A limb: round at both ends, as thick as `r0` at one and `r1` at the other.
    pub fn limb(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, m: State) {
        self.limb_of(a, b, r0, r1, |_| m);
    }
    pub fn limb_of(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, m: impl Fn(Vec3) -> State) {
        let r = r0.max(r1) + 1.0;
        let e = b - a;
        let l = e.length_squared().max(1e-6);
        self.carve(a.min(b) - r, a.max(b) + r, |p| { let t = ((p - a).dot(e) / l).clamp(0.0, 1.0); (p - a - e * t).length() <= r0 + (r1 - r0) * t }, m);
    }
    /// An egg: its middle, and how far it goes each way.
    pub fn ball(&mut self, at: Vec3, r: Vec3, m: State) {
        self.carve(at - r - 1.0, at + r + 1.0, |p| ((p - at) / r).length() <= 1.0, |_| m);
    }
    /// A smooth line through some points, as thick at each as it says: necks, tails, roots, ribs, cables.
    pub fn curve(&mut self, pts: &[(Vec3, f32)], m: State) {
        for (a, b) in along(pts) {
            self.limb(a.0, b.0, a.1, b.1, m);
        }
    }

    /// Anything smooth, drawn to half a block: `f` says how far a place is from the skin of it, less than
    /// nought inside, and every block takes whichever shape (whole, half, step, panel) fits best what is in
    /// it. What is as large as a house then looks carved and not stacked.
    pub fn sculpt(&mut self, a: Vec3, b: Vec3, f: impl Fn(Vec3) -> f32, m: impl Fn(Vec3) -> Id) {
        let edge = Vec3::new(self.w as f32, self.c.h as f32, self.d as f32) - 0.5;
        let (lo, hi) = (a.min(b).max(Vec3::new(0.0, -self.c.below as f32, 0.0)), a.max(b).min(edge));
        let c = &mut self.c;
        moulded(lo, hi, false, f, m, |x, y, z, s| if meta(s) == shape::CUBE || !c.is_solid(x, y, z) { c.put(x, y, z, s) });
    }
    /// Lumps pressed together until they have run into one another by `melt` blocks: figures, beasts, whatever
    /// has muscles. Each keeps its own colour up to the seam.
    pub fn model(&mut self, v: &[Lump], melt: f32) {
        self.model_as(v, melt, Vec3::ZERO, glam::Quat::IDENTITY);
    }
    /// The same, the whole of it turned about a place: what has fallen over, or looks to one side.
    pub fn model_as(&mut self, v: &[Lump], melt: f32, about: Vec3, turn: glam::Quat) {
        let (a, b) = span(v, melt);
        let (mut lo, mut hi) = (Vec3::splat(1e6), Vec3::splat(-1e6));
        for i in 0..8 {
            let q = about + turn * (Vec3::new(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z }) - about);
            (lo, hi) = (lo.min(q), hi.max(q));
        }
        let edge = Vec3::new(self.w as f32, self.c.h as f32, self.d as f32) - 0.5;
        let (lo, hi) = (lo.max(Vec3::new(0.0, -self.c.below as f32, 0.0)), hi.min(edge));
        let back = turn.inverse();
        let c = &mut self.c;
        moulded(lo, hi, true, |p| melted(v, melt, about + back * (p - about)), |p| skin(v, about + back * (p - about)), |x, y, z, s| if meta(s) == shape::CUBE || !c.is_solid(x, y, z) { c.put(x, y, z, s) });
    }
    /// An outline turned about a line: jars, horns, bells, domes with a waist. `at` is the middle of its foot;
    /// `axis` which way it stands, as in `mover` (1 is upright, 4 hangs down). `wall` thick if it is to be
    /// hollow, and then what was inside it is gone.
    pub fn lathe(&mut self, at: Vec3, axis: u8, line: &Line, wall: Option<f32>, m: impl Fn(Vec3) -> Id) {
        let (w, h) = (line.wide(), line.high());
        let u = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z][axis as usize % 6];
        let round = (Vec3::ONE - u.abs()) * w;
        let far = |p: Vec3| { let q = p - at; let y = q.dot(u); line.far((q - u * y).length(), y, !line.bare) };
        self.drawn((at - round).min(at + u * h - round), (at + round).max(at + u * h + round), far, |_| -9.0, wall, m);
    }
    /// An outline drawn out into a vault, along x or z, from one end `a` of the middle line of its floor to the
    /// other. It has no floor and no ends.
    pub fn vault(&mut self, a: Vec3, b: Vec3, line: &Line, wall: Option<f32>, m: impl Fn(Vec3) -> Id) {
        let along_x = (b.x - a.x).abs() > (b.z - a.z).abs();
        let side = if along_x { Vec3::Z } else { Vec3::X } * line.wide();
        let far = |p: Vec3| line.far(if along_x { p.z - a.z } else { p.x - a.x }.abs(), p.y - a.y, false);
        let (e0, e1) = if along_x { (a.x.min(b.x), a.x.max(b.x)) } else { (a.z.min(b.z), a.z.max(b.z)) };
        let ends = |p: Vec3| { let t = if along_x { p.x } else { p.z }; (e0 - t).max(t - e1) };
        self.drawn(a.min(b) - side, a.max(b) + side + Vec3::Y * line.high(), far, ends, wall, m);
    }
    fn drawn(&mut self, lo: Vec3, hi: Vec3, far: impl Fn(Vec3) -> f32, ends: impl Fn(Vec3) -> f32, wall: Option<f32>, m: impl Fn(Vec3) -> Id) {
        match wall {
            None => self.sculpt(lo, hi, |p| far(p).max(ends(p)), m),
            Some(t) => {
                self.carve(lo, hi, |p| far(p) < -t * 0.6 && ends(p) < 0.0, |_| AIR);
                self.sculpt(lo, hi, |p| { let q = far(p); q.max(-t - q).max(ends(p)) }, m);
            }
        }
    }

    // ---------------------------------------------------------------- posts, braces, trusses

    pub fn post(&mut self, x: i32, z: i32, y0: i32, y1: i32, m: State) {
        for y in y0..=y1 {
            self.c.put(x, y, z, m);
        }
    }
    /// A column with a foot and a head.
    pub fn column(&mut self, x: i32, z: i32, y0: i32, y1: i32, shaft: Id, trim: Id) {
        self.post(x, z, y0, y1, st(shaft, shape::POST));
        self.c.put(x, y0, z, trim);
        self.c.put(x, y1, z, trim);
    }
    /// A straight line of blocks between two places, however it slants.
    pub fn strut(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), m: State) {
        self.c.strut(a, b, m);
    }
    /// An upright panel of lattice: posts at both ends, rails, and crosses between, every `step` high.
    pub fn lattice(&mut self, a: (i32, i32), b: (i32, i32), y0: i32, y1: i32, step: i32, m: State) {
        self.post(a.0, a.1, y0, y1, m);
        self.post(b.0, b.1, y0, y1, m);
        let mut y = y0;
        while y < y1 {
            let t = (y + step).min(y1);
            self.c.strut((a.0, y, a.1), (b.0, t, b.1), m);
            self.c.strut((b.0, y, b.1), (a.0, t, a.1), m);
            self.c.strut((a.0, t, a.1), (b.0, t, b.1), m);
            y = t;
        }
    }
    /// A row of arches along x or z: from, to, how wide each opening is, how high they spring, what of.
    pub fn arcade(&mut self, a: (i32, i32), b: (i32, i32), y: i32, open: i32, high: i32, m: Id) {
        let along_x = a.1 == b.1;
        let len = if along_x { b.0 - a.0 } else { b.1 - a.1 };
        let half = (open + 1) / 2;
        for i in 0..=len {
            let (x, z) = if along_x { (a.0 + i, a.1) } else { (a.0, a.1 + i) };
            let k = i % (open + 1);
            let t = k.min(open + 1 - k);
            for q in 0..high {
                if k == 0 {
                    self.c.put(x, y + q, z, m);
                }
            }
            // the curve, in stairs and half blocks
            let up = high + (half as f32 * half as f32 - ((half - t) as f32).powi(2)).max(0.0).sqrt().round() as i32;
            for q in high..high + half + 2 {
                if k == 0 || q >= up {
                    let edge = k != 0 && q == up && t < half;
                    let lean = if along_x { if k < open + 1 - k { W } else { E } } else if k < open + 1 - k { N } else { S };
                    self.c.put(x, y + q, z, if edge { st(m, shape::STAIR_TOP + lean as u16) } else { m });
                }
            }
        }
    }
    /// A rope or a chain hanging between two places, sagging by so much, with something at every `n`th link.
    pub fn garland(&mut self, a: Vec3, b: Vec3, sag: f32, m: Id, n: i32, bob: State) {
        let len = (b - a).with_y(0.0).length().max(1.0);
        let steps = (len * 2.0) as i32;
        let x_way = (b.x - a.x).abs() >= (b.z - a.z).abs();
        let mut last = (i32::MIN, 0, 0);
        let mut k = 0;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
            let q = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
            if q == last || !self.free(q.0, q.1, q.2) {
                continue;
            }
            last = q;
            self.c.put(q.0, q.1, q.2, st(m, if x_way { shape::BEAM_X } else { shape::BEAM_Z }));
            k += 1;
            if n > 0 && k % n == 0 && bob != KEEP && self.free(q.0, q.1 - 1, q.2) {
                self.c.put(q.0, q.1 - 1, q.2, bob);
            }
        }
    }
    /// A lamp hanging on a chain from (x, y, z), `n` links down.
    pub fn hang(&mut self, x: i32, y: i32, z: i32, n: i32, lamp: State) {
        for k in 0..n {
            self.c.put(x, y - k, z, CHAIN);
        }
        self.c.put(x, y - n, z, lamp);
    }

    // ---------------------------------------------------------------- water, earth, green

    /// A pool sunk in the ground: the water's edge, its surface, how deep, and what lines it.
    pub fn pool(&mut self, (x0, z0, x1, z1): Rect, y: i32, deep: i32, m: State) {
        self.c.fill((x0 - 1, y - deep, z0 - 1), (x1 + 1, y, z1 + 1), m);
        self.c.fill((x0, y - deep + 1, z0), (x1, y, z1), WATER);
    }
    /// A tree of some kind, rooted on the block under (x, y, z). It grows round what is already there.
    pub fn tree(&mut self, t: Tree, x: i32, y: i32, z: i32) {
        let seed = self.r.next_u64();
        let c = &mut self.c;
        flora::grow(t, seed, false, &mut |dx, dy, dz, v| {
            let g = c.get(x + dx, y + dy, z + dz);
            let leaf = fast()[id(v) as usize].kind != Kind::Mat;
            if matches!(g, KEEP | AIR) && !(leaf && dy < 3) || !leaf && g != KEEP && fast()[id(g) as usize].kind == Kind::Leaves {
                c.put(x + dx, y + dy, z + dz, v);
            }
        });
    }
    /// The trees these people plant.
    pub fn native(&mut self) -> Tree {
        let v: &[Tree] = match self.o.culture {
            HEARTH => &[Tree::Oak, Tree::Birch, Tree::GreatOak],
            CROWN => &[Tree::Oak, Tree::Cypress, Tree::Birch],
            METRO => &[Tree::Birch, Tree::Oak],
            KURO => &[Tree::Cherry, Tree::Birch],
            GRAU => &[Tree::Maple, Tree::Dead, Tree::DarkOak],
            YUKI => &[Tree::Cherry, Tree::Cherry, Tree::Pine, Tree::Maple],
            DEEP => &[Tree::Spruce, Tree::Pine],
            SALT => &[Tree::Palm, Tree::Oak],
            _ => &[Tree::Palm, Tree::Olive, Tree::Cypress],
        };
        v[self.r.below(v.len())]
    }
    /// Flowers and grass here and there on open ground.
    pub fn meadow(&mut self, (x0, z0, x1, z1): Rect, y: i32, thick: f32, of: &[Id]) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if self.free(x, y, z) && self.free(x, y + 1, z) && self.r.chance(thick) {
                    let g = self.c.get(x, y - 1, z);
                    if g == KEEP || fast()[id(g) as usize].flags & f::SOIL != 0 {
                        let m = of[self.r.below(of.len())];
                        self.c.put(x, y, z, m);
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- furniture and benches

    /// A piece of furniture: its bottom centre, in blocks, and which way it faces in quarter turns.
    pub fn prop(&mut self, k: u16, x: f32, y: f32, z: f32, dir: f32) {
        let seed = self.r.next_u64() as u32;
        self.c.prop(k, x, y, z, dir, self.o.culture, self.o.tier, seed);
    }
    /// A bench somebody works at, facing `dir` (they stand on that side of it).
    pub fn bench(&mut self, b: Id, x: i32, y: i32, z: i32, dir: usize) {
        self.c.put(x, y, z, st(b, dir as u16 | (self.o.culture as u16) << 2));
    }
    /// Where somebody would stand to be seen.
    pub fn focus(&mut self, x: i32, y: i32, z: i32, dir: usize) {
        self.c.mark(MarkKind::Focus, x, y, z, dir);
    }
    pub fn smoke(&mut self, x: i32, y: i32, z: i32) {
        self.c.mark(MarkKind::Smoke, x, y, z, 0);
    }
    /// Where the painted sign with the name of the place goes, facing `dir`.
    pub fn sign(&mut self, x: i32, y: i32, z: i32, dir: usize) {
        self.c.marks.retain(|m| m.kind != MarkKind::Sign);
        self.c.mark(MarkKind::Sign, x, y, z, dir);
    }
    /// A word in blocks five high, its middle at `x`, read from the `dir` side.
    pub fn word(&mut self, t: &str, x: i32, y: i32, z: i32, dir: usize, m: State) {
        face::letters::write(&mut self.c, t, x, y, z, dir, m, None);
    }
    /// The word the people of the street expect on a place of this kind, if there is one.
    pub fn trade_word(&self) -> Option<&'static str> {
        face::letters::word(crate::civ::arch::kin(self.o.arch))
    }
    /// A table somebody has laid: what kind, its middle, how far it is turned; a seat on each of these sides of it (as they
    /// are before it is turned), and what stands on it.
    #[allow(clippy::too_many_arguments)]
    pub fn laid(&mut self, table: u16, x: f32, y: f32, z: f32, turn: f32, seat: u16, sides: &[usize], on: &[u16]) {
        let size = crate::world::props::DEFS[table as usize].size.map(|v| v / 32.0);
        self.prop(table, x, y, z, turn);
        let (s, c) = (turn * std::f32::consts::FRAC_PI_2).sin_cos();
        let spin = |a: f32, b: f32| (x + a * c - b * s, z + a * s + b * c);
        for d in sides {
            let far = if d % 2 == 0 { size[2] } else { size[0] } * 0.5 + 0.34;
            let (px, pz) = spin(DIR[*d].0 as f32 * far, DIR[*d].1 as f32 * far);
            self.prop(seat, px, y, pz, (*d as f32 + 2.0 + turn) % 4.0);
        }
        for (i, t) in on.iter().enumerate() {
            let a = if on.len() == 1 { 0.0 } else { (i as f32 / (on.len() - 1) as f32 - 0.5) * (size[0] - 0.4) };
            let (px, pz) = spin(a, if i % 2 == 0 { 0.12 } else { -0.12 } * size[2]);
            let r = self.r.f32() * 4.0;
            self.prop(*t, px, y + size[1], pz, r);
        }
    }

    // ---------------------------------------------------------------- what moves

    /// A part that moves: its still point, how, and the blocks of it, counted from the one the still point
    /// is in.
    pub fn mover(&mut self, at: Vec3, motion: Motion, b: Vec<([i16; 3], State)>) {
        self.c.movers.push(Mover { at: at.into(), motion, b, props: vec![], works: false });
    }
    /// A toothed wheel standing on edge, facing along `axis` (0 or 2), or lying flat (1).
    pub fn gear(&mut self, at: Vec3, r: i32, axis: u8, rate: f32, m: Id, hub: Id) {
        let mut b = vec![];
        let teeth = (r * 2 + 4).max(8);
        for a in -r - 1..=r + 1 {
            for c in -r - 1..=r + 1 {
                let q = (a as f32).hypot(c as f32);
                let ang = (c as f32).atan2(a as f32) / std::f32::consts::TAU;
                let tooth = q > r as f32 + 0.35 && q < r as f32 + 1.35 && (ang * teeth as f32).rem_euclid(1.0) < 0.5;
                let rim = q <= r as f32 + 0.35 && q > r as f32 - 1.2;
                let spoke = q <= r as f32 && (a == 0 || c == 0 || r > 4 && a.abs() == c.abs());
                let s = if q < 1.2 { hub } else if rim || tooth || spoke { m } else { continue };
                let p = match axis { 0 => [0, a as i16, c as i16], 1 => [a as i16, 0, c as i16], _ => [a as i16, c as i16, 0] };
                b.push((p, s));
            }
        }
        self.mover(at, Motion::Spin { axis, rate }, b);
    }
    /// The two hands of a clock on a dial facing `dir`, this long. The dial is somebody else's.
    pub fn hands(&mut self, at: Vec3, dir: usize, long: i32, m: Id) {
        for (minutes, l) in [(true, long), (false, (long * 2 / 3).max(1))] {
            // clockwise as it is seen from in front
            let axis = match dir { N => 2, S => 5, E => 3, _ => 0 };
            let b = (0..=l).map(|k| ([0, k as i16, 0], st(m, shape::THIN))).collect();
            self.mover(at, Motion::Hand { axis, minutes }, b);
        }
    }
    /// The same with furniture on it: what, where from the still point, and which way it faces.
    pub fn carry(&mut self, at: Vec3, motion: Motion, b: Vec<([i16; 3], State)>, with: &[(u16, [f32; 3], f32)]) {
        let props = with
            .iter()
            .map(|(kind, pos, dir)| crate::world::props::Prop { id: 0, kind: *kind, pos: *pos, yaw: -dir * std::f32::consts::FRAC_PI_2, culture: self.o.culture, tier: self.o.tier, seed: self.r.next_u64() as u32, fill: 1.0, owner: 0 })
            .collect();
        self.c.movers.push(Mover { at: at.into(), motion, b, props, works: false });
    }
    /// Arms about a hub, standing across `axis` (0 or 2): how many, where the cloth on them begins and how long they are,
    /// how wide it is to one side of the spar. Sails, fans, the hammers of a watch.
    #[allow(clippy::too_many_arguments)]
    pub fn arms(&mut self, at: Vec3, axis: u8, n: i32, (near, long): (f32, f32), wide: f32, motion: Motion, spar: Id, cloth: Id) {
        let e = (long + wide).ceil() as i32 + 1;
        let side = if axis == 0 { W } else { N } as u16;
        let mut b = vec![];
        for a in -e..=e {
            for c in -e..=e {
                let best = (0..n).filter_map(|i| {
                    let (s, q) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                    // along the arm, and off to the side of it
                    let (u, v) = (a as f32 * s + c as f32 * q, a as f32 * q - c as f32 * s);
                    if u < -0.5 || u > long + 0.3 { None } else if v.abs() <= 0.55 { Some((0, spar)) } else if u >= near && v > 0.0 && v <= wide + 0.5 { Some((1, if (u - near).rem_euclid(3.0) < 0.7 || v > wide - 0.5 { spar } else { cloth })) } else { None }
                }).min();
                let Some((k, m)) = best else { continue };
                let s = if a.abs().max(c.abs()) <= 1 { m } else { st(m, if k == 0 { shape::PANEL } else { shape::PLATE } + side) };
                b.push((if axis == 0 { [0, c as i16, a as i16] } else { [a as i16, c as i16, 0] }, s));
            }
        }
        self.mover(at, motion, b);
    }
    /// A wheel for water to push at: two rims so far apart, spokes, and boards between.
    pub fn paddles(&mut self, at: Vec3, axis: u8, r: i32, wide: i32, rate: f32, m: Id, board: Id) {
        let n = r * 3;
        let mut b = vec![];
        for a in -r..=r {
            for c in -r..=r {
                let q = (a as f32).hypot(c as f32);
                if q > r as f32 + 0.35 {
                    continue;
                }
                let turn = (c as f32).atan2(a as f32) / std::f32::consts::TAU;
                let rim = q > r as f32 - 0.75;
                let paddle = q > r as f32 - 1.6 && (turn * n as f32).rem_euclid(1.0) < 0.55;
                for w in 0..wide {
                    let end = w == 0 || w == wide - 1;
                    let s = if end && rim || q < 0.8 { m } else if paddle { board } else if end && (a == 0 || c == 0) { st(m, if axis == 0 { if a == 0 { shape::POST } else { shape::BEAM_Z } } else if a == 0 { shape::POST } else { shape::BEAM_X }) } else { continue };
                    let w = (w - wide / 2) as i16;
                    b.push((if axis == 0 { [w, c as i16, a as i16] } else { [a as i16, c as i16, w] }, s));
                }
            }
        }
        self.mover(at, Motion::Spin { axis, rate }, b);
    }

    // ---------------------------------------------------------------- hollow things of any shape

    /// A shell round any shape there is: `inside` says which blocks belong to it, `m` what its skin is made of
    /// there. What lies behind the skin is air. The bottom is left open: lay a floor.
    pub fn hull(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), inside: impl Fn(i32, i32, i32) -> bool, m: impl Fn(i32, i32, i32) -> State) {
        for y in a.1..=b.1 {
            for z in a.2..=b.2 {
                for x in a.0..=b.0 {
                    if inside(x, y, z) {
                        let skin = DIR.iter().any(|(p, q)| !inside(x + p, y, z + q)) || y == b.1 || !inside(x, y + 1, z) || y > a.1 && !inside(x, y - 1, z);
                        self.c.put(x, y, z, if skin { m(x, y, z) } else { AIR });
                    }
                }
            }
        }
    }
    /// A floor in something hollow: wherever there is air at that height within the rectangle.
    pub fn level(&mut self, (x0, z0, x1, z1): Rect, y: i32, m: State) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if self.c.get(x, y, z) == AIR {
                    self.c.put(x, y, z, m);
                }
            }
        }
    }
    /// A stair up the outside of something square, clockwise from its north-west corner: the middle, half the
    /// width of what it goes round, the floor it leaves and the height it may reach, how long the landing at each
    /// corner is (three, for a door at the end of it). Says where a door could be: the wall beside the last step
    /// of each landing, its foot, and which way it would open.
    #[allow(clippy::too_many_arguments)]
    pub fn round_stair(&mut self, (cx, cz): (i32, i32), half: i32, y0: i32, y1: i32, flat: i32, m: Id, rail: Id) -> Vec<(i32, i32, i32, usize)> {
        let r = half + 1;
        let mut doors = vec![];
        let mut y = y0;
        'up: loop {
            for (sx, sz, d) in [(-r, -r, E), (r, -r, S), (r, r, W), (-r, r, N)] {
                let ((dx, dz), out) = (DIR[d], (d + 3) % 4);
                let inward = DIR[(d + 1) % 4];
                for i in 0..2 * r {
                    let (x, z) = (cx + sx + dx * i, cz + sz + dz * i);
                    for k in 1..=3 {
                        self.c.put(x, y + k, z, AIR);
                    }
                    if i < flat {
                        if y > y0 {
                            self.c.put(x, y, z, m);
                            self.c.soft(x, y - 1, z, st(m, shape::STAIR_TOP + (d as u16 + 1) % 4));
                            let v = if i == 0 { shape::PLATE_L + ((d + 2) % 4) as u16 } else { shape::PLATE + out as u16 };
                            self.c.put(x, y + 1, z, st(rail, v));
                        }
                        if i == flat - 1 {
                            doors.push((x + inward.0, y + 1, z + inward.1, out));
                        }
                    } else {
                        if y >= y1 {
                            break 'up;
                        }
                        self.c.put(x, y + 1, z, st(m, shape::STAIR + d as u16));
                        self.c.soft(x, y, z, st(m, shape::STAIR_TOP + (d as u16 + 2) % 4));
                        self.c.put(x, y + 2, z, st(rail, shape::PLATE + out as u16));
                        self.c.put(x, y + 4, z, AIR);
                        y += 1;
                    }
                }
                if y >= y1 && flat >= 2 * r {
                    break 'up;
                }
            }
        }
        doors
    }
    /// A trumpet: a tube along a smooth line, `r0` thick, that opens at its far end into a mouth `r1` wide. One can
    /// look into it.
    pub fn horn(&mut self, pts: &[Vec3], r0: f32, r1: f32, m: Id, lip: Id) {
        let line: Vec<(Vec3, f32)> = pts.iter().map(|q| (*q, 0.0)).collect();
        let bits = along(&line);
        let n = bits.len() as f32;
        for (i, (a, b)) in bits.iter().enumerate() {
            let dir = (b.0 - a.0).normalize_or_zero();
            for q in 0..6 {
                let t = (i as f32 + q as f32 / 6.0) / n;
                let (at, r) = (a.0.lerp(b.0, q as f32 / 6.0), r0 + (r1 - r0) * ((t - 0.45).max(0.0) / 0.55).powf(2.2));
                let last = t > 1.0 - 0.75 / n;
                self.carve(at - r - 1.0, at + r + 1.0, |p| { let e = p - at; e.dot(dir).abs() <= 0.55 && (e - dir * e.dot(dir)).length() <= r + 0.1 }, |p| {
                    let e = p - at;
                    let q = (e - dir * e.dot(dir)).length();
                    if q < r - 0.95 && r > 1.5 { if t > 0.72 { KEEP } else { BASALT } } else if last { lip } else { m }
                });
            }
        }
    }
    /// Take the steps out of something sculpted: where two of its faces meet in a corner that is open to the
    /// weather, half a block of the same is laid into it. Nothing indoors is touched.
    pub fn soften(&mut self, a: (i32, i32, i32), b: (i32, i32, i32)) {
        let mut put = vec![];
        let hard = |c: &Canvas, x: i32, y: i32, z: i32| { let g = c.get(x, y, z); g != KEEP && full_opaque(g) && fast()[id(g) as usize].kind == Kind::Mat && fast()[id(g) as usize].flags & f::GLOW == 0 };
        for y in a.1..=b.1 {
            for z in a.2..=b.2 {
                for x in a.0..=b.0 {
                    if !self.c.inside(x, y, z) || self.c.get(x, y, z) != KEEP {
                        continue;
                    }
                    let by: Vec<usize> = (0..4).filter(|d| hard(&self.c, x + DIR[*d].0, y, z + DIR[*d].1)).collect();
                    // (a corner of it only comes near, or it goes round one)
                    let (d, by) = match by[..] {
                        [d] => (d, DIR[d]),
                        [p, q] if (p + q) % 2 == 1 => (p, DIR[p]),
                        [] => match [(1, -1), (1, 1), (-1, 1), (-1, -1)].into_iter().find(|(p, q)| hard(&self.c, x + p, y, z + q)) { Some(q) => (if q.1 < 0 { N } else { S }, q), None => continue },
                        _ => continue,
                    };
                    let (up, down) = (hard(&self.c, x, y + 1, z), hard(&self.c, x, y - 1, z));
                    if up != down {
                        let m = id(self.c.get(x + by.0, y, z + by.1));
                        put.push((x, y, z, st(m, if down { shape::STAIR } else { shape::STAIR_TOP } + d as u16)));
                    }
                }
            }
        }
        for (x, y, z, s) in put {
            self.c.put(x, y, z, s);
        }
    }
    /// A stair that goes round and round between two radii: from the floor `y0` up to the floor `y1`, `per`
    /// higher with every turn, clockwise from `at` (a share of the way round from the front), half a step at
    /// a time. For the inside of a drum, or the outside of a tower.
    #[allow(clippy::too_many_arguments)]
    pub fn helix(&mut self, (cx, cz): (f32, f32), (r0, r1): (f32, f32), (y0, y1): (i32, i32), per: f32, at: f32, m: Id, under: State) {
        self.round(cx, cz, r1, |c, x, z, q| {
            if q <= r0 + 0.35 {
                return;
            }
            let turn = ((x as f32 - cx).atan2(cz - z as f32) / std::f32::consts::TAU - at).rem_euclid(1.0);
            for n in 0.. {
                let h = ((turn + n as f32) * per * 2.0).floor() as i32;
                if h > (y1 - y0) * 2 {
                    break;
                }
                let y = y0 + 1 + h / 2;
                for k in 0..=3 {
                    c.put(x, y + k, z, AIR);
                }
                if h % 2 == 1 {
                    c.put(x, y, z, st(m, shape::SLAB));
                    if under != KEEP {
                        c.put(x, y - 1, z, under);
                    }
                } else {
                    c.put(x, y - 1, z, m);
                }
            }
        });
    }
    /// A table somebody has set, along x or across it: what kind, its middle, what people sit on down both sides of
    /// it, and what there is to eat.
    #[allow(clippy::too_many_arguments)]
    pub fn supper(&mut self, table: u16, x: f32, y: f32, z: f32, along_x: bool, seat: u16, on: &[u16]) {
        let [l, h, w] = props::DEFS[table as usize].size.map(|s| s / 32.0);
        self.prop(table, x, y, z, if along_x { 0.0 } else { 1.0 });
        let at = |a: f32, b: f32| if along_x { (x + a, z + b) } else { (x - b, z + a) };
        let n = l.round().max(1.0) as i32;
        for i in 0..n {
            let a = ((i as f32 + 0.5) / n as f32 - 0.5) * l;
            for (side, dir) in [(-1.0, 2.0), (1.0, 0.0)] {
                let (px, pz) = at(a, side * (w * 0.5 + 0.40));
                self.prop(seat, px, y, pz, if along_x { dir } else { dir + 1.0 });
            }
        }
        for (i, t) in on.iter().enumerate() {
            let (px, pz) = at(((i as f32 + 0.5) / on.len() as f32 - 0.5) * (l - 0.2), if i % 2 == 0 { -0.18 } else { 0.18 });
            let turn = self.r.f32() * 4.0;
            self.prop(*t, px, y + h, pz, turn);
        }
    }
    /// Paper, panelling or tiles on the inside of the walls of a space, a finger thick. After it is furnished.
    pub fn paper(&mut self, (x0, z0, x1, z1): Rect, y0: i32, y1: i32, m: Id) {
        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    if self.c.get(x, y, z) != AIR {
                        continue;
                    }
                    let by: Vec<usize> = (0..4).filter(|d| self.c.is_solid(x + DIR[*d].0, y, z + DIR[*d].1)).collect();
                    let v = match by[..] {
                        [p, q, ..] if (p + q) % 2 == 1 => shape::PLATE_L + if (p, q) == (0, 3) { 3 } else { p as u16 },
                        [d, ..] => shape::PLATE + d as u16,
                        [] => continue,
                    };
                    self.c.put(x, y, z, st(m, v));
                }
            }
        }
    }
    /// A wheel with boards or buckets on it, standing on edge: its still point, how far out, how many blocks wide,
    /// which way the axle lies (0 or 2), turns a second. For water to push, or to dig with.
    #[allow(clippy::too_many_arguments)]
    pub fn bucket_wheel(&mut self, at: Vec3, r: i32, wide: i32, axis: u8, rate: f32, m: Id, board: State) {
        let mut b = vec![];
        let n = (r * 2).max(8);
        for w in 0..wide {
            let w0 = w - wide / 2;
            for a in -r - 1..=r + 1 {
                for c in -r - 1..=r + 1 {
                    let q = (a as f32).hypot(c as f32);
                    let turn = ((c as f32).atan2(a as f32) / std::f32::consts::TAU * n as f32).rem_euclid(1.0);
                    let face = w == 0 || w == wide - 1;
                    let s = if q < 0.8 { m } else if q > r as f32 - 0.6 && q <= r as f32 + 0.4 && face { m } else if q > r as f32 - 0.6 && q < r as f32 + 1.3 && (turn < 0.34 || turn > 0.9) { board } else if q <= r as f32 && face && (a == 0 || c == 0 || r > 4 && a.abs() == c.abs()) { m } else { continue };
                    b.push((if axis == 0 { [w0 as i16, a as i16, c as i16] } else { [a as i16, c as i16, w0 as i16] }, s));
                }
            }
        }
        self.mover(at, Motion::Spin { axis, rate }, b);
    }

    /// A flame half so wide, standing on its wick and leaning about.
    pub fn flame(&mut self, at: Vec3, r: i16) {
        let mut b = vec![];
        let h = r * 3 + 1;
        for y in 0..=h {
            let q = outline(&[(0.0, 0.3), (0.3, 1.0), (0.55, 0.8), (1.0, 0.0)], y as f32 / h as f32) * r as f32;
            for x in -r..=r {
                for z in -r..=r {
                    let l = (x as f32).hypot(z as f32);
                    if l <= q + 0.3 {
                        b.push(([x, y, z], if l > q - 0.6 { FIRE } else { LAMP_WARM }));
                    }
                }
            }
        }
        let (every, late) = (self.r.range(2.3, 3.6), self.r.f32());
        self.mover(at, Motion::Swing { axis: 2, far: 0.07, every, late }, b);
    }
    /// A rail wherever the floor at this height ends over a drop: round the hole a stair comes up by, along a broken
    /// edge. Where the stair itself arrives it stays open.
    pub fn brink(&mut self, (x0, z0, x1, z1): Rect, y: i32, rail: State) {
        let mut put = vec![];
        for z in z0..=z1 {
            for x in x0..=x1 {
                let drop = |(a, b): &(i32, i32)| self.free(x + a, y, z + b) && self.free(x + a, y - 1, z + b) && self.free(x + a, y + 1, z + b);
                if full_opaque(self.c.get(x, y, z)) && self.free(x, y + 1, z) && self.free(x, y + 2, z) && DIR.iter().any(drop) {
                    put.push((x, z));
                }
            }
        }
        for (x, z) in put {
            self.c.put(x, y + 1, z, rail);
        }
    }

    /// The same where there is no room for posts: thin, on the edge of the floor itself.
    pub fn hem(&mut self, (x0, z0, x1, z1): Rect, y: i32, rail: Id) {
        let mut put = vec![];
        for z in z0..=z1 {
            for x in x0..=x1 {
                let g = self.c.get(x, y, z);
                if g == KEEP || meta(g) & 31 != shape::CUBE || !matches!(fast()[id(g) as usize].kind, Kind::Mat | Kind::Glass) || !self.free(x, y + 1, z) {
                    continue;
                }
                let by: Vec<usize> = (0..4).filter(|d| { let (a, b) = (x + DIR[*d].0, z + DIR[*d].1); (-1..=1).all(|q| self.free(a, y + q, b)) }).collect();
                match by[..] {
                    [p, q, ..] if (p + q) % 2 == 1 => put.push((x, z, shape::PLATE_L + if (p, q) == (0, 3) { 3 } else { p as u16 })),
                    [p, ..] => put.push((x, z, shape::PLATE + p as u16)),
                    [] => {}
                }
            }
        }
        for (x, z, v) in put {
            self.c.put(x, y + 1, z, st(rail, v));
        }
    }

    /// A row of cells, `wide` clear and a wall between one and the next: a door in the bars of each, a straw bed with its head
    /// to the far wall, a bucket. The rectangle is all of it, the bars standing on its edge toward `dir`; what is left over at the
    /// end goes to the last one. Says where each of them is.
    pub fn cells(&mut self, (x0, z0, x1, z1): Rect, (y, top): (i32, i32), dir: usize, wide: i32, wall: State) -> Vec<Rect> {
        let along_x = dir % 2 == 0;
        let (a0, a1) = if along_x { (x0, x1) } else { (z0, z1) };
        // the line of the bars, the first and the last row behind them
        let (bars, near, far) = match dir { N => (z0, z0 + 1, z1), S => (z1, z1 - 1, z0), W => (x0, x0 + 1, x1), _ => (x1, x1 - 1, x0) };
        let at = |a: i32, b: i32| if along_x { (a, b) } else { (b, a) };
        let n = ((a1 - a0 + 2) / (wide + 1)).max(1);
        let mut v = vec![];
        for i in 0..n {
            let (p, q) = (a0 + i * (wide + 1), if i == n - 1 { a1 } else { a0 + i * (wide + 1) + wide - 1 });
            for a in p..=q {
                for b in near.min(far)..=near.max(far) {
                    let (x, z) = at(a, b);
                    self.c.fill((x, y, z), (x, top - 1, z), AIR);
                }
                let (x, z) = at(a, bars);
                self.c.fill((x, y, z), (x, top - 1, z), st(BARS, shape::PANE));
            }
            if i < n - 1 {
                for b in near.min(far).min(bars)..=near.max(far).max(bars) {
                    let (x, z) = at(q + 1, b);
                    self.c.fill((x, y, z), (x, top - 1, z), wall);
                }
            }
            let (dx, dz) = at((p + q) / 2, bars);
            self.door(dx, y, dz, dir, DOOR_BARS);
            // the bed lies along the wall on the left, going in, and the bucket stands as far from it as it can
            let (bx, bz) = at(p, far);
            let (px, pz) = match dir { N => (bx as f32 + 0.5, z1 as f32), S => (bx as f32 + 0.5, z0 as f32 + 1.0), W => (x1 as f32, bz as f32 + 0.5), _ => (x0 as f32 + 1.0, bz as f32 + 0.5) };
            let (x, z) = at(q, far);
            // (whatever the town can afford, this is not where it went)
            for (t, x, z, turn) in [(if self.o.tier == 0 { props::p::COT } else { props::p::BED }, px, pz, dir as f32), (props::p::BUCKET, x as f32 + 0.5, z as f32 + 0.5, 0.0)] {
                let seed = self.r.next_u64() as u32;
                self.c.prop(t, x, y as f32, z, turn, self.o.culture, 0, seed);
            }
            let ((ax, az), (cx, cz)) = (at(p, near.min(far)), at(q, near.max(far)));
            v.push((ax, az, cx, cz));
            self.place("cell", (ax, az, cx, cz), y);
        }
        v
    }

    // ---------------------------------------------------------------- knowing oneself

    pub fn culture(&self) -> u8 {
        self.o.culture
    }
    pub fn name(&self) -> &'static str {
        ARCHES[self.o.arch as usize].name
    }
}

/// A line through some points `(how far along, how much)`, read off somewhere between: the outline of a bell,
/// a hat, a coffin.
pub fn outline(p: &[(f32, f32)], t: f32) -> f32 {
    let k = p.iter().position(|q| q.0 >= t).unwrap_or(p.len() - 1);
    if k == 0 {
        return p[0].1;
    }
    let (a, b) = (p[k - 1], p[k]);
    a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0)
}

/// How far out a place is, if one goes by eight sides instead of round: for `hull`, instead of a radius.
pub fn oct(x: f32, z: f32) -> f32 {
    x.abs().max(z.abs()).max((x.abs() + z.abs()) * 0.7072)
}

/// A bell hanging by its crown from the still point, for something that swings: half the width of its mouth,
/// what it is cast in, and its tongue, if nobody has taken it out.
pub fn bell(r: i32, m: Id, tongue: Option<Id>) -> Vec<([i16; 3], State)> {
    let h = r * 2;
    let mut b = vec![([0, 0, 0], st(DARK_OAK, shape::BEAM_X))];
    for y in 0..=h {
        let t = y as f32 / h as f32;
        let q = r as f32 * (0.44 + 0.24 * (t * 1.7).min(1.0) + 0.32 * t.powi(5));
        for x in -r..=r {
            for z in -r..=r {
                let l = (x as f32).hypot(z as f32);
                if l <= q + 0.3 && (y == 0 || l > q - 0.75) {
                    b.push(([x as i16, -1 - y as i16, z as i16], m));
                }
            }
        }
    }
    if let Some(t) = tongue {
        b.extend((2..=h as i16 + 1).map(|y| ([0, -1 - y, 0], st(t, if y > h as i16 - 1 { shape::POST } else { shape::THIN }))));
    }
    b
}

/// Birds on the wing, for something that turns about an upright axis: where each is as a share of the way
/// round, how far out, how high.
pub fn birds(at: &[(f32, f32, i16)], m: Id) -> Vec<([i16; 3], State)> {
    let mut b = vec![];
    for (turn, r, y) in at {
        let a = turn * std::f32::consts::TAU;
        let (x, z) = ((a.sin() * r).round() as i16, (-a.cos() * r).round() as i16);
        // it flies along the ring, and its wings lie across it
        let along_x = a.cos().abs() > a.sin().abs();
        b.push(([x, *y, z], st(m, if along_x { shape::BEAM_X } else { shape::BEAM_Z })));
        for q in [-1i16, 1] {
            b.push((if along_x { [x, *y, z + q] } else { [x + q, *y, z] }, st(m, shape::SLAB)));
            b.push((if along_x { [x, *y, z + 2 * q] } else { [x + 2 * q, *y, z] }, st(m, shape::CEIL)));
        }
    }
    b
}

/// A lump of something to model with (`Work::model`): a limb, an egg, or a block with its edges worn off.
#[derive(Clone, Copy)]
pub struct Lump {
    a: Vec3,
    b: Vec3,
    r: Vec3,
    kind: u8,
    m: Id,
}
impl Lump {
    /// Round at both ends, as thick as `r0` at one and `r1` at the other.
    pub fn limb(a: Vec3, b: Vec3, r0: f32, r1: f32, m: Id) -> Lump {
        Lump { a, b, r: Vec3::new(r0, r1, 0.0), kind: 0, m }
    }
    pub fn egg(at: Vec3, r: Vec3, m: Id) -> Lump {
        Lump { a: at, b: at, r, kind: 1, m }
    }
    /// From corner to corner, `worn` off every edge.
    pub fn block(lo: Vec3, hi: Vec3, worn: f32, m: Id) -> Lump {
        Lump { a: lo, b: hi, r: Vec3::splat(worn), kind: 2, m }
    }
    fn span(&self) -> (Vec3, Vec3) {
        let r = match self.kind { 0 => Vec3::splat(self.r.x.max(self.r.y)), 1 => self.r, _ => Vec3::ZERO } + 1.0;
        (self.a.min(self.b) - r, self.a.max(self.b) + r)
    }
    /// How far a place is from the skin of it.
    fn far(&self, p: Vec3) -> f32 {
        match self.kind {
            0 => {
                let e = self.b - self.a;
                let t = ((p - self.a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0);
                (p - self.a - e * t).length() - self.r.x - (self.r.y - self.r.x) * t
            }
            1 => {
                let q = (p - self.a) / self.r;
                let k = q.length();
                k * (k - 1.0) / (q / self.r).length().max(1e-4)
            }
            _ => {
                let half = (self.b - self.a) * 0.5 - self.r.x;
                let q = (p - (self.a + self.b) * 0.5).abs() - half;
                q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - self.r.x
            }
        }
    }
}

/// How far round about some lumps one has to look.
fn span(v: &[Lump], melt: f32) -> (Vec3, Vec3) {
    v.iter().fold((Vec3::splat(1e6), Vec3::splat(-1e6)), |(a, b), l| { let (p, q) = l.span(); (a.min(p - melt * 0.5), b.max(q + melt * 0.5)) })
}
/// How far a place is from the skin of lumps that have run together.
fn melted(v: &[Lump], melt: f32, p: Vec3) -> f32 {
    v.iter().fold(1e6, |a, l| {
        let b = l.far(p);
        let h = (melt - (a - b).abs()).max(0.0) / melt.max(1e-3);
        a.min(b) - h * h * melt * 0.25
    })
}
fn skin(v: &[Lump], p: Vec3) -> Id {
    v.iter().map(|l| (l.far(p), l.m)).fold((f32::MAX, AIR), |a, b| if b.0 < a.0 { b } else { a }).1
}
/// The same as `sculpt`, for a part that moves: its blocks, counted from the one the still point is in, whose
/// middle is at (0.5, 0.5, 0.5).
pub fn cast(a: Vec3, b: Vec3, f: impl Fn(Vec3) -> f32, m: impl Fn(Vec3) -> Id) -> Vec<([i16; 3], State)> {
    let mut v = vec![];
    moulded(a, b, false, f, m, |x, y, z, s| v.push(([x as i16, y as i16, z as i16], s)));
    v
}
/// Lumps run together (`Work::model`), for a part that moves.
pub fn cast_model(v: &[Lump], melt: f32) -> Vec<([i16; 3], State)> {
    let (lo, hi) = span(v, melt);
    cast(lo, hi, |p| melted(v, melt, p), |p| skin(v, p))
}
/// Every block of something smooth, and the shape it takes. `true` if `f` really is a distance, or never more:
/// then what is far from the skin is settled four blocks at a time.
fn moulded(a: Vec3, b: Vec3, sure: bool, f: impl Fn(Vec3) -> f32, m: impl Fn(Vec3) -> Id, mut put: impl FnMut(i32, i32, i32, State)) {
    let (lo, hi) = (a.min(b).floor().as_ivec3(), a.max(b).ceil().as_ivec3());
    const LUMP: usize = 4;
    for by in (lo.y..hi.y).step_by(LUMP) {
        for bz in (lo.z..hi.z).step_by(LUMP) {
            for bx in (lo.x..hi.x).step_by(LUMP) {
                if sure && f(Vec3::new(bx as f32, by as f32, bz as f32) + LUMP as f32 * 0.5) > LUMP as f32 * 0.87 + 0.6 {
                    continue;
                }
                for y in by..(by + LUMP as i32).min(hi.y) {
                    for z in bz..(bz + LUMP as i32).min(hi.z) {
                        for x in bx..(bx + LUMP as i32).min(hi.x) {
                            let p = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
                            let far = f(p);
                            if far > 1.0 {
                                continue;
                            }
                            let form = if far < -1.0 { Some(shape::CUBE) } else {
                                // which eighths of the block are inside: bit 0 east, bit 1 south, bit 2 up
                                let part = |i: i32, k: i32| if i >> k & 1 == 1 { 0.25 } else { -0.25 };
                                fitting((0..8).filter(|i| f(p + Vec3::new(part(*i, 0), part(*i, 2), part(*i, 1))) < 0.0).fold(0u8, |w, i| w | 1 << i))
                            };
                            if let Some(form) = form {
                                put(x, y, z, st(m(p), form));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A smooth line through some points as lumps to model with, as thick at each as it says.
pub fn lumps(pts: &[(Vec3, f32)], m: Id) -> impl Iterator<Item = Lump> {
    along(pts).into_iter().map(move |(a, b)| Lump::limb(a.0, b.0, a.1, b.1, m))
}

/// An outline from the foot up: how far out it is at each height. To be turned (`lathe`) or drawn out
/// (`vault`), or asked.
#[derive(Clone)]
pub struct Line {
    p: Vec<(f32, f32)>,
    /// no lid on it, no floor under it
    open: bool,
    bare: bool,
}
impl Line {
    /// Through these points, rounded.
    pub fn new(p: &[(f32, f32)]) -> Line {
        let v: Vec<(Vec3, f32)> = p.iter().map(|q| (Vec3::new(q.0, q.1, 0.0), 0.0)).collect();
        let mut out = vec![p[0]];
        for (_, b) in along(&v) {
            // (never folded back on itself)
            let y = b.0.y.max(out[out.len() - 1].1 + 0.01);
            out.push((b.0.x.max(0.0), y));
        }
        Line { p: out, open: false, bare: false }
    }
    pub fn open(mut self) -> Line {
        self.open = true;
        self
    }
    /// For what stands on a floor of its own.
    pub fn bare(mut self) -> Line {
        self.bare = true;
        self
    }
    pub fn wide(&self) -> f32 {
        self.p.iter().fold(0.0, |a, q| a.max(q.0))
    }
    pub fn high(&self) -> f32 {
        self.p[self.p.len() - 1].1
    }
    /// How far out it is at a height.
    pub fn at(&self, y: f32) -> f32 {
        let k = self.p.partition_point(|q| q.1 <= y).clamp(1, self.p.len() - 1);
        let (a, b) = (self.p[k - 1], self.p[k]);
        a.0 + (b.0 - a.0) * ((y - a.1) / (b.1 - a.1)).clamp(0.0, 1.0)
    }
    /// How far a place is from the line, less than nought inside. With or without a floor to it.
    pub fn far(&self, x: f32, y: f32, floor: bool) -> f32 {
        let (first, last) = (self.p[0], self.p[self.p.len() - 1]);
        let to = |a: (f32, f32), b: (f32, f32)| {
            let (ex, ey, px, py) = (b.0 - a.0, b.1 - a.1, x - a.0, y - a.1);
            let t = ((px * ex + py * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
            (px - ex * t).hypot(py - ey * t)
        };
        let mut d = self.p.windows(2).map(|w| to(w[0], w[1])).fold(f32::MAX, f32::min);
        if floor {
            d = d.min(to((0.0, first.1), first));
        }
        if !self.open {
            d = d.min(to((0.0, last.1), last));
        }
        if y > first.1 && y < last.1 && x < self.at(y) { -d } else { d }
    }
}

/// The shape that fits best the eighths of a block that are to be filled (see `sculpt`), or nothing.
fn fitting(w: u8) -> Option<u16> {
    // the half of a level that lies on each side: N E S W
    const SIDE: [u8; 4] = [0b0011, 0b1010, 0b1100, 0b0101];
    let whole = [(0xFF, shape::CUBE), (0x0F, shape::SLAB), (0xF0, shape::SLAB_TOP)].into_iter();
    let part = (0..4u16).flat_map(|d| { let s = SIDE[d as usize]; [(0x0F | s << 4, shape::STAIR + d), (0xF0 | s, shape::STAIR_TOP + d), (s | s << 4, shape::PANEL + d)] });
    let (c, form) = whole.chain(part).min_by_key(|(c, _)| (c ^ w).count_ones())?;
    ((c ^ w).count_ones() < w.count_ones()).then_some(form)
}

fn wash(i: Id) -> crate::color::Rgb {
    tex::mean(fast()[i as usize].layers[1])
}

/// Pieces of a smooth curve through some points, each with a thickness.
fn along(pts: &[(Vec3, f32)]) -> Vec<((Vec3, f32), (Vec3, f32))> {
    let at = |i: i32| pts[i.clamp(0, pts.len() as i32 - 1) as usize];
    let mut out = vec![];
    for i in 0..pts.len() as i32 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let n = ((c.0 - b.0).length() / 2.0).ceil().max(1.0) as i32;
        let f = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            let p = 0.5 * (2.0 * b.0 + (c.0 - a.0) * t + (2.0 * a.0 - 5.0 * b.0 + 4.0 * c.0 - d.0) * t2 + (3.0 * b.0 - a.0 - 3.0 * c.0 + d.0) * t3);
            (p, b.1 + (c.1 - b.1) * t)
        };
        for k in 0..n {
            out.push((f(k as f32 / n as f32), f((k + 1) as f32 / n as f32)));
        }
    }
    out
}
