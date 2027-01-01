//! Walls, windows and roofs.
//!
//! A building is a set of overlapping wings. Storey by storey the outline of their
//! union becomes walls; every straight stretch of wall is divided into bays and
//! dressed the way its culture dresses a facade; then each wing gets its roof and
//! the roofs are merged where they meet.

use super::canvas::*;
use super::style::*;
use crate::rng::Rng;
use crate::world::block::*;

/// Room left around the walls for eaves, steps, balconies and buttresses.
pub const MARGIN: i32 = 3;

#[derive(Clone, Copy, Debug)]
pub struct Wing {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    /// first storey, and one past the last
    pub from: i32,
    pub to: i32,
    pub roof: Roof,
    /// corners cut off by this much
    pub cut: i32,
    pub round: bool,
    /// one room from its floor to its roof, however many storeys that is beside it
    pub open: bool,
    /// its own rooms, below and above, where a building is made of parts that are for different things (`Shell::grand`)
    pub what: (&'static str, &'static str),
}
impl Wing {
    pub fn new(x0: i32, z0: i32, x1: i32, z1: i32, to: i32, roof: Roof) -> Wing {
        Wing { x0, z0, x1, z1, from: 0, to, roof, cut: 0, round: false, open: false, what: ("", "") }
    }
    pub fn covers(&self, x: i32, z: i32) -> bool {
        if x < self.x0 || x > self.x1 || z < self.z0 || z > self.z1 {
            return false;
        }
        if self.round {
            let (cx, cz) = ((self.x0 + self.x1) as f32 * 0.5, (self.z0 + self.z1) as f32 * 0.5);
            let (rx, rz) = ((self.x1 - self.x0) as f32 * 0.5 + 0.35, (self.z1 - self.z0) as f32 * 0.5 + 0.35);
            return ((x as f32 - cx) / rx).powi(2) + ((z as f32 - cz) / rz).powi(2) <= 1.0;
        }
        if self.cut > 0 {
            let (a, b) = ((x - self.x0).min(self.x1 - x), (z - self.z0).min(self.z1 - z));
            return a + b >= self.cut;
        }
        true
    }
    pub fn size(&self) -> (i32, i32) {
        (self.x1 - self.x0 + 1, self.z1 - self.z0 + 1)
    }
}

/// What the street side is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Front {
    House,
    /// Display windows either side of the door, awning and sign.
    Shop,
    /// Steps, columns, double doors.
    Grand,
    /// A wide opening closed by nothing: smithies, stables, sheds.
    Open,
    /// Tall doors a cart or an engine fits through.
    Bay,
    /// A door and little else.
    Blank,
}

pub struct Shell {
    pub st: Style,
    pub wings: Vec<Wing>,
    /// height of each storey's floor block; one more than there are storeys
    pub ys: Vec<i32>,
    /// sides that touch a neighbour: N E S W
    pub attached: [bool; 4],
    pub front: Front,
    /// line the inside of outer walls with the interior finish
    pub lined: bool,
    /// skip windows: vaults, prisons, engine halls
    pub sealed: bool,
    pub doors: Vec<(i32, i32, usize)>,
    /// glass laid into the facade, so furniture can keep clear of it
    pub special_glass: Option<Id>,
    pub back_door: bool,
    /// a painted board over an otherwise ordinary door
    pub board: bool,
    pub arch: u16,
    /// what a window is bricked up with if a stove has to stand before it: nobody did that in houses from before (`guild`)
    pub mend: Option<Id>,
    /// it is made of parts with a wall between every two of them, and each has rooms of its own (`guild::grand`)
    pub grand: bool,
}

impl Shell {
    pub fn new(st: Style, wings: Vec<Wing>, ys: Vec<i32>, front: Front) -> Shell {
        Shell { st, wings, ys, attached: [false; 4], front, lined: true, sealed: false, doors: vec![], special_glass: None, back_door: true, board: false, arch: 0, mend: None, grand: false }
    }
    pub fn storeys(&self) -> i32 {
        self.ys.len() as i32 - 1
    }
    pub fn mask(&self, f: i32, x: i32, z: i32) -> bool {
        self.wings.iter().any(|w| w.from <= f && f < w.to && w.covers(x, z))
    }
    /// Is there nothing there on that storey but the air in a high room?
    pub fn hollow(&self, f: i32, x: i32, z: i32) -> bool {
        self.grand && self.wings.iter().any(|w| w.open && w.from < f && f < w.to && x > w.x0 && x < w.x1 && z > w.z0 && z < w.z1)
    }
    pub fn boundary(&self, f: i32, x: i32, z: i32) -> bool {
        self.mask(f, x, z) && DIR.iter().any(|(a, b)| !self.mask(f, x + a, z + b))
    }
}

/// A straight stretch of outer wall.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub x: i32,
    pub z: i32,
    pub dir: usize,
    pub len: i32,
    pub f: i32,
}
impl Run {
    pub fn at(&self, i: i32) -> (i32, i32) {
        if self.dir % 2 == 0 { (self.x + i, self.z) } else { (self.x, self.z + i) }
    }
    pub fn out(&self) -> (i32, i32) {
        DIR[self.dir]
    }
}

fn runs(sh: &Shell, w: i32, d: i32, f: i32) -> Vec<Run> {
    let mut v = vec![];
    for dir in 0..4usize {
        let (dx, dz) = DIR[dir];
        let on = |x: i32, z: i32| sh.mask(f, x, z) && !sh.mask(f, x + dx, z + dz);
        let (outer, inner) = if dir % 2 == 0 { (d, w) } else { (w, d) };
        for a in 0..outer {
            let mut start = None;
            for b in 0..=inner {
                let (x, z) = if dir % 2 == 0 { (b, a) } else { (a, b) };
                let hit = b < inner && on(x, z);
                match (hit, start) {
                    (true, None) => start = Some(b),
                    (false, Some(s)) => {
                        let (x, z) = if dir % 2 == 0 { (s, a) } else { (a, s) };
                        v.push(Run { x, z, dir, len: b - s, f });
                        start = None;
                    }
                    _ => {}
                }
            }
        }
    }
    v
}

/// Window index for each cell of a wall, or -1. Symmetric about the middle.
fn bays(len: i32, w: i32, gap: i32, inset: i32) -> Vec<i32> {
    let mut v = vec![-1; len.max(0) as usize];
    let room = len - inset * 2;
    if room < 1 {
        return v;
    }
    let w = w.min(room);
    let n = ((room + gap) / (w + gap)).max(1);
    let total = n * w + (n - 1) * gap;
    let start = inset + (room - total) / 2;
    // an odd leftover goes to the middle gap so both halves still mirror
    let slack = (room - total) % 2;
    for k in 0..n {
        let shift = if slack == 1 && k * 2 >= n && n % 2 == 0 { 1 } else { 0 };
        for i in 0..w {
            let p = start + k * (w + gap) + i + shift;
            if (0..len).contains(&p) {
                v[p as usize] = k;
            }
        }
    }
    v
}

