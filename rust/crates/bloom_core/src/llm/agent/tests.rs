//! Somebody with a model for a mind, from the first morning to the last, with something at the other end of the line that answers.

use super::super::brain::tests::{said, staged, until};
use super::super::wire::{tests::serve, Call, Dial};
use super::aims::{Kind as Step_, Stand, State, Whence};
use super::cycle::Ask;
use super::past::{Episode, Sort};
use super::*;
use crate::life::board::How;
use crate::life::item::{self, HANDSET};
use crate::life::live::{React, Step};
use crate::life::mind::Goal;
use crate::life::talk::Parley;
use crate::time::{DAY, HOUR};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

type Log = Arc<Mutex<Vec<(String, Value)>>>;

/// What they were asked, by how it is put.
fn sort_of(b: &Value) -> (&'static str, String, String) {
    let m = b["messages"].as_array().cloned().unwrap_or_default();
    let text = |x: Option<&Value>| x.and_then(|x| x["content"].as_str()).unwrap_or("").to_string();
    let sys = text(m.first());
    let user = text(m.iter().rev().find(|x| x["role"] == "user"));
    let k = if user.contains("Take stock of yourself") || user.contains("What do you make of it?") { "wake" } else if user.contains("What do you do? You are") { "decide" } else if user.contains("How do you go about it?") || user.contains("Is it done?") { "plan" } else if user.contains("where you meant to be for this") || user.contains("nothing has happened yet") { "step" } else if user.contains("think of it once more") { "judge" } else if user.contains("What has it come to?") { "review" } else if user.contains("thoughts wander") { "muse" } else if user.contains("What do you dream") { "dream" } else if user.contains("What do you take away") { "lesson" } else if user.contains("All of it, in short:") { "fold" } else if user.contains("Say it in your own way") { "words" } else if sys.contains("Write back as") { "post" } else if sys.contains("You owe nobody a yes") { "voice" } else if sys.contains("call end_talk") { "answer" } else if sys.contains("You are speaking with") { "talk" } else if sys.contains("You write down what two people say") { "chat" } else { "?" };
    (k, user, sys)
}
fn told(b: &Value) -> bool {
    b["messages"].as_array().is_some_and(|m| m.last().is_some_and(|x| x["role"] == "tool"))
}
/// Somebody at the other end who answers each sort of question in their own way; where `f` has nothing to say, something is said that does nothing.
fn mind(f: impl Fn(&str, &Value) -> Option<(u16, Value)> + Send + Sync + 'static) -> (Dial, Log) {
    let (url, log) = serve(move |_, b| {
        let (k, _, _) = sort_of(b);
        f(k, b).unwrap_or_else(|| match k {
            "wake" => said("ME: I bake bread and mind my own business, and I have done both for longer than I care to count.\nNOW: The oven wants cleaning.", vec![]),
            "judge" => said("YES. I have thought about it long enough.", vec![]),
            "fold" => said("You had a long morning with a great deal of talk about bread, and nothing was settled.", vec![]),
            "voice" => said("Is that so.\nBYE", vec![]),
            "answer" => said("Well, good day to you.", vec![("end_talk", json!({}))]),
            "review" => said("ME: I am who I was yesterday, and that will have to do for tomorrow as well.", vec![]),
            _ => said("Hm.", vec![]),
        })
    });
    (Dial { url, ..Default::default() }, log)
}
fn asked(log: &Log, k: &str) -> usize {
    log.lock().expect("log").iter().filter(|x| sort_of(&x.1).0 == k).count()
}
/// It is that hour of the day, and everybody stands where they stood, with nothing to do.
fn at_hour(st: &mut Stage, h: f64) {
    st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + h * HOUR;
    for a in st.live.iter_mut().flatten() {
        a.plan = [Step::Wait(9000.0)].into();
        a.busy_with_you = false;
    }
    let t = st.soc.clock.t;
    let v: Vec<Id> = st.at.keys().copied().collect();
    for i in v {
        let at = st.get(i).map_or([0.0; 3], |a| a.pos.into());
        st.soc.errands[i as usize] = Some(crate::life::mind::Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t, until: t + 9.0 * HOUR, from: at, to: at, why: "a test".into(), task: 0, haste: false });
        let q = st.soc.p_mut(i);
        (q.need, q.plan) = (Default::default(), vec![]);
        q.need.food = 0.9;
    }
}
/// The first of them with a model for a mind, and nothing yet to think about but what the test gives them.
fn awake(n: usize, d: Dial) -> (Stage, Vec<Id>) {
    let (mut st, v) = staged(n);
    at_hour(&mut st, 10.0);
    st.brain.set(false, false, d);
    st.awaken(v[0], true).expect("they are grown, and alive");
    (st, v)
}
fn quiet(st: &mut Stage, id: Id) {
    let a = st.brain.agents.get_mut(id).expect("on");
    a.now.wake = None;
    a.calm();
    a.conf.muses = false;
    for x in &mut a.mind.wants.aims {
        x.state = State::Resting;
    }
}
fn own(st: &mut Stage, id: Id, n: &str, a: Value) -> String {
    let kit: Vec<&'static crate::llm::wire::Tool> = vec![];
    st.does_it(id, &mut Call { id: "x".into(), name: n.into(), args: a }, &kit, &mut None, &Ask::Decide).0
}

