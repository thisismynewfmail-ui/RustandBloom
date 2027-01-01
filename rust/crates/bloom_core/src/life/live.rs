//! A person in the flesh: where they stand, what their hands are doing, what they mean
//! to do next.

use super::estate::Place;
use super::med::Part;
use super::person::Id;
use super::space::{Bulk, Touch, Way};
use super::wield::Wield;
use crate::anim::clip::Act;
use crate::anim::reel::Reel;
use crate::anim::Stance;
use crate::droid::Go;
use crate::mood::Mood;
use crate::rng::Rng;
use glam::Vec3;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;

/// One thing to do, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Go { to: Vec3, ok: f32, pace: Pace },
    /// take somebody by the hand, and along (`nest::tells`)
    Take { who: Id },
    /// come up to someone and stop at a civil distance
    Near { who: Id, gap: f32, pace: Pace },
    Face(Vec3),
    Sit { at: Vec3, yaw: f32, h: f32 },
    Lie { at: Vec3, yaw: f32, h: f32 },
    Up,
    Do { act: Act, secs: f32, at: Option<Vec3> },
    Hold { right: u16, left: u16 },
    /// talk with someone until it is talked out
    Talk { who: Id, turns: u8 },
    /// ask for something over a counter
    Order { of: Id, what: u16 },
    Wait(f32),
    /// what the errand was for, until its time is up
    Stay(Stay),
    Lock { cell: (i32, i32, i32), shut: bool },
    /// fall in with whoever is about, if there is anybody one would care to
    Mingle { turns: u8 },
    /// give somebody the news one has come with: the watch, a parent
    Tell,
    /// or into a handset, where there is one
    Call,
    /// or to everybody, with a bell
    Toll,
    /// try a door that will not open, and take it well or badly
    Vain { door: Vec3 },
    /// something that was seen lying about: is it still there?
    Fetch { item: u16, at: Vec3 },
    /// a weapon that is lying there: pick it up, and see what it is
    Arm { thing: u32 },
    /// or off somebody who is past needing it
    Strip { who: Id },
    /// turn over what one has in one's hand for a while
    Admire { secs: f32 },
    /// at a counter, about a weapon
    Haggle { lot: (u16, u16) },
    /// hold one out over it, or have the one that is theirs now in both hands
    Try { piece: super::item::Piece, load: u16, theirs: bool },
    /// round behind a beast with a stick, and on
    Goad { id: Id, slot: usize },
    /// get somebody out of wherever they are shut in
    Rescue { who: Id },
    /// do something with somebody who is only a head: pick them up, take them somewhere (`berth`)
    Bear { who: Id, what: super::berth::Bear },
    /// what is felt, done with the whole body
    Show { act: Act, stance: Stance, secs: f32 },
    /// use a thing that stands here, as one uses such things (`pastime`)
    Handle { id: u32, kind: u16, at: Vec3, yaw: f32 },
    /// pick one up, and keep it in the hand
    Grab { id: u32, kind: u16, at: Vec3 },
    /// into the driver's seat of whatever one is standing beside
    Board(u32),
    /// and off, to the kerb nearest to where the errand is
    Drive(u32),
    // ---- a shop that shuts (`hours`)
    /// see out whoever is still in there
    Usher { lot: Place },
    /// light its lamps, or put them out
    Lamps { lot: Place, on: bool },
    /// turn the board by the door
    Sign { lot: Place, open: bool },
    /// turn the key in it
    Key { lot: Place, shut: bool },
    /// put a hand to a door to see whether it is locked
    Rattle { cell: (i32, i32, i32), lot: Place },
    // ---- nights (`nights`)
    /// wait outside until there is room
    Line { lot: Place },
    /// see somebody to their door
    Along { who: Id, lot: Place },
    /// what drink does in the end
    Sick,
    // ---- what one has on (`attire`)
    /// get into something else
    Dress { garb: super::attire::Garb },
    /// ask somebody for the coat off their back
    Borrow { from: Id },
    /// and give it, asked or not
    Lend { to: Id },
    // ---- what somebody is for (`duty`)
    /// run a lead to somebody who has stopped, and wait until they come on
    Lead { who: Id },
    /// a blow, for what is one's own and has to put up with it
    Cuff { who: Id },
    /// one small job that somebody has pointed at (`Live::chore`), and then that is all
    See,
    /// tell one of those who were made what to do, or put a hand to its switch; or say to somebody what one was given to say (`sayso`)
    Tells { who: Id, what: super::sayso::Order },
    // ---- what has come off somebody (`spark`)
    /// one's own arm is lying there: go and get it
    Regain { thing: u32 },
    /// and put it on
    Refit { leg: bool },
    // ---- whose it is (`whose`)
    /// up to whoever has one of theirs and has no business with it: that is mine. (`part`: they have only a piece of it)
    Claim { it: Id, of: Id, part: bool },
    // ---- before something that runs on a head (`doing`)
    /// have it do that, and wait until it has: the way somewhere, who is in, whoever is in there woken
    Ask { prop: u32, at: Vec3, what: &'static str, of: Vec3 },
    /// at the till, with a coin in the hand
    Pay { prop: u32, at: Vec3, price: f32 },
}
impl Step {
    /// Is it something nobody leaves off halfway, for a chat or because the hour has struck?
    pub fn firm(&self) -> bool {
        matches!(self, Step::Usher { .. } | Step::Lamps { .. } | Step::Sign { .. } | Step::Key { .. } | Step::Rattle { .. } | Step::Sick | Step::Dress { .. } | Step::Borrow { .. } | Step::Lend { .. } | Step::Along { .. } | Step::Lead { .. } | Step::Cuff { .. } | Step::See | Step::Tells { .. } | Step::Bear { .. } | Step::Regain { .. } | Step::Refit { .. } | Step::Claim { .. } | Step::Ask { .. } | Step::Pay { .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Pace { #[default] Walk, Stroll, Brisk, Run, Sneak }
impl Pace {
    pub fn speed(self) -> f32 {
        match self { Pace::Walk => 1.38, Pace::Stroll => 0.95, Pace::Brisk => 1.9, Pace::Run => 4.6, Pace::Sneak => 0.75 }
    }
}

/// How the time is spent once there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stay { Bed, Bench, Serve, Seat, Mill, Field, Patrol, Pray, Dance, Watch, Study, Teach, Play, Hide, Build, Beg, Mourn, Still, /** by oneself */ Alone, /** with a guitar, for whoever stops */ Busk, /** in front of the house, glass in hand */ Outside, /** one small job after another (`chores`) */ Tend, /** with a lead in one's side */ Charge, /** whatever one of those who live in a nest is about (`nest::duty`) */ Duty }

/// Whatever has hold of someone's attention.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Focus {
    pub at: Vec3,
    pub who: Id,
    pub pull: f32,
    pub until: f32,
}

/// Someone noticed, and how sure one is of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub id: Id,
    pub at: Vec3,
    /// 0 a flicker .. 1 certain
    pub sure: f32,
    /// clarity of the last look
    pub clear: f32,
    pub t: f32,
}

/// Feeling that arrives through the skin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Felt {
    pub part: Part,
    pub by: Id,
    pub force: f32,
    pub t: f32,
    pub kind: Feel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feel { Bump, Pat, Grab, Blow, Current, Heat, /** somebody who stays pressed up against them (`touch`) */ Rub, /** something on their skin that moves, and is no hand (`nest`) */ Crawl }

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub to: Id,
    pub t: f32,
    pub secs: f32,
    pub loud: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    pub with: Id,
    pub lead: bool,
    pub left: u8,
    pub next: f32,
    pub mine: bool,
    pub last: Option<super::talk::Topic>,
    pub secs: f32,
    /// one of them has said where something is to be found
    pub told: bool,
}

/// The body overruling the plan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum React {
    #[default]
    None,
    Startle { t: f32 },
    Gawk { at: Vec3, who: Id, t: f32 },
    Flee { from: Vec3, t: f32 },
    Cower { t: f32 },
    Yield { to: Id, t: f32 },
    Fight { foe: Id, t: f32 },
    Arrest { who: Id, t: f32 },
    Help { who: Id, t: f32 },
    /// knocked down or out
    Down { t: f32 },
    /// somebody is speaking to them: stand still and listen
    Held { by: Id },
    Follow { who: Id },
    /// in front of somebody, and between them and somebody else (`spark`)
    Shield { who: Id, from: Id, t: f32 },
}
impl React {
    pub fn is_none(&self) -> bool {
        *self == React::None
    }
    pub fn urgent(&self) -> bool {
        matches!(self, React::Flee { .. } | React::Cower { .. } | React::Fight { .. } | React::Yield { .. } | React::Down { .. } | React::Arrest { .. } | React::Shield { .. })
    }
}

pub struct Live {
    pub id: Id,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub stance: Stance,
    pub act: Act,
    pub rate: f32,
    pub tgt: Option<Vec3>,
    pub seat: f32,
    /// item ids in the hands: left, right
    pub hold: [u16; 2],
    pub bulk: Bulk,
    pub tall: f32,
    /// and where on them their eyes are
    pub level: Level,
    pub touch: Touch,
    pub anchored: bool,
    /// which way the seat faces, for turning back to
    pub bearing: f32,
    // ---- going somewhere
    pub way: Vec<Way>,
    pub wi: usize,
    pub goal: Option<Vec3>,
    pub far: VecDeque<Vec3>,
    pub stuck: f32,
    pub tries: u8,
    /// how long they have been waiting their turn for the place they want
    pub queue: f32,
    /// until when they are clambering over the furniture
    pub over: f32,
    /// when they last pulled themselves up something, stage seconds
    pub clung: f32,
    pub was: Vec3,
    pub dare: f32,
    /// where they last stood and asked for a way that did not exist, to where, and until
    /// when it is not worth asking again
    pub vain: Option<(Vec3, Vec3, f32)>,
    /// how high they will climb to get out of wherever they are
    pub haul: f32,
    pub doors: Vec<((i32, i32, i32), f32)>,
    // ---- meaning to
    pub plan: VecDeque<Step>,
    pub t: f32,
    pub sub: f32,
    pub arrived: bool,
    pub idle: f32,
    // ---- noticing
    pub seen: Vec<Seen>,
    pub felt: Vec<Felt>,
    pub focus: Focus,
    pub gaze: Vec3,
    /// where the head points relative to the body, radians
    pub head: f32,
    pub heat: Mood,
    pub react: React,
    pub met: FxHashMap<Id, f64>,
    /// what the eyes rest on, when it is neither a person nor an animal
    pub spotted: Option<super::findings::Spotted>,
    /// what they are digging at, or felling; and when to look for something again, having found nothing
    pub face: Option<super::digging::Face>,
    pub face_due: f32,
    /// there is work here, only not for them just now
    pub face_wait: bool,
    // ---- speaking
    pub say: Option<Line>,
    pub chat: Option<Chat>,
    /// somebody is speaking to them, or they to somebody, and one of the two has to find the words first: whom, and until when (`llm::agent::speech`)
    pub listens: Option<(Id, f32)>,
    pub busy_with_you: bool,
    // ---- fighting
    pub cool: f32,
    pub aim: f32,
    pub drawn: bool,
    pub load: u32,
    pub blood_t: f32,
    pub lit: f32,
    pub look_key: u64,
    pub rng: Rng,
    /// ropes and cuffs
    pub bound: Bound,
    pub air_t: f32,
    /// set like a figure in a window, with nobody home
    pub posed: bool,
    /// the block a builder has in hand
    pub job: Option<super::build::Job>,
    // ---- knowing where one is (`aware`)
    pub scene: super::aware::Scene,
    pub ploy: super::aware::Ploy,
    pub ploy_t: f32,
    /// seconds somebody has been looking at them
    pub eyed: f32,
    /// who has been walking behind them, and for how long
    pub tail: (Id, f32),
    /// the wall they are breaking somebody out through
    pub breach: Option<super::aware::Weak>,
    /// being led out of somewhere, seconds more
    pub led_out: f32,
    // ---- company (`presence`)
    /// somebody standing nearer than they like
    pub elbow: Option<Vec3>,
    /// whoever is up against them, and for how long, seconds (`touch`)
    pub against: (Id, f32),
    /// how far it is to whatever is right in front of their face, metres, as far as that matters: whoever goes bent double has it a good way ahead of their feet
    pub fore: f32,
    /// when they were last drawing themselves up into a hole that is lower than they are: head down, and knees up
    pub tucked: f32,
    /// how far below the edge that holds them up they have their feet, metres (nought, or less than that): on a stair, beside a kerb (`stage::sunk`)
    pub sunk: f32,
    /// game hours since they saw a face
    pub alone: f32,
    pub call_t: f32,
    // ---- everything else
    /// game hours of the present errand already lived through on the stage
    pub lived: f32,
    /// not to be asked again before then whether something is urgent
    pub pressed: f32,
    /// seconds of not knowing which way is up
    pub dizzy: f32,
    /// pulled off their feet, seconds more
    pub stumble: f32,
    /// when something they feel may next get the better of them
    pub show_t: f32,
    /// what they last took up to pass the time, and before that
    pub whim: [u16; 2],
    // ---- wheels (`drive`)
    /// sitting in something: which, and in which seat
    pub ride: Option<(u32, u8)>,
    /// jumping out of the way: how fast, from when, and until when
    pub leap: Option<(Vec3, f32, f32)>,
    /// when they will next look out for whatever is coming
    pub leap_t: f32,
    // ---- hours (`hours`)
    /// when whoever keeps a shop will next look at the clock
    pub clock_t: f32,
    /// doors one of the watch has had a hand to lately
    pub tried_doors: Vec<(Place, f32)>,
    // ---- clothes (`attire`)
    pub dress: super::attire::Dress,
    /// whose clothes they have already made up their mind about, and when; `true` for whoever they asked for a coat
    pub gaped: Vec<(Id, f32, bool)>,
    // ---- a weapon (`wield`), and what it is like to be at the other end of one
    pub wield: Wield,
    /// the latest blow, as the body has it
    pub reel: Option<Reel>,
    /// seconds more in which nothing can be done
    pub daze: f32,
    /// and on one knee
    pub knee: f32,
    /// how many more before they let go of the trigger
    pub burst: u8,
    /// until it is thought about again whether this is the right weapon
    pub mull: f32,
    /// not knowing what one has in one's hands: seconds until something is tried, less than nothing while it is being
    /// looked at; over 1 it has been given up as anything but a stick
    pub fumble: f32,
    /// how often they have shown it instead of using it
    pub warned: u8,
    /// seconds since there was any call for it
    pub calm: f32,
    /// who has a weapon pointed at them, and for how long
    pub under: (Id, f32),
    /// when they will next make anything of somebody's weapon
    pub minds_t: f32,
    /// something that is still going on in the limb it was done to: how long before they say so
    pub ache_t: f32,
    // ---- a body that was put together (`made`), as it stands: everybody else has two legs and two hands
    /// on what it gets about
    pub go: Go,
    /// how many hands there are to do anything with
    pub hands: u8,
    /// how fast it goes, against anybody's 1
    pub quick: f32,
    /// it goes nowhere by itself: it is off, or in somebody's hands, or in a socket, or there is nothing to go on
    pub put: bool,
    /// and how it lies there, if it is only a head, or a head on a trunk: the space of its head (the end of the neck at
    /// nought, metres) in the world
    pub lie: Option<glam::Affine3A>,
    /// what there is to it, for whoever lies there like that: how heavy, how round, and where it is off to (`berth`)
    pub lay: Option<Box<super::berth::Lay>>,
    /// the small job they have in hand, or had when somebody spoke to them (`chores`)
    pub chore: Option<super::chores::Chore>,
    /// and whatever else there is on the mind of somebody who has work to be at (`duty`)
    pub tend: super::chores::Tend,
    /// what they have on their mind of what is done to those who were made, whoever they are (`spark`)
    pub spark: super::spark::Jolt,
    /// and what the sight of one of those does to whoever was born (`beheld`)
    pub eyes: super::beheld::Eyes,
    /// something has hold of them that is stronger than they are, and what they make of it (`fast`)
    pub fast: Option<Box<super::fast::Fast>>,
}

/// How someone is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Bound { #[default] Free, Cuffed, Tied, Hung, /** on a collar and chain */ Led, /** by a thing that does not get tired (`fast`) */ Fast }

/// How high somebody's eyes are, whatever they are doing: shares of how tall they stand. Over whatever they are on: their feet, a seat, the floor, their knees, bent double, all fours. And how far under them the neck is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub stand: f32,
    pub sit: f32,
    pub floor: f32,
    pub kneel: f32,
    pub crouch: f32,
    pub crawl: f32,
    pub neck: f32,
    /// the same over what they lie on, on their back or where they fell, and on one side: metres
    pub lie: f32,
    pub side: f32,
    /// and how far ahead of the middle of them their eyes are, shares again: on their feet, seated, bent double, on all fours, and lying (that is behind them)
    pub ahead: [f32; 5],
    /// how far to either side of the middle of them they put their feet down
    pub apart: f32,
}
impl Default for Level {
    /// Of whoever was put together, as they are all cast.
    fn default() -> Level {
        Level { stand: 0.925, sit: 0.44, floor: 0.44, kneel: 0.68, crouch: 0.70, crawl: 0.42, neck: 0.13, lie: 0.2, side: 0.2, ahead: [0.0; 5], apart: 0.05 }
    }
}
impl Level {
    /// Of somebody who was born: a child looks out of a larger head than its mother, and lower down in it. (Where the body goes with each of those is a matter of `anim`; there is a test that they agree.)
    pub fn of(s: &crate::body::shape::Shape) -> Level {
        if s.born.is_none() { return Level::default(); }
        let (h, e) = (s.h, s.outlook());
        let (up, over) = ((e - s.hip) / h, (h - e + s.born.as_ref().map_or(0.0, |b| b.crest)) / h);
        Level {
            stand: e / h - 0.012, sit: up + 0.042, floor: up + 0.046, kneel: up + (s.hip - s.knee) / h + 0.024,
            crouch: (super::space::stoop(h / 32.0) * 32.0 / h - 1.0 / h - over - 0.024).max(0.465), crawl: (crate::anim::CREEP * 32.0 / h - over - 0.018).min(0.37), neck: (e - s.chin) / h + 0.012,
            lie: 0.214 * h / 32.0, side: 0.15 * h / 32.0, ahead: [s.head_d * 0.5 / h + 0.012, s.head_d * 0.5 / h - 0.03, 0.29, 0.31, -0.115],
            apart: (s.leg(1.0, 24.0).cx.max(-s.leg(-1.0, 24.0).cx) + 0.2) / h,
        }
    }
}

