//! What they need, what wears them, and what each of them does that no other does.
//!
//! None of it goes on where nobody is: out of sight whoever is in a thing costs the night's look and nothing else, and the hours are reckoned in one go when somebody comes near again. In
//! sight they look about twice a second, eight of them at the most, and one at a time says something.

use super::wares::{Does, Way};
use super::*;
use crate::life::hands::Then;
use crate::life::item::{CELL, HAND_LANTERN, OIL, WEAR0, WIRE};
use crate::life::person::Voice;
use crate::life::plaint::Cue;
use crate::life::stage::{Event, Noise, Plea, Stage};
use glam::Vec3;
use rustc_hash::FxHashMap;

/// So many times something is used before it is worth a grade less.
pub const WEARS: u32 = 300;
/// Oil once in so many days, or one hears it.
pub const OILED: f64 = 10.0 * DAY;
/// Below this whoever is in it does what the iron does, and no more.
pub const UNWILLING: f32 = 0.2;

/// A light that somebody has with them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub no: u32,
    pub by: Id,
    pub at: Vec3,
    /// how far it reaches, metres
    pub far: f32,
}
impl Lit {
    /// How light it is there, 0 to 1: as by day as far as it reaches, and then not at all.
    pub fn at_that(&self, q: Vec3) -> f32 {
        ((self.far - (q - self.at).length()) / (0.25 * self.far).max(0.1)).clamp(0.0, 1.0)
    }
}

/// What the stage keeps in mind about them from one step to the next, and does not write down.
#[derive(Clone, Debug, Default)]
pub struct Unsaid {
    /// what somebody is about to say, by the number of what they are in: why, to whom, and until when it is worth saying
    pub(super) due: FxHashMap<u32, (Option<Cue>, Id, f64)>,
    /// until when nobody says anything of their own accord, in the stage's seconds
    pub(super) hush: f32,
    /// whom one has been told of, and when; and who has been behind one, for how long
    pub(super) spoken: FxHashMap<Id, f32>,
    pub(super) behind: FxHashMap<Id, f32>,
    /// what is said a little late, because she does not care to: when, by the number of what she is in, and what
    pub(super) late: Vec<(f32, u32, String)>,
    /// who is shown on the compass, and until when
    pub(super) marks: Vec<(Id, f32)>,
    /// when somebody next knocks in a chest; and the clock, the last time that anybody looked at it
    pub(super) knocks: f32,
    pub(super) clock: f64,
    /// how whoever has it had it when anybody last looked, and how often it had been used by then
    how: FxHashMap<u32, (Kept, u32)>,
    /// who is calling out because she has been taken from somebody, and until when
    cries: Vec<(u32, f32)>,
    /// on what the player's hand lies, and for how long
    pub(super) laid: (u32, f32),
}
/// Where whoever has one of them has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept { Away, Hand, Worn, Lying }
impl Unsaid {
    /// Has nobody spoken of that one for so long? From now on somebody has.
    pub(super) fn told(&mut self, who: Id, now: f32, secs: f32) -> bool {
        if self.spoken.get(&who).is_some_and(|t| now - *t < secs && now >= *t) { return false }
        if self.spoken.len() > 200 { self.spoken.retain(|_, t| now - *t < 200.0) }
        self.spoken.insert(who, now);
        true
    }
}

