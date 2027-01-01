//! What a mind can do about it. Every tool acts on the real world, and the world has the
//! last word: nobody gives away what they do not have, or goes where there is no road.

use super::clockwork;
use super::iron;
use super::prompt;
use super::theirs;
use super::wire::{self, Call, Tool};
use crate::civ::arch::ARCHES;
use crate::life::beast;
use crate::life::board::{How, Task};
use crate::life::folk;
use crate::life::item::{self, *};
use crate::life::law;
use crate::life::live::*;
use crate::life::mind::Goal;
use crate::life::pen::{Page, Paper, Why};
use crate::life::person::{Id, *};
use crate::life::post::Spot;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::talk::{Parley, Upshot};
use crate::life::tidings::Tone;
use crate::world::props::p;
use glam::Vec3;
use serde::{Deserialize, Serialize};

const GOALS: &str = "sleep|eat|drink|work|rest|talk|go out|have fun|read|pray|visit|shop|stroll|explore|build|gather|steal|mourn|get treated|keep watch|trade|hide|wash|see about a weapon";
fn goal(t: &str) -> Option<Goal> {
    Some(match t.trim().to_lowercase().as_str() {
        "sleep" => Goal::Sleep, "eat" => Goal::Eat, "drink" => Goal::Drink, "work" => Goal::Work, "rest" => Goal::Rest, "talk" | "chat" => Goal::Chat, "go out" => Goal::Drinkup,
        "have fun" | "fun" => Goal::Fun, "read" => Goal::Read, "pray" => Goal::Worship, "visit" => Goal::Visit, "shop" => Goal::Shop, "stroll" | "walk" => Goal::Stroll, "explore" => Goal::Explore,
        "build" => Goal::Build, "gather" | "forage" => Goal::Forage, "steal" => Goal::Steal, "mourn" => Goal::Mourn, "get treated" => Goal::Heal, "keep watch" | "guard" => Goal::Guard,
        "charge" | "fill up" => Goal::Charge,
        "trade" => Goal::Trade, "hide" => Goal::Hide, "wash" => Goal::Wash, "see about a weapon" => Goal::Arm,
        _ => return None,
    })
}

macro_rules! tools {
    ($($id:ident $name:literal $about:literal [$(($a:literal, $k:expr, $d:literal)),*];)*) => {
        $(pub static $id: Tool = Tool { name: $name, about: $about, args: &[$(($a, $k, $d)),*] };)*
        pub static ALL: &[&Tool] = &[$(&$id),*];
    };
}
tools! {
    REMEMBER "remember" "Keep something in mind for good: a promise, a name, a suspicion, a plan." [("text", "text", "what to remember, in your own words"), ("weight", "number", "how much it matters, 1 to 10")];
    RECALL "recall" "Search your own memory." [("about", "text", "who or what to think back on")];
    FEEL "feel" "Let a feeling take hold. It shows on your face." [("emotion", "joy|sadness|anger|fear|disgust|surprise|love|shame|pride|boredom|grief", "which"), ("strength", "number", "0 to 1")];
    DRESS "weigh_dress" "Make up your mind about what you have on, here and now, and act on it. Leave out whatever is nought." [("shame", "number", "0 to 10"), ("cold", "number", "0 to 10"), ("pride", "number", "0 to 10"), ("cover", "number", "0 to 10, cover yourself with your arms"), ("hide", "number", "0 to 10, get out of sight"), ("hurry", "number", "0 to 10, walk faster, close to the wall"), ("ask", "number", "0 to 10, ask somebody for a coat"), ("home", "number", "0 to 10, go home and change"), ("brazen", "number", "0 to 10, let them look")];
    REGARD "regard" "Change what you think of somebody." [("person", "text", "who"), ("like", "number", "change in liking, -1 to 1"), ("trust", "number", "change in trust, -1 to 1"), ("why", "text", "optional, the reason")];
    LOOK "look" "Look round properly: who is here, what is within reach, what is for sale." [];
    ABOUT "about" "Everything you know of one person." [("person", "text", "who")];
    GO "go" "Set out to do something, now or at a set hour. Several in a row make a plan." [("what", GOALS, "what to do"), ("place", "text", "optional, a shop, a building, home, work, or another town"), ("person", "text", "optional, whom to do it with or go to see"), ("hour", "number", "optional, hour of the day 0 to 23; leave out for now"), ("why", "text", "the reason, in a few words")];
    DROP "forget_plan" "Give up whatever you had been meaning to do." [];
    SAY "say" "Say something aloud to somebody here, or ring them if you both carry handsets." [("person", "text", "to whom"), ("text", "text", "the words themselves")];
    GIVE "give" "Hand something over, asking nothing for it." [("person", "text", "to whom"), ("item", "text", "what"), ("count", "number", "how many")];
    OFFER "offer" "Propose a sale. They may refuse." [("person", "text", "to whom"), ("side", "sell|buy", "whether you are selling to them or buying from them"), ("item", "text", "what"), ("count", "number", "how many"), ("coins", "number", "the price for the lot")];
    PAY "pay" "Hand over money." [("person", "text", "to whom"), ("coins", "number", "how much"), ("why", "text", "what for")];
    ASK "hire" "Ask for something to be done, for money put by in advance: pinned on the board, asked in person, or by telephone." [("task", "fetch|deliver|hunt|rescue|scout|work|favour", "fetch an item, deliver a letter, hunt a beast, rescue somebody from the machines, scout the country, work at your bench, or anything else"), ("what", "text", "the item, beast, person or job it concerns"), ("count", "number", "optional, how many"), ("coins", "number", "what you will pay"), ("how", "board|person|phone", "how you ask"), ("person", "text", "optional, whom you ask, unless it goes on the board"), ("text", "text", "the words of the notice")];
    BOARD "read_board" "Read what is pinned to the town's notice board." [];
    TAKE "take_work" "Say you will do a piece of work from the board." [("number", "number", "the number on the notice")];
    FOLLOW "follow" "Go along with somebody wherever they go." [("person", "text", "whom")];
    LEAVE "stay_behind" "Stop following." [];
    ATTACK "attack" "Go for somebody. There is no taking it back." [("person", "text", "whom"), ("why", "text", "the reason")];
    ARMS "weapon" "What you do with a weapon you have on you: take it in your hand, put it away, let it fall, hold it on somebody as a warning, hand it over, or give back one you want no part of." [("do", "draw|put away|drop|point|hand over|refuse", "which of these"), ("weapon", "text", "optional, which one"), ("person", "text", "optional, at whom or to whom")];
    FLEE "flee" "Run." [("from", "text", "whom or what")];
    YIELD "stand_down" "Let it go: put up your weapon, and make others put up theirs." [];
    WATCH "call_watch" "Shout for the guards." [("person", "text", "whom they should take"), ("why", "text", "what was done")];
    WRITE "write" "Write a letter, a note or a book. A letter goes by post to whomever it is for; what is for everybody is pinned to the notice board; anything else you keep on you." [("kind", "letter|note|book", "which"), ("title", "text", "what it is called"), ("to", "text", "optional, whom it is for, or 'everybody'"), ("text", "text", "every word of it")];
    MAKE "make" "Make something at your own bench from what is in stock." [("item", "text", "what")];
    TREAT "treat" "See to somebody's wounds, if you know how." [("person", "text", "whose")];
    RAISE "raise" "Have a new building started on an empty plot in your town." [("what", "text", "what sort of building")];
    COURT "court" "Let somebody know you are fond of them." [("person", "text", "whom")];
    MARRY "marry" "Marry somebody who has said yes." [("person", "text", "whom")];
    SHOP "open_shop" "Show the person in front of you what you have to sell." [];
    END "end_talk" "Finish the conversation and go back to your own business." [];
}

