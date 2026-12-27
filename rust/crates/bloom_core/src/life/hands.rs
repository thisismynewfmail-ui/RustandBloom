//! What the player's hands can do: point, take, use, break, build, make, trade.

use super::folk::{self, Firm};
use super::item::{self, *};
use super::live::*;
use super::med::Part;
use super::mind::Goal;
use super::person::{Id, *};
use super::space::{self, Solid};
use super::stage::*;
use crate::anim::clip::Act;
use crate::world::block::{self, *};
use crate::world::chunk::Reader;
use crate::world::props::{self, p, Prop, Use};
use glam::Vec3;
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
    Coat }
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
        }
    }
    /// What the arms do meanwhile, and for how many seconds.
    pub fn gesture(self) -> Option<(Act, f32)> {
        Some(match self {
            Verb::Take | Verb::Steal | Verb::Harvest | Verb::Open | Verb::Close | Verb::Switch | Verb::SwitchOn | Verb::SwitchOff | Verb::Comfort | Verb::Pick | Verb::Store | Verb::Clear | Verb::Collect | Verb::Rummage | Verb::Hook | Verb::Unhook | Verb::Buy => (Act::PickUp, 0.6),
            Verb::Eat => (Act::Eat, 1.2),
            Verb::Drink => (Act::Drink, 1.6),
            Verb::Shove | Verb::Push | Verb::Rock => (Act::Push, 0.6),
            Verb::Tend | Verb::Dose => (Act::Sew, 1.6),
            Verb::Play | Verb::Work | Verb::Turn | Verb::Use | Verb::Craft | Verb::Cook => (Act::Operate, 1.6),
            Verb::Wash | Verb::Wipe | Verb::Rinse | Verb::Hang => (Act::Scrub, 1.6),
            Verb::Kindle | Verb::Serve | Verb::Throw | Verb::Post | Verb::Right | Verb::Dress | Verb::Weigh | Verb::Bank => (Act::Place, 0.6),
            Verb::Brew | Verb::Tip | Verb::Fill => (Act::Pour, 1.6),
            Verb::Water => (Act::Water, 2.0),
            Verb::Warm => (Act::WarmHands, 2.4),
            Verb::Paint => (Act::Paint, 2.0),
            Verb::Write => (Act::Write, 1.0),
            Verb::Pray => (Act::Pray, 3.0),
            Verb::Kick => (Act::Kick, 0.6),
            Verb::Train => (Act::Punch, 1.2),
            Verb::Ring => (Act::Wave, 0.8),
            Verb::Groom | Verb::Wear | Verb::Smell | Verb::Breathe | Verb::Smoke => (Act::FixHair, 1.4),
            _ => return None,
        })
    }
}

/// What a use of the hands leaves for the interface to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Then { Nothing, Say(String), OpenBox(Box_), OpenBench(block::Id), OpenTalk(Id), OpenTrade(Id), OpenMirror, OpenBook { title: String, text: String, paper: super::pen::Paper, key: Option<(u32, u16)> }, OpenBoard, SitAt { at: Vec3, yaw: f32, h: f32 }, SleepAt { at: Vec3, yaw: f32, h: f32 }, Tune(&'static str), OpenPhone }

