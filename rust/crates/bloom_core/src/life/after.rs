//! What is left when it is over.
//!
//! What was done to somebody with a weapon is not finished when the wound has closed. It comes back at night, and
//! costs them the sleep; they keep away from the corner where it happened and from whoever did it, wherever they
//! believe those to be; they start at the click of a kettle. Told to somebody who cares it gets a little less each
//! time. Told to nobody, it stays.
//!
//! And it is what they know: asked about the mark on their arm they can say who, with what and when; to the watch
//! they say *with one of those cattle prods*; and what they are able to do with a rifle, and which one they would
//! give a month's bread for, they could tell you as well ([`Society::schooling`], [`Society::troubles`]).

use super::arms::Dread;
use super::beast::is_beast;
use super::item::*;
use super::live::*;
use super::med::{Hurt, Part};
use super::person::{Id, *};
use super::recall::{About, Haunt};
use super::say::{ago, answer, art, count, place, whom, with_what};
use super::society::Society;
use super::stage::*;
use super::talk::{cap, Say, Topic};
use crate::anim::clip::Act;
use crate::anim::wield::Do;
use crate::anim::Stance;
use crate::body::build::MarkKind;
use crate::rng::{hash01, Rng};
use crate::time::DAY;
use bloom_arms::name::called;
use glam::Vec3;

/// The worst of what somebody carries about with them, and how much of it there still is.
pub fn worst(q: &Person, now: f64) -> Option<(f32, Dread)> {
    q.lore.dread.iter().map(|d| (d.now(now), *d)).max_by(|a, b| a.0.total_cmp(&b.0))
}
/// The limb that will not answer just now, if there is one: "arm" or "leg".
pub fn numb(q: &Person) -> Option<&'static str> {
    q.body.limp.iter().zip(["arm", "arm", "leg", "leg"]).filter(|l| *l.0 > 0.25).max_by(|a, b| a.0.total_cmp(b.0)).map(|l| l.1)
}
/// How much of a dread they have of this one person, because of what was done with their hand.
pub fn dread_of(q: &Person, who: Id, now: f64) -> f32 {
    if who == 0 { 0.0 } else { q.lore.dread.iter().filter(|d| d.by == who).map(|d| d.now(now)).fold(0.0, f32::max) }
}
/// Where a scar is, by the number it has for whoever paints it.
fn scar_on(part: u8) -> &'static str {
    ["chest", "leg", "leg", "arm", "arm", "neck", "foot", "foot", "hand", "hand", "face"].get(part as usize).copied().unwrap_or("back")
}
/// What somebody has been told was done to `to`, as they will remember it.
pub fn as_told(d: &Dread, to: Id, place: u16) -> Memory {
    let act = match d.how { How::Shock => Deed::Shocked, _ if d.class.is_some_and(|c| c.flies()) => Deed::Shot, _ => Deed::Hit };
    Memory { when: d.when, act, by: d.by, to, place, feel: -0.4, sure: 0.85, from: to, note: d.class.map_or(String::new(), |c| c.name().into()) }
}
/// What it is called in a memory: a kind of weapon, or failing that what it was like.
fn noted(d: &Dread) -> String {
    d.class.map_or_else(|| with_what(d.how).to_string(), |c| c.name().to_string())
}

impl Society {
    // ------------------------------------------------------------- at night

    /// How likely it is that tonight is one of those nights.
    pub fn uneasy(&self, id: Id) -> f32 {
        let (q, now) = (self.p(id), self.clock.t);
        let Some((k, _)) = worst(q, now).filter(|w| w.0 > 0.10) else { return 0.0 };
        // somebody breathing in the same room is worth a good deal
        let alone = q.partner == 0 || !self.p(q.partner).alive() || self.p(q.partner).home != q.home;
        (k * (0.30 + 0.45 * q.nature().temper.neuro) * if alone { 1.3 } else { 0.8 }).min(0.6)
    }
    /// Off the stage this is all there is of it; on it they sit up and shout first (`Stage::tosses`).
    pub(super) fn bad_night(&mut self, id: Id) {
        // (no dice: a world goes on giving the same nights to those who sleep well)
        if hash01(self.p(id).genome.dev, &[self.clock.day(), 0xD8EA]) < self.uneasy(id) {
            self.nightmare(id);
        }
    }
    /// What it was of they know in the morning. It has cost them the best of the night, and it has not done them any
    /// good to go over it alone in the dark.
    pub fn nightmare(&mut self, id: Id) {
        let now = self.clock.t;
        let Some((k, d)) = worst(self.p(id), now) else { return };
        let q = self.p_mut(id);
        q.need.sleep = (q.need.sleep - 0.10 - 0.25 * k).max(0.0);
        q.need.safety = (q.need.safety - 0.06 * k).max(0.0);
        q.mood.fear = (q.mood.fear + 0.12 + 0.35 * k).min(1.0);
        q.mood.sadness = (q.mood.sadness + 0.15 * k).min(1.0);
        for o in q.lore.dread.iter_mut().filter(|o| o.how == d.how && o.class == d.class) {
            o.depth = (o.depth + 0.012).min(1.0);
        }
        // there is one dream, however often it comes
        q.memory.retain(|m| m.act != Deed::Nightmare || m.by != id);
        let place = q.town;
        q.remember(Memory { when: now, act: Deed::Nightmare, by: id, to: d.by, place, feel: -(0.25 + 0.4 * k), sure: 1.0, from: 0, note: noted(&d) });
    }

