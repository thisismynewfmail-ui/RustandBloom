//! Water that goes where it can.
//!
//! What was there when the world was made is a spring: it never fails. Whatever runs
//! from it falls first, spreads second, and thins as it goes; cut it off and it dries.
//! Only water beside something that has changed is ever thought about.

use super::beast::nature::{self, Way};
use super::item::{goods, Skill, Stack, ROD};
use super::person::{Id, PLAYER};
use super::stage::{Event, Stage};
use super::tidings::Tone;
use crate::world::block::*;
use crate::world::chunk::Reader;
use glam::Vec3;
use rustc_hash::FxHashSet;
use std::collections::VecDeque;

pub type Cell = (i32, i32, i32);
/// Falling from above, rather than lying there.
const FALLS: u16 = 8;
const SIX: [Cell; 6] = [(0, 1, 0), (0, -1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)];

#[derive(Default)]
pub struct Flood {
    open: VecDeque<Cell>,
    known: FxHashSet<Cell>,
    t: f32,
}

/// The line of a rod, out in the water. Nobody writes it down: whoever comes back to the world throws it out again.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// where it goes in
    pub at: Vec3,
    /// so long until something takes it
    wait: f32,
    /// something has: so long until it has thought better of it
    pub bite: f32,
    /// one of those that can be seen down there, if it is one of those
    fish: Id,
}
/// How far out one can throw it.
const THROW: f32 = 9.0;

fn wet(s: State) -> bool {
    id(s) == WATER
}
/// Gives way to water.
fn soaks(s: State) -> bool {
    matches!(fast()[id(s) as usize].kind, Kind::Air | Kind::Plant | Kind::Crop | Kind::Torch | Kind::Flat | Kind::Layer)
}
fn plus(a: Cell, b: Cell) -> Cell {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}

/// What a cell ought to hold, going by its neighbours. Nothing if it should be let be.
fn wanted(r: &mut Reader, c: Cell) -> Option<State> {
    let s = r.get(c.0, c.1, c.2);
    if wet(s) && meta(s) == 0 || !wet(s) && !soaks(s) {
        return None;
    }
    // through a raised gate as if it were not there
    let beyond = |r: &mut Reader, d: Cell| {
        let n = plus(c, d);
        let q = r.get(n.0, n.1, n.2);
        if id(q) == SLUICE_UP { let n = plus(n, d); (r.get(n.0, n.1, n.2), n, 1) } else { (q, n, 0) }
    };
    let above = beyond(r, (0, 1, 0)).0;
    if wet(above) {
        return Some(st(WATER, FALLS));
    }
    let (mut best, mut springs) = (9, 0);
    for d in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)] {
        let (q, n, far) = beyond(r, d);
        if !wet(q) {
            continue;
        }
        let m = meta(q);
        if m == 0 {
            springs += 1;
            best = best.min(1 + far);
            continue;
        }
        // it only spreads where it cannot fall
        let under = r.get(n.0, n.1 - 1, n.2);
        if soaks(under) || wet(under) && meta(under) != 0 {
            continue;
        }
        best = best.min(if m & FALLS != 0 { 1 } else { (m & 7) + 1 } + far);
    }
    let under = r.get(c.0, c.1 - 1, c.2);
    if springs >= 2 && (under == WATER || !soaks(under) && !wet(under)) {
        // between two springs is a third
        return Some(WATER);
    }
    if best <= 7 { Some(st(WATER, best)) } else if wet(s) { Some(AIR) } else { None }
}

