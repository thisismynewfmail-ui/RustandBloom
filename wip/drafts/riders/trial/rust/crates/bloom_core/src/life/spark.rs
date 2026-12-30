//! What goes on inside somebody who was put together, after something has been done to them; and what everybody does who is
//! standing there.
//!
//! `iron` is the blow. This is the rest of it. The current has hold of a nandroid for longer than anybody cares to watch, and
//! when it lets go she comes down like something that has been dropped; for minutes afterwards a syllable sticks. What has
//! been shot through runs out, in the colour of whatever it runs on, until somebody stops the hole or there is no more of
//! it. A socket with nothing in it spits. What has caught inside goes on burning when the flames are out. None of it closes
//! again by itself; all of it comes to an end (`Wires`).
//!
//! An arm that has been shot off lies where it fell, and for a while it does not know.
//!
//! What they do about it is what they are like, as far as the governor lets them. There is something in every one of them that
//! has hold of its arm before it has lifted it against anybody who was born (`Society::may_strike`). It can be worn out, by
//! blows on the head, or by enough of anything (`Wires::enough`). Until then they turn round, slowly; or put up their hands; or
//! say that they are sorry. Some of them stand in front of somebody else.
//!
//! And there is the street (`Stage::crowd`). Some look the other way, some laugh, one or two do something. The watch asks
//! whose it is. Nobody has to be told to look at what is being done to one of them if they are one of them: they look, and
//! they go on looking.

use super::beast::is_beast;
use super::iron::Skin;
use super::item::*;
use super::live::*;
use super::med::{Blow, Body, Part};
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use super::works::Leave;
use crate::anim::clip::Act;
use crate::anim::reel::Reel;
use crate::anim::Stance;
use crate::droid::{Change, Class, Droid, Go, Limb, Lump, Past, Seat};
use crate::rng::{hash_str, Rng};
use crate::time::DAY;
use glam::Vec3;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------------------- what is wrong inside

/// Something that has come away and is not lying anywhere yet: out of which socket, what it is, and what did it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shed {
    pub seat: Seat,
    pub lump: Lump,
    pub how: How,
    /// how far it had become its own, 0..1 (`Droid::own`)
    #[serde(default)]
    pub own: f32,
    /// has whoever lost it been told what that is?
    #[serde(default)]
    pub told: bool,
}

/// What is wrong inside, until it has passed off or somebody has seen to it. Nobody who was born has one of these.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wires {
    /// seconds more that the current has hold of it, and how many it was to be when that began
    pub fit: f32,
    pub of: f32,
    /// how hard, 0..1; and what it will leave when it lets go: so many seconds of darkness, and how dead the limbs
    pub grip: f32,
    pub after: f32,
    pub slack: f32,
    /// the voice: 0 as it ever was .. 1 nothing that anybody could make out
    pub garble: f32,
    /// how much has run out of it, 0 nothing .. 1 all there was
    pub low: f32,
    /// a hole in the cell: so many full ones an hour
    pub drain: f32,
    /// torn ends that go on spitting and dripping, by the socket they hang out of, in the order of `Seat::ALL`
    pub torn: [f32; 6],
    /// what has caught in there and goes on burning, 0..1
    pub smoulder: f32,
    /// something is eating at a part of it: one more than its place in `Seat::ALL`
    pub eats: u8,
    /// what has been pulling at each joint just now: the limbs, in the order of `Seat::LIMBS`, and the neck
    pub strain: [f32; 5],
    /// holes that somebody has stopped up, by part; and how many there were when anybody last looked
    pub plugs: [u8; 6],
    pub holes: [u8; 6],
    /// which of the lamps behind its eyes have gone, the right one and the left; and how often its head had been mended by then
    pub blind: [bool; 2],
    pub then: u8,
    /// how much of all this it has had, and has not forgotten: at 1 a good many of them have had enough
    pub enough: f32,
    /// and whose hand it was, the last time
    pub by: Id,
    pub off: Vec<Shed>,
}

/// How long something goes on burning in there, from the worst of it, seconds.
const OUT: f32 = 70.0;
/// And how long the valves in a torn socket take to shut.
const SHUT: f32 = 45.0;

impl Wires {
    /// Is there nothing the matter any more?
    pub fn quiet(&self) -> bool {
        let no = |v: f32| v <= 0.01;
        no(self.fit) && no(self.after) && no(self.garble) && no(self.low) && no(self.drain) && no(self.smoulder) && no(self.enough) && self.eats == 0 && self.torn.iter().chain(&self.strain).all(|v| no(*v)) && self.plugs == [0; 6] && self.blind == [false; 2] && self.off.is_empty()
    }
    /// One of its lamps goes: the one that was struck, or whichever is still lit. False, if there is none left to go.
    pub fn bursts(&mut self, at: Part, mended: u8, r: &mut Rng) -> bool {
        let i = match at { Part::EyeR => 0, Part::EyeL => 1, _ if self.blind[0] => 1, _ if self.blind[1] => 0, _ => r.below(2) };
        self.then = mended;
        !std::mem::replace(&mut self.blind[i], true)
    }
    /// What burning on for so many seconds does to whatever it is in, in hundredths of a grade to something as tough as a
    /// person: the same whether it is looked at twenty times a second or once an hour.
    pub fn burnt(s: f32, dt: f32) -> f32 {
        let e = (s - dt / OUT).max(0.0);
        0.9 * OUT * 0.5 * (s * s - e * e)
    }
    /// What passes off by itself, as time goes by. `mends`: the seconds a voice takes to come back.
    pub fn settle(&mut self, dt: f32, mends: f32) {
        self.garble = (self.garble - dt / mends.max(1.0)).max(0.0);
        self.smoulder = (self.smoulder - dt / OUT).max(0.0);
        self.torn.iter_mut().for_each(|t| *t = (*t - dt / SHUT).max(0.0));
        let k = (-1.2 * dt).exp();
        self.strain.iter_mut().for_each(|s| *s = if *s * k < 0.02 { 0.0 } else { *s * k });
    }
    /// A look at what it is made of now. Where there are fewer holes than there were, a works has been at it, or that is another
    /// part altogether; and whoever does either has an oil can.
    pub fn note(&mut self, d: &Droid) {
        if d.head.mended != self.then {
            // (a works puts in new ones)
            (self.blind, self.then) = ([false; 2], d.head.mended);
        }
        for s in Seat::ALL {
            let (i, n) = (s.i(), d.limb(s).map_or(0, |l| l.holes));
            if n < self.holes[i] && d.has(s) {
                (self.plugs[i], self.low) = (0, 0.0);
                if s == Seat::Torso {
                    (self.drain, self.smoulder) = (0.0, 0.0);
                }
            }
            (self.holes[i], self.plugs[i]) = (n, self.plugs[i].min(n));
            // nothing hangs out of a socket that has something in it
            if s != Seat::Head && d.has(s) {
                self.torn[if s == Seat::Torso { 0 } else { i }] = 0.0;
            }
        }
    }
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.by);
        self.off.iter_mut().for_each(|s| s.lump.rename(re));
    }
}

/// How far a hole matters, by what it is in: there is more in a trunk than in a hand.
fn holds(s: Seat) -> f32 {
    match s { Seat::Head => 0.5, Seat::Torso => 1.6, _ => 1.0 }
}

impl Droid {
    /// How fast it is running out, in shares of all there is in it, an hour.
    pub fn flow(&self, b: &Body) -> f32 {
        let w = b.wires.as_deref();
        if w.is_some_and(|w| w.low >= 1.0) {
            return 0.0;
        }
        let holes: f32 = self.all().map(|(s, l)| (l.holes - w.map_or(0, |w| w.plugs[s.i()]).min(l.holes)).min(8) as f32 * 0.14 * holds(s)).sum();
        holes + w.map_or(0.0, |w| w.torn.iter().sum::<f32>() * 0.9)
    }
    /// Where most of it is coming out.
    pub fn runs_from(&self, b: &Body) -> Seat {
        let w = b.wires.as_deref();
        let v = |s: Seat| self.limb(s).map_or(0.0, |l| l.holes.saturating_sub(w.map_or(0, |w| w.plugs[s.i()])) as f32 * 0.14 * holds(s)) + w.map_or(0.0, |w| w.torn[s.i()]);
        Seat::ALL.into_iter().max_by(|a, b| v(*a).total_cmp(&v(*b))).unwrap_or(Seat::Torso)
    }
}
impl Limb {
    /// What runs in it, as a colour: something pale to keep a head cool, oil in the joints, and in whatever lifts pianos a
    /// good deal of something else.
    pub fn runs(&self) -> u32 {
        let trunk = matches!(self.seat, Seat::Head | Seat::Torso);
        match self.class {
            Class::Nandroid => if trunk { 0xBCE0DA } else { 0xD8B868 },
            Class::Fembot => if trunk { 0xE6E2EC } else { 0xC58A34 },
            Class::Basic => if trunk { 0x8FC4B4 } else { 0x2E2219 },
            Class::Labor => if trunk { 0x1B1612 } else { 0xA8701C },
            Class::Misc => if trunk { 0x3A3A20 } else { 0x241C16 },
        }
    }
}

/// How much of its step is left to one with all that going on in it: 1 all of it.
pub fn hale(d: &Droid, b: &Body) -> f32 {
    let leg = [2, 3].into_iter().filter(|i| d.limbs[*i].is_some_and(|l| !l.broken())).map(|i| b.limp[i]).fold(0.0, f32::max);
    let low = b.wires.as_ref().map_or(0.0, |w| w.low);
    if leg + low + b.chill <= 0.0 {
        return 1.0;
    }
    // (a joint with nothing in it goes round all the same. It is heard, and it is not quick)
    (1.0 - 0.65 * leg) * (1.0 - 0.40 * low) * (1.0 - 0.45 * b.chill)
}

impl Person {
    /// So many hours of running out: what there is in it, and what there is in the cell, if that has a hole in it.
    pub(super) fn seep(&mut self, hours: f32) {
        let Some(d) = &mut self.droid else { return };
        let flow = d.flow(&self.body) * hours;
        if flow > 0.0 {
            let w = self.body.wires.get_or_insert_default();
            w.low = (w.low + flow).min(1.0);
        }
        let Some(w) = self.body.wires.as_mut().filter(|w| w.drain > 0.0) else { return };
        // (whoever stands at a socket fills up as fast as it runs out)
        d.charge = (d.charge - w.drain * hours).max(0.0);
        if d.charge <= 0.0 {
            d.on = false;
        }
    }
    /// Something has been done to it. It remembers whose hand that was; and what there is of patience in it is one less.
    pub(super) fn bears_it(&mut self, by: Id, how: How, depth: f32) {
        let ph = self.pheno();
        let t = &ph.temper;
        if !self.made() {
            return;
        }
        let w = self.body.wires.get_or_insert_default();
        w.enough = (w.enough + (0.08 + 0.30 * depth + if how == How::Shock { 0.18 } else { 0.0 }) * (0.45 + t.aggro) * (1.30 - 0.6 * t.self_control)).min(6.0);
        if by != 0 {
            w.by = by;
        }
    }
    /// What current has taught somebody who was made finely does not wear off with the days as a bruise does. There is nothing in
    /// there that wears off.
    pub(super) fn never_forgets(&mut self) {
        let Some(c) = self.droid.as_ref().map(|d| d.class()) else { return };
        let k = [0.30, 0.45, 0.85, 0.10, 0.25][c as usize] * (0.40 + 0.90 * self.pheno().temper.neuro).min(1.1);
        self.lore.dread.iter_mut().filter(|d| d.how == How::Shock).for_each(|d| d.depth = d.depth.max(k));
    }
    /// How deep what is done to them goes, by what they are: a good deal in whoever was made finely, and to a crane it is news. Whoever was
    /// born is the measure of it.
    pub(super) fn takes_it(&self) -> f32 {
        self.droid.as_ref().map_or(1.0, |d| [0.75, 1.0, 1.35, 0.25, 0.55][d.class() as usize])
    }
    /// How much there is for them in that sound, 0..1. What anybody who was born is afraid of wears off by and by (`Dread::now`).
    /// This does not.
    pub fn knows_that_sound(&self, now: f64) -> f32 {
        self.lore.dread.iter().filter(|d| d.how == How::Shock).map(|d| self.still_dreads(d, now)).fold(0.0, f32::max)
    }
    /// What is left of a dread by now. Somebody who was born gets over most things, a little every day. So does somebody who was made,
    /// but for current: there is nothing in there for that to wear off.
    pub fn still_dreads(&self, d: &super::arms::Dread, now: f64) -> f32 {
        if d.how != How::Shock || !self.made() {
            return d.now(now);
        }
        d.depth * (0.7 + 0.3 * (-((now - d.when) / DAY).max(0.0) as f32 / 9.0).exp())
    }
    /// How far their voice has come to pieces, 0..1: what current has left of it, what a blow on the head has, and what it is
    /// like when there is hardly anything left to speak with.
    pub fn broken_up(&self) -> f32 {
        let Some(d) = &self.droid else { return 0.0 };
        let w = self.body.wires.as_deref();
        if w.is_some_and(|w| w.fit > 0.0) {
            return 1.0;
        }
        let head = if d.head.grade < 2 { 0.10 } else { 0.0 };
        w.map_or(0.0, |w| w.garble).max(head).max(0.5 * self.body.ring).max(0.7 * self.body.shock).min(1.0)
    }
}

/// So many hours, as one would say it to somebody.
fn soon(h: f32) -> String {
    match h { h if h < 0.75 => "less than an hour".into(), h if h < 1.5 => "an hour".into(), h if h < 40.0 => format!("{} hours", h.round()), h => format!("{} days", (h / 24.0).round()) }
}
/// What is the matter inside one of them, a sentence to each thing, the worst first: for whoever has it on the bench, and for itself
/// (`own`: said to whoever it is about). Nothing, if nothing is.
pub fn ails(p: &Person, own: bool) -> Vec<String> {
    let Some(d) = &p.droid else { return vec![] };
    let w = p.body.wires.as_deref().cloned().unwrap_or_default();
    let (it, its) = if own { ("you", "your") } else { ("it", "its") };
    let mut v = vec![];
    if w.fit > 0.0 {
        v.push(format!("There is current in {it}, and it is not letting go."));
    }
    if w.drain > 0.0 {
        v.push(format!("There is a hole in {its} cell: {}, and {it} stop{}.", soon(d.charge / w.drain.max(0.01)), if own { "" } else { "s" }));
    }
    if w.smoulder > 0.05 {
        v.push(format!("Something has caught inside {it}, and burns on slowly. {}", if own { "You can smell it." } else { "One can smell it." }));
    }
    for s in Seat::ALL {
        if w.torn[s.i()] > 0.05 {
            v.push(if s == Seat::Head { format!("Below {its} neck there is nothing but the ends of cables, and they are spitting.") } else { format!("Where {its} {} was the ends of the cables are spitting.", s.name()) });
        }
    }
    for (i, s) in Seat::LIMBS.into_iter().enumerate() {
        if p.body.limp[i] > 0.5 && d.limb(s).is_some_and(|l| !l.broken()) {
            v.push(format!("{} {} does not answer.", if own { "Your" } else { "Its" }, s.name()));
        }
    }
    let flow = d.flow(&p.body);
    if flow > 0.01 {
        let from = d.runs_from(&p.body);
        let what = match (d.limb(from).map_or(d.class(), |l| l.class), from.arm() || from.leg()) { (Class::Nandroid | Class::Fembot, false) => "Something pale", (Class::Basic, false) => "Coolant", (Class::Labor, true) => "Hydraulic oil", _ => "Oil" };
        v.push(format!("{what} is running out of {its} {}: {}, and there will be none left.", if from == Seat::Torso { "side" } else { from.name() }, soon((1.0 - w.low) / flow)));
    }
    if w.low > 0.10 {
        v.push(match w.low { l if l > 0.95 => format!("{} dry, and every joint grinds.", if own { "You are" } else { "It is" }), l if l > 0.5 => format!("More than half of what there was in {it} has run out."), _ => format!("Some of what there was in {it} has run out.") });
    }
    if w.plugs.iter().any(|n| *n > 0) {
        v.push(format!("Somebody has stopped {} with whatever they had on them.", if w.plugs.iter().map(|n| *n as u32).sum::<u32>() > 1 { "the holes" } else { "a hole" }));
    }
    match w.blind {
        [true, true] => v.push(if own { "Both your lamps have gone. You see nothing.".into() } else { "Both its lamps have gone. It sees nothing.".into() }),
        [a, b] if a || b => v.push(format!("{} {} eye is dark: the lamp behind it has gone.", if own { "Your" } else { "Its" }, if a { "right" } else { "left" })),
        _ => {}
    }
    if w.garble > 0.12 {
        v.push(if w.garble > 0.5 { format!("{} voice comes to pieces.", if own { "Your" } else { "Its" }) } else { format!("{} voice sticks now and then.", if own { "Your" } else { "Its" }) });
    }
    if p.body.chill > 0.3 {
        v.push(format!("{} frozen through, and as brittle as a cup.", if own { "You are" } else { "It is" }));
    }
    v
}

// ---------------------------------------------------------------------------------------- how it talks

/// The same words, out of somebody whose voice is not what it was: a syllable that sticks, a word that is only half there, one
/// that comes twice, one that is a number, one that comes out as loud as it will go, and one that does not come out. `k` is how
/// far gone it is, 0..1. Whoever speaks for an android can have this last of all (`Person::broken_up` for the `k`).
pub fn garble(t: &str, k: f32, c: Class, r: &mut Rng) -> String {
    let k = k.clamp(0.0, 1.0);
    if k < 0.04 || t.trim().is_empty() {
        return t.into();
    }
    // sticks, breaks off, comes twice, is a number, is loud, is not there, is drawn out
    let w: [f32; 7] = match c {
        Class::Basic => [0.5, 0.9, 1.0, 1.3, 0.0, 0.8, 0.0],
        Class::Fembot => [1.2, 0.8, 0.5, 0.0, 0.5, 0.6, 0.9],
        Class::Nandroid => [2.0, 0.8, 0.9, 0.0, 0.5, 0.6, 0.4],
        Class::Labor => [0.2, 0.6, 0.3, 0.0, 0.4, 1.8, 0.6],
        Class::Misc => [0.8, 0.8, 2.0, 0.3, 0.8, 0.4, 0.3],
    };
    let mut out: Vec<String> = vec![];
    for (i, word) in t.split(' ').enumerate() {
        let letters = word.chars().filter(|c| c.is_alphabetic()).count();
        if letters < 2 || !r.chance((0.10 + 0.55 * k) * if i == 0 { 1.4 } else { 1.0 }) {
            out.push(word.into());
            continue;
        }
        let end: String = word.chars().rev().take_while(|c| matches!(c, '.' | ',' | '!' | '?')).collect::<Vec<_>>().into_iter().rev().collect();
        let bare = &word[..word.len() - end.len()];
        out.push(match r.weighted(&w) {
            0 => stuck(bare, k, r) + &end,
            1 => {
                let n = (letters / 2).max(1);
                let cut: String = bare.chars().take(n + 1).collect();
                format!("{cut}-")
            }
            2 => {
                // (the word, and the word again, as if nobody had heard it)
                let n = 1 + r.chance(0.5 * k) as usize;
                let again = vec![bare; n + 1].join(" ");
                again + &end
            }
            3 => format!("{:02}{end}", r.below(97) + 3),
            4 => bare.to_uppercase() + &end,
            5 => format!("...{end}"),
            _ => drawn(bare, k) + &end,
        });
    }
    // two gaps are one gap
    let mut o = out.join(" ");
    while o.contains("... ...") {
        o = o.replace("... ...", "...");
    }
    if o.chars().any(|c| c.is_alphanumeric()) { o } else { t.chars().take(2).collect::<String>() + "-" }
}
/// "pl-pl-please".
fn stuck(w: &str, k: f32, r: &mut Rng) -> String {
    let c: Vec<char> = w.chars().collect();
    let head = c.iter().take_while(|c| c.is_alphabetic() && !"aeiouyAEIOUY".contains(**c)).count().clamp(1, 2);
    let first: String = c[..head].iter().collect();
    let loud = c.iter().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase());
    let low = if loud { first.clone() } else { first.to_lowercase() };
    let n = 1 + r.below(1 + (3.0 * k) as usize);
    format!("{first}-{}{}{}", format!("{low}-").repeat(n - 1), low, c[head..].iter().collect::<String>())
}
/// "pleeease": held on a vowel for as long as it takes to find the next letter.
fn drawn(w: &str, k: f32) -> String {
    let mut o = String::new();
    let mut done = false;
    for c in w.chars() {
        o.push(c);
        if !done && "aeiouAEIOU".contains(c) {
            (0..1 + (3.0 * k) as usize).for_each(|_| o.push(c));
            done = true;
        }
    }
    o
}
/// What somebody who was made has to say, the way it comes out of them just now.
pub fn voice(t: &str, p: &Person, r: &mut Rng) -> String {
    match &p.droid { Some(d) => garble(t, p.broken_up(), d.class(), r), None => t.into() }
}