    /// Sat with for a while by somebody. A little of it goes, and more of it the more they are liked; for whoever
    /// has nobody it does not.
    pub fn solace(&mut self, id: Id, by: Id, k: f32) {
        let now = self.clock.t;
        let q = self.p_mut(id);
        let warm = q.tie(by).map_or(0.15, |t| (0.35 + 0.6 * t.like + 0.4 * t.trust + if t.kin == Kin::None { 0.0 } else { 0.2 }).clamp(0.05, 1.3));
        for d in q.lore.dread.iter_mut().filter(|d| d.by != by) {
            d.depth *= 1.0 - k * warm;
        }
        q.lore.dread.retain(|d| d.now(now) > 0.02);
        q.mood.fear *= 1.0 - 0.25 * warm.min(1.0);
        q.mood.sadness *= 1.0 - 0.15 * warm.min(1.0);
        q.need.company = (q.need.company + 0.05).min(1.0);
        let t = q.tie_mut(by, now);
        (t.like, t.trust) = ((t.like + 0.03).min(1.0), (t.trust + 0.03).min(1.0));
    }

    // ------------------------------------------------------------- in words

    /// How bad it still is, by what it was and where, in the order in which it matters.
    pub fn troubles(&self, id: Id) -> Vec<(f32, Dread)> {
        let now = self.clock.t;
        let mut v: Vec<(f32, Dread)> = self.p(id).lore.dread.iter().map(|d| (d.now(now), *d)).filter(|d| d.0 > 0.06).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v
    }
    /// One of them as a sentence without its subject: "shocked with a shock stick three times, the last time four days
    /// ago in the left forearm, by Ash".
    pub fn trouble(&self, id: Id, d: &Dread) -> String {
        let what = match d.how {
            How::Shock => "shocked", How::Gun | How::Heavy | How::Shot | How::Bow => "shot", How::Edge => "cut", How::Point => "stabbed", How::Club | How::Blunt | How::Crush => "beaten", How::Whip => "whipped", How::Fire => "set on fire", How::Cold => "frozen",
            How::Acid => "burnt with acid", How::Plasma | How::Beam => "burnt through", How::Sonic => "deafened", How::Force => "thrown", How::Toxin => "poisoned", How::Blast => "blown up",
        };
        let with = d.class.map_or(String::new(), |c| format!(" with {}", art(c.name())));
        let often = match d.times { 0 | 1 => String::new(), 2 => " twice".into(), n => format!(" {} times", count(n as f32)) };
        let last = if d.times > 1 { ", the last time " } else { ", " };
        format!("{what}{with}{often}{last}{} in the {}{}", ago((self.clock.t - d.when) / DAY), d.part.name(), if d.by == 0 { String::new() } else { format!(", by {}", if d.by == id { "their own hand".into() } else { whom(self, id, d.by) }) })
    }
    /// What they can do with what, in a few plain words each: well in hand, more or less, and not at all.
    pub fn schooling(&self, id: Id) -> [Vec<&'static str>; 3] {
        const ASKED: [Class; 13] = [Class::Pistol, Class::Revolver, Class::Rifle, Class::Shotgun, Class::Carbine, Class::Bow, Class::Crossbow, Class::Sword, Class::Spear, Class::Mace, Class::Baton, Class::Arc, Class::Ray];
        let q = self.p(id);
        let mut out = [vec![], vec![], vec![]];
        let mut ask: Vec<Class> = q.lore.hands.iter().filter(|h| h.1 > 0.1).map(|h| h.0).collect();
        ask.extend(ASKED.iter().filter(|c| !q.lore.hands.iter().any(|h| h.0 == **c && h.1 > 0.1)));
        for c in ask {
            let k = q.know(&Piece::plain(c).facts());
            out[if k > 0.72 { 0 } else if k > 0.30 { 1 } else { 2 }].push(c.plural());
        }
        out
    }
    /// The one they cannot get out of their head, and who has it.
    pub fn longing(&self, id: Id) -> Option<String> {
        let w = self.p(id).lore.wish.filter(|w| w.want > 0.15)?;
        let what = w.piece.map_or_else(|| format!("{}{}", art(w.class.name()), w.maker.map_or(String::new(), |m| format!(" {}", m.of()))), |p| called(&p.facts()));
        Some(if w.whose != 0 && w.whose != id { format!("{what}, which {} has", whom(self, id, w.whose)) } else { what })
    }

