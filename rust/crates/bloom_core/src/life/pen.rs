//! Whatever is written down, and by whom.
//!
//! Nothing in the world that can be read is only decoration. A letter is from somebody to somebody, on a certain day, about
//! something that they remember; the ledger lies in the shop whose stock is in it; the gravestone is over one of the dead, the
//! drawing by a child who lives in the house, and the book on the shelf knows what happened two valleys away. `Desk` is
//! somebody sitting down to write: where they are, whose people they are of, and what there is to say. `Page` is what comes of it. It is
//! kept with the world from the first time anybody reads it (`llm::brain::Library`), so that it says the same tomorrow.
//! With a language model the draft goes to it to be said better, and has to come back with every name and number still in it.

use super::inkwell::{self, why};
use super::item::{self, *};
use super::mind::Goal;
use super::nights::{Feast, Mood_, FEASTS};
use super::person::{Id, *};
use super::society::*;
use super::stage::Stage;
use super::talk::{cap, compass};
use super::trek::Sort;
use crate::civ::annals::{Secret, Soul};
use crate::civ::arch::{self, *};
use crate::civ::history::{Deed as Turn, Kind as Size, NOW};
use crate::civ::names;
use crate::civ::phrase::{an, number, sentence, tidy};
use crate::civ::style::PEOPLES;
use crate::civ::telling::{Bearer, Fame};
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAYS as WEEK, DAY, MONTHS};
use crate::world::props::{p, Prop};
use serde::{Deserialize, Serialize};

/// What sort of thing it is that has writing on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Paper {
    #[default]
    Book, Letter, Diary, Note, Sign, Prices, Stone, Plaque, Poster, Scrawl, Orders, Ship, Ledger, Recipe, Drawing, Notebook, Chart, News, Board, Almanac, Slate, Post,
    // what the scrap works prints (`mill::slips`)
    Ticket, Docket, Form, Dues, Strip,
}
impl Paper {
    /// What it says over it.
    pub fn text(self) -> &'static str {
        match self {
            Paper::Book => "Book", Paper::Letter => "Letter", Paper::Diary => "Diary", Paper::Note => "Note", Paper::Sign => "Sign", Paper::Prices => "Prices", Paper::Stone => "Gravestone", Paper::Plaque => "Inscription", Paper::Poster => "Poster",
            Paper::Scrawl => "On the wall", Paper::Orders => "Orders", Paper::Ship => "Ship's papers", Paper::Ledger => "Ledger", Paper::Recipe => "Recipe", Paper::Drawing => "Drawing", Paper::Notebook => "Notebook", Paper::Chart => "Drawn map",
            Paper::News => "Newspaper", Paper::Board => "On the board", Paper::Almanac => "Almanac", Paper::Slate => "Slate", Paper::Post => "Signpost",
            Paper::Ticket => "Ticket", Paper::Docket => "Docket", Paper::Form => "Form", Paper::Dues => "Dues", Paper::Strip => "Slip",
        }
    }
    /// And the pictogram beside it.
    pub fn sign(self) -> &'static str {
        match self {
            Paper::Letter | Paper::Note | Paper::Ticket | Paper::Docket | Paper::Form | Paper::Strip => "letter", Paper::Dues => "coin", Paper::Orders => "shield", Paper::Recipe => "food", Paper::Sign | Paper::Prices => "bag", Paper::Stone => "skull", Paper::Plaque => "star", Paper::Poster => "bell", Paper::News => "news", Paper::Scrawl | Paper::Diary => "pen",
            Paper::Ship => "boat", Paper::Ledger => "coin", Paper::Drawing => "heart", Paper::Notebook | Paper::Chart | Paper::Post => "map", Paper::Slate => "terminal", _ => "book",
        }
    }
    /// Does it say what is so today, rather than what was so when it was written?
    pub fn fleeting(self) -> bool {
        matches!(self, Paper::Sign | Paper::Prices | Paper::Orders | Paper::Slate | Paper::Post | Paper::Almanac)
    }
    /// Is it worth asking for in somebody's own words?
    pub fn wordy(self) -> bool {
        matches!(self, Paper::Book | Paper::Letter | Paper::Diary | Paper::Note | Paper::Poster | Paper::News | Paper::Recipe | Paper::Notebook | Paper::Ship | Paper::Stone | Paper::Plaque | Paper::Scrawl | Paper::Board)
    }
    pub fn of(kind: u16) -> Option<Paper> {
        Some(match kind {
            p::BOOK | p::BOOK_STACK | p::BOOKCASE | p::PSALTER | p::CHAINED_BOOK | p::PAPYRUS | p::GLOBE | p::ATLAS => Paper::Book,
            p::LETTER | p::OLD_PAPERS => Paper::Letter,
            p::NEWSPAPER => Paper::News,
            p::DIARY => Paper::Diary,
            p::SIGNPOST | p::ROAD_SIGN | p::HEAD_KIOSK => Paper::Post,
            p::HANG_SIGN | p::HOURS_CARD | p::DOOR_BOARD => Paper::Sign,
            p::PRICE_SLATE | p::MENU_BOARD | p::WANTED_BOARD | p::PRICE_LIST => Paper::Prices,
            p::TOMBSTONE => Paper::Stone,
            p::BLACKBOARD | p::WHITEBOARD => Paper::Board,
            p::DATA_SLATE => Paper::Slate,
            p::ALMANAC => Paper::Almanac,
            p::PINNED_NOTE => Paper::Note,
            p::BILL => Paper::Poster,
            p::SCRAWL => Paper::Scrawl,
            p::PLAQUE => Paper::Plaque,
            p::WATCH_ORDERS => Paper::Orders,
            p::SHIP_PAPERS => Paper::Ship,
            p::LEDGER => Paper::Ledger,
            p::RECIPE_CARD => Paper::Recipe,
            p::CRAYON => Paper::Drawing,
            p::NOTEBOOK => Paper::Notebook,
            p::SKETCH_MAP => Paper::Chart,
            p::WORKS_TICKET => Paper::Ticket,
            p::WORKS_DOCKET => Paper::Docket,
            p::WORKS_FORM => Paper::Form,
            p::WORKS_DUES => Paper::Dues,
            p::DESK_SLIP => Paper::Strip,
            _ => return None,
        })
    }
    /// What it is when it lies on a table.
    pub fn prop(self) -> u16 {
        match self {
            Paper::Ticket => p::WORKS_TICKET, Paper::Docket => p::WORKS_DOCKET, Paper::Form => p::WORKS_FORM, Paper::Dues => p::WORKS_DUES, Paper::Strip => p::DESK_SLIP,
            Paper::Book => p::BOOK, Paper::Diary => p::DIARY, Paper::Note => p::PINNED_NOTE, Paper::Poster => p::BILL, Paper::Scrawl => p::SCRAWL, Paper::Plaque => p::PLAQUE, Paper::Orders => p::WATCH_ORDERS, Paper::Ship => p::SHIP_PAPERS, Paper::Ledger => p::LEDGER,
            Paper::Recipe => p::RECIPE_CARD, Paper::Drawing => p::CRAYON, Paper::Notebook => p::NOTEBOOK, Paper::Chart => p::SKETCH_MAP, Paper::News => p::NEWSPAPER, Paper::Sign => p::HOURS_CARD, Paper::Stone => p::TOMBSTONE, _ => p::LETTER,
        }
    }
}

/// Something written.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub paper: Paper,
    pub title: String,
    pub text: String,
    /// whose hand it is in: somebody living, if it is, and what they are called
    #[serde(default)]
    pub by: Id,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hand: String,
    #[serde(default)]
    pub when: f64,
    /// a town that fell silent, which it gives away, counted from 1
    #[serde(default)]
    pub gives: u16,
    /// and what lies out in the country that it tells the way to
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub finds: Vec<Find>,
    /// what has to be in it, however it is said
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub must: Vec<String>,
    /// said by a language model
    #[serde(default)]
    pub told: bool,
}
impl Page {
    /// As it stands on a thing that is carried about: what it is called, and what it says.
    pub fn bound(&self) -> String {
        format!("{}\n\n{}", self.title, self.text)
    }
}

/// Why somebody writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Why {
    /// one ought to, now and then
    #[default]
    Chat,
    Love, Debt, Invite, Warn, Confess, Complain, Thanks, Farewell, Found, Threat, Condole, Missing, Shut, Feud,
}
impl Why {
    fn lines(self) -> &'static [&'static str] {
        match self { Why::Chat => &[], Why::Love => why::LOVE, Why::Debt => why::DEBT, Why::Invite => why::INVITE, Why::Warn => why::WARN, Why::Confess => why::CONFESS, Why::Complain => why::COMPLAIN, Why::Thanks => why::THANKS, Why::Farewell => why::FAREWELL, Why::Found => why::FOUND, Why::Threat => why::THREAT, Why::Condole => why::CONDOLE, Why::Missing => why::MISSING, Why::Shut => why::SHUT, Why::Feud => why::FEUD }
    }
    /// For whoever is to say it better.
    pub fn text(self) -> &'static str {
        match self {
            Why::Chat => "an ordinary letter", Why::Love => "a love letter, shy and particular, nothing explicit", Why::Debt => "a letter about money that is owed", Why::Invite => "an invitation", Why::Warn => "a warning", Why::Confess => "a confession", Why::Complain => "a complaint to the mayor",
            Why::Thanks => "a letter of thanks", Why::Farewell => "a note left behind by people who have moved away", Why::Found => "directions to something they found, given to a friend", Why::Threat => "an anonymous threat", Why::Condole => "a letter to somebody who is grieving",
            Why::Missing => "a notice about somebody who is missing", Why::Shut => "a note on the door of a shop", Why::Feud => "a note to a neighbour",
        }
    }
}

/// Everything a letter may be about, found out beforehand by whoever has a reason to write it.
#[derive(Clone, Debug, Default)]
pub struct Matter {
    pub to: Id,
    /// something that happened, as a sentence without its stop
    pub news: String,
    pub what: String,
    pub who: String,
    pub place: String,
    pub way: String,
    pub far: String,
    pub sum: f32,
    pub inn: String,
    pub hour: f32,
    /// days from now
    pub day: u32,
    pub find: Option<Find>,
    /// it is about one of those who were made: what there was between them, and which (`petition`)
    pub tin: Option<(super::dealings::What, Id)>,
}

/// Somebody at a table with a pen.
pub struct Desk<'a> {
    pub s: &'a Society,
    pub r: Rng,
    pub place: u16,
    pub c: u8,
    pub lot: Option<(u16, u16)>,
    pub at: [f32; 3],
}

pub(super) fn clock_time(h: f32) -> String {
    let h = h.rem_euclid(24.0);
    let m = ((h.fract() * 60.0) / 30.0).round() as i32 * 30;
    let (h, m) = if m == 60 { (h as i32 + 1, 0) } else { (h as i32, m) };
    let w = |n: i32| number(((n + 11) % 12 + 1) as usize);
    match (h, m) {
        (0 | 24, 0) => "midnight".into(),
        (12, 0) => "noon".into(),
        (h, 0) => format!("{} in the {}", w(h), if h < 12 { "morning" } else if h < 18 { "afternoon" } else { "evening" }),
        (h, _) => format!("half past {}{}", w(h), if h < 12 { " in the morning" } else { "" }),
    }
}
/// How far that is, as people say it who go on foot.
pub fn walk_of(m: f32) -> String {
    match m {
        m if m < 700.0 => "ten minutes".into(),
        m if m < 1700.0 => "half an hour's walk".into(),
        m if m < 3600.0 => "an hour's walk, and a bit".into(),
        m if m < 8000.0 => format!("{:.0} kilometres, or a morning", m / 1000.0),
        m => format!("{:.0} kilometres, and take bread", m / 1000.0),
    }
}
fn list(v: &[String]) -> String {
    super::folk::list(v)
}
/// What goes into something that people make.
fn taking(r: &Recipe) -> String {
    list(&r.take.iter().map(|(i, n)| item::some(*n, item::def(*i).name)).collect::<Vec<_>>())
}

