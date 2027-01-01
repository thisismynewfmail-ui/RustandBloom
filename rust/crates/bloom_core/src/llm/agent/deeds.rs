//! What somebody with a model for a mind can do, over and above what anybody with a model can (`llm::tools`): lay plans and change them, give
//! their word, make resolutions, buy off the shelf, put something up for sale (an android of theirs with its papers as well), read the net, eat
//! what they carry, put on a coat, pick a thing up, wave.
//!
//! There are more than fifty tools between them, and nobody chooses well among fifty. So what they are handed is what is of use where they
//! are and with what they are about ([`Stage::hand_them`]), a dozen or so at a time, and one more that finds them the rest (`more_tools`). And
//! because a call that is nearly right was meant rightly, it is set right before it is looked at ([`mend`]): another word for the tool, another
//! word for what goes into it, a number that was written out. What still makes no sense is answered with what would.
//!
//! Nobody does the same vain thing over and over ([`Tried`]). And what cannot be taken back is looked at twice ([`Stage::weighty`]): blood, a wedding,
//! papers, more money than one can well spare.

use super::aims::{Out, Resolve, Stand, State, Thread, Whence};
use super::cycle::Ask;
use super::heed::{cap, short};
use super::ground;
use crate::anim::clip::Act;
use crate::life::adverts::Ware;
use crate::life::beast;
use crate::life::board::{How, Task};
use crate::life::item::{self, *};
use crate::life::live::{dir_of, Focus, React, Step};
use crate::life::mind::Goal;
use crate::life::person::{Id, *};
use crate::life::stage::Stage;
use crate::life::talk::Parley;
use crate::llm::tools::{self, num, person, text};
use crate::llm::wire::{Call, Tool};
use crate::llm::{prompt, theirs};
use crate::time::{DAY, HOUR};
use glam::Vec3;
use serde_json::{json, Value};

const LEANS: &str = "go out|drink|have fun|eat|work|talk|read|pray|visit|shop|stroll|rest|steal|explore|gather|court|be alone|hide|sleep";
macro_rules! own {
    ($($id:ident $name:literal $about:literal [$(($a:literal, $k:expr, $d:literal)),*];)*) => {
        $(pub static $id: Tool = Tool { name: $name, about: $about, args: &[$(($a, $k, $d)),*] };)*
        pub static OWN: &[&Tool] = &[$(&$id),*];
    };
}
own! {
    PLAN "make_plan" "Set out how to get something you want, when that takes more than one step, or other people, or another day. For what can simply be done now, do it instead." [("want", "text", "what you want, in a few words"), ("why", "text", "why you want it"), ("steps", "list", "two to six steps in order, each one line that says who, where and when, such as 'Ask Toma at the tavern at 19 whether he would mend the roof'"), ("matters", "number", "optional, how much it matters, 1 to 10")];
    CHANGE "change_plan" "Something you are after already: go about it differently from here on, put it off, give it up, or be done with it." [("aim", "text", "its number, or what it is"), ("do", "new steps|put off|give up|done", "what becomes of it"), ("steps", "list", "optional, the steps from here on"), ("why", "text", "why")];
    OVER "step_done" "Say how the step you are at came out, and that it is over." [("done", "yes", "true if it came off, false if it did not"), ("came", "text", "what came of it, in one sentence")];
    PROMISE "promise" "Give somebody your word on something. You will be reminded when the hour is past." [("person", "text", "to whom"), ("what", "text", "what you promise"), ("hours", "number", "optional, within how many hours")];
    RESOLVE "resolve" "Make up your mind to do something less for some days, or not at all, or more. It will hold against what pulls at you, as far as anybody's resolutions do." [("what", LEANS, "what it is about"), ("how", "not at all|less|more", "how much of it"), ("days", "number", "for how many days"), ("why", "text", "why")];
    THINK "think_over" "Take one question by itself and think it through before you do anything about it." [("question", "text", "the question")];
    WAIT "wait" "Stay where you are for a while, and see." [("minutes", "number", "how long, 5 to 240"), ("why", "text", "optional, what for")];
    MORE "more_tools" "There is more you can do than you have in hand just now: say what you have in mind, and you are given what there is for it." [("for", "text", "what you would like to do")];
    BUY "buy" "Buy something in the shop you are in, off the shelf or out of the window, at what it costs." [("item", "text", "what, or which android"), ("count", "number", "optional, how many")];
    SELL "put_up_for_sale" "Let it be known that you are selling something. Whoever wants it comes to you and brings the money; an android of yours goes with its papers." [("what", "text", "a thing you carry, or an android of yours by name"), ("count", "number", "optional, how many"), ("coins", "number", "the price for the lot"), ("how", "board|net", "pinned to the notice board, or on the net if you have a handset"), ("text", "text", "the words of it")];
    NET "read_net" "Read on your handset what people in every town that has a net are offering and asking for." [("about", "text", "optional, what you are looking for")];
    EAT "eat_or_drink" "Eat or drink something you have on you." [("item", "text", "what")];
    WEAR "wear" "Put on a garment you carry, or take off a coat or a hat you have on." [("item", "text", "what"), ("do", "put on|take off", "which")];
    PICK "pick_up" "Pick up something that is lying near you." [("item", "text", "what")];
    LAY "put_down" "Put something you carry down on the ground." [("item", "text", "what"), ("count", "number", "optional, how many")];
    SIGN "gesture" "Say something without words." [("what", "wave|nod|shake head|shrug|point|bow|laugh|cry|hug|clap|sigh|think|cross arms|salute|dance|look around", "what"), ("person", "text", "optional, at whom")];
}
/// Asking for something to be done, for whoever has a handset besides.
pub static ASK_NET: Tool = Tool {
    name: "hire",
    about: "Ask for something to be done that you cannot or would rather not do yourself, for money put by in advance: pinned on the board, asked in person, by telephone, or on the net, where everybody with a handset reads it.",
    args: &[("task", "fetch|deliver|hunt|rescue|scout|work|favour", "fetch an item, deliver a letter, hunt a beast, rescue somebody who has been carried off, scout the country, work at your bench, or anything else"), ("what", "text", "the item, beast, person or job it concerns"), ("count", "number", "optional, how many"), ("coins", "number", "what you will pay"), ("how", "board|person|phone|net", "how you ask"), ("person", "text", "optional, whom you ask, unless everybody is to read it"), ("text", "text", "the words of the notice")],
};

/// Something they have tried, and how it went.
#[derive(Clone, Debug, PartialEq)]
pub struct Tried {
    pub what: u64,
    pub t: f64,
    pub ok: bool,
    pub came: String,
}

// ------------------------------------------------------------------------------------------------ calls that were nearly right