    /// Asked what happened to their arm. What they say is what did happen, as far as they know, and which of their
    /// troubles that was. `at` is the part that was asked about, if one was.
    pub fn about_the_mark(&self, id: Id, to: Id, at: Option<&str>, r: &mut Rng) -> (String, Option<Dread>) {
        let (q, now) = (self.p(id), self.clock.t);
        let fits = |p: Part| at.is_none_or(|a| place(p) == a || a == "arm" && place(p) == "hand" || a == "leg" && place(p) == "foot" || a == "back" && matches!(p, Part::Chest | Part::Belly) || a == "face" && matches!(p, Part::Head | Part::EyeL | Part::EyeR));
        // a limb that hangs there now is not past yet
        let limp = q.body.limp.iter().enumerate().filter(|l| *l.1 > 0.25 && at.is_none_or(|a| a == ["arm", "arm", "leg", "leg"][l.0] || a == ["hand", "hand", "foot", "foot"][l.0])).max_by(|a, b| a.1.total_cmp(b.1)).map(|l| ["left arm", "right arm", "left leg", "right leg"][l.0]);
        let dread = q.lore.dread.iter().filter(|d| fits(d.part) || at.is_none()).max_by(|a, b| a.now(now).total_cmp(&b.now(now)));
        if let Some(d) = dread {
            let with = d.class.map_or(with_what(d.how).to_string(), |c| q.one_of(c));
            let (part, when) = (place(d.part), ago((now - d.when) / DAY));
            let mut o = if d.by == to && to != 0 {
                r.pick(&[format!("You're asking ME? You did it. With {with}. {}.", cap(&when)), format!("What happened to my {part}? YOU happened to my {part}."), format!("You know very well what. {}, with {with}. Were you hoping I'd forgotten?", cap(&when))]).clone()
            } else if d.by != 0 {
                let who = whom(self, id, d.by);
                r.pick(&[format!("{} did that. With {with}. {}.", cap(&who), cap(&when)), format!("That? {}. {who} put {with} to it.", cap(&when)), format!("{} happened to it. With {with}.", cap(&who))]).clone()
            } else {
                r.pick(&[format!("{}, with {with}. I never saw who.", cap(&when)), format!("That was {with}. {}. Nobody owned up to it.", cap(&when))]).clone()
            };
            if d.times > 1 {
                o += &format!(" That was the {} time.", ["second", "third", "fourth", "fifth", "sixth"].get(d.times as usize - 2).unwrap_or(&"latest"));
            }
            o += " ";
            o += &if let Some(l) = limp {
                format!("It's gone dead, the {l}. It'll come back. They say it comes back.")
            } else if d.how == How::Shock && matches!(part, "arm" | "hand" | "leg" | "foot") {
                r.pick(&["It still goes numb when the weather turns.", "It jumps by itself, at night. You can watch it.", "I can't trust it with a cup."]).to_string()
            } else if d.how.lead() {
                r.pick(&["They got most of it out.", "It tells me when it's going to rain.", "It went in smaller than it came out."]).to_string()
            } else {
                r.pick(&["It's closed over. On the outside.", "It's better than it was. Everything's better than it was.", "Now you've seen it. Can we talk about something else?"]).to_string()
            };
            return (o, Some(*d));
        }
        if let Some(l) = limp {
            return (format!("My {l}? I can't feel it. It'll come back. It had better."), None);
        }
        // a wound nobody meant, or nobody is blamed for
        if let Some(w) = q.body.wounds.iter().filter(|w| w.depth > 0.05 && fits(w.part)).max_by(|a, b| a.depth.total_cmp(&b.depth)) {
            let what = match w.kind { Hurt::Bruise | Hurt::Break => "I came off worse against something hard", Hurt::Burn | Hurt::Scorch => "I got too close to something hot", Hurt::Bite => "Something bit me", Hurt::Graft => "That's not mine, that bit. I'm told it is now", _ => "I was careless" };
            return (format!("The {}? {what}. {}", w.part.name(), if w.bound || w.sewn { "It's been seen to." } else { "It ought to be seen to, I know." }), None);
        }
        // and what is older than anybody's memory of it
        if let Some(m) = q.body.scars.iter().filter(|m| at.is_none_or(|a| scar_on(m.part as u8) == a)).max_by(|a, b| a.size.total_cmp(&b.size)) {
            let what = match m.kind { MarkKind::Bullet | MarkKind::Exit | MarkKind::Pellets => "Somebody shot at me once, and I wasn't quick enough", MarkKind::Slash => "A blade. It looked worse at the time", MarkKind::Burn | MarkKind::Scorch => "A fire. A long time ago", MarkKind::Shock | MarkKind::Prongs => "Current. Two little dots. That's all it leaves", MarkKind::Welt => "I'd rather not say what gives you those", MarkKind::Bite => "A dog that didn't know me", MarkKind::Frost => "Cold. It takes the colour out, and it doesn't put it back", MarkKind::Acid => "Something that was in the wrong bottle", _ => "It's old" };
            return (format!("{what}. {}", r.pick(&["It's healed.", "You stop seeing them.", "I'd nearly forgotten it."])), None);
        }
        (r.pick(&["What mark? There's nothing there. Is there?", "I walked into a door. No, really. A door.", "That? That's flour."]).to_string(), None)
    }
    /// Is there anything on them that one would ask about? And what one would ask after.
    pub fn marked(&self, id: Id) -> Option<&'static str> {
        let (q, now) = (self.p(id), self.clock.t);
        if let Some(l) = q.body.limp.iter().enumerate().filter(|l| *l.1 > 0.25).max_by(|a, b| a.1.total_cmp(b.1)) {
            return Some(["arm", "arm", "leg", "leg"][l.0]);
        }
        let d = q.lore.dread.iter().filter(|d| d.now(now) > 0.10).max_by(|a, b| a.now(now).total_cmp(&b.now(now))).map(|d| place(d.part));
        d.or_else(|| q.body.wounds.iter().filter(|w| w.depth > 0.12).max_by(|a, b| a.depth.total_cmp(&b.depth)).map(|w| place(w.part))).or_else(|| q.body.scars.iter().map(|m| scar_on(m.part as u8)).find(|p| matches!(*p, "arm" | "hand" | "neck" | "face")))
    }
}

