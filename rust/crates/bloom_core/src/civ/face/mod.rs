//! Faces: how each people dresses its walls.
//!
//! `shell.rs` raises plain walls, divides them into stretches and hands each stretch to its people. What
//! a people does with one is in its own file here. Everybody works with the same few tools (`Wall`), in
//! layers: the wall itself, where the glass is, one block in front of it for piers, arches and sills, and
//! two for cornices, balconies and awnings. A window that lies behind its piers has a shadow, and a
//! shadow is most of what makes a facade.
//!
//! Each people has a handful of families of building, and a street, a quarter or a village may favour one
//! (`Order::look`), so that two towns of the same people do not look the same.

use super::arch::*;
use super::canvas::*;
use super::shell::{self, Front, Run, Shell};
use super::style::*;
use crate::rng::Rng;
use crate::world::block::*;

pub mod badge;
pub mod crown;
pub mod deep;
pub mod grau;
pub mod hearth;
pub mod kuro;
pub mod letters;
pub mod metro;
pub mod ossu;
pub mod salt;
pub mod yuki;

/// How many families a people has. `Order::look` counts from one; nought leaves it to the building.
pub fn families(culture: u8) -> &'static [&'static str] {
    match culture {
        CROWN => crown::FAMILIES,
        HEARTH => hearth::FAMILIES,
        METRO => metro::FAMILIES,
        KURO => kuro::FAMILIES,
        GRAU => grau::FAMILIES,
        YUKI => yuki::FAMILIES,
        DEEP => deep::FAMILIES,
        SALT => salt::FAMILIES,
        OSSU => ossu::FAMILIES,
        _ => &["plain"],
    }
}

/// Settle what family a building belongs to and what that means for its materials.
pub fn kit(s: &mut Style, look: u8, r: &mut Rng) {
    let n = families(s.culture).len();
    let want = if look > 0 { Some((look as usize - 1) % n) } else { None };
    match s.culture {
        CROWN => crown::kit(s, want, r),
        HEARTH => hearth::kit(s, want, r),
        METRO => metro::kit(s, want, r),
        KURO => kuro::kit(s, want, r),
        GRAU => grau::kit(s, want, r),
        YUKI => yuki::kit(s, want, r),
        DEEP => deep::kit(s, want, r),
        SALT => salt::kit(s, want, r),
        OSSU => ossu::kit(s, want, r),
        _ => {}
    }
}

/// Dress one stretch of wall. False if this people has no hand of its own yet.
pub fn dress(w: &mut Wall, r: &mut Rng) -> bool {
    match w.s.culture {
        CROWN => crown::wall(w, r),
        HEARTH => hearth::wall(w, r),
        METRO => metro::wall(w, r),
        KURO => kuro::wall(w, r),
        GRAU => grau::wall(w, r),
        YUKI => yuki::wall(w, r),
        DEEP => deep::wall(w, r),
        SALT => salt::wall(w, r),
        OSSU => ossu::wall(w, r),
        _ => return false,
    }
    true
}

/// How far off the ground a building of this kind stands, if its people have reasons.
pub fn lift(s: &Style, front: Front) -> i32 {
    if s.culture == SALT && s.fam == salt::STILTS && matches!(front, Front::House | Front::Shop) { 3 } else { 0 }
}

/// What goes on once the roofs are up: dormers, crests, letters, stacks, and the badge of the trade.
pub fn crown_it(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    match sh.st.culture {
        CROWN => crown::top(c, sh, arch, r),
        HEARTH => hearth::top(c, sh, arch, r),
        METRO => metro::top(c, sh, arch, r),
        KURO => kuro::top(c, sh, arch, r),
        GRAU => grau::top(c, sh, arch, r),
        YUKI => yuki::top(c, sh, arch, r),
        DEEP => deep::top(c, sh, arch, r),
        SALT => salt::top(c, sh, arch, r),
        OSSU => ossu::top(c, sh, arch, r),
        _ => {}
    }
    badge::wear(c, sh, arch, r);
}

/// One stretch of wall, one storey high, and what one needs to dress it.
pub struct Wall<'a> {
    pub c: &'a mut Canvas,
    pub sh: &'a mut Shell,
    pub s: Style,
    pub q: Run,
    /// the floor block of this storey, and of the next
    pub y: i32,
    pub top: i32,
    /// nothing of the building stands above this stretch
    pub last: bool,
    /// where one comes in from the street
    pub front: bool,
    pub arch: u16,
}

