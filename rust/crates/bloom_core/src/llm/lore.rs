//! Letting a language model tell the past.
//!
//! The six centuries are reckoned first, as they always are, and told by the world's own annals (`civ::annals`). Then each
//! people is asked, with its own record in front of it, and answers by calling tools: one call for every beginning, grudge,
//! debt, name on a stone. Each is held against the reckoning before it is let in, and what does not agree with it comes back
//! with the reason, so that it can be put right. Nothing happens in a town before the town was founded; nobody is owed
//! anything by a place that is not there.
//!
//! The world is made whatever comes of it. Whoever is slow, silent, cut off or talks nonsense is left where they are after a
//! while; what they had told by then is kept, and of the rest the old account stands.

use super::wire::{self, Call, Dial, Tool, Turn, Who};
use crate::civ::annals::*;
use crate::civ::history::{Deed, Event, History, Kind, NOW};
use crate::civ::style::PEOPLES;
use crate::civ::telling::{Bearer, Fame, Knot};
use crate::time::MONTHS;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use crate::civ::annals::{Lore, People, Tale};

/// How the asking is to go: whom to ask first, how long it may take in all, and a way to call it off.
pub struct Errand {
    pub first: u8,
    pub most: Duration,
    pub halt: Arc<AtomicBool>,
}
impl Default for Errand {
    fn default() -> Self {
        Errand { first: 0, most: Duration::from_secs(15 * 60), halt: Arc::default() }
    }
}

/// What came of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Woven {
    /// entries that were let in, and how many peoples had anything to say
    pub n: usize,
    pub peoples: usize,
    /// what went wrong, in one line; nothing if nothing did
    pub slip: String,
}

macro_rules! told {
    ($($id:ident $name:literal $about:literal [$(($a:literal, $k:expr, $d:literal)),*];)*) => {
        $(static $id: Tool = Tool { name: $name, about: $about, args: &[$(($a, $k, $d)),*] };)*
        static KIT: &[&Tool] = &[$(&$id),*];
    };
}
const KNOTS: &str = "grudge|debt|treaty|trade|kinship";
const FAMES: &str = "hero|criminal|maker|saint|fool";
const DEEDS: &str = "war|raid|peace|marriage|trade|plague|famine|disaster|wonder|heresy|hero|omen|invention";
const CLUES: &str = "book|stone|letter|ledger|wall";
told! {
    PEOPLE "tell_people" "What this people tells itself. Once." [("origin", "text", "one or two sentences: how they say they came here"), ("belief", "text", "one clause that begins with 'that'"), ("taboo", "text", "a few words, to follow 'It is wrong to'"), ("hero", "text", "one sentence: a name, and what they did"), ("sayings", "list", "four to six short proverbs"), ("customs", "list", "three things they do on a certain day, each beginning with 'On the first of' and a month from MONTHS"), ("built", "text", "one or two sentences: what is handed down among them about androids")];
    FOUNDING "tell_founding" "How one of their places began, in two to four sentences: who came, what went wrong, what is left of it to see." [("place", "text", "a name from PLACES"), ("text", "text", "the story")];
    BOND "add_bond" "Something between two places that has not been forgotten: who owes whom, for what, and how it shows today." [("place", "text", "a name from PLACES"), ("other", "text", "another place, of this people or another"), ("kind", KNOTS, "which"), ("year", "number", "when it began"), ("text", "text", "one to three sentences, with both names in them")];
    SOUL "add_person" "Somebody a place still speaks of." [("name", "text", "their whole name"), ("place", "text", "a name from PLACES"), ("fame", FAMES, "what they are remembered as"), ("year", "number", "when"), ("text", "text", "what they did, and what became of them, one to three sentences")];
    SECRET "add_secret" "What really became of a town that fell silent; and in another town, something that gives it away." [("ruin", "text", "a name from RUINS"), ("truth", "text", "what happened, two to four sentences"), ("spot", "text", "where in the ruin something still lies, a few words"), ("clue_place", "text", "a living place"), ("clue_on", CLUES, "what the clue is written on"), ("clue", "text", "how it runs, one to three sentences, with the ruin's name in it")];
    LEGEND "add_legend" "What is only said of a place after supper." [("place", "text", "a name from PLACES"), ("text", "text", "one to three sentences")];
    EVENT "add_event" "Something that happened and that the record leaves out." [("year", "number", "when"), ("kind", DEEDS, "what sort of thing"), ("place", "text", "a name from PLACES"), ("with", "text", "optional, another people it concerned"), ("text", "text", "one vivid sentence")];
    TALE "add_tale" "A folk tale of theirs, about 150 to 250 words." [("title", "text", "what it is called"), ("text", "text", "the whole of it")];
    DONE "done" "Everything has been told." [];
}

fn deed(k: &str) -> Option<(Deed, f32)> {
    // what it did, and how it left the two peoples feeling about one another
    Some(match k.trim().to_lowercase().as_str() {
        "war" => (Deed::War, -0.12), "raid" => (Deed::Raid, -0.08), "peace" | "treaty" => (Deed::Peace, 0.12), "marriage" => (Deed::Marriage, 0.08), "trade" => (Deed::Trade, 0.08),
        "plague" => (Deed::Plague, 0.0), "famine" => (Deed::Famine, 0.0), "disaster" => (Deed::Disaster, 0.0), "wonder" => (Deed::Wonder, 0.02), "heresy" | "schism" => (Deed::Heresy, -0.04),
        "harvest" => (Deed::Harvest, 0.0), "hero" => (Deed::Hero, 0.0), "omen" => (Deed::Omen, 0.0), "invention" => (Deed::Invention, 0.02),
        _ => return None,
    })
}
fn knot(k: &str) -> Option<(Knot, f32)> {
    let k = k.trim().to_lowercase();
    Some(match () {
        _ if k.contains("grudge") || k.contains("feud") => (Knot::Grudge, -0.28),
        _ if k.contains("debt") => (Knot::Debt, -0.02),
        _ if k.contains("treaty") || k.contains("pact") => (Knot::Treaty, 0.26),
        _ if k.contains("trade") => (Knot::Trade, 0.22),
        _ if k.contains("kin") => (Knot::Kin, 0.26),
        _ => return None,
    })
}