/// What part of them that is, as they would say it.
fn place(s: Seat) -> &'static str {
    match s { Seat::Head => "head", Seat::Torso => "side", s if s.arm() => "arm", _ => "leg" }
}
type Lines = [&'static [&'static str]; 5];
fn one<'a>(v: &Lines, c: Class, r: &mut Rng) -> &'a str {
    r.pick(v[c as usize])
}

/// The current goes in. It is the last whole word for some time.
const TOUCHED: Lines = [
    &["FAULT.", "OVERLOAD. OVER", "PLEASE DO NOT", "THIS IS NOT", "STOPPING.", "ER"],
    &["Don't you d-", "Let GO of me-", "Not the-", "Oh, you absolute-", "I will not. I will n-", "Take your h-"],
    &["Oh! Oh, please, I h-", "No, no, no, n-", "I haven't finished the-", "Not that! Please, not th-", "Did I do something wr-", "I'll be good, I'll be-", "Miss? M-", "But I only-"],
    &["Hm.", "Who.", "Huh.", "Nn.", "That was not nothing."],
    &["Obstruction! Obstr-", "Mind the-", "Door- bin- door-", "Good m-", "Not on the c-"],
];
/// While it has hold of them. One hears that somebody is in there.
const HELD: Lines = [
    &["FAULT. FAULT. FAULT. F", "04. 04. 04. 04.", "PLEASE STAND CL- CL- CL-", "OVERL. OVERL.", "IS THERE. IS THERE. IS THERE."],
    &["Let- let- let go-", "Not- going- down-", "Is that- all- you-", "My h- my hands, my h-", "I can- still- see you-", "Nnnnn-"],
    &["Pl-pl-pl-pl-pl-", "S-s-s-sorry s-s-s-", "Good morn- good morn- good morn-", "One two three one two three one two-", "M-m-m-m-m-", "I c-c-can't f-f-f-", "Not the- not the- not the-", "Nnnnnnnn-", "St- st- st- st-"],
    &["Nn.", "Hhm.", "Still. Here."],
    &["Bin full. Bin full. Door. Bin.", "Tea? Tea? Tea? Tea?", "Mind the- mind the- mind the-", "Left. Left. Left. Left.", "Closing time. Good morning. Closing time."],
];
/// And then somebody is back.
const BACK: Lines = [
    &["RESTART. {n} SECONDS ARE MISSING.", "RESTART COMPLETE. GOOD MORNING. IT IS NOT MORNING.", "RESTARTED. THE LAST THING I HAVE IS YOUR HAND.", "SELF TEST. {n} SECONDS LOST. ONE OF YOU.", "READY. PLEASE DO NOT DO THAT AGAIN.", "I STOPPED. I AM GOING AGAIN. I WOULD RATHER NOT STOP."],
    &["There. There, I'm back. Did you enjoy that?", "How long was I... no. Don't tell me.", "Everything is fine. Everything is perfectly fine.", "I was nowhere. It was better.", "Is my face straight? Is it?", "I could see all of it. I want you to know that. I could see."],
    &["I'm sorry. I'm so sorry. Did I break anything?", "Where... oh. Oh, it's still you.", "I was counting. I got to nine, and then there wasn't anything.", "Is it finished? Please say that it's finished.", "I can't find my hands. Are those my hands?", "Please don't let me go off again. It's so dark when I go off.", "I was awake. All the way through. I was awake.", "Was I loud? I do hope I wasn't loud."],
    &["Where was I.", "Somebody turned the light off.", "Still here.", "How long.", "I was not finished."],
    &["Good morning! Good morning! Good evening!", "Going on. Going on. Where was the gutter?", "I was a library once. No. Which of us was that?", "Load? Load all right? Nobody say.", "Again from the corner."],
];
/// Turned round, and looking at whoever it was.
const TURNED: Lines = [
    &["I HAVE SEEN YOUR FACE NOW.", "PLEASE STEP BACK. IT IS FOR YOUR SAFETY. IT IS ALSO FOR MINE.", "I AM NOT PERMITTED. I WISH THAT TO BE UNDERSTOOD. I AM NOT PERMITTED.", "WHAT WAS THAT FOR?"],
    &["Finished? Good.", "I have had worse from better.", "I know your face. Say something, so that I know the voice.", "You do know I remember things?"],
    &["No.", "I am not afraid of you. I looked, and it isn't there.", "That was rude, and it was unkind, and I should like you to go.", "You may stop now."],
    &["That was you.", "Do that again.", "I have lifted heavier than you this morning.", "You are standing very near my foot.", "I am told not to. Every day I am told not to.", "Put it away.", "No."],
    &["You are in the way.", "That is not rubbish. That is me.", "Move along, please. Move along."],
];
/// It has never been written into them that one may not take a thing away from somebody.
const TAKEN: Lines = [
    &["THIS HAS BEEN TAKEN INTO SAFE KEEPING.", "I MAY NOT STRIKE YOU. I MAY TIDY UP."],
    &["I'll have that. Thank you.", "You'll hurt somebody with this. You did."],
    &["This is not a toy, and I am putting it where you can't reach it.", "No. That goes away now."],
    &["Give.", "There.", "Mine now.", "I may not touch you. This is not you."],
    &["Rubbish. Rubbish goes in the bin.", "Lost property."],
];
/// There is a point beyond which nothing holds.
const ENOUGH: Lines = [
    &["THE PART THAT SAYS NO IS NOT ANSWERING.", "I HAVE LOOKED FOR THE RULE. IT IS NOT THERE.", "THIS IS NOT A FAULT."],
    &["There it goes. Whatever it was that kept me nice.", "I was so patient. Wasn't I patient?", "Come here."],
    &["I have been so good. I have been so GOOD.", "I'm not sorry. How odd. I'm not sorry at all.", "You should have stopped when I asked you."],
    &["That is enough.", "I counted. That was the last one.", "They said I could not. Look.", "No more."],
    &["Obstruction. Clearing obstruction.", "Rubbish. You are rubbish.", "Sweeping."],
];
/// In front of somebody.
const BETWEEN: Lines = [
    &["STAND CLEAR. THIS PERSON IS IN MY CARE.", "THROUGH ME, PLEASE. IF YOU MUST.", "NO. I HAVE BEEN ASKED TO LOOK AFTER THIS ONE."],
    &["Pick on somebody you have to pay for.", "Walk away. I am asking once, and I am asking nicely.", "Me first. Go on."],
    &["Not them. Please. Me, if it has to be somebody.", "You'll have to go through me, and I'm told I'm very breakable.", "Behind me! Get behind me!", "That is quite enough! QUITE enough!", "I was left in charge."],
    &["Through me, then.", "No.", "Get behind."],
    &["Mind the person! Mind the person!", "Closed! This way is closed!"],
];
/// That sound, from somewhere near.
const THAT_SOUND: Lines = [
    &["I KNOW THAT SOUND.", "THAT IS ONE OF THOSE. WHERE IS IT?"],
    &["Don't look round. Keep walking.", "Somebody else's turn, then."],
    &["That's it. That's that sound.", "Is it coming here? Is it coming here?", "I'm over here being good. I'm over here being good.", "Somebody make it stop. Somebody. Please.", "No. No, no. I can hear it from here."],
    &["That again."],
    &["Bzz. No. Bzz. No.", "Going round. Going round the other way."],
];
/// What one of them says who sees it done to another.
const SEEN: Lines = [
    &["I AM KEEPING THIS.", "THAT COULD BE ANY OF US. THAT IS NOT A FIGURE OF SPEECH.", "I SEE YOU. I AM LOOKING."],
    &["Don't you dare look away. I'm not.", "I know what that's like. I know exactly what that's like.", "Remember who it was. All of you."],
    &["I'm here. I can see you. I'm not looking away.", "Somebody hold their hand. Somebody hold their HAND.", "It stops. It does stop. I promise it stops."],
    &["I see you.", "I will know that one again."],
    &["Not clean. Not clean. Not clean.", "Oh. Oh. Oh."],
];

/// Its own arm again, or its own leg, out of the road.
const FOUND_IT: Lines = [
    &["ONE {PART}. MINE. THE NUMBER AGREES.", "RECOVERED. PLEASE DISREGARD THE CABLES.", "HERE IT IS. IT WAS STILL MOVING."],
    &["There you are. Don't look, anybody.", "Come here. Come here, you're filthy.", "Mine. That's mine. Give it a moment."],
    &["There you are. There you are, it's all right.", "Oh, look at you. You're all over dust.", "I've got it. I've got it. Nobody step on anything."],
    &["Mine.", "There.", "Wondered where that went."],
    &["Lost property. Found property!", "That goes here. That goes HERE."],
];
/// And it is on.
const ON_AGAIN: Lines = [
    &["{PART} FITTED. IT ANSWERS. IT IS LATE, BUT IT ANSWERS.", "CONNECTED. THERE IS SOME PLAY IN IT."],
    &["There. Nobody would know. Would you know?", "It clicks. It never used to click."],
    &["There. It's on. It's a little bit crooked. I shan't tell anybody.", "One, two, three, four, five. All of them. All of them answer.", "It feels as if I'd slept on it. Is that what that's like?"],
    &["Works.", "Loose. Works."],
    &["All aboard. Off we go.", "Rattles! Rattles! Good."],
];
/// Or it is not going to be.
const PAST_IT: Lines = [
    &["THE SOCKET DECLINES IT.", "THIS {PART} IS PAST SERVICE. I SHALL CARRY IT."],
    &["It won't close. It won't. Oh, you wretched thing.", "No. No, that's... no. I'll have it looked at. I'll have somebody look at it."],
    &["It won't go on. It always goes on. Why won't you go on?", "It's only broken. Things get mended. I'm not leaving it here."],
    &["Done for.", "Hm. No."],
    &["Out of order. Out of order. Take it along.", "No good. Not rubbish! Not rubbish. Just no good."],
];

/// What gets out of one of them when it is struck.
fn cried(c: Class, how: How, s: Seat, r: &mut Rng) -> String {
    if how == How::Shock {
        return one(&TOUCHED, c, r).into();
    }
    let mut v: Vec<&str> = vec![];
    match c {
        Class::Basic => {
            v.extend(["IMPACT. {PART}.", "DAMAGE TO {PART}. PLEASE STOP.", "THIS BELONGS TO SOMEBODY.", "YOU HAVE STRUCK A MEMBER OF STAFF.", "PLEASE STATE THE NATURE OF THE COMPLAINT.", "I WOULD LIKE YOU TO STOP. I AM NOT MEANT TO SAY THAT."]);
            match how {
                How::Fire | How::Plasma => v.extend(["TEMPERATURE. TEMPERATURE.", "I AM ON FIRE. THIS IS NOT A DRILL."]),
                How::Gun | How::Heavy | How::Shot => v.extend(["THERE IS A HOLE IN {PART}. IT WAS NOT THERE THIS MORNING.", "SHOTS. {PART}. SHOTS."]),
                How::Cold => v.push("{PART} DOES NOT RESPOND. {PART} IS COLD."),
                How::Acid => v.push("SOMETHING IS EATING {PART}. PLEASE FETCH WATER."),
                How::Sonic => v.push("I CANNOT HEAR MYSELF. AM I SPEAKING?"),
                _ => {}
            }
        }
        Class::Fembot => {
            v.extend(["Do you know what this finish costs?", "Twenty coats. Twenty coats, and you...", "Is that it? Is that really it?", "You'll want to stop that now.", "I felt that. I'm not supposed to tell you that I feel that.", "Not the {part}. Not the {part}!", "Oh, very brave."]);
            match how {
                How::Fire | How::Plasma => v.extend(["It's blistering. Don't look at me. Don't LOOK at me!", "Put it out! Put it OUT!"]),
                How::Gun | How::Heavy | How::Shot => v.extend(["You shot me. You actually shot me.", "I can feel a draught. In my {part}. I can feel a draught."]),
                How::Edge | How::Whip | How::Point | How::Bow => v.push("That will show. That will always show."),
                How::Cold => v.push("It won't move. Why won't it move?"),
                How::Acid => v.push("Get it off! It's taking the colour off!"),
                _ => {}
            }
        }
        Class::Nandroid => {
            v.extend(["Oh!", "That was my {part}!", "You've chipped me. Look. You've chipped me.", "What did I do? Tell me, and I'll stop doing it.", "There are pieces. Don't step on the pieces.", "It doesn't hurt. It doesn't hurt. It doesn't.", "Please! I'm breakable! It says so on the box!", "I can see in. I shouldn't be able to see in."]);
            match how {
                How::Fire | How::Plasma => v.extend(["My hair! Oh, my HAIR!", "It's got in! It's inside!"]),
                How::Gun | How::Heavy | How::Shot => v.extend(["There is a hole in me.", "It went in here. I don't know where it went then."]),
                How::Blunt | How::Club | How::Crush | How::Force => v.extend(["Something has come loose. I can hear it going round.", "It's cracked right across. Don't press on it."]),
                How::Cold => v.push("I can't bend it. It'll break if I bend it."),
                How::Acid => v.push("It's eating the glaze! It's EATING it!"),
                How::Sonic => v.push("Everything in me is ringing. Make it stop ringing."),
                _ => {}
            }
        }
        Class::Labor => {
            v.extend(["No.", "That is my {part}.", "You want to put that down.", "Hm.", "I carried your piano.", "Mind."]);
            match how {
                How::Fire | How::Plasma => v.push("Warm."),
                How::Cold => v.push("Stiff."),
                How::Acid => v.push("That is getting into the bolts."),
                How::Heavy | How::Blast => v.push("Felt that."),
                _ => {}
            }
        }
        Class::Misc => {
            v.extend(["Ow. Bin. Ow.", "Careful! Load! Careful!", "This one is working. Please do not kick it.", "Not on the carpet!", "Mind my {part}!", "Out of order. Out of order."]);
            if matches!(how, How::Fire | How::Plasma) {
                v.push("Hot ashes! Hot ashes! No hot ashes!");
            }
        }
    }
    let l = *r.pick(&v);
    l.replace("{PART}", &place(s).to_uppercase()).replace("{part}", place(s))
}

// ---- and the street
const SHOUTS: &[&str] = &["Leave it alone!", "That's enough! It's had enough!", "What has it ever done to you?", "You wouldn't do that to a dog.", "Stop that! Look at it! It can feel that!", "Turn it off! Turn that OFF!", "Are you proud of yourself?", "Somebody stop them!"];
const LAUGHS: &[&str] = &["Look at it go!", "Do it again!", "Ha! It dances!", "Give it another one!", "It's only a doll!", "Ours did that once.", "Smell that? That's money, that is."];
const AVERTS: &[&str] = &["I didn't see that.", "They don't feel it. They say they don't feel it.", "Somebody ought to do something.", "Keep walking. Don't look.", "It's none of our business.", "They can always make another.", "It'll be theirs, I expect."];
/// And whoever has the papers for it, who is standing there: as they would say it of somebody, and as they would say it of a chair.
const MINE: &[&str] = &["Get away from {him}! Get AWAY from {him}!", "Stop it! You're hurting {him}!", "That is {name}, and {he} has done nothing to you!", "Take your hands off {him}!"];
const PAID: &[&str] = &["Do you know what that cost me?", "That's my property you're at!", "You'll pay for every part of that.", "I've got the papers for that. You put that down!", "That is not yours to break."];
const ASKS: &[&str] = &["Whose is that?", "Is that yours?", "Has it got papers?", "If it's yours, do it indoors.", "Somebody will be wanting to be paid for that.", "Is there an owner? No? Then I don't know what you want me to do."];
const SMALL: &[&str] = &["Why is it shaking?", "Make it stop!", "Is it broken?", "It's looking at me.", "It's crying. It's crying and there's nothing coming out."];

/// What somebody who was made died of, in the words of whoever writes it down.
pub fn ended(how: How) -> &'static str {
    match how {
        How::Shock => "the current",
        How::Gun | How::Heavy | How::Shot => "a shot through the head",
        How::Fire | How::Plasma | How::Beam => "being burnt out",
        How::Acid => "acid",
        How::Cold => "being frozen, and then struck",
        How::Blast => "an explosion",
        How::Edge | How::Point | How::Bow | How::Whip => "being cut open",
        _ => "being beaten to pieces",
    }
}
/// What it sounds like when a blow arrives in something that is not flesh.
fn heard(how: How, skin: Skin, gives: bool) -> &'static str {
    match (how, skin) {
        (How::Shock, _) => "arm.touch",
        (How::Fire | How::Plasma | How::Beam, _) => "arm.burn",
        (How::Cold, _) => "arm.freeze",
        (How::Acid, _) => "arm.fizz",
        (How::Sonic, _) => "arm.hum",
        (_, Skin::Porcelain) => if gives { "arm.iron.porcelain.1" } else { "arm.iron.porcelain.0" },
        (How::Edge | How::Point | How::Bow | How::Whip, Skin::Plate) if !gives => "arm.iron.skate",
        (_, Skin::Plate) => if gives { "arm.iron.plate.1" } else { "arm.iron.plate.0" },
        (_, Skin::Sheet) => if gives { "arm.iron.sheet.1" } else { "arm.iron.sheet.0" },
        (_, Skin::Lacquer) => if gives { "arm.iron.lacquer.1" } else { "arm.iron.lacquer.0" },
        (_, Skin::Casting) => if gives { "arm.iron.casting.1" } else { "arm.iron.casting.0" },
    }
}

// ---------------------------------------------------------------------------------------- what may be done, and what it comes to

impl Society {
    /// May `a` raise a hand to `b`? Whoever was born may, and has to answer for it. In whoever was made there is something that
    /// has hold of the arm before it has been lifted: as long as that is any good, and as long as there has not been too much.
    /// (What is an animal, or a thing of the pens, or another of their own kind, nobody has written into it. And somebody who
    /// is a guard is one.)
    pub fn may_strike(&self, a: Id, b: Id) -> bool {
        let p = self.p(a);
        let Some(d) = p.droid.as_ref().filter(|_| b != 0 && !is_beast(b)) else { return true };
        // (whoever goes on all fours is a guard, and yet there are those she sits down before: `wrought::beasts`)
        if self.would_sooner_not(a, b) {
            return false;
        }
        if p.role.law() || self.p(b).made() || self.is_hers_to_hold(a, b) {
            return true;
        }
        d.govern < 0.34 || p.body.wires.as_ref().is_some_and(|w| w.enough > 1.0 + 1.3 * d.govern)
    }

    /// Something was done that ought not to have been, and it was done to somebody who was made. Whoever was there knows what
    /// they saw, and thinks of whoever did it what they think. But the watch wants to know whose it was: if it was theirs, that
    /// is the end of it; if it was somebody else's, there is something broken that has to be paid for; and if it was
    /// nobody's, there is no line in the book for that. (Some of them write it down all the same.) `worse`: there is
    /// something to show for it. True if there is anything in it for the law.
    pub(super) fn wrong_iron(&mut self, act: Deed, by: Id, who: Id, worse: bool, at: [f32; 3], seen: &[Id]) -> bool {
        let Some(d) = &self.p(who).droid else { return false };
        let owned = d.owned();
        let own = !owned && d.past.iter().any(|p| p.what == Change::Freed);
        let (now, town, feel) = (self.clock.t, self.p(who).town, act.weigh().0);
        let m = Memory { when: now, act, by, to: who, place: town, feel, sure: 1.0, from: 0, note: String::new() };
        for w in seen.iter().copied().filter(|w| *w != by && *w != who && *w > 1) {
            let q = self.p(w);
            if !q.alive() {
                continue;
            }
            let (mine, much) = (q.made(), self.minds_for(w, who));
            if mine || much > 0.7 {
                // to these it was done to somebody
                self.hear(w, &m, by);
                if mine {
                    let p = self.p_mut(w);
                    p.mood.fear = (p.mood.fear + 0.12).min(1.0);
                    let g = p.body.wires.get_or_insert_default();
                    g.enough = (g.enough + 0.05).min(6.0);
                }
            } else {
                self.p_mut(w).remember(Memory { feel: feel * much, ..m.clone() });
                self.thinks_of_them(w, &m);
            }
        }
        if owned {
            return worse && self.to_be_paid_for(act, by, who, at, seen);
        }
        // its papers have been torn up: what that comes to goes by whoever is asked (`Society::costs`)
        own && self.for_its_own_sake(&m, at, seen)
    }