impl Society {
    /// A memory as whoever has it would write it down (`tell_as`), to go into a sentence.
    pub fn put_down(&self, m: &Memory, me: Id) -> String {
        self.tell_as(m, me).trim_end_matches('.').to_string()
    }
    /// The same, to one of those whom it is about: "you" where it was they.
    pub fn tell_to(&self, m: &Memory, me: Id, you: Id) -> String {
        let t = self.put_down(m, me);
        let n = self.name(you);
        if you == 0 || !t.contains(&n) {
            return t;
        }
        let t = t.replace(&format!("{n}'s"), "your");
        [("was", "were"), ("has", "have"), ("is", "are")].iter().fold(t, |t, (a, b)| t.replace(&format!("{n} {a} "), &format!("you {b} "))).replace(&n, "you")
    }
    /// The living place nearest to a spot in the country.
    pub fn nearest_place(&self, x: f32, z: f32) -> u16 {
        self.land.history.living().filter(|p| p.culture < 9 && p.kind != Size::Works && !self.towns[p.id as usize].folk.is_empty()).min_by(|a, b| { let d = |p: &crate::civ::history::Settlement| (p.x as f32 - x).hypot(p.z as f32 - z); d(a).total_cmp(&d(b)) }).map_or(0, |p| p.id)
    }
    /// Who sleeps under that roof.
    pub fn dwellers(&self, l: (u16, u16)) -> Vec<Id> {
        self.towns.get(l.0 as usize).map_or(vec![], |t| t.folk.iter().copied().filter(|i| !self.p(*i).made() && self.p(*i).home.is_some_and(|h| (h.town, h.lot) == l)).collect())
    }
}

