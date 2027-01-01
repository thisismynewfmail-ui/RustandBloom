//! Everyone at once: errands, meetings, gossip, love, money, birth and burial.
//!
//! Nobody is ever switched off. Someone out of sight lives by appointments: they decide,
//! set out, arrive and finish at known times, so eleven thousand lives cost a few
//! milliseconds a second. Anyone near the player keeps the same errand and walks it.

use super::build::Work;
use super::folk::{self, Firm, Lots};
use super::item::*;
use super::market::{labour, Market};
use super::item::Med as Dose;
use super::mind::*;
use super::person::{Id, *};
use super::trade;
use crate::civ::arch::{self, Cat, *};
use crate::civ::history::Kind as Size;
use crate::civ::land::Land;
use crate::civ::town::{Spot, SpotKind};
use crate::genome::{Genome, HUMAN};
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY, HOUR};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

/// Something worth telling.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct News {
    pub t: f64,
    pub town: u16,
    pub act: Deed,
    pub by: Id,
    pub to: Id,
    pub text: String,
}

/// A place someone has walked to and come back from, or rung up about.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Find {
    pub cell: (i32, i32),
    pub what: String,
    pub worth: f32,
    pub by: Id,
    pub t: f64,
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub sort: super::trek::Sort,
    /// the very spot
    #[serde(default)]
    pub at: [i32; 3],
    /// what could be carried home from it, and how much is left
    #[serde(default)]
    pub item: u16,
    #[serde(default)]
    pub left: f32,
    /// a settlement, counted from 1
    #[serde(default)]
    pub place: u16,
    /// how often somebody has been back for more
    #[serde(default)]
    pub trips: u16,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TownState {
    pub market: Market,
    pub folk: Vec<Id>,
    /// lots that serve each goal
    #[serde(skip)]
    pub uses: Vec<Vec<u16>>,
    pub alarm: f32,
    pub treasury: f32,
    pub finds: Vec<Find>,
    pub news: Vec<News>,
    /// births, deaths, weddings since the story began
    pub born: u32,
    pub died: u32,
    pub wed: u32,
    /// what is being built here
    pub sites: Vec<super::build::Site>,
    /// flowers its gardeners have in hand
    #[serde(default)]
    pub strains: Vec<u32>,
    /// what the watch has been told, and has written down
    #[serde(default)]
    pub book: Vec<super::law::Charge>,
    /// what there is to build with
    #[serde(default)]
    pub yard: super::yard::Yard,
    /// how often of late somebody looked for somewhere to do each thing and found nowhere
    #[serde(default)]
    pub lack: Vec<f32>,
    /// decisions whose worth is not known yet
    #[serde(default)]
    pub trials: Vec<super::council::Trial>,
    /// 0 another day like the last .. 1 everybody wants to be in on it: what a cartload of good stone does
    #[serde(default)]
    pub zeal: f32,
    /// blocks' worth of what has been given to the place since the story began
    #[serde(default)]
    pub gifts: f32,
    /// when its map was last drawn larger
    #[serde(default)]
    pub grown: f64,
    /// a road it is bringing somewhere
    #[serde(default)]
    pub road: Option<super::settle::Roadworks>,
    /// the places its people know of; empty until somebody asks
    #[serde(default)]
    pub met: Vec<u16>,
    /// in a city that nobody had found: who was the first to come in from outside, and when
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<(Id, f64)>,
    /// what whoever has the say has decided about those who were made, if anything (`petition`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruling: Option<super::petition::Ruling>,
}

pub struct Society {
    pub seed: u64,
    pub clock: Clock,
    pub land: Arc<Land>,
    pub people: Vec<Person>,
    pub lots: Lots,
    pub towns: Vec<TownState>,
    /// one network to a people, and one for the taken
    pub nets: Vec<Net>,
    pub errands: Vec<Option<Errand>>,
    thoughts: Vec<Option<Box<(Thought, f32)>>>,
    queue: BinaryHeap<Reverse<(u64, Id)>>,
    /// who has business where
    pub(super) here: FxHashMap<(u16, u16), Vec<Id>>,
    pub(super) taken: FxHashSet<(u16, u16, u16)>,
    /// people the player can see, stepped elsewhere
    pub live: FxHashSet<Id>,
    /// where explorers' feet have been worth following; fades
    pub trail: Vec<f32>,
    pub known: FxHashSet<(i32, i32)>,
    pub rng: Rng,
    /// the dice of those who were made (`other_dice`)
    pub(super) oil: Rng,
    /// game minutes to a real second
    pub pace: f32,
    pub aging: bool,
    /// nobody grows older than this; nought for no limit
    pub oldest: f32,
    today: i64,
    /// the last hour the carters have been through
    pub(super) carted: i64,
    /// what has been said lately, so that it is not said again at once
    pub said: std::collections::VecDeque<u64>,
    /// since last asked: things a player might be told
    pub notable: Vec<News>,
    pub rain: f32,
    pub cold: f32,
    /// sand or ash in the air, 0..1: nobody stays out in that either
    pub choke: f32,
    /// animals lost from each farm, until they are bred back
    pub culled: FxHashMap<(u16, u16), u8>,
    /// how many of each kind there are in the valleys where somebody has interfered
    pub wild: super::beast::Wild,
    /// blocks laid since the stage last looked: where, and what
    pub laid: Vec<([i32; 3], crate::world::block::State)>,
    /// and buildings finished, with what is to be stood about them
    pub opened: Vec<(super::build::Place, Vec<crate::world::props::Prop>, super::build::Work)>,
    /// each people's eye for a building
    pub eyes: Vec<crate::nn::Mlp>,
    /// their sense of what a place wants, and of where to put it
    pub councils: Vec<crate::nn::Mlp>,
    pub surveyors: Vec<crate::nn::Mlp>,
    /// what has been decided on and is waiting for the ground to be looked at; and whether there is anybody
    /// to look at it, or the ground may simply be taken
    pub chosen: std::collections::VecDeque<super::council::Choice>,
    pub staged: bool,
    /// places that have still to put their heads together since midnight
    moot: std::collections::VecDeque<u16>,
    /// hours are being got through, rather than lived: nobody is waiting, and everything is done on the spot
    pub(super) brisk: bool,
    /// somebody has gone to look at the ground, and will say
    pub(super) out_looking: Option<std::thread::JoinHandle<(usize, Option<super::council::Choice>)>>,
    /// ground that the player has dug or built on, in squares of four metres
    pub mine: FxHashSet<(i32, i32)>,
    /// where one can take a cart from each place, once it has been asked
    pub near: FxHashMap<u16, Vec<u16>>,
    /// who has gone out for a load of what
    pub fetching: FxHashMap<Id, super::yard::Stuff>,
    /// who had to leave a building that is to make way for another, and whether they lived there
    pub away: FxHashMap<super::build::Place, Vec<Id>>,
    /// lots that somebody has seen to, or let go, and how worn they are to be
    pub mending: std::collections::VecDeque<(super::build::Place, u8, super::build::Idea)>,
    /// people a long way from home, and those who have not come back
    pub treks: Vec<super::trek::Trek>,
    /// what somebody has seen out there and has not told the town yet
    pub unsaid: Vec<(Id, Find)>,
    /// blocks that have gone out of the ground this step, for whoever has that ground loaded
    pub hewn: Vec<super::digging::Gone>,
    pub lost: Vec<super::trek::Trek>,
    pub next_trek: u32,
    pub next_find: u32,
    /// fires out in the country, lit and cold
    pub camps: Vec<super::trek::Camp>,
    /// what explorers have told one another over them: where, and how much it sounded worth
    pub whispers: Vec<((i32, i32), f32)>,
    /// how many feet have gone from one cell of the map to the next
    pub tracks: FxHashMap<(u32, u32), f32>,
    /// notebooks brought home: whose, where to, when
    pub journals: Vec<(Id, u16, f64, Vec<String>)>,
    /// how places stand with one another, once anything has passed between them
    pub pacts: FxHashMap<(u16, u16), f32>,
    /// somewhere a party is robbing a town while somebody looks on (`trek`)
    pub storming: bool,
    /// a nose for country
    pub nose: crate::nn::Mlp,
    /// when each of them last came home
    pub back_since: FxHashMap<Id, f64>,
    /// what the player has been told of, out there
    pub told: Vec<Find>,
    /// what the player knows of the country, and has written on their map
    pub bearings: super::bearings::Bearings,
    /// what whole towns are talking about, since the stage last listened
    pub cries: Vec<(u16, String)>,
    /// people on their way to begin somewhere
    pub parties: Vec<super::settle::Party>,
    /// stretches of road laid since the stage last looked, and places that were not there before
    pub paved: Vec<(usize, usize)>,
    pub founded: Vec<u16>,
    /// places the player has built and put to use
    pub premises: Vec<super::rooms::Premises>,
    pub next_room: u32,
    /// places somebody set out for and could not get to, and until when they will not try
    pub dead_ends: FxHashMap<(Id, super::build::Place), f64>,
    /// buildings finished in the last fortnight, and when
    pub fresh: Vec<(super::build::Place, f64)>,
    /// lines for the player from their own shops
    pub ledger: Vec<String>,
    /// every flower anybody has raised or found
    pub strains: Vec<super::plant::Strain>,
    /// everything anyone is asking for, in every town
    pub notices: Vec<super::board::Notice>,
    pub next_notice: u32,
    /// what of it is over, since somebody last listened; and when it was last looked at what is waited on (`adverts`)
    pub settled: Vec<super::adverts::Settled>,
    /// letters that have come: when, from whom, to whom, and all that stood in them (`llm::agent`)
    pub post_in: Vec<(f64, Id, Id, String)>,
    pub(super) browsed: i64,
    /// what the player has put down, by kind
    pub kills: FxHashMap<u8, u32>,
    /// what the lord of the place wants of the player, and since when
    pub owed: f32,
    pub owed_t: f64,
    /// bells rung since the stage last looked: in which town, and by whom
    pub tolled: Vec<(u16, Id)>,
    /// switches thrown for everybody: whoever is new is born under them
    pub decree: Fate,
    /// everything with wheels, and the boats
    pub fleet: super::drive::Fleet,
    /// when somebody last looked where all of it is
    rolled: f64,
    /// where whoever has to be carried is, for whoever asks from the other end (`berth`)
    pub(super) heads: super::berth::Roll,
    /// weapons that are on some cart or other, between those who made them and those who will sell them
    pub pack: Vec<Stack>,
    /// where the weapons are that people tell stories about
    pub tales: Vec<super::armoury::Tale>,
    /// who has died with something on them that somebody will have to see to, and by whose hand
    pub unsettled: Vec<(Id, Id)>,
    /// what has been written by somebody to somebody, wherever it is by now
    pub leaves: Vec<super::post::Leaf>,
    pub next_leaf: u32,
    /// people to whom something has just happened that one writes about
    pub minded: std::collections::VecDeque<Id>,
    /// what people have done that nobody knows of: who, to whom, when, what
    pub guilt: Vec<super::post::Guilt>,
    /// towns that fell silent of which the player knows something, and those of which they know all there is to know
    pub clues: Vec<u16>,
    pub truths: Vec<u16>,
    /// and those where what was left behind has been put where it lies
    pub dug: Vec<u16>,
    /// until which hour the post has been round
    pub(super) posted: i64,
    /// how much better or worse two places stand with one another for what is between them
    pub bonds: FxHashMap<(u16, u16), f32>,
    /// whoever is asked before something is decided
    pub ear: super::advice::Ear,
    /// doors that somebody forgot to lock behind them (`hours`)
    pub ajar: FxHashSet<(u16, u16)>,
    /// what each people thinks one can go out in (`attire`); empty until somebody asks
    pub mores: Vec<crate::nn::Mlp>,
    /// what the android works and the yards have in hand, and who has made up their mind about a part (`works`)
    pub works: super::works::Works,
    /// what everybody who was made has done since midnight (`duty`)
    pub done: FxHashMap<Id, super::duty::Tally>,
    /// those of them whom the watch has in a cell (`custody`), and those whom it has let go this minute, for whoever can see them
    pub custody: Vec<super::custody::Custody>,
    /// display stands: how each is set, and whom it has (`stand`)
    pub stands: Vec<super::stand::Standing>,
    /// what the cuckoos have grown, and what goes on in it; and the one the player is in, or beside
    pub nests: Vec<super::nest::Nest>,
    pub nest_seen: Option<u16>,
    /// those from the nests take no notice of the player: somebody only wants to look (F6). It is not kept with the rest
    pub lets_you_be: bool,
    /// the same, because the player is in creative mode: said anew at every step, and asked together with that (`nest::unseen`)
    pub creative: bool,
    /// whom a light has just come down on, since the stage last looked
    pub(super) gone_up: Vec<Id>,
    /// whose face is another one now; and who has been undone in a nest because somebody wanted her out
    pub(super) faces_changed: Vec<Id>,
    pub(super) undone: Vec<(u16, Id)>,
    pub(super) let_go: Vec<Id>,
    /// a page for everything that has been made out of somebody, by the number on it, and the last number that was given (`wrought`)
    pub wrought: std::collections::BTreeMap<u32, super::wrought::Wrought>,
    pub next_wrought: u32,
}

/// What each kind of place is good for.
pub fn serves(a: u16) -> &'static [Goal] {
    use Goal::*;
    match arch::kin(a) {
        BAKERY | MARKET_HALL => &[Eat, Shop],
        // (a bowl, and a bottle to go with it)
        STREETFOOD | NOODLES => &[Eat, Shop, Drinkup],
        CAFE | TEAHOUSE => &[Eat, Drink, Chat, Court, Rest, Read],
        TAVERN | INN | MEGA_HULK => &[Eat, Drink, Drinkup, Chat, Court],
        RESTAURANT | HOTEL => &[Eat, Court, Drinkup],
        CLUB | CASINO => &[Drinkup, Fun],
        MUSIC_HALL => &[Fun, Court, Drinkup],
        THEATRE | ARCADE | GYM | ARENA => &[Fun, Court],
        BATHHOUSE => &[Wash, Fun, Chat, Rest],
        BANDSTAND | MONUMENT | OBSERVATORY | ARCH | WHARF | LIGHTHOUSE => &[Stroll, Court, Fun],
        PARK => &[Stroll, Court, Play, Rest, Chat, Read],
        PLAYGROUND => &[Play],
        WELLHOUSE => &[Drink, Chat, Stroll],
        TOILETS => &[Relieve],
        LIBRARY | MUSEUM => &[Read, Fun, Stroll],
        BOOKSHOP => &[Shop, Read],
        SCHOOL | ORPHANAGE | ACADEMY => &[Learn],
        CHAPEL | CATHEDRAL | TEMPLE | SHRINE | MONASTERY | PAGODA | MEGA_TEMPLE | MEGA_ZIGGURAT => &[Worship, Mourn],
        GRAVEYARD => &[Mourn, Stroll],
        HOSPITAL | CLINIC => &[Heal],
        PHARMACY => &[Heal, Shop],
        WATCH_HOUSE | BARRACKS | GATEHOUSE | WATCHTOWER => &[Guard],
        GROCER | GENERAL | BUTCHER | TAILOR | COBBLER | MART | DEPARTMENT | FLORIST | TOYSHOP | JEWELLER | TOOLSHOP | FURNITURE | FISHERY | DAIRY | SOAPWORKS => &[Shop],
        MEGA_DOME | MEGA_SPIRE | MEGA_KEEP | MEGA_HALL | MEGA_PIT => &[Stroll, Fun],
        ORCHARD | FIELD => &[Stroll, Forage],
        ARMS | PAWN | SMITHY => &[Arm],
        // (a lead, and a hole in the wall that it goes into)
        GARAGE | GENERATOR | STATION => &[Charge],
        ELECTRONICS | ANDROID_FACTORY | RECYCLER => &[Shop, Charge],
        _ => &[],
    }
}

fn ticks(t: f64) -> u64 {
    (t.max(0.0) * 64.0) as u64
}

/// What came of two people spending time together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meeting {
    /// how much warmer or cooler the first feels about the second, and the reverse
    pub warm: [f32; 2],
    /// index of the memory the first told the second, if any
    pub told: Option<Memory2>,
    pub quarrel: bool,
    pub engaged: bool,
    pub kiss: bool,
    /// somewhere one of them told the other about, and which of them it was
    pub tip: Option<(Id, super::recall::Tip)>,
}
/// A memory without its note, small enough to pass about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Memory2 {
    pub act: Deed,
    pub by: Id,
    pub to: Id,
    pub place: u16,
    pub when: f64,
    pub sure: f32,
}

impl Society {
    pub fn new(land: Arc<Land>, clock: Clock, people: Vec<Person>, lots: Lots, seed: u64) -> Society {
        let mut s = Society::bare(land, clock, people, lots, seed);
        s.works.stocked = true;
        s.fleet.all_roads(&s.land);
        s.fleet.stock(&s.land, &mut s.people, &s.clock);
        s.index();
        s.keep_all_hours();
        s.common_knowledge();
        // not everybody has just been, and not everybody is just going
        for i in 2..s.people.len() as Id {
            if s.people[i as usize].alive() && s.people[i as usize].role == Role::Explorer {
                s.back_since.insert(i, s.clock.t - crate::rng::hash01(seed, &[0xb007, i as i64]) as f64 * 8.0 * DAY);
            }
        }
        // they have lived here all their lives, and know where the baker is
        s.settle_everybody();
        s.open_markets();
        s.spread_tales();
        s.already_out();
        for i in 2..s.people.len() as Id {
            if s.people[i as usize].alive() && !s.march(i) {
                s.other_dice(i);
                s.first(i);
                s.other_dice(i);
            }
        }
        // the boards have been filling up since before you came
        for t in 0..s.towns.len() as u16 {
            s.pin_up(t);
        }
        s
    }

    /// Everybody has been over the hill behind their own house.
    fn common_knowledge(&mut self) {
        for p in self.land.history.living() {
            let r = match p.kind { Size::Capital => 27, Size::Town => 20, Size::Village => 13, Size::Hamlet => 9, _ => 4 };
            let (cx, cz) = (p.x >> 5, p.z >> 5);
            for z in -r..=r {
                for x in -r..=r {
                    // (and further along the ways that are easy to walk)
                    let k = crate::rng::hash01(self.seed ^ 0x60, &[(cx + x) as i64 >> 2, (cz + z) as i64 >> 2]) * 0.5 + 0.75;
                    if ((x * x + z * z) as f32) < (r as f32 * k).powi(2) {
                        self.known.insert((cx + x, cz + z));
                    }
                }
            }
        }
    }

    fn bare(land: Arc<Land>, clock: Clock, mut people: Vec<Person>, lots: Lots, seed: u64) -> Society {
        // (room for everybody who will be born in the first years. A list that is full makes itself twice as long, and that would be sixty million bytes for the next child)
        people.reserve_exact(3000);
        let n = people.len();
        let towns: Vec<TownState> = land
            .towns
            .iter()
            .enumerate()
            .map(|(i, t)| {
                // something has been put by, of what there is plenty of
                let n = 80.0 + 7.0 * land.history.places[i].people as f32;
                let yard = super::yard::Yard { have: super::yard::gives(&land, i).map(|g| g * n), ..Default::default() };
                TownState { treasury: 120.0 + 260.0 * t.wealth, yard, ..Default::default() }
            })
            .collect();
        Society {
            seed,
            clock,
            people,
            lots,
            towns,
            nets: (0..10).map(|c| Net::new(hash(seed, &[c, 0x4E7]))).collect(),
            errands: vec![None; n],
            thoughts: (0..n).map(|_| None).collect(),
            queue: BinaryHeap::new(),
            here: Default::default(),
            taken: Default::default(),
            live: Default::default(),
            trail: vec![0.0; land.map.cells()],
            known: Default::default(),
            rng: Rng::new(hash(seed, &[0x50C])),
            oil: Rng::new(hash(seed, &[0x50C, 0xD401D])),
            pace: 0.6,
            aging: true,
            oldest: 0.0,
            today: clock.day(),
            carted: (clock.t / HOUR) as i64,
            said: Default::default(),
            notable: vec![],
            rain: 0.0,
            cold: 0.3,
            choke: 0.0,
            culled: Default::default(),
            wild: Default::default(),
            premises: vec![],
            next_room: 0,
            dead_ends: Default::default(),
            fresh: vec![],
            ledger: vec![],
            strains: vec![],
            notices: vec![],
            next_notice: 0,
            settled: vec![],
            post_in: vec![],
            browsed: 0,
            kills: Default::default(),
            laid: vec![],
            opened: vec![],
            eyes: (0..10).map(|c| super::build::eye(hash(seed, &[c, 0xE7E]))).collect(),
            councils: (0..10).map(|c| super::council::council(hash(seed, &[c, 0xC0C]))).collect(),
            surveyors: (0..10).map(|c| super::council::surveyor(hash(seed, &[c, 0x5EE]))).collect(),
            chosen: Default::default(),
            staged: false,
            moot: Default::default(),
            brisk: true,
            out_looking: None,
            mine: Default::default(),
            near: Default::default(),
            fetching: Default::default(),
            away: Default::default(),
            mending: Default::default(),
            treks: vec![],
            unsaid: vec![],
            hewn: vec![],
            lost: vec![],
            next_trek: 0,
            next_find: 0,
            camps: vec![],
            whispers: vec![],
            tracks: Default::default(),
            journals: vec![],
            pacts: Default::default(),
            storming: false,
            nose: super::trek::nose(hash(seed, &[0x9053])),
            back_since: Default::default(),
            told: vec![],
            bearings: Default::default(),
            cries: vec![],
            parties: vec![],
            paved: vec![],
            founded: vec![],
            owed: 0.0,
            owed_t: 0.0,
            tolled: vec![],
            decree: Fate::default(),
            fleet: Default::default(),
            rolled: 0.0,
            heads: Default::default(),
            pack: vec![],
            tales: vec![],
            unsettled: vec![],
            leaves: vec![],
            next_leaf: 0,
            minded: Default::default(),
            guilt: vec![],
            clues: vec![],
            truths: vec![],
            dug: vec![],
            posted: (clock.t / HOUR) as i64,
            bonds: land.history.lore.bonds.iter().fold(FxHashMap::default(), |mut m, b| { let v = m.entry((b.a.min(b.b), b.a.max(b.b))).or_insert(0.0f32); *v = (*v + b.lean).clamp(-0.45, 0.45); m }),
            ear: Default::default(),
            ajar: Default::default(),
            mores: vec![],
            works: Default::default(),
            done: FxHashMap::default(),
            custody: vec![],
            stands: vec![],
            nests: vec![],
            nest_seen: None,
            lets_you_be: false,
            creative: false,
            gone_up: vec![],
            faces_changed: vec![],
            undone: vec![],
            let_go: vec![],
            wrought: Default::default(),
            next_wrought: 0,
            land,
        }
    }

