//! Keeping a world: one folder to a world, plain text wherever a person might want to
//! read it, one file to a soul.
//!
//! ```text
//! <world>/world.json      what the title page shows, and the seed
//!         history.json    six centuries
//!         society.json    towns, markets, news, minds, who is on what errand
//!         economy.json    every business and home
//!         towns.lz4       where every street and house was laid out, by name (`civ::atlas`)
//!         land.bin        ground that somebody has changed
//!         weather.lz4     the air over the whole continent, and the snow lying on it
//!         npcs/<town>/<id> <name>.json
//! ```

use crate::civ::history::History;
use crate::civ::atlas;
use crate::civ::land::{Land, MadeDo};
use crate::civ::names;
use crate::life::beast::Creature;
use crate::life::folk::{Firm, Lots};
use crate::life::hands::Thing;
use crate::life::item::Bag;
use crate::life::live::Bound;
use crate::life::mind::{Errand, Net};
use crate::life::person::{Id, Person, PLAYER};
use crate::life::ropes::Rope;
use crate::life::society::{News, Society, TownState};
use crate::life::stage::Stage;
use crate::life::trek::{Camp, Trek};
use crate::nn::Mlp;
use crate::rng::hash_str;
use crate::time::Clock;
use crate::world::chunk::{Column, Sec, Store, SECTIONS};
use crate::world::genesis::Genesis;
use crate::world::map::Map;
use crate::world::props::Prop;
use crate::world::weather::Weather;
use glam::Vec3;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Which ground a world stands on, for `Map::of`. A world keeps the one it was begun on for ever, so a
/// card may well be written with an older number than this. From 3 on what it was made with is on the card.
pub const VERSION: u32 = 3;

/// The label on the spine.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub version: u32,
    pub name: String,
    pub seed: u64,
    pub who: String,
    pub when: String,
    pub people: usize,
    #[serde(default)]
    pub lore: bool,
    /// what was settled before it was made; nothing for a world from before there was a choice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genesis: Option<Genesis>,
}
impl Card {
    /// The ground it stands on.
    pub fn map(&self) -> Map {
        Map::of(self.seed, self.version, self.genesis.as_ref())
    }
}

#[derive(Serialize, Deserialize)]
struct Books {
    clock: Clock,
    nets: Vec<Net>,
    #[serde(default)]
    eyes: Vec<Mlp>,
    #[serde(default)]
    hand: Option<Mlp>,
    towns: Vec<TownState>,
    notable: Vec<News>,
    known: Vec<(i32, i32)>,
    trail: Vec<(u32, f32)>,
    owed: f32,
    owed_t: f64,
    gone: Vec<(u16, u16)>,
    errands: Vec<(Id, Errand)>,
    chests: Vec<((i32, i32, i32), Bag)>,
    things: Vec<Thing>,
    next_thing: u32,
    next_prop: u32,
    #[serde(default)]
    herd: Vec<Creature>,
    #[serde(default)]
    pens: Vec<((u16, u16), Vec<Id>)>,
    #[serde(default)]
    cells: Vec<(i32, i32)>,
    #[serde(default)]
    next_beast: u32,
    #[serde(default)]
    culled: Vec<((u16, u16), u8)>,
    #[serde(default)]
    wild: crate::life::beast::Wild,
    #[serde(default)]
    ropes: Vec<Rope>,
    #[serde(default)]
    bonds: Vec<(Id, Bound)>,
    #[serde(default)]
    premises: Vec<crate::life::rooms::Premises>,
    #[serde(default)]
    fresh: Vec<((u16, u16), f64)>,
    #[serde(default)]
    next_room: u32,
    #[serde(default)]
    grades: Vec<((i32, i32, i32), u8)>,
    #[serde(default)]
    strains: Vec<crate::life::plant::Strain>,
    #[serde(default)]
    sown: Vec<((i32, i32, i32), crate::life::plant::Sown)>,
    #[serde(default)]
    beds: Vec<crate::life::plant::Bed>,
    #[serde(default)]
    notices: Vec<crate::life::board::Notice>,
    #[serde(default)]
    next_notice: u32,
    #[serde(default)]
    kills: Vec<(u8, u32)>,
    #[serde(default)]
    offers: Vec<crate::llm::tools::Offer>,
    #[serde(default)]
    next_offer: u32,
    #[serde(default)]
    messages: Vec<crate::llm::tools::Message>,
    /// what a language model has written for books and letters
    #[serde(default)]
    library: crate::llm::quill::Library,
    #[serde(default)]
    leashes: Vec<crate::life::leash::Leash>,
    #[serde(default)]
    canister: Vec<crate::life::capsule::Capsule>,
    /// display stands: how they are set, and whom they have
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    stands: Vec<crate::life::stand::Standing>,
    /// the nests, and all that goes on in them; and whether there has been any thought of them at all
    #[serde(default)]
    nests: Vec<crate::life::nest::Nest>,
    #[serde(default)]
    nested: bool,
    #[serde(default)]
    creative: bool,
    /// switches thrown for everybody
    #[serde(default)]
    decree: crate::life::person::Fate,
    /// what the player has been given for nothing, so that it is not given twice
    #[serde(default)]
    gifts: u32,
    /// what each people has learned about what a place wants, and where to put it
    #[serde(default)]
    councils: Vec<Mlp>,
    #[serde(default)]
    surveyors: Vec<Mlp>,
    /// what was built of other stuff than it was drawn in, and how worn each lot is that somebody has seen to
    #[serde(default)]
    made_do: Vec<((u16, u16), Vec<MadeDo>)>,
    #[serde(default)]
    care: Vec<((u16, u16), u8)>,
    /// ground the player has made their own
    #[serde(default)]
    mine: Vec<(i32, i32)>,
    #[serde(default)]
    away: Vec<((u16, u16), Vec<Id>)>,
    #[serde(default)]
    fetching: Vec<(Id, crate::life::yard::Stuff)>,
    #[serde(default)]
    parties: Vec<crate::life::settle::Party>,
    /// tents that are up, and where
    #[serde(default)]
    pitched: Vec<(u32, Vec<(u32, (i32, i32))>)>,
    #[serde(default)]
    treks: Vec<Trek>,
    #[serde(default)]
    unsaid: Vec<(Id, crate::life::society::Find)>,
    /// what has been dug out of the ground and cut down, by column
    #[serde(default)]
    worked: Vec<((i32, i32), Vec<([i32; 3], u16)>)>,
    /// the trees by their cell of the lattice, and when
    #[serde(default)]
    felled: Vec<((i32, i32), f64)>,
    #[serde(default)]
    lost: Vec<Trek>,
    #[serde(default)]
    next_trek: u32,
    #[serde(default)]
    next_find: u32,
    #[serde(default)]
    camps: Vec<Camp>,
    #[serde(default)]
    whispers: Vec<((i32, i32), f32)>,
    #[serde(default)]
    tracks: Vec<((u32, u32), f32)>,
    #[serde(default)]
    journals: Vec<(Id, u16, f64, Vec<String>)>,
    #[serde(default)]
    pacts: Vec<((u16, u16), f32)>,
    #[serde(default)]
    nose: Option<Mlp>,
    #[serde(default)]
    back_since: Vec<(Id, f64)>,
    #[serde(default)]
    told: Vec<crate::life::society::Find>,
    #[serde(default)]
    bearings: crate::life::bearings::Bearings,
    /// everything with wheels, and the boats
    #[serde(default)]
    fleet: crate::life::drive::Ledger,
    /// letters, bills, notebooks, and what the player has learned from them
    #[serde(default)]
    desk: crate::life::post::Satchel,
    /// doors that somebody forgot to lock
    #[serde(default)]
    ajar: Vec<(u16, u16)>,
    /// what each people has come to think one can go out in
    #[serde(default)]
    mores: Vec<Mlp>,
    /// what everybody who was made has done since midnight
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    done: Vec<(Id, crate::life::duty::Tally)>,
    /// how many cells wide the map was when `trail` was numbered
    #[serde(default = "first_width")]
    wide: u32,
    /// is every weapon in it one in particular?
    #[serde(default)]
    armed: bool,
    /// a flower bed says by its right number which flower stands in it
    #[serde(default)]
    bedded: bool,
    /// is there a works under every yard (`life::mill::once`)?
    #[serde(default)]
    mills: bool,
    /// and as which of its drawings does it stand there (`civ::own::mill::numbers::DRAWN`)?
    #[serde(default)]
    mills_drawn: u16,
    /// are there androids where there ought to be?
    #[serde(default)]
    droids: bool,
    /// and somebody in every other lamp? And which glass bells have been looked into
    #[serde(default)]
    heads: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bells: Vec<u32>,
    /// and in most of the tills, the terminals and the boxes beside the doors as well? And out of which of all of them somebody has been taken since
    #[serde(default)]
    manned: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    emptied: Vec<(u32, u8)>,
    /// what of them the carters have about them
    #[serde(default)]
    pack: Vec<crate::life::item::Stack>,
    /// where those are that people tell stories about
    #[serde(default)]
    tales: Vec<crate::life::armoury::Tale>,
    /// who has died with something on them that nobody has seen to yet, and by whose hand
    #[serde(default)]
    unsettled: Vec<(Id, Id)>,
    /// what the android works have in hand, and who has made up their mind about a part
    #[serde(default)]
    works: crate::life::works::Works,
    /// those of them whom the watch has in a cell
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    custody: Vec<crate::life::custody::Custody>,
    /// a page for everything that has been made out of somebody, and the last number that was given
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    wrought: Vec<crate::life::wrought::Wrought>,
    #[serde(default, skip_serializing_if = "none_given")]
    next_wrought: u32,
}
fn none_given(n: &u32) -> bool {
    *n == 0
}
fn first_width() -> u32 {
    512
}

