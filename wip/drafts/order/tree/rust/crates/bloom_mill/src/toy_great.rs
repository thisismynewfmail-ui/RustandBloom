//! A great works with nobody in it: how it stands on its first morning, who comes, what is ordered and what is bought. Everything else is as in `toy.rs`, and so are the numbers by which one sees whether it holds.

use crate::body::Part;
use crate::flow::{End, St, Tok, Um, Where, BEAT};
use crate::plan_great::{FRAMES, TABLES};
use crate::plan_great_roads::{Made, MADE};
use crate::toy::{Bare, Toy, DAY};
use crate::works::{once, Docket, Errand, Letter, Offer, What};
use crate::works_great::MS_WAITING;

/// So many orders an hour. (An hour of the house is one that somebody sits before it.)
const ORDERS: f32 = 5.0;
/// So many of somebody's arms go into a thing that is made of them.
pub fn arms_for(id: &str) -> u8 {
    match id { "hound" | "burden" | "orderly" | "roadster" | "journeyman" | "lantern" | "shellback" | "hindsight" => 2, "doorward" | "nightwatch" | "wireless" | "sidearm" | "longeye" | "helve" | "latchkey" | "stitch" | "stick" | "brolly" => 1, _ => 0 }
}
/// Of a hundred heads so many are wanted for a thing that is made of a head, and so many go before the copyist.
const WANTED: [f32; 2] = [0.10, 0.03];

