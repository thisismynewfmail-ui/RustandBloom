//! Weapons, to a mind: what it is told of them, in plain words and only while it matters, and what it can do with
//! one, by the same rules as everybody else.
//!
//! It is told what its own eyes would tell it: a revolver, if it knows a revolver, and some sort of red lamp if it
//! does not. Whether one is pointed at it now; what is wrong with its own arm; what was once done to it, with what,
//! where and by whom. And if it has a weapon of its own it may take it out, put it away, let it fall, hold it on
//! somebody, hand it over, or give back one it wants no part of. A hand that will not close closes for nobody, and
//! nobody under eighteen is asked.

use super::prompt;
use crate::anim::wield::Do;
use crate::life::arms::best_slot;
use crate::life::folk;
use crate::life::item::*;
use crate::life::live::*;
use crate::life::person::{Id, *};
use crate::life::society::Society;
use crate::life::stage::{slung, Shade, Stage};
use crate::life::talk::Parley;
use crate::life::tidings::Tone;
use bloom_arms::name::called;
use bloom_arms::Weapon;
use glam::Vec3;

/// What somebody makes of a weapon, if they make anything of it.
fn mind(s: &Society, id: Id, w: &Weapon) -> &'static str {
    let (q, now) = (s.p(id), s.clock.t);
    if q.flinches(w, now) > 0.18 { return " (which terrifies you)" }
    if !q.sees_weapon(w) { return " (you have no idea what that is)" }
    if !q.adult(&s.clock) { return "" }
    let like = q.fancy(w, now);
    if q.lore.wish.is_some_and(|l| l.piece == Some(w.piece)) { " (which you would give a good deal for)" } else if like > 0.38 { " (you would like one like it)" } else if like < -0.45 { " (hideous, you think)" } else { "" }
}

/// What somebody else has on them, as this one sees it. Goes behind their name in the list of who is here.
pub fn on(st: &Stage, id: Id, x: &Shade, close: bool) -> String {
    let (s, q) = (&st.soc, st.soc.p(id));
    let mut o = String::new();
    match x.arm {
        Some(g) => {
            let w = g.piece.facts();
            let at_me = st.get(id).is_some_and(|a| a.under.0 == x.id && a.under.1 > 0.0);
            o += &format!(", {}{}{}", if at_me { "pointing " } else if g.what.raised() { "with " } else { "" }, q.calls(&w), if at_me { " at you" } else if g.what.raised() { " raised" } else { " in hand" });
            o += mind(s, id, &w);
        }
        None if x.drawn => o += ", weapon drawn",
        None => {}
    }
    // and what hangs on them, if there is anything to be said about it
    if close && !st.is_other(x.id) {
        for p in slung(s.p(x.id), x.arm.map(|g| g.piece)).into_iter().flatten() {
            let w = p.facts();
            let m = mind(s, id, &w);
            if !m.is_empty() {
                o += &format!(", {} {}{m}", q.calls(&w), if p.class.is_long() { "over the shoulder" } else { "at the hip" });
            }
        }
    }
    o
}

