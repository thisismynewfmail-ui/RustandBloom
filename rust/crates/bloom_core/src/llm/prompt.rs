//! What a mind is told before it is asked anything: who it is, where it stands, what it
//! remembers that bears on the moment.

use crate::civ::history::Kind as Size;
use crate::civ::style::PEOPLES;
use crate::life::folk;
use crate::life::live::React;
use crate::life::person::{Id, *};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::life::talk::compass;
use glam::Vec3;

/// How each people talks.
const VOICE: [&str; 10] = [
    "Plain country speech, warm and unhurried; bread, weather and neighbours get into everything you say.",
    "Polished and courteous, a little theatrical; titles and good manners matter to you even when you are furious.",
    "Quick, casual, ironic city talk; you mention trams, shifts and rent, and you do not finish every sentence.",
    "Clipped street talk under neon: dry, wary, darkly funny; you never explain more than you have to.",
    "Blunt, formal and dry as bone; you wear gloom with pride and call things by their names.",
    "Quiet, exact and indirect; you say hard things by way of snow, seasons and silences.",
    "Loud and hearty, full of stone, beer, debts and mining oaths; you laugh at danger because it is always there.",
    "Sailors' talk: tall stories, superstition, tides and ropes; you swear by the sea and never whistle indoors.",
    "Measured and ceremonial; you speak in proverbs of sand, sun and ancestors, and you do not raise your voice.",
    "Flat and careful, like somebody who has been numbered; you count things under your breath.",
];

const WORLD: &str = "The year is 612. Nine peoples share this land, and none of them remembers how it came to be here. People bake, marry, quarrel and die in towns ringed by walls and bells. Some nights machines come out of the dark, half rust and half flesh; they count people, and they take some of them away. Most would rather not talk about it.";

