//! Where in the two houses something has grown: round the backbones that carry the floors, under the ceilings, over the edge of the shaft, out of the walls. What it looks like is in the machines' crate
//! (`bloom_mill/src/growth.rs`); here somebody goes through the finished house and looks where there is room for it. Nothing of it is in anybody's way: not in that of whoever hangs from the rail, nor of a
//! machine that moves, nor of whoever walks there. And there is more of it on every floor one goes down.

use super::course::{layout, Layout};
use super::cut::Sweep;
use super::numbers::*;
use super::{course, lamps, within};
use crate::civ::canvas::*;
use crate::civ::plan::{build, Order};
use crate::rng::hash01;
use crate::world::block::*;
use bloom_mill::growth::{arm, Bow, Column, Hook, Rib, Ridge, Spine, Storey};
use bloom_mill::station;
use glam::{IVec3, Vec3};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// What grows in one of the houses, floor by floor: the hall on the street first, the foundry last. Worked out the first time somebody asks, and that takes a moment: not on the thread that draws.
pub fn storeys(n: u8) -> &'static [Storey] {
    // (in the great ones it has not grown yet)
    if bloom_mill::plan::is_great(n) { return &[]; }
    static BOTH: [OnceLock<Vec<Storey>>; 2] = [const { OnceLock::new() }; 2];
    let n = n.min(1);
    BOTH[n as usize].get_or_init(|| {
        let h = house(n);
        let (arch, culture) = if n == 1 { (crate::civ::own::machina::RECLAIM_YARD, crate::civ::style::KURO) } else { (crate::civ::own::machina::RECYCLER, crate::civ::style::METRO) };
        // (where it is richer or older it is drawn otherwise, but there is as much room)
        let p = build(&Order { arch, culture, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
        let t = There::of(h, layout(n), &p.c);
        (0..=h.decks.len()).map(|i| t.storey(i)).collect()
    })
}

/// A house, for whoever looks for room in it.
struct There<'a> {
    h: &'a House,
    c: &'a Canvas,
    goes: Sweep,
    /// what stands there, by the cubic metre
    stands: FxHashMap<IVec3, Vec<[f32; 6]>>,
}
impl There<'_> {
    fn of<'a>(h: &'a House, l: &'a Layout, c: &'a Canvas) -> There<'a> {
        let mut stands: FxHashMap<IVec3, Vec<[f32; 6]>> = FxHashMap::default();
        let mut put = |b: [f32; 6]| {
            let (lo, hi) = (Vec3::new(b[0], b[1], b[2]).floor().as_ivec3(), Vec3::new(b[3], b[4], b[5]).floor().as_ivec3());
            for y in lo.y..=hi.y { for z in lo.z..=hi.z { for x in lo.x..=hi.x { stands.entry(IVec3::new(x, y, z)).or_default().push(b); } } }
        };
        for m in &l.machines {
            let Some(k) = station::by_id(m.make) else { continue };
            let r = k.bones(&m.spec);
            let f = r.solve(&r.still(), &[]);
            for q in &r.lumps {
                let t = m.at * f.bones[q.bone as usize];
                let v = (0..8).map(|i| t.transform_point3(Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z })));
                let (a, b) = v.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
                put([a.x, a.y, a.z, b.x, b.y, b.z]);
            }
            // (and somebody works there)
            for p in [m.desk(), m.hand(), m.beside(), m.watch()] { put([p.x - 0.5, p.y, p.z - 0.5, p.x + 0.5, p.y + 2.0, p.z + 0.5]); }
        }
        for q in &c.props { put(crate::life::space::prop_box(q)); }
        // (nor in the well of the cage, nor before its door)
        if let Some(((x0, z0, x1, z1), out, stops)) = h.cage() {
            let d = way(out) * 1.5;
            let (a, b) = (Vec3::new(x0 as f32, 0.0, z0 as f32), Vec3::new(x1 as f32 + 1.0, 0.0, z1 as f32 + 1.0));
            let (lo, hi) = (a.min(a + d), b.max(b + d));
            put([lo.x - 0.1, stops[stops.len() - 1] as f32, lo.z - 0.1, hi.x + 0.1, stops[0] as f32 + 7.0, hi.z + 0.1]);
        }
        for q in lamps::lamps(h.number()) { if let Some((_, hook)) = q.fixture { let p = Vec3::from(hook.translation); put([p.x - 0.42, p.y - 1.3, p.z - 0.42, p.x + 0.42, p.y + 0.1, p.z + 0.42]); } }
        There { h, c, goes: Sweep::of(l), stands }
    }
    fn block(&self, p: Vec3) -> bool {
        let q = p.floor().as_ivec3();
        let s = self.c.get(q.x, q.y, q.z);
        if s == KEEP { return p.y < 0.0; }
        s != AIR && !passable(s)
    }
    /// Is it a wall that hides what comes out of it?
    fn wall(&self, p: Vec3) -> bool {
        let q = p.floor().as_ivec3();
        let s = self.c.get(q.x, q.y, q.z);
        s == KEEP && p.y < 0.0 || s != KEEP && full_opaque(s)
    }
    /// Is there room for a ball so large: no wall in its middle, nothing that stands or goes by anywhere in it?
    fn free(&self, p: Vec3, r: f32) -> bool {
        if self.block(p) { return false; }
        if !self.goes.free(p, r) { return false; }
        let (lo, hi) = ((p - r).floor().as_ivec3(), (p + r).floor().as_ivec3());
        !(lo.y..=hi.y).any(|y| (lo.z..=hi.z).any(|z| (lo.x..=hi.x).any(|x| self.stands.get(&IVec3::new(x, y, z)).into_iter().flatten().any(|b| {
            let q = p.clamp(Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
            q.distance_squared(p) < r * r
        }))))
    }

    /// What one sees from the street, and what the hall over the shaft is held up by from within.
    fn front(&self, out: &mut Storey) {
        let h = self.h;
        out.bows.extend(super::street::bones(h).into_iter().map(|path| Bow { path, iron: h.kuro }));
        let r = super::street::ridge(h);
        out.ridges.push(Ridge { path: r, back: Vec3::Y, from: if h.kuro { 1.35 } else { 1.75 }, to: if h.kuro { 1.7 } else { 2.0 } });
        // ---- the opening through which they are brought: hooks under its lintel
        let (l, z) = (h.lane, h.intake.1 as f32);
        for i in 0..4 { out.hooks.push(Hook { at: Vec3::new(l.0 as f32 + 0.35 + i as f32 * 0.78, 5.0, z + 0.30 + 0.35 * (i % 2) as f32), long: 0.5 + 0.35 * hash01(0x6121, &[i as i64, h.kuro as i64]), size: 0.13 }); }
        // ---- the way in for whoever does not go through a door: two horns at the gate of the yard, bars of iron from wall to wall over the alley behind it, and what hangs from those
        let x1 = h.hut.0 as f32;
        let (a, b) = (x1 - 3.25, x1 + 0.35);
        let mid = (a + b) * 0.5;
        let top = if h.kuro { 5.7 } else { 7.1 };
        for (x, s) in [(a, 1.0f32), (b, -1.0)] { out.bows.push(Bow { path: vec![(Vec3::new(x, 0.4, 1.75), 0.30), (Vec3::new(x - s * 0.18, 2.4, 1.45), 0.29), (Vec3::new(x + s * 0.10, 4.4, 1.20), 0.24), (Vec3::new(x + s * 0.75, top - 0.8, 1.15), 0.17), (Vec3::new(mid - s * 0.12, top, 1.35), 0.04)], iron: h.kuro }); }
        for (j, z) in [11.9f32, 14.1, 16.3].into_iter().enumerate() {
            let y = 5.6 + 0.2 * j as f32;
            out.bows.push(Bow { path: vec![(Vec3::new(0.95, y, z), 0.09), (Vec3::new(x1 * 0.5, y - 0.25, z), 0.08), (Vec3::new(x1 + 0.05, y, z), 0.09)], iron: true });
            for q in 0..3 { let x = 1.8 + q as f32 * (x1 - 3.0) / 2.0 + 0.3 * j as f32; out.hooks.push(Hook { at: Vec3::new(x.min(x1 - 0.7), y - 0.30, z), long: 0.7 + 0.7 * hash01(0x6122, &[j as i64, q as i64, h.kuro as i64]), size: 0.16 }); }
        }
        // ---- the hall from within: ribs up the walls and under the roof, all the way to the ridge
        let (x0, z0, x2, z1) = h.hut;
        let (mid, half, top) = ((x0 + x2) as f32 * 0.5 + 0.5, (x2 - x0 - 1) as f32 * 0.5, h.eaves as f32);
        for (j, z) in (z0 + 4..z1 - 1).step_by(4).enumerate() { for s in [-1.0f32, 1.0] {
            let z = z as f32 + 0.5;
            let wall = |y: f32| Vec3::new(mid + s * (half - 0.12), y, z);
            let from = 6.2 + 1.6 * hash01(0x6123, &[j as i64, s as i64, h.kuro as i64]);
            let mut path = vec![(wall(from), 0.05), (wall(from + 1.4), 0.20), (wall(top * 0.72), 0.26)];
            if h.kuro { path.extend([(wall(top - 3.0), 0.30), (wall(top) - Vec3::new(s * 1.6, 0.7, 0.0), 0.32), (wall(top) - Vec3::new(s * 4.6, 0.35, 0.0), 0.28), (Vec3::new(mid + s * 0.5, top + 0.55, z), 0.24)]); }
            else { path.extend([0.92f32, 0.74, 0.52, 0.28, 0.05].iter().map(|t| (Vec3::new(mid + s * t * half, top + 0.35 + 9.0 * (1.0 - t.powf(2.3)), z), 0.32 - 0.08 * (1.0 - t)))); }
            if path.iter().all(|(p, _)| self.goes.free(*p, 0.2)) { out.bows.push(Bow { path, iron: false }); }
        } }
    }

    /// One floor: 0 the hall on the street, and one more than there are floors the foundry.
    fn storey(&self, i: usize) -> Storey {
        let h = self.h;
        let last = i == h.decks.len();
        let deep = i as f32 / h.decks.len() as f32;
        // (from the top of the slab to the underside of the next)
        let (y0, y1) = if last { (h.hall as f32 + 1.0, h.decks[i - 1] as f32) } else if i == 0 { (1.0, h.lid as f32) } else { (h.decks[i] as f32 + 1.0, h.decks[i - 1] as f32) };
        let dice = |a: i64, b: i64| hash01(0x6120 + h.kuro as u64, &[i as i64, a, b]);
        let s = h.sh;
        let (lo, hi) = (Vec3::new(s.0 as f32, 0.0, s.1 as f32), Vec3::new(s.2 as f32 + 1.0, 0.0, s.3 as f32 + 1.0));
        let mut out = Storey::default();

        // ---- the backbones, at the corners of the shaft; their spurs point into it
        for (x, z) in [(s.0, s.1), (s.2, s.1), (s.2, s.3), (s.0, s.3)] {
            let at = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5);
            let back = Vec3::new(if x == s.0 { 1.0 } else { -1.0 }, 0.0, if z == s.1 { 1.0 } else { -1.0 }).normalize();
            let side = Vec3::Y.cross(back);
            let clear = |r: f32| { let mut y = y0 + 0.4; while y < y1 { for a in [-1.1f32, -0.55, 0.0, 0.55, 1.1] { if !self.free(at.with_y(y) + (back * a.cos() + side * a.sin()) * r, 0.10) { return false; } } y += 0.6; } true };
            let mut room = 0.72;
            while room < 1.7 && clear(room + 0.1) { room += 0.1; }
            // (under the edges of the shaft to both sides, and out over the gallery, as far as there is nothing)
            let arms = [(back + side).normalize(), (back - side).normalize(), -back].into_iter().filter_map(|w| [1.0f32, 0.8, 0.65].into_iter().map(|k| w * k).find(|w| arm(at.with_y(y1), *w, w.length() * (2.2 + 1.0 * deep)).iter().skip(4).all(|(p, r)| self.free(*p, *r)))).collect();
            out.columns.push(Column { at: [at.x, at.z], from: if last { y0 } else { y0 - 0.5 }, to: if i == 0 { y1 } else { y1 + 0.5 }, room, back, arms, deep });
        }
        if i == 0 { self.front(&mut out); return out; }

        // ---- ribs: from the edge of the shaft under the ceiling to the wall, and down that
        let step = 2.3 - 1.0 * deep;
        for d in 0..4 {
            let out_ = way(d);
            let (a, b) = match d { N => (lo, Vec3::new(hi.x, 0.0, lo.z)), S => (Vec3::new(lo.x, 0.0, hi.z), hi), W => (lo, Vec3::new(lo.x, 0.0, hi.z)), _ => (Vec3::new(hi.x, 0.0, lo.z), hi) };
            let long = a.distance(b);
            let n = ((long - 2.0) / step).floor() as i32;
            for j in 0..=n {
                let u = 1.0 + (long - 2.0) * (j as f32 + 0.35 * (dice(d as i64 * 40 + j as i64, 1) - 0.5)) / n.max(1) as f32;
                let edge = a.lerp(b, (u / long).clamp(0.05, 0.95)).with_y(y1);
                // how far it goes before something is in its way, or the wall
                let mut t = 0.3;
                let (mut met, mut hit) = (false, false);
                while t < 16.0 {
                    let p = edge + out_ * t - Vec3::Y * 0.26;
                    if self.wall(p) { hit = true; break; }
                    if !self.free(p, 0.13) || !self.block(edge + out_ * t + Vec3::Y * 0.4) { met = true; break; }
                    t += 0.2;
                }
                if t < 1.7 || !(met || hit) { continue; }
                let wall = if hit { let q = edge + out_ * t; if out_.x.abs() > 0.5 { q.with_x(if out_.x > 0.0 { q.x.floor() } else { q.x.floor() + 1.0 }) } else { q.with_z(if out_.z > 0.0 { q.z.floor() } else { q.z.floor() + 1.0 }) } } else { edge + out_ * (t - 0.35) };
                let most = if last { 7.0 } else { 0.7 + 2.6 * deep * dice(d as i64 * 40 + j as i64, 2) };
                let mut down = 0.0;
                if hit { while down < most && self.free(wall - out_ * 0.2 - Vec3::Y * (down + 0.5), 0.12) && self.wall(wall + out_ * 0.4 - Vec3::Y * (down + 0.5)) { down += 0.25; } }
                let most = 0.30 + 0.55 * deep + 0.3 * dice(d as i64 * 40 + j as i64, 3);
                let mut claw = 0.0;
                while claw < most && self.free(edge - out_ * 0.1 - Vec3::Y * (claw + 0.45), 0.10) { claw += 0.1; }
                out.ribs.push(Rib { edge, wall, claw: if claw > 0.25 { claw } else { 0.0 }, down: if down > 0.4 { down } else { 0.0 }, deep });
            }
        }

        // ---- spines on the walls, wherever there is a piece of one with nothing before it from the floor to the ceiling
        let mut may = vec![];
        for z in 1..h.d - 1 { for x in 1..h.w - 1 { for d in 0..4 {
            if within(h.sh, x, z) { continue; }
            let out_ = way(d);
            let foot = Vec3::new(x as f32 + 0.5, y0, z as f32 + 0.5) - out_ * 0.5;
            let top = if last { y0 + 8.0 } else { y1 };
            let side = Vec3::Y.cross(out_);
            let mut y = y0 + 0.2;
            let mut ok = self.block(foot + out_ * 0.4 - Vec3::Y * 0.4);
            while ok && y < top - 0.1 { let p = foot.with_y(y); ok = self.free(p + out_ * 0.30, 0.34) && [-0.9f32, 0.0, 0.9].iter().all(|q| self.wall(p - out_ * 0.3 + side * *q) && !self.block(p + out_ * 0.3 + side * *q)); y += 0.45; }
            if ok { may.push((dice(x as i64 * 100 + z as i64, d as i64 + 10), foot, out_, top - y0)); }
        } } }
        may.sort_by(|a, b| a.0.total_cmp(&b.0));
        let many = 2 + (6.0 * deep) as usize;
        for (_, foot, out_, high) in may { if out.spines.len() < many && out.spines.iter().all(|q| q.foot.distance(foot) > 3.4) { out.spines.push(Spine { foot, high, out: out_, deep }); } }

        // ---- pipe along the walls, over everybody's head
        for d in 0..4 {
            let out_ = way(d);
            let along = Vec3::Y.cross(out_).abs();
            let (rows, cells) = if out_.x.abs() > 0.5 { (1..h.w - 1, 1..h.d - 1) } else { (1..h.d - 1, 1..h.w - 1) };
            for row in rows { for level in 0..2 {
                let y = y1 - 1.35 - 0.36 * level as f32;
                let at = |c: i32| { let m = Vec3::new(if out_.x.abs() > 0.5 { row as f32 + 0.5 } else { c as f32 + 0.5 }, y, if out_.x.abs() > 0.5 { c as f32 + 0.5 } else { row as f32 + 0.5 }); m - out_ * (0.5 - 0.30) };
                let good = |c: i32| { let p = at(c); self.wall(p - out_ * 0.6) && [-0.45f32, -0.1, 0.25].iter().all(|q| self.free(p + along * *q, 0.19)) && out.spines.iter().all(|s| (s.foot - p).with_y(0.0).length() > 0.9) };
                let mut from = None;
                for c in cells.start..=cells.end {
                    let g = c < cells.end && good(c);
                    match (g, from) {
                        (true, None) => from = Some(c),
                        (false, Some(f)) => {
                            from = None;
                            if c - f < 4 || dice(row as i64 * 1000 + f as i64, 50 + d as i64 * 2 + level) > 0.22 + 0.25 * deep { continue; }
                            let (a, b) = (at(f) - along * 0.2, at(c - 1) + along * 0.2);
                            let r = 0.075 + 0.075 * dice(row as i64 * 1000 + f as i64, 60 + d as i64);
                            out.pipes.push((vec![a - out_ * 0.45, a, b, b - out_ * 0.45], r, dice(row as i64 * 1000 + f as i64, 70 + d as i64 * 2 + level) < 0.25 + 0.5 * deep));
                        }
                        _ => {}
                    }
                }
            } }
        }

        // ---- hooks on chains, from a rib here and there: over everybody's head, and wherever nothing goes by
        let mid = |r: &Rib, t: f32| r.edge.lerp(r.wall, t) - Vec3::Y * 0.12;
        let ribs = out.ribs.clone();
        for (j, r) in ribs.iter().enumerate() {
            if dice(j as i64, 95) > 0.22 + 0.30 * deep { continue; }
            let at = mid(r, 0.22 + 0.5 * dice(j as i64, 96));
            let long = if last { 3.0 + 6.0 * dice(j as i64, 97) } else { 0.7 + 1.5 * dice(j as i64, 97) };
            let n = (long / 0.4).ceil() as i32;
            if at.y - long > y0 + 3.2 && (0..=n).all(|q| self.free(at - Vec3::Y * (0.15 + (long + 0.25) * q as f32 / n as f32), 0.16)) { out.hooks.push(Hook { at, long, size: 0.15 }); }
        }

        // ---- cords from rib to rib, that have been too long for it
        for (j, w) in ribs.windows(2).enumerate() {
            if dice(j as i64, 90) > 0.30 + 0.4 * deep || w[0].edge.distance(w[1].edge) > 3.2 { continue; }
            let t = 0.1 + 0.6 * dice(j as i64, 91);
            let (a, b) = (mid(&w[0], t), mid(&w[1], (t + 0.3 * dice(j as i64, 92)).min(0.8)));
            let sag = 0.15 + 0.45 * dice(j as i64, 93);
            if (0..=6).all(|q| { let t = q as f32 / 6.0; self.free(a.lerp(b, t) - Vec3::Y * (sag * 4.0 * t * (1.0 - t) + 0.08), 0.08) }) { out.cords.push((a, b, sag)); }
        }
        out
    }
}

