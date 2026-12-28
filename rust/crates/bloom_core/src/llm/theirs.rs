//! What a mind that was born can do about one of those who were made.
//!
//! It can tell it what to do, as far as its word goes with that one; put a hand to the switch at the back of its neck; take up one that is only a
//! head; and say what is to become of one that is its own. That is four tools ([`kit`]), and they are handed out only to whoever has one of them
//! before them, or has the papers for one: everybody else has in their hands exactly what they always had.
//!
//! None of it is done here. Each goes through the door that everybody goes through who has no model for a mind (`life::sayso`, `life::theirs`), so
//! whoever stands about sees it, both of the two remember it, and the governor and the mind of the one it is done to have the last word: it may say no,
//! and then what comes back is that it has said no.

use super::tools::{num, person, text, TREAT};
use super::wire::{Call, Tool};
use crate::life::clockwork::{perch, Perch};
use crate::life::item::Skill;
use crate::life::person::{Id, *};
use crate::life::sayso::{Order, Rank};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::life::talk::{cap, Parley};
use crate::life::theirs::Carry;
use crate::life::tidings::Tone;
use crate::droid::Go;

pub static TELL: Tool = Tool {
    name: "tell_android",
    about: "Tell an android what to do: one that is yours, or your household's, or that works where you work. It may say no.",
    args: &[("person", "text", "which of them"), ("what", "come along|wait here|go home|fill up|fetch food|take a message|fetch somebody home|see to something", "what it is to do"), ("to", "text", "optional, for a message: whom it is for; or whom it is to fetch"), ("words", "text", "optional: the words of the message, or what it is to see to, such as 'the cups'")],
};
pub static SWITCH: Tool = Tool {
    name: "switch_android",
    about: "The switch at the back of its neck. Off is not sleep: it is nothing, and then it is later. It knows whose hand it was.",
    args: &[("person", "text", "which of them"), ("to", "off|on", "off or on")],
};
pub static HEAD: Tool = Tool {
    name: "take_up_head",
    about: "An android of whom there is only a head, or a head and a trunk, cannot go anywhere by itself. Pick it up, put it down, or take it somewhere.",
    args: &[("person", "text", "which of them"), ("do", "pick up|put down|set it in a lamp|take it home|bring it back to its owner|sell it at the yard", "what you do with it")],
};
pub static PAPERS: Tool = Tool {
    name: "settle_android",
    about: "What is to become of an android that you have the papers for.",
    args: &[("person", "text", "which of yours"), ("do", "have it mended|have its governor tightened|have its governor let out|sell it|give it away|set it free", "what you mean to do; with a tight governor it does as it is told, and with one that has been let out it may say no; whoever is set free belongs to nobody, and there is no taking it back"), ("to", "text", "optional, to whom; leave it out to sell it over a counter"), ("coins", "number", "optional, what you ask for it")],
};
pub const NAMES: [&str; 4] = [TELL.name, SWITCH.name, HEAD.name, PAPERS.name];

/// Those of them who are here, the nearest first: near enough to be spoken to, or in the same house, for whoever is out of sight.
fn here(st: &Stage, who: Id) -> Vec<Id> {
    let s = &st.soc;
    match st.get(who) {
        Some(a) => {
            let mut v: Vec<(f32, Id)> = st.near(a.pos, 14.0).filter(|x| x.id != who && s.people.get(x.id as usize).is_some_and(|p| p.made() && p.alive())).map(|x| ((x.pos - a.pos).length(), x.id)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().map(|x| x.1).collect()
        }
        None => s.errands.get(who as usize).and_then(|e| e.as_ref()).and_then(|e| e.lot).map_or(vec![], |l| s.present(l).filter(|i| *i != who && s.p(*i).made() && s.p(*i).alive()).collect()),
    }
}

/// The tools it makes sense to hand somebody who was born, for whatever they have to do with one of those; none, for whoever has nothing to do with one.
pub fn kit(st: &Stage, who: Id) -> Vec<&'static Tool> {
    let s = &st.soc;
    let q = s.p(who);
    if q.made() || !q.adult(&s.clock) || q.role == Role::Stock {
        return vec![];
    }
    let near = here(st, who);
    let mut v = vec![];
    if near.iter().any(|i| s.rank_with(who, *i) >= Rank::Work && s.p(*i).wakeful()) {
        v.push(&TELL);
    }
    if near.iter().any(|i| s.p(*i).droid.as_ref().is_some_and(|d| d.price.is_none() && !d.head.broken() && if d.on { s.rank_with(who, *i) >= Rank::House } else { d.charge > 0.0 })) {
        v.push(&SWITCH);
    }
    if near.iter().any(|i| s.p(*i).droid.as_ref().is_some_and(|d| d.go() == Go::Not && d.price.is_none())) {
        v.push(&HEAD);
    }
    // (one that is coming to bits before one's eyes. Whoever knows about wounds has that to hand in any case, and to stop a hole in one of those one need not have learnt it)
    if q.skill(Skill::Medicine) <= 0.3 && near.iter().any(|i| s.wants_seeing_to(*i)) {
        v.push(&TREAT);
    }
    // (whoever has one knows that they have one, wherever it is)
    if near.iter().copied().chain(q.ties.iter().map(|t| t.who)).any(|i| s.people.get(i as usize).is_some_and(|p| p.alive() && p.droid.as_ref().is_some_and(|d| d.owner == who))) {
        v.push(&PAPERS);
    }
    v
}

