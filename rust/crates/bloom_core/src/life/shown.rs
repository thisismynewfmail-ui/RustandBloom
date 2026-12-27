//! Holding something out to somebody, and asking whose it is.
//!
//! One can go about with an arm that was somebody's, and with somebody's head; and people have eyes. Whoever knows that one says so before
//! anything else is said ([`Parley::at_the_sight`]). Whoever is asked answers out of what they know, and out of nothing else ([`Ken`]): what
//! it was called and where it worked, who has the papers, that it is going about at this moment without that arm. Whose it is wants it
//! back, and can have it (`Come::Give`). And for somebody who has never seen it before it is what such a thing is to them
//! (`clockwork::regard`): somebody, whom nobody has introduced; something that ought to be taken away, and at once; or four coins.

use super::clockwork::{regard, word};
use super::coax::Come;
use super::person::{Id, *};
use super::say::{art, count, round, whom};
use super::society::Society;
use super::stage::*;
use super::talk::{cap, Ask, Choice, Parley, Upshot};
use crate::droid::{book, Berth, Limb, Lump, Seat};
use crate::rng::Rng;

type Lines = &'static [&'static str];

/// How somebody comes to know one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ken {
    /// it is theirs, or it is part of one that is; or it is about the same house
    Theirs,
    House,
    /// they know it, from wherever that is
    Known,
    /// it is a part of their own
    Mine,
    Not,
}
fn ken(s: &Society, who: Id, it: Id) -> Ken {
    if it == 0 || it as usize >= s.people.len() || !s.p(it).made() {
        return Ken::Not;
    }
    let (q, o) = (s.p(who), s.p(it));
    let boss = o.droid.as_ref().map_or(0, |d| d.owner);
    let kin = |w: Id| w != 0 && (w == q.partner || w == q.mother || w == q.father || q.children.contains(&w));
    match () {
        _ if it == who => Ken::Mine,
        _ if boss == who => Ken::Theirs,
        _ if kin(boss) => Ken::House,
        _ if q.tie(it).is_some_and(|t| t.known > 0.1) => Ken::Known,
        _ => Ken::Not,
    }
}

