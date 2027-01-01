//! What a mind is told before it is asked anything: who it is, where it stands, what it
//! remembers that bears on the moment, and what anybody knows who lives there (`known`).
//!
//! It comes in pieces, each with how soon one could do without it (`Brief`), because no model holds everything: with little
//! room somebody forgets what bread costs before they forget who they are, and never the rules.

use super::{clockwork, iron};
use crate::civ::history::Kind as Size;
use crate::civ::style::PEOPLES;
use crate::life::clockwork::{perch, Perch};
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

/// The same, for those who were here before (`civ::fallen`).
const ELDERS: &str = "Your people have kept it swept since before there were years, for whoever built it, who said that they would come back. Every house has one thing to look after. There is a chair over at every table. Nobody has ever gone out by the gate, and until now nobody has ever come in.";
pub(super) const WORLD: &str = "Nine peoples share this land, and none of them remembers how it came to be here. People bake, marry, quarrel and die in towns ringed by walls and bells. Some nights machines come out of the dark, half rust and half flesh; they count people, and they take some of them away. Most would rather not talk about it.";

/// What somebody is told, in pieces: how soon each can be done without (0 never), and what it says, with the space before it.
#[derive(Clone, Debug, Default)]
pub struct Brief(pub Vec<(u8, String)>);
impl Brief {
    pub fn say(&mut self, k: u8, t: impl Into<String>) {
        let t = t.into();
        if !t.trim().is_empty() {
            self.0.push((k, t));
        }
    }
    pub fn len(&self) -> usize {
        self.0.iter().map(|x| x.1.len()).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn whole(&self) -> String {
        self.0.iter().map(|x| x.1.as_str()).collect::<String>().trim().to_string()
    }
    /// As much of it as there is room for. The least needful goes first, and of those the longest; what can never be done
    /// without is said even if there is none.
    pub fn fit(mut self, room: usize) -> String {
        while self.len() > room {
            let Some(i) = (0..self.0.len()).filter(|i| self.0[*i].0 > 0).max_by_key(|i| (self.0[*i].0, self.0[*i].1.len())) else { break };
            self.0.remove(i);
        }
        self.whole()
    }
}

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
    if let Some(n) = clockwork::called(s, who, known).filter(|_| who != PLAYER) {
        return n;
    }
    match (known, who) {
        (true, PLAYER) => format!("{} (the traveller)", q.name()),
        (false, PLAYER) => "the traveller".into(),
        (true, _) => q.name(),
        _ => format!("{}, a {} you do not know", q.given, q.role.title()),
    }
}

