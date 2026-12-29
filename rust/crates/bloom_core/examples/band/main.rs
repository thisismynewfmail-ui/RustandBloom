//! The music of the great works without the game: as files to look at and to play.
//!
//!   band play out.wav [house=0] [hall=nave] [from=0] [phrases=8] [seen=0] [hunted=0] [alone=0] [deep=0.5] [far=0] [night=0] [hangs=6] [yours=0] [blows=1] [beat=1165] [seed=1] [dry=1] [town=1]
//!                 [moods=a file: a line for each change, `beat key=value key=value ..`]
//!                 [only=bow,mouths: nobody but those is heard]
//!                 from which phrase on, so many of them; an eighth of a stroke each, 18.6 seconds
//!   band sheet out.png [the same words] [wide=1000]     what one would hear, as a picture and in numbers (`ear.rs`)
//!   band hear in.wav out.png [beat=1165]     the same for a file that somebody else has made: what the game has played, for one (`band=drill tape=..`)
//!   band all <folder> [the same words] [halls=nave,fires,..]    a picture for each hall, and a line of numbers for each
//!   band hands <folder>          every instrument by itself, so that one can measure how loud it is
//!   band notes out.csv [the same words as for play]   what stands on the page: phrase, beat, how long, how high, where it goes, how loud, layer, instrument, side
//!   band time                    what it costs, hall by hall, and what it takes up
//!   band walk [house=0] [beats=16]    from the street to the bottom and out again by the other wall: which hall is heard where, which voices sound there, and how loud (decibels)
//!
//! `cargo run --profile quick -p bloom_core --example band -- play out.wav hall=fires phrases=8`

mod ear;

use bloom_core::rng::Rng;
use bloom_core::sound::great::choir::Singer;
use bloom_core::sound::great::halls::Hall;
use bloom_core::sound::great::hands::{self, strands, Hand, Play};
use bloom_core::sound::great::page::{self, LAYERS, NAMES, PAGE};
use bloom_core::sound::great::place;
use bloom_core::sound::great::strands::RATE;
use bloom_core::sound::great::{Band, Blow, Has, Levels, Mood, State, Yours, DO, HALF, MOUTHS};
use std::collections::BTreeMap;
use std::time::Instant;

