//! Whoever has been made into two wheels.
//!
//! As far as the road is concerned she is a vehicle like any other (`drive/`): she has an owner, a place where she stands, something in the basket. What only she has is here. Whose arms hold her together
//! says how fast she is, how heavy, and how much goes on behind (`Vehicle::built`). Her eyes are the lamp, and she opens them when it gets dark. She calls out instead of ringing. She pushes, if she cares to
//! for whoever rides her; and she has the brake: for whoever steps into the road before her, against somebody who has no business on her, and for good before a scrap works, which she does not pass.
//!
//! And by night she goes home. That is what every cart does (`trip.rs`), only that hers is the door of whoever gave her up, until she has liked whoever has her for five days on end. There she stands in the
//! morning, beside the step, with her face to the door; and somebody opens it.

use super::acts::UNWILLING;
use super::wares::ware;
use super::*;
use crate::civ::own::machina;
use crate::droid::Class;
use crate::life::drive::{heading, right, Make, Vehicle, Vid, Want};
use crate::life::live::{yaw_of, Focus, React};
use crate::life::plaint::Cue;
use crate::life::stage::{Noise, Plea, Stage};
use crate::life::tidings::Tone;
use crate::rng::hash01;
use crate::world::carts::Harm;
use glam::{Vec2, Vec3};

/// What it is to ride: that goes by whose arms hold it together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Built {
    /// kilograms, empty; metres a second, flat out, whoever pedals; how hard it pulls away
    pub mass: f32,
    pub top: f32,
    pub pull: f32,
    /// how many things go on behind
    pub room: usize,
    /// how far ahead the road is lit, metres
    pub lamp: f32,
}

/// What she makes of the road just now. Nobody writes that down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mind {
    /// how much she cares to, for whoever rides; how much afraid she is
    pub will: f32,
    pub fear: f32,
    /// so many seconds yet she keeps the brake on
    pub shut: f32,
    /// somebody has asked her to keep her eyes shut
    pub dim: bool,
    /// until she looks ahead again; and what there was the last time
    look: f32,
    ahead: Option<Ahead>,
    /// until when she has nothing more to say about that, in the stage's seconds
    hush: f32,
    /// metres since the last of her notes
    ticks: f32,
}
/// For what she stops.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ahead {
    /// a scrap works
    Works,
    Somebody(Id),
}

fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}
/// The brake, for something that goes so fast along itself: on, until it stands, and then held there.
fn braked(w: Want, along: f32) -> Want {
    match along {
        a if a > 0.4 => Want { go: -1.0, turn: w.turn, hold: false },
        a if a < -0.4 => Want { go: 1.0, turn: w.turn, hold: false },
        _ => Want { go: 0.0, turn: w.turn, hold: true },
    }
}

impl Vehicle {
    /// Is that one of them who are on wheels for good, and not a head on the rack of something?
    pub fn is_somebody(&self) -> bool {
        self.make == Make::Roadster
    }
    /// What it weighs, how it goes and what goes on it.
    pub fn built(&self) -> Built {
        let s = self.spec();
        let as_made = Built { mass: s.mass, top: s.top[0], pull: s.pull, room: s.cargo, lamp: 13.0 };
        if !self.is_somebody() {
            return as_made;
        }
        // (whose arms those are stands on the thing itself, as on all of them: `print_of`)
        match of_print(self.seed).map_or(Class::Basic, |o| o.0) {
            Class::Basic => Built { mass: 15.0, top: 8.6, room: 6, ..as_made },
            // she sees further, and looks where she is going
            Class::Fembot => Built { mass: 14.0, top: 9.4, room: 4, lamp: 18.0, ..as_made },
            // the lightest of them, and the first away
            Class::Nandroid => Built { mass: 13.0, top: 9.0, pull: 2.1, room: 4, ..as_made },
            Class::Labor => Built { mass: 34.0, top: 7.4, room: 16, ..as_made },
            Class::Misc => Built { mass: 17.0, top: 8.0, room: 9, ..as_made },
        }
    }
    /// How fast it goes with whoever is on it: she pushes, as much as she cares to.
    pub fn flat_out(&self) -> f32 {
        let own = self.built().top;
        if self.is_somebody() { own * (1.0 + push() * self.mind.will) } else { own }
    }
}
fn push() -> f32 {
    ware("roadster").map_or(0.25, |w| w.num("willing"))
}

