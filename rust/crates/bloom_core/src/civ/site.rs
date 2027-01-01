//! Finding ground for what does not simply stand in a row: great works, quays and lights, whatever wants
//! to be on a hill, and how much of what is their own a people builds in one town.

use super::arch::*;
use super::canvas::Stand;
use super::history::Kind;
use super::plan;
use super::style::*;
use super::town::{Planner, Street, LOT, PLAZA_T, ROAD, WALK, WILD};
use crate::rng::{hash, Rng};
use crate::world::block::DIR;
use crate::world::map::SEA;

/// The largest things a people knows how to build, beginning with the one that stands at the head of the
/// square in its capital in this world.
pub fn great_works(c: u8, seed: u64, plans: u8) -> Vec<u16> {
    let mut v = vec![match c { GRAU => MEGA_KEEP, CROWN => MEGA_DOME, METRO | KURO => MEGA_SPIRE, HEARTH => MEGA_HALL, YUKI => MEGA_TEMPLE, DEEP => MEGA_PIT, SALT => MEGA_HULK, _ => MEGA_ZIGGURAT }];
    v.extend((PLAIN as u16..COUNT as u16).filter(|a| builds(c, *a) && ARCHES[*a as usize].cat == Cat::Mega && (plans > 0 || !super::guild::marks::is_mark(*a))));
    // (and where towns are laid out as they are now, only what somebody would build who has to live with it)
    v.retain(|a| plans == 0 || super::own::sober(*a));
    if v.is_empty() {
        return v;
    }
    let k = hash(seed, &[0x6EA7, c as i64]) as usize % v.len();
    v.rotate_left(k);
    // what stands in the sea cannot stand on the square
    if let Some(k) = v.iter().position(|a| ARCHES[*a as usize].own.is_none_or(|o| o.site == Site::Crown)) {
        v.swap(0, k);
    }
    v
}

/// Which of its people's great works a town has, if any. A capital has two; the next few towns have one
/// each, which is written into their history as `great:2` and so on.
pub fn great_works_of(s: &super::history::Settlement, seed: u64, plans: u8) -> Vec<u16> {
    let v = great_works(s.culture, seed, plans);
    match s.kind {
        Kind::Capital => v.into_iter().take(2).collect(),
        Kind::Town if v.is_empty() => vec![],
        Kind::Town => s.purpose.strip_prefix("great:").and_then(|k| k.parse::<usize>().ok()).and_then(|k| v.get(if plans > 0 { k % v.len() } else { k }).copied()).into_iter().collect(),
        _ => vec![],
    }
}