impl<'a> Desk<'a> {
    pub fn new(s: &'a Society, at: [f32; 3], seed: u64) -> Desk<'a> {
        let town = s.land.town_at(at[0] as i32, at[2] as i32).map(|t| t.place).filter(|t| !s.towns[*t as usize].folk.is_empty() || s.land.history.places[*t as usize].ended.is_some());
        let place = town.unwrap_or_else(|| s.nearest_place(at[0], at[2]));
        Desk { s, r: Rng::new(hash(s.seed, &[seed as i64, 0x9E2])), place, c: s.land.history.places[place as usize].culture.min(8), lot: s.land.lot_at(at[0] as i32, at[2] as i32), at }
    }
    /// At their own table.
    pub fn of(s: &'a Society, who: Id, seed: u64) -> Desk<'a> {
        let q = s.p(who);
        Desk { s, r: Rng::new(hash(s.seed, &[seed as i64, who as i64, 0x9E3])), place: q.town, c: q.culture.min(8), lot: q.home.map(|h| (h.town, h.lot)), at: q.at }
    }
    fn here(&self) -> &'a str {
        &self.s.land.history.places[self.place as usize].name
    }
    fn folk(&self) -> &'a [Id] {
        &self.s.towns[self.place as usize].folk
    }
    pub(super) fn date(&self, t: f64) -> String {
        Clock { t, ..self.s.clock }.date()
    }
    fn weekday(&mut self) -> &'static str {
        WEEK[self.r.below(7)]
    }
    /// The next day that is kept here, within so many: how far off it is, and which.
    fn kept(&self, within: i64) -> Option<(i64, &'static Feast)> {
        let noon = (self.s.clock.day() as f64 + 0.5) * DAY;
        (0..=within).find_map(|k| Some((k, self.s.feast_at(self.place, noon + k as f64 * DAY)?)))
    }
    /// So many days ago, in the daytime.
    fn ago(&mut self, days: f32) -> f64 {
        let d = self.r.range(0.0, days) as f64;
        self.s.clock.t - d * DAY
    }
    /// The same desk with other dice, for whatever is only there because of those who were made: the rest is to read as it would have.
    fn aside(&self) -> Desk<'a> {
        Desk { s: self.s, r: self.r.clone().fork("made"), place: self.place, c: self.c, lot: self.lot, at: self.at }
    }
    fn say(&mut self, l: &[&str], slots: &[(&str, &str)]) -> String {
        sentence(&mut self.r, l, slots)
    }
    /// Somebody who was born, and lives in the house, or failing that works there, or failing that is of the place, of whom it is true.
    /// And how many of them it was between under that roof, and whoever was made and works there.
    fn born(&mut self, ok: impl Fn(&Person) -> bool) -> (Option<Id>, usize, Vec<Id>) {
        let s = self.s;
        let fit = |i: &Id| *i > PLAYER && s.p(*i).alive() && ok(s.p(*i));
        let mut v: Vec<Id> = self.lot.map_or(vec![], |l| s.dwellers(l)).into_iter().filter(|i| fit(i)).collect();
        let mut tin: Vec<Id> = vec![];
        if v.is_empty() {
            (tin, v) = self.lot.and_then(|l| s.lots.get(&l)).map_or((vec![], vec![]), |f| f.staff.iter().copied().chain([f.owner]).filter(|i| fit(i)).partition(|i| s.p(*i).made()));
        }
        let n = v.len();
        if v.is_empty() {
            v = self.folk().iter().copied().filter(|i| fit(i) && !s.p(*i).made()).collect();
        }
        let k = self.r.below(v.len());
        (v.get(k).copied(), n, tin)
    }
    /// Somebody who lives in the house, or failing that in the place, of whom it is true. (Where those who were made are at work it may be
    /// one of them. That is thrown for with other dice, so that everybody else goes on writing what they wrote.)
    fn somebody(&mut self, ok: impl Fn(&Person) -> bool) -> Option<Id> {
        let mut dice = self.r.clone().fork("made");
        let (who, n, tin) = self.born(ok);
        if dice.chance(tin.len() as f32 / (tin.len() + n).max(1) as f32) { Some(tin[dice.below(tin.len())]) } else { who }
    }
    fn grown(&mut self) -> Option<Id> {
        let c = self.s.clock;
        self.somebody(move |q| q.adult(&c))
    }
    /// The head of the place, by name.
    fn head(&self) -> String {
        let h = self.s.head_of(self.place as usize);
        if h > PLAYER { self.s.p(h).name() } else { "nobody".into() }
    }
    /// Somewhere to sit down in, by name.
    pub(super) fn inn(&mut self) -> String {
        let v: Vec<&String> = self.s.towns[self.place as usize].uses.get(Goal::Drinkup as usize).into_iter().flatten().filter_map(|l| self.s.lots.get(&(self.place, *l))).map(|f| &f.name).filter(|n| !n.is_empty()).collect();
        if v.is_empty() { "the well".into() } else { named(v[self.r.below(v.len())]) }
    }
    /// Something one can buy here, and what they ask for it.
    fn thing(&mut self) -> (&'static str, String) {
        let m = &self.s.towns[self.place as usize].market;
        let mut v: Vec<(u16, f32)> = m.goods.iter().filter(|(i, g)| g.price >= 1.0 && g.price < 200.0 && item::def(**i).name.len() < 22).map(|(i, g)| (*i, g.price)).collect();
        v.sort_by_key(|x| x.0);
        if v.is_empty() {
            return ("lamp oil", "nine coins".into());
        }
        let (i, price) = v[self.r.below(v.len())];
        (item::def(i).name, format!("{:.0} coins", price.ceil()))
    }
    fn near(&mut self) -> (u16, String, &'static str) {
        let h = &self.s.land.history;
        let me = &h.places[self.place as usize];
        if me.kept() {
            // (there is no other place)
            return (me.id, me.name.clone(), "this side of the wall");
        }
        let mut v: Vec<(i64, u16)> = h.living().filter(|p| p.id != me.id && p.culture < 9 && !matches!(p.kind, Size::Works | Size::Outpost)).map(|p| (((p.x - me.x) as i64).pow(2) + ((p.z - me.z) as i64).pow(2), p.id)).collect();
        v.sort();
        v.truncate(4);
        let id = v.get(self.r.below(v.len().max(1))).map_or(self.place, |x| x.1);
        let p = &h.places[id as usize];
        (id, p.name.clone(), compass(p.x - me.x, p.z - me.z))
    }
    /// Somebody who once lived here, and is dead: a name that is still known in the place.
    fn ancestor(&mut self) -> (String, String, i64, i64) {
        // (what is on a plate at the back of a neck is nobody's grandmother's name)
        let c = self.s.clock;
        let family = self.born(move |q| q.adult(&c)).0.map_or_else(|| names::family(self.c, &mut self.r).to_string(), |i| self.s.p(i).family.clone());
        let male = self.r.chance(0.5);
        let q = &self.s.land.history.places[self.place as usize];
        let given = if q.kept() { names::elder(male, &mut self.r) } else { names::given(self.c, male, &mut self.r) };
        let since = q.founded.max(30);
        let died = self.r.int((since + 20).min(NOW - 3) as i32, NOW as i32 - 1) as i64;
        let age = self.r.int(19, 81) as i64;
        (names::full(self.c, given, &family), given.to_string(), (died - age).max(1), died)
    }
    fn page(&self, paper: Paper, title: impl Into<String>, text: impl Into<String>) -> Page {
        Page { paper, title: title.into(), text: text.into(), when: self.s.clock.t, ..Default::default() }
    }
    /// However it is put by whoever puts it better: names stay what they are, and so do years.
    fn held(&self, mut g: Page, names: &[&str]) -> Page {
        let years = g.text.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty());
        let v: Vec<String> = names.iter().copied().filter(|n| n.chars().count() > 1 && g.text.contains(*n)).chain(years).map(str::to_string).collect();
        for x in v {
            if !g.must.contains(&x) {
                g.must.push(x);
            }
        }
        g
    }
    /// What lies about in this town that gives away another, on such a thing: in one copy out of so many.
    fn clue(&self, b: Bearer, seed: u32, of: u32) -> Option<&'a Secret> {
        if seed % of != 0 {
            return None;
        }
        let v: Vec<&Secret> = self.s.land.history.lore.clues_at(self.place).filter(|s| s.bearer == b).collect();
        (!v.is_empty()).then(|| v[(seed / of) as usize % v.len()])
    }
    fn clued(&self, mut q: Page, k: &Secret) -> Page {
        q.gives = k.place + 1;
        q.must = vec![self.s.land.history.places[k.place as usize].name.clone()];
        if matches!(q.paper, Paper::Stone | Paper::Plaque | Paper::Scrawl) { self.held(q, &[]) } else { q }
    }

    // ------------------------------------------------------------- letters

    /// What somebody has on their mind that they would tell a friend: the most vivid of it that is not about the friend.
    fn tidings(&mut self, by: Id, to: Id) -> Option<(String, bool)> {
        let now = self.s.clock.t;
        let q = self.s.p(by);
        let mut v: Vec<&Memory> = q.memory.iter().filter(|m| m.act.weigh().1 >= 0.2 && m.to != to && m.by != to && !matches!(m.act, Deed::Talked | Deed::Met)).collect();
        v.sort_by(|a, b| b.vivid(now).total_cmp(&a.vivid(now)));
        v.truncate(4);
        let m = *v.get(self.r.below(v.len().max(1)))?;
        Some((self.s.put_down(m, by), m.by == by || m.to == by))
    }

    /// From one person to another, about something.
    pub fn letter(&mut self, by: Id, why: Why, m: &Matter) -> Page {
        let s = self.s;
        let q = s.p(by);
        if q.made() {
            return super::scrawl::letter(self, by, why, m);
        }
        if m.tin.is_some() {
            return super::petition::letter(self, by, why, m);
        }
        let to = if m.to > 0 { s.p(m.to).given.clone() } else { "whoever finds this".into() };
        let c = q.culture.min(8);
        let day = self.weekday();
        let season = s.clock.season_name();
        let here = s.land.history.places[q.town as usize].name.clone();
        let (thing, price) = self.thing();
        let sum = format!("{:.0}", m.sum);
        let hour = clock_time(m.hour);
        let on = WEEK[(s.clock.day() + m.day as i64).rem_euclid(7) as usize];
        let (inn, me) = (if m.inn.is_empty() { self.inn() } else { m.inn.clone() }, q.name());
        let temple = crate::civ::telling::temple(c);
        let place = if m.place.is_empty() { here.clone() } else { m.place.clone() };
        let weekday = if why == Why::Invite { on } else { day };
        let slots: Vec<(&str, &str)> = vec![("to", &to), ("me", &me), ("season", season), ("weekday", weekday), ("thing", thing), ("price", &price), ("sum", &sum), ("hour", &hour), ("inn", &inn), ("temple", temple), ("place", &place), ("news", &m.news), ("what", &m.what), ("who", &m.who), ("way", &m.way), ("far", &m.far)];
        let bare = matches!(why, Why::Shut | Why::Missing | Why::Threat | Why::Complain | Why::Feud | Why::Farewell | Why::Warn);
        let mut v: Vec<String> = vec![];
        if !bare {
            let d = self.say(inkwell::dear(c), &slots);
            v.push(d.trim_end_matches('.').to_string());
        }
        if why == Why::Chat || !bare && self.r.chance(0.35) {
            v.push(self.say(inkwell::OPENING, &slots));
        }
        let mut must = vec![];
        if why == Why::Chat {
            if let Some((news, mine)) = self.tidings(by, m.to) {
                v.push(self.say(if mine { inkwell::OWN } else { inkwell::HEARSAY }, &[("news", &news)]));
            }
            if self.r.chance(0.7) {
                let l = super::patter::trade(q.role);
                v.push(self.r.pick(l).to_string());
            }
            let f = q.mood.top();
            v.push(self.say(inkwell::mood(if f.1 > 0.2 { f.0 } else { "" }), &slots));
        } else {
            v.push(self.say(why.lines(), &slots));
        }
        match why {
            Why::Chat => v.push(self.say(inkwell::ASKING, &slots)),
            Why::Invite => must.extend([on.to_string(), inn.trim_start_matches("the ").to_string()]),
            Why::Debt => must.push(sum.clone()),
            Why::Found => must.extend([m.way.clone(), place.clone()]),
            Why::Farewell | Why::Missing if !m.place.is_empty() || !m.who.is_empty() => must.push(if why == Why::Missing { m.who.clone() } else { place.clone() }),
            _ => {}
        }
        if !matches!(why, Why::Shut | Why::Missing | Why::Threat | Why::Feud) {
            let end = if bare { String::new() } else { self.say(inkwell::yours(c), &slots) };
            v.push(format!("{}{}{}", end.trim_end_matches('.').trim_end_matches(','), if bare { "" } else { "\n" }, if why == Why::Complain { me.clone() } else { q.given.clone() }));
        }
        if matches!(why, Why::Chat) && self.r.chance(0.3) {
            v.push(self.say(inkwell::POSTSCRIPT, &slots));
        }
        let title = match why {
            Why::Complain => format!("To the mayor of {here}"),
            Why::Shut => "On the door".into(),
            Why::Missing => "Missing".into(),
            Why::Warn if m.to == 0 => "A warning".into(),
            Why::Farewell => "Left on the door".into(),
            Why::Threat | Why::Feud => format!("To {to}"),
            _ => format!("{} to {to}", q.given),
        };
        // (nobody dates a card on a door, or signs a threat)
        if !matches!(why, Why::Shut | Why::Missing | Why::Threat | Why::Feud) {
            v.insert(0, format!("{here}, {}", self.date(s.clock.t)));
        }
        let mut g = self.page(if why == Why::Shut || bare && m.to == 0 && why != Why::Complain && why != Why::Missing { Paper::Note } else if why == Why::Missing { Paper::Poster } else if why == Why::Found { Paper::Chart } else { Paper::Letter }, title, v.join("\n\n"));
        g.by = if why == Why::Threat { 0 } else { by };
        g.hand = if why == Why::Threat { String::new() } else { q.name() };
        g.finds = m.find.iter().cloned().collect();
        g.must = must;
        g
    }

    /// A letter that lies about: from somebody here to whoever is dearest to them, of the last few weeks.
    fn stray_letter(&mut self, seed: u32) -> Page {
        if let Some(k) = self.clue(Bearer::Letter, seed, 3) {
            let p = self.page(Paper::Letter, "A letter, folded very small", format!("{}\n\n(The rest of the sheet is blank. It has been folded and unfolded a great many times.)", k.clue));
            return self.clued(p, k);
        }
        let Some(by) = self.grown() else { return self.page(Paper::Letter, "A letter", "The ink has run. One can make out 'sorry', and further down 'sorry'.") };
        let s = self.s;
        let q = s.p(by);
        let to = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive()).max_by(|x, y| (x.like + x.love).total_cmp(&(y.like + y.love))).map_or(0, |t| t.who);
        let mut g = self.letter(by, Why::Chat, &Matter { to, ..Default::default() });
        // it has lain here for a while
        let when = self.ago(30.0);
        let (was, is) = (self.date(s.clock.t), self.date(when));
        g.text = g.text.replacen(&was, &is, 1);
        g.when = when;
        g
    }

    /// A bundle of somebody's grandmother's.
    fn old_papers(&mut self, seed: u32) -> Page {
        if let Some(k) = self.clue(Bearer::Letter, seed, 2) {
            let p = self.page(Paper::Letter, "Old papers, tied with a bootlace", format!("Receipts, a lock of hair, a bill for a coat. And this:\n\n{}", k.clue));
            return self.clued(p, k);
        }
        let ((a, given, _, died), (b, to, ..)) = (self.ancestor(), self.ancestor());
        let year = died - self.r.int(1, 16) as i64;
        let (near, day) = (self.near().1, self.weekday());
        let e = { let h = &self.s.land.history; let v: Vec<&crate::civ::history::Event> = h.events.iter().filter(|e| e.cultures.contains(&self.c) && (year - 12..=year).contains(&e.year)).collect(); (!v.is_empty()).then(|| v[self.r.below(v.len())].text.trim_end_matches('.').to_string()) };
        let mut v = vec![format!("{}, {day}, {}", self.here(), year)];
        let d = self.say(inkwell::dear(self.c), &[("to", &to), ("season", "spring")]);
        v.push(d.trim_end_matches('.').to_string());
        v.push(self.say(inkwell::OPENING, &[("weekday", day), ("season", "spring"), ("place", &near)]));
        if let Some(e) = e {
            v.push(self.say(inkwell::HEARSAY, &[("news", &e)]));
        }
        v.push(self.say(inkwell::ASKING, &[("weekday", day), ("thing", "lamp oil"), ("price", "a week's pay"), ("place", &near)]));
        let end = self.say(inkwell::yours(self.c), &[]);
        v.push(format!("{}\n{given}", end.trim_end_matches('.').trim_end_matches(',')));
        let mut g = self.page(Paper::Letter, format!("Old letters: {a} to {b}"), v.join("\n\n"));
        g.hand = a;
        g
    }

    fn diary(&mut self) -> Page {
        let c = self.s.clock;
        let Some(by) = self.somebody(|q| q.age(&c) > 11.0) else { return self.page(Paper::Diary, "A diary", "Every page says the same: Nothing today.") };
        let s = self.s;
        let q = s.p(by);
        let with = s.lots.keys().next().and(q.home).map(|h| s.dwellers((h.town, h.lot))).unwrap_or_default().into_iter().find(|i| *i != by && s.p(*i).given != q.given).or(q.ties.first().map(|t| t.who).filter(|i| *i > PLAYER)).map_or("The cat".to_string(), |i| s.p(i).given.clone());
        let mut m: Vec<&Memory> = q.memory.iter().filter(|m| !matches!(m.act, Deed::Met | Deed::Talked) || m.feel.abs() > 0.3).collect();
        m.sort_by(|a, b| b.when.total_cmp(&a.when));
        let mut v: Vec<(f64, String)> = m.iter().take(3).map(|m| (m.when, cap(&s.put_down(m, by)))).collect();
        // and days on which nothing happened that anybody else would call something
        let mut t = v.last().map_or(s.clock.t, |x| x.0.min(s.clock.t));
        for _ in 0..3 {
            t -= self.r.range(0.9, 3.2) as f64 * DAY;
            let (thing, price) = self.thing();
            let day = self.weekday();
            let l = if self.r.chance(0.3) { self.r.pick(super::patter::trade(q.role)).to_string() } else { self.say(inkwell::DAYS, &[("who", &with), ("thing", thing), ("price", &price), ("weekday", day)]) };
            v.push((t, l));
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.dedup_by(|a, b| a.1 == b.1);
        let mut text: Vec<String> = v.into_iter().map(|(t, l)| format!("{}\n{}", self.date(t), tidy(&l))).collect();
        let f = q.mood.top();
        text.push(self.say(inkwell::mood(if f.1 > 0.2 { f.0 } else { "" }), &[("weekday", "Moonday")]));
        if !q.dream.is_empty() {
            text.push(format!("I want {}. I have not told anybody.", q.dream));
        }
        let mut g = self.page(Paper::Diary, format!("{}'s diary", q.given), text.join("\n\n"));
        (g.by, g.hand) = (by, q.name());
        g
    }

    // ------------------------------------------------------------- books

    /// Who wrote it, where and when: somebody long dead, or a scholar who lives here.
    fn author(&mut self) -> (Id, String, i64) {
        let c = self.s.clock;
        if self.r.chance(0.3) {
            if let Some(i) = self.somebody(|q| q.adult(&c) && matches!(q.role, Role::Scholar | Role::Scribe | Role::Teacher | Role::Librarian | Role::Priest | Role::Monk | Role::Reporter | Role::Printer) || q.adult(&c) && q.has_tag("bookish")) {
                let y = self.r.int(NOW as i32 - 9, NOW as i32) as i64;
                return (i, self.s.p(i).name(), y);
            }
        }
        let (n, _, _, died) = self.ancestor();
        let y = died - self.r.int(1, 14) as i64;
        (0, n, y.max(60))
    }

    fn history_of(&mut self, id: u16) -> (String, Vec<String>) {
        let h = &self.s.land.history;
        let q = &h.places[id as usize];
        let title = self.say(&["A Short History of {p}", "The Years of {p}, Such as They Were", "{p}: What Is Known", "What Happened at {p}", "{p}, and Whom It Has to Thank for It", "The Book of {p}"], &[("p", &q.name)]);
        let mut v: Vec<String> = h.lore.founding(id).map(str::to_string).into_iter().collect();
        let e = h.about(id);
        let from = self.r.below(e.len().saturating_sub(3).max(1));
        v.extend(e.iter().skip(from).take(4).map(|e| format!("In the year {}. {}", e.year, e.text)));
        v.extend(h.lore.bonds_of(id).take(2).map(|b| b.text.clone()));
        let souls: Vec<&Soul> = h.lore.souls_of(id).collect();
        if !souls.is_empty() {
            v.push(souls[self.r.below(souls.len())].text.clone());
        }
        if let Some(l) = h.lore.legends_of(id).next() {
            v.push(format!("It is said, and I give it for what it is worth: {l}"));
        }
        let n = self.s.souls(id as usize);
        v.push(match q.ended { Some(y) => format!("Nobody has lived there since {y}."), None if n > 0 => format!("There are {n} people there as I write this. They were asked."), None => String::new() });
        v.retain(|x| !x.is_empty());
        (title.trim_end_matches('.').to_string(), v)
    }

    /// A book: which sort, by where it stands and who reads there.
    fn book(&mut self, seed: u32) -> Page {
        for b in [Bearer::Book, Bearer::Ledger] {
            if let Some(k) = self.clue(b, seed, if b == Bearer::Book { 4 } else { 11 }) {
                let (at, line) = (self.here().to_string(), self.say(inkwell::COLOPHON, &[]).trim_end_matches('.').to_string());
                let (title, body) = if b == Bearer::Book { (format!("An old book, from {at}"), format!("Most of it is what one would expect. Then there is this.\n\n{}\n\n{line}.", k.clue)) } else { (format!("Accounts of {at}, bound"), format!("Columns, sums, a pressed fly.\n\n{}\n\nThe next page goes on with onions.", k.clue)) };
                let p = self.page(Paper::Book, title, body);
                return self.clued(p, k);
            }
        }
        let s = self.s;
        let l = &s.land.history.lore;
        let trade = self.lot.map(|l| s.drawn(l)).map(arch::kin);
        let shop = matches!(trade, Some(LIBRARY | BOOKSHOP | BINDERY | SCHOOL | ACADEMY));
        let holy = matches!(trade, Some(CHAPEL | CATHEDRAL | TEMPLE | SHRINE | MONASTERY | PAGODA));
        let work = matches!(trade.map(|a| ARCHES[a as usize].cat), Some(Cat::Craft | Cat::Works | Cat::Shop));
        // history, lives, a tale, cookery, a manual, a creed, the year, travels, proverbs, debts, the count
        let w = [1.5, 1.0, 1.4, 0.8, if work && !shop { 3.0 } else { 0.9 }, if holy { 4.0 } else { 0.5 }, if holy { 2.0 } else { 0.6 }, 1.0, 0.5, 0.9, 0.35];
        let g = self.r.weighted(&w);
        let (by, author, mut year) = self.author();
        if matches!(g, 0 | 1 | 9 | 10) {
            // whoever writes about what has happened writes after it has
            year = NOW - self.r.int(0, 8) as i64;
        }
        let here = self.here().to_string();
        let preface = self.say(inkwell::PREFACE, &[("author", &author), ("place", &here), ("year", &year.to_string())]);
        let people = PEOPLES[self.c as usize].trim_start_matches("the ").to_string();
        let mut finds = vec![];
        let mut rumour = None;
        let (title, mut v): (String, Vec<String>) = match g {
            0 => {
                let own: Vec<u16> = s.land.history.places.iter().filter(|p| p.culture == self.c && !matches!(p.kind, Size::Works | Size::Outpost) && !p.lost()).map(|p| p.id).collect();
                let id = if self.r.chance(0.45) { self.place } else { own[self.r.below(own.len())] };
                self.history_of(id)
            }
            1 => {
                let mut souls: Vec<&Soul> = l.souls.iter().filter(|q| s.land.history.places[q.place as usize].culture == self.c).collect();
                self.r.shuffle(&mut souls);
                let bad = self.r.chance(0.35);
                souls.sort_by_key(|q| (q.fame == Fame::Crime) != bad);
                souls.truncate(4);
                let n = number(souls.len());
                (self.say(if bad { &["{n} Scoundrels of {p}", "Hanged, and Why", "The Rope, Its Uses and Its Users"] } else { &["{n} Lives", "Those Who Stood Up", "People of {p} Whom It Is Safe to Mention"] }, &[("n", &n), ("p", &people)]).trim_end_matches('.').into(), souls.iter().map(|q| format!("{}, of {}\n{}", q.name, s.land.history.places[q.place as usize].name, q.text)).collect())
            }
            2 => {
                let t: Vec<_> = l.tales.iter().filter(|t| t.culture == self.c).collect();
                let t = if t.is_empty() || self.r.chance(0.2) { &l.tales[self.r.below(l.tales.len().max(1)).min(l.tales.len().saturating_sub(1))] } else { t[self.r.below(t.len())] };
                (t.title.clone(), vec![t.text.clone()])
            }
            3 => {
                let mut all: Vec<&Recipe> = RECIPES.iter().filter(|r| r.skill == Skill::Cook).collect();
                self.r.shuffle(&mut all);
                let kin = self.ancestor().1;
                let v = all.into_iter().take(4).map(|r| { let (t, k) = (item::def(r.make.0).name, taking(r)); self.say(inkwell::COOKING, &[("thing", t), ("take", &k), ("who", &author), ("kin", &kin), ("place", &here)]) }).collect();
                (self.say(&["What We Ate", "Plain Cookery for {p}", "{who}'s Kitchen, and How to Get Out of It", "Nineteen Things to Do with a Turnip, Abridged"], &[("p", &people), ("who", &kin)]).trim_end_matches('.').into(), v)
            }
            4 => {
                // whatever is made at the benches of the house, or at any
                let at: Vec<u16> = self.lot.map(|l| s.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().filter_map(|s| if let crate::civ::town::SpotKind::Bench(b) = s.what { Some(b) } else { None }).collect()).unwrap_or_default();
                let mut all: Vec<&Recipe> = RECIPES.iter().filter(|r| r.station != 0 && at.contains(&r.station)).collect();
                if all.len() < 3 {
                    let k = [Skill::Craft, Skill::Metal, Skill::Medicine, Skill::Farm, Skill::Science][self.r.below(5)];
                    all = RECIPES.iter().filter(|r| r.skill == k && r.station != 0).collect();
                }
                self.r.shuffle(&mut all);
                let what = all.first().map_or("trade", |r| r.skill.name());
                let v = all.iter().take(5).map(|r| { let (t, k) = (item::def(r.make.0).name, taking(r)); self.say(inkwell::LESSON, &[("thing", t), ("take", &k)]) }).collect();
                (self.say(&["The Principles of {w}, for Those with Ten Fingers", "{w}: A Companion", "First Steps in {w}, and Last Ones", "Mistakes in {w}"], &[("w", &cap(what))]).trim_end_matches('.').into(), v)
            }
            5 => {
                let q = l.people(self.c).cloned().unwrap_or_default();
                let mut v = vec![q.origin.clone(), format!("We hold {}", crate::civ::annals::stop(&q.belief)), format!("It is wrong to {}", crate::civ::annals::stop(&q.taboo))];
                v.extend(crate::civ::creed::CREEDS[self.c as usize].taboo.iter().filter(|t| !q.taboo.starts_with(*t)).take(3).map(|t| format!("It is wrong to {t}.")));
                if !q.hero.is_empty() { v.push(q.hero.clone()) }
                v.push("Why, is not asked. That is the last of them.".into());
                (self.say(&["What Is Held at {p}", "A Child's Book of What One Does Not Do", "The Short Creed", "Sermons, Selected for Length"], &[("p", &here)]).trim_end_matches('.').into(), v)
            }
            6 => {
                let q = l.people(self.c).cloned().unwrap_or_default();
                let mut c = q.customs.clone();
                c.sort();
                let mut v: Vec<String> = c.into_iter().map(|c| c.1).collect();
                v.extend(FEASTS.iter().filter(|f| f.culture == self.c).enumerate().map(|(i, f)| format!("On the {} of {} it is {}. {} \"{}\"", f.day, MONTHS[f.month], f.name, ["I asked what it was for.", "Somebody old explained it to me.", "This I had from a child."][i % 3], f.says)));
                v.push(format!("The year begins with {} and ends with {}. That is the custom, and nobody remembers agreeing to it.", MONTHS[0], MONTHS[11]));
                (self.say(&["The Year in {p}", "Feasts, Fasts and What to Wear to Them", "Days to Be Careful On"], &[("p", &people)]).trim_end_matches('.').into(), v)
            }
            7 => {
                // what there is to see, and really is there
                let me = &s.land.history.places[self.place as usize];
                let mut w: Vec<_> = s.land.map.wonders.iter().map(|w| (((w.x - me.x) as f32).hypot((w.z - me.z) as f32), w)).collect();
                w.sort_by(|a, b| a.0.total_cmp(&b.0));
                w.truncate(7);
                self.r.shuffle(&mut w);
                let mut v = vec![];
                for (d, w) in w.into_iter().take(3) {
                    let (way, far) = (compass(w.x - me.x, w.z - me.z), walk_of(d));
                    v.push(self.say(&["{what}. It lies {way} of {place}: {far}. [I stood before it for an hour, and then I looked at my watch, and it had been a minute|I did not go nearer than a stone's throw, and I threw the stone. I did not hear it land|One ought to see it once. I have seen it twice, which was a mistake|My guide would not look at it, and wanted paying before, not after]"], &[("what", &cap(&w.name())), ("way", way), ("place", &here), ("far", &far)]));
                    finds.push(Find { cell: (w.x >> 5, w.z >> 5), at: [w.x, w.y, w.z], what: w.name(), worth: 0.9, sort: Sort::Wonder, t: s.clock.t, ..Default::default() });
                }
                if let Some(k) = l.secrets.iter().find(|k| s.land.history.places[k.place as usize].lost() && k.at == self.place) {
                    v.push(k.clue.clone());
                    rumour = Some(k);
                }
                (self.say(&["On Foot from {p}", "Things I Have Stood In Front Of", "{who}'s Travels, with the Dull Parts Left In", "Out and Back"], &[("p", &here), ("who", &author)]).trim_end_matches('.').into(), v)
            }
            8 => {
                let mut v: Vec<String> = l.people(self.c).map_or(vec![], |q| q.sayings.clone());
                v.extend((0..9u8).filter(|c| *c != self.c).filter_map(|c| l.people(c)).filter_map(|q| q.sayings.first().map(|s| format!("{s} ({}.)", cap(PEOPLES[q.culture as usize].trim_start_matches("the "))))));
                (self.say(&["Nine Hundred Proverbs, Abridged", "What One Says", "Wisdom, by the Pound"], &[]).trim_end_matches('.').into(), vec![v.join("\n")])
            }
            9 => {
                let mut b: Vec<_> = l.bonds.iter().filter(|b| [b.a, b.b].iter().any(|i| s.land.history.places[*i as usize].culture == self.c)).collect();
                b.sort_by_key(|b| (b.a != self.place && b.b != self.place, hash(seed as u64, &[b.a as i64, b.b as i64])));
                (self.say(&["Who Owes Whom", "{p} and Its Neighbours: A Reckoning", "Old Scores, Alphabetically", "Things That Were Lent"], &[("p", &people)]).trim_end_matches('.').into(), b.iter().take(4).map(|b| format!("{} and {}, since {}.\n{}", s.land.history.places[b.a as usize].name, s.land.history.places[b.b as usize].name, b.year, b.text)).collect())
            }
            _ => {
                let mut y: Vec<i64> = s.land.history.events.iter().filter(|e| e.deed == Turn::Harvest).map(|e| e.year).collect();
                y.dedup();
                let (on, off): (Vec<i64>, Vec<i64>) = y.iter().partition(|y| **y % 37 == 11);
                let row = |v: &[i64]| v.iter().map(|y| y.to_string()).collect::<Vec<_>>().join(", ");
                ("On the Regularity of Their Coming".into(), vec![
                    format!("I have taken the years in which a town is known to have fallen silent, and set them down in a row: {}.", row(&on)),
                    "The reader may amuse himself by taking each from the next. I did. It was some time before I went to bed.".into(),
                    if off.is_empty() { "There are none that are out of step.".into() } else { format!("There are others that are out of step: {}. I asked at the office about those, and was given a cup of tea, and a post with a pension, and this is my last page.", row(&off)) },
                    format!("The next is the year {}.", (0..).map(|k| 11 + 37 * k).find(|y| *y > NOW).unwrap_or(NOW)),
                ])
            }
        };
        if g != 2 {
            v.insert(0, preface);
        }
        if self.r.chance(0.35) {
            let l = self.say(inkwell::COLOPHON, &[]);
            v.push(format!("({}.)", l.trim_end_matches('.')));
        }
        let mut q = self.page(Paper::Book, title, v.join("\n\n"));
        (q.by, q.hand, q.finds) = (by, if g == 2 { String::new() } else { author }, finds);
        // (whoever reads that far has heard of it)
        if let Some(k) = rumour { self.clued(q, k) } else { q }
    }

    // ------------------------------------------------------------- in a city that nobody has found

    /// Is that something they would have words of their own on? What is about bread or debts is the same everywhere.
    fn kept_words(&self, p: Paper) -> bool {
        matches!(p, Paper::Book | Paper::News | Paper::Notebook | Paper::Ship | Paper::Board | Paper::Poster | Paper::Chart | Paper::Almanac | Paper::Letter | Paper::Post)
    }
    /// A page out of one of their houses: of what is outside there is nothing in it but that nobody has looked.
    fn from_the_house(&mut self, paper: Paper, seed: u32) -> Page {
        let here = self.here().to_string();
        let by = self.grown();
        let (who, house) = by.map_or(("Nobody".to_string(), "Lowlamp".to_string()), |i| (self.s.p(i).given.clone(), self.s.p(i).family.clone()));
        let other = names::elder_house(&mut self.r).to_string();
        let n = number(self.r.int(9, 99) as usize);
        let slots = [("here", here.as_str()), ("who", who.as_str()), ("house", house.as_str()), ("other", other.as_str()), ("n", n.as_str())];
        let (title, body) = match paper {
            Paper::News => ("What there is to say".to_string(), self.say(inkwell::KEPT_NEWS, &slots)),
            Paper::Board | Paper::Almanac => ("What the children learn".into(), self.say(inkwell::KEPT_LESSONS, &slots)),
            Paper::Poster | Paper::Post => ("To the house".into(), self.say(inkwell::KEPT_NOTICES, &slots)),
            Paper::Letter => (format!("{who} to the house of {other}"), self.say(inkwell::KEPT_LETTERS, &slots)),
            _ => {
                let v: Vec<String> = inkwell::KEPT_BOOKS.iter().map(|b| b.0.to_string()).collect();
                let k = seed as usize % v.len();
                (v[k].clone(), inkwell::KEPT_BOOKS[k].1.iter().map(|l| self.say(&[*l], &slots)).collect::<Vec<_>>().join("\n\n"))
            }
        };
        let mut g = self.page(paper, title, body);
        if matches!(paper, Paper::Letter) {
            (g.by, g.hand) = (by.unwrap_or(0), format!("{who} {house}"));
        }
        g
    }

    // ------------------------------------------------------------- stone, walls, doors

    fn stone(&mut self, seed: u32) -> Page {
        if let Some(k) = self.clue(Bearer::Stone, seed, 4) {
            let p = self.page(Paper::Stone, "A stone apart from the others", k.clue.clone());
            return self.clued(p, k);
        }
        let s = self.s;
        // the lonely fields have nobody's names in them
        let q = &s.land.history.places[self.place as usize];
        if q.purpose == "graveyard" || q.culture >= 9 {
            let (a, b) = (self.r.int(1, 40), self.r.int(1, 99));
            let cut = if self.r.chance(0.3) { "The grass on this one has been cut." } else { "No name." };
            let g = self.page(Paper::Stone, format!("Row {a}"), format!("{b}\n\n({cut} It is the same hand on all of them, and it has not got tired.)"));
            return self.held(g, &["the same hand"]);
        }
        // (of those who were made there is nothing to lay under one; and nobody else's stone is moved for them)
        let gone: Vec<&Person> = s.people.iter().skip(2).filter(|a| !a.alive() && !a.made() && a.town == self.place).collect();
        if q.kept() {
            // (they count no years, and have nothing over their dead from any of the nine peoples. One stone in a few is over somebody whom
            // one could have known, and the others are older than anybody can say)
            let name = match gone.get(seed as usize % (gone.len() + 5)) {
                Some(a) => a.name(),
                None => { let male = self.r.chance(0.5); names::full(self.c, names::elder(male, &mut self.r), names::elder_house(&mut self.r)) }
            };
            let one = self.say(inkwell::KEPT_STONES, &[]);
            let g = self.page(Paper::Stone, name.clone(), format!("{name}\n\n{one}"));
            return self.held(g, &[&name]);
        }
        let c = &s.clock;
        let text = |d: &mut Desk, name: &str, given: &str, trade: &str, from: i64, to: i64, cause: &str, who: &str| {
            let one = if d.r.chance(0.7) { d.say(inkwell::epitaph(d.c), &[]) } else { d.say(inkwell::EPITAPH, &[("given", given), ("cause", cause), ("who", who)]) };
            format!("{name}\n{}{from} to {to}\n\n{one}", if trade.is_empty() { String::new() } else { format!("{}\n", cap(trade)) })
        };
        if !gone.is_empty() && self.r.chance(0.75) {
            let a = gone[seed as usize % gone.len()];
            let died = a.died.unwrap_or(c.t);
            let year = |t: f64| (t / DAY).floor() as i64 / c.year_days().max(1);
            let who = a.ties.iter().map(|t| t.who).find(|i| *i > PLAYER && s.p(*i).alive()).map_or("The town".to_string(), |i| s.p(i).given.clone());
            let cause = if a.cause.is_empty() { "an ordinary thing" } else { &a.cause };
            let t = text(self, &a.name(), &a.given, if matches!(a.role, Role::None | Role::Child) { "" } else { a.role.title() }, year(a.born), year(died), cause, &who);
            let g = self.page(Paper::Stone, a.name(), t);
            return Page { when: died, ..self.held(g, &[&a.name()]) };
        }
        if seed % 9 == 0 {
            let l = self.say(inkwell::UNKNOWN, &[]);
            return self.page(Paper::Stone, "A stone without a name", l);
        }
        let (name, given, from, to) = self.ancestor();
        let trade = ["", "", "baker", "miller", "of this parish", "mason", "three times mayor", "a good wife, and her husband", "carter", "seamstress", "gravedigger"][self.r.below(11)];
        let cause = *self.r.pick(&["a fever", "the winter", "a kick from a horse", "standing too near", "stairs"]);
        let kin = self.ancestor().1;
        let t = text(self, &name, &given, trade, from, to, cause, &kin);
        let g = self.page(Paper::Stone, name.clone(), t);
        self.held(g, &[&name])
    }

    /// Cut into something, for good.
    fn plaque(&mut self, seed: u32) -> Page {
        let l = &self.s.land.history.lore;
        let here = self.here().to_string();
        // in a ruin it is what the ruin has to say
        let q = &self.s.land.history.places[self.place as usize];
        if let Some(k) = l.secret_of(self.place).filter(|_| q.ended.is_some()) {
            // (where somebody still lives, nobody was in a hurry)
            let text = if q.kept() { k.truth.clone() } else { format!("{}\n\n(It has been cut by several people, one after the other, and the last of them was in a hurry.)", k.truth) };
            let p = self.page(Paper::Plaque, format!("At {here}"), text);
            return self.clued(p, k);
        }
        let souls: Vec<&Soul> = l.souls_of(self.place).filter(|s| s.fame != Fame::Crime).collect();
        if !souls.is_empty() && seed % 3 != 0 {
            let q = souls[(seed / 3) as usize % souls.len()];
            let g = self.page(Paper::Plaque, q.name.clone(), format!("{}\n\nPut up by the people of {here}.", q.text));
            return self.held(g, &[&q.name, &here]);
        }
        let wards = &self.s.land.towns[self.place as usize];
        if let Some((w, t)) = wards.ward_ix(self.at[0] as i32, self.at[2] as i32).and_then(|i| Some((wards.wards[i].name.clone(), crate::civ::annals::ward_tale(&self.s.land.history, wards, i)?))) {
            let g = self.page(Paper::Plaque, w.clone(), t);
            return self.held(g, &[&w, &here]);
        }
        let t = l.founding(self.place).unwrap_or("Here something happened. It has been decided not to say what.").to_string();
        let g = self.page(Paper::Plaque, here.clone(), t);
        self.held(g, &[&here])
    }

    fn poster(&mut self) -> Page {
        let s = self.s;
        let t = &s.towns[self.place as usize];
        let (inn, day, here) = (self.inn(), self.weekday(), self.here().to_string());
        let (thing, _) = self.thing();
        let hour = clock_time([10.0, 15.0, 19.0, 20.0, 20.5][self.r.below(5)]);
        let price = self.r.int(2, 30).to_string();
        // the watch wants somebody
        let wanted: Vec<&super::law::Charge> = t.book.iter().filter(|c| !c.done && c.price > 6.0 && c.who > 0).collect();
        if !wanted.is_empty() && self.r.chance(0.5) {
            let c = wanted[self.r.below(wanted.len())];
            let q = s.p(c.who);
            let [he, him, ..] = q.spoken_of();
            let who = match &q.droid { Some(d) => cap(&crate::life::say::art(q.sort())) + ", " + &d.describe(), None => format!("{}, {}, of about {}", if q.male { "A man" } else { "A woman" }, q.role.title(), (q.age(&s.clock) / 5.0).round() as i32 * 5) };
            let what = format!("{who}, who {} {}", c.act.verb(), if c.to > 0 { s.name(c.to) } else { "somebody".into() });
            let (name, sum) = (q.name().to_uppercase(), format!("{:.0}", c.price));
            let end = self.say(&["{sum} coins to whoever brings {him} in, or says where. {he} is not to be [spoken to|believed|fed|lent anything]"], &[("sum", &sum), ("him", him), ("he", &cap(he))]);
            let mut g = self.page(Paper::Poster, "WANTED", format!("{name}\n\n{what}.\n\n{end}\n\nThe watch, {here}"));
            g.must = vec![q.given.clone()];
            return g;
        }
        // a day that is kept is on every other wall before it comes
        if let Some((k, f)) = self.kept(5) {
            if self.r.chance(0.55) {
                let c = Clock { t: s.clock.t + k as f64 * DAY, ..s.clock };
                let what = match f.mood {
                    Mood_::Dance => "There will be music in the square, for as long as anybody is standing. Bring a cup",
                    Mood_::Remember => "One light to a house, from the evening on. Bring a name",
                    Mood_::Table => "There will be a table in the street, and supper on it. Bring a chair, and a dish that is not soup",
                };
                let (head, day) = (self.head(), format!("{} of {}", c.month_day(), MONTHS[c.month_index()]));
                let mut g = self.page(Paper::Poster, f.name.to_uppercase(), format!("{}, the {day}.\n\n{what}.\n\nThe shops will be shut, or most of them.\n\n{head}, for {here}", WEEK[c.weekday()]));
                g.must = vec![day];
                return g;
            }
        }
        // what they do in this month
        let custom = s.land.history.lore.people(self.c).and_then(|q| q.custom(s.clock.month_index())).map(str::to_string);
        if self.r.chance(0.35) {
            let (what, lines) = inkwell::DECREES[self.r.below(inkwell::DECREES.len())];
            let site = t.sites.first().map(|q| format!("{}, because {}", cap(&arch::some(arch::title(s.drawn((self.place, q.lot)), self.c))), q.why));
            let (_, near, way) = self.near();
            let (head, site) = (self.head(), site.unwrap_or_else(|| "Nothing, at present".into()));
            let x = self.say(&[lines], &[("place", &here), ("who", &head), ("near", &near), ("way", way), ("what", &site)]);
            return self.page(Paper::Poster, what, x);
        }
        let all: Vec<&(&str, &str)> = inkwell::POSTERS.iter().filter(|p| custom.is_some() || !p.1.contains("{custom}")).collect();
        let (what, lines) = **self.r.pick(&all);
        let by = self.grown();
        let who = by.map_or("The Committee".to_string(), |i| s.p(i).name());
        let x = self.say(&[lines], &[("place", &here), ("inn", &inn), ("weekday", day), ("hour", &hour), ("who", &who), ("thing", &an(thing)), ("price", &price), ("custom", custom.as_deref().unwrap_or(""))]);
        let mut g = self.page(Paper::Poster, what, x);
        (g.by, g.hand) = (by.unwrap_or(0), who);
        g
    }

    /// The little that is on a wall after dark, for whoever can read it.
    pub fn scrawl(&mut self, seed: u32) -> Page {
        if let Some(k) = self.clue(Bearer::Wall, seed, 3) {
            let p = self.page(Paper::Scrawl, "Scratched into the wall", k.clue.clone());
            return self.clued(p, k);
        }
        let s = self.s;
        if let Some(l) = super::petition::chalked(s, self.place, &mut self.aside().r) {
            return self.page(Paper::Scrawl, "On the wall", l);
        }
        let c = s.clock;
        let ward = s.land.towns[self.place as usize].ward_at(self.at[0] as i32, self.at[2] as i32).map(|w| w.kind);
        // (two who are fond of each other, and of age)
        let pair = self.folk().iter().copied().filter(|i| *i > PLAYER && s.p(*i).adult(&c)).find_map(|i| s.p(i).ties.iter().find(|t| t.love > 0.45 && t.who > PLAYER && s.p(t.who).alive() && s.p(t.who).adult(&c)).map(|t| (s.p(i).given.clone(), s.p(t.who).given.clone())));
        let (a, b) = pair.unwrap_or_else(|| (names::given(self.c, false, &mut self.r).into(), names::given(self.c, true, &mut self.r).into()));
        let given = self.grown().map_or("NOBODY".to_string(), |i| s.p(i).given.clone());
        let (inn, near, head, here) = (self.inn(), self.near().1, self.head(), self.here().to_string());
        let year = self.r.int(560, NOW as i32).to_string();
        let own = ward.is_some() && self.r.chance(0.6);
        let l = if own { inkwell::scrawls(ward) } else { inkwell::SCRAWLS };
        let x = crate::civ::phrase::phrase(&mut self.r, l, &[("a", &a), ("b", &b), ("given", &given), ("inn", inn.trim_start_matches("the ")), ("near", &near), ("who", &head), ("place", &here), ("year", &year)]);
        let g = self.page(Paper::Scrawl, "On the wall", x);
        self.held(g, &[&a, &b, &given, inn.trim_start_matches("the "), &near, &head, &here])
    }

    /// Over the door of a business: its name, whose it is, and when one may come.
    fn sign(&mut self) -> Page {
        let s = self.s;
        let Some((l, f)) = self.lot.and_then(|l| s.lots.get(&l).map(|f| (l, f))).filter(|x| !x.1.name.is_empty()) else { return self.page(Paper::Sign, "A sign", "The paint has gone. One can feel the letters with a finger: it begins with an O, or it is a face.") };
        let what = arch::title(s.drawn(l), self.c);
        let owner = if f.owner > 0 && s.p(f.owner).alive() { s.p(f.owner).name() } else { String::new() };
        // (nobody owns a town hall, whatever they think)
        let public = matches!(ARCHES[s.drawn(l) as usize].cat, Cat::Civic | Cat::Faith | Cat::Works | Cat::Mega);
        let what = if f.name.eq_ignore_ascii_case(what) { if public { "Open to everybody" } else { "Come in" } } else { what };
        let mut v = vec![format!("{}{}", cap(what), if owner.is_empty() { String::new() } else { format!(". {owner}, {}", if f.owner == PLAYER { "that is to say, you" } else if public { "in charge" } else { "proprietor" }) })];
        let (a, b) = f.open;
        if b - a >= 23.5 {
            v.push("Open day and night. Ring, if nobody comes.".into());
        } else if a != b {
            // (the same as the board by the door, for it is the same door)
            let noon = if f.noon.1 > f.noon.0 { format!(", and shut from {} until {}", clock_time(f.noon.0), clock_time(f.noon.1)) } else { String::new() };
            let rest = if f.rest < super::hours::NEVER { format!(" Not on {}{}.", crate::time::DAYS[f.rest as usize], ["", ", so do not ring", ". Bring your troubles the day after"][self.r.below(3)]) } else { String::new() };
            v.push(format!("Open from {} until {}{noon}.{rest}{}", clock_time(a), clock_time(b), if s.keeps_open(l, s.clock.t) { " It is open now.".to_string() } else { format!(" It is shut now{}.", s.feast(l.0).filter(|_| f.open_at(s.clock.t)).map_or(String::new(), |d| format!(", for {}", d.name))) }));
        }
        let m = self.say(inkwell::motto(s.drawn(l)), &[]);
        v.push(if f.says.is_empty() { m } else { tidy(&f.says) });
        if !f.once.is_empty() {
            v.push(format!("(Under the paint one can still read: {}.)", f.once));
        }
        self.page(Paper::Sign, f.name.clone(), v.join("\n\n"))
    }

    /// What there is today, and what they want for it: what one would really be asked.
    fn prices(&mut self) -> Page {
        let s = self.s;
        let Some(f) = self.lot.and_then(|l| s.lots.get(&l)) else { return self.page(Paper::Prices, "A slate", "Wiped, but not well. Something was nine, and has gone up.") };
        let m = &s.towns[self.place as usize].market;
        let mut v: Vec<String> = f.stock.iter().filter(|x| x.text.is_none()).take(11).map(|x| format!("{}, {:.1}", cap(&x.name()), (x.value() * (m.price(x.id) / x.def().value.max(0.01)).clamp(0.4, 3.5) * 1.32).max(0.2))).collect();
        v.sort();
        v.dedup();
        let note = self.r.pick(&["Ask about the meat.", "No credit. You know why, and so does he.", "Prices are as they are. Shouting is extra.", "What is crossed out is crossed out for a reason."]).to_string();
        let text = if v.is_empty() { "There is nothing today.".into() } else { format!("{}\n\n{note}", v.join("\n")) };
        self.page(Paper::Prices, if f.name.is_empty() { "What there is".to_string() } else { f.name.clone() }, text)
    }

    fn orders(&mut self) -> Page {
        let s = self.s;
        let t = &s.towns[self.place as usize];
        let c = s.clock;
        let cap_ = self.somebody(|q| q.role == Role::Captain).or_else(|| self.somebody(|q| q.role.law()));
        let captain = cap_.map_or("The captain".to_string(), |i| s.p(i).name());
        let mut v = vec![format!("{}. To be read out at every change, and not discussed.", c.date())];
        let open: Vec<String> = t.book.iter().rev().filter(|q| !q.done && q.who > 0).take(5).map(|q| format!("{}, who {} {}: {:.0} coins", s.name(q.who), q.act.verb(), if q.to > 0 { s.name(q.to) } else { "somebody".into() }, q.price)).collect();
        v.push(if open.is_empty() { "Nobody is wanted. Look again.".into() } else { format!("To be brought in:\n{}", open.join("\n")) });
        if t.alarm > 0.3 {
            v.push("There are to be two at every gate until this is taken down. Nobody is to go out by themselves, not even to where one goes by oneself.".into());
        }
        let (near, head) = (self.near().1, self.head());
        let n = number(self.r.int(3, 9) as usize);
        let mut l: Vec<usize> = (0..inkwell::STANDING.len()).collect();
        self.r.shuffle(&mut l);
        for i in l.into_iter().take(3) {
            v.push(self.say(&inkwell::STANDING[i..=i], &[("place", self.here()), ("n", &n), ("who", &head), ("near", &near)]));
        }
        v.push(captain.clone());
        let mut g = self.page(Paper::Orders, format!("Orders of the watch at {}", self.here()), v.join("\n\n"));
        (g.by, g.hand) = (cap_.unwrap_or(0), captain);
        g
    }

    fn ship(&mut self) -> Page {
        let s = self.s;
        let ship = self.r.pick(inkwell::SHIPS).to_string();
        let by = self.somebody(|q| matches!(q.role, Role::Sailor | Role::Fisher | Role::Shipwright | Role::Trader));
        let master = by.map_or_else(|| self.ancestor().0, |i| s.p(i).name());
        let me = &s.land.history.places[self.place as usize];
        let mut ports: Vec<(i64, String)> = s.land.history.living().filter(|p| p.coast && p.id != me.id && p.culture < 9 && !matches!(p.kind, Size::Works | Size::Outpost)).map(|p| (((p.x - me.x) as i64).pow(2) + ((p.z - me.z) as i64).pow(2), p.name.clone())).collect();
        ports.sort();
        ports.truncate(6);
        let from = ports.get(self.r.below(ports.len().max(1))).map_or("open sea".to_string(), |p| p.1.clone());
        let mut goods: Vec<(u16, f32)> = s.towns[self.place as usize].market.goods.iter().filter(|(i, g)| g.stock > 6.0 && item::def(**i).weight > 0.05).map(|(i, g)| (*i, g.stock)).collect();
        let salt = self.r.next_u64();
        goods.sort_by_key(|g| hash(salt, &[g.0 as i64]));
        let load: Vec<String> = goods.iter().take(4).map(|(i, n)| item::some((*n as u16 / 2).clamp(2, 90), item::def(*i).name)).collect();
        let hands = self.r.int(4, 13) as usize;
        let n = number(hands);
        let t0 = s.clock.t - self.r.range(6.0, 20.0) as f64 * DAY;
        let mut v = vec![
            format!("Of {}, {} master. Out of {from}, for {}. {} hands.", self.here(), master, self.here(), cap(&n)),
            format!("Cargo: {}. And one crate, long, marked KEEP LEVEL, for nobody by name.", if load.is_empty() { "stones".into() } else { list(&load) }),
        ];
        let mut l: Vec<usize> = (0..inkwell::VOYAGE.len()).collect();
        self.r.shuffle(&mut l);
        let mut t = t0;
        for i in l.into_iter().take(3) {
            t += self.r.range(0.7, 2.4) as f64 * DAY;
            let line = self.say(&inkwell::VOYAGE[i..=i], &[("near", &from), ("n", &n), ("ship", &ship)]);
            v.push(format!("{}. {line}", self.date(t)));
        }
        v.push(format!("Seen by the harbour office at {}. In order, as far as it goes.", self.here()));
        let mut g = self.page(Paper::Ship, format!("Papers of the {ship}"), v.join("\n\n"));
        (g.by, g.hand, g.when) = (by.unwrap_or(0), master, t);
        g
    }

    fn ledger(&mut self, seed: u32) -> Page {
        if let Some(k) = self.clue(Bearer::Ledger, seed, 3) {
            let p = self.page(Paper::Ledger, format!("A ledger, {}", self.here()), format!("Bread, so many. Oil, so much. Then:\n\n{}\n\nAnd on with the bread.", k.clue));
            return self.clued(p, k);
        }
        let s = self.s;
        let f = self.lot.and_then(|l| s.lots.get(&l)).filter(|f| f.owner > 0 && !f.name.is_empty());
        let (name, owner) = f.map_or((format!("A business at {}", self.here()), 0), |f| (f.name.clone(), f.owner));
        let mut v = vec![format!("{}\nIn the till: {:.0}. Taken since midnight: {:.0}. Paid out: {:.0}.", s.clock.date(), f.map_or(0.0, |f| f.coins), f.map_or(0.0, |f| f.took), f.map_or(0.0, |f| f.paid))];
        if let Some(f) = f {
            let w: Vec<String> = f.staff.iter().filter(|i| **i != f.owner && **i > 0).take(5).map(|i| super::petition::wage_of(s, self.lot, *i)).collect();
            if !w.is_empty() {
                v.push(format!("Wages:\n{}", w.join("\n")));
            }
            let k: Vec<String> = f.stock.iter().take(6).map(|x| format!("{}, at {:.1}", item::some(x.n, &x.name()), x.value())).collect();
            if !k.is_empty() {
                v.push(format!("On the shelves:\n{}", k.join("\n")));
            }
        }
        // whoever owes them something, and whatever else one writes in the margin
        let owe: Vec<String> = s.p(owner).ties.iter().filter(|t| t.debt > 1.0 && t.who > 0).take(3).map(|t| format!("{} owes {:.0}", s.name(t.who), t.debt)).collect();
        if !owe.is_empty() {
            v.push(owe.join("\n"));
        }
        for _ in 0..3 {
            let who = self.grown().map_or("The widow".into(), |i| s.p(i).name());
            let (thing, _) = self.thing();
            let sum = format!("{}", self.r.int(2, 40));
            let l = self.say(inkwell::ACCOUNTS, &[("who", &who), ("thing", thing), ("sum", &sum)]);
            if !v.contains(&l) {
                v.push(l);
            }
        }
        let mut g = self.page(Paper::Ledger, format!("The books of {}", named(&name)), v.join("\n\n"));
        (g.by, g.hand) = (owner, s.name(owner));
        g
    }

    fn recipe(&mut self) -> Page {
        let v: Vec<&Recipe> = RECIPES.iter().filter(|r| r.skill == Skill::Cook).collect();
        let r = v[self.r.below(v.len())];
        let c = self.s.clock;
        let by = self.somebody(|q| q.adult(&c));
        let who = by.map_or("whoever is left".to_string(), |i| self.s.p(i).given.clone());
        let kin = self.ancestor().1;
        let (t, k) = (item::def(r.make.0).name, taking(r));
        let here = self.here().to_string();
        let x = self.say(inkwell::COOKING, &[("thing", t), ("take", &k), ("who", &who), ("kin", &kin), ("place", &here)]);
        let mut g = self.page(Paper::Recipe, cap(t), x);
        g.must = r.take.iter().map(|(i, _)| item::def(*i).name.split(' ').next_back().unwrap_or("").to_string()).collect();
        (g.by, g.hand) = (by.unwrap_or(0), who);
        g
    }

    fn drawing(&mut self) -> Page {
        let s = self.s;
        let c = s.clock;
        let young = |q: &Person| (3.0..12.0).contains(&q.age(&c));
        let kid = self.somebody(young);
        let (me, age) = kid.map_or(("Nobody".to_string(), 5), |i| (s.p(i).given.clone(), s.p(i).age(&c) as i32));
        let of = |i: Id, or: &str| if i > PLAYER && s.p(i).alive() { s.p(i).given.clone() } else { or.to_string() };
        let (mum, dad) = kid.map_or(("Mum".into(), "Dad".into()), |i| (of(s.p(i).mother, "Mum"), of(s.p(i).father, "Dad")));
        let sib = kid.and_then(|i| s.p(i).ties.iter().find(|t| t.kin == Kin::Sibling && s.p(t.who).alive())).map_or("the baby".to_string(), |t| s.p(t.who).given.clone());
        let age = number(age.max(3) as usize);
        // (children of that age write as they please, and nobody corrects it)
        let x = kid.and_then(|k| super::petition::drawn(s, k, &mut self.aside().r)).unwrap_or_else(|| crate::civ::phrase::phrase(&mut self.r, inkwell::CRAYON, &[("mum", &mum), ("dad", &dad), ("sib", &sib), ("me", &me), ("age", &age)]));
        let mut g = self.page(Paper::Drawing, format!("By {me}, {age}"), x);
        (g.by, g.hand) = (kid.unwrap_or(0), me);
        g
    }

    fn news(&mut self) -> Page {
        let s = self.s;
        let here = self.here().to_string();
        let t = &s.towns[self.place as usize];
        let mut v = vec![format!("{}. Price: one coin, or what you have heard.", s.clock.date())];
        if let Some((k, f)) = self.kept(3) {
            v.push(format!("{} IT IS {}. \"{}\" The shops will be shut, or most of them.", ["TODAY", "TOMORROW", "THE DAY AFTER TOMORROW", "IN THREE DAYS"][k as usize], f.name.to_uppercase(), f.says));
        }
        let mut own: Vec<&News> = t.news.iter().rev().take(5).collect();
        let far: Vec<&News> = s.notable.iter().rev().filter(|n| n.town != self.place && s.heard_of(n.town) && !own.iter().any(|o| o.text == n.text)).take(3).collect();
        own.truncate(4);
        if own.is_empty() && far.is_empty() {
            v.push("Fair weather, and nothing to report.".into());
        }
        v.extend(own.iter().map(|n| tidy(&n.text)));
        v.extend(far.iter().map(|n| format!("FROM ELSEWHERE. {}", tidy(&n.text))));
        // what there is to say about those who were made, where there is anything
        let mut tin = self.aside();
        let inn = tin.inn();
        v.extend(super::petition::column(s, self.place, &inn, &mut tin.r));
        // what everything costs
        let mut dear: Vec<(f32, u16, f32)> = t.market.goods.iter().filter(|(i, g)| g.want > 0.5 && item::def(**i).value > 0.4).map(|(i, g)| (g.price / item::def(*i).value, *i, g.price)).collect();
        dear.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        if let (Some(a), Some(b)) = (dear.first(), dear.last()) {
            v.push(format!("AT MARKET. Dear: {}, {:.1}. Cheap: {}, {:.1}.", item::def(a.1).name, a.2, item::def(b.1).name, b.2));
        }
        if t.born + t.died + t.wed > 0 {
            v.push(format!("Since the year opened: born, {}; buried, {}; married, {}.", t.born, t.died, t.wed));
        }
        let (near, day) = (self.near().1, self.weekday());
        let who = self.grown().map_or("Somebody".into(), |i| s.p(i).name());
        v.push(self.say(inkwell::EDITORIAL, &[("place", &here), ("who", &who), ("near", &near), ("weekday", day)]));
        let (thing, price) = self.thing();
        let mut ads = vec![];
        for _ in 0..3 {
            let who = self.grown().map_or("A lady".into(), |i| s.p(i).name());
            let l = self.say(inkwell::SMALL_ADS, &[("thing", &cap(thing)), ("price", &price), ("who", &who), ("weekday", day)]);
            if !ads.contains(&l) {
                ads.push(l);
            }
        }
        v.push(format!("SMALL ADVERTISEMENTS. {}", ads.join(" ")));
        self.page(Paper::News, format!("The {here} Crier"), v.join("\n\n"))
    }

    fn almanac(&mut self) -> Page {
        let c = self.s.clock;
        let m = c.month_index();
        let mut v = vec![format!("{}, {}.", c.date(), c.season_name())];
        if let Some(q) = self.s.land.history.lore.people(self.c) {
            for (k, lead) in [(0, ""), (1, "Next: ")] {
                if let Some(t) = q.custom((m + k) % 12) {
                    v.push(format!("{lead}{t}"));
                }
            }
        }
        let s = self.s;
        let days: Vec<String> = FEASTS.iter().filter(|f| f.culture == self.c).map(|f| format!("{} {}: {}. \"{}\"", f.day, MONTHS[f.month], cap(f.name), f.says)).collect();
        if !days.is_empty() {
            v.push(format!("Days that are kept.\n{}", days.join("\n")));
        }
        v.push(format!("The market is on {}. {} is for resting.", WEEK[s.market_day(self.place)], WEEK[super::hours::rest_day(self.c) as usize]));
        v.push("Sow above the ground when the moon grows, and below it when she shrinks.\nDo not cut hair on Ashday.\nIf the hens are quiet, count them.\nIf the hens are quiet and the number is right, look up.".into());
        self.page(Paper::Almanac, "The almanac", v.join("\n\n"))
    }

    fn taught(&mut self) -> Page {
        let (_, near, way) = self.near();
        let c = self.s.clock;
        let n = self.folk().iter().filter(|i| (5.0..14.0).contains(&self.s.p(**i).age(&c))).count().max(9).to_string();
        let custom = self.s.land.history.lore.people(self.c).and_then(|q| q.customs.first().map(|c| c.1.clone())).unwrap_or_default();
        // (what is on a blackboard is as it is, capitals or none)
        let x = crate::civ::phrase::phrase(&mut self.r, inkwell::TAUGHT, &[("near", &near), ("way", way), ("n", &n), ("custom", &custom)]);
        let g = self.page(Paper::Board, "On the board", x);
        self.held(g, &[&near])
    }

    /// The notebook of somebody who went to see what is there: one that was brought home to this place.
    fn notebook(&mut self, seed: u32) -> Page {
        let s = self.s;
        let v: Vec<_> = s.journals.iter().filter(|j| j.1 == self.place).chain(s.journals.iter().filter(|j| j.1 != self.place)).filter(|j| j.3.len() > 2).take(24).collect();
        match v.get(seed as usize % v.len().max(1)) {
            Some(j) => s.notebook(j.0, j.1, j.2, &j.3, &[]),
            None => {
                let (n, _, _, y) = self.ancestor();
                self.page(Paper::Notebook, format!("The notebook of {n}, {y}"), "The first page says: If found, do not bring it back. Come and look.\n\nThe others have been wet, and dried, and wet.")
            }
        }
    }
    /// A map that somebody drew by hand: to something that somebody here has really found.
    fn chart(&mut self, seed: u32) -> Page {
        let s = self.s;
        let v: Vec<&Find> = s.towns[self.place as usize].finds.iter().filter(|f| f.worth > 0.3 && f.sort != Sort::People).collect();
        let Some(f) = v.get(seed as usize % v.len().max(1)) else { return self.page(Paper::Chart, "A drawn map", "A line, a cross, and an arrow. It does not say from where.") };
        let by = if f.by > PLAYER { f.by } else { self.grown().unwrap_or(2) };
        let m = s.matter_of(f, self.place);
        self.letter(by, Why::Found, &m)
    }
}

