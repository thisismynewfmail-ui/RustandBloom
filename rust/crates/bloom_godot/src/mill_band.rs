//! The band of the great works in the running game: what it is told, who plays, and how its tapes get to the loudspeakers (`godot/scripts/works_band.gd`).
//!
//! What is played is written in the core (`bloom_core::sound::great`), which knows nothing of the game. Twice in every beat it is told here how things stand ([`Stands`]: in which hall one is, what comes down when, who hangs
//! near), and it is seen to that the beat one hears is the beat one sees:
//!
//! * The band plays on a thread of its own, half a beat at a time ([`plays`]), and ends with whoever listened to it.
//! * The script has ten players that never stop, one for each voice of the band, and four more for those who sing nearest; each has two seconds of tape. [`MillBand::goes_on`] keeps them filled [`AHEAD`] seconds ahead. All
//!   fourteen are filled at once, while the engine's own hand is held: otherwise one of them would begin a moment sooner than the others.
//! * The house has a clock, and the sound card another, and they do not agree: how it keeps step is in `sound/great/keeps.rs`.
//! * How loud each of the voices is does not lie on the tape: it is worked out for every picture, and the players are told.
//!
//! Anybody may say that something has happened which has to be heard once: [`says`]. Whoever hangs there and says one of the verses that everybody knows sings it ([`sings`]). Whatever is struck near one while the band plays
//! is brought into its chord ([`MillBand::tuned`]), and what has been made out of somebody has their eight notes ([`MillBand::carried`]).

use crate::world::BloomWorld;
use bloom_core::civ::own::machina;
use bloom_core::civ::own::mill::numbers;
use bloom_core::life::mill::look::Seen;
use bloom_core::life::person::Id;
use bloom_core::sound::great::choir::Singer;
use bloom_core::sound::great::halls::Hall;
use bloom_core::sound::great::keeps::{Keeps, Next};
use bloom_core::sound::great::page::{LAYERS, NAMES};
use bloom_core::sound::great::strands::RATE;
use bloom_core::sound::great::tunes::{self, Chord};
use bloom_core::sound::great::{place, tuned, Band, Blow, Half, Has, Levels, Mood, Yours, MOUTHS};
use bloom_mill::plan::is_great;
use bloom_mill::pulse::{self, gear, Pulse};
use bloom_mill::score::What;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::Vec3;
use godot::classes::{AudioServer, AudioStreamGeneratorPlayback, AudioStreamWav};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

/// So many seconds of music lie on the tapes before they are heard; and so much more has been asked for by then. (Less, and one hears it when a picture takes long; more, and it knows too late what has happened.)
/// Where a tape has run empty all the same it is a little more from then on, up to [`MOST`].
const AHEAD: f64 = 0.50;
const MOST: f64 = 1.20;
const ASKED: f64 = 0.25;
/// So much of nothing lies on every tape at the beginning: a player that finds its tape empty takes it for the end.
const STILL: f64 = 0.30;
/// How long a beat is in the works of a town, thousandths of a second: as the great heart was made.
const TOWN: u32 = 1100;

/// What [`MillBand::goes_on`] wants of the script: nothing is to be heard, the players may stop; all of them have to begin anew, together; as they are; they are to stand still where they are.
pub const SILENT: i64 = 0;
pub const BEGIN: i64 = 1;
pub const ON: i64 = 2;
pub const HELD: i64 = 3;

// ------------------------------------------------------------------------------------------ something has happened

static NEWS: Mutex<(u64, Vec<(u64, Has)>)> = Mutex::new((0, vec![]));
/// Something has happened that the band has to say once: a thing has been bought, somebody has fetched what was made of somebody, somebody is out. From anywhere, by whoever knows of it.
pub fn says(h: Has) {
    let mut v = NEWS.lock();
    v.0 += 1;
    let n = v.0;
    v.1.push((n, h));
    if v.1.len() > 12 { v.1.remove(0); }
}

/// Who could sing just now, if they wanted to: whoever hangs near, as long as the band is heard and nobody is after one.
static MAY: Mutex<Vec<u64>> = Mutex::new(vec![]);
/// Somebody says something. If it is one of the verses, and they hang there, and the band plays, they sing it: then nobody has to speak it as well.
pub fn sings(who: Id, said: &str) -> bool {
    if !MAY.lock().contains(&(who as u64)) { return false; }
    tunes::verse(said).map(|v| says(Has::Sings(who as u64, v))).is_some()
}

