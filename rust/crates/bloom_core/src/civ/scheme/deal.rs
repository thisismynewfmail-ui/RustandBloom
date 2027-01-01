//! Who gets which piece of ground.
//!
//! First everything that wants a certain place, in the order of how much it wants it: a bank a corner on the square, a tannery the water and
//! nobody upwind, a school a street without a market in it. Each looks at every front there is and takes the best address, at one end of what is
//! still free, so that what is left over is in one piece. Then people to live in all the rest: a front is divided among as many houses as fit,
//! exactly, each as wide as such people build and as deep as the block allows. Two houses that stand against one another have a wall in common, and a house
//! on a corner looks on both streets; but that is written down last, when everybody has a neighbour.

use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::civ::canvas::Stand;
use crate::civ::guild::marks;
use crate::civ::own::{great, machina, sober};
use crate::civ::plan::{self, Order};
use crate::civ::ward::likes;

/// There is no town with more houses than this.
const MOST: usize = 4000;

/// Who lives along a front.
#[derive(Clone, Debug)]
pub struct Row {
    /// kinds of house, and how often each
    pub of: &'static [(u16, u8)],
    /// how wide a plot is, and how deep
    pub w: (i32, i32),
    pub d: (i32, i32),
    /// wall to wall
    pub wall: bool,
    /// room between one house and the next, for a hedge and somebody's beans
    pub gap: i32,
    /// a garden before the door so deep
    pub set: i32,
    /// so many storeys at least and at most; nought is each house's own affair
    pub high: (u8, u8),
    /// how many of a hundred are a shop underneath
    pub shops: u8,
}

/// (the plans were drawn for smaller houses: these are as many parts of a hundred wider, and deeper)
const WIDER: i32 = 128;
const DEEPER: i32 = 142;
const fn grown(v: (i32, i32), by: i32) -> (i32, i32) {
    (v.0 * by / 100, v.1 * by / 100)
}
/// Houses that stand wall to wall.
pub const fn wall(of: &'static [(u16, u8)], w: (i32, i32), d: (i32, i32), high: (u8, u8), shops: u8) -> Row {
    Row { of, w: grown(w, WIDER), d: grown(d, DEEPER), wall: true, gap: 0, set: 0, high, shops }
}
/// Houses that stand by themselves, so far from one another and so far back.
pub const fn free(of: &'static [(u16, u8)], w: (i32, i32), d: (i32, i32), gap: i32, set: i32, high: (u8, u8)) -> Row {
    Row { of, w: grown(w, WIDER), d: grown(d, DEEPER), wall: false, gap, set, high, shops: 0 }
}
impl Row {
    pub const fn shops(self, shops: u8) -> Row {
        Row { shops, ..self }
    }
    pub const fn set(self, set: i32) -> Row {
        Row { set, ..self }
    }
    /// The same row where people build closer together, or higher, than they would of themselves.
    fn in_this_world(mut self, w: &Genesis) -> Row {
        if (w.dense - 1.0).abs() > 0.01 {
            let k = (1.9 - 0.9 * w.dense).max(0.0);
            self.gap = (self.gap as f32 * k).round() as i32;
            self.set = (self.set as f32 * k).round() as i32;
            self.wall |= self.gap == 0 && w.dense > 1.4;
            if self.wall && w.dense < 0.55 { (self.wall, self.gap, self.set) = (false, 2 + ((0.55 - w.dense) * 7.0) as i32, self.set.max(2)); }
        }
        if (w.height - 1.0).abs() > 0.01 && self.high.1 > 0 {
            let by = |v: u8| ((v as f32 * w.height).round() as u8).max(1);
            self.high = (by(self.high.0), by(self.high.1));
        }
        self
    }
}

