//! A works without people in it, to see whether the plan holds: the graph of 33_flow.md with made-up scores.
mod flow;
use flow::*;
use std::collections::{BTreeMap, HashMap};

fn mix(mut z: u64) -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ z >> 30).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ z >> 27).wrapping_mul(0x94D049BB133111EB); z ^ z >> 31 }
fn dice(a: u64, b: u64, c: u64) -> f64 { (mix(mix(mix(a) ^ b) ^ c) >> 11) as f64 / (1u64 << 53) as f64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Fate { Whole, Pick, Head, Cube, Plate, Break }
#[derive(Clone, Debug, PartialEq)]
enum Cargo { Soul { fate: Option<Fate>, begun: bool, since: Ms, rounds: u16, heavy: bool }, Head { looked: Ms, in_since: Ms, want: u8 }, Trunk { good: bool, stage: u8 }, Body { fate: Option<Fate>, begun: bool, since: Ms }, Part { good: bool }, Load { kg: u32 }, Heat, Ingot, Block { soul: bool, plate: bool }, Goods, Frame }

fn plan(kuro: bool) -> Graph {
    let k = if kuro { 0.85 } else { 1.0 };
    let posts = vec!["intake", "cart", "strip", "wash", "hang", "sorter", "limber1", "limber2", "header", "drain", "unwind", "tester", "reader", "quiet", "vault", "graft", "clone", "rebuild", "pegs", "hopper", "cuber", "platen", "jaws", "shredder", "magnet", "stacks", "furnace", "ladle", "forge", "baler", "store"];
    let st = |id: &str| End::At(posts.iter().position(|p| *p == id).expect(id) as St);
    let n = End::Node;
    let mut t: Vec<Track> = vec![];
    // kind: 'r' rail with frames 2.4 m apart, 'b' belt .9, 'c' cups .8, 'h' chute, 'l' lift 2.0
    let mut w = |id: &'static str, kind: char, from: End, to: End, m: f64, v: f64, cap: u8| {
        let (pitch, rigid, circuit) = match kind { 'r' => (2.4, false, 0), 'b' => (0.9, false, 1), 'c' => (0.8, true, 1), 'h' => (0.5, false, 2), _ => (2.0, true, 3) };
        t.push(Track { id, from, to, um: (m * k * 1e6) as Um, mm_s: (v * 1000.0) as u32, pitch: (pitch * 1e6) as Um, cap: cap.min((m * k / pitch) as u8 + 1), rigid, circuit });
    };
    // ---- in
    w("in", 'l', st("intake"), st("strip"), 9.0, 0.5, 3);
    w("tip", 'h', st("cart"), st("hopper"), 30.0, 9.0, 12);
    w("c-h", 'l', st("cart"), st("hang"), 12.0, 0.5, 3);
    w("h-up", 'l', st("hang"), st("store"), 12.0, 0.5, 2);
    w("s-w", 'r', st("strip"), st("wash"), 5.0, 0.35, 2);
    w("w-h", 'r', st("wash"), st("hang"), 5.0, 0.35, 2);
    w("h-s", 'r', st("hang"), st("sorter"), 9.0, 0.35, 3);
    w("goods", 'l', st("strip"), st("store"), 9.0, 0.4, 4);
    w("rags", 'h', st("strip"), st("baler"), 40.0, 9.0, 6);
    w("s-cups", 'c', st("strip"), st("reader"), 24.0, 0.4, 20);
    // ---- the ring: J7 -> S14 -> J14 -> S40 -> J40 -> foot -> S7 -> J7
    w("r1", 'r', n(0), n(1), 40.0, 0.25, 60);
    w("r2", 'r', n(1), n(2), 10.0, 0.25, 60);
    w("r3", 'r', n(2), n(3), 116.0, 0.25, 60);
    w("r4", 'r', n(3), n(4), 10.0, 0.25, 60);
    w("r5", 'r', n(4), n(5), 36.0, 0.25, 60);
    w("r6", 'r', n(5), n(6), 176.0, 0.50, 90);
    w("r7", 'r', n(6), n(0), 10.0, 0.25, 6);
    // ---- the loop on -7: past the hanging-up, and the sorting machine
    w("7a", 'r', n(6), n(7), 8.0, 0.30, 4);
    w("7b", 'r', n(7), n(8), 9.0, 0.30, 4);
    w("7c", 'r', n(8), n(0), 7.0, 0.30, 3);
    w("7-h", 'r', n(7), st("hang"), 13.0, 0.35, 6);
    w("7-d", 'r', n(7), st("hang"), 6.0, 0.35, 2);
    w("7-s", 'r', n(8), st("sorter"), 6.0, 0.35, 2);
    w("s-0", 'r', st("sorter"), n(0), 6.0, 0.35, 2);
    // ---- the loop on -14: past two bays, the head cutter, the drain
    w("14a", 'r', n(1), n(9), 6.0, 0.30, 3);
    w("14b", 'r', n(9), n(10), 8.0, 0.30, 4);
    w("14c", 'r', n(10), n(11), 8.0, 0.30, 4);
    w("14d", 'r', n(11), n(12), 8.0, 0.30, 4);
    w("14e", 'r', n(12), n(2), 8.0, 0.30, 4);
    w("14-l1", 'r', n(9), st("limber1"), 5.0, 0.35, 2);
    w("14-l2", 'r', n(10), st("limber2"), 5.0, 0.35, 2);
    w("14-h", 'r', n(11), st("header"), 5.0, 0.35, 2);
    w("14-d", 'r', n(12), st("drain"), 5.0, 0.35, 2);
    w("l1-o", 'r', st("limber1"), n(10), 6.0, 0.35, 2);
    w("l2-o", 'r', st("limber2"), n(11), 6.0, 0.35, 2);
    w("h-o", 'r', st("header"), n(12), 6.0, 0.35, 2);
    w("d-o", 'r', st("drain"), n(2), 8.0, 0.35, 2);
    w("h-d", 'r', st("header"), st("drain"), 7.0, 0.35, 2);
    w("d-u", 'r', st("drain"), st("unwind"), 6.0, 0.35, 2);
    w("d-t", 'b', st("drain"), st("tester"), 8.0, 0.30, 4);
    // ---- the loop on -40: past the cube, the plate, the shredder
    w("40a", 'r', n(3), n(13), 8.0, 0.30, 4);
    w("40b", 'r', n(13), n(14), 9.0, 0.30, 4);
    w("40c", 'r', n(14), n(15), 9.0, 0.30, 4);
    w("40d", 'r', n(15), n(4), 8.0, 0.30, 4);
    w("40-c", 'r', n(13), st("cuber"), 6.0, 0.35, 2);
    w("40-p", 'r', n(14), st("platen"), 6.0, 0.35, 2);
    w("40-x", 'r', n(15), st("shredder"), 6.0, 0.35, 2);
    w("c-o", 'r', st("cuber"), n(14), 6.0, 0.35, 2);
    w("p-o", 'r', st("platen"), n(15), 6.0, 0.35, 2);
    w("x-o", 'r', st("shredder"), n(4), 6.0, 0.35, 2);
    // ---- heads
    w("h-r", 'c', st("header"), st("reader"), 16.0, 0.4, 12);
    w("r-q", 'b', st("reader"), st("quiet"), 4.0, 0.3, 3);
    w("r-v", 'b', st("reader"), st("vault"), 7.0, 0.3, 5);
    w("q-v", 'b', st("quiet"), st("vault"), 6.0, 0.3, 4);
    w("v-r", 'b', st("vault"), st("reader"), 6.0, 0.3, 4);
    w("v-g", 'c', st("vault"), st("graft"), 14.0, 0.4, 4);
    w("v-c", 'c', st("vault"), st("clone"), 14.0, 0.4, 3);
    w("v-b", 'c', st("vault"), st("rebuild"), 15.0, 0.4, 3);
    w("v-up", 'l', st("vault"), st("store"), 26.0, 0.5, 4);
    w("v-x", 'h', st("vault"), st("cuber"), 40.0, 9.0, 4);
    w("c-v", 'c', st("clone"), st("vault"), 14.0, 0.4, 4);
    w("g-up", 'l', st("graft"), st("store"), 34.0, 0.5, 4);
    w("b-up", 'l', st("rebuild"), st("store"), 34.0, 0.5, 3);
    // ---- parts
    w("l1-t", 'b', st("limber1"), st("tester"), 12.0, 0.30, 12);
    w("l2-t", 'b', st("limber2"), st("tester"), 10.0, 0.30, 10);
    w("t-p", 'c', st("tester"), st("pegs"), 16.0, 0.35, 14);
    w("t-h", 'h', st("tester"), st("hopper"), 24.0, 9.0, 8);
    w("u-h", 'h', st("unwind"), st("hopper"), 26.0, 9.0, 6);
    w("p-h", 'h', st("pegs"), st("hopper"), 14.0, 9.0, 6);
    w("p-up", 'l', st("pegs"), st("store"), 34.0, 0.5, 10);
    w("p-b", 'c', st("pegs"), st("rebuild"), 6.0, 0.35, 7);
    // ---- breaking
    w("o-j", 'b', st("hopper"), st("jaws"), 8.0, 0.30, 8);
    w("o-x", 'b', st("hopper"), st("shredder"), 9.0, 0.30, 8);
    w("o-c", 'b', st("hopper"), st("cuber"), 8.0, 0.30, 8);
    w("j-m", 'b', st("jaws"), st("magnet"), 9.0, 0.30, 10);
    w("x-m", 'b', st("shredder"), st("magnet"), 9.0, 0.30, 10);
    w("m-f", 'h', st("magnet"), st("furnace"), 12.0, 6.0, 12);
    w("f-l", 'l', st("furnace"), st("ladle"), 9.0, 0.4, 2);
    w("l-f", 'b', st("ladle"), st("forge"), 8.0, 0.25, 6);
    w("l-up", 'l', st("ladle"), st("store"), 52.0, 0.6, 12);
    w("f-up", 'l', st("forge"), st("hang"), 44.0, 0.6, 4);
    w("c-k", 'b', st("cuber"), st("stacks"), 10.0, 0.20, 6);
    w("p-k", 'b', st("platen"), st("stacks"), 11.0, 0.20, 5);
    w("k-up", 'l', st("stacks"), st("store"), 50.0, 0.5, 4);
    w("k-f", 'l', st("stacks"), st("furnace"), 14.0, 0.3, 2);
    w("b-f", 'b', st("baler"), st("furnace"), 12.0, 0.25, 4);
    let circuit = posts.iter().map(|p| match *p { "hopper" | "cuber" | "platen" | "jaws" | "shredder" | "magnet" | "stacks" | "furnace" | "ladle" | "forge" | "baler" => 5, "reader" | "quiet" | "vault" | "graft" | "clone" | "rebuild" | "pegs" => 6, _ => 4 }).collect();
    Graph::new(posts, t, 16, &["r1", "r2", "r3", "r4", "r5", "r6", "r7", "7b", "7c", "14b", "14c", "14d", "14e", "40b", "40c", "40d"], circuit)
}