/// It is off to begin with, for everybody. It is switched on for one, and is on for that one and for nobody else; they remember where they come from. Off
/// again, they keep it.
#[test]
fn one_at_a_time() {
    let (d, log) = mind(|_, _| None);
    let (mut st, v) = staged(2);
    at_hour(&mut st, 10.0);
    st.brain.set(false, false, d);
    assert!(!st.brain.agents.any() && !st.brain.up() && !st.brain.speaks_for(v[0]) && st.brain.agents.is_empty());
    st.soc.p_mut(v[0]).memory.push(Memory { when: 5.0, act: Deed::Saved, by: v[1], to: v[0], place: 0, feel: 0.9, sure: 1.0, from: 0, note: String::new() });
    let said = st.awaken(v[0], true).expect("on");
    assert!(said.contains("folder"), "{said}");
    assert!(st.brain.agents.on(v[0]) && !st.brain.agents.on(v[1]) && st.brain.speaks_for(v[0]) && !st.brain.speaks_for(v[1]));
    let a = st.brain.agents.get(v[0]).expect("there");
    assert!(a.past.len() > 3 && a.past.all.iter().any(|e| e.text.contains("born")) && a.past.all.iter().any(|e| e.who.contains(&v[1]) && e.weight > 0.6), "{:#?}", a.past.all);
    assert!(a.mind.story.contains(&st.soc.p(v[0]).name()) && a.mind.wants.aims.iter().all(|x| x.from == Whence::Hope));
    // it finds its own words for who it is
    assert!(until(&mut st, |st| st.brain.agents.get(v[0]).is_some_and(|a| a.mind.story.starts_with("I bake bread"))), "{:?}", st.brain.agents.get(v[0]).map(|a| a.mind.story.clone()));
    assert_eq!(asked(&log, "wake"), 1);
    let had = st.brain.agents.get(v[0]).map(|a| a.past.len()).expect("there");
    // ---- off, and something happens, and on again
    st.awaken(v[0], false).expect("off");
    assert!(!st.brain.agents.any() && !st.brain.speaks_for(v[0]));
    st.soc.clock.t += 2.0 * DAY;
    let now = st.soc.clock.t;
    st.soc.p_mut(v[0]).note(now, "The oven cracked from top to bottom.", 0.7, vec![]);
    st.soc.p_mut(v[0]).coins = st.soc.p(v[0]).coins * 2.0 + 500.0;
    let said = st.awaken(v[0], true).expect("on again");
    assert!(said.contains("remembers"));
    let a = st.brain.agents.get(v[0]).expect("there");
    assert!(a.past.len() > had && a.past.all.iter().any(|e| e.text.contains("oven cracked")) && a.mind.story.starts_with("I bake bread"));
    let w = a.now.wake.clone().expect("they are told");
    assert!(w.contains("2 days") && w.contains("oven cracked") && w.contains("coins more"), "{w}");
    // ---- and there are those for whom it is not
    let c = st.soc.clock;
    let small = st.soc.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.age(&c) < 5.0).expect("somebody small").id;
    assert!(st.awaken(small, true).is_err() && st.awaken(PLAYER, true).is_err() && st.awaken(9_999_999, true).is_err());
    st.soc.p_mut(v[1]).died = Some(1.0);
    assert!(st.awaken(v[1], true).unwrap_err().contains("dead"));
}