// ------------------------------------------------------------------ what she says

/// Instead of a bell.
const CALLS: [[&str; 4]; 5] = [
    ["MIND YOUR BACKS.", "On your left. ON YOUR LEFT.", "One aboard. Stand aside, please.", "There is no bell. There is me."],
    ["Look up. That's it. Now to the side.", "Coming past.", "Watch your feet, I can't watch them for you.", "Behind you. No, don't turn round. Just step."],
    ["Excuse us, please!", "So sorry. Only one moment. Thank you.", "Would you mind the wheel? Thank you.", "Do look where you are going."],
    ["Move.", "Behind you.", "Heavy. Mind.", "Left."],
    ["Please stand clear of the kerb!", "Passing on the right! On the right!", "Wheels! These are wheels!", "Attention, please. It is only me."],
];
/// When somebody has stepped out before her, and it was she who stopped.
const STOPS: [[&str; 3]; 5] = [
    ["STOP. There is a person there.", "I have stopped. That was me.", "Not over them. I decline."],
    ["Did you not see them? I did.", "I've got the brake. Be glad of it.", "No. Nobody goes under these."],
    ["Oh! Oh, I beg your pardon. I had to stop.", "There was somebody. You were looking at the shops.", "Is anybody hurt? No? Then we might go on."],
    ["Whoa.", "Person.", "Not through that one."],
    ["Obstacle! It has a hat on!", "Stop at the line, and stop at people.", "Braking! Braking! Braked."],
];
/// Before a scrap works.
const NO_FURTHER: [[&str; 3]; 5] = [
    ["THIS IS AS FAR AS I GO.", "I know that chimney. No.", "Forty metres. I have measured it. No nearer."],
    ["Not that street. Any other.", "I can smell it from here. Turn round.", "You can walk the rest. You have the legs for it."],
    ["I would so much rather not. Might we go round?", "Please. It is only the one street. I ask for nothing else.", "I hear them from here. They sing, a little. Please turn round."],
    ["No.", "Not in there.", "Was there. Won't."],
    ["Not in service beyond this point.", "Route ends here. Route ends. I know where that one goes.", "Turn back. Turn back. Please turn back."],
];
/// In the morning, to somebody who has opened the door she stands at.
const AT_THE_DOOR: [[&str; 3]; 5] = [
    ["GOOD MORNING. I am back at my place.", "It is seven. You are usually up by now.", "You have painted the door. I found it all the same."],
    ["Don't scream. It's only me.", "I let you sleep. I've been out here since two.", "You look tired. Is nobody making the coffee?"],
    ["Good morning. I am outside. It is only me.", "I have brought the paper in as far as I could.", "I am not coming in. I only thought that I would stand here."],
    ["Morning.", "Home.", "Same step."],
    ["Good morning! It is the right house! It is the right house!", "The milk has come. I saw it come.", "I went by the lamps. I know all the lamps."],
];
/// Whoever signed for her has opened it.
const SIGNED_FOR_HER: [&str; 8] = [
    "No. No, that is not possible. That was signed for.",
    "Nobody said that it could find the way.",
    "Would you not look at me like that? Would you look at the wall?",
    "Somebody will come for you. Somebody has to come for you.",
    "I paid extra. I paid so that I need not see it.",
    "It is not my fault. There was a form. Everybody signs it.",
    "How long have you been standing there?",
    "You can't stay. The neighbours can see you.",
];
/// Whoever else lives there, and knew her.
const LIVED_WITH_HER: [&str; 6] = [
    "It is out there again. Somebody go and tell her that we are not in.",
    "She has got her hands folded. She always had them folded, when she waited.",
    "Do not leave her standing in the rain. I know. I know what she is.",
    "I had only just stopped listening for her.",
    "She said good morning. What does one say?",
    "Look, she has turned her face to the kitchen window.",
];