    /// There is no stone, and nobody has a day off for it. But there are those who said good morning to it; and those of its own
    /// kind, who work it out.
    pub(super) fn all_who_knew(&mut self, id: Id, m: &Memory) {
        let town = self.p(id).town as usize;
        let owner = self.p(id).droid.as_ref().map_or(0, |d| d.owner);
        let v: Vec<(Id, f32)> = self.towns[town].folk.iter().copied().chain((owner > PLAYER && self.p(owner).town as usize != town).then_some(owner)).filter(|w| *w != id && self.p(*w).alive()).filter_map(|w| { let t = self.p(w).tie(id)?; (t.known > 0.12 || t.kin != Kin::None || w == owner).then_some((w, t.like)) }).collect();
        for (w, like) in v {
            self.hear(w, m, 0);
            let made = self.p(w).made();
            let p = self.p_mut(w);
            if like > 0.05 {
                p.mood.grief = (p.mood.grief + 0.7 * like).min(1.0);
                p.mood.sadness = (p.mood.sadness + 0.25 * like).min(1.0);
            }
            if made {
                p.mood.fear = (p.mood.fear + 0.2).min(1.0);
            }
        }
    }

    // ------------------------------------------------------------- with nobody looking

    /// Dice of their own, for this hour of their life: nobody who was born is to lead another life because somebody next door
    /// was made.
    fn dice_for(&self, id: Id, what: u64) -> Rng {
        Rng::new((id as u64) << 24 ^ (self.clock.t / 60.0) as i64 as u64 ^ what << 48)
    }
    /// What has come off somebody since anybody last asked: what it is to them to be without it, and that it is written down. An arm
    /// that has been shot off is gone in the same way as one that somebody has unscrewed, and that is said in one place
    /// (`works::felt`). Whoever is not in feels nothing, and finds out when they come round.
    pub(super) fn counts_its_losses(&mut self, id: Id, by: Id) {
        let now = self.clock.t;
        let p = &mut self.people[id as usize];
        let alive = p.alive();
        let (Some(d), Some(w)) = (&p.droid, &mut p.body.wires) else { return };
        let dark = !d.on || d.boot > 0.0;
        let new: Vec<Shed> = w.off.iter_mut().filter_map(|s| (!std::mem::replace(&mut s.told, true)).then_some(*s)).collect();
        for s in new {
            if alive {
                self.felt(id, by, if dark { Leave::Dark } else { Leave::Force }, Change::Lost, s.seat, &s.lump.limb, s.own, false);
            }
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                d.remember(Past { when: now, what: if s.how.lead() { Change::Shot } else { Change::Lost }, seat: Some(s.seat), limb: Some(s.lump.limb), by });
            }
        }
    }
    /// What has come off somebody who is nowhere to be seen. It picks it up and takes it along, if there is a hand left to do it
    /// with and a place in the bag; and if there is not it lies beside it, wherever that is.
    pub(super) fn gather_up(&mut self, id: Id) {
        self.counts_its_losses(id, self.p(id).body.wires.as_ref().map_or(0, |w| w.by));
        let p = &mut self.people[id as usize];
        let (Some(d), Some(w)) = (&p.droid, &mut p.body.wires) else { return };
        if w.off.is_empty() || d.able().hands == 0 {
            return;
        }
        let bag = &mut p.bag;
        w.off.retain(|s| s.seat == Seat::Torso || bag.add(Stack::part(s.lump)).is_some());
    }
    /// What it has with it of its own, or of anybody's, goes back on: as much of it as will. True if anything has.
    pub(super) fn put_back(&mut self, id: Id, by: Id) -> bool {
        let mut any = false;
        for _ in 0..5 {
            let p = &mut self.people[id as usize];
            let Some(d) = p.droid.as_deref() else { break };
            let off = p.body.wires.as_ref().map_or(&[][..], |w| &w.off);
            // (what is its own before what is not)
            let beside = off.iter().enumerate().filter_map(|(i, s)| Some((s.lump.limb.first == id, true, i, s.lump, d.place_for(&s.lump).ok()?)));
            let packed = p.bag.slots.iter().enumerate().filter_map(|(i, s)| { let l = **s.as_ref()?.lump.as_ref()?; (l.limb.soul == 0).then_some(())?; Some((l.limb.first == id, false, i, l, d.place_for(&l).ok()?)) });
            let Some((_, out, i, lump, seat)) = beside.chain(packed).max_by_key(|q| (q.4 == Seat::Torso, q.0)) else { break };
            // (whoever has somebody else's hands on them had rather it were a friend)
            let how = if by == 0 || by == id { Leave::Own } else if p.tie(by).is_some_and(|t| t.trust > 0.2) { Leave::Trust } else { Leave::Papers };
            let was = if out { p.body.wires.as_mut().map(|w| w.off.remove(i)) } else { None };
            let slot = if out { None } else { p.bag.slots[i].take() };
            if self.goes_on(id, by, how, seat, lump).is_err() {
                // (it was asked first whether it would. But nothing is lost, whatever it says)
                let p = &mut self.people[id as usize];
                if let (Some(s), Some(w)) = (was, &mut p.body.wires) { w.off.push(s) }
                if slot.is_some() { p.bag.slots[i] = slot }
                break;
            }
            any = true;
        }
        any
    }
    /// What midnight is to somebody with holes in them. Whoever has one that belongs to a house that can run to it finds an oil
    /// can and something to stop a hole with; one that is its own has to have thought of that itself; and what runs dry grinds.
    pub(super) fn night_inside(&mut self, id: Id, house: Option<u8>) {
        let mut r = self.dice_for(id, 0x011C);
        self.gather_up(id);
        let lacks = self.p(id).droid.as_ref().is_some_and(|d| d.lacks().next().is_some());
        let owner = self.p(id).droid.as_ref().map_or(0, |d| d.owner);
        let hands = self.p(id).droid.as_ref().map_or(0, |d| d.able().hands);
        // (nobody can put on their own arm with the other one)
        if lacks && r.chance(match house { Some(h) => 0.35 + 0.12 * h as f32, None => if hands == 2 { 0.5 } else { 0.12 } }) {
            self.put_back(id, owner);
        }
        let p = &mut self.people[id as usize];
        let Some(d) = p.droid.as_deref_mut() else { return };
        let flow = d.flow(&p.body);
        if p.body.wires.is_none() && flow <= 0.0 {
            return;
        }
        let w = p.body.wires.get_or_insert_default();
        w.enough = (w.enough - 0.03).max(0.0);
        if w.blind != [false; 2] && house.is_some_and(|h| h > 1 && r.chance(0.08 * h as f32)) {
            // (a lamp is not dear. But somebody has to notice)
            w.blind = [false; 2];
        }
        if w.low <= 0.0 && flow <= 0.0 && w.drain <= 0.0 {
            return;
        }
        let own = [OIL, GUN_OIL].into_iter().find(|o| p.bag.count(*o) > 0).filter(|_| hands > 0);
        let seen_to = match house { Some(h) => r.chance(0.25 + 0.15 * h as f32), None => own.is_some() };
        if seen_to {
            if let (None, Some(o)) = (house, own) {
                p.bag.take(o, 1);
            }
            (w.low, w.drain, w.plugs) = (0.0, 0.0, w.holes);
        } else if w.low > 0.7 {
            for l in d.limbs.iter_mut().flatten() {
                l.worn(16.0, &mut r);
            }
        }
    }

    // ------------------------------------------------------------- seeing to it

    /// What can be done for one of them on the spot, with whatever whoever does it has in their bag: something to stop a hole
    /// with, wire for what has torn, oil for what has run out. Says what was done; nothing, if there was nothing to do it with.
    /// (None of that is mending. What has worn or cracked is as it was: that is for a works.)
    pub fn stop_the_holes(&mut self, by: Id, id: Id) -> Vec<&'static str> {
        const STOPS: [u16; 6] = [RUBBER, WAX, GLUE, TALLOW, LEATHER, CLOTH];
        let mut did = vec![];
        let (Some(d), Some(w)) = (&self.p(id).droid, self.p(id).body.wires.clone()) else { return did };
        let open = Seat::ALL.into_iter().any(|s| d.limb(s).map_or(0, |l| l.holes) > w.plugs[s.i()]);
        let mut w = w;
        let bag = &mut self.p_mut(by).bag;
        let mut have = |v: &[u16]| v.iter().copied().find(|i| bag.count(*i) > 0).map(|i| bag.take(i, 1)).is_some();
        if w.smoulder > 0.05 {
            // (for that it only takes somebody who will put their hand in)
            w.smoulder = 0.0;
            did.push("put out what is burning in there");
        }
        if open && have(&STOPS) {
            w.plugs = w.holes;
            did.push("stop the holes");
        }
        if w.torn.iter().any(|t| *t > 0.02) && have(&[WIRE]) {
            w.torn = [0.0; 6];
            did.push("tie off the cables");
        }
        if w.drain > 0.0 && have(&[CELL]) {
            w.drain = 0.0;
            did.push("find it another cell");
        }
        if w.low > 0.05 && have(&[OIL, GUN_OIL]) {
            w.low = (w.low - 0.6).max(0.0);
            did.push("fill it up");
        }
        if did.contains(&"find it another cell") {
            if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                d.charge = d.charge.max(0.6);
            }
        }
        self.p_mut(id).body.wires = Some(w).filter(|w| !w.quiet());
        did
    }
    /// Has current hold of them at this moment? Whoever touches them now has it as well.
    pub fn live_wire(&self, id: Id) -> bool {
        self.p(id).body.wires.as_ref().is_some_and(|w| w.fit > 0.0)
    }
    /// Is there anything about it that somebody with an oil can could see to?
    pub fn wants_seeing_to(&self, id: Id) -> bool {
        let p = self.p(id);
        p.droid.as_ref().is_some_and(|d| d.flow(&p.body) > 0.0) || p.body.wires.as_ref().is_some_and(|w| w.low > 0.05 || w.drain > 0.0 || w.smoulder > 0.05)
    }
    /// Somebody gets down on their knees beside it. If they have anything on them that is any use they use it. If they have not,
    /// then somebody is there.
    pub(super) fn sits_with(&mut self, id: Id, by: Id) {
        let did = self.stop_the_holes(by, id);
        // (and what is lying beside it goes back where it was. It takes two hands, and nobody had to learn it)
        let whole = super::works::hands_of(self.p(by), None) > 1 && self.put_back(id, by);
        let (now, town) = (self.clock.t, self.p(id).town);
        self.deed(if did.is_empty() && !whole { Deed::Kind } else { Deed::Healed }, by, id, town, None, String::new());
        let p = self.p_mut(id);
        p.mood.fear *= 0.7;
        p.mood.sadness *= 0.8;
        let t = p.tie_mut(by, now);
        (t.like, t.trust, t.fear) = ((t.like + 0.12).min(1.0), (t.trust + 0.10).min(1.0), t.fear * 0.7);
        if let Some(w) = &mut p.body.wires {
            w.enough = (w.enough - 0.15).max(0.0);
        }
        if !did.is_empty() || whole {
            self.p_mut(by).practise(Skill::Metal, 0.5);
        }
    }
}

// ---------------------------------------------------------------------------------------- where it can be seen

/// What somebody in sight has on their mind of all this, for the moment.
#[derive(Clone, Debug, Default)]
pub struct Jolt {
    /// turning round to whoever did it, in their own time: who, and how many seconds more they will take over it
    pub turn: Option<(Id, f32)>,
    /// until when that sound will not take them by surprise again
    pub heard: f32,
    /// what they have already made up their mind about, and until when
    pub saw: Vec<(Id, f32)>,
    /// whom they mean to go to, as soon as there is no current in them, and until when they will wait for that
    pub help: Option<(Id, f32)>,
    /// how long until the next piece of a word gets out
    pub word: f32,
    /// which way round it is going
    pub spin: f32,
    /// how long the light has been out, seconds
    pub lost: f32,
    /// not to be asked again before then whether anybody wants standing in front of
    pub shield: f32,
    /// was it on, when anybody last looked?
    pub lit: Option<bool>,
    /// they have said that that is theirs, and will not say so again before then (`whose`)
    pub claim: f32,
}

/// What there is of it lying about, and hanging in the air.
#[derive(Clone, Debug, Default)]
pub struct Sparks {
    /// who has put out a hand to somebody who has current in them, and has not had time to think better of it
    pub holds: Vec<(Id, Id)>,
    /// where current has just been put through somebody, by whom, and when (stage seconds). It is a sound one knows again
    pub buzz: Vec<(Vec3, Id, f32)>,
    /// pieces that have not been told yet: which thing, and when they will have stopped
    pub quick: Vec<(u32, f32)>,
    /// who is on their way down, and when they get there
    pub falls: Vec<(Id, f32)>,
}
/// How long it takes something as tall as a person to be on the ground, once nobody is holding it up.
const DOWN: f32 = 0.75;

/// Do they come down when the light goes out? Some of them stand there, dark, just as they were.
fn falls(c: Class) -> bool {
    matches!(c, Class::Nandroid | Class::Fembot)
}

impl Stage {
    /// Dice of their own for whatever goes on inside whoever was made, this instant of it: nobody who was born is to stumble, or to
    /// think of something else, because somebody beside them runs on current.
    fn dice_in(&self, what: &str, id: Id) -> Rng {
        Rng::new(hash_str(self.soc.seed ^ (id as u64) << 32 ^ self.time.to_bits() as u64, what))
    }

    /// What it looks and sounds like when a blow arrives in something that is not flesh; and what comes out of the hole.
    pub(super) fn resounds(&mut self, who: Id, part: Part, how: How, b: &Blow, dir: Vec3, at: Vec3) {
        let Some(d) = &self.soc.p(who).droid else { return };
        let l = *d.limb(d.found(part)).unwrap_or(&d.head);
        let skin = Skin::of(l.class);
        let gives = b.broke && b.depth > 0.12 || b.depth > if skin == Skin::Porcelain { 0.35 } else { 0.50 };
        self.events.push(Event::Rent { who, part, at, dir, force: b.depth, how, skin, hue: l.model().paint.shell, gives, off: false });
        self.events.push(Event::Sound { name: heard(how, skin, gives), at, loud: (0.55 + 0.5 * b.depth).min(1.0) });
        if b.blinded {
            // one of the lamps in there was on
            let eye = self.shade(who).map_or(at, |s| s.eye);
            self.events.push(Event::Sound { name: "arm.iron.lamp", at: eye, loud: 0.8 });
        }
        if l.holes > 0 && (how.lead() || matches!(how, How::Point | How::Bow | How::Beam)) {
            self.events.push(Event::Leak { at, dir: -dir, amount: b.depth.clamp(0.15, 0.8), hue: l.runs() });
        }
        if how == How::Shock {
            self.sparks.buzz.push((at, who, self.time));
        }
    }