/// Something happens; they are asked what they do; they lay a plan; they go up to whoever it is about, say it, are answered, and say how it came out. What the other has
/// agreed to, the other means to do.
#[test]
fn from_a_wish_to_a_promise() {
    let (d, log) = mind(|k, b| {
        let (_, user, _) = sort_of(b);
        Some(match k {
            "decide" if user.contains("roof") && !told(b) => said("It cannot go on dripping like this.", vec![("make_plan", json!({ "want": "a roof that keeps the rain out", "why": "it drips on the bed", "steps": ["Ask %B% whether they would mend it", "Eat at home at 19"], "matters": 7 }))]),
            "step" if user.contains("whether they would mend it") && !told(b) => said("There they are.", vec![("say", json!({ "person": "%B%", "text": "Would you look at my roof? It drips on the bed." }))]),
            "step" => said("", vec![("step_done", json!({ "done": true, "came": "They said they would come tomorrow." }))]),
            "voice" => said("Tomorrow, then. Not before nine.\nAFTER: warmer\nWILL: come to %A% tomorrow at 9 and look at the roof", vec![]),
            "answer" => said("Thank you. I will have the ladder out.", vec![("end_talk", json!({}))]),
            _ => return None,
        })
    });
    // (the names are only known when there is a world)
    let (mut st, v) = staged(2);
    let (a, b) = (v[0], v[1]);
    // (there may be two of a name in a town: whoever is meant is called by both of theirs)
    let names = [("%A%", st.soc.p(a).name()), ("%B%", st.soc.p(b).name())];
    let inner = d.url.clone();
    let (url, _) = serve(move |_, x| {
        // (put the names in on the way)
        let r = ureq::post(&format!("{inner}/chat/completions")).send_json(x.clone()).expect("answered").into_string().expect("text");
        let r = names.iter().fold(r, |r, (k, n)| r.replace(k, n));
        (200, serde_json::from_str(&r).expect("an answer"))
    });
    at_hour(&mut st, 10.0);
    let now = st.soc.clock.t;
    st.soc.p_mut(a).tie_mut(b, now).known = 0.7;
    st.brain.set(false, false, Dial { url, ..Default::default() });
    st.awaken(a, true).expect("on");
    quiet(&mut st, a);
    let trust = st.soc.p(a).tie(b).map_or(0.0, |t| t.like);
    st.set_thinking(a, "The roof drips on your bed.");
    assert!(until(&mut st, |st| st.brain.agents.get(a).is_some_and(|x| x.mind.tally.plans == 1)), "no plan: {:?}", st.brain.log);
    let x = st.brain.agents.get(a).expect("on").mind.wants.open()[0].clone();
    assert!((x.weight - 0.7).abs() < 0.01 && x.steps.len() == 2 && x.steps[0].who == b && x.steps[0].kind == Step_::Mind && x.steps[1].kind == Step_::Body && x.steps[1].hour == 19.0, "{x:#?}");
    // they stand beside one another: it is done where they are
    assert!(until(&mut st, |st| st.brain.agents.get(a).is_some_and(|x| x.mind.wants.promises.iter().any(|p| p.by == b))), "nobody promised: {:?}\n{:#?}", st.brain.log, st.brain.agents.get(a).map(|x| x.mind.lately.clone()));
    let me = st.brain.agents.get(a).expect("on");
    assert!(me.talk.iter().any(|l| l.by == a && l.text.contains("drips on the bed")) && me.talk.iter().any(|l| l.by == b && l.text.starts_with("Tomorrow, then")), "{:#?}", me.talk);
    let p = &st.soc.p(b).plan;
    assert!(p.iter().any(|p| p.who == a && p.hour == 9.0 && p.from > st.soc.clock.t && p.why.contains("roof")), "{p:?}");
    assert!(until(&mut st, |st| st.brain.agents.get(a).is_some_and(|x| x.mind.wants.aims.iter().any(|x| x.steps.first().is_some_and(|s| s.stand == Stand::Done)))), "{:#?}", st.brain.agents.get(a).map(|x| (x.mind.wants.clone(), x.now.talk.clone())));
    assert!(until(&mut st, |st| st.brain.agents.get(a).is_some_and(|x| x.now.talk.is_none())), "they have said goodbye");
    let me = st.brain.agents.get(a).expect("on");
    assert!(me.past.all.iter().any(|e| e.sort == Sort::Said && e.who == vec![b] && e.text.contains("Tomorrow, then")), "{:#?}", me.past.all);
    assert!(st.soc.p(a).tie(b).is_some_and(|t| t.like > trust), "it has warmed");
    assert!(st.soc.p(b).journal.iter().any(|n| n.text.contains("drips on the bed")), "the other remembers it as well");
    assert!(me.thoughts.iter().any(|t| t.what == "decides" && t.did.iter().any(|d| d.0.starts_with("make_plan"))) && me.mind.tally.asked >= 4);
    assert!(asked(&log, "voice") == 1 && asked(&log, "step") >= 1);
    // what was put before them was theirs, and there was a tool for every step of it
    let l = log.lock().expect("log");
    let first = l.iter().find(|x| sort_of(&x.1).0 == "decide").expect("asked");
    let (_, _, sys) = sort_of(&first.1);
    for x in ["What pulls at you", "Stay in character", "How you would tell it yourself"] {
        assert!(sys.contains(x), "nothing about {x}: {sys}");
    }
    let n = first.1["tools"].as_array().map_or(0, Vec::len);
    assert!((6..=17).contains(&n), "{n} tools");
    // (and whoever has no such mind was asked as themselves)
    let (_, _, sys) = sort_of(&l.iter().find(|x| sort_of(&x.1).0 == "voice").expect("asked").1);
    assert!(sys.starts_with("The year is") && sys.contains(&st.soc.p(b).name()) && !sys.contains("What you are after"), "{sys}");
}

/// Blood is thought of twice. Who says no to themselves does nothing of the kind, and remembers it; who says yes does it.
#[test]
fn twice_looked_at() {
    for yes in [false, true] {
        let (d, log) = mind(move |k, b| Some(match k {
            "decide" if !told(b) => said("That is enough.", vec![("attack", json!({ "person": "%", "why": "he has it coming" }))]),
            "judge" => if yes { said("YES. There is nothing left to say.", vec![]) } else { said("**No.** He is not worth the rope.", vec![]) },
            _ => return None,
        }));
        let (mut st, v) = staged(2);
        let n = st.soc.p(v[1]).name();
        let inner = d.url.clone();
        let (url, _) = serve(move |_, x| (200, serde_json::from_str(&ureq::post(&format!("{inner}/chat/completions")).send_json(x.clone()).expect("answered").into_string().expect("text").replace("\\\"%\\\"", &format!("\\\"{n}\\\""))).expect("an answer")));
        at_hour(&mut st, 11.0);
        let now = st.soc.clock.t;
        st.soc.p_mut(v[0]).tie_mut(v[1], now).like = -0.6;
        st.brain.set(false, false, Dial { url, ..Default::default() });
        st.awaken(v[0], true).expect("on");
        quiet(&mut st, v[0]);
        st.set_thinking(v[0], "They have spat at your feet again.");
        assert!(until(&mut st, |st| st.brain.agents.get(v[0]).is_some_and(|a| a.mind.tally.twice == 1)), "{:?}", st.brain.log);
        assert_eq!(asked(&log, "judge"), 1);
        let fights = matches!(st.get(v[0]).expect("there").react, React::Fight { foe, .. } if foe == v[1]);
        assert_eq!(fights, yes);
        let a = st.brain.agents.get(v[0]).expect("on");
        assert_eq!(a.mind.tally.better, !yes as u32);
        assert!(yes || a.past.all.iter().any(|e| e.text.contains("thought better of it") && e.text.contains("worth the rope")), "{:#?}", a.past.all);
        let l = log.lock().expect("log");
        let (_, q, _) = sort_of(&l.iter().find(|x| sort_of(&x.1).0 == "judge").expect("asked").1);
        assert!(q.contains("no taking it back") && q.contains("he has it coming"), "{q}");
    }
}

