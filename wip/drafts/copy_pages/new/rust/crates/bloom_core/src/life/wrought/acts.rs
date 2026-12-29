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
use crate::life::stage::{Event, Stage};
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
}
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
            self.p_mut(w.who).note(self.clock.t, "It was warm, and then it was light.", 0.9, vec![]);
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
        let by = self.soc.page(no).map_or(0, |w| w.by);
        // (whoever gave them up, and has them in their hand now for the first time)
        let known = self.soc.p(who).tie(to).is_some_and(|t| t.known > 0.05);
        let why = Some(if to == by && by != 0 && from != by { Cue::Named } else { Cue::Handed });
        self.soc.p_mut(who).tie_mut(to, now).known += if known { 0.0 } else { 0.02 };
        self.unsaid.due.insert(no, (why, to, now + 30.0));
    }

    /// One step of all of those near by who are awake in something: the lights that are carried, and one at a time has something to say.
    pub(super) fn they_go_on(&mut self, dt: f32, turn: u32) {
        self.unsaid.hush -= dt;
        if turn % 10 != 3 {
            return;
        }
        // (what they do is one thing, and what they say is another)
        self.they_see_to_it(0.5);
        self.lamps = self.lights_there_are();
        if let Some(i) = self.unsaid.late.iter().position(|l| l.0 <= self.time) {
            let (_, no, text) = self.unsaid.late.swap_remove(i);
            self.says_in_ones_ear(no, text, 0.3);
        }
        if self.unsaid.hush > 0.0 || self.you.in_talk {
            return;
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
            let secs = 0.9 + text.chars().count() as f32 * 0.052;
            self.unsaid.hush = secs + 2.5;
            if by == PLAYER {
                // (from one's own bag, or one's own hand: there is nobody to be seen who says it)
                self.soc.p_mut(who).keep_word(now, Voice::Them, text.clone());
                self.events.push(Event::Call { whose: who, at: at + Vec3::Y * 1.1, text, loud: 0.45 });
            } else {
                self.speak_from(who, by, at + Vec3::Y * 1.1, text, 0.4);
            }
            break;
        }
    }

    /// How many grades better a bench is for whoever is clamped to the back of it: one, and two if their hands were any good.
    pub(in crate::life) fn lent_a_hand(&self, c: (i32, i32, i32)) -> u8 {
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.9, c.2 as f32 + 0.5);
        let Some(h) = self.beside(at, PLAYER, Does::Bench).filter(|h| h.will >= UNWILLING) else { return 0 };
        let deft = self.soc.page(h.no).and_then(|w| w.parts.iter().map(|l| l.model().can.deft).reduce(f32::max)).unwrap_or(0.0);
        1 + (deft > wares::ware("journeyman").map_or(f32::MAX, |w| w.num("deft"))) as u8
    }
    /// Has the player an umbrella open over them?
    pub fn under_a_brolly(&self) -> bool {
        self.brolly_in_hand().is_some_and(|b| b.1) && !self.soc.too_young(PLAYER)
    }
    /// How much there is left to be afraid of in the dark for whoever has a light in their hand with somebody in it: 1, without.
    pub(in crate::life) fn not_alone_in_the_dark(&self, town: bool) -> f32 {
        let Some(l) = self.lamps.iter().find(|l| l.by == PLAYER) else { return 1.0 };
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
