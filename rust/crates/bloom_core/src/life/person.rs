//! One person: where they came from, what they want, whom they know.

use super::item::{Bag, Skill, Stack, What};
use super::med::Body;
use crate::body::build::{Mark, PersonLook};
use crate::body::folk::{cut::Custom, manner};
use crate::body::hair::HairStyle;
use crate::body::shape::Condition;
use crate::body::skeleton::B;
use crate::body::wardrobe::{Garment, Outfit};
use crate::civ::names;
use crate::droid::{code::{self, Cast}, form::Figure, Droid};
use crate::genome::{Genome, Pheno};
use crate::mood::Mood;
use crate::time::Clock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub type Id = u32;
/// The player's place among people.
pub const PLAYER: Id = 1;

/// A bed, bench or door: settlement, lot, and which spot within it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Post {
    pub town: u16,
    pub lot: u16,
    /// index into the lot's spots; `u16::MAX` for the place as a whole
    pub spot: u16,
}

macro_rules! needs {
    ($($f:ident $d:literal $rate:literal),*) => {
        /// 1 satisfied .. 0 desperate.
        #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
        pub struct Needs { $(pub $f: f32),* }
        impl Default for Needs { fn default() -> Self { Needs { $($f: $d),* } } }
        impl Needs {
            pub const NAMES: &'static [&'static str] = &[$(stringify!($f)),*];
            /// How much each falls in an hour, awake and idle.
            pub const RATES: &'static [f32] = &[$($rate),*];
            pub fn list(&self) -> [f32; 10] { [$(self.$f),*] }
            pub fn get(&self, n: &str) -> f32 { match n { $(stringify!($f) => self.$f,)* _ => 1.0 } }
            pub fn add(&mut self, n: &str, v: f32) { match n { $(stringify!($f) => self.$f = (self.$f + v).clamp(0.0, 1.0),)* _ => {} } }
            pub fn drain(&mut self, hours: f32, k: &[f32; 10]) {
                let mut i = 0;
                $(self.$f = (self.$f - $rate * hours * k[i]).clamp(0.0, 1.0); i += 1;)*
                let _ = i;
            }
        }
    };
}
needs! {
    food 0.8 0.042, water 0.8 0.060, sleep 0.9 0.056, relief 0.8 0.085, wash 0.8 0.030,
    company 0.7 0.040, fun 0.7 0.045, comfort 0.8 0.050, safety 1.0 0.0, purpose 0.7 0.020
}

