//! Letting a language model have a hand in the past.
//!
//! The six centuries are reckoned first, as they always are: who settled where, what was
//! invented, who fought whom. The model is then given each people's own record and asked
//! what they believe about it, and what else happened that the record leaves out. What
//! it says comes back as fields, and each is checked against the reckoning before it is
//! let in: nothing happens in a town before the town was founded.

use super::wire::{self, Dial, Turn, Who};
use crate::civ::history::{Deed, Event, History, Kind, NOW};
use crate::civ::style::PEOPLES;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

/// What a people tells itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct People {
    pub culture: u8,
    pub origin: String,
    pub belief: String,
    pub taboo: String,
    pub hero: String,
    pub sayings: Vec<String>,
}
impl People {
    /// The same, a thought at a time, for somebody reading rather than listening.
    pub fn lines(&self) -> Vec<String> {
        let mut v = vec![];
        for (lead, t) in [("", &self.origin), ("They believe ", &self.belief), ("They hold it wrong to ", &self.taboo), ("Remembered above all: ", &self.hero)] {
            if !t.trim().is_empty() {
                v.push(format!("{lead}{}", stop(t)));
            }
        }
        v.extend(self.sayings.iter().take(3).map(|s| format!("\u{201C}{}\u{201D}", stop(s.trim_matches('"')))));
        v
    }
    pub fn brief(&self) -> String {
        format!("Of {} it is told: {} They believe {} They hold it wrong to {}", PEOPLES[(self.culture as usize).min(9)], stop(&self.origin), stop(&self.belief), stop(&self.taboo))
    }
}
fn stop(s: &str) -> String {
    let s = s.trim();
    if s.ends_with(['.', '!', '?']) { s.into() } else { format!("{s}.") }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tale {
    pub title: String,
    pub text: String,
    pub culture: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lore {
    pub peoples: Vec<People>,
    /// what is whispered about a place
    pub legends: Vec<(u16, String)>,
    pub tales: Vec<Tale>,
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

fn question(h: &History, c: u8) -> Vec<Turn> {
    let name = PEOPLES[c as usize];
    let mut places: Vec<_> = h.places.iter().filter(|p| p.culture == c && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village | Kind::Ruin)).collect();
    places.sort_by_key(|p| std::cmp::Reverse(p.people));
    let list: Vec<String> = places.iter().take(12).map(|p| format!("{} ({}, founded {}{})", p.name, match p.kind { Kind::Capital => "capital", Kind::Town => "town", Kind::Ruin => "ruin", _ => "village" }, p.founded, p.ended.map_or(String::new(), |y| format!(", silent since {y}")))).collect();
    let mine: Vec<&Event> = h.events.iter().filter(|e| e.cultures.contains(&c)).collect();
    let step = (mine.len() / 16).max(1);
    let past: Vec<String> = mine.iter().step_by(step).take(18).map(|e| format!("{}: {}", e.year, e.text)).collect();
    let ties: Vec<String> = (0..9).filter(|o| *o != c as usize).map(|o| format!("{} {}", PEOPLES[o], match h.ties[c as usize][o] { x if x > 0.35 => "friends", x if x > 0.0 => "cordial", x if x > -0.35 => "wary", _ => "bitter" })).collect();
    let sys = "You keep the memory of an invented world: a dark, strange, pastoral land where nine peoples live without knowing how they came there, and where half-living machines come at night to count them and carry some away. You answer with one JSON object and nothing else.";
    let ask = format!(
        "PEOPLE: {name}\nRULED BY: {}\nPLACES: {}\nTHEIR RECORD:\n{}\nOTHERS: {}\n\nWrite what this people tells itself, consistent with the record. Reply with JSON exactly in this shape:\n{{\"origin\": \"one or two sentences: how they say they came here\", \"belief\": \"one sentence beginning 'that'\", \"taboo\": \"a few words, to follow 'It is wrong to'\", \"hero\": \"a name and what they did, one sentence\", \"sayings\": [\"four short proverbs\"], \"legends\": [{{\"place\": \"a name from PLACES\", \"text\": \"two sentences whispered about it\"}}], \"events\": [{{\"year\": 1, \"kind\": \"war|raid|peace|marriage|trade|plague|famine|disaster|wonder|heresy|harvest|hero|omen|invention\", \"place\": \"a name from PLACES\", \"with\": \"another people, or empty\", \"text\": \"one vivid sentence\"}}], \"tale\": {{\"title\": \"...\", \"text\": \"a folk tale of about 150 words\"}}}}\nGive three legends and four events, in years between the founding of the place and {}.",
        h.ruler(c), list.join("; "), past.join("\n"), ties.join(", "), NOW - 1
    );
    vec![Turn::new(Who::System, sys), Turn::new(Who::User, ask)]
}

/// The object in an answer, whatever is wrapped round it.
fn object(t: &str) -> Option<Value> {
    let (a, b) = (t.find('{')?, t.rfind('}')?);
    let s = &t[a..=b];
    serde_json::from_str(s).ok().or_else(|| {
        // a comma too many is the commonest slip
        let mut o = String::new();
        let mut hold = String::new();
        for c in s.chars() {
            match c {
                ',' => { o += &hold; hold = ",".into(); }
                c if c.is_whitespace() && !hold.is_empty() => hold.push(c),
                '}' | ']' => { hold.clear(); o.push(c); }
                c => { o += &std::mem::take(&mut hold); o.push(c); }
            }
        }
        serde_json::from_str(&o).ok()
    })
}

/// Let an answer in, as far as it agrees with the reckoning. Returns how much of it did.
fn admit(h: &mut History, c: u8, v: &Value) -> usize {
    let text = |v: &Value, most: usize| v.as_str().unwrap_or("").trim().chars().take(most).collect::<String>();
    let mut n = 0;
    let p = People {
        culture: c,
        origin: text(&v["origin"], 400), belief: text(&v["belief"], 260), taboo: text(&v["taboo"], 160), hero: text(&v["hero"], 260),
        sayings: v["sayings"].as_array().into_iter().flatten().map(|x| text(x, 140)).filter(|s| s.len() > 4).take(6).collect(),
    };
    if p.origin.len() > 10 && p.belief.len() > 6 {
        n += 1 + p.sayings.len();
        h.lore.peoples.push(p);
    }
    let find = |h: &History, name: &str| h.places.iter().find(|q| !name.is_empty() && q.name.eq_ignore_ascii_case(name.trim())).map(|q| (q.id, q.founded, q.ended));
    for l in v["legends"].as_array().into_iter().flatten().take(5) {
        let t = text(&l["text"], 420);
        if let Some((id, ..)) = find(h, l["place"].as_str().unwrap_or("")).filter(|_| t.len() > 15) {
            h.lore.legends.push((id, t));
            n += 1;
        }
    }
    for e in v["events"].as_array().into_iter().flatten().take(6) {
        let t = text(&e["text"], 420);
        let year = e["year"].as_i64().or_else(|| e["year"].as_str().and_then(|s| s.parse().ok())).unwrap_or(0);
        let Some((id, from, to)) = find(h, e["place"].as_str().unwrap_or("")) else { continue };
        let Some((d, shift)) = deed(e["kind"].as_str().unwrap_or("")) else { continue };
        // nothing happens before the first wall, or after the last lamp
        if t.len() < 15 || !(from.max(1)..NOW).contains(&year) || to.is_some_and(|y| year > y) {
            continue;
        }
        let with = e["with"].as_str().map(str::to_lowercase).filter(|w| w.len() > 3).and_then(|w| PEOPLES.iter().take(9).position(|p| { let p = p.to_lowercase(); p.contains(&w) || w.contains(p.trim_start_matches("the ")) })).filter(|o| *o != c as usize);
        let mut cultures = vec![c];
        if let Some(o) = with {
            cultures.push(o as u8);
            let k = (h.ties[c as usize][o] + shift).clamp(-1.0, 1.0);
            h.ties[c as usize][o] = k;
            h.ties[o][c as usize] = k;
        }
        h.events.push(Event { year, deed: d, cultures, place: Some(id), people: vec![], text: stop(&t) });
        n += 1;
    }
    let t = Tale { title: text(&v["tale"]["title"], 90), text: text(&v["tale"]["text"], 3000), culture: c };
    if t.text.len() > 80 {
        h.lore.tales.push(t);
        n += 1;
    }
    n
}

/// Ask for all nine peoples' memories and weave in whatever comes back sound.
pub fn weave(h: &mut History, d: &Dial, say: &(dyn Fn(&str, f32) + Sync)) -> Result<usize, String> {
    let d = Dial { most: d.most.max(1400), ..d.clone() };
    let next = AtomicUsize::new(0);
    let over = AtomicUsize::new(0);
    let got: Mutex<Vec<(u8, Value)>> = Mutex::default();
    let wrong: Mutex<Option<String>> = Mutex::default();
    let dead = AtomicBool::new(false);
    let asks: Vec<Vec<Turn>> = (0..9).map(|c| question(h, c)).collect();
    std::thread::scope(|s| {
        for _ in 0..d.abreast.clamp(1, 6) {
            s.spawn(|| loop {
                let c = next.fetch_add(1, Relaxed);
                // if nobody picks up the first time nobody will the ninth
                if c >= 9 || dead.load(Relaxed) && got.lock().is_empty() {
                    return;
                }
                say(&format!("{} is asked what it remembers", PEOPLES[c]), over.load(Relaxed) as f32 / 9.0);
                match wire::chat(&d, &asks[c], &[], 300) {
                    Ok(r) => match object(&r.text) {
                        Some(v) => {
                            if let Some(o) = v["origin"].as_str() {
                                say(o, over.load(Relaxed) as f32 / 9.0);
                            }
                            got.lock().push((c as u8, v));
                        }
                        None => *wrong.lock() = Some("The model's account could not be read.".into()),
                    },
                    Err(e) => {
                        dead.store(true, Relaxed);
                        *wrong.lock() = Some(e);
                    }
                }
                over.fetch_add(1, Relaxed);
            });
        }
    });
    let mut v = got.into_inner();
    v.sort_by_key(|x| x.0);
    let n: usize = v.iter().map(|(c, v)| admit(h, *c, v)).sum();
    h.events.sort_by_key(|e| e.year);
    if n == 0 {
        return Err(wrong.into_inner().unwrap_or_else(|| "Nothing it said could be used.".into()));
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::wire::tests::serve;
    use crate::world::map::Map;
    use serde_json::json;

    #[test]
    fn a_past_is_added_to_and_checked() {
        let m = Map::generate(5);
        let mut h = History::write(&m);
        let cap = |c: u8| h.capital(c).expect("a capital").clone();
        let (a, b) = (cap(0), cap(1));
        let (before, tie) = (h.events.len(), h.ties[0][1]);
        let (n0, n1, f0) = (a.name.clone(), b.name.clone(), a.founded);
        let (url, heard) = serve(move |_, q| {
            let ask = q["messages"][1]["content"].as_str().unwrap_or("").to_string();
            let v = if ask.contains("PEOPLE: Hearthvale") {
                // with a comma too many, and two things that cannot have happened
                format!("Here you are:\n```json\n{{\"origin\": \"We were sown, and we came up.\", \"belief\": \"that the soil listens\", \"taboo\": \"count aloud after dark\", \"hero\": \"Old Marrow, who said no\", \"sayings\": [\"Rust sleeps.\", \"Bread first.\",], \"legends\": [{{\"place\": \"{n0}\", \"text\": \"There is a door under the well. It is warm to the touch.\"}}, {{\"place\": \"Atlantis\", \"text\": \"It sank, they say, or was drained.\"}}], \"events\": [{{\"year\": {}, \"kind\": \"war\", \"place\": \"{n0}\", \"with\": \"the Crownlands\", \"text\": \"They fought nine days over a bell.\"}}, {{\"year\": {}, \"kind\": \"omen\", \"place\": \"{n0}\", \"with\": \"\", \"text\": \"The snow fell upward before the town was there.\"}}], \"tale\": {{\"title\": \"The Bell\", \"text\": \"{}\"}}}}\n```", f0 + 40, f0 - 3, "Once there was a bell. ".repeat(8))
            } else if ask.contains("PEOPLE: the Crownlands") {
                json!({ "origin": "By water, in white boats.", "belief": "that names hold the roof up", "sayings": [], "events": [{ "year": 400, "kind": "sneeze", "place": n1, "text": "Nobody knows what kind of a thing this was." }] }).to_string()
            } else { "I would rather not.".into() };
            (200, json!({ "choices": [{ "message": { "content": v } }] }))
        });
        let n = weave(&mut h, &Dial { url, abreast: 3, ..Default::default() }, &|_, _| {}).expect("woven");
        assert_eq!(heard.lock().expect("log").len(), 9);
        assert!(n >= 6, "{n}");
        assert_eq!((h.lore.peoples.len(), h.lore.legends.len(), h.lore.tales.len()), (2, 1, 1));
        assert_eq!(h.events.len(), before + 1, "only what could have happened did");
        assert!(h.ties[0][1] < tie && h.ties[1][0] == h.ties[0][1]);
        assert!(h.events.windows(2).all(|w| w[0].year <= w[1].year));
        assert!(h.lore.peoples[0].brief().contains("the soil listens"));
        assert!(weave(&mut h, &Dial { url: "http://127.0.0.1:9/v1".into(), ..Default::default() }, &|_, _| {}).is_err());
    }
}
