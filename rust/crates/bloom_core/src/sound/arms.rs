//! Everything one hears of weapons: reports one can tell the maker by, works that click under somebody's hands,
//! current, fire and frost, edges and boards, what a bullet does to a wall, and what people cry out when it is them.
//!
//! A name is `arm.<what>` or `cry.<what>`, with small numbers after it where there is more than one of a thing. A
//! number that is left out is nought, except for whose work it is: then it is nobody's in particular.
//!
//! | Name | Numbers |
//! |---|---|
//! | `arm.shot.<x>.<maker>.<z>` | `x` 0 a light bullet, 1 a heavy one, 2 a load of shot, 3 something that goes off again where it lands; `z` 0 a short barrel, 1 a long one, 2 muffled |
//! | `arm.far.<x>.<maker>` | the same from a few streets away. At half the rate: ask [`rate`] |
//! | `arm.ray.<harm>.<maker>.<z>` | whatever is not lead, by the number of its [`Harm`]; `z` 1 the large size |
//! | `arm.string.<z>.<maker>` | 0 a bow, 1 a crossbow |
//! | `arm.with.<load>` | what it is loaded with (`Load`), over whatever it says anyway |
//! | `arm.burst.<harm>` | something goes off over there; with no number, powder |
//! | `arm.<cue>.0.<maker>` | hands at work on it: `magout magin back forth shellin latch shut powder ram cock cellout cellin crank nock slap dry dead draw unsheathe drop` |
//! | `arm.cut.<x>`, `arm.club.<x>` | 0 a knife, 1 a sword, 2 an axe, 3 a point, 4 teeth on a chain; 0 a cudgel, 1 an iron head, 2 a plank, flat on, 3 a bat, or the butt of something |
//! | `arm.hit.<stuff>.<x>` | a bullet arrives in `flesh wood stone metal glass water soil leaves plaster cloth`; `x` as above |
//! | `arm.stuck.<stuff>` | an arrow does |
//! | `arm.whizz.<x>` | past one's ear: 0 faster than sound, 1 slower, 2 an arrow, 3 something that glows |
//! | `arm.case.<x>.<on>` | something small comes down: 0 brass, 1 paper, 2 a magazine, 3 a cell; on 0 stone, 1 boards, 2 earth, 3 iron. `cases` is a handful |
//! | `arm.on.<what>` | goes on until told to stop: see [`ONGOING`] |
//! | `cry.<what>.<z>` | `shock burn gut lash cold choke hit cut last start`; `z` 0 a low voice, 1 a high one, 2 a child, who only ever cries out once and shortly |
//! | `arm.iron.<what>`, `cry.iron.<class>.<what>` | the same of whoever was put together and not born: see [`iron`] |
//! | `arm.mill.<what>`, `arm.on.mill.<what>` | the works, where they are taken apart again: see [`mill`] |
//!
//! And by themselves: `touch spit` (current), `whip lash crunch clash heave`, `burn freeze fizz hum sear shove sting catch` (what the rest
//! of them do to people), `skip` (off a wall and away).

pub mod iron;
pub mod mill;

use super::{Tape, RATE};
use crate::rng::{hash_str, Rng};
use crate::world::block;
use bloom_arms::{Action, Class, Harm, Maker};
use std::f32::consts::{PI, TAU};

/// What goes on for as long as somebody keeps it going: a transformer in a handle, sparks jumping the gap, a
/// capacitor filling, current through the air, a ray that is held on something, burning fuel under pressure, somebody
/// or something alight, acid at its work, a bundle of barrels turning, a bow being drawn, hot metal letting off steam;
/// what the Visitors', the Husbandry's and the old ones' things do when they are left alone; one's own ears afterwards; and
/// somebody who runs on current, for as long as somebody else's has hold of them.
pub const ONGOING: [&str; 17] = ["hum", "crackle", "whine", "arc", "beam", "wave", "jet", "burn", "fizz", "spin", "creak", "steam", "star", "wet", "stone", "ears", "seize"];

/// Does it go on until it is told to stop?
pub fn round(name: &str) -> bool {
    name.starts_with("arm.on.")
}
/// How many of its samples make a second. What comes from far away has no top to lose.
pub fn rate(name: &str) -> f32 {
    if name.starts_with("arm.far.") || name.starts_with("arm.mill.far.") { RATE / 2.0 } else { RATE }
}

/// How one of a kind is heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// what it says close by, and what is left of that a few streets away (nothing, if it does not carry)
    pub near: String,
    pub far: String,
    /// what it is instead for as long as the finger is down, if it goes too fast to be told apart
    pub on: &'static str,
    /// how high it lies among others that say the same
    pub pitch: f32,
    /// how many of its shots one may hear at once
    pub most: u8,
}
/// What a weapon says when it goes off: by its kind, whose make it is, what comes out of it, and whether something has
/// been done to keep it quiet. Nothing, for whatever is only held in the hand.
pub fn report(c: Class, m: Maker, how: Harm, hushed: bool) -> Option<Report> {
    let (x, z, pitch, most) = match c {
        Class::Pistol => (0, 0, 1.0, 3),
        Class::Revolver => (1, 0, 1.04, 2),
        Class::Smg => (0, 0, 1.10, 3),
        Class::Carbine => (0, 1, 1.0, 3),
        Class::Rifle => (1, 1, 1.0, 2),
        Class::Long => (1, 1, 0.88, 2),
        Class::Shotgun => (2, 1, 1.0, 2),
        Class::Scatter => (2, 1, 0.86, 2),
        Class::Rotary => (0, 1, 1.06, 3),
        Class::Thumper => (3, 0, 1.0, 2),
        Class::Ray => (4, 0, 1.0, 3),
        Class::Rail => (4, 1, 1.0, 2),
        Class::Arc | Class::Flamer | Class::Emitter => (4, 0, 0.9, 1),
        Class::Bow => (5, 0, 1.0, 2),
        Class::Crossbow => (5, 1, 1.0, 2),
        _ => return None,
    };
    let m = m as u8;
    let on = match (c, how) {
        (Class::Arc, _) | (Class::Emitter, Harm::Shock) => "arm.on.arc",
        (Class::Flamer, _) | (Class::Emitter, Harm::Fire) => "arm.on.jet",
        (Class::Emitter, Harm::Sonic | Harm::Force | Harm::Blast) => "arm.on.wave",
        (Class::Emitter, _) => "arm.on.beam",
        _ => "",
    };
    let (near, far) = match x {
        4 => (format!("arm.ray.{}.{m}.{z}", how as u8), String::new()),
        5 => (format!("arm.string.{z}.{m}"), String::new()),
        _ if hushed => (format!("arm.shot.{x}.{m}.2"), String::new()),
        _ => (format!("arm.shot.{x}.{m}.{z}"), format!("arm.far.{x}.{m}")),
    };
    Some(Report { near, far, on, pitch, most })
}
/// How it is heard while it is not going off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habit {
    /// how high its works click: the larger the lower
    pub size: f32,
    /// what it sounds like when somebody is struck with it
    pub blow: &'static str,
    /// what goes on when it is only held, and what while it is held back (`HUMS` in `arms_noise.gd`)
    pub rest: &'static str,
    pub held: &'static str,
}
pub fn habit(c: Class, m: Maker) -> Habit {
    let size = match c {
        Class::Pistol => 1.10, Class::Revolver => 1.02, Class::Smg => 1.04, Class::Carbine => 0.98, Class::Rifle => 0.95, Class::Long => 0.90, Class::Shotgun => 0.93, Class::Scatter => 0.86, Class::Rotary => 0.72,
        Class::Thumper => 0.80, Class::Ray => 1.15, Class::Rail => 0.85, Class::Arc => 0.92, Class::Flamer => 0.80, Class::Emitter => 0.76, Class::Crossbow => 0.92, _ => 1.0,
    };
    let blow = match c {
        Class::Knife | Class::Scalpel => "arm.cut.0", Class::Sword | Class::Curved | Class::Great => "arm.cut.1", Class::Cleaver | Class::Hatchet | Class::Bill => "arm.cut.2", Class::Spear => "arm.cut.3",
        Class::Cudgel => "arm.club.0", Class::Mace => "arm.club.1", Class::Board => "arm.club.2", Class::Sledge => "arm.crunch", Class::Whip => "arm.lash", Class::Baton | Class::Prod | Class::Stick => "arm.touch",
        // the butt of it
        _ => "arm.club.3",
    };
    let hums = c.action() == Action::Hand && c.base().harm == Harm::Shock;
    let rest = match m { _ if hums => "hum", Maker::Visitor => "star", Maker::Husbandry if c.flies() => "wet", Maker::Elder => "stone", _ if c == Class::Flamer => "pilot", _ => "" };
    let held = if hums { "charge" } else if c.action() == Action::Draw { "draw" } else if c.action() == Action::Spin { "spin" } else if c.flies() { "gather" } else { "" };
    Habit { size, blow, rest, held }
}
/// The rest of what one is going to hear of it: hands at work on it, in its maker's metal, and what it says from afar.
pub fn kit(c: Class, m: Maker, how: Harm, hushed: bool) -> Vec<String> {
    let cues: &[&str] = match c.action() {
        Action::Slide | Action::Auto | Action::Open => &["magout", "magin", "back", "forth", "slap", "dry"],
        Action::Spin => &["magout", "magin", "slap", "dry"],
        Action::Wheel | Action::TopBreak | Action::Break => &["latch", "shellin", "shut", "cock", "dry"],
        Action::Bolt | Action::Lever => &["latch", "back", "forth", "shellin", "magout", "magin", "slap", "dry"],
        Action::Pump => &["back", "forth", "shellin", "dry"],
        Action::Muzzle => &["powder", "ram", "shellin", "cock", "dry"],
        Action::Cell | Action::Jars => &["cellout", "cellin", "dry"],
        Action::Tank => &["magout", "magin", "dry"],
        Action::Crank => &["crank", "dry"],
        Action::Draw => &["nock"],
        Action::Windlass => &["crank", "latch", "nock"],
        Action::Hand => if c.base().load > 0 { &["cellout", "cellin"] } else { &[] },
    };
    let mut v: Vec<String> = report(c, m, how, hushed).into_iter().flat_map(|r| [r.near, r.far]).filter(|n| !n.is_empty()).collect();
    v.extend(cues.iter().chain(if c.flies() { &["draw", "drop"][..] } else { &["drop"][..] }).map(|n| format!("arm.{n}.0.{}", m as u8)));
    v
}
/// What every fight is made of, whoever is in it and whatever with; and the works of a weapon that is nobody's in particular.
pub fn common() -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut add = |what: &str, of: &[&str]| v.extend(of.iter().map(|s| format!("{what}{s}")));
    add("arm.", &["dry", "dead", "touch", "spit", "whip", "lash", "crunch", "clash", "heave", "burn", "freeze", "fizz", "hum", "sear", "shove", "sting", "catch", "skip", "burst", "draw", "unsheathe", "drop"]);
    add("arm.cut.", &["0", "1", "2", "3", "4"]);
    add("arm.club.", &["0", "1", "2", "3"]);
    add("arm.whizz.", &["0", "1", "2", "3"]);
    add("arm.hit.", &["flesh.0", "flesh.1", "flesh.2", "wood.0", "wood.1", "stone.0", "stone.1", "metal.0", "metal.1", "glass", "water", "soil", "leaves", "plaster", "cloth"]);
    add("arm.stuck.", &["flesh", "wood", "stone", "metal", "soil", "water"]);
    add("cry.", &["shock.0", "shock.1", "burn.0", "burn.1", "gut.0", "gut.1", "lash.0", "lash.1", "cold.0", "cold.1", "choke.0", "choke.1", "hit.0", "hit.1", "cut.0", "cut.1", "last.0", "last.1", "start.0", "start.1", "start.2"]);
    add("arm.on.", &ONGOING);
    add("arm.", &["magout", "magin", "back", "forth", "shellin", "latch", "shut", "powder", "ram", "cock", "cellout", "cellin", "crank", "nock", "slap"]);
    add("arm.case.", &["0", "0.1", "0.2", "0.3", "1", "1.2", "2", "3"]);
    add("arm.cases.", &["0", "1"]);
    add("arm.with.", &["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]);
    add("arm.burst.", &["11", "3", "12", "13", "14", "16", "17"]);
    add("arm.far.", &["0", "1", "2", "3"]);
    v.extend(iron::common());
    v
}
/// What all the weapons anybody makes say when they go off, those of one people's makers first.
pub fn reports(people: u8) -> Vec<String> {
    let near = |m: &Maker| Maker::of_people(people).iter().position(|q| q.0 == *m).unwrap_or(99);
    let mut makers = Maker::ALL.to_vec();
    makers.sort_by_key(near);
    let mut v: Vec<String> = vec![];
    for m in makers {
        for (c, _) in m.makes() {
            // (whoever makes them quiet makes all of them quiet)
            if let Some(r) = report(*c, m, c.base().harm, m == Maker::Quietline).filter(|r| !v.contains(&r.near)) {
                v.push(r.near);
            }
        }
    }
    v
}
/// What a block is, to whoever hears something strike it.
pub fn stuff(id: block::Id) -> &'static str {
    let Some(b) = block::BLOCKS.get(id as usize) else { return "flesh" };
    let is = |f: u32| b.flags & f != 0;
    match b.kind {
        block::Kind::Air => "flesh",
        block::Kind::Liquid => "water",
        block::Kind::Leaves | block::Kind::Plant | block::Kind::Crop | block::Kind::Vine | block::Kind::Flat => "leaves",
        _ if is(block::f::METAL) && !is(block::f::BIO) && b.tex[1] != "glass_curtain" => "metal",
        block::Kind::Glass | block::Kind::Door if !is(block::f::WOOD | block::f::BIO | block::f::METAL) || b.tex[1] == "glass_curtain" => "glass",
        _ if is(block::f::BIO) => if is(block::f::SOFT) { "flesh" } else { "plaster" },
        _ if is(block::f::SOFT) => "cloth",
        _ if is(block::f::ROCK) => "stone",
        _ if is(block::f::WOOD) => "wood",
        _ if is(block::f::SOIL | block::f::SAND) => "soil",
        // plaster, tile, and whatever is baked
        _ => "plaster",
    }
}