// ------------------------------------------------------------- what they are held against

struct Place {
    name: String,
    culture: u8,
    kind: Kind,
    founded: i64,
    ended: Option<i64>,
}
/// As much of the reckoning as it takes to tell whether something can be so.
struct Ground {
    places: Vec<Place>,
}
impl Ground {
    fn of(h: &History) -> Ground {
        Ground { places: h.places.iter().map(|p| Place { name: p.name.clone(), culture: p.culture, kind: p.kind, founded: p.founded, ended: p.ended }).collect() }
    }
    /// By name, however it was written.
    fn find(&self, name: &str) -> Option<u16> {
        let n = name.trim().trim_matches(['"', '\'', '.', ',']).trim();
        let n = n.split(['(', ',']).next().unwrap_or(n).trim();
        if n.len() < 2 {
            return None;
        }
        let same = |a: &str| a.eq_ignore_ascii_case(n) || a.to_lowercase() == n.to_lowercase();
        let short = n.strip_prefix("the ").or(n.strip_prefix("The ")).unwrap_or(n);
        self.places.iter().position(|p| same(&p.name)).or_else(|| self.places.iter().position(|p| p.name.eq_ignore_ascii_case(short))).map(|i| i as u16)
    }
}

/// One thing told, and found to be possible.
#[derive(Clone, Debug)]
enum Bit {
    People(People),
    Founding(u16, String),
    Bond(Bond),
    Soul(Soul),
    Secret(Secret),
    Legend(u16, String),
    Event(Event, Option<(u8, f32)>),
    Tale(Tale),
}
impl Bit {
    fn text(&self) -> &str {
        match self { Bit::People(p) => &p.origin, Bit::Founding(_, t) | Bit::Legend(_, t) => t, Bit::Bond(b) => &b.text, Bit::Soul(s) => &s.text, Bit::Secret(s) => &s.clue, Bit::Event(e, _) => &e.text, Bit::Tale(t) => &t.text }
    }
}

/// What a storyteller may not say, because nobody in the world could.
fn foul(t: &str) -> bool {
    let l = t.to_lowercase();
    ["language model", "as an ai", "i cannot ", "i can't help", "i'm sorry, but", "```", "http:", "https:", "<think", "json", "tool call", "the player", "npc", "video game"].iter().any(|w| l.contains(w))
}
/// Words that will do: as long as they ought to be, on one line, with a stop at the end.
fn words(v: &Value, least: usize, most: usize) -> Result<String, String> {
    let t = match v { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ").replace("**", "").trim_matches('"').trim().to_string();
    if t.chars().count() < least {
        return Err("That is too short to be told.".into());
    }
    if foul(&t) {
        return Err("Nobody in this world would say that. Tell it as they would.".into());
    }
    if t.chars().count() <= most {
        return Ok(t);
    }
    // as far as the last sentence that fits
    let cut: String = t.chars().take(most).collect();
    match cut.rfind(['.', '!', '?']).filter(|i| *i + 1 >= least) { Some(i) => Ok(cut[..=i].to_string()), None => Err(format!("That is too long: {most} letters at most.")) }
}
fn year(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)).or_else(|| v.as_str().and_then(|s| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().ok()))
}
fn list(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().filter_map(|x| x.as_str()).map(str::to_string).collect(),
        // small models write a list as a line
        Value::String(s) => s.split(['\n', ';', '/']).map(|x| x.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | ')' | ' ')).to_string()).collect(),
        _ => vec![],
    }
}