/// What a trade looks for. Each from nought to one, or to minus one if it would rather not.
struct Taste {
    /// a street that many people walk along
    main: f32,
    square: f32,
    corner: f32,
    water: f32,
    /// how far from the middle, in parts of the radius
    out: f32,
    /// how far from another of its own kind, metres
    apart: f32,
}
fn taste(a: u16) -> Taste {
    let t = |main: f32, square: f32, corner: f32, water: f32, out: f32, apart: f32| Taste { main, square, corner, water, out, apart };
    match kin(a) {
        TOWN_HALL | GUILDHALL | COURTHOUSE => t(0.8, 1.0, 0.1, 0.0, 0.05, 400.0),
        MARKET_HALL => t(0.9, 0.9, 0.2, 0.0, 0.14, 260.0),
        BANK | JEWELLER | HOTEL | DEPARTMENT => t(1.0, 0.7, 0.7, 0.0, 0.12, 150.0),
        POST_OFFICE | LIBRARY | MUSEUM | THEATRE | MUSIC_HALL => t(0.7, 0.6, 0.4, 0.0, 0.22, 200.0),
        CAFE | RESTAURANT => t(0.9, 0.9, 0.7, 0.4, 0.22, 70.0),
        TAVERN | INN => t(0.8, 0.5, 1.0, 0.3, 0.38, 110.0),
        BAKERY | GROCER | GENERAL | MART | PHARMACY => t(0.9, 0.3, 0.8, 0.0, 0.42, 120.0),
        NOODLES | STREETFOOD | TEAHOUSE => t(0.4, 0.3, 0.4, 0.5, 0.35, 90.0),
        CHAPEL | TEMPLE | SHRINE => t(0.1, 0.6, 0.5, 0.0, 0.40, 190.0),
        SCHOOL | ORPHANAGE | CLINIC => t(-0.6, 0.0, 0.3, 0.0, 0.45, 220.0),
        HOSPITAL | ACADEMY | LABORATORY | OBSERVATORY => t(0.1, 0.1, 0.5, 0.0, 0.50, 260.0),
        WATCH_HOUSE | FIRE_STATION => t(0.7, 0.3, 0.8, 0.0, 0.40, 260.0),
        BARRACKS | PRISON => t(0.0, 0.0, 0.2, 0.0, 0.72, 400.0),
        SMITHY | JOINERY | GARAGE | MASON | COBBLER | WEAVER | POTTERY => t(0.1, -0.5, 0.2, 0.1, 0.55, 120.0),
        TANNERY | SOAPWORKS | BREWERY | SMOKEHOUSE | SAWMILL | FISHERY | BOATYARD => t(-0.4, -0.9, 0.1, 1.0, 0.78, 130.0),
        FACTORY | FOUNDRY | WAREHOUSE | GENERATOR | GLASSWORKS | BINDERY => t(-0.2, -1.0, 0.1, 0.5, 0.80, 70.0),
        CLUB | CASINO | ARCADE | GYM | BATHHOUSE => t(0.5, 0.1, 0.3, 0.0, 0.34, 130.0),
        GRANARY | DAIRY | WINERY | BARN | STABLE | COOP | GREENHOUSE => t(-0.4, -0.8, 0.0, 0.0, 0.90, 40.0),
        EMBASSY => t(0.2, 0.2, 0.3, 0.0, 0.45, 160.0),
        TOILETS => t(0.3, 0.5, 0.0, 0.0, 0.30, 220.0),
        _ => match ARCHES[a as usize].cat {
            Cat::Shop | Cat::Table => t(0.9, 0.4, 0.3, 0.0, 0.30, 110.0),
            Cat::Civic | Cat::Play => t(0.5, 0.4, 0.4, 0.0, 0.35, 180.0),
            Cat::Craft | Cat::Works => t(0.0, -0.4, 0.1, 0.1, 0.68, 110.0),
            Cat::Farm => t(-0.4, -0.8, 0.0, 0.0, 0.95, 40.0),
            _ => t(0.2, 0.2, 0.3, 0.0, 0.45, 120.0),
        },
    }
}

