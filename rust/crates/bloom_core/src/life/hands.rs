//! What the player's hands can do: point, take, use, break, build, make, trade.

use super::folk;
use super::item::{self, *};
use super::live::*;
use super::med::Part;
use super::person::{Id, *};
use super::space::{self, Solid};
use super::stage::*;
use crate::anim::clip::Act;
use super::tidings::Tone;
use crate::world::block::{self, *};
use crate::world::chunk::Reader;
use crate::world::props::{self, p, Prop, Use};
use bloom_arms::dice::Dice;
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Slots across the belt; the rest of the bag comes after them.
pub const BELT: usize = 9;
pub const BAG: usize = 36;

/// Whatever the crosshair rests on.
#[derive(Clone, Debug, PartialEq)]
pub enum Aim {
    None,
    Block { cell: (i32, i32, i32), next: (i32, i32, i32), state: State, at: Vec3, normal: Vec3, dist: f32 },
    Prop { prop: Box<Prop>, at: Vec3, dist: f32 },
    Person { id: Id, at: Vec3, dist: f32, h: f32, side: f32 },
    Thing { id: u32, dist: f32 },
    Beast { id: Id, at: Vec3, dist: f32 },
    Wheels { id: u32, side: super::drive::Side, at: Vec3, dist: f32 },
    /// something in a nest that is no furniture and nobody (`nest::touch`), and how much room it takes up
    Nest { what: super::nest::touch::Handle, at: Vec3, dist: f32, lo: Vec3, hi: Vec3 },
}

/// Something lying about, small enough to fall.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Thing {
    pub id: u32,
    pub stack: Stack,
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub rest: bool,
    /// which way it came to lie, for what is long enough to lie one way or another
    #[serde(default)]
    pub yaw: f32,
    /// and a part of somebody, exactly how: its turn, and how high the middle of it is over the spot (`berth`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<(Quat, f32)>,
    /// how fast it is turning, and for how long it has hardly moved
    #[serde(skip)]
    pub spin: Vec3,
    #[serde(skip)]
    pub still: f32,
}
impl Thing {
    /// A weapon lies on its flattest side, as long as it is: from its own metres to the world's, and the box it fills
    /// in its own. Nothing, for whatever is only a handful of something.
    pub fn lies(&self) -> Option<(Affine3A, Vec3, Vec3)> {
        let part = self.stack.lump.as_ref();
        let (lo, hi) = match part {
            Some(l) => l.bulk(),
            None => {
                class_of(self.stack.id)?;
                let f = self.stack.arms()?.frame();
                (f.lo / 48.0, f.hi / 48.0)
            }
        };
        // (whatever has no parts to it has no size either: a lump, then)
        let (lo, hi) = if (hi - lo).min_element() > 0.0 && (hi - lo).max_element() < 5.0 { (lo, hi) } else { (Vec3::splat(-0.05), Vec3::splat(0.05)) };
        let size = hi - lo;
        if let (Some((turn, up)), true) = (self.turn, part.is_some()) {
            let mid = self.pos + Vec3::Y * up;
            return Some((Affine3A::from_rotation_translation(turn, mid - turn * ((lo + hi) * 0.5)), lo, hi));
        }
        const QUARTER: f32 = std::f32::consts::FRAC_PI_2;
        // (a head is set down on its neck, by anybody)
        let down = if part.is_some_and(|l| l.limb.seat == crate::droid::Seat::Head) { Quat::IDENTITY } else if size.x <= size.y && size.x <= size.z { Quat::from_rotation_z(QUARTER) } else if size.z < size.y { Quat::from_rotation_x(QUARTER) } else { Quat::IDENTITY };
        // its middle over the spot, and the lowest of it on the ground
        let mid = down * ((lo + hi) * 0.5);
        let half = (down * (size * 0.5)).abs();
        let off = Vec3::new(-mid.x, half.y - mid.y + 0.004, -mid.z);
        let turn = Quat::from_rotation_y(self.yaw);
        Some((Affine3A::from_rotation_translation(turn * down, self.pos + turn * off), lo, hi))
    }
    /// Turned until neither end of it is in a wall, if there is any way of turning it that does that.
    fn fit(&mut self, r: &mut Reader) {
        let Some((at, lo, hi)) = self.lies() else { return };
        let size = hi - lo;
        let long = if size.x >= size.y && size.x >= size.z { Vec3::X } else if size.y >= size.z { Vec3::Y } else { Vec3::Z };
        let (d, half, mid) = (at.transform_vector3(long), size.max_element() * 0.5, self.pos + Vec3::Y * 0.1);
        // (it has a breadth as well: its greatest size and the next lie on the ground)
        let broad = (size.element_sum() - size.max_element() - size.min_element()) * 0.4;
        let mut best = (-1.0, self.yaw);
        for k in 0..8 {
            let by = ((k + 1) / 2) as f32 * if k % 2 == 0 { 1.0 } else { -1.0 } * std::f32::consts::PI / 8.0;
            let v = Quat::from_rotation_y(by) * d;
            let side = v.cross(Vec3::Y) * broad;
            let mut room = |v: Vec3| [side, -side].map(|o| space::cast(r, mid + o, v, half, false).map_or(half, |h| h.dist)).into_iter().fold(half, f32::min);
            let free = room(v).min(room(-v));
            if free > best.0 + 0.02 {
                best = (free, self.yaw + by);
            }
            if free > half - 0.01 {
                break;
            }
        }
        self.yaw = best.1;
    }
    /// How many seconds it lies there before the weather has it. A good weapon is not litter: sooner or later
    /// somebody comes by who wants it.
    fn lasts(&self) -> f32 {
        match self.stack.piece {
            // (nothing in the weather has any use for it; and what has a number on it was somebody, or has somebody in it)
            _ if self.stack.lump.is_some() || self.stack.no() != 0 => f32::INFINITY,
            Some(p) if p.grade >= 3 || p.story != 0 => f32::INFINITY,
            Some(_) => 5400.0,
            None => 1800.0,
        }
    }
}

/// Anywhere items can be kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Box_ { Me, Lot(u16, u16), Chest(i32, i32, i32), Person(Id), Room(u32), /** the back of a cart */ Cart(u32) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Verb { Talk, Trade, Search, Tend, Free, Sit, Sleep, Eat, Drink, Read, Play, Wash, Relieve, Cook, Open, Close, Knock, Pick, Store, Switch, Take, Craft, Groom, Look, Harvest, Bind, Shove, Comfort, Steal, Pet, Feed, Gather, Use, Pull, Raise, Lower, Cross,
    // what is done with furniture and goods (`handle`)
    SwitchOn, SwitchOff, Kindle, Douse, Warm, Clear, Wipe, Rinse, Serve, Call, Buy, Bank, Write, Hide, Wear, Dress, Throw, Rummage, Post, Collect, Rock, Kick, Right, Hook, Unhook, Push, Turn, Fill, Tip, Brew,
    Work, Train, Study, Tell, Weigh, Paint, Hang, Water, Pray, Smoke, Smell, Breathe, Keep, Ring, Dose, Listen,
    // carts, bicycles and boats (`drive`)
    Mount, Shafts, Haul, Back, Mend, Launch, Harness, Strip,
    /// the coat off somebody's back
    Coat,
    // somebody who is only a head, or a part of somebody (`berth`)
    Down, In, Out, On,
    // where androids are made and unmade: what a thing there opens (`bidding::opens`)
    Bench, Choose, Sift,
    /// whoever one has with one, and has the papers for, sees to it (`duty`)
    Send,
    /// something to stop a hole with, a length of wire, an oil can: what can be done on the spot for somebody who was made (`spark`)
    Patch,
    // what only somebody can do who is in it (`doing`): show one the way, print a page, start when one taps on the glass
    Way, Print, Tap,
    /// the desk of a machine in a scrap works, that somebody else has the levers of (`mill::own_hands`)
    Levers,
    /// a frame that goes by with nobody in it, and takes along whoever does (`mill::touch`)
    Cling,
    // a display stand (`stand`): its dials, whoever one has with one into it, and whoever is in it out of it
    Adjust, Exhibit, LetDown,
    // in a nest (`nest::touch`): a machine, a cage from outside and from inside, somebody who is a door, somebody who is held
    Stop, Start, Catch, Reach, Ask, Force, Undo, Cut,
    /// somebody who may not be who he says he is: at his face, and then with one's hand (`nest::tells`)
    Watch, Unmask }
impl Verb {
    pub fn text(self) -> &'static str {
        match self {
            Verb::Talk => "Talk", Verb::Trade => "Trade", Verb::Search => "Search", Verb::Tend => "Tend wounds", Verb::Free => "Set free", Verb::Sit => "Sit", Verb::Sleep => "Sleep",
            Verb::Eat => "Eat", Verb::Drink => "Drink", Verb::Read => "Read", Verb::Play => "Play", Verb::Wash => "Wash", Verb::Relieve => "Use", Verb::Cook => "Cook", Verb::Open => "Open",
            Verb::Close => "Close", Verb::Knock => "Knock", Verb::Pick => "Pick the lock", Verb::Store => "Look inside", Verb::Switch => "Switch", Verb::Take => "Pick up", Verb::Craft => "Work at",
            Verb::Groom => "Look in the mirror", Verb::Look => "Look closely", Verb::Harvest => "Harvest", Verb::Bind => "Bind", Verb::Shove => "Shove", Verb::Comfort => "Put a hand on their shoulder",
            Verb::Steal => "Steal", Verb::Pet => "Pet", Verb::Feed => "Feed", Verb::Gather => "Milk, shear or skin", Verb::Use => "Use",
            Verb::Pull => "Pull the lever", Verb::Raise => "Raise the gate", Verb::Lower => "Let the gate down", Verb::Cross => "Cross with pollen",
            Verb::SwitchOn => "Switch on", Verb::SwitchOff => "Switch off", Verb::Kindle => "Light it", Verb::Douse => "Put it out", Verb::Warm => "Warm yourself", Verb::Clear => "Clear away", Verb::Wipe => "Wipe it down",
            Verb::Rinse => "Wash up", Verb::Serve => "Put food on it", Verb::Call => "Make a call", Verb::Buy => "Put money in", Verb::Bank => "Put your palm on it", Verb::Write => "Write", Verb::Hide => "Hide in it",
            Verb::Wear => "Try it on", Verb::Dress => "Dress it", Verb::Throw => "Throw it away", Verb::Rummage => "Go through it", Verb::Post => "Post a letter", Verb::Collect => "Look for letters", Verb::Rock => "Rock it",
            Verb::Kick => "Kick it", Verb::Right => "Stand it up", Verb::Hook => "Fasten", Verb::Unhook => "Undo", Verb::Push => "Push it down", Verb::Turn => "Turn the valve", Verb::Fill => "Fill it", Verb::Tip => "Tip it out",
            Verb::Brew => "Put it on to boil", Verb::Work => "Set to", Verb::Train => "Train", Verb::Study => "Look through it", Verb::Tell => "Read it", Verb::Weigh => "Weigh", Verb::Paint => "Paint", Verb::Hang => "See to the washing",
            Verb::Water => "Water what grows here", Verb::Pray => "Pray", Verb::Smoke => "Smoke", Verb::Smell => "Breathe it in", Verb::Breathe => "Put your face to it", Verb::Keep => "Keep it company", Verb::Ring => "Ring",
            Verb::Dose => "Take the cure", Verb::Listen => "Listen",
            Verb::Mount => "Get on", Verb::Shafts => "Take the shafts", Verb::Haul => "Drag them down", Verb::Back => "Look in the back", Verb::Mend => "Mend it", Verb::Launch => "Push it off",
            Verb::Coat => "Take their coat",
            Verb::Harness => "Harness", Verb::Strip => "Take it apart",
            Verb::Down => "Put down", Verb::In => "Put in", Verb::Out => "Take out", Verb::On => "Put it on",
            Verb::Bench => "See what can be mended", Verb::Choose => "See who is for sale", Verb::Sift => "See what there is", Verb::Send => "Have it seen to",
            Verb::Patch => "Stop the leaks",
            Verb::Way => "Ask the way", Verb::Print => "Have a page of it", Verb::Tap => "Tap on the glass",
            Verb::Levers => "Stand to the levers", Verb::Cling => "Hold on to it", Verb::Adjust => "Settings", Verb::Exhibit => "Put them in the field", Verb::LetDown => "Let them down", Verb::Stop => "Stop it", Verb::Start => "Set it going", Verb::Catch => "Lift the catch", Verb::Reach => "Reach round for the catch", Verb::Ask => "Ask her to open", Verb::Force => "Push", Verb::Undo => "Get her out", Verb::Cut => "Tear the lead off her", Verb::Watch => "Look at him closely", Verb::Unmask => "Take hold of his face",
        }
    }
    /// What the arms do meanwhile, and for how many seconds.
    pub fn gesture(self) -> Option<(Act, f32)> {
        Some(match self {
            Verb::Take | Verb::Steal | Verb::Harvest | Verb::Open | Verb::Close | Verb::Switch | Verb::SwitchOn | Verb::SwitchOff | Verb::Comfort | Verb::Pick | Verb::Store | Verb::Clear | Verb::Collect | Verb::Rummage | Verb::Hook | Verb::Unhook | Verb::Buy | Verb::Out => (Act::PickUp, 0.6),
            Verb::Eat => (Act::Eat, 1.2),
            Verb::Drink => (Act::Drink, 1.6),
            Verb::Shove | Verb::Push | Verb::Rock => (Act::Push, 0.6),
            Verb::Tend | Verb::Dose | Verb::Patch => (Act::Sew, 1.6),
            Verb::Play | Verb::Work | Verb::Turn | Verb::Use | Verb::Craft | Verb::Cook => (Act::Operate, 1.6),
            Verb::Wash | Verb::Wipe | Verb::Rinse | Verb::Hang => (Act::Scrub, 1.6),
            Verb::Kindle | Verb::Serve | Verb::Throw | Verb::Post | Verb::Right | Verb::Dress | Verb::Weigh | Verb::Bank | Verb::Down | Verb::In | Verb::On => (Act::Place, 0.6),
            Verb::Brew | Verb::Tip | Verb::Fill => (Act::Pour, 1.6),
            Verb::Water => (Act::Water, 2.0),
            Verb::Warm => (Act::WarmHands, 2.4),
            Verb::Paint => (Act::Paint, 2.0),
            Verb::Write => (Act::Write, 1.0),
            Verb::Pray => (Act::Pray, 3.0),
            Verb::Kick => (Act::Kick, 0.6),
            Verb::Train => (Act::Punch, 1.2),
            Verb::Ring => (Act::Wave, 0.8),
            Verb::Send => (Act::Point, 1.2),
            Verb::Tap => (Act::Push, 0.5),
            Verb::Print => (Act::PickUp, 0.6),
            Verb::Groom | Verb::Wear | Verb::Smell | Verb::Breathe | Verb::Smoke => (Act::FixHair, 1.4),
            _ => return None,
        })
    }
}

/// What a use of the hands leaves for the interface to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Then { Nothing, Say(String), OpenBox(Box_), OpenBench(block::Id), OpenTalk(Id), OpenTrade(Id), OpenMirror, OpenBook { title: String, text: String, paper: super::pen::Paper, key: Option<(u32, u16)> }, OpenBoard, SitAt { at: Vec3, yaw: f32, h: f32 }, SleepAt { at: Vec3, yaw: f32, h: f32 }, Tune(&'static str), OpenPhone,
    /// the pages about androids: one of them; what a machine at a works finds; a showroom. (And which page of it to begin with)
    OpenDroid(Id), OpenWorks { lot: (u16, u16), page: u8 }, OpenShowroom((u16, u16)),
    /// and those about a scrap works: which of its counters, or which of its desks (`mill::own_hands`)
    OpenMill { lot: (u16, u16), at: super::mill::own_hands::Counter },
    /// the dials of a display stand, by its number
    OpenStand(u32),
    /// the desk of a machine in a nest
    OpenNest { nest: u16, at: super::nest::Works } }

/// What the player starts out with, by slot on the belt. Whoever began before something was
/// thought of is given it when they come back. (A bit of `Stage::gifts` for each, in order:
/// add to the end.)
const WELCOME: [(usize, u16); 3] = [(7, COLLAR), (6, SHOCK_STICK), (8, goods(p::DISPLAY_STAND))];

impl Stage {
    /// Hand over anything on the list that they have never had.
    pub fn welcome(&mut self) {
        if self.soc.p(PLAYER).bag.slots.len() < BAG {
            return;
        }
        for (k, (slot, item)) in WELCOME.iter().enumerate() {
            if self.gifts >> k & 1 == 1 {
                continue;
            }
            self.gifts |= 1 << k;
            if self.me().bag.count(*item) > 0 {
                continue;
            }
            let s = if *item == SHOCK_STICK { Stack::armed(super::arms::shock_stick()) } else { Stack { data: 0, ..Stack::new(*item, 1) } };
            let v = &mut self.me().bag.slots;
            match v.get_mut(*slot) {
                Some(q) if q.is_none() => *q = Some(s),
                _ => {
                    let _ = self.me().bag.add(s);
                }
            }
            if *item == SHOCK_STICK {
                // for cattle, on paper; and something to feed it with, which goes into the bag and not onto the belt
                let cells = Stack::new(CELL, 6);
                match self.me().bag.slots.iter_mut().skip(BELT).find(|q| q.is_none()) {
                    Some(q) => *q = Some(cells),
                    None => {
                        let _ = self.me().bag.add(cells);
                    }
                }
            }
        }
    }