/// Hold one call against the reckoning. What it is, or why it cannot be.
fn heed(g: &Ground, c: u8, call: &Call, had: &[Bit]) -> Result<Bit, String> {
    let a = &call.args;
    let place = |k: &str| -> Result<(u16, &Place), String> {
        let n = a[k].as_str().unwrap_or("");
        let i = g.find(n).ok_or_else(|| format!("There is no place called \"{}\". Use a name from the lists.", wire::one_line(n, 40)))?;
        Ok((i, &g.places[i as usize]))
    };
    let own = |k: &str| -> Result<(u16, &Place), String> {
        let (i, p) = place(k)?;
        if p.culture == c { Ok((i, p)) } else { Err(format!("{} belongs to {}. Choose one of this people's own places.", p.name, PEOPLES[(p.culture as usize).min(9)])) }
    };
    // nothing happens before the first wall, or after the last lamp
    let when = |v: &[&Place]| -> Result<i64, String> {
        let y = year(&a["year"]).ok_or("Which year? A number, please.")?;
        let from = v.iter().map(|p| p.founded.max(1)).max().unwrap_or(1);
        let to = v.iter().filter_map(|p| p.ended).min().unwrap_or(NOW - 1).min(NOW - 1);
        if (from..=to).contains(&y) { Ok(y) } else { Err(format!("{y} cannot be: {} was there from {from} to {to}.", v.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(" and "))) }
    };
    let bit = match call.name.as_str() {
        "tell_people" => {
            if had.iter().any(|b| matches!(b, Bit::People(_))) {
                return Err("That has been told already. Go on with the places.".into());
            }
            let belief = words(&a["belief"], 8, 260)?;
            let belief = if belief.to_lowercase().starts_with("that ") { belief } else { format!("that {}", belief.trim_start_matches("They believe ").trim_start_matches("that ")) };
            let customs = list(&a["customs"]).iter().filter_map(|t| {
                let t = words(&json!(t), 20, 300).ok()?;
                let m = MONTHS.iter().position(|m| t.to_lowercase().contains(&m.to_lowercase()))?;
                Some((m as u8, stop(&t)))
            }).take(6).collect();
            Bit::People(People {
                culture: c,
                origin: stop(&words(&a["origin"], 20, 420)?),
                belief,
                taboo: words(&a["taboo"], 4, 160)?.trim_start_matches("It is wrong to ").trim_start_matches("to ").to_string(),
                hero: words(&a["hero"], 12, 300).unwrap_or_default(),
                sayings: list(&a["sayings"]).iter().filter_map(|s| words(&json!(s), 5, 140).ok()).take(6).collect(),
                customs,
                // (whoever leaves that out leaves it as it stood)
                built: words(&a["built"], 24, 420).map(|t| stop(&t)).unwrap_or_default(),
            })
        }
        "tell_founding" => {
            let (i, p) = own("place")?;
            if p.kind.theirs() { return Err("Nobody knows how that began. Choose a place where people live.".into()) }
            Bit::Founding(i, stop(&words(&a["text"], 60, 700)?))
        }
        "add_bond" => {
            let ((i, p), (j, q)) = (place("place")?, place("other")?);
            if i == j { return Err("A place has nothing to settle with itself. Name another.".into()) }
            if p.culture != c && q.culture != c { return Err("One of the two has to be a place of this people.".into()) }
            if [p, q].iter().any(|p| p.ended.is_some() || p.kind.theirs()) { return Err("Both have to be places where somebody still lives to remember it.".into()) }
            let (knot, lean) = knot(a["kind"].as_str().unwrap_or("")).ok_or(format!("What sort of thing is it? One of {KNOTS}."))?;
            Bit::Bond(Bond { a: i, b: j, knot, year: when(&[p, q])?, lean, text: stop(&words(&a["text"], 40, 520)?) })
        }
        "add_person" => {
            let (i, p) = own("place")?;
            let name = words(&a["name"], 3, 60)?;
            let f = a["fame"].as_str().unwrap_or("").to_lowercase();
            let fame = match () { _ if f.contains("crim") || f.contains("vill") || f.contains("murder") => Fame::Crime, _ if f.contains("maker") => Fame::Maker, _ if f.contains("saint") || f.contains("prophet") => Fame::Saint, _ if f.contains("fool") => Fame::Fool, _ => Fame::Hero };
            let text = stop(&words(&a["text"], 40, 520)?);
            let text = if text.contains(name.split(' ').next().unwrap_or("")) { text } else { format!("{name}: {text}") };
            Bit::Soul(Soul { name, place: i, fame, year: when(&[p])?, text })
        }
        "add_secret" => {
            let ((i, p), (j, q)) = (place("ruin")?, place("clue_place")?);
            if p.kind != Kind::Ruin { return Err(format!("{} is not a ruin. Choose from RUINS.", p.name)) }
            if q.ended.is_some() || q.kind.theirs() || i == j { return Err("The clue has to lie somewhere people live.".into()) }
            let clue = stop(&words(&a["clue"], 40, 560)?);
            if !clue.contains(&p.name) { return Err(format!("The clue has to name {}, or nobody will know what it gives away.", p.name)) }
            let b = a["clue_on"].as_str().unwrap_or("").to_lowercase();
            let bearer = match b.as_str() { "stone" => Bearer::Stone, "letter" => Bearer::Letter, "ledger" => Bearer::Ledger, "wall" => Bearer::Wall, _ => Bearer::Book };
            Bit::Secret(Secret { place: i, truth: stop(&words(&a["truth"], 60, 800)?), spot: words(&a["spot"], 6, 120).unwrap_or("under the floor of the largest house".into()).trim_end_matches('.').to_string(), at: j, bearer, clue, who: String::new() })
        }
        "add_legend" => {
            let (i, _) = own("place")?;
            Bit::Legend(i, stop(&words(&a["text"], 30, 420)?))
        }
        "add_event" => {
            let (i, p) = own("place")?;
            let (d, shift) = deed(a["kind"].as_str().unwrap_or("")).ok_or(format!("What sort of thing was it? One of {DEEDS}."))?;
            let y = when(&[p])?;
            let with = a["with"].as_str().map(str::to_lowercase).filter(|w| w.len() > 3).and_then(|w| PEOPLES.iter().take(9).position(|p| { let p = p.to_lowercase(); p.contains(&w) || w.contains(p.trim_start_matches("the ")) })).filter(|o| *o != c as usize).map(|o| o as u8);
            let mut cultures = vec![c];
            cultures.extend(with);
            Bit::Event(Event { year: y, deed: d, cultures, place: Some(i), people: vec![], text: stop(&words(&a["text"], 20, 420)?) }, with.map(|o| (o, shift)))
        }
        "add_tale" => {
            // (a tale has paragraphs)
            let t = a["text"].as_str().unwrap_or("").trim();
            let t: Vec<&str> = t.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect();
            let t = t.join("\n\n").replace("**", "");
            if t.chars().count() < 240 || foul(&t) { return Err("That is not a tale yet. About two hundred words, please.".into()) }
            Bit::Tale(Tale { title: words(&a["title"], 3, 90)?.trim_end_matches('.').to_string(), text: t.chars().take(3600).collect(), culture: c })
        }
        n => return Err(format!("There is no tool called \"{}\".", wire::one_line(n, 30))),
    };
    if had.iter().any(|b| b.text() == bit.text()) {
        return Err("That has been told already.".into());
    }
    Ok(bit)
}

/// The same out of one large object, for whoever cannot call tools: its parts are what the calls would have been.
fn calls_in(v: &Value) -> Vec<Call> {
    let mut o = vec![];
    let mut put = |name: &str, args: Value| o.push(Call { id: String::new(), name: name.into(), args });
    if v["origin"].is_string() || v["belief"].is_string() {
        put("tell_people", v.clone());
    }
    for (key, tool) in [("foundings", "tell_founding"), ("bonds", "add_bond"), ("people", "add_person"), ("persons", "add_person"), ("secrets", "add_secret"), ("legends", "add_legend"), ("events", "add_event"), ("tales", "add_tale")] {
        for x in v[key].as_array().into_iter().flatten() {
            put(tool, x.clone());
        }
    }
    if v["tale"].is_object() {
        put("add_tale", v["tale"].clone());
    }
    o
}

// ------------------------------------------------------------- what they are asked

