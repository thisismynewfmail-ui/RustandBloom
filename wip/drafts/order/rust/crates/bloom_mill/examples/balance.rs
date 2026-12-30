//! A great works with nobody in it, by the clock: whether it holds, and what comes out in an hour.
//!
//! ```text
//! balance hours 2 1 60 8          house 2, seeds 1 to 60, eight hours each: nobody touches anything
//! balance hands 2 1 60 8          the same, and every ten minutes somebody stops one to three things, for one to fifteen minutes; not in the last hour
//! balance carried 2 1 20         for two hours somebody is carried off every minute, from wherever they are; and an hour and a half to come right again
//! balance holds 3 [name]          everything there is, one thing at a time, and some of them together, held for two hours; and four hours to come right again
//! balance walls 2 1               beat by beat what the rows and roads do, and what they wait for
//! balance orders 2 1 60 5         what becomes of all that is ordered: when it is cut for the first time, when it lies behind its door, and whether anybody waits for anything in vain
//! ```
//! It ends with an error if somebody has been left standing, if a frame or a table is missing, if anybody is in two places or has gone without a word.

use bloom_mill::dice::{mix, Dice};
use bloom_mill::flow::{Graph, Ms, St, Tok, Um, Where};
use bloom_mill::gears::Waits;
use bloom_mill::plan;
use bloom_mill::plan_great::{FRAMES, TABLES};
use bloom_mill::toy::{Toy, Trade};
use bloom_mill::works::{Letter, Rules, What};
use std::collections::{BTreeMap, HashMap};

const HOUR: Ms = 3_600_000;
const MINUTE: Ms = 60_000;

/// Something somebody can stop.
#[derive(Clone, Debug, PartialEq)]
enum Lever { Station(St), Way(String), Gang(usize), Pointsman, Brake }
fn pulls(t: &mut Toy, l: &Lever, down: bool) {
    let f = &mut t.w.flow;
    match l {
        Lever::Station(s) => { f.posts[*s as usize].halt = down; f.nudge(*s); }
        Lever::Way(w) => f.lanes[t.g.tr(w) as usize].halt = down,
        Lever::Gang(a) => f.gangs[*a].halt = down,
        Lever::Pointsman => f.posts[t.g.st("points") as usize].halt = down,
        Lever::Brake => f.brake = down,
    }
}
/// Every one of them, by what one would call it: one by one, and some of them together.
fn levers(g: &Graph) -> Vec<(String, Vec<Lever>)> {
    let q = g.gears.as_deref().expect("a great house");
    let s = |v: &[&str]| v.iter().map(|s| Lever::Station(g.st(s))).collect::<Vec<_>>();
    let a = |v: &[&str]| v.iter().filter_map(|s| q.gang(s)).map(Lever::Gang).collect::<Vec<_>>();
    let mut v: Vec<(String, Vec<Lever>)> = [
        ("the whole left wall", a(&["row1", "row2", "row3", "row4"])),
        ("all presses on the floor", s(&["press.w", "press.e", "cuber.a", "cuber.b", "mangle", "book"])),
        ("both that take their coats", s(&["strip.a", "strip.b"])),
        ("both Aunties", s(&["sorter.a", "sorter.b"])),
        ("the whole Edge", s(&["usher.a", "usher.b", "usher.c"])),
        ("all seven roads", a(&["road1", "road2", "road3", "road4", "road5", "road6", "road7"])),
        ("the proving floor", s(&["proof.a", "proof.b", "round", "graver.a", "graver.b"])),
        ("both scales", s(&["weigh.a", "weigh.b"])),
        ("the crop", s(&["hopper.a", "hopper.b", "jaws", "shredder"])),
        ("both fires", s(&["furnace.a", "furnace.b"])),
        ("the Pointsman", vec![Lever::Pointsman]),
        ("the skip", vec![Lever::Way("skip".into())]),
        ("the drop", vec![Lever::Way("drop".into())]),
        ("the river", q.rings[q.ring("river").expect("a river")].ways.iter().map(|t| Lever::Way(g.ways[*t as usize].id.clone())).collect()),
        ("everything at once, by the brake", vec![Lever::Brake]),
    ].into_iter().map(|(n, v)| (n.to_string(), v)).collect();
    for (i, x) in q.gangs.iter().enumerate() { v.push((x.id.to_string(), vec![Lever::Gang(i)])); }
    for (i, p) in g.posts.iter().enumerate() { if !p.make.is_empty() && !matches!(p.make, "control" | "tally" | "matron" | "tailor" | "tuner" | "points") { v.push((p.id.to_string(), vec![Lever::Station(i as St)])); } }
    v
}