impl Live {
    pub fn new(id: Id, pos: Vec3, yaw: f32, tall: f32, seed: u64) -> Live {
        Live {
            id,
            pos,
            vel: Vec3::ZERO,
            yaw,
            stance: Stance::Stand,
            act: Act::None,
            rate: 1.0,
            tgt: None,
            seat: 0.0,
            hold: [0; 2],
            bulk: Bulk { r: 0.20, h: tall },
            tall,
            level: Level::default(),
            touch: Touch::default(),
            anchored: false,
            bearing: 0.0,
            way: vec![],
            wi: 0,
            goal: None,
            far: VecDeque::new(),
            stuck: 0.0,
            tries: 0,
            queue: 0.0,
            over: 0.0,
            clung: 0.0,
            was: pos,
            dare: 0.0,
            haul: 1.15,
            vain: None,
            doors: vec![],
            plan: VecDeque::new(),
            t: 0.0,
            sub: 0.0,
            arrived: false,
            idle: 0.0,
            seen: vec![],
            felt: vec![],
            focus: Focus::default(),
            gaze: pos + dir_of(yaw) * 4.0 + Vec3::Y * tall * 0.93,
            head: 0.0,
            heat: Mood::default(),
            react: React::None,
            met: FxHashMap::default(),
            spotted: None,
            face: None,
            face_due: 0.0,
            face_wait: false,
            say: None,
            chat: None,
            listens: None,
            busy_with_you: false,
            cool: 0.0,
            aim: 0.0,
            drawn: false,
            load: 0,
            blood_t: 0.0,
            lit: 1.0,
            look_key: 0,
            rng: Rng::new(seed ^ (id as u64) << 20),
            bound: Bound::Free,
            air_t: 0.0,
            posed: false,
            job: None,
            // (until they have looked round, nobody takes themselves for a prisoner)
            scene: super::aware::Scene { free: true, ..Default::default() },
            ploy: Default::default(),
            ploy_t: 0.0,
            eyed: 0.0,
            tail: (0, 0.0),
            breach: None,
            led_out: 0.0,
            elbow: None,
            against: (0, 0.0),
            fore: 0.19,
            tucked: -9.0,
            sunk: 0.0,
            alone: 0.0,
            call_t: 6.0,
            lived: 0.0,
            pressed: 0.0,
            dizzy: 0.0,
            stumble: 0.0,
            show_t: 6.0,
            whim: [u16::MAX; 2],
            ride: None,
            leap: None,
            leap_t: 0.0,
            clock_t: 0.0,
            tried_doors: vec![],
            dress: Default::default(),
            gaped: vec![],
            wield: Wield::default(),
            reel: None,
            daze: 0.0,
            knee: 0.0,
            burst: 0,
            mull: 0.0,
            fumble: 0.0,
            warned: 0,
            calm: 0.0,
            under: (0, 0.0),
            minds_t: 0.0,
            ache_t: 0.0,
            go: Go::Walk,
            hands: 2,
            quick: 1.0,
            put: false,
            lie: None,
            lay: None,
            chore: None,
            tend: Default::default(),
            spark: Default::default(),
            eyes: Default::default(),
            fast: None,
        }
    }
    /// How much lower they stand than that says where they are.
    pub fn low(&self) -> f32 {
        if matches!(self.stance, Stance::Stand | Stance::Crouch) && !self.anchored { self.sunk } else { 0.0 }
    }
    pub fn eye(&self) -> Vec3 {
        if let Some(l) = &self.lay {
            // (wherever the face has got to)
            return l.eye();
        }
        let l = &self.level;
        let h = match self.stance {
            Stance::Sit => self.seat + self.tall * l.sit,
            Stance::Floor => self.tall * l.floor,
            Stance::Kneel => self.tall * l.kneel,
            Stance::Lie | Stance::Down => self.seat + l.lie,
            Stance::Side => self.seat + l.side,
            Stance::Crouch => self.tall * l.crouch,
            Stance::Crawl => self.tall * l.crawl,
            Stance::Swim => 0.1,
            _ => self.tall * l.stand,
        };
        let ahead = self.tall * match self.stance {
            Stance::Sit | Stance::Floor => l.ahead[1], Stance::Crouch => l.ahead[2], Stance::Crawl => l.ahead[3], Stance::Lie | Stance::Side | Stance::Down => l.ahead[4],
            Stance::Swim => 0.0, _ => l.ahead[0],
        };
        // (a face does not go through the wall in front of it)
        self.pos + Vec3::Y * (h + self.low()) + dir_of(self.yaw) * ahead.min(self.fore)
    }
    /// Which way the eyes point.
    pub fn look(&self) -> Vec3 {
        (self.gaze - self.eye()).normalize_or(dir_of(self.yaw + self.head))
    }
    /// Forget the way there, not the reason for going.
    pub fn halt(&mut self) {
        self.way.clear();
        self.wi = 0;
        self.goal = None;
        self.far.clear();
        self.stuck = 0.0;
        self.tries = 0;
    }
    pub fn play(&mut self, act: Act, secs: f32) {
        self.plan.push_front(Step::Do { act, secs, at: None });
    }
    pub fn feel(&mut self, n: &str, v: f32) {
        self.heat.add(n, v);
    }
}