/// Whichever of them is meant: by name; by what it looks like; or the only one there is.
fn which(st: &Stage, who: Id, name: &str) -> Option<Id> {
    let s = &st.soc;
    let t = name.trim().trim_start_matches("the ").trim_start_matches("my ").to_lowercase();
    let near = here(st, who);
    let own = s.p(who).ties.iter().map(|t| t.who).filter(|i| s.people.get(*i as usize).is_some_and(|p| p.alive() && p.droid.as_ref().is_some_and(|d| d.owner == who)));
    let mut all: Vec<Id> = near.clone();
    all.extend(own.filter(|i| !near.contains(i)));
    if t.is_empty() || matches!(t.as_str(), "it" | "him" | "her" | "android" | "head") {
        // (whichever is nearest; and of heads, the nearest head)
        return all.iter().copied().find(|i| t != "head" || s.p(*i).prone());
    }
    let is = |i: &Id| { let q = s.p(*i); let g = q.given.to_lowercase(); t == q.name().to_lowercase() || t == g || t.split(|c: char| !c.is_alphanumeric()).next() == Some(g.as_str()) };
    all.iter().copied().find(is).or_else(|| all.iter().copied().find(|i| t.contains(s.p(*i).sort()))).or_else(|| person(st, who, name, false).filter(|i| s.p(*i).made()))
}