/// Somebody's way with metal, as far as one can hear it.
struct Hand {
    /// how high all of it lies
    tone: f32,
    /// how much of the crack gets out, how much there is underneath, and how long it takes to be over
    bite: f32,
    boom: f32,
    tail: f32,
    /// wood, leather and rubber about it, 0 .. 1
    soft: f32,
    /// where it rings: how high, for how long, how loudly
    ring: &'static [(f32, f32, f32)],
}
fn hand(who: Option<Maker>) -> Hand {
    let h = |tone, bite, boom, tail, soft, ring| Hand { tone, bite, boom, tail, soft, ring };
    match who {
        // forged iron and a good deal of ash wood
        Some(Maker::Hob) => h(0.74, 0.28, 1.6, 1.25, 0.7, &[(338.0, 0.030, 0.8), (912.0, 0.020, 0.4), (1530.0, 0.012, 0.2), (2710.0, 0.006, 0.1)]),
        // silver steel, fitted so that nothing rattles
        Some(Maker::Verrier) => h(1.16, 1.0, 0.38, 0.32, 0.3, &[(1760.0, 0.050, 0.5), (2637.0, 0.040, 0.35), (3521.0, 0.030, 0.2), (5274.0, 0.020, 0.1)]),
        // stamped out of sheet, forty million times
        Some(Maker::Union) | None => h(1.0, 0.85, 0.9, 0.7, 0.2, &[(622.0, 0.018, 0.8), (1184.0, 0.014, 0.6), (2350.0, 0.010, 0.4), (3920.0, 0.006, 0.25)]),
        Some(Maker::Quietline) => h(0.94, 0.10, 0.5, 0.35, 0.9, &[(428.0, 0.009, 0.6), (1405.0, 0.006, 0.4), (2910.0, 0.004, 0.2)]),
        Some(Maker::Raijin) => h(1.22, 1.25, 0.7, 0.7, 0.2, &[(880.0, 0.032, 0.5), (1766.0, 0.030, 0.4), (3540.0, 0.024, 0.3), (7040.0, 0.018, 0.15)]),
        // a door of that thickness
        Some(Maker::Eisenbart) => h(0.76, 0.8, 1.45, 0.9, 0.1, &[(182.0, 0.110, 0.9), (417.0, 0.090, 0.7), (693.0, 0.070, 0.5), (1131.0, 0.050, 0.35), (2270.0, 0.030, 0.15)]),
        // folded, and hardened in water
        Some(Maker::Shirakawa) => h(1.12, 1.1, 0.65, 0.8, 0.35, &[(1318.0, 0.42, 0.5), (1322.6, 0.40, 0.3), (2641.0, 0.32, 0.35), (3969.0, 0.22, 0.2), (5290.0, 0.14, 0.1)]),
        Some(Maker::Cinderlock) => h(0.86, 0.75, 1.2, 1.0, 0.15, &[(330.0, 0.160, 0.7), (661.0, 0.130, 0.5), (993.0, 0.090, 0.4), (1985.0, 0.050, 0.25)]),
        // bronze that has been at sea
        Some(Maker::Wrackham) => h(0.92, 0.75, 1.15, 1.5, 0.5, &[(262.0, 0.070, 0.7), (588.0, 0.050, 0.5), (1240.0, 0.035, 0.35), (2060.0, 0.020, 0.2)]),
        // gilt bronze, as thin as a bowl
        Some(Maker::Sethar) => h(1.10, 1.15, 0.8, 1.2, 0.1, &[(523.0, 0.40, 0.6), (787.0, 0.34, 0.5), (1318.0, 0.30, 0.4), (2101.0, 0.22, 0.3), (3170.0, 0.12, 0.2)]),
        // a length of pipe, open at one end
        Some(Maker::Gutter) => h(0.92, 0.7, 1.05, 0.75, 0.05, &[(292.0, 0.100, 0.9), (805.0, 0.080, 0.8), (1578.0, 0.055, 0.6), (2608.0, 0.030, 0.4)]),
        // copper sheet with the screws loose
        Some(Maker::Tarnish) => h(1.28, 0.95, 0.35, 0.5, 0.05, &[(1910.0, 0.050, 0.6), (2434.0, 0.045, 0.5), (3371.0, 0.040, 0.45), (4642.0, 0.030, 0.35)]),
        // nothing made here rings half an octave apart
        Some(Maker::Visitor) => h(1.0, 0.0, 0.8, 1.3, 0.0, &[(707.0, 0.30, 0.5), (1000.0, 0.30, 0.5), (1414.0, 0.27, 0.4), (2000.0, 0.24, 0.3), (2828.0, 0.18, 0.2)]),
        // gristle
        Some(Maker::Husbandry) => h(0.78, 0.35, 1.1, 0.7, 1.0, &[(140.0, 0.050, 0.9), (233.0, 0.040, 0.6), (391.0, 0.026, 0.3)]),
        Some(Maker::Elder) => h(0.55, 0.0, 1.6, 1.6, 0.0, &[(98.0, 0.200, 0.9), (147.0, 0.140, 0.6), (261.0, 0.060, 0.4), (520.0, 0.030, 0.2)]),
        // iron, a pin, and something hollow round both
        Some(Maker::Works) => h(0.88, 0.7, 1.0, 0.9, 0.2, &[(294.0, 0.060, 0.8), (587.0, 0.045, 0.5), (1174.0, 0.030, 0.35), (2349.0, 0.016, 0.2)]),
        Some(Maker::Nobody) => h(1.06, 0.6, 0.6, 0.55, 0.3, &[(410.0, 0.020, 0.7), (983.0, 0.016, 0.6), (1874.0, 0.022, 0.5), (3310.0, 0.012, 0.4)]),
    }
}
/// Struck, and what it is made of: a bar, a plank.
const BAR: &[(f32, f32, f32)] = &[(1.0, 1.0, 0.7), (2.756, 0.7, 0.5), (5.404, 0.4, 0.35), (8.933, 0.22, 0.2)];
const PLANK: &[(f32, f32, f32)] = &[(1.0, 1.0, 1.0), (2.57, 0.55, 0.45), (4.64, 0.3, 0.25), (6.9, 0.16, 0.12)];

impl Tape {
    /// The air struck once: up at once, down below where it began, and back. It pushes for `long` seconds and then it pulls.
    fn clap(&mut self, at: f32, long: f32, gain: f32) {
        let (a, b) = self.span(at, long * 8.0);
        for i in a..b {
            let t = (i - a) as f32 / RATE / long;
            self.s[i] += (1.0 - t) * (-t).exp() * gain;
        }
    }
    /// Air torn open: noise in a band that slides from `f0` toward `f1` while it dies away, by a factor of e every `fall` seconds.
    #[allow(clippy::too_many_arguments)]
    fn tear(&mut self, at: f32, f0: f32, f1: f32, q: f32, att: f32, fall: f32, gain: f32) {
        let (a, b) = self.span(at, att + fall * 7.0);
        let (mut low, mut band, mut k, mut e) = (0.0f32, 0.0f32, 0.0f32, 1.0f32);
        let (up, down, g) = (1.0 / (att * RATE).max(1.0), (-1.0 / (fall * RATE)).exp(), gain * q.sqrt());
        for i in a..b {
            let n = i - a;
            if n % 16 == 0 {
                let f = f1 + (f0 - f1) * (-(n as f32) / RATE / fall).exp();
                k = (2.0 * (PI * f / RATE).sin()).min(0.95);
            }
            low += k * band;
            let high = self.r.range(-1.0, 1.0) - low - q * band;
            band += k * high;
            let rise = n as f32 * up;
            if rise >= 1.0 {
                e *= down;
            }
            self.s[i] += band * rise.min(1.0) * e * g;
        }
    }
    /// Something struck that rings at several heights at once: each so many times `f`, for so many times `long`.
    fn chime(&mut self, at: f32, f: f32, long: f32, v: &[(f32, f32, f32)], gain: f32) {
        for (k, fall, w) in v {
            let (f, fall) = (f * k, (fall * long).max(0.0008));
            if f > RATE * 0.46 {
                continue;
            }
            let (a, b) = self.span(at, fall * 7.0);
            let p = self.r.f32() * TAU;
            let ((s, c), keep) = ((f * TAU / RATE).sin_cos(), (-1.0 / (fall * RATE)).exp());
            let (mut x, mut y) = (p.cos() * w * gain, p.sin() * w * gain);
            for i in a..b {
                self.s[i] += y * ((i - a) as f32 * 0.16).min(1.0);
                (x, y) = ((x * c - y * s) * keep, (x * s + y * c) * keep);
            }
        }
    }
    /// One spark: an edge, and the air rushing in behind it.
    fn snap(&mut self, at: f32, gain: f32) {
        let (a, b) = self.span(at, 0.011);
        let (w, side) = (self.r.range(2300.0, 7000.0) * TAU / RATE, if self.r.chance(0.5) { gain } else { -gain });
        for i in a..b {
            let n = (i - a) as f32;
            self.s[i] += side * ((-n / 5.0).exp() + (n * w).sin() * (-n / 15.0).exp() * 0.8 + self.r.range(-0.9, 0.9) * ((-n / 11.0).exp() + 0.22 * (-n / 70.0).exp()));
        }
    }
    /// Sparks one after another, `r0` to the second at first and `r1` at last, never quite in step; `how` says how loud they are along the way.
    fn sparks(&mut self, at: f32, secs: f32, r0: f32, r1: f32, gain: f32, how: impl Fn(f32) -> f32) {
        let mut t = 0.0;
        while t < secs {
            let k = t / secs;
            let g = self.r.range(0.45, 1.0).powi(2);
            self.snap(at + t, gain * how(k) * g);
            t += self.r.range(0.6, 1.4) / (r0 * (r1 / r0).powf(k));
        }
    }
    /// Bits of something coming down, most of them at once and the last of them late.
    #[allow(clippy::too_many_arguments)]
    fn patter(&mut self, at: f32, secs: f32, n: i32, lo: f32, hi: f32, fall: f32, gain: f32) {
        for _ in 0..n {
            let k = self.r.f32().powi(2);
            let (f, g) = (lo * (hi / lo).powf(self.r.f32()), gain * (1.0 - 0.8 * k) * self.r.range(0.3, 1.0));
            self.chime(at + k * secs, f, fall, &[(1.0, 1.0, 0.8), (1.83, 0.6, 0.4)], g);
            self.tear(at + k * secs, f * 1.6, f, 0.9, 0.0002, 0.0015, g * 0.6);
        }
    }
    /// A tone that is held, up in `att` and down in `rel` seconds, its edge a saw's. It wavers `wob.0` times a second, by `wob.1` of itself.
    #[allow(clippy::too_many_arguments)]
    fn hold(&mut self, at: f32, secs: f32, f0: f32, f1: f32, edge: f32, att: f32, rel: f32, wob: (f32, f32), gain: f32) {
        let (a, b) = self.span(at, secs);
        let (mut p, mut f, step) = (self.r.f32(), f0, (f1 / f0).powf(1.0 / (secs * RATE)));
        let mut sway = 0.0;
        for i in a..b {
            let t = (i - a) as f32 / RATE;
            if (i - a) % 16 == 0 && wob.1 > 0.0 {
                sway = wob.1 * (t * wob.0 * TAU).sin();
            }
            f *= step;
            p = (p + f * (1.0 + sway) / RATE).fract();
            let v = (p * TAU).sin() * (1.0 - edge) + (1.0 - 2.0 * p) * edge;
            self.s[i] += v * gain * (t / att).min(1.0) * ((secs - t) / rel).min(1.0);
        }
    }
    /// What one feels of it: a low tone that drops from `f0` to `f1` in the first `drop` seconds, and is gone by a factor of e every `fall`.
    fn thump(&mut self, at: f32, f0: f32, f1: f32, drop: f32, fall: f32, gain: f32) {
        let (a, b) = self.span(at, fall * 9.0);
        let (mut p, mut bend, mut e) = (0.0f32, 1.0f32, gain);
        let (k, down) = ((-1.0 / (drop * RATE)).exp(), (-1.0 / (fall * RATE)).exp());
        for i in a..b {
            p += (f1 + (f0 - f1) * bend) / RATE;
            bend *= k;
            e *= down;
            self.s[i] += (p * TAU).sin() * e * ((i - a) as f32 * 0.08).min(1.0);
        }
    }
    /// A bubble, or a gulp.
    fn blob(&mut self, at: f32, secs: f32, f0: f32, f1: f32, gain: f32) {
        self.slide(at, secs, f0, f1, 0.0, secs * 0.12, gain);
    }
    /// Louder and softer `hz` times a second, from `at` for so long: `deep` 1 is all the way to nothing.
    fn chop(&mut self, at: f32, secs: f32, hz: f32, deep: f32) {
        let (a, b) = self.span(at, secs);
        let mut p = 0.0f32;
        let mut now = hz;
        for i in a..b {
            p += now / RATE;
            if p >= 1.0 {
                p -= 1.0;
                now = hz * self.r.range(0.8, 1.25);
            }
            // (quick to open, slower to close: a muscle, not a machine)
            let g = if p < 0.12 { p / 0.12 } else { (1.0 - (p - 0.12) / 0.88).powf(1.6) };
            self.s[i] *= 1.0 - deep * (1.0 - g);
        }
    }
    /// Lay another strip over this one.
    fn lay(&mut self, o: &Tape, at: f32, gain: f32) {
        let a = (at * RATE) as usize;
        for (i, v) in o.s.iter().enumerate() {
            let Some(s) = self.s.get_mut(a + i) else { break };
            *s += v * gain;
        }
    }
    /// What comes back off the ground and the houses: after how long, how dull, how loud. (Not the weight of it: that one feels once.)
    fn slaps(&mut self, v: &[(f32, f32, f32)]) {
        let dry = self.first(0.20);
        for (d, cut, gain) in v {
            let (d, k) = ((d * RATE) as usize, 1.0 - (-TAU * cut / RATE).exp());
            let (mut a, mut b, mut low) = (0.0f32, 0.0f32, 0.0f32);
            for (i, x) in dry.iter().enumerate() {
                a += (x - a) * k;
                b += (a - b) * k;
                low += (b - low) * 0.045;
                let Some(s) = self.s.get_mut(d + i) else { break };
                *s += (b - low) * gain;
            }
        }
    }
    /// The first moment of it, let go of gently.
    fn first(&self, secs: f32) -> Vec<f32> {
        let n = ((secs * RATE) as usize).min(self.s.len());
        self.s[..n].iter().enumerate().map(|(i, v)| v * ((n - i) as f32 / n as f32 * 3.0).min(1.0)).collect()
    }
    /// Noise from one end to the other.
    fn rush(&mut self, gain: f32) {
        for v in &mut self.s {
            *v += self.r.range(-gain, gain);
        }
    }
    /// All of it dies away, by a factor of e every `fall` seconds.
    fn die(&mut self, fall: f32) {
        let (mut e, k) = (1.0f32, (-1.0 / (fall * RATE)).exp());
        for v in &mut self.s {
            *v *= e;
            e *= k;
        }
    }
    /// Take away what lies under `f`.
    fn thin(&mut self, f: f32) {
        let k = 1.0 - (-TAU * f / RATE).exp();
        let mut a = 0.0;
        for v in &mut self.s {
            a += (*v - a) * k;
            *v -= a;
        }
    }
    /// More of what lies over `f`: so many times as much again.
    fn edge(&mut self, f: f32, more: f32) {
        let k = 1.0 - (-TAU * f / RATE).exp();
        let mut a = 0.0;
        for v in &mut self.s {
            a += (*v - a) * k;
            *v += (*v - a) * more;
        }
    }
    /// Louder than the tape can take, `k` times over: the top is pressed flat and what lay under it comes up.
    fn press(&mut self, k: f32) {
        let m = self.s.iter().fold(1e-4f32, |m, v| m.max(v.abs()));
        for v in &mut self.s {
            *v = (*v / m * k).tanh();
        }
    }
    /// Out by the end, whatever is still going on.
    fn out(mut self, secs: f32) -> Tape {
        let (n, m) = (self.s.len(), ((secs * RATE) as usize).max(1));
        for i in n.saturating_sub(m)..n {
            self.s[i] *= (n - i) as f32 / m as f32;
        }
        self
    }
    /// The same from a few streets away: its edge gone, and behind it all that comes back off everything there is out there.
    fn afar(&self, secs: f32, deep: f32, seed: u64) -> Tape {
        let mut o = Tape::new(secs, seed ^ 0xFA);
        let mut near = self.first(0.24);
        let dull = |v: &mut [f32], f: f32| {
            let k = 1.0 - (-TAU * f / RATE).exp();
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for x in v {
                a += (*x - a) * k;
                b += (a - b) * k;
                *x = b;
            }
        };
        let add = |o: &mut Tape, v: &[f32], at: f32, g: f32| {
            let a = (at * RATE) as usize;
            for (i, x) in v.iter().enumerate() {
                let Some(s) = o.s.get_mut(a + i) else { break };
                *s += x * g;
            }
        };
        dull(&mut near, 720.0 * deep);
        // (what is lowest carries furthest, but one feels it only close by)
        let mut low = 0.0f32;
        for x in near.iter_mut() {
            low += (*x - low) * 0.012;
            *x -= low * 0.75;
        }
        add(&mut o, &near, 0.0, 1.0);
        // it rolls: in heaps, each of them duller than the one before
        let mut roll = Tape::new(secs, seed ^ 0xFB);
        roll.tear(0.0, 480.0 * deep, 110.0, 1.2, 0.045, secs * 0.200, 1.3);
        roll.tear(0.0, 1000.0 * deep, 260.0, 0.9, 0.020, secs * 0.085, 0.6);
        let (mut g, mut to, mut left) = (0.6f32, 1.0f32, 0i32);
        for i in 0..roll.s.len() {
            if left <= 0 {
                (to, left) = (o.r.range(0.18, 1.0), (o.r.range(0.05, 0.20) * RATE) as i32);
            }
            left -= 1;
            g += (to - g) * 0.0011;
            roll.s[i] *= g;
        }
        o.lay(&roll, 0.0, 1.5);
        // and two or three times one hears all of it again, off something large. (Not the weight of it: that stays where it was)
        dull(&mut near, 520.0 * deep);
        low = 0.0;
        for (i, x) in near.iter_mut().enumerate() {
            low += (*x - low) * 0.030;
            *x = (*x - low) * (i as f32 / 700.0).min(1.0);
        }
        let mut t = o.r.range(0.11, 0.19);
        for w in [0.60, 0.44, 0.28] {
            let g = w * o.r.range(0.6, 1.0);
            add(&mut o, &near, t, g);
            t += o.r.range(0.17, 0.40);
        }
        o.out(0.4)
    }