struct Works { look_next: Ms, whole: u32, cart: f64, orders_a_day: [f64; 4], keep_b: usize, g: Graph, f: Flow<Cargo>, seed: u64, keep: usize, frames: u32, orders: u32, stats: BTreeMap<String, f64>, busy: HashMap<St, (Ms, u32)>, log: u64, n: u64, begun_at: Vec<(Ms, St)>, cycle: Vec<f64>, wip: Vec<usize>, souls_out: BTreeMap<String, u32>, supply: f64, night: u64, pub hands: bool }
impl Works {
    fn new(seed: u64, kuro: bool, keep: usize, line: usize, heads: usize, cubes: usize, supply: f64, cart: f64, orders_a_day: [f64; 4]) -> Works {
        let g = plan(kuro);
        let bad = g.check();
        assert!(bad.is_empty(), "{bad:#?}");
        let f = Flow::new(&g);
        let mut w = Works { look_next: 0, whole: 0, cart, orders_a_day, keep_b: if kuro { 8 } else { 10 }, g, f, seed, keep, frames: if kuro { 34 } else { 40 }, orders: 0, stats: BTreeMap::new(), busy: HashMap::new(), log: 0, n: 0, begun_at: vec![], cycle: vec![], wip: vec![], souls_out: BTreeMap::new(), supply, night: 0, hands: true };
        // ---- the first morning: whoever is there hangs all along the ring, as far apart as the dice will have it
        let rings: Vec<(Tr, f64)> = ["r1", "r3", "r5", "r6"].iter().map(|r| { let t = w.g.tr(r); (t, w.g.tracks[t as usize].um as f64 / w.g.tracks[t as usize].mm_s as f64) }).collect();
        let all: f64 = rings.iter().map(|r| r.1).sum();
        let mut at: Vec<(Tr, Um, bool)> = vec![];
        for i in 0..w.frames as usize {
            // (as time goes by, evenly: twice as dense where it goes at half the speed)
            let mut x = (i as f64 + 0.35 * dice(seed, 1, i as u64)) / w.frames as f64 * all;
            for (t, long) in &rings { if x < *long { at.push((*t, (x * w.g.tracks[*t as usize].mm_s as f64) as Um, false)); break; } x -= long; }
        }
        let mut who: Vec<usize> = (0..at.len()).collect();
        who.sort_by(|a, b| dice(seed, 2, *a as u64).total_cmp(&dice(seed, 2, *b as u64)));
        let bodies: Vec<usize> = who.iter().copied().skip(line).take(if kuro { 8 } else { 10 }).collect();
        for i in who.iter().take(line) { at[*i].2 = true; }
        let nameless: Vec<(Tr, Um)> = bodies.iter().map(|i| (at[*i].0, at[*i].1)).collect();
        for t in rings.iter().map(|r| r.0) {
            let mut v: Vec<(Um, bool)> = at.iter().filter(|a| a.0 == t).map(|a| (a.1, a.2)).collect();
            v.sort_by(|a, b| b.0.cmp(&a.0));
            for (s, soul) in v {
                let id = w.f.next_id as u64;
                let c = if soul { Cargo::Soul { fate: Some(w.sort(id)), begun: false, since: 0, rounds: (dice(seed, 3, id) * 9.0) as u16, heavy: false } } else if nameless.contains(&(t, s)) { Cargo::Body { fate: Some(w.sort_body(id)), begun: false, since: 0 } } else { Cargo::Frame };
                let id = w.f.add(Where::On(t), None, c);
                w.f.lanes[t as usize].q.push((id, s));
            }
        }
        let (v, k) = (w.g.st("vault"), w.g.st("stacks"));
        for i in 0..heads { w.f.add(Where::Kept(v, i as u16), None, Cargo::Head { looked: 0, in_since: 0, want: 0 }); }
        for i in 0..cubes { w.f.add(Where::Kept(k, i as u16), None, Cargo::Block { soul: true, plate: i % 4 == 3 }); }
        let p = w.g.st("pegs");
        for i in 0..24 { w.f.add(Where::Kept(p, i), None, Cargo::Part { good: true }); }
        // (nobody is given anything to look at before the second of the day it is due)
        for t in &mut w.f.toks { if let Cargo::Head { looked, .. } = &mut t.c { *looked = (dice(seed, 9, t.id as u64) * 2400.0 * 1000.0) as Ms; } }
        w
    }
    fn sort(&self, id: u64) -> Fate { let x = dice(self.seed, 11, id); if x < 0.10 { Fate::Whole } else if x < 0.38 { Fate::Pick } else if x < 0.68 { Fate::Head } else if x < 0.90 { Fate::Cube } else if x < 0.98 { Fate::Plate } else { Fate::Break } }
    fn sort_body(&self, id: u64) -> Fate { let x = dice(self.seed, 12, id); if x < 0.62 { Fate::Pick } else if x < 0.84 { Fate::Cube } else { Fate::Break } }
    fn secs(&self, a: f64, b: f64, tag: u64) -> Ms { ((a + (b - a) * dice(self.seed, 21 + tag, self.n)) * 1000.0) as Ms }
    fn note(&mut self, k: &str, v: f64) { *self.stats.entry(k.into()).or_default() += v; }
    fn kept(&self, s: St) -> impl Iterator<Item = &Token<Cargo>> { self.f.toks.iter().filter(move |t| matches!(t.at, Where::Kept(q, _) if q == s)) }
    fn shelf(&self, s: St) -> u16 { let mut v: Vec<u16> = self.kept(s).map(|t| if let Where::Kept(_, k) = t.at { k } else { 0 }).collect(); v.sort_unstable(); (0..).find(|k| v.binary_search(k).is_err()).unwrap() }
    fn begin(&mut self, s: St, toks: Vec<Tok>, a: f64, b: f64, n: usize, owes: &[(&str, u8)]) {
        self.n += 1;
        let long = self.secs(a, b, s as u64);
        let due = (1..=n).map(|i| long * i as u64 / (n as u64 + 1)).collect();
        for (t, k) in owes { let t = self.g.tr(t); self.f.owe(t, *k); }
        // (one job in ninety sticks)
        let jam = (dice(self.seed, 77, self.n) < 0.005).then(|| long / 2);
        self.begun_at.push((self.f.now, s));
        let e = self.busy.entry(s).or_default(); e.0 += long; e.1 += 1;
        self.f.begin(s, toks, long, due, jam);
    }
    fn free(&self, t: &str, n: u8) -> bool { let t = self.g.tr(t); let l = &self.f.lanes[t as usize]; l.q.len() + (l.owed + n) as usize <= self.g.tracks[t as usize].cap as usize }
    fn new_soul(&mut self) { let s = self.g.st("intake"); if self.f.posts[s as usize].run.is_none() && self.free("in", 1) { let id = self.f.add(Where::Floor, None, Cargo::Soul { fate: None, begun: false, since: self.f.now, rounds: 0, heavy: false }); self.begin(s, vec![id], 16.0, 24.0, 1, &[("in", 1)]); self.note("souls in", 1.0); } else { self.orders += 1; } }

