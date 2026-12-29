//! What one hears of the works.
//!
//! | Name | What it is |
//! |---|---|
//! | `arm.mill.<what>` | heard once: [`ONCE`] |
//! | `arm.on.mill.<what>` | goes on until it is told to stop: [`ON`] |
//! | `arm.mill.head.<what>`, `arm.on.mill.head.<what>` | the same of a small machine with somebody's head in it; and `copy.` of the one where heads are made twice. Whatever has no way of its own there sounds as it does elsewhere |
//! | `arm.mill.far.<what>` | from the street, or from eight floors up ([`FAR`]) |
//!
//! The house is one animal, and one is to hear that. Everything that is cast in it stands in the same proportions (`CAST` in `mill/bench.rs`); whatever is loud goes through
//! the same bones; the iron lies half a note under what the current hums, so that the two are never quite at peace; and everything is exact. A pawl falls after forty
//! thousandths of a second, not after about forty. Nothing in here is in a rage. It has all been done ten thousand times.
//!
//! How loud each of them is, is said in decibels where it is made (`told`, `round`), as an ear counts them, and it is said of the loudest moment: a finger
//! that taps on somebody lies at -22, a gate that shuts at -14, a press that comes home at -10, Old Tom at -9. So whoever plays them need not know what they are.
//!
//! `mill/bench.rs` is what they are put together from, `mill/once.rs` and `mill/going.rs` are the sounds, `mill/air.rs` the music of the place.
//!
//! To add one: an arm in `mill/once.rs` or `mill/going.rs`, its name in the list here, and look at the test at the end: it says if it is too much like another.

mod air;
mod bench;
mod going;
mod once;

pub use air::tune;

