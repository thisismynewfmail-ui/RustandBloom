//! What the player can do that nobody else in the world can: wear the flower (creative
//! mode), keep people in capsules, put a collar and a chain on somebody, and throw the
//! switches that decide what may happen to people.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::anim::clip::Act;
use bloom_core::anim::links::Round;
use bloom_core::body::shape::{Condition, Shape};
use bloom_core::life::capsule;
use bloom_core::life::face::Move;
use bloom_core::life::garden::SWITCHES;
use bloom_core::life::hands::Aim;
use bloom_core::life::item::{COLLAR, Stack};
use bloom_core::life::leash::Tether;
use bloom_core::life::person::{Id, *};
use bloom_core::life::society::Society;
use bloom_core::life::space;
use bloom_core::life::stage::Stage;
use bloom_core::time::Clock;
use glam::Vec3;
use godot::prelude::*;

/// How far off somebody can be and still be drawn into a capsule.
const DRAW: f32 = 11.0;

/// The player's half of a chain.
#[derive(Default)]
pub struct Grip {
    pub tethers: Vec<Tether>,
    /// where the fist is seen to be, in the world
    pub palm: Vec3,
    /// hauling it in, hand over hand
    pub reel: bool,
    pub reel_t: f32,
    /// a pull that has not reached the feet yet
    pub jerk: Vec3,
    /// how hard it is dragging at the arm, 0..1, for the camera and the picture
    pub strain: f32,
    /// which capsule is next to be opened
    pub pick: usize,
}

impl Grip {
    /// Is there a chain in the hand, and who is on it?
    pub fn holds(&self) -> Option<Id> {
        self.tethers.iter().find(|t| t.held).map(|t| t.who)
    }
}

/// How tall somebody is in there, metres.
fn tall(s: &mut Society, id: Id, c: &Clock) -> f32 {
    if let Some(d) = &s.p(id).droid {
        return d.tall();
    }
    let p = s.p_mut(id);
    let (ph, age) = (p.pheno(), p.age(c));
    Shape::new(&ph, &Condition { age, fat: p.fat, muscle: p.muscle, pregnant: 0.0 }).h / 32.0
}

/// The body of whoever has the other end, for the chain to lie against.
pub fn trunk(pos: Vec3, tall: f32, vel: Vec3) -> Round {
    Round { a: pos + Vec3::Y * 0.12, b: pos + Vec3::Y * (tall * 0.78), r: 0.16, vel }
}

impl BloomWorld {
    /// What a chain does to the one holding it: they are as strong as they are, and so is
    /// whoever is on the other end. Changes how the feet were going to move.
    pub fn lean(&self, pos: &mut Vec3, vel: &mut Vec3, strong: f32, dt: f32) {
        let g = &self.grip;
        let Some(c) = &self.cast else { return };
        for t in g.tethers.iter().filter(|t| t.held) {
            let Some(neck) = c.ring(t.who) else { continue };
            let d = neck - g.palm;
            let far = d.length().max(0.01);
            let flat = Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
            let over = far - t.out;
            if over < -0.02 {
                continue;
            }
            // the share of their own pull that whoever is on the chain can take from them
            let k = (t.hold / strong).clamp(0.0, 1.0);
            let away = -vel.dot(flat);
            if away > 0.0 {
                *vel += flat * away * k * (over * 8.0 + 0.4).clamp(0.0, 1.0);
            }
            if over > 0.22 {
                *pos += flat * ((over - 0.22) * (0.2 + 0.8 * k)).min(3.0 * dt);
            }
        }
    }
}

fn aimed_at(st: &Stage, eye: Vec3, look: Vec3, far: f32) -> Aim {
    st.aim(eye, look, far)
}

