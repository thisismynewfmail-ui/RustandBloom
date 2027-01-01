//! Finding one's way about, and going there.
//!
//! A chart shows where the hills are. Who lives between them one has to find out: by walking in, by seeing
//! smoke from a ridge, or by being told. `Bearings` is what the player has found out, together with what they
//! have pinned to the glass and written in the back of the book. What sort of place each one is, and how large,
//! is not written down anywhere but looked up as it is today (`sort_of`), for a village with a pit is a mining
//! town the week the pit is sunk.
//!
//! And a place one has been to one can go to again without watching every step of the road. It is a journey all
//! the same (`Trip`): it takes as long as it takes, the world lives through every hour of it, whoever is with one
//! comes too, and at the end of it one stands on one's own feet in a street, under the sky.

use super::tidings::Tone;
use super::item::{self, What};
use super::live::React;
use super::mind::{self, Goal};
use super::person::{Id, *};
use super::society::{Find, Society};
use super::stage::{Event, Stage};
use super::talk::compass;
use crate::civ::arch::{self, *};
use crate::civ::history::{History, Kind as Size, Settlement};
use crate::civ::land::{node, unbend, Land};
use crate::civ::own::machina;
use crate::civ::style::*;
use crate::civ::town::{PLAZA_T, ROAD, WALK};
use crate::time::HOUR;
use crate::world::block::{self, *};
use crate::world::chunk::Column;
use crate::world::gen::Generator;
use crate::world::map::SEA;
use glam::{Vec2, Vec3};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

// ------------------------------------------------------------- what is known

/// How well the player knows a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ken {
    /// never heard of it
    #[default]
    Not,
    /// somebody has said that it is there
    Told,
    /// seen it, from a hill or a road
    Seen,
    /// been in it
    Been,
}

/// Something written into the back of the map: a settlement, or a spot in the country.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub place: Option<u16>,
    pub at: [f32; 2],
    pub name: String,
}

/// A pin in the glass. It shows on the compass as well.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub id: u32,
    pub at: [f32; 2],
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Bearings {
    /// by place
    pub ken: Vec<Ken>,
    /// landmarks one has stood in front of, by their number in `Map::wonders`
    pub sights: Vec<u16>,
    pub books: Vec<Book>,
    pub pins: Vec<Pin>,
    pub next: u32,
    /// how close one last looked, so that one looks as closely the next time
    pub zoom: f32,
    /// the way one has come, a map cell at a time
    pub trail: Vec<(u16, u16)>,
}

/// So many pins and pages, and no more.
const PINS: usize = 60;
const PAGES: usize = 80;
/// How much of one's own way one remembers.
const TRAIL: usize = 1200;

impl Bearings {
    pub fn of(&self, place: u16) -> Ken {
        self.ken.get(place as usize).copied().unwrap_or_default()
    }
    /// Know a place as well as this, or better. Whether that is news.
    pub fn learn(&mut self, place: u16, k: Ken) -> bool {
        if self.ken.len() <= place as usize {
            self.ken.resize(place as usize + 1, Ken::Not);
        }
        let was = self.ken[place as usize];
        self.ken[place as usize] = was.max(k);
        k > was
    }
    pub fn pin(&mut self, at: [f32; 2], name: String) -> u32 {
        self.next += 1;
        self.pins.push(Pin { id: self.next, at, name });
        if self.pins.len() > PINS {
            self.pins.remove(0);
        }
        self.next
    }
    /// Take out the pin nearest to a spot, if there is one so near.
    pub fn unpin(&mut self, at: [f32; 2], within: f32) -> bool {
        let far = |p: &Pin| (p.at[0] - at[0]).hypot(p.at[1] - at[1]);
        let near = self.pins.iter().enumerate().min_by(|a, b| far(a.1).total_cmp(&far(b.1))).filter(|p| far(p.1) <= within).map(|p| p.0);
        near.map(|i| self.pins.remove(i)).is_some()
    }
    /// Write an address down, or strike it out if it is there already. Whether it is there now.
    pub fn book(&mut self, b: Book) -> bool {
        let same = |x: &Book| if b.place.is_some() { x.place == b.place } else { x.place.is_none() && (x.at[0] - b.at[0]).hypot(x.at[1] - b.at[1]) < 24.0 };
        if let Some(i) = self.books.iter().position(same) {
            self.books.remove(i);
            return false;
        }
        self.books.push(b);
        if self.books.len() > PAGES {
            self.books.remove(0);
        }
        true
    }
}

/// Where androids are taken apart, as it stands on the map: a recycling centre in one town, a reclamation yard in another.
#[derive(Clone, Debug, PartialEq)]
pub struct Yard {
    pub lot: (u16, u16),
    /// its door
    pub at: [f32; 2],
    /// what is written over it
    pub name: String,
    /// and what there is to say about it
    pub note: String,
}

// ------------------------------------------------------------- what sort of place

/// What one would call a place if one had to choose a sign for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sort {
    Metropolis,
    City,
    Town,
    Village,
    Hamlet,
    Fortress,
    Monastery,
    Mining,
    Fishing,
    Farm,
    Industrial,
    Camp,
    Ruins,
    /// the Husbandry's
    Works,
    /// what the cuckoos have grown (`life/nest`): everybody has it on their map as soon as it is there, for at night one sees the light over it, and nobody goes
    Nest,
}
impl Sort {
    pub const ALL: [Sort; 15] = [Sort::Metropolis, Sort::City, Sort::Town, Sort::Village, Sort::Hamlet, Sort::Fortress, Sort::Monastery, Sort::Mining, Sort::Fishing, Sort::Farm, Sort::Industrial, Sort::Camp, Sort::Ruins, Sort::Works, Sort::Nest];
    pub fn text(self) -> &'static str {
        match self {
            Sort::Metropolis => "metropolis",
            Sort::City => "city",
            Sort::Town => "town",
            Sort::Village => "village",
            Sort::Hamlet => "hamlet",
            Sort::Fortress => "fortress",
            Sort::Monastery => "monastery",
            Sort::Mining => "mining town",
            Sort::Fishing => "fishing town",
            Sort::Farm => "farm town",
            Sort::Industrial => "industrial town",
            Sort::Camp => "camp",
            Sort::Ruins => "ruins",
            Sort::Works => "works",
            Sort::Nest => "alien nest",
        }
    }
}