impl Wall<'_> {
    pub fn len(&self) -> i32 {
        self.q.len
    }
    /// Clear height.
    pub fn ch(&self) -> i32 {
        self.top - self.y - 1
    }
    /// Facing that looks into the wall: for panels, plates and awnings hung on it.
    pub fn inward(&self) -> u16 {
        ((self.q.dir + 2) % 4) as u16
    }
    /// Facing along the wall, toward higher or lower numbers.
    pub fn along(&self, up: bool) -> u16 {
        (match (self.q.dir % 2 == 0, up) { (true, true) => E, (true, false) => W, (false, true) => S, _ => N }) as u16
    }
    pub fn spot(&self, i: i32, k: i32, far: i32) -> (i32, i32, i32) {
        let (x, z) = self.q.at(i);
        let (dx, dz) = self.q.out();
        (x + dx * far, self.y + k, z + dz * far)
    }
    /// Is there open air in front here, and not some other part of the same building?
    pub fn free(&self, i: i32, k: i32, far: i32) -> bool {
        let (x, y, z) = self.spot(i, k, far);
        let f = if self.y + k >= self.top { self.q.f + 1 } else { self.q.f };
        !self.sh.mask(f, x, z) && !(self.y + k == self.top && self.sh.mask(self.q.f, x, z)) && matches!(self.c.get(x, y, z), KEEP | AIR)
    }
    /// In the wall itself. `k` counts from the floor block, so 1 is where the feet are.
    pub fn set(&mut self, i: i32, k: i32, v: State) {
        let (x, y, z) = self.spot(i, k, 0);
        self.c.put(x, y, z, v);
    }
    /// In front of the wall, wherever there is nothing yet.
    pub fn out(&mut self, i: i32, k: i32, far: i32, v: State) {
        if self.free(i, k, far) {
            let (x, y, z) = self.spot(i, k, far);
            self.c.put(x, y, z, v);
        }
    }
    /// In front of the wall, whatever is there.
    pub fn over(&mut self, i: i32, k: i32, far: i32, v: State) {
        let (x, y, z) = self.spot(i, k, far);
        if !self.sh.mask(self.q.f, x, z) {
            self.c.put(x, y, z, v);
        }
    }
    /// Half a block against the wall; an eighth; a stair with its back to the wall, upright or hanging.
    pub fn panel(&mut self, i: i32, k: i32, m: Id) {
        let v = st(m, shape::PANEL + self.inward());
        self.out(i, k, 1, v);
    }
    pub fn plate(&mut self, i: i32, k: i32, m: Id) {
        let v = st(m, shape::PLATE + self.inward());
        self.out(i, k, 1, v);
    }
    pub fn hood(&mut self, i: i32, k: i32, far: i32, m: Id) {
        let v = st(m, shape::STAIR + self.inward());
        self.out(i, k, far, v);
    }
    pub fn corbel(&mut self, i: i32, k: i32, far: i32, m: Id) {
        let v = st(m, shape::STAIR_TOP + self.inward());
        self.out(i, k, far, v);
    }
    /// Does the wall simply end at this end of the stretch, with nothing going on round the corner?
    pub fn turns(&self, high: bool) -> bool {
        let i = if high { self.len() } else { -1 };
        let (x, _, z) = self.spot(i, 1, 0);
        let (x1, _, z1) = self.spot(i, 1, 1);
        let side = if high { self.along(true) } else { self.along(false) } as usize;
        !self.sh.mask(self.q.f, x, z) && !self.sh.mask(self.q.f, x1, z1) && !self.sh.attached[side]
    }
    /// The stretch with its corners, where they turn: everything that goes round the building uses this.
    pub fn round(&self) -> std::ops::RangeInclusive<i32> {
        (if self.turns(false) { -1 } else { 0 })..=(if self.turns(true) { self.len() } else { self.len() - 1 })
    }

    /// Windows `w` wide with at least `pier` between and beside them, mirrored about the middle.
    pub fn bays(&self, w: i32, pier: i32) -> Vec<(i32, i32)> {
        let l = self.len();
        let w = w.min(l - 2).max(1);
        if l < w + 2 {
            return vec![];
        }
        let n = ((l - pier) / (w + pier)).max(1);
        // what is left over goes to the ends first, then between
        let spare = l - n * w;
        let gap = if n > 1 { (spare / (n + 1)).max(pier.min(spare / (n + 1).max(1)).max(1)) } else { 0 };
        let side = (l - n * w - (n - 1) * gap) / 2;
        let odd = (l - n * w - (n - 1) * gap) % 2;
        (0..n)
            .map(|k| {
                let a = side + k * (w + gap) + if odd == 1 && k * 2 >= n && n % 2 == 0 { 1 } else { 0 };
                (a, a + w - 1)
            })
            .filter(|b| b.0 >= 1 && b.1 <= l - 2)
            .collect()
    }
    /// Glass in the wall from `a` to `b`, `lo` to `hi`.
    pub fn glaze(&mut self, (a, b): (i32, i32), lo: i32, hi: i32, g: State) {
        for i in a..=b {
            for k in lo..=hi {
                self.set(i, k, g);
            }
        }
    }
    /// The two upper corners of an opening rounded off, one block in front of the wall.
    pub fn arch(&mut self, (a, b): (i32, i32), k: i32, m: Id) {
        if b <= a {
            let v = st(m, shape::SLAB_TOP);
            self.out(a, k, 1, v);
            return;
        }
        let (l, r) = (st(m, shape::STAIR_TOP + self.along(false)), st(m, shape::STAIR_TOP + self.along(true)));
        self.out(a, k, 1, l);
        self.out(b, k, 1, r);
        for i in a + 1..b {
            let v = st(m, shape::SLAB_TOP);
            self.out(i, k, 1, v);
        }
    }
    /// A striped awning over an opening, `deep` blocks out.
    pub fn awning(&mut self, (a, b): (i32, i32), k: i32, deep: i32, m: Id) {
        for i in a..=b {
            self.hood(i, k, 1, m);
            if deep > 1 {
                self.hood(i, k - 1, 2, m);
            }
        }
    }
    /// A slab with a rail round it, from `a` to `b`, `deep` out.
    pub fn balcony(&mut self, (a, b): (i32, i32), k: i32, deep: i32, slab: State, rail: State) {
        for far in 1..=deep {
            for i in a..=b {
                self.over(i, k, far, slab);
                let edge = far == deep || i == a || i == b;
                for h in 1..=2 {
                    self.over(i, k + h, far, if h == 1 && edge { rail } else { AIR });
                }
            }
        }
        for i in [a, b, (a + b) / 2] {
            // something has to hold it up
            self.corbel(i, k - 1, 1, id(slab));
        }
    }
    /// Take away whatever stands in front of the wall here.
    pub fn clear(&mut self, (a, b): (i32, i32), lo: i32, hi: i32, far: i32) {
        for i in a..=b {
            for k in lo..=hi {
                for f in 1..=far {
                    let (x, _, z) = self.spot(i, k, f);
                    if !self.sh.mask(self.q.f, x, z) {
                        self.over(i, k, f, AIR);
                    }
                }
            }
        }
    }
    /// The way in: one leaf or two, with steps down to the ground.
    pub fn door(&mut self, i: i32, two: bool, d: Id, r: &mut Rng) {
        for j in if two { vec![i - 1, i] } else { vec![i] } {
            let (x, y, z) = self.spot(j, 0, 0);
            shell::door(self.c, self.sh, x, y, z, self.q.dir, d, r);
        }
    }
    /// A lamp of the people's own kind on the wall.
    pub fn lamp(&mut self, i: i32, k: i32) {
        let l = self.s.lamp;
        if fast()[id(l) as usize].kind == Kind::Lantern {
            self.out(i, k, 1, l);
        } else {
            self.plate(i, k, id(l));
        }
    }
    /// Where the name will be written.
    pub fn sign(&mut self, i: i32, k: i32, far: i32) {
        let (x, y, z) = self.spot(i, k, far);
        self.c.mark(MarkKind::Sign, x, y, z, self.q.dir);
    }
    /// A skin of masonry one block in front of the wall, open where the windows are.
    pub fn skin(&mut self, b: &[(i32, i32)], sill: i32, head: i32, m: impl Fn(i32, i32) -> State) {
        let ch = self.ch();
        let inside = |i: i32| b.iter().any(|q| i >= q.0 && i <= q.1);
        let foot = if self.q.f == 0 { -self.y } else { 0 };
        for i in self.round() {
            for k in foot..=ch {
                if !(inside(i) && k >= sill && k <= head) {
                    let v = m(i, k);
                    if v != KEEP {
                        self.out(i, k, 1, v);
                    }
                }
            }
        }
    }
    /// The great cornice that closes a stone front at the top, and the balustrade on it.
    pub fn cornice(&mut self, dentil: Id, m: Id, balus: Option<Id>) {
        let k = self.ch() + 1;
        for i in self.round() {
            self.out(i, k, 1, dentil);
            self.corbel(i, k, 2, m);
            self.out(i, k + 1, 1, st(m, shape::SLAB));
            self.out(i, k + 1, 2, st(m, shape::SLAB));
            if let Some(b) = balus {
                self.over(i, k + 1, 1, if i.rem_euclid(5) == 2 { m } else { b });
            }
        }
        for i in [-1, self.len()] {
            // the turned corner of the overhang
            if self.round().contains(&i) {
                let j = if i < 0 { -2 } else { i + 1 };
                self.out(j, k, 2, st(m, shape::SLAB_TOP));
                self.out(j, k + 1, 2, st(m, shape::SLAB));
            }
        }
    }
    /// A course of one thing right round the building at height `k`.
    pub fn band(&mut self, k: i32, far: i32, v: State) {
        for i in self.round() {
            self.out(i, k, far, v);
        }
    }
    /// Plain wall between here and there, inside and out, and room for a door in the middle of it.
    pub fn doorway(&mut self, (a, b): (i32, i32), m: Id, far: i32) {
        let ch = self.ch();
        for i in a - 1..=b + 1 {
            for k in 1..=ch {
                self.set(i, k, if (a..=b).contains(&i) && k <= 2 { AIR } else { m });
            }
        }
        self.clear((a - 1, b + 1), 1, 3, far);
    }
    pub fn kind(&self) -> &'static Arch {
        &ARCHES[self.arch as usize]
    }
    /// Sells something over a counter, or sets a table for people.
    pub fn trades(&self) -> bool {
        self.sh.front == Front::Shop
    }
}