fn question(h: &History, c: u8) -> Vec<Turn> {
    let name = PEOPLES[c as usize];
    let kind = |k: Kind| match k { Kind::Capital => "capital", Kind::Town => "town", Kind::Ruin => "ruin", Kind::Outpost => "lonely place", Kind::Hamlet => "hamlet", _ => "village" };
    let mut places: Vec<_> = h.places.iter().filter(|p| p.culture == c && p.ended.is_none() && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village)).collect();
    places.sort_by_key(|p| std::cmp::Reverse(p.people));
    places.truncate(12);
    let of = |i: Option<u16>| i.map_or(String::new(), |i| format!(", settled from {}", h.places[i as usize].name));
    let own: Vec<String> = places.iter().map(|p| format!("{} ({}, founded {}{}{})", p.name, kind(p.kind), p.founded, of(p.parent), if p.coast { ", by the sea" } else { "" })).collect();
    // whoever lives next door to them
    let mut by: Vec<(i64, String)> = h
        .living()
        .filter(|q| q.culture != c && q.culture < 9 && matches!(q.kind, Kind::Capital | Kind::Town | Kind::Village))
        .filter_map(|q| places.iter().map(|p| ((p.x - q.x) as i64).pow(2) + ((p.z - q.z) as i64).pow(2)).min().map(|d| (d, format!("{} ({} of {}, founded {})", q.name, kind(q.kind), PEOPLES[q.culture as usize], q.founded))))
        .collect();
    by.sort();
    let by: Vec<String> = by.into_iter().take(10).map(|x| x.1).collect();
    let mut ruins: Vec<_> = h.places.iter().filter(|p| p.culture == c && p.kind == Kind::Ruin && !p.lost()).collect();
    ruins.sort_by_key(|p| std::cmp::Reverse(p.people));
    let dead: Vec<String> = ruins.iter().take(6).map(|p| format!("{} (founded {}, silent since {}, {} people)", p.name, p.founded, p.ended.unwrap_or(NOW), p.people)).collect();
    let mine: Vec<&Event> = h.events.iter().filter(|e| e.cultures.contains(&c)).collect();
    let step = (mine.len() / 20).max(1);
    let past: Vec<String> = mine.iter().step_by(step).take(22).map(|e| format!("{}: {}", e.year, e.text)).collect();
    let ties: Vec<String> = (0..9).filter(|o| *o != c as usize).map(|o| format!("{} {}", PEOPLES[o], match h.ties[c as usize][o] { x if x > 0.35 => "friends", x if x > 0.0 => "cordial", x if x > -0.35 => "wary", _ => "bitter" })).collect();
    // what the annals have made of it, as a beginning
    let l = &h.lore;
    let told: Vec<String> = places.iter().take(4).filter_map(|p| l.bonds_of(p.id).next()).map(|b| b.text.clone()).chain(places.iter().take(2).filter_map(|p| l.founding(p.id).map(str::to_string))).collect();
    let sys = "You keep the memory of an invented world: a dark, strange, pastoral land where nine peoples have lived side by side for six centuries without knowing how they came there, and where half-living machines come at night to count them and carry some away. Nobody knows what the machines are for. Two of the nine, the metropolitans and those of the neon streets, build androids: they are put together, awake, bought and sold, and do other people's work; the others buy what those are done with, or will not have one in the house. An android is never one of the machines.\n\nYou write by calling tools: every call is one entry in the book. It has to agree with the record you are given: places, years, who was at odds with whom. Build on the record: a famine leaves a debt, a wedding leaves a cup, a war leaves a field nobody will plough. Tie places to one another by name, and to places of the other peoples. If a call is refused you are told why; put it right.\n\nHow it is told: dry, plain, particular, a little crooked; short sentences; things one could see or be handed; one detail nobody would invent. Horror by understatement. No clichés, no 'ancient evil', no 'mysterious', nothing explicit, no real places or persons, no modern brands. Never mention models, tools, games or players in what you write.";
    let ask = format!(
        "PEOPLE: {name}\nRULED BY: {}\nPLACES: {}\nRUINS: {}\nNEIGHBOURS: {}\nHOW THEY STAND: {}\nTHE RECORD (it is now {NOW}):\n{}\nTOLD ALREADY, for the tone, and to go beyond:\n- {}\nMONTHS: {}\n\nTell what this people remembers. In all: tell_people once; tell_founding for four places; add_bond five times, at least two of them with places of other peoples; add_person four times, one of them a criminal; add_secret for each of up to two ruins; add_legend three times; add_event three times; add_tale once. Make as many calls at a time as you can. When everything is told, call done.",
        h.ruler(c), own.join("; "), if dead.is_empty() { "none".into() } else { dead.join("; ") }, by.join("; "), ties.join(", "), past.join("\n"), told.join("\n- "), MONTHS.join(", ")
    );
    vec![Turn::new(Who::System, sys), Turn::new(Who::User, ask)]
}
/// For a server that has no tools to give.
const PLAIN: &str = "If you cannot call tools, answer with one JSON object and nothing else, in this shape: {\"origin\": \"\", \"belief\": \"that ...\", \"taboo\": \"\", \"hero\": \"\", \"sayings\": [\"\"], \"customs\": [\"On the first of ... they ...\"], \"built\": \"\", \"foundings\": [{\"place\": \"\", \"text\": \"\"}], \"bonds\": [{\"place\": \"\", \"other\": \"\", \"kind\": \"grudge|debt|treaty|trade|kinship\", \"year\": 1, \"text\": \"\"}], \"people\": [{\"name\": \"\", \"place\": \"\", \"fame\": \"hero|criminal|maker|saint|fool\", \"year\": 1, \"text\": \"\"}], \"secrets\": [{\"ruin\": \"\", \"truth\": \"\", \"spot\": \"\", \"clue_place\": \"\", \"clue_on\": \"book|stone|letter|ledger|wall\", \"clue\": \"\"}], \"legends\": [{\"place\": \"\", \"text\": \"\"}], \"events\": [{\"year\": 1, \"kind\": \"war|raid|peace|marriage|trade|plague|famine|disaster|wonder|heresy|hero|omen|invention\", \"place\": \"\", \"with\": \"\", \"text\": \"\"}], \"tale\": {\"title\": \"\", \"text\": \"\"}}";

