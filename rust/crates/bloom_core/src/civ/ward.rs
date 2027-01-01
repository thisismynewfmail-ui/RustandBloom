//! Quarters, and the neighbourhoods they are made of.
//!
//! A town is not one place. Its heart is old and close, the works are downhill and downwind, whoever can
//! afford to lives above the smoke, and somewhere there is a street that does not wake up until dark. The
//! land decides which side is which: height, water, and where the roads come in. Each neighbourhood then
//! has its own name, purse, street plan and way of building, and everything put up there later goes by them.

use super::arch::*;
use super::grow::Field;
use super::history::Kind;
use super::names;
use super::style::*;
use super::terms::Calling;
use super::town::Town;
use crate::noise::fbm2;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Quarter {
    /// Where it began: the square, and whatever is grand.
    Heart,
    Market,
    Homes,
    /// Money, at a distance from where it is made.
    Villas,
    Slum,
    Works,
    Harbour,
    /// Lit after dark, shut in the morning.
    Night,
    Faith,
    Garrison,
    College,
    /// Where the town turns back into fields.
    Edge,
    /// People from somewhere else, building as they do at home.
    Foreign,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ward {
    /// the neighbourhood's own name
    pub name: String,
    /// and that of the quarter it is part of
    pub quarter: String,
    pub kind: Quarter,
    /// its middle, in the world
    pub x: i32,
    pub z: i32,
    /// how well off, 0..4
    pub tier: f32,
    /// the family of building it favours, counted from 1; 0 is no preference
    pub look: u8,
    /// whose hands built it
    pub culture: u8,
    /// the design all its houses come from (`guild::gene`); nought where nobody has thought of that
    #[serde(default)]
    pub gene: u64,
}

impl Quarter {
    /// How much better or worse off than the town as a whole.
    fn purse(self) -> f32 {
        match self {
            Quarter::Heart => 0.7,
            Quarter::Market => 0.3,
            Quarter::Homes => 0.0,
            Quarter::Villas => 1.5,
            Quarter::Slum => -1.9,
            Quarter::Works => -0.9,
            Quarter::Harbour => -0.5,
            Quarter::Night => 0.1,
            Quarter::Faith => 0.4,
            Quarter::Garrison => 0.0,
            Quarter::College => 0.8,
            Quarter::Edge => -0.5,
            Quarter::Foreign => -0.3,
        }
    }
    /// What one says of it to somebody who has never been.
    pub fn says(self) -> &'static str {
        match self {
            Quarter::Heart => "the old middle of town",
            Quarter::Market => "where the shops are",
            Quarter::Homes => "where people live",
            Quarter::Villas => "where the money lives",
            Quarter::Slum => "where the rent is low, and so is the ceiling",
            Quarter::Works => "chimneys and warehouses",
            Quarter::Harbour => "by the water",
            Quarter::Night => "where the lights are, after dark",
            Quarter::Faith => "bells and candles",
            Quarter::Garrison => "walls and uniforms",
            Quarter::College => "books, and people carrying them",
            Quarter::Edge => "the last houses before the fields",
            Quarter::Foreign => "people from elsewhere, and their cooking",
        }
    }
    /// Blocks here: how far apart its streets run, across and along.
    pub fn block(self, culture: u8) -> (f32, f32) {
        let (a, b) = match self {
            Quarter::Heart => (40.0, 38.0),
            Quarter::Market => (42.0, 44.0),
            Quarter::Homes => (44.0, 50.0),
            Quarter::Villas => (62.0, 58.0),
            Quarter::Slum => (30.0, 34.0),
            Quarter::Works => (66.0, 60.0),
            Quarter::Harbour => (46.0, 56.0),
            Quarter::Night => (34.0, 38.0),
            Quarter::Faith => (58.0, 54.0),
            Quarter::Garrison => (58.0, 56.0),
            Quarter::College => (56.0, 58.0),
            Quarter::Edge => (62.0, 66.0),
            Quarter::Foreign => (38.0, 42.0),
        };
        let k = match culture { METRO => 1.12, CROWN => 1.06, KURO => 0.96, GRAU | OSSU => 0.94, _ => 1.0 };
        (a * k, b * k)
    }
}