/// What somebody says who has a head held out to them. `{it}` `{they}` `{them}` `{They}`; `{owner}` who has the papers, `{place}` where it
/// worked and `{job}` what as; `{worth}` what it would fetch.
fn of_a_head(k: Ken, warm: f32, uneasy: f32, works: bool, owned: bool, on: bool, like: f32) -> Lines {
    match k {
        Ken::Theirs if warm > 0.05 => &["That's {it}. That's {it}'s head. Where's the rest of {them}? What have you DONE?", "Give {them} here. Give {them} to me. {it}? It's all right, {it}. It's me."],
        Ken::Theirs => &["That's mine, that is. I've the papers for it. That's {worth} coins' worth of mine that you're holding by the ears.", "That's ours. {it}. I'd like to hear how you come by it. Slowly, so that I can remember it."],
        Ken::House => &["That's {owner}'s. That's {it}. Does {owner} know? Oh, put {them} down. Put {them} down gently."],
        Ken::Known if like < -0.2 => &["{it}. I'd know that face anywhere. I've crossed the road for it often enough. It looks smaller."],
        Ken::Known if works => &["That's {it}. {They} was the {job}, at {place}. What's become of the rest of {them}?", "{it}, from {place}. {They}'s always got a word for one. Has {they} said anything? Is {they} all right in there?"],
        Ken::Known if owned => &["I know {them}. That's {it}. {owner} has the papers, if it's the papers that you're worried about. I'd be worried about {owner}."],
        Ken::Known => &["That's {it}. {They} hasn't got anybody. {They}'s got you, I suppose. Look at that."],
        _ if warm > 0.18 && on => &["No. Should I? Hello. I'm sorry. Nobody has introduced us.", "I don't know {them}. Have you asked {them}? {They}'s looking right at you."],
        _ if uneasy > 0.42 => &["Take it away. I don't know whose it is. Take it AWAY.", "No. No, I don't. Would you turn it round? The other way. So that it's looking at something else."],
        _ if warm < -0.12 => &["It's a head. They've a shelf of those, down at the yard. {worth} coins, if it's a quiet one.", "What do I look like, the works? Look at the back of the neck. There'll be a number."],
        _ => &["Never seen it before. They all look a bit like that one. What does it say?", "Not from round here. I'd have remembered. I think that I'd have remembered."],
    }
}
/// And who has some other part of one before them. `{it}` whose it was; `{part}` left arm, `{limb}` arm, `{a_limb}` "an arm"; `{model}` and `{state}` for whoever can tell.
#[allow(clippy::too_many_arguments)]
fn of_a_part(k: Ken, warm: f32, uneasy: f32, alive: bool, without: bool, trade: bool, arm: bool) -> Lines {
    match k {
        Ken::Theirs if !alive => &["That was {it}'s. {They} was ours. You'd better give me that. No. I don't know what for."],
        Ken::Theirs if warm > 0.05 => &["That's {it}'s {part}. Where did you get that? {They}'s been going about without it, and saying that it's quite all right.", "That's off our {it}. I'd know it anywhere. {They} held my {limb} with it when I had the stitches out. Give it here."],
        Ken::Theirs => &["That's off mine. {They} cost what {they} cost with that on. I'll have it back, thank you."],
        Ken::House => &["That's {it}'s, that is. {owner}'s {it}. I'd not go up and down the street with it."],
        Ken::Known if !alive => &["That was {it}'s, that {part}. {They} won't be wanting it. Don't wave it about."],
        Ken::Known if without => &["That's {it}'s. {They}'s going about without it, you know. You might ask {them} whether {they} wants it back.", "I know that {limb}. It's {it}'s. It used to be on the end of a tray."],
        Ken::Known => &["That was {it}'s. {They}'s got somebody else's on now. I don't know that {they}'d thank you for showing it to {them}."],
        _ if trade => &["It's off a {model}. {state}. They'd give you {worth} for it at the yard, and not ask, which is how you'd know what they thought.", "{model}. You can tell by the joint. {state}, I'd say. Somebody took it off who was in a hurry."],
        _ if uneasy > 0.42 => &["Can it still. It moved. I saw it move. Put it away.", "Whose is it? No. Don't tell me whose it is."],
        _ if warm > 0.18 && arm => &["Somebody's. That's all that I could tell you. Look, the paint's gone off the thumb. That's from doing the same thing over and over."],
        _ if warm > 0.18 => &["Somebody's. That's all that I could tell you. Somebody's standing about somewhere, a bit to one side."],
        _ if warm < -0.12 && arm => &["It's an arm. You've got two. What do you want with three?"],
        _ => &["It's {a_limb}. What do you want me to say about it?", "You see the same {limb} on a different one every week, down our way. Whose it was, that's another matter."],
    }
}

/// Everything that can be put into the gaps.
struct Told<'a> {
    s: &'a Society,
    who: Id,
    it: Id,
    limb: Limb,
    /// is there any difference between them, to whoever is speaking?
    thing: bool,
}
impl Told<'_> {
    fn fill(&self, t: &str) -> String {
        let (s, l) = (self.s, &self.limb);
        let o = (self.it != 0 && (self.it as usize) < s.people.len()).then(|| s.p(self.it));
        let [they, them, ..] = if self.thing { ["it", "it", "its", "itself"] } else { o.map_or(["it", "it", "its", "itself"], |o| o.spoken_of()) };
        let boss = o.and_then(|o| o.droid.as_ref()).map_or("somebody".to_string(), |d| if d.owner == self.who { "I".into() } else if d.owner != 0 { whom(s, self.who, d.owner) } else { d.firm.map_or("nobody".into(), |l| s.house_of(l)) });
        let part = word(l.seat);
        [
            ("{it}", o.map_or("that one".to_string(), |o| o.given.clone())), ("{they}", they.into()), ("{them}", them.into()), ("{They}", cap(they)), ("{owner}", boss), ("{place}", self.place()), ("{job}", o.map_or("", |o| o.role.title()).to_string()),
            ("{worth}", count(round((l.worth() * 0.45).max(1.0)))), ("{part}", part.into()), ("{limb}", if l.seat == Seat::Torso { "body" } else { l.seat.kind() }.into()), ("{a_limb}", if l.seat == Seat::Torso { "a body".into() } else { art(l.seat.kind()) }), ("{model}", l.model().name.to_string()), ("{state}", cap(l.grade_name())),
        ].iter().fold(t.to_string(), |t, (k, v)| t.replace(k, v))
    }
    fn place(&self) -> String {
        super::dealings::place_of(self.s, self.it)
    }
}