    /// The same, for a world that was put away: people take up the errands they were on.
    pub fn restore(land: Arc<Land>, clock: Clock, people: Vec<Person>, lots: Lots, seed: u64, errands: Vec<(Id, Errand)>) -> Society {
        let dead: Vec<bool> = people.iter().map(|p| !p.alive()).collect();
        let mut s = Society::bare(land, clock, people, lots, seed);
        s.index();
        s.keep_all_hours();
        // (worlds put away before anybody remembered anything)
        s.settle_everybody();
        for (i, e) in errands {
            if dead.get(i as usize) == Some(&false) {
                let doing = s.people[i as usize].doing;
                s.set(i, e);
                s.people[i as usize].doing = doing;
            }
        }
        for i in 2..s.people.len() as Id {
            if s.people[i as usize].alive() && s.errands[i as usize].is_none() {
                s.next(i);
            }
        }
        s
    }

    /// Make room in the books for people added since.
    pub fn grow(&mut self) {
        let n = self.people.len();
        self.errands.resize(n, None);
        self.thoughts.resize_with(n, || None);
    }

    /// Work out who lives where and what each building is for. Also after loading.
    pub fn index(&mut self) {
        for t in &mut self.towns {
            t.folk.clear();
            t.uses = vec![vec![]; NG];
        }
        for p in self.people.iter().skip(2).filter(|p| p.alive()) {
            self.towns[p.town as usize].folk.push(p.id);
        }
        // (a world from before the player could be widowed)
        let mate = self.people[PLAYER as usize].partner;
        if mate != 0 && !self.p(mate).alive() {
            self.people[PLAYER as usize].partner = 0;
        }
        for (ti, t) in self.land.towns.iter().enumerate() {
            let place = &self.land.history.places[ti];
            for (li, l) in t.lots.iter().enumerate() {
                // (half of a lost city is a ruin even where the other half is lived in)
                if !self.land.stands((ti as u16, li as u16)) || place.kept() && !l.roofed() {
                    continue;
                }
                for g in serves(l.order.works_as()) {
                    self.towns[ti].uses[*g as usize].push(li as u16);
                }
                // (nobody knows where those are, and nobody ought to behave as if they did)
                if !place.lost() {
                    self.known.insert((l.stand.x >> 5, l.stand.z >> 5));
                }
            }
        }
        self.errands.resize(self.people.len(), None);
        self.thoughts.resize_with(self.people.len(), || None);
        // errands that survived a save go back into the diary
        self.here.clear();
        self.queue.clear();
        self.taken.clear();
        for (i, e) in self.errands.iter().enumerate() {
            if let Some(e) = e {
                self.queue.push(Reverse((ticks(e.until), i as Id)));
                if let Some(l) = e.lot {
                    self.here.entry(l).or_default().push(i as Id);
                    if e.spot != u16::MAX {
                        self.taken.insert((l.0, l.1, e.spot));
                    }
                }
            }
        }
        self.call_roll();
    }