impl Draft<'_, '_> {
    /// What the place is to have, how many of each, beginning with what would be missed most.
    fn programme(&mut self) -> Vec<u16> {
        let (c, people, capital) = (self.culture(), self.p.s.people, self.capital());
        let had = |d: &Self, a: u16| d.p.t.lots.iter().filter(|l| kin(l.order.arch) == a).count() as u32;
        let mut first = vec![];
        let mut more = vec![];
        for (a, from, per, _) in NEEDS {
            let q = &ARCHES[*a as usize];
            // (parks, fields, gates and the like are somebody else's business: `green`, and the bones)
            if !builds(c, *a) || people < *from || q.mass[0] == Mass::Special { continue }
            let n = (1 + (people - from) / per).min(9).saturating_sub(had(self, *a));
            for k in 0..n { if k == 0 { first.push(*a) } else { more.push(*a) } }
        }
        if capital {
            for a in 0..PLAIN as u16 {
                let q = &ARCHES[a as usize];
                let shore = matches!(a, BOATYARD | FISHERY);
                if builds(c, a) && q.mass[0] != Mass::Special && !matches!(q.cat, Cat::Mega | Cat::Husk | Cat::Home) && !matches!(a, WATERMILL | WELLHOUSE) && !(shore && !self.p.s.coast) && !first.contains(&a) && had(self, a) == 0 { first.push(a); }
            }
        }
        // what is theirs alone, of what anybody would build who has to live with it
        let mut own = vec![];
        for a in PLAIN as u16..COUNT as u16 {
            let q = &ARCHES[a as usize];
            let Some(o) = q.own.filter(|_| builds(c, a) && q.cat != Cat::Mega && sober(a) && !great::is_great(a) && !matches!(c, METRO | KURO if machina::both(c).contains(&a))) else { continue };
            if a >= marks::common::FORT || matches!(o.site, Site::Shore | Site::Quay | Site::Height) || q.w.1.max(q.d.1) >= super::estate::LARGE || self.p.t.lots.iter().any(|l| l.order.arch == a) { continue }
            let mut dice = Rng::new(self.p.s.seed).fork(q.name);
            let (from, per) = o.want;
            if people < from || !capital && !dice.chance(0.62) { continue }
            let n = (1 + (people - from) / per.max(1)).min(3);
            for _ in 0..n { own.push(a); }
            // (it stands in for one of the common kind)
            if let Some(k) = more.iter().position(|m| *m == o.like).map(|k| (true, k)).or_else(|| first.iter().position(|m| *m == o.like).map(|k| (false, k))) { if k.0 { more.remove(k.1); } else { first.remove(k.1); } }
        }
        own.sort_by_key(|a| { let q = &ARCHES[*a as usize]; std::cmp::Reverse(q.w.1 * q.d.1) });
        own.extend(first);
        own.extend(more);
        // the largest of them want whole blocks: they come before anybody has cut into one
        let large = |a: u16| { let q = &ARCHES[a as usize]; (q.w.1.max(q.d.1) >= 24) as u8 };
        own.sort_by_key(|a| std::cmp::Reverse(large(*a)));
        own
    }

    /// Deal out all of it.
    pub fn deal(&mut self) {
        let sides = self.sides();
        self.owed(&sides);
        let list = self.programme();
        // as many of them as there are hands for
        let hands = (self.p.s.people as f32 * 0.62) as i32;
        let mut busy = 0;
        for a in list {
            let need = 1 + ARCHES[a as usize].staff.split(',').filter(|s| !s.is_empty()).map(|s| s.split('*').nth(1).and_then(|n| n.parse().ok()).unwrap_or(1)).sum::<i32>();
            if busy > hands && !matches!(ARCHES[a as usize].cat, Cat::Civic | Cat::Faith) { continue }
            if self.address(a, &sides) { busy += need; }
        }
        self.homes(&sides);
        self.neighbours();
    }