    pub fn me(&mut self) -> &mut Person {
        self.soc.p_mut(PLAYER)
    }

    /// The first thing along the line of sight.
    pub fn aim(&self, eye: Vec3, dir: Vec3, reach: f32) -> Aim {
        self.aim_but(eye, dir, reach, &|_| false)
    }
    /// The same past some whom one is not to see: whoever hangs in a works has swung to one side by the time they are drawn, and it is known elsewhere where to.
    pub fn aim_but(&self, eye: Vec3, dir: Vec3, reach: f32, but: &dyn Fn(Id) -> bool) -> Aim {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let dir = dir.normalize_or(Vec3::NEG_Z);
        let inv = dir.map(|v| if v.abs() < 1e-6 { 1e6 } else { 1.0 / v });
        let mut best = Aim::None;
        let mut far = reach;
        if let Some(h) = space::cast(&mut r, eye, dir, reach, false) {
            far = h.dist;
            let n = h.normal.as_ivec3();
            best = Aim::Block { cell: h.cell, next: (h.cell.0 + n.x, h.cell.1 + n.y, h.cell.2 + n.z), state: h.state, at: h.at, normal: h.normal, dist: h.dist };
        }
        // (a loom or a strongroom door is taller than the cell it stands in, and is itself all the way up; and what grows under water is
        // in the way of a hand, though not of a look)
        let mut c = eye.floor().as_ivec3();
        for k in 1..=(far * 4.0) as i32 {
            let n = (eye + dir * k as f32 * 0.25).floor().as_ivec3();
            if n == c {
                continue;
            }
            c = n;
            let own = r.get(c.x, c.y, c.z);
            let weed = sea_grown(own);
            let (cell, s) = if weed { ((c.x, c.y, c.z), own) } else { ((c.x, c.y - 1, c.z), r.get(c.x, c.y - 1, c.z)) };
            if !weed && fast()[id(s) as usize].kind != block::Kind::Model {
                continue;
            }
            let b = self.shape_of(cell, s)[0];
            if !weed && b[4] <= 1.02 {
                continue;
            }
            let o = Vec3::new(cell.0 as f32, cell.1 as f32, cell.2 as f32);
            let Some((d, normal)) = space::ray_box(eye, inv, o + Vec3::new(b[0], b[1], b[2]), o + Vec3::new(b[3], b[4], b[5])) else { continue };
            // (between the counter of a stall and its awning there is nothing but air, and whoever minds it)
            let Some(d) = (if weed { Some(d) } else { first_board(s, eye - o, dir) }).filter(|d| *d < far) else { continue };
            far = d;
            let n = normal.as_ivec3();
            best = Aim::Block { cell, next: (cell.0 + n.x, cell.1 + n.y, cell.2 + n.z), state: s, at: eye + dir * d, normal, dist: d };
        }
        let (x0, x1) = (((eye.x - reach - 2.0) as i32) >> 5, ((eye.x + reach + 2.0) as i32) >> 5);
        let (z0, z1) = (((eye.z - reach - 2.0) as i32) >> 5, ((eye.z + reach + 2.0) as i32) >> 5);
        for cx in x0..=x1 {
            for cz in z0..=z1 {
                let Some(c) = self.store.col(cx, cz) else { continue };
                for q in c.read().props.iter().filter(|q| q.fill > props::AWAY) {
                    let b = space::prop_box(q);
                    // small things are easier to point at than they look
                    let grow = if b[3] - b[0] < 0.3 { 0.06 } else { 0.0 };
                    if let Some((d, _)) = space::ray_box(eye, inv, Vec3::new(b[0] - grow, b[1], b[2] - grow), Vec3::new(b[3] + grow, b[4] + grow, b[5] + grow)) {
                        // things on a table win over the table
                        let d = if props::DEFS[q.kind as usize].carry { d - 0.12 } else { d };
                        if d < far {
                            far = d;
                            best = Aim::Prop { prop: Box::new(q.clone()), at: eye + dir * d, dist: d };
                        }
                    }
                }
            }
        }
        if let Some((id, side, at, d)) = self.aim_wheels(eye, dir, far) {
            far = d;
            best = Aim::Wheels { id, side, at, dist: d };
        }
        if let Some((what, at, d, lo, hi)) = self.aim_nest(eye, dir, far) {
            far = d;
            best = Aim::Nest { what, at, dist: d, lo, hi };
        }
        for t in &self.things {
            let h = Vec3::splat(0.17);
            let hit = if !item::stays(t.stack.id) {
                space::ray_box(eye, inv, t.pos - h, t.pos + h)
            } else if (t.pos - eye).length() > reach + 2.0 {
                None
            } else {
                // as long as it is, and lying as it lies; and no harder to point at for being flat
                t.lies().and_then(|(at, lo, hi)| {
                    let own = at.inverse();
                    let d = own.transform_vector3(dir).map(|v| if v.abs() < 1e-6 { 1e6 } else { 1.0 / v });
                    space::ray_box(own.transform_point3(eye), d, lo - 0.05, hi + 0.05)
                })
            };
            if let Some((d, _)) = hit {
                if d - 0.1 < far {
                    far = d;
                    best = Aim::Thing { id: t.id, dist: d };
                }
            }
        }
        // (somebody up on the box is not to be had by the sleeve)
        let within = |id: Id, far: f32, best: &Aim| matches!(best, Aim::Wheels { id: v, dist, .. } if *dist <= far && self.get(id).is_some_and(|a| a.ride.is_some_and(|r| r.0 == *v)));
        let mine = self.in_hand(PLAYER);
        for s in self.shades.iter().filter(|s| s.id != PLAYER && Some(s.id) != mine && !but(s.id)) {
            let (lo, hi) = super::fight::hull(s);
            if within(s.id, far, &best) {
                continue;
            }
            if let Some((d, _)) = space::ray_box(eye, inv, lo, hi) {
                // (whoever is in a thing is nearer than the glass of it)
                if d < if s.kept { self.behind_glass(&best, s.id, far) } else { far } {
                    far = d;
                    let at = eye + dir * d;
                    if super::beast::is_beast(s.id) {
                        best = Aim::Beast { id: s.id, at, dist: d };
                        continue;
                    }
                    let right = Vec3::new(s.yaw.cos(), 0.0, -s.yaw.sin());
                    best = Aim::Person { id: s.id, at, dist: d, h: ((at.y - s.pos.y) / s.tall.max(0.4)).clamp(0.02, 0.99), side: ((at - s.pos).dot(right) / 0.26).clamp(-1.0, 1.0) };
                }
            }
        }
        best
    }