fn into_wall(dir: usize) -> u16 {
    ((dir + 2) % 4) as u16
}

pub fn raise(c: &mut Canvas, sh: &mut Shell, r: &mut Rng) {
    let st = sh.st.clone();
    let n = sh.storeys();
    // ---- floors and foundations
    for f in 0..=n {
        let y = sh.ys[f as usize];
        for z in 0..c.d {
            for x in 0..c.w {
                let here = f < n && sh.mask(f, x, z);
                let under = f > 0 && sh.mask(f - 1, x, z);
                if !here && !under {
                    continue;
                }
                if f == 0 {
                    for k in -c.below..y {
                        c.put(x, k, z, st.base);
                    }
                }
                let edge = (here && sh.boundary(f, x, z)) || (under && sh.boundary(f - 1, x, z));
                let s = if f == 0 { if edge { st.base } else { st.floor } } else if edge { if st.cornice || st.edge == Edge::Log { st.trim } else { st.upper } } else if here { st.floor_up } else { st.roof_deck() };
                c.put(x, y, z, s);
                if here {
                    for k in y + 1..sh.ys[f as usize + 1] {
                        c.put(x, k, z, AIR);
                    }
                }
            }
        }
    }
    // ---- walls
    for f in 0..n {
        let (y, top) = (sh.ys[f as usize], sh.ys[f as usize + 1]);
        let rs = runs(sh, c.w, c.d, f);
        let main = (f == 0).then(|| rs.iter().filter(|r| r.dir == N).max_by_key(|r| r.len * 100 - r.z).map(|r| (r.x, r.z))).flatten();
        let mat = if f == 0 { st.wall } else { st.upper };
        for q in &rs {
            for i in 0..q.len {
                let (x, z) = q.at(i);
                for k in y + 1..top {
                    let m = if k == y + 1 && f == 0 && !matches!(st.wall, CURTAIN_WALL | GLASS_DARK) { st.base } else { mat };
                    c.put(x, k, z, m);
                }
            }
        }
        for q in &rs {
            let front = main == Some((q.x, q.z)) && q.dir == N;
            // open sheds and engine doors are the same the world over
            if !(front && matches!(sh.front, Front::Open | Front::Bay)) {
                let (x, z) = q.at(q.len / 2);
                let last = !sh.mask(f + 1, x, z);
                let (s, arch) = (sh.st.clone(), sh.arch);
                if super::face::dress(&mut super::face::Wall { c, sh, s, q: *q, y, top, last, front, arch }, r) {
                    continue;
                }
            }
            facade(c, sh, q, y, top, front, r);
        }
        // a way out of the back
        if f == 0 && sh.back_door {
            if let Some(q) = rs.iter().filter(|r| r.dir == S && !sh.attached[S] && r.len >= 5).max_by_key(|r| r.len) {
                let i = if q.len > 7 { 2 } else { q.len / 2 };
                let (x, z) = q.at(i);
                door(c, sh, x, y, z, S, st.door, r);
            }
        }
    }
    if sh.lined && st.tier > 0 {
        line_inside(c, sh);
    }
    roofs(c, sh, r);
}

