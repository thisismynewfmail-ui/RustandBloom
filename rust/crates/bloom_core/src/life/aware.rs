//! Knowing where one is, who else is there, and whether one could leave.
//!
//! Every second or two each person takes stock: how much floor they could walk over from
//! here, which doors would let them through, who is near and how they are standing, who is
//! dressed as they are, who is watching. Most of the time it comes to nothing. When it
//! begins to add up (no way out, a door that will not open, clothes that are not one's own
//! and four strangers wearing the same) it becomes a belief, and the belief has reasons
//! that can be read off it. What somebody does about it is up to them: feel along the
//! walls, dig, shout, ask the others, beg, wait for a back to be turned, or give up.

use super::item::*;
use super::live::*;
use super::med::Part;
use super::person::{Id, *};
use super::recall::{About, Haunt};
use super::space::{self, Legs};
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::body::wardrobe::Slot;
use crate::world::block::{self, *};
use crate::world::chunk::Reader;
use glam::Vec3;
use rustc_hash::FxHashSet;
use serde::{Deserialize, Serialize};

type Cell = (i32, i32, i32);

/// Squares of floor somebody must be able to reach before the question does not arise.
pub const ROAM: usize = 420;

macro_rules! signs {
    ($($id:ident $w:literal $text:literal;)*) => {
        /// Something that speaks for being held here, or against it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Sign { $($id),* }
        impl Sign {
            pub const ALL: &'static [Sign] = &[$(Sign::$id),*];
            /// How much it counts for at its plainest, below nought when it speaks against.
            pub fn weight(self) -> f32 { [$($w),*][self as usize] }
            pub fn text(self) -> &'static str { [$($text),*][self as usize] }
        }
    };
}
// To teach people to notice something new: a line here, and a line in `reasons` saying when
// it holds and how plainly.
signs! {
    NoWayOut 1.9 "there is no way out of here";
    Small 0.6 "it is hardly bigger than a cupboard";
    NoDoor 0.7 "there is not even a door";
    Locked 0.8 "the door will not open";
    Blind 0.3 "there is no window, and no light";
    Bound 2.7 "they are tied";
    Chained 3.0 "there is iron round their neck, and somebody has the other end";
    Gripped 3.4 "something has hold of them that does not get tired";
    Taken 1.0 "they did not come here by themselves";
    Strange 0.4 "they have never seen this place before";
    Alike 0.9 "everybody here has been dressed the same";
    NotMine 0.7 "these are not the clothes they put on";
    Bare 0.6 "their clothes have been taken";
    Others 0.8 "the others are being kept as well";
    Watched 0.5 "somebody is standing there watching";
    Crying 0.3 "somebody else in here is frightened";
    Long 1.0 "it has been too long";
    Hungry 0.4 "nobody has brought anything to eat or drink";
    Failed 0.5 "everything they have tried has failed";
    Home -1.5 "it is their own house";
    Meant -0.8 "they came here because they wanted to";
    Friends -0.6 "they are with people they trust";
    Big -0.6 "there is room enough to walk about";
}

/// What somebody makes of being unable to leave.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plight {
    /// how sure they are of it, 0..1
    pub sure: f32,
    /// what it rests on, and how much each counts for
    #[serde(skip)]
    pub signs: Vec<(Sign, f32)>,
    pub since: f64,
    pub at: [f32; 3],
    /// whose doing they take it to be; 0 when they have no idea
    pub by: Id,
    /// 1 any minute now .. 0 nobody is coming
    pub hope: f32,
    pub tried: Vec<Cell>,
    pub weak: Option<Weak>,
    /// they were brought: carried, dragged or put here
    pub taken: bool,
    /// how far along the realising is: 0 nothing, 1 uneasy, 2 sure, 3 beside themselves
    pub stage: u8,
    /// shouted, begged and dug, all told
    pub fails: u16,
}
impl Default for Plight {
    fn default() -> Self {
        Plight { sure: 0.0, signs: vec![], since: 0.0, at: [0.0; 3], by: 0, hope: 0.8, tried: vec![], weak: None, taken: false, stage: 0, fails: 0 }
    }
}

/// The likeliest place in a wall, and how far they have got with it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weak {
    pub cell: Cell,
    /// where one stands to work at it
    pub from: Cell,
    /// cut a step and climb, rather than go through
    pub up: bool,
    /// seconds of work already in the block being worked at
    pub done: f32,
}

/// The place one is in, and the people in it, as last taken in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// squares of floor within reach, up to `ROAM`
    pub room: f32,
    /// could they leave on their own two feet?
    pub free: bool,
    /// by when it wants looking at again, stage seconds
    pub due: f32,
    /// doors that will not open for them
    pub doors: Vec<Cell>,
    /// where the walls might give, the least trouble first
    pub walls: Vec<(Weak, f32)>,
    pub sky: bool,
    /// people within arm's reach, at a talking distance, in the same room, in sight
    pub near: [u8; 4],
    pub strangers: u8,
    pub friends: u8,
    pub alike: u8,
    pub bare: u8,
    pub tied: u8,
    pub afraid: u8,
    /// those in the same case
    pub mates: Vec<Id>,
    /// whoever is looking on and is not
    pub watcher: Id,
    /// how well they know the place, 0..1
    pub known: f32,
    /// how much of the way round them is taken up by strangers, 0..1
    pub ringed: f32,
}

/// One thing to try.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ploy {
    #[default]
    None,
    Look,
    Door(Cell),
    Walls(Vec3),
    Dig,
    Shout,
    Listen,
    Confer(Id),
    Plead(Id),
    Rush(Id),
    Bolt(Vec3),
    Pound(Vec3),
    Pace(Vec3),
    Sit,
    Weep,
    Pray,
    Sleep,
}

fn centre(c: Cell) -> Vec3 {
    Vec3::new(c.0 as f32 + 0.5, c.1 as f32, c.2 as f32 + 0.5)
}

/// Two people got up alike, and not because they do the same work.
fn matched(a: &Person, b: &Person) -> bool {
    let same = |s: Slot| match (a.wear.get(s), b.wear.get(s)) { (Some(x), Some(y)) => Some(x.def == y.def), (None, None) => None, _ => Some(false) };
    let v = [same(Slot::OuterTop), same(Slot::OuterBottom), same(Slot::Jacket)];
    let livery = a.role == b.role && a.role != Role::Stock && a.role != Role::None;
    !livery && v.iter().any(|x| *x == Some(true)) && v.iter().all(|x| *x != Some(false))
}

impl Stage {
    /// Seconds it would take somebody to get through a block with what they have on them.
    pub fn effort(&self, id: Id, s: State) -> (f32, u16) {
        let b = &BLOCKS[(block::id(s) as usize).min(BLOCKS.len() - 1)];
        if b.hard > 900.0 {
            return (f32::MAX, 0);
        }
        let p = self.soc.p(id);
        let fits = |t: Tool| match t {
            Tool::Pick => b.flags & (f::ROCK | f::METAL) != 0,
            Tool::Axe | Tool::Saw => b.flags & f::WOOD != 0 || matches!(b.kind, block::Kind::Leaves | block::Kind::Door | block::Kind::Model),
            Tool::Shovel | Tool::Hoe => b.flags & (f::SOIL | f::SAND) != 0 || b.kind == block::Kind::Layer,
            Tool::Hammer => b.flags & f::ROCK != 0 || b.kind == block::Kind::Glass,
            _ => false,
        };
        let tool = p.bag.iter().filter(|s| matches!(s.def().kind, What::Use(t) if fits(t))).map(|s| (7.0 - s.q as f32 * 0.6, s.id)).max_by(|a, b| a.0.total_cmp(&b.0));
        // fingernails: earth gives, wood splinters, mortar comes out a crumb at a time, and
        // iron does not notice
        if tool.is_none() && b.flags & f::METAL != 0 {
            return (f32::MAX, 0);
        }
        let bare = if b.flags & f::ROCK != 0 { 0.035 } else if b.flags & f::WOOD != 0 { 0.12 } else { 0.7 } * (0.6 + 0.8 * p.muscle);
        let (k, id) = tool.unwrap_or((bare, 0));
        (b.hard.max(0.05) * 0.9 / k * 1.6, id)
    }