/// What the player starts out with, by slot on the belt. Whoever began before something was
/// thought of is given it when they come back. (A bit of `Stage::gifts` for each, in order:
/// add to the end.)
const WELCOME: [(usize, u16); 1] = [(7, COLLAR)];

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
            let mut s = Stack::new(*item, 1);
            s.data = 0;
            let v = &mut self.me().bag.slots;
            match v.get_mut(*slot) {
                Some(q) if q.is_none() => *q = Some(s),
                _ => {
                    let _ = self.me().bag.add(s);
                }
            }
        }
    }

    pub fn me(&mut self) -> &mut Person {
        self.soc.p_mut(PLAYER)
    }

    /// The first thing along the line of sight.
    pub fn aim(&self, eye: Vec3, dir: Vec3, reach: f32) -> Aim {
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
        // (a loom or a strongroom door is taller than the cell it stands in, and is itself all the way up)
        let mut c = eye.floor().as_ivec3();
        for k in 1..=(far * 4.0) as i32 {
            let n = (eye + dir * k as f32 * 0.25).floor().as_ivec3();
            if n == c {
                continue;
            }
            c = n;
            let under = (c.x, c.y - 1, c.z);
            let s = r.get(under.0, under.1, under.2);
            if fast()[id(s) as usize].kind != block::Kind::Model {
                continue;
            }
            let b = self.shape_of(under, s)[0];
            let o = Vec3::new(under.0 as f32, under.1 as f32, under.2 as f32);
            if b[4] > 1.02 {
                if let Some((d, normal)) = space::ray_box(eye, inv, o + Vec3::new(b[0], b[1], b[2]), o + Vec3::new(b[3], b[4], b[5])) {
                    if d < far {
                        far = d;
                        let n = normal.as_ivec3();
                        best = Aim::Block { cell: under, next: (under.0 + n.x, under.1 + n.y, under.2 + n.z), state: s, at: eye + dir * d, normal, dist: d };
                    }
                }
            }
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
        for t in &self.things {
            let h = Vec3::splat(0.17);
            if let Some((d, _)) = space::ray_box(eye, inv, t.pos - h, t.pos + h) {
                if d - 0.1 < far {
                    far = d;
                    best = Aim::Thing { id: t.id, dist: d };
                }
            }
        }
        // (somebody up on the box is not to be had by the sleeve)
        let within = |id: Id, far: f32, best: &Aim| matches!(best, Aim::Wheels { id: v, dist, .. } if *dist <= far && self.get(id).is_some_and(|a| a.ride.is_some_and(|r| r.0 == *v)));
        for s in self.shades.iter().filter(|s| s.id != PLAYER) {
            let (lo, hi) = super::fight::hull(s);
            if within(s.id, far, &best) {
                continue;
            }
            if let Some((d, _)) = space::ray_box(eye, inv, lo, hi) {
                if d < far {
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
                let (lo, hi) = self.shape_of(*cell, *state).iter().fold((Vec3::ONE, Vec3::ZERO), |(lo, hi), b| (lo.min(Vec3::new(b[0], b[1], b[2])), hi.max(Vec3::new(b[3], b[4], b[5]))));
                Some((at + lo, at + hi))
            }
            Aim::Prop { prop, .. } => {
                let b = space::prop_box(prop);
                Some((Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5])))
            }
            Aim::Thing { id, .. } => self.things.iter().find(|t| t.id == *id).map(|t| (t.pos - Vec3::splat(0.17), t.pos + Vec3::splat(0.17))),
            Aim::Wheels { id, .. } => self.soc.fleet.get(*id).map(|v| { let b = super::drive::bounds(v.make, &v.place()); (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5])) }),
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
        match a {
            Aim::Person { id, dist, .. } if near(*dist) => {
                let q = self.soc.p(*id);
                let kin = self.get(*id).map_or(React::None, |l| l.react);
                if !q.alive() {
                    v.push(Verb::Search);
                } else if matches!(kin, React::Down { .. }) || !q.body.conscious() {
                    v.extend([Verb::Tend, Verb::Search, Verb::Bind]);
                    if self.has_coat(*id) {
                        v.push(Verb::Coat);
                    }
                } else {
                    v.push(Verb::Talk);
                    if q.role == Role::Stock {
                        v.push(Verb::Free);
                    }
                    if q.body.bleeding() > 0.01 || q.body.pain > 0.1 {
                        v.push(Verb::Tend);
                    }
                    if q.post.is_some_and(|p| folk::sells(self.soc.arch((p.town, p.lot)))) || q.role == Role::Trader {
                        v.push(Verb::Trade);
                    }
                    v.push(Verb::Comfort);
                    v.push(Verb::Shove);
                    if self.soc.p(PLAYER).bag.count(CUFFS) + self.soc.p(PLAYER).bag.count(ROPE_COIL) > 0 && matches!(kin, React::Yield { .. }) {
                        v.push(Verb::Bind);
                    }
                    if matches!(kin, React::Yield { .. }) && self.has_coat(*id) {
                        v.push(Verb::Coat);
                    }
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
            Aim::Prop { prop, dist, .. } if near(*dist) => v = self.uses(prop),
            Aim::Thing { .. } => v.push(Verb::Take),
            Aim::Wheels { id, side, dist, .. } if near(*dist) => v.extend(self.wheel_verbs(*id, *side)),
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
                let what = if !q.alive() { "dead".to_string() } else { q.role.title().to_string() };
                if known { (q.name(), what) } else { (what, String::new()) }
            }
            Aim::Prop { prop, .. } if prop.kind == p::BLOSSOM => {
                let s = self.bed(prop.id).and_then(|b| self.soc.strain(b.strain));
                (s.map_or("flower".into(), |s| s.name.clone()), if prop.fill < 0.95 { "not open yet".into() } else { String::new() })
            }
            Aim::Prop { prop, .. } if prop.kind == p::DOOR_BOARD => {
                let f = self.soc.land.lot_at(prop.pos[0].floor() as i32, prop.pos[2].floor() as i32).and_then(|l| self.soc.lots.get(&l));
                (if prop.fill > 0.5 { "open".into() } else { "shut".into() }, f.map_or(String::new(), |f| format!("{}: {}", f.name, super::hours::board(f))))
            }
            Aim::Prop { prop, .. } => {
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
                let f = self.soc.lots.entry((t, l)).or_insert_with(Firm::default);
                if f.stock.slots.len() < 18 {
                    f.stock.slots.resize(18, None);
                }
                &mut f.stock
            }
            Box_::Chest(x, y, z) => self.chests.entry((x, y, z)).or_insert_with(|| Bag::sized(27)),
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

    /// Move part of a stack from one place to another; swap if it will not join.
    pub fn shift(&mut self, from: (Box_, usize), to: (Box_, usize), n: u16) -> bool {
        if from == to {
            return false;
        }
        let Some(s) = self.open_box(from.0).slots.get_mut(from.1).and_then(|s| s.take()) else { return false };
        let young = matches!(to.0, Box_::Person(i) if !self.may_have(i, s.id));
        if (s.locked() || young) && to.0 != from.0 {
            self.open_box(from.0).slots[from.1] = Some(s);
            return false;
        }
        let k = n.min(s.n).max(1);
        let mut part = s.clone();
        part.n = k;
        let theirs = self.belongs(from.0);
        let b = self.open_box(to.0);
        if to.1 >= b.slots.len() {
            self.open_box(from.0).slots[from.1] = Some(s);
            return false;
        }
        let max = part.def().stack;
        let mut over = 0;
        match &mut b.slots[to.1] {
            Some(t) if t.id == part.id && t.q == part.q && t.wear == part.wear && t.text == part.text && t.data == part.data && t.make == part.make && max > 1 => {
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
            self.caught(theirs, s.value() * k as f32);
        }
        true
    }
    /// Whose things are in a box, if taking them would be theft.
    fn belongs(&self, b: Box_) -> Id {
        match b {
            Box_::Lot(t, l) => {
                let s = &self.soc.land.towns[t as usize].lots[l as usize].stand;
                self.landlord(s.x + s.w / 2, s.z + s.d / 2)
            }
            Box_::Cart(i) => self.soc.fleet.get(i).filter(|v| !self.leave_to(v) && v.thief != PLAYER).map_or(0, |v| v.owner),
            Box_::Person(id) => if self.soc.p(id).alive() && self.soc.p(id).follows != PLAYER && self.soc.p(id).partner != PLAYER { id } else { 0 },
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
        self.events.push(Event::Toast(format!("{} saw that.", self.soc.p(seen[0]).given)));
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
        self.things.push(Thing { id: self.next_thing, stack, pos, vel, age: 0.0, rest: false });
        if self.things.len() > 400 {
            self.things.remove(0);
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
            if here && t.age > 0.8 && d.length() < 1.6 {
                // drawn in, as things are
                t.rest = false;
                t.vel = d.normalize_or_zero() * 6.0;
                if d.length() < 0.55 {
                    got.push(t.id);
                }
            }
            if t.rest {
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
            }
        }
        for id in got {
            self.pick_up(id);
        }
        self.things.retain(|t| t.age < 1800.0);
    }
    pub fn pick_up(&mut self, id: u32) {
        let Some(i) = self.things.iter().position(|t| t.id == id) else { return };
        let t = self.things.swap_remove(i);
        let pos = t.pos;
        self.events.push(Event::Sound { name: "pop", at: pos, loud: 0.4 });
        if let Some(left) = self.me().bag.add(t.stack.clone()) {
            self.things.push(Thing { stack: left, age: -2.0, ..t });
        }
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
        space::put(&self.store, c.0, c.1, c.2, AIR);
        self.changed(c);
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
            if matches!(fast()[id(u) as usize].kind, block::Kind::Plant | block::Kind::Crop | block::Kind::Torch | block::Kind::Layer | block::Kind::Flat | block::Kind::Rail) || fast()[id(u) as usize].kind == block::Kind::Door && meta(u) & 8 == 0 {
                self.smash(up, by, keep);
            } else if fast()[id(u) as usize].flags & f::SAND != 0 || matches!(id(u), GRAVEL) {
                self.topple(up);
            }
        }
        if fast()[id(s) as usize].kind == block::Kind::Model && id(s) == ST_CHEST {
            if let Some(b) = self.chests.remove(&c) {
                for s in b.slots.into_iter().flatten() {
                    self.drop_at(s, at, Vec3::Y * 2.0);
                }
            }
        }
        self.settle_props(c);
        if by == PLAYER {
            // (a mine has no say in what is built on the hill above it)
            if solid_ground(s) && self.store.col(c.0 >> 5, c.2 >> 5).is_some_and(|q| q.read().top[((c.2 & 31) * 32 + (c.0 & 31)) as usize] as i32 <= c.1 + 3) {
                self.soc.mine.insert((c.0 >> 2, c.2 >> 2));
            }
            let o = self.landlord(c.0, c.2);
            if o != 0 && !matches!(fast()[id(s) as usize].kind, block::Kind::Plant) {
                self.caught(o, 6.0);
            }
        }
        true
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
            y += 1;
        }
    }

    /// Furniture whose floor has gone comes down to the next one.
    fn settle_props(&mut self, c: (i32, i32, i32)) {
        let store = self.store.clone();
        let Some(col) = store.col(c.0 >> 5, c.2 >> 5) else { return };
        let v: Vec<Prop> = col.read().props.iter().filter(|q| q.pos[0].floor() as i32 == c.0 && q.pos[2].floor() as i32 == c.2 && (q.pos[1] - c.1 as f32 - 1.0).abs() < 1.2).cloned().collect();
        let mut r = Reader::new(&store);
        for q in v {
            let (h, _) = space::footing(&mut r, q.pos[0], q.pos[1], q.pos[2]);
            if h < q.pos[1] - 0.2 {
                self.lift(q.id, c.0 >> 5, c.2 >> 5);
                self.stand_prop(Prop { pos: [q.pos[0], h.max(1.0), q.pos[2]], ..q });
            }
        }
    }

    pub fn changed(&mut self, c: (i32, i32, i32)) {
        self.events.push(Event::Block { x: c.0, y: c.1, z: c.2 });
        self.wake_water(c);
    }

    /// Put a block from the hand into the world. `turn` is the yaw of whoever places it.
    pub fn build(&mut self, a: &Aim, item: u16, form: u16, turn: f32) -> bool {
        let Aim::Block { cell, next, state, at, normal, .. } = a else { return false };
        if item == 0 || item >= PROP0 {
            return false;
        }
        // grass and snow give way to what is put on them
        let soft = matches!(fast()[id(*state) as usize].kind, block::Kind::Plant | block::Kind::Layer | block::Kind::Vine) && !matches!(fast()[id(*state) as usize].kind, block::Kind::Crop);
        let c = if soft { *cell } else { *next };
        let here = self.store.get(c.0, c.1, c.2);
        if form == SHEET_FORM && block::cut(*state) == block::SHEET && normal.y.abs() < 0.5 {
            // (not on top of one that is there already, a step out from the wall)
            return false;
        }
        if form == SHEET_FORM && here.is_some_and(|h| id(h) == item && matches!(meta(h) & 31, 22..=25)) {
            // there is one in this corner, on the other wall: now there are two
            let was = here.map_or(0, |h| (meta(h) & 31) - shape::PLATE) as usize;
            let Some(new) = (0..4).find(|k| normal.y.abs() < 0.5 && DIR[*k] == (-normal.x as i32, -normal.z as i32)) else { return false };
            let first = if (was + 1) % 4 == new { was } else if (new + 1) % 4 == was { new } else { return false };
            let s = st(item, shape::PLATE_L + first as u16);
            space::put(&self.store, c.0, c.1, c.2, s);
            self.changed(c);
            self.events.push(Event::Sound { name: dig_sound(s), at: Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5), loud: 0.5 });
            self.me().practise(Skill::Build, 0.02);
            self.soc.mine.insert((c.0 >> 2, c.2 >> 2));
            return true;
        }
        if !here.is_some_and(|s| matches!(fast()[id(s) as usize].kind, block::Kind::Air | block::Kind::Plant | block::Kind::Liquid | block::Kind::Layer | block::Kind::Vine)) {
            return false;
        }
        // what lines a wall goes on the wall it was pressed against, and otherwise on the one that is faced
        let d = facing(turn);
        let d = if matches!(form, 3 | SHEET_FORM) && normal.y.abs() < 0.5 { (0..4).find(|k| DIR[*k] == (-normal.x as i32, -normal.z as i32)).unwrap_or(d) } else { d };
        let b = &BLOCKS[item as usize];
        let up = at.y - at.y.floor() > 0.5;
        let s = match b.kind {
            block::Kind::Mat | block::Kind::Glass => st(item, shaped(form, d, up && normal.y < 0.5 || normal.y < -0.5)),
            block::Kind::Door => {
                let u = (c.0, c.1 + 1, c.2);
                if !self.store.get(u.0, u.1, u.2).is_some_and(|s| s == AIR) {
                    return false;
                }
                space::put(&self.store, u.0, u.1, u.2, st(item, d as u16 | 8));
                self.changed(u);
                st(item, d as u16)
            }
            block::Kind::Ladder | block::Kind::Vine => {
                if normal.y.abs() > 0.5 {
                    return false;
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
            if self.shades.iter().any(|q| q.pos.x + 0.22 > lo.x && q.pos.x - 0.22 < hi.x && q.pos.z + 0.22 > lo.z && q.pos.z - 0.22 < hi.z && q.pos.y < hi.y - 0.02 && q.pos.y + q.tall > lo.y) {
                return false;
            }
        }
        space::put(&self.store, c.0, c.1, c.2, s);
        self.changed(c);
        self.events.push(Event::Sound { name: dig_sound(s), at: Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5), loud: 0.5 });
        self.me().practise(Skill::Build, 0.02);
        // (nobody builds a house on somebody else's wall)
        self.soc.mine.insert((c.0 >> 2, c.2 >> 2));
        true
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
    pub fn lift(&mut self, id: u32, cx: i32, cz: i32) -> Option<Prop> {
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
        match a {
            Aim::Person { id, .. } => self.with_person(v, *id),
            Aim::Prop { prop, .. } => self.with_prop(v, prop),
            Aim::Thing { id, .. } => {
                self.pick_up(*id);
                Then::Nothing
            }
            Aim::Block { cell, state, .. } => self.with_block(v, *cell, *state),
            Aim::Beast { id, .. } => self.with_beast(v, *id),
            Aim::Wheels { id, side, .. } => self.with_vehicle(v, *id, *side),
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
        let now = self.soc.clock.t;
        match v {
            Verb::Talk => Then::OpenTalk(id),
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
            Verb::Search => Then::OpenBox(Box_::Person(id)),
            Verb::Tend => {
                let k = self.me().skill(Skill::Medicine);
                let mut used = 0;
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
                self.events.push(Event::Strike { who: id, part: Part::Chest, dir, force: 0.1 });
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
                    self.soc.wrong(Deed::Seized, PLAYER, id, -0.9, at.into(), &seen);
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
                if let Some(q) = self.lift(q.id, cx, cz) {
                    // (an empty cup is still a cup, and a gilt one is still gilt)
                    let mut s = self.bagged(&q);
                    self.bind_text(&mut s, &q);
                    let worth = s.value();
                    self.give(s);
                    self.events.push(Event::Sound { name: "pop", at, loud: 0.4 });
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
                        if let Some(q) = self.lift(q.id, cx, cz).filter(|_| d.tags.contains(&"dish")) {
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
        mine || self.soc.land.lot_at(y.x.floor() as i32, y.z.floor() as i32) == Some(l) && self.roofed(y)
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
                }
                self.swing(c, v == Verb::Open);
                Then::Nothing
            }
            Verb::Knock => {
                self.events.push(Event::Sound { name: "knock", at, loud: 0.8 });
                self.noises.push(Noise { at, loud: 16.0, by: PLAYER, dire: false, plea: Plea::None });
                let eye = self.you.eye;
                let inside = self.near(at, 14.0).find(|q| q.kind == Being::Person).map(|q| q.id);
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
                if self.me().bag.count(LOCKPICK) == 0 {
                    return Then::Say("You would need a lockpick.".into());
                }
                let k = self.me().skill(Skill::Stealth);
                let ok = self.rng.chance(0.35 + 0.6 * k);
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
                    self.events.push(Event::Toast(t));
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

    /// Everything a bench offers, and whether the bag can supply it.
    pub fn recipes(&self, bench: block::Id) -> Vec<(usize, bool)> {
        let bag = &self.soc.p(PLAYER).bag;
        RECIPES.iter().enumerate().filter(|(_, r)| r.station == bench || r.station == 0 && bench == 0).map(|(i, r)| (i, r.take.iter().all(|(id, n)| bag.enough(*id) >= *n as u32))).collect()
    }
    pub fn make(&mut self, recipe: usize) -> bool {
        let Some(r) = RECIPES.get(recipe) else { return false };
        if !r.take.iter().all(|(id, n)| self.soc.p(PLAYER).bag.enough(*id) >= *n as u32) {
            return false;
        }
        for (id, n) in r.take {
            self.me().bag.spend(*id, *n);
        }
        let skill = self.me().skill(r.skill);
        let g = if r.station == 0 { 0.0 } else { self.at_bench.map_or(0, |c| self.grade(c)) as f32 };
        let mut s = Stack::new(r.make.0, r.make.1);
        if s.def().stack == 1 {
            // a first knife is rarely a good one, but a good bench forgives a lot
            s.q = (3.4 - skill * 2.8 - g * 0.55 + self.rng.normal(0.0, 0.5)).round().clamp(1.0, 5.0) as u8;
        } else if self.rng.chance(skill * 0.4 + g * 0.15) {
            s.n += 1;
        }
        self.me().practise(r.skill, r.secs * 0.12);
        self.give(s);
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
        let k = self.me().skill(Skill::Craft);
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
        let town = self.soc.p(id).town as usize;
        let local = self.soc.towns[town].market.price(s.id) / s.def().value.max(0.01);
        let like = self.soc.p(id).tie(PLAYER).map_or(0.0, |t| t.like);
        let k = self.soc.p(PLAYER).skill(Skill::Trade);
        let greed = if self.soc.p(id).has_tag("greedy") { 0.12 } else { 0.0 };
        let base = s.value() * local.clamp(0.4, 3.5);
        if selling { (base * (0.52 + 0.22 * k + 0.12 * like - greed)).max(0.1) } else { (base * (1.32 - 0.26 * k - 0.16 * like + greed)).max(0.2) }
    }
    /// Swap money for goods. Returns what went wrong, if anything did.
    /// Is that something to hand to somebody of their age? (Drink, tobacco and the odd things are for the grown, whoever gives them.)
    pub fn may_have(&self, id: Id, item: u16) -> bool {
        self.soc.p(id).adult(&self.soc.clock) || !(item::prop_of(item).is_some_and(crate::world::props::grown) || matches!(item::def(item).kind, What::Food { drunk, .. } if drunk > 0.02))
    }
    pub const TOO_YOUNG: &'static str = "That is not for somebody their age.";

    pub fn deal(&mut self, id: Id, slot: usize, n: u16, selling: bool) -> Result<f32, String> {
        let shop = self.wares(id);
        let (from, to) = if selling { (Box_::Me, shop) } else { (shop, Box_::Me) };
        let Some(s) = self.open_box(from).slots.get(slot).and_then(|s| s.clone()) else { return Err("There is nothing there.".into()) };
        if s.locked() {
            return Err("That is round somebody's neck.".into());
        }
        if !self.may_have(if selling { id } else { PLAYER }, s.id) {
            return Err(Self::TOO_YOUNG.into());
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
        Ok(bill)
    }
    /// A present. They remember who gave it and what it was worth.
    pub fn gift(&mut self, id: Id, slot: usize) -> Option<String> {
        let s = self.me().bag.slots.get(slot)?.as_ref()?;
        let (locked, item) = (s.locked(), s.id);
        if locked || !self.may_have(id, item) {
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
        let name = one.name();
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
        let said = super::talk::line(&self.soc, id, PLAYER, &super::talk::Topic::Thanks, &mut r);
        let q = self.soc.p_mut(id);
        q.keep_word(now, Voice::Deed, format!("You give {given} {}.", item::some(1, &name)));
        if q.body.conscious() {
            q.keep_word(now, Voice::Them, said);
        }
        Some(name)
    }

    /// Close one's eyes and let the hours go by.
    pub fn sleep(&mut self, hours: f32) {
        let t = self.soc.clock.t + hours as f64 * 60.0;
        self.let_pass(t);
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, Goal::Sleep, hours);
        // a good bed is worth an hour or two; a heap of rags costs them
        if let Some(Use::Sleep(v)) = self.nook.map(|n| props::DEFS[n.0 as usize].what) {
            let n = &mut self.me().need;
            n.add("sleep", (v - 0.55) * 0.02 * hours);
            n.add("comfort", (v - 0.35) * 0.08 * hours);
        }
        self.muster();
    }

    /// The player's own body and needs, once a step.
    pub fn keep_you(&mut self, dt: f32) {
        if self.god || self.creative {
            let m = self.me();
            m.need = Needs { food: 1.0, water: 1.0, sleep: 1.0, relief: 1.0, wash: 1.0, company: 1.0, fun: 1.0, comfort: 1.0, safety: 1.0, purpose: 1.0 };
            m.body = super::med::Body { scars: std::mem::take(&mut m.body.scars), ..Default::default() };
        }
        if !self.you.here || !self.soc.p(PLAYER).alive() {
            return;
        }
        let hours = dt * self.soc.pace / 60.0;
        let still = self.you.vel.length() < 0.2;
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, if still { Goal::Rest } else { Goal::Guard }, hours);
        self.settle_in(hours);
        let m = self.me();
        if still {
            // standing about is not rest
            m.need.comfort = (m.need.comfort - 0.6 * hours).max(0.0);
        }
        // an empty belly eats the rest of you
        if m.need.food <= 0.0 {
            m.body.blood = (m.body.blood - 0.012 * hours).max(0.3);
            m.muscle = (m.muscle - 0.004 * hours).max(0.02);
        }
        if m.need.water <= 0.0 {
            m.body.blood = (m.body.blood - 0.05 * hours).max(0.3);
        }
        if m.need.sleep <= 0.02 {
            m.body.drowsy = m.body.drowsy.max(0.42);
        }
        if m.need.relief <= 0.0 {
            m.need.relief = 1.0;
            m.need.wash = 0.0;
            m.mood.shame = 1.0;
            self.events.push(Event::Toast("Oh no.".into()));
        }
        let (at, yaw) = (self.you.pos.into(), self.you.yaw);
        let m = self.me();
        (m.at, m.yaw) = (at, yaw);
    }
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

pub fn dig_sound(s: State) -> &'static str {
    let q = &fast()[id(s) as usize];
    if q.flags & f::METAL != 0 { "metal" } else if q.flags & f::ROCK != 0 { "stone" } else if q.flags & f::WOOD != 0 { "wood" } else if q.flags & f::BIO != 0 { "flesh" } else if matches!(q.kind, block::Kind::Glass) { "glass" } else if matches!(q.kind, block::Kind::Leaves | block::Kind::Plant | block::Kind::Crop | block::Kind::Vine) { "leaves" } else { "soil" }
}
