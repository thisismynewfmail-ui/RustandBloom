//! The part of the world someone is looking at.
//!
//! People within sight walk their errands on foot: along streets, through doors, up
//! stairs, onto chairs. When they pass out of sight the diary takes over again.

use super::item::{self, *};
use super::live::*;
use super::med::Part;
use super::mind::Goal;
use super::person::{Id, *};
use super::recall::About;
use super::society::Society;
use super::space::{self, Bulk, Gait, Legs, Solid, Space, Touch, Way};
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::reel::{Reel, Woe};
use crate::anim::wield::{Do, Grasp};
use crate::anim::Stance;
use crate::civ::arch::*;
use super::build::Place;
use crate::civ::town::{SpotKind, LOT, ROAD, WALL_T, WILD};
use crate::droid::Go;
use crate::rng::{hash, Rng};
use crate::world::block::{self, *};
use crate::world::chunk::{Reader, Store};
use crate::world::props::{self, p, Use};
use glam::Vec3;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;
use std::sync::Arc;

pub const REACH: f32 = 92.0;
const LEAVE: f32 = 112.0;

/// The player's body, as everyone else finds it.
#[derive(Clone, Debug)]
pub struct You {
    pub pos: Vec3,
    pub eye: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub look: Vec3,
    pub crouch: bool,
    pub tall: f32,
    pub held: u16,
    pub drawn: bool,
    /// 0 pitch dark .. 1 broad day where they stand
    pub lit: f32,
    pub in_talk: bool,
    pub here: bool,
    pub noise: f32,
    /// where the hand is, for whatever it has hold of
    pub hand: Vec3,
    /// hauling in a chain
    pub reel: bool,
    /// how deep in water, 0 dry .. 1 over the head; and whether they are sitting, or lying down
    pub wet: f32,
    pub seat: bool,
    /// which place on the belt is in the hand
    pub slot: usize,
    /// what the weather is doing where they are, for whatever tells it
    pub sky: crate::world::weather::Local,
    /// hands and feet, when they are driving something
    pub drive: Option<super::drive::Want>,
    /// the weapon in their hand
    pub arm: Option<Grasp>,
}
impl You {
    /// How strong the daylight is where they are, 0 .. 1.
    pub fn sky_light(&self, c: &crate::time::Clock) -> f32 {
        ((c.hour() - 6.0) / 12.0 * std::f32::consts::PI).sin().max(0.0) * (1.0 - 0.6 * self.sky.cloud) * self.lit.clamp(0.0, 1.0)
    }
}
impl Default for You {
    fn default() -> Self {
        You { pos: Vec3::ZERO, eye: Vec3::Y * 1.6, vel: Vec3::ZERO, yaw: 0.0, look: Vec3::NEG_Z, crouch: false, tall: 1.7, held: 0, drawn: false, lit: 1.0, in_talk: false, here: false, noise: 0.0, hand: Vec3::Y, reel: false, wet: 0.0, seat: false, slot: 0, sky: Default::default(), drive: None, arm: None }
    }
}

/// What the world tells the screen and the speakers. (Every `Sound` named in here has to be
/// one that `sound::make` knows; a test sees to it.)
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Say { who: Id, to: Id, text: String, secs: f32, loud: f32 },
    /// a box on a wall says something, in somebody's voice, and there is nobody in it
    Call { whose: Id, at: Vec3, text: String, loud: f32 },
    Sound { name: &'static str, at: Vec3, loud: f32 },
    Block { x: i32, y: i32, z: i32 },
    /// a door moved: the light is the same but the picture is not
    Door { x: i32, y: i32, z: i32 },
    Blood { at: Vec3, dir: Vec3, amount: f32 },
    /// what runs out of whoever has no blood, in whatever colour that is
    Leak { at: Vec3, dir: Vec3, amount: f32, hue: u32 },
    /// a blow has arrived in something that is not flesh: what it is cased in, in which colour, and whether that has given; or a
    /// piece of somebody has come away there (`off`). It is told before the `Strike` it belongs to
    Rent { who: Id, part: Part, at: Vec3, dir: Vec3, force: f32, how: How, skin: super::iron::Skin, hue: u32, gives: bool, off: bool },
    Shot { from: Vec3, to: Vec3, by: Id },
    Spark { at: Vec3 },
    /// a line for the player, and what sort of line it is
    Toast(super::tidings::Tone, String),
    /// the player is hurt: where, how badly, and with what
    Hurt { part: Part, force: f32, how: How },
    /// a body jolted by a blow, for whoever is drawing it: what was in the blow, and where it came in
    Strike { who: Id, part: Part, dir: Vec3, force: f32, how: How, at: Vec3 },
    // ---- weapons
    /// one has gone off; and where everything that came out of it ended, unless that is still on its way
    Fired { by: Id, piece: Piece, from: Vec3, ends: Vec<super::bolts::End>, charge: f32 },
    /// something slower has left it
    Loosed { id: u32, by: Id, piece: Piece, from: Vec3, vel: Vec3, fall: f32 },
    Bounced { id: u32, at: Vec3, vel: Vec3 },
    /// and has got where it was going
    Landed { id: u32, at: Vec3, normal: Vec3, on: u16, who: Id },
    /// current, from the end of it to somebody and on to the next
    Arced { by: Id, piece: Piece, path: Vec<Vec3>, force: f32 },
    /// all at once and everywhere: so many metres of it
    Burst { at: Vec3, how: How, size: f32 },
    /// what it leaves on a wall
    Scar { at: Vec3, normal: Vec3, on: u16, how: How, size: f32 },
    /// somebody's hands at a weapon, as it is heard
    Worked { by: Id, cue: bloom_arms::mech::Cue, at: Vec3 },
    Died { who: Id },
    /// the player is held in the air by something, here
    Carried { at: Vec3 },
    /// and has been taken all the way back with it
    Taken { works: u16 },
    /// the player owes the law more than money, and will be so many hours paying
    Jailed { hours: f32 },
    /// somebody has been drawn into a capsule, or let out of one
    Sucked { who: Id, at: Vec3 },
    Popped { who: Id, at: Vec3 },
    /// the player's own arm, jerked by whoever is on the other end of the chain
    Tugged { dir: Vec3, force: f32 },
    /// the player has been knocked off their feet, or out of a saddle, and flies
    Thrown { at: Vec3, vel: Vec3 },
    /// what the player sits in has hit something
    Jolt { force: f32 },
}

/// All that the screen needs to know to show one person this instant.
#[derive(Clone, Debug, Default)]
pub struct Puppet {
    pub id: Id,
    /// changes when the body has to be rebuilt
    pub key: u64,
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub stance: Stance,
    pub act: Act,
    pub rate: f32,
    pub tgt: Option<Vec3>,
    pub gaze: Vec3,
    pub mood: crate::mood::Mood,
    pub signs: crate::anim::expr::Signs,
    pub talk: f32,
    pub hurt: [f32; 6],
    pub shock: f32,
    pub seat: f32,
    /// which way the seat faces
    pub bearing: f32,
    pub hold: [u16; 2],
    pub tall: f32,
    /// what they sit in, and where in it
    pub ride: Option<(u32, u8)>,
    /// a weapon in their hands, and what is being done with it
    pub arm: Option<Grasp>,
    /// and what they carry for all to see: one long, one short
    pub slung: [Option<Piece>; 2],
    /// the latest blow, and all that has not passed off yet
    pub reel: Option<Reel>,
    pub woe: Woe,
    /// whoever is only a head, or a head on a trunk, and lies, or sits in something, or is held: how (`Live::lie`)
    pub lie: Option<glam::Affine3A>,
    /// what they are put together out of, if that is how they came about (`anim::servo`)
    pub make: Option<crate::anim::servo::Make>,
    /// something has hold of them who was born, and that is how (`fast`)
    pub fast: Option<crate::anim::fasten::Fastened>,
}

/// Everybody at a glance, taken at the start of each step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    pub id: Id,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub eye: Vec3,
    pub tall: f32,
    /// how high the eyes are when they stand up straight, a share of that
    pub brow: f32,
    pub stance: Stance,
    pub drawn: bool,
    pub sneak: bool,
    pub hurt: f32,
    pub blood: f32,
    pub bare: f32,
    /// how they are dressed, as anybody can see (`attire`)
    pub worn: super::attire::Worn,
    pub foe: Id,
    pub down: bool,
    pub lit: f32,
    pub kind: Being,
    /// half the width of whatever a blow has to miss
    pub wide: f32,
    /// a weapon, where everybody can see it
    pub arm: Option<Glimpse>,
    /// only a head, or a head on a trunk (`berth`): where one stands to talk to it is `pos`, and that may be well below it
    pub head: bool,
    /// and it is in something, or in somebody's hands: it is in nobody's way
    pub kept: bool,
    /// made and not born, and what there is to be seen of that (`beheld`)
    pub made: Option<super::beheld::Aspect>,
}
impl Shade {
    /// The middle of whoever it is, for whatever comes from somewhere else.
    pub fn middle(&self, up: f32) -> Vec3 {
        if self.head { self.eye } else { self.pos + Vec3::Y * self.tall * up }
    }
}
/// What anybody can see of a weapon in somebody's hands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glimpse {
    pub piece: Piece,
    pub what: Do,
    /// which way it points
    pub dir: Vec3,
    /// humming, crackling, drawn: 0 .. 1
    pub charge: f32,
}
impl Glimpse {
    /// Is it meant for whoever stands here?
    pub fn at(&self, from: Vec3, me: Vec3) -> bool {
        let d = me - from;
        self.what.raised() && (d.length() < 0.6 || self.dir.dot(d.normalize_or_zero()) > 1.0 - 0.012 - 0.10 / d.length().max(1.0))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Being { Person, You, Beast, Machine }

/// Something one person does to another between steps.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Chat { from: Id, turns: u8 },
    ChatEnd,
    Say { from: Id, topic: Topic, secs: f32 },
    Words { from: Id, text: String },
    /// the same, so many seconds from now: one lets people finish
    Later { from: Id, text: String, secs: f32 },
    Felt(Felt),
    Look { at: Vec3, who: Id, pull: f32 },
    /// somebody has come to report something
    Word { from: Id, word: Box<super::law::Word> },
    /// this place is shutting: finish up, or go
    Out { lot: Place, now: bool },
    /// somebody has let it be seen what they think of what one has on
    Stung { from: Id, how: f32 },
    /// told to do something about the house: which line of the table (`chores::ROWS`)
    Bid { from: Id, row: u8 },
}

/// A sound with a place, for ears.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub at: Vec3,
    pub loud: f32,
    pub by: Id,
    pub dire: bool,
    pub plea: Plea,
}
/// What somebody shouting is asking for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Plea { #[default] None, /** anybody at all */ Company, /** to be let out */ Help, /** nothing: that is only the weight of somebody's feet, or of their work (`tread`) */ Weight }

/// What it has cost to get to each few metres of a town, where one came from, and in which search that was.
#[derive(Default)]
struct Slate {
    cost: Vec<u32>,
    back: Vec<u32>,
    stamp: Vec<u32>,
    now: u32,
}

pub struct Stage {
    pub soc: Society,
    pub store: Arc<Store>,
    pub space: Space,
    pub live: Vec<Option<Box<Live>>>,
    pub at: FxHashMap<Id, usize>,
    pub you: You,
    /// whoever's eyes the world is seen with, if they are not the player's own (`host`)
    pub(super) host: Option<Box<super::host::Host>>,
    pub events: Vec<Event>,
    pub mail: Vec<(Id, Msg)>,
    pub noises: Vec<Noise>,
    pub shades: Vec<Shade>,
    pub grid: FxHashMap<(i32, i32), Vec<u16>>,
    pub time: f32,
    pub(super) muster_t: f32,
    paths: i32,
    /// where whoever looks for a way through a town keeps count
    slate: Slate,
    sol: Solid,
    pub most: usize,
    pub frozen: bool,
    pub rng: Rng,
    /// how often people have failed to get where they were going, for the overlay
    pub lost: u32,
    pub found: u32,
    /// the latest of them: who, from where, to where, and what stopped them
    pub woes: VecDeque<(Id, Vec3, Vec3, String)>,
    pub things: Vec<super::hands::Thing>,
    /// what has come off somebody who was born, and lies about (`bits`); and how many there have been
    pub bits: Vec<super::bits::Bit>,
    pub next_bit: u32,
    /// arrows, bombs, balls of fire: whatever is in the air just now
    pub bolts: Vec<super::bolts::Bolt>,
    pub(super) next_bolt: u32,
    /// the latest blow the player has had
    pub blow: Option<Reel>,
    pub chests: FxHashMap<(i32, i32, i32), item::Bag>,
    /// a piece of ground being looked at, before anybody breaks it
    pub looking: Option<Box<super::groundwork::Look>>,
    /// the player is on the road, and the world goes by
    pub trip: Option<Box<super::bearings::Trip>>,
    about_t: f32,
    /// what has been put up at each camp near here, and in which column it stands
    pub pitched: FxHashMap<u32, Vec<(u32, (i32, i32))>>,
    pub(super) camp_t: f32,
    /// columns that a new road or a new village has overtaken
    pub(super) behind: std::collections::VecDeque<(i32, i32)>,
    /// how long until the hammering is next heard down the street
    pub(super) call_t: f32,
    pub ropes: Vec<super::ropes::Rope>,
    /// collars, and the chains on them
    pub leashes: Vec<super::leash::Leash>,
    /// people the player is carrying about in capsules
    pub canister: Vec<super::capsule::Capsule>,
    /// two colours of everybody in the nest that is near (`nest/look.rs`)
    /// until the thing in the sky is heard again; until a nest feels about itself again; and the player, in the hands of one of them
    pub(in crate::life) hum: f32,
    pub(in crate::life) feels: f32,
    /// somebody has told the player about those from the nest, or one of them has been seen
    pub(in crate::life) heard_of_nests: bool,
    pub gripped: Option<super::nest::hunt::Gripped>,
    /// which doors of the nest one is in have been put on the ground (`nest::ground`), and until that is looked at again
    pub(in crate::life) stood: Vec<u32>,
    pub(in crate::life) stands_t: f32,
    pub(in crate::life) nest_tones: std::sync::Arc<std::collections::BTreeMap<Id, [[u8; 3]; 2]>>,
    /// how many more people may take stock of the place this step
    pub(super) surveys: i32,
    /// how many more may let their eyes go this step
    pub(super) looks: i32,
    /// rock and trees that somebody has tried to get to, and could not
    pub(super) shy: rustc_hash::FxHashSet<[i32; 3]>,
    /// and how many may look round for something to do (`chores`)
    pub(super) tasks: i32,
    /// who stands about here with nobody in, for want of anything to run on (`duty`)
    pub(super) dark: Vec<(Id, Vec3)>,
    /// what somebody was in the middle of when they went out of sight
    pub(super) threads: FxHashMap<Id, super::chores::Chore>,
    /// how people were held when the world was put away, until they are back in it
    pub bonds: FxHashMap<Id, Bound>,
    pub crew: super::build::Crew,
    pub herd: Vec<super::beast::Creature>,
    /// who lives in which byre
    pub pens: FxHashMap<(u16, u16), Vec<Id>>,
    /// squares of country already given their animals
    pub cells: rustc_hash::FxHashSet<(i32, i32)>,
    /// the scrap works near by, corner to corner: no beast sets a foot in there (`beast.rs`)
    pub(super) shuns: Vec<[i32; 4]>,
    pub next_beast: u32,
    /// was it day when the country was last looked over, and which squares of it are still changing shifts
    pub(super) daylit: Option<bool>,
    pub(super) shift: Vec<(i32, i32)>,
    /// the country as the animals see it
    pub(super) lay: super::beast::Lay,
    /// what was loud enough to frighten them, since the last step
    pub(super) din: Vec<Noise>,
    pub(super) stock_t: f32,
    doors_t: f32,
    /// the street doors of every lot that has been looked at (`hours`)
    pub(super) fronts: FxHashMap<Place, Arc<Vec<(i32, i32, i32)>>>,
    /// who has been told that a place is shutting, and when; and by whom, and how often
    pub(super) ushered: FxHashMap<Id, f32>,
    pub(super) asked: FxHashMap<(Id, Id), u8>,
    /// who has a light on (`lamps`)
    pub(super) lamps: super::lamps::Lamps,
    /// whoever has to be carried, and whoever sits in a lamp (`berth`, `attended`)
    pub(super) heads: super::berth::Minding,
    /// what the player has on, and how it sits (`attire`)
    pub yours: super::attire::Dress,
    pub(super) raid_t: f32,
    /// until there may be news again, and how much of it has been heard
    pub(super) news_t: f32,
    pub(super) heard: Option<usize>,
    /// whose blows there has been a line about lately
    pub(super) told: Vec<super::tidings::Told>,
    pub brain: crate::llm::brain::Brain,
    pub flood: super::water::Flood,
    /// how good each improved bench has been made
    pub grades: FxHashMap<super::water::Cell, u8>,
    /// who has already made up their mind about which new building
    pub judged: FxHashSet<(Id, Place)>,
    pub laps: Laps,
    /// the bench the player is standing at
    pub at_bench: Option<super::water::Cell>,
    /// crops and saplings on their way up
    pub sown: FxHashMap<super::water::Cell, super::plant::Sown>,
    pub beds: Vec<super::plant::Bed>,
    /// what is on the player's fingertip: from which plant, of which strain
    pub pollen: Option<(u32, u32)>,
    pub(super) grow_t: f32,
    /// put to the player and not yet answered
    pub offers: Vec<crate::llm::tools::Offer>,
    pub next_offer: u32,
    /// what has passed over the handset
    pub messages: Vec<crate::llm::tools::Message>,
    /// the player cannot be hurt, and wants for nothing
    pub god: bool,
    /// all their meters stand at full, and people can be carried about in capsules
    pub creative: bool,
    /// how the player's body is doing where it stands
    pub keep: super::keep::Kept,
    /// what the player has already been given for nothing: a bit for each thing
    pub gifts: u32,
    pub next_thing: u32,
    /// props made since the world began count from here
    pub next_prop: u32,
    /// taps, drawers, wheels, and cups in people's hands (`handle`)
    pub(super) going: Vec<super::handle::Going>,
    /// what the player is sitting on, or lying in
    pub(super) nook: Option<(u16, Vec3)>,
    /// when the player last had anything out of a certain thing
    pub(super) had: FxHashMap<u32, f64>,
    pub(super) yard_t: f32,
    /// the ground round whichever vehicle is being thought about
    pub(super) lie: super::drive::Lie,
    /// stretches of road with something coming along them
    pub(super) sweeps: Vec<super::drive::Sweep>,
    /// the belts and presses near enough to matter, and when they are next looked for (`scrap`)
    pub(super) moving: Vec<props::Prop>,
    pub(super) belt_t: f32,
    /// what hangs on the walls round the player for the time being, by the number it hangs there under
    pub papers: FxHashMap<u32, super::papers::Up>,
    pub(super) papers_t: f32,
    /// current that has just been heard, and pieces of somebody that have not stopped yet (`spark`)
    pub(super) sparks: super::spark::Sparks,
    /// and what somebody has torn down
    pub taken: FxHashSet<u32>,
    /// what hangs from the player's rod
    pub line: Option<super::water::Line>,
    /// up to which day everything has been looked through for whoever has been made into something (`wrought::whereis`)
    pub(super) looked: i64,
    /// lights that somebody carries, for whoever sees by them: where, and how far they reach (`wrought::acts`)
    pub carried_lights: Vec<super::wrought::acts::Lit>,
    pub(super) unsaid: super::wrought::acts::Unsaid,
}

/// What somebody carries for all to see, apart from what is in their hand: the longest thing over the shoulder, and
/// something at the hip. Tools stay in the bag, and so do knives.
pub fn slung(q: &Person, hand: Option<Piece>) -> [Option<Piece>; 2] {
    let mut out: [Option<Piece>; 2] = [None; 2];
    for p in q.bag.slots.iter().flatten().filter_map(|s| s.piece) {
        if Some(p) == hand || p.class.is_tool() || p.has(bloom_arms::Trick::Sly) && !p.class.is_long() {
            continue;
        }
        let k = !p.class.is_long() as usize;
        if out[k].is_none_or(|o| p.facts().value > o.facts().value) {
            out[k] = Some(p);
        }
    }
    out
}

/// How far below the edge that holds them up somebody has their feet. A body rests on whatever there is under any of it, and legs come down on what is under them: whoever stands on the brink of a step
/// stands on the lower one, and is drawn there. Whoever walks has one foot ahead of them and one behind (`vel`), and the hips go by whichever is lower, for a leg is no longer than it is
/// (`Animator::step_feet`): so on the way down they are down a little before they have got there, and on the way up they come up a little after.
fn sunk(r: &mut Reader, pos: Vec3, yaw: f32, apart: f32, vel: Vec3) -> f32 {
    let side = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * apart;
    let stride = (Vec3::new(vel.x, 0.0, vel.z) * 0.25).clamp_length_max(0.45);
    let ways = if stride.length_squared() > 0.01 { [side, -side, stride, -stride] } else { [side, -side, side, -side] };
    let mut low = 0.0f32;
    for w in ways {
        let h = space::footing(r, pos.x + w.x, pos.y + 0.55, pos.z + w.z).0 - pos.y;
        if h > -crate::anim::BRINK { low = low.min(h); }
    }
    low
}

/// What a body's state does to its face.
pub fn signs(q: &Person, lit: f32) -> crate::anim::expr::Signs {
    let b = &q.body;
    let eyes = b.eyes();
    crate::anim::expr::Signs {
        tired: (0.55 - q.need.sleep).max(0.0) * 1.6 + b.drowsy * 0.6,
        blood_loss: ((0.95 - b.blood) * 2.4).clamp(0.0, 1.0),
        hypoxia: 1.0 - b.air,
        exertion: 1.0 - b.wind,
        dirt: (0.4 - q.need.wash).max(0.0) * 1.4,
        bruise: [0, 1].map(|k: usize| b.wounds.iter().filter(|w| w.part == [Part::EyeR, Part::EyeL][k] || w.part == Part::Head).map(|w| w.depth).sum::<f32>().min(1.0)),
        ruined: eyes.map(|e| 1.0 - e),
        nosebleed: b.wounds.iter().filter(|w| w.part == Part::Head && w.bleed > 0.0).map(|w| w.depth).sum::<f32>().min(1.0),
        mouth_blood: ((0.6 - b.blood).max(0.0) * 2.0).min(1.0),
        dazed: (1.0 - b.wits).max(b.drunk * 0.8),
        dead: !q.alive(),
        light: lit,
        current: b.shock,
        burning: (b.alight * 1.6).min(1.0),
        jaw: b.jaw(),
        ..Default::default()
    }
}

/// What a step is spent on.
pub const CHORES: [&str; 10] = ["the diary", "comings and goings", "letters", "people", "beasts", "water and growth", "bodies", "doors", "thinking", "wheels"];

/// Milliseconds spent on each chore: this step, and the worst lately.
#[derive(Clone, Debug, Default)]
pub struct Laps {
    pub now: [f32; 10],
    pub worst: [f32; 10],
}
struct Stopwatch {
    l: Laps,
    at: std::time::Instant,
}
impl Stopwatch {
    fn new(l: Laps) -> Stopwatch {
        Stopwatch { l, at: std::time::Instant::now() }
    }
    fn lap(&mut self, i: usize) {
        let t = std::time::Instant::now();
        let ms = (t - self.at).as_secs_f32() * 1e3;
        self.at = t;
        self.l.now[i] = ms;
        self.l.worst[i] = (self.l.worst[i] * 0.998).max(ms);
    }
    fn done(self) -> Laps {
        self.l
    }
}