    /// Take stock of the place and the people in it.
    pub(super) fn look_round(&mut self, a: &mut Live) {
        let store = self.store.clone();
        // (a table is not a wall: whoever is hemmed in by chairs knows what to do about it)
        let legs = Legs { haul: 1.15, squeeze: true, ..self.legs(a) };
        let from = if a.anchored { let at = a.pos; self.step_off(at, 1, |q| (q - at).length()).unwrap_or(at) } else { a.pos };
        let mut s = Scene { due: self.time + a.rng.range(2.6, 4.4), ..Default::default() };
        let cells = self.space.roam(&store, from, &legs, ROAM);
        let Some(cells) = cells.filter(|_| a.touch.water < 0.4 && (a.touch.ground || a.anchored)) else {
            // in the air, or swimming: ask again presently
            a.scene.due = self.time + 0.8;
            return;
        };
        s.room = cells.len() as f32;
        // there was more of it than they could take in
        s.free = self.space.spent;
        let mut rd = Reader::new(&store);
        let c = a.pos.floor().as_ivec3();
        s.sky = rd.top(c.x, c.z).is_some_and(|t| t as f32 <= a.pos.y + 0.6);
        if !s.free {
            self.edges(a.id, &cells, &legs, &mut s);
        }
        // ---- whether they know it
        let now = self.soc.clock.t;
        let q = self.soc.p(a.id);
        let lot = self.soc.land.lot_at(c.x, c.z);
        let own = lot.is_some_and(|l| q.home.is_some_and(|h| (h.town, h.lot) == l) || q.post.is_some_and(|h| (h.town, h.lot) == l));
        s.known = if own { 1.0 } else if let Some(h) = lot.and_then(|l| q.place(l)) { h.firm(now) } else if lot.is_none() && self.soc.land.town_at(c.x, c.z).is_some_and(|t| t.place == q.town) { 0.6 } else { 0.0 };
        // ---- who is here
        let (mut arcs, me) = (0u16, a.pos);
        let v: Vec<Shade> = self.near(me, 13.0).filter(|q| q.id != a.id && !q.head && matches!(q.kind, Being::Person | Being::You)).copied().collect();
        for q in v {
            let d = (q.pos - me).length();
            if d > 3.0 && !a.seen.iter().any(|w| w.id == q.id && w.t < 3.0 && w.sure > 0.3) {
                continue;
            }
            let t = self.soc.p(a.id).tie(q.id);
            let (like, known) = t.map_or((0.0, 0.0), |t| (t.like, t.known));
            for (k, r) in [0.8, 1.7, 4.5, 13.0].into_iter().enumerate() {
                s.near[k] += (d < r) as u8;
            }
            if known < 0.12 { s.strangers += 1 } else if like > 0.25 { s.friends += 1 }
            if d < 2.6 && like < 0.2 {
                let w = (yaw_of(q.pos - me) / std::f32::consts::TAU * 12.0).rem_euclid(12.0) as u32;
                arcs |= 0b111 << w;
            }
            let (x, y) = (self.soc.p(a.id), self.soc.p(q.id));
            let l = self.get(q.id);
            let kept = l.is_some_and(|l| l.bound != Bound::Free) || y.plight.as_ref().is_some_and(|p| p.sure > 0.5) || y.role == Role::Stock;
            s.alike += matched(x, y) as u8;
            s.bare += (q.bare > 0.75) as u8;
            s.tied += l.is_some_and(|l| l.bound != Bound::Free) as u8;
            s.afraid += (y.mood.fear + l.map_or(0.0, |l| l.heat.fear) > 0.7) as u8;
            if kept {
                s.mates.push(q.id);
            } else {
                let to = (me - q.eye).normalize_or_zero();
                let look = if q.id == PLAYER { self.you.look } else { dir_of(q.yaw) };
                if look.dot(to) > 0.86 && like < 0.5 && a.seen.iter().any(|w| w.id == q.id && w.t < 1.0) {
                    s.watcher = q.id;
                }
            }
        }
        s.ringed = ((arcs | arcs >> 12) & 0xFFF).count_ones() as f32 / 12.0;
        a.scene = s;
    }

