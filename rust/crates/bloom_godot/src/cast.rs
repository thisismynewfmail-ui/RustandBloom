//! The visible cast: one doll for each person on stage.
//!
//! Bodies are modelled and painted on worker threads; the main thread only uploads
//! them, a few at a time, and poses them.

use crate::conv;
use crate::arms::Arm;
use crate::laps::fine;
use crate::milled::{Goer, Milled, Pieces};
use crate::parts::Bit;
use crate::rig::NpcRig;
use crate::terrain::BloomTerrain;
use crate::works::is_nobody;
use bloom_core::anim::clip::Act;
use bloom_core::anim::held::Tug;
use bloom_core::anim::links::Round;
use bloom_core::anim::own::About;
use bloom_core::anim::reel::{Reel, Woe};
use bloom_core::anim::servo::Make;
use bloom_core::anim::{laid, wield, Animator, Drive, Stance};
use bloom_core::body::build::{self, PersonLook, PersonMesh};
use bloom_core::body::real::{self, Grade};
use bloom_core::body::drape::{COLS, ROWS};
use bloom_core::body::skeleton::B;
use bloom_core::droid::{Gear, Lump, Seat};
use bloom_core::life::item::{self, What};
use bloom_core::life::live::{wrap, yaw_of, SWIVEL};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::mood::Mood;
use bloom_core::life::space;
use bloom_core::life::stage::Puppet;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::lit::{Air, Lit};
use bloom_core::world::{parts, things};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::MeshInstance3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

type Job = (Id, u64, Box<PersonLook>);
type Done = (Id, u64, Box<PersonLook>, Box<PersonMesh>);

/// Somebody who is to be made in the realism mode, and how finely. `again`: they are there already, and only too coarse or finer than anybody sees.
struct Wanted { id: Id, key: u64, look: Box<PersonLook>, grade: Option<Grade>, again: bool }
/// Whoever makes people in the realism mode (`bloom_core::body::real`). Somebody in blocks is made in two thousandths of a second, in whatever order one is asked for them. There it takes twenty times that, and two
/// hundred times if one is to look them in the face: so it is done for whoever is nearest first, and only as finely as they are seen.
struct Atelier {
    wanted: Vec<Wanted>,
    jobs: Sender<Wanted>,
    done: Receiver<(Wanted, Box<PersonMesh>)>,
    /// what everybody looks like of whom anything has been said, by the number of that: whatever is done after that has been said is of no use
    last: FxHashMap<Id, u64>,
    /// who is being made just now, and how many at once
    under: Vec<Id>,
    hands: usize,
    /// seconds until one looks again who has come nearer
    wait: f32,
}
impl Atelier {
    fn new() -> Atelier {
        let (jobs, rx) = unbounded::<Wanted>();
        let (tx, done) = unbounded();
        let hands = (std::thread::available_parallelism().map_or(4, |n| n.get()) / 2).clamp(1, 4);
        for _ in 0..hands {
            let (rx, tx) = (rx.clone(), tx.clone());
            bloom_core::crew::run("tailor", move || {
                while let Ok(w) = rx.recv() {
                    let m = real::as_finely(w.grade.unwrap_or(Grade::Far), || build::build(&w.look));
                    if tx.send((w, Box::new(m))).is_err() { return; }
                }
            });
        }
        Atelier { wanted: vec![], last: Default::default(), jobs, done, under: vec![], hands, wait: 0.0 }
    }
}
/// How finely somebody is made who stands so far off, metres, as they are seen on a middling screen; `was`: how finely they are (nobody is made anew for a step to and fro).
fn finely(far: f32, was: Option<Grade>, best: bool) -> Grade {
    let edge = |g: Grade| if was.is_some_and(|w| w >= g) { 1.3 } else { 1.0 };
    if best && far < 1.8 * edge(Grade::Near) { Grade::Near } else if far < 4.5 * edge(Grade::Street) { Grade::Street } else if far < 15.0 * edge(Grade::Far) { Grade::Far } else { Grade::Speck }
}
/// How finely somebody has been made; nothing, if they are as people are in the other mode.
fn graded(m: &PersonMesh) -> Option<Grade> {
    m.shape.born.as_ref().and_then(|b| b.real.as_ref()).and_then(|r| r.grade)
}

struct Doll {
    rig: Gd<NpcRig>,
    key: u64,
    /// how finely they are made, in the realism mode
    grade: Option<Grade>,
    was: Puppet,
    now: Puppet,
    /// when `now` arrived, seconds
    at: f64,
    hands: [Held; 2],
    /// the weapon in them, and what hangs on their back and at their hip
    arm: Arm,
    slung: [Arm; 2],
    lit: Lit,
    /// seconds since that was looked at
    stale: f32,
    owed: f32,
    beat: u32,
    /// frames since they came into the picture; and are they kept out of it just now, for they are drawn somewhere else?
    age: u32,
    hidden: bool,
    pub pos: Vec3,
    yaw: f32,
    vel: Vec3,
    /// from their own space to the world, metres: where they stand; or, of whoever is only a head, where the way that lies puts the
    /// rest of them (`anim::laid`)
    node: Affine3A,
    /// pieces of somebody in their hands; and what they have on that was somebody
    bits: [Bit; 2],
    plates: Vec<Bit>,
    /// where they last left a rut, of whoever goes about on something that turns, or on their belly
    rut: Option<Vec3>,
    collar: Option<Gd<MeshInstance3D>>,
    /// swelling out of a capsule: seconds since
    born: Option<f32>,
    /// until one looks again whether there is a wall before them, and for how many looks there has been one
    peek: f32,
    walled: u8,
    /// they cannot be seen themselves, but their shadow might be
    shade: bool,
    /// what a machine has made of them that has hold of them (`milled.rs`); and where it had them when it let go, and how long ago that was
    pieces: Pieces,
    freed: Option<(Affine3A, f32)>,
    /// where the room was of whatever had hold of them when they were worked out last: what is known of their joints is told in that
    room: Vec3,
    /// from the place by which something has them to their own space, as long as they are one of many
    far: Option<Affine3A>,
    /// where something holds them that has hold of them: their soles, if they stood up in it, and which way up they are
    soles: Option<Affine3A>,
}
impl Doll {
    fn new(rig: Gd<NpcRig>, key: u64, p: Puppet, at: f64) -> Doll {
        let node = Affine3A::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.pos);
        // (spread, so that not everybody is due in the same frame)
        let beat = if p.make.is_some() { p.id % 16 } else { p.id % 5 };
        Doll { rig, key, grade: None, was: p.clone(), at, hands: Default::default(), arm: Default::default(), slung: Default::default(), lit: Lit::default(), stale: 0.0, owed: 0.0, beat, age: 0, hidden: false, pos: p.pos, yaw: p.yaw, vel: Vec3::ZERO, node, plates: vec![], bits: Default::default(), rut: None, collar: None, born: None, peek: 0.0, walled: 0, shade: false, pieces: Default::default(), room: Vec3::ZERO, freed: None, far: None, soles: None, now: p }
    }
    /// Is this only a head, or a head on a trunk, that lies as it was put?
    fn lies(&self) -> bool {
        self.now.lie.is_some()
    }
    /// Were they put together, or born? (Whoever was born is as people are, and measured as people always were.)
    fn made(&self) -> bool {
        self.now.make.is_some()
    }
    /// How large their head is: across, from the end of the neck to the crown, and front to back, metres.
    fn skull(&self) -> Option<Vec3> {
        self.rig.bind().anim.as_ref().map(|a| laid::size(&a.shape))
    }
}

/// Where people in capsules are kept: far under the ground, one above another.
pub const SHELF: Vec3 = Vec3::new(0.0, -600.0, 0.0);
pub const SHELF_GAP: f32 = 2.1;
/// Seconds it takes to be drawn into a capsule, and to come out of one.
const IN: f32 = 0.42;
const OUT: f32 = 0.55;

/// Something carried in one hand.
#[derive(Default)]
pub struct Held {
    /// as it looks (`Stack::look`)
    id: u32,
    node: Option<Gd<MeshInstance3D>>,
}
impl Held {
    fn clear(&mut self) {
        if let Some(mut m) = self.node.take() {
            m.queue_free();
        }
        self.id = 0;
    }
    /// Show `id` in a grip of `rig`; 0 empties the hand.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, rig: &mut Gd<NpcRig>, id: u32, grip: &Affine3A, right: bool, terrain: &Gd<BloomTerrain>, light: &Lit, inset: Vector2, layer: u32) {
        if self.id != id {
            self.id = id;
            if let Some(mut m) = self.node.take() {
                m.queue_free();
            }
            if id != 0 {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&terrain.bind().item(id));
                m.set_instance_shader_parameter("inset", &inset.to_variant());
                if inset.y > 0.0 {
                    m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                }
                rig.add_child(&m);
                self.node = Some(m);
            }
        }
        if let Some(m) = &mut self.node {
            conv::layers(m, layer);
            m.set_transform(conv::xf(&in_hand(grip, id as u16, right), 1.0 / 32.0));
            conv::lit(m, light);
        }
    }
}

/// How much larger everything is on the screen than on a middling one, a thousand lines high, that shows a right angle of the world from top to bottom.
fn zoomed(on: &Gd<Node3D>) -> f32 {
    let Some(v) = on.get_viewport().filter(|_| real::on()) else { return 1.0 };
    let fov = v.get_camera_3d().map_or(75.0, |c| c.get_fov());
    (v.get_visible_rect().size.y * v.get_scaling_3d_scale() / 1080.0 / (fov.to_radians() * 0.5).tan()).clamp(0.3, 16.0)
}

/// How a hand closes on an item: 0 empty, 1 one-handed, 2 both.
pub fn grip_of(i: u16) -> u8 {
    if i == 0 { 0 } else if matches!(item::def(i).kind, What::Weapon(a) if a.two) || matches!(item::seat_of(i), Some(Seat::Head | Seat::Torso)) { 2 } else { 1 }
}

/// How far up the neck a collar rides, in neck-widths from where it leaves the shoulders.
const NECK: f32 = 0.55;

/// Someone the player is face to face with, while the rest of the world holds its breath.
#[derive(Clone, Debug)]
pub struct Scene {
    pub id: Id,
    /// seconds of speech left
    pub talk: f32,
    pub act: Act,
    pub act_t: f32,
    pub mood: Mood,
}

