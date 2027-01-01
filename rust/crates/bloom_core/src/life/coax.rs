//! What can be asked of one of those who were made, and what comes of it.
//!
//! One can ask who it is and whose, what became of its arm, whether it hurts, and what it wants, which is not a thing that it
//! has been asked before. And one can ask it to come along. That is not a matter of finding the right words. It is held where it
//! is by what it is for, by whoever has the papers, by the governor, by somebody small who thinks that the lamp on the landing
//! lights by itself, and by being afraid of the street; and it is drawn away by whoever has kept their word to it, by what it
//! has come to, and by whatever it is that makes one of them look at a door ([`lean`]). A cautious one needs reasons: that
//! somebody will answer for it, that it will be brought back, that its hand will be seen to, that it is not safe where it is.
//! What is promised is remembered (`clockwork::Vow`), and counts for more than anything the next time. A bold one has been
//! waiting for somebody to ask.
//!
//! Whoever has no body cannot come along: it can be taken. It is asked all the same, and may say no; and nobody has to listen.
//!
//! What was agreed is then done to the world by [`Stage::come_of`]: the same functions as for anybody's hands.

use super::clockwork::{perch, regard, said, said_but, span, voice, Case, Cog, Perch, Vowed};
use super::item::Skill;
use super::live::React;
use super::person::{Id, *};
use super::say::{count, round, whom};
use super::society::Society;
use super::stage::*;
use super::talk::{cap, line, Ask, Choice, Parley, Topic, Upshot};
use super::works::Wanted;
use crate::droid::{Berth, Change, Class, Go, Seat};
use crate::rng::Rng;
use crate::time::{DAY, HOUR};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What is in the balance while somebody is being talked round.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Coax {
    /// how far it has been brought round by what was said, over and above what is so
    pub sway: f32,
    /// how often it has been asked to come along and has said no; and has it been given a reason since
    pub refused: u8,
    pub fresh: bool,
    /// the parts of it that have been spoken of
    pub seats: Vec<Seat>,
    /// one of theirs that the player would buy: which, what is asked for it, and how often it has been tried for less
    pub ware: Option<(Id, f32, u8)>,
    /// what it has said already, so that it does not say it twice
    pub heard: Vec<u32>,
}

/// Something that has to be done with it, or to it, as soon as it has been said.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Come {
    /// it comes along, on whatever it goes on; and it goes no further
    Along,
    Home,
    /// into the player's hands; and out of them
    Lift,
    SetDown,
    Off,
    On,
    /// a part out of the player's bag: where it goes, and which place in the bag
    Fit(Seat, u16),
    /// its papers are torn up
    Free,
    /// it is paid for, at the desk; or whoever it belonged to has had the money
    Buy,
    Bought(Id),
    /// out of the player's hands, and back to whoever has the papers, or lives with whoever has (`shown`)
    Give(Id),
    /// what it is in does that (`talk::Ask::Does`)
    Does(u8),
}

/// What it comes to when one of them is asked along: how likely it is to say yes, what speaks for it more than anything else, and
/// what against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    pub odds: f32,
    /// the same before it is cut off at next to nothing and at nearly certain
    pub sum: f32,
    pub why: &'static str,
    pub not: &'static str,
}

/// How bold it is, below nought cautious: as far as it was drawn so, and as far as that has been knocked out of it.
pub fn bold(p: &Person) -> f32 {
    let ph = p.nature();
    let t = &ph.temper;
    let has = |v: &[&str]| v.iter().filter(|w| p.has_tag(w)).count().min(2) as f32;
    (0.55 * (t.open - 0.5) + 0.50 * (0.5 - t.neuro) + 0.25 * (t.extra - 0.5) + 0.10 * has(&["adventurous", "brave", "bold", "curious", "restless"]) - 0.10 * has(&["anxious", "shy", "timid", "cautious", "worrier"])).clamp(-0.5, 0.5)
}

/// How hard its duty has hold of it at this moment, 0 .. 1: what it is there for, how long it has been away from it, and whether there
/// is anything there that it could do.
pub fn pull(m: &Case) -> f32 {
    let t = m.temper();
    let at = match m.perch {
        // a lamp has to be a lamp
        Perch::In(w) => if w.work() { 0.65 } else { 0.1 },
        // (whoever is in something is what it is for)
        Perch::Wrought(_) => 0.9,
        _ if m.portable() => 0.05,
        _ if m.me.role == Role::None => 0.12,
        // whoever has the papers is what it is for
        _ if m.boss_here() => 0.2,
        _ => 1.0,
    };
    (m.d.compelled(t.consc, t.agree) * at * (1.0 + 0.03 * m.away.min(12.0))).clamp(0.0, 1.0)
}

/// Would it come along with somebody who asked it to?
pub fn lean(s: &Society, id: Id, who: Id) -> Option<Lean> {
    let m = Case::new(s, id, who, None)?;
    let (d, me) = (m.d, m.me);
    let bold = bold(me);
    let duty = pull(&m);
    let own = d.owner == who && who != 0;
    let vow = |f: fn(Vowed) -> bool| me.gist().is_some_and(|g| g.vows.iter().any(|v| v.by == who && f(v.what)));
    let (kept, broken) = (m.vows_kept().min(3) as f32, m.vows_broken().min(4) as f32);
    // (somebody who has not kept their word promises whatever they like)
    let word = (1.0 - 0.4 * broken + 0.3 * kept).clamp(0.0, 1.4);
    let boss = if d.owner != 0 && !own { me.tie(d.owner).copied() } else { None };
    let shut_in = matches!(m.perch, Perch::Shelf | Perch::Heap);
    // (of somebody whom it does not know it expects what it has had from the others)
    let people = super::regard::of_people(s, id) * (1.0 - m.known / 0.5).clamp(0.0, 1.0);
    let mut v: Vec<(f32, &'static str)> = vec![
        // ---- for
        (if own { 0.55 } else { 0.0 }, "papers"),
        (0.42 * m.trust.max(0.0) + 0.15 * m.like.max(0.0) + 0.09 * kept + 0.10 * (m.given_by_you() || m.woken_by_you()) as u8 as f32, "trust"),
        (0.45 * (d.dread - 0.25).max(0.0) + if shut_in { 0.45 } else { 0.0 } + if m.perch == Perch::Left { 0.42 } else { 0.0 } + if matches!(m.perch, Perch::In(w) if !w.work()) { 0.15 } else { 0.0 }, "misery"),
        (0.95 * bold.max(0.0), "bold"),
        (if d.owned() { 0.0 } else { 0.18 }, "free"),
        (0.22 * people.max(0.0), "kindness"),
        (0.34 * m.fear * (0.3 + 0.7 * d.govern), "fear"),
        (if vow(|v| v == Vowed::Return) { (0.10 + 0.42 * duty + 0.20 * (-bold).max(0.0)) * word } else { 0.0 }, "return"),
        (if vow(|v| matches!(v, Vowed::Mend | Vowed::Part(_))) { (0.12 + 0.28 * (1.0 - m.worst())) * word } else { 0.0 }, "mending"),
        // ---- and against
        (-0.62 * duty, "duty"),
        (if d.owned() && !own { -0.24 * d.govern } else { 0.0 }, "papers"),
        (0.95 * bold.min(0.0), "caution"),
        (-0.50 * (-m.trust).max(0.0) - 0.30 * (-m.like).max(0.0) - 0.25 * m.fear * (1.0 - d.govern) + 0.26 * people.min(0.0), "distrust"),
        (-0.17 * broken, "broken"),
        (-0.24 * (1.0 - m.known / 0.25).max(0.0) * (1.0 - 1.4 * bold.max(0.0)), "stranger"),
        (boss.map_or(0.0, |t| -0.28 * t.like.max(0.0)) - if !own && m.kids() { 0.16 } else { 0.0 }, "fond"),
        (if matches!(d.go(), Go::Hop | Go::Drag) { -0.16 } else { 0.0 }, "legs"),
        (if d.charge < 0.12 && !m.portable() { -0.40 } else { 0.0 }, "charge"),
        (if m.fixed() { -0.04 } else { 0.0 }, "held"),
    ];
    let odds = 0.40 + s.p(who).skill(Skill::Talk) * 0.25 + v.iter().map(|x| x.0).sum::<f32>();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let pick = |x: Option<&(f32, &'static str)>, ok: fn(f32) -> bool| x.filter(|x| ok(x.0)).map_or("", |x| x.1);
    Some(Lean { odds: odds.clamp(0.02, 0.97), sum: odds, why: pick(v.last(), |x| x > 0.05), not: pick(v.first(), |x| x < -0.05) })
}

/// The parts of it that anybody would ask about, the ones that are not there first.
fn talked_of(m: &Case) -> Vec<(Seat, bool)> {
    let d = m.d;
    let gone: Vec<Seat> = d.lacks().collect();
    let mut v: Vec<(Seat, bool)> = if d.torso.is_none() { vec![(Seat::Torso, true)] } else { gone.into_iter().map(|s| (s, true)).collect() };
    v.extend(Seat::ALL[1..].iter().filter(|s| d.limb(**s).is_some_and(|l| l.first != m.me.id && (!l.same_make(&d.head) || l.seat != **s))).map(|s| (*s, false)));
    v
}
/// Something in the player's bag that would go on it, and where: the best there is of what is wanted most.
fn would_fit(s: &Society, m: &Case) -> Option<(Seat, u16, String)> {
    s.p(PLAYER).bag.slots.iter().enumerate().filter_map(|(i, x)| {
        let l = x.as_ref()?.lump.as_deref()?;
        let at = m.d.place_for(l).ok()?;
        // (a left arm for a right shoulder is better than nothing)
        let need = if at == Seat::Torso { 3.0 } else if at.arm() { 2.0 } else { 1.8 } - if l.limb.seat != at { 0.6 } else { 0.0 };
        Some((need + l.limb.sound(), at, i as u16, l.limb.model().name.to_string()))
    }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at, i, n)| (at, i, n))
}
/// One of somebody's that the player knows of, or can see.
pub fn one_of_theirs(s: &Society, owner: Id) -> Option<Id> {
    let me = s.p(PLAYER);
    let at = s.whereabouts(owner);
    let near = |i: Id| { let w = s.whereabouts(i); (w[0] - at[0]).hypot(w[2] - at[2]) < 40.0 };
    let v = s.androids_of(owner);
    let known = |i: &Id| me.tie(*i).is_some_and(|t| t.known > 0.05) || s.p(*i).tie(PLAYER).is_some_and(|t| t.known > 0.05);
    v.iter().copied().find(known).or_else(|| v.into_iter().find(|i| near(*i)))
}