/// What one has seen of a run.
#[derive(Default)]
struct Seen {
    ends: BTreeMap<String, f32>,
    /// mean and most of what [`Toy::glance`] says, minute by minute
    much: [[f32; 2]; 13],
    minutes: f32,
    /// who stood longest where, in seconds
    worst: (u64, String),
    left: Vec<(Tok, String, u64)>,
    /// for how many minutes whoever hung longest has hung
    hung: u64,
    late: BTreeMap<String, u32>,
    busy: BTreeMap<&'static str, f32>,
}
struct Run { t: Toy, began: Ms, places: HashMap<Tok, (Where, Um, u64)>, seen: Seen }
impl Run {
    fn new(house: u8, seed: u64) -> Run {
        let g = plan::graph(house, &|_| None);
        let rules = Rules { full: true, ..Rules::of(&g, house, true) };
        let t = Toy::on(g, house, seed, Trade::CAPITAL, rules);
        let began = t.w.flow.now;
        Run { t, began, places: HashMap::new(), seen: Seen::default() }
    }
    /// A minute more. (An error, if something is not where it should be.)
    fn minute(&mut self) -> Result<(), String> {
        let t = &mut self.t;
        t.run(t.w.flow.now + MINUTE);
        t.w.sound(&t.g)?;
        let (souls, grams) = (t.souls(), t.mass());
        if (souls, grams) != (0, 0) { return Err(format!("{souls} people and {grams} grams are not where the books have them")); }
        if (t.w.frames(), t.w.tables()) != (FRAMES, TABLES) { return Err(format!("{} frames and {} tables", t.w.frames(), t.w.tables())); }
        let now = t.w.flow.now;
        if now >= self.began + HOUR / 2 { for (o, x) in self.seen.much.iter_mut().zip(t.glance()) { *o = [o[0] + x as f32, o[1].max(x as f32)]; } self.seen.minutes += 1.0; }
        for (_, who, secs) in t.stands(&mut self.places, 300_000) { if secs > self.seen.worst.0 { self.seen.worst = (secs, who); } }
        let hung = t.w.flow.toks.iter().filter(|k| k.c.0.framed).map(|k| now.saturating_sub(k.c.0.since) / MINUTE).max().unwrap_or(0);
        self.seen.hung = self.seen.hung.max(hung);
        Ok(())
    }
    /// What is left of it, when it is over: who has not been a step further for twenty-five minutes.
    fn over(mut self) -> Seen {
        self.seen.left = self.t.stands(&mut self.places, 1_500_000);
        let hours = (self.t.w.flow.now - self.began) as f32 / HOUR as f32;
        for (k, n) in &self.t.ends { *self.seen.ends.entry(k.clone()).or_default() += *n as f32 / hours; }
        if let Some(q) = self.t.g.gears.as_deref() { for (i, m) in self.t.w.flow.gangs.iter().enumerate() { *self.seen.ends.entry(format!("strokes of {}", q.gangs[i].id)).or_default() += m.gone as f32 / hours; self.seen.late.insert(q.gangs[i].id.into(), m.late); } }
        for (s, ms) in &self.t.busy { *self.seen.busy.entry(self.t.g.posts[*s as usize].id).or_default() += *ms as f32 / HOUR as f32 / hours * 100.0; }
        self.seen
    }
}
fn hours(house: u8, seeds: std::ops::RangeInclusive<u64>, hours: u64, hands: bool) -> bool {
    let mut all = Seen::default();
    let (mut n, mut bad) = (0.0f32, 0);
    let g = plan::graph(house, &|_| None);
    let v = levers(&g);
    for seed in seeds {
        let mut r = Run::new(house, seed);
        let mut d = Dice::new(mix(seed ^ 0x57A));
        let mut held: Vec<(u64, Vec<Lever>)> = vec![];
        for m in 0..hours * 60 {
            held.retain(|(until, l)| { if m >= *until { for l in l { pulls(&mut r.t, l, false); } } m < *until });
            // (nobody touches anything in the last hour: by then it has to be itself again)
            if hands && m > 0 && m % 10 == 0 && m + 60 < hours * 60 { for _ in 0..1 + d.below(3) { let l = v[d.below(v.len())].1.clone(); for l in &l { pulls(&mut r.t, l, true); } held.push((m + 1 + d.below(if l == [Lever::Brake] { 5 } else { 15 }) as u64, l)); } }
            if let Err(e) = r.minute() { println!("seed {seed}, minute {m}: {e}"); r.t.dump(); bad += 1; break; }
        }
        let s = r.over();
        if !s.left.is_empty() { println!("seed {seed}: left standing: {:?}", &s.left[..s.left.len().min(6)]); bad += 1; }
        println!("seed {seed}: stood longest {} s {}; hung longest {} min", s.worst.0, s.worst.1, s.hung);
        for (k, x) in s.ends { *all.ends.entry(k).or_default() += x; }
        for (k, x) in s.late { *all.late.entry(k).or_default() += x; }
        for (k, x) in s.busy { *all.busy.entry(k).or_default() += x; }
        for (a, b) in all.much.iter_mut().zip(s.much) { *a = [a[0] + b[0], a[1].max(b[1])]; }
        all.minutes += s.minutes;
        n += 1.0;
    }
    println!("--- house {house}, an hour, over {n} runs of {hours} hours{}", if hands { ", with hands that stop things" } else { "" });
    for (k, x) in &all.ends { println!("  {k:46} {:7.1}", x / n); }
    println!("--- could not go on: {:?}", all.late);
    println!("--- what there is at any moment after the first half hour: mean, and most");
    for (w, m) in Toy::GLANCE.iter().zip(all.much) { println!("  {w:32} {:6.1} {:4}", m[0] / all.minutes.max(1.0), m[1]); }
    let mut b: Vec<_> = all.busy.into_iter().map(|(k, x)| ((x / n).round() as i32, k)).collect();
    b.sort_unstable_by(|a, b| b.cmp(a));
    println!("--- at work, of a hundred: {}", b.iter().map(|(x, k)| format!("{k} {x}")).collect::<Vec<_>>().join(" "));
    bad == 0
}
/// One thing at a time is held for two hours, and then there are four to come right again.
fn holds(house: u8, name: Option<&str>) -> bool {
    let g = plan::graph(house, &|_| None);
    let mut good = true;
    for (n, l) in levers(&g).into_iter().filter(|l| name.is_none_or(|n| l.0 == n)) {
        let mut r = Run::new(house, 77);
        let mut bad = None;
        let mut most = 0;
        for m in 0..8 * 60u64 {
            if m == 120 { for l in &l { pulls(&mut r.t, l, true); } }
            if m == 240 { for l in &l { pulls(&mut r.t, l, false); } }
            if let Err(e) = r.minute() { bad = Some(format!("minute {m}: {e}")); break; }
            most = most.max(r.t.w.hung());
        }
        let hang = r.t.w.hung();
        let s = r.over();
        println!("{n:34} most hang there {most:3}, at the end {hang:3}; hung longest {:4} min; made {:5.1} an hour; left standing {:?}{}", s.hung, s.ends.iter().filter(|e| e.0.starts_with("(made")).map(|e| e.1).sum::<f32>(), &s.left[..s.left.len().min(3)], bad.as_deref().map_or(String::new(), |b| format!(" ERROR {b}")));
        good &= bad.is_none() && s.left.is_empty();
    }
    good
}
/// Somebody is had out of it every minute, whoever it is and wherever they are: out of a frame, from a table, out of a machine, off the river. What they had is left empty, and nobody waits for them.
fn carried(house: u8, seeds: std::ops::RangeInclusive<u64>) -> bool {
    let mut good = true;
    for seed in seeds {
        let mut r = Run::new(house, seed);
        let mut d = Dice::new(mix(seed ^ 0xCA6));
        let mut bad = None;
        for m in 0..210u64 {
            if m > 5 && m < 120 {
                let v: Vec<Tok> = r.t.w.flow.toks.iter().filter(|k| k.c.0.some).map(|k| k.id).collect();
                let c = r.t.w.taken(&r.t.g, v[d.below(v.len())]);
                r.t.grams[1] += c.0.grams as u64;
                *r.t.ends.entry("carried off".into()).or_default() += 1;
            }
            if let Err(e) = r.minute() { bad = Some(format!("minute {m}: {e}")); break; }
        }
        if !r.t.stands(&mut r.places.clone(), 1_500_000).is_empty() { r.t.dump(); }
        let s = r.over();
        println!("seed {seed}: hung longest {} min; left standing {:?}{}", s.hung, &s.left[..s.left.len().min(6)], bad.as_ref().map_or(String::new(), |b| format!("; {b}")));
        good &= bad.is_none() && s.left.is_empty();
    }
    good
}
/// Everything that is ordered, from the scales to the little door: how long it is until the first cut, from there to the door, and from the one thing to the next that is made of the same person. In the last two and a half hours nobody orders
/// anything any more; whoever has ordered something by then has it, or their money back.
fn orders(house: u8, seeds: std::ops::RangeInclusive<u64>, hours: u64) -> bool {
    let mut good = true;
    // (by thing: from the scales to the first cut, from the cut to the door, and from the door before it; in minutes)
    let mut by: BTreeMap<String, [Vec<f32>; 3]> = BTreeMap::new();
    let (mut asked, mut failed, mut off) = (0, [0u32; 2], vec![]);
    for seed in seeds {
        let mut r = Run::new(house, seed);
        // what has been seen of each order: since when, when it was cut, when the last thing of it was ready, and what lies behind its door already
        let mut seen: HashMap<u32, (Ms, Ms, Ms, Vec<Tok>)> = HashMap::new();
        let mut told: HashMap<(u32, String), Ms> = HashMap::new();
        for m in 0..hours * 60 {
            if m + 150 >= hours * 60 { r.t.wants.clear(); }
            for _ in 0..12 {
                r.t.run(r.t.w.flow.now + 5000);
                let (g, w) = (&r.t.g, &r.t.w);
                let now = w.flow.now;
                for k in w.flow.toks.iter().filter(|k| k.c.0.order != 0 && k.c.0.letter == Letter::M) {
                    let d = &k.c.0;
                    let e = seen.entry(d.order).or_insert_with(|| {
                        for (what, ms) in w.ready_in(g, k.id) { told.insert((d.order, what), now + ms); }
                        (d.since, 0, 0, vec![])
                    });
                    match d.what {
                        What::Work if e.1 == 0 => { e.1 = now; by.entry(d.how.clone()).or_default()[0].push((now - e.0) as f32 / 6e4); }
                        What::Ware if matches!(k.at, Where::Kept(..)) && !e.3.contains(&k.id) => {
                            let since = if e.2 == 0 { e.1 } else { e.2 };
                            by.entry(d.how.clone()).or_default()[1 + (e.2 != 0) as usize].push((now - since) as f32 / 6e4);
                            if let Some(t) = told.remove(&(d.order, d.how.clone())) { off.push((now as f32 - t as f32) / (now - e.0) as f32); }
                            e.2 = now;
                            e.3.push(k.id);
                        }
                        _ => {}
                    }
                }
            }
            if let Err(e) = r.minute() { println!("seed {seed}, minute {m}: {e}"); good = false; break; }
        }
        asked += r.t.w.flow.toks.len().min(0) as u32 + seen.len() as u32;
        for (a, b) in failed.iter_mut().zip(r.t.failed) { *a += b; }
        if !r.t.asked.is_empty() { println!("seed {seed}: somebody still waits: {:?}", r.t.asked); r.t.dump(); good = false; }
        let s = r.over();
        if !s.left.is_empty() { println!("seed {seed}: left standing: {:?}", &s.left[..s.left.len().min(6)]); good = false; }
    }
    let mid = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); if v.is_empty() { "      -      ".into() } else { format!("{:5.1} ({:4.1})", v[v.len() / 2], v[v.len() * 9 / 10]) } };
    println!("--- house {house}: {asked} orders; {} things did not do it the first time, {} not the second time either", failed[0], failed[1]);
    println!("  in minutes, the middle one and (the tenth from the end)    to the first cut   from there to the door   from the thing before it");
    for (k, v) in &mut by { let [a, b, c] = v.each_mut().map(mid); println!("  {k:46} {a:>18} {b:>24} {c:>24}"); }
    off.sort_by(f32::total_cmp);
    if !off.is_empty() { println!("--- what was said beforehand was wrong by (of the whole time, one in ten, one in four, the middle one, three in four, nine in ten): {:?}", [1, 2, 5, 7, 9].map(|i| (off[off.len() * i / 10] * 100.0).round() / 100.0)); }
    good
}
/// What the walls do, beat by beat.
fn walls(house: u8, seed: u64) {
    let mut r = Run::new(house, seed);
    let mut was = [(0u32, 0u32); 16];
    for _ in 0..HOUR / 1165 {
        let now = r.t.w.flow.now;
        r.t.run(now + 1165);
        let (g, f) = (&r.t.g, &r.t.w.flow);
        let q = g.gears.as_deref().expect("a great house");
        let r_did = |s: St| r.t.w.did_last(s).to_string();
        for (a, m) in f.gangs.iter().enumerate() {
            if m.gone > was[a].0 { println!("beat {:5}: {} goes on", f.pulse.last(f.now).0, q.gangs[a].id); }
            if m.late > was[a].1 {
                let v: Vec<String> = f.waits_for(g, q, a, f.now).map(|w| match w { Waits::Hand => "somebody has stopped it".into(), Waits::Box(s) => format!("{} is not done{}{}", g.posts[s as usize].id, if f.posts[s as usize].stuck { ": something is stuck in it" } else { "" }, f.posts[s as usize].run.as_ref().map_or(String::new(), |r| format!(" ({}: {:.0} of {:.0} beats)", r_did(s), r.t as f64 / 1165.0, r.long as f64 / 1165.0))), Waits::Way(t) => format!("somebody is still on {}", g.ways[t as usize].id), Waits::Room(t) => format!("there is no room on {}", g.ways[t as usize].id) }).collect();
                println!("beat {:5}: {} cannot ({} beats after the last time{}): {}", f.pulse.last(f.now).0, q.gangs[a].id, f.pulse.last(f.now).0 - m.since, if m.hurry > 0 { ", and somebody is waiting for something on it" } else { "" }, v.join(", "));
            }
            was[a] = (m.gone, m.late);
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: u64| a.get(i).and_then(|x| x.parse().ok()).unwrap_or(d);
    let house = (n(1, 2) as u8).clamp(2, 3);
    let good = match a.first().map(String::as_str) {
        Some("holds") => holds(house, a.get(2).map(String::as_str)),
        Some("carried") => carried(house, n(2, 1)..=n(3, n(2, 1))),
        Some("walls") => { walls(house, n(2, 1)); true }
        Some("orders") => orders(house, n(2, 1)..=n(3, n(2, 1)), n(4, 5)),
        w => hours(house, n(2, 1)..=n(3, n(2, 1)), n(4, 8), w == Some("hands")),
    };
    if !good { std::process::exit(1); }
}