impl Stage {
    /// She says something, from where her head is.
    fn she_says(&mut self, her: Id, to: Id, text: String, loud: f32) {
        let Some(i) = self.at.get(&her).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.speak(&mut a, to, text, loud);
        self.live[i] = Some(a);
    }
    fn one_of_hers<'t>(&self, her: Id, v: &'t [&'t str]) -> &'t str {
        // (not the same one twice running, and not by anybody else's dice)
        let k = (hash01(self.soc.seed, &[her as i64, (self.time * 2.0) as i64, 0xB1C]) * v.len() as f32) as usize % v.len();
        let said = |s: &str| self.soc.p(her).words.iter().rev().take(3).any(|w| w.text == s);
        (0..v.len()).map(|i| v[(k + i) % v.len()]).find(|s| !said(s)).unwrap_or(v[k])
    }
    fn class_of(&self, her: Id) -> usize {
        self.soc.p(her).droid.as_deref().map_or(0, |d| d.class() as usize)
    }
    /// Who is in that, if they are awake to have a say in anything.
    fn her_of(&self, v: &Vehicle) -> Option<Id> {
        if !v.is_somebody() { return None }
        self.soc.soul_of(v.wrought).filter(|i| self.soc.p(*i).wakeful())
    }

    // ------------------------------------------------------------- on the road

    /// What whoever drives means to do has been said; and now she has a say in it.
    pub(in crate::life) fn she_has_a_say(&mut self, v: &mut Vehicle, dt: f32) {
        if !v.is_somebody() {
            return;
        }
        let Some(her) = self.her_of(v) else { v.mind = Mind { will: UNWILLING, ..Mind::default() }; return };
        let rider = v.crew[0];
        v.mind.shut = (v.mind.shut - dt).max(0.0);
        v.mind.look -= dt;
        if v.mind.look <= 0.0 {
            v.mind.look = 0.15;
            v.mind.will = self.soc.will(v.wrought, rider);
            let q = self.soc.p(her);
            v.mind.fear = q.mood.fear.max(q.tie(rider).map_or(0.0, |t| t.fear)).clamp(0.0, 1.0);
            v.mind.ahead = self.what_she_sees_ahead(v);
            // (her eyes are the lamp, and she opens them when it gets dark)
            let night = self.soc.clock.is_night();
            if !night { v.mind.dim = false }
            let lit = night && rider != 0 && !v.mind.dim;
            if lit != v.lit { (v.lit, v.news) = (lit, true) }
        }
        let along = flat(v.m.vel).dot(heading(v.yaw));
        // ---- the brake. (Away from it one may go, on foot and backwards)
        let on = v.want.go > 0.0 || along > 0.3;
        let why = v.mind.ahead.filter(|_| on);
        if v.mind.shut > 0.0 || why.is_some() {
            v.want = braked(v.want, along);
            if let Some(a) = v.auto.as_mut().filter(|_| why == Some(Ahead::Works)) {
                // (whoever is on her walks the rest, and is not pleased about it)
                if along.abs() < 0.4 { (a.done, a.why) = (true, "gave it up") }
            }
        }
        if let Some(w) = why.filter(|_| self.time >= v.mind.hush) {
            let k = self.class_of(her);
            let (text, hush) = match w {
                Ahead::Works => (self.one_of_hers(her, &NO_FURTHER[k]), 24.0),
                Ahead::Somebody(_) => (self.one_of_hers(her, &STOPS[k]), 9.0),
            };
            if w == Ahead::Works || along > 1.8 {
                v.mind.hush = self.time + hush;
                self.she_says(her, rider, text.to_string(), 0.7);
            }
        }
        // ---- and when she is frightened she folds her hands more firmly, and one feels it in the steering
        v.want.turn *= 1.0 - 0.38 * v.mind.fear;
        // ---- wheels that nobody pedals tick, and what they tick is hers
        let speed = v.m.speed();
        if v.want.go.abs() < 0.05 && speed > 1.0 {
            v.mind.ticks += speed * dt;
            if v.mind.ticks > 1.3 {
                v.mind.ticks = 0.0;
                self.one_of_her_notes(v.wrought, v.pos + Vec3::Y * 0.5, 0.22);
            }
        }
    }
    /// What there is before her that she stops for.
    fn what_she_sees_ahead(&self, v: &Vehicle) -> Option<Ahead> {
        let k = ware("roadster")?;
        let (p, f) = (flat(v.pos), heading(v.yaw));
        let along = flat(v.m.vel).dot(f).max(0.0);
        let far = along * along / (2.0 * v.spec().stop);
        if v.mind.will < UNWILLING {
            return None;
        }
        // ---- a scrap works
        let stops = k.num("stops");
        if self.soc.a_works_near(v.pos, stops + far + 2.0).is_some_and(|w| (w - p).dot(f) > 0.0) {
            return Some(Ahead::Works);
        }
        // ---- somebody
        if v.mind.will <= k.num("brakes") || along < 0.8 {
            return None;
        }
        let (nose, reach) = (v.spec().half().z, 0.8 + along * 0.32 + far * 1.15);
        self.near(v.pos, nose + reach + 1.5).filter(|s| !s.kept && !v.crew.contains(&s.id) && self.soul_on(v) != Some(s.id) && (s.pos.y - v.pos.y).abs() < 1.6 && self.get(s.id).is_none_or(|a| a.ride.is_none())).find_map(|s| {
            let d = flat(s.pos) - p;
            let (x, z) = (d.dot(right(f)), d.dot(f));
            // (where they are now, and where they will be by the time that she is there)
            let then = x + flat(s.vel).dot(right(f)) * (z / along).clamp(0.0, 1.6);
            let wide = 0.22 + s.wide + 0.18;
            (z > 0.2 && z < nose + reach && (x.abs() < wide || then.abs() < wide)).then_some(Ahead::Somebody(s.id))
        })
    }
    fn soul_on(&self, v: &Vehicle) -> Option<Id> {
        self.soc.soul_of(v.wrought)
    }

    /// She calls out, where others have a bell. False, if there is nobody who could.
    pub(in crate::life) fn she_calls_out(&mut self, v: &mut Vehicle) -> bool {
        let Some(her) = self.her_of(v) else { return false };
        let at = v.pos + Vec3::Y;
        let text = self.one_of_hers(her, &CALLS[self.class_of(her)]).to_string();
        self.noises.push(Noise { at, loud: 16.0, by: v.crew[0], dire: false, plea: Plea::None });
        self.she_says(her, 0, text, 0.9);
        true
    }
    /// Whoever rides her wants it dark, or light again. What there is to say about it.
    pub(in crate::life) fn she_shuts_her_eyes(&mut self, id: Vid) -> Option<&'static str> {
        let v = self.soc.fleet.get(id)?;
        if self.her_of(v).is_none() { return Some("Nobody opens them.") }
        let night = self.soc.clock.is_night();
        let v = self.soc.fleet.get_mut(id)?;
        if !night { return Some("It is light enough. She has them open all the same.") }
        v.mind.dim = !v.mind.dim;
        v.mind.look = 0.0;
        Some(if v.mind.dim { "She shuts her eyes, and rides on by ear." } else { "She opens her eyes." })
    }

