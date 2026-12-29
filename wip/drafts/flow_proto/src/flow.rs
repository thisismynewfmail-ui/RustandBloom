//! The works as a plan of ways: what is on which of them, what stands at which door, and what happens next. It knows nobody and calls nobody:
//! it says what has happened ([`Hap`]) and is told what is to be done about it. Whole numbers only: milliseconds, micrometres, and millimetres a second
//! (which is micrometres a millisecond), so that a day in one piece and a day in steps of a twentieth of a second end in the same place to the last bit.

use std::collections::VecDeque;

pub type Ms = u64;
pub type Um = u32;
pub type Tok = u32;
pub type St = u8;
pub type Tr = u8;

/// Where a way begins and ends: at a station, or at a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End { At(St), Node(u8) }

#[derive(Clone, Debug)]
pub struct Track { pub id: &'static str, pub from: End, pub to: End, pub um: Um, pub mm_s: u32, pub pitch: Um, pub cap: u8, /** a belt: if the first stands, all stand */ pub rigid: bool, pub circuit: u8 }

pub struct Graph {
    pub posts: Vec<&'static str>,
    pub tracks: Vec<Track>,
    pub nodes: u8,
    /// node x station -> the way that leads there; 255: go on
    way: Vec<Vec<Tr>>,
    on: Vec<Tr>,
    pub circuit: Vec<u8>,
}
impl Graph {
    pub fn new(posts: Vec<&'static str>, tracks: Vec<Track>, nodes: u8, on: &[&str], circuit: Vec<u8>) -> Graph {
        let mut way = vec![vec![255; posts.len()]; nodes as usize];
        for s in 0..posts.len() {
            // (from the door backwards: how many metres it is from each switch, and by which way one sets out)
            let mut far = vec![u64::MAX; nodes as usize];
            loop {
                let mut better = false;
                for (i, t) in tracks.iter().enumerate() {
                    let End::Node(a) = t.from else { continue };
                    let rest = match t.to { End::At(q) => if q as usize == s { 0 } else { continue }, End::Node(b) => if far[b as usize] == u64::MAX { continue } else { far[b as usize] } };
                    let d = rest + t.um as u64;
                    if d < far[a as usize] { (far[a as usize], way[a as usize][s], better) = (d, i as Tr, true); }
                }
                if !better { break; }
            }
        }
        let on = on.iter().map(|id| if id.is_empty() { 255 } else { tracks.iter().position(|t| t.id == *id).unwrap_or_else(|| panic!("no way called {id}")) as Tr }).collect();
        Graph { posts, tracks, nodes, way, on, circuit }
    }
    pub fn st(&self, id: &str) -> St { self.posts.iter().position(|p| *p == id).unwrap_or_else(|| panic!("no station called {id}")) as St }
    pub fn tr(&self, id: &str) -> Tr { self.tracks.iter().position(|p| p.id == id).unwrap_or_else(|| panic!("no way called {id}")) as Tr }
    pub fn into(&self, s: St) -> impl Iterator<Item = Tr> + '_ { self.tracks.iter().enumerate().filter(move |t| t.1.to == End::At(s)).map(|t| t.0 as Tr) }
    pub fn out_of(&self, s: St) -> impl Iterator<Item = Tr> + '_ { self.tracks.iter().enumerate().filter(move |t| t.1.from == End::At(s)).map(|t| t.0 as Tr) }
    pub fn between(&self, a: St, b: St) -> Option<Tr> { self.tracks.iter().position(|t| t.from == End::At(a) && t.to == End::At(b)).map(|i| i as Tr) }
    /// What is wrong with the plan, in words.
    pub fn check(&self) -> Vec<String> {
        let mut bad = vec![];
        for (s, id) in self.posts.iter().enumerate() {
            if self.into(s as St).next().is_none() && !matches!(*id, "intake" | "cart") { bad.push(format!("nothing ever gets to \"{id}\"")); }
        }
        for t in &self.tracks {
            let fit = (t.um / t.pitch.max(1) + 1) as u8;
            if t.cap > fit { bad.push(format!("\"{}\" is to hold {} and has room for {fit}", t.id, t.cap)); }
            if t.mm_s == 0 || t.um == 0 { bad.push(format!("\"{}\" goes nowhere", t.id)); }
        }
        for n in 0..self.nodes { if self.on[n as usize] == 255 { bad.push(format!("switch {n} has no way on")); } if !self.tracks.iter().any(|t| t.to == End::Node(n)) { bad.push(format!("nothing ever gets to switch {n}")); } }
        bad
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where { On(Tr), In(St), Kept(St, u16), Floor }
#[derive(Clone, Debug, PartialEq)]
pub struct Token<C> { pub id: Tok, pub at: Where, pub to: Option<St>, /** by which way, where there are two to one door */ pub by: Tr, pub c: C }
/// A job as it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Run { pub toks: Vec<Tok>, pub t: Ms, pub long: Ms, pub due: Vec<Ms>, pub done: u8, pub jam: Option<Ms>, /** it is over, and nobody has taken them out yet */ pub over: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Post { pub run: Option<Run>, pub halt: bool, pub asked: bool, /** that it is over has been said */ pub told: bool, pub not_before: Ms }
/// Whoever is furthest along comes first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lane { pub q: Vec<(Tok, Um)>, pub owed: u8, pub halt: bool }

/// What has happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hap { Beat, /** gone past a switch: whoever hangs there has seen what is at it */ Past(Tok, u8), /** at the door, and somebody else is within */ Door(Tok, St), Idle(St), Deed(St, u8), Jammed(St), Over(St) }
pub const BEAT: Ms = 5_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Flow<C> { pub now: Ms, pub toks: Vec<Token<C>>, pub next_id: Tok, pub posts: Vec<Post>, pub lanes: Vec<Lane>, pub power: u8, out: VecDeque<Hap> }

impl<C> Flow<C> {
    pub fn new(g: &Graph) -> Flow<C> {
        Flow { now: 0, toks: vec![], next_id: 1, posts: vec![Post::default(); g.posts.len()], lanes: vec![Lane::default(); g.tracks.len()], power: 255, out: VecDeque::new() }
    }
    // (in the order of their numbers: found by halves)
    pub fn tok(&self, id: Tok) -> &Token<C> { &self.toks[self.toks.binary_search_by_key(&id, |t| t.id).expect("a token that is there")] }
    pub fn tok_mut(&mut self, id: Tok) -> &mut Token<C> { let i = self.toks.binary_search_by_key(&id, |t| t.id).expect("a token that is there"); &mut self.toks[i] }
    pub fn add(&mut self, at: Where, to: Option<St>, c: C) -> Tok { let id = self.next_id; self.next_id += 1; self.toks.push(Token { id, at, to, by: 255, c }); id }
    pub fn gone(&mut self, id: Tok) -> C { let i = self.toks.binary_search_by_key(&id, |t| t.id).expect("there"); self.toks.remove(i).c }

    pub fn room(&self, g: &Graph, t: Tr) -> bool { let l = &self.lanes[t as usize]; l.q.len() + (l.owed as usize) < g.tracks[t as usize].cap as usize }
    /// Is its beginning clear? Whoever was set down last has got a pitch along it.
    pub fn clear(&self, g: &Graph, t: Tr) -> bool { let t = t as usize; self.lanes[t].q.last().is_none_or(|q| q.1 >= g.tracks[t].pitch.min(g.tracks[t].um)) }
    /// How long until it is.
    fn clears(&self, g: &Graph, t: usize) -> Option<Ms> { let q = self.lanes[t].q.last()?; let w = &g.tracks[t]; let p = w.pitch.min(w.um); (q.1 < p && self.moves(g, t)).then(|| ((p - q.1) as u64).div_ceil(w.mm_s as u64)) }
    fn moves(&self, g: &Graph, t: usize) -> bool { !self.lanes[t].halt && self.power >> g.tracks[t].circuit & 1 == 1 }
    fn runs(&self, g: &Graph, s: usize) -> bool { !self.posts[s].halt && self.power >> g.circuit[s] & 1 == 1 }
    /// Those who stand at its door: which way they came, and who.
    pub fn at_door(&self, g: &Graph, s: St) -> Vec<(Tr, Tok)> { g.into(s).filter_map(|t| self.lanes[t as usize].q.first().filter(|q| q.1 == g.tracks[t as usize].um).map(|q| (t, q.0))).collect() }

    /// Set down at the beginning of a way.
    pub fn put(&mut self, id: Tok, t: Tr) { self.tok_mut(id).at = Where::On(t); self.lanes[t as usize].q.push((id, 0)); }
    /// The same, where a job had bespoken the place.
    pub fn emit(&mut self, id: Tok, t: Tr) { self.lanes[t as usize].owed -= 1; self.put(id, t); }
    /// Off whatever it is on, or in.
    pub fn off(&mut self, id: Tok) { if let Where::On(t) = self.tok(id).at { self.lanes[t as usize].q.retain(|q| q.0 != id); } }
    pub fn owe(&mut self, t: Tr, n: u8) { self.lanes[t as usize].owed += n; }
    pub fn let_off(&mut self, t: Tr) { self.lanes[t as usize].owed -= 1; }
    pub fn begin(&mut self, s: St, toks: Vec<Tok>, long: Ms, due: Vec<Ms>, jam: Option<Ms>) {
        for id in &toks { self.off(*id); self.tok_mut(*id).at = Where::In(s); }
        self.posts[s as usize].run = Some(Run { toks, t: 0, long, due, done: 0, jam, over: false });
    }

    fn soonest(&self, g: &Graph) -> Ms {
        let mut dt = (self.now / BEAT + 1) * BEAT - self.now;
        for (i, l) in self.lanes.iter().enumerate() {
            if let Some((_, s)) = l.q.first().filter(|_| self.moves(g, i)) { let t = &g.tracks[i]; if *s < t.um { dt = dt.min(((t.um - s) as u64).div_ceil(t.mm_s as u64)); } }
            if let Some(n) = self.clears(g, i) { dt = dt.min(n.max(1)); }
        }
        for (i, p) in self.posts.iter().enumerate() {
            if let Some(r) = p.run.as_ref().filter(|r| !r.over && self.runs(g, i)) { let n = r.due.get(r.done as usize).copied().unwrap_or(r.long).min(r.long).min(r.jam.unwrap_or(r.long)); dt = dt.min(n.saturating_sub(r.t)); }
        }
        dt
    }
    fn advance(&mut self, g: &Graph, dt: Ms) {
        for i in 0..self.lanes.len() {
            if self.lanes[i].q.is_empty() || !self.moves(g, i) { continue; }
            let t = &g.tracks[i];
            let by = (dt * t.mm_s as u64).min(u32::MAX as u64 / 2) as u32;
            let q = &mut self.lanes[i].q;
            if t.rigid { let d = by.min(t.um - q[0].1); q.iter_mut().for_each(|q| q.1 += d); continue; }
            let mut ahead = t.um + t.pitch;
            for q in q.iter_mut() { q.1 = (q.1 + by).min(ahead.saturating_sub(t.pitch).max(q.1)); ahead = q.1; }
        }
        for i in 0..self.posts.len() { if self.runs(g, i) { if let Some(r) = self.posts[i].run.as_mut().filter(|r| !r.over) { r.t += dt; } } }
        self.now += dt;
    }
    /// The next thing that happens before `until`; none, and it is that time.
    pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        loop {
            if let Some(h) = self.out.pop_front() { return Some(h); }
            // ---- whatever can go on at a switch goes on
            let mut went = false;
            for i in 0..self.lanes.len() {
                let t = &g.tracks[i];
                let Some((id, s)) = self.lanes[i].q.first().copied().filter(|q| q.1 == t.um) else { continue };
                let _ = s;
                let End::Node(n) = t.to else { continue };
                if !self.moves(g, i) { continue; }
                let tk = self.tok(id);
                let side = if tk.by != 255 && g.tracks[tk.by as usize].from == t.to { tk.by } else { tk.to.map_or(255, |s| g.way[n as usize][s as usize]) };
                let to = if side != 255 && self.room(g, side) { side } else { g.on[n as usize] };
                let to = if to == 255 { side } else { to };
                if to as usize == i || !self.room(g, to) || !self.clear(g, to) { continue; }
                self.lanes[i].q.remove(0);
                self.put(id, to);
                self.out.push_back(Hap::Past(id, n));
                went = true;
            }
            if went { continue; }
            // ---- whoever is done with is let out as soon as the ways out are clear
            for s in 0..self.posts.len() {
                if self.posts[s].run.as_ref().is_some_and(|r| r.over) && !self.posts[s].told && g.out_of(s as St).all(|t| self.lanes[t as usize].owed == 0 || self.clear(g, t)) { self.posts[s].told = true; self.out.push_back(Hap::Over(s as St)); }
            }
            if !self.out.is_empty() { continue; }
            // ---- a door with somebody at it, and nobody within
            for s in 0..self.posts.len() {
                let p = &self.posts[s];
                if p.run.is_none() && !p.asked && !p.halt && self.now >= p.not_before { self.posts[s].asked = true; self.out.push_back(Hap::Idle(s as St)); }
            }
            if !self.out.is_empty() { continue; }
            let dt = self.soonest(g);
            if self.now + dt > until { let left = until - self.now; self.advance(g, left); return None; }
            self.advance(g, dt);
            // ---- and what is due now, always in the same order
            for s in 0..self.posts.len() {
                if !self.runs(g, s) { continue; }
                let Some(r) = self.posts[s].run.as_mut().filter(|r| !r.over) else { continue };
                while r.due.get(r.done as usize).is_some_and(|d| *d <= r.t) { self.out.push_back(Hap::Deed(s as St, r.done)); r.done += 1; }
                if r.jam.is_some_and(|j| j <= r.t) { r.jam = None; self.posts[s].halt = true; self.out.push_back(Hap::Jammed(s as St)); continue; }
                if r.t >= r.long { r.over = true; self.posts[s].told = false; }
            }
            for i in 0..self.lanes.len() {
                if let End::At(s) = g.tracks[i].to { if self.lanes[i].q.first().is_some_and(|q| q.1 == g.tracks[i].um) && self.posts[s as usize].run.is_none() { self.posts[s as usize].asked = false; } }
            }
            if self.now % BEAT == 0 { for p in &mut self.posts { p.asked = false; } self.out.push_back(Hap::Beat); }
        }
    }
    /// Nobody is in two places, or in none.
    pub fn sound(&self, g: &Graph) -> Result<(), String> {
        let mut seen = std::collections::HashMap::new();
        for (i, l) in self.lanes.iter().enumerate() {
            if l.q.len() > g.tracks[i].cap as usize { return Err(format!("\"{}\" holds {} of {}", g.tracks[i].id, l.q.len(), g.tracks[i].cap)); }
            if l.q.windows(2).any(|w| w[0].1 < w[1].1) { return Err(format!("\"{}\": one has gone through another", g.tracks[i].id)); }
            for (id, _) in &l.q { if seen.insert(*id, Where::On(i as Tr)).is_some() { return Err(format!("{id} is in two places")); } }
        }
        for (s, p) in self.posts.iter().enumerate() { for id in p.run.iter().flat_map(|r| &r.toks) { if seen.insert(*id, Where::In(s as St)).is_some() { return Err(format!("{id} is in two places")); } } }
        for t in &self.toks {
            match t.at { Where::On(_) | Where::In(_) => if seen.get(&t.id) != Some(&t.at) { return Err(format!("{} is written down at {:?} and is at {:?}", t.id, t.at, seen.get(&t.id))); }, _ => if seen.contains_key(&t.id) { return Err(format!("{} is kept and is on its way", t.id)); } }
        }
        if seen.len() > self.toks.len() { return Err("somebody is there who is in no list".into()); }
        Ok(())
    }
}