/// Everything there is to keep, copied out so that life can go on while it is written.
pub struct Copy_ {
    pub card: Card,
    history: Arc<History>,
    people: Vec<Person>,
    lots: Vec<((u16, u16), Firm)>,
    books: Books,
    land: Vec<Patch>,
    map: atlas::Survey,
    /// how often the map had been added to
    edition: u32,
    /// The air is not the stage's to know: whoever keeps it adds it.
    pub weather: Option<Weather>,
    /// those who have a model for a mind, each with a folder of their own beside the worlds (`llm::agent::keep`)
    minds: Vec<crate::llm::agent::keep::Folder>,
}

/// One column of ground as it is stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Patch {
    at: (i32, i32),
    sec: Vec<Slab>,
    props: Vec<Prop>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Slab {
    Same(u16),
    /// runs of the same block: how many, and which
    Runs(Vec<(u16, u16)>),
}

fn slab(s: &Sec) -> Slab {
    match s {
        Sec::Same(v) => Slab::Same(*v),
        Sec::Full(b) => {
            let mut r: Vec<(u16, u16)> = vec![];
            for v in b.iter() {
                match r.last_mut() {
                    Some(l) if l.1 == *v && l.0 < u16::MAX => l.0 += 1,
                    _ => r.push((1, *v)),
                }
            }
            Slab::Runs(r)
        }
    }
}
fn unslab(s: &Slab) -> Sec {
    match s {
        Slab::Same(v) => Sec::Same(*v),
        Slab::Runs(r) => Sec::Full(r.iter().flat_map(|(n, v)| std::iter::repeat_n(*v, *n as usize)).collect::<Vec<u16>>().into_boxed_slice()),
    }
}