/// What somebody plainly means who says that to one of those who were made, or about one.
pub fn meant(t: &str) -> Option<Ask> {
    let t = super::talk::bare(t);
    let has = |v: &[&str]| v.iter().any(|w| t.contains(&format!(" {w} ")));
    Some(match () {
        _ if has(&["sell her", "sell him", "sell it", "sell me her", "sell me him"]) => Ask::SellOne,
        _ if has(&["whose are you", "who owns you", "do you belong to", "you belong to", "your owner", "who has your papers"]) => Ask::Whose,
        _ if has(&["what are you", "what model", "what were you built", "who made you", "who built you"]) => Ask::Make,
        _ if has(&["isn't yours", "whose arm", "whose leg", "whose body", "whose hand", "the rest of you", "happened to your body"]) => Ask::Mark,
        _ if has(&["does it hurt", "does that hurt", "are you in pain"]) => Ask::Hurts,
        _ if has(&["do you want", "would you like", "do you wish"]) && has(&["what"]) => Ask::Want,
        _ if has(&["remember before", "what was before", "the first thing you remember", "the first thing that you remember", "remember anything"]) => Ask::Before,
        _ if has(&["switch you off", "turn you off", "switching you off", "turning you off"]) => Ask::Off,
        _ if has(&["wake up", "switch you on", "turn you on again"]) => Ask::Wake,
        _ if has(&["be quiet", "you be quiet", "stop talking", "hush", "you can talk again"]) => Ask::Quiet,
        _ if has(&["put you down", "set you down", "let you out"]) => Ask::Set,
        _ if has(&["take you down", "pick you up", "carry you", "take you with me", "take you away", "get you out of here"]) => Ask::Join,
        _ if has(&["bring you back", "take you back", "have you back by"]) => Ask::Return,
        _ if has(&["have you mended", "get you mended", "have you repaired", "mend you", "fix you", "find you a", "find you another", "get you a new", "get you another"]) && has(&["i'll", "i will", "i shall", "i'm going to", "let me", "we'll"]) => Ask::Mend,
        _ if has(&["not an order", "isn't an order", "i'm asking you", "i'm only asking"]) => Ask::NoOrder,
        _ if has(&["answer for it", "answer for you", "my doing not yours", "take the blame"]) => Ask::Vouch,
        _ if has(&["not safe here", "isn't safe here", "you're in danger", "scrap you", "be scrapped"]) => Ask::Danger,
        _ if has(&["you're free", "you are free", "set you free", "tear up your papers", "nobody's now"]) => Ask::Free,
        _ if has(&["this would fit", "put this arm", "put this leg", "an arm for you", "a leg for you", "this arm on"]) => Ask::Fit,
        _ if has(&["somebody in there", "they're somebody", "they are somebody", "they're people", "they are people", "they feel things", "they're alive", "they are alive"]) => Ask::Defend,
        _ if has(&["they're things", "they are things", "only things", "just things", "nobody in there", "they don't feel"]) => Ask::Decry,
        _ if has(&["the androids", "androids"]) => Ask::Androids,
        _ => return None,
    })
}

impl Parley {
    /// Which of the things that there are to say just now somebody plainly means, when they put it in their own words. To anybody who was
    /// born they mean what they always meant, unless it is about one that is theirs.
    pub fn plainly(&self, s: &Society, t: &str) -> Option<Choice> {
        let v = self.choices(s);
        let made = s.p(self.with).made();
        let find = |a: Ask| v.iter().find(|c| c.ask == a).cloned();
        // (whoever has a head or an arm in their hand means that, as long as it is to be spoken of)
        if let Some(c) = super::shown::meant(t).and_then(find) {
            return Some(c);
        }
        // (and whoever stands before one of the watch who has one of theirs in there)
        if let Some(c) = super::custody::meant(t).and_then(find) {
            return Some(c);
        }
        meant(t).filter(|a| made || matches!(a, Ask::SellOne | Ask::Theirs | Ask::Androids | Ask::Defend | Ask::Decry)).and_then(find).or_else(|| super::talk::meant(t).and_then(find))
    }
    /// Told something in so many words that is none of the things it knows an answer to: it says so, or it says what it would have said
    /// next in any case.
    pub fn at_a_loss(&self, s: &Society, r: &mut Rng) -> String {
        if r.chance(0.6) { said(s, self.with, PLAYER, Cog::Puzzled, None, r) } else { line(s, self.with, PLAYER, &super::talk::topic(s, self.with, PLAYER, r), r) }
    }
    /// Is it standing before one, or at least to be got at? (Nobody is lifted out of a lamp down a wire.)
    fn here(&self) -> bool {
        !self.phone
    }
    /// Everything it would make sense to say to one of those who were made.
    pub(super) fn of_it(&self, s: &Society) -> Vec<Choice> {
        let mut v: Vec<Choice> = vec![];
        let mut add = |ask: Ask, text: String, check: Option<(Skill, f32)>| v.push(Choice { ask, text, check });
        let Some(m) = Case::new(s, self.with, PLAYER, None) else { return v };
        let (q, d, me) = (m.me, m.d, s.p(PLAYER));
        let new = |a: Ask| !self.used.contains(&a);
        let [it, him, his, _] = q.spoken_of();
        let _ = it;
        if !d.on || d.boot > 0.0 {
            // nobody is in
            if self.here() {
                add(Ask::Wake, "Wake up. (the switch at the back of the neck)".into(), None);
            }
            add(Ask::Bye, "Leave it dark.".into(), None);
            return v;
        }
        let odds = |base: f32, k: Skill, lean: f32| Some((k, (base + me.skill(k) * 0.40 + m.trust * 0.22 + m.like * 0.12 + lean).clamp(0.03, 0.97)));
        let t = m.temper();
        // ---- who, and what
        if m.known < 0.1 && new(Ask::Name) {
            add(Ask::Name, if m.bodiless() { "Hello. Can you hear me? Who are you?" } else { "I don't think we've met. Who are you?" }.into(), None);
        }
        if new(Ask::Make) {
            add(Ask::Make, "What are you? I mean: what were you built as?".into(), None);
        }
        if new(Ask::Whose) && !m.boss_here() {
            add(Ask::Whose, "Whose are you?".into(), None);
        }
        if new(Ask::Work) && (q.role != Role::None || matches!(m.perch, Perch::In(_))) {
            add(Ask::Work, if m.fixed() { "What do you do all day, in there?" } else { "What do you do here?" }.into(), None);
        }
        // ---- its body, a part at a time
        if self.here() || self.used.contains(&Ask::Make) {
            if let Some((at, gone)) = talked_of(&m).into_iter().find(|x| !self.coax.seats.contains(&x.0)) {
                let kind = if at == Seat::Torso { "body" } else { at.kind() };
                add(Ask::Mark, if gone { if at == Seat::Torso { "What became of the rest of you?".into() } else { format!("What became of your {}?", at.name()) } } else { format!("That {kind} isn't yours, is it? Whose was it?") }, None);
            }
        }
        if new(Ask::Hurts) && (d.lacks().next().is_some() || m.worst() < 0.62 || m.portable() || q.body.pain > 0.1 || d.dread > 0.45) {
            add(Ask::Hurts, "Does it hurt?".into(), None);
        }
        if new(Ask::Before) {
            add(Ask::Before, if m.had_others() || m.portable() || m.ticket() || m.was_in() { "Do you remember what was before?" } else { "What's the first thing that you remember?" }.into(), None);
        }
        if new(Ask::Feelings) {
            add(Ask::Feelings, "How are you? Really.".into(), None);
        }
        if new(Ask::Want) {
            add(Ask::Want, "What do you want? Not them. You.".into(), None);
        }
        // ---- what it has seen
        if new(Ask::News) {
            add(Ask::News, if m.fixed() { "What have you seen from there?" } else { "Any news?" }.into(), None);
        }
        if new(Ask::Rumour) {
            add(Ask::Rumour, "People talk in front of you, don't they?".into(), odds(0.34, Skill::Talk, 0.2 * m.trust - 0.25 * d.govern + 0.1 * m.is("gossip") as u8 as f32));
        }
        if new(Ask::Town) {
            add(Ask::Town, "Tell me about this place.".into(), None);
        }
        if new(Ask::Machines) {
            add(Ask::Machines, "What do you make of the ones that come at night?".into(), None);
        }
        // ---- whatever it is there for
        if q.post.is_some() && m.hands() > 0 && (self.sells(q) || q.role == Role::Trader) || matches!(m.perch, Perch::In(crate::world::berths::Trade::Till)) {
            add(Ask::Wares, "Show me what you have.".into(), None);
        }
        if matches!(q.role, Role::Medic | Role::Nurse | Role::Apothecary) && m.goes() && me.body.plight() > 0.05 {
            add(Ask::Heal, "I'm hurt. Can you see to it? (8 coins)".into(), None);
        }
        if s.owed > 0.0 && matches!(q.role, Role::Clerk | Role::Guard | Role::Judge | Role::Banker) && m.goes() {
            add(Ask::Tithe, format!("I've come to pay what I owe. ({:.0} coins)", s.owed), None);
        }
        if matches!(q.role, Role::Barkeep | Role::Keeper) && m.goes() {
            add(Ask::Rest, "Is there a bed for the night? (6 coins)".into(), None);
        }
        // (one that is nobody's may be paid like anybody. What the player's own is to do is told it on its page)
        if let Some((_, _, role)) = s.want_hand().filter(|_| !d.owned() && m.goes() && m.hands() > 0 && new(Ask::Hire) && s.premises.iter().all(|p| !p.hands.contains(&self.with))) {
            add(Ask::Hire, format!("I need a {} at {}. I'd pay you. You, and nobody else.", role.title(), s.premises.iter().find(|p| p.owner == PLAYER).map_or("my place", |p| &p.firm.name)), odds(if q.post.is_none() { 0.62 } else { 0.24 }, Skill::Trade, 0.2 * m.trust));
        }
        // ---- come along
        let with_you = q.follows == PLAYER;
        let mine = matches!(m.perch, Perch::Hand(PLAYER) | Perch::Bag(PLAYER));
        let ask = self.coax.refused == 0 || self.coax.fresh && self.coax.refused < 4;
        if with_you {
            add(Ask::Leave, if d.owned() && !m.boss_here() { "Go back to them, now. Thank you." } else { "This is where we part. For now." }.into(), None);
        } else if mine && self.here() {
            if new(Ask::Set) {
                add(Ask::Set, if matches!(m.perch, Perch::Bag(_)) { "Shall I let you out of there?" } else { "Shall I set you down here?" }.into(), None);
            }
        } else if self.here() && ask && !matches!(m.perch, Perch::Hand(_) | Perch::Bag(_) | Perch::Wrought(_)) {
            let l = lean(s, self.with, PLAYER).map_or(0.05, |l| (l.odds + self.coax.sway).clamp(0.02, 0.97));
            let sure = Some((Skill::Talk, l));
            if m.portable() {
                add(Ask::Join, match m.perch { Perch::Left => "Shall I pick you up?", Perch::Shelf | Perch::Heap => "Shall I take you away from here?", _ => "Shall I take you down from there?" }.into(), sure);
            } else if m.goes() && !m.ticket() {
                add(Ask::Join, if self.coax.refused > 0 { "And now? Come with me." } else { "Come with me." }.into(), sure);
            }
        }
        // ---- the reasons, for whoever would like to have some
        if self.coax.refused > 0 && !with_you && !mine {
            if new(Ask::Vouch) && d.owned() && !m.boss_here() {
                let to = if d.owner != 0 { whom(s, self.with, d.owner) } else { "them".into() };
                add(Ask::Vouch, format!("I'll answer to {to} for it. It'll be my doing, not yours."), odds(0.45, Skill::Talk, 0.1 * t.agree - 0.05 * m.vows_broken() as f32));
            }
            if new(Ask::Danger) && (d.dread > 0.2 || m.yard_town() || matches!(m.perch, Perch::Shelf | Perch::Heap)) {
                add(Ask::Danger, "You're not safe here. You know what becomes of the others.".into(), odds(0.45, Skill::Talk, 0.3 * (d.dread - 0.3) + 0.2 * (t.neuro - 0.5)));
            }
            if new(Ask::NoOrder) && !self.used.contains(&Ask::Threaten) {
                add(Ask::NoOrder, "It isn't an order. I'm asking you.".into(), None);
            }
            if new(Ask::Return) && (q.post.is_some() || q.home.is_some() || m.fixed()) {
                add(Ask::Return, "I'll bring you back. You have my word.".into(), None);
            }
        }
        // ---- what one could do for it
        if let Some(g) = q.gist().filter(|_| self.here()) {
            let has = |w: fn(Vowed) -> bool| g.vows.iter().any(|v| v.by == PLAYER && w(v.what));
            if new(Ask::Mend) && !has(|w| matches!(w, Vowed::Mend | Vowed::Part(_))) {
                if let Some(at) = self.wanting(&m) {
                    add(Ask::Mend, if at == Seat::Torso { "I'll find you a body.".into() } else { format!("I'll find you another {}.", if at.arm() { "arm" } else { "leg" }) }, None);
                } else if m.worst() < 0.62 {
                    add(Ask::Mend, "I'll have you mended.".into(), None);
                }
            }
        } else if new(Ask::Mend) && self.here() {
            if let Some(at) = self.wanting(&m) {
                add(Ask::Mend, if at == Seat::Torso { "I'll find you a body.".into() } else { format!("I'll find you another {}.", if at.arm() { "arm" } else { "leg" }) }, None);
            } else if m.worst() < 0.62 {
                add(Ask::Mend, "I'll have you mended.".into(), None);
            }
        }
        if self.here() && !self.used.iter().rev().take(1).any(|a| *a == Ask::Fit) {
            if let Some((at, _, n)) = would_fit(s, &m) {
                let kind = if at == Seat::Torso { "body" } else { at.kind() };
                add(Ask::Fit, format!("I've {} {kind} here, off a {n}. It would go on. Shall I?", if kind == "arm" { "an" } else { "a" }), odds(0.86, Skill::Craft, 0.2 * m.trust.min(0.0)));
            }
        }
        // ---- money
        // (what is under their chin is what is asked at the counter, also where nobody has written that down yet)
        if let (Some(p), Some(_)) = (s.asked_for_them(q.id), d.firm.filter(|_| self.here())) {
            if me.coins >= p {
                add(Ask::Buy, format!("I'll take you home with me. ({p:.0} coins, to the desk)"), None);
            } else if new(Ask::Cost) {
                add(Ask::Cost, "What are they asking for you?".into(), None);
            }
        }
        // ---- whose it is may do as they like, and the switch is where it is
        let hush = q.gist().is_some_and(|g| g.hush > s.clock.t);
        add(Ask::Quiet, if hush { "You can talk again." } else { "Would you be quiet for a while?" }.into(), None);
        if self.here() && new(Ask::Off) {
            let ok = m.boss_here() || !d.owned();
            add(Ask::Off, "I'm going to switch you off for a while.".into(), if ok { None } else { odds(0.10, Skill::Talk, 0.35 * m.trust + 0.3 * d.govern) });
        }
        if m.boss_here() && new(Ask::Free) {
            add(Ask::Free, format!("You aren't mine. You aren't anybody's. (tear up {his} papers)"), None);
        }
        // ---- a word, of one sort or the other
        if new(Ask::Compliment) {
            add(Ask::Compliment, "You're very good at that. I noticed.".into(), odds(0.60, Skill::Talk, 0.0));
        }
        if new(Ask::Joke) {
            add(Ask::Joke, "A priest, a goose and a machine walk into a bar.".into(), odds(0.44, Skill::Talk, 0.0));
        }
        if m.hands() > 0 && m.goes() {
            add(Ask::Gift, "I brought you something.".into(), None);
        }
        if m.like < -0.12 && new(Ask::Apologise) {
            add(Ask::Apologise, "I'm sorry. For what I did.".into(), odds(0.38, Skill::Talk, 0.25 * t.agree));
        }
        if new(Ask::Insult) {
            add(Ask::Insult, "You're a thing. Somebody left you switched on.".into(), None);
        }
        if new(Ask::Threaten) {
            add(Ask::Threaten, format!("Do as I tell you, or I'll have you in pieces. {} pieces.", cap(&count(d.all().count().max(2) as f32))), odds(0.18, Skill::Fight, 0.45 * d.govern + 0.35 * (t.neuro - 0.5) + 0.3 * m.fear));
        }
        add(Ask::Bye, "Goodbye.".into(), None);
        let _ = him;
        v
    }
    fn sells(&self, q: &Person) -> bool {
        matches!(q.role, Role::Keeper | Role::Baker | Role::Butcher | Role::Barkeep | Role::Barista | Role::Smith | Role::Tailor | Role::Tanner | Role::Potter | Role::Glazier | Role::Jeweller | Role::Apothecary | Role::Carpenter | Role::Trader | Role::Cook | Role::Fisher | Role::Dairy | Role::Chandler | Role::Printer)
    }
    /// The first thing that is not there, and that it would have if it were whole.
    fn wanting(&self, m: &Case) -> Option<Seat> {
        if m.bodiless() { Some(Seat::Torso) } else { m.d.lacks().next() }
    }