/// How one person stands toward another.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tie {
    pub who: Id,
    /// -1 loathing .. 1 devotion
    pub like: f32,
    pub trust: f32,
    /// romantic, only ever between adults who could both choose it
    pub love: f32,
    pub fear: f32,
    /// how well they are known, 0 a face .. 1 by heart
    pub known: f32,
    /// favours owed (positive: they owe me)
    pub debt: f32,
    pub last: f64,
    pub kin: Kin,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kin { #[default] None, Parent, Child, Sibling, Spouse, Sweetheart, Ex, Friend, Rival, Boss, Colleague }

impl Tie {
    pub fn new(who: Id, now: f64) -> Tie {
        Tie { who, like: 0.0, trust: 0.0, love: 0.0, fear: 0.0, known: 0.0, debt: 0.0, last: now, kin: Kin::None }
    }
}

/// What happened, to whom, and how sure anyone is of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Deed {
    Met, Talked, Kind, Insult, Gift, Traded, Cheated, Stole, Hit, Shot, Killed, Saved, Healed, Kissed, Courted, Refused, Wed, Parted, Born, Died, Worked, Fired, Built, Found,
    Arrested, Fled, Fought, Won, Lost, Vanished, Machine, Trespass, Begged, Danced, Prayed, Drunk, Confided, Lied, Joined, Paid, Praised, Shocked, Explored, Wonder, Nightmare,
    /// put in irons, walled in, taken where they did not want to go
    Seized,
    /// got away from whoever held them
    Escaped,
    /// told the watch about it
    Told,
    /// robbed to their face
    Robbed,
    /// drove something of theirs into the ground, or something else into it
    Wrecked,
    /// held a weapon on somebody
    Menaced,
    /// was seen about in what one does not go about in
    Exposed,
    /// wore a uniform that was not theirs to wear
    Posed,
    /// an animal was seen that one would rather not have about, or has bitten somebody; its name is in the note
    Beast,
    /// took a limb off somebody who was made, and had the use of it; which one is in the note
    Unlimbed,
    /// had somebody taken to pieces who was still in there
    Unmade,
    /// was seen going about with something on that had been somebody else's; what, is in the note
    Worn,
    /// broke something that belonged to somebody else: an android, as the watch has it
    Broke,
    /// put out one of those who were made like a lamp, when it did not want to be (`whose`)
    Stilled,
    /// said no, to somebody whose it was to say so; what it would not do is in the note (`sayso`)
    Balked,
    /// had somebody made a second time, who had to watch; "moved", in the note, if that is what they said it was (`double`)
    Copied,
    /// had somebody hung up in the scrap works: whoever signed, and whoever it was; why, or how long it was, is in the note (`mill`)
    Hung,
    /// had somebody back from there
    Fetched,
    /// took their time over somebody there, and liked it; at which station, is in the note
    Relished,
    /// would not keep their distance from somebody, who minded (`touch`)
    Crowded,
    /// something that was no man took somebody away (`nest`)
    Snatched,
    /// something stood out there and looked in; what there was to be seen of it is in the note
    Watched,
    /// was found out to have somebody else's face on
    Unmasked,
}
impl Deed {
    /// How it leaves people feeling about whoever did it, and how much it is worth telling.
    pub fn weigh(self) -> (f32, f32) {
        match self {
            Deed::Killed => (-1.0, 1.0),
            Deed::Shot => (-0.8, 0.9),
            Deed::Hit | Deed::Shocked => (-0.5, 0.6),
            Deed::Stole => (-0.45, 0.6),
            Deed::Cheated | Deed::Lied => (-0.35, 0.45),
            Deed::Insult => (-0.18, 0.25),
            Deed::Trespass => (-0.2, 0.3),
            Deed::Saved => (0.8, 0.9),
            Deed::Healed => (0.5, 0.5),
            Deed::Gift | Deed::Kind | Deed::Praised => (0.25, 0.2),
            Deed::Won | Deed::Built | Deed::Explored | Deed::Found => (0.12, 0.45),
            Deed::Wed | Deed::Born => (0.2, 0.55),
            Deed::Died | Deed::Vanished => (0.0, 0.85),
            Deed::Machine => (0.0, 1.0),
            Deed::Beast => (0.0, 0.6),
            Deed::Arrested => (-0.25, 0.55),
            Deed::Kissed | Deed::Courted | Deed::Danced => (0.05, 0.4),
            Deed::Parted | Deed::Refused => (0.0, 0.4),
            Deed::Wonder | Deed::Nightmare => (0.0, 0.5),
            Deed::Seized => (-0.9, 0.95),
            Deed::Robbed => (-0.6, 0.7),
            Deed::Wrecked => (-0.35, 0.45),
            Deed::Broke => (-0.4, 0.5),
            Deed::Menaced => (-0.45, 0.6),
            Deed::Escaped => (0.0, 0.8),
            Deed::Told => (-0.05, 0.2),
            Deed::Exposed => (0.0, 0.55),
            Deed::Posed => (-0.3, 0.5),
            Deed::Unlimbed => (-0.45, 0.6),
            Deed::Unmade => (-0.65, 0.85),
            Deed::Worn => (-0.10, 0.4),
            Deed::Stilled => (-0.30, 0.4),
            Deed::Balked => (-0.10, 0.35),
            Deed::Copied => (-0.20, 0.7),
            Deed::Hung => (-0.30, 0.75),
            Deed::Fetched => (0.45, 0.7),
            Deed::Relished => (-0.60, 0.6),
            Deed::Crowded => (-0.30, 0.45),
            Deed::Snatched => (-1.0, 1.0),
            Deed::Watched => (-0.3, 0.6),
            Deed::Unmasked => (-0.9, 1.0),
            // (for one of those who were made: nobody is ever let go for anything else, and everybody has something to say about it)
            Deed::Fired => (-0.3, 0.5),
            _ => (0.02, 0.08),
        }
    }
    pub fn verb(self) -> &'static str {
        match self {
            Deed::Met => "met", Deed::Talked => "talked with", Deed::Kind => "was good to", Deed::Insult => "insulted", Deed::Gift => "gave something to", Deed::Traded => "traded with",
            Deed::Cheated => "cheated", Deed::Stole => "stole from", Deed::Hit => "struck", Deed::Shot => "shot", Deed::Killed => "killed", Deed::Saved => "saved", Deed::Healed => "tended",
            Deed::Kissed => "kissed", Deed::Courted => "courted", Deed::Refused => "turned down", Deed::Wed => "married", Deed::Parted => "left", Deed::Born => "had a child with",
            Deed::Died => "buried", Deed::Worked => "worked beside", Deed::Fired => "dismissed", Deed::Built => "built something for", Deed::Found => "found", Deed::Arrested => "arrested",
            Deed::Fled => "ran from", Deed::Fought => "fought", Deed::Won => "beat", Deed::Lost => "lost to", Deed::Vanished => "was the last to see", Deed::Machine => "saw a machine take",
            Deed::Exposed => "was seen in the wrong clothes by", Deed::Posed => "wore the uniform of", Deed::Trespass => "broke in on", Deed::Begged => "begged from", Deed::Danced => "danced with", Deed::Prayed => "prayed for", Deed::Drunk => "drank with", Deed::Confided => "confided in",
            Deed::Lied => "lied to", Deed::Joined => "went off with", Deed::Paid => "paid", Deed::Praised => "praised", Deed::Shocked => "put a current through", Deed::Explored => "explored with",
            Deed::Wonder => "marvelled with", Deed::Nightmare => "dreamed of", Deed::Seized => "held captive", Deed::Escaped => "got away from", Deed::Told => "told the watch about", Deed::Menaced => "pointed a weapon at", Deed::Wrecked => "drove into something belonging to", Deed::Broke => "broke something that belonged to", Deed::Robbed => "robbed", Deed::Beast => "met a beast with",
            Deed::Unlimbed => "took a limb off", Deed::Unmade => "had the pieces of", Deed::Worn => "wore something of", Deed::Stilled => "switched off",
            Deed::Balked => "would not do as it was told by",
            Deed::Copied => "had another made of",
            Deed::Hung => "sent to the scrap works", Deed::Fetched => "had back from the scrap works", Deed::Relished => "enjoyed it, with",
            Deed::Crowded => "would not leave be",
            Deed::Snatched => "carried off", Deed::Watched => "stood in the dark and watched", Deed::Unmasked => "had a face on that was not theirs, before",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub when: f64,
    pub act: Deed,
    /// who did it, and to whom; 0 is nobody in particular
    pub by: Id,
    pub to: Id,
    pub place: u16,
    /// -1 dreadful .. 1 treasured
    pub feel: f32,
    /// 1 seen with their own eyes, falling with every retelling
    pub sure: f32,
    /// who told them, when it is hearsay
    #[serde(default)]
    pub from: Id,
    /// anything more: a thing's name, a line remembered
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}
impl Memory {
    /// How brightly it still burns.
    pub fn vivid(&self, now: f64) -> f32 {
        let days = ((now - self.when) / crate::time::DAY).max(0.0) as f32;
        let (_, tell) = self.act.weigh();
        (self.feel.abs() * 0.6 + tell * 0.5) * self.sure * (-days / (6.0 + 60.0 * self.feel.abs())).exp()
    }
}

/// Something a mind thought worth writing down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub when: f64,
    pub text: String,
    /// 0 idle .. 1 never to be forgotten
    pub weight: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub who: Vec<Id>,
}