impl Person {
    /// Where they believe somebody to be whom they have cause to keep away from, and how much cause.
    pub(super) fn shuns(&self, at: [f32; 3], now: f64) -> f32 {
        if self.lore.dread.is_empty() {
            return 0.0;
        }
        self.haunts
            .iter()
            .filter_map(|h| if let About::Soul(w) = h.what { Some((h, dread_of(self, w, now))) } else { None })
            .filter(|h| h.1 > 0.12)
            .map(|(h, k)| h.firm(now) * k * (1.0 - (h.at[0] - at[0]).hypot(h.at[2] - at[2]) / 26.0).max(0.0))
            .fold(0.0, f32::max)
    }
}

impl Stage {
    /// In bed and turning over. Now and then it is not the blanket that is the matter.
    pub(super) fn tosses(&mut self, a: &mut Live) {
        let now = self.soc.clock.t;
        if self.soc.p(a.id).memory.iter().any(|m| m.act == Deed::Nightmare && m.by == a.id && now - m.when < 0.6 * DAY) {
            return;
        }
        // (they turn over a dozen times in a night)
        let k = self.soc.uneasy(a.id);
        if k <= 0.0 || !a.rng.chance(k / 9.0) {
            return;
        }
        self.soc.nightmare(a.id);
        self.utter_at(a, 0, &Topic::Arms(Say::Asleep, String::new()), 0.6);
        self.wake(a);
        a.feel("fear", 0.45 + 0.5 * k);
        let at = a.eye();
        self.events.push(Event::Sound { name: "gasp", at, loud: 0.6 });
        // and whoever is lying beside them says what one says
        let partner = self.soc.p(a.id).partner;
        if partner > PLAYER && self.shade(partner).is_some_and(|s| (s.pos - a.pos).length() < 3.0) {
            self.mail.push((partner, Msg::Say { from: a.id, topic: Topic::Arms(Say::Console, String::new()), secs: 2.8 }));
        }
    }

    /// Once a second, for whoever is up: what weapons have done to them, and what they see of other people's.
    pub(super) fn aftermath(&mut self, a: &mut Live, secs: f32) {
        let now = self.soc.clock.t;
        // what has been sold or given away is not in the hand any more
        if a.wield.piece.is_some_and(|p| !self.soc.p(a.id).bag.iter().any(|s| s.arms() == Some(p))) {
            a.wield = a.wield.bare();
            a.hold[1] = 0;
        }
        if let Some((k, d)) = worst(self.soc.p(a.id), now) {
            // where it happened is somewhere to keep away from. (Not one's own front room: there one has to live)
            let fresh = self.soc.p(a.id).lore.dread.iter().map(|d| d.when).fold(-1e18, f64::max);
            if now - fresh < 1.5 && !self.soc.p(a.id).haunts.iter().any(|h| h.what == About::Dread && h.when >= fresh - 0.1) {
                let lot = self.soc.land.lot_at(a.pos.x as i32, a.pos.z as i32);
                if lot.is_none() || lot != self.soc.p(a.id).home.map(|h| (h.town, h.lot)) {
                    let h = Haunt::new(About::Dread, None, a.pos.into(), now);
                    let h = self.soc.p_mut(a.id).impress(h, 0.25 + 0.5 * k);
                    h.worth = h.worth.min(-(0.35 + 0.6 * k));
                }
            }
            // it is over, and the arm does not know it
            if k > 0.25 && now - d.when > 30.0 && a.react.is_none() && a.chat.is_none() && a.say.is_none() && a.act == Act::None && !a.busy_with_you && !matches!(a.plan.front(), Some(Step::Do { .. } | Step::Show { .. })) && a.rng.chance(0.006 * k * secs) {
                a.feel("fear", 0.3 * k);
                a.play(if matches!(place(d.part), "arm" | "hand" | "neck" | "head") { Act::RubNeck } else { Act::HugSelf }, 2.4);
                if a.rng.chance(0.35) {
                    self.utter_at(a, 0, &Topic::Arms(Say::Still, d.class.map_or(String::new(), |c| c.name().into())), 0.3);
                }
            }
        }
        self.remarks(a);
    }