/// How much a kind of building belongs in a kind of quarter, 0..1.
pub fn likes(q: Quarter, a: u16) -> f32 {
    let cat = ARCHES[a as usize].cat;
    let a = kin(a);
    match q {
        Quarter::Heart => match a {
            TOWN_HALL | COURTHOUSE | BANK | GUILDHALL | CLOCK_TOWER | MONUMENT | ARCH | CATHEDRAL | POST_OFFICE | MUSEUM | HOTEL => 1.0,
            CAFE | RESTAURANT | BOOKSHOP | JEWELLER | LIBRARY | TEMPLE | THEATRE => 0.6,
            _ => if matches!(cat, Cat::Civic) { 0.4 } else { 0.1 },
        },
        Quarter::Market => match a {
            MARKET_HALL | DEPARTMENT | GENERAL | GROCER | BUTCHER | BAKERY | TAILOR | TOYSHOP | FURNITURE | ELECTRONICS | FLORIST | BARBER => 1.0,
            _ => match cat { Cat::Shop => 0.9, Cat::Table => 0.6, _ => 0.0 },
        },
        Quarter::Homes => match a {
            BAKERY | GROCER | GENERAL | SCHOOL | PLAYGROUND | BARBER | CLINIC | PARK | CHAPEL | SHRINE | MART | POST_OFFICE | TAVERN | PHARMACY => 0.7,
            _ => if cat == Cat::Home { 0.5 } else { 0.1 },
        },
        Quarter::Villas => match a {
            PARK | EMBASSY | OBSERVATORY | JEWELLER | TEAHOUSE | GREENHOUSE | GYM | RESTAURANT | LIBRARY => 0.8,
            _ => 0.0,
        },
        Quarter::Slum => match a {
            PAWN | LODGING | SOAPWORKS | TANNERY | ORPHANAGE | PRISON | SMOKEHOUSE | TENEMENT | STREETFOOD | RECYCLER => 1.0,
            TAVERN | COBBLER | CHAPEL | SHRINE | TOILETS => 0.6,
            _ => 0.0,
        },
        Quarter::Works => match a {
            FACTORY | FOUNDRY | WAREHOUSE | GENERATOR | SAWMILL | BREWERY | TANNERY | SMITHY | GARAGE | MASON | STATION | WATER_TOWER | MINE_HEAD => 1.0,
            _ => match cat { Cat::Craft | Cat::Works => 0.8, Cat::Shop => 0.0, _ => 0.0 },
        },
        Quarter::Harbour => match a {
            FISHERY | WAREHOUSE | BOATYARD | INN | TAVERN | SMOKEHOUSE | LODGING | NOODLES => 1.0,
            _ => 0.0,
        },
        Quarter::Night => match a {
            CLUB | CASINO | MUSIC_HALL | THEATRE | ARCADE | NOODLES | HOTEL | BATHHOUSE => 1.0,
            TAVERN | STREETFOOD | RESTAURANT | MART | TEAHOUSE => 0.8,
            // (nobody puts swings up here)
            PLAYGROUND | GYM | ARENA | PARK => 0.0,
            _ => match cat { Cat::Play => 0.6, Cat::Table => 0.6, _ => 0.0 },
        },
        Quarter::Faith => match cat { Cat::Faith => 1.0, _ => if matches!(a, SCHOOL | ORPHANAGE | CLINIC | SOAPWORKS | GRAVEYARD) { 0.6 } else { 0.0 } },
        Quarter::Garrison => match a {
            BARRACKS | WATCH_HOUSE | ARMS | WATCHTOWER | PRISON | GYM | FIRE_STATION | SMITHY | STABLE => 1.0,
            _ => 0.0,
        },
        Quarter::College => match a {
            ACADEMY | SCHOOL | LIBRARY | BOOKSHOP | LABORATORY | OBSERVATORY | MUSEUM | PRESS_HOUSE | BINDERY => 1.0,
            CAFE | HOSPITAL | PARK => 0.6,
            _ => 0.0,
        },
        Quarter::Edge => match cat { Cat::Farm => 1.0, _ => if matches!(a, TAVERN | SMITHY | STABLE | GRAVEYARD | WINDMILL) { 0.4 } else { 0.0 } },
        Quarter::Foreign => match a {
            RESTAURANT | TEAHOUSE | SHRINE | GROCER | TAILOR | NOODLES | GENERAL | BATHHOUSE => 0.8,
            _ => 0.0,
        },
    }
}