/// What the body can do by itself needs nobody to think: it goes there, does it, and the next thing comes. What nobody could do is said, and they are asked again.
#[test]
fn the_body_goes_by_itself() {
    let (d, log) = mind(|_, _| None);
    let (mut st, v) = awake(2, d);
    let id = v[0];
    quiet(&mut st, id);
    // out of sight, where there is a diary
    st.dismiss(id);
    // (and at home, and not where the stage has been put up for a test: it is a day's walk from there)
    let home = st.soc.p(id).home.map(|h| (h.town, h.lot)).expect("they live somewhere");
    let at = st.soc.entry(home);
    st.soc.p_mut(id).at = at;
    if let Some(e) = &mut st.soc.errands[id as usize] { (e.from, e.to, e.lot) = (at, at, Some(home)); }
    let steps: Vec<String> = ["Eat at home", "Read at home"].map(str::to_string).to_vec();
    let out = st.lays_out(id, "a quiet hour", "", 0.6, Whence::Own, &steps, None);
    assert!(out.contains("1. Eat at home") && out.contains("2. Read at home"), "{out}");
    let n = asked(&log, "step");
    let from = st.soc.clock.t;
    let mut left = 4000;
    while st.brain.agents.get(id).is_some_and(|a| a.mind.wants.aims.iter().any(|x| x.what == "a quiet hour" && x.open())) && left > 0 {
        left -= 1;
        let t = st.soc.clock.t + 2.0;
        st.soc.advance(t);
        st.go_about_it();
        st.take_note(0.5);
    }
    let a = st.brain.agents.get(id).expect("on");
    let x = a.mind.wants.aims.iter().find(|x| x.what == "a quiet hour").expect("it is kept");
    println!("{:.1} hours, {} looks: {:#?}\n{:?}", (st.soc.clock.t - from) / HOUR, 4000 - left, x, st.soc.errands[id as usize]);
    assert!(x.state == State::Done && x.steps.iter().all(|s| s.stand == Stand::Done), "{x:#?}");
    assert_eq!(asked(&log, "step"), n, "nobody had to be asked");
    assert!(a.past.all.iter().any(|e| e.sort == Sort::Aim && e.text.contains("a quiet hour")) && st.soc.p(id).journal.iter().any(|n| n.text.contains("I have done what I set out to do")));
    // ---- somebody who is not to be had (and of whose name there is nobody else)
    st.soc.p_mut(v[1]).given = "Zebedee".into();
    st.soc.p_mut(v[1]).died = Some(1.0);
    let now = st.soc.clock.t;
    st.soc.p_mut(id).tie_mut(v[1], now).known = 0.8;
    let n = st.soc.p(v[1]).name();
    st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + DAY + 9.0 * HOUR;
    st.lays_out(id, "the money back", "", 0.6, Whence::Own, &[format!("Ask {n} for the money")], None);
    st.brain.agents.get_mut(id).expect("on").calm();
    st.go_about_it();
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.now.stir > 0.5 && a.now.why.contains("dead"), "{} {:?}", a.now.why, a.mind.wants.open());
}

/// A notice, and what comes of it. A thing for sale, on the net as well, and an android with its papers: whoever comes for it has it, and they are told.
#[test]
fn hired_and_sold() {
    use crate::droid::Class;
    use crate::life::made::Draft;
    let (d, _) = mind(|_, _| None);
    let (mut st, v) = awake(3, d);
    let (id, other) = (v[0], v[1]);
    quiet(&mut st, id);
    st.soc.p_mut(id).coins = 200.0;
    st.soc.p_mut(id).bag.give(HANDSET, 1);
    // ---- on the net: read by whoever has a handset, wherever they are
    let out = own(&mut st, id, "hire", json!({ "task": "fetch", "what": "loaf of bread", "count": 2, "coins": 9, "how": "net", "text": "Two loaves, and I pay well over the counter." }));
    assert!(out.contains("goes up"), "{out}");
    let n = st.soc.notices.iter().rev().find(|n| n.by == id).expect("it is up").clone();
    assert!(n.how == How::Net && n.soon && st.brain.agents.get(id).is_some_and(|a| a.mind.wants.threads.len() == 1));
    assert!(st.soc.notices_for(other, Some(0)).iter().any(|x| x.id == n.id) == st.soc.on_the_net(other));
    // somebody takes it on, and does it
    st.soc.take_on(other, n.id).expect("free");
    st.take_note(0.5);
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.mind.wants.threads[0].taker == other && a.mind.lately.iter().any(|b| b.text.contains("has taken on")), "{:#?}", a.mind.lately);
    let bread = item::by_name("loaf of bread").expect("bread");
    st.soc.p_mut(other).bag.give(bread, 2);
    let had = st.soc.p(id).bag.count(bread);
    st.soc.hand_in(n.id).expect("done");
    st.take_note(0.5);
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.mind.wants.threads.is_empty() && a.mind.lately.iter().any(|b| b.text.contains("has done what you had asked for")) && st.soc.p(id).bag.count(bread) >= had, "{:#?}", a.mind.lately);
    // ---- one of those who were made
    let q = st.soc.p(id);
    let (town, culture, at) = (q.town, q.culture, q.at);
    let juno = st.soc.make_android(&Draft::new(Class::Nandroid, Role::None, town, culture), at);
    let given = st.soc.p(juno).given.clone();
    assert!(!own(&mut st, id, "put_up_for_sale", json!({ "what": given, "coins": 60, "how": "board", "text": "" })).contains("#"), "not without papers");
    st.soc.give_android(juno, id);
    let kit: Vec<&str> = st.hand_them(id, false, &Ask::Decide, 60_000).iter().map(|t| t.name).collect();
    assert!(kit.contains(&"put_up_for_sale") || kit.contains(&"more_tools"), "{kit:?}");
    st.brain.agents.get_mut(id).expect("on").now.tried.clear();
    // (it is something to look at twice: a loaf of bread is not)
    let ask = |st: &Stage, what: &str| st.weighty(id, &Call { id: "x".into(), name: "put_up_for_sale".into(), args: json!({ "what": what, "coins": 60 }) });
    assert!(ask(&st, &given).is_some_and(|w| w.iter().any(|x| x.contains("The papers go with it"))) && ask(&st, "loaf of bread").is_none());
    let out = own(&mut st, id, "put_up_for_sale", json!({ "what": given, "price": "60 coins", "how": "board", "text": "One careful owner." }));
    assert!(out.contains("papers with it") && out.contains("#"), "{out}");
    let n = st.soc.notices.iter().rev().find(|n| n.by == id).expect("up").id;
    (st.soc.p_mut(other).coins, st.soc.p_mut(other).stand) = (3000.0, 0.8);
    let now = st.soc.clock.t;
    st.soc.p_mut(other).tie_mut(juno, now).like = 0.6;
    st.soc.take_on(other, n).expect("free");
    let purse = st.soc.p(id).coins;
    st.soc.close_sale(n).expect("sold");
    st.take_note(3.0);
    assert!(st.soc.p(juno).droid.as_ref().is_some_and(|d| d.owner == other) && (st.soc.p(id).coins - purse - 60.0).abs() < 0.01);
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.mind.lately.iter().any(|b| b.text.contains(&given) && b.text.contains("60 coins changed hands")), "{:#?}", a.mind.lately);
}