    // ---- hands on metal
    /// A small hard contact. `size` 1 is a catch of a pistol; larger is lower.
    fn tick(&mut self, at: f32, h: &Hand, size: f32, gain: f32) {
        let f = h.tone * 2.1 / size;
        self.chime(at, f, (0.035 / h.ring[0].1).min(0.3), h.ring, gain * (0.95 - 0.45 * h.soft));
        self.tear(at, 5200.0 * f / 2.1, 2600.0 * f / 2.1, 0.9, 0.0002, 0.0022, gain * (1.1 - 0.7 * h.soft));
        self.tear(at, 900.0, 500.0, 0.9, 0.0003, 0.006 * size, gain * (0.25 + 0.8 * h.soft));
    }
    /// Something with weight to it goes home.
    fn clunk(&mut self, at: f32, h: &Hand, size: f32, gain: f32) {
        // (what is held in a hand does not ring for long, whatever it is made of)
        self.chime(at, h.tone / size, (0.055 / h.ring[0].1).min(0.5), h.ring, gain * (0.9 - 0.4 * h.soft));
        self.tear(at, 3400.0 * h.tone, 1300.0 * h.tone, 1.0, 0.0002, 0.0055, gain * (1.9 - 1.0 * h.soft));
        self.tear(at, 1250.0 * h.tone / size, 520.0, 0.6, 0.0003, 0.010 * size, gain * (0.9 + 0.7 * h.soft));
        self.thump(at, 330.0 / size, 135.0 / size, 0.006, 0.012 * size, gain * (0.42 + 0.35 * h.soft));
    }
    /// One part of it along another: a rasp that rises or falls, over the marks a file has left.
    fn rub(&mut self, at: f32, secs: f32, f0: f32, f1: f32, h: &Hand, gain: f32) {
        let mut b = Tape::new(secs, self.r.next_u64());
        b.hiss(0.0, secs, f0 * h.tone, f1 * h.tone, 0.55, secs * 0.22, gain * (1.1 - 0.4 * h.soft));
        b.hiss(0.0, secs, f0 * h.tone * 0.31, f1 * h.tone * 0.31, 0.5, secs * 0.22, gain * (0.35 + 0.5 * h.soft));
        b.chop(0.0, secs, 150.0 * h.tone, 0.45);
        self.lay(&b, at, 1.0);
    }
    /// Works, done. Pressed a little: there is to be some weight behind the click, and not only the click.
    fn firm(mut self, secs: f32, top: f32) -> Vec<i16> {
        self.press(2.4);
        self.out(secs).done(top)
    }
    /// A spring lets go.
    fn spring(&mut self, at: f32, f: f32, gain: f32) {
        self.hold(at, 0.10, f, f * 0.82, 0.25, 0.0006, 0.095, (43.0, 0.10), gain * 0.5);
        self.hold(at, 0.06, f * 2.76, f * 2.3, 0.1, 0.0006, 0.055, (43.0, 0.12), gain * 0.3);
    }
}

/// A shot. What it is loaded with gives it its size, the barrel its length, and whoever made it all the rest.
fn shot(seed: u64, x: usize, who: Option<Maker>, z: u8) -> Tape {
    let h = hand(who);
    let mut g = Rng::new(seed ^ 0x5407);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let x = x.min(3);
    let (long, hushed) = (z == 1, z == 2);
    // how long it pushes; how it thumps; how it barks; how it hisses; how long it hangs in the air
    let push = [0.00030, 0.00058, 0.00095, 0.0024][x] * if long { 1.15 } else { 0.9 };
    let (lo0, lo1, drop, lo, weight) = [(310.0, 92.0, 0.008, 0.024, 0.8), (235.0, 60.0, 0.012, 0.044, 1.0), (196.0, 49.0, 0.016, 0.060, 1.15), (152.0, 36.0, 0.024, 0.095, 1.3)][x];
    let (ba0, ba1, ba) = [(1500.0, 560.0, 0.020), (1060.0, 360.0, 0.033), (840.0, 250.0, 0.046), (470.0, 140.0, 0.070)][x];
    let (ai0, ai1, ai) = [(4600.0, 2100.0, 0.015), (4100.0, 1700.0, 0.023), (3300.0, 1250.0, 0.030), (2000.0, 700.0, 0.036)][x];
    let hang = [0.095, 0.20, 0.17, 0.24][x] * h.tail * if long { 1.5 } else { 0.9 };
    let mut a = Tape::new([0.80, 1.35, 1.25, 1.5][x] * (0.55 + 0.45 * h.tail) + if long { 0.30 } else { 0.0 }, seed);
    let t = h.tone * v(0.97, 1.03) * if long { 0.92 } else { 1.06 };
    if hushed {
        // most of it stays inside: a breath and a knock
        a.tear(0.0, 1900.0 * t, 520.0 * t, 0.8, 0.0012, ba * 1.1, 1.3);
        a.tear(0.0, 5200.0, 2400.0, 0.6, 0.0008, 0.014, 0.45);
        a.thump(0.0, lo0 * 0.8 * t, lo1, drop, lo * 0.7, 0.7);
        a.tear(0.010, 900.0, 260.0, 0.9, 0.014, 0.030 + hang * 0.5, 0.30);
    } else {
        a.clap(0.0, push, 1.5 * h.bite.max(0.25));
        a.tear(0.0, ai0 * t, ai1 * t, 1.25, 0.0002, ai, 1.7 * h.bite);
        a.tear(0.0, ba0 * t, ba1 * t, 0.9, 0.0005, ba, 2.5);
        a.thump(0.0, lo0 * t, lo1 * t.sqrt(), drop, lo, weight * h.boom);
        if x == 2 {
            // a handful of it, not quite all together
            for _ in 0..5 {
                a.tear(v(0.0005, 0.014), v(1100.0, 3000.0) * t, 500.0, 0.9, 0.0003, 0.010, 0.55 * h.bite);
            }
        }
        if x == 3 {
            // a short wide pipe, and something heavy leaving it
            a.pluck(0.0, 142.0 * t, 0.16, 0.25, 1.5);
        }
        a.tear(0.006, 1700.0 * t, 260.0, 1.15, 0.014, hang, 0.62);
        a.tear(0.03, 420.0, 95.0, 1.0, 0.03, hang * 1.3, 0.34 * h.boom);
    }
    manner(&mut a, x, who, &h, if hushed { 0.42 } else { 1.3 }, &mut v);
    if hushed {
        a.dull(4200.0);
        a.press(1.4);
        // and the works, which one now hears
        if x == 0 {
            a.tick(0.026, &h, 0.9, 0.55);
            a.clunk(0.058, &h, 0.7, 0.45);
        }
        a.slaps(&[(v(0.03, 0.04), 1400.0, 0.14)]);
    } else {
        a.press([3.2, 3.6, 3.8, 3.4][x] * if who == Some(Maker::Union) { 1.6 } else if who == Some(Maker::Verrier) { 0.8 } else { 1.0 });
        // the edge of it stands out in front of everything else
        a.clap(0.0, 0.00016, 0.45 * h.bite);
        a.tear(0.0, 6800.0, 3600.0, 1.2, 0.0001, 0.0026, 0.6 * h.bite);
        if long && x < 2 {
            // it leaves faster than the noise it makes
            a.clap(0.0014, 0.00010, -0.45 * h.bite);
            a.tear(0.0014, 6600.0, 3300.0, 1.0, 0.0002, 0.0065, 0.55 * h.bite);
        }
        let far = if long { 1.0 } else { 0.7 } * h.tail.min(1.2);
        a.slaps(&[(v(0.0040, 0.0055), 2600.0, 0.24), (v(0.034, 0.046), 1700.0, 0.15 * far), (v(0.082, 0.105), 1100.0, 0.12 * far), (v(0.16, 0.21), 700.0, 0.12 * far)]);
        a.tear(0.03, 1000.0, 190.0, 1.15, 0.04, hang * 1.1, 0.16);
        a.press(1.6);
    }
    a.out(0.15)
}

/// What one knows them by, whatever goes off: laid over the shot itself, `k` strong.
fn manner(a: &mut Tape, x: usize, who: Option<Maker>, h: &Hand, k: f32, v: &mut impl FnMut(f32, f32) -> f32) {
    let big: f32 = [1.0, 0.86, 0.80, 0.62][x];
    // (what goes off ten times a second has no time to ring)
    let left: f32 = [0.42, 1.0, 1.0, 1.1][x];
    let bell = |a: &mut Tape, at: f32, long: f32, gain: f32| a.chime(at, h.tone.powf(0.2) * big.sqrt(), long * left, h.ring, gain * k);
    match who {
        // black powder: it pushes rather than strikes, and there is the smoke of it afterwards
        Some(Maker::Hob) => { a.tear(0.0, 430.0, 85.0, 1.1, 0.0018, 0.085 * h.tail, 1.9 * k); a.thump(0.0, 120.0 * big, 41.0, 0.030, 0.085, 0.8 * k); a.tear(0.04, 1500.0, 420.0, 0.9, 0.05, 0.16, 0.34 * k); a.chime(0.004, 176.0, 0.045, PLANK, 0.8 * k); }
        // dry, exact, and over; one hears that it was expensive
        Some(Maker::Verrier) => { a.clap(0.0, 0.00016, 1.1 * k); bell(a, 0.001, 0.9, 0.22); a.tear(0.0, 3400.0, 2300.0, 0.4, 0.0002, 0.012, 0.8 * k); }
        // flat, all of it in the middle; then the slide, which is not in a hurry
        Some(Maker::Union) | None => { a.tear(0.0, 860.0 * big, 640.0 * big, 0.45, 0.0003, 0.028, 1.6 * k); if x == 0 { a.tick(0.034, h, 1.1, 0.42 * k); a.clunk(0.061, h, 0.8, 0.40 * k); } }
        // somebody coughs in the next room
        Some(Maker::Quietline) => { a.tear(0.0, 980.0 * big, 430.0 * big, 0.55, 0.0016, 0.022, 1.7 * k); a.tear(0.043, 760.0 * big, 380.0, 0.55, 0.006, 0.020, 0.55 * k); }
        // a capacitor lets go of everything at once
        Some(Maker::Raijin) => { a.slide(0.0, 0.050 / big, 7200.0 * big, 380.0 * big, 0.85, 0.0002, 1.3 * k); a.slide(0.0, 0.032, 11000.0, 1400.0, 0.4, 0.0002, 0.7 * k); a.sparks(0.004, 0.30, 280.0, 60.0, 1.5 * k, |t| (1.0 - t).powf(1.6)); bell(a, 0.0, 2.4, 0.42); a.hold(0.0, 0.30, 100.0, 97.0, 0.75, 0.002, 0.28, (0.0, 0.0), 0.30 * k); }
        // shut with a kick, twice
        Some(Maker::Eisenbart) => { a.clap(0.0, 0.0016 / big, 1.0 * k); bell(a, 0.0005, 1.1, 0.95); a.thump(0.0, 110.0, 38.0, 0.020, 0.075, 0.9 * k); a.clunk(0.029, h, 0.9, 0.62 * k); }
        // struck once, and it goes on by itself
        Some(Maker::Shirakawa) => { bell(a, 0.0, 0.85, 0.34); a.tear(0.0, 6200.0, 4100.0, 0.4, 0.0002, 0.016, 0.7 * k); }
        // the valve opens behind it
        Some(Maker::Cinderlock) => { bell(a, 0.002, 0.95, 0.46); a.tear(0.026, 2400.0, 5400.0, 0.75, 0.030, 0.13 * left.sqrt(), 0.85 * k); a.hold(0.045, 0.34 * left, 1480.0 * big, 2060.0 * big, 0.04, 0.05, 0.26 * left, (7.0, 0.012), 0.10 * k); a.clunk(0.072, h, 1.0, 0.34 * k); }
        // and the other barrel
        Some(Maker::Wrackham) => {
            let d = v(0.082, 0.104);
            a.clap(d, 0.0011 / big, 1.4 * k);
            a.tear(d, 3600.0, 1200.0, 1.2, 0.0003, 0.024, 1.3 * k);
            a.tear(d, 760.0, 200.0, 0.9, 0.0006, 0.055, 1.7 * k);
            a.thump(d, 170.0, 44.0, 0.018, 0.070, 1.3 * k);
            a.tear(d + 0.04, 900.0, 160.0, 1.1, 0.06, 0.20 * h.tail, 0.30 * k);
            bell(a, d, 1.0, 0.25);
        }
        // a gong at noon
        Some(Maker::Sethar) => { bell(a, 0.0, 0.85, 0.46); a.hold(0.01, 0.62, 2093.0, 2230.0, 0.0, 0.03, 0.55, (5.0, 0.008), 0.10 * k); a.tear(0.0, 5600.0, 3400.0, 0.8, 0.0003, 0.040, 0.7 * k); }
        // it goes off, and then so does whatever was left in the pipe
        Some(Maker::Gutter) => {
            let off = v(0.92, 1.08);
            a.pluck(0.0, 146.0 * off, 0.20, 0.95, 1.7 * k);
            a.chime(0.0, off * big, 1.1 * left.sqrt(), h.ring, 0.72 * k);
            let d = v(0.050, 0.095);
            a.clap(d, 0.0005, 0.7 * k);
            a.tear(d, 1500.0, 500.0, 0.9, 0.0005, 0.018, 0.8 * k);
            a.patter(0.07, 0.30, 6, 900.0, 3400.0, 0.012, 0.32 * k);
        }
        // everything on it shakes
        Some(Maker::Tarnish) => { a.chime(0.0, v(0.94, 1.06) * big.sqrt(), 1.1 * left.sqrt(), h.ring, 0.62 * k); a.patter(0.012, 0.34, 20, 2100.0, 6400.0, 0.007, 0.40 * k); a.hold(0.0, 0.15, 246.0, 238.0, 0.9, 0.001, 0.14, (31.0, 0.03), 0.30 * k); }
        // it goes up and down at once, and arrives nowhere
        Some(Maker::Visitor) => {
            a.hold(0.0, 0.62 / big, 294.0 * big, 1176.0 * big, 0.10, 0.004, 0.55 / big, (0.0, 0.0), 0.40 * k);
            a.hold(0.0, 0.62 / big, 1176.0 * big, 294.0 * big, 0.10, 0.004, 0.55 / big, (0.0, 0.0), 0.40 * k);
            a.hold(0.0, 0.80 / big, 2352.0 * big, 588.0 * big, 0.0, 0.002, 0.78 / big, (0.0, 0.0), 0.22 * k);
            a.hold(0.0, 0.80 / big, 588.0 * big, 2352.0 * big, 0.0, 0.05, 0.60 / big, (0.0, 0.0), 0.16 * k);
            a.slide(0.0, 0.42, 104.0, 27.0, 0.0, 0.002, 1.2 * k);
            bell(a, 0.03, 1.4, 0.20);
        }
        // something in there is still alive
        Some(Maker::Husbandry) => {
            a.tear(0.0, 620.0, 210.0, 0.35, 0.002, 0.05, 1.5 * k);
            a.hold(0.0, 0.46, 82.0 * big, 66.0 * big, 0.55, 0.010, 0.34, (5.5, 0.05), 0.46 * k);
            a.hold(0.015, 0.40, 167.0 * big, 131.0 * big, 0.7, 0.02, 0.3, (23.0, 0.04), 0.24 * k);
            for i in 0..5 {
                a.blob(0.03 + i as f32 * v(0.028, 0.055), v(0.05, 0.09), v(170.0, 260.0), v(360.0, 620.0), 0.42 * k);
            }
        }
        // the ground says it
        Some(Maker::Elder) => { a.hold(0.0, 1.15, 41.0, 34.5, 0.0, 0.003, 1.05, (3.1, 0.015), 1.7 * k); a.hold(0.0, 0.9, 82.5, 69.0, 0.1, 0.003, 0.85, (3.1, 0.015), 0.6 * k); bell(a, 0.0, 1.3, 0.9); a.tear(0.0, 230.0, 90.0, 0.7, 0.002, 0.18, 1.1 * k); a.tear(0.05, 1200.0, 420.0, 0.8, 0.10, 0.12, 0.10 * k); }
        // whatever it was before, it rings in it once
        Some(Maker::Works) => a.chime(0.0, v(0.97, 1.03), 0.9, h.ring, 0.5 * k),
        // a fence, a spring and a tin
        Some(Maker::Nobody) => { a.chime(0.0, v(0.85, 1.2), 1.0, h.ring, 0.6 * k); a.patter(0.02, 0.28, 9, 500.0, 2800.0, 0.014, 0.42 * k); a.spring(v(0.03, 0.05), v(520.0, 760.0), 0.7 * k); }
    }
}