/// What somebody says to whom a head is held out: one of those who were made, in the player's hands.
fn says_of_a_head(s: &Society, who: Id, it: Id, r: &mut Rng) -> String {
    let (warm, uneasy) = regard(s, who, Some(it));
    let o = s.p(it);
    let Some(d) = &o.droid else { return "Hm.".into() };
    let k = ken(s, who, it);
    let works = o.post.is_some() && !matches!(o.role, Role::None | Role::Servant);
    let l = *r.pick(of_a_head(k, warm, uneasy, works, d.owned(), d.on, s.p(who).tie(it).map_or(0.0, |t| t.like)));
    cap(&Told { s, who, it, limb: d.head, thing: warm < -0.12 }.fill(l))
}
/// And some other part, which was somebody's.
fn says_of_a_part(s: &Society, who: Id, limb: Limb, r: &mut Rng) -> String {
    let it = limb.first;
    let k = ken(s, who, it);
    let (warm, uneasy) = regard(s, who, (k != Ken::Not).then_some(it));
    let o = (k != Ken::Not).then(|| s.p(it));
    let without = o.and_then(|o| o.droid.as_ref()).is_some_and(|d| d.lacks().any(|x| limb.seat.goes(x)));
    let q = s.p(who);
    // (those who have had such a thing on a bench, and those in whose streets they are built)
    let trade = matches!(q.role, Role::Mechanic | Role::Engineer | Role::Smith) || book::MAKERS.contains(&q.culture) && !matches!(q.role, Role::Child) && limb.seed % 3 == 0;
    let l = *r.pick(of_a_part(k, warm, uneasy, o.is_none_or(|o| o.alive()), without, trade, limb.seat.arm()));
    cap(&Told { s, who, it, limb, thing: warm < -0.12 }.fill(l))
}