    /// Somebody is walking about with a weapon in their hand. That is something to tell them at home.
    fn remarks(&mut self, a: &mut Live) {
        let now = self.soc.clock.t;
        if a.react.urgent() || a.rng.chance(0.8) || self.soc.p(a.id).role.law() || !self.soc.p(a.id).adult(&self.soc.clock) {
            return;
        }
        let town = self.soc.p(a.id).town;
        let v: Vec<(Id, Piece, Vec3)> = a.seen.iter().filter(|s| s.sure > 0.6 && s.t < 1.0 && !is_beast(s.id)).filter_map(|s| self.shade(s.id)).filter(|s| matches!(s.kind, Being::Person | Being::You) && !s.down).filter_map(|s| s.arm.filter(|g| !g.piece.class.is_tool()).map(|g| (s.id, g.piece, s.pos))).collect();
        for (who, p, at) in v {
            let q = self.soc.p(a.id);
            // the watch is meant to, and a friend will have a reason
            if self.soc.p(who).role.law() || q.tie(who).is_some_and(|t| t.like > 0.4) || q.memory.iter().any(|m| m.act == Deed::Wonder && m.by == who && now - m.when < 1.5 * DAY) || self.soc.land.town_at(at.x as i32, at.z as i32).is_none_or(|t| t.place != town) {
                continue;
            }
            let what = if q.sees_weapon(&p.facts()) { q.one_of(p.class) } else { q.calls(&p.facts()) };
            let (name, here) = (whom(&self.soc, a.id, who), self.soc.land.history.places[town as usize].name.clone());
            let how = if self.soc.clock.is_night() { "in the middle of the night" } else { "in broad daylight" };
            let note = format!("{name} was going about {here} with {what} in hand, {how}");
            self.soc.p_mut(a.id).remember(Memory { when: now, act: Deed::Wonder, by: who, to: 0, place: town, feel: -0.25, sure: 1.0, from: 0, note });
            return;
        }
    }