    /// Somebody. Numbers that belong to no person give nobody, who is long dead.
    pub fn p(&self, id: Id) -> &Person {
        self.people.get(id as usize).unwrap_or(&self.people[0])
    }
    pub fn p_mut(&mut self, id: Id) -> &mut Person {
        let i = if (id as usize) < self.people.len() { id as usize } else { 0 };
        &mut self.people[i]
    }
    pub fn pair(&mut self, a: Id, b: Id) -> (&mut Person, &mut Person) {
        assert_ne!(a, b);
        let (lo, hi) = (a.min(b) as usize, a.max(b) as usize);
        let (x, y) = self.people.split_at_mut(hi);
        if a < b { (&mut x[lo], &mut y[0]) } else { (&mut y[0], &mut x[lo]) }
    }
    pub fn spot(&self, l: (u16, u16), s: u16) -> Option<&Spot> {
        self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.spots.get(s as usize)
    }
    /// What kind of place that is, as far as anybody using it is concerned.
    pub fn arch(&self, l: (u16, u16)) -> u16 {
        arch::kin(self.drawn(l))
    }
    /// What it is called, and drawn as: a structure of one people's own is not the common kind it stands in for.
    pub fn drawn(&self, l: (u16, u16)) -> u16 {
        self.land.towns[l.0 as usize].lots[l.1 as usize].order.works_as()
    }
    pub fn entry(&self, l: (u16, u16)) -> [f32; 3] {
        let e = self.land.towns[l.0 as usize].lots[l.1 as usize].entry;
        [e[0] as f32 + 0.5, e[1] as f32, e[2] as f32 + 0.5]
    }
    /// Those at a place who have actually arrived.
    pub fn present(&self, l: (u16, u16)) -> impl Iterator<Item = Id> + '_ {
        let now = self.clock.t;
        self.here.get(&l).into_iter().flatten().copied().filter(move |i| self.errands[*i as usize].as_ref().is_some_and(|e| e.arrive <= now))
    }
    pub fn owner(&self, l: (u16, u16), spot: u16) -> Id {
        self.lots.get(&l).and_then(|f| f.benches.iter().find(|b| b.0 == spot)).map_or(0, |b| b.1)
    }

    // ------------------------------------------------------------- the diary

    /// The story opens at seven in the morning: most are abed.
    fn first(&mut self, id: Id) {
        let ph = self.people[id as usize].pheno();
        let q = &self.people[id as usize];
        let up = bedtime(q, &ph, q.age(&self.clock));
        let h = self.clock.hour();
        if q.role == Role::Stock {
            let until = self.clock.t + self.rng.range(2.0, 9.0) as f64 * HOUR;
            let t = q.town;
            let spots: Vec<[f32; 3]> = self.land.towns[t as usize].lots.iter().flat_map(|l| l.spots.iter()).filter(|s| matches!(s.what, SpotKind::Bed(_)) || s.room == "pens").map(|s| s.at).collect();
            let to = if spots.is_empty() { self.middle(t) } else { *self.rng.pick(&spots) };
            self.people[id as usize].at = to;
            self.set(id, Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: self.clock.t, arrive: self.clock.t, until, from: to, to, why: "the gate does not open from inside".into(), task: 0, haste: false });
            return;
        }
        if asleep_hours(h, up) && !q.made() {
            let left = (up.1 - 24.0 - h).max(0.05) + self.rng.f32() * 0.4;
            if let Some(mut e) = self.arrange(id, Goal::Sleep, "it is late") {
                e.arrive = self.clock.t;
                e.until = self.clock.t + left as f64 * HOUR;
                e.from = e.to;
                self.people[id as usize].at = e.to;
                self.set(id, e);
                return;
            }
        }
        self.next(id);
    }

    pub(super) fn set(&mut self, id: Id, e: Errand) {
        self.queue.push(Reverse((ticks(e.until), id)));
        if let Some(l) = e.lot {
            self.here.entry(l).or_default().push(id);
            if e.spot != u16::MAX {
                self.taken.insert((l.0, l.1, e.spot));
            }
        }
        self.people[id as usize].doing = doing(e.goal);
        self.errands[id as usize] = Some(e);
    }

    /// Lay an errand aside, done or not.
    pub fn drop_errand(&mut self, id: Id) -> Option<Errand> {
        let e = self.errands[id as usize].take()?;
        if let Some(l) = e.lot {
            if let Some(v) = self.here.get_mut(&l) {
                v.retain(|x| *x != id);
            }
            if e.spot != u16::MAX {
                self.taken.remove(&(l.0, l.1, e.spot));
            }
        }
        Some(e)
    }

    /// Carry the world forward. Returns how many appointments came due.
    pub fn advance(&mut self, to: f64) -> usize {
        let from = self.clock.t;
        let mut n = 0;
        while let Some(Reverse((t, id))) = self.queue.peek().copied() {
            let t = t as f64 / 64.0;
            if t > to {
                break;
            }
            self.queue.pop();
            if t > self.clock.t {
                self.pass(t, false);
            }
            // someone in sight finishes in their own time
            if self.live.contains(&id) || !self.people[id as usize].alive() {
                continue;
            }
            if self.errands[id as usize].as_ref().is_some_and(|e| ticks(e.until) <= ticks(t) + 1) {
                self.other_dice(id);
                self.finish(id);
                if self.people[id as usize].alive() {
                    self.next(id);
                }
                self.other_dice(id);
                // (whoever has one about the house has it to think of as well: `sayso`)
                self.sees_to_theirs(id);
                n += 1;
            }
        }
        self.pass(to, true);
        let gone = ((to - from) / HOUR).max(0.0) as f32;
        // a few places at a time put their heads together, so that midnight does not take all night
        self.brisk = gone > 0.02;
        if !self.ear.asked.is_empty() {
            self.wait_no_longer();
        }
        if self.out_looking.as_ref().is_some_and(|h| self.brisk || h.is_finished()) {
            if let Some(Ok((ti, c))) = self.out_looking.take().map(|h| h.join()) {
                self.looked(ti, c);
            }
        }
        let k = if self.moot.is_empty() || self.out_looking.is_some() { 0 } else { 1 + (self.moot.len() as f32 * gone / 5.0) as usize };
        for _ in 0..k {
            let Some(ti) = self.moot.pop_front() else { break };
            self.deliberate(ti as usize);
            if self.out_looking.is_some() {
                break;
            }
        }
        n
    }

    /// So late is it now. `last`: and there is nothing more to come in this step.
    fn pass(&mut self, t: f64, last: bool) {
        self.clock.t = self.clock.t.max(t);
        while self.clock.day() > self.today {
            self.today += 1;
            self.midnight();
        }
        self.arrivals();
        if self.storming {
            self.dawn();
        }
        self.carters();
        // (in a large world somebody has done with something a hundred times in a step: not every time does everybody look where all the carts are)
        if last || (self.clock.t - self.rolled).abs() > 0.05 {
            self.rolled = self.clock.t;
            self.roll_on();
        }
        self.postman();
        self.readers();
        self.the_two_houses();
        self.the_copyists();
        self.the_mills();
        self.the_nests_go_on(t);
    }

    /// The council of a place is to sit next.
    pub(super) fn recall_moot(&mut self, ti: u16) {
        self.moot.push_front(ti);
    }

    /// Look in on them again at such a time. (Whoever changes how long an errand goes on has to say so here, or nobody ever asks what they do next.)
    pub(crate) fn expect(&mut self, id: Id, at: f64) {
        self.queue.push(Reverse((ticks(at), id)));
    }

    /// Put someone back in the diary after they have been in sight.
    pub fn resume(&mut self, id: Id) {
        if self.live.remove(&id) && self.people[id as usize].alive() {
            if self.people[id as usize].put() {
                // it is where it was left, and nobody has taken it anywhere because they stopped looking
                self.drop_errand(id);
                self.next(id);
                return;
            }
            if self.people[id as usize].fast.is_some() {
                self.drop_errand(id);
                self.next(id);
                return;
            }
            if self.people[id as usize].plight.as_ref().is_some_and(|q| q.sure > 0.35) {
                // walls are walls whether or not anybody is looking
                self.next(id);
                return;
            }
            match &mut self.errands[id as usize] {
                Some(e) => {
                    // the remaining walk is taken from where they stand
                    let at = self.people[id as usize].at;
                    let slow = if self.people[id as usize].made() { self.people[id as usize].gait().clamp(0.12, 1.4) } else { 1.0 };
                    let d = (at[0] - e.to[0]).hypot(at[2] - e.to[2]);
                    let len = e.until - e.arrive;
                    if self.clock.t < e.arrive || d > 6.0 {
                        e.from = at;
                        e.set_out = self.clock.t;
                        e.arrive = self.clock.t + (d * 1.25 / 1.4 / slow * self.pace) as f64;
                        e.until = e.arrive + len.max(5.0);
                    }
                    e.until = e.until.max(self.clock.t + 1.0);
                    self.queue.push(Reverse((ticks(e.until), id)));
                }
                None => self.next(id),
            }
        }
    }

    /// Where someone out of sight is just now.
    pub fn whereabouts(&self, id: Id) -> [f32; 3] {
        let p = &self.people[id as usize];
        if let Some((at, _)) = p.fast.and_then(|b| self.held_at(b)) {
            // (something has hold of them, and they are where that is)
            return at;
        }
        if let Some(w) = p.droid.as_ref().and_then(|d| d.berth.bearer()).filter(|w| *w != id && (*w as usize) < self.people.len() && !self.p(*w).prone()) {
            // (in somebody's hands, or in their bag: wherever they are)
            return self.whereabouts(w);
        }
        if let Some(at) = p.droid.as_ref().and_then(|d| if let crate::droid::Berth::Rig(v, i) = d.berth { self.rides_along(v, i) } else { None }) {
            // (on a cart: wherever that is)
            return at.into();
        }
        if let Some(at) = p.droid.as_ref().and_then(|d| d.berth.wrought()).and_then(|n| self.where_it_was_last(n)) {
            // (made into something: with whoever has that)
            return at;
        }
        if let Some((at, _)) = p.droid.as_ref().and_then(|d| d.berth.line()).and_then(|b| self.where_they_are_there(id, b)) {
            // (in a scrap works: wherever the frame is by now, or the cup)
            return at.into();
        }
        let Some(e) = &self.errands[id as usize] else { return p.at };
        if p.cuckoo.is_some() && !self.live.contains(&id) {
            // (in their own house they go by the stairs, whether anybody looks or not)
            if let Some(at) = self.about_the_nest(id, e) { return at; }
        }
        if self.live.contains(&id) || e.arrive <= e.set_out {
            return p.at;
        }
        if let Some(t) = self.fleet.trips.get(&id).filter(|t| t.set_out == e.set_out) {
            return t.whereabouts(self.clock.t);
        }
        let k = ((self.clock.t - e.set_out) / (e.arrive - e.set_out)).clamp(0.0, 1.0) as f32;
        [e.from[0] + (e.to[0] - e.from[0]) * k, e.from[1] + (e.to[1] - e.from[1]) * k, e.from[2] + (e.to[2] - e.from[2]) * k]
    }

    pub fn moment(&self, id: Id) -> Moment {
        let p = &self.people[id as usize];
        let t = &self.towns[p.town as usize];
        let up = |i: Id| self.people.get(i as usize).is_some_and(|q| q.alive() && q.town == p.town) && self.errands[i as usize].as_ref().is_some_and(|e| !matches!(e.goal, Goal::Sleep | Goal::Work | Goal::Explore | Goal::Trade));
        let dear = p.ties.iter().filter(|t| t.love > 0.35 || t.kin == Kin::Spouse).any(|t| up(t.who));
        let friend = p.ties.iter().filter(|t| t.like > 0.35 && t.kin != Kin::Spouse).take(6).any(|t| up(t.who));
        // a bench of one's own to be carried into an empty house: nobody else will do it
        let own = t.sites.iter().any(|s| s.work == Work::Fit && s.foreman == id);
        let sites = t.sites.iter().any(|s| s.work != Work::Fit);
        Moment {
            hour: self.clock.hour(),
            weekday: self.clock.weekday(),
            rain: self.rain.max(self.choke * 0.9),
            cold: self.cold,
            dark: self.clock.is_night(),
            sweetheart: dear,
            friend,
            alarm: t.alarm,
            sites: sites || own,
            call: if own { 1.0 } else { self.call(p.town) },
            feast: self.feast(p.town).is_some() as u8 as f32,
            eve: if (15.0..24.0).contains(&self.clock.hour()) || self.clock.hour() < 5.0 { self.eve(id) } else { 0.0 },
            market: self.market_day(p.town) == self.clock.weekday(),
            part: self.part_pull(id),
            prey: self.easy_arm(id).is_some() as u8 as f32,
            handy: if own { 1.0 } else if !sites || p.role == Role::Builder { 0.0 } else { self.handy(id) },
        }
    }

    /// How badly a place wants hands for what it is building, 0..1. Whoever comes makes it a little less.
    pub fn call(&self, town: u16) -> f32 {
        let t = &self.towns[town as usize];
        let (mut want, mut have) = (0.0f32, 0.0f32);
        for s in t.sites.iter().filter(|s| s.work != Work::Fit) {
            want += 5.0 + 4.0 * t.zeal;
            have += self.here.get(&(town, s.lot)).map_or(0, |v| v.len()) as f32;
        }
        if want == 0.0 { 0.0 } else { ((want - have) / want).clamp(0.0, 1.0) * (0.6 + 0.4 * t.zeal) }
    }

    /// Decide what to do now and set about it.
    pub fn next(&mut self, id: Id) {
        let i = id as usize;
        self.tell_town(id);
        if self.stays_fast(id) {
            return;
        }
        if self.people[i].cuckoo.is_some() && (self.goes_about_it(id) || self.is_out_there(id)) {
            // (one of those who live in a nest, and is at home, or out for somebody: `nest::duty`, `nest::sortie`)
            return;
        }
        if self.people[i].role == Role::Stock {
            if !self.looks_for_the_way_out(id) { self.first(id); }
            return;
        }
        if self.stays_put(id) || self.goes_by_it(id) {
            return;
        }
        if self.people[i].plight.as_ref().is_some_and(|q| q.sure > 0.35) {
            // there is no going anywhere. The hours are spent all the same
            let (at, now) = (self.people[i].at, self.clock.t);
            let q = self.people[i].plight.as_deref_mut().expect("just looked");
            q.hope = (q.hope - 0.04).max(0.0);
            let until = now + self.rng.range(40.0, 90.0) as f64;
            self.set(id, Errand { goal: Goal::Captive, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until, from: at, to: at, why: "there is no way out".into(), task: 0, haste: false });
            return;
        }
        if self.march(id) {
            return;
        }
        // (whoever is on the staff of a scrap works is there, by day and by night: `mill::crew`)
        if self.is_at_the_lever(id) {
            return;
        }
        // (whoever has just seen something dreadful does not keep an appointment first, nor go to work)
        if self.people[i].word.as_ref().is_none_or(|w| w.tried > 0) {
            // (and what one has promised somebody waits until the shop is shut)
            if self.last_hour(id) {
                if let Some(e) = self.arrange(id, Goal::Work, "there is a door to be shut") {
                    self.set(id, e);
                    return;
                }
            }
            if let Some(e) = self.intend(id) {
                self.set(id, e);
                return;
            }
            if self.time_to_go(id) {
                if let Some(e) = self.arrange(id, Goal::Work, "it is nearly time") {
                    self.set(id, e);
                    return;
                }
            }
        }
        let ph = self.people[i].pheno();
        let m = self.moment(id);
        let net = &self.nets[(self.people[i].culture as usize).min(9)];
        let t = net.think(senses(&self.people[i], &ph, &self.clock, &m));
        let mut list = weigh(&self.people[i], &ph, &self.clock, &m, &t);
        if self.ear.bent.contains_key(&id) {
            // somebody has had words with them, or they with themselves
            list.iter_mut().for_each(|g| g.1 += self.bend(id, g.0));
            list.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        let before = wellbeing(&self.people[i].need, &self.people[i].mood);
        self.thoughts[i] = Some(Box::new((t, before)));
        for (g, _, why) in list.iter().take(9) {
            if let Some(e) = self.arrange(id, *g, why) {
                self.set(id, e);
                return;
            }
            self.unmet(id, *g);
        }
        let at = self.people[i].at;
        let now = self.clock.t;
        self.set(id, Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 40.0, from: at, to: at, why: "nothing better to do".into(), task: 0, haste: false });
    }

    /// The network's view of someone's present choice, for whoever is looking inside.
    pub fn thought(&self, id: Id) -> Option<&Thought> {
        self.thoughts[id as usize].as_ref().map(|t| &t.0)
    }

    pub fn walk(&self, a: [f32; 3], b: [f32; 3]) -> f64 {
        ((a[0] - b[0]).hypot(a[2] - b[2]) * 1.25 / 1.4 * self.pace) as f64
    }
    /// The same, for somebody in particular: whoever goes on one leg, or on none, is longer about it.
    pub fn walk_of(&self, id: Id, a: [f32; 3], b: [f32; 3]) -> f64 {
        let q = self.p(id);
        self.walk(a, b) / if q.made() { q.gait().clamp(0.12, 1.4) as f64 } else { 1.0 }
    }

    /// Turn a wish into a place, a time and perhaps a companion.
    pub fn arrange(&mut self, id: Id, g: Goal, why: &str) -> Option<Errand> {
        let now = self.clock.t;
        let hour = self.clock.hour();
        if g == Goal::Work && self.people[id as usize].made() {
            // the road, a shop, somebody's door (`duty`)
            if let Some(e) = self.sent_out(id) {
                return Some(e);
            }
        }
        let round = if g == Goal::Work { self.round(id) } else { None };
        // (a heap of other people's arms is as good as a wood, to somebody who knows what to look for)
        let heap = if g == Goal::Forage { self.heap_for(id) } else { None };
        let prey = if g == Goal::Steal { self.easy_arm(id) } else { None };
        let q = &self.people[id as usize];
        let (town, home, at) = (q.town, q.home, q.at);
        let homely = home.map(|h| (h.town, h.lot));
        let (lo, hi) = g.hours();
        let mut span = self.rng.range(lo, hi);
        let mut with = 0;
        let mut place: Option<((u16, u16), u16)> = None;
        let mut to: Option<[f32; 3]> = None;
        match g {
            Goal::Sleep => {
                let ph = self.people[id as usize].pheno();
                let q = &self.people[id as usize];
                let (bed, up) = bedtime(q, &ph, q.age(&self.clock));
                let left = (up - hour).rem_euclid(24.0);
                span = if asleep_hours(hour, (bed, up)) { left.max(1.0) } else { span.min(3.0) };
                let h = home?;
                place = Some(((h.town, h.lot), h.spot));
            }
            Goal::Work if round.is_some() => {
                span = 0.1;
                place = round.map(|l| (l, u16::MAX));
            }
            Goal::Work => {
                let w = q.post?;
                if w.town != town {
                    return None;
                }
                let (start, end) = q.shift();
                let h = if hour + 24.0 < end { hour + 24.0 } else { hour };
                // (whoever was made for it would go on pouring all night: not where the house has to shut because people sleep over it)
                if q.tireless() && end - start < 23.0 && (h < start - 0.5 || h >= end || super::mind::day_off(q, self.clock.weekday())) {
                    return None;
                }
                // (up to the dinner hour, where there is one)
                let end = q.rota.map_or(end, |r| if r.noon.1 > r.noon.0 && h < r.noon.0 { r.noon.0 } else { end });
                span = span.min((end - h).max(0.25));
                place = Some(((w.town, w.lot), w.spot));
            }
            Goal::Learn => {
                span = (q.shift().1 - hour).clamp(1.0, 5.0);
                place = self.pick_place(id, g).map(|l| (l, self.seat(l)));
            }
            Goal::Guard => {
                // half the watch sits at the desk, half walks
                let desk = q.post;
                // (whoever was bought for one door stands at that one)
                let door = q.made() && desk.is_some_and(|w| !trade::civic(self.arch((w.town, w.lot))));
                if let Some(w) = desk.filter(|_| door || crate::rng::hash01(id as u64, &[now as i64]) < 0.4) {
                    place = Some(((w.town, w.lot), w.spot));
                } else {
                    let l = self.beat(town)?;
                    place = Some((l, u16::MAX));
                    span = span.min(1.2);
                }
            }
            Goal::Revel => {
                let (l, at) = self.revel_place(id)?;
                (place, to) = (l.map(|l| (l, u16::MAX)), Some(at));
            }
            Goal::Busk => {
                let (_, at) = self.corner_for(id)?;
                to = Some(at);
            }
            Goal::Build => {
                let v: Vec<&super::build::Site> = self.towns[town as usize].sites.iter().filter(|s| s.work != Work::Fit || s.foreman == id).collect();
                let s = v.iter().find(|s| s.work == Work::Fit).or_else(|| v.get(id as usize % v.len().max(1)))?;
                let l = s.lot;
                // no use standing about at a site that has nothing left to build with: somebody has to go for it
                let out = s.short.iter().filter(|q| self.towns[town as usize].yard.have[q.what as usize] < 12.0).max_by(|a, b| a.wish.total_cmp(&b.wish)).map(|q| q.what);
                if let Some(k) = out.filter(|_| self.rng.chance(0.6)) {
                    let (r, s) = (self.land.towns[town as usize].radius, &self.land.history.places[town as usize]);
                    let c = [s.x as f32, s.z as f32];
                    let to = self.open_country(c, r + 12.0, r + 110.0)?;
                    self.fetching.insert(id, k);
                    let arrive = now + self.walk_of(id, at, to);
                    return Some(Errand { goal: Goal::Forage, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + span as f64 * HOUR, from: at, to, why: format!("there is no {} left", k.text()), task: 0, haste: false });
                }
                place = Some(((town, l), u16::MAX));
            }
            Goal::Visit => {
                // whoever is missed most, wherever they are thought to be
                let mut v: Vec<(f32, Id)> = q
                    .ties
                    .iter()
                    .filter(|t| t.like > 0.2 && t.kin != Kin::Spouse && t.who > 1)
                    .filter(|t| { let w = self.p(t.who); w.id == t.who && w.town == town && w.alive() && w.home.map(|h| (h.town, h.lot)) != homely })
                    .map(|t| (t.like + ((now - t.last) / DAY).min(8.0) as f32 * 0.1, t.who))
                    .collect();
                v.sort_by(|a, b| b.0.total_cmp(&a.0));
                if let Some((host, to)) = v.first().and_then(|x| self.up_in_a_lamp(id, x.1)) {
                    // (who was made, and is in a lamp out there: one stands under it)
                    let arrive = now + self.journey(id, at, to, g, false);
                    return Some(Errand { goal: g, lot: None, spot: u16::MAX, with: host, set_out: now, arrive, until: arrive + (span as f64).min(0.7) * HOUR, from: at, to, why: why.to_string(), task: 0, haste: false });
                }
                let (host, l) = v.iter().take(6).find_map(|x| match self.would_look(id, x.1) { Some((Some(l), _)) if l.0 == town && Some(l) != homely => Some((x.1, l)), _ => None })?;
                with = host;
                place = Some((l, self.seat(l)));
                // the host stays in for them, if they are in
                let there = self.errands[host as usize].as_ref().is_some_and(|e| e.lot == Some(l) && e.goal != Goal::Sleep && e.until > now + self.walk(at, self.entry(l)));
                if there && self.people[host as usize].home.is_some_and(|h| (h.town, h.lot) == l) {
                    if let Some(e) = &mut self.errands[host as usize] {
                        let t = now + span as f64 * HOUR * 0.8;
                        if e.until < t && !self.live.contains(&host) {
                            e.until = t;
                            self.queue.push(Reverse((ticks(t), host)));
                        }
                    }
                }
            }
            Goal::Court => {
                with = self.dearest(id)?;
                if self.people[with as usize].town != town || !self.free_for(with, id) {
                    return None;
                }
                let l = self.pick_place(id, g)?;
                let s = self.seat(l);
                place = Some((l, s));
                // they set out to meet them
                if !self.live.contains(&with) {
                    self.finish(with);
                    let from = self.people[with as usize].at;
                    let to = self.entry(l);
                    let arrive = now + self.journey(with, from, to, g, false);
                    let until = self.last_orders_at(with, g, Some(l), arrive, arrive.max(now) + span as f64 * HOUR);
                    let e = Errand { goal: g, lot: Some(l), spot: u16::MAX, with: id, set_out: now, arrive, until, from, to, why: "asked them to come".into(), task: 0, haste: false };
                    self.set(with, e);
                }
            }
            Goal::Explore => return self.set_out(id),
            Goal::Forage if heap.is_some() => {
                span = span.min(2.5);
                place = heap.map(|l| (l, u16::MAX));
            }
            Goal::Steal if prey.is_some() => (with, to) = prey.map(|q| (q.0, Some(q.1)))?,
            Goal::Refit => {
                let (l, who) = self.where_about_parts(id)?;
                place = Some((l, u16::MAX));
                with = who;
                if who > PLAYER && self.people[who as usize].droid.as_ref().is_some_and(|d| d.moves()) && self.people[who as usize].town == town && !self.live.contains(&who) {
                    // whoever it is about is told to come along, and comes
                    self.finish(who);
                    if self.people[who as usize].alive() {
                        let from = self.people[who as usize].at;
                        let to = self.entry(l);
                        let arrive = now + self.journey(who, from, to, g, false);
                        self.set(who, Errand { goal: g, lot: Some(l), spot: u16::MAX, with: id, set_out: now, arrive, until: self.last_orders_at(who, g, Some(l), arrive.max(now), arrive.max(now) + (span as f64 + 1.0) * HOUR), from, to, why: "was told to come along".into(), task: 0, haste: false });
                    }
                }
            }
            Goal::Trade => {
                let t = self.trade_partner(town)?;
                let l = self.pick_any(t)?;
                place = Some((l, u16::MAX));
                span = self.rng.range(3.0, 8.0);
            }
            Goal::Forage if self.rng.chance(0.55) && q.haunts.iter().any(|h| h.what == super::recall::About::Ground && h.worth > 0.05 && h.firm(now) > 0.2) => {
                // back to where it was worth it
                to = q.haunts.iter().filter(|h| h.what == super::recall::About::Ground).max_by(|a, b| (a.worth * a.firm(now)).total_cmp(&(b.worth * b.firm(now)))).map(|h| h.at);
            }
            Goal::Report => {
                let (l, p, w) = self.find_help(id)?;
                (to, with) = (Some(p), w);
                place = l.map(|l| (l, u16::MAX));
            }
            Goal::Solitude => {
                // home, if there is nobody in; or the quietest place they know; or the fields
                let alone = homely.filter(|l| self.present(*l).all(|x| x == id));
                let quiet = self.people[id as usize].haunts.iter().filter(|h| h.what == super::recall::About::Place && h.heads < 0.8 && h.worth > -0.2 && h.firm(now) > 0.2).filter_map(|h| h.lot.filter(|l| l.0 == town && matches!(arch::ARCHES[self.arch(*l) as usize].cat, arch::Cat::Play | arch::Cat::Faith | arch::Cat::Civic) && self.lots.get(l).is_none_or(|f| f.is_open(hour)) && self.present(*l).count() == 0)).next();
                match alone.or(quiet) {
                    Some(l) => place = Some((l, u16::MAX)),
                    None => {
                        to = Some(self.open_country([at[0], at[2]], 24.0, 70.0)?);
                    }
                }
            }
            Goal::Forage => {
                let (r, s) = (self.land.towns[town as usize].radius, &self.land.history.places[town as usize]);
                let c = [s.x as f32, s.z as f32];
                // (those who were here before do not go out by the gate: enough grows between their own ruins)
                let (near, far) = if s.kept() { (r * 0.3, r * 0.8) } else { (r + 20.0, r + 140.0) };
                to = Some(self.open_country(c, near, far)?);
            }
            Goal::Steal => {
                let l = self.mark(id)?;
                place = Some((l, u16::MAX));
            }
            Goal::Hide => {
                place = homely.map(|l| (l, u16::MAX));
            }
            Goal::Charge => {
                // as long as it takes, and not a minute more
                let low = q.droid.as_ref().map_or(0.0, |d| 1.0 - d.charge);
                span = (low / super::made::FILLS).clamp(0.3, hi);
                place = self.socket_for(id).map(|l| (l, u16::MAX));
            }
            Goal::Chat if self.at_the_counter(id).is_some() => {
                // somebody who has to be there, and has to be civil, and is
                let (l, who) = self.at_the_counter(id)?;
                (place, with) = (Some((l, u16::MAX)), who);
            }
            Goal::Beg => {
                // wherever they have seen most people go by
                let busy = q.haunts.iter().filter(|h| h.what == super::recall::About::Place && h.heads > 1.5 && h.firm(now) > 0.1).filter_map(|h| h.lot.map(|l| (h.heads * (1.0 + h.worth), l))).filter(|v| v.1 .0 == town).max_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1);
                let l = busy.filter(|_| self.rng.chance(0.6)).or_else(|| self.pick_place(id, Goal::Stroll)).or_else(|| self.pick_any(town))?;
                place = Some((l, u16::MAX));
            }
            Goal::Eat => {
                // home if there is anything in the house, out if there is money
                let hungry_house = homely.and_then(|l| self.lots.get(&l)).is_none_or(|f| !f.stock.iter().any(|s| matches!(s.def().kind, What::Food { food, .. } if food > 0.05)));
                let out = q.coins > 4.0 && (hungry_house || self.rng.chance(0.15 + 0.08 * q.class() as f32));
                if out {
                    place = self.pick_place(id, g).map(|l| (l, self.seat(l)));
                }
                place = place.or_else(|| homely.map(|l| (l, self.seat(l))));
            }
            Goal::Drink | Goal::Relieve | Goal::Wash | Goal::Rest | Goal::Read | Goal::Chat | Goal::Play => {
                // (home is no use to somebody who has just found they cannot get in)
                let homely = homely.filter(|l| self.dead_ends.get(&(id, *l)).is_none_or(|t| now > *t));
                let near = homely.map(|l| self.entry(l)).map_or(999.0, |e| (e[0] - at[0]).hypot(e[2] - at[2]));
                let away = near > 90.0 || matches!(g, Goal::Chat | Goal::Play) || (matches!(g, Goal::Wash | Goal::Read) && self.rng.chance(0.2));
                if away {
                    place = self.pick_place(id, g).map(|l| (l, self.seat(l)));
                }
                if g == Goal::Chat {
                    // whoever is about will do; best of all somebody they expect to find there
                    let l = place.map(|p| p.0).or(homely)?;
                    with = self.people[id as usize].haunts.iter().filter(|h| h.lot == Some(l) && now - h.when < 0.5 * HOUR).filter_map(|h| if let super::recall::About::Soul(w) = h.what { Some(w) } else { None }).filter(|w| self.fond(id, *w) > 0.1).max_by(|a, b| self.fond(id, *a).total_cmp(&self.fond(id, *b))).unwrap_or(0);
                }
                place = place.or_else(|| homely.map(|l| (l, self.seat(l))));
                if place.is_none() && g == Goal::Relieve {
                    // behind a hedge, then
                    to = self.open_country([at[0], at[2]], 5.0, 24.0);
                }
            }
            _ => place = self.pick_place(id, g).map(|l| (l, self.seat(l))),
        }
        let (lot, spot) = match place {
            Some((l, s)) => (Some(l), s),
            None => (None, u16::MAX),
        };
        let to = match (to, lot) {
            (Some(t), _) => t,
            (None, Some(l)) => self.spot(l, spot).map(|s| s.at).unwrap_or_else(|| self.entry(l)),
            _ => return None,
        };
        let arrive = now + self.journey(id, at, to, g, false);
        // nobody waits long outside a locked shop, or in an empty parlour
        let vain = self.in_vain(id, g, lot, with, arrive);
        if g == Goal::Report {
            span = 0.2;
        }
        if vain {
            span = 0.06;
        }
        let until = match g {
            Goal::Work | Goal::Learn | Goal::Sleep => (now + span as f64 * HOUR).max(arrive + 20.0),
            Goal::Trade | Goal::Heal | Goal::Hide | Goal::Report => arrive + span as f64 * HOUR,
            // whoever has a door to open keeps an eye on the clock
            _ => self.by_the_clock(id, to, arrive, self.last_orders_at(id, g, lot, arrive, arrive + span as f64 * HOUR)),
        };
        Some(Errand { goal: g, lot, spot, with, set_out: now, arrive, until, from: at, to, why: why.to_string(), task: 0, haste: false })
    }

    /// A place that is anybody's while it is open and nobody's once it has shut: no home, and no park or square.
    fn has_a_door(&self, l: (u16, u16)) -> bool {
        let a = self.arch(l);
        arch::ARCHES[a as usize].cat != arch::Cat::Home && !super::sense::public(a) && arch::kin(a) != arch::BANDSTAND
    }
    /// Nobody goes on sitting in the dark in a place that has shut: until when a guest is there at the most. Some have their hat on by
    /// then, and some have to be asked (`see_out`); and before a door that is locked already nobody waits for long.
    pub(super) fn last_orders_at(&self, id: Id, g: Goal, lot: Option<(u16, u16)>, arrive: f64, until: f64) -> f64 {
        let guest = matches!(g, Goal::Eat | Goal::Drink | Goal::Drinkup | Goal::Fun | Goal::Shop | Goal::Arm | Goal::Read | Goal::Wash | Goal::Chat | Goal::Court | Goal::Play)
            // (unless they are lying on the bench just then)
            || g == Goal::Refit && !self.being_seen_to(id, None);
        let theirs = |l: &(u16, u16)| self.people[id as usize].home.is_some_and(|h| (h.town, h.lot) == *l);
        let Some(l) = lot.filter(|l| guest && !theirs(l) && self.has_a_door(*l)) else { return until };
        if !self.received(l, arrive) {
            return until.min(arrive + 0.06 * HOUR);
        }
        let Some(left) = self.lots.get(&l).and_then(|f| f.left(arrive)) else { return until };
        let linger = 0.3 * crate::rng::hash01(id as u64, &[0x10F, (arrive / DAY) as i64]);
        until.min(arrive + ((left + linger) as f64 * HOUR).max(4.0))
    }

    /// Would they find a locked door there, or a house with nobody they know in it? This is
    /// what is so; they find out when they get there.
    pub(super) fn in_vain(&self, id: Id, g: Goal, lot: Option<(u16, u16)>, with: Id, when: f64) -> bool {
        let Some(l) = lot else { return false };
        match g {
            // (whoever has left something there is let in at the side)
            Goal::Refit if self.being_seen_to(id, None) => false,
            Goal::Eat | Goal::Drinkup | Goal::Shop | Goal::Arm | Goal::Refit | Goal::Fun | Goal::Read | Goal::Drink | Goal::Wash | Goal::Heal => self.people[id as usize].home.is_none_or(|h| (h.town, h.lot) != l) && !self.received(l, when),
            Goal::Visit => !self.present(l).any(|x| x == with || self.fond(id, x) > 0.1),
            // (two who only have eyes for each other, and somebody who wants to talk, stand before a locked inn as well as the thirsty)
            Goal::Chat | Goal::Court | Goal::Play => self.has_a_door(l) && !self.received(l, when),
            _ => false,
        }
    }

    pub(super) fn fond(&self, a: Id, b: Id) -> f32 {
        self.people[a as usize].tie(b).map_or(0.0, |t| t.like + t.known * 0.3 + t.love)
    }
    fn dearest(&self, id: Id) -> Option<Id> {
        let p = &self.people[id as usize];
        if p.partner != 0 && self.people[p.partner as usize].alive() {
            return Some(p.partner);
        }
        p.ties.iter().filter(|t| t.love > 0.3 && self.p(t.who).alive() && t.who != PLAYER).max_by(|a, b| a.love.total_cmp(&b.love)).map(|t| t.who)
    }
    /// Would they drop what they are doing for this person?
    fn free_for(&self, who: Id, by: Id) -> bool {
        let Some(e) = &self.errands[who as usize] else { return true };
        !matches!(e.goal, Goal::Sleep | Goal::Work | Goal::Explore | Goal::Trade | Goal::Heal | Goal::Guard | Goal::Court) && self.fond(who, by) > 0.25
    }

    /// A chair nobody has claimed, or nowhere in particular.
    pub fn seat(&mut self, l: (u16, u16)) -> u16 {
        let Some(lot) = self.land.towns[l.0 as usize].lots.get(l.1 as usize) else { return u16::MAX };
        let n = lot.spots.len();
        if n == 0 {
            return u16::MAX;
        }
        let k = self.rng.below(n);
        (0..n).map(|i| (i + k) % n).find(|i| matches!(lot.spots[*i].what, SpotKind::Seat) && !self.taken.contains(&(l.0, l.1, *i as u16))).map_or(u16::MAX, |i| i as u16)
    }

    fn pick_any(&mut self, town: u16) -> Option<(u16, u16)> {
        let n = self.land.towns[town as usize].lots.len();
        (n > 0).then(|| (town, self.rng.below(n) as u16))
    }

    /// The best place they know of for something: near, one's own sort, liked last time, the
    /// friends one usually finds there, and as far as they know open. Now and then, somewhere
    /// they have never been instead.
    fn pick_place(&mut self, id: Id, g: Goal) -> Option<(u16, u16)> {
        let social = self.social(id);
        let (now, hour) = (self.clock.t, self.clock.hour());
        let new = self.people[id as usize].pheno().temper.novelty;
        let q = &self.people[id as usize];
        let (town, at, class, bored) = (q.town, q.at, q.class() as f32, q.mood.boredom);
        // so many heads a place is likely to have in it, and whether that is what they want
        let taste = (social.warm - 0.42) * 0.11 - q.crowded * 0.12;
        let lively = matches!(g, Goal::Drinkup | Goal::Fun | Goal::Chat | Goal::Play);
        // (an evening out is spent where the others spend theirs, and not at the end of one's own street)
        let lights = if matches!(g, Goal::Drinkup | Goal::Fun) { 1.7 } else { 1.0 };
        // (the town is smaller for whoever has a bicycle at the door)
        let reach = self.reach(id);
        let mut best: Option<(f32, (u16, u16))> = None;
        for h in q.haunts.iter().filter(|h| h.what == super::recall::About::Place) {
            let Some(l) = h.lot.filter(|l| l.0 == town) else { continue };
            if !serves(self.arch(l)).contains(&g) || !self.land.stands(l) || !self.is_let_in(id, l) || self.dead_ends.get(&(id, l)).is_some_and(|t| now < *t) {
                continue;
            }
            let firm = h.firm(now);
            if firm < 0.06 {
                continue;
            }
            let lot = &self.land.towns[town as usize].lots[l.1 as usize];
            let d = (lot.entry[0] as f32 - at[0]).hypot(lot.entry[2] as f32 - at[2]);
            let friends = q.haunts.iter().filter(|o| matches!(o.what, super::recall::About::Soul(_)) && o.lot == Some(l) && o.worth > 0.2 && now - o.when < 2.0 * DAY).count() as f32;
            let heads = h.heads.min(9.0) * if matches!(g, Goal::Relieve | Goal::Wash) { -0.12 } else if lively { taste } else { taste.min(0.0) };
            let r = crate::rng::hash01(id as u64, &[l.1 as i64, now as i64 / 30]) * 0.5;
            let s = r + if lively { self.draw(l) * lights - (self.room_for_more(l) <= 0) as u8 as f32 * 0.35 } else { 0.0 } - d / reach - (lot.order.tier as f32 - class).abs() * 0.18 + friends.min(3.0) * 0.30 * social.warm * 1.6 + heads + h.worth * 0.75 + (firm - 0.6) * 0.3 - self.thinks_shut(h, hour) * 1.7 - q.dreads(self.entry(l), now) * 1.8
                + if g == Goal::Arm { self.deals_in(id, l) } else { 0.0 }
                // (where there is somebody in the till, or somebody who keeps the files, one is seen to at once, whoever has gone home: people go there sooner, `attended`)
                + if matches!(g, Goal::Eat | Goal::Drink | Goal::Drinkup | Goal::Shop | Goal::Fun | Goal::Arm) && self.minds_the_till(l) || matches!(g, Goal::Read | Goal::Learn) && self.keeps_the_files(l) { 0.4 } else { 0.0 };
            if best.is_none_or(|b| s > b.0) {
                best = Some((s, l));
            }
        }
        let nose = 0.03 + 0.03 * new.max(-0.8) + 0.07 * bored;
        if best.is_none_or(|b| b.0 < -1.1) || self.rng.chance(nose) {
            if let Some(l) = self.look_for(id, g).filter(|l| self.is_let_in(id, *l)) {
                return Some(l);
            }
        }
        best.map(|b| b.1)
    }

    /// Somewhere worth robbing, as far as they can tell: a shop or a big house they know, with
    /// nobody in it at this hour. They may be wrong.
    fn mark(&mut self, id: Id) -> Option<(u16, u16)> {
        let (hour, now) = (self.clock.hour(), self.clock.t);
        let q = &self.people[id as usize];
        let v: Vec<(u16, u16)> = q
            .haunts
            .iter()
            .filter(|h| h.what == super::recall::About::Place && h.firm(now) > 0.15 && self.thinks_shut(h, hour) > 0.5)
            .filter_map(|h| h.lot.filter(|l| l.0 == q.town))
            .filter(|l| self.lots.get(l).is_some_and(|f| f.owner != id && f.owner != 0 && !f.staff.contains(&id)) && matches!(arch::ARCHES[self.arch(*l) as usize].cat, arch::Cat::Shop | arch::Cat::Craft))
            .collect();
        (!v.is_empty()).then(|| *self.rng.pick(&v))
    }

    // ------------------------------------------------------------- outcomes

    /// Whatever they were about is over: take what came of it.
    pub fn finish(&mut self, id: Id) {
        self.finish_after(id, 0.0);
    }
    /// The same, when so many hours of it have been lived through on the stage already.
    pub fn finish_after(&mut self, id: Id, lived: f32) {
        let i = id as usize;
        let now = self.clock.t;
        let Some(e) = self.errands[i].clone() else { return };
        // those present are still present while it is settled
        let walked = ((now.min(e.arrive) - e.set_out).max(0.0) / HOUR) as f32;
        let hours = ((now.min(e.until) - e.arrive).max(0.0) / HOUR) as f32;
        let ph = self.people[i].pheno();
        if lived <= 0.0 {
            let lot = e.lot;
            self.mixed(id, e.goal, lot, hours);
        }
        let done = lived > 0.0;
        {
            let p = &mut self.people[i];
            let left = ((walked + hours) - lived).max(0.0);
            let (a, b) = if done { (0.0, left.min(hours)) } else { (walked, hours) };
            // (what a walk is to whoever does not shop is a walk)
            spend(p, &ph, if p.made() { Goal::Stroll } else { Goal::Shop }, a);
            spend(p, &ph, e.goal, b);
            super::mind::famine(p, a + b);
            p.at = e.to;
            // a body in one piece needs no watching
            if p.made() {
                // (with dice of its own)
                let mut dice = Rng::new((id as u64) << 24 ^ (now / 60.0) as i64 as u64 ^ 0x1205u64 << 48);
                if !done && p.tick((walked + hours) * 3600.0, &mut dice) {
                    self.drop_errand(id);
                    self.die(id, "what had been done to it", 0);
                    return;
                }
                self.gather_up(id);
            } else if p.body != Default::default() && !done {
                let mut left = (walked + hours) * 3600.0;
                while left > 0.0 {
                    let dt = left.min(120.0);
                    left -= dt;
                    let whole = p.body.health();
                    let gone = p.body.live(dt, 0.2, 17.0, &ph.med, &mut self.rng);
                    if p.fate.deathless {
                        p.body.endure(whole, dt);
                    } else if gone {
                        let cause = if !p.body.illness.is_empty() { p.body.illness.clone() } else { "their wounds".into() };
                        self.drop_errand(id);
                        self.die(id, &cause, 0);
                        return;
                    }
                }
            }
        }
        let open = e.lot.is_none_or(|l| Some(l) == self.people[i].home.map(|h| (h.town, h.lot)) || self.received(l, e.arrive));
        let shut = !open && (matches!(e.goal, Goal::Eat | Goal::Drinkup | Goal::Shop | Goal::Arm | Goal::Fun | Goal::Read | Goal::Wash | Goal::Heal) || e.goal == Goal::Refit && !self.being_seen_to(id, None));
        let missed = e.goal == Goal::Visit && e.lot.is_some_and(|l| !self.present(l).any(|x| x == e.with || self.fond(id, x) > 0.1));
        if shut || missed {
            // a walk for nothing, and they will know better another time
            self.people[i].mood.sadness = (self.people[i].mood.sadness + if missed { 0.06 } else { 0.02 }).min(1.0);
        } else if hours > 0.02 {
            self.outcome(id, &e, hours);
            if e.task != 0 && self.people[i].alive() {
                self.answer(id, &e);
            }
        }
        if !self.people[i].alive() {
            self.drop_errand(id);
            return;
        }
        let mut went = if shut || missed { -0.4 } else { 0.1 };
        if let Some(t) = self.thoughts[i].take() {
            let c = (self.people[i].culture as usize).min(9);
            went = ((wellbeing(&self.people[i].need, &self.people[i].mood) - t.1) * 3.0).clamp(-1.0, 1.0) + if shut || missed { -0.4 } else { 0.0 };
            reflect(&mut self.people[i], &ph, &mut self.nets[c], &t.0, e.goal, t.1);
        }
        // and what they saw while they were there, they may see again
        self.been(id, &e, hours, went);
        if let Some(f) = e.lot.filter(|_| hours > 0.02 && !shut && e.goal != Goal::Work).and_then(|l| self.lots.get_mut(&l)) {
            f.calls += 1;
        }
        if self.people[i].made() {
            // (whatever somebody has put into its hand is theirs who have it: `duty`)
            self.gives_it_up(id);
        }
        if self.people[i].role.law() && e.lot.is_some_and(|l| serves(self.arch(l)).contains(&Goal::Guard)) {
            self.brief(id);
        }
        // (whoever is in sight does all this with their own hands)
        if !self.live.contains(&id) {
            match (e.goal, e.lot) {
                (Goal::Work, Some(l)) => { self.leave_off(id, l); }
                (Goal::Guard, Some(l)) if hours > 0.05 => self.found_ajar(id, l),
                (Goal::Drinkup | Goal::Revel | Goal::Fun, _) if !shut => self.after_hours(id, &e, hours),
                _ => {}
            }
        }
        if e.with != 0 && now >= e.arrive && !self.custody.is_empty() {
            // (they have been to the watch, about one of those who were made: `custody`)
            self.comes_for_it(id, e.with);
        }
        self.drop_errand(id);
    }

    fn outcome(&mut self, id: Id, e: &Errand, hours: f32) {
        let i = id as usize;
        let town = self.people[i].town;
        self.used_up(id, e, hours);
        // (whoever has had a lever in their hand in a scrap works has done nothing else, and it is in the books of the works: `mill::crew`)
        if e.goal == Goal::Work && self.works_there(id).is_some() {
            return;
        }
        // (whoever is in sight has done it with their own hands: `pastime`)
        if !self.live.contains(&id) {
            self.dabble(id, e, hours);
        }
        match e.goal {
            Goal::Eat => {
                let got = self.dine(id, e.lot);
                if got < 0.9 {
                    // nothing on the plate after all
                    let gain = 1.2 * hours * (1.0 - got);
                    self.people[i].need.food = (self.people[i].need.food - gain).max(0.0);
                }
                self.company(id, e, hours);
            }
            Goal::Work | Goal::Guard => {
                self.toil(id, e, hours);
                if self.rng.chance(0.5) {
                    self.company(id, e, hours * 0.3);
                }
            }
            Goal::Shop => self.shop(id, e.lot),
            // (in sight they have been to the counter themselves, or have not got that far: `Stage::haggle`)
            Goal::Arm => {
                if let Some(l) = e.lot.filter(|_| !self.live.contains(&id)) {
                    self.deal_in_arms(id, l);
                }
            }
            Goal::Busk => {
                // a hat on the ground, and an evening's worth of small change
                let n = hours * self.rng.range(0.6, 2.6) * (0.5 + self.people[i].skill(Skill::Art)) * (0.6 + self.land.towns[town as usize].wealth * 0.3);
                self.earn(id, n);
                self.towns[town as usize].treasury = (self.towns[town as usize].treasury - n).max(0.0);
                self.people[i].practise(Skill::Art, hours);
            }
            Goal::Chat | Goal::Visit | Goal::Court | Goal::Drinkup | Goal::Fun | Goal::Play | Goal::Learn | Goal::Worship | Goal::Revel => {
                if matches!(e.goal, Goal::Drinkup | Goal::Fun) {
                    let n = if e.goal == Goal::Drinkup { 2.2 } else { e.lot.map_or(0.0, |l| trade::fee(self.arch(l))) };
                    self.pay(id, e.lot, n);
                }
                if matches!(e.goal, Goal::Drinkup | Goal::Revel) && self.people[i].adult(&self.clock) && !self.people[i].made() {
                    let p = &mut self.people[i];
                    let ph = p.pheno();
                    p.body.drunk = (p.body.drunk + 0.12 * hours * (1.0 - 0.3 * ph.temper.self_control)).clamp(0.0, 0.85);
                }
                if e.goal == Goal::Learn {
                    let k = [Skill::Science, Skill::Craft, Skill::Talk, Skill::Art][self.rng.below(4)];
                    self.people[i].practise(k, hours);
                }
                self.company(id, e, hours);
            }
            // (a party that set out of its own accord sees for itself: `trek`)
            Goal::Explore if e.task != 0 => self.explored(id, e),
            Goal::Explore => {}
            Goal::Trade => self.traded(id, e),
            Goal::Forage if e.lot.is_some_and(|l| self.arch(l) == RECYCLER) => self.gleaned(id, e.lot.expect("just looked"), hours),
            Goal::Forage if self.fetching.contains_key(&id) || matches!(self.people[i].role, Role::Labourer | Role::Builder | Role::Woodcutter) && self.rng.chance(0.7) => {
                let k = self.fetching.remove(&id);
                self.haul(id, town, hours, k);
                self.people[i].practise(Skill::Endure, hours);
                self.earn(id, Role::Labourer.wage() * hours / 8.0);
                self.towns[town as usize].treasury -= Role::Labourer.wage() * hours / 8.0;
            }
            Goal::Forage => {
                let season = self.clock.season();
                let role = if self.people[i].role == Role::Hunter { Role::Hunter } else { Role::Explorer };
                let skill = self.people[i].skill(role.skill());
                let mut f = Firm { stock: Bag::sized(8), ..Default::default() };
                // (nobody brings down a deer with their hands)
                let with = if role != Role::Hunter { 1.0 } else { (0.25 + 0.4 * self.strength(id)).min(1.25) };
                let _ = labour(role, 0, skill, hours * with, season, &mut f, &mut self.towns[town as usize].market, &mut self.rng);
                if role == Role::Hunter {
                    self.bagged(town, hours * with, skill, &mut f);
                    if !self.live.contains(&id) {
                        self.spend_rounds(id, 5);
                    }
                }
                let p = &mut self.people[i];
                p.coins += f.coins;
                for s in f.stock.slots.into_iter().flatten() {
                    let _ = p.bag.add(s);
                }
                p.practise(role.skill(), hours);
            }
            Goal::Build => {
                let k = self.people[i].skill(Skill::Build);
                if !self.live.contains(&id) {
                    let n = hours * (14.0 + 26.0 * k) * (1.0 + 0.5 * self.towns[town as usize].zeal);
                    let idle = self.labour_on(town, e.lot.map(|l| l.1), n);
                    if idle > n * 0.3 {
                        // the rest of the afternoon went on looking for something to go on with
                        self.haul(id, town, hours * idle / n * 0.6, None);
                    }
                }
                self.people[i].practise(Skill::Build, hours);
                self.earn(id, Role::Builder.wage() * hours / 8.0);
            }
            Goal::Beg => {
                let n = self.rng.range(0.4, 3.0) * (0.5 + self.land.towns[town as usize].wealth * 0.4);
                let p = &mut self.people[i];
                p.coins += n;
                p.mood.shame = (p.mood.shame + 0.15).min(1.0);
            }
            Goal::Steal if e.with > PLAYER && self.people[e.with as usize].made() => if !self.live.contains(&id) { self.lifts_a_limb(id, e.with) },
            Goal::Steal => self.stolen(id, e),
            Goal::Refit => if !self.live.contains(&id) { let _ = self.about_a_part(id, e.lot); },
            Goal::Report if !self.live.contains(&id) => self.report_in(id, e),
            Goal::Heal => {
                let who = e.lot.map(|l| self.present(l).filter(|x| matches!(self.people[*x as usize].role, Role::Medic | Role::Nurse | Role::Apothecary)).collect::<Vec<_>>()).unwrap_or_default();
                let medic = who.first().copied().unwrap_or(0);
                let k = if medic != 0 { self.people[medic as usize].skill(Skill::Medicine) } else { 0.15 };
                self.mend(id, medic, k);
            }
            Goal::Wash => {
                let p = &mut self.people[i];
                p.wear.items.iter_mut().for_each(|g| g.blood *= 0.4);
            }
            _ => {}
        }
    }

    /// The street in the middle of a settlement.
    pub fn middle(&self, town: u16) -> [f32; 3] {
        let s = &self.land.history.places[town as usize];
        self.land.street_by(s.x as i32, s.z as i32).unwrap_or_else(|| [s.x as f32 + 0.5, self.land.level(s.x as f32, s.z as f32), s.z as f32 + 0.5])
    }

    /// Somewhere under the sky at such a distance from a point, dry, and nobody's yard.
    fn open_country(&mut self, c: [f32; 2], near: f32, far: f32) -> Option<[f32; 3]> {
        for _ in 0..8 {
            let (a, d) = (self.rng.f32() * std::f32::consts::TAU, self.rng.range(near, far));
            let (x, z) = (c[0] + a.cos() * d, c[1] + a.sin() * d);
            let (h, w) = self.land.map.ground(x, z);
            if w > h || self.land.lot_at(x.floor() as i32, z.floor() as i32).is_some() {
                continue;
            }
            return Some([x, self.land.level(x, z), z]);
        }
        None
    }

    /// Eat what there is. Returns how full the plate was.
    fn dine(&mut self, id: Id, lot: Option<(u16, u16)>) -> f32 {
        let i = id as usize;
        let home = self.people[i].home.map(|h| (h.town, h.lot));
        let feeds = |s: &Stack| matches!(s.def().kind, What::Food { food, .. } if food > 0.04) && !s.drained();
        if let Some(l) = lot.filter(|l| Some(*l) != home) {
            // out: someone cooks, someone pays
            if let Some(f) = self.lots.get_mut(&l) {
                if let Some(k) = f.stock.find(feeds) {
                    let s = f.stock.slots[k].as_mut().expect("found above");
                    let price = s.def().value * 1.3;
                    if self.people[i].coins >= price {
                        s.n -= 1;
                        if s.n == 0 {
                            f.stock.slots[k] = None;
                        }
                        f.coins += price;
                        f.took += price;
                        self.people[i].coins -= price;
                        return 1.0;
                    }
                }
            }
        }
        if let Some(k) = self.people[i].bag.find(feeds) {
            let id = self.people[i].bag.slots[k].as_ref().expect("found above").id;
            self.people[i].bag.take(id, 1);
            return 0.9;
        }
        if let Some(f) = home.and_then(|l| self.lots.get_mut(&l)) {
            if let Some(k) = f.stock.find(feeds) {
                let id = f.stock.slots[k].as_ref().expect("found above").id;
                f.stock.take(id, 1);
                return 1.0;
            }
        }
        // the parish pot
        let t = &mut self.towns[self.people[i].town as usize];
        if t.treasury > 1.0 {
            t.treasury -= 0.6;
            return 0.7;
        }
        0.15
    }

    fn pay(&mut self, id: Id, lot: Option<(u16, u16)>, price: f32) {
        let p = &mut self.people[id as usize];
        let n = price.min(p.coins);
        p.coins -= n;
        if let Some(f) = lot.and_then(|l| self.lots.get_mut(&l)) {
            f.coins += n;
            f.took += n;
        }
    }

    /// What a hunter brings home was running about in that valley this morning, and is not there now.
    fn bagged(&mut self, town: u16, hours: f32, skill: f32, f: &mut Firm) {
        let land = self.land.clone();
        let Some(home) = land.history.places.get(town as usize) else { return };
        let a = self.rng.range(0.0, std::f32::consts::TAU);
        let (x, z) = (home.x as f32 + a.cos() * 420.0, home.z as f32 + a.sin() * 420.0);
        if !self.rng.chance(hours * (0.05 + 0.10 * skill)) {
            return;
        }
        if let Some(k) = self.wild.hunt(&land.map, x, z, super::beast::nature::MIDDLING | super::beast::nature::LARGE, &mut self.rng) {
            for (i, n) in super::beast::kind(k).drops {
                let _ = f.stock.add(Stack::new(*i, *n as u16));
            }
        }
    }

    pub(super) fn toil(&mut self, id: Id, e: &Errand, hours: f32) {
        if self.been_out(id, e, hours) {
            return;
        }
        let i = id as usize;
        let (role, town) = (self.people[i].role, self.people[i].town);
        let Some(l) = e.lot else { return };
        let bench = self.spot(l, e.spot).map_or(0, |s| if let SpotKind::Bench(b) = s.what { b } else { 0 });
        let k = role.skill();
        let skill = self.people[i].skill(k);
        let season = self.clock.season();
        // (nobody pays for the use of what is theirs, and what they pay for somebody else's goes to whoever that is)
        let purse = self.purse_of(id, Some(l));
        let made = self.people[i].made();
        // (how much of it gets done is a matter of what there is to do it with)
        let pace = self.people[i].droid.as_ref().map_or(1.0, |d| d.gets_done(role));
        let wage = if purse.is_none() { 0.0 } else { role.wage() * hours / 8.0 * (0.6 + 0.8 * skill) * pace };
        let brisk = self.lots.get(&l).map(|f| f.trade).map_or(0.0, |a| self.passing(a, hours));
        // (where somebody in the terminal has it all added up already, less of the day goes on adding up)
        let reckoned = self.reckoned(l);
        self.shift(id, Some(l), hours);
        let float = self.left_in_the_till(l);
        if let Some(f) = self.lots.get_mut(&l) {
            labour(role, bench, skill, hours * pace * reckoned, season, f, &mut self.towns[town as usize].market, &mut self.rng);
            if super::armoury::makes_arms(bench) {
                super::armoury::sign(self.seed, l, f, self.people[i].culture, skill);
            }
            if trade::civic(f.trade) {
                // (what the town keeps, the town pays for: whatever its workshops use up as well)
                let n = std::mem::take(&mut f.paid).min(self.towns[town as usize].treasury.max(0.0));
                self.towns[town as usize].treasury -= n;
                f.coins += n;
            }
            f.coins += brisk;
            f.took += brisk;
            let own = f.owner == id;
            // the town pays for what the town keeps, and a household for its own servants
            let public = trade::civic(f.trade) || role.law();
            let house = !public && role == Role::Servant && f.owner != 0 && !own;
            let from = if public { &mut self.towns[town as usize].treasury } else if house { &mut self.people[f.owner as usize].coins } else { &mut f.coins };
            let n = if own && !public { ((*from - float) * 0.12).clamp(0.0, wage * 3.0) } else { wage.min(from.max(0.0)) };
            *from -= n;
            if !public && !house {
                f.paid += n;
            }
            self.people[purse.map_or(0, |w| w as usize)].coins += n;
            if made {
                self.brings_in(id, purse.unwrap_or(0), n);
            }
            let p = &mut self.people[i];
            if n < wage * 0.4 && !own && !made {
                p.mood.anger = (p.mood.anger + 0.12).min(1.0);
            }
        }
        self.people[i].practise(k, hours);
        // some of what they get out of the ground or make of it goes to the yard, if it is any use to a builder
        if matches!(role, Role::Woodcutter | Role::Miner | Role::Mason | Role::Carpenter | Role::Shipwright | Role::Smith | Role::Mechanic | Role::Farmer | Role::Herder | Role::Weaver) {
            self.haul(id, town, hours * 0.4, None);
        }
        if role.law() {
            self.towns[town as usize].alarm = (self.towns[town as usize].alarm - 0.02 * hours).max(0.0);
        }
    }

    fn shop(&mut self, id: Id, lot: Option<(u16, u16)>) {
        let i = id as usize;
        let Some(l) = lot else { return };
        let home = self.people[i].home.map(|h| (h.town, h.lot));
        // what the house is short of
        let have = home.and_then(|h| self.lots.get(&h)).map_or(0.0, |f| f.stock.iter().map(|s| if let What::Food { food, .. } = s.def().kind { food * s.n as f32 } else { 0.0 }).sum::<f32>());
        let household = home.map_or(1, |h| self.people.iter().skip(2).filter(|p| !p.made() && p.home.is_some_and(|q| (q.town, q.lot) == h)).take(12).count()) as f32;
        let mut want = (household * 1.6 - have).max(0.0);
        let shabby: Vec<(crate::body::wardrobe::Slot, u8)> = self.people[i].wear.items.iter().filter(|g| g.quality >= 4).map(|g| (g.slot(), g.quality)).collect();
        let (adult, male) = (self.people[i].adult(&self.clock), self.people[i].male);
        let Some(f) = self.lots.get_mut(&l) else { return };
        let mut bought: Vec<Stack> = vec![];
        let mut purse = self.people[i].coins * 0.45;
        for k in 0..f.stock.slots.len() {
            let Some(s) = &f.stock.slots[k] else { continue };
            let dear = self.towns[l.0 as usize].market.price(s.id) / s.def().value.max(0.01);
            let price = s.value() * dear.clamp(0.5, 3.0) * 1.2;
            if price > purse || bought.len() >= 5 {
                continue;
            }
            let n = match (&s.def().kind, &s.wear) {
                (What::Food { food, .. }, _) if want > 0.0 && *food > 0.03 => {
                    let n = ((want / food).ceil() as u16).clamp(1, 4).min(s.n).min((purse / price) as u16).max(1);
                    want -= n as f32 * food;
                    n
                }
                (_, Some(g)) if shabby.iter().any(|x| x.0 == g.slot() && x.1 > g.quality + 1) && (adult || g.def().for_minors()) && !matches!((g.def().sex, male), (crate::body::wardrobe::Sex::F, true) | (crate::body::wardrobe::Sex::M, false)) => 1,
                (What::Goods | What::Material, _) if self.rng.chance(0.04) => 1,
                _ => 0,
            };
            if n == 0 {
                continue;
            }
            let mut t = s.clone();
            t.n = n;
            purse -= price * n as f32;
            self.people[i].coins -= price * n as f32;
            f.coins += price * n as f32;
            f.took += price * n as f32;
            if f.stock.slots[k].as_ref().is_some_and(|s| s.n <= n) {
                f.stock.slots[k] = None;
            } else if let Some(s) = &mut f.stock.slots[k] {
                s.n -= n;
            }
            t.trade();
            bought.push(t);
        }
        if self.towns[l.0 as usize].treasury < 4000.0 {
            self.towns[l.0 as usize].treasury += bought.iter().map(|s| s.value() * s.n as f32).sum::<f32>() * 0.08;
        }
        let glad = !bought.is_empty();
        for s in bought {
            if let Some(g) = s.wear.clone() {
                if self.people[i].wear.items.iter().any(|w| w.slot() == g.slot() && w.quality > g.quality) {
                    self.people[i].wear.put(g);
                    continue;
                }
            }
            let left = match home.and_then(|h| self.lots.get_mut(&h)) {
                Some(f) => f.stock.add(s),
                None => Some(s),
            };
            if let Some(s) = left {
                let _ = self.people[i].bag.add(s);
            }
        }
        if glad {
            self.people[i].mood.joy = (self.people[i].mood.joy + 0.08).min(1.0);
        }
        // a word with whoever keeps the shop
        let keeper = self.present(l).find(|x| *x != id && self.lots[&l].staff.contains(x));
        if let Some(k) = keeper {
            self.meet(id, k, 0.15);
        }
    }

    fn stolen(&mut self, id: Id, e: &Errand) {
        let Some(l) = e.lot else { return };
        let i = id as usize;
        let sneak = self.people[i].skill(Skill::Stealth);
        let watch = self.present(l).filter(|x| *x != id).count() as f32;
        let law = self.towns[l.0 as usize].folk.iter().filter(|x| self.people[**x as usize].role.law()).count() as f32;
        // (whoever is in the till cannot look the other way, and does not go home at night)
        let fixed = 0.20 * self.always_there(l).len().min(2) as f32;
        let seen = self.rng.chance((0.18 + 0.25 * watch + 0.01 * law + fixed - 0.3 * sneak).clamp(0.02, 0.95));
        let owner = self.lots.get(&l).map_or(0, |f| f.owner);
        if let Some(f) = self.lots.get_mut(&l) {
            let n = (f.coins * self.rng.range(0.1, 0.4)).min(40.0);
            f.coins -= n;
            self.people[i].coins += n;
            let k = self.rng.below(f.stock.slots.len().max(1));
            let grown = self.people[i].adult(&self.clock);
            if let Some(s) = f.stock.slots.get_mut(k).filter(|s| grown || s.as_ref().is_some_and(|s| !matches!(s.def().kind, What::Weapon(_) | What::Ammo))).and_then(|s| s.take()) {
                // (what will not go into the pockets stays where it was)
                if let Some(s) = self.people[i].bag.add(Stack { owner, ..s }) {
                    let _ = f.stock.add(s);
                }
            }
        }
        self.people[i].practise(Skill::Stealth, 1.0);
        self.people[i].mood.shame = (self.people[i].mood.shame + 0.2).min(1.0);
        if seen {
            self.slighted(id, 0, "has been seen with a hand in somebody else's till");
            let there: Vec<Id> = self.present(l).filter(|x| *x != id).take(6).collect();
            let at = e.to;
            self.deed(Deed::Stole, id, owner, l.0, None, String::new());
            self.wrong(Deed::Stole, id, owner, -0.45, at, &there);
        } else if owner != 0 {
            let now = self.clock.t;
            if owner != id {
                // nobody saw. But they know it themselves
                self.guilt.push(super::post::Guilt { who: id, to: owner, when: now, act: Deed::Stole, what: "it was I who took the money out of your till, and what was on the shelf beside it".into() });
                let k = self.guilt.len().saturating_sub(240);
                self.guilt.drain(..k);
                self.minded.push_back(id);
            }
            self.people[owner as usize].remember(Memory { when: now, act: Deed::Stole, by: 0, to: owner, place: l.0, feel: -0.5, sure: 1.0, from: 0, note: "whoever it was knew the locks".into() });
        }
    }

    /// Someone with a needle and a steady hand, or somebody's grandmother.
    pub fn mend(&mut self, id: Id, by: Id, skill: f32) {
        let i = id as usize;
        if self.people[i].made() {
            // (there is nothing on it that a bandage would stay on)
            self.sits_with(id, by);
            return;
        }
        for d in [Dose::Tourniquet, Dose::Antiseptic, Dose::Suture, Dose::Suture, Dose::Bandage, Dose::Bandage, Dose::Splint, Dose::Antibiotic] {
            if skill > 0.3 || matches!(d, Dose::Bandage | Dose::Antiseptic) {
                self.people[i].body.treat(d, skill, None, None);
            }
        }
        if by != 0 {
            let fee = 6.0f32.min(self.people[i].coins);
            self.people[i].coins -= fee;
            // (whoever is somebody's has done it for them)
            if self.p(by).made() { self.paid_for(by, fee) } else { self.people[by as usize].coins += fee }
            let town = self.people[i].town;
            self.deed(Deed::Healed, by, id, town, None, String::new());
            self.people[by as usize].practise(Skill::Medicine, 1.0);
        }
    }

    // ------------------------------------------------------------- company

    /// Spend time with whoever is there.
    fn company(&mut self, id: Id, e: &Errand, hours: f32) {
        let mut who = vec![];
        if e.with != 0 && self.people[e.with as usize].alive() && (self.live.contains(&id) || e.lot.is_none() || self.errands[e.with as usize].as_ref().is_some_and(|o| o.lot == e.lot)) {
            who.push(e.with);
        }
        if let Some(l) = e.lot {
            let mut v: Vec<Id> = self.present(l).filter(|x| *x != id && *x != e.with).collect();
            self.rng.shuffle(&mut v);
            // friends first, then strangers
            v.sort_by(|a, b| self.fond(id, *b).total_cmp(&self.fond(id, *a)));
            who.extend(v.into_iter().take(1 + (hours > 0.8) as usize));
        }
        if who.is_empty() {
            // an evening alone is not company
            let p = &mut self.people[id as usize];
            p.need.company = (p.need.company - 0.35 * hours).max(0.0);
            return;
        }
        // (and an evening with nobody but one of those who were made is as much company as one makes of it: `beheld`)
        let lone = self.alone_among(id, &who);
        for w in who {
            self.meet(id, w, hours);
        }
        if lone > 0.0 {
            let p = &mut self.people[id as usize];
            p.need.company = (p.need.company - 0.35 * hours * lone).max(0.0);
        }
    }

    /// Two people, some hours, and everything that can come of it.
    pub fn meet(&mut self, a: Id, b: Id, hours: f32) -> Meeting {
        let mut out = Meeting::default();
        if a == b || a < 2 || b < 2 || !self.p(a).alive() || !self.p(b).alive() {
            return out;
        }
        let now = self.clock.t;
        let clock = self.clock;
        if self.p(a).made() && self.p(b).made() {
            // whose arm is that?
            let _ = self.give_back(a, b) || self.own_on_another(a, b) | self.own_on_another(b, a);
        }
        // (somebody they have known for years, and it is not she)
        self.sees_double(a, b);
        self.sees_double(b, a);
        if self.p(a).stand != 0.0 || self.p(b).stand != 0.0 {
            // (one of them has had to do with somebody who was made, and it comes up)
            self.of_one_mind(a, b, 0.03 * hours.min(2.0));
        }
        let (x, y) = (self.p_mut(a).pheno(), self.p_mut(b).pheno());
        let alike = 1.0 - ((x.temper.open - y.temper.open).abs() + (x.temper.extra - y.temper.extra).abs() * 0.7 + (x.temper.agree - y.temper.agree).abs()) / 5.5;
        let grown = self.p(a).adult(&clock) && self.p(b).adult(&clock);
        let may = grown && folk::drawn_to(self.p(a), self.p(b)) && folk::drawn_to(self.p(b), self.p(a)) && !folk::akin(self.p(a), self.p(b));
        let g = [self.rng.gauss() * 0.04, self.rng.gauss() * 0.04];
        for (k, (i, j, me, them)) in [(a, b, &x, &y), (b, a, &y, &x)].into_iter().enumerate() {
            let mut mood = self.p(j).mood;
            // (what gets out of one of those who were made goes by its make, and by whether one knows where to look: a nandroid's grief fills a
            // kitchen. Everybody else has a face)
            let through = self.gets_through(j, i);
            if self.p(j).made() && !self.p(i).made() {
                mood.sadness = mood.sadness.max(mood.grief);
            }
            // (and nobody grows fond of a coat stand for its having said good morning, nor of anything that makes the hair stand up on their neck)
            let (good, bad, chill) = self.takes_kindly(i, j);
            let p = self.p_mut(i);
            let sour = p.mood.anger * 0.10 * (1.0 + me.temper.aggro.max(0.0));
            let t = p.tie_mut(j, now);
            let d = (0.05 * (alike - 0.42) + 0.02 * them.temper.agree - 0.015 * them.temper.aggro.max(0.0) + 0.02 * mood.joy - sour * 0.4 + g[k]) * hours.min(2.0).sqrt() * (1.0 - t.like.abs() * 0.5);
            let d = d * if d > 0.0 { good } else { bad } - chill * hours.min(2.0).sqrt();
            t.like = (t.like + d).clamp(-1.0, 1.0);
            t.trust = (t.trust + d * 0.6 + 0.004).clamp(-1.0, 1.0);
            t.known = (t.known + 0.05 * hours.min(3.0) * (1.0 - t.known)).min(1.0);
            t.last = now;
            out.warm[k] = d;
            if t.kin == Kin::None && t.like > 0.45 && t.known > 0.4 {
                t.kin = Kin::Friend;
            } else if matches!(t.kin, Kin::None | Kin::Friend) && t.like < -0.45 {
                t.kin = Kin::Rival;
            }
            // moods are catching
            p.mood.joy += (mood.joy - p.mood.joy) * 0.12 * (1.0 + 0.4 * me.temper.empathy).max(0.2) * through;
            p.mood.fear += (mood.fear - p.mood.fear) * 0.10 * through;
            p.mood.sadness += (mood.sadness - p.mood.sadness) * 0.06 * (1.0 + me.temper.empathy).max(0.2) * through;
            p.mood.clamp();
        }
        // coughs travel with company
        for (i, j, im) in [(a, b, y.med.immune), (b, a, x.med.immune)] {
            if self.p(i).body.ill > 0.12 && self.p(i).body.illness != "blood poisoning" && self.p(j).body.ill == 0.0 && !self.p(j).made() {
                let name = self.p(i).body.illness.clone();
                if self.rng.chance(0.04 * hours.min(3.0) * (1.6 - im).max(0.2)) {
                    let q = self.p_mut(j);
                    q.body.ill = 0.15;
                    q.body.illness = name;
                }
            }
        }
        let (ta, tb) = (*self.p_mut(a).tie_mut(b, now), *self.p_mut(b).tie_mut(a, now));
        if may {
            self.warm_to(a, b, hours, &mut out);
        }
        if ta.like < -0.25 || tb.like < -0.25 {
            let heat = (x.temper.aggro.max(0.0) + y.temper.aggro.max(0.0)) * 0.08 + self.p(a).body.drunk * 0.15 + (self.p(a).mood.anger + self.p(b).mood.anger) * 0.1;
            if self.rng.chance(heat * (0.3 - ta.like.min(tb.like))) {
                out.quarrel = true;
                self.quarrel(a, b);
                return out;
            }
        }
        out.told = self.gossip(a, b).or_else(|| self.gossip(b, a));
        if grown && !(self.live.contains(&a) && self.live.contains(&b)) {
            self.talk_arms(a, b, hours);
            self.talk_shop(a, b, hours);
        }
        // where to find things is as good a present as any
        if !(self.live.contains(&a) && self.live.contains(&b)) && self.rng.chance(0.4) {
            out.tip = self.share(a, b).map(|t| (a, t)).or_else(|| self.share(b, a).map(|t| (b, t)));
        }
        out
    }

    /// Attraction grows out of liking, familiarity and looks, or it does not.
    fn warm_to(&mut self, a: Id, b: Id, hours: f32, out: &mut Meeting) {
        let now = self.clock.t;
        let mut both = [0.0f32; 2];
        for (k, (i, j)) in [(a, b), (b, a)].into_iter().enumerate() {
            let me = self.p_mut(i).pheno();
            let them = self.p_mut(j).pheno();
            // everyone's taste is their own, and stays so
            let taste = crate::rng::hash01(self.p(i).genome.dev, &[(them.eumelanin * 5.0) as i64, (them.height / 8.0) as i64, (them.temper.extra * 2.0) as i64]) - 0.45;
            let (taken, theirs) = (self.p(i).partner, self.p(j).partner);
            let faithful = if taken != 0 && taken != j { 0.5 + 0.35 * me.temper.self_control + 0.3 * me.temper.bond } else { 0.0 };
            let gap = (self.p(i).age(&self.clock) - self.p(j).age(&self.clock)).abs();
            let p = self.p_mut(i);
            let drunk = p.body.drunk;
            let t = p.tie_mut(j, now);
            let pull = 0.10 * taste + 0.09 * (t.like - 0.15) + 0.03 * me.temper.passion + 0.04 * drunk - (gap - 9.0).max(0.0) * 0.012 - faithful * 0.12 - if theirs != 0 && theirs != i { 0.05 } else { 0.0 };
            t.love = (t.love + pull * hours.min(2.0) * (1.0 - t.love * 0.6)).clamp(0.0, 1.0);
            both[k] = t.love;
            if t.love > 0.2 {
                let l = t.love;
                p.mood.love = (p.mood.love + 0.25 * l).min(1.0);
            }
        }
        let free = self.p(a).partner == 0 && self.p(b).partner == 0;
        let low = both[0].min(both[1]);
        if low > 0.45 {
            out.kiss = true;
            if free {
                for (i, j) in [(a, b), (b, a)] {
                    let t = self.p_mut(i).tie_mut(j, now);
                    if !matches!(t.kin, Kin::Spouse) {
                        t.kin = Kin::Sweetheart;
                    }
                }
            }
        }
        let known = self.p(a).tie(b).map_or(0.0, |t| t.known);
        if free && low > 0.72 && known > 0.62 && self.rng.chance(0.012) {
            out.engaged = true;
            self.wed(a, b);
        } else if free && both[0].max(both[1]) > 0.6 && low < 0.12 && self.rng.chance(0.08) {
            // somebody had to say it
            let (i, j) = if both[0] > both[1] { (a, b) } else { (b, a) };
            let place = self.p(i).town;
            let p = self.p_mut(i);
            p.mood.sadness = (p.mood.sadness + 0.4).min(1.0);
            p.tie_mut(j, now).love *= 0.4;
            p.remember(Memory { when: now, act: Deed::Refused, by: j, to: i, place, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
        }
    }

    pub fn wed(&mut self, a: Id, b: Id) {
        // nobody marries but two grown people who both want it
        if !(self.p(a).adult(&self.clock) && self.p(b).adult(&self.clock)) || self.p(a).made() || self.p(b).made() {
            return;
        }
        let now = self.clock.t;
        let town = self.p(a).town;
        for (i, j) in [(a, b), (b, a)] {
            let p = self.p_mut(i);
            p.partner = j;
            p.mood.joy = 1.0;
            p.mood.love = 1.0;
            p.tie_mut(j, now).kin = Kin::Spouse;
        }
        // the smaller household moves in with the larger bed, where there is one
        let roomy = |s: &Society, i: Id| s.p(i).home.map(|h| (h, s.spot((h.town, h.lot), h.spot).map_or(1, |q| if let SpotKind::Bed(n) = q.what { n } else { 1 })));
        let home = match (roomy(self, a), roomy(self, b)) { (Some(x), Some(y)) => if x.1 >= y.1 { Some(x.0) } else { Some(y.0) }, (x, y) => x.or(y).map(|x| x.0) };
        for i in [a, b] {
            // (nobody sleeps in one town and is of another. Whoever plays can live anywhere)
            if i == PLAYER || home.is_none_or(|h| h.town == self.p(i).town) {
                self.p_mut(i).home = home;
            }
        }
        self.towns[town as usize].wed += 1;
        self.deed(Deed::Wed, a, b, town, None, String::new());
    }

    pub fn part(&mut self, a: Id, b: Id) {
        let now = self.clock.t;
        let town = self.p(a).town;
        for (i, j) in [(a, b), (b, a)] {
            let p = self.p_mut(i);
            p.partner = 0;
            p.mood.sadness = (p.mood.sadness + 0.35).min(1.0);
            let t = p.tie_mut(j, now);
            t.kin = Kin::Ex;
            t.love *= 0.3;
        }
        self.deed(Deed::Parted, a, b, town, None, String::new());
    }

    fn quarrel(&mut self, a: Id, b: Id) {
        let town = self.p(a).town;
        let now = self.clock.t;
        let x = self.p_mut(a).pheno();
        let heat = x.temper.aggro + self.p(a).mood.anger + self.p(a).body.drunk - x.temper.self_control * 0.8;
        if self.p(a).partner == b && self.p(a).tie(b).is_some_and(|t| t.like < -0.35) && self.rng.chance(0.25) {
            self.part(a, b);
            return;
        }
        let blows = heat > 0.55 && !self.p(a).prone() && self.p(a).adult(&self.clock) && self.p(b).adult(&self.clock) && self.rng.chance(0.4) && self.may_strike(a, b);
        for i in [a, b] {
            self.p_mut(i).mood.anger = (self.p(i).mood.anger + 0.3).min(1.0);
        }
        if blows {
            use super::med::Part;
            let part = [Part::Head, Part::Chest, Part::Belly, Part::UpArmL][self.rng.below(4)];
            // most of them have only their fists. (In sight, whoever means it reaches for it themselves)
            let arm = if self.live.contains(&a) || self.live.contains(&b) { None } else { self.drawn_in_anger(a) };
            let (act, note, dead) = match &arm {
                Some((w, q)) => (if w.how == How::Shock { Deed::Shocked } else if w.flies { Deed::Shot } else { Deed::Hit }, q.class.name(), self.cut_down(a, b, w, q, part)),
                None => {
                    let force = 9.0 + 10.0 * self.p(a).muscle;
                    let hit = self.people[b as usize].hurt(part, How::Blunt, force, 0.0, &mut self.rng);
                    (Deed::Hit, "", hit.killed.then_some(if self.p(b).made() { super::spark::ended(How::Blunt) } else { "a blow to the head" }))
                }
            };
            let made = self.p(b).made();
            if made {
                self.people[b as usize].bears_it(a, if act == Deed::Shocked { How::Shock } else { How::Blunt }, 0.35);
                self.gather_up(b);
            }
            self.deed(act, a, b, town, None, note.to_string());
            let (lot, at) = (self.errands[a as usize].as_ref().and_then(|e| e.lot), self.p(b).at);
            let there: Vec<Id> = lot.map(|l| self.present(l).filter(|x| *x != a && *x != b).take(8).collect()).unwrap_or_default();
            match dead.filter(|_| !self.p(b).fate.deathless) {
                Some(of) => self.die_before(b, of, a, &there),
                None if made => { self.wrong_iron(act, a, b, act != Deed::Hit, at, &there); }
                None => { self.wrong(act, a, b, if act == Deed::Hit { -0.5 } else { act.weigh().0 }, at, &there); }
            }
        } else {
            for (i, j) in [(a, b), (b, a)] {
                let p = self.p_mut(i);
                let t = p.tie_mut(j, now);
                t.like = (t.like - 0.12).max(-1.0);
                p.remember(Memory { when: now, act: Deed::Insult, by: j, to: i, place: town, feel: -0.35, sure: 1.0, from: 0, note: String::new() });
                let n = self.name(j);
                self.slighted(i, j, &format!("has had words with {n}, in front of people"));
                self.minded.push_back(i);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn quarrel_for_test(&mut self, a: Id, b: Id) {
        self.quarrel(a, b);
    }

    /// Tell them something they have not heard. This is how the world gets its stories.
    pub fn gossip(&mut self, a: Id, b: Id) -> Option<Memory2> {
        let now = self.clock.t;
        let (pa, pb) = (self.p(a), self.p(b));
        let trust = pa.tie(b).map_or(0.0, |t| t.trust);
        let mut best: Option<(f32, usize)> = None;
        for (i, m) in pa.memory.iter().enumerate() {
            let (feel, tell) = m.act.weigh();
            // not to their face, and not one's own shame
            if m.by == b || tell < 0.2 || m.sure < 0.12 || (m.by == a && feel < -0.1) || (m.act == Deed::Confided && trust < 0.6) {
                continue;
            }
            if pb.memory.iter().any(|o| o.act == m.act && o.by == m.by && o.to == m.to && (o.when - m.when).abs() < 90.0) {
                continue;
            }
            let about = pb.tie(m.by).is_some() as u8 as f32 * 0.25 + pb.tie(m.to).is_some() as u8 as f32 * 0.25;
            let s = m.vivid(now) + tell * 0.3 + about;
            if best.is_none_or(|b| s > b.0) {
                best = Some((s, i));
            }
        }
        let (s, i) = best?;
        if s < 0.25 {
            return None;
        }
        let m = self.p(a).memory[i].clone();
        let told = Memory { sure: m.sure * 0.84, from: a, feel: m.feel * 0.6, ..m.clone() };
        self.hear(b, &told, a);
        Some(Memory2 { act: m.act, by: m.by, to: m.to, place: m.place, when: m.when, sure: m.sure })
    }

    /// Take in a story and think the worse or better of those in it.
    pub fn hear(&mut self, who: Id, m: &Memory, from: Id) {
        let now = self.clock.t;
        let trust = self.p(who).tie(from).map_or(0.3, |t| 0.5 + 0.5 * t.trust);
        let care = self.p(who).tie(m.to).map_or(0.0, |t| t.like);
        let (feel, _) = m.act.weigh();
        // (what is done to one of those who were made is done to somebody, or to something: that is for whoever hears of it to say)
        let much = self.minds_for(who, m.to);
        if m.by != 0 && m.by != who {
            let d = feel * m.sure * trust * (0.16 + 0.5 * care) * if care < -0.2 { -0.4 } else { 1.0 } * much;
            let t = self.p_mut(who).tie_mut(m.by, now);
            t.like = (t.like + d).clamp(-1.0, 1.0);
            if matches!(m.act, Deed::Killed | Deed::Shot | Deed::Shocked | Deed::Hit | Deed::Menaced) {
                t.fear = (t.fear + 0.25 * m.sure * much).min(1.0);
            }
        }
        let p = self.p_mut(who);
        match m.act {
            Deed::Machine | Deed::Vanished | Deed::Snatched | Deed::Unmasked => {
                p.mood.fear = (p.mood.fear + 0.35 * m.sure).min(1.0);
                p.need.safety = (p.need.safety - 0.15 * m.sure).max(0.0);
            }
            Deed::Beast => p.mood.fear = (p.mood.fear + if m.to != 0 { 0.18 } else { 0.08 } * m.sure).min(1.0),
            Deed::Died | Deed::Killed if care > 0.3 => p.mood.grief = (p.mood.grief + care * 0.7).min(1.0),
            Deed::Wed | Deed::Born if care > 0.2 => p.mood.joy = (p.mood.joy + 0.2).min(1.0),
            // (whoever was made hears of it, and looks at their own hands)
            Deed::Copied if p.made() => p.need.safety = (p.need.safety - 0.08 * m.sure).max(0.0),
            _ => {}
        }
        p.remember(Memory { feel: m.feel * much, ..m.clone() });
        self.thinks_of_them(who, m);
    }

    /// Something happened. Those it happened to know; those who were there saw.
    pub fn deed(&mut self, act: Deed, by: Id, to: Id, town: u16, at: Option<(u16, u16)>, note: String) {
        let now = self.clock.t;
        let (feel, tell) = act.weigh();
        let m = Memory { when: now, act, by, to, place: town, feel, sure: 1.0, from: 0, note: note.clone() };
        let there: Vec<Id> = at.map(|l| self.present(l).filter(|i| *i != by && *i != to).collect()).unwrap_or_default();
        for i in [by, to] {
            if i > 1 && self.p(i).alive() {
                let f = if i == by { feel * 0.4 } else { feel };
                self.p_mut(i).remember(Memory { feel: f, ..m.clone() });
            }
        }
        if to > PLAYER && self.p(to).alive() {
            self.thinks_of_them(to, &m);
        }
        self.has_done_that(&m);
        // what the player has done to somebody stands between them with all that has been said
        if let Some(l) = (by == PLAYER && to > PLAYER).then(|| super::say::to_face(self, &m)).flatten() {
            self.p_mut(to).keep_word(now, Voice::Deed, l);
        }
        if to > 1 && by != 0 && by != to {
            let t = self.p_mut(to).tie_mut(by, now);
            t.like = (t.like + feel * 0.5).clamp(-1.0, 1.0);
            t.trust = (t.trust + feel * 0.4).clamp(-1.0, 1.0);
            if feel < -0.4 {
                t.fear = (t.fear + 0.3).min(1.0);
            }
        }
        for i in there {
            self.hear(i, &m, by);
        }
        if tell >= 0.45 {
            let text = self.tell(&m);
            let n = News { t: now, town, act, by, to, text };
            let v = &mut self.towns[town as usize].news;
            v.push(n.clone());
            if v.len() > 60 {
                v.remove(0);
            }
            self.notable.push(n);
        }
    }

    pub fn name(&self, id: Id) -> String {
        match id { 0 => "someone".into(), _ => self.p(id).name() }
    }
    /// A memory as a sentence.
    pub fn tell(&self, m: &Memory) -> String {
        self.tell_as(m, 0)
    }
    /// As one of them would put it, who may have been there, and may not have the word for what it was done with.
    pub fn tell_as(&self, m: &Memory, who: Id) -> String {
        self.told(m, who, ["I", "me"])
    }
    /// `who` tells it, or is told it; and what they are called in it, doing and done to.
    pub fn told(&self, m: &Memory, who: Id, [i, me]: [&str; 2]) -> String {
        let place = &self.land.history.places[m.place as usize].name;
        let (a, b) = (self.name(m.by), self.name(m.to));
        let one = |id: Id, w: &str| if id != 0 && id == who { w.to_string() } else { self.name(id) };
        let (x, y) = (one(m.by, i), one(m.to, me));
        // (two who do something together, and whoever tells it comes last)
        let both = |p: Id, q: Id| if who != 0 && who == p { format!("{} and {i}", self.name(q)) } else { format!("{} and {}", self.name(p), one(q, i)) };
        if let Some(l) = super::say::with_kind(self, who, &m.note).and_then(|k| super::say::did(m, &x, &y, &k)) {
            return format!("{l} in {place}");
        }
        let t = match m.act {
            Deed::Born => format!("{} have had a child, {}", both(m.by, self.p(m.by).partner), if m.to != 0 { self.p(m.to).given.clone() } else { "not yet named".into() }),
            Deed::Wed => format!("{} were married in {place}", both(m.by, m.to)),
            Deed::Parted => format!("{} have parted", both(m.by, m.to)),
            Deed::Died if m.to == 0 && !m.note.is_empty() => format!("{} died in {place}", m.note),
            Deed::Died => format!("{b} died in {place}{}", if m.note.is_empty() { String::new() } else { format!(" of {}", m.note) }),
            Deed::Killed if m.by == 0 => format!("{b} was killed in {place}"),
            Deed::Vanished => format!("{b} went out one night near {place} and has not been seen since"),
            // (whoever was made is weighed, and let fall: `beheld`)
            Deed::Machine if m.note == super::beheld::LET_FALL => format!("a machine picked {y} up in {place}, and weighed {0}, and let {0} fall", if who != 0 && who == m.to { me } else { self.p(m.to).spoken_of()[1] }),
            Deed::Machine => format!("the machines came to {place} and took {b}"),
            // (nobody knows what to call them. Whoever it was that had her by the hand had a name, and it was not his)
            Deed::Snatched if m.by == 0 || self.p(m.by).bare_faced() => format!("something came to {place} in the night and took {y} away"),
            Deed::Snatched => format!("a stranger took {y} by the hand in {place}, and what went off with {} over the hill was no man", if who != 0 && who == m.to { me } else { self.p(m.to).spoken_of()[1] }),
            Deed::Watched => format!("something was out behind the last houses of {place} in the dark, and looked in{}", if m.note.is_empty() { String::new() } else { format!(": {}", m.note) }),
            Deed::Unmasked => format!("there was one among them in {place} with somebody else's face on"),
            Deed::Beast if m.to == 0 => format!("there is {} about near {place}", super::item::some(1, &m.note)),
            Deed::Beast => format!("{} was set upon by {} near {place}", one(m.to, i), super::item::some(1, &m.note)),
            Deed::Stole if !m.note.is_empty() && super::whose::gone_off(m, &x, &y, place).is_some() => super::whose::gone_off(m, &x, &y, place).unwrap_or_default(),
            Deed::Stole => format!("{x} was caught stealing from {y} in {place}"),
            Deed::Found => format!("{x} found {}", m.note),
            Deed::Arrested => format!("{} was arrested in {place}", one(m.to, i)),
            Deed::Fired => format!("{x} let {y} go in {place}, for one of those who were made"),
            Deed::Nightmare if !m.note.is_empty() => format!("{x} dreamt of {}", super::say::with_kind(self, who, &m.note).unwrap_or(m.note.clone())),
            Deed::Built => format!("{} has been finished in {place}", m.note),
            Deed::Seized if self.p(m.to).made() => format!("{x} held {y} captive in {place}"),
            Deed::Crowded => format!("{x} would not leave {y} be, and in the middle of {place}"),
            Deed::Exposed => format!("{x} was seen about {place} in {}", if m.note.is_empty() { "a state" } else { &m.note }),
            Deed::Posed => format!("{x} went about {place} in somebody else's uniform"),
            Deed::Wonder => m.note.clone(),
            Deed::Explored => format!("{a} came back to {place} with news of {}", m.note),
            Deed::Unlimbed => format!("{x} took {} off {y} in {place}", if m.note.is_empty() { "a limb".into() } else { format!("the {}", m.note) }),
            Deed::Stilled => format!("{x} switched {y} off in {place}, and {y} did not want to be"),
            Deed::Balked => format!("{x} was told by {y} to {}, in {place}, and said no", if m.note.is_empty() { "do something" } else { &m.note }),
            Deed::Copied if m.note == "moved" => format!("{x} had {y} moved into a new head in {place}"),
            Deed::Copied if m.by == 0 => format!("{y} was made a second time in {place}"),
            Deed::Copied => format!("{x} had {y} made a second time in {place}"),
            // (whoever has been in there says it otherwise than whoever has only heard of it)
            Deed::Hung if m.by == 0 => format!("{y} hung on the Line in {place}{}", if m.note.is_empty() { String::new() } else { format!(" for {}", m.note) }),
            Deed::Hung => format!("{x} took {y} to the scrap works in {place}"),
            Deed::Fetched => format!("{x} fetched {y} back from the scrap works in {place}"),
            Deed::Relished => format!("{x} took their time over {y}{} in {place}, and liked it", if m.note.is_empty() { String::new() } else { format!(" at {}", m.note) }),
            Deed::Escaped if m.note == "the Line" => format!("{x} got away out of the scrap works in {place}"),
            Deed::Unmade if crate::droid::pressed::How::ALL.iter().any(|h| h.done() == m.note) => if m.by == 0 { format!("{y} was {} in {place}", m.note) } else { format!("{x} had {y} {} in {place}", m.note) },
            Deed::Unmade if m.by == 0 => format!("{y} was taken to pieces in {place}"),
            Deed::Unmade => format!("{x} had {y} taken to pieces in {place}"),
            Deed::Worn => format!("{x} was going about {place} with a {} on that had been somebody else's: {y} knew it", if m.note.is_empty() { "limb" } else { &m.note }),
            _ => format!("{x} {} {y} in {place}", m.act.verb()),
        };
        // (and wherever else they come into it by name)
        let n = if who != 0 { self.name(who) } else { String::new() };
        if n.is_empty() || !t.contains(&n) {
            return t;
        }
        let first = if t.starts_with(&n) { i } else { me };
        t.replacen(&n, first, 1).replace(&n, if i == "I" { "myself" } else { "yourself" })
    }

    // ------------------------------------------------------------- the wider world

    /// The likeliest unexplored ground: near what is known, off the beaten track,
    /// downwind of anything that proved worthwhile.
    pub fn frontier(&mut self, id: Id) -> Option<((i32, i32), f32)> {
        let at = self.people[id as usize].at;
        let (cx, cz) = {
            let s = &self.land.history.places[self.people[id as usize].town as usize];
            (s.x >> 5, s.z >> 5)
        };
        let bold = 1.0 + self.people[id as usize].pheno().temper.novelty.clamp(-0.8, 2.0) * 0.4;
        let mut best: Option<(f32, (i32, i32))> = None;
        for _ in 0..60 {
            let a = self.rng.f32() * std::f32::consts::TAU;
            let d = self.rng.range(6.0, 34.0) * bold;
            let c = (cx + (a.cos() * d) as i32, cz + (a.sin() * d) as i32);
            if !self.land.map.holds(c) {
                continue;
            }
            let i = self.land.map.ix(c.0, c.1);
            if self.land.map.h[i] <= 62.5 {
                continue;
            }
            let fresh = !self.known.contains(&c) as u8 as f32;
            let score = fresh * 1.2 + self.trail[i] * 0.8 + self.land.map.rough[i] * 0.3 - d * 0.02 + self.rng.f32() * 0.4;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, c));
            }
        }
        let c = best?.1;
        let d = ((c.0 * 32 + 16) as f32 - at[0]).hypot((c.1 * 32 + 16) as f32 - at[2]);
        Some((c, d))
    }

    /// Somebody who was asked to go and see has been, and seen.
    fn explored(&mut self, id: Id, e: &Errand) {
        let c = ((e.to[0] as i32) >> 5, (e.to[2] as i32) >> 5);
        self.look_over(id, c);
    }

    /// The neighbour worth the walk.
    fn trade_partner(&mut self, town: u16) -> Option<u16> {
        let v: Vec<u16> = self.neighbours(town as usize).into_iter().filter(|t| self.towns[*t as usize].folk.len() > 4 && self.between(town, *t) > -0.4).collect();
        (!v.is_empty()).then(|| *self.rng.pick(&v))
    }

    fn traded(&mut self, id: Id, e: &Errand) {
        let Some((there, _)) = e.lot else { return };
        let home = self.people[id as usize].town;
        if there == home {
            return;
        }
        self.peddle(id, there);
        // whatever is dearest there and cheapest here crosses the hills
        let mut v: Vec<(f32, u16)> = self.towns[home as usize].market.goods.iter().filter(|(_, g)| g.stock > 8.0).map(|(i, g)| (self.towns[there as usize].market.price(*i) / g.price.max(0.01), *i)).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut profit = 0.0;
        for (_, i) in v.into_iter().take(4).filter(|x| x.0 > 1.05) {
            let n = (self.towns[home as usize].market.goods[&i].stock * 0.3).floor().min(24.0);
            let cost = self.towns[home as usize].market.buy(i, n).unwrap_or(0.0);
            profit += self.towns[there as usize].market.sell(i, n) - cost * 0.6;
        }
        let p = &mut self.people[id as usize];
        p.coins = (p.coins + profit.clamp(-20.0, 160.0)).max(0.0);
        p.practise(Skill::Trade, 5.0);
        // and so does what they heard on the road
        let (tin, folk): (Vec<Id>, Vec<Id>) = self.towns[there as usize].folk.iter().copied().partition(|i| self.p(*i).made());
        for _ in 0..3 {
            if folk.is_empty() {
                break;
            }
            let w = *self.rng.pick(&folk);
            self.meet(id, w, 0.4);
            let _ = self.gossip(w, id);
        }
        // (and as often as it would be one of those who were made it is one of them besides: with their dice, which a trader who was made
        // has in hand already)
        if let Some(one) = tin.first().copied().map(|i| if self.p(id).made() { 0 } else { i }) {
            self.other_dice(one);
            if self.rng.chance(3.0 * tin.len() as f32 / (tin.len() + folk.len()) as f32) {
                let w = *self.rng.pick(&tin);
                self.meet(id, w, 0.4);
                let _ = self.gossip(w, id);
            }
            self.other_dice(one);
        }
        // the walk back
        self.people[id as usize].at = self.middle(home);
    }

    // ------------------------------------------------------------- the turning of days

    fn midnight(&mut self) {
        let more = self.land.map.set.plenty - 1.0;
        self.towns.iter_mut().for_each(|t| t.market.extra = more);
        for i in 0..self.nests.len() { self.it_cools_down(i, 1.0); }
        let year = self.clock.year_days() as f32;
        for t in &mut self.trail {
            *t *= 0.96;
        }
        if !self.aging || self.oldest > 0.0 {
            // time passes, but not for them: birthdays move along with the calendar
            let c = self.clock;
            for p in self.people.iter_mut().filter(|p| p.died.is_none()) {
                if !self.aging || c.age(p.born) >= self.oldest {
                    p.born += DAY;
                }
            }
        }
        self.never_heard_of();
        // whoever is due has the child, wherever they are: also those somebody is looking at, and whoever plays, who is on no town's list
        let due: Vec<(Id, Id)> = self.people.iter().filter(|p| p.alive()).filter_map(|p| p.expecting.filter(|e| self.clock.t >= e.0).map(|e| (p.id, e.1))).collect();
        for (mother, father) in due {
            let k = self.birth(mother, father);
            if [mother, father].contains(&PLAYER) {
                let (what, name) = (if self.p(k).male { "son" } else { "daughter" }, self.p(k).given.clone());
                self.cries.push((u16::MAX, format!("You have a {what}. {} name is {name}.", if self.p(k).male { "His" } else { "Her" })));
            }
        }
        for ti in 0..self.towns.len() {
            if self.towns[ti].folk.is_empty() {
                continue;
            }
            self.towns[ti].market.settle();
            self.towns[ti].alarm *= 0.72;
            self.overnight_law(ti);
            self.tax(ti);
            let folk = self.towns[ti].folk.clone();
            for id in folk {
                // (one that has walked off behind somebody is missed, wherever it is by now)
                self.missed(id);
                self.sleeps_on_it(id);
                if self.live.contains(&id) || !self.p(id).alive() {
                    continue;
                }
                self.overnight(id, year);
            }
            self.heads_by_night(ti);
            self.vacancies(ti);
            self.who_works_here(ti);
            self.among_them(ti);
            self.see_to_arms(ti);
            // (in a city that nobody has found nobody sets out to find anything, and nothing is built: it is all there)
            let kept = self.land.history.places[ti].kept();
            if !kept {
                self.itchy_feet(ti);
                self.ventures(ti);
            }
            self.keep_hours(ti as u16);
            self.carts(ti);
            // (a road goes both ways: that is for when somebody has come)
            if self.heard_of(ti as u16) {
                self.roads(ti);
            }
            if !kept {
                self.moot.push_back(ti as u16);
            }
            self.gardens(ti as u16);
            if (self.today + ti as i64) % 2 == 0 {
                self.pin_up(ti as u16);
            }
        }
        if self.today % 3 == 0 {
            self.culled.retain(|_, n| { *n -= 1; *n > 0 });
        }
        for ti in 0..self.towns.len() {
            self.parts_overnight(ti);
        }
        self.gather_the_fallen();
        let land = self.land.clone();
        self.wild.pass(&land.map, &self.clock);
        self.settle_estates();
        self.woods_come_back();
        self.carts_home();
        self.keep_shop();
        self.share_out();
        self.levy();
        self.raids();
        self.fade();
        self.drift();
        self.go_forth();
    }

    fn overnight(&mut self, id: Id, year: f32) {
        let i = id as usize;
        if self.people[i].made() {
            self.other_dice(id);
            self.night_of(id);
            self.day_with(id);
            self.nights_with_the_law(id);
            // (what it has noticed of those it lives with; and what whoever sleeps next door has noticed of it: `mindful`, `tread`)
            self.minds_its_people(id);
            self.through_the_wall(id);
            self.other_dice(id);
            return;
        }
        let now = self.clock.t;
        let age = self.people[i].age(&self.clock);
        let ph = self.people[i].pheno();
        // old age is a hazard, not an appointment
        if self.aging && self.oldest <= 0.0 {
            let span = 71.0 + 7.0 * ph.med.lifespan;
            let yearly = 0.0015 + (0.105 * (age - span)).exp() * 0.16 + self.people[i].body.ill * 0.25;
            if self.rng.chance((yearly / year).min(0.5)) {
                let how = if self.people[i].body.ill > 0.3 { self.people[i].body.illness.clone() } else if age > 58.0 { "old age".into() } else { "a weak heart".into() };
                self.drop_errand(id);
                self.die(id, &how, 0);
                return;
            }
        }
        // winter fevers
        let damp = if self.clock.season() > 2.5 { 2.2 } else { 1.0 };
        if self.people[i].body.ill == 0.0 && self.rng.chance(0.0016 * damp * (1.7 - ph.med.immune).max(0.2)) {
            let name = *self.rng.pick(&["winter fever", "the red cough", "the shakes", "marsh lung", "grey throat"]);
            let p = &mut self.people[i];
            p.body.ill = self.rng.range(0.12, 0.4);
            p.body.illness = name.into();
        } else if self.people[i].body.ill > 0.0 {
            let p = &mut self.people[i];
            // it gets worse before it gets better
            let turn = self.rng.normal(0.02, 0.09) - 0.05 * ph.med.immune;
            p.body.ill = (p.body.ill + turn).clamp(0.0, 1.0);
            if p.body.ill <= 0.02 {
                p.body.ill = 0.0;
                p.body.illness.clear();
            }
            if p.body.ill >= 0.97 {
                let how = p.body.illness.clone();
                self.drop_errand(id);
                self.die(id, &how, 0);
                return;
            }
        }
        self.bad_night(id);
        self.about_the_noise(id);
        // a first day of work
        if age >= 18.0 && self.people[i].role == Role::Child {
            self.people[i].role = Role::None;
        }
        // hair greys, waists thicken, muscles follow the work
        let hard = matches!(self.people[i].role, Role::Smith | Role::Miner | Role::Mason | Role::Woodcutter | Role::Labourer | Role::Builder | Role::Farmer | Role::Soldier | Role::Gladiator);
        let p = &mut self.people[i];
        let want = (0.15 + 0.5 * ph.muscle + if hard { 0.18 } else { 0.0 } - (age - 58.0).max(0.0) * 0.008).clamp(0.05, 0.95);
        p.muscle += (want - p.muscle) * 0.04;
        // (somebody who eats well puts on weight, and it stays about where it is in the family)
        let own = 0.10 + 0.5 * ph.fat_set + (age - 35.0).clamp(0.0, 30.0) * 0.003;
        p.fat = (p.fat + (p.need.food - 0.45) * 0.004 * ph.med.metab.recip() + (own - p.fat) * 0.012).clamp(0.01, 0.95);
        // clothes wear out
        for g in &mut p.wear.items {
            if self.rng.chance(if hard { 0.02 } else { 0.010 }) {
                g.quality = (g.quality + 1).min(5);
            }
        }
        // a debt to the law, if one of the watch who knows of it has run into them
        if self.people[i].wanted > 5.0 && self.rng.chance(0.25) {
            let town = self.people[i].town;
            let guard = self.towns[town as usize].folk.iter().copied().filter(|g| self.people[*g as usize].role.law() && *g != id).find(|g| self.holds_against(*g, id) > 5.0);
            if let Some(g) = guard {
                let fine = self.people[i].wanted.min(self.people[i].coins);
                self.people[i].coins -= fine;
                self.towns[town as usize].treasury += fine;
                self.settle_up(id);
                self.people[i].mood.shame = 0.6;
                self.deed(Deed::Arrested, g, id, town, None, String::new());
            }
        }
        // two who are content together
        let q = &self.people[i];
        if !q.male && q.expecting.is_none() && q.partner > 1 && (19.0..45.0).contains(&age) && q.children.len() < 6 && q.role != Role::Stock {
            let f = &self.people[q.partner as usize];
            if f.male && f.alive() && f.adult(&self.clock) && f.town == q.town && f.role != Role::Stock {
                let young = q.children.iter().map(|c| self.people[*c as usize].age(&self.clock)).fold(99.0, f32::min);
                let warm = q.tie(f.id).map_or(0.0, |t| t.like + t.love).clamp(0.0, 1.6);
                let roomy = 1.0 / (1.0 + q.children.len() as f32 * 0.7);
                let fert = (1.0 - ((age - 27.0) / 19.0).powi(2)).max(0.0);
                if young > 1.4 && self.rng.chance(0.50 / year * warm * roomy * fert) {
                    let due = now + DAY * self.clock.month as f64 * 9.0;
                    let father = f.id;
                    self.people[i].expecting = Some((due, father));
                    self.people[i].mood.joy = (self.people[i].mood.joy + 0.3).min(1.0);
                }
            }
        }
    }

    /// Nine months on, a new person with two people's genes and nobody's memories.
    pub fn birth(&mut self, mother: Id, father: Id) -> Id {
        let now = self.clock.t;
        let (mo, fa) = (mother as usize, father as usize);
        self.people[mo].expecting = None;
        let g = Genome::cross(&HUMAN, &self.people[mo].genome, &self.people[fa].genome, &mut self.rng);
        let c = if self.rng.chance(0.5) { self.people[mo].culture } else { self.people[fa].culture };
        let fam = self.people[fa].family.clone();
        // nobody is born to the machines: with the mother in their pens it is a child of the place where she is missed
        let held = self.people[mo].role == Role::Stock;
        let (town, home) = if held {
            self.missed_in(mother).unwrap_or((self.people[fa].town, self.people[fa].home))
        } else {
            // (under the roof of the one who has one there; and whoever plays may not be of any town yet)
            let here = self.people[mo].town;
            let home = self.people[mo].home.or(self.people[fa].home.filter(|h| mother == PLAYER || h.town == here));
            (if mother == PLAYER { home.map_or(self.people[fa].town, |h| h.town) } else { here }, home)
        };
        let mut k = folk::newborn(g, c, &fam, now, town, &mut self.rng);
        if self.people[mo].elder {
            (k.elder, k.given) = (true, crate::civ::names::elder(k.male, &mut self.rng).to_string());
        }
        let id = self.people.len() as Id;
        let taken: Vec<String> = self.people[mo].children.iter().map(|b| self.p(*b).given.clone()).collect();
        k.given = crate::civ::names::unlike(k.culture, k.male, &k.given, &taken);
        k.id = id;
        k.home = home;
        k.mother = mother;
        k.father = father;
        k.role = Role::Child;
        k.at = if held { home.map_or_else(|| self.middle(town), |h| self.entry((h.town, h.lot))) } else { self.people[mo].at };
        let ph = k.pheno();
        k.tags = folk::persona(&ph.temper, &mut self.rng);
        k.tags.retain(|t| t != "romantic" && t != "vain");
        // (what it does with its hair it has seen at home, and how round it is it has from both of them)
        k.hair = crate::body::hair::HairStyle::after(&self.people[mo].hair, &self.people[fa].hair, k.male, &mut self.rng);
        k.fat = 0.10 + 0.25 * ph.fat_set;
        k.muscle = 0.10 + 0.20 * ph.muscle;
        k.fate = self.decree;
        k.wear = if k.elder { crate::body::wardrobe::elder(k.male, false, &k.family, 0.3, 0.2, &mut self.rng) } else { crate::body::wardrobe::dress(k.male, false, &[(folk::CULTURE_TAG[c as usize], 1.0)], 0.5, 0.2, 0.4, &mut self.rng) };
        let brothers: Vec<Id> = self.people[mo].children.clone();
        for (who, kin, back) in [(mother, Kin::Parent, Kin::Child), (father, Kin::Parent, Kin::Child)].into_iter().chain(brothers.into_iter().map(|b| (b, Kin::Sibling, Kin::Sibling))) {
            k.ties.push(Tie { like: 0.7, trust: 0.9, known: 0.8, kin, ..Tie::new(who, now) });
            if self.people[who as usize].alive() {
                let t = self.people[who as usize].tie_mut(id, now);
                (t.like, t.trust, t.known, t.kin) = (0.8, 0.8, 0.8, back);
            }
        }
        self.people.push(k);
        self.errands.push(None);
        self.thoughts.push(None);
        for i in [mo, fa] {
            self.people[i].children.push(id);
            self.people[i].mood.joy = 1.0;
        }
        self.towns[town as usize].folk.push(id);
        self.towns[town as usize].born += 1;
        self.deed(Deed::Born, mother, id, town, None, String::new());
        self.next(id);
        id
    }

    /// The end of someone, and what it does to the rest.
    pub fn die(&mut self, id: Id, cause: &str, by: Id) {
        self.die_before(id, cause, by, &[]);
    }
    /// The same, with people looking on. Who did it is known to them and to nobody else.
    pub fn die_before(&mut self, id: Id, cause: &str, by: Id, seen: &[Id]) {
        let i = id as usize;
        if !self.people[i].alive() || self.people[i].fate.deathless {
            return;
        }
        let now = self.clock.t;
        let town = self.people[i].town;
        self.drop_errand(id);
        let p = &mut self.people[i];
        p.died = Some(now);
        p.cause = cause.to_string();
        p.doing = Doing::Dead;
        p.expecting = None;
        let ties: Vec<Tie> = p.ties.clone();
        let (partner, kids, coins, boss) = (p.partner, p.children.clone(), p.coins, p.post);
        p.coins = 0.0;
        let made = self.people[i].made();
        if made {
            // (nobody is in a cell who is not anywhere)
            self.custody.retain(|c| c.who != id);
        }
        let t = &mut self.towns[town as usize];
        t.folk.retain(|x| *x != id);
        t.died += !made as u32;
        self.people[i].plight = None;
        self.people[i].word = None;
        let at = self.people[i].at;
        if by != 0 && made {
            self.wrong_iron(Deed::Killed, by, id, true, at, seen);
        } else if by != 0 {
            self.wrong(Deed::Killed, by, id, -0.95, at, seen);
        }
        // those who loved them hear first: that it happened, and not whose hand it was
        let hand = by;
        let by = if by != 0 && !seen.is_empty() { by } else { 0 };
        let m = Memory { when: now, act: if hand != 0 { Deed::Killed } else { Deed::Died }, by: 0, to: id, place: town, feel: -0.9, sure: 1.0, from: 0, note: cause.to_string() };
        for t in ties.iter().filter(|t| t.like > 0.3 || matches!(t.kin, Kin::Spouse | Kin::Parent | Kin::Child | Kin::Sibling)) {
            let w = t.who as usize;
            // (the dog has been told in its own way)
            if t.who > 1 && self.people.get(w).is_some_and(|p| p.alive()) {
                let care = self.people[w].tie(id).map_or(0.3, |t| t.like).max(0.2);
                self.people[w].mood.grief = (self.people[w].mood.grief + care).min(1.0);
                self.people[w].remember(m.clone());
                if by != 0 && seen.contains(&t.who) {
                    let q = self.people[w].tie_mut(by, now);
                    q.like = (q.like - 0.9 * care).max(-1.0);
                    q.fear = (q.fear + 0.4).min(1.0);
                }
            }
        }
        if made {
            self.all_who_knew(id, &m);
        }
        // somebody will write to those who grieve
        // (among those somebody was fond of there may be a dog: it grieves as well, and gets no letter. `p` knows that it is nobody)
        let left: Vec<Id> = ties.iter().map(|t| t.who).filter(|w| *w > 1 && self.p(*w).id == *w && self.p(*w).alive() && self.p(*w).mood.grief > 0.4).take(2).collect();
        for w in left {
            // (one of those who were made may be the dearest of them, and has nothing in its drawer for this: then it is whoever comes next)
            if let Some(f) = self.people[w as usize].ties.iter().filter(|t| t.who > 1 && t.who != id && t.like > 0.25 && self.p(t.who).id == t.who && self.p(t.who).alive() && !self.p(t.who).made()).max_by(|a, b| a.like.total_cmp(&b.like)).map(|t| t.who) {
                self.minded.push_back(f);
            }
        }
        // what they leave behind goes to whoever is left
        let heirs: Vec<Id> = std::iter::once(partner).chain(kids).filter(|h| *h > 1 && self.people[*h as usize].alive()).collect();
        // (the player is left the purse, and the roof the two of them had over their heads where it was theirs to leave: a town hall is not)
        let widowed = partner == PLAYER && self.people[PLAYER as usize].alive();
        let shared = self.people[PLAYER as usize].home.map(|h| (h.town, h.lot)).filter(|l| widowed && self.owns(id, *l));
        if let Some(h) = widowed.then_some(PLAYER).or(heirs.first().copied()) {
            self.people[h as usize].coins += coins;
        } else {
            self.towns[town as usize].treasury += coins;
        }
        if partner != 0 {
            self.people[partner as usize].partner = 0;
        }
        let grown = heirs.iter().copied().find(|h| self.people[*h as usize].adult(&self.clock));
        let tin: FxHashSet<Id> = self.towns[town as usize].folk.iter().copied().filter(|x| self.people[*x as usize].made()).collect();
        for d in self.androids_of(id) {
            // (in some drawers there is an envelope with its name on it: `theirs`)
            if !self.left_it_its_papers(id, d) {
                self.falls_to(d, if widowed { PLAYER } else { grown.unwrap_or(0) });
            }
        }
        for (k, f) in self.lots.iter_mut().filter(|(k, f)| (k.0 == town || shared == Some(**k)) && (f.owner == id || f.staff.contains(&id))) {
            f.staff.retain(|x| *x != id);
            // (what somebody has at home is not one of those who might take the place over)
            let next = if made { f.owner } else { f.staff.iter().copied().find(|x| !tin.contains(x)).unwrap_or(0) };
            let new = if shared == Some(*k) { PLAYER } else { grown.unwrap_or(next) };
            f.benches.iter_mut().filter(|b| b.1 == id).for_each(|b| b.1 = new);
            if f.owner == id {
                f.owner = new;
            }
        }
        if let (Some(h), Some(b)) = (grown, boss) {
            // the trade stays in the family if anyone there needs one
            if self.people[h as usize].post.is_none() && self.people[h as usize].age(&self.clock) < 66.0 {
                self.people[h as usize].post = Some(b);
                self.people[h as usize].role = self.people[i].role;
                if let Some(f) = self.lots.get_mut(&(b.town, b.lot)) {
                    f.staff.push(h);
                }
            }
        }
        if self.people[i].role == Role::Ruler {
            self.succeed(id, town);
        }
        let act = if hand != 0 { Deed::Killed } else { Deed::Died };
        let who = self.present_any(town, &m);
        for w in who {
            self.hear(w, &m, 0);
        }
        let text = self.tell(&m);
        let n = News { t: now, town, act, by: 0, to: id, text };
        self.towns[town as usize].news.push(n.clone());
        self.notable.push(n);
        self.unsettled.push((id, hand));
        self.settle_estates();
        self.noted(id);
        if id != PLAYER || !self.staged {
            // (in sight, whoever they had in their hands falls out of them)
            self.left_lying(id);
        }
    }
    /// A few neighbours who would hear of it the same day.
    fn present_any(&mut self, town: u16, m: &Memory) -> Vec<Id> {
        let f = self.towns[town as usize].folk.clone();
        (0..5).filter_map(|_| (!f.is_empty()).then(|| *self.rng.pick(&f))).filter(|i| *i != m.by && *i != m.to).collect()
    }

    /// The crown passes to a grown child, or to whoever the town thinks best of.
    fn succeed(&mut self, id: Id, town: u16) {
        let clock = self.clock;
        let child = self.p(id).children.iter().copied().find(|c| self.p(*c).alive() && self.p(*c).adult(&clock));
        let new = child.or_else(|| {
            self.mortals(town as usize).filter(|i| self.p(*i).adult(&clock) && self.p(*i).age(&clock) < 70.0).max_by(|a, b| {
                let s = |i: Id| self.p(i).coins.max(1.0).ln() + self.p(i).skill(Skill::Talk) * 4.0;
                s(*a).total_cmp(&s(*b))
            })
        });
        let Some(n) = new else { return };
        let post = self.p(id).post;
        self.leave_post(n);
        let p = self.p_mut(n);
        p.role = Role::Ruler;
        p.post = post;
        p.mood.pride = 1.0;
        if let Some(f) = post.and_then(|b| self.lots.get_mut(&(b.town, b.lot))) {
            f.owner = n;
            f.staff.push(n);
        }
        let mut r = self.rng.fork("regalia");
        let c = self.clock;
        let of = self.land.towns[town as usize].culture;
        folk::clothe(self.p_mut(n), of, &c, 0.3, &mut r);
        let text = format!("{} now rules in {}", self.name(n), self.land.history.places[town as usize].name);
        self.notable.push(News { t: self.clock.t, town, act: Deed::Won, by: n, to: id, text });
    }

    pub(super) fn leave_post(&mut self, id: Id) {
        self.p_mut(id).rota = None;
        if let Some(b) = self.p(id).post {
            if let Some(f) = self.lots.get_mut(&(b.town, b.lot)) {
                f.staff.retain(|x| *x != id);
                let o = f.owner;
                if o == id {
                    f.owner = f.staff.iter().copied().find(|x| self.people.get(*x as usize).is_some_and(|p| !p.made())).unwrap_or(0);
                }
                let o = f.owner;
                f.benches.iter_mut().filter(|x| x.1 == id).for_each(|x| x.1 = o);
            }
        }
        self.p_mut(id).post = None;
    }

    /// Benches without a hand find one, if anyone is idle.
    pub(super) fn vacancies(&mut self, ti: usize) {
        let clock = self.clock;
        let idle: Vec<Id> = self.mortals(ti).filter(|i| {
            let p = self.p(*i);
            p.post.is_none() && matches!(p.role, Role::None | Role::Labourer | Role::Beggar | Role::Wanderer) && (18.0..64.0).contains(&p.age(&clock)) && !self.is_away(*i)
        }).collect();
        if idle.is_empty() {
            return;
        }
        let tin: FxHashSet<Id> = self.towns[ti].folk.iter().copied().filter(|x| self.p(*x).made()).collect();
        let n = self.land.towns[ti].lots.len();
        let mut hired = 0;
        let k = self.rng.below(n.max(1));
        for j in 0..n {
            let li = ((j + k) % n) as u16;
            let key = (ti as u16, li);
            let Some(f) = self.lots.get(&key) else { continue };
            // (somebody has to answer for a place. An android in it answers for nothing)
            let (a, whose) = (f.trade, f.owner);
            if ARCHES[a as usize].cat == Cat::Home || f.staff.iter().any(|x| !self.p(*x).made()) || self.spoken_for(key) {
                continue;
            }
            // (where a bench was carried in it is that one they are wanted at, and not the stove in the kitchen)
            let lot = &self.land.towns[ti].lots[li as usize];
            let brought = lot.order.fit.map(|f| f.bench);
            // (at a bench that nothing sits at, if there is one)
            let held = |si: u16| f.benches.iter().any(|b| b.0 == si && tin.contains(&b.1));
            let Some((si, role)) = lot.spots.iter().enumerate().filter_map(|(si, s)| if let SpotKind::Bench(b) = s.what { let r = folk::role_at(b, a); (r != Role::None && brought.is_none_or(|k| k == b)).then_some((si as u16, r)) } else { None }).min_by_key(|q| held(q.0)) else { continue };
            // whoever has the place has it still, and pays a wage; only what is nobody's, or was left behind, is theirs who take it up
            let kept = whose != 0 && self.p(whose).alive() && (whose == PLAYER || self.p(whose).town as usize == ti);
            let Some(who) = idle.get(hired).copied() else { return };
            hired += 1;
            let p = self.p_mut(who);
            p.role = role;
            p.post = Some(Post { town: ti as u16, lot: li, spot: si });
            let coins = p.coins;
            let f = self.lots.get_mut(&key).expect("seen above");
            f.staff.push(who);
            f.coins += (coins * 0.2).min(20.0);
            if kept {
                match f.benches.iter_mut().find(|b| b.0 == si) { Some(b) => b.1 = who, None => f.benches.push((si, who)) }
            } else {
                f.owner = who;
                f.benches.iter_mut().filter(|b| !tin.contains(&b.1)).for_each(|b| b.1 = who);
            }
            if hired >= 3 {
                return;
            }
        }
    }

    /// A town that is short of beds begins a house; one that has finished moves in.
    /// Some nights the Husbandry comes to take stock.
    fn raids(&mut self) {
        let places = self.land.history.places.clone();
        for w in places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()) {
            if !self.rng.chance(if w.purpose == "heart" { 0.14 } else { 0.05 }) {
                continue;
            }
            let near: Vec<u16> = places.iter().filter(|q| q.culture < 9 && q.ended.is_none() && !self.towns[q.id as usize].folk.is_empty() && (q.x - w.x).hypot2(q.z - w.z) < 1900.0).map(|q| q.id).collect();
            if near.is_empty() {
                continue;
            }
            let t = *self.rng.pick(&near);
            self.raid(w.id, t);
        }
    }

    /// Those nearest the edge, in the dark, alone. Never anyone under age, nor anyone who is expecting a child.
    pub fn raid(&mut self, works: u16, town: u16) -> Vec<Id> {
        let clock = self.clock;
        let s = self.land.history.places[town as usize].clone();
        let reach = self.land.towns[town as usize].radius + 120.0;
        let far = |q: &Society, i: Id| { let a = q.whereabouts(i); (a[0] - s.x as f32).hypot(a[2] - s.z as f32) };
        // (whoever is out in the hills, or on the road, is not to be found here)
        // (nor is there anything for it in whoever has never had a weight that was their own)
        let mut out: Vec<(f32, Id)> = self.mortals(town as usize).filter(|i| !self.live.contains(i) && self.p(*i).adult(&clock) && self.p(*i).expecting.is_none() && self.trek_of(*i).is_none() && !self.is_away(*i)).map(|i| (far(self, i), i)).filter(|q| q.0 < reach).collect();
        out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        out.truncate(24);
        // (the watch counts for what it has in its hands, and for knowing what to do with it)
        let arms = self.towns[town as usize].folk.iter().filter(|i| self.p(**i).role.law()).map(|i| (self.strength(*i) / 2.0).min(1.6)).sum::<f32>();
        let n = (self.rng.int(1, 3) as f32 - arms * 0.12).max(0.0).round() as usize;
        // was anybody awake, and looking out? One of the watch on duty, most likely
        let up = |s: &Society, i: Id| s.errands[i as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep && e.arrive <= s.clock.t);
        let eyes: Vec<Id> = self.towns[town as usize].folk.iter().copied().filter(|i| !self.live.contains(i) && self.p(*i).adult(&clock) && up(self, *i) && far(self, *i) < reach).collect();
        let watch = eyes.iter().filter(|i| self.p(**i).role.law()).count() as f32;
        let seer = (!eyes.is_empty() && self.rng.chance((0.02 * eyes.len() as f32 + 0.16 * watch).min(0.85))).then(|| eyes.iter().copied().find(|i| self.p(*i).role.law()).unwrap_or_else(|| *self.rng.pick(&eyes)));
        let mut taken = vec![];
        for _ in 0..n {
            if out.is_empty() {
                break;
            }
            let k = self.rng.below(out.len());
            let (_, id) = out.swap_remove(k);
            self.seize_before(id, works, seer.is_some());
            taken.push(id);
        }
        // the bell is rung by somebody who knows where there is one, or not at all
        if let Some(w) = seer {
            let bell = self.p(w).haunts.iter().any(|h| h.what == super::recall::About::Place && h.lot.is_some_and(|l| super::law::has_bell(self.arch(l))));
            if bell || self.p(w).role.law() {
                self.toll(town, w);
            }
        }
        taken
    }

    /// Tagged, weighed, entered in the ledger.
    pub fn seize(&mut self, id: Id, works: u16) {
        self.seize_before(id, works, true);
    }
    /// If nobody saw, all that anybody knows in the morning is that they are not there.
    fn seize_before(&mut self, id: Id, works: u16, seen: bool) {
        if !self.p(id).adult(&self.clock) || self.p(id).role == Role::Stock || self.p(id).expecting.is_some() || self.p(id).made() || self.land.history.places[works as usize].kind != Size::Works {
            return;
        }
        let from = self.p(id).town;
        // (and somebody will put up a bill with their name on it)
        if let Some(w) = self.p(id).ties.iter().filter(|t| t.who > 1 && !matches!(t.kin, Kin::None | Kin::Colleague | Kin::Boss | Kin::Rival | Kin::Ex) && self.p(t.who).alive()).map(|t| t.who).next() {
            self.minded.push_back(w);
        }
        if seen {
            self.deed(Deed::Machine, 0, id, from, None, "it knew my weight".into());
        } else {
            let now = self.clock.t;
            let m = Memory { when: now, act: Deed::Machine, by: 0, to: id, place: from, feel: -1.0, sure: 1.0, from: 0, note: "it knew my weight".into() };
            self.p_mut(id).remember(m);
            let kin: Vec<Id> = self.p(id).ties.iter().filter(|t| t.who > 1 && (t.like > 0.35 || matches!(t.kin, Kin::Spouse | Kin::Parent | Kin::Child | Kin::Sibling))).map(|t| t.who).collect();
            for w in kin.into_iter().filter(|w| self.p(*w).alive()).collect::<Vec<_>>() {
                let m = Memory { when: now, act: Deed::Vanished, by: 0, to: id, place: from, feel: -0.95, sure: 0.9, from: 0, note: String::new() };
                self.hear(w, &m, 0);
            }
        }
        self.drop_errand(id);
        self.leave_post(id);
        self.towns[from as usize].folk.retain(|x| *x != id);
        self.towns[works as usize].folk.push(id);
        self.disarmed_by(id, works);
        let mut r = self.rng.fork("smock");
        let p = self.p_mut(id);
        p.town = works;
        p.role = Role::Stock;
        p.home = None;
        p.word = None;
        p.mood.fear = 1.0;
        if let Some(d) = crate::body::wardrobe::def("paperstock") {
            p.wear.put(crate::body::wardrobe::Garment::make(d, 3, &mut r));
        }
        p.dressed = p.outfit_key();
        p.ink.push(crate::body::build::Mark { part: 5, x: 2, y: 1, kind: crate::body::build::MarkKind::Barcode, size: 2.0, heal: 1.0, seed: r.next_u64() as u32 });
        self.first(id);
    }

    /// Where the people who miss them live, and under which roof; or where they come from; or anywhere there are people.
    fn missed_in(&self, id: Id) -> Option<(u16, Option<Post>)> {
        let dear = self.p(id).ties.iter().filter(|t| t.who > 1 && t.like > 0.3).map(|t| self.p(t.who)).find(|q| q.alive() && q.role != Role::Stock).map(|q| (q.town, q.home));
        let mut there = self.land.history.living().filter(|s| s.culture < 9).map(|s| (s.culture == self.p(id).culture, s.id)).collect::<Vec<_>>();
        there.sort_by_key(|s| (!s.0, s.1));
        dear.or(there.first().map(|s| (s.1, None)))
    }
    fn go_home(&mut self, id: Id) -> Option<u16> {
        let here = self.p(id).town;
        let (town, bed) = self.missed_in(id)?;
        self.drop_errand(id);
        self.towns[here as usize].folk.retain(|x| *x != id);
        self.towns[town as usize].folk.push(id);
        let p = self.p_mut(id);
        (p.town, p.home) = (town, bed);
        Some(town)
    }
    /// A world from before anybody saw to it: whoever is under eighteen and on the machines' list goes to the people who miss them.
    pub fn release_the_young(&mut self) {
        let clock = self.clock;
        let works: Vec<u16> = self.land.history.places.iter().filter(|p| p.kind == Size::Works).map(|p| p.id).collect();
        let young: Vec<Id> = works.iter().flat_map(|w| self.towns[*w as usize].folk.iter().copied()).filter(|i| !self.p(*i).adult(&clock)).collect();
        for id in young {
            if let Some(town) = self.go_home(id) {
                let at = self.p(id).home.map_or_else(|| self.middle(town), |h| self.entry((h.town, h.lot)));
                let p = self.p_mut(id);
                (p.role, p.plight, p.at) = (Role::Child, None, at);
                self.next(id);
            }
        }
    }
    /// Out of the pens and home again.
    pub fn free(&mut self, id: Id, by: Id) {
        if self.p(id).role != Role::Stock {
            return;
        }
        // (whoever a nest has is let go of by that first: it knows where she lived, and what she did there)
        if self.nest_of(id).is_some() {
            self.is_out_of_there(id, by);
            return;
        }
        let Some(town) = self.go_home(id) else { return };
        let p = self.p_mut(id);
        p.role = Role::None;
        p.plight = None;
        p.mood.fear = 0.4;
        p.mood.joy = 0.8;
        self.deed(Deed::Saved, by, id, town, None, String::new());
    }

    /// One line on what somebody is doing and why.
    pub fn status(&self, id: Id) -> String {
        let p = self.p(id);
        if !p.alive() {
            return format!("dead of {}", p.cause);
        }
        if let Some(q) = p.plight.as_ref().filter(|q| q.sure > 0.55) {
            // whatever they had meant to do today, it is not that
            let by = if q.by > 0 { format!(" by {}", if q.by == PLAYER { "you".into() } else { self.p(q.by).given.clone() }) } else { String::new() };
            return if q.hope > 0.55 { format!("being held{by}, and looking for a way out") } else if q.hope > 0.25 { format!("being held{by}, and running out of ideas") } else { format!("being held{by}, and past hoping") };
        }
        if let Some(l) = self.what_it_sits_for(id) {
            return l;
        }
        if p.prone() {
            return self.how_it_is_with(id);
        }
        let Some(e) = &self.errands[id as usize] else { return p.doing.text().into() };
        let place = e.lot.and_then(|l| self.lots.get(&l)).map(|f| if f.name.starts_with(char::is_lowercase) && !f.name.starts_with("the ") { format!("the {}", f.name) } else { f.name.clone() }).filter(|n| !n.is_empty());
        let going = self.clock.t < e.arrive;
        let what = if going { e.goal.text() } else { match e.goal { Goal::Charge => "on the lead", Goal::Refit if p.made() => "waiting to be seen to", Goal::Refit => "seeing about a part", g => doing(g).text() } };
        let at = if self.is_home(id, e.lot) { " at home".to_string() } else { place.map_or(String::new(), |n| format!(" at {n}")) };
        let who = if e.with > 1 { format!(" with {}", self.p(e.with).given) } else { String::new() };
        format!("{}{what}{at}{who}: {}", if going { "on the way to " } else { "" }, e.why)
    }
    pub fn count(&self) -> usize {
        self.towns.iter().map(|t| t.folk.len()).sum()
    }
}

