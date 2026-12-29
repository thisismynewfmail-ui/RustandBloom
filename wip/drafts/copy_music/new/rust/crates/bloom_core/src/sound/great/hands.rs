//! The instruments of the band, all of them built for this place and out of it: castings, bowed plate, bellows, pipes made of collars, tuning forks, a comb with pins, a barrel
//! organ, a hurdy-gurdy, wires, boilers; and for the black house glass, breath, wire and iron skins.
//!
//! [`strands`] makes one note of one of them out of what they are made of (`strands.rs`). How loud an instrument is as it is made does not matter: [`level`] brings all of
//! them to the same loudness, so that whoever writes for them writes how hard something is played, and nothing else (`hands_are_level` in the tests holds it).

use super::strands::*;

/// Who plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hand {
    // ---- struck
    /// a casting, as all of it here is cast
    Iron,
    /// an anvil: high, hard, and clean
    Anvil,
    /// deck plate
    Plate,
    /// a sheet as large as a door, struck softly: it takes its time to say everything
    Gong,
    /// a bell under a roof
    Bell,
    /// a pipe that hangs from a cord
    Chime,
    /// a tuning fork
    Fork,
    /// the comb of a musical box
    Comb,
    /// little plates of steel with felt under them
    Celesta,
    /// a row of bones
    Bone,
    /// glass, struck
    Glass,
    /// a link of a chain; a small thing of hardened steel that falls into its place
    Link,
    Tic,
    /// a clapper: two blocks of hard wood
    Clap,
    // ---- blown
    /// an open pipe
    Pipe,
    /// one with a lid on
    Stopped,
    /// steam instead of wind
    Steam,
    /// tongues of brass, and somebody treads the bellows
    Reed,
    /// a barrel organ: all its ranks, and it trembles
    Barrel,
    Brass,
    /// the hooter
    Hooter,
    /// a flute, with more breath in it than note
    Flute,
    /// a shell, or a horn of iron without valves
    Conch,
    /// a comb and paper
    Paper,
    // ---- bowed
    /// many of them
    Bow,
    /// one
    Lone,
    /// a rail, a rod: thin and high, and it grates
    Rail,
    /// a plate that is bowed at its edge
    Saw,
    /// a wheel that turns against wires, and one of them rattles
    Gurdy,
    /// a wet finger on the rim of a glass
    Rim,
    // ---- plucked
    /// a harp of wire
    Wire,
    /// a long neck, and the wire rattles on it
    Neck,
    /// short, with a thumb on it
    Pizz,
    /// a piano nobody has tuned, with a felt between the hammers and the strings
    Upright,
    // ---- beaten
    /// the end of a boiler
    Boiler,
    /// a great drum with felt round the stick
    Felt,
    /// a drum of iron and hide, with all one has
    Hide,
    /// a tin, a barrel, a lid
    Tin,
    /// a chain laid on a skin
    Snare,
    // ---- air
    /// steam that is let off
    Vent,
    /// a bellows, in or out
    Bellows,
    /// somebody breathes
    Breath,
    /// a brush, or paper
    Brush,
    /// the edge of a cymbal, or of a saw blade
    Edge,
    // ---- the house
    /// what the current hums
    Hum,
    /// the great heart, on the beat; and the knock of it through the ground
    Heart,
    Knock,
    /// the escapement of a clock
    Tick,
    /// a switch in the rails goes over
    Switch,
    /// the bell of a till
    Till,
}
use Hand::*;

/// Has it a note at all, or is it a noise?
pub fn pitched(h: Hand) -> bool {
    !matches!(h, Gong | Link | Tic | Clap | Snare | Vent | Bellows | Breath | Brush | Edge | Heart | Knock | Tick | Switch | Tin | Hum)
}

/// One note, as it is asked for.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    /// turns a second, and where it goes from there (the same: it stays)
    pub hz: f32,
    pub to: f32,
    /// seconds until whoever plays lets go
    pub secs: f32,
    /// 1 is as loud as one would play it
    pub loud: f32,
    /// -1 left .. 1 right
    pub side: f32,
    /// what else there is to say to that instrument: 0 .. 1, .5 as usual
    pub how: f32,
    pub seed: u64,
}

/// Semitones over the lowest note of it at which a casting of the house rings: every one of them, whatever its size (1 : 1.414 : 1.888 : 2.67 ..). A tritone, and a fourth on that.
pub const CASTING: [f32; 8] = [0.0, 6.0, 11.0, 17.0, 22.0, 27.0, 32.0, 37.0];

fn up(st: f32) -> f32 {
    2f32.powf(st / 12.0)
}

