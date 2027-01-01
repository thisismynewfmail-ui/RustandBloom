//! Holding something out to somebody, and asking whose it is.
//!
//! One can go about with an arm that was somebody's, and with somebody's head; and people have eyes. Whoever knows that one says so before
//! anything else is said ([`Parley::at_the_sight`]). Whoever is asked answers out of what they know, and out of nothing else ([`Ken`]): what
//! it was called and where it worked, who has the papers, that it is going about at this moment without that arm. Whose it is wants it
//! back, and can have it (`Come::Give`). And for somebody who has never seen it before it is what such a thing is to them
//! (`clockwork::regard`): somebody, whom nobody has introduced; something that ought to be taken away, and at once; or four coins.

use super::berth::Bear;
use super::clockwork::{regard, word};
use super::coax::Come;
use super::item::Stack;
use super::person::{Id, *};
use super::say::{art, count, round, whom};
use super::society::Society;
use super::stage::*;
use super::talk::{cap, tone, Ask, Choice, Parley, Upshot};
use crate::droid::{book, Limb, Seat};
use crate::rng::Rng;
use glam::Vec3;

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
        Ken::Mine => &["That's. No. I'm here. Are you sure?"],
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
        Ken::Theirs if warm > 0.05 => &["That's {it}'s {part}. Where did you get that? {They}'s been going about without it, and saying that it's quite all right.", "That's off our {it}. I'd know it anywhere. There's a chip in it that nobody has ever owned up to. Give it here."],
        Ken::Theirs => &["That's off mine. {They} cost what {they} cost with that on. I'll have it back, thank you."],
        Ken::House => &["That's {it}'s, that is. {owner}'s {it}. I'd not go up and down the street with it."],
        Ken::Mine => &["That's mine. That's my {limb}. I had been wondering where it was being.", "Oh. That's me. That is the other end of me. Would you turn it over? Yes. That's me."],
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

/// What somebody makes of it: whoever was made themselves does not have to be asked twice whether it is somebody.
fn makes_of(s: &Society, who: Id, it: Option<Id>) -> (f32, f32) {
    if s.p(who).made() { (0.4, 0.1) } else { regard(s, who, it) }
}
/// What somebody says to whom a head is held out: one of those who were made, in the player's hands.
fn says_of_a_head(s: &Society, who: Id, it: Id, r: &mut Rng) -> String {
    let (warm, uneasy) = makes_of(s, who, Some(it));
    let o = s.p(it);
    let Some(d) = &o.droid else { return "Hm.".into() };
    let k = ken(s, who, it);
    let works = o.post.is_some() && !matches!(o.role, Role::None | Role::Servant);
    let l = *r.pick(of_a_head(k, warm, uneasy, works, d.owned(), d.on, s.p(who).tie(it).map_or(0.0, |t| t.like)));
    tone(cap(&Told { s, who, it, limb: d.head, thing: warm < -0.12 }.fill(l)), s.p(who), r)
}
/// And some other part, which was somebody's.
fn says_of_a_part(s: &Society, who: Id, limb: Limb, r: &mut Rng) -> String {
    let it = limb.first;
    let k = ken(s, who, it);
    let (warm, uneasy) = makes_of(s, who, (k != Ken::Not).then_some(it));
    let o = (k != Ken::Not).then(|| s.p(it));
    let without = o.and_then(|o| o.droid.as_ref()).is_some_and(|d| d.lacks().any(|x| limb.seat.goes(x)));
    let q = s.p(who);
    // (those who have had such a thing on a bench, and those in whose streets they are built)
    let trade = matches!(q.role, Role::Mechanic | Role::Engineer | Role::Smith) || book::MAKERS.contains(&q.culture) && !matches!(q.role, Role::Child) && limb.seed % 3 == 0;
    let l = *r.pick(of_a_part(k, warm, uneasy, o.is_none_or(|o| o.alive()), without, trade, limb.seat.arm()));
    tone(cap(&Told { s, who, it, limb, thing: warm < -0.12 }.fill(l)), s.p(who), r)
}