    /// What a modern town is not to be without, in the same places as always: where they are made, and where they are unmade (`own::machina`). In a capital
    /// the great works stand there already (`great_works`).
    fn owed(&mut self, sides: &[Side]) {
        let c = self.culture();
        if !matches!(c, METRO | KURO) || !self.big() { return }
        for a in machina::both(c) {
            if machina::unmakes(a) && self.p.t.lots.iter().any(|l| great::is_great(l.order.arch)) { continue }
            if !self.address(a, sides) { let tier = self.p.s.wealth; self.p.apart_somehow(a, tier); self.sync(); }
        }
    }

    /// Find the best address still free for a kind of house, and take it.
    fn address(&mut self, a: u16, sides: &[Side]) -> bool {
        let q = &ARCHES[a as usize];
        let t = taste(a);
        let same: Vec<P> = self.p.t.lots.iter().filter(|l| kin(l.order.arch) == kin(a)).map(|l| (l.stand.x as f32, l.stand.z as f32)).collect();
        let small = !self.big();
        let mut v: Vec<(f32, usize)> = vec![];
        for (k, s) in sides.iter().enumerate() {
            if s.len() < q.w.0.min(9) { continue }
            let w = self.p.t.wards.get(s.ward);
            let like = w.map_or(0.3, |w| likes(w.kind, a));
            let m = s.mid();
            let near = same.iter().map(|p| apart(*p, m)).fold(f32::MAX, f32::min);
            let tier = w.map_or(self.p.s.wealth, |w| w.tier);
            let purse = if tier < q.tier.0 as f32 - 0.6 { -0.8 } else { 0.0 };
            let score = like * if small { 0.5 } else { 1.5 } + t.main * (1.0 - (s.rank as f32 - 1.0) / 1.5) * 0.8 + if s.square { t.square * 1.2 } else { 0.0 } + if s.water { t.water } else { 0.0 } - (s.far - t.out).abs() * 1.3
                - (1.0 - near / t.apart).max(0.0) * 1.6 + purse + self.r.f32() * 0.35;
            v.push((score, k));
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, k) in v.into_iter().take(60) {
            if self.settle(a, &sides[k], t.corner) { return true }
        }
        false
    }

    /// Stretches of a front that nobody has yet: where each begins, and how long it is.
    fn gaps(&self, s: &Side) -> Vec<(i32, i32)> {
        let mut v = vec![];
        let mut start = None;
        for k in 0..=s.len() {
            let here = k < s.len() && { let (x, z) = from_line(s.f, 0, s.u0 + k, s.v[k as usize]); self.p.i(x, z).is_some_and(|i| self.free(i) && self.owner[i] == 0) };
            match (here, start) {
                (true, None) => start = Some(k),
                (false, Some(a)) => { v.push((a, k - a)); start = None; }
                _ => {}
            }
        }
        v
    }
    /// Ground for a house on part of a front: from cell `k` of it, so wide, between so deep and so deep, and so far back from the street. Where
    /// the front steps, the house stands where the furthest step is.
    fn plot(&self, s: &Side, k: i32, w: i32, d: (i32, i32), set: i32) -> Option<Stand> {
        if k < 0 || k + w > s.len() { return None }
        let front: Vec<i32> = s.v[k as usize..(k + w) as usize].to_vec();
        let (near, far) = (*front.iter().min()?, *front.iter().max()?);
        // (along a street that goes at a slant each of them stands back to where its furthest corner is)
        if far - near > (w + 2).max(7) { return None }
        let v0 = far + set;
        let (mut deep, mut lo, mut hi) = (0, i16::MAX, i16::MIN);
        'back: while deep < d.1 {
            for u in k..k + w {
                let (x, z) = from_line(s.f, 0, s.u0 + u, v0 + deep);
                match self.p.i(x, z) { Some(i) if self.free(i) && self.owner[i] == 0 => { lo = lo.min(self.p.t.h2.at(i)); hi = hi.max(self.p.t.h2.at(i)); } _ => break 'back }
            }
            deep += 1;
            // (nobody digs a whole house into a hill: then it is less deep)
            if hi - lo > 26 { if deep - 1 >= d.0 { deep -= 1; break } return None }
        }
        if deep < d.0 { return None }
        let (a, b) = (from_line(s.f, 0, s.u0 + k, v0), from_line(s.f, 0, s.u0 + k + w - 1, v0 + deep - 1));
        let (x, z) = (a.0.min(b.0), a.1.min(b.1));
        // level with the street before its door
        let (dx, dz) = from_line(s.f, 0, s.u0 + k + w / 2, front[(w / 2) as usize] - 1);
        let y = self.p.i(dx, dz).map_or(lo, |i| self.p.t.h2.at(i)) as i32;
        Some(Stand { x, y: y.div_euclid(2), z, rot: s.f as u8, w, d: deep })
    }
    /// The same for whoever is not a house: a field, an orchard.
    pub fn place_on(&self, s: &Side, k: i32, w: i32, d: (i32, i32)) -> Option<Stand> {
        self.plot(s, k, w, d, 0)
    }
    /// What lies between the street and a house that stands back from it.
    fn forecourt(&mut self, s: &Side, k: i32, w: i32, stand: &Stand, set: i32, garden: bool) {
        let v0 = { let (x, z) = stand.cell(0, 0); match s.f { 0 => z, 2 => -z, 3 => x, _ => -x } };
        for u in k..k + w {
            for v in s.v[u as usize]..v0 {
                let (x, z) = from_line(s.f, 0, s.u0 + u, v);
                let Some(i) = self.p.i(x, z) else { continue };
                if !matches!(self.p.t.tile.at(i), WILD) { continue }
                let door = (u - k - w / 2).abs() <= 0;
                let t = if !garden || set == 0 { WALK } else if door { PATH_T } else if v == s.v[u as usize] { HEDGE_T } else if (u + v) % 3 == 0 { BED } else { LAWN };
                self.p.t.tile.set(i, t);
                self.held[i] = true;
            }
        }
    }