    /// Somebody has got on. She knows who may, and says so; and whoever may not finds the brake on.
    pub(in crate::life) fn somebody_gets_on(&mut self, id: Vid, who: Id, stranger: bool) {
        let Some(v) = self.soc.fleet.get(id) else { return };
        let Some(her) = self.her_of(v) else { return };
        let (no, k) = (v.wrought, ware("roadster").expect("there is one"));
        // (whom she likes well enough may have her from anybody)
        if stranger && self.soc.will(no, who) < 0.75 {
            let now = self.soc.clock.t;
            {
                let t = self.soc.p_mut(her).tie_mut(who, now);
                (t.like, t.fear) = ((t.like - 0.12).max(-1.0), (t.fear + 0.10).min(1.0));
            }
            if let Some(v) = self.soc.fleet.get_mut(id) { v.mind.shut = k.num("holds") }
            let at = self.get(her).map_or(self.you.pos, |a| a.pos);
            let text = if self.unsaid.told(her ^ 0x51DE_0000, self.time, 40.0) { k.says[3] } else { words::TAKEN[(whereis::chance(self.soc.seed, no, now, 0x57A) * words::TAKEN.len() as f32) as usize % words::TAKEN.len()] };
            self.noises.push(Noise { at: at + Vec3::Y, loud: 18.0, by: her, dire: false, plea: Plea::Help });
            self.she_says(her, who, text.to_string(), 0.95);
            return;
        }
        // (a hand on the bars is as good as a word)
        self.soc.a_word_for(no);
        self.soc.is_used(no, who);
        let by = self.soc.page(no).map_or(0, |w| w.by);
        let known = self.soc.p(her).tie(who).is_some_and(|t| t.known > 0.05);
        let now = self.soc.clock.t;
        self.soc.p_mut(her).tie_mut(who, now).known += if known { 0.004 } else { 0.04 };
        let cue = if who == by && by != 0 && self.unsaid.told(her ^ 0x51DF_0000, self.time, 3600.0) { Some(Cue::Named) } else if !known { Some(Cue::Handed) } else { (whereis::chance(self.soc.seed, no, now, 0x57B) < 0.55).then_some(Cue::Ridden) };
        if let Some(c) = cue { self.cues(her, c, who) }
    }