    /// The first thing it says, when somebody turns to it.
    pub(super) fn it_begins(s: &Society, with: Id, r: &mut Rng) -> Option<String> {
        let q = s.p(with);
        let d = q.droid.as_ref()?;
        if !d.on || d.boot > 0.0 {
            return Some("...".into());
        }
        // whatever it was about to say in any case, and to nobody in particular
        if let Some((k, seat, _, to)) = q.gist().and_then(|g| g.queue.first().copied()) {
            if to == PLAYER || !matches!(k, Cog::Kept | Cog::Broken) {
                return Some(said(s, with, PLAYER, k, seat, r));
            }
        }
        let k = match perch(q) {
            _ if d.charge < super::made::LOW && r.chance(0.6) => Cog::Low,
            Perch::Bag(_) => Cog::InBag,
            Perch::Hand(_) if r.chance(0.5) => Cog::InHand,
            Perch::Shelf | Perch::Heap | Perch::Left | Perch::Wrought(_) if r.chance(0.5) => Cog::Placed,
            _ if q.gist().is_some_and(|g| g.vows.iter().any(|v| v.by == PLAYER && s.clock.t - v.when > 0.5 * DAY)) && r.chance(0.5) => Cog::Owed,
            _ => Cog::Hello,
        };
        Some(said(s, with, PLAYER, k, None, r))
    }