/// A letter takes as long as letters take. Whoever has it sits down and answers, as themselves, and does what they have agreed to in it; and the answer is read, word for word, by whoever
/// has been waiting for it.
#[test]
fn a_letter_and_an_answer() {
    let (d, log) = mind(|k, _| (k == "post").then(|| said("I will come by tomorrow at 9 and look at it.\nKeep the bed dry until then, and have the ladder out.\nAFTER: warmer\nWILL: come by tomorrow at 9 and look at the roof", vec![])));
    let (mut st, v) = awake(2, d);
    let (a, b) = (v[0], v[1]);
    quiet(&mut st, a);
    let now = st.soc.clock.t;
    st.soc.p_mut(a).tie_mut(b, now).known = 0.7;
    let like = st.soc.p(b).tie(a).map_or(0.0, |t| t.like);
    let n = st.soc.p(b).name();
    let out = own(&mut st, a, "write", json!({ "kind": "letter", "to": n, "title": "The roof", "text": "The roof drips on my bed, and has done so since the autumn. Would you come and look at it? I would pay you." }));
    assert!(out.contains("in the post"), "{out}");
    let waits = |st: &Stage| st.brain.agents.get(a).is_some_and(|x| x.mind.wants.threads.iter().any(|t| t.out == aims::Out::Letter(b)));
    assert!(waits(&st));
    let later = |st: &mut Stage| {
        st.soc.clock.t += 5.2 * HOUR;
        let t = st.soc.clock.t + 2.0;
        st.soc.advance(t);
    };
    later(&mut st);
    assert!(until(&mut st, |st| st.soc.leaves.iter().any(|l| l.to == a && l.page.by == b && l.page.text.contains("have the ladder out"))), "nobody has written back: {:?}", st.brain.log);
    assert!(asked(&log, "post") == 1 && waits(&st), "it is on its way");
    assert!(st.soc.p(b).plan.iter().any(|p| p.hour == 9.0 && p.why.contains("roof")) && st.soc.p(b).tie(a).is_some_and(|t| t.like > like), "{:?}", st.soc.p(b).plan);
    {
        let l = log.lock().expect("log");
        let (_, user, sys) = sort_of(&l.iter().find(|x| sort_of(&x.1).0 == "post").expect("asked").1);
        assert!(user.contains("drips on my bed") && sys.contains(&st.soc.p(b).name()) && !sys.contains("What you are after"), "{sys}\n{user}");
    }
    later(&mut st);
    assert!(until(&mut st, |st| st.brain.agents.get(a).is_some_and(|x| x.mind.lately.iter().any(|l| l.text.starts_with("A letter has come for you") && l.text.contains("Keep the bed dry")))), "{:#?}", st.brain.agents.get(a).map(|x| x.mind.lately.clone()));
    let x = st.brain.agents.get(a).expect("on");
    assert!(!waits(&st) && x.talk.iter().any(|l| l.by == b && l.via == Via::Paper) && x.past.all.iter().any(|e| e.who == vec![b] && e.text.contains("ladder out")));
    assert!(!x.mind.lately.iter().any(|l| l.text.starts_with("A letter came from")), "they are not told of it twice");
}