/// Highest block of a column of the drawing.
pub fn peak(c: &Canvas, x: i32, z: i32) -> Option<i32> {
    (0..c.h).rev().find(|y| !matches!(c.get(x, *y, z), KEEP | AIR))
}

/// Where something may stand on top of a roof: half tiles are made whole under it, so that it does not float.
pub fn seat(c: &mut Canvas, x: i32, z: i32) -> Option<i32> {
    let p = peak(c, x, z)?;
    let v = c.get(x, p, z);
    if meta(v) & 31 == shape::SLAB && fast()[id(v) as usize].kind == Kind::Mat {
        c.put(x, p, z, id(v));
    }
    Some(p + 1)
}

/// A window standing up out of a roof, over the outer wall at `(x, z)`, looking toward `dir`: `wide` is 1
/// or 3 across, the glass `tall` high, and its foot at `y`.
#[allow(clippy::too_many_arguments)]
pub fn dormer(c: &mut Canvas, x: i32, y: i32, z: i32, dir: usize, wide: i32, tall: i32, wall: Id, roof: Id, glass: State, gable: bool) {
    let (dx, dz) = DIR[dir];
    let (ax, az) = if dx == 0 { (1, 0) } else { (0, 1) };
    let (lo, hi) = if dx == 0 { (W as u16, E as u16) } else { (N as u16, S as u16) };
    let half = wide / 2 + 1;
    // it runs back into the slope until the slope has swallowed it
    for back in 0..9 {
        let (cx, cz) = (x - dx * back, z - dz * back);
        if back > 0 && peak(c, cx, cz).is_some_and(|p| p > y + tall + 1) {
            break;
        }
        for a in -half..=half {
            let (px, pz) = (cx + ax * a, cz + az * a);
            for k in 0..tall {
                let side = a.abs() == half;
                if back == 0 {
                    c.put(px, y + k, pz, if side { wall } else { glass });
                } else if side {
                    if peak(c, px, pz).is_none_or(|p| p < y + k) {
                        c.put(px, y + k, pz, wall);
                    }
                }
            }
            // its own small roof
            let top = y + tall;
            if gable {
                let up = half - a.abs();
                for k in 0..up {
                    c.put(px, top + k, pz, if back == 0 { wall } else { roof });
                }
                c.put(px, top + up, pz, if a == 0 { st(roof, shape::SLAB) } else { st(roof, shape::STAIR + if a < 0 { hi } else { lo }) });
            } else {
                c.put(px, top, pz, if back == 0 { st(roof, shape::STAIR + ((dir + 2) % 4) as u16) } else { roof });
            }
        }
    }
}