/// Copy a running world out of its stage.
pub fn copy(st: &Stage, name: &str, lore: bool) -> Copy_ {
    let s = &st.soc;
    let me = s.p(PLAYER);
    let land = st
        .store
        .cols
        .read()
        .values()
        .filter_map(|c| {
            let c = c.read();
            c.edited.then(|| Patch { at: (c.cx, c.cz), sec: c.sec.iter().map(slab).collect(), props: c.props.iter().filter(|q| !crate::life::papers::hung(q.id)).chain(&c.wheels).map(|q| q.at_rest()).collect() })
        })
        .collect();
    let mut people = s.people.clone();
    // those in sight are where they are, not where the diary last had them
    for a in st.live.iter().flatten() {
        let p = &mut people[a.id as usize];
        p.at = a.pos.into();
        p.yaw = a.yaw;
        if let (Some(l), Some(k)) = (&a.lay, &mut p.perch) {
            // (and as they lie there, whichever way up that is)
            k.turn = l.fall.turn.to_array();
        }
    }
    // (and whoever is being carried is wherever that has got to)
    for i in 2..people.len() {
        if let Some(at) = people[i].droid.as_ref().and_then(|d| d.berth.bearer()).and_then(|w| people.get(w as usize)).map(|w| w.at) {
            people[i].at = at;
        }
    }
    // (and nobody is put away sitting in the road at forty)
    if let Some(at) = st.beside_you() {
        people[PLAYER as usize].at = at.into();
    }
    Copy_ {
        card: Card { version: if s.land.map.old { 1 } else if s.land.map.set == Genesis::before() { 2 } else { VERSION }, genesis: Some(&s.land.map.set).filter(|g| !s.land.map.old && **g != Genesis::before()).cloned(), name: name.into(), seed: s.seed, who: if me.alive() { me.name() } else { "nobody, yet".into() }, when: format!("{}, {}", s.clock.date(), s.clock.clock()), people: (0..s.towns.len()).map(|t| s.souls(t)).sum(), lore },
        history: s.land.history.clone(),
        people,
        lots: s.lots.iter().map(|(k, v)| (*k, v.clone())).collect(),
        books: Books {
            clock: s.clock,
            nets: s.nets.clone(),
            eyes: s.eyes.clone(),
            hand: Some(st.crew.hand.clone()),
            towns: {
                let mut v = s.towns.clone();
                let r = s.land.rising.read();
                for (ti, t) in v.iter_mut().enumerate() {
                    for q in &mut t.sites {
                        q.put_away(r.get(&(ti as u16, q.lot)));
                    }
                }
                v
            },
            notable: s.notable.clone(),
            known: s.known.iter().copied().collect(),
            trail: s.trail.iter().enumerate().filter(|t| *t.1 > 0.01).map(|(i, v)| (i as u32, *v)).collect(),
            owed: s.owed,
            owed_t: s.owed_t,
            gone: s.land.gone.lock().iter().copied().collect(),
            errands: s.errands.iter().enumerate().filter_map(|(i, e)| e.clone().map(|e| (i as Id, e))).collect(),
            chests: st.chests.iter().map(|(k, v)| (*k, v.clone())).collect(),
            things: st.things.clone(),
            next_thing: st.next_thing,
            next_prop: st.next_prop,
            herd: st.herd.clone(),
            pens: st.pens.iter().map(|(k, v)| (*k, v.clone())).collect(),
            cells: st.cells.iter().copied().collect(),
            next_beast: st.next_beast,
            culled: s.culled.iter().map(|(k, v)| (*k, *v)).collect(),
            wild: s.wild.clone(),
            ropes: st.ropes.clone(),
            bonds: st.live.iter().flatten().filter(|a| !matches!(a.bound, Bound::Free | Bound::Led | Bound::Fast)).map(|a| (a.id, a.bound)).chain(st.bonds.iter().map(|(k, v)| (*k, *v))).collect(),
            premises: s.premises.clone(),
            fresh: s.fresh.clone(),
            next_room: s.next_room,
            grades: st.grades.iter().map(|(k, v)| (*k, *v)).collect(),
            strains: s.strains.clone(),
            sown: st.sown.iter().map(|(k, v)| (*k, *v)).collect(),
            beds: st.beds.clone(),
            notices: s.notices.clone(),
            next_notice: s.next_notice,
            kills: s.kills.iter().map(|(k, v)| (*k, *v)).collect(),
            offers: st.offers.clone(),
            next_offer: st.next_offer,
            messages: st.messages.iter().rev().take(300).rev().cloned().collect(),
            library: st.brain.library.clone(),
            desk: crate::life::post::Satchel { taken: st.taken.iter().copied().collect(), ..s.satchel() },
            leashes: st.leashes.clone(),
            canister: st.canister.clone(),
            stands: s.stands.clone(),
            nests: s.nests.clone(),
            nested: true,
            creative: st.creative,
            decree: s.decree,
            gifts: st.gifts,
            councils: s.councils.clone(),
            surveyors: s.surveyors.clone(),
            made_do: s.land.made_do.read().iter().map(|(k, v)| (*k, v.clone())).collect(),
            care: s.land.care.read().iter().map(|(k, v)| (*k, *v)).collect(),
            mine: s.mine.iter().copied().collect(),
            away: s.away.iter().map(|(k, v)| (*k, v.clone())).collect(),
            fetching: s.fetching.iter().map(|(k, v)| (*k, *v)).collect(),
            parties: s.parties.clone(),
            pitched: st.pitched.iter().map(|(k, v)| (*k, v.clone())).collect(),
            treks: s.treks.clone(),
            unsaid: s.unsaid.clone(),
            worked: s.land.worked.read().iter().map(|(k, v)| (*k, v.clone())).collect(),
            felled: s.land.felled.read().iter().map(|(k, t)| (*k, *t)).collect(),
            lost: s.lost.clone(),
            next_trek: s.next_trek,
            next_find: s.next_find,
            camps: s.camps.clone(),
            whispers: s.whispers.clone(),
            tracks: s.tracks.iter().map(|(k, v)| (*k, *v)).collect(),
            journals: s.journals.clone(),
            pacts: s.pacts.iter().map(|(k, v)| (*k, *v)).collect(),
            nose: Some(s.nose.clone()),
            back_since: s.back_since.iter().map(|(k, v)| (*k, *v)).collect(),
            told: s.told.clone(),
            bearings: s.bearings.clone(),
            wide: s.land.map.side as u32,
            fleet: s.fleet.ledger(),
            ajar: s.ajar.iter().copied().collect(),
            mores: s.mores.clone(),
            done: s.done.iter().map(|(k, v)| (*k, v.clone())).collect(),
            armed: true,
            bedded: true,
            mills: true,
            mills_drawn: crate::civ::own::mill::numbers::DRAWN,
            droids: true,
            heads: true,
            bells: s.bells_looked_into(),
            manned: true,
            emptied: s.emptied(),
            pack: s.pack.clone(),
            tales: s.tales.clone(),
            unsettled: s.unsettled.clone(),
            works: s.works.clone(),
            custody: s.custody.clone(),
            wrought: s.wrought.values().cloned().collect(),
            next_wrought: s.next_wrought,
        },
        land,
        map: atlas::Survey::of(&s.land),
        edition: s.land.edition(),
        weather: None,
        minds: st.folders(),
    }
}

/// Remembers what is already on disk, so that a second save writes only what changed.
#[derive(Default)]
pub struct Keeper {
    pub dir: PathBuf,
    wrote: FxHashMap<Id, (u64, PathBuf)>,
    chronicle: u64,
    /// which edition of the map is on disk, if this keeper put it there
    drawn: Option<u32>,
}

fn write(p: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    // written beside, then moved over, so that a power cut leaves the old one whole
    let t = p.with_extension("part");
    fs::write(&t, bytes).map_err(|e| format!("{}: {e}", t.display()))?;
    fs::rename(&t, p).map_err(|e| format!("{}: {e}", p.display()))
}
fn text<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(|e| e.to_string())
}
fn tidy(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '\'') { c } else { '_' }).collect()
}

impl Keeper {
    pub fn new(dir: impl Into<PathBuf>) -> Keeper {
        Keeper { dir: dir.into(), ..Default::default() }
    }

    /// Where a person's file belongs. The dead lie apart.
    fn shelf(&self, h: &History, p: &Person) -> PathBuf {
        let town = h.places.get(p.town as usize).map_or("nowhere".into(), |t| tidy(&t.name));
        let d = self.dir.join("npcs").join(format!("{:03} {town}", p.town));
        let d = if p.alive() { d } else { d.join("graves") };
        d.join(format!("{} {}.json", p.id, tidy(&names::full(p.culture, &p.given, &p.family))))
    }

    /// Write a copy out. Returns how many people had changed.
    pub fn write(&mut self, c: &Copy_) -> Result<usize, String> {
        fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let h = text(&c.history.until(c.map.towns.len()))?;
        let k = hash_str(1, &String::from_utf8_lossy(&h));
        if k != self.chronicle {
            write(&self.dir.join("history.json"), &h)?;
            self.chronicle = k;
        }
        // towns do not move: once is enough, until somebody adds to one
        let atlas = self.dir.join("towns.lz4");
        if !atlas.exists() || self.drawn.unwrap_or(0) != c.edition {
            write(&atlas, &atlas::write(&c.map)?)?;
            self.drawn = Some(c.edition);
        }
        write(&self.dir.join("society.json"), &text(&c.books)?)?;
        write(&self.dir.join("economy.json"), &text(&c.lots)?)?;
        let land = bincode::serialize(&c.land).map_err(|e| e.to_string())?;
        write(&self.dir.join("land.bin"), &lz4_flex::compress_prepend_size(&land))?;
        if let Some(w) = &c.weather {
            write(&self.dir.join("weather.lz4"), &lz4_flex::compress_prepend_size(&text(w)?))?;
        }
        let mut n = 0;
        for p in &c.people {
            if p.id == 0 {
                continue;
            }
            let t = serde_json::to_string(p).map_err(|e| e.to_string())?;
            let k = hash_str(2, &t);
            let at = self.shelf(&c.history, p);
            let old = self.wrote.get(&p.id);
            if old.is_some_and(|o| o.0 == k && o.1 == at) {
                continue;
            }
            write(&at, t.as_bytes())?;
            if let Some(o) = old.filter(|o| o.1 != at) {
                let _ = fs::remove_file(&o.1);
            }
            self.wrote.insert(p.id, (k, at));
            n += 1;
        }
        // (what is in there may be from a later hour than the world, if the lights go out now: it is held against the clock when it is opened)
        for m in &c.minds {
            m.write()?;
        }
        // last of all, so that a half-written world never shows on the title page
        write(&self.dir.join("world.json"), &serde_json::to_vec_pretty(&c.card).map_err(|e| e.to_string())?)?;
        Ok(n)
    }