trait Hyp {
    fn hypot2(self, o: Self) -> f64;
}
impl Hyp for i32 {
    fn hypot2(self, o: i32) -> f64 {
        (self as f64).hypot(o as f64)
    }
}

pub(super) fn doing(g: Goal) -> Doing {
    match g {
        Goal::Sleep => Doing::Sleeping,
        Goal::Eat => Doing::Eating,
        Goal::Drink | Goal::Drinkup => Doing::Drinking,
        Goal::Relieve | Goal::Wash => Doing::Washing,
        Goal::Work => Doing::Working,
        Goal::Rest => Doing::Resting,
        Goal::Chat => Doing::Talking,
        Goal::Fun | Goal::Play => Doing::Playing,
        Goal::Read => Doing::Reading,
        Goal::Worship => Doing::Praying,
        Goal::Learn => Doing::Learning,
        Goal::Court => Doing::Courting,
        Goal::Visit => Doing::Visiting,
        Goal::Shop | Goal::Arm => Doing::Shopping,
        Goal::Stroll => Doing::Walking,
        Goal::Explore | Goal::Forage => Doing::Exploring,
        Goal::Build => Doing::Building,
        Goal::Beg => Doing::Begging,
        Goal::Steal => Doing::Stealing,
        Goal::Mourn => Doing::Mourning,
        Goal::Heal => Doing::Resting,
        Goal::Guard => Doing::Guarding,
        Goal::Trade => Doing::Travelling,
        Goal::Hide => Doing::Hiding,
        Goal::Solitude => Doing::Resting,
        Goal::Report => Doing::Walking,
        Goal::Captive => Doing::Captive,
        Goal::Revel => Doing::Dancing,
        Goal::Busk => Doing::Playing,
        Goal::Charge => Doing::Resting,
        Goal::Refit => Doing::Shopping,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::civ::history::{History, NOW};
    use crate::world::map::Map;

    /// A world on its first morning. It is made once for each seed; everybody who asks gets one of their own, to do things
    /// to: some of them found a town on it.
    pub fn world(seed: u64) -> Society {
        type Made = Arc<(Land, Vec<Person>, Lots)>;
        static MADE: parking_lot::Mutex<Vec<(u64, Made)>> = parking_lot::Mutex::new(vec![]);
        let clock = Clock::new(NOW, 4);
        let made = {
            // (whoever comes first makes it, and the others wait)
            let mut all = MADE.lock();
            match all.iter().find(|m| m.0 == seed) {
                Some(m) => m.1.clone(),
                None => {
                    let m = Arc::new(Map::to_try(seed));
                    let h = History::write(&m);
                    let land = Land::settle(m, h, &|_, _| {});
                    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
                    let made = Arc::new((land, people, lots));
                    // (three of them are as many as there is room for)
                    if all.len() > 2 {
                        all.remove(0);
                    }
                    all.push((seed, made.clone()));
                    made
                }
            }
        };
        Society::new(Arc::new(made.0.twin()), clock, made.1.clone(), made.2.clone(), seed)
    }

    /// One's own world is one's own: what somebody does to theirs is not seen in another.
    #[test]
    fn a_world_each() {
        let (a, b) = (world(5), world(5));
        let ti = 0;
        let n = b.land.towns[ti].lots.len();
        let was = b.land.towns[ti].tile.at(5);
        a.land.gone.lock().insert((0, 0));
        a.land.towns[ti].tile.set(5, was ^ 1);
        assert!(!b.land.gone.lock().contains(&(0, 0)) && b.land.towns[ti].tile.at(5) == was && a.land.towns[ti].tile.at(5) != was);
        assert_eq!((a.people.len(), a.lots.len(), a.land.roads.count()), (b.people.len(), b.lots.len(), b.land.roads.count()));
        assert_eq!(n, b.land.towns[ti].lots.len());
        let here = |s: &Society| s.people.iter().skip(2).take(400).map(|p| (p.name(), p.home.map(|h| (h.town, h.lot)), p.coins.to_bits())).collect::<Vec<_>>();
        assert_eq!(here(&a), here(&b), "the same morning twice");
    }

    #[test]
    fn days_in_the_world() {
        let mut s = world(5);
        let n0 = s.count();
        let start = s.clock.t;
        let days: usize = std::env::var("DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(2);
        let t = std::time::Instant::now();
        let mut done = 0;
        let mut noon = std::collections::BTreeMap::new();
        let mut late = std::collections::BTreeMap::new();
        for h in 0..24 * days {
            done += s.advance(start + (h + 1) as f64 * HOUR);
            if std::env::var("SAY").is_ok() && s.clock.hour() as i32 == 11 {
                let n = s.errands.iter().flatten().filter(|e| e.goal == Goal::Work).count();
                eprintln!("  {}: {} at work of {}", crate::time::DAYS[s.clock.weekday()], n, s.errands.iter().flatten().count());
            }
            // (on the day of rest there is not much to be seen of it)
            let m = match s.clock.hour() as i32 { 11 if s.clock.weekday() < 6 => &mut noon, 2 => &mut late, _ => continue };
            // (of the people. The others are at it all night, and that is what they are for)
            for e in s.errands.iter().enumerate().filter(|(i, _)| !s.people[*i].made()).filter_map(|(_, e)| e.as_ref()) {
                *m.entry(format!("{:?}", e.goal)).or_insert(0usize) += 1;
            }
        }
        let ms = t.elapsed().as_millis();
        eprintln!("{n0} people, {done} errands in {days} days, {ms} ms, {:.2} ms a game hour", ms as f32 / days as f32 / 24.0);
        let top = |m: &std::collections::BTreeMap<String, usize>| {
            let sum: usize = m.values().sum();
            let mut v: Vec<_> = m.iter().collect();
            v.sort_by_key(|x| Reverse(x.1));
            v.iter().take(9).map(|(k, n)| format!("{k} {:.0}%", **n as f32 * 100.0 / sum as f32)).collect::<Vec<_>>().join(", ")
        };
        eprintln!("at eleven: {}", top(&noon));
        eprintln!("at two in the night: {}", top(&late));
        let (b, d, w) = s.towns.iter().fold((0, 0, 0), |a, t| (a.0 + t.born, a.1 + t.died, a.2 + t.wed));
        let hearsay = s.people.iter().map(|p| p.memory.iter().filter(|m| m.from != 0).count()).sum::<usize>();
        let souls = (0..s.towns.len()).map(|t| s.souls(t)).sum::<usize>() as f32;
        let happy = s.people.iter().skip(2).filter(|p| p.alive() && !p.made()).map(|p| wellbeing(&p.need, &p.mood)).sum::<f32>() / souls;
        let food = s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.role != Role::Stock).map(|p| p.need.food).sum::<f32>() / souls;
        eprintln!("{b} births, {d} deaths, {w} weddings; {hearsay} stories heard second hand; wellbeing {happy:.2}, food {food:.2}; {} known cells", s.known.len());
        let mut acts = std::collections::BTreeMap::new();
        for n in &s.notable {
            *acts.entry(format!("{:?}", n.act)).or_insert(0) += 1;
        }
        eprintln!("news: {acts:?}");
        for n in s.notable.iter().rev().step_by((s.notable.len() / 12).max(1)).take(12) {
            eprintln!("  {}", n.text);
        }
        for i in [40, 400, 4000] {
            eprintln!("  {} is {}", s.p(i).name(), s.status(i));
        }
        assert!(happy > 0.45 && food > 0.4, "{happy} {food}");
        assert!(noon["Work"] * 100 / noon.values().sum::<usize>() > 25);
        assert!(late["Sleep"] * 100 / late.values().sum::<usize>() > 60);
        assert!(hearsay > 900 && s.count() > n0 * 9 / 10);
        for p in s.people.iter().skip(2).filter(|p| p.alive()) {
            if !p.adult(&s.clock) {
                assert!(p.partner == 0 && p.expecting.is_none() && p.role != Role::Stock && p.ties.iter().all(|t| t.love == 0.0));
            }
        }
    }

    /// Whoever is taken on is taken on: who has bought the place has it still in the morning. What is nobody's is theirs who take it up.
    #[test]
    fn a_hand_is_not_the_owner() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let clock = s.clock;
        let worked = |s: &Society, l: (u16, u16), a: u16| s.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().any(|q| matches!(q.what, SpotKind::Bench(b) if folk::role_at(b, a) != Role::None));
        let l = s.lots.iter().filter(|(l, f)| ARCHES[f.trade as usize].cat == Cat::Shop && f.staff.len() == 1 && s.land.stands(**l) && worked(&s, **l, f.trade) && (18.0..60.0).contains(&s.p(f.staff[0]).age(&clock)) && !s.is_away(f.staff[0])).map(|(l, _)| *l).min().expect("a shop with one keeper");
        for whose in [PLAYER, 0] {
            // (whoever had it is looking for something, if nobody else is)
            for i in s.lots[&l].staff.clone() {
                s.leave_post(i);
                s.p_mut(i).role = Role::None;
            }
            // (there is only the one place to be had)
            s.lots.iter_mut().filter(|(k, f)| k.0 == l.0 && **k != l && f.staff.is_empty()).for_each(|(_, f)| f.staff.push(0));
            s.lots.get_mut(&l).expect("looked").owner = whose;
            s.vacancies(l.0 as usize);
            let f = &s.lots[&l];
            let who = f.staff.first().copied().expect("nobody was found");
            assert!(who > PLAYER && f.owner == if whose == PLAYER { PLAYER } else { who }, "it was {whose}'s, and is {}'s", f.owner);
            assert!(s.p(who).post.is_some_and(|q| (q.town, q.lot) == l && f.benches.contains(&(q.spot, who))), "and they have a bench to stand at");
        }
    }

    /// Nobody waits for a child for ever: not whoever plays, who is on no town's list, and not somebody who is being looked at every
    /// night when it would be time.
    #[test]
    fn whoever_is_due_has_the_child() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let clock = s.clock;
        let two = |s: &Society| -> Vec<(Id, Id)> { s.people.iter().skip(2).filter(|p| p.alive() && !p.male && p.adult(&clock) && p.partner > 1 && p.home.is_some() && p.children.len() < 4 && p.expecting.is_none() && s.p(p.partner).alive()).map(|p| (p.id, p.partner)).take(2).collect() };
        let v = two(&s);
        let ((a, b), (_, him)) = (v[0], v[1]);
        s.people[a as usize].expecting = Some((clock.t + HOUR, b));
        s.live.insert(a);
        (s.people[PLAYER as usize].home, s.people[PLAYER as usize].male) = (None, false);
        s.people[PLAYER as usize].expecting = Some((clock.t + HOUR, him));
        let (n, mine) = (s.p(a).children.len(), s.p(PLAYER).children.len());
        s.advance(clock.t + 1.2 * DAY);
        assert!(s.p(a).children.len() == n + 1 && s.p(a).expecting.is_none(), "she was in sight, and has none");
        assert!(s.p(PLAYER).children.len() == mine + 1 && s.p(PLAYER).expecting.is_none());
        let k = s.p(*s.p(PLAYER).children.last().expect("one"));
        assert!(k.mother == PLAYER && k.father == him && k.home.map(|h| (h.town, h.lot)) == s.p(him).home.map(|h| (h.town, h.lot)) && s.towns[k.town as usize].folk.contains(&k.id), "with a roof, in a town");
        assert!(s.cries.iter().any(|c| c.0 == u16::MAX && c.1.contains(&k.given)), "and is told what it is called");
    }

    /// Somebody dies who was fond of a dog. The dog is no one of the people in the book, and nobody looks it up there: not whoever passes the word on, nor whoever writes
    /// to those who are left, nor those who think of going to see whom they miss.
    #[test]
    fn a_dog_is_nobody_in_the_book() {
        let mut s = world(5);
        let who = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&s.clock) && p.ties.iter().any(|t| t.like > 0.5 && t.who > 1) }).expect("somebody with a friend");
        let now = s.clock.t;
        let friend = s.p(who).ties.iter().find(|t| t.like > 0.5 && t.who > 1).expect("just looked").who;
        for (w, dog) in [(who, 7), (friend, 8)] {
            let t = s.p_mut(w).tie_mut(super::super::beast::BEAST0 + dog, now - 9.0 * DAY);
            (t.like, t.known, t.last) = (0.9, 1.0, now - 9.0 * DAY);
        }
        let _ = s.arrange(who, Goal::Visit, "they have not been seen for a while");
        s.die(who, "a fall", 0);
        assert!(!s.p(who).alive() && s.p(friend).mood.grief > 0.0);
        let _ = s.arrange(friend, Goal::Visit, "they have not been seen for a while");
        s.advance(now + 30.0 * HOUR);
    }

    /// The player is left behind like anybody else: with the purse and the roof, and free to marry again.
    #[test]
    fn the_player_can_be_widowed() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let clock = s.clock;
        // somebody who lives by themselves in a house of their own
        let (l, who) = s
            .lots
            .iter()
            .filter(|(l, f)| s.land.stands(**l) && f.owner > PLAYER && ARCHES[s.drawn(**l) as usize].cat == Cat::Home && !super::super::takeover::too_large(&s.land.towns[l.0 as usize].lots[l.1 as usize]))
            .filter(|(l, f)| { let p = s.p(f.owner); p.town == l.0 && p.adult(&clock) && p.partner == 0 && p.children.is_empty() && s.dwellers(**l) == [f.owner] })
            .map(|(l, f)| (*l, f.owner))
            .min()
            .expect("somebody who lives alone");
        s.p_mut(PLAYER).home = None;
        // (and somebody who was made does the house. They have never been fond of it)
        let it = super::super::made::tests::one(&mut s, crate::droid::Class::Nandroid);
        s.give_android(it, who);
        s.p_mut(who).tie_mut(it, clock.t).like = -0.2;
        s.wed(who, PLAYER);
        assert!(s.p(PLAYER).partner == who && s.p(PLAYER).home.is_some_and(|h| (h.town, h.lot) == l), "the two of them live there");
        let sum = s.p(PLAYER).coins + s.p(who).coins;
        s.die(who, "a weak heart", 0);
        assert!(!s.p(who).alive() && s.p(PLAYER).partner == 0, "and is not married to the dead");
        assert!(s.lots[&l].owner == PLAYER && (s.p(PLAYER).coins - sum).abs() < 0.01, "{} has the house", s.lots[&l].owner);
        assert!(s.p(it).droid.as_ref().is_some_and(|d| d.owner == PLAYER) && s.p(it).home.is_some_and(|h| (h.town, h.lot) == l), "it has gone to the town hall");
        assert!(!s.homes_for_sale(l.0).iter().any(|h| h.0 == l.1) && !s.standing_empty(l.0 as usize).contains(&l.1), "and it is nobody else's to have");
        // ---- one that was put away before that
        s.p_mut(PLAYER).partner = who;
        s.index();
        assert_eq!(s.p(PLAYER).partner, 0);
    }

    /// The tenth child of a house is not called after the third: a new brother or sister gets a name that nobody at the
    /// table answers to, and knows each of them once.
    #[test]
    fn a_new_brother_has_a_name_of_his_own() {
        let mut s = world(5);
        let c = s.clock;
        let pairs: Vec<(Id, Id)> = s.people.iter().skip(2).filter(|p| p.alive() && !p.male && p.partner > PLAYER && p.adult(&c) && s.p(p.partner).alive() && !p.children.is_empty()).map(|p| (p.id, p.partner)).take(12).collect();
        assert!(pairs.len() > 8);
        for (mother, father) in pairs {
            for _ in 0..8 {
                let k = s.birth(mother, father);
                let q = s.p(k);
                assert!(q.role == Role::Child && q.bag.iter().all(|s| s.piece.is_none()) && q.lore.is_none(), "{} is born with a weapon", q.name());
                for b in s.p(mother).children.iter().filter(|b| **b != k) {
                    let b = s.p(*b);
                    assert!(b.male != q.male || b.culture != q.culture || b.given != q.given, "two called {}", q.name());
                    assert_eq!(q.ties.iter().filter(|t| t.who == b.id && t.kin == Kin::Sibling).count(), 1);
                }
            }
        }
    }

    /// What a stranger calls somebody is what they are or what they look like, never a word that says they have no work;
    /// and it is the same for whoever has a weapon on them. Only the band in the hills is called what it is.
    #[test]
    fn what_a_stranger_calls_them() {
        let s = world(5);
        let (mut armed, mut band) = (0, 0);
        for p in s.people.iter().skip(2).filter(|p| p.alive()) {
            let w = p.stranger(&s.clock);
            assert!(!w.is_empty() && !["out of work", "tagged"].contains(&w), "{}: the {w}", p.name());
            if p.goes_armed() {
                armed += 1;
                assert!(p.adult(&s.clock) && !["child", "boy", "girl"].contains(&w), "{}: the {w}, with a weapon", p.name());
            }
            if p.role == Role::Raider {
                band += 1;
                assert!(w == "raider" && s.land.history.places[p.town as usize].purpose == "camp", "{}", p.name());
            }
        }
        assert!(armed > 500 && band > 3, "{armed} armed, {band} in bands");
    }

    /// Nobody, wherever they live and whatever they do, is put inside a hill or up in the air.
    #[test]
    fn everybody_has_ground_under_them() {
        let s = world(5);
        for t in (0..s.towns.len() as u16).filter(|t| !s.towns[*t as usize].folk.is_empty()) {
            let m = s.middle(t);
            let h = s.land.level(m[0], m[2]);
            assert!((m[1] - h).abs() < 0.1, "the middle of {t} is at {m:?}, and the ground at {h}");
        }
        for p in s.people.iter().skip(2).filter(|p| p.alive() && p.home.is_none()) {
            let h = s.land.level(p.at[0], p.at[2]);
            assert!((p.at[1] - h).abs() < 1.1, "{} is at {:?}, and the ground at {h}", p.name(), p.at);
        }
    }
}
