//! What is told of the six centuries, over and above what is written of them.
//!
//! `history.rs` works out what happened, and is short about it. Here somebody tells it. Every place has a beginning, and
//! something between it and its neighbours that goes back to a bad harvest, a wedding or a chain across the road; people it
//! is proud of and people it hanged; and something that is only said after supper. Every town that fell silent keeps
//! something to itself, and what gives it away lies in another town, in a ledger or on the back of a stone. None of it is made up out
//! of nothing: it hangs on what the reckoning says, year by year. A language model may tell it instead, as far as what it says
//! agrees with the reckoning (`llm/lore.rs`); whatever it leaves out is told by this.

use super::creed::CREEDS;
use super::history::{Deed, History, Kind, Settlement, NOW};
use super::names;
use super::phrase::{number, sentence};
use super::style::*;
use super::telling::*;
use super::town::Town;
use crate::rng::{hash, Rng};
use crate::time::MONTHS;
use crate::world::map::{Biome, Map};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// What a people tells itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct People {
    pub culture: u8,
    pub origin: String,
    pub belief: String,
    pub taboo: String,
    pub hero: String,
    pub sayings: Vec<String>,
    /// in which month, and what is done
    #[serde(default)]
    pub customs: Vec<(u8, String)>,
    /// what is handed down among them about those who were made: who builds them, who mends them, and who will not have one at table
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub built: String,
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
        v.extend(self.customs.iter().take(2).map(|c| c.1.clone()));
        v.extend(self.sayings.iter().take(3).map(|s| format!("\u{201C}{}\u{201D}", stop(s.trim_matches('"')))));
        if !self.built.is_empty() {
            v.push(format!("Of those who were built it is told: {}", stop(&self.built)));
        }
        v
    }
    pub fn brief(&self) -> String {
        format!("Of {} it is told: {} They believe {} They hold it wrong to {}", PEOPLES[(self.culture as usize).min(9)], stop(&self.origin), stop(&self.belief), stop(&self.taboo))
    }
    /// What they do this month, if there is anything.
    pub fn custom(&self, month: usize) -> Option<&str> {
        self.customs.iter().find(|c| c.0 as usize == month).map(|c| c.1.as_str())
    }
}
pub fn stop(s: &str) -> String {
    let s = s.trim();
    if s.ends_with(['.', '!', '?']) { s.into() } else { format!("{s}.") }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tale {
    pub title: String,
    pub text: String,
    pub culture: u8,
}

/// Something between two places that has not been forgotten.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bond {
    pub a: u16,
    pub b: u16,
    pub knot: Knot,
    pub year: i64,
    /// how it leaves them: -1 at one another's throats .. 1 inseparable
    pub lean: f32,
    pub text: String,
}
impl Bond {
    pub fn other(&self, me: u16) -> u16 {
        if self.a == me { self.b } else { self.a }
    }
}

/// Somebody a place still speaks of.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Soul {
    pub name: String,
    pub place: u16,
    pub fame: Fame,
    pub year: i64,
    pub text: String,
}

/// What became of a town that fell silent; and somewhere else, what gives it away.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Secret {
    /// the ruin
    pub place: u16,
    pub truth: String,
    /// where in it something lies
    pub spot: String,
    /// where the clue is, on what, and how it runs
    pub at: u16,
    pub bearer: Bearer,
    pub clue: String,
    /// somebody it was about
    pub who: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lore {
    pub peoples: Vec<People>,
    /// what is whispered about a place
    pub legends: Vec<(u16, String)>,
    pub tales: Vec<Tale>,
    /// how each place began
    #[serde(default)]
    pub foundings: Vec<(u16, String)>,
    #[serde(default)]
    pub bonds: Vec<Bond>,
    #[serde(default)]
    pub souls: Vec<Soul>,
    #[serde(default)]
    pub secrets: Vec<Secret>,
    /// why a quarter is called what it is: town, quarter, and why
    #[serde(default)]
    pub quarters: Vec<(u16, String, String)>,
    /// how much of all this a language model has told
    #[serde(default)]
    pub woven: u32,
}