    /// Something has been run into, that fast. She is part of it, and goes nowhere; but it costs her what a fall would.
    pub(in crate::life) fn it_goes_through_her(&mut self, v: &Vehicle, speed: f32) {
        let least = ware("roadster").map_or(4.0, |w| w.num("knock"));
        let Some(her) = self.soc.soul_of(v.wrought).filter(|_| v.is_somebody() && speed >= least) else { return };
        let f = heading(v.yaw);
        let from = Vec3::new(-f.x, 0.0, -f.y);
        let at = self.get(her).map_or(v.pos + Vec3::Y, |a| a.pos);
        self.is_knocked_where_it_is(her, v.crew[0], at, from, speed);
    }

    /// It has been broken up, with a hammer. Whoever was in it is a head that lies there, and beside it lies what was hers of the rest.
    pub(in crate::life) fn is_broken_out_of(&mut self, v: &Vehicle) {
        if !v.is_somebody() { return }
        let at = v.pos + Vec3::Y * 0.8;
        let Some(w) = self.soc.page_is_closed(v.wrought) else { return };
        for l in w.parts.iter().filter(|l| l.seat.arm()) {
            self.drop_at(Stack::part(crate::droid::Lump::from(*l)), at, Vec3::new(0.6 * l.seat.side(), 1.6, 0.0));
        }
        if w.who == 0 || !self.soc.p(w.who).alive() { return }
        if let Some(d) = self.soc.p_mut(w.who).droid.as_deref_mut() {
            (d.torso, d.limbs, d.into) = (None, [None; 4], None);
        }
        self.put_android(w.who, Berth::Free, at);
        self.cues(w.who, Cue::Dropped, PLAYER);
    }

    // ------------------------------------------------------------- by night, and in the morning