/// What weapons are doing to them at this moment, and what they have not got over.
pub fn beset(st: &Stage, id: Id) -> String {
    let (s, q, now) = (&st.soc, st.soc.p(id), st.soc.clock.t);
    let mut o = String::new();
    if let Some(a) = st.get(id) {
        if let Some((x, g)) = st.shade(a.under.0).filter(|_| a.under.0 != 0 && a.under.1 > 0.05).and_then(|x| Some((x, x.arm?))) {
            let w = g.piece.facts();
            let who = prompt::called(s, id, x.id);
            let like = q.tie(x.id).map_or(0.0, |t| t.like);
            o += &format!("\nAt this moment {who} is pointing {} at you. {}", q.calls(&w), if !q.sees_weapon(&w) { "You do not know what it is, and have no reason to be afraid of it." } else if q.flinches(&w, now) > 0.18 { "You know what it does: you have had it done to you. You would do nearly anything not to have it again." } else if like > 0.5 { "You do not believe they mean it." } else { "You know what it can do." });
        }
        if let Some(w) = a.wield.facts() {
            let to = if a.wield.what.raised() { ", and it is raised" } else if a.wield.what == Do::Puzzle { ", and cannot make out how it works" } else if w.piece.class.flies() && a.wield.load == 0 { ", and it is empty" } else { "" };
            o += &format!("\nYou have {} in your hand{to}.", called(&w));
        }
    }
    // ---- the body
    let b = &q.body;
    let dead: Vec<&str> = ["left arm", "right arm", "left leg", "right leg"].into_iter().zip(b.limp).filter(|l| l.1 > 0.25).map(|l| l.0).collect();
    if !dead.is_empty() {
        o += &format!("\nYour {} {} and will not do what you tell {}.", dead.join(" and your "), if dead.len() > 1 { "hang dead" } else { "hangs dead" }, if dead.len() > 1 { "them" } else { "it" });
    }
    for (yes, t) in [
        (b.alight > 0.1, "You are on fire."),
        (b.acid > 0.1, "Something on your skin is eating into it and will not stop."),
        (b.shock > 0.2, "The current is still in your muscles. Your teeth chatter, and words come out in pieces."),
        (b.chill > 0.3, "You are half frozen, and stiff with it."),
        (b.ring > 0.3, "Your ears are ringing so loudly that you hardly hear what is said to you."),
    ] {
        if yes {
            o += &format!("\n{t}");
        }
    }
    // ---- and what is not over
    let v = s.troubles(id);
    for (i, (k, d)) in v.iter().take(2).filter(|d| d.0 > 0.10).enumerate() {
        o += &format!("\n{} {}.", if i > 0 { "And you were" } else if *k > 0.45 { "You cannot get over this: you were" } else { "Something was done to you that still comes back: you were" }, s.trouble(id, d));
    }
    if q.memory.iter().any(|m| m.act == Deed::Nightmare && m.by == id && now - m.when < 2.0 * crate::time::DAY) {
        o += " You dream of it.";
    }
    if q.adult(&s.clock) {
        if let Some(l) = s.longing(id).filter(|_| q.lore.wish.is_some_and(|w| w.want > 0.3)) {
            o += &format!("\nYou cannot get {l}{} out of your head.", if l.contains(", which") { "," } else { "" });
        }
    }
    o
}

/// What they know about weapons, and what they think of their own: for those to whom it is any matter.
pub fn schooled(s: &Society, id: Id) -> String {
    let (q, now) = (s.p(id), s.clock.t);
    let own: Vec<_> = q.bag.iter().filter(|x| x.arms().is_some_and(|p| !p.class.is_tool())).filter_map(|x| x.facts()).collect();
    if !q.adult(&s.clock) || own.is_empty() && !q.role.armed() && q.role != Role::Smith {
        return String::new();
    }
    let [well, some, none] = s.schooling(id);
    let list = |v: &[&str]| folk::list(&v.iter().take(3).map(|x| x.to_string()).collect::<Vec<_>>());
    let mut o = String::new();
    if !well.is_empty() {
        o += &format!(" You are good with {}.", list(&well));
    } else if !some.is_empty() {
        o += &format!(" You would more or less manage with {}.", list(&some));
    }
    if !none.is_empty() && !well.is_empty() {
        o += &format!(" Of {} you know nothing.", list(&none));
    }
    if let Some((k, w)) = own.iter().map(|w| (q.fancy(w, now), w)).max_by(|a, b| a.0.abs().total_cmp(&b.0.abs())).filter(|w| w.0.abs() > 0.4) {
        o += &if k > 0.0 { format!(" You are proud of {}.", bloom_arms::name::the(w)) } else { format!(" You are ashamed of {}.", bloom_arms::name::the(w)) };
    }
    o
}