    fn read<T: DeserializeOwned>(&self, name: &str) -> Result<T, String> {
        let p = self.dir.join(name);
        let b = fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", p.display()))
    }
    pub fn card(&self) -> Result<Card, String> {
        self.read("world.json")
    }
    pub fn history(&self) -> Result<History, String> {
        self.read("history.json")
    }
    /// The land, with its towns as they were when this world began. A world put away before
    /// they were kept is laid out afresh, by the same planner that made it.
    pub fn land(&self, map: Arc<Map>, say: &(dyn Fn(&str, f32) + Sync)) -> Result<Land, String> {
        let mut h = self.history()?;
        let old = match fs::read(self.dir.join("towns.lz4")) { Ok(b) => Some(atlas::read(&b)?), Err(_) => None };
        // (the chronicle is put down before the map is. If the lights went out in between, it speaks of a place that has never
        // been drawn, and everything else in the folder is from before it was founded: so it was not)
        if let Some(n) = old.as_ref().map(|o| o.0.len()).filter(|n| h.places.len() > *n) {
            h = h.until(n);
            h.since = h.since.iter().filter(|e| e.place.is_none_or(|p| (p as usize) < n)).cloned().collect();
        }
        // (a world put away before its places had anything to tell)
        crate::civ::annals::reckon(&mut h, &map);
        match old {
            Some((towns, roads)) => Land::again(map, h, towns, roads),
            None => Ok(Land::settle(map, h, say)),
        }
    }

    /// The weather as it was left. A world put away before it was kept, or one on another size of map,
    /// gets a new sky.
    pub fn weather(&self) -> Option<Weather> {
        let b = lz4_flex::decompress_size_prepended(&fs::read(self.dir.join("weather.lz4")).ok()?).ok()?;
        serde_json::from_slice::<Weather>(&b).ok().filter(Weather::whole)
    }