// ------------------------------------------------------------------------------------------ who plays

/// Half a beat that is to be played.
struct Asked {
    /// for which tapes: whatever was asked for before they began anew is not laid on them any more
    round: u32,
    /// its number; nothing: nobody plays, and what still sounds dies away
    half: Option<u64>,
    /// how many values it is to have: a few more or fewer than half a beat has, so that it keeps step
    long: usize,
    mood: Mood,
}
/// And as it comes back: on the ten tapes and the four.
struct Came {
    round: u32,
    long: usize,
    strips: [Option<Vec<Vector2>>; LAYERS],
    mouths: [Option<(u64, Vec<Vector2>)>; MOUTHS],
    /// the chord that stands, and how far all of it has been shifted
    chord: (Chord, f32),
}
impl Came {
    fn of(h: Half, long: usize, round: u32) -> Came {
        Came { round, long, chord: (h.chord, h.key), strips: h.strips.map(|s| s.map(|v| fitted(&v, long, |x| Vector2::new(x[0], x[1])))), mouths: h.mouths.map(|m| m.map(|(who, v)| (who, fitted(&v, long, |x| Vector2::new(x, x))))) }
    }
}
/// The same, drawn out or pushed together by a hair until it is so long.
fn fitted<T: Copy>(v: &[T], long: usize, of: impl Fn(T) -> Vector2) -> Vec<Vector2> {
    let n = v.len();
    if n == long || n < 2 || long < 2 { return v.iter().map(|x| of(*x)).chain(std::iter::repeat(Vector2::ZERO)).take(long).collect(); }
    let k = (n - 1) as f64 / (long - 1) as f64;
    (0..long).map(|i| { let x = i as f64 * k; let j = (x as usize).min(n - 2); of(v[j]).lerp(of(v[j + 1]), (x - j as f64) as f32) }).collect()
}
/// The thread of the band, which goes home when nobody asks for anything any more. (It does not stand back as others do that have a good deal to do: it has next to nothing to do, a thirtieth of a second in every second, but that has
/// to be done in time.)
fn plays(house: u8, great: bool, seed: u64, jobs: Receiver<Asked>, done: Sender<Came>) {
    let mut band = if great { Band::new(house, seed) } else { Band::of_a_town(house, seed) };
    let mut last = 0;
    while let Ok(q) = jobs.recv() {
        let h = match q.half { Some(n) => { last = n; band.goes(n, &q.mood) } None => band.rests(last + 1, q.long) };
        if done.send(Came::of(h, q.long, q.round)).is_err() { return; }
    }
}

// ------------------------------------------------------------------------------------------ how things stand

