//! The animator: turns intent, feeling and terrain into a moving body.

pub mod affect;
pub mod bearing;
pub mod beast;
pub mod chain;
pub mod clip;
pub mod cloth;
pub mod common;
pub mod expr;
pub mod fasten;
pub mod gait;
pub mod grasp;
mod ground;
pub mod habit;
pub mod held;
pub mod ik;
pub mod laid;
pub mod links;
pub mod mask;
pub mod own;
mod reach;
pub mod reel;
pub mod servo;
pub mod strand;
pub mod wield;

use crate::body::face::FaceState;
use crate::body::shape::Shape;
use crate::body::skeleton::*;
use crate::mood::Mood;
use crate::rng::Rng;
use chain::{Cap, Chains};
pub use clip::Act;
use clip::{A, P};
use cloth::{Cloth, Under};
use expr::Signs;
use gait::Way;
use glam::{Quat, Vec3};
use ik::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Stance {
    #[default]
    Stand,
    Crouch,
    /// Hands and knees: fits a one-block gap.
    Crawl,
    Climb,
    Swim,
    /// On furniture; `Drive::seat` gives its height.
    Sit,
    /// On the ground.
    Floor,
    Kneel,
    /// Asleep or resting on the back.
    Lie,
    /// Curled on one side.
    Side,
    Fall,
    /// Hanging by the wrists.
    Hang,
    /// Collapsed.
    Down,
    // ---- what only a body does that was put together (`gait`)
    /// On the belly, by the arms.
    Haul,
    /// On all fours, as it was built to.
    Trot,
    /// Only a head.
    Head,
    /// Something stronger than they are has hold of them (`held`).
    Held,
}

/// How this particular person moves, from body and temperament.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Style {
    pub sway: f32,
    pub bounce: f32,
    pub stride: f32,
    pub swing: f32,
    /// -1 proud .. 1 hunched
    pub slouch: f32,
    pub width: f32,
    pub fidget: f32,
}
impl Default for Style {
    fn default() -> Self {
        Style { sway: 1.0, bounce: 1.0, stride: 1.0, swing: 1.0, slouch: 0.0, width: 1.0, fidget: 0.5 }
    }
}
impl Style {
    pub fn of(male: bool, extra: f32, neuro: f32, conf: f32) -> Style {
        Style {
            sway: if male { 0.45 } else { 1.0 } * (0.75 + 0.5 * extra),
            bounce: 0.7 + 0.6 * extra,
            stride: 0.92 + 0.16 * conf,
            swing: 0.7 + 0.6 * extra,
            slouch: 0.55 * neuro - 0.55 * conf,
            width: if male { 1.35 } else { 0.8 },
            fidget: 0.25 + 0.7 * neuro,
        }
    }
}

/// Height and normal of the ground near a point; `y` is where to start looking.
pub type Ground<'a> = &'a dyn Fn(f32, f32, f32) -> (f32, Vec3);