impl Planner<'_> {
    /// What only these people build and this place has a use for: along the streets as `(kind, how far
    /// out)`, and by water or on a height as `(kind, where)`.
    pub(super) fn specialities(&mut self) -> (Vec<(u16, u8)>, Vec<(u16, Site)>) {
        let (c, people, capital) = (self.s.culture, self.s.people, self.s.kind == Kind::Capital);
        let (mut rows, mut odd) = (vec![], vec![]);
        // (its own dice: whatever is added to a table later does not move the rest of the town)
        for a in PLAIN as u16..COUNT as u16 {
            let q = &ARCHES[a as usize];
            let Some(own) = q.own.filter(|_| builds(c, a) && q.cat != Cat::Mega && !super::lately::due(c, a) && super::own::allowed(self.map.set.plans, a)) else { continue };
            let mut dice = Rng::new(self.s.seed).fork(q.name);
            let (from, per) = own.want;
            // a capital has one of each; elsewhere a place is known for some of them and not for others
            let n = if people >= from && (capital || dice.chance(0.62)) { (1 + (people - from) / per.max(1)).min(4) } else { capital as u32 };
            for _ in 0..n {
                match own.site {
                    Site::Centre | Site::Crown => rows.push((a, 0)),
                    Site::Inner => rows.push((a, 1)),
                    Site::Middle => rows.push((a, 2)),
                    Site::Outer => rows.push((a, 3)),
                    Site::Land => rows.push((a, 4)),
                    Site::Shore | Site::Quay if !self.s.coast && !self.t.wet.iter().any(|w| w) => {}
                    s => odd.push((a, s)),
                }
            }
        }
        (rows, odd)
    }

    /// People who settled in somebody else's city brought something of their own with them.
    pub(super) fn from_home(&mut self, fronts: &[super::town::Front]) {
        let wards: Vec<(usize, u8, f32)> = self.t.wards.iter().enumerate().filter(|w| w.1.culture != self.s.culture).map(|(k, w)| (k, w.culture, w.tier)).collect();
        for (k, c, tier) in wards {
            let mut v: Vec<u16> = (PLAIN as u16..COUNT as u16).filter(|a| builds(c, *a) && super::own::allowed(self.map.set.plans, *a) && { let q = &ARCHES[*a as usize]; q.cat != Cat::Mega && q.w.1 <= 22 && q.d.1 <= 30 && q.own.is_some_and(|o| matches!(o.site, Site::Centre | Site::Inner | Site::Middle)) }).collect();
            v.extend([TEAHOUSE, SHRINE, RESTAURANT, BATHHOUSE].into_iter().filter(|a| builds(c, *a)));
            let mut n = 0;
            while n < 3 && !v.is_empty() {
                let i = self.r.below(v.len().min(8));
                let a = v.swap_remove(i);
                n += self.put_in(a, c, tier + 0.4, k, fronts) as i32;
                if v.len() < 2 {
                    break;
                }
            }
            // and roofs over their heads, for they came to live here
            let dwell: &[u16] = match c {
                METRO | KURO => &[TENEMENT, ROW_HOUSE, APARTMENTS, CAPSULE],
                CROWN | GRAU => &[ROW_HOUSE, TENEMENT, TOWNHOUSE],
                _ => &[ROW_HOUSE, COTTAGE, TOWNHOUSE, LODGING],
            };
            let mut roofs = 0;
            for i in 0..12 {
                let a = dwell[i % dwell.len()];
                if roofs < 5 && builds(c, a) {
                    roofs += self.put_in(a, c, tier, k, fronts) as i32;
                }
            }
        }
    }
    /// Put up one building of some people's, somewhere in one neighbourhood.
    fn put_in(&mut self, a: u16, culture: u8, tier: f32, ward: usize, fronts: &[super::town::Front]) -> bool {
        let mut o = self.order(a, tier);
        o.culture = culture;
        let w = plan::footprint(&o).0;
        for (f, line, u0, u1, reach, _) in fronts {
            let m = (u0 + u1) / 2;
            let (x, z) = if f % 2 == 0 { (m, *line) } else { (*line, m) };
            if self.t.ward_ix(x, z) != Some(ward) {
                continue;
            }
            for u in (u0 - 2..=(u1 + 2 - w).max(u0 - 2)).step_by(3) {
                if self.place(&o, *f, u, *line, *reach, self.t.radius).is_some() {
                    return true;
                }
            }
        }
        false
    }

    /// The street that does not wake up until dark gets its houses while there is still room in it: one of a sort after
    /// another, for as long as they fit. Says what it got, so that the town does not count it twice.
    pub(super) fn evening(&mut self, fronts: &[super::town::Front]) -> Vec<u16> {
        let list: &[u16] = match self.s.culture {
            HEARTH => &[TAVERN, MUSIC_HALL, INN, STREETFOOD, RESTAURANT, TAVERN],
            CROWN => &[MUSIC_HALL, TAVERN, CLUB, RESTAURANT, CASINO, CAFE],
            METRO => &[CLUB, NOODLES, TAVERN, ARCADE, CASINO, MART, STREETFOOD],
            KURO => &[NOODLES, CLUB, STREETFOOD, ARCADE, TAVERN, CASINO, NOODLES],
            GRAU => &[TAVERN, MUSIC_HALL, CASINO, TAVERN, RESTAURANT],
            YUKI => &[TEAHOUSE, NOODLES, MUSIC_HALL, TAVERN, STREETFOOD, BATHHOUSE],
            DEEP => &[TAVERN, MUSIC_HALL, STREETFOOD, TAVERN, CLUB, CASINO],
            SALT => &[TAVERN, MUSIC_HALL, STREETFOOD, CLUB, TAVERN, CASINO],
            OSSU => &[TEAHOUSE, MUSIC_HALL, STREETFOOD, TAVERN, CLUB, RESTAURANT],
            _ => return vec![],
        };
        let n = if self.s.kind == Kind::Capital { 6 } else { 4 };
        let wards: Vec<(usize, f32, f32, f32)> = self.t.wards.iter().enumerate().filter(|w| w.1.kind == super::ward::Quarter::Night).map(|(k, w)| (k, w.x as f32, w.z as f32, w.tier)).collect();
        let mut got = vec![];
        // (what does not go in the first time may yet be built smaller)
        for k in 0..list.len() * 3 {
            let (a, again) = (&list[k % list.len()], (k / list.len()) as f32);
            let Some(&(ward, x, z, tier)) = wards.get(k % wards.len().max(1)) else { break };
            if got.len() >= n * wards.len().min(2) || again > 0.0 && got.iter().filter(|g| *g == a).count() >= list.iter().filter(|l| *l == a).count() * wards.len() {
                continue;
            }
            let o = self.order(*a, tier + 0.2 - again * 0.9);
            let w = plan::footprint(&o).0;
            // round the middle of it, door by door
            let mut at: Vec<(f32, usize, i32)> = vec![];
            for (i, (f, line, u0, u1, _, _)) in fronts.iter().enumerate() {
                for u in (u0 - 2..=(u1 + 2 - w).max(u0 - 2)).step_by(3) {
                    let m = u + w / 2;
                    let (px, pz) = if f % 2 == 0 { (m, *line) } else { (*line, m) };
                    // (where there is no room left in the street itself, round the corner from it)
                    let far = (px as f32 - x).hypot(pz as f32 - z);
                    if self.t.ward_ix(px, pz) == Some(ward) {
                        at.push((far, i, u));
                    } else if far < 78.0 {
                        at.push((far + 60.0, i, u));
                    }
                }
            }
            at.sort_by(|a, b| a.0.total_cmp(&b.0));
            if at.into_iter().any(|(_, i, u)| { let (f, line, _, _, reach, _) = fronts[i]; self.place(&o, f, u, line, reach, self.t.radius).is_some() }) {
                got.push(*a);
            }
        }
        got
    }

    /// Room for something huge away from the square. The streets that ran through there stop at a new
    /// road round the edge of it.
    pub(super) fn precinct(&mut self, a: u16) -> bool {
        self.apart(a, 4.0)
    }
    /// The same, for as much as somebody means to spend on it.
    pub(super) fn apart(&mut self, a: u16, tier: f32) -> bool {
        self.somewhere(a, tier, 28, &[0.44, 0.54, 0.64, 0.74, 0.84, 0.94], 6, 24)
    }
    /// And for what the town is not to be without: if there is no good ground for it, then looked for step by step, and on ground that is
    /// none too good, some of it steep, and some of it filled in.
    pub(super) fn apart_somehow(&mut self, a: u16, tier: f32) -> bool {
        self.apart(a, tier) || self.somewhere(a, tier, 96, &[0.36, 0.42, 0.48, 0.54, 0.60, 0.66, 0.72, 0.78, 0.84, 0.90, 0.96, 1.02], 60, 48)
    }
    /// So many ways round and so far out each time (shares of its radius), with at most so much water, and so much of a slope.
    pub(super) fn somewhere(&mut self, a: u16, tier: f32, ways: i32, out: &[f32], damp: i32, steep: i16) -> bool {
        let o = self.order(a, tier);
        let (w, d) = plan::footprint(&o);
        let (cx, cz, rad) = (self.s.x, self.s.z, self.t.radius);
        const PAD: i32 = 5;
        let turn = self.r.f32() * std::f32::consts::TAU;
        let mut best: Option<(f32, Stand)> = None;
        for k in 0..ways {
            let t = turn + k as f32 / ways as f32 * std::f32::consts::TAU;
            for far in out.iter().copied() {
                let (mx, mz) = (cx + (t.cos() * far * rad) as i32, cz + (t.sin() * far * rad) as i32);
                // it looks toward the middle of town
                let (dx, dz) = (cx - mx, cz - mz);
                let f = if dx.abs() > dz.abs() { if dx > 0 { 1 } else { 3 } } else if dz > 0 { 2 } else { 0 };
                let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
                let (x, z) = (mx - sw / 2, mz - sd / 2);
                let (mut wet, mut lo, mut hi, mut road, mut ok) = (0, i16::MAX, i16::MIN, 0, true);
                'ground: for b in (-PAD..sd + PAD).step_by(3) {
                    for q in (-PAD..sw + PAD).step_by(3) {
                        let Some(i) = self.i(x + q, z + b) else { ok = false; break 'ground };
                        if matches!(self.t.tile.at(i), LOT | PLAZA_T) {
                            ok = false;
                            break 'ground;
                        }
                        wet += self.t.wet.at(i) as i32;
                        road += (self.t.tile.at(i) == ROAD) as i32;
                        lo = lo.min(self.t.h2.at(i));
                        hi = hi.max(self.t.h2.at(i));
                    }
                }
                if !ok || wet > damp || hi - lo > steep {
                    continue;
                }
                let mut score = -(wet as f32) * 5.0 - (hi - lo) as f32 * 1.6 - road as f32 * 0.35 - (far - 0.66).abs() * 14.0;
                // (a great scrap works stands sooner among those who work than before anybody's window)
                if super::own::great::is_great(a) && self.quarter(mx as f32, mz as f32) == Some(super::ward::Quarter::Works) { score += 20.0; }
                if best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((score, Stand { x, y: (lo as i32 + hi as i32) / 4, z, rot: f as u8, w, d }));
                }
            }
        }
        let Some((_, mut s)) = best else { return false };
        let (sw, sd) = s.span();
        let (x0, z0, x1, z1) = (s.x - PAD, s.z - PAD, s.x + sw + PAD - 1, s.z + sd + PAD - 1);
        self.cut_streets((x0 as f32, z0 as f32, x1 as f32, z1 as f32));
        for z in z0..=z1 {
            for x in x0..=x1 {
                if let Some(i) = self.i(x, z) {
                    self.t.tile.set(i, WILD);
                    self.t.wet.set(i, false);
                }
            }
        }
        let (a0, b0, a1, b1) = (x0 as f32 + 2.0, z0 as f32 + 2.0, x1 as f32 - 1.0, z1 as f32 - 1.0);
        for (p, q) in [((a0, b0), (a1, b0)), ((a1, b0), (a1, b1)), ((a1, b1), (a0, b1)), ((a0, b1), (a0, b0))] {
            self.street(p, q, 2.4, 1.0);
        }
        // level with the road at its door
        let (dx, dz) = DIR[s.rot as usize];
        let door = (s.x + sw / 2 + dx * (sw / 2 + 2), s.z + sd / 2 + dz * (sd / 2 + 2));
        if let Some(i) = self.i(door.0, door.1) {
            s.y = (self.t.h2.at(i) as i32).div_euclid(2);
        }
        self.claim(&o, s);
        true
    }

    /// Take away whatever part of any street lies within a rectangle.
    fn cut_streets(&mut self, (x0, z0, x1, z1): (f32, f32, f32, f32)) {
        let old = std::mem::take(&mut self.lanes);
        for s in old {
            let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
            let len = dx.hypot(dz);
            // the stretch of it inside, as shares of its length
            let (mut t0, mut t1) = (0.0f32, 1.0f32);
            for (p, q, lo, hi) in [(s.a[0], dx, x0, x1), (s.a[1], dz, z0, z1)] {
                if q.abs() < 1e-3 {
                    if p < lo || p > hi {
                        (t0, t1) = (1.0, 0.0);
                    }
                } else {
                    let (u, v) = ((lo - p) / q, (hi - p) / q);
                    t0 = t0.max(u.min(v));
                    t1 = t1.min(u.max(v));
                }
            }
            if t0 >= t1 {
                self.lanes.push(s);
                continue;
            }
            let at = |t: f32| [s.a[0] + dx * t, s.a[1] + dz * t];
            if t0 * len > 7.0 {
                self.lanes.push(Street { b: at(t0), ..s.clone() });
            }
            if (1.0 - t1) * len > 7.0 {
                self.lanes.push(Street { a: at(t1), ..s });
            }
        }
    }

    /// Stand something where land meets water. A quay has its first rows on the bank and the rest over the
    /// water; anything else keeps its feet dry and the water in sight. `point`: as far out as may be.
    pub(super) fn by_water(&mut self, a: u16, quay: bool, point: bool) -> bool {
        let o = self.order(a, self.s.wealth);
        let (w, d) = plan::footprint(&o);
        let k = self.t.n / 2 - 4;
        if w.max(d) > k {
            return false;
        }
        let mut best: Option<(f32, Stand)> = None;
        for _ in 0..if d > 40 { 2200 } else { 700 } {
            let f = self.r.below(4);
            let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
            let (x, z) = (self.s.x + self.r.int(-k, k - sw), self.s.z + self.r.int(-k, k - sd));
            let s = Stand { x, y: 0, z, rot: f as u8, w, d };
            let (mut good, mut bad, mut taken) = (0, 0, false);
            let mut level = 0;
            // (every third row will do, and the last)
            'ground: for v in (0..d).step_by(3).chain([d - 1]) {
                for u in (0..w).step_by(3).chain([w - 1]) {
                    let (px, pz) = s.cell(u, v);
                    let Some(i) = self.i(px, pz).filter(|i| matches!(self.t.tile.at(*i), WILD | WALK)) else { taken = true; break 'ground };
                    let dry = !self.t.wet.at(i);
                    if dry == (!quay || v < 6) { good += 1 } else { bad += 1 }
                    if dry && v < 4 {
                        level = level.max(self.t.h2.at(i));
                    }
                }
            }
            if taken || good < bad * 5 || (0..d).any(|v| (0..w).any(|u| { let (px, pz) = s.cell(u, v); !matches!(self.at(px, pz), WILD | WALK) })) {
                continue;
            }
            let shore = if quay { 0.0 } else {
                let near = (0..16).any(|k| {
                    let t = k as f32 * 0.3927;
                    let r = 14.0 + w.max(d) as f32 * 0.8;
                    self.i(x + sw / 2 + (t.cos() * r) as i32, z + sd / 2 + (t.sin() * r) as i32).is_some_and(|i| self.t.wet.at(i))
                });
                if near { 0.0 } else { -60.0 }
            };
            let q = shore - self.dist((x + sw / 2) as f32, (z + sd / 2) as f32) * if point { -0.3 } else { 0.5 };
            if best.as_ref().is_none_or(|b| q > b.0) {
                let y = if quay { SEA as i32 + 1 } else { (level as i32).div_euclid(2).max(SEA as i32 + 1) };
                best = Some((q, Stand { y, ..s }));
            }
        }
        let Some((_, s)) = best.filter(|b| b.0 > -200.0) else { return false };
        self.settle(&o, s);
        true
    }

    /// Whoever still has no bed builds where there is any ground at all, and wears a path to it.
    pub(super) fn squeeze(&mut self) {
        let mut beds: u32 = self.t.lots.iter().map(|l| l.beds_for_locals()).sum();
        let k = (self.t.radius + 20.0) as i32;
        let mut misses = 0;
        while beds < self.s.people && misses < 14 {
            let tier = (self.t.tier_of(self.s.x, self.s.z) - 0.6).max(0.0);
            // the first tries are for something large; then anything with a roof
            let a = if misses < 4 && self.s.people - beds > 12 { if builds(self.s.culture, TENEMENT) { TENEMENT } else { LODGING } } else if builds(self.s.culture, COTTAGE) && misses % 2 == 0 { COTTAGE } else { ROW_HOUSE };
            let o = self.order(a, tier);
            let (w, d) = plan::footprint(&o);
            let mut best: Option<(f32, Stand)> = None;
            for _ in 0..260 {
                let f = self.r.below(4);
                let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
                let (x, z) = (self.s.x + self.r.int(-k, k - sw), self.s.z + self.r.int(-k, k - sd));
                let s = Stand { x, y: 0, z, rot: f as u8, w, d };
                let (mut lo, mut hi, mut ok) = (i16::MAX, i16::MIN, true);
                'ground: for v in (0..d).step_by(3).chain([d - 1]) {
                    for u in (0..w).step_by(3).chain([w - 1]) {
                        let (px, pz) = s.cell(u, v);
                        let Some(i) = self.i(px, pz).filter(|i| self.t.tile.at(*i) == WILD && !self.t.wet.at(*i)) else { ok = false; break 'ground };
                        lo = lo.min(self.t.h2.at(i));
                        hi = hi.max(self.t.h2.at(i));
                    }
                }
                // (every third step is enough to see that a place is no good, and not enough to see that it is)
                if !ok || hi - lo > 30 || !self.vacant(&s, |t| t == WILD) {
                    continue;
                }
                // near a street, and turned to face it
                let (cx, cz) = ((x + sw / 2) as f32, (z + sd / 2) as f32);
                let (dx, dz) = DIR[f];
                let door = (cx + (dx * (sw / 2 + 2)) as f32, cz + (dz * (sd / 2 + 2)) as f32);
                let near = self.lanes.iter().map(|s| { let (ex, ez) = (s.b[0] - s.a[0], s.b[1] - s.a[1]); let t = (((door.0 - s.a[0]) * ex + (door.1 - s.a[1]) * ez) / (ex * ex + ez * ez).max(0.01)).clamp(0.0, 1.0); (door.0 - s.a[0] - ex * t).hypot(door.1 - s.a[1] - ez * t) - s.half }).fold(200.0, f32::min);
                let q = near + (hi - lo) as f32 * 0.6;
                if best.as_ref().is_none_or(|b| q < b.0) {
                    best = Some((q, Stand { y: (lo as i32 + hi as i32).div_euclid(4), ..s }));
                }
            }
            match best {
                Some((q, s)) if q < 80.0 => {
                    self.settle(&o, s);
                    beds += self.t.lots.last().map_or(0, |l| l.beds_for_locals());
                }
                _ => misses += 1,
            }
        }
    }

    /// Stand something on the highest dry ground within reach, looking out from the town.
    pub(super) fn on_a_height(&mut self, a: u16) -> bool {
        let o = self.order(a, self.s.wealth);
        let (w, d) = plan::footprint(&o);
        let k = (self.t.radius + 18.0) as i32;
        let mut best: Option<(f32, Stand)> = None;
        for _ in 0..900 {
            let f = self.r.below(4);
            let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
            let (x, z) = (self.s.x + self.r.int(-k, k - sw), self.s.z + self.r.int(-k, k - sd));
            let s = Stand { x, y: 0, z, rot: f as u8, w, d };
            let (mut lo, mut hi, mut ok) = (i16::MAX, i16::MIN, true);
            'ground: for v in (0..d).step_by(3).chain([d - 1]) {
                for u in (0..w).step_by(3).chain([w - 1]) {
                    let (px, pz) = s.cell(u, v);
                    let Some(i) = self.i(px, pz).filter(|i| matches!(self.t.tile.at(*i), WILD | WALK) && !self.t.wet.at(*i)) else { ok = false; break 'ground };
                    lo = lo.min(self.t.h2.at(i));
                    hi = hi.max(self.t.h2.at(i));
                }
            }
            if !ok || hi - lo > 16 || !self.vacant(&s, |t| matches!(t, WILD | WALK)) {
                continue;
            }
            let far = self.dist((x + sw / 2) as f32, (z + sd / 2) as f32);
            let q = (lo + hi) as f32 * 0.5 - (hi - lo) as f32 * 0.8 - (far - self.t.radius * 0.7).max(0.0) * 0.15;
            if best.as_ref().is_none_or(|b| q > b.0) {
                best = Some((q, Stand { y: (lo as i32 + hi as i32).div_euclid(4), ..s }));
            }
        }
        let Some((_, s)) = best else { return false };
        self.settle(&o, s);
        true
    }

    /// Is all of it free, to the last metre, and dry, with room to step out of the door?
    pub(super) fn vacant(&self, s: &Stand, free: impl Fn(u8) -> bool) -> bool {
        let (w, d) = s.span();
        let (dx, dz) = DIR[s.rot as usize];
        let (cx, cz) = (s.x + w / 2, s.z + d / 2);
        let step = (1..=4).all(|k| (-1..=1).all(|q| {
            let (x, z) = if dx == 0 { (cx + q, if dz > 0 { s.z + d - 1 + k } else { s.z - k }) } else { (if dx > 0 { s.x + w - 1 + k } else { s.x - k }, cz + q) };
            self.i(x, z).is_some_and(|i| !matches!(self.t.tile.at(i), super::town::LOT | super::town::WALL_T) && !self.t.wet.at(i))
        }));
        step && (s.z..s.z + d).all(|z| (s.x..s.x + w).all(|x| self.i(x, z).is_some_and(|i| free(self.t.tile.at(i)) && !self.t.wet.at(i))))
    }

    /// Give a plot that stands apart its lane, and take the ground.
    fn settle(&mut self, o: &plan::Order, s: Stand) {
        let (sw, sd) = s.span();
        let (dx, dz) = DIR[s.rot as usize];
        self.lane_to((s.x + sw / 2 + dx * (sw / 2 + 1), s.z + sd / 2 + dz * (sd / 2 + 1)));
        self.claim(o, s);
    }
}