    /// One of them has been told something, or asked. What it answers, and what is different from then on; nothing, if it is a
    /// matter in which they are like anybody.
    pub(super) fn it_answers(&mut self, s: &mut Society, ask: Ask, won: bool, r: &mut Rng) -> Option<String> {
        let id = self.with;
        let now = s.clock.t;
        if !s.p(id).made() || self.hostile && !self.calmed {
            return None;
        }
        let town = s.p(id).town;
        let on = s.p(id).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0);
        if !on {
            return match ask {
                Ask::Wake => { self.acts.push(Upshot::Droid(Come::On)); self.over = true; Some("...".into()) }
                Ask::Bye => { self.over = true; self.acts.push(Upshot::Leave); Some("...".into()) }
                _ => Some("...".into()),
            };
        }
        if let Ask::Does(k) = ask {
            // (it is done, and nothing is said about it here: whoever is in there says what there is to say when the limb has done it)
            (self.over, _) = (true, self.acts.push(Upshot::Droid(Come::Does(k))));
            return Some("...".into());
        }
        let feel = |s: &mut Society, like: f32, trust: f32| {
            let t = s.p_mut(id).tie_mut(PLAYER, now);
            (t.like, t.trust, t.last) = ((t.like + like).clamp(-1.0, 1.0), (t.trust + trust).clamp(-1.0, 1.0), now);
        };
        let mood = |s: &mut Society, f: &str, x: f32| s.p_mut(id).mood.add(f, x);
        let heard = std::cell::RefCell::new(std::mem::take(&mut self.coax.heard));
        let of = |s: &Society, k: Cog, seat: Option<Seat>, r: &mut Rng| Case::new(s, id, PLAYER, seat).map_or("...".into(), |m| said_but(&m.asked(), k, &mut heard.borrow_mut(), r));
        // somebody whom it does not trust an inch is told nothing about itself
        let shut = s.p(id).tie(PLAYER).is_some_and(|t| t.trust < -0.35);
        let text = match ask {
            Ask::Hurts | Ask::Before | Ask::Mark | Ask::Want | Ask::Feelings if shut => { if ask == Ask::Mark { self.next_part(s) } of(s, if r.chance(0.5) { Cog::Shrugged } else { Cog::No }, None, r) }
            Ask::Name => { s.p_mut(id).tie_mut(PLAYER, now).known += 0.12; feel(s, 0.02, 0.01); of(s, Cog::Who, None, r) }
            Ask::Make => of(s, Cog::Make, None, r),
            Ask::Whose => { mood(s, "sadness", 0.03); of(s, Cog::Whose, None, r) }
            Ask::Work => {
                let l = of(s, if s.p(id).droid.as_ref().is_some_and(|d| d.berth.fixed()) { Cog::Placed } else { Cog::Work }, None, r);
                // (and how many of them it has been today, for it has counted: `duty`)
                match s.tells_of_its_day(id, r) { Some(d) => format!("{l} {}", super::clockwork::voice(d, s.p(id), r)), None => l }
            }
            Ask::Mark => {
                let at = Case::new(s, id, PLAYER, None).and_then(|m| talked_of(&m).into_iter().map(|x| x.0).find(|x| !self.coax.seats.contains(x)));
                self.next_part(s);
                feel(s, 0.02, 0.03);
                mood(s, "sadness", 0.05);
                of(s, Cog::Story, at, r)
            }
            Ask::Hurts => { feel(s, 0.04, 0.05); of(s, Cog::Hurts, None, r) }
            Ask::Before => { feel(s, 0.03, 0.03); of(s, Cog::Before, None, r) }
            Ask::Want => {
                // (nobody has ever asked it that, and it will not forget who did)
                feel(s, 0.06, 0.05);
                mood(s, "joy", 0.12);
                of(s, Cog::Want, None, r)
            }
            Ask::Feelings => {
                feel(s, 0.03, 0.05);
                let bad = s.p(id).lore.dread.iter().any(|d| d.now(now) > 0.2 && d.by != PLAYER);
                if bad { s.solace(id, PLAYER, 0.02) }
                of(s, if bad { Cog::Haunted } else { Cog::Mood }, None, r)
            }
            Ask::Town => {
                let q = &s.land.history.places[town as usize];
                let (qx, qz) = (q.x, q.z);
                let n = s.androids_here(town as usize);
                let class = s.p(id).droid.as_ref().map_or(Class::Basic, |d| d.class());
                let n_ = count(n as f32);
                let us = match (class, n) {
                    (Class::Labor, 0 | 1) => "One of us.".into(),
                    (_, 0 | 1) => "And there is me.".into(),
                    (Class::Basic, _) => format!("Of my sort: {n_}. That figure is my own. Nobody else had one."),
                    (Class::Fembot, _) => format!("And {n_} of us, whom nobody has counted. I have."),
                    (Class::Nandroid, _) => format!("And {n_} of us, dear. Nobody's ever counted. I did it one night, for company."),
                    (Class::Labor, _) => format!("{} of us. I counted.", cap(&n_)),
                    (Class::Misc, _) => format!("And {n_} of us! I counted! I waited till they'd all gone past!"),
                };
                let near = s.land.history.living().filter(|p| p.id != town && !super::bearings::hidden(p) && !p.kind.theirs() && s.bearings.of(p.id) == super::bearings::Ken::Not).min_by_key(|p| ((p.x - qx) as i64).pow(2) + ((p.z - qz) as i64).pow(2)).map(|p| (p.id, super::talk::compass(p.x - qx, p.z - qz)));
                let (name, year, souls) = (&q.name, crate::civ::history::said(q.founded), s.souls(town as usize));
                let said_ = match class {
                    Class::Basic => format!("{name}. Founded in the year {year}. Population: {souls}. {us}"),
                    Class::Fembot => format!("{name} has been here since the year {year}, and it tells everybody. {souls} people. {us}"),
                    Class::Nandroid => format!("It's called {name}, and it's been here ever since the year {year}. There are {souls} people. {us}"),
                    Class::Labor => format!("{name}. Year {year}. {souls} people. {us}"),
                    Class::Misc => format!("This is {name}! It's been here since the year {year}! There are {souls} people in it, and they all drop things. {us}"),
                };
                let mut o = voice(said_, s.p(id), r);
                if let Some((p, way)) = near {
                    let n = s.hear_of(p).unwrap_or_default();
                    o += &format!(" {n} is {way} of here.");
                }
                o + " " + &of(s, Cog::Town, None, r)
            }
            Ask::News => {
                let v: Vec<Memory> = s.p(id).memory.iter().filter(|m| m.act.weigh().1 >= 0.3 && m.by != PLAYER && !matches!(m.act, Deed::Nightmare) && !s.p(PLAYER).memory.iter().any(|o| o.act == m.act && o.by == m.by && o.to == m.to)).cloned().collect();
                match v.into_iter().max_by(|a, b| a.vivid(now).total_cmp(&b.vivid(now))) {
                    Some(m) => { s.p_mut(PLAYER).remember(Memory { sure: m.sure * 0.85, from: id, ..m.clone() }); line(s, id, PLAYER, &Topic::Tale(m), r) }
                    None => of(s, if s.p(id).droid.as_ref().is_some_and(|d| d.berth.fixed()) { Cog::Placed } else { Cog::Small }, None, r),
                }
            }
            Ask::Rumour if won => {
                // what is said in front of a lamp
                let v: Vec<Memory> = s.p(id).memory.iter().filter(|m| m.feel < -0.25 && m.by != PLAYER && !matches!(m.act, Deed::Nightmare)).cloned().collect();
                if v.is_empty() { of(s, Cog::House, None, r) } else {
                    let m = r.pick(&v).clone();
                    s.p_mut(PLAYER).remember(Memory { sure: m.sure * 0.85, from: id, ..m.clone() });
                    line(s, id, PLAYER, &Topic::Tale(m), r)
                }
            }
            Ask::Rumour => { feel(s, -0.02, -0.03); of(s, Cog::No, None, r) }
            Ask::Machines => { mood(s, "fear", 0.06); of(s, Cog::Machines, None, r) }
            Ask::Join => {
                let l = lean(s, id, PLAYER)?;
                let carried = s.p(id).droid.as_ref().is_some_and(|d| d.go() == Go::Not || d.berth.fixed());
                let near = l.odds + self.coax.sway;
                if won {
                    feel(s, 0.04, 0.03);
                    self.acts.push(Upshot::Droid(if carried { Come::Lift } else { Come::Along }));
                    self.over = true;
                    said_but(&Case::new(s, id, PLAYER, None)?.because(l.why, 0), Cog::Come, &mut heard.borrow_mut(), r)
                } else {
                    self.coax.refused += 1;
                    self.coax.fresh = false;
                    said_but(&Case::new(s, id, PLAYER, None)?.because(l.not, (near > 0.28) as u8 + (near > 0.45) as u8), Cog::Stay, &mut heard.borrow_mut(), r)
                }
            }
            Ask::Set => { self.acts.push(Upshot::Droid(Come::SetDown)); self.over = true; of(s, Cog::Yes, None, r) }
            Ask::Vouch | Ask::Danger | Ask::NoOrder => {
                let m = Case::new(s, id, PLAYER, None)?;
                let (d, t) = (m.d, m.temper());
                let k = match ask {
                    Ask::Vouch => 0.10 + 0.30 * d.govern + 0.12 * t.consc,
                    Ask::Danger => 0.06 + 0.34 * d.dread + 0.16 * (t.neuro - 0.4).max(0.0),
                    _ => 0.08 + 0.16 * (1.0 - d.govern) + 0.10 * t.agree,
                } * if won { 1.0 } else { 0.12 };
                let warm = k > 0.1;
                let l = lean(s, id, PLAYER)?;
                self.coax.sway = (self.coax.sway + k).min(0.7);
                self.coax.fresh = true;
                let o = said_but(&Case::new(s, id, PLAYER, None)?.because(l.why, if warm { 2 } else { 0 }), Cog::Sway, &mut heard.borrow_mut(), r);
                if ask == Ask::Danger && won { mood(s, "fear", 0.2) }
                if ask == Ask::NoOrder { feel(s, 0.03, 0.03) }
                o
            }
            Ask::Return | Ask::Mend => {
                let what = if ask == Ask::Return { Vowed::Return } else { let m = Case::new(s, id, PLAYER, None)?; self.wanting(&m).map_or(Vowed::Mend, Vowed::Part) };
                s.vow(id, PLAYER, what);
                self.coax.fresh = true;
                // a promise is worth what the last one was
                let worth = s.p(id).gist().map_or(0.0, |g| 0.04 + 0.03 * g.kept.min(3) as f32 - 0.05 * g.broken.min(3) as f32);
                feel(s, worth, worth * 0.5);
                of(s, Cog::Vowed, None, r)
            }
            Ask::Fit => {
                let m = Case::new(s, id, PLAYER, None)?;
                match would_fit(s, &m) {
                    Some((at, i, _)) if won => { self.acts.push(Upshot::Droid(Come::Fit(at, i))); feel(s, 0.05, 0.05); of(s, Cog::Yes, None, r) }
                    _ => { feel(s, -0.01, 0.0); of(s, Cog::No, None, r) }
                }
            }
            Ask::Quiet => {
                let g = s.p_mut(id).gist_mut();
                if g.hush > now {
                    g.hush = 0.0;
                    mood(s, "joy", 0.1);
                    of(s, Cog::Thanks, None, r)
                } else {
                    g.hush = now + 6.0 * HOUR;
                    let chatty = s.p(id).nature().temper.extra;
                    feel(s, -0.03 * chatty, 0.0);
                    of(s, Cog::Quiet, None, r)
                }
            }
            Ask::Off if won => {
                self.acts.push(Upshot::Droid(Come::Off));
                self.over = true;
                // (whoever was always switched on again does not mind it so much)
                let safe = s.p(id).tie(PLAYER).is_some_and(|t| t.trust > 0.4);
                if !safe { mood(s, "fear", 0.3) }
                of(s, Cog::Dark, None, r)
            }
            Ask::Off => { mood(s, "fear", 0.25); feel(s, -0.03, -0.05); of(s, Cog::Plead, None, r) }
            Ask::Wake => of(s, Cog::Hello, None, r),
            Ask::Free => {
                self.acts.push(Upshot::Droid(Come::Free));
                of(s, *r.pick(&[Cog::Thanks, Cog::Praised]), None, r)
            }
            Ask::Cost => of(s, Cog::Ticket, None, r),
            Ask::Buy => { self.acts.push(Upshot::Droid(Come::Buy)); of(s, Cog::Ticket, None, r) }
            Ask::Leave => {
                self.acts.push(Upshot::Droid(Come::Home));
                self.over = true;
                of(s, if s.p(id).droid.as_ref().is_some_and(|d| d.away > 1.0) { Cog::Back } else { Cog::Bye }, None, r)
            }
            Ask::Compliment if won => { feel(s, 0.08, 0.03); mood(s, "joy", 0.25); of(s, Cog::Praised, None, r) }
            Ask::Compliment => of(s, Cog::Shrugged, None, r),
            Ask::Joke if won => { feel(s, 0.05, 0.01); mood(s, "joy", 0.25); of(s, Cog::Laugh, None, r) }
            Ask::Joke => { let l = *r.pick(&["I don't get it.", "And then?", "What did the goose have?", "I've been waiting for the end of it. Was that the end of it?"]); voice(l.into(), s.p(id), r) }
            Ask::Apologise if won => { feel(s, 0.12, 0.10); mood(s, "joy", 0.05); of(s, Cog::Thanks, None, r) }
            Ask::Apologise => of(s, Cog::Stung, None, r),
            Ask::Insult => {
                feel(s, -0.16, -0.08);
                mood(s, "sadness", 0.3);
                let hot = s.p(id).nature().temper.aggro;
                if let Some(d) = s.p_mut(id).droid.as_deref_mut() { d.dread = (d.dread + 0.02).min(1.0) }
                mood(s, "anger", 0.5 * hot);
                of(s, if hot > 0.62 { Cog::Insult } else { Cog::Stung }, None, r)
            }
            Ask::Threaten => {
                feel(s, -0.22, -0.35);
                mood(s, "fear", if won { 0.5 } else { 0.2 });
                let q = s.p_mut(id);
                let t = q.tie_mut(PLAYER, now);
                t.fear = (t.fear + if won { 0.5 } else { 0.2 }).min(1.0);
                if let Some(d) = q.droid.as_deref_mut() { d.dread = (d.dread + 0.06).min(1.0) }
                q.remember(Memory { when: now, act: Deed::Menaced, by: PLAYER, to: id, place: town, feel: -0.5, sure: 1.0, from: 0, note: String::new() });
                // it has been given a reason, of a kind
                self.coax.fresh = true;
                self.coax.sway -= if won { 0.0 } else { 0.2 };
                of(s, if won { Cog::Cowed } else { Cog::Defied }, None, r)
            }
            Ask::Bye => { self.over = true; self.acts.push(Upshot::Leave); of(s, Cog::Bye, None, r) }
            _ => return None,
        };
        self.coax.heard = heard.into_inner();
        Some(text)
    }
    /// What is settled over a counter is settled by the same rules, whoever it is that stands behind it (`talk`), and `text` is what
    /// anybody would have said to it. One of them has a way of its own of saying the same.
    pub(super) fn over_the_counter(&self, s: &Society, ask: Ask, text: String, r: &mut Rng) -> String {
        let k = match (ask, self.acts.last()) {
            (Ask::Heal, Some(Upshot::Healed)) => Cog::Tend,
            (Ask::Rest, Some(Upshot::Rent(_))) => Cog::Lodge,
            (Ask::Gift, _) => Cog::Gift,
            (Ask::Hire, Some(Upshot::TakenOn)) => Cog::Hired,
            (Ask::Hire, _) => Cog::No,
            // (these have been put into its own words already)
            (Ask::Wares | Ask::Trade, _) => return text,
            _ => return voice(text, s.p(self.with), r),
        };
        said(s, self.with, PLAYER, k, None, r)
    }
    /// That part has been spoken of; the next time it is another one's turn.
    fn next_part(&mut self, s: &Society) {
        if let Some(at) = Case::new(s, self.with, PLAYER, None).and_then(|m| talked_of(&m).into_iter().map(|x| x.0).find(|x| !self.coax.seats.contains(x))) {
            self.coax.seats.push(at);
        }
    }

    // ------------------------------------------------------------- to those who have one

    /// What there is to ask somebody who was born about those who were not.
    pub(super) fn of_theirs(&self, s: &Society) -> Vec<Choice> {
        let mut v = vec![];
        let (q, me) = (s.p(self.with), s.p(PLAYER));
        let grown = q.adult(&s.clock) && me.adult(&s.clock);
        if !grown {
            return v;
        }
        let new = |a: Ask| !self.used.contains(&a);
        if let Some((it, price, tried)) = self.coax.ware {
            let [_, him, ..] = s.p(it).spoken_of();
            if me.coins >= price {
                v.push(Choice { ask: Ask::Deal, text: format!("Done. ({price:.0} coins)"), check: None });
            }
            if tried < 3 {
                let lean = 0.36 + me.skill(Skill::Trade) * 0.4 - 0.10 * tried as f32 - if q.has_tag("greedy") { 0.15 } else { 0.0 };
                v.push(Choice { ask: Ask::Haggle, text: format!("I'll give you {:.0} for {him}.", round(price * 0.82)), check: Some((Skill::Trade, lean.clamp(0.03, 0.97))) });
            }
        }
        if new(Ask::SellOne) || new(Ask::Theirs) {
            if let Some(it) = one_of_theirs(s, self.with) {
                let p = s.p(it);
                let known = me.tie(it).is_some_and(|t| t.known > 0.05) || p.tie(PLAYER).is_some_and(|t| t.known > 0.05);
                let n = if known { p.given.clone() } else { format!("that {}", p.sort()) };
                if new(Ask::Theirs) {
                    v.push(Choice { ask: Ask::Theirs, text: if known { format!("How long have you had {n}?") } else { format!("What's it like, having one? {}, I mean.", cap(&n)) }, check: None });
                }
                if new(Ask::SellOne) && self.coax.ware.is_none() {
                    v.push(Choice { ask: Ask::SellOne, text: format!("Would you sell {n}?"), check: None });
                }
            }
        }
        // (where nobody has one there is nothing to ask; unless there is something that has happened to this one)
        if new(Ask::Androids) && (crate::droid::book::seen_among(s.land.towns.get(q.town as usize).map_or(q.culture, |t| t.culture)) > 4.0 || !super::dealings::with(s, self.with, None).is_empty()) {
            v.push(Choice { ask: Ask::Androids, text: "What do you make of them? The androids.".into(), check: None });
        }
        if [Ask::Androids, Ask::Theirs, Ask::SellOne].iter().any(|a| self.used.contains(a)) && !self.used.iter().any(|a| matches!(a, Ask::Defend | Ask::Decry)) {
            // (nobody is talked out of what they have seen; but there are things that one has only never been told)
            let (warm, _) = regard(s, self.with, None);
            let trust = q.tie(PLAYER).map_or(0.0, |t| t.trust);
            let odds = |base: f32| Some((Skill::Talk, (base + me.skill(Skill::Talk) * 0.35 + 0.25 * trust).clamp(0.03, 0.95)));
            v.push(Choice { ask: Ask::Defend, text: "There's somebody in there. I've talked to them.".into(), check: odds(0.38 + 0.45 * warm) });
            v.push(Choice { ask: Ask::Decry, text: "They're things. They say what they were built to say.".into(), check: odds(0.38 - 0.45 * warm) });
        }
        v
    }
    /// And what comes of that.
    pub(super) fn they_answer(&mut self, s: &mut Society, ask: Ask, won: bool, r: &mut Rng) -> Option<String> {
        let id = self.with;
        let now = s.clock.t;
        let of = |s: &Society, k: Cog, r: &mut Rng| line(s, id, PLAYER, &Topic::Droid(k, None), r);
        Some(match ask {
            Ask::Androids => { let l = super::clockwork::asked_of_them(s, id, r); super::talk::tone(l, s.p(id), r) }
            Ask::Defend | Ask::Decry => {
                let up = if ask == Ask::Defend { 1.0 } else { -1.0 };
                let q = s.p_mut(id);
                q.stand = (q.stand + up * if won { 0.16 } else { -0.02 } * (1.0 - 0.5 * q.stand.abs())).clamp(-1.0, 1.0);
                let t = q.tie_mut(PLAYER, now);
                t.like = (t.like + if won { 0.02 } else { -0.02 }).clamp(-1.0, 1.0);
                r.pick(match (ask, won) {
                    (Ask::Defend, true) => &["I know. I do know. It's only that if I say so I'll have to do something about it.", "You think so? One of them asked me how I'd slept, once. Nobody else had.", "I've said 'sorry' to one, when I bumped into it. I've been wondering ever since whom I said it to."][..],
                    (Ask::Defend, false) => &["That's what they're built to make you think. It's in the brochure.", "You want to be careful. That's how it starts. Next you'll be asking it how it is.", "I've got a kettle that sings. I don't ask it what about."],
                    (_, true) => &["That's what I say. It's easier, if you say it.", "I suppose so. It'd be a great deal to have on one's mind, if it weren't.", "Well, somebody had to say it. I'll sleep better."],
                    _ => &["You've never had one sit up with you, then.", "Say that again when there's one standing behind you. Go on. Look it in the face.", "Somebody built me as well, in a manner of speaking. I say what I was brought up to say."],
                }).to_string()
            }
            Ask::Theirs => {
                let it = one_of_theirs(s, id)?;
                let long = s.p(it).droid.as_ref().and_then(|d| d.past.iter().rev().find(|p| p.what == Change::Sold).map(|p| p.when)).unwrap_or(s.p(it).born);
                format!("{}. {}", cap(&span(&s.clock, (now - long).max(DAY))), of(s, Cog::OfOurs, r))
            }
            Ask::SellOne => {
                let it = one_of_theirs(s, id)?;
                let (warm, _) = regard(s, id, Some(it));
                let q = s.p(id);
                let sour = q.tie(PLAYER).is_some_and(|t| t.like < -0.45);
                // somebody who is somebody to them is not for sale; or only to whoever has nothing to live on
                let keeps = warm > 0.42 && q.coins > 6.0 && !q.has_tag("greedy");
                if sour || keeps {
                    of(s, Cog::Selling, r)
                } else {
                    let n = s.asking(id, it);
                    self.coax.ware = Some((it, n, 0));
                    let l = of(s, Cog::Seller, r);
                    let n = count(n);
                    if l.to_lowercase().contains(&n) { l } else { format!("{l} {} coins.", cap(&n)) }
                }
            }
            Ask::Haggle if self.coax.ware.is_some() => {
                let (_, price, tried) = self.coax.ware.as_mut()?;
                *tried += 1;
                if won {
                    *price = round(*price * 0.82).max(1.0);
                    let n = cap(&count(*price));
                    r.pick(&[format!("{n}, then. And I don't want to be told how it gets on."), format!("{n}. And you'll fetch it yourself."), format!("Oh, go on. {n}. It eats more in oil than it's worth.")]).clone()
                } else {
                    r.pick(&["For that you can have the left leg.", "No. It's worth that to me just for the company. Don't tell it that I said so.", "I'd get more from the yard, and I wouldn't have to look at anybody."]).to_string()
                }
            }
            Ask::Deal if self.coax.ware.is_some() => {
                let (it, price, _) = self.coax.ware.take()?;
                let [_, him, his, _] = s.p(it).spoken_of();
                if s.sell_android(it, PLAYER, price) {
                    self.acts.push(Upshot::Bought(price));
                    self.acts.push(Upshot::Droid(Come::Bought(it)));
                    s.p_mut(PLAYER).practise(Skill::Trade, 0.6);
                    s.gone_from_the_house(it, id);
                    r.pick(&[format!("There. {} papers. I'd sooner that you took {him} by the back door.", cap(his)), format!("Done. You'll want this as well. It's {his} lead. {} has a particular one.", cap(s.p(it).spoken_of()[0])), format!("That's that, then. I haven't told {him}. Would you?")]).clone()
                } else {
                    self.coax.ware = Some((it, price, 3));
                    "Count it again. I'll wait.".into()
                }
            }
            _ => return None,
        })
    }
}