/// Whatever is not lead, by what it does to people.
fn ray(seed: u64, how: Harm, who: Option<Maker>, large: bool) -> Tape {
    let h = hand(who);
    let mut g = Rng::new(seed ^ 0x4A1);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let mut a = Tape::new(if large { 1.5 } else { 0.75 }, seed);
    // (the large size is lower and takes longer about it)
    let (t, l) = (h.tone.sqrt() * v(0.98, 1.02) * if large { 0.62 } else { 1.0 }, if large { 1.7 } else { 1.0 });
    match how {
        // it is let go of rather than fired, and is still boiling when it is gone
        Harm::Plasma => {
            for (d, w) in [(1.0, 0.7), (1.009, 0.55), (0.5, 0.45)] {
                a.slide(0.0, 0.21 * l, 1550.0 * t * d, 172.0 * t * d, 0.55, 0.0005, w);
            }
            a.clap(0.0, 0.0005 * l, 0.9);
            a.tear(0.0, 4200.0 * t, 800.0 * t, 0.9, 0.0003, 0.024 * l, 1.1);
            a.slide(0.0, 0.15 * l, 158.0, 44.0, 0.0, 0.0008, 1.1);
            for _ in 0..8 { a.tear(v(0.05, 0.30) * l, v(1200.0, 3400.0) * t, 700.0, 0.35, 0.002, 0.010, v(0.10, 0.30)); }
        }
        // a line drawn with a ruler
        Harm::Beam => {
            a.slide(0.0, 0.13 * l, 5200.0 * t, 820.0 * t, 0.9, 0.0002, 0.75);
            a.slide(0.0, 0.17 * l, 5230.0 * t, 1228.0 * t, 0.6, 0.0002, 0.40);
            a.tear(0.0, 9000.0, 3600.0, 0.6, 0.0002, 0.012 * l, 1.0);
            a.chime(0.0, 1480.0 * t, 0.06 * l, &[(1.0, 1.0, 0.5), (2.0, 0.9, 0.4), (3.01, 0.7, 0.25)], 0.6);
            a.slide(0.0, 0.09 * l, 170.0, 60.0, 0.0, 0.0006, 0.7);
        }
        // felt in the teeth: two notes too close together
        Harm::Sonic => {
            a.slide(0.0, 0.16 * l, 120.0, 31.0, 0.0, 0.0008, 1.6);
            for (f, w) in [(186.0, 0.7), (199.0, 0.7), (372.0, 0.35), (1871.0, 0.16), (1993.0, 0.16)] { a.hold(0.0, 0.42 * l, f * t, f * t * 0.93, 0.6, 0.002, 0.38 * l, (0.0, 0.0), w); }
            a.tear(0.0, 520.0, 170.0, 0.6, 0.0008, 0.05 * l, 1.0);
        }
        Harm::Shock => {
            a.clap(0.0, 0.00022, 1.4);
            a.slide(0.0, 0.06 * l, 6800.0 * t, 420.0 * t, 0.85, 0.0002, 0.9);
            a.sparks(0.001, 0.34 * l, 340.0, 60.0, 2.1, |t| (1.0 - t).powf(1.2));
            a.hold(0.0, 0.26 * l, 100.0, 97.0, 0.9, 0.001, 0.25 * l, (0.0, 0.0), 0.26);
            a.slide(0.0, 0.10 * l, 150.0, 50.0, 0.0, 0.0008, 0.8);
        }
        // a breath with a match held to it
        Harm::Fire => {
            a.tear(0.0, 1500.0 * t, 260.0, 1.0, 0.006, 0.085 * l, 1.7);
            a.slide(0.0, 0.24 * l, 118.0, 46.0, 0.05, 0.004, 1.3);
            a.tear(0.0, 4600.0, 1800.0, 0.8, 0.002, 0.030 * l, 0.6);
            for _ in 0..9 { a.tear(v(0.04, 0.4) * l, v(1600.0, 5000.0), 1200.0, 0.8, 0.0004, 0.004, v(0.15, 0.6)); }
        }
        // a pane cracks from one side to the other
        Harm::Cold => {
            a.clap(0.0, 0.00018, 1.1);
            a.tear(0.0, 7400.0, 3900.0, 0.7, 0.002, 0.075 * l, 1.3);
            a.slide(0.0, 0.11 * l, 190.0, 70.0, 0.0, 0.0006, 0.8);
            for i in 0..14 { a.chime(i as f32 * v(0.003, 0.016) * l, v(2100.0, 7200.0), v(0.008, 0.045), BAR, v(0.08, 0.34)); }
        }
        // thrown out of a bucket
        Harm::Acid => {
            a.slide(0.0, 0.085 * l, 560.0 * t, 132.0 * t, 0.15, 0.001, 1.2);
            a.tear(0.0, 1500.0, 420.0, 0.45, 0.001, 0.036 * l, 1.5);
            for _ in 0..8 { a.blob(v(0.03, 0.26) * l, v(0.03, 0.07), v(240.0, 520.0), v(600.0, 1300.0), v(0.18, 0.5)); }
            a.tear(0.04, 5200.0, 3400.0, 0.8, 0.06, 0.12 * l, 0.34);
        }
        // nothing comes out of it but the room goes away
        Harm::Force => {
            a.slide(0.0, 0.46 * l, 98.0 * t.sqrt(), 25.0, 0.0, 0.0012, 2.2);
            a.tear(0.0, 420.0, 95.0, 1.1, 0.0025, 0.09 * l, 1.9);
            a.tear(0.0, 2100.0, 500.0, 0.7, 0.001, 0.022, 0.8);
            a.hold(0.02, 0.38 * l, 61.0, 122.0, 0.1, 0.10, 0.2, (0.0, 0.0), 0.4);
        }
        // a dart, and whoever blew it
        Harm::Toxin => {
            a.tear(0.0, 3600.0 * t, 1500.0 * t, 0.5, 0.0008, 0.017 * l, 1.4);
            a.chime(0.0, 620.0 * t, 0.012, PLANK, 0.7);
            a.tear(0.012, 6400.0, 4600.0, 0.6, 0.02, 0.07 * l, 0.30);
        }
        // lead, thrown by magnets
        _ => {
            a = shot(seed, if how == Harm::Blast { 3 } else { 1 }, None, 1);
            a.slide(0.0, 0.07, 8200.0, 300.0, 0.9, 0.0002, 0.8);
            a.sparks(0.004, 0.32, 210.0, 50.0, 0.7, |t| (1.0 - t).powi(2));
            a.hold(0.0, 0.5, 100.0, 96.0, 0.8, 0.002, 0.46, (0.0, 0.0), 0.22);
        }
    }
    // (their own way with it: only a trace, or they would all be bells)
    match who {
        Some(Maker::Visitor) => { a.hold(0.0, 0.5 * l, 392.0 * t, 1568.0 * t, 0.05, 0.02, 0.4 * l, (0.0, 0.0), 0.13); a.chime(0.02, t, 0.8, h.ring, 0.12); }
        Some(Maker::Raijin) => { a.chime(0.0, 1.0, 2.0, h.ring, 0.30); a.hold(0.0, 0.22, 100.0, 98.0, 0.8, 0.002, 0.2, (0.0, 0.0), 0.2); }
        Some(Maker::Husbandry) => { a.hold(0.0, 0.4, 84.0, 67.0, 0.6, 0.01, 0.3, (6.0, 0.05), 0.26); for i in 0..4 { a.blob(0.04 + i as f32 * v(0.03, 0.06), 0.07, v(170.0, 260.0), v(380.0, 600.0), 0.32); } }
        Some(Maker::Elder) => { a.hold(0.0, 0.7, 41.0, 35.0, 0.0, 0.003, 0.65, (3.0, 0.015), 1.3); a.chime(0.0, 1.0, 1.0, h.ring, 0.5); }
        Some(_) => a.chime(0.001, h.tone.powf(0.2), 0.9, h.ring, 0.30),
        None => {}
    }
    a.press(2.6);
    if large {
        a.tear(0.012, 1500.0, 220.0, 1.1, 0.03, 0.22, 0.30);
        a.slaps(&[(0.0048, 2400.0, 0.25), (v(0.05, 0.07), 1300.0, 0.16), (v(0.13, 0.17), 800.0, 0.13)]);
    }
    a.out(0.10)
}

/// How a mouth stands: the three places where it rings.
type Mouth = [f32; 3];
const AH: Mouth = [860.0, 1420.0, 2750.0];
/// As wide as it goes.
const WA: Mouth = [1060.0, 1580.0, 2900.0];
const AE: Mouth = [760.0, 1720.0, 2650.0];
const UH: Mouth = [600.0, 1120.0, 2500.0];
const OO: Mouth = [420.0, 880.0, 2350.0];
const EE: Mouth = [430.0, 2150.0, 2950.0];
/// Shut.
const MM: Mouth = [270.0, 1050.0, 2250.0];

/// A moment of a cry: when, how high (1 is how they speak), how much voice, how much breath, and the mouth.
struct Gasp(f32, f32, f32, f32, Mouth);

/// Somebody's throat. `high` is what they speak at, `size` how small they are, `raw` how far it is gone beyond singing.
fn throat(a: &mut Tape, at: f32, high: f32, size: f32, raw: f32, v: &[Gasp]) {
    let (Some(first), Some(last)) = (v.first(), v.last()) else { return };
    let (i0, i1) = a.span(at, last.0 - first.0);
    let mut p = 0.0f32;
    let (mut jit, mut shim, mut odd, mut slip) = (1.0f32, 1.0f32, false, 0.0f32);
    // six rooms one behind the other, and the breath goes through the same ones
    let mut st = [[0.0f32; 2]; 6];
    let mut co = [[0.0f32; 3]; 6];
    let mut j = 0;
    let (mut hz, mut voice, mut breath) = (200.0f32, 0.0f32, 0.0f32);
    let (sway, turn) = (a.r.range(4.8, 6.6), a.r.f32());
    // what makes a scream of it: it grates, some seventy times a second, whatever the note is
    let (mut grate, mut grating, mut was) = (0.0f32, 70.0f32, 0.0f32);
    for i in i0..i1 {
        let t = (i - i0) as f32 / RATE;
        if (i - i0) % 24 == 0 {
            while j + 2 < v.len() && t >= v[j + 1].0 - first.0 {
                j += 1;
            }
            let (m, n) = (&v[j], &v[(j + 1).min(v.len() - 1)]);
            let k = ((t - (m.0 - first.0)) / (n.0 - m.0).max(1e-3)).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let l = |x: f32, y: f32| x + (y - x) * k;
            hz = 200.0 * high * l(m.1, n.1) * (1.0 + 0.018 * (t * sway * TAU + turn * TAU).sin() * raw.max(0.3));
            (voice, breath) = (l(m.2, n.2), l(m.3, n.3));
            for q in 0..6 {
                let f = (if q < 3 { l(m.4[q], n.4[q]) } else { [3650.0, 4600.0, 5900.0][q - 3] }) * size;
                let wide = [105.0, 125.0, 180.0, 260.0, 340.0, 460.0][q] * (1.0 + 0.6 * raw);
                let c = -(-TAU * wide / RATE).exp();
                let b = 2.0 * (-PI * wide / RATE).exp() * (TAU * f / RATE).cos();
                co[q] = [1.0 - b - c, b, c];
            }
        }
        p += hz * jit / RATE;
        // now and then it breaks, and finds its way back
        slip = (slip - 1.0 / RATE).max(0.0);
        let mut shut_now = 0.0;
        if p >= 1.0 {
            p -= 1.0;
            odd = !odd;
            if slip <= 0.0 && a.r.chance(0.007 * raw * raw) {
                slip = a.r.range(0.03, 0.08);
            }
            jit = (1.0 + a.r.range(-0.035, 0.035) * raw) * if slip > 0.0 { 1.38 } else { 1.0 };
            // (a voice that is torn skips every other beat)
            shim = (1.0 - a.r.f32() * 0.35 * raw) * if odd { 1.0 - 0.42 * raw } else { 1.0 };
        }
        // the folds open, and fall shut: with a slap, if somebody means it
        let (open, shut) = (0.40 - 0.10 * raw, 0.16);
        if p >= open + shut && was < open + shut {
            shut_now = -34.0 * raw;
        }
        was = p;
        let flow = if p < open { (p / open * PI).sin() * PI * 0.5 / open } else if p < open + shut { -(PI * 0.5 * (p - open) / shut).sin() * PI * 0.5 / shut } else { 0.0 };
        let gate = if p < open + shut { 1.0 } else { 0.35 };
        grate += grating / RATE;
        if grate >= 1.0 {
            grate -= 1.0;
            grating = a.r.range(52.0, 92.0);
        }
        let rasp = 1.0 - 0.80 * raw * raw * (0.5 - 0.5 * (grate * TAU).cos());
        let air = a.r.range(-1.0, 1.0) * (breath + voice * 0.20 * raw * gate) * 5.0;
        let mut o = (flow + shut_now) * shim * voice * rasp + air;
        for q in 0..6 {
            let y = co[q][0] * o + co[q][1] * st[q][0] + co[q][2] * st[q][1];
            st[q] = [y, st[q][0]];
            o = y;
        }
        a.s[i] += o * 0.12;
    }
}

/// What comes out of somebody when it is them. No words.
fn cry(what: &str, who: u8, seed: u64) -> Option<Tape> {
    let mut g = Rng::new(seed ^ 0xC7);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let k = v(0.95, 1.06);
    // a man's, a woman's; a child has one of its own and is given nothing else to say
    let (high, size) = [(0.66 * k, 0.93), (1.12 * k, 1.07), (1.42 * k, 1.22)][(who as usize).min(2)];
    let what = if who >= 2 { "start" } else { what };
    // nobody cries out twice in quite the same way: longer or shorter, up or down, and with another mouth to it
    let (slow, lift, up) = (v(0.84, 1.20), v(-0.28, 0.30), v(0.92, 1.12));
    let any = [AE, UH, AH][(seed >> 40) as usize % 3];
    let t = |s: f32| Tape::new(s * slow + 0.04, seed);
    let say = |a: &mut Tape, at: f32, raw: f32, g: &[Gasp]| throat(a, at * slow, high, size, raw, &g.iter().map(|g| Gasp(g.0 * slow, g.1 * (1.0 + lift * (g.0 - 0.15)), g.2, g.3, g.4)).collect::<Vec<_>>());
    Some(match what {
        // the jaw is locked, and the current lets go of it a score of times a second
        "shock" => {
            let mut a = t(1.15);
            say(&mut a, 0.0, 1.0, &[Gasp(0.0, 1.5 * up, 0.0, 0.2, EE), Gasp(0.02, 2.3 * up, 1.0, 0.1, AE), Gasp(0.22, 2.05 * up, 1.0, 0.1, AE), Gasp(0.45, 2.35 * up, 0.95, 0.15, EE), Gasp(0.62, 1.8 * up, 0.8, 0.2, AE), Gasp(0.72, 1.35, 0.35, 0.3, UH), Gasp(0.80, 1.1, 0.0, 0.25, UH), Gasp(1.10, 1.0, 0.0, 0.0, OO)]);
            a.chop(0.045, 0.68 * slow, v(16.5, 20.5), 0.92);
            a.press(1.6);
            a
        }
        // it goes up, and stays there
        "burn" => {
            let mut a = t(1.30);
            say(&mut a, 0.0, 0.8, &[Gasp(0.0, 1.3, 0.0, 0.3, UH), Gasp(0.05, 1.9 * up, 0.9, 0.1, AE), Gasp(0.20, 2.65 * up, 1.0, 0.05, WA), Gasp(0.55, 2.5 * up, 1.0, 0.1, WA), Gasp(0.85, 2.05 * up, 0.75, 0.2, AH), Gasp(1.05, 1.4, 0.2, 0.3, UH), Gasp(1.25, 1.1, 0.0, 0.0, UH)]);
            a
        }
        // all the air there was, and then none
        "gut" => {
            let mut a = t(1.05);
            say(&mut a, 0.0, 0.35, &[Gasp(0.0, 1.35, 0.3, 0.9, UH), Gasp(0.025, 1.25 * up, 1.0, 0.8, any), Gasp(0.11, 0.85, 0.45, 1.0, OO), Gasp(0.20, 0.7, 0.05, 0.75, OO), Gasp(0.36, 0.7, 0.0, 0.0, OO)]);
            // and it does not go in again
            say(&mut a, 0.55, 0.9, &[Gasp(0.0, 1.5, 0.0, 0.0, EE), Gasp(0.06, 1.6, 0.05, 0.30, EE), Gasp(0.15, 1.9 * up, 0.12, 0.42, EE), Gasp(0.20, 1.9, 0.0, 0.02, EE), Gasp(0.27, 1.7, 0.06, 0.34, EE), Gasp(0.36, 1.7, 0.0, 0.0, EE)]);
            a
        }
        // a yelp, and the breath drawn in through the teeth
        "lash" => {
            let mut a = t(0.95);
            say(&mut a, 0.0, 0.6, &[Gasp(0.0, 1.7, 0.2, 0.2, AE), Gasp(0.018, 2.2 * up, 1.0, 0.05, AE), Gasp(0.07, 3.0 * up, 1.0, 0.05, WA), Gasp(0.16, 2.2 * up, 0.7, 0.15, AH), Gasp(0.23, 1.6, 0.0, 0.25, UH), Gasp(0.28, 1.5, 0.0, 0.0, UH)]);
            a.hiss(0.30 * slow, 0.50 * slow, 5200.0 * size, 6900.0 * size, 0.35, 0.12, 0.55);
            a.hiss(0.30 * slow, 0.50 * slow, 2600.0 * size, 3300.0 * size, 0.3, 0.12, 0.20);
            a
        }
        // teeth that will not keep still
        "cold" => {
            let mut a = t(1.15);
            say(&mut a, 0.0, 0.45, &[Gasp(0.0, 1.5, 0.0, 0.7, UH), Gasp(0.05, 1.75 * up, 0.55, 0.6, UH), Gasp(0.40, 1.5 * up, 0.6, 0.45, OO), Gasp(0.75, 1.35, 0.4, 0.45, EE), Gasp(1.05, 1.2, 0.0, 0.0, EE)]);
            a.chop(0.06, 1.1, v(8.5, 10.5), 0.86);
            for i in 0..9 {
                a.chime(0.50 * slow + i as f32 * v(0.050, 0.062), v(1900.0, 2500.0), 0.004, PLANK, v(0.10, 0.26));
            }
            a
        }
        // there is a way for some of it, and it is wet
        "choke" => {
            let mut a = t(1.20);
            say(&mut a, 0.0, 1.0, &[Gasp(0.0, 0.9, 0.2, 0.3, MM), Gasp(0.05, 0.62, 1.0, 0.25, UH), Gasp(0.22, 0.50, 0.7, 0.4, OO), Gasp(0.30, 0.45, 0.02, 0.1, MM), Gasp(0.40, 0.62, 0.8, 0.5, UH), Gasp(0.70, 0.42, 0.6, 0.6, OO), Gasp(1.10, 0.35, 0.0, 0.0, OO)]);
            a.chop(0.0, 1.4, v(27.0, 34.0), 0.62);
            for _ in 0..8 {
                a.blob(v(0.08, 0.95), v(0.03, 0.06), v(240.0, 420.0), v(420.0, 800.0), v(0.10, 0.25));
            }
            a
        }
        // through shut teeth: a bullet, a club, a fall
        "hit" => {
            let mut a = t(0.55);
            say(&mut a, 0.0, 0.7, &[Gasp(0.0, 1.5, 0.3, 0.5, MM), Gasp(0.02, 1.75 * up, 1.0, 0.25, any), Gasp(0.09, v(1.3, 1.9) * up, 1.0, 0.2, any), Gasp(0.20, 1.0, 0.5, 0.35, UH), Gasp(0.30, 0.8, 0.0, 0.3, OO), Gasp(0.48, 0.8, 0.0, 0.0, OO)]);
            a
        }
        // opened up: it takes a moment, and then it is long
        "cut" => {
            let mut a = t(1.05);
            say(&mut a, 0.0, 0.55, &[Gasp(0.0, 1.4, 0.0, 0.75, EE), Gasp(0.09, 1.6, 0.2, 0.3, AE), Gasp(0.16, 2.2 * up, 1.0, 0.1, WA), Gasp(0.38, 1.95 * up, 0.9, 0.12, AH), Gasp(0.62, 1.4, 0.45, 0.25, UH), Gasp(0.80, 1.1, 0.0, 0.3, OO), Gasp(1.0, 1.0, 0.0, 0.0, OO)]);
            a
        }
        // the last of it, going out by itself
        "last" => {
            let mut a = t(1.45);
            say(&mut a, 0.0, 0.4, &[Gasp(0.0, 1.15, 0.3, 0.5, UH), Gasp(0.04, 1.2, 0.7, 0.45, UH), Gasp(0.30, 0.9, 0.35, 0.6, UH), Gasp(0.70, 0.62, 0.12, 0.5, OO), Gasp(1.35, 0.5, 0.0, 0.0, OO)]);
            a.chop(0.35, 1.3, 13.0, 0.35);
            a
        }
        // startled: short, and that is all
        "start" => {
            let mut a = t(0.42);
            say(&mut a, 0.0, 0.15, &[Gasp(0.0, 1.35, 0.1, 0.5, UH), Gasp(0.03, 1.6 * up, 0.9, 0.2, AH), Gasp(0.11, 1.85 * up, 0.8, 0.15, AH), Gasp(0.20, 1.5, 0.15, 0.3, UH), Gasp(0.34, 1.3, 0.0, 0.0, UH)]);
            a
        }
        _ => return None,
    })
}