/// What comes back from whoever is asking.
enum Post {
    Said(u8, Bit),
    Over(u8, Option<String>),
}

/// Speak with the model about one people until everything has been told, or there is no more to be had.
fn converse(g: &Ground, d: &Dial, c: u8, mut turns: Vec<Turn>, halt: &AtomicBool, until: Instant, tx: &Sender<Post>) -> Option<String> {
    let mut had: Vec<Bit> = vec![];
    let mut nudged = false;
    for round in 0..14 {
        let left = until.saturating_duration_since(Instant::now()).as_secs();
        if halt.load(Relaxed) || left < 2 {
            return (had.is_empty() && !halt.load(Relaxed)).then(|| "It took too long to answer.".into());
        }
        let r = match wire::chat(d, &turns, KIT, left.min(180)) {
            Ok(r) => r,
            // (what has been told by then is kept)
            Err(e) => return if had.len() > 6 { None } else { Some(e) },
        };
        let mut calls = r.calls.clone();
        let spoken = calls.is_empty();
        if spoken {
            calls = wire::objects(&r.text).iter().flat_map(calls_in).collect();
        }
        if calls.is_empty() {
            if nudged || !had.is_empty() && round > 0 {
                return had.is_empty().then(|| if r.text.is_empty() { "It had nothing to say.".to_string() } else { format!("Nothing it said could be used: \"{}\"", wire::one_line(&r.text, 60)) });
            }
            nudged = true;
            turns.push(Turn::new(Who::Assistant, wire::one_line(&r.text, 400)));
            turns.push(Turn::new(Who::User, PLAIN));
            continue;
        }
        let mut said = Turn::new(Who::Assistant, if spoken { wire::one_line(&r.text, 600) } else { r.text.clone() });
        said.calls = if spoken { vec![] } else { calls.iter().take(40).cloned().collect() };
        turns.push(said);
        let (mut over, mut wrong, n0) = (false, vec![], had.len());
        for k in calls.iter().take(40) {
            let out = if k.name == "done" {
                over = true;
                "It is written.".to_string()
            } else {
                match heed(g, c, k, &had) {
                    Ok(b) => {
                        had.push(b.clone());
                        if tx.send(Post::Said(c, b)).is_err() {
                            return None;
                        }
                        "Entered.".into()
                    }
                    Err(e) => {
                        wrong.push(e.clone());
                        e
                    }
                }
            };
            if !spoken {
                let mut a = Turn::new(Who::Tool, out);
                a.reply_to = k.id.clone();
                turns.push(a);
            }
        }
        // enough, or no better than the last time
        if over || had.len() >= 26 || spoken && (had.len() > n0 || nudged) || had.len() == n0 && round > 3 {
            return had.is_empty().then(|| wrong.pop().map_or("Nothing it said could be used.".to_string(), |w| format!("Nothing it said could be used: {w}")));
        }
        if spoken {
            nudged = true;
            turns.push(Turn::new(Who::User, format!("{} {PLAIN}", wrong.pop().unwrap_or_default())));
        }
        // it does not have to read again what it was told at the start, only what it is short of
        if turns.len() > 60 {
            turns.drain(2..turns.len() - 40);
            while turns.len() > 2 && turns[2].role != Who::Assistant {
                turns.remove(2);
            }
        }
    }
    None
}

/// Put what was told into the book, in place of what the annals had there.
fn enter(h: &mut History, b: Bit) {
    let l = &mut h.lore;
    match b {
        Bit::People(mut p) => {
            let old = l.peoples.iter().position(|q| q.culture == p.culture).map(|i| l.peoples.remove(i)).unwrap_or_default();
            if p.hero.is_empty() {
                p.hero = old.hero;
            }
            if p.built.is_empty() {
                p.built = old.built;
            }
            // (there is always room for an old saying)
            p.sayings.extend(old.sayings.into_iter().take(6usize.saturating_sub(p.sayings.len())));
            let months: Vec<u8> = p.customs.iter().map(|c| c.0).collect();
            p.customs.extend(old.customs.into_iter().filter(|c| !months.contains(&c.0)).take(4usize.saturating_sub(months.len())));
            l.peoples.push(p);
            l.peoples.sort_by_key(|p| p.culture);
        }
        Bit::Founding(i, t) => {
            l.foundings.retain(|f| f.0 != i);
            l.foundings.push((i, t));
        }
        Bit::Bond(b) => {
            l.bonds.retain(|q| !(q.a == b.a && q.b == b.b || q.a == b.b && q.b == b.a));
            l.bonds.insert(0, b);
        }
        Bit::Soul(s) => {
            // one of those nobody ever heard of makes room
            let n = l.souls_of(s.place).count();
            if n > 2 {
                if let Some(i) = l.souls.iter().rposition(|q| q.place == s.place) {
                    l.souls.remove(i);
                }
            }
            l.souls.insert(0, s);
        }
        Bit::Secret(s) => {
            l.secrets.retain(|q| q.place != s.place);
            l.secrets.insert(0, s);
        }
        Bit::Legend(i, t) => l.legends.insert(0, (i, t)),
        Bit::Tale(t) => l.tales.insert(0, t),
        Bit::Event(e, with) => {
            if let Some((o, shift)) = with {
                let (c, o) = (e.cultures[0] as usize, o as usize);
                let k = (h.ties[c][o] + shift).clamp(-1.0, 1.0);
                h.ties[c][o] = k;
                h.ties[o][c] = k;
            }
            h.events.push(e);
        }
    }
    h.lore.woven += 1;
}