/// Who somebody is, said to them.
pub fn card(s: &Society, id: Id) -> String {
    let mut o = Brief::default();
    who(s, id, &mut o);
    o.whole()
}
pub fn who(s: &Society, id: Id, o: &mut Brief) {
    let q = s.p(id);
    if q.made() {
        return clockwork::who(s, id, o);
    }
    let c = &s.clock;
    let town = &s.land.history.places[q.says_from(&s.people) as usize];
    let age = q.age(c);
    let sort = match (q.male, age < 18.0) { (true, false) => "a man", (false, false) => "a woman", (true, true) => "a boy", (false, true) => "a girl" };
    let kind = match town.kind { Size::Capital => "great city", Size::Town => "town", Size::Works => "holding pen", Size::Nest => "nest of things that are not people", _ => "village" };
    let work = if q.role == Role::None { "out of work".into() } else { crate::civ::phrase::an(q.role.title()) };
    if q.elder {
        // (they know nothing of nine peoples, nor what year it is)
        o.say(0, format!("You are {}, {sort} of {}, {work} in {}: a city of black stone, older than years, in a wild where nobody goes. No one outside knows that anybody lives in it. {ELDERS}", q.name(), age as i32, town.name));
    } else {
        o.say(3, format!("The year is {}. {WORLD}\n\n", c.year()));
        o.say(0, format!("You are {}, {sort} of {}, {work} in {}, a {kind} of {}.", q.name(), age as i32, town.name, PEOPLES[(q.culture as usize).min(8)]));
    }
    if q.role == Role::Stock {
        o.say(0, " You were taken by the machines. You wear a tag in your ear and you live in a pen.");
    }
    if !q.tags.is_empty() {
        o.say(1, format!(" By nature you are {}.", folk::traits(&q.tags)));
    }
    o.say(2, format!(" {}", if q.elder { "You speak slowly and in whole sentences, as if somebody were writing it down; you are never surprised aloud." } else { VOICE[(q.culture as usize).min(9)] }));
    if !q.dream.is_empty() {
        o.say(4, format!(" You hope {}.", q.dream));
    }
    if let Some(l) = s.land.history.lore.peoples.iter().find(|l| l.culture == q.culture && !q.elder) {
        o.say(4, format!(" {}", l.brief()));
        if !l.sayings.is_empty() {
            o.say(6, format!(" Among you people say: {}", l.sayings.join(" / ")));
        }
    }
    if let Some(p) = q.post {
        if let Some(f) = s.lots.get(&(p.town, p.lot)) {
            let (a, b) = q.shift();
            o.say(3, format!(" You {} {}, from {:.0}:00 to {:.0}:00.", if f.owner == id { "own and run" } else { "work at" }, f.name, a % 24.0, b % 24.0));
        }
    }
    if let Some(v) = s.fleet.of(id).iter().filter_map(|v| s.fleet.get(*v)).max_by(|a, b| a.spec().price.total_cmp(&b.spec().price)) {
        o.say(6, format!(" You own a {}{}.", v.title(), if v.wear() > 0.35 { ", what is left of it" } else { "" }));
    }
    let class = ["You have next to nothing", "Money is tight", "You get by", "You are comfortable", "You are rich"][q.class() as usize];
    o.say(4, format!(" {class}: {:.0} coins.", q.coins));
    // (those who were made are told of by themselves: nobody who was born falls off the end of the list for one of them, and whoever reads
    // it knows which of them were built, and whose they are)
    let (mut tin, mut ties): (Vec<&Tie>, Vec<&Tie>) = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive()).partition(|t| s.p(t.who).made());
    ties.sort_by(|a, b| (b.like.abs() + b.love + b.known + if b.kin != Kin::None { 0.5 } else { 0.0 }).total_cmp(&(a.like.abs() + a.love + a.known + if a.kin != Kin::None { 0.5 } else { 0.0 })));
    let line = |v: &[&Tie]| v.iter().map(|t| format!("{} ({}, {}{})", s.p(t.who).name(), kin(t.kin), s.p(t.who).role.title(), if t.kin == Kin::None { format!("; {}", feeling(t)) } else { String::new() })).collect::<Vec<_>>().join("; ");
    if !ties.is_empty() {
        o.say(2, format!("\nPeople in your life: {}.", line(&ties[..ties.len().min(4)])));
        o.say(5, format!(" And: {}.", line(ties.get(4..ties.len().min(8)).unwrap_or(&[]))).replace(" And: .", ""));
    }
    if !tin.is_empty() {
        let own = |t: &Tie| s.p(t.who).droid.as_ref().is_some_and(|d| d.owner == id);
        let near = |t: &Tie| own(t) as u8 as f32 * 9.0 + t.like.abs() + t.known;
        tin.sort_by(|a, b| near(b).total_cmp(&near(a)));
        let v: Vec<String> = tin.iter().take(4).map(|t| {
            let w = s.p(t.who);
            format!("{} ({}{}{}; {})", w.name(), crate::civ::phrase::an(w.sort()), if w.role == Role::None { String::new() } else { format!(", {}", w.role.title()) }, if own(t) { ", yours, and you have the papers" } else { "" }, feeling(t))
        }).collect();
        o.say(2, format!("\nAndroids that you know: {}.", v.join("; ")));
    }
    let gone: Vec<Id> = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive() && s.p(t.who).role == Role::Stock && q.role != Role::Stock).map(|t| t.who).collect();
    for w in gone.iter().filter(|w| s.nest_of(**w).is_some()).take(3) { o.say(1, format!(" {}", s.who_has_them(id, *w))); }
    let taken: Vec<String> = gone.iter().filter(|w| s.nest_of(**w).is_none()).map(|w| s.p(*w).given.clone()).collect();
    if !taken.is_empty() {
        o.say(1, format!(" The machines have taken {}.", folk::list(&taken)));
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
        o.say(2, format!("\n{}", s.dress_words(id)));
    }
    let mut mood: Vec<(&str, f32)> = crate::mood::Mood::NAMES.iter().map(|m| (*m, q.mood.get(m))).filter(|m| m.1 > 0.18).collect();
    mood.sort_by(|a, b| b.1.total_cmp(&a.1));
    o.say(1, format!("\nRight now you are {}.", if state.is_empty() { "well enough".into() } else { folk::list(&state) }));
    if !mood.is_empty() {
        o.say(1, format!(" You feel {}.", folk::list(&mood.iter().take(3).map(|(m, v)| format!("{} {m}", word(*v, ["a trace of", "some", "real", "strong", "overwhelming"]))).collect::<Vec<_>>())));
    }
    let wear: Vec<String> = q.wear.items.iter().filter(|g| !q.wear.off.contains(&g.slot())).take(9).map(|g| g.label()).collect();
    if age < 18.0 && !wear.is_empty() {
        o.say(3, format!(" You have on {}.", folk::list(&wear)));
    }
    let bag: Vec<String> = q.bag.iter().take(12).map(|x| x.said()).collect();
    if !bag.is_empty() {
        o.say(5, format!(" You are carrying {}.", folk::list(&bag)));
    }
    o.say(4, iron::schooled(s, id));
}