/// Make one of them by its name; nothing, if it is not one of these.
pub fn make(name: &str, take: u32) -> Option<Vec<i16>> {
    let v = recipe(name, take)?;
    Some(if round(name) { v } else { trim(v) })
}
/// What nobody can hear any more is cut off: it only keeps a player busy.
fn trim(mut v: Vec<i16>) -> Vec<i16> {
    let n = v.iter().rposition(|x| x.unsigned_abs() > 22).map_or(0, |i| i + 33);
    v.truncate(n.max(256));
    v
}
fn recipe(name: &str, take: u32) -> Option<Vec<i16>> {
    let seed = hash_str(0, name) ^ (take as u64) << 40;
    if name.starts_with("cry.iron.") || name.starts_with("arm.iron.") {
        return iron::make(name, seed);
    }
    if name.starts_with("arm.mill.") {
        return mill::make(name, seed);
    }
    if let Some(n) = name.strip_prefix("cry.") {
        let (what, who) = n.split_once('.').unwrap_or((n, "0"));
        let mut a = cry(what, who.parse().unwrap_or(0), seed)?;
        // (whoever cries out does it with the whole of their throat)
        a.edge(2100.0, match what { "burn" | "shock" | "lash" | "cut" => 3.2, "hit" | "choke" => 2.2, _ => 1.0 });
        a.press(1.5);
        a.slaps(&[(0.021, 2200.0, 0.10), (0.047, 1500.0, 0.07)]);
        return Some(a.out(0.05).done(match what { "last" | "gut" | "cold" => 0.55, "start" => 0.6, _ => 0.8 }));
    }
    let mut p = name.strip_prefix("arm.")?.split('.');
    let (what, rest) = (p.next()?, p.collect::<Vec<_>>());
    let of = |i: usize| rest.get(i).and_then(|s| s.parse::<u8>().ok());
    let (x, z) = (of(0).unwrap_or(0), of(2).unwrap_or(0));
    let who = of(1).and_then(|m| Maker::ALL.get(m as usize).copied());
    let stuff = rest.first().copied().unwrap_or("");
    let h = hand(who);
    let mut g = Rng::new(seed ^ 7);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Tape::new(s, seed);
    Some(match what {
        // ---- it goes off
        "shot" => shot(seed, x as usize, who, z).done(if z == 2 { 0.5 } else { 0.97 }),
        "far" => {
            let near = shot(seed, x as usize, who, 1);
            let v = near.afar([1.9, 2.8, 2.5, 3.2][(x as usize).min(3)], [1.15, 1.0, 0.85, 0.65][(x as usize).min(3)], seed).done(0.9);
            v.chunks(2).map(|c| ((c[0] as i32 + c[c.len() - 1] as i32) / 2) as i16).collect()
        }
        "ray" => ray(seed, Harm::ALL.get(x as usize).copied().unwrap_or(Harm::Plasma), who, z == 1).done(if z == 1 { 0.95 } else { 0.82 }),
        "string" => {
            let mut a = t(0.6);
            if x == 0 {
                a.pluck(0.0, 88.0 * h.tone * v(0.97, 1.03), 0.24, 0.45, 1.1);
                a.chime(0.002, 205.0 * h.tone, 0.022, PLANK, 0.9);
                a.thump(0.0, 190.0, 78.0, 0.010, 0.026, 0.8);
                a.tick(0.004, &h, 1.4, 0.18);
                a.tear(0.0, 2700.0, 1100.0, 0.45, 0.005, 0.026, 1.3);
                // (some of them are known for it)
                a.chime(0.004, h.tone * 0.5, 0.55, h.ring, if matches!(who, Some(Maker::Shirakawa | Maker::Sethar)) { 0.34 } else { 0.10 });
            } else {
                a.clunk(0.0, &h, 0.9, 0.9);
                a.pluck(0.001, 61.0 * h.tone * v(0.97, 1.03), 0.17, 0.80, 1.2);
                a.thump(0.0, 210.0, 66.0, 0.012, 0.036, 1.3);
                a.chime(0.003, h.tone * 0.8, 0.9, h.ring, 0.26);
                a.tear(0.002, 2700.0, 1000.0, 0.5, 0.004, 0.024, 1.4);
            }
            a.press(1.8);
            a.out(0.08).done(if x == 0 { 0.55 } else { 0.72 })
        }
        // it goes off again, over there: `x` is what with
        "burst" => {
            let how = if rest.is_empty() { Harm::Blast } else { Harm::ALL.get(x as usize).copied().unwrap_or(Harm::Blast) };
            let mut a = t(2.6);
            a.clap(0.0, 0.0042, 1.4);
            a.thump(0.0, 160.0, 34.0, 0.030, 0.13, 1.8);
            a.tear(0.0, 3000.0, 600.0, 1.2, 0.0003, 0.050, 2.9);
            a.tear(0.0, 760.0, 130.0, 1.1, 0.001, 0.15, 2.9);
            a.tear(0.03, 1100.0, 140.0, 1.1, 0.05, 0.38, 0.9);
            match how {
                Harm::Fire | Harm::Plasma => { a.tear(0.02, 700.0, 240.0, 0.9, 0.06, 0.26, 1.2); for _ in 0..22 { a.tear(v(0.1, 1.5), v(1400.0, 5000.0), 1000.0, 0.8, 0.0005, 0.005, v(0.1, 0.5)); } }
                Harm::Shock => { a.sparks(0.0, 0.8, 320.0, 40.0, 1.3, |t| (1.0 - t).powi(2)); a.hold(0.0, 0.6, 100.0, 96.0, 0.9, 0.002, 0.55, (0.0, 0.0), 0.35); }
                Harm::Cold => { for _ in 0..34 { a.chime(v(0.0, 1.0), v(1900.0, 7600.0), v(0.01, 0.07), BAR, v(0.05, 0.3)); } a.tear(0.01, 7000.0, 4200.0, 0.8, 0.02, 0.22, 0.9); }
                Harm::Acid => { for _ in 0..16 { a.blob(v(0.03, 0.8), v(0.04, 0.10), v(180.0, 420.0), v(500.0, 1100.0), v(0.2, 0.6)); } a.tear(0.05, 5400.0, 3600.0, 0.8, 0.10, 0.35, 0.5); }
                Harm::Sonic => for (f, w) in [(93.0, 1.0), (99.5, 1.0), (186.0, 0.5), (1871.0, 0.2)] { a.hold(0.0, 1.0, f, f * 0.9, 0.5, 0.003, 0.95, (0.0, 0.0), w); },
                Harm::Force => { a.slide(0.0, 0.9, 70.0, 20.0, 0.0, 0.002, 2.4); a.hold(0.05, 0.8, 48.0, 110.0, 0.1, 0.4, 0.2, (0.0, 0.0), 0.6); }
                // earth and slates coming down again
                _ => { a.patter(0.25, 1.4, 26, 240.0, 1900.0, 0.010, 0.30); a.tear(0.2, 1500.0, 600.0, 0.9, 0.25, 0.30, 0.20); }
            }
            a.press(4.2);
            a.slaps(&[(0.0062, 1800.0, 0.3), (v(0.07, 0.09), 900.0, 0.22), (v(0.19, 0.24), 600.0, 0.18), (v(0.36, 0.44), 420.0, 0.14)]);
            a.out(0.4).done(1.0)
        }

        // what it is loaded with, over whatever it says anyway: by the number of its `Load`
        "with" => {
            let mut a = t(0.55);
            match x {
                1 => { a.sparks(0.0, 0.26, 260.0, 70.0, 1.6, |t| (1.0 - t).powf(1.3)); a.slide(0.0, 0.05, 5200.0, 700.0, 0.8, 0.0003, 0.5); }
                2 => { a.tear(0.0, 1700.0, 380.0, 0.9, 0.008, 0.075, 1.6); for _ in 0..8 { a.tear(v(0.03, 0.4), v(1800.0, 5200.0), 1300.0, 0.8, 0.0004, 0.004, v(0.2, 0.7)); } }
                3 => { a.tear(0.0, 5200.0, 3700.0, 0.6, 0.004, 0.055, 0.9); for i in 0..10 { a.chime(i as f32 * v(0.004, 0.026), v(2300.0, 6600.0), v(0.010, 0.040), BAR, v(0.10, 0.32)); } }
                4 => { a.tear(0.0, 1300.0, 480.0, 0.4, 0.002, 0.030, 1.2); a.tear(0.02, 4800.0, 3300.0, 0.7, 0.03, 0.09, 0.6); for _ in 0..7 { a.blob(v(0.02, 0.3), v(0.02, 0.05), v(300.0, 600.0), v(800.0, 1600.0), v(0.15, 0.4)); } }
                5 => { a.slide(0.0, 0.17, 1700.0, 260.0, 0.5, 0.0006, 0.8); a.slide(0.0, 0.17, 1713.0, 262.0, 0.5, 0.0006, 0.6); a.tear(0.0, 3600.0, 900.0, 0.8, 0.0004, 0.020, 0.7); }
                6 => for (f, w) in [(311.0, 0.7), (329.0, 0.7), (622.0, 0.3), (1867.0, 0.15)] { a.hold(0.0, 0.42, f, f * 0.97, 0.3, 0.004, 0.40, (0.0, 0.0), w); },
                7 => { a.thump(0.0, 130.0, 36.0, 0.030, 0.075, 1.5); a.tear(0.0, 480.0, 130.0, 0.9, 0.002, 0.060, 1.2); }
                8 => { a.tear(0.0, 4600.0, 3100.0, 0.5, 0.006, 0.060, 1.0); a.chime(0.0, 1240.0, 0.014, PLANK, 0.5); }
                9 => { a.clap(0.011, 0.0007, 1.4); a.tear(0.011, 2700.0, 800.0, 0.9, 0.0003, 0.020, 1.5); a.thump(0.011, 190.0, 60.0, 0.012, 0.035, 1.0); }
                _ => { a.hold(0.0, 0.34, 96.0, 78.0, 0.6, 0.008, 0.28, (6.0, 0.05), 0.8); for i in 0..5 { a.blob(i as f32 * v(0.025, 0.055), 0.06, v(170.0, 290.0), v(380.0, 700.0), 0.5); } }
            }
            a.press(1.6);
            a.out(0.08).done(0.62)
        }

        // ---- hands at work on it
        "magout" => { let mut a = t(0.26); a.tick(0.0, &h, 0.9, 0.7); a.rub(0.012, 0.085, 1500.0, 2700.0, &h, 0.75); a.clunk(0.094, &h, 0.7, 0.45); a.firm(0.03, 0.42) }
        "magin" => { let mut a = t(0.26); a.rub(0.0, 0.024, 2500.0, 1300.0, &h, 0.6); a.clunk(0.018, &h, 0.95, 1.1); a.tick(0.026, &h, 0.8, 0.75); a.firm(0.03, 0.56) }
        "back" => { let mut a = t(0.24); a.rub(0.0, 0.036, 1500.0, 3300.0, &h, 0.9); a.clunk(0.031, &h, 0.75, 0.85); a.spring(0.032, 1150.0 * h.tone, 0.30 * (1.0 - h.soft)); a.firm(0.03, 0.52) }
        "forth" => { let mut a = t(0.24); a.rub(0.0, 0.016, 3300.0, 1500.0, &h, 0.8); a.clunk(0.011, &h, 0.9, 1.2); a.tick(0.017, &h, 0.7, 0.8); a.firm(0.03, 0.60) }
        "shellin" => { let mut a = t(0.18); a.tick(0.0, &h, 1.5, 0.30); a.rub(0.001, 0.024, 900.0, 1700.0, &h, 0.45); a.chime(0.021, v(820.0, 940.0), 0.012, BAR, 0.7); a.clunk(0.022, &h, 0.7, 0.62); a.firm(0.03, 0.44) }
        "latch" => { let mut a = t(0.15); a.tick(0.0, &h, 1.1, 0.8); a.tick(v(0.024, 0.032), &h, 0.8, 0.6); a.firm(0.03, 0.42) }
        "shut" => { let mut a = t(0.34); a.clunk(0.0, &h, 1.25, 1.3); a.tick(0.005, &h, 0.9, 0.8); a.thump(0.0, 220.0, 82.0, 0.010, 0.026, 0.8); a.firm(0.04, 0.66) }
        // grains, each of them heard
        "powder" => { let mut a = t(0.55); a.tick(0.0, &h, 1.0, 0.4); let mut q = 0.03; while q < 0.42 { let k = ((q - 0.03) / 0.39 * PI).sin(); a.tear(q, v(2600.0, 7400.0), 2200.0, 0.8, 0.0002, 0.0014, k * v(0.2, 1.0)); q += v(0.0008, 0.004); } a.tick(0.45, &h, 1.3, 0.3); a.out(0.04).done(0.34) }
        "ram" => {
            let mut a = t(0.32);
            // the barrel sings higher the less of it is left
            a.hiss(0.0, 0.085, 420.0, 980.0, 0.22, 0.03, 1.0);
            a.rub(0.0, 0.085, 1400.0, 2200.0, &h, 0.40);
            a.thump(0.072, 260.0, 92.0, 0.010, 0.022, 1.0);
            a.tear(0.072, 760.0, 300.0, 0.8, 0.0006, 0.014, 1.1);
            a.chime(0.073, 1650.0 * h.tone, 0.035, BAR, 0.26);
            a.out(0.04).done(0.48)
        }
        "cock" => { let mut a = t(0.22); a.tick(0.0, &h, 1.2, 0.6); a.rub(0.004, 0.045, 1800.0, 2600.0, &h, 0.30); a.tick(0.052, &h, 0.85, 1.0); a.clunk(0.052, &h, 0.6, 0.45); a.spring(0.053, 1700.0 * h.tone, 0.22); a.firm(0.03, 0.46) }
        "cellout" => { let mut a = t(0.55); a.tick(0.0, &h, 0.9, 0.8); a.hold(0.01, 0.34, 1320.0 * h.tone, 190.0 * h.tone, 0.22, 0.01, 0.30, (0.0, 0.0), 0.36); a.rub(0.05, 0.10, 1300.0, 2400.0, &h, 0.6); a.tear(0.06, 5200.0, 3600.0, 0.7, 0.03, 0.05, 0.30); a.clunk(0.15, &h, 0.8, 0.4); a.out(0.05).done(0.42) }
        "cellin" => { let mut a = t(0.78); a.rub(0.0, 0.07, 2300.0, 1300.0, &h, 0.5); a.clunk(0.068, &h, 0.9, 1.0); a.snap(0.074, 0.5); a.hold(0.08, 0.42, 172.0 * h.tone, 1480.0 * h.tone, 0.28, 0.10, 0.10, (0.0, 0.0), 0.34); a.chime(0.47, 1760.0 * h.tone, 0.055, &[(1.0, 1.0, 0.7), (2.0, 0.7, 0.3)], 0.5); a.firm(0.08, 0.46) }
        // pawl over ratchet, and something inside that turns
        "crank" => { let mut a = t(0.52); let mut q = 0.0; let mut gap = v(0.060, 0.068); while q < 0.40 { a.tick(q, &h, v(1.0, 1.2), v(0.65, 0.95)); a.tear(q, 1100.0, 420.0, 0.7, 0.0004, 0.007, 0.9); q += gap; gap *= 0.955; } a.hold(0.0, 0.46, 74.0, 96.0, 0.6, 0.05, 0.12, (16.0, 0.04), 0.07); a.firm(0.05, 0.50) }
        // horn on string
        "nock" => { let mut a = t(0.26); a.chime(0.0, v(860.0, 960.0), 0.012, PLANK, 0.9); a.tear(0.0, 3200.0, 1500.0, 0.7, 0.0002, 0.003, 0.7); a.pluck(0.004, 118.0, 0.22, 0.35, 0.30); a.firm(0.04, 0.34) }
        "slap" => { let mut a = t(0.20); a.tear(0.0, 1700.0, 700.0, 0.8, 0.0004, 0.010, 1.9); a.thump(0.0, 240.0, 105.0, 0.008, 0.014, 0.7); a.clunk(0.0015, &h, 1.0, 0.8); a.patter(0.01, 0.06, 3, 1500.0, 3400.0, 0.006, 0.25); a.firm(0.03, 0.54) }
        // there is nothing in it
        "dry" => { let mut a = t(0.16); a.tick(0.0, &h, 0.85, 1.0); a.chime(0.0, 470.0 * h.tone, 0.010, PLANK, 0.6); a.spring(0.002, 2100.0 * h.tone, 0.14); a.firm(0.03, 0.55) }
        // the switch closes, and what is in the cell is not enough to jump the gap
        "dead" => { let mut a = t(0.42); a.tick(0.0, &h, 0.8, 1.0); a.hold(0.004, 0.30, 104.0, 58.0, 0.7, 0.006, 0.28, (0.0, 0.0), 0.18); for (q, w) in [(0.022, 0.34), (0.075, 0.22), (0.175, 0.13)] { a.snap(q * v(0.9, 1.1), w); } a.dull(5200.0); a.press(1.7); a.out(0.05).done(0.52) }
        // leather, and what was in it
        "draw" => { let mut a = t(0.42); a.hiss(0.0, 0.20, 600.0, 1700.0, 0.6, 0.05, 1.2); a.hiss(0.01, 0.17, 2400.0, 4200.0, 0.5, 0.06, 0.45); a.tick(0.02, &h, 1.0, 0.25); a.tick(0.16, &h, 1.1, 0.75); a.patter(0.15, 0.12, 4, 1600.0, 4200.0, 0.006, 0.30); a.firm(0.05, 0.50) }
        "unsheathe" => {
            let mut a = t(0.85);
            let m = hand(Some(who.unwrap_or(Maker::Shirakawa)));
            a.rub(0.0, 0.24, 2100.0, 5600.0, &m, 1.0);
            // it begins to sing before it is out
            for (f, d, w) in [(2140.0, 0.16, 0.45), (3320.0, 0.20, 0.40), (5130.0, 0.15, 0.30)] { a.hold(0.05, d * 2.6, f * v(0.99, 1.01), f * 1.012, 0.0, 0.14, d * 2.0, (0.0, 0.0), w * 0.32); }
            a.chime(0.23, m.tone.sqrt() * 1.6, 0.7, m.ring, 0.24);
            a.out(0.10).done(0.36)
        }
        "drop" => { let mut a = t(0.85); let mut q = 0.0; for (gap, w, s) in [(v(0.10, 0.14), 1.2, 1.5), (v(0.07, 0.10), 0.8, 1.15), (v(0.05, 0.07), 0.5, 0.95), (0.05, 0.35, 0.85)] { a.clunk(q, &h, s * v(0.94, 1.06), w); a.tick(q + 0.004, &h, s, w * 0.7); q += gap; } a.patter(0.03, 0.46, 9, 900.0, 3600.0, 0.012, 0.40); a.firm(0.08, 0.68) }
        // on stone, and then on stone again. 1: paper, with a brass foot to it. 2: a magazine, 3: a cell. After that, on what: 1 boards, 2 earth or carpet, 3 iron
        "case" | "cases" => {
            let (one, on) = (what == "case", of(1).unwrap_or(0));
            let mut a = t(if one { 0.65 } else { 0.95 });
            for i in 0..if one { 1 } else { 5 } {
                let (mut q, mut gap, mut w) = (if one { 0.0 } else { i as f32 * v(0.012, 0.055) }, v(0.085, 0.150), v(0.8, 1.0));
                let f = match x { 0 => v(3900.0, 5600.0), 1 => v(820.0, 1100.0), 2 => v(620.0, 760.0), _ => v(1100.0, 1350.0) };
                for _ in 0..if on == 2 { 2 } else { 6 } {
                    match (x, on) {
                        (_, 2) => { a.tear(q, 620.0, 300.0, 0.7, 0.0008, 0.012, w * 1.2); a.chime(q, f, 0.004, BAR, w * 0.12); }
                        (0, _) => { a.chime(q, f * v(0.97, 1.03), 0.030, &[(1.0, 1.0, 0.8), (1.62, 0.6, 0.45), (2.37, 0.4, 0.3)], w); a.tear(q, 9000.0, 5200.0, 0.8, 0.0002, 0.0012, w * 0.6); }
                        (1, _) => { a.chime(q, f * v(0.95, 1.05), 0.010, PLANK, w); a.chime(q, 3900.0, 0.007, BAR, w * 0.35); a.tear(q, 1500.0, 700.0, 0.8, 0.0003, 0.004, w * 0.7); }
                        _ => { a.clunk(q, &h, 0.8, w * 1.1); a.chime(q, f, 0.022, BAR, w * 0.5); }
                    }
                    if on == 1 { a.chime(q, v(230.0, 290.0), 0.022, PLANK, w * 0.7); }
                    if on == 3 { a.chime(q, v(700.0, 820.0), 0.09, BAR, w * 0.35); }
                    q += gap;
                    gap *= 0.62;
                    w *= if x >= 2 { 0.45 } else { 0.68 };
                }
            }
            a.out(0.06).done(match (x, on) { (_, 2) => 0.16, (2 | 3, _) => 0.5, _ => if one { 0.30 } else { 0.42 } })
        }

        // ---- current
        "touch" => {
            let mut a = t(1.05);
            // it jumps before it touches
            a.clap(0.0, 0.00024, 2.6);
            for q in [0.0, 0.0009, 0.0026, 0.0055] { a.snap(q, 2.4); }
            a.tear(0.0, 5200.0, 1800.0, 1.1, 0.0002, 0.009, 2.4);
            a.thump(0.0, 210.0, 62.0, 0.012, 0.035, 1.6);
            // over and over, as fast as the thing can fill itself
            a.sparks(0.008, 0.46, 134.0, 82.0, 2.5, |k| (0.80 + 0.30 * k) * (1.0 - k).powf(0.30));
            // and under it every muscle there is, all of them at once and none of them asked
            let mut b = t(0.62);
            b.hold(0.0, 0.52, 100.0, 97.0, 0.95, 0.003, 0.10, (0.0, 0.0), 0.9);
            b.hold(0.0, 0.52, 200.0, 194.0, 0.8, 0.003, 0.10, (0.0, 0.0), 0.5);
            b.tear(0.0, 420.0, 300.0, 0.4, 0.002, 0.30, 1.0);
            b.chop(0.0, 0.56, 25.0, 0.72);
            b.dull(1900.0);
            a.lay(&b, 0.0, 0.62);
            // what is left of it is a smell
            a.tear(0.26, 5600.0, 3900.0, 0.6, 0.10, 0.12, 0.42);
            a.sparks(0.49, 0.30, 26.0, 9.0, 0.8, |k| 1.0 - k);
            a.press(3.0);
            a.out(0.10).done(0.90)
        }
        // it finds a way that is not through anybody, and says so
        "spit" => {
            let mut a = t(0.46);
            let n = 3 + (seed >> 40) as i32 % 3;
            let mut q = 0.0;
            for i in 0..n { a.snap(q, if i == 0 { 2.2 } else { v(0.8, 1.9) }); a.tear(q, 6500.0, 3000.0, 1.0, 0.0002, 0.0055, 1.2); q += v(0.007, 0.036); }
            a.sparks(0.003, 0.24, 170.0, 38.0, 1.3, |k| (1.0 - k).powf(0.7));
            a.hold(0.0, 0.22, 100.0, 99.0, 0.95, 0.002, 0.16, (0.0, 0.0), 0.30);
            a.chime(0.0, v(1700.0, 2150.0), 0.030, BAR, 0.18);
            a.press(2.6);
            a.out(0.06).done(0.74)
        }

        // ---- edges, weights, and the end of a lash
        "whip" => {
            // the last hand's breadth of it goes faster than sound
            let mut a = t(0.85);
            a.clap(0.0, 0.00013, 2.4);
            a.clap(0.0008, 0.00013, -2.0);
            a.tear(0.0, 7800.0, 2900.0, 1.1, 0.0002, 0.0055, 2.4);
            a.tear(0.001, 2600.0, 900.0, 0.9, 0.0004, 0.024, 1.3);
            a.tear(0.010, 1500.0, 420.0, 0.5, 0.012, 0.045, 0.45);
            a.press(2.0);
            a.slaps(&[(0.0051, 3200.0, 0.32), (v(0.045, 0.06), 2000.0, 0.24), (v(0.11, 0.14), 1300.0, 0.17), (v(0.21, 0.26), 900.0, 0.12)]);
            a.out(0.10).done(0.92)
        }
        "lash" => { let mut a = t(0.7); a.clap(0.0, 0.00013, 2.0); a.tear(0.0, 8200.0, 2600.0, 1.1, 0.0002, 0.006, 2.0); a.tear(0.001, 1500.0, 600.0, 0.7, 0.0005, 0.016, 1.5); a.thump(0.0, 240.0, 96.0, 0.010, 0.018, 0.8); a.tear(0.012, 900.0, 420.0, 0.35, 0.010, 0.040, 0.45); a.press(2.6); a.slaps(&[(0.0047, 2800.0, 0.26), (v(0.05, 0.07), 1600.0, 0.13)]); a.out(0.08).done(0.86) }
        // 0 a knife, 1 a sword, 2 an axe, 3 a point, 4 teeth on a chain
        "cut" => {
            let k = x.min(4) as f32;
            let mut a = t(0.5);
            a.tear(0.0, 5200.0 - 600.0 * k, 1800.0, 0.6, 0.0012, 0.018 + 0.004 * k, 1.3);
            // cloth and then what is in it
            a.tear(0.010, 1500.0 - 140.0 * k, 480.0, 0.35, 0.006, 0.034 + 0.006 * k, 1.0 + 0.15 * k);
            for i in 0..3 { a.blob(0.028 + i as f32 * v(0.016, 0.03), 0.045, v(220.0, 380.0), v(420.0, 800.0), 0.20 + 0.05 * k); }
            a.slide(0.004, 0.08, 190.0 - 22.0 * k, 66.0, 0.05, 0.001, 0.25 + 0.28 * k);
            match x { 1 => a.chime(0.0, 1.45, 0.4, hand(Some(who.unwrap_or(Maker::Shirakawa))).ring, 0.16), 2 => a.chime(0.006, 235.0, 0.020, PLANK, 0.7), 3 => a.tear(0.0, 900.0, 1500.0, 0.3, 0.02, 0.02, 0.5), 4 => for i in 0..7 { a.tick(i as f32 * v(0.012, 0.018), &h, 1.0, 0.5); a.tear(i as f32 * 0.015, 1300.0, 600.0, 0.5, 0.001, 0.008, 0.7); }, _ => {} }
            a.press(1.5);
            a.out(0.06).done(0.70)
        }
        // 0 a cudgel, 1 an iron head, 2 a plank, flat on, 3 a bat
        "club" => {
            let mut a = t(0.42);
            let (f, d, clap) = [(265.0, 0.020, 0.8), (190.0, 0.026, 0.7), (520.0, 0.015, 2.2), (390.0, 0.034, 1.2)][(x as usize).min(3)];
            a.chime(0.0, f * v(0.95, 1.05), d, PLANK, 1.1);
            a.tear(0.0, 3400.0, 1300.0, 1.0, 0.0002, 0.0075, clap * 1.9);
            a.tear(0.0, 1300.0, 520.0, 0.7, 0.0004, 0.015, 1.5);
            a.thump(0.0, 205.0, 62.0, 0.014, 0.034, 1.0);
            a.tear(0.002, 640.0, 260.0, 0.6, 0.001, 0.026, 0.9);
            if x == 1 { a.chime(0.0, 0.9, 0.7, hand(Some(who.unwrap_or(Maker::Eisenbart))).ring, 0.34); }
            a.press(1.7);
            a.out(0.05).done(0.82)
        }
        // what holds a person up gives way
        "crunch" => {
            let mut a = t(0.6);
            a.thump(0.0, 190.0, 48.0, 0.018, 0.050, 1.4);
            a.tear(0.0, 1100.0, 260.0, 0.7, 0.0005, 0.034, 1.9);
            let mut q = 0.002;
            for i in 0..13 { a.chime(q, v(900.0, 2600.0), 0.0040, PLANK, v(0.6, 1.5) * (1.0 - i as f32 * 0.05)); a.tear(q, v(1900.0, 4200.0), 1100.0, 0.8, 0.0002, 0.0032, v(0.9, 2.2)); q += v(0.002, 0.014); }
            for i in 0..4 { a.blob(0.05 + i as f32 * v(0.02, 0.05), 0.06, v(170.0, 300.0), v(320.0, 600.0), 0.28); }
            a.press(1.9);
            a.out(0.08).done(0.90)
        }
        // iron on iron, or on a wall
        "clash" => { let mut a = t(1.0); let k = v(0.93, 1.08); a.tear(0.0, 6200.0, 2200.0, 1.0, 0.0002, 0.0045, 1.5); a.chime(0.0, 640.0 * k, 0.07, BAR, 0.6); a.chime(0.0, 1240.0 * k, 0.17, &[(1.0, 0.8, 0.45), (1.37, 1.0, 0.45), (1.83, 0.9, 0.5), (2.46, 0.8, 0.45), (3.18, 0.6, 0.4), (4.07, 0.45, 0.3), (5.21, 0.3, 0.2)], 0.8); a.slide(0.0, 0.07, 240.0, 110.0, 0.1, 0.0006, 0.6); a.rub(0.012, 0.10, 3400.0, 5200.0, &hand(None), 0.35); a.press(1.6); a.out(0.15).done(0.72) }
        // a good deal of it, on its way
        "heave" => { let mut a = t(0.55); a.hiss(0.0, 0.46, 190.0, 620.0, 0.5, 0.20, 1.2); a.hiss(0.04, 0.38, 520.0, 1500.0, 0.45, 0.19, 0.5); a.slide(0.10, 0.30, 74.0, 52.0, 0.0, 0.14, 0.5); a.out(0.08).done(0.46) }

        // ---- what the rest of them do to people
        "burn" => { let mut a = t(1.0); a.tear(0.0, 1300.0, 330.0, 0.9, 0.006, 0.055, 1.5); a.slide(0.0, 0.16, 110.0, 52.0, 0.0, 0.003, 0.8); a.tear(0.02, 6200.0, 4000.0, 0.7, 0.04, 0.17, 0.95); for _ in 0..26 { a.tear(v(0.02, 0.8), v(2400.0, 7000.0), 1700.0, 0.8, 0.0003, 0.0025, v(0.1, 0.7)); } a.dull(9000.0); a.press(1.5); a.out(0.15).done(0.66) }
        "freeze" => { let mut a = t(1.1); a.tear(0.0, 5600.0, 7600.0, 0.6, 0.012, 0.20, 0.9); a.clap(0.0, 0.0002, 0.7); let mut q = 0.0; for _ in 0..34 { a.chime(q, v(1900.0, 7600.0), v(0.004, 0.030), BAR, v(0.10, 0.42) * (1.0 - q)); q += v(0.004, 0.045); } a.slide(0.0, 0.09, 150.0, 72.0, 0.0, 0.001, 0.6); for i in 0..5 { a.tear(0.1 + i as f32 * v(0.06, 0.13), 2400.0, 3600.0, 0.4, 0.012, 0.012, 0.35); } a.dull(9500.0); a.out(0.15).done(0.56) }
        "fizz" => { let mut a = t(1.4); a.tear(0.0, 1200.0, 380.0, 0.4, 0.001, 0.030, 1.3); a.tear(0.0, 5600.0, 3300.0, 0.8, 0.05, 0.32, 0.9); for _ in 0..30 { a.blob(v(0.02, 1.1), v(0.015, 0.05), v(400.0, 900.0), v(900.0, 2200.0), v(0.05, 0.30)); } for _ in 0..40 { a.tear(v(0.03, 1.2), v(3800.0, 8200.0), 3000.0, 0.8, 0.0003, 0.002, v(0.05, 0.35)); } a.dull(7600.0); a.out(0.2).done(0.48) }
        "hum" => { let mut a = t(0.95); for (f, w) in [(93.0, 0.9), (99.0, 0.9), (187.0, 0.4), (1410.0, 0.12), (1497.0, 0.12)] { a.hold(0.0, 0.85, f, f * 0.96, 0.5, 0.004, 0.78, (0.0, 0.0), w); } a.slide(0.0, 0.14, 130.0, 42.0, 0.0, 0.001, 1.2); a.tear(0.0, 700.0, 240.0, 0.6, 0.001, 0.030, 0.8); a.press(1.4); a.out(0.1).done(0.70) }
        // star fire and light: through, and the edges of it shut again
        "sear" => { let mut a = t(0.85); a.clap(0.0, 0.0004, 1.0); a.slide(0.0, 0.10, 900.0, 160.0, 0.5, 0.0005, 0.8); a.tear(0.0, 3000.0, 700.0, 0.9, 0.0004, 0.030, 1.4); a.tear(0.01, 7000.0, 4600.0, 0.6, 0.03, 0.14, 0.9); a.slide(0.0, 0.12, 140.0, 48.0, 0.0, 0.001, 1.0); for _ in 0..14 { a.tear(v(0.03, 0.6), v(2600.0, 6000.0), 1800.0, 0.8, 0.0003, 0.002, v(0.1, 0.5)); } a.dull(8500.0); a.press(1.6); a.out(0.12).done(0.72) }
        "shove" => { let mut a = t(0.7); a.thump(0.0, 160.0, 38.0, 0.030, 0.085, 1.8); a.tear(0.0, 620.0, 140.0, 0.9, 0.0015, 0.065, 2.2); a.tear(0.0, 2100.0, 700.0, 0.6, 0.0006, 0.014, 1.4); a.press(1.7); a.out(0.1).done(0.84) }
        "sting" => { let mut a = t(0.45); a.tear(0.0, 3400.0, 1400.0, 0.6, 0.0004, 0.007, 1.3); a.chime(0.0, 540.0, 0.010, PLANK, 0.7); a.tear(0.012, 6600.0, 5200.0, 0.5, 0.02, 0.06, 0.5); a.blob(0.02, 0.06, 260.0, 520.0, 0.3); a.out(0.05).done(0.50) }
        // it takes
        "catch" => { let mut a = t(1.2); a.tear(0.0, 720.0, 230.0, 0.9, 0.035, 0.15, 2.4); a.slide(0.0, 0.34, 92.0, 52.0, 0.05, 0.04, 0.8); a.tear(0.01, 2100.0, 800.0, 0.7, 0.045, 0.12, 1.0); for _ in 0..16 { a.tear(v(0.08, 0.95), v(1500.0, 5200.0), 1100.0, 0.8, 0.0004, 0.004, v(0.2, 0.9)); } a.press(1.5); a.out(0.2).done(0.72) }

        // ---- where a bullet stops
        "hit" => {
            let k = [1.0, 1.35, 0.85, 1.6][(of(1).unwrap_or(0) as usize).min(3)];
            let mut a = t(match stuff { "glass" => 1.0, "metal" => 0.95, "water" => 0.85, _ => 0.5 });
            let mut top = 0.72;
            match stuff {
                "flesh" => { a.tear(0.0, 3000.0, 1100.0, 0.9, 0.0002, 0.0065, 2.6); a.thump(0.0, 230.0 / k, 70.0 / k, 0.010, 0.022 * k, 1.1); a.tear(0.002, 980.0, 380.0, 0.45, 0.002, 0.030 * k, 2.0); for i in 0..3 { a.blob(0.022 + i as f32 * v(0.014, 0.034), v(0.03, 0.06), v(190.0, 340.0), v(380.0, 760.0), 0.32); } }
                "wood" => { a.chime(0.0, v(235.0, 330.0) / k.sqrt(), 0.026, PLANK, 1.3); a.tear(0.0, 5200.0, 1500.0, 1.0, 0.0002, 0.0045, 1.5); a.slide(0.0, 0.05, 260.0, 110.0, 0.1, 0.0006, 0.7); a.patter(0.012, 0.16, 6, 1300.0, 3900.0, 0.004, 0.5); }
                "metal" => { let f = v(1050.0, 1650.0) / k.sqrt(); a.tear(0.0, 7800.0, 3000.0, 1.0, 0.0002, 0.0032, 1.5); a.chime(0.0, f, 0.16, &[(1.0, 1.0, 0.7), (1.47, 0.8, 0.45), (2.09, 0.7, 0.5), (2.56, 0.5, 0.35), (3.39, 0.4, 0.25)], 0.9); a.chime(0.0, 310.0, 0.05, BAR, 0.6 * k); a.slide(0.0, 0.04, 300.0, 130.0, 0.1, 0.0005, 0.5); }
                "glass" => { a.tear(0.0, 7200.0, 3800.0, 0.9, 0.0002, 0.012, 1.6); a.chime(0.0, v(1500.0, 2100.0), 0.05, BAR, 0.8); a.patter(0.006, 0.72, 30, 2300.0, 8200.0, 0.030, 0.62); a.tear(0.02, 6000.0, 5000.0, 0.7, 0.02, 0.07, 0.4); }
                "water" => { a.tear(0.0, 3600.0, 900.0, 0.9, 0.001, 0.022, 1.5); a.slide(0.0, 0.10, 520.0, 140.0, 0.0, 0.001, 0.9); a.tear(0.03, 2000.0, 1100.0, 1.0, 0.05, 0.09, 0.8); for _ in 0..12 { a.blob(v(0.05, 0.6), v(0.02, 0.05), v(500.0, 900.0), v(1000.0, 2300.0), v(0.08, 0.30)); } top = 0.60; }
                "soil" => { a.thump(0.0, 190.0 / k, 66.0, 0.010, 0.022 * k, 1.0); a.tear(0.0, 1100.0, 330.0, 0.8, 0.0006, 0.022, 2.4); a.tear(0.015, 2100.0, 900.0, 0.8, 0.02, 0.045, 0.55); a.patter(0.05, 0.25, 6, 700.0, 1900.0, 0.0025, 0.22); top = 0.60; }
                "leaves" => { a.tear(0.0, 4200.0, 2300.0, 0.8, 0.0008, 0.010, 1.0); for i in 0..7 { a.tear(i as f32 * v(0.010, 0.026), v(2600.0, 6200.0), 2100.0, 0.9, 0.002, 0.012, v(0.3, 0.9)); } top = 0.36; }
                "plaster" => { a.tear(0.0, 2800.0, 800.0, 0.9, 0.0003, 0.012, 1.6); a.chime(0.0, v(180.0, 230.0), 0.018, PLANK, 1.0); a.tear(0.01, 2300.0, 1200.0, 0.8, 0.02, 0.06, 0.45); a.patter(0.05, 0.30, 9, 600.0, 2200.0, 0.0035, 0.34); }
                "cloth" => { a.tear(0.0, 1200.0, 380.0, 0.7, 0.0010, 0.018, 1.9); a.thump(0.0, 170.0, 74.0, 0.010, 0.018, 0.7); top = 0.42; }
                // stone, and whatever else does not give
                _ => { a.clap(0.0, 0.00022, 1.1); a.tear(0.0, 5600.0, 2200.0, 1.0, 0.0002, 0.0055, 2.9); a.chime(0.0, v(620.0, 820.0) / k.sqrt(), 0.010, PLANK, 1.0); a.thump(0.0, 330.0, 120.0, 0.008, 0.012 * k, 0.7); a.patter(0.014, 0.26, 11, 2100.0, 6800.0, 0.0035, 0.5); a.tear(0.015, 1900.0, 900.0, 0.8, 0.015, 0.045, 0.40); }
            }
            a.press(if stuff == "stone" { 3.6 } else { 2.3 });
            a.out(0.06).done(top)
        }
        // and where an arrow does: the shaft goes on shaking after the head has come to rest
        "stuck" => {
            let mut a = t(0.62);
            let f = v(168.0, 205.0);
            let shaft = |a: &mut Tape, at: f32, w: f32| { let mut b = t(0.40); b.chime(0.0, f, 0.11, &[(1.0, 1.0, 1.0), (2.0, 0.8, 0.5), (3.02, 0.6, 0.35)], 1.0); b.chop(0.0, 0.38, 47.0, 0.7); a.lay(&b, at, w); };
            match stuff {
                "flesh" => { a.tear(0.0, 2100.0, 620.0, 0.6, 0.0005, 0.010, 1.4); a.slide(0.0, 0.08, 175.0, 62.0, 0.0, 0.0008, 1.4); a.tear(0.006, 680.0, 330.0, 0.35, 0.004, 0.030, 1.0); a.blob(0.03, 0.05, 230.0, 470.0, 0.3); shaft(&mut a, 0.004, 0.14); }
                "wood" => { a.chime(0.0, v(255.0, 315.0), 0.024, PLANK, 1.4); a.tear(0.0, 3400.0, 1200.0, 0.9, 0.0002, 0.004, 1.2); a.slide(0.0, 0.05, 230.0, 96.0, 0.1, 0.0006, 0.9); shaft(&mut a, 0.003, 0.62); }
                "soil" | "leaves" | "cloth" => { a.tear(0.0, 900.0, 300.0, 0.7, 0.0008, 0.016, 1.5); a.slide(0.0, 0.07, 150.0, 68.0, 0.0, 0.001, 1.1); shaft(&mut a, 0.003, 0.25); }
                "water" => { a.tear(0.0, 2600.0, 800.0, 0.8, 0.001, 0.020, 1.2); for _ in 0..5 { a.blob(v(0.03, 0.3), 0.04, v(400.0, 700.0), v(900.0, 1700.0), 0.3); } }
                // off it, end over end
                _ => { a.tear(0.0, 6200.0, 2500.0, 0.9, 0.0002, 0.0035, 1.2); a.chime(0.0, v(1500.0, 1900.0), if stuff == "metal" { 0.09 } else { 0.022 }, BAR, 0.8); for (q, w) in [(0.10, 0.6), (0.19, 0.4), (0.25, 0.3), (0.29, 0.2)] { a.chime(q * v(0.92, 1.08), v(640.0, 900.0), 0.012, PLANK, w); a.tear(q, 2600.0, 1300.0, 0.8, 0.0003, 0.003, w); } }
            }
            a.press(1.4);
            a.out(0.06).done(0.62)
        }
        // off a wall and away, turning over as it goes
        "skip" => {
            let mut a = t(0.95);
            let (f, k) = (v(2700.0, 3900.0), v(0.30, 0.46));
            a.tear(0.0, 7000.0, 3000.0, 1.0, 0.0002, 0.003, 1.6);
            a.hold(0.0, 0.80, f, f * k, 0.35, 0.002, 0.74, (v(58.0, 84.0), 0.035), 0.9);
            a.hold(0.0, 0.70, f * 1.51, f * 1.51 * k, 0.2, 0.002, 0.66, (v(58.0, 84.0), 0.035), 0.35);
            a.hiss(0.0, 0.70, f * 1.2, f * k * 1.2, 0.18, 0.004, 0.9);
            a.chop(0.0, 0.8, v(34.0, 48.0), 0.38);
            a.die(0.21);
            a.thin(420.0);
            a.out(0.12).done(0.62)
        }
        // past one's ear: 0 faster than sound, 1 slower, 2 an arrow, 3 something that glows
        "whizz" => {
            let mut a = t(0.5);
            match x {
                0 => { a.clap(0.0, 0.00012, 1.6); a.clap(0.0009, 0.00012, -1.4); a.tear(0.0, 9500.0, 4200.0, 0.8, 0.0002, 0.0035, 1.6); a.tear(0.003, 3600.0, 1100.0, 0.30, 0.004, 0.055, 0.55); }
                1 => { a.hiss(0.0, 0.17, 4300.0, 1300.0, 0.16, 0.035, 1.0); a.hold(0.0, 0.17, 2300.0, 880.0, 0.3, 0.03, 0.11, (71.0, 0.02), 0.22); }
                2 => { a.hiss(0.0, 0.24, 2300.0, 900.0, 0.30, 0.09, 1.0); let mut b = t(0.24); b.hiss(0.0, 0.24, 900.0, 520.0, 0.4, 0.09, 0.8); b.chop(0.0, 0.24, 62.0, 0.7); a.lay(&b, 0.0, 1.0); }
                _ => { a.hold(0.0, 0.36, 520.0, 240.0, 0.6, 0.12, 0.2, (23.0, 0.02), 0.6); a.hold(0.0, 0.36, 527.0, 246.0, 0.6, 0.12, 0.2, (23.0, 0.02), 0.5); a.hiss(0.0, 0.34, 3800.0, 1500.0, 0.4, 0.12, 0.7); }
            }
            if x == 0 { a.press(2.4); }
            a.out(0.05).done([0.85, 0.5, 0.42, 0.55][(x as usize).min(3)])
        }

        // ---- that go on. The noise is made to run into itself first, and tones are laid over it afterwards in whole turns
        "on" if stuff == "mill" => mill::going(name, seed)?,
        "on" => ongoing(stuff, seed)?,
        _ => return None,
    })
}