/// Which storey of these somebody is in who is at such a height in the house's own room.
pub fn storey_at(n: u8, y: f32) -> usize {
    let h = house(n);
    h.decks.iter().position(|d| y >= *d as f32 + 0.5).unwrap_or(h.decks.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On every floor there is something, and more of it the farther down one goes; nothing of it stands where anybody walks, hangs or works.
    #[test]
    fn there_is_more_of_it_on_every_floor_down() {
        for n in 0..2 {
            let v = storeys(n);
            let h = house(n);
            assert_eq!(v.len(), h.decks.len() + 1);
            for (i, s) in v.iter().enumerate() {
                assert_eq!(s.columns.len(), 4);
                if i == 0 { continue; }
                assert!(s.ribs.len() >= if i == h.decks.len() { 5 } else { 8 }, "house {n}, storey {i}: {} ribs, {} spines, {} pipes, {} cords", s.ribs.len(), s.spines.len(), s.pipes.len(), s.cords.len());
                assert!(s.spines.len() + s.pipes.len() >= 2, "house {n}, storey {i}: {} spines, {} pipes", s.spines.len(), s.pipes.len());
            }
            let solid = course::solid(n);
            for q in v.iter().flat_map(|s| &s.spines) { assert!(solid.iter().all(|b| { let p = q.foot + q.out * 0.2 + Vec3::Y * 1.2; !(p.x > b[0] && p.x < b[3] && p.y > b[1] && p.y < b[4] && p.z > b[2] && p.z < b[5]) }), "{q:?}"); }
        }
    }
}