    /// Put up a house of some kind on a front, at whichever end of what is free suits it. A house that wants a corner looks for one.
    fn settle(&mut self, a: u16, s: &Side, corner: f32) -> bool {
        let q = &ARCHES[a as usize];
        let m = s.mid();
        let tier = self.p.t.wards.get(s.ward).map_or(self.p.s.wealth, |w| w.tier) + if s.square { 0.5 } else { 0.0 };
        let mut o = self.order_of(a, tier, m);
        let fixed = q.own.is_some() || q.w.0 == q.w.1;
        let (fw, fd) = plan::footprint(&o);
        let mut best: Option<(f32, i32, i32, Stand)> = None;
        for (at, len) in self.gaps(s) {
            for shrink in [0, 2, 4] {
                let w = if fixed { fw } else { fw - shrink };
                if w > len || !fixed && w < q.w.0 { continue }
                // what would be left is to be enough for somebody, or nothing
                let rest = len - w;
                let w = if !fixed && rest > 0 && rest < 7 && w + rest <= q.w.1 + 5 { w + rest } else { w };
                for (end, k) in [(true, at), (false, at + len - w), (false, at + (len - w) / 2)] {
                    let d = if fixed { (fd, fd) } else { ((fd - 5).max(7), fd + 4) };
                    let Some(p) = self.plot(s, k, w, d, 0) else { continue };
                    // is there a street round that end?
                    let round = |k: i32, side: i32| { let (x, z) = from_line(s.f, 0, s.u0 + k + side, s.v[k.clamp(0, s.len() - 1) as usize] + 3); self.p.i(x, z).is_some_and(|i| self.street_at(i)) };
                    let on = k == 0 && round(k, -2) || k + w == s.len() && round(k + w - 1, 2);
                    let waste = (len - w) as f32;
                    let v = if on { corner * 2.0 } else { 0.0 } + if end || k + w == at + len { 0.6 } else { -0.8 } - if waste > 0.0 && waste < 7.0 { 0.9 } else { 0.0 };
                    if best.as_ref().is_none_or(|b| v > b.0) { best = Some((v, k, w, p)); }
                }
                if best.is_some() { break }
            }
        }
        let Some((_, k, w, p)) = best else { return false };
        if !fixed { (o.w, o.d) = (p.w, p.d); }
        self.forecourt(s, k, w, &p, 0, false);
        self.take(&o, p, fixed || self.loner(a));
        true
    }
    /// Does it stand by itself, whatever the street does?
    fn loner(&self, a: u16) -> bool {
        matches!(ARCHES[a as usize].cat, Cat::Faith | Cat::Farm) || matches!(a, MANSION | VILLA | PALACE | SCHOOL | HOSPITAL | PRISON | EMBASSY | OBSERVATORY | MONASTERY | FARMHOUSE | TOWN_HALL | COURTHOUSE | GREENHOUSE)
    }