/// What they call a part of town of that kind, `{}` standing for a word of their own. Several, so that two
/// of a kind need not share a name.
fn words(c: u8, q: Quarter) -> &'static [&'static str] {
    use Quarter::*;
    match (c, q) {
        (HEARTH, Heart) => &["the Green", "Old Cross", "the Wellstead"],
        (HEARTH, Market) => &["Cheapacre", "Butter Row", "{} Market"],
        (HEARTH, Homes) => &["{} End", "{} Row", "{} Garth", "{} Croft", "{}side"],
        (HEARTH, Villas) => &["{} Rise", "High Acre", "Larkhill"],
        (HEARTH, Slum) => &["the Bottoms", "Mudside", "Pinch Lane", "the Sinks"],
        (HEARTH, Works) => &["Kiln End", "Tanners' Bank", "Smithy Bank", "Sawyers' Yard"],
        (HEARTH, Harbour) => &["Waterside", "the Staithe", "{} Wharf"],
        (HEARTH, Night) => &["Fiddlers' Row", "Lantern Lane"],
        (HEARTH, Faith) => &["Chapel Yard", "Candle Hill"],
        (HEARTH, Garrison) => &["Watch Hill", "the Butts"],
        (HEARTH, College) => &["Schoolfield", "Slate Close"],
        (HEARTH, Edge) => &["Far Barns", "Outfields", "{} Gate"],
        (CROWN, Heart) => &["the Étoile", "Vieux-Palais", "Place des Voix"],
        (CROWN, Market) => &["les Halles", "Pont-Marchand", "Rue {}"],
        (CROWN, Homes) => &["Faubourg {}", "Saint-{}", "Butte-{}", "Petit-{}"],
        (CROWN, Villas) => &["Haut-{}", "Parc {}", "Bois-Doré"],
        (CROWN, Slum) => &["la Goutte", "Bas-{}", "Cour-des-Aveugles"],
        (CROWN, Works) => &["les Forges", "Quai-aux-Charbons", "Gobelin-Neuf"],
        (CROWN, Harbour) => &["Quai {}", "Port-Vieux"],
        (CROWN, Night) => &["Pigeonnier-Rouge", "la Butte", "Passage de Minuit"],
        (CROWN, Faith) => &["Île-aux-Cloches", "Saint-Sépulcre"],
        (CROWN, Garrison) => &["Champ-de-Mars", "Porte {}"],
        (CROWN, College) => &["Quartier Latin", "Mont-{}"],
        (CROWN, Edge) => &["Barrière {}", "les Potagers"],
        (METRO, Heart) => &["Downtown", "Civic Center", "the Loop"],
        (METRO, Market) => &["the Mile", "{} Square", "Garment Row"],
        (METRO, Homes) => &["{} Heights", "{} Park", "West {}", "{} Terrace", "South {}"],
        (METRO, Villas) => &["{} Hills", "Uptown", "Lakeview"],
        (METRO, Slum) => &["the Flats", "Section Nine", "the Narrows", "Southside"],
        (METRO, Works) => &["the Yards", "Boiler District", "{} Industrial"],
        (METRO, Harbour) => &["Pier {}", "the Docks", "Riverside"],
        (METRO, Night) => &["the Strip", "Neon Mile", "Lower {}"],
        (METRO, Faith) => &["Chapel Hill", "Mission"],
        (METRO, Garrison) => &["the Precinct", "Armory Row"],
        (METRO, College) => &["University Village", "the Quad"],
        (METRO, Edge) => &["{} Fields", "Exit 9"],
        (KURO, Heart) => &["Chuo", "Ward Zero", "Marunouchi-Sho"],
        (KURO, Market) => &["Denkigai", "{}-dori", "Ward Three"],
        (KURO, Homes) => &["{}-cho", "Ward Seven", "Higashi-{}", "Ward Eleven", "Nishi-{}"],
        (KURO, Villas) => &["{}-yama", "Skyline Ward"],
        (KURO, Slum) => &["Under-{}", "the Sump", "Ward Unlisted", "Kasa-machi"],
        (KURO, Works) => &["Kombinat Row", "{} Plant Ward", "Slag-machi"],
        (KURO, Harbour) => &["{}-hama", "Container Ward"],
        (KURO, Night) => &["{}-gai", "Lantern Ward", "Golden Gutter"],
        (KURO, Faith) => &["{}-dera", "Incense Ward"],
        (KURO, Garrison) => &["Security Ward", "Koban Row"],
        (KURO, College) => &["Gakuen Ward", "{} Research Park"],
        (KURO, Edge) => &["Ward Ninety", "{}-no-hate"],
        (GRAU, Heart) => &["Altmarkt", "Burgplatz", "the Kernstadt"],
        (GRAU, Market) => &["Kornmarkt", "{}gasse", "Fleischbank"],
        (GRAU, Homes) => &["{}viertel", "Ober{}", "Unter{}", "{}graben", "Klein-{}"],
        (GRAU, Villas) => &["{}höhe", "Herrenberg"],
        (GRAU, Slum) => &["Rattenloch", "Totengraben", "Bettelwinkel"],
        (GRAU, Works) => &["Schmiedeviertel", "Gerbergraben", "Kohlenhof"],
        (GRAU, Harbour) => &["{}ufer", "Fischerkai"],
        (GRAU, Night) => &["Nachtgasse", "Zum Galgen", "Fackelgasse"],
        (GRAU, Faith) => &["Domfreiheit", "Kreuzhof", "Glockenberg"],
        (GRAU, Garrison) => &["Zwinger", "Wachtviertel"],
        (GRAU, College) => &["Schriftgasse", "Domschule"],
        (GRAU, Edge) => &["Vor dem Tor", "{}au"],
        (YUKI, Heart) => &["Honmachi", "Castle Foot", "Ichinomachi"],
        (YUKI, Market) => &["Uomachi", "{}-ya Street", "Rice Bridge"],
        (YUKI, Homes) => &["{}-machi", "Kami-{}", "Shimo-{}", "{}-mura", "{} Lane"],
        (YUKI, Villas) => &["{}-zaka", "Samurai Row"],
        (YUKI, Slum) => &["Behind the Dyers", "Nagaya Row", "Low {}"],
        (YUKI, Works) => &["Kajimachi", "Dyers' Street", "Timber Ponds"],
        (YUKI, Harbour) => &["{}-ura", "Ferry Steps"],
        (YUKI, Night) => &["Lantern Quarter", "Willow Bridge", "{}-hana"],
        (YUKI, Faith) => &["{}-dera", "Thousand Gates", "Temple Row"],
        (YUKI, Garrison) => &["Bow Street", "Drum Tower"],
        (YUKI, College) => &["Brush Street", "Terakoya-cho"],
        (YUKI, Edge) => &["Paddy Side", "{}-no-saki"],
        (DEEP, Heart) => &["the Collar", "Shaft Head", "Whistle Square"],
        (DEEP, Market) => &["Tally Row", "{} Exchange", "Canteen Street"],
        (DEEP, Homes) => &["{} Row", "Number Four Rows", "{} Terrace", "Back {}"],
        (DEEP, Villas) => &["Managers' Hill", "Above the Dust"],
        (DEEP, Slum) => &["Slag Side", "the Spoil", "Gob End"],
        (DEEP, Works) => &["Hammer Bank", "the Smelts", "Boiler Yard", "{} Works"],
        (DEEP, Harbour) => &["Coal Staithes", "Barge Hole"],
        (DEEP, Night) => &["Payday Street", "the Second Shift"],
        (DEEP, Faith) => &["Lamp Chapel", "Names Wall"],
        (DEEP, Garrison) => &["Powder Hill", "Gate Two"],
        (DEEP, College) => &["Assay Hill", "Surveyors' Close"],
        (DEEP, Edge) => &["Tip End", "{} Cutting"],
        (SALT, Heart) => &["Anchor Square", "the Hard", "Captains' Cross"],
        (SALT, Market) => &["Fishwives' Row", "{} Steps", "Chandlers' Lane"],
        (SALT, Homes) => &["{} Cove", "{} Steps", "Upper {}", "{} Lane", "Widow's Walk"],
        (SALT, Villas) => &["Captains' Row", "Spyglass Hill"],
        (SALT, Slum) => &["Bilge End", "the Mud", "Low Tide"],
        (SALT, Works) => &["the Slips", "Ropewalk", "Tar Yard"],
        (SALT, Harbour) => &["{} Quay", "the Long Pier", "Outer Mole"],
        (SALT, Night) => &["Grog Row", "Sirens' Alley"],
        (SALT, Faith) => &["Ribs Hill", "Lost Hands"],
        (SALT, Garrison) => &["Battery Point", "Gun Hill"],
        (SALT, College) => &["Pilots' School", "Chart House Hill"],
        (SALT, Edge) => &["Sheep Head", "{} Sands"],
        (OSSU, Heart) => &["the Ninth Step", "House of Measures", "Gate of the Sun"],
        (OSSU, Market) => &["the Souk", "Street of {}", "Copper Row"],
        (OSSU, Homes) => &["Quarter of {}", "Shade of {}", "Bab {}", "House of {}"],
        (OSSU, Villas) => &["the Gardens", "Terraces of {}"],
        (OSSU, Slum) => &["Potsherd Hill", "the Dry Side", "Reed Town"],
        (OSSU, Works) => &["Kiln Quarter", "Street of Hammers", "Brickfields"],
        (OSSU, Harbour) => &["Barge Steps", "Landing of {}"],
        (OSSU, Night) => &["Lamp Court", "Street of Flutes"],
        (OSSU, Faith) => &["Precinct of {}", "the Processional"],
        (OSSU, Garrison) => &["Bow Gate", "House of Wardens"],
        (OSSU, College) => &["House of Tablets", "Scribes' Row"],
        (OSSU, Edge) => &["Palm Side", "Beyond the Canal"],
        (_, Foreign) => &["Little {}"],
        _ => &["{}"],
    }
}