/// Heard once. In a score: `s.sound(t, "arm.mill.clamp", at, loud, pitch)`, at the moment at which the thing touches.
pub const ONCE: &[&str] = &[
    "tap", "clamp", "slip", "bolt", "screw", "latch", "unlatch", "hook", "hook_home", "unhook", "plug", "unplug", "skull", "collar", "cuff", "unclip",
    "clip", "strap", "pin", "peg", "button", "finger", "knuckle", "felt", "petal", "kiss", "comb", "snip", "key", "keyturn", "tick", "groan",
    "strain", "tear", "joint", "lean", "taut", "give", "cord", "twang", "whip", "chain", "drop", "press", "press_home", "stroke", "ram", "ram_back",
    "bite", "bitebig", "crack", "snap", "crunch", "jaw", "tooth", "toggle", "shred_catch", "take", "chew", "stall", "reverse", "hammer", "blow",
    "anvil", "roll", "stamp", "stampdown", "platen", "fold", "saw_start", "saw_stop", "needle", "drain", "vent", "valve", "hiss", "gush", "drip_big",
    "sink", "dinner", "breath", "swallow", "slosh", "wring", "jet", "quench", "strike", "roar", "stove", "spark", "arc_start", "fuse", "breaker_off",
    "breaker_on", "relay", "magnet_on", "magnet_off", "solder", "eye", "scan", "test", "stop", "start", "hooter", "bell", "bell_line", "threebells",
    "door_steel", "gate", "tube", "semaphore", "switch_rail", "carrier_stop", "hoist", "step", "sole", "run", "glide", "forkout", "ladle_tip",
    "pour_start", "slag", "spit", "lip", "bail", "dropload", "petals", "ringout", "ram4", "cube_out", "cube_drop", "stack", "set", "knock", "tap3",
    "chute", "slide", "tumble", "stripfall", "clang", "hop", "let", "lift", "coins", "coin", "flapdown", "lid", "drawer", "zing", "bars", "ring3",
    "ring1", "ticket", "tag", "print", "type", "home", "slot", "strip", "pen", "chalk", "punch", "leaf", "carbon", "note", "carry", "drum", "points",
    "spool", "wind", "thread", "filament", "rustle", "snick", "stick", "wipe", "lullaby", "last", "copy_wake", "fork", "lens", "whisper", "hush",
    "needles", "ribs", "lick", "root", "pitch", "rivet", "tape", "talon", "pawl", "ratchet", "blade", "seal", "squeak", "poise", "treadle", "rose",
    "trial", "beat", "door", "in", "turn", "dry", "ring", "port", "draw", "drip", "bar", "plate", "pane", "gut", "arc", "feel", "pot", "reed",
    "brush", "bead", "knot", "weep", "index", "roller", "copy.eye", "still", "alarm", "crackle", "label", "socket_turn", "switch",
    "bell_one", "paper", "crumble", "cut", "glass", "heart", "hose", "root_in", "squelch", "vein",
    "belch", "bell_home", "burst", "clangs", "clank", "clay", "furnace_in", "furnace_open", "furnace_shut", "gong", "rake", "retch", "ring_dull", "sizzle",
    "spill", "stopped", "tapping", "tin",
];
/// The same from a long way off, at half the rate.
pub const FAR: &[&str] = &[
    "far.thud", "far.fall", "far.groan", "far.hooter", "far.saw", "far.chain", "far.vent", "far.door",
];
/// What goes on. In a score: `s.hum(t, secs, "arm.on.mill.saw", at, loud, pitch)`.
pub const ON: &[&str] = &[
    "belt", "rail", "chainrun", "crane", "hoistmotor", "capstan", "key", "saw", "bite", "drill", "grind", "weld", "ram", "strain", "servo", "jaws",
    "flywheel", "shredder", "shafts", "growl", "shake", "hum", "mains", "magnet", "fan", "pump", "furnace", "roar", "pour", "bath", "oven", "steam",
    "steamwait", "boil", "gasring", "winder", "reels", "wheel", "drain", "vein", "drip", "water", "wash", "pendulum", "ticker", "pen", "drums",
    "cams", "clockwork", "paper", "ringgear", "ring", "screws", "frames", "chainsway", "lungs", "tongue", "throat", "murmur", "whisper", "song",
    "organ", "choir", "heart", "bridge", "winch", "carrier", "rollers", "mast", "wires", "simmer", "lamp", "lampgas", "needles", "breath",
    "head.breath", "gut", "arc", "wire", "stir",
    "cord", "hums", "lift", "screw", "brush", "pitch", "neck", "lung", "lance", "roll", "sizzle", "slide", "pulse",
];
/// Other words for the same: what somebody who writes a score may well call it.
const ALSO: &[(&str, &str)] = &[
    ("on", "magnet_on"), ("off", "magnet_off"), ("out", "cube_out"), ("pour", "pour_start"), ("wheel", "ratchet"), ("grab", "take"), ("back", "reverse"),
    ("breathe", "breath"), ("uncuff", "unclip"), ("whip2", "whip"), ("drawer2", "drawer"), ("copy.tear", "weep"), ("thud", "set"), ("catch", "shred_catch"),
    ("key_turn", "keyturn"), ("bellows", "breath"), ("sigh", "breath"), ("bulb", "filament"), ("clatter", "tumble"), ("creak", "strain"), ("bend", "strain"),
    ("twist", "strain"), ("squeeze", "strain"), ("crease", "fold"), ("crumple", "fold"), ("dumped", "furnace_in"), ("splash", "slosh"), ("fall", "drop"),
    ("thump", "drop"), ("page", "leaf"), ("plate_down", "platen"), ("flatten", "platen"), ("puff", "roar"), ("flare", "roar"), ("scrap", "stripfall"),
    ("squeal", "squeak"), ("stopper", "valve"), ("pipe", "valve"), ("tapped", "pour_start"), ("bang", "blow"), ("boom", "blow"), ("crash", "clang"),
    ("smash", "crack"), ("crush", "crunch"), ("squash", "crunch"), ("scrape", "rake"), ("scratch", "chalk"), ("rattle", "chain"), ("jingle", "coins"),
    ("clink", "glass"), ("ping", "glass"), ("ting", "bell_one"), ("ding", "bell_one"), ("chime", "bell_one"), ("click", "snick"), ("clack", "latch"),
    ("lock", "bolt"), ("unlock", "unlatch"), ("release", "unlatch"), ("open", "unlatch"), ("close", "latch"), ("grip", "clamp"), ("tongs", "clamp"),
    ("pop", "fuse"), ("weld", "arc"), ("zap", "arc"), ("buzz", "relay"), ("lever", "switch"), ("pedal", "treadle"), ("crank", "ratchet"), ("splat", "squelch"),
    ("plop", "drip_big"), ("gurgle", "gut"), ("glug", "gut"), ("spray", "jet"), ("squirt", "gush"), ("scrub", "brush"), ("rope", "cord"), ("cable", "cord"),
    ("wire", "twang"), ("nail", "rivet"), ("peel", "strip"), ("rip", "tear"), ("slice", "cut"), ("shears", "cut"), ("shear", "cut"), ("chop", "blade"),
    ("scissors", "snip"), ("hit", "knock"), ("mallet", "knock"), ("chisel", "punch"), ("card", "ticket"), ("hatch", "lid"), ("flap", "flapdown"),
    ("shutter", "semaphore"), ("foot", "step"), ("steps", "step"), ("teeth", "tooth"), ("jaws", "jaw"), ("cough", "retch"), ("gasp", "breath"), ("siren", "hooter"),
];
const ALSO_ON: &[(&str, &str)] = &[
    ("collar", "ringgear"), ("gantry", "crane"), ("field", "magnet"), ("coil", "magnet"), ("gas", "lampgas"), ("spindle", "wheel"), ("chain", "chainrun"),
    ("hoist", "hoistmotor"), ("last", "hums"), ("crab", "carrier"), ("trolley", "carrier"), ("furnace_mouth", "roar"), ("fire", "roar"), ("furnace_roar", "furnace"),
    ("gullet", "throat"), ("peel", "rollers"), ("roller", "rollers"), ("ratchet", "wheel"), ("pulley", "wheel"), ("runner", "pour"), ("hiss", "steam"),
    ("scrape", "slide"), ("crackle", "arc"), ("buzz", "lamp"), ("whirr", "servo"), ("motor", "hoistmotor"), ("engine", "shafts"), ("gears", "clockwork"),
    ("gear", "clockwork"), ("flame", "gasring"), ("burner", "gasring"), ("bubbles", "simmer"), ("chew", "jaws"), ("conveyor", "belt"), ("tape", "reels"),
    ("breathe", "lungs"), ("beat", "heart"), ("tick", "ticker"), ("clock", "pendulum"), ("spray", "wash"), ("rinse", "wash"), ("scrub", "brush"),
    ("polish", "brush"), ("file", "grind"), ("rope", "cord"), ("sway", "chainsway"), ("press", "ram"), ("oil", "ram"), ("squeeze", "strain"), ("crush", "strain"),
    ("current", "mains"), ("bellows", "lungs"), ("print", "ticker"), ("voices", "murmur"), ("rattle", "shake"),
];