    /// People to live in all the rest, the best streets first. In a town every front there is has houses on it: if nobody lives in some of them, they are to let, or somebody has left.
    /// A village has as many as it needs and a third more, and what is over is somebody's garden, or a field.
    fn homes(&mut self, sides: &[Side]) {
        let mut order: Vec<usize> = (0..sides.len()).collect();
        order.sort_by(|a, b| { let v = |s: &Side| s.far + (s.rank as f32 - 1.0) * 0.10 - if s.square || s.water { 0.25 } else { 0.0 }; v(&sides[*a]).total_cmp(&v(&sides[*b])) });
        let mut beds: f32 = self.p.t.lots.iter().map(|l| roofs(&l.order)).sum();
        let enough = if self.big() { f32::MAX } else { self.p.s.people as f32 * 1.45 + 8.0 };
        for k in order {
            if self.p.t.lots.len() > MOST || beds > enough { break }
            let s = &sides[k];
            let w = self.p.t.wards.get(s.ward);
            let (quarter, tier) = (w.map_or(Quarter::Homes, |w| w.kind), w.map_or(self.p.s.wealth, |w| w.tier) + self.r.range(-0.3, 0.3));
            let row = self.of.row(self, s, quarter, tier);
            // one sort of house to a street, mostly
            let theirs = w.map_or(self.culture(), |w| w.culture);
            let kinds: Vec<u16> = row.of.iter().flat_map(|(a, n)| std::iter::repeat_n(*a, *n as usize)).filter(|a| builds(theirs, *a)).collect();
            let kinds = if kinds.is_empty() { vec![ROW_HOUSE, TOWNHOUSE] } else { kinds };
            let usual = kinds[self.r.below(kinds.len())];
            let row = row.in_this_world(&self.set);
            let high = if row.high.1 == 0 { 0 } else { self.r.int(row.high.0 as i32, row.high.1 as i32) };
            for (at, len) in self.gaps(s) {
                let Some(parts) = share(len, row.w.0 + row.gap, row.w.1 + row.gap, &mut self.r) else {
                    if len < row.w.0 { self.leftover(s, at, len); } else { self.one_house(s, at, len, &row, usual, tier, high, &mut beds); }
                    continue;
                };
                let mut k = at;
                for w in parts {
                    let a = if self.r.chance(0.7) { usual } else { kinds[self.r.below(kinds.len())] };
                    self.one_house(s, k, w, &row, a, tier, high, &mut beds);
                    k += w;
                }
            }
        }
    }
    /// One house on so much of a front, with whatever belongs to it.
    #[allow(clippy::too_many_arguments)]
    fn one_house(&mut self, s: &Side, k: i32, plot: i32, row: &Row, a: u16, tier: f32, high: i32, beds: &mut f32) {
        let w = (plot - row.gap).max(row.w.0.min(plot));
        // (the gap is beside it, now on the one hand and now on the other)
        let k0 = if plot > w && self.r.chance(0.5) { k + plot - w } else { k };
        // as deep as the block is, up to what such a house has; if the ground is poor, a smaller one
        let set = if s.square { 0 } else { row.set };
        let Some(p) = self.plot(s, k0, w, row.d, set).or_else(|| self.plot(s, k0, w, (row.d.0.min(8), row.d.1), 0)).or_else(|| self.plot(s, k0, w, (6, row.d.1), 0)) else { return };
        let (x, z) = p.cell(w / 2, 1);
        let shop = self.r.below(100) < row.shops as usize && w <= 14;
        let arch = if shop { self.corner_shop(s.ward).unwrap_or(a) } else { a };
        let odd = self.r.range(-0.4, 0.4);
        let mut o = self.order_of(arch, tier + odd, (x as f32, z as f32));
        (o.w, o.d) = (p.w, p.d);
        if high > 0 && ARCHES[arch as usize].cat != Cat::Shop {
            let odd = if row.high.1 - row.high.0 > 2 && self.r.chance(0.5) { self.r.int(-2, 2) } else { 0 };
            o.high = (high + odd).clamp(row.high.0 as i32, row.high.1 as i32) as u8;
        } else if high > 0 { o.high = (high as u8).min(4); }
        *beds += roofs(&o);
        self.forecourt(s, k, plot, &p, set, row.set > 0);
        let loose = !row.wall || self.loner(arch);
        self.take(&o, p, loose);
        if plot > w {
            // what is between them: a strip of somebody's, with a hedge where it ends
            let strip = if k0 == k { (k + w, k + plot) } else { (k, k + plot - w) };
            let edge = if k0 == k { strip.1 - 1 } else { strip.0 };
            let beans = self.r.chance(0.4);
            for u in strip.0..strip.1 {
                for q in 0..(p.d + 4).min(s.deep[u as usize]) {
                    let (x, z) = from_line(s.f, 0, s.u0 + u, s.v[u as usize] + q);
                    let Some(i) = self.p.i(x, z) else { continue };
                    if !self.free(i) { break }
                    self.p.t.tile.set(i, if u == edge { HEDGE_T } else if beans && q > 3 { CROP } else { LAWN });
                    self.held[i] = true;
                }
            }
        }
    }
    /// A shop that somebody keeps under their own flat.
    fn corner_shop(&mut self, ward: usize) -> Option<u16> {
        let c = self.culture();
        let q = self.p.t.wards.get(ward)?.kind;
        let list: &[u16] = match q {
            Quarter::Night => &[TAVERN, NOODLES, CAFE, CLUB, ARCADE, BARBER],
            Quarter::Market | Quarter::Heart => &[TAILOR, COBBLER, BOOKSHOP, FLORIST, TOOLSHOP, GROCER, BUTCHER, BAKERY, CAFE, JEWELLER, TOYSHOP, PHARMACY, FURNITURE],
            Quarter::Slum => &[PAWN, GROCER, TAVERN, NOODLES, GENERAL],
            Quarter::Works | Quarter::Harbour => &[TOOLSHOP, TAVERN, GENERAL, SMITHY, JOINERY],
            _ => &[GROCER, BAKERY, BARBER, GENERAL, CAFE, FLORIST],
        };
        let v: Vec<u16> = list.iter().copied().filter(|a| builds(c, *a)).collect();
        (!v.is_empty()).then(|| v[self.r.below(v.len())])
    }
    /// A gap between two houses too narrow for a third: a passage with something growing in it.
    fn leftover(&mut self, s: &Side, at: i32, len: i32) {
        for u in at..at + len {
            for q in 0..14.min(s.deep[u as usize]) {
                let (x, z) = from_line(s.f, 0, s.u0 + u, s.v[u as usize] + q);
                let Some(i) = self.p.i(x, z) else { continue };
                if !self.free(i) { break }
                self.p.t.tile.set(i, if len <= 3 { PATH_T } else if (u - at) == len / 2 { PATH_T } else { YARD });
                self.held[i] = true;
            }
        }
    }