impl Society {
    /// It has been used once more, by somebody. It costs it a grade every three hundred times; and one of the days of whoever is in it.
    pub fn is_used(&mut self, no: u32, by: Id) -> bool {
        let Some(w) = self.page_mut(no) else { return false };
        w.uses = w.uses.saturating_add(1);
        if w.uses % WEARS != 0 || w.grade <= 1 {
            return false;
        }
        w.loses_a_grade();
        self.shows_its_grade(no, by);
        true
    }
    /// What is written on the page is to be seen on the thing.
    pub(in crate::life) fn shows_its_grade(&mut self, no: u32, by: Id) {
        let Some(s) = self.page(no).map(|w| scales(w.grade)) else { return };
        let Some(q) = self.people.get_mut(by as usize) else { return };
        for x in q.bag.slots.iter_mut().flatten().chain(&mut q.hand).filter(|x| x.no() == no) {
            x.q = s.q;
            if let Some(p) = &mut x.piece { p.worn = (s.q - 1) * 21; }
            if let Some(g) = &mut x.wear { g.quality = s.q; }
        }
        q.wear.items.iter_mut().filter(|g| g.wrought == no).for_each(|g| g.quality = s.q);
    }
    /// Does one hear it, for want of oil?
    pub fn squeaks(&self, no: u32) -> bool {
        self.page(no).is_some_and(|w| self.clock.t - w.oil > OILED)
    }
    pub fn is_oiled(&mut self, no: u32) {
        let now = self.clock.t;
        if let Some(w) = self.page_mut(no) {
            w.oil = now;
        }
    }
    /// At any bench, with wire and with oil: a grade better, and a staple in it. What there is to say about it; or what there is wanting.
    pub fn is_mended_at_a_bench(&mut self, no: u32, by: Id) -> Result<String, String> {
        let Some(w) = self.page(no) else { return Err("There is nothing there to mend.".into()) };
        let name = w.ware().name;
        if w.grade >= 5 {
            return Err(format!("There is nothing wrong with the {name}."));
        }
        if self.p(by).bag.count(WIRE) == 0 || self.p(by).bag.count(OIL) == 0 {
            return Err("It wants wire and oil.".into());
        }
        let q = self.p_mut(by);
        q.bag.take(WIRE, 1);
        q.bag.take(OIL, 1);
        let now = self.clock.t;
        let w = self.page_mut(no).expect("just looked");
        (w.grade, w.mended, w.oil, w.uses) = (w.grade + 1, w.mended.saturating_add(1), now, w.uses / WEARS * WEARS);
        self.shows_its_grade(no, by);
        self.a_word_for(no);
        Ok(format!("You put a staple in the {name}, and oil it. It is as good as it was a while ago."))
    }
    /// A full cell in it. They come round, if they had gone dark for want of one.
    pub fn is_given_a_cell(&mut self, no: u32, by: Id) -> bool {
        let Some(who) = self.soul_of(no) else { return false };
        if self.p_mut(by).bag.take(CELL, 1) == 0 {
            return false;
        }
        self.wake(who, by);
        self.a_word_for(no);
        true
    }
    /// It is melted, that very second, with whoever is in it: and the page says who brought it.
    pub fn is_melted_with_them(&mut self, no: u32, by: Id) -> Option<Id> {
        let w = self.page_is_closed(no)?;
        if w.who != 0 {
            let now = self.clock.t;
            self.p_mut(w.who).note(now, "It was warm, and then it was light.", 0.9, vec![]);
            self.is_over_with(w.who, by);
        }
        Some(w.who)
    }
    fn is_over_with(&mut self, id: Id, by: Id) {
        if self.p(id).alive() {
            self.die(id, "the fire", by);
        }
    }
}

impl Stage {
    /// Somebody else has it than had it a moment ago.
    pub(super) fn has_changed_hands(&mut self, no: u32, who: Id, from: Id, to: Id) {
        if who == 0 || !self.soc.p(who).wakeful() {
            return;
        }
        let now = self.soc.clock.t;
        // (not theirs, and nobody has given it to them: she calls out, for eight seconds, and says so)
        if self.taken_from(who, to).is_some() {
            self.unsaid.cries.push((no, self.time + 8.0));
            let text = words::TAKEN[(whereis::chance(self.soc.seed, no, now, 0x7A4E) * words::TAKEN.len() as f32) as usize % words::TAKEN.len()];
            let at = self.where_is_it(no).map_or(self.you.pos, |q| q.0);
            self.is_heard(who, to, at, text.to_string(), 0.9);
            return;
        }
        let by = self.soc.page(no).map_or(0, |w| w.by);
        // (whoever gave them up, and has them in their hand now for the first time)
        let known = self.soc.p(who).tie(to).is_some_and(|t| t.known > 0.05);
        // (and out of the hands of somebody she has been with for a while: then she is lent, as far as she can tell)
        let from_a_friend = from != 0 && from != who && self.soc.p(who).tie(from).is_some_and(|t| t.known > 0.3);
        let why = Some(if to == by && by != 0 && from != by { Cue::Named } else if from_a_friend { Cue::Lent } else { Cue::Handed });
        self.soc.p_mut(who).tie_mut(to, now).known += if known { 0.0 } else { 0.02 };
        self.unsaid.due.insert(no, (why, to, now + 30.0));
    }