/// What a mind has asked for that has to do with one of them. Nothing, if it was something else that it asked for.
pub fn act(st: &mut Stage, who: Id, c: &Call, talk: &mut Option<&mut Parley>) -> Option<String> {
    if !NAMES.contains(&c.name.as_str()) || st.soc.p(who).made() {
        return None;
    }
    if !st.soc.p(who).adult(&st.soc.clock) {
        return Some("You are too young for that.".into());
    }
    let Some(id) = which(st, who, text(c, "person")) else { return Some(format!("There is no android here that you would call \"{}\".", text(c, "person"))) };
    let given = st.soc.p(id).given.clone();
    let near = here(st, who).contains(&id) || st.soc.p(id).droid.as_ref().is_some_and(|d| d.berth.bearer() == Some(who));
    let now = st.soc.clock.t;
    let note = |st: &mut Stage, t: String, w: f32| st.soc.p_mut(who).note(now, t, w, vec![id]);
    Some(match c.name.as_str() {
        "tell_android" => {
            if !near {
                return Some(format!("{given} is not here to be told anything."));
            }
            let what = text(c, "what").to_lowercase();
            let o = match what.as_str() {
                "come along" | "come" | "follow" => Order::Along,
                "wait here" | "wait" | "stay" => Order::Stay,
                "go home" | "home" => Order::Home,
                "fill up" | "charge" => Order::Fill,
                "fetch food" | "food" | "shop" => Order::Food,
                "take a message" | "message" => match person(st, who, text(c, "to"), talk.is_some()).filter(|i| *i != who && *i != id && !text(c, "to").is_empty()) { Some(to) => Order::Say(to), None => return Some(format!("There is nobody called \"{}\" whom it could find.", text(c, "to"))) },
                "fetch somebody home" | "fetch" => match person(st, who, text(c, "to"), false).filter(|i| *i != who && *i != id && !text(c, "to").is_empty()) { Some(to) => Order::Fetch(to), None => return Some(format!("There is nobody called \"{}\" whom it could look for.", text(c, "to"))) },
                _ => return Some(match st.sets_it_to(who, id, if text(c, "words").is_empty() { what.as_str() } else { text(c, "words") }) { Ok(job) => format!("{given} has heard, and sees about {job}."), Err(e) => e }),
            };
            match st.gives_word(who, id, o, text(c, "words").trim_matches('"')) {
                Ok(()) => {
                    note(st, format!("I told {given} to {}.", o.told()), 0.2);
                    format!("{given} does as you say.")
                }
                Err(e) => e,
            }
        }
        "switch_android" => {
            if !near {
                return Some(format!("{given} is not here."));
            }
            let on = text(c, "to").eq_ignore_ascii_case("on");
            // (from across the room there is first of all the room to be crossed: they go over, and do it when they get there)
            if st.gap_to(who, id).is_some_and(|d| d > 2.4) && talk.is_none() {
                return Some(if st.goes_over_to(who, id, if on { Order::On } else { Order::Off }) { format!("You go over to {given}.") } else { format!("You cannot get at {given} from here.") });
            }
            match st.gives_word(who, id, if on { Order::On } else { Order::Off }, "") {
                Ok(()) if on => format!("There is a click. {given} looks at you."),
                Ok(()) => {
                    note(st, format!("I switched {given} off."), 0.35);
                    format!("There is a click, and nobody is in there.")
                }
                Err(e) => e,
            }
        }
        "take_up_head" => {
            let what = match text(c, "do").to_lowercase() { t if t.contains("lamp") => Carry::Lamp, t if t.contains("home") => Carry::Home, t if t.contains("back") => Carry::Back, t if t.contains("yard") || t.contains("sell") => Carry::Yard, t if t.contains("down") => Carry::Down, _ => Carry::Up };
            match st.sees_about_a_head(who, id, what) { Ok(l) => l, Err(e) => e }
        }
        _ => {
            if st.soc.p(id).droid.as_ref().is_none_or(|d| d.owner != who) {
                return Some(format!("You have no papers for {given}."));
            }
            let what = text(c, "do").to_lowercase();
            let to = text(c, "to");
            let buyer = if to.is_empty() { None } else { match person(st, who, to, talk.is_some()).filter(|i| *i != who && *i != id) { Some(i) => Some(i), None => return Some(format!("There is nobody called \"{to}\" that you know of.")) } };
            let price = num(c, "coins").unwrap_or(0.0).clamp(0.0, 1e6).round();
            match what.as_str() {
                w if w.contains("mend") => match st.soc.means_to_mend(who, id) { Ok(l) => { note(st, format!("I am having {given} seen to: {l}."), 0.3); format!("You make up your mind to it: {l}, at the bench, as soon as may be.") } Err(e) => e },
                w if w.contains("governor") => match st.soc.means_to_turn(who, id, w.contains("tight")) { Ok(()) => { note(st, format!("I mean to have {given}'s governor {}.", if w.contains("tight") { "seen to" } else { "let out" }), 0.4); "You make up your mind to it. It is done at a bench, and you will have to take it there.".into() } Err(e) => e },
                w if w.contains("free") => match st.tear_papers(who, id) {
                    Ok(()) => { note(st, format!("I tore up {given}'s papers."), 0.9); format!("You tear them across, and across again. {given} is nobody's.") }
                    Err(e) => e,
                },
                w if w.contains("sell") && buyer.is_none() => match st.soc.means_to_sell(who, id) { Ok(()) => { note(st, format!("I mean to sell {given}."), 0.4); "You make up your mind to it. You will have to take it there.".into() } Err(e) => e },
                w if w.contains("sell") && buyer == Some(PLAYER) => {
                    let ask = if price > 0.0 { price } else { st.soc.asking(who, id) };
                    match talk {
                        // (whoever stands there has it before them, and may say done)
                        Some(p) => { p.coax.ware = Some((id, ask, 0)); format!("You have named a price: {ask:.0} coins. They are thinking about it.") }
                        None => { let _ = st.tell(who, PLAYER, &format!("Would you have {given}? {ask:.0} coins, papers and all.")); "You have asked. They will have to come and talk about it.".into() }
                    }
                }
                w => {
                    let Some(to) = buyer else { return Some("To whom?".into()) };
                    let price = if w.contains("sell") { if price > 0.0 { price } else { st.soc.asking(who, id) } } else { 0.0 };
                    match st.hands_over(who, id, to, price) {
                        Ok(()) => {
                            let n = if to == PLAYER { "the traveller".to_string() } else { st.soc.p(to).name() };
                            note(st, if price > 0.0 { format!("I sold {given} to {n} for {price:.0} coins.") } else { format!("I gave {given} to {n}.") }, 0.6);
                            if to == PLAYER {
                                let me = st.soc.p(who).given.clone();
                                st.toast(Tone::Gift, format!("{me} gives you {given}, and the papers with it."));
                            }
                            format!("The papers are {}'s now.", if to == PLAYER { "the traveller".to_string() } else { st.soc.p(to).given.clone() })
                        }
                        Err(e) => e,
                    }
                }
            }
        }
    })
}