impl Stage {
    pub fn new(mut soc: Society, store: Arc<Store>) -> Stage {
        let seed = soc.seed;
        soc.staged = true;
        Stage {
            soc,
            store,
            space: Space::default(),
            live: vec![],
            at: FxHashMap::default(),
            you: You::default(),
            host: None,
            events: vec![],
            mail: vec![],
            noises: vec![],
            shades: vec![],
            grid: FxHashMap::default(),
            time: 0.0,
            muster_t: 0.0,
            paths: 0,
            slate: Slate::default(),
            sol: Solid::default(),
            most: 120,
            frozen: false,
            rng: Rng::new(hash(seed, &[0x57A6E])),
            lost: 0,
            found: 0,
            woes: VecDeque::new(),
            things: vec![],
            bits: vec![],
            next_bit: 0,
            bolts: vec![],
            next_bolt: 0,
            blow: None,
            chests: FxHashMap::default(),
            looking: None,
            trip: None,
            about_t: 0.0,
            pitched: Default::default(),
            camp_t: 0.0,
            behind: Default::default(),
            call_t: 0.0,
            ropes: vec![],
            leashes: vec![],
            canister: vec![],
            hum: 0.0,
            feels: 0.0,
            heard_of_nests: false,
            gripped: None,
            stood: vec![],
            stands_t: 0.0,
            nest_tones: Default::default(),
            surveys: 0,
            looks: 0,
            shy: Default::default(),
            tasks: 0,
            dark: vec![],
            threads: FxHashMap::default(),
            bonds: FxHashMap::default(),
            crew: super::build::Crew::new(seed),
            herd: vec![],
            pens: FxHashMap::default(),
            cells: Default::default(),
            shuns: vec![],
            next_beast: 0,
            daylit: None,
            shift: vec![],
            lay: Default::default(),
            din: vec![],
            stock_t: 0.0,
            doors_t: 1.0,
            fronts: FxHashMap::default(),
            ushered: FxHashMap::default(),
            asked: FxHashMap::default(),
            lamps: Default::default(),
            heads: Default::default(),
            yours: Default::default(),
            raid_t: 30.0,
            news_t: 3.0,
            heard: None,
            told: vec![],
            brain: Default::default(),
            flood: Default::default(),
            grades: Default::default(),
            judged: Default::default(),
            laps: Default::default(),
            at_bench: None,
            sown: Default::default(),
            beds: vec![],
            pollen: None,
            grow_t: 0.0,
            offers: vec![],
            next_offer: 0,
            messages: vec![],
            god: false,
            creative: false,
            keep: Default::default(),
            gifts: 0,
            next_thing: 0,
            going: vec![],
            nook: None,
            had: FxHashMap::default(),
            next_prop: 1 << 31,
            yard_t: 0.0,
            lie: Default::default(),
            sweeps: vec![],
            moving: vec![],
            belt_t: 0.0,
            papers: FxHashMap::default(),
            papers_t: 0.0,
            sparks: Default::default(),
            taken: FxHashSet::default(),
            line: None,
            looked: i64::MIN,
            carried_lights: vec![],
            unsaid: Default::default(),
        }
    }

    pub fn get(&self, id: Id) -> Option<&Live> {
        self.at.get(&id).and_then(|i| self.live[*i].as_deref())
    }
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Live> {
        self.at.get(&id).and_then(|i| self.live[*i].as_deref_mut())
    }

    /// One step of the visible world.
    pub fn tick(&mut self, dt: f32) {
        // (somebody else's eyes may be looked out of: then it all goes by where those are)
        self.ride_along(dt);
        self.they_overlook_you();
        if self.frozen {
            // nothing moves but what the gardener moves
            self.swing_ropes(dt);
            self.glance();
            return;
        }
        if self.trip.is_some() {
            self.travel_on();
            return;
        }
        let mut t = Stopwatch::new(std::mem::take(&mut self.laps));
        self.time += dt;
        self.minds_the_mill();
        self.minds_the_nest();
        self.soc.advance(self.soc.clock.t + (dt * self.soc.pace) as f64);
        self.stirred();
        t.lap(0);
        self.muster_t -= dt;
        if self.muster_t <= 0.0 {
            self.muster_t = 0.5;
            self.muster();
        }
        t.lap(1);
        self.glance();
        self.paths = 5;
        self.surveys = 2;
        self.looks = 4;
        self.show_hewn();
        self.tasks = 2;
        for (to, m) in std::mem::take(&mut self.mail) {
            match m {
                // what is said back is said a breath later
                Msg::Say { from, topic, secs } if secs > dt => self.mail.push((to, Msg::Say { from, topic, secs: secs - dt })),
                Msg::Later { from, text, secs } if secs > dt => self.mail.push((to, Msg::Later { from, text, secs: secs - dt })),
                m => self.deliver(to, m),
            }
        }
        t.lap(2);
        let noises = std::mem::take(&mut self.noises);
        self.din.extend(noises.iter().filter(|n| n.loud >= 15.0));
        for i in 0..self.live.len() {
            let Some(mut a) = self.live[i].take() else { continue };
            // (for those from a nest there may be nobody where the player is: `nest::unseen`)
            let blind = self.overlooks_you(a.id);
            let you = if blind { self.has_no_idea_of_you(&mut a); self.you_are_not_there() } else { None };
            if blind && noises.iter().any(|n| n.by == PLAYER) {
                let others: Vec<Noise> = noises.iter().filter(|n| n.by != PLAYER).copied().collect();
                self.notice(&mut a, &others, dt);
            } else {
                self.notice(&mut a, &noises, dt);
            }
            self.live_one(&mut a, dt);
            self.but_for_the_flesh(&mut a);
            self.you_are_there_again(you);
            self.live[i] = Some(a);
        }
        t.lap(3);
        self.roam(dt);
        t.lap(4);
        self.roll(dt);
        t.lap(9);
        self.catch_up(dt);
        self.run_water(dt);
        self.watch_the_line(dt);
        self.grow_things(dt);
        self.swing_ropes(dt);
        self.stands_turn(dt);
        self.minds_the_craft(dt);
        self.the_house_feels(dt);
        self.it_has_you(dt);
        self.leaves_swing(dt);
        self.some_are_undone();
        self.stands_t -= dt;
        if self.stands_t <= 0.0 { self.stands_t = 0.3; self.stands_in_the_nest(); }
        self.pull_chains(dt);
        self.hear_bells();
        self.hear_news(dt);
        self.notions();
        t.lap(5);
        self.fly(dt);
        self.bodies(dt);
        self.loose(dt);
        self.strewn(dt);
        self.mind_heads(dt);
        self.look_about_for_them(dt);
        self.at_the_works(dt);
        self.in_the_mill(dt);
        self.on_the_way_there();
        self.it_comes_back(dt);
        self.wind_down();
        self.keep_you(dt);
        t.lap(6);
        self.about_t -= dt;
        if self.about_t <= 0.0 {
            self.about_t = 1.0;
            self.get_bearings();
            self.some_get_out();
            self.they_look_twice(1.0);
        }
        self.doors_t -= dt;
        if self.doors_t <= 0.0 {
            self.doors_t = 5.0;
            self.mind_doors();
            self.read_ledger();
        }
        self.mind_lamps(dt);
        self.mind_yours();
        self.bits_fall(dt);
        t.lap(7);
        self.ponder(dt);
        t.lap(8);
        self.laps = t.done();
    }

    /// A step for those on stage and nobody else: no diary, no comings and goings.
    pub fn sit_in(&mut self, dt: f32) {
        self.glance();
        self.paths = 5;
        self.tasks = 2;
        for i in 0..self.live.len() {
            let Some(mut a) = self.live[i].take() else { continue };
            self.live_one(&mut a, dt);
            self.live[i] = Some(a);
        }
        self.pull_chains(dt);
        self.roam(dt);
        self.roll(dt);
        self.events.clear();
    }

    /// The same, with everything that flies, and without forgetting what happened: for looking at a fight.
    #[cfg(test)]
    pub(super) fn sit_in_loud(&mut self, dt: f32) {
        self.time += dt;
        for i in 0..self.live.len() {
            let Some(mut a) = self.live[i].take() else { continue };
            self.live_one(&mut a, dt);
            self.live[i] = Some(a);
        }
        self.fly(dt);
        self.bodies(dt);
        self.strewn(dt);
    }
    #[cfg(test)]
    pub(crate) fn glance_for_test(&mut self) {
        self.paths = 5;
        self.glance();
    }