/// What sort of place it is, by what stands in it and who is there, and how large: 0 a fire and a tent, 1 a hamlet,
/// 2 a village, 3 a town, 4 a city, 5 a metropolis.
pub fn sort_of(land: &Land, ti: usize, folk: usize) -> (Sort, u8) {
    let p = &land.history.places[ti];
    let t = &land.towns[ti];
    // (where towns are laid out for as many as live there now, it takes more of them to be called a city)
    let set = &land.map.set;
    let (most, many) = if set.plans == 0 { (260, 150) } else { let k = set.crowd.clamp(0.3, 4.0); ((1900.0 * k) as usize, (420.0 * k) as usize) };
    let size = match t.kind {
        Size::Capital => if folk >= most || matches!(p.culture, METRO | KURO) { 5 } else { 4 },
        Size::Town => if folk >= many { 4 } else { 3 },
        Size::Village => 2,
        Size::Hamlet => 1,
        Size::Ruin => match t.lots.len() { 0..=9 => 1, 10..=34 => 2, 35..=79 => 3, _ => 4 },
        Size::Works | Size::Nest => 3,
        Size::Outpost => 0,
    };
    match t.kind {
        Size::Ruin if folk > 0 => return (Sort::Town, 3),
        Size::Ruin => return (Sort::Ruins, size),
        Size::Works => return (Sort::Works, size),
        Size::Nest => return (Sort::Nest, size),
        _ => {}
    }
    match p.purpose.as_str() {
        "mine" | "quarry" => return (Sort::Mining, size),
        "shrine" | "monastery" => return (Sort::Monastery, size),
        "watch" => return (Sort::Fortress, size),
        "lighthouse" => return (Sort::Fishing, size),
        "mill" => return (Sort::Farm, size),
        "ruin" | "graveyard" | "monument" => return (Sort::Ruins, size),
        "mast" | "observatory" => return (Sort::Industrial, size),
        "camp" => return (Sort::Camp, size),
        _ => {}
    }
    if size >= 4 {
        return (if size == 5 { Sort::Metropolis } else { Sort::City }, size);
    }
    // what it lives by, if somebody has settled that
    use crate::civ::terms::Calling;
    match p.calling {
        Calling::Mining | Calling::Quarry => return (Sort::Mining, size),
        Calling::Fishing | Calling::Port => return (Sort::Fishing, size),
        Calling::Farming | Calling::Herding | Calling::Wine => return (Sort::Farm, size),
        Calling::Industry | Calling::Timber => return (Sort::Industrial, size),
        Calling::Garrison => return (Sort::Fortress, size),
        Calling::Pilgrims => return (Sort::Monastery, size),
        Calling::Camp => return (Sort::Camp, size),
        _ => {}
    }
    // and what there is more of than there would have to be
    let [mut pit, mut net, mut farm, mut mill, mut wall, mut bell] = [0.0f32; 6];
    let mut roofs = 0.0f32;
    for (i, l) in t.lots.iter().enumerate() {
        if !land.stands((ti as u16, i as u16)) {
            continue;
        }
        roofs += 1.0;
        match arch::kin(l.order.works_as()) {
            MINE_HEAD | QUARRY => pit += 1.0,
            WHARF | FISHERY | BOATYARD | LIGHTHOUSE => net += 1.0,
            FIELD | ORCHARD | PASTURE | GREENHOUSE => farm += 0.6,
            BARN | WINDMILL | WATERMILL | DAIRY | GRANARY | COOP | STABLE | APIARY => farm += 1.0,
            FACTORY | FOUNDRY | GENERATOR | GLASSWORKS | WAREHOUSE => mill += 1.0,
            RECYCLER | ANDROID_FACTORY => mill += 0.35,
            POTTERY | SAWMILL | MASON | TANNERY | SOAPWORKS | SMITHY => mill += 0.35,
            MEGA_KEEP | BARRACKS => wall += 2.0,
            WATCHTOWER | GATEHOUSE => wall += 0.7,
            MONASTERY | CATHEDRAL | PAGODA => bell += 2.0,
            TEMPLE | SHRINE | CHAPEL => bell += 0.5,
            _ => {}
        }
    }
    // how much of one thing it takes before a place is known for it
    let share = |n: f32, much: f32| n / roofs.max(6.0) / much;
    let mut v = [
        (Sort::Mining, share(pit, 0.028) + if p.culture == DEEP { 0.3 } else { 0.0 }),
        (Sort::Fishing, share(net, 0.05) * if p.coast { 1.0 } else { 0.5 }),
        (Sort::Farm, share(farm, match size { 1 => 0.105, 2 => 0.195, _ => 0.13 })),
        (Sort::Industrial, share(mill, 0.042)),
        (Sort::Fortress, share(wall, 0.048) + if p.culture == GRAU { 0.1 } else { 0.0 }),
        (Sort::Monastery, share(bell, 0.10)),
    ];
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    if v[0].1 >= 1.0 {
        return (v[0].0, size);
    }
    (match size { 3 => Sort::Town, 2 => Sort::Village, 1 => Sort::Hamlet, _ => Sort::Camp }, size)
}

/// Older than anybody who could say whose it was.
pub fn hidden(p: &Settlement) -> bool {
    p.lost()
}

/// What the people of a place tell of themselves, for whoever picks it on the map. Of a lost city that is nothing: `culture` says in whose
/// style it was built, and not who lived there, or does yet.
pub fn folklore(h: &History, place: u16) -> Vec<String> {
    h.places.get(place as usize).filter(|p| !hidden(p)).and_then(|p| h.lore.people(p.culture)).map_or(vec![], |q| q.lines())
}

// ------------------------------------------------------------- going there

/// What takes one there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum By {
    Foot,
    Coach,
    /// the bicycle or the cart one is sitting in
    Wheels,
}
impl By {
    /// Metres in an hour of the world's time, nights and halts and all.
    pub fn pace(self) -> f32 {
        match self {
            By::Foot => 420.0,
            By::Wheels => 760.0,
            By::Coach => 1050.0,
        }
    }
}

/// What it would be to go somewhere from here.
#[derive(Clone, Debug, Default)]
pub struct Quote {
    /// by road, in metres
    pub far: f32,
    /// hours on one's own feet, or in the saddle if one sits in one
    pub foot: f32,
    pub wheels: bool,
    /// hours in a coach, and what that costs; or why there is none
    pub coach: Option<(f32, f32)>,
    pub no_coach: &'static str,
    /// why one cannot go at all
    pub why: Option<String>,
    /// the way, for drawing it
    pub line: Vec<[f32; 2]>,
}

/// Somebody on the way to somewhere, with the world going by.
#[derive(Clone, Debug)]
pub struct Trip {
    pub to: u16,
    pub by: By,
    pub hours: f32,
    pub left: f32,
    pub far: f32,
    pub line: Vec<[f32; 2]>,
    /// who comes too: people, beasts, and what one rides
    pub with: Vec<Id>,
    pub beasts: Vec<Id>,
    pub wheels: Option<u32>,
    /// what there is to tell about it
    pub notes: Vec<String>,
    /// one is there: this is where one stands
    pub at: Option<Vec3>,
    meal: f32,
    lodged: i64,
}
impl Trip {
    /// How much of it is behind one.
    pub fn done(&self) -> f32 {
        (1.0 - self.left / self.hours.max(0.01)).clamp(0.0, 1.0)
    }
    /// Where one is, along the way.
    pub fn whereabouts(&self) -> [f32; 2] {
        along(&self.line, self.done())
    }
}