/// Somewhere a person can be stood, at or beside a point that is being looked at.
fn room_at(st: &mut Stage, a: &Aim) -> Option<Vec3> {
    let p = match a {
        Aim::Block { at, normal, .. } => *at + *normal * 0.32,
        Aim::Prop { at, .. } | Aim::Person { at, .. } | Aim::Beast { at, .. } | Aim::Wheels { at, .. } | Aim::Nest { at, .. } => *at,
        Aim::Thing { .. } | Aim::None => st.before_you(),
    };
    st.room_for(p)
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- creative mode

    /// Everything one has to look after is full, and stays full.
    #[func]
    fn creative(&self, on: bool) {
        // (and nothing from elsewhere knows of whoever is in it: at once, even if nothing moves just now)
        self.stage(|st| { st.creative = on; st.they_overlook_you(); });
    }
    #[func]
    fn is_creative(&self) -> bool {
        self.stage(|st| st.creative).unwrap_or(false)
    }

    /// Draw in whoever is being looked at, or set down whoever is next out of the canister.
    /// Says what became of it: `in` or `out` and who, or `say`.
    #[func]
    fn capsule(&mut self) -> VarDictionary {
        let (eye, look) = (self.play.eye, self.play.look);
        let pick = self.grip.pick;
        let r = self.stage(|st| {
            let a = aimed_at(st, eye, look, DRAW);
            // (a display stand: whoever is next out of the canister goes up there, as if one put down a block)
            if let Aim::Prop { prop, .. } = &a {
                if bloom_core::life::stand::is_stand(prop.kind) {
                    if st.canister.is_empty() { return vdict! { "say" => "The canister is empty. Look at somebody and catch them first." } }
                    let k = pick.min(st.canister.len() - 1);
                    return match st.out_onto_the_stand(k, prop) {
                        Ok(id) => vdict! { "out" => id as i64, "name" => st.soc.p(id).given.as_str(), "stand" => prop.id as i64 },
                        Err(e) => vdict! { "say" => e.as_str() },
                    };
                }
            }
            if let Aim::Person { id, .. } = a {
                if st.canister.len() >= capsule::ROOM {
                    return vdict! { "say" => "The canister is full." };
                }
                if !st.soc.p(id).adult(&st.soc.clock) {
                    return vdict! { "say" => "No. Not a child." };
                }
                return if st.draw_in(id) { vdict! { "in" => id as i64, "name" => st.soc.p(id).given.as_str() } } else { VarDictionary::new() };
            }
            if st.canister.is_empty() {
                return vdict! { "say" => "Look at somebody first." };
            }
            let Some(at) = room_at(st, &a) else { return vdict! { "say" => "There is no room to stand there." } };
            let to = eye - at;
            let yaw = bloom_core::life::live::yaw_of(Vec3::new(to.x, 0.0, to.z));
            match st.let_out(pick.min(st.canister.len() - 1), at, yaw) {
                Some(id) => vdict! { "out" => id as i64, "name" => st.soc.p(id).given.as_str(), "at" => conv::v3(at) },
                None => VarDictionary::new(),
            }
        });
        let d = r.unwrap_or_default();
        if d.contains_key("in") || d.contains_key("out") {
            self.play.gesture(if d.contains_key("in") { Act::PickUp } else { Act::Throw }, 0.5);
        }
        d
    }
    /// Turn to the next capsule.
    #[func]
    fn capsule_next(&mut self) {
        let n = self.stage(|st| st.canister.len()).unwrap_or(0);
        self.grip.pick = if n == 0 { 0 } else { (self.grip.pick + 1) % n };
    }
    /// Who is in the canister, in order, and which of them is next out.
    #[func]
    fn canister(&mut self) -> VarArray {
        let pick = self.grip.pick;
        let v = self.glance(|st| {
            let c = st.soc.clock;
            let n = st.canister.len();
            st.canister.iter().enumerate().map(|(i, k)| vdict! { "id" => k.who as i64, "name" => st.soc.p(k.who).given.as_str(), "tall" => tall(&mut st.soc, k.who, &c), "hours" => ((c.t - k.when) / 60.0) as f32, "next" => i == pick.min(n - 1) }.to_variant()).collect::<VarArray>()
        });
        if v.is_some() {
            self.last_kept = v;
        }
        self.last_kept.clone().unwrap_or_default()
    }
    #[func]
    fn canister_room() -> i64 {
        capsule::ROOM as i64
    }

    // ------------------------------------------------------------- the collar

    /// Close the collar round somebody's neck, or open it again. What it says is why not.
    pub fn close_on(&mut self, id: Id) -> VarDictionary {
        let r = self.stage(|st| {
            if st.leash(id).is_some() {
                st.uncollar(id);
                return (true, String::new());
            }
            match st.collar(id) { Ok(()) => (true, String::new()), Err(e) => (false, e) }
        });
        match r {
            Some((true, _)) => {
                self.play.gesture(Act::Place, 0.6);
                vdict! { "done" => true }
            }
            Some((false, e)) if !e.is_empty() => vdict! { "say" => e.as_str() },
            _ => VarDictionary::new(),
        }
    }
    /// Is there a chain in the player's hand? Who is on it, or 0.
    #[func]
    pub fn chained(&self) -> i64 {
        self.grip.holds().unwrap_or(0) as i64
    }
    /// Haul it in, or let it run out again.
    #[func]
    fn reel(&mut self, on: bool) {
        self.grip.reel = on && self.grip.holds().is_some();
    }
    /// One hard pull.
    #[func]
    fn tug(&mut self) {
        if let Some(id) = self.grip.holds() {
            self.stage(|st| st.tug(id));
            self.play.gesture(Act::Heave, 0.45);
            self.grip.strain = 1.0;
        }
    }
    /// Let the end of the chain go, or pick it up again. Says which.
    #[func]
    fn chain_grip(&mut self) -> GString {
        let id = self.grip.holds().or_else(|| self.grip.tethers.iter().min_by(|a, b| (a.end - self.play.pos).length().total_cmp(&(b.end - self.play.pos).length())).map(|t| t.who));
        let Some(id) = id else { return GString::new() };
        let had = self.grip.holds().is_some();
        let r = self.stage(|st| (st.grip(id), st.soc.p(id).given.clone()));
        GString::from(&match r {
            Some((Some(true), n)) => format!("You have {n}'s chain."),
            Some((Some(false), n)) if had => format!("You let go of {n}'s chain."),
            Some((Some(false), _)) => "The end of the chain is out of reach.".to_string(),
            _ => String::new(),
        })
    }
    /// Where the fist is, once the arms have been posed and the camera placed. `arms` is how
    /// the arms hang under the camera.
    #[func]
    fn player_palm(&mut self, cam: Transform3D, arms: Transform3D, third: bool) {
        // the hand that has the chain: the right when the collar is what is being held
        let right = self.play.holding(COLLAR) || self.grip.holds().is_none();
        if let Some(p) = self.play.fist(cam, arms, right, third) {
            self.grip.palm = p;
        }
        // and whoever is between both of them
        let whole = self.play.body_at();
        if let Some(c) = &mut self.cast {
            c.palmed = self.play.palms.seen(cam, arms, whole, third);
        }
    }
    /// How hard the chain drags at the arm, and which way: for the camera.
    #[func]
    fn chain_pull(&self) -> Vector4 {
        let Some(t) = self.grip.tethers.iter().find(|t| t.held) else { return Vector4::ZERO };
        let d = self.cast.as_ref().and_then(|c| c.ring(t.who)).map_or(Vec3::ZERO, |n| (n - self.grip.palm).normalize_or_zero());
        Vector4::new(d.x, d.y, d.z, self.grip.strain)
    }

    // ------------------------------------------------------------- the switches

    /// Throw one of the switches (`god paused sated`) for one person, or for everybody (0).
    #[func]
    fn ordain(&self, id: i64, what: GString, on: bool) {
        let w = what.to_string();
        if SWITCHES.contains(&w.as_str()) {
            self.stage(|st| st.ordain(id as Id, &w, on));
        }
    }
    /// The switches as they stand for everybody.
    #[func]
    fn decrees(&self) -> VarDictionary {
        self.stage(|st| {
            let mut d = VarDictionary::new();
            for k in SWITCHES {
                d.set(k, st.soc.decree.get(k));
            }
            d
        })
        .unwrap_or_default()
    }

    // ------------------------------------------------------------- face to face

    /// Everything that has passed between the player and somebody: `by` (you them mind
    /// deed), `text`, `days` ago.
    #[func]
    fn talk_log(&self, id: i64) -> VarArray {
        self.stage(|st| {
            st.listen();
            let now = st.soc.clock.t;
            st.soc.p(id as Id).words.iter().map(|w| vdict! { "by" => match w.by { Voice::You => "you", Voice::Them => "them", Voice::Mind => "mind", Voice::Deed => "deed" }, "text" => w.text.as_str(), "days" => ((now - w.when) / bloom_core::time::DAY) as f32 }.to_variant()).collect()
        })
        .unwrap_or_default()
    }
    /// Is a thought of theirs still on its way?
    #[func]
    fn musing(&self) -> bool {
        self.stage(|st| st.listen()).unwrap_or(false)
    }
    /// What is going through their head. It goes into the log, now or in a moment.
    #[func]
    fn read_thoughts(&self, id: i64) {
        self.stage(|st| st.overhear_thought(id as Id));
    }
    /// Put something that was done, not said, on the page.
    #[func]
    fn note_deed(&self, id: i64, text: GString) {
        self.stage(|st| {
            let now = st.soc.clock.t;
            st.soc.p_mut(id as Id).keep_word(now, Voice::Deed, text.to_string());
        });
    }
    /// What could be done to somebody one is talking to, as names: `hug arm push strike`.
    #[func]
    fn gestures(&self, id: i64) -> PackedStringArray {
        self.stage(|st| {
            let id = id as Id;
            let mut v = vec![];
            if st.may(id, Move::Hug) {
                v.extend(["hug", "arm"]);
            }
            if st.soc.p(id).alive() && st.soc.p(id).adult(&st.soc.clock) && st.get(id).is_some() {
                v.extend(["push", "strike"]);
            }
            v.into_iter().map(GString::from).collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .into()
    }
    /// Put one's arms round them, or a hand on their sleeve. `said` is what they make of it.
    #[func]
    fn reach_out(&mut self, id: i64, what: GString) -> VarDictionary {
        let id = id as Id;
        let m = match what.to_string().as_str() { "hug" => Move::Hug, "arm" => Move::Arm, _ => return VarDictionary::new() };
        let Some(t) = self.stage(|st| st.reach_out(id, m)).flatten() else { return VarDictionary::new() };
        self.stage_scene(id, t.said.len() as f32 * 0.052);
        if let Some(s) = self.cast.as_mut().and_then(|c| c.scene.as_mut()) {
            (s.act, s.act_t) = (t.act, 1.9);
        }
        self.play.gesture(if m == Move::Hug { Act::Hug } else { Act::Place }, 1.4);
        vdict! { "said" => t.said.as_str(), "well" => t.well }
    }
    /// Make somebody a favourite, or not one any longer.
    #[func]
    fn favour(&self, id: i64) -> bool {
        self.stage(|st| { let p = st.soc.p_mut(id as Id); p.favourite = !p.favourite; p.favourite }).unwrap_or(false)
    }

    // ------------------------------------------------------------- for photographs

    /// Put a collar on somebody without asking: a picture of it is wanted.
    #[func]
    fn show_collar(&mut self, id: i64) -> bool {
        self.stage(|st| {
            if !st.me().bag.slots.iter().flatten().any(|s| s.id == COLLAR && s.data == 0) {
                st.give(Stack::new(COLLAR, 1));
            }
            st.collar(id as Id).is_ok()
        })
        .unwrap_or(false)
    }
    /// Fill the canister with whoever is nearest.
    #[func]
    fn show_capsules(&self, n: i64) -> i64 {
        let at = self.play.pos;
        self.stage(|st| {
            let mut v: Vec<(f32, Id)> = st.live.iter().flatten().map(|a| ((a.pos - at).length(), a.id)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().take(n.max(0) as usize).filter(|(_, id)| st.draw_in(*id)).count() as i64
        })
        .unwrap_or(0)
    }
    /// Wall somebody in where they stand: four walls, a roof, no door. For seeing what they
    /// make of it.
    #[func]
    fn show_cell(&self, id: i64, wall: GString) -> bool {
        let Some(b) = bloom_core::world::block::by_name(&wall.to_string()) else { return false };
        self.stage(|st| {
            let Some(p) = st.get(id as Id).map(|a| a.pos.floor().as_ivec3()) else { return false };
            for y in -1..4 {
                for x in -2i32..=2 {
                    for z in -2i32..=2 {
                        let edge = x.abs() == 2 || z.abs() == 2 || y == 3 || y == -1;
                        let c = (p.x + x, p.y + y, p.z + z);
                        space::put(&st.store, c.0, c.1, c.2, if edge { b } else { bloom_core::world::block::AIR });
                        st.changed(c);
                    }
                }
            }
            true
        })
        .unwrap_or(false)
    }
}