impl Parley {
    /// What somebody says first who sees what the player has in their hands, if that is something that they know, or cannot get past.
    pub(super) fn at_the_sight(s: &Society, with: Id, head: Id, part: Option<Limb>, r: &mut Rng) -> Option<String> {
        if s.p(with).made() || !s.p(with).adult(&s.clock) || head == 0 && part.is_none() {
            return None;
        }
        // (nobody throws dice over it who is not standing before it)
        if head != 0 {
            let (warm, uneasy) = regard(s, with, Some(head));
            let sees = ken(s, with, head) != Ken::Not || r.chance((0.25 + 0.6 * uneasy + 0.4 * warm.max(0.0)).min(0.85));
            return sees.then(|| says_of_a_head(s, with, head, r));
        }
        part.filter(|l| ken(s, with, l.first) != Ken::Not).map(|l| says_of_a_part(s, with, l, r))
    }
    /// Whoever, or whatever, the player has in their hands can be held out to somebody and asked about; and given back to whoever it belongs to.
    pub(super) fn of_what_is_held(&self, s: &Society) -> Vec<Choice> {
        let mut v = vec![];
        let q = s.p(self.with);
        if self.phone || !q.adult(&s.clock) || !s.p(PLAYER).adult(&s.clock) {
            return v;
        }
        let new = |a: Ask| !self.used.contains(&a);
        let (head, part) = (self.arms.head, self.arms.part);
        if head != 0 && head != self.with {
            let [_, them, ..] = s.p(head).spoken_of();
            if new(Ask::Face) {
                v.push(Choice { ask: Ask::Face, text: "Do you know who this is? (hold up the head)".into(), check: None });
            }
            // (whoever has the papers, or has them in the family)
            if new(Ask::GiveBack) && matches!(ken(s, self.with, head), Ken::Theirs | Ken::House) {
                v.push(Choice { ask: Ask::GiveBack, text: format!("Here. I was bringing {them} back."), check: None });
            }
        } else if let Some(l) = part {
            if new(Ask::WhoseWas) {
                v.push(Choice { ask: Ask::WhoseWas, text: format!("Do you know whose {} this was? (hold it out)", if l.seat == Seat::Torso { "body" } else { l.seat.kind() }), check: None });
            }
            if new(Ask::GiveBack) && matches!(ken(s, self.with, l.first), Ken::Theirs | Ken::House | Ken::Mine) {
                v.push(Choice { ask: Ask::GiveBack, text: "Here. You'd better have it.".into(), check: None });
            }
        }
        v
    }
    /// What comes of that. Nothing, if it was something else that was asked.
    pub(super) fn of_it_in_the_hand(&mut self, s: &mut Society, ask: Ask, r: &mut Rng) -> Option<String> {
        let (id, now) = (self.with, s.clock.t);
        let (head, part) = (self.arms.head, self.arms.part);
        let of = if head != 0 { head } else { part.map_or(0, |l| l.first) };
        Some(match ask {
            Ask::Face | Ask::WhoseWas => {
                let k = ken(s, id, of);
                let l = if head != 0 { says_of_a_head(s, id, head, r) } else { says_of_a_part(s, id, part?, r) };
                if k != Ken::Not {
                    // and now the player knows it as well
                    let t = s.p_mut(PLAYER).tie_mut(of, now);
                    t.known = t.known.max(0.08);
                }
                if head != 0 && s.p(head).droid.as_ref().is_some_and(|d| d.on) {
                    // it has heard that; and somebody has asked who it is
                    let q = s.p_mut(head);
                    q.need.company = (q.need.company + 0.05).min(1.0);
                    let t = q.tie_mut(PLAYER, now);
                    t.known = (t.known + 0.02).min(1.0);
                }
                if matches!(k, Ken::Theirs | Ken::House) {
                    let fond = s.p(id).tie(of).map_or(0.0, |t| t.like.max(0.0));
                    let q = s.p_mut(id);
                    q.mood.add("anger", 0.20 + 0.10 * fond);
                    q.mood.add("fear", 0.25 * fond);
                    let t = q.tie_mut(PLAYER, now);
                    t.trust = (t.trust - 0.08 - 0.10 * fond).max(-1.0);
                }
                l
            }
            Ask::GiveBack => {
                self.acts.push(Upshot::Droid(Come::Give(id)));
                let fond = s.p(id).tie(of).map_or(0.0, |t| t.like);
                r.pick(match (head != 0, fond > 0.15) {
                    (true, true) => &["Oh. Oh, come here. Come here, you. Did they carry you all that way? Did you carry {them} all that way?", "I'd laid a place. I know. I know that {they} doesn't. I'd laid it all the same. Thank you."][..],
                    (true, false) => &["Well. That's honest, I'll say that. I'd got as far as asking what a new one costs.", "I'd given {them} up. Put {them} on the table. Not facing me."],
                    (false, true) => &["{They}'ll be so. Well. {They}'ll say that it's quite all right, and then {they}'ll go and stand in the hall for a while. Thank you."],
                    _ => &["That's one thing less to pay for. Obliged to you.", "It goes on again, does it? I expect that it goes on again."],
                }).replace("{them}", s.p(of).spoken_of()[1]).replace("{they}", s.p(of).spoken_of()[0]).replace("{They}", &cap(s.p(of).spoken_of()[0]))
            }
            _ => return None,
        })
    }
}