/// What a tool is called by those who guess.
const CALLED: &[(&str, &str)] = &[
    ("plan", "make_plan"), ("create_plan", "make_plan"), ("new_plan", "make_plan"), ("set_goal", "make_plan"), ("update_plan", "change_plan"), ("revise_plan", "change_plan"), ("drop_plan", "change_plan"), ("complete_step", "step_done"), ("finish_step", "step_done"), ("done", "step_done"), ("speak", "say"), ("talk", "say"), ("talk_to", "say"), ("tell", "say"), ("ask", "say"),
    ("reply", "say"), ("answer", "say"), ("whisper", "say"), ("call", "say"), ("phone", "say"), ("message", "say"), ("walk", "go"), ("walk_to", "go"), ("go_to", "go"), ("move", "go"), ("move_to", "go"), ("travel", "go"), ("visit", "go"), ("leave", "go"), ("hand_over", "give"), ("gift", "give"), ("purchase", "buy"), ("shop", "buy"), ("sell", "offer"), ("trade", "offer"), ("advertise", "put_up_for_sale"),
    ("post_ad", "put_up_for_sale"), ("post_notice", "hire"), ("ask_for_help", "hire"), ("employ", "hire"), ("observe", "look"), ("look_around", "look"), ("inspect", "look"), ("examine", "look"), ("search_memory", "recall"), ("note", "remember"), ("memorize", "remember"), ("store_memory", "remember"), ("eat", "eat_or_drink"), ("drink", "eat_or_drink"), ("consume", "eat_or_drink"), ("take", "pick_up"), ("grab", "pick_up"),
    ("drop", "put_down"), ("place", "put_down"), ("run", "flee"), ("escape", "flee"), ("fight", "attack"), ("hit", "attack"), ("report", "call_watch"), ("call_guards", "call_watch"), ("heal", "treat"), ("craft", "make"), ("create", "make"), ("think", "think_over"), ("reflect", "think_over"), ("rest", "wait"), ("stay", "wait"), ("emote", "gesture"), ("wave", "gesture"), ("tools", "more_tools"), ("help", "more_tools"),
];
/// What goes into it is called, by the same.
const MEANT: &[(&str, &[&str])] = &[
    ("person", &["name", "who", "whom", "target", "to", "recipient", "character", "npc", "with", "seller", "buyer"]), ("text", &["message", "words", "content", "speech", "dialogue", "line", "body", "note", "say"]), ("item", &["object", "thing", "what", "product", "goods", "name", "garment"]), ("coins", &["price", "amount", "cost", "pay", "money", "payment", "offer", "value"]), ("count", &["quantity", "number", "n", "amount", "how_many"]),
    ("what", &["action", "activity", "goal", "task", "item", "thing", "object", "do", "gesture"]), ("place", &["location", "where", "destination", "to", "building"]), ("hour", &["time", "when", "at"]), ("why", &["reason", "because", "motivation", "purpose", "explanation"]), ("steps", &["plan", "actions", "step", "tasks", "list"]), ("want", &["goal", "aim", "what", "objective", "title", "name"]), ("aim", &["id", "plan", "goal", "number", "what", "want"]), ("do", &["action", "what", "how", "status"]),
    ("weight", &["importance", "priority", "matters"]), ("matters", &["importance", "priority", "weight"]), ("about", &["query", "topic", "what", "subject", "person", "search"]), ("for", &["query", "purpose", "what", "about"]), ("came", &["result", "outcome", "summary", "text", "what"]), ("done", &["success", "completed", "ok", "finished"]), ("minutes", &["time", "duration", "long"]), ("hours", &["time", "duration", "within", "deadline"]), ("days", &["duration", "time", "long"]),
    ("how", &["method", "way", "medium", "manner"]), ("question", &["text", "topic", "about", "what"]), ("number", &["id", "notice"]), ("strength", &["intensity", "level", "amount"]), ("emotion", &["feeling", "mood"]), ("from", &["who", "whom", "person", "what"]), ("to", &["person", "whom", "who", "recipient"]), ("words", &["text", "message"]),
];
fn plain(n: &str) -> String {
    n.trim().trim_start_matches("functions.").trim_start_matches("tools.").trim_end_matches("()").to_lowercase().replace([' ', '-', '.'], "_")
}

/// The tool that is meant by a name, of those that are in hand; nothing, if none of them is.
pub fn known_as(n: &str, kit: &[&Tool]) -> Option<String> {
    let n = plain(n);
    let has = |x: &str| kit.iter().any(|t| t.name == x);
    if has(&n) { Some(n) } else { CALLED.iter().find(|x| x.0 == n && has(x.1)).map(|x| x.1.to_string()) }
}

/// So often is a way to something thought out anew that has come to nothing, before it is let rest.
const ANEW: u8 = 6;
/// What somebody is told who does the same thing twice in a row: the second time it is not done.
pub(super) const AGAIN: &str = "You have just done that.";