/// A point so far along a line.
pub fn along(line: &[[f32; 2]], k: f32) -> [f32; 2] {
    let all: f32 = line.windows(2).map(|w| gap(w[0], w[1])).sum();
    let mut left = all * k.clamp(0.0, 1.0);
    for w in line.windows(2) {
        let d = gap(w[0], w[1]);
        if left <= d {
            let t = left / d.max(0.01);
            return [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
        }
        left -= d;
    }
    line.last().copied().unwrap_or_default()
}
fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The way by road from a spot to a settlement, and whether there is a road at all.
pub fn road_to(land: &Land, from: [f32; 2], to: u16) -> (Vec<[f32; 2]>, bool) {
    let p = &land.history.places[to as usize];
    let end = [p.x as f32, p.z as f32];
    let r = &land.roads;
    let start = r.nearest(from[0] as i32, from[1] as i32);
    let goal = r.nearest(p.x, p.z);
    let spot = |i: usize| { let q = node(&land.map, i); let q = unbend(land.map.seed, q.0, q.1); [q.0, q.1] };
    let near = |i: usize, a: [f32; 2]| gap(spot(i), a) < 420.0;
    if near(start, from) && near(goal, end) {
        if let Some(cells) = r.route(start, goal) {
            let mut v = vec![from];
            v.extend(cells.iter().map(|c| spot(*c)));
            v.push(end);
            return (v, true);
        }
    }
    (vec![from, end], false)
}

impl Society {
    /// What anybody knows who has lived somewhere for a while: the towns round about, and where the great cities are.
    pub fn first_bearings(&mut self, home: u16) {
        let h = self.land.history.places[home as usize].clone();
        let mut b = std::mem::take(&mut self.bearings);
        for p in &self.land.history.places {
            if p.ended.is_some() || hidden(p) || matches!(p.kind, Size::Works | Size::Ruin) {
                continue;
            }
            if p.kind == Size::Nest {
                b.learn(p.id, Ken::Told);
                continue;
            }
            let d = ((p.x - h.x) as f32).hypot((p.z - h.z) as f32);
            let word = match p.kind {
                Size::Capital => true,
                Size::Town => d < 5200.0 || p.culture == h.culture && d < 9000.0,
                Size::Outpost => d < 1200.0,
                _ => d < 2400.0 || p.culture == h.culture && d < 3600.0,
            };
            if word {
                b.learn(p.id, Ken::Told);
            }
        }
        b.learn(home, Ken::Been);
        self.bearings = b;
    }

    /// Somebody has told the player of a place. The name of it, if they had not heard of it.
    pub fn hear_of(&mut self, place: u16) -> Option<String> {
        self.bearings.learn(place, Ken::Told).then(|| self.land.history.places[place as usize].name.clone())
    }

    /// Everything the player has been told of that is lying about in the country, by whoever saw it: what the explorers of
    /// their own town have come home with, and what they had from people they asked.
    pub fn found_for_you(&self) -> Vec<&Find> {
        let me = &self.people[PLAYER as usize];
        let mut mine: Vec<u16> = [me.home, me.post].into_iter().flatten().map(|p| p.town).collect();
        mine.dedup();
        let mut v: Vec<&Find> = self.told.iter().chain(mine.iter().flat_map(|t| self.towns.get(*t as usize)).flat_map(|t| t.finds.iter())).collect();
        v.sort_by_key(|f| (f.cell, f.sort as u8));
        v.dedup_by_key(|f| (f.cell, f.sort as u8));
        v
    }

    /// Everywhere that androids are taken apart, in every town the player has heard of; with `all`, in every town there is. The map asks again
    /// every second: this is one look at each house of a town, and nothing is laid out for it.
    pub fn yards_known(&self, all: bool) -> Vec<Yard> {
        let mut v = vec![];
        for t in self.land.towns.iter() {
            let ken = self.bearings.of(t.place);
            if ken == Ken::Not && !all {
                continue;
            }
            for (i, l) in t.lots.iter().enumerate().filter(|(_, l)| machina::unmakes(l.order.works_as())) {
                let lot = (t.place, i as u16);
                if !self.land.stands(lot) {
                    continue;
                }
                let firm = self.lots.get(&lot);
                let name = firm.map(|f| f.name.as_str()).filter(|n| !n.is_empty()).unwrap_or(arch::title(l.order.works_as(), l.order.culture));
                let been = match ken { Ken::Been => ", where you have been", Ken::Seen => ", which you have seen from a way off", Ken::Told => ", which you have only been told of", Ken::Not => "" };
                let hours = firm.map(super::hours::board).map_or(String::new(), |h| if h.starts_with(char::is_numeric) { format!(" Open {h}.") } else { format!(" {}.", super::talk::cap(&h)) });
                let e = self.entry(lot);
                v.push(Yard { lot, at: [e[0], e[2]], name: super::talk::cap(name), note: format!("Androids are taken apart here, deep under {}{been}.{hours}", self.land.history.places[t.place as usize].name) });
            }
        }
        v
    }
}

/// Blocks one can stand on in a street.
fn sound(s: State) -> bool {
    let q = &fast()[id(s) as usize];
    q.kind == block::Kind::Mat && q.flags & f::OPAQUE != 0
}

impl Stage {
    /// Once a second: what has the player come upon?
    pub(super) fn get_bearings(&mut self) {
        if !self.you.here || self.trip.is_some() || !self.soc.people[PLAYER as usize].alive() {
            return;
        }
        let me = self.you.pos;
        let land = self.soc.land.clone();
        // (whoever has been nowhere yet, not even at home, has only just come into the world; they may have been told of a nest all the same)
        if !self.soc.bearings.ken.contains(&Ken::Been) {
            let home = self.soc.people[PLAYER as usize].town;
            self.soc.first_bearings(home);
        }
        for (i, p) in land.history.places.iter().enumerate() {
            let was = self.soc.bearings.of(i as u16);
            if was == Ken::Been {
                continue;
            }
            let (d, r) = ((p.x as f32 - me.x).hypot(p.z as f32 - me.z), land.towns[i].radius.max(14.0));
            let k = if d < r * 0.92 + 4.0 { Ken::Been } else if d < r + 210.0 { Ken::Seen } else { continue };
            if self.soc.bearings.learn(i as u16, k) && (k == Ken::Been || was == Ken::Not) {
                let sort = sort_of(&land, i, self.soc.souls(i)).0;
                let what = if p.kept() { "which is on nobody's map; and there are lamps lit in it".to_string() } else if hidden(p) { "and nobody can have told you of it".to_string() } else { arch::some(sort.text()) };
                self.events.push(Event::Toast(Tone::Word, if k == Ken::Been { format!("On your map: {}, {what}.", p.name) } else { format!("You can see {} from here.", if hidden(p) { "something that is on nobody's map".to_string() } else { p.name.clone() }) }));
            }
        }
        for (i, w) in land.map.wonders.iter().enumerate() {
            let d = (w.x as f32 - me.x).hypot(w.z as f32 - me.z);
            if d < w.r as f32 + 46.0 && !self.soc.bearings.sights.contains(&(i as u16)) {
                self.soc.bearings.sights.push(i as u16);
                self.events.push(Event::Toast(Tone::Word, format!("{} is on your map.", super::talk::cap(&w.name()))));
            }
        }
        let c = ((me.x / 32.0) as u16, (me.z / 32.0) as u16);
        let t = &mut self.soc.bearings.trail;
        if t.last() != Some(&c) {
            t.push(c);
            let k = t.len().saturating_sub(TRAIL);
            t.drain(..k);
        }
    }

    /// Compare one's map with what people have on their walls: everything round about that is on theirs. There has to
    /// be somebody to ask.
    pub fn unfold(&mut self) -> usize {
        let me = self.you.pos;
        if self.soc.land.town_at(me.x as i32, me.z as i32).is_none_or(|t| t.culture >= HUSK || self.soc.towns[t.place as usize].folk.is_empty()) {
            return 0;
        }
        let near: Vec<u16> = self.soc.land.history.places.iter().filter(|p| !hidden(p) && !p.kind.theirs() && (p.x as f32 - me.x).hypot(p.z as f32 - me.z) < 3400.0).map(|p| p.id).collect();
        near.into_iter().filter(|p| self.soc.bearings.learn(*p, Ken::Told)).count()
    }

    /// What it would be to go to a place from here.
    pub fn quote(&self, to: u16) -> Quote {
        let land = &self.soc.land;
        let Some(p) = land.history.places.get(to as usize) else { return Quote { why: Some("There is no such place.".into()), ..Default::default() } };
        let from = [self.you.pos.x, self.you.pos.z];
        let (line, road) = road_to(land, from, to);
        // what is not road is longer than it looks
        let far = line.windows(2).map(|w| gap(w[0], w[1])).sum::<f32>() * if road { 1.04 } else { 1.32 };
        // (whoever only sits in it goes where somebody else drives)
        let wheels = self.ridden().is_some_and(|(v, seat)| seat == 0 && self.soc.fleet.get(v).is_some_and(|v| v.make != super::drive::Make::Rowboat));
        let mut q = Quote { far, foot: far / if wheels { By::Wheels.pace() } else { By::Foot.pace() }, wheels, line, ..Default::default() };
        q.why = self.kept_from(to);
        let here = land.towns.iter().any(|t| t.culture < HUSK && !self.soc.towns[t.place as usize].folk.is_empty() && matches!(t.kind, Size::Capital | Size::Town | Size::Village) && (((t.x0 + t.n / 2) as f32 - from[0]).hypot((t.z0 + t.n / 2) as f32 - from[1]) < t.radius + 160.0));
        let there = !self.soc.towns[to as usize].folk.is_empty() && p.culture < HUSK && !matches!(p.kind, Size::Works | Size::Nest | Size::Ruin);
        let fare = (2.0 + far / 1000.0 * 0.9).round();
        q.no_coach = if !road { "No road goes there." } else if !here { "No coach stops here." } else if !there { "No coach goes there." } else if far < 500.0 { "It is only down the road." } else if self.soc.people[PLAYER as usize].coins < fare && !self.creative { "You have not the fare." } else { "" };
        if road && here && there && far >= 500.0 {
            q.coach = Some((far / By::Coach.pace(), fare));
        }
        q
    }

    /// What the needle of a compass says, and where the nearest of the places lies that one has heard of.
    pub fn by_compass(&self) -> String {
        let (me, l) = (self.you.pos, self.you.look * 100.0);
        let land = &self.soc.land;
        let near = land.history.living()
            .filter(|p| self.soc.bearings.of(p.id) >= Ken::Told)
            .map(|p| ((p.x as f32 - me.x).hypot(p.z as f32 - me.z), p))
            .filter(|p| p.0 > land.towns[p.1.id as usize].radius)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let to = near.map_or(String::new(), |(d, p)| {
            let far = if d < 950.0 { format!("{} m", (d / 10.0).round() as i32 * 10) } else { format!("{:.1} km", d / 1000.0) };
            format!(" {} lies {far} to the {}.", p.name, compass((p.x as f32 - me.x) as i32, (p.z as f32 - me.z) as i32))
        });
        format!("You are looking {}.{to}", compass(l.x as i32, l.z as i32))
    }

    /// Why the player cannot set out just now, if they cannot.
    fn kept_from(&self, to: u16) -> Option<String> {
        let land = &self.soc.land;
        let p = &land.history.places[to as usize];
        let me = self.you.pos;
        let say = |s: &str| Some(s.to_string());
        let q = &self.soc.people[PLAYER as usize];
        if !q.alive() || !self.you.here {
            return say("Not now.");
        }
        if self.trip.is_some() {
            return say("You are on your way already.");
        }
        if self.soc.bearings.of(to) != Ken::Been && !self.creative {
            return say("You have never been there. One has to find the way once.");
        }
        let d = (p.x as f32 - me.x).hypot(p.z as f32 - me.z);
        if d < land.towns[to as usize].radius * 0.6 + 10.0 {
            return say("You are there.");
        }
        if self.herd.iter().any(|b| b.grab == PLAYER) {
            return say("Something has hold of you.");
        }
        if self.creative {
            return None;
        }
        if land.town_at(me.x as i32, me.z as i32).is_some_and(|t| t.kind.theirs()) {
            return say("There is no road out of here. One has to find one's own.");
        }
        let near = |a: Vec3, r: f32| (a - me).length() < r;
        if self.live.iter().flatten().any(|a| near(a.pos, 70.0) && matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. })) {
            return say("Not with somebody after you.");
        }
        if self.herd.iter().any(|b| b.alive() && near(b.pos, 70.0) && matches!(b.urge, super::beast::Urge::Hunt(PLAYER))) {
            return say("Something is hunting you.");
        }
        if self.soc.fleet.mine.and_then(|v| self.soc.fleet.get(v)).is_some_and(|v| v.make == super::drive::Make::Rowboat) {
            return say("Not in this. Row ashore first.");
        }
        if self.you.vel.y.abs() > 3.0 {
            return say("One has to be standing on something first.");
        }
        if q.body.bleeding() > 0.04 || q.body.blood < 0.55 {
            return say("You are bleeding. You would not get there.");
        }
        if q.gait() < 0.30 {
            return say("Not on those legs.");
        }
        None
    }

    /// Set out. Everybody who is with the player gets their coat; everybody else goes back to being a long way off.
    pub fn set_off(&mut self, to: u16, by: By) -> Result<(), String> {
        let q = self.quote(to);
        if let Some(w) = q.why {
            return Err(w);
        }
        let by = if by == By::Foot && q.wheels { By::Wheels } else { by };
        let hours = match by {
            By::Coach => {
                let Some((h, fare)) = q.coach.filter(|_| q.no_coach.is_empty()) else { return Err(q.no_coach.into()) };
                if !self.creative {
                    self.me().coins -= fare;
                    if let Some(t) = self.soc.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).map(|t| t.place as usize) {
                        self.soc.towns[t].treasury += fare;
                    }
                }
                h
            }
            _ => q.foot,
        };
        // who comes: whoever follows, and whoever is on the other end of a chain one holds
        let roped = self.roped_to_you();
        let with: Vec<Id> = self.live.iter().flatten().filter(|a| a.id != PLAYER && self.soc.p(a.id).alive() && (self.soc.p(a.id).follows == PLAYER || a.react == React::Follow { who: PLAYER } || self.leash(a.id).is_some_and(|l| l.held) || roped.contains(&a.id))).map(|a| a.id).collect();
        let me = self.you.pos;
        let beasts: Vec<Id> = self.herd.iter().filter(|b| b.alive() && b.owner == PLAYER && b.pen < 0.0 && (b.pos - me).length() < 60.0).map(|b| b.id).collect();
        let wheels = self.ridden().filter(|r| r.1 == 0 && by == By::Wheels).map(|r| r.0);
        self.unseat_you();
        // whoever comes gets down from whatever they were sitting in, and up again when everybody is there
        for id in &with {
            self.get_down(*id);
        }
        for i in 0..self.live.len() {
            if self.live[i].as_ref().is_some_and(|a| !with.contains(&a.id)) {
                // (just as if one had walked away from them: whoever is tied up stays tied up, and carts go on to where they were going)
                let a = self.live[i].take().expect("seen on the line above");
                self.at.remove(&a.id);
                self.retire(*a);
            }
        }
        self.nook = None;
        self.trip = Some(Box::new(Trip { to, by, hours, left: hours, far: q.far, line: q.line, with, beasts, wheels, notes: vec![], at: None, meal: 0.0, lodged: self.soc.clock.day() }));
        Ok(())
    }

    /// As much of the road as there is time for in one step of the clock on the wall.
    pub(super) fn travel_on(&mut self) {
        let Some(mut t) = self.trip.take() else { return };
        if t.at.is_none() {
            let t0 = std::time::Instant::now();
            while t.left > 0.0 && t0.elapsed().as_millis() < 42 {
                let h = t.left.min(0.2);
                self.soc.advance(self.soc.clock.t + h as f64 * HOUR);
                t.left -= h;
                self.road_wears(&mut t, h);
            }
            if t.left <= 0.0 {
                t.at = Some(self.way_in(t.to, t.line.iter().rev().find(|q| gap(**q, *t.line.last().expect("two ends")) > 40.0).copied().unwrap_or(t.line[0])));
            }
        }
        self.trip = Some(t);
    }

    /// What so many hours of it do to the player.
    fn road_wears(&mut self, t: &mut Trip, h: f32) {
        if self.god || self.creative {
            return;
        }
        let hour = self.soc.clock.hour();
        let ph = self.me().pheno();
        let night = !(5.5..22.5).contains(&hour);
        mind::spend(self.me(), &ph, if night { Goal::Sleep } else if t.by == By::Coach { Goal::Rest } else { Goal::Guard }, h);
        if night && t.lodged != self.soc.clock.day() {
            t.lodged = self.soc.clock.day();
            let bed = self.me().coins >= 3.0;
            if bed {
                self.me().coins -= 2.0;
            }
            t.notes.push(if bed { "a night at an inn, two coins".into() } else { "a night under a hedge".into() });
        }
        t.meal -= h;
        if t.meal <= 0.0 && (self.me().need.food < 0.42 || self.me().need.water < 0.42) {
            t.meal = 3.0;
            // out of the bag first; then out of somebody's kitchen; then off a bush
            let food = self.me().bag.slots.iter().enumerate().filter_map(|(i, s)| { let s = s.as_ref()?; matches!(item::def(s.id).kind, What::Food { .. }).then(|| (s.value(), i)) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1);
            let ate = food.and_then(|i| self.consume(i));
            let m = self.me();
            if ate.is_some() {
                m.need.water = m.need.water.max(0.6);
            } else if m.coins >= 1.0 {
                m.coins -= 1.0;
                m.need.food = m.need.food.max(0.72);
                m.need.water = m.need.water.max(0.8);
                t.notes.push("a meal by the road, one coin".into());
            } else {
                m.need.food = m.need.food.max(0.30);
                m.need.water = m.need.water.max(0.60);
                t.notes.push("brambles, and water out of a ditch".into());
            }
        }
        // (nobody dies of a journey they were not shown)
        let n = &mut self.me().need;
        n.food = n.food.max(0.12);
        n.water = n.water.max(0.18);
        n.sleep = n.sleep.max(0.16);
        n.relief = n.relief.max(0.35);
        n.fun = (n.fun + 0.02 * h).min(1.0);
    }

    /// Where somebody comes to stand who arrives in a place from that side: a level bit of dry street with the sky
    /// over it, not far from the middle. The ground itself is looked at, not the plan of it.
    pub fn way_in(&self, to: u16, from: [f32; 2]) -> Vec3 {
        let land = &self.soc.land;
        let p = &land.history.places[to as usize];
        let t = land.towns[to as usize].clone();
        let mid = Vec2::new(p.x as f32, p.z as f32);
        let side = (Vec2::from(from) - mid).normalize_or(Vec2::Y);
        // a works is nowhere to be found inside of
        let (near, walls) = if p.kind.theirs() { (t.radius + if p.kind == Size::Nest { 26.0 } else { 46.0 }, true) } else { (t.radius * 0.30, false) };
        let want = mid + side * near;
        let mut spots: Vec<(f32, i32, i32)> = vec![];
        if !walls {
            for j in 2..t.n - 2 {
                for i in 2..t.n - 2 {
                    let k = (j * t.n + i) as usize;
                    let paved = |k: usize| matches!(t.tile.at(k), ROAD | WALK | PLAZA_T) && !t.wet.at(k);
                    if !paved(k) || t.hold.at(k) == 0 {
                        continue;
                    }
                    // room to turn round in, and level
                    let h = t.h2.at(k);
                    let n = t.n as usize;
                    if ![k - 1, k + 1, k - n, k + n].iter().all(|q| paved(*q) && (t.h2.at(*q) - h).abs() <= 1) {
                        continue;
                    }
                    let (x, z) = (t.x0 + i, t.z0 + j);
                    spots.push((Vec2::new(x as f32 + 0.5, z as f32 + 0.5).distance(want), x, z));
                }
            }
            spots.sort_by(|a, b| a.0.total_cmp(&b.0));
            // (neighbours are as good or as bad as one another)
            let mut few: Vec<(f32, i32, i32)> = vec![];
            for s in spots {
                if few.iter().all(|f| (f.1 - s.1).abs().max((f.2 - s.2).abs()) >= 4) {
                    few.push(s);
                    if few.len() >= 60 {
                        break;
                    }
                }
            }
            spots = few;
        }
        for r in 0..26 {
            for a in 0..12 {
                let w = side.y.atan2(side.x) + a as f32 * std::f32::consts::TAU / 12.0;
                let c = if walls { mid } else { want };
                let q = c + Vec2::new(w.cos(), w.sin()) * (if walls { near } else { 3.0 } + r as f32 * 5.0);
                spots.push((900.0 + r as f32, q.x as i32, q.y as i32));
            }
        }
        let gen = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let mut seen: FxHashMap<(i32, i32), Column> = FxHashMap::default();
        for (_, x, z) in &spots {
            let c = (*x >> 5, *z >> 5);
            if !seen.contains_key(&c) && seen.len() >= 24 {
                continue;
            }
            // as it is now, if it is lying there; else as it is made
            if let Some(q) = self.store.col(c.0, c.1) {
                if let Some(y) = footing(&q.read(), x & 31, z & 31) {
                    return Vec3::new(*x as f32 + 0.5, y, *z as f32 + 0.5);
                }
                continue;
            }
            let q = seen.entry(c).or_insert_with(|| gen.column(c.0, c.1));
            if let Some(y) = footing(q, x & 31, z & 31) {
                return Vec3::new(*x as f32 + 0.5, y, *z as f32 + 0.5);
            }
        }
        let (h, w) = land.map.ground(want.x, want.y);
        Vec3::new(want.x, h.max(w).max(SEA) + 1.0, want.y)
    }

    /// Think better of it. One stands where one set out from, some hours later, with whoever was going to come; or, if one
    /// is as good as there, there.
    pub fn turn_back(&mut self) -> bool {
        match self.trip.as_ref().map(|t| t.at) {
            Some(Some(at)) => self.step_down(at).is_some(),
            Some(None) => {
                self.trip = None;
                self.muster_t = 0.0;
                true
            }
            None => false,
        }
    }

    /// One is there, and the ground is too: everybody gets down.
    pub fn step_down(&mut self, at: Vec3) -> Option<(String, Vec<String>)> {
        let t = self.trip.take_if(|t| t.at.is_some())?;
        (self.you.pos, self.you.hand) = (at, at + Vec3::Y);
        self.me().at = at.into();
        let store = self.store.clone();
        for (k, id) in t.with.iter().enumerate() {
            let a = k as f32 * 2.1 + 0.8;
            let want = at + Vec3::new(a.cos(), 0.0, a.sin()) * 1.3;
            let p = self.space.beside(&store, at, 4, |q| (q - want).length() + if (q - at).length() < 0.8 { 9.0 } else { 0.0 }).unwrap_or(at);
            self.soc.p_mut(*id).at = p.into();
            if let Some(b) = self.get_mut(*id) {
                (b.pos, b.vel) = (p, Vec3::ZERO);
                b.plan.clear();
                b.way.clear();
                b.react = React::Follow { who: PLAYER };
            }
        }
        for id in &t.beasts {
            let want = at + Vec3::new(1.4, 0.0, 1.4);
            let p = self.space.beside(&store, at, 5, |q| (q - want).length()).unwrap_or(at);
            if let Some(b) = self.beast_mut(*id) {
                b.pos = p;
                b.home = p;
            }
        }
        if let Some(v) = t.wheels {
            let want = at + Vec3::new(-1.6, 0.0, 0.4);
            let p = self.space.beside(&store, at, 4, |q| (q - want).length()).unwrap_or(want);
            let mut team = vec![];
            if let Some(v) = self.soc.fleet.get_mut(v) {
                v.pos = p;
                v.arrive(t.far);
                // (its beasts are put to it again when it stands on its wheels)
                team = std::mem::take(&mut v.team);
            }
            self.herd.retain(|b| !team.contains(&b.id) || b.owner == PLAYER);
        }
        self.haul_in();
        self.muster_t = 0.0;
        self.soc.bearings.learn(t.to, Ken::Been);
        let name = self.soc.land.history.places[t.to as usize].name.clone();
        Some((name, t.notes))
    }
}