/// Something struck: (so many times its note, how loud, how long), each of its notes twice, a hair apart, and round about.
fn struck(q: &Play, v: &[(f32, f32, f32)], long: f32, soft: f32, apart: f32, wide: f32, hand: Option<(f32, f32)>, comes: f32) -> Strand {
    let mut d = Hiss::new(q.seed ^ 0x57);
    let mut r = vec![];
    // (what is struck harder has more of the high ones)
    let hard = 0.55 + 0.45 * q.loud.min(1.4);
    for (i, (k, w, f)) in v.iter().enumerate() {
        let w = w * hard.powf(i as f32 * 0.55);
        let by = d.range(0.4, 1.0) * apart;
        let side = (q.side + wide * d.next()).clamp(-1.0, 1.0);
        for (s, g) in [(-1.0, 0.58), (1.0, 0.42)] {
            r.push(Ring { hz: q.hz * k * up(s * by * 0.01), loud: w * g * q.loud, fall: f * long * if s > 0.0 { 0.9 } else { 1.0 }, side: (side + s * wide * 0.3).clamp(-1.0, 1.0), comes: comes * (i as f32 * 0.35).min(2.5) });
        }
    }
    Strand::Rings(Rings::new(&r, soft, hand, q.seed))
}
/// A moment of noise.
fn tear(q: &Play, f0: f32, f1: f32, w: f32, att: f32, fall: f32, loud: f32) -> Strand {
    let g = loud * q.loud;
    Strand::Air(Box::new(Air::new(Line::of(&[(0.0, f0), (att + fall * 2.0, f1)]), w, Line::of(&[(0.0, 0.0), (att, g), (att + fall, g * 0.34), (att + fall * 2.2, g * 0.09), (att + fall * 4.0, 0.0)]), q.side, 0.3, None, q.seed ^ 0x7EA)))
}
/// How a held note comes and goes: so soon there, so soon gone; and on the way from so much of it to so much.
fn held(q: &Play, comes: f32, goes: f32, from: f32, to: f32) -> Line {
    let long = q.secs.max(comes + 0.02);
    let g = q.loud;
    Line::of(&[(0.0, 0.0), (comes * 0.5, 0.6 * from * g), (comes, from * g), (long, to * g), (long + goes * 0.35, to * g * 0.36), (long + goes, 0.0)])
}
struct Blown {
    comes: f32,
    goes: f32,
    /// it begins so many semitones beside the note, and is there after so many seconds
    slips: (f32, f32),
    sway: (f32, f32, f32),
    swell: (f32, f32),
    loose: f32,
    from_to: (f32, f32),
    sharp: bool,
}
const PLAIN: Blown = Blown { comes: 0.05, goes: 0.08, slips: (0.0, 0.0), sway: (5.2, 0.0, 0.0), swell: (1.0, 0.0), loose: 2.0, from_to: (1.0, 1.0), sharp: false };
/// A held note of those players, with a soft wave and a hard one.
fn tone(q: &Play, b: &Blown, who: &[Beside], open: Line, soft: impl Fn(usize, f32) -> f32, hard: impl Fn(usize, f32) -> f32) -> Strand {
    let hz0 = q.hz * up(b.slips.0);
    let hz = if q.to != q.hz { Line::of(&[(0.0, hz0), (b.slips.1.max(0.01), q.hz), (q.secs * 0.35 + b.slips.1, q.hz), (q.secs.max(0.1), q.to)]) } else { Line::of(&[(0.0, hz0), (b.slips.1 * 0.5 + 0.005, hz0 + (q.hz - hz0) * 0.8), (b.slips.1 + 0.01, q.hz)]) };
    let top = q.hz.max(q.to);
    let h = Held { soft: wave(top, q.seed, b.sharp, soft), hard: wave(top, q.seed, b.sharp, hard), hz, loud: held(q, b.comes, b.goes, b.from_to.0, b.from_to.1), open, sway: b.sway, swell: b.swell, loose: b.loose, grille: None };
    Strand::Tone(Box::new(Tone::new(h, who, q.seed)))
}
/// Where something rings that has a body: a hump round each of these, so wide, so high.
fn body(hz: f32, v: &[(f32, f32, f32)]) -> f32 {
    v.iter().map(|(f, w, g)| { let u = (hz / f).ln() / w; g * (-u * u).exp() }).sum()
}
/// Breath that goes with a note: a band round so many times it.
fn breath(q: &Play, k: f32, w: f32, g: f32, comes: f32, goes: f32) -> Strand {
    Strand::Air(Box::new(Air::new(Line::of(&[(0.0, q.hz * k), (q.secs, q.to * k)]), w, held(&Play { loud: q.loud * g, ..*q }, comes, goes, 1.0, 1.0), q.side, 0.5, None, q.seed ^ 0xB3)))
}