impl Society {
    /// How many of those who were made there are in a place, as one of them would have counted.
    fn androids_here(&self, ti: usize) -> usize {
        self.towns.get(ti).map_or(0, |t| t.folk.iter().filter(|i| self.p(**i).made() && self.p(**i).alive()).count())
    }
    /// One that had been part of a household is not any more. Whoever is small, and lived with it, is told that it has gone to the
    /// country; and does not believe it.
    pub(super) fn gone_from_the_house(&mut self, it: Id, from: Id) {
        let now = self.clock.t;
        let kids: Vec<Id> = self.p(from).children.iter().copied().filter(|c| self.p(*c).alive() && self.p(*c).age(&self.clock) < 14.0 && self.p(*c).age(&self.clock) >= 3.0).collect();
        let name = self.p(it).given.clone();
        for c in kids {
            let q = self.p_mut(c);
            let fond = q.tie(it).map_or(0.3, |t| t.like.max(0.2));
            q.mood.add("sadness", 0.35 + 0.5 * fond);
            q.tie_mut(it, now).like = (fond + 0.2).min(1.0);
            let t = q.tie_mut(from, now);
            t.trust = (t.trust - 0.10).max(-1.0);
            q.note(now, format!("They have sold {name}. Nobody asked."), 0.7, vec![it, from]);
        }
        // and it has not forgotten them either
        let boss = self.p(from).given.clone();
        self.p_mut(it).note(now, format!("{boss} sold me. It took as long as buying a kettle."), 0.75, vec![from]);
    }
}

// ----------------------------------------------------------------------- and done

impl Stage {
    /// It says something about that, wherever it is: aloud, or out of a bag.
    pub fn has_its_say(&mut self, id: Id, to: Id, k: Cog, seat: Option<Seat>) {
        let q = self.soc.p(id);
        if !q.alive() || q.droid.as_ref().is_none_or(|d| !d.on || d.boot > 0.0) {
            return;
        }
        let t = Topic::Droid(k, seat);
        match self.at.get(&id).copied() {
            Some(i) => if let Some(mut a) = self.live[i].take() {
                self.utter(&mut a, to, &t);
                self.live[i] = Some(a);
            },
            None => {
                let mut r = self.rng.fork("its say");
                let text = self.soc.small_talk(id, to, &t, &mut r);
                let at = Vec3::from(self.soc.whereabouts(id));
                self.speak_from(id, to, at, text, 0.35);
            }
        }
    }
    /// Whoever would know at a glance that this one is not going where it ought to: whose it is, whoever works in that place, and the
    /// watch, if they have seen it about.
    fn who_would_know(&self, id: Id) -> Vec<Id> {
        let q = self.soc.p(id);
        let Some(d) = &q.droid else { return vec![] };
        let staff = |w: Id| d.firm.or(q.post.map(|p| (p.town, p.lot))).and_then(|l| self.soc.lots.get(&l)).is_some_and(|f| f.owner == w || f.staff.contains(&w));
        self.onlookers(&[id, PLAYER]).into_iter().filter(|w| !self.soc.p(*w).made() && (*w == d.owner || staff(*w) || self.soc.p(*w).partner == d.owner && d.owner != 0 || self.soc.p(*w).role.law() && self.soc.p(*w).tie(id).is_some_and(|t| t.known > 0.1))).collect()
    }