/// How high one stands in a column of ground, on something sound, with nothing over it and nothing in the way.
fn footing(c: &Column, x: i32, z: i32) -> Option<f32> {
    let top = c.top[(z * 32 + x) as usize] as i32;
    let mut y = top + 1;
    // (`top` is the highest block that is not air: grass and lamps are in it)
    while y > 2 && passable(c.get(x, y - 1, z)) && id(c.get(x, y - 1, z)) != WATER {
        y -= 1;
    }
    if !sound(c.get(x, y - 1, z)) || (0..3).any(|k| { let b = c.get(x, y + k, z); b != AIR && (!passable(b) || matches!(id(b), WATER | LAVA)) }) {
        return None;
    }
    // (and `top` does not know of everything that has been hung over a street)
    if (y + 3..251).any(|k| sound(c.get(x, k, z))) {
        return None;
    }
    let here = [(c.cx * 32 + x) as f32 + 0.5, (c.cz * 32 + z) as f32 + 0.5];
    if c.props.iter().any(|p| (p.pos[0] - here[0]).hypot(p.pos[2] - here[1]) < 1.1 && (p.pos[1] - y as f32).abs() < 2.0) {
        return None;
    }
    Some(y as f32 + 0.02)
}


#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use super::super::society::tests::world;
    use super::*;
    use super::super::item::Bag;
    use crate::world::chunk::Store;
    use std::collections::BTreeMap;

    /// Every sort of place is found somewhere, none of them is everywhere, and a larger one is called a larger thing.
    #[test]
    fn what_places_are_called() {
        let s = world(5);
        let mut by: BTreeMap<Sort, usize> = BTreeMap::new();
        let mut sizes = [0; 6];
        let mut plain = 0;
        for (i, t) in s.land.towns.iter().enumerate() {
            let (q, z) = sort_of(&s.land, i, s.towns[i].folk.len());
            *by.entry(q).or_insert(0) += 1;
            sizes[z as usize] += 1;
            plain += (matches!(q, Sort::Village | Sort::Hamlet | Sort::Town) && matches!(t.kind, Size::Village | Size::Hamlet | Size::Town)) as usize;
            assert!(t.kind != Size::Capital || z >= 4, "a capital that is a village");
            assert!((t.kind == Size::Ruin) <= (q == Sort::Ruins || s.land.history.places[i].kept() && q == Sort::Town));
        }
        let settled = s.land.towns.iter().filter(|t| matches!(t.kind, Size::Village | Size::Hamlet | Size::Town)).count();
        eprintln!("{by:?}\n{sizes:?}, {plain} of {settled} are nothing in particular");
        // (but for the nests: those come down later, when people live there already, and not in every world)
        let all = || Sort::ALL.iter().filter(|q| **q != Sort::Nest);
        assert!(all().all(|q| by.contains_key(q)) && !by.contains_key(&Sort::Nest), "there is no {:?}", all().find(|q| !by.contains_key(*q)));
        assert!(plain * 10 > settled && plain * 10 < settled * 8);
        assert!(sizes.iter().all(|n| *n > 0));
        // whose a place is, its people tell; of a lost city nobody does, whoever built like that
        let h = &s.land.history;
        for p in h.places.iter().filter(|p| p.culture < HUSK) {
            let v = folklore(h, p.id);
            assert_eq!(v.is_empty(), p.lost(), "{}: {v:?}", p.name);
        }
        assert!(h.places.iter().any(|p| p.kept()) && folklore(h, u16::MAX).is_empty());
    }

    #[test]
    fn pins_and_pages() {
        let mut b = Bearings::default();
        assert_eq!(b.of(9), Ken::Not);
        assert!(b.learn(9, Ken::Seen) && !b.learn(9, Ken::Told) && b.of(9) == Ken::Seen && b.learn(9, Ken::Been));
        b.pin([10.0, 10.0], "a".into());
        b.pin([90.0, 10.0], "b".into());
        assert!(!b.unpin([50.0, 50.0], 20.0) && b.unpin([88.0, 12.0], 20.0));
        assert_eq!(b.pins.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["a"]);
        let page = |p: Option<u16>, x: f32| Book { place: p, at: [x, 0.0], name: "x".into() };
        assert!(b.book(page(Some(3), 0.0)) && b.book(page(None, 500.0)) && b.books.len() == 2);
        assert!(!b.book(page(Some(3), 77.0)) && b.books.len() == 1, "the same address twice is struck out");
        for i in 0..200 {
            b.pin([i as f32, 0.0], String::new());
            b.book(page(Some(i + 100), 0.0));
        }
        assert!(b.pins.len() == PINS && b.books.len() == PAGES);
    }

    /// Whoever has heard of a town has everywhere on their map that androids are taken apart in it: each such house at its door, and under the name
    /// that is written over that. Of a town nobody has told them of there is nothing; and whoever may see everything sees them all.
    #[test]
    fn every_reclamation_area_of_a_town_one_knows_is_on_the_map() {
        let mut s = world(5);
        let land = s.land.clone();
        // (by what such a house is called, and not by what the map takes it for)
        let mut all: Vec<(u16, u16)> = vec![];
        for t in land.towns.iter() {
            all.extend(t.lots.iter().enumerate().filter(|(_, l)| matches!(l.arch().name, "recycling centre" | "reclamation yard")).map(|(i, _)| (t.place, i as u16)).filter(|l| land.stands(*l)));
        }
        let lots = |v: &[Yard]| v.iter().map(|y| y.lot).collect::<Vec<_>>();
        assert!(s.yards_known(false).is_empty(), "nobody has told one of anything yet");
        s.first_bearings(land.history.capital(HEARTH).expect("a capital").id);
        let known = s.yards_known(false);
        assert_eq!(lots(&known), all.iter().copied().filter(|l| s.bearings.of(l.0) >= Ken::Told).collect::<Vec<_>>());
        assert_eq!(lots(&s.yards_known(true)), all);
        // (in a small world one may have heard of all of them)
        assert!(known.len() <= all.len() && [METRO, KURO].iter().all(|c| known.iter().any(|y| land.towns[y.lot.0 as usize].culture == *c)), "{} of {}", known.len(), all.len());
        for y in s.yards_known(true) {
            let (p, l) = (&land.history.places[y.lot.0 as usize], &land.towns[y.lot.0 as usize].lots[y.lot.1 as usize]);
            assert_eq!(y.at, [l.entry[0] as f32 + 0.5, l.entry[2] as f32 + 0.5], "that is not its door");
            assert_eq!(y.name.to_lowercase(), s.lots[&y.lot].name.to_lowercase());
            assert!(y.note.contains(&p.name) && y.note.contains("only been told") == (s.bearings.of(p.id) == Ken::Told), "{}", y.note);
        }
        // one hears of a town, and what stands in it is there; it is pulled down, and is not
        let new = all.iter().find(|l| s.bearings.of(l.0) == Ken::Not).copied().unwrap_or_else(|| { let l = all[all.len() - 1]; s.bearings.ken[l.0 as usize] = Ken::Not; l });
        s.hear_of(new.0);
        assert!(lots(&s.yards_known(false)).contains(&new));
        land.gone.lock().insert(new);
        assert!(!lots(&s.yards_known(false)).contains(&new) && !lots(&s.yards_known(true)).contains(&new));
        // the map asks every second, so it has to go by in no time
        let took = (0..40).map(|_| { let t = std::time::Instant::now(); std::hint::black_box(s.yards_known(true)); t.elapsed() }).min().expect("forty times");
        eprintln!("{} of {} known, in {took:?} for {} houses in {} towns", known.len(), all.len(), land.towns.iter().map(|t| t.lots.len()).sum::<usize>(), land.towns.len());
        assert!(took.as_secs_f32() < 0.002, "{took:?}");
    }

    /// There and back again: to every capital, to a village, to a hamlet, to a ruin and to somewhere that did not
    /// exist when the story began. One always arrives in the open, on one's feet, with whoever one set out with.
    #[test]
    fn there_and_back_again() {
        let mut st = Stage::new(world(5), Arc::new(Store::default()));
        let land = st.soc.land.clone();
        let home = land.towns.iter().position(|t| t.kind == Size::Village && t.culture == HEARTH && st.soc.towns[t.place as usize].folk.len() > 20).expect("a village") as u16;
        let t = st.soc.clock.t;
        let m = st.me();
        (m.died, m.born, m.coins, m.town) = (None, t - 30.0 * 48.0 * 1440.0, 400.0, home);
        m.bag = Bag::sized(12);
        st.you.here = true;
        st.you.pos = st.way_in(home, [0.0, 0.0]);
        st.get_bearings();
        assert_eq!(st.soc.bearings.of(home), Ken::Been, "one does not know where one lives");
        let heard = st.soc.bearings.ken.iter().filter(|k| **k == Ken::Told).count();
        assert!((12..200).contains(&heard), "{heard} places to have heard of");
        // somewhere new
        let near = &land.history.places[home as usize];
        let mut s = Settlement { id: 0, name: "Nowhere Before".into(), kind: Size::Hamlet, people: 14, ended: None, purpose: String::new(), ..near.clone() };
        let spot = land.open_ground((near.x, near.z), 500.0).expect("room for a hamlet");
        (s.x, s.z) = spot;
        let new = land.found(s);
        st.soc.towns.resize_with(land.towns.len(), Default::default);
        let mut to: Vec<u16> = (0..9).map(|c| land.history.capital(c).expect("a capital").id).collect();
        to.push(land.towns.iter().find(|t| t.kind == Size::Village && t.place != home && !st.soc.towns[t.place as usize].folk.is_empty()).expect("another").place);
        to.push(land.towns.iter().find(|t| t.kind == Size::Hamlet && !st.soc.towns[t.place as usize].folk.is_empty()).expect("a hamlet").place);
        to.push(land.towns.iter().find(|t| t.kind == Size::Ruin).expect("a ruin").place);
        to.push(new);
        // not where one has not been
        assert!(st.set_off(to[0], By::Foot).is_err_and(|e| e.contains("never been")));
        assert!(st.set_off(home, By::Foot).is_err_and(|e| e.contains("there")));
        for id in to {
            st.soc.bearings.learn(id, Ken::Been);
            let q = st.quote(id);
            assert!(q.why.is_none(), "to {}: {:?}", land.history.places[id as usize].name, q.why);
            let (t0, purse) = (st.soc.clock.t, st.soc.people[PLAYER as usize].coins);
            let by = if q.coach.is_some() && q.no_coach.is_empty() { By::Coach } else { By::Foot };
            st.set_off(id, by).expect("nothing to keep one");
            // (the hours themselves are the business of other tests)
            let left = &mut st.trip.as_mut().expect("on the way").left;
            *left = left.min(0.6);
            let mut n = 0;
            while st.trip.as_ref().is_some_and(|t| t.at.is_none()) {
                st.tick(0.05);
                n += 1;
                assert!(n < 4000, "never there");
            }
            let at = st.trip.as_ref().and_then(|t| t.at).expect("there");
            // it is there to be stood on
            let g = Generator { map: land.map.clone(), over: Some(land.clone()) };
            let c = g.column(at.x as i32 >> 5, at.z as i32 >> 5);
            let (x, y, z) = (at.x as i32 & 31, at.y as i32, at.z as i32 & 31);
            assert!(sound(c.get(x, y - 1, z)), "nothing under one's feet in {}", land.history.places[id as usize].name);
            assert!((0..3).all(|k| passable(c.get(x, y + k, z)) && id_of(c.get(x, y + k, z)) != WATER), "something in the way");
            assert!((y + 3..y + 60).all(|k| k > 250 || !sound(c.get(x, k, z))), "a roof over one in {}", land.history.places[id as usize].name);
            let p = &land.history.places[id as usize];
            let off = (at.x - p.x as f32).hypot(at.z - p.z as f32);
            assert!(off < land.towns[id as usize].radius + 20.0, "{off} m from the middle of {}", p.name);
            let (name, notes) = st.step_down(at).expect("the end of a journey");
            assert_eq!(name, p.name);
            assert!(st.soc.clock.t > t0 && st.trip.is_none());
            let _ = (purse, notes);
        }
    }

    /// Going away on one's own cart: the horse is there when one arrives, whoever is tied up at home is still tied up, whoever sat
    /// beside one gets down with one; and whoever only sits in somebody else's coach goes nowhere with it.
    #[test]
    fn nobody_is_forgotten_on_the_way() {
        use super::super::drive::{Make, Vehicle};
        use super::super::live::{Bound, Live};
        let mut st = Stage::new(world(5), Arc::new(Store::default()));
        let land = st.soc.land.clone();
        let home = land.history.capital(HEARTH).expect("a capital").id;
        let t = st.soc.clock.t;
        let m = st.me();
        (m.died, m.born, m.coins, m.town) = (None, t - 30.0 * 48.0 * 1440.0, 50.0, home);
        m.bag = Bag::sized(12);
        st.you.here = true;
        st.you.pos = st.way_in(home, [0.0, 0.0]);
        let me = st.you.pos;
        let to = land.towns.iter().filter(|t| t.place != home && !st.soc.towns[t.place as usize].folk.is_empty() && t.kind == Size::Village).map(|t| t.place).min_by_key(|p| { let (a, b) = (&land.history.places[*p as usize], &land.history.places[home as usize]); (a.x - b.x).pow(2) + (a.z - b.z).pow(2) }).expect("a village");
        st.soc.bearings.learn(to, Ken::Been);
        let clock = st.soc.clock;
        let v: Vec<Id> = (20..4000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) && p.role != Role::Stock && st.soc.trek_of(*i).is_none() }).take(3).collect();
        let (tied, friend, coachman) = (v[0], v[1], v[2]);
        for (k, i) in [tied, friend, coachman].into_iter().enumerate() {
            let mut a = Live::new(i, me + Vec3::new(3.0 + k as f32, 0.0, 2.0), 0.0, 1.7, i as u64);
            if i == tied { a.bound = Bound::Tied }
            st.live.push(Some(Box::new(a)));
            st.at.insert(i, st.live.len() - 1);
            st.soc.live.insert(i);
        }
        st.soc.p_mut(friend).follows = PLAYER;
        let cart = |st: &mut Stage, make: Make, by: f32, crew: [Id; 6], owner: Id| {
            let id = st.soc.fleet.number();
            let mut v = Vehicle::new(id, make, HEARTH, 2, 7, me + Vec3::new(by, 0.0, 0.0), 0.0);
            (v.placed, v.crew, v.owner, v.horses) = (true, crew, owner, make.spec().team as u8);
            st.soc.fleet.put(v)
        };
        let coach = cart(&mut st, Make::Coach, 8.0, [coachman, PLAYER, 0, 0, 0, 0], coachman);
        st.soc.fleet.mine = Some(coach);
        assert!(!st.quote(to).wheels, "a passenger does not hold the reins");
        st.unseat_you();
        st.soc.fleet.get_mut(coach).expect("it").crew = [0; 6];
        let wain = cart(&mut st, Make::Wain, -4.0, [PLAYER, friend, 0, 0, 0, 0], PLAYER);
        st.soc.fleet.mine = Some(wain);
        st.get_mut(friend).expect("there").ride = Some((wain, 1));
        st.get_mut(friend).expect("there").anchored = true;
        let horse = st.spawn(super::super::beast::HORSE, me + Vec3::new(-4.0, 0.0, -3.0), 3);
        st.beast_mut(horse).expect("there").hitch = wain;
        st.soc.fleet.get_mut(wain).expect("it").team = vec![horse];
        assert!(st.quote(to).wheels);
        st.set_off(to, By::Foot).expect("nothing keeps one");
        assert_eq!(st.bonds.get(&tied), Some(&Bound::Tied), "whoever was tied up has been let go");
        assert!(st.trip.as_ref().is_some_and(|t| t.by == By::Wheels && t.wheels == Some(wain) && t.with == [friend]));
        st.trip.as_mut().expect("on the way").left = 0.2;
        while st.trip.as_ref().is_some_and(|t| t.at.is_none()) {
            st.tick(0.05);
        }
        let at = st.trip.as_ref().and_then(|t| t.at).expect("there");
        st.step_down(at).expect("the end of it");
        let v = st.soc.fleet.get(wain).expect("it came along");
        assert!((v.pos - at).length() < 8.0 && v.crew == [0; 6] && v.auto.is_none());
        assert_eq!((v.horses, v.team.len()), (1, 0), "the horse is to be put to it again, and is not lost");
        assert!(st.beast(horse).is_none(), "and does not stand about in the old town");
        let a = st.get(friend).expect("whoever came along");
        assert!(a.ride.is_none() && !a.anchored && (a.pos - at).length() < 8.0, "{:?} at {}", a.ride, a.pos);
    }

    /// What a long way does to somebody, and what it does not; and that one may turn round.
    #[test]
    fn a_long_way() {
        let mut st = Stage::new(world(5), Arc::new(Store::default()));
        let land = st.soc.land.clone();
        let home = land.history.capital(HEARTH).expect("a capital").id;
        let t = st.soc.clock.t;
        let m = st.me();
        (m.died, m.born, m.coins, m.town) = (None, t - 30.0 * 48.0 * 1440.0, 0.0, home);
        m.bag = Bag::sized(12);
        st.you.here = true;
        st.you.pos = st.way_in(home, [0.0, 0.0]);
        let far = land.towns.iter().filter(|t| !st.soc.towns[t.place as usize].folk.is_empty() && t.culture < HUSK && t.kind == Size::Town).map(|t| t.place).min_by_key(|p| { let q = &land.history.places[*p as usize]; let h = &land.history.places[home as usize]; ((q.x - h.x).pow(2) + (q.z - h.z).pow(2) - 4000 * 4000).abs() }).expect("a town");
        st.soc.bearings.learn(far, Ken::Been);
        // no coins, no coach
        assert!(st.set_off(far, By::Coach).is_err());
        st.me().body.wounds.clear();
        let from = st.you.pos;
        st.set_off(far, By::Foot).expect("on one's own feet");
        st.tick(0.05);
        assert!(st.turn_back() && st.trip.is_none() && st.you.pos == from && !st.turn_back(), "one cannot turn round");
        let t = st.soc.clock.t;
        st.set_off(far, By::Foot).expect("and set out again");
        let hours = st.trip.as_ref().expect("on the way").hours;
        assert!((3.0..40.0).contains(&hours), "{hours} hours");
        while st.trip.as_ref().is_some_and(|t| t.at.is_none()) {
            st.tick(0.05);
        }
        let t1 = st.soc.clock.t;
        assert!(((t1 - t) / HOUR - hours as f64).abs() < 0.3, "the clock and the road do not agree");
        let me = st.soc.p(PLAYER);
        assert!(me.alive() && me.need.food > 0.1 && me.need.water > 0.1 && me.need.sleep > 0.1);
        eprintln!("{hours:.1} hours: {:?}", st.trip.as_ref().expect("there").notes);
    }

    fn id_of(s: State) -> crate::world::block::Id {
        id(s)
    }
}