pub struct Cast {
    pub scene: Option<Scene>,
    /// whoever is being looked at in a small window of their own
    pub sitter: Id,
    /// whoever is being looked out of, if they are not the player: they are drawn as far as they can see themselves, and in every picture;
    /// and their shadow, which has a head: of whom, looking how, and the figure that throws it
    pub host: Id,
    shadow: Option<(Id, u64, Gd<NpcRig>)>,
    pub frozen: bool,
    dolls: FxHashMap<Id, Doll>,
    jobs: Sender<Job>,
    done: Receiver<Done>,
    /// the same for the realism mode, as soon as anybody wants it; and whether everybody here has been made for that mode
    atelier: Option<Atelier>,
    real: bool,
    /// how much trouble is to be taken over the picture (`sky.rs`)
    pub finery: usize,
    ready: FxHashMap<Id, (u64, Box<PersonLook>, Box<PersonMesh>)>,
    latest: Vec<Puppet>,
    clock: f64,
    pub wind: Vec3,
    /// what comes down on people, and where the sun is
    pub air: Air,
    /// nothing is in the way: the roofs are off, or one looks out of the middle of a rock
    pub bare: bool,
    /// footfalls since last asked: whose, where, how hard, and what the leg weighed (`Animator::stamp`), if that is worth hearing
    pub steps: Vec<(Id, Vec3, f32, f32)>,
    /// and the marks they leave: where, turned which way, how wide a foot
    pub prints: Vec<(Vec3, f32, f32)>,
    /// the player's own body, when a new one is ready
    pub mine: Option<(Box<PersonLook>, Box<PersonMesh>)>,
    /// people being drawn into capsules, and how far along it is
    going: Vec<(Doll, f32)>,
    /// those inside, body and all, so that they can step straight out again
    inside: FxHashMap<Id, Doll>,
    /// whoever is to go in when the next word comes from the simulation
    pub sucked: Vec<Id>,
    /// who is in the canister, in order
    pub kept: Vec<Id>,
    /// where the capsule is: the player's hand
    pub palm: Vec3,
    /// whoever is between somebody's hands, and whose; and which pieces of somebody people have in theirs, left and right
    pub borne: FxHashMap<Id, Id>,
    pub bears: FxHashMap<Id, [Option<Lump>; 2]>,
    /// which things they have there that somebody has been made into; and where the lamps among those are seen to be, by their number
    pub goods: FxHashMap<Id, crate::goods::Pair>,
    pub plates: FxHashMap<Id, crate::goods::Worn>,
    pub lamps: FxHashMap<u32, Vec3>,
    /// what those in the canister are put together out of, who were put together
    pub makes: FxHashMap<Id, Make>,
    /// whom the player has between their own hands, and where they are seen to be: they are drawn with the arms (`palms.rs`)
    pub palmed: Option<(Id, Affine3A)>,
    /// whoever sits in something that runs on them, or is just being put into it or taken out: where the end of their neck is there, what is done to their
    /// face, and whether it keeps still (`heads.rs`)
    pub set: FxHashMap<Id, (Affine3A, bloom_mill::body::Mask, bool)>,
    /// whoever a machine of the works has hold of: where that stands, how it has them just now, and which parts of them it has taken off (`milled.rs`). Whoever runs the machines
    /// says so before people are drawn, in every picture anew; who is not in here any more has been let go of. And where the joints of each of them have got to since, in the room of that
    /// machine: it wants to know that for its next picture
    pub milled: FxHashMap<Id, Milled>,
    /// whoever is somewhere in there where nobody sees them: in somebody else's block
    pub veiled: rustc_hash::FxHashSet<Id>,
    /// whoever is held already, and is not to be seen yet
    pub unseen: rustc_hash::FxHashSet<Id>,
    /// whoever is one of many just now, and is drawn with them by somebody else (`works_many.rs`): by what something has them, in the world
    pub many: FxHashMap<Id, Affine3A>,
    /// whoever hangs so far off in a great hall that they need no doll as long as they have none (`great_far.rs`): said anew for every picture
    pub spare: rustc_hash::FxHashSet<Id>,
    /// from where one looked in the last picture
    from: Vec3,
    pub bodies: FxHashMap<Id, bloom_mill::body::Body>,
    /// where something has rolled or been dragged since last asked: from, to, and how broad
    pub ruts: Vec<(Vec3, Vec3, f32)>,
    /// who wears iron, and what it looks like round a neck of each thickness
    pub shackled: Vec<Id>,
    hoops: FxHashMap<u32, Gd<godot::classes::ArrayMesh>>,
}