/// "the Reed Crown", but "Brandt's Bakery".
fn named(n: &str) -> String {
    let n = n.trim_start_matches("The ").trim_start_matches("the ");
    if n.contains("'s ") || n.contains("s' ") { n.into() } else { format!("the {n}") }
}

impl Society {
    /// What there is to tell of something found, for whoever is to go there.
    pub fn matter_of(&self, f: &Find, from: u16) -> Matter {
        let h = &self.land.history.places[from as usize];
        let (dx, dz) = (f.at[0] - h.x, f.at[2] - h.z);
        Matter { what: cap(&f.what), place: h.name.clone(), way: compass(dx, dz).into(), far: walk_of((dx as f32).hypot(dz as f32)), find: Some(f.clone()), ..Default::default() }
    }
    /// A notebook, as it was brought home; or as it was found.
    pub fn notebook(&self, who: Id, home: u16, when: f64, notes: &[String], finds: &[Find]) -> Page {
        let c = Clock { t: when, ..self.clock };
        let place = &self.land.history.places[home as usize].name;
        let mut finds: Vec<Find> = finds.to_vec();
        if finds.is_empty() {
            finds = self.towns[home as usize].finds.iter().filter(|f| f.by == who && f.t <= when + DAY && when - f.t < 30.0 * DAY).cloned().collect();
        }
        Page { paper: Paper::Notebook, title: format!("The notebook of {}, {place}, {} of {}", self.name(who), MONTHS[c.month_index()], c.year()), text: notes.join("\n\n"), by: who, hand: self.name(who), when, finds, ..Default::default() }
    }
}