    /// A bell in this town is heard by everybody in it.
    fn hear_bells(&mut self) {
        for (town, by) in std::mem::take(&mut self.soc.tolled) {
            let c = self.you.pos;
            let at = self.get(by).map(|a| a.pos).or_else(|| (by == PLAYER).then_some(c)).unwrap_or_else(|| self.soc.p(by).at.into());
            if self.soc.land.town_at(c.x as i32, c.z as i32).is_some_and(|t| t.place == town) {
                self.events.push(Event::Sound { name: "bell", at: at + Vec3::Y * 9.0, loud: 1.4 });
                let line = if by == PLAYER { "You ring the bell. Everybody in town hears it." } else { "The bell. Somebody has seen them coming." };
                self.toast(super::tidings::Tone::Warn, line);
            }
            for i in 0..self.live.len() {
                let Some(mut a) = self.live[i].take() else { continue };
                let q = self.soc.p(a.id);
                if q.town == town && a.id != by && q.alive() && a.react.is_none() && a.bound == Bound::Free {
                    a.feel("surprise", 0.7);
                    a.feel("fear", 0.35);
                    if matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) && a.anchored {
                        self.wake(&mut a);
                    } else if let Some(to) = self.soc.stormed(town).filter(|_| q.role.law()) {
                        a.plan.push_front(Step::Go { to: to.into(), ok: 6.0, pace: Pace::Run });
                        a.t = 0.0;
                    } else if !q.role.law() {
                        // whatever they were about can wait
                        a.plan.clear();
                        if let Some(e) = &mut self.soc.errands[a.id as usize] {
                            e.until = self.soc.clock.t;
                        }
                    }
                }
                self.live[i] = Some(a);
            }
        }
    }

    /// Take stock of who is where.
    fn glance(&mut self) {
        self.shades.clear();
        self.grid.clear();
        for a in self.live.iter().flatten() {
            let q = self.soc.p(a.id);
            let lay = a.lay.as_deref();
            self.shades.push(Shade {
                id: a.id,
                // (whoever wants to speak to somebody in a lamp comes and stands under it)
                pos: lay.map_or(a.pos + Vec3::Y * a.low(), |l| l.stood_before(a.pos)),
                vel: if self.frozen { Vec3::ZERO } else { a.vel },
                yaw: a.yaw,
                eye: a.eye(),
                tall: lay.map_or(a.tall, |l| l.top() - l.stood_before(a.pos).y),
                brow: a.level.stand,
                stance: a.stance,
                drawn: a.drawn,
                // (whoever goes on their belly because they have to is not hiding from anybody)
                sneak: matches!(a.stance, Stance::Crouch | Stance::Crawl) && !a.anchored && a.go != Go::Drag,
                hurt: q.body.plight(),
                blood: q.body.bleeding(),
                bare: q.bare(),
                worn: a.dress.worn,
                foe: if let React::Fight { foe, .. } = a.react { foe } else { 0 },
                down: matches!(a.react, React::Down { .. }) || !q.alive(),
                lit: a.lit,
                kind: Being::Person,
                wide: if q.made() { a.bulk.r + 0.07 } else { 0.27 },
                head: lay.is_some(),
                kept: lay.is_some_and(|l| l.kept()),
                made: q.droid.as_deref().map(super::beheld::Aspect::of),
                arm: a.wield.piece.map(|piece| Glimpse { piece, what: a.wield.what, dir: a.wield.at.map_or(dir_of(a.yaw), |t| (t - a.eye()).normalize_or(dir_of(a.yaw))), charge: a.wield.charge }),
            });
        }
        if self.you.here {
            let y = &self.you;
            let q = self.soc.p(PLAYER);
            self.shades.push(Shade {
                id: PLAYER,
                pos: y.pos,
                vel: y.vel,
                yaw: y.yaw,
                eye: y.eye,
                tall: y.tall,
                brow: 0.925,
                stance: if y.crouch { Stance::Crouch } else { Stance::Stand },
                drawn: y.drawn,
                sneak: y.crouch,
                hurt: q.body.plight(),
                blood: q.body.bleeding(),
                bare: q.bare(),
                worn: self.yours.worn,
                foe: 0,
                down: !q.body.conscious(),
                lit: if self.hidden() { 0.0 } else { y.lit },
                kind: Being::You,
                wide: 0.27,
                head: false,
                kept: false,
                made: q.droid.as_deref().map(super::beheld::Aspect::of),
                arm: y.arm.map(|g| Glimpse { piece: g.piece, what: g.what, dir: y.look, charge: g.charge }),
            });
        }
        self.shade_beasts();
        // (by the light of a lamp that somebody carries one is seen as by day)
        if !self.carried_lights.is_empty() {
            for s in &mut self.shades {
                s.lit = self.carried_lights.iter().map(|l| l.at_that(s.pos + Vec3::Y)).fold(s.lit, f32::max);
            }
        }
        for (i, s) in self.shades.iter().enumerate() {
            self.grid.entry(((s.pos.x / 8.0).floor() as i32, (s.pos.z / 8.0).floor() as i32)).or_default().push(i as u16);
        }
    }
    pub fn near(&self, at: Vec3, r: f32) -> impl Iterator<Item = &Shade> + '_ {
        let k = (r / 8.0).ceil() as i32;
        let (cx, cz) = ((at.x / 8.0).floor() as i32, (at.z / 8.0).floor() as i32);
        (-k..=k).flat_map(move |a| (-k..=k).map(move |b| (cx + a, cz + b))).filter_map(|c| self.grid.get(&c)).flatten().map(|i| &self.shades[*i as usize]).filter(move |s| (s.pos - at).length_squared() < r * r)
    }
    pub fn shade(&self, id: Id) -> Option<&Shade> {
        self.shades.iter().find(|s| s.id == id)
    }

    pub fn puppets(&self) -> Vec<Puppet> {
        self.live.iter().flatten().map(|a| self.puppet(a)).collect()
    }
    pub(super) fn puppet(&self, a: &Live) -> Puppet {
        let q = self.soc.p(a.id);
        let b = &q.body;
        // what is felt now, over what is felt in general
        let mood = super::passion::felt(q, &a.heat);
        let talk = a.say.as_ref().map_or(0.0, |l| if l.t < l.secs - 0.25 { l.loud } else { 0.0 });
        Puppet {
            id: a.id,
            key: a.look_key,
            pos: a.pos,
            yaw: a.yaw,
            vel: if self.frozen { Vec3::ZERO } else { a.vel },
            stance: a.stance,
            act: a.act,
            rate: a.rate,
            tgt: a.tgt,
            gaze: a.gaze,
            mood,
            signs: {
                let mut s = signs(q, a.lit);
                s.hollow = q.masked();
                s.dazed = s.dazed.max((a.dizzy / 5.0).min(1.0));
                // (`attend`)
                s.averted = !q.made();
                // what is being held up in front of them, and what they make of it: nothing at all, some of them
                let fear = a.heat.fear;
                let faced = a.under.0 != 0 && a.under.1 > 0.3;
                s.dread = if faced { (fear * 1.25 - 0.10).clamp(0.0, 1.0) } else { ((fear - 0.72) * 2.4).clamp(0.0, 0.6) };
                s.scorn = if faced && fear < 0.16 && a.react.is_none() { 0.9 } else { 0.0 };
                // and the one they would give a year's wages for, in somebody else's hand
                let theirs = q.lore.wish.is_some_and(|w| w.whose != 0 && w.whose == a.focus.who && w.want > 0.45) && a.focus.until > self.time;
                s.awe = if theirs && fear < 0.4 { 0.85 } else { 0.0 };
                // (and what the sight of one of those who were made does to a face, for as long as it is that that they are looking at)
                if let Some([dread, scorn, awe]) = super::beheld::on_the_face(a, self.time) {
                    (s.dread, s.scorn, s.awe) = (s.dread.max(dread), s.scorn.max(scorn), s.awe.max(awe));
                }
                s
            },
            talk,
            hurt: b.harm(),
            shock: b.shock,
            seat: a.seat,
            bearing: a.bearing,
            hold: a.hold,
            tall: a.tall,
            ride: a.ride,
            arm: a.wield.grasp(),
            slung: slung(q, a.wield.piece),
            reel: a.reel,
            woe: Woe { cringe: a.cringe(), ..Woe::of(b) },
            lie: a.lie,
            make: q.droid.as_ref().map(|d| crate::anim::servo::Make { turn: a.lay.as_ref().map(|l| l.fall.turn), ..crate::anim::servo::Make::of(d, &crate::droid::code::Cast::of(&q.genome)) }),
            fast: self.as_fastened(a),
        }
    }

    /// Bring onto the stage whoever has come near, and let the rest go.
    /// How many people there are to be about. (In a nest a few more: those it has hang there and go nowhere, and cost little.)
    fn most_here(&self) -> usize {
        self.most + if self.soc.nest_seen.is_some() { 20 } else { 0 }
    }
    pub fn muster(&mut self) {
        let c = self.you.pos;
        // off
        for i in 0..self.live.len() {
            let Some(a) = &self.live[i] else { continue };
            let far = (a.pos.x - c.x).hypot(a.pos.z - c.z);
            let dead = !self.soc.p(a.id).alive();
            // (in a nest there is a floor between; and whoever of theirs is out in the country is seen as far off as anybody)
            if self.soc.nest_seen.is_some_and(|n| self.soc.p(a.id).town == n && (a.pos.y < c.y - 4.0 || a.fast.is_some()) && self.soc.nest_round(a.pos).is_some_and(|q| q.0 == n) && self.soc.seen_in_a_nest(n, a.id, a.pos, c, true).is_none()) {
                let id = a.id;
                self.dismiss(id);
                continue;
            }
            if (far > LEAVE && !dead) || far > LEAVE * 1.6 || !self.store.loaded(a.pos.x as i32, a.pos.z as i32) {
                let a = self.live[i].take().expect("checked above");
                self.at.remove(&a.id);
                self.retire(*a);
            }
        }
        // fewer are wanted than there are, of those who were born or of those who were made (the same two numbers as further down, and whoever can
        // neither come nor go is in neither): whoever is behind one's back goes first, then whoever is farthest; and nobody one has to do with
        for (most, made) in [(self.most_here(), false), (self.most / 4, true)] {
            let there = self.live.iter().flatten().filter(|a| !a.put && self.soc.p(a.id).made() == made);
            let over = there.clone().count().saturating_sub(most);
            if over == 0 {
                continue;
            }
            let look = self.you.look;
            let mut v: Vec<(bool, f32, Id)> = there
                .filter(|a| a.id > PLAYER && a.bound == Bound::Free && !a.posed && !a.busy_with_you && a.ride.is_none() && a.chat.is_none() && a.react.is_none())
                .filter(|a| { let p = self.soc.p(a.id); p.alive() && p.follows != PLAYER && self.soc.raider(a.id).is_none() })
                .map(|a| ((a.pos - c).dot(look) > 0.0, (a.pos - c).length(), a.id))
                .filter(|q| q.1 > 40.0)
                .collect();
            v.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
            for (_, _, id) in v.into_iter().take(over.min(6)) {
                self.dismiss(id);
            }
        }
        // on: residents of towns close by, and travellers
        let mut v: Vec<(f32, Id)> = vec![];
        let places = &self.soc.land.history.places;
        for (ti, s) in places.iter().enumerate() {
            let reach = self.soc.land.towns[ti].radius + REACH + 40.0;
            if (s.x as f32 - c.x).abs() > reach + 900.0 || (s.z as f32 - c.z).abs() > reach + 900.0 {
                continue;
            }
            // (in a nest it is not how far off that counts, but whether there is a floor between)
            if s.kind == crate::civ::history::Kind::Nest && self.soc.nest(ti as u16).is_some() {
                v.extend(self.folk_of_a_nest(ti as u16, c));
                continue;
            }
            for id in &self.soc.towns[ti].folk {
                if self.at.contains_key(id) || self.soc.live.contains(id) {
                    continue;
                }
                let w = self.soc.whereabouts(*id);
                let d = (w[0] - c.x).hypot(w[2] - c.z);
                if d < REACH && self.store.loaded(w[0] as i32, w[2] as i32) && !self.soc.is_down_there(*id, w, c) {
                    v.push((d, *id));
                }
            }
        }
        // whoever walks with the player is beside them wherever that is, and not only near home
        for q in &self.soc.people {
            if q.follows == PLAYER && q.alive() && !self.at.contains_key(&q.id) && !self.soc.live.contains(&q.id) {
                let w = self.soc.whereabouts(q.id);
                if (w[0] - c.x).hypot(w[2] - c.z) < REACH && self.store.loaded(w[0] as i32, w[2] as i32) {
                    v.retain(|x| x.1 != q.id);
                    v.push((0.0, q.id));
                }
            }
        }
        // and whoever hangs on a stand hangs there, wherever they are from
        for s in self.soc.stands.iter().filter(|s| s.who != 0 && !self.at.contains_key(&s.who) && !self.soc.live.contains(&s.who)) {
            if (s.at[0] - c.x).hypot(s.at[2] - c.z) < REACH && self.store.loaded(s.at[0] as i32, s.at[2] as i32) {
                v.retain(|x| x.1 != s.who);
                v.push((0.0, s.who));
            }
        }
        // whoever has come out of a nest is wherever that is, and so is whoever they have on a lead
        for id in self.those_who_are_out() {
            if !self.at.contains_key(&id) && !self.soc.live.contains(&id) && v.iter().all(|x| x.1 != id) {
                let w = self.soc.whereabouts(id);
                let d = (w[0] - c.x).hypot(w[2] - c.z);
                if d < REACH && self.store.loaded(w[0] as i32, w[2] as i32) { v.push((d * 0.3, id)); }
            }
        }
        // whoever has to be carried may have been carried anywhere
        for id in self.soc.strays() {
            if !self.at.contains_key(&id) && !self.soc.live.contains(&id) && v.iter().all(|x| x.1 != id) {
                let w = self.soc.whereabouts(id);
                if (w[0] - c.x).hypot(w[2] - c.z) < REACH && self.store.loaded(w[0] as i32, w[2] as i32) {
                    v.push((0.0, id));
                }
            }
        }
        // and whoever is a long way from their own door: explorers, and people looking for somewhere to live
        let t = self.soc.clock.t;
        let far = self.soc.treks.iter().map(|k| (k.at(t), k.leg == super::trek::Leg::Fall, &k.who)).chain(self.soc.parties.iter().filter_map(|q| Some((self.soc.whereabouts(*q.who.first()?), false, &q.who))));
        for (w, robbing, who) in far {
            // (people who are robbing a town are not together where they came in, but each at a door)
            if robbing || (w[0] - c.x).hypot(w[2] - c.z) < REACH + 30.0 {
                for id in who {
                    if !self.at.contains_key(id) && !self.soc.live.contains(id) && !v.iter().any(|q| q.1 == *id) {
                        let w = self.soc.whereabouts(*id);
                        let d = (w[0] - c.x).hypot(w[2] - c.z);
                        if d < REACH && self.store.loaded(w[0] as i32, w[2] as i32) {
                            v.push((d, *id));
                        }
                    }
                }
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        // whoever comes driving into sight is on the stage before anybody else, and over the number; and so is whoever comes to rob the place
        v.retain(|(_, id)| {
            // (and so is whoever can neither come nor go: a head on a shelf keeps nobody out)
            // (and whoever is being looked out of, before all of them)
            let first = self.soc.fleet.trips.get(id).is_some_and(|t| t.gone) || self.soc.raider(*id).is_some() || self.soc.p(*id).put() || *id == self.host();
            if first {
                self.embody(*id);
            }
            !first
        });
        // (those who were made have a number of their own, a quarter as many, and keep nobody who was born out of the street)
        let (tin, folk): (Vec<(f32, Id)>, Vec<(f32, Id)>) = v.into_iter().partition(|q| self.soc.p(q.1).made());
        for (v, most, made) in [(folk, self.most_here(), false), (tin, self.most / 4, true)] {
            let room = most.saturating_sub(self.live.iter().flatten().filter(|a| !a.put && self.soc.p(a.id).made() == made).count());
            // (for some there is no room where they say they are: they do not keep the others out)
            let mut left = room.min(12);
            for (_, id) in v.into_iter().take(room.min(12) * 3) {
                self.embody(id);
                left -= self.at.contains_key(&id) as usize;
                if left == 0 {
                    break;
                }
            }
        }
        if self.time as i32 % 8 == 0 {
            self.space.forget_far(c.x, c.z, 260.0);
        }
        self.count_the_dark();
    }

    /// Send somebody off the stage at once.
    pub fn dismiss(&mut self, id: Id) {
        if let Some(i) = self.at.remove(&id) {
            if let Some(a) = self.live[i].take() {
                self.retire(*a);
            }
        }
    }

    pub(super) fn retire(&mut self, mut a: Live) {
        for (c, _) in a.doors.drain(..) {
            self.swing(c, false);
        }
        let trip = self.drive_out(&mut a);
        if let Some(j) = super::duty::thread(a.chore.take()) {
            self.threads.insert(a.id, j);
        }
        let q = self.soc.p_mut(a.id);
        q.at = a.pos.into();
        q.yaw = a.yaw;
        if let Some(l) = &a.lay {
            q.perch_mut().turn = l.fall.turn.to_array();
        }
        if q.alive() {
            // whoever cannot leave is still there when nobody is looking
            if a.scene.free && a.bound == Bound::Free {
                q.plight = None;
            }
            if !matches!(a.bound, Bound::Free | Bound::Led | Bound::Fast) {
                self.bonds.insert(a.id, a.bound);
            }
            let q = self.soc.p_mut(a.id);
            // what was felt in the moment sinks into the mood
            let heat = a.heat;
            let m = &mut q.mood;
            for n in crate::mood::Mood::NAMES {
                m.add(n, heat.get(n) * 0.3);
            }
            self.soc.resume(a.id);
            if let Some(t) = trip {
                self.soc.carry_on(a.id, t);
            }
        }
    }

    /// Hours go by at once: the player has slept through them, or somebody has moved the clock. Whoever was in sight lives through
    /// them like everybody else and is wherever they are by then, and so are the doors and the lamps.
    pub fn let_pass(&mut self, to: f64) {
        for i in 0..self.live.len() {
            if let Some(a) = self.live[i].take() {
                self.at.remove(&a.id);
                self.retire(*a);
            }
        }
        // (nobody looks on meanwhile: whoever was driving up to where one lies has got there by the end of it, `Society::roll_on`)
        let eye = self.soc.fleet.eye.take();
        self.soc.advance(to);
        self.soc.fleet.eye = eye;
        self.look_again();
    }
    /// It is not the hour it was a moment ago: see at once to whatever goes by the hour.
    pub fn look_again(&mut self) {
        (self.doors_t, self.muster_t) = (0.0, 0.0);
        self.lamps.hurry();
    }

    /// Give someone from the diary a body and a place to put it.
    pub fn embody(&mut self, id: Id) {
        if self.at.contains_key(&id) || !self.soc.p(id).alive() || id < 2 {
            return;
        }
        if self.soc.p(id).put() {
            self.as_it_was_put(id);
            return;
        }
        if self.soc.p(id).fast.is_some() {
            self.as_it_has_them(id);
            return;
        }
        if self.soc.is_at_home_there(id).is_some() {
            self.as_it_goes_about(id);
            return;
        }
        let clock = self.soc.clock;
        let w = Vec3::from(self.soc.whereabouts(id));
        let there = self.soc.errands[id as usize].as_ref().is_some_and(|e| e.arrive <= clock.t);
        // (somebody who only wonders whether they are held goes about their day like anybody)
        let kept = self.soc.p(id).plight.is_some() && self.soc.errands[id as usize].as_ref().is_none_or(|e| e.goal == Goal::Captive);
        let drives = if there || kept { None } else { self.drive_in(id) };
        if drives == Some(false) {
            return;
        }
        let mut a = self.body_of(id, w);
        if drives.is_some() {
            let v = self.soc.fleet.trips.get(&id).map_or(0, |t| t.id);
            (a.ride, a.anchored) = (Some((v, 0)), true);
            if let Some(v) = self.soc.fleet.get(v) {
                (a.pos, a.yaw) = v.sits(0);
            }
        } else if !there && !kept {
            // on the way: put them on the nearest street, for halfway between an upper floor and
            // the road is nowhere at all, and a straight line may cross a river
            let (x, z) = (w.x.floor() as i32, w.z.floor() as i32);
            let t = self.soc.land.map_at(x, z).cloned();
            let w = self.soc.land.street_by(x, z).map_or_else(|| Vec3::new(w.x, self.soc.land.level(w.x, w.z), w.z), Vec3::from);
            let tile = |q: Vec3| t.as_ref().map_or(WILD, |t| t.tile_at(q.x as i32, q.z as i32));
            let p = self.space.beside(&self.store, w, 9, |q| {
                (q - w).length() + match tile(q) { LOT => 14.0, WILD => 3.0, _ => 0.0 }
            });
            // not at the bottom of a well, nor up in somebody's loft: they will be somewhere
            // better in a moment
            let Some(p) = p.filter(|p| (p.y - w.y).abs() < 2.1 || tile(*p) != LOT) else { return };
            self.space.path(&self.store, p, p + Vec3::X * 500.0, 1.0, &Legs::default(), 40);
            if self.space.visited().count() < 25 {
                return;
            }
            a.pos = p;
        }
        self.soc.live.insert(id);
        if !kept {
            self.dressed_for(id, there);
        }
        self.script(&mut a, there);
        if kept {
            // exactly where they were left, unless somebody has filled that in
            let at = Vec3::from(self.soc.p(id).at);
            let c = (at + Vec3::Y * 0.3).floor().as_ivec3();
            let open = self.store.get(c.x, c.y, c.z).is_none_or(block::passable);
            a.pos = if open { at } else { self.room_for(at).unwrap_or(w) };
            (a.scene.due, a.scene.free) = (0.0, false);
        } else if there && !a.anchored {
            let e = self.soc.errands[id as usize].clone().expect("checked");
            // whoever has come to a shut shop is outside it
            let shut = self.soc.in_vain(id, e.goal, e.lot, e.with, e.arrive);
            let to = e.lot.filter(|_| shut).map_or(Vec3::from(e.to), |l| Vec3::from(self.soc.entry(l)));
            let me = a.pos;
            let c = (to + Vec3::Y * 0.3).floor().as_ivec3();
            let open = self.store.get(c.x, c.y, c.z).is_none_or(block::passable);
            // (what a party has stopped for may be nothing one can stand beside: then they are where they stopped)
            let stop = self.soc.trek_of(id).filter(|t| t.leg == super::trek::Leg::Look).map(|t| Vec3::from(t.to));
            let q = self.step_off(to, 2, |q| (q - me).length() * 0.2 + (q - to).length()).or_else(|| self.room_for(to)).or_else(|| stop.and_then(|s| self.step_off(s, 3, |q| (q - s).length()))).or(open.then_some(to));
            let Some(q) = q else {
                // (somebody has filled in the place they were going to)
                self.soc.live.remove(&id);
                return;
            };
            a.pos = q;
        }
        self.enter(a);
    }

    /// A body for somebody, at a point, before it steps onto the stage.
    pub(super) fn body_of(&mut self, id: Id, at: Vec3) -> Live {
        let clock = self.soc.clock;
        let q = self.soc.p_mut(id);
        let ph = q.pheno();
        let shape = match q.cuckoo.as_ref().and_then(|c| c.figure()) {
            Some(f) => f.shape(&ph),
            None => crate::body::shape::Shape::new(&ph, &crate::body::shape::Condition { age: q.age(&clock), fat: q.fat, muscle: q.muscle, pregnant: 0.0 }),
        };
        let (yaw, made) = (q.yaw, q.made());
        let mut a = Live::new(id, at, yaw, shape.h / 32.0, self.soc.seed);
        if !made { a.level = super::live::Level::of(&shape); }
        a.bound = self.bonds.get(&id).copied().unwrap_or_default();
        self.as_it_stands(&mut a);
        a
    }

    /// Everybody is drawn another way from now on (`body::real`): where the knees, the hips and the eyes of whoever is here are goes by that. How tall they are, and what they weigh, does not.
    pub fn remeasure(&mut self) {
        let clock = self.soc.clock;
        let all: Vec<Id> = self.live.iter().flatten().map(|a| a.id).collect();
        for id in all {
            let q = self.soc.p_mut(id);
            if q.made() || q.cuckoo.is_some() { continue; }
            let ph = q.pheno();
            let shape = crate::body::shape::Shape::new(&ph, &crate::body::shape::Condition { age: q.age(&clock), fat: q.fat, muscle: q.muscle, pregnant: 0.0 });
            if let Some(a) = self.get_mut(id) { a.level = super::live::Level::of(&shape); }
        }
    }

    /// Onto the stage, just where they are.
    pub(super) fn enter(&mut self, mut a: Live) {
        let id = a.id;
        self.soc.live.insert(id);
        self.bonds.remove(&id);
        a.was = a.pos;
        a.gaze = a.pos + dir_of(a.yaw) * 5.0 + Vec3::Y * a.tall;
        a.look_key = self.soc.p(id).look_key();
        a.chore = self.threads.remove(&id);
        if self.soc.p(id).follows == PLAYER && a.react.is_none() && a.bound == Bound::Free && !a.put {
            // they said they would come along, and that was before the night or the journey
            a.react = React::Follow { who: PLAYER };
        }
        let i = self.live.iter().position(|l| l.is_none()).unwrap_or_else(|| {
            self.live.push(None);
            self.live.len() - 1
        });
        self.at.insert(id, i);
        self.live[i] = Some(Box::new(a));
    }

    /// Set somebody down exactly here, wherever they were supposed to be going.
    pub fn put_here(&mut self, id: Id, at: Vec3) {
        if !self.at.contains_key(&id) && self.soc.p(id).alive() && id > 1 {
            let a = self.body_of(id, at);
            self.enter(a);
        }
    }

    /// Height of the outdoors at a point, or the level asked for when that is known.
    fn ground(&mut self, x: f32, z: f32, y: f32) -> f32 {
        // where there is a bridge, the bridge, and not the water under it
        let (cx, cz) = (x.floor() as i32, z.floor() as i32);
        let dry = self.space.spans(&self.store, cx >> 5, cz >> 5).and_then(|s| s.at(cx, cz).iter().filter(|s| s.flags & (space::FURN | space::WET | space::DEEP) == 0 && s.clear >= 13).map(|s| s.height()).filter(|h| (h - y).abs() < 6.0).min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs())));
        if let Some(h) = dry {
            return h;
        }
        if let Some(s) = self.space.stand(&self.store, Vec3::new(x, y, z)) {
            if (s.height() - y).abs() < 6.0 {
                return s.height();
            }
        }
        let mut r = Reader::new(&self.store);
        r.top(x.floor() as i32, z.floor() as i32).map_or(y, |t| t as f32)
    }

    pub fn swing(&mut self, c: (i32, i32, i32), open: bool) {
        if space::swing(&self.store, c.0, c.1, c.2, open) {
            self.events.push(Event::Door { x: c.0, y: c.1, z: c.2 });
            let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 1.0, c.2 as f32 + 0.5);
            self.events.push(Event::Sound { name: if open { "door_open" } else { "door_shut" }, at, loud: 0.5 });
            self.noises.push(Noise { at, loud: 5.0, by: 0, dire: false, plea: Plea::None });
        }
    }

    // ------------------------------------------------------------- plans

    /// The nearest prop that will do, on this floor.
    pub fn find_prop(&self, at: Vec3, r: f32, ok: impl Fn(&props::Prop) -> bool) -> Option<props::Prop> {
        let mut best: Option<(f32, props::Prop)> = None;
        let (x0, x1) = (((at.x - r) as i32) >> 5, ((at.x + r) as i32) >> 5);
        let (z0, z1) = (((at.z - r) as i32) >> 5, ((at.z + r) as i32) >> 5);
        for cx in x0..=x1 {
            for cz in z0..=z1 {
                let Some(c) = self.store.col(cx, cz) else { continue };
                let c = c.read();
                for q in &c.props {
                    let d = (q.pos[0] - at.x).hypot(q.pos[2] - at.z);
                    if d < r && (q.pos[1] - at.y).abs() < 1.8 && best.as_ref().is_none_or(|b| d < b.0) && ok(q) {
                        best = Some((d, q.clone()));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Is somebody already there?
    pub(super) fn free_seat(&self, at: Vec3) -> bool {
        !self.near(at, 0.6).any(|s| matches!(s.stance, Stance::Sit | Stance::Lie | Stance::Side) && (s.pos.y - at.y).abs() < 1.0)
    }
    /// Free, and nobody on their way to it.
    fn unspoken(&self, at: Vec3) -> bool {
        self.free_seat(at) && !self.live.iter().flatten().any(|a| a.plan.iter().any(|s| matches!(s, Step::Sit { at: q, .. } | Step::Lie { at: q, .. } if (*q - at).length_squared() < 0.16)))
    }

    fn seat_step(&mut self, at: Vec3, r: f32) -> Option<(Vec3, Step)> {
        let q = self.find_prop(at, r, |q| matches!(props::DEFS[q.kind as usize].what, Use::Sit(_)) && self.unspoken(Vec3::from(q.pos)))?;
        let h = props::rest_height(q.kind, q.culture, q.tier);
        let mut pos = Vec3::from(q.pos);
        // long seats take whoever comes, side by side
        let room = props::elbow_room(q.kind);
        if room > 0.0 {
            let side = Vec3::new(q.yaw.cos(), 0.0, -q.yaw.sin());
            pos += side * self.rng.range(-room, room);
        }
        Some((pos, Step::Sit { at: pos, yaw: q.yaw, h }))
    }

    /// The nearest floor to step down onto from somewhere: on this side of the wall, not
    /// out on the window ledge.
    pub fn step_off(&mut self, at: Vec3, reach: i32, mut score: impl FnMut(Vec3) -> f32) -> Option<Vec3> {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        // (seeing it will not do: one sees through a window)
        let q = self.space.beside(&store, at, reach, |q| score(q) + if space::parted(&mut r, at, q) { 100.0 } else { 0.0 })?;
        (!space::parted(&mut Reader::new(&store), at, q)).then_some(q)
    }

    /// Could they walk there from where they stand, without going round the houses? For places
    /// picked on a whim: the other side of a wall is near, and is not where anybody strolls to.
    pub(super) fn handy(&mut self, a: &Live, to: Vec3, most: usize) -> bool {
        self.within_reach(a, to, 0.8, most)
    }
    /// The same, when getting so near will do.
    pub(super) fn within_reach(&mut self, a: &Live, to: Vec3, ok: f32, most: usize) -> bool {
        let legs = self.legs(a);
        self.space.path(&self.store, a.pos, to, ok, &legs, most).1
    }

    /// A free bit of floor well inside a building, near something people use.
    pub(super) fn floor_in(&mut self, l: Place) -> Option<Vec3> {
        let e = Vec3::from(self.soc.entry(l));
        let near: Vec<Vec3> = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().map(|s| Vec3::from(s.at)).filter(|p| (p.y - e.y).abs() < 1.6 && (p.x - e.x).hypot(p.z - e.z) > 2.6).collect();
        if near.is_empty() {
            return None;
        }
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        for _ in 0..5 {
            let at = near[self.rng.below(near.len())];
            let taken: Vec<Vec3> = self.near(at, 4.0).filter(|s| !s.kept).map(|s| s.pos).chain(self.live.iter().flatten().filter_map(|a| a.goal)).collect();
            let k = self.rng.f32() * 6.0;
            let q = self.space.beside(&store, at, 2, |p| {
                let crowd = taken.iter().filter(|t| (**t - p).length_squared() < 0.8).count() as f32;
                crowd * 3.0 + if (p - e).length() < 2.6 { 9.0 } else { 0.0 } + ((p.x * 3.7 + p.z * 5.3 + k).sin() + 1.0) * 0.6 + if space::parted(&mut r, at, p) { 100.0 } else { 0.0 }
            });
            // (and not on the roof outside the window)
            let q = q.filter(|q| !space::parted(&mut r, at, *q));
            if q.is_some_and(|q| (q - e).length() > 2.4) {
                return q;
            }
        }
        None
    }

    /// Work out what an errand means in steps.
    pub fn script(&mut self, a: &mut Live, there: bool) {
        self.plot(a, there);
        if !there {
            // and what to get there in, if it is far
            self.by_cart(a);
        }
    }
    fn plot(&mut self, a: &mut Live, there: bool) {
        a.plan.clear();
        a.halt();
        a.haul = 1.15;
        a.arrived = false;
        a.t = 0.0;
        a.sub = 0.0;
        a.hold = [0; 2];
        a.chat = None;
        a.breach = None;
        let Some(e) = self.soc.errands[a.id as usize].clone() else { return };
        if self.acts_out(a, &e, there) || self.steps_out_of_there(a, &e) || !there && self.goes_about_that(a, &e) {
            // (one of those who live in a nest; or somebody who has got loose in one: `nest`)
            return;
        }
        if let Some(s) = self.as_it_was_told(a, &e) {
            // (one of those who were made, and somebody has told it: `sayso`)
            a.plan = s;
            return;
        }
        let to = Vec3::from(e.to);
        let spot = e.lot.and_then(|l| self.soc.spot(l, e.spot)).copied();
        let arch = e.lot.map(|l| self.soc.arch(l));
        let home = self.soc.p(a.id).home.map(|h| (h.town, h.lot));
        // nothing in particular to go to in there: anywhere but the doorway
        let to = if spot.is_none() && matches!(e.goal, Goal::Eat | Goal::Drink | Goal::Drinkup | Goal::Fun | Goal::Rest | Goal::Read | Goal::Worship | Goal::Learn | Goal::Shop | Goal::Arm) { e.lot.and_then(|l| self.floor_in(l)).unwrap_or(to) } else { to };
        let mut s: VecDeque<Step> = VecDeque::new();
        let front = |sp: &crate::civ::town::Spot| {
            let d = DIR[sp.dir as usize % 4];
            Vec3::from(sp.at) + Vec3::new(d.0 as f32, 0.0, d.1 as f32)
        };
        let brisk = if self.soc.p(a.id).need.list().iter().any(|n| *n < 0.15) { Pace::Brisk } else { Pace::Walk };
        if self.soc.in_vain(a.id, e.goal, e.lot, e.with, e.arrive.max(self.soc.clock.t)) {
            if let Some(l) = e.lot {
                // they do not know it yet
                let step = Vec3::from(self.soc.entry(l));
                let door = self.door_near(step, 3).map_or(step, |c| Vec3::new(c.0 as f32 + 0.5, c.1 as f32, c.2 as f32 + 0.5));
                a.plan.extend([Step::Go { to: step, ok: 1.3, pace: brisk }, Step::Vain { door }]);
                return;
            }
        }
        // the road, somebody's door, somebody's counter: whoever is out on an errand (`duty`)
        let sent = self.on_an_errand(a, &e);
        match e.goal {
            // under the sky: on a roll of blankets, near the fire, with somebody sitting up
            Goal::Sleep | Goal::Rest if e.lot.is_none() && self.soc.trek_of(a.id).is_some() => {
                let camp = e.goal == Goal::Sleep;
                let first = self.soc.trek_of(a.id).is_some_and(|t| t.who.len() > 1 && t.who[(self.soc.clock.hour() / 4.0) as usize % t.who.len()] == a.id);
                let fire = self.find_prop(to, 7.0, |q| q.kind == p::CAMPFIRE).map(|q| Vec3::from(q.pos));
                let mine = self.soc.trek_of(a.id).and_then(|t| t.who.iter().position(|w| *w == a.id)).unwrap_or(0);
                let beds: Vec<props::Prop> = if camp { self.beds_out(fire.unwrap_or(to), 7.0) } else { vec![] };
                if let Some(q) = beds.get(mine).filter(|_| !first) {
                    let at = Vec3::from(q.pos);
                    s.push_back(Step::Go { to: at, ok: 1.3, pace: Pace::Walk });
                    s.push_back(Step::Lie { at, yaw: q.yaw, h: props::rest_height(q.kind, q.culture, q.tier) });
                    s.push_back(Step::Stay(Stay::Bed));
                } else {
                    let a0 = mine as f32 * 2.1;
                    let by = fire.map_or(to, |f| f + Vec3::new(a0.cos() * 1.7, 0.0, a0.sin() * 1.7));
                    s.push_back(Step::Go { to: by, ok: 0.8, pace: Pace::Stroll });
                    s.push_back(Step::Face(fire.unwrap_or(to)));
                    s.push_back(Step::Stay(Stay::Still));
                }
            }
            Goal::Sleep => {
                if let Some(sp) = spot {
                    let bed = self.find_prop(to, 0.8, |q| matches!(props::DEFS[q.kind as usize].what, Use::Sleep(_)));
                    let (h, yaw, mut at) = match &bed {
                        Some(q) => (props::rest_height(q.kind, q.culture, q.tier), q.yaw, Vec3::from(q.pos)),
                        None => {
                            // (a bed that is a block of the house. Or somebody has had the bed, and there is the floor)
                            let c = to.floor().as_ivec3();
                            let built = self.store.get(c.x, c.y, c.z).is_none_or(|s| block::id(s) == ST_BED);
                            let floor = if built { to.y } else { space::footing(&mut Reader::new(&self.store), to.x, to.y, to.z).0 };
                            (if built { 0.5 } else { 0.04 }, -(sp.dir as f32) * std::f32::consts::FRAC_PI_2, Vec3::new(to.x, floor, to.z))
                        }
                    };
                    let wide = bed.as_ref().is_some_and(|q| q.kind != p::BUNK && props::sleeps(q.kind) == 2);
                    if wide {
                        // each has a side
                        let side = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * 0.38;
                        at += if self.soc.p(a.id).partner > a.id { side } else { -side };
                    }
                    s.push_back(Step::Go { to: at, ok: 1.7, pace: brisk });
                    // the last thing one does is put out the lamp, unless somebody is up
                    let lamp = self.find_prop(at, 3.6, |q| matches!(props::DEFS[q.kind as usize].what, Use::Light) && q.fill > 0.5);
                    if let Some(q) = lamp.filter(|_| !self.near(at, 5.0).any(|o| o.id != a.id && !o.head && matches!(o.stance, Stance::Stand | Stance::Sit))) {
                        s.push_back(Self::use_it(&q));
                    }
                    s.push_back(Step::Lie { at, yaw, h });
                    s.push_back(Step::Stay(Stay::Bed));
                }
            }
            Goal::Work if sent.is_some() => s = sent.unwrap_or_default(),
            Goal::Work | Goal::Guard if self.soc.at_its_own_place(a.id, &e) => {
                // whoever is there because they cannot be anywhere else finds something to do
                if let Some(l) = e.lot.filter(|_| !there) {
                    s.extend(self.open_up(a, l));
                }
                // (one page of the diary after another, and it is still between the same two shelves)
                let in_there = !there && self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32) == e.lot;
                if !in_there {
                    let at = spot.map_or(to, |sp| self.behind(&sp).map_or(to, |b| b.0));
                    s.push_back(Step::Go { to: at, ok: if spot.is_some() { 0.6 } else { 2.0 }, pace: brisk });
                }
                s.push_back(Step::Stay(Stay::Tend));
            }
            Goal::Work => {
                let role = self.soc.p(a.id).role;
                match spot {
                    Some(sp) => {
                        if let Some(l) = e.lot.filter(|_| !there) {
                            s.extend(self.open_up(a, l));
                        }
                        let serve = matches!(sp.what, SpotKind::Bench(b) if matches!(b, ST_COUNTER | ST_REGISTER | ST_ESPRESSO | ST_TAP | ST_STALL | ST_GUARD | ST_DESK));
                        // the keeper stands behind, the customer in front
                        let f = front(&sp);
                        let back = to * 2.0 - f;
                        let at = if serve && self.standable(back) { back } else { f };
                        s.push_back(Step::Go { to: at, ok: 0.45, pace: brisk });
                        s.push_back(Step::Face(to));
                        s.push_back(Step::Stay(if matches!(role, Role::Teacher | Role::Scholar | Role::Priest) && !serve { Stay::Teach } else if serve { Stay::Serve } else { Stay::Bench }));
                    }
                    // a bench in somebody's own four walls
                    None if e.lot.is_none() => {
                        s.push_back(Step::Go { to, ok: 1.25, pace: brisk });
                        s.push_back(Step::Face(to));
                        s.push_back(Step::Stay(Stay::Bench));
                    }
                    None => {
                        if let Some(l) = e.lot.filter(|_| !there) {
                            s.extend(self.open_up(a, l));
                        }
                        s.push_back(Step::Go { to, ok: 2.0, pace: brisk });
                        s.push_back(Step::Stay(match role {
                            Role::Farmer | Role::Miner | Role::Woodcutter | Role::Mason | Role::Gardener | Role::Fisher | Role::Herder | Role::Gravedigger => Stay::Field,
                            Role::Guard | Role::Soldier | Role::Captain | Role::Firefighter => Stay::Patrol,
                            Role::Dancer => Stay::Dance,
                            Role::Teacher | Role::Priest | Role::Actor | Role::Minstrel => Stay::Teach,
                            Role::Monk => Stay::Pray,
                            _ => Stay::Mill,
                        }));
                    }
                }
            }
            Goal::Guard => {
                s.push_back(Step::Go { to, ok: 2.5, pace: if e.haste { Pace::Run } else { Pace::Walk } });
                if e.haste {
                    // is that who all the noise was about?
                    let held = self.live.iter().flatten().filter(|l| l.id != a.id && (l.pos - to).length() < 22.0 && self.soc.p(l.id).plight.as_ref().is_some_and(|q| q.sure > 0.45)).map(|l| l.id).next();
                    if let Some(who) = held {
                        s.push_back(Step::Rescue { who });
                    }
                    s.push_back(Step::Do { act: Act::LookAround, secs: 3.4, at: None });
                }
                s.push_back(Step::Stay(Stay::Patrol));
            }
            Goal::Report => {
                let phone = self.soc.p(a.id).bag.count(HANDSET) > 0;
                let (ring, grave) = self.soc.p(a.id).word.as_ref().map_or((false, 0.0), |w| (w.ring, super::law::price(&w.m)));
                let pace = if ring || grave > 15.0 { Pace::Run } else { Pace::Brisk };
                if phone && !ring {
                    s.push_back(Step::Hold { right: HANDSET, left: 0 });
                    s.push_back(Step::Call);
                    s.push_back(Step::Hold { right: 0, left: 0 });
                }
                s.push_back(Step::Go { to, ok: if ring { 1.6 } else { 3.2 }, pace });
                s.push_back(if ring { Step::Toll } else { Step::Tell });
                s.push_back(Step::Wait(1.5));
            }
            Goal::Solitude => {
                if a.alone <= 0.0 && a.rng.chance(0.35) {
                    self.utter_at(a, 0, &Topic::Leave, 0.5);
                }
                let from = a.pos;
                let to = if (to - from).length() < 4.0 { self.hideaway(a, from).unwrap_or(to) } else { to };
                s.push_back(Step::Go { to, ok: 0.9, pace: Pace::Brisk });
                s.push_back(Step::Stay(Stay::Alone));
            }
            Goal::Captive => {
                s.push_back(Step::Stay(Stay::Still));
            }
            Goal::Revel => {
                let f = self.soc.feast(self.soc.p(a.id).town);
                s.push_back(Step::Go { to, ok: 1.8, pace: Pace::Walk });
                let mood = f.map(|f| f.mood);
                let k = a.rng.f32();
                s.push_back(match mood {
                    Some(super::nights::Mood_::Remember) => Step::Hold { right: CANDLE, left: 0 },
                    Some(super::nights::Mood_::Table) if k < 0.7 => Step::Hold { right: goods(self.fare(a.id, if k < 0.4 { Goal::Eat } else { Goal::Drinkup }, None)), left: 0 },
                    _ => Step::Hold { right: 0, left: 0 },
                });
                s.push_back(Step::Mingle { turns: 5 });
                s.push_back(Step::Stay(match mood { Some(super::nights::Mood_::Remember) => Stay::Still, Some(super::nights::Mood_::Dance) if k < 0.6 => Stay::Dance, _ => if k < 0.8 { Stay::Mill } else { Stay::Watch } }));
            }
            Goal::Busk => {
                s.push_back(Step::Go { to, ok: 1.2, pace: Pace::Walk });
                s.push_back(Step::Stay(Stay::Busk));
            }
            Goal::Eat | Goal::Drink | Goal::Drinkup => {
                let out = e.lot != home;
                let what = self.fare(a.id, e.goal, e.lot);
                // what is standing on the table already, before one goes to the larder
                let laid = if out { None } else { self.laid_out(a.id, e.goal, to) };
                if out {
                    if let Some((at, of)) = e.lot.and_then(|l| self.counter(l)) {
                        s.push_back(Step::Go { to: at, ok: 0.7, pace: brisk });
                        if of != 0 {
                            s.push_back(Step::Order { of, what: goods(what) });
                        }
                        // (and where there is a till with somebody in it, that is where one pays)
                        s.extend(self.steps_to_the_till(at, item::def(goods(what)).value * 1.3));
                        s.push_back(Step::Do { act: Act::PickUp, secs: 1.2, at: None });
                    }
                } else if let Some(q) = &laid {
                    s.push_back(Step::Go { to: q.pos.into(), ok: 1.35, pace: brisk });
                    s.push_back(Step::Grab { id: q.id, kind: q.kind, at: q.pos.into() });
                } else if let Some(q) = self.find_prop(to, 9.0, |q| matches!(props::DEFS[q.kind as usize].what, Use::Cook(_) | Use::Store(_))) {
                    s.push_back(Step::Go { to: q.pos.into(), ok: 1.35, pace: brisk });
                    s.push_back(Step::Face(q.pos.into()));
                    s.push_back(Step::Do { act: Act::Open, secs: 1.0, at: Some(Vec3::from(q.pos) + Vec3::Y * 0.9) });
                }
                if laid.is_none() {
                    s.push_back(Step::Hold { right: goods(what), left: 0 });
                }
                if let Some((at, mid)) = e.lot.filter(|_| out && e.goal == Goal::Drinkup).and_then(|l| self.out_in_front(a, l)) {
                    s.extend([Step::Go { to: at, ok: 0.4, pace: Pace::Stroll }, Step::Face(mid), Step::Stay(Stay::Outside)]);
                } else {
                    self.settle(&mut s, to, spot.is_some_and(|q| q.what == SpotKind::Seat), brisk);
                    s.push_back(Step::Stay(Stay::Seat));
                }
            }
            Goal::Relieve | Goal::Wash => {
                let bath = e.goal == Goal::Wash;
                let q = self.find_prop(to, 12.0, |q| match props::DEFS[q.kind as usize].what { Use::Relieve => !bath, Use::Wash(_) => bath, _ => false });
                let at = q.as_ref().map_or(to, |q| q.pos.into());
                s.push_back(Step::Go { to: at, ok: 1.2, pace: Pace::Brisk });
                s.push_back(Step::Face(at));
                s.push_back(match &q {
                    Some(q) => Self::use_it(q),
                    None => Step::Do { act: if bath { Act::Scrub } else { Act::None }, secs: if bath { 9.0 } else { 6.0 }, at: Some(at + Vec3::Y * 0.95) },
                });
                s.push_back(Step::Stay(Stay::Still));
            }
            Goal::Chat | Goal::Visit | Goal::Court => {
                if let Some(l) = e.lot.filter(|l| !there && ARCHES[self.soc.arch(*l) as usize].cat == Cat::Home) {
                    s.extend(self.steps_to_the_bell(a, l));
                }
                s.push_back(Step::Go { to, ok: 2.2, pace: Pace::Walk });
                if e.with > 1 {
                    s.push_back(Step::Talk { who: e.with, turns: if e.goal == Goal::Chat { 6 } else { 9 } });
                } else {
                    s.push_back(Step::Mingle { turns: 6 });
                }
                // (and there is no chair to be had under a lamp)
                s.push_back(Step::Stay(if e.goal == Goal::Chat || e.lot.is_none() { Stay::Mill } else { Stay::Seat }));
            }
            Goal::Fun => {
                let a0 = arch.unwrap_or(PARK);
                let stay = match a0 { THEATRE | MUSIC_HALL | BANDSTAND | ARENA => Stay::Watch, CLUB => Stay::Dance, GYM | ARCADE => Stay::Bench, _ => Stay::Mill };
                if let Some((at, mid)) = e.lot.and_then(|l| self.out_in_front(a, l)) {
                    s.extend([Step::Go { to: at, ok: 0.4, pace: Pace::Walk }, Step::Face(mid), Step::Stay(Stay::Outside)]);
                } else {
                    // (and where one has to pay to come in one does that first, if there is somebody in the till)
                    if let Some(l) = e.lot.filter(|_| !there) { s.extend(self.steps_to_come_in(l, to)); }
                    s.push_back(Step::Go { to, ok: 1.6, pace: Pace::Walk });
                    if stay == Stay::Watch || a0 == CASINO {
                        self.settle(&mut s, to, true, Pace::Walk);
                    }
                    s.push_back(Step::Stay(stay));
                }
            }
            Goal::Rest | Goal::Read => {
                if e.goal == Goal::Read {
                    let q = self.find_prop(to, 10.0, |q| matches!(props::DEFS[q.kind as usize].what, Use::Read(v) if v >= 0.4) && q.fill > props::AWAY);
                    if let Some(q) = &q {
                        s.push_back(Step::Go { to: q.pos.into(), ok: 1.4, pace: Pace::Walk });
                        s.push_back(if props::DEFS[q.kind as usize].carry { Step::Grab { id: q.id, kind: q.kind, at: q.pos.into() } } else { Step::Do { act: Act::PickUp, secs: 1.2, at: Some(Vec3::from(q.pos) + Vec3::Y) } });
                    }
                    if q.is_none_or(|q| !props::DEFS[q.kind as usize].carry) {
                        s.push_back(Step::Hold { right: goods(p::BOOK), left: 0 });
                    }
                }
                self.settle(&mut s, to, true, Pace::Walk);
                s.push_back(Step::Stay(Stay::Seat));
            }
            Goal::Worship => {
                s.push_back(Step::Go { to, ok: 2.6, pace: Pace::Walk });
                s.push_back(Step::Stay(Stay::Pray));
            }
            Goal::Learn => {
                self.settle(&mut s, to, true, Pace::Walk);
                s.push_back(Step::Stay(Stay::Study));
            }
            Goal::Play => {
                s.push_back(Step::Go { to, ok: 3.0, pace: Pace::Run });
                s.push_back(Step::Stay(Stay::Play));
            }
            Goal::Shop => {
                if let Some((at, of)) = e.lot.and_then(|l| self.counter(l)) {
                    s.push_back(Step::Go { to: at, ok: 2.6, pace: Pace::Walk });
                    s.push_back(Step::Do { act: Act::LookAround, secs: 3.4, at: None });
                    s.push_back(Step::Go { to: at, ok: 0.7, pace: Pace::Stroll });
                    let l = e.lot.expect("matched above");
                    let what = self.soc.lots.get(&l).and_then(|f| f.stock.iter().next().map(|s| s.id)).unwrap_or(goods(p::BREAD));
                    if of != 0 {
                        s.push_back(Step::Order { of, what });
                    }
                    s.extend(self.steps_to_the_till(at, item::def(what).value * 1.3));
                    s.push_back(Step::Do { act: Act::PickUp, secs: 1.2, at: None });
                } else {
                    s.push_back(Step::Go { to, ok: 1.8, pace: Pace::Walk });
                }
                s.push_back(Step::Stay(Stay::Mill));
            }
            Goal::Explore if self.soc.before_them(a.id).is_some() => {
                // they have stopped for something: up to it, a hand on it, and then whatever they came for
                let f = self.soc.before_them(a.id).expect("just looked");
                let c = Vec3::new(f.at[0] as f32 + 0.5, f.at[1] as f32 + 0.5, f.at[2] as f32 + 0.5);
                let cave = f.sort == super::trek::Sort::Cave;
                // (what grows in a crown has a floor under it as well, and so has what lies in a hollow of the hill: but who gets there?)
                let foot = self.beside_it(a, c, cave).filter(|f| there || self.within_reach(a, *f, 1.3, 1500)).unwrap_or(to);
                let digs = self.soc.trek_of(a.id).is_some_and(|t| matches!(t.aim, super::trek::Aim::Fetch(_)) && t.way.is_empty() && !t.back);
                if cave {
                    s.push_back(Step::Hold { right: TORCH, left: 0 });
                }
                s.push_back(Step::Go { to: foot, ok: 1.3, pace: Pace::Walk });
                s.push_back(Step::Face(c));
                s.push_back(Step::Do { act: Act::Point, secs: 1.4, at: Some(c) });
                s.push_back(Step::Do { act: if cave { Act::LookAround } else { Act::PickUp }, secs: 2.6, at: Some(c) });
                s.push_back(Step::Stay(if digs { Stay::Field } else { Stay::Mill }));
            }
            Goal::Arm => {
                let l = e.lot.unwrap_or_default();
                // what hangs on the wall first, and then whoever is standing in front of it
                if let Some(q) = self.find_prop(to, 9.0, |q| matches!(q.kind, p::WEAPON_RACK | p::DISPLAY_CASE)) {
                    s.push_back(Step::Go { to: q.pos.into(), ok: 1.5, pace: Pace::Walk });
                    s.push_back(Step::Face(q.pos.into()));
                    s.push_back(Step::Do { act: Act::Think, secs: 3.2, at: Some(Vec3::from(q.pos) + Vec3::Y * 0.9) });
                }
                let keeper = self.soc.present(l).find(|w| *w != a.id && self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(w)) && self.at.contains_key(w));
                match (self.counter(l), keeper) {
                    (Some((at, _)), _) => s.push_back(Step::Go { to: at, ok: 0.7, pace: Pace::Stroll }),
                    // (a smith has no counter. One stands about until he looks up)
                    (None, Some(who)) => s.push_back(Step::Near { who, gap: 1.5, pace: Pace::Walk }),
                    _ => s.push_back(Step::Go { to, ok: 1.8, pace: Pace::Walk }),
                }
                s.push_back(Step::Haggle { lot: l });
                s.push_back(Step::Stay(Stay::Mill));
            }
            Goal::Forage if e.lot.is_some_and(|l| self.soc.arch(l) == RECYCLER) => {
                // with both arms in it, up to the elbow, and then in the next
                let heaps = self.about(to, 26.0, 6.0, |q| matches!(q.kind, p::PART_HEAP | p::PART_BIN));
                for _ in 0..3 {
                    let Some(q) = (!heaps.is_empty()).then(|| self.rng.pick(&heaps).clone()) else { break };
                    s.push_back(Step::Go { to: q.pos.into(), ok: 1.5, pace: Pace::Walk });
                    s.push_back(Step::Face(q.pos.into()));
                    s.push_back(Step::Do { act: Act::Gather, secs: 9.0, at: Some(Vec3::from(q.pos) + Vec3::Y * 0.5) });
                }
                s.push_back(Step::Stay(Stay::Mill));
            }
            Goal::Refit => {
                let l = e.lot.unwrap_or_default();
                // whoever it is about, and is standing about here, is told to come along
                if self.get(e.with).is_some_and(|b| !b.put && b.bound == Bound::Free) {
                    let door = self.counter(l).map_or(to, |c| c.0);
                    self.over_to(e.with, door, l);
                }
                // whoever has it on them goes to the side where it is seen to; whoever comes about somebody else goes to the counter
                let own = self.soc.p(a.id).made();
                if !own {
                    // (and first of all along the window)
                    if let Some(q) = self.find_prop(to, 14.0, |q| matches!(q.kind, p::PLINTH | p::HEAD_SHELF)) {
                        s.push_back(Step::Go { to: q.pos.into(), ok: 1.9, pace: Pace::Stroll });
                        s.push_back(Step::Face(q.pos.into()));
                        s.push_back(Step::Do { act: Act::Think, secs: 3.4, at: Some(Vec3::from(q.pos) + Vec3::Y * 1.4) });
                    }
                    // (whoever has come for one of those on the rack has them come forward, one after another)
                    s.extend(self.steps_to_the_rack(a, l, to));
                }
                match self.counter(l) {
                    Some((at, _)) => s.push_back(Step::Go { to: at, ok: 0.8, pace: Pace::Walk }),
                    None => s.push_back(Step::Go { to, ok: 1.8, pace: Pace::Walk }),
                }
                s.push_back(Step::Haggle { lot: l });
                s.push_back(Step::Stay(if own { Stay::Still } else { Stay::Mill }));
            }
            Goal::Stroll | Goal::Explore | Goal::Trade | Goal::Forage => {
                s.push_back(Step::Go { to, ok: 2.5, pace: if e.goal == Goal::Stroll { Pace::Stroll } else { Pace::Walk } });
                let work = e.goal == Goal::Forage || self.soc.trek_of(a.id).is_some_and(|t| t.leg == super::trek::Leg::Look && matches!(t.aim, super::trek::Aim::Fetch(_)));
                s.push_back(Step::Stay(if work { Stay::Field } else { Stay::Mill }));
            }
            Goal::Build => {
                s.push_back(Step::Go { to, ok: 2.5, pace: Pace::Walk });
                s.push_back(Step::Stay(Stay::Build));
            }
            Goal::Beg => {
                s.push_back(Step::Go { to, ok: 2.5, pace: Pace::Stroll });
                s.push_back(Step::Stay(Stay::Beg));
            }
            Goal::Steal if self.soc.raider(a.id).is_some() => {
                // whoever has had them in view for a while took them for strangers like any others: now everybody looks again, and so do they
                let me = a.id;
                a.seen.clear();
                self.live.iter_mut().flatten().for_each(|b| b.seen.retain(|q| q.id != me));
                // nobody who comes with six others and a torch goes on tiptoe
                s.push_back(Step::Go { to, ok: 1.8, pace: Pace::Run });
                let l = e.lot.expect("a raider has a door to go to");
                if let Some(d) = self.front_door(l) {
                    s.push_back(Step::Do { act: Act::Kick, secs: 1.6, at: Some(Vec3::new(d.0 as f32 + 0.5, d.1 as f32 + 1.0, d.2 as f32 + 0.5)) });
                    s.push_back(Step::Lock { cell: d, shut: false });
                }
                // in, to wherever something is sold or made, and out again
                let q = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize];
                if let Some(b) = q.spots.iter().find(|s| matches!(s.what, SpotKind::Bench(_))).or(q.spots.first()) {
                    s.push_back(Step::Go { to: b.at.into(), ok: 2.2, pace: Pace::Run });
                }
                s.push_back(Step::Do { act: Act::PickUp, secs: 1.2, at: None });
                s.push_back(Step::Do { act: Act::PickUp, secs: 1.2, at: None });
                s.push_back(Step::Go { to, ok: 2.4, pace: Pace::Run });
                s.push_back(Step::Stay(Stay::Still));
            }
            Goal::Steal if e.with > PLAYER && self.soc.p(e.with).made() => {
                // up to somebody who does not move, with a spanner; and away
                s.push_back(Step::Go { to, ok: 2.6, pace: Pace::Sneak });
                s.push_back(Step::Near { who: e.with, gap: 0.8, pace: Pace::Sneak });
                s.push_back(Step::Strip { who: e.with });
                s.push_back(Step::Go { to: Vec3::from(home.map_or(e.from, |h| self.soc.entry(h))), ok: 2.4, pace: Pace::Brisk });
                s.push_back(Step::Stay(Stay::Mill));
            }
            Goal::Steal => {
                s.push_back(Step::Go { to, ok: 1.6, pace: Pace::Sneak });
                s.push_back(Step::Do { act: Act::Open, secs: 2.4, at: Some(to + Vec3::Y) });
                s.push_back(Step::Stay(Stay::Still));
            }
            Goal::Mourn => {
                let q = self.find_prop(to, 24.0, |q| q.kind == p::TOMBSTONE);
                s.push_back(Step::Go { to: q.map_or(to, |q| q.pos.into()), ok: 1.5, pace: Pace::Stroll });
                s.push_back(Step::Stay(Stay::Mourn));
            }
            Goal::Heal => {
                let bed = self.find_prop(to, 14.0, |q| q.kind == p::STRETCHER);
                match bed {
                    Some(q) => {
                        s.push_back(Step::Go { to: q.pos.into(), ok: 1.7, pace: Pace::Walk });
                        s.push_back(Step::Lie { at: q.pos.into(), yaw: q.yaw, h: props::rest_height(q.kind, q.culture, q.tier) });
                        s.push_back(Step::Stay(Stay::Bed));
                    }
                    None => {
                        s.push_back(Step::Go { to, ok: 2.0, pace: Pace::Walk });
                        s.push_back(Step::Stay(Stay::Seat));
                    }
                }
            }
            Goal::Hide => {
                s.push_back(Step::Go { to, ok: 1.8, pace: Pace::Run });
                s.push_back(Step::Stay(Stay::Hide));
            }
            Goal::Charge => s = self.steps_to_the_wall(a, to, e.lot),
        }
        // somebody keeps the files there, and there is something one would like to know first; and before that there may be somebody in a box beside the door
        if let Some(l) = e.lot.filter(|_| !there) {
            let mut first = self.some_look_into_the_heap(a, &e, l);
            first.extend(self.some_ring_first(a, &e, l));
            first.extend(self.steps_to_the_files(a, &e, l, to));
            for k in first.into_iter().rev() {
                s.push_front(k);
            }
        }
        // whoever has been told where that is by somebody in a post on the corner has it pointed out to them first
        if let Some(l) = e.lot.filter(|_| !there) {
            for k in self.steps_to_the_post(a, l).into_iter().rev() {
                s.push_front(k);
            }
        }
        // a full house has a line outside it
        if let Some(l) = e.lot.filter(|l| !there && matches!(e.goal, Goal::Drinkup | Goal::Fun) && matches!(self.soc.arch(*l), CLUB | CASINO | MUSIC_HALL | THEATRE | TAVERN | INN | NOODLES)) {
            if self.soc.room_for_more(l) + self.in_the_line(l, None) <= 0 && self.front_door(l).is_some() {
                s.push_front(Step::Line { lot: l });
                s.push_front(Step::Go { to: Vec3::from(self.soc.entry(l)), ok: 3.4, pace: Pace::Walk });
            }
        }
        if there {
            // already at it: skip the walking and put them in place
            let mut keep = VecDeque::new();
            for q in s {
                match q {
                    Step::Sit { at, yaw, h } => {
                        self.mount(a, at, yaw, h, Stance::Sit);
                    }
                    Step::Lie { at, yaw, h } => {
                        let st = if a.rng.chance(0.4) { Stance::Side } else { Stance::Lie };
                        self.mount(a, at, yaw, h, st);
                    }
                    Step::Hold { right, left } => a.hold = [left, right],
                    Step::Grab { kind, .. } => a.hold = [0, goods(kind)],
                    Step::Go { to, .. } => a.pos = to,
                    Step::Face(at) => a.yaw = yaw_of(at - a.pos),
                    Step::Stay(_) => keep.push_back(q),
                    Step::Talk { .. } => keep.push_back(q),
                    _ => {}
                }
            }
            a.plan = keep;
            a.arrived = true;
        } else {
            a.plan = s;
        }
    }

    pub(super) fn standable(&mut self, at: Vec3) -> bool {
        self.space.stand(&self.store, at).is_some_and(|s| (s.height() - at.y).abs() < 0.7 && s.clear >= 13)
    }

    /// Find a chair and sit, or stand about if there is none.
    fn settle(&mut self, s: &mut VecDeque<Step>, to: Vec3, chair: bool, pace: Pace) {
        if let Some((at, sit)) = self.seat_step(to, if chair { 4.0 } else { 9.0 }) {
            s.push_back(Step::Go { to: at, ok: 1.3, pace });
            s.push_back(sit);
        } else {
            s.push_back(Step::Go { to, ok: 1.6, pace });
        }
    }

    /// Where a customer stands, and who will serve them.
    pub(super) fn counter(&mut self, l: (u16, u16)) -> Option<(Vec3, Id)> {
        let lot = self.soc.land.towns[l.0 as usize].lots.get(l.1 as usize)?;
        let mut best = None;
        for (i, s) in lot.spots.iter().enumerate() {
            let SpotKind::Bench(b) = s.what else { continue };
            if !matches!(b, ST_COUNTER | ST_REGISTER | ST_ESPRESSO | ST_TAP | ST_STALL | ST_STOVE | ST_BUTCHER) {
                continue;
            }
            let who = self.soc.owner(l, i as u16);
            let d = DIR[s.dir as usize % 4];
            let at = Vec3::from(s.at) + Vec3::new(d.0 as f32, 0.0, d.1 as f32) * 1.1;
            // (whoever has the whole place to see to is somewhere between the shelves, and comes when somebody stands there: `chores`)
            let there = who != 0 && self.get(who).is_some_and(|k| (k.pos - Vec3::from(s.at)).length() < if matches!(k.plan.front(), Some(Step::Stay(Stay::Tend))) { 30.0 } else { 4.0 });
            if there || best.is_none() {
                best = Some((at, if there { who } else { 0 }));
                if there {
                    break;
                }
            }
        }
        best
    }

    pub(super) fn mount(&mut self, a: &mut Live, at: Vec3, yaw: f32, h: f32, st: Stance) {
        a.pos = at;
        a.yaw = yaw;
        a.vel = Vec3::ZERO;
        a.seat = h;
        a.stance = st;
        a.bearing = yaw;
        a.anchored = true;
        a.halt();
    }
    /// Is there anything of them to sit down on, and would the chair have it?
    pub(super) fn has_a_lap(&self, id: Id) -> bool {
        self.soc.p(id).droid.as_ref().is_none_or(|d| matches!(d.go(), Go::Walk | Go::Hop) && d.tall() < 2.1)
    }
    /// Nobody stays on a chair without meaning to. (In a bed is another matter.)
    pub fn slump(&mut self, a: &mut Live) {
        if a.stance == Stance::Sit {
            self.dismount(a);
        }
    }
    /// Get off whatever one is on, onto the floor beside it.
    pub fn dismount(&mut self, a: &mut Live) {
        if !a.anchored {
            return;
        }
        a.anchored = false;
        a.stance = Stance::Stand;
        let f = a.pos + dir_of(a.yaw) * 0.7;
        let at = a.pos;
        if let Some(p) = self.step_off(at, 2, |q| (q - f).length()) {
            a.pos = p;
        }
        a.seat = 0.0;
    }

    // ------------------------------------------------------------- the step

    fn live_one(&mut self, a: &mut Live, dt: f32) {
        a.cool = (a.cool - dt).max(0.0);
        if let Some(l) = &mut a.say {
            l.t += dt;
            if l.t > l.secs {
                a.say = None;
            }
        }
        // fast feeling cools to the mood beneath it
        let k = (-dt * 0.22).exp();
        a.heat.fade(k);
        a.dizzy = (a.dizzy - dt).max(0.0);
        let mut want = Vec3::ZERO;
        if !self.soc.p(a.id).alive() {
            if a.lay.is_some() {
                // (what there is left of somebody who was only a head goes on rolling for as long as it was going to)
                self.lies(a, dt);
                return;
            }
            self.slump(a);
            a.stance = Stance::Down;
            a.act = Act::None;
            self.drift(a, want, dt);
            return;
        }
        if a.posed {
            return;
        }
        if self.stays_there(a, dt) {
            return;
        }
        if self.held_fast(a, dt) {
            return;
        }
        self.handle_arms(a, dt);
        self.under_arms(a, dt);
        if a.ride.is_some() {
            self.riding(a, dt);
            self.live_through(a, dt);
            return;
        }
        if a.bound == Bound::Hung && a.stance == Stance::Hang {
            // nothing to do but hang there, and now and then to fight it
            if a.rng.chance(dt * 0.35) {
                a.vel += Vec3::new(a.rng.range(-1.6, 1.6), 0.4, a.rng.range(-1.6, 1.6));
            }
            self.drift(a, want, dt);
            return;
        }
        if let Some((v, from, till)) = a.leap {
            // in mid-air, or as good as
            if self.time >= till {
                a.leap = None;
            } else if self.time >= from {
                if self.time < from + dt {
                    a.vel.y = 2.4;
                }
                a.act = Act::None;
                self.drift(a, v, dt);
                return;
            }
        }
        if let Some(v) = self.reeling(a, dt) {
            self.drift(a, v, dt);
            self.live_through(a, dt);
            return;
        }
        if a.react.is_none() && a.chat.is_none() && a.bound == Bound::Free && self.you.here && self.soc.p(a.id).made() && self.soc.p(a.id).follows == PLAYER && !self.soc.called_over(a.id) && !matches!(a.plan.front(), Some(Step::See)) {
            // (it has looked at whatever it was, and is still coming along)
            a.react = React::Follow { who: PLAYER };
        }
        let react = a.react;
        if a.bound == Bound::Led && !matches!(react, React::Held { .. } | React::Down { .. } | React::Fight { .. }) {
            // on a chain there is only one thing to think about
            a.react = React::None;
            want = self.on_the_chain(a, dt);
        } else if !react.is_none() {
            want = self.respond(a, dt);
        } else if self.soc.p(a.id).bare_faced() {
            // (they do not chat, are not cold, and do not wonder where they are)
            want = self.follow_plan(a, dt);
        } else if a.chat.is_some() && self.soc.raider(a.id).is_none() {
            // (whoever has come to rob the place has nothing more to say to anybody)
            self.converse(a, dt);
        } else if a.listens.is_some() && self.hears_them_out(a, dt) {
            want = Vec3::ZERO;
        } else if let Some(v) = self.fret(a, dt) {
            want = v;
        } else {
            if a.anchored && a.stance == Stance::Sit {
                self.turn(a, a.bearing, dt * 0.6);
            }
            if ((self.time * 20.0) as u32).wrapping_add(a.id) % 32 == 0 {
                self.what_with_it(a);
            }
            want = self.follow_plan(a, dt);
        }
        self.mind_dress(a);
        want = self.carry_oneself(a, want);
        if a.knee > 0.0 {
            // on one knee: they can still do things with their hands
            want = Vec3::ZERO;
        }
        if a.dizzy > 0.5 && want.length_squared() > 0.01 {
            // the street will not stay where it is
            let w = (self.time * 1.9 + a.id as f32).sin() * (a.dizzy / 6.0).min(1.0) * 0.9;
            want = glam::Quat::from_rotation_y(w) * want * 0.65;
        }
        self.drift(a, want, dt);
        // (and there are those whom one hears coming: `tread`)
        self.treads(a, dt);
        self.shut_doors(a, dt);
        self.live_through(a, dt);
    }

    /// Hours pass on the stage as they do off it, only one at a time.
    pub(super) fn live_through(&mut self, a: &mut Live, dt: f32) {
        a.idle += dt;
        if a.idle < 1.0 {
            return;
        }
        let secs = std::mem::take(&mut a.idle);
        let hours = secs * self.soc.pace / 60.0;
        a.lived += hours;
        let ph = self.soc.p_mut(a.id).pheno();
        let there = a.arrived || matches!(a.plan.front(), Some(Step::Stay(_)));
        let held = self.soc.p(a.id).plight.as_ref().is_some_and(|q| q.sure > 0.45);
        let goal = self.soc.errands[a.id as usize].as_ref().map_or(Goal::Shop, |e| if held || a.bound != Bound::Free { Goal::Captive } else if there { e.goal } else { Goal::Shop });
        let goal = if self.soc.p(a.id).made() { self.really(a, goal) } else { goal };
        let p = self.soc.p_mut(a.id);
        super::mind::spend(p, &ph, goal, hours);
        super::mind::famine(p, hours);
        // flesh knits by the calendar; it bleeds by the clock
        let whole = p.body.health();
        // (and neither, where nothing in one goes on)
        if !p.fast.is_some_and(|b| b.stills()) { p.body.knit((hours - secs / 3600.0).max(0.0), &ph.med); }
        if p.fate.deathless && !p.made() {
            // (theirs comes to a point a second, and this is in it. Whoever was put together has a clock of their own for that, and one
            // that is switched off is not to come to by it)
            p.body.endure(whole, 0.0);
        }
    }

    /// Is there something on their mind that will not wait for the errand to be over?
    fn pressing(&mut self, a: &mut Live) -> bool {
        if self.time < a.pressed {
            return false;
        }
        a.pressed = self.time + 2.0;
        let p = self.soc.p(a.id);
        let goal = self.soc.errands[a.id as usize].as_ref().map(|e| e.goal);
        let news = p.word.is_some() && goal != Some(Goal::Report) && !p.role.law();
        // or simply too many people in the room
        let full = p.crowded > 0.93 && !matches!(goal, Some(Goal::Solitude | Goal::Report | Goal::Sleep | Goal::Guard | Goal::Hide)) && a.rng.chance(0.25);
        // or what they are for will not leave them alone (`duty`)
        let itch = self.soc.homesick(a.id, goal);
        if news || full || itch {
            a.pressed = self.time + 25.0;
        }
        news || full || itch
    }

    /// Something remembered lying about, worth the walk now that there is nothing else on.
    fn tempted(&mut self, a: &mut Live) {
        let now = self.soc.clock.t;
        let q = self.soc.p(a.id);
        if q.made() {
            // (there is nothing in it for somebody who owns nothing)
            return;
        }
        let poor = (1.0 - q.coins / 30.0).clamp(0.0, 1.0);
        let greed = 0.25 * q.has_tag("greedy") as u8 as f32 + 0.2 * q.has_tag("sly") as u8 as f32 + 0.1 * q.has_tag("thrifty") as u8 as f32 - 0.25 * q.has_tag("honest") as u8 as f32;
        let me = a.pos;
        let grown = q.adult(&self.soc.clock);
        let best = q
            .haunts
            .iter()
            .filter_map(|h| if let About::Thing(i) = h.what { Some((h, i)) } else { None })
            .filter(|h| grown || !matches!(item::def(h.1).kind, What::Weapon(_) | What::Ammo))
            .map(|(h, i)| {
                let d = (Vec3::from(h.at) - me).length();
                let use_ = match item::def(i).kind { What::Food { food, water, .. } => ((0.6 - q.need.food).max(0.0) * food * 4.0 + (0.6 - q.need.water).max(0.0) * water * 4.0).min(1.0), What::Heal(_) => q.body.plight(), _ => 0.0 };
                (h.firm(now) * (use_ + h.worth * (0.4 + poor * 0.8 + greed)) - d * 0.006, i, Vec3::from(h.at), d)
            })
            .filter(|v| v.3 < 70.0)
            .max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((v, item, at, _)) = best {
            if v > 0.16 {
                a.plan.push_front(Step::Fetch { item, at });
                a.plan.push_front(Step::Go { to: at, ok: 1.1, pace: Pace::Walk });
            }
        }
    }

    /// Carry out the plan; when it runs dry the errand is over.
    fn follow_plan(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        a.t += dt;
        let now = self.soc.clock.t;
        let over = self.soc.errands[a.id as usize].as_ref().is_none_or(|e| now >= e.until && (a.arrived || now >= e.until + 90.0)) || self.pressing(a);
        // (they are on their way to the till, or to whoever keeps the files: that comes first)
        let last = a.arrived && matches!((a.plan.front(), a.plan.get(1)), (Some(Step::Go { .. }), Some(Step::Pay { .. } | Step::Ask { .. }))) && now < self.soc.errands[a.id as usize].as_ref().map_or(now, |e| e.until + 240.0);
        if over && !last && !matches!(a.plan.front(), Some(Step::Do { .. } | Step::Talk { .. } | Step::Order { .. } | Step::Haggle { .. } | Step::Try { .. } | Step::Show { .. } | Step::Tell | Step::Call | Step::Toll | Step::Rescue { .. })) && !a.plan.front().is_some_and(|s| s.firm()) || a.plan.is_empty() {
            if !self.before_they_go(a) { self.turn_page(a); }
            return Vec3::ZERO;
        }
        // a rifle lying in the road is not walked past
        if ((self.time * 20.0) as u32).wrapping_add(a.id) % 50 == 0 && matches!(a.plan.front(), Some(Step::Go { .. } | Step::Wait(_) | Step::Stay(Stay::Mill | Stay::Patrol | Stay::Serve | Stay::Still | Stay::Alone))) && self.eye_arms(a) {
            return Vec3::ZERO;
        }
        let step = a.plan.front().cloned().expect("not empty");
        let mut done = false;
        let mut want = Vec3::ZERO;
        match &step {
            Step::Bear { who, what } => (want, done) = self.bears(a, *who, *what, dt),
            Step::Claim { it, of, part } => (want, done) = self.claims(a, *it, *of, *part, dt),
            Step::Take { who } => (want, done) = self.takes_her(a, *who, dt),
            Step::Go { to, ok, pace } => match self.go(a, *to, *ok, *pace, dt) {
                Reach::Going(v) => want = v,
                Reach::There => done = true,
                Reach::Cannot if a.plan.iter().any(|s| matches!(s, Step::Board(_))) => {
                    // the cart cannot be got at: then without it
                    a.plan.pop_front();
                    self.on_foot(a);
                    return Vec3::ZERO;
                }
                Reach::Cannot if matches!(a.plan.get(1), Some(Step::Ask { .. } | Step::Pay { .. })) => {
                    // one cannot get at the till, or the box, or whatever it is: then without that. It is not what one has come for
                    a.plan.drain(..2);
                    a.t = 0.0;
                    return Vec3::ZERO;
                }
                Reach::Cannot => {
                    // there is no way: think of something else to do
                    self.lost += 1;
                    let crowd = self.near(a.pos, 1.0).filter(|s| s.id != a.id).count();
                    let next = a.way.get(a.wi).map_or("no way".into(), |w| format!("next {:?} {:.1} {:.1} {:.1}{}", w.gait, w.at.x - a.pos.x, w.at.y - a.pos.y, w.at.z - a.pos.z, if w.door { " door" } else { "" }));
                    let why = format!("{next}, wall {:.0} {:.0}, {crowd} close by, {} bends left, {:?}", a.touch.wall.x, a.touch.wall.z, a.far.len(), a.react);
                    self.woes.push_back((a.id, a.pos, *to, why));
                    if self.woes.len() > 64 {
                        self.woes.pop_front();
                    }
                    if let Some(e) = &mut self.soc.errands[a.id as usize] {
                        e.arrive = now;
                        e.until = now;
                        if let Some(l) = e.lot {
                            self.soc.dead_ends.retain(|_, t| *t > now);
                            self.soc.dead_ends.insert((a.id, l), now + 4.0 * crate::time::HOUR);
                        }
                    }
                    a.arrived = true;
                    self.turn_page(a);
                    a.plan.push_front(Step::Wait(1.2));
                    return Vec3::ZERO;
                }
            },
            Step::Near { who, gap, pace } => match self.shade(*who).copied() {
                Some(s) => {
                    let d = s.pos - a.pos;
                    if d.length() < *gap + 0.25 {
                        self.turn(a, yaw_of(d), dt);
                        done = true;
                    } else {
                        match self.go(a, s.pos - d.normalize_or_zero() * *gap, 0.5, *pace, dt) {
                            Reach::Going(v) => want = v,
                            _ => done = a.t > 12.0 || d.length() < *gap + 1.0,
                        }
                    }
                }
                None => done = true,
            },
            Step::Face(at) => {
                let d = *at - a.pos;
                done = self.turn(a, yaw_of(d), dt) || a.t > 1.5;
            }
            Step::Sit { at, yaw, h } => {
                // (there is no chair for whoever is three metres tall, or goes on tracks: they stand beside it)
                if (self.free_seat(*at) || a.anchored) && self.has_a_lap(a.id) {
                    self.mount(a, *at, *yaw, *h, Stance::Sit);
                }
                done = true;
            }
            Step::Lie { at, yaw, h } => {
                let st = if a.rng.chance(0.4) { Stance::Side } else { Stance::Lie };
                self.mount(a, *at, *yaw, *h, st);
                done = true;
            }
            Step::Up => {
                self.dismount(a);
                done = true;
            }
            Step::Do { act, secs, at } => {
                a.act = *act;
                a.tgt = *at;
                a.rate = 1.0;
                if a.t >= *secs {
                    a.act = Act::None;
                    a.tgt = None;
                    done = true;
                }
            }
            Step::Hold { right, left } => {
                a.hold = [*left, *right];
                done = true;
            }
            Step::Handle { id, kind, at, yaw } => done = self.handling(a, *id, *kind, *at, *yaw, dt),
            Step::Grab { id, kind, at } => done = self.grab(a, *id, *kind, *at, dt),
            Step::Wait(s) => done = a.t > *s,
            Step::Talk { who, turns } => {
                self.arrive(a);
                let near = self.shade(*who).copied();
                match near {
                    Some(s) if (s.pos - a.pos).length() < 14.0 => {
                        let gap = self.gap(a.id, *who);
                        let d = s.pos - a.pos;
                        let mut close = d.length() <= gap + 0.35 || a.anchored;
                        if !close {
                            match self.go(a, s.pos - d.normalize_or_zero() * gap, 0.4, Pace::Walk, dt) {
                                Reach::Going(v) => want = v,
                                // across a table will do; across a room will not
                                Reach::There => (close, done) = (d.length() < gap + 2.4, d.length() >= gap + 2.4),
                                Reach::Cannot => done = true,
                            }
                        }
                        if close {
                            a.halt();
                            self.turn(a, yaw_of(d), dt);
                            a.chat = Some(Chat { with: *who, lead: true, left: *turns, next: 0.4, mine: true, last: None, secs: 0.0, told: false });
                            self.mail.push((*who, Msg::Chat { from: a.id, turns: *turns }));
                            done = true;
                        }
                        done |= a.t > 20.0;
                    }
                    _ => done = true,
                }
            }
            Step::Order { of, what } => {
                let there = self.get(*of).is_some() && self.shade(*of).is_some_and(|s| (s.pos - a.pos).length() < 4.5);
                if there {
                    let d = self.shade(*of).expect("checked").pos - a.pos;
                    self.turn(a, yaw_of(d), dt);
                    if a.t - dt <= 0.0 {
                        let name = item::def(*what).name;
                        let n = if name.starts_with(['a', 'e', 'i', 'o', 'u']) { format!("an {name}") } else { format!("a {name}") };
                        self.utter(a, *of, &Topic::Order(n));
                        let price = item::def(*what).value * 1.3;
                        self.mail.push((*of, Msg::Say { from: a.id, topic: Topic::Price(name.into(), price), secs: 2.2 }));
                    }
                    a.act = if a.t < 1.8 { Act::Point } else { Act::None };
                    done = a.t > 5.0;
                } else {
                    // (whoever is between the shelves is on their way: there is no hurry, and no use in telling an empty counter)
                    let comes = a.sub < 12.0 && self.get(*of).is_some_and(|k| matches!(k.plan.front(), Some(Step::Stay(Stay::Tend))));
                    (a.t, a.sub) = if comes { (0.0, a.sub + dt) } else { (a.t, a.sub) };
                    done = !comes;
                }
            }
            Step::Lock { cell, shut } => {
                if space::latch(&self.store, cell.0, cell.1, cell.2, *shut) {
                    self.events.push(Event::Sound { name: "click", at: Vec3::new(cell.0 as f32 + 0.5, cell.1 as f32 + 1.0, cell.2 as f32 + 0.5), loud: 0.5 });
                }
                done = true;
            }
            Step::Haggle { lot } => {
                self.arrive(a);
                done = self.haggle(a, *lot, dt);
            }
            Step::Try { piece, load, theirs } => done = self.change_hands(a, *piece, *load, *theirs, dt),
            Step::Goad { id, slot } => (want, done) = self.urge_on(a, *id, *slot, dt),
            Step::Stay(Stay::Field) if self.mind_the_herd(a) => return want,
            Step::Stay(k) => {
                self.arrive(a);
                want = self.stay(a, *k, dt);
            }
            Step::Usher { lot } => {
                let (v, over) = self.usher(a, *lot, dt);
                (want, done) = (v, over);
                if done {
                    a.act = Act::None;
                }
            }
            Step::Lamps { lot, on } => {
                let (v, over) = self.go_round(a, *lot, *on, dt);
                (want, done) = (v, over);
            }
            Step::Sign { lot, open } => {
                if a.t - dt <= 0.0 {
                    let at = self.board_of(*lot).map(|q| Vec3::from(q.pos) + Vec3::Y * 0.2);
                    (a.act, a.tgt) = (if at.is_some() { Act::Open } else { Act::None }, at);
                }
                if let Some(at) = a.tgt {
                    self.turn(a, yaw_of(at - a.pos), dt);
                }
                if a.t > 0.9 {
                    if let Some(at) = self.turn_board(*lot, *open) {
                        self.events.push(Event::Sound { name: "tick", at, loud: 0.4 });
                    }
                    (a.act, a.tgt, done) = (Act::None, None, true);
                }
            }
            Step::Key { lot, shut } => {
                let at = self.front_door(*lot).map(|c| Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 1.0, c.2 as f32 + 0.5));
                if let Some(at) = at {
                    self.turn(a, yaw_of(at - a.pos), dt);
                    (a.act, a.tgt) = (Act::Open, Some(at));
                }
                // (not before it has fallen to behind them)
                let ajar = *shut && a.t < 4.0 && !a.doors.is_empty();
                if a.t > 0.9 && !ajar || at.is_none() {
                    if self.bolt(*lot, *shut) {
                        if let Some(at) = at {
                            self.events.push(Event::Sound { name: "click", at, loud: 0.55 });
                        }
                    }
                    if !*shut {
                        self.soc.ajar.remove(lot);
                        let now = self.soc.clock.t;
                        if let Some(f) = self.soc.lots.get_mut(lot) {
                            f.tended = now;
                        }
                    }
                    (a.act, a.tgt, done) = (Act::None, None, true);
                }
            }
            Step::Rattle { cell, lot } => done = self.try_door(a, *cell, *lot, dt),
            Step::Line { lot } => {
                let (v, over) = self.stand_in_line(a, *lot, dt);
                want = v;
                if a.plan.is_empty() {
                    return want;
                }
                done = over;
                if done {
                    a.act = Act::None;
                }
            }
            Step::Along { who, lot } => {
                let (v, over) = self.bring_home(a, *who, *lot, dt);
                (want, done) = (v, over);
                if done {
                    (a.act, a.tgt) = (Act::None, None);
                }
            }
            Step::Sick => done = self.be_sick(a, dt),
            Step::Dress { garb } => done = self.change_into(a, *garb),
            Step::Borrow { from } => done = self.beg_coat(a, *from, dt),
            Step::Lend { to } => {
                let s = self.shade(*to).copied().filter(|s| (s.pos - a.pos).length() < 3.0);
                if let Some(s) = s {
                    self.turn(a, yaw_of(s.pos - a.pos), dt);
                    if a.t - dt <= 0.0 {
                        self.utter(a, *to, &Topic::TakeMyCoat);
                        (a.act, a.tgt) = (Act::Serve, Some(s.pos + Vec3::Y * 1.2));
                    }
                }
                if a.t > 1.5 || s.is_none() {
                    if s.is_some() && self.lend_coat(a.id, *to) {
                        a.look_key = self.soc.p(a.id).look_key();
                    }
                    (a.act, a.tgt, done) = (Act::None, None, true);
                }
            }
            Step::Lead { who } => done = self.leads(a, *who, dt),
            Step::Cuff { who } => done = self.cuffs(a, *who, dt),
            Step::See => (want, done) = self.one_job(a, dt),
            Step::Tells { who, what } => done = self.tells_it(a, *who, *what, dt),
            Step::Regain { thing } => (want, done) = self.regains(a, *thing, dt),
            Step::Refit { leg } => done = self.puts_on(a, *leg),
            Step::Ask { prop, at, what, of } => done = self.puts_to(a, *prop, *at, what, *of, dt),
            Step::Pay { prop, at, price } => done = self.pays_at(a, *prop, *at, *price, dt),
            Step::Board(id) => done = self.board(a, *id),
            Step::Drive(_) => {
                // (one does that sitting in it)
                self.on_foot(a);
                return Vec3::ZERO;
            }
            Step::Show { act, stance, secs } => {
                (a.act, a.stance, a.rate, a.tgt) = (*act, *stance, 1.0, None);
                if *act == Act::Twirl {
                    a.yaw = wrap(a.yaw + dt * 4.6);
                }
                if a.t >= *secs {
                    a.act = Act::None;
                    a.stance = Stance::Stand;
                    done = true;
                }
            }
            Step::Mingle { turns } => {
                let me = a.pos;
                let v: Vec<Id> = self.near(me, 12.0).filter(|s| s.id != a.id && s.id != PLAYER && s.kind == Being::Person && !s.down && s.vel.length() < 1.2).map(|s| s.id).collect();
                let who = v.into_iter().filter(|i| self.get(*i).is_some_and(|l| l.react.is_none() && l.chat.is_none())).map(|i| (self.soc.p(a.id).tie(i).map_or(0.05, |t| t.like + 0.4 * t.known + t.love), i)).filter(|v| v.0 > -0.1).max_by(|x, y| x.0.total_cmp(&y.0));
                done = true;
                if let Some((_, who)) = who {
                    a.plan.pop_front();
                    a.plan.push_front(Step::Talk { who, turns: *turns });
                    a.t = 0.0;
                    return want;
                }
            }
            Step::Vain { door } => {
                if a.t - dt <= 0.0 {
                    self.arrive(a);
                    (a.act, a.tgt) = (Act::Open, Some(*door + Vec3::Y));
                    self.events.push(Event::Sound { name: "door_rattle", at: *door + Vec3::Y, loud: 0.5 });
                }
                self.turn(a, yaw_of(*door - a.pos), dt);
                if a.t > 1.5 && a.act == Act::Open {
                    // and how they take it is theirs
                    let hot = self.soc.p(a.id).has_tag("hot-tempered") || self.soc.p(a.id).mood.anger + a.heat.anger > 0.5;
                    (a.act, a.tgt) = (if hot { Act::KickDirt } else { *a.rng.pick(&[Act::ScratchHead, Act::Sigh, Act::Shrug]) }, None);
                    a.feel(if hot { "anger" } else { "sadness" }, 0.12);
                    // (one reads the board, if there is one, and is wiser)
                    let l = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot).filter(|l| keeps_hours(self.soc.drawn(*l)));
                    let t = match l.and_then(|l| self.soc.lots.get(&l)) { Some(f) if f.open != (0.0, 24.0) => Topic::TooLate(super::hours::board(f)), _ => Topic::Nobody };
                    if let Some(l) = l {
                        self.soc.read_board(a.id, l);
                    }
                    self.utter_at(a, 0, &t, 0.4);
                }
                if a.t > 3.6 {
                    a.act = Act::None;
                    done = true;
                }
            }
            Step::Arm { thing } => done = self.pick_arm(a, *thing, dt),
            Step::Strip { who } if self.soc.p(*who).made() => done = self.unscrew(a, *who, dt),
            Step::Strip { who } => done = self.strip(a, *who, dt),
            Step::Admire { secs } => done = self.turn_over(a, *secs, dt),
            Step::Fetch { item, at } => {
                let k = self.things.iter().position(|t| t.stack.id == *item && t.stack.lump.is_none() && (t.pos - *at).length() < 2.5);
                if a.t - dt <= 0.0 {
                    a.act = if k.is_some() { Act::PickUp } else { Act::ScratchHead };
                    a.tgt = Some(*at);
                    if k.is_none() {
                        self.utter_at(a, 0, &Topic::Gone, 0.4);
                    }
                }
                if a.t > 1.2 {
                    a.act = Act::None;
                    a.tgt = None;
                    self.soc.p_mut(a.id).unlearn(About::Thing(*item), (*at).into());
                    if let Some(k) = k {
                        let t = self.things.swap_remove(k);
                        self.events.push(Event::Sound { name: "pop", at: t.pos, loud: 0.4 });
                        let (owner, worth) = (t.stack.owner, t.stack.value());
                        self.utter_at(a, 0, &Topic::Found(t.stack.name()), 0.35);
                        if let Some(left) = self.soc.p_mut(a.id).bag.add(t.stack.clone()) {
                            self.things.push(super::hands::Thing { stack: left, age: 0.0, ..t });
                        }
                        a.feel("joy", (0.08 + worth * 0.004).min(0.4));
                        if owner != 0 && owner != a.id {
                            let seen = self.onlookers(&[a.id]);
                            self.soc.wrong(Deed::Stole, a.id, owner, -(0.15 + worth.min(60.0) / 100.0), a.pos.into(), &seen);
                        }
                    }
                    done = true;
                }
            }
            Step::Rescue { who } => {
                let (v, over) = self.rescue(a, *who, dt);
                (want, done) = (v, over);
            }
            Step::Toll => {
                self.arrive(a);
                (a.act, a.tgt) = (Act::Operate, Some(a.pos + dir_of(a.yaw) * 0.5 + Vec3::Y * 1.6));
                if a.t > 1.6 {
                    let town = self.soc.p(a.id).town;
                    self.soc.p_mut(a.id).word = None;
                    self.utter_at(a, 0, &Topic::Bell, 1.0);
                    self.soc.toll(town, a.id);
                    a.act = Act::None;
                    a.tgt = None;
                    done = true;
                }
            }
            Step::Call => {
                a.act = Act::Call;
                if a.t - dt <= 0.0 {
                    if let Some(w) = self.soc.p(a.id).word.clone() {
                        let l = self.soc.report_line(a.id, &w);
                        self.speak(a, 0, l, 0.55);
                    }
                }
                if a.t > 3.6 {
                    a.act = Act::None;
                    done = true;
                    let town = self.soc.p(a.id).town;
                    let word = self.soc.p(a.id).word.clone();
                    match (word, self.soc.who_answers(town).filter(|g| *g != a.id)) {
                        (Some(w), Some(g)) => {
                            // somebody has picked up
                            self.told(g, a.id, &w);
                            a.plan.clear();
                            a.plan.push_back(Step::Hold { right: 0, left: 0 });
                            a.plan.push_back(Step::Do { act: Act::LookAround, secs: 3.0, at: None });
                            a.t = 0.0;
                            self.arrive(a);
                            if let Some(e) = &mut self.soc.errands[a.id as usize] {
                                e.until = now;
                            }
                            return want;
                        }
                        (Some(_), None) => self.utter_at(a, 0, &Topic::NoAnswer, 0.5),
                        _ => {}
                    }
                }
            }
            Step::Tell => {
                let Some(w) = self.soc.p(a.id).word.clone() else {
                    a.plan.pop_front();
                    a.t = 0.0;
                    return want;
                };
                let me = a.pos;
                let small = self.soc.p(a.id).age(&self.soc.clock) < 11.0;
                let fit = |st: &Stage, i: Id| if small { st.soc.p(i).adult(&st.soc.clock) && st.soc.p(a.id).tie(i).is_some_and(|t| t.trust > 0.1 || t.kin == Kin::Parent) } else { st.soc.p(i).role.law() };
                let who = self.near(me, 26.0).filter(|s| s.id != a.id && s.id != PLAYER && s.kind == Being::Person && !s.down).filter(|s| (s.pos - me).length() < 6.0 || a.seen.iter().any(|q| q.id == s.id && q.sure > 0.4)).filter(|s| fit(self, s.id)).min_by(|x, y| (x.pos - me).length().total_cmp(&(y.pos - me).length())).map(|s| (s.id, s.pos));
                match who {
                    Some((g, at)) if (at - me).length() < 2.6 => {
                        a.halt();
                        self.turn(a, yaw_of(at - me), dt);
                        a.act = Act::Explain;
                        if a.say.is_none() && a.sub <= 0.0 {
                            a.sub = 1.0;
                            let l = self.soc.report_line(a.id, &w);
                            self.speak(a, g, l, 0.8);
                            a.t = 0.0;
                        } else if a.sub > 0.0 && a.t > 2.4 {
                            a.act = Act::None;
                            self.arrive(a);
                            if small {
                                self.soc.p_mut(a.id).word = None;
                                let m = Memory { from: a.id, sure: w.m.sure * 0.8, ..w.m.clone() };
                                self.soc.hear(g, &m, a.id);
                                self.soc.take_up(g, &m, w.at, 0);
                                if let Some(l) = self.get_mut(g) {
                                    l.pressed = 0.0;
                                }
                            } else {
                                self.mail.push((g, Msg::Word { from: a.id, word: Box::new(w) }));
                                self.soc.p_mut(a.id).word = None;
                            }
                            done = true;
                        }
                    }
                    Some((_, at)) => match self.go(a, at, 2.0, Pace::Run, dt) { Reach::Going(v) => want = v, Reach::Cannot => done = true, Reach::There => {} },
                    None => {
                        // nobody here. Ask, then: somebody will know
                        a.act = Act::LookAround;
                        if a.sub <= 0.0 {
                            a.sub = 1.0;
                            self.utter_at(a, 0, &Topic::WhereWatch, 0.8);
                            let ask: Vec<Id> = self.near(me, 8.0).filter(|s| s.id != a.id && s.kind == Being::Person && !s.down).map(|s| s.id).collect();
                            let know = ask.into_iter().find_map(|i| self.soc.p(i).haunts.iter().filter(|h| matches!(h.what, About::Soul(g) if self.soc.p(g).role.law()) && now - h.when < 60.0).max_by(|x, y| x.when.total_cmp(&y.when)).copied());
                            if let Some(h) = know {
                                self.soc.p_mut(a.id).impress(h, 0.8);
                                a.plan.push_front(Step::Go { to: h.at.into(), ok: 3.0, pace: Pace::Run });
                                a.t = 0.0;
                                a.sub = 0.0;
                                a.act = Act::None;
                                return want;
                            }
                        }
                        if a.t > 4.0 {
                            a.act = Act::None;
                            self.arrive(a);
                            if let Some(w) = &mut self.soc.p_mut(a.id).word {
                                w.tried += 1;
                                if w.tried > 4 {
                                    self.soc.p_mut(a.id).word = None;
                                }
                            }
                            done = true;
                        }
                    }
                }
            }
        }
        if done {
            a.plan.pop_front();
            a.t = 0.0;
            a.sub = 0.0;
            if matches!(step, Step::Go { .. } | Step::Near { .. }) {
                a.halt();
            }
        }
        want
    }

    /// They have got where they were going: the hours count from now.
    fn arrive(&mut self, a: &mut Live) {
        if a.arrived {
            return;
        }
        a.arrived = true;
        self.found += 1;
        let now = self.soc.clock.t;
        if let Some(e) = &mut self.soc.errands[a.id as usize] {
            let len = e.until - e.arrive;
            if !matches!(e.goal, Goal::Work | Goal::Learn | Goal::Sleep) {
                e.until = now + len.max(5.0);
            }
            e.arrive = now;
            e.until = e.until.max(now + 3.0);
        }
    }

    /// One thing is finished; decide on the next.
    pub fn turn_page(&mut self, a: &mut Live) {
        self.dismount(a);
        a.act = Act::None;
        a.tgt = None;
        a.hold = [0; 2];
        self.soc.p_mut(a.id).at = a.pos.into();
        if !a.arrived {
            // set out but never got there: nothing came of it
            let now = self.soc.clock.t;
            if let Some(e) = &mut self.soc.errands[a.id as usize] {
                e.arrive = now;
                e.until = now;
                e.to = a.pos.into();
            }
        }
        // the last one out locks up
        let was = self.soc.errands[a.id as usize].as_ref().filter(|_| a.arrived).map(|e| (e.goal, e.lot));
        let shop = was.filter(|w| w.0 == Goal::Work).and_then(|w| w.1);
        self.soc.finish_after(a.id, a.lived);
        self.soc.p_mut(a.id).at = a.pos.into();
        if !self.soc.p(a.id).alive() {
            return;
        }
        self.soc.next(a.id);
        a.lived = 0.0;
        a.tend.fed = false;
        // (there may be less of it than there was this morning. Whether it goes about at all is for `stays_there` to say)
        let put = a.put;
        self.as_it_stands(a);
        a.put = put;
        self.script(a, false);
        self.on_their_own_way(a);
        self.change_between(a);
        if self.soc.p(a.id).word.is_none() {
            self.tempted(a);
        }
        if let Some(l) = shop {
            self.close_up(a, l);
        } else if let Some((Goal::Drinkup | Goal::Fun | Goal::Revel, l)) = was {
            self.homeward(a, l);
        }
        self.goes_home_from(a, was);
        self.sees_to_theirs(a);
        a.look_key = self.soc.p(a.id).look_key();
    }

    fn door_near(&self, at: Vec3, r: i32) -> Option<(i32, i32, i32)> {
        let c = at.floor().as_ivec3();
        let mut rd = Reader::new(&self.store);
        let mut best = None;
        for y in c.y - 1..=c.y + 1 {
            for z in c.z - r..=c.z + r {
                for x in c.x - r..=c.x + r {
                    let s = rd.get(x, y, z);
                    if fast()[id(s) as usize].kind == block::Kind::Door && meta(s) & 8 == 0 {
                        let d = (x - c.x).abs() + (z - c.z).abs();
                        if best.is_none_or(|b: (i32, (i32, i32, i32))| d < b.0) {
                            best = Some((d, (x, y, z)));
                        }
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// How close two people stand to talk.
    pub fn gap(&self, a: Id, b: Id) -> f32 {
        let t = self.soc.p(a).tie(b).copied();
        let base = match t {
            Some(t) if t.love > 0.45 => 0.72,
            Some(t) if t.like > 0.35 => 0.98,
            Some(t) if t.like < -0.2 => 1.75,
            Some(_) => 1.2,
            None => 1.55,
        };
        base * match self.soc.p(a).culture { 5 | 4 => 1.15, 7 | 8 => 0.88, _ => 1.0 }
    }

    // ------------------------------------------------------------- walking

    pub fn legs(&self, a: &Live) -> Legs {
        let sound = self.soc.p(a.id).gait() > 0.5 && matches!(a.go, Go::Walk | Go::Trot);
        // (a collar is round the neck: it ties neither hands nor feet)
        let loose = matches!(a.bound, Bound::Free | Bound::Led);
        let q = self.soc.p(a.id);
        // one's own door, one's place of work, and wherever one is expected
        let e = self.soc.errands[a.id as usize].as_ref();
        let guest = e.filter(|e| matches!(e.goal, Goal::Visit | Goal::Court | Goal::Steal | Goal::Work | Goal::Guard | Goal::Sleep | Goal::Heal | Goal::Build)).and_then(|e| e.lot);
        // a bolt keeps people out, not in: whoever is inside can let themselves out
        let inside = self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32);
        // (but whoever has only come into a works to buy something gets out again, and no further)
        let (inside, looks_in) = match inside { Some(l) if self.soc.only_looks_in(a.id, l, a.pos) => (None, Some(l)), l => (l, None) };
        let mut keys = [[0; 4]; 4];
        for (k, l) in keys.iter_mut().zip([q.home.map(|h| (h.town, h.lot)), q.post.map(|h| (h.town, h.lot)), guest, inside]) {
            if let Some(l) = l.and_then(|l| self.soc.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)) {
                let (w, d) = l.stand.span();
                *k = [l.stand.x - 2, l.stand.z - 2, l.stand.x + w + 2, l.stand.z + d + 2];
            }
        }
        if let Some(l) = looks_in { keys[3] = self.soc.way_out(l); }
        let climbs = q.droid.as_ref().map_or_else(|| q.body.arms().iter().any(|a| *a > 0.45), |d| d.able().ladders);
        let v = Legs { tall: a.tall, swim: true, crawl: sound, jump: sound && loose, arms: loose && climbs, drop: 3.3 + a.dare, key: q.role.law(), keys, haul: a.haul, stairs: true, rungs: true, squeeze: false, scout: false };
        let Some(d) = &q.droid else { return v };
        let able = d.able();
        // (what floats, swims; plate knows better than to try, until it is in there)
        let v = Legs { stairs: able.stairs, rungs: able.ladders, swim: d.class() != crate::droid::Class::Labor || a.touch.water > 0.3, ..v };
        match a.go {
            // on its belly: under a good deal, over a kerb, and down no further than it can reach
            Go::Drag => Legs { tall: a.tall.min(0.86), haul: a.haul.min(1.15), drop: 1.3, ..v },
            // whatever goes on wheels takes a kerb, and that is all it takes
            Go::Roll => Legs { swim: false, haul: 0.62, drop: 0.62, ..v },
            _ => v,
        }
    }

    /// The floor under a spot. Jars stand on shelves and voices come from head height, but what
    /// one walks to is where the feet go.
    fn foot(&mut self, at: Vec3) -> Vec3 {
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let Some(s) = self.space.spans(&self.store, x >> 5, z >> 5) else { return at };
        let floors = s.at(x, z).iter().map(|s| s.height());
        if floors.clone().any(|h| (h - at.y).abs() < 0.7) {
            return at;
        }
        floors.filter(|h| (at.y - 2.4..at.y).contains(h)).max_by(f32::total_cmp).map_or(at, |h| Vec3::new(at.x, h, at.z))
    }

    /// Make for a place. Long ways follow the streets.
    pub fn go(&mut self, a: &mut Live, to: Vec3, ok: f32, pace: Pace, dt: f32) -> Reach {
        if a.anchored {
            self.dismount(a);
        }
        let to = self.foot(to);
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        if flat(to - a.pos).length() <= ok && (to.y - a.pos.y).abs() < 1.4 {
            return Reach::There;
        }
        if a.goal.is_none_or(|g| (g - to).length() > 0.6) {
            a.halt();
            a.queue = 0.0;
            a.goal = Some(to);
        }
        if a.wi >= a.way.len() {
            // asked a moment ago, from this very spot: the answer has not changed
            if a.vain.is_some_and(|(p, q, t)| self.time < t && (p - a.pos).length_squared() < 0.02 && (q - to).length_squared() < 0.1) {
                return if flat(to - a.pos).length() < ok + 1.8 && (to.y - a.pos.y).abs() < 1.6 { Reach::There } else { Reach::Going(Vec3::ZERO) };
            }
            if self.paths <= 0 {
                return Reach::Going(Vec3::ZERO);
            }
            self.paths -= 1;
            if a.far.is_empty() && matches!(a.tries, 0 | 3) {
                // (down into a works, and up out of it, from landing to landing)
                let mut stairs = self.soc.by_the_stairs(a.pos, to);
                // (and in any other house that is as large as a street: out of the one, and up in the other)
                let mut out = vec![];
                if stairs.is_empty() { (out, stairs) = self.soc.land.indoors(a.pos, to); }
                let here = out.last().copied().unwrap_or(a.pos);
                let first = stairs.first().copied().unwrap_or(to);
                // (in a great works it is as far as that from one end to the other, and nobody goes round by the street for it)
                let own = |p: Vec3| self.soc.land.lot_at(p.x.floor() as i32, p.z.floor() as i32);
                a.far.extend(out);
                if flat(first - here).length() > 40.0 && own(first).is_none_or(|l| own(a.pos) != Some(l)) { a.far.extend(self.streets(here, first)); }
                a.far.extend(stairs);
            }
            // the next bend in the street, or the next landing, or the thing itself
            let landing = |f: &Vec3| self.soc.on_a_landing(*f) || self.soc.land.in_a_vast_house(*f);
            while a.far.front().is_some_and(|f| { let d = flat(*f - a.pos).length(); if landing(f) { d < 1.3 && (f.y - a.pos.y).abs() < 1.3 } else { d < 5.0 } }) {
                a.far.pop_front();
            }
            let (at, near) = match a.far.front() { Some(f) => (*f, if landing(f) { 0.9 } else { 3.0 }), None => (to, ok) };
            let legs = self.legs(a);
            let last = a.far.is_empty();
            let most = match (last, a.tries) { (true, 0..=3) => 9000, (true, _) => 20_000, _ => 4500 };
            let (mut way, mut good) = self.space.path(&self.store, a.pos, at, near, &legs, most);
            if way.is_empty() && !good {
                // hemmed in by tables: over the top, then
                (way, good) = self.space.path(&self.store, a.pos, at, near, &Legs { squeeze: true, ..legs }, most);
                a.over = self.time + 4.0;
            }
            a.way = way;
            a.wi = 0;
            a.vain = a.way.is_empty().then_some((a.pos, to, self.time + 0.5));
            if !good {
                if !last {
                    // a dead end: try the bend after it
                    a.far.pop_front();
                }
                // (there are those who go on asking for as long as somebody stands behind that wall)
                a.tries = a.tries.saturating_add(1);
                // as near as the furniture allows is near enough
                if last && a.way.is_empty() && flat(to - a.pos).length() < ok + 1.8 && (to.y - a.pos.y).abs() < 1.6 {
                    return Reach::There;
                }
                if a.way.is_empty() || a.tries > 5 {
                    // in a ditch, or a yard with no gate: up and over the side
                    if a.haul < 4.0 {
                        a.haul += 1.3;
                        a.tries = 4;
                        return Reach::Going(Vec3::ZERO);
                    }
                    // boxed in. How badly do they want to be elsewhere?
                    if a.dare < 7.0 && self.nerve(a) > 0.0 {
                        a.dare += 2.0;
                        a.tries = 2;
                        return Reach::Going(Vec3::ZERO);
                    }
                    return Reach::Cannot;
                }
            }
            if a.way.is_empty() {
                return if flat(to - a.pos).length() < ok + 1.2 { Reach::There } else { Reach::Going(Vec3::ZERO) };
            }
        }
        // ---- follow it
        let w = a.way[a.wi];
        let d = flat(w.at - a.pos);
        let dist = d.length();
        let level = (w.at.y - a.pos.y).abs();
        let last = a.wi + 1 >= a.way.len();
        if dist < if last { 0.14 } else { 0.3 } && (level < 0.75 || w.gait == Gait::Climb && level < 0.35) {
            a.wi += 1;
            a.stuck = 0.0;
            if a.wi >= a.way.len() {
                return if a.far.is_empty() && flat(to - a.pos).length() <= ok + 0.6 { Reach::There } else { Reach::Going(a.vel * 0.8) };
            }
        }
        let body = self.soc.p(a.id).gait();
        let mut v = pace.speed() * (0.9 + 0.2 * (hash(a.id as u64, &[5]) % 100) as f32 / 100.0) * (0.75 + 0.25 * a.tall / 1.65) * body;
        // somebody dragging a leg is not to be hurried
        let hurry = (v / 1.2).clamp(0.1, 1.0);
        // over the sill of a hole that is lower than they are: up as far as their head goes under the top of it, then bent double with their hands on the sill until their chest is level with it, and in
        // on all fours, head first
        let room = if w.gait == Gait::Climb { self.space.room(&self.store, w.at, 0.0) } else { 9.0 };
        let sill = room < a.tall - 0.02;
        let bends = sill && dist < 1.4 && a.pos.y + a.tall > w.at.y + room - 0.06;
        let over = sill && (a.pos.y > w.at.y - 0.02 || dist < 0.6 && a.pos.y > w.at.y - 0.2);
        let leans = sill && a.pos.y > w.at.y - 0.32;
        // (down before a hole, and not in it: on the way down a head goes a good way forward)
        let soon = a.way.get(a.wi + 1).filter(|n| matches!(w.gait, Gait::Walk | Gait::Crouch) && flat(n.at - a.pos).length() < 1.7).map(|n| n.gait);
        let gait = match (w.gait, soon) { (_, Some(Gait::Crawl)) => Gait::Crawl, (Gait::Walk, Some(Gait::Crouch)) => Gait::Crouch, (g, _) => g };
        a.stance = match gait {
            Gait::Crouch => Stance::Crouch,
            Gait::Crawl => Stance::Crawl,
            Gait::Climb if over || leans => Stance::Crawl,
            Gait::Climb if bends => Stance::Crouch,
            Gait::Climb => Stance::Climb,
            Gait::Swim => Stance::Swim,
            _ if a.go == Go::Drag => Stance::Crawl,
            _ => if pace == Pace::Sneak { Stance::Crouch } else { Stance::Stand },
        };
        v *= match gait { Gait::Crouch => 0.6, Gait::Crawl => 0.42, Gait::Swim => 0.6, _ => 1.0 };
        // open what is in the way, or what one is standing in
        let own = Way { at: a.pos, gait: Gait::Walk, door: true, over: false };
        for q in [Some(own), Some(w), a.way.get(a.wi + 1).copied()].into_iter().flatten().filter(|q| q.door) {
            let c = (q.at.x.floor() as i32, (q.at.y + 0.1).floor() as i32, q.at.z.floor() as i32);
            let near = flat(q.at - a.pos).length();
            if near < 1.25 {
                if let Some(s) = self.store.get(c.0, c.1, c.2) {
                    if meta(s) & 4 == 0 && fast()[id(s) as usize].kind == block::Kind::Door {
                        a.act = Act::Open;
                        a.tgt = Some(q.at + Vec3::Y * 1.0);
                        self.swing(c, true);
                        a.doors.push((c, 1.0));
                        v = 0.0;
                    }
                }
            } else if near > 1.6 && a.act == Act::Open {
                a.act = Act::None;
                a.tgt = None;
            }
        }
        if a.act == Act::Open && !a.way[a.wi..].iter().take(2).any(|q| q.door) {
            a.act = Act::None;
            a.tgt = None;
        }
        if w.gait == Gait::Drop && w.at.y > a.pos.y - 3.4 {
            // hanging from the edge by the hands first takes the worst off a fall
            a.vel.y = a.vel.y.max(-8.0);
        }
        // over a fence: a leg at a time
        if w.over || a.way.get(a.wi + 1).is_some_and(|n| n.over) {
            a.over = a.over.max(self.time + 1.6);
        }
        if w.gait == Gait::Jump && a.touch.ground && w.at.y > a.pos.y + 1.4 {
            // they have come down somewhere else than they meant to: from here it is another way
            a.halt();
            return Reach::Going(Vec3::ZERO);
        }
        if w.gait == Gait::Jump && (a.touch.ground || a.touch.water > 0.15) && dist < 1.25 && w.at.y > a.pos.y + 0.5 {
            let up = (2.0 * 22.0 * (w.at.y - a.pos.y + 0.18)).sqrt();
            a.vel.y = up;
            // and as far as it takes to come down on top of it, however slowly they came
            let air = up / 22.0 + (2.0 * 0.18 / 22.0f32).sqrt();
            let along = ((dist - 0.22).max(0.0) / air).max(a.vel.dot(d) / dist.max(0.01)).min(3.4);
            a.vel = d / dist.max(0.01) * along + Vec3::Y * up;
        }
        let rung = a.touch.ladder && (w.at.y > a.pos.y + 0.6 || !a.touch.ground && w.at.y < a.pos.y - 0.3);
        if w.gait == Gait::Climb && dist < 1.7 || rung {
            a.clung = self.time;
            // a little higher than the lip, or the toes catch on it
            a.vel.y = (w.at.y + if w.at.y > a.pos.y { 0.14 } else { 0.0 } - a.pos.y).clamp(-1.0, 1.0) * 2.2 * (0.45 + 0.55 * body);
            v = v.min(0.9);
            if sill { a.tucked = self.time; }
            if over && !a.touch.ground {
                // the arms carry them in: nobody drops from there for as long as that takes
                let to = d / dist.max(0.01) * 1.2;
                a.vel = Vec3::new(to.x, 22.0 * dt + ((w.at.y + 0.03 - a.pos.y) * 5.0).max(0.0), to.z);
            } else if a.stance != Stance::Climb {
                a.vel.y += 22.0 * dt;
            }
        }
        let mut dir = d / dist.max(0.01);
        // look a little past the corner so that turns are rounded
        if let Some(n) = a.way.get(a.wi + 1).filter(|n| !n.door && !w.door && dist < 0.8) {
            let e = flat(n.at - a.pos).normalize_or_zero();
            dir = (dir + e * (0.8 - dist) * 0.7).normalize_or(dir);
        }
        // whoever we are after is not in our way
        let after = match a.react { React::Fight { foe, .. } => foe, React::Arrest { who, .. } | React::Help { who, .. } | React::Follow { who } | React::Shield { who, .. } => who, _ => self.soc.works.mills.ear.loose.iter().find(|x| x.after == a.id || x.held == a.id).map_or(0, |x| x.who) };
        // somebody is standing just where we are bound: wait our turn
        let me = a.pos;
        if last && after == 0 && a.far.is_empty() && dist < 2.2 && a.queue < 24.0 {
            let there = flat(to);
            if self.near(to, 1.1).any(|s| s.id != a.id && s.kind == Being::Person && !s.head && flat(s.pos - to).length() < 0.62 && s.vel.length() < 0.25 && (s.pos.y - to.y).abs() < 1.2) {
                a.queue += dt;
                a.stuck = 0.0;
                self.turn(a, yaw_of(there - flat(me)), dt);
                return Reach::Going(Vec3::ZERO);
            }
        }
        // nobody steps out in front of a coach who has seen it
        if !matches!(a.react, React::Flee { .. } | React::Fight { .. }) && self.passing(me, dir) {
            a.stuck = 0.0;
            return Reach::Going(Vec3::ZERO);
        }
        // step round people, or when it is too tight for that, edge past them
        let ease = (1.15 - a.stuck * 1.3).clamp(0.10, 1.0);
        let mut push = Vec3::ZERO;
        for s in self.near(me, 1.7).filter(|s| s.id != a.id && !s.kept && !matches!(s.stance, Stance::Sit | Stance::Lie | Stance::Side) && (s.pos.y - me.y).abs() < 1.2) {
            let r = flat(me - s.pos);
            let q = r.length().max(0.05);
            let ahead = -r.dot(dir) / q;
            if q < 0.62 {
                push += r / q * (0.62 - q) * 2.6 * ease;
            } else if ahead > 0.6 && s.id != after {
                // keep to the right
                let right = Vec3::new(-dir.z, 0.0, dir.x);
                push += right * (1.7 - q) * 0.45 * ease;
                if q < 0.95 && s.vel.dot(dir) < 0.3 {
                    v *= 1.0 - 0.3 * ease;
                }
            }
        }
        if a.eyes.shun.is_some() {
            // (and round one of those who were made, by whoever it makes uneasy, a good deal further off: `beheld`)
            push += self.gives_a_berth(a, dir, after) * ease;
        }
        // not getting anywhere
        a.stuck += dt * hurry;
        if (a.pos - a.was).length() > 0.35 {
            a.was = a.pos;
            a.stuck = 0.0;
        }
        if a.stuck > 1.6 {
            a.stuck = 0.0;
            a.tries = a.tries.saturating_add(1);
            a.way.clear();
            a.wi = 0;
            if a.tries > 6 {
                return Reach::Cannot;
            }
            if a.tries > 2 {
                // caught on the corner of something: step over it
                a.over = self.time + 2.5;
            }
            push += Vec3::new(a.rng.range(-1.0, 1.0), 0.0, a.rng.range(-1.0, 1.0));
        }
        Reach::Going((dir * v + push).clamp_length_max(v.max(0.8)))
    }

    /// Need and boredom against fear of the fall.
    fn nerve(&self, a: &Live) -> f32 {
        let q = self.soc.p(a.id);
        let l = q.need.list();
        let need = 1.0 - l.iter().copied().fold(1.0, f32::min);
        let t = q.pheno.as_ref().map_or((0.0, 0.0), |p| (p.temper.neuro, p.temper.novelty));
        need * 1.3 + q.mood.boredom * 0.4 + a.heat.fear * 0.8 + 0.15 * t.1 - 0.25 * t.0 - 0.45 - a.dare * 0.11
    }

    /// Where a journey breaks down, hop by hop: for whoever is mending the streets.
    pub fn explain(&mut self, from: Vec3, to: Vec3, ok: f32) -> String {
        let v = self.streets(from, to);
        let legs = Legs { key: true, ..Default::default() };
        let mut at = from;
        let mut out = format!("{} bends", v.len());
        for (k, (p, near, most)) in v.iter().map(|p| (*p, 3.0, 4500)).chain([(to, ok, 9000)]).enumerate() {
            let (w, good) = self.space.path(&self.store, at, p, near, &legs, most);
            let end = w.last().map_or(at, |w| w.at);
            if !good {
                let more = self.space.path(&self.store, at, p, near, &legs, 60000);
                out += &format!("; hop {k} {at:.0}->{p:.0} fails at {end:.0} ({:.0} m short), with patience {} in {} legs", (end - p).length(), more.1, more.0.len());
            }
            at = end;
        }
        out
    }

    /// The way through town by street, as a handful of bends.
    fn streets(&mut self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        use std::cmp::Reverse;
        let Some(t) = self.soc.land.town_at(from.x as i32, from.z as i32).or_else(|| self.soc.land.town_at(to.x as i32, to.z as i32)).cloned() else {
            // open country: straight on, a field at a time
            let d = to - from;
            let n = (Vec3::new(d.x, 0.0, d.z).length() / 24.0).ceil().max(1.0) as i32;
            return (1..n).map(|i| from + d * (i as f32 / n as f32)).map(|p| { let y = self.ground(p.x, p.z, p.y); Vec3::new(p.x, y, p.z) }).collect();
        };
        const S: i32 = 3;
        let n = t.n / S;
        let cell = |v: Vec3| (((v.x as i32 - t.x0) / S).clamp(0, n - 1), ((v.z as i32 - t.z0) / S).clamp(0, n - 1));
        let (a, b) = (cell(from), cell(to));
        let ix = |c: (i32, i32)| (c.1 * n + c.0) as usize;
        // (a city has a quarter of a million of these places, and whoever goes to the baker's comes by a hundred: the slate is kept, and not wiped)
        let mut slate = std::mem::take(&mut self.slate);
        let Slate { cost, back, stamp, now } = &mut slate;
        if stamp.len() < (n * n) as usize {
            *stamp = vec![0; (n * n) as usize];
            *cost = vec![0; (n * n) as usize];
            *back = vec![0; (n * n) as usize];
            *now = 0;
        }
        *now += 1;
        let now = *now;
        let mut open = std::collections::BinaryHeap::new();
        // (a little too sure of the way: it may be a few steps longer, and is found in a tenth of the time)
        let h = |c: (i32, i32)| ((c.0 - b.0).abs().max((c.1 - b.1).abs()) * 12) as u32;
        cost[ix(a)] = 0;
        back[ix(a)] = u32::MAX;
        stamp[ix(a)] = now;
        open.push(Reverse((h(a), a)));
        let walk = |c: (i32, i32)| -> u32 {
            use crate::civ::town::*;
            let i = ((c.1 * S + 1) * t.n + c.0 * S + 1) as usize;
            let tile = t.tile.at(i);
            if t.wet.at(i) {
                // over it there may be a bridge
                return if matches!(tile, ROAD | WALK | PATH_T) { 11 } else { 90 };
            }
            // one's own doorstep is no obstacle
            if (c.0 - a.0).abs().max((c.1 - a.1).abs()) < 5 || (c.0 - b.0).abs().max((c.1 - b.1).abs()) < 5 {
                return 12;
            }
            match tile { LOT => 70, WALL_T | TOWER_T => 200, ROAD => 11, WILD => 20, GREEN | LAWN | YARD => 15, GROVE | RAIL_T | CROP | GRAVE_T => 20, BED => 30, HEDGE_T => 60, _ => 10 }
        };
        let mut looked = 0;
        while let Some(Reverse((_, c))) = open.pop() {
            looked += 1;
            if c == b || looked > 400_000 {
                break;
            }
            let g = cost[ix(c)];
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let q = (c.0 + dx, c.1 + dz);
                if q.0 < 0 || q.1 < 0 || q.0 >= n || q.1 >= n {
                    continue;
                }
                let k = g + walk(q) * if dx != 0 && dz != 0 { 14 } else { 10 } / 10;
                let i = ix(q);
                if stamp[i] != now || k < cost[i] {
                    stamp[i] = now;
                    cost[i] = k;
                    back[i] = ix(c) as u32;
                    open.push(Reverse((k + h(q), q)));
                }
            }
        }
        if stamp[ix(b)] != now { back[ix(b)] = u32::MAX; }
        let mut v = vec![];
        let mut i = ix(b) as u32;
        while i != u32::MAX && i as usize != ix(a) {
            v.push(((i as i32 % n) * S + t.x0 + 1, (i as i32 / n) * S + t.z0 + 1));
            i = back[i as usize];
        }
        self.slate = slate;
        v.reverse();
        // a waypoint every eighteen metres or at each turn
        let mut out = vec![];
        let mut last = (from.x as i32, from.z as i32);
        for k in 1..v.len().saturating_sub(1) {
            let turn = (v[k].0 - v[k - 1].0, v[k].1 - v[k - 1].1) != (v[k + 1].0 - v[k].0, v[k + 1].1 - v[k].1);
            let far = (v[k].0 - last.0).abs().max((v[k].1 - last.1).abs());
            if far > 18 || (turn && far > 9) {
                last = v[k];
                let y = t.ix(v[k].0, v[k].1).map_or(from.y, |i| t.h2.at(i) as f32 * 0.5 + 1.0);
                let y = self.ground(v[k].0 as f32 + 0.5, v[k].1 as f32 + 0.5, y);
                out.push(Vec3::new(v[k].0 as f32 + 0.5, y, v[k].1 as f32 + 0.5));
            }
        }
        out
    }

    /// Turn toward a heading. True when there.
    pub fn turn(&mut self, a: &mut Live, yaw: f32, dt: f32) -> bool {
        let d = wrap(yaw - a.yaw);
        let k = (dt * 7.0).min(1.0);
        a.yaw = wrap(a.yaw + d * k);
        d.abs() < 0.12
    }

    /// The same for whoever it is and however they are: on a chair one swivels only so far.
    pub fn face(&mut self, a: &mut Live, yaw: f32, dt: f32) {
        if !a.anchored {
            self.turn(a, yaw, dt);
        } else if a.stance == Stance::Sit {
            let to = a.bearing + wrap(yaw - a.bearing).clamp(-SWIVEL, SWIVEL);
            self.turn(a, to, dt * 0.6);
        }
    }

    /// Bodies obey the world: walls, gravity, water and each other.
    pub(super) fn drift(&mut self, a: &mut Live, want: Vec3, dt: f32) {
        if a.anchored {
            a.vel = Vec3::ZERO;
            return;
        }
        let grip = if a.touch.ground { 11.0 } else { 2.5 };
        let k = 1.0 - (-dt * grip).exp();
        a.vel.x += (want.x - a.vel.x) * k;
        a.vel.z += (want.z - a.vel.z) * k;
        let wet = a.touch.water > 0.45;
        // climbing is work: whoever leaves off to wave to a friend hangs there by the hands, and
        // before long lets go
        if a.stance == Stance::Climb && self.time > a.clung + 0.01 {
            a.vel = Vec3::ZERO;
            if self.time > a.clung + 2.0 && !a.touch.ladder {
                a.halt();
            }
        }
        // nobody hangs on a wall they are no longer climbing
        if a.stance == Stance::Climb && !a.touch.ladder && a.way.get(a.wi).is_none_or(|w| w.gait != Gait::Climb) {
            a.stance = Stance::Stand;
        }
        if a.stance == Stance::Climb || a.touch.ladder && a.vel.y.abs() < 2.5 && !a.touch.ground {
            if a.stance != Stance::Climb {
                a.vel.y = a.vel.y.max(-1.5);
            }
        } else if wet {
            // float with the head out
            a.vel.y += ((a.touch.water - 0.72) * 14.0 - a.vel.y * 2.5) * dt;
        } else {
            a.vel.y -= 22.0 * dt;
        }
        let speed = Vec3::new(a.vel.x, 0.0, a.vel.z).length();
        if speed > 0.25 && want.length_squared() > 0.04 {
            let v = a.vel;
            self.turn(a, yaw_of(v), dt);
        }
        self.keeps_down(a);
        a.bulk = Bulk { r: 0.20, h: match a.stance { Stance::Crouch => space::stoop(a.tall), Stance::Crawl | Stance::Down => 0.8, Stance::Swim => 0.9, Stance::Climb if self.time < a.tucked + 0.12 => 0.95, _ => a.tall } };
        // still, and standing on something: nothing to work out. (Whoever has a foot on each of two steps is asked every time whether that is still so)
        let rest = speed < 0.02 && a.touch.ground && a.sunk == 0.0 && !wet && want == Vec3::ZERO && a.vel.y > -2.0 && (self.time * 20.0) as u32 % 16 != a.id % 16;
        if rest {
            a.vel = Vec3::ZERO;
            return;
        }
        // a floor has been laid where they were standing: they stand on it
        let c = (a.pos + Vec3::Y * 0.02).floor().as_ivec3();
        if self.store.get(c.x, c.y, c.z).is_some_and(full_opaque) && [1, 2].iter().all(|y| self.store.get(c.x, c.y + y, c.z).is_some_and(passable)) {
            a.pos.y = c.y as f32 + 1.0;
            a.vel.y = 0.0;
        }
        let reach = Vec3::new(0.7 + speed * dt, 0.0, 0.7 + speed * dt);
        let (lo, hi) = (a.pos - reach - Vec3::Y * (0.7 + a.vel.y.abs() * dt), a.pos + reach + Vec3::Y * (a.bulk.h + 0.7));
        let spans = self.space.spans(&self.store, (a.pos.x.floor() as i32) >> 5, (a.pos.z.floor() as i32) >> 5);
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        self.sol.over = a.over >= self.time;
        self.sol.gather(&mut r, spans.as_ref().filter(|_| a.over < self.time), lo, hi);
        // (and whoever has been pressed lies there as hard as a crate: `droid::pressed`)
        let hard = self.blocks(a.pos, 0.9, None);
        self.sol.b.extend(hard);
        // a swimmer finds the shallows with their knees
        let step = if wet { 0.8 } else if a.touch.ground || a.stance == Stance::Climb { 0.62 } else { 0.35 };
        let mut t = Touch::default();
        // small steps so that nobody is ever inside a wall
        let n = ((a.vel.length() * dt) / 0.35).ceil().clamp(1.0, 8.0) as i32;
        let stood = a.pos.y;
        for _ in 0..n {
            t = space::slide(&mut self.sol, &mut r, &mut a.pos, &mut a.vel, a.bulk, dt / n as f32, step);
        }
        if t.fell > 9.0 {
            self.landed(a, t.fell);
        }
        if t.ground && a.stance == Stance::Fall {
            a.stance = Stance::Stand;
        }
        a.air_t = if t.ground || t.ladder || t.water > 0.3 { 0.0 } else { a.air_t + dt };
        if a.air_t > 0.45 && a.vel.y < -4.0 && a.react == React::None {
            a.stance = Stance::Fall;
        }
        if t.water > 0.5 && a.stance != Stance::Climb {
            a.stance = Stance::Swim;
        } else if a.stance == Stance::Swim && t.water < 0.3 {
            a.stance = Stance::Stand;
        }
        a.touch = t;
        // (somebody is let down from a step before they have noticed. Whoever has been in the air for longer than that is falling)
        let to = if (t.ground || a.air_t < 0.22 && a.vel.y <= 0.0) && !self.soc.p(a.id).made() { sunk(&mut r, a.pos, a.yaw, a.tall * a.level.apart, a.vel) } else { 0.0 };
        // (and whoever has just been put up on one has their feet where they were)
        let was = (a.sunk - (a.pos.y - stood)).clamp(-crate::anim::BRINK, 0.0);
        a.sunk = if t.ground && speed > 0.1 { was + (to - was) * 0.6 } else { to };
        if self.time as i32 % 2 == a.id as i32 % 2 {
            let l = r.light(a.pos.x.floor() as i32, a.pos.y as i32 + 1, a.pos.z.floor() as i32);
            let sun = self.soc.clock.sun_height().clamp(0.03, 1.0);
            let lamp = ((l >> 8 & 15).max(l >> 4 & 15).max(l & 15)) as f32 / 15.0;
            a.lit = ((l >> 12) as f32 / 15.0 * sun).max(lamp);
        }
    }

    /// Whoever is under something that is lower than they are stays down for as long as they are under it, whatever has just come into their head: a friend to wave to, somebody at the other
    /// end of the hole, the wish to be somewhere else.
    fn keeps_down(&mut self, a: &mut Live) {
        // (and how far ahead of them their face can be)
        a.fore = if matches!(a.stance, Stance::Crouch | Stance::Crawl) {
            let store = self.store.clone();
            let (mut r, d, h) = (Reader::new(&store), dir_of(a.yaw), if a.stance == Stance::Crawl { 0.45 } else { 0.8 });
            [0.30, 0.42, 0.54].into_iter().take_while(|q| { let p = a.pos + d * (*q + 0.06) + Vec3::Y * h; passable(r.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)) }).last().unwrap_or(0.19)
        } else {
            0.19
        };
        if !matches!(a.stance, Stance::Stand | Stance::Crouch) || a.touch.ladder || a.touch.water > 0.3 { return; }
        // (nobody stands on one leg, and nobody runs on one: on their hands and knees if they have to be somewhere else, and otherwise they sit there)
        let q = self.soc.p(a.id);
        if !q.made() && q.body.one_legged() {
            a.stance = if a.vel.x.hypot(a.vel.z) > 0.08 { Stance::Crawl } else { Stance::Floor };
            return;
        }
        let room = self.space.room(&self.store, a.pos, 0.17);
        if room < space::stoop(a.tall) {
            a.stance = Stance::Crawl;
        } else if room < a.tall {
            a.stance = Stance::Crouch;
        }
    }

    /// Hitting the ground too hard is its own punishment.
    fn landed(&mut self, a: &mut Live, v: f32) {
        let force = (v - 9.0) * 4.2;
        let part = if a.rng.chance(0.5) { Part::ShinL } else { Part::ShinR };
        self.soc.p_mut(a.id).hurt(part, How::Blunt, force, 0.0, &mut a.rng);
        self.events.push(Event::Sound { name: "thud", at: a.pos, loud: 0.8 });
        a.feel("pain", force / 60.0);
        a.dare = 0.0;
    }

    /// Doors close behind people brought up properly.
    fn shut_doors(&mut self, a: &mut Live, dt: f32) {
        let mut shut = vec![];
        a.doors.retain_mut(|(c, t)| {
            let at = Vec3::new(c.0 as f32 + 0.5, a.pos.y, c.2 as f32 + 0.5);
            if (at - a.pos).length() > 1.35 {
                *t -= dt * 2.5;
                if *t <= 0.0 {
                    shut.push(*c);
                    return false;
                }
            }
            true
        });
        for c in shut {
            let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32, c.2 as f32 + 0.5);
            if self.near(at, 1.1).any(|s| s.id != a.id && !s.kept) {
                a.doors.push((c, 1.0));
            } else {
                self.swing(c, false);
            }
        }
    }
}