/// The rules every mind keeps, whatever it is asked.
pub fn rules(s: &Society, id: Id) -> String {
    if s.p(id).made() {
        return clockwork::rules();
    }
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
    let mut o = Brief::default();
    here(st, id, &mut o);
    o.whole()
}
pub fn here(st: &Stage, id: Id, out: &mut Brief) {
    let s = &st.soc;
    let c = &s.clock;
    let q = s.p(id);
    let at: Vec3 = st.get(id).map_or(s.whereabouts(id).into(), |a| a.pos);
    let mut o = format!("\n\nIt is {} on {}, {}{}.", c.clock(), c.date(), c.season_name(), if s.choke > 0.35 { ", and the air is thick with dust" } else if s.rain > 0.5 { ", and raining hard" } else if s.rain > 0.05 { ", with a little rain" } else if s.cold > 0.75 { ", bitterly cold" } else { "" });
    let lot = s.land.lot_at(at.x as i32, at.z as i32);
    let town = s.land.town_at(at.x as i32, at.z as i32).map(|t| s.land.history.places[t.place as usize].name.clone());
    // (and which part of it, for a town is not one place)
    let on = { let a = s.address(at.into(), 14.0); if a.is_empty() { a } else { format!(", {a}") } };
    o += &match (lot.and_then(|l| s.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty()), town) {
        (Some(f), Some(t)) => if lot == q.home.map(|h| (h.town, h.lot)) { format!(" You are at home in {t}{on}.") } else { format!(" You are at {f} in {t}{on}.") },
        (None, Some(t)) => format!(" You are in the streets of {t}{on}."),
        _ => " You are out in the open country.".into(),
    };
    out.say(0, o);
    out.say(0, clockwork::spot(st, id));
    let dark = matches!(perch(q), Perch::Bag(_));
    if let Some(w) = s.land.map_at(at.x as i32, at.z as i32).and_then(|t| t.ward_at(at.x as i32, at.z as i32)) {
        out.say(3, format!(" Of {} one says: {}{}.", w.name, w.kind.says(), if w.quarter.is_empty() || w.quarter == w.name { String::new() } else { format!("; it is part of {}", w.quarter) }));
    }
    let mut o = if q.put() { String::new() } else { format!(" You are {}.", s.status(id)) };
    if let Some(v) = st.get(id).and_then(|a| a.ride).and_then(|r| s.fleet.get(r.0).map(|v| (v, r.1))) {
        let with: Vec<String> = v.0.aboard().filter(|c| c.1 != id).map(|c| if c.1 == PLAYER { "the traveller".to_string() } else { s.p(c.1).given.clone() }).collect();
        o += &format!(" You are {} a {}{}.", if v.1 == 0 { "driving" } else { "riding in" }, v.0.title(), if with.is_empty() { String::new() } else { format!(", with {}", with.join(" and ")) });
    }
    out.say(1, o);
    // ---- who is here
    let mut near: Vec<_> = st.near(at, 16.0).filter(|x| x.id != id && !dark).collect();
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
            if q.made() && q.alive() { w += &clockwork::seen(s, x.id) } else if x.down { w += if q.alive() { ", lying on the ground" } else { ", dead" } }
            if x.hurt > 0.2 && !x.down { w += ", hurt" }
            w += &iron::on(st, id, x, d < 7.0);
            if let Some(a) = st.get(x.id) {
                match a.react { React::Fight { .. } => w += ", fighting", React::Flee { .. } => w += ", running away", React::Cower { .. } => w += ", cowering", _ => {} }
            }
            format!("{} {how}{w}", called(s, id, x.id))
        })
        .collect();
    out.say(1, if dark { " You make out voices, and no faces.".to_string() } else if v.is_empty() { " Nobody is near.".to_string() } else { format!(" Here with you: {}.", v.join("; ")) });
    // (and what they make of it, if one of them was built and they were not)
    if let Some(x) = near.iter().find(|x| (x.pos - at).length() < 7.0 && !crate::life::beast::is_beast(x.id) && s.p(x.id).made()).filter(|_| !q.made()) {
        out.say(2, clockwork::view(s, id, x.id));
    }
    // (and what they have been through with whoever of them is here, or cannot get out of their head)
    clockwork::between(s, id, &near.iter().filter(|x| !crate::life::beast::is_beast(x.id)).map(|x| x.id).collect::<Vec<_>>(), out);
    let t = &s.towns[q.town as usize];
    if t.alarm > 0.4 {
        out.say(1, " The town is on edge; the bell has been ringing.");
    }
    out.say(1, iron::beset(st, id));
    straits(st, id, out);
    if !q.plan.is_empty() {
        out.say(2, format!("\nYou have been meaning to: {}.", q.plan.iter().take(5).map(|p| format!("{} ({})", p.goal.text(), p.why)).collect::<Vec<_>>().join("; ")));
    }
}