    /// What the two of them have agreed on, done. A sentence for the screen, if there is one to say, or why nothing has come of it.
    pub fn come_of(&mut self, id: Id, c: Come) -> Result<String, String> {
        let name = self.soc.p(id).given.clone();
        let out = match c {
            Come::Along => {
                let q = self.soc.p(id);
                let Some(d) = q.droid.as_ref().filter(|d| d.moves()) else { return Err(format!("{name} does not get far on that.")) };
                if self.soc.with_the_watch(id).is_some() {
                    return Err(format!("{name} would come. There is a door, and one of the watch has the key to it."));
                }
                let theirs = d.owned() && d.owner != PLAYER;
                let boss = if d.owner != 0 { d.owner } else { d.firm.and_then(|l| self.soc.lots.get(&l)).map_or(0, |f| f.owner) };
                self.soc.p_mut(id).follows = PLAYER;
                if let Some(a) = self.get_mut(id) {
                    a.react = React::Follow { who: PLAYER };
                }
                if theirs {
                    let seen = self.who_would_know(id);
                    if !seen.is_empty() && boss > PLAYER {
                        // (whoever has the papers knows it if they are standing there; otherwise they hear of it, or they do not)
                        let at = self.soc.whereabouts(id);
                        self.soc.theft_of(PLAYER, id, None, at, &seen);
                    }
                    self.leaves_a_note(id);
                }
                String::new()
            }
            Come::Home => {
                self.soc.p_mut(id).follows = 0;
                if let Some(a) = self.get_mut(id) {
                    a.react = React::None;
                    a.halt();
                }
                String::new()
            }
            Come::Give(to) => self.gives_back(to)?,
            Come::Does(k) => self.has_it_done(id, k)?,
            Come::Lift => { self.lift(PLAYER, id)?; self.it_knows(id); String::new() }
            Come::SetDown => {
                // (whoever is in the bag is taken out of it first)
                if matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Bagged(PLAYER))) {
                    self.lift(PLAYER, id)?;
                }
                let at = self.before_you();
                self.set_down(PLAYER, id, at, self.you.yaw + std::f32::consts::PI)?;
                self.it_knows(id);
                String::new()
            }
            Come::Off => { self.throw_switch(PLAYER, id, false)?; format!("{name} is off.") }
            Come::On => { self.throw_switch(PLAYER, id, true)?; String::new() }
            Come::Fit(at, slot) => {
                self.fit_part(PLAYER, id, at, slot as usize)?;
                self.it_knows(id);
                self.has_its_say(id, PLAYER, Cog::Fitted, Some(at));
                String::new()
            }
            Come::Free => {
                self.soc.free_android(id, PLAYER);
                self.refit(id);
                self.it_knows(id);
                self.has_its_say(id, PLAYER, Cog::Freed, None);
                format!("{name} belongs to nobody.")
            }
            Come::Buy => {
                let Some(l) = self.soc.p(id).droid.as_ref().filter(|_| self.soc.asked_for_them(id).is_some()).and_then(|d| d.firm) else { return Err("There is no ticket on it.".into()) };
                let it = self.buy_droid(PLAYER, l, Wanted::Standing(id))?;
                self.it_knows(it);
                self.has_its_say(it, PLAYER, Cog::Sold, None);
                let at = self.you.pos + Vec3::Y;
                self.events.push(Event::Sound { name: "coin", at, loud: 0.4 });
                format!("{name} is yours, says the paper.")
            }
            Come::Bought(it) => {
                self.refit(it);
                self.it_knows(it);
                let near = self.get(it).is_some_and(|a| (a.pos - self.you.pos).length() < 14.0);
                if near {
                    self.has_its_say(it, PLAYER, Cog::Sold, None);
                }
                format!("{} is yours, says the paper.", self.soc.p(it).given)
            }
        };
        Ok(out)
    }

    /// It has gone out, and somebody will come down in the morning. Whoever has a hand to write with, and is fond enough of them,
    /// leaves a line where it will be found.
    fn leaves_a_note(&mut self, id: Id) {
        let q = self.soc.p(id);
        let Some(d) = &q.droid else { return };
        let boss = d.owner;
        let like = q.tie(boss).map_or(0.0, |t| t.like);
        if boss <= PLAYER || d.able().hands == 0 || like < -0.1 {
            return;
        }
        self.soc.leave_word_of_going(id, boss);
    }
}

#[cfg(test)]
pub mod tests {
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::talk;
    use super::*;
    use crate::droid::{Class, Droid};
    use crate::world::props::p as prop;