/// A name for a neighbourhood that nobody else in town has yet.
pub(super) fn christen(c: u8, q: Quarter, of: u8, had: &[String], r: &mut Rng) -> String {
    for k in 0..24 {
        let w = *r.pick(words(c, q));
        let own = match q {
            Quarter::Foreign => ["Hearthvale", "Crown", "Meridian", "Kurogane", "Grauholt", "Yukimori", "Deepworks", "Saltmarch", "Ossuun"][(of as usize).min(8)].to_string(),
            // somebody's name, or part of the name of a place
            _ if k % 3 == 1 => names::family(c, r).trim_start_matches("von ").trim_start_matches("al-").trim_start_matches("of the ").trim_start_matches("ibn ").to_string(),
            _ => names::fore(c, r).to_string(),
        };
        let n = w.replace("{}", &own);
        if !had.contains(&n) {
            return n;
        }
    }
    format!("{} {}", names::fore(c, r), had.len() + 1)
}

/// What the land says about one side of a town.
#[derive(Clone, Copy, Default)]
struct Side {
    /// height above the town as a whole, metres
    high: f32,
    /// how much of it is water, 0..1
    wet: f32,
    /// how near a road comes in, 0..1
    gate: f32,
}

/// Divide a town. `ways` are the directions its roads arrive from.
pub fn lay_out(t: &Town, ways: &[(f32, f32)], capital_of: u8, plan: Option<Calling>, mixing: f32, r: &mut Rng) -> Vec<Ward> {
    use Quarter::*;
    let (cx, cz) = (t.x0 + t.n / 2, t.z0 + t.n / 2);
    let c = t.culture;
    let rad = t.radius;
    // a rich town has poor streets in it all the same, and a poor one has somebody who is doing well
    let wealth = t.wealth * 0.58 + 0.55;
    let ward = |name: String, quarter: String, kind: Quarter, x: i32, z: i32, tier: f32, look: u8, culture: u8| Ward { name, quarter, kind, x, z, tier: tier.clamp(0.0, 4.0), look, culture, gene: 0 };
    let looks = super::face::families(c).len().max(1);
    let first = r.below(looks);
    if matches!(t.kind, Kind::Hamlet | Kind::Outpost | Kind::Ruin | Kind::Works | Kind::Nest) || c > 8 {
        return vec![];
    }
    // ---- what the ground is like, all the way round, near and far
    let whole = {
        let v: Vec<f32> = (0..t.h2.len()).step_by(97).map(|i| t.h2.at(i) as f32 * 0.5).collect();
        v.iter().sum::<f32>() / v.len().max(1) as f32
    };
    let side = |a: f32, far: f32| -> Side {
        let mut s = Side::default();
        let mut n = 0.0;
        for da in -2..=2 {
            for q in [0.75f32, 1.0, 1.25] {
                let (b, d) = (a + da as f32 * 0.11, far * q * rad);
                let (x, z) = (cx + (b.cos() * d) as i32, cz + (b.sin() * d) as i32);
                if let Some(i) = t.ix(x, z) {
                    s.high += t.h2.at(i) as f32 * 0.5 - whole;
                    s.wet += t.wet.at(i) as u8 as f32;
                    n += 1.0;
                }
            }
        }
        if n > 0.0 {
            s.high /= n;
            s.wet /= n;
        }
        s.gate = ways.iter().map(|w| (w.0 * a.cos() + w.1 * a.sin()).max(0.0).powi(6)).fold(0.0, f32::max);
        s
    };
    let village = t.kind == Kind::Village;
    // ---- places for a neighbourhood: one or two rings of them
    let turn = r.f32() * std::f32::consts::TAU;
    let mut spots: Vec<(f32, f32, Side)> = vec![];
    let (inner, outer) = match t.kind { Kind::Capital => (6, 11), Kind::Town => (3, 6), _ => (0, 3) };
    // (as towns are now there is room for a third ring of them, and what the place lives by decides what is in it: `scheme`)
    let rings: &[(i32, f32)] = match (plan.is_some(), t.kind) { (true, Kind::Capital) if rad > 400.0 => &[(7, 0.27), (12, 0.54), (17, 0.82)], (true, Kind::Capital) => &[(6, 0.32), (12, 0.72)], (true, Kind::Town) => &[(5, 0.36), (10, 0.76)], (true, _) => &[(5, 0.62)], _ => &[(inner, 0.36), (outer, if village { 0.55 } else { 0.74 })] };
    for &(n, far) in rings {
        for k in 0..n {
            let a = turn * if far < 0.5 { 1.0 } else { 0.6 } + (k as f32 + r.range(-0.16, 0.16)) / n as f32 * std::f32::consts::TAU;
            let far = far * r.range(0.93, 1.08);
            let s = side(a, far);
            // (nobody lives in the lake)
            if s.wet < 0.62 {
                spots.push((a, far, s));
            }
        }
    }
    // ---- which quarters there are, most particular first
    let mut want: Vec<Quarter> = match t.kind {
        Kind::Capital => match c {
            KURO => vec![Harbour, Works, Slum, Villas, Night, Night, Market, Faith, College, Foreign, Garrison, Slum],
            DEEP => vec![Harbour, Works, Works, Slum, Villas, Night, Market, Garrison, Foreign, College, Faith],
            SALT => vec![Harbour, Harbour, Works, Slum, Villas, Night, Market, Faith, Foreign, Garrison, College],
            HEARTH => vec![Harbour, Edge, Works, Slum, Villas, Market, Faith, Night, Edge, Garrison, College, Foreign],
            OSSU => vec![Harbour, Faith, Works, Slum, Villas, Market, Market, Garrison, Night, College, Foreign],
            YUKI => vec![Harbour, Faith, Villas, Works, Slum, Night, Market, Garrison, College, Edge, Foreign],
            GRAU => vec![Harbour, Faith, Works, Slum, Villas, Garrison, Market, Night, College, Foreign],
            _ => vec![Harbour, Works, Slum, Villas, Night, Market, College, Faith, Garrison, Foreign, Market],
        },
        Kind::Town => match r.below(3) {
            0 => vec![Harbour, Works, Slum, Villas, Market, Night],
            1 => vec![Harbour, Works, Villas, Market, Faith, Edge],
            _ => vec![Harbour, Works, Slum, Market, College, Garrison],
        },
        _ => vec![if r.chance(0.5) { Works } else { Edge }],
    };
    if let Some(c) = plan {
        match t.kind {
            Kind::Capital if rad > 400.0 => want.extend([Market, Works, Slum, Edge, Villas, Harbour, Night, Edge, Faith, Works, Garrison, Edge, College, Market, Foreign, Slum, Villas, Edge]),
            Kind::Capital => want.extend([Edge, Works, Villas]),
            Kind::Town => { want = c.quarters().to_vec(); want.extend([Villas, Slum, Edge, Faith, Edge].into_iter().filter(|q| !c.quarters().contains(q))); }
            _ => { want = c.quarters().iter().copied().take(2).collect(); want.push(Edge); }
        }
    }
    // (how many of them let anybody in: `Genesis::mixing`)
    if plan.is_some() && (mixing - 1.0).abs() > 0.01 {
        if mixing < 0.3 { want.retain(|q| *q != Foreign); }
        let more = match t.kind { Kind::Capital => ((mixing - 1.0) * 2.0).round() as usize, Kind::Town => (mixing > 1.4) as usize + (mixing > 2.3) as usize, _ => (mixing > 2.5) as usize };
        for k in 0..more { let at = (3 + k * 3).min(want.len()); want.insert(at, Foreign); }
    }
    if !spots.iter().any(|s| s.2.wet > 0.12) {
        want.retain(|q| *q != Harbour);
    }
    // where the smoke goes: downhill, and by the water if there is a choice
    let mut had: Vec<String> = vec![];
    let mut out = vec![];
    let heart = christen(c, Heart, c, &had, r);
    had.push(heart.clone());
    out.push(ward(heart.clone(), heart, Heart, cx, cz, wealth + Heart.purse(), (first + 1) as u8, c));
    let mut placed: Vec<(Quarter, f32, f32)> = vec![];
    let mut quarters: Vec<(Quarter, f32, f32, Side)> = vec![];
    for q in want {
        let near = |k: Quarter, a: f32| placed.iter().filter(|p| p.0 == k).map(|p| ((p.1 - a).cos() + 1.0) * 0.5).fold(0.0, f32::max);
        let score = |(a, far, s): &(f32, f32, Side)| -> f32 {
            let ring = *far < 0.5;
            let r = |want: bool| if ring == want { 0.7 } else { 0.0 };
            match q {
                Harbour => s.wet * 6.0,
                Works => -s.high * 0.10 + s.wet * 0.8 + s.gate * 0.5 + r(false) - near(Villas, *a) * 1.5,
                Slum => -s.high * 0.08 + near(Works, *a) * 1.4 - near(Villas, *a) * 1.6 + r(false),
                Villas => s.high * 0.14 + s.wet * 0.5 - near(Works, *a) * 1.8 - near(Slum, *a) + r(false),
                Night => near(Market, *a) * 0.5 + near(Harbour, *a) * 0.5 + r(true),
                Market => s.gate * 0.8 + r(true),
                Faith => s.high * 0.09 + r(true) * 0.6,
                College => near(Villas, *a) * 0.6 + r(true) * 0.7,
                Garrison => s.gate * 1.5 + s.high * 0.05 + r(false),
                Foreign => near(Harbour, *a) * 0.8 + s.gate * 0.5 - near(Foreign, *a),
                Edge => r(false) + s.gate * 0.2 - s.wet,
                _ => 0.0,
            }
        };
        let Some(k) = (0..spots.len()).max_by(|i, j| score(&spots[*i]).total_cmp(&score(&spots[*j]))) else { break };
        let (a, far, s) = spots.remove(k);
        placed.push((q, a, far));
        quarters.push((q, a, far, s));
    }
    quarters.extend(spots.into_iter().map(|(a, far, s)| (Homes, a, far, s)));
    // ---- neighbourhoods: a quarter is one, two or three of them
    let mut look = first + 1;
    for (q, a, far, s) in quarters {
        let of = if q == Foreign { let v: Vec<u8> = (0..9).filter(|k| *k != c && *k != capital_of).collect(); *r.pick(&v) } else { c };
        let quarter = christen(c, q, of, &had, r);
        had.push(quarter.clone());
        let n = match (t.kind, q) { (Kind::Capital, Homes | Works | Slum | Harbour) if far > 0.5 => 2, (Kind::Capital, Homes) => 1 + r.chance(0.4) as i32, _ => 1 };
        let base = wealth + q.purse() + (s.high * 0.03).clamp(-0.5, 0.5);
        for k in 0..n {
            let off = if n == 1 { 0.0 } else { (k as f32 - (n - 1) as f32 * 0.5) * 0.26 / far };
            let d = far * rad * (1.0 + (k % 2) as f32 * 0.06);
            let (x, z) = (cx + ((a + off).cos() * d) as i32, cz + ((a + off).sin() * d) as i32);
            let name = if k == 0 { quarter.clone() } else { let v = christen(c, q, of, &had, r); had.push(v.clone()); v };
            look = look % looks + 1;
            let fams = super::face::families(of).len().max(1);
            let own = if of == c { look as u8 } else { (r.below(fams) + 1) as u8 };
            out.push(ward(name, quarter.clone(), q, x, z, base + r.range(-0.35, 0.35), own, of));
        }
    }
    out
}