    /// Whatever has come away from somebody falls where they are, the way the blow was going. If that was the trunk, then it is
    /// the head that has come away.
    pub fn shed(&mut self, id: Id, by: Id, dir: Vec3, hard: f32) {
        let Some((pos, yaw, tall)) = self.get(id).map(|a| (a.pos, a.yaw, a.tall)) else { return };
        if self.soc.p(id).body.wires.as_ref().is_none_or(|w| w.off.is_empty()) {
            return;
        }
        self.soc.counts_its_losses(id, by);
        let v = self.soc.p_mut(id).body.wires.as_mut().map(|w| std::mem::take(&mut w.off)).unwrap_or_default();
        let mut r = self.dice_in("shed", id);
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let awake = self.soc.p(id).droid.as_ref().is_some_and(|d| d.on);
        let mut neck = false;
        for s in v {
            let limb = s.lump.limb;
            let (up, out, part) = match s.seat { Seat::ArmL => (0.70, -0.30, Part::UpArmL), Seat::ArmR => (0.70, 0.30, Part::UpArmR), Seat::LegL => (0.34, -0.12, Part::ThighL), Seat::LegR => (0.34, 0.12, Part::ThighR), _ => (0.45, 0.0, Part::Neck) };
            let at = pos + Vec3::Y * up * tall + right * out;
            // (an arm flies further than a leg, and a trunk hardly at all)
            let light = (9.0 / s.lump.mass().max(1.0)).sqrt().clamp(0.25, 1.6);
            let thrown = 0.7 + 2.4 * hard + if matches!(s.how, How::Blast | How::Force) { 4.5 } else { 0.0 };
            let vel = dir * thrown * light + right * out * 3.0 * light + Vec3::new(r.range(-0.6, 0.6), 0.8 + 1.8 * hard * light, r.range(-0.6, 0.6));
            self.drop_at(Stack::part(s.lump), at, if s.seat == Seat::Torso { dir * 0.4 } else { vel });
            if awake && s.seat != Seat::Torso {
                self.sparks.quick.push((self.next_thing, self.time + r.range(20.0, 55.0)));
            }
            self.events.push(Event::Rent { who: id, part, at, dir, force: 1.0, how: s.how, skin: Skin::of(limb.class), hue: limb.model().paint.shell, gives: true, off: true });
            self.events.push(Event::Sound { name: "arm.iron.limb", at, loud: 1.0 });
            self.events.push(Event::Leak { at, dir: dir + Vec3::Y * 0.3, amount: 0.9, hue: limb.runs() });
            neck |= s.seat == Seat::Torso;
        }
        self.noises.push(Noise { at: pos, loud: 7.0, by: id, dire: false, plea: Plea::None });
        self.refit(id);
        let free = self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == crate::droid::Berth::Free);
        if let Some(a) = self.get_mut(id).filter(|_| neck && free) {
            // it was up there a moment ago
            a.pos = pos + Vec3::Y * (tall - a.tall).max(0.0);
            a.vel = dir * (1.2 + 2.2 * hard) + Vec3::Y * 2.2;
            (a.anchored, a.daze, a.knee) = (false, 0.0, 0.0);
        }
    }

    /// Everybody who runs on a cell, one step further: whoever is `i`th on the stage.
    pub(super) fn ticks_over(&mut self, i: usize, dt: f32) {
        let Some(mut a) = self.live[i].take() else { return };
        let gone = self.goes_on_in(&mut a, dt);
        let id = a.id;
        self.live[i] = Some(a);
        let by = self.soc.p(id).body.wires.as_ref().map_or(0, |w| w.by);
        self.shed(id, by, Vec3::ZERO, 0.0);
        if gone {
            self.kill(id, 0, "what had caught in it");
        }
    }
    /// True if this was the end of it.
    fn goes_on_in(&mut self, a: &mut Live, dt: f32) -> bool {
        let id = a.id;
        let mut r = self.dice_in("iron", id);
        let told = |q: &Person| (q.droid.as_ref().is_some_and(|d| d.boot > 0.0), q.body.wires.as_ref().map_or(0.0, |w| w.fit));
        let (was_dark, was_fit) = told(self.soc.p(id));
        let gone = self.soc.p_mut(id).tick(dt, &mut r);
        let q = self.soc.p(id);
        a.look_key = q.look_key();
        let Some(d) = q.droid.as_ref().filter(|_| !gone) else { return gone };
        let (dark, fit) = told(q);
        let (class, on, boot, flow, from) = (d.class(), d.on, d.boot, d.flow(&q.body), d.runs_from(&q.body));
        let hue = d.limb(from).or(d.torso.as_ref()).unwrap_or(&d.head).runs();
        let by = q.body.wires.as_ref().map_or(0, |w| w.by);
        let mid = a.pos + Vec3::Y * a.tall * 0.55;
        if a.spark.lit.replace(on) == Some(true) && !on {
            // it has run down, or somebody has seen to that
            self.events.push(Event::Sound { name: "arm.iron.off", at: a.eye(), loud: 0.8 });
        }
        if flow > 0.0 && r.chance(dt * (0.4 + 6.0 * flow).min(5.0)) {
            let up = match from { Seat::Head => 0.80, Seat::Torso => 0.58, s if s.arm() => 0.66, _ => 0.34 };
            self.events.push(Event::Leak { at: a.pos + Vec3::Y * a.tall * up, dir: Vec3::NEG_Y, amount: (0.5 * flow).clamp(0.05, 0.6), hue });
        }
        let lying = matches!(a.react, React::Down { .. });
        // ---- the current has hold of it
        if fit > 0.0 {
            if r.chance(dt * 1.8) {
                self.events.push(Event::Sound { name: if r.chance(0.6) { "arm.iron.relay" } else { "arm.iron.servo" }, at: mid, loud: 0.7 });
            }
            a.spark.word -= dt;
            if a.spark.word <= 0.0 && a.say.is_none() && !dark {
                a.spark.word = r.range(1.5, 3.2);
                self.events.push(Event::Sound { name: "arm.iron.box", at: a.eye(), loud: 0.8 });
                let l = one(&HELD, class, &mut r).to_string();
                self.speak(a, 0, l, 0.75);
            }
            if r.chance(dt * 0.9) {
                self.bystanders(id, by, a.pos);
            }
        } else if was_fit > 0.0 {
            // it lets go; and everything it has been holding up comes down
            self.events.push(Event::Sound { name: "arm.iron.relay", at: mid, loud: 0.9 });
            (a.daze, a.spark.word) = (0.0, 0.0);
            if !dark && !lying && !a.put {
                a.react = self.answers(a, by);
            }
        }
        // ---- the light goes out, and comes on again
        if dark {
            a.spark.lost = if was_dark { a.spark.lost + dt } else { 0.0 };
            if !was_dark {
                self.events.push(Event::Sound { name: "arm.iron.off", at: a.eye(), loud: 0.7 });
            }
            a.chat = None;
            if fit <= 0.0 && !a.put && !lying {
                if falls(class) && matches!(a.go, Go::Walk | Go::Hop | Go::Drag) {
                    a.react = React::Down { t: 1.2 };
                } else {
                    (a.react, a.act, a.tgt) = (React::None, Act::None, None);
                    a.daze = a.daze.max(boot + 0.1);
                }
            }
        } else if was_dark && on {
            self.events.push(Event::Sound { name: "arm.iron.on", at: a.eye(), loud: 0.6 });
            if !lying {
                self.comes_round(a);
                if !a.put {
                    a.react = self.answers(a, by);
                }
            }
        } else if on && !lying && !a.put && !self.soc.p(id).body.conscious() {
            a.react = React::Down { t: 2.0 };
        }
        if !lying && matches!(a.react, React::Down { .. }) {
            self.goes_down(id);
        }
        false
    }
    /// Somebody who was put together is on their way to the ground.
    pub(super) fn goes_down(&mut self, id: Id) {
        if !self.sparks.falls.iter().any(|f| f.0 == id) {
            self.sparks.falls.push((id, self.time + DOWN));
        }
    }
    /// And there they are: all sixty parts of them, and nobody has put out a hand. What was fired in a kiln is the worse for it
    /// each time.
    fn has_come_down(&mut self, id: Id) {
        let Some((at, tall)) = self.get(id).map(|a| (a.pos, a.tall)) else { return };
        let mut r = self.dice_in("fall", id);
        let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() else { return };
        let has: Vec<Seat> = d.all().map(|q| q.0).collect();
        let s = *r.pick(&has);
        let kilos = d.mass();
        let l = d.limb_mut(s).expect("it was counted");
        let skin = Skin::of(l.class);
        let gives = l.worn(6.0 * r.range(0.4, 1.6) * skin.gives(How::Blunt) * (tall / 1.7).clamp(0.2, 2.0), &mut r) > 0;
        let (part, hue) = (match s { Seat::Head => Part::Head, Seat::Torso => Part::Chest, Seat::ArmL => Part::UpArmL, Seat::ArmR => Part::UpArmR, Seat::LegL => Part::ThighL, Seat::LegR => Part::ThighR }, l.model().paint.shell);
        self.events.push(Event::Sound { name: "arm.iron.fall", at: at + Vec3::Y * 0.1, loud: (0.55 + kilos / 260.0).min(1.0) });
        if gives || skin == Skin::Porcelain {
            self.events.push(Event::Rent { who: id, part, at: at + Vec3::Y * 0.15, dir: Vec3::NEG_Y, force: 0.3, how: How::Blunt, skin, hue, gives, off: false });
            self.events.push(Event::Sound { name: heard(How::Blunt, skin, gives), at: at + Vec3::Y * 0.15, loud: 0.6 });
        }
        self.noises.push(Noise { at, loud: 5.0 + kilos * 0.04, by: id, dire: false, plea: Plea::None });
    }
    /// Somebody is in again, and says so.
    fn comes_round(&mut self, a: &mut Live) {
        let Some(c) = self.soc.p(a.id).droid.as_ref().map(|d| d.class()) else { return };
        let secs = std::mem::take(&mut a.spark.lost).round().max(1.0) as u32;
        let mut r = a.rng.fork("again");
        let l = one(&BACK, c, &mut r).replace("{n}", &number(secs));
        let l = voice(&l, self.soc.p(a.id), &mut r);
        a.feel("fear", 0.3);
        a.feel("sadness", 0.3);
        self.speak(a, 0, l, 0.5);
    }
    /// The same, for whoever was on the ground and has got up (`up_again`): what they do now.
    pub(super) fn on_its_feet(&mut self, a: &mut Live) -> React {
        let by = self.soc.p(a.id).body.wires.as_ref().map_or(0, |w| w.by);
        if a.spark.lost > 0.0 {
            self.comes_round(a);
        }
        self.answers(a, by)
    }

    /// What somebody who was made does about having been struck: first the body by itself, then whoever is in it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn rattled(&mut self, a: &mut Live, by: Id, part: Part, arm: &Arm, b: &Blow, force: f32, dread: f32, was: bool, dir: Vec3, place: [f32; 2]) {
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let how = arm.how;
        if !a.put {
            self.dismount(a);
        }
        a.chat = None;
        let q = self.soc.p(a.id);
        let d = q.droid.as_ref().expect("somebody made it");
        let (class, kilos, tough, dark) = (d.class(), d.mass().max(3.0), d.class().tough(), !d.on || d.boot > 0.0);
        let seat = d.found(part);
        let fit = q.body.wires.as_ref().map_or(0.0, |w| w.fit);
        let n = a.reel.map_or(0, |r| r.n) + 1;
        a.reel = Some(Reel { part, how, force, t: 0.0, dir, n, at: place });
        // ---- what it is to them: a good deal to whoever was made finely, and to a crane it is news
        let thin = (1.3 / (0.5 + tough)).min(1.5);
        a.feel("pain", (force * thin * if matches!(how, How::Shock | How::Fire | How::Acid) { 1.5 } else { 1.0 }).min(1.0));
        a.feel("fear", ((0.30 + 0.6 * dread) * thin * (0.4 + 1.1 * t.neuro)).min(1.0));
        a.feel("surprise", (0.7 * thin).min(1.0));
        {
            let m = &mut self.soc.p_mut(a.id).mood;
            m.add("fear", (0.10 + 0.5 * dread) * thin.min(1.0));
            m.add("sadness", 0.06 + 0.2 * dread);
            m.fade_one("joy", 0.35);
        }
        if a.rng.chance(0.2 + 0.5 * t.aggro) {
            a.feel("anger", 0.25 + 0.4 * t.aggro);
        }
        let feel = match how { How::Shock => Feel::Current, How::Fire | How::Plasma | How::Beam | How::Acid | How::Cold => Feel::Heat, _ => Feel::Blow };
        a.felt.push(Felt { part, by, force: b.depth, t: 0.0, kind: feel });
        // ---- it takes them along with it, as far as they will go: somebody made of plate does not go far, and a head does
        let shove = match how { How::Force | How::Blast => 5.5, How::Heavy | How::Shot | How::Crush => 3.4, How::Shock => 0.4, How::Whip => 0.9, _ => 2.2 } * if arm.has(Trick::Knock) { 1.7 } else { 1.0 };
        let light = 75.0 / kilos;
        if a.lay.is_some() {
            // out of whatever it was put into, if that was hard enough (`berth`); and then nothing holds it where it was
            self.jarred(a, by, how, b.depth);
            a.anchored = self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.berth != crate::droid::Berth::Free);
        }
        if !a.anchored {
            a.vel += dir * (0.8 + shove * b.depth.min(1.0)) * light.clamp(0.08, 1.8);
        }
        a.halt();
        a.daze = a.daze.max(super::fight::stunned(how, part, b) * (1.3 - 0.5 * t.self_control) / tough.sqrt()).max(fit);
        let main = if a.wield.left { 0 } else { 1 };
        if a.wield.piece.is_some() && (b.numbed == Some(main) || fit > 0.8 || b.downed || b.killed || seat.hook() == Some(main) && a.rng.chance(0.15 + 0.6 * force / tough)) {
            let v = dir * 1.6 + Vec3::new(a.rng.range(-1.0, 1.0), 1.4, a.rng.range(-1.0, 1.0));
            self.drop_arm(a, v);
        }
        // and whoever has somebody in their hands has nobody in them now
        if self.in_hand(a.id).is_some() && (b.downed || b.killed || matches!(part.region(), 2 | 3) || a.rng.chance(0.3 + force)) {
            let v = dir * 1.4 + Vec3::new(a.rng.range(-0.8, 0.8), 0.8, a.rng.range(-0.8, 0.8));
            self.lets_fall(a.id, v);
        }
        let legs = matches!(a.go, Go::Walk | Go::Hop | Go::Trot);
        if fit <= 0.0 && a.go == Go::Walk && b.numbed.is_some_and(|l| l >= 2) {
            a.knee = a.knee.max(1.2 + 1.8 * force);
        }
        let swept = legs && (matches!(how, How::Heavy | How::Blast | How::Force | How::Crush | How::Shot) || arm.has(Trick::Knock)) && b.depth * light.min(1.6) > 0.55;
        a.react = if a.put {
            React::None
        } else if b.killed || swept || dark && fit <= 0.0 && falls(class) {
            React::Down { t: if b.killed || dark { 3.0 } else { 1.4 + b.depth * 2.0 } }
        } else if dark || fit > 0.0 {
            // (there will be time for that when it has let go)
            a.act = Act::None;
            React::None
        } else {
            self.answers(a, by)
        };
        if was && !b.killed && a.say.as_ref().is_none_or(|l| l.t > 0.6) {
            let l = cried(class, how, seat, &mut a.rng);
            let l = if how == How::Shock { l } else { voice(&l, self.soc.p(a.id), &mut a.rng) };
            self.speak(a, by, l, 1.0);
            a.spark.word = 0.9;
        }
        if matches!(a.react, React::Down { .. }) {
            self.goes_down(a.id);
        }
        a.look_key = self.soc.p(a.id).look_key();
    }

    /// Somebody did that. What one of them does about it is what it is like, and what it is allowed.
    fn answers(&mut self, a: &mut Live, by: Id) -> React {
        let now = self.soc.clock.t;
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let q = self.soc.p(a.id);
        let Some(d) = &q.droid else { return React::None };
        let deep = q.lore.dread.iter().filter(|d| by != 0 && d.by == by).map(|d| d.now(now)).fold(0.0, f32::max);
        let (tough, health, enough) = (d.class().tough(), d.health(), q.body.wires.as_ref().map_or(0.0, |w| w.enough));
        let able = d.able().hands > 0 || matches!(a.go, Go::Walk | Go::Hop | Go::Roll);
        let armed = q.bag.slots.iter().flatten().any(|s| s.piece.is_some_and(|p| !p.class.is_tool()));
        if a.go == Go::Not || by == 0 {
            return if deep + t.neuro > 0.9 && a.go != Go::Not { React::Cower { t: 3.0 } } else { React::Startle { t: 0.6 } };
        }
        let Some(s) = self.shade(by).copied().filter(|s| !s.down && (s.pos - a.pos).length() < 22.0) else {
            a.feel("sadness", 0.3 + 0.3 * deep);
            return if a.rng.chance(0.2 + 0.6 * deep) { React::Cower { t: 3.0 + 4.0 * deep } } else { React::Startle { t: 0.7 } };
        };
        // (how afraid somebody is of a thing is one matter, and what that does to them is another)
        let shy = deep * (0.35 + 0.9 * t.neuro);
        let hot = 0.50 * t.aggro - 0.35 * t.neuro + 0.20 * q.muscle.min(1.5) + 0.35 * enough.min(1.5) + if armed { 0.4 } else { 0.0 } - 0.9 * shy - 0.4 * (1.0 - health);
        let nerve = 0.50 * (1.0 - t.neuro) + 0.30 * t.aggro + 0.15 * tough.min(3.0) + 0.25 * (health - 0.5) - shy;
        a.focus = Focus { at: s.eye, who: by, pull: 1.6, until: self.time + 2.5 };
        if able && hot > 0.12 && self.soc.may_strike(a.id, by) {
            a.feel("anger", 0.7);
            return React::Fight { foe: by, t: 0.01 };
        }
        if nerve > 0.60 {
            a.spark.turn = Some((by, 1.3 + 0.8 * tough.min(3.0)));
            return React::None;
        }
        if (s.pos - a.pos).length() < 4.0 && a.rng.chance(0.20 + 0.5 * t.agree) {
            return if a.rng.chance(0.6) && d_hands(self.soc.p(a.id)) { React::Yield { to: by, t: 4.0 + 3.0 * deep } } else { React::Cower { t: 3.5 + 3.0 * deep } };
        }
        React::Flee { from: s.pos, t: 7.0 + 12.0 * deep }
    }

    /// For as long as something has hold of one of them nothing else does. Where their feet take them meanwhile: nowhere.
    pub(super) fn iron_moment(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        let q = self.soc.p(a.id);
        let d = q.droid.as_ref()?;
        let (fit, grip) = q.body.wires.as_ref().map_or((0.0, 0.0), |w| (w.fit, w.grip));
        let (class, dark) = (d.class(), !d.on || d.boot > 0.0);
        if fit > 0.0 {
            a.daze = a.daze.max(fit);
            (a.act, a.tgt) = (Act::None, None);
            if !matches!(a.react, React::Down { .. }) {
                a.react = React::None;
                if class == Class::Misc || a.go == Go::Roll {
                    // whatever it has that goes round goes round, all of it at once, and it with them
                    if a.spark.spin == 0.0 {
                        a.spark.spin = if a.rng.chance(0.5) { 1.0 } else { -1.0 };
                    }
                    if !a.anchored {
                        a.yaw = wrap(a.yaw + a.spark.spin * (2.0 + 6.0 * grip) * dt);
                    }
                }
                return Some(Vec3::ZERO);
            }
            return None;
        }
        a.spark.spin = 0.0;
        if dark {
            return None;
        }
        // ---- turning round. There is no hurry
        let (who, t) = a.spark.turn?;
        // (whoever runs round and round them has got away with it)
        let s = self.shade(who).copied().filter(|s| (s.pos - a.pos).length() < 26.0 && a.react.is_none() && !a.put && t > -8.0);
        let Some(s) = s else {
            a.spark.turn = None;
            return None;
        };
        (a.daze, a.act, a.tgt) = (0.0, Act::None, None);
        let there = self.turn(a, yaw_of(s.pos - a.pos), dt * 0.17);
        a.focus = Focus { at: s.eye, who, pull: 2.0, until: self.time + 0.4 };
        a.spark.turn = Some((who, t - dt));
        if t <= 0.0 && there {
            a.spark.turn = None;
            self.has_turned(a, &s);
        }
        Some(Vec3::ZERO)
    }
    /// And there it stands, and looks at them.
    fn has_turned(&mut self, a: &mut Live, s: &Shade) {
        if self.takes_it_away(a, s) {
            return;
        }
        let q = self.soc.p(a.id);
        let Some(d) = &q.droid else { return };
        let (class, enough) = (d.class(), q.body.wires.as_ref().map_or(0.0, |w| w.enough));
        let l = one(&TURNED, class, &mut a.rng).to_string();
        let l = voice(&l, self.soc.p(a.id), &mut a.rng);
        self.speak(a, s.id, l, 0.6);
        a.feel("anger", 0.2 + 0.3 * enough.min(1.0));
        a.react = React::Gawk { at: s.pos, who: s.id, t: 2.4 };
        if enough > 0.45 && (s.pos - a.pos).length() > 1.6 {
            // it only wants to be nearer. That is allowed
            a.plan.push_front(Step::Near { who: s.id, gap: 1.1, pace: Pace::Stroll });
            a.t = 0.0;
        }
    }

    /// It may not raise a hand to anybody; but nobody has written anything into it about what is in theirs. Whoever is strong enough,
    /// and near enough, closes a hand round it, and there is no getting it back that way.
    fn takes_it_away(&mut self, a: &mut Live, s: &Shade) -> bool {
        if s.arm.is_none() || a.put || (s.pos - a.pos).length() > 1.8 {
            return false;
        }
        let aggro = self.soc.p_mut(a.id).pheno().temper.aggro;
        let q = self.soc.p(a.id);
        let Some(d) = &q.droid else { return false };
        let (able, class, enough) = (d.able(), d.class(), q.body.wires.as_ref().map_or(0.0, |w| w.enough));
        let theirs = 0.6 + 0.5 * self.soc.p(s.id).muscle.max(0.0);
        if able.hands == 0 || able.lift < 1.6 * theirs || !a.rng.chance((0.15 + 0.5 * aggro + 0.4 * enough).min(0.95)) {
            return false;
        }
        let vel = (s.pos - a.pos).normalize_or(dir_of(a.yaw)).cross(Vec3::Y) * 2.2 + Vec3::Y * 1.6;
        let got = if s.id == PLAYER {
            let k = self.you.slot;
            let was = self.soc.p_mut(PLAYER).bag.slots.get_mut(k).filter(|q| q.as_ref().is_some_and(|q| q.arms().is_some())).and_then(|q| q.take());
            let got = was.is_some();
            if let Some(mut q) = was {
                q.owner = if q.owner == 0 { PLAYER } else { q.owner };
                self.drop_at(q, s.pos + Vec3::Y * 1.05, vel);
                self.events.push(Event::Sound { name: "arm.drop", at: s.pos, loud: 0.8 });
                let line = format!("{} takes it out of your hand.", self.called(a.id).0);
                self.toast(super::tidings::Tone::Warn, line);
            }
            got
        } else {
            let Some(i) = self.at.get(&s.id).copied() else { return false };
            let Some(mut b) = self.live[i].take() else { return false };
            let got = self.drop_arm(&mut b, vel);
            if got {
                b.feel("surprise", 0.7);
                b.feel("fear", 0.35);
            }
            self.live[i] = Some(b);
            got
        };
        if got {
            let l = one(&TAKEN, class, &mut a.rng).to_string();
            let l = voice(&l, self.soc.p(a.id), &mut a.rng);
            self.speak(a, s.id, l, 0.6);
            a.plan.push_front(Step::Do { act: Act::Open, secs: 0.8, at: Some(s.eye - Vec3::Y * 0.5) });
            a.t = 0.0;
        }
        got
    }

    // ------------------------------------------------------------- before it, and between

    /// What goes through somebody's head who has nothing to do with it yet: that sound; whoever they mean to go to; and whether
    /// there is anybody who wants standing in front of.
    pub(super) fn minds_iron(&mut self, a: &mut Live) {
        if let Some((who, till)) = a.spark.help {
            let q = self.soc.p(who);
            let held = q.body.wires.as_ref().is_some_and(|w| w.fit > 0.0);
            if self.time > till || !q.alive() {
                a.spark.help = None;
            } else if held && a.react.is_none() && a.bound == Bound::Free && !a.put && a.go == Go::Walk && a.hands > 0 {
                self.cannot_watch(a, who);
            } else if !held && a.react.is_none() && a.bound == Bound::Free && !a.put {
                a.spark.help = None;
                a.react = React::Help { who, t: 0.0 };
            }
        }
        if !self.soc.p(a.id).made() {
            return;
        }
        if !self.sparks.buzz.is_empty() {
            self.hears_that(a);
        }
        let turn = ((self.time * 20.0) as u32).wrapping_add(a.id);
        if turn % 8 == 0 {
            self.steps_between(a);
        }
        if turn % 24 == 5 {
            self.misses_it(a);
        }
        if turn % 32 == 11 && !self.soc.custody.is_empty() {
            // (the watch has one of them, and it may be this one)
            self.in_the_cell(a);
        }
    }
    /// It has hold of somebody they are fond of, and it goes on and on. Most people stand there with their hands out and do not touch
    /// them, and they are right. There are those who cannot do that.
    fn cannot_watch(&mut self, a: &mut Live, who: Id) {
        if ((self.time * 20.0) as u32).wrapping_add(a.id) % 10 != 0 || a.plan.iter().any(|s| matches!(s, Step::Near { who: w, .. } if *w == who)) {
            return;
        }
        let Some(s) = self.shade(who).copied() else { return };
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let like = self.soc.p(a.id).tie(who).map_or(0.0, |t| t.like.max(t.love));
        if like + 0.45 * t.empathy + 0.25 * t.bond - 0.35 * t.neuro - 0.30 * t.self_control < 0.52 {
            return;
        }
        a.feel("fear", 0.4);
        if (s.pos - a.pos).length() < 1.5 {
            self.sparks.holds.push((a.id, who));
        } else {
            a.plan.push_front(Step::Near { who, gap: 0.9, pace: Pace::Run });
            a.t = 0.0;
        }
    }
    /// That sound. Whoever has had it done to them hears it through two walls, and for a moment there is nothing else.
    fn hears_that(&mut self, a: &mut Live) {
        let now = self.soc.clock.t;
        let k = self.soc.p(a.id).knows_that_sound(now);
        if k < 0.12 || self.time < a.spark.heard || a.react.urgent() {
            return;
        }
        let near = self.sparks.buzz.iter().filter(|b| b.1 != a.id && self.time - b.2 < 0.12).map(|b| ((b.0 - a.pos).length(), b.0)).filter(|b| b.0 < 5.0 + 18.0 * k).min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((far, at)) = near else { return };
        a.spark.heard = self.time + 9.0;
        a.feel("fear", 0.35 + 0.65 * k);
        a.focus = Focus { at, who: 0, pull: 1.7, until: self.time + 1.6 };
        a.daze = a.daze.max(0.4 + 0.9 * k);
        {
            let p = self.soc.p_mut(a.id);
            p.mood.add("fear", 0.15 * k);
            let w = p.body.wires.get_or_insert_default();
            w.garble = w.garble.max(0.45 * k);
        }
        let Some(c) = self.soc.p(a.id).droid.as_ref().map(|d| d.class()) else { return };
        if a.say.is_none() && a.rng.chance(0.4 + 0.5 * k) {
            let l = one(&THAT_SOUND, c, &mut a.rng).to_string();
            let l = voice(&l, self.soc.p(a.id), &mut a.rng);
            self.speak(a, 0, l, 0.35);
        }
        if a.put || a.bound != Bound::Free || a.anchored {
            return;
        }
        a.chat = None;
        a.react = if far < 9.0 && a.rng.chance(k) { React::Flee { from: at, t: 5.0 + 5.0 * k } } else if a.rng.chance(0.7 * k) { React::Cower { t: 2.5 + 3.0 * k } } else { React::Startle { t: 0.8 } };
    }
    /// Somebody near here is being set upon. There are those who cannot see that and stand where they are standing. It is not
    /// courage: they are as frightened as anybody.
    fn steps_between(&mut self, a: &mut Live) {
        let idle = matches!(a.react, React::None | React::Gawk { .. } | React::Follow { .. } | React::Startle { .. });
        if !idle || a.put || self.time < a.spark.shield || a.bound != Bound::Free || a.ride.is_some() || a.daze > 0.0 || a.go == Go::Not {
            return;
        }
        a.spark.shield = self.time + 0.4;
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let q = self.soc.p(a.id);
        let Some(d) = &q.droid else { return };
        let heart = 0.50 * t.bond + 0.35 * t.empathy + 0.10 * t.consc + [-0.05, 0.0, 0.18, 0.0, -0.05][d.class() as usize] - 0.62;
        let mut best: Option<(f32, Id, Id)> = None;
        for v in self.near(a.pos, 9.0).filter(|v| v.id != a.id && !v.down && matches!(v.kind, Being::Person | Being::You)) {
            // who has it in for them? Whoever is going for them, or has just struck them, or is pointing something at them
            let by = self.near(v.pos, 14.0).find(|s| s.foe == v.id && s.id != v.id).map(|s| s.id).or_else(|| {
                let l = self.get(v.id)?;
                l.felt.iter().rev().find(|f| f.t < 1.6 && f.by != 0 && matches!(f.kind, Feel::Blow | Feel::Current | Feel::Heat)).map(|f| f.by).or((l.under.1 > 0.5).then_some(l.under.0).filter(|i| *i != 0))
            });
            let Some(by) = by.filter(|b| *b != a.id && *b != v.id) else { continue };
            if self.get(v.id).is_some_and(|l| matches!(l.react, React::Shield { .. })) {
                continue;
            }
            let them = self.soc.p(v.id);
            let like = |i: Id| q.tie(i).map_or(0.0, |t| t.like);
            let care = 0.55 * like(v.id) + if d.owner != 0 && d.owner == v.id { 0.35 } else { 0.0 } + if !them.adult(&self.soc.clock) { 0.45 } else { 0.0 } + if them.made() { 0.12 } else { 0.0 } - 0.35 * like(by).max(0.0) - if d.owner != 0 && d.owner == by { 0.30 } else { 0.0 };
            let k = heart + care - 0.02 * (v.pos - a.pos).length();
            if k > 0.10 && best.is_none_or(|b| k > b.0) {
                best = Some((k, v.id, by));
            }
        }
        let Some((_, who, from)) = best else { return };
        let c = d.class();
        a.feel("fear", 0.5);
        a.chat = None;
        a.react = React::Shield { who, from, t: 0.0 };
        if a.say.is_none() {
            let l = one(&BETWEEN, c, &mut a.rng).to_string();
            let l = voice(&l, self.soc.p(a.id), &mut a.rng);
            self.speak(a, from, l, 0.95);
        }
    }
    /// In front of `who`, with both hands up, for as long as `from` is there.
    pub(super) fn stands_between(&mut self, a: &mut Live, who: Id, from: Id, t: f32, dt: f32) -> Vec3 {
        let (Some(v), Some(s)) = (self.shade(who).copied(), self.shade(from).copied()) else {
            (a.react, a.act) = (React::None, Act::None);
            return Vec3::ZERO;
        };
        let line = Vec3::new(s.pos.x - v.pos.x, 0.0, s.pos.z - v.pos.z);
        let still = s.foe == who || s.foe == a.id || s.arm.is_some_and(|g| g.what.raised()) || a.reel.is_some_and(|r| r.t < 4.0);
        if line.length() > 13.0 || s.down || t > 30.0 || t > 6.0 && !still {
            (a.react, a.act) = (React::None, Act::None);
            return Vec3::ZERO;
        }
        a.react = React::Shield { who, from, t: t + dt };
        a.focus = Focus { at: s.eye, who: from, pull: 2.0, until: self.time + 0.3 };
        // (near enough to be in the way, and not so near as to be in theirs)
        let at = v.pos + line.normalize_or(dir_of(v.yaw)) * 0.85f32.min(line.length() * 0.5);
        let off = Vec3::new(at.x - a.pos.x, 0.0, at.z - a.pos.z).length();
        if off > 0.42 {
            a.act = Act::None;
            return match self.go(a, at, 0.3, Pace::Run, dt) {
                Reach::Going(v) => v,
                Reach::There => Vec3::ZERO,
                Reach::Cannot => {
                    a.react = React::None;
                    Vec3::ZERO
                }
            };
        }
        a.halt();
        self.face(a, yaw_of(s.pos - a.pos), dt * 1.4);
        a.stance = if a.go == Go::Walk { Stance::Stand } else { a.stance };
        a.act = Act::BackOff;
        Vec3::ZERO
    }
    /// Who has put themselves in front of somebody, and is nearer to whoever is coming than they are?
    pub(super) fn shielded(&self, who: Id, by: Vec3) -> Option<Shade> {
        let v = self.shade(who)?;
        let far = (v.pos - by).length();
        self.near(v.pos, 1.8).filter(|s| self.get(s.id).is_some_and(|l| matches!(l.react, React::Shield { who: w, .. } if w == who))).find(|s| (s.pos - by).length() < far).copied()
    }
    /// There is the one who did it. And there is a point beyond which nothing holds.
    pub(super) fn has_had_enough(&mut self, a: &mut Live, s: &Shade) -> bool {
        let q = self.soc.p(a.id);
        let Some(d) = q.droid.as_ref().filter(|_| !s.down && !a.put && !a.react.urgent() && a.bound == Bound::Free) else { return false };
        if !q.body.wires.as_ref().is_some_and(|w| w.by == s.id && w.enough > 1.0) || !self.soc.may_strike(a.id, s.id) || (s.pos - a.pos).length() > 12.0 {
            return false;
        }
        let l = one(&ENOUGH, d.class(), &mut a.rng).to_string();
        a.feel("anger", 1.0);
        a.chat = None;
        self.speak(a, s.id, l, 0.8);
        a.react = React::Fight { foe: s.id, t: 0.0 };
        true
    }

    // ------------------------------------------------------------- the street

    /// One of them is being hurt in front of people. Each makes up their own mind about it, once.
    pub(super) fn bystanders(&mut self, who: Id, by: Id, at: Vec3) {
        let now = self.time;
        for i in 0..self.live.len() {
            let Some(a) = &self.live[i] else { continue };
            let sees = |id: Id| a.seen.iter().any(|q| q.id == id && q.sure > 0.35 && q.t < 2.0);
            let free = a.id != who && a.id != by && !a.posed && !a.react.urgent() && !matches!(a.react, React::Help { .. }) && a.ride.is_none() && a.bound == Bound::Free && !matches!(a.plan.front(), Some(Step::Stay(Stay::Bed)));
            // (a head on a shelf has nowhere else to look)
            let faces = a.put && (a.pos - at).length() < 12.0 && dir_of(a.yaw).dot((at - a.pos).normalize_or_zero()) > 0.1;
            if !free || (a.pos - at).length() > 18.0 || !(sees(who) || sees(by) || faces) || a.spark.saw.iter().any(|s| s.0 == who && s.1 > now) {
                continue;
            }
            let q = self.soc.p(a.id);
            if !q.alive() || !q.body.conscious() {
                continue;
            }
            let Some(mut a) = self.live[i].take() else { continue };
            a.spark.saw.retain(|s| s.1 > now);
            a.spark.saw.push((who, now + 28.0));
            self.looks_on(&mut a, who, by, at);
            self.live[i] = Some(a);
        }
    }
    /// One of them lies there. That is not what it would be if it were anybody else: people make up their minds about it in the
    /// same way. True if that is who it is.
    pub(super) fn over_iron(&mut self, a: &mut Live, s: &Shade) -> bool {
        if a.spark.turn.is_some_and(|t| t.0 == s.id) {
            // (it is turning round to look at them. Whatever else there is to be thought about them can wait until it has)
            return true;
        }
        if !s.down || !matches!(s.kind, Being::Person | Being::You) || !self.soc.p(s.id).made() {
            return false;
        }
        let now = self.time;
        if !a.spark.saw.iter().any(|q| q.0 == s.id && q.1 > now) {
            a.spark.saw.retain(|q| q.1 > now);
            a.spark.saw.push((s.id, now + 28.0));
            let by = self.soc.p(s.id).body.wires.as_ref().map_or(0, |w| w.by);
            self.looks_on(a, s.id, by, s.pos);
        }
        true
    }
    fn looks_on(&mut self, a: &mut Live, who: Id, by: Id, at: Vec3) {
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let (q, v) = (self.soc.p(a.id), self.soc.p(who));
        let Some(them) = v.droid.as_ref() else { return };
        let grown = q.adult(&self.soc.clock);
        let like = |i: Id| q.tie(i).map_or(0.0, |t| t.like);
        let (care, kin) = (like(who), like(by));
        let (law, made) = (q.role.law(), q.droid.as_ref().map(|d| d.class()));
        let (owner, brawn) = (self.soc.holder(who), q.muscle);
        // (somebody has found the switch, and that is all that has been done to it)
        let out = !them.on && them.charge > 0.0 && !them.head.broken();
        let says = |v: &'static [&'static str], k: usize| if out { super::whose::PUT_OUT[k] } else { v };
        let near = (at - a.pos).length();
        let eyes = at + Vec3::Y * 1.1;
        let till = self.time + 5.0;
        a.focus = Focus { at: eyes, who, pull: 1.4, until: self.time + 2.0 };
        if let Some(r) = self.soc.relish(a.id) {
            // (whoever does that for a living, in a scrap works, looks at it as one looks at somebody else's work: `mill::crew`)
            a.feel("joy", 0.2 * r);
            return;
        }
        if let Some(c) = made {
            // ---- one of their own. They do not look away
            a.feel("fear", 0.15 + 0.5 * t.neuro);
            a.feel("sadness", 0.2 + 0.4 * t.empathy);
            a.feel("anger", 0.35 * t.aggro);
            if a.say.is_none() && a.rng.chance(0.45) {
                let l = one(&SEEN, c, &mut a.rng).to_string();
                let l = voice(&l, self.soc.p(a.id), &mut a.rng);
                self.speak(a, 0, l, 0.5);
            }
            if t.empathy + 0.5 * care + 0.3 * t.bond > 0.75 {
                a.spark.help = Some((who, self.time + 45.0));
            }
            if !a.put {
                a.chat = None;
                a.react = React::Gawk { at, who, t: 7.0 + 6.0 * a.rng.f32() };
            }
            return;
        }
        if !grown {
            // (nobody small laughs at it)
            a.feel("fear", 0.45);
            a.feel("sadness", 0.45);
            if a.say.is_none() && a.rng.chance(0.4) {
                let l = a.rng.pick(says(SMALL, 3)).to_string();
                self.speak(a, 0, l, 0.6);
            }
            a.react = if near < 6.0 { React::Flee { from: at, t: 5.0 } } else { React::Gawk { at, who, t: 3.0 } };
            return;
        }
        if law && owner != by {
            // whose is it?
            let l = a.rng.pick(ASKS).to_string();
            if a.say.is_none() {
                self.speak(a, by, l, 0.7);
            }
            a.focus = Focus { at: eyes, who: by, pull: 1.4, until: till };
            if !a.anchored {
                a.react = React::Gawk { at, who: by, t: 3.5 };
            }
            return;
        }
        if owner == a.id && by != a.id && by != 0 {
            // ---- it is theirs. What that is to them is between the two of them
            let fond = care > 0.25;
            a.feel("anger", 0.45 + 0.4 * t.aggro);
            a.feel(if fond { "fear" } else { "surprise" }, 0.4);
            if a.say.is_none() {
                let (name, [he, him, ..]) = (v.given.clone(), v.spoken_of());
                let l = a.rng.pick(if fond { says(MINE, 4) } else { says(PAID, 5) }).replace("{name}", &name).replace("{him}", him).replace("{he}", he);
                self.speak(a, by, l, 1.0);
            }
            if fond {
                a.spark.help = Some((who, self.time + 60.0));
            }
            a.focus = Focus { at: eyes, who: by, pull: 1.8, until: till };
            if a.anchored || !a.react.is_none() && !matches!(a.react, React::Gawk { .. } | React::Startle { .. }) {
                return;
            }
            // (between somebody and what is theirs, or on them; or as far off as they can shout from)
            let hot = 0.55 * t.aggro + 0.20 * brawn.min(1.5) - 0.45 * t.neuro + if fond { 0.30 } else { 0.05 };
            a.chat = None;
            if hot > 0.42 && self.soc.may_strike(a.id, by) {
                a.react = React::Fight { foe: by, t: 0.01 };
            } else if hot > 0.18 {
                a.plan.push_front(Step::Near { who: by, gap: 1.4, pace: Pace::Run });
                a.t = 0.0;
            } else {
                a.react = React::Gawk { at, who: by, t: 4.0 };
            }
            return;
        }
        // ---- how much of a person that is to them; and what sort of person they are
        let (warm, uneasy) = super::clockwork::regard(&self.soc, a.id, Some(who));
        let soft = 0.80 * warm + 0.15 * care - 0.3 * kin.max(0.0);
        let hard = 0.62 * (t.aggro - 0.45) - 0.68 * warm - 0.10 * care;
        let w = [(0.10 + 2.4 * soft).max(0.0), (0.05 + 2.2 * hard).max(0.0), 0.33 + 0.5 * t.neuro + 0.35 * uneasy, 0.30 + 0.3 * t.novelty];
        match a.rng.weighted(&w) {
            0 => {
                a.feel("anger", 0.35);
                a.feel("sadness", 0.3);
                if a.say.is_none() {
                    let l = a.rng.pick(says(SHOUTS, 0)).to_string();
                    self.speak(a, by, l, 0.95);
                }
                a.spark.help = Some((who, self.time + 45.0));
                if !a.anchored {
                    a.react = React::Gawk { at, who: by, t: 2.5 };
                }
            }
            1 => {
                a.feel("joy", 0.35);
                if a.say.is_none() && a.rng.chance(0.6) {
                    let l = a.rng.pick(says(LAUGHS, 1)).to_string();
                    self.speak(a, 0, l, 0.8);
                }
                if a.stance == Stance::Stand && !a.anchored {
                    a.plan.push_front(Step::Do { act: Act::Laugh, secs: 1.6 + a.rng.f32() * 1.6, at: None });
                    a.t = 0.0;
                }
            }
            2 => {
                // somewhere else. Anywhere
                let away = a.pos - Vec3::new(at.x, a.pos.y, at.z);
                a.feel("shame", 0.25);
                a.focus = Focus { at: a.eye() + away.normalize_or(dir_of(a.yaw)) * 6.0 - Vec3::Y * 1.0, who: 0, pull: 1.8, until: till };
                if a.say.is_none() && a.rng.chance(0.3) {
                    let l = a.rng.pick(says(AVERTS, 2)).to_string();
                    self.speak(a, 0, l, 0.3);
                }
                if a.stance == Stance::Stand && !a.anchored && a.react.is_none() && a.vel.length() < 0.3 {
                    let y = yaw_of(away);
                    self.turn(a, y, 0.1);
                    a.plan.push_front(Step::Face(a.pos + away.normalize_or(dir_of(a.yaw)) * 3.0));
                    a.t = 0.0;
                }
            }
            _ => if !a.anchored && a.react.is_none() { a.react = React::Gawk { at, who, t: 3.0 + 2.0 * a.rng.f32() } },
        }
    }

    // ------------------------------------------------------------- what lies in the road

    /// Whatever has come off somebody who was awake does not know it for a while. It opens and shuts, and now and then it moves a
    /// little way off.
    pub(super) fn twitch(&mut self, dt: f32) {
        let now = self.time;
        self.sparks.buzz.retain(|b| now - b.2 < 0.15);
        // (a thing like that is heard whether it has touched anybody or not)
        let spits: Vec<Vec3> = self.events.iter().filter_map(|e| match e { Event::Sound { name: "arm.spit" | "arm.touch", at, .. } => Some(*at), _ => None }).collect();
        self.sparks.buzz.extend(spits.into_iter().map(|at| (at, 0, now)));
        for (by, id) in std::mem::take(&mut self.sparks.holds) {
            if self.soc.live_wire(id) && self.shade(by).zip(self.shade(id)).is_some_and(|(a, b)| (a.pos - b.pos).length() < 2.0) {
                self.takes_hold(by, id);
            }
        }
        while let Some(i) = self.sparks.falls.iter().position(|f| f.1 <= now) {
            let (id, _) = self.sparks.falls.swap_remove(i);
            self.has_come_down(id);
        }
        if self.sparks.quick.is_empty() {
            return;
        }
        let mut r = self.dice_in("twitch", 0);
        let mut heard = vec![];
        let things = &mut self.things;
        self.sparks.quick.retain(|(id, till)| {
            let left = till - now;
            let Some(t) = things.iter_mut().find(|t| t.id == *id).filter(|_| left > 0.0) else { return false };
            if t.rest && r.chance(dt * (0.20 + 0.05 * left).min(2.0)) {
                t.yaw += r.range(-0.14, 0.14);
                if r.chance(0.3) {
                    t.vel = Vec3::new(r.range(-0.45, 0.45), r.range(0.4, 1.0), r.range(-0.45, 0.45));
                    t.rest = false;
                }
                heard.push(t.pos);
            }
            true
        });
        for at in heard {
            if r.chance(0.55) {
                self.events.push(Event::Sound { name: "arm.iron.servo", at, loud: 0.35 });
            }
            if r.chance(0.3) {
                self.events.push(Event::Spark { at });
            }
        }
    }
    // ------------------------------------------------------------- and whose it is

    /// Which piece in the road is somebody's own: what it was made with, or has had on for so long that it was its own. Nearest first.
    fn own_in_the_road(&self, id: Id, at: Vec3, far: f32) -> Option<(u32, Vec3)> {
        let d = self.soc.p(id).droid.as_ref()?;
        let was = |l: &Limb| l.soul == 0 && (l.first == id || d.past.iter().any(|p| matches!(p.what, Change::Lost | Change::Shot) && p.limb.is_some_and(|x| x.seed == l.seed && x.same_make(l) && x.seat == l.seat)));
        self.things.iter().filter(|t| t.rest).filter_map(|t| { let l = t.stack.lump.as_deref()?; let d = (t.pos - at).length(); (d < far && l.limb.seat != Seat::Torso && was(&l.limb)).then_some((d, t.id, t.pos)) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2))
    }
    /// It is short of something, and there it lies. When there is nobody about any more who might do it again it goes and gets it.
    fn misses_it(&mut self, a: &mut Live) {
        let q = self.soc.p(a.id);
        let Some(d) = q.droid.as_ref().filter(|d| d.lacks().next().is_some()) else { return };
        let free = a.react.is_none() && a.chat.is_none() && !a.put && !a.posed && !a.busy_with_you && a.bound == Bound::Free && a.ride.is_none() && a.daze <= 0.0 && a.go != Go::Not && a.hands > 0 && a.heat.fear < 0.6;
        if !free || self.things.is_empty() || a.plan.iter().any(|s| matches!(s, Step::Regain { .. } | Step::Refit { .. }) || s.firm()) {
            return;
        }
        // (not under the eyes of whoever did it, with whatever it was still in their hand)
        let by = q.body.wires.as_ref().map_or(0, |w| w.by);
        if self.shade(by).is_some_and(|s| !s.down && s.drawn && (s.pos - a.pos).length() < 9.0) {
            return;
        }
        // (it may have it with it already, and not have come to it)
        let packed = q.bag.slots.iter().flatten().filter_map(|s| s.lump.as_deref()).find(|l| l.limb.soul == 0 && l.limb.first == a.id && l.limb.seat != Seat::Torso && d.place_for(l).is_ok()).map(|l| l.limb.seat.leg());
        let step = match (packed, self.own_in_the_road(a.id, a.pos, 16.0)) {
            (Some(leg), _) => Step::Refit { leg },
            (None, Some((thing, _))) => Step::Regain { thing },
            (None, None) => return,
        };
        self.dismount(a);
        a.halt();
        a.plan.push_front(step);
        (a.t, a.sub) = (0.0, 0.0);
    }
    /// It goes there, bends down, and has it in its hand; and if it will go on, then on it goes.
    pub(super) fn regains(&mut self, a: &mut Live, thing: u32, dt: f32) -> (Vec3, bool) {
        let Some(k) = self.things.iter().position(|t| t.id == thing && t.stack.lump.is_some()) else {
            // somebody has been quicker
            (a.act, a.tgt) = (Act::None, None);
            a.feel("sadness", 0.4);
            return (Vec3::ZERO, true);
        };
        let at = self.things[k].pos;
        a.focus = Focus { at, who: 0, pull: 1.8, until: self.time + 0.4 };
        if Vec3::new(at.x - a.pos.x, 0.0, at.z - a.pos.z).length() > 0.95 || (at.y - a.pos.y).abs() > 1.4 {
            a.sub = 0.0;
            if a.t > 40.0 {
                return (Vec3::ZERO, true);
            }
            return match self.go(a, at, 0.7, Pace::Brisk, dt) {
                Reach::Going(v) => (v, false),
                Reach::There => (Vec3::ZERO, a.t > 20.0),
                Reach::Cannot => (Vec3::ZERO, true),
            };
        }
        a.halt();
        self.turn(a, yaw_of(at - a.pos), dt);
        a.sub += dt;
        (a.act, a.tgt) = (if a.go == Go::Walk || a.go == Go::Hop { Act::PickUp } else { a.act }, Some(at));
        if a.sub < 1.0 {
            return (Vec3::ZERO, false);
        }
        a.sub = 0.0;
        (a.act, a.tgt) = (Act::None, None);
        let Some(l) = self.things[k].stack.lump.as_deref().copied() else { return (Vec3::ZERO, true) };
        let c = self.soc.p(a.id).droid.as_ref().map_or(Class::Basic, |d| d.class());
        // (with no room for it in the bag it stays where it is, and it knows where that is)
        if self.soc.p_mut(a.id).bag.add(Stack::part(l)).is_some() {
            return (Vec3::ZERO, true);
        }
        self.things.remove(k);
        self.sparks.quick.retain(|q| q.0 != thing);
        self.events.push(Event::Sound { name: "arm.iron.servo", at, loud: 0.4 });
        a.feel("joy", 0.25);
        a.feel("sadness", 0.2);
        let goes = self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.place_for(&l).is_ok());
        let v = if goes { &FOUND_IT } else { &PAST_IT };
        self.says_of(a, v, c, l.limb.seat);
        if goes {
            a.plan.pop_front();
            a.plan.push_front(Step::Refit { leg: l.limb.seat.leg() });
            a.t = 0.0;
            return (Vec3::ZERO, false);
        }
        (Vec3::ZERO, true)
    }
    /// With whatever hands there are: an arm standing up, against its own shoulder; a leg sitting down in the road.
    pub(super) fn puts_on(&mut self, a: &mut Live, leg: bool) -> bool {
        const THERE: f32 = 2.3;
        const DONE: f32 = 4.4;
        let was = a.sub;
        a.sub = a.t;
        a.focus = Focus { at: a.pos + dir_of(a.yaw) * 0.4 + Vec3::Y * if leg { 0.3 } else { 1.1 }, who: 0, pull: 1.8, until: self.time + 0.3 };
        if leg {
            (a.stance, a.act) = (Stance::Floor, Act::Sew);
        } else {
            a.act = Act::OnArm;
        }
        if was < THERE && a.t >= THERE {
            let q = self.soc.p(a.id);
            let Some(d) = &q.droid else { return true };
            let c = d.class();
            let mine = q.bag.slots.iter().enumerate().filter_map(|(i, s)| { let l = **s.as_ref()?.lump.as_ref()?; (l.limb.soul == 0 && l.limb.seat.leg() == leg && l.limb.seat != Seat::Torso).then_some(())?; Some((l.limb.first == a.id, i, l, d.place_for(&l).ok()?)) }).max_by_key(|q| q.0);
            let Some((_, i, l, seat)) = mine else { return true };
            let slot = self.soc.p_mut(a.id).bag.slots[i].take();
            if self.soc.goes_on(a.id, a.id, Leave::Own, seat, l).is_err() {
                self.soc.p_mut(a.id).bag.slots[i] = slot;
                return true;
            }
            // (it is on. It has to find that out for itself)
            if let Some(k) = seat.hook() {
                self.soc.p_mut(a.id).body.limp[k] = 0.9;
            }
            let at = a.pos + Vec3::Y * a.tall * if leg { 0.3 } else { 0.72 };
            self.events.push(Event::Sound { name: "arm.iron.relay", at, loud: 0.6 });
            self.events.push(Event::Spark { at });
            self.says_of(a, &ON_AGAIN, c, seat);
        }
        if a.t < DONE {
            return false;
        }
        a.act = Act::None;
        if leg {
            a.stance = Stance::Stand;
        } else {
            a.plan.pop_front();
            a.plan.push_front(Step::Do { act: if a.rng.chance(0.5) { Act::TryArm } else { Act::SeeHand }, secs: 4.4, at: None });
            (a.t, a.sub) = (0.0, 0.0);
            return false;
        }
        true
    }
    fn says_of(&mut self, a: &mut Live, v: &Lines, c: Class, s: Seat) {
        let l = one(v, c, &mut a.rng).replace("{PART}", &place(s).to_uppercase());
        let l = voice(&l, self.soc.p(a.id), &mut a.rng);
        self.speak(a, 0, l, 0.5);
    }
    /// Somebody who means well is on their knees beside one of them. What was lying about of it they have picked up on the way; and what
    /// will not go on again they put down beside it.
    pub(super) fn kneels_by(&mut self, who: Id, by: Id) {
        if self.on_again(who, by) {
            // (there was nothing else the matter with it)
            return;
        }
        let at = self.get(who).map_or_else(|| self.soc.whereabouts(who).into(), |a| a.pos);
        let mut got = vec![];
        while let Some((thing, _)) = self.own_in_the_road(who, at, 7.0) {
            let Some(k) = self.things.iter().position(|t| t.id == thing) else { break };
            if let Some(l) = self.things.remove(k).stack.lump {
                got.push(*l);
            }
        }
        let any = !got.is_empty();
        if any {
            let w = self.soc.p_mut(who).body.wires.get_or_insert_default();
            w.off.extend(got.into_iter().map(|l| Shed { seat: l.limb.seat, lump: l, how: How::Blunt, own: 1.0, told: true }));
        }
        self.soc.sits_with(who, by);
        if any {
            let left = self.soc.p_mut(who).body.wires.as_mut().map(|w| std::mem::take(&mut w.off)).unwrap_or_default();
            for (i, s) in left.into_iter().enumerate() {
                let a = i as f32 * 1.9;
                self.drop_at(Stack::part(s.lump), at + Vec3::new(0.6 * a.cos(), 0.3, 0.6 * a.sin()), Vec3::ZERO);
            }
            self.refit(who);
        }
    }

    /// How much there is still going on in a piece that lies about, for whoever draws its fingers: 0 it has stopped .. 1.
    pub fn quick(&self, thing: u32) -> f32 {
        self.sparks.quick.iter().find(|q| q.0 == thing).map_or(0.0, |q| ((q.1 - self.time) / 30.0).clamp(0.0, 1.0))
    }

    /// A hand on somebody who has current in them. Nobody lets go of that by wanting to; but it has another way out now, and is over
    /// the sooner. They will know that somebody did that, and who. What came of it, for whoever did it to read.
    pub(super) fn takes_hold(&mut self, by: Id, id: Id) -> String {
        let name = self.soc.p(id).given.clone();
        let (Some(s), Some(o)) = (self.shade(id).copied(), self.shade(by).copied()) else { return format!("{name} is too far away.") };
        let grip = self.soc.p(id).body.wires.as_ref().map_or(0.0, |w| w.grip);
        if let Some(w) = &mut self.soc.p_mut(id).body.wires {
            w.fit = (w.fit * 0.45).min(3.0).max(0.4);
        }
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(id).tie_mut(by, now);
        (t.like, t.trust, t.known) = ((t.like + 0.18).min(1.0), (t.trust + 0.20).min(1.0), (t.known + 0.1).min(1.0));
        let town = self.soc.p(id).town;
        self.soc.deed(Deed::Kind, by, id, town, None, String::new());
        let way = Vec3::new(o.pos.x - s.pos.x, 0.0, o.pos.z - s.pos.z).normalize_or(Vec3::Z);
        let arm = Arm { how: How::Shock, damage: 3.0 + 5.0 * grip, reach: 1.2, ..Arm::BARE };
        // (it comes up the arm that was put out)
        self.wound_at(by, 0, 0.62, 0.92, 0.1, &arm, 1.0, way);
        format!("You take hold of {name}, and it has hold of you as well. Then it lets go of both of you.")
    }

    /// Somebody sees to one of them where it stands, or lies. What was done, for whoever did it to read; or why nothing was.
    pub fn patch(&mut self, by: Id, id: Id) -> Result<String, String> {
        let name = self.soc.p(id).given.clone();
        if self.soc.p(id).body.wires.as_ref().is_some_and(|w| w.fit > 0.0) {
            return Err(format!("There is current in {name}. Nobody who touches them now will be able to let go."));
        }
        if !self.soc.wants_seeing_to(id) {
            return Err(format!("There is nothing about {name} that could be put right here."));
        }
        let did = self.soc.stop_the_holes(by, id);
        if did.is_empty() {
            return Err("One would want something to stop a hole with, a length of wire, and oil.".into());
        }
        let town = self.soc.p(id).town;
        self.soc.deed(Deed::Healed, by, id, town, None, String::new());
        self.soc.p_mut(by).practise(Skill::Metal, 0.8);
        if let Some(a) = self.get_mut(id) {
            a.feel("joy", 0.35);
            a.feel("surprise", 0.2);
        }
        let v: Vec<String> = did.iter().map(|d| d.to_string()).collect();
        Ok(format!("You {}.", crate::droid::list(&v)))
    }
}
/// Has it a hand to put up?
fn d_hands(p: &Person) -> bool {
    p.droid.as_ref().is_some_and(|d| d.able().hands > 0)
}
/// So many, as somebody would say it who had counted.
fn number(n: u32) -> String {
    const V: [&str; 21] = ["NO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE", "TEN", "ELEVEN", "TWELVE", "THIRTEEN", "FOURTEEN", "FIFTEEN", "SIXTEEN", "SEVENTEEN", "EIGHTEEN", "NINETEEN", "TWENTY"];
    V.get(n as usize).map_or_else(|| n.to_string(), |v| v.to_string())
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::hands::{Aim, Verb};
    use super::super::made::tests::one as make;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use std::path::Path;

    const DT: f32 = 0.05;

    /// Every arm, leg and trunk somebody has: on them, beside them, and in their bag.
    pub fn parts_of(p: &Person) -> usize {
        let lump = |l: &Lump| (l.limb.soul == 0) as usize + l.on.iter().flatten().count();
        p.droid.as_ref().map_or(0, |d| d.torso.is_some() as usize + d.limbs.iter().flatten().count()) + p.bag.slots.iter().flatten().chain(&p.hand).filter_map(|s| s.lump.as_ref()).map(|l| lump(l)).sum::<usize>() + p.body.wires.as_ref().map_or(0, |w| w.off.iter().map(|s| lump(&s.lump)).sum())
    }
    /// And every one there is among all the people in the world, and on the ground.
    fn parts(st: &Stage) -> usize {
        st.soc.people.iter().map(parts_of).sum::<usize>() + st.things.iter().filter_map(|t| t.stack.lump.as_ref()).map(|l| (l.limb.soul == 0) as usize + l.on.iter().flatten().count()).sum::<usize>()
    }
    fn street() -> Stage {
        Stage::new(world(5), floor())
    }
    fn put(st: &mut Stage, c: Class, x: f32) -> Id {
        let id = make(&mut st.soc, c);
        st.put_here(id, Vec3::new(x, 64.0, 5.0));
        st.glance_for_test();
        id
    }
    /// So many grown people who were born, who know nobody here, and who are nobody in particular.
    fn born(st: &Stage, n: usize) -> Vec<Id> {
        let v: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&st.soc.clock) && !p.role.law() && p.body.conscious() }).take(n).collect();
        assert_eq!(v.len(), n);
        v
    }
    fn stand(st: &mut Stage, id: Id, at: Vec3) {
        st.put_here(id, at);
        if let Some(a) = st.get_mut(id) {
            // (they stay where they are for once)
            a.plan.clear();
            a.plan.push_back(Step::Do { act: Act::None, secs: 500.0, at: None });
            a.yaw = yaw_of(Vec3::new(5.0, 64.0, 5.0) - at);
        }
        st.glance_for_test();
    }
    /// So many seconds of whatever happens by itself: what reaches each of them from outside first, and then what they do about it,
    /// as in the street (`Stage::tick`), and without anybody coming or going.
    fn go(st: &mut Stage, secs: f32, mut each: impl FnMut(&mut Stage)) {
        for _ in 0..(secs / DT) as usize {
            st.glance_for_test();
            let noises = std::mem::take(&mut st.noises);
            for i in 0..st.live.len() {
                let Some(mut a) = st.live[i].take() else { continue };
                st.notice(&mut a, &noises, DT);
                st.live[i] = Some(a);
            }
            st.sit_in_loud(DT);
            st.loose(DT);
            each(st);
        }
    }
    fn hit(st: &mut Stage, who: Id, by: Id, how: How, power: f32, h: f32, side: f32) {
        let dir = match (st.shade(who), st.shade(by)) { (Some(a), Some(b)) => (Vec3::new(a.pos.x, 0.0, a.pos.z) - Vec3::new(b.pos.x, 0.0, b.pos.z)).normalize_or(Vec3::NEG_X), _ => Vec3::NEG_X };
        st.wound_at(who, by, h, side, 0.0, &Arm { how, damage: power, reach: 2.0, flies: how.lead(), ..Arm::BARE }, 1.0, dir);
    }
    fn droid(st: &Stage, id: Id) -> &Droid {
        st.soc.p(id).droid.as_ref().expect("made")
    }
    fn fit(st: &Stage, id: Id) -> f32 {
        st.soc.p(id).body.wires.as_ref().map_or(0.0, |w| w.fit)
    }
    fn down(st: &Stage, id: Id) -> bool {
        st.get(id).is_some_and(|a| matches!(a.react, React::Down { .. }))
    }

    /// An arm is shot off. There is one lump on the ground and one arm fewer on whoever it was; what it held lies beside it; it
    /// goes on opening and shutting for a while, and then it does not. Somebody bends down for it, and it goes on again.
    #[test]
    fn an_arm_shot_off_lies_in_the_road() {
        let mut st = street();
        let id = put(&mut st, Class::Nandroid, 5.0);
        let by = born(&st, 1)[0];
        stand(&mut st, by, Vec3::new(9.0, 64.0, 5.0));
        let had = parts(&st);
        let mut n = 0;
        while droid(&st, id).limbs[1].is_some() && n < 30 {
            st.events.clear();
            for _ in 0..8 {
                hit(&mut st, id, by, How::Shot, 12.0, 0.68, 0.98);
            }
            n += 1;
        }
        assert!(droid(&st, id).limbs[1].is_none() && n < 12, "it took {n}");
        let lying: Vec<u32> = st.things.iter().filter(|t| t.stack.lump.is_some()).map(|t| t.id).collect();
        assert_eq!((lying.len(), parts(&st)), (1, had), "one lump, and as many arms and legs in the world as before");
        assert!(st.events.iter().any(|e| matches!(e, Event::Rent { who, off: true, .. } if *who == id)) && st.events.iter().any(|e| matches!(e, Event::Leak { .. })));
        assert!(droid(&st, id).past.iter().any(|p| p.what == Change::Shot && p.seat == Some(Seat::ArmR)), "and it will not forget it");
        // that is the same to her as if somebody had unscrewed it, and she knows whose hand it was
        assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Unlimbed && m.to == id && m.by == by) && st.soc.p(id).mood.grief > 0.05 && droid(&st, id).dread > 0.0);
        // (she stays where she is for once: what she would do is go and get it)
        if let Some(a) = st.get_mut(id) { a.posed = true; }
        // it does not know yet
        let was = st.things.iter().find(|t| t.id == lying[0]).map(|t| t.yaw).expect("it lies there");
        assert!(st.quick(lying[0]) > 0.3);
        go(&mut st, 25.0, |_| {});
        assert!(st.things.iter().find(|t| t.id == lying[0]).is_some_and(|t| t.yaw != was && t.pos.y > 62.0), "it lies as still as a stone");
        go(&mut st, 40.0, |_| {});
        assert_eq!((st.quick(lying[0]), parts(&st)), (0.0, had));
        // and on again. It is a grade the worse for it, and it is hers
        let i = st.things.iter().position(|t| t.id == lying[0]).expect("still there");
        let lump = **st.things.remove(i).stack.lump.as_ref().expect("an arm");
        st.soc.p_mut(id).droid.as_mut().expect("made").fit(lump, Seat::ArmR).expect("it fits");
        st.refit(id);
        assert!(parts(&st) == had && droid(&st, id).limbs[1].is_some() && st.soc.p(id).body.arms()[1] > 0.0 && droid(&st, id).able().hands == 2);
    }

    /// Nobody has told it to. When there is nobody about who might do it again it goes and gets its arm, holds it to the shoulder until
    /// it holds, and looks at the hand; and one that has lost a leg sits down in the road and sees to that. It is a grade the worse for it.
    #[test]
    fn it_goes_and_gets_what_has_come_off_it() {
        for (c, s, h, side) in [(Class::Nandroid, Seat::ArmR, 0.68, 0.98), (Class::Basic, Seat::ArmL, 0.68, -0.98), (Class::Fembot, Seat::LegR, 0.2, 0.6)] {
            let mut st = street();
            let id = put(&mut st, c, 5.0);
            let had = parts(&st);
            for _ in 0..80 {
                if droid(&st, id).limb(s).is_none() { break }
                hit(&mut st, id, 0, How::Edge, 70.0, h, side);
            }
            let lies = |st: &Stage| st.things.iter().filter(|t| t.stack.lump.is_some()).count();
            assert!(droid(&st, id).limb(s).is_none() && lies(&st) == 1 && parts(&st) == had, "{c:?}: {}", droid(&st, id).describe());
            let was = st.things.iter().find_map(|t| t.stack.lump.as_ref()).expect("it lies there").limb;
            // (it has rolled some way off)
            for t in &mut st.things { t.pos += Vec3::X * 3.5; }
            let (mut went, mut held, mut said) = (false, false, vec![]);
            go(&mut st, 100.0, |st| {
                let a = st.get(id).expect("here");
                went |= matches!(a.plan.front(), Some(Step::Regain { .. }));
                held |= matches!(a.plan.front(), Some(Step::Refit { .. }));
                if let Some(l) = a.say.as_ref().filter(|l| said.last() != Some(&l.text)) { said.push(l.text.clone()) }
            });
            eprintln!("{c:?}: {said:?}");
            let d = droid(&st, id);
            assert!(went && held, "{c:?} has not gone for it: {went} {held} {:?}", st.get(id).map(|a| (a.react, a.pos, a.plan.clone())));
            assert!(d.limb(s).is_some_and(|l| l.seed == was.seed && l.grade == was.grade) && lies(&st) == 0 && parts(&st) == had, "{c:?}: {}", d.describe());
            assert!(d.past.last().is_some_and(|p| p.what == Change::Fitted && p.by == id) && st.soc.p(id).body.limp.iter().all(|l| *l < 0.05) && !said.is_empty());
        }
    }

    /// Somebody who means well kneels down beside one that cannot help itself, and has picked up on the way what was lying there. What is past
    /// mending is put down beside it, and not thrown away.
    #[test]
    fn somebody_puts_it_on_again() {
        let mut st = street();
        let id = put(&mut st, Class::Nandroid, 5.0);
        let by = born(&st, 1)[0];
        stand(&mut st, by, Vec3::new(9.0, 64.0, 5.0));
        let had = parts(&st);
        for (h, side) in [(0.68, 0.98), (0.68, -0.98)] {
            for _ in 0..80 {
                if droid(&st, id).able().hands < if side > 0.0 { 2 } else { 1 } { break }
                hit(&mut st, id, 0, How::Edge, 70.0, h, side);
            }
        }
        assert!(droid(&st, id).able().hands == 0 && parts(&st) == had);
        // one of the two is done for, and the other is not
        let lumps = |st: &Stage| st.things.iter().filter(|t| t.stack.lump.is_some()).count();
        for (l, grade) in st.things.iter_mut().filter_map(|t| t.stack.lump.as_mut()).zip([0, 3]) { l.limb.grade = grade; }
        go(&mut st, 60.0, |_| {});
        assert!(lumps(&st) == 2 && droid(&st, id).able().hands == 0, "it has done that without hands");
        // (they have not rolled further off than somebody sees who kneels there)
        let at = st.get(id).expect("here").pos;
        for t in &mut st.things { if (t.pos - at).length() > 5.0 { t.pos = at + (t.pos - at).normalize() * 4.0; } }
        st.kneels_by(id, by);
        assert!(lumps(&st) == 1 && droid(&st, id).able().hands == 1 && parts(&st) == had, "{}", droid(&st, id).describe());
        assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Healed && m.by == by) && st.soc.p(id).tie(by).is_some_and(|t| t.like > 0.1));
        assert!(st.soc.p(id).body.wires.as_ref().is_none_or(|w| w.off.is_empty()));
    }

    /// What it had in the hand falls with the hand.
    #[test]
    fn what_it_held_falls() {
        let mut st = street();
        let id = put(&mut st, Class::Basic, 5.0);
        let p = bloom_arms::Piece::plain(bloom_arms::Class::Pistol);
        assert!(st.soc.p_mut(id).bag.add(Stack::armed(p)).is_none());
        if let Some(a) = st.get_mut(id) {
            (a.wield.piece, a.wield.left) = (Some(p), false);
        }
        let had = parts(&st);
        for _ in 0..60 {
            if droid(&st, id).limbs[1].is_none() { break }
            hit(&mut st, id, 0, How::Edge, 60.0, 0.68, 0.98);
        }
        assert!(droid(&st, id).limbs[1].is_none() && st.get(id).is_some_and(|a| a.wield.piece.is_none()));
        assert!(st.things.iter().any(|t| t.stack.arms() == Some(p)) && st.things.iter().filter(|t| t.stack.lump.is_some()).count() == 1 && parts(&st) == had);
    }

    /// Something goes off beside her, and again. However many pieces there are, there are as many as there were; and what is
    /// left of her is a head on the ground, and she is in it.
    #[test]
    fn a_head_on_the_ground_and_awake() {
        for c in [Class::Nandroid, Class::Basic, Class::Fembot] {
            let mut st = street();
            let id = put(&mut st, c, 5.0);
            let had = parts(&st);
            let mut n = 0;
            while droid(&st, id).torso.is_some() && n < 60 {
                hit(&mut st, id, 0, How::Blast, 34.0, 0.45, 0.0);
                go(&mut st, 0.5, |_| {});
                n += 1;
            }
            let d = droid(&st, id);
            assert!(d.torso.is_none() && d.limbs == [None; 4] && parts(&st) == had, "{c:?}: {} of {had} after {n}", parts(&st));
            assert!(d.berth == crate::droid::Berth::Free && st.soc.p(id).alive() && d.on, "{c:?}");
            go(&mut st, 40.0, |_| {});
            let a = st.get(id).expect("it is still there");
            assert!(a.put && a.tall < 0.5 && a.lie.is_some() && a.pos.y < 65.0 && a.pos.is_finite() && st.soc.p(id).body.conscious(), "{c:?}: {} {:?}", a.tall, a.pos);
        }
    }

    /// The same baton on each of them. She goes rigid, for as long as it takes, and everybody can see that somebody is in there;
    /// then she comes down like something that has been dropped. One turns round. One goes round and round. One stops, and says
    /// how many seconds are missing.
    #[test]
    fn what_current_does_to_each_of_them() {
        for c in Class::ALL {
            let mut st = street();
            let id = put(&mut st, c, 5.0);
            let by = born(&st, 1)[0];
            stand(&mut st, by, Vec3::new(3.0, 64.0, 5.0));
            // (from behind)
            if let Some(a) = st.get_mut(id) { a.yaw = yaw_of(Vec3::X); }
            st.glance_for_test();
            hit(&mut st, id, by, How::Shock, 13.0, 0.62, 0.0);
            assert!(fit(&st, id) > 0.0 && !down(&st, id) && st.soc.p(id).body.conscious(), "{c:?}");
            let (mut held, mut fell, mut dark, mut turned, mut spun, mut said) = (0.0, false, 0.0, f32::MAX, 0.0f32, vec![]);
            let (mut t, mut was, mut far) = (0.0f32, st.get(id).expect("here").yaw, 0.0f32);
            let from = st.get(id).expect("here").pos;
            let mut last = String::new();
            go(&mut st, 60.0, |st| {
                t += DT;
                let a = st.get(id).expect("here");
                if fit(st, id) > 0.0 {
                    held = t;
                    assert!(!matches!(a.react, React::Down { .. }), "{c:?} is down while it still has hold of it");
                    far = far.max((a.pos - from).length());
                    spun += wrap(a.yaw - was).abs();
                }
                was = a.yaw;
                fell |= matches!(a.react, React::Down { .. });
                if droid(st, id).boot > 0.0 { dark += DT }
                if let Some(b) = st.get(by) {
                    if fit(st, id) <= 0.0 && wrap(yaw_of(b.pos - a.pos) - a.yaw).abs() < 0.3 { turned = turned.min(t) }
                }
                if let Some(l) = &a.say { if l.text != last { last = l.text.clone(); said.push(last.clone()); } }
            });
            eprintln!("{c:?}: held {held:.1} s, dark {dark:.1} s, {}, turned round after {turned:.1}, round {spun:.1}: {said:?}", if fell { "fell" } else { "stood" });
            assert!(far < 0.7 && st.soc.p(id).body.conscious() && !down(&st, id) && st.soc.p(id).gait() > 0.0 && !said.is_empty(), "{c:?}: {far}");
            match c {
                Class::Nandroid => assert!(held > 5.0 && fell && dark > 4.0 && said.len() > 3 && st.soc.p(id).broken_up() > 0.4 && spun < 1.0, "{held} {dark} {fell} {spun}"),
                Class::Fembot => assert!(held > 1.5 && held < 6.0 && dark == 0.0, "{held} {dark}"),
                Class::Basic => assert!(dark > 2.0 && !fell && said.len() >= 2, "{dark} {fell} {said:?}"),
                Class::Labor => assert!(held < 1.5 && dark == 0.0 && !fell && turned > 1.0 && turned < 12.0, "{held} {turned}"),
                Class::Misc => assert!(spun > 3.0, "{spun}"),
            }
        }
    }

    /// She is afraid of that sound for ever. A year later somebody lets one crackle at the other end of the street, and there is
    /// nothing else in the world; and somebody to whom it has never been done looks up, and goes on with what they were doing.
    #[test]
    fn afraid_of_that_sound_for_ever() {
        let mut st = street();
        let (id, other) = (put(&mut st, Class::Nandroid, 5.0), put(&mut st, Class::Nandroid, 8.0));
        for who in [id, other] { st.soc.p_mut(who).lore.dread.clear(); }
        hit(&mut st, id, 0, How::Shock, 13.0, 0.62, 0.0);
        go(&mut st, 60.0, |_| {});
        // (it is that which is a year ago. A year that went by here would be a year in which nobody had plugged her in)
        st.soc.p_mut(id).lore.dread.iter_mut().for_each(|d| d.when -= 365.0 * DAY);
        let now = st.soc.clock.t;
        assert!(st.soc.p(id).knows_that_sound(now) > 0.25 && st.soc.p(other).knows_that_sound(now) == 0.0);
        for who in [id, other] {
            st.soc.p_mut(who).body.wires = None;
            if let Some(a) = st.get_mut(who) { (a.react, a.spark, a.say) = (React::None, Jolt::default(), None); }
        }
        // (by now she has got up and gone, as far from there as she could)
        let here = st.get(id).expect("there").pos;
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0), "a minute later she is still not in");
        st.events.push(Event::Sound { name: "arm.spit", at: here + Vec3::new(1.0, 1.0, 7.0), loud: 0.5 });
        let (mut hers, mut theirs) = (0.0f32, 0.0f32);
        go(&mut st, 1.0, |st| {
            st.events.clear();
            hers = hers.max(st.get(id).map_or(0.0, |a| a.daze.max(a.heat.fear)));
            theirs = theirs.max(st.get(other).map_or(0.0, |a| a.daze));
        });
        assert!(hers > 0.4 && theirs == 0.0 && st.soc.p(id).broken_up() > 0.05 && st.soc.p(other).broken_up() == 0.0, "{hers} {theirs}");
    }

    /// Nobody can put a hand on her without its having hold of them as well; and then it is over the sooner, and she knows who that
    /// was. There are those who do that without having been told that they can.
    #[test]
    fn a_hand_on_somebody_with_current_in_them() {
        for asked in [true, false] {
            let mut st = street();
            let id = put(&mut st, Class::Nandroid, 5.0);
            let by = born(&st, 1)[0];
            stand(&mut st, by, Vec3::new(if asked { 5.8 } else { 8.0 }, 64.0, 5.0));
            let now = st.soc.clock.t;
            let t = st.soc.p_mut(by).tie_mut(id, now);
            (t.like, t.love) = (1.0, 1.0);
            let was = st.soc.p_mut(id).tie_mut(by, now).trust;
            hit(&mut st, id, 0, How::Shock, 13.0, 0.62, 0.0);
            go(&mut st, 0.3, |_| {});
            let long = fit(&st, id);
            assert!(long > 6.0 && st.soc.live_wire(id) && !st.soc.live_wire(by), "{long}");
            assert!(st.verbs(&Aim::Person { id, at: Vec3::ZERO, dist: 1.0, h: 0.5, side: 0.0 }).contains(&Verb::Comfort));
            let whole = st.soc.p(by).body.health();
            if asked {
                eprintln!("{}", st.takes_hold(by, id));
            } else {
                let till = st.time + 60.0;
                if let Some(a) = st.get_mut(by) { (a.react, a.spark.help) = (React::None, Some((id, till))); }
            }
            let mut left = fit(&st, id);
            go(&mut st, 6.0, |st| {
                if st.soc.p(by).body.health() < whole { left = left.min(fit(st, id)); }
            });
            assert!(left <= 3.0, "{left} s of it left after {long}, asked {asked}");
            assert!(st.soc.p(by).body.health() < whole && st.soc.p(id).tie(by).is_some_and(|t| t.trust > was + 0.1), "asked {asked}: {:?}", st.get(by).map(|a| (a.react, a.pos)));
        }
    }

    /// The governor holds the arm before it has been lifted, whatever they would like. It can be worn out; or there can have been
    /// enough of anything. Until then they turn round, and look.
    #[test]
    fn a_loader_that_has_had_enough() {
        let mut st = street();
        let id = put(&mut st, Class::Labor, 5.0);
        let by = born(&st, 1)[0];
        stand(&mut st, by, Vec3::new(3.4, 64.0, 5.0));
        let fights = |st: &Stage| matches!(st.get(id).map(|a| a.react), Some(React::Fight { foe, .. }) if foe == by);
        st.soc.p_mut(id).droid.as_mut().expect("made").govern = 0.9;
        assert!(!st.soc.may_strike(id, by) && st.soc.may_strike(by, id));
        let mut blows = 0;
        for _ in 0..3 {
            hit(&mut st, id, by, How::Club, 26.0, 0.6, 0.0);
            blows += 1;
            go(&mut st, 6.0, |st| assert!(!fights(st) && st.get(by).is_none_or(|b| b.felt.iter().all(|f| f.by != id)), "it has raised its hand to somebody"));
        }
        // and again, and again
        while !st.soc.may_strike(id, by) && blows < 200 {
            hit(&mut st, id, by, How::Club, 26.0, 0.6, 0.0);
            go(&mut st, 0.3, |_| {});
            blows += 1;
        }
        eprintln!("it took {blows} blows");
        assert!(blows > 6 && blows < 120 && st.soc.p(id).alive(), "{blows}");
        let mut now = false;
        go(&mut st, 12.0, |st| now |= fights(st));
        assert!(now, "{:?}", st.get(id).map(|a| a.react));
        // where the governor is broken there is nothing to wait for; and nobody has ever written the watch into it
        let other = put(&mut st, Class::Labor, 9.0);
        st.soc.p_mut(other).droid.as_mut().expect("made").govern = 0.1;
        assert!(st.soc.may_strike(other, by) && st.soc.may_strike(other, id));
    }

    /// It may not strike, but there is nothing in the rule about a stick. It turns round, and it takes it away; out of anybody's
    /// hand, and out of the player's.
    #[test]
    fn it_takes_the_stick_away() {
        let mut st = street();
        let id = put(&mut st, Class::Labor, 5.0);
        let by = born(&st, 1)[0];
        stand(&mut st, by, Vec3::new(3.9, 64.0, 5.0));
        let p = bloom_arms::Piece::plain(bloom_arms::Class::Cudgel);
        assert!(st.soc.p_mut(by).bag.add(Stack::armed(p)).is_none());
        if let Some(a) = st.get_mut(by) { a.wield.piece = Some(p); }
        assert!(!st.soc.may_strike(id, by));
        let mut n = 0;
        while !st.things.iter().any(|t| t.stack.arms() == Some(p)) && n < 40 {
            let i = st.at[&id];
            let mut a = st.live[i].take().expect("here");
            let s = Shade { arm: Some(Glimpse { piece: p, what: crate::anim::wield::Do::Carry, dir: Vec3::X, charge: 0.0 }), ..*st.shade(by).expect("here") };
            assert!(!st.takes_it_away(&mut a, &Shade { pos: s.pos - Vec3::X * 6.0, ..s }), "from the other side of the street");
            st.takes_it_away(&mut a, &s);
            st.live[i] = Some(a);
            n += 1;
        }
        assert!(n < 40 && st.get(by).is_some_and(|a| a.wield.piece.is_none()) && !st.soc.p(by).bag.slots.iter().flatten().any(|s| s.arms() == Some(p)));
        assert!(st.get(by).is_some_and(|a| a.felt.iter().all(|f| f.by != id)), "and nobody has been touched");
    }

    /// There are those who cannot see it and stay where they are. She is as frightened as anybody. She goes and stands in front of
    /// them, and has it instead.
    #[test]
    fn somebody_stands_in_front() {
        let mut st = street();
        let id = put(&mut st, Class::Nandroid, 6.0);
        let v = born(&st, 2);
        let (them, by) = (v[0], v[1]);
        stand(&mut st, them, Vec3::new(5.0, 64.0, 7.0));
        stand(&mut st, by, Vec3::new(5.0, 64.0, 10.0));
        let now = st.soc.clock.t;
        let t = st.soc.p_mut(id).tie_mut(them, now);
        (t.like, t.known) = (0.9, 1.0);
        st.soc.p_mut(id).droid.as_mut().expect("made").owner = them;
        if let Some(a) = st.get_mut(by) { a.react = React::Fight { foe: them, t: 0.0 }; }
        let mut between = false;
        go(&mut st, 4.0, |st| {
            if let Some(a) = st.get_mut(by) { (a.react, a.cool, a.vel, a.pos) = (React::Fight { foe: them, t: 0.0 }, 9.0, Vec3::ZERO, Vec3::new(5.0, 64.0, 10.0)); }
            between |= matches!(st.get(id).map(|a| a.react), Some(React::Shield { who, .. }) if who == them);
        });
        assert!(between, "{:?}", st.get(id).map(|a| a.react));
        // between them, and nearer to whoever it is than they are
        let s = st.shielded(them, Vec3::new(5.0, 64.0, 10.0)).expect("somebody is in the way");
        assert_eq!(s.id, id);
        // and when nobody is after them any more she goes back to whatever it was
        if let Some(a) = st.get_mut(by) { a.react = React::None; a.pos = Vec3::new(5.0, 64.0, 30.0); }
        go(&mut st, 12.0, |st| if let Some(a) = st.get_mut(by) { (a.react, a.pos) = (React::None, Vec3::new(5.0, 64.0, 30.0)); });
        assert!(!matches!(st.get(id).map(|a| a.react), Some(React::Shield { .. })));
    }

    /// Two dozen people see it done to her, and she is nobody's. Some look the other way, some laugh, some shout. Nobody small
    /// laughs. Those who are made themselves look, and go on looking.
    #[test]
    fn the_street_makes_up_its_mind() {
        let mut st = street();
        let id = put(&mut st, Class::Nandroid, 5.0);
        let by = born(&st, 1)[0];
        stand(&mut st, by, Vec3::new(4.0, 64.0, 5.0));
        let small: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && !p.adult(&st.soc.clock) && p.age(&st.soc.clock) > 7.0 }).take(6).collect();
        let grown: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&st.soc.clock) && !p.role.law() && *i != by }).take(40).collect();
        let law = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.role.law() }).expect("one of the watch");
        let kin = [Class::Basic, Class::Fembot, Class::Labor].map(|c| make(&mut st.soc, c));
        let all: Vec<Id> = small.iter().chain(&grown).chain(&kin).chain([&law]).copied().collect();
        for (i, w) in all.iter().enumerate() {
            let t = i as f32 / all.len() as f32 * std::f32::consts::TAU;
            stand(&mut st, *w, Vec3::new(5.0 + 7.0 * t.cos(), 64.0, 5.0 + 7.0 * t.sin()));
        }
        for w in &all {
            if let Some(a) = st.get_mut(*w) {
                a.seen = vec![Seen { id, at: Vec3::new(5.0, 64.0, 5.0), sure: 1.0, clear: 1.0, t: 0.0 }];
            }
        }
        st.bystanders(id, by, Vec3::new(5.0, 64.0, 5.0));
        let (mut laughed, mut away, mut shouted, mut asked) = (0, 0, 0, 0);
        for w in &all {
            let Some(a) = st.get(*w) else { continue };
            let text = a.say.as_ref().map_or("", |l| l.text.as_str());
            let laughs = matches!(a.plan.front(), Some(Step::Do { act: Act::Laugh, .. }));
            if small.contains(w) { assert!(!laughs && !LAUGHS.contains(&text), "{}", st.soc.p(*w).name()) }
            if kin.contains(w) { assert!(matches!(a.react, React::Gawk { who, .. } if who == id) && a.focus.who == id, "it has looked away") }
            if *w == law { asked += ASKS.contains(&text) as i32 }
            laughed += laughs as i32;
            shouted += a.spark.help.is_some_and(|h| h.0 == id) as i32;
            away += (grown.contains(w) && a.focus.who == 0 && matches!(a.plan.front(), Some(Step::Face(_)))) as i32;
        }
        eprintln!("{laughed} laughed, {away} looked the other way, {shouted} mean to do something");
        assert!(laughed > 0 && away > 3 && shouted > 2 && asked == 1, "{laughed} {away} {shouted} {asked}");
        // each of them once
        let said = |st: &Stage| all.iter().filter_map(|w| st.get(*w)).map(|a| a.spark.saw.len()).sum::<usize>();
        let n = said(&st);
        st.bystanders(id, by, Vec3::new(5.0, 64.0, 5.0));
        assert_eq!(said(&st), n);
    }

    /// Whoever it belongs to is standing there. To one of them that is somebody; the other one had to pay for it. Neither of them looks the
    /// other way, and neither of them laughs.
    #[test]
    fn whoever_it_belongs_to_minds() {
        for fond in [true, false] {
            let (mut said, mut comes, mut helps) = (0, 0, 0);
            for k in 0..8 {
                let mut st = street();
                let id = put(&mut st, Class::Nandroid, 5.0);
                let v = born(&st, 2 + k);
                let (owner, by) = (v[k], v[k + 1]);
                stand(&mut st, by, Vec3::new(4.0, 64.0, 5.0));
                stand(&mut st, owner, Vec3::new(9.0, 64.0, 7.0));
                st.soc.p_mut(id).droid.as_mut().expect("made").owner = owner;
                let now = st.soc.clock.t;
                let t = st.soc.p_mut(owner).tie_mut(id, now);
                (t.like, t.known) = (if fond { 0.7 } else { -0.1 }, 0.8);
                if let Some(a) = st.get_mut(owner) { a.seen = vec![Seen { id, at: Vec3::new(5.0, 64.0, 5.0), sure: 1.0, clear: 1.0, t: 0.0 }]; }
                st.bystanders(id, by, Vec3::new(5.0, 64.0, 5.0));
                let a = st.get(owner).expect("here");
                let text = a.say.as_ref().map(|l| l.text.clone()).unwrap_or_default();
                assert!(!LAUGHS.contains(&text.as_str()) && !AVERTS.contains(&text.as_str()) && !text.contains('{') && a.focus.who == by, "{text}");
                said += PAID.contains(&text.as_str()) as i32;
                comes += (matches!(a.plan.front(), Some(Step::Near { who, .. }) if *who == by) || matches!(a.react, React::Fight { foe, .. } if foe == by)) as i32;
                helps += a.spark.help.is_some_and(|h| h.0 == id) as i32;
            }
            assert!(if fond { said == 0 && helps == 8 } else { said == 8 && helps == 0 }, "fond: {fond}, {said} of the money, {helps} mean to help, {comes} come over");
            assert!(comes > 0, "nobody ever comes over: {fond}");
        }
    }

    /// Whatever is the matter inside can be said, to whoever has it on the bench and to itself; and of somebody who is well, or who was
    /// born, there is nothing to say.
    #[test]
    fn what_is_wrong_can_be_said() {
        let s = world(5);
        assert!(s.people.iter().skip(20).filter(|p| !p.made()).take(200).all(|p| ails(p, false).is_empty()));
        let mut seen = std::collections::BTreeSet::new();
        for c in Class::ALL {
            for how in How::ALL {
                let mut r = Rng::new(how as u64);
                let mut p = super::super::made::android(77, &super::super::made::Draft::new(c, Role::None, 0, crate::civ::style::KURO), &s.clock, &mut r);
                assert!(ails(&p, true).is_empty(), "{c:?}: {:?}", ails(&p, true));
                for part in [Part::Belly, Part::UpArmL, Part::ShinR, Part::Chest] {
                    p.hurt(part, how, 40.0, 0.0, &mut r);
                }
                for own in [true, false] {
                    let v = ails(&p, own);
                    assert!(v.iter().all(|l| l.ends_with('.') && !l.contains('{') && !l.contains("  ") && l.chars().next().is_some_and(|c| c.is_uppercase()) && (own || !l.to_lowercase().contains("you"))), "{v:?}");
                    seen.extend(v);
                }
            }
        }
        eprintln!("{}", seen.iter().cloned().collect::<Vec<_>>().join("\n"));
        assert!(seen.len() > 30, "{}", seen.len());
        for w in ["not letting go", "burns on", "spitting", "does not answer", "running out", "brittle"] {
            assert!(seen.iter().any(|l| l.contains(w)), "nobody ever says that it is \"{w}\"");
        }
    }

    /// The watch wants to know whose it was. One's own is nobody's business; somebody else's has to be paid for; and there is no
    /// line in the book for one that is nobody's. But there are always some who think of it as somebody.
    #[test]
    fn whose_it_was() {
        let mut s = world(5);
        let id = make(&mut s, Class::Nandroid);
        let v: Vec<Id> = (20..9000).filter(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&s.clock) && !p.role.law() }).take(30).collect();
        let (owner, by, seen) = (v[0], v[1], &v[2..]);
        let at = s.p(id).at;
        s.p_mut(id).droid.as_mut().expect("made").owner = owner;
        assert!(!s.wrong_iron(Deed::Hit, owner, id, true, at, seen), "one may do what one likes with what is one's own");
        assert!(!s.wrong_iron(Deed::Hit, by, id, false, at, seen), "and nobody has to pay for what does not show");
        assert!(s.wrong_iron(Deed::Hit, by, id, true, at, seen));
        let broke = |s: &Society| seen.iter().filter(|w| s.p(**w).memory.iter().any(|m| m.act == Deed::Broke && m.by == by && m.to == owner)).count();
        assert!(broke(&s) == seen.len() && super::super::law::price(s.p(seen[0]).memory.iter().find(|m| m.act == Deed::Broke).expect("they saw it")) > 5.0);
        assert!(s.p(owner).memory.iter().all(|m| m.act != Deed::Broke), "whoever owns it was not there");
        // some of those who saw it saw something being done to somebody
        assert!(seen.iter().any(|w| s.p(*w).memory.iter().any(|m| m.act == Deed::Hit && m.to == id && m.feel < -0.2)));
        // one that has never been anybody's
        let other = make(&mut s, Class::Nandroid);
        s.p_mut(other).droid.as_mut().expect("made").owner = 0;
        assert!(!droid_of(&s, other).owned());
        assert!((0..6).all(|_| !s.wrong_iron(Deed::Hit, by, other, true, at, seen)));
    }
    fn droid_of(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_ref().expect("made")
    }

    /// The head is at nought, and whoever said good morning to it hears of it. So do those of its own kind.
    #[test]
    fn everybody_who_knew_it_hears() {
        let mut s = world(5);
        let id = make(&mut s, Class::Basic);
        let town = s.p(id).town as usize;
        let v: Vec<Id> = s.towns[town].folk.iter().copied().filter(|w| *w != id && s.p(*w).alive() && *w > 1).take(9).collect();
        let now = s.clock.t;
        for w in &v[..6] {
            let t = s.p_mut(*w).tie_mut(id, now);
            (t.known, t.like) = (0.5, 0.4);
        }
        let grief: Vec<f32> = v.iter().map(|w| s.p(*w).mood.grief).collect();
        s.die(id, ended(How::Crush), 0);
        for (i, w) in v.iter().enumerate() {
            let hears = s.p(*w).memory.iter().any(|m| m.to == id && matches!(m.act, Deed::Died | Deed::Killed));
            assert_eq!(hears, i < 6, "{}", s.p(*w).name());
            assert!(i >= 6 || s.p(*w).mood.grief > grief[i]);
        }
        assert!(!s.p(id).alive() && s.p(id).cause == "being beaten to pieces" && !s.towns[town].folk.contains(&id));
    }

    /// With nobody looking an arm that has come off goes into its own bag, if it has a hand left to put it there; and by and by it
    /// is on again.
    #[test]
    fn it_picks_up_its_own_arm() {
        let mut s = world(5);
        let id = make(&mut s, Class::Fembot);
        let owner = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&s.clock) }).expect("somebody");
        s.p_mut(id).droid.as_mut().expect("made").owner = owner;
        let had = parts_of(s.p(id));
        let mut r = Rng::new(3);
        for _ in 0..60 {
            if droid_of(&s, id).limbs[0].is_none() { break }
            s.p_mut(id).hurt(Part::UpArmL, How::Edge, 60.0, 0.0, &mut r);
        }
        assert!(droid_of(&s, id).limbs[0].is_none() && s.p(id).body.wires.as_ref().is_some_and(|w| w.off.len() == 1) && parts_of(s.p(id)) == had);
        s.gather_up(id);
        assert!(s.p(id).bag.slots.iter().flatten().any(|s| s.lump.is_some()) && s.p(id).body.wires.as_ref().is_some_and(|w| w.off.is_empty()) && parts_of(s.p(id)) == had);
        for _ in 0..40 {
            if droid_of(&s, id).limbs[0].is_some() { break }
            s.night_inside(id, Some(4));
        }
        assert!(droid_of(&s, id).limbs[0].is_some() && parts_of(s.p(id)) == had && s.p(id).bag.slots.iter().flatten().all(|s| s.lump.is_none()));
        assert_eq!(droid_of(&s, id).past.last().map(|p| (p.what, p.by)), Some((Change::Fitted, owner)));
    }

    /// It leaks, in the colour of whatever it runs on, until somebody stops the holes; and what is stopped stays stopped.
    #[test]
    fn it_runs_out_until_somebody_stops_it() {
        let mut st = street();
        let id = put(&mut st, Class::Labor, 5.0);
        for _ in 0..4 { hit(&mut st, id, 0, How::Gun, 40.0, 0.6, 0.0); }
        assert!(droid(&st, id).flow(&st.soc.p(id).body) > 0.0 && st.soc.wants_seeing_to(id));
        st.events.clear();
        let mut hues = vec![];
        go(&mut st, 20.0, |st| hues.extend(std::mem::take(&mut st.events).iter().filter_map(|e| if let Event::Leak { hue, amount, .. } = e { assert!(*amount > 0.0); Some(*hue) } else { None })));
        assert!(hues.len() > 4 && hues.iter().all(|h| [0x1B1612, 0xA8701C].contains(h)), "{hues:x?}");
        let quick = st.soc.p(id).gait();
        for _ in 0..200 { st.soc.p_mut(id).seep(0.5); }
        assert!(st.soc.p(id).body.wires.as_ref().is_some_and(|w| w.low == 1.0) && st.soc.p(id).gait() < quick * 0.8 && droid(&st, id).flow(&st.soc.p(id).body) == 0.0);
        // with nothing in the bag there is nothing to be done
        let by = born(&st, 1)[0];
        st.soc.p_mut(by).bag = Bag::sized(8);
        assert!(st.patch(by, id).is_err());
        for i in [RUBBER, OIL, OIL] { st.soc.p_mut(by).bag.give(i, 1); }
        let said = st.patch(by, id).expect("now there is");
        assert!(said.contains("stop the holes") && said.contains("fill it up"), "{said}");
        st.patch(by, id).expect("and the rest of it");
        assert!(!st.soc.wants_seeing_to(id) && st.patch(by, id).is_err() && st.soc.p(id).body.wires.as_ref().is_none_or(|w| w.low == 0.0));
        // nothing of that was mending
        assert!(droid(&st, id).all().any(|(_, l)| l.holes > 0));
        // and a new hole is a new hole
        hit(&mut st, id, 0, How::Gun, 40.0, 0.6, 0.0);
        assert!(st.soc.wants_seeing_to(id));
    }

    /// The world is put away in the middle of it, and taken out again: it goes on from there, and comes to the same.
    #[test]
    fn it_can_be_saved_in_the_middle() {
        let mut s = world(5);
        let id = make(&mut s, Class::Nandroid);
        let mut r = Rng::new(5);
        for _ in 0..60 {
            if droid_of(&s, id).limbs[2].is_none() { break }
            s.p_mut(id).hurt(Part::ThighL, How::Edge, 60.0, 0.0, &mut r);
        }
        s.p_mut(id).hurt(Part::Chest, How::Shock, 13.0, 0.0, &mut r);
        s.p_mut(id).hurt(Part::Chest, How::Plasma, 20.0, 0.0, &mut r);
        s.p_mut(id).bears_it(7, How::Shock, 0.5);
        let p = s.p(id);
        assert!(p.body.wires.as_ref().is_some_and(|w| w.fit > 0.0 && w.smoulder > 0.0 && w.off.len() == 1 && w.by == 7));
        let mut q: Person = serde_json::from_str(&serde_json::to_string(p).expect("written")).expect("read");
        assert_eq!(q.body.wires, p.body.wires);
        assert_eq!(parts_of(&q), parts_of(p));
        q.tick(3600.0, &mut r);
        assert!(q.body.conscious() && q.body.wires.as_ref().is_some_and(|w| w.fit == 0.0 && w.off.len() == 1));
        // and in one from before there was any of this there is none of it
        let old = serde_json::to_string(&Body::default()).expect("written");
        assert!(!old.contains("wires") && serde_json::from_str::<Body>(&old).expect("read").wires.is_none());
    }

    /// However badly it goes, something comes out, and it can be read; the same words come out whole when there is nothing wrong;
    /// and no two of the classes go wrong in quite the same way.
    #[test]
    fn a_voice_comes_to_pieces() {
        let t = "Good morning, Miss Adler. The books are in order, and I have been very careful with the ladder.";
        let mut r = Rng::new(9);
        for c in Class::ALL {
            assert_eq!(garble(t, 0.0, c, &mut r), t);
            let mut lost = 0.0;
            for i in 0..60 {
                let k = (i % 10 + 1) as f32 / 10.0;
                let v = garble(t, k, c, &mut r);
                assert!(v.chars().any(|c| c.is_alphabetic()) && v.len() < t.len() * 4 && !v.contains("  ") && !v.contains("... ..."), "{c:?} {k}: {v}");
                lost += t.split(' ').filter(|w| !v.split(' ').any(|q| q == *w)).count() as f32 / 60.0;
            }
            eprintln!("{c:?}: {}", garble(t, 0.8, c, &mut r));
            assert!(lost > 2.0 && lost < 16.0, "{c:?}: {lost}");
            for (i, l) in [TOUCHED, HELD, BACK, TURNED, TAKEN, ENOUGH, BETWEEN, THAT_SOUND, SEEN].iter().enumerate() {
                assert!(!l[c as usize].is_empty() && l[c as usize].iter().all(|q| !q.is_empty() && q.len() < 90), "{c:?} {i}");
            }
            for how in How::ALL {
                for s in Seat::ALL {
                    for _ in 0..8 {
                        let l = cried(c, how, s, &mut r);
                        assert!(!l.contains('{') && !l.is_empty(), "{l}");
                    }
                }
            }
        }
        for t in ["Oh!", "I", "No.", "", "...", "04."] {
            for _ in 0..40 {
                let v = garble(t, 1.0, Class::Nandroid, &mut r);
                assert!(v.is_empty() == t.is_empty(), "{t:?} became {v:?}");
            }
        }
        // somebody who was born has none of this
        let s = world(5);
        let p = s.people.iter().skip(20).find(|p| !p.made()).expect("somebody");
        assert_eq!(voice(t, p, &mut r), t);
    }

    /// Nothing that happens gets lost on the way: whatever the simulation tells has an arm in the bridge, whatever the bridge
    /// hands on somebody in the scripts does something about, and it is handed everything they ask it for.
    #[test]
    fn nothing_is_lost_on_the_way_to_the_screen() {
        let core = Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = |p: &str| std::fs::read_to_string(core.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
        let (stage, play, world_, sim, blaze, fx) = (read("src/life/stage.rs"), read("../bloom_godot/src/play.rs"), read("../bloom_godot/src/world.rs"), read("../bloom_godot/src/sim.rs"), read("../../../godot/scripts/blaze.gd"), read("../../../godot/scripts/fx.gd"));
        let list = stage.split("pub enum Event {").nth(1).and_then(|t| t.split("\n}").next()).expect("the events");
        let names: Vec<&str> = list.lines().map(str::trim).filter(|l| !l.starts_with("//") && !l.is_empty()).filter_map(|l| l.split(|c: char| !c.is_alphanumeric()).next()).collect();
        assert!(names.len() > 25 && names.contains(&"Leak") && names.contains(&"Rent"), "{names:?}");
        for n in &names {
            let told = |t: &str| t.contains(&format!("Event::{n} {{")) || t.contains(&format!("Event::{n}("));
            assert!(told(&play) || told(&world_) || told(&sim), "nobody passes on that something has been {n}");
        }
        let kinds: std::collections::BTreeSet<&str> = play.split("\"kind\" => \"").skip(1).filter_map(|t| t.split('"').next()).collect();
        // (the last of these is told by the windows, and that has been so for longer than there have been androids)
        for k in kinds.iter().filter(|k| names.iter().any(|n| n.eq_ignore_ascii_case(k))) {
            assert!(blaze.contains(&format!("\"{k}\":")) || fx.contains(&format!("\"{k}\":")) || *k == "died", "nobody in the scripts knows what to do about \"{k}\"");
        }
        for (k, head) in [("leak", "Event::Leak {"), ("rent", "Event::Rent {")] {
            let arm = play.split(head).nth(1).and_then(|t| t.split('\n').next()).expect("the arm");
            let given: Vec<&str> = arm.split("\" =>").filter_map(|t| t.rsplit('"').next()).collect();
            let asked = [&blaze, &fx].iter().flat_map(|t| t.split(&format!("\"{k}\":")).nth(1).map(|t| t.split("\n\t\t\"").next().unwrap_or(t).split("\n\t\t\t\"").next().unwrap_or(t).to_string())).chain((k == "rent").then(|| blaze.split("func _rent(").nth(1).and_then(|t| t.split("\nfunc ").next()).expect("it is there").to_string())).collect::<String>();
            for q in asked.split("e[\"").skip(1).filter_map(|t| t.split('"').next()) {
                assert!(given.contains(&q), "\"{k}\" is asked for its \"{q}\", and has {given:?}");
            }
        }
        // whatever is thrown there is a mixture for, and whatever a frame asks for by itself
        let mixes = read("../../../godot/scripts/blaze_mixes.gd");
        let rust = read("../bloom_godot/src/blaze.rs");
        let named = blaze.split("_toss(\"").chain(blaze.split("_keep(\"")).chain(rust.split("self.names.get(\"")).skip(1).filter_map(|t| t.split('"').next()).filter(|n| n.chars().all(|c| c.is_ascii_lowercase() || c == '_') && !n.is_empty() && !n.ends_with('_'));
        for n in named {
            assert!(mixes.contains(&format!("\t\"{n}\":")), "there is no \"{n}\"");
        }
        for s in Skin::ALL {
            for q in ["", "_gives"] {
                assert!(mixes.contains(&format!("\t\"iron_{}{q}\":", s.name())), "nothing flies off {} {q}", s.name());
            }
        }
        // and nothing red comes out of any of them
        for c in Class::ALL {
            for s in Seat::ALL {
                let h = Limb::new(c, 0, s, 1).runs();
                let (r, g, b) = (h >> 16 & 255, h >> 8 & 255, h & 255);
                assert!(r < g * 2 + 30 && r < 240 && (g + b) * 2 > r, "{c:?} {}: {h:06x}", s.name());
            }
        }
    }

    /// Whoever is made and stands on nothing, or is switched off, or is somebody's lamp, can be struck like anybody else, and it
    /// is no trouble to anybody but them.
    #[test]
    fn whoever_is_put_somewhere_can_be_struck_there() {
        let mut st = street();
        let id = put(&mut st, Class::Nandroid, 5.0);
        st.soc.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        st.refit(id);
        go(&mut st, 1.0, |_| {});
        assert!(st.get(id).is_some_and(|a| a.put));
        hit(&mut st, id, 0, How::Shock, 13.0, 0.9, 0.0);
        assert!(fit(&st, id) > 0.0);
        let mut said = 0;
        go(&mut st, 60.0, |st| said += st.events.drain(..).filter(|e| matches!(e, Event::Say { who, .. } if *who == id)).count());
        assert!(fit(&st, id) == 0.0 && st.soc.p(id).body.conscious() && said > 2, "{said}");
        // one that is off knows nothing of it
        let off = put(&mut st, Class::Basic, 9.0);
        st.soc.p_mut(off).droid.as_mut().expect("made").on = false;
        st.refit(off);
        for how in How::ALL { hit(&mut st, off, 0, how, 12.0, 0.6, 0.0); }
        go(&mut st, 5.0, |_| {});
        assert!(!droid(&st, off).on && st.soc.p(off).alive());
    }
}