fn word(v: f32, w: [&'static str; 5]) -> &'static str {
    w[((v.clamp(0.0, 0.999)) * 5.0) as usize]
}

/// How one person feels about another, in a phrase.
pub fn feeling(t: &Tie) -> String {
    let mut v = vec![];
    v.push(match t.like { x if x > 0.6 => "dear to you", x if x > 0.25 => "you like them", x if x > -0.15 => "neither friend nor enemy", x if x > -0.5 => "you dislike them", _ => "you hate them" });
    if t.love > 0.3 { v.push("you are in love with them") }
    if t.trust < -0.25 { v.push("you do not trust them") } else if t.trust > 0.5 { v.push("you trust them") }
    if t.fear > 0.35 { v.push("you are afraid of them") }
    v.join(", ")
}
pub fn kin(k: Kin) -> &'static str {
    match k { Kin::Parent => "parent", Kin::Child => "child", Kin::Sibling => "sibling", Kin::Spouse => "spouse", Kin::Sweetheart => "sweetheart", Kin::Ex => "former love", Kin::Friend => "friend", Kin::Rival => "rival", Kin::Boss => "employer", Kin::Colleague => "colleague", Kin::None => "acquaintance" }
}

/// What to call somebody, by whoever is thinking of them.
pub fn called(s: &Society, by: Id, who: Id) -> String {
    let q = s.p(who);
    let known = s.p(by).tie(who).is_some_and(|t| t.known > 0.06 || t.kin != Kin::None);
    match (known, who) {
        (true, PLAYER) => format!("{} (the traveller)", q.name()),
        (false, PLAYER) => "the traveller".into(),
        (true, _) => q.name(),
        _ => format!("{}, a {} you do not know", q.given, q.role.title()),
    }
}

/// Who somebody is, said to them.
pub fn card(s: &Society, id: Id) -> String {
    let q = s.p(id);
    let c = &s.clock;
    let town = &s.land.history.places[q.town as usize];
    let age = q.age(c);
    let who = match (q.male, age < 18.0) { (true, false) => "a man", (false, false) => "a woman", (true, true) => "a boy", (false, true) => "a girl" };
    let kind = match town.kind { Size::Capital => "great city", Size::Town => "town", Size::Works => "holding pen", _ => "village" };
    let mut o = format!("{WORLD}\n\nYou are {}, {who} of {}, {} in {}, a {kind} of {}.", q.name(), age as i32, if q.role == Role::None { "out of work".into() } else { format!("a {}", q.role.title()) }, town.name, PEOPLES[(q.culture as usize).min(8)]);
    if q.role == Role::Stock {
        o += " You were taken by the machines. You wear a tag in your ear and you live in a pen.";
    }
    if !q.tags.is_empty() {
        o += &format!(" By nature you are {}.", folk::traits(&q.tags));
    }
    o += &format!(" {}", VOICE[(q.culture as usize).min(9)]);
    if !q.dream.is_empty() {
        o += &format!(" You hope {}.", q.dream);
    }
    if let Some(l) = s.land.history.lore.peoples.iter().find(|l| l.culture == q.culture) {
        o += &format!(" {}", l.brief());
        if !l.sayings.is_empty() {
            o += &format!(" Among you people say: {}", l.sayings.join(" / "));
        }
    }
    if let Some(p) = q.post {
        if let Some(f) = s.lots.get(&(p.town, p.lot)) {
            let (a, b) = q.shift();
            o += &format!(" You {} {}, from {:.0}:00 to {:.0}:00.", if f.owner == id { "own and run" } else { "work at" }, f.name, a % 24.0, b % 24.0);
        }
    }
    if let Some(v) = s.fleet.of(id).iter().filter_map(|v| s.fleet.get(*v)).max_by(|a, b| a.spec().price.total_cmp(&b.spec().price)) {
        o += &format!(" You own a {}{}.", v.title(), if v.wear() > 0.35 { ", what is left of it" } else { "" });
    }
    let class = ["You have next to nothing", "Money is tight", "You get by", "You are comfortable", "You are rich"][q.class() as usize];
    o += &format!(" {class}: {:.0} coins.", q.coins);
    let mut ties: Vec<&Tie> = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive()).collect();
    ties.sort_by(|a, b| (b.like.abs() + b.love + b.known + if b.kin != Kin::None { 0.5 } else { 0.0 }).total_cmp(&(a.like.abs() + a.love + a.known + if a.kin != Kin::None { 0.5 } else { 0.0 })));
    if !ties.is_empty() {
        o += "\nPeople in your life: ";
        o += &ties.iter().take(7).map(|t| format!("{} ({}, {}{})", s.p(t.who).name(), kin(t.kin), s.p(t.who).role.title(), if t.kin == Kin::None { format!("; {}", feeling(t)) } else { String::new() })).collect::<Vec<_>>().join("; ");
        o += ".";
    }
    let taken: Vec<String> = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive() && s.p(t.who).role == Role::Stock && q.role != Role::Stock).map(|t| s.p(t.who).given.clone()).collect();
    if !taken.is_empty() {
        o += &format!(" The machines have taken {}.", folk::list(&taken));
    }
    // ---- the body
    let n = &q.need;
    let mut state = vec![];
    for (v, a, b) in [(n.food, "hungry", "starving"), (n.water, "thirsty", "parched"), (n.sleep, "tired", "dead on your feet"), (n.wash, "in need of a wash", "filthy"), (n.company, "lonely", "desperate for company"), (n.fun, "bored", "bored out of your mind"), (n.safety, "uneasy", "in fear for your life")] {
        if v < 0.15 { state.push(b.to_string()) } else if v < 0.4 { state.push(a.to_string()) }
    }
    if q.body.drunk > 0.25 { state.push("drunk".into()) }
    if q.body.ill > 0.05 { state.push(format!("ill with {}", q.body.illness)) }
    if q.expecting.is_some() { state.push("expecting a child".into()) }
    let wounds = q.body.describe();
    if !wounds.is_empty() { state.push(format!("hurt ({})", wounds.join(", "))) }
    if age >= 18.0 {
        o += &format!("\n{}", s.dress_words(id));
    }
    let mut mood: Vec<(&str, f32)> = crate::mood::Mood::NAMES.iter().map(|m| (*m, q.mood.get(m))).filter(|m| m.1 > 0.18).collect();
    mood.sort_by(|a, b| b.1.total_cmp(&a.1));
    o += &format!("\nRight now you are {}.", if state.is_empty() { "well enough".into() } else { folk::list(&state) });
    if !mood.is_empty() {
        o += &format!(" You feel {}.", folk::list(&mood.iter().take(3).map(|(m, v)| format!("{} {m}", word(*v, ["a trace of", "some", "real", "strong", "overwhelming"]))).collect::<Vec<_>>()));
    }
    let bag: Vec<String> = q.bag.iter().take(12).map(|x| crate::life::item::some(x.n, &x.name())).collect();
    if !bag.is_empty() {
        o += &format!(" You are carrying {}.", folk::list(&bag));
    }
    o
}

/// The rules every mind keeps, whatever it is asked.
pub fn rules(s: &Society, id: Id) -> String {
    let grown = s.p(id).adult(&s.clock);
    let mut o = String::from("Stay in character always. You are a person, not an assistant: you may refuse, lie, change the subject, be wrong, be rude. Know only what this person could know. Never mention being a model, prompts, tools or games. Speak like real people do: short, particular, no narration, no asterisks, no stage directions.");
    o += if grown {
        " Affection between adults may be spoken of, but nothing explicit: when it goes further, look away."
    } else {
        " You are a child. Romance is not a subject for you; anyone who raises it frightens you and you say so."
    };
    o
}