/// Every name there is, whole.
pub fn all() -> Vec<String> {
    ONCE.iter().chain(FAR).map(|w| format!("arm.mill.{w}")).chain(ON.iter().map(|w| format!("arm.on.mill.{w}"))).collect()
}
/// By its own name; or by the word for it that is used elsewhere; or, if it is part of something small, as the same thing sounds in a large one.
fn find(what: &str, also: &[(&str, &str)], make: impl Fn(&str) -> Option<Vec<i16>>) -> Option<Vec<i16>> {
    let one = |w: &str| make(w).or_else(|| also.iter().find(|q| q.0 == w).and_then(|q| make(q.1)));
    one(what).or_else(|| what.strip_prefix("head.").or(what.strip_prefix("copy.")).and_then(one))
}
/// Make one that is heard once, by its whole name; nothing, if there is none.
pub fn make(name: &str, seed: u64) -> Option<Vec<i16>> {
    find(name.strip_prefix("arm.mill.")?, ALSO, |w| once::make(w, seed))
}
/// Make one that goes on.
pub fn going(name: &str, seed: u64) -> Option<Vec<i16>> {
    find(name.strip_prefix("arm.on.mill.")?, ALSO_ON, |w| going::make(w, seed))
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::fit;
    use super::super::super::{round, RATE};
    use super::super::rate;
    use super::*;
    use bloom_mill::heard;
    use bloom_mill::station::{self, Spec};
    use std::collections::{BTreeMap, BTreeSet};
    use std::f32::consts::PI;
    use std::path::Path;

    /// (once for all the tests: it takes them longer to be made than to be looked at)
    fn made(n: &str, take: u32) -> Vec<i16> {
        static SHELF: std::sync::Mutex<BTreeMap<(String, u32), Vec<i16>>> = std::sync::Mutex::new(BTreeMap::new());
        if let Some(v) = SHELF.lock().unwrap_or_else(|e| e.into_inner()).get(&(n.to_string(), take)) { return v.clone(); }
        let v = super::super::make(n, take).unwrap_or_else(|| panic!("nobody has made {n}"));
        SHELF.lock().unwrap_or_else(|e| e.into_inner()).insert((n.to_string(), take), v.clone());
        v
    }
    fn there_is(n: &str) -> bool {
        // (it is only asked whether there is a way of making it: that costs less than making it)
        thread_local!(static KNOWN: std::cell::RefCell<BTreeMap<String, bool>> = Default::default());
        KNOWN.with(|k| *k.borrow_mut().entry(n.to_string()).or_insert_with(|| super::super::make(n, 0).is_some()))
    }

    /// Whatever a score of any machine asks for has been made: every option, each a few times over, in both houses; and so has every name that stands anywhere in the
    /// millwright's papers, though it may come up once in a hundred years.
    #[test]
    fn every_machine_asks_only_for_what_there_is() {
        let mut asked: BTreeMap<&'static str, BTreeSet<&'static str>> = Default::default();
        for m in station::ALL {
            for (house, variant) in [(0, 0), (1, 1), (0, 2)] {
                for n in heard::names(m, &Spec { long: 6.0, house, variant }) { asked.entry(n).or_default().insert(m.id); }
            }
        }
        let mut bad: Vec<String> = asked.iter().filter(|(n, _)| !there_is(n)).map(|(n, m)| format!("{n} ({m:?})")).collect();
        fn walk(d: &Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).expect("source").flatten() { let p = e.path(); if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) } }
        }
        let mut v = vec![];
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../bloom_mill/src"), &mut v);
        for p in v {
            let t = std::fs::read_to_string(&p).expect("readable");
            for n in t.split('"').skip(1).filter(|n| (n.starts_with("arm.mill.") || n.starts_with("arm.on.mill.")) && !n.ends_with('.') && !n.contains(['{', ' ', '<', '\n'])) {
                if !there_is(n) { bad.push(format!("{n} in {}", p.display())); }
            }
        }
        eprintln!("the machines ask for {} sounds", asked.len());
        assert!(bad.is_empty(), "nobody has made:\n{}", bad.join("\n"));
        assert!(asked.len() > 30, "they ask for hardly anything: {asked:?}");
    }

    /// There are enough of them; each is heard, none is pressed flat against the top of the tape, and what is heard once has died away before it ends.
    #[test]
    fn they_are_heard_and_they_end() {
        assert!(ONCE.len() > 200 && ON.len() > 70 && ONCE.iter().chain(FAR).chain(ON).all(|n| !n.is_empty()), "{} {}", ONCE.len(), ON.len());
        assert_eq!(ONCE.iter().collect::<BTreeSet<_>>().len(), ONCE.len());
        assert_eq!(ON.iter().collect::<BTreeSet<_>>().len(), ON.len());
        let (mut kb, t) = (0, std::time::Instant::now());
        for n in all() {
            for take in if round(&n) { vec![1] } else { vec![0, 1, 2] } {
                let v = fit(&n, take);
                kb += v.len() / 512;
                let top = v.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0);
                assert!((1800..31200).contains(&top), "{n}: its loudest is {top}");
                assert!(v.iter().filter(|x| x.unsigned_abs() + 40 >= top).count() * 40 < v.len(), "{n} is flattened at {top}");
                if !round(&n) {
                    let secs = v.len() as f32 / rate(&n);
                    assert!(secs < 6.0, "{n} takes {secs} seconds");
                    let last = &v[v.len() - (rate(&n) * 0.001) as usize..];
                    assert!(last.iter().all(|x| x.unsigned_abs() < 500), "{n} is cut off: {:?}", last.iter().map(|x| x.unsigned_abs()).max());
                }
            }
        }
        eprintln!("all of it takes {:?} and {kb} KB", t.elapsed());
        // (all of it at once; nobody ever has that. The player keeps the forty megabytes that were wanted last: `KEEP` in `mill_noise.gd`)
        assert!(kb < 80_000, "it takes {kb} KB");
    }

    /// Where it comes round again there is nothing to be heard: no step, no hole, no hump.
    #[test]
    fn what_goes_on_has_no_seam() {
        for n in ON.iter().map(|w| format!("arm.on.mill.{w}")) {
            let v = made(&n, 1);
            let l = v.len();
            let at = |i: usize| v[i % l] as f32;
            // how sharply it turns: at the seam no more sharply than it does somewhere else
            let bend = |i: usize| (at(i + 2) - 2.0 * at(i + 1) + at(i)).abs();
            let most = (0..l - 2).map(bend).fold(0.0f32, f32::max);
            let here = bend(l - 2).max(bend(l - 1));
            // (some of them begin with a knock: that is where one hears where it begins)
            assert!(here <= most * 1.25 + 2.0, "{n} clicks where it comes round: {here} against {most}");
            // and how loud: twenty milliseconds across it are like some other twenty
            let w = 640;
            let loud = |a: usize| ((0..w).map(|i| at(a + i).powi(2)).sum::<f32>() / w as f32).sqrt();
            let all: Vec<f32> = (0..l / 160).map(|k| loud(k * 160)).collect();
            let (lo, hi) = all.iter().fold((f32::MAX, 0.0f32), |b, x| (b.0.min(*x), b.1.max(*x)));
            let q = loud(l - w / 2);
            assert!(q >= lo * 0.7 - 1.0 && q <= hi * 1.2 + 1.0, "{n}: {q} at the seam, {lo} to {hi} elsewhere");
        }
    }

    /// What an ear makes of a sound: how loud it is in each of twenty bands, every ten milliseconds, 0 for nothing .. 1 for as loud as it gets.
    fn print_of(v: &[i16], hz: f32) -> Vec<[f32; 20]> {
        let step = (hz * 0.010) as usize;
        let mut out = vec![[0.0f32; 20]; v.len() / step + 1];
        for b in 0..20 {
            let f = 55.0 * 1.335f32.powi(b as i32);
            if f > hz * 0.45 { break; }
            let g = (PI * f / hz).tan();
            let (q, mut s1, mut s2) = (0.35, 0.0f32, 0.0f32);
            let a1 = 1.0 / (1.0 + g * (g + q));
            // (what is low counts for less, as it does with us)
            let w = if f < 200.0 { (f / 200.0).powf(0.8) } else { 1.0 };
            for (i, x) in v.iter().enumerate() {
                let c = *x as f32 / 32768.0 - s2;
                let v1 = a1 * s1 + g * a1 * c;
                let v2 = s2 + g * a1 * s1 + g * g * a1 * c;
                (s1, s2) = (2.0 * v1 - s1, 2.0 * v2 - s2);
                out[i / step][b] += (v1 * q * w).powi(2) / step as f32;
            }
        }
        let top = out.iter().flatten().fold(1e-12f32, |m, x| m.max(*x));
        out.iter_mut().flatten().for_each(|x| *x = ((10.0 * (*x / top).max(1e-9).log10() + 45.0) / 45.0).max(0.0));
        out
    }
    /// How far two of them are apart: 0 the same, 1 nothing in common. What comes first counts for most.
    fn apart(a: &[[f32; 20]], b: &[[f32; 20]]) -> f32 {
        let none = [0.0f32; 20];
        let (mut d, mut all) = (0.0, 1e-6);
        for i in 0..a.len().max(b.len()) {
            let (x, y, w) = (a.get(i).unwrap_or(&none), b.get(i).unwrap_or(&none), 1.0 / (0.10 + i as f32 * 0.010).sqrt());
            for k in 0..20 { d += (x[k] - y[k]).abs() * w; all += x[k].max(y[k]) * w; }
        }
        d / all
    }
    /// With closed eyes: no two that are called something else sound alike, whatever take of them it is; and every sort of them has something in common with itself.
    #[test]
    fn one_can_tell_them_apart_with_closed_eyes() {
        let v: Vec<(&str, [Vec<[f32; 20]>; 2])> = ONCE.iter().map(|w| { let n = format!("arm.mill.{w}"); (*w, [0, 1].map(|t| print_of(&made(&n, t), RATE))) }).collect();
        let mut near = vec![];
        for (i, (n, a)) in v.iter().enumerate() {
            for (m, b) in &v[i + 1..] {
                let d = a.iter().flat_map(|x| b.iter().map(move |y| apart(x, y))).fold(9.0f32, f32::min);
                near.push((d, *n, *m));
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        eprintln!("the most alike: {:?}", &near[..12]);
        assert!(near[0].0 > 0.17, "{:?}", &near[..6]);
        let own: Vec<(f32, &str)> = v.iter().map(|(n, a)| (apart(&a[0], &a[1]), *n)).collect();
        for (d, n) in own { assert!(d < 0.72, "two of {n} are {d} apart"); }
        // what goes on is told by what it is made of
        let v: Vec<(&str, Vec<[f32; 20]>)> = ON.iter().map(|w| (*w, print_of(&made(&format!("arm.on.mill.{w}"), 1), RATE))).collect();
        let mean = |p: &[[f32; 20]]| { let mut m = [0.0f32; 40]; for q in p { for k in 0..20 { m[k] += q[k] / p.len() as f32; } } for w in p.windows(2) { for k in 0..20 { m[20 + k] += (w[1][k] - w[0][k]).abs() * 4.0 / p.len() as f32; } } m };
        let v: Vec<(&str, [f32; 40])> = v.iter().map(|(n, p)| (*n, mean(p))).collect();
        let mut near = vec![];
        for (i, (n, a)) in v.iter().enumerate() { for (m, b) in &v[i + 1..] { near.push((a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / 40.0, *n, *m)); } }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        eprintln!("the most alike of what goes on: {:?}", &near[..12]);
        assert!(near[0].0 > 0.022, "{:?}", &near[..6]);
    }

    /// How much of a sound lies between two heights, as an ear counts it.
    fn share(v: &[i16], lo: f32, hi: f32) -> f32 {
        let p = print_of(v, RATE);
        let sum = |a: f32, b: f32| p.iter().map(|q| (0..20).filter(|k| (a..b).contains(&(55.0 * 1.335f32.powi(*k as i32)))).map(|k| if q[k] > 0.0 { 10f32.powf(q[k] * 4.5) } else { 0.0 }).sum::<f32>()).sum::<f32>();
        sum(lo, hi) / sum(20.0, 20000.0)
    }
    /// People talk in there, and are understood: what is heard for hours leaves room where a voice is, and whatever has weight has it at once and does not stand about in the room.
    #[test]
    fn a_voice_is_heard_through_it() {
        for w in ["belt", "rail", "hum", "mains", "fan", "pump", "ram", "furnace", "bath", "oven", "steam", "boil", "crane", "bridge", "carrier", "magnet", "flywheel", "shafts", "choir", "heart", "strain", "murmur", "ringgear", "screws", "chainrun", "capstan", "breath", "gut"] {
            let k = share(&made(&format!("arm.on.mill.{w}"), 1), 800.0, 3900.0);
            assert!(k < 0.34, "{w} talks as well: {k}");
        }
        for w in ["press_home", "stroke", "cube_drop", "hammer", "blow", "bite", "bitebig", "door_steel", "hook_home", "magnet_off", "beat"] {
            let v = made(&format!("arm.mill.{w}"), 0);
            // (only what lies under ninety)
            let k = 1.0 - (-2.0 * PI * 90.0 / RATE).exp();
            let (mut a, mut b) = (0.0f32, 0.0f32);
            let low: Vec<f32> = v.iter().map(|x| { a += (*x as f32 - a) * k; b += (a - b) * k; b * b }).collect();
            let e: Vec<f32> = low.chunks(640).map(|c| c.iter().sum::<f32>()).collect();
            let i = (0..e.len()).max_by(|a, b| e[*a].total_cmp(&e[*b])).expect("something");
            let long = e[i..].iter().position(|x| *x < e[i] * 0.01).unwrap_or(e.len() - i) as f32 * 0.02;
            assert!(long < 0.70, "{w} booms for {long} seconds");
            let all: f32 = v.iter().map(|x| (*x as f32).powi(2)).sum();
            assert!(low.iter().sum::<f32>() > all * 0.10, "{w} has no weight");
        }
    }

    /// The heart, the presses and the music keep the same time, and the machines are built to it.
    #[test]
    fn the_whole_house_keeps_one_time() {
        assert_eq!(going::BEAT, bloom_mill::score::BEAT);
        for w in ["heart", "jaws", "rail", "bridge", "steamwait", "flywheel", "cams", "pendulum"] {
            let beats = made(&format!("arm.on.mill.{w}"), 0).len() as f32 / RATE / going::BEAT;
            assert!((beats - beats.round()).abs() < 0.001, "{w} lasts {beats} beats");
        }
        let beats = tune(5).len() as f32 / RATE / going::BEAT;
        assert!((beats - 32.0).abs() < 0.001, "{beats}");
    }

    /// The script that plays them knows them by the same names, and none that there is not.
    #[test]
    fn the_script_knows_them_by_name() {
        let t = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../godot/scripts/mill_noise.gd")).expect("the script");
        let words: BTreeSet<&str> = ONCE.iter().chain(ON).map(|w| w.rsplit('.').next().unwrap_or(w)).chain(["far"]).collect();
        for list in ["const REACH := {", "const MOST := {", "const RUNS := {"] {
            let part = t.split(list).nth(1).and_then(|q| q.split('}').next()).unwrap_or_else(|| panic!("there is no {list}"));
            let keys: Vec<&str> = part.split('"').skip(1).step_by(2).collect();
            assert!(keys.len() > 20, "{list}: {keys:?}");
            for k in keys { assert!(words.contains(k), "{list} has {k}, and there is no such thing"); }
        }
        let far = t.split("const FAR := [").nth(1).and_then(|q| q.split(']').next()).expect("what is far");
        for k in far.split('"').skip(1).step_by(2) { assert!(FAR.contains(&format!("far.{k}").as_str()), "nobody has made far.{k}"); }
    }
}