pub enum Reach { Going(Vec3), There, Cannot }

#[cfg(test)]
mod tests {
    use super::*;

    /// A canal with walls two blocks above the water. Nobody wades into it on the way to
    /// somewhere else, and whoever falls in can get out.
    #[test]
    fn out_of_the_canal() {
        use super::super::ropes::tests::floor;
        use super::super::society::tests::world;
        let store = floor();
        // the ground stands at 66; a channel five wide runs across it, water to 64
        for x in -60..60 {
            for z in -20..30 {
                let canal = (8..13).contains(&z);
                for y in 63..66 {
                    space::put(&store, x, y, z, if canal { if y < 65 { WATER } else { AIR } } else { STONE });
                }
                space::put(&store, x, 62, z, STONE);
            }
        }
        let mut st = Stage::new(world(5), store);
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).body.gait() > 0.9).expect("somebody");
        let from = Vec3::new(4.5, 66.0, 2.5);
        // the far bank cannot be reached without a swim; a cage beyond it cannot be reached at all
        for (x, z) in (19..24).flat_map(|z| [(2, z), (7, z)]).chain((2..8).flat_map(|x| [(x, 19), (x, 23)])) {
            for y in 66..70 {
                space::put(&st.store, x, y, z, STONE);
            }
        }
        let legs = Legs { tall: 1.6, ..Default::default() };
        let store = st.store.clone();
        let (w, good) = st.space.path(&store, from, Vec3::new(4.5, 66.0, 21.5), 0.6, &legs, 20_000);
        assert!(!good && w.last().is_none_or(|w| w.at.y > 65.5), "half a way into the water: {:?}", w.last());
        let (w, good) = st.space.path(&store, from, Vec3::new(4.5, 66.0, 16.5), 0.6, &legs, 20_000);
        assert!(good && w.iter().any(|w| w.gait == Gait::Climb), "across and out: {w:?}");
        // and in the flesh
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(4.5, 64.2, 10.5), 0.0, 1.6, 3))));
        st.at.insert(id, 0);
        let mut a = st.live[0].take().expect("just put there");
        let to = Vec3::new(4.5, 66.0, 16.5);
        for _ in 0..1200 {
            st.time += 0.05;
            st.paths = 5;
            let v = match st.go(&mut a, to, 0.6, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => break, Reach::Cannot => Vec3::ZERO };
            st.drift(&mut a, v, 0.05);
        }
        assert!((a.pos - to).length() < 1.5, "still at {} in {:?}, water {}", a.pos, a.stance, a.touch.water);
    }

    /// Somebody has the bed from under a sleeper. From then on there is the floor to lie on, and not the air where the bed was.
    #[test]
    fn who_has_no_bed_has_the_floor() {
        use super::super::hands::Aim;
        use super::super::hours::tests::lay;
        use super::super::mind::Errand;
        use super::super::society::tests::world;
        let mut st = Stage::new(world(5), Default::default());
        let clock = st.soc.clock;
        let (who, l, spot) = st.soc.people.iter().skip(2).filter(|p| p.alive() && p.adult(&clock) && p.role != Role::Stock).find_map(|p| p.home.filter(|h| st.soc.spot((h.town, h.lot), h.spot).is_some_and(|s| matches!(s.what, SpotKind::Bed(1)))).map(|h| (p.id, (h.town, h.lot), h.spot))).expect("somebody with a bed to themselves");
        let at = Vec3::from(st.soc.spot(l, spot).expect("just seen").at);
        lay(&st, at.into(), 1);
        let bed = st.find_prop(at, 0.8, |q| matches!(q.def().what, Use::Sleep(_))).expect("the bed");
        st.soc.drop_errand(who);
        st.soc.set(who, Errand { goal: Goal::Sleep, lot: Some(l), spot, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 400.0, from: at.into(), to: at.into(), why: "it is late".into(), task: 0, haste: false });
        let mut a = Live::new(who, at, 0.0, 1.7, 3);
        st.script(&mut a, true);
        assert!(a.anchored && matches!(a.stance, Stance::Lie | Stance::Side), "{:?}", a.stance);
        st.soc.live.insert(who);
        st.live.push(Some(Box::new(a)));
        st.at.insert(who, 0);
        assert!(st.undo(&Aim::Prop { at: bed.pos.into(), prop: Box::new(bed), dist: 1.0 }));
        let mut a = st.live[0].take().expect("still there");
        assert!(!a.anchored, "they go on lying in it");
        st.script(&mut a, true);
        let over = a.pos.y + a.seat - space::footing(&mut Reader::new(&st.store), a.pos.x, a.pos.y, a.pos.z).0;
        assert!(a.anchored && matches!(a.stance, Stance::Lie | Stance::Side) && over < 0.1, "{:?}, {over} m over the floor", a.stance);
    }

    /// A wall with a hole in it, one block high: at the foot of it, or a block up. Men, women and children go through it on their hands and knees, and stop to wave in the middle; and nothing of
    /// them is ever in the stone, as they are drawn or as they are. The next room is lower than they are, and they go bent double in there.
    #[test]
    fn through_the_hole_in_the_wall() {
        use super::super::ropes::tests::floor;
        use super::super::society::tests::world;
        use crate::anim::{Animator, Drive, Style};
        use crate::body::skeleton::B;
        for up in [1, 0] {
            let store = floor();
            // a wall two blocks thick from side to side, all the way up, and a tunnel through it; behind it a low room, and behind that the open
            for x in -14..24 { for y in 64..70 { for z in [8, 9] { space::put(&store, x, y, z, STONE); } } }
            for z in [8, 9] { space::put(&store, 4, 64 + up, z, AIR); }
            for x in 0..9 { for z in 10..14 { space::put(&store, x, 66 + up, z, STONE); } }
            let mut st = Stage::new(world(5), store);
            let clock = st.soc.clock;
            for (grown, male) in [(true, true), (true, false), (false, true)] {
                let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) == grown && p.age(&clock) > 7.0 && p.male == male && p.body.gait() > 0.9 && (grown || p.age(&clock) < 12.0) }).expect("somebody");
                let shape = { let p = st.soc.p(id); crate::body::shape::Shape::new(&p.nature(), &crate::body::shape::Condition { age: p.age(&clock), fat: p.fat, muscle: p.muscle, pregnant: 0.0 }) };
                let tall = shape.h / 32.0;
                let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), std::f32::consts::PI, tall, 3);
                let mut drawn = Animator::new(shape.clone(), Style::of(male, 0.5, 0.5, 0.5), true, 3);
                let to = Vec3::new(4.5, 64.0, 16.5);
                let (mut crawled, mut waited, mut worst, mut there) = (0, 0, (0.0f32, String::new()), false);
                for _ in 0..1600 {
                    st.time += 0.05;
                    st.paths = 5;
                    // (in the middle of it something else comes into their head, and they get up. Or they would)
                    let inside = (8.3..9.7).contains(&a.pos.z) && (a.pos.x - 4.5).abs() < 0.6;
                    let v = if inside && waited < 40 {
                        waited += 1;
                        a.stance = Stance::Stand;
                        a.act = Act::Wave;
                        Vec3::ZERO
                    } else {
                        a.act = Act::None;
                        match st.go(&mut a, to, 0.6, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => { there = true; break } Reach::Cannot => Vec3::ZERO }
                    };
                    st.drift(&mut a, v, 0.05);
                    // (whoever is not much taller than the hole goes through it bent double)
                    let small = space::stoop(tall) <= 1.0;
                    if inside && a.touch.ground { let low = a.stance == Stance::Crawl || small && a.stance == Stance::Crouch; crawled += low as i32; assert!(low, "{:?} in a hole one block high, at {}, {tall:.2} m", a.stance, a.pos); }
                    let ground = |x: f32, z: f32, y: f32| space::footing(&mut Reader::new(&st.store), x, y, z);
                    for _ in 0..3 { drawn.update(1.0 / 60.0, &Drive { pos: a.pos, yaw: a.yaw, vel: a.vel, stance: a.stance, act: a.act, ..Drive::still(&ground) }); }
                    // the front and the back of the crown of their head, and the highest of their back: wherever they are in the wall, they are in the hole in it, and not in the stone over it. (Somebody
                    // who bends down or gets up is allowed a hand's breadth of it, for a moment)
                    let top = [(B::Head, Vec3::new(0.0, shape.head_h, -shape.head_d * 0.45)), (B::Head, Vec3::new(0.0, shape.head_h, shape.head_d * 0.45)), (B::Pelvis, Vec3::new(0.0, 0.0, shape.torso(17.0).hb))];
                    for (what, (b, p)) in ["brow", "crown", "back"].into_iter().zip(top) {
                        let q = a.pos + glam::Quat::from_rotation_y(a.yaw) * drawn.frames.0[b.i()].transform_point3(p) / 32.0;
                        let over = q.y - (65.0 + up as f32) - if inside && waited > 15 { 0.0 } else { 0.12 };
                        if (8.02..9.98).contains(&q.z) && over > worst.0 { worst = (over, format!("{what}, at {q} of somebody at {} after {waited}, {:?}", a.pos, a.stance)); }
                    }
                }
                assert!(there, "{} of {tall:.2} m, {up} up: still at {} in {:?}", if male { "he" } else { "she" }, a.pos, a.stance);
                assert!(crawled > 45, "{crawled}");
                assert!(worst.0 < 0.03, "{:.2} m of somebody of {tall:.2} in the ceiling, {up} up: {}", worst.0, worst.1);
            }
        }
    }

    /// Up a flight of low steps and down again, and standing about on the edge of one: their eyes are where one sees them, and so is the rest of them, for whoever aims at it. (A body rests on the
    /// upper step as soon as any of it is over that, and both legs may be over the lower one.) On the brink of something deeper they stand with their heels on it.
    #[test]
    fn on_a_stair_they_are_where_one_sees_them() {
        use super::super::ropes::tests::floor;
        use super::super::society::tests::world;
        use crate::anim::{Animator, Drive, Style};
        use crate::world::block::{shape, st as state};
        let store = floor();
        // half a block up every two metres; and at the far end a whole block down
        for x in 0..9 { for z in 6..18 {
            let half = ((z - 6) / 2 + 1).min(4);
            for y in 0..half / 2 { space::put(&store, x, 64 + y, z, STONE); }
            if half % 2 == 1 { space::put(&store, x, 64 + half / 2, z, state(STONE, shape::SLAB)); }
        } }
        for x in 0..9 { for z in 18..24 { space::put(&store, x, 64, z, STONE); } }
        let mut st = Stage::new(world(5), store);
        let clock = st.soc.clock;
        for grown in [true, false] {
            let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) == grown && p.age(&clock) > 7.0 && p.body.gait() > 0.9 && (grown || p.age(&clock) < 12.0) }).expect("somebody");
            let shape = { let p = st.soc.p(id); crate::body::shape::Shape::new(&p.nature(), &crate::body::shape::Condition { age: p.age(&clock), fat: p.fat, muscle: p.muscle, pregnant: 0.0 }) };
            let tall = shape.h / 32.0;
            let body = |at: Vec3, yaw: f32| { let mut a = Live::new(id, at, yaw, tall, 3); a.level = crate::life::live::Level::of(&shape); a };
            let mut off = |st: &Stage, a: &Live, drawn: &mut Animator| {
                let ground = |x: f32, z: f32, y: f32| space::footing(&mut Reader::new(&st.store), x, y, z);
                for _ in 0..3 { drawn.update(1.0 / 60.0, &Drive { pos: a.pos, yaw: a.yaw, vel: a.vel, stance: a.stance, act: a.act, ..Drive::still(&ground) }); }
                a.pos.y + drawn.eye_pos().y / 32.0 - a.eye().y
            };
            // ---- there and back
            let mut a = body(Vec3::new(4.5, 64.0, 4.5), std::f32::consts::PI);
            let mut drawn = Animator::new(shape.clone(), Style::of(true, 0.5, 0.5, 0.5), true, 3);
            let (mut sum, mut n, mut far) = (0.0, 0, 0);
            for to in [Vec3::new(4.5, 66.0, 16.5), Vec3::new(4.5, 64.0, 4.5)] {
                let there = (0..900).any(|_| {
                    st.time += 0.05;
                    st.paths = 5;
                    let v = match st.go(&mut a, to, 0.5, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => return true, Reach::Cannot => Vec3::ZERO };
                    st.drift(&mut a, v, 0.05);
                    let e = off(&st, &a, &mut drawn).abs();
                    (sum, n, far) = (sum + e, n + 1, far + (e > 0.30) as i32);
                    false
                });
                assert!(there, "still at {}", a.pos);
            }
            assert!(sum / (n as f32) < 0.09 && far * 16 < n, "of somebody of {tall:.2} m: {:.2} m off, and in {far} of {n} more than a foot", sum / n as f32);
            // ---- standing there: on either side of the edge of a step, and of the brink
            for (z, high, face) in [(6.0f32, 64.5f32, 0.0f32), (6.0, 64.5, std::f32::consts::PI), (10.0, 65.5, 1.57), (18.0, 66.0, std::f32::consts::PI), (18.0, 66.0, 0.0)] {
                // (with one foot on either side of the edge it is a matter of a finger's breadth where they stand)
                for d in [-0.30f32, -0.16, if face == 1.57 { -0.04 } else { -0.08 }, if face == 1.57 { 0.03 } else { 0.08 }, 0.16, 0.30] {
                    let on = if z == 18.0 { -d } else { d };
                    // (a body is two tenths of a metre to either side, and holds on by that)
                    let y = if on > -0.18 { high } else if z == 18.0 { 65.0 } else { high - 0.5 };
                    let mut a = body(Vec3::new(4.5, y, z + d), face);
                    let mut drawn = Animator::new(shape.clone(), Style::of(true, 0.5, 0.5, 0.5), true, 3);
                    let mut e = 0.0;
                    for _ in 0..30 { st.time += 0.05; st.drift(&mut a, Vec3::ZERO, 0.05); e = off(&st, &a, &mut drawn); }
                    assert!(e.abs() < 0.09, "{d:+.2} m from the edge at {z}, turned to {face:.1}: drawn {e:+.2} m from where they look out of ({} sunk {:.2})", a.pos, a.sunk);
                }
            }
        }
    }

    /// Whoever has lost a leg gets to where they are going all the same, on the ground; and when they are there they sit there. With a new one on they walk.
    #[test]
    fn nobody_stands_on_one_leg() {
        use super::super::ropes::tests::floor;
        use super::super::society::tests::world;
        let mut st = Stage::new(world(5), floor());
        let clock = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) && p.body.gait() > 0.9 }).expect("somebody");
        for (gone, new) in [(Part::ShinR, false), (Part::ThighL, false), (Part::FootL, false), (Part::ShinR, true)] {
            (st.soc.p_mut(id).body.lost, st.soc.p_mut(id).body.grafted) = (1 << gone as u32, if new { 1 << gone as u32 } else { 0 });
            let whole = new || gone == Part::FootL;
            let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), 0.0, 1.7, 3);
            let (mut n, mut up) = (0, 0);
            for _ in 0..1200 {
                st.time += 0.05;
                st.paths = 5;
                let Reach::Going(v) = st.go(&mut a, Vec3::new(4.5, 64.0, 9.5), 0.6, Pace::Walk, 0.05) else { break };
                st.drift(&mut a, v, 0.05);
                if a.vel.length() > 0.1 { n += 1; up += (a.stance == Stance::Stand) as i32; }
            }
            assert!(a.pos.z > 8.6 && n > 20, "{gone:?}: still at {}", a.pos);
            assert!(if whole { up > n * 9 / 10 } else { up == 0 }, "{gone:?}: upright {up} times of {n}");
            for _ in 0..30 { st.time += 0.05; a.stance = Stance::Stand; st.drift(&mut a, Vec3::ZERO, 0.05); }
            assert_eq!(a.stance, if whole { Stance::Stand } else { Stance::Floor }, "{gone:?}");
        }
    }

    /// Halfway up a wall they see a friend and wave. They do not go on rising.
    #[test]
    fn nobody_climbs_the_air() {
        use super::super::society::tests::world;
        let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made()).expect("somebody");
        let mut a = Live::new(id, Vec3::new(4.5, 65.5, 4.5), 0.0, 1.6, 3);
        a.stance = Stance::Climb;
        a.vel.y = 2.2;
        a.clung = st.time;
        a.way = vec![space::Way { at: Vec3::new(4.5, 67.0, 5.5), gait: Gait::Climb, door: false, over: false }];
        let mut top: f32 = 0.0;
        for _ in 0..200 {
            st.time += 0.05;
            st.drift(&mut a, Vec3::ZERO, 0.05);
            top = top.max(a.pos.y);
        }
        assert!(top < 65.8, "up to {top}");
        assert!(a.pos.y < 64.1 && a.stance == Stance::Stand, "still up there at {} in {:?}", a.pos, a.stance);
    }

    /// Halfway down a ladder, bound for a room that is lower than they are and has a ceiling.
    #[test]
    fn down_the_ladder_and_in() {
        use super::super::society::tests::world;
        let store = super::super::ropes::tests::floor();
        // a shaft with a ladder in it, and a room beside it three metres high
        for y in 64..74 {
            for (x, z) in (3..=7).flat_map(|x| [(x, 3), (x, 9)]).chain((3..=9).flat_map(|z| [(3, z), (7, z)])).chain((4..7).filter(|_| y >= 67).map(|x| (x, 5))) {
                space::put(&store, x, y, z, STONE);
            }
            space::put(&store, 5, y, 4, block::st(LADDER, 1));
        }
        for x in 4..7 {
            for z in 5..9 {
                space::put(&store, x, 67, z, STONE);
            }
        }
        let mut st = Stage::new(world(5), store);
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).body.gait() > 0.9).expect("somebody");
        for up in [1.49, 2.3, 6.0] {
            let mut a = Live::new(id, Vec3::new(5.5, 64.0 + up, 4.45), 0.0, 1.6, 3);
            let there = (0..500).any(|_| {
                st.time += 0.05;
                st.paths = 5;
                let v = match st.go(&mut a, Vec3::new(5.5, 64.0, 7.5), 0.5, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => return true, Reach::Cannot => Vec3::ZERO };
                st.drift(&mut a, v, 0.05);
                false
            });
            assert!(there, "from {up} m up: still at {} in {:?}", a.pos, a.stance);
        }
    }

    /// Between a cliff and a garden wall. They would sooner go round; there is no round.
    #[test]
    fn over_the_garden_wall() {
        use super::super::society::tests::world;
        let store = super::super::ropes::tests::floor();
        for x in 2..=8 {
            for z in 2..=8 {
                if x == 2 || z == 2 || x == 8 || z == 8 {
                    space::put(&store, x, 64, z, block::st(COBBLE, block::shape::WALL));
                }
            }
        }
        let mut st = Stage::new(world(5), store.clone());
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).body.gait() > 0.9).expect("somebody");
        let (from, to) = (Vec3::new(5.5, 64.0, 5.5), Vec3::new(5.5, 64.0, 14.5));
        assert!(!st.space.path(&store, from, to, 0.6, &Legs::default(), 9000).1, "nobody hops a wall who need not");
        assert!(st.space.path(&store, from, to, 0.6, &Legs { squeeze: true, ..Default::default() }, 9000).1, "and nobody is kept in by one");
        let mut a = Live::new(id, from, 0.0, 1.6, 3);
        let mut top: f32 = 0.0;
        let there = (0..600).any(|_| {
            st.time += 0.05;
            st.paths = 5;
            let v = match st.go(&mut a, to, 0.6, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => return true, Reach::Cannot => Vec3::ZERO };
            st.drift(&mut a, v, 0.05);
            top = top.max(a.pos.y);
            false
        });
        assert!(there, "still at {} after {} tries", a.pos, a.tries);
        assert!(top > 64.8 && top < 65.8, "over it, and not through it or into the sky: {top}");
    }

    /// The jar is on the shelf and the shout came from head height. One walks to the floor below.
    #[test]
    fn to_the_foot_of_the_shelf() {
        use super::super::society::tests::world;
        let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).body.gait() > 0.9).expect("somebody");
        for up in [0.0, 0.5, 1.6, 2.2] {
            let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), 0.0, 1.6, 3);
            let there = (0..400).any(|_| {
                st.time += 0.05;
                st.paths = 5;
                let v = match st.go(&mut a, Vec3::new(4.5, 64.0 + up, 12.5), 1.3, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => return true, Reach::Cannot => Vec3::ZERO };
                st.drift(&mut a, v, 0.05);
                false
            });
            assert!(there && a.tries == 0, "{up} m up: at {} after {} tries", a.pos, a.tries);
        }
    }

    /// A broken leg does not leave anybody at the foot of a step. It takes them longer.
    #[test]
    fn up_a_step_with_a_bad_leg() {
        use super::super::item::How;
        use super::super::med::Part;
        use super::super::society::tests::world;
        let store = super::super::ropes::tests::floor();
        for x in -20..30 {
            for z in 10..30 {
                space::put(&store, x, 64, z, STONE);
            }
        }
        let mut st = Stage::new(world(5), store);
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).body.gait() > 0.9).expect("somebody");
        let climb = |st: &mut Stage| {
            let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), 0.0, 1.6, 3);
            let to = Vec3::new(4.5, 65.0, 16.5);
            for i in 0..2400 {
                st.time += 0.05;
                st.paths = 5;
                let v = match st.go(&mut a, to, 0.6, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => return Some(i), Reach::Cannot => Vec3::ZERO };
                st.drift(&mut a, v, 0.05);
            }
            None
        };
        let well = climb(&mut st).expect("up it when well");
        let mut r = crate::rng::Rng::new(4);
        let ph = st.soc.p_mut(id).pheno();
        while st.soc.p(id).body.gait() > 0.45 {
            st.soc.p_mut(id).body.strike(Part::ShinL, How::Blunt, 30.0, 0.0, &ph.med, &mut r);
        }
        st.soc.p_mut(id).body.wits = 1.0;
        let lame = climb(&mut st).expect("up it with a bad leg");
        assert!(lame > well * 3 / 2, "{lame} steps against {well}");
    }

    /// A shelving shore: deep water, a shelf a foot under it, and the bank. In along it, slantwise,
    /// and out, as anybody can who can swim.
    #[test]
    fn up_the_shelf_and_out() {
        use super::super::society::tests::world;
        let store = super::super::ropes::tests::floor();
        for x in 0..32 {
            for z in 0..32 {
                // the edge of the shelf runs slantwise, in steps, as shores do
                let (shelf, bank) = (z >= 10 + x / 3, z >= 16 + x / 3);
                for y in 64..68 {
                    space::put(&store, x, y, z, if bank { if y < 67 { STONE } else { AIR } } else if shelf { if y < 66 { crate::world::block::SAND } else if y == 66 { WATER } else { AIR } } else if y < 67 { WATER } else { AIR });
                }
            }
        }
        for (from, to) in [(Vec3::new(4.5, 65.6, 5.5), Vec3::new(20.5, 67.0, 26.5)), (Vec3::new(18.5, 65.5, 15.9), Vec3::new(3.5, 67.0, 19.5)), (Vec3::new(12.5, 65.5, 13.8), Vec3::new(12.5, 66.0, 16.5))] {
            let mut st = Stage::new(world(5), store.clone());
            let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).body.gait() > 0.9).expect("somebody");
            st.live.push(Some(Box::new(Live::new(id, from, 0.0, 1.78, 3))));
            st.at.insert(id, 0);
            let mut a = st.live[0].take().expect("just put there");
            let mut diary = vec![];
            for i in 0..900 {
                st.time += 0.05;
                st.paths = 5;
                let v = match st.go(&mut a, to, 0.6, Pace::Walk, 0.05) { Reach::Going(v) => v, Reach::There => break, Reach::Cannot => Vec3::ZERO };
                st.drift(&mut a, v, 0.05);
                if i % 30 == 0 {
                    diary.push(format!("{:.1} {:?} water {:.2} ground {} wall {:.0} next {:?}", a.pos, a.stance, a.touch.water, a.touch.ground, a.touch.wall, a.way.get(a.wi).map(|w| (w.gait, w.at))));
                }
            }
            assert!((a.pos - to).length() < 1.6 && a.tries < 3, "from {from} still at {} after {} tries:\n{}", a.pos, a.tries, diary.join("\n"));
        }
    }

    /// Spoken to from behind, one swivels as far as the chair allows, and turns back after.
    #[test]
    fn turning_round_on_a_chair() {
        use super::super::ropes::tests::floor;
        use super::super::society::tests::world;
        let mut st = Stage::new(world(5), floor());
        let mut a = Live::new(30, Vec3::new(4.5, 66.0, 2.5), 0.0, 1.6, 3);
        st.mount(&mut a, Vec3::new(4.5, 66.0, 2.5), 1.0, 0.45, Stance::Sit);
        for _ in 0..60 {
            st.face(&mut a, 1.0 + 2.9, 0.05);
        }
        assert!((wrap(a.yaw - 1.0) - SWIVEL).abs() < 0.03, "{}", a.yaw);
        for _ in 0..60 {
            let home = a.bearing;
            st.turn(&mut a, home, 0.03);
        }
        assert!(wrap(a.yaw - 1.0).abs() < 0.03 && a.anchored);
        // on their feet they simply turn
        a.anchored = false;
        a.stance = Stance::Stand;
        for _ in 0..60 {
            st.face(&mut a, -2.0, 0.05);
        }
        assert!(wrap(a.yaw + 2.0).abs() < 0.03);
    }
}