/// Something put to the player that they may take or leave.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub id: u32,
    pub from: Id,
    pub item: u16,
    pub n: u16,
    pub price: f32,
    /// they are selling; otherwise they want to buy
    pub sells: bool,
    /// a notice they would like answered, instead of goods
    #[serde(default)]
    pub work: u32,
    pub when: f64,
    /// this one in particular, and no other of its kind
    #[serde(default)]
    pub piece: Option<Piece>,
}
impl Offer {
    /// What it is about, as it would be said: "Old Mercy", "two loaves of bread".
    pub fn what(&self) -> String {
        self.piece.map_or_else(|| item::some(self.n, item::def(self.item).name), |p| bloom_arms::name::called(&p.facts()))
    }
}

/// A word by telephone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub with: Id,
    pub mine: bool,
    pub text: String,
    pub when: f64,
    pub read: bool,
}

/// What one can do without, when there is little room for being told about it: last first.
const SPARE: [&str; 21] = ["remember", "feel", "regard", "end_talk", "say", "go", "give", "open_shop", "offer", "pay", "follow", "stay_behind", "attack", "stand_down", "flee", "take_work", "call_watch", "recall", "hire", "look", "write"];
/// The same for those who were made, to whom other things matter.
const SPARE_MADE: [&str; 32] = [
    "remember", "feel", "regard", "end_talk", "follow", "be_carried", "ask_to_be_put", "stay_behind", "say", "go", "give", "open_shop", "offer", "pay", "attack", "stand_down", "flee", "take_work", "call_watch", "ask_for_mending", "plead", "switch_off", "tell_whose", "go_back_to_work", "recall",
    "hire", "self_check", "look", "write", "hum", "give_part", "about",
];

/// And for whoever was born and has one of those before them, or has one: the four that are about it (`theirs`) come among the rest where they are of use.
const SPARE_THEIRS: [&str; 25] = [
    "remember", "feel", "regard", "end_talk", "say", "go", "give", "open_shop", "tell_android", "switch_android", "offer", "pay", "follow", "stay_behind", "attack", "stand_down", "flee", "take_up_head", "take_work", "call_watch", "settle_android", "recall", "hire", "look", "write",
];

/// As many of the tools as can be told of in so many letters.
pub fn handy(mut v: Vec<&'static Tool>, most: usize) -> Vec<&'static Tool> {
    // (whoever can go over themselves part by part was put together)
    let spare: &[&str] = if v.iter().any(|t| t.name == clockwork::CHECK.name) { &SPARE_MADE } else if v.iter().any(|t| theirs::NAMES.contains(&t.name)) { &SPARE_THEIRS } else { &SPARE };
    let rank = |t: &Tool| spare.iter().position(|n| *n == t.name).unwrap_or(spare.len());
    while v.len() > 8 && v.iter().map(|t| t.size()).sum::<usize>() > most {
        let i = (0..v.len()).max_by_key(|i| (rank(v[*i]), *i)).unwrap_or(0);
        v.remove(i);
    }
    v
}

/// The tools it makes sense to hand somebody now.
pub fn kit(st: &Stage, who: Id, you: bool, whole: bool) -> Vec<&'static Tool> {
    let s = &st.soc;
    let q = s.p(who);
    if q.made() {
        return clockwork::kit(st, who, you, whole);
    }
    let grown = q.adult(&s.clock);
    let mut v = vec![&REMEMBER, &RECALL, &FEEL, &REGARD];
    if grown && st.get(who).is_some_and(|a| a.dress.worn.undress > 0.3 || a.dress.worn.mess() > 0.4 || a.dress.worn.posing || a.dress.sits.cold > 0.5) {
        v.push(&DRESS);
    }
    if you {
        v.push(&END);
        if q.post.is_some_and(|p| s.lots.get(&(p.town, p.lot)).is_some_and(|f| folk::sells(f.trade))) || q.role == Role::Trader {
            v.push(&SHOP);
        }
    }
    if !whole {
        return v;
    }
    v.extend([&LOOK, &ABOUT, &GO, &GIVE, &OFFER, &PAY, &SAY, &YIELD, &FLEE, &WATCH, &WRITE]);
    if q.role != Role::Stock {
        v.push(&BOARD);
        v.push(&TAKE);
        if grown && q.coins > 6.0 {
            v.push(&ASK);
        }
    }
    if grown {
        v.push(if q.follows != 0 { &LEAVE } else { &FOLLOW });
        v.push(&ATTACK);
        if q.role != Role::Stock && q.bag.iter().any(|s| s.arms().is_some_and(|p| !p.class.is_tool())) {
            v.push(&ARMS);
        }
        v.push(&COURT);
        if q.partner == 0 && q.ties.iter().any(|t| t.love > 0.5) {
            v.push(&MARRY);
        }
    }
    if !q.plan.is_empty() {
        v.push(&DROP);
    }
    if q.skill(Skill::Medicine) > 0.3 {
        v.push(&TREAT);
    }
    if q.post.is_some() {
        v.push(&MAKE);
    }
    if matches!(q.role, Role::Mayor | Role::Ruler | Role::Builder) {
        v.push(&RAISE);
    }
    // (and what there is to do about one of those who were made, for whoever has one before them or has the papers for one: nobody else)
    v.extend(theirs::kit(st, who));
    v
}

pub(super) fn text<'a>(c: &'a Call, k: &str) -> &'a str {
    c.args[k].as_str().unwrap_or("").trim()
}
pub(super) fn num(c: &Call, k: &str) -> Option<f32> {
    // small models send numbers in quotes
    c.args[k].as_f64().map(|v| v as f32).or_else(|| c.args[k].as_str().and_then(|s| s.trim().parse().ok())).filter(|v| v.is_finite())
}