/// Which of the weapons on somebody is meant: by its name, near enough, or by its kind. Whole words only: nobody who
/// asks for a bowl of soup means the bow.
pub fn which(q: &Person, name: &str) -> Option<Piece> {
    let words = |t: &str| -> Vec<String> { t.to_lowercase().replace(['‘', '’', '\'', '"', '“', '”'], "").split(|c: char| !c.is_alphanumeric()).filter(|w| !matches!(*w, "" | "a" | "an" | "the" | "my" | "your" | "their" | "by" | "of" | "called")).map(str::to_string).collect() };
    let t = words(name);
    if t.is_empty() || t.iter().all(|w| w.len() < 3) {
        return None;
    }
    let v: Vec<_> = q.bag.iter().filter(|s| !s.locked()).filter_map(|s| s.facts().map(|f| f.piece)).collect();
    let all = |a: &[String], b: &[String]| !a.is_empty() && a.iter().all(|w| b.contains(w));
    let of = |f: &dyn Fn(&Piece) -> bool| v.iter().copied().find(|p| f(p));
    let n = |p: &Piece| words(&p.facts().name);
    of(&|p| n(p) == t)
        .or_else(|| of(&|p| all(&n(p), &t) || all(&t, &n(p))))
        .or_else(|| of(&|p| { let c = words(p.class.name()); all(&c, &t) || all(&t, &c) }))
        .or_else(|| of(&|p| !p.class.is_tool() && t.iter().any(|w| matches!(w.as_str(), "gun" | "weapon") || w == "blade" && p.class.base().harm == How::Edge)))
}

impl Stage {
    /// Something that is not a person: a beast, a machine.
    fn is_other(&self, id: Id) -> bool {
        id == 0 || self.beast(id).is_some() || crate::life::beast::is_beast(id)
    }

    /// Hold on to somebody on the stage while something is done with them.
    fn with<T>(&mut self, id: Id, f: impl FnOnce(&mut Stage, &mut Live) -> T) -> Option<T> {
        let i = self.at.get(&id).copied()?;
        let mut a = self.live[i].take()?;
        let v = f(self, &mut a);
        self.live[i] = Some(a);
        Some(v)
    }