impl Note {
    /// How strongly it still asks to be kept.
    pub fn keep(&self, now: f64) -> f32 {
        let days = ((now - self.when) / crate::time::DAY).max(0.0) as f32;
        self.weight + 0.5 * (-days / (3.0 + 40.0 * self.weight)).exp()
    }
}

/// A step of a plan somebody has made for themselves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Intent {
    pub goal: super::mind::Goal,
    #[serde(default)]
    pub lot: Option<(u16, u16)>,
    #[serde(default)]
    pub who: Id,
    /// hour of the day it is meant for; below nought, as soon as may be
    pub hour: f32,
    pub why: String,
    /// the notice it answers, if it answers one
    #[serde(default)]
    pub task: u32,
    /// a particular spot, when it is nobody's address
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f32; 3]>,
    /// not before this moment
    #[serde(default)]
    pub from: f64,
}

/// What someone is for, in the town's reckoning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    None, Child, Smith, Baker, Cook, Butcher, Keeper, Barkeep, Barista, Weaver, Tailor, Tanner, Potter, Carpenter, Miller, Brewer, Dairy, Chandler, Glazier, Printer, Jeweller,
    Barber, Apothecary, Medic, Nurse, Scientist, Teacher, Scholar, Librarian, Scribe, Clerk, Banker, Mayor, Ruler, Guard, Captain, Soldier, Judge, Priest, Monk, Minstrel, Actor,
    Dancer, Waiter, Porter, Servant, Farmer, Herder, Beekeeper, Gardener, Miner, Mason, Woodcutter, Fisher, Sailor, Shipwright, Labourer, Engineer, Mechanic, Courier, Trader, Hunter,
    Explorer, Builder, Caretaker, Gravedigger, Painter, Gladiator, Trainer, Dealer, Reporter, Firefighter, Wanderer, Raider, Beggar, Stock,
    /// whoever has come out of a nest, and has nobody's face on (`nest`)
    Cuckoo,
}
impl Role {
    pub fn title(self) -> &'static str {
        match self {
            Role::None => "out of work", Role::Child => "child", Role::Smith => "smith", Role::Baker => "baker", Role::Cook => "cook", Role::Butcher => "butcher", Role::Keeper => "shopkeeper",
            Role::Barkeep => "barkeep", Role::Barista => "barista", Role::Weaver => "weaver", Role::Tailor => "tailor", Role::Tanner => "leatherworker", Role::Potter => "potter",
            Role::Carpenter => "carpenter", Role::Miller => "miller", Role::Brewer => "brewer", Role::Dairy => "cheesemaker", Role::Chandler => "chandler", Role::Glazier => "glassblower",
            Role::Printer => "printer", Role::Jeweller => "jeweller", Role::Barber => "barber", Role::Apothecary => "apothecary", Role::Medic => "surgeon", Role::Nurse => "nurse",
            Role::Scientist => "scientist", Role::Teacher => "teacher", Role::Scholar => "scholar", Role::Librarian => "librarian", Role::Scribe => "scribe", Role::Clerk => "clerk",
            Role::Banker => "banker", Role::Mayor => "mayor", Role::Ruler => "ruler", Role::Guard => "guard", Role::Captain => "captain of the watch", Role::Soldier => "soldier",
            Role::Judge => "judge", Role::Priest => "priest", Role::Monk => "monk", Role::Minstrel => "minstrel", Role::Actor => "actor", Role::Dancer => "dancer", Role::Waiter => "waiter",
            Role::Porter => "porter", Role::Servant => "servant", Role::Farmer => "farmer", Role::Herder => "herder", Role::Beekeeper => "beekeeper", Role::Gardener => "gardener",
            Role::Miner => "miner", Role::Mason => "mason", Role::Woodcutter => "woodcutter", Role::Fisher => "fisher", Role::Sailor => "sailor", Role::Shipwright => "shipwright",
            Role::Labourer => "labourer", Role::Engineer => "engineer", Role::Mechanic => "mechanic", Role::Courier => "courier", Role::Trader => "trader", Role::Hunter => "hunter",
            Role::Explorer => "explorer", Role::Builder => "builder", Role::Caretaker => "caretaker", Role::Gravedigger => "gravedigger", Role::Painter => "painter",
            Role::Gladiator => "gladiator", Role::Trainer => "trainer", Role::Dealer => "croupier", Role::Reporter => "reporter", Role::Firefighter => "firefighter", Role::Wanderer => "wanderer", Role::Raider => "raider",
            Role::Beggar => "beggar", Role::Stock => "tagged", Role::Cuckoo => "cuckoo",
        }
    }
    /// Hours on duty; the end may pass midnight.
    pub fn shift(self) -> (f32, f32) {
        match self {
            Role::Baker => (4.5, 13.0),
            Role::Barkeep | Role::Minstrel => (15.0, 24.5),
            Role::Dancer | Role::Dealer => (19.0, 28.0),
            Role::Waiter | Role::Cook => (10.0, 21.5),
            Role::Actor => (14.0, 23.0),
            Role::Farmer | Role::Herder | Role::Dairy | Role::Fisher | Role::Gardener => (6.0, 16.5),
            Role::Miner | Role::Labourer | Role::Woodcutter | Role::Mason => (7.0, 17.0),
            Role::Priest | Role::Monk => (6.0, 19.0),
            Role::Barista => (6.5, 17.5),
            Role::Child => (8.5, 14.5),
            Role::Keeper | Role::Tailor | Role::Barber | Role::Jeweller => (9.0, 18.5),
            Role::Courier => (7.0, 16.0),
            Role::Wanderer | Role::Explorer | Role::None | Role::Beggar | Role::Stock | Role::Hunter | Role::Raider => (7.0, 18.0),
            _ => (8.0, 17.5),
        }
    }
    pub fn skill(self) -> Skill {
        match self {
            Role::Smith | Role::Jeweller | Role::Mechanic | Role::Engineer => Skill::Metal,
            Role::Baker | Role::Cook | Role::Butcher | Role::Barkeep | Role::Barista | Role::Brewer | Role::Dairy => Skill::Cook,
            Role::Farmer | Role::Gardener | Role::Miller => Skill::Farm,
            Role::Herder | Role::Beekeeper | Role::Fisher | Role::Hunter => Skill::Animals,
            Role::Medic | Role::Nurse | Role::Apothecary | Role::Barber => Skill::Medicine,
            Role::Keeper | Role::Trader | Role::Banker | Role::Dealer | Role::Clerk => Skill::Trade,
            Role::Mayor | Role::Ruler | Role::Judge | Role::Waiter | Role::Reporter | Role::Courier | Role::Servant | Role::Porter => Skill::Talk,
            Role::Guard | Role::Soldier | Role::Gladiator | Role::Raider | Role::Captain | Role::Trainer | Role::Cuckoo => Skill::Fight,
            Role::Scientist | Role::Teacher | Role::Scholar | Role::Librarian | Role::Scribe | Role::Printer => Skill::Science,
            Role::Priest | Role::Monk | Role::Gravedigger => Skill::Faith,
            Role::Minstrel | Role::Actor | Role::Dancer | Role::Painter | Role::Potter => Skill::Art,
            Role::Mason | Role::Builder | Role::Shipwright | Role::Labourer => Skill::Build,
            Role::Explorer | Role::Wanderer | Role::Miner | Role::Woodcutter | Role::Sailor => Skill::Endure,
            _ => Skill::Craft,
        }
    }
    /// What the work pays by the day before skill is counted.
    pub fn wage(self) -> f32 {
        match self {
            Role::Ruler => 90.0,
            Role::Mayor | Role::Judge | Role::Banker => 46.0,
            Role::Medic | Role::Scientist | Role::Captain | Role::Engineer | Role::Jeweller => 34.0,
            Role::Keeper | Role::Teacher | Role::Scholar | Role::Priest | Role::Smith | Role::Trader => 22.0,
            Role::None | Role::Child | Role::Beggar | Role::Stock | Role::Wanderer | Role::Cuckoo => 0.0,
            Role::Servant | Role::Porter | Role::Labourer | Role::Waiter | Role::Caretaker | Role::Gravedigger => 9.0,
            _ => 15.0,
        }
    }
    pub fn armed(self) -> bool {
        matches!(self, Role::Guard | Role::Captain | Role::Soldier | Role::Hunter | Role::Raider | Role::Explorer | Role::Gladiator)
    }
    pub fn law(self) -> bool {
        matches!(self, Role::Guard | Role::Captain | Role::Soldier)
    }
}