    /// Whose she is, if that is not whoever has her, and they are somebody who can still be called.
    fn taken_from(&self, who: Id, by: Id) -> Option<Id> {
        let own = self.soc.p(who).droid.as_deref().map_or(0, |d| d.owner);
        (own != 0 && by != 0 && own != by && own != who && self.soc.people.get(own as usize).is_some_and(|q| q.alive()) && !self.soc.too_young(own)).then_some(own)
    }
    fn how_they_have_it(&self, no: u32, by: Id) -> Kept {
        if by == 0 { return Kept::Lying }
        let q = self.soc.p(by);
        if q.wear.items.iter().any(|g| g.wrought == no) { return Kept::Worn }
        let out = if by == PLAYER {
            q.bag.slots.get(self.you.slot).and_then(|s| s.as_ref()).is_some_and(|s| s.no() == no)
        } else {
            self.get(by).is_some_and(|a| q.bag.iter().chain(q.hand.iter()).any(|s| s.no() == no && a.hold.contains(&s.id)))
        };
        if out { Kept::Hand } else { Kept::Away }
    }
    /// She says something, wherever she is: out of one's own hand or bag there is nobody to be seen who says it.
    pub(super) fn is_heard(&mut self, who: Id, by: Id, at: Vec3, text: String, loud: f32) {
        self.unsaid.hush = 3.4 + text.chars().count() as f32 * 0.052;
        if by == PLAYER {
            let now = self.soc.clock.t;
            self.soc.p_mut(who).keep_word(now, Voice::Them, text.clone());
            self.events.push(Event::Call { whose: who, at: at + Vec3::Y * 1.1, text, loud });
        } else {
            self.speak_from(who, by, at + Vec3::Y * 1.1, text, loud);
        }
    }
    /// What has been done with it since anybody last looked is an occasion to say something; and so is somebody there whom she had lived with.
    fn notices(&mut self, no: u32, who: Id, by: Id, at: Vec3) {
        let (is, uses) = (self.how_they_have_it(no, by), self.soc.page(no).map_or(0, |w| w.uses));
        let (was, had) = self.unsaid.how.insert(no, (is, uses)).unwrap_or((is, uses));
        let now = self.soc.clock.t;
        let seed = self.soc.seed;
        let p = |k: i64| whereis::chance(seed, no, now, k);
        let mut why = match (was, is) {
            (a, Kept::Worn) if a != Kept::Worn => Some((Cue::Worn, by)),
            (Kept::Hand, Kept::Away) if p(0x71) < 0.3 => Some((Cue::PutAway, by)),
            _ if uses > had && p(0x72) < 0.12 => Some((Cue::Used, by)),
            _ => None,
        };
        if why.is_none() && matches!(is, Kept::Hand | Kept::Worn) {
            let her = self.soc.p(who);
            let old = self.live.iter().flatten().filter(|a| a.id != by && (a.pos - at).length() < 9.0).find(|a| her.tie(a.id).is_some_and(|t| t.known > 0.45)).map(|a| a.id);
            why = old.filter(|i| !self.soc.too_young(*i) && self.unsaid.told(*i ^ 0x4B1D_0000, self.time, 900.0)).map(|i| (Cue::Kin, i));
        }
        if let Some((c, to)) = why { self.unsaid.due.entry(no).or_insert((Some(c), to, now + 15.0)); }
    }
    /// Whoever has been taken from somebody, and sees them there, calls them by their name, once a minute; unless she would rather stay where she is.
    fn calls_for_whose_she_is(&mut self, no: u32, who: Id, by: Id, at: Vec3) -> Option<String> {
        let own = self.taken_from(who, by)?;
        if !matches!(self.how_they_have_it(no, by), Kept::Hand | Kept::Worn) || (self.get(own)?.pos - at).length() > 12.0 {
            return None;
        }
        let like = |i: Id| self.soc.p(who).tie(i).map_or(0.0, |t| t.like);
        if like(by) > like(own) + 0.2 || !self.unsaid.told(u32::MAX - no, self.time, 60.0) {
            return None;
        }
        self.noises.push(Noise { at: at + Vec3::Y, loud: 14.0, by: who, dire: false, plea: Plea::Help });
        let (whose, own) = (self.soc.p(own).given.clone(), self.soc.p(who).given.clone());
        Some(match (whereis::chance(self.soc.seed, no, self.soc.clock.t, 0x0E11) * 3.0) as u8 {
            0 => format!("{whose}! Here! It is {own}!"),
            1 => format!("There is {whose}. {whose}! They have got me, over here!"),
            _ => format!("{whose}! It is me. I did not go by myself."),
        })
    }