/// What a note of an instrument is made of.
pub fn strands(h: Hand, q: &Play) -> Vec<Strand> {
    let (f, how, secs) = (q.hz, q.how, q.secs);
    // (what is small is over sooner)
    let small = (220.0 / f).powf(0.35).clamp(0.35, 2.0);
    let q = &Play { loud: q.loud * level(h), ..*q };
    match h {
        // ------------------------------------------------------------- struck
        Iron => {
            let w = [1.0, 0.80, 0.72, 0.66, 0.56, 0.46, 0.36, 0.28];
            let t = [0.150, 0.125, 0.105, 0.085, 0.066, 0.050, 0.038, 0.028];
            let v: Vec<_> = CASTING.iter().enumerate().map(|(i, s)| (up(*s), w[i] * if i == 0 { 1.0 } else { 0.30 + 1.0 * how }, t[i])).collect();
            // (and what is struck with: a tool of steel, that rings much higher and is over at once)
            let tool = Play { hz: (f * 9.0).clamp(900.0, 2600.0), loud: q.loud * (0.16 + 0.16 * how), ..*q };
            vec![struck(q, &v, 5.0 * small * (0.4 + 1.2 * how), 0.0008, 3.0, 0.5, None, 0.0), struck(&tool, &[(1.0, 1.0, 0.09), (1.51, 0.7, 0.07), (2.756, 0.6, 0.045), (4.07, 0.4, 0.025)], 1.0 + how, 0.0002, 5.0, 0.6, None, 0.0), tear(q, 3200.0, 1100.0, 0.9, 0.0002, 0.006, 0.60), tear(q, f * 3.0, f * 2.0, 0.7, 0.0006, 0.012, 0.35)]
        }
        Anvil => vec![struck(q, &[(1.0, 0.9, 0.34), (2.756, 0.8, 0.30), (5.404, 0.5, 0.18), (8.933, 0.3, 0.09), (13.34, 0.16, 0.05)], 1.1 + 1.6 * how, 0.0004, 2.0, 0.35, None, 0.0), tear(q, 6200.0, 3000.0, 0.8, 0.0001, 0.0022, 0.7)],
        Plate => vec![struck(q, &[(1.0, 0.8, 0.42), (1.83, 1.0, 0.34), (3.17, 0.8, 0.26), (3.22, 0.6, 0.25), (4.0, 0.6, 0.22), (5.17, 0.5, 0.17), (5.39, 0.45, 0.16), (6.78, 0.36, 0.12), (7.61, 0.30, 0.10), (9.4, 0.22, 0.08), (11.6, 0.16, 0.06)], 0.6 + 2.4 * how, 0.0010, 6.0, 0.8, None, 0.0), tear(q, 3000.0, 1200.0, 1.0, 0.0002, 0.006, 0.5)],
        Gong => {
            // (sixteen notes that have nothing to do with one another, and the high ones come last)
            let mut d = Hiss::new(0x6096 ^ (f as u64));
            let v: Vec<_> = (0..16).map(|i| { let k = 1.0 + i as f32 * 0.62 + d.range(-0.2, 0.2); (k, 1.0 / (1.0 + 0.16 * i as f32), 1.15 / (1.0 + 0.11 * i as f32)) }).collect();
            vec![struck(q, &v, (0.8 + 1.1 * how) * small, 0.008, 8.0, 0.9, None, 0.10 + 0.5 * how)]
        }
        Bell => vec![struck(q, &[(0.5, 0.55, 2.0), (1.0, 0.8, 1.6), (1.189, 0.62, 1.4), (1.5, 0.30, 1.0), (2.0, 1.0, 1.25), (2.52, 0.34, 0.65), (2.67, 0.34, 0.60), (3.0, 0.42, 0.55), (4.03, 0.40, 0.36), (5.4, 0.22, 0.20), (6.8, 0.12, 0.12)], (0.6 + 0.8 * how) * small, 0.0012, 1.6, 0.35, None, 0.0), tear(q, 2400.0, 1400.0, 0.7, 0.0002, 0.005, 0.30)],
        Chime => vec![struck(q, &[(0.617, 0.18, 1.2), (1.21, 0.22, 1.2), (2.0, 1.0, 1.5), (2.985, 0.75, 1.1), (4.17, 0.45, 0.7), (5.55, 0.24, 0.4), (7.1, 0.12, 0.25)], (0.7 + 1.0 * how) * small, 0.0010, 1.2, 0.3, Some((secs, 0.30)), 0.0), tear(q, 3400.0, 2000.0, 0.8, 0.0002, 0.003, 0.25)],
        Fork => vec![struck(q, &[(1.0, 1.0, 1.9), (6.27, 0.16 * (0.4 + how), 0.09), (17.5, 0.05, 0.03)], small.min(1.4), 0.004, 0.9, 0.25, Some((secs, 0.45)), 0.0)],
        Comb => vec![struck(q, &[(1.0, 1.0, 0.55), (2.01, 0.10, 0.25), (6.27, 0.34, 0.12), (17.5, 0.14, 0.035)], small * 1.3, 0.0005, 0.8, 0.25, None, 0.0), tear(q, 5200.0, 3200.0, 0.8, 0.0002, 0.0016, 0.34)],
        Celesta => vec![struck(q, &[(1.0, 1.0, 0.70), (2.0, 0.16, 0.34), (4.0, 0.30, 0.16), (9.2, 0.10, 0.06)], small * (0.6 + how), 0.0012, 1.0, 0.3, Some((secs + 0.3, 0.20)), 0.0), tear(q, 1900.0, 1200.0, 0.8, 0.0003, 0.003, 0.18)],
        Bone => vec![struck(q, &[(1.0, 1.0, 0.085), (3.0, 0.55, 0.042), (6.8, 0.26, 0.020), (10.4, 0.12, 0.010)], small * (0.5 + how), 0.0005, 1.0, 0.15, None, 0.0), tear(q, 1700.0, 800.0, 0.7, 0.0002, 0.0045, 0.55)],
        Glass => vec![struck(q, &[(1.0, 1.0, 0.95), (2.32, 0.55, 0.60), (4.25, 0.34, 0.36), (6.63, 0.20, 0.20), (9.38, 0.12, 0.12)], small * (0.5 + how), 0.0006, 2.2, 0.5, None, 0.0), tear(q, 7000.0, 5000.0, 0.8, 0.0001, 0.0012, 0.20)],
        Link => vec![struck(q, &[(1.0, 1.0, 0.055), (1.53, 0.8, 0.045), (2.41, 0.6, 0.032), (3.86, 0.4, 0.020), (5.3, 0.25, 0.013)], 0.7 + how, 0.0003, 8.0, 0.4, None, 0.0), tear(q, 4800.0, 2600.0, 0.8, 0.0001, 0.002, 0.5)],
        Tic => vec![struck(q, &[(1.0, 0.9, 0.020), (2.756, 0.7, 0.014), (5.404, 0.45, 0.009)], 0.8 + how, 0.0001, 2.0, 0.2, None, 0.0), tear(q, 5400.0, 3000.0, 0.9, 0.0001, 0.0014, 1.0)],
        Clap => vec![struck(q, &[(1.0, 1.0, 0.030), (2.57, 0.55, 0.014), (4.64, 0.3, 0.008)], 0.9 + how, 0.0001, 3.0, 0.2, None, 0.0), tear(q, 2600.0, 1500.0, 0.9, 0.0001, 0.003, 1.1)],

        // ------------------------------------------------------------- blown
        Pipe => vec![
            tone(q, &Blown { comes: 0.055 + 0.05 * small, goes: 0.10, slips: (-0.25, 0.07), loose: 1.4, sway: (0.9, 2.0, 0.0), ..PLAIN }, &[(0.0, q.side - 0.18, 0.72), (3.5, q.side + 0.18, 0.46)], Line::flat(how), |k, _| [0.0, 1.0, 0.36, 0.13, 0.06, 0.025, 0.012][k.min(6)] * (k < 7) as i32 as f32, |k, _| 1.0 / (k as f32).powf(1.25) * (k < 13) as i32 as f32),
            breath(q, 2.1, 1.2, 0.055, 0.06, 0.08), tear(q, f * 4.2, f * 3.0, 0.45, 0.010, 0.030, 0.10),
        ],
        Stopped => vec![
            tone(q, &Blown { comes: 0.07, goes: 0.12, slips: (-0.3, 0.08), loose: 1.6, sway: (4.6, 4.0, 0.6), ..PLAIN }, &[(0.0, q.side, 1.0)], Line::flat(how), |k, _| match k { 1 => 1.0, 2 => 0.03, 3 => 0.09, 5 => 0.025, _ => 0.0 }, |k, _| match k { 1 => 1.0, 2 => 0.10, 3 => 0.30, 4 => 0.05, 5 => 0.12, 7 => 0.05, _ => 0.0 }),
            breath(q, 3.0, 0.9, 0.050, 0.05, 0.08), tear(q, f * 5.0, f * 3.0, 0.5, 0.008, 0.024, 0.12),
        ],
        Steam => vec![
            tone(q, &Blown { comes: 0.09, goes: 0.16, slips: (-0.9, 0.16), loose: 9.0, sway: (3.7, 7.0, 0.2), ..PLAIN }, &[(-4.0, q.side - 0.25, 0.6), (6.0, q.side + 0.25, 0.5)], Line::flat(0.3 + 0.5 * how), |k, _| [0.0, 1.0, 0.45, 0.10, 0.06][k.min(4)] * (k < 5) as i32 as f32, |k, _| [0.0, 1.0, 0.75, 0.40, 0.25, 0.14, 0.08, 0.05][k.min(7)] * (k < 8) as i32 as f32),
            breath(q, 2.0, 0.8, 0.20, 0.04, 0.22), breath(q, (4200.0 / f).max(3.0), 0.8, 0.10, 0.03, 0.30),
        ],
        Reed => {
            let hump = |hz: f32| 0.35 + body(hz, &[(420.0, 0.5, 0.9), (1450.0, 0.45, 0.75), (2700.0, 0.35, 0.35)]);
            vec![tone(q, &Blown { comes: 0.07 + 0.05 * small, goes: 0.13, loose: 1.2, from_to: (0.92, 1.0), ..PLAIN }, &[(-3.0, q.side - 0.2, 0.6), (4.0, q.side + 0.2, 0.5)], Line::of(&[(0.0, how * 0.4), (0.25, how)]), move |k, hz| hump(hz) / (k as f32).powf(1.5), move |k, hz| hump(hz) / (k as f32).powf(0.72)), breath(q, 3.0, 1.4, 0.022, 0.05, 0.10)]
        }
        Barrel => {
            // (a fundamental, its octave, a twelfth, a seventeenth; and all of it trembles together, for there is only one bellows)
            let rank = |k: usize| match k { 1 => 1.0, 2 => 0.85, 3 => 0.30, 4 => 0.55, 5 => 0.12, 6 => 0.16, 8 => 0.26, 12 => 0.06, _ => 0.02 / k as f32 };
            vec![tone(q, &Blown { comes: 0.022, goes: 0.05, slips: (-0.35, 0.05), sway: (5.6, 9.0, 0.0), swell: (5.6, 0.16 + 0.14 * how), loose: 4.0, ..PLAIN }, &[(0.0, q.side - 0.22, 0.62), (7.0, q.side + 0.22, 0.5)], Line::flat(how), move |k, _| rank(k) * (k < 9) as i32 as f32, move |k, _| rank(k) + 0.22 / (k as f32).powf(0.7) * (k < 18) as i32 as f32), breath(q, 4.0, 1.2, 0.045, 0.01, 0.05), tear(q, f * 6.0, f * 4.0, 0.6, 0.004, 0.012, 0.16)]
        }
        Brass => {
            let g = (0.25 + 0.75 * how).min(1.0);
            let o = if secs > 0.6 { Line::of(&[(0.0, 0.0), (0.06, 0.95 * g), (0.22, 0.55 * g), (secs * 0.75, 0.70 * g), (secs, 0.45 * g), (secs + 0.2, 0.0)]) } else { Line::of(&[(0.0, 0.0), (0.05, g), (secs, 0.5 * g), (secs + 0.15, 0.0)]) };
            let bell = |hz: f32| 0.30 + body(hz, &[(520.0, 0.75, 1.0), (1500.0, 0.6, 0.45)]);
            vec![tone(q, &Blown { comes: 0.055 + 0.03 * small, goes: 0.12, slips: (-0.45, 0.07), sway: (4.8, 5.0, 0.8), loose: 4.5, from_to: (1.0, 0.86), sharp: true, ..PLAIN }, &[(-5.0, q.side - 0.35, 0.5), (0.0, q.side, 0.55), (6.0, q.side + 0.35, 0.5)], o, move |k, hz| bell(hz) / (k as f32).powf(2.1), move |k, hz| bell(hz) / (k as f32).powf(0.62)), breath(q, 2.5, 1.0, 0.012, 0.02, 0.05)]
        }
        Hooter => vec![
            tone(&Play { to: q.hz, ..*q }, &Blown { comes: 0.45, goes: 0.75, slips: (-3.6, 0.65), loose: 7.0, sway: (2.6, 6.0, 0.8), ..PLAIN }, &[(-7.0, q.side - 0.4, 0.5), (0.0, q.side, 0.5), (8.0, q.side + 0.4, 0.5)], Line::of(&[(0.0, 0.1), (0.8, 0.5 + 0.5 * how), (secs, 0.4 + 0.5 * how), (secs + 0.6, 0.0)]), |k, _| [0.0, 1.0, 0.5, 0.2, 0.1][k.min(4)] * (k < 5) as i32 as f32, |k, hz| (0.4 + body(hz, &[(480.0, 0.7, 0.9), (1100.0, 0.5, 0.5)])) / (k as f32).powf(0.8) * (k < 22) as i32 as f32),
            breath(q, 2.0, 0.9, 0.16, 0.25, 0.8), breath(q, (3800.0 / f).max(3.0), 0.9, 0.06, 0.15, 1.0),
        ],
        Flute => {
            let s = held(&Play { loud: q.loud * (0.16 + 0.30 * how), ..*q }, 0.025, 0.20, 1.0, 0.55);
            vec![
                tone(q, &Blown { comes: 0.10, goes: 0.22, slips: (-0.9, 0.13), sway: (4.4, 22.0, secs * 0.35 + 0.2), swell: (4.4, 0.22), loose: 6.0, from_to: (0.85, 0.7), ..PLAIN }, &[(0.0, q.side, 1.0)], Line::of(&[(0.0, 0.8), (0.12, 0.35), (secs, 0.15 + 0.5 * how)]), |k, _| [0.0, 1.0, 0.20, 0.06, 0.02][k.min(4)] * (k < 5) as i32 as f32, |k, _| [0.0, 1.0, 0.55, 0.30, 0.18, 0.10, 0.06][k.min(6)] * (k < 7) as i32 as f32),
                Strand::Air(Box::new(Air::new(Line::of(&[(0.0, f * 1.6), (0.12, f * 1.02), (secs, q.to * 1.02)]), 0.30, s, q.side, 0.25, None, q.seed ^ 0xF1))),
                breath(q, 3.3, 1.0, 0.16 + 0.14 * how, 0.03, 0.25), tear(q, 2600.0, 1500.0, 0.8, 0.012, 0.035, 0.28),
            ]
        }
        Conch => {
            let bell = |hz: f32| 0.25 + body(hz, &[(360.0, 0.6, 1.0), (900.0, 0.5, 0.3)]);
            vec![tone(q, &Blown { comes: 0.32, goes: 0.45, slips: (-2.2, 0.40), sway: (3.2, 9.0, 0.6), loose: 7.0, from_to: (1.0, 0.8), sharp: true, ..PLAIN }, &[(-6.0, q.side - 0.25, 0.6), (5.0, q.side + 0.25, 0.5)], Line::of(&[(0.0, 0.0), (0.4, 0.30 + 0.5 * how), (secs, 0.2)]), move |k, hz| bell(hz) / (k as f32).powf(2.2), move |k, hz| bell(hz) / (k as f32).powf(0.9)), breath(q, 1.5, 1.1, 0.06, 0.15, 0.4)]
        }
        Paper => {
            let nose = |hz: f32| 0.12 + body(hz, &[(1050.0, 0.40, 1.0), (2300.0, 0.30, 0.9), (3600.0, 0.25, 0.45)]);
            vec![tone(q, &Blown { comes: 0.03, goes: 0.05, slips: (-0.6, 0.06), sway: (6.1, 14.0, 0.25), swell: (29.0, 0.35), loose: 8.0, sharp: true, ..PLAIN }, &[(0.0, q.side, 1.0)], Line::flat(0.4 + 0.6 * how), move |k, hz| nose(hz) / (k as f32).powf(0.9), move |k, hz| nose(hz) / (k as f32).powf(0.35)), breath(q, 6.0, 1.4, 0.10, 0.02, 0.04)]
        }

        // ------------------------------------------------------------- bowed
        Bow => {
            let wood = |hz: f32| 0.30 + body(hz, &[(290.0, 0.25, 0.8), (460.0, 0.22, 0.9), (720.0, 0.25, 0.7), (1200.0, 0.35, 0.6), (2600.0, 0.45, 0.8)]);
            let comes = (0.10 + 0.30 * (1.0 - how)).min(secs * 0.6);
            vec![tone(q, &Blown { comes, goes: 0.24, sway: (5.3, 11.0, 0.35), loose: 7.0, from_to: (0.8, 1.0), ..PLAIN }, &[(-8.0, q.side - 0.6, 0.45), (-2.5, q.side - 0.2, 0.45), (3.5, q.side + 0.25, 0.45), (9.0, q.side + 0.6, 0.45)], Line::of(&[(0.0, 0.2), (comes, 0.25 + 0.6 * how), (secs, 0.25 + 0.6 * how)]), move |k, hz| wood(hz) / (k as f32).powf(1.45), move |k, hz| wood(hz) / (k as f32).powf(0.88)), breath(q, (3100.0 / f).max(2.0), 1.1, 0.016, comes, 0.2)]
        }
        Lone => {
            let wood = |hz: f32| 0.22 + body(hz, &[(270.0, 0.16, 0.9), (455.0, 0.16, 1.0), (560.0, 0.12, 0.6), (980.0, 0.25, 0.6), (2500.0, 0.40, 0.9)]);
            let comes = (0.09 + 0.16 * (1.0 - how)).min(secs * 0.5);
            vec![tone(q, &Blown { comes, goes: 0.18, slips: (-0.35, 0.09), sway: (5.6, 19.0, 0.22), loose: 5.0, from_to: (0.75, 0.9), ..PLAIN }, &[(0.0, q.side, 1.0)], Line::of(&[(0.0, 0.3), (comes, 0.3 + 0.6 * how), (secs * 0.6, 0.45 + 0.5 * how), (secs, 0.3)]), move |k, hz| wood(hz) / (k as f32).powf(1.35), move |k, hz| wood(hz) / (k as f32).powf(0.8)), breath(q, (2700.0 / f).max(2.0), 1.0, 0.035, comes * 0.5, 0.1)]
        }
        Rail => {
            let comes = (secs * 0.45).clamp(0.2, 5.0);
            vec![tone(q, &Blown { comes, goes: 0.5, sway: (0.7, 13.0, 0.0), swell: (3.1, 0.30), loose: 16.0, from_to: (1.0, 1.0), ..PLAIN }, &[(-11.0, q.side - 0.5, 0.5), (2.0, q.side, 0.5), (14.0, q.side + 0.5, 0.45)], Line::flat(how), |k, _| [0.0, 1.0, 0.16, 0.07][k.min(3)] * (k < 4) as i32 as f32, |k, _| 0.9 / (k as f32).powf(1.1) * (k < 9) as i32 as f32), breath(q, 2.76, 0.10, 0.08, comes, 0.5), breath(q, (5200.0 / f).max(3.0), 0.7, 0.018 + 0.03 * how, comes, 0.3)]
        }
        Saw => {
            let r: Vec<Ring> = [(1.0, 0.9, 0.5), (1.83, 1.0, 0.45), (3.17, 0.8, 0.36), (4.0, 0.55, 0.3), (5.17, 0.45, 0.24), (6.78, 0.3, 0.18), (7.61, 0.26, 0.15), (9.4, 0.18, 0.12)].iter().enumerate().map(|(i, (k, w, t))| Ring { hz: f * k, loud: *w, fall: *t, side: (q.side + 0.7 * [-0.8, 0.6, -0.3, 0.9, 0.1, -0.9, 0.4, -0.1][i]).clamp(-1.0, 1.0), comes: 0.0 }).collect();
            let comes = (secs * 0.6).clamp(0.05, 6.0);
            vec![Strand::Rub(Box::new(Rub::new(Line::of(&[(0.0, f * 0.5), (secs, q.to * 0.5)]), Line::of(&[(0.0, 0.0), (comes * 0.6, q.loud * 0.35), (comes, q.loud), (secs, q.loud * 0.8), (secs + 0.3, 0.0)]), 0.10 + 0.5 * how, 0.12 + 0.25 * how, &r, q.seed)))]
        }
        Gurdy => {
            let box_ = |hz: f32| 0.28 + body(hz, &[(380.0, 0.3, 0.8), (900.0, 0.35, 0.9), (2100.0, 0.4, 0.9)]);
            // (the wheel is not quite round, and a wire on a loose bridge says so)
            vec![tone(q, &Blown { comes: 0.05, goes: 0.10, sway: (5.0, 6.0, 0.4), swell: (1.72, 0.16), loose: 3.0, ..PLAIN }, &[(0.0, q.side - 0.1, 0.75), (5.0, q.side + 0.15, 0.4)], Line::flat(0.35 + 0.5 * how), move |k, hz| box_(hz) / (k as f32).powf(1.2), move |k, hz| box_(hz) / (k as f32).powf(0.6)), breath(q, (3400.0 / f).max(2.0), 0.9, 0.05, 0.04, 0.08)]
        }
        Rim => {
            let comes = (secs * 0.4).clamp(0.12, 1.6);
            vec![tone(q, &Blown { comes, goes: 0.9, sway: (0.8, 4.0, 0.0), swell: (4.3 + how, 0.10 + 0.25 * how), loose: 2.5, from_to: (1.0, 0.9), ..PLAIN }, &[(-2.5, q.side - 0.35, 0.6), (3.0, q.side + 0.35, 0.55)], Line::flat(how), |k, _| [0.0, 1.0, 0.05, 0.03][k.min(3)] * (k < 4) as i32 as f32, |k, _| [0.0, 1.0, 0.20, 0.12, 0.05, 0.03][k.min(5)] * (k < 6) as i32 as f32), breath(q, 1.0, 0.05, 0.05, comes, 0.6), breath(q, 4.2, 0.4, 0.012, comes, 0.4)]
        }

        // ------------------------------------------------------------- plucked
        Wire => vec![Strand::Wire(super::strands::Wire::new(f, 3.6 * small, 0.42 + 0.4 * how, 0.21, 0.0, q.loud, q.side, (secs < 1.9).then_some(secs + 0.6), q.seed)), tear(q, 2600.0, 1500.0, 0.7, 0.0002, 0.0025, 0.10)],
        Neck => vec![Strand::Wire(super::strands::Wire::new(f, 1.7 * small, 0.66 + 0.3 * how, 0.09, 0.9 + how, q.loud, q.side, Some(secs + 0.25), q.seed)), tear(q, 1500.0, 700.0, 0.8, 0.0002, 0.0060, 0.40), struck(&Play { hz: 330.0, ..*q }, &[(1.0, 0.30, 0.03), (2.3, 0.2, 0.02)], 1.0, 0.0004, 3.0, 0.2, None, 0.0)],
        Pizz => vec![Strand::Wire(super::strands::Wire::new(f, 0.62 * small, 0.30 + 0.4 * how, 0.26, 0.0, q.loud, q.side - 0.12, Some(secs.min(0.30) + 0.12), q.seed)), Strand::Wire(super::strands::Wire::new(f * 1.0018, 0.55 * small, 0.30 + 0.4 * how, 0.22, 0.0, q.loud * 0.6, q.side + 0.25, Some(secs.min(0.30) + 0.12), q.seed ^ 5)), tear(q, 900.0, 500.0, 0.8, 0.0004, 0.006, 0.16)],
        Upright => {
            // (three strings to a note, and no two of them agree)
            let v: Vec<(f32, f32, f32)> = (1..=9).map(|k| { let k = k as f32; (k * (1.0 + 0.00042 * k * k).sqrt(), (1.0 / k.powf(1.25)) * (0.55 + 0.45 * (k * 0.37 * std::f32::consts::PI).sin().abs()), 1.25 / k.powf(0.75)) }).collect();
            vec![struck(q, &v, small * 0.9, 0.0022, 7.0 + 5.0 * how, 0.22, Some((secs + 0.05, 0.12)), 0.0), tear(q, 480.0, 260.0, 0.8, 0.0010, 0.012, 0.30)]
        }

        // ------------------------------------------------------------- beaten
        Boiler => vec![
            Strand::Skin(Skin::new(f, &[(1.0, 1.0, 0.34), (1.51, 0.55, 0.22), (1.98, 0.40, 0.16), (2.44, 0.25, 0.11), (2.92, 0.16, 0.08)], (0.45, 0.030), 0.0012, q.loud, q.side)),
            struck(&Play { hz: f * 3.3, loud: q.loud * (0.10 + 0.25 * how), ..*q }, &[(1.0, 1.0, 0.16), (1.414, 0.8, 0.12), (1.888, 0.6, 0.09), (2.67, 0.5, 0.06), (3.51, 0.3, 0.04)], 1.6, 0.0016, 4.0, 0.6, None, 0.0),
            tear(q, 1300.0, 320.0, 1.0, 0.0006, 0.016, 0.75), tear(q, 2900.0, 1700.0, 1.0, 0.0002, 0.006, 0.55),
        ],
        Felt => vec![Strand::Skin(Skin::new(f, &[(1.0, 1.0, 0.42), (1.59, 0.35, 0.22), (2.14, 0.18, 0.14)], (0.28, 0.05), 0.0035, q.loud, q.side)), tear(q, 260.0, 120.0, 0.9, 0.003, 0.030, 0.35), tear(q, 1100.0, 600.0, 0.9, 0.002, 0.012, 0.16)],
        Hide => vec![
            Strand::Skin(Skin::new(f, &[(1.0, 1.0, 0.36), (1.59, 0.62, 0.24), (2.14, 0.40, 0.17), (2.30, 0.28, 0.15), (2.92, 0.20, 0.10), (3.6, 0.12, 0.07)], (0.65, 0.022), 0.0008, q.loud, q.side)),
            tear(q, 900.0, 300.0, 1.1, 0.0003, 0.010 + 0.01 * how, 1.05), tear(q, 3300.0, 1700.0, 1.0, 0.0002, 0.005, 0.60 * (0.3 + how)),
        ],
        Tin => vec![struck(q, &[(1.0, 0.9, 0.09), (1.27, 0.8, 0.085), (1.59, 0.9, 0.08), (2.14, 0.75, 0.07), (2.65, 0.7, 0.06), (3.5, 0.6, 0.05), (4.1, 0.5, 0.045), (5.3, 0.42, 0.036), (6.9, 0.3, 0.028)], 0.5 + 1.2 * how, 0.0006, 6.0, 0.3, None, 0.0), tear(q, 2200.0, 1000.0, 1.0, 0.0002, 0.008, 0.6)],
        Snare => vec![Strand::Skin(Skin::new(f, &[(1.0, 0.8, 0.07), (1.6, 0.5, 0.05), (2.3, 0.3, 0.04)], (0.35, 0.012), 0.0006, q.loud * 0.7, q.side)), tear(q, 3400.0, 2300.0, 1.4, 0.0006, 0.030 + 0.09 * how, 0.8)],

        // ------------------------------------------------------------- air
        Vent => {
            let c = (secs * 0.12).clamp(0.01, 0.5);
            let g = q.loud;
            vec![
                Strand::Air(Box::new(Air::new(Line::of(&[(0.0, 5200.0), (c, 7400.0), (secs, 4300.0)]), 0.9, Line::of(&[(0.0, 0.0), (c, g * 0.8), (secs * 0.4, g * 0.42), (secs, 0.0)]), q.side - 0.2, 0.8, None, q.seed))),
                Strand::Air(Box::new(Air::new(Line::of(&[(0.0, 900.0 + 900.0 * how), (secs, 480.0)]), 1.1, Line::of(&[(0.0, 0.0), (c, g), (secs * 0.35, g * 0.40), (secs, 0.0)]), q.side + 0.2, 0.7, None, q.seed ^ 3))),
            ]
        }
        Bellows => {
            let g = q.loud;
            let (a, b) = if how < 0.5 { (260.0, 620.0) } else { (560.0, 230.0) };
            vec![Strand::Air(Box::new(Air::new(Line::of(&[(0.0, a), (secs, b)]), 0.7, Line::of(&[(0.0, 0.0), (secs * 0.4, g), (secs * 0.85, g * 0.6), (secs, 0.0)]), q.side, 0.7, None, q.seed))), Strand::Air(Box::new(Air::new(Line::of(&[(0.0, a * 5.0), (secs, b * 5.0)]), 0.6, Line::of(&[(0.0, 0.0), (secs * 0.4, g * 0.16), (secs, 0.0)]), q.side, 0.9, None, q.seed ^ 9)))]
        }
        Breath => {
            let g = q.loud;
            let k = if how < 0.5 { 1.25 } else { 0.8 };
            let m = [(620.0, 0.35, 1.0), (1500.0, 0.25, 0.6), (3100.0, 0.3, 0.35)];
            m.iter().enumerate().map(|(i, (hz, w, v))| Strand::Air(Box::new(Air::new(Line::of(&[(0.0, hz / k), (secs, hz * k)]), *w, Line::of(&[(0.0, 0.0), (secs * 0.35, g * v), (secs * 0.7, g * v * 0.7), (secs, 0.0)]), q.side, 0.2, None, q.seed ^ i as u64)))).collect()
        }
        Brush => vec![Strand::Air(Box::new(Air::new(Line::of(&[(0.0, 2600.0 + 2600.0 * how), (secs, 5200.0)]), 0.8, Line::of(&[(0.0, 0.0), (secs * 0.3, q.loud), (secs * 0.6, q.loud * 0.45), (secs, 0.0)]), q.side, 0.4, Some((38.0, 0.5, 1.0)), q.seed)))],
        Edge => {
            let v: Vec<(f32, f32, f32)> = (0..12).map(|i| (9.0 + i as f32 * 3.1 + (i * i % 7) as f32 * 0.43, 1.0 / (1.0 + 0.10 * i as f32), 0.5 / (1.0 + 0.06 * i as f32))).collect();
            let comes = if how > 0.5 { secs * 0.8 } else { 0.0 };
            if comes > 0.0 {
                // (rolled: it grows until somebody lets go)
                let g = q.loud;
                vec![Strand::Air(Box::new(Air::new(Line::of(&[(0.0, 3200.0), (secs, 7200.0)]), 0.8, Line::of(&[(0.0, 0.0), (secs * 0.6, g * 0.3), (secs, g), (secs + 0.25, g * 0.3), (secs + 1.2, 0.0)]), q.side, 0.9, Some((14.0, 0.25, 1.0)), q.seed))), Strand::Air(Box::new(Air::new(Line::of(&[(0.0, 700.0), (secs, 1500.0)]), 0.9, Line::of(&[(0.0, 0.0), (secs, g * 0.55), (secs + 0.7, 0.0)]), q.side, 0.9, None, q.seed ^ 2)))]
            } else { vec![struck(q, &v, 1.0, 0.0006, 12.0, 0.8, None, 0.0), tear(q, 7600.0, 5200.0, 1.2, 0.0004, 0.11, 0.9)] }
        }

        // ------------------------------------------------------------- the house
        Hum => {
            let c = (secs * 0.42).clamp(0.3, 7.0);
            vec![tone(q, &Blown { comes: c, goes: (secs * 0.4).clamp(0.4, 6.0), sway: (0.2, 0.7, 0.0), swell: (0.31, 0.12), loose: 1.0, ..PLAIN }, &[(-1.2, q.side - 0.3, 0.7), (1.2, q.side + 0.3, 0.6)], Line::flat(how), |k, _| (k == 1) as i32 as f32, |k, _| [0.0, 1.0, 0.30, 0.18, 0.08, 0.05][k.min(5)] * (k < 6) as i32 as f32)]
        }
        Heart => vec![
            Strand::Skin(Skin::new(39.0 * f / 94.4, &[(1.0, 1.0, 0.075), (2.0, 0.24, 0.05), (3.02, 0.10, 0.035)], (0.9, 0.030), 0.004, q.loud, q.side)),
            struck(&Play { hz: f * 1.25, loud: q.loud * 0.26, ..*q }, &[(1.0, 1.0, 0.150), (1.414, 0.75, 0.115), (1.888, 0.6, 0.09), (2.67, 0.5, 0.064), (4.73, 0.34, 0.04), (6.21, 0.22, 0.03)], 1.0, 0.0022, 3.0, 0.4, None, 0.0),
            tear(q, 420.0, 230.0, 0.8, 0.004, 0.036, 0.26),
        ],
        Knock => vec![Strand::Skin(Skin::new(36.0 * f / 94.4, &[(1.0, 1.0, 0.16), (1.7, 0.3, 0.09)], (0.35, 0.05), 0.010, q.loud, q.side)), tear(q, 120.0, 70.0, 0.9, 0.012, 0.06, 0.25)],
        Tick => vec![struck(&Play { hz: 1720.0 * if how > 0.5 { 1.0 } else { 0.82 }, ..*q }, &[(1.0, 0.8, 0.012), (2.4, 0.5, 0.007)], 1.0, 0.0001, 2.0, 0.1, None, 0.0), struck(&Play { hz: 420.0, loud: q.loud * 0.35, ..*q }, &[(1.0, 1.0, 0.026), (2.57, 0.45, 0.012)], 1.0, 0.0004, 2.0, 0.1, None, 0.0), tear(q, 4600.0, 3000.0, 0.9, 0.0001, 0.0011, 0.6)],
        Switch => vec![struck(&Play { hz: 205.0, ..*q }, &[(1.0, 1.0, 0.10), (1.414, 0.75, 0.08), (1.888, 0.6, 0.06), (2.67, 0.5, 0.05), (4.73, 0.3, 0.03)], 0.9, 0.0012, 3.0, 0.3, None, 0.0), struck(&Play { hz: 1180.0, loud: q.loud * 0.5, ..*q }, &[(1.0, 1.0, 0.06), (2.756, 0.6, 0.04), (5.4, 0.3, 0.02)], 1.0, 0.0002, 3.0, 0.3, None, 0.0), tear(q, 2600.0, 900.0, 0.9, 0.0002, 0.006, 0.6)],
        Till => vec![struck(q, &[(1.0, 1.0, 0.50), (2.756, 0.5, 0.30), (5.404, 0.25, 0.15), (8.9, 0.12, 0.07)], 1.2, 0.0002, 1.5, 0.2, None, 0.0), tear(q, 6800.0, 4200.0, 0.8, 0.0001, 0.0015, 0.35)],
    }
}