/// What somebody is about, as an outsider would put it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Doing {
    Idle, Sleeping, Eating, Drinking, Working, Walking, Travelling, Talking, Shopping, Washing, Resting, Reading, Playing, Praying, Learning, Dancing, Visiting, Courting, Exploring,
    Building, Tending, Fighting, Fleeing, Hiding, Helping, Guarding, Arresting, Mourning, Begging, Stealing, Following, Captive, Dead, Unconscious,
}
impl Doing {
    pub fn text(self) -> &'static str {
        match self {
            Doing::Idle => "idling", Doing::Sleeping => "sleeping", Doing::Eating => "eating", Doing::Drinking => "having a drink", Doing::Working => "working", Doing::Walking => "walking",
            Doing::Travelling => "travelling", Doing::Talking => "talking", Doing::Shopping => "shopping", Doing::Washing => "washing", Doing::Resting => "resting", Doing::Reading => "reading",
            Doing::Playing => "enjoying themselves", Doing::Praying => "praying", Doing::Learning => "learning", Doing::Dancing => "dancing", Doing::Visiting => "visiting",
            Doing::Courting => "courting", Doing::Exploring => "exploring", Doing::Building => "building", Doing::Tending => "tending", Doing::Fighting => "fighting", Doing::Fleeing => "running away",
            Doing::Hiding => "hiding", Doing::Helping => "helping", Doing::Guarding => "on watch", Doing::Arresting => "making an arrest", Doing::Mourning => "mourning", Doing::Begging => "begging",
            Doing::Stealing => "up to no good", Doing::Following => "following", Doing::Captive => "held captive", Doing::Dead => "dead", Doing::Unconscious => "unconscious",
        }
    }
}