/// Where somebody is and what is round them.
pub fn scene(st: &Stage, id: Id) -> String {
    let s = &st.soc;
    let c = &s.clock;
    let q = s.p(id);
    let at: Vec3 = st.get(id).map_or(s.whereabouts(id).into(), |a| a.pos);
    let mut o = format!("It is {} on {}, {}{}.", c.clock(), c.date(), c.season_name(), if s.rain > 0.5 { ", and raining hard" } else if s.rain > 0.05 { ", with a little rain" } else if s.cold > 0.75 { ", bitterly cold" } else { "" });
    let lot = s.land.lot_at(at.x as i32, at.z as i32);
    let town = s.land.town_at(at.x as i32, at.z as i32).map(|t| s.land.history.places[t.place as usize].name.clone());
    // (and which part of it, for a town is not one place)
    let on = { let a = s.address(at.into(), 14.0); if a.is_empty() { a } else { format!(", {a}") } };
    let part = s.land.map_at(at.x as i32, at.z as i32).and_then(|t| t.ward_at(at.x as i32, at.z as i32)).map_or(String::new(), |w| format!(" Of {} one says: {}.", w.name, w.kind.says()));
    o += &match (lot.and_then(|l| s.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty()), town) {
        (Some(f), Some(t)) => if lot == q.home.map(|h| (h.town, h.lot)) { format!(" You are at home in {t}{on}.") } else { format!(" You are at {f} in {t}{on}.{part}") },
        (None, Some(t)) => format!(" You are in the streets of {t}{on}.{part}"),
        _ => " You are out in the open country.".into(),
    };
    o += &format!(" You are {}.", s.status(id));
    if let Some(v) = st.get(id).and_then(|a| a.ride).and_then(|r| s.fleet.get(r.0).map(|v| (v, r.1))) {
        let with: Vec<String> = v.0.aboard().filter(|c| c.1 != id).map(|c| if c.1 == PLAYER { "the traveller".to_string() } else { s.p(c.1).given.clone() }).collect();
        o += &format!(" You are {} a {}{}.", if v.1 == 0 { "driving" } else { "riding in" }, v.0.title(), if with.is_empty() { String::new() } else { format!(", with {}", with.join(" and ")) });
    }
    // ---- who is here
    let mut near: Vec<_> = st.near(at, 16.0).filter(|x| x.id != id).collect();
    near.sort_by(|a, b| (a.pos - at).length_squared().total_cmp(&(b.pos - at).length_squared()));
    let v: Vec<String> = near
        .iter()
        .take(9)
        .map(|x| {
            let d = (x.pos - at).length();
            let how = if d < 2.5 { "beside you" } else if d < 7.0 { "close by" } else { "a little way off" };
            if let Some(b) = st.beast(x.id) {
                return format!("a {} {how}{}", b.kind().name, if !b.alive() { ", dead" } else { "" });
            }
            let q = s.p(x.id);
            let mut w = String::new();
            if x.down { w += if q.alive() { ", lying on the ground" } else { ", dead" } }
            if x.hurt > 0.2 && !x.down { w += ", hurt" }
            if x.drawn { w += ", weapon drawn" }
            if let Some(a) = st.get(x.id) {
                match a.react { React::Fight { .. } => w += ", fighting", React::Flee { .. } => w += ", running away", React::Cower { .. } => w += ", cowering", _ => {} }
            }
            format!("{} {how}{w}", called(s, id, x.id))
        })
        .collect();
    o += &if v.is_empty() { " Nobody is near.".to_string() } else { format!(" Here with you: {}.", v.join("; ")) };
    let t = &s.towns[q.town as usize];
    if t.alarm > 0.4 {
        o += " The town is on edge; the bell has been ringing.";
    }
    o += &straits(st, id);
    if !q.plan.is_empty() {
        o += &format!("\nYou have been meaning to: {}.", q.plan.iter().take(5).map(|p| format!("{} ({})", p.goal.text(), p.why)).collect::<Vec<_>>().join("; "));
    }
    o
}