/// Unit vector for a yaw: forward is -Z at zero.
pub fn dir_of(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}
pub fn yaw_of(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}
/// How far round one turns on a chair, either way.
pub const SWIVEL: f32 = 0.95;

pub fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a + t * 0.5).rem_euclid(t) - t * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Animator, Drive, Style};
    use crate::body::shape::{Condition, Shape};
    use crate::genome::{Genome, Pheno, Population, HUMAN};
    use crate::rng::Rng;

    fn flat(_: f32, _: f32, _: f32) -> (f32, Vec3) {
        (0.0, Vec3::Y)
    }
    /// What somebody sees is seen from where one sees their eyes: whoever it is, and whatever they are doing. (The one is worked out by whoever thinks for them, twenty times a second, and the
    /// other by whoever draws them.)
    #[test]
    fn their_eyes_are_where_they_look_out_of() {
        let mut bad = vec![];
        for (n, (male, age)) in [(false, 27.0f32), (true, 27.0), (false, 48.0), (true, 78.0), (true, 9.0), (false, 5.0), (true, 15.0), (false, 16.0)].into_iter().enumerate() {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(40 + n as u64)));
            let s = Shape::new(&p, &Condition::natural(&p, age));
            let tall = s.h / 32.0;
            for (what, stance, speed, seat) in [("standing", Stance::Stand, 0.0, 0.0), ("walking", Stance::Stand, 1.3, 0.0), ("sitting", Stance::Sit, 0.0, 0.45), ("on the floor", Stance::Floor, 0.0, 0.0), ("kneeling", Stance::Kneel, 0.0, 0.0),
                ("bent double", Stance::Crouch, 0.6, 0.0), ("on all fours", Stance::Crawl, 0.42, 0.0), ("in bed", Stance::Lie, 0.0, 0.5), ("on one side", Stance::Side, 0.0, 0.5), ("fallen", Stance::Down, 0.0, 0.0)] {
                let mut a = Animator::new(s.clone(), Style::of(male, 0.5, 0.5, 0.5), true, 3);
                let mut l = Live::new(7, Vec3::ZERO, 0.0, tall, 1);
                (l.level, l.stance, l.seat, l.fore) = (Level::of(&s), stance, seat, 2.0);
                let (mut sum, mut k) = (Vec3::ZERO, 0.0);
                for f in 0..240 {
                    l.vel = Vec3::new(0.0, 0.0, -speed);
                    l.pos += l.vel / 60.0;
                    a.update(1.0 / 60.0, &Drive { pos: l.pos, vel: l.vel, stance, seat, gaze: Some(l.pos + Vec3::new(0.0, 1.1, -5.0)), ..Drive::still(&flat) });
                    if f > 140 { sum += a.eye_pos() / 32.0; k += 1.0; }
                }
                let (drawn, thought) = (sum / k, l.eye() - l.pos);
                if (drawn.y - thought.y).abs() > 0.09 || (drawn.z - thought.z).abs() > 0.16 { bad.push(format!("{what}, {} of {age}, {tall:.2} m: drawn {:.2} up and {:.2} ahead, and looking from {:.2} and {:.2} ({:.3} of them)", if male { "a man" } else { "a woman" }, drawn.y, -drawn.z, thought.y, -thought.z, (drawn.y - seat) / tall)); }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }
}