/// Side of a cell of the map of wards, metres.
pub(super) const FINE: i32 = 4;
/// How many steps of the chart there are across a town's map.
pub(super) fn across(t: &Town) -> i32 {
    (t.n + FINE - 1) / FINE
}

/// Which ward each few metres of a town belong to: the nearest, along a wandering border.
pub fn chart(t: &Town) -> Field<u8> {
    let m = (t.n + FINE - 1) / FINE;
    if t.wards.is_empty() {
        return Field::all(0, 0);
    }
    let mut v = Vec::with_capacity((m * m) as usize);
    for b in 0..m {
        for a in 0..m {
            let (x, z) = ((t.x0 + a * FINE + FINE / 2) as f32, (t.z0 + b * FINE + FINE / 2) as f32);
            let wx = x + fbm2(t.seed as u32 ^ 0x3A, x * 0.017, z * 0.017, 2) * 22.0;
            let wz = z + fbm2(t.seed as u32 ^ 0x3B, x * 0.017, z * 0.017, 2) * 22.0;
            let k = (0..t.wards.len()).min_by(|i, j| {
                // the heart is smaller than its share of the land, and what lives at night spreads into the next street
                let d = |k: usize| (t.wards[k].x as f32 - wx).hypot(t.wards[k].z as f32 - wz) * match t.wards[k].kind { Quarter::Heart => 1.12, Quarter::Night => 0.78, _ => 1.0 };
                d(*i).total_cmp(&d(*j))
            });
            v.push(k.unwrap_or(0) as u8);
        }
    }
    v.into_iter().collect()
}