    /// At the sight of whoever did it. True if there is nothing more to be thought about them just now.
    pub(super) fn shies(&mut self, a: &mut Live, s: &Shade) -> bool {
        let now = self.soc.clock.t;
        let q = self.soc.p(a.id);
        let k = dread_of(q, s.id, now);
        if k < 0.16 || s.down || a.react.urgent() {
            return false;
        }
        let far = (s.pos - a.pos).length();
        let t = q.nature().temper.clone();
        let bold = 0.6 * t.aggro + 0.4 * t.self_control - 0.5 * t.neuro + if q.role.armed() { 0.35 } else { 0.0 } - k;
        let stuck = a.chat.is_some() || a.busy_with_you || a.bound != Bound::Free || a.anchored;
        a.feel("fear", 0.25 + 0.7 * k);
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.4, until: self.time + 1.8 };
        a.elbow = Some(s.pos);
        if stuck {
            return false;
        }
        if a.say.is_none() && far < 9.0 && a.rng.chance(0.55) {
            // to their face, or to nobody at all
            let to = if far < 5.0 && bold > -0.2 { s.id } else { 0 };
            self.utter_at(a, to, &Topic::Arms(Say::Flinch, String::new()), if to == 0 { 0.25 } else { 0.6 });
        }
        if bold > 0.35 {
            a.feel("anger", 0.35);
            return false;
        }
        if far < 7.0 + 10.0 * k && a.rng.chance(0.35 + 0.6 * k) {
            a.react = React::Flee { from: s.pos, t: 5.0 + 5.0 * k };
        } else if a.stance == Stance::Stand && a.act == Act::None {
            a.plan.push_front(Step::Do { act: Act::BackOff, secs: 1.6, at: None });
            a.t = 0.0;
        }
        true
    }

    /// A remark made in passing gets its answer, a breath later. (In the middle of a talk it is somebody's turn.)
    pub(super) fn answer_back(&mut self, a: &mut Live, to: Id, k: Say, x: &str) {
        if a.chat.is_some() || to <= PLAYER || is_beast(to) || !matches!(k, Say::Nice | Say::Ugly | Say::What) || !a.rng.chance(0.65) {
            return;
        }
        if self.get(to).is_none_or(|l| !l.react.is_none() || l.chat.is_some() || l.busy_with_you) {
            return;
        }
        if let Some(t) = answer(&self.soc, to, a.id, k, x, &mut a.rng) {
            let secs = 1.2 + a.say.as_ref().map_or(0.0, |l| l.secs);
            self.mail.push((to, Msg::Say { from: a.id, topic: t, secs }));
        }
    }

    // ------------------------------------------------------------- what goes through their heads

    /// What is thought about weapons, by somebody who has one in front of them or in their hands, or who cannot feel
    /// their arm.
    pub(super) fn thinks_of_arms(&self, id: Id, r: &mut Rng) -> Vec<(f32, String)> {
        let mut v: Vec<(f32, String)> = vec![];
        let Some(a) = self.get(id) else { return v };
        let (q, now) = (self.soc.p(id), self.soc.clock.t);
        let t = q.nature().temper.clone();
        let mut add = |w: f32, l: &[&str], r: &mut Rng| if w > 0.05 { v.push((w, r.pick(l).to_string())) };
        if let Some(g) = self.shade(a.under.0).and_then(|s| s.arm).filter(|_| a.under.0 != 0 && a.under.1 > 0.1) {
            let f = g.piece.facts();
            let dread = q.flinches(&f, now);
            if !q.sees_weapon(&f) {
                add(3.4, &["What is that? Is it a lamp? Why is it pointing at me?", "It's rather pretty. Is it meant to be warm?", "I ought to know what that is. Everybody else will know what that is."], r);
            } else if dread > 0.18 {
                let part = worst(q, now).map_or("arm", |w| place(w.1.part));
                v.push((4.0 + dread, r.pick(&[format!("Not the {part}. Not the {part}. Not the {part}."), "It's going to do it again. I can hear it getting ready.".into(), "If I don't move it won't happen. If I don't breathe it won't happen.".into(), format!("My {part} knows. My {part} knew before I did.")]).clone()));
            } else if t.self_control > 0.62 || q.role.armed() {
                add(3.4, &["Their hands are shaking. That's worse than if they weren't.", "One step to the left, and they have to turn. Then I'm inside it.", "The door's four paces. Four paces is a long way.", "Is it even loaded? They haven't looked at it once."], r);
            } else {
                add(3.4, &["Don't move. Don't even blink.", "It's very round, the end of it. I never knew how round they were.", "I never finished the letter. It's on the table. They'll find it on the table.", "If I'd gone home the other way. I nearly went home the other way.", "Say something. Say anything. Not that."], r);
            }
        } else if let Some(f) = a.wield.facts() {
            match a.wield.what {
                Do::Puzzle => add(2.9, &["If I press this and it's the wrong one, that's that.", "It must open. Everything opens.", "Somebody made this. Somebody knew what it was for.", "It's got a front. Everything has a front. Which one's the front?", "Put it down. No. One more button."], r),
                Do::Admire => add(2.2, &["Nobody saw. It's mine.", "It sits in the hand as if it had been waiting.", "I wonder who had it. I wonder if they want it back."], r),
                Do::Aim | Do::Fire | Do::Charge => add(3.0, &["Breathe out. Then do it.", "Don't look at their face. Look at the button on the coat.", "Don't miss. Whatever you do, don't miss.", "I could still put it down. I could still just put it down."], r),
                Do::Warn => add(2.8, &["Go away. Please go away. Please don't make me.", "They don't know I've never done this before. Do they know?"], r),
                Do::Load | Do::Clear => add(3.0, &["Come on, come on, come on.", "Three went in. Or was it four?", "Don't drop it. Don't drop it."], r),
                _ => add(0.9, if f.weight > 3.0 { &["This gets heavier every hour.", "Everybody's looking at it. Everybody's trying not to."] } else { &["It's still there. Good. It's still there.", "I feel foolish carrying this. I'd feel more foolish without it."] }, r),
            }
        }
        let b = &q.body;
        let (dead, limb) = b.limp.iter().zip(["arm", "arm", "leg", "leg"]).fold((0.0f32, "arm"), |m, l| if *l.0 > m.0 { (*l.0, l.1) } else { m });
        if dead > 0.25 {
            v.push((2.4 * dead + 1.0, r.pick(&[format!("Move. Why won't it move? It's my {limb}. Move."), "It'll come back. It has to come back. It always comes back.".into(), format!("I'm looking at my {limb} and it might as well be somebody's umbrella.")]).clone()));
        }
        if b.ring > 0.3 {
            v.push((2.6 * b.ring + 0.6, r.pick(&["Everybody's mouth is moving.", "There's a bell. Is it only me? Nobody else is looking for a bell.", "Nod. They want something. Just nod."]).to_string()));
        }
        if b.alight > 0.15 {
            v.push((6.0, "Down. Get down. Roll.".into()));
        }
        v
    }
}