fn ongoing(what: &str, seed: u64) -> Option<Vec<i16>> {
    let mut g = Rng::new(seed ^ 11);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Tape::new(s, seed);
    Some(match what {
        // a transformer the size of a fist, and now and then a hair of blue
        "hum" => { let mut a = t(2.6); for _ in 0..5 { a.snap(v(0.0, 2.4), v(0.05, 0.16)); } a.tear(0.0, 5200.0, 5200.0, 0.4, 0.4, 40.0, 0.035); let mut a = a.looped(0.4); for (f, w) in [(50.0, 0.16), (100.0, 0.50), (200.0, 0.34), (300.0, 0.30), (400.0, 0.16), (600.0, 0.15), (900.0, 0.06), (1700.0, 0.03)] { drone(&mut a, f, 0.30, w, 0.0); } a.done(0.22) }
        // the gap jumped over and over. Slowly to begin with; whoever plays it plays it faster
        "crackle" => { let mut a = t(2.4); let mut q = 0.0; while q < 2.38 { let near = v(0.0, 1.0); a.snap(q, v(0.35, 1.0) * if near > 0.9 { 1.3 } else { 0.8 }); q += if near < 0.12 { v(0.022, 0.050) } else { v(0.0055, 0.0115) }; } a.tear(0.0, 6000.0, 6000.0, 0.8, 0.3, 40.0, 0.08); a.press(2.6); let mut a = a.looped(0.4); drone(&mut a, 100.0, 0.95, 0.22, 0.0); drone(&mut a, 200.0, 0.9, 0.10, 0.0); a.done(0.66) }
        // something is being filled that ought not to be
        "whine" => { let mut a = t(1.7); a.tear(0.0, 3400.0, 3400.0, 0.3, 0.3, 40.0, 0.05); let mut a = a.looped(0.3); for (f, w) in [(700.0, 0.5), (704.5, 0.45), (1400.0, 0.25), (2109.0, 0.16), (3520.0, 0.07)] { drone(&mut a, f, 0.25, w, 0.0); } a.done(0.30) }
        "arc" => { let mut a = t(2.3); let mut q = 0.0; while q < 2.28 { a.snap(q, v(0.3, 1.2)); if v(0.0, 1.0) > 0.86 { a.clap(q, 0.0004, v(0.5, 1.3)); a.tear(q, 1300.0, 500.0, 0.8, 0.0004, 0.010, 0.8); } q += v(0.0028, 0.0095); } a.tear(0.0, 2400.0, 2400.0, 1.0, 0.2, 40.0, 0.20); a.tear(0.0, 260.0, 260.0, 0.6, 0.2, 40.0, 0.35); a.press(3.2); let mut a = a.looped(0.4); drone(&mut a, 100.0, 1.0, 0.26, 0.0); drone(&mut a, 200.0, 0.9, 0.14, 0.0); a.done(0.76) }
        "beam" => { let mut a = t(1.9); a.tear(0.0, 2600.0, 2600.0, 0.5, 0.2, 40.0, 0.20); for _ in 0..26 { a.tear(v(0.0, 1.8), v(3000.0, 6500.0), 2600.0, 0.8, 0.0004, 0.003, v(0.1, 0.4)); } let mut a = a.looped(0.4); for (f, w) in [(212.0, 0.45), (213.4, 0.40), (424.0, 0.28), (637.0, 0.22), (1275.0, 0.14), (2550.0, 0.07)] { drone(&mut a, f, 0.8, w, 0.0); } drone(&mut a, 53.0, 0.0, 0.35, 0.0); a.done(0.58) }
        // the box with the grille on the front
        "wave" => { let mut a = t(1.9); a.tear(0.0, 420.0, 420.0, 0.5, 0.2, 40.0, 0.25); let mut a = a.looped(0.4); for (f, w) in [(93.0, 0.6), (99.0, 0.6), (187.0, 0.35), (199.0, 0.3), (1411.0, 0.10), (1497.0, 0.10)] { drone(&mut a, f, 0.55, w, 0.0); } drone(&mut a, 46.5, 0.0, 0.45, 0.0); a.done(0.62) }
        "jet" => {
            let mut a = t(3.4);
            a.rush(1.5);
            a.dull(1300.0);
            a.tear(0.0, 4200.0, 4200.0, 1.0, 0.2, 60.0, 0.30);
            for i in 0..30 { let f = v(130.0, 420.0); a.hiss(i as f32 * 0.108, v(0.25, 0.6), f, f * v(0.7, 1.3), 0.5, 0.10, v(0.5, 1.2)); }
            for _ in 0..60 { a.tear(v(0.0, 3.3), v(1200.0, 5000.0), 900.0, 0.8, 0.0006, 0.006, v(0.1, 0.7)); }
            let mut a = a.looped(0.6);
            drone(&mut a, 48.0, 0.2, 0.18, 0.0);
            a.done(0.66)
        }
        // cloth, mostly
        "burn" => {
            let mut a = t(3.8);
            for i in 0..34 { let f = v(110.0, 300.0); a.hiss(i as f32 * 0.108, v(0.20, 0.5), f, f * v(0.7, 1.5), 0.55, 0.07, v(0.4, 1.2)); }
            a.tear(0.0, 900.0, 900.0, 0.8, 0.2, 60.0, 0.16);
            for _ in 0..95 { a.tear(v(0.0, 3.7), v(1300.0, 5600.0), 1000.0, 0.8, 0.0004, v(0.002, 0.007), v(0.15, 1.1)); }
            a.press(2.2);
            a.looped(0.6).done(0.54)
        }
        "fizz" => { let mut a = t(2.8); a.tear(0.0, 4600.0, 4600.0, 0.8, 0.2, 60.0, 0.35); for _ in 0..90 { a.blob(v(0.0, 2.7), v(0.012, 0.045), v(420.0, 1100.0), v(1000.0, 2600.0), v(0.06, 0.32)); } for _ in 0..140 { a.tear(v(0.0, 2.75), v(3600.0, 8600.0), 3000.0, 0.8, 0.0003, 0.0018, v(0.08, 0.5)); } a.dull(7400.0); a.looped(0.5).done(0.34) }
        // six barrels, round four times a second, and the motor that does it
        "spin" => { let mut a = t(1.8); for i in 0..43 { a.tear(i as f32 / 24.0, 1500.0, 700.0, 0.7, 0.0008, 0.006, if i % 6 == 0 { 0.9 } else { 0.55 }); } a.tear(0.0, 1100.0, 1100.0, 0.5, 0.2, 40.0, 0.25); let mut a = a.looped(0.3); for (f, w) in [(96.0, 0.35), (288.0, 0.30), (578.0, 0.20), (1154.0, 0.10)] { drone(&mut a, f, 0.7, w, 0.0); } a.done(0.44) }
        // wood that is asked for more than it wants to give
        "creak" => { let mut a = t(2.2); let mut q = 0.0; while q < 2.15 { let (f, n) = (v(210.0, 560.0), v(4.0, 12.0) as i32); for i in 0..n { a.chime(q + i as f32 * v(0.006, 0.011), f * (1.0 + i as f32 * 0.02), 0.006, PLANK, v(0.3, 0.9)); } q += v(0.07, 0.22); } a.tear(0.0, 700.0, 700.0, 0.4, 0.3, 40.0, 0.06); a.looped(0.4).done(0.26) }
        "steam" => { let mut a = t(2.6); a.tear(0.0, 3800.0, 3800.0, 0.9, 0.2, 60.0, 0.9); a.tear(0.0, 6800.0, 6800.0, 0.8, 0.2, 60.0, 0.4); for i in 0..9 { a.hiss(i as f32 * 0.28, 0.4, v(2600.0, 4200.0), v(3000.0, 5200.0), 0.5, 0.12, v(0.2, 0.7)); } a.dull(7800.0); a.looped(0.5).done(0.36) }
        // (it hums when nobody is looking)
        "star" => { let mut a = t(4.0); for (f, w, m) in [(141.4, 0.5, 0.25), (200.0, 0.5, 0.5), (282.8, 0.35, 0.75), (400.0, 0.22, 0.25), (565.7, 0.14, 1.0), (1131.0, 0.06, 0.75)] { drone(&mut a, f, 0.0, w, m); } a.done(0.26) }
        // it breathes
        "wet" => { let mut a = t(4.5); for i in 0..3 { a.hiss(i as f32 * 1.35, 0.7, 360.0, 760.0, 0.35, 0.30, 0.6); a.hiss(i as f32 * 1.35 + 0.72, 0.6, 620.0, 260.0, 0.35, 0.12, 0.7); } for _ in 0..16 { a.blob(v(0.0, 4.3), v(0.05, 0.11), v(130.0, 260.0), v(280.0, 560.0), v(0.10, 0.35)); } let mut a = a.looped(0.45); drone(&mut a, 58.0, 0.6, 0.22, 0.5); drone(&mut a, 87.0, 0.4, 0.10, 0.75); a.done(0.30) }
        "stone" => { let mut a = t(4.6); for i in 0..16 { let f = v(60.0, 120.0); a.hiss(i as f32 * 0.28, 0.6, f, f * v(0.8, 1.2), 0.4, 0.2, v(0.3, 0.8)); } let mut a = a.looped(0.6); for (f, w, m) in [(34.5, 0.8, 0.25), (41.0, 0.5, 0.5), (69.0, 0.45, 0.25), (103.5, 0.30, 0.75), (138.0, 0.16, 0.5), (207.0, 0.08, 0.25)] { drone(&mut a, f, 0.0, w, m); } a.done(0.44) }
        // what is left of hearing for a while
        "ears" => { let mut a = t(2.0); for (f, w) in [(4180.0, 0.5), (5266.0, 0.5), (5274.0, 0.3), (6890.0, 0.2)] { drone(&mut a, f, 0.0, w, 0.0); } a.done(0.22) }
        "seize" => iron::held(seed),
        _ => return None,
    })
}