impl Stage {
    /// Out of the player's hands and into those of whoever has the papers, or lives with whoever has: a head goes home with them; a part goes
    /// on again, if the one that it was made for stands there without it, and into their bag, if not. There is something for whoever brings it.
    pub(super) fn gives_back(&mut self, to: Id) -> Result<String, String> {
        let now = self.soc.clock.t;
        let mut r = self.rng.fork("given back");
        let name = self.soc.p(to).given.clone();
        let it = if let Some(id) = self.in_hand(PLAYER) {
            let it = self.soc.p(id).given.clone();
            self.leaves_the_stage(id);
            self.soc.is_brought(PLAYER, id, &mut r);
            let q = self.soc.p_mut(id);
            q.note(now, format!("I am at home. The traveller brought me back in both hands, and {name} took me out of them."), 0.7, vec![PLAYER, to]);
            q.mood.add("joy", 0.4);
            let t = q.tie_mut(PLAYER, now);
            (t.like, t.trust) = ((t.like + 0.2).min(1.0), (t.trust + 0.25).min(1.0));
            self.soc.brought_back(id, PLAYER);
            it
        } else {
            let Some(l) = self.part_in_hand().filter(|l| l.limb.soul == 0).copied() else { return Err("There is nothing in your hands to give.".into()) };
            let of = l.limb.first;
            let Some(slot) = self.slot_in_hand() else { return Err("There is nothing in your hands to give.".into()) };
            // whoever it was made for may be standing there without it
            let at = self.soc.p(of).droid.as_ref().filter(|_| self.soc.p(of).alive()).and_then(|d| d.place_for(&l).ok());
            let by = self.shade(of).map(|s| s.pos).zip(self.get(to).map(|a| a.pos)).is_some_and(|(a, b)| (a - b).length() < 6.0);
            let Some(stack) = self.soc.p_mut(PLAYER).bag.slots[slot].take() else { return Err("There is nothing in your hands to give.".into()) };
            let n = l.limb.plain();
            match at.filter(|_| by || of == to) {
                Some(at) if self.goes_on(of, l, at) => {}
                _ => { let _ = self.soc.p_mut(to).bag.add(stack); }
            }
            n
        };
        // (it was not for the money. But they would not hear of it)
        let owes = (self.soc.p(to).coins * 0.06).clamp(0.0, 9.0).round();
        let q = self.soc.p_mut(to);
        q.coins -= owes;
        q.mood.anger *= 0.4;
        let t = q.tie_mut(PLAYER, now);
        (t.like, t.trust, t.known) = ((t.like + 0.18).min(1.0), (t.trust + 0.30).min(1.0), (t.known + 0.08).min(1.0));
        let town = q.town;
        self.soc.p_mut(PLAYER).coins += owes;
        self.soc.deed(Deed::Kind, PLAYER, to, town, None, String::new());
        Ok(if owes >= 1.0 { format!("{name} has {it} back. \u{a4}{owes:.0} for you.") } else { format!("{name} has {it} back.") })
    }
    /// On again, there and then. True, if the socket closed on it.
    fn goes_on(&mut self, id: Id, l: Lump, at: Seat) -> bool {
        let now = self.soc.clock.t;
        let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() else { return false };
        if d.berth.fixed() || matches!(d.berth, Berth::Bagged(_)) || d.fit(l, at).is_err() {
            return false;
        }
        d.remember(crate::droid::Past { when: now, what: crate::droid::Change::Fitted, seat: Some(at), limb: Some(l.limb), by: PLAYER });
        let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
        (t.like, t.trust) = ((t.like + 0.18).min(1.0), (t.trust + 0.18).min(1.0));
        self.refit(id);
        true
    }
}
