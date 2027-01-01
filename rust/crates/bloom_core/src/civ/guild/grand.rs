//! What is larger than a house.
//!
//! Somebody draws it on squared paper, a letter to a square: a wing with rooms to both sides of a corridor, a hall as high as the whole of it, a tower, a
//! gate one drives in by, a court. The squares are as wide and as deep as it says beside the drawing. What comes of that is built by the same people in the same
//! way as their houses are (`tongue`), with the walls, the windows and the roofs they are used to, only that there is no end to it; inside there are
//! rooms everywhere (`rooms::grand`), a stair in every wing, a door wherever two parts touch, and a way out into every court. And where there is a
//! great room there is usually something in it that moves (`engine`).

use super::marks::built;
use super::roof::Form;
use super::wall::*;
use super::{tongue_of, Build, Twist};
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::own::Work;
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::props::p;

/// What is on top of a part.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lid {
    /// as these people put roofs on large things
    Own,
    /// what they put on a tower
    Cap,
    /// a parapet with teeth, and a walk behind it
    Teeth,
    Flat,
    /// a bowl upside down, so high for how wide
    Dome(f32),
    /// to a point
    Spire(f32),
    /// glass and iron, round
    Glass,
    /// the same of whatever the roofs are made of
    Vault,
    /// teeth with glass in them
    Saw,
    Gable(f32),
    Hip(f32),
    Swept(f32),
}
/// What there is in a court.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ground {
    /// clipped hedges, paths, a basin
    Garden,
    Paved,
    /// where carts stand
    Yard,
    Pool,
    /// a walk under arches all round a square of grass
    Cloister,
    /// gravel, flags, things to shoot at
    Parade,
    /// marble, under a roof of glass
    Atrium,
    Graves,
    /// wagons
    Rails,
    /// people selling things under cloth
    Stalls,
    Grove,
    /// beds of something in rows
    Beds,
    /// left as it is, for somebody to draw in
    Open,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// so many storeys: what is in the lowest and in the others, and what is on top
    Rooms(i32, &'static str, &'static str, Lid),
    /// one room as high as so many storeys
    Hall(i32, &'static str, Lid),
    Tower(i32, &'static str, &'static str, Lid),
    /// a tower that steps back as it goes up: so many storeys at a time, and how far in from the foot of it those are
    Steps(&'static [(i32, i32)], &'static str, &'static str, Lid),
    /// a way through under so many storeys
    Gate(i32, &'static str, Lid),
    Court(Ground),
}
/// A drawing: how wide and how deep the squares are, and a letter to each of them, the street at the top.
pub struct Sheet {
    pub cols: &'static [i32],
    pub rows: &'static [i32],
    pub plan: &'static [&'static str],
}
pub struct Grand {
    /// one of these, whichever it happens to be
    pub sheets: &'static [Sheet],
    pub parts: &'static [(char, Part)],
    /// the first floor over the street, the height of the ground storey and of the rest, inside
    pub high: (i32, i32, i32),
    /// which of its ways of building a people takes for it, if it matters
    pub way: Option<u8>,
}
impl Part {
    pub fn storeys(&self) -> i32 {
        match self { Part::Rooms(n, ..) | Part::Hall(n, ..) | Part::Tower(n, ..) | Part::Gate(n, ..) => *n, Part::Steps(v, ..) => v.iter().map(|s| s.0).sum(), Part::Court(_) => 1 }
    }
}
/// The storeys of a tower that steps back, and the walls each of them stands on: from, to, where.
pub fn steps(q: Rect, v: &[(i32, i32)]) -> Vec<(i32, i32, Rect)> {
    let mut f = 0;
    v.iter().map(|(n, by)| { f += n; (f - n, f, within(q, *by)) }).collect()
}
pub type Rect = (i32, i32, i32, i32);
/// Where everything is.
pub struct Laid {
    pub wings: Vec<(char, Part, Rect)>,
    pub courts: Vec<(char, Ground, Rect)>,
    pub all: Rect,
}
impl Laid {
    /// The first part of a letter: its walls, or the ground between them.
    pub fn of(&self, c: char) -> Rect {
        self.wings.iter().find(|w| w.0 == c).map(|w| w.2).or_else(|| self.courts.iter().find(|w| w.0 == c).map(|w| w.2)).unwrap_or(self.all)
    }
    pub fn each(&self, c: char) -> Vec<Rect> {
        self.wings.iter().filter(|w| w.0 == c).map(|w| w.2).chain(self.courts.iter().filter(|w| w.0 == c).map(|w| w.2)).collect()
    }
}
/// A rectangle so much smaller on every side.
pub fn within((x0, z0, x1, z1): Rect, by: i32) -> Rect {
    (x0 + by, z0 + by, x1 - by, z1 - by)
}
pub fn middle((x0, z0, x1, z1): Rect) -> (i32, i32) {
    ((x0 + x1) / 2, (z0 + z1) / 2)
}

/// Lay a drawing out on so much ground, the right way round or the other.
fn lay(sheet: &Sheet, parts: &[(char, Part)], (w, d): (i32, i32), flip: bool) -> Laid {
    let (sw, sd) = (sheet.cols.iter().sum::<i32>(), sheet.rows.iter().sum::<i32>());
    let (nx, nz) = (sheet.cols.len(), sheet.rows.len());
    let cols: Vec<i32> = if flip { sheet.cols.iter().rev().copied().collect() } else { sheet.cols.to_vec() };
    // (what is left over is before it and beside it; behind it is somebody else's wall)
    let (x0, z0) = ((w - 1 - sw) / 2, ((d - 1 - sd) * 3 / 5).max(0));
    let at = |v: &[i32], from: i32, i: usize| from + v[..i].iter().sum::<i32>();
    let g: Vec<Vec<char>> = sheet.plan.iter().map(|r| { let mut c: Vec<char> = r.chars().collect(); c.resize(nx, ' '); if flip { c.reverse(); } c }).collect();
    let mut seen = vec![vec![false; nx]; nz];
    let (mut wings, mut courts) = (vec![], vec![]);
    for j in 0..nz {
        for i in 0..nx {
            let c = g[j][i];
            if seen[j][i] || c == ' ' { continue }
            let Some(part) = parts.iter().find(|p| p.0 == c).map(|p| p.1) else { continue };
            let mut i1 = i;
            while i1 + 1 < nx && g[j][i1 + 1] == c && !seen[j][i1 + 1] { i1 += 1; }
            let mut j1 = j;
            while j1 + 1 < nz && (i..=i1).all(|k| g[j1 + 1][k] == c && !seen[j1 + 1][k]) && (i == 0 || g[j1 + 1][i - 1] != c) && (i1 + 1 == nx || g[j1 + 1][i1 + 1] != c) { j1 += 1; }
            for row in seen.iter_mut().take(j1 + 1).skip(j) { for s in row.iter_mut().take(i1 + 1).skip(i) { *s = true; } }
            let q = (at(&cols, x0, i), at(sheet.rows, z0, j), at(&cols, x0, i1 + 1), at(sheet.rows, z0, j1 + 1));
            match part { Part::Court(g) => courts.push((c, g, within(q, 1))), _ => wings.push((c, part, q)) }
        }
    }
    Laid { wings, courts, all: (x0, z0, x0 + sw, z0 + sd) }
}

/// Build it. `more` is what is different about this one: it comes when walls and roofs are there, and nobody has moved in yet.
pub fn raise(k: &mut Work, g: &Grand, more: &dyn Fn(&mut Build, &Laid)) {
    let sheet = &g.sheets[k.r.below(g.sheets.len())];
    let flip = k.r.chance(0.5);
    let l = lay(sheet, g.parts, (k.w, k.d), flip);
    let n = l.wings.iter().map(|w| w.1.storeys()).max().unwrap_or(1);
    let all = l.all;
    let heap = |b: &mut Build| {
        b.levels(n, g.high.0, g.high.1, g.high.2);
        b.sh.grand = true;
        b.sh.back_door = false;
        for (_, part, q) in &l.wings {
            let (mut q, along) = (*q, q.2 - q.0 >= q.3 - q.1);
            let (top, lid) = match *part {
                Part::Steps(v, a, u, lid) => {
                    let (foot, mut f) = (q, 0);
                    for (n, by) in v { q = within(foot, *by); b.wing(q, f, f + n).what = (if f == 0 { a } else { u }, u); f += n; }
                    (f, lid)
                }
                Part::Rooms(n, a, u, lid) | Part::Tower(n, a, u, lid) => { b.wing(q, 0, n).what = (a, u); (n, lid) }
                Part::Hall(n, a, lid) => { let w = b.wing(q, 0, n); w.what = (a, ""); w.open = true; (n, lid) }
                Part::Gate(n, u, lid) => { b.wing(q, 1, n).what = (u, u); (n, lid) }
                Part::Court(_) => continue,
            };
            let t = tongue_of(b.k.o.culture);
            match lid {
                Lid::Own => t.lid(b, q, top, along),
                Lid::Cap => t.cap(b, q, top),
                Lid::Dome(k) => { b.top(Form::Dome(k), q, top, true, 0.0); }
                Lid::Spire(k) => { b.top(Form::Pyramid(k), q, top, true, 0.0); }
                Lid::Glass => { let m = b.m.glass; b.top(Form::Barrel(0.8), q, top, along, 0.0).m = Some(if fast()[m as usize].kind == Kind::Glass { m } else { GLASS }); }
                Lid::Vault => { b.top(Form::Barrel(0.9), q, top, along, 0.0); }
                Lid::Saw => { b.top(Form::Saw(6), q, top, along, 0.0); }
                Lid::Gable(k) => { b.top(Form::Gable(k), q, top, along, 1.0); }
                Lid::Hip(k) => { b.top(Form::Hip(k), q, top, along, 1.0); }
                Lid::Swept(k) => { b.top(Form::Swept(k), q, top, along, 2.0); }
                Lid::Teeth | Lid::Flat => {}
            }
        }
    };
    let after = |b: &mut Build| {
        for (_, part, q) in &l.wings {
            match *part {
                Part::Hall(n, _, lid) => { b.tall_windows(*q, n); if matches!(lid, Lid::Glass) { b.skylight(*q, n); } b.pillars(*q, n); }
                Part::Gate(..) => b.passage(*q),
                _ => {}
            }
            if let Part::Hall(n, _, Lid::Glass) | Part::Rooms(n, _, _, Lid::Glass) = *part { b.glass_ends(*q, n); }
            if let Part::Rooms(n, _, _, lid) | Part::Tower(n, _, _, lid) = *part { b.order_of_columns(*q, n); if lid == Lid::Flat { b.edge_of_roof(*q, n); } }
            if let Part::Rooms(n, _, _, Lid::Teeth) | Part::Tower(n, _, _, Lid::Teeth) | Part::Hall(n, _, Lid::Teeth) | Part::Gate(n, _, Lid::Teeth) = *part { b.teeth(*q, n); }
        }
        for (_, g, q) in &l.courts { b.court(*g, *q); }
        for (_, _, q) in &l.courts { b.ways_out(*q); }
        more(b, &l);
    };
    // (whoever settles how high a house is before it is drawn has to hear how high this one is)
    let wish = g.way.or((k.o.culture == METRO).then_some(6)).map(|w| (w, n));
    built(k, Twist { body: Some(all), way: wish, masses: Some(&heap), more: Some(&after), over: 34, plain: true });
}

impl Build<'_> {
    /// Height of a floor, and of the roof over the last of so many.
    pub fn level(&self, f: i32) -> i32 {
        self.sh.ys[(f as usize).min(self.sh.ys.len() - 1)]
    }
    /// Does that wall have the open air before it on every one of so many storeys?
    fn bare_side(&self, x: i32, z: i32, d: usize, n: i32) -> bool {
        let (a, b) = DIR[d];
        (0..n).all(|f| !self.sh.mask(f, x + a, z + b))
    }
    /// A hall has windows as high as it is, with a pier between every two of them.
    fn tall_windows(&mut self, q: Rect, n: i32) {
        if n < 2 || self.sh.sealed { return }
        let m = self.m;
        let (lo, hi) = (self.level(0) + 3, self.level(n) - 2);
        let arched = !matches!(self.k.o.culture, METRO | KURO | YUKI | DEEP);
        let head = matches!(self.k.o.culture, GRAU | CROWN);
        for d in 0..4usize {
            let along = if d % 2 == 0 { q.2 - q.0 + 1 } else { q.3 - q.1 + 1 };
            let at = |u: i32| match d { 0 => (q.0 + u, q.1), 2 => (q.0 + u, q.3), 1 => (q.2, q.1 + u), _ => (q.0, q.1 + u) };
            let (ox, oz) = DIR[d];
            for (u0, w) in rhythm(along, 3, 3, 2) {
                if !(u0 - 1..=u0 + w).all(|u| { let (x, z) = at(u); self.bare_side(x, z, d, n) }) { continue }
                // (not where the door is)
                if self.sh.doors.iter().any(|s| s.2 == d && { let u = if d % 2 == 0 { s.0 - q.0 } else { s.1 - q.1 }; u >= u0 - 2 && u <= u0 + w + 1 }) { continue }
                for u in u0 - 1..=u0 + w {
                    let (x, z) = at(u);
                    let edge = u < u0 || u >= u0 + w;
                    for y in lo..=hi {
                        // whatever somebody has hung there for a house comes down
                        if self.outside(x + ox, y, z + oz) && self.k.c.inside(x + ox, y, z + oz) && !matches!(self.k.c.get(x + ox, y, z + oz), KEEP) { self.k.put(x + ox, y, z + oz, AIR); }
                        let round = arched && y == hi && (u == u0 || u == u0 + w - 1);
                        let s = if edge || round { m.trim } else if (y - lo) % 5 == 4 { st(m.metal, shape::PANEL + ((d + 2) % 4) as u16) } else if head && y >= hi - 1 { st(GLASS_LANCET, shape::PANEL + ((d + 2) % 4) as u16) } else { st(if fast()[m.glass as usize].kind == Kind::Glass { m.glass } else { WINDOW }, shape::PANEL + ((d + 2) % 4) as u16) };
                        self.k.put(x, y, z, s);
                    }
                    self.k.put(x, lo - 1, z, m.sill);
                }
            }
        }
    }
    /// Nothing between the floor and the glass.
    fn skylight(&mut self, q: Rect, n: i32) {
        let y = self.level(n);
        let m = self.m.metal;
        for z in q.1 + 1..q.3 {
            for x in q.0 + 1..q.2 {
                let rib = if q.2 - q.0 >= q.3 - q.1 { (x - q.0) % 6 == 0 } else { (z - q.1) % 6 == 0 };
                self.k.put(x, y, z, if rib { st(m, if q.2 - q.0 >= q.3 - q.1 { shape::BEAM_Z } else { shape::BEAM_X }) } else { AIR });
                // (and what the roof has left under itself goes as well)
                for h in y + 1..(y + 24).min(self.k.c.h) { if self.k.c.get(x, h, z) == KEEP { self.k.put(x, h, z, AIR); } }
            }
        }
    }
    /// The two ends of a roof of glass are of glass as well: ribs like a fan, and panes between them.
    fn glass_ends(&mut self, q: Rect, n: i32) {
        let (y0, m, rib) = (self.level(n) + 1, self.m.gable, self.m.metal);
        let (cx, cz) = ((q.0 + q.2) as f32 * 0.5, (q.1 + q.3) as f32 * 0.5);
        let along_x = q.2 - q.0 >= q.3 - q.1;
        for side in 0..2 {
            for a in if along_x { q.1..=q.3 } else { q.0..=q.2 } {
                let (x, z) = if along_x { (if side == 0 { q.0 } else { q.2 }, a) } else { (a, if side == 0 { q.1 } else { q.3 }) };
                for y in y0..(y0 + 26).min(self.k.c.h) {
                    if id(self.k.c.get(x, y, z)) != m || self.k.c.get(x, y, z) == KEEP { continue }
                    let (u, h) = (if along_x { a as f32 - cz } else { a as f32 - cx }, (y - y0) as f32 + 0.5);
                    let (r, t) = (u.hypot(h), h.atan2(u) / std::f32::consts::PI * 9.0);
                    let bar = (t - t.round()).abs() * r < 1.3 || r < 2.2 || ((r - 7.5).abs() < 0.5);
                    self.k.put(x, y, z, if bar { rib } else { GLASS });
                }
            }
        }
    }
    /// What stands before a long front from the foot of it to the eaves, so that it is not only long: pilasters, buttresses, posts, fins, whatever these people
    /// hold a wall up with. Only where there is a wall behind it all the way.
    fn order_of_columns(&mut self, q: Rect, n: i32) {
        if n < 2 { return }
        let m = self.m;
        let c = self.k.o.culture;
        let (lo, hi) = (self.level(0) + 1, self.level(n));
        for d in 0..4usize {
            let along = if d % 2 == 0 { q.2 - q.0 + 1 } else { q.3 - q.1 + 1 };
            if along < 14 { continue }
            let at = |u: i32| match d { 0 => (q.0 + u, q.1), 2 => (q.0 + u, q.3), 1 => (q.2, q.1 + u), _ => (q.0, q.1 + u) };
            let (ox, oz) = DIR[d];
            let mut last = -9;
            for u in 1..along - 1 {
                if u - last < 6 { continue }
                let (x, z) = at(u);
                if !self.bare_side(x, z, d, n) || self.sh.doors.iter().any(|s| s.2 == d && (s.0 - x).abs() + (s.1 - z).abs() < 3) { continue }
                // (a window on any floor, and it goes somewhere else)
                let solid = (lo..hi).filter(|y| { let s = self.k.c.get(x, *y, z); s != KEEP && full_opaque(s) }).count() as i32;
                if solid < hi - lo { continue }
                last = u;
                let face = |s: State| rotate(s, d as u8);
                for y in lo..=hi {
                    let (p, r) = (x + ox, z + oz);
                    if !self.k.c.inside(p, y, r) || !self.outside(p, y, r) { continue }
                    let (foot, head) = (y - lo < 2, hi - y < 2);
                    let s = match c {
                        HEARTH | YUKI | SALT => if foot { m.base } else { face(half(m.frame)) },
                        GRAU => if y - lo < (hi - lo) * 2 / 3 { m.wall } else if y - lo == (hi - lo) * 2 / 3 { face(slope(m.trim)) } else { face(half(m.trim)) },
                        METRO => face(half(m.trim)),
                        KURO => if (y - lo) % 9 == 4 { face(half(m.accent)) } else { face(flat(m.metal)) },
                        DEEP => if (y - lo) % 5 == 0 { RIVETED } else { face(half(m.metal)) },
                        OSSU => if head { m.trim } else { face(half(m.wall)) },
                        _ => if foot || head { m.trim } else { face(half(m.trim)) },
                    };
                    self.k.put(p, y, r, s);
                    // a buttress stands on a broader foot, and has a little spire on it
                    if c == GRAU && y - lo < (hi - lo) / 3 && self.k.c.inside(p + ox, y, r + oz) && self.outside(p + ox, y, r + oz) { self.k.put(p + ox, y, r + oz, if y - lo + 1 == (hi - lo) / 3 { face(slope(m.trim)) } else { m.wall }); }
                }
            }
        }
    }
    /// Round a flat roof a balustrade, or a parapet; those who have flat roofs on everything have seen to that themselves.
    fn edge_of_roof(&mut self, q: Rect, n: i32) {
        if matches!(self.k.o.culture, METRO | KURO | OSSU) { return }
        let (m, y) = (self.m, self.level(n));
        for z in q.1..=q.3 {
            for x in q.0..=q.2 {
                if (x != q.0 && x != q.2 && z != q.1 && z != q.3) || self.sh.mask(n, x, z) || !DIR.iter().any(|(a, b)| !self.sh.mask(n - 1, x + a, z + b)) { continue }
                let corner = (x == q.0 || x == q.2) && (z == q.1 || z == q.3) || (x + z) % 7 == 0;
                let s = match self.k.o.culture { CROWN => if corner { m.trim } else { BALUSTER }, GRAU => if (x + z) % 2 == 0 { st(m.trim, shape::WALL) } else { m.wall }, DEEP => st(RAILING, shape::PANE), _ => st(m.rail, shape::PANE) };
                self.k.soft(x, y + 1, z, s);
                if corner && matches!(self.k.o.culture, CROWN | GRAU) { self.k.soft(x, y + 2, z, st(m.trim, shape::SLAB)); }
            }
        }
    }
    /// Wire in coils along the edge of a flat roof, where nobody is meant to come down from.
    pub fn edge_wire(&mut self, q: Rect, n: i32) {
        let y = self.level(n) + 1;
        for z in q.1..=q.3 { for x in q.0..=q.2 {
            if (x != q.0 && x != q.2 && z != q.1 && z != q.3) || self.sh.mask(n, x, z) { continue }
            self.k.soft(x, y, z, if (x + z) % 4 == 0 { st(STEEL_DARK, shape::POST) } else { st(NETTING, shape::PANE) });
            if (x + z) % 4 == 0 { self.k.soft(x, y + 1, z, st(NETTING, shape::THIN)); }
        } }
    }
    /// What holds the roof of a hall up: pillars in two rows if it is wide, a rib from wall to wall over each pair, lamps on chains.
    fn pillars(&mut self, q: Rect, n: i32) {
        let (w, d) = (q.2 - q.0 - 1, q.3 - q.1 - 1);
        let along_x = w >= d;
        let (long, wide) = if along_x { (w, d) } else { (d, w) };
        let (y0, y1) = (self.level(0) + 1, self.level(n) - 1);
        let m = self.m;
        let at = |l: i32, a: i32| if along_x { (q.0 + 1 + l, q.1 + 1 + a) } else { (q.0 + 1 + a, q.1 + 1 + l) };
        let step = if long > 60 { 8 } else { 6 };
        let n = (long - 2) / step;
        let from = (long - n * step) / 2;
        let (shaft, cap) = match self.k.o.culture { HEARTH | YUKI | SALT => (m.frame, m.frame), METRO | KURO | DEEP => (STEEL_DARK, RIVETED), GRAU => (GOTHIC_BRICK, GOTHIC_TRIM), OSSU => (SANDSTONE_BRICK, SANDSTONE_GLYPH), _ => (COLUMN, CAPITAL) };
        for i in 0..=n {
            let l = from + i * step;
            if wide >= 17 {
                let off = (wide / 4).max(4);
                for a in [off, wide - 1 - off] {
                    let (x, z) = at(l, a);
                    for y in y0..=y1 { self.k.put(x, y, z, if y >= y1 - 1 || y == y0 { cap } else { shaft }); }
                    for (d, (p, r)) in DIR.iter().enumerate() { self.k.soft(x + p, y1, z + r, st(cap, shape::STAIR_TOP + ((d + 2) % 4) as u16)); self.k.soft(x + p, y1 - 1, z + r, AIR); }
                }
            }
            for a in 0..wide { let (x, z) = at(l, a); if self.k.c.get(x, y1, z) == AIR { self.k.put(x, y1, z, st(shaft, if along_x { shape::BEAM_Z } else { shape::BEAM_X })); } }
            if i < n && y1 - y0 > 6 {
                let (x, z) = at(l + step / 2, wide / 2);
                let drop = ((y1 - y0) / 2).clamp(2, 9);
                if self.k.c.get(x, y1, z) == AIR { self.k.hang(x, y1, z, drop, self.k.s.lamp_in); }
            }
        }
    }
    /// A way through under a house: flags, an arch at either end, a lamp, and the two leaves of a gate that stands open.
    fn passage(&mut self, q: Rect) {
        let m = self.m;
        let top = self.level(1) - 1;
        let (cx, half) = ((q.0 + q.2) / 2, ((q.2 - q.0) / 2 - 1).min(4));
        for z in q.1..=q.3 {
            for x in q.0..=q.2 {
                let side = (x - cx).abs();
                let solid = side > half;
                let arch = !solid && side == half;
                self.k.put(x, 0, z, if solid { m.base } else { m.pave });
                for y in 1..=top {
                    let end = z == q.1 || z == q.3;
                    let s = if solid { if y == 1 { m.base } else { m.wall } } else if arch && y == top && end { st(m.trim, shape::STAIR_TOP + if x < cx { W } else { E } as u16) } else { AIR };
                    self.k.put(x, y, z, s);
                }
            }
        }
        for z in [q.1, q.3] { for x in [cx - half - 1, cx + half + 1] { for y in 1..=top { self.k.put(x, y, z, if y % 3 == 0 { m.trim } else { m.accent }); } } }
        for z in (q.1 + 3..q.3 - 1).step_by(5) { self.k.soft(cx, top, z, st(m.metal, shape::CEIL)); self.k.soft(cx, top - 1, z, self.k.s.lamp_in); }
        for x in [cx - half, cx + half] { for y in 1..(top - 1).min(5) { self.k.put(x, y, q.1 + 1, st(BARS, shape::PANE)); self.k.put(x, y, q.1 + 2, st(BARS, shape::PANE)); } }
    }
    /// A parapet somebody can stand behind and shoot over.
    pub fn teeth(&mut self, q: Rect, n: i32) {
        let (m, y) = (self.m, self.level(n));
        for z in q.1..=q.3 {
            for x in q.0..=q.2 {
                let edge = x == q.0 || x == q.2 || z == q.1 || z == q.3;
                if !edge || self.sh.mask(n, x, z) { continue }
                let out = DIR.iter().any(|(a, b)| !self.sh.mask(n - 1, x + a, z + b));
                if !out { continue }
                self.k.put(x, y + 1, z, m.wall);
                if (x + z).rem_euclid(3) != 0 { self.k.put(x, y + 2, z, m.wall); self.k.put(x, y + 3, z, st(m.cornice, shape::SLAB)); }
            }
        }
    }
    /// A door from every part that stands at a court out into it, where there is a wall for one: one goes in and out of a great house all day.
    fn ways_out(&mut self, q: Rect) {
        let m = self.m;
        for f in self.faces(0) {
            // a wall with that court before it
            let cells: Vec<i32> = (1..f.len - 1).filter(|u| { let (x, z) = f.at(*u, 1); x >= q.0 && x <= q.2 && z >= q.1 && z <= q.3 }).collect();
            if cells.len() < 3 || f.front { continue }
            let wings: Vec<Rect> = self.sh.wings.iter().filter(|w| w.from == 0).map(|w| (w.x0, w.z0, w.x1, w.z1)).collect();
            for w in wings {
                let mine: Vec<i32> = cells.iter().copied().filter(|u| { let (x, z) = f.at(*u, 0); x >= w.0 && x <= w.2 && z >= w.1 && z <= w.3 && { let (x, z) = f.at(*u, -1); x > w.0 && x < w.2 && z > w.1 && z < w.3 } }).collect();
                if mine.len() < 3 { continue }
                let n = mine.len();
                let mut at = vec![mine[n / 2]];
                if n > 40 { at.extend([mine[n / 6], mine[n - n / 6]]); }
                for u in at {
                    for y in f.lo + 1..=f.lo + 4.min(f.high()) { for k in [-1, 1] { self.wall(&f, u + k, y, if y == f.lo + 4 { m.trim } else { m.wall }); } for o in 1..=2 { for k in -1..=1 { self.bare(&f, u + k, y, o); } } }
                    self.wall(&f, u, f.lo + 3, pane(if fast()[m.glass as usize].kind == Kind::Glass { m.glass } else { WINDOW }));
                    self.door(&f, u, m.door);
                    self.off(&f, u + 1, f.lo + 3, 1, m.lamp);
                }
            }
        }
    }

    /// What is in a court.
    pub fn court(&mut self, g: Ground, q: Rect) {
        let m = self.m;
        let (x0, z0, x1, z1) = q;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let (cx, cz) = middle(q);
        let old = !matches!(self.k.o.culture, METRO | KURO);
        let joint = if old { m.base } else { PAVER_DARK };
        let grass = if self.k.o.culture == OSSU { SAND } else { GRASS };
        let mut flags = |b: &mut Self, every: i32| for z in z0..=z1 { for x in x0..=x1 { b.k.put(x, 0, z, if (x - x0) % every == 0 || (z - z0) % every == 0 { joint } else { m.pave }); } };
        match g {
            Ground::Open => {}
            Ground::Paved => { flags(self, 6); self.seats(q); }
            Ground::Garden | Ground::Grove => {
                let wide = w.min(d) > 16;
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        let rim = (x - x0).min(x1 - x).min(z - z0).min(z1 - z);
                        let cross = (x - cx).abs() <= 1 || (z - cz).abs() <= 1;
                        let ring = wide && ((x - cx) as f32).hypot((z - cz) as f32) < 6.0;
                        let path = rim <= 1 || cross || ring;
                        self.k.put(x, 0, z, if path { m.pave } else { grass });
                        let hedge = !path && (rim == 2 || (x - cx).abs() == 2 || (z - cz).abs() == 2);
                        if hedge && g == Ground::Garden { self.k.put(x, 1, z, HEDGE); }
                    }
                }
                let t = self.k.native();
                if g == Ground::Garden {
                    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { let (x, z) = (cx + a * (w / 4), cz + b * (d / 4)); if w > 14 && d > 14 { self.k.tree(t, x, 1, z); } }
                    if wide { self.fountain(cx, cz, 3); } else { self.k.soft(cx, 1, cz, stone_in_the_middle(self.k.o.culture)); }
                    let beds = [TULIP, LAVENDER, PEONY, DAISY];
                    let k = self.k.r.below(4);
                    self.k.meadow(q, 1, 0.34, &[beds[k], beds[(k + 1) % 4], SHORT_GRASS]);
                } else {
                    for z in (z0 + 4..z1 - 2).step_by(7) { for x in (x0 + 4..x1 - 2).step_by(7) { if (x - cx).abs() > 2 && (z - cz).abs() > 2 { let t = self.k.native(); self.k.tree(t, x, 1, z); } } }
                    self.k.meadow(q, 1, 0.3, &[FERN, SHORT_GRASS, TALL_GRASS]);
                }
                self.seats(q);
            }
            Ground::Yard => {
                for z in z0..=z1 { for x in x0..=x1 { let r = self.k.r.f32(); self.k.put(x, 0, z, if r < 0.16 { GRAVEL } else if old { COBBLE } else { CONCRETE_DARK }); } }
                let of: &[u16] = if old { &[p::CRATE_S, p::BARREL, p::CART, p::HAY_PILE, p::LOG_PILE, p::SACK, p::BARROW] } else { &[p::CRATE_S, p::BARREL, p::CONE, p::CART, p::TRASH, p::TOOLBOX] };
                for _ in 0..(w * d / 46).min(40) {
                    let (x, z) = (self.k.r.int(x0 + 1, x1 - 1), self.k.r.int(z0 + 1, z1 - 1));
                    // (against the walls, and the middle stays open)
                    if (x - x0).min(x1 - x).min(z - z0).min(z1 - z) > 4 { continue }
                    if self.clear(x, 1, z) { let k = of[self.k.r.below(of.len())]; let t = self.k.r.int(0, 3) as f32; self.k.prop(k, x as f32 + 0.5, 1.0, z as f32 + 0.5, t); }
                }
            }
            Ground::Pool => {
                flags(self, 5);
                if w > 12 && d > 12 { self.k.pool((x0 + 4, z0 + 4, x1 - 4, z1 - 4), 0, 2, m.base); for (x, z) in [(x0 + 3, z0 + 3), (x1 - 3, z0 + 3), (x0 + 3, z1 - 3), (x1 - 3, z1 - 3)] { self.k.put(x, 1, z, st(m.trim, shape::WALL)); self.k.put(x, 2, z, m.lamp); } }
                self.seats(q);
            }
            Ground::Cloister => {
                let deep = 4;
                let h = (self.level(1) - 2).clamp(4, 6);
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        let rim = (x - x0).min(x1 - x).min(z - z0).min(z1 - z);
                        self.k.put(x, 0, z, if rim < deep { m.pave } else if rim == deep { m.base } else if (x - cx).abs() <= 1 || (z - cz).abs() <= 1 { m.pave } else { grass });
                        if rim < deep { self.k.put(x, h + 1, z, m.cornice); self.k.put(x, h + 2, z, st(m.roof, shape::SLAB)); }
                    }
                }
                let o = deep;
                let (a, b, c, e) = (x0 + o, z0 + o, x1 - o, z1 - o);
                if c - a > 6 && e - b > 6 {
                    for (p, q) in [((a, b), (c, b)), ((a, e), (c, e)), ((a, b), (a, e)), ((c, b), (c, e))] { self.k.arcade(p, q, 1, 3, h - 3, m.trim); }
                    for (x, z) in [(a, b), (c, b), (a, e), (c, e)] { for y in 1..=h { self.k.put(x, y, z, m.trim); } }
                    // (one steps out of it in the middle of each side)
                    for x in cx - 1..=cx + 1 { for z in [b, e] { for y in 1..=3 { self.k.put(x, y, z, AIR); } } }
                    for z in cz - 1..=cz + 1 { for x in [a, c] { for y in 1..=3 { self.k.put(x, y, z, AIR); } } }
                }
                self.fountain(cx, cz, 2);
                let t = self.k.native();
                if w > 24 && d > 24 { for (i, j) in [(-1, -1), (1, 1)] { self.k.tree(t, cx + i * (w / 5), 1, cz + j * (d / 5)); } }
                self.k.meadow((a + 1, b + 1, c - 1, e - 1), 1, 0.25, &[LAVENDER, SHORT_GRASS, DAISY]);
            }
            Ground::Parade => {
                for z in z0..=z1 { for x in x0..=x1 { let r = self.k.r.f32(); self.k.put(x, 0, z, if r < 0.3 { COARSE_DIRT } else { GRAVEL }); } }
                for x in [cx - w / 4, cx, cx + w / 4] { self.pole(x, z0 + 3, 11); }
                for x in (x0 + 4..x1 - 3).step_by(5) { self.k.prop(p::TARGET, x as f32 + 0.5, 1.0, z1 as f32 - 0.5, 0.0); }
                for z in (z0 + 6..z1 - 4).step_by(6) { self.k.prop(p::DUMMY, x0 as f32 + 1.5, 1.0, z as f32 + 0.5, 1.0); }
            }
            Ground::Atrium => {
                for z in z0..=z1 { for x in x0..=x1 { let k = (x / 3 + z / 3) % 2 == 0; self.k.put(x, 0, z, if k { MARBLE } else if (x + z) % 9 == 0 { BLACK_MARBLE } else { TRAVERTINE }); } }
                // the roof over it stands on the walls round it, where the lowest of them ends
                let f = self.sh.wings.iter().filter(|w| w.x0 <= x1 + 1 && w.x1 >= x0 - 1 && w.z0 <= z1 + 1 && w.z1 >= z0 - 1).map(|w| w.to).min().unwrap_or(2);
                let y = self.level(f);
                let along_x = w >= d;
                let metal = m.metal;
                self.k.barrel_vault((x0 - 1, z0 - 1, x1 + 1, z1 + 1), along_x, y + 1, (w.min(d) as f32 * 0.34).min(12.0), move |i, c| if i % 6 == 0 || c % 7 == 0 { metal } else { GLASS });
                self.fountain(cx, cz, 3);
                let t = self.k.native();
                for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { let (x, z) = (cx + a * (w / 3), cz + b * (d / 3)); for i in -1..=1 { for j in -1..=1 { self.k.put(x + i, 1, z + j, if i == 0 && j == 0 { DIRT } else { st(m.trim, shape::SLAB) }); } } self.k.tree(t, x, 2, z); }
                self.seats(q);
            }
            Ground::Graves => {
                for z in z0..=z1 { for x in x0..=x1 { self.k.put(x, 0, z, if (x - cx).abs() <= 1 { m.pave } else { grass }); } }
                for z in (z0 + 2..z1).step_by(4) { for x in (x0 + 2..x1).step_by(3) { if (x - cx).abs() > 2 && self.k.r.chance(0.8) { let s = self.k.r.below(3); self.k.put(x, 1, z, st(m.base, if s == 0 { shape::POST } else { shape::WALL })); if s == 2 { self.k.put(x, 2, z, st(m.base, shape::SLAB)); } } } }
                let t = self.k.native();
                self.k.tree(t, x0 + 4, 1, z1 - 4);
                self.k.meadow(q, 1, 0.2, &[DRY_GRASS, SHORT_GRASS]);
            }
            Ground::Rails => {
                for z in z0..=z1 { for x in x0..=x1 { self.k.put(x, 0, z, GRAVEL); } }
                let along_x = w >= d;
                let (long, wide) = if along_x { (w, d) } else { (d, w) };
                for t in (2..wide - 4).step_by(7) {
                    super::marks::track(&mut self.k, if along_x { (x0, 0, z0 + t) } else { (x0 + t, 0, z0) }, along_x, long);
                    if t % 2 == 0 { self.wagon(if along_x { (x0 + long / 4, z0 + t) } else { (x0 + t, z0 + long / 4) }, along_x); self.wagon(if along_x { (x0 + long * 2 / 3, z0 + t) } else { (x0 + t, z0 + long * 2 / 3) }, along_x); }
                }
            }
            Ground::Stalls => {
                flags(self, 7);
                let cloth = [AWNING_RED, AWNING_INDIGO, AWNING_OCHRE, AWNING_GREEN];
                let mut i = self.k.r.below(4);
                for z in (z0 + 4..z1 - 3).step_by(8) { for x in (x0 + 3..x1 - 5).step_by(8) { if (x + 2 - cx).abs() < 3 { continue } i += 1; self.stall(x, z, cloth[i % 4]); } }
            }
            Ground::Beds => {
                for z in z0..=z1 { for x in x0..=x1 { let path = (x - cx).abs() <= 1 || (z - z0) % 9 == 0 || (x - x0).min(x1 - x).min(z - z0).min(z1 - z) == 0; self.k.put(x, 0, z, if path { m.pave } else if (z - z0) % 9 == 5 { WATER } else { FARMLAND }); if !path && (z - z0) % 9 != 5 { let of = [LAVENDER, TULIP, SUNFLOWER, TALL_GRASS]; let k = of[((x - x0) / 7 + (z - z0) / 9) as usize % 4]; if self.k.r.chance(0.8) { self.k.soft(x, 1, z, k); } } } }
            }
        }
    }
    /// Somewhere to sit round the edge of a court, and light to sit in.
    fn seats(&mut self, (x0, z0, x1, z1): Rect) {
        for x in (x0 + 4..x1 - 2).step_by(9) { for (z, t) in [(z0 + 1, 2.0f32), (z1 - 1, 0.0)] { if self.clear(x, 1, z) { self.k.prop(p::BENCH, x as f32 + 0.5, 1.0, z as f32 + 0.5, t); } if self.clear(x + 4, 1, z) && x + 4 < x1 { self.k.prop(p::STREET_LAMP, x as f32 + 4.5, 1.0, z as f32 + 0.5, t); } } }
    }
    /// A basin with a column in it that the water runs down.
    pub fn fountain(&mut self, cx: i32, cz: i32, r: i32) {
        let m = self.m;
        for z in -r - 1..=r + 1 {
            for x in -r - 1..=r + 1 {
                let q = (x as f32).hypot(z as f32);
                if q > r as f32 + 1.2 { continue }
                let rim = q > r as f32 + 0.2;
                self.k.put(cx + x, -1, cz + z, m.base);
                self.k.put(cx + x, 0, cz + z, if rim { m.base } else { WATER });
                self.k.put(cx + x, 1, cz + z, if rim { st(m.trim, shape::SLAB) } else { AIR });
            }
        }
        for y in 0..=2 + r / 2 { self.k.put(cx, y, cz, if y < 2 + r / 2 { st(m.trim, shape::WALL) } else { m.trim }); }
        let top = 2 + r / 2;
        for (a, b) in DIR { self.k.put(cx + a, top - 1, cz + b, st(m.trim, shape::SLAB_TOP)); }
        self.k.put(cx, top + 1, cz, st(m.lamp, 0));
    }
    /// A flag on a pole, and the wind.
    pub fn pole(&mut self, x: i32, z: i32, high: i32) {
        for y in 1..=high { self.k.soft(x, y, z, st(self.m.metal, shape::THIN)); }
        let cloth = [AWNING_RED, AWNING_INDIGO, CARPET_GREY, AWNING_GREEN][self.k.o.culture as usize % 4];
        let late = self.k.r.f32();
        let b = (1..5).flat_map(|i| (0..3).map(move |h| ([i as i16, -h as i16, 0], st(cloth, shape::PLATE)))).collect();
        self.moves(v(x as f32 + 0.5, high as f32 + 0.5, z as f32 + 0.5), Motion::Swing { axis: 1, far: 0.5, every: 5.0, late }, b, false);
    }
    /// A stall: a counter under striped cloth, and somebody's goods on it.
    fn stall(&mut self, x: i32, z: i32, cloth: Id) {
        let post = st(self.m.frame, shape::POST);
        for (a, b) in [(0, 0), (4, 0), (0, 3), (4, 3)] { for y in 1..=3 { self.k.put(x + a, y, z + b, post); } }
        for a in -1..=5 { for b in -1..=4 { self.k.put(x + a, 4, z + b, st(if a % 2 == 0 { cloth } else { SAILCLOTH }, shape::SLAB)); } }
        for a in 1..4 { self.k.put(x + a, 1, z, st(self.m.frame, shape::CUBE)); }
        let goods = [p::BASKET, p::CRATE_S, p::SACK, p::BARREL];
        for a in 1..4 { let k = goods[self.k.r.below(4)]; self.k.prop(k, (x + a) as f32 + 0.5, 1.0, z as f32 + 2.5, 0.0); }
    }
    /// A wagon with something in it, on rails that are there already.
    pub fn wagon(&mut self, (x, z): (i32, i32), along_x: bool) {
        let load = [ORE_COAL, GRAVEL, IRON, SPRUCE_LOG][self.k.r.below(4)];
        for i in 0..8 { for c in 1..4 { let (px, pz) = if along_x { (x + i, z + c) } else { (x + c, z + i) }; let edge = i == 0 || i == 7 || c == 1 || c == 3; self.k.put(px, 2, pz, st(STEEL_DARK, shape::SLAB_TOP)); self.k.put(px, 3, pz, if edge { RUST_PLATE } else { load }); } }
    }
}
/// What stands in the middle of a small garden.
fn stone_in_the_middle(c: u8) -> State {
    match c { YUKI | KURO => st(STONE_BRICK, shape::WALL), OSSU => SANDSTONE_GLYPH, _ => st(STONE_TRIM, shape::WALL) }
}