impl Society {
    /// And by somebody who is only themselves, for the moment.
    pub(super) fn broods_on_arms(&self, id: Id, r: &mut Rng) -> Vec<(f32, String)> {
        let (q, now) = (self.p(id), self.clock.t);
        let mut v: Vec<(f32, String)> = vec![];
        if !q.adult(&self.clock) {
            return v;
        }
        if let Some((k, d)) = worst(q, now).filter(|w| w.0 > 0.10) {
            let part = place(d.part);
            let l = match d.how {
                How::Shock => vec!["I can still feel it in my teeth.".to_string(), format!("The {part}'s asleep again. It's only asleep. It's only ever asleep."), "Was that a click? Something clicked.".into()],
                How::Fire | How::Plasma | How::Beam => vec!["I can smell smoke. There isn't any smoke. I can smell it.".into(), "Count the ways out. Count them again.".into()],
                How::Gun | How::Heavy | How::Shot | How::Bow => vec!["That was a door. That was only a door.".into(), format!("It aches. The {part} aches. It's going to rain."), "Don't stand in front of the window.".into()],
                How::Sonic | How::Blast => vec!["Is it quiet, or is it me?".into()],
                _ => vec![format!("Don't let them see you holding the {part}."), "It's closed over. It's all closed over. Leave it alone.".into()],
            };
            v.push((1.7 * k + 0.2, r.pick(&l).clone()));
            if d.by != 0 && self.p(d.by).alive() {
                v.push((1.3 * k, format!("{} walks about as if nothing had happened.", cap(&whom(self, id, d.by)))));
            }
            if q.memory.iter().any(|m| m.act == Deed::Nightmare && m.by == id && now - m.when < 0.7 * DAY) {
                v.push((1.2, "I'm not going to sleep tonight. I've decided. I'm just not.".into()));
            }
        }
        if let Some(w) = q.lore.wish.filter(|w| w.want > 0.25) {
            let n = w.piece.map(|p| p.facts());
            let what = n.as_ref().map_or_else(|| art(w.class.name()), |f| q.calls(f));
            let mut l = vec![format!("If I had {what} I'd be somebody else. Somebody better."), format!("I don't need {what}. I don't. I could stop thinking about it if I liked.")];
            if let Some(f) = n.filter(|f| f.value > q.coins && q.coins > 1.0) {
                l.push(format!("{} coins more. I'd only be {} coins short, if I gave up supper.", cap(&count(f.value - q.coins)), count((f.value - q.coins) * 0.8)));
            }
            if w.whose != 0 && w.whose != id {
                l.push(format!("{} doesn't even look after it.", cap(&whom(self, id, w.whose))));
            }
            v.push((1.5 * w.want, r.pick(&l).clone()));
        }
        // what whoever is standing in front of them has on
        if self.p(PLAYER).alive() {
            for p in slung(self.p(PLAYER), None).into_iter().flatten() {
                let f = p.facts();
                if !(self.live.contains(&id) || q.tie(PLAYER).is_some_and(|t| now - t.last < 5.0)) {
                    continue;
                }
                if q.flinches(&f, now) > 0.15 {
                    v.push((2.2, "It's on them. It's right there on them. Don't look at it.".into()));
                } else if !q.sees_weapon(&f) {
                    v.push((0.7, "What IS that thing they've got on them?".into()));
                } else if q.fancy(&f, now) > 0.34 {
                    v.push((0.8, format!("I wonder what they'd want for that {}.", q.word_for(p.class))));
                }
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    fn grown(s: &Society, n: usize) -> Vec<Id> {
        s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.adult(&s.clock) && p.role != Role::Stock && !p.role.armed()).step_by(7).take(n).map(|p| p.id).collect()
    }

    /// Whoever has been shocked dreams of it, loses sleep by it, and gets over it in company; whoever has nobody does
    /// not.
    #[test]
    fn it_comes_back_at_night() {
        let mut s = world(5);
        let ids = grown(&s, 60);
        let stick = Piece::plain(Class::Stick);
        let now = s.clock.t;
        for i in &ids {
            assert_eq!(s.uneasy(*i), 0.0, "nothing has been done to them");
            s.p_mut(*i).brand(How::Shock, Some(&stick), Part::ForeArmL, ids[0], 0.6, now);
            s.p_mut(*i).need.sleep = 0.9;
        }
        let mut bad = 0;
        for i in &ids {
            let was = s.p(*i).need.sleep;
            s.bad_night(*i);
            let q = s.p(*i);
            if let Some(m) = q.memory.iter().find(|m| m.act == Deed::Nightmare) {
                bad += 1;
                assert!(q.need.sleep < was - 0.1 && q.mood.fear > 0.1 && m.note == "shock stick" && m.to == ids[0], "{m:?}");
                assert!(s.tell(m).contains("shock stick"), "{}", s.tell(m));
            }
        }
        assert!(bad > 5 && bad < 45, "{bad} of 60 had a bad night");
        // night after night there is one dream, and not forty
        for _ in 0..5 {
            s.nightmare(ids[3]);
        }
        assert_eq!(s.p(ids[3]).memory.iter().filter(|m| m.act == Deed::Nightmare).count(), 1);
        // a dozen evenings with a friend against a dozen with nobody
        let (held, left) = (ids[5], ids[6]);
        let friend = ids[7];
        let t = s.p_mut(held).tie_mut(friend, now);
        (t.like, t.trust) = (0.8, 0.7);
        let (was, alone) = (s.troubles(held)[0].0, s.troubles(left)[0].0);
        for _ in 0..12 {
            s.solace(held, friend, 0.05);
        }
        assert!(s.troubles(held)[0].0 < was * 0.62, "{} of {was}", s.troubles(held)[0].0);
        assert!(s.troubles(left)[0].0 > alone * 0.95, "{} of {alone}, and nobody came", s.troubles(left)[0].0);
        // and nobody is comforted by whoever did it
        let was = s.troubles(left)[0].0;
        s.solace(left, ids[0], 0.05);
        assert_eq!(s.troubles(left)[0].0, was);
    }

    /// They know who, with what and when, and say so when they are asked.
    #[test]
    fn asked_about_the_mark() {
        let mut s = world(5);
        let ids = grown(&s, 8);
        let now = s.clock.t;
        let mut r = Rng::new(4);
        let (a, b) = (ids[1], ids[2]);
        assert!(s.marked(a).is_none() || !s.p(a).body.scars.is_empty());
        s.p_mut(a).tie_mut(b, now).known = 0.5;
        s.p_mut(a).brand(How::Shock, Some(&Piece::plain(Class::Stick)), Part::ForeArmL, b, 0.6, now - 3.0 * DAY);
        assert_eq!(s.marked(a), Some("arm"));
        let given = s.p(b).given.clone();
        for _ in 0..20 {
            let (l, d) = s.about_the_mark(a, ids[4], Some("arm"), &mut r);
            assert!(d.is_some_and(|d| d.by == b) && l.contains(&given) && (l.contains("prod") || l.contains("shock stick")) && !l.contains('{'), "{l}");
            // and to the one who did it, they say that
            let l = s.about_the_mark(a, b, None, &mut r).0;
            assert!(l.to_lowercase().contains("you"), "{l}");
        }
        s.p_mut(a).body.limp[0] = 0.9;
        assert!(s.about_the_mark(a, ids[4], None, &mut r).0.contains("left arm"));
        let d = s.troubles(a)[0].1;
        let l = s.trouble(a, &d);
        assert_eq!(l, format!("shocked with a shock stick, three days ago in the left forearm, by {given}"));
    }

    /// Whoever did it comes into view, and they are seen to know it. And in bed that night it wakes them.
    #[test]
    fn they_are_seen_to_be_afraid() {
        let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
        let c = st.soc.clock;
        let two: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.body.gait() > 0.9 && !p.role.armed() && p.role != Role::Stock }).take(2).collect();
        let (a, b) = (two[0], two[1]);
        st.you.pos = Vec3::new(5.0, 64.0, 60.0);
        for _ in 0..2 {
            st.soc.p_mut(a).brand(How::Shock, Some(&Piece::plain(Class::Stick)), Part::ForeArmL, b, 1.0, c.t - 2.0 * DAY);
        }
        // (nobody does the same thing every time: one says something, one goes, and now and then one only stands there)
        let mut shown = 0;
        for go in 0..6 {
            st.live.clear();
            st.at.clear();
            for (k, (id, z, yaw)) in [(a, 5.5, std::f32::consts::PI), (b, 10.5, 0.0)].into_iter().enumerate() {
                st.live.push(Some(Box::new(Live::new(id, Vec3::new(5.5, 64.0, z), yaw, 1.65, 7 + go))));
                st.at.insert(id, k);
                st.soc.live.insert(id);
                st.soc.p_mut(id).need = Needs { food: 0.9, water: 0.9, company: 0.9, ..Default::default() };
                st.soc.p_mut(id).mood = Default::default();
            }
            let (mut said, mut fear, mut far) = (vec![], 0.0f32, 0.0f32);
            for _ in 0..200 {
                st.tick(0.05);
                said.extend(st.events.drain(..).filter_map(|e| if let Event::Say { who, text, .. } = e { (who == a).then_some(text) } else { None }));
                if let (Some(x), Some(y)) = (st.get(a), st.get(b)) {
                    fear = fear.max(x.heat.fear);
                    far = far.max((x.pos - y.pos).length());
                }
            }
            eprintln!("afraid {fear:.2}, {far:.1} m off, and said {said:?}");
            assert!(fear > 0.35, "whatever else they do");
            // (they were five metres apart: a step back is something, too)
            shown += (far > 5.8 || !said.is_empty()) as u32;
        }
        assert!(shown >= 4, "only {shown} of 6 times did it show");
        // ---- in bed
        let mut l = Live::new(a, Vec3::new(5.5, 64.0, 5.5), 0.0, 1.65, 7);
        l.plan.push_front(Step::Stay(Stay::Bed));
        let mut n = 0;
        while !st.soc.p(a).memory.iter().any(|m| m.act == Deed::Nightmare) && n < 2000 {
            st.tosses(&mut l);
            n += 1;
        }
        eprintln!("the {n}th time they turned over: {:?}", l.say.as_ref().map(|s| s.text.clone()));
        assert!(n > 0 && n < 2000 && l.say.is_some() && matches!(l.plan.front(), Some(Step::Wait(_))) && l.heat.fear > 0.3);
    }

    /// Where they last saw whoever did it is not somewhere to go for a loaf.
    #[test]
    fn whoever_did_it_is_kept_away_from() {
        let mut s = world(5);
        let ids = grown(&s, 4);
        let now = s.clock.t;
        let at = [100.0, 64.0, 100.0];
        let q = s.p_mut(ids[0]);
        q.haunts.clear();
        q.impress(Haunt::new(About::Soul(ids[1]), None, at, now), 0.9);
        assert_eq!(q.dreads(at, now), 0.0);
        q.brand(How::Whip, Some(&Piece::plain(Class::Whip)), Part::Chest, ids[1], 0.9, now);
        assert!(q.dreads(at, now) > 0.2 && q.dreads([160.0, 64.0, 100.0], now) == 0.0);
        // and in a few days they no longer know where that is
        assert!(q.dreads(at, now + 9.0 * DAY) < 0.05);
    }
}