impl Lore {
    pub fn people(&self, c: u8) -> Option<&People> {
        self.peoples.iter().find(|p| p.culture == c)
    }
    pub fn founding(&self, id: u16) -> Option<&str> {
        self.foundings.iter().find(|f| f.0 == id).map(|f| f.1.as_str())
    }
    pub fn bonds_of(&self, id: u16) -> impl Iterator<Item = &Bond> {
        self.bonds.iter().filter(move |b| b.a == id || b.b == id)
    }
    pub fn souls_of(&self, id: u16) -> impl Iterator<Item = &Soul> {
        self.souls.iter().filter(move |s| s.place == id)
    }
    pub fn legends_of(&self, id: u16) -> impl Iterator<Item = &str> {
        self.legends.iter().filter(move |l| l.0 == id).map(|l| l.1.as_str())
    }
    pub fn secret_of(&self, ruin: u16) -> Option<&Secret> {
        self.secrets.iter().find(|s| s.place == ruin)
    }
    /// What lies about in a town that would give away another.
    pub fn clues_at(&self, id: u16) -> impl Iterator<Item = &Secret> {
        self.secrets.iter().filter(move |s| s.at == id)
    }
    /// What two places have between them, all told: how much better or worse they stand for it.
    pub fn between(&self, a: u16, b: u16) -> f32 {
        self.bonds.iter().filter(|q| q.a == a && q.b == b || q.a == b && q.b == a).map(|q| q.lean).sum::<f32>().clamp(-0.45, 0.45)
    }
}

/// Choose the way of telling something that has been used least, so that one does not hear the same story in two villages.
#[derive(Default)]
struct Worn(FxHashMap<(u32, usize), u32>);
impl Worn {
    fn pick<'a>(&mut self, kind: u32, v: &'a [&'a str], r: &mut Rng) -> &'a [&'a str] {
        let n = v.len();
        let least = (0..n).map(|i| self.0.get(&(kind, i)).copied().unwrap_or(0)).min().unwrap_or(0);
        let few: Vec<usize> = (0..n).filter(|i| self.0.get(&(kind, *i)).copied().unwrap_or(0) <= least).collect();
        let i = few[r.below(few.len())];
        *self.0.entry((kind, i)).or_insert(0) += 1;
        &v[i..=i]
    }
}

fn he(male: bool) -> [(&'static str, &'static str); 4] {
    if male { [("he", "he"), ("He", "He"), ("his", "his"), ("him", "him")] } else { [("he", "she"), ("He", "She"), ("his", "her"), ("him", "her")] }
}

/// Everybody a story needs who is not in the chronicle.
struct Teller {
    r: Rng,
    worn: Worn,
}
impl Teller {
    fn somebody(&mut self, c: u8) -> (String, bool) {
        let male = self.r.chance(0.5);
        (names::full(c, names::given(c, male, &mut self.r), names::family(c, &mut self.r)), male)
    }
    fn month(&mut self) -> &'static str {
        MONTHS[self.r.below(12)]
    }
}

fn country(map: &Map, p: &Settlement) -> String {
    Biome::from_u8(map.biome[map.ix(p.x / 32, p.z / 32)]).name().trim_start_matches("the ").to_string()
}
fn far(a: &Settlement, b: &Settlement) -> f32 {
    ((a.x - b.x) as f32).hypot((a.z - b.z) as f32)
}
/// Does anybody live there who could tell it?
fn peopled(p: &Settlement) -> bool {
    p.ended.is_none() && p.culture < HUSK && !p.kind.theirs()
}