/// Whatever their own senses have told them about the spot they are in, and what they know
/// of the town: the same knowledge they act on without a model.
fn straits(st: &Stage, id: Id) -> String {
    let s = &st.soc;
    let q = s.p(id);
    let now = s.clock.t;
    let mut o = String::new();
    if let Some(p) = q.plight.as_ref().filter(|p| p.sure > 0.25) {
        let why: Vec<String> = p.signs.iter().filter(|x| x.1 > 0.15).take(5).map(|x| x.0.text().to_string()).collect();
        let by = if p.by > 0 { format!(" You believe {} is behind it.", called(s, id, p.by)) } else { String::new() };
        o += &format!("\nYou {} that you are being held against your will: {}.{by} {}", match p.sure { x if x > 0.75 => "are certain", x if x > 0.5 => "are nearly sure", _ => "have an uneasy feeling" }, if why.is_empty() { "you cannot get out".into() } else { folk::list(&why) }, match p.hope { x if x > 0.6 => "You still expect to get out.", x if x > 0.25 => "You are losing hope.", _ => "You have all but given up." });
    }
    if let Some(l) = st.leash(id) {
        o += &format!("\nThere is an iron collar locked round your neck and {} holds the chain.", if l.held { called(s, id, PLAYER) } else { "nobody".into() });
    } else if st.get(id).is_some_and(|a| a.bound != crate::life::live::Bound::Free) {
        o += "\nYour hands are bound.";
    }
    if q.crowded > 0.6 {
        o += "\nYou have had more than enough of other people for now, and want to be left alone.";
    }
    if let Some(w) = &q.word {
        o += &format!("\nYou have something urgent to tell {}: {}", if w.ring { "everybody" } else { "the watch" }, s.tell(&w.m));
    }
    let mut v: Vec<_> = q.haunts.iter().filter(|h| h.what == crate::life::recall::About::Place && h.firm(now) > 0.35 && Some((h.lot.map_or(0, |l| l.0), h.lot.map_or(0, |l| l.1))) != q.home.map(|h| (h.town, h.lot))).collect();
    v.sort_by(|a, b| b.firm(now).total_cmp(&a.firm(now)));
    let known: Vec<String> = v.iter().take(7).filter_map(|h| Some(format!("{} ({})", s.lots.get(&h.lot?)?.name, s.whereabouts_of(h, q.at)))).filter(|n| !n.starts_with(" (")).collect();
    if !known.is_empty() {
        o += &format!("\nPlaces you know well: {}.", known.join("; "));
    }
    let dread: Vec<String> = q.haunts.iter().filter(|h| h.what == crate::life::recall::About::Dread && h.firm(now) > 0.35).take(3).map(|h| s.whereabouts_of(h, q.at)).collect();
    if !dread.is_empty() {
        o += &format!(" You keep away from somewhere {}.", dread.join(", and from somewhere "));
    }
    o
}

fn stems(t: &str) -> Vec<String> {
    t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 3).map(|w| w.chars().take(6).collect()).collect()
}

/// What comes back to them: recent, weighty, or about whoever and whatever is at hand.
pub fn recall(s: &Society, id: Id, about: &[Id], words: &str, n: usize) -> Vec<String> {
    let q = s.p(id);
    let now = s.clock.t;
    let want = stems(words);
    let ago = |t: f64| {
        let d = (now - t) / crate::time::DAY;
        if d < 0.04 { "just now".into() } else if d < 0.5 { "earlier today".to_string() } else if d < 1.5 { "yesterday".into() } else if d < 40.0 { format!("{d:.0} days ago") } else {
            let years = d / s.clock.year_days() as f64;
            if years < 1.5 { format!("{:.0} months ago", d / s.clock.month as f64) } else { format!("{years:.0} years ago") }
        }
    };
    let hits = |t: &str| {
        let have = stems(t);
        want.iter().filter(|w| have.contains(w)).count() as f32 / (want.len() as f32).max(3.0)
    };
    let mut v: Vec<(f32, f64, String)> = q
        .journal
        .iter()
        .map(|m| {
            let k = m.keep(now) + if m.who.iter().any(|w| about.contains(w)) { 0.7 } else { 0.0 } + hits(&m.text) * 2.0;
            (k, m.when, format!("{}: {}", ago(m.when), m.text))
        })
        .collect();
    v.extend(q.memory.iter().map(|m| {
        let t = s.tell(m).replace(&q.name(), "you");
        let k = m.vivid(now) + if about.contains(&m.by) || about.contains(&m.to) { 0.6 } else { 0.0 } + hits(&t) * 2.0;
        (k, m.when, format!("{}: {t}{}", ago(m.when), if m.from != 0 { format!(" ({} told you)", s.p(m.from).given) } else { String::new() }))
    }));
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut told = rustc_hash::FxHashSet::default();
    v.retain(|x| told.insert(x.2.clone()));
    v.truncate(n);
    // told in the order it happened
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v.into_iter().map(|x| x.2).collect()
}

/// Where another place lies from here, for people who have only roads to go by.
pub fn direction(s: &Society, from: u16, to: u16) -> String {
    let (a, b) = (&s.land.history.places[from as usize], &s.land.history.places[to as usize]);
    format!("{} of here", compass(b.x - a.x, b.z - a.z))
}