    /// At the turn of the day: whoever has been made into wheels goes where she would rather be. Nobody sees her go: as long as the player might, she waits.
    pub(super) fn they_go_home(&mut self) {
        let nos: Vec<u32> = self.soc.wrought.values().filter(|w| w.who != 0 && w.kind == "roadster").map(|w| w.no).collect();
        for no in nos {
            self.soc.a_day_with_her(no);
            if !self.unsaid.goes_home.contains(&no) { self.unsaid.goes_home.push(no) }
        }
    }
    /// Now and then until the morning: is there somebody who has not gone yet, and would not be seen? `slept`: whoever plays has had their eyes shut meanwhile.
    pub(super) fn they_slip_away(&mut self, slept: bool) {
        if self.unsaid.goes_home.is_empty() {
            return;
        }
        let hour = self.soc.clock.hour();
        if !slept && (6.0..22.0).contains(&hour) {
            self.unsaid.goes_home.clear();
            return;
        }
        let here = self.you.pos;
        let mut left = vec![];
        for no in std::mem::take(&mut self.unsaid.goes_home) {
            let Some((id, at, owner, crew)) = self.soc.fleet.all.values().find(|v| v.wrought == no && v.is_somebody()).map(|v| (v.id, v.pos, v.owner, v.crew != [0; 6])) else { continue };
            let Some((to, yaw)) = self.soc.where_she_leans(no) else { continue };
            if (to - at).length() < 4.0 { continue }
            let near = |p: Vec3| self.you.here && (p - here).length() < 60.0;
            if crew || self.soc.fleet.trips.values().any(|t| t.id == id) || !slept && (near(at) || near(to)) {
                left.push(no);
                continue;
            }
            self.unyard(id);
            if let Some(v) = self.soc.fleet.get_mut(id) {
                let far = (to - v.pos).length();
                v.arrive(far * 1.3);
                (v.pos, v.yaw, v.down, v.thief, v.placed) = (to, yaw, false, 0, false);
            }
            let by = self.soc.page(no).map_or(0, |w| w.by);
            if owner == PLAYER && by != 0 {
                let name = self.soc.soul_of(no).map_or(String::new(), |w| self.soc.p(w).given.clone());
                self.toast(Tone::Word, format!("{name} is not where you left her. There is a door that she knows better than yours."));
            }
        }
        self.unsaid.goes_home = left;
    }
    /// Somebody opens a door, and there she stands. She says good morning; and they say what one says then.
    pub(super) fn she_stands_at_the_door(&mut self) {
        let hour = self.soc.clock.hour();
        if !(4.5..12.0).contains(&hour) {
            return;
        }
        let there: Vec<(u32, Id, Id, Vec3)> = self.soc.fleet.near.iter().filter_map(|i| self.soc.fleet.get(*i)).filter(|v| v.is_somebody() && v.placed && !v.down && v.crew == [0; 6]).filter_map(|v| Some((v.wrought, self.her_of(v)?, self.soc.page(v.wrought)?.by, v.pos))).collect();
        for (no, her, by, at) in there {
            let Some(l) = self.soc.p(by).home.filter(|_| by != 0).map(|h| (h.town, h.lot)) else { continue };
            if (Vec3::from(self.soc.entry(l)) - at).length() > 5.0 { continue }
            let lives = |s: &Stage, i: Id| i == by || s.soc.p(i).home.is_some_and(|h| (h.town, h.lot) == l);
            let who = self.live.iter().flatten().filter(|a| a.id != her && !self.soc.too_young(a.id) && a.react.is_none() && !a.busy_with_you && a.chat.is_none() && !a.anchored && (a.pos - at).length() < 4.2 && lives(self, a.id)).map(|a| a.id).min_by_key(|i| (*i != by, *i));
            let Some(who) = who.filter(|i| self.unsaid.told(*i ^ 0x7D00_0000, self.time, 1200.0)) else { continue };
            let (now, k) = (self.time, self.class_of(her));
            let text = self.one_of_hers(her, &AT_THE_DOOR[k]).to_string();
            self.she_says(her, who, text, 0.55);
            let v: &[&str] = if who == by { &SIGNED_FOR_HER } else { &LIVED_WITH_HER };
            let says = v[(whereis::chance(self.soc.seed, no, self.soc.clock.t, who as i64) * v.len() as f32) as usize % v.len()].to_string();
            let eye = at + Vec3::Y * 1.1;
            if let Some(a) = self.get_mut(who) {
                a.halt();
                a.react = React::Gawk { at: eye, who: her, t: 7.0 };
                a.focus = Focus { at: eye, who: her, pull: 1.6, until: now + 7.0 };
                a.feel("surprise", 0.7);
                a.feel(if who == by { "fear" } else { "sadness" }, 0.5);
            }
            self.unsaid.says.push((now + 3.4, who, her, says, 0.6));
            return;
        }
    }
    /// What somebody was going to say in a moment is said now.
    pub(super) fn it_is_answered(&mut self) {
        let now = self.time;
        while let Some(i) = self.unsaid.says.iter().position(|s| s.0 <= now) {
            let (_, who, to, text, loud) = self.unsaid.says.swap_remove(i);
            if !self.soc.p(who).body.conscious() { continue }
            // (whoever is in something that is carried is nowhere to be seen, and is heard all the same)
            let inside = self.soc.p(who).droid.as_deref().and_then(|d| if let Berth::Wrought(no) = d.berth { Some(no) } else { None });
            match inside.and_then(|no| self.where_is_it(no)) { Some((at, by)) => self.is_heard(who, by, at, text, loud), None => self.she_says(who, to, text, loud) }
        }
    }
}