/// Whoever is asked how to go about something, and has nothing to say to it, is not asked for ever: it waits for another day. What is all behind them is over. And whoever has thought
/// it out anew every way there is lets it rest.
#[test]
fn nobody_is_asked_for_ever() {
    let (d, log) = mind(|_, _| None);
    let (mut st, v) = awake(1, d);
    let id = v[0];
    quiet(&mut st, id);
    let now = st.soc.clock.t;
    let want = |st: &mut Stage, what: &str, steps: Vec<aims::Step>| {
        let a = st.brain.agents.get_mut(id).expect("on");
        let k = a.mind.wants.want(what, "", 0.6, Whence::Own, now);
        a.mind.wants.aim_mut(k).expect("wanted").steps = steps;
        k
    };
    let until_asked = |st: &mut Stage, n: usize| {
        st.brain.agents.get_mut(id).expect("on").now.rest = 0.0;
        assert!(until(st, |st| asked(&log, "plan") == n && st.brain.agents.get(id).is_some_and(|a| a.now.asked.is_none())), "{n}: {} {:?}", asked(&log, "plan"), st.brain.log);
        st.soc.clock.t += 1.7 * HOUR;
    };
    let state = |st: &Stage, k: u32| st.brain.agents.get(id).and_then(|a| a.mind.wants.aim(k)).map(|a| a.state);
    let k = want(&mut st, "a quieter street", vec![]);
    for n in 1..=3 {
        assert_eq!(state(&st, k), Some(State::Open));
        until_asked(&mut st, n);
    }
    assert_eq!(state(&st, k), Some(State::Resting));
    let k = want(&mut st, "the money back", vec![aims::Step { stand: Stand::Failed, came: "He laughed.".into(), ..aims::Step::plain("Ask Harl for it") }]);
    for n in 4..=5 {
        assert_eq!(state(&st, k), Some(State::Open));
        until_asked(&mut st, n);
    }
    assert_eq!(state(&st, k), Some(State::Dropped));
    let k = want(&mut st, "a goose", vec![]);
    let mut out = String::new();
    for i in 0..8 {
        if state(&st, k) == Some(State::Open) { out = st.lays_out(id, "a goose", "", 0.6, Whence::Own, &[format!("Look for one in street number {i}")], Some(k)); }
    }
    assert!(out.contains("let it rest") && state(&st, k) == Some(State::Resting), "{out}");
}

/// The stream is as long as it may be, and no longer: what falls out of it at the far end has been gathered up before it goes. With nobody to ask, the weightiest of it is kept.
#[test]
fn what_is_forgotten_is_gathered_up_first() {
    let (d, log) = mind(|_, _| None);
    let (mut st, v) = awake(1, d);
    let id = v[0];
    quiet(&mut st, id);
    let fill = |st: &mut Stage| {
        let now = st.soc.clock.t;
        let a = st.brain.agents.get_mut(id).expect("on");
        for i in 0..70 {
            a.beat(now + i as f64, Kind::Heard, format!("Toma said to you: \"{i} is a number, and {} is another, and between the two there is all the trouble in the world, and more of it every year.\"", i * 31), 0, if i == 5 { 0.9 } else { 0.1 });
        }
    };
    fill(&mut st);
    let size = |st: &Stage| st.brain.agents.get(id).map_or(0, |a| a.mind.lately.iter().map(|b| b.text.len() + 12).sum::<usize>());
    assert!(size(&st) > sheet::STREAM);
    assert!(until(&mut st, |st| st.brain.agents.get(id).is_some_and(|a| a.mind.gist.contains("nothing was settled"))), "{:?}", st.brain.log);
    assert!(size(&st) <= sheet::STREAM && asked(&log, "fold") >= 1);
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.mind.lately.back().is_some_and(|b| b.text.contains("69 is a number")), "the end of it is as it was");
    // ---- nobody answers
    fill(&mut st);
    let k = Stage::overflowing(st.brain.agents.get(id).expect("on")).expect("too much").0;
    st.fold(id, k, None);
    let g = st.brain.agents.get(id).expect("on").mind.gist.clone();
    assert!(g.contains("5 is a number") && g.len() <= sheet::GIST, "{g}");
}

/// Whatever there is room for, they know who they are, what they want and what has just been said; and the more room there is, the more they know.
#[test]
fn as_much_of_it_as_there_is_room_for() {
    let (d, _) = mind(|_, _| None);
    let (mut st, v) = awake(2, d);
    let id = v[0];
    let now = st.soc.clock.t;
    {
        let a = st.brain.agents.get_mut(id).expect("on");
        a.conf.persona = "You have not been able to smell anything since the fire.".into();
        for i in 0..90 {
            a.past.keep(Episode::new(now - i as f64 * 700.0, Sort::Lived, format!("Something went wrong with the oven for the {i}th time, and the flour merchant had to do with it"), 0.3, vec![v[1]]));
        }
        for i in 0..40 {
            a.beat(now + i as f64 * 2.0, Kind::Saw, format!("Number {i} went by with a goose under one arm and a clock under the other."), 0, 0.1);
        }
        a.mind.wants.want("an oven that does not crack", "the old one does", 0.8, Whence::Own, now);
        a.mind.wants.promise(id, v[1], "to bring the ladder back", 0.0, now);
        a.view(v[1], now, "talks too much, and means well");
        a.mind.gist = "The morning went on flour.".into();
    }
    let mut had = 0;
    for context in [2048u32, 4096, 8192, 16384, 131_072] {
        let d = Dial { context, ..Default::default() };
        let room = context.saturating_sub(d.most) as usize * 7 / 6;
        let kit = st.hand_them(id, false, &Ask::Decide, room);
        let size: usize = kit.iter().map(|t| t.size()).sum();
        let s = st.sheet(id, &Ask::Decide, &[], "the oven", &d, size, 900);
        println!("{context}: {} letters, {} tools of {size}", s.len(), kit.len());
        assert!(s.len() + size + 900 <= (context as usize - 400) * 7 / 2, "{} + {size} is too much for {context}", s.len());
        for x in ["Stay in character", "since the fire", "Number 39 went by"] {
            assert!(s.contains(x), "{context}: nothing about {x}: {s}");
        }
        assert!(s.contains(&st.soc.p(id).name()) && kit.len() >= 4 && s.len() + 200 >= had);
        if context >= 8192 {
            for x in ["an oven that does not crack", "ladder", "The morning went on flour", "What comes back to you", "What pulls at you", "talks too much"] {
                assert!(s.contains(x), "{context}: nothing about {x}: {s}");
            }
        }
        had = s.len();
    }
    assert!(had < 45_000, "nobody reads a book before every thought");
}