/// Switches the gardener has thrown for one person. They are not told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fate {
    /// hurt like anybody, but never faints and never dies: heals a point a second, and is
    /// never below one
    pub deathless: bool,
    /// what they need stands still. What they feel does not
    pub paused: bool,
    /// neither hungry nor thirsty, ever
    pub sated: bool,
}
impl Fate {
    pub fn is_plain(&self) -> bool {
        *self == Fate::default()
    }
}

/// One line of a conversation with the player, as it is kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Said {
    pub when: f64,
    pub by: Voice,
    pub text: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Voice {
    You,
    Them,
    /// what went through their head, for whoever can read it
    Mind,
    /// what was done rather than said
    Deed,
}
/// How many lines of talk are kept with one person.
pub const TALK_KEPT: usize = 240;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Person {
    pub id: Id,
    pub given: String,
    pub family: String,
    pub male: bool,
    pub culture: u8,
    /// world time of birth
    pub born: f64,
    pub died: Option<f64>,
    #[serde(default)]
    pub cause: String,
    /// persona, in words anyone could use of them
    pub tags: Vec<String>,
    pub role: Role,
    pub town: u16,
    pub home: Option<Post>,
    pub post: Option<Post>,
    pub mother: Id,
    pub father: Id,
    pub partner: Id,
    /// drawn to men (1), women (2), or both
    pub drawn: u8,
    pub children: Vec<Id>,
    /// due time and the other parent
    pub expecting: Option<(f64, Id)>,
    pub coins: f32,
    pub skills: [f32; 16],
    pub need: Needs,
    pub mood: Mood,
    pub body: Body,
    pub bag: Bag,
    pub hand: Option<Stack>,
    pub wear: Outfit,
    /// what they put on to go to work, or to go out, when it is not what they have on
    pub closet: Vec<Garment>,
    pub ties: Vec<Tie>,
    pub memory: Vec<Memory>,
    /// learned leanings, one per kind of plan (see `mind`)
    pub habit: Vec<f32>,
    pub hair: HairStyle,
    pub makeup: f32,
    /// an imported player skin, worn instead of ordinary clothes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guise: Option<std::sync::Arc<crate::body::guise::Guise>>,
    pub ink: Vec<Mark>,
    pub fat: f32,
    pub muscle: f32,
    pub genome: Genome,
    pub at: [f32; 3],
    pub yaw: f32,
    pub doing: Doing,
    /// price on their head
    pub wanted: f32,
    /// what they hope to do with their life, in one line
    #[serde(default)]
    pub dream: String,
    /// what they have told themselves, when a language model is their mind
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub journal: Vec<Note>,
    /// what they mean to do next, in order, when they have thought that far
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan: Vec<Intent>,
    #[serde(default)]
    pub favourite: bool,
    /// name of the animal or person they walk with, if any
    #[serde(default)]
    pub follows: Id,
    /// places, things and people they could find again
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub haunts: Vec<super::recall::Haunt>,
    /// 0 glad of a face .. 1 cannot bear another minute of anybody
    #[serde(default)]
    pub crowded: f32,
    /// what the gardener has decided about them, which they cannot know
    #[serde(default, skip_serializing_if = "Fate::is_plain")]
    pub fate: Fate,
    /// something seen that the watch ought to hear of, on its way there
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<super::law::Word>,
    /// when one of the watch last read through what has been reported
    #[serde(default)]
    pub read: f64,
    /// when they last answered for everything they had done
    #[serde(default)]
    pub squared: f64,
    /// shut in somewhere, and what they make of it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plight: Option<Box<super::aware::Plight>>,
    /// everything that has passed between them and the player, oldest first
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<Said>,
    /// what they last chose to have on: anything else is somebody else's doing
    #[serde(default)]
    pub dressed: u64,
    /// what they have on it for, and what hangs in the wardrobe meanwhile (`attire`)
    #[serde(default)]
    pub garb: super::attire::Garb,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trunk: Vec<(super::attire::Garb, Vec<Garment>)>,
    /// one of those who were here before anybody, out of a city that nobody has found (`civ::fallen`)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub elder: bool,
    /// 0 dry .. 1 wet through
    #[serde(default)]
    pub soaked: f32,
    /// the calling their work clothes were made for
    #[serde(default)]
    pub suited: Option<Role>,
    /// when they are wanted at work, when that is not simply as their trade usually has it (`hours`)
    #[serde(skip)]
    pub rota: Option<super::hours::Rota>,
    /// what they know of weapons, and what they cannot forget about one
    #[serde(default, skip_serializing_if = "super::arms::Lore::is_none")]
    pub lore: super::arms::Lore,
    /// made and not born: what of, who has the papers for it, and what is left in the cell (`droid`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub droid: Option<Box<Droid>>,
    /// how well off the house is that it belongs to, 0 destitute .. 4 rich, for something that owns nothing itself (`made`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub house: Option<u8>,
    /// how it lies where it has been put, and who put it there, for whoever goes nowhere by itself (`berth`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perch: Option<Box<super::berth::Perch>>,
    /// what one of those makes of where it has got to, and what it has been promised (`clockwork`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gist: Option<Box<super::clockwork::Gist>>,
    /// what somebody has told one of those to do, for as long as it goes by it (`sayso`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told: Option<Box<super::sayso::Told>>,
    /// what somebody who was born has come to think of those who were made, over and above what they are like and where they grew up:
    /// -1 things .. 1 somebody. Nought for whoever has never had to do with one (`regard`)
    #[serde(default, skip_serializing_if = "super::regard::nought")]
    pub stand: f32,
    /// and how it has left them otherwise: how much more, or less, such a one makes the hair stand up on their neck; whom of them they have
    /// about them every day; and which of them they grew up with (`outlook`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outlook: Option<Box<super::outlook::Outlook>>,
    /// which of those who were made has got them out of their sleep, and how often (`tread`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub woken: Option<super::tread::Woken>,
    /// something has hold of them, and they are where that is (`fast`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fast: Option<super::fast::By>,
    /// not one of us: hatched, and here for a reason (`nest`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuckoo: Option<Box<super::nest::Cuckoo>>,
    #[serde(skip)]
    pub pheno: Option<Arc<Pheno>>,
}