    /// When everybody has a place: who shares a wall with whom, and who looks on more than one street.
    pub fn neighbours(&mut self) {
        let n = self.p.t.lots.len();
        for k in 0..n {
            let (o, s) = (self.p.t.lots[k].order, self.p.t.lots[k].stand);
            let (mut attached, mut face) = ([false; 4], 0u8);
            for side in [1usize, 2, 3] {
                // the cells just beyond that side, as the house sees them, along as much of it as walls go back
                let deep = if side == 2 { s.w } else { s.d.min(14) };
                let (mut street, mut by, mut all) = (0, std::collections::HashMap::new(), 0);
                for i in 0..deep {
                    let (lx, lz) = match side { 1 => (s.w, i), 2 => (i, s.d), _ => (-1, i) };
                    let (x, z) = s.cell(lx, lz);
                    all += 1;
                    let Some(j) = self.p.i(x, z) else { continue };
                    if self.street_at(j) { street += 1; }
                    if self.owner[j] > 0 { *by.entry(self.owner[j]).or_insert(0) += 1; }
                }
                if street * 10 >= all * 7 { face |= 1 << (side - 1); }
                if side != 2 && !self.loose[k] {
                    if let Some((other, m)) = by.into_iter().max_by_key(|b| b.1) {
                        let j = other as usize - 1;
                        let q = self.p.t.lots[j].stand;
                        // (side by side, and not back to back; and the other has to want it too)
                        if m * 10 >= all * 6 && q.rot == s.rot && !self.loose[j] { attached[side] = true; }
                    }
                }
            }
            let l = self.p.t.lots.get_mut(k).expect("it is there");
            l.order = Order { attached, face, ..o };
        }
    }
}