    /// One step of all of those near by who are awake in something: the lights that are carried, and one at a time has something to say.
    pub(super) fn they_go_on(&mut self, dt: f32, turn: u32) {
        self.unsaid.hush -= dt;
        if turn % 10 != 3 {
            return;
        }
        // (what they do is one thing, and what they say is another)
        self.they_see_to_it(0.5);
        self.carried_lights = self.lights_there_are();
        if let Some(i) = self.unsaid.late.iter().position(|l| l.0 <= self.time) {
            let (_, no, text) = self.unsaid.late.swap_remove(i);
            self.says_in_ones_ear(no, text, 0.3);
        }
        // ---- whoever has just been taken from somebody calls out
        let time = self.time;
        self.unsaid.cries.retain(|c| c.1 > time);
        for no in self.unsaid.cries.iter().map(|c| c.0).collect::<Vec<_>>() {
            if let (Some((at, _)), Some(who)) = (self.where_is_it(no), self.soc.soul_of(no)) { self.noises.push(Noise { at: at + Vec3::Y, loud: 16.0, by: who, dire: false, plea: Plea::Help }) }
        }
        // ---- whoever is within earshot
        let here = self.you.pos;
        let mut v: Vec<(f32, u32, Id, Id, Vec3)> = vec![];
        for w in self.soc.wrought.values().filter(|w| w.who != 0 && matches!(w.ware().way, Way::Awake | Way::Fixture)) {
            let by = w.last.1;
            let at = if by == PLAYER { here } else if let Some(a) = self.get(by) { a.pos } else { Vec3::from(w.last.0) };
            let d = (at - here).length();
            if d < 12.0 && self.soc.p(w.who).wakeful() && self.soc.p(w.who).droid.as_deref().is_some_and(|b| b.berth == Berth::Wrought(w.no)) {
                v.push((d, w.no, w.who, by, at));
            }
        }
        if v.is_empty() {
            return;
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        v.truncate(8);
        for (_, no, who, by, at) in v.iter().copied() { self.notices(no, who, by, at) }
        if self.unsaid.hush > 0.0 || self.you.in_talk {
            return;
        }
        if let Some((no, who, by, at, text)) = v.iter().copied().find_map(|(_, no, who, by, at)| self.calls_for_whose_she_is(no, who, by, at).map(|t| (no, who, by, at, t))) {
            self.is_heard(who, by, at, text, 0.9);
            return;
        }
        let now = self.soc.clock.t;
        self.unsaid.due.retain(|_, d| d.2 > now);
        for (_, no, who, by, at) in v {
            let due = self.unsaid.due.get(&no).copied();
            let p = whereis::chance(self.soc.seed, no, self.soc.clock.t, 0x5A1D);
            // (of their own accord hardly ever, and the less the longer nobody has answered)
            let will = self.soc.will(no, by);
            let (why, to) = match due {
                Some((why, to, _)) => (why, to),
                None if p < 0.006 * (0.3 + will) && self.soc.page(no).is_some_and(|w| w.hush < now) => (None, by),
                None => continue,
            };
            self.unsaid.due.remove(&no);
            if will < UNWILLING && why != Some(Cue::Named) {
                continue;
            }
            let Some(text) = self.soc.what_it_says(no, why, to) else { continue };
            self.is_heard(who, by, at, text, if by == PLAYER { 0.45 } else { 0.4 });
            break;
        }
    }

    /// How many grades better a bench is for whoever is clamped to the back of it: one, and two if their hands were any good.
    pub(in crate::life) fn lent_a_hand(&self, c: (i32, i32, i32)) -> u8 {
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.9, c.2 as f32 + 0.5);
        let Some(h) = self.whoever_stands_by(at, PLAYER, Does::Bench).filter(|h| h.will >= UNWILLING) else { return 0 };
        let deft = self.soc.page(h.no).and_then(|w| w.parts.iter().map(|l| l.model().can.deft).reduce(f32::max)).unwrap_or(0.0);
        1 + (deft > wares::ware("journeyman").map_or(f32::MAX, |w| w.num("deft"))) as u8
    }
    /// Has the player an umbrella open over them?
    pub fn under_a_brolly(&self) -> bool {
        self.brolly_in_hand().is_some_and(|b| b.1) && !self.soc.too_young(PLAYER)
    }
    /// How much there is left to be afraid of in the dark for whoever has a light in their hand with somebody in it: 1, without.
    pub(in crate::life) fn not_alone_in_the_dark(&self, town: bool) -> f32 {
        let Some(l) = self.carried_lights.iter().find(|l| l.by == PLAYER) else { return 1.0 };
        let Some(w) = self.soc.page(l.no) else { return 1.0 };
        w.ware().num(if town { "town" } else { "outside" })
    }