/// What anybody knows who lives there, without having to be told: what is being built and why, what those who went to look have
/// brought home, who is away, what bread costs, how their own people are, what has happened, and what is told of the place.
pub fn known(st: &Stage, id: Id, o: &mut Brief) {
    let s = &st.soc;
    let q = s.p(id);
    let now = s.clock.t;
    let ti = q.town as usize;
    let t = &s.towns[ti];
    if q.role == Role::Stock || s.land.towns[ti].culture >= 9 || q.age(&s.clock) < 5.0 {
        return;
    }
    let h = &s.land.history;
    let days = |t: f64| ((now - t) / crate::time::DAY).max(0.0);
    let since = |t: f64| match days(t) { d if d < 1.0 => "today".to_string(), d if d < 2.0 => "yesterday".into(), d => format!("{d:.0} days ago") };
    // ---- their own people, and where those are
    let mut kin_: Vec<&Tie> = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive() && matches!(t.kin, Kin::Spouse | Kin::Child | Kin::Parent | Kin::Sibling | Kin::Sweetheart)).collect();
    kin_.sort_by_key(|t| match t.kin { Kin::Spouse | Kin::Sweetheart => 0, Kin::Child => 1, Kin::Parent => 2, _ => 3 });
    let fam: Vec<String> = kin_.iter().take(5).map(|t| {
        let x = s.p(t.who);
        let ill = if x.body.ill > 0.05 { format!(", and ill with {}", x.body.illness) } else if x.body.plight() > 0.15 { ", and hurt".into() } else { String::new() };
        let far = if x.town != q.town { format!(", lives in {}", h.places[x.says_from(&s.people) as usize].name) } else { format!(", {}", s.status(t.who)) };
        format!("your {}, {}, {}{far}{ill}", kin(t.kin), x.given, if x.made() { crate::civ::phrase::an(x.sort()) } else { (x.age(&s.clock) as i32).to_string() })
    }).collect();
    if !fam.is_empty() {
        o.say(2, format!("\nYour family: {}.", fam.join("; ")));
    }
    o.say(3, clockwork::household(st, id));
    // ---- what day it is going to be
    if let Some((k, f)) = (0..7).find_map(|k| Some((k, s.feast_at(q.town, (s.clock.day() as f64 + k as f64 + 0.5) * crate::time::DAY)?))) {
        o.say(3, format!("\n{} it is {}. What one says of it: {}", match k { 0 => "Today".to_string(), 1 => "Tomorrow".into(), k => format!("In {k} days") }, f.name, f.says));
    }
    // ---- what is going up, and why
    let sites: Vec<String> = t.sites.iter().take(3).map(|x| {
        let a = crate::civ::arch::title(s.drawn((q.town, x.lot)), s.land.towns[ti].culture);
        let short = x.short.first().map_or(String::new(), |k| format!(", and waiting for {}", k.what.text()));
        format!("{} ({:.0} parts in a hundred done{short}{})", crate::civ::arch::some(a), x.done * 100.0, if x.why.is_empty() { String::new() } else { format!("; because {}", x.why) })
    }).collect();
    if !sites.is_empty() {
        o.say(3, format!("\nBeing built in {}: {}.", h.places[ti].name, sites.join("; ")));
    }
    // ---- those who are out there, and what they have brought home
    let out: Vec<String> = s.treks.iter().filter(|k| k.home == q.town).take(3).map(|k| format!("{} went out {}, {}", folk::list(&k.who.iter().take(3).map(|i| s.p(*i).given.clone()).collect::<Vec<_>>()), k.aim.text(s), since(k.since)))
        .chain(s.parties.iter().filter(|p| p.from == q.town).take(2).map(|p| format!("{} and {} others have left to begin a village, {}", s.p(p.lead).given, p.who.len().saturating_sub(1), p.name)))
        .collect();
    if !out.is_empty() {
        o.say(3, format!("\nAway from home: {}.", out.join("; ")));
    }
    let finds: Vec<String> = t.finds.iter().rev().filter(|f| days(f.t) < 40.0).take(3).map(|f| format!("{}, {} of here{}", f.what, compass(f.at[0] - h.places[ti].x, f.at[2] - h.places[ti].z), if f.by > PLAYER { format!(" ({} found it)", s.p(f.by).given) } else { String::new() })).collect();
    if !finds.is_empty() {
        o.say(4, format!("\nWhat the explorers have found: {}.", finds.join("; ")));
    }
    // ---- what it costs
    let m = &t.market;
    let mut dear: Vec<(f32, u16, f32)> = m.goods.iter().filter(|(i, g)| g.want > 0.5 && crate::life::item::def(**i).value > 0.4).map(|(i, g)| (g.price / crate::life::item::def(*i).value, *i, g.price)).collect();
    dear.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut prices: Vec<String> = crate::life::item::by_name("loaf of bread").and_then(|b| m.goods.get(&b)).map(|g| format!("a loaf is {:.1} coins", g.price)).into_iter().collect();
    if let (Some(a), Some(b)) = (dear.first(), dear.last().filter(|_| dear.len() > 1)) {
        prices.push(format!("{} is dear at {:.1}", crate::life::item::def(a.1).name, a.2));
        prices.push(format!("{} is cheap at {:.1}", crate::life::item::def(b.1).name, b.2));
    }
    if !prices.is_empty() {
        o.say(4, format!("\nPrices: {}.", prices.join("; ")));
    }
    // ---- what has happened
    let news: Vec<String> = t.news.iter().rev().filter(|n| days(n.t) < 12.0 && n.by != id && n.to != id).take(3).map(|n| format!("{}: {}", since(n.t), n.text.trim_end_matches('.'))).collect();
    if !news.is_empty() {
        o.say(4, format!("\nTown news. {}.", news.join(". ")));
    }
    // ---- a letter on their mind
    if let Some(l) = s.leaves.iter().rev().find(|l| l.to == id && matches!(l.spot, crate::life::post::Spot::With(w) if w == id)) {
        let text: String = l.page.text.lines().filter(|x| x.len() > 40).take(1).collect::<String>().chars().take(170).collect();
        o.say(4, format!("\nYou have a letter in your pocket{}: \"{text}\"", if l.page.by > 0 { format!(" from {}", s.name(l.page.by)) } else { String::new() }));
    }
    // ---- and what is told of the place, not all of it by everybody
    let r = crate::rng::hash(s.seed, &[id as i64, 0x7E11]);
    let l = &h.lore;
    let mut past: Vec<&str> = l.founding(q.town).into_iter().collect();
    past.extend(l.bonds_of(q.town).map(|b| b.text.as_str()));
    past.extend(l.souls_of(q.town).map(|x| x.text.as_str()));
    past.extend(l.legends_of(q.town));
    // (what is a secret everywhere else is what they were told as children)
    past.extend(l.secret_of(q.town).filter(|_| h.places[ti].kept()).map(|k| k.truth.as_str()));
    if !past.is_empty() {
        let n = past.len();
        let some: Vec<&str> = (0..n.min(3)).map(|k| past[(r as usize).wrapping_add(k * 7 + k) % n]).collect::<Vec<_>>();
        let mut told = vec![];
        for x in some {
            if !told.contains(&x) { told.push(x) }
        }
        o.say(5, format!("\nWhat is told of {}: {}", h.places[ti].name, told.join(" ")));
    }
}