impl Person {
    pub fn name(&self) -> String {
        names::full(self.culture, &self.given, &self.family)
    }
    /// An android: somebody who was put together, and did not have to be a child first.
    pub fn made(&self) -> bool {
        self.droid.is_some()
    }
    /// (`born` is the day it was switched on, and says nothing about how old it is)
    pub fn age(&self, c: &Clock) -> f32 {
        if self.made() { crate::droid::GROWN } else { c.age(self.born) }
    }
    /// Hours on duty: their own, or those of the trade. The end may pass midnight.
    pub fn shift(&self) -> (f32, f32) {
        self.rota.map_or(if self.tireless() { (0.0, 24.0) } else { self.role.shift() }, |r| (r.from, r.to))
    }
    pub fn adult(&self, c: &Clock) -> bool {
        self.age(c) >= 18.0
    }
    /// What somebody who has never met them would call them: by their trade, or if they have none,
    /// by how they look.
    pub fn stranger(&self, c: &Clock) -> &'static str {
        if let Some(d) = &self.droid {
            return super::made::stranger(d);
        }
        if !matches!(self.role, Role::None | Role::Stock) {
            return self.role.title();
        }
        let (him, her) = match self.age(c) as i32 {
            ..=12 => ("child", "child"),
            13..=17 => ("boy", "girl"),
            18..=34 => ("young man", "young woman"),
            35..=61 => ("man", "woman"),
            _ => ("old man", "old woman"),
        };
        if self.male { him } else { her }
    }
    /// Free to go, and not afraid: a person whose yes would mean something.
    pub fn at_ease_with(&self, who: Id) -> bool {
        self.plight.as_ref().is_none_or(|q| q.sure < 0.3 && !q.taken) && self.tie(who).is_none_or(|t| t.fear < 0.45) && self.role != Role::Stock
    }
    pub fn alive(&self) -> bool {
        self.died.is_none()
    }
    pub fn pheno(&mut self) -> Arc<Pheno> {
        let p = self.nature();
        self.pheno.get_or_insert(p).clone()
    }
    /// The same, for whoever is only looking.
    pub fn nature(&self) -> Arc<Pheno> {
        // (boards are not chromosomes: whoever has them is read off the drawing it was made to)
        self.pheno.clone().unwrap_or_else(|| Arc::new(self.droid.as_ref().map_or_else(|| Pheno::of(&self.genome), |d| code::pheno(d.model(), &self.genome))))
    }
    pub fn has_tag(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }
    pub fn tie(&self, who: Id) -> Option<&Tie> {
        self.ties.iter().find(|t| t.who == who)
    }
    pub fn tie_mut(&mut self, who: Id, now: f64) -> &mut Tie {
        if let Some(i) = self.ties.iter().position(|t| t.who == who) {
            return &mut self.ties[i];
        }
        // strangers fade to make room, kin never do
        if self.ties.len() >= 90 {
            if let Some(i) = self.ties.iter().enumerate().filter(|t| t.1.kin == Kin::None).min_by(|a, b| (a.1.known + a.1.like.abs()).total_cmp(&(b.1.known + b.1.like.abs()))).map(|t| t.0) {
                self.ties.swap_remove(i);
            }
        }
        self.ties.push(Tie::new(who, now));
        self.ties.last_mut().expect("just pushed")
    }
    pub fn remember(&mut self, m: Memory) {
        // one memory per deed: the surer account wins. (An arm, and then the other arm, are two deeds, however soon the one came after the other)
        let same = |o: &Memory| m.act != Deed::Unlimbed || o.note == m.note || o.note.is_empty() || m.note.is_empty();
        if let Some(o) = self.memory.iter_mut().find(|o| o.act == m.act && o.by == m.by && o.to == m.to && (o.when - m.when).abs() < 90.0 && same(o)) {
            if m.sure > o.sure {
                *o = m;
            }
            return;
        }
        self.memory.push(m);
        if self.memory.len() > 48 {
            let now = self.memory.iter().map(|m| m.when).fold(0.0, f64::max);
            if let Some(i) = self.memory.iter().enumerate().min_by(|a, b| a.1.vivid(now).total_cmp(&b.1.vivid(now))).map(|m| m.0) {
                self.memory.remove(i);
            }
        }
    }
    /// Write something down. The least of it is lost when the book is full.
    pub fn note(&mut self, when: f64, text: impl Into<String>, weight: f32, who: Vec<Id>) {
        let text = text.into();
        if text.trim().is_empty() || self.journal.iter().rev().take(6).any(|n| n.text == text) {
            return;
        }
        self.journal.push(Note { when, text, weight: weight.clamp(0.0, 1.0), who });
        if self.journal.len() > 420 {
            let k = self.journal.iter().enumerate().min_by(|a, b| a.1.keep(when).total_cmp(&b.1.keep(when))).map(|n| n.0);
            if let Some(k) = k {
                self.journal.remove(k);
            }
        }
    }
    /// Keep a line of what passes between them and the player.
    pub fn keep_word(&mut self, when: f64, by: Voice, text: impl Into<String>) {
        let text = text.into();
        if text.trim().is_empty() {
            return;
        }
        self.words.push(Said { when, by, text });
        if self.words.len() > TALK_KEPT {
            let n = self.words.len() - TALK_KEPT;
            self.words.drain(..n);
        }
    }
    /// A number for what they have on, the same for the same clothes.
    pub fn outfit_key(&self) -> u64 {
        let mut k = 7u64;
        for g in &self.wear.items {
            if !self.wear.off.contains(&g.slot()) {
                k = crate::rng::splitmix(k ^ (g.def as u64) << 8 ^ (g.seed as u64) << 24);
            }
        }
        k ^ self.guise.as_ref().map_or(0, |g| g.id)
    }
    pub fn skill(&self, s: Skill) -> f32 {
        self.skills[s as usize]
    }
    pub fn practise(&mut self, s: Skill, hours: f32) {
        let k = &mut self.skills[s as usize];
        *k = (*k + 0.012 * hours * (1.05 - *k)).min(1.0);
    }
    /// 0 destitute .. 4 rich, from what they own; or what whoever owns them does.
    pub fn class(&self) -> u8 {
        if let Some(h) = self.house {
            return h;
        }
        // (a rifle does not make a rich man of a guard, however good it is. And this is asked all day long: near
        // enough will do)
        let goods: f32 = self.bag.iter().map(|s| match &s.piece { Some(p) => super::arms::rough_worth(p).min(60.0), None => s.value() * s.n as f32 }).sum();
        Person::purse(self.coins + goods * 0.3)
    }
    fn purse(w: f32) -> u8 {
        if w < 12.0 { 0 } else if w < 60.0 { 1 } else if w < 240.0 { 2 } else if w < 900.0 { 3 } else { 4 }
    }
    /// The same, as it was reckoned before anybody asked who had made their gun. Who keeps a cart at the kerb when the
    /// story opens goes by that: the same seed is to go on putting the same carts in the same streets.
    pub fn standing(&self) -> u8 {
        let goods: f32 = self.bag.iter().filter(|s| s.piece.is_none() && !matches!(s.def().kind, What::Ammo)).map(|s| s.value() * s.n as f32).sum();
        Person::purse(self.coins + (goods + self.lore.once) * 0.3)
    }
    pub fn look(&mut self, c: &Clock) -> PersonLook {
        let ph = self.pheno();
        let age = self.age(c);
        let term = self.expecting.map_or(0.0, |(due, _)| {
            let span = crate::time::DAY * c.month as f64 * 9.0;
            (1.0 - (due - c.t) / span).clamp(0.0, 1.0) as f32
        });
        let mut marks = self.body.marks();
        marks.extend(self.ink.iter().copied());
        let (mut pheno, mut hair) = ((*ph).clone(), self.hair.clone());
        if let Some(g) = &self.guise {
            // what the picture says of living things, the living parts take on
            pheno.skin = g.tone.unwrap_or(pheno.skin);
            pheno.form = if g.slim { crate::genome::BodyForm::Slim } else { crate::genome::BodyForm::Classic };
            hair.dye = g.hair.or(hair.dye);
        }
        let mut outfit = self.wear.clone();
        if self.droid.is_none() {
            // after the manner of their own people, whatever that has made of them; and with as much on them as they can afford
            let who = manner::Who { people: self.people(), male: self.male, age, is: &|t| self.has_tag(t) };
            (outfit.custom, outfit.means) = (who.people as u8, if age < 14.0 { 0 } else { [0, 1, 1, 2, 3][self.class().min(4) as usize] });
            (hair.beard, hair.dye) = (manner::beard(&hair, &who), manner::dye(&hair, &who));
            hair.style = manner::style(&hair, &pheno, &who);
        }
        PersonLook {
            pheno,
            cond: Condition { age, fat: self.fat, muscle: self.muscle, pregnant: term },
            hair,
            guise: self.guise.clone(),
            droid: self.droid.as_ref().map(|d| Arc::new(Figure::of(d, Cast::of(&self.genome), d.charge))),
            cuckoo: self.cuckoo.as_ref().and_then(|c| c.figure()),
            outfit,
            seed: self.genome.dev,
            makeup: self.makeup,
            marks,
            severed: self.severed(),
        }
    }
    /// Whose ways are theirs, to look at: those they grew up with; but whoever lives by robbing people looks like the tide left them, a hidden city has its own, and there are those in the
    /// fields and the woods whom nobody would take for townspeople.
    pub fn people(&self) -> Custom {
        if self.elder { return Custom::Elder; }
        let own = Custom::of(self.culture + 1);
        let odd = crate::rng::splitmix(self.genome.dev ^ 0x3A9) % 12;
        match self.role {
            Role::Raider => Custom::Salt,
            Role::Stock => Custom::Stock,
            Role::Hunter | Role::Gardener | Role::Herder | Role::Beekeeper | Role::Woodcutter | Role::Explorer | Role::Wanderer | Role::Apothecary if own == Custom::Hearth && odd < 6 => Custom::Wild,
            _ if own == Custom::Hearth && odd < 3 && (self.has_tag("dreamy") || self.has_tag("adventurous")) => Custom::Wild,
            _ => own,
        }
    }
    pub fn severed(&self) -> Vec<B> {
        use super::med::Part;
        let gone = |p: Part| self.body.lost >> p as u32 & 1 == 1 && self.body.grafted >> p as u32 & 1 == 0;
        let mut v = vec![];
        for chain in [[Part::UpArmR, Part::ForeArmR, Part::HandR], [Part::UpArmL, Part::ForeArmL, Part::HandL], [Part::ThighR, Part::ShinR, Part::FootR], [Part::ThighL, Part::ShinL, Part::FootL]] {
            if let Some(p) = chain.iter().find(|p| gone(**p)) {
                v.push(p.bone());
            }
        }
        v
    }
    /// Changes when the visible body has to be rebuilt.
    pub fn look_key(&self) -> u64 {
        if let Some(f) = self.cuckoo.as_ref().and_then(|c| c.figure()) { return f.key() ^ self.body.look_key() }
        let mut k = self.body.look_key() ^ self.genome.dev;
        for g in &self.wear.items {
            k = crate::rng::splitmix(k ^ g.def as u64 ^ (g.seed as u64) << 16 ^ (g.quality as u64) << 48 ^ ((g.blood * 4.0) as u64) << 52 ^ g.torn.iter().fold(g.torn.len() as u64, |k, m| k.rotate_left(9) ^ m.seed as u64) << 4);
        }
        k ^= self.guise.as_ref().map_or(0, |g| g.id);
        if self.droid.is_none() { k ^= crate::rng::splitmix(self.people() as u64 | (self.hair.style as u64) << 8 | (self.hair.beard as u64) << 16 | self.hair.dye.map_or(0, |d| (d.0 as u64) << 24 | (d.1 as u64) << 32 | (d.2 as u64) << 40)); }
        // (the lamps go yellow when there is not much left in it)
        k ^= self.droid.as_ref().map_or(0, |d| d.key() ^ ((d.charge < 0.16) as u64) << 17);
        k ^ (self.wear.off.len() as u64) << 8 ^ ((self.fat * 12.0) as u64) << 40 ^ self.hair.seed ^ (self.expecting.is_some() as u64) << 60
    }
    /// How comfortable they are about being seen as they are: 0 easy .. 1 mortified.
    pub fn modesty(&self) -> f32 {
        self.bare()
    }
    /// How much of them there is to see that is not meant to be seen, 0 .. 1 down to their underclothes. What an android
    /// has instead of a skin is bolted on, and there is nothing underneath it to be ashamed of.
    pub fn bare(&self) -> f32 {
        if self.made() { 0.0 } else { self.wear.exposure() }
    }
    /// How well they get about by themselves, 1 being whoever there is nothing wrong with: 0 not at all.
    pub fn own_gait(&self) -> f32 {
        self.droid.as_ref().map_or_else(|| self.body.gait(), |d| if d.moves() { d.able().speed * super::spark::hale(d, &self.body) } else { 0.0 })
    }
    /// And with whatever they have to lean on.
    pub fn gait(&self) -> f32 {
        let own = self.own_gait();
        // (whoever has a hand to lean on goes no slower than that, as long as there is a leg under them. Of the player it is known elsewhere what they hold)
        if own <= 0.0 || own > 0.75 || self.id == PLAYER || self.body.legs().into_iter().fold(0.0, f32::max) < 0.3 {
            return own;
        }
        self.helped(super::wrought::wares::Does::Lean).map_or(own, |h| own.max(h.much))
    }
}