fn wav(v: &[[f32; 2]], rate: u32) -> Vec<u8> {
    let n = v.len() as u32 * 4;
    let mut b = vec![];
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend([1u16, 2].iter().flat_map(|x| x.to_le_bytes()));
    b.extend([rate, rate * 4].iter().flat_map(|x| x.to_le_bytes()));
    b.extend([4u16, 16].iter().flat_map(|x| x.to_le_bytes()));
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    b.extend(v.iter().flatten().flat_map(|x| ((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    b
}

/// A hall, as the engine has one: eight strips that go round, and four that smear them, on either side.
struct Room {
    comb: [Vec<(Vec<f32>, usize, f32)>; 2],
    pass: [Vec<(Vec<f32>, usize)>; 2],
    size: f32,
    damp: f32,
    wet: f32,
    late: (Vec<f32>, usize),
    low: [f32; 2],
}
impl Room {
    fn new(size: f32, damp: f32, wet: f32) -> Room {
        let k = RATE / 44100.0;
        let of = |n: usize| ((n as f32 * k) as usize).max(1);
        let comb = [0usize, 23].map(|s| [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617].iter().map(|n| (vec![0.0; of(n + s)], 0, 0.0)).collect());
        let pass = [0usize, 23].map(|s| [556, 441, 341, 225].iter().map(|n| (vec![0.0; of(n + s)], 0)).collect());
        Room { comb, pass, size, damp, wet, late: (vec![0.0; (0.045 * RATE) as usize], 0), low: [0.0; 2] }
    }
    fn next(&mut self, x: [f32; 2]) -> [f32; 2] {
        let (line, at) = &mut self.late;
        let m = std::mem::replace(&mut line[*at], (x[0] + x[1]) * 0.015);
        *at = (*at + 1) % line.len();
        let mut out = x;
        for i in 0..2 {
            let mut y = 0.0;
            for (l, at, keep) in &mut self.comb[i] {
                let o = l[*at];
                *keep = o * (1.0 - self.damp) + *keep * self.damp;
                l[*at] = m + *keep * (0.70 + 0.28 * self.size);
                *at = (*at + 1) % l.len();
                y += o;
            }
            for (l, at) in &mut self.pass[i] {
                let o = l[*at];
                l[*at] = y + o * 0.5;
                y = o - y;
                *at = (*at + 1) % l.len();
            }
            // (what is low is heard once)
            self.low[i] += (y - self.low[i]) * 0.028;
            out[i] += (y - self.low[i]) * self.wet * 3.0;
        }
        out
    }
}

/// What stands at the end of the engine's way: whatever is too loud for it is held down for a moment.
struct Lid {
    line: Vec<[f32; 2]>,
    at: usize,
    g: f32,
    most: f32,
    busy: usize,
}
impl Lid {
    fn next(&mut self, x: [f32; 2]) -> [f32; 2] {
        let p = x[0].abs().max(x[1].abs());
        let want = if p > 0.92 { 0.92 / p } else { 1.0 };
        self.g = if want < self.g { want } else { self.g + (1.0 - self.g) * 0.0003 };
        self.most = self.most.min(self.g);
        self.busy += (self.g < 0.94) as usize;
        let y = std::mem::replace(&mut self.line[self.at], x);
        self.at = (self.at + 1) % self.line.len();
        [y[0] * self.g, y[1] * self.g]
    }
}

/// A file as others make them: sixteen bits, one ear or two, however many values a second.
fn heard_in(b: &[u8]) -> Option<Vec<[f32; 2]>> {
    let four = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    let two = |i: usize| b.get(i..i + 2).map(|x| i16::from_le_bytes([x[0], x[1]]));
    if b.get(..4)? != b"RIFF" { return None; }
    let (mut at, mut ears, mut rate) = (12, 2, RATE);
    loop {
        let (name, long) = (b.get(at..at + 4)?, four(at + 4)? as usize);
        at += 8;
        if name == b"fmt " {
            if two(at + 14)? != 16 { return None; }
            (ears, rate) = (two(at + 2)?.clamp(1, 2) as usize, four(at + 4)? as f32);
        }
        if name == b"data" {
            let v: Vec<f32> = b[at..(at + long).min(b.len())].chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.0).collect();
            let n = v.len() / ears;
            let k = rate / RATE;
            // (laid out anew, for as many values as everything here is reckoned in)
            return Some((0..(n as f32 / k) as usize).map(|i| { let x = i as f64 * k as f64; let (j, f) = ((x as usize).min(n.saturating_sub(2)), x.fract() as f32); [0, ears - 1].map(|e| v[j * ears + e] * (1.0 - f) + v[(j + 1) * ears + e] * f) }).collect());
        }
        at += long + (long & 1);
    }
}

/// Words with an equals sign in them, from the command line or out of a file.
type Words = BTreeMap<String, String>;
fn words(v: impl Iterator<Item = String>) -> Words {
    v.filter_map(|w| w.split_once('=').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
}
/// How things stand by those words; the beat is needed for what falls and who goes past.
fn mood(w: &Words, beat: f64, sings: &[Singer]) -> Mood {
    let f = |k: &str, d: f32| w.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let hall = w.get("hall").and_then(|h| Hall::named(h)).unwrap_or(Hall::Nave);
    let mut m = Mood { hall, deep: f("deep", 0.5), far: f("far", 0.0), seen: f("seen", 0.0), hunted: f("hunted", 0.0), alone: f("alone", 0.0), night: f("night", 0.0), beat: f("beat", 1165.0) as u32, runs: f("runs", 1.0), hook: f("hook", 0.0) > 0.5, still: f("still", 0.0) > 0.5, town: f("town", 0.0) > 0.5, dinner: f("dinner", 0.0) > 0.5, lame: f("lame", 0.0) > 0.5, noise: f("noise", 0.0), ..Default::default() };
    // what falls on the floor of the hall: one every four beats, and now and then something beside it
    if f("blows", 0.0) > 0.0 {
        let near = f("blows", 0.0);
        let first = (beat / 4.0).floor() as i64;
        for i in first..first + 3 { m.blows.push(Blow { at: i as f64 * 4.0, heavy: 0.8, near }); if i % 5 == 2 { m.blows.push(Blow { at: i as f64 * 4.0 + 1.37, heavy: 0.45, near }); } }
    }
    let n = f("hangs", 0.0) as usize;
    m.hangs = sings.iter().take(n).enumerate().map(|(i, s)| {
        // (they go past one, one after another, at the pace of the river)
        let t = (beat * 1.165 * 0.41 + i as f64 * 7.0) % 60.0 - 30.0;
        Singer { far: ((t * t) as f32 + 9.0 + (i as f32 * 1.3).powi(2)).sqrt(), rides: true, hurts: if f("hurts", -1.0) as i64 == i as i64 { 1.0 } else { 0.0 }, ..*s }
    }).collect();
    if f("yours", 0.0) > 0.0 { m.yours = Some(Yours { seed: f("yours", 0.0) as u64, near: 0.5, next: f("next", 60.0) }); }
    m
}
fn has(n: &str) -> Option<Has> {
    // (sings1: one of those who hang there has said the second verse)
    if let Some(v) = n.strip_prefix("sings") { return Some(Has::Sings(101, v.parse().ok()?)); }
    Some(match n { "ended" => Has::Ended(3), "out" => Has::Out(3), "hooter" => Has::Hooter, "stopped" => Has::Stopped, "goes" => Has::Goes, "bought" => Has::Bought, "four" => Has::Four, "fetched" => Has::Fetched(3), _ => return None })
}

/// All of it, as it comes to the ear: with how loud each voice is, a compressor that is hardly ever at work, and the hall round it.
struct Made {
    all: Vec<[f32; 2]>,
    each: Vec<ear::Meter>,
    cost: f64,
    log: Vec<String>,
    /// how far the lid had to hold it down, decibels, and for how much of the time, of a hundred
    held: (f32, f32),
}
fn play(w: &Words, moods: &[(f64, Words)]) -> Made {
    let f = |k: &str, d: f32| w.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (house, seed, from, phrases) = (f("house", 0.0) as u8, f("seed", 1.0) as u64, f("from", 0.0) as u64, f("phrases", 8.0) as u64);
    let mut r = Rng::new(seed ^ 0x51);
    let sings: Vec<Singer> = (0..12).map(|i| Singer { id: 100 + i, class: [1, 2, 0, 4, 1, 3, 2, 0, 1, 4, 2, 1][i as usize], high: r.range(0.92, 1.1), far: 9.0, hurts: 0.0, rides: true }).collect();
    let mut b = if f("town", 0.0) > 0.0 { Band::of_a_town(house, seed) } else { Band::new(house, seed) };
    let mut lv = Levels::default();
    let mut out = Made { all: vec![], each: vec![ear::Meter::default(); LAYERS + 1], cost: 0.0, log: vec![], held: (0.0, 0.0) };
    let dry = f("dry", 0.0) > 0.0;
    let heard = |name: &str| w.get("only").is_none_or(|v| v.split(',').any(|n| n == name));
    let heard: Vec<bool> = NAMES.iter().chain(&["mouths"]).map(|n| heard(n)).collect();
    let (mut room, mut near) = (Room::new(0.88, 0.32, if dry { 0.0 } else { 0.30 }), Room::new(0.60, 0.45, if dry { 0.0 } else { 0.16 }));
    let mut lid = Lid { line: vec![[0.0; 2]; 48], at: 0, g: 1.0, most: 1.0, busy: 0 };
    let mut now = w.clone();
    let (mut told, mut no, mut had) = (0, 0u64, vec![]);
    for half in from * 32..(from + phrases) * 32 {
        let beat = half as f64 * HALF as f64;
        let since = beat - from as f64 * PAGE as f64;
        while told < moods.len() && moods[told].0 <= since + 1e-6 {
            for (k, v) in &moods[told].1 { if let ("has", Some(h)) = (k.as_str(), has(v)) { no += 1; had.push((no, h)); } else { now.insert(k.clone(), v.clone()); } }
            out.log.push(format!("beat {since}: {:?}", moods[told].1));
            told += 1;
        }
        let mut m = mood(&now, beat, &sings);
        m.has = had.clone();
        let t = Instant::now();
        let h = b.goes(half, &m);
        out.cost += t.elapsed().as_secs_f64();
        if half == from * 32 { for _ in 0..40 { lv.goes(0.1, beat, &m); } }
        // (how loud they are changes sixty times a second, as the script does it)
        const FINE: usize = 512;
        let start = out.all.len();
        out.all.resize(start + h.long, [0.0; 2]);
        for a in (0..h.long).step_by(FINE) {
            let was = lv.now.map(|v| v * lv.breath);
            let to = lv.goes(FINE as f32 / RATE, beat + (a as f64 / h.long as f64) * HALF as f64, &m);
            for j in a..(a + FINE).min(h.long) {
                let u = (j - a) as f32 / FINE as f32;
                let (mut wet, mut dry) = ([0.0f32; 2], [0.0f32; 2]);
                for k in 0..LAYERS {
                    let Some(s) = h.strips[k].as_ref().filter(|_| heard[k]) else { out.each[k].push([0.0; 2]); continue };
                    let g = was[k] + (to[k] - was[k]) * u;
                    // (what is small and near stands in less of a hall)
                    let far = !matches!(page::ALL[k], page::On::Points | page::On::Heart | page::On::Ground | page::On::Drums);
                    for e in 0..2 { let v = s[j][e] * g; if far { wet[e] += v } else { dry[e] += v } }
                    out.each[k].push([s[j][0] * g, s[j][1] * g]);
                }
                let mut sung = [0.0; 2];
                for q in 0..MOUTHS {
                    let Some((id, s)) = h.mouths[q].as_ref().filter(|_| heard[LAYERS]) else { continue };
                    let who = m.hangs.iter().find(|w| w.id == *id);
                    let k = 1.0 / (1.0 + who.map_or(20.0, |w| w.far) / 5.0) * (was[page::On::Choir as usize]);
                    let side = ((id % 5) as f32 - 2.0) * 0.4;
                    let (l, r) = bloom_core::sound::great::strands::ears(side);
                    wet[0] += s[j] * k * l;
                    wet[1] += s[j] * k * r;
                    sung = [sung[0] + s[j] * k * l, sung[1] + s[j] * k * r];
                }
                out.each[LAYERS].push(sung);
                let (a, b) = (room.next(wet), near.next(dry));
                out.all[start + j] = lid.next([a[0] + b[0], a[1] + b[1]]);
            }
        }
    }
    out.held = (20.0 * lid.most.log10(), 100.0 * lid.busy as f32 / out.all.len().max(1) as f32);
    out
}

/// The phrases as they are written for whoever is there.
fn written(w: &Words) -> Vec<(u64, page::Page)> {
    let f = |k: &str, d: f32| w.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let b = if f("town", 0.0) > 0.0 { Band::of_a_town(f("house", 0.0) as u8, f("seed", 1.0) as u64) } else { Band::new(f("house", 0.0) as u8, f("seed", 1.0) as u64) };
    let hall = w.get("hall").and_then(|h| Hall::named(h)).unwrap_or(Hall::Nave);
    let state = if f("hunted", 0.0) > 0.5 { State::Hunted } else if f("seen", 0.0) > 0.45 { State::Watched } else { State::Calm };
    let yours = (f("yours", 0.0) > 0.0).then(|| (f("yours", 0.0) as u64, 2));
    (f("from", 0.0) as u64..(f("from", 0.0) + f("phrases", 8.0)) as u64).map(|n| (n, b.page(n, hall, state, yours))).collect()
}
/// A piece is made, looked at, and drawn. What it says is a line of numbers.
fn drawn(w: &Words, moods: &[(f64, Words)], out: &str) -> String {
    let m = play(w, moods);
    let beat = w.get("beat").and_then(|v| v.parse::<f32>().ok()).unwrap_or(1165.0) / 1000.0;
    let h = ear::hear(&m.all, beat);
    let name = w.get("hall").cloned().unwrap_or("nave".into());
    let first = w.get("from").and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    let notes: Vec<ear::Drawn> = if moods.is_empty() { written(w).iter().flat_map(|(n, p)| p.notes.iter().filter(|q| hands::pitched(q.hand)).map(|q| (((*n as f32 - first) * PAGE + q.at) * beat, q.long * beat, q.high, q.to, q.loud, q.on as usize)).collect::<Vec<_>>()).collect() } else { vec![] };
    let wide = w.get("wide").and_then(|v| v.parse().ok()).unwrap_or(1000);
    let p = ear::sheet(&m.all, &h, &m.each, &NAMES, &notes, beat, &format!("{name} house {}", w.get("house").map_or("0", |h| h)), wide);
    std::fs::write(out, p.png()).expect("written");
    if let Some(f) = w.get("wav") { std::fs::write(f, wav(&m.all, RATE as u32)).expect("written"); }
    format!("{}   {:3.0} ms, held down by {:.0} dB, {:.1} of 100", h.line(&name), m.cost * 1e3 / (m.all.len() as f64 / RATE as f64), -m.held.0, m.held.1)
}

/// Through a great house: from three streets away to the bottom, and out again by the other wall. Where that is: metres from the left, from the street, over the pavement.
const WAY: [(&str, f32, f32, f32); 32] = [
    ("three streets away", 46.0, -110.0, 1.0), ("across the street", 46.0, -25.0, 1.0), ("before the door", 46.0, -2.0, 1.0), ("at the counter", 31.0, 19.0, 1.0), ("the row behind it", 23.0, 46.0, 1.0), ("on the balcony", 46.0, 25.0, 8.5),
    ("under the wheels", 46.0, 40.0, 16.0), ("the ring under the square", 46.0, 7.0, -6.0), ("coat and shoes", 23.0, 46.0, -6.0), ("limbs", 23.0, 46.0, -13.0), ("necks", 23.0, 46.0, -20.0), ("the copyist", 23.0, 74.0, -20.0), ("veins", 23.0, 54.0, -27.0),
    ("lamps", 23.0, 62.0, -34.0), ("wires", 23.0, 62.0, -41.0), ("the floor", 46.0, 40.0, -48.0), ("the fires", 46.0, 80.0, -48.0), ("below", 20.0, 40.0, -55.0), ("behind the boxes", 12.0, 54.0, -13.0),
    ("the Kennels", 69.0, 78.0, -41.0), ("the Plate Room", 69.0, 62.0, -34.0), ("the Parlour", 69.0, 46.0, -27.0), ("the Mews", 69.0, 38.0, -27.0), ("the Proof House", 69.0, 62.0, -20.0), ("the Lamp Room", 69.0, 62.0, -13.0), ("the Glovers", 69.0, 70.0, -13.0),
    ("the Proving Floor", 69.0, 54.0, 1.0), ("the control room", 46.0, 54.0, -27.0), ("the Knife Edge", 46.0, 75.0, -6.0), ("the lift", 46.0, 40.0, -20.0), ("a bridge", 46.0, 46.0, -13.0), ("Pickup", 67.4, 20.0, 1.0),
];

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let w = words(a.iter().cloned());
    let plain: Vec<&String> = a.iter().filter(|x| !x.contains('=')).collect();
    let moods: Vec<(f64, Words)> = w.get("moods").map(|p| std::fs::read_to_string(p).expect("the moods").lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(|l| { let mut q = l.split_whitespace(); (q.next().and_then(|t| t.parse().ok()).expect("a beat"), words(q.map(String::from))) }).collect()).unwrap_or_default();
    match plain.first().map(|s| s.as_str()) {
        Some("play") => {
            let m = play(&w, &moods);
            let out = plain[1];
            let most = m.all.iter().flatten().fold(0.0f32, |a, b| a.max(b.abs()));
            std::fs::write(out, wav(&m.all, RATE as u32)).expect("written");
            for l in &m.log { println!("{l}"); }
            println!("{out}: {:.0} s, loudest value {most:.2}, {:.1} ms of a core for each second", m.all.len() as f32 / RATE, m.cost * 1e3 / (m.all.len() as f64 / RATE as f64));
        }
        Some("sheet") => {
            println!("{}", ear::Heard::HEAD);
            println!("{}", drawn(&w, &moods, plain[1]));
        }
        Some("hear") => {
            let v = std::fs::read(plain[1]).ok().and_then(|b| heard_in(&b)).expect("a wave of sixteen bits");
            let beat = w.get("beat").and_then(|v| v.parse::<f32>().ok()).unwrap_or(1165.0) / 1000.0;
            let h = ear::hear(&v, beat);
            println!("{}\n{}", ear::Heard::HEAD, h.line("tape"));
            if let Some(out) = plain.get(2) { std::fs::write(out, ear::sheet(&v, &h, &[], &[], &[], beat, plain[1].rsplit('/').next().unwrap_or(""), w.get("wide").and_then(|v| v.parse().ok()).unwrap_or(1000)).png()).expect("written"); }
        }
        Some("all") => {
            std::fs::create_dir_all(plain[1]).expect("a folder");
            println!("{}", ear::Heard::HEAD);
            let of: Vec<Hall> = w.get("halls").map(|h| h.split(',').filter_map(Hall::named).collect()).unwrap_or(Hall::ALL.to_vec());
            for h in of {
                let mut q = w.clone();
                q.insert("hall".into(), h.name().into());
                println!("{}", drawn(&q, &moods, &format!("{}/{}.png", plain[1], h.name())));
            }
        }
        Some("notes") => {
            let mut s = String::from("phrase,at,long,high,to,loud,on,hand,side,root,bass,chord\n");
            for (n, p) in written(&w) { for q in &p.notes { let c = p.chord(q.at.max(0.0)); s += &format!("{n},{:.4},{:.3},{:.2},{:.2},{:.3},{},{:?},{:.2},{},{},{}\n", q.at, q.long, q.high, q.to, q.loud, NAMES[q.on as usize], q.hand, q.side, c.root, c.bass, c.over().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")); } }
            std::fs::write(plain[1], s).expect("written");
        }
        Some("hands") => {
            use Hand::*;
            std::fs::create_dir_all(plain[1]).expect("a folder");
            let all = [Iron, Anvil, Plate, Gong, Bell, Chime, Fork, Comb, Celesta, Bone, Glass, Link, Tic, Clap, Pipe, Stopped, Steam, Reed, Barrel, Brass, Hooter, Flute, Conch, Paper, Bow, Lone, Rail, Saw, Gurdy, Rim, Wire, Neck, Pizz, Upright, Boiler, Felt, Hide, Tin, Snare, Vent, Bellows, Brush, Edge, Hum, Heart, Knock, Tick, Switch, Till];
            for h in all {
                // (where it is at home, and an octave to either side)
                let home = match h { Comb | Celesta | Glass | Till | Bone | Anvil => 36.0, Tic | Clap | Link => 42.0, Gong | Boiler | Felt | Hide | Conch | Brass | Hum | Heart | Knock | Iron => 0.0, Rail => 35.0, Snare => 14.0, _ => 14.0 };
                let mut v = vec![[0.0f32; 2]; (RATE * 4.0) as usize * 4];
                for (i, (up, loud)) in [(0.0, 1.0), (0.0, 0.5), (12.0, 1.0), (-7.0, 1.0)].into_iter().enumerate() {
                    let hz = DO * 2f32.powf((home + up) / 12.0);
                    let long = match h { Tic | Clap | Link | Tick | Switch | Till | Snare => 0.1, Brush => 0.5, Rail | Hum => 3.0, _ => 1.4 };
                    let at = (RATE * 4.0) as usize * i;
                    let (mut l, mut r) = (vec![0.0; (RATE * 4.0) as usize], vec![0.0; (RATE * 4.0) as usize]);
                    for mut s in strands(h, &Play { hz, to: hz, secs: long, loud, side: 0.0, how: 0.5, seed: 7 + i as u64 }) { s.run(&mut l, &mut r); }
                    for (k, (l, r)) in l.iter().zip(&r).enumerate() { v[at + k] = [*l, *r]; }
                }
                let most = v.iter().flatten().fold(0.0f32, |a, b| a.max(b.abs()));
                let k = if most > 0.9 { 0.9 / most } else { 1.0 };
                for x in v.iter_mut().flatten() { *x *= k; }
                std::fs::write(format!("{}/{:?}.wav", plain[1], h), wav(&v, RATE as u32)).expect("written");
                println!("{h:?} {k:.5}");
            }
        }
        Some("time") => {
            for house in [0u8, 1] {
                for h in Hall::ALL {
                    let mut q = w.clone();
                    q.insert("hall".into(), h.name().into());
                    q.insert("house".into(), house.to_string());
                    q.entry("hangs".into()).or_insert("8".into());
                    let m = play(&q, &[]);
                    println!("{house} {:9} {:5.1} ms of a core for each second", h.name(), m.cost * 1e3 / (m.all.len() as f64 / RATE as f64));
                }
            }
        }
        Some("walk") => {
            let f = |k: &str, d: f32| w.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
            let (house, long) = (f("house", 0.0) as u8, f("beats", 16.0) as u64);
            println!("{:26} {:9}{}", "", "", NAMES.map(|n| format!("{n:>7}")).join(""));
            let mut b = Band::new(house, 1);
            let mut half = f("from", 2.0) as u64 * 32;
            for (what, a, z, y) in WAY {
                // (the galleries of the black house stand farther in, the deeper the less)
                let i = if house == 1 { [8.0, 8.0, 8.0, 6.0, 4.0, 2.0, 0.0, 0.0][((1.0 - y) / 7.0).clamp(0.0, 7.0) as usize] } else { 0.0 };
                let a = if (15.0..27.0).contains(&a) { a + i } else if (65.0..77.0).contains(&a) { a - i } else { a };
                let far = (-z).max(0.0);
                let hall = if what.starts_with("the lift") { Hall::Lift } else { place::in_a_great_house(house == 1, a, z, y) };
                let mut m = Mood { hall, far, deep: place::deep(y), ..Default::default() };
                m.hangs = (0..6).map(|i| Singer { id: i, class: (i % 5) as u8, high: 1.0, far: 5.0 + far + i as f32 * 2.0, hurts: 0.0, rides: i < 2 }).collect();
                let g = bloom_core::sound::great::halls::mix(&m);
                let (mut sum, mut k) = ([0.0f64; LAYERS], 0);
                for _ in 0..long * 2 {
                    let q = b.goes(half, &m);
                    half += 1;
                    k += q.long;
                    for (s, x) in sum.iter_mut().zip(&q.strips) { if let Some(x) = x { *s += x.iter().map(|v| (v[0] * v[0] + v[1] * v[1]) as f64).sum::<f64>(); } }
                    for x in q.mouths.iter().flatten() { sum[page::On::Choir as usize] += x.1.iter().map(|v| (v * v) as f64).sum::<f64>(); }
                }
                let says: String = (0..LAYERS).map(|i| { let db = 10.0 * (sum[i] / k as f64 / 2.0).max(1e-9).log10() + 20.0 * (g[i] as f64).max(1e-4).log10(); if db < -62.0 { format!("{:>7}", "-") } else { format!("{db:7.0}") } }).collect();
                println!("{what:26} {:9}{says}", hall.name());
            }
        }
        _ => println!("{}", include_str!("main.rs").lines().take_while(|l| l.starts_with("//!")).map(|l| l.trim_start_matches("//!")).collect::<Vec<_>>().join("\n")),
    }
}
