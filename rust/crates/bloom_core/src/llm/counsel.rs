//! What is to be done? Somebody is asked, before it is.
//!
//! A council, an explorer by the fire, somebody who has been made a fool of: each puts their question (`life/advice.rs`) with
//! everything that bears on it and every way there is out of it, and goes on with the evening. It is sent from here with whoever
//! has to decide in front of it, and what comes back is read as leanings, one to a way, in whatever shape it was given
//! (`leanings`): how much they may weigh is not decided here. Nothing at all is an answer too, and then it goes as it would have gone.

use super::brain::*;
use super::prompt;
use super::wire::{object, Reply, Tool, Turn, Who};
use crate::life::advice::{Advice, Matter, Question, Way};
use crate::life::person::PLAYER;
use crate::life::stage::Stage;
use serde_json::Value;
use std::time::Instant;

pub static WEIGH: Tool = Tool {
    name: "weigh",
    about: "Say how you lean, once, for as many of the ways as you care about.",
    args: &[
        ("weights", "list", "one entry to a way, as 'number: lean', where the lean runs from -1 (on no account) over 0 (as you like) to 1 (by all means)"),
        ("why", "text", "one or two sentences in your own voice: what decides it for you"),
    ],
};
pub static NAME: Tool = Tool { name: "name_it", about: "Give the new place its name.", args: &[("name", "text", "the name itself: one or two words, as places of your people are called"), ("why", "text", "one short sentence: why that, as one would tell a child")] };

/// A number out of whatever it was put in.
fn number(v: &Value) -> Option<f32> {
    match v {
        Value::Number(n) => n.as_f64().map(|x| x as f32),
        Value::String(s) => s.trim().trim_start_matches('+').trim_end_matches(['.', ',', '%', ';']).parse().ok(),
        _ => None,
    }
    .filter(|x: &f32| x.is_finite())
}
/// `3: 0.5`, `3. (a bakery) = +0.5`, `Way 3 - 0.5`: which way, and how it leans.
fn pair(s: &str) -> Option<(usize, f32)> {
    let s = s.trim().trim_start_matches(['-', '*', '(', ' ']).trim_start_matches(|c: char| c.is_alphabetic() || c == ' ' || c == '#');
    let k: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    let rest = &s[k.len()..];
    // the last number on the line is the lean: there may be words between
    let mut end = rest.len();
    let b = rest.as_bytes();
    while end > 0 && !b[end - 1].is_ascii_digit() {
        end -= 1;
    }
    let mut from = end;
    while from > 0 && (b[from - 1].is_ascii_digit() || b[from - 1] == b'.') {
        from -= 1;
    }
    if from >= end {
        return None;
    }
    let sign = if from > 0 && (b[from - 1] == b'-' || rest[..from].ends_with('\u{2212}')) { -1.0 } else { 1.0 };
    Some((k.parse().ok()?, sign * rest[from..end].trim_matches('.').parse::<f32>().ok()?))
}

/// Read leanings, whatever shape they come in, for so many ways.
fn leanings(v: &Value, n: usize) -> Vec<(usize, f32)> {
    let mut out: Vec<(usize, f32)> = match v {
        Value::Array(a) => {
            let bare = a.len() == n && a.iter().all(|x| number(x).is_some());
            a.iter().enumerate().filter_map(|(i, x)| match x {
                _ if bare => Some((i + 1, number(x)?)),
                Value::String(s) => pair(s),
                Value::Object(o) => {
                    let f = |names: &[&str]| names.iter().find_map(|k| o.get(*k)).and_then(number);
                    Some((f(&["number", "way", "n", "id", "option"])? as usize, f(&["lean", "weight", "value", "score"])?))
                }
                _ => None,
            }).collect()
        }
        Value::Object(o) => o.iter().filter_map(|(k, x)| Some((k.trim().parse().ok()?, number(x)?))).collect(),
        Value::String(s) => s.split([',', ';', '\n']).filter_map(pair).collect(),
        _ => vec![],
    };
    out.retain(|x| (1..=n).contains(&x.0));
    // whoever answers out of ten, or in hundredths, means the same
    let big = out.iter().map(|x| x.1.abs()).fold(0.0, f32::max);
    let by = if big > 10.0 { 100.0 } else if big > 1.0 { 10.0 } else { 1.0 };
    out.iter_mut().for_each(|x| x.1 = (x.1 / by).clamp(-1.0, 1.0));
    out.sort_by_key(|x| x.0);
    out.dedup_by_key(|x| x.0);
    out
}

/// What they said to it, in terms of the ways that were open to them.
pub fn heard(r: &Reply, ways: &[Way]) -> Advice {
    let mut a = Advice::default();
    let tidy = |t: &str| super::wire::one_line(t.trim().trim_matches(['"', '*']), 260);
    let mut take = |args: &Value| {
        for (i, l) in leanings(&args["weights"], ways.len()) {
            a.lean.push((ways[i - 1].key, l));
        }
        for k in ["why", "reason", "because"] {
            if let Some(t) = args[k].as_str().filter(|_| a.said.is_empty()) {
                a.said = tidy(t);
            }
        }
        if let Some(t) = args["name"].as_str() {
            a.name = t.trim().to_string();
        }
    };
    match r.calls.iter().find(|c| matches!(c.name.as_str(), "weigh" | "name_it")) {
        Some(c) => take(&c.args),
        None => match object(&r.text).filter(|o| o.is_object()) {
            Some(o) => take(&if o["arguments"].is_object() { o["arguments"].clone() } else { o }),
            None => {
                // said, and not called
                let l = leanings(&Value::String(r.text.lines().filter(|l| l.contains(':')).collect::<Vec<_>>().join("\n")), ways.len());
                a.lean = l.into_iter().map(|(i, v)| (ways[i - 1].key, v)).collect();
                a.said = r.text.lines().map(str::trim).filter(|l| pair(l).is_none() && l.split_whitespace().count() > 3).map(tidy).next_back().unwrap_or_default();
            }
        },
    }
    // it is somebody's voice, and not a machine's
    if ["language model", "as an ai"].iter().any(|x| a.said.to_lowercase().contains(x)) {
        a.said.clear();
    }
    a
}