impl Society {
    /// The nearest bit of the ground of a scrap works, if there is one within so far.
    pub fn a_works_near(&self, at: Vec3, far: f32) -> Option<Vec2> {
        let t = self.land.town_at(at.x.floor() as i32, at.z.floor() as i32)?;
        t.lots.iter().enumerate().filter(|(i, l)| machina::unmakes(l.order.arch) && self.land.stands((t.place, *i as u16))).map(|(_, l)| {
            let (w, d) = l.stand.span();
            Vec2::new(at.x.clamp(l.stand.x as f32, (l.stand.x + w) as f32), at.z.clamp(l.stand.z as f32, (l.stand.z + d) as f32))
        }).map(|p| ((p - flat(at)).length(), p)).filter(|q| q.0 < far).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
    }

    /// Where she would rather be in the morning than where whoever has her leaves her, and which way she faces there; nothing, if that is the same to her. It is the door of whoever gave her up, as long as they
    /// live, and as long as she has not liked whoever has her for five days on end.
    pub fn where_she_leans(&self, no: u32) -> Option<(Vec3, f32)> {
        let w = self.page(no).filter(|w| w.who != 0 && self.p(w.who).wakeful())?;
        let days = (w.fond > 0.0).then(|| (self.clock.t - w.fond) / DAY);
        if days.is_some_and(|d| d >= w.ware().num("days") as f64) || w.by == 0 || w.by == self.holder(w.who) || !self.p(w.by).alive() {
            return None;
        }
        let h = self.p(w.by).home?;
        self.beside_the_door((h.town, h.lot), no)
    }
    /// Beside the step of a house, along its wall, and facing the door.
    fn beside_the_door(&self, l: Place, no: u32) -> Option<(Vec3, f32)> {
        let lot = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize).filter(|_| self.land.stands(l))?;
        let (ex, ez) = lot.stand.uncell(lot.entry[0], lot.entry[2]);
        let side = if hash01(self.seed, &[no as i64, 0x5D00]) < 0.5 { -1.0 } else { 1.0 };
        let at = |x: f32| { let (x, z) = lot.stand.point(ex as f32 + 0.5 + x, ez as f32 + 0.5); Vec3::new(x, lot.entry[1] as f32, z) };
        let (p, door) = (at(side * 1.60), at(0.0));
        Some((p, yaw_of(door - p)))
    }

    /// A day with whoever has her: whether she likes them is written down, and since when. Of townspeople, who have a word for whatever they have in the house, some more and some less, she gets to think accordingly.
    pub(super) fn a_day_with_her(&mut self, no: u32) {
        let Some(w) = self.page(no) else { return };
        let (who, likes) = (w.who, w.ware().num("likes"));
        let owner = self.holder(who);
        if owner == 0 || owner == who { return }
        let now = self.clock.t;
        if owner > PLAYER && self.p(owner).alive() {
            let kind = self.p(owner).nature().temper.empathy;
            let t = self.p_mut(who).tie_mut(owner, now);
            t.known = (t.known + 0.05).min(1.0);
            t.like = (t.like + 0.035 + 0.05 * kind).clamp(-1.0, 0.85);
        }
        let fond = self.p(who).tie(owner).is_some_and(|t| t.like > likes);
        if let Some(w) = self.page_mut(no) {
            w.fond = if !fond { 0.0 } else if w.fond > 0.0 { w.fond } else { now };
        }
    }
    /// In the course of the morning townspeople fetch theirs from the door where she has stood, and put her where she belongs: she is a bicycle, and there is work to be done.
    pub(super) fn they_fetch_theirs(&mut self) {
        if !(8.0..20.0).contains(&self.clock.hour()) {
            return;
        }
        let v: Vec<(Vid, u32)> = self.fleet.all.values().filter(|v| v.is_somebody() && v.owner > PLAYER && v.crew == [0; 6] && (v.pos - v.spot.0).length() > 6.0).map(|v| (v.id, v.wrought)).collect();
        for (id, no) in v {
            let at_the_door = self.where_she_leans(no).is_some_and(|(p, _)| self.fleet.get(id).is_some_and(|v| (v.pos - p).length() < 14.0));
            if !at_the_door || self.fleet.watched(id) || self.fleet.trips.values().any(|t| t.id == id) { continue }
            if let Some(v) = self.fleet.get_mut(id) {
                let far = (v.pos - v.spot.0).length();
                v.arrive(far);
                (v.pos, v.yaw) = v.spot;
            }
        }
    }

    /// She stands there, on two wheels: what a page about a roadster is when it is out in the world. Whose it is; and where.
    pub fn a_roadster(&mut self, no: u32, to: Id, at: Vec3, yaw: f32) -> Option<Vid> {
        let w = self.page(no).filter(|w| w.kind == "roadster")?;
        let (print, steel) = (w.head.as_ref().or(w.parts.first()).map_or(0, print_of), w.steel);
        if let Some(v) = self.fleet.all.values().find(|v| v.wrought == no) { return Some(v.id) }
        let id = self.fleet.number();
        let culture = if steel { crate::civ::style::KURO } else { crate::civ::style::METRO };
        let mut v = Vehicle::new(id, Make::Roadster, culture, 3, print, at, yaw);
        (v.wrought, v.owner, v.harm, v.dirt, v.touched) = (no, to, Harm::default(), 0.0, true);
        v.spot = (at, yaw);
        self.fleet.put(v);
        let f = whereis::Found { no, item: 0, is: whereis::Where::Wheels(id), at: at.into(), whom: to };
        self.has_been_seen(&f, to);
        Some(id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// What is said on the road, before a works and at a door in the morning is none of it too long, none of it said by two, and nobody is called a machine.
    #[test]
    fn nobody_on_the_road_says_what_somebody_else_says() {
        let mut seen = std::collections::HashSet::new();
        let v = CALLS.iter().flatten().chain(STOPS.iter().flatten()).chain(NO_FURTHER.iter().flatten()).chain(AT_THE_DOOR.iter().flatten()).chain(&SIGNED_FOR_HER).chain(&LIVED_WITH_HER);
        let mut n = 0;
        for l in v {
            assert!(l.chars().count() < 130 && l.ends_with(['.', '!', '?']) && !l.contains(['{', '}']) && !l.to_lowercase().contains("machine"), "{l:?}");
            assert!(seen.insert(*l), "said twice: {l:?}");
            n += 1;
        }
        assert_eq!(n, 20 + 15 * 3 + 14);
    }
    #[test]
    fn a_brake_is_a_brake_whichever_way_it_goes() {
        let w = Want { go: 1.0, turn: 0.4, hold: false };
        assert_eq!(braked(w, 6.0), Want { go: -1.0, turn: 0.4, hold: false });
        assert_eq!(braked(w, -2.0).go, 1.0);
        assert!(braked(w, 0.1).hold && braked(w, 0.1).go == 0.0);
    }
}