/// How things stand where one is.
#[derive(Clone)]
pub struct Stands {
    /// 0 the municipal house, 1 the black one; is it one of the great ones; and out of whose dice it plays
    pub house: u8,
    pub great: bool,
    pub seed: u64,
    /// the ground it stands on, if it is in sight
    pub lot: Option<(u16, u16)>,
    /// which beat it is in the house; nothing: there is no house near enough to have a clock, and the band goes by its own
    pub beat: Option<f64>,
    /// how fast the house's clock goes against ours; 0: the world stands still
    pub pace: f64,
    pub mood: Mood,
    /// where those are who sing
    pub who: Vec<(u64, Vec3)>,
}
impl Stands {
    /// Before the game begins: one of the two houses, by its own clock.
    fn title(house: u8, seed: u64) -> Stands {
        Stands { house, great: true, seed, lot: None, beat: None, pace: 1.0, mood: Mood { hall: Hall::Title, ..Mood::default() }, who: vec![] }
    }
}
/// What one has to remember from one time to the next to say how things stand.
#[derive(Default)]
pub struct Had {
    /// which hall it was, and since when it has been another one, seconds
    hall: Option<Hall>,
    other: Option<(Hall, f32)>,
    alone: f32,
    /// how long one has been in there, seconds
    within: f32,
    /// how somebody speaks: their class, and how high against others of it
    speaks: FxHashMap<Id, (u8, f32)>,
    /// who hung near, and where that was
    near: FxHashMap<Id, Vec3>,
    /// what is going to come down, and on which beat: a machine, its job, the how-manieth of its sounds
    blows: FxHashMap<(u32, u64, u32), Blow>,
    hooter: f32,
    ran: Option<bool>,
}
/// How heavy it is when that comes down, 0 .. 1. (What is not here is nothing one waits for.)
fn heavy(name: &str) -> f32 {
    match name.strip_prefix("arm.mill.").unwrap_or(name) {
        "press_home" | "stroke" | "blow" | "stampdown" | "dropload" | "platen" => 1.0,
        "monday" | "tuesday" => 1.0,
        "press" | "bitebig" | "hammer" | "ram" | "door_steel" | "cube_drop" | "blade" | "clang" => 0.8,
        "anvil" | "gate" | "crack" | "strike" | "breaker_on" | "breaker_off" | "ram4" | "roll" => 0.6,
        // (the great heart beats in the band already)
        "heart" => 0.0,
        // (and whatever else somebody has written down as heavy for a machine of theirs)
        _ => if pulse::heavy(name) { 0.4 } else { 0.0 },
    }
}
/// The clock that house goes by. (In a town nobody has ever been at the wheel, for there is none. As soon as a great house says in its `Look` how its own stands, it is that one: this is the only place.)
fn clock_of(h: &crate::works::Here) -> Pulse {
    if is_great(h.house) { Pulse::default() } else { Pulse::new(TOWN) }
}
impl BloomWorld {
    /// How things stand with whoever is near a works: `foes` are after them, and somebody who looks for them is so `sure`. Nothing: there is none near for which there is a band (`towns`: also one of an ordinary town).
    pub(crate) fn band_stands(&self, dt: f32, foes: i64, sure: f32, towns: bool, had: &mut Had) -> Option<Stands> {
        let (pos, eye) = (self.play.pos, self.play.eye);
        let (mid, far, within, arch) = self.mill_by(eye)?;
        // (the two great ones are numbered one after the other, as those of the towns are: `civ/own/machina.rs`)
        let great = !matches!(arch, machina::RECYCLER | machina::RECLAIM_YARD);
        if !great && !towns { return None; }
        let black = if great { arch % 2 == 0 } else { arch == machina::RECLAIM_YARD };
        let hour = self.clock.hour();
        let mut m = Mood { hall: Hall::Street, runs: self.works.runs().map_or(1.0, |r| r.0), night: ((hour - 1.0) / 24.0 * std::f32::consts::TAU).cos() * 0.5 + 0.5, beat: TOWN, town: !great, ..Mood::default() };
        // ---- one hears it from three streets away, when nobody there has begun to count yet: then it goes by a clock of its own
        let seed = (mid.x as i64 as u64) << 20 ^ mid.z as i64 as u64;
        m.far = (far - 18.0).max(0.0);
        // (in a capital there may be two of them in sight)
        let off = |h: &crate::works::Here| h.room.transform_point3(Vec3::ZERO).distance(mid);
        let Some((here, ways)) = self.works.in_sight().filter(|(h, _)| off(h) < 160.0).min_by(|a, b| off(&a.0).total_cmp(&off(&b.0))) else {
            return Some(Stands { house: black as u8, great, seed, lot: None, beat: None, pace: 1.0, mood: m, who: vec![] });
        };
        let own = here.room.inverse().transform_point3(pos);
        let clock = clock_of(&here);
        m.beat = clock.beat();
        if great { m.far = (-own.x).max(own.x - 92.0).max(0.0).hypot((-own.z).max(own.z - 92.0).max(0.0)); }
        let beat = clock.at_secs(here.now);
        if great {
            // (have its walls set out with this stroke, or has somebody stopped them? What the simulation has said may be a moment old: so it is asked a little into it)
            let into = beat.rem_euclid(gear::STROKE as f64);
            m.walls = !(1.5..15.0).contains(&into) || here.look.walls.iter().any(|w| (w.since - (beat - into)).abs() < 6.0);
        }
        // ---- where one is; and one is not there before one has been there for a second
        let hall = if self.works.rides(pos).is_some() { Hall::Lift } else if great { place::in_a_great_house(here.house & 1 == 1, 92.0 - own.x, own.z, own.y) } else if within < 0.5 { Hall::Street } else { self.beside_what(&here, own) };
        let was = *had.hall.get_or_insert(hall);
        if hall == was { had.other = None; } else {
            let q = had.other.filter(|o| o.0 == hall).map_or(0.0, |o| o.1) + dt;
            had.other = Some((hall, q));
            if q > if hall == Hall::Lift || was == Hall::Street { 0.2 } else { 1.0 } { had.hall = Some(hall); had.other = None; }
        }
        m.hall = had.hall.unwrap_or(hall);
        // (whoever has been in there for a while and stands in the street again hears that)
        if m.hall != Hall::Street { had.within += dt; } else if std::mem::take(&mut had.within) > 90.0 { says(Has::Out(0)); }
        m.deep = place::deep(own.y);
        // ---- what is at work beside one, and what comes down there next
        let secs = m.beat as f32 / 1000.0;
        had.blows.retain(|_, b| b.at > beat - 4.0);
        for q in self.works.at_work() {
            let d = q.at.distance(eye);
            if d > 45.0 || q.rate < 0.05 { continue; }
            m.noise = m.noise.max(q.rate.min(1.0) / (1.0 + (d / 5.0).powi(2)));
            // (while somebody's spokes are being tuned there is no other harp in the hall)
            if q.make == "harp" { m.rooms.extend([(10.5, 31.5), (36.0, 59.4)].map(|(a, b)| [a, b].map(|t: f32| beat + ((t - q.t) / q.rate / secs) as f64)).map(|r| (r[0], r[1]))); }
            for (i, c) in q.score.cues.iter().enumerate().skip(q.score.cues.partition_point(|c| c.t <= q.t)).take_while(|(_, c)| c.t <= q.t + 3.0 * q.rate) {
                let What::Sound(name, _, loud, _) = c.what else { continue };
                let w = heavy(name) * loud.min(1.0);
                if w < 0.2 { continue; }
                // (once it has been said when it falls it falls then: twice reckoned would be twice heard)
                had.blows.entry((q.st, q.turn, i as u32)).or_insert_with(|| Blow { at: beat + ((c.t - q.t) / q.rate / secs) as f64, heavy: w, near: 1.0 / (1.0 + (d / 9.0).powi(2)) });
            }
        }
        m.blows = had.blows.values().copied().filter(|b| b.heavy * b.near > 0.05).collect();
        m.blows.sort_by(|a, b| a.at.total_cmp(&b.at));
        // ---- who hangs there
        let look = here.look;
        let mut who = vec![];
        let mut near: FxHashMap<Id, Vec3> = FxHashMap::default();
        for w in &look.ways {
            for (_, p) in &w.on {
                let Seen::Soul(id) = p.is else { continue };
                let Some(at) = ways.spot(&here, p.tok, false).filter(|at| at.distance(eye) < 34.0) else { continue };
                near.insert(id, at);
                m.hangs.push(Singer { id: id as u64, class: 0, high: 1.0, far: at.distance(eye), hurts: self.cast.as_ref().and_then(|c| c.milled.get(&id)).map_or(0.0, |m| m.hurts), rides: w.speed > 0.05 });
                who.push((id as u64, at));
            }
        }
        m.hangs.sort_by(|a, b| a.far.total_cmp(&b.far));
        m.hangs.truncate(12);
        // (how somebody speaks is asked once; nobody waits for the answer)
        let new: Vec<Id> = m.hangs.iter().map(|s| s.id as Id).filter(|id| !had.speaks.contains_key(id)).take(6).collect();
        if !new.is_empty() {
            let v = self.glance(|st| new.iter().filter_map(|id| { let c = st.soc.p(*id).droid.as_ref()?.class() as u8; let k = crate::play::voice_of(st, *id); Some((*id, (c, k / [0.98, 1.0, 1.10, 0.66, 1.16][c.min(4) as usize]))) }).collect::<Vec<_>>());
            had.speaks.extend(v.unwrap_or_default());
            if had.speaks.len() > 400 { had.speaks.clear(); }
        }
        // (whoever was born does not sing in there: they have other things to think of)
        m.hangs.retain_mut(|s| had.speaks.get(&(s.id as Id)).map(|v| (s.class, s.high) = (v.0, v.1.clamp(0.8, 1.25))).is_some());
        // ---- has it come to an end with somebody who hung there just now? Or are they out?
        let gone: Vec<Id> = had.near.keys().filter(|id| !near.contains_key(id)).copied().collect();
        if !gone.is_empty() {
            let there: FxHashSet<Id> = look.ways.iter().flat_map(|w| &w.on).map(|p| &p.1).chain(look.stations.iter().filter_map(|s| s.doing.as_ref()).flat_map(|d| d.who.iter().flatten())).chain(look.kept.iter().map(|k| &k.2)).filter_map(|p| if let Seen::Soul(id) = p.is { Some(id) } else { None }).collect();
            for id in gone.into_iter().filter(|id| !there.contains(id)) {
                match self.glance(|st| (st.soc.p(id).alive(), st.get(id).is_some())) { Some((false, _)) => says(Has::Ended(id as u64)), Some((true, true)) => says(Has::Out(id as u64)), _ => {} }
            }
        }
        had.near = near;
        // ---- somebody whom one has brought there oneself
        m.yours = look.yours.iter().filter_map(|t| {
            let on = look.ways.iter().flat_map(|w| w.on.iter().map(move |p| (w, &p.1))).find(|q| q.1.tok == *t);
            if let Some((w, p)) = on {
                let Seen::Soul(id) = p.is else { return None };
                let d = ways.spot(&here, *t, false).map_or(60.0, |at| at.distance(eye));
                return Some(Yours { seed: id as u64, near: 1.0 / (1.0 + d / 10.0), next: if p.to.is_some() { (w.long / w.speed.max(0.1)).min(60.0) } else { 90.0 } });
            }
            let id = look.stations.iter().filter_map(|s| s.doing.as_ref()).flat_map(|d| d.who.iter().flatten()).find(|p| p.tok == *t).and_then(|p| if let Seen::Soul(id) = p.is { Some(id) } else { None })?;
            Some(Yours { seed: id as u64, near: 0.6, next: 0.0 })
        }).min_by(|a, b| a.next.total_cmp(&b.next));
        // ---- is there anybody near at all
        let company = !who.is_empty() && m.hangs.iter().any(|s| s.far < 16.0) || self.cast.as_ref().is_some_and(|c| c.near(pos, 14.0).any(|q| (q.0.y - pos.y).abs() < 4.0));
        had.alone = if company { 0.0 } else { had.alone + dt };
        m.alone = had.alone;
        // ---- how it stands with one
        m.hunted = if foes > 0 { 1.0 } else { 0.0 };
        m.seen = sure.clamp(0.0, 1.0);
        // ---- the hooter; and whether somebody has pulled the red one
        if look.hooter < had.hooter - 1.0 && look.hooter < 3.0 && within > 0.5 { says(Has::Hooter); }
        had.hooter = look.hooter;
        let goes = m.runs > 0.06;
        if let Some(w) = had.ran.replace(goes) { if w != goes && within > 0.5 { says(if goes { Has::Goes } else { Has::Stopped }); } }
        m.still = !goes;
        m.has = NEWS.lock().1.clone();
        Some(Stands { house: here.house & 1, great, seed, lot: Some(here.lot), beat: Some(beat), pace: here.pace as f64, mood: m, who })
    }
    /// In the works of a town: beside which machine one stands, and what one hears there.
    fn beside_what(&self, h: &crate::works::Here, own: Vec3) -> Hall {
        let near = h.plan.machines.iter().filter_map(|m| { let at: Vec3 = m.at.translation.into(); let d = (at - own).with_y(0.0).length(); ((at.y - own.y).abs() < 4.5 && d < 8.0).then_some((d, place::beside(m.make)?)) }).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, hall)) = near { return hall; }
        let n = numbers::house(h.house);
        let is_in = |r: (i32, i32, i32, i32)| own.y > -1.0 && own.x > r.0 as f32 && own.z > r.1 as f32 && own.x < r.2 as f32 && own.z < r.3 as f32;
        if is_in(n.intake) { Hall::Intake } else if is_in(n.store) { Hall::Pickup } else if own.y < n.hall as f32 + 5.0 { Hall::Teeth } else { Hall::Nave }
    }
}