    fn choice(p: &Parley, s: &Society, a: Ask) -> Option<Choice> {
        p.choices(s).into_iter().find(|c| c.ask == a)
    }
    fn odds(p: &Parley, s: &Society, a: Ask) -> f32 {
        choice(p, s, a).and_then(|c| c.check).map_or(0.0, |c| c.1)
    }
    /// Somebody else has the papers.
    fn owner(s: &mut Society, id: Id) -> Id {
        let c = s.clock;
        let town = s.p(id).town;
        let o = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&c) && p.town == town && p.home.is_some() && p.role != Role::Stock }).expect("somebody");
        s.give_android(id, o);
        o
    }
    fn of_mind(s: &mut Society, id: Id, open: f32, neuro: f32, consc: f32, govern: f32) {
        s.p_mut(id).pheno();
        let ph = s.p_mut(id).pheno.as_mut().map(std::sync::Arc::make_mut).expect("it has a nature");
        // (and whatever else counts for how bold one is, is as it is with most: it is not to depend on whom the dice have made)
        (ph.temper.open, ph.temper.neuro, ph.temper.consc, ph.temper.extra) = (open, neuro, consc, 0.5);
        s.p_mut(id).tags.retain(|t| !["adventurous", "brave", "bold", "curious", "restless", "anxious", "shy", "timid", "cautious", "worrier"].contains(&t.as_str()));
        s.p_mut(id).droid.as_deref_mut().expect("made").govern = govern;
    }

    /// A cautious one needs reasons, and a bold one is half way out of the door.
    #[test]
    fn a_cautious_one_needs_reasons() {
        let mut s = world(5);
        let mut r = Rng::new(9);
        let id = one(&mut s, Class::Nandroid);
        let o = owner(&mut s, id);
        s.p_mut(id).tie_mut(o, 0.0).like = 0.3;
        s.p_mut(id).tie_mut(PLAYER, 0.0).known = 0.3;
        of_mind(&mut s, id, 0.3, 0.8, 0.85, 0.85);
        let l = lean(&s, id, PLAYER).expect("one of them");
        let mut p = Parley::open(&s, id, false, &mut r);
        let shy = odds(&p, &s, Ask::Join);
        assert!(shy < 0.08 && l.not == "duty", "{shy} {l:?}");
        // it says no, and why; and then there are reasons to give
        assert!(choice(&p, &s, Ask::Return).is_none());
        let c = Choice { check: Some((Skill::Talk, 0.0)), ..choice(&p, &s, Ask::Join).expect("one may ask") };
        p.say(&mut s, &c, &mut r);
        assert!(p.acts.is_empty() && !p.over && p.coax.refused == 1 && choice(&p, &s, Ask::Join).is_none(), "one does not ask twice in the same breath");
        for a in [Ask::Vouch, Ask::NoOrder, Ask::Return] {
            let c = Choice { check: None, ..choice(&p, &s, a).unwrap_or_else(|| panic!("{a:?} is not offered")) };
            p.say(&mut s, &c, &mut r);
        }
        let now = odds(&p, &s, Ask::Join);
        eprintln!("cautious: {shy:.2}, and with three reasons {now:.2}");
        assert!(now > shy + 0.35, "{now}");
        for x in &p.said { eprintln!("  {} {}", if x.0 { ">" } else { " " }, x.1) }
        assert!(s.p(id).gist().is_some_and(|g| g.vows.len() == 1));
        // the same one, made otherwise
        let id = one(&mut s, Class::Fembot);
        owner(&mut s, id);
        of_mind(&mut s, id, 0.9, 0.2, 0.3, 0.25);
        let p = Parley::open(&s, id, false, &mut r);
        let keen = odds(&p, &s, Ask::Join);
        eprintln!("bold: {keen:.2}");
        assert!(keen > 0.42, "{keen}");
    }

    /// What was promised and not done counts for more than anything; what was done, too.
    #[test]
    fn whoever_keeps_their_word_is_believed() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        owner(&mut s, id);
        of_mind(&mut s, id, 0.5, 0.5, 0.6, 0.6);
        // (somebody it has got to know, and thinks well of: or there would be nothing there that could be lost)
        let t = s.p_mut(id).tie_mut(PLAYER, 0.0);
        (t.known, t.like, t.trust) = (0.3, 0.3, 0.5);
        // what there is in the balance, and not the odds, which cannot be less than next to nothing
        let at = |s: &Society| lean(s, id, PLAYER).expect("one of them").sum;
        let plain = at(&s);
        s.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::ArmL);
        let less = at(&s);
        s.vow(id, PLAYER, Vowed::Part(Seat::ArmL));
        let promised = at(&s);
        assert!(promised > less + 0.05);
        s.clock.t += 10.0 * DAY;
        assert!(matches!(s.settle_vows(id), Some((false, _))));
        let broken = at(&s);
        assert!(broken < less - 0.12, "{less} {broken}");
        assert_eq!(lean(&s, id, PLAYER).expect("one of them").not, "duty");
        s.vow(id, PLAYER, Vowed::Part(Seat::ArmL));
        assert!(at(&s) - broken < promised - less, "the second time it is not worth as much");
        let arm = Droid::new(Class::Fembot, 0, &mut Rng::new(4)).take(Seat::ArmL).expect("an arm");
        s.p_mut(id).droid.as_deref_mut().expect("made").fit(arm, Seat::ArmL).expect("on");
        assert!(matches!(s.settle_vows(id), Some((true, _))) && at(&s) > broken + 0.15);
        eprintln!("plain {plain:.2}, one arm {less:.2}, promised {promised:.2}, broken {broken:.2}, kept {:.2}", at(&s));
    }

    /// Everything that can be said to any of them, wherever it is, has an answer; and the choices are those that make sense there.
    #[test]
    fn there_is_an_answer_to_everything() {
        let mut s = world(5);
        let mut r = Rng::new(10);
        s.people[PLAYER as usize].died = None;
        s.p_mut(PLAYER).bag.slots.resize(20, None);
        s.p_mut(PLAYER).coins = 5000.0;
        let mut asked = std::collections::HashSet::new();
        for (ci, c) in Class::ALL.into_iter().enumerate() {
            for (pi, berth) in [Berth::Free, Berth::Held(PLAYER), Berth::Bagged(PLAYER), Berth::Set(7, 0), Berth::Set(8, 0), Berth::Free].into_iter().enumerate() {
                let id = one(&mut s, c);
                if (ci + pi) % 2 == 0 { owner(&mut s, id); } else { s.give_android(id, PLAYER) }
                let arm = Droid::new(Class::ALL[(ci + 1) % 5], 0, &mut r).take(Seat::ArmL).map(super::super::item::Stack::part);
                s.p_mut(PLAYER).bag.slots[0] = arm;
                let now = s.clock.t;
                let d = s.p_mut(id).droid.as_deref_mut().expect("made");
                if pi % 2 == 1 || pi == 2 || pi == 4 { d.take(Seat::Torso); } else { d.take(Seat::ArmL); }
                (d.berth, d.dread, d.head.grade) = (berth, 0.5, 1 + ((ci + pi) % 5) as u8);
                let g = s.p_mut(id).gist_mut();
                (g.berth, g.kind, g.since) = (berth, if pi == 3 { prop::HEAD_LAMP } else { prop::HEAD_SHELF }, now - 40.0 * DAY);
                for won in [true, false] {
                    let base = Parley::open(&s, id, false, &mut r);
                    let refused = Parley { coax: Coax { refused: 1, ..Default::default() }, ..base.clone() };
                    for from in [base, refused] {
                        for ch in from.choices(&s) {
                            assert!(!ch.text.contains(['{', '}']) && ch.text.ends_with(['.', '?', '!', ')']), "{}", ch.text);
                            asked.insert(ch.ask);
                            // (as it was before anything was said is how those two are again afterwards)
                            let (was, me_was, mut p) = (s.p(id).clone(), s.p(PLAYER).clone(), from.clone());
                            p.say(&mut s, &Choice { check: ch.check.map(|(k, _)| (k, if won { 1.0 } else { 0.0 })), ..ch.clone() }, &mut r);
                            (*s.p_mut(id), *s.p_mut(PLAYER)) = (was, me_was);
                            let (me, l) = p.said.last().expect("something is said");
                            assert!(!me && !l.contains(['{', '}', '^', '~', '#', '%']) && !l.is_empty() && !l.contains("  "), "{:?}: {l}", ch.ask);
                            let low = l.to_lowercase();
                            assert!(!["my breath", "my teeth", "my coat", "the loan of my", "starve"].iter().any(|f| low.contains(f)), "{:?}: {l}", ch.ask);
                        }
                    }
                }
            }
        }
        for a in [Ask::Name, Ask::Make, Ask::Whose, Ask::Mark, Ask::Before, Ask::Hurts, Ask::Want, Ask::Set, Ask::Join, Ask::Vouch, Ask::NoOrder, Ask::Return, Ask::Mend, Ask::Fit, Ask::Off, Ask::Quiet, Ask::Free, Ask::Insult, Ask::Threaten, Ask::Bye] {
            assert!(asked.contains(&a), "{a:?} never comes up");
        }
    }

    /// What is agreed is done: it comes along, a head is in one's hands and on the ground again, an arm is on, it is off, it is
    /// nobody's.
    #[test]
    fn what_is_agreed_is_done() {
        let mut st = Stage::new(world(5), floor());
        let mut r = Rng::new(11);
        st.soc.people[PLAYER as usize].died = None;
        st.soc.p_mut(PLAYER).bag.slots.resize(20, None);
        let id = one(&mut st.soc, Class::Nandroid);
        st.soc.give_android(id, PLAYER);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        st.you = You { pos: Vec3::new(6.0, 64.0, 5.0), eye: Vec3::new(6.0, 65.6, 5.0), here: true, ..Default::default() };
        let mut ask = |st: &mut Stage, a: Ask| {
            let mut p = Parley::open(&st.soc, id, false, &mut r);
            let c = choice(&p, &st.soc, a).unwrap_or_else(|| panic!("{a:?} is not offered: {:?}", p.choices(&st.soc).iter().map(|c| c.ask).collect::<Vec<_>>()));
            p.say(&mut st.soc, &Choice { check: None, ..c }, &mut r);
            let acts: Vec<Upshot> = std::mem::take(&mut p.acts);
            eprintln!("{} / {}", p.said[1].1, p.said[2].1);
            for u in acts {
                if let Upshot::Droid(c) = u {
                    st.come_of(id, c).unwrap_or_else(|e| panic!("{a:?}: {e}"));
                }
            }
        };
        ask(&mut st, Ask::Join);
        assert!(st.soc.p(id).follows == PLAYER && matches!(st.get(id).expect("there").react, React::Follow { who: PLAYER }));
        ask(&mut st, Ask::Leave);
        assert!(st.soc.p(id).follows == 0);
        // an arm out of the bag
        let arm = st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::ArmR).expect("it had one");
        st.refit(id);
        st.soc.p_mut(PLAYER).bag.slots[3] = Some(super::super::item::Stack::part(arm));
        ask(&mut st, Ask::Fit);
        assert!(st.soc.p(id).droid.as_ref().expect("made").has(Seat::ArmR) && st.soc.p(PLAYER).bag.slots[3].is_none());
        // only a head
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::Torso);
        st.refit(id);
        ask(&mut st, Ask::Join);
        assert_eq!(st.in_hand(PLAYER), Some(id));
        ask(&mut st, Ask::Set);
        assert_eq!(st.soc.p(id).droid.as_ref().expect("made").berth, Berth::Free);
        ask(&mut st, Ask::Quiet);
        assert!(st.soc.p(id).gist().is_some_and(|g| g.hush > st.soc.clock.t));
        ask(&mut st, Ask::Off);
        assert!(!st.soc.p(id).droid.as_ref().expect("made").on);
        // it is dark in there: there is one thing to do, or one may leave it
        let p = Parley::open(&st.soc, id, false, &mut Rng::new(1));
        assert_eq!(p.choices(&st.soc).iter().map(|c| c.ask).collect::<Vec<_>>(), [Ask::Wake, Ask::Bye]);
        ask(&mut st, Ask::Wake);
        assert!(st.soc.p(id).droid.as_ref().expect("made").on);
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").boot = 0.0;
        ask(&mut st, Ask::Free);
        assert!(!st.soc.p(id).droid.as_ref().expect("made").owned());
    }

    /// The whole of it, and no model behind anything: she is somebody's, and at her work, and no adventurer. She says no, and why. She is given
    /// reasons, and a word, and says yes; and then she walks, as far as one goes.
    #[test]
    fn talked_round() {
        let mut st = Stage::new(world(5), floor());
        let mut r = Rng::new(9);
        st.soc.people[PLAYER as usize].died = None;
        st.soc.p_mut(PLAYER).bag.slots.resize(20, None);
        let id = one(&mut st.soc, Class::Nandroid);
        owner(&mut st.soc, id);
        of_mind(&mut st.soc, id, 0.3, 0.8, 0.85, 0.85);
        st.soc.p_mut(id).tie_mut(PLAYER, 0.0).known = 0.3;
        st.put_here(id, Vec3::new(8.0, 64.0, 5.0));
        st.you = You { pos: Vec3::new(9.5, 64.0, 5.0), eye: Vec3::new(9.5, 65.6, 5.0), here: true, tall: 1.75, ..Default::default() };
        let mut p = Parley::open(&st.soc, id, false, &mut r);
        let mut say = |st: &mut Stage, p: &mut Parley, a: Ask, won: Option<bool>| {
            let c = choice(p, &st.soc, a).unwrap_or_else(|| panic!("{a:?} is not offered"));
            let odds = c.check.map_or(1.0, |c| c.1);
            let check = won.map(|w| (Skill::Talk, w as u8 as f32));
            p.say(&mut st.soc, &Choice { check, ..c }, &mut r);
            for x in &p.said[p.said.len() - 2..] { eprintln!("  {} {}", if x.0 { ">" } else { " " }, x.1) }
            for u in std::mem::take(&mut p.acts) {
                if let Upshot::Droid(c) = u { st.come_of(id, c).unwrap_or_else(|e| panic!("{a:?}: {e}")); }
            }
            odds
        };
        let shy = say(&mut st, &mut p, Ask::Join, Some(false));
        assert!(st.soc.p(id).follows == 0 && p.coax.refused == 1);
        for a in [Ask::Vouch, Ask::NoOrder, Ask::Return] { say(&mut st, &mut p, a, None); }
        let now = say(&mut st, &mut p, Ask::Join, Some(true));
        eprintln!("({shy:.2} at first, {now:.2} by then)");
        assert!(now > shy + 0.35 && st.soc.p(id).follows == PLAYER);
        // ---- forty paces, and she with one
        let mut heard = vec![];
        let from = st.get(id).expect("there").pos;
        for _ in 0..900 {
            if st.you.pos.x > -34.0 {
                st.you.pos.x -= 0.055;
                st.you.eye.x -= 0.055;
                st.you.vel = Vec3::new(-1.1, 0.0, 0.0);
            } else { st.you.vel = Vec3::ZERO }
            st.tick(0.05);
            for e in std::mem::take(&mut st.events) {
                if let Event::Say { who, text, .. } = e { if who == id { heard.push(text) } }
            }
        }
        let a = st.get(id).expect("still there");
        eprintln!("she has come {:.0} m, and stands {:.1} m off; on the way: {heard:#?}", a.pos.distance(from), a.pos.distance(st.you.pos));
        assert!(a.pos.distance(from) > 30.0 && a.pos.distance(st.you.pos) < 6.0 && a.react == React::Follow { who: PLAYER });
    }

    /// Asked whether they would sell, people name a price, or they do not: it depends on whether it is somebody to them. And it
    /// goes where the money comes from.
    #[test]
    fn would_you_sell_her() {
        let mut s = world(5);
        let mut r = Rng::new(12);
        s.people[PLAYER as usize].died = None;
        s.p_mut(PLAYER).coins = 9000.0;
        let id = one(&mut s, Class::Nandroid);
        let o = owner(&mut s, id);
        let now = s.clock.t;
        s.p_mut(o).coins = 400.0;
        s.p_mut(id).tie_mut(PLAYER, now).known = 0.4;
        s.p_mut(o).tags.retain(|t| t != "greedy");
        // to whom she is somebody
        s.p_mut(o).tie_mut(id, now).like = 1.0;
        s.p_mut(o).tie_mut(id, now).known = 1.0;
        s.p_mut(o).pheno();
        std::sync::Arc::make_mut(s.p_mut(o).pheno.as_mut().expect("a nature")).temper.empathy = 0.9;
        let mut p = Parley::open(&s, o, false, &mut r);
        let c = choice(&p, &s, Ask::SellOne).expect("one may ask");
        assert!(c.text.contains(&s.p(id).given), "{}", c.text);
        p.say(&mut s, &c, &mut r);
        assert!(p.coax.ware.is_none() && choice(&p, &s, Ask::Deal).is_none());
        // and to whom she is a thing
        s.p_mut(o).tie_mut(id, now).like = -0.4;
        std::sync::Arc::make_mut(s.p_mut(o).pheno.as_mut().expect("a nature")).temper.empathy = 0.1;
        let mut p = Parley::open(&s, o, false, &mut r);
        let c = choice(&p, &s, Ask::SellOne).expect("one may ask");
        p.say(&mut s, &c, &mut r);
        let (it, first, _) = p.coax.ware.expect("a price");
        assert!(it == id && first > 20.0);
        let c = choice(&p, &s, Ask::Haggle).expect("one may try");
        p.say(&mut s, &Choice { check: Some((Skill::Trade, 1.0)), ..c }, &mut r);
        let (_, less, _) = p.coax.ware.expect("a lower one");
        assert!(less < first);
        let c = choice(&p, &s, Ask::Deal).expect("for that much");
        p.say(&mut s, &c, &mut r);
        for x in &p.said { eprintln!("{} {}", if x.0 { ">" } else { " " }, x.1) }
        assert!(s.p(id).droid.as_ref().expect("made").owner == PLAYER && (s.p(PLAYER).coins - (9000.0 - less)).abs() < 0.5);
        assert!(p.acts.contains(&Upshot::Droid(Come::Bought(id))));
        // (they may have another. This one is not theirs to sell any more)
        let given = s.p(id).given.clone();
        assert!(Parley::open(&s, o, false, &mut r).plainly(&s, "would you sell her").is_none_or(|c| c.ask != Ask::SellOne || !c.text.contains(&given)));
    }

    /// Everybody there is in the towns of those who build them, sorted by what they are and by where they have got to.
    fn all_sorts(s: &Society) -> std::collections::BTreeMap<String, Vec<Id>> {
        let mut v = std::collections::BTreeMap::<String, Vec<Id>>::new();
        for p in s.people.iter().skip(2).filter(|p| p.alive()) {
            let Some(d) = p.droid.as_ref().filter(|d| d.on && d.boot <= 0.0) else { continue };
            let whose = if d.price.is_some() { "for sale" } else if d.owner != 0 { "somebody's" } else if d.firm.is_some() { "of the house" } else if d.past.iter().any(|x| x.what == Change::Freed) { "its own" } else { "nobody's" };
            let at = match perch(p) { Perch::About => whose.to_string(), Perch::In(t) => format!("in a {t:?}"), w => format!("{w:?}") };
            v.entry(format!("{:>18}, {at}", d.class().name())).or_default().push(p.id);
        }
        v
    }

    /// What they are like to talk to: one or two of every sort, wherever they have got to, from the first word to the last. `SORT` narrows
    /// it down ("nandroid, in a Light"), `EACH` says how many of each, `SKIP` which to begin with.
    #[test]
    #[ignore = "to be read, not a test"]
    fn read_aloud() {
        let get = |k: &str| std::env::var(k).ok();
        let (sort, each, skip) = (get("SORT").unwrap_or_default(), get("EACH").and_then(|v| v.parse().ok()).unwrap_or(1usize), get("SKIP").and_then(|v| v.parse().ok()).unwrap_or(0usize));
        let mut s = world(5);
        let mut r = Rng::new(100 + skip as u64);
        s.people[PLAYER as usize].died = None;
        s.p_mut(PLAYER).bag.slots.resize(20, None);
        s.p_mut(PLAYER).coins = 60.0;
        s.clock.t += 3.0 * DAY + 9.0 * HOUR;
        let order = [
            Ask::Name, Ask::Make, Ask::Whose, Ask::Work, Ask::Mark, Ask::Hurts, Ask::Before, Ask::Feelings, Ask::Want, Ask::News, Ask::Rumour, Ask::Town, Ask::Machines, Ask::Join, Ask::Vouch, Ask::Join, Ask::NoOrder, Ask::Danger, Ask::Return, Ask::Mend, Ask::Join, Ask::Compliment, Ask::Joke, Ask::Insult,
            Ask::Apologise, Ask::Threaten, Ask::Quiet, Ask::Off, Ask::Bye,
        ];
        for (k, ids) in all_sorts(&s).into_iter().filter(|q| q.0.contains(&sort)) {
            for id in ids.into_iter().skip(skip * each).take(each) {
                let (p, d) = (s.p(id).clone(), s.p(id).droid.clone().expect("made"));
                println!("\n======== {k}: {}, {} ({}); {}; {}", p.name(), d.describe(), d.model().name, p.role.title(), p.tags.join(" "));
                println!("         charge {:.2}, dread {:.2}, govern {:.2}, away {:.0}; {}", d.charge, d.dread, d.govern, d.away, s.status(id));
                let l = lean(&s, id, PLAYER).expect("one of them");
                println!("         asked along by a stranger: {:.2}, for it {}, against it {}", l.odds, l.why, l.not);
                // what it says by itself, to whoever is there
                let other = s.p(id).ties.iter().map(|t| t.who).find(|w| *w > PLAYER && s.p(*w).alive() && !s.p(*w).made() && s.p(*w).adult(&s.clock)).unwrap_or(PLAYER);
                for to in [other, other, PLAYER, PLAYER, 0] {
                    let t = if to == 0 { Topic::Droid(Cog::Mutter, None) } else { talk::topic(&s, id, to, &mut r) };
                    let what = format!("{t:?}").chars().take(34).collect::<String>();
                    let l = s.small_talk(id, to, &t, &mut r);
                    println!("   .. {l}   [{what}]");
                }
                let mut p = Parley::open(&s, id, false, &mut r);
                println!("   {}", p.said[0].1);
                for a in order {
                    let Some(c) = p.choices(&s).into_iter().find(|c| c.ask == a) else { continue };
                    let n = p.said.len();
                    p.say(&mut s, &c, &mut r);
                    println!("   > {}{}\n     {}", p.said[n].1, c.check.map_or(String::new(), |c| format!("  ({:.0} in the hundred)", c.1 * 100.0)), p.said[n + 1].1);
                    if p.over && a == Ask::Join {
                        println!("     (it comes)");
                    }
                    (p.over, p.acts) = (false, vec![]);
                }
            }
        }
    }

    /// How far each sort is from the door: how many in the hundred would say yes to somebody who has only just come up to them, and to the same
    /// person when they have said everything there is to be said; and what stands in the way.
    #[test]
    #[ignore = "a table to look at, not a test"]
    fn how_far_they_are_from_the_door() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        s.clock.t += 9.0 * HOUR;
        println!("{:>34} {:>5} {:>6} {:>6} {:>7}  against", "", "", "at once", "", "reasons");
        for (k, ids) in all_sorts(&s) {
            let (mut first, mut last, mut not) = (vec![], vec![], std::collections::BTreeMap::<&str, u32>::new());
            for id in ids.iter().copied() {
                let was = s.p(id).clone();
                let l = lean(&s, id, PLAYER).expect("one of them");
                first.push(l.odds);
                *not.entry(l.not).or_default() += 1;
                let mut r = Rng::new(id as u64);
                let mut p = Parley { with: id, coax: Coax { refused: 1, ..Default::default() }, ..Default::default() };
                for a in [Ask::Vouch, Ask::Danger, Ask::NoOrder, Ask::Return, Ask::Mend] {
                    if let Some(c) = p.choices(&s).into_iter().find(|c| c.ask == a) {
                        p.say(&mut s, &c, &mut r);
                    }
                }
                last.push(p.choices(&s).into_iter().find(|c| c.ask == Ask::Join).and_then(|c| c.check).map_or(0.0, |c| c.1));
                *s.p_mut(id) = was;
            }
            let of = |v: &mut Vec<f32>, k: f32| { v.sort_by(f32::total_cmp); v[((v.len() - 1) as f32 * k) as usize] * 100.0 };
            println!("{k:>34} {:>5} {:>3.0} {:>3.0} {:>3.0}  {:>3.0} {:>3.0} {:>3.0}  {not:?}", ids.len(), of(&mut first, 0.1), of(&mut first, 0.5), of(&mut first, 0.9), of(&mut last, 0.1), of(&mut last, 0.5), of(&mut last, 0.9));
        }
    }

    /// Somebody can be told that there is somebody in there, and may come to think so; or that there is not. And that is how they talk of
    /// them afterwards, and to them.
    #[test]
    fn there_is_somebody_in_there() {
        let mut s = world(5);
        let mut r = Rng::new(14);
        s.people[PLAYER as usize].died = None;
        let it = one(&mut s, Class::Nandroid);
        let c = s.clock;
        let who = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&c) && p.town == s.p(it).town }).expect("somebody");
        for (ask, up) in [(Ask::Defend, true), (Ask::Decry, false)] {
            s.p_mut(who).stand = 0.0;
            let was = regard(&s, who, Some(it)).0;
            let mut p = Parley::open(&s, who, false, &mut r);
            assert!(choice(&p, &s, ask).is_none(), "one does not begin with that");
            let a = choice(&p, &s, Ask::Androids).expect("there are some about");
            p.say(&mut s, &a, &mut r);
            let a = choice(&p, &s, ask).expect("and now one may say so");
            p.say(&mut s, &Choice { check: Some((Skill::Talk, 1.0)), ..a }, &mut r);
            for x in &p.said { eprintln!("{} {}", if x.0 { ">" } else { " " }, x.1) }
            assert!((regard(&s, who, Some(it)).0 > was) == up && s.p(who).stand.abs() > 0.1);
            assert!(choice(&p, &s, Ask::Defend).is_none() && choice(&p, &s, Ask::Decry).is_none(), "once is enough");
        }
    }

    /// Plain words are understood, for whoever has no list before them.
    #[test]
    fn plain_words_to_one_of_them() {
        // what is said to one of them, and nothing of what has always been said to anybody
        let of = |t: &str| meant(t).or_else(|| talk::meant(t));
        for (t, a) in [
            ("whose are you?", Ask::Whose), ("Whose arm is that?", Ask::Mark), ("what happened to your body?", Ask::Mark), ("does it hurt", Ask::Hurts), ("what do you want?", Ask::Want), ("shall I take you down from there?", Ask::Join), ("I'll have you mended.", Ask::Mend),
            ("I'll find you a new arm", Ask::Mend), ("be quiet", Ask::Quiet), ("I'm going to switch you off", Ask::Off), ("come with me", Ask::Join), ("I'll bring you back", Ask::Return), ("do you remember what was before", Ask::Before), ("what are you?", Ask::Make),
            ("shall I put you down here", Ask::Set), ("wake up", Ask::Wake), ("you're free", Ask::Free), ("would you sell her?", Ask::SellOne), ("who are you", Ask::Name), ("it isn't an order", Ask::NoOrder), ("I'll answer for it", Ask::Vouch), ("it isn't safe here", Ask::Danger),
        ] {
            assert_eq!(of(t), Some(a), "{t}");
        }
        // somebody who was born, and is told the same, is told what they were always told
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let c = s.clock;
        let who = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&c) && one_of_theirs(&s, *i).is_none() }).expect("somebody who has none");
        let mut p = Parley::open(&s, who, false, &mut Rng::new(3));
        p.used.clear();
        for t in ["I'll get you out of here", "what are you?", "I'll find you a doctor", "would you sell it", "be quiet"] {
            assert_eq!(p.plainly(&s, t).map(|c| c.ask), talk::meant(t).and_then(|a| p.choices(&s).into_iter().find(|c| c.ask == a)).map(|c| c.ask), "{t}");
        }
        let id = one(&mut s, Class::Nandroid);
        let p = Parley::open(&s, id, false, &mut Rng::new(3));
        assert_eq!(p.plainly(&s, "Be quiet, would you.").map(|c| c.ask), Some(Ask::Quiet));
    }

    /// One that has been led off is missed: it is written up, once, and with the arm that is not its own.
    #[test]
    fn it_is_written_up() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let o = owner(&mut s, id);
        s.p_mut(o).coins = 300.0;
        s.p_mut(id).follows = PLAYER;
        let n = s.notices.len();
        s.missed(id);
        s.missed(id);
        assert_eq!(s.notices.len(), n + 1);
        let t = s.notices.last().expect("one").text.clone();
        eprintln!("{t}");
        assert!(t.contains(&s.p(id).given) && t.contains("GONE"));
        assert!(s.p(o).memory.iter().any(|m| m.act == Deed::Stole));
        // whoever has nobody to miss them is not written up
        let free = one(&mut s, Class::Basic);
        s.p_mut(free).follows = PLAYER;
        s.free_android(free, 0);
        s.missed(free);
        assert_eq!(s.notices.len(), n + 1);
    }
}