    /// Take one out, put it up, let it fall, hold it on somebody, hand it over, or give it back.
    /// `to` is whoever was named, if they are near enough for it.
    pub(super) fn take_arms(&mut self, who: Id, act: &str, name: &str, to: Option<Id>, talk: Option<&mut Parley>) -> String {
        let clock = self.soc.clock;
        let q = self.soc.p(who);
        if !q.adult(&clock) || q.role == Role::Stock {
            return "No. You would not touch one.".into();
        }
        let named = which(q, name);
        if !name.is_empty() && named.is_none() && act != "refuse" {
            return format!("You have no {name} on you.");
        }
        let hand = q.body.arms();
        let act = act.to_lowercase();
        let act = act.trim();
        // ---- giving
        if matches!(act, "hand over" | "give") {
            let Some(p) = named.or_else(|| self.get(who).and_then(|a| a.wield.piece)) else { return "You have none to give.".into() };
            let Some(to) = to else { return "They are not close enough to hand anything to.".into() };
            return self.gives_away(who, to, p);
        }
        if act == "refuse" {
            return self.give_back(who, named);
        }
        // ---- the rest needs a hand
        if self.get(who).is_none() {
            return "There is nobody here to see it.".into();
        }
        if self.get(who).is_some_and(|a| a.bound != Bound::Free) {
            return "Your hands are not free.".into();
        }
        if hand[0].max(hand[1]) < 0.2 && act != "drop" {
            return "You reach for it, and your hand will not close.".into();
        }
        let slot = |st: &Stage| {
            let q = st.soc.p(who);
            named.and_then(|p| q.bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.arms() == Some(p)))).or_else(|| best_slot(q, 6.0, false))
        };
        match act {
            "draw" | "take out" | "take" => {
                let Some(i) = slot(self) else { return "You have nothing of the sort on you.".into() };
                self.with(who, |st, a| {
                    st.draw(a, i);
                    a.calm = -25.0;
                    let Some(w) = a.wield.facts() else { return "You fumble for it.".to_string() };
                    if a.wield.what == Do::Stow { "You put away what you have in your hand first.".into() } else { format!("You take {} in your hand.", called(&w)) }
                })
                .unwrap_or_default()
            }
            "put away" | "holster" | "stow" => self
                .with(who, |_, a| match a.wield.facts() {
                    Some(w) => { a.wield.stow(); a.drawn = false; format!("You put {} away.", bloom_arms::name::the(&w)) }
                    None => "There is nothing in your hand.".into(),
                })
                .unwrap_or_default(),
            "drop" => self
                .with(who, |st, a| {
                    let Some(w) = a.wield.facts() else { return "There is nothing in your hand.".to_string() };
                    let v = dir_of(a.yaw) * 0.6;
                    st.drop_arm(a, v);
                    format!("You let go of {}. It lies on the ground.", bloom_arms::name::the(&w))
                })
                .unwrap_or_default(),
            "point" | "aim" => {
                let Some(to) = to else { return "They are not here.".into() };
                if !self.soc.p(to).adult(&clock) {
                    return "No. You would not do that.".into();
                }
                let Some(i) = slot(self) else { return "You have nothing to point.".into() };
                let at = if to == PLAYER { Some(self.you.pos + Vec3::Y * 1.3) } else { self.get(to).map(|b| b.pos + Vec3::Y * b.tall * 0.72) };
                let Some(at) = at else { return "They are not here.".into() };
                let said = self.with(who, |st, a| {
                    a.calm = -20.0;
                    if a.wield.piece.is_none() {
                        st.draw(a, i);
                        return ("You take it out. They have seen it.".to_string(), false);
                    }
                    if a.wield.busy() {
                        return ("One thing at a time: it is not ready yet.".into(), false);
                    }
                    a.wield.at = Some(at);
                    a.wield.begin(Do::Aim, 0.0);
                    a.focus = Focus { at, who: to, pull: 1.6, until: st.time + 4.0 };
                    if a.react.is_none() {
                        a.react = React::Gawk { at, who: to, t: 3.0 };
                    }
                    ("You hold it on them.".into(), true)
                });
                let Some((said, held)) = said else { return "You cannot.".into() };
                if held {
                    // to hold a weapon on somebody is something done to them, whoever does it
                    let seen = self.onlookers(&[who, to]);
                    let kind = self.get(who).and_then(|a| a.wield.class()).map_or(String::new(), |c| c.name().to_string());
                    let town = self.soc.p(who).town;
                    self.soc.deed(Deed::Menaced, who, to, town, None, kind);
                    self.soc.wrong(Deed::Menaced, who, to, Deed::Menaced.weigh().0, at.into(), &seen);
                    if let Some(t) = talk {
                        t.hostile = true;
                        t.calmed = false;
                    }
                }
                said
            }
            a => format!("You do not know how to \"{a}\" a weapon."),
        }
    }

    /// Put a price to one in particular: their own, or one they have seen on somebody.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn offer_arms(&mut self, who: Id, to: Id, p: Piece, sells: bool, price: f32, you: bool, near: bool) -> String {
        let clock = self.soc.clock;
        if !self.soc.p(who).adult(&clock) || !self.soc.p(to).adult(&clock) {
            return "No. That is nothing for a child.".into();
        }
        if !near {
            return "They are not here to ask.".into();
        }
        if !sells && self.soc.p(who).coins < price {
            return "You do not have the money.".into();
        }
        let f = p.facts();
        let what = called(&f);
        if to == PLAYER {
            self.next_offer += 1;
            self.offers.retain(|o| o.from != who);
            self.offers.push(super::tools::Offer { id: self.next_offer, from: who, item: id_of(p.class), n: 1, price, sells, work: 0, when: clock.t, piece: Some(p) });
            if !you {
                let g = self.soc.p(who).given.clone();
                let _ = self.tell(who, PLAYER, &if sells { format!("Would you take {what} for {price:.0} coins?") } else { format!("Would you let me have {} for {price:.0} coins?", bloom_arms::name::the(&f)) });
                self.toast(Tone::Word, format!("{g} makes you an offer."));
            }
            return "They are thinking about it.".into();
        }
        // what it is worth to them
        let (seller, buyer) = if sells { (who, to) } else { (to, who) };
        let q = self.soc.p(to);
        let good = if sells { q.fancy(&f, clock.t) > 0.05 && q.bid(&f) >= price } else { q.asks(&f, clock.t).is_some_and(|n| n <= price) };
        if !good || !self.soc.hand_over(seller, buyer, p, price) {
            return format!("{} shakes their head.", self.soc.p(to).given);
        }
        self.out_of_hand(seller, p);
        format!("Done: {what} for {price:.0} coins.")
    }

    /// Hand one in particular to somebody, for nothing.
    pub(super) fn gives_away(&mut self, who: Id, to: Id, p: Piece) -> String {
        let clock = self.soc.clock;
        if !self.soc.p(who).adult(&clock) || !self.soc.p(to).adult(&clock) {
            return "No. That is nothing for a child.".into();
        }
        if !self.soc.hand_over(who, to, p, 0.0) {
            return "They have nowhere to put it.".into();
        }
        let what = called(&p.facts());
        let now = clock.t;
        let t = self.soc.p_mut(to).tie_mut(who, now);
        t.like = (t.like + 0.04 + (p.facts().value + 1.0).ln() * 0.03).min(1.0);
        self.out_of_hand(who, p);
        if to == PLAYER {
            let g = self.soc.p(who).given.clone();
            self.toast(Tone::Gift, format!("{g} gives you {what}."));
        }
        format!("You hand over {what}.")
    }
    /// It is somebody else's now, and not in this one's hand.
    pub(super) fn out_of_hand(&mut self, who: Id, p: Piece) {
        if let Some(a) = self.get_mut(who).filter(|a| a.wield.piece == Some(p)) {
            a.wield = a.wield.bare();
            (a.hold, a.drawn) = ([0; 2], false);
        }
    }
    /// They have been given one, and want no part of it.
    fn give_back(&mut self, who: Id, named: Option<Piece>) -> String {
        let (q, now) = (self.soc.p(who), self.soc.clock.t);
        // whoever gave it to them, if that is not too long ago to be put right
        let gift = |p: &Piece| {
            let n = p.facts();
            let said = called(&n);
            q.memory.iter().rev().find(|m| m.act == Deed::Gift && m.to == who && now - m.when < 60.0 && (m.note == n.name || m.note == said)).map(|m| m.by)
        };
        let got = named.into_iter().chain(q.bag.iter().filter_map(|s| s.piece)).find_map(|p| gift(&p).map(|by| (p, by)));
        self.soc.p_mut(who).lore.wish = None;
        let Some((p, by)) = got else { return "You want nothing to do with it, and let it be seen.".into() };
        if !self.soc.hand_over(who, by, p, 0.0) {
            return "They will not take it back.".into();
        }
        self.out_of_hand(who, p);
        let the = bloom_arms::name::the(&p.facts());
        if by == PLAYER {
            let g = self.soc.p(who).given.clone();
            self.toast(Tone::Gift, format!("{g} gives {the} back to you."));
        }
        format!("You give {the} back.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::med::Part;
    use crate::llm::brain::tests::staged;
    use crate::llm::tools;
    use crate::llm::wire::Call;
    use serde_json::{json, Value};

    fn call(st: &mut Stage, who: Id, a: Value) -> String {
        st.act_on(who, &Call { id: "x".into(), name: "weapon".into(), args: a }, None)
    }
    /// Two people with nothing on them that anybody would be afraid of.
    fn bare(n: usize) -> (Stage, Vec<Id>) {
        let (mut st, ids) = staged(n);
        for i in &ids {
            let q = st.soc.p_mut(*i);
            q.bag = crate::life::item::Bag::sized(16);
            q.lore = Default::default();
            q.role = Role::Baker;
        }
        st.soc.p_mut(PLAYER).bag = crate::life::item::Bag::sized(36);
        (st, ids)
    }

    /// It is told what its own eyes and its own arm tell it, and nothing about weapons where there are none.
    #[test]
    fn told_what_they_could_tell_themselves() {
        let (mut st, ids) = bare(2);
        let (a, b) = (ids[0], ids[1]);
        let now = st.soc.clock.t;
        let quiet = format!("{}{}", prompt::card(&st.soc, a), prompt::scene(&st, a));
        assert!(!["pointing", "revolver", "shock stick", "You are good with", "hangs dead"].iter().any(|w| quiet.contains(w)), "{quiet}");
        // the other one holds something on them, and has done worse before now
        let p = Piece::plain(Class::Stick);
        st.soc.p_mut(b).bag.add(Stack::armed(p));
        let l = st.get_mut(b).expect("there");
        l.wield.take(p, 9, 3.0);
        l.wield.begin(Do::Aim, 0.0);
        st.get_mut(a).expect("there").under = (b, 1.0);
        st.soc.p_mut(a).brand(How::Shock, Some(&p), Part::ForeArmL, b, 0.7, now - 2.0 * crate::time::DAY);
        st.soc.p_mut(a).body.limp[0] = 0.9;
        st.soc.p_mut(a).body.ring = 0.6;
        st.sit_in(0.05);
        st.get_mut(a).expect("there").under = (b, 1.0);
        let l = prompt::scene(&st, a);
        eprintln!("{l}\n");
        for w in ["at you", "terrifies you", "You know what it does", "Your left arm hangs dead", "ears are ringing", "shocked with a shock stick, two days ago in the left forearm"] {
            assert!(l.contains(w), "no \"{w}\" in: {l}");
        }
        assert!(beset(&st, a).len() < 900, "{}", beset(&st, a).len());
        // whoever has never seen the like is not told what it is
        let star = Piece::forge(Maker::Visitor, Class::Ray, 2, &mut bloom_arms::dice::Dice::new(4));
        let (mut st, ids) = bare(2);
        let (a, b) = (ids[0], ids[1]);
        let q = st.soc.p_mut(a);
        (q.culture, q.role) = (0, Role::Farmer);
        q.skills = Default::default();
        st.soc.p_mut(b).bag.add(Stack::armed(star));
        let l = st.get_mut(b).expect("there");
        l.wield.take(star, 9, 3.0);
        l.wield.begin(Do::Aim, 0.0);
        st.sit_in(0.05);
        st.get_mut(a).expect("there").under = (b, 1.0);
        let l = prompt::scene(&st, a);
        assert!(l.contains("some sort of") && l.contains("no reason to be afraid") && !l.contains("ray") && !l.contains("weapon"), "{l}");
        // and whoever carries one is told what they can do with it
        let c = prompt::card(&st.soc, b);
        assert!(c.contains(" manage with") || c.contains(" good with"), "{c}");
    }

    /// Out, up, on somebody, down, away and over: the same hands, and the same rules, as everybody's.
    #[test]
    fn what_a_mind_can_do_with_one() {
        let (mut st, ids) = bare(2);
        let (a, b) = (ids[0], ids[1]);
        let has = |st: &Stage, i: Id| tools::kit(st, i, false, true).iter().any(|t| t.name == "weapon");
        assert!(!has(&st, a), "with nothing on them there is nothing to be done with it");
        let p = Piece::forge(Maker::Union, Class::Revolver, 1, &mut bloom_arms::dice::Dice::new(4));
        st.soc.p_mut(a).bag.add(Stack::armed(p));
        st.soc.p_mut(a).skills[Skill::Aim as usize] = 0.8;
        assert!(has(&st, a));
        assert!(call(&mut st, a, json!({ "do": "draw", "weapon": "trombone" })).contains("You have no trombone"));
        // a hand that will not close closes for nobody
        st.soc.p_mut(a).body.limp = [1.0, 1.0, 0.0, 0.0];
        let l = call(&mut st, a, json!({ "do": "draw" }));
        assert!(l.contains("will not close"), "{l}");
        st.soc.p_mut(a).body.limp = [0.0; 4];
        let l = call(&mut st, a, json!({ "do": "draw", "weapon": "revolver" }));
        assert!(l.starts_with("You take") && st.get(a).is_some_and(|l| l.wield.piece == Some(p)), "{l}");
        for _ in 0..60 {
            st.get_mut(a).expect("there").wield.step(0.05);
        }
        let name = st.soc.p(b).name();
        let l = call(&mut st, a, json!({ "do": "point", "person": name }));
        assert!(l.contains("hold it on them") && st.get(a).is_some_and(|l| l.wield.what == Do::Aim), "{l}");
        assert!(st.soc.p(b).memory.iter().any(|m| m.act == Deed::Menaced && m.by == a && m.note == "revolver"), "it is done to them, whoever does it");
        let l = call(&mut st, a, json!({ "do": "put away" }));
        assert!(l.contains("away") && st.get(a).is_some_and(|l| l.wield.what == Do::Stow), "{l}");
        // given, by either tool, and given back
        let l = call(&mut st, a, json!({ "do": "hand over", "weapon": p.facts().name, "person": name }));
        assert!(l.starts_with("You hand over") && st.soc.p(b).bag.iter().any(|s| s.piece == Some(p)) && st.get(a).is_some_and(|l| l.wield.piece.is_none()), "{l}");
        let l = call(&mut st, b, json!({ "do": "refuse" }));
        assert!(l.contains("back") && st.soc.p(a).bag.iter().any(|s| s.piece == Some(p)), "{l}");
        let l = st.act_on(a, &Call { id: "y".into(), name: "give".into(), args: json!({ "person": "the traveller", "item": "revolver", "count": 1 }) }, None);
        assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.piece == Some(p)), "{l}");
        // let fall, it lies there
        st.soc.p_mut(b).bag.add(Stack::armed(Piece::plain(Class::Sword)));
        call(&mut st, b, json!({ "do": "draw" }));
        let l = call(&mut st, b, json!({ "do": "drop" }));
        assert!(l.contains("on the ground") && st.things.len() == 1 && !has(&st, b), "{l}");
    }

    /// A price is put to one in particular, and it is that one that changes hands.
    #[test]
    fn one_in_particular_is_offered() {
        let (mut st, ids) = bare(1);
        let a = ids[0];
        let mut d = bloom_arms::dice::Dice::new(9);
        let v: Vec<Piece> = (0..2).map(|_| Piece::forge(Maker::Hob, Class::Revolver, 2, &mut d)).collect();
        for p in &v {
            st.soc.p_mut(a).bag.add(Stack::armed(*p));
        }
        st.soc.p_mut(PLAYER).coins = 200.0;
        let had = st.soc.p(a).coins;
        let l = st.act_on(a, &Call { id: "x".into(), name: "offer".into(), args: json!({ "person": "the traveller", "side": "sell", "item": v[1].facts().name, "count": 1, "coins": 60 }) }, None);
        let o = st.offers.last().expect("an offer").clone();
        assert!(o.piece == Some(v[1]) && o.what() == called(&v[1].facts()), "{l}");
        st.settle_offer(o.id, true).expect("done");
        assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.piece == Some(v[1])) && !st.soc.p(PLAYER).bag.iter().any(|s| s.piece == Some(v[0])) && st.soc.p(a).coins == had + 60.0);
    }

    /// Nobody under eighteen is asked to do anything with one, or told what they would like to have.
    #[test]
    fn not_for_the_young() {
        let (mut st, ids) = bare(1);
        let c = st.soc.clock;
        let kid = st.soc.people.iter().skip(2).find(|p| p.alive() && p.age(&c) < 14.0 && p.town == 0).expect("a child").id;
        st.soc.p_mut(kid).bag.add(Stack::armed(Piece::plain(Class::Revolver)));
        assert!(!tools::kit(&st, kid, true, true).iter().any(|t| t.name == "weapon"));
        assert_eq!(call(&mut st, kid, json!({ "do": "draw" })), "No. You would not touch one.");
        assert!(schooled(&st.soc, kid).is_empty());
        st.soc.p_mut(ids[0]).bag.add(Stack::armed(Piece::plain(Class::Knife)));
        st.soc.p_mut(ids[0]).bag.add(Stack::armed(Piece::plain(Class::Sword)));
        let n = st.soc.p(kid).name();
        let l = st.gives_away(ids[0], kid, Piece::plain(Class::Sword));
        assert!(l.contains("nothing for a child") && !st.soc.p(kid).bag.iter().any(|s| s.arms().is_some_and(|p| p.class == Class::Sword)), "{n}: {l}");
    }
}