/// Nobody answers. They live as they always did, the body goes on with what was planned, and when somebody answers again they go on from there.
#[test]
fn with_nobody_there_they_are_who_they_were() {
    let far = Dial { url: "http://127.0.0.1:9/v1".into(), ..Default::default() };
    let (mut st, v) = awake(2, far);
    let id = v[0];
    st.set_thinking(id, "Something wants thinking about.");
    assert!(until(&mut st, |st| st.brain.trouble.is_some()), "it is said that nobody answers");
    assert!(!st.brain.awake() && st.brain.agents.on(id) && st.brain.agents.get(id).is_some_and(|a| a.now.asked.is_none()));
    let from = st.soc.clock.t;
    for _ in 0..200 {
        st.tick(0.05);
    }
    assert!(st.soc.clock.t > from && st.soc.p(id).alive());
    // somebody speaks to them, and they have something to say to that all the same
    let mut t = Parley { with: id, fallback: Some("Mornin'.".into()), ..Default::default() };
    assert!(!st.ask_mind(&mut t, Some("Mornin'.")));
    // ---- and there is somebody again
    let (d, _) = mind(|k, _| (k == "wake").then(|| said("ME: I am the one who waited all that time, and now I have something to say about it.", vec![])));
    st.brain.set(false, false, d);
    assert!(until(&mut st, |st| st.brain.agents.get(id).is_some_and(|a| a.mind.story.contains("waited all that time"))), "{:?}", st.brain.log);
}