/// How far somebody's word goes with the one before them, and what it is about at the moment on that account: for whoever is told what they make of it.
pub fn say_in_it(s: &Society, id: Id, x: Id) -> String {
    let q = s.p(x);
    let mut o = String::new();
    match s.rank_with(id, x) {
        Rank::None | Rank::Papers => {}
        Rank::House => o += &format!(" {} does what is said in your house, or where you work, and you are one of those who may say it.", q.given),
        Rank::Work => o += &format!(" {} works where you work, and you may tell it what there is to do there.", q.given),
    }
    if let Some(t) = q.told.as_deref() {
        let by = if t.by == id { "You have".to_string() } else if t.by == PLAYER { "The traveller has".into() } else { format!("{} has", s.p(t.by).given) };
        o += &match t.what { Order::Off => format!(" {by} switched it off."), w => format!(" {by} told it to {}.", w.told()) };
    }
    o
}
/// The same for the one that has been told: what it is about, and by whose word.
pub fn on_whose_word(s: &Society, id: Id) -> String {
    let q = s.p(id);
    let Some(t) = q.told.as_deref().filter(|t| t.what != Order::Off) else { return String::new() };
    let by = if t.by == PLAYER { "The traveller".to_string() } else { s.p(t.by).given.clone() };
    if !matches!(perch(q), Perch::About) {
        return String::new();
    }
    match t.what {
        Order::Say(w) => format!(" {by} has sent you to {} with these words: \"{}\"", if w == PLAYER { "the traveller".into() } else { s.p(w).name() }, t.words),
        w => format!(" {} told you to {}, and that is what you are doing.", cap(&by), w.told()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::brain::tests::staged;
    use super::super::{prompt, tools};
    use super::*;
    use crate::droid::{Change, Class, Seat};
    use crate::life::live::Step;
    use crate::life::made::Draft;
    use glam::Vec3;
    use serde_json::{json, Value};

    fn call(st: &mut Stage, who: Id, n: &str, a: Value) -> String {
        st.act_on(who, &Call { id: "x".into(), name: n.into(), args: a }, None)
    }
    /// (Whether somebody is cold enough to think of their coat is another matter, and changes from one minute to the next.)
    fn names(st: &Stage, who: Id) -> Vec<&'static str> {
        tools::kit(st, who, false, true).iter().map(|t| t.name).filter(|n| *n != "weigh_dress").collect()
    }
    /// So many people who stand there and have nowhere to go, and are nothing to one another. (The first two of a town are as a rule married, and then what belongs to the one goes by the word of the other.)
    fn waiting(n: usize) -> (Stage, Vec<Id>) {
        let (mut st, v) = staged(n);
        for i in &v {
            if let Some(a) = st.get_mut(*i) {
                a.plan = [Step::Wait(5000.0)].into();
            }
            let q = st.soc.p_mut(*i);
            q.partner = 0;
            q.children.clear();
        }
        (st, v)
    }
    /// One of them beside those two, and somebody's.
    fn beside(st: &mut Stage, c: Class, owner: Id) -> Id {
        let (t, culture) = { let q = st.soc.p(owner); (q.town, q.culture) };
        let at = st.get(owner).map_or(Vec3::new(4.0, 64.0, 4.0), |a| a.pos + Vec3::Z * 1.4);
        let id = st.soc.make_android(&Draft::new(c, Role::None, t, culture), at.into());
        st.soc.give_android(id, owner);
        let d = st.soc.p_mut(id).droid.as_mut().expect("made");
        (d.govern, d.dread, d.charge) = (0.95, 0.0, 1.0);
        st.put_here(id, at);
        st.sit_in(0.05);
        id
    }

    /// Whoever has nothing to do with one of them has in their hands what they always had, and is told what they always were, to the letter. One comes in, and there is more; it
    /// goes out again, and it is as it was.
    #[test]
    fn with_none_about_everything_is_as_it_was() {
        let (mut st, v) = waiting(2);
        let (who, other) = (v[0], v[1]);
        let (kit0, told) = (names(&st, who), prompt::scene(&st, who));
        assert!(kit(&st, who).is_empty() && !kit0.iter().any(|n| NAMES.contains(n)));
        let id = beside(&mut st, Class::Nandroid, other);
        // it is somebody else's: there is nothing that this one could tell it
        assert_eq!(names(&st, who), kit0);
        assert!(names(&st, other).contains(&"tell_android") && names(&st, other).contains(&"settle_android"));
        assert!(prompt::scene(&st, who) != told && prompt::scene(&st, other).contains("yours"));
        st.dismiss(id);
        st.soc.p_mut(id).died = Some(0.0);
        st.sit_in(0.05);
        assert_eq!(names(&st, who), kit0);
        assert_eq!(names(&st, other).iter().filter(|n| NAMES.contains(n)).count(), 0);
        assert_eq!(prompt::scene(&st, who), told);
    }

    /// A mind tells its own to go home, and it goes; tells it to stop, and it is dark; puts it on again. What it does is what everybody's hand and word do: it is written down for both of
    /// them. Somebody else's does nothing of the kind.
    #[test]
    fn it_does_as_it_is_told_by_a_mind() {
        let (mut st, v) = waiting(2);
        let (who, other) = (v[0], v[1]);
        let id = beside(&mut st, Class::Basic, who);
        let name = st.soc.p(id).given.clone();
        let whom = st.soc.p(other).name();
        let o = call(&mut st, who, "tell_android", json!({ "person": name, "what": "take a message", "to": whom, "words": "Not before seven." }));
        assert!(o.contains("does as you say"), "{o}");
        assert!(st.soc.p(id).told.as_deref().is_some_and(|t| t.what == Order::Say(other) && t.words == "Not before seven." && t.by == who));
        assert!(st.soc.p(who).journal.iter().any(|n| n.text.contains("take a message")));
        assert!(on_whose_word(&st.soc, id).contains("Not before seven") && say_in_it(&st.soc, who, id).contains("take a message"));
        let o = call(&mut st, who, "switch_android", json!({ "person": name, "to": "off" }));
        assert!(o.contains("nobody is in there") && st.soc.p(id).droid.as_ref().is_some_and(|d| !d.on && d.past.last().is_some_and(|p| p.what == Change::Switched && p.by == who)), "{o}");
        assert!(names(&st, who).contains(&"switch_android"));
        let o = call(&mut st, who, "switch_android", json!({ "person": "it", "to": "on" }));
        assert!(o.contains("looks at you") && st.soc.p(id).droid.as_ref().is_some_and(|d| d.on), "{o}");
        // ---- and whoever it does not belong to
        st.soc.p_mut(id).droid.as_mut().expect("made").boot = 0.0;
        let o = call(&mut st, other, "tell_android", json!({ "person": name, "what": "go home" }));
        assert!(o.contains("belongs to"), "{o}");
        // ---- one that has a mind of its own about it
        let now = st.soc.clock.t;
        st.soc.p_mut(id).droid.as_mut().expect("made").govern = 0.02;
        let t = st.soc.p_mut(id).tie_mut(who, now);
        (t.like, t.trust, t.fear) = (-0.7, -0.7, 0.0);
        let o = call(&mut st, who, "tell_android", json!({ "person": name, "what": "wait here" }));
        assert!(o.contains("will not") && st.soc.p(who).memory.iter().any(|m| m.act == Deed::Balked && m.by == id), "{o}");
    }

    /// What is to become of it: a leg that is not there is seen about; it changes hands for money, and the money changes hands as well; and its papers are torn up.
    #[test]
    fn what_is_to_become_of_it() {
        let (mut st, v) = waiting(2);
        let (who, other) = (v[0], v[1]);
        let id = beside(&mut st, Class::Nandroid, who);
        let name = st.soc.p(id).given.clone();
        let whom = st.soc.p(other).name();
        let o = call(&mut st, who, "settle_android", json!({ "person": name, "do": "sell it", "to": whom, "coins": 1.0e6 }));
        assert!(!o.contains("papers are") && st.soc.p(id).droid.as_ref().is_some_and(|d| d.owner == who), "{o}");
        // somebody to whom that is worth something
        st.soc.p_mut(other).coins = 5000.0;
        st.soc.p_mut(other).stand = 0.8;
        let now = st.soc.clock.t;
        let k = st.soc.p_mut(other).tie_mut(id, now);
        (k.like, k.known) = (0.6, 0.6);
        let had = (st.soc.p(who).coins, st.soc.p(other).coins);
        let o = call(&mut st, who, "settle_android", json!({ "person": name, "do": "sell it", "to": whom, "coins": 20 }));
        assert!(o.contains("papers are") && st.soc.p(id).droid.as_ref().is_some_and(|d| d.owner == other), "{o}");
        assert!((st.soc.p(who).coins - had.0 - 20.0).abs() < 0.01 && (had.1 - st.soc.p(other).coins - 20.0).abs() < 0.01);
        assert!(call(&mut st, who, "settle_android", json!({ "person": name, "do": "set it free" })).contains("no papers"));
        let o = call(&mut st, other, "settle_android", json!({ "person": name, "do": "set it free" }));
        assert!(o.contains("nobody's") && st.soc.p(id).droid.as_ref().is_some_and(|d| !d.owned() && d.past.iter().any(|p| p.what == Change::Freed)), "{o}");
    }

    /// Only a head, on the ground, and somebody with a mind to pick it up. They have it in their hands; they put it down again; and it is where they put it.
    #[test]
    fn a_head_is_taken_up() {
        let (mut st, v) = waiting(1);
        let who = v[0];
        let id = beside(&mut st, Class::Fembot, who);
        st.soc.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        st.refit(id);
        st.sit_in(0.05);
        assert!(names(&st, who).contains(&"take_up_head"));
        let o = call(&mut st, who, "take_up_head", json!({ "person": "the head", "do": "pick up" }));
        assert!(st.in_hand(who) == Some(id), "{o}");
        let o = call(&mut st, who, "take_up_head", json!({ "person": "", "do": "put down" }));
        assert!(st.in_hand(who).is_none() && st.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == crate::droid::Berth::Free), "{o}");
    }

    /// One that is running out before one's eyes: whoever stands there may see to it, whether they know anything about wounds or not. It takes something to do it with; and what is done is done by
    /// the door by which everybody does it, so that it has been a kindness.
    #[test]
    fn a_can_of_oil() {
        let (mut st, v) = waiting(1);
        let who = v[0];
        let id = beside(&mut st, Class::Labor, who);
        st.soc.p_mut(who).skills[Skill::Medicine as usize] = 0.0;
        assert!(!names(&st, who).contains(&"treat"));
        let name = st.soc.p(id).given.clone();
        let o = call(&mut st, who, "treat", json!({ "person": name }));
        assert!(o.contains("nothing about"), "{o}");
        st.soc.p_mut(id).body.wires.get_or_insert_with(Default::default).low = 0.6;
        assert!(st.soc.wants_seeing_to(id) && names(&st, who).iter().filter(|n| **n == "treat").count() == 1);
        st.soc.p_mut(who).bag.slots.iter_mut().for_each(|s| *s = None);
        let o = call(&mut st, who, "treat", json!({ "person": name }));
        assert!(o.contains("One would want"), "{o}");
        st.soc.p_mut(who).bag.give(crate::life::item::OIL, 1);
        let o = call(&mut st, who, "treat", json!({ "person": name }));
        assert!(o.contains("fill it up") && !st.soc.wants_seeing_to(id), "{o}");
        assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Healed && m.by == who));
    }

    /// Everything that the tools hold out to be chosen comes to something: none of the words in them falls through.
    #[test]
    fn every_word_of_it_means_something() {
        assert!(NAMES.iter().all(|n| [&TELL, &SWITCH, &HEAD, &PAPERS].iter().any(|t| t.name == *n)));
        let (mut st, v) = waiting(1);
        let who = v[0];
        let id = beside(&mut st, Class::Nandroid, who);
        let name = st.soc.p(id).given.clone();
        for w in TELL.args[1].1.split('|') {
            let o = call(&mut st, who, "tell_android", json!({ "person": name, "what": w, "words": "the cups" }));
            assert!(!o.contains("do not know how") && !o.contains("how to begin"), "{w}: {o}");
        }
    }
}