/// A steady tone all along a tape that goes round: a whole number of turns, so that it has no seam. It comes and goes
/// `slow` times a second, a whole number of times too; nought is steady.
fn drone(a: &mut Tape, f: f32, edge: f32, gain: f32, slow: f32) {
    // (each begins somewhere else in its turn, or all their edges would fall on the first sample)
    let (n, from, lag) = (a.s.len() as f32, a.r.f32(), a.r.f32());
    let f = (f * n / RATE).round().max(1.0) / n;
    let m = if slow > 0.0 { (slow * n / RATE).round().max(1.0) / n } else { 0.0 };
    for i in 0..a.s.len() {
        let p = (i as f32 * f + from).fract();
        let w = if m > 0.0 { 0.55 + 0.45 * ((i as f32 * m + lag) * TAU).sin() } else { 1.0 };
        a.s[i] += ((p * TAU).sin() * (1.0 - edge) + (1.0 - 2.0 * p) * edge) * gain * w;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::fit;
    use super::*;
    use bloom_arms::Load;
    use std::collections::BTreeSet;

    /// Whatever anybody makes has a report and works of its own, quiet or not, and with whatever it is loaded; and what is only
    /// held in the hand has none.
    #[test]
    fn everything_that_is_made_has_something_to_say() {
        let mut all: BTreeSet<String> = common().into_iter().chain((0..12).flat_map(reports)).collect();
        for m in Maker::ALL {
            for (c, _) in m.makes() {
                for how in Load::ALL.iter().filter_map(|l| l.harm()).chain([c.base().harm]).filter(|h| *h == c.base().harm || matches!(c, Class::Ray | Class::Rail)) {
                    for hushed in [false, true] {
                        let r = report(*c, *m, how, hushed);
                        assert_eq!(r.is_some(), c.flies(), "{m:?} {c:?}");
                        if let Some(r) = r {
                            assert!((0.5..1.6).contains(&r.pitch) && (1..5).contains(&r.most) && (r.on.is_empty() || round(r.on)), "{r:?}");
                            all.extend([r.near, r.far, r.on.to_string()].into_iter().filter(|n| !n.is_empty()));
                        }
                        all.extend(kit(*c, *m, how, hushed));
                        let h = habit(*c, *m);
                        assert!((0.5..1.5).contains(&h.size) && common().iter().any(|n| n == h.blow), "{c:?}: {h:?}");
                    }
                }
            }
        }
        // (one take of each here: what they are like is asked elsewhere)
        for n in &all {
            assert!(make(n, 0).is_some_and(|v| v.len() > 800), "nobody has made {n}");
        }
        assert!(all.iter().filter(|n| n.starts_with("arm.shot.") && !n.ends_with(".2")).count() >= 48);
        assert!(all.iter().filter(|n| n.starts_with("arm.magin.0.")).count() >= 9);
        assert!(make("arm.nothing", 0).is_none() && make("arm.", 0).is_none() && make("cry.wolf", 0).is_none() && make("thud", 0).is_none());
    }

    /// They are heard, they end, nothing is pressed flat against the top of the tape, and what comes of pulling a trigger comes at once.
    #[test]
    fn they_are_heard_at_once_and_end() {
        for n in common().into_iter().chain(reports(6)).chain(["arm.ray.14.12.0", "arm.ray.15.12.1", "arm.ray.3.4.0", "arm.string.0.6", "arm.string.1.5"].map(String::from)) {
            let v = fit(&n, 2);
            let top = v.iter().map(|x| x.abs() as i32).max().unwrap_or(0);
            let flat = v.iter().filter(|x| x.abs() as i32 >= top - 40).count();
            assert!(top < 32000 && flat * 40 < v.len().max(16000), "{n} is flattened: {flat} at {top}");
            let quick = ["arm.shot.", "arm.ray.", "arm.string.", "arm.hit.", "arm.stuck.", "arm.touch", "arm.spit", "arm.whip", "arm.lash", "arm.cut.", "arm.club.", "arm.crunch", "arm.clash", "arm.dry", "arm.dead", "arm.skip", "arm.burst"];
            if quick.iter().any(|q| n.starts_with(q)) {
                let hit = v.iter().position(|x| x.abs() as i32 * 2 > top).unwrap_or(v.len()) as f32 / rate(&n);
                assert!(hit < 0.006, "{n} is late: {hit}");
            }
        }
    }

    /// How a sound is made up: how much of it lies in each of eight octaves, in the first moment, in the next and after that, in decibels.
    pub(super) fn shape(v: &[i16]) -> Vec<f32> {
        let mut o = vec![];
        for b in 0..8 {
            let k = (2.0 * (PI * 80.0 * 2f32.powi(b) / RATE).sin()).min(1.2);
            let (mut low, mut band) = (0.0f32, 0.0f32);
            let mut e = [1e-3f32; 3];
            for (i, x) in v.iter().enumerate() {
                low += k * band;
                band += k * (*x as f32 / 32768.0 - low - 0.7 * band);
                e[match i { 0..1280 => 0, 1280..5120 => 1, _ => 2 }] += band * band;
            }
            o.extend(e.map(|e| 10.0 * e.log10()));
        }
        o
    }
    /// One can tell by ear who made it: two makers are always further apart than two shots out of the same barrel.
    #[test]
    fn makers_can_be_told_apart() {
        for x in 0..4 {
            let v: Vec<(String, [Vec<f32>; 2])> = reports(0).into_iter().filter(|n| n.starts_with(&format!("arm.shot.{x}."))).map(|n| { let s = [0, 1].map(|t| shape(&make(&n, t).expect("made"))); (n, s) }).collect();
            let far = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>() / a.len() as f32;
            for (i, (n, a)) in v.iter().enumerate() {
                for (m, b) in &v[i + 1..] {
                    // (the same maker's long and short barrels may be as alike as they please)
                    if n.split('.').nth(3) != m.split('.').nth(3) {
                        let (d, same) = (far(&a[0], &b[0]).min(far(&a[1], &b[1])), far(&a[0], &a[1]).max(far(&b[0], &b[1])));
                        assert!(d > same * 1.2, "{n} and {m} are {d:.1} apart, and two of the same {same:.1}");
                    }
                }
            }
        }
    }

    /// The script that plays them knows harms by their numbers, and what goes on by its name.
    #[test]
    fn the_script_counts_as_we_do() {
        let t = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../godot/scripts/arms_noise.gd")).expect("the script");
        let part = |from: &str, to: &str| t.split(from).nth(1).and_then(|q| q.split(to).next()).unwrap_or_else(|| panic!("there is no {from}")).to_string();
        let theirs: Vec<String> = part("enum {", "}").split(',').map(|s| s.trim().to_lowercase()).collect();
        assert_eq!(theirs, Harm::ALL.map(|h| format!("{h:?}").to_lowercase()));
        let hums = part("const HUMS := {", "\n}");
        for m in Maker::ALL {
            for c in Class::ALL {
                let h = habit(*c, *m);
                for k in [h.rest, h.held].iter().filter(|k| !k.is_empty()) {
                    assert!(hums.contains(&format!("\"{k}\": [[")), "{c:?} {m:?}: nothing is called {k}");
                }
            }
        }
        for l in hums.split("[\"").skip(1).filter_map(|q| q.split('"').next()) {
            assert!(ONGOING.contains(&l), "there is no arm.on.{l}");
        }
    }

    #[test]
    fn a_wall_sounds_like_what_it_is_made_of() {
        use block::*;
        for (b, s) in [(STONE, "stone"), (OAK, "wood"), (STEEL, "metal"), (GLASS, "glass"), (CURTAIN_WALL, "glass"), (WATER, "water"), (DIRT, "soil"), (SAND, "soil"), (PLASTER_WHITE, "plaster"), (ROOF_RED, "plaster"), (LEAVES_OAK, "leaves"), (HAY, "cloth"), (BIO_FLESH, "flesh"), (AIR, "flesh")] {
            assert_eq!(stuff(b), s, "{}", BLOCKS[b as usize].name);
        }
        for b in 0..COUNT as Id {
            assert!(common().iter().any(|n| n.starts_with(&format!("arm.hit.{}", stuff(b)))), "{}", BLOCKS[b as usize].name);
        }
    }

    /// Children are startled, and nothing else is ever heard of them.
    #[test]
    fn a_child_only_ever_cries_out_shortly() {
        for what in ["shock", "burn", "gut", "lash", "cold", "choke", "hit", "cut", "last", "start"] {
            let v = make(&format!("cry.{what}.2"), 0).expect("made");
            assert!((v.len() as f32) < RATE * 0.5, "{what}");
            assert!(make(&format!("cry.{what}.0"), 0).is_some() && make(&format!("cry.{what}.1"), 0).is_some());
        }
    }
}