impl Stage {
    /// Something has changed here: water nearby may have somewhere to go.
    pub fn wake_water(&mut self, c: Cell) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let near = SIX.iter().map(|d| plus(c, *d)).chain([c]);
        let touched: Vec<Cell> = near.collect();
        if !touched.iter().any(|q| matches!(id(r.get(q.0, q.1, q.2)), WATER | SLUICE_UP)) {
            return;
        }
        for q in touched {
            if self.flood.known.insert(q) {
                self.flood.open.push_back(q);
            }
        }
    }

    /// Let it run on a little.
    pub fn run_water(&mut self, dt: f32) {
        self.flood.t += dt;
        if self.flood.t < 0.18 || self.flood.open.is_empty() {
            return;
        }
        self.flood.t = 0.0;
        let store = self.store.clone();
        let mut round = std::mem::take(&mut self.flood.open);
        let later = round.split_off(round.len().min(360));
        // everyone looks before anyone moves
        let mut r = Reader::new(&store);
        let moves: Vec<(Cell, State)> = round
            .iter()
            .filter_map(|c| {
                self.flood.known.remove(c);
                wanted(&mut r, *c).filter(|w| *w != r.get(c.0, c.1, c.2)).map(|w| (*c, w))
            })
            .collect();
        drop(r);
        self.flood.open = later;
        let mut loud: Option<Vec3> = None;
        for (c, w) in moves {
            if super::space::put(&self.store, c.0, c.1, c.2, w).is_none() {
                continue;
            }
            self.events.push(Event::Block { x: c.0, y: c.1, z: c.2 });
            if wet(w) {
                loud = Some(Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32));
            }
            for d in SIX {
                let q = plus(c, d);
                if self.flood.known.insert(q) {
                    self.flood.open.push_back(q);
                }
            }
            // a raised gate passes it on
            for d in SIX {
                let q = plus(c, d);
                if self.store.get(q.0, q.1, q.2).is_some_and(|s| id(s) == SLUICE_UP) {
                    let q = plus(q, d);
                    if self.flood.known.insert(q) {
                        self.flood.open.push_back(q);
                    }
                }
            }
        }
        if let Some(at) = loud.filter(|_| self.rng.chance(0.35)) {
            self.events.push(Event::Sound { name: "splash", at, loud: 0.45 });
        }
    }

    /// The rod in the player's hand is used: the line goes out where they look, or it comes in, with whatever is on it. What there is to
    /// say about it.
    pub fn angle(&mut self) -> String {
        if let Some(l) = self.line.take() {
            return if l.bite > 0.0 { self.land_it(l) } else { "The line comes in, and nothing with it.".into() };
        }
        let mut r = Reader::new(&self.store);
        let Some(h) = super::space::cast(&mut r, self.you.eye, self.you.look, THROW, true).filter(|h| wet(h.state)) else { return "It wants water.".into() };
        // a well, a trough or a fountain is not a pond
        let (x, y, z) = h.cell;
        let wide = (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))).filter(|(a, b)| wet(r.get(x + a, y, z + b))).count();
        if wide < 16 {
            return "There is nothing in there but water.".into();
        }
        let at = Vec3::new(h.at.x, y as f32 + 0.9, h.at.z);
        self.line = Some(Line { at, wait: 0.0, bite: 0.0, fish: 0 });
        self.wait_for_it();
        self.events.push(Event::Sound { name: "plop", at, loud: 0.6 });
        "The line is out. Now one waits.".into()
    }
    /// How long it takes for one to come: less where they can be seen, at dusk and at dawn, and in the rain.
    fn wait_for_it(&mut self) {
        let Some(at) = self.line.map(|l| l.at) else { return };
        let near = self.herd.iter().filter(|c| c.alive() && c.kind().size[2] < 1.1 && nature::nature(c.kind).way == Way::Fin).map(|c| ((c.pos - at).length(), c.id)).filter(|c| c.0 < 18.0).min_by(|a, b| a.0.total_cmp(&b.0));
        let hour = self.soc.clock.hour();
        let keen = if (5.0..8.5).contains(&hour) || (17.5..21.0).contains(&hour) { 0.6 } else { 1.0 } * if self.soc.clock.season() > 2.5 { 1.5 } else { 1.0 } * if near.is_some() { 0.6 } else { 1.0 };
        let wait = self.rng.range(7.0, 22.0) * keen;
        if let Some(l) = &mut self.line {
            (l.wait, l.bite, l.fish) = (wait, 0.0, near.map_or(0, |c| c.1));
        }
    }
    fn land_it(&mut self, l: Line) -> String {
        let skill = self.me().skill(Skill::Animals);
        self.me().practise(Skill::Animals, 0.4);
        self.events.push(Event::Sound { name: "splash", at: l.at, loud: 0.6 });
        if self.rng.chance(0.14 - 0.10 * skill) {
            return "Weed. It had one going there for a moment.".into();
        }
        // one that could be seen down there is not down there any more
        let c = self.herd.iter_mut().find(|c| c.id == l.fish && c.alive()).map(|c| { c.gone = true; c.kind() });
        self.herd.retain(|c| !c.gone);
        match c {
            Some(q) => {
                for (what, n) in q.drops {
                    self.give(Stack::new(*what, *n as u16));
                }
                format!("{} {}. It looks as surprised as one is oneself.", if q.name.starts_with(['a', 'e', 'i', 'o', 'u']) { "An" } else { "A" }, q.name)
            }
            None => {
                self.give(Stack::new(goods(crate::world::props::p::FISH), 1));
                "A fish, and not a small one. It is not at all pleased.".into()
            }
        }
    }
    /// The water gets on with it, as long as somebody stands there with the rod in their hand.
    pub(super) fn watch_the_line(&mut self, dt: f32) {
        let Some(mut l) = self.line else { return };
        let rod = self.soc.p(PLAYER).bag.slots.get(self.you.slot).and_then(|s| s.as_ref()).is_some_and(|s| s.id == ROD);
        if !rod || !self.you.here || (self.you.pos - l.at).length() > THROW + 4.0 {
            self.line = None;
            return;
        }
        if l.bite > 0.0 {
            l.bite -= dt;
            if l.bite <= 0.0 {
                self.toast(Tone::Word, "It has gone again, and the bait with it.");
                self.wait_for_it();
                return;
            }
        } else {
            l.wait -= dt;
            // (it comes and has a look first)
            if let Some(c) = self.herd.iter_mut().find(|c| c.id == l.fish && l.wait < 6.0) {
                c.goal = Some(l.at - Vec3::Y * 0.4);
            }
            if l.wait <= 0.0 {
                l.bite = 2.4 + 1.6 * self.me().skill(Skill::Animals);
                self.events.push(Event::Sound { name: "plop", at: l.at, loud: 1.0 });
                self.toast(Tone::Word, "Something has taken it!");
            }
        }
        self.line = Some(l);
    }

    /// Raise a floodgate, or let it down, and every gate joined to it.
    pub fn work_gate(&mut self, c: Cell) -> usize {
        let Some(s) = self.store.get(c.0, c.1, c.2).filter(|s| matches!(id(*s), SLUICE | SLUICE_UP)) else { return 0 };
        let (was, to) = if id(s) == SLUICE { (SLUICE, st(SLUICE_UP, shape::CEIL)) } else { (SLUICE_UP, SLUICE) };
        let mut open = vec![c];
        let mut done = FxHashSet::default();
        while let Some(q) = open.pop() {
            if done.len() > 160 || !self.store.get(q.0, q.1, q.2).is_some_and(|s| id(s) == was) || !done.insert(q) {
                continue;
            }
            super::space::put(&self.store, q.0, q.1, q.2, to);
            self.changed(q);
            open.extend(SIX.iter().map(|d| plus(q, *d)));
        }
        for q in &done {
            self.wake_water(*q);
        }
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5);
        self.events.push(Event::Sound { name: "metal", at, loud: 0.7 });
        done.len()
    }

    /// A lever works whatever gates are within a few strides of it.
    pub fn pull_lever(&mut self, c: Cell) -> usize {
        const R: i32 = 9;
        let mut gates = vec![];
        for y in c.1 - 6..=c.1 + 6 {
            for z in c.2 - R..=c.2 + R {
                for x in c.0 - R..=c.0 + R {
                    if self.store.get(x, y, z).is_some_and(|s| matches!(id(s), SLUICE | SLUICE_UP)) {
                        gates.push((x, y, z));
                    }
                }
            }
        }
        // each run of gates turns over once, however many cells it has
        let before: Vec<(Cell, u16)> = gates.iter().filter_map(|g| self.store.get(g.0, g.1, g.2).map(|s| (*g, id(s)))).collect();
        let mut n = 0;
        for (g, was) in before {
            if self.store.get(g.0, g.1, g.2).is_some_and(|s| id(s) == was) {
                n += self.work_gate(g);
            }
        }
        if n > 0 {
            self.soc.p_mut(PLAYER).practise(super::item::Skill::Metal, 0.05);
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    /// A line goes out where there is water enough, somebody bites after a while, and whoever strikes in time has a fish. Whoever does not
    /// may wait for the next; and it comes in by itself when the rod is put away.
    #[test]
    fn patience_is_rewarded() {
        use super::super::item::{Bag, ROD};
        use super::super::stage::You;
        let mut st = Stage::new(world(5), floor());
        st.soc.people[PLAYER as usize].died = None;
        st.me().bag = Bag::sized(24);
        let _ = st.me().bag.add(Stack::new(ROD, 1));
        let slot = st.me().bag.find(|s| s.id == ROD).expect("a rod");
        let eye = Vec3::new(8.5, 65.6, 8.5);
        st.you = You { pos: Vec3::new(8.5, 64.0, 8.5), eye, hand: eye, look: Vec3::new(0.0, -0.45, 1.0).normalize(), here: true, slot, ..Default::default() };
        assert_eq!(st.angle(), "It wants water.");
        // a puddle, and then a pond
        for (r, some) in [(0, false), (4, true)] {
            for x in 8 - r..=8 + r {
                for z in 11 - r.min(1)..=13 + 2 * r {
                    assert!(super::super::space::put(&st.store, x, 63, z, WATER).is_some());
                }
            }
            let said = st.angle();
            assert_eq!(st.line.is_some(), some, "{said}");
        }
        let fish = goods(crate::world::props::p::FISH);
        let (mut struck, mut missed) = (0, 0);
        for k in 0..40 {
            if st.line.is_none() {
                st.angle();
            }
            let mut t = 0.0;
            while st.line.is_some_and(|l| l.bite <= 0.0) {
                st.watch_the_line(0.1);
                t += 0.1;
                assert!(t < 60.0, "nothing ever bites");
            }
            assert!(t > 1.0, "at once");
            if k % 4 == 3 {
                while st.line.is_some_and(|l| l.bite > 0.0) {
                    st.watch_the_line(0.1);
                }
                missed += 1;
                assert!(st.line.is_some(), "the line is still out");
            } else {
                let had = st.me().bag.count(fish);
                st.angle();
                struck += (st.me().bag.count(fish) > had) as i32;
                assert!(st.line.is_none());
            }
        }
        assert!(struck >= 20 && missed == 10, "{struck} of 30");
        if st.line.is_none() {
            st.angle();
        }
        st.you.slot = slot + 1;
        st.watch_the_line(0.1);
        assert!(st.line.is_none(), "nobody has hold of it");
    }

    #[test]
    fn it_runs_falls_thins_and_dries() {
        let mut st_ = Stage::new(world(5), floor());
        let set = |s: &mut Stage, c: Cell, b: State| { super::super::space::put(&s.store, c.0, c.1, c.2, b); s.wake_water(c) };
        let at = |s: &Stage, c: Cell| s.store.get(c.0, c.1, c.2).unwrap_or(AIR);
        // a walled channel along x from a spring, with a gate in it and a drop at the end
        for x in -2..16 {
            for z in [4, 6] {
                set(&mut st_, (x, 64, z), STONE);
            }
        }
        set(&mut st_, (-2, 64, 5), STONE);
        set(&mut st_, (3, 64, 5), SLUICE);
        for x in 7..9 {
            set(&mut st_, (x, 63, 5), AIR);
            set(&mut st_, (x, 62, 5), STONE);
        }
        set(&mut st_, (0, 64, 5), WATER);
        let run = |s: &mut Stage, secs: f32| for _ in 0..(secs / 0.05) as i32 { s.run_water(0.05) };
        run(&mut st_, 6.0);
        assert_eq!((meta(at(&st_, (1, 64, 5))), meta(at(&st_, (2, 64, 5)))), (1, 2), "it thins as it goes");
        assert_eq!(at(&st_, (4, 64, 5)), AIR, "the gate holds");
        assert_eq!(st_.work_gate((3, 64, 5)), 1);
        run(&mut st_, 8.0);
        assert!(wet(at(&st_, (4, 64, 5))) && wet(at(&st_, (6, 64, 5))));
        assert!(wet(at(&st_, (7, 63, 5))) && meta(at(&st_, (7, 63, 5))) & FALLS != 0, "over the edge");
        assert_eq!(at(&st_, (12, 64, 5)), AIR, "and no further than it can");
        assert!(st_.pull_lever((4, 65, 2)) == 1);
        run(&mut st_, 14.0);
        assert!((4..12).all(|x| at(&st_, (x, 64, 5)) == AIR) && at(&st_, (7, 63, 5)) == AIR, "cut off, it dries");
        assert_eq!(at(&st_, (0, 64, 5)), WATER, "the spring does not fail");
        assert!(st_.flood.open.is_empty(), "and then it is still");
        // two springs make a third between them
        set(&mut st_, (2, 64, 5), WATER);
        run(&mut st_, 2.0);
        assert_eq!(at(&st_, (1, 64, 5)), WATER);
    }
}