/// How many people a house will have room for, as far as one can tell from the order for it.
fn roofs(o: &Order) -> f32 {
    let q = &ARCHES[o.arch as usize];
    let (w, d) = plan::footprint(o);
    let floors = if o.high > 0 { o.high as f32 } else { (q.floors.0 + q.floors.1) as f32 * 0.5 };
    let area = (w * d) as f32;
    match q.cat {
        Cat::Home => match kin(o.arch) { TENEMENT | APARTMENTS | SKYSCRAPER | CAPSULE | LOFT | LODGING => (floors * area / 78.0).max(3.0), SHACK | COTTAGE | LONGHOUSE | FARMHOUSE => 2.0, VILLA => 3.4, MANSION | PALACE => 5.0, _ => (floors * area / if o.culture == METRO && d > 13 { 145.0 } else { 70.0 }).clamp(2.0, 9.0) },
        Cat::Shop | Cat::Table | Cat::Craft if floors >= 1.5 && q.own.is_none() => 1.3,
        _ => 0.0,
    }
}

/// So many metres among as many as will have them, each between `lo` and `hi`, and nothing left over. Nobody gets any if it cannot be done.
pub fn share(len: i32, lo: i32, hi: i32, r: &mut Rng) -> Option<Vec<i32>> {
    if len < lo { return None }
    let (a, b) = ((len + hi - 1) / hi, len / lo);
    let n = if a <= b { let mid = (len as f32 / ((lo + hi) as f32 * 0.5)).round() as i32; mid.clamp(a, b) } else { b.max(1) };
    let mut v = vec![len / n; n as usize];
    for k in 0..(len % n) as usize { v[k] += 1; }
    r.shuffle(&mut v);
    // neighbours differ, as long as it comes out in the end
    for k in 1..v.len() {
        let t = r.int(-2, 2);
        if (lo..=hi).contains(&(v[k] + t)) && (lo..=hi).contains(&(v[k - 1] - t)) { v[k] += t; v[k - 1] -= t; }
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_front_is_shared_out_to_the_last_metre() {
        let mut r = Rng::new(4);
        for len in 1..160 {
            for (lo, hi) in [(6, 9), (8, 12), (14, 20), (18, 26)] {
                let Some(v) = share(len, lo, hi, &mut r) else { assert!(len < lo); continue };
                assert_eq!(v.iter().sum::<i32>(), len);
                assert!(v.iter().all(|w| *w >= lo), "{len} among {lo}..{hi}: {v:?}");
                // (wider than such a house only where two would not fit)
                assert!(v.iter().all(|w| *w <= hi) || len < lo * (len / hi + 1), "{len} among {lo}..{hi}: {v:?}");
            }
        }
    }
}