/// Whoever is meant by a name, a trade, or a word like "the traveller".
pub fn person(st: &Stage, by: Id, name: &str, you: bool) -> Option<Id> {
    let s = &st.soc;
    let t = name.trim().trim_start_matches("the ").trim_start_matches("The ").to_lowercase();
    if t.is_empty() {
        return you.then_some(PLAYER);
    }
    let me = s.p(PLAYER);
    if matches!(t.as_str(), "traveller" | "traveler" | "stranger" | "player" | "you" | "customer" | "visitor") || t == me.given.to_lowercase() || t == me.name().to_lowercase() || t.starts_with(&format!("{} (", me.name().to_lowercase())) {
        return Some(PLAYER);
    }
    let at: Vec3 = st.get(by).map_or(s.whereabouts(by).into(), |a| a.pos);
    let mut near: Vec<(f32, Id)> = st.near(at, 40.0).filter(|x| x.id > PLAYER && x.id != by && x.id < beast::BEAST0).map(|x| ((x.pos - at).length(), x.id)).collect();
    if near.is_empty() {
        if let Some(l) = s.errands.get(by as usize).and_then(|e| e.as_ref()).and_then(|e| e.lot) {
            near = s.present(l).filter(|i| *i != by).map(|i| (3.0, i)).collect();
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let full = |q: &Person| t == q.name().to_lowercase() || t == format!("{} {}", q.given, q.family).to_lowercase() || t == format!("{} {}", q.family, q.given).to_lowercase();
    let first = |q: &Person| t == q.given.to_lowercase() || t.split(|c: char| !c.is_alphanumeric()).next() == Some(q.given.to_lowercase().as_str());
    let trade = |q: &Person| t.contains(q.role.title());
    let ties: Vec<Id> = s.p(by).ties.iter().map(|x| x.who).filter(|i| *i > PLAYER).collect();
    let town = &s.towns[s.p(by).town as usize].folk;
    let all = || near.iter().map(|x| x.1).chain(ties.iter().copied()).chain(town.iter().copied()).filter(|i| *i != by);
    all().find(|i| full(s.p(*i))).or_else(|| all().find(|i| first(s.p(*i)))).or_else(|| all().find(|i| trade(s.p(*i)))).or_else(|| all().find(|i| s.p(*i).family.to_lowercase() == t))
}

/// A lot by the name over its door, what it is, or whose it is.
fn place(s: &Society, by: Id, name: &str) -> Option<(u16, u16)> {
    let t = name.trim().trim_start_matches("the ").to_lowercase();
    let q = s.p(by);
    match t.as_str() {
        "" => return None,
        "home" | "my home" | "my house" => return q.home.map(|h| (h.town, h.lot)),
        "work" | "my work" | "my shop" => return q.post.map(|h| (h.town, h.lot)),
        _ => {}
    }
    let n = s.land.towns[q.town as usize].lots.len() as u16;
    let name_of = |l: (u16, u16)| s.lots.get(&l).map_or(String::new(), |f| f.name.to_lowercase());
    (0..n)
        .map(|l| (q.town, l))
        .find(|l| { let n = name_of(*l); !n.is_empty() && (n == t || n.contains(&t) || t.contains(&n)) })
        .or_else(|| (0..n).map(|l| (q.town, l)).find(|l| s.land.stands(*l) && { let a = ARCHES[s.drawn(*l) as usize].name; t.contains(a) || a.contains(t.as_str()) }))
        .or_else(|| {
            let p = s.land.history.living().find(|p| p.name.to_lowercase() == t)?;
            (!s.land.towns[p.id as usize].lots.is_empty()).then_some((p.id, 0))
        })
}

/// An item by name, near enough.
pub(super) fn thing(name: &str) -> Option<u16> {
    let t = name.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("some ").to_lowercase();
    item::by_name(&t).or_else(|| t.strip_suffix('s').and_then(item::by_name)).or_else(|| item::by_name(&format!("loaf of {t}"))).or_else(|| if t.len() < 4 { None } else { item::all().find(|i| { let n = item::def(*i).name; n.contains(&t) || t.contains(n) && n.len() > 3 }) })
}

impl Stage {
    /// Leave off, and take up the next thing that was planned.
    pub fn set_out(&mut self, id: Id) {
        match self.at.get(&id).copied() {
            Some(i) => {
                if let Some(mut a) = self.live[i].take() {
                    if a.react.is_none() && a.bound == Bound::Free {
                        self.turn_page(&mut a);
                    }
                    self.live[i] = Some(a);
                }
            }
            None if self.soc.p(id).alive() => {
                self.soc.finish(id);
                if self.soc.p(id).alive() {
                    self.soc.next(id);
                }
            }
            None => {}
        }
    }

    /// Words from one person to another, near at hand or down a wire.
    pub fn tell(&mut self, from: Id, to: Id, words: &str) -> Result<(), String> {
        let now = self.soc.clock.t;
        let (a, b) = (self.get(from).map(|a| a.pos), if to == PLAYER { self.you.here.then_some(self.you.pos) } else { self.get(to).map(|b| b.pos) });
        let close = match (a, b) {
            (Some(a), Some(b)) => (a - b).length() < 11.0,
            (None, None) => to != PLAYER && { let l = |i: Id| self.soc.errands[i as usize].as_ref().and_then(|e| e.lot); l(from).is_some() && l(from) == l(to) },
            _ => false,
        };
        let both = |st: &Stage| st.soc.p(from).bag.count(HANDSET) > 0 && st.soc.p(to).bag.count(HANDSET) > 0;
        if close {
            if let Some(i) = self.at.get(&from).copied() {
                if let Some(mut l) = self.live[i].take() {
                    self.speak(&mut l, to, words.into(), 0.6);
                    self.live[i] = Some(l);
                }
            }
        } else if both(self) {
            self.words_pass(from, to, words, 0.3, None, super::agent::Via::Wire);
            if to == PLAYER {
                self.messages.push(Message { with: from, mine: false, text: words.into(), when: now, read: false });
                let n = self.soc.p(from).given.clone();
                self.events.push(Event::Sound { name: "ding", at: self.you.pos, loud: 0.7 });
                self.toast(Tone::Word, format!("{n}: {words}"));
            }
        } else {
            return Err("They are too far off to hear.".into());
        }
        if to != PLAYER {
            let n = prompt::called(&self.soc, to, from);
            self.soc.p_mut(to).note(now, format!("{n} said to me: \"{words}\""), 0.35, vec![from]);
            self.brain.stir(to, &format!("{n} has spoken to you: \"{words}\""));
        }
        Ok(())
    }

    /// Give up a number of something to somebody else. Returns what went.
    fn pass(&mut self, from: Id, to: Id, item: u16, n: u16, sold: bool) -> Option<Stack> {
        let (mut left, mut all): (u16, Option<Stack>) = (n, None);
        while left > 0 {
            // (it may be in more pockets than one)
            let b = &mut self.soc.p_mut(from).bag;
            // (a head with somebody in it is not goods. What is round somebody's neck goes like anything else, as it always has)
            let Some(k) = b.find(|s| s.id == item && (item == COLLAR || !s.locked())) else { break };
            let Some(s) = b.slots[k].as_mut() else { break };
            let mut t = s.clone();
            t.n = left.min(s.n);
            s.n -= t.n;
            if s.n == 0 {
                b.slots[k] = None;
            }
            left -= t.n.max(1);
            if sold {
                t.trade();
            }
            t.owner = 0;
            match &mut all { Some(a) => a.n += t.n, None => all = Some(t.clone()) }
            if to == PLAYER { self.give(t) } else { let _ = self.soc.p_mut(to).bag.add(t); }
        }
        all
    }

    /// What the player does about an offer.
    pub fn settle_offer(&mut self, id: u32, yes: bool) -> Result<String, String> {
        let Some(k) = self.offers.iter().position(|o| o.id == id) else { return Err("That offer has gone.".into()) };
        let o = self.offers.remove(k);
        let now = self.soc.clock.t;
        let you = self.soc.p(PLAYER).given.clone();
        if !yes {
            self.soc.p_mut(o.from).note(now, format!("{you} turned down my offer."), 0.2, vec![PLAYER]);
            return Ok(String::new());
        }
        if o.work != 0 {
            self.soc.take_on(PLAYER, o.work)?;
            self.soc.said_yes(o.from);
            self.soc.p_mut(o.from).note(now, format!("{you} said they would do what I asked."), 0.5, vec![PLAYER]);
            return Ok("You say you will do it.".into());
        }
        let (seller, buyer) = if o.sells { (o.from, PLAYER) } else { (PLAYER, o.from) };
        if !self.may_have(buyer, o.item) {
            return Err(Stage::TOO_YOUNG.into());
        }
        if self.soc.p(buyer).coins < o.price {
            return Err("There is not the money for it.".into());
        }
        if let Some(p) = o.piece {
            if !self.soc.hand_over(seller, buyer, p, o.price) {
                return Err("It is not there to be had any more, or there is nowhere to put it.".into());
            }
            self.out_of_hand(o.from, p);
        } else {
            if self.soc.p(seller).bag.count(o.item) < o.n as u32 {
                return Err("There is not enough of it.".into());
            }
            self.pass(seller, buyer, o.item, o.n, true);
            self.soc.p_mut(buyer).coins -= o.price;
            self.soc.p_mut(seller).coins += o.price;
        }
        let t = self.soc.p_mut(o.from).tie_mut(PLAYER, now);
        (t.like, t.trust) = ((t.like + 0.04).min(1.0), (t.trust + 0.05).min(1.0));
        self.soc.p_mut(o.from).note(now, format!("I {} {you} {} for {:.0} coins.", if o.sells { "sold" } else { "bought from" }, o.what(), o.price), 0.3, vec![PLAYER]);
        Ok(format!("{} for {:.0} coins.", o.what(), o.price))
    }

    /// Do what a mind has asked for. Always answers with what came of it.
    pub fn act_on(&mut self, who: Id, c: &Call, mut talk: Option<&mut Parley>) -> String {
        let you = talk.is_some();
        let now = self.soc.clock.t;
        let clock = self.soc.clock;
        // (those who were made can do other things, and some of these they cannot)
        if let Some(o) = clockwork::act(self, who, c, &mut talk) {
            return o;
        }
        // (and those who were born can do something about them)
        if let Some(o) = theirs::act(self, who, c, &mut talk) {
            return o;
        }
        let grown = |st: &Stage, i: Id| st.soc.p(i).adult(&clock);
        let near = |st: &Stage, i: Id, r: f32| -> bool {
            if you && i == PLAYER { return true }
            let at = |k: Id| if k == PLAYER { Some(st.you.pos) } else { st.get(k).map(|a| a.pos) };
            match (at(who), at(i)) {
                (Some(a), Some(b)) => (a - b).length() < r,
                (None, None) => { let l = |k: Id| st.soc.errands.get(k as usize).and_then(|e| e.as_ref()).and_then(|e| e.lot); l(who).is_some() && l(who) == l(i) }
                _ => false,
            }
        };
        macro_rules! whom {
            ($k:literal) => {
                match person(self, who, text(c, $k), you) { Some(i) if i != who => i, _ => return format!("There is nobody called \"{}\" that you know of.", text(c, $k)) }
            };
        }
        match c.name.as_str() {
            "remember" => {
                let w = num(c, "weight").unwrap_or(5.0) / 10.0;
                let about = if you { vec![PLAYER] } else { vec![] };
                self.soc.p_mut(who).note(now, text(c, "text"), w, about);
                "You will remember it.".into()
            }
            "recall" => {
                let t = text(c, "about");
                let about: Vec<Id> = person(self, who, t, false).into_iter().collect();
                let v = prompt::recall(&self.soc, who, &about, t, 8);
                if v.is_empty() { "Nothing comes to mind.".into() } else { v.join("\n") }
            }
            "weigh_dress" => {
                if !grown(self, who) {
                    return "You are dressed as you should be.".into();
                }
                let v: Vec<f32> = crate::life::attire::Sits::NAMES.iter().map(|k| (num(c, k).unwrap_or(0.0) / 10.0).clamp(0.0, 1.0)).collect();
                let till = self.time + 180.0;
                let Some(a) = self.get_mut(who) else { return "Nobody can see you.".into() };
                a.dress.told = Some((crate::life::attire::Sits::of(&v), till));
                (a.dress.t, a.dress.seek) = (0.0, 0.0);
                "You will go by that.".into()
            }
            "feel" => {
                let (e, v) = (text(c, "emotion").to_lowercase(), num(c, "strength").unwrap_or(0.5).clamp(0.0, 1.0));
                if e == "love" && !grown(self, who) {
                    return "You are too young for that.".into();
                }
                self.soc.p_mut(who).mood.add(&e, v * 0.5);
                if let Some(a) = self.get_mut(who) {
                    a.feel(&e, v);
                }
                "It shows.".into()
            }
            "regard" => {
                let i = whom!("person");
                let (l, t) = (num(c, "like").unwrap_or(0.0).clamp(-1.0, 1.0) * 0.3, num(c, "trust").unwrap_or(0.0).clamp(-1.0, 1.0) * 0.3);
                let k = self.soc.p_mut(who).tie_mut(i, now);
                k.like = (k.like + l).clamp(-1.0, 1.0);
                k.trust = (k.trust + t).clamp(-1.0, 1.0);
                k.known = (k.known + 0.03).min(1.0);
                k.last = now;
                let how = prompt::feeling(k);
                let n = prompt::called(&self.soc, who, i);
                if !text(c, "why").is_empty() {
                    self.soc.p_mut(who).note(now, format!("What I think of {n}: {}", text(c, "why")), 0.35, vec![i]);
                }
                format!("{n}: {how}.")
            }
            "look" => {
                let mut o = prompt::scene(self, who);
                let at: Vec3 = self.get(who).map_or(self.soc.whereabouts(who).into(), |a| a.pos);
                if let Some(f) = self.soc.land.lot_at(at.x as i32, at.z as i32).and_then(|l| self.soc.lots.get(&l)) {
                    let v: Vec<String> = f.stock.iter().take(14).map(|s| s.said()).collect();
                    if !v.is_empty() {
                        o += &format!(" On the shelves: {}.", folk::list(&v));
                    }
                }
                o
            }
            "about" => {
                let i = whom!("person");
                let s = &self.soc;
                let q = s.p(i);
                let old = clockwork::looks_to_be(s, i).unwrap_or_else(|| format!("about {} years old", (q.age(&clock) / 5.0).round() as i32 * 5));
                let mut o = format!("{}: {}, {old}, in {}.", prompt::called(s, who, i), q.role.title(), s.land.history.places[q.says_from(&s.people) as usize].name);
                match s.p(who).tie(i) {
                    Some(t) => o += &format!(" {}; {}.", prompt::kin(t.kin), prompt::feeling(t)),
                    None => o += " You have never spoken.",
                }
                let v = prompt::recall(s, who, &[i], &q.given, 6);
                if !v.is_empty() {
                    o += &format!("\n{}", v.join("\n"));
                }
                o
            }
            "go" => {
                // (there is no lead that would go into anybody who was born)
                let Some(g) = goal(text(c, "what")).filter(|g| *g != Goal::Charge || self.soc.p(who).made()) else { return "You cannot think how to begin.".into() };
                if matches!(g, Goal::Drinkup | Goal::Steal | Goal::Guard) && !grown(self, who) {
                    return "You are too young for that.".into();
                }
                let with = if text(c, "person").is_empty() { 0 } else { whom!("person") };
                let lot = place(&self.soc, who, text(c, "place"));
                if lot.is_none() && !text(c, "place").is_empty() && with == 0 {
                    return format!("You know of no {} here.", text(c, "place"));
                }
                let hour = num(c, "hour").map_or(-1.0, |h| h.rem_euclid(24.0));
                let why = if text(c, "why").is_empty() { "they made up their mind to".to_string() } else { text(c, "why").to_string() };
                let step = Intent { goal: g, lot, who: with, hour, why, task: 0, at: None, from: 0.0 };
                let q = self.soc.p_mut(who);
                if q.plan.len() >= 8 {
                    q.plan.remove(0);
                }
                let first = q.plan.is_empty();
                q.plan.push(step);
                if first && hour < 0.0 && !you {
                    self.set_out(who);
                    return format!("You set out: {}.", self.soc.status(who));
                }
                "You make up your mind to it.".into()
            }
            "forget_plan" => {
                self.soc.p_mut(who).plan.clear();
                "You let it go.".into()
            }
            "say" => {
                let i = whom!("person");
                let t = text(c, "text").trim_matches('"').to_string();
                if t.is_empty() {
                    return "You open your mouth, and close it again.".into();
                }
                if i == PLAYER {
                    if let Some(p) = &mut talk {
                        p.said.push((false, t));
                        return "You say it.".into();
                    }
                }
                match self.tell(who, i, &t) { Ok(()) => "You say it.".into(), Err(e) => e }
            }
            "weapon" => {
                let to = if !text(c, "person").is_empty() { Some(whom!("person")) } else { you.then_some(PLAYER) };
                let far = if text(c, "do").eq_ignore_ascii_case("point") { 14.0 } else { 5.0 };
                let to = to.filter(|i| near(self, *i, far));
                self.take_arms(who, text(c, "do"), text(c, "weapon"), to, talk.as_deref_mut())
            }
            "give" => {
                let i = whom!("person");
                // (one weapon is not like another: they give the one they mean)
                if let Some(p) = iron::which(self.soc.p(who), text(c, "item")) {
                    return if near(self, i, 5.0) { self.gives_away(who, i, p) } else { "They are not close enough to hand anything to.".into() };
                }
                let Some(k) = thing(text(c, "item")) else { return format!("There is no such thing as \"{}\".", text(c, "item")) };
                let n = num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16;
                if !near(self, i, 5.0) {
                    return "They are not close enough to hand anything to.".into();
                }
                if matches!(item::def(k).kind, What::Weapon(_) | What::Ammo) && !grown(self, i) {
                    return "Not to a child.".into();
                }
                if !self.may_have(i, k) {
                    return Stage::TOO_YOUNG.into();
                }
                let Some(s) = self.pass(who, i, k, n, false) else { return format!("You have no {}.", item::def(k).name) };
                let what = s.said();
                let worth = s.value() * s.n as f32;
                let t = self.soc.p_mut(i).tie_mut(who, now);
                t.like = (t.like + 0.04 + (worth + 1.0).ln() * 0.03).min(1.0);
                let town = self.soc.p(who).town;
                if i != PLAYER {
                    self.soc.lives_through(i, Memory { when: now, act: Deed::Gift, by: who, to: i, place: town, feel: 0.35, sure: 1.0, from: 0, note: what.clone() });
                } else {
                    let g = self.soc.p(who).given.clone();
                    self.toast(Tone::Gift, format!("{g} gives you {what}."));
                }
                format!("You hand over {what}.")
            }
            "offer" => {
                let i = whom!("person");
                if let Some(p) = iron::which(self.soc.p(if text(c, "side") != "buy" { who } else { i }), text(c, "item")) {
                    return self.offer_arms(who, i, p, text(c, "side") != "buy", num(c, "coins").unwrap_or(0.0).clamp(0.0, 1e6).round(), you, near(self, i, 11.0));
                }
                let Some(k) = thing(text(c, "item")) else { return format!("There is no such thing as \"{}\".", text(c, "item")) };
                let n = num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16;
                let price = num(c, "coins").unwrap_or(0.0).clamp(0.0, 1e6).round();
                let sells = text(c, "side") != "buy";
                let (seller, buyer) = if sells { (who, i) } else { (i, who) };
                if matches!(item::def(k).kind, What::Weapon(_) | What::Ammo) && !(grown(self, who) && grown(self, i)) {
                    return "No. Not that, and not at that age.".into();
                }
                if !self.may_have(buyer, k) {
                    return if sells { Stage::TOO_YOUNG.into() } else { "Nobody would sell you that at your age.".into() };
                }
                if self.soc.p(who).bag.count(k) < n as u32 && sells {
                    return format!("You do not have {}.", item::some(n, item::def(k).name));
                }
                if !sells && self.soc.p(who).coins < price {
                    return "You do not have the money.".into();
                }
                let phones = self.soc.p(who).bag.count(HANDSET) > 0 && self.soc.p(i).bag.count(HANDSET) > 0;
                if !near(self, i, 11.0) && !phones {
                    return "They are not here to ask.".into();
                }
                let what = item::some(n, item::def(k).name);
                if i == PLAYER {
                    self.next_offer += 1;
                    self.offers.retain(|o| o.from != who);
                    self.offers.push(Offer { id: self.next_offer, from: who, item: k, n, price, sells, work: 0, when: now, piece: None });
                    if !you {
                        let g = self.soc.p(who).given.clone();
                        let _ = self.tell(who, PLAYER, &format!("{} {what} for {price:.0} coins?", if sells { "Would you take" } else { "Would you let me have" }));
                        self.toast(Tone::Word, format!("{g} makes you an offer."));
                    }
                    return "They are thinking about it.".into();
                }
                // what it is worth to them
                // (one sword is not like another)
                let one = self.soc.p(seller).bag.iter().find(|s| s.id == k).map_or(item::def(k).value, |s| s.value());
                let fair = one * n as f32 * self.soc.towns[self.soc.p(i).town as usize].market.price(k) / item::def(k).value.max(0.01);
                let like = self.soc.p(i).tie(who).map_or(0.0, |t| t.like);
                let good = if sells { price <= fair * (1.1 + 0.3 * like) && self.soc.p(i).coins >= price * 1.5 } else { price >= fair * (0.9 - 0.3 * like) && self.soc.p(i).bag.count(k) >= n as u32 };
                if !good {
                    return format!("{} shakes their head.", self.soc.p(i).given);
                }
                self.pass(seller, buyer, k, n, true);
                self.soc.p_mut(buyer).coins -= price;
                self.soc.p_mut(seller).coins += price;
                format!("Done: {what} for {price:.0} coins.")
            }
            "pay" => {
                let i = whom!("person");
                let n = num(c, "coins").unwrap_or(0.0).clamp(0.0, 1e6).round();
                if self.soc.p(who).coins < n || n <= 0.0 {
                    return "You do not have it.".into();
                }
                if !near(self, i, 6.0) {
                    return "They are not here to pay.".into();
                }
                self.soc.p_mut(who).coins -= n;
                self.soc.p_mut(i).coins += n;
                let t = self.soc.p_mut(i).tie_mut(who, now);
                (t.like, t.trust) = ((t.like + 0.05).min(1.0), (t.trust + 0.08).min(1.0));
                if i == PLAYER {
                    let g = self.soc.p(who).given.clone();
                    self.toast(Tone::Gift, format!("{g} gives you {n:.0} coins."));
                }
                format!("You pay {n:.0} coins.")
            }
            "hire" => self.hire(who, c, you),
            "read_board" => {
                let town = self.soc.p(who).town;
                let v: Vec<String> = self.soc.notices_for(who, Some(town)).iter().map(|n| format!("#{}: \"{}\" ({}, {:.0} coins, asked by {}{})", n.id, n.text, n.terms(&self.soc), n.pay, self.soc.p(n.by).name(), if n.taker == who { "; you have said you will" } else { "" })).collect();
                if v.is_empty() { "The board is bare.".into() } else { v.join("\n") }
            }
            "take_work" => match self.soc.take_on(who, num(c, "number").unwrap_or(0.0) as u32) {
                Ok(()) => {
                    if !you {
                        self.set_out(who);
                    }
                    "You take the notice down and put it in your pocket.".into()
                }
                Err(e) => e,
            },
            "follow" => {
                let i = whom!("person");
                if !grown(self, who) || self.soc.p(who).role == Role::Stock && i != PLAYER {
                    return "You cannot.".into();
                }
                self.soc.p_mut(who).follows = i;
                match &mut talk {
                    Some(p) if i == PLAYER => p.acts.push(Upshot::Follow),
                    _ => if let Some(a) = self.get_mut(who) { a.react = React::Follow { who: i } },
                }
                "You go along with them.".into()
            }
            "stay_behind" => {
                let was = std::mem::take(&mut self.soc.p_mut(who).follows);
                match &mut talk {
                    Some(p) if was == PLAYER => p.acts.push(Upshot::Unfollow),
                    _ => if let Some(a) = self.get_mut(who) { if matches!(a.react, React::Follow { .. }) { a.react = React::None } },
                }
                "You stay where you are.".into()
            }
            "attack" => {
                let i = whom!("person");
                if !grown(self, who) || !grown(self, i) {
                    return "No. You would not do that.".into();
                }
                let why = text(c, "why").to_string();
                let n = prompt::called(&self.soc, who, i);
                self.soc.p_mut(who).note(now, format!("I went for {n}: {why}"), 0.8, vec![i]);
                match &mut talk {
                    Some(p) if i == PLAYER => { p.acts.push(Upshot::Attack); p.hostile = true; p.calmed = false; p.over = true; }
                    _ => {
                        if !near(self, i, 30.0) {
                            return "They are not here.".into();
                        }
                        if let Some(a) = self.get_mut(who) { a.react = React::Fight { foe: i, t: 0.0 } }
                    }
                }
                "You go for them.".into()
            }
            "flee" => {
                let from = person(self, who, text(c, "from"), you).and_then(|i| if i == PLAYER { Some(self.you.pos) } else { self.get(i).map(|a| a.pos) });
                if let Some(p) = &mut talk { p.over = true; }
                match self.get_mut(who) {
                    Some(a) => { let from = from.unwrap_or(a.pos); a.react = React::Flee { from, t: 12.0 }; "You run.".into() }
                    None => "You get away from there.".into(),
                }
            }
            "stand_down" => {
                self.soc.p_mut(who).mood.anger *= 0.3;
                match &mut talk {
                    Some(p) => { p.calmed = true; p.acts.push(Upshot::StandDown); }
                    None => if let Some(a) = self.get_mut(who) { if matches!(a.react, React::Fight { .. }) { a.react = React::None; a.drawn = false; } },
                }
                "You let it go.".into()
            }
            "call_watch" => {
                let i = whom!("person");
                if self.get(who).is_none() {
                    return "Nobody hears.".into();
                }
                let why = text(c, "why").to_string();
                let at = self.get(who).map_or(Vec3::ZERO, |a| a.pos);
                // what do they actually have to say? The worst they know, or only that there
                // was trouble; the watch will make of it what it is worth
                let worst = self.soc.p(who).memory.iter().filter(|m| m.by == i && m.when > self.soc.p(i).squared).max_by(|a, b| law::price(a).total_cmp(&law::price(b))).cloned().filter(|m| law::price(m) > 0.0);
                let town = self.soc.p(who).town;
                let m = worst.unwrap_or(Memory { when: now, act: Deed::Trespass, by: i, to: who, place: town, feel: -0.3, sure: if grown(self, i) { 0.8 } else { 0.1 }, from: 0, note: why.clone() });
                let n = prompt::called(&self.soc, who, i);
                self.soc.p_mut(who).note(now, format!("I am going to the watch about {n}: {why}"), 0.6, vec![i]);
                self.soc.p_mut(who).word = Some(law::Word { m, at: at.into(), ring: false, tried: 0 });
                if let Some(p) = &mut talk { p.over = true; }
                let law_near = self.near(at, 26.0).any(|s| s.id > PLAYER && s.id < beast::BEAST0 && !s.down && self.soc.p(s.id).role.law() && s.id != i);
                let phone = self.soc.p(who).bag.count(HANDSET) > 0;
                if let Some(a) = self.get_mut(who) {
                    a.pressed = 0.0;
                    if matches!(a.react, React::Held { .. }) { a.react = React::None }
                }
                if law_near { "You go straight to the guard you can see.".into() } else if phone { "You take out your handset and ring them. Somebody may answer.".into() } else if self.soc.find_help(who).is_some() { "You set off to find one of them. It will take as long as the walk takes.".into() } else { "You do not know where the watch is. You will have to ask.".into() }
            }
            "write" => {
                let t = text(c, "text").to_string();
                if t.is_empty() {
                    return "The page stays empty.".into();
                }
                let kind = match text(c, "kind") { "book" => p::BOOK, _ => p::LETTER };
                let by = self.soc.p(who).name();
                // ---- it is for somebody, and goes to them
                let to = text(c, "to").to_string();
                let title = wire::one_line(text(c, "title"), 80);
                let page = |paper| Page { paper, title: if title.is_empty() { format!("From {by}") } else { title.clone() }, text: format!("{}\n\n{by}", t.chars().take(2400).collect::<String>()), by: who, hand: by.clone(), when: now, told: true, ..Default::default() };
                let everybody = matches!(to.trim().to_lowercase().as_str(), "everybody" | "everyone" | "all" | "the board" | "board" | "the town");
                if kind == p::LETTER && everybody {
                    let town = self.soc.p(who).town;
                    self.soc.leave(Why::Chat, 0, page(Paper::Note), Spot::Board(town), 6.0);
                    return "It is on the notice board, for everybody to read.".into();
                }
                if let Some(o) = person(self, who, &to, false).filter(|o| kind == p::LETTER && !to.trim().is_empty() && *o != who) {
                    self.soc.leave(Why::Chat, o, page(Paper::Letter), Spot::Sent(now + 5.0 * crate::time::HOUR), 25.0);
                    return format!("It is in the post. {} will have it by the morning.", if o == PLAYER { "The traveller".to_string() } else { self.soc.p(o).given.clone() });
                }
                let mut s = Stack::new(goods(kind), 1);
                s.text = Some(format!("{}\n\n{t}\n\n{by}", text(c, "title")));
                let _ = self.soc.p_mut(who).bag.add(s);
                self.soc.p_mut(who).practise(Skill::Art, 0.5);
                "It is written, and in your pocket.".into()
            }
            "make" => {
                let Some(k) = thing(text(c, "item")) else { return format!("Nobody has ever made \"{}\".", text(c, "item")) };
                let Some(l) = self.soc.p(who).post.map(|p| (p.town, p.lot)) else { return "You have no bench.".into() };
                let stations: Vec<u16> = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().filter_map(|s| if let crate::civ::town::SpotKind::Bench(b) = s.what { Some(b) } else { None }).collect();
                let Some(r) = RECIPES.iter().find(|r| r.make.0 == k && (r.station == 0 || stations.contains(&r.station))) else { return "Not at your bench.".into() };
                let have = |st: &Stage, i: u16| st.soc.p(who).bag.count(i) + st.soc.lots.get(&l).map_or(0, |f| f.stock.count(i));
                if let Some((i, n)) = r.take.iter().find(|(i, n)| have(self, *i) < *n as u32) {
                    return format!("You are short of {}.", item::some(*n, item::def(*i).name));
                }
                for (i, n) in r.take {
                    let mine = self.soc.p_mut(who).bag.take(*i, *n);
                    if let Some(f) = self.soc.lots.get_mut(&l).filter(|_| mine < *n) {
                        f.stock.take(*i, *n - mine);
                    }
                }
                self.soc.p_mut(who).practise(r.skill, 0.6);
                if crate::life::armoury::is_arm(r.make.0) {
                    let name = self.soc.forge_one(who, l, r.make.0);
                    return format!("You make it, and put your mark on it: {name}.");
                }
                self.soc.p_mut(who).bag.give(r.make.0, r.make.1);
                format!("You make {}.", item::some(r.make.1, item::def(r.make.0).name))
            }
            "treat" => {
                let i = whom!("person");
                let k = self.soc.p(who).skill(Skill::Medicine);
                if !near(self, i, 5.0) {
                    return "They are not here.".into();
                }
                if self.soc.p(i).made() {
                    // (a bandage is of no use to whoever has oil in them. It is the same door as for anybody else with a hand free: `spark`)
                    return self.patch(who, i).unwrap_or_else(|e| e);
                }
                if self.soc.p(i).body.plight() < 0.02 {
                    return "There is nothing wrong with them that you can see.".into();
                }
                for (m, d) in [(TOURNIQUET, Med::Tourniquet), (ANTISEPTIC, Med::Antiseptic), (SUTURES, Med::Suture), (BANDAGE, Med::Bandage), (SPLINT, Med::Splint)] {
                    if self.soc.p(who).bag.count(m) > 0 && matches!(item::def(m).kind, What::Heal(_)) && self.soc.p_mut(i).body.treat(d, k, None, None) {
                        self.soc.p_mut(who).bag.take(m, 1);
                    }
                }
                self.soc.mend(i, who, k);
                "You do what can be done.".into()
            }
            "raise" => {
                let town = self.soc.p(who).town;
                let t = text(c, "what").to_lowercase();
                let lots = &self.soc.land.towns[town as usize].lots;
                let busy = self.soc.towns[town as usize].sites.len();
                if busy >= 3 {
                    return "There is more than enough half-built already.".into();
                }
                let pick = lots.iter().enumerate().filter(|(i, l)| l.plot > 0 && !self.soc.land.stands((town, *i as u16)) && !lots.iter().enumerate().any(|(j, o)| o.plot == l.plot && (self.soc.land.stands((town, j as u16)) || self.soc.towns[town as usize].sites.iter().any(|s| s.lot == j as u16)))).map(|(i, l)| (ARCHES[l.order.arch as usize].name.contains(&t) || t.contains(ARCHES[l.order.arch as usize].name), i as u16)).max();
                match pick {
                    Some((_, l)) => {
                        self.soc.break_ground(town, l, 0.5);
                        format!("Ground is broken for a {}.", ARCHES[self.soc.drawn((town, l)) as usize].name)
                    }
                    None => "There is no empty plot in town.".into(),
                }
            }
            "court" => {
                let i = whom!("person");
                let s = &self.soc;
                if !grown(self, who) || !grown(self, i) || folk::akin(s.p(who), s.p(i)) || !folk::drawn_to(s.p(who), s.p(i)) {
                    return "No. Not that.".into();
                }
                let t = self.soc.p_mut(who).tie_mut(i, now);
                t.love = (t.love + 0.08).min(1.0);
                if i != PLAYER && folk::drawn_to(self.soc.p(i), self.soc.p(who)) {
                    let like = self.soc.p(i).tie(who).map_or(0.0, |t| t.like);
                    let single = self.soc.p(i).partner == 0;
                    let t = self.soc.p_mut(i).tie_mut(who, now);
                    if like > 0.15 && single {
                        t.love = (t.love + 0.07).min(1.0);
                        return "They look pleased.".into();
                    }
                    return "They do not seem to have noticed.".into();
                }
                "You let it be seen.".into()
            }
            "marry" => {
                let i = whom!("person");
                let s = &self.soc;
                let both = s.p(who).tie(i).is_some_and(|t| t.love > 0.5) && (i == PLAYER || s.p(i).tie(who).is_some_and(|t| t.love > 0.5));
                if !grown(self, who) || !grown(self, i) || s.p(who).partner != 0 || s.p(i).partner != 0 || folk::akin(s.p(who), s.p(i)) || !both {
                    return "It is not to be, or not yet.".into();
                }
                match &mut talk {
                    Some(p) if i == PLAYER => p.acts.push(Upshot::Wed),
                    _ if i == PLAYER => return "Ask them to their face.".into(),
                    _ => self.soc.wed(who, i),
                }
                "You are married.".into()
            }
            "open_shop" => match &mut talk {
                Some(p) => { p.acts.push(Upshot::OpenTrade); "You show them.".into() }
                None => "Nobody is at the counter.".into(),
            },
            "end_talk" => {
                if let Some(p) = &mut talk { p.over = true; p.acts.push(Upshot::Leave); }
                "You go back to your own business.".into()
            }
            n => format!("You do not know how to \"{n}\"."),
        }
    }

    fn hire(&mut self, who: Id, c: &Call, you: bool) -> String {
        let town = self.soc.p(who).town;
        let what = text(c, "what");
        let n = num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16;
        let pay = num(c, "coins").unwrap_or(0.0).clamp(0.0, 1e5);
        let how = match text(c, "how") { "phone" => How::Phone, "person" => How::Person, _ => How::Board };
        let to = if how == How::Board { 0 } else { match person(self, who, text(c, "person"), you) { Some(i) if i != who => i, _ => return "There is nobody by that name to ask.".into() } };
        let task = match text(c, "task") {
            "fetch" => match thing(what) { Some(item) => Task::Fetch { item, n }, None => return format!("Nobody would know what you mean by \"{what}\".") },
            "hunt" => {
                let t = what.to_lowercase();
                match beast::KINDS.iter().position(|k| t.contains(k.name) || k.name.contains(t.as_str()) && t.len() > 2) { Some(k) => Task::Hunt { kind: k as u8, n }, None => return format!("There is no such beast as \"{what}\".") }
            }
            "rescue" => {
                // whoever is meant is not in town, that being the trouble
                let t = what.to_lowercase();
                match self.soc.p(who).ties.iter().map(|t| t.who).find(|i| self.soc.p(*i).role == Role::Stock && t.contains(&self.soc.p(*i).given.to_lowercase())) { Some(w) => Task::Rescue { who: w }, None => return "They have not been taken, that you know of.".into() }
            }
            "deliver" => match person(self, who, what, false) { Some(i) if i > PLAYER => Task::Deliver { to: i }, _ => return "Deliver it to whom?".into() },
            "scout" => match self.soc.frontier(who) { Some((cell, _)) => Task::Scout { cell }, None => return "There is nothing left to find.".into() },
            "work" => match self.soc.p(who).post.map(|p| (p.town, p.lot)).and_then(|l| self.soc.opening(l).map(|o| (l, o))) { Some((lot, (spot, role))) => Task::Work { role, lot, spot }, None => return "You have no bench standing empty.".into() },
            _ => Task::Favour,
        };
        let words = if text(c, "text").is_empty() { what.to_string() } else { text(c, "text").to_string() };
        let Some(id) = self.soc.ask_for(who, town, task, pay, words.clone(), how, to) else { return "You cannot put that much by.".into() };
        if to == PLAYER {
            self.next_offer += 1;
            let when = self.soc.clock.t;
            self.offers.push(Offer { id: self.next_offer, from: who, item: 0, n: 0, price: pay, sells: false, work: id, when, piece: None });
            if !you {
                let _ = self.tell(who, PLAYER, &words);
            }
            return "They are thinking about it.".into();
        }
        if to != 0 {
            let _ = self.tell(who, to, &words);
            // they weigh the money against the walk, and against who is asking
            let q = self.soc.p(to);
            let like = q.tie(who).map_or(0.0, |t| t.like);
            let need = 1.0 - (q.coins / 90.0).min(1.0);
            let hard = match task { Task::Rescue { .. } => 60.0, Task::Hunt { n, .. } => 14.0 * n as f32, Task::Scout { .. } => 30.0, Task::Fetch { item, n } => item::def(item).value * n as f32 + 3.0, Task::Work { .. } => 0.0, _ => 6.0 };
            let yes = pay * (0.8 + need * 0.6 + like * 0.5) > hard && like > -0.35 && q.plan.is_empty() && (q.post.is_none() || !matches!(task, Task::Work { .. }));
            if yes && self.soc.take_on(to, id).is_ok() {
                return format!("{} agrees to it.", self.soc.p(to).given);
            }
            if let Some(n) = self.soc.notices.iter_mut().find(|n| n.id == id) {
                // it goes up on the board instead
                (n.to, n.how) = (0, How::Board);
            }
            return format!("{} says no. You pin it to the board instead.", self.soc.p(to).given);
        }
        format!("It goes up on the board as #{id}, with {pay:.0} coins put by.")
    }
}

#[cfg(test)]
mod tests {
    use super::super::brain::tests::staged;
    use super::*;

    /// What is paid for is handed over: all of it, out of however many pockets.
    #[test]
    fn all_of_it() {
        let (mut st, v) = staged(2);
        let (a, b) = (v[0], v[1]);
        let k = item::all().find(|k| (2..17).contains(&item::def(*k).stack) && st.may_have(b, *k)).expect("something that comes in small heaps");
        let n = item::def(k).stack as u16 * 2 + 1;
        for i in [a, b] {
            st.soc.p_mut(i).bag = crate::life::item::Bag::sized(16);
        }
        st.soc.p_mut(a).bag.give(k, n + 3);
        let s = st.pass(a, b, k, n, true).expect("they have it");
        assert_eq!((s.n, st.soc.p(a).bag.count(k), st.soc.p(b).bag.count(k)), (n, 3, n as u32));
        assert_eq!(st.pass(a, b, k, 40, false).map(|s| s.n), Some(3), "no more than there is");
    }
}