impl Style {
    /// Surface of a flat roof.
    fn roof_deck(&self) -> Id {
        match self.culture {
            METRO | KURO => CONCRETE,
            OSSU => self.roof_plain(),
            GRAU => STONE_BRICK,
            CROWN => LIMESTONE_BRICK,
            HUSK => BIO_PLATE,
            _ => self.floor_up,
        }
    }
    fn roof_plain(&self) -> Id {
        if matches!(self.roof, ROOF_GOLD | TILE_TEAL | BLUE_BRICK) { SANDSTONE_BRICK } else { self.roof }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn door(c: &mut Canvas, sh: &mut Shell, x: i32, y: i32, z: i32, dir: usize, d: Id, _r: &mut Rng) {
    c.put(x, y + 1, z, st(d, dir as u16));
    c.put(x, y + 2, z, st(d, dir as u16 | 8));
    c.put(x, y, z, sh.st.trim);
    let (dx, dz) = DIR[dir];
    // clear the step and bring it down to the ground
    for k in 1..=3 {
        for h in 1..=3 {
            let g = c.get(x + dx * k, y + h, z + dz * k);
            if g != KEEP && !full_opaque(g) {
                c.put(x + dx * k, y + h, z + dz * k, AIR);
            }
        }
        let drop = y - k + 1;
        if drop >= 1 {
            for w in -1..=1i32 {
                let (sx, sz) = (x + dx * k + if dx == 0 { w } else { 0 }, z + dz * k + if dz == 0 { w } else { 0 });
                c.put(sx, drop, sz, st(sh.st.base, shape::STAIR + into_wall(dir)));
                for q in 0..drop {
                    c.put(sx, q, sz, sh.st.base);
                }
                for h in 1..=3 {
                    c.put(sx, drop + h, sz, AIR);
                }
            }
        } else if k <= 2 {
            c.put(x + dx * k, 0, z + dz * k, sh.st.path);
        }
    }
    sh.doors.push((x, z, dir));
    if dir == N {
        c.mark(MarkKind::Entry, x, y + 1, z - 1, N);
    }
}

#[allow(clippy::too_many_arguments)]
fn facade(c: &mut Canvas, sh: &mut Shell, q: &Run, y: i32, top: i32, front: bool, r: &mut Rng) {
    let s = sh.st.clone();
    let (dx, dz) = q.out();
    let into = into_wall(q.dir);
    let attached = sh.attached[q.dir];
    let clear = |c: &Canvas, x: i32, k: i32, z: i32| matches!(c.get(x + dx, k, z + dz), KEEP | AIR);

    // ---- corners and the belt between storeys
    for i in [0, q.len - 1] {
        let (x, z) = q.at(i);
        for k in y + 1..top {
            match s.edge {
                Edge::None => {}
                Edge::Quoin => {
                    if (k & 1 == 0) || s.frame == s.wall { c.put(x, k, z, s.frame) }
                }
                Edge::Pipe => {
                    if clear(c, x, k, z) && !attached && i == 0 { c.put(x + dx, k, z + dz, st(PIPES, shape::PANEL + into)) }
                }
                _ => c.put(x, k, z, s.frame),
            }
        }
    }
    if attached {
        return;
    }
    if s.cornice {
        for i in -1..=q.len {
            let (x, z) = q.at(i);
            let (ox, oz) = (x + dx, z + dz);
            if matches!(c.get(ox, top, oz), KEEP | AIR) && !sh.mask(q.f, ox, oz) && !sh.mask(q.f + 1, ox, oz) {
                let v = if matches!(s.trim, NEON_BAR_CYAN | NEON_BAR_PINK | NEON_BAR_VIOLET) { st(s.trim, shape::PLATE + into) } else { st(s.trim, shape::STAIR_TOP + into) };
                if !((i < 0 || i >= q.len) && v & 0x3FF == s.trim && fast()[s.trim as usize].flags & f::GLOW != 0) {
                    c.put(ox, top, oz, v);
                }
            }
        }
    }

    // ---- the street side
    if front {
        front_door(c, sh, q, y, top, r);
        return;
    }
    if sh.sealed {
        // a slit now and then, high up
        for i in (3..q.len - 2).step_by(5) {
            let (x, z) = q.at(i);
            c.put(x, top - 1, z, BARS);
        }
        return;
    }
    windows(c, sh, q, y, top, r);

    // ---- what weather and poverty add
    for i in 0..q.len {
        let (x, z) = q.at(i);
        for k in y + 1..top {
            if s.decay > 0.0 && r.chance(s.decay) {
                let g = c.get(x, k, z);
                let q = fast()[id(g) as usize].kind;
                if q == Kind::Glass {
                    c.put(x, k, z, st(GREY_WOOD, shape::PANEL + q_dir(into)));
                } else if full_opaque(g) {
                    let v = if fast()[id(g) as usize].flags & f::WOOD != 0 { GREY_WOOD } else if s.culture == DEEP || s.culture == KURO { RUST_PLATE } else { CRACKED_BRICK };
                    c.put(x, k, z, v);
                }
            }
        }
        if s.vines > 0.0 && r.chance(s.vines * 0.5) {
            for k in (y + 1 + r.int(0, 2)..=top).rev() {
                if clear(c, x, k, z) && c.is_solid(x, k, z) {
                    c.put(x + dx, k, z + dz, st(VINE, into));
                }
            }
        }
    }
}
fn q_dir(d: u16) -> u16 {
    (d + 2) % 4
}

fn windows(c: &mut Canvas, sh: &Shell, q: &Run, y: i32, top: i32, r: &mut Rng) {
    let s = &sh.st;
    let (dx, dz) = q.out();
    let into = into_wall(q.dir);
    let ch = top - y - 1;
    let glass = sh.special_glass.unwrap_or(s.glass);
    let out = |c: &mut Canvas, i: i32, k: i32, v: State| {
        let (x, z) = q.at(i);
        if matches!(c.get(x + dx, k, z + dz), KEEP | AIR) && !sh.mask(q.f, x + dx, z + dz) {
            c.put(x + dx, k, z + dz, v);
        }
    };
    let (w, gap, inset) = match s.win {
        Win::Cottage => (if q.len >= 9 && s.tier >= 2 { 2 } else { 1 }, if s.shutter != AIR { 3 } else { 2 }, 2),
        Win::Sash => (1, if q.len >= 13 || s.edge == Edge::Pilaster { 1 } else { 2 }, if q.len < 6 { 1 } else { 2 }),
        Win::Grid => (2, 1, 1),
        Win::Ribbon | Win::Curtain => ((q.len - 2).max(1), 1, 1),
        Win::Lancet => (if ch >= 5 && q.len >= 9 { 2 } else { 1 }, 2, 2),
        Win::Screen => (2, 1, 1),
        Win::Slit => (1, 3, 2),
        Win::Pod => (2, 1, 1),
    };
    let b = bays(q.len, w, gap, inset);
    let sill = match s.win {
        Win::Curtain => 1,
        Win::Ribbon => 2,
        Win::Sash if s.tier >= 3 && q.f > 0 => 1,
        Win::Screen => if s.tier >= 2 { 1 } else { 2 },
        _ => 2,
    };
    let head = match s.win {
        Win::Slit => sill + (s.tier.min(1) as i32),
        Win::Cottage => if s.tier == 0 { 2 } else { ch.min(3) },
        _ => ch,
    };
    let rail = if fast()[id(s.fence) as usize].kind == Kind::Mat { st(BARS, shape::PANE) } else { s.fence };
    for i in 0..q.len {
        let (x, z) = q.at(i);
        let k = b[i as usize];
        if k < 0 {
            // piers between the openings
            if i > 0 && i < q.len - 1 {
                match (s.edge, s.win) {
                    (Edge::Pilaster, _) => {
                        for h in y + 1..top {
                            out(c, i, h, st(s.frame, shape::PANEL + into));
                        }
                    }
                    (Edge::Buttress, _) if (i % 3 == 1 || b.get(i as usize + 1).is_some_and(|v| *v >= 0)) && b.get(i as usize - 1).is_none_or(|v| *v < 0) => {
                        for h in y..top {
                            out(c, i, h, s.frame);
                        }
                        out(c, i, top, st(s.frame, shape::STAIR + into));
                    }
                    (_, Win::Screen) => {
                        for h in y + 1..top {
                            c.put(x, h, z, s.frame);
                        }
                    }
                    (_, Win::Ribbon | Win::Curtain) => {}
                    _ => {}
                }
            }
            continue;
        }
        if s.win == Win::Curtain && fast()[s.upper as usize].kind == Kind::Glass {
            // the wall is already glass; give it fins
            for h in y + 1..top {
                c.put(x, h, z, s.upper);
                if i % 4 == 0 {
                    out(c, i, h, st(s.frame, shape::PLATE + into));
                }
            }
            continue;
        }
        let first = i == 0 || b[i as usize - 1] != k;
        let last = i == q.len - 1 || b[i as usize + 1] != k;
        for h in sill..=head {
            c.put(x, y + h, z, glass);
        }
        match s.win {
            Win::Cottage => {
                if s.shutter != AIR {
                    for h in sill..=head {
                        if first { out(c, i - 1, y + h, st(s.shutter, shape::PLATE + into)); }
                        if last { out(c, i + 1, y + h, st(s.shutter, shape::PLATE + into)); }
                    }
                }
                if s.tier >= 1 && r.chance(0.25 + 0.18 * s.tier as f32) {
                    out(c, i, y + sill - 1, st(FLOWER_BOX, shape::SLAB_TOP));
                }
            }
            Win::Sash => {
                if s.shutter != AIR && gap >= 2 {
                    for h in sill..=head {
                        if first { out(c, i - 1, y + h, st(s.shutter, shape::PLATE + into)); }
                        if last { out(c, i + 1, y + h, st(s.shutter, shape::PLATE + into)); }
                    }
                }
                if sill == 1 {
                    // French windows with a little railing
                    out(c, i, y, st(s.trim, shape::STAIR_TOP + into));
                    out(c, i, y + 1, rail);
                } else if s.edge != Edge::Pilaster || i % 2 == 0 {
                    out(c, i, y + sill - 1, st(s.trim, shape::CEIL));
                }
            }
            Win::Grid => {
                if s.tier <= 1 && last && q.f > 0 && r.chance(0.22) {
                    out(c, i, y + 1, st(VENT, shape::PANEL + into));
                } else if s.culture == METRO && q.f > 0 && s.tier == 2 {
                    out(c, i, y + 1, st(s.frame, shape::PLATE + into));
                }
            }
            Win::Lancet => {
                if w == 2 {
                    // a pointed head out of two leaning stones
                    let side = if q.dir % 2 == 0 { if first { W } else { E } } else if first { N } else { S };
                    c.put(x, y + head, z, st(s.trim, shape::STAIR_TOP + side as u16));
                }
                out(c, i, y + sill - 1, st(s.trim, shape::SLAB_TOP));
            }
            Win::Slit => {}
            Win::Pod => {
                for h in sill..=head {
                    out(c, i, y + h, glass);
                    c.put(x, y + h, z, AIR);
                }
                out(c, i, y + sill - 1, st(s.frame, shape::SLAB_TOP));
                out(c, i, y + head + 1, st(s.frame, shape::SLAB));
                if last && r.chance(0.3) {
                    out(c, i + 1, y + head, st([NEON_BAR_CYAN, NEON_BAR_PINK, NEON_BAR_VIOLET][r.below(3)], shape::PLATE + into));
                }
            }
            Win::Ribbon | Win::Curtain => {
                if i % 6 == 3 {
                    for h in 1..=ch {
                        c.put(x, y + h, z, s.frame);
                    }
                }
            }
            Win::Screen => {}
        }
    }
    // a balcony somewhere above the street
    if q.f > 0 && q.dir == N && q.len >= 7 && !matches!(s.win, Win::Curtain | Win::Ribbon | Win::Pod | Win::Lancet) && r.chance(match s.culture { KURO => 0.7, SALT | CROWN => 0.5, METRO | HEARTH => 0.35, _ => 0.15 }) {
        let wide = r.int(1, 2);
        let mid = q.len / 2;
        let slab = if s.culture == KURO || s.culture == METRO { CONCRETE } else { s.floor_up };
        for i in mid - wide..=mid + wide {
            let (x, z) = q.at(i);
            c.put(x + dx, y, z + dz, st(slab, shape::SLAB_TOP));
            c.put(x + dx * 2, y, z + dz * 2, st(slab, shape::SLAB_TOP));
            for h in 1..=2 {
                c.put(x + dx, y + h, z + dz, AIR);
            }
            c.put(x + dx * 2, y + 1, z + dz * 2, rail);
        }
        for i in [mid - wide - 1, mid + wide + 1] {
            let (x, z) = q.at(i);
            for k in 1..=2 {
                c.put(x + dx * k, y, z + dz * k, st(slab, shape::SLAB_TOP));
                c.put(x + dx * k, y + 1, z + dz * k, rail);
            }
        }
        let (x, z) = q.at(mid);
        c.put(x, y + 1, z, st(s.door, q.dir as u16));
        c.put(x, y + 2, z, st(s.door, q.dir as u16 | 8));
    }
}

fn front_door(c: &mut Canvas, sh: &mut Shell, q: &Run, y: i32, top: i32, r: &mut Rng) {
    let s = sh.st.clone();
    let (dx, dz) = q.out();
    let into = into_wall(q.dir);
    let ch = top - y - 1;
    let mid = q.len / 2;
    let glass = sh.special_glass.unwrap_or(if s.glass == SHOJI && sh.front == Front::Shop { SHOJI } else { s.glass });
    let set = |c: &mut Canvas, i: i32, k: i32, v: State| {
        let (x, z) = q.at(i);
        c.put(x, y + k, z, v);
    };
    let out = |c: &mut Canvas, i: i32, k: i32, far: i32, v: State| {
        let (x, z) = q.at(i);
        c.put(x + dx * far, y + k, z + dz * far, v);
    };
    match sh.front {
        Front::House | Front::Blank => {
            if sh.front == Front::House && !sh.sealed {
                windows(c, sh, q, y, top, r);
            }
            let b = bays(q.len, 1, 2, 2);
            let slots: Vec<i32> = (0..q.len).filter(|i| b[*i as usize] >= 0).collect();
            let i = if slots.is_empty() { mid } else if q.len < 9 { slots[r.below(slots.len())] } else { mid };
            // plain wall either side of the door
            for k in 1..=ch {
                for j in [i - 1, i, i + 1] {
                    if j > 0 && j < q.len - 1 {
                        set(c, j, k, if j == i { s.frame } else { s.wall });
                        out(c, j, k, 1, AIR);
                    }
                }
            }
            let (x, z) = q.at(i);
            door(c, sh, x, y, z, q.dir, s.door, r);
            // hood and light
            if s.tier >= 1 {
                for j in i - 1..=i + 1 {
                    out(c, j, 3, 1, st(if s.culture == METRO || s.culture == KURO { s.trim } else { s.roof }, shape::STAIR + into));
                }
            }
            let l = if i + 2 < q.len { i + 1 } else { i - 1 };
            if fast()[id(s.lamp) as usize].kind == Kind::Lantern {
                out(c, l, 2, 1, s.lamp);
            } else {
                set(c, l, 3, s.lamp);
            }
            // a porch with posts, for those who can sit on one
            let porch = sh.front == Front::House && matches!(s.culture, HEARTH | SALT | DEEP) && s.tier >= 1 && q.len >= 7 && y == 0 && r.chance(0.55);
            if sh.board {
                let (up, far) = if porch { (3.min(ch) + 1, 3) } else { (if s.tier >= 1 { 4 } else { 3 }, 1) };
                let lit = fast()[s.sign as usize].flags & f::GLOW != 0;
                for j in i - 2..=i + 2 {
                    if j >= 0 && j < q.len {
                        out(c, j, up, far, st(if lit { CLAD_BLACK } else { s.sign }, if lit { shape::PANEL + into } else { shape::PLATE + into }));
                    }
                }
                let (x, z) = q.at(i);
                c.mark(MarkKind::Sign, x + dx * far, y + up, z + dz * far, q.dir);
            }
            if porch {
                let h = 3.min(ch);
                for j in 0..q.len {
                    for k in 1..=2 {
                        out(c, j, h + 1, k, st(s.roof, if k == 1 { shape::CUBE } else { shape::SLAB }));
                        out(c, j, 0, k, s.floor_up);
                    }
                    if j == 0 || j == q.len - 1 || (j - i).abs() == 2 {
                        for k in 1..=h {
                            out(c, j, k, 2, st(s.frame, shape::POST));
                        }
                    } else if (j - i).abs() > 2 {
                        out(c, j, 1, 2, s.fence);
                    }
                }
            }
        }
        Front::Shop => {
            // plinth, glass, transom; door in the middle; board above
            for j in 1..q.len - 1 {
                let pier = q.len > 9 && (j - mid).abs() % 5 == 4;
                for k in 1..=ch {
                    set(c, j, k, if pier { s.frame } else if k == 1 { s.trim_solid() } else if k <= 3 { glass } else { s.wall });
                }
            }
            let (x, z) = q.at(mid);
            set(c, mid, 3, s.frame);
            door(c, sh, x, y, z, q.dir, s.door, r);
            let board = ch.max(4);
            let lit = fast()[s.sign as usize].flags & f::GLOW != 0;
            for j in 0..q.len {
                if y + board <= top {
                    let words = lit && (j - mid).abs() <= 2 + (q.len > 11) as i32;
                    out(c, j, board, 1, st(if words { CLAD_BLACK } else { s.sign }, if lit { shape::PANEL + into } else { shape::PLATE + into }));
                }
            }
            c.mark(MarkKind::Sign, x + dx, y + board, z + dz, q.dir);
            if !lit {
                for j in 1..q.len - 1 {
                    out(c, j, 3, 1, st(s.awning, shape::STAIR + into));
                }
            } else {
                // an upright sign climbing the corner
                for k in board + 1..board + 7 {
                    let (x, z) = q.at(0);
                    let yy = y + k;
                    if yy < *sh.ys.last().unwrap_or(&0) + 2 {
                        c.put(x + dx, yy, z + dz, st(s.sign, shape::CUBE));
                    }
                }
            }
            for j in [0, q.len - 1] {
                if !lit {
                    out(c, j, 2, 1, s.lamp);
                }
            }
        }
        Front::Grand => {
            windows(c, sh, q, y, top, r);
            let half = if q.len >= 15 { 3 } else { 2 };
            for j in mid - half..=mid + half {
                for k in 1..=ch {
                    if j > 0 && j < q.len - 1 {
                        set(c, j, k, s.trim_solid());
                        for far in 1..=2 {
                            out(c, j, k, far, AIR);
                        }
                    }
                }
            }
            // columns carrying an entablature
            for j in mid - half..=mid + half {
                out(c, j, 0, 1, s.trim_solid());
                out(c, j, 0, 2, s.trim_solid());
                if (j - mid).abs() % 2 == half % 2 || (j - mid).abs() == half {
                    for k in 1..=ch {
                        out(c, j, k, 2, if s.culture == YUKI { s.frame } else if s.culture == GRAU { GOTHIC_TRIM } else if s.culture == OSSU { SANDSTONE_GLYPH } else { COLUMN });
                    }
                }
                for far in 1..=2 {
                    out(c, j, ch + 1, far, s.trim_solid());
                }
                // the pediment
                let rise = half - (j - mid).abs();
                for k in 0..=rise {
                    out(c, j, ch + 2 + k, 2, if k == rise { st(s.trim_solid(), if j == mid { shape::SLAB } else { shape::STAIR + if j < mid { E as u16 } else { W as u16 } }) } else { s.trim_solid() });
                    out(c, j, ch + 2 + k, 1, if k == rise { st(s.trim_solid(), shape::SLAB) } else { s.trim_solid() });
                }
            }
            for j in [mid, mid - 1] {
                let (x, z) = q.at(j);
                door(c, sh, x, y, z, q.dir, s.door, r);
                set(c, j, 3, st(s.glass, 0));
            }
            for j in [mid - half - 1, mid + half + 1] {
                if j > 0 && j < q.len - 1 {
                    out(c, j, 2, 1, s.lamp);
                }
            }
            let (x, z) = q.at(mid);
            c.mark(MarkKind::Sign, x + dx * 3, y + ch + 1, z + dz * 3, q.dir);
        }
        Front::Open | Front::Bay => {
            let bay = sh.front == Front::Bay;
            for j in 1..q.len - 1 {
                let post = (j - mid).abs() % 4 == 3;
                for k in 1..=ch {
                    let lintel = k == ch && ch > 3;
                    let v = if lintel || (post && !bay) { s.frame } else if bay {
                        if (j - mid).abs() <= 2 && k <= 4 { AIR } else { s.wall }
                    } else { AIR };
                    set(c, j, k, v);
                }
            }
            if bay {
                // rolled-up door overhead
                for j in mid - 2..=mid + 2 {
                    out(c, j, 4.min(ch), 1, st(if s.culture == METRO || s.culture == KURO { CORRUGATED } else { s.trim_solid() }, shape::PANEL + into));
                }
            }
            let (x, z) = q.at(mid);
            sh.doors.push((x, z, q.dir));
            for k in 1..=2 {
                c.put(x + dx * k, 0, z + dz * k, s.path);
            }
            c.mark(MarkKind::Entry, x, y + 1, z - 1, N);
            for j in [0, q.len - 1] {
                out(c, j, 2, 1, s.lamp);
            }
            c.mark(MarkKind::Sign, x + dx, y + ch, z + dz, q.dir);
        }
    }
}

impl Style {
    /// Trim without the light: plinths and columns should not glow.
    pub fn trim_solid(&self) -> Id {
        match self.trim {
            NEON_BAR_CYAN | NEON_BAR_PINK | NEON_BAR_VIOLET => STEEL_DARK,
            PIPES | VENT => CONCRETE_DARK,
            GOLD if self.culture == YUKI => RED_LACQUER,
            t => t,
        }
    }
}

/// Interior finish on the inside of outer walls, one thin leaf thick.
pub(super) fn line_inside(c: &mut Canvas, sh: &Shell) {
    let m = sh.st.inner;
    for f in 0..sh.storeys() {
        for z in 0..c.d {
            for x in 0..c.w {
                if !sh.mask(f, x, z) || sh.boundary(f, x, z) {
                    continue;
                }
                let near: Vec<usize> = (0..4).filter(|d| sh.boundary(f, x + DIR[*d].0, z + DIR[*d].1)).collect();
                if near.is_empty() {
                    continue;
                }
                for y in sh.ys[f as usize] + 1..sh.ys[f as usize + 1] {
                    if c.get(x, y, z) != AIR {
                        continue;
                    }
                    let solid: Vec<usize> = near.iter().copied().filter(|d| full_opaque(c.get(x + DIR[*d].0, y, z + DIR[*d].1))).collect();
                    let v = match solid[..] {
                        [d] => shape::PLATE + d as u16,
                        [a, b, ..] if (a + b) % 2 == 1 => {
                            // corner leaf: N+E, E+S, S+W, W+N
                            let k = match (a.min(b), a.max(b)) { (0, 1) => 0, (1, 2) => 1, (2, 3) => 2, _ => 3 };
                            shape::PLATE_L + k
                        }
                        [a, ..] => shape::PLATE + a as u16,
                        [] => continue,
                    };
                    c.put(x, y, z, st(m, v));
                }
            }
        }
    }
}

// ------------------------------------------------------------------ roofs

/// Rise per cell in half-blocks, counted inward from the outermost eave.
fn slope(kind: Roof, t: i32, half: i32) -> i32 {
    match kind {
        Roof::Gable | Roof::Hip => 2,
        Roof::Steep => if t < 0 { 2 } else { 4 },
        Roof::Low | Roof::Shed => 1,
        Roof::Barn => if t < 0 { 2 } else if t < (half + 1) / 2 { 4 } else { 1 },
        Roof::Swept => match t { ..=-1 => 1, 0 => 1, 1 | 2 => 2, 3 | 4 => 3, _ => 3 },
        // nearly upright for the height of a room, then hardly rising at all
        Roof::Mansard => match t { ..=-1 => 1, 0 => 4, 1 => 3, 2 => 1, _ => 0 },
        _ => 2,
    }
}

#[derive(Clone, Copy)]
struct Tile {
    lo: i32,
    hi: i32,
    up: usize,
    mat: Id,
    fill: Id,
}

pub(super) fn roofs(c: &mut Canvas, sh: &Shell, r: &mut Rng) {
    let (w, d) = (c.w, c.d);
    let mut field: Vec<Option<Tile>> = vec![None; (w * d) as usize];
    for g in &sh.wings {
        let top = sh.ys[g.to as usize];
        match g.roof {
            Roof::None => {}
            Roof::Flat => flat(c, sh, g, top, r),
            Roof::Crown => battlement(c, sh, g, top),
            Roof::Dome | Roof::Onion | Roof::Spire => crown_piece(c, sh, g, top, r),
            _ => sloped(sh, g, top, w, d, &mut field),
        }
    }
    // raise the merged field
    for z in 0..d {
        for x in 0..w {
            let Some(t) = field[(z * w + x) as usize] else { continue };
            // close any drop toward a lower neighbour
            let low = DIR
                .iter()
                .filter_map(|(a, b)| {
                    let (nx, nz) = (x + a, z + b);
                    ((0..w).contains(&nx) && (0..d).contains(&nz)).then(|| field[(nz * w + nx) as usize]).flatten().map(|n| n.hi)
                })
                .min()
                .unwrap_or(t.lo);
            for y in (low + 1).div_euclid(2)..t.lo.div_euclid(2) {
                c.soft(x, y, z, t.fill);
            }
            let (mut y, mut rise) = (t.lo.div_euclid(2), t.hi - t.lo);
            if t.lo & 1 == 1 {
                c.put(x, y, z, t.mat);
                y += 1;
                rise -= 1;
            }
            while rise > 2 {
                c.put(x, y, z, t.mat);
                y += 1;
                rise -= 2;
            }
            match rise {
                1 => c.put(x, y, z, st(t.mat, shape::SLAB)),
                2 => c.put(x, y, z, st(t.mat, shape::STAIR + t.up as u16)),
                _ => {}
            }
            // walls run up to meet the slope
            for f in (0..sh.storeys()).rev() {
                if sh.boundary(f, x, z) && !sh.mask(f + 1, x, z) {
                    for k in sh.ys[f as usize + 1] + 1..t.lo.div_euclid(2) {
                        if matches!(c.get(x, k, z), KEEP | AIR) {
                            c.put(x, k, z, t.fill);
                        }
                    }
                    break;
                }
            }
        }
    }
    gable_lights(c, sh, &field);
    chimneys(c, sh, &field, r);
}

fn sloped(sh: &Shell, g: &Wing, top: i32, w: i32, d: i32, field: &mut [Option<Tile>]) {
    let s = &sh.st;
    let (gw, gd) = g.size();
    let along_x = gw >= gd; // ridge follows the longer side
    let ov = s.eave.min(MARGIN - 1);
    let half = (gw.min(gd) - 1) / 2;
    let e = |k: usize| if sh.attached[k] { 0 } else { ov };
    let base = (top + 1) * 2;
    let height = |kind: Roof, t: i32| -> (i32, i32) {
        // cumulative rise from the wall line; negative over the eaves
        let mut lo = 0;
        if t < 0 {
            for k in t..0 {
                lo -= slope(kind, k, half);
            }
        } else {
            for k in 0..t {
                lo += slope(kind, k, half);
            }
        }
        (lo, lo + slope(kind, t, half))
    };
    for z in g.z0 - e(0)..=g.z1 + e(2) {
        for x in g.x0 - e(3)..=g.x1 + e(1) {
            if !(0..w).contains(&x) || !(0..d).contains(&z) {
                continue;
            }
            // a taller part of the building stands here
            if sh.mask(g.to, x, z) {
                continue;
            }
            if g.cut > 0 || g.round {
                let near = (-ov..=ov).any(|a| (-ov..=ov).any(|b| g.covers(x + a, z + b)));
                if !near {
                    continue;
                }
            }
            let (l, rr, n, f) = (x - g.x0, g.x1 - x, z - g.z0, g.z1 - z);
            let (tx, ux) = if l <= rr { (l, E) } else { (rr, W) };
            let (tz, uz) = if n <= f { (n, S) } else { (f, N) };
            let odd = |a: i32, b: i32, t: i32| a == b && t >= 0;
            let mk = |lo: i32, hi: i32, up: usize| Tile { lo: base + lo, hi: base + hi, up, mat: s.roof, fill: s.gable };
            let tile = match g.roof {
                Roof::Gable | Roof::Steep | Roof::Low | Roof::Barn => {
                    let (t, up, flat) = if along_x { (tz, uz, odd(n, f, tz)) } else { (tx, ux, odd(l, rr, tx)) };
                    let (lo, hi) = height(g.roof, t);
                    mk(lo, if flat { lo + 1 } else { hi }, up)
                }
                Roof::Hip | Roof::Mansard => {
                    let (t, up) = if tx < tz { (tx, ux) } else { (tz, uz) };
                    let (lo, hi) = height(g.roof, t);
                    let flat = (tx <= tz && odd(l, rr, tx)) || (tz <= tx && odd(n, f, tz)) || hi == lo;
                    mk(lo, if flat { lo + 1 } else { hi }, up)
                }
                Roof::Swept => {
                    let (ts, us, te, ue, os) = if along_x { (tz, uz, tx, ux, odd(n, f, tz)) } else { (tx, ux, tz, uz, odd(l, rr, tx)) };
                    let k = (half / 2).max(1);
                    let (lo, hi) = height(g.roof, ts);
                    let hi = if os { lo + 1 } else { hi };
                    let mut q = if te < k && te < ts { let (a, b) = height(g.roof, te); mk(a, b, ue) } else { mk(lo, hi, us) };
                    // corners of the eaves turn up
                    if tx <= 1 - ov && tz <= 1 - ov {
                        q.lo += 1;
                        q.hi += 1;
                    }
                    if tx == -ov && tz == -ov {
                        q.lo += 1;
                        q.hi += 1;
                    }
                    q
                }
                Roof::Shed => {
                    // falls toward the back
                    let t = (g.z1 + e(2) - z).min(gd + ov * 2);
                    let mut q = mk(t - ov, t - ov + 1, N);
                    q.fill = s.upper;
                    q
                }
                Roof::Saw => {
                    let p = l.rem_euclid(5);
                    let mut q = mk(p * 2, p * 2 + 2, E);
                    q.fill = GLASS;
                    if !(0..gw).contains(&l) || n < 0 || f < 0 {
                        continue;
                    }
                    q
                }
                Roof::Vault => {
                    let (t, up, span) = if along_x { (tz, uz, gd) } else { (tx, ux, gw) };
                    if t < 0 {
                        continue;
                    }
                    let rad = span as f32 * 0.5;
                    let arc = |t: f32| ((rad * rad - (rad - t).max(0.0).powi(2)).max(0.0).sqrt() * 2.0 * 0.86).round() as i32;
                    let (lo, hi) = (arc(t as f32), arc(t as f32 + 1.0).max(arc(t as f32) + 1));
                    mk(lo, hi, up)
                }
                _ => continue,
            };
            let i = (z * w + x) as usize;
            if field[i].is_none_or(|o| tile.hi > o.hi) {
                field[i] = Some(tile);
            }
        }
    }
}

fn gable_lights(c: &mut Canvas, sh: &Shell, field: &[Option<Tile>]) {
    let s = &sh.st;
    if sh.sealed || s.culture == HUSK {
        return;
    }
    let f = sh.storeys() - 1;
    for q in runs(sh, c.w, c.d, f) {
        if sh.attached[q.dir] || q.len < 5 {
            continue;
        }
        let m = q.len / 2;
        let (x, z) = q.at(m);
        let Some(t) = field[(z * c.w + x) as usize] else { continue };
        let y = sh.ys[f as usize + 1];
        let rise = t.lo.div_euclid(2) - y;
        if rise >= 4 {
            for k in 2..=(rise - 2).min(3) {
                c.put(x, y + k, z, s.glass);
            }
            let (dx, dz) = q.out();
            if s.shutter != AIR {
                for (i, k) in [(m - 1, 2), (m + 1, 2)] {
                    let (x, z) = q.at(i);
                    if c.get(x + dx, y + k, z + dz) == KEEP {
                        c.put(x + dx, y + k, z + dz, st(s.shutter, shape::PLATE + into_wall(q.dir)));
                    }
                }
            }
        }
    }
}

fn chimneys(c: &mut Canvas, sh: &Shell, field: &[Option<Tile>], r: &mut Rng) {
    let s = &sh.st;
    if !matches!(s.culture, HEARTH | CROWN | GRAU | DEEP | SALT) {
        return;
    }
    let g = sh.wings[0];
    if matches!(g.roof, Roof::Flat | Roof::Crown | Roof::Dome | Roof::Onion | Roof::Spire | Roof::Vault | Roof::Saw | Roof::None) {
        return;
    }
    let mat = match s.culture { HEARTH => if s.tier < 3 { COBBLE } else { RED_BRICK }, CROWN => RED_BRICK, GRAU => DEEP_COBBLE, DEEP => DARK_BRICK, _ => FIELD_STONE };
    let n = if g.size().0 >= 14 { 2 } else { 1 };
    for k in 0..n {
        let x = if k == 0 { g.x1 - 1 } else { g.x0 + 1 };
        let z = (g.z0 + g.z1) / 2 + r.int(0, 1);
        if sh.mask(g.to, x, z) {
            continue;
        }
        let Some(t) = field[(z * c.w + x) as usize] else { continue };
        let top = t.hi.div_euclid(2) + 2;
        for y in sh.ys[g.to as usize]..=top {
            c.put(x, y, z, mat);
        }
        c.put(x, top + 1, z, st(mat, shape::WALL));
        c.mark(MarkKind::Smoke, x, top + 2, z, 0);
    }
}

fn flat(c: &mut Canvas, sh: &Shell, g: &Wing, top: i32, r: &mut Rng) {
    let s = &sh.st;
    let f = g.to - 1;
    let cap = if s.culture == OSSU { s.trim } else { s.trim_solid() };
    for z in g.z0..=g.z1 {
        for x in g.x0..=g.x1 {
            if !g.covers(x, z) || sh.mask(g.to, x, z) {
                continue;
            }
            if sh.boundary(f, x, z) {
                c.put(x, top + 1, z, if s.culture == OSSU || s.tier < 3 { s.upper_solid() } else { cap });
                let merlon = s.culture == OSSU && (x + z) % 2 == 0;
                c.put(x, top + 2, z, if merlon { st(s.upper_solid(), 0) } else { st(cap, shape::SLAB) });
            }
        }
    }
    // the clutter every flat roof collects
    let (gw, gd) = g.size();
    if gw < 6 || gd < 6 {
        return;
    }
    let free = |x: i32, z: i32| x > g.x0 + 1 && x < g.x1 - 1 && z > g.z0 + 1 && z < g.z1 - 1 && !sh.mask(g.to, x, z);
    let n = (gw * gd / 60).clamp(1, 8);
    for _ in 0..n {
        let (x, z) = (r.int(g.x0 + 2, g.x1 - 2), r.int(g.z0 + 2, g.z1 - 2));
        if !free(x, z) || !free(x + 1, z + 1) || c.get(x, top + 1, z) != KEEP {
            continue;
        }
        match s.culture {
            METRO | KURO => match r.int(0, 5) {
                0 | 1 => {
                    c.put(x, top + 1, z, VENT);
                    c.put(x + 1, top + 1, z, VENT);
                    c.put(x, top + 2, z, st(GRATE, shape::CARPET));
                    c.put(x + 1, top + 2, z, st(GRATE, shape::CARPET));
                }
                2 => {
                    // water tank on legs
                    for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        c.put(x + a, top + 1, z + b, st(STEEL_DARK, shape::THIN));
                        c.put(x + a, top + 2, z + b, if s.culture == KURO { STEEL } else { SPRUCE });
                        c.put(x + a, top + 3, z + b, if s.culture == KURO { STEEL } else { SPRUCE });
                        c.put(x + a, top + 4, z + b, st(CORRUGATED, shape::SLAB));
                    }
                }
                3 => {
                    for k in 1..r.int(4, 8) {
                        c.put(x, top + k, z, st(STEEL_DARK, shape::THIN));
                    }
                    c.put(x + 1, top + 3, z, st(STEEL, shape::PLATE + W as u16));
                }
                4 if s.tier >= 2 => {
                    for (a, b) in [(0, 0), (1, 0), (0, 1)] {
                        c.put(x + a, top + 1, z + b, HEDGE);
                    }
                }
                _ => c.put(x, top + 1, z, st(PIPES, shape::BEAM_X)),
            },
            OSSU => {
                // a shade of cloth on poles
                for (a, b) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
                    if free(x + a, z + b) {
                        c.put(x + a, top + 1, z + b, st(PALM_LOG, shape::THIN));
                        c.put(x + a, top + 2, z + b, st(PALM_LOG, shape::THIN));
                    }
                }
                for a in 0..3 {
                    for b in 0..3 {
                        if free(x + a, z + b) {
                            c.put(x + a, top + 3, z + b, st(if r.chance(0.5) { AWNING_RED } else { AWNING_GREEN }, shape::CARPET));
                        }
                    }
                }
                break;
            }
            _ => c.put(x, top + 1, z, CRATE),
        }
    }
    if s.culture == KURO && s.tier >= 2 && gw >= 9 {
        // a billboard looking down at the street
        let lit = [NEON_PINK, NEON_CYAN, SCREEN, NEON_YELLOW][r.below(4)];
        for x in g.x0 + 2..=g.x1 - 2 {
            for y in top + 3..top + 6 {
                c.put(x, y, g.z0 + 1, lit);
            }
            if x % 3 == 0 {
                c.put(x, top + 1, g.z0 + 1, st(STEEL_DARK, shape::POST));
                c.put(x, top + 2, g.z0 + 1, st(STEEL_DARK, shape::POST));
            }
        }
    }
}