/// What somebody means who holds a head or an arm out and puts it in their own words.
pub(super) fn meant(t: &str) -> Option<Ask> {
    let t = super::talk::bare(t);
    let has = |v: &[&str]| v.iter().any(|w| t.contains(&format!(" {w} ")));
    Some(match () {
        _ if has(&["belongs to you", "belong to you", "is yours", "this is your", "have her back", "have him back", "have it back", "brought her back", "brought him back", "brought it back", "bring her back", "bring him back", "bringing her back", "bringing him back", "give it back to you", "giving it back"]) => Ask::GiveBack,
        _ if has(&["this face", "that face", "know her", "know him", "seen her", "seen him", "who is this", "who's this", "who was this", "who was she", "who was he", "whose head"]) => Ask::Face,
        _ if has(&["whose arm", "whose leg", "whose hand", "whose was this", "whose was it", "whose is this", "whose is it", "whose are these"]) => Ask::WhoseWas,
        _ => return None,
    })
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
        if !matches!(ask, Ask::Face | Ask::WhoseWas | Ask::GiveBack) {
            return None;
        }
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
    /// on again, if the one that it was made for stands there without it, and into their bag, if not. There is something in it for whoever
    /// brings it, whether they had looked at the board or not.
    pub(super) fn gives_back(&mut self, to: Id) -> Result<String, String> {
        let now = self.soc.clock.t;
        let mut r = self.rng.fork("given back");
        let name = self.soc.p(to).given.clone();
        const NOTHING: &str = "There is nothing in your hands to give.";
        let (it, mut coins) = if let Some(id) = self.in_hand(PLAYER) {
            self.leaves_the_stage(id);
            self.soc.ticket_gone(PLAYER, id);
            self.soc.brings(PLAYER, id, Some(Bear::Return(to)), &mut r);
            let q = self.soc.p_mut(id);
            q.note(now, format!("I am at home. The traveller brought me, in both hands, and {name} took me out of them."), 0.7, vec![PLAYER, to]);
            q.mood.add("joy", 0.4);
            let t = q.tie_mut(PLAYER, now);
            (t.like, t.trust) = ((t.like + 0.2).min(1.0), (t.trust + 0.25).min(1.0));
            (self.soc.p(id).given.clone(), self.soc.brought_back(id, PLAYER))
        } else {
            let l = *self.part_in_hand().filter(|l| l.limb.soul == 0).ok_or(NOTHING)?;
            let (of, slot) = (l.limb.first, self.you.slot);
            // (whoever it was made for may be standing there without it)
            let at = self.soc.p(of).droid.as_ref().filter(|_| self.soc.p(of).alive()).and_then(|d| d.place_for(&l).ok());
            let by = of == to || self.shade(of).map(|s| s.pos).zip(self.get(to).map(|a| a.pos)).is_some_and(|(a, b)| (a - b).length() < 6.0);
            if !at.filter(|_| by).is_some_and(|at| self.fit_part(PLAYER, of, at, slot).is_ok()) {
                let stack = self.soc.p_mut(PLAYER).bag.slots.get_mut(slot).and_then(|s| s.take()).ok_or(NOTHING)?;
                if let Some(left) = self.soc.p_mut(to).bag.add(Stack { owner: 0, ..stack }) {
                    // (with their arms full it is put down at their feet)
                    let at = self.get(to).map_or(self.you.pos, |a| a.pos) + Vec3::Y * 0.4;
                    self.drop_at(left, at, Vec3::ZERO);
                }
                let town = self.soc.p(to).town;
                self.soc.deed(Deed::Kind, PLAYER, to, town, None, String::new());
            }
            (format!("the {}", l.limb.plain()), 0.0)
        };
        // (it was not for the money. But they would not hear of it)
        if coins <= 0.0 && !self.soc.p(to).made() {
            coins = (self.soc.p(to).coins * 0.06).clamp(0.0, 9.0).floor();
            self.soc.p_mut(to).coins -= coins;
            self.soc.p_mut(PLAYER).coins += coins;
        }
        let q = self.soc.p_mut(to);
        q.mood.anger *= 0.4;
        let t = q.tie_mut(PLAYER, now);
        (t.like, t.trust, t.known) = ((t.like + 0.12).min(1.0), (t.trust + 0.22).min(1.0), (t.known + 0.08).min(1.0));
        Ok(if coins >= 1.0 { format!("{name} has {it} back. \u{a4}{coins:.0} for you.") } else { format!("{name} has {it} back.") })
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::Task;
    use super::super::dealings::tests::{folk, heart};
    use super::super::item::Bag;
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::{Class, Lump};
    use crate::time::DAY;

    /// The player, with room in the bag, and beside them one who is only a head, or is short of an arm.
    fn scene(class: Class, off: Seat) -> (Stage, Id, Lump, Vec<Id>) {
        let mut st = Stage::new(world(5), floor());
        let it = one(&mut st.soc, class);
        // (the first of them is to have it, and none of the others is of the same house: whoever is may take it for them)
        let mut v = folk(&mut st.soc, it, 20);
        let own = v[0];
        st.soc.give_android(it, own);
        let house = |s: &Society, i: Id| s.p(i).home.map(|h| (h.town, h.lot));
        v.retain(|i| *i == own || !st.soc.has_the_say(*i, it) && house(&st.soc, *i) != house(&st.soc, own));
        v.truncate(6);
        st.soc.people[PLAYER as usize].died = None;
        st.soc.p_mut(PLAYER).bag = Bag::sized(24);
        st.you = You { pos: Vec3::new(6.0, 64.0, 5.0), eye: Vec3::new(6.0, 65.6, 5.0), here: true, ..Default::default() };
        let l = st.soc.p_mut(it).droid.as_deref_mut().expect("made").take(off).expect("it had one");
        let mut l = l;
        l.limb.first = it;
        st.soc.refit(it);
        (st, it, l, v)
    }
    fn ask(st: &mut Stage, p: &mut Parley, a: Ask, r: &mut Rng) -> String {
        let c = p.choices(&st.soc).into_iter().find(|c| c.ask == a).unwrap_or_else(|| panic!("{a:?} is not offered"));
        p.say(&mut st.soc, &Choice { check: None, ..c }, r);
        p.said.last().expect("an answer").1.clone()
    }

    /// Everything that can be said of a head or an arm that is held out can be said by anybody, with no gap in it.
    #[test]
    fn there_is_always_something_to_say_to_it() {
        let mut s = world(5);
        let mut r = Rng::new(6);
        let ids: Vec<Id> = Class::ALL.into_iter().map(|c| one(&mut s, c)).collect();
        let v = folk(&mut s, ids[0], 40);
        let now = s.clock.t;
        let mut said = std::collections::BTreeSet::new();
        for (k, w) in v.iter().copied().enumerate() {
            let it = ids[k % 5];
            heart(&mut s, w, [0.05, 0.5, 0.95][k % 3]);
            match k % 4 {
                0 => s.give_android(it, w),
                1 => { let t = s.p_mut(w).tie_mut(it, now); (t.known, t.like) = (0.6, [0.5, -0.5][k % 2]) }
                _ => {}
            }
            let head = s.p(it).droid.as_ref().expect("made").head;
            for _ in 0..12 {
                let mut l = vec![says_of_a_head(&s, w, it, &mut r)];
                for seat in &Seat::ALL[1..] {
                    l.push(says_of_a_part(&s, w, Limb { seat: *seat, soul: 0, first: if k % 3 == 0 { 0 } else { it }, seed: k as u32, ..head }, &mut r));
                }
                for l in l {
                    assert!(!l.contains(['{', '}']) && l.ends_with(['.', '?', '!']) && !l.contains("  "), "{l}");
                    assert!(!l.to_lowercase().contains("machine"), "{l}");
                    said.insert(l);
                }
            }
        }
        eprintln!("{} things said of what is held out, such as:", said.len());
        said.iter().step_by(7).for_each(|l| eprintln!("  {l}"));
        assert!(said.len() > 60);
    }

    /// With somebody's head in one's hands: whose it is says so before anything else is said; whoever knows it says what it was, and where; and it
    /// can be given back, and there is something in it for whoever does.
    #[test]
    fn whose_head_that_is() {
        let (mut st, it, _, v) = scene(Class::Nandroid, Seat::Torso);
        let (owner, friend, stranger) = (v[0], v[1], v[2]);
        let now = st.soc.clock.t;
        st.soc.p_mut(it).droid.as_deref_mut().expect("made").owner = owner;
        st.soc.p_mut(it).droid.as_deref_mut().expect("made").firm = None;
        let t = st.soc.p_mut(owner).tie_mut(it, now);
        (t.like, t.known) = (0.6, 0.9);
        st.soc.p_mut(owner).coins = 200.0;
        st.soc.p_mut(friend).tie_mut(it, now).known = 0.5;
        for (k, i) in v.iter().enumerate() { st.put_here(*i, Vec3::new(3.0 - k as f32, 64.0, 5.0)) }
        st.put_here(it, Vec3::new(6.0, 64.0, 4.5));
        st.lift(PLAYER, it).expect("up");
        let name = st.soc.p(it).given.clone();
        let mut r = Rng::new(3);
        let c = st.carried(owner);
        assert_eq!((c.head, c.part), (it, None));
        let mut p = Parley::open_armed(&st.soc, owner, false, c, &mut r);
        eprintln!("theirs: {}", p.said[0].1);
        assert!(p.said[0].1.contains(&name) && p.choices(&st.soc).iter().any(|c| c.ask == Ask::GiveBack));
        let c = st.carried(friend);
        let mut q = Parley::open_armed(&st.soc, friend, false, c, &mut r);
        assert!(q.said[0].1.contains(&name), "{}", q.said[0].1);
        let l = ask(&mut st, &mut q, Ask::Face, &mut r);
        eprintln!("known: {l}");
        assert!(l.contains(&name) && st.soc.p(PLAYER).tie(it).is_some_and(|t| t.known >= 0.08) && q.choices(&st.soc).iter().all(|c| !matches!(c.ask, Ask::GiveBack | Ask::Face)));
        let c = st.carried(stranger);
        let mut q = Parley::open_armed(&st.soc, stranger, false, c, &mut r);
        let l = ask(&mut st, &mut q, Ask::Face, &mut r);
        eprintln!("never seen: {l}");
        assert!(!l.contains(&name));
        // somebody has put up a bill for it, and here it is
        let id = st.soc.ask_for(owner, st.soc.p(owner).town, Task::Return { who: it }, 20.0, "GONE FROM HOME".into(), super::super::board::How::Board, 0).expect("they can pay");
        let (coins, trust) = (st.soc.p(PLAYER).coins, st.soc.p(owner).tie(PLAYER).map_or(0.0, |t| t.trust));
        let l = ask(&mut st, &mut p, Ask::GiveBack, &mut r);
        eprintln!("given back: {l}");
        let done = p.acts.pop().expect("something to be done");
        let Upshot::Droid(c) = done else { panic!("{done:?}") };
        let l = st.come_of(owner, c).expect("it is taken");
        eprintln!("{l}");
        assert!(st.in_hand(PLAYER).is_none() && st.soc.p(PLAYER).bag.iter().all(|s| s.lump.is_none()), "nobody has it in both hands any more");
        assert!(st.soc.p(it).droid.as_ref().is_some_and(|d| d.owner == owner && d.berth.bearer().is_none()) && st.soc.p(it).journal.iter().any(|n| n.text.contains("I am at home")));
        assert!(st.soc.notice(id).is_none() && st.soc.p(PLAYER).coins >= coins + 20.0 && st.soc.p(owner).tie(PLAYER).is_some_and(|t| t.trust > trust + 0.2));
    }

    /// With an arm: whose it was is said by whoever knew them; and if the one that it was made for is standing there, it goes on again.
    #[test]
    fn whose_arm_that_was() {
        let (mut st, it, l, v) = scene(Class::Basic, Seat::ArmL);
        let (owner, friend) = (v[0], v[1]);
        let now = st.soc.clock.t;
        st.soc.give_android(it, owner);
        st.soc.p_mut(friend).tie_mut(it, now).known = 0.5;
        for (k, i) in v.iter().enumerate() { st.put_here(*i, Vec3::new(3.0 - k as f32, 64.0, 5.0)) }
        let slot = st.soc.p(PLAYER).bag.slots.iter().position(|s| s.is_none()).expect("room");
        st.soc.p_mut(PLAYER).bag.slots[slot] = Some(Stack::part(l));
        st.you.slot = slot;
        let name = st.soc.p(it).given.clone();
        let mut r = Rng::new(8);
        let c = st.carried(friend);
        assert!(c.head == 0 && c.part.is_some_and(|p| p.first == it));
        let mut p = Parley::open_armed(&st.soc, friend, false, c, &mut r);
        eprintln!("{}", p.said[0].1);
        let a = ask(&mut st, &mut p, Ask::WhoseWas, &mut r);
        eprintln!("{a}");
        assert!(p.said[0].1.contains(&name) && a.contains(&name) && p.choices(&st.soc).iter().all(|c| c.ask != Ask::GiveBack));
        // (nobody has anything to say about an empty hand)
        assert!(Parley::at_the_sight(&st.soc, friend, 0, None, &mut r).is_none());
        // with it standing there: on it goes
        st.put_here(it, Vec3::new(4.0, 64.0, 6.0));
        st.glance_for_test();
        let c = st.carried(owner);
        let mut p = Parley::open_armed(&st.soc, owner, false, c, &mut r);
        let _ = ask(&mut st, &mut p, Ask::GiveBack, &mut r);
        let Some(Upshot::Droid(c)) = p.acts.pop() else { panic!("nothing to be done") };
        eprintln!("{}", st.come_of(owner, c).expect("it is taken"));
        let on = st.soc.p(it).droid.as_ref().is_some_and(|d| d.has(Seat::ArmL));
        let in_bag = st.soc.p(owner).bag.iter().any(|s| s.lump.is_some());
        assert!((on || in_bag) && st.soc.p(PLAYER).bag.slots[slot].is_none(), "on {on}, in the bag {in_bag}");
    }

    /// The bill can be answered: by whoever brings it back to where it belongs. Whoever had it all along has the pleasure, and nothing else.
    #[test]
    fn gone_from_home_and_back_again() {
        let mut s = world(5);
        let it = one(&mut s, Class::Nandroid);
        let mut v = folk(&mut s, it, 12);
        s.give_android(it, v[0]);
        // (it may go along with anybody of the house; somebody who is not of it is meant)
        v[1] = v[2..].iter().copied().find(|i| !s.has_the_say(*i, it)).expect("somebody from elsewhere");
        s.p_mut(v[0]).coins = 300.0;
        s.people[PLAYER as usize].died = None;
        s.people[PLAYER as usize].coins = 0.0;
        s.p_mut(it).follows = v[1];
        s.missed(it);
        let n = s.notices.iter().find(|n| n.task == Task::Return { who: it }).expect("it is written up").clone();
        eprintln!("{}: {}", n.terms(&s), n.text);
        assert!(n.terms(&s).contains(&s.p(it).given) && n.pay >= 1.0);
        s.take_on(PLAYER, n.id).expect("anybody may");
        let mine = |s: &Society| s.notice(n.id).cloned().expect("it is in one's pocket");
        assert!(!s.done(&mine(&s)) && s.hand_in(n.id).is_err(), "it is still behind somebody");
        s.p_mut(it).follows = 0;
        assert!(!s.done(&mine(&s)), "it is nobody's shadow any more, and stands in the square");
        let h = s.p(it).post.or(s.p(it).home).expect("somewhere that it belongs");
        let at = s.entry((h.town, h.lot));
        s.errands[it as usize] = None;
        s.p_mut(it).at = at;
        assert!(s.done(&mine(&s)), "it is at home, and nobody's shadow");
        assert!(s.hand_in(n.id).is_ok_and(|p| p == n.pay) && s.p(PLAYER).coins == n.pay && s.p(v[0]).tie(PLAYER).is_some_and(|t| t.trust > 0.1));
        // the same again, by somebody who is known to have led it away
        let now = s.clock.t;
        s.p_mut(v[0]).memory.clear();
        s.p_mut(it).follows = PLAYER;
        s.missed(it);
        let n = s.notices.iter().find(|n| n.task == Task::Return { who: it }).expect("again").clone();
        s.p_mut(v[0]).memory.clear();
        s.p_mut(v[0]).remember(Memory { when: now, act: Deed::Stole, by: PLAYER, to: v[0], place: n.town, feel: -0.5, sure: 1.0, from: 0, note: String::new() });
        s.take_on(PLAYER, n.id).expect("nobody asks");
        s.p_mut(it).follows = 0;
        let coins = s.p(PLAYER).coins;
        assert!(s.hand_in(n.id) == Ok(0.0) && s.p(PLAYER).coins == coins && s.notice(n.id).is_none());
        // a head that has gone off in somebody's bag is gone as well, and there is a bill for that
        s.p_mut(v[0]).memory.clear();
        let b = s.p(it).droid.as_ref().expect("made").berth;
        s.p_mut(it).droid.as_deref_mut().expect("made").berth = crate::droid::Berth::Bagged(PLAYER);
        s.missed(it);
        assert!(s.notices.iter().any(|n| n.task == Task::Return { who: it }));
        s.p_mut(it).droid.as_deref_mut().expect("made").berth = b;
        s.notices.retain(|n| n.task != Task::Return { who: it });
        // and if it comes back by itself the bill comes down
        s.p_mut(v[0]).memory.clear();
        s.p_mut(it).follows = v[1];
        s.missed(it);
        assert!(s.notices.iter().any(|n| n.task == Task::Return { who: it }));
        s.p_mut(it).follows = 0;
        s.clock.t += 0.5 * DAY;
        s.pin_up(n.town);
        assert!(s.notices.iter().all(|n| n.task != Task::Return { who: it }));
    }
}