    /// Go round the edge of what can be reached: doors that will not open, and where the
    /// wall is thinnest.
    fn edges(&mut self, who: Id, cells: &[Cell], legs: &Legs, s: &mut Scene) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let inside: FxHashSet<Cell> = cells.iter().copied().collect();
        let mut best: Vec<(Weak, f32)> = vec![];
        for (n, &(x, y, z)) in cells.iter().enumerate() {
            for (dx, dz) in DIR {
                let (tx, tz) = (x + dx, z + dz);
                if (-1..=1).any(|d| inside.contains(&(tx, y + d, tz))) {
                    continue;
                }
                let (lo, hi) = (r.get(tx, y, tz), r.get(tx, y + 1, tz));
                let door = |b: State| fast()[block::id(b) as usize].kind == block::Kind::Door;
                if door(lo) || door(hi) {
                    let c = (tx, if door(lo) && meta(lo) & 8 == 0 { y } else if door(lo) { y - 1 } else { y + 1 }, tz);
                    if !legs.opens(tx, tz) && !s.doors.contains(&c) {
                        s.doors.push(c);
                    }
                }
                // every other square will do to judge a big place by
                if cells.len() > 90 && n % 2 == 1 {
                    continue;
                }
                let work = |v: [State; 2]| v.iter().filter(|b| !passable(**b)).map(|b| self.effort(who, *b).0).sum::<f32>();
                let through = work([lo, hi]);
                let open = passable(r.get(tx + dx, y, tz + dz)) && passable(r.get(tx + dx, y + 1, tz + dz));
                let mut add = |up: bool, w: f32| if w < 1500.0 && w > 0.0 {
                    best.push((Weak { cell: (tx, y, tz), from: (x, y, z), up, done: 0.0 }, w));
                };
                add(false, through * if open { 0.6 } else { 2.2 });
                // out of a pit one goes by steps
                if passable(r.get(x, y + 2, z)) && !passable(lo) {
                    let step = work([hi, r.get(tx, y + 2, tz)]);
                    add(true, (step + 0.5) * if r.top(tx, tz).is_some_and(|t| t <= y + 6) { 0.9 } else { 2.4 });
                }
            }
        }
        best.sort_by(|a, b| a.1.total_cmp(&b.1));
        best.truncate(4);
        s.walls = best;
    }

    /// Everything about the present case that speaks for or against being held.
    fn reasons(&self, a: &Live) -> Vec<(Sign, f32)> {
        let (s, p) = (&a.scene, self.soc.p(a.id));
        let q = p.plight.as_deref();
        let e = self.soc.errands[a.id as usize].as_ref();
        let mut v: Vec<(Sign, f32)> = vec![];
        let mut add = |k: Sign, plain: f32| if plain > 0.01 { v.push((k, k.weight() * plain.min(1.5))) };
        if !s.free {
            add(Sign::NoWayOut, if s.room < 60.0 { 1.0 } else if s.room < 200.0 { 0.75 } else { 0.5 });
            add(Sign::Small, (1.0 - s.room / 14.0).max(0.0) * 1.4);
            add(Sign::NoDoor, s.doors.is_empty() as u8 as f32 * if s.sky { 0.4 } else { 1.0 });
            add(Sign::Locked, q.map_or(0, |q| q.tried.iter().filter(|c| s.doors.contains(c)).count()) as f32 * 0.8);
            add(Sign::Blind, (!s.sky && a.lit < 0.25) as u8 as f32);
            add(Sign::Big, ((s.room - 160.0) / 200.0).clamp(0.0, 1.0));
        }
        add(Sign::Bound, matches!(a.bound, Bound::Cuffed | Bound::Tied | Bound::Hung) as u8 as f32);
        add(Sign::Chained, (a.bound == Bound::Led) as u8 as f32);
        add(Sign::Gripped, (a.bound == Bound::Fast) as u8 as f32);
        add(Sign::Taken, q.is_some_and(|q| q.taken) as u8 as f32);
        add(Sign::Strange, 1.0 - s.known);
        // these mean little by themselves, and a good deal in a locked room
        let shut = if s.free && a.bound == Bound::Free { 0.4 } else { 1.0 };
        add(Sign::Alike, s.alike.min(3) as f32 * 0.45 * shut);
        add(Sign::NotMine, (p.dressed != 0 && p.dressed == p.outfit_key()) as u8 as f32 * shut);
        add(Sign::Bare, (p.bare() > 0.75 && (p.dressed != 0 || !s.free)) as u8 as f32 * (0.7 + 0.25 * s.bare.min(3) as f32) * shut);
        add(Sign::Others, s.mates.len().min(3) as f32 * 0.45);
        add(Sign::Watched, (s.watcher != 0 && !s.free) as u8 as f32 * if a.eyed > 3.0 { 1.3 } else { 0.7 });
        add(Sign::Crying, s.afraid.min(2) as f32 * 0.5 * shut);
        if let Some(q) = q {
            let hours = ((self.soc.clock.t - q.since) / crate::time::HOUR) as f32;
            if !s.free || a.bound != Bound::Free {
                add(Sign::Long, (hours / 4.0).min(1.0));
                add(Sign::Hungry, ((hours > 1.0) as u8 as f32) * (0.4 - p.need.food.min(p.need.water)).max(0.0) * 2.5);
                add(Sign::Failed, (q.fails as f32 / 6.0).min(1.0));
            }
        }
        let c = a.pos.floor().as_ivec3();
        let here = self.soc.land.lot_at(c.x, c.z);
        let taken = q.is_some_and(|q| q.taken);
        if !taken {
            add(Sign::Home, (here.is_some() && here == p.home.map(|h| (h.town, h.lot))) as u8 as f32);
            add(Sign::Meant, (a.arrived && e.is_some_and(|e| e.lot.is_some() && e.lot == here) && p.role != Role::Stock) as u8 as f32);
            add(Sign::Friends, (s.friends as f32 * 0.5).min(1.0) * (p.role != Role::Stock) as u8 as f32);
        }
        v
    }

    /// Weigh it all up, and let the belief move toward what it comes to.
    pub(super) fn judge(&mut self, a: &mut Live, secs: f32) {
        let v = self.reasons(a);
        let held = !a.scene.free || a.bound != Bound::Free;
        if !held && self.soc.p(a.id).plight.is_none() && v.iter().map(|x| x.1).sum::<f32>() < 1.6 {
            return;
        }
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let now = self.soc.clock.t;
        let p = self.soc.p(a.id);
        let has = |s: &str| p.has_tag(s) as u8 as f32;
        // some look for the worst, and some take a lot of convincing
        let wary = (1.0 + 0.16 * t.neuro - 0.08 * t.agree + 0.14 * has("anxious") + 0.10 * has("sceptical") + 0.08 * has("clever") - 0.12 * has("steady") - 0.10 * has("daydreamer")).clamp(0.6, 1.6);
        let z: f32 = v.iter().map(|x| if x.1 > 0.0 { x.1 * wary } else { x.1 }).sum::<f32>() - 2.1;
        let to = 1.0 / (1.0 + (-z * 1.5).exp());
        let quick = 0.09 + 0.03 * t.learn.max(-1.0) + if a.bound != Bound::Free { 0.5 } else { 0.0 };
        let at = a.pos;
        let first = p.plight.is_none();
        if first && to < 0.22 {
            return;
        }
        let watcher = a.scene.watcher;
        let long = a.eyed > 4.0;
        let q = self.soc.p_mut(a.id).plight.get_or_insert_with(|| Box::new(Plight { since: now, at: at.into(), ..Default::default() }));
        let k = 1.0 - (-secs * if to > q.sure { quick } else if held { 0.05 } else { 0.4 }).exp();
        q.sure += (to - q.sure) * k;
        q.signs = v;
        // whoever stands there looking on, and does nothing, is part of it
        if q.by == 0 && long && held && q.sure > 0.5 {
            q.by = watcher;
        }
        let (sure, stage, by) = (q.sure, q.stage, q.by);
        let want = if sure > 0.86 { 3 } else if sure > 0.62 { 2 } else if sure > 0.36 { 1 } else { 0 };
        if want > stage {
            q.stage = stage + 1;
            self.dawns(a, stage + 1, by);
        }
        // it does not let go of them while it lasts
        if held {
            a.feel("fear", sure * secs * 0.10 * (1.2 + 0.4 * t.neuro).max(0.3));
            let q = self.soc.p_mut(a.id);
            if !q.fate.paused {
                q.need.safety = (q.need.safety - sure * secs * 0.02).max(0.0);
            }
        } else if !held && sure > 0.3 && stage >= 2 {
            self.away(a);
        } else if !held && sure < 0.12 {
            self.soc.p_mut(a.id).plight = None;
        }
    }

    /// The moment it comes home to them.
    fn dawns(&mut self, a: &mut Live, stage: u8, by: Id) {
        let now = self.soc.clock.t;
        a.feel("fear", 0.12 + 0.16 * stage as f32);
        a.feel("surprise", 0.25);
        // (on a chain in a meadow nobody asks where the door has gone)
        let led = self.leash(a.id).map(|l| l.bearing).filter(|_| a.scene.free && stage > 2);
        let t = if let Some(b) = led { Topic::Collared(b) } else if a.scene.free { Topic::Tethered(stage) } else { Topic::Held(stage) };
        // (whoever something has hold of has words of their own for that, and nowhere to look round to: `fast`)
        let fast = a.bound == Bound::Fast;
        if !fast {
            self.utter_at(a, if led.is_some() { PLAYER } else { 0 }, &t, [0.3, 0.5, 0.9][(stage as usize - 1).min(2)]);
        }
        if stage == 1 && !fast {
            a.play(Act::LookAround, 2.6);
        }
        if stage == 2 {
            let town = self.soc.p(a.id).town;
            let p = self.soc.p_mut(a.id);
            p.remember(Memory { when: now, act: Deed::Seized, by, to: p.id, place: town, feel: -0.9, sure: 1.0, from: 0, note: String::new() });
            if by != 0 {
                let t = p.tie_mut(by, now);
                (t.like, t.trust, t.fear) = ((t.like - 0.5).max(-1.0), -1.0, (t.fear + 0.5).min(1.0));
            }
            a.chat = None;
            a.plan.clear();
        }
    }

    /// Out, and clear of it. What they do next is up to them; that they will not forget is
    /// certain.
    fn away(&mut self, a: &mut Live) {
        let now = self.soc.clock.t;
        let Some(q) = self.soc.p_mut(a.id).plight.take() else { return };
        let town = self.soc.p(a.id).town;
        let p = self.soc.p_mut(a.id);
        p.remember(Memory { when: now, act: Deed::Escaped, by: p.id, to: q.by, place: town, feel: 0.4, sure: 1.0, from: 0, note: String::new() });
        let h = Haunt { worth: -1.0, ..Haunt::new(About::Dread, None, q.at, now) };
        p.impress(h, 0.9).worth = -1.0;
        p.mood.fear = p.mood.fear.max(0.35);
        a.feel("joy", 0.5);
        a.feel("surprise", 0.2);
        a.ploy = Ploy::None;
        a.stance = Stance::Stand;
        a.act = Act::None;
        a.plan.clear();
        self.utter_at(a, 0, &Topic::Freed, 0.5);
        let m = Memory { when: now, act: Deed::Seized, by: q.by, to: a.id, place: town, feel: -0.9, sure: 1.0, from: 0, note: String::new() };
        self.soc.take_up(a.id, &m, q.at, 0);
        // put some ground between
        let from = self.shade(q.by).map_or(Vec3::from(q.at), |s| s.pos);
        a.react = React::Flee { from, t: 7.0 };
    }

    /// They have been moved, or tied, or shut in, and it was not their idea.
    pub fn taken(&mut self, id: Id, by: Id) {
        let now = self.soc.clock.t;
        let at = self.get(id).map_or([0.0; 3], |a| a.pos.into());
        let q = self.soc.p_mut(id).plight.get_or_insert_with(|| Box::new(Plight { since: now, at, ..Default::default() }));
        q.taken = true;
        if by != 0 {
            q.by = by;
        }
    }

    // ------------------------------------------------------------- and doing something about it

    /// Held, and knowing it: nothing else is on their mind. None when it is not, and the day
    /// goes on.
    pub(super) fn fret(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        let q = self.soc.p(a.id).plight.as_deref()?;
        let held = !a.scene.free || a.bound != Bound::Free;
        if q.sure < 0.45 || !held && a.ploy == Ploy::None {
            if a.ploy != Ploy::None {
                self.lay_off(a);
            }
            return None;
        }
        if a.anchored && !matches!(a.ploy, Ploy::Sleep) {
            self.dismount(a);
        }
        a.ploy_t -= dt;
        if a.ploy == Ploy::None || a.ploy_t <= 0.0 {
            self.lay_off(a);
            a.ploy = self.scheme(a);
            let hot = (a.heat.fear + a.heat.anger).min(1.0);
            a.ploy_t = match a.ploy {
                Ploy::Dig => 14.0,
                Ploy::Sit | Ploy::Pray => a.rng.range(8.0, 22.0),
                Ploy::Sleep => a.rng.range(40.0, 90.0),
                Ploy::Weep => a.rng.range(6.0, 14.0),
                Ploy::Shout => 2.4,
                Ploy::Look => a.rng.range(1.6, 3.2),
                _ => a.rng.range(5.0, 9.0),
            } * (1.25 - 0.55 * hot);
            a.sub = 0.0;
            a.t = 0.0;
        }
        a.t += dt;
        a.sub -= dt;
        Some(self.try_it(a, dt))
    }

    fn lay_off(&mut self, a: &mut Live) {
        a.ploy = Ploy::None;
        a.act = Act::None;
        a.tgt = None;
        a.hold = [0; 2];
        a.halt();
        if !a.anchored && !matches!(a.stance, Stance::Hang | Stance::Held | Stance::Down | Stance::Swim) {
            a.stance = Stance::Stand;
        }
    }

    /// What to try next. Nobody decides this in advance: it falls out of who they are, what
    /// they have found, who is watching and how much hope is left.
    fn scheme(&mut self, a: &mut Live) -> Ploy {
        let ph = self.soc.p_mut(a.id).pheno();
        let social = self.soc.social(a.id);
        let t = &ph.temper;
        let p = self.soc.p(a.id);
        let Some(q) = p.plight.as_deref() else { return Ploy::None };
        let s = &a.scene;
        let has = |w: &str| p.has_tag(w) as u8 as f32;
        let grown = p.adult(&self.soc.clock);
        let brave = 0.35 * t.aggro + 0.2 * t.self_control - 0.35 * t.neuro + 0.3 * has("brave") + p.muscle - 0.5;
        let (fear, anger, sad) = ((a.heat.fear + p.mood.fear * 0.5).min(1.0), (a.heat.anger + p.mood.anger * 0.5).min(1.0), p.mood.sadness.max(p.mood.grief));
        let hands = !matches!(a.bound, Bound::Cuffed | Bound::Hung) && p.body.arms().iter().any(|h| *h > 0.4);
        let watched = s.watcher != 0;
        // some will not let themselves be seen trying
        let sly = watched as u8 as f32 * (0.55 + 0.15 * t.self_control + 0.2 * has("sly") + 0.15 * has("clever") - 0.3 * anger).clamp(0.0, 0.95);
        let (hope, tired) = (q.hope, 1.0 - p.body.wind.min(p.need.sleep * 1.6).clamp(0.0, 1.0));
        let mut v: Vec<(Ploy, f32)> = vec![(Ploy::Look, if q.tried.is_empty() && q.fails < 2 { 1.3 } else { 0.35 })];
        // a way has opened
        if s.free && a.bound == Bound::Free {
            let far = a.pos + dir_of(a.yaw) * 30.0;
            let home = p.home.map_or(far, |h| Vec3::from(self.soc.entry((h.town, h.lot))));
            let dare = 3.0 + 4.0 * hope + brave * 2.0 - watched as u8 as f32 * (1.6 + 2.0 * fear);
            v.push((Ploy::Bolt(if (home - a.pos).length() < 160.0 { home } else { far }), dare.max(0.3)));
        }
        for c in s.doors.iter().filter(|c| !q.tried.contains(c)) {
            v.push((Ploy::Door(*c), 2.4 * (0.4 + hope) * (1.0 - sly * 0.6)));
        }
        let weak = q.weak.or(s.walls.first().map(|w| w.0));
        let cost = s.walls.first().map_or(f32::MAX, |w| w.1);
        if hands {
            if q.weak.is_none() && !s.walls.is_empty() {
                let (w, _) = s.walls[a.rng.below(s.walls.len())];
                v.push((Ploy::Walls(centre(w.from)), 0.9 * (0.3 + hope) * (1.0 - sly * 0.7)));
            }
            // how long would they scratch at a wall? The patient and the desperate, for hours
            let patience = 40.0 * (1.6 + 0.5 * t.consc + 0.4 * t.self_control + 1.5 * q.sure).max(0.4);
            if weak.is_some() && (q.fails > 0 || !q.tried.is_empty() || s.doors.is_empty()) {
                v.push((Ploy::Dig, 2.0 * (0.25 + hope) * (patience / (patience + cost)) * 1.6 * (1.0 - sly)));
            }
            v.push((Ploy::Pound(s.doors.first().map_or_else(|| s.walls.first().map_or(a.pos, |w| centre(w.0.cell)), |c| centre(*c))), (0.9 * anger + 0.3 * t.aggro.max(0.0) + 0.3 * fear) * (0.3 + hope) * (1.0 - sly)));
        }
        let quiet = 1.0 / (1.0 + q.fails as f32 * 0.12);
        v.push((Ploy::Shout, (0.45 + 1.8 * social.loud) * q.sure * (0.2 + hope) * quiet * (1.0 - sly * 0.8)));
        v.push((Ploy::Listen, 0.18 + 0.12 * t.self_control.max(0.0)));
        for m in s.mates.iter().filter(|m| **m != PLAYER) {
            let last = a.met.get(m).copied().unwrap_or(-1e9);
            if self.soc.clock.t - last > 6.0 {
                v.push((Ploy::Confer(*m), (0.5 + social.warm) * 0.9 * if watched { 0.6 } else { 1.0 }));
            }
        }
        if watched && !super::beast::is_beast(s.watcher) {
            let captor = if q.by == s.watcher { 1.0 } else { 0.7 };
            v.push((Ploy::Plead(s.watcher), (0.6 + 0.9 * fear + 0.2 * t.agree - 0.5 * brave.max(0.0)) * quiet * captor));
            let d = self.shade(s.watcher).map_or(99.0, |w| (w.pos - a.pos).length());
            if grown && s.free && d < 5.0 && a.bound != Bound::Hung {
                v.push((Ploy::Rush(s.watcher), (brave + anger - 0.35).max(0.0) * 2.2));
            }
        }
        // somewhere to walk to and back again
        let w = a.rng.f32() * std::f32::consts::TAU;
        let r = (s.room.sqrt() * 0.42).clamp(0.8, 5.0);
        v.push((Ploy::Pace(a.pos + Vec3::new(w.cos(), 0.0, w.sin()) * r), 0.35 + 0.35 * t.neuro.max(0.0) + 0.6 * fear * (0.3 + hope)));
        v.push((Ploy::Sit, 0.25 + 1.5 * (1.0 - hope) + 0.8 * tired));
        v.push((Ploy::Weep, (0.15 + 0.8 * fear + 0.9 * sad) * (1.1 - hope) * (1.1 - 0.35 * t.self_control).max(0.2)));
        v.push((Ploy::Pray, (0.06 + 0.9 * has("devout")) * (1.2 - hope)));
        if p.need.sleep < 0.14 {
            v.push((Ploy::Sleep, 3.0 * (1.2 - fear)));
        }
        let k: Vec<f32> = v.iter().map(|x| x.1.max(0.0)).collect();
        v[a.rng.weighted(&k)].0
    }

    /// It did not work, or it might be working.
    fn toll_on(&mut self, a: &Live, up: f32) {
        if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
            q.hope = (q.hope + up).clamp(0.0, 1.0);
            // (sitting there losing heart is not an attempt)
            if up < -0.005 {
                q.fails = q.fails.saturating_add(1);
            }
        }
    }

    fn try_it(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        let mut want = Vec3::ZERO;
        let hot = (a.heat.fear + a.heat.anger).min(1.0);
        let pace = if hot > 0.6 { Pace::Brisk } else { Pace::Walk };
        match a.ploy {
            Ploy::None => {}
            Ploy::Look => {
                if a.act == Act::None {
                    a.act = Act::LookAround;
                }
            }
            Ploy::Listen => {
                a.act = Act::None;
                a.focus = Focus { at: a.eye() + dir_of(a.yaw) * 3.0, who: 0, pull: 0.9, until: self.time + 0.4 };
            }
            Ploy::Door(c) => {
                let at = centre(c);
                match self.go(a, at, 1.25, pace, dt) {
                    Reach::Going(v) => want = v,
                    Reach::Cannot => a.ploy_t = 0.0,
                    Reach::There => {
                        a.halt();
                        self.turn(a, yaw_of(at - a.pos), dt);
                        (a.act, a.tgt) = (Act::Open, Some(at + Vec3::Y * 1.0));
                        if a.sub <= 0.0 {
                            a.sub = 1.1;
                            self.events.push(Event::Sound { name: "door_rattle", at: at + Vec3::Y, loud: 0.8 });
                            self.noises.push(Noise { at, loud: 6.0, by: a.id, dire: false, plea: Plea::None });
                            if a.t > 3.0 || a.queue > 2.0 {
                                a.queue = 0.0;
                                let locked = self.store.get(c.0, c.1, c.2).is_some_and(|s| fast()[block::id(s) as usize].kind == block::Kind::Door && meta(s) & 16 != 0);
                                if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
                                    q.tried.push(c);
                                }
                                if locked {
                                    self.toll_on(a, -0.08);
                                    if a.say.is_none() {
                                        self.utter_at(a, 0, &Topic::Shut, 0.5);
                                    }
                                } else {
                                    self.swing(c, true);
                                    a.scene.due = 0.0;
                                    self.toll_on(a, 0.4);
                                }
                                a.ploy_t = 0.0;
                            } else {
                                a.queue += 1.0;
                            }
                        }
                    }
                }
            }
            Ploy::Walls(to) => match self.go(a, to, 0.5, Pace::Stroll, dt) {
                Reach::Going(v) => {
                    want = v;
                    a.act = Act::None;
                }
                _ => {
                    a.halt();
                    if let Some((w, _)) = a.scene.walls.first().copied() {
                        let at = centre(w.cell) + Vec3::Y * 1.1;
                        self.turn(a, yaw_of(at - a.pos), dt);
                        (a.act, a.tgt) = (Act::Paint, Some(a.pos + (at - a.pos) * 0.6 + Vec3::Y * 0.4));
                        if a.t > 4.0 {
                            if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
                                q.weak = Some(w);
                            }
                            self.toll_on(a, 0.06);
                            a.ploy_t = 0.0;
                        }
                    }
                }
            },
            Ploy::Dig => {
                let w = self.soc.p(a.id).plight.as_ref().and_then(|q| q.weak).or(a.scene.walls.first().map(|w| w.0));
                let Some(mut w) = w else {
                    a.ploy_t = 0.0;
                    return want;
                };
                let (v, how) = self.dig_through(a, &mut w, dt);
                want = v;
                match how {
                    Digging::Through => {
                        a.scene.due = 0.0;
                        a.ploy_t = 0.0;
                        if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
                            q.weak = None;
                        }
                        self.toll_on(a, 0.35);
                    }
                    Digging::Cannot => {
                        a.ploy_t = 0.0;
                        a.scene.walls.retain(|x| x.0.cell != w.cell);
                        if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
                            q.weak = None;
                        }
                        self.toll_on(a, -0.05);
                    }
                    Digging::On => {
                        if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
                            q.weak = Some(w);
                        }
                        // stop, and stand in front of it, when somebody looks round
                        if a.scene.watcher != 0 && a.rng.chance(dt * 1.5) {
                            a.ploy_t = 0.0;
                        }
                    }
                }
            }
            Ploy::Shout => {
                if a.sub <= 0.0 {
                    a.sub = 9.0;
                    let loud = 0.8 + 0.5 * self.soc.social(a.id).loud;
                    self.utter_at(a, 0, &if a.scene.free { Topic::Tethered(4) } else { Topic::Plea }, loud);
                    self.noises.push(Noise { at: a.pos + Vec3::Y * 1.5, loud: 16.0 + 16.0 * loud, by: a.id, dire: false, plea: Plea::Help });
                    self.toll_on(a, -0.03);
                }
                a.act = Act::CallHelp;
            }
            Ploy::Confer(who) => {
                let Some(s) = self.shade(who).copied() else {
                    a.ploy_t = 0.0;
                    return want;
                };
                let d = s.pos - a.pos;
                if d.length() > 1.5 {
                    match self.go(a, s.pos, 1.3, pace, dt) { Reach::Going(v) => want = v, Reach::Cannot => a.ploy_t = 0.0, Reach::There => {} }
                } else {
                    a.halt();
                    self.turn(a, yaw_of(d), dt);
                    a.act = Act::Gesture;
                    if a.sub <= 0.0 && a.say.is_none() {
                        a.sub = 20.0;
                        a.ploy_t = a.ploy_t.max(4.0);
                        let now = self.soc.clock.t;
                        a.met.insert(who, now);
                        self.utter_at(a, who, &Topic::Confer, 0.35);
                        self.compare(a, who);
                    }
                }
            }
            Ploy::Plead(who) => {
                if let Some(s) = self.shade(who).copied() {
                    let d = s.pos - a.pos;
                    self.turn(a, yaw_of(d), dt);
                    a.focus = Focus { at: s.eye, who, pull: 1.4, until: self.time + 0.4 };
                    if a.sub <= 0.0 && a.say.is_none() {
                        a.sub = a.rng.range(4.0, 7.0);
                        self.utter_at(a, who, &Topic::Beseech, 0.6);
                        self.toll_on(a, -0.02);
                    }
                    a.stance = if a.heat.fear > 0.75 { Stance::Kneel } else { Stance::Stand };
                    a.act = if a.stance == Stance::Kneel { Act::Beg } else { Act::Gesture };
                } else {
                    a.ploy_t = 0.0;
                }
            }
            Ploy::Rush(who) => {
                a.ploy_t = 0.0;
                a.react = React::Fight { foe: who, t: 0.0 };
                self.utter_at(a, who, &Topic::Threat, 1.0);
            }
            Ploy::Bolt(to) => match self.go(a, to, 3.0, Pace::Run, dt) {
                Reach::Going(v) => want = v,
                _ => a.ploy_t = 0.0,
            },
            Ploy::Pound(at) => match self.go(a, at, 1.35, pace, dt) {
                Reach::Going(v) => want = v,
                Reach::Cannot => a.ploy_t = 0.0,
                Reach::There => {
                    a.halt();
                    self.turn(a, yaw_of(at - a.pos), dt);
                    (a.act, a.tgt) = (Act::Pound, Some(at + Vec3::Y * 1.2));
                    if a.sub <= 0.0 {
                        a.sub = 0.5;
                        a.feel("anger", 0.05);
                        self.events.push(Event::Sound { name: "thud", at: at + Vec3::Y, loud: 0.7 });
                        self.noises.push(Noise { at, loud: 11.0, by: a.id, dire: false, plea: Plea::Help });
                        if a.rng.chance(0.07) {
                            let part = if a.rng.chance(0.5) { Part::HandR } else { Part::HandL };
                            self.sore(a, part);
                        }
                    }
                }
            },
            Ploy::Pace(to) => match self.go(a, to, 0.6, pace, dt) {
                Reach::Going(v) => want = v,
                _ => {
                    // turn on the heel and go back the other way
                    let back = a.pos * 2.0 - to;
                    a.halt();
                    if a.sub <= 0.0 {
                        a.sub = 0.6;
                        a.ploy = Ploy::Pace(back + (a.pos - to));
                        a.act = *a.rng.pick(&[Act::None, Act::None, Act::TearHair, Act::HugSelf, Act::Think]);
                    }
                }
            },
            Ploy::Sit => {
                a.halt();
                a.stance = Stance::Floor;
                a.act = if a.heat.fear > 0.6 { Act::Rock } else { Act::HugSelf };
                self.toll_on(a, -0.0004);
            }
            Ploy::Weep => {
                a.halt();
                // with nothing left to hope for, on hands and knees
                let hope = self.soc.p(a.id).plight.as_ref().map_or(1.0, |q| q.hope);
                (a.stance, a.act) = if hope < 0.22 { (Stance::Crawl, Act::Despair) } else { (Stance::Floor, Act::Cry) };
                a.feel("sadness", 0.02 * dt);
            }
            Ploy::Pray => {
                a.stance = Stance::Kneel;
                a.act = Act::Pray;
                self.toll_on(a, 0.004 * dt);
            }
            Ploy::Sleep => {
                a.stance = Stance::Side;
                a.act = Act::None;
                let hours = dt * self.soc.pace / 60.0;
                let q = self.soc.p_mut(a.id);
                q.need.sleep = (q.need.sleep + 0.125 * hours).min(1.0);
            }
        }
        want
    }

    /// Two people in the same trouble compare notes: what one is sure of the other is surer
    /// of, and where one has found a loose board the other need not look.
    fn compare(&mut self, a: &mut Live, who: Id) {
        let mine = self.soc.p(a.id).plight.as_deref().cloned();
        let theirs = self.soc.p(who).plight.as_deref().cloned();
        let Some(m) = mine else { return };
        let now = self.soc.clock.t;
        let at = a.pos;
        let q = self.soc.p_mut(who).plight.get_or_insert_with(|| Box::new(Plight { since: now, at: at.into(), ..Default::default() }));
        q.sure = q.sure.max(m.sure * 0.8);
        q.weak = q.weak.or(m.weak);
        if q.by == 0 { q.by = m.by }
        for c in &m.tried {
            if !q.tried.contains(c) { q.tried.push(*c) }
        }
        q.hope = (q.hope + 0.12).min(1.0);
        if let (Some(t), Some(q)) = (theirs, self.soc.p_mut(a.id).plight.as_deref_mut()) {
            q.weak = q.weak.or(t.weak);
            if q.by == 0 { q.by = t.by }
            q.hope = (q.hope + 0.12).min(1.0);
        }
        for (x, y) in [(a.id, who), (who, a.id)] {
            let t = self.soc.p_mut(x).tie_mut(y, now);
            (t.like, t.trust, t.known) = ((t.like + 0.05).min(1.0), (t.trust + 0.06).min(1.0), (t.known + 0.06).min(1.0));
            let p = self.soc.p_mut(x);
            p.need.company = (p.need.company + 0.15).min(1.0);
        }
        self.mail.push((who, Msg::Say { from: a.id, topic: Topic::Confer, secs: 2.0 }));
    }

    /// Knuckles and fingernails.
    fn sore(&mut self, a: &mut Live, part: Part) {
        self.soc.p_mut(a.id).hurt(part, How::Blunt, 3.0, 0.0, &mut a.rng);
        a.feel("pain", 0.12);
    }

    /// Get to the place, and work at it. Two blocks make a hole a person fits through.
    fn dig_through(&mut self, a: &mut Live, w: &mut Weak, dt: f32) -> (Vec3, Digging) {
        let from = centre(w.from);
        if Vec3::new(from.x - a.pos.x, 0.0, from.z - a.pos.z).length() > 0.7 {
            return match self.go(a, from, 0.5, Pace::Walk, dt) { Reach::Going(v) => (v, Digging::On), Reach::There => (Vec3::ZERO, Digging::On), Reach::Cannot => (Vec3::ZERO, Digging::Cannot) };
        }
        a.halt();
        let base = w.cell.1 + w.up as i32;
        // the upper one first: one can see what one is doing
        let next = [base + 1, base].into_iter().find(|y| self.store.get(w.cell.0, *y, w.cell.2).is_some_and(|s| !passable(s)));
        let Some(y) = next else { return (Vec3::ZERO, Digging::Through) };
        let s = self.store.get(w.cell.0, y, w.cell.2).unwrap_or(AIR);
        let (need, tool) = self.effort(a.id, s);
        if need > 1500.0 {
            return (Vec3::ZERO, Digging::Cannot);
        }
        let at = Vec3::new(w.cell.0 as f32 + 0.5, y as f32 + 0.5, w.cell.2 as f32 + 0.5);
        self.turn(a, yaw_of(at - a.pos), dt);
        let soft = BLOCKS[(block::id(s) as usize).min(BLOCKS.len() - 1)].flags & (f::SOIL | f::SAND) != 0;
        a.act = match tool { PICKAXE => Act::Mine, AXE => Act::Swing, SHOVEL | HOE => Act::Dig, HAMMER => Act::Hammer, SAW => Act::Saw, _ if soft => Act::Claw, _ => Act::Pound };
        a.hold = [0, tool];
        a.tgt = Some(a.pos + (at - a.pos) * 0.62 + Vec3::Y * 0.1);
        w.done += dt;
        a.air_t += dt;
        if a.air_t > if tool == 0 { 0.62 } else { 1.0 } {
            a.air_t = 0.0;
            self.events.push(Event::Sound { name: if tool == 0 { "dig" } else { "pick" }, at, loud: 0.45 });
            self.noises.push(Noise { at, loud: if tool == 0 { 3.5 } else { 7.0 }, by: a.id, dire: false, plea: Plea::None });
            if tool == 0 && !soft && a.rng.chance(0.05) {
                let part = if a.rng.chance(0.5) { Part::HandR } else { Part::HandL };
                self.sore(a, part);
            }
        }
        if w.done >= need {
            w.done = 0.0;
            self.smash((w.cell.0, y, w.cell.2), a.id, false);
            a.feel("joy", 0.12);
        }
        (Vec3::ZERO, Digging::On)
    }

    // ------------------------------------------------------------- those outside

    /// Somebody can be heard shouting to be let out. What does this one do about it?
    pub(super) fn heed_help(&mut self, a: &mut Live, n: &Noise) {
        a.focus = Focus { at: n.at, who: n.by, pull: 1.1, until: self.time + 2.6 };
        if self.soc.p(a.id).plight.as_ref().is_some_and(|q| q.sure > 0.4) || n.by == 0 || self.soc.p(n.by).plight.is_none() {
            return;
        }
        let q = self.soc.p(a.id);
        if q.role == Role::Stock || matches!(a.plan.front(), Some(Step::Rescue { .. })) {
            return;
        }
        let ph = q.pheno.clone();
        let t = ph.as_ref().map(|p| p.temper.clone());
        let (empathy, neuro) = t.map_or((0.0, 0.0), |t| (t.empathy, t.neuro));
        let like = q.tie(n.by).map_or(0.0, |t| t.like + t.love);
        let captor = self.soc.p(n.by).plight.as_ref().map_or(0, |q| q.by);
        // it is as well not to hear, when one is part of it or afraid of who is
        let will = 0.42 + 0.16 * empathy + 0.5 * like - 0.10 * neuro - q.tie(captor).map_or(0.0, |t| t.fear * 0.5 + t.like.max(0.0) * 0.8) + if q.role.law() { 0.6 } else { 0.0 } - if captor == a.id { 9.0 } else { 0.0 };
        if a.rng.f32() > will {
            if a.rng.chance(0.3) {
                self.utter_at(a, 0, &Topic::Shock, 0.4);
            }
            return;
        }
        if a.anchored {
            self.dismount(a);
        }
        a.chat = None;
        a.plan.clear();
        self.utter_at(a, n.by, &Topic::Whoses, 0.9);
        a.plan.push_back(Step::Rescue { who: n.by });
        a.t = 0.0;
        // those inside heard somebody answer
        if let Some(q) = self.soc.p_mut(n.by).plight.as_deref_mut() {
            q.hope = (q.hope + 0.3).min(1.0);
        }
    }

    /// Get somebody out: through the door if it will open, through the wall if it must, and
    /// off for the watch when it is too much for one pair of hands. True when finished with.
    pub(super) fn rescue(&mut self, a: &mut Live, who: Id, dt: f32) -> (Vec3, bool) {
        let Some(b) = self.shade(who).copied() else { return (Vec3::ZERO, true) };
        let (held, bound) = self.get(who).map_or((false, Bound::Free), |l| (!l.scene.free, l.bound));
        if !held && bound == Bound::Free {
            return (Vec3::ZERO, true);
        }
        // (whoever hangs in the air over something is got at from below)
        let d = if bound == Bound::Fast { let d = b.pos - a.pos; Vec3::new(d.x, d.y.signum() * (d.y.abs() - 2.4).max(0.0), d.z) } else { b.pos - a.pos };
        let store = self.store.clone();
        if d.length() < 1.6 && space::sight(&mut Reader::new(&store), a.eye(), b.eye) > 0.4 {
            a.halt();
            self.turn(a, yaw_of(d), dt);
            if bound != Bound::Free {
                a.act = Act::Sew;
                a.tgt = Some(b.pos + Vec3::Y * b.tall * 0.55);
                a.sub += dt;
                if a.sub < 3.2 {
                    return (Vec3::ZERO, false);
                }
                a.sub = 0.0;
                self.unbind(who, a.id);
            }
            self.utter_at(a, who, &Topic::Safe, 0.5);
            let now = self.soc.clock.t;
            if let Some(q) = self.soc.p_mut(who).plight.as_deref_mut() {
                q.hope = 1.0;
                q.taken = false;
            }
            let t = self.soc.p_mut(who).tie_mut(a.id, now);
            (t.like, t.trust) = ((t.like + 0.4).min(1.0), (t.trust + 0.4).min(1.0));
            let town = self.soc.p(who).town;
            self.soc.deed(Deed::Saved, a.id, who, town, None, String::new());
            if let Some(l) = self.get_mut(who) {
                l.react = React::Follow { who: a.id };
                l.scene.due = 0.0;
                l.led_out = 16.0;
            }
            return (Vec3::ZERO, true);
        }
        // working at the outside of the wall
        if let Some(mut w) = a.breach {
            let (v, how) = self.dig_through(a, &mut w, dt);
            a.breach = Some(w);
            match how {
                Digging::On => {}
                _ => {
                    a.breach = None;
                    a.halt();
                    a.act = Act::None;
                }
            }
            return (v, false);
        }
        match self.go(a, b.pos, 1.4, Pace::Run, dt) {
            Reach::Going(v) => return (v, a.t > 45.0),
            Reach::There if d.length() < 2.4 => {}
            _ => {}
        }
        a.halt();
        a.haul = 1.15;
        // no way in. The thinnest place, seen from this side
        let walls = self.get(who).map(|l| l.scene.walls.clone()).unwrap_or_default();
        let mut best: Option<(f32, Weak)> = None;
        for (w, _) in walls.iter().filter(|w| !w.0.up) {
            let (dx, dz) = (w.cell.0 - w.from.0, w.cell.2 - w.from.2);
            let out = (w.cell.0 + dx, w.cell.1, w.cell.2 + dz);
            let Some(s) = self.space.stand(&store, centre(out) + Vec3::Y * 0.1).filter(|s| (s.height() - out.1 as f32).abs() < 0.8) else { continue };
            let work: f32 = [0, 1].iter().filter_map(|k| store.get(w.cell.0, w.cell.1 + k, w.cell.2)).filter(|b| !passable(*b)).map(|b| self.effort(a.id, b).0).sum();
            let far = (centre(out) - a.pos).length();
            if best.as_ref().is_none_or(|b| work + far < b.0) {
                best = Some((work + far, Weak { cell: w.cell, from: (out.0, s.y as i32, out.2), up: false, done: 0.0 }));
            }
        }
        match best.filter(|b| b.0 < 240.0) {
            Some((_, w)) => {
                a.breach = Some(w);
                self.utter_at(a, who, &Topic::Hold, 0.9);
                (Vec3::ZERO, false)
            }
            None => {
                // it wants more than one pair of hands
                let by = self.soc.p(who).plight.as_ref().map_or(0, |q| q.by);
                let (now, town) = (self.soc.clock.t, self.soc.p(a.id).town);
                let m = Memory { when: now, act: Deed::Seized, by, to: who, place: town, feel: -0.9, sure: 0.9, from: who, note: String::new() };
                self.soc.hear(a.id, &m, who);
                self.soc.take_up(a.id, &m, b.pos.into(), 0);
                self.utter_at(a, who, &Topic::Fetching, 0.9);
                (Vec3::ZERO, true)
            }
        }
    }

    /// Whatever ties somebody is undone.
    pub fn unbind(&mut self, who: Id, _by: Id) {
        self.ropes.iter().filter(|r| r.ends.iter().any(|e| matches!(e, super::ropes::End::Body(i, _) if *i == who))).map(|r| r.id).collect::<Vec<_>>().into_iter().for_each(|r| self.untie(r));
        self.unleash(who, false);
        if self.soc.p(who).fast.is_some() { self.comes_down(who) }
        if let Some(l) = self.get_mut(who) {
            l.bound = Bound::Free;
            l.scene.due = 0.0;
        }
    }

    // ------------------------------------------------------------- being looked at, and followed

    /// Eyes on them, steps behind them, a ring of strangers: what other people's bodies are
    /// saying, whatever their mouths do.
    pub(super) fn wariness(&mut self, a: &mut Live, secs: f32) {
        let me = a.pos;
        let w = a.scene.watcher;
        a.eyed = if w != 0 { a.eyed + secs } else { (a.eyed - secs * 2.0).max(0.0) };
        if !a.react.is_none() || a.chat.is_some() || a.busy_with_you || a.anchored && a.stance != Stance::Sit || a.bound != Bound::Free || self.soc.p(a.id).plight.is_some() {
            // (or has worse to think about than being looked at)
            return;
        }
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let q = self.soc.p(a.id);
        // stared at
        if a.eyed > 5.0 && a.scene.free && w != 0 && q.tie(w).is_none_or(|t| t.like < 0.45) && a.say.is_none() && a.rng.chance(0.25 * secs) {
            a.eyed = -14.0;
            a.focus = Focus { at: a.eye(), who: w, pull: 1.0, until: self.time + 1.8 };
            if q.has_tag("shy") || t.extra < -0.7 {
                a.feel("shame", 0.35);
                a.play(Act::Fidget, 1.8);
            } else {
                a.feel(if t.aggro > 0.4 { "anger" } else { "surprise" }, 0.25);
                self.utter_at(a, w, &Topic::Stare, 0.5);
            }
        }
        // followed: the same person, behind, a good while, and no reason for it
        let v = Vec3::new(a.vel.x, 0.0, a.vel.z);
        if v.length() > 0.6 {
            let dir = v.normalize();
            let behind = self.near(me, 15.0).filter(|s| s.id != a.id && !s.head && matches!(s.kind, Being::Person | Being::You) && s.vel.length() > 0.5).find(|s| { let d = s.pos - me; let l = d.length(); l > 1.8 && d.dot(dir) / l < -0.45 && s.vel.normalize_or_zero().dot(dir) > 0.3 }).map(|s| s.id);
            match behind {
                Some(b) if a.tail.0 == b => a.tail.1 += secs,
                Some(b) => a.tail = (b, 0.0),
                None => a.tail.1 = (a.tail.1 - secs).max(0.0),
            }
            let (b, long) = a.tail;
            let known = self.soc.p(a.id).tie(b).map_or(0.0, |t| t.like + t.trust * 0.5);
            let dark = self.soc.clock.is_night() as u8 as f32;
            if long > 11.0 - 4.0 * dark && known < 0.3 && self.soc.p(a.id).follows != b && self.soc.p(b).follows != a.id && a.rng.chance((0.10 + 0.08 * t.neuro.max(-1.0) + 0.10 * dark) * secs) {
                a.tail.1 = -20.0;
                a.feel("fear", 0.22 + 0.25 * dark);
                a.focus = Focus { at: a.eye(), who: b, pull: 1.2, until: self.time + 2.0 };
                if t.neuro < 0.6 && a.rng.chance(0.6) {
                    self.utter_at(a, b, &Topic::Tail, 0.6);
                } else {
                    for s in a.plan.iter_mut() {
                        if let Step::Go { pace, .. } = s {
                            *pace = Pace::Brisk;
                        }
                    }
                }
            }
        }
        // hemmed in
        if a.scene.ringed > 0.6 && a.scene.near[1] > 2 && a.rng.chance(0.2 * secs) {
            a.feel("fear", 0.10 + 0.08 * t.neuro.max(0.0));
            let p = self.soc.p_mut(a.id);
            p.crowded = (p.crowded + 0.05).min(1.0);
            if a.elbow.is_none() {
                a.elbow = Some(me + dir_of(a.yaw) * 0.5);
            }
            if a.say.is_none() && a.rng.chance(0.3) {
                self.utter_at(a, 0, &Topic::Space, 0.5);
            }
        }
    }
}