    /// How much room what is aimed at takes up: from its lowest corner to its highest.
    pub fn extent(&self, a: &Aim) -> Option<(Vec3, Vec3)> {
        match a {
            Aim::None => None,
            Aim::Block { cell, state, .. } => {
                let at = Vec3::new(cell.0 as f32, cell.1 as f32, cell.2 as f32);
                let (mut lo, mut hi) = self.shape_of(*cell, *state).iter().fold((Vec3::ONE, Vec3::ZERO), |(lo, hi), b| (lo.min(Vec3::new(b[0], b[1], b[2])), hi.max(Vec3::new(b[3], b[4], b[5]))));
                if fast()[id(*state) as usize].kind == block::Kind::Door {
                    // both halves of it, whichever one looks at
                    if meta(*state) & 8 != 0 { lo.y -= 1.0 } else { hi.y += 1.0 }
                }
                Some((at + lo, at + hi))
            }
            Aim::Prop { prop, .. } => {
                let b = space::prop_box(prop);
                Some((Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5])))
            }
            Aim::Thing { id, .. } => self.things.iter().find(|t| t.id == *id).map(|t| match self.corners(a) {
                Some(v) => v.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p))),
                None => (t.pos - Vec3::splat(0.17), t.pos + Vec3::splat(0.17)),
            }),
            Aim::Wheels { id, .. } => self.soc.fleet.get(*id).map(|v| { let b = super::drive::bounds(v.make, &v.place()); (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5])) }),
            Aim::Nest { lo, hi, .. } => Some((*lo, *hi)),
            Aim::Person { id, .. } | Aim::Beast { id, .. } => self.shades.iter().find(|s| s.id == *id).map(super::fight::hull),
        }
    }

    /// The boxes a block is made of where it stands, unit cube coordinates; of a workstation, the room it takes up.
    pub fn shape_of(&self, c: (i32, i32, i32), s: State) -> Vec<[f32; 6]> {
        let store = self.store.clone();
        let mut out = vec![];
        match fast()[id(s) as usize].kind {
            block::Kind::Model => {
                let (yaw, q) = crate::world::mesh::stands_so(s);
                let (lo, hi) = q.iter().flat_map(|q| q.p).map(|p| yaw * (p / 32.0) + Vec3::new(0.5, 0.0, 0.5)).fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(p), a.1.max(p)));
                out.push([lo.x, lo.y.max(0.0), lo.z, hi.x, hi.y, hi.z]);
            }
            block::Kind::Plant | block::Kind::Crop => out.push([0.15, 0.0, 0.15, 0.85, 0.8, 0.85]),
            block::Kind::Liquid if sea_grown(s) => out.push([0.15, 0.0, 0.15, 0.85, 0.8, 0.85]),
            block::Kind::Vine => out.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            _ => {
                let mut r = Reader::new(&store);
                let l = space::links(s, &mut r, c.0, c.1, c.2);
                boxes(s, l, &mut out);
            }
        }
        if out.is_empty() {
            out.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        }
        out
    }
    /// Does a piece of furniture stand in this cell? Then a line drawn round the cell would run right through it.
    pub fn crowded(&self, c: (i32, i32, i32)) -> bool {
        let lo = [c.0 as f32, c.1 as f32, c.2 as f32];
        (-1..=1).any(|x| (-1..=1).any(|z| {
            // (what stands next door may reach in)
            let k = ((c.0 + x * 3) >> 5, (c.2 + z * 3) >> 5);
            self.store.col(k.0, k.1).is_some_and(|col| col.read().props.iter().filter(|q| q.fill > props::AWAY && !q.def().carry).any(|q| {
                let b = space::prop_box(q);
                (0..3).map(|i| (b[i + 3].min(lo[i] + 1.0) - b[i].max(lo[i])).max(0.0)).product::<f32>() > 0.03
            }))
        }))
    }
    /// The same for something long that lies askew: its own eight corners.
    pub fn corners(&self, a: &Aim) -> Option<[Vec3; 8]> {
        let Aim::Thing { id, .. } = a else { return None };
        let (at, lo, hi) = self.things.iter().find(|t| t.id == *id)?.lies()?;
        Some(std::array::from_fn(|i| at.transform_point3(Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z }))))
    }

    /// Who does this spot belong to, if not the player or everyone?
    pub fn landlord(&self, x: i32, z: i32) -> Id {
        let Some(l) = self.soc.land.lot_at(x, z) else { return 0 };
        let a = self.soc.arch(l);
        if super::sense::public(a) {
            return 0;
        }
        let me = self.soc.p(PLAYER);
        let f = self.soc.lots.get(&l);
        let o = f.map_or(0, |f| f.owner);
        let mine = o == PLAYER || me.home.is_some_and(|h| (h.town, h.lot) == l) || me.post.is_some_and(|h| (h.town, h.lot) == l) || o == me.partner && o != 0;
        if mine { 0 } else { o }
    }

    /// What can be done with what one is looking at, likeliest first.
    pub fn verbs(&self, a: &Aim) -> Vec<Verb> {
        let mut v = vec![];
        let near = |d: f32| d < 3.4;
        if let Some((w, all)) = self.with_a_head(a) {
            v = w;
            if all {
                if matches!(a, Aim::Person { id, dist, .. } if near(*dist) && self.one_to_send(Err(*id)).is_some()) {
                    v.push(Verb::Send);
                }
                return v;
            }
        }
        match a {
            // (whoever hangs in the scrap works: `mill::loose`)
            Aim::Person { id, dist, .. } if near(*dist) && self.could_be_let_down(*id) => {
                v.extend(if self.soc.p(*id).wakeful() { [Verb::Talk, Verb::Free] } else { [Verb::Free, Verb::SwitchOn] });
            }
            Aim::Person { id, dist, .. } if near(*dist) => {
                let q = self.soc.p(*id);
                let kin = self.get(*id).map_or(React::None, |l| l.react);
                if !q.alive() {
                    v.push(Verb::Search);
                } else if self.soc.live_wire(*id) {
                    // (there is current in them. One can put out a hand, and that is all; and one had better not)
                    v.push(Verb::Comfort);
                } else if matches!(kin, React::Down { .. }) || !q.body.conscious() {
                    v.extend([if q.made() { Verb::Patch } else { Verb::Tend }, Verb::Search, Verb::Bind]);
                    if self.has_coat(*id) {
                        v.push(Verb::Coat);
                    }
                } else {
                    v.push(Verb::Talk);
                    if let Some(by) = q.fast {
                        // (something has hold of them: they can be spoken to, and they can be got out of it)
                        let led = self.soc.nest_of(*id).and_then(|n| n.held.get(id)).is_some_and(|h| matches!(h.at, super::nest::At::Led(..) | super::nest::At::Fetched(..) | super::nest::At::Walked(_)));
                        v.push(match by { super::fast::By::Stand(_) => Verb::LetDown, _ if led => Verb::Cut, _ => Verb::Undo });
                        return v;
                    }
                    if q.role == Role::Stock {
                        v.push(Verb::Free);
                    }
                    if q.body.bleeding() > 0.01 || q.body.pain > 0.1 || self.soc.wants_seeing_to(*id) {
                        v.push(if q.made() { Verb::Patch } else { Verb::Tend });
                    }
                    if q.post.is_some_and(|p| folk::sells(self.soc.arch((p.town, p.lot)))) || q.role == Role::Trader {
                        v.push(Verb::Trade);
                    }
                    if self.mends_for_one(*id).is_some() {
                        v.push(Verb::Bench);
                    }
                    v.push(Verb::Comfort);
                    v.push(Verb::Shove);
                    // (whoever has heard what goes about with a man's face on looks at strangers otherwise)
                    if q.male && !q.made() && q.adult(&self.soc.clock) && self.has_heard_of_them() && (q.role == Role::Wanderer || self.soc.doubt(PLAYER, *id) > 0.0) {
                        v.push(if self.soc.doubt(PLAYER, *id) >= 0.99 { Verb::Unmask } else { Verb::Watch });
                    }
                    if self.soc.p(PLAYER).bag.count(CUFFS) + self.soc.p(PLAYER).bag.count(ROPE_COIL) > 0 && matches!(kin, React::Yield { .. }) {
                        v.push(Verb::Bind);
                    }
                    if matches!(kin, React::Yield { .. }) && self.has_coat(*id) {
                        v.push(Verb::Coat);
                    }
                }
                if self.one_to_send(Err(*id)).is_some() {
                    v.push(Verb::Send);
                }
            }
            Aim::Prop { prop, dist, .. } if near(*dist) && prop.kind == p::BLOSSOM => {
                if self.bed(prop.id).is_some() {
                    if prop.fill >= 0.95 {
                        v.push(Verb::Cross);
                        v.push(Verb::Take);
                    }
                }
                v.push(Verb::Look);
            }
            Aim::Prop { prop, dist, at } if near(*dist) => {
                v.extend(self.uses(prop));
                // what hangs on it can be had without going through everything else that is kept there
                if self.pointed_at(prop, *at).is_some() {
                    if self.kept_by(prop) == 0 { v.insert(0, Verb::Take) } else { v.push(Verb::Steal) }
                }
                if self.one_to_send(Ok(prop)).is_some() {
                    v.push(Verb::Send);
                }
            }
            Aim::Thing { id, .. } => {
                v.push(Verb::Take);
                if self.things.iter().any(|t| t.id == *id && t.stack.lump.is_some()) {
                    v.push(Verb::Kick);
                }
            }
            Aim::Wheels { id, side, dist, .. } if near(*dist) => v.extend(self.wheel_verbs(*id, *side)),
            Aim::Nest { what, dist, .. } if near(*dist) => v.extend(self.nest_verbs(*what)),
            Aim::Beast { id, dist, .. } if near(*dist) => {
                if let Some(c) = self.beast(*id) {
                    if !c.alive() {
                        v.push(Verb::Gather);
                    } else if !c.kind().machine {
                        let food = self.soc.p(PLAYER).bag.iter().any(|s| matches!(s.def().kind, What::Food { .. }));
                        // (nobody strokes a snail with plates on, or an adder)
                        let kind = super::beast::nature(c.kind).tame > 0.0 || c.owner != 0;
                        if food && kind {
                            v.push(Verb::Feed);
                        }
                        if kind {
                            v.push(Verb::Pet);
                        }
                        if c.owner != 0 {
                            v.push(Verb::Gather);
                        }
                    }
                }
            }
            Aim::Block { state, dist, cell, .. } if near(*dist) => {
                let k = fast()[id(*state) as usize].kind;
                match k {
                    block::Kind::Door => {
                        let locked = meta(*state) & 16 != 0;
                        if meta(*state) & 4 != 0 { v.push(Verb::Close) } else if locked && !self.has_key(*cell) { v.extend([Verb::Knock, Verb::Pick]) } else { v.push(Verb::Open) }
                    }
                    block::Kind::Model if id(*state) == ST_CHEST => v.push(Verb::Store),
                    block::Kind::Model if id(*state) == ST_BED => v.push(Verb::Sleep),
                    block::Kind::Model if id(*state) == ST_BOARD => v.push(Verb::Read),
                    block::Kind::Model if id(*state) == ST_LEVER => v.extend([Verb::Pull, Verb::Craft]),
                    _ if id(*state) == SLUICE => v.push(Verb::Raise),
                    _ if id(*state) == SLUICE_UP => v.push(Verb::Lower),
                    block::Kind::Model => v.push(Verb::Craft),
                    block::Kind::Crop if meta(*state) & 7 >= 6 => v.push(Verb::Harvest),
                    _ if id(*state) == BERRY_BUSH => v.push(Verb::Harvest),
                    _ => {}
                }
            }
            _ => {}
        }
        v
    }

    /// Name of what is being looked at, and a second line about it.
    pub fn label(&self, a: &Aim) -> (String, String) {
        match a {
            Aim::Person { id, .. } => {
                let q = self.soc.p(*id);
                let known = q.tie(PLAYER).map_or(0.0, |t| t.known) > 0.08 || self.soc.p(PLAYER).tie(*id).is_some_and(|t| t.known > 0.08);
                let what = |w: &str| if q.alive() { w.to_string() } else { "dead".into() };
                // (whoever is in a scrap works has a plate on them, and it says so there)
                if let Some(plate) = self.on_the_plate(*id) { return (if known { q.name() } else { what(q.stranger(&self.soc.clock)) }, plate); }
                if known { (q.name(), what(q.role.title())) } else { (what(q.stranger(&self.soc.clock)), String::new()) }
            }
            Aim::Prop { prop, .. } if prop.kind == p::BLOSSOM => {
                let s = self.bed(prop.id).and_then(|b| self.soc.strain(b.strain));
                (s.map_or("flower".into(), |s| s.name.clone()), if prop.fill < 0.95 { "not open yet".into() } else { String::new() })
            }
            Aim::Prop { prop, .. } if prop.kind == p::DOOR_BOARD => {
                let f = self.soc.land.lot_at(prop.pos[0].floor() as i32, prop.pos[2].floor() as i32).and_then(|l| self.soc.lots.get(&l));
                (if prop.fill > 0.5 { "open".into() } else { "shut".into() }, f.map_or(String::new(), |f| format!("{}: {}", f.name, super::hours::board(f))))
            }
            // (there is one before every machine of a scrap works, and each of them is the desk of something)
            Aim::Prop { prop, .. } if prop.kind == p::WORKS_DESK => self.which_desk(prop).unwrap_or_else(|| (prop.called(), String::new())),
            Aim::Prop { prop, at, .. } => {
                if let Some(w) = self.pointed_at(prop, *at) {
                    return (prop.called(), w.facts().name.clone());
                }
                let o = self.whose(prop);
                (prop.called(), if o != 0 { format!("belongs to {}", self.soc.p(o).given) } else { String::new() })
            }
            Aim::Block { state, cell, .. } => {
                let b = &BLOCKS[(id(*state) as usize).min(BLOCKS.len() - 1)];
                if b.kind == block::Kind::Model || b.kind == block::Kind::Door {
                    let o = self.bench_owner(*cell);
                    let whose = if o != 0 { format!("{}'s", self.soc.p(o).given) } else { String::new() };
                    // (what it says on the board by the door, if there is one)
                    let shop = self.soc.land.lot_at(cell.0, cell.2).filter(|l| crate::civ::arch::keeps_hours(self.soc.drawn(*l))).and_then(|l| self.soc.lots.get(&l)).filter(|f| f.open != (0.0, 24.0));
                    let hours = shop.map_or(String::new(), |f| format!(". Open {}", super::hours::board(f)));
                    (b.name.to_string(), if b.kind == block::Kind::Door && meta(*state) & 16 != 0 { format!("locked{hours}") } else { whose })
                } else {
                    (b.name.to_string(), String::new())
                }
            }
            Aim::Beast { id, .. } => self.beast(*id).map_or_else(Default::default, |c| {
                let n = if c.name.is_empty() { c.kind().name.to_string() } else { c.name.clone() };
                let how = if !c.alive() { "dead".to_string() } else if c.owner == PLAYER { "yours".into() } else if c.owner > 1 { format!("{}'s", self.soc.p(c.owner).given) } else { String::new() };
                (n, how)
            }),
            Aim::Thing { id, .. } => self.things.iter().find(|t| t.id == *id).map_or_else(Default::default, |t| (t.stack.name(), if t.stack.n > 1 { format!("{}", t.stack.n) } else { String::new() })),
            Aim::Wheels { id, side, .. } => self.wheel_label(*id, *side),
            Aim::Nest { what, .. } => self.nest_label(*what),
            Aim::None => Default::default(),
        }
    }
    pub fn bench_owner(&self, c: (i32, i32, i32)) -> Id {
        let Some(l) = self.soc.land.lot_at(c.0, c.2) else { return 0 };
        let spots = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize].spots;
        spots.iter().position(|s| (s.at[0] - c.0 as f32 - 0.5).abs() < 0.3 && (s.at[2] - c.2 as f32 - 0.5).abs() < 0.3 && (s.at[1] - c.1 as f32).abs() < 0.6).map_or(0, |i| self.soc.owner(l, i as u16))
    }

    // ------------------------------------------------------------- boxes

    pub fn open_box(&mut self, b: Box_) -> &mut Bag {
        match b {
            Box_::Me => &mut self.soc.p_mut(PLAYER).bag,
            Box_::Person(id) => &mut self.soc.p_mut(id).bag,
            Box_::Lot(t, l) => {
                let f = self.soc.lift_the_lid((t, l));
                if f.stock.slots.len() < 18 {
                    f.stock.slots.resize(18, None);
                }
                &mut f.stock
            }
            Box_::Chest(x, y, z) => {
                self.first_look((x, y, z));
                self.what_the_nest_put_by((x, y, z));
                self.chests.get_mut(&(x, y, z)).expect("just looked in")
            }
            Box_::Cart(i) => {
                // (it stays open for as long as somebody is rummaging in it)
                let Some(v) = self.soc.fleet.all.get_mut(&i) else { return &mut self.soc.people[PLAYER as usize].bag };
                (v.back_t, v.touched) = (1.0, true);
                v.unpack()
            }
            Box_::Room(i) => match self.soc.premises.iter().position(|q| q.id == i) {
                Some(k) => &mut self.soc.premises[k].firm.stock,
                None => &mut self.soc.p_mut(PLAYER).bag,
            },
        }
    }

    /// What falls out of a chest that is a block of the house: what somebody has put into it. And when a house that nobody lives in has nothing
    /// else left to keep things in, all that was in the house (as in `emptied`, for furniture).
    fn out_of_the_chest(&mut self, c: (i32, i32, i32)) -> Vec<Stack> {
        let own = self.chests.remove(&c).map(|b| b.slots.into_iter().flatten().collect());
        let Some(l) = self.soc.land.lot_at(c.0, c.2).filter(|l| own.is_none() && self.soc.deserted(l.0)) else { return own.unwrap_or_default() };
        let other = |q: &Prop| matches!(q.def().what, Use::Store(_)) && self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) == Some(l);
        if !self.about(Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32), 64.0, 60.0, other).is_empty() {
            return vec![];
        }
        self.open_box(Box_::Lot(l.0, l.1)).slots.iter_mut().filter_map(|s| s.take()).collect()
    }

    /// Move part of a stack from one place to another; swap if it will not join.
    pub fn shift(&mut self, from: (Box_, usize), to: (Box_, usize), n: u16) -> bool {
        self.shift_as(from, to, n, true)
    }
    /// The same, done from above (F6): nothing is anybody's to have taken, nobody sees it, and nobody is the worse for it.
    pub fn arrange(&mut self, from: (Box_, usize), to: (Box_, usize), n: u16) -> bool {
        self.shift_as(from, to, n, false)
    }
    fn shift_as(&mut self, from: (Box_, usize), to: (Box_, usize), n: u16, theft: bool) -> bool {
        if from == to {
            return false;
        }
        let Some(s) = self.open_box(from.0).slots.get_mut(from.1).and_then(|s| s.take()) else { return false };
        let young = matches!(to.0, Box_::Person(i) if !self.may_have(i, s.id) || s.no() != 0 && self.soc.too_young(i)) || to.0 == Box_::Me && s.no() != 0 && self.soc.too_young(PLAYER);
        if (s.locked() || young) && to.0 != from.0 {
            self.open_box(from.0).slots[from.1] = Some(s);
            return false;
        }
        let k = n.min(s.n).max(1);
        let mut part = s.clone();
        part.n = k;
        let theirs = if theft { self.belongs(from.0) } else { 0 };
        let max = part.def().stack;
        let same = |t: &Stack| t.id == part.id && t.q == part.q && t.wear == part.wear && t.text == part.text && t.data == part.data && t.make == part.make && t.piece == part.piece && t.cut == part.cut && max > 1;
        let b = self.open_box(to.0);
        // (nor is a head with somebody in it turned out of a bag to make room)
        if to.1 >= b.slots.len() || to.0 != from.0 && b.slots[to.1].as_ref().is_some_and(|t| t.lump.is_some() && t.locked()) {
            self.open_box(from.0).slots[from.1] = Some(s);
            return false;
        }
        // what has to make room goes the other way, and there it is no more welcome than if somebody had carried it over
        let back = b.slots[to.1].clone().filter(|t| !same(t));
        if to.0 != from.0 && back.as_ref().is_some_and(|o| o.locked() || matches!(from.0, Box_::Person(i) if !self.may_have(i, o.id))) {
            self.open_box(from.0).slots[from.1] = Some(s);
            return false;
        }
        let robbed = if theft && from.0 == Box_::Me { self.belongs(to.0) } else { 0 };
        let mut over = 0;
        match &mut self.open_box(to.0).slots[to.1] {
            Some(t) if same(t) => {
                let room = (max - t.n.min(max)).min(part.n);
                t.n += room;
                over = part.n - room;
            }
            slot => {
                let old = slot.replace(part.clone());
                if let Some(o) = old {
                    if k < s.n {
                        // no room to split into: put it all back
                        *slot = Some(o);
                        self.open_box(from.0).slots[from.1] = Some(s);
                        return false;
                    }
                    self.open_box(from.0).slots[from.1] = Some(o);
                }
            }
        }
        let left = s.n - k + over;
        if left > 0 {
            let f = &mut self.open_box(from.0).slots[from.1];
            if f.is_none() {
                *f = Some(Stack { n: left, ..s.clone() });
            }
        }
        if theirs != 0 && to.0 == Box_::Me {
            // (whoever is in it knows whose it is, and goes on saying so)
            if s.no() != 0 { if let Some(t) = self.me().bag.slots.get_mut(to.1).and_then(|t| t.as_mut()) { t.owner = theirs } }
            self.caught(theirs, s.value() * k as f32);
        }
        if let Some(o) = back.filter(|_| robbed != 0) {
            self.caught(robbed, o.value() * o.n as f32);
        }
        if [from.0, to.0].contains(&Box_::Me) {
            // (whatever the ticket says, whoever has it in their own hands can look at it)
            self.me().bag.slots.iter_mut().flatten().filter(|s| s.ticket().is_some()).for_each(|s| s.text = None);
        }
        true
    }
    /// Whose things are in a box, if taking them would be theft.
    pub(super) fn belongs(&self, b: Box_) -> Id {
        match b {
            Box_::Lot(t, l) => {
                let s = &self.soc.land.towns[t as usize].lots[l as usize].stand;
                self.landlord(s.x + s.w / 2, s.z + s.d / 2)
            }
            Box_::Cart(i) => self.soc.fleet.get(i).filter(|v| !self.leave_to(v) && v.thief != PLAYER).map_or(0, |v| v.owner),
            // (what an android carries is whoever's the android is)
            Box_::Person(id) => if self.soc.p(id).alive() && self.soc.p(id).follows != PLAYER && self.soc.p(id).partner != PLAYER && self.soc.p(id).droid.as_ref().is_none_or(|d| d.owner != PLAYER) { id } else { 0 },
            _ => 0,
        }
    }
    /// Did anyone see that?
    pub fn caught(&mut self, owner: Id, worth: f32) {
        let seen = self.onlookers(&[PLAYER]);
        self.me().practise(Skill::Stealth, 0.4);
        if seen.is_empty() {
            return;
        }
        let town = self.soc.p(seen[0]).town;
        self.soc.deed(Deed::Stole, PLAYER, 0, town, None, String::new());
        // a loaf is not a cash box
        let feel = -(0.10 + (3.0 + worth * 0.5) / 34.0).min(1.0);
        let at = self.you.pos.into();
        self.soc.wrong(Deed::Stole, PLAYER, owner, feel, at, &seen);
        for w in &seen {
            if let Some(a) = self.get_mut(*w) {
                a.feel("anger", 0.5);
                a.focus = Focus { at: a.eye(), who: PLAYER, pull: 1.4, until: 1e9 };
            }
        }
        let who = self.soc.p(seen[0]).given.clone();
        self.toast(Tone::Warn, format!("{who} saw that."));
        self.the_till_has_seen_it(PLAYER, &seen);
    }

    /// Hand something to the player, or drop it at their feet.
    pub fn give(&mut self, s: Stack) {
        if let Some(left) = self.me().bag.add(s) {
            let at = self.you.pos + Vec3::Y * 1.1 + self.you.look * 0.6;
            self.drop_at(left, at, self.you.look * 2.0);
        }
    }
    pub fn drop_at(&mut self, stack: Stack, pos: Vec3, vel: Vec3) {
        self.next_thing += 1;
        // (as it happened to fall)
        let yaw = (self.next_thing as f32 * 2.399).rem_euclid(std::f32::consts::TAU);
        self.things.push(Thing { id: self.next_thing, stack, pos, vel, age: 0.0, rest: false, yaw, turn: None, spin: Vec3::ZERO, still: 0.0 });
        // (whatever has a number on it is not counted, and never makes room for anything)
        let numbered = if self.soc.wrought.is_empty() { 0 } else { self.things.iter().filter(|t| t.stack.no() != 0).count() };
        if self.things.len() - numbered > 400 {
            // the oldest that nobody would miss
            let k = self.things.iter().position(|t| t.lasts().is_finite()).or_else(|| self.things.iter().position(|t| t.stack.lump.is_none() && t.stack.no() == 0));
            if let Some(k) = k {
                self.things.remove(k);
            }
        }
    }

    /// Loose things fall, roll and are swept up by whoever walks over them.
    pub fn loose(&mut self, dt: f32) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let mut sol = Solid::default();
        let me = self.you.pos + Vec3::Y * 0.6;
        let here = self.you.here && self.soc.p(PLAYER).alive();
        let mut got = vec![];
        for t in &mut self.things {
            t.age += dt;
            let d = me - t.pos;
            // (a weapon stays where it is until somebody bends down for it: one looks at it first, and may leave it)
            let arm = item::stays(t.stack.id);
            if here && !arm && t.age > 0.8 && d.length() < 1.6 {
                // drawn in, as things are
                t.rest = false;
                t.vel = d.normalize_or_zero() * 6.0;
                if d.length() < 0.55 {
                    got.push(t.id);
                }
            }
            if t.rest || t.stack.lump.is_some() {
                // (what has corners falls by itself: `berth::strewn`)
                continue;
            }
            t.vel.y -= 16.0 * dt;
            t.vel *= 1.0 - 0.6 * dt;
            let k = space::Bulk { r: 0.12, h: 0.24 };
            sol.gather(&mut r, None, t.pos - Vec3::splat(0.6), t.pos + Vec3::splat(0.6));
            let hit = space::slide(&mut sol, &mut r, &mut t.pos, &mut t.vel, k, dt, 0.0);
            if hit.water > 0.3 {
                t.vel.y += 26.0 * dt;
                t.vel *= 0.9;
            }
            if hit.ground {
                t.vel.x *= 0.7;
                t.vel.z *= 0.7;
                t.rest = t.vel.length() < 0.15;
                if t.rest && arm {
                    t.fit(&mut r);
                }
            }
        }
        for id in got {
            self.pick_up(id);
        }
        self.things.retain(|t| t.age < t.lasts());
    }
    pub fn pick_up(&mut self, id: u32) {
        self.bagged_up(id);
    }
    /// Into the bag with it. Says whether there was room for all of it.
    fn bagged_up(&mut self, id: u32) -> bool {
        let Some(i) = self.things.iter().position(|t| t.id == id) else { return true };
        if self.things[i].stack.no() != 0 && self.soc.too_young(PLAYER) {
            self.toast(Tone::Warn, super::wrought::NOT_FOR_YOU);
            return true;
        }
        let t = self.things.swap_remove(i);
        let pos = t.pos;
        let left = self.me().bag.add(t.stack.clone());
        if left.as_ref().is_none_or(|l| l.n < t.stack.n) {
            self.events.push(Event::Sound { name: if class_of(t.stack.id).is_some() { "arm.draw" } else { "pop" }, at: pos, loud: 0.4 });
        }
        let all = left.is_none();
        if let Some(left) = left {
            self.things.push(Thing { stack: left, age: -2.0, ..t });
        }
        all
    }

    // ------------------------------------------------------------- breaking and building

    /// Seconds to break a block with what is in the hand.
    pub fn toughness(&self, s: State, tool: Option<&Stack>) -> f32 {
        if self.god {
            return 0.04;
        }
        let b = &BLOCKS[(id(s) as usize).min(BLOCKS.len() - 1)];
        let kind = tool.map(|t| (t.def().kind, t.q));
        let fast_at = |t: Tool| match t {
            Tool::Pick => b.flags & (f::ROCK | f::METAL) != 0,
            Tool::Axe | Tool::Saw => b.flags & f::WOOD != 0 || matches!(b.kind, block::Kind::Leaves | block::Kind::Door | block::Kind::Model),
            Tool::Shovel | Tool::Hoe => b.flags & (f::SOIL | f::SAND) != 0 || b.kind == block::Kind::Layer,
            Tool::Shears | Tool::Sickle => matches!(b.kind, block::Kind::Leaves | block::Kind::Plant | block::Kind::Crop | block::Kind::Vine),
            Tool::Hammer => b.flags & f::ROCK != 0 || b.kind == block::Kind::Glass,
            _ => false,
        };
        let k = match kind {
            // (with an arm for a handle: every fourth stroke counts for two, and that is in it)
            Some((What::Use(t), _)) if fast_at(t) && tool.is_some_and(|s| s.wrought != 0) => tool.and_then(|s| super::wrought::helps::digs(s)).unwrap_or(1.0),
            Some((What::Use(t), q)) if fast_at(t) => 7.0 - q as f32 * 0.6,
            Some((What::Weapon(_), _)) if b.flags & f::WOOD != 0 => 1.6,
            _ => 1.0,
        };
        let skill = 1.0 + 0.5 * self.soc.p(PLAYER).skill(Skill::Build);
        (b.hard.max(0.05) * 0.9 / k / skill).max(0.04)
    }

    /// Take a block out of the world; what it leaves falls where it stood.
    pub fn smash(&mut self, c: (i32, i32, i32), by: Id, keep: bool) -> bool {
        let Some(s) = self.store.get(c.0, c.1, c.2) else { return false };
        if s == AIR || BLOCKS[(id(s) as usize).min(BLOCKS.len() - 1)].hard > 900.0 {
            return false;
        }
        space::put(&self.store, c.0, c.1, c.2, if sea_grown(s) { WATER } else { AIR });
        self.changed(c);
        self.soc.gone([c.0, c.1, c.2], s);
        // (a sapling keeps its parentage, and a bench whatever has been done to better it)
        let kin = if id(s) == SAPLING { self.sown.remove(&c).map_or(0, |q| q.kin) } else { 0 };
        let grade = self.grades.remove(&c);
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.4, c.2 as f32 + 0.5);
        self.events.push(Event::Sound { name: dig_sound(s), at, loud: 0.7 });
        self.noises.push(Noise { at, loud: 7.0, by, dire: false, plea: Plea::None });
        if keep {
            for mut d in item::drops(s, &mut self.rng) {
                // seed is seed of something in particular
                if d.id == FLOWER_SEED {
                    let n = self.soc.wildflower(c.0, c.2);
                    d = self.soc.seed_packet(n, d.n);
                } else if d.id == SAPLING && fast()[id(s) as usize].kind == block::Kind::Leaves {
                    d = self.seedling(id(s), c);
                } else if d.id == SAPLING && kin != 0 {
                    (d.data, d.text) = (kin, Some(super::plant::Kin::unpack(kin).name()));
                }
                if let Some(g) = grade.filter(|_| d.id == id(s)) {
                    d.data = g as u32;
                }
                let v = Vec3::new(self.rng.range(-1.0, 1.0), 2.4, self.rng.range(-1.0, 1.0));
                self.drop_at(d, at, v);
            }
        }
        // the other half of a door, and whatever was standing on it
        if fast()[id(s) as usize].kind == block::Kind::Door {
            let o = if meta(s) & 8 != 0 { c.1 - 1 } else { c.1 + 1 };
            if self.store.get(c.0, o, c.2).is_some_and(|q| id(q) == id(s)) {
                space::put(&self.store, c.0, o, c.2, AIR);
                self.changed((c.0, o, c.2));
            }
        }
        let up = (c.0, c.1 + 1, c.2);
        if let Some(u) = self.store.get(up.0, up.1, up.2) {
            if matches!(fast()[id(u) as usize].kind, block::Kind::Plant | block::Kind::Crop | block::Kind::Torch | block::Kind::Layer | block::Kind::Flat | block::Kind::Rail) || sea_grown(u) || fast()[id(u) as usize].kind == block::Kind::Door && meta(u) & 8 == 0 {
                self.smash(up, by, keep);
            } else if fast()[id(u) as usize].flags & f::SAND != 0 || matches!(id(u), GRAVEL) {
                self.topple(up);
            }
        }
        if fast()[id(s) as usize].kind == block::Kind::Model && id(s) == ST_CHEST {
            for s in self.out_of_the_chest(c) {
                self.drop_at(s, at, Vec3::Y * 2.0);
            }
        }
        self.let_down(c, s);
        if by == PLAYER {
            // (a mine has no say in what is built on the hill above it; but the door of it is somebody's, also in the side of a cliff)
            let top = |x: i32, z: i32| self.store.col(x >> 5, z >> 5).map_or(i32::MAX, |q| q.read().top[((z & 31) * 32 + (x & 31)) as usize] as i32);
            if solid_ground(s) && (top(c.0, c.2) <= c.1 + 3 || DIR.iter().any(|(a, b)| top(c.0 + a, c.2 + b) <= c.1)) {
                self.soc.mine.insert((c.0 >> 2, c.2 >> 2));
            }
            let o = self.landlord(c.0, c.2);
            if o != 0 && !matches!(fast()[id(s) as usize].kind, block::Kind::Plant) {
                self.caught(o, 6.0);
            }
        }
        true
    }

    /// The same for whoever digs by any other way than `smash`: what grew or lay on a block that has been taken out goes with it, and what stood there
    /// comes down.
    pub(super) fn bared(&mut self, p: [i32; 3]) {
        let rests = |u: &State| matches!(fast()[id(*u) as usize].kind, block::Kind::Plant | block::Kind::Crop | block::Kind::Torch | block::Kind::Layer | block::Kind::Flat | block::Kind::Rail);
        let mut up = (p[0], p[1] + 1, p[2]);
        while let Some(u) = self.store.get(up.0, up.1, up.2).filter(rests) {
            space::put(&self.store, up.0, up.1, up.2, AIR);
            self.changed(up);
            self.soc.gone([up.0, up.1, up.2], u);
            up.1 += 1;
        }
        self.settle_props((p[0], p[1], p[2]));
    }

    /// Loose earth follows gravity.
    fn topple(&mut self, c: (i32, i32, i32)) {
        let mut y = c.1;
        while let Some(s) = self.store.get(c.0, y, c.2).filter(|s| fast()[id(*s) as usize].flags & f::SAND != 0 || id(*s) == GRAVEL) {
            let mut to = y;
            while to > 1 && self.store.get(c.0, to - 1, c.2).is_some_and(|b| matches!(fast()[id(b) as usize].kind, block::Kind::Air | block::Kind::Liquid | block::Kind::Plant)) {
                to -= 1;
            }
            if to == y {
                break;
            }
            space::put(&self.store, c.0, y, c.2, AIR);
            space::put(&self.store, c.0, to, c.2, s);
            self.changed((c.0, y, c.2));
            self.changed((c.0, to, c.2));
            // (and whoever has put a table on it finds it down there as well)
            self.settle_props((c.0, y, c.2));
            y += 1;
        }
    }

    /// Furniture whose floor has gone comes down to the next one.
    fn settle_props(&mut self, c: (i32, i32, i32)) {
        self.let_down(c, STONE);
    }
    /// The same where it was not a whole block, but cut to some shape, or a bench: whatever stood on that comes down with what is in it, on
    /// it and sitting on it. What hangs on a wall over it stays where it is.
    fn let_down(&mut self, c: (i32, i32, i32), was: State) {
        let store = self.store.clone();
        let Some(col) = store.col(c.0 >> 5, c.2 >> 5) else { return };
        let mut r = Reader::new(&store);
        let mut bs = vec![];
        boxes(was, space::links(was, &mut r, c.0, c.1, c.2), &mut bs);
        let bench = fast()[id(was) as usize].kind == block::Kind::Model;
        let stood = |q: &Prop| {
            let p = Vec3::from(q.pos) - Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32);
            // (on a bench a thing stands wherever there is a board to stand on)
            let on = |b: &[f32; 6]| (p.y - b[4]).abs() < 0.1 && p.x >= b[0] && p.x <= b[3] && p.z >= b[2] && p.z <= b[5];
            q.pos[0].floor() as i32 == c.0 && q.pos[2].floor() as i32 == c.2 && (bs.iter().any(on) || bench && first_board(was, p + Vec3::Y * 0.1, Vec3::NEG_Y).is_some_and(|d| d < 0.2))
        };
        let v: Vec<Prop> = col.read().props.iter().filter(|q| stood(q)).cloned().collect();
        for q in v {
            let h = space::ground(&mut r, q.pos[0], q.pos[1], q.pos[2]);
            if h > q.pos[1] - 0.2 {
                // (a rug from under a table: the cups on it do not so much as rattle)
                continue;
            }
            let Some(q) = self.lift_prop(q.id, c.0 >> 5, c.2 >> 5) else { continue };
            // (what is kept in a box goes by the cell it stands in)
            let (from, to) = ((c.0, q.pos[1].floor() as i32, c.2), (c.0, h.floor() as i32, c.2));
            let kept = if matches!(q.def().what, Use::Store(_)) && from != to { self.chests.remove(&from) } else { None };
            if let Some(b) = kept {
                let there = self.chests.entry(to).or_insert_with(|| Bag::sized(b.slots.len()));
                let over: Vec<Stack> = b.slots.into_iter().flatten().filter_map(|s| there.add(s)).collect();
                for s in over {
                    self.drop_at(s, Vec3::new(q.pos[0], h + 0.4, q.pos[2]), Vec3::Y);
                }
            }
            self.stand_prop(Prop { pos: [q.pos[0], h, q.pos[2]], ..q.clone() });
            let mut dice = self.rng.fork("settle");
            self.tumble(&q, &mut dice);
            self.unseat(&q);
        }
    }

    pub fn changed(&mut self, c: (i32, i32, i32)) {
        self.events.push(Event::Block { x: c.0, y: c.1, z: c.2 });
        self.wake_water(c);
    }

    /// Put a block from the hand into the world. `turn` is the yaw of whoever places it.
    pub fn build(&mut self, a: &Aim, item: u16, form: u16, turn: f32) -> bool {
        self.build_at(a, item, form, turn).is_some()
    }
    /// The same out of a stack: how it has been cut, what it was bred from and what has been done to better it all go down with it.
    pub fn build_with(&mut self, a: &Aim, s: &Stack, form: u16, turn: f32) -> bool {
        let Some(c) = self.build_at(a, s.id, if s.cut != 0 { s.cut as u16 } else { form }, turn) else { return false };
        if s.id == SAPLING {
            self.sow(c, s.data);
        } else if BLOCKS[s.id as usize].kind == block::Kind::Model {
            // (and whatever stood there before took its own with it)
            let g = s.data.min(super::rooms::GRADES.len() as u32 - 1) as u8;
            if g > 0 { self.grades.insert(c, g) } else { self.grades.remove(&c) };
        }
        true
    }
    /// Into which cell it went, if it did.
    fn build_at(&mut self, a: &Aim, item: u16, form: u16, turn: f32) -> Option<(i32, i32, i32)> {
        let Aim::Block { cell, next, state, at, normal, .. } = a else { return None };
        if item == 0 || item >= PROP0 {
            return None;
        }
        let b = &BLOCKS[item as usize];
        // (a torch or a door has no shape but its own, whichever is chosen)
        let form = if matches!(b.kind, block::Kind::Mat | block::Kind::Glass) { form } else { 0 };
        // grass and snow give way to what is put on them, and so does what grows in the sea
        let soft = matches!(fast()[id(*state) as usize].kind, block::Kind::Plant | block::Kind::Layer | block::Kind::Vine) || sea_grown(*state);
        let c = if soft { *cell } else { *next };
        let here = self.store.get(c.0, c.1, c.2);
        if form == SHEET_FORM && block::cut(*state) == block::SHEET && normal.y.abs() < 0.5 {
            // (not on top of one that is there already, a step out from the wall)
            return None;
        }
        if form == SHEET_FORM && here.is_some_and(|h| id(h) == item && matches!(meta(h) & 31, 22..=25)) {
            // there is one in this corner, on the other wall: now there are two
            let was = here.map_or(0, |h| (meta(h) & 31) - shape::PLATE) as usize;
            let new = (0..4).find(|k| normal.y.abs() < 0.5 && DIR[*k] == (-normal.x as i32, -normal.z as i32))?;
            let first = if (was + 1) % 4 == new { was } else if (new + 1) % 4 == was { new } else { return None };
            let s = st(item, shape::PLATE_L + first as u16);
            space::put(&self.store, c.0, c.1, c.2, s);
            self.changed(c);
            self.events.push(Event::Sound { name: dig_sound(s), at: Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5), loud: 0.5 });
            self.me().practise(Skill::Build, 0.02);
            self.soc.mine.insert((c.0 >> 2, c.2 >> 2));
            return Some(c);
        }
        if !here.is_some_and(|s| matches!(fast()[id(s) as usize].kind, block::Kind::Air | block::Kind::Plant | block::Kind::Liquid | block::Kind::Layer | block::Kind::Vine)) {
            return None;
        }
        if sea_grown(st(item, 0)) && !here.is_some_and(|h| h == WATER || sea_grown(h)) {
            // (it brings no water of its own)
            return None;
        }
        // what lines a wall goes on the wall it was pressed against, and otherwise on the one that is faced
        let d = facing(turn);
        let d = if matches!(form, 3 | SHEET_FORM) && normal.y.abs() < 0.5 { (0..4).find(|k| DIR[*k] == (-normal.x as i32, -normal.z as i32)).unwrap_or(d) } else { d };
        let up = at.y - at.y.floor() > 0.5;
        let s = match b.kind {
            block::Kind::Mat | block::Kind::Glass => st(item, shaped(form, d, up && normal.y < 0.5 || normal.y < -0.5)),
            block::Kind::Door => {
                let u = (c.0, c.1 + 1, c.2);
                if !self.store.get(u.0, u.1, u.2).is_some_and(|s| s == AIR) {
                    return None;
                }
                space::put(&self.store, u.0, u.1, u.2, st(item, d as u16 | 8));
                self.changed(u);
                st(item, d as u16)
            }
            block::Kind::Ladder | block::Kind::Vine => {
                if normal.y.abs() > 0.5 {
                    return None;
                }
                // hangs on the side it was pressed against
                let n = (0..4).find(|k| DIR[*k] == (-normal.x as i32, -normal.z as i32)).unwrap_or(0);
                st(item, n as u16)
            }
            block::Kind::Model => st(item, ((d + 2) % 4) as u16 | (self.soc.p(PLAYER).culture as u16) << 2),
            _ => st(item, 0),
        };
        // not where somebody is standing
        if !passable(s) {
            let (lo, hi) = (Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32), Vec3::new(c.0 as f32 + 1.0, c.1 as f32 + 1.0, c.2 as f32 + 1.0));
            if self.shades.iter().any(|q| !q.kept && q.pos.x + 0.22 > lo.x && q.pos.x - 0.22 < hi.x && q.pos.z + 0.22 > lo.z && q.pos.z - 0.22 < hi.z && q.pos.y < hi.y - 0.02 && q.pos.y + q.tall > lo.y) {
                return None;
            }
        }
        space::put(&self.store, c.0, c.1, c.2, s);
        self.changed(c);
        self.events.push(Event::Sound { name: dig_sound(s), at: Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5), loud: 0.5 });
        self.me().practise(Skill::Build, 0.02);
        // (nobody builds a house on somebody else's wall)
        self.soc.mine.insert((c.0 >> 2, c.2 >> 2));
        Some(c)
    }

    /// Stand furniture or set down a cup.
    pub fn stand_prop(&mut self, mut q: Prop) -> bool {
        let (cx, cz) = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        let Some(c) = self.store.col(cx, cz) else { return false };
        if q.id == 0 {
            self.next_prop += 1;
            q.id = self.next_prop;
        }
        let at = q.pos;
        if q.seed != 0 && super::wrought::wares::is_fixture_prop(q.kind) {
            // (whoever is in it is in that from now on, and can be spoken to where it stands)
            self.soc.stands_there_now(q.seed, q.id, at);
        }
        if super::drive::is_vehicle(q.kind) {
            // set down as furniture, it stands on its own wheels from then on
            c.write().wheels.push(q);
            c.write().edited = true;
            self.yard_t = 0.0;
            return true;
        }
        {
            let mut c = c.write();
            c.props.push(q);
            c.version += 1;
            c.ground += 1;
            c.edited = true;
        }
        self.changed((at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32));
        true
    }
    /// Take a prop out of the world.
    pub fn lift_prop(&mut self, id: u32, cx: i32, cz: i32) -> Option<Prop> {
        let c = self.store.col(cx, cz)?;
        let q = {
            let mut c = c.write();
            let i = c.props.iter().position(|q| q.id == id)?;
            let q = c.props.remove(i);
            c.version += 1;
            c.ground += 1;
            // (a bill off a wall is nobody's work, and the wall is as it was)
            c.edited |= !super::papers::hung(q.id);
            q
        };
        self.taken_away(&q);
        self.changed((q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32));
        Some(q)
    }
    /// Does it still stand there?
    pub fn has_prop(&self, q: &Prop) -> bool {
        self.store.col((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5).is_some_and(|c| c.read().props.iter().any(|x| x.id == q.id))
    }
    pub(super) fn refill(&mut self, q: &Prop, fill: f32) {
        let (cx, cz) = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        if let Some(c) = self.store.col(cx, cz) {
            let mut c = c.write();
            if let Some(p) = c.props.iter_mut().find(|p| p.id == q.id) {
                p.fill = fill;
            }
            c.version += 1;
            c.edited = true;
        }
        self.changed((q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32));
    }

    // ------------------------------------------------------------- using

    /// Eat, drink, bandage, or otherwise use up one of what is in a slot.
    pub fn consume(&mut self, slot: usize) -> Option<String> {
        let s = self.me().bag.slots.get(slot)?.clone()?;
        let msg = match s.def().kind {
            What::Food { .. } if s.drained() => return Some(format!("There is nothing left in the {}.", s.name().trim_start_matches("empty "))),
            What::Food { food, water, wake, drunk } => {
                // what comes in a cup or on a plate goes down in two halves
                let dish = item::prop_of(s.id);
                let k = if dish.is_some() { s.data.min(50) as f32 / 100.0 } else { 1.0 };
                let q = self.me();
                q.need.food = (q.need.food + food * k).min(1.0);
                q.need.water = (q.need.water + water * k).min(1.0);
                q.need.sleep = (q.need.sleep + wake * 0.4 * k).clamp(0.0, 1.0);
                let grown = q.pheno().med.alcohol;
                q.body.drunk = (q.body.drunk + drunk * grown * k).clamp(0.0, 1.0);
                q.mood.joy = (q.mood.joy + 0.08 * k).min(1.0);
                if s.q >= 4 {
                    q.body.toxin += 0.12 * k;
                }
                self.events.push(Event::Sound { name: if water > food { "drink" } else { "eat" }, at: self.you.pos + Vec3::Y * 1.5, loud: 0.4 });
                let left = s.data.saturating_sub(50);
                if let Some(d) = dish {
                    let cup = matches!(props::DEFS[d as usize].what, Use::Drink(..));
                    let rest = if left > 0 || cup { Some(Stack { n: 1, data: left, ..s.clone() }) } else { props::DEFS[d as usize].tags.contains(&"dish").then(|| Stack { data: 1, make: s.make, ..Stack::new(goods(p::PLATE), 1) }) };
                    self.take_from(slot);
                    if let Some(r) = rest {
                        let b = &mut self.me().bag.slots[slot];
                        if b.is_none() { *b = Some(r) } else { self.give(r) }
                    }
                    return Some(format!("{} {} the {}", if water > food { "Drank" } else { "Ate" }, if left > 0 { "half" } else { "the last of" }, s.name()));
                }
                format!("{} the {}", if water > food { "Drank" } else { "Ate" }, s.name())
            }
            What::Heal(m) => {
                let k = self.me().skill(Skill::Medicine);
                let ok = self.me().body.treat(m, k, None, None);
                self.me().practise(Skill::Medicine, 0.3);
                if !ok && !matches!(m, Med::Painkiller | Med::Stimulant) {
                    return Some("Nothing it would help.".into());
                }
                format!("Used the {}", s.name())
            }
            _ => return None,
        };
        self.me().bag.take(s.id, 1);
        Some(msg)
    }

    /// Carry out a verb on whatever is being looked at.
    pub fn enact(&mut self, v: Verb, a: &Aim) -> Then {
        if v == Verb::Send {
            return self.sends_somebody(a);
        }
        if let Some(t) = self.does_with_a_head(v, a) {
            return t;
        }
        match a {
            Aim::Person { id, .. } => self.with_person(v, *id),
            Aim::Prop { prop, at, .. } => match self.pointed_at(prop, *at).filter(|_| matches!(v, Verb::Take | Verb::Steal)) {
                Some(w) => self.off_the_wall(prop, &w),
                None => self.with_prop(v, prop),
            },
            Aim::Thing { id, .. } => {
                // whose was it? If they are there to see it go, and it is not lying there because of a quarrel, they mind
                let whose = self.things.iter().find(|t| t.id == *id).filter(|t| t.stack.owner > PLAYER).map(|t| (t.stack.owner, t.stack.value()));
                // (one that people tell each other about has a name, and not an article)
                let arm = self.things.iter().find(|t| t.id == *id).filter(|t| item::stays(t.stack.id)).map(|t| format!("{}{}", if t.stack.piece.is_some_and(|p| p.story != 0) { "" } else { "the " }, t.stack.name()));
                if !self.bagged_up(*id) {
                    return Then::Say("There is no room for it.".into());
                }
                if let Some((who, worth)) = whose.filter(|w| self.soc.p(w.0).alive() && self.get(w.0).is_some_and(|a| !a.react.urgent())) {
                    self.caught(who, worth);
                }
                arm.map_or(Then::Nothing, |n| Then::Say(format!("You pick up {n}.")))
            }
            Aim::Block { cell, state, .. } => self.with_block(v, *cell, *state),
            Aim::Beast { id, .. } => self.with_beast(v, *id),
            Aim::Wheels { id, side, .. } => self.with_vehicle(v, *id, *side),
            Aim::Nest { what, .. } => self.with_nest(v, *what),
            Aim::None => Then::Nothing,
        }
    }

    fn with_beast(&mut self, v: Verb, id: Id) -> Then {
        let said = match v {
            Verb::Gather => self.gather_from(id),
            Verb::Feed => {
                let food = self.soc.p(PLAYER).bag.iter().map(|s| s.id).filter(|i| matches!(item::def(*i).kind, What::Food { .. })).collect::<Vec<_>>();
                // offer what it will eat, if there is any of that
                let diet = self.beast(id).map(|c| c.kind().diet);
                let meat = |i: u16| i == goods(p::MEAT) || i == goods(p::FISH) || i == goods(p::HAM);
                let best = food.iter().copied().find(|i| meat(*i) == (diet == Some(super::beast::Diet::Meat))).or(food.first().copied());
                let Some(i) = best else { return Then::Nothing };
                let before = self.beast(id).map_or(0.0, |c| c.fed);
                let said = self.feed(id, i);
                if self.beast(id).is_some_and(|c| c.fed != before) {
                    self.me().bag.take(i, 1);
                    self.events.push(Event::Sound { name: "eat", at: self.you.pos + Vec3::Y * 0.6, loud: 0.5 });
                }
                self.me().practise(Skill::Animals, 0.5);
                said
            }
            _ => {
                self.me().need.comfort = (self.me().need.comfort + 0.05).min(1.0);
                self.me().need.company = (self.me().need.company + 0.05).min(1.0);
                let me = self.you.pos;
                self.beast_mut(id).map(|c| {
                    let shy = c.trust < 0.25 && c.owner != PLAYER;
                    if shy && super::beast::nature(c.kind).dread > 0.3 {
                        // that was a mistake
                        (c.alarm, c.urge, c.t) = (0.8, super::beast::Urge::Alert(me), 2.4);
                        c.trust = 0.0;
                        return format!("The {} shows you every tooth it has.", c.kind().name);
                    }
                    if shy { c.trust = (c.trust - 0.02).max(0.0) } else { c.trust = (c.trust + 0.05).min(1.0) }
                    if shy { format!("The {} shies away.", c.kind().name) } else { format!("The {} leans into it.", c.kind().name) }
                })
            }
        };
        said.map_or(Then::Nothing, Then::Say)
    }

    fn with_person(&mut self, v: Verb, id: Id) -> Then {
        // (one talks to the air)
        if matches!(v, Verb::Talk | Verb::Trade | Verb::Comfort) && self.overlooks_you(id) { return Then::Say(format!("{} looks straight through you. There is nobody where you stand.", if self.soc.p(id).bare_faced() { "It" } else { "He" })) }
        let now = self.soc.clock.t;
        match v {
            Verb::Talk => Then::OpenTalk(id),
            Verb::Undo | Verb::Cut => self.gets_her_out(id),
            Verb::Watch => {
                let v = self.looks_closely_at(id);
                self.mail.push((id, Msg::Say { from: PLAYER, topic: super::talk::Topic::Stare, secs: 1.0 }));
                Then::Say(if v.is_empty() { "He blinks, he breathes, and he goes red. There is nothing the matter with him but the way you look at him.".into() } else { v[self.rng.below(v.len())].to_string() })
            }
            Verb::Unmask => {
                let given = self.soc.p(id).given.clone();
                if self.drops_his_face(id) { Then::Say("There is an edge. You get your nails under it, and pull.".into()) } else { Then::Say(format!("It is {given}'s own.")) }
            }
            Verb::LetDown => match self.soc.p(id).fast {
                Some(super::fast::By::Stand(prop)) => { self.down_from_the_stand(prop, PLAYER); Then::Nothing }
                _ => Then::Nothing,
            },
            Verb::Trade => {
                let l = self.soc.p(id).post.map(|p| (p.town, p.lot));
                if let Some(no) = l.and_then(|l| self.soc.turned_away(PLAYER, l)) {
                    self.mail.push((id, Msg::Say { from: PLAYER, topic: super::talk::Topic::NotLikeThat(no), secs: 0.0 }));
                    return Then::Nothing;
                }
                Then::OpenTrade(id)
            }
            Verb::Coat => {
                let Some(g) = self.soc.take_coat(id) else { return Then::Say("There is nothing there to take.".into()) };
                let (what, name) = (g.def().name, self.soc.p(id).given.clone());
                let left = self.me().bag.add(super::item::Stack::garment(g));
                if let Some(s) = left {
                    // (no room for it: it stays where it was)
                    if let Some(g) = s.wear { self.soc.p_mut(id).wear.put(g); }
                    return Then::Say("You have nowhere to put it.".into());
                }
                let k = self.soc.p(id).look_key();
                if let Some(a) = self.get_mut(id) {
                    a.look_key = k;
                    a.dress.t = 0.0;
                    a.feel("fear", 0.4);
                }
                let at = self.you.pos;
                let seen = self.onlookers(&[PLAYER]);
                let awake = self.soc.p(id).body.conscious();
                self.soc.wrong(if awake { Deed::Robbed } else { Deed::Stole }, PLAYER, id, -0.6, at.into(), &seen);
                Then::Say(format!("You take the {what} off {name}."))
            }
            Verb::Bench => self.mends_for_one(id).map_or(Then::Nothing, |lot| Then::OpenWorks { lot, page: 0 }),
            Verb::Search => Then::OpenBox(Box_::Person(id)),
            Verb::Patch => Then::Say(self.patch(PLAYER, id).unwrap_or_else(|e| e)),
            Verb::Tend => {
                let mut k = self.me().skill(Skill::Medicine);
                let mut used = 0;
                // (a hand that has sewn all its life does it better than most, and wants no kit for it)
                if let Some(h) = self.helped(PLAYER, super::wrought::wares::Does::Close) {
                    k = k.max(h.much);
                    if self.soc.p_mut(id).body.treat(Med::Suture, k, None, None) {
                        used += 1;
                        self.soc.is_used(h.no, PLAYER);
                    }
                }
                for m in [TOURNIQUET, ANTISEPTIC, SUTURES, BANDAGE, SPLINT, PAINKILLER, HERBS] {
                    if self.me().bag.count(m) > 0 {
                        if let What::Heal(d) = item::def(m).kind {
                            if self.soc.p_mut(id).body.treat(d, k, None, None) {
                                self.me().bag.take(m, 1);
                                used += 1;
                            }
                        }
                    }
                }
                self.me().practise(Skill::Medicine, 1.0);
                if used == 0 {
                    return Then::Say("You have nothing that would help.".into());
                }
                let town = self.soc.p(id).town;
                self.soc.deed(Deed::Healed, PLAYER, id, town, None, String::new());
                if let Some(a) = self.get_mut(id) {
                    a.feel("joy", 0.4);
                    a.feel("surprise", 0.2);
                }
                Then::Say(format!("You see to {} as best you can.", self.soc.p(id).given))
            }
            Verb::Free if self.could_be_let_down(id) => match self.lets_down(id, PLAYER) {
                Ok(()) => Then::Say(format!("You undo the cuffs. {} is down.", self.soc.p(id).given)),
                Err(e) => Then::Say(e),
            },
            Verb::Free => {
                self.soc.live.remove(&id);
                self.soc.free(id, PLAYER);
                self.soc.live.insert(id);
                if let Some(a) = self.get_mut(id) {
                    a.bound = Bound::Free;
                    a.feel("joy", 0.8);
                    a.react = React::Follow { who: PLAYER };
                }
                self.soc.p_mut(id).follows = PLAYER;
                Then::Say(format!("{} is free, and staying close to you.", self.soc.p(id).given))
            }
            Verb::Comfort if self.soc.live_wire(id) => Then::Say(self.takes_hold(PLAYER, id)),
            Verb::Comfort if self.soc.p(id).masked() => {
                // (one lays a hand on his shoulder, and takes it away again)
                self.heard_of_nests = true;
                if let Some(m) = self.soc.p_mut(id).cuckoo.as_mut().and_then(|c| c.mask.as_mut()) { *m.doubts.entry(PLAYER).or_insert(0.0) += 0.5; }
                Then::Say("Through his coat he is as cold as a pump handle.".into())
            }
            Verb::Comfort => {
                self.mail.push((id, Msg::Felt(Felt { part: Part::UpArmR, by: PLAYER, force: 0.2, t: 0.0, kind: Feel::Pat })));
                let like = self.soc.p(id).tie(PLAYER).map_or(0.0, |t| t.like);
                let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
                t.like = (t.like + if like > 0.1 { 0.02 } else { -0.02 }).clamp(-1.0, 1.0);
                let q = self.soc.p_mut(id);
                if like > 0.1 {
                    q.mood.sadness *= 0.7;
                    q.mood.grief *= 0.85;
                    q.mood.fear *= 0.8;
                }
                Then::Nothing
            }
            Verb::Shove => {
                let dir = Vec3::new(self.you.look.x, 0.0, self.you.look.z).normalize_or_zero();
                self.mail.push((id, Msg::Felt(Felt { part: Part::Chest, by: PLAYER, force: 3.2, t: 0.0, kind: Feel::Bump })));
                let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
                t.like = (t.like - 0.08).max(-1.0);
                let hot = self.soc.p_mut(id).pheno().temper.aggro > 0.9 && self.soc.p(id).adult(&self.soc.clock);
                if let Some(a) = self.get_mut(id) {
                    a.vel += dir * 4.0;
                    a.feel("anger", 0.35);
                    a.chat = None;
                    if hot {
                        a.react = React::Fight { foe: PLAYER, t: 0.0 };
                    }
                }
                self.events.push(Event::Strike { who: id, part: Part::Chest, dir, force: 0.1, how: How::Blunt, at: Vec3::ZERO });
                Then::Nothing
            }
            Verb::Bind => {
                let with = if self.me().bag.take(CUFFS, 1) > 0 { Bound::Cuffed } else if self.me().bag.take(ROPE_COIL, 1) > 0 { Bound::Tied } else { return Then::Say("Nothing to bind them with.".into()) };
                if !self.soc.p(id).adult(&self.soc.clock) {
                    self.give(Stack::new(if with == Bound::Cuffed { CUFFS } else { ROPE_COIL }, 1));
                    return Then::Say("No. Not a child.".into());
                }
                let at = self.get(id).map_or(self.you.pos, |a| a.pos);
                if let Some(a) = self.get_mut(id) {
                    a.bound = with;
                    a.react = React::Follow { who: PLAYER };
                    a.feel("fear", 0.4);
                }
                self.taken(id, PLAYER);
                if self.soc.p(id).wanted < 6.0 {
                    let seen = self.onlookers(&[PLAYER, id]);
                    if self.soc.p(id).made() { self.soc.made_fast(PLAYER, id, at.into(), &seen) } else { self.soc.wrong(Deed::Seized, PLAYER, id, -0.9, at.into(), &seen); }
                }
                Then::Nothing
            }
            _ => Then::Nothing,
        }
    }

    fn with_prop(&mut self, v: Verb, q: &Prop) -> Then {
        let d = &props::DEFS[q.kind as usize];
        let (cx, cz) = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        let at = Vec3::from(q.pos);
        let h = || props::rest_height(q.kind, q.culture, q.tier);
        if q.kind == p::BLOSSOM {
            return match v {
                Verb::Cross => Then::Say(self.pollinate(q.id)),
                Verb::Take => {
                    if let Some(s) = self.cut(q.id) {
                        self.events.push(Event::Sound { name: "leaves", at, loud: 0.5 });
                        self.give(s);
                    }
                    Then::Nothing
                }
                _ => {
                    self.me().need.fun = (self.me().need.fun + 0.04).min(1.0);
                    let s = self.bed(q.id).and_then(|b| self.soc.strain(b.strain)).cloned();
                    Then::Say(s.map_or("A flower somebody planted, and lost track of.".into(), |s| {
                        let b = crate::genome::Bloom::of(&s.genes);
                        let scent = ["no scent at all", "a faint scent", "a scent that carries"][(b.scent * 2.9) as usize];
                        let from = if s.from[0] != 0 { format!(" Raised from {} and {}.", self.soc.strain(s.from[0]).map_or("", |x| &x.name), self.soc.strain(s.from[1]).map_or("", |x| &x.name)) } else { " Wild stock.".into() };
                        format!("{}, with {scent}.{from}", s.name)
                    }))
                }
            };
        }
        match v {
            Verb::Take | Verb::Steal => {
                let owner = self.whose(q);
                // (a trunk does not go into a bag with things in it: they are on the floor)
                let kept = self.emptied(q);
                if let Some(q) = self.lift_prop(q.id, cx, cz) {
                    // (an empty cup is still a cup, and a gilt one is still gilt)
                    let mut s = self.bagged(&q);
                    self.bind_text(&mut s, &q);
                    let worth = s.value();
                    self.give(s);
                    self.events.push(Event::Sound { name: "pop", at, loud: 0.4 });
                    for s in kept {
                        self.drop_at(s, at + Vec3::Y * 0.4, Vec3::Y * 1.2);
                    }
                    let mut dice = self.rng.fork("take");
                    self.tumble(&q, &mut dice);
                    self.unseat(&q);
                    if owner != 0 {
                        self.caught(owner, worth);
                    }
                }
                Then::Nothing
            }
            Verb::Sit if matches!(d.what, Use::Sit(_)) => {
                self.nook = Some((q.kind, at));
                Then::SitAt { at, yaw: q.yaw, h: h() }
            }
            Verb::Sleep => {
                self.nook = Some((q.kind, at));
                Then::SleepAt { at, yaw: q.yaw, h: h() }
            }
            Verb::Eat | Verb::Drink => {
                let (food, water, wake, drunk) = match d.what { Use::Eat(f) => (f, 0.02, 0.0, 0.0), Use::Drink(w, k, a) => (0.02, w, k, a), _ => return self.handle(v, q) };
                let owner = self.whose(q);
                // out of a cup in two swallows; a well does not get any emptier
                let bite = if d.carry { q.fill.min(0.5) } else { 0.5 };
                let m = self.me();
                m.need.food = (m.need.food + food * bite).min(1.0);
                m.need.water = (m.need.water + water * bite).min(1.0);
                m.need.sleep = (m.need.sleep + wake * bite * 0.4).clamp(0.0, 1.0);
                let grown = m.pheno().med.alcohol;
                m.body.drunk = (m.body.drunk + drunk * bite * grown).min(1.0);
                m.mood.joy = (m.mood.joy + 0.04).min(1.0);
                let left = q.fill - bite;
                self.events.push(Event::Sound { name: if v == Verb::Eat { "eat" } else { "drink" }, at, loud: 0.5 });
                match d.what {
                    Use::Drink(..) if !d.carry => self.start(q, 4.0),
                    // what came on a plate leaves the plate
                    Use::Eat(_) if left <= 0.01 && d.carry => {
                        if let Some(q) = self.lift_prop(q.id, cx, cz).filter(|_| d.tags.contains(&"dish")) {
                            let k = props::choose("plate", q.culture, q.tier, &[], &mut self.rng.fork("plate"), &|_| true).unwrap_or(p::PLATE);
                            self.stand_prop(Prop { id: 0, kind: k, fill: 0.0, ..q });
                        }
                    }
                    _ => self.refill(q, if left <= 0.01 { 0.0 } else { left }),
                }
                if owner != 0 {
                    self.caught(owner, 1.0);
                }
                Then::Nothing
            }
            _ => self.handle(v, q),
        }
    }

    /// Does the player need nobody's leave to turn the key there? A bolt keeps people out, not in; and what is one's own is one's own.
    pub fn has_key(&self, c: (i32, i32, i32)) -> bool {
        let Some(l) = self.soc.land.lot_at(c.0, c.2) else { return false };
        let me = self.soc.p(PLAYER);
        let mine = self.soc.lots.get(&l).is_some_and(|f| f.owner == PLAYER) || [me.home, me.post].iter().flatten().any(|h| (h.town, h.lot) == l);
        let y = self.you.pos;
        // (and what somebody's hand has opened for years it opens still, at any hour)
        mine || self.soc.opens_that(PLAYER, l).is_some() || self.soc.land.lot_at(y.x.floor() as i32, y.z.floor() as i32) == Some(l) && self.roofed(y) && (!self.soc.only_looks_in(PLAYER, l, y) || { let k = self.soc.way_out(l); c.0 >= k[0] && c.2 >= k[1] && c.0 < k[2] && c.2 < k[3] })
    }
    fn with_block(&mut self, v: Verb, c: (i32, i32, i32), s: State) -> Then {
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5);
        match v {
            Verb::Open | Verb::Close => {
                if v == Verb::Open && meta(s) & 16 != 0 {
                    if !self.has_key(c) {
                        return Then::Nothing;
                    }
                    super::space::latch(&self.store, c.0, c.1, c.2, false);
                    self.events.push(Event::Sound { name: "click", at, loud: 0.5 });
                    self.a_door_it_knows(c);
                }
                self.swing(c, v == Verb::Open);
                Then::Nothing
            }
            Verb::Knock => {
                self.events.push(Event::Sound { name: "knock", at, loud: 0.8 });
                self.noises.push(Noise { at, loud: 16.0, by: PLAYER, dire: false, plea: Plea::None });
                if self.answers_the_door(at) {
                    // (there is somebody in the wall whose work that is, and it is they who call whoever is in)
                    return Then::Nothing;
                }
                let eye = self.you.eye;
                let inside = self.near(at, 14.0).find(|q| q.kind == Being::Person && !q.head).map(|q| q.id);
                if let Some(w) = inside {
                    if let Some(a) = self.get_mut(w) {
                        let to = at;
                        // they come down, turn the key, and see who it is
                        a.plan.push_front(Step::Wait(3.0));
                        a.plan.push_front(Step::Face(eye));
                        a.plan.push_front(Step::Lock { cell: c, shut: false });
                        a.plan.push_front(Step::Go { to, ok: 1.4, pace: Pace::Walk });
                    }
                }
                Then::Say(if inside.is_some() { "Footsteps, somewhere inside.".into() } else { "Nobody answers.".into() })
            }
            Verb::Pick => {
                let hand = self.soc.helped(PLAYER, super::wrought::wares::Does::Pick);
                if self.me().bag.count(LOCKPICK) == 0 && hand.is_none() {
                    return Then::Say("You would need a lockpick.".into());
                }
                let k = self.me().skill(Skill::Stealth);
                let own = 0.35 + 0.6 * k;
                // (a thumb that has been filed thin does not snap)
                if let Some(h) = hand.filter(|h| h.much > own || self.soc.p(PLAYER).bag.count(LOCKPICK) == 0) {
                    return self.a_thumb_in_the_lock(c, at, h);
                }
                let ok = self.rng.chance(own);
                self.me().practise(Skill::Stealth, 1.0);
                self.events.push(Event::Sound { name: "click", at, loud: 0.5 });
                if !ok {
                    self.me().bag.take(LOCKPICK, 1);
                    return Then::Say("The pick snaps.".into());
                }
                space::latch(&self.store, c.0, c.1, c.2, false);
                let o = self.landlord(c.0, c.2);
                if o != 0 {
                    self.caught(o, 3.0);
                }
                Then::Say("It gives.".into())
            }
            Verb::Store => Then::OpenBox(match self.soc.land.lot_at(c.0, c.2) { Some((t, l)) if !self.chests.contains_key(&c) => Box_::Lot(t, l), _ => Box_::Chest(c.0, c.1, c.2) }),
            Verb::Craft => {
                self.at_bench = Some(c);
                if let Some(t) = self.reckon(c) {
                    self.toast(Tone::Word, t);
                }
                Then::OpenBench(id(s))
            }
            Verb::Sleep => Then::SleepAt { at: at - Vec3::Y * 0.5, yaw: -((meta(s) & 3) as f32) * std::f32::consts::FRAC_PI_2, h: 0.45 },
            Verb::Harvest => {
                for d in item::drops(s, &mut self.rng) {
                    self.give(d);
                }
                if id(s) != BERRY_BUSH {
                    // the plot is sown again from the same handful
                    space::put(&self.store, c.0, c.1, c.2, st(id(s), 0));
                    self.sow(c, 0);
                } else {
                    space::put(&self.store, c.0, c.1, c.2, AIR);
                }
                self.changed(c);
                self.me().practise(Skill::Farm, 0.4);
                let o = self.landlord(c.0, c.2);
                if o != 0 {
                    self.caught(o, 2.0);
                }
                Then::Nothing
            }
            Verb::Read => Then::OpenBoard,
            Verb::Raise | Verb::Lower => {
                self.work_gate(c);
                Then::Nothing
            }
            Verb::Pull => {
                self.events.push(Event::Sound { name: "click", at, loud: 0.8 });
                Then::Say(if self.pull_lever(c) > 0 { "Something heavy moves.".into() } else { "It clunks. Nothing near enough was listening.".into() })
            }
            _ => Then::Nothing,
        }
    }

    // ------------------------------------------------------------- making

    /// Everything a bench offers, and whether the bag can supply it. At a counter, an altar or a till there is nothing to be made; but in creative
    /// mode nobody asks for a trade, and there one can make whatever is made at any bench.
    pub fn recipes(&self, bench: block::Id) -> Vec<(usize, bool)> {
        let bag = &self.soc.p(PLAYER).bag;
        let any = self.creative && bench != 0 && item::made_at(bench).next().is_none();
        RECIPES.iter().enumerate().filter(|(_, r)| r.station == bench || any && r.station != 0).map(|(i, r)| (i, r.take.iter().all(|(id, n)| bag.enough(*id) >= *n as u32))).collect()
    }
    /// How well the player does something of the sort at a bench: in creative mode, like a master of it.
    fn deft(&mut self, s: Skill) -> f32 {
        if self.creative { 1.0 } else { self.me().skill(s) }
    }
    pub fn make(&mut self, recipe: usize) -> bool {
        if recipe >= MEND {
            return self.mend_arm(recipe - MEND);
        }
        let Some(r) = RECIPES.get(recipe) else { return false };
        if !r.take.iter().all(|(id, n)| self.soc.p(PLAYER).bag.enough(*id) >= *n as u32) {
            return false;
        }
        for (id, n) in r.take {
            self.me().bag.spend(*id, *n);
        }
        let skill = self.deft(r.skill);
        let g = if r.station == 0 { 0.0 } else { self.at_bench.map_or(0, |c| self.grade(c) + self.lent_a_hand(c)) as f32 };
        let mut s = Stack::new(r.make.0, r.make.1);
        if let Some(c) = class_of(s.id) {
            s = self.smithed(c, skill, g);
        } else if s.def().stack == 1 {
            // a first knife is rarely a good one, but a good bench forgives a lot
            s.q = (3.4 - skill * 2.8 - g * 0.55 + self.rng.normal(0.0, 0.5)).round().clamp(1.0, 5.0) as u8;
        } else if self.rng.chance(skill * 0.4 + g * 0.15) {
            s.n += 1;
        }
        self.me().practise(r.skill, r.secs * 0.12);
        self.give(s);
        true
    }
    /// A weapon off one's own bench, with nothing in it. It is rough work to begin with; later it is what one's own
    /// people are known for.
    fn smithed(&mut self, c: Class, skill: f32, bench: f32) -> Stack {
        let grade = (skill * 2.8 + bench * 0.5 + self.rng.normal(0.0, 0.45)).round().clamp(0.0, 4.0) as u8;
        let culture = self.soc.p(PLAYER).culture;
        let own = Maker::of_people(culture).iter().map(|m| m.0).find(|m| m.can_make(c));
        let rough = [Maker::Nobody, Maker::Gutter, Maker::Tarnish, Maker::Hob].into_iter().find(|m| m.can_make(c));
        let by = if grade >= 2 { own.or(rough) } else { rough.or(own) }.or_else(|| Maker::ALL.iter().copied().find(|m| m.can_make(c))).unwrap_or(Maker::Nobody);
        let mut d = Dice::new(self.rng.next_u64());
        Stack { data: 0, ..Stack::armed(Piece::forge(by, c, grade, &mut d)) }
    }

    /// Weapons in the bag that somebody ought to see to, and what that takes here: what `make` calls it, which place
    /// in the bag it is, what is needed, and whether that is to hand. In one's lap one can clean and oil; at a bench
    /// one can put things right.
    pub fn mends(&self, bench: block::Id) -> Vec<(usize, usize, Vec<(u16, u16)>, bool)> {
        let bag = &self.soc.p(PLAYER).bag;
        let base = MEND + if bench == 0 { 0 } else { AT_BENCH };
        // (what was somebody is mended at any bench there is)
        let v = bag.slots.iter().enumerate().filter_map(|(i, s)| { let s = s.as_ref()?; mending(s, bench != 0).filter(|_| matches!(bench, 0 | ST_WORKBENCH | ST_ANVIL) || s.no() != 0).map(|need| (i, need)) });
        v.map(|(i, need)| { let can = need.iter().all(|(id, n)| bag.count(*id) >= *n as u32); (base + i, i, need, can) }).collect()
    }
    fn mend_arm(&mut self, k: usize) -> bool {
        let (bench, slot) = (k >= AT_BENCH, k % AT_BENCH);
        let bag = &self.soc.p(PLAYER).bag;
        let Some(need) = bag.slots.get(slot).and_then(|s| s.as_ref()).and_then(|s| mending(s, bench)) else { return false };
        if !need.iter().all(|(id, n)| bag.count(*id) >= *n as u32) {
            return false;
        }
        if let Some(no) = bag.slots[slot].as_ref().map(|s| s.no()).filter(|n| *n != 0) {
            return match self.soc.is_mended_at_a_bench(no, PLAYER) { Ok(t) => { self.toast(Tone::Word, t); true } Err(_) => false };
        }
        for (id, n) in &need {
            self.me().bag.take(*id, *n);
        }
        let skill = self.deft(Skill::Metal);
        let g = self.at_bench.filter(|_| bench).map_or(0, |c| self.grade(c) + self.lent_a_hand(c)) as f32;
        if let Some(s) = self.me().bag.slots[slot].as_mut() {
            let was = wear(s);
            let now = if bench { was.saturating_sub(38 + (40.0 * skill + 8.0 * g) as u8) } else { was.saturating_sub(14 + (14.0 * skill) as u8).max(LAP) };
            s.q = 1 + now / 21;
            if let Some(p) = &mut s.piece {
                p.worn = now;
            }
        }
        self.me().practise(Skill::Metal, 0.5);
        true
    }
    /// Lay things on the two-by-two of one's lap and see whether they are anything.
    pub fn lap(grid: &[Option<Stack>]) -> Option<usize> {
        let mut have: Vec<(u16, u32)> = vec![];
        for s in grid.iter().flatten() {
            match have.iter_mut().find(|h| h.0 == s.id) {
                Some(h) => h.1 += s.n as u32,
                None => have.push((s.id, s.n as u32)),
            }
        }
        if have.is_empty() {
            return None;
        }
        // (the largest thing it could be: a log less, and it might have been something smaller)
        let fits = |r: &&item::Recipe| r.station == 0 && r.take.len() == have.len() && r.take.iter().all(|(i, n)| have.iter().any(|h| item::will_do(*i, h.0) && h.1 >= *n as u32));
        let best = RECIPES.iter().filter(fits).max_by_key(|r| (r.take.iter().all(|(i, _)| have.iter().any(|h| h.0 == *i)), r.take.iter().map(|t| t.1).sum::<u16>()))?;
        RECIPES.iter().position(|r| std::ptr::eq(r, best))
    }

    /// Cut and sew a garment at a tailor's table.
    pub fn sew(&mut self, def: u16) -> bool {
        let (cloth, leather) = item::sewing_cost(def);
        let b = &self.soc.p(PLAYER).bag;
        if b.count(CLOTH) < cloth as u32 || b.count(LEATHER) < leather as u32 || b.count(THREAD) < 1 {
            return false;
        }
        for (i, n) in [(CLOTH, cloth), (LEATHER, leather), (THREAD, 1)] {
            self.me().bag.take(i, n);
        }
        let k = self.deft(Skill::Craft);
        let q = (3.2 - k * 2.6 + self.rng.normal(0.0, 0.5)).round().clamp(1.0, 5.0) as u8;
        let g = crate::body::wardrobe::Garment::make(def, q, &mut self.rng);
        self.me().practise(Skill::Craft, 1.0);
        self.give(Stack::garment(g));
        true
    }

    // ------------------------------------------------------------- buying and selling

    /// What someone has to sell: from the shelves they mind, or their own pockets.
    pub fn wares(&self, id: Id) -> Box_ {
        match self.soc.p(id).post {
            Some(p) if self.soc.lots.get(&(p.town, p.lot)).is_some_and(|f| folk::sells(f.trade) && (f.owner == id || f.staff.contains(&id))) => Box_::Lot(p.town, p.lot),
            _ => Box_::Person(id),
        }
    }
    /// What one of these costs to buy from them, or fetches when sold to them.
    pub fn price(&self, id: Id, s: &Stack, selling: bool) -> f32 {
        if let Some(l) = &s.lump {
            // (a part is not sold by the dozen, and what it fetches is what it would fetch at the yard)
            return self.soc.part_price(id, l, selling);
        }
        let town = self.soc.p(id).town as usize;
        // (there is one of it, and no market in it)
        let local = if s.no() != 0 { 1.0 } else { self.soc.towns[town].market.price(s.id) / s.def().value.max(0.01) };
        let like = self.soc.p(id).tie(PLAYER).map_or(0.0, |t| t.like);
        let mut k = self.soc.p(PLAYER).skill(Skill::Trade);
        if let Some(h) = self.soc.helped(PLAYER, super::wrought::wares::Does::Worth).filter(|h| h.will > super::wrought::acts::UNWILLING) {
            // (she clicks on one's wrist: take it, leave it, he is lying)
            k = (k + super::wrought::helps::haggles(&h)).min(1.0);
        }
        let greed = if self.soc.p(id).has_tag("greedy") { 0.12 } else { 0.0 };
        let base = s.value() * local.clamp(0.4, 3.5);
        if selling { (base * (0.52 + 0.22 * k + 0.12 * like - greed)).max(0.1) } else { (base * (1.32 - 0.26 * k - 0.16 * like + greed)).max(0.2) }
    }
    /// Is that something to hand to somebody of their age? (Drink, tobacco, weapons and the odd things are for the grown, whoever gives them.)
    pub fn may_have(&self, id: Id, item: u16) -> bool {
        self.soc.p(id).adult(&self.soc.clock) || !(super::wrought::wares::is_ware(item) || item::prop_of(item).is_some_and(crate::world::props::grown) || matches!(item::def(item).kind, What::Weapon(_) | What::Ammo) || matches!(item::def(item).kind, What::Food { drunk, .. } if drunk > 0.02))
    }
    pub const TOO_YOUNG: &'static str = "That is not for somebody their age.";


    /// Swap money for goods. Returns what went wrong, if anything did.
    pub fn deal(&mut self, id: Id, slot: usize, n: u16, selling: bool) -> Result<f32, String> {
        let shop = self.wares(id);
        let (from, to) = if selling { (Box_::Me, shop) } else { (shop, Box_::Me) };
        let Some(s) = self.open_box(from).slots.get(slot).and_then(|s| s.clone()) else { return Err("There is nothing there.".into()) };
        if s.locked() {
            return Err("That is round somebody's neck.".into());
        }
        if matches!(s.def().kind, What::Weapon(_) | What::Ammo) && !self.soc.p(PLAYER).adult(&self.soc.clock) {
            return Err("Not to somebody your age.".into());
        }
        if !self.may_have(if selling { id } else { PLAYER }, s.id) || s.no() != 0 && self.soc.too_young(if selling { id } else { PLAYER }) {
            return Err(if s.no() != 0 { super::wrought::NOT_FOR_YOU } else { Self::TOO_YOUNG }.into());
        }
        if !selling && self.soc.p(id).on_loan(&s) {
            return Err(format!("That is the town's. {} would have to answer for it.", self.soc.p(id).given));
        }
        let n = n.min(s.n).max(1);
        let bill = self.price(id, &s, selling) * n as f32;
        if selling {
            let purse = match shop { Box_::Lot(t, l) => self.soc.lots.get(&(t, l)).map_or(0.0, |f| f.coins), _ => self.soc.p(id).coins };
            if purse < bill {
                return Err(format!("{} cannot afford that.", self.soc.p(id).given));
            }
        } else if self.soc.p(PLAYER).coins < bill {
            return Err("You cannot afford that.".into());
        }
        let mut t = s.clone();
        t.n = n;
        t.trade();
        t.owner = 0;
        {
            let b = &mut self.open_box(from).slots[slot];
            if s.n <= n {
                *b = None;
            } else if let Some(b) = b {
                b.n -= n;
            }
        }
        if let Some(left) = self.open_box(to).add(t) {
            if to == Box_::Me {
                self.drop_at(left, self.you.pos + Vec3::Y, Vec3::ZERO);
            }
        }
        let sign = if selling { 1.0 } else { -1.0 };
        self.me().coins += bill * sign;
        match shop {
            Box_::Lot(t, l) => {
                if let Some(f) = self.soc.lots.get_mut(&(t, l)) {
                    f.coins -= bill * sign;
                    f.took += (-bill * sign).max(0.0);
                }
            }
            _ => self.soc.p_mut(id).coins -= bill * sign,
        }
        let town = self.soc.p(id).town as usize;
        let g = self.soc.towns[town].market.good(s.id);
        if selling { g.stock += n as f32 } else { g.want += n as f32 }
        self.me().practise(Skill::Trade, 0.15);
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
        t.trust = (t.trust + 0.01).min(1.0);
        t.known = (t.known + 0.02).min(1.0);
        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.4 });
        if let (false, Box_::Lot(..)) = (selling, shop) {
            // (and where there is somebody in the till it goes through her hand)
            if let Some(q) = self.till_by(self.you.pos) { self.asks_for(PLAYER, &q, "sale", bill, None); }
        }
        Ok(bill)
    }
    /// A present. They remember who gave it and what it was worth.
    pub fn gift(&mut self, id: Id, slot: usize) -> Option<String> {
        let s = self.me().bag.slots.get(slot)?.as_ref()?;
        let (locked, item, no) = (s.locked(), s.id, s.no());
        if locked {
            return None;
        }
        if no != 0 && self.soc.too_young(id) {
            self.toast(Tone::Warn, "Not to a child.");
            return None;
        }
        if !self.may_have(id, item) {
            if matches!(item::def(item).kind, What::Weapon(_) | What::Ammo) {
                self.toast(Tone::Warn, "Not to a child.");
            }
            return None;
        }
        let s = self.me().bag.slots.get_mut(slot)?.take()?;
        let mut one = s.clone();
        one.n = 1;
        if s.n > 1 {
            self.me().bag.slots[slot] = Some(Stack { n: s.n - 1, ..s.clone() });
        }
        let worth = one.value();
        let q = self.soc.p_mut(id);
        let hungry = q.need.food < 0.5 && matches!(one.def().kind, What::Food { .. });
        let joy = (0.05 + (worth + 1.0).ln() * 0.05 + if hungry { 0.15 } else { 0.0 }).min(0.4);
        q.mood.joy = (q.mood.joy + joy * 2.0).min(1.0);
        let (name, said) = (one.name(), one.said());
        let _ = q.bag.add(one);
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
        t.like = (t.like + joy).min(1.0);
        t.trust = (t.trust + joy * 0.4).min(1.0);
        t.debt -= worth;
        let town = self.soc.p(id).town;
        self.soc.p_mut(id).remember(Memory { when: now, act: Deed::Gift, by: PLAYER, to: id, place: town, feel: 0.3 + joy, sure: 1.0, from: 0, note: name.clone() });
        let given = self.soc.p(id).given.clone();
        let mut r = self.rng.fork("gift");
        let thanks = super::talk::line(&self.soc, id, PLAYER, &super::talk::Topic::Thanks, &mut r);
        let q = self.soc.p_mut(id);
        q.keep_word(now, Voice::Deed, format!("You give {given} {said}."));
        if q.body.conscious() {
            q.keep_word(now, Voice::Them, thanks);
        }
        Some(name)
    }
}