impl Cast {
    pub fn new() -> Cast {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, done) = unbounded::<Done>();
        for _ in 0..2 {
            let (rx, tx) = (rx.clone(), tx.clone());
            bloom_core::crew::run("tailor", move || {
                while let Ok((id, key, look)) = rx.recv() {
                    let mut m = build::build(&look);
                    if look.droid.is_some() {
                        // (their shells are painted twice as fine as cloth, and a head by itself uses a corner of all that)
                        if let Some(c) = parts::cropped(&m.atlas, &mut m.body) {
                            m.atlas = c;
                        }
                    }
                    if tx.send((id, key, look, Box::new(m))).is_err() {
                        return;
                    }
                }
            });
        }
        Cast { atelier: None, real: real::on(), finery: 2, scene: None, sitter: 0, host: 0, shadow: None, frozen: false, bare: false, dolls: Default::default(), jobs, done, ready: Default::default(), spare: Default::default(), latest: vec![], clock: 0.0, wind: Vec3::ZERO, air: Air::default(), steps: vec![], prints: vec![], mine: None, going: vec![], inside: Default::default(), sucked: vec![], kept: vec![], palm: Vec3::ZERO, borne: Default::default(), bears: Default::default(), goods: Default::default(), plates: Default::default(), lamps: Default::default(), makes: Default::default(), palmed: None, set: Default::default(), milled: Default::default(), veiled: Default::default(), unseen: Default::default(), many: Default::default(), from: Vec3::ZERO, bodies: Default::default(), ruts: vec![], shackled: vec![], hoops: Default::default() }
    }

    /// The ring at the front of somebody's collar, wherever their neck has got to and however
    /// their head hangs over it.
    pub fn ring(&self, id: Id) -> Option<Vec3> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        // (without shoulders under it a collar comes off over the end of the neck)
        let a = rig.anim.as_ref().filter(|a| a.has_trunk())?;
        let r = a.shape.neck_r;
        Some(d.node.transform_point3(a.below_chin(Vec3::Y * NECK * r + things::collar_ring(r)) / 32.0))
    }
    /// Where something holds somebody that has hold of them: their soles, if they stood up in it. (`nest_show.rs` puts round them there what they are in.)
    pub fn soles(&self, id: Id) -> Option<Affine3A> {
        self.dolls.get(&id).filter(|d| !d.hidden)?.soles
    }
    /// Where somebody's head sits on their neck, and how it is turned.
    pub fn nape(&self, id: Id) -> Option<Affine3A> {
        let (_, q, t) = self.bone(id, B::Head)?.to_scale_rotation_translation();
        Some(Affine3A::from_rotation_translation(q, t))
    }
    /// Between somebody's two hands, upright, and turned as they are: where whatever is that they carry with both of them.
    pub fn lap(&self, id: Id) -> Option<Affine3A> {
        let hands = [self.bone(id, B::HandL)?, self.bone(id, B::HandR)?].map(|m| Vec3::from(m.translation));
        let (_, q, _) = self.bone(id, B::Chest)?.to_scale_rotation_translation();
        let f = (q * Vec3::NEG_Z).with_y(0.0).normalize_or(Vec3::NEG_Z);
        Some(Affine3A::from_rotation_translation(Quat::from_rotation_y((-f.x).atan2(-f.z)), (hands[0] + hands[1]) * 0.5 + f * 0.04))
    }
    /// The mouths near by that breathe: whose, where that is, which way they look, and how far out the breath is. Neither whoever was made, nor whoever only has somebody's face on.
    pub fn mouths(&self, eye: Vec3, far: f32) -> Vec<(Id, Vec3, Vec3, f32)> {
        self.dolls.iter().filter(|(_, d)| !d.hidden && !d.now.signs.hollow && !d.now.signs.dead && d.now.make.is_none() && d.pos.distance(eye) < far).filter_map(|(id, d)| {
            let rig = d.rig.bind();
            let a = rig.anim.as_ref()?;
            let h = bone_at(a, B::Head, &d.node);
            let (_, q, t) = h.to_scale_rotation_translation();
            let ahead = q * Vec3::NEG_Z;
            Some((*id, t + q * Vec3::new(0.0, 0.07, -0.16), ahead, a.breathes()))
        }).collect()
    }
    /// The solid parts of a body, for a chain to lie against.
    pub fn limbs(&self, id: Id) -> Vec<Round> {
        let Some(d) = self.dolls.get(&id) else { return vec![] };
        let rig = d.rig.bind();
        rig.anim.as_ref().map_or_else(Vec::new, |a| rounds_at(a, &d.node, d.vel))
    }
    /// Everybody on whom something has been done that has not passed off yet, and where they are.
    pub fn troubled(&self) -> impl Iterator<Item = (Id, Vec3, Woe)> + '_ {
        self.dolls.iter().filter(|(_, d)| d.now.woe != Woe::default()).map(|(id, d)| (*id, d.pos, d.now.woe))
    }
    /// One of somebody's bones, from its own texels to the world: for whatever has stuck in it.
    pub fn bone(&self, id: Id, b: B) -> Option<Affine3A> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        rig.anim.as_ref().map(|a| bone_at(a, b, &d.node))
    }
    pub fn bone_near(&self, id: Id, at: Vec3) -> Option<(B, Affine3A, Vec3)> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        rig.anim.as_ref().map(|a| nearest_bone_at(a, &d.node, at))
    }
    /// The weapon in somebody's hands, from its own texels to the world.
    pub fn weapon_at(&self, id: Id) -> Option<(bloom_arms::Piece, Affine3A)> {
        let d = self.dolls.get(&id)?;
        Some((d.arm.piece()?, d.node * d.arm.at))
    }
    /// Boxes round whatever solid furniture stands in a space.
    pub fn furniture(&self, store: &Arc<Store>, lo: Vec3, hi: Vec3) -> Vec<[f32; 6]> {
        let mut v = vec![];
        for cx in (lo.x.floor() as i32) >> 5..=(hi.x.floor() as i32) >> 5 {
            for cz in (lo.z.floor() as i32) >> 5..=(hi.z.floor() as i32) >> 5 {
                let Some(c) = store.col(cx, cz) else { continue };
                let Some(c) = c.try_read() else { continue };
                v.extend(c.props.iter().filter(|q| bloom_core::world::props::DEFS[q.kind as usize].solid).map(space::prop_box).filter(|b| b[0] < hi.x && b[3] > lo.x && b[1] < hi.y && b[4] > lo.y && b[2] < hi.z && b[5] > lo.z).take(24));
            }
        }
        v
    }
    /// Whoever has been pressed lies there as hard as a crate: as boxes, for whoever walks there. (Not whoever is being carried, or is in the teeth of something.)
    pub fn blocks(&self, at: Vec3) -> Vec<[f32; 6]> {
        self.dolls.iter().filter(|(id, d)| (d.pos - at).length_squared() < 9.0 && !self.borne.contains_key(*id) && !self.milled.contains_key(*id) && self.palmed.is_none_or(|p| p.0 != **id)).filter_map(|(_, d)| {
            let size = d.rig.bind().figure()?.pressed.as_ref()?.size();
            let (_, turn, at) = d.now.lie?.to_scale_rotation_translation();
            Some(bloom_core::droid::pressed::box_of(size, turn, at + turn * Vec3::Y * size.y * 0.5))
        }).collect()
    }
    pub fn len(&self) -> usize {
        self.dolls.len()
    }
    /// Bodies still being made.
    pub fn waiting(&self) -> usize {
        self.jobs.len() + self.ready.len() + self.atelier.as_ref().map_or(0, |a| a.wanted.iter().filter(|w| !w.again).count() + a.under.len())
    }
    /// Have somebody made who was put together, or who is in blocks.
    pub fn cast_of(&self, id: Id, key: u64, look: PersonLook) {
        let _ = self.jobs.send((id, key, Box::new(look)));
    }
    pub fn order(&mut self, id: Id, key: u64, look: PersonLook) {
        // (whoever was put together, or came out of a nest, is the same in both modes)
        if !real::on() || look.droid.is_some() || look.cuckoo.is_some() { return self.cast_of(id, key, look); }
        let a = self.atelier.get_or_insert_with(Atelier::new);
        // (only what was said of somebody last is true of them)
        if a.last.len() > 4000 { a.last.retain(|i, _| *i == PLAYER || self.dolls.contains_key(i)); }
        a.last.insert(id, key);
        a.wanted.retain(|w| w.id != id);
        a.wanted.push(Wanted { id, key, look: Box::new(look), grade: None, again: false });
    }
    /// The mode has been changed while they were all there: everybody is made anew, with the same things on.
    fn remake(&mut self) {
        self.real = real::on();
        let born = |l: &PersonLook| l.droid.is_none() && l.cuckoo.is_none();
        // whoever is still waited for, or has been made and was not seen yet: nobody will say a second time what they look like. And then whoever is here, unless there is something newer of them
        // (one's own body is asked for anew by whoever asked for it: `play.rs`)
        let mut all: Vec<(Id, u64, PersonLook)> = vec![];
        if let Some(a) = &mut self.atelier { all.extend(a.wanted.drain(..).filter(|w| !w.again && w.id != PLAYER).map(|w| (w.id, w.key, *w.look))); }
        let made: Vec<Id> = self.ready.iter().filter(|(_, r)| born(&r.1)).map(|q| *q.0).collect();
        for id in made {
            let Some((key, look, _)) = self.ready.remove(&id) else { continue };
            if !all.iter().any(|q| q.0 == id) { all.push((id, key, *look)); }
        }
        for (id, d) in &self.dolls {
            if all.iter().any(|q| q.0 == *id) { continue; }
            if let Some(l) = d.rig.bind().looks_like().filter(|l| born(l)) { all.push((*id, d.key, l.clone())); }
        }
        // (whoever hangs in a capsule is hung up again when they are ready)
        let held: Vec<Id> = self.inside.iter().filter(|(_, d)| d.rig.bind().looks_like().is_some_and(born)).map(|q| *q.0).collect();
        for id in held {
            let Some(mut d) = self.inside.remove(&id) else { continue };
            let look = d.rig.bind().looks_like().cloned();
            d.rig.queue_free();
            if let Some(l) = look.filter(|_| !all.iter().any(|q| q.0 == id)) { all.push((id, d.key, l)); }
        }
        for (id, key, look) in all { self.order(id, key, look); }
    }
    /// Somebody was being made when the mode was changed, and has come out as people are in the other one: they are made once more, if that is still what they look like.
    fn once_more(&mut self, v: Vec<(Id, u64, Box<PersonLook>)>) {
        for (id, key, look) in v {
            if id != PLAYER && self.latest.iter().find(|p| p.id == id).is_none_or(|p| p.key == key) { self.order(id, key, *look); }
        }
    }
    /// Hand out whoever is waited for in the realism mode, the nearest first; take in whoever is done; and see who has come so near, or gone so far, that they want making otherwise. `zoom`: how much larger
    /// everything is than on a middling screen, seen with one's own eyes.
    fn sew(&mut self, dt: f32, eye: Vec3, zoom: f32) {
        if self.real != real::on() { self.remake(); }
        let mut other = vec![];
        let Some(a) = &mut self.atelier else { return };
        while let Ok((w, mesh)) = a.done.try_recv() {
            if let Some(i) = a.under.iter().position(|id| *id == w.id) { a.under.swap_remove(i); }
            // (it was the other mode when they were begun, or when they were done)
            if graded(&mesh).is_some() != real::on() {
                if !w.again { other.push((w.id, w.key, w.look)); }
                continue;
            }
            // (and if they have changed since, somebody has said so, and they are being made a second time)
            if a.last.get(&w.id).is_some_and(|k| *k != w.key) { continue; }
            if w.id == PLAYER { self.mine = Some((w.look, mesh)); continue; }
            if w.again && self.dolls.get(&w.id).is_none_or(|d| d.key != w.key) { continue; }
            self.ready.insert(w.id, (w.key, w.look, mesh));
        }
        self.once_more(other);
        if !real::on() { return; }
        let Some(a) = &mut self.atelier else { return };
        let best = self.finery >= 3;
        let zoom = zoom * [0.7, 0.85, 1.0, 1.3][self.finery.min(3)];
        let off: FxHashMap<Id, f32> = self.latest.iter().map(|p| (p.id, (p.pos + Vec3::Y * p.tall * 0.6).distance(eye) / zoom)).collect();
        a.wait -= dt;
        if a.wait <= 0.0 {
            a.wait = 0.2;
            for (id, d) in &self.dolls {
                let (Some(was), Some(far)) = (d.grade, off.get(id)) else { continue };
                // (whom one talks to, or looks at in the small window, is always near)
                let far = if self.sitter == *id || self.scene.as_ref().is_some_and(|s| s.id == *id) { far.min(2.5) } else { *far };
                let g = finely(far, Some(was), best);
                if let Some(w) = a.wanted.iter_mut().find(|w| w.id == *id) { if w.again { w.grade = Some(g); } continue; }
                if g == was || a.under.contains(id) || self.ready.contains_key(id) { continue; }
                if let Some(l) = d.rig.bind().looks_like() { a.wanted.push(Wanted { id: *id, key: d.key, look: Box::new(l.clone()), grade: Some(g), again: true }); }
            }
            // (and whoever has gone is not made any more: if they come back somebody says so)
            let (dolls, kept) = (&self.dolls, &self.kept);
            a.wanted.retain(|w| if w.again { dolls.get(&w.id).is_some_and(|d| d.grade != w.grade && d.key == w.key) } else { w.id == PLAYER || off.contains_key(&w.id) || kept.contains(&w.id) });
        }
        while a.under.len() < a.hands && !a.wanted.is_empty() {
            // whoever is not there at all yet comes before whoever could be finer, and last whoever need not be as fine as they are
            let due = |w: &Wanted| {
                let far = off.get(&w.id).copied().unwrap_or(60.0);
                if w.id == PLAYER { -1.0 } else if !w.again { far } else if self.dolls.get(&w.id).is_some_and(|d| d.grade > w.grade) { 1e4 + far } else { 6.0 + far * 4.0 }
            };
            let i = (0..a.wanted.len()).min_by(|x, y| due(&a.wanted[*x]).total_cmp(&due(&a.wanted[*y]))).expect("there is somebody");
            let mut w = a.wanted.swap_remove(i);
            // (one's own hands are always before one's eyes. Anybody else is there as soon as may be, and then as they ought to be)
            w.grade = w.grade.or_else(|| Some(if w.id == PLAYER { Grade::Street } else {
                let was = self.dolls.get(&w.id).and_then(|d| d.grade);
                // (whoever hangs in a capsule is looked at from close by)
                let g = finely(off.get(&w.id).copied().unwrap_or(if self.kept.contains(&w.id) { 3.0 } else { 60.0 }), was, best);
                was.map_or(g.min(Grade::Far), |_| g)
            }));
            a.under.push(w.id);
            let _ = a.jobs.send(w);
        }
    }
    /// Where somebody stands, and how tall they are; of whoever lies about, the lowest of them, and how high that is.
    pub fn at(&self, id: Id) -> Option<(Vec3, f32)> {
        if let Some((mid, high)) = self.block(id) { return Some((mid - Vec3::Y * high, high * 2.0)); }
        let d = self.dolls.get(&id)?;
        if d.lies() {
            let (m, high) = (self.skull_at(id)?, d.skull()?.max_element());
            return Some((m - Vec3::Y * high * 0.5, high));
        }
        Some((d.pos, d.now.tall))
    }
    /// The head itself, wherever the body has taken it: its middle, and which way is up.
    pub fn head(&self, id: Id) -> Option<Transform3D> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        let a = rig.anim.as_ref()?;
        Some(conv::xf(&d.node, 1.0) * conv::xf(&a.frames.0[B::Head.i()], 1.0 / 32.0))
    }
    /// Of whoever is a block, and of nobody else: its middle, and how far that is from where it rests. (Their bones are where they would be if they were anybody still: words that went by those hung
    /// in the air a pace beside a plate.)
    fn block(&self, id: Id) -> Option<(Vec3, f32)> {
        let d = self.dolls.get(&id)?;
        d.rig.bind().figure()?.pressed.as_ref()?;
        let (lo, hi) = d.boxed()?;
        let (h, m) = ((hi - lo) * 0.5, d.node.matrix3);
        Some((d.node.transform_point3((lo + hi) * 0.5), m.x_axis.y.abs() * h.x + m.y_axis.y.abs() * h.y + m.z_axis.y.abs() * h.z))
    }
    /// Behind somebody's eyes, as their head is held in this very picture.
    pub fn eyes(&self, id: Id) -> Option<Transform3D> {
        let (d, t) = (self.dolls.get(&id)?, self.head(id)?);
        let at = d.node.transform_point3(d.rig.bind().anim.as_ref()?.eye_pos() / 32.0);
        Some(Transform3D::new(t.basis.orthonormalized(), conv::v3(at)))
    }
    /// Which way those eyes are turned in this picture: not the face alone, and not where they are said to look.
    pub fn glance(&self, id: Id) -> Option<Vec3> {
        let d = self.dolls.get(&id)?;
        let to = d.node.transform_vector3(d.rig.bind().anim.as_ref()?.glance());
        to.is_finite().then(|| to.normalize_or(Vec3::NEG_Z))
    }
    /// The middle of somebody's face, however large a head they have and whichever way it lies.
    pub fn face(&self, id: Id) -> Option<Vec3> {
        if let Some((mid, _)) = self.block(id) { return Some(mid); }
        let (d, t) = (self.dolls.get(&id)?, self.head(id)?);
        // (which is 0.18 of a metre up in a cast head of the usual size; and in one that somebody was born with it is just under the eyes)
        let up = { let rig = d.rig.bind(); let s = &rig.anim.as_ref()?.shape; s.head_h / 32.0 * if d.made() { 0.457 } else { 0.27 } };
        Some(conv::g3(t.origin + t.basis.col_b() * up))
    }
    /// Where words over their head go: along their own neck while they stand on their feet, and straight up over whoever lies there.
    pub fn crown(&self, id: Id) -> Option<Vec3> {
        if let Some((mid, high)) = self.block(id) { return Some(mid + Vec3::Y * (high + 0.12)); }
        let d = self.dolls.get(&id)?;
        // (whoever is in a machine may hang there by their feet)
        if d.lies() || self.milled.contains_key(&id) {
            return Some(self.skull_at(id)? + Vec3::Y * (d.skull()?.max_element() * 0.5 + 0.12));
        }
        let t = self.head(id)?;
        let up = d.rig.bind().anim.as_ref()?.shape.head_h / 32.0 + if d.made() { 0.066 } else { 0.09 };
        Some(conv::g3(t.origin + t.basis.col_b() * up))
    }
    /// The middle of the skull.
    fn skull_at(&self, id: Id) -> Option<Vec3> {
        let (d, t) = (self.dolls.get(&id)?, self.head(id)?);
        let high = d.rig.bind().anim.as_ref()?.shape.head_h / 32.0;
        Some(conv::g3(t.origin + t.basis.col_b() * high * 0.5))
    }
    /// The eight corners of whoever is only a head, the way it lies; of anybody else nothing.
    pub fn corners(&self, id: Id) -> Option<[Vec3; 8]> {
        let d = self.dolls.get(&id).filter(|d| d.lies() && d.now.make.is_some_and(|m| m.only_head()))?;
        Some(laid::corners(d.skull()? * 1.12, &d.now.lie?))
    }
    /// The room somebody takes up who was put together, arms, treads and all: a labour robot is a good deal broader than whatever a blow
    /// has to miss, and a sweeper is lower. Nothing of whoever is made as people are.
    pub fn extent(&self, id: Id) -> Option<(Vec3, Vec3)> {
        let d = self.dolls.get(&id)?;
        d.now.make.as_ref()?;
        let rig = d.rig.bind();
        let a = rig.anim.as_ref()?;
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for r in rounds_at(a, &d.node, Vec3::ZERO).into_iter().filter(|r| r.r > 0.0) {
            for p in [r.a, r.b] {
                (lo, hi) = (lo.min(p - r.r), hi.max(p + r.r));
            }
        }
        (lo.x < hi.x).then(|| (Vec3::new(lo.x, lo.y.min(d.pos.y), lo.z), hi))
    }
    /// From the soles to the top of whatever is on their head, as they stand: hair, aerials, a cap. (Of only a head, from the end of its neck.)
    pub fn top(&self, id: Id) -> Option<f32> {
        self.dolls.get(&id).map(|d| d.rig.bind().top)
    }
    pub fn yaw(&self, id: Id) -> Option<f32> {
        self.dolls.get(&id).map(|d| d.yaw)
    }
    /// Which way their face points, a metre of it. It need not be the way they stand: whoever hangs their head, looks round, lies in a machine or goes past in a cup has it somewhere else.
    pub fn faces(&self, id: Id) -> Option<Vec3> {
        (-conv::g3(self.head(id)?.basis.col_c())).try_normalize()
    }
    pub fn near(&self, at: Vec3, r: f32) -> impl Iterator<Item = (Vec3, Id)> + '_ {
        self.dolls.iter().filter(move |(i, d)| !is_nobody(**i) && (d.pos.x - at.x).hypot(d.pos.z - at.z) < r).map(|(i, d)| (d.pos, *i))
    }
    /// Everybody one could bump into here, and how close one can come to each before one does. (Nobody stumbles over a head on a shelf,
    /// and a loader takes up more of the pavement than a clerk.)
    pub fn in_the_way(&self, at: Vec3) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        const ME: f32 = 0.26;
        self.dolls.iter().filter(|(i, d)| !d.lies() && !is_nobody(**i)).filter_map(move |(_, d)| {
            let r = ME + d.now.make.map_or(0.26, |m| (0.20 * (m.parts.iter().flatten().map(|p| p.kilos).sum::<f32>() / 70.0).cbrt()).clamp(0.12, 0.46) + 0.05);
            ((d.pos.x - at.x).hypot(d.pos.z - at.z) < r).then_some((d.pos, r))
        })
    }
    /// Is anybody there, but for one of them: near enough for something that has just gone into them to stop at?
    pub fn meets(&self, at: Vec3, but: Id) -> bool {
        self.dolls.iter().any(|(id, d)| {
            let (r, low, high) = if d.lies() { (0.26, -0.20, 0.34) } else if d.made() { (0.34 * (d.now.tall / 1.7).clamp(0.7, 1.8), 0.0, d.now.tall + 0.05) } else { (0.34, 0.0, 1.75) };
            *id != but && (d.pos.x - at.x).hypot(d.pos.z - at.z) < r && at.y > d.pos.y + low && at.y < d.pos.y + high
        })
    }
    /// The same for a chain that swings: whoever stands near by, as a pillar as high as their shoulders.
    pub fn pillars(&self, at: Vec3, r: f32, but: Id) -> Vec<Round> {
        self.dolls
            .iter()
            .filter(|(i, d)| **i != but && !d.lies() && (d.pos.x - at.x).hypot(d.pos.z - at.z) < r)
            .map(|(_, d)| {
                let (high, wide) = if d.made() { ((d.now.tall * 0.74).max(0.2), 0.17 * (d.now.tall / 1.7).clamp(0.6, 1.8)) } else { (1.25, 0.17) };
                Round { a: d.pos + Vec3::Y * 0.1, b: d.pos + Vec3::Y * high, r: wide, vel: Vec3::ZERO }
            })
            .collect()
    }
    /// Whoever is in the player's hands: their doll, for `palms.rs` to move and to look like.
    pub fn doll_in_hand(&mut self, id: Id) -> Option<(&mut Gd<NpcRig>, &Puppet, u64)> {
        self.dolls.get_mut(&id).map(|d| (&mut d.rig, &d.now, d.key))
    }
    /// Where the end of the neck was last seen of somebody of whom there is only a head: from there to the world.
    pub fn neck(&self, id: Id) -> Option<Affine3A> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        Some(laid::end_of(rig.anim.as_ref()?, &d.node))
    }
    /// What the simulation has said of somebody last: how they feel, whether they talk, how tall they are.
    pub fn told(&self, id: Id) -> Option<&Puppet> {
        self.dolls.get(&id).map(|d| &d.now)
    }
    /// What whoever hangs there does to whatever they hang in, at this moment (`Animator::tug`): whoever draws that has it give and swing by it.
    pub fn tug(&self, id: Id) -> Tug {
        self.dolls.get(&id).and_then(|d| d.rig.bind().anim.as_ref().map(|a| a.tug())).unwrap_or_default()
    }
    /// What goes on about somebody, for them to make something of (`Animator::hears`).
    pub fn tells(&mut self, id: Id, a: About) {
        if let Some(d) = self.dolls.get_mut(&id) { if let Some(q) = &mut d.rig.bind_mut().anim { q.hears(a); } }
    }
    /// What somebody has their eyes on.
    pub fn gaze(&self, id: Id) -> Option<Vec3> {
        self.dolls.get(&id).map(|d| d.now.gaze)
    }
    /// On their feet, and not a head on a shelf.
    pub fn is_up(&self, id: Id) -> bool {
        self.dolls.get(&id).is_some_and(|d| !d.lies() && !is_nobody(id) && !self.milled.contains_key(&id))
    }
    /// What somebody's face is doing just now, whoever has hold of it.
    pub fn mien(&self, id: Id) -> Option<bloom_core::body::face::FaceState> {
        self.dolls.get(&id)?.rig.bind().anim.as_ref().map(|a| a.face)
    }
    /// What somebody is put together from, as they are drawn just now.
    pub fn figure(&self, id: Id) -> Option<bloom_core::droid::form::Figure> {
        self.dolls.get(&id)?.rig.bind().figure().cloned()
    }
    /// Another body like theirs, as they stand at this moment, with nobody in it: for whoever casts them in iron.
    pub fn likeness(&self, id: Id, on: &mut Gd<Node3D>) -> Option<(Gd<NpcRig>, Make)> {
        let d = self.dolls.get(&id)?;
        let q = d.rig.bind();
        let a = q.anim.clone()?;
        let mut t = NpcRig::new_alloc();
        on.add_child(&t);
        {
            let mut b = t.bind_mut();
            b.twin(&q);
            b.anim = Some(a);
        }
        Some((t, d.now.make?))
    }
    /// Is there nothing before them, as far as one has looked?
    pub fn in_sight(&self, id: Id) -> bool {
        self.dolls.get(&id).is_some_and(|d| d.walled < 2 && !d.hidden)
    }
    /// Which parts there are of them as they are drawn just now, a bit for each (`droid::Seat`).
    pub fn has(&self, id: Id) -> u8 {
        self.dolls.get(&id).map_or(0, |d| d.rig.bind().has())
    }
    /// Has a machine that part of them in its grips, cut out of the body they are drawn with (`milled.rs`)?
    pub fn has_piece(&self, id: Id, part: bloom_mill::body::Part) -> bool {
        self.dolls.get(&id).is_some_and(|d| d.pieces.has(part))
    }
    /// Does anybody who is near by have their eyes on that place?
    pub fn looked_at(&self, at: Vec3, r: f32, but: Id) -> bool {
        self.dolls.iter().any(|(id, d)| *id != but && !d.lies() && !is_nobody(*id) && (d.pos - at).length() < r && {
            let eye = d.node.transform_point3(d.rig.bind().anim.as_ref().map_or(Vec3::Y * d.now.tall * 29.4, |a| a.eye_pos()) / 32.0);
            let (to, g) = (at - eye, d.now.gaze - eye);
            to.normalize_or(Vec3::X).dot(g.normalize_or(Vec3::NEG_Y)) > 0.985
        })
    }
    /// Which weapon somebody has in their hands, as far as anybody can see.
    pub fn weapon_of(&self, id: Id) -> Option<bloom_arms::Piece> {
        self.dolls.get(&id).and_then(|d| d.arm.piece())
    }
    /// Where the end of it is, and which way it looks; and where spent cases come out.
    pub fn muzzle(&self, id: Id) -> Option<(Vec3, Vec3, Vec3)> {
        let d = self.dolls.get(&id)?;
        d.arm.piece()?;
        Some((d.node.transform_point3(d.arm.muzzle), d.node.transform_vector3(d.arm.way), d.node.transform_point3(d.arm.eject)))
    }
    /// The pairs of points between which sparks jump, on whatever hums in somebody's hands, and how loudly it hums.
    pub fn sparks(&self) -> impl Iterator<Item = (Id, Vec3, Vec3, f32)> + '_ {
        self.dolls.iter().filter(|(_, d)| !d.arm.prongs.is_empty()).filter_map(|(id, d)| {
            let c = d.now.arm.filter(|g| g.load > 0 && g.charge > 0.05)?.charge;
            Some(d.arm.prongs.iter().map(move |p| (*id, d.node.transform_point3(p[0]), d.node.transform_point3(p[1]), c)))
        }).flatten()
    }
    pub fn strike(&mut self, id: Id, part: bloom_core::life::med::Part, dir: Vec3, force: f32, how: item::How) {
        if let Some(d) = self.dolls.get_mut(&id) {
            let yaw = d.yaw;
            let mut rig = d.rig.bind_mut();
            if let Some(a) = &mut rig.anim {
                let local = Quat::from_rotation_y(-yaw) * dir;
                // (current does not push)
                a.hit(part.bone(), local, (14.0 * force + 5.0) * if how == item::How::Shock { 0.4 } else { 1.0 });
                // (nobody who was put together presses a hand to where it hurts: there is nothing there that would run out)
                if d.now.make.is_some() {
                } else if force > 0.12 || matches!(how, item::How::Shock | item::How::Whip | item::How::Acid | item::How::Fire) {
                    a.clutch(part.bone(), local.z > 0.0, 2.0 + force * 6.0);
                }
            }
        }
    }

    /// The floor has shaken there, so much (1: a press has come down): whoever stands near by has it in their knees, and blinks.
    pub fn jolted(&mut self, at: Vec3, how: f32) {
        for (id, d) in self.dolls.iter_mut().filter(|(id, d)| !d.lies() && !is_nobody(**id)) {
            let far = d.pos.distance(at);
            let k = how / (1.0 + far * far * 0.03);
            if far > 12.0 || (d.pos.y - at.y).abs() > 3.0 || k < 0.04 { continue; }
            // (each of them another way)
            let way = Quat::from_rotation_y((*id % 97) as f32 * 1.7) * Vec3::X;
            if let Some(a) = &mut d.rig.bind_mut().anim { a.hit(B::Chest, way, (k * 14.0).min(9.0)); }
        }
    }

    /// The latest word from the simulation.
    pub fn hear(&mut self, v: Vec<Puppet>) {
        for p in &v {
            if let Some(d) = self.dolls.get_mut(&p.id) {
                // (whoever has been put somewhere else has not flown there)
                let far = (p.pos - d.now.pos).length() > 3.0;
                d.was = std::mem::replace(&mut d.now, p.clone());
                if far {
                    d.was = d.now.clone();
                }
                d.at = self.clock;
            }
        }
        let here: rustc_hash::FxHashSet<Id> = v.iter().map(|p| p.id).collect();
        for id in std::mem::take(&mut self.sucked) {
            if let Some(d) = self.dolls.remove(&id) {
                self.going.push((d, 0.0));
            }
        }
        self.going.retain_mut(|(d, _)| {
            let back = here.contains(&d.now.id);
            if back {
                // out again before they were all the way in
                d.rig.queue_free();
            }
            !back
        });
        // and those who have come out again have a body waiting
        for p in &v {
            if let Some(mut d) = self.inside.remove(&p.id) {
                (d.was, d.now, d.pos, d.yaw) = (p.clone(), p.clone(), p.pos, p.yaw);
                (d.at, d.age, d.rut) = (self.clock, 0, None);
                d.born = Some(0.0);
                d.rig.set_rotation(Vector3::new(0.0, p.yaw, 0.0));
                d.rig.set_visible(true);
                if let Some(a) = &mut d.rig.bind_mut().anim {
                    a.teleport();
                }
                self.dolls.insert(p.id, d);
            }
        }
        self.dolls.retain(|id, d| {
            let stay = here.contains(id);
            if !stay {
                d.rig.queue_free();
            }
            stay
        });
        self.palmed = self.palmed.filter(|p| here.contains(&p.0));
        let kept = &self.kept;
        self.ready.retain(|id, _| here.contains(id) || kept.contains(id));
        self.inside.retain(|id, d| {
            let stay = kept.contains(id);
            if !stay {
                d.rig.queue_free();
            }
            stay
        });
        self.latest = v;
    }

    /// Whoever is in a capsule hangs in it, turning a little, on a shelf far below the world
    /// where only the canister's own small camera looks.
    fn shelve(&mut self, dt: f32, parent: &mut Gd<Node3D>) {
        for id in self.kept.clone() {
            if self.inside.contains_key(&id) || self.going.iter().any(|g| g.0.now.id == id) {
                continue;
            }
            // put away with the world, and taken out again with it
            let Some((key, look, mesh)) = self.ready.remove(&id) else { continue };
            let mut rig = NpcRig::new_alloc();
            rig.bind_mut().dress_defaults();
            parent.add_child(&rig);
            let tall = mesh.shape.h / 32.0;
            rig.bind_mut().wear(*mesh, *look);
            let p = Puppet { id, tall, make: self.makes.get(&id).copied(), ..Default::default() };
            self.inside.insert(id, Doll::new(rig, key, p, self.clock));
        }
        for (k, id) in self.kept.iter().enumerate() {
            let Some(d) = self.inside.get_mut(id) else { continue };
            let t = self.clock as f32 * 0.7 + (*id % 97) as f32;
            let at = SHELF + Vec3::new(0.0, -(k as f32) * SHELF_GAP, 0.0);
            // (a capsule is as long as people are. A loader is made smaller in there, like everybody, only more so)
            let small = if d.made() { (1.86 / d.now.tall.max(0.2)).min(1.0) } else { 1.0 };
            let pos = at + Vec3::new((t * 0.6).sin() * 0.05, 0.10 * t.sin() - d.now.tall * small * 0.5, 0.0);
            for h in &mut d.hands {
                h.clear();
            }
            d.bits.iter_mut().for_each(|b| b.clear());
            d.plates.clear();
            let make = d.now.make.or_else(|| self.makes.get(id).copied()).map(|m| Make { held: true, turn: None, ..m });
            let arrived = (d.pos - pos).length() > 3.0;
            d.pos = pos;
            let mut rig = d.rig.bind_mut();
            if let Some(a) = &mut rig.anim {
                if arrived {
                    // their feet are still on the street, some way off
                    a.teleport();
                }
                let ground = |_: f32, _: f32, _: f32| (pos.y, Vec3::Y);
                // (there is no treading water for whoever would go to the bottom of it: they stand in there, and look out)
                a.update(dt, &Drive {
                    pos, yaw: 0.0, vel: Vec3::ZERO, stance: if make.is_some() { Stance::Stand } else { Stance::Swim }, act: Act::None, rate: 0.55, tgt: None, gaze: None, mood: d.now.mood, signs: d.now.signs, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: make.as_ref(), ground: &ground,
                });
            }
            rig.light(Vector4::new(0.92, 0.97, 0.98, 0.0));
            rig.layers(16);
            rig.show(Some(0.3));
            rig.cast_shadow(ShadowCastingSetting::OFF);
            drop(rig);
            d.rig.set_visible(true);
            d.rig.set_position(conv::v3(pos));
            d.rig.set_rotation(Vector3::new(0.10 * (t * 0.9).sin(), (t * 0.45).sin() * 0.9 + std::f32::consts::PI, 0.16 * (t * 0.7).cos()));
            d.rig.set_scale(Vector3::ONE * small);
        }
    }

    pub fn show(&mut self, dt: f32, cam: Vector3, look: Vector3, parent: &mut Gd<Node3D>, terrain: &Gd<BloomTerrain>, store: &Arc<Store>, yard: &crate::carts::Yard) {
        self.clock += dt as f64;
        self.sew(dt, conv::g3(cam), zoomed(parent));
        let mut other = vec![];
        while let Ok((id, key, look, mesh)) = self.done.try_recv() {
            // (it was the other mode when they were begun)
            if look.droid.is_none() && look.cuckoo.is_none() && real::on() { other.push((id, key, look)); continue; }
            if id == PLAYER {
                self.mine = Some((look, mesh));
                continue;
            }
            // (two tailors do not always finish in the order in which they began. What somebody looked like before their arm came off
            // is of no use any more to anybody who has seen them since)
            let stale = look.droid.is_some() && self.latest.iter().find(|p| p.id == id).is_some_and(|p| p.key != key) && (self.dolls.contains_key(&id) || self.ready.contains_key(&id));
            if !stale {
                self.ready.insert(id, (key, look, mesh));
            }
        }
        self.once_more(other);
        // dress one at most in one frame, nearest first: whoever comes to a town would see it stop for a crowd
        let c = conv::g3(cam);
        let mut wait: Vec<(f32, Id)> = self.latest.iter().filter(|p| self.ready.contains_key(&p.id) && !self.spare.contains(&p.id)).map(|p| ((p.pos - c).length(), p.id)).collect();
        wait.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, id) in wait.into_iter().take(1) {
            let (key, look, mesh) = self.ready.remove(&id).expect("listed above");
            let grade = graded(&mesh);
            // (and the shadow of whoever one looks out of is theirs as they were)
            if let Some((_, _, mut o)) = self.shadow.take_if(|s| s.0 == id && grade.is_some()) { o.queue_free(); }
            let p = self.latest.iter().find(|p| p.id == id).expect("listed above").clone();
            match self.dolls.get_mut(&id) {
                Some(d) => {
                    d.rig.bind_mut().wear(*mesh, *look);
                    // (posed at once, whoever they are and however far off)
                    (d.key, d.age, d.grade) = (key, 0, grade);
                }
                None => {
                    let mut rig = NpcRig::new_alloc();
                    rig.bind_mut().dress_defaults();
                    parent.add_child(&rig);
                    rig.bind_mut().wear(*mesh, *look);
                    self.dolls.insert(id, Doll { grade, ..Doll::new(rig, key, p, self.clock) });
                }
            }
        }
        self.shelve(dt, parent);
        let mut r = Reader::new(store);
        let eye = conv::g3(look);
        // (whoever looks has been put somewhere else altogether: everybody is looked for anew, at once)
        if std::mem::replace(&mut self.from, c).distance(c) > 3.0 { self.dolls.values_mut().for_each(|d| d.peek = 0.0); }
        if let Some(s) = &mut self.scene {
            s.talk = (s.talk - dt).max(0.0);
            s.act_t -= dt;
            if s.act_t <= 0.0 {
                s.act = Act::None;
            }
        }
        // drawn in: smaller, longer and faster, all the way to the hand
        let palm = self.palm;
        for (mut d, t) in std::mem::take(&mut self.going) {
            let t = t + dt;
            if t >= IN || !self.kept.contains(&d.now.id) {
                d.rig.set_visible(false);
                d.rig.set_scale(Vector3::ONE);
                d.born = None;
                if let Some(c) = d.collar.take() {
                    c.free();
                }
                self.inside.insert(d.now.id, d);
                continue;
            }
            let k = (t / IN).powi(2);
            let mid = d.pos + Vec3::Y * d.now.tall * 0.5;
            let at = mid.lerp(palm, k);
            let s = (1.0 - k).max(0.02);
            let wob = 1.0 + 0.25 * (t * 40.0).sin() * (1.0 - k);
            d.rig.set_scale(Vector3::new(s * wob, s * (1.0 + 0.9 * k), s * wob));
            d.rig.set_rotation(Vector3::new(0.0, d.yaw + k * 9.0, 0.0));
            d.rig.set_position(conv::v3(at - Vec3::Y * d.now.tall * 0.5 * s));
            self.going.push((d, t));
        }
        let shackled = std::mem::take(&mut self.shackled);
        let milled = &self.milled;
        self.bodies.retain(|id, _| milled.contains_key(id));
        // (whoever is in somebody's hands comes after whoever has the hands)
        let mut order: Vec<Id> = self.dolls.keys().copied().collect();
        order.sort_unstable_by_key(|id| self.borne.contains_key(id));
        // faces are painted on this thread: those close by at once, and as many of the others as there is time for
        // (three of them: each takes a millisecond or two, and where there are a hundred heads six at once made one picture in ten longer than all the others)
        let mut paints = 3;
        for id in &order {
            if self.palmed.is_some_and(|p| p.0 == *id) {
                self.show_palmed(*id);
                continue;
            }
            // (a machine that has hold of somebody has them, whatever else there may be to say of them)
            let mill = self.milled.get(id).cloned();
            let set = self.set.get(id).copied().filter(|_| mill.is_none());
            let cradle = self.borne.get(id).filter(|_| set.is_none() && mill.is_none()).and_then(|by| self.cradle(*by, *id));
            let burden = self.bears.get(id).copied().unwrap_or_default();
            let own_things = self.goods.get(id).cloned().unwrap_or_default();
            let carries = self.borne.values().any(|by| by == id) || burden.iter().flatten().any(parts::both_hands);
            let broad = if carries { self.breadth(*id, &burden) } else { 0.0 };
            let Some(d) = self.dolls.get_mut(id) else { continue };
            // (a trunk with nobody on it is there as long as something has hold of it, and nowhere else)
            if is_nobody(*id) && mill.is_none() || self.veiled.contains(id) {
                if !d.hidden { d.rig.set_visible(false); }
                d.hidden = true;
                continue;
            }
            // (whoever is one of many is drawn with them, and is where they are. When that is over they are somebody again in the same picture)
            if let Some(at) = self.many.get(id) {
                let own = *d.far.get_or_insert_with(|| at.inverse() * d.node);
                if !d.hidden { d.rig.set_visible(false); }
                (d.hidden, d.age, d.node) = (true, 0, *at * own);
                d.pos = d.node.translation.into();
                continue;
            }
            d.far = None;
            // (and one that is about to be seen, when somebody's head has gone off without it, hangs there already as it will)
            let unseen = self.unseen.contains(id);
            if std::mem::replace(&mut d.hidden, unseen) != unseen {
                d.rig.set_visible(!unseen);
            }
            if let Some(t) = &mut d.born {
                *t += dt;
                // out like a cork, and past the mark, and back
                let k = (*t / OUT).min(1.0);
                let s = 1.0 - (1.0 - k).powi(3) * (k * 13.0).cos();
                let w = 1.0 + (1.0 - k) * 0.35 * (k * 13.0).sin();
                d.rig.set_scale(Vector3::new((s * w).max(0.03), (s / w.max(0.4)).max(0.03), (s * w).max(0.03)));
                if k >= 1.0 {
                    d.born = None;
                    d.rig.set_scale(Vector3::ONE);
                }
            }
            let star = self.scene.as_ref().filter(|s| s.id == *id);
            if self.frozen && star.is_none() {
                continue;
            }
            let k = (((self.clock - d.at) / 0.05) as f32).clamp(0.0, 1.25);
            let mut pos = d.was.pos.lerp(d.now.pos, k);
            let turn = wrap(d.now.yaw - d.was.yaw);
            let mut yaw = d.was.yaw + turn * k.min(1.0);
            // whoever is nothing but a head, or a head on a trunk, is where that head is, and lies the way it lies
            let mill = mill.filter(|_| d.made());
            // (something has hold of them who was born, and says so with every word from the simulation: `anim/fasten.rs`)
            let fast = d.now.fast.filter(|_| mill.is_none() && !d.made());
            let lie = set.map(|s| s.0).or(cradle).or_else(|| match (&d.was.lie, &d.now.lie) { _ if mill.is_some() => None, (a, b) => match (a, b) { (Some(a), Some(b)) => Some(laid::between(a, b, k)), (None, b) => *b, _ => None } });
            // (on a shelf, in a lamp, in the gutter: nothing about it changes but its face)
            let still = lie.is_some() && cradle.is_none() && set.map_or(d.was.lie == d.now.lie, |s| s.2);
            let mut part = None;
            if let Some(s) = star {
                // turn to whoever is speaking and give them one's whole attention
                let mut p = d.now.clone();
                pos = p.pos;
                yaw = d.yaw;
                let ease = 1.0 - (-dt * 5.0).exp();
                match p.stance {
                    // (a head turns nowhere by itself: it has its eyes)
                    _ if lie.is_some() => {}
                    Stance::Stand | Stance::Crouch | Stance::Floor | Stance::Kneel => yaw = d.yaw + wrap(yaw_of(c - pos) - d.yaw) * ease,
                    // as far round on the chair as the chair allows, and the neck does the rest
                    Stance::Sit => {
                        let to = p.bearing + wrap(yaw_of(c - pos) - p.bearing).clamp(-SWIVEL, SWIVEL);
                        yaw = d.yaw + wrap(to - d.yaw) * ease;
                    }
                    _ => {}
                }
                p.vel = Vec3::ZERO;
                p.gaze = c;
                p.talk = if s.talk > 0.0 { 1.0 } else { 0.0 };
                if p.stance == Stance::Stand {
                    p.act = s.act;
                }
                for n in Mood::NAMES {
                    p.mood.add(n, s.mood.get(n) - p.mood.get(n));
                }
                part = Some(p);
            }
            // in a seat they are wherever the seat has got to, and lean with it
            let perch = d.now.ride.filter(|_| mill.is_none()).and_then(|(v, s)| yard.perch(v, s as usize));
            if let Some(p) = &perch {
                (pos, yaw) = (p.pos, p.yaw);
            }
            let hang = |rig: &NpcRig| lie.as_ref().and_then(|l| rig.anim.as_ref().map(|a| if set.is_some() { laid::in_collar(a, l, yaw) } else { laid::node(a, l, yaw) }));
            let node = match (&perch, hang(&d.rig.bind())) {
                // (whoever was born is looked for upright over their seat, as they always were, however it leans)
                (Some(_), _) if !d.made() => Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos),
                (Some(p), _) => conv::af(&p.node),
                (_, Some(n)) => n,
                _ => Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos),
            };
            // (whoever goes by themselves in the middle of a machine stands on the spot there)
            let goes = mill.as_ref().and_then(Goer::of);
            // whoever is held is where that has them, as of the last picture: where they have got to in this one is known when they have moved
            let node = match &mill {
                _ if goes.is_some() => goes.expect("just now").node,
                Some(m) => d.rig.bind().anim.as_ref().and_then(|a| a.node()).unwrap_or_else(|| m.room * m.held.seat * Affine3A::from_translation(Vec3::NEG_Y * if m.held.neck { 0.0 } else { d.now.tall * 0.46 })),
                None if fast.is_some() => d.rig.bind().anim.as_ref().and_then(|a| a.node()).unwrap_or(node),
                None => node,
            };
            if mill.is_none() && fast.is_none() && d.freed.is_none() && d.rig.bind().anim.as_ref().is_some_and(|a| a.is_held()) {
                d.pieces.let_go(&mut d.rig.bind_mut());
                if let Some(a) = &mut d.rig.bind_mut().anim { a.held_by(None) }
                d.freed = Some((d.node, 0.0));
            }
            let node = match &mut d.freed {
                _ if mill.is_some() || fast.is_some() => { d.freed = None; node }
                // (set down, they do not stand at once where they are to stand)
                Some((from, t)) => { *t += dt; let k = (*t / 0.45).min(1.0); let n = laid::between(from, &node, k * k * (3.0 - 2.0 * k)); if k >= 1.0 { d.freed = None; } n }
                None => node,
            };
            // (where their soles would be, as the simulation has it: that is what they are held by)
            let soles = Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos);
            if lie.is_some() || mill.is_some() || d.freed.is_some() {
                pos = node.translation.into();
            }
            d.vel = d.vel.lerp((pos - d.pos) / dt.max(1e-3), 0.3).clamp_length_max(8.0);
            d.pos = pos;
            d.yaw = yaw;
            d.owed += dt;
            (d.beat, d.age) = (d.beat.wrapping_add(1), d.age.saturating_add(1));
            let to = pos - c;
            // (whatever is larger than people are is as far off as it looks)
            let dist = to.length() / if d.made() { (d.now.tall / 1.7).max(1.0) } else { 1.0 };
            let behind = dist > 5.0 && to.dot(eye) < 0.0;
            let talks = part.as_ref().unwrap_or(&d.now).talk > 0.0;
            let every = if *id == self.sitter || *id == self.host || star.is_some() {
                1
            } else if still {
                // there may be a hundred of them on the shelves of one yard: they go on looking about them, and the further off the less
                // smoothly
                let e = if behind { 24 } else if dist < 3.0 { 1 } else if dist < 7.0 { 3 } else if dist < 14.0 { 6 } else if dist < 30.0 { 12 } else { 24 };
                if talks { e.min(if behind { 12 } else { 3 }) } else { e }
            } else if let Some(q) = &mill {
                // (its tools go by where they are)
                if behind { 4.max(q.every) } else if dist < 26.0 { q.every.max(1) } else { 3.max(q.every) }
            } else if behind { 5 } else if dist < 15.0 { 1 } else if dist < 34.0 { 2 } else if dist < 60.0 { 3 } else { 5 };
            // whoever has a wall before them is not in the picture. One looks for the crown of the head, the middle, an arm's length to
            // either side of it and the feet, ten times a second, and believes it the second time; whoever steps out is there at once.
            // (what lies on a shelf steps nowhere: once it is seen, twice a second will do. What is not seen is looked for as often as anybody, for
            // it is whoever looks that comes round the corner)
            d.peek -= dt;
            if d.peek <= 0.0 {
                // (a head is no larger than a head. Whoever has a trunk to it and lies there is looked for along that, whichever way it points)
                let head = lie.is_some() && d.now.make.is_some_and(|m| m.only_head());
                let tall = if head { 0.3 } else { d.now.tall };
                let up = if (lie.is_some() || mill.is_some()) && !head { node.transform_vector3(Vec3::Y).normalize_or(Vec3::Y) } else { Vec3::Y };
                let side = Vec3::new(-to.z, 0.0, to.x).normalize_or_zero() * if head { 0.3 } else { 0.75 * (d.now.tall / 1.7).max(1.0) };
                let (high, mid) = (pos + up * tall * 0.97, pos + up * tall * 0.55 + d.vel * 0.15);
                let open = self.bare || dist < 3.0 || *id == self.sitter || *id == self.host || star.is_some() || perch.is_some() || cradle.is_some() || dist > 200.0 || fine("people: looked for", || [high, mid + side, mid - side, mid, pos + up * tall * 0.18].iter().any(|q| space::shows(&mut r, c, *q)));
                if open && d.walled > 1 {
                    // (they are posed in this very picture, lit as they are now, and are no longer only a shadow)
                    d.age = 0;
                }
                d.walled = if open { 0 } else { (d.walled + 1).min(9) };
                d.peek = if still && open { 0.45 } else { 0.09 } + (*id % 5) as f32 * 0.008;
                d.shade = d.walled > 1 && dist < if lie.is_some() { 12.0 } else { 32.0 } && d.lit.sun > 0.0;
                let there = (d.walled < 2 || d.shade) && !d.hidden;
                if d.rig.is_visible() != there {
                    d.rig.set_visible(there);
                }
            }
            // (somebody round the corner may cast a shadow past it)
            let (hidden, shade) = (d.walled > 1, d.shade);
            // (one hears them walk behind a wall; farther off not even that. Whoever hangs in something, or lies on a shelf, is not heard to do so; and only what stands beside one behind that wall
            // goes on asking where they are)
            let quiet = still || lie.is_some() || mill.is_some() && dist > 11.0;
            let every = if !hidden { every } else { every.max(if quiet { 40 } else if dist < 24.0 { 4 } else { 30 }) };
            // the body follows every frame even when the joints do not
            // (a seat that only leans takes whoever sits in it along)
            let moved = d.node != node || perch.is_some();
            d.node = node;
            if moved || d.age < 8 {
                match &perch {
                    Some(p) => d.rig.set_transform(p.node),
                    // (whoever is just coming out of a capsule is swelling, and has a size of their own: a whole transform would undo it)
                    None if lie.is_none() && mill.is_none() && fast.is_none() && d.freed.is_none() => {
                        d.rig.set_position(conv::v3(pos));
                        d.rig.set_rotation(Vector3::new(0.0, yaw, 0.0));
                    }
                    None => d.rig.set_transform(conv::xf(&node, 1.0)),
                }
            }
            // (whoever has only just come into the picture is posed at once, however far off, or they would stand there as they were cast)
            // (and whoever has gone from one hand into another: until then the next one takes them for where the last one had them, in a room that is not its own)
            let other = mill.as_ref().is_some_and(|m| d.room.distance_squared(m.room.translation.into()) > 0.6);
            if d.beat % every != 0 && d.age > 3 && !other {
                continue;
            }
            if let Some(m) = &mill { d.room = m.room.translation.into(); }
            let p = part.as_ref().unwrap_or(&d.now);
            let step = std::mem::take(&mut d.owed).min(0.5);
            let cell = std::cell::RefCell::new(&mut r);
            let within = perch.as_ref().filter(|p| p.stance == Stance::Sit).map(|p| p.floor());
            let ground = |x: f32, z: f32, y: f32| within.unwrap_or_else(|| space::footing(&mut cell.borrow_mut(), x, y, z));
            let make = p.make.map(|m| if set.is_some() && m.only_head() { Make { held: true, turn: None, ..m } } else { lie.as_ref().map_or(m, |l| laid::told(&m, l)) });
            // (whoever lies askew, trunk and all, does not know that they do: `laid::askew`)
            let seen = set.and_then(|s| s.1.gaze);
            let (gaze, wind) = if set.is_some() { laid::askew(&d.node, pos, yaw, seen.unwrap_or(p.gaze), self.wind) } else if lie.is_some() && make.is_some_and(|m| !m.only_head()) { laid::askew(&d.node, pos, yaw, p.gaze, self.wind) } else { (p.gaze, self.wind) };
            // whoever has somebody between their hands, or a body, holds it so that it does not fall; whatever else they are about
            let act = if carries && p.act == Act::None { Act::Behold } else { p.act };
            let act = if mill.is_some() || fast.is_some() { Act::None } else { act };
            let mut rig = d.rig.bind_mut();
            let mut fell = None;
            // (and of whoever is in a machine there may be less by now than one has heard)
            let make = match (&mill, make) { (Some(m), Some(q)) => Some(fine("people: held", || d.pieces.hold(&mut rig, m, &q, parent, false))), (_, q) => q };
            if let Some(a) = &mut rig.anim {
                // (whatever has hold of their face has it as long as it has)
                if mill.is_none() { a.mask = set.map(|s| s.1); }
                d.soles = fast.as_ref().map(|f| soles * Affine3A::from_quat(f.tilt));
                if let Some(f) = &fast { let h = f.hold(a, &soles, Some(gaze)); a.held_by(Some(h)); }
                a.broad = broad;
                // (seventy who hang there, half of them in skirts, are more than all the machines together)
                a.far = mill.is_some() && dist > 8.0;
                let drive = Drive {
                        pos, yaw,
                        vel: p.vel,
                        stance: match &perch { Some(q) if p.stance != Stance::Down => q.stance, _ => p.stance },
                        act: if perch.is_some() { Act::None } else { act },
                        rate: p.rate,
                        tgt: p.tgt.filter(|_| act == p.act),
                        gaze: Some(gaze),
                        mood: p.mood,
                        signs: p.signs,
                        talk: p.talk,
                        hurt: p.hurt,
                        shock: p.shock,
                        seat: p.seat,
                        wind,
                        hold: if p.arm.is_some() || carries { [0; 2] } else { [0, 1].map(|s| if own_things[s].as_deref().is_some_and(|d| d.kind == "brolly" && d.set == 2) { 3 } else { grip_of(p.hold[s]) }) },
                        arm: p.arm.as_ref().filter(|_| perch.is_none()),
                        view: None,
                        reel: p.reel,
                        woe: p.woe,
                        make: make.as_ref(),
                        ground: &ground,
                };
                let level = |_: f32, _: f32, _: f32| (pos.y, Vec3::Y);
                let drive = match (&goes, &mill) { (Some(g), Some(m)) => g.tells(m, p.tall, &drive, &level), _ => drive };
                fine("people: joints", || a.update(step, &drive));
                d.pieces.follow(step, &drive);
                fell = a.footfall.filter(|_| within.is_none() && goes.is_none());
                if let Some(q) = perch.as_ref().filter(|_| p.stance != Stance::Down) {
                    q.hold(a);
                }
            }
            if let Some((_, v)) = fell.filter(|_| dist < 24.0) {
                self.steps.push((*id, pos, v, rig.anim.as_ref().map_or(0.0, |a| a.stamp())));
                if let Some(a) = rig.anim.as_ref() {
                    // whichever foot is the lower has just come down (unless it was a hand, or there is only one)
                    let feet = [-1.0f32, 1.0].map(|s| a.frames.pos(B::leg(s)[2]));
                    let left = feet[0].y < feet[1].y;
                    let f = a.put_down().unwrap_or(if left { feet[0] } else { feet[1] });
                    // (a foot of theirs is as broad as whoever drew it made it)
                    let wide = if p.make.is_some() { (a.shape.leg_at(if left { -1.0 } else { 1.0 }).foot_w / 32.0 * 0.86).clamp(0.05, 0.34) } else { 0.115 * (p.tall / 1.7) };
                    self.prints.push((d.node.transform_point3(f / 32.0), yaw, wide));
                }
            }
            // whatever does not walk leaves a line behind it, and not a row of marks
            if let Some(a) = rig.anim.as_ref().filter(|a| p.make.is_some() && lie.is_none() && !a.has_leg(0) && !a.has_leg(1) && dist < 30.0) {
                let gear = p.make.map_or(Gear::None, |m| m.gear);
                let was = *d.rut.get_or_insert(pos);
                let far = (pos - was).length();
                if far > 1.5 || p.vel.y.abs() > 1.0 {
                    d.rut = Some(pos);
                } else if far > 0.10 && gear != Gear::Hover {
                    let side = Quat::from_rotation_y(yaw) * Vec3::X;
                    let k = 1.0 / 32.0;
                    let at = |s: f32| a.rest.at(B::leg(s)[1]).x * k;
                    match gear {
                        Gear::Tracks | Gear::Wheels => for s in [-1.0f32, 1.0] {
                            let o = side * at(s);
                            self.ruts.push((was + o, pos + o, if gear == Gear::Tracks { 0.13 } else { 0.05 }));
                        },
                        // on brushes, or on a belly
                        _ => self.ruts.push((was, pos, (2.0 * a.shape.torso(16.0).hw * k * 0.8).clamp(0.10, 0.6))),
                    }
                    d.rut = Some(pos);
                }
            }
            if lie.is_some() {
                // it has leaned to somebody meanwhile, and it is the end of its neck that is to stay where it was
                if let Some(n) = hang(&rig) {
                    d.node = n;
                }
            }
            if let Some(m) = &mill {
                // and where that has got them is where they are, and the machine hears of it
                if let Some(n) = rig.anim.as_ref().and_then(|a| a.node()).or(goes.map(|g| g.node)) {
                    d.node = n;
                }
                fine("people: pieces", || d.pieces.hang(&mut rig, m, step));
                if let Some(b) = d.pieces.body(&rig, &m.room, goes.map(|g| g.node)) {
                    self.bodies.insert(*id, b);
                }
            }
            if fast.is_some() {
                if let Some(n) = rig.anim.as_ref().and_then(|a| a.node()) { d.node = n; }
            }
            let node = d.node;
            d.stale += step;
            if d.beat % if still { every * 6 } else if dist < 12.0 { 2 } else { 6 } == 0 || d.age < 8 || *id == self.sitter {
                // (whoever is in a machine may stand on their head there)
                let chest = rig.anim.as_ref().filter(|_| mill.is_some()).map(|a| node.transform_point3(a.frames.pos(B::Chest) / 32.0));
                // (whoever was born and is bent double, or on all fours in a hole, has their chest lower down: what is over them there is stone, and as dark as that)
                let up = match d.now.stance { _ if d.now.make.is_some() => 0.62, Stance::Crawl | Stance::Down => 0.25, Stance::Crouch => 0.42, _ => 0.62 };
                let mid = if let Some(c) = chest { c } else if lie.is_some() { pos + Vec3::Y * 0.2 } else { pos + Vec3::Y * (d.now.tall * up).clamp(if d.now.make.is_some() { 0.2 } else { 0.4 }, 1.3) };
                fine("people: light", || d.lit.feel(&mut cell.borrow_mut(), mid, std::mem::take(&mut d.stale), &self.air));
                // whoever sits for the small window is seen, even at the bottom of a mine
                let mut l = d.lit;
                if *id == self.sitter {
                    for (v, least) in l.cell.iter_mut().zip([0.80, 0.78, 0.76, 0.0]) {
                        *v = v.max(least);
                    }
                }
                rig.lit(&l);
                d.pieces.lit(&l);
            }
            let layer = if *id == self.sitter { 1 | 8 } else { 1 };
            let own = *id == self.host;
            rig.behind_their_eyes(own);
            rig.wash(crate::blaze::wash(&d.now.woe, d.now.reel.map(|r| Reel { t: r.t + (self.clock - d.at) as f32, ..r }).as_ref()));
            rig.layers(layer);
            // (it is a hundred heads on the shelves of a yard that would take too long; people one meets in the street never did)
            let made = d.now.make.is_some();
            let close = dist < 26.0 && !hidden && (!made || dist < 4.0 || paints > 0 || star.is_some());
            if !hidden || shade {
                let pace = if dist < 5.0 || star.is_some() || *id == self.sitter { 0.05 } else if dist < 11.0 { 0.14 } else { 0.4 };
                // (whoever is a few steps off can wait for their face a picture longer than whoever one stands before)
                paints -= (fine("people: shown", || rig.show(close.then_some(pace))) && made) as i32 * if dist > 7.0 { 2 } else { 1 };
            }
            rig.cast_shadow(if own { ShadowCastingSetting::OFF } else if shade { ShadowCastingSetting::SHADOWS_ONLY } else if dist < if lie.is_some() { 12.0 } else { 32.0 } { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            if own {
                // (whoever looks down sees their own shadow, and it has a head like anybody's)
                if self.shadow.as_ref().is_none_or(|s| s.0 != *id || s.1 != d.key) {
                    if let Some((_, _, mut o)) = self.shadow.take() { o.queue_free(); }
                    let mut t = NpcRig::new_alloc();
                    t.bind_mut().twin(&rig);
                    t.bind_mut().cast_shadow(ShadowCastingSetting::SHADOWS_ONLY);
                    parent.add_child(&t);
                    self.shadow = Some((*id, d.key, t));
                }
                if let (Some((_, _, t)), Some(a)) = (&mut self.shadow, rig.anim.as_ref()) {
                    t.bind_mut().mimic(&a.frames);
                    t.set_transform(rig.base().get_transform());
                }
            }
            // what is round the neck, if there are shoulders for it to rest on
            let iron = shackled.contains(id) && rig.anim.as_ref().is_some_and(|a| a.has_trunk());
            if iron != d.collar.is_some() {
                if let Some(c) = d.collar.take() {
                    c.free();
                } else if let Some(r) = rig.anim.as_ref().map(|a| a.shape.neck_r) {
                    let mesh = self.hoops.entry((r * 100.0) as u32).or_insert_with(|| terrain.bind().quads(&things::collar(r))).clone();
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&mesh);
                    rig.base_mut().add_child(&m);
                    d.collar = Some(m);
                }
            }
            if let (Some(c), Some(a)) = (&mut d.collar, rig.anim.as_ref()) {
                let at = a.frames.0[B::Neck.i()] * Affine3A::from_translation(Vec3::Y * NECK * a.shape.neck_r);
                c.set_transform(conv::xf(&at, 1.0 / 32.0));
                c.set_visible(!own);
                conv::layers(c, layer);
                conv::lit(c, &d.lit);
            }
            if mill.is_some() || fast.is_some() || lie.is_some() && rig.anim.as_ref().is_some_and(|a| !a.has_trunk()) {
                // nothing but a head has nothing in its hands, nor on its back; nor has whoever is in a machine
                drop(rig);
                d.rig.set_transform(conv::xf(&node, 1.0));
                d.hands.iter_mut().for_each(|h| h.clear());
                d.bits.iter_mut().for_each(|b| b.clear());
                d.plates.clear();
                d.slung.iter_mut().for_each(|a| a.clear());
                d.arm.clear();
                continue;
            }
            // what is in the hands
            let grips = rig.anim.as_ref().map(|a| [a.grip(false), a.grip(true)]);
            let there = rig.anim.as_ref().map_or([false; 2], |a| [a.has_arm(0), a.has_arm(1)]);
            let eyes = rig.anim.as_ref().map_or(Vec3::Y * 50.0, |a| a.eye_pos());
            let shown = rig.anim.as_ref().and_then(|a| a.weapon()).filter(|_| dist < 90.0).cloned();
            let hung = [0, 1].map(|i| p.slung[i].filter(|_| dist < 45.0).and_then(|q| rig.anim.as_ref().map(|a| {
                let (b, at) = wield::stowed(&a.shape, &a.rest, &q.frame(), false);
                (q, Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * a.frames.0[b.i()] * at)
            })));
            drop(rig);
            if lie.is_some() {
                d.rig.set_transform(conv::xf(&node, 1.0));
            }
            let mut on = d.rig.clone().upcast::<Node3D>();
            d.arm.show(&mut on, shown.as_ref(), conv::cell(&d.lit), Vector2::new(1.0, 0.0), layer, false);
            d.arm.lit(&d.lit);
            for (i, h) in hung.into_iter().enumerate() {
                d.slung[i].rest(&mut on, h.map(|h| h.0), h.map_or(Affine3A::IDENTITY, |h| h.1), conv::cell(&d.lit), layer, false);
                d.slung[i].lit(&d.lit);
            }
            // what they have on that was somebody
            let v = self.plates.get(id).map_or(&[][..], |v| v.as_slice());
            if dist < 45.0 && !v.is_empty() || !d.plates.is_empty() {
                let rig = d.rig.clone();
                let rig = rig.bind();
                if let Some(a) = &rig.anim { crate::goods::wear(&mut d.plates, &mut on, if dist < 45.0 { v } else { &[] }, a, &d.lit, Vector2::new(1.0, 0.0), layer); }
            }
            for s in 0..2 {
                // (and nothing hangs in the air where a hand would be, if there were one)
                let what = p.hold[s];
                let want = if dist < 45.0 && p.arm.is_none() && there[s] && item::seat_of(what).is_none() { what } else { 0 };
                if let Some(g) = &grips {
                    // (what somebody has been made into looks like them. Until that has been drawn it looks like any such thing)
                    if let Some(own) = own_things[s].as_deref().filter(|_| want != 0) {
                        if crate::goods::hold(&mut d.bits[s], &mut on, Some(own), &g[s], &d.lit, Vector2::new(1.0, 0.0), layer) {
                            d.hands[s].clear();
                            if let Some(p) = crate::goods::shines(&g[s], own) { self.lamps.insert(own.no, node.transform_point3(p)); }
                            continue;
                        }
                    }
                    d.hands[s].show(&mut d.rig, want as u32, &g[s], s == 1, terrain, &d.lit, Vector2::new(1.0, 0.0), layer);
                    let l = burden[s].as_ref().filter(|_| dist < 45.0 && there[s]);
                    d.bits[s].show(&mut on, l, &|lo, hi| held_so(l, g, s, eyes, lo, hi), Vector2::new(1.0, 0.0), layer);
                    d.bits[s].lit(&d.lit);
                }
            }
        }
        // (nobody looks out of them any more, or they have no body just now)
        if self.shadow.as_ref().is_some_and(|s| s.0 != self.host || self.dolls.get(&s.0).is_none_or(|d| d.hidden)) {
            if let Some((_, _, mut o)) = self.shadow.take() { o.queue_free(); }
        }
    }

    /// How far from the middle the hands are that somebody has round a block, texels; nought, if it is anything else.
    fn breadth(&self, by: Id, burden: &[Option<Lump>; 2]) -> f32 {
        let who = self.borne.iter().find(|(_, b)| **b == by).and_then(|(id, _)| Some(self.dolls.get(id)?.rig.bind().figure()?.pressed.as_ref()?.size[0]));
        let what = || burden.iter().flatten().find(|l| l.pressed.is_some()).map(|l| { let (lo, hi) = l.bulk(); hi.x - lo.x });
        who.or_else(what).map_or(0.0, |w| w * 16.0 + 0.5)
    }
    /// Where somebody's head goes that is between somebody else's hands: the way it lies there, in the world (`Animator::cradle`).
    fn cradle(&self, by: Id, id: Id) -> Option<Affine3A> {
        let (h, d) = (self.dolls.get(&by)?, self.dolls.get(&id)?);
        let tall = d.rig.bind().anim.as_ref()?.shape.h;
        let rig = h.rig.bind();
        let at = rig.anim.as_ref()?.cradle(tall);
        Some(h.node * Affine3A { translation: at.translation / 32.0, ..at })
    }
    /// Whoever is in the player's own hands is drawn with those (`palms.rs`), and here nobody sees them, but for whatever small window
    /// they are sitting for.
    fn show_palmed(&mut self, id: Id) {
        let (Some((_, node)), Some(d)) = (self.palmed, self.dolls.get_mut(&id)) else { return };
        (d.node, d.pos, d.age) = (node, node.translation.into(), 0);
        let sits = id == self.sitter;
        if d.hidden == sits || !d.hidden && !sits {
            d.rig.set_visible(sits);
        }
        d.hidden = !sits;
        if sits {
            d.rig.bind_mut().layers(8);
        }
        d.rig.set_transform(conv::xf(&node, 1.0));
    }
}