/// What somebody looks like to anybody who looks: the clothes, from the outside.
pub fn looks(s: &Society, id: Id) -> String {
    use crate::body::wardrobe::Slot;
    let q = s.p(id);
    let v: Vec<String> = [Slot::Hat, Slot::Jacket, Slot::OuterTop, Slot::OuterBottom, Slot::FeetOuter].iter().filter_map(|k| q.wear.get(*k)).map(|g| g.label()).collect();
    if v.is_empty() { String::new() } else { format!(" They have on {}.", folk::list(&v)) }
}

/// Whatever their own senses have told them about the spot they are in, and what they know
/// of the town: the same knowledge they act on without a model.
fn straits(st: &Stage, id: Id, out: &mut Brief) {
    let s = &st.soc;
    let q = s.p(id);
    let now = s.clock.t;
    let mut o = String::new();
    if let Some(t) = crate::life::nest::words::what_it_is(s, id) { o += &t; }
    if let Some(t) = s.was_in_a_nest(id).filter(|_| q.fast.is_none() && !q.hatched()) {
        let days = ((now - t) / crate::time::DAY).max(0.0) as i32;
        o += &format!("\nSome {} ago you were carried off by things that wear men's faces, and kept under the ground, and you got out of it. You do not talk of it easily. You know what to look for: no breath in the cold, no blinking, a cold hand.", if days < 2 { "day".to_string() } else { format!("{days} days") });
    }
    if let Some(p) = q.plight.as_ref().filter(|p| p.sure > 0.25) {
        let why: Vec<String> = p.signs.iter().filter(|x| x.1 > 0.15).take(5).map(|x| x.0.text().to_string()).collect();
        let by = if p.by > 0 { format!(" You believe {} is behind it.", called(s, id, p.by)) } else { String::new() };
        o += &format!("\nYou {} that you are being held against your will: {}.{by} {}", match p.sure { x if x > 0.75 => "are certain", x if x > 0.5 => "are nearly sure", _ => "have an uneasy feeling" }, if why.is_empty() { "you cannot get out".into() } else { folk::list(&why) }, match p.hope { x if x > 0.6 => "You still expect to get out.", x if x > 0.25 => "You are losing hope.", _ => "You have all but given up." });
    }
    if let Some(l) = st.leash(id) {
        o += &format!("\nThere is an iron collar locked round your neck and {} holds the chain.", if l.held { called(s, id, PLAYER) } else { "nobody".into() });
    } else if let Some(t) = crate::life::fast::straits(s, id) {
        o += "\n";
        o += &t;
    } else if st.get(id).is_some_and(|a| a.bound != crate::life::live::Bound::Free) {
        o += "\nYour hands are bound.";
    }
    if q.crowded > 0.6 {
        o += "\nYou have had more than enough of other people for now, and want to be left alone.";
    }
    if let Some(w) = &q.word {
        o += &format!("\nYou have something urgent to tell {}: {}", if w.ring { "everybody" } else { "the watch" }, s.told(&w.m, id, ["you", "you"]));
    }
    out.say(1, o);
    let mut v: Vec<_> = q.haunts.iter().filter(|h| h.what == crate::life::recall::About::Place && h.firm(now) > 0.35 && Some((h.lot.map_or(0, |l| l.0), h.lot.map_or(0, |l| l.1))) != q.home.map(|h| (h.town, h.lot))).collect();
    v.sort_by(|a, b| b.firm(now).total_cmp(&a.firm(now)));
    let known: Vec<String> = v.iter().take(7).filter_map(|h| Some(format!("{} ({})", s.lots.get(&h.lot?)?.name, s.whereabouts_of(h, q.at)))).filter(|n| !n.starts_with(" (")).collect();
    if !known.is_empty() {
        out.say(5, format!("\nPlaces you know well: {}.", known.join("; ")));
    }
    let dread: Vec<String> = q.haunts.iter().filter(|h| h.what == crate::life::recall::About::Dread && h.firm(now) > 0.35).take(3).map(|h| s.whereabouts_of(h, q.at)).collect();
    if !dread.is_empty() {
        out.say(3, format!(" You keep away from somewhere {}.", dread.join(", and from somewhere ")));
    }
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
        let t = s.told(m, id, ["you", "you"]).replace(&q.name(), "you").replace("you was ", "you were ");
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