/// Where the list of what can be made ends, and places in the bag begin: weapons to be put right, in one's lap or,
/// so many further on, at a bench.
const MEND: usize = 10_000;
const AT_BENCH: usize = 1000;
/// How far a rag and a drop of oil will go, with nothing but one's lap to work on.
const LAP: u8 = 20;
/// How far gone a weapon is, 0 .. 100.
fn wear(s: &Stack) -> u8 {
    s.piece.map_or((s.q.clamp(1, 5) - 1) * 21, |p| p.worn)
}
/// What it takes to put a weapon right, if there is anything to be done about it.
fn mending(s: &Stack, bench: bool) -> Option<Vec<(u16, u16)>> {
    if s.no() != 0 {
        return (bench && s.q > 1).then(|| vec![(WIRE, 1), (OIL, 1)]);
    }
    let c = class_of(s.id)?;
    let worn = wear(s);
    if worn <= if bench { 2 } else { LAP } {
        return None;
    }
    let mut v = vec![(GUN_OIL, 1)];
    if bench && worn > 45 {
        // something in it is past oiling
        v.push(if c.flies() { (SPRING, 1) } else { (IRON_INGOT, 1) });
    }
    Some(v)
}

/// Which of the four winds a yaw points toward.
pub fn facing(yaw: f32) -> usize {
    ((-yaw / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as usize
}

/// Names of the shapes a builder can cut, in the order the key steps through them. By the same numbers a stack says how it has been
/// cut (`block::cut`).
pub const FORMS: [&str; 13] = ["block", "slab", "stair", "half wall", "wall", "fence", "beam", "post", "pane", "sheet", "mat", "ceiling sheet", "pole"];
const SHEET_FORM: u16 = block::SHEET as u16;

/// Detail bits for a chosen form, given which way the builder faces.
fn shaped(form: u16, d: usize, top: bool) -> u16 {
    let d = d as u16;
    match form {
        1 => if top { shape::SLAB_TOP } else { shape::SLAB },
        2 => if top { shape::STAIR_TOP + d } else { shape::STAIR + d },
        3 => shape::PANEL + d,
        4 => shape::WALL,
        5 => shape::FENCE,
        6 => if d % 2 == 0 { shape::BEAM_Z } else { shape::BEAM_X },
        7 => shape::POST,
        8 => shape::PANE,
        9 => shape::PLATE + d,
        10 => shape::CARPET,
        11 => shape::CEIL,
        12 => shape::THIN,
        _ => shape::CUBE,
    }
}

fn solid_ground(s: State) -> bool {
    matches!(fast()[id(s) as usize].kind, block::Kind::Mat | block::Kind::Glass)
}
/// How far it is to the nearest board of a workstation, looking from a point in its own cell's measure. What is between the
/// boards is air.
fn first_board(s: State, eye: Vec3, dir: Vec3) -> Option<f32> {
    let (yaw, q) = crate::world::mesh::stands_so(s);
    let mid = Vec3::new(0.5, 0.0, 0.5);
    let to = |f: &props::Quad| {
        let p = f.p.map(|v| mid + yaw * (v / 32.0));
        let (a, b) = (p[1] - p[0], p[3] - p[0]);
        let n = a.cross(b);
        let d = (p[0] - eye).dot(n) / dir.dot(n);
        let on = eye + dir * d - p[0];
        let within = |e: Vec3| (0.0..=1.0).contains(&(on.dot(e) / e.length_squared()));
        (d > 0.0 && d.is_finite() && within(a) && within(b)).then_some(d)
    };
    q.iter().filter_map(to).min_by(f32::total_cmp)
}

pub fn dig_sound(s: State) -> &'static str {
    let q = &fast()[id(s) as usize];
    if q.flags & f::METAL != 0 { "metal" } else if q.flags & f::ROCK != 0 { "stone" } else if q.flags & f::WOOD != 0 { "wood" } else if q.flags & f::BIO != 0 { "flesh" } else if matches!(q.kind, block::Kind::Glass) { "glass" } else if matches!(q.kind, block::Kind::Leaves | block::Kind::Plant | block::Kind::Crop | block::Kind::Vine) || sea_grown(s) { "leaves" } else { "soil" }
}

#[cfg(test)]
mod tests {
    use super::super::handle::tests::room;
    use super::*;

    fn fall(st: &mut Stage, secs: f32) {
        for _ in 0..(secs / 0.05) as i32 {
            st.loose(0.05);
        }
    }

    /// A rifle put down at one's feet stays there, as long as it is, lying flat; one can point at either end of it,
    /// and it is in the bag when one bends down for it and not before. A cartridge comes by itself.
    #[test]
    fn a_weapon_lies_where_it_fell() {
        let mut st = room();
        for c in Class::ALL {
            st.things.clear();
            st.me().bag = Bag::sized(BAG);
            let p = Piece::plain(*c);
            let at = st.you.pos + Vec3::new(0.9, 1.0, 0.0);
            st.drop_at(Stack::armed(p), at, Vec3::ZERO);
            st.drop_at(Stack::new(ROUND, 5), at, Vec3::ZERO);
            fall(&mut st, 4.0);
            assert_eq!(st.me().bag.count(ROUND), 5, "a cartridge is swept up");
            assert_eq!(st.things.len(), 1, "{c:?} was swept up with it");
            let t = st.things[0].clone();
            assert!(t.rest && (t.pos.y - 64.0).abs() < 0.03, "{c:?} hangs at {}", t.pos);
            let (_, lo, hi) = t.lies().expect("it is a weapon");
            let v = st.corners(&Aim::Thing { id: t.id, dist: 1.0 }).expect("it has corners");
            let (low, high) = v.iter().fold((f32::MAX, f32::MIN), |b, p| (b.0.min(p.y), b.1.max(p.y)));
            let thin = (hi - lo).min_element();
            assert!(low > 63.99 && (high - low - thin).abs() < 0.02, "{c:?} is {thin} thick and takes up {low} .. {high}");
            // along its greatest length, near both ends of it, from where one stands
            let long = if (hi - lo).x == (hi - lo).max_element() { 1 } else if (hi - lo).y == (hi - lo).max_element() { 2 } else { 4 };
            let end = |far: bool| (0..8).filter(|i| (i & long != 0) == far).map(|i| v[i]).sum::<Vec3>() / 4.0;
            for k in [0.12, 0.5, 0.88] {
                let to = end(false).lerp(end(true), k);
                let hit = st.aim(st.you.eye, to - st.you.eye, 4.6);
                assert_eq!(hit, Aim::Thing { id: t.id, dist: if let Aim::Thing { dist, .. } = hit { dist } else { 0.0 } }, "{c:?} cannot be pointed at {k} of the way along it");
            }
            let a = Aim::Thing { id: t.id, dist: 1.0 };
            assert_eq!(st.verbs(&a), vec![Verb::Take]);
            st.enact(Verb::Take, &a);
            assert!(st.things.is_empty() && st.me().bag.iter().any(|s| s.piece == Some(p)));
        }
    }

    /// Against a wall it comes to lie along it, and not through it.
    #[test]
    fn it_does_not_stick_into_the_wall() {
        let mut st = room();
        for z in 0..9 {
            for y in 64..67 {
                space::put(&st.store, 6, y, z, STONE);
            }
        }
        for k in 0..12 {
            st.things.clear();
            st.drop_at(Stack::armed(Piece::plain(Class::Long)), Vec3::new(5.7, 65.0, 4.5), Vec3::ZERO);
            st.things[0].yaw = k as f32 * 0.53;
            fall(&mut st, 3.0);
            let v = st.corners(&Aim::Thing { id: st.things[0].id, dist: 1.0 }).expect("it has corners");
            let far = v.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            assert!(far < 6.12, "{k}: it reaches {far}");
        }
    }

    /// Litter goes after half an hour, a plain weapon after an hour and a half, and a fine one is there until
    /// somebody takes it, however much has been dropped since.
    #[test]
    fn good_ones_are_not_litter() {
        let mut st = room();
        st.you.here = false;
        let of = |g: u8| Stack::armed(Piece::of_number(Class::Sword, Maker::Hob, g, 7));
        let at = st.you.pos + Vec3::new(3.0, 0.5, 0.0);
        for s in [of(1), of(3), Stack::new(COAL, 3)] {
            st.drop_at(s, at, Vec3::ZERO);
        }
        let left = |st: &Stage| st.things.iter().map(|t| t.stack.piece.map_or(9, |p| p.grade)).collect::<Vec<_>>();
        st.things.iter_mut().for_each(|t| t.age = 1790.0);
        assert_eq!(left(&st), [1, 3, 9]);
        fall(&mut st, 20.0);
        assert_eq!(left(&st), [1, 3]);
        st.things.iter_mut().for_each(|t| t.age = 9000.0);
        fall(&mut st, 0.1);
        assert_eq!(left(&st), [3]);
        for _ in 0..450 {
            st.drop_at(Stack::new(COAL, 1), at, Vec3::ZERO);
        }
        assert!(st.things.len() <= 400 && left(&st).contains(&3), "it was thrown out with the coal");
    }

    /// What is made at a bench is a weapon in particular, with nothing in it; and one that is badly worn can be put
    /// right, for oil and a spring at a bench and for oil alone in one's lap, but not as well.
    #[test]
    fn made_and_mended() {
        let mut st = room();
        let of = |i: u16| RECIPES.iter().position(|r| r.make.0 == i).expect("somebody knows how");
        for i in [PISTOL, SWORD, BOW, BATON, SPEAR, CARBINE] {
            st.me().bag = Bag::sized(BAG);
            for (id, n) in RECIPES[of(i)].take {
                st.me().bag.give(*id, *n);
            }
            assert!(st.make(of(i)));
            let v: Vec<Stack> = st.me().bag.iter().cloned().collect();
            assert!(v.len() == 1 && v[0].id == i && v[0].data == 0 && v[0].piece.is_some_and(|p| p.maker.can_make(p.class)), "{v:?}");
        }
        let mut p = Piece::plain(Class::Rifle);
        p.worn = 70;
        st.me().bag = Bag::sized(BAG);
        st.me().bag.add(Stack::armed(p));
        assert!(st.mends(0).iter().all(|m| !m.3) && !st.make(st.mends(0)[0].0), "without oil");
        st.me().bag.give(GUN_OIL, 9);
        let lap = st.mends(0)[0].clone();
        assert!(lap.3 && lap.2 == [(GUN_OIL, 1)]);
        while let Some(m) = st.mends(0).first().cloned() {
            assert!(st.make(m.0));
        }
        let now = |st: &mut Stage| st.me().bag.iter().find_map(|s| s.piece).map_or(0, |p| p.worn);
        assert_eq!(now(&mut st), LAP, "a rag only goes so far");
        assert_eq!(st.me().bag.iter().find(|s| s.piece.is_some()).map(|s| s.q), Some(1));
        let bench = st.mends(ST_WORKBENCH);
        assert!(bench.len() == 1 && st.make(bench[0].0));
        assert_eq!(now(&mut st), 0);
        assert!(st.mends(ST_WORKBENCH).is_empty() && st.mends(ST_OVEN).is_empty());
    }

    /// The stick is on the seventh key and the collar on the eighth, and what feeds the stick is not in anybody's way.
    #[test]
    fn what_one_starts_with() {
        let mut st = room();
        st.me().bag = Bag::sized(BAG);
        st.gifts = 0;
        st.welcome();
        let b = &st.me().bag.slots;
        let on = |i: usize| b[i].as_ref().map(|s| s.id);
        // (something to ward off with, something to lead somebody on, and a display stand)
        assert_eq!((on(6), on(7), on(8)), (Some(SHOCK_STICK), Some(COLLAR), Some(goods(p::DISPLAY_STAND))));
        assert!(b[6].as_ref().is_some_and(|s| s.piece.is_some() && s.data > 0));
        assert_eq!(b[..BELT].iter().flatten().count(), 3);
        assert_eq!(st.me().bag.count(CELL), 6);
    }

    fn somebody(st: &Stage, grown: bool) -> Id {
        (20..6000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&st.soc.clock) == grown && p.role != Role::Stock }).expect("somebody")
    }
    /// The middle of a cell's top, or of the side of it that looks along `n`.
    fn face(cell: (i32, i32, i32), n: (i32, i32, i32), state: State) -> Aim {
        let normal = Vec3::new(n.0 as f32, n.1 as f32, n.2 as f32);
        Aim::Block { cell, next: (cell.0 + n.0, cell.1 + n.1, cell.2 + n.2), state, at: Vec3::new(cell.0 as f32, cell.1 as f32, cell.2 as f32) + 0.5 + normal * 0.5, normal, dist: 2.0 }
    }

    /// Whoever minds a stall can be spoken to over the counter, under the awning; and the stall is still there for whoever hits it,
    /// the awning as well.
    #[test]
    fn across_the_stall() {
        let mut st = room();
        let id = somebody(&st, true);
        let at = Vec3::new(4.5, 64.0, 7.8);
        st.shades.push(Shade { id, pos: at, vel: Vec3::ZERO, yaw: 0.0, eye: at + Vec3::Y * 1.5, tall: 1.65, brow: 0.91, stance: Default::default(), drawn: false, sneak: false, hurt: 0.0, blood: 0.0, bare: 0.0, worn: Default::default(), foe: 0, down: false, lit: 1.0, kind: Being::Person, wide: 0.27, arm: None, head: false, kept: false, made: None });
        let eye = Vec3::new(4.5, 65.57, 4.3);
        // whichever way it is turned, there is air over the counter
        for way in [0, 2] {
            space::put(&st.store, 4, 64, 6, crate::world::block::st(ST_STALL, way));
            let a = st.aim(eye, Vec3::new(4.5, 65.2, 7.8) - eye, 4.6);
            assert!(matches!(&a, Aim::Person { id: i, .. } if *i == id) && st.verbs(&a)[0] == Verb::Talk, "{a:?}");
            // the counter, and the cloth overhead
            for to in [Vec3::new(4.5, 64.6, 6.5), Vec3::new(4.5, 65.78, 6.5)] {
                let a = st.aim(eye, to - eye, 4.6);
                assert!(matches!(&a, Aim::Block { cell: (4, 64, 6), .. }), "nothing there: {a:?}");
            }
        }
    }

    /// Kelp is got hold of and not only looked through: it comes up with all that grew on it and leaves water behind; and it goes back
    /// into water, and nowhere else.
    #[test]
    fn out_of_the_sea() {
        let mut st = room();
        for (x, z) in (2..7).flat_map(|x| (6..10).map(move |z| (x, z))) {
            for y in 64..68 {
                space::put(&st.store, x, y, z, if (x, z) == (4, 8) && y < 67 { KELP } else { WATER });
            }
        }
        let eye = Vec3::new(4.5, 64.5, 6.5);
        let a = st.aim(eye, Vec3::Z, 4.6);
        assert!(matches!(&a, Aim::Block { cell: (4, 64, 8), state, .. } if *state == KELP), "{a:?}");
        assert!(st.extent(&a).is_some() && st.shell(&a).is_none() && st.holds_out(&a, None).is_some());
        assert!(st.undo(&a));
        assert!((64..68).all(|y| st.store.get(4, y, 8) == Some(WATER)));
        assert_eq!(st.things.iter().filter(|t| t.stack.id == KELP).map(|t| t.stack.n).sum::<u16>(), 3);
        assert!(!st.build(&face((4, 63, 2), (0, 1, 0), STONE), KELP, 0, 0.0), "it would dry up there");
        assert!(st.build(&face((4, 63, 8), (0, 1, 0), STONE), KELP, 0, 0.0) && st.store.get(4, 64, 8) == Some(KELP));
        // a stone goes where it stood, as it does in grass
        assert!(st.build(&st.aim(eye, Vec3::Z, 4.6), STONE, 0, 0.0) && st.store.get(4, 64, 8) == Some(STONE));
    }

    /// What is pushed out of its place goes where the other thing came from, and nothing gets there that way that would not get there
    /// by itself: no pistol to a child, no locked collar out of the bag, nothing off somebody's shelf for nothing.
    #[test]
    fn what_makes_room() {
        let mut st = room();
        let (gun, collar) = (Stack::armed(Piece::plain(Class::Pistol)), Stack { data: 7, ..Stack::new(COLLAR, 1) });
        (st.me().bag.slots[3], st.me().bag.slots[4]) = (Some(gun.clone()), Some(collar.clone()));
        st.me().bag.slots[5] = Some(Stack::new(COBBLE, 2));
        let kid = somebody(&st, false);
        st.soc.p_mut(kid).bag = Bag::sized(9);
        let (theirs, chest) = (Box_::Person(kid), Box_::Chest(1, 64, 1));
        for (b, k) in [(theirs, 3), (chest, 4)] {
            st.open_box(b).slots[0] = Some(Stack::new(COAL, 2));
            assert!(!st.shift((b, 0), (Box_::Me, k), 9));
            assert!(st.open_box(b).count(COAL) == 2 && st.open_box(b).iter().count() == 1, "{:?}", st.open_box(b));
            // (anything else may change places)
            assert!(st.shift((b, 0), (Box_::Me, 5), 9) && st.open_box(b).count(COBBLE) == 2);
            assert!(st.shift((b, 0), (Box_::Me, 5), 9));
        }
        assert!(st.me().bag.slots[3] == Some(gun) && st.me().bag.slots[4] == Some(collar));
        // somebody's shelf, and somebody who sees it
        let l = st.soc.lots.keys().copied().filter(|l| st.belongs(Box_::Lot(l.0, l.1)) > PLAYER).min().expect("somebody's");
        let shelf = Box_::Lot(l.0, l.1);
        st.open_box(shelf).slots[2] = Some(Stack::new(SILVER_INGOT, 1));
        let (id, at) = (somebody(&st, true), st.you.pos);
        let mut a = Live::new(id, at + Vec3::X * 2.0, 0.0, 1.6, 3);
        a.seen.push(Seen { id: PLAYER, at, sure: 1.0, clear: 1.0, t: 0.0 });
        st.live.push(Some(Box::new(a)));
        st.at.insert(id, st.live.len() - 1);
        st.events.clear();
        assert!(st.shift((Box_::Me, 5), (shelf, 2), 9) && st.me().bag.count(SILVER_INGOT) == 1);
        assert!(st.events.iter().any(|e| matches!(e, Event::Toast(_, t) if t.contains("saw that"))), "and nobody minds");
    }

    /// The shape one has chosen is for what can be cut. A torch, a ladder, a door and a bench go up before a lined wall whatever it is.
    #[test]
    fn a_torch_has_no_shape() {
        let mut st = room();
        let lining = crate::world::block::st(PANEL_OAK, shape::PLATE + N as u16);
        for (x, y) in (2..8).flat_map(|x| (64..67).map(move |y| (x, y))) {
            space::put(&st.store, x, y, 9, STONE);
            space::put(&st.store, x, y, 10, lining);
        }
        assert!(!st.build(&face((2, 64, 10), (0, 0, 1), lining), PANEL_OAK, SHEET_FORM, 0.0), "a sheet in mid-air");
        for (x, item) in [(3, TORCH), (4, LADDER), (5, DOOR_OAK), (6, ST_WORKBENCH)] {
            assert!(st.build(&face((x, 64, 10), (0, 0, 1), lining), item, SHEET_FORM, 0.0), "the {} is refused", BLOCKS[item as usize].name);
            assert_eq!(st.store.get(x, 64, 11).map(id), Some(item));
        }
    }

    /// A sapling that somebody bred is the same one when it is taken up again, and a bench that has been bettered is as good where it
    /// stands next. What comes to stand on the old spot is what it is.
    #[test]
    fn it_goes_with_it() {
        let mut st = room();
        let kin = super::super::plant::Kin { form: 1, leaf: 3, vigour: 12 };
        let tree = Stack { data: kin.pack(), text: Some(kin.name()), ..Stack::new(SAPLING, 1) };
        let on = |x: i32| face((x, 63, 8), (0, 1, 0), STONE);
        // dug up, and with the ground dug from under it
        for c in [(3, 64, 8), (3, 63, 8)] {
            assert!(st.build_with(&on(3), &tree, 0, 0.0) && st.sown[&(3, 64, 8)].kin == kin.pack());
            assert!(st.smash(c, PLAYER, true) && st.sown.is_empty());
            assert!(st.things.iter().any(|t| t.stack == tree), "{:?}", st.things);
            st.things.clear();
        }
        let plain = Stack::new(ST_WORKBENCH, 1);
        assert!(st.build_with(&on(5), &plain, 0, 0.0));
        st.grades.insert((5, 64, 8), 3);
        assert!(st.smash((5, 64, 8), PLAYER, true) && st.grades.is_empty());
        let good = st.things.pop().expect("it lies there").stack;
        assert_eq!((good.id, good.data, good.joins(&plain)), (ST_WORKBENCH, 3, false));
        assert!(st.build_with(&on(6), &good, 0, 0.0) && st.grade((6, 64, 8)) == 3);
        // (in a world from before there may be something left over where one stood)
        st.grades.insert((5, 64, 8), 3);
        assert!(st.build_with(&on(5), &plain, 0, 0.0) && st.grade((5, 64, 8)) == 0);
    }

    /// Whoever is handed a weapon by the gardener has it: in the hand and in the bag. A child has not.
    #[test]
    fn into_their_hands() {
        let mut st = room();
        let clock = st.soc.clock;
        let find = |st: &Stage, grown: bool| (20..6000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) == grown && p.role != Role::Stock && p.bag.slots.iter().any(|s| s.is_none()) }).expect("somebody");
        let (id, kid) = (find(&st, true), find(&st, false));
        for (k, i) in [id, kid].into_iter().enumerate() {
            st.live.push(Some(Box::new(Live::new(i, Vec3::new(2.5 + k as f32 * 2.0, 64.0, 2.5), 0.0, 1.6, 3))));
            st.at.insert(i, k);
        }
        let p = Piece::of_number(Class::Rail, Maker::Visitor, 3, 5);
        assert_eq!(st.press_on(id, Stack::armed(p)), Ok(()));
        let a = st.get(id).expect("there");
        assert_eq!(a.wield.piece, Some(p));
        assert!(matches!(a.plan.front(), Some(Step::Admire { .. })), "they look at it");
        assert!(st.soc.p(id).bag.iter().any(|s| s.piece == Some(p)));
        assert!(st.press_on(kid, Stack::armed(p)).is_err());
        assert!(st.get(kid).is_some_and(|a| a.wield.piece.is_none()) && !st.soc.p(kid).bag.iter().any(|s| s.piece.is_some()));
    }

    /// An arm that somebody has lost lies where it fell, whoever walks over it, however long it is and whatever is dropped on top
    /// of it; and nobody sweeps it up.
    #[test]
    fn a_part_lies_where_it_fell() {
        use super::super::{ropes::tests::floor, society::tests::world};
        use crate::droid::{Class as Kind, Limb, Lump, Seat};
        let mut st = Stage::new(world(5), floor());
        st.soc.people[1].died = None;
        st.you.here = true;
        st.you.pos = Vec3::new(4.0, 64.0, 4.0);
        let at = Vec3::new(4.4, 64.6, 4.2);
        for (k, s) in [Seat::ArmL, Seat::Head, Seat::Torso].into_iter().enumerate() {
            st.drop_at(Stack::part(Lump::from(Limb::new(Kind::Labor, 0, s, k as u32))), at + Vec3::X * k as f32, Vec3::ZERO);
        }
        for _ in 0..200 {
            st.loose(0.05);
            st.strewn(0.05);
        }
        assert_eq!(st.things.len(), 3, "they were walked into a bag");
        for t in &st.things {
            let (m, lo, hi) = t.lies().expect("it has a size");
            let low = (0..8).map(|i| m.transform_point3(Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })).y).fold(f32::MAX, f32::min);
            assert!(t.rest && (low - 64.0).abs() < 0.03 && (hi - lo).max_element() < 2.5 && (hi - lo).min_element() > 0.05, "{} at {low}", t.stack.name());
        }
        // a year of it
        st.things.iter_mut().for_each(|t| t.age = 3.0e7);
        for k in 0..450 {
            st.drop_at(Stack::new(COAL, 1), Vec3::new(30.0 + (k % 20) as f32, 64.2, 30.0), Vec3::ZERO);
        }
        for _ in 0..450 {
            st.drop_at(Stack::armed(Piece { grade: 5, ..Piece::plain(Class::Knife) }), Vec3::new(-30.0, 64.2, 30.0), Vec3::ZERO);
        }
        st.loose(0.05);
        assert_eq!(st.things.iter().filter(|t| t.stack.lump.is_some()).count(), 3);
        assert!(st.things.len() <= 401);
        // one bends down for it
        let id = st.things.iter().find(|t| t.stack.id == DROID_ARM).expect("the arm").id;
        st.me().bag = Bag::sized(4);
        assert!(matches!(st.enact(Verb::Take, &Aim::Thing { id, dist: 1.0 }), Then::Say(s) if s.contains("arm")));
        assert_eq!(st.me().bag.count(DROID_ARM), 1);
        // and a head with somebody in it is not put away in a chest, nor pushed out of the bag into one
        let mut head = Limb::new(Kind::Fembot, 0, Seat::Head, 9);
        head.soul = 40;
        let k = st.me().bag.slots.iter().position(|s| s.is_none()).expect("room");
        st.me().bag.slots[k] = Some(Stack::part(head.into()));
        st.chests.insert((1, 64, 1), Bag::sized(9));
        st.chests.get_mut(&(1, 64, 1)).expect("there").give(COAL, 3);
        assert!(!st.shift((Box_::Me, k), (Box_::Chest(1, 64, 1), 4), 1) && !st.shift((Box_::Chest(1, 64, 1), 0), (Box_::Me, k), 3));
        assert!(st.me().bag.slots[k].as_ref().is_some_and(|s| s.locked()) && st.chests[&(1, 64, 1)].count(COAL) == 3);
    }
}