impl Stage {
    /// What is written on something, by whoever wrote it. Said afresh every time: `written_on` is what remembers.
    pub fn compose(&self, q: &Prop) -> Page {
        let mut d = Desk::new(&self.soc, q.pos, hash(q.seed as u64, &[q.kind as i64]));
        if d.lot.is_none() {
            // (a sign hangs out over the street)
            d.lot = [(1.2, 0.0), (-1.2, 0.0), (0.0, 1.2), (0.0, -1.2)].iter().find_map(|(a, b)| self.soc.land.lot_at((q.pos[0] + a) as i32, (q.pos[2] + b) as i32));
        }
        let me = glam::Vec3::from(q.pos);
        match q.kind {
            p::GLOBE | p::ATLAS => {
                let v = self.round_about(me, 9);
                d.page(Paper::Book, if q.kind == p::GLOBE { "The globe" } else { "An atlas" }, format!("You put your finger on {}, and look what lies about it.\n\n{}\n\nSomebody has drawn small circles round eleven of the towns, in red. You cannot find what they have in common.", d.here(), v.join("\n")))
            }
            p::WANTED_BOARD => super::fitter::wanted(&self.soc, q),
            p::PRICE_LIST => super::fitter::prices(&self.soc, q),
            p::WORKS_TICKET | p::WORKS_DOCKET | p::WORKS_FORM | p::WORKS_DUES | p::DESK_SLIP => self.soc.a_stray_slip(q),
            p::SIGNPOST | p::ROAD_SIGN | p::HEAD_KIOSK => {
                let (here, round) = (self.soc.address(q.pos, 12.0), self.round_about(me, 4).join("\n"));
                d.page(Paper::Post, if q.kind == p::HEAD_KIOSK { "The map on the post" } else { "The signpost" }, if here.is_empty() { round } else { format!("You are {here}.\n\n{round}") })
            }
            p::DATA_SLATE => {
                let s = &self.soc;
                // (those who were made are not residents, to whoever keeps the list)
                let f: Vec<Id> = s.mortals(d.place as usize).collect();
                let text = if f.is_empty() || s.land.town_at(q.pos[0] as i32, q.pos[2] as i32).is_none() { "No signal out here. It has been looking for one for a long time.".into() } else { format!("{}\n\nResidents: {}\nAsleep: {}\nWithout a post: {}\nOverdue: 1\n\nThe last line is highlighted, and it has your photograph.", d.here(), f.len(), f.iter().filter(|i| s.errands[**i as usize].as_ref().is_some_and(|e| e.goal == Goal::Sleep)).count(), f.iter().filter(|i| s.p(**i).post.is_none()).count()) };
                d.page(Paper::Slate, "A slate, unlocked", text)
            }
            _ if self.soc.land.history.places[d.place as usize].kept() && d.kept_words(Paper::of(q.kind).unwrap_or_default()) => d.from_the_house(Paper::of(q.kind).unwrap_or_default(), q.seed),
            p::OLD_PAPERS => d.old_papers(q.seed),
            _ => match Paper::of(q.kind).unwrap_or_default() {
                Paper::Letter => d.stray_letter(q.seed),
                Paper::Diary => d.diary(),
                Paper::Note => d.note(),
                Paper::Sign => d.sign(),
                Paper::Prices => d.prices(),
                Paper::Stone => d.stone(q.seed),
                Paper::Plaque => d.plaque(q.seed),
                Paper::Poster => d.poster(),
                Paper::Scrawl => d.scrawl(q.seed),
                Paper::Orders => d.orders(),
                Paper::Ship => d.ship(),
                Paper::Ledger => d.ledger(q.seed),
                Paper::Recipe => d.recipe(),
                Paper::Drawing => d.drawing(),
                Paper::Notebook => d.notebook(q.seed),
                Paper::Chart => d.chart(q.seed),
                Paper::News => d.news(),
                Paper::Board => d.taught(),
                Paper::Almanac => d.almanac(),
                _ => d.book(q.seed),
            },
        }
    }
    /// The places nearest to a spot, and which way.
    fn round_about(&self, me: glam::Vec3, n: usize) -> Vec<String> {
        let mut v: Vec<(f32, String)> = self.soc.land.history.places.iter().filter(|p| !super::bearings::hidden(p)).map(|p| { let to = [p.x as f32, p.z as f32]; ((to[0] - me.x).hypot(to[1] - me.z), format!("{}, {}, {}", p.name, PEOPLES[p.culture as usize % PEOPLES.len()], super::closely::way(me, to))) }).filter(|v| v.0 > 60.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().take(n).map(|v| v.1).collect()
    }
}

impl Desk<'_> {
    /// A note on a door that nobody in particular is known to have written: whoever keeps the house.
    fn note(&mut self) -> Page {
        let Some(by) = self.grown() else { return self.page(Paper::Note, "A note", "BACK SOON. The ink is brown, and so is the paper.") };
        let hour = self.r.int(10, 18) as f32;
        let what = self.r.pick(&["My mother is ill", "We are at a funeral, not ours", "It is the smell", "Stock-taking"]).to_string();
        self.letter(by, Why::Shut, &Matter { hour, what, ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::phrase::whole;
    use crate::world::chunk::Store;
    use crate::world::props::{Use, COUNT_P, DEFS};
    use std::collections::HashSet;
    use std::sync::Arc;

    fn stage() -> Stage {
        Stage::new(world(5), Arc::new(Store::default()))
    }
    fn lying(kind: u16, at: [f32; 3], seed: u32) -> Prop {
        Prop { id: 5, kind, pos: at, yaw: 0.0, culture: 1, tier: 2, seed, fill: 1.0, owner: 0 }
    }
    /// The middle of the first standing lot of that kind there is, in a place where somebody lives.
    fn inside(st: &Stage, ok: impl Fn(u16) -> bool) -> ([f32; 3], (u16, u16)) {
        for (ti, t) in st.soc.land.towns.iter().enumerate().filter(|(ti, t)| st.soc.towns[*ti].folk.len() > 20 && t.culture < 9) {
            for (li, l) in t.lots.iter().enumerate() {
                let k = (ti as u16, li as u16);
                if st.soc.land.stands(k) && ok(arch::kin(st.soc.drawn(k))) && st.soc.lots.get(&k).is_some_and(|f| f.owner > 0) {
                    let (x, z) = l.stand.cell(l.stand.w / 2, l.stand.d / 2);
                    return ([x as f32 + 0.5, l.stand.y as f32 + 1.0, z as f32 + 0.5], k);
                }
            }
        }
        panic!("no such house")
    }

    /// Everything that can be read has something on it that belongs there, and there are no holes in it.
    #[test]
    fn everything_with_writing_on_it_says_something() {
        let st = stage();
        let h = &st.soc.land.history;
        let spots: Vec<[f32; 3]> = [
            h.places.iter().find(|p| p.kind == Size::Capital && p.culture == 0),
            h.places.iter().find(|p| p.kind == Size::Capital && p.culture == 5),
            h.places.iter().find(|p| p.kind == Size::Town && p.culture == 7 && p.ended.is_none()),
            h.places.iter().find(|p| p.kind == Size::Village && p.culture == 3 && p.ended.is_none()),
            h.places.iter().find(|p| p.ended.is_some() && !p.lost()),
        ].into_iter().flatten().map(|p| [p.x as f32, 70.0, p.z as f32]).chain([[40.0, 70.0, 40.0]]).collect();
        let mut all = 0;
        for k in 0..COUNT_P as u16 {
            if !matches!(DEFS[k as usize].what, Use::Read(_)) && Paper::of(k).is_none() {
                continue;
            }
            let paper = Paper::of(k).unwrap_or_else(|| panic!("nobody writes on a {}", DEFS[k as usize].name));
            let mut seen = HashSet::new();
            let mut n = 0;
            for (i, at) in spots.iter().enumerate() {
                for seed in 0..if paper.fleeting() { 4 } else { 24u32 } {
                    let g = st.compose(&lying(k, *at, seed * 977 + i as u32));
                    assert!(whole(&g.title) && whole(&g.text) && g.text.len() > 3 && !g.title.is_empty(), "{} at {i}: [{}]\n{}", DEFS[k as usize].name, g.title, g.text);
                    assert_eq!(g.paper, paper, "{}", DEFS[k as usize].name);
                    for m in &g.must {
                        assert!(format!("{} {}", g.title, g.text).to_lowercase().contains(&m.to_lowercase()), "{m:?} has to be in it:\n{}", g.text);
                    }
                    seen.insert(g.text);
                    n += 1;
                }
            }
            all += n;
            if !paper.fleeting() && !matches!(k, p::GLOBE | p::ATLAS) && !matches!(paper, Paper::Board | Paper::Plaque | Paper::Chart | Paper::Notebook | Paper::Stone) {
                assert!(seen.len() * 10 > n * 5, "{}: {} of {n} are different", DEFS[k as usize].name, seen.len());
            }
        }
        eprintln!("{all} things read");
        // and for whoever wants to read some of them
        for (kind, seed) in [(p::BOOK, 3u32), (p::BOOK, 71), (p::BOOK, 555), (p::LETTER, 4), (p::OLD_PAPERS, 5), (p::DIARY, 6), (p::NEWSPAPER, 1), (p::BILL, 12), (p::BILL, 19), (p::SCRAWL, 8), (p::PLAQUE, 4), (p::WATCH_ORDERS, 2), (p::SHIP_PAPERS, 3), (p::RECIPE_CARD, 9), (p::CRAYON, 10), (p::ALMANAC, 1), (p::BLACKBOARD, 5), (p::TOMBSTONE, 5), (p::SKETCH_MAP, 2)] {
            let g = st.compose(&lying(kind, spots[(seed % 4) as usize], seed));
            eprintln!("\n======== {} ({}): {}\n{}", DEFS[kind as usize].name, g.hand, g.title, g.text);
        }
    }

    /// The ledger is of the shop it lies in, the drawing by a child of the house, the stone over one of the dead.
    #[test]
    fn it_is_about_where_it_lies() {
        let mut st = stage();
        let (at, k) = inside(&st, |a| a == BAKERY);
        let (name, staff) = (st.soc.lots[&k].name.clone(), st.soc.lots[&k].staff.clone());
        let v: Vec<Page> = (0..9).map(|s| st.compose(&lying(p::LEDGER, at, s))).collect();
        let own: Vec<&Page> = v.iter().filter(|g| g.gives == 0).collect();
        assert!(own.iter().all(|g| g.title.contains(name.trim_start_matches("The ")) && g.text.contains("In the till")), "{name}: {:?}", own[0]);
        let w = staff.iter().find(|i| **i != st.soc.lots[&k].owner);
        assert!(w.is_none_or(|w| own[0].text.contains(&st.soc.name(*w))), "whoever works there is paid there");
        let g = st.compose(&lying(p::HANG_SIGN, at, 3));
        assert!(g.title == name && g.text.contains("Open"), "{g:?}");
        let g = st.compose(&lying(p::PRICE_SLATE, at, 3));
        assert!(st.soc.lots[&k].stock.iter().take(11).any(|x| g.text.to_lowercase().contains(&x.name().to_lowercase())), "{g:?}");
        // ---- a child's drawing
        let c = st.soc.clock;
        let kid = st.soc.people.iter().skip(2).find(|q| q.alive() && (4.0..11.0).contains(&q.age(&c)) && q.home.is_some() && q.role != Role::Stock).map(|q| (q.home.expect("a home"), q.id)).expect("a child");
        let l = &st.soc.land.towns[kid.0.town as usize].lots[kid.0.lot as usize];
        let (x, z) = l.stand.cell(l.stand.w / 2, l.stand.d / 2);
        let home = [x as f32 + 0.5, l.stand.y as f32 + 1.0, z as f32 + 0.5];
        let g = st.compose(&lying(p::CRAYON, home, 9));
        let by = st.soc.p(g.by);
        assert!((3.0..12.0).contains(&by.age(&c)) && by.home.is_some_and(|h| (h.town, h.lot) == (kid.0.town, kid.0.lot)) && g.title.contains(&by.given), "{g:?}");
        // ---- somebody who is dead
        let id = st.soc.towns[0].folk.iter().copied().find(|i| !st.soc.p(*i).made() && st.soc.p(*i).age(&c) > 30.0 && *i > PLAYER).expect("somebody");
        st.soc.die(id, "a fall from the church roof", 0);
        let q = &st.soc.land.history.places[st.soc.p(id).town as usize];
        let at = [q.x as f32, 70.0, q.z as f32];
        let name = st.soc.p(id).name();
        assert!((0..40).any(|s| { let g = st.compose(&lying(p::TOMBSTONE, at, s)); g.title == name && g.text.contains(&name) }), "{name} has no stone");
        // ---- in a city that is older than years there are none on the stones, nor anybody's name from anywhere else
        let mut r = Rng::new(3);
        let own: HashSet<&str> = (0..600).flat_map(|_| [names::elder(true, &mut r), names::elder(false, &mut r), names::elder_house(&mut r)]).collect();
        let q = st.soc.land.history.places.iter().find(|p| p.kept()).expect("a city that was never empty").clone();
        let stones = |st: &Stage| -> Vec<Page> { (0..40).map(|s| st.compose(&lying(p::TOMBSTONE, [q.x as f32, 70.0, q.z as f32], s))).collect() };
        let v = stones(&st);
        for g in &v {
            assert!(whole(&g.text) && g.text.starts_with(&g.title) && g.title.split(' ').all(|w| own.contains(w)) && !g.text.contains(|c: char| c.is_ascii_digit()) && g.must == [g.title.clone()], "{g:?}");
        }
        eprintln!("{}", v.iter().take(5).map(|g| g.text.replace('\n', " / ")).collect::<Vec<_>>().join("\n"));
        assert!(v.iter().map(|g| &g.text).collect::<HashSet<_>>().len() > 20, "it is the same stone again and again");
        // (nor are there any in a bundle of old papers; and whoever a dish is from was one of them)
        let others: HashSet<&str> = (0..600).flat_map(|_| [names::given(q.culture, true, &mut r), names::given(q.culture, false, &mut r)]).collect();
        for s in 0..40 {
            let [old, dish] = [p::OLD_PAPERS, p::RECIPE_CARD].map(|k| st.compose(&lying(k, [q.x as f32, 70.0, q.z as f32], s)));
            assert!(whole(&old.text) && !old.text.contains(|c: char| c.is_ascii_digit()), "{old:?}");
            assert!(!dish.text.split(|c: char| !c.is_alphabetic()).any(|w| others.contains(w)), "{dish:?}");
        }
        // (and whoever dies there has one like the others)
        let id = st.soc.towns[q.id as usize].folk[0];
        st.soc.die(id, "an ordinary evening", 0);
        let (name, v) = (st.soc.p(id).name(), stones(&st));
        assert!(v.iter().any(|g| g.title == name) && v.iter().any(|g| g.title != name) && v.iter().all(|g| !g.text.contains(|c: char| c.is_ascii_digit())), "{name}: {:?}", v.iter().map(|g| &g.title).collect::<Vec<_>>());
    }

    /// What is written about a day or an hour is what is so: the calendar people really keep, and the hours the door really keeps.
    #[test]
    fn the_paper_and_the_door_say_the_same() {
        let mut st = stage();
        let (at, k) = inside(&st, |a| a == BAKERY);
        let c = st.soc.land.towns[k.0 as usize].culture;
        let f = FEASTS.iter().find(|f| f.culture == c).expect("they keep something");
        let set = |st: &mut Stage, off: i64, hour: f64| {
            let m = st.soc.clock.month as i64;
            st.soc.clock.t = ((st.soc.clock.year() * 12 + f.month as i64) * m + f.day.min(m) - 1 - off) as f64 * DAY + hour * crate::time::HOUR;
        };
        set(&mut st, 2, 10.0);
        let read = |st: &Stage, kind: u16, seed: u32| st.compose(&lying(kind, at, seed));
        let day = format!("{} of {}", f.day, MONTHS[f.month]);
        let g = read(&st, p::ALMANAC, 1);
        assert!(g.text.contains(&cap(f.name)) && g.text.contains(MONTHS[f.month]), "{}", g.text);
        let g = read(&st, p::NEWSPAPER, 1);
        assert!(g.text.contains(&format!("THE DAY AFTER TOMORROW IT IS {}.", f.name.to_uppercase())), "{}", g.text);
        let bills: Vec<Page> = (0..40).map(|s| read(&st, p::BILL, s)).filter(|g| g.title == f.name.to_uppercase()).collect();
        assert!(bills.len() > 6 && bills.iter().all(|g| g.text.contains(&day) && whole(&g.text)), "{} bills: {:?}", bills.len(), bills.first());
        eprintln!("{}\n\n{}", bills[0].title, bills[0].text);
        set(&mut st, 30, 10.0);
        assert!((0..40).all(|s| read(&st, p::BILL, s).title != f.name.to_uppercase()), "a month too early");
        // ---- and the shop
        let staff = st.soc.lots[&k].staff.clone();
        assert!(!staff.is_empty());
        let day = st.soc.clock.weekday();
        {
            let f = st.soc.lots.get_mut(&k).expect("a baker");
            (f.open, f.noon, f.rest) = ((8.0, 18.0), (12.0, 14.0), ((day + 1) % 7) as u8);
        }
        let g = read(&st, p::HOURS_CARD, 3);
        eprintln!("{}\n{}", g.title, g.text);
        assert!(g.text.contains("from eight in the morning until six in the evening, and shut from noon until two in the afternoon") && g.text.contains(&format!("Not on {}", WEEK[(day + 1) % 7])) && g.text.contains("It is open now"), "{}", g.text);
        st.soc.clock.t += 3.0 * crate::time::HOUR;
        assert!(read(&st, p::HOURS_CARD, 3).text.contains("It is shut now."), "at one everybody eats");
        st.soc.clock.t += 21.0 * crate::time::HOUR;
        assert!(read(&st, p::HOURS_CARD, 3).text.contains("It is shut now."), "and tomorrow nobody comes");
        set(&mut st, 0, 10.0);
        st.soc.lots.get_mut(&k).expect("a baker").rest = super::super::hours::NEVER;
        let g = read(&st, p::HOURS_CARD, 3);
        assert_eq!(g.text.contains(&format!("It is shut now, for {}.", f.name)), !super::super::nights::serves_feasts(st.soc.arch(k)), "{}", g.text);
    }

    #[test]
    fn the_time_as_people_say_it() {
        for (h, t) in [(0.0, "midnight"), (12.0, "noon"), (9.0, "nine in the morning"), (17.0, "five in the afternoon"), (20.0, "eight in the evening"), (19.5, "half past seven"), (8.5, "half past eight in the morning"), (24.0, "midnight")] {
            assert_eq!(clock_time(h), t, "{h}");
        }
    }
}