    /// Everybody, from their own files.
    fn souls(&mut self) -> Result<Vec<Person>, String> {
        let mut files = vec![];
        let root = self.dir.join("npcs");
        let mut dirs = vec![root];
        while let Some(d) = dirs.pop() {
            for e in fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?.flatten() {
                let p = e.path();
                if p.is_dir() { dirs.push(p) } else if p.extension().is_some_and(|x| x == "json") { files.push(p) }
            }
        }
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 12);
        let parts: Vec<Result<Vec<(Person, u64, PathBuf)>, String>> = std::thread::scope(|s| {
            let hs: Vec<_> = files
                .chunks(files.len().div_ceil(n).max(1))
                .map(|c| {
                    s.spawn(move || {
                        c.iter()
                            .map(|p| {
                                let t = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
                                let q: Person = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
                                Ok((q, hash_str(2, &t), p.clone()))
                            })
                            .collect()
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap_or(Err("a reader gave up".into()))).collect()
        });
        let mut v: Vec<Person> = vec![];
        for part in parts {
            for (p, k, at) in part? {
                self.wrote.insert(p.id, (k, at));
                v.push(p);
            }
        }
        v.sort_by_key(|p| p.id);
        // two files for one person: the later one wins, which after sorting is either
        v.dedup_by_key(|p| p.id);
        Ok(v)
    }

    /// Bring a world back onto its stage.
    pub fn open(&mut self, land: Arc<Land>, store: Arc<Store>) -> Result<Stage, String> {
        let card = self.card()?;
        let b: Books = self.read("society.json")?;
        let lots: Vec<((u16, u16), Firm)> = self.read("economy.json")?;
        let mut lots: Lots = lots.into_iter().collect();
        let souls = self.souls()?;
        // person nought is nobody, and has no file
        let last = souls.last().map_or(0, |p| p.id);
        let mut nobody = souls.first().cloned().ok_or("Nobody lives there.")?;
        nobody.id = 0;
        nobody.died = Some(0.0);
        let mut people = vec![nobody.clone(); last as usize + 1];
        for (i, p) in people.iter_mut().enumerate() {
            p.id = i as Id;
        }
        for mut p in souls {
            // (in worlds from before, some knew a relative twice over: once as family, and once
            // again as a friend. Family is what they looked up first, so that is what holds)
            let mut met = FxHashSet::default();
            p.ties.retain(|t| met.insert(t.who));
            let i = p.id as usize;
            people[i] = p;
        }
        // plots built on since the beginning are no longer empty
        *land.gone.lock() = b.gone.into_iter().collect();
        *land.made_do.write() = b.made_do.into_iter().collect();
        *land.care.write() = b.care.into_iter().collect();
        *land.worked.write() = b.worked.into_iter().collect();
        *land.felled.write() = b.felled.into_iter().collect();
        if !b.droids {
            // a world from before anybody was made: they have been there all the time, and nobody thought to mention it
            crate::life::made::populate(&land, &mut people, &mut lots, &b.clock, card.seed);
        }
        if !b.heads {
            // (nor whoever it was that saw to the lamps)
            crate::life::comedown::people_the_places(&land, &mut people, &lots, &b.clock, card.seed);
        }
        if !b.works.stocked {
            // (and nobody had looked in at the window)
            crate::life::bay::open_houses(&land, &mut people, &mut lots, &b.clock, card.seed);
        }
        if !b.manned {
            // (and there were many tills and terminals, and hardly anybody in them)
            crate::life::comedown::and_more(&land, &mut people, &lots, &b.clock, card.seed, &b.emptied, &b.bells);
        }
        let mut soc = Society::restore(land, b.clock, people, lots, card.seed, b.errands);
        soc.look_into_bells(b.bells);
        soc.have_been_emptied(b.emptied);
        soc.nets = b.nets;
        // (minds put away before there were as many senses, or as many things to want)
        soc.nets.iter_mut().for_each(|n| n.fit());
        if b.eyes.len() == soc.eyes.len() {
            soc.eyes = b.eyes;
        }
        if b.councils.len() == soc.councils.len() && b.surveyors.len() == soc.surveyors.len() {
            (soc.councils, soc.surveyors) = (b.councils, b.surveyors);
        }
        (soc.mine, soc.away, soc.fetching) = (b.mine.into_iter().collect(), b.away.into_iter().collect(), b.fetching.into_iter().collect());
        soc.parties = b.parties;
        soc.unsaid = b.unsaid;
        (soc.treks, soc.lost, soc.next_trek, soc.next_find, soc.camps, soc.whispers, soc.journals) = (b.treks, b.lost, b.next_trek, b.next_find, b.camps, b.whispers, b.journals);
        soc.storming = soc.treks.iter().any(|t| t.leg == crate::life::trek::Leg::Fall);
        (soc.tracks, soc.pacts) = (b.tracks.into_iter().collect(), b.pacts.into_iter().collect());
        (soc.back_since, soc.told, soc.bearings) = (b.back_since.into_iter().collect(), b.told, b.bearings);
        if let Some(n) = b.nose {
            soc.nose = n;
        }
        for (t, mut o) in soc.towns.iter_mut().zip(b.towns) {
            // who lives where is worked out afresh; the rest is as it was
            (o.folk, o.uses) = (std::mem::take(&mut t.folk), std::mem::take(&mut t.uses));
            if o.yard == Default::default() {
                // (put away before there were yards)
                o.yard = std::mem::take(&mut t.yard);
            }
            *t = o;
        }
        soc.raise_sites();
        soc.mend_places();
        soc.notable = b.notable;
        soc.known = b.known.into_iter().collect::<FxHashSet<_>>();
        let side = soc.land.map.side as u32;
        for (i, v) in b.trail {
            let i = i % b.wide + i / b.wide * side;
            if let Some(t) = soc.trail.get_mut(i as usize) {
                *t = v;
            }
        }
        (soc.owed, soc.owed_t) = (b.owed, b.owed_t);
        soc.culled = b.culled.into_iter().collect();
        soc.wild = b.wild;
        soc.strains = b.strains;
        (soc.premises, soc.next_room, soc.fresh) = (b.premises, b.next_room, b.fresh);
        (soc.notices, soc.next_notice, soc.kills) = (b.notices, b.next_notice, b.kills.into_iter().collect());
        soc.ajar = b.ajar.into_iter().collect();
        soc.mores = b.mores;
        soc.done = b.done.into_iter().collect();
        if b.fleet.stocked {
            soc.fleet = crate::life::drive::Fleet::restore(b.fleet);
            soc.fleet.all_roads(&soc.land);
        } else {
            // a world from before anybody owned a cart
            soc.fleet.stock(&soc.land, &mut soc.people, &soc.clock);
        }
        let patches: Vec<Patch> = match fs::read(self.dir.join("land.bin")) {
            Ok(v) => lz4_flex::decompress_size_prepended(&v).map_err(|e| e.to_string()).and_then(|v| bincode::deserialize(&v).map_err(|e| e.to_string()))?,
            Err(_) => vec![],
        };
        // (where there was a yard there is a works; and where there was a works that was drawn otherwise there is one as it is drawn today)
        let yards = (!b.mills || b.mills_drawn != crate::civ::own::mill::numbers::DRAWN).then(|| crate::life::mill::once::Over::new(&soc.land));
        let mut left = vec![];
        for p in patches {
            let mut c = Column::empty(p.at.0, p.at.1);
            for (i, s) in p.sec.iter().take(SECTIONS).enumerate() {
                c.sec[i] = unslab(s);
            }
            c.props = p.props;
            c.edited = true;
            c.rebuild_top();
            if let Some(y) = &yards { left.extend(y.over(&mut c)); }
            store.insert(c);
        }
        let mut st = Stage::new(soc, store);
        st.chests = b.chests.into_iter().collect();
        st.things = b.things;
        if let Some(h) = b.hand {
            st.crew.hand = h;
        }
        (st.next_thing, st.next_prop) = (b.next_thing, b.next_prop);
        // machines do not wait about for anybody to come back
        st.herd = b.herd.into_iter().filter(|c| !c.kind().machine).collect();
        for c in &mut st.herd {
            if c.owner == PLAYER && c.pen == 0.0 {
                c.pen = -1.0;
            }
            c.look = c.pos + Vec3::Y;
        }
        st.pens = b.pens.into_iter().collect();
        st.cells = b.cells.into_iter().collect();
        st.next_beast = b.next_beast;
        st.ropes = b.ropes;
        st.bonds = b.bonds.into_iter().collect();
        (st.offers, st.next_offer, st.messages) = (b.offers, b.next_offer, b.messages);
        st.brain.library = b.library.grown();
        st.taken = b.desk.taken.iter().copied().collect();
        st.soc.unpack(b.desk);
        st.pitched = b.pitched.into_iter().collect();
        st.grades = b.grades.into_iter().collect();
        (st.sown, st.beds) = (b.sown.into_iter().collect(), b.beds);
        if !b.bedded {
            // (every one of them used to be out by one)
            st.beds.iter_mut().for_each(|q| q.prop += 1);
        }
        // those in capsules are nowhere, and the diary is to leave them be
        for c in &b.canister {
            st.soc.drop_errand(c.who);
            st.soc.live.insert(c.who);
        }
        for l in &b.leashes {
            st.bonds.insert(l.who, Bound::Led);
        }
        st.soc.decree = b.decree;
        st.soc.stands = b.stands;
        st.soc.nests = b.nests;
        (st.canister, st.leashes, st.creative, st.gifts) = (b.canister, b.leashes, b.creative, b.gifts);
        st.release_the_young();
        (st.soc.pack, st.soc.tales, st.soc.unsettled) = (b.pack, b.tales, b.unsettled);
        st.soc.works = crate::life::works::Works { stocked: true, ..b.works };
        st.soc.custody = b.custody;
        st.soc.wrought = b.wrought.into_iter().map(|w| (w.no, w)).collect();
        st.soc.next_wrought = b.next_wrought;
        // (numbers are only good for one world)
        bloom_arms::of::forget();
        st.soc.wrought.values().for_each(|w| w.tells_the_gunsmith());
        if !b.armed {
            // a world from before any two swords were different
            st.name_the_arms();
        }
        if !b.mills {
            st.the_yards_are_works(left);
            // (the atlas is written anew, with what there is in those houses now)
            self.drawn = Some(u32::MAX);
        } else if yards.is_some() {
            st.the_works_are_drawn_anew(left);
            self.drawn = Some(u32::MAX);
        }
        if !b.nested {
            // (a world from before they had come. They come now)
            st.soc.the_nests_come();
        }
        st.spread_tales();
        st.welcome();
        Ok(st)
    }
}

#[cfg(test)]
mod tests {
    use crate::civ::history::Settlement;
    use super::*;
    use crate::life::society::tests::world;
    use crate::world::block::*;

    #[test]
    fn a_world_kept_and_opened_again() {
        let dir = std::env::temp_dir().join(format!("bloom-save-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut s = world(5);
        s.advance(s.clock.t + 700.0);
        let land = s.land.clone();
        // something half built, and a plot that has been filled
        let (town, plots) = land.towns.iter().enumerate().find_map(|(i, t)| { let v: Vec<u16> = t.lots.iter().enumerate().filter(|l| l.1.plot > 0).map(|l| l.0 as u16).collect(); (v.len() > 4).then_some((i as u16, v)) }).expect("a town with plots");
        s.break_ground(town, plots[0], 0.4);
        s.labour_on(town, Some(plots[0]), 120.0);
        land.gone.lock().remove(&(town, plots[4]));
        let store = Arc::new(Store::default());
        let mut c = Column::empty(3, -4);
        c.set(5, 70, 6, st(OAK, 3));
        c.set(6, 70, 6, GLASS);
        c.edited = true;
        store.insert(c);
        store.insert(Column::empty(9, 9));
        let mut st = Stage::new(s, store);
        // a hole that somebody has dug a long way off, and a tree that is no more
        st.soc.land.felled.write().insert((200, -43), 7.5);
        st.soc.land.worked.write().insert((31, -7), vec![([1000, 61, -210], AIR), ([1001, 61, -210], AIR)]);
        st.chests.insert((1, 2, 3), Bag::sized(27));
        st.beds.push(crate::life::plant::Bed { prop: 42, strain: 1, since: 7.5, cell: (3, -4) });
        let cow = st.spawn(crate::life::beast::COW, Vec3::new(100.0, 70.0, -90.0), 7);
        st.beast_mut(cow).expect("a cow").owner = PLAYER;
        st.spawn(crate::life::beast::HOUND, Vec3::new(104.0, 70.0, -90.0), 7);
        st.tie(crate::life::ropes::End::At(Vec3::ZERO), crate::life::ropes::End::At(Vec3::Y), 2.0, true);
        // somebody in a capsule, somebody with a good deal on their mind, and a talk to go back to
        let kept = 77;
        let at = st.soc.p(kept).at;
        st.soc.live.insert(kept);
        st.soc.drop_errand(kept);
        st.canister.push(crate::life::capsule::Capsule { who: kept, when: st.soc.clock.t, at, follows: 0 });
        {
            use crate::life::{aware::Plight, law::*, person::*};
            let now = st.soc.clock.t;
            let p = st.soc.p_mut(4000);
            p.keep_word(now, Voice::You, "Hello.");
            p.keep_word(now, Voice::Them, "Hello yourself.");
            p.plight = Some(Box::new(Plight { sure: 0.7, by: PLAYER, ..Default::default() }));
            p.word = Some(Word { m: Memory { when: now, act: Deed::Stole, by: 9001, to: 0, place: 0, feel: -0.4, sure: 1.0, from: 0, note: String::new() }, at, ring: false, tried: 1 });
            p.fate = Fate { deathless: true, ..Default::default() };
            st.soc.towns[town as usize].book.push(Charge { who: 9001, act: Deed::Stole, to: 0, when: now, at, by: 4000, filed: now, price: 12.0, done: false });
        }
        (st.creative, st.soc.decree.sated) = (true, true);
        // somebody who hangs in the light over a plate, turned a good way round, and how it is set
        let hung_up = st.soc.people.iter().find(|p| p.id > 300 && p.alive() && !p.made() && p.adult(&st.soc.clock) && p.role != crate::life::person::Role::Stock).expect("somebody").id;
        {
            use crate::life::{fast::By, stand::{Setting, Standing}};
            let q = crate::world::props::Prop { id: 0x8000_0009, kind: crate::world::props::p::DISPLAY_STAND, pos: [102.5, 70.0, -92.5], yaw: 0.5, culture: 0, tier: 0, seed: 1, fill: 0.0, owner: PLAYER };
            let set = Setting { spin: -21.0, hue: 0.78, plate: "Not for sale".into(), ..Default::default() };
            st.soc.stands.push(Standing { set, who: hung_up, by: PLAYER, since: 3.5, round: 123.0, pace: -21.0, up: 0.45, ..Standing::new(&q) });
            st.soc.p_mut(hung_up).fast = Some(By::Stand(q.id));
            st.store.col(3, -4).expect("there").write().props.push(q);
        }
        // a cart that has been about, a bicycle that is no more, and a boat among the furniture
        let mine = st.soc.fleet.all.values().find(|v| v.spec().cargo > 9 && v.owner > PLAYER).map(|v| v.id).expect("a cart");
        st.soc.fleet.give(mine, PLAYER);
        {
            let v = st.soc.fleet.get_mut(mine).expect("still");
            (v.pos, v.far, v.harm.front, v.harm.lamps) = (Vec3::new(12.5, 70.0, -8.25), 375.0, 0.5, 1);
            v.unpack().give(crate::life::item::SCRAP, 7);
        }
        let lost = st.soc.fleet.all.values().find(|v| v.make == crate::life::drive::Make::Bicycle).map(|v| v.id).expect("a bicycle");
        st.soc.fleet.scrap(lost);
        let boat = crate::world::props::Prop { id: 0x8000_0005, kind: crate::world::props::p::BOAT, pos: [100.5, 71.0, -90.5], yaw: 0.5, culture: 7, tier: 1, seed: 9, fill: 0.0, owner: 0 };
        st.store.col(3, -4).expect("there").write().props.push(boat.clone());
        // a letter in the post, a page that has been read, something on somebody's conscience, and a bill that only hangs there for now
        let letter = st.soc.take_up_pen(4000, crate::life::pen::Why::Chat, crate::life::pen::Matter { to: PLAYER, ..Default::default() }, crate::life::post::Spot::Waiting(town), None);
        st.brain.library.keep((77, crate::world::props::p::BOOK), crate::life::pen::Page { title: "Kept".into(), text: "And found again.".into(), ..Default::default() });
        st.brain.library.read.insert((77, crate::world::props::p::BOOK));
        st.soc.guilt.push(crate::life::post::Guilt { who: 4000, to: 9001, when: st.soc.clock.t, act: crate::life::person::Deed::Stole, what: "it was I".into() });
        (st.soc.clues, st.soc.truths, st.soc.dug) = (vec![3, 5], vec![5], vec![5]);
        let bill = 0x7A00_0002;
        assert!(crate::life::papers::hung(bill));
        st.store.col(3, -4).expect("there").write().props.push(crate::world::props::Prop { id: bill, kind: crate::world::props::p::BILL, pos: [101.5, 71.0, -91.5], yaw: 0.0, culture: 1, tier: 1, seed: 9, fill: 1.0, owner: 0 });
        // an android that has been through something, one that is only a head by now and goes about in somebody's bag, and an arm
        // in every sort of place an arm may be
        let tin: Vec<_> = st.soc.people.iter().filter(|p| p.alive() && p.made() && !p.put()).map(|p| p.id).take(2).collect();
        {
            use crate::droid::{Berth, Change, Limb, Lump, Past, Seat};
            use crate::life::item::Stack;
            let t = st.soc.clock.t;
            let mut hers = |s: Seat| { let d = st.soc.p_mut(tin[0]).droid.as_deref_mut().expect("made"); let l = d.take(s).expect("it was there"); d.remember(Past { when: t, what: Change::Lost, seat: Some(s), limb: Some(l.limb), by: 4000 }); Stack::part(l) };
            let (arm, leg) = (hers(Seat::ArmL), hers(Seat::LegR));
            st.refit(tin[0]);
            st.drop_at(arm.clone(), Vec3::new(3.0, 70.0, 4.0), Vec3::ZERO);
            assert!(st.soc.p_mut(4000).bag.add(leg).is_none() && st.chests.get_mut(&(1, 2, 3)).expect("there").add(arm).is_none());
            let d = st.soc.p_mut(tin[1]).droid.as_deref_mut().expect("made");
            let (body, head) = (d.take(Seat::Torso).expect("a body"), d.head);
            let shop = *st.soc.lots.keys().min().expect("a lot");
            st.soc.lots.get_mut(&shop).expect("there").stock.slots.push(Some(Stack::part(body)));
            st.put_android(tin[1], Berth::Bagged(4000), Vec3::ZERO);
            st.soc.p_mut(4000).bag.slots.push(Some(Stack::part(head.into())));
            // something left to be mended, somebody who is saving up, an arm on its way up the belt, and what was done to somebody while nobody was in
            use crate::life::{bay, owners, scrap, works};
            let arm = Lump::from(Limb { grade: 2, wear: 31, ..Limb::new(crate::droid::Class::Labor, 0, Seat::ArmL, 77) });
            let w = &mut st.soc.works;
            w.next += 1;
            w.jobs.push(bay::Job { id: w.next, lot: shop, who: 1, what: bay::Held::Part(arm), ask: bay::Ask::Mend(4), coins: 9.0, hours: 1.4, left: 0.6, taken: t, hands: 0, stand: 0, kind: 0, at: [0.0; 3], yaw: 0.0, slot: 3, wake: false, way: 0.0 });
            w.wants.insert(tin[0], owners::Want { aim: owners::Aim::Fill, whom: tin[0], seat: Some(Seat::ArmL), much: 0.3, coins: 20.0, since: t, tried: 1 });
            w.belt.push((shop, scrap::Load::Part(arm)));
            w.unfelt.push(works::Unfelt { id: tin[0], by: 4000, what: Change::Lost, at: Seat::ArmL, limb: arm.limb, own: 0.5 });
            // (and the watch has it, for something that it has done)
            st.soc.custody.push(crate::life::custody::Custody { who: tin[0], lot: shop, at: [1.5, 64.0, 2.5], by: 4000, act: crate::life::person::Deed::Hit, to: 9001, since: t, due: 15.0, till: t + 900.0, grave: false, told: true, tried: 1 });
        }
        let fleet = (st.soc.fleet.all.len(), st.soc.fleet.trips.len());
        assert!(fleet.0 > 500 && fleet.1 > 0);
        let t = std::time::Instant::now();
        // and one who knows somebody twice, as people did in worlds begun some time ago
        let twice = { let t = st.soc.p(4000).ties[0]; crate::life::person::Tie { kin: crate::life::person::Kin::Friend, like: -0.9, ..t } };
        st.soc.p_mut(4000).ties.push(twice);
        let mut c = copy(&st, "Oakacre", false);
        eprintln!("copied in {:?}", t.elapsed());
        assert_eq!(c.card.version, VERSION, "a new world stands on new ground");
        let mut sky = Weather::new(&st.soc.land.map);
        sky.spin_up(&st.soc.clock);
        sky.snow[77] = 1.25;
        c.weather = Some(sky);
        let mut k = Keeper::new(&dir);
        let t = std::time::Instant::now();
        let n = k.write(&c).expect("written");
        eprintln!("{n} people written in {:?}", t.elapsed());
        assert!(n > 10_000);
        assert_eq!(k.write(&c).expect("again"), 0, "nothing changed, so nothing is written");

        let mut k2 = Keeper::new(&dir);
        assert_eq!(k2.card().expect("a card"), c.card);
        let sky = k2.weather().expect("the weather was kept");
        assert_eq!((sky.snow[77], &sky.temp), (1.25, &c.weather.as_ref().expect("put there above").temp));
        let store = Arc::new(Store::default());
        let t = std::time::Instant::now();
        // (the same land is opened again: what is written on it has to come out of the books and not from there)
        let (dug, cut) = (std::mem::take(&mut *st.soc.land.worked.write()), std::mem::take(&mut *st.soc.land.felled.write()));
        land.worked.write().clear();
        land.felled.write().clear();
        let mut s2 = k2.open(land, store.clone()).expect("opened");
        eprintln!("opened in {:?}", t.elapsed());
        assert!(dug.len() == 1 && *s2.soc.land.worked.read() == dug, "a hole that was dug is a hole");
        assert!(cut.len() == 1 && *s2.soc.land.felled.read() == cut);
        assert_eq!(s2.soc.people.len(), st.soc.people.len());
        assert_eq!(st.soc.p_mut(4000).ties.pop(), Some(twice));
        for id in [2u32, 77, 4000, 9001] {
            let (a, b) = (st.soc.p(id), s2.soc.p(id));
            assert_eq!((&a.given, &a.genome, a.born, a.ties.len(), &a.wear, a.memory.len()), (&b.given, &b.genome, b.born, b.ties.len(), &b.wear, b.memory.len()));
            assert_eq!(st.soc.errands[id as usize], s2.soc.errands[id as usize]);
        }
        // ---- those who were made are what they were, down to whose arm that is; and one of them is where the bag is
        assert!(st.soc.people.iter().zip(&s2.soc.people).all(|(a, b)| a.droid == b.droid && a.house == b.house && a.dream == b.dream));
        let lumps = |s: &Stage| s.soc.people.iter().skip(1).flat_map(|p| p.bag.iter()).chain(s.things.iter().map(|t| &t.stack)).chain(s.chests.values().flat_map(|b| b.iter())).filter_map(|s| s.lump.as_deref().copied()).chain(s.soc.lots.values().flat_map(|f| f.stock.iter()).filter_map(|s| s.lump.as_deref().copied())).collect::<Vec<_>>();
        // (in no order: a town is not kept in one)
        let sorted = |s: &Stage| { let mut v = lumps(s); v.sort_by_key(|l| (l.limb.seed, l.key())); v };
        let hung = |s: &Stage| s.soc.lots.values().filter(|f| crate::life::bay::is_house(f.trade)).flat_map(|f| f.stock.iter()).filter(|x| x.lump.is_some()).count();
        assert!(hung(&st) > 60 && lumps(&st).len() >= 5 + hung(&st) && lumps(&st).iter().filter(|l| l.limb.soul == tin[1]).count() == 1);
        assert_eq!(sorted(&st), sorted(&s2));
        {
            let (a, b) = (&st.soc.works, &s2.soc.works);
            assert!(b.stocked && a.jobs.len() == b.jobs.len() && !a.jobs.is_empty() && a.jobs == b.jobs && a.wants == b.wants && a.belt == b.belt && a.unfelt == b.unfelt && (a.next, a.seen) == (b.next, b.seen));
        }
        assert_eq!((s2.soc.custody.len(), &s2.soc.custody), (1, &st.soc.custody), "it is still in the cell");
        assert_eq!((&s2.soc.stands, s2.soc.p(hung_up).fast), (&st.soc.stands, st.soc.p(hung_up).fast), "and whoever hung in the light still hangs there");
        assert_eq!(s2.soc.whereabouts(hung_up), s2.soc.stands[0].has_them_at().0);
        assert!(s2.soc.p(tin[1]).put() && s2.soc.whereabouts(tin[1]) == s2.soc.whereabouts(4000) && s2.soc.p(tin[0]).droid.as_ref().is_some_and(|d| d.lacks().count() >= 2));
        assert_eq!(store.get(3 * 32 + 5, 70, -4 * 32 + 6), Some(crate::world::block::st(OAK, 3)));
        {
            let f = &s2.soc.fleet;
            assert_eq!((f.all.len(), f.trips.len()), fleet);
            let (a, b) = (st.soc.fleet.get(mine).expect("the old one"), f.get(mine).expect("the same cart"));
            assert_eq!((a.make, a.pos, a.far, a.harm, a.owner, a.cargo.count(crate::life::item::SCRAP), a.title()), (b.make, b.pos, b.far, b.harm, b.owner, b.cargo.count(crate::life::item::SCRAP), b.title()));
            assert!(f.of(PLAYER) == [mine] && f.get(lost).is_none() && f.gone.contains(&lost));
            // the boat is a boat again, and nobody's furniture
            let c = store.col(3, -4).expect("kept");
            assert!(c.read().props.iter().all(|q| q.kind != crate::world::props::p::BOAT) && c.read().wheels.iter().any(|q| q.id == boat.id && q.kind == boat.kind));
        }
        assert!(store.col(9, 9).is_none(), "untouched ground is not kept");
        assert_eq!(s2.chests.len(), 1);
        assert_eq!(s2.beds, st.beds);
        assert_eq!((s2.soc.leaf(letter), s2.soc.next_leaf), (st.soc.leaf(letter), st.soc.next_leaf), "the letter is still waiting");
        assert_eq!((&s2.soc.guilt, &s2.soc.clues, &s2.soc.truths, &s2.soc.dug), (&st.soc.guilt, &st.soc.clues, &st.soc.truths, &st.soc.dug));
        assert!(s2.brain.library.get((77, crate::world::props::p::BOOK)).is_some_and(|g| g.text == "And found again.") && s2.brain.library.read.len() == 1);
        assert!(s2.store.cols.read().values().all(|c| c.read().props.iter().all(|q| q.id != bill)), "and nobody has built the bill into the ground");
        assert_eq!(s2.herd.iter().map(|c| (c.id, c.owner)).collect::<Vec<_>>(), [(cow, PLAYER)], "the cow is kept, the machine is not");
        assert_eq!(s2.herd[0].genes, st.herd[0].genes);
        assert!(s2.ropes.len() == 1 && s2.ropes[0].chain);
        assert!(s2.kept(kept) && s2.soc.errands[kept as usize].is_none() && s2.creative && s2.soc.decree.sated);
        {
            let (a, b) = (st.soc.p(4000), s2.soc.p(4000));
            assert_eq!((&a.words, &a.word, a.fate, a.plight.as_ref().map(|q| (q.sure, q.by)), a.haunts.len()), (&b.words, &b.word, b.fate, b.plight.as_ref().map(|q| (q.sure, q.by)), b.haunts.len()));
            assert_eq!(s2.soc.towns[town as usize].book, st.soc.towns[town as usize].book);
            assert!(!a.haunts.is_empty(), "nobody knows their way about");
        }
        s2.swing_ropes(0.05);
        let site = &s2.soc.towns[town as usize].sites[0];
        assert!(site.lot == plots[0] && site.done > 0.0);
        assert_eq!(s2.soc.land.rising.read()[&(town, plots[0])].laid.iter().filter(|b| **b).count(), 120);
        assert!(s2.soc.land.stands((town, plots[4])) && !s2.soc.land.stands((town, plots[1])));
        // every weapon is the one it was, whoever has it, and so is what is told of them
        let arms = |s: &Stage| {
            let on = s.soc.people.iter().skip(1).flat_map(|p| p.bag.iter().filter_map(move |q| q.piece.map(|x| ((p.id, 0u16), q.data, x, p.on_loan(q)))));
            let mut v: Vec<_> = on.chain(s.soc.lots.iter().flat_map(|(l, f)| f.stock.iter().filter_map(move |q| q.piece.map(|x| ((l.0 as u32, l.1 + 1), q.data, x, false))))).collect();
            v.sort_by_key(|q| (q.0, q.2.class as u8, q.2.seed));
            v
        };
        let was = arms(&st);
        assert!(was.len() > 2500 && was == arms(&s2));
        assert_eq!((&st.soc.pack, &st.soc.tales, &st.soc.unsettled), (&s2.soc.pack, &s2.soc.tales, &s2.soc.unsettled));
        // and life goes on from where it stopped
        let to = s2.soc.clock.t + 600.0;
        assert!(s2.soc.advance(to) > 500);
        assert_eq!(k2.write(&copy(&s2, "Oakacre", false)).map(|n| n > 100), Ok(true));
        // the lights go out between the chronicle and the map: it speaks of a village that has never been drawn
        let h = k2.history().expect("readable");
        let n = h.places.len();
        let extra = Settlement { id: n as u16, name: "Never Drawn".into(), ..h.places[0].clone() };
        h.places.push(extra);
        fs::write(dir.join("history.json"), serde_json::to_vec(&h).expect("json")).expect("written");
        let again = Keeper::new(&dir).land(s2.soc.land.map.clone(), &|_, _| {}).expect("it can be opened all the same");
        assert_eq!((again.towns.len(), again.history.places.len()), (n, n));
        // ---- the same world, as it would have been put away before any two swords were different, and when a bed of flowers went by
        // the number before its own
        let mut old = copy(&s2, "Oakacre", false);
        (old.books.armed, old.books.tales) = (false, vec![]);
        (old.books.bedded, old.books.beds[0].prop) = (false, 41);
        let plain = |b: &mut Bag| b.slots.iter_mut().flatten().filter(|s| s.piece.is_some()).for_each(|s| *s = crate::life::item::Stack::new(if s.id < crate::life::item::COLLAR { s.id } else { crate::life::item::SPEAR }, 1));
        old.people.iter_mut().for_each(|p| { p.lore = Default::default(); plain(&mut p.bag) });
        old.lots.iter_mut().for_each(|l| plain(&mut l.1.stock));
        k2.write(&old).expect("written over it");
        let land = s2.soc.land.clone();
        let mut again = [0, 1].map(|_| Keeper::new(&dir).open(land.clone(), Arc::default()).expect("an old world opens"));
        let v = again.each_ref().map(arms);
        assert!(v[0].len() > 2500 && v[0] == v[1], "and the same ones every time");
        assert_eq!(again[0].beds, st.beds, "the flower is found again");
        assert!(again[0].soc.people.iter().skip(1).all(|p| p.bag.iter().all(|s| s.piece.is_some() == crate::life::item::class_of(s.id).is_some())));
        assert_eq!(again[0].soc.tales.len(), bloom_arms::story::STORIES.len());
        let to = again[0].soc.clock.t + 600.0;
        assert!(again[0].soc.advance(to) > 300);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A world from before anybody was made. They have been there all the time, the same ones however often it is opened, and as many
    /// as a new world would have; and when it is put away again they are kept, and nobody makes any more.
    #[test]
    fn a_world_from_before_there_were_androids() {
        use crate::life::folk;
        let dir = std::env::temp_dir().join(format!("bloom-save-old-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let new = world(5);
        let clock = Clock::new(crate::civ::history::NOW, 4);
        let (people, lots) = folk::born(&new.land, &clock, 5, &|_, _| {});
        let n = people.len();
        let st = Stage::new(crate::life::society::Society::new(new.land.clone(), clock, people, lots, 5), Arc::default());
        let mut c = copy(&st, "Oakacre", false);
        c.books.droids = false;
        // (and before there was anybody in a window with a ticket on)
        c.books.works = Default::default();
        (c.books.heads, c.books.manned) = (false, false);
        let mut k = Keeper::new(&dir);
        k.write(&c).expect("written");
        let mut again = [0, 1].map(|_| Keeper::new(&dir).open(st.soc.land.clone(), Arc::default()).expect("an old world opens"));
        let all = |s: &crate::life::society::Society| s.people[n..].iter().map(|p| (p.id, p.name(), p.role, p.post, p.home, p.droid.clone())).collect::<Vec<_>>();
        assert!(all(&again[0].soc).len() > 150 && again[0].soc.people[n..].iter().all(|p| p.made() && p.alive()));
        assert_eq!(all(&again[0].soc), all(&again[1].soc));
        // (most of them are the very ones, too. But people have come by money since, and a cook with money has a better one)
        let (old, fresh) = (all(&again[0].soc), all(&new));
        assert!(old.len() == fresh.len() && old.iter().zip(&fresh).filter(|(a, b)| a == b).count() * 5 > fresh.len() * 4);
        let window = |s: &crate::life::society::Society| s.people[n..].iter().filter(|p| p.droid.as_ref().is_some_and(|d| d.price.is_some())).count();
        assert!(window(&again[0].soc) > 8 && again[0].soc.works.stocked && window(&again[0].soc) == window(&new));
        for p in &again[0].soc.people[n..] {
            assert!(again[0].soc.towns[p.town as usize].folk.contains(&p.id) && !p.haunts.is_empty() && again[0].soc.errands[p.id as usize].is_some(), "{} does not know where it is", p.name());
        }
        // and life goes on
        let to = again[0].soc.clock.t + 300.0;
        assert!(again[0].soc.advance(to) > 100);
        k.write(&copy(&again[0], "Oakacre", false)).expect("written");
        let last = Keeper::new(&dir).open(st.soc.land.clone(), Arc::default()).expect("opened");
        assert_eq!(last.soc.people.iter().filter(|p| p.made()).count(), again[0].soc.people.iter().filter(|p| p.made()).count());
        let _ = fs::remove_dir_all(&dir);
    }
}