    /// With a thumb that has been filed thin: it goes by how deft that hand was, and it never snaps.
    pub(in crate::life) fn a_thumb_in_the_lock(&mut self, c: (i32, i32, i32), at: Vec3, h: super::helps::Help) -> Then {
        let ok = self.rng.chance(h.much);
        self.me().practise(crate::life::item::Skill::Stealth, 0.6);
        self.events.push(Event::Sound { name: "click", at, loud: 0.5 });
        self.soc.is_used(h.no, PLAYER);
        if !ok {
            return Then::Say("The thumb goes round once more, and finds nothing.".into());
        }
        crate::life::space::latch(&self.store, c.0, c.1, c.2, false);
        let o = self.landlord(c.0, c.2);
        if o != 0 {
            self.caught(o, 3.0);
        }
        Then::Say("It gives.".into())
    }

    /// The lamps that are open in somebody's hand, near by.
    fn lights_there_are(&self) -> Vec<Lit> {
        let mut out = vec![];
        let mut add = |id: Id, at: Vec3, s: Option<&Stack>| if let Some(s) = s.filter(|s| s.id == HAND_LANTERN && s.wrought != 0) {
            let far = self.soc.shines(s.wrought);
            if far > 0.0 { out.push(Lit { no: s.wrought, by: id, at, far }) }
        };
        if self.you.here {
            add(PLAYER, self.you.pos + Vec3::Y * 1.1, self.soc.p(PLAYER).bag.slots.get(self.you.slot).and_then(|s| s.as_ref()));
        }
        for a in self.live.iter().flatten().filter(|a| a.hold.contains(&HAND_LANTERN)) {
            let s = self.soc.p(a.id).bag.iter().find(|s| s.id == HAND_LANTERN && s.wrought != 0);
            add(a.id, a.pos + Vec3::Y * 1.0, s);
        }
        out
    }
}

impl Society {
    /// How far a lantern shines as it is set just now: nought, if it is shut, or there is nobody in it who could.
    pub fn shines(&self, no: u32) -> f32 {
        let Some(w) = self.page(no) else { return 0.0 };
        let k = w.ware();
        if !k.does.contains(&Does::Light) || w.who != 0 && !self.p(w.who).wakeful() {
            return 0.0;
        }
        match w.set { 0 => 0.0, 1 => k.num("half") * wares::ease(w.grade), _ => k.main * wares::ease(w.grade) }
    }
}

/// The number of a garment, as an item.
#[allow(dead_code)]
pub(super) fn worn_as(g: &Garment) -> u16 {
    WEAR0 + g.def
}
