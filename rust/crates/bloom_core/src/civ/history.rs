//! Six centuries in a moment.
//!
//! Nine peoples were set down here, though none of them remembers it that way. They
//! settle where the land suits their habits, spread, trade, invent and fight. Every so
//! often a town is simply empty one morning. What survives is the world the player
//! walks into, and what is remembered becomes its books and gossip.

use super::grow::Grow;
use super::names;
use super::style::*;
use super::terms::{self, Calling, Terms};
use crate::rng::{hash, Rng};
use crate::world::map::*;
use serde::{Deserialize, Serialize};

pub const NOW: i64 = 612;

/// How a year is said. They are counted from when the first bells were hung, and some places are older than that.
pub fn said(year: i64) -> String {
    if year > 0 { year.to_string() } else { format!("{} before the bells", 1 - year) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Capital,
    Town,
    Village,
    Hamlet,
    /// One building or a few, far from anyone: mines, lights, camps, shrines.
    Outpost,
    Ruin,
    /// The Husbandry's.
    Works,
    /// The cuckoos' (`life/nest`). No history tells of one: they come later, and at night.
    Nest,
}
impl Kind {
    /// Nobody lives there who could have gone somewhere else.
    pub fn theirs(self) -> bool {
        matches!(self, Kind::Works | Kind::Nest)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settlement {
    pub id: u16,
    pub name: String,
    pub culture: u8,
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub founded: i64,
    /// year it fell silent, if it did
    pub ended: Option<i64>,
    pub people: u32,
    /// 0..4
    pub wealth: f32,
    pub parent: Option<u16>,
    pub coast: bool,
    pub seed: u64,
    /// what outposts are for
    pub purpose: String,
    /// what it lives by (`terms`); nothing in worlds from before anybody asked
    #[serde(default)]
    pub calling: Calling,
}

/// What a lost city is for in which somebody still lives.
pub const KEPT: &str = "lost, and lived in";
impl Settlement {
    /// One of the cities of whoever was here before anybody (`fallen`): on no map, and nobody's neighbour.
    pub fn lost(&self) -> bool {
        self.purpose.starts_with("lost")
    }
    /// And there are people in it yet. Everybody else has it down as a place that ended, and goes by that.
    pub fn kept(&self) -> bool {
        self.purpose == KEPT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Founding,
    Invention,
    War,
    Peace,
    Raid,
    Plague,
    Famine,
    Disaster,
    Wonder,
    Marriage,
    Heresy,
    Harvest,
    Hero,
    Trade,
    Omen,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub year: i64,
    pub deed: Deed,
    pub cultures: Vec<u8>,
    pub place: Option<u16>,
    pub people: Vec<String>,
    pub text: String,
}

/// How far a people has come at each craft, 0..1. Nothing arrives by decree: each
/// grows with numbers, trade and need, and what is built follows from it.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Crafts {
    pub farming: f32,
    pub metal: f32,
    pub learning: f32,
    pub trade: f32,
    pub faith: f32,
    pub war: f32,
}

/// Something that is carried from one place to another, and always has been.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Route {
    pub from: u16,
    pub to: u16,
    pub what: String,
    pub since: i64,
}

/// How a place came by what it lives by.
fn began(c: Calling, who: &str, here: &str, r: &mut Rng) -> String {
    let v: &[&str] = match c {
        Calling::Market => &["{who} put a table in the road at {here} and sold onions from it. There has been a market there ever since", "The fair at {here} was to last three days, by order of {who}. Nobody has gone home yet"],
        Calling::Farming => &["{who} drained the low field at {here}. It took eleven years, and the first harvest paid for all of them", "At {here} {who} sowed what everybody else had thrown away, and it came up"],
        Calling::Herding => &["{who} came over the hill to {here} with four hundred head and no money, and was made welcome", "The winter was mild at {here}, and {who}'s flock doubled. So did everybody's"],
        Calling::Fishing => &["{who} let down a net off {here} to see how deep it was, and needed six people to pull it up", "The shoals turned in toward {here} in {who}'s time, and have not gone away"],
        Calling::Port => &["{who} sank nine old hulls full of stones at {here}, and behind them it has been calm ever since", "A ship put in at {here} out of the storm. {who} charged the captain for it, and then thought further"],
        Calling::Mining => &["{who} lost a dog down a hole near {here}. It came up black, and by the next winter there were forty people with lamps", "The well at {here} tasted of iron. {who} was the first who did not complain about it"],
        Calling::Quarry => &["{who} split a boulder behind {here} for a doorstep, and saw what was inside it", "Half a cathedral has come out of the hill at {here}. {who} drove in the first wedge"],
        Calling::Timber => &["{who} dammed the stream at {here} and hung a saw in it", "The wood behind {here} was let to {who} for as long as it should stand. It is still standing, most of it"],
        Calling::Industry => &["{who} put a boiler in a barn at {here}, and had to take the roof off it within the year", "The first chimney at {here} was {who}'s. One could count them, then"],
        Calling::Wine => &["{who} planted the south slope at {here} against everybody's advice, and nobody has mentioned it since", "A barrel was forgotten at {here}. {who} found it, and was not seen for two days"],
        Calling::Garrison => &["{who} was sent to hold {here} for a month, with sixty others. Nobody came to relieve them, and they married", "They dug the ditch at {here} in nine nights, {who} says, and were shot at on eight of them"],
        Calling::Pilgrims => &["{who} got up and walked at {here}, who had not walked since childhood. The next year there were a thousand, on crutches", "A hand was found in the ground at {here}, and would not decay. {who} built a roof over it"],
        Calling::College => &["{who} taught eleven children to read in a stable at {here}. Three of them wrote books, and one of them wrote about the stable", "{who} left nine hundred books to {here} on condition that somebody opened them"],
        Calling::Spa => &["{who} fell into the spring at {here} with a bad leg, and climbed out with two good ones", "The snow never lay behind {here}. {who} was the first to take off their boots and find out why"],
        Calling::Bridge => &["{who} built the bridge at {here}, and a house on the end of it, and took a penny from everybody for the rest of a long life", "The ferryman at {here} drowned. {who} had been saying for years that there ought to be a bridge"],
        Calling::Camp => &["{who} stopped at {here} because a wheel had come off, and by the time it was mended there were thirty fires", "They come to {here} when the grass does. {who} says that they have never once agreed to, and that everybody has always been there", "{who} was told to strike the tents at {here} by spring, and never said of which year"],
        Calling::None | Calling::Seat => &["{who} looked round {here}, and said that it would do"],
    };
    format!("{}.", r.pick(v).replace("{who}", who).replace("{here}", here))
}

#[derive(Clone, Serialize, Deserialize)]
pub struct History {
    pub seed: u64,
    pub places: Grow<Settlement>,
    pub events: Vec<Event>,
    pub crafts: [Crafts; 9],
    /// -1 blood feud .. 1 friendship
    pub ties: [[f32; 9]; 9],
    pub rulers: Vec<(u8, String, i64)>,
    /// what has happened since the story began
    #[serde(default)]
    pub since: Grow<Event>,
    /// who sells what to whom, as it has come to be in all those years
    #[serde(default)]
    pub routes: Vec<Route>,
    /// what is told of it: by `annals`, or by a language model if one was asked
    #[serde(default)]
    pub lore: super::annals::Lore,
}

/// How much a people likes the look of a piece of land.
fn suits(m: &Map, c: u8, x: i32, z: i32) -> f32 {
    let i = m.ix(x, z);
    let h = m.h[i];
    let high = if matches!(c, DEEP | GRAU | YUKI) { 188.0 } else { 150.0 };
    if h <= SEA + 1.0 || h > high || m.lake[i] > 0.0 || m.sight_at(x * 32 + 16, z * 32 + 16, 150).is_some() {
        return -9.0;
    }
    let b = Biome::from_u8(m.biome[i]);
    let near = |r: i32, f: &dyn Fn(usize) -> bool| (-r..=r).any(|a| (-r..=r).any(|q| f(m.ix(x + a, z + q))));
    let water = near(3, &|j| !m.near[j].is_empty() || m.lake[j] > 0.0) as u8 as f32;
    let coast = near(3, &|j| m.h[j] <= SEA) as u8 as f32;
    let flat = 1.0 - m.rough[i];
    let hill = ((h - 80.0) / 50.0).clamp(0.0, 1.0);
    let like = |v: &[Biome]| v.contains(&b) as u8 as f32;
    use Biome::*;
    // steep ground suits nobody, though some mind it less
    let steep = (0..4).map(|d| (m.h[m.ix(x + [0, 1, 0, -1][d], z + [-1, 0, 1, 0][d])] - h).abs()).fold(0.0f32, f32::max);
    let s = match c {
        HEARTH => like(&[Meadow, Lavender, Steppe, FlowerSea, OliveHills]) * 1.4 + like(&[Oakwood, Birchwood, Heath]) * 0.8 + water + flat * 0.8,
        CROWN => like(&[Meadow, Lavender, Oakwood, CherryGrove, OliveHills, Jacaranda, GoldenWood]) + water * 1.3 + flat * 0.7 + coast * 0.3,
        METRO => coast * 1.2 + water + flat * 1.6 + like(&[Meadow, Steppe, Oakwood, Birchwood, Savanna, OliveHills]) * 0.6,
        KURO => coast * 1.6 + like(&[Marsh, Darkwood, Meadow, PalmCoast, Bamboo, Mangrove, Rustfields]) * 0.8 + flat * 1.2 + water * 0.5,
        GRAU => like(&[Darkwood, MapleWood, Taiga, GoldenWood, Pinewood, Redwood]) * 1.4 + hill * 1.6 + like(&[Alpine, Heath]) * 0.5,
        YUKI => like(&[SnowTaiga, Taiga, CherryGrove, Pinewood, Tundra, Bamboo]) * 1.8 + hill * 0.8 + water * 0.4,
        DEEP => m.rough[i] * 2.4 + hill * 1.0 + like(&[Alpine, Badlands, Taiga, Heath, Volcanic]) * 0.8,
        SALT => coast * 3.0 + like(&[Beach, Marsh, PalmCoast, Mangrove]) * 0.6,
        _ => like(&[Desert, Badlands]) * 2.2 + like(&[Savanna, SaltFlat]) * 1.2 + like(&[Steppe, PalmCoast, OliveHills]) * 0.7 + water * 1.2,
    } - if b == Blight { 6.0 } else { 0.0 };
    // nobody grows long suppers in the permafrost: the yearly mean each people is used to
    let (lo, hi) = match c {
        HEARTH => (7.0, 16.0),
        CROWN => (6.0, 17.0),
        METRO => (5.0, 21.0),
        KURO => (8.0, 26.0),
        GRAU => (-6.0, 9.0),
        YUKI => (-10.0, 4.0),
        DEEP => (-14.0, 12.0),
        SALT => (4.0, 26.0),
        _ => (15.0, 40.0),
    };
    let t = crate::world::weather::celsius(m.temp[i]);
    let s = s - ((lo - t).max(t - hi).max(0.0) * 0.22).min(3.0);
    // room to grow: a town needs dry ground around it, harbour towns a little less
    let mut wet = 0;
    for b in (-6..=6).step_by(2) {
        for a in (-6..=6).step_by(2) {
            let j = m.ix(x + a, z + b);
            wet += (m.h[j] <= SEA + 0.5 || m.lake[j] > 0.0) as i32;
        }
    }
    let share = wet as f32 / 49.0;
    let allow = if matches!(c, METRO | KURO | SALT) { 0.36 } else { 0.10 };
    // nor does anybody start in the middle of a bog, or among cliffs, who can see firm ground from there
    let firm = near_mean(m, x, z, |j| m.bog[j] + if matches!(c, OSSU | DEEP) { 0.0 } else { m.mesa[j] });
    s - (steep - 4.0).max(0.0) * 0.16 - (share - allow).max(0.0) * 9.0 - firm * 3.2
}
/// Walk the ground itself before the first stone is laid: is the middle dry, and most of what lies
/// within `reach` metres of it?
fn room(m: &Map, c: u8, x: i32, z: i32, reach: i32) -> bool {
    let dry = |a: i32, b: i32| {
        let (h, w) = m.ground((x * 32 + 16 + a) as f32, (z * 32 + 16 + b) as f32);
        h >= w || m.bog[m.ix(x, z)] > 0.3 && w > SEA + 0.5
    };
    let mut all = 0;
    for b in -4..=4 {
        for a in -4..=4 {
            all += dry(a * reach / 4, b * reach / 4) as i32;
        }
    }
    // (a great city wants more of it than a fishing village does)
    let need = match c { SALT => if reach > 100 { 54 } else { 40 }, METRO | KURO => if reach > 100 { 63 } else { 40 }, _ => if reach > 100 { 68 } else { 54 } };
    all >= need && [(0, 0), (9, 0), (-9, 0), (0, 9), (0, -9)].iter().all(|(a, b)| dry(*a, *b))
}
fn near_mean(m: &Map, x: i32, z: i32, f: impl Fn(usize) -> f32) -> f32 {
    if m.bog.is_empty() {
        return 0.0;
    }
    let v = [(0, 0), (3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2)];
    v.iter().map(|(a, b)| f(m.ix(x + a, z + b))).sum::<f32>() / v.len() as f32
}


impl History {
    /// The chronicle as it stood when there were so many places in it.
    pub fn until(&self, places: usize) -> History {
        History { places: self.places.iter().take(places).cloned().collect(), ..self.clone() }
    }
    pub fn write(map: &Map) -> History {
        let mut r = Rng::new(hash(map.seed, &[0x4157]));
        let t = &Terms::of(&map.set);
        let mut h = History { seed: map.seed, places: Grow::new(), events: vec![], crafts: Default::default(), ties: [[0.0; 9]; 9], rulers: vec![], since: Grow::new(), routes: vec![], lore: Default::default() };
        for a in 0..9 {
            for b in 0..a {
                let v = r.range(-0.35, 0.45);
                h.ties[a][b] = v;
                h.ties[b][a] = v;
            }
        }
        // ---- the plantings
        for c in 0..9u8 {
            if !map.set.has(c) {
                continue;
            }
            let mut best: Vec<_> = (0..9000)
                .map(|_| {
                    let (x, z) = (r.int(t.rim, map.side - t.rim - 1), r.int(t.rim, map.side - t.rim - 1));
                    let apart = h.places.iter().map(|p| (((p.x / 32 - x).pow(2) + (p.z / 32 - z).pow(2)) as f32).sqrt()).fold(900.0f32, f32::min);
                    // a seat has dry ground all round it, whatever it can see from the walls
                    let (mut wet, mut n) = (0, 0);
                    for b in (-6..=6i32).step_by(2) {
                        for a in (-6..=6i32).step_by(2) {
                            let i = map.ix(x + a, z + b);
                            n += 1;
                            wet += (map.h[i] <= SEA || map.lake[i] > 0.0) as i32;
                        }
                    }
                    let wet = (wet as f32 / n as f32 - 0.12).max(0.0);
                    (suits(map, c, x, z) + (apart / t.apart).min(1.0) * 3.0 - if apart < t.least { 6.0 } else { 0.0 } - if t.new && apart < t.least * 0.8 { 60.0 } else { 0.0 } - wet * 14.0, x, z)
                })
                .collect();
            best.sort_by(|a, b| b.0.total_cmp(&a.0));
            let Some(&(_, x, z)) = best.iter().take(2500).find(|q| room(map, c, q.1, q.2, 200)).or(best.first()) else { continue };
            let year = t.first - 1 + (r.int(2, 60) as f32 / t.hurry.max(1.0)).round() as i64;
            let name = if c == METRO { "Meridian".to_string() } else if c == KURO { "Kurogane".into() } else if c == GRAU { "Grauholt".into() } else if c == OSSU { "Ossuun".into() } else { names::place(c, &mut r) };
            let id = h.found(c, Kind::Capital, x, z, year, None, name.clone(), map, &mut r);
            let who = names::full(c, names::given(c, r.chance(0.5), &mut r), names::family(c, &mut r));
            h.rulers.push((c, who.clone(), year));
            let how = [
                "woke on the shore with no memory of a voyage, and built the first wall there",
                "followed the birds inland for nine days and stopped where they did",
                "found a field already ploughed, and never learned by whom",
                "were led by a light on the hill that was gone when they reached it",
                "came in from the fog, already knowing one another's names",
            ];
            h.tell(year, Deed::Founding, &[c], Some(id), vec![who.clone()], format!("{who} and the first of {} {}. They called the place {name}.", PEOPLES[c as usize], r.pick(&how)));
        }
        for year in t.first..=NOW {
            h.turn(map, t, year, &mut r);
        }
        h.settle_accounts(map, t, &mut r);
        if t.new {
            h.take_up_trades(map);
        }
        h.events.sort_by_key(|e| e.year);
        super::annals::reckon(&mut h, map);
        h
    }

    #[allow(clippy::too_many_arguments)]
    fn found(&mut self, culture: u8, kind: Kind, x: i32, z: i32, year: i64, parent: Option<u16>, name: String, map: &Map, r: &mut Rng) -> u16 {
        let id = self.places.len() as u16;
        let coast = (-4..=4).any(|a| (-4..=4).any(|b| map.h[map.ix(x + a, z + b)] <= SEA));
        let (jx, jz) = (r.int(-8, 8), r.int(-8, 8));
        self.places.push(Settlement {
            id, name, culture, kind, x: x * 32 + 16 + jx, z: z * 32 + 16 + jz, founded: year, ended: None, people: if kind == Kind::Capital { 24 } else { 9 },
            wealth: 1.0, parent, coast, seed: hash(self.seed, &[id as i64, 77]), purpose: String::new(), calling: Calling::None,
        });
        id
    }
    fn tell(&mut self, year: i64, deed: Deed, c: &[u8], place: Option<u16>, people: Vec<String>, text: String) {
        self.events.push(Event { year, deed, cultures: c.to_vec(), place, people, text });
    }
    fn person(&self, c: u8, r: &mut Rng) -> String {
        names::full(c, names::given(c, r.chance(0.5), r), names::family(c, r))
    }
    pub fn living(&self) -> impl Iterator<Item = &Settlement> {
        self.places.iter().filter(|p| p.ended.is_none())
    }
    pub fn capital(&self, c: u8) -> Option<&Settlement> {
        self.places.iter().find(|p| p.kind == Kind::Capital && p.culture == c)
    }

    fn turn(&mut self, map: &Map, t: &Terms, year: i64, r: &mut Rng) {
        for c in 0..9u8 {
            let folk: u32 = self.places.iter().filter(|p| p.culture == c && p.ended.is_none()).map(|p| p.people).sum();
            if folk == 0 {
                continue;
            }
            // ---- crafts feed one another
            let k = self.crafts[c as usize];
            let bend = match c {
                HEARTH => [1.6, 0.8, 0.9, 1.0, 0.9, 0.6],
                CROWN => [1.1, 1.0, 1.4, 1.3, 1.1, 1.0],
                METRO => [1.0, 1.3, 1.6, 1.7, 0.5, 0.9],
                KURO => [0.7, 1.6, 1.7, 1.5, 0.4, 1.0],
                GRAU => [0.9, 1.2, 0.9, 0.8, 1.5, 1.6],
                YUKI => [1.0, 0.9, 1.2, 0.9, 1.7, 0.9],
                DEEP => [0.6, 1.8, 1.0, 1.1, 0.6, 1.0],
                SALT => [0.7, 0.8, 0.6, 1.4, 0.6, 1.4],
                _ => [1.0, 0.9, 1.3, 1.0, 1.7, 0.9],
            };
            let press = (folk as f32 / if t.new { 4200.0 } else { 900.0 }).min(1.6);
            let up = |v: f32, w: f32, help: f32| (v + 0.0019 * t.hurry * w * (0.45 + press) * (0.6 + help) * (1.0 - v * 0.55)).min(1.0);
            let before = k;
            let q = &mut self.crafts[c as usize];
            q.farming = up(k.farming, bend[0], k.metal);
            q.metal = up(k.metal, bend[1], k.trade);
            q.learning = up(k.learning, bend[2], k.trade);
            q.trade = up(k.trade, bend[3], k.farming);
            q.faith = up(k.faith, bend[4], 0.4);
            q.war = up(k.war, bend[5], k.metal);
            self.invent(c, before, year, r);
        }
        // ---- towns grow, and send out others
        for i in 0..self.places.len() {
            let p = self.places[i].clone();
            if p.ended.is_some() {
                continue;
            }
            let k = self.crafts[p.culture as usize];
            let fertile = Biome::from_u8(map.biome[map.ix(p.x / 32, p.z / 32)]).fertile();
            let cap = t.cap[Terms::kind(p.kind)] * (0.55 + 0.35 * k.farming + 0.2 * fertile + 0.15 * k.trade);
            let n = p.people as f32;
            let grow = n * 0.032 * t.hurry * (1.0 - n / cap) + r.f32();
            let q = &mut self.places[i];
            q.people = (n + grow).max(4.0) as u32;
            q.wealth = (q.wealth * 0.985 + 0.015 * (k.trade * 3.0 + k.metal * 0.9 + fertile * 0.8 + if q.kind == Kind::Capital { 0.9 } else { 0.0 })).clamp(0.2, 4.0);
            // promotion
            // (what was twelve people once is three times as many now)
            let (few, many) = if t.new { ((t.heads[3].1 as f32 * 0.68) as u32, (t.heads[2].1 as f32 * 0.62) as u32) } else { (14, 38) };
            if q.kind == Kind::Hamlet && q.people >= few && (year - q.founded) as f32 * t.hurry > 40.0 && r.chance(0.010 * t.hurry) {
                q.kind = Kind::Village;
            } else if q.kind == Kind::Village && q.people >= many && (year - q.founded) as f32 * t.hurry > 90.0 && r.chance(0.0055 * t.hurry) {
                q.kind = Kind::Town;
            }
            let children = match p.kind { Kind::Capital => 0.050, Kind::Town => 0.020, Kind::Village => 0.0068, _ => 0.0 } * t.hurry * t.leave;
            if n > cap * 0.45 && r.chance(children) && self.places.iter().filter(|s| s.ended.is_none()).count() < t.most {
                self.colonise(map, t, &p, year, r);
            }
        }
        self.fortunes(t, year, r);
    }

    fn colonise(&mut self, map: &Map, t: &Terms, from: &Settlement, year: i64, r: &mut Rng) {
        let c = from.culture;
        let reach = t.reach[Terms::kind(from.kind).min(2)];
        let (px, pz) = (from.x / 32, from.z / 32);
        let mut best: Vec<_> = (0..90)
            .filter_map(|_| {
                let (x, z) = (px + r.int(-reach, reach), pz + r.int(-reach, reach));
                let rim = t.rim.min(14);
                if !(rim..map.side - rim).contains(&x) || !(rim..map.side - rim).contains(&z) {
                    return None;
                }
                let s = suits(map, c, x, z);
                let room = self.places.iter().map(|p| {
                    let need = t.room[Terms::kind(p.kind).min(2)];
                    (((p.x / 32 - x).pow(2) + (p.z / 32 - z).pow(2)) as f32).sqrt() - need
                }).fold(99.0f32, f32::min);
                (s > 0.8 && room > 0.0).then_some((s + r.f32() * 0.8, x, z))
            })
            .collect();
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        let Some(&(_, x, z)) = best.iter().find(|q| room(map, c, q.1, q.2, 72)) else { return };
        let name = names::place(c, r);
        if self.places.iter().any(|p| p.name == name) {
            return;
        }
        // (nothing is younger than a few years: nobody could have anything to say of it yet)
        if t.new && year > NOW - 7 {
            return;
        }
        let id = self.found(c, Kind::Hamlet, x, z, year, Some(from.id), name.clone(), map, r);
        if r.chance(0.35) {
            let who = self.person(c, r);
            let why = ["over a well nobody would share", "with a borrowed plough and a stolen bell", "after a quarrel about a wedding", "to be nearer the river", "because the soil there was dark", "on the word of a dream", "with eleven others and a goat"];
            self.tell(year, Deed::Founding, &[c], Some(id), vec![who.clone()], format!("{who} left {} {} and raised the first house of {name}.", from.name, r.pick(&why)));
        }
    }

    fn invent(&mut self, c: u8, was: Crafts, year: i64, r: &mut Rng) {
        let now = self.crafts[c as usize];
        let steps: [(f32, f32, &[(f32, &str)]); 6] = [
            (was.farming, now.farming, &[(0.12, "three-field rotation"), (0.28, "the heavy plough"), (0.45, "grafted orchards"), (0.62, "glass over winter crops"), (0.80, "fertiliser from the air")]),
            (was.metal, now.metal, &[(0.10, "bloomery iron"), (0.26, "the blast furnace"), (0.42, "the steam engine"), (0.58, "electric light"), (0.74, "combustion engines"), (0.88, "thinking machines")]),
            (was.learning, now.learning, &[(0.12, "a common alphabet"), (0.28, "the printing press"), (0.46, "the germ theory of illness"), (0.62, "the telephone"), (0.80, "grafting of nerve to wire")]),
            (was.trade, now.trade, &[(0.14, "struck coinage"), (0.32, "letters of credit"), (0.52, "the exchange"), (0.72, "insurance against the Harvest")]),
            (was.faith, now.faith, &[(0.2, "the Litany of the Empty House"), (0.45, "the doctrine that something is owed"), (0.7, "the pilgrimage roads")]),
            (was.war, now.war, &[(0.15, "drilled infantry"), (0.38, "gunpowder"), (0.62, "the rifle"), (0.82, "the shock baton")]),
        ];
        for (a, b, list) in steps {
            for (at, what) in list {
                if a < *at && b >= *at {
                    let who = self.person(c, r);
                    let place = self.capital(c).map(|p| (p.id, p.name.clone()));
                    let (id, name) = place.map_or((None, "nowhere in particular".into()), |p| (Some(p.0), p.1));
                    self.tell(year, Deed::Invention, &[c], id, vec![who.clone()], format!("In {name}, {who} gave {} {what}.", PEOPLES[c as usize]));
                }
            }
        }
    }

    /// Luck, malice, and the other thing.
    fn fortunes(&mut self, t: &Terms, year: i64, r: &mut Rng) {
        let live: Vec<usize> = (0..self.places.len()).filter(|i| self.places[*i].ended.is_none()).collect();
        if live.is_empty() {
            return;
        }
        let pick = |r: &mut Rng| live[r.below(live.len())];
        if r.chance(t.trouble * t.hurry) {
            let i = pick(r);
            let p = self.places[i].clone();
            let c = p.culture;
            let who = self.person(c, r);
            let k = r.below(9);
            // (somebody has settled what sort of years those were)
            let k = if t.new && r.chance(t.luck.abs() * 0.7) { if t.luck < 0.0 { *r.pick(&[0, 0, 1, 1, 2, 4, 6]) } else { *r.pick(&[3, 3, 5, 7, 8]) } } else { k };
            match k {
                0 => {
                    self.places[i].people = (p.people as f32 * r.range(0.45, 0.75)) as u32 + 3;
                    let ill = r.pick(&["the grey cough", "weeping fever", "the sleeping sickness", "rust-lung", "petal pox"]);
                    self.tell(year, Deed::Plague, &[c], Some(p.id), vec![who.clone()], format!("{ill} took a third of {}. {who} kept the bell and rang it for each.", p.name));
                }
                1 => {
                    self.places[i].wealth *= 0.75;
                    self.tell(year, Deed::Famine, &[c], Some(p.id), vec![], format!("The harvest failed at {}. They ate the seed corn, and then the horses.", p.name));
                }
                2 => {
                    self.places[i].wealth *= 0.7;
                    let what = r.pick(&["fire went from roof to roof and stopped at the river", "the hill came down in the night", "a flood stood in the streets for nine days", "a storm took every tile", "the ground opened under the market"]);
                    self.tell(year, Deed::Disaster, &[c], Some(p.id), vec![], format!("At {}, {what}.", p.name));
                }
                3 => {
                    let what = r.pick(&["a bell that can be heard in three valleys", "a clock that has never been wrong", "a library with a door for every letter", "a bridge without a single nail", "a garden on a roof", "a mural of everyone then living"]);
                    self.places[i].wealth = (p.wealth + 0.5).min(4.0);
                    self.tell(year, Deed::Wonder, &[c], Some(p.id), vec![who.clone()], format!("{who} finished {what} in {}.", p.name));
                }
                4 => {
                    let what = r.pick(&["the dead do not leave but are collected", "the soil is listening", "children are lent, not given", "all fences face inward", "the moon is an eye half closed"]);
                    self.tell(year, Deed::Heresy, &[c], Some(p.id), vec![who.clone()], format!("{who} taught in {} that {what}. The teaching was forbidden, and is still taught.", p.name));
                }
                5 => {
                    let what = r.pick(&["walked out alone against forty raiders and came back with their boots", "went down the well after a child and brought up two", "lived a winter in the blight and drew a map of it", "cut the wires on a feeding machine and lost both hands", "talked an army into going home"]);
                    self.tell(year, Deed::Hero, &[c], Some(p.id), vec![who.clone()], format!("{who} of {} {what}.", p.name));
                }
                6 => {
                    let what = r.pick(&["Birds flew in a ring over {} for a week", "Every clock in {} stopped at the same minute", "A calf was born in {} with a number on its ear", "The wells of {} tasted of iron for a season", "In {} everybody dreamed of the same long corridor"]);
                    self.tell(year, Deed::Omen, &[c], Some(p.id), vec![], format!("{}.", what.replace("{}", &p.name)));
                }
                _ => {
                    let o = r.below(9) as u8;
                    if o != c {
                        let v = (self.ties[c as usize][o as usize] + 0.15).min(1.0);
                        self.ties[c as usize][o as usize] = v;
                        self.ties[o as usize][c as usize] = v;
                        let other = self.person(o, r);
                        if r.chance(0.5) {
                            self.tell(year, Deed::Marriage, &[c, o], Some(p.id), vec![who.clone(), other.clone()], format!("{who} married {other} at {}, and {} and {} drank from one cup.", p.name, PEOPLES[c as usize], PEOPLES[o as usize]));
                        } else {
                            self.tell(year, Deed::Trade, &[c, o], Some(p.id), vec![who.clone()], format!("{who} opened the road from {} to {}, and prices fell in both.", p.name, PEOPLES[o as usize]));
                        }
                    }
                }
            }
        }
        // ---- war is mostly between neighbours who already dislike each other
        if (year - t.first) as f32 * t.hurry > 89.0 && r.chance(t.war * t.hurry) {
            let i = pick(r);
            let a = self.places[i].clone();
            let near = live.iter().filter(|j| self.places[**j].culture != a.culture).min_by_key(|j| {
                let b = &self.places[**j];
                (b.x - a.x).pow(2) / 64 + (b.z - a.z).pow(2) / 64
            });
            if let Some(&j) = near {
                let b = self.places[j].clone();
                let (ca, cb) = (a.culture as usize, b.culture as usize);
                let heat = -self.ties[ca][cb] + self.crafts[ca].war * 0.5 + if a.culture == SALT { 0.4 } else { 0.0 } + t.heat;
                if heat > 0.1 {
                    let who = self.person(a.culture, r);
                    let foe = self.person(b.culture, r);
                    let wins = self.crafts[ca].war * a.people as f32 * r.range(0.6, 1.4) > self.crafts[cb].war * b.people as f32 * r.range(0.6, 1.4);
                    let v = (self.ties[ca][cb] - 0.35).max(-1.0);
                    self.ties[ca][cb] = v;
                    self.ties[cb][ca] = v;
                    if a.culture == SALT && b.kind != Kind::Capital {
                        self.places[j].wealth *= 0.7;
                        self.tell(year, Deed::Raid, &[a.culture, b.culture], Some(b.id), vec![who.clone()], format!("{who}'s boats came to {} at low tide and left with the bells, the flour and eleven people.", b.name));
                    } else {
                        let why = r.pick(&["a boundary stone", "a drowned envoy", "the price of salt", "a stolen bride who had not been stolen", "grazing", "a bridge toll", "a song"]);
                        self.places[j].people = (b.people as f32 * 0.8) as u32 + 3;
                        self.places[i].people = (a.people as f32 * 0.86) as u32 + 3;
                        let end = if wins { format!("{who} took {}", b.name) } else { format!("{foe} held {}", b.name) };
                        self.tell(year, Deed::War, &[a.culture, b.culture], Some(b.id), vec![who.clone(), foe], format!("{} and {} fought over {why}. {end}, and the fields there are still full of iron.", PEOPLES[ca], PEOPLES[cb]));
                        // small places can change hands for good
                        if wins && b.kind == Kind::Hamlet && r.chance(0.5) {
                            self.places[j].culture = a.culture;
                        }
                        // and some are not there afterwards
                        if t.new && wins && matches!(b.kind, Kind::Village | Kind::Hamlet | Kind::Town) && r.chance(0.22) && self.places[j].culture == b.culture {
                            self.fall(t, j, year, r);
                            let how = r.pick(&["Nobody put the fires out", "They took down the walls stone by stone, and sowed salt", "The bell is in somebody else's tower now", "It burned for three days and could be seen from the sea"]);
                            self.tell(year, Deed::War, &[a.culture, b.culture], Some(b.id), vec![], format!("{} was not built again. {how}.", b.name));
                        }
                    }
                }
            }
        }
        if r.chance(0.012) {
            let (a, b) = (r.below(9), r.below(9));
            if a != b && self.ties[a][b] < -0.2 {
                self.ties[a][b] = 0.05;
                self.ties[b][a] = 0.05;
                let (pa, pb) = (self.person(a as u8, r), self.person(b as u8, r));
                self.tell(year, Deed::Peace, &[a as u8, b as u8], None, vec![pa.clone(), pb.clone()], format!("{pa} and {pb} signed a peace between {} and {} on the back of a grain receipt.", PEOPLES[a], PEOPLES[b]));
            }
        }
        // ---- the Harvest comes on a rhythm nobody has been able to prove
        let due = year.rem_euclid(37) == 11;
        let many = if !t.new { (due || (year > 250 && r.chance(0.010))) as i32 } else { (if due { t.harvest.floor() as i32 + r.chance(t.harvest.fract()) as i32 } else { 0 }) + r.chance(0.008 * t.harvest * t.hurry) as i32 };
        for _ in 0..many {
            let ripe: Vec<usize> = live.iter().copied().filter(|i| self.places[*i].kind != Kind::Capital && self.places[*i].people > 12 && self.places[*i].ended.is_none()).collect();
            if ripe.is_empty() {
                return;
            }
            let i = ripe[r.below(ripe.len())];
            let p = self.places[i].clone();
            let texts = [
                "was found empty. Suppers were on the tables, still warm in the middle",
                "did not light its lamps. Those who went to look found every door open and every bed made",
                "went silent between one bell and the next. The dogs were still there. They would not cross the square",
                "was gone by morning. In the mud were tracks like a rake's, all the same distance apart",
                "sent no carts to market. There was a tag nailed to the gate with a number on it, and the number was the number of people",
            ];
            self.fall(t, i, year, r);
            let text = r.pick(&texts);
            self.tell(year, Deed::Harvest, &[p.culture], Some(p.id), vec![], format!("{} {text}.", p.name));
            if self.places[i].ended.is_none() {
                self.tell(year + 1, Deed::Founding, &[p.culture], Some(p.id), vec![], format!("By the next spring others had moved into the empty houses of {}. They say that the beds were still good.", p.name));
            }
        }
    }

    /// A place falls silent. Where hardly anything is to be left of what was, somebody has moved in by the next year.
    fn fall(&mut self, t: &Terms, i: usize, year: i64, r: &mut Rng) {
        let p = &mut self.places[i];
        if t.new && !r.chance(t.ruins) {
            p.people = p.people / 4 + 3;
            return;
        }
        p.ended = Some(year);
        p.kind = Kind::Ruin;
    }

    /// Bring the numbers to the present day and place what stands alone.
    fn settle_accounts(&mut self, map: &Map, t: &Terms, r: &mut Rng) {
        // the smallest peoples still get a proper seat
        for i in 0..self.places.len() {
            let p = &mut self.places[i];
            if p.ended.is_none() {
                let (lo, hi) = t.heads[Terms::kind(p.kind)];
                p.people = p.people.clamp(lo, hi);
                if p.kind == Kind::Capital {
                    p.wealth = p.wealth.max(2.3);
                }
                if t.wealth != 0.0 {
                    p.wealth = (p.wealth + t.wealth * 1.3).clamp(0.2, 4.0);
                }
            }
        }
        // the largest towns have what the capital had no room for, and it is what they are known by
        for c in 0..9u8 {
            let works = super::site::great_works(c, map.seed, map.set.plans);
            let n = if t.new { (2.0 + (works.len() as f32 - 2.0) * t.marvels).round().max(0.0) as usize } else { works.len() };
            let works: Vec<u16> = if t.new && t.marvels < 0.05 || works.is_empty() { vec![] } else { works.iter().copied().cycle().take(n).collect() };
            let mut towns: Vec<(u32, u16)> = self.places.iter().filter(|p| p.culture == c && p.kind == Kind::Town && p.ended.is_none()).map(|p| (p.people, p.id)).collect();
            towns.sort_by_key(|t| (std::cmp::Reverse(t.0), t.1));
            let seat = self.capital(c).map(|p| (0, p.id));
            for (k, (_, id)) in seat.into_iter().chain(seat).chain(towns).take(works.len()).enumerate() {
                let p = &mut self.places[id as usize];
                if k >= 2 {
                    p.purpose = format!("great:{k}");
                    p.people = p.people.max(if t.new { (t.heads[1].0 + t.heads[1].1) / 2 } else { 110 });
                }
                let (name, since) = (p.name.clone(), p.founded);
                let what = super::arch::title(works[k], c);
                let what = if what.starts_with("the ") || what.starts_with(char::is_uppercase) { what.to_string() } else { format!("the {what}") };
                let who = self.person(c, r);
                let year = (since + (NOW - since) * r.int(40, 92) as i64 / 100).max(since + 20).min(NOW - 2);
                let how = r.pick(&["It took three generations, and the first of them never saw the roof", "Nobody has counted what it cost, and nobody asks", "It was meant to be half the size", "The builders were paid in bread and buried under it", "They say it was finished in the dark, and that not all the hands were theirs"]);
                self.tell(year, Deed::Wonder, &[c], Some(id), vec![who.clone()], format!("{who} finished {what} at {name}. {how}."));
            }
        }
        // the Husbandry keeps its works away from roads and near where towns went missing
        let ruins: Vec<Settlement> = self.places.iter().filter(|p| p.kind == Kind::Ruin).cloned().collect();
        let far = |s: &Self, x: i32, z: i32, d: i32| s.places.iter().all(|p| (p.x / 32 - x).pow(2) + (p.z / 32 - z).pow(2) > d * d);
        let mut n = 0;
        for k in 0..2400 {
            if n >= t.works as usize {
                break;
            }
            // first where the ground has already turned; the greatest sore is round the heart of it
            let (x, z) = if let Some(s) = map.sores.get(k / 12) {
                let q = (k % 12) as i32;
                (s.0 + r.int(-q, q), s.1 + r.int(-q, q))
            } else if k % 2 == 0 && !ruins.is_empty() {
                let p = &ruins[r.below(ruins.len())];
                (p.x / 32 + r.int(-34, 34), p.z / 32 + r.int(-34, 34))
            } else {
                (r.int(20, map.side - 21), r.int(20, map.side - 21))
            };
            let i = map.ix(x, z);
            if !(20..map.side - 20).contains(&x) || !(20..map.side - 20).contains(&z) || map.h[i] <= SEA + 3.0 || map.h[i] > 140.0 || map.lake[i] > 0.0 || !far(self, x, z, if t.new { (17.0 * t.room[1] / 18.0) as i32 } else { 17 }) || map.sight_at(x * 32 + 16, z * 32 + 16, 130).is_some() {
                continue;
            }
            let heart = n == 0;
            let name = if heart { "the Granary".to_string() } else { format!("Plot {}", r.int(11, 988)) };
            let id = self.found(HUSK, Kind::Works, x, z, -(r.int(200, 9000) as i64), None, name, map, r);
            self.places[id as usize].people = 0;
            self.places[id as usize].purpose = if heart { "heart" } else { ["pens", "line", "vats", "render", "ledger", "scrap"][n % 6] }.into();
            n += 1;
        }
        // the cities of whoever was here before, where people do not go, and have mostly not been
        let mut n = 0;
        for k in 0..6000 {
            if n >= t.lost {
                break;
            }
            let (x, z) = (r.int(24, map.side - 25), r.int(24, map.side - 25));
            let i = map.ix(x, z);
            let wild = matches!(Biome::from_u8(map.biome[i]), Biome::Jungle | Biome::Desert | Biome::Darkwood | Biome::Taiga | Biome::SnowTaiga | Biome::Badlands | Biome::Marsh | Biome::Redwood | Biome::Volcanic | Biome::Mangrove | Biome::Bamboo | Biome::Tundra);
            if !(wild || k > 4000) || map.h[i] <= SEA + 2.0 || map.h[i] > 170.0 || map.lake[i] > 0.0 || !far(self, x, z, 20) || map.sight_at(x * 32 + 16, z * 32 + 16, 170).is_some() || !room(map, 0, x, z, 110) {
                continue;
            }
            let name = super::fallen::elder_name(r);
            if self.places.iter().any(|p| p.name == name) {
                continue;
            }
            let c = *r.pick(&[GRAU, OSSU, CROWN, YUKI, OSSU]);
            let year = -(r.int(900, 7000) as i64);
            let id = self.found(c, Kind::Ruin, x, z, year, None, name.clone(), map, r);
            let q = &mut self.places[id as usize];
            q.purpose = "lost".into();
            q.people = 0;
            q.wealth = 4.0;
            q.ended = Some(year + r.int(300, 700) as i64);
            // somebody has seen a wall. Nobody believed them
            if r.chance(0.45) {
                let near = self.living().filter(|p| p.culture < 9).min_by_key(|p| (p.x / 32 - x).pow(2) + (p.z / 32 - z).pow(2)).map(|p| (p.culture, p.name.clone()));
                if let Some((c, from)) = near {
                    let who = self.person(c, r);
                    let what = r.pick(&["a stair that went down into the roots and was swept", "windows with a light behind them that was not a fire", "a street of black stone with no moss on it", "a door too tall for anybody", "letters as long as a man, which stopped when he looked at them"]);
                    self.tell(r.int(300, NOW as i32 - 3) as i64, Deed::Omen, &[c], None, vec![who.clone()], format!("{who} came back to {from} from nine days in the wild and spoke of {what}. Nobody went to look."));
                }
            }
            n += 1;
        }
        // lonely places
        let list = ["mine", "mine", "mine", "shrine", "lighthouse", "camp", "camp", "camp", "watch", "observatory", "monastery", "mast", "quarry", "camp", "shrine", "ruin", "ruin", "monument", "mill", "graveyard"];
        for k in 0..5200 {
            let got = self.places.iter().filter(|p| p.kind == Kind::Outpost).count();
            if got >= t.lonely {
                break;
            }
            let (x, z) = (r.int(16, map.side - 17), r.int(16, map.side - 17));
            let i = map.ix(x, z);
            if map.h[i] <= SEA + 1.0 || map.lake[i] > 0.0 || map.h[i] > 200.0 || !far(self, x, z, 10) || map.sight_at(x * 32 + 16, z * 32 + 16, 90).is_some() {
                continue;
            }
            // (and not within sight of a city that nobody knows of)
            if t.new && self.places.iter().any(|p| p.lost() && (((p.x / 32 - x).pow(2) + (p.z / 32 - z).pow(2)) as f32).sqrt() < 16.0) {
                continue;
            }
            let what = list[(k + got) % list.len()];
            let coast = (-2..=2).any(|a| (-2..=2).any(|b| map.h[map.ix(x + a, z + b)] <= SEA));
            let ok = match what {
                "lighthouse" => coast,
                "mine" | "quarry" => map.rough[i] > 0.34 && map.h[i] < 170.0,
                "observatory" | "watch" | "mast" => map.h[i] > 96.0,
                "mill" => map.rough[i] < 0.4,
                _ => true,
            };
            if !ok {
                continue;
            }
            // whoever lives nearest calls it theirs
            let c = self.living().filter(|p| p.culture < 9).min_by_key(|p| (p.x / 32 - x).pow(2) + (p.z / 32 - z).pow(2)).map_or(0, |p| p.culture);
            let year = r.int(120, NOW as i32 - 4) as i64;
            let base = names::place(c, r);
            let id = self.found(c, Kind::Outpost, x, z, year, None, format!("{base} {}", match what { "mine" => "Mine", "shrine" => "Shrine", "lighthouse" => "Light", "camp" => "Camp", "watch" => "Watch", "observatory" => "Observatory", "monastery" => "Abbey", "mast" => "Mast", "quarry" => "Quarry", "monument" => "Stone", "mill" => "Mill", "graveyard" => "Field", _ => "Ruins" }), map, r);
            let q = &mut self.places[id as usize];
            q.purpose = what.into();
            q.people = match what { "mine" => 9, "monastery" => 10, "camp" => 4, "quarry" => 5, "ruin" | "monument" | "graveyard" => 0, _ => 2 };
            q.wealth = r.range(0.4, 2.4);
        }
        for c in 0..9u8 {
            let who = self.person(c, r);
            self.rulers.push((c, who, NOW - r.int(1, 30) as i64));
        }
        self.keep_alight();
    }

    /// Two or three of the lost cities were never empty. Not the nearest, or somebody would have smelt the bread; and not the
    /// furthest, or nobody ever will: some days' walk from the nearest town. Somebody once saw a light there. (With dice of its own, so
    /// that everything else is where it always was.)
    fn keep_alight(&mut self) {
        let mut r = Rng::new(hash(self.seed, &[0xE1DE2]));
        let town = |p: &&Settlement| p.culture < 9 && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village);
        let near = |h: &History, q: &Settlement| h.living().filter(town).map(|p| (((p.x - q.x) as f32).hypot((p.z - q.z) as f32) as i32, p.id)).min().unwrap_or((0, 0));
        let mut v: Vec<(i32, u16, u16)> = self.places.iter().filter(|p| p.lost()).map(|p| { let n = near(self, p); (n.0, p.id, n.1) }).collect();
        // (and one with a wall about it, if there is the choice: there has to be a gate for somebody to come in by)
        v.sort_by_key(|x| { let off = if x.0 < 1100 { 9000 } else { (x.0 - 2600).abs() }; (off + !matches!(self.places[x.1 as usize].culture, GRAU | OSSU) as i32 * 1300, x.1) });
        let n = match v.len() { 0 | 1 => v.len(), 2..=4 => 2, _ => 3 };
        for (_, id, by) in v.into_iter().take(n) {
            let q = &mut self.places[id as usize];
            q.purpose = KEPT.into();
            q.people = r.int(36, 52) as u32;
            let (c, from) = { let p = &self.places[by as usize]; (p.culture, p.name.clone()) };
            let who = self.person(c, &mut r);
            let what = *r.pick(&[
                "a broom leaning at a door in the wild, and the bristles wet",
                "a stair with nobody on it, and a candle burning on every ninth step",
                "washing on a line, all of it white, between two towers that were dead before there were years",
                "somebody who was sweeping a street of black stone, and who looked up, and put a finger to their lips",
                "a light in a window, and then in the next, and the next, as if it was being carried to bed",
            ]);
            self.tell(r.int(540, NOW as i32 - 3) as i64, Deed::Omen, &[c], None, vec![who.clone()], format!("{who} came home to {from} out of the wild and spoke of {what}. It was put down to the mushrooms."));
        }
    }

    /// What every place lives by, since when, and who buys it. (With dice of its own. The largest places choose first, and who comes after them does
    /// something else.)
    fn take_up_trades(&mut self, map: &Map) {
        let mut r = Rng::new(hash(self.seed, &[0xCA11]));
        let mut order: Vec<usize> = (0..self.places.len()).filter(|i| { let p = &self.places[*i]; p.ended.is_none() && p.culture < 9 && Terms::kind(p.kind) < 4 && !matches!(p.kind, Kind::Outpost | Kind::Works | Kind::Nest) }).collect();
        order.sort_by_key(|i| (Terms::kind(self.places[*i].kind), *i));
        let far = |a: &Settlement, b: &Settlement| ((a.x - b.x) as f32).hypot((a.z - b.z) as f32);
        for i in order.iter().copied() {
            let p = self.places[i].clone();
            let busy: Vec<Calling> = order.iter().map(|j| &self.places[*j]).filter(|q| q.id != p.id && q.calling != Calling::None && far(q, &p) < if q.culture == p.culture { 5200.0 } else { 2600.0 }).map(|q| q.calling).collect();
            let c = terms::calling(map, &p, &busy, &mut r);
            let q = &mut self.places[i];
            q.calling = c;
            q.wealth = (q.wealth + match c { Calling::Market | Calling::Port | Calling::Spa | Calling::Wine | Calling::College => 0.3, Calling::Fishing | Calling::Herding | Calling::Quarry | Calling::Garrison => -0.2, _ => 0.0 }).clamp(0.2, 4.0);
            if matches!(p.kind, Kind::Town | Kind::Village) && r.chance(if p.kind == Kind::Town { 0.9 } else { 0.35 }) {
                let who = self.person(p.culture, &mut r);
                let year = p.founded + ((NOW - p.founded) as f32 * r.range(0.15, 0.8)) as i64;
                self.tell(year.min(NOW - 2), Deed::Trade, &[p.culture], Some(p.id), vec![who.clone()], began(c, &who, &p.name, &mut r));
            }
        }
        // ---- and who buys it
        let sells = |c: Calling| -> &'static [&'static str] {
            match c {
                Calling::Farming => &["flour", "barley", "cheese"], Calling::Herding => &["wool", "hides", "mutton on the hoof"], Calling::Fishing => &["salt fish", "eels in barrels", "lamp oil"], Calling::Mining => &["iron", "coal", "silver, a little", "copper"],
                Calling::Quarry => &["cut stone", "millstones", "slate"], Calling::Timber => &["planks", "pit props", "charcoal"], Calling::Industry => &["machine parts", "cloth by the mile", "wire", "nails"], Calling::Wine => &["wine", "brandy", "vinegar"],
                Calling::Port => &["what comes in by ship", "spice", "news"], Calling::College => &["books", "doctors"], Calling::Pilgrims => &["candles", "blessings"], _ => &[],
            }
        };
        for i in order.iter().copied() {
            let p = self.places[i].clone();
            let goods = sells(p.calling);
            if goods.is_empty() || p.kind == Kind::Hamlet {
                continue;
            }
            // whoever is large and near, and on speaking terms; and if it is somebody else's town, so much the better for the story
            let mut v: Vec<(f32, usize)> = order.iter().copied().filter(|j| *j != i && matches!(self.places[*j].kind, Kind::Capital | Kind::Town) && self.places[*j].calling != p.calling).map(|j| {
                let q = &self.places[j];
                let like = if q.culture == p.culture { 0.25 } else { self.ties[p.culture as usize][q.culture as usize] };
                (far(q, &p) * (1.3 - like * 0.6) * if q.kind == Kind::Capital { 0.6 } else { 1.0 } * r.range(0.8, 1.25), j)
            }).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, j) in v.into_iter().take(if p.kind == Kind::Town { 2 } else { 1 }) {
                let q = self.places[j].clone();
                if self.ties[p.culture as usize][q.culture as usize] < -0.45 && p.culture != q.culture {
                    continue;
                }
                let since = (p.founded.max(q.founded) + 12).min(NOW - 3);
                let since = since + ((NOW - since) as f32 * r.range(0.2, 0.95)) as i64;
                let what = *r.pick(goods);
                self.routes.push(Route { from: p.id, to: q.id, what: what.into(), since });
                if p.kind == Kind::Town && r.chance(0.55) || p.culture != q.culture && r.chance(0.5) {
                    let (who, other) = (self.person(p.culture, &mut r), self.person(q.culture, &mut r));
                    let how = r.pick(&["They shook hands on it, and each counted their fingers afterwards", "It was written on the back of a hymn", "Nobody has changed the price since", "The first cart was robbed, and the second had a dog on it", "Both of them thought they had cheated the other"]);
                    self.tell(since, Deed::Trade, &[p.culture, q.culture], Some(p.id), vec![who.clone(), other.clone()], format!("{who} of {} agreed with {other} of {} on a price for {what}. {how}.", p.name, q.name));
                }
            }
        }
    }

    /// Who holds the seat of a people now.
    pub fn ruler(&self, c: u8) -> &str {
        self.rulers.iter().rev().find(|r| r.0 == c).map_or("nobody", |r| &r.1)
    }

    /// What is remembered about a place.
    pub fn about(&self, id: u16) -> Vec<&Event> {
        self.events.iter().filter(|e| e.place == Some(id)).collect()
    }

    /// The chronicle as a book would have it.
    pub fn chronicle(&self) -> String {
        self.events.iter().map(|e| format!("{}. {}", e.year, e.text)).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_centuries() {
        let m = Map::generate(5);
        let t = std::time::Instant::now();
        let h = History::write(&m);
        let live = h.living().count();
        let folk: u32 = h.living().map(|p| p.people).sum();
        let mut by = std::collections::BTreeMap::new();
        for p in &h.places {
            *by.entry(format!("{:?}", p.kind)).or_insert(0) += 1;
        }
        eprintln!("{:.0} ms: {live} places, {folk} people, {} events, {by:?}", t.elapsed().as_secs_f32() * 1e3, h.events.len());
        for e in h.events.iter().step_by(h.events.len() / 14 + 1) {
            eprintln!("  {}: {}", e.year, e.text);
        }
        assert!(live >= 180, "{live}");
        assert!((20_000..60_000).contains(&folk));
        assert!(h.places.iter().filter(|p| p.kind == Kind::Capital).count() == 9);
        assert!(h.places.iter().any(|p| p.kind == Kind::Ruin) && h.places.iter().filter(|p| p.kind == Kind::Works).count() >= 7);
        // two or three of the lost cities are lived in; and whoever only asks who is alive does not hear of it
        let kept: Vec<_> = h.places.iter().filter(|p| p.kept()).collect();
        assert!((2..=3).contains(&kept.len()) && kept.iter().all(|p| p.lost() && p.kind == Kind::Ruin && p.ended.is_some() && (36..=52).contains(&p.people)), "{kept:?}");
        assert!(h.places.iter().any(|p| p.lost() && !p.kept()) && !h.living().any(|p| p.lost()));
        for p in &kept {
            let far = h.living().filter(|q| q.people > 20).map(|q| ((p.x - q.x) as f32).hypot((p.z - q.z) as f32)).fold(1e9, f32::min);
            eprintln!("  {}, {} people, {far:.0} m from the nearest town", p.name, p.people);
            assert!(h.living().all(|q| ((p.x - q.x) as f32).hypot((p.z - q.z) as f32) > 400.0), "{} has neighbours", p.name);
            assert!(!h.events.iter().any(|e| e.text.contains(&p.name)), "{} is in the chronicle", p.name);
        }
        assert!(h.events.iter().filter(|e| e.text.ends_with("It was put down to the mushrooms.")).count() == kept.len(), "nobody has seen a light");
        let mut names = std::collections::HashSet::new();
        for p in &h.places {
            assert!(names.insert(p.name.clone()) || p.kind == Kind::Outpost || p.kind == Kind::Works, "two places called {}", p.name);
            assert!(m.h[m.ix(p.x / 32, p.z / 32)] > SEA);
        }
    }
}