// ------------------------------------------------------------------------------------------ and how it is heard

/// The band, for whoever has fourteen players (`works_band.gd`).
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
pub struct MillBand {
    base: Base<RefCounted>,
    /// does it play in the works of a town as well?
    #[var]
    towns: bool,
    crew: Option<(Sender<Asked>, Receiver<Came>)>,
    /// for which house it plays
    is: Option<(u8, u64)>,
    stands: Option<Stands>,
    had: Had,
    /// seconds until somebody looks again how things stand
    due: f32,
    levels: Levels,
    says: [f32; LAYERS],
    /// it comes and goes as a whole: 0 nothing of it is heard; is it going? And it holds its breath because the world does
    comes: f32,
    leaves: bool,
    held: f32,
    /// what had happened before it began it has nothing to say about
    since: u64,
    /// how it keeps step, and which half beat is next
    keeps: Keeps,
    /// so many values have been asked for, and so many have been laid on the tapes
    asked: i64,
    laid: i64,
    came: VecDeque<Came>,
    /// how often the tapes have begun anew
    round: u32,
    /// how much room there is on a tape with nothing on it
    room: Option<i64>,
    /// how long the engine itself takes until one hears something
    late: f64,
    /// from which value on whoever has which of the four tapes for the mouths, and which chord stands
    who: VecDeque<(i64, [u64; MOUTHS], (Chord, f32))>,
    /// how high something rings that is struck in there, if it has a height
    rings: FxHashMap<InstanceId, Option<f32>>,
    at: [Vec3; MOUTHS],
    /// in how many pictures a tape has been empty; and how much lies on them besides [`AHEAD`] because of that, in seconds
    empty: i64,
    more: f64,
}
#[godot_api]
impl MillBand {
    /// One picture, `dt` seconds. `tapes`: the ten and the four, as soon as they turn. `foes` are after one, and somebody who looks for one is so `sure`. Without a world it is the page before the game: `house` says which of the two plays there.
    /// It says what is to be done with the players ([`SILENT`] ..).
    #[func]
    fn goes_on(&mut self, dt: f64, world: Option<Gd<BloomWorld>>, tapes: Array<Gd<AudioStreamGeneratorPlayback>>, foes: i64, sure: f64, house: i64) -> i64 {
        // ---- how things stand: ten times a second; but which beat it is, in every picture
        self.due -= dt as f32;
        if self.due <= 0.0 {
            let past = (0.1 - self.due).clamp(0.0, 1.0);
            self.due = 0.1;
            let now = match &world { Some(w) => w.bind().band_stands(past, foes, sure as f32, self.towns, &mut self.had), None if house >= 0 => Some(Stands::title(house as u8 & 1, house as u64 / 2 + 1)), None => None };
            // (nobody near any more, or another house: this one is heard to its end first)
            self.leaves = now.as_ref().is_none_or(|s| self.is.is_some_and(|i| i != (s.house, s.seed)));
            if !self.leaves { self.stands = now; }
        } else if let (Some(w), Some(s)) = (&world, &mut self.stands) {
            if let Some((beat, pace)) = s.lot.and_then(|l| w.bind().band_beat(l)) { (s.beat, s.pace) = (Some(beat), pace); }
        }
        // (it comes within two seconds, and goes within one and a half)
        self.comes = (self.comes + if self.leaves { -dt as f32 / 1.5 } else { dt as f32 / 2.0 }).clamp(0.0, 1.0);
        if self.comes <= 0.0 { self.ends(); return SILENT; }
        let Some(mut s) = self.stands.take() else { return SILENT };
        s.mood.has.retain(|h| h.0 > self.since);
        // ---- the world stands still: then it stands still as well, in the middle of a note, and goes on from there
        self.held = (self.held + if s.pace < 0.02 && s.beat.is_some() { dt as f32 / 0.16 } else { -dt as f32 / 0.10 }).clamp(0.0, 1.0);
        let state = if self.crew.is_none() { self.begins(&s); BEGIN } else if tapes.len() < LAYERS + MOUTHS || self.room.is_none() { BEGIN } else if self.held >= 1.0 { HELD } else { self.runs(&s, &tapes); ON };
        self.says = self.levels.goes(dt as f32, s.beat.unwrap_or(self.keeps.at().0 as f64 * 0.5 - 1.0), &s.mood);
        let k = self.comes * (1.0 - self.held);
        self.says.iter_mut().for_each(|v| *v *= k);
        for (at, who) in self.at.iter_mut().zip(self.who.front().map_or([0; MOUTHS], |w| w.1)) { if let Some(q) = s.who.iter().find(|q| q.0 == who) { *at = q.1; } }
        // (who could sing, if they had anything to sing)
        let mut may = MAY.lock();
        may.clear();
        if state == ON && !self.leaves && s.mood.hunted < 0.5 && s.mood.hall != Hall::Street && k > 0.5 { may.extend(s.mood.hangs.iter().filter(|q| q.hurts < 0.2 && q.far < 24.0).map(|q| q.id)); }
        drop(may);
        self.stands = Some(s);
        state
    }
    /// The players have begun, all of them, this moment: a little of nothing goes on to their tapes, so that they do not think that that was all, and it goes on with the next bar. (Called while the engine's hand is held.)
    #[func]
    fn fills(&mut self, tapes: Array<Gd<AudioStreamGeneratorPlayback>>) {
        if tapes.len() < LAYERS + MOUTHS { return; }
        self.room = Some(tapes.at(0).get_frames_available() as i64);
        let still = PackedVector2Array::from(vec![Vector2::ZERO; (STILL * RATE as f64) as usize].as_slice());
        for mut t in tapes.iter_shared() { t.push_buffer(&still); }
        (self.asked, self.laid) = (still.len() as i64, still.len() as i64);
        self.keeps.begins();
        self.round += 1;
        self.came.clear();
        self.who.clear();
    }
    /// How loud each of the ten is to be, and then the four: where they are, and how loud (x, y, z, loud).
    #[func]
    fn levels(&self) -> PackedFloat32Array {
        let choir = self.says[bloom_core::sound::great::page::On::Choir as usize];
        self.says.iter().copied().chain(self.at.iter().flat_map(|p| [p.x, p.y, p.z, choir])).collect::<Vec<f32>>().as_slice().into()
    }
    /// How many metres one is from its walls: nought, if one is inside.
    #[func]
    fn far(&self) -> f32 {
        self.stands.as_ref().map_or(0.0, |s| if s.mood.hall == Hall::Street { s.mood.far.max(0.5) } else { 0.0 })
    }
    /// Something is struck near one, and is to be played so much faster than it was made. While the band plays it is brought into the chord that stands just now, by a semitone at the most. (What only knocks stays as it is.)
    #[func]
    fn tuned(&mut self, stream: Gd<AudioStreamWav>, pitch: f64) -> f64 {
        if self.crew.is_none() || self.comes < 0.5 || self.held > 0.0 { return pitch; }
        let Some((chord, key)) = self.who.front().map(|w| w.2) else { return pitch };
        let id = stream.instance_id();
        if self.rings.len() > 600 { self.rings.clear(); }
        let hz = *self.rings.entry(id).or_insert_with(|| {
            let v: Vec<i16> = stream.get_data().as_slice().chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            tuned::rings(&v, stream.get_mix_rate() as f32)
        });
        hz.map_or(pitch, |hz| pitch * tuned::into(hz * pitch as f32, chord, key) as f64)
    }
    /// The eight notes of somebody, for whatever they have been made into: `how` is "ticks" (something that turns; it goes round), "hums" or "box". As long as nobody has fetched it (`whole`) the last of them is left out.
    #[func]
    fn carried(who: i64, how: GString, class: i64, black: bool, whole: bool) -> Option<Gd<AudioStreamWav>> {
        let how = tuned::As::named(&how.to_string())?;
        let v = tuned::carried(who as u64, how, class.clamp(0, 4) as u8, black, whole);
        Some(crate::art::wave(&v, how == tuned::As::Ticks, RATE))
    }
    /// How it stands, for whoever looks after it.
    #[func]
    fn tells(&self) -> VarDictionary {
        let Some(s) = &self.stands else { return VarDictionary::new() };
        let (next, off) = self.keeps.at();
        let loud: Vec<String> = NAMES.iter().zip(self.says).filter(|q| q.1 > 0.02).map(|q| format!("{} {:.2}", q.0, q.1)).collect();
        vdict! {
            "hall" => format!("{:?}", s.mood.hall).as_str(), "beat" => s.beat.unwrap_or(-1.0), "phrase" => (next / 32) as i64, "off" => off, "broke" => self.keeps.broke as i64, "empty" => self.empty, "sings" => s.mood.hangs.len() as i64,
            "blows" => s.mood.blows.len() as i64, "noise" => s.mood.noise, "alone" => s.mood.alone, "chord" => self.who.front().map_or(String::new(), |w| format!("{} {:?} {:+.2}", w.2.0.root, w.2.0.over(), w.2.1)).as_str(), "hunted" => s.mood.hunted, "seen" => s.mood.seen, "runs" => s.mood.runs, "deep" => s.mood.deep, "far" => s.mood.far, "house" => s.house as i64, "voices" => loud.join(", ").as_str()
        }
    }
    /// Something has happened that is to be heard once: `out`, `ended`, `hooter`, `bought`, `four` (it has struck four, and whatever has not been sold walks back), `fetched`; and to whom.
    #[func]
    fn hears(&self, what: GString, who: i64) {
        let who = who as u64;
        says(match what.to_string().as_str() { "out" => Has::Out(who), "ended" => Has::Ended(who), "hooter" => Has::Hooter, "bought" => Has::Bought, "four" => Has::Four, "fetched" => Has::Fetched(who), "stopped" => Has::Stopped, "goes" => Has::Goes, _ => return });
    }
}
impl MillBand {
    fn begins(&mut self, s: &Stands) {
        let ((jobs, rx), (tx, done)) = (unbounded(), unbounded());
        let (house, great, seed) = (s.house, s.great, s.seed);
        bloom_core::crew::run("band", move || plays(house, great, seed, rx, tx));
        self.crew = Some((jobs, done));
        self.is = Some((house, seed));
        (self.keeps, self.room) = (Keeps::default(), None);
        self.levels = Levels::default();
        self.since = NEWS.lock().0;
        self.late = AudioServer::singleton().get_output_latency().clamp(0.0, 0.25);
    }
    fn ends(&mut self) {
        if self.crew.is_none() && self.stands.is_none() { return; }
        (self.crew, self.is, self.stands, self.comes, self.says) = (None, None, None, 0.0, [0.0; LAYERS]);
        self.came.clear();
        self.who.clear();
        MAY.lock().clear();
        self.had = Had::default();
    }
    /// The tapes are filled, and whatever is to be played next is asked for.
    fn runs(&mut self, s: &Stands, tapes: &Array<Gd<AudioStreamGeneratorPlayback>>) {
        let Some((_, done)) = &self.crew else { return };
        while let Ok(c) = done.try_recv() { if c.round == self.round { self.came.push_back(c); } }
        let Some(room) = self.room else { return };
        let mut on = (room - tapes.at(0).get_frames_available() as i64).max(0);
        if on == 0 && self.laid > 0 {
            self.empty += 1;
            self.more = (self.more + 0.05).min(MOST - AHEAD);
        }
        let ahead = ((AHEAD + self.more) * RATE as f64) as i64;
        if on < ahead && !self.came.is_empty() {
            // (all of them at once, or one would be a moment before the others for ever)
            let mut hand = AudioServer::singleton();
            hand.lock();
            while on < ahead {
                let Some(c) = self.came.pop_front() else { break };
                let none = PackedVector2Array::from(vec![Vector2::ZERO; c.long].as_slice());
                let mouths = c.mouths.each_ref().map(|m| m.as_ref().map_or(0, |m| m.0));
                let all = c.strips.iter().map(|s| s.as_deref()).chain(c.mouths.iter().map(|m| m.as_ref().map(|m| m.1.as_slice())));
                for (i, v) in all.enumerate() { let mut t = tapes.at(i); match v { Some(v) => t.push_buffer(&PackedVector2Array::from(v)), None => t.push_buffer(&none) }; }
                self.who.push_back((self.laid, mouths, c.chord));
                self.laid += c.long as i64;
                on += c.long as i64;
            }
            hand.unlock();
        }
        // (whose turn it is on the tapes for the mouths is not before one hears it)
        let heard = self.laid - on;
        while self.who.len() > 1 && self.who[1].0 <= heard { self.who.pop_front(); }
        // ---- and what is to be played next is asked for: as late as can be, so that it knows what has happened
        let Some((jobs, _)) = &self.crew else { return };
        let most = ahead + (ASKED * RATE as f64) as i64;
        while on + self.asked - self.laid < most {
            let until = (on + self.asked - self.laid) as f64 / RATE as f64 + self.late;
            let (half, long, enough) = match self.keeps.next(s.beat, s.pace, s.mood.beat, until) { Next::Half(n, long) => (Some(n), long, false), Next::Rest(long, enough) => (None, long, enough) };
            if jobs.send(Asked { round: self.round, half, long, mood: s.mood.clone() }).is_err() { return; }
            self.asked += long as i64;
            if enough { break; }
        }
    }
}
impl BloomWorld {
    /// Which beat it is in the house on that ground, and how fast its clock goes.
    fn band_beat(&self, lot: (u16, u16)) -> Option<(f64, f64)> {
        let (here, _) = self.works.in_sight().find(|(h, _)| h.lot == lot)?;
        Some((clock_of(&here).at_secs(here.now), here.pace as f64))
    }
}