impl Stage {
    /// Put the most pressing question there is to whoever has to answer it.
    pub(super) fn put_question(&mut self) -> bool {
        let Some(q) = self.soc.ear.asked.iter_mut().filter(|q| !q.sent).min_by(|a, b| a.until.total_cmp(&b.until)) else { return false };
        q.sent = true;
        let q = q.clone();
        let turns = self.counsel_turns(&q);
        let kit = vec![if matches!(q.matter, Matter::Name(_)) { &NAME } else { &WEIGH }];
        self.brain.send(Aim::Counsel { on: q.matter }, q.who, turns, kit, 0, Instant::now());
        true
    }
    fn counsel_turns(&self, q: &Question) -> Vec<Turn> {
        let s = &self.soc;
        let who = if q.who > PLAYER && s.p(q.who).alive() {
            let v = prompt::recall(s, q.who, &[], &q.about, 5);
            format!("{}{}\n\n{}", prompt::card(s, q.who), if v.is_empty() { String::new() } else { format!("\n\nWhat you remember:\n- {}", v.join("\n- ")) }, prompt::rules(s, q.who))
        } else {
            "You are the council of a small town in a dark, strange, pastoral world, five tired people round a table. Machines come at night and count people. Speak as one of them.".into()
        };
        let ways = q.ways.iter().enumerate().map(|(i, w)| format!("{}. {}", i + 1, w.text)).collect::<Vec<_>>().join("\n");
        let ask = if q.ways.is_empty() {
            format!("{}.\n\nWhat is known:\n- {}\n\nGive it a name, and say why. Call name_it once.", q.about, q.facts.join("\n- "))
        } else {
            format!("{}. It is for you to say, and others will be heard as well.\n\nWhat is known:\n- {}\n\nThe ways there are:\n{ways}\n\nWeigh them as the person you are, with your own faults. Call weigh once, with a lean for each way you care about, and why.", q.about, q.facts.join("\n- "))
        };
        vec![Turn::new(Who::System, who), Turn::new(Who::User, ask)]
    }
    pub(super) fn take_counsel(&mut self, on: Matter, r: Option<&Reply>) {
        let ways = self.soc.ear.asked.iter().find(|q| q.matter == on).map(|q| q.ways.clone()).unwrap_or_default();
        let a = r.map_or(Advice::default(), |r| heard(r, &ways));
        self.soc.advise(on, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::wire::Call;
    use serde_json::json;

    fn ways() -> Vec<Way> {
        [(70, "a bakery"), (12, "a wall"), (33, "nothing")].iter().map(|(k, t)| Way { key: *k, text: t.to_string(), own: 0.5 }).collect()
    }
    fn call(args: Value) -> Reply {
        Reply { calls: vec![Call { id: "c".into(), name: "weigh".into(), args }], ..Default::default() }
    }

    #[test]
    fn leanings_are_read_however_they_are_put() {
        let want = vec![(70, 0.8), (12, -0.5)];
        for v in [
            json!({ "weights": ["1: 0.8", "2: -0.5"], "why": "Bread first." }),
            json!({ "weights": ["1. a bakery = +0.8", "Way 2 (a wall): -0.5"], "why": "Bread first." }),
            json!({ "weights": [{ "number": 1, "lean": 0.8 }, { "way": "2", "weight": "-0.5" }], "reason": "Bread first." }),
            json!({ "weights": { "1": 0.8, "2": -0.5 }, "why": "Bread first." }),
            json!({ "weights": "1: 0.8, 2: -0.5", "why": "\"Bread first.\"" }),
            json!({ "weights": ["1: 8", "2: -5"], "why": "Bread first." }),
        ] {
            let a = heard(&call(v.clone()), &ways());
            assert_eq!((a.lean.clone(), a.said.as_str()), (want.clone(), "Bread first."), "{v}");
        }
        // in order, and one to each
        assert_eq!(heard(&call(json!({ "weights": [0.1, 0.2, -1] })), &ways()).lean, vec![(70, 0.1), (12, 0.2), (33, -1.0)]);
        // written out instead of called
        let a = heard(&Reply { text: "1: 0.8\n2: -0.5\n\nNobody ever ate a wall in the winter.".into(), ..Default::default() }, &ways());
        assert_eq!((a.lean, a.said.as_str()), (want.clone(), "Nobody ever ate a wall in the winter."));
        let a = heard(&Reply { text: "Sure! {\"weights\": [\"1: 0.8\", \"2: -0.5\"], \"why\": \"Bread first.\"}".into(), ..Default::default() }, &ways());
        assert_eq!((a.lean, a.said.as_str()), (want, "Bread first."));
        // and nonsense weighs nothing
        for v in [json!({ "weights": ["9: 1", "x: y", "", "1"], "why": 3 }), json!({ "weights": null }), json!([1, 2]), json!({ "weights": [[1, 2]] })] {
            let a = heard(&call(v.clone()), &ways());
            assert!(a.lean.is_empty() && a.said.is_empty(), "{v}: {a:?}");
        }
        assert_eq!(heard(&Reply::default(), &ways()), Advice::default());
    }
}