/// Ask for all nine peoples' memories and weave in whatever comes back sound. The world is not kept waiting longer than
/// `errand` allows, nor a moment after it has been called off.
pub fn weave(h: &mut History, d: &Dial, say: &(dyn Fn(&str, f32) + Sync), errand: &Errand) -> Woven {
    let d = Dial { most: d.most.max(1800), ..d.clone() };
    let g = Arc::new(Ground::of(h));
    let until = Instant::now() + errand.most;
    let (tx, rx) = channel::<Post>();
    let mut asks: Vec<(u8, Vec<Turn>)> = (0..9u8).map(|k| (k + errand.first) % 9).map(|c| (c, question(h, c))).collect();
    asks.reverse();
    let asks = Arc::new(parking_lot::Mutex::new(asks));
    // whoever is left waiting on a dead line when the world goes on is no concern of anybody's
    let dead = Arc::new(AtomicBool::new(false));
    for _ in 0..d.abreast.clamp(1, 6) {
        let (g, d, asks, tx, halt, dead) = (g.clone(), d.clone(), asks.clone(), tx.clone(), errand.halt.clone(), dead.clone());
        let go = move || loop {
            let Some((c, turns)) = asks.lock().pop() else { return };
            // if nobody picks up the first time nobody will the ninth
            let r = if dead.load(Relaxed) { None } else { converse(&g, &d, c, turns, &halt, until, &tx) };
            if r.as_ref().is_some_and(|e| e.starts_with("Nobody answers") || e.contains("answered 401") || e.contains("answered 403") || e.contains("answered 404")) {
                dead.store(true, Relaxed);
            }
            if tx.send(Post::Over(c, r)).is_err() {
                return;
            }
        };
        crate::crew::run("storyteller", go);
    }
    drop(tx);
    let mut told: [Vec<Bit>; 9] = Default::default();
    let (mut over, mut wrong, mut called_off) = (0, None::<String>, false);
    say(&format!("{} is asked what it remembers", PEOPLES[errand.first as usize % 9]), 0.0);
    while over < 9 {
        match rx.recv_timeout(Duration::from_millis(60)) {
            Ok(Post::Said(c, b)) => {
                let part = (over as f32 + 0.5).min(9.0) / 9.0;
                let at = match &b { Bit::Founding(i, _) | Bit::Legend(i, _) => g.places[*i as usize].name.clone(), Bit::Soul(s) => g.places[s.place as usize].name.clone(), Bit::Tale(t) => t.title.clone(), _ => PEOPLES[c as usize].trim_start_matches("the ").to_string() };
                say(&format!("{at}: {}", wire::one_line(b.text(), 110)), part);
                told[c as usize].push(b);
            }
            Ok(Post::Over(c, e)) => {
                over += 1;
                if let Some(e) = e {
                    wrong.get_or_insert(e);
                }
                if over < 9 {
                    say(&format!("{} has said what it has to say", names_of(c)), over as f32 / 9.0);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if errand.halt.load(Relaxed) {
                    called_off = true;
                    break;
                }
                if Instant::now() > until {
                    wrong.get_or_insert("It took too long to answer.".into());
                    break;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    errand.halt.store(true, Relaxed);
    let peoples = told.iter().filter(|v| !v.is_empty()).count();
    let n: usize = told.iter().map(|v| v.len()).sum();
    for b in told.into_iter().flatten() {
        enter(h, b);
    }
    h.events.sort_by_key(|e| e.year);
    let why = wrong.unwrap_or_else(|| "It had nothing to say.".into());
    let slip = match (called_off, peoples) {
        (true, 0) => "The language model was sent away before it had said anything; the world tells its own past.".into(),
        (true, k) => format!("The language model was sent away; what it had told of {k} of the nine peoples is kept."),
        (_, 0) => format!("The language model added nothing to the lore: {why}"),
        (_, 9) => String::new(),
        (_, k) => format!("The language model told of {k} of the nine peoples; of the others the old account stands: {why}"),
    };
    Woven { n, peoples, slip: wire::one_line(&slip, 260) }
}
fn names_of(c: u8) -> String {
    crate::civ::names::cap(PEOPLES[(c as usize).min(8)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::wire::tests::{serve, serve_ill, spoken, Answer};
    use crate::world::map::Map;

    /// (one in which the first of the peoples has lost a town, and somebody knows that)
    fn past() -> History {
        (5..60).map(|s| History::write(&Map::to_try(s))).find(|h| h.places.iter().any(|p| p.culture == 0 && p.kind == Kind::Ruin && !p.lost())).expect("one of them has fallen")
    }
    fn quick(secs: u64) -> Errand {
        Errand { most: Duration::from_secs(secs), ..Default::default() }
    }
    fn called(calls: Vec<(&str, Value)>) -> Value {
        let c: Vec<Value> = calls.into_iter().enumerate().map(|(i, (n, a))| json!({ "id": format!("c{i}"), "type": "function", "function": { "name": n, "arguments": a.to_string() } })).collect();
        json!({ "choices": [{ "message": { "role": "assistant", "content": "", "tool_calls": c } }] })
    }

    /// Told by calling tools: what cannot have been is sent back with the reason, and put right.
    #[test]
    fn a_past_is_told_and_checked() {
        let mut h = past();
        let was = h.clone();
        let cap = |c: u8| was.capital(c).expect("a capital").clone();
        let (a, b) = (cap(0), cap(1));
        let ruin = was.places.iter().find(|p| p.culture == 0 && p.kind == Kind::Ruin && !p.lost()).expect("a ruin").clone();
        let (an, bn, rn, f0) = (a.name.clone(), b.name.clone(), ruin.name.clone(), a.founded.max(b.founded));
        let (url, heard) = serve(move |_, q| {
            let m = q["messages"].as_array().expect("messages");
            if !m[1]["content"].as_str().unwrap_or("").starts_with("PEOPLE: Hearthvale\n") {
                return (200, called(vec![("done", json!({}))]));
            }
            let answered = m.iter().filter(|x| x["role"] == "tool").count();
            let v = if answered == 0 {
                called(vec![
                    ("tell_people", json!({ "origin": "We were sown, and we came up.", "belief": "the soil listens", "taboo": "count aloud after dark", "hero": "Old Marrow, who said no", "sayings": ["Rust sleeps.", "Bread first."], "customs": ["On the first of Rust they bury a spoon and say nothing about it."] })),
                    ("tell_founding", json!({ "place": an, "text": "They came with a door and no house, and set it up in the meadow, and knocked. Somebody opened. That is all that is told to children." })),
                    ("add_bond", json!({ "place": an, "other": bn, "kind": "grudge", "year": f0 + 40, "text": format!("{an} lent {bn} a bell in the wet year, and got back a bell. It is not the same bell.") })),
                    ("add_bond", json!({ "place": an, "other": "Atlantis", "kind": "debt", "year": 300, "text": "Atlantis owes them for a boat, and is not to be found at home." })),
                    ("add_person", json!({ "name": "Tilly Marrow", "place": an, "fame": "criminal", "year": f0 - 90, "text": "Tilly Marrow sold the same goat to nine people, and it bit all of them." })),
                    ("add_secret", json!({ "ruin": rn, "truth": "They had left a week before, and set the tables so that nobody would look for them. Three of them could not walk.", "spot": "in the bread oven", "clue_place": bn, "clue_on": "ledger", "clue": "The carter's book has thirty-one fares in one night, and against each of them it says: paid in spoons." })),
                    ("add_event", json!({ "year": f0 + 60, "kind": "war", "place": an, "with": "the Crownlands", "text": "They fought nine days over a bell." })),
                ])
            } else {
                // the reasons are in front of it: it tries again
                let why: Vec<&str> = m.iter().filter(|x| x["role"] == "tool").filter_map(|x| x["content"].as_str()).collect();
                assert_eq!(why.iter().filter(|w| **w == "Entered.").count(), 4, "{why:?}");
                assert!(why.iter().any(|w| w.contains("no place called \"Atlantis\"")) && why.iter().any(|w| w.contains("cannot be")) && why.iter().any(|w| w.contains("has to name")), "{why:?}");
                called(vec![
                    ("add_person", json!({ "name": "Tilly Marrow", "place": an, "fame": "criminal", "year": f0 + 90, "text": "Tilly Marrow sold the same goat to nine people, and it bit all of them." })),
                    ("add_secret", json!({ "ruin": rn, "truth": "They had left a week before, and set the tables so that nobody would look for them. Three of them could not walk.", "spot": "in the bread oven", "clue_place": bn, "clue_on": "ledger", "clue": format!("The carter's book has thirty-one fares from {rn} in one night, and against each of them it says: paid in spoons.") })),
                    ("done", json!({})),
                ])
            };
            (200, v)
        });
        let told = std::sync::Mutex::new(vec![]);
        let w = weave(&mut h, &Dial { url, abreast: 3, ..Default::default() }, &|t, f| told.lock().expect("lines").push((t.to_string(), f)), &quick(30));
        assert_eq!((w.n, w.peoples), (6, 1), "{w:?}");
        assert_eq!(heard.lock().expect("log").len(), 10);
        assert!(w.slip.contains("1 of the nine") && !w.slip.contains('\n'), "{}", w.slip);
        let l = &h.lore;
        let p = l.people(0).expect("a people");
        assert!(p.origin.contains("sown") && p.belief == "that the soil listens" && p.sayings.len() == 6 && p.customs.len() == 4 && p.custom(7).is_some_and(|c| c.contains("spoon")), "{p:?}");
        assert!(l.founding(a.id).is_some_and(|t| t.contains("a door and no house")));
        assert!(l.bonds_of(a.id).any(|q| q.other(a.id) == b.id && q.text.contains("not the same bell") && q.lean < 0.0) && l.bonds.iter().filter(|q| q.a.min(q.b) == a.id.min(b.id) && q.a.max(q.b) == a.id.max(b.id)).count() == 1);
        assert!(l.souls_of(a.id).any(|s| s.name == "Tilly Marrow" && s.fame == Fame::Crime));
        assert!(l.secret_of(ruin.id).is_some_and(|s| s.at == b.id && s.clue.contains("spoons")) && l.secrets.iter().filter(|s| s.place == ruin.id).count() == 1);
        assert_eq!(h.events.len(), was.events.len() + 1, "only what could have happened did");
        assert!(h.ties[0][1] < was.ties[0][1] && h.ties[1][0] == h.ties[0][1]);
        assert!(h.events.windows(2).all(|w| w[0].year <= w[1].year));
        // the rest of the world has its past as well
        assert_eq!((l.peoples.len(), l.foundings.len(), l.woven), (9, was.lore.foundings.len(), 6));
        let t = told.lock().expect("lines");
        assert!(t.iter().any(|x| x.0.contains("Tilly Marrow")) && t.windows(2).all(|w| w[1].1 >= w[0].1 - 0.12) && t.iter().all(|x| (0.0..=1.0).contains(&x.1) && !x.0.contains('\n')), "{t:?}");
    }

    /// Without tools: one object, with a comma too many, cut off in the middle.
    #[test]
    fn a_past_in_one_piece() {
        let mut h = past();
        let was = h.clone();
        let (a, b) = (h.capital(0).expect("a capital").clone(), h.capital(1).expect("another").clone());
        let (n0, n1, f0) = (a.name.clone(), b.name.clone(), a.founded);
        let (url, heard) = serve(move |_, q| {
            let m = q["messages"].as_array().expect("messages");
            let ask = m[1]["content"].as_str().unwrap_or("").to_string();
            let v = if ask.starts_with("PEOPLE: Hearthvale\n") {
                format!("Here you are:\n```json\n{{\"origin\": \"We were sown, and we came up.\", \"belief\": \"that the soil listens\", \"taboo\": \"count aloud after dark\", \"hero\": \"Old Marrow, who said no\", \"sayings\": [\"Rust sleeps.\", \"Bread first.\",], \"legends\": [{{\"place\": \"{n0}\", \"text\": \"There is a door under the well. It is warm to the touch.\"}}, {{\"place\": \"Atlantis\", \"text\": \"It sank, they say, or was drained, nobody knows.\"}}], \"events\": [{{\"year\": {}, \"kind\": \"war\", \"place\": \"{n0}\", \"with\": \"the Crownlands\", \"text\": \"They fought nine days over a bell.\"}}, {{\"year\": {}, \"kind\": \"omen\", \"place\": \"{n0}\", \"with\": \"\", \"text\": \"The snow fell upward before the town was there.\"}}], \"tale\": {{\"title\": \"The Bell\", \"text\": \"{}", f0 + 40, f0 - 3, "Once there was a bell. ".repeat(14))
            } else if ask.starts_with("PEOPLE: the Crownlands\n") {
                json!({ "origin": "By water, in white boats, with gloves on.", "belief": "that names hold the roof up", "taboo": "sit in the ninth chair", "sayings": [], "events": [{ "year": 400, "kind": "sneeze", "place": n1, "text": "Nobody knows what kind of a thing this was." }] }).to_string()
            } else { "I would rather not.".into() };
            (200, spoken(&v))
        });
        let w = weave(&mut h, &Dial { url, abreast: 3, ..Default::default() }, &|_, _| {}, &quick(30));
        // two that spoke, and seven that were asked twice
        assert_eq!(heard.lock().expect("log").len(), 2 + 14);
        assert_eq!(w.peoples, 2, "{w:?}");
        assert!(w.slip.contains("I would rather not") && w.slip.contains("2 of the nine"), "{}", w.slip);
        assert_eq!((h.lore.peoples.len(), h.lore.tales.len(), h.lore.tales[0].title.as_str()), (9, 19, "The Bell"));
        assert_eq!(h.events.len(), was.events.len() + 1, "only what could have happened did");
        assert!(h.lore.people(1).is_some_and(|p| p.brief().contains("names hold the roof up")) && h.lore.people(1).is_some_and(|p| p.sayings.len() == 6));
    }

    /// Whatever is the matter with whoever is asked, there is a world, it has a past, and one line says what was wrong.
    #[test]
    fn a_world_is_made_all_the_same() {
        let h0 = past();
        let long = "Once upon a time there was a very long story indeed. ".repeat(90_000);
        let cases: Vec<(&str, u64, Box<dyn Fn() -> Answer + Send + Sync>, &str)> = vec![
            ("refuses", 20, Box::new(|| Answer::Said(200, spoken("I'm sorry, but I can't help with that."))), "could be used"),
            ("is out of order", 20, Box::new(|| Answer::Said(500, json!({ "error": "out of\nmemory" }))), "500"),
            ("wants a key", 20, Box::new(|| Answer::Said(401, json!({ "error": { "message": "no key" } }))), "401"),
            ("breaks off", 20, Box::new(|| Answer::Bytes(b"HTTP/1.1 200 OK\r\nContent-Length: 900\r\n\r\n{\"choices\": [{\"mess".to_vec())), "broke off"),
            ("answers with a page", 20, Box::new(|| Answer::Bytes(b"HTTP/1.1 200 OK\r\nContent-Length: 12\r\n\r\n<html>hello.".to_vec())), "made no sense"),
            ("talks nonsense", 20, Box::new(|| Answer::Said(200, called(vec![("tell_founding", json!({ "place": 7 })), ("sing", json!([1, 2])), ("add_bond", json!("oak"))]))), "could be used"),
            ("goes on and on", 40, Box::new(move || Answer::Said(200, spoken(&long))), "on and on"),
            ("is slow", 4, Box::new(|| Answer::Late(Duration::from_secs(30), spoken("Yes?"))), "too long"),
            ("never answers", 4, Box::new(|| Answer::Mute), "too long"),
        ];
        for (what, secs, f, hint) in cases {
            let mut h = h0.clone();
            let (url, _) = serve_ill(move |_, _| f());
            let t = Instant::now();
            let w = weave(&mut h, &Dial { url, abreast: 4, ..Default::default() }, &|_, _| {}, &quick(secs));
            assert!(t.elapsed().as_secs() < secs + 3, "somebody who {what} held it up for {:?}", t.elapsed());
            assert!(w.n == 0 && w.slip.contains(hint) && !w.slip.contains('\n') && w.slip.len() < 270, "{what}: {w:?}");
            assert!(h.lore == h0.lore && h.events.len() == h0.events.len(), "somebody who {what} spoiled it");
            eprintln!("{what}: {} ({:.1} s)", w.slip, t.elapsed().as_secs_f32());
        }
        // nobody there at all
        let mut h = h0.clone();
        let t = Instant::now();
        let w = weave(&mut h, &Dial { url: "http://127.0.0.1:9/v1".into(), ..Default::default() }, &|_, _| {}, &quick(20));
        assert!(w.slip.contains("Nobody answers there") && t.elapsed().as_secs() < 6, "{w:?}");
    }

    /// And it can be sent away.
    #[test]
    fn it_can_be_called_off() {
        let mut h = past();
        let a = h.capital(3).expect("a capital").name.clone();
        let (url, _) = serve_ill(move |_, q| {
            if q["messages"][1]["content"].as_str().unwrap_or("").starts_with("PEOPLE: Kurogane\n") && q["messages"].as_array().is_some_and(|m| m.len() == 2) {
                return Answer::Said(200, called(vec![("add_legend", json!({ "place": a, "text": "The rain there has a barcode, and it is not always the same one." }))]));
            }
            Answer::Mute
        });
        let e = Errand { first: 3, most: Duration::from_secs(60), ..Default::default() };
        let halt = e.halt.clone();
        std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(900)); halt.store(true, Relaxed) });
        let t = Instant::now();
        let w = weave(&mut h, &Dial { url, abreast: 2, ..Default::default() }, &|_, _| {}, &e);
        assert!(t.elapsed().as_secs_f32() < 2.0, "{:?}", t.elapsed());
        assert!((w.n, w.peoples) == (1, 1) && w.slip.contains("sent away") && h.lore.legends[0].1.contains("barcode"), "{w:?}");
    }
}