pub struct Drive<'a> {
    /// world metres
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub stance: Stance,
    pub act: Act,
    pub rate: f32,
    /// What the hands are working on, world metres.
    pub tgt: Option<Vec3>,
    /// What the eyes are on, world metres.
    pub gaze: Option<Vec3>,
    pub mood: Mood,
    pub signs: Signs,
    /// 0 silent .. 1 shouting
    pub talk: f32,
    /// head, torso, left arm, right arm, left leg, right leg
    pub hurt: [f32; 6],
    /// Electric or seizure tremor
    pub shock: f32,
    pub seat: f32,
    pub wind: Vec3,
    /// Hands currently full: [left, right], 1 = one-handed, 2 = needs both, 3 = something that is over one's head
    pub hold: [u8; 2],
    /// A weapon in them, and what is being done with it.
    pub arm: Option<&'a wield::Grasp>,
    /// Of one's own arms: where the eye is.
    pub view: Option<wield::View>,
    /// The latest blow.
    pub reel: Option<reel::Reel>,
    pub woe: reel::Woe,
    /// Of somebody who was put together and not born: out of what.
    pub make: Option<&'a servo::Make>,
    pub ground: Ground<'a>,
}
impl<'a> Drive<'a> {
    /// Nothing at all: whoever is told this stands where the world begins, looks ahead and feels nothing.
    pub fn still(ground: Ground<'a>) -> Drive<'a> {
        Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Mood::default(), signs: Signs { light: 0.8, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0,
            wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Foot {
    pos: Vec3,
    yaw: f32,
    from: Vec3,
    from_yaw: f32,
    /// step timer; negative while walking drives the foot
    t: f32,
    dur: f32,
    swing: bool,
    pitch: f32,
    /// surface the sole lies on
    nrm: Vec3,
}

/// A wound someone is pressing a hand to.
#[derive(Clone, Copy, Debug)]
struct Clutch {
    side: usize,
    a: A,
    t: f32,
}

#[derive(Clone)]
pub struct Animator {
    pub shape: Shape,
    pub rest: Rest,
    /// where their skin is, for whatever they lie, sit or kneel on (`ground`)
    flesh: std::sync::Arc<ground::Flesh>,
    pub style: Style,
    pub pose: Pose,
    pub frames: Frames,
    pub face: FaceState,
    /// whatever has hold of that face, and is not whoever it belongs to (`mask`); and what else is to be seen of the state they are in
    pub mask: Option<bloom_mill::body::Mask>,
    signs_for_mask: expr::Signs,
    /// How far the body would have to turn for the neck to be comfortable.
    pub want_turn: f32,
    /// Set for one frame when a foot lands: (side, speed)
    pub footfall: Option<(usize, f32)>,
    /// Set for one frame when the current action takes effect.
    pub beat: bool,
    phase: f32,
    feet: [Foot; 2],
    placed: bool,
    pel_y: Follow<f32>,
    lean: Follow<Vec3>,
    /// bending at the waist, degrees, to put a hand on something just out of reach
    bow: Follow<f32>,
    bow_goal: f32,
    /// and at the knees, texels, when it is low as well
    squat: Follow<f32>,
    squat_goal: f32,
    /// and up on the toes, for what is over their heads; and what was worked out about it for each hand (`reach`)
    tip: Follow<f32>,
    tip_goal: f32,
    sought: [reach::Sought; 2],
    /// how far each shoulder is put forward after a thing, and how far it is wanted
    put: [Follow<f32>; 2],
    put_goal: [f32; 2],
    head: Follow<Vec3>,
    chest_yaw: Follow<f32>,
    crouch: Follow<f32>,
    sit: Follow<f32>,
    special: Follow<f32>,
    last_special: Stance,
    /// how whoever was born lay, hung or crept a moment ago, when they do another of these now; and how far they have got with it, 0..1
    melts: Option<(Box<Pose>, f32)>,
    act: Act,
    act_t: f32,
    act_w: f32,
    old: Option<(Act, f32, f32)>,
    spine_w: Wobble,
    head_w: Wobble,
    clutch: Option<Clutch>,
    breath: f32,
    shift: Follow<f32>,
    shift_goal: f32,
    shift_t: f32,
    blink: f32,
    next_blink: f32,
    wander: Vec3,
    wander_t: f32,
    mouth: f32,
    talk_t: f32,
    clock: f32,
    chains: Chains,
    /// and what swings on whoever was born: hair, sashes, capes
    strands: strand::Strands,
    /// how their people holds itself, and how they come down after a fall
    bear: bearing::Bearing,
    land: bearing::Land,
    seed: u64,
    /// how much lower they go than they would by themselves, texels, for what is over them (`ducks`)
    duck: f32,
    /// what hangs from the hips, if anything does
    pub cloth: Option<Cloth>,
    last_vel: Vec3,
    rng: Rng,
    fs: FaceState,
    /// how they feel, laid over how they are made
    aff: affect::Affect,
    gait: Style,
    /// what they feel, as slowly as a body takes it up
    mood: Mood,
    /// off the ground: texels
    air: Follow<f32>,
    /// how high they stood last, and whether they have come off the ground since, further than a step is high
    stood: f32,
    off: bool,
    arms: wield::Wielding,
    /// what the latest blow is doing to them, and whatever goes on after it
    reels: reel::Reeling,
    /// what there is of them, and what they go by: all of it, and two legs, for whoever was born
    plan: servo::Plan,
    /// what makes whoever was put together move as they do. Nobody else has any
    works: Option<Box<servo::Works>>,
    /// what goes on about them, as far as anybody has said (`own::About`)
    pub about: own::About,
    /// whoever hangs there is so far off that nobody sees how their skirt falls: it is only kept off their legs
    pub far: bool,
    /// half as broad as what they have between their hands, texels: nought, as long as that is no broader than a head
    pub broad: f32,
    /// what has hold of them, if anything has; and how they were when it let go
    grip: Option<Box<held::Grip>>,
    let_go: Option<(Box<Pose>, f32)>,
    /// how far up each hand is that has something over their head in it
    raised: [f32; 2],
}

fn deg(v: f32) -> f32 {
    v.to_radians()
}
fn rx(d: f32) -> Quat {
    Quat::from_rotation_x(deg(d))
}
fn ry(d: f32) -> Quat {
    Quat::from_rotation_y(deg(d))
}
fn rz(d: f32) -> Quat {
    Quat::from_rotation_z(deg(d))
}
/// Clip angles are "forward, right shoulder back, right side down".
fn euler(v: [f32; 3]) -> Quat {
    ry(-v[1]) * rx(-v[0]) * rz(-v[2])
}
fn wrap(a: f32) -> f32 {
    let mut a = a % TAU;
    if a > PI {
        a -= TAU;
    }
    if a < -PI {
        a += TAU;
    }
    a
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn is_special(s: Stance) -> bool {
    matches!(s, Stance::Crawl | Stance::Climb | Stance::Swim | Stance::Lie | Stance::Side | Stance::Fall | Stance::Hang | Stance::Down | Stance::Haul | Stance::Trot | Stance::Head | Stance::Held)
}

/// How far whoever was born goes down when they go bent double, of how high their hips are.
const LOW: f32 = 0.40;
/// Whoever goes on all fours fits under this, metres: a hole that is one block high, and what lies in it.
pub const CREEP: f32 = 0.85;
/// Deeper than that below them, metres, and it is no longer a step: a foot does not go after it.
pub const BRINK: f32 = 0.7;

/// Where the wrists of somebody hung by them are, right hand (mirror it for the left), as
/// a share of their height: out past the head on either side.
pub const WRISTS_UP: [f32; 3] = [0.25, 0.93, -0.03];

impl Animator {
    pub fn new(shape: Shape, style: Style, tail: bool, seed: u64) -> Animator {
        let rest = Rest::new(&shape);
        let pose = Pose::default();
        let frames = Frames::solve(&rest, &pose);
        let f = Foot { pos: Vec3::ZERO, yaw: 0.0, from: Vec3::ZERO, from_yaw: 0.0, t: 1.0, dur: 0.3, swing: false, pitch: 0.0, nrm: Vec3::Y };
        let mut rng = Rng::new(seed);
        let chains = if shape.born.is_some() { Chains::default() } else { Chains::new(&rest, tail, shape.s) };
        let strands = strand::Strands::new(&shape);
        let cloth = Cloth::new(&shape, &rest);
        let flesh = std::sync::Arc::new(ground::Flesh::of(&shape, &rest));
        Animator {
            flesh,
            style,
            pose,
            frames,
            face: FaceState::default(),
            mask: None,
            signs_for_mask: Default::default(),
            fs: FaceState::default(),
            want_turn: 0.0,
            footfall: None,
            beat: false,
            phase: rng.f32(),
            feet: [f; 2],
            placed: false,
            pel_y: Follow::default(),
            lean: Follow::default(),
            bow: Follow::default(),
            bow_goal: 0.0,
            squat: Follow::default(),
            squat_goal: 0.0,
            tip: Follow::default(),
            tip_goal: 0.0,
            sought: Default::default(),
            put: Default::default(),
            put_goal: [0.0; 2],
            head: Follow::default(),
            chest_yaw: Follow::default(),
            crouch: Follow::default(),
            sit: Follow::default(),
            special: Follow::default(),
            last_special: Stance::Lie,
            melts: None,
            act: Act::None,
            act_t: 0.0,
            act_w: 0.0,
            old: None,
            spine_w: Wobble::default(),
            head_w: Wobble::default(),
            clutch: None,
            breath: rng.f32() * TAU,
            shift: Follow::default(),
            shift_goal: 0.5,
            shift_t: 0.0,
            blink: 0.0,
            next_blink: 1.0 + rng.f32() * 3.0,
            wander: Vec3::ZERO,
            wander_t: 0.0,
            mouth: 0.0,
            talk_t: rng.f32() * 9.0,
            clock: rng.f32() * 100.0,
            chains,
            strands,
            bear: bearing::of(&shape, seed),
            land: Default::default(),
            seed,
            duck: 0.0,
            cloth,
            last_vel: Vec3::ZERO,
            rng,
            aff: Default::default(),
            gait: style,
            mood: Mood::default(),
            air: Follow::default(),
            stood: 0.0,
            off: false,
            arms: Default::default(),
            reels: Default::default(),
            plan: Default::default(),
            works: None,
            about: Default::default(),
            far: false,
            broad: 0.0,
            grip: None,
            let_go: None,
            raised: [0.0; 2],
            rest,
            shape,
        }
    }

    /// Something struck the body. `dir` is in model space, `force` in newton-seconds.
    pub fn hit(&mut self, bone: B, dir: Vec3, force: f32) {
        if self.reels.has() {
            // (whoever has been told what it was, and where, knows better)
            return;
        }
        self.blink = 0.24;
        // (a head by itself has no back for it to go through, and no hips for that to turn about: it shuts its eyes. That is asked of its shape: in its first picture nobody has said yet how it gets about)
        if !self.has_trunk() || self.shape.shoulder < 1.0 {
            return;
        }
        let f = (force / 12.0).min(4.0);
        // a push at height h pitches and yaws the spine about the hips
        let arm = self.rest.at(bone) - self.rest.at(B::Pelvis);
        let torque = arm.cross(dir.normalize_or_zero()) / self.shape.shoulder * f;
        if crate::body::build::descends(bone, B::Neck) {
            self.head_w.kick(torque * 16.0 + Vec3::new(0.0, dir.x * 3.0 * f, 0.0));
            self.spine_w.kick(torque * 4.0);
        } else {
            self.spine_w.kick(torque * 11.0 + Vec3::new(0.0, -arm.x * dir.z * 0.35 * f, 0.0));
            self.head_w.kick(-torque * 5.0);
        }
        self.shift.v += dir.x * 14.0 * f;
        self.lean.v += Vec3::new(-dir.z * 60.0 * f, 0.0, 0.0);
    }

    /// Press a hand to a wound for a while.
    pub fn clutch(&mut self, bone: B, front: bool, secs: f32) {
        if self.reels.has() {
            return;
        }
        let d = |b| crate::body::build::descends(bone, b);
        let left = matches!(bone, B::ClavL | B::UArmL | B::FArmL | B::HandL | B::FingL | B::ThumbL | B::ThighL | B::ShinL | B::FootL | B::ToeL);
        let (side, a) = if d(B::Neck) {
            (1, if front { A::Eyes } else { A::Nape })
        } else if d(B::ClavL) {
            (1, A::Elbow)
        } else if d(B::ClavR) {
            (0, A::Elbow)
        } else if d(B::ThighL) || d(B::ThighR) {
            (if left { 0 } else { 1 }, A::Knee)
        } else if !front {
            (1, A::Back)
        } else if bone == B::Chest {
            (1, A::Heart)
        } else {
            (1, A::Belly)
        };
        self.clutch = Some(Clutch { side, a, t: secs });
    }

    /// The same person in another shape: other clothes, a new wound. Whatever they were in the middle of, they
    /// go on with.
    pub fn refit(&mut self, shape: Shape, style: Style, tail: bool) {
        let rest = Rest::new(&shape);
        self.style = style;
        self.strands.refit(&shape);
        self.bear = bearing::of(&shape, self.seed);
        // (only painted differently: then nothing that swings need begin again)
        if shape.drape.is_some() == self.shape.drape.is_some() && rest.0.iter().zip(&self.rest.0).all(|(a, b)| a.distance_squared(*b) < 1e-4) {
            self.shape = shape;
            return;
        }
        self.rest = rest;
        self.chains = if shape.born.is_some() { Chains::default() } else { Chains::new(&self.rest, tail, shape.s) };
        self.cloth = Cloth::new(&shape, &self.rest);
        self.flesh = std::sync::Arc::new(ground::Flesh::of(&shape, &self.rest));
        self.frames = Frames::solve(&self.rest, &self.pose);
        self.shape = shape;
    }

    pub fn teleport(&mut self) {
        self.placed = false;
        self.chains.reset();
        self.strands.reset();
        if let Some(c) = &mut self.cloth {
            c.reset();
        }
    }

    pub fn set_act(&mut self, a: Act) {
        if a != self.act {
            if self.act != Act::None {
                self.old = Some((self.act, self.felt(), self.act_w));
            }
            self.act = a;
            self.act_t = 0.0;
            self.act_w = 0.0;
        }
    }
    pub fn act_done(&self) -> bool {
        self.act.clip().is_none_or(|c| !c.looped && self.act_t >= c.len)
    }

    /// Where a held item sits: model space texels.
    pub fn grip(&self, right: bool) -> glam::Affine3A {
        let h = if right { B::HandR } else { B::HandL };
        self.frames.0[h.i()] * glam::Affine3A::from_translation(Vec3::new(0.0, -self.hand_len(right) * 0.45, 0.0))
    }
    /// How long that hand is. (They need not be a pair.)
    fn hand_len(&self, right: bool) -> f32 {
        self.shape.arm_at(if right { 1.0 } else { -1.0 }).hand_len
    }
    /// Hip to ankle, by the bones.
    fn long_leg(&self, side: f32) -> f32 {
        let [t, s, f, _] = B::leg(side);
        (self.rest.at(t) - self.rest.at(s)).length() + (self.rest.at(s) - self.rest.at(f)).length()
    }

    /// How high the hips are over the ground of whoever stands on what legs they have, texels: as high as the shorter of two
    /// that do not match has them.
    fn stands(&self) -> f32 {
        let s = &self.shape;
        if s.odd.is_none() {
            return s.hip;
        }
        let on = [0usize, 1].into_iter().filter(|i| self.plan.there[2 + i]).map(|i| s.leg_at(i as f32 * 2.0 - 1.0)).map(|l| l.hip - l.sole).fold(f32::MAX, f32::min);
        if on < f32::MAX { on.max(1.0) } else { s.hip }
    }

    /// Is a point of model space inside the head, or within `room` of it?
    fn in_head(&self, p: Vec3, room: f32) -> bool {
        let s = &self.shape;
        // where it would be if the head were held straight
        let q = self.frames.skin(&self.rest, B::Head.i()).inverse().transform_point3(p);
        let c = s.head(9.0);
        q.y > s.chin - room && q.y < s.chin + s.head_h && q.x.abs() < c.hw + room && q.z > c.cz - c.hf - room && q.z < c.cz + c.hb
    }

    /// Something hangs at the front of the neck, at `at` in the neck's own frame. Under a bowed
    /// head it slides down the breastbone until the chin is clear of it. Model space texels.
    pub fn below_chin(&self, at: Vec3) -> Vec3 {
        const ROOM: f32 = 0.9;
        let s = &self.shape;
        let mut last = self.frames.0[B::Neck.i()].transform_point3(at);
        if !self.in_head(last, ROOM) {
            return last;
        }
        let chest = self.frames.skin(&self.rest, B::Chest.i());
        for row in 1..=7 {
            let q = s.torso(row as f32);
            let next = chest.transform_point3(Vec3::new(0.0, q.y, q.cz - q.hf - 1.6 * s.s));
            for i in 1..=8 {
                let p = last.lerp(next, i as f32 / 8.0);
                if !self.in_head(p, ROOM) {
                    return p;
                }
            }
            last = next;
        }
        last
    }

    /// Between the eyes, and where they look out: model texels.
    pub fn eye_pos(&self) -> Vec3 {
        if self.shape.born.is_some() {
            let e = (self.shape.eye(0) + self.shape.eye(1)) * 0.5;
            return self.frames.skin(&self.rest, B::Head.i()).transform_point3(e);
        }
        let hh = self.shape.head_h / 13.0;
        let l = Vec3::new(0.0, 3.6 * hh, -self.shape.head_d * 0.5);
        self.frames.0[B::Head.i()].transform_point3(l - Vec3::new(0.0, 0.5 * self.shape.s, 0.0))
    }
    /// Which way the eyes themselves are turned, both taken together: as the head is held, and whatever they do of the way beyond that (`eyes`).
    pub fn glance(&self) -> Vec3 {
        let [x, y] = [0, 1].map(|a| (self.fs.gaze[0][a] + self.fs.gaze[1][a]) * 0.5);
        let (x, y) = (-x * 0.46, y * 0.42);
        self.frames.rot(B::Head) * Vec3::new(x, y, -(1.0 - x * x - y * y).max(0.0).sqrt())
    }

    pub fn update(&mut self, dt: f32, d: &Drive) {
        // (hair and cloth have to know how long it really was)
        let long = dt.max(1e-4);
        let dt = long.min(0.1);
        self.clock += dt;
        // whoever is held is where that has them, and stands on nothing
        let held;
        let d = if self.is_held() {
            held = self.gripped(dt, d);
            &held
        } else if d.stance == Stance::Held {
            // (by something that nobody has said anything of yet: until then they stand there)
            held = Drive { stance: Stance::Stand, ..*d };
            &held
        } else {
            d
        };
        // whoever was put together does whatever they do with what they are put together out of
        let (own, seen);
        let d = match d.make { Some(m) => { own = self.made(dt, d, m); &own } None => { self.born(); d } };
        self.footfall = None;
        self.beat = false;
        // (nobody does some things without watching their own hands)
        let d = match self.watched(d) { Some(p) => { seen = Drive { gaze: Some(p), ..*d }; &seen } None => d };
        // what has been done to them comes before anything they do
        let d = &self.reeling(dt, d);
        self.set_act(d.act);
        if let Some(c) = self.act.clip() {
            let was = self.act_t;
            self.act_t += dt * d.rate.max(0.05);
            if was < c.beat && self.act_t >= c.beat {
                self.beat = true;
            }
            if c.looped && self.act_t >= c.len {
                self.act_t -= c.len;
                if let Some(w) = &mut self.works { w.laps += 1; }
            }
            let end = !c.looped && self.act_t >= c.len;
            self.act_w += ((if end { 0.0 } else { 1.0 }) - self.act_w) * (1.0 - (-dt / 0.075).exp());
        }
        if let Some(o) = &mut self.old {
            o.2 *= (-dt / 0.075).exp();
            if o.2 < 0.02 {
                self.old = None;
            }
        }
        if let Some(c) = &mut self.clutch {
            c.t -= dt;
            if c.t < -0.4 {
                self.clutch = None;
            }
        }

        let sp = is_special(d.stance);
        if sp {
            // (from the wall into the hole in it, and from one's back onto one's side, is a movement as well)
            let melts = |s: Stance| matches!(s, Stance::Crawl | Stance::Climb | Stance::Swim | Stance::Lie | Stance::Side | Stance::Hang);
            if d.stance != self.last_special && self.special.x > 0.5 && d.make.is_none() && self.shape.born.is_some() && melts(d.stance) && melts(self.last_special) {
                self.melts = Some((Box::new(self.pose.clone()), 0.0));
            }
            self.last_special = d.stance;
        }
        let fall = self.reels.fall.filter(|f| f.share() < 1.0);
        let w = match fall.map(|f| f.share()).or(self.reels.rising()) {
            Some(w) => {
                self.special = Follow::at(w);
                w
            }
            // (there is no standing up in that, not even on the way into it)
            None if self.is_held() => {
                self.special = Follow::at(1.0);
                1.0
            }
            None => self.special.to(if sp { 1.0 } else { 0.0 }, self.unhurried(), dt).clamp(0.0, 1.0),
        };

        let mut pose = Pose::default();
        let speed = Vec3::new(d.vel.x, 0.0, d.vel.z).length();
        // a face changes in a moment, a back takes a second or so
        self.mood.toward(&d.mood, 1.0 - (-dt / 0.35).exp());
        self.gait = affect::gait(self.style, &self.mood);
        if let Some(q) = &self.shape.drape {
            self.gait.stride *= q.stride();
        }
        self.aff = if d.signs.dead { Default::default() } else { affect::of(&self.mood, self.clock, (1.0 - speed / 0.7).clamp(0.0, 1.0)) };
        // (down one's nose)
        self.aff.nod -= 7.0 * d.signs.scorn;
        if d.make.is_none() && self.shape.born.is_some() {
            self.land.step(d, dt);
            if !d.signs.dead {
                self.bear.lay(&mut self.aff, &mut self.gait, (1.0 - speed / 0.7).clamp(0.0, 1.0));
            }
        }
        if let Some(m) = d.make {
            self.taught(m);
        }
        if !self.paced(speed, dt, d) {
            self.advance_phase(speed, dt, d);
        }
        if w < 0.995 {
            let v = if self.way().walks() { speed } else { 0.0 };
            self.upright(&mut pose, dt, d, v);
            self.reels.closed(&pose);
        } else {
            self.placed = false;
        }
        if w > 0.005 {
            let mut q = Pose::default();
            self.special_pose(&mut q, dt, d, speed);
            self.jarred(&mut q, d.stance);
            if let Some((p, t)) = &mut self.melts {
                *t += dt / if matches!(self.last_special, Stance::Lie | Stance::Side) { 0.8 } else { 0.28 };
                let e = ease(*t);
                for i in 0..NB { q.rot[i] = p.rot[i].slerp(q.rot[i], e); }
                q.shift = p.shift.lerp(q.shift, e);
                if *t >= 1.0 { self.melts = None; }
            }
            match &fall {
                Some(f) => self.topple(&mut pose, &q, f),
                None => {
                    let e = ease(w);
                    for i in 0..NB {
                        pose.rot[i] = pose.rot[i].slerp(q.rot[i], e);
                    }
                    pose.shift = pose.shift.lerp(q.shift, e);
                }
            }
            if self.last_special == Stance::Down && (w < 0.995 || fall.is_some()) {
                self.above_ground(&mut pose, d);
            }
        }
        self.reel_arms(&mut pose, dt, d);
        if w > 0.005 {
            self.keep_hold(&mut pose, d, w);
        }
        if let Some(m) = d.make {
            self.geared(&mut pose, dt, d, m);
        }
        if d.stance == Stance::Held {
            self.fastened(&mut pose, dt, d);
        }
        self.slackens(&mut pose, dt);
        self.pose = pose;
        self.frames = Frames::solve(&self.rest, &self.pose);
        self.head_held();
        self.wheels(d);
        self.close_fists();
        self.secondary(long, d);
        self.express(dt, d);
        self.features(None);
        self.own_arm(0);
        self.own_arm(1);
        self.ducks(dt, d);
        self.last_vel = d.vel;
        // (every picture goes by the one before it. Whatever once came to no number at all would be nowhere to be seen for good: they begin again, as if they had only just come into sight)
        if !(self.pose.shift.is_finite() && self.frames.0[B::Head.i()].is_finite() && self.frames.0[B::Pelvis.i()].is_finite()) {
            *self = Animator::new(self.shape.clone(), self.style, true, self.shape.h.to_bits() as u64);
        }
    }

    /// Whoever goes on all fours does it because of what is over them, and so does whoever goes bent double: the crown of their head, hair and all, stays under that. What is over it is known
    /// to whoever found the way (`life::space::step`): a hole one block high for the one, and for the other as much as they stoop to.
    fn ducks(&mut self, dt: f32, d: &Drive) {
        let Some(b) = &self.shape.born else { return };
        let most = match d.stance { Stance::Crawl => CREEP * 32.0, Stance::Crouch => crate::life::space::stoop(self.shape.h / 32.0) * 32.0 - 1.0, _ => { self.duck *= (-dt * 9.0).exp(); return } };
        let (m, s) = (self.frames.0[B::Head.i()], &self.shape);
        let (w, l) = (s.head_w * 0.5, s.head_d * 0.5);
        let top = [[w, -l], [-w, -l], [w, l], [-w, l]].into_iter().map(|[x, z]| m.transform_point3(Vec3::new(x, s.head_h + b.crest, z)).y).fold(f32::MIN, f32::max);
        // (and no lower than there is room for between the ground and where they sit)
        let sat = if d.stance == Stance::Crouch { ((1.0 - LOW) * s.hip + s.s - (s.torso(19.0).hb + 2.2 * s.s).max(0.50 * s.hip)).max(0.0) } else { 99.0 };
        let goal = (self.duck + top - most).clamp(0.0, 9.0 * s.s).min(sat);
        self.duck += (goal - self.duck) * (1.0 - (-dt * 14.0).exp());
    }

    fn advance_phase(&mut self, v: f32, dt: f32, d: &Drive) {
        let run = ease((v - 1.9) / 1.2);
        let leg = (self.stands() / 32.0).max(0.2);
        let walk = 0.96 * (v / 1.35).max(0.05).powf(0.45);
        let runf = 1.34 * (v / 3.5).max(0.05).powf(0.3);
        let mut f = (walk + (runf - walk) * run) * (0.85 / leg).sqrt() / self.gait.stride;
        // An injured leg is hurried off the ground, the sound one lingers.
        let limp = d.hurt[4] - d.hurt[5];
        if limp.abs() > 0.15 {
            let left_stance = (self.phase % 1.0) < 0.5;
            let bad = (limp > 0.0) == left_stance;
            f *= if bad { 1.0 + 0.85 * limp.abs() } else { 1.0 - 0.32 * limp.abs() };
        }
        if v > 0.06 {
            self.phase = (self.phase + f * dt).fract();
        }
    }

    /// Standing, walking, running, crouching, sitting, kneeling.
    fn upright(&mut self, pose: &mut Pose, dt: f32, d: &Drive, v: f32) {
        let s = self.shape.clone();
        let k = s.s;
        let yawq = Quat::from_rotation_y(d.yaw);
        let inv = yawq.inverse();
        let local = |w: Vec3| inv * (w - d.pos) * 32.0;
        let vl = inv * d.vel;
        let run = ease((v - 1.9) / 1.2);
        let walk = ease(v / 0.7);
        let m = &d.mood;
        let still = 1.0 - walk;

        let crouch = self.crouch.to((d.stance == Stance::Crouch) as i32 as f32, 0.09, dt);
        let seated = matches!(d.stance, Stance::Sit | Stance::Floor | Stance::Kneel);
        let sit = self.sit.to(seated as i32 as f32, 0.13, dt).clamp(0.0, 1.0);

        // ---- feet ----
        let (foot, new) = (self.footing(d).filter(|_| self.way() == Way::Legs), !self.placed);
        match self.way() {
            Way::Legs => self.step_feet(dt, d, v, run, crouch, foot),
            Way::Hop => self.hop_foot(dt, d, v),
            _ => self.no_feet(dt, d),
        }
        let hips = foot.map_or(Vec3::ZERO, |f| Vec3::new(f.sink * (1.0 - 0.7 * walk), f.lunge, 1.0)) * (1.0 - sit) * k;
        let hips = self.arms.hips.to(hips, if foot.is_some_and(|f| f.quick > 0.0) { 0.035 } else { 0.10 }, dt);

        // ---- clips ----
        let mut bk = clip::Bk::default();
        let mut add = |a: Act, t: f32, w: f32, old: bool| {
            if let Some(c) = a.clip() {
                let q = self.bent(c, t, old);
                bk.drop += q.drop * w;
                bk.fwd += q.fwd * w;
                for i in 0..3 {
                    bk.pel[i] += q.pel[i] * w;
                    bk.spine[i] += q.spine[i] * w;
                    bk.head[i] += q.head[i] * w;
                }
            }
        };
        add(self.act, self.felt(), self.act_w, false);
        if let Some((a, t, w)) = self.old {
            add(a, t, w, true);
        }
        // (and what only this one does, if it is in the middle of that)
        let own = self.own_now().unwrap_or_default();
        for i in 0..3 {
            let round = own.turn() * [0.0, 0.5, 0.0][i];
            bk.pel[i] += own.hips()[i] + round;
            bk.spine[i] += own.back()[i] + round;
            bk.head[i] += own.head()[i];
        }
        (bk.drop, bk.fwd) = (bk.drop + own.drop(), bk.fwd + own.ahead());

        // ---- pelvis ----
        let ph = self.phase * TAU;
        // idle weight shift: hip out over one leg, knee of the other soft
        self.shift_t -= dt;
        if self.shift_t < 0.0 {
            self.shift_goal = if self.shift_goal > 0.0 { -1.0 } else { 1.0 } * (0.45 + 0.55 * self.rng.f32());
            self.shift_t = 4.0 + 9.0 * self.rng.f32() * (1.4 - self.gait.fidget);
        }
        // (how much air there is in them, and how far they let their weight go over onto one leg)
        let (air, loll) = d.make.map_or((1.0, 1.0), Animator::airs);
        let loll = if self.way() == Way::Legs { loll } else { 0.0 };
        let sway = self.shift.to(self.shift_goal * still * (1.0 - sit) * (1.0 - crouch) * if foot.is_some() { 0.15 } else { 1.0 } * loll, 0.45, dt);
        let st = self.gait;
        let mut af = self.aff;
        // what the blow has to say about it, and what they are made of
        let re = self.worked();
        af.toes += (re.toes + own.tiptoe() + self.tip.to(self.tip_goal, 0.11, dt)) * (1.0 - sit);
        // bent at the waist for something; and whoever was born is bent at the hips, first of all
        let bow = self.bow.to(self.bow_goal, 0.11, dt);
        let hinge = if s.born.is_some() { bow } else { 0.0 };
        // left foot leads the phase, so the body rides over it in the first half
        let side_wave = (ph - 0.35).sin();
        let x_walk = -side_wave * walk * (0.75 * st.sway) * k * (1.0 - 0.5 * run);
        let bob = if run > 0.5 { -(2.0 * ph + 0.5).cos() * 1.35 * run } else { (2.0 * ph - 0.6).cos() * -0.55 * walk } * st.bounce * k;

        // (of two that do not match, the longer: what is said of it below is how high somebody kneels)
        let thigh = self.bones_of(-1.0)[0].max(self.bones_of(1.0)[0]);
        let hip_rest = self.rest.at(B::Pelvis).y;
        let slump = 0.25 * d.signs.tired;
        let squat = self.squat.to(self.squat_goal, 0.12, dt);
        // (whoever is made is told to go while they are still bent double over something, and goes: so they come up for it)
        let up = if d.make.is_some() { 1.0 - 0.72 * walk } else { 1.0 };
        // (so much of how high they stand: a child has thicker legs for its height, and not longer ones)
        // (reckoned in the old order for whoever was put together: they go down as they always did, to the last bit)
        let low = if s.born.is_some() { crouch * LOW * s.hip } else { crouch * 10.5 * k };
        let mut drop = squat + low + bk.drop * k * (1.0 - sit) * up + (0.25 + 0.35 * run + 0.4 * slump + af.sag * (1.0 - 0.6 * run) - 0.8 * af.toes) * k + still * 0.18 * sway.abs() * k;
        let limp = (d.hurt[4].max(d.hurt[5])).clamp(0.0, 1.0);
        let landed = self.land.give() * (1.0 - sit);
        drop += limp * 0.9 * k + hips.x + 7.5 * k * landed + crouch * self.duck;

        // what the clip does with the feet, and how far the whole of them is off the ground
        let mut kick = [[0.0f32; 4]; 2];
        drop += re.drop * k * (1.0 - sit) + self.reels.fall.map_or(0.0, |f| f.give() * k);
        if d.make.is_some() {
            // (there is a good deal of knee in the way)
            drop = drop.min(0.60 * self.stands());
        }
        {
            let mut add = |a: Act, t: f32, w: f32, old: bool| {
                let (r, l) = self.stepped(a, t, old);
                for n in 0..4 {
                    kick[0][n] += l[n] * w;
                    kick[1][n] += r[n] * w;
                }
            };
            add(self.act, self.felt(), self.act_w, false);
            if let Some((a, t, w)) = self.old {
                add(a, t, w, true);
            }
        }
        for (i, q) in kick.iter_mut().enumerate() { q.iter_mut().zip(own.foot(i)).for_each(|(a, b)| *a += b); }
        let kick = kick.map(|q| q.map(|v| v * (1.0 - sit)));
        let high = {
            let g = (d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.3).0;
            let h = (d.pos.y - g) * 32.0;
            // (whoever was born takes a step down with their legs, and does not fall off it. From anything higher than that they fall all the way, and so does whoever has jumped)
            if h > BRINK * 32.0 || d.vel.y > 0.5 { self.off = true } else if h < 1.0 { self.off = false }
            self.air.to(if h > 2.5 && d.vel.y.abs() > 0.5 && d.stance == Stance::Stand && (self.off || s.born.is_none()) { h } else { 0.0 }, 0.03, dt).max(0.0) + re.hop * (1.0 - sit) + self.leaps()
        };
        let toes = |i: usize| Vec3::new(if i == 0 { -kick[0][0] } else { kick[1][0] } * k, kick[i][1] * k + high + 0.3 * (high > 1.0) as i32 as f32, -kick[i][2] * k);
        // average the two soles, then never let a planted leg overstretch
        let fl = [local(self.feet[0].pos) + toes(0), local(self.feet[1].pos) + toes(1)];
        // (a leg that carries nothing has no say in how high the hips are)
        let load = [0, 1].map(|i| if self.bears_on(i, d) { 1.01 - self.reels.loose(i) } else { 0.01 });
        let base = (fl[0].y * load[0] + fl[1].y * load[1]) / (load[0] + load[1]);
        let lowest = fl[0].y.min(fl[1].y);
        let mut py = base.min(lowest + 5.0 * k) + hip_rest - drop + bob;
        for (i, f) in fl.iter().enumerate() {
            // (one that is in the air is about to come down, and if it is shorter than its fellow it has to find the ground there)
            let air = self.feet[i].swing && d.make.is_some();
            if self.feet[i].swing && run > 0.3 && !(air && s.odd.is_some()) || load[i] < 0.5 {
                continue;
            }
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let g = s.leg_at(side);
            // (of two legs that do not match, the shorter one says how high the hips are)
            let reach = self.long_leg(side) * d.make.map_or(0.992, |m| Animator::straight(m, walk));
            let dx = f.x - side * g.x - sway * k;
            let dz = f.z;
            let up = (reach * reach - dx * dx - dz * dz).max(1.0).sqrt();
            let heel = (self.feet[i].pitch.max(kick[i][3]).max(af.toes * 0.45)).max(0.0).sin() * g.foot_len * 0.42;
            let limit = f.y + g.ankle + heel + up + (hip_rest - s.hip);
            py = py.min(if air { limit + 1.4 * k } else { limit });
        }
        let seat = match d.stance {
            Stance::Sit => d.seat * 32.0 + s.torso(18.0).hb * 0.55 + 1.2 * k,
            Stance::Floor => 3.0 * k,
            Stance::Kneel if s.born.is_some() => thigh * 0.98 + s.leg(1.0, 13.0).hf,
            Stance::Kneel => (s.knee - s.ankle) * 0.0 + thigh * 0.98 + 2.2 * k,
            _ => py,
        };
        let goal = py + (seat - py) * sit;
        let goal = if d.make.is_some() { self.hips_of(goal, d) } else { goal };
        if new && d.make.is_some() {
            // (whoever is first seen like that has been like that for a while)
            self.pel_y = Follow::at(goal - self.leaps());
        }
        // (the world puts somebody up on a step all at once, and lets them down from it as soon as nothing holds them any more. Their hips are where their legs have them, and stay there until there is
        // a foot under them that says otherwise)
        let step = d.pos.y - std::mem::replace(&mut self.stood, d.pos.y);
        if s.born.is_some() && !new && !self.off && self.way() == Way::Legs && step.abs() < BRINK { self.pel_y.x -= step * 32.0; }
        // (what throws itself off the ground does not wait for its hips to follow)
        let leap = self.leaps();
        let goal = goal - leap;
        // (half a block is a high step, and down it nobody goes any faster than up)
        let steps = s.born.is_some() && lowest < -4.0 * k;
        let py = self.pel_y.to(goal, if goal < self.pel_y.x && !steps { 0.030 } else { 0.045 }, dt) + leap;

        let acc = (inv * (d.vel - self.last_vel) / dt.max(1e-3)).clamp_length_max(14.0);
        let lean = Vec3::new(
            (-vl.z * (0.9 + 1.5 * run)).clamp(-6.0, 12.0) - acc.z * 0.55 + if s.born.is_some() { crouch * (36.0 + 26.0 * (self.duck / (6.0 * k)).min(1.0)) } else { 24.0 * crouch } + 20.0 * landed + 9.0 * self.bear.flies(run, m.fear.max(m.pain)),
            0.0,
            acc.x * 0.5,
        );
        // (what does not walk has its own way of being left behind)
        let lean = self.lean.to(if self.way().walks() { lean } else { Vec3::ZERO }, 0.11, dt);

        let roll_walk = side_wave * walk * 4.6 * st.sway * (1.0 - 0.35 * run);
        let yaw_walk = (ph + 0.2).cos() * walk * (5.5 + 3.0 * run) * (0.6 + 0.4 * st.sway);
        let bad = if d.hurt[4] > d.hurt[5] { 1.0 } else { -1.0 };
        let limp_roll = limp * bad * (6.0 + 5.0 * side_wave * walk);

        let sit_pitch = match d.stance {
            Stance::Sit => -4.0,
            Stance::Floor => -8.0,
            _ => 0.0,
        };
        // (whoever has a short skirt on goes down with a straight back: at the knees, and not over)
        let modest = if s.born.is_some() && s.drape.is_some_and(|q| q.len < 14.0 || q.flare < 0.25 && q.len < 20.0) { crouch } else { 0.0 };
        // (and whoever goes bent double does it at the hips, most of all)
        let bends = if s.born.is_some() { 0.32 * crouch } else { 0.0 };
        let pel = euler([
            lean.x * (0.42 + bends) * (1.0 - 0.9 * modest) + bk.pel[0] * (1.0 - 0.6 * sit) + sit_pitch * sit - af.hips * (1.0 - sit),
            yaw_walk + bk.pel[1],
            roll_walk + 4.2 * sway * st.sway + limp_roll + bk.pel[2] + af.roll * (1.0 - sit),
        ]);
        pose.rot[B::Pelvis.i()] = pel;
        pose.shift = Vec3::new(x_walk + sway * 1.05 * k * st.sway.max(0.5), py - hip_rest, -bk.fwd * k - hips.y + crouch * 0.6 * k + sit * if d.stance == Stance::Sit { 1.0 * k } else { 0.0 });

        let pel = rx(-hinge * reach::HIPS) * pel;
        pose.shift.z += self.seat_back(hinge) * (1.0 - sit);

        // ---- struck, the middle of them goes with it ----
        pose.rot[B::Pelvis.i()] = Quat::from_scaled_axis(re.jolt * 0.25 * (1.0 - 0.6 * sit)) * pel * euler(re.tip);
        pose.shift += re.hips * k * (1.0 - sit);
        self.levelled(pose, d);

        // ---- spine ----
        self.breath += dt * TAU * (0.22 + 0.55 * d.signs.exertion + 0.35 * m.arousal());
        let br = self.breath.sin() * (0.8 + 1.8 * d.signs.exertion + 0.8 * m.fear) * air * own.airs();
        // (a clip with a shape of its own is not bent out of it by the mood it is for)
        let mild = 1.0 - 0.6 * self.act_w * (bk.spine[0].abs() + bk.pel[0].abs() > 9.0) as i32 as f32;
        let post = st.slouch * 5.0 + af.curl * mild + 6.0 * d.signs.tired + d.hurt[1] * 16.0;
        let flin = self.spine_w.step(2.6, 0.42, dt);
        let hflin = self.head_w.step(3.4, 0.40, dt);
        let sp = euler([
            lean.x * (0.58 - bends + (0.42 + bends) * 0.9 * modest) + post + bk.spine[0] - br * 0.7,
            -yaw_walk * 1.35 + bk.spine[1] + af.twist * mild,
            -(roll_walk * 0.95 + 5.0 * sway * st.sway) - limp_roll * 0.7 + bk.spine[2] - lean.z * 0.4 + (af.list - af.roll * 0.8) * mild,
        ]);
        let (armed, cheek) = self.brace(dt, d);
        let sp = rx(hinge * reach::HIPS - bow) * sp * euler(armed);
        let put = [0, 1].map(|i| self.put[i].to(self.put_goal[i], 0.10, dt));
        // (after a thing with one hand, the trunk goes round after that shoulder)
        let sp = if put != [0.0; 2] { ry(reach::TURN * (put[1] - put[0])) * sp } else { sp };
        let sp = sp * euler(re.back);
        let half = Quat::IDENTITY.slerp(sp, 0.5);
        let fl_q = Quat::from_scaled_axis(flin * 0.5 + re.jolt * 0.42);
        pose.rot[B::Spine.i()] = fl_q * half;
        pose.rot[B::Chest.i()] = fl_q * half;
        let shrug = [0, 1].map(|i| af.shrug + br * 0.5 + re.shrug[i] + own.shoulder(i).0 + if self.tip.x > 0.0 { reach::shrug(self.tip.x) * put[i] } else { 0.0 });
        pose.rot[B::ClavL.i()] = ry(-af.open + re.round + own.shoulder(0).1 - reach::PUT * put[0]) * rz(-shrug[0]);
        pose.rot[B::ClavR.i()] = ry(af.open - re.round - own.shoulder(1).1 + reach::PUT * put[1]) * rz(shrug[1]);

        // ---- legs ----
        // (knees together, in a skirt)
        let splay = if s.born.is_some() && s.drape.is_some_and(|d| d.flare < 0.9) { 0.12 } else { 1.0 };
        let mut fr = Frames::solve(&self.rest, pose);
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [th, sh, ft, to] = B::leg(side);
            // (a leg that is not there, or not one, or no use)
            let idle = self.idle_leg(&fr, i, d);
            if let Some((q, _)) = idle.filter(|q| q.1 > 0.999) {
                for (b, q) in [th, sh, ft, to].into_iter().zip(q) {
                    pose.rot[b.i()] = q;
                }
                continue;
            }
            let [thigh, shin] = self.bones_of(side);
            let hip = fr.pos(th);
            let f = self.feet[i];
            let mut sole = local(f.pos) + toes(i);
            let fyaw = wrap(f.yaw - d.yaw);
            let mut pitch = f.pitch + kick[i][3] + af.toes * 0.45 * (1.0 - sit) * (1.0 - walk) + 0.6 * (high / 6.0).min(1.0);
            let mut knee_dir = Quat::from_rotation_y(fyaw) * Vec3::new(side * (0.10 * st.width + 0.5 * crouch * splay + 0.045 * bk.drop), 0.0, -1.0);
            if sit > 0.01 {
                let (spos, sp, kd) = match d.stance {
                    Stance::Floor => (Vec3::new(side * 3.0 * k, 0.0, -(thigh + shin) * 0.66), 0.0, Vec3::new(side * 0.35, 1.0, -0.2)),
                    // (with one leg that will not hold, on that knee, and the other foot flat on the ground)
                    Stance::Kneel if self.reels.bad_leg().is_some_and(|b| b != i) => (Vec3::new(side * 3.3 * k, 0.0, -thigh * 0.90), 0.0, Vec3::new(side * 0.30, 0.7, -1.0)),
                    Stance::Kneel => (Vec3::new(side * 2.6 * k, 0.4 * k, shin * 0.92), 1.25, Vec3::new(side * 0.05, -0.4, -1.0)),
                    _ => {
                        let g = ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.4).0 - d.pos.y) * 32.0;
                        match if s.born.is_some() { self.dangles(side, d.seat * 32.0, g) } else { None } {
                            // (and a child's swing, when nothing is the matter)
                            Some((y, down, free)) => {
                                let swing = (1.0 - m.sadness.max(m.fear).max(d.signs.tired) * 1.5).max(0.0) * if !free { 0.0 } else if s.adult { 0.25 } else { 1.0 };
                                let w = (self.clock * 3.1 + i as f32 * 2.2).sin() * swing;
                                let ahead = (thigh * thigh - (hip.y - y - s.leg_at(side).ankle - shin).powi(2)).max(1.0).sqrt().max(thigh * 0.90);
                                (Vec3::new(side * 2.6 * k, y + 0.5 * k * w * w, hip.z - ahead + 1.9 * k * w), down - 0.12 * w, Vec3::new(side * 0.06, 0.35, -1.0))
                            }
                            None => (Vec3::new(side * 2.8 * k, g, -thigh * 0.94 - 1.0 * k), 0.0, Vec3::new(side * 0.06, 0.55, -1.0)),
                        }
                    }
                };
                sole = sole.lerp(spos, sit);
                pitch += (sp - pitch) * sit;
                knee_dir = knee_dir.lerp(kd, sit);
            }
            self.heels(i, hip, d, &mut sole, &mut pitch, &mut knee_dir);
            if i == self.kicks() && self.act == Act::Kick {
                let t = self.act_t;
                let up = Vec3::new(1.5 * k, 11.0 * k, 3.0 * k);
                let far = (thigh + shin) * 0.94;
                let aim = d.tgt.map_or(Vec3::new(0.0, 15.0 * k, -26.0 * k), local);
                let hit = hip + (aim - hip).normalize_or(Vec3::NEG_Z) * far.min((aim - hip).length());
                let home = sole;
                let (p, q) = if t < 0.17 {
                    (home.lerp(up, ease(t / 0.17)), 0.5 * t / 0.17)
                } else if t < 0.40 {
                    let e = ease((t - 0.17) / 0.13);
                    (up.lerp(hit, e), 0.5 - 1.5 * e)
                } else {
                    let e = ease((t - 0.40) / 0.36);
                    (hit.lerp(home, e), -1.0 + 1.0 * e)
                };
                let w = self.act_w;
                sole = sole.lerp(p, w);
                pitch += (q - pitch) * w;
                knee_dir = knee_dir.lerp(Vec3::new(side * 0.15, 0.7, -1.0), w);
            }
            if sit < 0.5 {
                self.reel_leg(dt, i, hip, local(self.feet[1 - i].pos).y, 1.0 - walk, &mut sole, &mut pitch, &mut knee_dir);
            }
            // roll over the toes when the heel lifts, over the heel when it strikes
            let slope = clamp_rot(Quat::from_rotation_arc(Vec3::Y, (inv * f.nrm).normalize_or(Vec3::Y)), 0.7 * (1.0 - sit));
            let flat = slope * Quat::from_rotation_y(fyaw * (1.0 - sit));
            let g = s.leg_at(side);
            let stand = |pitch: f32| {
                let q = flat * Quat::from_rotation_x(-pitch);
                let pivot = Vec3::new(0.0, 0.0, if pitch > 0.0 { -g.foot_len * 0.42 } else { g.foot_len * 0.26 });
                (sole + flat * pivot + q * (Vec3::new(0.0, g.ankle, 0.0) - pivot), q)
            };
            let (mut ankle, mut q) = stand(pitch);
            let ru = self.rest.at(sh) - self.rest.at(th);
            let rl = self.rest.at(ft) - self.rest.at(sh);
            let pr = fr.rot(B::Pelvis);
            // (one that is half carried along and half put down is somewhere in between)
            let born = s.born.is_some();
            if born && sit < 0.5 {
                // (an ankle bends so far, and after that it is the heel that comes up)
                for _ in 0..4 {
                    let l = folds(hip, ankle, knee_dir, ru, rl, true);
                    let toes = (l.lower.inverse() * q) * Vec3::NEG_Z;
                    let over = toes.y.atan2(-toes.z) - 0.78;
                    if over < 0.01 || pitch > 1.2 { break; }
                    pitch = (pitch.max(0.0) + over).min(1.25);
                    (ankle, q) = stand(pitch);
                }
            }
            let (ankle, q, knee_dir) = match idle {
                Some((r, w)) => {
                    let (t, u) = (pr * r[0], pr * r[0] * r[1]);
                    let (knee, end) = (hip + t * ru, hip + t * ru + u * rl);
                    (ankle.lerp(end, w), q.slerp(u * r[2], w), knee_dir.normalize_or(Vec3::NEG_Z).lerp((knee - (hip + end) * 0.5).normalize_or(Vec3::NEG_Z), w))
                }
                None => (ankle, q, knee_dir),
            };
            let mut l = if d.make.is_some() || born { folds(hip, ankle, knee_dir, ru, rl, true) } else { limb(hip, ankle, knee_dir, ru, rl, true) };
            if d.make.is_some() || born && sit < 0.5 {
                // (nor does any knee of theirs go through the ground on its way down to it)
                // (the ground is what is under the foot, and not where the foot is while it is on its way)
                let under = ((d.ground)(self.feet[i].pos.x, self.feet[i].pos.z, d.pos.y + 0.4).0 - d.pos.y) * 32.0;
                let (floor, out) = (under.min(local(self.feet[i].pos).y) + if born { s.leg(side, 13.0).hf * 1.05 + 0.7 * k } else { s.leg(side, 13.0).hf * 0.6 }, knee_dir.normalize_or(Vec3::NEG_Z));
                // (the knee of whoever was born goes out to the side on its way up, and not all at once from under them to over them)
                let out = if born { (out + Vec3::X * side * 0.40).normalize_or(out) } else { out };
                if l.mid.y < floor {
                    // (as far up as it has to look, and no further: from one moment to the next that is hardly any different)
                    let (mut lo, mut hi) = (0.0f32, 2.4f32);
                    for _ in 0..9 {
                        let w = (lo + hi) * 0.5;
                        l = folds(hip, ankle, out + Vec3::Y * w, ru, rl, true);
                        if l.mid.y < floor { lo = w } else { hi = w }
                    }
                    if born { l = folds(hip, ankle, out + Vec3::Y * hi, ru, rl, true); }
                }
            }
            pose.rot[th.i()] = pr.inverse() * l.upper;
            pose.rot[sh.i()] = l.upper.inverse() * l.lower;
            pose.rot[ft.i()] = clamp_rot(l.lower.inverse() * q, 1.15);
            if self.works.as_ref().is_some_and(|w| !w.fresh) {
                // (an ankle of theirs that is bent as far as it goes, and is wanted at its other end, takes a moment over it)
                let (was, to) = (self.pose.rot[ft.i()], pose.rot[ft.i()]);
                pose.rot[ft.i()] = was.slerp(to, (26.0 * dt / was.angle_between(to).max(1e-4)).min(1.0));
            }
            pose.rot[to.i()] = Quat::from_rotation_x(pitch.clamp(0.0, if born { 1.25 } else { 0.85 }));
        }

        // ---- arms: relaxed swing first ----
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [_, ua, fa, ha, fi, tb] = B::arm(side);
            // each arm mirrors the opposite leg
            let sw = (ph + if i == 0 { PI } else { 0.0 } + 0.15).cos();
            let hurt = d.hurt[2 + i].clamp(0.0, 1.0);
            let amp = walk * (17.0 + 19.0 * run) * st.swing * (1.0 - 0.85 * hurt) * (1.0 - 0.6 * crouch);
            let abd = 8.5 + 1.8 * (1.0 - run) + 3.0 * crouch + af.out + s.torso(17.0).hw / k * 0.35;
            let elbow = (9.0 + af.elbow) * (1.0 - 0.8 * af.limp) + 5.0 * walk + (74.0 * run) + 34.0 * crouch + 6.0 * sw.max(0.0) * walk + br * 0.4;
            let fwd = -2.0 + sw * amp + 12.0 * crouch + 3.0 * run - lean.x * 0.55 + br * 0.3 + af.curl.max(0.0) * 0.7 * af.limp + hinge * 0.8;
            // (as light as some of them run, and as far out as arms go that have to keep somebody's balance)
            let [abd, fwd, elbow] = if d.hold[i] == 0 { self.bear.run(run, m.fear.max(m.pain), sw, [abd, fwd, elbow]) } else { [abd, fwd, elbow] };
            let (abd, elbow) = (abd + 34.0 * landed, elbow + 14.0 * landed);
            pose.rot[ua.i()] = rz(side * abd) * rx(fwd) * ry(side * (6.0 + 10.0 * run));
            pose.rot[fa.i()] = rx(elbow * (1.0 - 0.7 * hurt)) * rz(side * -3.0);
            pose.rot[ha.i()] = rz(side * -5.0);
            let curl = (16.0 + 30.0 * run + 62.0 * af.fist + 22.0 * m.fear) * (1.0 - 0.6 * af.limp);
            let hold = d.hold[i] > 0;
            pose.rot[fi.i()] = rz(-side * if hold { 78.0 } else { curl });
            pose.rot[tb.i()] = rz(-side * if hold { 38.0 } else { 6.0 }) * ry(side * if hold { 35.0 } else { 0.0 });
        }
        if let Some(m) = d.make {
            self.loose_arms(pose, d, m, ph, walk, run);
            self.own_arms(pose, &own);
        }
        fr = Frames::solve(&self.rest, pose);
        // the clip has the head, and what is felt has whatever the clip leaves
        let hush = 1.0 - 0.7 * self.act_w * (bk.head.iter().map(|v| v.abs()).sum::<f32>() > 12.0) as i32 as f32;
        let nod = [bk.head[0] + af.nod * hush + cheek[0] + re.head[0], bk.head[1] + af.shake * hush + cheek[1] + re.head[1], bk.head[2] + af.tilt * hush + cheek[2] + re.head[2]];
        self.look(pose, &fr, dt, d, nod, hflin + re.skull);
        fr = Frames::solve(&self.rest, pose);
        // frightened, and with nothing for the hands to do: they come up of themselves
        let idle = (1.0 - self.act_w) * af.guard * (1.0 - 0.5 * sit);
        if idle > 0.02 {
            for i in 0..2 {
                if d.hold[i] == 0 && d.hurt[2 + i] < 0.7 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let p = self.anchor(A::Heart, [if i == 0 { -1.6 } else { -0.6 }, if i == 0 { 0.6 } else { 2.2 }, 0.7], side, &fr, d, &local);
                    self.reach(pose, &mut fr, side, p, idle, P::In, 0.75, A::Heart);
                }
            }
        }
        // bent double before a hole in a wall and on the way up to it: their hands are on the sill, and that is what carries them
        if crouch > 0.3 && d.make.is_none() && s.born.is_some() {
            let up = d.pos.y - (d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.1).0;
            let at = d.pos + yawq * Vec3::NEG_Z * 0.40;
            let sill = (d.ground)(at.x, at.z, d.pos.y + 0.5).0 - d.pos.y;
            let on = (crouch - 0.3) / 0.7 * ((sill - 0.10) / 0.10).clamp(0.0, 1.0) * ((up - 0.02) / 0.12).clamp(0.0, 1.0);
            for i in 0..2 {
                if on > 0.02 && d.hold[i] == 0 && d.hurt[2 + i] < 0.7 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    self.reach(pose, &mut fr, side, Vec3::new(side * 5.2 * k, sill * 32.0 + 0.8 * k, -11.5), on, P::Down, 0.1, A::Tgt);
                }
            }
        }
        if let Some(m) = d.make {
            self.habits(pose, &mut fr, d, m, &local);
            self.props(pose, &mut fr, dt, d);
            self.holds_on(pose, &mut fr, dt, d, &local);
        }
        // (the fist out beside the shoulder, clear of oneself, and the elbow under it, as one has an umbrella)
        for i in 0..2 {
            self.raised[i] += ((d.hold[i] == 3) as i32 as f32 - self.raised[i]) * (1.0 - (-dt * 7.0).exp());
            if self.raised[i] > 0.01 {
                let side = if i == 0 { -1.0f32 } else { 1.0 };
                let p = self.anchor(A::Heart, [11.6, 0.8, 3.2], side, &fr, d, &local);
                self.reach(pose, &mut fr, side, p, ease(self.raised[i]) * (1.0 - self.act_w), P::In, 1.0, A::Heart);
            }
        }
        self.hands(pose, &mut fr, d, &local);
        self.wield(pose, &mut fr, dt, d, &local);
        self.hang_arms(pose, &mut fr, d);
    }

    /// Keep feet planted where they land; choose where the next step falls.
    fn step_feet(&mut self, dt: f32, d: &Drive, v: f32, run: f32, crouch: f32, foot: Option<wield::Footing>) {
        let s = &self.shape;
        let k = s.s / 32.0;
        let yawq = Quat::from_rotation_y(d.yaw);
        let fwd = if v > 0.05 { Vec3::new(d.vel.x, 0.0, d.vel.z) / v } else { yawq * Vec3::NEG_Z };
        let half = (s.leg(1.0, 24.0).cx.max(-s.leg(-1.0, 24.0).cx) / 32.0) * self.gait.width.max(0.7);
        // (whoever was born and stands on the brink of something deeper than a step stands there with their heels, and does not go after their feet. Whoever is on their way down is another matter)
        let brink = s.born.is_some() && d.vel.y.abs() < 0.5;
        let g = |p: Vec3, y: f32| { let (h, n) = (d.ground)(p.x, p.z, y); if brink && h < d.pos.y - BRINK { (d.pos.y, Vec3::Y) } else { (h, n) } };
        let foot = foot.unwrap_or_default();
        let stands = self.stands();
        let length = stands / 24.0;
        // how each of them is put down, where somebody has seen to that; and how much they stand about on one leg
        let tramp = self.works.as_ref().map(|w| w.tramp);
        let loll = d.make.map_or(1.0, |m| Animator::airs(m).1.min(1.0));
        let rest_at = |i: usize| -> Vec3 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            // the unloaded foot turns out and slips forward a little
            let free = if (self.shift_goal > 0.0) == (i == 0) { 1.0 } else { 0.0 } * loll;
            let w = half * (1.0 + 0.9 * crouch) + 0.012 * free;
            let mut p = d.pos + yawq * Vec3::new(side * (w + foot.wide * length), 0.0, -0.035 * free - foot.ahead[i] * length + if crouch > 0.5 { side * 0.09 } else { 0.0 });
            p.y = g(p, d.pos.y + 0.55).0;
            p
        };
        if !self.placed {
            for i in 0..2 {
                let p = rest_at(i);
                self.feet[i] = Foot { pos: p, yaw: d.yaw, from: p, from_yaw: d.yaw, t: 1.0, dur: 0.3, swing: false, pitch: 0.0, nrm: Vec3::Y };
            }
            let y = (self.feet[0].pos.y + self.feet[1].pos.y) * 0.5 - d.pos.y;
            self.pel_y = Follow::at(self.rest.at(B::Pelvis).y + y * 32.0);
            self.placed = true;
            return;
        }
        // left behind by a long frame, or picked up and put down elsewhere: the feet are
        // simply where they would have been by now, not where they last were
        let duty = 0.62 - 0.27 * run - 0.05 * ease((v - 1.2) / 0.8);
        let duty = tramp.map_or(duty, |t| duty + (t[0].duty + t[1].duty) * 0.5 * (1.0 - 0.6 * run));
        let period = {
            let leg = (stands / 32.0).max(0.2);
            let w = 0.96 * (v.max(0.12) / 1.35).powf(0.45);
            let r = 1.34 * (v.max(0.12) / 3.5).powf(0.3);
            self.gait.stride / ((w + (r - w) * run) * (0.85 / leg).sqrt())
        };
        let reach = v * duty * period * 0.5;
        for i in 0..2 {
            let mut p = rest_at(i);
            let e = self.feet[i].pos - p;
            if Vec3::new(e.x, 0.0, e.z).length() > (0.56 * stands / 32.0).max(reach * (1.0 + 0.25 * run) * 1.08 + 0.05) || e.y.abs() > 0.75 {
                if v > 0.12 {
                    let q = (self.phase + 0.5 * i as f32).fract() / duty;
                    p += fwd * reach * (1.0 - 0.25 * run - 2.0 * q.min(1.0));
                    p.y = g(p, d.pos.y + 0.55).0;
                }
                let f = &mut self.feet[i];
                (f.pos, f.from, f.yaw, f.from_yaw) = (p, p, d.yaw, d.yaw);
            }
        }
        for f in &mut self.feet {
            let n = g(f.pos, f.pos.y + 0.35).1;
            let n = if f.swing { Vec3::Y } else { n };
            f.nrm = f.nrm.lerp(n, 1.0 - (-dt / 0.045).exp()).normalize_or(Vec3::Y);
        }
        if v > 0.12 {
            for i in 0..2 {
                let p = (self.phase + 0.5 * i as f32).fract();
                let side = if i == 0 { -1.0f32 } else { 1.0 };
                if p < duty {
                    let q = p / duty;
                    if self.feet[i].swing {
                        self.feet[i].swing = false;
                        self.footfall = Some((i, v));
                    }
                    // heel strike rolls down, then the heel peels off
                    let strike = (1.0 - q / 0.14).max(0.0) * -0.30 * (1.0 - run);
                    let peel = ((q - 0.66) / 0.34).max(0.0).powf(1.4) * (0.62 + 0.35 * run);
                    self.feet[i].pitch = tramp.map_or(strike + peel, |t| t[i].down(strike, peel));
                } else {
                    let u = (p - duty) / (1.0 - duty);
                    if !self.feet[i].swing {
                        self.feet[i].swing = true;
                        self.feet[i].from = self.feet[i].pos;
                        self.feet[i].from_yaw = self.feet[i].yaw;
                    }
                    let tl = (1.0 - u) * (1.0 - duty) * period;
                    let ahead = reach * (1.0 - 0.25 * run);
                    let w = half * (1.0 - 0.45 * run) * if self.gait.sway > 0.7 { 0.62 } else { 1.0 };
                    let mut land = d.pos + d.vel * tl + fwd * ahead + yawq * Vec3::new(side * w, 0.0, 0.0);
                    land.y = g(land, d.pos.y + 0.75).0;
                    let f = &mut self.feet[i];
                    let e = ease(u);
                    let mut q = f.from.lerp(land, e);
                    let limp = d.hurt[4 + i].clamp(0.0, 1.0);
                    let lift = (0.075 + 0.17 * run + 0.05 * crouch) * (k * 32.0).max(0.4) * (1.0 - 0.5 * limp);
                    // the foot trails high behind, then reaches low in front
                    q.y = f.from.y + (land.y - f.from.y) * ease((u * 1.25).min(1.0)) + lift * (PI * u.powf(0.72)).sin();
                    let clear = (d.ground)(q.x, q.z, q.y + 0.6).0 + 0.02;
                    q.y = q.y.max(clear);
                    f.pos = q;
                    f.yaw = f.from_yaw + wrap(d.yaw - f.from_yaw) * e;
                    let off = 0.62 + 0.55 * run;
                    f.pitch = if u < 0.5 { off * (1.0 - u * 1.1) } else { (off * 0.45) * (1.0 - (u - 0.5) / 0.5) - 0.30 * ((u - 0.6) / 0.4).max(0.0) * (1.0 - run) };
                    if let Some(t) = tramp {
                        // (the same, by whoever was taught another way of doing it)
                        let (at, pitch) = t[i].over(u, f.from, land, lift, yawq * Vec3::X * side, f.pitch);
                        f.pos = Vec3::new(at.x, at.y.max((d.ground)(at.x, at.z, at.y + 0.6).0), at.z);
                        f.pitch = pitch;
                    }
                }
                self.feet[i].t = 1.0;
            }
        } else {
            for i in 0..2 {
                let goal = rest_at(i);
                let other = self.feet[1 - i];
                let f = &mut self.feet[i];
                if f.swing {
                    // finish an interrupted stride as a single step
                    f.swing = false;
                    f.from = f.pos;
                    f.from_yaw = f.yaw;
                    f.t = 0.0;
                    f.dur = 0.24;
                }
                if f.t < 1.0 {
                    f.t = (f.t + dt / f.dur).min(1.0);
                    let e = ease(f.t);
                    let mut q = f.from.lerp(goal, e);
                    q.y += (PI * f.t).sin() * 0.055;
                    f.pos = q;
                    f.yaw = f.from_yaw + wrap(d.yaw + foot.turn[i] + if i == 0 { 0.12 } else { -0.12 } - f.from_yaw) * e;
                    f.pitch = (1.0 - f.t) * 0.35 * (PI * f.t).sin();
                    if f.t >= 1.0 {
                        self.footfall = Some((i, 0.4));
                    }
                } else {
                    f.pitch *= (-dt / 0.06).exp();
                    let e = goal - f.pos;
                    let far = Vec3::new(e.x, 0.0, e.z).length();
                    let twist = wrap(d.yaw + foot.turn[i] - f.yaw).abs();
                    // (in a fight both may be off the ground for a moment)
                    let quick = foot.quick > 0.0;
                    if (far > if quick { 0.07 } else { 0.10 } || twist > 0.55) && (quick || other.t >= 1.0) && !other.swing {
                        f.from = f.pos;
                        f.from_yaw = f.yaw;
                        f.t = 0.0;
                        f.dur = if quick { foot.quick } else { 0.27 };
                    } else {
                        f.pos.y += (goal.y - f.pos.y) * (1.0 - (-dt / 0.05).exp());
                    }
                }
            }
        }
    }

    /// Aim head, neck and eyes. Eyes jump first, the head follows, and past the
    /// neck's limit the body is asked to turn.
    #[allow(clippy::too_many_arguments)]
    fn look(&mut self, pose: &mut Pose, fr: &Frames, dt: f32, d: &Drive, clip: [f32; 3], flinch: Vec3) {
        let inv = Quat::from_rotation_y(d.yaw).inverse();
        let up = if self.shape.born.is_some() { self.shape.eye(0).y - self.rest.at(B::Head).y } else { 3.4 * self.shape.head_h / 13.0 };
        let head = fr.pos(B::Head) + Vec3::new(0.0, up, 0.0);
        self.wanders(dt, d);
        let mut dir = match d.gaze {
            Some(w) => (inv * (w - d.pos) * 32.0 - head).normalize_or(Vec3::NEG_Z),
            None => Vec3::new(0.0, -0.04 - 0.35 * d.mood.sadness, -1.0).normalize(),
        };
        // shame cannot meet anyone's eye
        if d.mood.shame > 0.4 && !d.signs.averted {
            dir = (dir + Vec3::new(0.5 * self.shift_goal.signum(), -0.75, 0.0) * d.mood.shame).normalize();
        }
        dir = (dir + self.wander).normalize();
        let yaw = (-dir.x).atan2(-dir.z);
        let pitch = dir.y.clamp(-1.0, 1.0).asin();
        self.want_turn = if d.gaze.is_some() && yaw.abs() > deg(66.0) { yaw } else { 0.0 };
        // how far a neck goes round, and how much of it the chest does for it
        let (most, share) = d.make.map_or((86.0, 0.24), Animator::neck_of);
        // (whoever has their hands on the ground has their chest held by them)
        let share = if self.way().crawls() { 0.0 } else { share };
        let y = yaw.clamp(deg(-most), deg(most));
        let cy = self.chest_yaw.to(y * share, 0.16, dt);
        pose.rot[B::Chest.i()] *= Quat::from_rotation_y(cy);
        let slow = 0.075 + 0.07 * d.signs.tired;
        let h = self.head.to(Vec3::new((pitch * 0.72).clamp(deg(-46.0), deg(42.0)), (y - cy) * 0.80, 0.0), slow, dt);
        // cancel the body's motion so the head rides level
        let body = fr.rot(B::Chest) * Quat::from_rotation_y(cy);
        // (and whoever goes with their face to the ground has to bring it up all of the way, as far as a neck will)
        let (keeps, bends) = if self.way().crawls() { (1.0, 0.42) } else { (0.80, 0.0) };
        let level = Quat::IDENTITY.slerp(body.inverse(), keeps);
        let tilt = 3.0 * self.shift.x + 5.0 * d.mood.love - 4.0 * d.mood.sadness;
        let aim = Quat::from_rotation_y(h.y) * Quat::from_rotation_x(h.x) * rz(-tilt) * euler(clip) * Quat::from_scaled_axis(flinch);
        let q = clamp_rot(level * aim, deg(most - 86.0).max(bends) + 1.5);
        let half = Quat::IDENTITY.slerp(q, 0.38);
        pose.rot[B::Neck.i()] = half;
        pose.rot[B::Head.i()] = half.inverse() * q;
        match &mut self.works {
            // (where the head has really got to is not settled yet: `geared`)
            Some(w) => w.sees = dir,
            None => self.eyes(pose, dt, d, dir),
        }
    }

    /// Small darting fixations; bigger when there is nothing to look at.
    fn wanders(&mut self, dt: f32, d: &Drive) {
        self.wander_t -= dt;
        if self.wander_t < 0.0 {
            let k = if d.gaze.is_some() { 0.035 } else { 0.30 };
            self.wander = Vec3::new((self.rng.f32() - 0.5) * k, (self.rng.f32() - 0.55) * k * 0.6, 0.0);
            self.wander_t = if d.gaze.is_some() { 0.35 + self.rng.f32() * 1.1 } else { 0.9 + self.rng.f32() * 2.8 };
        }
    }

    /// Whatever the head has not covered, each eye covers for itself.
    fn eyes(&mut self, pose: &Pose, dt: f32, d: &Drive, dir: Vec3) {
        let inv = Quat::from_rotation_y(d.yaw).inverse();
        let f2 = Frames::solve(&self.rest, pose);
        let hr = f2.rot(B::Head);
        let hh = self.shape.head_h / 13.0;
        for i in 0..2 {
            let ex = if i == 0 { 3.0 } else { -3.0 } * hh;
            // (whoever was born looks out of the eyes they were born with, wherever in the face those are)
            let eye = if self.shape.born.is_some() { f2.skin(&self.rest, B::Head.i()).transform_point3(self.shape.eye(1 - i)) } else { f2.0[B::Head.i()].transform_point3(Vec3::new(ex, 3.2 * hh, -self.shape.head_d * 0.5)) };
            let to = match d.gaze {
                Some(w) if d.mood.shame <= 0.4 || d.signs.averted => (inv * (w - d.pos) * 32.0 - eye).normalize_or(Vec3::NEG_Z) + self.wander * 0.6,
                _ => dir,
            };
            let l = hr.inverse() * to;
            let goal = [(-l.x / 0.46).clamp(-1.0, 1.0), (l.y / 0.42).clamp(-1.0, 1.0)];
            let r = 1.0 - (-dt / 0.028).exp(); // saccade
            for a in 0..2 {
                self.fs.gaze[i][a] += (goal[a] - self.fs.gaze[i][a]) * r;
            }
        }
    }

    /// Resolve an anchor to a wrist target in model space.
    fn anchor(&self, a: A, o: [f32; 3], side: f32, fr: &Frames, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) -> Vec3 {
        let s = &self.shape;
        let k = s.s;
        let hh = s.head_h / 13.0;
        let off = Vec3::new(side * o[0], o[1], -o[2]);
        let arm = { let q = s.arm_at(side); q.joint - q.wrist + q.hand_len * 0.5 };
        // positions given in rest space ride on the bone that owns them
        let on = |b: B, p: Vec3, q: f32| fr.0[b.i()].transform_point3(p + off * q - self.rest.at(b));
        let front = -s.head_d * 0.5 - 0.35 * hh;
        let y = |r: f32| s.chin + r * hh;
        if let (Some(b), A::Mouth | A::Eyes | A::Cheek | A::Brow | A::Ear | A::Chin) = (&s.born, a) {
            // where that is on this one's face
            let (e, brow, q) = (b.eye((side > 0.0) as usize), b.brow((side > 0.0) as usize), b.stand.k);
            let mouth = s.chin + (8.0 - b.face.mouth / 8.0) * q;
            return on(B::Head, match a {
                A::Mouth => Vec3::new(0.0, mouth + 0.3 * q, front - 0.6 * hh),
                A::Eyes => Vec3::new(e.x, e.y, front - 0.6 * hh),
                A::Cheek => Vec3::new(side * (s.head_w * 0.5 - 0.7 * q), (e.y + mouth) * 0.5, front),
                A::Brow => Vec3::new(brow.x, brow.y + 1.2 * q, front - 0.4 * hh),
                A::Ear => Vec3::new(side * (s.head_w * 0.5 + 0.6 * q), e.y + 0.6 * q, 0.0),
                _ => Vec3::new(side * 0.5 * q, s.chin - 0.1 * q, front),
            }, hh);
        }
        match a {
            A::Free => fr.pos(if side < 0.0 { B::HandL } else { B::HandR }),
            A::Sh => fr.pos(if side < 0.0 { B::UArmL } else { B::UArmR }) + fr.rot(B::Chest) * off * arm,
            A::Hip => on(B::Pelvis, Vec3::new(side * (s.torso(13.6).hw + 1.4 * k), s.torso(13.2).y, -0.4 * k), k),
            A::Back => on(B::Spine, Vec3::new(side * 2.0 * k, s.torso(11.0).y, s.torso(11.0).hb + 1.4 * k), k),
            A::Belly => on(B::Spine, Vec3::new(side * 0.6 * k, s.torso(10.5).y, -s.torso(11.0).hf - 1.3 * k), k),
            A::Heart => on(B::Chest, Vec3::new(-side * 1.2 * k, s.torso(3.2).y, -s.torso(4.0).hf - 1.2 * k), k),
            A::Front => on(B::Chest, Vec3::new(0.0, s.torso(6.4).y, -s.torso(5.0).hf - 5.4 * k), k),
            A::Mouth => on(B::Head, Vec3::new(0.0, y(1.6), front - 0.6 * hh), hh),
            A::Eyes => on(B::Head, Vec3::new(side * 3.0 * hh, y(3.4), front - 0.6 * hh), hh),
            A::Cheek => on(B::Head, Vec3::new(side * 5.4 * hh, y(2.4), front), hh),
            A::Brow => on(B::Head, Vec3::new(side * 3.6 * hh, y(6.6), front - 0.4 * hh), hh),
            A::Crown => on(B::Head, Vec3::new(side * 2.6 * hh, y(13.6), 0.0), hh),
            A::Ear => on(B::Head, Vec3::new(side * (s.head_w * 0.5 + 0.9 * hh), y(4.6), 0.0), hh),
            A::Nape => on(B::Head, Vec3::new(side * 2.0 * hh, y(1.6), s.head_d * 0.5 + 0.8 * hh), hh),
            A::Chin => on(B::Head, Vec3::new(side * 0.9 * hh, y(-0.2), front), hh),
            A::Elbow => on(B::Chest, Vec3::new(-side * (s.arm_at(-side).x * 0.52), s.torso(7.4).y, -s.torso(5.6).hf - 1.9 * k), k),
            // (whoever has no knee there has a hip)
            A::Knee if !self.has_leg((side > 0.0) as usize) => on(B::Pelvis, Vec3::new(side * s.torso(18.0).hw * 0.7, s.torso(18.0).y, -s.torso(18.0).hf - 0.8 * k), k),
            A::Knee => {
                let b = if side < 0.0 { B::ShinL } else { B::ShinR };
                fr.pos(b) + Vec3::new(side * 0.4, 1.2, -s.leg(side, 11.0).hf / k - 0.8) * k + off * k
            }
            A::Floor => Vec3::new(side * 5.0 * k, 0.6 * k, -4.0 * k) + off * k,
            A::Tgt => {
                let t = d.tgt.map(local).unwrap_or(Vec3::new(0.0, s.shoulder * 0.78, -arm * 0.72));
                t + off * k
            }
        }
    }

    fn hands(&mut self, pose: &mut Pose, fr: &mut Frames, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) {
        let (mut bow, mut squat, mut down, mut after) = (0.0f32, 0.0f32, None, [false; 2]);
        for i in 0..2 {
            if d.make.is_some_and(|m| !m.works(i)) {
                continue;
            }
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            // position, weight, palm, grip from the clip; the outgoing clip fades under it
            let mut goal: Option<(Vec3, f32, P, f32, A)> = None;
            let mut apply = |a: Act, t: f32, w: f32, me: &Animator, old: bool| {
                let Some(c) = a.clip() else { return };
                let keys = me.track(c, i, old);
                if keys.is_empty() || w < 0.01 {
                    return;
                }
                let (x, y, f) = clip::span(keys, |k| k.t, t.min(c.len), c.len, c.looped);
                let f = ease(f);
                let (ka, kb) = (&keys[x], &keys[y]);
                let (wa, wb) = ((ka.a != A::Free) as i32 as f32, (kb.a != A::Free) as i32 as f32);
                let pa = me.beside(a, ka.a, me.anchor(ka.a, ka.o, side, fr, d, local), side, fr, d, local);
                let pb = me.beside(a, kb.a, me.anchor(kb.a, kb.o, side, fr, d, local), side, fr, d, local);
                let p = if wa == 0.0 { pb } else if wb == 0.0 { pa } else { pa.lerp(pb, f) };
                let ww = (wa + (wb - wa) * f) * w;
                let near = if f < 0.5 { ka } else { kb };
                goal = Some(match goal {
                    None => (p, ww, near.p, ka.grip + (kb.grip - ka.grip) * f, near.a),
                    Some((q, v, ..)) => {
                        let tot = (v + ww).max(1e-3);
                        (q.lerp(p, ww / tot), tot.min(1.0), near.p, ka.grip + (kb.grip - ka.grip) * f, near.a)
                    }
                });
            };
            if let Some((a, t, w)) = self.old {
                apply(a, t, w, self, true);
            }
            apply(self.act, self.felt(), self.act_w, self, false);
            if let Some((p, w, palm, grip, a)) = self.own_hand(i, fr, d, local) {
                let (q, v) = goal.map_or((p, 0.0), |g| (g.0, g.1 * (1.0 - w)));
                goal = Some((q.lerp(p, w / (w + v).max(1e-3)), (w + v).min(1.0), palm, grip, a));
            }
            if let Some(c) = self.clutch {
                if c.side == i && d.hurt[2 + i] < 0.75 {
                    let w = ease(((c.t + 0.4) / 0.4).min(1.0)).min(1.0);
                    let p = self.anchor(c.a, [0.0; 3], side, fr, d, local);
                    let (q, v) = goal.map_or((p, 0.0), |g| (g.0, g.1 * (1.0 - w)));
                    goal = Some((q.lerp(p, w / (w + v).max(1e-3)), (w + v).min(1.0), P::In, 0.35, c.a));
                }
            }
            let Some((p, w, palm, grip, a)) = goal else { continue };
            if w < 0.01 {
                continue;
            }
            if let Some(t) = d.tgt.filter(|_| a == A::Tgt && w > 0.25 && self.shape.born.is_some()) {
                let (most, legs) = self.bows(d.stance);
                if most > 0.0 {
                    let q = self.stoops(fr, i, local(t), most, legs);
                    down = Some(down.map_or(q, |o: reach::Stoop| o.and(q)));
                    after[i] = true;
                }
            } else if a == A::Tgt && w > 0.25 && d.tgt.is_some() {
                // short of it? the back bends by just as much as is missing
                let [_, ua, fa, ha, ..] = B::arm(side);
                let arm = (self.rest.at(fa) - self.rest.at(ua)).length() + (self.rest.at(ha) - self.rest.at(fa)).length() + self.hand_len(side > 0.0) * 0.42;
                let sh = fr.pos(ua);
                let up = (sh - fr.pos(B::Pelvis)).length().max(1.0);
                let ahead = (-(p - sh).normalize_or(Vec3::Y).z).max(0.2);
                let short = (p - sh).length() - arm * 0.97;
                bow = bow.max((self.bow.x + (short / (up * ahead)).to_degrees() * 0.8).clamp(0.0, 46.0));
                if self.bow.x > 26.0 {
                    squat = squat.max((self.squat.x + (sh.y - p.y - arm * 0.45) * 0.6).clamp(0.0, 12.0 * self.shape.s));
                }
            }
            self.reach(pose, fr, side, p, w, palm, grip, a);
        }
        let up = self.crouch.x < 0.3;
        (self.bow_goal, self.squat_goal) = if up { (bow, squat) } else { (0.0, 0.0) };
        if self.shape.born.is_some() {
            let q = down.unwrap_or_default();
            (self.bow_goal, self.squat_goal, self.tip_goal, self.put_goal) = (q.bow, q.squat, q.toes, q.out);
            for i in 0..2 {
                if !after[i] { self.sought[i].so = None; }
            }
        }
    }

    /// Put a hand somewhere, with a believable elbow and wrist.
    #[allow(clippy::too_many_arguments)]
    fn reach(&self, pose: &mut Pose, fr: &mut Frames, side: f32, p: Vec3, w: f32, palm: P, grip: f32, a: A) {
        if !self.has_arm((side > 0.0) as usize) {
            return;
        }
        let s = &self.shape;
        let [_, ua, fa, ha, fi, tb] = B::arm(side);
        let sh = fr.pos(ua);
        let ch = fr.rot(B::Chest);
        let to = (p - sh).normalize_or(Vec3::NEG_Y);
        let wrist = p - to * s.arm_at(side).hand_len * 0.42;
        let bend = ch
            * match a {
                A::Hip | A::Back => Vec3::new(side * 1.0, -0.10, 0.55),
                A::Elbow | A::Belly | A::Heart => Vec3::new(side * 0.75, -0.80, 0.15),
                A::Eyes | A::Mouth | A::Cheek | A::Chin | A::Ear | A::Brow => Vec3::new(side * 0.62, -1.0, 0.05),
                A::Crown | A::Nape => Vec3::new(side * 1.0, 0.05, -0.25),
                _ if to.y > 0.35 => Vec3::new(side * 0.85, -0.45, 0.20),
                _ => Vec3::new(side * 0.50, -0.85, 0.35),
            };
        let ru = self.rest.at(fa) - self.rest.at(ua);
        let rl = self.rest.at(ha) - self.rest.at(fa);
        let l = limb(sh, wrist, bend, ru, rl, false);
        let up = ch.inverse() * l.upper;
        // the clavicle is ignored here; it only ever adds a shrug
        let clav = fr.rot(PARENT[ua.i()]);
        let up_local = clav.inverse() * ch * up;
        pose.rot[ua.i()] = pose.rot[ua.i()].slerp(up_local, w);
        pose.rot[fa.i()] = pose.rot[fa.i()].slerp(l.upper.inverse() * l.lower, w);
        let fing = (l.end - l.mid).normalize_or(Vec3::NEG_Y);
        let n = match palm {
            P::Auto => None,
            P::In => Some(ch * Vec3::new(-side, 0.0, 0.0)),
            P::Down => Some(Vec3::NEG_Y),
            P::Up => Some(Vec3::Y),
            P::Out => Some(ch * Vec3::NEG_Z),
            P::Me => Some(ch * Vec3::Z),
        };
        if let Some(n) = n {
            // palm normal is -X on a right hand, +X on a left
            let y = -fing;
            let x = n * -side;
            let x = (x - y * x.dot(y)).normalize_or(ch * Vec3::X);
            let world = Quat::from_mat3(&glam::Mat3::from_cols(x, y, x.cross(y)));
            // the forearm supplies most of the twist, the wrist the rest
            let rel = l.lower.inverse() * world;
            let twist = Quat::from_xyzw(0.0, rel.y, 0.0, rel.w).normalize();
            let tw = clamp_rot(Quat::IDENTITY.slerp(twist, 0.6), 1.5);
            pose.rot[fa.i()] = pose.rot[fa.i()] * Quat::IDENTITY.slerp(tw, w);
            pose.rot[ha.i()] = pose.rot[ha.i()].slerp(clamp_rot(tw.inverse() * rel, 1.35), w);
        }
        let g = -side * (6.0 + 80.0 * grip);
        pose.rot[fi.i()] = pose.rot[fi.i()].slerp(rz(g), w);
        pose.rot[tb.i()] = pose.rot[tb.i()].slerp(rz(g * 0.45) * ry(side * 30.0 * grip), w);
        fr.update_from(&self.rest, pose, ua.i());
    }

    /// Carry a hand somewhere after everything else has had its say. `p` is in the body's
    /// own space, texels; `palm` faces inward.
    pub fn present(&mut self, right: bool, p: Vec3, w: f32, grip: f32) {
        // (unless it has something of its own to see to, and as steadily as it can)
        let (p, w) = self.spared(right as usize, p, w);
        if w < 0.005 {
            return;
        }
        let mut pose = std::mem::take(&mut self.pose);
        let mut fr = self.frames.clone();
        self.reach(&mut pose, &mut fr, if right { 1.0 } else { -1.0 }, p, w, P::In, grip, A::Tgt);
        self.pose = pose;
        let was = std::mem::replace(&mut self.frames, fr);
        self.brings_along(&was);
        self.own_arm(right as usize);
    }

    /// The same for a foot: on a pedal, on a peg. `p` is where the sole goes.
    pub fn tread(&mut self, right: bool, p: Vec3, w: f32) {
        let mut pose = std::mem::take(&mut self.pose);
        let side = if right { 1.0 } else { -1.0 };
        let [th, sh, ft, _] = B::leg(side);
        let (ru, rl) = (self.rest.at(sh) - self.rest.at(th), self.rest.at(ft) - self.rest.at(sh));
        let l = limb(self.frames.pos(th), p + Vec3::Y * self.shape.leg_at(side).ankle, Vec3::new(side * 0.16, 0.5, -1.0), ru, rl, true);
        let hips = self.frames.rot(B::Pelvis);
        let to = |a: &mut Quat, b: Quat| *a = a.slerp(b, w);
        to(&mut pose.rot[th.i()], hips.inverse() * l.upper);
        to(&mut pose.rot[sh.i()], l.upper.inverse() * l.lower);
        to(&mut pose.rot[ft.i()], clamp_rot(l.lower.inverse(), 1.15));
        let was = std::mem::replace(&mut self.frames, Frames::solve(&self.rest, &pose));
        self.pose = pose;
        self.brings_along(&was);
    }
    /// Bend forward from the waist so many degrees, with the eyes still on the road.
    pub fn stoop(&mut self, bow: f32) {
        let mut pose = std::mem::take(&mut self.pose);
        for (b, k) in [(B::Spine, -0.55), (B::Chest, -0.45), (B::Neck, 0.8)] {
            pose.rot[b.i()] = rx(k * bow) * pose.rot[b.i()];
        }
        let was = std::mem::replace(&mut self.frames, Frames::solve(&self.rest, &pose));
        self.pose = pose;
        self.brings_along(&was);
    }
    /// What swings on whoever was born, the cloth round their legs and the bars over their eyes are not to be had from the pose: when that is changed after everything else is done, they go
    /// along with whatever they hang from, as they were hanging there.
    fn brings_along(&mut self, was: &Frames) {
        if self.shape.born.is_none() { return; }
        let by = [B::Pelvis, B::Chest, B::Head].map(|b| (b, self.frames.0[b.i()] * was.0[b.i()].inverse()));
        for i in B::Tail1.i()..NB {
            let mut from = PARENT[i];
            while !by.iter().any(|q| q.0 == from) { from = PARENT[from.i()]; }
            self.frames.0[i] = by.iter().find(|q| q.0 == from).expect("it hangs on them").1 * was.0[i];
        }
    }

    /// Whole-body stances that are not standing up.
    fn special_pose(&mut self, q: &mut Pose, dt: f32, d: &Drive, v: f32) {
        let s = self.shape.clone();
        let k = s.s;
        let hip_rest = self.rest.at(B::Pelvis).y;
        let thigh = self.bones_of(-1.0)[0].max(self.bones_of(1.0)[0]);
        let ph = self.phase * TAU;
        let st = if is_special(d.stance) { d.stance } else { self.last_special };
        self.breath += dt * TAU * 0.2;
        let br = self.breath.sin();
        let mv = ease(v / 0.25);
        // set a bone's rotation in model space
        let world = |q: &mut Pose, rest: &Rest, b: B, w: Quat| {
            let f = Frames::solve(rest, q);
            q.rot[b.i()] = f.rot(PARENT[b.i()]).inverse() * w;
        };
        match st {
            Stance::Crawl => {
                // on hands and knees with the head hanging: not going anywhere
                let low = if self.act == Act::Despair { self.act_w } else { 0.0 };
                let sob = (self.act_t * TAU / 1.3).sin().max(0.0).powi(2) * low;
                // they hold themselves up on their arms; then the arms give, and then they try again
                let give = (0.5 - 0.5 * ((self.act_t - 1.2).max(0.0) * TAU / 6.4).cos()).powf(1.5) * low;
                // back level, thighs vertical, everything under one block
                let h = (thigh * 0.93 + 1.9 * k) * (1.0 - 0.06 * give) - self.duck;
                // (and lower, if there is more of them than that: then the knees stay behind a little, and the elbows give)
                let back = (1.0 - self.duck / (thigh * 0.93).max(1.0)).clamp(0.3, 1.0).acos().to_degrees();
                q.shift = Vec3::new(ph.sin() * 0.5 * k * mv, h - hip_rest, 4.6 * k);
                q.rot[B::Pelvis.i()] = euler([80.0 - 14.0 * low + 10.0 * give, 5.0 * ph.cos() * mv, 4.0 * ph.sin() * mv]);
                q.rot[B::Spine.i()] = euler([4.0 + 9.0 * low + 7.0 * give + 4.0 * sob, -5.0 * ph.cos() * mv, 0.0]);
                q.rot[B::Chest.i()] = euler([3.0 - br + 9.0 * low + 5.0 * give + 5.0 * sob, -4.0 * ph.cos() * mv, 0.0]);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let [th, sh, ft, _] = B::leg(side);
                    let c = (ph + PI * i as f32).cos() * mv;
                    world(q, &self.rest, th, rz(side * 4.0) * rx(c * 24.0 * (1.0 - back / 90.0) - back));
                    world(q, &self.rest, sh, rx(-86.0 + 5.0 * c));
                    world(q, &self.rest, ft, rx(if s.born.is_some() { -172.0 } else { -150.0 }));
                }
                if s.born.is_some() { self.on_the_knees(q, d); }
                let mut fr = Frames::solve(&self.rest, q);
                if d.make.is_some() {
                    // (a knee of theirs may be as thick as anything, and does not give)
                    q.shift.y -= (self.lowest_of(&fr, false).1 + 0.8 * k).min(0.0);
                    fr = Frames::solve(&self.rest, q);
                }
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    // hand moves with the opposite knee
                    let p = (self.phase + 0.5 * (1 - i) as f32).fract();
                    let (z, y) = if p < 0.62 { (3.0 - 6.4 * (p / 0.62), 0.0) } else { let u = (p - 0.62) / 0.38; (-3.4 + 6.4 * ease(u), 2.6 * (PI * u).sin()) };
                    let sp = fr.pos(B::arm(side)[1]);
                    let gy = {
                        let w = d.pos + Quat::from_rotation_y(d.yaw) * Vec3::new(sp.x, 0.0, sp.z - 2.0 * k) / 32.0;
                        ((d.ground)(w.x, w.z, d.pos.y + 0.5).0 - d.pos.y).clamp(-0.5, 0.5) * 32.0
                    };
                    let mut goal = Vec3::new(sp.x + side * (0.6 + 1.6 * low) * k, gy + (0.9 + y * mv) * k, sp.z - (1.4 + 3.4 * give) * k - z * mv * k);
                    // while the arms have given, one fist comes down on the ground, and again
                    let beat = if i == 1 { (self.act_t / 1.3 * TAU).sin().max(0.0) * give } else { 0.0 };
                    goal.y += 6.5 * k * beat;
                    let was = s.born.is_some().then(|| B::arm(side).map(|b| (b, q.rot[b.i()])));
                    self.reach(q, &mut fr, side, goal, 1.0, P::Down, if i == 1 { give } else { 0.0 }, A::Floor);
                    if let Some(was) = was {
                        // (flat on the ground, however thick that hand is)
                        let deep = gy - self.low(q, &if i == 0 { [B::HandL, B::FingL] } else { [B::HandR, B::FingR] });
                        if deep > 0.05 {
                            for (b, r) in was { q.rot[b.i()] = r; fr.one(&self.rest, q, b.i()); }
                            self.reach(q, &mut fr, side, goal + Vec3::Y * deep, 1.0, P::Down, if i == 1 { give } else { 0.0 }, A::Floor);
                        }
                    }
                }
                fr = Frames::solve(&self.rest, q);
                // chin up to see where we're going, but below the ceiling
                self.look(q, &fr, dt, d, [-10.0, 0.0, 0.0], Vec3::ZERO);
                if low > 0.01 {
                    // and not looking at anything: it hangs as far as the ground lets it
                    let (neck, head) = (q.rot[B::Neck.i()], q.rot[B::Head.i()]);
                    let shake = 6.0 * (self.act_t * 2.1).sin() * (1.0 - give);
                    let hang = |q: &mut Pose, u: f32| {
                        q.rot[B::Neck.i()] = neck.slerp(rx(-34.0 + 46.0 * u), low);
                        q.rot[B::Head.i()] = head.slerp(euler([-26.0 + 62.0 * u + 5.0 * sob, shake, 0.0]), low);
                    };
                    let (hh, hw) = (s.head_h, s.head_w * 0.5);
                    let clear = |q: &Pose, rest: &Rest| {
                        let m = Frames::solve(rest, q).0[B::Head.i()];
                        let mut y = f32::MAX;
                        for c in [[-hw, hw, -hw], [hw, hw, -hw], [-hw, hw, hw], [hw, hw, hw]] {
                            y = y.min(m.transform_point3(Vec3::new(c[0], hh, c[2])).y).min(m.transform_point3(Vec3::new(c[0], 0.6, c[2])).y);
                        }
                        y
                    };
                    let (mut up, mut down) = (0.0f32, 1.0f32);
                    hang(q, down);
                    if clear(q, &self.rest) < 0.3 * k {
                        for _ in 0..6 {
                            let mid = (up + down) * 0.5;
                            hang(q, mid);
                            if clear(q, &self.rest) < 0.3 * k { down = mid } else { up = mid }
                        }
                        hang(q, up);
                    }
                }
            }
            Stance::Climb => {
                // the ladder drives the cycle, so hands really land on rungs
                let c = (d.pos.y / 0.66).rem_euclid(1.0);
                q.shift = Vec3::new((c * TAU).sin() * 0.6 * k, -1.6 * k, 1.8 * k);
                q.rot[B::Pelvis.i()] = euler([2.0, 5.0 * (c * TAU).cos(), 3.0 * (c * TAU).sin()]);
                q.rot[B::Spine.i()] = euler([3.0, -5.0 * (c * TAU).cos(), 0.0]);
                let mut fr = Frames::solve(&self.rest, q);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let saw = |p: f32| -> f32 { let p = p.fract(); if p < 0.65 { 1.0 - p / 0.65 } else { ease((p - 0.65) / 0.35) } };
                    let hy = s.shoulder * 0.98 + saw(c + 0.5 * i as f32) * 9.5 * k;
                    self.reach(q, &mut fr, side, Vec3::new(side * 4.6 * k, hy, -7.0 * k), 1.0, P::Out, 1.0, A::Tgt);
                    let fy = 2.0 * k + saw(c + 0.5 * i as f32 + 0.5) * 8.5 * k;
                    let [th, sh, ft, _] = B::leg(side);
                    let l = limb(fr.pos(th), Vec3::new(side * 3.2 * k, fy + s.leg_at(side).ankle, -3.4 * k), Vec3::new(side * 0.5, 0.1, -1.0), self.rest.at(sh) - self.rest.at(th), self.rest.at(ft) - self.rest.at(sh), true);
                    q.rot[th.i()] = fr.rot(B::Pelvis).inverse() * l.upper;
                    q.rot[sh.i()] = l.upper.inverse() * l.lower;
                    q.rot[ft.i()] = l.lower.inverse() * rx(-6.0);
                }
                fr = Frames::solve(&self.rest, q);
                self.look(q, &fr, dt, d, [-12.0, 0.0, 0.0], Vec3::ZERO);
            }
            Stance::Swim => {
                let t = self.clock * (2.2 + 1.6 * mv);
                let flat = 66.0 * mv;
                q.shift = Vec3::new(0.0, -4.0 * k + t.sin() * 0.8 * k, 0.0);
                q.rot[B::Pelvis.i()] = euler([flat, 0.0, 5.0 * (t * 0.5).sin()]);
                q.rot[B::Spine.i()] = euler([-6.0 * mv, 0.0, 0.0]);
                q.rot[B::Neck.i()] = euler([-22.0 * mv, 0.0, 0.0]);
                q.rot[B::Head.i()] = euler([-26.0 * mv, 0.0, 0.0]);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let [_, ua, fa, ..] = B::arm(side);
                    let [th, sh, ft, _] = B::leg(side);
                    let a = (t + 0.2).sin();
                    // breaststroke when moving, sculling when not
                    q.rot[ua.i()] = rz(side * (55.0 + 32.0 * a)) * rx(70.0 + 45.0 * mv * t.cos());
                    q.rot[fa.i()] = rx(38.0 - 26.0 * a);
                    let kick = (t * 1.6 + PI * i as f32).sin();
                    q.rot[th.i()] = rx(14.0 + kick * 20.0) * rz(side * 7.0);
                    q.rot[sh.i()] = rx(-24.0 + kick * 16.0);
                    q.rot[ft.i()] = rx(-42.0);
                }
            }
            Stance::Down if self.reels.prone => {
                self.face_down(q, d, br * 0.3);
                self.grounded(q, d);
            }
            Stance::Lie | Stance::Down => {
                let down = st == Stance::Down;
                q.shift = Vec3::new(0.0, d.seat * 32.0 + s.torso(17.0).hb + 0.5 * k - hip_rest, -4.0 * k);
                q.rot[B::Pelvis.i()] = euler([-90.0, if down { 14.0 } else { 0.0 }, if down { 9.0 } else { 0.0 }]);
                q.rot[B::Chest.i()] = euler([-1.0 - 1.3 * br * if down { 0.2 } else { 1.0 }, if down { 12.0 } else { 0.0 }, 0.0]);
                q.rot[B::Neck.i()] = euler([if down { 2.0 } else { 9.0 }, if down { 24.0 } else { 7.0 }, 5.0]);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let [th, sh, ft, _] = B::leg(side);
                    q.rot[th.i()] = rz(side * if down { [13.0, 5.0][i] } else { 4.0 }) * rx(if down { [16.0, 2.0][i] } else { 3.0 });
                    q.rot[sh.i()] = rx(if down { [-34.0, -6.0][i] } else { -6.0 });
                    q.rot[ft.i()] = rx(-28.0) * ry(side * -16.0);
                }
                if s.born.is_some() { self.on_the_back(q, d); }
                // arms lie where they fall, or a sleeper's hand lies on the belly
                let mut fr = Frames::solve(&self.rest, q);
                let bed = d.seat * 32.0 + if s.born.is_some() { 1.5 } else { 1.0 } * k;
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let at = if !down && i == 0 {
                        self.anchor(A::Belly, [0.0, 0.0, -0.6], side, &fr, d, &|p| p)
                    } else {
                        let o = if !down { [3.0, -14.5] } else if i == 0 { [12.5, 5.0] } else { [9.0, -11.5] };
                        let p = fr.pos(B::arm(side)[1]) + fr.rot(B::Chest) * Vec3::new(side * o[0], o[1], 0.0) * k;
                        Vec3::new(p.x, bed, p.z)
                    };
                    self.reach(q, &mut fr, side, at, 1.0, if down { P::Up } else if i == 0 { P::Me } else { P::Down }, 0.25, if !down && i == 0 { A::Belly } else { A::Tgt });
                }
                self.grounded(q, d);
            }
            Stance::Side => {
                q.shift = Vec3::new(0.0, d.seat * 32.0 + s.torso(17.0).hw * 0.98 - hip_rest, -4.0 * k);
                q.rot[B::Pelvis.i()] = rx(90.0) * ry(90.0);
                q.rot[B::Spine.i()] = euler([13.0 + br, 0.0, -4.0]);
                q.rot[B::Chest.i()] = euler([12.0 + br, 0.0, -4.0]);
                q.rot[B::Neck.i()] = euler([14.0, 0.0, -9.0]);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let [_, ua, fa, ..] = B::arm(side);
                    let [th, sh, ft, _] = B::leg(side);
                    q.rot[ua.i()] = rx([66.0, 52.0][i]) * rz(side * 4.0);
                    q.rot[fa.i()] = rx([96.0, 70.0][i]);
                    q.rot[th.i()] = rx([58.0, 38.0][i]);
                    q.rot[sh.i()] = rx([-74.0, -56.0][i]);
                    q.rot[ft.i()] = rx(-22.0);
                }
                if s.born.is_some() { self.on_the_side(q, d); }
                self.grounded(q, d);
            }
            Stance::Fall => {
                let t = self.clock * 9.0;
                q.rot[B::Pelvis.i()] = euler([-6.0, 0.0, 0.0]);
                q.rot[B::Spine.i()] = euler([10.0, 0.0, 4.0 * t.sin()]);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let [_, ua, fa, ..] = B::arm(side);
                    let [th, sh, ft, _] = B::leg(side);
                    let o = PI * i as f32;
                    // the reference holds its arms straight out when it leaves the ground
                    q.rot[ua.i()] = rz(side * (84.0 + 14.0 * (t + o).sin())) * rx(14.0 * (t + o).cos());
                    q.rot[fa.i()] = rx(16.0 + 10.0 * (t + o).sin());
                    q.rot[th.i()] = rx(12.0 + 15.0 * (t * 0.7 + o).sin()) * rz(side * 5.0);
                    q.rot[sh.i()] = rx(-26.0 + 12.0 * (t * 0.7 + o).cos());
                    q.rot[ft.i()] = rx(-24.0);
                }
                let fr = Frames::solve(&self.rest, q);
                self.look(q, &fr, dt, d, [14.0, 0.0, 0.0], Vec3::ZERO);
            }
            Stance::Hang => {
                // weight on the wrists: ribs lift, legs search for the floor
                let t = self.clock * 1.5;
                let tug = self.act == Act::Struggle;
                let u = if tug { self.clock * 7.0 } else { t };
                let am = if tug { 1.0 } else { 0.25 };
                q.shift = Vec3::new((u * 0.5).sin() * 1.2 * k * am, 0.0, 0.0);
                q.rot[B::Pelvis.i()] = euler([4.0 * u.cos() * am, 12.0 * (u * 0.7).sin() * am, 6.0 * u.sin() * am]);
                q.rot[B::Spine.i()] = euler([-5.0 + 7.0 * u.sin() * am, 0.0, -5.0 * u.sin() * am]);
                q.rot[B::Chest.i()] = euler([-4.0 + br, -8.0 * (u * 0.7).sin() * am, 0.0]);
                for i in 0..2 {
                    let side = if i == 0 { -1.0f32 } else { 1.0 };
                    let [th, sh, ft, _] = B::leg(side);
                    let o = PI * i as f32;
                    q.rot[th.i()] = rx(5.0 + 28.0 * (u + o).sin().max(0.0) * am);
                    q.rot[sh.i()] = rx(-10.0 - 42.0 * (u + o).sin().max(0.0) * am);
                    q.rot[ft.i()] = rx(-34.0);
                }
                let mut fr = Frames::solve(&self.rest, q);
                for side in [-1.0f32, 1.0] {
                    self.reach(q, &mut fr, side, Vec3::from(WRISTS_UP) * Vec3::new(side, 1.0, 1.0) * s.h, 1.0, P::In, 0.85, A::Tgt);
                }
                fr = Frames::solve(&self.rest, q);
                self.look(q, &fr, dt, d, [if tug { -6.0 } else { 20.0 }, 0.0, 0.0], Vec3::ZERO);
            }
            Stance::Held => self.held_pose(q, dt, d),
            _ => self.goes(q, st, dt, d, v),
        }
        if d.make.is_some() && matches!(st, Stance::Lie | Stance::Side) {
            self.benched(q);
        }
    }

    fn secondary(&mut self, dt: f32, d: &Drive) {
        let s = &self.shape;
        let k = s.s;
        let fr = &self.frames;
        let hh = s.head_h / 13.0;
        let mut caps = Vec::with_capacity(8);
        let up = fr.rot(B::Head) * Vec3::Y;
        let hc = fr.pos(B::Head);
        caps.push(Cap { a: hc + up * 3.0 * hh, b: hc + up * 8.0 * hh, r: s.head_w * 0.56 });
        if self.has_trunk() {
            caps.push(Cap { a: fr.pos(B::Chest), b: fr.pos(B::Neck), r: s.torso(4.0).hb + 1.4 * k });
            caps.push(Cap { a: fr.pos(B::Pelvis), b: fr.pos(B::Chest), r: s.torso(11.0).hb + 1.2 * k });
        }
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            if !self.has_leg(i) {
                continue;
            }
            let [t, sh, f, _] = B::leg(side);
            caps.push(Cap { a: fr.pos(t), b: fr.pos(sh), r: s.leg(side, 6.0).hf + 1.1 * k });
            caps.push(Cap { a: fr.pos(sh), b: fr.pos(f), r: s.leg(side, 16.0).hf + 0.9 * k });
        }
        let yaw = Quat::from_rotation_y(d.yaw);
        let (sits, kneels) = self.grip.as_ref().map_or((false, None), |g| (g.sits(), g.kneels()));
        let (rest, pose, frames) = (&self.rest, &mut self.pose, &mut self.frames);
        if s.born.is_none() {
            // (this works out every bone anew that comes after the ones it is about. So nobody who was born goes through it: what swings on them comes last, `swing`)
            self.chains.step(rest, pose, frames, d.pos, yaw, &caps, d.wind, dt);
        }
        if let Some(c) = &mut self.cloth {
            let bed = d.seat * 32.0;
            let on = match d.stance {
                Stance::Sit if self.sit.x > 0.5 => Under { floor: 0.0, seat: Some((bed, frames.pos(B::ShinL).z.max(frames.pos(B::ShinR).z) + 5.0 * k, 9.0 * k)), laid: 1.0, ..Default::default() },
                Stance::Floor => Under { laid: 1.0, ..Default::default() },
                Stance::Lie => Under { floor: bed, laid: 1.0, ..Default::default() },
                Stance::Side | Stance::Down => Under { floor: bed, ..Default::default() },
                // (in a machine as well, if there is a seat there, or a floor on which they kneel)
                Stance::Held if kneels.is_some() => Under { floor: kneels.unwrap_or(0.0), laid: 1.0, held: true, far: self.far, ..Default::default() },
                Stance::Held if sits => Under { floor: -999.0, seat: Some((frames.pos(B::Pelvis).y - s.torso(18.0).hb * 0.55 - 1.2 * k, frames.pos(B::ShinL).z.max(frames.pos(B::ShinR).z) + 5.0 * k, 9.0 * k)), laid: 1.0, held: true, far: self.far },
                Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang | Stance::Held => Under { floor: -999.0, held: d.stance == Stance::Held, far: self.far, ..Default::default() },
                _ => Under::default(),
            };
            c.step(rest, frames, &on, d.pos, yaw, d.vel, d.wind, dt);
        }
        self.swing(dt, d);
    }

    /// Hair, braids, sashes, capes, earrings: whatever swings on whoever was born.
    fn swing(&mut self, dt: f32, d: &Drive) {
        if self.strands.is_empty() {
            return;
        }
        let floor = match d.stance {
            // (nobody who climbs, swims, falls or hangs has a floor; and whoever lies on something has that)
            Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang | Stance::Held | Stance::Haul => -999.0,
            Stance::Lie | Stance::Side | Stance::Down => d.seat * 32.0,
            _ => ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.3).0 - d.pos.y).clamp(-1.5, 0.3) * 32.0,
        };
        let air = strand::Air { wind: d.wind, floor, wet: d.stance == Stance::Swim, far: self.far };
        self.strands.step(&self.rest, &mut self.frames, d.pos, Quat::from_rotation_y(d.yaw), &air, dt);
    }
    /// The bars over their eyes and the brows go where the painted ones go: as their face is now, or as it was when it was last painted.
    pub fn features(&mut self, as_: Option<&FaceState>) {
        if let Some(b) = &self.shape.born {
            crate::body::folk::lift(b, &self.rest, &mut self.frames, as_.unwrap_or(&self.face));
        }
    }

    /// How far out a breath is just now: -1 all the way in .. 1 all the way out.
    pub fn breathes(&self) -> f32 {
        self.breath.sin()
    }
    /// Settle the face: emotion, speech, blinks.
    fn express(&mut self, dt: f32, d: &Drive) {
        let mut g = expr::face(&d.mood, &d.signs);
        // speech opens the mouth in syllables, with pauses
        self.talk_t += dt;
        if d.talk > 0.02 {
            let t = self.talk_t;
            let syl = (t * 13.0).sin() * 0.5 + (t * 8.3 + 1.0).sin() * 0.35 + (t * 21.0).sin() * 0.15;
            let phrase = ((t * 0.9).sin() + (t * 0.37 + 2.0).sin()) > -0.9;
            let goal = if phrase { (0.32 + 0.5 * syl).clamp(0.0, 1.0) * (0.45 + 0.55 * d.talk) } else { 0.0 };
            self.mouth += (goal - self.mouth) * (1.0 - (-dt / 0.03).exp());
            g.wide = (g.wide + 0.3 * (t * 6.1).sin()).clamp(0.05, 1.0);
        } else {
            self.mouth *= (-dt / 0.05).exp();
        }
        g.open = g.open.max(self.mouth);
        match self.act {
            Act::Laugh | Act::Cheer | Act::Leap | Act::Bounce | Act::FistPump => {
                g.open = g.open.max(0.75);
                g.smile = 0.9;
                g.wide = 0.75;
                g.lid = [0.0; 2];
            }
            Act::Giggle => g.lid = [0.05; 2],
            Act::Yawn => {
                let w = (PI * (self.act_t / 2.8)).sin().max(0.0);
                g.open = g.open.max(w);
                g.wide = 0.15;
                g.lid = [1.0 - w; 2];
                g.tears = g.tears.max(0.2 * w);
            }
            Act::Eat => g.open = (self.act_t * 9.0).sin().max(0.0) * 0.4,
            Act::Drink => {
                if (0.8..2.0).contains(&self.act_t) {
                    g.lid = [0.35; 2];
                    g.open = 0.25;
                }
            }
            Act::Vomit | Act::Cough => {
                g.open = g.open.max(0.7);
                g.lid = [0.12; 2];
                g.squint = [0.8; 2];
            }
            Act::CallHelp | Act::Rage | Act::Wail => {
                g.open = 0.95;
                g.wide = 0.5;
                if self.act == Act::Wail {
                    g.lid = [0.05; 2];
                    g.tears = 1.0;
                }
            }
            Act::Despair | Act::WipeTears | Act::HideFace | Act::HoldHead => {
                g.lid = [0.08; 2];
                g.tears = g.tears.max(0.7);
                if self.act == Act::Despair {
                    g.open = g.open.max(0.35 + 0.4 * (self.act_t * TAU / 1.3).sin().max(0.0));
                }
            }
            Act::Gasp => {
                g.open = g.open.max(0.8);
                g.lid = [1.3; 2];
            }
            Act::Retch => {
                g.open = g.open.max(0.6);
                g.squint = [0.9; 2];
                g.lid = [0.2; 2];
            }
            Act::Pray => g.lid = [0.0; 2],
            // (and the brow over the other one goes up)
            Act::Wink if (0.22..0.62).contains(&self.act_t) => {
                let i = 1 - self.kicks();
                (g.lid[i], g.squint[i], g.brow[1 - i]) = (0.0, 0.9, 0.7);
                g.smile = g.smile.max(0.55);
            }
            _ => {}
        }
        if matches!(d.stance, Stance::Lie | Stance::Side) && !d.signs.dead && d.gaze.is_none() {
            g.lid = [0.0; 2]; // asleep
            g.smile = 0.05;
            g.open = 0.0;
        }

        // blinks: a pair now and then, rarer while staring in fear
        self.next_blink -= dt;
        let mut takes = 0.15;
        if self.next_blink < 0.0 && !d.signs.dead {
            self.blink = 0.15;
            let dice = self.rng.f32();
            let base = 2.2 + 3.6 * dice;
            self.next_blink = if self.rng.chance(0.16) { 0.22 } else { base * (1.0 + 1.6 * d.mood.fear) / (1.0 + d.signs.tired) };
            if let Some(m) = d.make {
                (self.next_blink, self.blink) = Animator::blinks(m, dice, self.next_blink < 0.3);
            }
        }
        if let Some(m) = d.make {
            takes = Animator::blinks(m, 0.0, false).1;
        }
        if d.signs.awe > 0.5 || d.signs.dread > 0.8 {
            self.blink = 0.0;
        }
        if d.signs.hollow && self.next_blink > 0.3 {
            // (now and then it remembers, and then it does it twice)
            self.blink = 0.0;
            self.next_blink = self.next_blink.max(9.0 + 8.0 * self.rng.f32() * (self.next_blink < 4.0) as u8 as f32) - dt * 0.4;
        }
        self.blink = (self.blink - dt).max(0.0);
        let shut = if self.blink > 0.0 { (PI * (self.blink / takes).min(1.0)).sin().powf(0.6) } else { 0.0 };

        let f = &mut self.fs;
        let r = |tau: f32| 1.0 - (-dt / tau).exp();
        let (q, sl) = (r(0.055), r(0.25));
        for i in 0..2 {
            f.lid[i] += (g.lid[i] - f.lid[i]) * q;
            f.squint[i] += (g.squint[i] - f.squint[i]) * q;
            f.brow[i] += (g.brow[i] - f.brow[i]) * q;
            f.furrow[i] += (g.furrow[i] - f.furrow[i]) * q;
            f.pupil[i] += (g.pupil[i] - f.pupil[i]) * sl;
            f.bruise[i] = g.bruise[i];
            f.ruined[i] = g.ruined[i];
        }
        f.smile += (g.smile - f.smile) * q;
        f.wide += (g.wide - f.wide) * q;
        f.open += (g.open - f.open) * r(0.03);
        f.teeth += (g.teeth - f.teeth) * q;
        f.smirk += (g.smirk - f.smirk) * q;
        for (a, b) in [(&mut f.blush, g.blush), (&mut f.tears, g.tears), (&mut f.sweat, g.sweat), (&mut f.pallor, g.pallor), (&mut f.cyanosis, g.cyanosis), (&mut f.tired, g.tired)] {
            *a += (b - *a) * sl;
        }
        f.jaundice = g.jaundice;
        f.dirt = g.dirt;
        f.nosebleed = g.nosebleed;
        f.mouth_blood = g.mouth_blood;
        f.glint = g.glint;
        f.clock = self.clock;
        self.face = *f;
        let g = &mut self.face;
        for e in &mut g.gaze {
            e[1] = (e[1] - 0.35 * d.signs.scorn + 0.3 * d.signs.awe).clamp(-1.0, 1.0);
        }
        if d.signs.current > 0.5 && !d.signs.dead {
            // eight times a second: wide open with nobody behind them, and screwed shut
            for e in &mut g.gaze {
                e[1] = 1.0;
            }
            // (a lid with a motor to it is hardly ever all the way down: it flies up again, and there is only the lamp)
            let made = self.works.is_some();
            if (self.clock * 8.3).fract() + 0.18 * (self.clock * 31.0).sin() > if made { 0.92 } else { 0.5 } {
                (g.lid, g.squint, g.brow, g.furrow, g.smile) = ([0.0; 2], [1.0; 2], [-0.6; 2], [1.0; 2], -0.5);
            } else if made {
                // (and nobody shuts their eyes for pain in there. What does that is wired to something else)
                (g.lid, g.squint, g.brow) = ([1.25; 2], [0.0; 2], [0.8; 2]);
            }
            if made && (self.clock * 0.83).fract() < 0.45 {
                // what there is of a mouth is as wide as it goes
                (g.open, g.teeth, g.wide) = (1.0, 0.0, 0.6);
            }
        }
        if shut > 0.0 {
            for l in &mut self.face.lid {
                *l *= 1.0 - shut;
            }
        }
        if self.works.is_some() {
            let k = self.lids();
            for l in &mut self.face.lid {
                *l *= k;
            }
            self.face.power = self.glows();
            if d.signs.current > 0.5 && !d.signs.dead {
                // more than it was wired for: white, and out, and white
                let t = self.clock * if reel::CALM.load(std::sync::atomic::Ordering::Relaxed) { 0.12 } else { 1.0 };
                self.face.power = if (t * 7.1).fract() < 0.20 { 0.25 } else { 1.72 + 0.28 * (t * 23.0).sin() };
            }
        }
        self.own_face();
        self.cries(d);
        self.signs_for_mask = d.signs;
        self.masked();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::shape::Condition;
    use crate::genome::*;

    fn someone() -> Animator {
        let mut r = Rng::new(3);
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut r));
        Animator::new(Shape::new(&p, &Condition::natural(&p, 25.0)), Style::default(), true, 1)
    }
    fn drive<'a>(g: Ground<'a>) -> Drive<'a> {
        Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None,
            mood: Mood::default(), signs: Signs { light: 1.0, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45,
            wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: g,
        }
    }

    #[test]
    fn a_chain_comes_out_from_under_the_chin() {
        let mut a = someone();
        let r = a.shape.neck_r;
        let ring = Vec3::Y * 0.55 * r + crate::world::things::collar_ring(r);
        let mut was = None::<Vec3>;
        let mut inside = 0;
        for deg in 0..=60 {
            a.pose.rot[B::Head.i()] = Quat::from_rotation_x(-(deg as f32).to_radians());
            a.frames = Frames::solve(&a.rest, &a.pose);
            let plain = a.frames.0[B::Neck.i()].transform_point3(ring);
            let p = a.below_chin(ring);
            inside += a.in_head(plain, 0.0) as i32;
            assert!(!a.in_head(p, 0.0), "head bowed by {deg}: it is inside the head");
            // in front of the body, and no further down than it has to be
            assert!(p.z < -a.shape.torso(3.0).hf && p.y > a.shape.waist, "head bowed by {deg}: {p:?}");
            if let Some(w) = was {
                assert!((p - w).length() < 1.0, "it jumps when the head is bowed by {deg}: {w:?} to {p:?}");
            }
            was = Some(p);
        }
        assert!(inside > 10, "a bowed head did come down over it");
    }

    #[test]
    fn planted_feet_do_not_slide_or_float() {
        for speed in [0.8f32, 1.4, 3.6] {
            let mut a = someone();
            // a gentle slope
            let g = |_x: f32, z: f32, _y: f32| (-z * 0.12, Vec3::new(0.0, 1.0, 0.12).normalize());
            let mut d = drive(&g);
            d.vel = Vec3::new(0.0, 0.12 * speed, -speed);
            let mut last = [None::<Vec3>; 2];
            let mut worst = 0.0f32;
            for f in 0..600 {
                let dt = 1.0 / 60.0;
                d.pos += d.vel * dt;
                d.pos.y = g(0.0, d.pos.z, 0.0).0;
                a.update(dt, &d);
                for i in 0..2 {
                    let ft = a.feet[i];
                    if !ft.swing && f > 90 {
                        if let Some(p) = last[i] {
                            worst = worst.max((ft.pos - p).length());
                        }
                        // the visible sole must be where the planner put it; the toe
                        // legitimately rides about 7 cm up at the instant of heel strike
                        let toe = a.frames.pos(if i == 0 { B::ToeL } else { B::ToeR });
                        let w = d.pos + Quat::from_rotation_y(d.yaw) * toe / 32.0;
                        let ground = g(0.0, w.z, 0.0).0;
                        assert!((w.y - ground).abs() < 0.085 + 0.01 * speed, "toe {} off the ground at {speed} m/s", w.y - ground);
                        last[i] = Some(ft.pos);
                    } else {
                        last[i] = None;
                    }
                }
            }
            assert!(worst < 1e-4, "slid {worst} m in a frame");
        }
    }

    /// A stutter, a shove, a gardener's hand: the body must not sag after its own feet.
    #[test]
    fn a_long_frame_does_not_drag_the_legs() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        for (speed, gap) in [(1.3f32, 0.6f32), (1.3, 1.0), (4.5, 0.5), (0.0, 0.3)] {
            let mut a = someone();
            let mut d = drive(&g);
            d.vel = Vec3::new(speed, 0.0, 0.0);
            d.yaw = -std::f32::consts::FRAC_PI_2;
            for _ in 0..90 {
                d.pos += d.vel / 60.0;
                a.update(1.0 / 60.0, &d);
            }
            let mut tall = 99.0f32;
            for _ in 0..90 {
                d.pos += d.vel / 60.0;
                a.update(1.0 / 60.0, &d);
                tall = tall.min(a.frames.pos(B::Pelvis).y);
            }
            let mut low = tall;
            for f in 0..40 {
                d.pos += d.vel * gap + if speed == 0.0 && f % 5 == 0 { Vec3::new(0.0, 0.0, 1.5) } else { Vec3::ZERO };
                a.update(0.25, &d);
                low = low.min(a.frames.pos(B::Pelvis).y);
            }
            assert!(low > tall * 0.88, "at {speed} m/s with {gap} s between frames the hips fall from {tall:.1} to {low:.1}");
        }
    }

    #[test]
    fn every_action_solves_in_every_stance() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = someone();
        for st in [Stance::Stand, Stance::Crouch, Stance::Crawl, Stance::Climb, Stance::Swim, Stance::Sit, Stance::Floor, Stance::Kneel, Stance::Lie, Stance::Side, Stance::Fall, Stance::Hang, Stance::Down, Stance::Haul, Stance::Trot, Stance::Head, Stance::Held] {
            for act in Act::ALL {
                let mut d = drive(&g);
                d.stance = st;
                d.act = *act;
                d.tgt = Some(Vec3::new(0.1, 0.9, -0.5));
                d.gaze = Some(Vec3::new(2.0, 1.0, -1.0));
                for _ in 0..12 {
                    a.update(1.0 / 30.0, &d);
                }
                for (i, m) in a.frames.0.iter().enumerate() {
                    let t: Vec3 = m.translation.into();
                    assert!(t.is_finite() && t.length() < 160.0, "{st:?} {act:?} {} {t}", NAMES[i]);
                }
            }
        }
    }

    /// However low somebody is brought, the ground is where they stop.
    #[test]
    fn no_feeling_puts_anybody_through_the_floor() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut bad = vec![];
        for s in crate::life::passion::SHOWS {
            let mut a = someone();
            let mut d = drive(&g);
            d.mood.add(s.feel, 1.0);
            for _ in 0..30 {
                a.update(1.0 / 30.0, &d);
            }
            (d.act, d.stance) = (s.act, s.stance);
            let (hh, hw) = (a.shape.head_h, a.shape.head_w * 0.5);
            // how deep, and when, for the head and for each hand
            let mut low = [(9.0f32, 0.0f32); 3];
            for f in 0..(s.secs.1.min(8.0) * 30.0) as i32 {
                a.update(1.0 / 30.0, &d);
                let t = f as f32 / 30.0;
                let m = a.frames.0[B::Head.i()];
                let head = [0.6, hh].into_iter().flat_map(|y| [-hw, hw].into_iter().flat_map(move |x| [-hw, hw].map(|z| Vec3::new(x, y, z)))).map(|c| m.transform_point3(c).y).fold(99.0, f32::min);
                let hands = [a.grip(false), a.grip(true)].map(|m| m.translation.y);
                for (l, y) in low.iter_mut().zip([head, hands[0], hands[1]]) {
                    if y < l.0 {
                        *l = (y, t);
                    }
                }
            }
            if low[0].0 < -0.6 || low[1].0 < -1.0 || low[2].0 < -1.0 {
                bad.push(format!("{:?} {:?} ({}): head {:.1} at {:.1} s, hands {:.1} and {:.1}", s.act, s.stance, s.feel, low[0].0, low[0].1, low[1].0, low[2].0));
            }
        }
        assert!(bad.is_empty(), "in texels, 32 to the metre:\n  {}", bad.join("\n  "));
    }

    /// Long hair hangs off a hanging head, and does not stand up from it like a flag.
    #[test]
    fn hair_falls_when_they_bend_over() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = strand::tests::with_a_tail();
        let mut d = drive(&g);
        for _ in 0..60 {
            a.update(1.0 / 60.0, &d);
        }
        // (how much lower the end of it is than where it is tied)
        let hangs = |a: &Animator| { let v: Vec<_> = a.strands.ends(&a.frames).into_iter().filter(|e| e.0 == B::Head).map(|e| e.1).collect(); assert!(!v.is_empty(), "there is a tail"); let tied = a.frames.pos(B::Head).y; v.iter().map(|p| tied - p.y).fold(f32::MIN, f32::max) };
        let up = hangs(&a);
        assert!(up > 0.5, "standing, it hangs: {up:.1}");
        (d.act, d.stance) = (Act::Despair, Stance::Crawl);
        for _ in 0..240 {
            a.update(1.0 / 60.0, &d);
        }
        let low = hangs(&a);
        assert!(low > -1.0, "bent over, the end of it is {:.1} texels above where it is tied", -low);
    }

    #[test]
    fn crawling_fits_under_one_block() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = someone();
        let mut d = drive(&g);
        d.stance = Stance::Crawl;
        d.vel = Vec3::new(0.0, 0.0, -0.8);
        for _ in 0..240 {
            d.pos += d.vel / 60.0;
            a.update(1.0 / 60.0, &d);
        }
        let hh = a.shape.head_h / 13.0;
        let mut top = 0.0f32;
        for (b, p) in [(B::Head, Vec3::new(0.0, 12.5 * hh, 0.0)), (B::Head, Vec3::new(0.0, 12.5 * hh, 6.0 * hh)), (B::Head, Vec3::new(0.0, 12.5 * hh, -6.0 * hh)), (B::Pelvis, Vec3::new(0.0, 0.0, a.shape.torso(17.0).hb)), (B::Chest, Vec3::new(0.0, 0.0, 3.0))] {
            top = top.max(a.frames.0[b.i()].transform_point3(p).y / 32.0);
        }
        assert!(top < 1.0, "{top} m tall while crawling");
    }

    #[test]
    fn eyes_converge_on_the_target() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = someone();
        let mut d = drive(&g);
        // to their right, slightly up
        d.gaze = Some(Vec3::new(1.0, 1.7, -1.2));
        for _ in 0..180 {
            a.update(1.0 / 60.0, &d);
        }
        let fwd = a.frames.rot(B::Head) * Vec3::NEG_Z;
        assert!(fwd.x > 0.3, "head turned {fwd}");
        let to = (d.gaze.unwrap() * 32.0 - a.eye_pos()).normalize();
        assert!(fwd.dot(to) > 0.88, "{}", fwd.dot(to));
        assert_eq!(a.want_turn, 0.0);
        d.gaze = Some(Vec3::new(0.3, 1.5, 3.0));
        for _ in 0..60 {
            a.update(1.0 / 60.0, &d);
        }
        assert!(a.want_turn != 0.0, "should ask the body to turn round");
    }

    /// What the head does not do of the way the eyes do: whoever was born, and however they stand or go, looks where whoever thinks for them says they look, as far round, as far down and as far
    /// up as that goes (`life::sense`), and does it once if they are ashamed, and not twice.
    #[test]
    fn what_the_head_leaves_the_eyes_do() {
        use crate::genome::{Genome, Pheno, Population, HUMAN};
        use crate::life::sense::{tips, ROUND};
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut bad = vec![];
        for (n, age) in [27.0f32, 44.0, 9.0, 71.0].into_iter().enumerate() {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), n % 2 == 0, &mut Rng::new(40 + n as u64)));
            let s = Shape::new(&p, &Condition::natural(&p, age));
            for (stance, seat, v) in [(Stance::Stand, 0.0, 0.0f32), (Stance::Stand, 0.0, 1.3), (Stance::Sit, 0.45, 0.0), (Stance::Crouch, 0.0, 0.6), (Stance::Crawl, 0.0, 0.42)] {
                let [down, up] = tips(stance);
                // (whoever is ashamed hangs their head besides, and does not get as far round with it)
                for (round, tip, shame) in [(0.0f32, 0.0f32, 0.9), (0.6, 0.0, 0.9), (0.4, -0.7, 0.9), (-1.0, 0.0, 0.0), (ROUND, 0.0, 0.0), (-ROUND, 0.0, 0.0), (0.0, down, 0.0), (0.0, up, 0.0), (0.9, -0.8, 0.0), (-1.2, up * 0.6, 0.0)] {
                    let mut a = Animator::new(s.clone(), Style::default(), true, n as u64);
                    let dir = Vec3::new(-round.sin() * tip.cos(), tip.sin(), -round.cos() * tip.cos());
                    let (mut pos, mut face, mut eyes) = (Vec3::ZERO, 0.0, 0.0);
                    for k in 0..150 {
                        let vel = Vec3::new(0.0, 0.0, -v);
                        pos += vel / 60.0;
                        let gaze = pos + (a.eye_pos() + dir * 60.0) / 32.0;
                        let mut d = Drive { pos, vel, stance, seat, gaze: Some(gaze), ..Drive::still(&g) };
                        (d.mood.shame, d.signs.averted) = (shame, true);
                        a.update(1.0 / 60.0, &d);
                        if k >= 90 {
                            let to = ((gaze - pos) * 32.0 - a.eye_pos()).normalize();
                            face += (a.frames.rot(B::Head) * Vec3::NEG_Z).angle_between(to).to_degrees() / 60.0;
                            eyes += a.glance().angle_between(to).to_degrees() / 60.0;
                        }
                    }
                    if eyes > 9.0 { bad.push(format!("somebody of {age}, {stance:?} at {v} m/s, {round:.2} round and {tip:.2} up: the face is {face:.0} degrees off, and the eyes still {eyes:.0}")); }
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }

    #[test]
    fn hands_reach_what_they_are_told_to() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = someone();
        let mut d = drive(&g);
        d.act = Act::HoldHands;
        d.tgt = Some(Vec3::new(0.25, 0.95, -0.30));
        for _ in 0..120 {
            a.update(1.0 / 60.0, &d);
        }
        let h: Vec3 = a.grip(true).translation.into();
        assert!((h / 32.0 - d.tgt.unwrap()).length() < 0.06, "{}", (h / 32.0 - d.tgt.unwrap()).length());
    }

    /// A shelf a little too far off is reached by bending, not by a longer arm.
    #[test]
    fn they_lean_in_to_reach() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        for tgt in [Vec3::new(0.1, 0.9, -0.52), Vec3::new(0.1, 0.5, -0.48), Vec3::new(0.0, 1.0, -0.55)] {
            let mut a = someone();
            let mut d = drive(&g);
            d.act = Act::HoldHands;
            d.tgt = Some(tgt);
            let mut last = 0.0;
            for f in 0..200 {
                a.update(1.0 / 60.0, &d);
                if f > 150 {
                    assert!((a.bow.x - last).abs() < 0.25, "swaying: {} then {}", last, a.bow.x);
                }
                last = a.bow.x;
            }
            let h: Vec3 = a.grip(true).translation.into();
            assert!((h / 32.0 - tgt).length() < 0.09, "{tgt} missed by {} bent {}", (h / 32.0 - tgt).length(), a.bow.x);
            assert!(a.bow.x > 4.0, "{tgt}");
        }
    }

    #[test]
    fn a_kick_uses_the_foot() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = someone();
        let mut d = drive(&g);
        for _ in 0..30 {
            a.update(1.0 / 60.0, &d);
        }
        d.act = Act::Kick;
        d.tgt = Some(Vec3::new(0.0, 0.5, -0.9));
        let (mut far, mut other) = (0.0f32, 0.0f32);
        for _ in 0..26 {
            a.update(1.0 / 60.0, &d);
            far = far.max(-a.frames.pos(B::FootR).z);
            other = other.max(-a.frames.pos(B::FootL).z);
        }
        assert!(far > 14.0 && other < 6.0, "foot went {far:.1} texels, the other {other:.1}");
    }

    #[test]
    fn animating_a_crowd_is_cheap() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = someone();
        let mut d = drive(&g);
        d.vel = Vec3::new(0.0, 0.0, -1.4);
        d.act = Act::Gesture;
        let t = std::time::Instant::now();
        for _ in 0..2000 {
            a.update(1.0 / 60.0, &d);
        }
        let us = t.elapsed().as_secs_f32() * 1e6 / 2000.0;
        eprintln!("{us:.1} us per person per frame");
        assert!(us < 250.0);
    }
}