impl Style {
    /// Something solid even where the upper storeys are glass.
    pub fn upper_solid(&self) -> Id {
        if fast()[self.upper as usize].kind == Kind::Glass { self.wall_solid() } else { self.upper }
    }
    pub fn wall_solid(&self) -> Id {
        if fast()[self.wall as usize].kind == Kind::Glass { self.frame } else { self.wall }
    }
}

fn battlement(c: &mut Canvas, sh: &Shell, g: &Wing, top: i32) {
    let s = &sh.st;
    let m = s.wall_solid();
    let on = |x: i32, z: i32| g.covers(x, z);
    for z in g.z0 - 1..=g.z1 + 1 {
        for x in g.x0 - 1..=g.x1 + 1 {
            if on(x, z) || sh.mask(g.to, x, z) {
                continue;
            }
            // corbelled one block out over the wall
            let near = (0..4).find(|d| on(x + DIR[*d].0, z + DIR[*d].1));
            let diag = [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().any(|(a, b)| on(x + a, z + b));
            if near.is_none() && !diag {
                continue;
            }
            if let Some(d) = near {
                c.soft(x, top, z, st(s.trim_solid(), shape::STAIR_TOP + d as u16));
            } else {
                c.soft(x, top, z, st(s.trim_solid(), shape::SLAB_TOP));
            }
            c.put(x, top + 1, z, m);
            if (x + z).rem_euclid(2) == 0 {
                c.put(x, top + 2, z, m);
                c.put(x, top + 3, z, st(s.trim_solid(), shape::SLAB));
            } else {
                c.put(x, top + 2, z, st(m, shape::SLAB));
            }
        }
    }
}

fn crown_piece(c: &mut Canvas, sh: &Shell, g: &Wing, top: i32, _r: &mut Rng) {
    let s = &sh.st;
    let (gw, gd) = g.size();
    let (cx, cz) = ((g.x0 + g.x1) as f32 * 0.5, (g.z0 + g.z1) as f32 * 0.5);
    let rad = gw.min(gd) as f32 * 0.5;
    let finial = match s.culture { CROWN | OSSU | YUKI => st(GOLD, shape::THIN), GRAU => st(GOTHIC_TRIM, shape::THIN), HUSK => st(BIO_SPINE, shape::THIN), _ => st(STEEL_DARK, shape::THIN) };
    let round = if g.round || g.cut > 1 { 1.0 } else { 0.0 };
    match g.roof {
        Roof::Spire => {
            let h = (rad * if s.culture == GRAU || s.culture == HUSK { 4.6 } else { 3.2 }).max(5.0);
            let r = move |y: f32| ((rad + 0.9) * (1.0 - y / h).max(0.0)).max(0.0);
            c.turn(cx, top + 1, cz, h as i32, round, r, s.roof, Some(finial));
            // pinnacles at the corners of the tower
            if s.culture == GRAU && gw >= 5 && round == 0.0 {
                for (x, z) in [(g.x0, g.z0), (g.x1, g.z0), (g.x0, g.z1), (g.x1, g.z1)] {
                    for k in 1..=3 {
                        c.put(x, top + k, z, GOTHIC_TRIM);
                    }
                    c.put(x, top + 4, z, st(GOTHIC_TRIM, shape::POST));
                    c.put(x, top + 5, z, st(GOTHIC_TRIM, shape::THIN));
                }
            }
        }
        Roof::Dome => {
            let drum = (rad * 0.35).round().max(1.0) as i32;
            // (a course too many, which the dome then covers: the last one is laid in half tiles)
            c.turn(cx, top + 1, cz, drum + 1, 1.0, |_| rad - 0.2, s.trim_solid(), None);
            let h = (rad * 0.98).ceil() as i32;
            c.turn(cx, top + 1 + drum, cz, h, 1.0, |y| ((rad + 0.1).powi(2) - (y / 0.98).powi(2)).max(0.0).sqrt(), s.roof, None);
            for k in 0..3 {
                c.put(cx.round() as i32, top + 1 + drum + h + k, cz.round() as i32, if k < 1 { st(s.trim_solid(), shape::POST) } else { finial });
            }
        }
        _ => {
            // onion: a waist, a belly and a point
            let h = (rad * 2.4).max(5.0);
            c.turn(cx, top + 1, cz, 3, 1.0, |_| rad - 0.6, s.trim_solid(), None);
            c.turn(cx, top + 3, cz, h as i32, 1.0, move |y| {
                let t = y / h;
                (rad + 0.6) * if t < 0.35 { 0.74 + 0.26 * (t / 0.35 * 1.571).sin() } else { ((1.0 - t) / 0.65).powf(1.35) }
            }, s.roof, Some(finial));
            c.put(cx.round() as i32, top + 4 + h as i32, cz.round() as i32, finial);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bays_mirror() {
        for len in 3..30 {
            for (w, g) in [(1, 1), (1, 2), (2, 1), (1, 3)] {
                let b = bays(len, w, g, 1);
                let on: Vec<bool> = b.iter().map(|v| *v >= 0).collect();
                let back: Vec<bool> = on.iter().rev().copied().collect();
                let half = len as usize / 2;
                let (l, r) = (on[..half].iter().filter(|v| **v).count() as i32, back[..half].iter().filter(|v| **v).count() as i32);
                assert!((l - r).abs() <= w, "len {len} w {w} gap {g}: {on:?}");
                assert!(on.iter().any(|v| *v));
            }
        }
    }
}