/// The world is put away and opened again: they are who they were. The lights go out after they were written and before the world was: they know nothing of an hour that never came.
#[test]
fn a_folder_of_their_own() {
    let dir = std::env::temp_dir().join(format!("bloom_agents_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (d, _) = mind(|_, _| None);
    let (mut st, v) = staged(2);
    at_hour(&mut st, 9.0);
    st.brain.set(false, false, d.clone());
    assert_eq!(st.minds_at(&dir, "Greyhaven"), 0);
    let id = v[0];
    st.awaken(id, true).expect("on");
    let name = keep::folder_name("Greyhaven", id, &st.soc.p(id).name());
    let at = dir.join(&name);
    let from = std::time::Instant::now();
    while !at.join("mind.json").exists() && from.elapsed().as_secs() < 5 {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(["config.json", "memories.json", "mind.json"].iter().all(|f| at.join(f).exists()) && dir.join("about.txt").exists(), "{name}");
    quiet(&mut st, id);
    let now = st.soc.clock.t;
    st.words_pass(v[1], id, "Have you seen my hat?", 0.5, None, Via::Aloud);
    st.words_pass(id, v[1], "Not on my head.", 0.5, None, Via::Aloud);
    {
        let a = st.brain.agents.get_mut(id).expect("on");
        a.past.keep(Episode::new(now, Sort::Lived, "The hat was in the oven all along", 0.6, vec![v[1]]));
        a.mind.wants.want("find out who puts hats in ovens", "", 0.5, Whence::Own, now);
        a.think(Thought { t: now, what: "decides".into(), text: "Hats do not walk.".into(), ..Default::default() });
    }
    for _ in 0..2 {
        // (twice over is not twice in there)
        for f in st.folders() {
            f.write().expect("written");
        }
    }
    let lines = |n: &str| std::fs::read_to_string(at.join(n)).map_or(0, |t| t.lines().count());
    assert_eq!((lines("dialogue.jsonl"), lines("thoughts.jsonl")), (2, 1));
    // ---- a later hour, that is written, and then the lights go out
    st.soc.clock.t += 5.0 * HOUR;
    let late = st.soc.clock.t;
    st.words_pass(v[1], id, "It never happened.", 0.5, None, Via::Aloud);
    st.brain.agents.get_mut(id).expect("on").past.keep(Episode::new(late, Sort::Lived, "Something that never happened", 0.6, vec![]));
    st.brain.agents.get_mut(id).expect("on").mind.wants.want("something that was never wanted", "", 0.5, Whence::Own, late);
    for f in st.folders() {
        f.write().expect("written");
    }
    assert_eq!(lines("dialogue.jsonl"), 3);
    // ---- the world as it had been put away
    let (mut old, w) = staged(2);
    assert_eq!(w, v);
    old.soc.clock.t = now;
    old.brain.set(false, false, d.clone());
    assert_eq!(old.minds_at(&dir, "Some other world"), 0, "nobody of another world");
    assert_eq!(old.minds_at(&dir, "Greyhaven"), 1);
    let a = old.brain.agents.get(id).expect("they are remembered");
    assert!(a.conf.on && old.brain.agents.on(id) && old.brain.awake());
    assert!(a.past.all.iter().any(|e| e.text.contains("in the oven all along")) && !a.past.all.iter().any(|e| e.text.contains("never happened")));
    assert!(a.mind.wants.aims.iter().any(|x| x.what.contains("hats in ovens")) && !a.mind.wants.aims.iter().any(|x| x.what.contains("never wanted")));
    assert!(a.talk.len() == 2 && a.talk[1].text == "Not on my head." && a.talk[1].name == st.soc.p(id).name() && a.thoughts.len() == 1);
    assert_eq!(lines("dialogue.jsonl"), 2, "and the file knows nothing of it either");
    assert!(at.join("dialogue.later.jsonl").exists(), "it has been put aside, and not thrown away");
    // ---- and it goes on from there
    old.words_pass(id, 0, "Now then.", 0.5, None, Via::Aloud);
    for f in old.folders() {
        f.write().expect("written");
    }
    assert_eq!(lines("dialogue.jsonl"), 3);
    // somebody was cut off in the middle of a line, and something else cannot be read at all
    use std::io::Write;
    std::fs::OpenOptions::new().append(true).open(at.join("dialogue.jsonl")).and_then(|mut f| f.write_all(b"{\"n\": 9, \"t\": 1")).expect("half a line");
    std::fs::write(at.join("mind.json"), "{ this is not").expect("spoilt");
    let (mut third, _) = staged(2);
    third.soc.clock.t = now + 1.0;
    assert_eq!(third.minds_at(&dir, "Greyhaven"), 1);
    let a = third.brain.agents.get(id).expect("there all the same");
    assert!(a.talk.len() == 3 && a.past.len() > 3 && at.join("mind.broken.json").exists());
    // ---- the world is thrown away
    assert_eq!(keep::forget_world(&dir, "Greyhaven"), 1);
    assert!(!at.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// They die. It is written down, nobody asks them anything any more, and it is not there among the living the next time either.
#[test]
fn and_then_it_is_over() {
    let (d, log) = mind(|_, _| None);
    let (mut st, v) = awake(2, d);
    let id = v[0];
    quiet(&mut st, id);
    st.set_thinking(id, "It is cold.");
    st.soc.p_mut(id).died = Some(st.soc.clock.t);
    st.soc.p_mut(id).cause = "a fever".into();
    for _ in 0..12 {
        st.ponder(0.3);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let a = st.brain.agents.get(id).expect("they are kept");
    assert!(a.mind.ended.as_ref().is_some_and(|e| e.1.contains("fever")) && !st.brain.agents.on(id) && a.conf.on);
    assert!(a.talk.last().is_some_and(|l| l.text.contains("died of a fever")) && a.now.asked.is_none());
    let n = log.lock().expect("log").len();
    st.ponder(3.0);
    assert_eq!(log.lock().expect("log").len(), n);
}

/// What they have resolved lies on the scale with everything else; and what they have learnt, dreamt and thought in idle hours is theirs.
#[test]
fn resolved_and_wandered() {
    let (d, _) = mind(|k, _| Some(match k {
        "muse" => said("If I sold the cart I would have nothing to carry and nowhere to be. *sighs*\nWANT: to see the sea once, because nobody here has", vec![]),
        "review" => said("ME: I am a baker who has begun to look at maps, and I do not know yet what that makes of me.\nLEARNT: Never ask a miller for the time.\nTOMORROW: Eat at home at 8; go to work", vec![]),
        _ => return None,
    }));
    let (mut st, v) = awake(1, d);
    let id = v[0];
    quiet(&mut st, id);
    let was = st.soc.leanings(id).iter().find(|g| g.0 == Goal::Drinkup).map_or(0.0, |g| g.1);
    let out = own(&mut st, id, "resolve", json!({ "what": "go out", "how": "not at all", "days": 5, "why": "it costs too much" }));
    assert!(out.contains("not to go out"), "{out}");
    let is = st.soc.leanings(id).iter().find(|g| g.0 == Goal::Drinkup).map_or(0.0, |g| g.1);
    assert!(is < was - 0.3, "{was} {is}");
    // ---- nothing presses
    st.brain.agents.get_mut(id).expect("on").conf.muses = true;
    st.brain.agents.get_mut(id).expect("on").now.idle = 500.0;
    assert!(until(&mut st, |st| st.brain.agents.get(id).is_some_and(|a| a.mind.wants.aims.iter().any(|x| x.what.contains("see the sea")))), "{:?}", st.brain.log);
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.thoughts.iter().any(|t| t.what == "wanders" && t.text.contains("nothing to carry") && !t.text.contains("WANT")), "{:#?}", a.thoughts);
    // ---- and the day is over
    st.brain.agents.get_mut(id).expect("on").mind.day -= 1;
    let now = (st.soc.clock.t / DAY).floor() * DAY + 23.0 * HOUR;
    st.soc.clock.t = now;
    if let Some(e) = &mut st.soc.errands[id as usize] {
        (e.goal, e.arrive, e.until) = (Goal::Sleep, now - 10.0, now + 8.0 * HOUR);
    }
    st.get_mut(id).expect("there").arrived = true;
    quiet(&mut st, id);
    assert!(until(&mut st, |st| st.brain.agents.get(id).is_some_and(|a| a.mind.story.contains("look at maps"))), "{:?}", st.brain.log);
    let a = st.brain.agents.get(id).expect("on");
    assert!(a.past.all.iter().any(|e| e.sort == Sort::Learnt && e.text.contains("miller")));
    let x = a.mind.wants.aims.iter().find(|x| x.from == Whence::Day && x.open()).expect("tomorrow");
    assert!(x.steps.len() == 2 && x.steps[0].hour == 8.0 && x.steps[0].from > now && !x.steps[0].due(now), "{x:#?}");
}