/// What each of them has to be multiplied by to be as loud as all the others when it is played at 1. (Measured: `hands` in the example `band` says it anew.)
pub fn level(h: Hand) -> f32 {
    LEVELS.iter().find(|l| l.0 == h).map_or(0.2, |l| l.1)
}
/// All there are.
pub fn all() -> impl Iterator<Item = Hand> {
    LEVELS.iter().map(|l| l.0)
}
const LEVELS: &[(Hand, f32)] = &[
    (Iron, 0.318), (Anvil, 0.300), (Plate, 0.302), (Gong, 0.333), (Bell, 0.306), (Chime, 0.383), (Fork, 0.310), (Comb, 0.344), (Celesta, 0.342),
    (Bone, 0.701), (Glass, 0.324), (Link, 0.624), (Tic, 0.683), (Clap, 0.783), (Pipe, 0.228), (Stopped, 0.273), (Steam, 0.276), (Reed, 0.294),
    (Barrel, 0.200), (Brass, 0.385), (Hooter, 0.184), (Flute, 0.336), (Conch, 0.776), (Paper, 0.194), (Bow, 0.251), (Lone, 0.392), (Rail, 0.274),
    (Saw, 0.0152), (Gurdy, 0.284), (Rim, 0.420), (Wire, 0.822), (Neck, 0.445), (Pizz, 1.038), (Upright, 0.365), (Boiler, 0.331), (Felt, 0.369),
    (Hide, 0.319), (Tin, 0.478), (Snare, 0.848), (Vent, 0.500), (Bellows, 0.626), (Breath, 0.510), (Brush, 0.888), (Edge, 0.224), (Hum, 0.261),
    (Heart, 0.520), (Knock, 0.600), (Tick, 1.001), (Switch, 0.500), (Till, 0.317),
];