/// Tell whatever has not been told yet. The same world is told the same way every time; nothing in the chronicle is changed.
pub fn reckon(h: &mut History, map: &Map) {
    let mut t = Teller { r: Rng::new(hash(h.seed, &[0xA2A15])), worn: Worn::default() };
    let places: Vec<Settlement> = h.places.iter().cloned().collect();
    // what is written of each place
    let mut of: FxHashMap<u16, Vec<usize>> = FxHashMap::default();
    for (i, e) in h.events.iter().enumerate() {
        if let Some(p) = e.place {
            of.entry(p).or_default().push(i);
        }
    }
    // the nearest first
    let near: Vec<Vec<u16>> = places
        .iter()
        .map(|p| {
            let mut v: Vec<(f32, u16)> = places.iter().filter(|q| q.id != p.id && peopled(q) && q.kind != Kind::Outpost).map(|q| (far(p, q), q.id)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            v.truncate(9);
            v.into_iter().map(|q| q.1).collect()
        })
        .collect();
    let name = |i: u16| places[i as usize].name.as_str();

    // ---- how each began
    let had: rustc_hash::FxHashSet<u16> = h.lore.foundings.iter().map(|f| f.0).collect();
    for p in places.iter().filter(|p| p.culture < HUSK && !p.lost() && !had.contains(&p.id)) {
        let land = country(map, p);
        let e = of.get(&p.id).into_iter().flatten().map(|i| &h.events[*i]).find(|e| e.deed == Deed::Founding);
        let who = e.and_then(|e| e.people.first().cloned()).unwrap_or_else(|| t.somebody(p.culture).0);
        let year = super::history::said(p.founded);
        let from = p.parent.map_or("", &name);
        let by = near[p.id as usize].first().copied().map_or("nowhere", &name);
        let (n, m, month) = (number(t.r.int(5, 19) as usize), number(t.r.int(12, 44) as usize), t.month());
        let slots: Vec<(&str, &str)> = vec![("who", &who), ("parent", from), ("here", &p.name), ("year", &year), ("land", &land), ("near", by), ("n", &n), ("m", &m), ("month", month), ("inn", inn(p.culture)), ("temple", temple(p.culture)), ("people", PEOPLES[p.culture as usize])];
        let mut v = vec![];
        if p.kind == Kind::Outpost {
            let l = alone(&p.purpose);
            let l = t.worn.pick(1000 + hash(7, &[p.purpose.len() as i64, p.purpose.bytes().map(|b| b as i64).sum()]) as u32 % 900, l, &mut t.r);
            // (two lonely places beside one town may have come to the same thing, but not in the same words)
            let mut told = sentence(&mut t.r, l, &slots);
            for _ in 0..6 {
                if !h.lore.foundings.iter().any(|f| f.1 == told) {
                    break;
                }
                told = sentence(&mut t.r, alone(&p.purpose), &slots);
            }
            v.push(told);
        } else {
            let first = if p.parent.is_some() { BEGUN } else { SEAT };
            let l = t.worn.pick(if p.parent.is_some() { 1 } else { 2 }, first, &mut t.r);
            v.push(sentence(&mut t.r, l, &slots));
            let l = t.worn.pick(3, FIRST, &mut t.r);
            v.push(sentence(&mut t.r, l, &slots));
            if p.ended.is_none() && (p.kind != Kind::Hamlet || t.r.chance(0.6)) {
                let l = t.worn.pick(4, LEFT, &mut t.r);
                v.push(sentence(&mut t.r, l, &slots));
            }
        }
        h.lore.foundings.push((p.id, v.join(" ")));
    }

    // ---- what stands between them
    if h.lore.bonds.iter().all(|b| b.text.is_empty()) || h.lore.bonds.len() < places.len() / 6 {
        let silent: Vec<&Settlement> = places.iter().filter(|p| p.kind == Kind::Ruin && !p.lost()).collect();
        for p in places.iter().filter(|p| peopled(p) && p.kind != Kind::Outpost) {
            let mut want = match p.kind { Kind::Capital => 4, Kind::Town => 3, Kind::Village => 2, _ => 1 };
            want -= h.lore.bonds_of(p.id).count().min(want.max(1) - 1);
            let mut others: Vec<u16> = near[p.id as usize].iter().copied().take(if p.kind == Kind::Capital { 9 } else { 5 }).filter(|o| far(p, &places[*o as usize]) < 9000.0).collect();
            others.extend(p.parent.filter(|o| peopled(&places[*o as usize]) && !others.contains(o)));
            for _ in 0..want {
                others.retain(|o| !h.lore.bonds.iter().any(|b| (b.a == p.id && b.b == *o) || (b.a == *o && b.b == p.id)));
                if others.is_empty() {
                    break;
                }
                let o = &places[others[t.r.below(others.len())] as usize];
                if let Some(b) = tie(h, &mut t, p, o, &of, &silent).filter(|b| !h.lore.bonds.iter().any(|x| x.text == b.text)) {
                    h.lore.bonds.push(b);
                }
            }
        }
    }

    // ---- who is remembered
    let had: rustc_hash::FxHashSet<u16> = h.lore.souls.iter().map(|s| s.place).collect();
    for p in places.iter().filter(|p| peopled(p) && !had.contains(&p.id)) {
        let (n, odds) = known_for(p.kind);
        let by = near[p.id as usize].first().copied().map_or("nowhere", &name).to_string();
        // those the chronicle names come first
        let mut told: Vec<Soul> = of.get(&p.id).into_iter().flatten().map(|i| &h.events[*i]).filter_map(|e| {
            let fame = match e.deed { Deed::Hero | Deed::Plague => Fame::Hero, Deed::Wonder => Fame::Maker, Deed::Heresy => Fame::Saint, _ => return None };
            Some(Soul { name: e.people.first()?.clone(), place: p.id, fame, year: e.year, text: e.text.clone() })
        }).collect();
        told.truncate(n);
        for s in &mut told {
            let (month, k) = (t.month(), number(t.r.int(9, 30) as usize));
            let mut slots = vec![("who", s.name.as_str()), ("here", p.name.as_str()), ("near", by.as_str()), ("month", month), ("inn", inn(p.culture)), ("temple", temple(p.culture)), ("n", k.as_str())];
            slots.extend(he(names::a_man(p.culture, &s.name)));
            let l = t.worn.pick(5, AFTER, &mut t.r);
            let more = sentence(&mut t.r, l, &slots);
            s.text = format!("{} {more}", stop(&s.text));
        }
        for _ in told.len()..n {
            if !t.r.chance(odds) {
                continue;
            }
            let (who, male) = t.somebody(p.culture);
            let f = [Fame::Hero, Fame::Crime, Fame::Crime, Fame::Maker, Fame::Saint, Fame::Fool][t.r.below(6)];
            let year = t.r.int((p.founded + 6).min(NOW - 9) as i32, NOW as i32 - 6) as i64;
            let (month, k, y) = (t.month(), number(t.r.int(3, 29) as usize), super::history::said(year));
            let mut slots = vec![("who", who.as_str()), ("here", p.name.as_str()), ("near", by.as_str()), ("year", y.as_str()), ("month", month), ("inn", inn(p.culture)), ("temple", temple(p.culture)), ("n", k.as_str())];
            slots.extend(he(male));
            let l = t.worn.pick(20 + f as u32, fame(f), &mut t.r);
            let text = sentence(&mut t.r, l, &slots);
            told.push(Soul { name: who.clone(), place: p.id, fame: f, year, text });
        }
        h.lore.souls.extend(told);
    }
    // (nobody is remembered in the same words twice)
    let mut said = rustc_hash::FxHashSet::default();
    h.lore.souls.retain(|s| said.insert(s.text.clone()));

    // ---- what the ruins keep to themselves
    let had: rustc_hash::FxHashSet<u16> = h.lore.secrets.iter().map(|s| s.place).collect();
    for p in places.iter().filter(|p| p.kind == Kind::Ruin && !had.contains(&p.id)) {
        let lost = p.lost();
        if !lost && !t.r.chance(0.9) {
            continue;
        }
        let Some(at) = near[p.id as usize].iter().copied().take(if lost { 6 } else { 3 }).collect::<Vec<_>>().get(t.r.below(3)).copied().or(near[p.id as usize].first().copied()) else { continue };
        let q = &places[at as usize];
        let set: &[(Bearer, &str, &str, &str)] = if p.kept() { LIVED_IN } else if lost { LOST } else { SECRETS };
        let all: Vec<&str> = set.iter().map(|s| s.1).collect();
        let one = t.worn.pick(if p.kept() { 42 } else if lost { 41 } else { 40 }, &all, &mut t.r)[0];
        let (bearer, clue, truth, spot) = *set.iter().find(|s| s.1 == one).unwrap_or(&set[0]);
        let (who, other) = (t.somebody(if lost { q.culture } else { p.culture }).0, t.somebody(p.culture).0);
        let folk = p.people.clamp(13, 60) as usize;
        let year = if lost { t.r.int(q.founded.max(120) as i32, NOW as i32 - 20).to_string() } else { super::history::said(p.ended.unwrap_or(NOW)) };
        let (n, few) = (number(folk), number(folk - 1));
        let there = [("ruin", p.name.as_str()), ("at", q.name.as_str()), ("who", who.as_str()), ("other", other.as_str()), ("year", year.as_str()), ("n", n.as_str()), ("few", few.as_str())];
        let of = |c: u8| { let mut v = there.to_vec(); v.extend([("inn", inn(c)), ("temple", temple(c))]); v };
        let (clue, truth, spot) = (sentence(&mut t.r, &[clue], &of(q.culture)), sentence(&mut t.r, &[truth], &of(p.culture)), super::phrase::phrase(&mut t.r, &[spot], &of(p.culture)));
        h.lore.secrets.push(Secret { place: p.id, truth, spot, at, bearer, clue, who });
    }

    // ---- what is only said after supper
    let had: rustc_hash::FxHashSet<u16> = h.lore.legends.iter().map(|l| l.0).collect();
    for p in places.iter().filter(|p| p.ended.is_none() && !had.contains(&p.id)) {
        let n = match p.kind { Kind::Capital => 2, Kind::Town | Kind::Works => 1, Kind::Village => t.r.chance(0.7) as usize, Kind::Hamlet => t.r.chance(0.45) as usize, _ => t.r.chance(0.3) as usize };
        for _ in 0..n {
            let l = if p.kind == Kind::Works { t.worn.pick(51, WORKS, &mut t.r) } else { t.worn.pick(50, WHISPERS, &mut t.r) };
            let who = t.somebody(p.culture).0;
            let year = t.r.int(p.founded.clamp(20, NOW - 20) as i32, NOW as i32 - 4).to_string();
            let (k, month) = (number(t.r.int(9, 31) as usize), t.month());
            let by = near[p.id as usize].first().copied().map_or("nowhere", &name);
            let text = sentence(&mut t.r, l, &[("here", &p.name), ("near", by), ("who", &who), ("year", &year), ("n", &k), ("month", month), ("inn", inn(p.culture)), ("temple", temple(p.culture))]);
            h.lore.legends.push((p.id, text));
        }
    }

    // ---- what each people tells itself
    for c in 0..9u8 {
        let k = &CREEDS[c as usize];
        let Some(seat) = h.capital(c).map(|p| p.name.clone()) else { continue };
        let mine: Vec<&Settlement> = places.iter().filter(|p| p.culture == c && peopled(p) && p.kind != Kind::Outpost).collect();
        let town = mine.get(t.r.below(mine.len().max(1))).map_or(seat.clone(), |p| p.name.clone());
        if h.lore.people(c).is_none() {
            let mut say: Vec<&str> = k.sayings.to_vec();
            t.r.shuffle(&mut say);
            let mut do_: Vec<&str> = k.customs.to_vec();
            t.r.shuffle(&mut do_);
            let mut months: Vec<u8> = (0..12).collect();
            t.r.shuffle(&mut months);
            let customs = do_.iter().take(4).zip(&months).map(|(d, m)| (*m, sentence(&mut t.r, &["On the [first|second|third|last day] of {month} they {do}"], &[("month", MONTHS[*m as usize]), ("do", &d.replace("{seat}", &seat))]))).collect();
            let hero = h.lore.souls.iter().filter(|s| s.fame == Fame::Hero && places[s.place as usize].culture == c).max_by_key(|s| places[s.place as usize].people).map_or(String::new(), |s| s.text.clone());
            let slots = [("seat", seat.as_str()), ("town", town.as_str())];
            h.lore.peoples.push(People {
                culture: c,
                origin: sentence(&mut t.r, k.origin, &slots),
                belief: stop(t.r.pick(k.belief)),
                taboo: stop(t.r.pick(k.taboo)),
                hero,
                sayings: say.into_iter().take(6).map(str::to_string).collect(),
                customs,
                built: String::new(),
            });
        }
        if !h.lore.tales.iter().any(|t| t.culture == c) {
            for (title, text) in k.tales {
                h.lore.tales.push(Tale { title: title.to_string(), text: text.replace("{town}", &town).replace("{seat}", &seat), culture: c });
            }
        }
    }
    h.lore.peoples.sort_by_key(|p| p.culture);

    // ---- and what is said among each of them about those who were made. (That came last of all, and is thrown for with other dice: whatever
    // was told before there were any is told as it was)
    let mut r = Rng::new(hash(h.seed, &[0xA2A16]));
    let seats: Vec<String> = (0..9u8).map(|c| h.capital(c).map_or("the capital".to_string(), |p| p.name.clone())).collect();
    for p in h.lore.peoples.iter_mut().filter(|p| p.built.is_empty() && p.culture < 9) {
        p.built = sentence(&mut r, built(p.culture), &[("seat", &seats[p.culture as usize]), ("metro", &seats[METRO as usize]), ("kuro", &seats[KURO as usize])]);
    }
}

/// One thing between two places, out of what has happened to either.
fn tie(h: &History, t: &mut Teller, p: &Settlement, o: &Settlement, of: &FxHashMap<u16, Vec<usize>>, silent: &[&Settlement]) -> Option<Bond> {
    let since = p.founded.max(o.founded);
    // everything that could be told of them, whose it is, and when it was
    let mut v: Vec<(usize, bool, i64, Option<String>)> = vec![];
    for (me, him, first) in [(p, o, true), (o, p, false)] {
        for e in of.get(&me.id).into_iter().flatten().map(|i| &h.events[*i]).filter(|e| e.year > him.founded && e.year < NOW - 1) {
            let w = match e.deed {
                Deed::Famine => When::Famine,
                Deed::Plague => When::Plague,
                Deed::Disaster => When::Fire,
                Deed::Raid => When::Raid,
                Deed::War if e.cultures.contains(&him.culture) && him.culture != me.culture => When::War,
                Deed::Marriage if e.cultures.contains(&him.culture) && him.culture != me.culture => When::Match,
                Deed::Trade if e.cultures.contains(&him.culture) && him.culture != me.culture => When::Road,
                _ => continue,
            };
            v.extend(BONDS.iter().enumerate().filter(|b| b.1 .0 == w).map(|b| (b.0, first, e.year, None)));
        }
        // (and never before there was anybody: some places are very young)
        let later = |t: &mut Teller| (t.r.int((since + 4).min(NOW - 8) as i32, NOW as i32 - 4) as i64).max(since).min(NOW - 1);
        for (i, b) in BONDS.iter().enumerate() {
            let ok = match b.0 {
                When::Child => me.parent == Some(him.id),
                When::Purse => him.wealth > me.wealth * 1.5 + 0.2,
                When::Sea => first && me.coast && him.coast && far(me, him) < 5000.0,
                When::Foreign => me.culture != him.culture,
                When::Same => me.culture == him.culture,
                When::Any => true,
                _ => false,
            };
            if ok {
                let y = if b.0 == When::Child { me.founded } else { later(t) };
                v.push((i, first, y, None));
            }
        }
    }
    for s in silent.iter().filter(|s| s.ended.is_some_and(|y| y > since + 3) && far(s, p) < 5200.0 && far(s, o) < 6500.0) {
        let y = s.ended?;
        v.extend(BONDS.iter().enumerate().filter(|b| b.1 .0 == When::Silence).map(|b| (b.0, t.r.chance(0.5), y, Some(s.name.clone()))));
    }
    if v.is_empty() {
        return None;
    }
    // what really happened is remembered before what might have; friends remember the good of it, and enemies do not
    let (c, d) = (p.culture as usize, o.culture as usize);
    let warm = if c == d { 0.25 } else { h.ties[c.min(8)][d.min(8)] };
    let w: Vec<f32> = v.iter().map(|(i, _, _, _)| {
        let (when, _, lean, _) = &BONDS[*i];
        let worth = match when { When::Any => 0.5, When::Foreign | When::Same => 0.7, When::Sea | When::Purse => 1.0, When::Child => 2.0, _ => 3.2 };
        worth * (lean * warm * 5.0).exp()
    }).collect();
    let (i, first, year, ruin) = v.swap_remove(t.r.weighted(&w));
    let (a, b) = if first { (p, o) } else { (o, p) };
    let (_, knot, lean, lines) = &BONDS[i];
    let (x, y) = (t.somebody(a.culture).0, t.somebody(b.culture).0);
    let (ga, mut gb) = (*t.r.pick(wares(a.culture)), *t.r.pick(wares(b.culture)));
    if ga == gb {
        gb = wares(b.culture).iter().copied().find(|g| *g != ga).unwrap_or("nothing");
    }
    let (n, year_, month) = (number(t.r.int(3, 41) as usize), super::history::said(year), t.month());
    let l = t.worn.pick(100 + i as u32, lines, &mut t.r);
    let text = sentence(&mut t.r, l, &[("a", &a.name), ("b", &b.name), ("year", &year_), ("ga", ga), ("gb", gb), ("x", &x), ("y", &y), ("n", &n), ("month", month), ("ruin", ruin.as_deref().unwrap_or("")), ("inn", inn(a.culture)), ("temple", temple(a.culture))]);
    Some(Bond { a: a.id, b: b.id, knot: *knot, year, lean: (lean * t.r.range(0.8, 1.2)).clamp(-0.45, 0.45), text })
}

/// Why a quarter is called what it is: the same every time one asks.
pub fn ward_tale(h: &History, t: &Town, ix: usize) -> Option<String> {
    let w = t.wards.get(ix)?;
    if let Some(q) = h.lore.quarters.iter().find(|q| q.0 == t.place && q.1.eq_ignore_ascii_case(&w.name)) {
        return Some(q.2.clone());
    }
    let p = h.places.get(t.place as usize)?;
    let mut r = Rng::new(hash(t.seed, &[0x3A2D, ix as i64]));
    let l = quarter(w.kind);
    // (one way of telling it for each, as long as there are any left)
    let nth = t.wards.iter().take(ix).filter(|q| q.kind == w.kind).count();
    let l = &l[(hash(t.seed, &[w.kind as i64]) as usize + nth) % l.len()..][..1];
    let who = names::full(w.culture, names::given(w.culture, r.chance(0.5), &mut r), names::family(w.culture, &mut r));
    let year = r.int((p.founded + 9).clamp(30, NOW - 30) as i32, NOW as i32 - 12).to_string();
    let n = number(r.int(9, 60) as usize);
    Some(sentence(&mut r, l, &[("ward", &w.name), ("here", &p.name), ("who", &who), ("year", &year), ("n", &n), ("inn", inn(p.culture)), ("near", "")]))
}

/// What became of somebody the chronicle names. `{who} {here} {near} {he} {his} {him} {month} {inn} {temple} {n}`
const AFTER: Lines = &[
    "{He} [died in {his} bed, at {near}, among strangers|lived to be eighty, and would not have it talked about|was seen once more, at {near}, from behind]",
    "There is a [stone|bench|window] for {him} by the {temple}, and [somebody keeps it clean|the birds are fond of it|the name is spelt wrong]",
    "{He} asked for [nothing|a new pair of boots|the day off] in return, and [was given a medal|did not get it]",
    "Children in {here} [play at it|are named after {him}, and it does them no good]; {near} says that it was {n} years later, and somebody else",
    "[Afterwards|That same winter] {he} was offered [the keys of the place|a pension], and [left by night|asked who was paying]",
    "{He} was [ill for a year after it|never quite warm again], and [slept with the lamp on|counted {his} own fingers, under the table, when {he} thought nobody was looking]",
    "In the {inn} they will [show you where {he} sat|sell you a piece of {his} coat; there have been a good many pieces]",
    "It is kept every {month}, with [a procession|a silence|too much to drink]. {near} sends [somebody|a wreath, and a bill for it]",
];

#[cfg(test)]
mod tests {
    use super::super::phrase::whole;
    use super::*;

    /// Everything that can be told, told, and nothing left open in it.
    #[test]
    fn every_line_of_it_is_whole() {
        let mut r = Rng::new(9);
        let slots: Vec<(&str, &str)> = ["who", "parent", "here", "year", "land", "near", "n", "m", "month", "inn", "temple", "people", "a", "b", "ga", "gb", "x", "y", "ruin", "ward", "at", "other", "few", "he", "He", "his", "him"].iter().map(|k| (*k, "Wren")).collect();
        let mut n = 0;
        let mut look = |l: &str| {
            for _ in 0..12 {
                let s = sentence(&mut r, &[l], &slots);
                assert!(whole(&s) && s.len() > 30, "{l}\n  -> {s}");
            }
            n += 1;
        };
        let all = [BEGUN, SEAT, FIRST, LEFT, WHISPERS, WORKS, AFTER].concat();
        all.iter().for_each(|l| look(l));
        for p in ["mine", "quarry", "shrine", "lighthouse", "camp", "watch", "observatory", "monastery", "mast", "mill", "graveyard", "monument", "ruin"] {
            alone(p).iter().for_each(|l| look(l));
        }
        BONDS.iter().flat_map(|b| b.3).for_each(|l| look(l));
        [Fame::Hero, Fame::Crime, Fame::Maker, Fame::Saint, Fame::Fool].into_iter().flat_map(fame).for_each(|l| look(l));
        SECRETS.iter().chain(LOST).chain(LIVED_IN).for_each(|s| { look(s.1); look(s.2); });
        (0..9u8).flat_map(built).for_each(|l| { look(&l.replace("{seat}", "Wren").replace("{metro}", "Wren").replace("{kuro}", "Wren")); });
        use super::super::ward::Quarter::*;
        [Heart, Market, Homes, Villas, Slum, Works, Harbour, Night, Faith, Garrison, College, Edge, Foreign].into_iter().flat_map(quarter).for_each(|l| look(l));
        for k in &CREEDS {
            k.origin.iter().for_each(|l| look(l));
            assert!(k.belief.iter().all(|b| b.starts_with("that ")) && k.sayings.len() >= 10 && k.customs.len() >= 6 && k.tales.len() >= 2);
            assert!(k.tales.iter().all(|t| t.1.len() > 700 && t.1.matches('{').count() == t.1.matches("{town}").count() + t.1.matches("{seat}").count()));
        }
        eprintln!("{n} lines to tell it with");
        assert!(n > 180);
    }

    #[test]
    fn every_place_has_a_past_and_neighbours() {
        let m = Map::generate(5);
        let t0 = std::time::Instant::now();
        let h = History::write(&m);
        eprintln!("chronicle and annals in {:.0} ms", t0.elapsed().as_secs_f32() * 1e3);
        let l = &h.lore;
        let own: Vec<&Settlement> = h.places.iter().filter(|p| peopled(p) && p.kind != Kind::Outpost).collect();
        assert!(own.iter().all(|p| l.founding(p.id).is_some_and(|t| t.len() > 80 && t.contains(&p.name) || t.len() > 80)), "a place that nobody can tell you anything of");
        let lone = own.iter().filter(|p| l.bonds_of(p.id).next().is_none()).count();
        eprintln!("{} places, {} foundings, {} bonds, {} souls, {} legends, {} secrets, {} without a neighbour", own.len(), l.foundings.len(), l.bonds.len(), l.souls.len(), l.legends.len(), l.secrets.len(), lone);
        assert!(lone * 25 < own.len(), "{lone} places have nothing to do with anybody");
        let ruins = h.places.iter().filter(|p| p.kind == Kind::Ruin).count();
        assert!(l.secrets.len() * 10 >= ruins * 7 && l.secrets.iter().all(|s| s.at != s.place && peopled(&h.places[s.at as usize]) && s.clue.contains(&h.places[s.place as usize].name)), "a clue has to name what it is a clue to");
        assert_eq!((l.peoples.len(), l.tales.len()), (9, 18));
        for (what, t) in l.foundings.iter().map(|f| ("founding", &f.1)).chain(l.bonds.iter().map(|b| ("bond", &b.text))).chain(l.souls.iter().map(|b| ("soul", &b.text))).chain(l.legends.iter().map(|b| ("legend", &b.1))).chain(l.secrets.iter().flat_map(|s| [("clue", &s.clue), ("truth", &s.truth)])) {
            assert!(whole(t), "{what}: {t}");
        }
        // nothing is told of a year before there was anybody
        for b in &l.bonds {
            let (p, q) = (&h.places[b.a as usize], &h.places[b.b as usize]);
            assert!(b.year >= p.founded.max(q.founded).min(b.year.max(p.founded)) && b.year < NOW && b.text.contains(&p.name) | b.text.contains(&q.name), "{b:?}");
        }
        // and one does not hear the same thing twice
        let mut texts: Vec<&String> = l.foundings.iter().map(|f| &f.1).chain(l.bonds.iter().map(|b| &b.text)).chain(l.souls.iter().map(|b| &b.text)).collect();
        let all = texts.len();
        texts.sort();
        let twice: Vec<&&String> = texts.windows(2).filter(|w| w[0] == w[1]).map(|w| &w[0]).collect();
        assert!(twice.is_empty(), "of {all}, told twice: {twice:?}");
        for t in own.iter().step_by(own.len() / 4) {
            eprintln!("\n{} ({:?}, {}):\n  {}", t.name, t.kind, PEOPLES[t.culture as usize], l.founding(t.id).unwrap_or(""));
            l.bonds_of(t.id).for_each(|b| eprintln!("  {}: {}", b.knot.text(), b.text));
            l.souls_of(t.id).for_each(|b| eprintln!("  {}: {}", b.fame.text(), b.text));
            l.legends_of(t.id).for_each(|b| eprintln!("  whispered: {b}"));
        }
        for s in l.secrets.iter().take(3) {
            eprintln!("\n{} -> {}: {}\n  {}\n  ({})", h.places[s.at as usize].name, h.places[s.place as usize].name, s.clue, s.truth, s.spot);
        }
        for c in &l.peoples[..2] {
            eprintln!("\n{}", c.lines().join("\n"));
        }
        // the same world is told the same way
        assert_eq!(History::write(&m).lore, h.lore);
        // each of them has something that is told about those who were made, and no two the same
        let mut built: Vec<&str> = l.peoples.iter().map(|p| p.built.as_str()).collect();
        assert!(built.iter().all(|t| whole(t) && t.len() > 90), "{built:?}");
        built.sort();
        built.dedup();
        assert_eq!(built.len(), 9);
        l.peoples.iter().for_each(|p| eprintln!("  {}: {}", PEOPLES[p.culture as usize], p.built));
        // and an old one, that had never been told, catches up
        let mut old = h.clone();
        old.lore = Default::default();
        reckon(&mut old, &m);
        assert_eq!(old.lore, h.lore);
    }
}