    fn beat(&mut self) {
        let now = self.f.now;
        const DAY: Ms = 2_400_000;
        // ---- who comes: people by day, the cart at five in the morning and at three
        let day = now / DAY;
        let k = now / BEAT;
        if (now % DAY) as f64 / DAY as f64 > 0.29 && ((now % DAY) as f64 / DAY as f64) < 0.75 && dice(self.seed, 5, k) < self.supply * 0.35 / (480.0 * 0.46) { self.new_soul(); }
        let hour = (now % DAY) / (DAY / 24);
        if now % (DAY / 24) == 0 && (hour == 5 || hour == 15) { for _ in 0..(self.supply * 0.65 / 2.0 + dice(self.seed, 6, k)) as u32 { self.orders += 1; } }
        if self.orders > 0 { self.orders -= 1; self.new_soul(); }
        // ---- the cart with what is nobody's: forty kilograms at a time
        if now % (DAY / 24) == 0 { let c = self.g.st("cart"); let _ = c; for _ in 0..2 { if self.free("tip", 1) { let id = self.f.add(Where::Floor, None, Cargo::Load { kg: 40 }); let t = self.g.tr("tip"); self.f.put(id, t); } } }
        if dice(self.seed, 7, k) < self.cart / 480.0 && self.free("c-h", 1) && self.f.toks.iter().filter(|t| matches!(t.c, Cargo::Body { .. })).count() < 2 * self.keep_b { let id = self.f.add(Where::Floor, None, Cargo::Body { fate: None, begun: false, since: now }); let t = self.g.tr("c-h"); self.f.put(id, t); self.note("bodies in", 1.0); }
        if now % (DAY / 4) == 0 { self.wip.push(self.line()); }
        // ---- whoever has been begun goes to the next that is free for them; and if there are more than are to hang there, the next is called
        let mut coming: HashMap<St, u8> = HashMap::new();
        for t in self.f.toks.iter().filter(|t| !matches!(t.c, Cargo::Frame)) { if let (Some(s), Where::On(_)) = (t.to, t.at) { *coming.entry(s).or_default() += 1; } }
        let line = self.line();
        let mut calls: Vec<(Tok, St)> = vec![];
        let of = |c: &Cargo| match c { Cargo::Soul { fate: Some(f), begun, since, .. } => Some((*f, *begun, *since, true)), Cargo::Body { fate: Some(f), begun, since } => Some((*f, *begun, *since, false)), _ => None };
        for t in &self.f.toks {
            let Some((f, true, _, soul)) = of(&t.c) else { continue };
            if t.to.is_none() && matches!(t.at, Where::On(_)) { if let Some(s) = self.first(f, &coming, t.id, soul) { *coming.entry(s).or_default() += 1; calls.push((t.id, s)); } }
        }
        for soul in [true, false] {
            let v: Vec<(Ms, Tok, Fate, bool)> = self.f.toks.iter().filter_map(|t| { let (f, b, since, s) = of(&t.c)?; (s == soul).then_some((since, t.id, f, b || t.to.is_some() || !matches!(t.at, Where::On(_)))) }).collect();
            let waiting = self.f.toks.iter().filter(|t| of(&t.c).is_some_and(|o| o.3 == soul && !o.1)).count();
            if waiting <= if soul { self.keep } else { self.keep_b } { continue; }
            // (whoever has been there longest, of those for whom there is room: nobody holds up anybody else)
            let mut w: Vec<_> = v.into_iter().filter(|x| !x.3).collect();
            w.sort_unstable();
            if let Some((id, s)) = w.into_iter().find_map(|(_, id, f, _)| Some((id, self.first(f, &coming, id, soul)?))) { *coming.entry(s).or_default() += 1; calls.push((id, s)); match &mut self.f.tok_mut(id).c { Cargo::Soul { begun, .. } | Cargo::Body { begun, .. } => *begun = true, _ => {} } }
        }
        let _ = line;
        let (hang, down) = (self.g.st("hang"), self.g.tr("7-d"));
        for (id, s) in calls { let t = self.f.tok_mut(id); t.to = Some(s); if s == hang { t.by = down; } }
        // ---- stuck: somebody comes with an iron bar
        for s in 0..self.f.posts.len() { if self.f.posts[s].halt { self.f.posts[s].not_before += 1; if self.f.posts[s].not_before % 24 == 0 { self.f.posts[s].halt = false; self.f.posts[s].not_before = 0; self.note("freed", 1.0); } } }
        let _ = day;
    }
    fn frames_there(&self) -> usize { self.f.toks.iter().filter(|t| match t.c { Cargo::Frame => true, Cargo::Soul { .. } | Cargo::Body { .. } => match t.at { Where::On(l) => self.g.tracks[l as usize].circuit == 0 && !matches!(self.g.tracks[l as usize].id, "s-w" | "w-h"), Where::In(s) => !matches!(self.g.posts[s as usize], "intake" | "strip" | "wash" | "cart" | "store") && !(self.g.posts[s as usize] == "hang" && self.f.posts[s as usize].run.as_ref().is_some_and(|r| r.toks.len() > 1)), _ => false }, _ => false }).count() }
    fn line(&self) -> usize { self.f.toks.iter().filter(|t| matches!(t.c, Cargo::Soul { fate: Some(_), .. })).count() }
    fn first(&self, f: Fate, coming: &HashMap<St, u8>, id: Tok, soul: bool) -> Option<St> {
        let l: &[&str] = if id % 2 == 0 { &["limber1", "limber2"] } else { &["limber2", "limber1"] };
        let v: &[&str] = match (f, soul) { (Fate::Whole, _) => &["hang"], (Fate::Pick, _) => l, (Fate::Head, _) => &["header"], (Fate::Cube, true) => if id % 3 == 0 { &["drain"] } else { &["cuber"] }, (Fate::Cube, false) => &["cuber"], (Fate::Plate, _) => &["platen"], (Fate::Break, _) => &["shredder"] };
        // (of the places at a door one is kept for whoever has somebody in them)
        v.iter().map(|s| self.g.st(s)).find(|s| coming.get(s).copied().unwrap_or(0) < if soul { 2 } else { 1 })
    }