/// How a piece of somebody is in somebody's hands, from its own space to theirs, metres: in the one fist, or between the two of them.
pub fn held_so(l: Option<&Lump>, g: &[Affine3A; 2], side: usize, eyes: Vec3, lo: Vec3, hi: Vec3) -> Affine3A {
    let small = Affine3A::from_scale(Vec3::splat(1.0 / 32.0));
    match l {
        Some(l) if parts::both_hands(l) => small * parts::in_both(l.seat(), g[0].translation.into(), g[1].translation.into(), eyes, 32.0),
        Some(l) => small * g[side] * parts::in_fist(l.seat(), lo, hi),
        None => Affine3A::IDENTITY,
    }
}

/// `rounds_at`, for whoever knows only where they stand and which way they face.
pub fn rounds(a: &Animator, pos: Vec3, yaw: f32, vel: Vec3) -> Vec<Round> {
    rounds_at(a, &Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos), vel)
}
/// The solid parts of a body, wherever it stands: two columns for each third of the trunk, the head, and then for the
/// left side and the right two for an arm and two for a leg; and what hangs from the hips.
pub fn rounds_at(a: &Animator, node: &Affine3A, vel: Vec3) -> Vec<Round> {
    let turn = Quat::from_mat3a(&node.matrix3);
    let s = &a.shape;
    let at = |b: B| node.transform_point3(a.frames.pos(b) / 32.0);
    let mut v = Vec::with_capacity(32);
    let mut add = |x: Vec3, y: Vec3, r: f32| v.push(Round { a: x, b: y, r: r / 32.0, vel });
    // a trunk is wider than it is deep: two columns side by side, as thick as they really
    // are, and what they have on
    const WEAR: f32 = 0.9;
    let trunk = |lo: B, hi: B, rows: [f32; 3], drop: f32| {
        let (mut deep, mut wide) = (0.0f32, 0.0f32);
        for r in rows {
            let q = s.torso(r);
            (deep, wide) = (deep.max(q.hf.max(q.hb)), wide.max(q.hw));
        }
        let r = deep + WEAR;
        let side = turn * (a.frames.rot(lo) * Vec3::X) * (wide + WEAR - r).max(0.0) / 32.0;
        let (x, y) = (at(lo), at(hi));
        let y = y - (y - x).normalize_or_zero() * r * drop / 32.0;
        [(x - side, y - side, r), (x + side, y + side, r)]
    };
    for (lo, hi, rows, drop) in [(B::Pelvis, B::Spine, [12.0, 15.0, 18.0], 0.0), (B::Spine, B::Chest, [7.0, 9.5, 12.0], 0.0), (B::Chest, B::Neck, [1.5, 4.0, 6.0], 0.9)] {
        for (x, y, r) in trunk(lo, hi, rows, drop) {
            add(x, y, if a.has_trunk() { r } else { 0.0 });
        }
    }
    let head = at(B::Head);
    // (heads that people are born with, large and small, and then those that nobody was born with)
    let up = turn * (a.frames.rot(B::Head) * Vec3::Y) * if (7.5..=14.4).contains(&s.head_h) { 1.0 } else { (s.head_h / 12.6).max(0.2) };
    add(head + up * 0.12, head + up * 0.26, s.head_w * 0.44);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let thick = |q: bloom_core::body::shape::Sec| q.hw.max(q.hf).max(q.hb) + 0.7;
        // (what is not there keeps its place in the list, and is no thicker than nothing)
        let (arm, leg) = (a.has_arm(i) as i32 as f32, a.has_leg(i) as i32 as f32);
        let [_, ua, fa, ha, ..] = B::arm(side);
        add(at(ua), at(fa), thick(s.arm(side, 4.0)) * arm);
        add(at(fa), at(ha), thick(s.arm(side, 13.0)) * arm);
        let [t, k, f, _] = B::leg(side);
        add(at(t), at(k), thick(s.leg(side, 6.0)) * leg);
        add(at(k), at(f), thick(s.leg(side, 17.0)) * leg);
    }
    if a.cloth.is_some() {
        // and cloth holds a chain off the legs beneath it
        for c in 0..COLS {
            let k = [1, 3, ROWS].map(|r| at(B::knot(c, r)));
            add(k[0], k[1], 1.0);
            add(k[1], k[2], 1.0);
        }
    }
    v
}
/// The bone each of the first fifteen of those goes by.
const ROUND_BONE: [B; 15] = [B::Pelvis, B::Pelvis, B::Spine, B::Spine, B::Chest, B::Chest, B::Head, B::UArmL, B::FArmL, B::ThighL, B::ShinL, B::UArmR, B::FArmR, B::ThighR, B::ShinR];
pub fn bone(a: &Animator, b: B, pos: Vec3, yaw: f32) -> Affine3A {
    bone_at(a, b, &Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos))
}
pub fn bone_at(a: &Animator, b: B, node: &Affine3A) -> Affine3A {
    *node * Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * a.frames.0[b.i()]
}
/// The bone under a point of the world, where it is now, and where on the skin that point would be if it were on them.
pub fn nearest_bone(a: &Animator, pos: Vec3, yaw: f32, at: Vec3) -> (B, Affine3A, Vec3) {
    nearest_bone_at(a, &Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos), at)
}
pub fn nearest_bone_at(a: &Animator, node: &Affine3A, at: Vec3) -> (B, Affine3A, Vec3) {
    let mut best = (f32::MAX, B::Chest, at);
    for (q, b) in rounds_at(a, node, Vec3::ZERO).iter().zip(ROUND_BONE) {
        if q.r <= 0.0 {
            continue;
        }
        let d = q.b - q.a;
        let mid = q.a + d * ((at - q.a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let off = at - mid;
        let far = off.length() - q.r;
        if far < best.0 {
            best = (far, b, mid + off.clamp_length_max(q.r * 0.8));
        }
    }
    (best.1, bone_at(a, best.1, node), best.2)
}

/// Fit a thing to a grip: its working end along the thumb, its front along the fingers.
pub fn in_hand(grip: &Affine3A, id: u16, right: bool) -> Affine3A {
    let up = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let hold = things::hold_at(id);
    // round things sit in front of the palm rather than inside it
    let fat = item::prop_of(id).map_or(0.6, |k| (bloom_core::world::props::DEFS[k as usize].size[0] * 0.32).min(3.0));
    let fat = if id == things::CHAIN_END { 0.0 } else { fat };
    let palm = Vec3::new(if right { -fat } else { fat }, 0.0, 0.0);
    // models are in texels already, but the mesh is in blocks
    *grip * Affine3A::from_translation(palm) * Affine3A::from_quat(up) * Affine3A::from_translation(Vec3::new(0.0, -hold, 0.0))
}

// ---------------------------------------------------------------- for whoever points at somebody who hangs in a works, or walks into them (`works_hand.rs`)

/// Where a line of sight meets somebody as they are drawn: how far along it that is, how far up them (0 the soles .. 1 the crown), and on which side of their middle (-1 .. 1, to their right).
#[derive(Clone, Copy, Debug)]
pub struct Met {
    pub dist: f32,
    pub high: f32,
    pub side: f32,
}
/// How far along a line of sight something round is met that goes from one place to another and is so thick.
pub(crate) fn meets_round(eye: Vec3, dir: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    let (u, w) = (b - a, eye - a);
    let (uu, ud) = (u.length_squared().max(1e-6), u.dot(dir));
    let den = uu - ud * ud;
    let s = if den > 1e-6 { (w.dot(u) - ud * w.dot(dir)) / den } else { 0.0 }.clamp(0.0, 1.0);
    let t = s * ud - w.dot(dir);
    let off = (w + dir * t - u * s).length_squared();
    (off < r * r).then(|| t - (r * r - off).sqrt()).filter(|t| *t > -r)
}
/// The same for a box, however that is turned: from its own metres to the world's.
pub(crate) fn meets_box(eye: Vec3, dir: Vec3, at: &Affine3A, lo: Vec3, hi: Vec3) -> Option<f32> {
    let own = at.inverse();
    let d = own.transform_vector3(dir).map(|v| if v.abs() < 1e-6 { 1e6 } else { 1.0 / v });
    space::ray_box(own.transform_point3(eye), d, lo, hi).map(|h| h.0)
}
impl Doll {
    /// The box that whoever is only a head fills, or a block: in their own space, metres.
    fn boxed(&self) -> Option<(Vec3, Vec3)> {
        let rig = self.rig.bind();
        if let Some(q) = rig.figure().and_then(|f| f.pressed.as_ref()) {
            let s = Vec3::from(q.size);
            return Some((Vec3::new(-0.5 * s.x, 0.0, -0.5 * s.z), Vec3::new(0.5 * s.x, s.y, 0.5 * s.z)));
        }
        let a = rig.anim.as_ref().filter(|a| !a.has_trunk())?;
        // (a hair larger than it is: nobody aims at the tip of a nose)
        let (s, end) = (laid::size(&a.shape) * 1.10, a.frames.0[B::Head.i()].transform_point3(-a.rest.at(B::Head)) / 32.0);
        Some((end - Vec3::new(0.5 * s.x, 0.0, 0.5 * s.z), end + Vec3::new(0.5 * s.x, s.y, 0.5 * s.z)))
    }
}
impl Cast {
    /// Does a line of sight meet somebody, just as they are drawn, limb by limb?
    pub fn met(&self, id: Id, eye: Vec3, dir: Vec3, reach: f32) -> Option<Met> {
        let d = self.dolls.get(&id).filter(|d| !d.hidden)?;
        if (d.pos - eye).length() > reach + 2.4 { return None; }
        if let Some((lo, hi)) = d.boxed() {
            let t = meets_box(eye, dir, &d.node, lo, hi).filter(|t| *t < reach)?;
            let p = d.node.inverse().transform_point3(eye + dir * t);
            return Some(Met { dist: t, high: ((p.y - lo.y) / (hi.y - lo.y).max(0.01)).clamp(0.02, 0.99), side: (p.x / (hi.x - lo.x).max(0.01) * 2.0).clamp(-1.0, 1.0) });
        }
        let rig = d.rig.bind();
        let a = rig.anim.as_ref()?;
        let t = rounds_at(a, &d.node, Vec3::ZERO).into_iter().filter(|r| r.r > 0.0).filter_map(|r| meets_round(eye, dir, r.a, r.b, r.r + 0.02)).fold(f32::MAX, f32::min);
        if t >= reach { return None; }
        let p = d.node.inverse().transform_point3(eye + dir * t.max(0.0));
        Some(Met { dist: t.max(0.0), high: (p.y / d.now.tall.max(0.4)).clamp(0.02, 0.99), side: (p.x / 0.26).clamp(-1.0, 1.0) })
    }
    /// The solid parts of whoever something has hold of near a place, and whose they are: legs that come by at the height of one's face.
    pub fn round_about(&self, at: Vec3, r: f32) -> Vec<(Id, Vec<Round>)> {
        self.dolls.iter().filter(|(id, d)| !d.hidden && self.milled.contains_key(*id) && (d.pos - at).length() < r + 1.6).filter_map(|(id, d)| {
            if let Some((lo, hi)) = d.boxed() {
                let (m, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
                let c = d.node.transform_point3(m);
                return Some((*id, vec![Round { a: c, b: c, r: h.x.max(h.z), vel: d.vel }]));
            }
            let rig = d.rig.bind();
            Some((*id, rounds_at(rig.anim.as_ref()?, &d.node, d.vel).into_iter().filter(|q| q.r > 0.0).collect()))
        }).collect()
    }
}
impl Cast {
    /// Somebody as they are drawn at this moment, for whoever draws them with many others (`works_many.rs`): what they are made of, how they hold themselves, their face, and where all of that
    /// is. Nothing, of whoever has only just come.
    pub(crate) fn as_seen(&self, id: Id) -> Option<(PersonMesh, bloom_core::body::skeleton::Frames, bloom_core::body::face::FaceState, Affine3A)> {
        let d = self.dolls.get(&id).filter(|d| d.age > 20 && d.born.is_none() && !d.hidden)?;
        let rig = d.rig.bind();
        let (p, _) = rig.stuff()?;
        Some((p.clone(), rig.anim.as_ref()?.frames.clone(), rig.face.clone(), d.node))
    }
    /// Where the bottom of somebody's spine is who stands on their own feet just now, and which way they look, in the world: for whatever takes hold of them next. Nothing, of whoever is not to be
    /// seen, or lies there.
    pub(crate) fn on_their_feet(&self, id: Id) -> Option<Affine3A> {
        let d = self.dolls.get(&id).filter(|d| d.age > 4 && !d.hidden && !d.lies() && d.born.is_none())?;
        let rig = d.rig.bind();
        let up = rig.anim.as_ref()?.frames.pos(bloom_core::body::skeleton::B::Pelvis) / bloom_core::body::shape::PX;
        Some(Affine3A::from_rotation_translation(Quat::from_rotation_y(d.yaw), d.node.transform_point3(up)))
    }
    /// Does one see them just now, by themselves or among many?
    pub(crate) fn is_seen(&self, id: Id) -> bool {
        self.many.contains_key(&id) || self.dolls.get(&id).is_some_and(|d| !d.hidden && d.walled == 0 && d.age > 4 && d.rig.is_visible())
    }
    /// Somebody for whom there is no doll (yet): the number of what they look like, that, what the tailor has made of it, and how they are. Nothing, as long as the tailor is not through.
    pub(crate) fn made(&self, id: Id) -> Option<(&PersonLook, &PersonMesh, &Puppet)> {
        let (_, look, mesh) = self.ready.get(&id)?;
        Some((&**look, &**mesh, self.latest.iter().find(|p| p.id == id)?))
    }
    pub(crate) fn made_as(&self, id: Id) -> Option<u64> {
        self.ready.get(&id).map(|r| r.0)
    }
    pub(crate) fn has_doll(&self, id: Id) -> bool {
        self.dolls.contains_key(&id)
    }
    /// A number that is another when they look different.
    pub(crate) fn looks(&self, id: Id) -> Option<u64> {
        self.dolls.get(&id).map(|d| d.key)
    }
    /// Is there somebody who has them for themselves just now: whoever talks to them, whoever carries them, the small window?
    pub(crate) fn is_taken(&self, id: Id) -> bool {
        self.sitter == id || self.host == id || self.scene.as_ref().is_some_and(|s| s.id == id) || self.borne.contains_key(&id) || self.palmed.is_some_and(|p| p.0 == id)
    }
}