impl Town {
    /// The number of the neighbourhood a spot is in.
    pub fn ward_ix(&self, x: i32, z: i32) -> Option<usize> {
        let (a, b) = ((x - self.x0).div_euclid(FINE), (z - self.z0).div_euclid(FINE));
        let m = (self.n + FINE - 1) / FINE;
        let i = (b * m + a) as usize;
        (a >= 0 && b >= 0 && a < m && b < m && i < self.chart.len()).then(|| self.chart.at(i) as usize)
    }
    pub fn ward_at(&self, x: i32, z: i32) -> Option<&Ward> {
        self.ward_ix(x, z).and_then(|k| self.wards.get(k))
    }
    /// The street a spot is on, or beside, no further off than `far` metres from its edge: its number among `ways`.
    pub fn way_at(&self, x: f32, z: f32, far: f32) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for s in self.streets.iter().filter(|s| s.name > 0) {
            let (d, l) = ((s.b[0] - s.a[0], s.b[1] - s.a[1]), (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]).max(0.01));
            let t = (((x - s.a[0]) * d.0 + (z - s.a[1]) * d.1) / (l * l)).clamp(0.0, 1.0);
            let off = (x - s.a[0] - d.0 * t).hypot(z - s.a[1] - d.1 * t) - s.half - s.walk;
            if off < far && best.is_none_or(|b| off < b.0) {
                best = Some((off, s.name as usize - 1));
            }
        }
        best.map(|b| b.1)
    }
    pub fn street_name(&self, x: f32, z: f32, far: f32) -> Option<&str> {
        self.way_at(x, z, far).and_then(|k| self.ways.get(k)).map(|s| s.as_str())
    }
    /// The houses that carry the plates: for each street the first and the last that stand on it, and one between if it is
    /// long. `(lot, number among ways)`
    pub fn corners(&self) -> Vec<(u16, usize)> {
        let mut along: Vec<Vec<(f32, u16)>> = vec![vec![]; self.ways.len()];
        let axis: Vec<Option<([f32; 2], [f32; 2])>> = (0..self.ways.len()).map(|k| {
            let v: Vec<_> = self.streets.iter().filter(|s| s.name as usize == k + 1).collect();
            // from its first stretch's beginning to whatever end of it is furthest from there
            let a = v.first()?.a;
            let b = v.iter().flat_map(|s| [s.a, s.b]).max_by(|p, q| (p[0] - a[0]).hypot(p[1] - a[1]).total_cmp(&(q[0] - a[0]).hypot(q[1] - a[1])))?;
            Some((a, b))
        }).collect();
        for (i, l) in self.lots.iter().enumerate().filter(|l| l.1.plot == 0 && !matches!(l.1.arch().cat, Cat::Farm | Cat::Husk | Cat::Mega)) {
            let (x, z) = (l.entry[0] as f32 + 0.5, l.entry[2] as f32 + 0.5);
            let Some(k) = self.way_at(x, z, 5.0) else { continue };
            if let Some((a, b)) = axis[k] {
                along[k].push((((x - a[0]) * (b[0] - a[0]) + (z - a[1]) * (b[1] - a[1])) / (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01), i as u16));
            }
        }
        let mut v = vec![];
        for (k, mut l) in along.into_iter().enumerate() {
            l.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let (Some(f), Some(t)) = (l.first().copied(), l.last().copied()) else { continue };
            v.push((f.1, k));
            if t.0 - f.0 > 90.0 {
                let m = (f.0 + t.0) * 0.5;
                v.extend(l.iter().min_by(|a, b| (a.0 - m).abs().total_cmp(&(b.0 - m).abs())).map(|q| (q.1, k)));
            }
            if t.1 != f.1 {
                v.push((t.1, k));
            }
        }
        v.dedup();
        v
    }
    /// How well off the people of a spot are: of the neighbourhood, or of the town if it has none.
    pub fn tier_of(&self, x: i32, z: i32) -> f32 {
        self.ward_at(x, z).map_or(self.wealth, |w| w.tier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::history::History;
    use crate::civ::land::Land;
    use crate::world::block;
    use crate::world::map::Map;
    use std::sync::Arc;

    /// Every quarter and every street of a capital has a name, one can say which one is standing in, and the plates hang on
    /// walls and not in the air.
    #[test]
    fn everything_has_a_name() {
        let map = Arc::new(Map::generate(5));
        let h = History::write(&map);
        let land = Land::settle(map, h, &|_, _| {});
        let (mut hung, mut bare) = (0, 0);
        for t in land.towns.iter().filter(|t| t.kind == Kind::Capital && t.culture < 9) {
            let mut names: Vec<&str> = t.wards.iter().map(|w| w.name.as_str()).collect();
            let n = names.len();
            names.sort();
            names.dedup();
            assert!(n >= 12 && names.len() == n && names.iter().all(|s| !s.is_empty()), "{names:?}");
            assert!(t.ways.len() >= 8, "{} streets have a name", t.ways.len());
            // whoever steps out of a door knows what street they are in, nearly always
            let v: Vec<bool> = t.lots.iter().filter(|l| l.plot == 0).map(|l| t.street_name(l.entry[0] as f32, l.entry[2] as f32, 24.0).is_some()).collect();
            let known = v.iter().filter(|k| **k).count();
            assert!(known * 100 > v.len() * 75, "{known} of {}", v.len());
            let c = t.corners();
            // (nobody hangs one where nobody lives)
            assert!(c.len() * 2 > t.ways.len(), "{} plates for {} streets", c.len(), t.ways.len());
            for (l, _) in c.into_iter().take(14) {
                let q = land.raise(t.place, l);
                match q.plate() {
                    Some((x, y, z)) => {
                        hung += 1;
                        let c = &q.plan.c;
                        assert!(!block::passable(c.get(x, y, z + 1)) && !block::passable(c.get(x + 1, y, z + 1)), "in the air");
                        assert!([x, x + 1].iter().all(|a| matches!(c.get(*a, y, z), crate::civ::canvas::KEEP | block::AIR)), "behind something");
                    }
                    None => bare += 1,
                }
            }
        }
        eprintln!("{hung} plates hang, {bare} have no wall for it");
        // (there are houses on some corners that are all window, or all yard)
        assert!(hung * 2 > bare * 5 && hung > 60, "{hung} hang, {bare} do not");
    }
}