impl Toy {
    /// Somebody who hangs there already, with one of these letters: whole; without limbs (1); or a trunk (2).
    fn hangs(&mut self, letters: &[u8], gone: u8, n: u64) -> Docket {
        let k = letters[(self.dice(n, 71) * letters.len() as f32) as usize % letters.len()];
        let mut d = if k == b'X' { self.body() } else { self.soul(1) };
        d.letter = match k { b'A' => Letter::A, b'B' => Letter::B, b'C' => Letter::C, _ => Letter::X };
        // (whoever is too large for the machines on the wall does not hang there)
        if d.big() { self.grams[0] -= (d.grams - 90_000) as u64; (d.grams, d.cm) = (90_000, 185); }
        let all = d.grams;
        if gone > 0 { (d.has, d.walks, d.grams) = (d.has & 3, false, all / 2); }
        if gone > 1 { (d.has, d.what, d.some, d.on, d.grams) = (d.has & 2, What::Trunk, false, false, all / 5 * 2); if k != b'X' { self.came -= 1; } }
        self.grams[0] -= (all - d.grams) as u64;
        (d.framed, d.once) = (true, once::SQUARE);
        for c in ["strip", "sorter", "interview"] { d.clip(c); }
        d.since = self.w.flow.now - (self.dice(n, 72) * DAY as f32) as u64;
        d.looked = self.w.flow.now;
        d
    }
    /// The first morning. The house has been running for ever: the wheels are two thirds full, somebody hangs in every box and on every pier, heads ride on the river, empty frames are on their way home, and the tables stand ready.
    pub(crate) fn a_great_morning(&mut self) {
        let g = self.g.clone();
        let Some(q) = g.gears.as_deref() else { return };
        self.w.flow.now = 2 * DAY;
        let mut n = 0u64;
        let mut frames = 0;
        for (k, many, letters) in [(0, 40, b"AAABBXXX"), (1, 22, b"AABXXXCC")] {
            let hooks = q.wheels[k].hooks as usize;
            let mut have = 0;
            while have < many {
                n += 1;
                let h = (self.dice(n, 73) * hooks as f32) as usize % hooks;
                if self.w.flow.wheels.get(k).is_some_and(|w| w.hook[h] != 0) { continue; }
                let d = self.hangs(letters, 0, n);
                let id = self.w.flow.add(Where::Floor, None, Bare(d));
                self.w.flow.is_hung_on(&g, k, h, id);
                (have, frames) = (have + 1, frames + 1);
            }
        }
        // ---- the left wall: whoever is done in each of its boxes hangs at the edge of it
        for a in q.gangs.iter().filter(|a| a.id.starts_with("row")) {
            for t in &a.ways {
                n += 1;
                let gone = match g.ways[*t as usize].from { End::Node(_) => 0, End::At(s) => match g.posts[s as usize].make { "undoer" | "pull" => 1, "jaws" | "shredder" => 9, _ => 2 } };
                let d = if gone == 9 { Docket::default() } else { self.hangs(if a.id == "row4" { b"BBX" } else { b"AAX" }, gone, n) };
                let id = self.w.flow.add(Where::Floor, None, Bare(d));
                self.w.flow.put(id, *t);
                frames += 1;
            }
        }
        let keep = |t: &mut Toy, s: &str, n: usize, f: &dyn Fn(&mut Toy) -> Docket| { let s = t.g.st(s); for _ in 0..n { let d = f(t); let id = t.w.flow.add(Where::Floor, None, Bare(d)); t.w.keep(s, id, None); } };
        let table = |_: &mut Toy| Docket { what: What::Table, ..Docket::default() };
        keep(self, "hang.a", 14, &|_| Docket::default());
        keep(self, "hang.c", 8, &|_| Docket::default());
        frames += 22;
        // ---- the others are on their way: so many on each of these, as far apart as things are there
        for w in ["up.w", "over.home", "over.w", "ring7.square", "floor.press.e", "ring7.strip.a.on", "floor.F.drop", "square.4", "up.w0"] {
            let Some(t) = g.find_way(w) else { continue };
            let w = &g.ways[t as usize];
            for i in 0..(w.cap / 2).min(12) as Um { if frames < FRAMES { let id = self.w.flow.add(Where::Floor, None, Bare(Docket::default())); self.w.flow.put_at(id, t, w.um - w.line - i * w.pitch); frames += 1; } }
        }
        keep(self, "hang.a", FRAMES - frames, &|_| Docket::default());
        // ---- tables: half of them on the ring on 0, and the others behind the little doors
        let round = |t: &mut Toy, ring: &str, n: usize, f: &dyn Fn(&mut Toy) -> Docket| {
            let ways = &q.rings[q.ring(ring).expect("a ring")].ways;
            let all: u64 = ways.iter().map(|w| g.ways[*w as usize].um as u64).sum();
            for i in 0..n as u64 {
                let mut x = all * i / n as u64;
                for w in ways {
                    let um = g.ways[*w as usize].um as u64;
                    // (not in a switch, and not so near before one that they would be over the line)
                    if x < um { let d = f(t); let id = t.w.flow.add(Where::Floor, None, Bare(d)); t.w.flow.put_at(id, *w, (x as Um).min(g.ways[*w as usize].um - g.ways[*w as usize].line)); break; }
                    x -= um;
                }
            }
        };
        round(self, "ring0", 24, &table);
        for _ in 0..TABLES - 24 { let id = self.w.flow.add(Where::Floor, None, Bare(Docket { what: What::Table, ..Docket::default() })); self.w.parks(g.st("pickup"), id); }
        round(self, "river", 60, &|t| {
            let mut d = t.soul(6);
            let g = d.grams;
            (d.what, d.has, d.walks, d.grams, d.letter, d.rounds) = (What::Head, 1, false, g / 10, Letter::A, (t.lot % 2) as u16);
            t.grams[0] -= (g - g / 10) as u64;
            for c in ["strip", "sorter", "header", "headline"] { d.clip(c); }
            d
        });
        for (s, n) in [("hopper.a", 6), ("hopper.b", 6), ("magnet", 3), ("old", 6)] { keep(self, s, n, &|t| t.load()); }
    }
    /// Every five seconds.
    pub(crate) fn a_great_beat(&mut self) {
        let now = self.w.flow.now;
        let k = now / BEAT;
        let low = self.w.runs_low(&self.g, self.lines.iter().sum::<u32>() as usize);
        // ---- whoever wants something of the house goes to the scales by the door, and those who are brought to the others
        for i in 0..low.souls as u64 { self.lines[(self.dice(k * 8 + i, 23) >= 0.16) as usize] += 1; }
        if low.body { let d = self.body(); let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, self.g.tr("trunks")); *self.ends.entry("(bodies)".into()).or_default() += 1; }
        if low.load { if let Some((t, what)) = self.w.is_tipped(&self.g) { let d = if what == What::Trunk { self.body() } else { self.load() }; let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); } }
        if self.dice(k, 24) < ORDERS * BEAT as f32 / 3.6e6 {
            let waiting = self.wants.len() + self.w.flow.toks.iter().filter(|t| t.c.0.letter == Letter::M && t.c.0.what == What::Body).count();
            if waiting < MS_WAITING || self.dice(k, 25) < 0.2 {
                let mut x = self.dice(k, 26) * MADE.iter().map(|m| m.hourly).sum::<f32>();
                let m = MADE.iter().find(|m| { x -= m.hourly; x < 0.0 }).unwrap_or(&MADE[0]);
                // (one in three has something made of what is over as well: up to three things, and those come first)
                let mut arms = 2 - arms_for(m.id);
                let mut v: Vec<&str> = vec![];
                if self.dice(k, 80) < self.more {
                    for i in 0..1 + (self.dice(k, 81) * 3.0) as u64 {
                        let one = ["latchkey", "stick", "stitch", "helve", "brolly", "backbone"][(self.dice(k, 82 + i) * 6.0) as usize % 6];
                        let n = arms_for(one);
                        if n > arms || n == 0 && v.contains(&one) || one == m.id && n == 0 { continue; }
                        arms -= n;
                        v.push(one);
                    }
                }
                v.push(m.id);
                self.wants.push(v.join(" "));
            } else { *self.ends.entry("(the order book is shut)".into()).or_default() += 1; }
        }
        for s in ["weigh.a", "weigh.b"] { self.w.flow.nudge(self.g.st(s)); }
        // ---- somebody has come for somebody who hangs there; and once in a while somebody is to be put together again
        if self.dice(k, 27) < 4.0 * BEAT as f32 / 3.6e6 {
            let v: Vec<Tok> = self.w.flow.toks.iter().filter(|t| { let d = &t.c.0; (d.framed || d.what == What::Head) && d.some && d.errand == Errand::None && matches!(t.at, Where::On(_)) }).map(|t| t.id).collect();
            if !v.is_empty() { let t = v[(self.dice(k, 28) * v.len() as f32) as usize % v.len()]; self.order += 1; let o = self.order; let d = &mut self.w.flow.tok_mut(t).c.0; (d.errand, d.order) = (Errand::Owner, o); *self.ends.entry("(come for)".into()).or_default() += 1; }
        }
        // ---- what has been ordered is fetched; and at four o'clock half of what is in the window has found somebody, and the rest goes round again
        let doors: Vec<Tok> = self.w.flow.kept(self.g.st("pickup")).filter(|(_, t)| t.c.0.what == What::Ware && t.c.0.errand == Errand::None).map(|(_, t)| t.id).collect();
        let four = now % DAY == DAY / 24 * 16;
        for t in doors {
            let d = self.w.flow.tok(t).c.0.clone();
            let (goes, how) = if d.order != 0 { (self.dice(k, t as u64 ^ 29) < 0.02, "handed over") } else if !d.some { (self.dice(k, t as u64 ^ 29) < 0.01, "sold over the counter") } else { (four && self.dice(k, t as u64 ^ 29) < 0.45, "sold out of the window") };
            if goes { self.is_away(t, how); }
        }
        if four { for c in self.w.four_o_clock(&self.g) { self.grams[1] += c.0.grams as u64; *self.ends.entry("by the slot, after the last time".into()).or_default() += 1; } }
        self.w.keeps_house(&self.g);
        let f = &self.w.flow;
        self.of.retain(|t, _| f.get(*t).is_some());
        for s in 0..self.w.flow.posts.len() { if self.w.flow.posts[s].stuck && self.dice(k, 40 + s as u64) < 0.06 { self.w.flow.posts[s].stuck = false; *self.ends.entry("(freed)".into()).or_default() += 1; } }
    }
    /// Somebody has it, and it is out of the house.
    fn is_away(&mut self, t: Tok, how: &str) {
        let c = self.w.flow.gone(t);
        self.grams[1] += c.0.grams as u64;
        *self.ends.entry(if c.0.some { how.to_string() } else { format!("({how})") }).or_default() += 1;
    }
    /// Whoever is next steps on to one of the two scales. (Those by the door take the orders.)
    pub(crate) fn steps_on(&mut self, s: St) {
        let i = (self.g.posts[s as usize].id == "weigh.b") as usize;
        let t = self.g.tr(["slot.a", "slot.b"][i]);
        if self.w.flow.posts[s as usize].run.is_some() || !self.w.flow.runs(&self.g, s as usize) || !self.w.flow.room(&self.g, t) || !self.w.flow.clear(&self.g, t) { return; }
        let order = if i == 0 && !self.wants.is_empty() { Some(self.wants.remove(0)) } else if self.lines[i] > 0 { self.lines[i] -= 1; None } else { return };
        let mut d = self.soul(7);
        let ordered = order.is_some();
        if let Some(words) = order {
            self.order += 1;
            let (how, more) = words.split_once(' ').unwrap_or((&words, ""));
            (d.letter, d.how, d.more, d.order) = (Letter::M, how.into(), more.into(), self.order);
            self.asked.push((self.order, words.split(' ').count() as u8, self.w.flow.now));
            // (whoever is brought to be made into something is all there)
            (d.on, d.has, d.walks) = (true, crate::body::WHOLE, true);
            if d.cm > 200 { d.cm = 180; }
        }
        if d.goes_through_the_row() { d.pockets = std::array::from_fn(|i| (self.dice(d.lot as u64, 15 + i as u64).powi(2) * 7.0) as u8); }
        let k = self.dice(d.lot as u64, 12);
        let id = self.w.flow.add(Where::Floor, None, Bare(d));
        let o = Offer { option: if ordered { "trade" } else if k < 0.7 { "sell" } else { "leave" }, toks: vec![id], owes: vec![t], weight: 1.0, ..Offer::default() };
        self.begins(s, o);
    }
    /// What Auntie says of somebody there, and what she says they are to become.
    pub(crate) fn is_read(&mut self, t: Tok) {
        let d = self.w.flow.tok(t).c.0.clone();
        if d.letter != Letter::None { return; }
        if let Some(what) = self.w.is_to_be_made(&d) {
            self.w.is_going_to_be(what);
            let d = &mut self.w.flow.tok_mut(t).c.0;
            (d.letter, d.how) = (Letter::M, what.into());
            return;
        }
        let v: &[(Letter, f32)] = if d.some { &[(Letter::W, 4.0), (Letter::D, 5.0), (Letter::C, 14.0), (Letter::A, 20.0), (Letter::B, 14.0)] } else { &[(Letter::X, 0.9), (Letter::C, 0.1)] };
        let mut x = self.dice(d.lot as u64, 11) * v.iter().map(|l| l.1).sum::<f32>();
        let l = v.iter().find(|l| { x -= l.1; x < 0.0 }).map_or(Letter::B, |l| l.0);
        self.w.flow.tok_mut(t).c.0.letter = l;
    }
    /// A head has come off: perhaps somebody has asked for one.
    pub(crate) fn is_wanted(&mut self, t: Tok) {
        let x = self.dice(t as u64, 74);
        let d = &mut self.w.flow.tok_mut(t).c.0;
        if d.what != What::Head { return; }
        if x < WANTED[0] { (d.errand, d.how) = (Errand::Graft, String::new()); } else if x < WANTED[0] + WANTED[1] { (d.errand, d.how) = (Errand::Copy, ["true", "gentle", "knows", "moved", "part"][t as usize % 5].into()); }
    }
    /// Somebody goes over into a new head, and the old one is empty from then on. (In a town works there is only one docket for both.)
    pub(crate) fn moves_over(&mut self, s: St, t: Tok) {
        if self.w.flow.posts[s as usize].run.as_ref().is_none_or(|r| r.toks.len() > 1) { return; }
        let old = &mut self.w.flow.tok_mut(t).c.0;
        let d = Docket { grams: 0, ..old.clone() };
        (old.some, old.on, old.errand) = (false, false, Errand::None);
        self.w.flow.born(s, None, Bare(d));
    }
    /// Something is finished in that moment, where the table stands last: so many of it.
    pub(crate) fn counts(&mut self, s: St) {
        let make = self.g.posts[s as usize].make;
        let Some(t) = self.w.flow.posts[s as usize].run.as_ref().and_then(|r| r.toks.first().copied()).filter(|t| *t != 0) else { return };
        let d = &self.w.flow.tok(t).c.0;
        let Some(m) = Made::by_id(&d.how).filter(|_| d.what == What::Work && d.errand == Errand::None) else { return };
        let last = d.at as usize + 1 == m.stops.len() + m.floor.len() && !m.awake() && d.order == 0;
        if (make == "pickup" || last && matches!(make, "round" | "proof" | "graver")) && self.w.did_last(s) != crate::works_great::BY {
            *self.ends.entry(format!("(made: {})", m.id)).or_default() += if d.order != 0 { 1 } else { m.things as u32 };
            if d.order != 0 {
                let (order, since) = (d.order, d.since);
                self.days.push(((self.w.flow.now - since) as f32) / 60_000.0);
                if let Some(a) = self.asked.iter_mut().find(|a| a.0 == order) { a.1 = a.1.saturating_sub(1); }
                self.asked.retain(|a| a.1 > 0);
            }
        }
    }
    /// What there is of it now, for whoever draws up a table of an hour: how many hang there, on the wheels, before the left wall and on it, on the ring of -7, under the square, on the floor; how many tables have something on them; how many
    /// are on the ring on 0 and on the river; how many wait; and in how many boxes of the roads there is a table.
    pub fn glance(&self) -> [usize; 13] {
        let (g, f) = (&self.g, &self.w.flow);
        let Some(q) = g.gears.as_deref() else { return [0; 13] };
        let ring = |r: &str| q.ring(r).map_or(0, |r| f.on_ring(q, r));
        let hung = |ok: &dyn Fn(&str) -> bool| f.toks.iter().filter(|t| t.c.0.framed && match t.at { Where::On(w) => ok(&g.ways[w as usize].id), Where::In(s) | Where::Kept(s, _) => ok(g.posts[s as usize].id), Where::Floor => false }).count();
        let rows: Vec<&str> = crate::plan_great::ROWS.iter().flat_map(|r| r.1.iter().copied()).collect();
        [
            self.w.hung(), f.on_wheel(0) + f.on_wheel(1), hung(&|w| w.starts_with("pier") || w.starts_with("fan") || w.ends_with(".in") && w.starts_with("row")), hung(&|w| w.starts_with("row") && !w.ends_with(".in") || rows.contains(&w)),
            ring("ring7"), ring("square"), ring("floor"), f.toks.iter().filter(|t| t.c.0.what == What::Work).count(), ring("ring0"), ring("river"), f.kept(g.st("pickup")).filter(|k| k.1.c.0.what == What::Ware).count(), self.lines.iter().sum::<u32>() as usize + self.wants.len(),
            f.toks.iter().filter(|t| t.c.0.what == What::Work && match t.at { Where::On(w) => q.goes_with(w).is_some() && matches!(g.ways[w as usize].from, End::At(_)), Where::In(s) => q.stands_in(s).is_some(), _ => false }).count(),
        ]
    }
    pub const GLANCE: [&'static str; 13] = ["hang there", ".. on the wheels", ".. before the left wall", ".. on the four rows", "ring of -7", "under the square", "on the floor", "tables with something on them", "ring on 0", "river", "behind the little doors", "wait at the scales", "tables on the roads"];
    /// Whoever hangs in a frame, sits at a table or rides on the river and has not been a step further for so long; not those who hang on the wheels, for they go round. Who, where, and for how many seconds.
    pub fn stands(&self, seen: &mut std::collections::HashMap<Tok, (Where, Um, u64)>, over: u64) -> Vec<(Tok, String, u64)> {
        let (g, f) = (&self.g, &self.w.flow);
        let q = g.gears.as_deref();
        let mut out = vec![];
        for t in &f.toks {
            let d = &t.c.0;
            if matches!(d.what, What::Frame | What::Table | What::Load | What::Ware | What::Cube | What::Limb) || matches!(t.at, Where::Kept(..)) || matches!(t.at, Where::In(s) if g.posts[s as usize].id == "regulator") { seen.remove(&t.id); continue; }
            let along = f.along(t.id).map_or(0, |a| a.1);
            let wheel = matches!(t.at, Where::On(w) if q.is_some_and(|q| q.is_on_a_wheel(w).is_some()));
            let was = seen.entry(t.id).or_insert((t.at, along, f.now));
            if (was.0, was.1) != (t.at, along) || wheel { *was = (t.at, along, f.now); }
            if f.now - was.2 > over { out.push((t.id, format!("{}{:?}:{}{} {}", if d.some { "*" } else { "" }, d.what, d.letter.letter(), if d.how.is_empty() { String::new() } else { format!("/{}", d.how) }, match t.at { Where::On(w) => g.ways[w as usize].id.clone(), Where::In(s) => format!("[{}]", g.posts[s as usize].id), _ => String::new() }), (f.now - was.2) / 1000)); }
        }
        let f = &self.w.flow;
        seen.retain(|t, _| f.get(*t).is_some());
        out
    }
}