    fn idle(&mut self, s: St) {
        let name = self.g.posts[s as usize];
        let door = self.f.at_door(&self.g, s);
        let by = |w: &Works, t: &str| { let t = w.g.tr(t); door.iter().find(|d| d.0 == t).map(|d| d.1) };
        let any = door.first().map(|d| d.1);
        match name {
            "strip" => if let Some(id) = any { if self.free("s-w", 1) && self.free("goods", 1) && self.free("rags", 1) { self.begin(s, vec![id], 35.0, 55.0, 2, &[("s-w", 1), ("goods", 1), ("rags", 1)]); } }
            "wash" => if let Some(id) = any { if self.free("w-h", 1) { self.begin(s, vec![id], 18.0, 26.0, 0, &[("w-h", 1)]); } }
            // (somebody, and a frame to hang them in)
            "hang" => { if let Some(a) = by(self, "7-d") { if self.free("h-up", 1) && self.free("7-h", 1) { self.begin(s, vec![a], 16.0, 22.0, 0, &[("h-up", 1), ("7-h", 1)]); return; } }
                let who = by(self, "w-h").or(by(self, "c-h"));
                if let (Some(a), Some(b)) = (who, by(self, "7-h")) { if self.free("h-s", 1) { let soul = matches!(self.f.tok(a).c, Cargo::Soul { .. }); let (x, y) = if soul { (22.0, 32.0) } else { (12.0, 16.0) }; self.begin(s, vec![a, b], x, y, 1, &[("h-s", 1)]); } } }
            "sorter" => if let Some(id) = any { if self.free("s-0", 1) { let new = matches!(self.f.tok(id).c, Cargo::Soul { fate: None, .. }); if new { self.begin(s, vec![id], 40.0, 65.0, 1, &[("s-0", 1)]) } else { self.begin(s, vec![id], 12.0, 16.0, 0, &[("s-0", 1)]) } } }
            "limber1" | "limber2" => { let (h, t) = if name == "limber1" { ("l1-o", "l1-t") } else { ("l2-o", "l2-t") }; if let Some(id) = any { if self.free(h, 1) && self.free(t, 4) { self.begin(s, vec![id], 55.0, 90.0, 4, &[(h, 1), (t, 4)]); } } }
            "header" => if let Some(id) = any { if matches!(self.f.tok(id).c, Cargo::Body { .. }) { if self.free("h-d", 1) && self.free("h-o", 1) { self.begin(s, vec![id], 6.0, 8.0, 0, &[("h-d", 1), ("h-o", 1)]); } return; } if self.free("h-o", 1) && self.free("h-d", 1) && self.free("h-r", 1) { self.begin(s, vec![id], 32.0, 52.0, 2, &[("h-o", 1), ("h-d", 1), ("h-r", 1)]); } }
            "drain" => if let Some(id) = any { let soul = matches!(self.f.tok(id).c, Cargo::Soul { .. }); let good = matches!(self.f.tok(id).c, Cargo::Trunk { good: true, .. }); let to = if soul { "d-o" } else if good { "d-t" } else { "d-u" }; if self.free(to, 1) { self.begin(s, vec![id], 26.0, 38.0, 1, &[(to, 1)]); } }
            "unwind" => if let Some(id) = any { if self.free("u-h", 1) { self.begin(s, vec![id], 30.0, 46.0, 1, &[("u-h", 1)]); } }
            "tester" => if let Some(id) = any { let good = match self.f.tok(id).c { Cargo::Part { .. } => dice(self.seed, 31, id as u64) < 0.62, Cargo::Trunk { good, .. } => good, _ => false }; let to = if good { "t-p" } else { "t-h" }; if self.free(to, 1) { self.begin(s, vec![id], 10.0, 14.0, 0, &[(to, 1)]); } }
            "reader" => if let Some(id) = any { if self.free("r-q", 1) && self.free("r-v", 1) { let new = matches!(self.f.tok(id).c, Cargo::Head { looked: 0, .. }); let (a, b) = if new { (32.0, 55.0) } else { (11.0, 15.0) }; let to = if new && dice(self.seed, 41, id as u64) < 0.2 { "r-q" } else { "r-v" }; self.begin(s, vec![id], a, b, 1, &[(to, 1)]); } }
            "quiet" => if let Some(id) = any { if self.free("q-v", 1) { self.begin(s, vec![id], 14.0, 40.0, 1, &[("q-v", 1)]); } }
            "vault" => {
                if let Some(id) = any { self.begin(s, vec![id], 14.0, 18.0, 0, &[]); return; }
                // ---- nobody to be put away: whoever has not been looked at for longest is had out
                let now = self.f.now;
                let (n, old) = self.kept(s).fold((0, None::<(Ms, Tok)>), |(n, m), t| { let Cargo::Head { looked, .. } = t.c else { return (n, m) }; (n + 1, Some(m.map_or((looked, t.id), |m| m.min((looked, t.id))))) });
                let Some((when, id)) = old else { return };
                                let [og, oc, ob, os] = self.orders_a_day; let all = og + oc + ob + os; let to = if n > 5 && now % 30_000 == 0 && dice(self.seed, 43, now) < all / 80.0 { let y = dice(self.seed, 44, now) * all; if y < og { "v-g" } else if y < og + oc { "v-c" } else if y < og + oc + ob { "v-b" } else { "v-up" } } else if n > 180 { "v-x" } else if now > when + 2_400_000 && now >= self.look_next { "v-r" } else { return };
                if self.free(to, 1) { if to == "v-r" { self.look_next = now + 80_000; } let want = match to { "v-g" => 1, "v-c" => 2, "v-b" => 3, "v-up" => 4, "v-x" => 5, _ => 0 }; if let Cargo::Head { want: w, .. } = &mut self.f.tok_mut(id).c { *w = want; } self.begin(s, vec![id], 14.0, 18.0, 0, &[(to, 1)]); }
            }
            "graft" => if let Some(id) = any { if self.free("g-up", 1) { self.begin(s, vec![id], 60.0, 100.0, 3, &[("g-up", 1)]); } }
            "clone" => if let Some(id) = any { if self.free("c-v", 2) { self.begin(s, vec![id], 150.0, 220.0, 6, &[("c-v", 2)]); } }
            "rebuild" => if let Some(id) = by(self, "v-b") { let v: Vec<Tok> = self.kept(self.g.st("pegs")).take(5).map(|t| t.id).collect(); if v.len() == 5 && self.free("b-up", 1) { let mut all = vec![id]; all.extend(v); self.begin(s, all, 100.0, 150.0, 5, &[("b-up", 1)]); } }
            "pegs" => { if let Some(id) = any { self.begin(s, vec![id], 8.0, 10.0, 0, &[]); return; }
                let v: Vec<Tok> = self.kept(s).map(|t| t.id).collect();
                let (now, n) = (self.f.now, v.len());
                if n > 30 && now % 300_000 == 0 && self.free("p-up", 1) { let id = v[(dice(self.seed, 51, now) * n as f64) as usize]; self.begin(s, vec![id], 8.0, 10.0, 0, &[("p-up", 1)]); }
                else if n > 84 && self.free("p-h", 1) { self.begin(s, vec![v[0]], 8.0, 10.0, 0, &[("p-h", 1)]); } }
            "hopper" => if let Some(id) = any { let to = match self.f.tok(id).c { Cargo::Load { .. } => if id % 2 == 0 { "o-j" } else { "o-x" }, Cargo::Trunk { .. } => "o-j", _ => if id % 3 == 0 { "o-c" } else if id % 3 == 1 { "o-x" } else { "o-j" } }; if self.free(to, 1) { self.begin(s, vec![id], 4.0, 6.0, 0, &[(to, 1)]); } }
            "cuber" => { if let Some(id) = by(self, "40-c") { if self.free("c-o", 1) && self.free("c-k", 1) { self.begin(s, vec![id], 38.0, 60.0, 1, &[("c-o", 1), ("c-k", 1)]); } }
                else if let Some(id) = by(self, "v-x") { if self.free("c-k", 1) { self.begin(s, vec![id], 38.0, 60.0, 1, &[("c-k", 1)]); } }
                // (arms and legs that are nobody's, when there are five of them)
                else { let t = self.g.tr("o-c"); if self.f.lanes[t as usize].q.len() >= 5 && by(self, "o-c").is_some() && self.free("c-k", 1) { let v: Vec<Tok> = self.f.lanes[t as usize].q.iter().take(5).map(|q| q.0).collect(); self.begin(s, v, 38.0, 60.0, 0, &[("c-k", 1)]); } } }
            "platen" => if let Some(id) = any { if self.free("p-o", 1) && self.free("p-k", 1) { self.begin(s, vec![id], 32.0, 44.0, 1, &[("p-o", 1), ("p-k", 1)]); } }
            "jaws" => if let Some(id) = any { if self.free("j-m", 1) { self.begin(s, vec![id], 22.0, 32.0, 0, &[("j-m", 1)]); } }
            "shredder" => { if let Some(id) = by(self, "40-x") { if self.free("x-o", 1) && self.free("x-m", 1) { self.begin(s, vec![id], 30.0, 44.0, 1, &[("x-o", 1), ("x-m", 1)]); } } else if let Some(id) = by(self, "o-x") { if self.free("x-m", 1) { self.begin(s, vec![id], 26.0, 40.0, 0, &[("x-m", 1)]); } } }
            "magnet" => if let Some(id) = any { if self.free("m-f", 1) { self.begin(s, vec![id], 18.0, 26.0, 0, &[("m-f", 1)]); } }
            "furnace" => { if let Some(id) = by(self, "k-f") { if self.free("f-l", 1) { self.begin(s, vec![id], 40.0, 55.0, 1, &[]); return; } } let t = self.g.tr("m-f"); if self.f.lanes[t as usize].q.len() >= 6 && by(self, "m-f").is_some() && self.free("f-l", 1) { let mut v: Vec<Tok> = self.f.lanes[t as usize].q.iter().take(6).map(|q| q.0).collect(); v.extend(by(self, "b-f")); self.begin(s, v, 70.0, 95.0, 1, &[("f-l", 1)]); } }
            "ladle" => if let Some(id) = any { if self.free("l-up", 4) && self.free("l-f", 1) { self.begin(s, vec![id], 50.0, 66.0, 5, &[("l-up", 4), ("l-f", 1)]); } }
            "forge" => if let Some(id) = any { self.begin(s, vec![id], 36.0, 50.0, 0, &[]); }
            "baler" => if let Some(id) = any { let t = self.g.tr("rags"); if self.f.lanes[t as usize].q.len() >= 4 && self.free("b-f", 1) { let _ = id; let v: Vec<Tok> = self.f.lanes[t as usize].q.iter().take(4).map(|q| q.0).collect(); self.begin(s, v, 24.0, 30.0, 0, &[("b-f", 1)]); } }
            "stacks" => { if let Some(id) = any { self.begin(s, vec![id], 14.0, 20.0, 0, &[]); return; }
                let v: Vec<Tok> = self.kept(s).map(|t| t.id).collect();
                let now = self.f.now;
                let nameless = self.kept(s).find(|t| matches!(t.c, Cargo::Block { soul: false, .. })).map(|t| t.id);
                if v.len() > 40 && nameless.is_some() && self.free("k-f", 1) { self.begin(s, vec![nameless.unwrap()], 14.0, 20.0, 0, &[("k-f", 1)]); }
                else if v.len() > 58 && self.free("k-f", 1) { self.begin(s, vec![v[0]], 14.0, 20.0, 0, &[("k-f", 1)]); }
                else if v.len() > 2 && now % 600_000 == 0 { if dice(self.seed, 61, now) < 0.06 && self.free("k-up", 1) { self.begin(s, vec![v[1]], 14.0, 20.0, 0, &[("k-up", 1)]); } else { /* turned over, and put back */ self.begin(s, vec![v[0]], 14.0, 20.0, 0, &[]); } } }
            "store" => if let Some(id) = any { self.begin(s, vec![id], 9.0, 16.0, 0, &[]); }
            _ => {}
        }
    }
    fn deed(&mut self, s: St, n: u8) {
        let name = self.g.posts[s as usize];
        self.log = mix(self.log ^ mix((s as u64) << 8 | n as u64) ^ self.f.now);
        let who = self.f.posts[s as usize].run.as_ref().unwrap().toks[0];
        match (name, n) {
            ("limber1" | "limber2", _) => { let id = self.f.add(Where::Floor, None, Cargo::Part { good: true }); let t = self.g.tr(if name == "limber1" { "l1-t" } else { "l2-t" }); self.f.emit(id, t); }
            ("strip", 0) => { let id = self.f.add(Where::Floor, None, Cargo::Goods); let t = self.g.tr("goods"); self.f.emit(id, t); }
            ("strip", 1) => { let id = self.f.add(Where::Floor, None, Cargo::Goods); let t = self.g.tr("rags"); self.f.emit(id, t); }
            ("header", 1) => { let f = if let Cargo::Soul { fate: Some(f), .. } = self.f.tok(who).c { f } else { Fate::Head }; let id = self.f.add(Where::Floor, None, Cargo::Trunk { good: f == Fate::Pick, stage: 0 }); let t = self.g.tr("h-d"); self.f.emit(id, t); }
            ("ladle", _) => { let id = self.f.add(Where::Floor, None, Cargo::Ingot); let t = self.g.tr(if n == 4 { "l-f" } else { "l-up" }); self.f.emit(id, t); self.note("ingots", 1.0); }
            _ => {}
        }
    }
    fn over(&mut self, s: St) {
        let name = self.g.posts[s as usize];
        self.log = mix(self.log ^ mix((s as u64) << 16) ^ self.f.now);
        let run = self.f.posts[s as usize].run.take().unwrap();
        let id = run.toks[0];
        let now = self.f.now;
        let go = |w: &mut Works, id: Tok, t: &str, to: Option<St>| { w.f.tok_mut(id).to = to; let t = w.g.tr(t); w.f.emit(id, t); };
        match name {
            "intake" => go(self, id, "in", None),
            "strip" => go(self, id, "s-w", None),
            "wash" => go(self, id, "w-h", None),
            "hang" => if run.toks.len() > 1 { self.f.gone(run.toks[1]); go(self, id, "h-s", None) } else { if let Cargo::Soul { since, .. } = self.f.tok(id).c { self.cycle.push((now - since) as f64 / 2.4e6); } *self.souls_out.entry("taken down, whole".into()).or_default() += 1; go(self, id, "h-up", None); let h = self.g.st("hang"); let up = self.g.tr("7-h"); let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = up; self.f.emit(fr, up); }
            "sorter" => {
                let fate = self.sort(id as u64);
                let fb = self.sort_body(id as u64); match &mut self.f.tok_mut(id).c { Cargo::Soul { fate: f, rounds, .. } => { *rounds += 1; if f.is_none() { *f = Some(fate); } } Cargo::Body { fate: f, .. } => if f.is_none() { *f = Some(fb); }, _ => {} }
                go(self, id, "s-0", None);
            }
            "limber1" => { let h = self.g.st("header"); go(self, id, "l1-o", Some(h)) }
            "limber2" => { let h = self.g.st("header"); go(self, id, "l2-o", Some(h)) }
            "header" if matches!(self.f.tok(id).c, Cargo::Body { .. }) => { self.f.tok_mut(id).c = Cargo::Trunk { good: dice(self.seed, 32, id as u64) < 0.25, stage: 0 }; go(self, id, "h-d", None); let h = self.g.st("hang"); let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = self.g.tr("7-h"); let t = self.g.tr("h-o"); self.f.emit(fr, t); }
            "header" => {
                if let Cargo::Soul { since, .. } = self.f.tok(id).c { self.cycle.push((now - since) as f64 / 2.4e6); }
                self.f.tok_mut(id).c = Cargo::Head { looked: 0, in_since: now, want: 0 };
                go(self, id, "h-r", None);
                let h = self.g.st("hang");
                let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = self.g.tr("7-h"); let t = self.g.tr("h-o"); self.f.emit(fr, t);
                *self.souls_out.entry("head".into()).or_default() += 1;
            }
            "drain" => { match self.f.tok(id).c.clone() { Cargo::Soul { .. } => { let c = self.g.st("cuber"); go(self, id, "d-o", Some(c)) } Cargo::Trunk { good, .. } => go(self, id, if good { "d-t" } else { "d-u" }, None), _ => unreachable!() } }
            "unwind" => go(self, id, "u-h", None),
            "tester" => { let t = if self.g.tracks.iter().enumerate().any(|(i, t)| t.id == "t-p" && self.f.lanes[i].owed > 0) { "t-p" } else { "t-h" }; go(self, id, t, None) }
            "reader" => { let q = self.f.lanes[self.g.tr("r-q") as usize].owed > 0; if let Cargo::Head { looked, .. } = &mut self.f.tok_mut(id).c { *looked = now; } self.note("heads looked at", 1.0); go(self, id, if q { "r-q" } else { "r-v" }, None) }
            "quiet" => go(self, id, "q-v", None),
            "vault" => { let want = if let Cargo::Head { want, .. } = self.f.tok(id).c { want } else { 0 }; let t = ["v-r", "v-g", "v-c", "v-b", "v-up", "v-x"].iter().find(|t| { let t = self.g.tr(t); self.f.lanes[t as usize].owed > 0 }).copied(); let _ = want;
                match t { Some(t) => go(self, id, t, None), None => { let k = self.shelf(s); if let Cargo::Head { want, .. } = &mut self.f.tok_mut(id).c { *want = 0; } self.f.tok_mut(id).at = Where::Kept(s, k); } } }
            "graft" => { *self.souls_out.entry("grafted".into()).or_default() += 1; go(self, id, "g-up", None) }
            "clone" => { let two = self.f.add(Where::Floor, None, Cargo::Head { looked: now, in_since: now, want: 0 }); go(self, id, "c-v", None); go(self, two, "c-v", None); *self.souls_out.entry("copied".into()).or_default() += 1; }
            "rebuild" => { for x in &run.toks[1..] { self.f.gone(*x); } *self.souls_out.entry("made up again".into()).or_default() += 1; go(self, id, "b-up", None) }
            "pegs" => { let t = ["p-up", "p-h", "p-b"].iter().find(|t| { let t = self.g.tr(t); self.f.lanes[t as usize].owed > 0 }).copied(); match t { Some(t) => go(self, id, t, None), None => { let k = self.shelf(s); self.f.tok_mut(id).at = Where::Kept(s, k); } } }
            "hopper" => { let t = ["o-j", "o-x", "o-c"].iter().find(|t| { let t = self.g.tr(t); self.f.lanes[t as usize].owed > 0 }).copied().unwrap(); go(self, id, t, None) }
            "cuber" | "platen" => {
                let soul = matches!(self.f.tok(id).c, Cargo::Soul { .. } | Cargo::Head { .. });
                if let Cargo::Soul { since, .. } = self.f.tok(id).c { self.cycle.push((now - since) as f64 / 2.4e6); }
                let (t, e) = if name == "cuber" { ("c-k", "c-o") } else { ("p-k", "p-o") };
                if self.f.lanes[self.g.tr(e) as usize].owed > 0 { let h = self.g.st("hang"); let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = self.g.tr("7-h"); let e = self.g.tr(e); self.f.emit(fr, e); }
                for x in &run.toks[1..] { self.f.gone(*x); }
                self.f.tok_mut(id).c = Cargo::Block { soul, plate: name == "platen" };
                if soul { *self.souls_out.entry(if name == "cuber" { "cube" } else { "plate" }.into()).or_default() += 1; }
                go(self, id, t, None);
            }
            "shredder" => { if self.f.lanes[self.g.tr("x-o") as usize].owed > 0 { let h = self.g.st("hang"); let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = self.g.tr("7-h"); let e = self.g.tr("x-o"); self.f.emit(fr, e); if matches!(self.f.tok(id).c, Cargo::Soul { .. }) { *self.souls_out.entry("shredded".into()).or_default() += 1; } } self.f.tok_mut(id).c = Cargo::Load { kg: 40 }; go(self, id, "x-m", None) }
            "jaws" => { self.f.tok_mut(id).c = Cargo::Load { kg: 40 }; go(self, id, "j-m", None) }
            "magnet" => go(self, id, "m-f", None),
            "furnace" => { if self.f.lanes[self.g.tr("f-l") as usize].owed > 0 { for x in &run.toks { self.f.gone(*x); } let h = self.f.add(Where::Floor, None, Cargo::Heat); let t = self.g.tr("f-l"); self.f.emit(h, t); self.note("heats", 1.0); } else { let c = self.f.gone(id); if matches!(c, Cargo::Block { soul: true, .. }) { *self.souls_out.entry("melted".into()).or_default() += 1; } } }
            "ladle" | "forge" => { self.f.gone(id); }
            "baler" => { for x in &run.toks[1..] { self.f.gone(*x); } go(self, id, "b-f", None) }
            "stacks" => { let t = ["k-up", "k-f"].iter().find(|t| { let t = self.g.tr(t); self.f.lanes[t as usize].owed > 0 }).copied(); match t { Some(t) => go(self, id, t, None), None => { let k = self.shelf(s); self.f.tok_mut(id).at = Where::Kept(s, k); } } }
            "store" => { let c = self.f.gone(id); if matches!(c, Cargo::Soul { .. }) { *self.souls_out.entry("gone whole".into()).or_default() += 1; } if matches!(c, Cargo::Head { .. } | Cargo::Block { soul: true, .. }) { *self.souls_out.entry("sold".into()).or_default() += 1; } }
            _ => unreachable!("{name}"),
        }
    }
    /// Whoever comes round and has been round is had through the sorting machine once more.
    fn again(&mut self) {
        let (r6, s) = (self.g.tr("r6"), self.g.st("sorter"));
        let h = self.g.st("hang");
        let up = self.g.tr("7-h");
        let q: Vec<Tok> = self.f.lanes[r6 as usize].q.iter().take(3).map(|q| q.0).collect();
        let waiting = self.f.toks.iter().filter(|t| t.to == Some(s)).count();
        let frames = self.f.toks.iter().filter(|t| t.to == Some(h) && matches!(t.c, Cargo::Frame)).count();
        let (mut n, mut m) = (waiting, frames);
        for id in q { let t = self.f.tok_mut(id); if t.to.is_some() { continue; } match t.c { Cargo::Soul { begun: false, .. } if n < 2 => { t.to = Some(s); n += 1; } Cargo::Frame if m < 4 => { (t.to, t.by) = (Some(h), up); m += 1; } _ => {} } }
    }
    fn run(&mut self, until: Ms) {
        while let Some(h) = self.f.next(&self.g, until) {
            match h { Hap::Beat => { self.beat(); self.again(); } Hap::Idle(s) => self.idle(s), Hap::Deed(s, n) => self.deed(s, n), Hap::Over(s) => self.over(s), Hap::Jammed(_) => self.note("stuck", 1.0), Hap::Past(id, _) => { if !matches!(self.f.tok(id).c, Cargo::Frame) { self.note("past a switch", 1.0) } } Hap::Door(..) => {} }
        }
    }
}
impl Works {
    fn dump(&self) {
        let c = |c: &Cargo| match c { Cargo::Soul { fate, begun, .. } => format!("soul:{fate:?}{}", if *begun { "!" } else { "" }), Cargo::Body { fate, begun, .. } => format!("body:{fate:?}{}", if *begun { "!" } else { "" }), Cargo::Frame => "frame".into(), Cargo::Head { want, .. } => format!("head{want}"), Cargo::Trunk { good, .. } => format!("trunk:{good}"), Cargo::Part { .. } => "part".into(), Cargo::Load { .. } => "load".into(), x => format!("{x:?}") };
        println!("-- at {:.2} days", self.f.now as f64 / 2.4e6);
        for (i, l) in self.f.lanes.iter().enumerate() { if l.q.is_empty() && l.owed == 0 { continue; } let t = &self.g.tracks[i];
            println!("  {:7} owed {} of {:2}: {}", t.id, l.owed, t.cap, l.q.iter().map(|q| { let k = self.f.tok(q.0); format!("{}@{:.1}{}{}", c(&k.c), q.1 as f64 / 1e6, if q.1 == t.um { "|" } else { "" }, k.to.map_or(String::new(), |s| format!(">{}", self.g.posts[s as usize]))) }).collect::<Vec<_>>().join("  ")); }
        for (i, p) in self.f.posts.iter().enumerate() { if let Some(r) = &p.run { println!("  [{}] {:.0}/{:.0} s{}{} {:?}", self.g.posts[i], r.t as f64 / 1e3, r.long as f64 / 1e3, if p.halt { " HALT" } else { "" }, if r.over { " over" } else { "" }, r.toks.iter().map(|t| c(&self.f.tok(*t).c)).collect::<Vec<_>>()); } }
    }
}
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }

/// Everybody who came, and everybody who was there, is there still or is written down as gone.
fn souls(w: &Works) -> i64 {
    let there = w.f.toks.iter().filter(|t| matches!(t.c, Cargo::Soul { .. } | Cargo::Head { .. } | Cargo::Block { soul: true, .. })).count() as i64;
    let o = |k: &str| w.souls_out.get(k).copied().unwrap_or(0) as i64;
    there + o("sold") + o("melted") + o("shredded") + o("gone whole") - o("copied") - w.stats.get("souls in").copied().unwrap_or(0.0) as i64
}
fn stress() {
    let (mut worst, mut slow, mut n) = (99, 0.0f64, 0);
    for seed in 1..=40u64 { for (kuro, keep, line, heads, cubes, supply, cart, orders) in [(false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]), (true, 9, 13, 11, 7, 1.4, 22.0, [0.3, 0.05, 0.2, 0.3])] {
        let mut w = Works::new(seed, kuro, keep, line, heads, cubes, supply, cart, orders);
        let all = souls(&w);
        let mut t = 0;
        for round in 0..12u64 {
            // ---- somebody is at the levers for a day and a half
            for k in 0..36u64 {
                let x = |i: u64| dice(seed ^ 0x5AB, round * 100 + k, i);
                let (a, b) = ((x(0) * w.g.tracks.len() as f64) as usize, (x(1) * w.g.posts.len() as f64) as usize);
                if x(2) < 0.5 { w.f.lanes[a].halt = !w.f.lanes[a].halt; }
                if x(3) < 0.5 { w.f.posts[b].halt = !w.f.posts[b].halt; }
                if x(4) < 0.12 { w.f.power ^= 1 << (x(5) * 7.0) as u8; }
                t += (x(6) * 300_000.0) as Ms; w.run(t);
                w.f.sound(&w.g).unwrap_or_else(|e| panic!("seed {seed}, {round}/{k}: {e}"));
                assert!(souls(&w) == all, "seed {seed}, {round}/{k}: {} of {all}", souls(&w));
                assert!(w.frames_there() as u32 == w.frames, "seed {seed}: {} frames of {}", w.frames_there(), w.frames);
            }
            // ---- and everything is put right again. A day later it goes as before
            w.f.lanes.iter_mut().for_each(|l| l.halt = false); w.f.posts.iter_mut().for_each(|p| p.halt = false); w.f.power = 255;
            t += 2_400_000; w.run(t);
            let from = w.f.now; let k = w.begun_at.len();
            t += 1_200_000; w.run(t);
            let v: std::collections::BTreeSet<St> = w.begun_at[k..].iter().filter(|b| b.0 >= from).map(|b| b.1).collect();
            if v.len() < 14 { println!("seed {seed} {kuro} round {round}: only {} stations in twenty minutes, {} on the line, {} at the gate", v.len(), w.line(), w.orders); if std::env::var("SHOW").is_ok() { w.dump(); return; } }
            worst = worst.min(v.len()); slow += v.len() as f64; n += 1;
        }
    } }
    println!("{n} times put right: a day later {worst} stations at the least and {:.1} on the average begin something within twenty minutes", slow / n as f64);
}
fn morning() {
    for (seed, kuro, keep, line, heads, cubes, supply, cart, orders) in [(5u64, false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]), (6, true, 9, 13, 11, 7, 5.0, 22.0, [0.8, 0.3, 0.6, 0.8])] {
        let mut w = Works::new(seed, kuro, keep, line, heads, cubes, supply, cart, orders);
        let from = 9 * 100_000; // (nine in the morning of the first day)
        w.run(from); let a = w.begun_at.len(); w.run(from + 900_000);
        let mut m: BTreeMap<&str, Vec<u64>> = BTreeMap::new();
        for b in &w.begun_at[a..] { m.entry(w.g.posts[b.1 as usize]).or_default().push((b.0 - from) / 1000); }
        println!("{} stations begin {} jobs in a quarter of an hour", m.len(), w.begun_at.len() - a);
        for (k, v) in m { println!("  {k:9} {:?}", v); }
        // ---- how many of whom are where, once a minute for an hour: who hangs over the shaft
        let mut hang = vec![]; for i in 0..60u64 { w.run(from + 900_000 + i * 60_000); hang.push(w.f.lanes.iter().enumerate().filter(|(i, _)| w.g.tracks[*i].circuit == 0).flat_map(|(_, l)| &l.q).filter(|q| !matches!(w.f.tok(q.0).c, Cargo::Frame)).count()); }
        println!("  hanging on the rails, once a minute: {hang:?}");
    }
}
fn main() {
    if std::env::var("MORNING").is_ok() { return morning(); }
    if std::env::var("STRESS").is_ok() { return stress(); }
    if std::env::var("DUMP").is_ok() { let mut w = Works::new(5, false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]); for d in std::env::var("DUMP").unwrap().split(',') { let d: f64 = d.parse().unwrap(); w.run((d * 2.4e6) as Ms); w.dump(); } return; }
    const DAY: Ms = 2_400_000;
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(30);
    for (name, kuro, keep, line, heads, cubes, supply, cart, orders) in [("METRO capital, player there", false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]), ("METRO town, nobody there", false, 10, 14, 11, 5, 1.4, 22.0, [0.3, 0.05, 0.2, 0.3]), ("KURO town, player there", true, 9, 13, 11, 7, 5.0, 22.0, [0.8, 0.3, 0.6, 0.8])] {
        let cart = std::env::var("CART").ok().and_then(|d| d.parse().ok()).unwrap_or(cart);
        let t0 = std::time::Instant::now();
        let mut w = Works::new(5, kuro, keep, line, heads, cubes, supply, cart, orders);
        w.run(600_000);
        let first: std::collections::BTreeSet<St> = w.begun_at.iter().map(|b| b.1).collect();
        let n10 = w.begun_at.len();
        for d in 0..days * 4 { w.run(600_000 + d * DAY / 4); w.f.sound(&w.g).unwrap_or_else(|e| panic!("day {}: {e}", d / 4)); let n = w.frames_there(); assert!(n as u32 == w.frames, "day {}: {n} frames of {}", d / 4, w.frames); }
        w.run(days * DAY);
        let took = t0.elapsed();
        println!("\n==== {name}: {days} days in {:.0} ms ({} jobs)", took.as_secs_f64() * 1000.0, w.begun_at.len());
        println!("first ten minutes: {n10} jobs at {} stations", first.len());
        // in any ten minutes: how many stations have begun something
        let (mut lo, mut sum, mut k) = (99, 0, 0);
        for i in 0..(days * DAY / 600_000) { let (a, b) = (i * 600_000, (i + 1) * 600_000); let v: std::collections::BTreeSet<St> = w.begun_at.iter().filter(|x| x.0 >= a && x.0 < b).map(|x| x.1).collect(); lo = lo.min(v.len()); sum += v.len(); k += 1; }
        println!("in any ten minutes {lo} stations at the least, {:.1} on the average, have begun something", sum as f64 / k as f64);
        let mut b: Vec<(f64, &str, u32)> = w.busy.iter().map(|(s, v)| (v.0 as f64 * 100.0 / (days * DAY) as f64, w.g.posts[*s as usize], v.1)).collect();
        b.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("busy, per cent of the time (jobs a day): {}", b.iter().map(|x| format!("{} {:.0} ({:.1})", x.1, x.0, x.2 as f64 / days as f64)).collect::<Vec<_>>().join(", "));
        println!("at work at any moment: {:.1} stations", b.iter().map(|x| x.0).sum::<f64>() / 100.0);
        println!("on the line, four times a day: {:?}", w.wip.iter().step_by(4).collect::<Vec<_>>());
        let mut c = w.cycle.clone(); c.sort_by(f64::total_cmp); if c.len() > 9 { println!("days on the line: one in ten under {:.1}, half under {:.1}, one in ten over {:.1}", c[c.len() / 10], c[c.len() / 2], c[c.len() * 9 / 10]); }
        println!("from the Intake to the end of the line: {:.1} days on the average, {:.1} at the most ({})", mean(&w.cycle), w.cycle.iter().fold(0.0, |a: f64, b| a.max(*b)), w.cycle.len());
        println!("{:?}\n{:?}", w.stats, w.souls_out);
        println!("vault {}, stacks {}, pegs {}, tokens {}", w.kept(w.g.st("vault")).count(), w.kept(w.g.st("stacks")).count(), w.kept(w.g.st("pegs")).count(), w.f.toks.len());
        for (what, tr, st, from, long) in [("the head cutter stands still for a day", "", "header", 3 * DAY, DAY), ("the ring stands still for two hours", "r1", "", 3 * DAY, DAY / 12), ("nobody works the foundry's magnet for two days", "", "magnet", 3 * DAY, 2 * DAY)] {
            let mut x = Works::new(5, kuro, keep, line, heads, cubes, supply, cart, orders);
            x.run(from);
            if !tr.is_empty() { let t = x.g.tr(tr); x.f.lanes[t as usize].halt = true; }
            let mut t = from; let mut most = 0;
            while t < from + long { t += 60_000; if !st.is_empty() { let s = x.g.st(st); x.f.posts[s as usize].halt = true; x.f.posts[s as usize].not_before = 1; } x.run(t); most = most.max(x.line()); }
            if !tr.is_empty() { let t = x.g.tr(tr); x.f.lanes[t as usize].halt = false; }
            if !st.is_empty() { let s = x.g.st(st); x.f.posts[s as usize].halt = false; x.f.posts[s as usize].not_before = 0; }
            let mut back = 0; while back < 40 { back += 1; x.run(t + back * DAY / 4); if x.line() <= keep + 2 && x.orders == 0 { break; } }
            x.f.sound(&x.g).unwrap();
            println!("  {what}: {most} on the line at the most, {} still waiting at the gate; as before {:.1} days later", x.orders, back as f64 / 4.0);
        }
        // ---- the same days, once in steps of a twentieth of a second, and once in lumps
        let mut fine = Works::new(5, kuro, keep, line, heads, cubes, supply, cart, orders);
        let mut coarse = Works::new(5, kuro, keep, line, heads, cubes, supply, cart, orders);
        let until = std::env::var("SAME").ok().and_then(|d| d.parse().ok()).unwrap_or(2) * DAY;
        let t1 = std::time::Instant::now(); let mut t = 0; while t < until { t += 50; fine.run(t); } println!("a step of 0.05 s costs {:.2} microseconds", t1.elapsed().as_secs_f64() * 1e6 / (until / 50) as f64);
        let mut t = 0; while t < until { t = (t + 200_003).min(until); coarse.run(t); }
        println!("{} days in steps of 0.05 s and of 200 s: the same deeds in the same order {}, everybody in the same place {}", until / DAY, fine.log == coarse.log, fine.f.toks == coarse.f.toks && fine.f.lanes == coarse.f.lanes);
    }
}