/// Set a call right that was nearly right. `kit` is what they had in hand.
pub fn mend(c: &mut Call, kit: &[&'static Tool]) {
    let known = |n: &str| kit.iter().chain(OWN).chain(tools::ALL).any(|t| t.name == n);
    let n = plain(&c.name);
    if !known(&c.name) {
        if known(&n) {
            c.name = n.clone();
        } else if let Some(x) = CALLED.iter().find(|x| x.0 == n) {
            c.name = x.1.into();
        } else if let Some(t) = kit.iter().find(|t| { let (a, b) = (t.name, n.as_str()); a.len() > 3 && b.len() > 3 && (a.contains(b) || b.contains(a)) }) {
            c.name = t.name.into();
        }
    }
    let Some(t) = kit.iter().chain(OWN).chain(tools::ALL).find(|t| t.name == c.name) else { return };
    // ---- everything in one piece of text, where there is one thing to say
    if !c.args.is_object() {
        let v = std::mem::replace(&mut c.args, json!({}));
        if let (Some(a), false) = (t.args.first(), v.is_null()) {
            c.args[a.0] = v;
        }
    }
    let Some(m) = c.args.as_object_mut() else { return };
    // (some wrap it up once more)
    if m.len() == 1 {
        if let Some(Value::Object(in_)) = m.iter().next().filter(|(k, _)| matches!(k.as_str(), "arguments" | "args" | "parameters" | "input" | "properties")).map(|x| x.1.clone()) {
            *m = in_;
        }
    }
    let keys: Vec<String> = m.keys().cloned().collect();
    for k in keys {
        let l = plain(&k);
        if l != k && !m.contains_key(&l) {
            if let Some(v) = m.remove(&k) {
                m.insert(l, v);
            }
        }
    }
    // ---- another word for what goes into it
    for (a, _, _) in t.args {
        if m.get(*a).is_some_and(|v| !v.is_null()) {
            continue;
        }
        let Some(w) = MEANT.iter().find(|x| x.0 == *a) else { continue };
        if let Some(k) = w.1.iter().find(|k| m.contains_key(**k) && !t.args.iter().any(|x| x.0 == **k)) {
            let v = m.remove(*k).expect("just seen");
            m.insert(a.to_string(), v);
        }
    }
    // ---- one thing is missing, and there is one thing over
    let need: Vec<&str> = t.args.iter().filter(|a| !a.2.starts_with("optional") && !m.contains_key(a.0)).map(|a| a.0).collect();
    let over: Vec<String> = m.keys().filter(|k| !t.args.iter().any(|a| a.0 == k.as_str())).cloned().collect();
    if let ([a], [k]) = (&need[..], &over[..]) {
        let v = m.remove(k).expect("just seen");
        m.insert(a.to_string(), v);
    }
    // ---- of the right kind
    for (a, kind, _) in t.args {
        let Some(v) = m.get_mut(*a) else { continue };
        match *kind {
            "number" => if let Value::String(s) = v { if let Some(n) = number(s) { *v = json!(n) } },
            "yes" => if !v.is_boolean() { let s = v.as_str().map_or(v.to_string(), str::to_string).to_lowercase(); *v = json!(!(s.starts_with("no") || s.starts_with("false") || s == "0" || s.contains("fail") || s.contains("not "))) },
            "list" => match v {
                Value::String(s) => *v = json!(ground::lines(s)),
                Value::Array(l) => *v = l.iter().filter_map(|x| x.as_str().map(str::to_string).or_else(|| x.as_object().map(|o| o.values().filter_map(|v| v.as_str()).max_by_key(|s| s.len()).unwrap_or("").to_string()))).filter(|s| !s.trim().is_empty()).flat_map(|s| ground::lines(&s)).collect(),
                _ => {}
            },
            "text" => if !v.is_string() { *v = json!(match &*v { Value::Array(l) => l.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "), Value::Null => String::new(), o => o.to_string().trim_matches('"').to_string() }) },
            // one of a few words: whichever of them comes nearest
            list => if let Some(s) = v.as_str().map(str::to_lowercase) {
                if !list.split('|').any(|w| w == s) {
                    let s = s.replace('_', " ");
                    let near = list.split('|').find(|w| *w == s).or_else(|| list.split('|').find(|w| s.contains(*w) || w.contains(s.as_str()) && s.len() > 2)).or_else(|| { let r = super::past::roots(&s); list.split('|').find(|w| super::past::roots(w).iter().any(|x| r.contains(x))) });
                    if let Some(w) = near { *v = json!(w) }
                } else { *v = json!(s) }
            },
        }
    }
}
fn number(s: &str) -> Option<f64> {
    let t = s.trim().to_lowercase();
    t.parse::<f64>().ok().or_else(|| t.split(|c: char| !(c.is_ascii_digit() || c == '.')).find(|x| x.chars().any(|c| c.is_ascii_digit())).and_then(|x| x.trim_matches('.').parse().ok())).or_else(|| ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"].iter().position(|w| t.split_whitespace().next() == Some(w)).map(|n| n as f64))
}
pub(super) fn list(c: &Call, k: &str) -> Vec<String> {
    match &c.args[k] {
        Value::Array(v) => v.iter().filter_map(|x| x.as_str()).map(str::to_string).collect(),
        Value::String(s) => ground::lines(s),
        _ => vec![],
    }
}

/// Did it come off? The world says no in many words, and all of them are here.
pub fn came_off(out: &str) -> bool {
    const NO: &[&str] = &[
        "There is nobody", "There is no ", "You cannot", "You are too young", "Nobody can see", "You know of no", "You open your mouth", "They are too far", "They are not", "Not to a child", "You have no", "You do not", "No. ", "Nobody would", "shakes their head", "Nobody hears", "The page stays", "Nobody has ever", "Not at your", "You are short of",
        "There is nothing", "There is more than enough", "do not seem to have", "It is not to be", "Nobody is at", "will not", "belongs to", "is not here", "That is not yours", "Somebody has taken", "says no", "The board is bare", "To whom?", "Ask them to their face", "They have not been taken", "You will have to come", "has not got the money", "would not", "Nobody in this town", "You have just", "You have tried", "That comes to", "is shut", "They are shut", "Nothing came", "for no such", "what you mean by", "Deliver it to whom", "Nothing is sold", "You had better",
    ];
    !NO.iter().any(|n| out.contains(n))
}
/// Tools that tell one something, so that there is something to be done about what they tell.
fn tells(n: &str) -> bool {
    matches!(n, "look" | "about" | "recall" | "read_board" | "read_net" | "more_tools" | "self_check" | "think_over" | "tell_whose")
}

impl Stage {
    // ------------------------------------------------------------- what they are handed

    /// Every tool that would make sense for them at all, and how much sense it makes just now, 0..1.
    fn toolbox(&self, id: Id, you: bool, ask: &Ask) -> Vec<(f32, &'static Tool)> {
        let s = &self.soc;
        let q = s.p(id);
        let grown = q.adult(&s.clock);
        let made = q.made();
        let live = self.get(id);
        let at: Vec3 = live.map_or(s.whereabouts(id).into(), |l| l.pos);
        let near: Vec<Id> = match live { Some(_) => self.near(at, 9.0).filter(|x| x.id != id && x.id < beast::BEAST0).map(|x| x.id).collect(), None => s.errands[id as usize].as_ref().and_then(|e| e.lot).map_or(vec![], |l| s.present(l).filter(|i| *i != id).take(8).collect()) };
        let company = you || !near.is_empty();
        let phone = s.on_the_net(id);
        let Some(a) = self.brain.agents.get(id) else { return vec![] };
        let step = matches!(ask, Ask::Step(..));
        let mut v: Vec<(f32, &'static Tool)> = vec![];
        // ---- what everybody with a model has
        for t in tools::kit(self, id, you, true) {
            let k = match t.name {
                "remember" => 0.35, "recall" => 0.42, "feel" => 0.2, "regard" => if company { 0.3 } else { 0.12 }, "weigh_dress" => 0.25,
                "look" => if step { 0.6 } else { 0.4 }, "about" => 0.25, "go" => 0.95, "forget_plan" => 0.0,
                "say" => if company { 0.98 } else if phone { 0.7 } else { 0.1 },
                "give" | "pay" => if company { 0.55 } else { 0.05 }, "offer" => if company || phone { 0.6 } else { 0.05 },
                "hire" => 0.62, "read_board" => 0.45, "take_work" => 0.4, "follow" => if company { 0.3 } else { 0.0 }, "stay_behind" => 0.6,
                "attack" => if near.iter().any(|i| q.tie(*i).is_some_and(|t| t.like < -0.3 || t.fear > 0.4)) { 0.5 } else if company { 0.12 } else { 0.0 },
                "weapon" => if live.is_some_and(|l| l.react.urgent() || l.calm < 30.0) { 0.75 } else { 0.1 }, "flee" => if live.is_some_and(|l| l.react.urgent()) || q.need.safety < 0.4 { 0.7 } else { 0.05 }, "stand_down" => if live.is_some_and(|l| matches!(l.react, React::Fight { .. })) { 0.95 } else { 0.0 },
                "call_watch" => if company { 0.22 } else { 0.08 }, "write" => 0.38, "make" => 0.3, "treat" => if near.iter().any(|i| s.p(*i).body.plight() > 0.1) { 0.85 } else { 0.0 }, "raise" => 0.2, "court" | "marry" => if company { 0.24 } else { 0.0 },
                "end_talk" => 0.9, "open_shop" => 0.7,
                n if theirs::NAMES.contains(&n) => if step { 0.72 } else { 0.5 },
                _ => 0.5,
            };
            if t.name == "hire" && phone && !made {
                v.push((k + 0.03, &ASK_NET));
                continue;
            }
            if k > 0.0 {
                v.push((k, t));
            }
        }
        // ---- and what is theirs
        let wants = &a.mind.wants;
        let clear = super::sheet::clarity(q) > 0.35;
        if clear {
            v.push((if matches!(ask, Ask::Plan(_)) { 2.0 } else if step { 0.3 } else { 0.9 }, &PLAN));
        }
        if wants.open().iter().any(|a| !a.steps.is_empty() || a.weight > 0.3) {
            v.push((if step { 0.55 } else { 0.66 }, &CHANGE));
        }
        if step {
            v.push((2.0, &OVER));
        }
        if company || phone {
            v.push((0.36, &PROMISE));
        }
        v.push((0.28, &RESOLVE));
        v.push((if matches!(ask, Ask::Decide) { 0.27 } else { 0.1 }, &THINK));
        v.push((0.34, &WAIT));
        if self.selling_here(id).is_some() && !made {
            v.push((0.8, &BUY));
        }
        if grown && !made && q.role != Role::Stock && (q.bag.iter().any(|s| !s.locked() && s.lump.is_none()) || q.ties.iter().any(|t| s.p(t.who).droid.as_ref().is_some_and(|d| d.owner == id))) {
            v.push((0.4, &SELL));
        }
        if phone {
            v.push((0.44, &NET));
        }
        if !made && q.bag.iter().any(|s| matches!(s.def().kind, What::Food { .. }) && !s.drained()) {
            v.push((if q.need.food < 0.45 || q.need.water < 0.45 { 0.75 } else { 0.18 }, &EAT));
        }
        if grown && (q.bag.iter().any(|s| s.wear.is_some()) || !q.wear.items.is_empty()) {
            v.push((0.12, &WEAR));
        }
        if live.is_some() && self.things.iter().any(|t| (t.pos - at).length() < 5.0) {
            v.push((0.4, &PICK));
        }
        if live.is_some() && q.bag.iter().next().is_some() {
            v.push((0.08, &LAY));
        }
        if live.is_some() && company {
            v.push((0.3, &SIGN));
        }
        // (what they have asked for comes first)
        for x in &mut v {
            if a.now.more.contains(&x.1.name) {
                x.0 += 1.0;
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v
    }
    /// The dozen that is of most use now, as far as there is room for them; and the one that finds the rest.
    pub(super) fn hand_them(&self, id: Id, you: bool, ask: &Ask, most: usize) -> Vec<&'static Tool> {
        let all = self.toolbox(id, you, ask);
        // (whoever cannot hold on to a thought is not to choose among a dozen things either)
        let clear = super::sheet::clarity(self.soc.p(id));
        let n = if clear > 0.6 { 12 } else if clear > 0.3 { 7 } else { 4 } + self.brain.agents.get(id).map_or(0, |a| a.now.more.len().min(4));
        let mut v: Vec<&'static Tool> = vec![];
        let mut size = MORE.size();
        for (k, t) in &all {
            if v.len() >= n || *k < 0.05 {
                break;
            }
            // (what is too long to be told of is passed over for something shorter; but nobody goes with empty hands)
            if size + t.size() > most && v.len() >= 3 {
                continue;
            }
            size += t.size();
            v.push(t);
        }
        if all.len() > v.len() {
            v.push(&MORE);
        }
        v
    }
    /// The shop they are in, if they are in one and it is not their own.
    fn selling_here(&self, id: Id) -> Option<(u16, u16)> {
        let l = self.lot_of(id).or_else(|| self.soc.errands[id as usize].as_ref().filter(|e| e.arrive <= self.soc.clock.t).and_then(|e| e.lot))?;
        (!self.soc.on_sale(l).is_empty() || !self.soc.in_the_window(l).is_empty()).then_some(l)
    }

    // ------------------------------------------------------------- twice looked at

    /// Would this be a thing one looks at twice? Then what speaks against it.
    pub(super) fn weighty(&self, id: Id, c: &Call) -> Option<Vec<String>> {
        let s = &self.soc;
        let q = s.p(id);
        let live = self.get(id);
        let mut near = person(self, id, text(c, "person"), false);
        let mut v = vec![];
        let purse = |n: f32, v: &mut Vec<String>| {
            let heavy = n > 8.0 && n > q.coins * 0.4;
            if heavy {
                v.push(format!("It is {n:.0} of the {:.0} coins you have.", q.coins));
            }
            heavy
        };
        let who = |i: Id| short(s, id, i);
        match c.name.as_str() {
            "attack" => {
                // (whoever is being hit does not think twice)
                if live.is_some_and(|l| matches!(l.react, React::Fight { .. }) || l.under.0 != 0) {
                    return None;
                }
                v.push("There is no taking it back, and the watch will hear of it if anybody sees.".into());
                if let Some(i) = near {
                    if let Some(t) = q.tie(i) { v.push(format!("{} is this to you: {}.", cap(&who(i)), prompt::feeling(t))); }
                    if s.p(i).role.law() { v.push(format!("{} is one of the watch.", cap(&who(i)))); }
                    if s.p(i).goes_armed() { v.push(format!("{} goes armed.", cap(&who(i)))); }
                }
                let n = self.near(live.map_or(Vec3::ZERO, |l| l.pos), 16.0).filter(|x| x.id != id && Some(x.id) != near && x.id < beast::BEAST0).count();
                if n > 0 { v.push(format!("There are {n} others here who would see it.")); }
            }
            "marry" => {
                v.push("It is for good, or it is meant to be.".into());
                if let Some(t) = near.and_then(|i| q.tie(i)) { v.push(format!("They are this to you: {}.", prompt::feeling(t))); }
            }
            "settle_android" if !text(c, "do").contains("mend") => {
                let w = text(c, "do");
                if let Some(i) = near {
                    let t = q.tie(i).map_or("nothing much to you".into(), prompt::feeling);
                    v.push(format!("{} has been with you, and is this to you: {t}.", s.p(i).given));
                    let like = s.p(i).tie(id).map_or(0.0, |t| t.like);
                    v.push(format!("{} {}.", s.p(i).given, if like > 0.3 { "is fond of you" } else if like < -0.2 { "has no love for you" } else { "does as it is told, and does not say what it makes of you" }));
                }
                if w.contains("free") { v.push("Whoever is set free belongs to nobody, and there is no taking it back.".into()) } else if w.contains("sell") || w.contains("give") { v.push("The papers go with it, and then you have no more say in what becomes of it.".into()) }
            }
            "switch_android" if text(c, "to").eq_ignore_ascii_case("off") => {
                let i = near?;
                v.push(format!("For {} it is nothing at all, and then it is later. It will know whose hand it was.", s.p(i).given));
                if q.tie(i).is_none_or(|t| t.like < 0.2) { return None; }
            }
            "put_up_for_sale" => {
                let Ok(Ware::Android { who: i }) = self.theirs_to_sell(id, text(c, "what"), 1) else { return None };
                near = Some(i);
                v.push(format!("{} is this to you: {}. The papers go with it, and then you have no more say in what becomes of it.", s.p(i).given, q.tie(i).map_or("nothing much".into(), prompt::feeling)));
                v.push(format!("Such a one is worth about {:.0} coins.", s.p(i).droid.as_ref().map_or(0.0, |d| d.worth())));
            }
            "give" | "pay" => {
                let n = if c.name == "pay" { num(c, "coins").unwrap_or(0.0) } else { 0.0 };
                if !purse(n, &mut v) { return None; }
            }
            "hire" | "offer" if text(c, "side") != "sell" => {
                let n = num(c, "coins").unwrap_or(0.0);
                if !purse(n, &mut v) { return None; }
            }
            "buy" => {
                // (nobody has been told a price: it stands on the shelf)
                let n = self.it_would_cost(id, text(c, "item"), num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16)?;
                if !purse(n, &mut v) { return None; }
            }
            "go" if text(c, "what").contains("steal") => {
                v.push("If you are seen, the watch will have your name, and so will whoever it was taken from.".into());
                if q.has_tag("honest") { v.push("You have always thought of yourself as honest.".into()); }
            }
            "change_plan" if matches!(text(c, "do"), "give up") => {
                let a = self.brain.agents.get(id)?;
                let k = a.mind.wants.aim(a.mind.wants.meant(text(c, "aim"))?)?;
                if k.weight < 0.55 { return None; }
                v.push(format!("You have wanted it for {:.0} days: {}.", (s.clock.t - k.since) / DAY, k.what));
                if !k.why.is_empty() { v.push(format!("Because {}.", k.why.trim_start_matches("because "))); }
            }
            _ => return None,
        }
        // (and what they have resolved, or promised, that has to do with it)
        if let (Some(a), Some(i)) = (self.brain.agents.get(id), near) {
            v.extend(a.mind.wants.owed().filter(|p| p.by == id && p.to == i).take(2).map(|p| format!("You have promised them: {}.", p.what)));
            if let Some(x) = a.mind.views.get(&i).and_then(|x| x.last()) { v.push(format!("What you have come to think of them: {}.", x.1)); }
        }
        Some(v)
    }

    // ------------------------------------------------------------- doing it

    /// One thing they have decided on: set right, looked at, and done. What came of it; and whether there is something to be made of that.
    pub(super) fn does_it(&mut self, id: Id, c: &mut Call, kit: &[&'static Tool], talk: &mut Option<&mut Parley>, ask: &Ask) -> (String, bool, bool) {
        mend(c, kit);
        let now = self.soc.clock.t;
        let key = crate::rng::hash_str(0x7D, &format!("{} {}", c.name, c.args));
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.now.tried.retain(|t| now - t.t < 90.0);
            if let Some(t) = a.now.tried.iter().find(|t| t.what == key) {
                // (the same thing twice in a row does not come out otherwise)
                return if t.ok && !tells(&c.name) { (format!("{AGAIN} {}", t.came), true, false) } else if t.ok { (t.came.clone(), true, true) } else { (format!("You have tried that just now: {} Try something else, or let it be.", t.came), false, true) };
            }
        }
        // (whom they mean may be somebody of whom only they know who it is)
        let known = kit.iter().any(|t| t.name == c.name) || OWN.iter().any(|t| t.name == c.name) || self.toolbox(id, talk.is_some(), ask).iter().any(|t| t.1.name == c.name);
        let out = if !known {
            let n: Vec<&str> = kit.iter().map(|t| t.name).collect();
            format!("You cannot \"{}\". What you can do now: {}.", c.name, n.join(", "))
        } else if let Some(o) = self.own_deed(id, c, talk) {
            o
        } else {
            self.act_on(id, c, talk.as_deref_mut())
        };
        self.read_journal(id);
        let ok = came_off(&out);
        self.after_the_deed(id, c, ok, &out);
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.now.tried.push_back(Tried { what: key, t: now, ok, came: super::super::wire::one_line(&out, 160) });
            if a.now.tried.len() > 14 {
                a.now.tried.pop_front();
            }
        }
        (out, ok, tells(&c.name) || !ok)
    }
    /// What a thing that was done by the common door means for what they have in mind.
    fn after_the_deed(&mut self, id: Id, c: &Call, ok: bool, out: &str) {
        let now = self.soc.clock.t;
        if !ok {
            return;
        }
        match c.name.as_str() {
            "hire" => {
                // (it will come back, or it will not: either way they will hear of it)
                let n = self.soc.notices.iter_mut().rev().find(|n| n.by == id && n.when >= now - 1.0);
                if let Some(n) = n {
                    n.soon = true;
                    if text(c, "how") == "net" && n.to == 0 {
                        n.how = How::Net;
                    }
                    let (k, taker) = (n.id, n.taker);
                    let what = self.soc.notice(k).map(|n| format!("{} ({:.0} coins)", n.terms(&self.soc), n.pay)).unwrap_or_default();
                    let what = if what.starts_with("As asked") { format!("{} ({:.0} coins)", text(c, "what"), num(c, "coins").unwrap_or(0.0)) } else { what };
                    if let Some(a) = self.brain.agents.get_mut(id) {
                        a.mind.wants.threads.push(Thread { out: Out::Notice(k), what, since: now, taker, seen: now });
                    }
                }
            }
            "write" if !text(c, "to").is_empty() => {
                if let Some(to) = person(self, id, text(c, "to"), false) {
                    let l = self.line(now, id, to, text(c, "text"), self.soc.whereabouts(id), super::Via::Paper);
                    if let Some(a) = self.brain.agents.get_mut(id) {
                        a.log(l);
                        a.mind.wants.threads.push(Thread { out: Out::Letter(to), what: format!("a letter about {}", super::super::wire::one_line(text(c, "title"), 60)), since: now, taker: 0, seen: now });
                    }
                }
            }
            "give" | "pay" | "offer" | "settle_android" | "attack" | "marry" | "switch_android" => {
                if let Some(to) = person(self, id, text(c, "person"), true) {
                    let what = format!("({})", super::super::wire::one_line(out, 140));
                    self.deed_passes(id, to, &what);
                }
            }
            "regard" => {
                if let (Some(i), w) = (person(self, id, text(c, "person"), true), text(c, "why").to_string()) {
                    if let Some(a) = self.brain.agents.get_mut(id) {
                        a.view(i, now, &w);
                    }
                }
            }
            _ => {}
        }
    }

    /// What only they can do. Nothing, if it was something that anybody with a model can.
    fn own_deed(&mut self, id: Id, c: &Call, talk: &mut Option<&mut Parley>) -> Option<String> {
        if !OWN.iter().any(|t| t.name == c.name) {
            return None;
        }
        let you = talk.is_some();
        let now = self.soc.clock.t;
        Some(match c.name.as_str() {
            "make_plan" => {
                let want = text(c, "want");
                let steps = list(c, "steps");
                if want.is_empty() && steps.is_empty() {
                    return Some("You cannot plan for nothing: say what you want, and the steps to it.".into());
                }
                let weight = num(c, "matters").map_or(0.5, |v| v / 10.0).clamp(0.05, 1.0);
                let want = if want.is_empty() { steps[0].clone() } else { want.to_string() };
                let from = if you { Whence::Asked(PLAYER) } else { Whence::Own };
                self.lays_out(id, &want, text(c, "why"), weight, from, &steps, None)
            }
            "change_plan" => {
                let a = self.brain.agents.get(id)?;
                let Some(k) = a.mind.wants.meant(text(c, "aim")) else { return Some(format!("You are after nothing of the kind. You want: {}.", a.mind.wants.open().iter().map(|x| format!("#{} {}", x.id, x.what)).collect::<Vec<_>>().join("; "))) };
                let (what, weight) = a.mind.wants.aim(k).map(|x| (x.what.clone(), x.weight)).unwrap_or_default();
                let why = text(c, "why").to_string();
                match text(c, "do") {
                    "new steps" => {
                        let steps = list(c, "steps");
                        if steps.is_empty() { return Some("You cannot leave out the new steps: say what they are.".into()); }
                        self.lays_out(id, &what, &why, weight, Whence::Own, &steps, Some(k))
                    }
                    "put off" => {
                        self.lets_go_of_it(id, k);
                        let a = self.brain.agents.get_mut(id)?;
                        if let Some(x) = a.mind.wants.aim_mut(k) { (x.state, x.seen) = (State::Resting, now); x.note(now, format!("put off: {why}")); }
                        format!("You put it off: {what}.")
                    }
                    "done" => { self.it_came_out(id, k, State::Done, &why); format!("That is behind you: {what}.") }
                    _ => { self.it_came_out(id, k, State::Dropped, &why); format!("You let it go: {what}.") }
                }
            }
            "step_done" => {
                let ok = c.args["done"].as_bool().unwrap_or(true);
                let came = text(c, "came").to_string();
                match self.brain.agents.get(id).and_then(|a| a.now.run.as_ref().map(|r| (r.aim, r.step))) {
                    Some((aim, k)) => { self.step_over(id, aim, k, if ok { Stand::Done } else { Stand::Failed }, &came); if ok { "So much for that.".into() } else { "So it did not come off. You will have to think again.".into() } }
                    None => "You are not at any step of anything.".into(),
                }
            }
            "promise" => {
                let i = match person(self, id, text(c, "person"), you) { Some(i) if i != id => i, _ => return Some(format!("There is nobody called \"{}\" that you know of.", text(c, "person"))) };
                let what = text(c, "what").to_string();
                if what.is_empty() { return Some("You cannot promise nothing.".into()); }
                let due = num(c, "hours").filter(|h| *h > 0.0).map_or(0.0, |h| now + h as f64 * HOUR);
                let n = short(&self.soc, id, i);
                let st = ground::step(self, id, &what);
                let a = self.brain.agents.get_mut(id)?;
                a.mind.wants.promise(id, i, &what, due, now);
                a.past.keep(super::past::Episode::new(now, super::past::Sort::Aim, format!("You promised {n}: {what}"), 0.55, vec![i]));
                // (and it is something they are after from now on, or it would only be words)
                let k = a.mind.wants.want(&what, &format!("you have given {n} your word"), 0.6, Whence::Word(i), now);
                if let Some(x) = a.mind.wants.aim_mut(k).filter(|x| x.steps.is_empty()) {
                    x.till = if due > 0.0 { due + 12.0 * HOUR } else { 0.0 };
                    x.steps = vec![st];
                }
                if i != PLAYER {
                    let t = self.soc.p_mut(i).tie_mut(id, now);
                    t.trust = (t.trust + 0.02).min(1.0);
                }
                format!("You give {n} your word.")
            }
            "resolve" => {
                let what = text(c, "what");
                let Some(g) = lean(what).filter(|g| *g != Goal::Drinkup || self.soc.p(id).adult(&self.soc.clock)) else { return Some(format!("You cannot make a resolution of \"{what}\". There is: {}.", LEANS.replace('|', ", "))) };
                let much = match text(c, "how") { h if h.contains("not") || h.contains("never") => -1.0, h if h.contains("less") => -0.5, _ => 0.55 };
                let days = num(c, "days").unwrap_or(3.0).clamp(0.5, 30.0) as f64;
                let why = super::super::wire::one_line(text(c, "why"), 120);
                // (whoever has no control over themselves makes the same resolutions, and they hold for less)
                let will = 0.75 + 0.35 * self.soc.p(id).nature().temper.self_control.clamp(-1.0, 1.0);
                let a = self.brain.agents.get_mut(id)?;
                a.mind.wants.resolves.retain(|r| r.goal != g);
                a.mind.wants.resolves.push(Resolve { goal: g, much: much * will, till: now + days * DAY, why });
                self.lean_on_them(id);
                format!("You make up your mind: {} {}, for {days:.0} days.", if much < -0.8 { "not to" } else if much < 0.0 { "less, to" } else { "more, to" }, g.text())
            }
            "think_over" => {
                let t = text(c, "question").to_string();
                self.brain.agents.get_mut(id)?.now.why = t.clone();
                format!("Think it through, then: {t} What speaks for it, what against it, and what would you be sorry for? Say what you come to, and do what follows from it.")
            }
            "wait" => {
                let m = num(c, "minutes").unwrap_or(20.0).clamp(2.0, 240.0);
                let secs = m / self.soc.pace.max(0.05);
                if let Some(l) = self.get_mut(id) {
                    if l.react.is_none() {
                        l.plan.push_front(Step::Wait(secs.min(400.0)));
                        l.t = 0.0;
                    }
                }
                if let Some(e) = &mut self.soc.errands[id as usize] {
                    e.until = e.until.max(now + m as f64);
                    let at = e.until;
                    self.soc.expect(id, at);
                }
                if let Some(a) = self.brain.agents.get_mut(id) {
                    a.now.idle = 0.0;
                    a.now.rest = a.now.rest.max(secs.min(60.0));
                }
                "You stay where you are.".into()
            }
            "more_tools" => {
                let want = super::past::roots(text(c, "for"));
                let mut v: Vec<(f32, &'static Tool)> = self.toolbox(id, you, &Ask::Decide).into_iter().filter(|t| !matches!(t.1.name, "step_done" | "end_talk")).collect();
                let hit = |t: &Tool| { let r = super::past::roots(&format!("{} {}", t.name.replace('_', " "), t.about)); want.iter().filter(|w| r.contains(w)).count() as f32 };
                for x in &mut v { x.0 = hit(x.1) * 2.0 + x.0 * 0.3; }
                v.sort_by(|a, b| b.0.total_cmp(&a.0));
                v.truncate(5);
                let a = self.brain.agents.get_mut(id)?;
                a.now.more = v.iter().map(|t| t.1.name).collect();
                format!("You have these in hand now as well:\n{}", v.iter().map(|t| format!("- {}: {}", t.1.name, t.1.about)).collect::<Vec<_>>().join("\n"))
            }
            "buy" => self.buys(id, text(c, "item"), num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16),
            "put_up_for_sale" => {
                let price = num(c, "coins").unwrap_or(0.0);
                if price < 1.0 { return Some("You have to say what it is to cost.".into()); }
                let what = text(c, "what");
                let ware = match self.theirs_to_sell(id, what, num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16) { Ok(w) => w, Err(e) => return Some(e) };
                let how = if text(c, "how").contains("net") { How::Net } else { How::Board };
                match self.soc.put_up(id, ware, price, text(c, "text"), how) {
                    Ok(k) => {
                        let what = format!("{} for {price:.0} coins", self.soc.ware(&ware));
                        let l = format!("You are selling {what}: it is up as #{k}, {}. Whoever wants it will come to you.", if how == How::Net { "on the net" } else { "on the board" });
                        let a = self.brain.agents.get_mut(id)?;
                        a.mind.wants.threads.retain(|t| t.what != what);
                        a.mind.wants.threads.push(Thread { out: Out::Notice(k), what, since: now, taker: 0, seen: now });
                        l
                    }
                    Err(e) => e,
                }
            }
            "read_net" => {
                if !self.soc.on_the_net(id) { return Some("You have no handset.".into()); }
                let want = super::past::roots(text(c, "about"));
                let s = &self.soc;
                let mut v: Vec<(usize, f64, String)> = s.notices.iter().filter(|n| n.how == How::Net && n.taker == 0 && n.to == 0 && n.by != id).map(|n| {
                    let t = format!("#{}: \"{}\" ({}{}; {}, in {})", n.id, n.text, n.terms(s), if matches!(n.task, Task::Sale { .. }) { String::new() } else { format!(", {:.0} coins", n.pay) }, s.p(n.by).name(), s.land.history.places[n.town as usize].name);
                    let r = super::past::roots(&t);
                    (want.iter().filter(|w| r.contains(w)).count(), n.when, t)
                }).collect();
                v.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)));
                if v.is_empty() { "There is nothing on the net today but the weather.".into() } else { format!("{}\n(take_work with the number, to say that you will do it, or have it.)", v.into_iter().take(9).map(|x| x.2).collect::<Vec<_>>().join("\n")) }
            }
            "eat_or_drink" => self.eats(id, text(c, "item")),
            "wear" => self.puts_on_a_coat(id, text(c, "item"), text(c, "do").contains("off")),
            "pick_up" => self.picks_up(id, text(c, "item")),
            "put_down" => self.puts_down(id, text(c, "item"), num(c, "count").unwrap_or(1.0).clamp(1.0, 64.0) as u16),
            "gesture" => {
                let what = text(c, "what").to_lowercase();
                let act = match what.as_str() { "wave" => Act::Wave, "nod" => Act::Nod, "shake head" => Act::ShakeHead, "shrug" => Act::Shrug, "point" => Act::Point, "bow" => Act::Bow, "laugh" => Act::Laugh, "cry" => Act::Cry, "hug" => Act::Hug, "clap" => Act::Clap, "sigh" => Act::Sigh, "think" => Act::Think, "cross arms" => Act::CrossArms, "salute" => Act::Salute, "dance" => Act::Dance, _ => Act::LookAround };
                let to = person(self, id, text(c, "person"), you).filter(|i| *i != id);
                let at = to.and_then(|i| self.shade(i)).map(|s| (s.id, s.eye));
                if act == Act::Hug && at.is_none_or(|a| self.shade(id).is_none_or(|s| (s.eye - a.1).length() > 1.8)) {
                    return Some("They are not close enough for that.".into());
                }
                let till = self.time + 2.0;
                let Some(l) = self.get_mut(id) else { return Some("Nobody can see you.".into()) };
                if let Some((who, at)) = at { l.focus = Focus { at, who, pull: 1.4, until: till }; }
                l.plan.push_front(Step::Do { act, secs: if act == Act::Dance { 5.0 } else { 1.8 }, at: at.filter(|_| matches!(act, Act::Point | Act::Hug)).map(|a| a.1) });
                l.t = 0.0;
                if let Some(i) = to { self.deed_passes(id, i, &format!("({what})")); }
                "It is seen.".into()
            }
            n => format!("You do not know how to \"{n}\"."),
        })
    }

    /// Something is wanted, and there is a way to it. Every step is tied to the world, and what speaks against it is said at once. With `old`, it is
    /// another way to something they were after already.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lays_out(&mut self, id: Id, want: &str, why: &str, weight: f32, from: Whence, steps: &[String], old: Option<u32>) -> String {
        let now = self.soc.clock.t;
        let v: Vec<super::aims::Step> = steps.iter().take(7).map(|t| ground::step(self, id, t)).collect();
        if v.is_empty() && old.is_none() {
            let Some(a) = self.brain.agents.get_mut(id) else { return String::new() };
            let k = a.mind.wants.want(want, why, weight, from, now);
            return format!("You want it (#{k}), and have not thought out yet how.");
        }
        let doubts: Vec<String> = v.iter().enumerate().flat_map(|(i, s)| ground::doubts(self, id, s).into_iter().map(move |d| format!("step {}: {d}", i + 1))).take(4).collect();
        let told: Vec<String> = v.iter().enumerate().map(|(i, s)| { let g = s.grounds(&self.soc, now); format!("{}. {}{}", i + 1, s.text, if g.is_empty() { String::new() } else { format!(" [{g}]") }) }).collect();
        if let Some(k) = old {
            self.lets_go_of_it(id, k);
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return String::new() };
        let k = match old { Some(k) => k, None => a.mind.wants.want(want, why, weight, from, now) };
        let Some(x) = a.mind.wants.aim_mut(k) else { return String::new() };
        x.state = State::Open;
        // (what is behind them stays behind them)
        x.steps.retain(|s| s.stand.over());
        (x.seen, x.asked) = (now, 0);
        if x.anew >= ANEW {
            // (whoever has gone about it every way there is, and has come to nothing every time, does something else for a while)
            (x.state, x.anew) = (State::Resting, 0);
            x.note(now, "put off: every way to it has come to nothing");
            return format!("You have gone about this (#{k}) every way you can think of, and nothing has come of it. You let it rest for some days.");
        }
        if old.is_some() || !x.steps.is_empty() {
            x.anew = x.anew.saturating_add(1);
            x.note(now, format!("thought out anew{}", if why.is_empty() { String::new() } else { format!(": {why}") }));
        }
        x.steps.extend(v);
        a.mind.tally.plans += 1;
        format!("It is settled (#{k}):\n{}{}", told.join("\n"), if doubts.is_empty() { String::new() } else { format!("\nBut: {}", doubts.join(" ")) })
    }
    /// What they have resolved lies on the scale with everything else, for as long as it holds (`Ear::bent`).
    pub(super) fn lean_on_them(&mut self, id: Id) {
        let now = self.soc.clock.t;
        let Some(a) = self.brain.agents.get(id) else { return };
        let v: Vec<(Goal, f32)> = a.mind.wants.resolves.iter().filter(|r| r.till > now).map(|r| (r.goal, r.much * 0.9)).collect();
        if v.is_empty() {
            return;
        }
        let till = a.mind.wants.resolves.iter().map(|r| r.till).fold(0.0, f64::max);
        self.soc.ear.bent.insert(id, (till, v));
    }

    // ------------------------------------------------------------- hands

    /// One of those who stand in the window, if it is one of them that is meant.
    fn out_of_the_window(&self, l: (u16, u16), what: &str) -> Option<(Id, f32)> {
        let t = what.trim().to_lowercase();
        self.soc.in_the_window(l).into_iter().find(|x| { let q = self.soc.p(x.0); t.contains(&q.given.to_lowercase()) || t.contains("android") || t.contains(q.sort()) }).filter(|_| tools::thing(what).is_none() || t.contains("android"))
    }
    /// What it would come to, in the shop they are in; nothing, if there is no such thing in it.
    fn it_would_cost(&self, id: Id, what: &str, n: u16) -> Option<f32> {
        let l = self.selling_here(id)?;
        if let Some(x) = self.out_of_the_window(l, what) {
            return Some(x.1);
        }
        let k = tools::thing(what)?;
        self.soc.on_sale(l).into_iter().find(|x| x.0 == k).map(|x| x.2 * n.min(x.1) as f32)
    }
    fn buys(&mut self, id: Id, what: &str, n: u16) -> String {
        let Some(l) = self.selling_here(id) else { return "You are not in a shop. Go to one first.".into() };
        if let Some((who, _)) = self.out_of_the_window(l, what) {
            return match self.soc.buys_one_of_them(id, l, who) {
                Ok(p) => { let g = self.soc.p(who).given.clone(); self.refit(who); format!("You pay {p:.0} coins, and sign for it. {g} is yours, papers and all.") }
                Err(e) => cap(&e),
            };
        }
        let Some(k) = tools::thing(what) else { return format!("There is no such thing as \"{what}\". On the shelves: {}.", self.soc.on_sale(l).into_iter().take(12).map(|x| format!("{} ({:.1})", item::def(x.0).name, x.2)).collect::<Vec<_>>().join(", ")) };
        if !self.may_have(id, k) {
            return "Nobody would sell you that at your age.".into();
        }
        match self.soc.off_the_shelf(id, l, k, n) {
            Ok((s, bill)) => {
                if let Some(at) = self.get(id).map(|a| a.pos) {
                    self.events.push(crate::life::stage::Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
                }
                format!("You buy {} for {bill:.1} coins.", s.said())
            }
            Err(e) => e,
        }
    }
    /// What is meant by it, of what is theirs: an android with its papers, a weapon, or so many of a thing.
    fn theirs_to_sell(&self, id: Id, what: &str, n: u16) -> Result<Ware, String> {
        let s = &self.soc;
        let q = s.p(id);
        let t = what.trim().to_lowercase();
        let mine: Vec<Id> = s.androids_of(id);
        if let Some(i) = mine.iter().copied().find(|i| t.contains(&s.p(*i).given.to_lowercase())).or_else(|| mine.first().copied().filter(|i| mine.len() == 1 && (t.contains("android") || t.contains(s.p(*i).sort())))) {
            return Ok(Ware::Android { who: i });
        }
        if let Some(p) = crate::llm::iron::which(q, what) {
            return Ok(Ware::Arm { piece: p });
        }
        match tools::thing(what) {
            Some(k) if q.bag.count(k) > 0 => Ok(Ware::Thing { item: k, n: n.min(q.bag.count(k) as u16) }),
            Some(k) => Err(format!("You have no {} on you.", item::def(k).name)),
            None => Err(format!("There is no such thing as \"{what}\" among what is yours.")),
        }
    }
    fn eats(&mut self, id: Id, what: &str) -> String {
        if self.soc.p(id).made() {
            return "You cannot. You run on a cell.".into();
        }
        let k = tools::thing(what);
        let food = |s: &Stack| matches!(s.def().kind, What::Food { .. }) && !s.drained();
        let Some(i) = self.soc.p(id).bag.find(|s| food(s) && k.is_none_or(|k| s.id == k)).or_else(|| self.soc.p(id).bag.find(food).filter(|_| k.is_none())) else { return format!("You have no {} on you.", if what.is_empty() { "food" } else { what }) };
        if self.soc.p(id).bag.slots[i].as_ref().is_some_and(|s| !self.may_have(id, s.id)) {
            return "You are too young for that.".into();
        }
        let q = self.soc.p_mut(id);
        let Some(s) = q.bag.slots[i].clone() else { return "You have nothing on you.".into() };
        let What::Food { food, water, wake, drunk } = s.def().kind else { return "You cannot eat that.".into() };
        (q.need.food, q.need.water, q.need.sleep) = ((q.need.food + food).min(1.0), (q.need.water + water).min(1.0), (q.need.sleep + wake * 0.4).clamp(0.0, 1.0));
        let k = q.pheno().med.alcohol;
        q.body.drunk = (q.body.drunk + drunk * k).clamp(0.0, 1.0);
        q.mood.joy = (q.mood.joy + 0.05).min(1.0);
        q.bag.take(s.id, 1);
        let name = item::def(s.id).name;
        if let Some(l) = self.get_mut(id) {
            l.hold[1] = s.id;
            l.plan.push_front(Step::Hold { right: 0, left: 0 });
            l.plan.push_front(Step::Do { act: if water > food { Act::Drink } else { Act::Eat }, secs: 4.0, at: None });
            l.t = 0.0;
            let at = l.pos;
            self.events.push(crate::life::stage::Event::Sound { name: if water > food { "drink" } else { "eat" }, at: at + Vec3::Y * 1.5, loud: 0.3 });
        }
        format!("You {} the {name}.", if water > food { "drink" } else { "eat" })
    }
    fn puts_on_a_coat(&mut self, id: Id, what: &str, off: bool) -> String {
        use crate::body::wardrobe::Slot;
        let grown = self.soc.p(id).adult(&self.soc.clock);
        let t = what.trim().to_lowercase();
        let fits = |n: &str| t.is_empty() || n.contains(&t) || t.contains(n) || super::past::roots(n).iter().any(|r| super::past::roots(&t).contains(r));
        if off {
            // (only what one takes off in company: a coat, a hat, gloves, a scarf)
            let slot = self.soc.p(id).wear.items.iter().find(|g| matches!(g.slot(), Slot::Jacket | Slot::Hat | Slot::Hands | Slot::Neck) && fits(&g.def().name.to_lowercase())).map(|g| (g.slot(), g.def().name));
            let Some((slot, name)) = slot else { return "You have nothing on that you could take off here.".into() };
            let Some(g) = self.soc.p_mut(id).wear.take(slot) else { return "You have no such thing on.".into() };
            if self.soc.p_mut(id).bag.add(Stack::garment(g.clone())).is_some() {
                self.soc.p_mut(id).wear.put(g);
                return "You have nowhere to put it.".into();
            }
            self.looks_otherwise(id);
            return format!("You take off the {name}.");
        }
        let k = self.soc.p(id).bag.find(|s| s.wear.as_ref().is_some_and(|g| fits(&g.def().name.to_lowercase())));
        let Some(k) = k else { return format!("You have no {} to put on.", if t.is_empty() { "garment" } else { what }) };
        let Some(g) = self.soc.p(id).bag.slots[k].as_ref().and_then(|s| s.wear.clone()) else { return "You have no such thing.".into() };
        if !grown && !g.def().for_minors() {
            return "That is not for somebody of your age.".into();
        }
        if !self.soc.may_wear(id, &g) {
            return "It would not go on you.".into();
        }
        self.soc.p_mut(id).bag.slots[k] = None;
        let name = g.def().name;
        if let Some(old) = self.soc.p_mut(id).wear.put(g) {
            let _ = self.soc.p_mut(id).bag.add(Stack::garment(old));
        }
        self.looks_otherwise(id);
        format!("You put on the {name}.")
    }
    /// They have something else on by their own choice: it shows, and nobody has done it to them.
    fn looks_otherwise(&mut self, id: Id) {
        let q = self.soc.p_mut(id);
        q.dressed = q.outfit_key();
        let k = q.look_key();
        if let Some(a) = self.get_mut(id) {
            a.look_key = k;
        }
    }
    fn picks_up(&mut self, id: Id, what: &str) -> String {
        let Some(a) = self.get(id) else { return "There is nothing lying here.".into() };
        let (me, hands) = (a.pos, a.hands);
        if hands == 0 {
            return "You have no hand to pick it up with.".into();
        }
        let k = tools::thing(what);
        let grown = self.soc.p(id).adult(&self.soc.clock);
        let near = self.things.iter().filter(|t| (t.pos - me).length() < 6.0 && t.stack.lump.is_none() && !t.stack.locked() && (what.is_empty() || Some(t.stack.id) == k || t.stack.name().to_lowercase().contains(&what.to_lowercase()))).filter(|t| grown || !matches!(t.stack.def().kind, What::Weapon(_) | What::Ammo)).min_by(|a, b| (a.pos - me).length().total_cmp(&(b.pos - me).length())).map(|t| (t.stack.id, t.pos, t.stack.name()));
        let Some((item, at, name)) = near else { return format!("There is no {} lying here.", if what.is_empty() { "such thing" } else { what }) };
        let l = self.get_mut(id).expect("just seen");
        l.plan.push_front(Step::Fetch { item, at });
        l.plan.push_front(Step::Go { to: at, ok: 1.1, pace: crate::life::live::Pace::Walk });
        l.t = 0.0;
        format!("You go and pick up the {}.", name.trim_start_matches("the "))
    }
    fn puts_down(&mut self, id: Id, what: &str, n: u16) -> String {
        let Some(k) = tools::thing(what) else { return format!("There is no such thing as \"{what}\".") };
        let Some((at, yaw)) = self.get(id).map(|a| (a.pos, a.yaw)) else { return "You cannot put anything down here.".into() };
        let mut v = self.soc.p_mut(id).bag.pull(k, n);
        if v.is_empty() {
            return format!("You have no {} on you.", item::def(k).name);
        }
        let said = v[0].said();
        for s in v.drain(..) {
            self.drop_at(Stack { owner: 0, ..s }, at + dir_of(yaw) * 0.6 + Vec3::Y * 0.6, Vec3::ZERO);
        }
        if let Some(l) = self.get_mut(id) {
            l.play(Act::PickUp, 1.0);
        }
        format!("You put {said} down.")
    }
}
/// What a resolution is about.
fn lean(t: &str) -> Option<Goal> {
    Some(match t.trim().to_lowercase().as_str() {
        "go out" => Goal::Drinkup, "drink" => Goal::Drinkup, "have fun" => Goal::Fun, "eat" => Goal::Eat, "work" => Goal::Work, "talk" => Goal::Chat, "read" => Goal::Read, "pray" => Goal::Worship, "visit" => Goal::Visit, "shop" => Goal::Shop, "stroll" => Goal::Stroll, "rest" => Goal::Rest, "steal" => Goal::Steal,
        "explore" => Goal::Explore, "gather" => Goal::Forage, "court" => Goal::Court, "be alone" => Goal::Solitude, "hide" => Goal::Hide, "sleep" => Goal::Sleep,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(n: &str, a: Value) -> Call {
        Call { id: "x".into(), name: n.into(), args: a }
    }
    /// A call that is nearly right was meant rightly.
    #[test]
    fn nearly_right_is_right() {
        let kit: Vec<&'static Tool> = tools::ALL.iter().chain(OWN).copied().collect();
        for (from, args, to, key, want) in [
            ("Speak", json!({ "name": "Toma", "message": "Good evening." }), "say", "text", json!("Good evening.")),
            ("say", json!({ "to": "Toma", "words": "Hello" }), "say", "person", json!("Toma")),
            ("walk_to", json!({ "destination": "home", "action": "eat", "reason": "hungry" }), "go", "place", json!("home")),
            ("pay", json!({ "recipient": "Harl", "amount": "12 coins", "reason": "for the roof" }), "pay", "coins", json!(12.0)),
            ("pay", json!({ "person": "Harl", "coins": "twelve", "why": "x" }), "pay", "coins", json!(12.0)),
            ("functions.make_plan", json!({ "goal": "a new roof", "reason": "it drips", "steps": "1. Ask Toma about it\n2. Buy planks" }), "make_plan", "steps", json!(["Ask Toma about it", "Buy planks"])),
            ("make_plan", json!({ "want": "a roof", "why": "rain", "steps": [{ "step": 1, "action": "Ask Toma about the roof" }, { "step": 2, "action": "Buy the planks" }] }), "make_plan", "steps", json!(["Ask Toma about the roof", "Buy the planks"])),
            ("step_done", json!({ "success": "true", "result": "He said yes." }), "step_done", "done", json!(true)),
            ("step_done", json!({ "done": "no", "came": "He was not there." }), "step_done", "done", json!(false)),
            ("feel", json!({ "emotion": "Angry", "intensity": "0.7" }), "feel", "strength", json!(0.7)),
            ("remember", json!("The roof drips"), "remember", "text", json!("The roof drips")),
            ("say", json!({ "arguments": { "person": "Toma", "text": "Hm." } }), "say", "text", json!("Hm.")),
            ("go", json!({ "what": "sleeping", "why": "tired" }), "go", "what", json!("sleep")),
        ] {
            let mut c = call(from, args.clone());
            mend(&mut c, &kit);
            assert_eq!((c.name.as_str(), &c.args[key]), (to, &want), "{from} {args}");
        }
        // and what was right stays as it was
        let mut c = call("offer", json!({ "person": "Mira", "side": "sell", "item": "bread", "count": 2, "coins": 3 }));
        let was = c.clone();
        mend(&mut c, &kit);
        assert_eq!(c, was);
    }

    #[test]
    fn the_world_says_no_in_many_words() {
        for t in ["There is nobody called \"Bob\" that you know of.", "Harl shakes their head.", "They are not close enough to hand anything to.", "You do not have the money.", "The board is bare.", "Juno will not."] {
            assert!(!came_off(t), "{t}");
        }
        for t in ["You say it.", "It goes up on the board as #12, with 9 coins put by.", "You hand over a loaf of bread.", "The papers are Harl's now."] {
            assert!(came_off(t), "{t}");
        }
    }
}