pub(super) enum Digging { On, Through, Cannot }

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    /// Somebody in the middle of a stone floor, with walls of something `r` squares off all
    /// round them.
    fn boxed(wall: State, r: i32, roof: bool, seed: u64) -> (Stage, Id) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.body.gait() > 0.9 && !p.role.law() && p.role != Role::Stock }).nth(seed as usize * 3).expect("somebody");
        for y in 64..68 {
            for x in -r..=r {
                for z in -r..=r {
                    if x.abs() == r || z.abs() == r || y == 67 && roof {
                        space::put(&st.store, 5 + x, y, 5 + z, wall);
                    }
                }
            }
        }
        let mut a = Live::new(id, Vec3::new(5.5, 64.0, 5.5), 0.0, 1.65, seed);
        a.scene.due = 0.0;
        st.live.push(Some(Box::new(a)));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        st.soc.p_mut(id).need = Needs { food: 0.9, water: 0.9, ..Default::default() };
        st.you.pos = Vec3::new(5.0, 64.0, 60.0);
        (st, id)
    }

    #[test]
    fn a_room_with_no_door() {
        let mut out = 0;
        let mut said = 0;
        for seed in 0..4 {
            let (mut st, id) = boxed(OAK, 2, true, seed);
            let mut knew = 0;
            for i in 0..4200 {
                st.tick(0.05);
                said += st.events.drain(..).filter(|e| matches!(e, Event::Say { who, loud, .. } if *who == id && *loud > 0.85)).count();
                let sure = st.soc.p(id).plight.as_ref().map_or(0.0, |q| q.sure);
                if sure > 0.6 && knew == 0 {
                    knew = i;
                }
                if st.get(id).is_none_or(|a| (a.pos.x - 5.5).abs() > 2.6 || (a.pos.z - 5.5).abs() > 2.6) {
                    // (somebody with an axe does not take long to think it over)
                    knew = knew.max(i.min(1));
                    out += 1;
                    break;
                }
            }
            eprintln!("round {seed}: {}, a {}, saw it after {:.0} s, at {:.1} in the end, {:?}", st.soc.p(id).name(), st.soc.p(id).role.title(), knew as f32 * 0.05, st.get(id).map_or(Vec3::ZERO, |a| a.pos), st.soc.p(id).plight.as_ref().map(|q| (q.sure, q.stage)));
            assert!(knew > 0 && knew < 1200, "round {seed}: it never came home to them ({knew})");
            if knew == 1 {
                continue;
            }
            let p = st.soc.p(id);
            assert!(p.memory.iter().any(|m| m.act == Deed::Seized));
            if st.get(id).is_some_and(|a| (a.pos - Vec3::new(5.5, 64.0, 5.5)).length() > 3.0) {
                assert!(p.haunts.iter().any(|h| h.what == About::Dread) || p.plight.is_some());
            }
        }
        assert!(out >= 2, "of four people in a wooden box only {out} got out of it");
        assert!(said > 2, "and nobody raised their voice: {said}");
    }

    /// A big place on many levels is not a small one, however roundabout the way through it.
    #[test]
    fn the_open_is_open() {
        let (mut st, id) = boxed(crate::world::block::AIR, 2, false, 1);
        let mut r = crate::rng::Rng::new(4);
        for x in -6..=16 {
            for z in -6..=16 {
                if (x - 5i32).abs().max((z - 5i32).abs()) > 1 && r.chance(0.45) {
                    // steps, kerbs and flower beds: up, down and round about
                    space::put(&st.store, x, 64, z, if r.chance(0.6) { block::st(OAK, block::shape::SLAB) } else { OAK });
                }
            }
        }
        let i = st.at[&id];
        let mut a = st.live[i].take().expect("somebody");
        a.touch.ground = true;
        st.look_round(&mut a);
        assert!(a.scene.free, "{} squares, and they think that is all there is", a.scene.room);
        assert!(a.scene.room < ROAM as f32, "nothing here was gone over twice, so this proves nothing: {}", a.scene.room);
    }

    /// Where there is truly no way out they go on knowing it, and hope runs down.
    #[test]
    fn nobody_scratches_through_steel() {
        let (mut st, id) = boxed(BLOCKS.iter().position(|b| b.name == "steel plate").map(|i| i as State).expect("there is steel"), 2, true, 1);
        for _ in 0..3600 {
            st.tick(0.05);
        }
        let q = st.soc.p(id).plight.clone().expect("still in there");
        assert!(q.sure > 0.7 && q.hope < 0.6, "sure {} hope {}", q.sure, q.hope);
        assert!(st.get(id).is_some_and(|a| !a.scene.free && a.scene.room < 12.0 && a.scene.walls.is_empty()));
        // out of sight they do not walk through the wall either
        let at = st.get(id).expect("there").pos;
        st.dismiss(id);
        let to = st.soc.clock.t + 300.0;
        st.soc.advance(to);
        let now = Vec3::from(st.soc.whereabouts(id));
        assert!((now - at).length() < 1.0 && st.soc.p(id).plight.is_some(), "they were at {at} and are at {now}, {}, {:?}", st.soc.status(id), st.soc.p(id).plight);
    }

    /// Out in a lake there is no floor to count. That is a swim, and not a prison.
    #[test]
    fn a_swimmer_is_not_a_prisoner() {
        let (mut st, id) = boxed(AIR, 2, false, 1);
        for x in -30..40 {
            for z in -30..40 {
                for y in 64..68 {
                    space::put(&st.store, x, y, z, crate::world::block::WATER);
                }
            }
        }
        let i = st.at[&id];
        // as they are when they first come into view
        let (at, yaw, tall) = st.live[i].as_ref().map(|a| (a.pos, a.yaw, a.tall)).expect("somebody");
        st.live[i] = Some(Box::new(Live::new(id, Vec3::new(at.x, 67.0, at.z), yaw, tall, 3)));
        let mut wet = 0;
        for _ in 0..600 {
            st.tick(0.05);
            wet += st.get(id).is_some_and(|a| a.touch.water > 0.4) as u32;
        }
        assert!(wet > 200, "they were in the water for {wet} steps");
        assert!(st.soc.p(id).plight.is_none(), "and thought: {:?}", st.soc.p(id).plight);
    }

    /// The same floor with nothing round it troubles nobody.
    #[test]
    fn an_open_field() {
        let (mut st, id) = boxed(AIR, 2, false, 2);
        for _ in 0..400 {
            st.tick(0.05);
        }
        assert!(st.soc.p(id).plight.is_none());
        assert!(st.get(id).is_none_or(|a| a.scene.free));
    }

    /// One stranger in the same smock is a coincidence. Three of them, and no door, are not;
    /// and the watch in their tunics out on the green are only the watch.
    #[test]
    fn dressed_the_same() {
        let (mut st, id) = boxed(STONE, 3, true, 3);
        let c = st.soc.clock;
        let mut r = crate::rng::Rng::new(5);
        let mates: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); *i != id && p.alive() && !p.made() && p.adult(&c) && p.tie(id).is_none() }).take(3).collect();
        let d = crate::body::wardrobe::def("paperstock").expect("the smock");
        for (k, i) in mates.iter().chain([&id]).enumerate() {
            let p = st.soc.p_mut(*i);
            for s in [Slot::OuterTop, Slot::OuterBottom, Slot::Jacket] {
                p.wear.take(s);
            }
            p.wear.put(crate::body::wardrobe::Garment::make(d, 3, &mut r));
            p.dressed = p.outfit_key();
            if *i != id {
                st.live.push(Some(Box::new(Live::new(*i, Vec3::new(4.5 + k as f32, 64.0, 4.0), 0.0, 1.65, 9))));
                st.at.insert(*i, st.live.len() - 1);
                st.soc.live.insert(*i);
            }
        }
        for _ in 0..200 {
            st.tick(0.05);
        }
        let a = st.get(id).expect("there");
        assert!(a.scene.alike >= 2, "sees {} dressed alike", a.scene.alike);
        let q = st.soc.p(id).plight.as_ref().expect("something is wrong here");
        for s in [Sign::NoWayOut, Sign::Alike, Sign::NotMine] {
            assert!(q.signs.iter().any(|x| x.0 == s), "{s:?} is not among {:?}", q.signs);
        }
        let (mut x, mut y) = (st.soc.p(id).clone(), st.soc.p(mates[0]).clone());
        assert!(matched(&x, &y));
        (x.role, y.role) = (Role::Guard, Role::Guard);
        assert!(!matched(&x, &y), "a uniform is a uniform");
    }

    /// Somebody outside hears, and does something about it.
    #[test]
    fn heard_through_the_wall() {
        let mut helped = 0;
        for seed in 0..4 {
            let (mut st, id) = boxed(STONE, 2, true, seed); // (out of a wooden box they are out by themselves, through the first hole they have made, before anybody has got there)
            let c = st.soc.clock;
            let who = (20..9000).find(|i| { let p = st.soc.p(*i); *i != id && p.alive() && !p.made() && p.adult(&c) && p.body.gait() > 0.9 && p.role != Role::Stock }).expect("a passer-by");
            st.live.push(Some(Box::new(Live::new(who, Vec3::new(12.5, 64.0, 5.5), 1.0, 1.7, 4))));
            st.at.insert(who, 1);
            st.soc.live.insert(who);
            // waiting for somebody, and fond of whoever is in there
            st.get_mut(who).expect("there").plan = std::iter::once(Step::Wait(400.0)).collect();
            if let Some(e) = &mut st.soc.errands[who as usize] {
                e.until += 600.0;
            }
            st.soc.p_mut(who).need = Needs { food: 0.9, water: 0.9, ..Default::default() };
            st.soc.p_mut(who).tie_mut(id, c.t).like = 0.9;
            let mut heard = vec![];
            for i in 0..3600 {
                st.tick(0.05);
                for e in st.events.drain(..) {
                    if let Event::Say { who: w, text, loud, .. } = e {
                        heard.push(format!("{:.0} s: {} {loud:.1} \"{text}\"", i as f32 * 0.05, if w == id { "inside" } else { "outside" }));
                    }
                }
                if i % 400 == 0 {
                    heard.push(format!("{:.0} s: outside is {:.0} m off, {:?}, doing {:?}", i as f32 * 0.05, st.get(who).map_or(-1.0, |a| (a.pos - Vec3::new(5.5, 64.0, 5.5)).length()), st.get(who).map(|a| a.react), st.get(who).and_then(|a| a.plan.front().cloned())));
                }
                if st.get(who).is_some_and(|a| matches!(a.plan.front(), Some(Step::Rescue { .. })) || a.breach.is_some()) || st.soc.p(who).word.is_some() {
                    helped += 1;
                    heard.clear();
                    break;
                }
            }
            if !heard.is_empty() {
                eprintln!("round {seed}: nobody came\n  {}", heard.join("\n  "));
            }
        }
        assert!(helped >= 2, "{helped} of four came to help");
    }
}
