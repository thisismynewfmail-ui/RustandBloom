//! The player's side of the glass: a body that collides, eyes that aim, and every
//! question the interface asks of the world.

use crate::cast::{Cast, Held, Scene};
use crate::conv;
use crate::rig::NpcRig;
use crate::world::BloomWorld;
use bloom_core::anim::clip::Act;
use bloom_core::anim::expr::Signs;
use bloom_core::anim::links::Round;
use bloom_core::anim::servo::Make;
use bloom_core::anim::{Drive, Stance};
use bloom_core::body::build;
use bloom_core::body::skeleton::B;
use bloom_core::body::wardrobe::{self, Slot};
use bloom_core::civ::history::Kind as Size;
use bloom_core::droid::book::Voice as Pitch;
use bloom_core::droid::code::Cast as Boards;
use bloom_core::droid::{Class as Trade, Lump};
use bloom_core::life::folk;
use bloom_core::life::hands::*;
use bloom_core::life::item::{self, *};
use bloom_core::life::live::{dir_of, React};
use bloom_core::life::mind::{wellbeing, Goal};
use bloom_core::life::person::{Id, *};
use bloom_core::life::presence::Social;
use bloom_core::life::recall::{About, Haunt};
use bloom_core::life::rooms;
use bloom_core::life::space::{self, Bulk, Solid, Space, Touch};
use bloom_core::life::stage::{signs, Event, Stage, You};
use bloom_core::life::talk::{self, Parley, Upshot};
use bloom_core::life::tidings::Tone;
use bloom_core::life::wrought::wares::Does;
use bloom_core::mood::Mood;
use bloom_core::rng::Rng;
use bloom_core::time::{Clock, DAY};
use bloom_core::world::block::{self, *};
use bloom_core::world::chunk::Reader;
use bloom_core::world::things;
use glam::Vec3;
use godot::classes::{ArrayMesh, ImageTexture};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::atomic::Ordering::Relaxed;

/// What is being worked at.
#[derive(Clone, Copy, PartialEq)]
enum Work { Cell((i32, i32, i32)), Prop(u32), Wheels(u32) }
/// How far along it is; how long it takes with what is in the hand; and how long ago the last blow fell. It does not matter
/// whether one keeps at it or lands blow after blow.
#[derive(Clone, Copy)]
struct Dig { what: Work, done: f32, need: f32, with: u16, rest: f32 }
const FORGET: f32 = 2.5;
fn work_of(a: &Aim) -> Option<(Work, f32)> {
    Some(match a {
        Aim::Block { cell, dist, .. } => (Work::Cell(*cell), *dist),
        Aim::Prop { prop, dist, .. } => (Work::Prop(prop.id), *dist),
        Aim::Wheels { id, dist, .. } => (Work::Wheels(*id), *dist),
        _ => return None,
    })
}

#[derive(Default)]
pub struct Play {
    pub on: bool,
    /// the weather over their head
    pub sky: bloom_core::world::weather::Local,
    /// how they are lit, and what has come down on them
    pub lit: bloom_core::world::lit::Lit,
    /// where they have just set a foot, and which one is next
    pub print: Option<(Vec3, f32, f32)>,
    left_foot: bool,
    pub pos: Vec3,
    pub vel: Vec3,
    pub touch: Touch,
    pub tall: f32,
    pub yaw: f32,
    pub look: Vec3,
    pub eye: Vec3,
    pub crouch: bool,
    pub drawn: bool,
    pub slot: usize,
    pub form: u16,
    seat: Option<(Vec3, f32, f32)>,
    sol: Solid,
    space: Space,
    aimed: Option<Aim>,
    /// as much room as a block takes up that is looked at
    edges: Vec<[f32; 6]>,
    dig: Option<Dig>,
    cool: f32,
    /// so long until the button that uses what is in the hand counts as pressed anew
    again: f32,
    /// what they stand on, if it is something that moves
    footing: Option<crate::movers::Footing>,
    pub parley: Option<Parley>,
    icons: FxHashMap<(u16, u64), Gd<ImageTexture>>,
    /// and how many pixels across they are
    icon_px: i32,
    gait: f32,
    /// arms, legs, and the whole
    rigs: Vec<Gd<NpcRig>>,
    /// where the double's eyes are: aside, up, and which way one faced a moment ago
    glance: (f32, f32, f32),
    held: [Held; 2],
    /// a brolly in the hand; whether one is falling so fast that it ought to open, and whether it will rain within ten minutes
    brolly: Option<Brolly>,
    falls: bool,
    rains: bool,
    looked_up: f32,
    /// what somebody has been made into, if that is what one holds; and how it is in each of one's hands (`goods.rs`)
    thing: Option<std::sync::Arc<bloom_core::droid::wrought::Drawn>>,
    made: [crate::parts::Bit; 2],
    /// what one has on that was somebody, and how it hangs on the whole of one
    worn: crate::goods::Worn,
    plates: Vec<crate::parts::Bit>,
    key: u64,
    /// in which of the two modes one's own body was asked for (`bloom_core::body::real`)
    real: bool,
    body: f32,
    mood: Mood,
    signs: Signs,
    hurt: [f32; 6],
    act: Option<(Act, f32)>,
    carry: f32,
    /// held in the air at a point, for a little longer
    lifted: Option<(Vec3, f32)>,
    /// flies; and has flown, and not stood on anything since
    flies: bool,
    soft: bool,
    kick: f32,
    stride: f32,
    rng: Option<Rng>,
    /// what the hand holds, and how much is left in it
    item: Option<(u16, u32)>,
    /// the same as it looks (`Stack::look`)
    look_of: u32,
    /// whoever is between one's hands, or a piece of somebody
    pub palms: crate::palms::Palms,
    /// what one is put together out of oneself, if one was
    make: Option<Make>,
    /// and the piece of somebody on a rack that was last pointed at: which rack, which peg, and what it is
    peg: Option<(u32, u8, Lump)>,
    /// something of a scrap works that is nobody, and was pointed at last; and where in one whatever is in the hand would go (`works_hand.rs`)
    good: Option<(crate::works_hand::Lot, bloom_mill::flow::Tok)>,
    there: Option<(crate::works_hand::Lot, bloom_core::life::mill::touch::There)>,
    /// one hangs on a frame of the Line oneself; and how long it is since one did last
    pub hooked: Option<crate::works_hand::Hooked>,
    unhooked: f32,
    /// more of what that takes, in the bag
    spare: u32,
    /// share of a grown man's strength
    muscle: f32,
    /// what one sits in, and in which seat
    pub ride: Option<(u32, usize)>,
    /// out of it already, whatever the last word from the simulation was
    pub left: f32,
    /// what hands and feet are doing: onward or back, which way, and whether they hold it still
    pub drive: (f32, f32, bool),
    /// the weapon in the hand, and the finger on it
    pub trig: crate::trigger::Trigger,
    /// how well they shoot, and how well they fight
    pub skill: [f32; 2],
    /// the same weapon in the hands of each of one's bodies: the arms one sees, and the whole of one
    arms: [crate::arms::Arm; 2],
    slung: [crate::arms::Arm; 2],
    hung: [Option<bloom_arms::Piece>; 2],
    /// the last blow one has had, and what has not passed off yet
    blow: Option<bloom_core::anim::reel::Reel>,
    woe: bloom_core::anim::reel::Woe,
    shock: f32,
}

/// An umbrella that has one by the hand: its number, whether it is up, and how fast one comes down under it, metres in a second.
#[derive(Clone, Copy, Debug)]
struct Brolly {
    no: u32,
    up: bool,
    fall: f32,
}

/// The arms are seen through a longer lens than the world, or they would stretch.
pub const ARM_LENS: f32 = 1.45;

impl Play {
    /// Nobody goes on sitting on what is not there any more, nor where the floor has gone from under the chair.
    fn stand_up_from(&mut self, a: &Aim) {
        let Some((at, ..)) = self.seat else { return };
        let b = match a {
            Aim::Prop { prop, .. } => space::prop_box(prop),
            Aim::Block { cell: c, .. } => [c.0 as f32 + 0.2, c.1 as f32 + 0.4, c.2 as f32 + 0.2, c.0 as f32 + 0.8, c.1 as f32 + 0.8, c.2 as f32 + 0.8],
            _ => return,
        };
        if at.x > b[0] - 0.2 && at.x < b[3] + 0.2 && at.z > b[2] - 0.2 && at.z < b[5] + 0.2 && at.y > b[1] - 0.3 && at.y < b[4] + 0.3 {
            self.seat = None;
        }
    }
    /// The word from the simulation on what one sits in.
    pub fn rides(&mut self, r: Option<(u32, usize)>) {
        if self.left > 0.0 && r.is_some() {
            return;
        }
        if r.is_none() && self.ride.is_some() && self.left <= 0.0 {
            // thrown out, or lifted out, or it is gone from under one
            self.eye = self.pos + Vec3::Y * self.tall * 0.925;
        }
        if r != self.ride {
            self.drive = Default::default();
            self.vel = Vec3::ZERO;
            self.seat = None;
        }
        self.ride = r;
    }
    /// The number of the lantern in one's hand, if it is open.
    pub fn lamp(&self) -> Option<u32> {
        self.thing.as_ref().filter(|d| d.kind == "lantern" && d.awake && d.set > 0).map(|d| d.no)
    }
    /// Note what the gardener's pointer rests on.
    pub fn pointed(&mut self, a: Aim) {
        self.aimed = Some(a);
    }
    pub fn last_pointed(&self) -> Option<Aim> {
        self.aimed.clone()
    }
    /// Have the arms do something for a moment.
    pub fn gesture(&mut self, a: Act, secs: f32) {
        self.act = Some((a, secs));
    }
    pub fn holding(&self, id: u16) -> bool {
        self.item.is_some_and(|i| i.0 == id)
    }
    /// Where one of the fists appears in the world. One's own arms are seen through a longer
    /// lens than everything else (`person.gdshader`), so in the first person the hand is not
    /// quite where the bones are.
    pub fn fist(&self, cam: Transform3D, arms: Transform3D, right: bool, third: bool) -> Option<Vec3> {
        let [near, _, full, ..] = self.rigs.as_slice() else { return None };
        if third {
            let g = full.bind().anim.as_ref()?.grip(right);
            return Some(conv::g3(full.get_transform() * conv::v3(Vec3::from(g.translation) / 32.0)));
        }
        let g = near.bind().anim.as_ref()?.grip(right);
        let p = arms * conv::v3(Vec3::from(g.translation) / 32.0);
        Some(conv::g3(cam * Vector3::new(p.x * ARM_LENS, p.y * ARM_LENS, p.z)))
    }
    /// Where the whole of one stands, as others see it.
    pub fn body_at(&self) -> Transform3D {
        self.rigs.get(2).map_or(Transform3D::IDENTITY, |r| r.get_transform())
    }
    /// The solid parts of one's own body, where one sees them (`cast::rounds`): from outside all of it, and out of one's
    /// own eyes the two arms in front of one, the rest being nothing at all.
    pub fn rounds(&self, cam: Transform3D, arms: Transform3D, third: bool) -> Vec<Round> {
        let [near, _, full, ..] = self.rigs.as_slice() else { return vec![] };
        if third {
            let t = full.get_transform();
            return full.bind().anim.as_ref().map_or_else(Vec::new, |a| crate::cast::rounds(a, conv::g3(t.origin), t.basis.get_euler().y, self.vel));
        }
        let rig = near.bind();
        let Some(a) = rig.anim.as_ref() else { return vec![] };
        let seen = |p: Vec3| { let p = arms * conv::v3(p); conv::g3(cam * Vector3::new(p.x * ARM_LENS, p.y * ARM_LENS, p.z)) };
        crate::cast::rounds(a, Vec3::ZERO, 0.0, Vec3::ZERO).into_iter().take(15).enumerate().map(|(i, r)| Round { a: seen(r.a), b: seen(r.b), r: if matches!(i, 7 | 8 | 11 | 12) { r.r * 1.3 } else { 0.0 }, vel: self.vel }).collect()
    }
    /// The weapon in one's own hands, from its own texels to the world, as nearly as the longer lens allows.
    pub fn weapon_at(&self, cam: Transform3D, arms: Transform3D, third: bool) -> Option<(bloom_arms::Piece, glam::Affine3A)> {
        let whole = |t: Transform3D| glam::Affine3A::from_cols(conv::g3(t.basis.col_a()).into(), conv::g3(t.basis.col_b()).into(), conv::g3(t.basis.col_c()).into(), conv::g3(t.origin).into());
        let [near, full] = &self.arms;
        if third {
            return Some((full.piece()?, whole(self.rigs.get(2)?.get_transform()) * full.at));
        }
        let m = whole(arms) * near.at;
        let p = m.translation;
        Some((near.piece()?, whole(cam) * glam::Affine3A { translation: glam::Vec3A::new(p.x * ARM_LENS, p.y * ARM_LENS, p.z), ..m }))
    }
    /// What has been done to one and has not passed off yet.
    pub fn woe(&self) -> bloom_core::anim::reel::Woe {
        self.woe
    }
}

/// A few drops of whatever it is, followed to wherever they land.
fn drops(terrain: &Option<Gd<crate::terrain::BloomTerrain>>, at: Vec3, dir: Vec3, amount: f32) -> VarArray {
    let mut lands = VarArray::new();
    let Some(t) = terrain else { return lands };
    let store = t.bind().store.clone();
    let mut rd = Reader::new(&store);
    let mut g = Rng::new((at.x * 97.0) as u64 ^ (at.z * 131.0) as u64);
    for _ in 0..(1 + (amount * 4.0) as i32).min(5) {
        let d = (dir * 0.9 + Vec3::new(g.range(-0.5, 0.5), g.range(-1.1, -0.2), g.range(-0.5, 0.5))).normalize_or(Vec3::NEG_Y);
        if let Some(h) = space::cast(&mut rd, at, d, 3.2, false) {
            lands.push(&vdict! { "at" => conv::v3(h.at), "normal" => conv::v3(h.normal), "size" => g.range(0.25, 0.6) * (0.6 + amount), "seed" => g.f32() }.to_variant());
        }
    }
    lands
}

/// Move the player by something other than their own will: a chain, a shoulder. As far as the
/// walls allow, and no further.
fn nudge(q: &mut Play, r: &mut Reader, spans: Option<&std::sync::Arc<space::Spans>>, by: Vec3, h: f32) {
    if by.length_squared() < 1e-9 {
        return;
    }
    let by = by.clamp_length_max(0.4);
    let m = Vec3::splat(0.8) + by.abs();
    q.sol.gather(r, spans, q.pos - m, q.pos + m + Vec3::Y * h);
    let mut v = by;
    space::slide(&mut q.sol, r, &mut q.pos, &mut v, Bulk { r: 0.27, h }, 1.0, 0.62);
}

/// How far off whatever is that one points at; `reach`, if it is nothing.
fn off(a: &Aim, reach: f32) -> f32 {
    match a { Aim::None => reach, Aim::Block { dist, .. } | Aim::Prop { dist, .. } | Aim::Person { dist, .. } | Aim::Thing { dist, .. } | Aim::Beast { dist, .. } | Aim::Wheels { dist, .. } | Aim::Nest { dist, .. } => *dist }
}
type OfTheWorks = ((crate::works_hand::Lot, bloom_mill::flow::Tok), bloom_core::life::mill::touch::Touch, crate::works_hand::Under);
/// What one points at in a scrap works, when what one sees there (`u`) comes before what the books say is behind it (`a`): somebody; or something that is nobody, and what is to be said of it.
fn in_the_works(st: &Stage, a: Aim, u: &crate::works_hand::Under) -> (Aim, Option<OfTheWorks>) {
    use crate::works_hand::Points;
    // (whatever hangs on a frame of pegs hangs within the box round that)
    let within = if let Aim::Prop { prop, .. } = &a { if prop.kind == bloom_core::world::props::p::PEG_FRAME { 0.9 } else { 0.0 } } else { 0.0 };
    if u.dist > off(&a, 99.0) + within { return (a, None); }
    match u.what {
        Points::Somebody(id) => (Aim::Person { id, at: u.at, dist: u.dist, h: u.high, side: u.side }, None),
        Points::Thing(lot, tok) => match st.of_the_works(lot, tok) { Some(t) => (Aim::None, Some(((lot, tok), t, *u))), None => (a, None) },
    }
}

fn named(d: &VarDictionary, k: &str) -> String {
    d.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default()
}
fn number(d: &VarDictionary, k: &str, e: f64) -> f64 {
    d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).unwrap_or(e)
}

/// Somebody new, as the title page describes them: `given family male culture age seed`.
fn draft(o: &VarDictionary, clock: &Clock, town: u16) -> (Person, Rng) {
    let seed = number(o, "seed", 7.0) as u64;
    let mut r = Rng::new(seed ^ 0x91A7);
    let culture = number(o, "culture", 0.0).clamp(0.0, 8.0) as u8;
    let male = o.get("male").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
    let age = (number(o, "age", 24.0) as f32).max(18.0);
    let year = clock.year_days() as f64 * DAY;
    let (given, family) = (named(o, "given"), named(o, "family"));
    let fam = if family.is_empty() { bloom_core::civ::names::family(culture, &mut r).to_string() } else { family };
    let mut p = folk::newborn(folk::founder(culture, male, seed, &mut r), culture, &fam, clock.t - age as f64 * year, town, &mut r);
    p.id = PLAYER;
    if !given.is_empty() {
        p.given = given;
    }
    p.coins = 24.0;
    p.role = Role::Wanderer;
    let ph = p.pheno();
    p.tags = folk::persona(&ph.temper, &mut r);
    p.hair = bloom_core::body::hair::HairStyle::random(male, age, &mut r);
    p.fat = 0.10 + 0.5 * ph.fat_set;
    p.muscle = 0.2 + 0.5 * ph.muscle;
    p.skills = [0.08; 16];
    let of = p.culture;
    folk::clothe(&mut p, of, clock, 0.35, &mut r);
    (p, r)
}

/// `"me"`, a lot as `Vector2i`, a chest as `Vector3i`, a person as a number.
fn box_of(v: &Variant) -> Box_ {
    if let Ok(r) = v.try_to::<Vector4i>() {
        if r.y == 1 { Box_::Cart(r.x as u32) } else { Box_::Room(r.x as u32) }
    } else if let Ok(l) = v.try_to::<Vector2i>() {
        Box_::Lot(l.x as u16, l.y as u16)
    } else if let Ok(c) = v.try_to::<Vector3i>() {
        Box_::Chest(c.x, c.y, c.z)
    } else if let Ok(i) = v.try_to::<i64>() {
        Box_::Person(i as Id)
    } else {
        Box_::Me
    }
}
fn box_to(b: Box_) -> Variant {
    match b {
        Box_::Me => "me".to_variant(),
        Box_::Lot(t, l) => Vector2i::new(t as i32, l as i32).to_variant(),
        Box_::Chest(x, y, z) => Vector3i::new(x, y, z).to_variant(),
        Box_::Person(i) => (i as i64).to_variant(),
        Box_::Room(i) => Vector4i::new(i as i32, 0, 0, 0).to_variant(),
        Box_::Cart(i) => Vector4i::new(i as i32, 1, 0, 0).to_variant(),
    }
}

/// Whose rack is that, if it is not one's own, nor everybody's?
fn whose_rack(st: &Stage, a: &Aim) -> Id {
    if let Aim::Prop { prop, .. } = a { st.landlord(prop.pos[0].floor() as i32, prop.pos[2].floor() as i32) } else { 0 }
}
/// What the keys are for (`Stage::keys`); and one of them takes down what hangs on a rack, if that is what one is looking at. In somebody
/// else's house that is the last thing one would do, and is called what it is.
fn keys(st: &Stage, a: &Aim, hangs: bool) -> Vec<Verb> {
    let mut v = st.keys(a);
    if hangs {
        if whose_rack(st, a) == 0 { v.insert(0, Verb::Take) } else { v.push(Verb::Steal) }
    }
    v
}

/// How high somebody speaks, 1 being the middle of all voices.
pub fn voice_of(st: &mut Stage, id: Id) -> f32 {
    let clock = st.soc.clock;
    if id < 1 || id as usize >= st.soc.people.len() {
        return 1.0;
    }
    // (whoever is just being taken out of something has only what is left in themselves to speak with)
    let thin = if st.speaks_thinly(id) { 1.25 } else { 1.0 };
    let p = st.soc.p_mut(id);
    if let Some(d) = &p.droid {
        // what it was drawn to sound like, by its works and by its boards; a cracked voice box sags, and one that is nearly empty runs slow
        let k = match d.model().voice { Pitch::He => 0.72, Pitch::She => 1.14, Pitch::It => 0.94 };
        let k = k * match d.class() { Trade::Basic => 0.98, Trade::Fembot => 1.0, Trade::Nandroid => 1.10, Trade::Labor => 0.66, Trade::Misc => 1.16 };
        let size = (d.head.shape().head_h / 12.6).clamp(0.5, 2.0);
        return thin * k * (1.0 + 0.05 * Boards::of(&p.genome).pitch.clamp(-2.4, 2.4)) * size.powf(-0.25) * (0.88 + 0.12 * d.head.sound()) * (0.84 + 0.16 * (d.charge / 0.14).clamp(0.0, 1.0));
    }
    let ph = p.pheno();
    let age = p.age(&clock);
    let grown = if p.male { 0.66 } else { 1.12 };
    let k = if age < 15.0 { 1.62 - age * 0.03 } else { grown * (1.0 + (165.0 - ph.height) * 0.006) };
    k * if age > 60.0 { 0.94 } else { 1.0 }
}

/// Whose make a piece of furniture is, for which house, and which copy, in the number its picture is asked for by; and out of it again.
fn made_as([culture, tier, copy]: [u32; 3]) -> u64 {
    1 << 62 | (culture as u64 & 255) << 40 | (tier as u64 & 255) << 32 | copy as u64
}
fn as_made(look: u64) -> (u8, u8, u32) {
    ((look >> 40) as u8, (look >> 32) as u8, look as u32)
}
pub fn stack_dict(s: &Stack) -> VarDictionary {
    let d = s.def();
    let kind = match d.kind {
        What::Block => "block", What::Goods => "goods", What::Material => "material", What::Food { .. } => "food", What::Use(_) => "tool", What::Weapon(_) => "weapon", What::Ammo => "ammo",
        What::Heal(_) => "medicine", What::Seed(_) => "seed", What::Wear => "clothing", What::Coin => "coin", What::Part => "part",
    };
    let look = s.wear.as_ref().map_or(if matches!(s.id, FLOWER_SEED | CUT_FLOWER | block::SAPLING) { s.data as u64 } else { s.made().map_or(s.cut as u64, made_as) }, |g| g.seed as u64 ^ (g.quality as u64) << 32 ^ (g.def as u64) << 40);
    let info = match d.kind {
        What::Food { food, water, drunk, .. } => format!("feeds {:.0}, quenches {:.0}{}", food * 100.0, water * 100.0, if drunk > 0.0 { ", strong" } else { "" }),
        What::Weapon(a) if a.ammo != 0 => format!("harm {:.0}, {} in it", a.damage * a.pellets as f32, s.data),
        What::Weapon(a) => format!("harm {:.0}, reach {:.1} m", a.damage, a.reach),
        What::Wear => { let g = &wardrobe::DEFS[(s.id - WEAR0) as usize]; format!("warmth {:.0}, protection {:.0}", g.warm * 100.0, g.armor * 100.0) }
        // (of what has been bred, which)
        _ if s.text.is_some() && matches!(s.id, FLOWER_SEED | CUT_FLOWER | block::SAPLING) => { let t = s.text.as_deref().unwrap_or_default(); t.chars().take(1).flat_map(char::to_uppercase).chain(t.chars().skip(1)).collect() }
        What::Ammo | What::Material => crate::cards::good_for(s.id).to_string(),
        // (what has been done to better it goes about with it)
        What::Block if s.data > 0 && BLOCKS[s.id as usize].kind == block::Kind::Model => rooms::GRADES.get(s.data as usize).map_or(String::new(), |g| format!("a {g} bench")),
        _ => String::new(),
    };
    // how many shots there are in it, of how many
    let room = s.arm().map_or(0, |a| a.load as i64);
    let mut out = vdict! { "load" => if room > 0 { s.data as i64 } else { 0 }, "room" => room, "id" => s.id as i64, "name" => s.name().as_str(), "n" => s.n as i64, "q" => s.q as i64, "kind" => kind, "value" => s.value(), "weight" => d.weight * s.n as f32, "max" => d.stack as i64, "look" => look as i64, "cut" => s.cut == 0 && s.id < PROP0 && matches!(BLOCKS[s.id as usize].kind, block::Kind::Mat | block::Kind::Glass), "info" => info.as_str(), "stolen" => s.owner != 0, "locked" => s.locked() };
    if let Some(w) = bloom_core::life::plenty::work(s) {
        out.set("work", w.as_str());
    }
    crate::parts::tell(s, &mut out);
    crate::cards::tell(s, &mut out);
    crate::droids::tell(s, &mut out);
    out
}
/// The same, by somebody who knows whose arm that was, and who is in that head.
pub fn told(st: &Stage, s: &Stack) -> VarDictionary {
    let mut d = stack_dict(s);
    crate::goods::tell(&st.soc, s, &mut d);
    let Some(l) = s.lump.as_deref() else { return d };
    let named = |i: Id| st.soc.people.get(i as usize).filter(|_| i != 0).map(|p| if i == PLAYER { "you".to_string() } else { p.name() });
    if let Some(n) = named(l.limb.first) {
        d.set("was", n.as_str());
    }
    if let Some(p) = st.soc.people.get(l.limb.soul as usize).filter(|_| l.limb.soul != 0) {
        // (it is somebody, and is called by their name)
        d.set("name", p.name().as_str());
        d.set("info", format!("{}, {:.1} kg, and {}", l.limb.plain(), l.mass(), if p.droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0) { "awake" } else { "dark" }).as_str());
    }
    d
}

impl BloomWorld {
    /// Something of a scrap works is under the crosshair that is nobody: what is said of it there.
    fn aim_at_goods(&mut self, lot: crate::works_hand::Lot, tok: bloom_mill::flow::Tok, t: bloom_core::life::mill::touch::Touch, u: crate::works_hand::Under) -> VarDictionary {
        let near = u.dist < 3.4;
        let bare = self.play.item.is_none() && !self.play.palms.busy();
        let verbs: Vec<Verb> = t.verbs.iter().copied().filter(|_| near).collect();
        let v: PackedStringArray = verbs.iter().map(|v| GString::from(v.text())).collect::<Vec<_>>().into();
        let take = bare && verbs.contains(&Verb::Take);
        let mut d = vdict! { "kind" => "goods", "name" => t.name.as_str(), "sub" => t.sub.as_str(), "verbs" => &v, "hand" => if take { "Take it" } else { "" }, "key" => bloom_core::rng::hash(tok as u64, &[lot.0 as i64, lot.1 as i64]) as i64, "droid" => false, "lift" => take, "kick" => false, "dist" => u.dist, "works" => true, "tok" => tok as i64 };
        if let Some(c) = u.corners {
            let (lo, hi) = c.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            d.set("box", Aabb::new(conv::v3(lo), conv::v3(hi - lo)));
            d.set("corners", &c.iter().map(|v| conv::v3(*v)).collect::<PackedVector3Array>());
        } else {
            d.set("box", Aabb::new(conv::v3(u.at - Vec3::splat(0.35)), Vector3::ONE * 0.7));
        }
        if let Some(s) = t.stack.as_ref().filter(|_| near) {
            if let Some(q) = self.stage(|st| told(st, s)) { d.set("item", &q); }
        }
        (self.play.good, self.play.aimed, self.play.peg) = (Some((lot, tok)), Some(Aim::None), None);
        self.play.edges.clear();
        self.last_aim = Some(d.clone());
        d
    }
    /// And the n-th thing that can be done with it is done.
    fn with_goods(&mut self, lot: crate::works_hand::Lot, tok: bloom_mill::flow::Tok, n: usize) -> VarDictionary {
        let slot = self.play.slot;
        let Some(verb) = self.stage(|st| st.of_the_works(lot, tok).and_then(|t| t.verbs.get(n).copied())).flatten() else { return VarDictionary::new() };
        self.play.good = None;
        if verb == Verb::Cling {
            let pos = self.play.pos;
            self.play.hooked = self.works.cling(lot, tok, pos);
            if let Some(k) = self.play.hooked { self.is_on_the_hook(k); }
            self.play.act = Some((Act::PickUp, 0.5));
            return vdict! { "done" => true };
        }
        let t = self.stage(|st| { st.you.slot = slot; st.takes_it_there(lot, tok) }).unwrap_or(Then::Nothing);
        self.play.act = Some((Act::PickUp, 0.5));
        self.play.aimed = None;
        let took = !matches!(t, Then::Say(_));
        let mut out = self.then(t);
        if took { out.set("up", 0i64); }
        out
    }
    /// One hangs there now: that is heard, and seen by whoever hangs beside one.
    fn is_on_the_hook(&mut self, k: crate::works_hand::Hooked) {
        self.news.push(Event::Sound { name: "chain", at: self.play.pos + Vec3::Y * self.play.tall, loud: 0.9 });
        if !k.meant { self.news.push(Event::Toast(Tone::Harm, "A frame has you by the collar. It goes on.".into())); }
        self.stage(|st| st.hangs_there_oneself(k.lot));
    }
    /// Take up whoever lies there and is nothing but a head, or a head on a trunk; or out of whatever they have been put into. Or a piece of
    /// somebody, off the ground or off its peg.
    fn take_up(&mut self, a: &Aim) -> VarDictionary {
        if let Some((lot, tok)) = self.play.good { return self.with_goods(lot, tok, 0); }
        if let Aim::Person { id, dist, .. } = a {
            // (the cuffs of whoever hangs there)
            if *dist < 3.4 && self.stage(|st| st.could_be_let_down(*id)).unwrap_or(false) {
                let t = self.stage(|st| st.enact(Verb::Free, a)).unwrap_or(Then::Nothing);
                self.play.act = Some((Act::PickUp, 0.7));
                return self.then(t);
            }
        }
        let Some(id) = self.stage(|st| st.takes_up(a)).flatten() else {
            // (nobody robs a shop with a slip of the wrong finger: there is a key for that, and it says so)
            let theirs = self.play.peg.is_some() && self.stage(|st| whose_rack(st, a) != 0).unwrap_or(true);
            return if theirs { VarDictionary::new() } else { self.take_part(a) };
        };
        match self.stage(|st| st.lift(PLAYER, id)) {
            Some(Ok(())) => {
                self.play.act = Some((Act::PickUp, 0.5));
                self.play.aimed = None;
                vdict! { "done" => true, "up" => id as i64 }
            }
            Some(Err(e)) => vdict! { "say" => e.as_str() },
            None => VarDictionary::new(),
        }
    }
    fn take_part(&mut self, a: &Aim) -> VarDictionary {
        let (peg, slot) = (self.play.peg.filter(|p| matches!(a, Aim::Prop { prop, .. } if prop.id == p.0)), self.play.slot);
        let t = self.stage(|st| {
            st.you.slot = slot;
            match peg {
                Some((prop, i, _)) => Some(st.off_a_peg(prop, i).map_or_else(Then::Say, |()| Then::Nothing)),
                None => st.take_part(a),
            }
        });
        let Some(Some(t)) = t else { return VarDictionary::new() };
        self.play.act = Some((Act::PickUp, 0.5));
        (self.play.aimed, self.play.peg) = (None, None);
        let mut out = self.then(t);
        out.set("up", 0i64);
        out
    }
    /// Whoever is between one's hands goes into the bag at one's own word, from some page or other. The belt turns away from their place in
    /// the same moment: whoever's ticket lies in the place that is chosen is in one's hands, and they would be out again before the bag
    /// was shut (`Stage::mind_the_hand`).
    pub fn put_away(&mut self, id: Id) -> Option<Result<(), String>> {
        let (sim, slot) = (self.sim.clone()?, self.play.slot);
        let r = self.stage(|st| {
            st.stow(PLAYER, id)?;
            let to = st.mind_the_hand(slot, Some(id)).1;
            // (the next step of the simulation reads it there)
            st.you.slot = to;
            sim.you.lock().slot = to;
            Ok(to)
        })?;
        Some(r.map(|to| (self.play.slot, self.play.palms.id) = (to, None)))
    }
    /// Put somebody centre stage, speaking for a while.
    pub fn stage_scene(&mut self, id: Id, talk: f32) {
        let mood = self.stage(|st| st.soc.p(id).mood).unwrap_or_default();
        let Some(c) = &mut self.cast else { return };
        let n = (talk * 10.0) as usize;
        let act = if talk > 0.0 { [Act::Gesture, Act::Explain, Act::None, Act::HandOnHip, Act::Shrug][n % 5] } else { Act::None };
        c.scene = Some(Scene { id, talk, act, act_t: talk, mood });
    }
    pub(crate) fn then(&mut self, t: Then) -> VarDictionary {
        match t {
            Then::Nothing => VarDictionary::new(),
            Then::Say(s) => vdict! { "say" => s.as_str() },
            Then::OpenBox(b) => vdict! { "box" => &box_to(b) },
            Then::OpenBench(b) => vdict! { "bench" => b as i64, "name" => BLOCKS[b as usize].name },
            Then::OpenTalk(i) => vdict! { "talk" => i as i64 },
            Then::OpenTrade(i) => vdict! { "trade" => i as i64 },
            Then::OpenMirror => vdict! { "mirror" => true },
            Then::OpenBook { title, text, paper, key } => vdict! { "book" => title.as_str(), "text" => text.as_str(), "paper" => paper.text(), "sign" => paper.sign(), "seed" => key.map_or(0, |k| k.0 as i64), "kind" => key.map_or(0, |k| k.1 as i64) },
            Then::OpenBoard => vdict! { "board" => true },
            Then::SitAt { at, yaw, h } => {
                self.play.seat = Some((at, yaw, h));
                vdict! { "sit" => true }
            }
            Then::SleepAt { at, .. } => vdict! { "sleep" => conv::v3(at) },
            Then::Tune(n) => vdict! { "tune" => n },
            Then::OpenPhone => vdict! { "phone" => true },
            Then::OpenDroid(i) => vdict! { "droid" => i as i64 },
            Then::OpenWorks { lot, page } => vdict! { "works" => Vector2i::new(lot.0 as i32, lot.1 as i32), "at" => page as i64 },
            Then::OpenShowroom(lot) => vdict! { "showroom" => Vector2i::new(lot.0 as i32, lot.1 as i32) },
            Then::OpenMill { lot, at } => self.opens_the_works(lot, at),
            Then::OpenStand(prop) => vdict! { "stand" => prop as i64 },
            Then::OpenNest { nest, at } => vdict! { "nest" => nest as i64, "at" => at.name() },
        }
    }

    /// Everything about someone that a careful observer could write down.
    pub fn dossier(&self, id: Id) -> Option<VarDictionary> {
        let sim = self.sim.as_ref()?;
        let st = sim.stage.lock();
        let s = &st.soc;
        if id as usize >= s.people.len() || id == 0 {
            return None;
        }
        let p = s.p(id);
        let clock = &s.clock;
        let who = |i: Id| if i == PLAYER { "you".to_string() } else { s.p(i).name() };
        let mut ties: Vec<&Tie> = p.ties.iter().collect();
        ties.sort_by(|a, b| (b.like.abs() + b.known + b.love).total_cmp(&(a.like.abs() + a.known + a.love)));
        let ties: VarArray = ties
            .iter()
            // (with a man's face on one does not say who one's friends are)
            .filter(|t| !(p.masked() && s.p(t.who).hatched()))
            .take(24)
            .map(|t| vdict! { "id" => t.who as i64, "name" => who(t.who).as_str(), "kin" => format!("{:?}", t.kin).as_str(), "like" => t.like, "trust" => t.trust, "love" => t.love, "fear" => t.fear, "known" => t.known, "alive" => s.p(t.who).alive() }.to_variant())
            .collect();
        let mut mem: Vec<&Memory> = p.memory.iter().collect();
        mem.sort_by(|a, b| b.when.total_cmp(&a.when));
        let mem: VarArray = mem.iter().take(24).map(|m| vdict! { "text" => s.tell(m).as_str(), "days" => (clock.t - m.when) / DAY, "sure" => m.sure, "feel" => m.feel, "from" => if m.from > 0 { who(m.from) } else { String::new() }.as_str() }.to_variant()).collect();
        let skills: VarArray = Skill::ALL.iter().map(|k| vdict! { "name" => k.name(), "v" => p.skill(*k) }.to_variant()).collect();
        let needs: VarArray = Needs::NAMES.iter().zip(p.need.list()).map(|(n, v)| vdict! { "name" => *n, "v" => v }.to_variant()).collect();
        let moods: VarArray = bloom_core::mood::Mood::NAMES.iter().zip(p.mood.list()).map(|(n, v)| vdict! { "name" => *n, "v" => v }.to_variant()).collect();
        let bag: VarArray = p.bag.slots.iter().map(|x| x.as_ref().map_or(Variant::nil(), |x| told(&st, x).to_variant())).collect();
        let wear: VarArray = wardrobe::ALL_SLOTS
            .iter()
            .map(|k| {
                let g = p.wear.items.iter().find(|g| g.slot() == *k);
                let mut d = vdict! { "slot" => format!("{k:?}").as_str(), "off" => p.wear.off.contains(k) };
                if let Some(g) = g {
                    let mut it = stack_dict(&Stack::garment(g.clone()));
                    if k.locked() {
                        // (it is on them, and it stays on them)
                        it.set("locked", true);
                    }
                    d.set("item", &it);
                }
                d.to_variant()
            })
            .collect();
        // ---- what they have in their heads of where things are, and of where they are
        let now = clock.t;
        let mut known: Vec<&Haunt> = p.haunts.iter().filter(|h| h.firm(now) > 0.06).collect();
        known.sort_by(|a, b| b.firm(now).total_cmp(&a.firm(now)));
        let sheet = |h: &Haunt, name: String, what: String| vdict! { "name" => name.as_str(), "what" => what.as_str(), "way" => s.whereabouts_of(h, p.at).as_str(), "firm" => h.firm(now), "worth" => h.worth, "times" => h.times as i64, "heads" => h.heads, "days" => ((now - h.when) / DAY) as f32, "from" => if h.from > 0 { who(h.from) } else { String::new() }.as_str() }.to_variant();
        let good = |l: (u16, u16)| Goal::ALL.iter().filter(|g| !matches!(g, Goal::Work | Goal::Sleep) && s.towns.get(l.0 as usize).and_then(|t| t.uses.get(**g as usize)).is_some_and(|v| v.contains(&l.1))).take(3).map(|g| g.text()).collect::<Vec<_>>().join(", ");
        let places: VarArray = known
            .iter()
            .filter(|h| matches!(h.what, About::Place | About::Thing(_) | About::Ground))
            .take(30)
            .map(|h| match (h.what, h.lot) {
                (About::Place, Some(l)) => sheet(h, s.lots.get(&l).map_or(String::new(), |f| if p.home.is_some_and(|q| (q.town, q.lot) == l) { "home".into() } else { f.name.clone() }), good(l)),
                (About::Thing(i), _) => sheet(h, format!("{}, lying about", item::def(i).name), "to pick up".into()),
                _ => sheet(h, "good ground".into(), "to gather from".into()),
            })
            .collect();
        let dreads: VarArray = known.iter().filter(|h| h.what == About::Dread).map(|h| sheet(h, h.lot.and_then(|l| s.lots.get(&l)).map_or("a place out of doors".into(), |f| f.name.clone()), "to keep away from".into())).collect();
        let seen: VarArray = known.iter().filter_map(|h| if let About::Soul(i) = h.what { Some(sheet(h, who(i), h.lot.and_then(|l| s.lots.get(&l)).map_or("last seen out of doors".into(), |f| format!("last seen at {}", f.name)))) } else { None }).collect();
        let plight = p.plight.as_ref().map_or_else(VarDictionary::new, |q| {
            let signs: VarArray = q.signs.iter().map(|(k, v)| vdict! { "text" => k.text(), "v" => *v }.to_variant()).collect();
            vdict! { "sure" => q.sure, "hope" => q.hope, "by" => if q.by > 0 { who(q.by) } else { String::new() }.as_str(), "hours" => ((now - q.since) / 60.0) as f32, "fails" => q.fails as i64, "signs" => &signs }
        });
        let fate = vdict! { "god" => p.fate.deathless, "paused" => p.fate.paused, "sated" => p.fate.sated };
        let word = p.word.as_ref().map_or(String::new(), |w| s.tell(&w.m));
        let social = p.pheno.as_ref().map(|ph| Social::of(p, ph, p.age(clock)));
        // ---- weapons: what they could do with which, what was done to them, and the one they cannot get out of their head
        let [well, some, none] = s.schooling(id).map(|v| PackedStringArray::from(v.into_iter().map(GString::from).collect::<Vec<_>>()));
        let sore: VarArray = s.troubles(id).iter().map(|(k, d)| vdict! { "text" => s.trouble(id, d).as_str(), "v" => *k }.to_variant()).collect();
        let arms = vdict! { "well" => &well, "some" => &some, "none" => &none, "sore" => &sore, "wish" => s.longing(id).unwrap_or_default().as_str(), "own" => p.bag.iter().filter(|x| x.arms().is_some_and(|p| !p.class.is_tool())).map(|x| x.said()).collect::<Vec<_>>().join(", ").as_str() };
        // (and what they make of those who were made, if they have ever had to do with one)
        let story = [folk::story(p, &s.land, &s.people, clock), s.makes_of_them(id)].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
        let tags: PackedStringArray = p.tags.iter().map(GString::from).collect::<Vec<_>>().into();
        let hurts: PackedStringArray = p.body.describe().iter().map(GString::from).collect::<Vec<_>>().into();
        let g = p.pheno.as_ref();
        // ---- what they could do with a weapon, if they had one
        let knows: VarArray = Class::ALL.iter().filter(|c| c.flies() || c.base().harm == How::Shock).map(|c| vdict! { "id" => id_of(*c) as i64, "name" => c.name(), "v" => p.know(&Piece::plain(*c).facts()) }.to_variant()).collect();
        let arm = st.get(id).and_then(|a| a.wield.piece).map_or(0, |p| crate::cards::note(&p));
        let mut out = vdict! {
            "id" => id as i64, "name" => p.name().as_str(), "given" => p.given.as_str(), "male" => p.male, "age" => p.age(clock), "adult" => p.adult(clock), "alive" => p.alive(), "cause" => p.cause.as_str(),
            "role" => p.role.title(), "culture" => p.culture as i64, "town" => s.land.history.places[p.town as usize].name.as_str(), "coins" => p.coins, "class" => p.class() as i64,
            "status" => s.status(id).as_str(), "story" => story.as_str(), "dream" => p.dream.as_str(), "tags" => &tags, "hurts" => &hurts,
            "blood" => p.body.blood, "pain" => p.body.pain, "wits" => p.body.wits, "wind" => p.body.wind, "heat" => p.body.heat, "drunk" => p.body.drunk, "ill" => p.body.ill, "toxin" => p.body.toxin,
            "wellbeing" => wellbeing(&p.need, &p.mood), "mood" => p.mood.top().0, "expecting" => p.expecting.is_some(), "partner" => if p.partner > 0 { who(p.partner) } else { String::new() }.as_str(),
            "blood_type" => g.map_or(String::new(), |_| "".into()).as_str(), "height" => g.map_or(0.0, |g| g.height * bloom_core::body::shape::growth(p.age(clock), p.male)), "wanted" => st.fine(id), "favourite" => p.favourite, "follows" => p.follows == PLAYER,
            "ties" => &ties, "memory" => &mem, "skills" => &skills, "needs" => &needs, "moods" => &moods, "bag" => &bag, "wear" => &wear, "standing" => p.tie(PLAYER).map_or(0.0, |t| t.like), "love" => p.tie(PLAYER).map_or(0.0, |t| t.love),
            "crowded" => p.crowded, "collared" => st.leash(id).is_some(), "riding" => st.get(id).is_some_and(|a| a.ride.is_some()), "plight" => &plight, "places" => &places, "dreads" => &dreads, "seen" => &seen, "fate" => &fate, "arms" => &arms, "word" => word.as_str(), "warm" => social.map_or(0.5, |s| s.warm), "loud" => social.map_or(0.3, |s| s.loud),
        };
        out.set("knows", &knows);
        out.set("arm", arm);
        crate::droids::about(p, &mut out);
        // (what they have been made into, if they are awake in that and nowhere else)
        out.set("within", p.droid.as_deref().and_then(|d| d.berth.wrought()).and_then(|n| s.page(n)).map_or("", |w| w.ware().name));
        Some(out)
    }

    /// Take the consequences of a conversation.
    pub fn upshot(&mut self, id: Id, v: Vec<Upshot>) -> VarDictionary {
        let mut out = VarDictionary::new();
        let Some(sim) = self.sim.clone() else { return out };
        let mut st = sim.stage.lock();
        for u in v {
            match u {
                Upshot::OpenTrade => match st.soc.counter_of(id) {
                    // (whoever stands behind the scales, or in the shop beside them, has a page of their own)
                    Some((l, at)) => { out.set("mill", at.page()); out.set("lot", Vector2i::new(l.0 as i32, l.1 as i32)); }
                    None => out.set("trade", id as i64),
                },
                Upshot::OpenYard(t) => out.set("yard", t as i64),
                Upshot::Follow => {
                    st.soc.p_mut(id).follows = PLAYER;
                    if let Some(a) = st.get_mut(id) {
                        a.react = React::Follow { who: PLAYER };
                    }
                }
                Upshot::Unfollow => {
                    st.soc.p_mut(id).follows = 0;
                    if let Some(a) = st.get_mut(id) {
                        a.react = React::None;
                    }
                }
                Upshot::StandDown => {
                    // the word goes round: whoever had taken a side lets it go
                    let near: Vec<Id> = st.near(self.play.pos, 30.0).map(|s| s.id).collect();
                    for i in near {
                        if let Some(a) = st.get_mut(i) {
                            if matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. }) {
                                a.react = React::None;
                                a.drawn = false;
                                a.act = Act::None;
                                a.hold = [0; 2];
                                a.heat.anger *= 0.3;
                                a.halt();
                            }
                        }
                    }
                    st.soc.settle_up(PLAYER);
                }
                Upshot::Attack => {
                    if let Some(a) = st.get_mut(id) {
                        a.react = React::Fight { foe: PLAYER, t: 0.01 };
                    }
                }
                Upshot::Healed => {
                    let k = st.soc.p(id).skill(Skill::Medicine).max(0.5);
                    st.soc.mend(PLAYER, id, k);
                }
                Upshot::Lend => {
                    if let Some(n) = st.lend(id) {
                        out.set("say", format!("The {n} is yours until this time tomorrow.").as_str());
                    }
                }
                Upshot::Rent(_) => out.set("rent", true),
                Upshot::Hired => {
                    let (post, role) = (st.soc.p(id).post, st.soc.p(id).role);
                    let me = st.me();
                    me.post = post.map(|p| Post { spot: u16::MAX, ..p });
                    me.role = role;
                }
                Upshot::Wed => st.soc.wed(id, PLAYER),
                Upshot::Paid(n) => out.set("paid", n),
                Upshot::Kiss | Upshot::Date => {
                    let now = st.soc.clock.t;
                    if u == Upshot::Date {
                        st.soc.p_mut(id).follows = PLAYER;
                        if let Some(a) = st.get_mut(id) {
                            a.react = React::Follow { who: PLAYER };
                        }
                    } else {
                        // what follows is nobody's business but theirs
                        let (mother, father) = if st.soc.p(id).male { (PLAYER, id) } else { (id, PLAYER) };
                        let month = st.soc.clock.month as f64;
                        st.soc.p_mut(mother).expecting = Some((now + DAY * month * 9.0, father));
                    }
                    let t = st.soc.p_mut(id).tie_mut(PLAYER, now);
                    t.love = (t.love + 0.05).min(1.0);
                    out.set("close", true);
                }
                Upshot::TakenOn => {
                    if let Some(name) = st.soc.take_hand(id) {
                        out.set("say", format!("{} will be at {name} by eight tomorrow.", st.soc.p(id).given).as_str());
                    }
                }
                Upshot::Leave => {}
                Upshot::Stow => {
                    // to the nearest place on the belt with nothing in it that frightens anybody
                    let b = &st.soc.p(PLAYER).bag.slots;
                    let at = self.play.slot as i64;
                    if let Some(i) = (0..9usize).filter(|i| b.get(*i).and_then(|s| s.as_ref()).is_none_or(|s| s.arms().is_none())).min_by_key(|i| (*i as i64 - at).abs()) {
                        out.set("stow", i as i64);
                    }
                }
                Upshot::Bought(n) => {
                    let at = st.you.pos + Vec3::Y;
                    st.events.push(Event::Sound { name: "coin", at, loud: 0.4 });
                    out.set("paid", n);
                }
                // whatever has been agreed with one that was made, or about one
                Upshot::Droid(c) => {
                    if matches!(c, bloom_core::life::coax::Come::Does(_)) { out.set("does", true); }
                    match st.come_of(id, c) {
                        Ok(s) | Err(s) if !s.is_empty() => out.set("say", s.as_str()),
                        _ => {}
                    }
                }
            }
        }
        out
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- being someone

    /// How somebody described on the title page would look.
    #[func]
    fn sketch(o: VarDictionary) -> GString {
        let clock = Clock::new(612, 4);
        let (mut p, _) = draft(&o, &clock, 0);
        GString::from(&serde_json::to_string(&p.look(&clock)).unwrap_or_default())
    }

    /// After a death: wake as somebody else who was near. Returns where they are.
    #[func]
    fn player_next(&mut self) -> Vector3 {
        let at = self.play.pos;
        let v = self.stage(|st| {
            let clock = st.soc.clock;
            let town = st.soc.p(PLAYER).town;
            // nobody goes on wearing the iron of somebody who is dead
            for w in st.tethers() {
                st.uncollar(w.who);
            }
            // someone dear if there is anyone, else whoever is closest
            let dear = st.soc.p(PLAYER).ties.iter().filter(|t| t.like + t.love > 0.2).map(|t| t.who).filter(|i| !st.kept(*i)).filter(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&clock) && !p.made() && p.role != Role::Stock }).max_by(|a, b| { let v = |i: &Id| st.soc.p(PLAYER).tie(*i).map_or(0.0, |t| t.like + t.love); v(a).total_cmp(&v(b)) });
            let id = dear.or_else(|| {
                let d = |i: &Id| { let w = st.soc.whereabouts(*i); (w[0] - at.x).hypot(w[2] - at.z) };
                st.soc.mortals(town as usize).filter(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&clock) }).min_by(|a, b| d(a).total_cmp(&d(b)))
            })?;
            let w = Vec3::from(st.soc.whereabouts(id));
            st.dismiss(id);
            st.inhabit(id);
            let p = st.me();
            p.bag.slots.resize(BAG, None);
            p.at = w.into();
            // whoever they were, they are given what every player is given
            st.gifts = 0;
            st.welcome();
            let p = st.me();
            let ph = p.pheno();
            let s = bloom_core::body::shape::Shape::new(&ph, &bloom_core::body::shape::Condition { age: p.age(&clock), fat: p.fat, muscle: p.muscle, pregnant: 0.0 });
            Some((w, s.h / 32.0))
        });
        let Some((w, tall)) = v.flatten() else { return conv::v3(at) };
        self.play.tall = tall;
        self.play.key = 0;
        conv::v3(w)
    }

    /// Step into the world as somebody. `given family male culture age seed place`.
    #[func]
    fn player_make(&mut self, o: VarDictionary) -> Vector3 {
        let Some(sim) = self.sim.clone() else { return Vector3::ZERO };
        let mut st = sim.stage.lock();
        let culture = number(&o, "culture", 0.0).clamp(0.0, 8.0) as u8;
        let clock = st.soc.clock;
        let land = st.soc.land.clone();
        // begin at the edge of a village of one's own people
        let kind = named(&o, "place");
        let town = land
            .history
            .living()
            .filter(|p| p.culture == culture && if kind.is_empty() { matches!(p.kind, Size::Village) } else { format!("{:?}", p.kind).eq_ignore_ascii_case(&kind) })
            .max_by_key(|p| p.people)
            .or_else(|| land.history.capital(culture))
            .map_or(0, |p| p.id);
        let (mut p, r) = draft(&o, &clock, town);
        let (ph, age) = (p.pheno(), p.age(&clock));
        p.bag = Bag::sized(BAG);
        for (i, n) in [(KNIFE, 1), (goods(bloom_core::world::props::p::BREAD), 3), (TORCH, 8), (BANDAGE, 2), (MAP, 1), (LIGHTER, 1)] {
            p.bag.give(i, n);
        }
        p.drawn = 3;
        p.doing = Doing::Idle;
        let s = &land.history.places[town as usize];
        let t = &land.towns[town as usize];
        // the first dry stretch of street from the middle outward
        let mut at = Vec3::new(s.x as f32 + 0.5, 80.0, s.z as f32 + 0.5);
        'out: for d in 6..60 {
            for a in 0..24 {
                let w = a as f32 * 0.2618;
                let (x, z) = (s.x + (w.cos() * d as f32) as i32, s.z + (w.sin() * d as f32) as i32);
                if let Some(i) = t.ix(x, z) {
                    if matches!(t.tile.at(i), bloom_core::civ::town::ROAD | bloom_core::civ::town::WALK | bloom_core::civ::town::PLAZA_T) && !t.wet.at(i) {
                        at = Vec3::new(x as f32 + 0.5, t.h2.at(i) as f32 * 0.5 + 1.5, z as f32 + 0.5);
                        break 'out;
                    }
                }
            }
        }
        p.at = at.into();
        let shape = bloom_core::body::shape::Shape::new(&ph, &bloom_core::body::shape::Condition { age, fat: p.fat, muscle: p.muscle, pregnant: 0.0 });
        st.soc.people[PLAYER as usize] = p;
        st.gifts = 0;
        st.welcome();
        drop(st);
        self.play.tall = shape.h / 32.0;
        self.play.rng = Some(r);
        self.player_at(conv::v3(at));
        conv::v3(at)
    }

    /// Put the player somewhere.
    #[func]
    pub fn player_at(&mut self, at: Vector3) {
        self.play.on = true;
        self.play.pos = conv::g3(at);
        self.grip.palm = self.play.pos + Vec3::Y;
        self.play.vel = Vec3::ZERO;
        if self.play.tall < 0.5 {
            self.play.tall = 1.66;
        }
        self.play.eye = self.play.pos + Vec3::Y * self.play.tall * 0.925;
        self.play.look = Vec3::NEG_Z;
        if let Some(s) = &self.sim {
            // the rest of them comes too: a chain in the hand, and which hand
            let mut y = s.you.lock();
            *y = You { pos: self.play.pos, eye: self.play.eye, hand: self.grip.palm, vel: Vec3::ZERO, here: true, tall: self.play.tall, ..y.clone() };
        }
    }

    /// Is there ground to stand on yet?
    #[func]
    fn player_ready(&self) -> bool {
        self.terrain.as_ref().is_some_and(|t| {
            let t = t.bind();
            let p = self.play.pos;
            (-1..=1).all(|a| (-1..=1).all(|b| t.store.loaded(p.x as i32 + a * 24, p.z as i32 + b * 24)))
        })
    }

    /// Is one walking into a single block one could simply hop onto?
    #[func]
    fn ledge(&self, wish: Vector3) -> bool {
        let Some(t) = &self.terrain else { return false };
        let (q, w) = (&self.play, conv::g3(wish).normalize_or_zero());
        if !q.touch.ground || q.touch.wall.dot(w) > -0.4 {
            return false;
        }
        let store = t.bind().store.clone();
        let open = |p: Vec3| store.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32).is_none_or(block::passable);
        let (here, there) = (q.pos + Vec3::Y * 0.1, q.pos + w * 0.6 + Vec3::Y * 0.1);
        !open(there) && open(there + Vec3::Y) && open(there + Vec3::Y * 2.0) && open(here + Vec3::Y * 2.0)
    }
    /// Move the body. `wish` is where the feet want to go in world space, length up to
    /// one; `mode` 0 walk 1 run 2 crouch 3 fly through everything 4 fly 5 fly fast.
    #[func]
    fn player_move(&mut self, dt: f32, wish: Vector3, jump: bool, mode: i32) -> VarDictionary {
        let Some(t) = self.terrain.clone() else { return VarDictionary::new() };
        let store = t.bind().store.clone();
        let q = &mut self.play;
        q.sol.sheets = true;
        let (along, rise) = (Vec3::new(wish.x, 0.0, wish.z).clamp_length_max(1.0), wish.y.clamp(-1.0, 1.0));
        let mut wish = conv::g3(wish).clamp_length_max(1.0);
        let dt = dt.clamp(0.0, 0.1);
        q.left = (q.left - dt).max(0.0);
        if let Some(p) = q.ride.and_then(|(v, s)| self.yard.perch(v, s)) {
            use bloom_core::life::drive::How;
            let v = q.ride.and_then(|r| self.yard.shape(r.0)).map_or(Vec3::ZERO, |s| s.vel);
            // eyes where a head would be, on a back that leans with what carries it
            let up = if p.how == How::Shafts { q.tall * 0.925 } else { p.seat + q.tall * 0.445 };
            let ahead = match p.how { How::Pedals => -0.12, How::Along => -0.02, _ => -0.04 };
            (q.pos, q.vel) = (p.pos, v);
            q.eye = p.pos + p.turn * Vec3::new(0.0, up, ahead);
            q.touch = Touch { ground: true, ..Default::default() };
            let b = p.turn;
            let t = Transform3D::new(Basis::from_quaternion(Quaternion::new(b.x, b.y, b.z, b.w)), Vector3::ZERO);
            return vdict! {
                "pos" => conv::v3(q.pos), "eye" => conv::v3(q.eye), "riding" => true, "yaw" => p.yaw, "basis" => t.basis, "driver" => q.ride.is_some_and(|r| r.1 == 0), "speed" => v.length(), "vel" => conv::v3(v),
                "ground" => true, "water" => 0.0, "ladder" => false, "fell" => 0.0, "step" => false, "floor" => "wood", "crouch" => false, "wall" => Vector3::ZERO,
            };
        }
        if let Some((at, yaw, h)) = q.seat {
            if wish.length() > 0.3 || jump {
                q.seat = None;
                q.pos = at + dir_of(yaw) * 0.75;
            } else {
                q.pos = at;
                q.vel = Vec3::ZERO;
                q.eye = at + Vec3::Y * (h + q.tall * 0.44);
                return vdict! { "pos" => conv::v3(q.pos), "eye" => conv::v3(q.eye), "sitting" => true, "yaw" => yaw, "speed" => 0.0, "vel" => Vector3::ZERO, "ground" => true, "water" => 0.0, "ladder" => false, "fell" => 0.0, "step" => false, "floor" => "wood", "crouch" => false, "wall" => Vector3::ZERO };
            }
        }
        q.unhooked += dt;
        if let Some(mut k) = q.hooked {
            // ---- one hangs on the Line, and goes where that goes
            let tall = q.tall;
            let at = self.works.hangs_at(&mut k, tall, dt);
            let q = &mut self.play;
            let Some((to, v)) = at else {
                (q.hooked, q.unhooked, q.vel) = (None, 0.0, Vec3::ZERO);
                return self.player_move(0.0, Vector3::ZERO, false, 0);
            };
            (q.pos, q.vel, q.hooked, q.crouch) = (to, v, Some(k), false);
            q.eye = q.pos + Vec3::Y * tall * 0.925;
            let word = if k.meant { "to let go" } else { "to tear yourself loose" };
            return vdict! { "pos" => conv::v3(q.pos), "eye" => conv::v3(q.eye), "speed" => 0.0, "vel" => conv::v3(v), "ground" => false, "water" => 0.0, "ladder" => false, "fell" => 0.0, "step" => false, "floor" => "iron", "crouch" => false, "wall" => Vector3::ZERO, "held" => true, "word" => word };
        }
        if let Some((at, left)) = q.lifted {
            q.pos += (at - q.pos) * (1.0 - (-dt * 9.0).exp());
            q.vel = Vec3::ZERO;
            q.eye = q.pos + Vec3::Y * q.tall * 0.925;
            q.lifted = (left > dt).then_some((at, left - dt));
            return vdict! { "pos" => conv::v3(q.pos), "eye" => conv::v3(q.eye), "speed" => 0.0, "vel" => Vector3::ZERO, "ground" => false, "water" => 0.0, "ladder" => false, "fell" => 0.0, "step" => false, "floor" => "soil", "crouch" => false, "wall" => Vector3::ZERO, "held" => true };
        }
        // ---- in the cage of a works, while its gate is shut: one walks about in it, and is where it is (`works_cage.rs`)
        if let Some(c) = self.works.rides(q.pos).filter(|_| mode < 3) {
            q.pos = c.holds(q.pos + along * if mode == 2 { 1.5 } else { 2.6 } * dt);
            (q.vel, q.crouch, q.touch) = (Vec3::Y * c.goes, mode == 2, Touch { ground: true, ..Default::default() });
            q.eye = q.pos + Vec3::Y * if q.crouch { (q.tall * 0.62).min(0.98) } else { q.tall } * 0.925;
            return vdict! { "pos" => conv::v3(q.pos), "eye" => conv::v3(q.eye), "speed" => along.length() * 2.6, "vel" => Vector3::ZERO, "ground" => true, "water" => 0.0, "ladder" => false, "fell" => 0.0, "step" => false, "floor" => "metal", "crouch" => q.crouch, "wall" => Vector3::ZERO };
        }
        let mut r = Reader::new(&store);
        let spans = q.space.spans(&store, (q.pos.x.floor() as i32) >> 5, (q.pos.z.floor() as i32) >> 5);
        let gather = |sol: &mut Solid, r: &mut Reader, p: Vec3, v: Vec3, h: f32| {
            let m = Vec3::new(0.8, 0.8, 0.8) + v.abs() * dt;
            sol.gather(r, spans.as_ref(), p - m, p + m + Vec3::Y * h);
        };
        let (fly, aloft) = (mode == 3, mode > 3);
        // (however it ends: whoever comes down from flying comes to no harm)
        let soft = q.soft;
        q.flies = fly || aloft;
        q.soft = q.flies || soft && !q.touch.ground;
        // stand up only where there is room to
        let mut crouch = mode == 2;
        if !crouch && q.crouch && !fly {
            gather(&mut q.sol, &mut r, q.pos, Vec3::ZERO, q.tall);
            let mut p = q.pos;
            let mut v = Vec3::Y * 0.6 / dt.max(0.001);
            let low = q.tall * 0.62;
            let hit = space::slide(&mut q.sol, &mut r, &mut p, &mut v, Bulk { r: 0.27, h: low }, dt.max(0.001), 0.0);
            crouch = hit.head;
        }
        q.crouch = crouch;
        let h = if crouch { (q.tall * 0.62).min(0.98) } else { q.tall };
        // ---- parts of buildings that move: whoever stands on one goes along, and one that comes up under the feet lifts them
        let mut swing = 0.0;
        let mut gears = vec![];
        let blocks = self.cast.as_ref().map_or_else(Vec::new, |c| c.blocks(q.pos));
        if let Some((by, round)) = q.footing.take().filter(|_| !q.flies).and_then(|f| self.movers.carried(&f)).filter(|c| c.0.length() < 1.5) {
            q.sol.gather(&mut r, spans.as_ref(), q.pos - Vec3::ONE, q.pos + Vec3::ONE * 1.5 + Vec3::Y * h);
            let up = q.pos + Vec3::Y * by.y;
            if !q.sol.hits(up, Bulk { r: 0.27, h }) || q.sol.hits(q.pos, Bulk { r: 0.27, h }) {
                q.pos = up;
            }
            nudge(q, &mut r, spans.as_ref(), Vec3::new(by.x, 0.0, by.z), h);
            swing = round;
        }
        if !fly {
            let m = Vec3::splat(0.8) + q.vel.abs() * dt;
            self.movers.solids(q.pos - m, q.pos + m + Vec3::Y * h, &mut gears);
            let body = |p: Vec3, b: &[f32; 6]| p.x + 0.27 > b[0] && p.x - 0.27 < b[3] && p.z + 0.27 > b[2] && p.z - 0.27 < b[5] && p.y + h > b[1] && p.y < b[4];
            let top = gears.iter().filter(|g| body(q.pos, &g.1)).map(|g| g.1[4]).fold(q.pos.y, f32::max);
            if top > q.pos.y && top - q.pos.y < 0.62 {
                q.sol.gather(&mut r, spans.as_ref(), q.pos - Vec3::ONE, q.pos + Vec3::ONE * 1.7 + Vec3::Y * h);
                if !q.sol.hits(Vec3::new(q.pos.x, top + 1e-3, q.pos.z), Bulk { r: 0.27, h }) {
                    q.pos.y = top;
                    (q.vel.y, q.touch.ground) = (q.vel.y.max(0.0), true);
                }
            }
        }
        let wet = q.touch.water > 0.45;
        let gait = if q.gait > 0.0 { q.gait } else { 1.0 };
        // (nobody runs under an umbrella that is up)
        let mode = if mode == 1 && q.touch.ground && q.brolly.is_some_and(|b| b.up) { 0 } else { mode };
        let speed = match mode { 3 => 16.0, _ if crouch => 1.5, 1 => 5.4, _ => 3.1 } * if fly { 1.0 } else { gait } * if wet { 0.62 } else { 1.0 };
        if fly {
            q.vel = wish * speed + Vec3::Y * if jump { 8.0 } else { 0.0 };
            q.pos += q.vel * dt;
            q.touch = Touch::default();
        } else {
            wish.y = 0.0;
            if aloft {
                // no weight, and nothing to push off from: it takes a moment to start, and to stop
                let pace = if mode == 5 { 19.0 } else { 8.5 };
                q.vel += (along * pace + Vec3::Y * rise * pace * 0.75 - q.vel) * (1.0 - (-dt * 7.0).exp());
            } else {
                let grip = if q.touch.ground { 13.0 } else if wet { 5.0 } else { 2.2 };
                let k = 1.0 - (-dt * grip).exp();
                let want = wish * speed;
                q.vel.x += (want.x - q.vel.x) * k;
                q.vel.z += (want.z - q.vel.z) * k;
                if wet {
                    q.vel.y += ((q.touch.water - 0.70) * 16.0 - q.vel.y * 2.6) * dt;
                    if jump {
                        q.vel.y += 16.0 * dt;
                    }
                    if mode == 2 {
                        q.vel.y -= 14.0 * dt;
                    }
                } else if q.touch.ladder {
                    q.vel.y = if jump || wish.length() > 0.3 && q.look.y > -0.2 { 2.6 } else if mode == 2 { 0.0 } else if wish.length() > 0.3 { -2.6 } else { q.vel.y.max(-1.2) - 6.0 * dt };
                } else {
                    q.vel.y -= 22.0 * dt;
                    if let Some(b) = q.brolly.filter(|_| !q.touch.ground) {
                        // it opens by itself, and from then on one comes down as slowly as that, from any height
                        q.falls |= q.vel.y < -6.0;
                        if (b.up || q.falls) && q.vel.y < -b.fall {
                            q.vel.y += (-b.fall - q.vel.y) * (1.0 - (-dt * 8.0).exp());
                            // (three metres across for every four down)
                            let across = wish * b.fall * 0.75;
                            let k = 1.0 - (-dt * 3.0).exp();
                            q.vel.x += (across.x - q.vel.x) * k;
                            q.vel.z += (across.z - q.vel.z) * k;
                        }
                    }
                    if jump && q.touch.ground {
                        q.vel.y = 7.35 * gait.sqrt();
                        q.touch.ground = false;
                    }
                }
            }
            // (and belts, as somebody has to climb over them; or stands on them, and is taken along)
            let mut belts = vec![];
            self.works.beds(q.pos - Vec3::splat(1.0), q.pos + Vec3::new(1.0, h + 1.0, 1.0), &mut belts);
            let n = ((q.vel.length() * dt) / 0.3).ceil().clamp(1.0, 12.0) as i32;
            let mut fell = 0.0f32;
            let mut touch = Touch::default();
            for _ in 0..n {
                gather(&mut q.sol, &mut r, q.pos, q.vel, h);
                q.sol.b.extend(gears.iter().map(|g| g.1).chain(blocks.iter().copied()).chain(belts.iter().map(|b| b.0)));
                let step = if q.touch.water > 0.45 { 0.8 } else if q.touch.ground { 0.62 } else { 0.3 };
                touch = space::slide(&mut q.sol, &mut r, &mut q.pos, &mut q.vel, Bulk { r: 0.27, h }, dt / n as f32, step);
                fell = fell.max(touch.fell);
            }
            touch.fell = fell;
            q.touch = touch;
            if q.touch.ground {
                let p = q.pos;
                let on = belts.iter().filter(|(b, _)| p.x + 0.2 > b[0] && p.x - 0.2 < b[3] && p.z + 0.2 > b[2] && p.z - 0.2 < b[5] && (b[4] - p.y).abs() < 0.08).map(|b| b.1).max_by(|a, b| a.length().total_cmp(&b.length()));
                if let Some(v) = on.filter(|v| v.length() > 0.02) {
                    let by = v * dt;
                    nudge(q, &mut r, spans.as_ref(), by, h);
                }
            }
        }
        // whoever is on the other end of a chain has some say in it
        if !fly && self.grip.holds().is_some() {
            let strong = (300.0 + 420.0 * q.muscle) * if q.crouch { 1.3 } else { 1.0 };
            let (mut pos, mut vel) = (q.pos, q.vel + std::mem::take(&mut self.grip.jerk));
            self.lean(&mut pos, &mut vel, strong, dt);
            let q = &mut self.play;
            let by = pos - q.pos;
            nudge(q, &mut r, spans.as_ref(), by, h);
            q.vel = vel;
        }
        // people are solid too, though they give a little
        let mut shove = Vec3::ZERO;
        if !fly {
            // what turns or slides into one pushes one out of its way
            let me = self.play.pos;
            for (_, b) in &gears {
                let (x, z) = ([me.x + 0.27 - b[0], b[3] - me.x + 0.27], [me.z + 0.27 - b[2], b[5] - me.z + 0.27]);
                if me.y + h <= b[1] || me.y >= b[4] - 0.05 || x[0].min(x[1]) <= 0.0 || z[0].min(z[1]) <= 0.0 {
                    continue;
                }
                let out = [(x[0], Vec3::NEG_X), (x[1], Vec3::X), (z[0], Vec3::NEG_Z), (z[1], Vec3::Z)].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).expect("four sides");
                // (no farther in than up to the middle of one's body. What has come right over one goes through, and does not throw one
                // from one of its blocks into the next and back)
                if out.0 < 0.27 && out.0 > shove.length() {
                    shove = out.1 * out.0;
                }
            }
            // and so is anything on wheels, and that gives nothing
            shove += self.yard.shoulder(self.play.pos, self.play.touch.water > 0.4);
        }
        if let Some(c) = self.cast.as_ref().filter(|_| !fly) {
            let me = self.play.pos;
            for (at, r) in c.in_the_way(me) {
                let d = Vec3::new(me.x - at.x, 0.0, me.z - at.z);
                let l = d.length().max(0.02);
                if (me.y - at.y).abs() < 1.5 {
                    shove += d / l * (r - l) * 0.5;
                }
            }
        }
        if let Some(c) = self.cast.as_ref().filter(|_| !fly && self.works.count().0 > 0) {
            // ---- whoever hangs there, and comes by; and a frame with nobody in it, for whoever jumps under one
            let (at, tall, vel) = (self.play.pos, h, self.play.vel);
            shove += self.works.shoves(at, tall, vel, c);
            if !aloft && self.play.unhooked > 2.5 {
                if let Some(k) = self.works.catches(at, tall, !self.play.touch.ground) {
                    self.play.hooked = Some(k);
                    self.is_on_the_hook(k);
                }
            }
        }
        // (and a cage that comes down on one, or up under one, waits for nobody)
        if !fly { shove += self.works.is_in_its_way(self.play.pos, h) * dt; }
        nudge(&mut self.play, &mut r, spans.as_ref(), shove, h);
        let q = &mut self.play;
        q.footing = if q.touch.ground && !fly {
            let p = q.pos;
            gears.iter().filter(|g| (g.1[4] - p.y).abs() < 0.04 && p.x + 0.2 > g.1[0] && p.x - 0.2 < g.1[3] && p.z + 0.2 > g.1[2] && p.z - 0.2 < g.1[5]).min_by(|a, b| (a.1[4] - p.y).abs().total_cmp(&(b.1[4] - p.y).abs())).and_then(|g| self.movers.foot_on(g.0, p))
        } else {
            None
        };
        let flat = Vec3::new(q.vel.x, 0.0, q.vel.z).length();
        // footsteps fall by distance, not by time
        let mut step = false;
        if q.touch.ground && flat > 0.4 {
            q.stride += flat * dt;
            if q.stride > if mode == 1 { 1.75 } else { 1.25 } {
                q.stride = 0.0;
                step = true;
                q.left_foot = !q.left_foot;
                let way = if flat > 0.6 { bloom_core::life::live::yaw_of(Vec3::new(q.vel.x, 0.0, q.vel.z)) } else { q.yaw };
                let side = Vec3::new(way.cos(), 0.0, -way.sin()) * if q.left_foot { -0.10 } else { 0.10 };
                q.print = Some((q.pos + side, way, 0.12));
            }
        }
        let floor = dig_sound(q.touch.floor);
        let target = q.pos + Vec3::Y * if crouch { h - 0.16 } else { q.tall * 0.925 };
        let ease = 1.0 - (-dt * 16.0).exp();
        q.eye = Vec3::new(q.pos.x, q.eye.y + (target.y - q.eye.y) * ease, q.pos.z);
        if (q.eye.y - target.y).abs() > 0.8 {
            q.eye.y = target.y;
        }
        let fell = q.touch.fell;
        // (off two blocks one comes down at nine and a half, and that is only a jolt)
        if fell > 10.2 && !soft {
            if let Some(sim) = &self.sim {
                let mut st = sim.stage.lock();
                let force = (fell - 9.5) * 4.4;
                let part = if fell > 17.0 { bloom_core::life::med::Part::Hips } else { bloom_core::life::med::Part::ShinL };
                let mut r = self.play.rng.take().unwrap_or(Rng::new(3));
                let b = st.me().hurt(part, How::Blunt, force, 0.0, &mut r);
                self.play.rng = Some(r);
                self.news.push(Event::Hurt { part, force: b.depth, how: How::Blunt });
                self.news.push(Event::Toast(Tone::Harm, "You land hard.".into()));
            }
        }
        let q = &self.play;
        vdict! {
            "pos" => conv::v3(q.pos), "eye" => conv::v3(q.eye), "speed" => flat, "vel" => conv::v3(q.vel), "ground" => q.touch.ground, "water" => q.touch.water, "ladder" => q.touch.ladder, "fell" => fell,
            "step" => step, "floor" => floor, "crouch" => q.crouch, "wall" => conv::v3(q.touch.wall), "swing" => swing,
        }
    }

    /// Tell everyone where the player is and what they appear to be doing.
    #[func]
    fn player_tell(&mut self, look: Vector3, drawn: bool, frozen: bool) {
        let q = &mut self.play;
        q.look = conv::g3(look).normalize_or(Vec3::NEG_Z);
        q.yaw = bloom_core::life::live::yaw_of(q.look);
        q.drawn = drawn;
        let Some(sim) = &self.sim else { return };
        let lit = self.terrain.as_ref().map_or(1.0, |t| {
            let l = t.bind().store.light(q.pos.x.floor() as i32, (q.pos.y + 1.0) as i32, q.pos.z.floor() as i32);
            let sun = self.clock.sun_height().clamp(0.03, 1.0);
            let lamp = ((l >> 8 & 15).max(l >> 4 & 15).max(l & 15)) as f32 / 15.0;
            ((l >> 12) as f32 / 15.0 * sun).max(lamp)
        });
        let drive = q.ride.filter(|r| r.1 == 0 && q.left <= 0.0).map(|_| bloom_core::life::drive::Want { go: q.drive.0, turn: q.drive.1, hold: q.drive.2 });
        let mut y = sim.you.lock();
        *y = You { drive, pos: q.pos, eye: q.eye, vel: q.vel, yaw: q.yaw, look: q.look, crouch: q.crouch, tall: q.tall, held: if drawn { q.item.map_or(0, |i| i.0) } else { 0 }, drawn, lit, in_talk: frozen, here: q.on, noise: 0.0, arm: q.trig.wield.grasp(), hand: if self.grip.palm.distance(q.eye) < 2.6 { self.grip.palm } else { q.eye - Vec3::Y * 0.5 + q.look * 0.4 }, reel: self.grip.reel, slot: q.slot, sky: q.sky, wet: q.touch.water.clamp(0.0, 1.0), seat: q.seat.is_some() };
    }

    // ------------------------------------------------------------- hands

    /// What is under the crosshair: `kind name sub verbs dist`, and the room it takes up, `box`.
    #[func]
    fn aim(&mut self, reach: f32) -> VarDictionary {
        let Some(sim) = self.sim.clone() else { return VarDictionary::new() };
        // (in a scrap works one points at what one sees there, and not at where the books have it: `works_hand.rs`)
        let (eye, look, there) = (self.play.eye, self.play.look, self.works.count().0 > 0);
        let seen = self.cast.as_ref().filter(|_| there).and_then(|c| self.works.under(eye, look, reach, c));
        // mid-step, what was true a moment ago will do
        let Some(st) = sim.stage.try_lock() else { return self.last_aim.clone().unwrap_or_default() };
        let places = if there && st.has_something_for_it() { self.works.places_for(eye, look, 3.4) } else { vec![] };
        let a = if there { st.aim_but(eye, look, reach, &|id| st.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some())) } else { st.aim(eye, look, reach) };
        let (a, good) = seen.map_or((a.clone(), None), |u| in_the_works(&st, a, &u));
        self.play.there = None;
        if let Some(((lot, tok), t, u)) = good {
            drop(st);
            return self.aim_at_goods(lot, tok, t, u);
        }
        self.play.good = None;
        let goes = places.into_iter().filter(|p| p.2 < off(&a, reach) + 0.35).filter_map(|(l, at, _)| Some((l, at, st.would_go_there(l, at)?))).min_by_key(|p| p.2.is_err());
        // (an arm on a rack is an arm, and not the rack)
        let peg = if let Aim::Prop { prop, .. } = &a { self.pegs.looked_at(prop, self.play.eye, self.play.look).map(|(i, l)| (prop.id, i, l)) } else { None };
        let verbs = keys(&st, &a, peg.is_some());
        let (mut name, mut sub) = st.label(&a);
        if let Some((.., l)) = &peg {
            sub = if sub.is_empty() { format!("on the {name}") } else { sub };
            name = l.label();
        }
        let room = st.extent(&a);
        // what the right button would do: with a piece of somebody, with whatever else is in the hand, and with nothing in it
        let (part, up) = (st.onto(&a), st.takes_up(&a));
        let bare = st.stack_in_hand().is_none();
        // (whoever hangs there whole can be let down)
        let cuffed = matches!(&a, Aim::Person { id, dist, .. } if *dist < 3.4 && st.could_be_let_down(*id));
        let loose = bare && (cuffed || peg.is_some() && whose_rack(&st, &a) == 0 || st.loose_part(&a));
        let hand = match &part { _ if goes.is_some() => match &goes { Some((.., Ok(t))) => t, _ => "" }, _ if cuffed && bare => if let Aim::Person { id, .. } = &a { st.how_one_lets_them_down(*id) } else { "" }, Some(Ok(o)) => o.text(), Some(Err(_)) => "", None => st.hand_does(&a).or((up.is_some() || loose).then_some(if peg.is_some() { "Take it down" } else { "Pick it up" })).unwrap_or("") };
        let (droid, boot) = (matches!(&a, Aim::Person { id, .. } if st.soc.p(*id).made()), st.bootable(&a));
        let hung = matches!(&a, Aim::Person { id, .. } if st.on_the_plate(*id).is_some());
        // masonry has its edges drawn. What hangs on it, stands on it or can be used is a thing, and is marked as things are; and no
        // line goes through a piece of furniture
        let (mut piece, mut frame, mut key) = (false, false, 0u64);
        let mut boxes = vec![];
        match &a {
            Aim::Block { cell, next, state, .. } => {
                piece = block::apart(*state) || !verbs.is_empty();
                frame = !piece && !st.crowded(*cell) && !st.crowded(*next);
                key = bloom_core::rng::hash(*state as u64, &[cell.0 as i64, cell.1 as i64, cell.2 as i64]);
                boxes = st.shape_of(*cell, *state);
                for v in boxes.iter().flatten() {
                    key = bloom_core::rng::hash(key, &[(v * 64.0) as i64]);
                }
            }
            Aim::Prop { prop, .. } => key = bloom_core::rng::hash(prop.id as u64, &[prop.kind as i64, (prop.fill * 64.0) as i64]),
            _ => {}
        }
        // what lies there, as a slot would show it; and something long has corners of its own
        let mut lying = if let Aim::Thing { id, .. } = &a { st.things.iter().find(|t| t.id == *id).map(|t| told(&st, &t.stack)) } else { None };
        let mut corners = st.corners(&a);
        if let (Some((_, i, l)), Aim::Prop { prop, .. }) = (&peg, &a) {
            (lying, corners) = (Some(told(&st, &Stack::part(*l))), Some(bloom_core::life::carry::round_it(prop, *i, l)));
            key = bloom_core::rng::hash(key, &[*i as i64, l.key() as i64]);
        }
        drop(st);
        // (a head lies the way it lies, and a loader is broader than what a blow has to miss)
        let (corners, room) = match (&a, &self.cast) {
            (Aim::Person { id, .. }, Some(c)) if droid => (c.corners(*id), c.extent(*id).or(room)),
            _ => (corners, room),
        };
        let kind = match &a { Aim::Beast { .. } => "beast", Aim::None => "none", Aim::Block { .. } => "block", Aim::Prop { .. } => "prop", Aim::Wheels { .. } => "wheels", Aim::Nest { .. } => "nest", Aim::Person { .. } => "person", Aim::Thing { .. } => "thing" };
        let v: PackedStringArray = verbs.iter().map(|v| GString::from(v.text())).collect::<Vec<_>>().into();
        let mut d = vdict! { "kind" => kind, "name" => name.as_str(), "sub" => sub.as_str(), "verbs" => &v, "hand" => hand, "key" => key as i64, "droid" => droid, "lift" => up.is_some() || loose, "kick" => boot };
        if let Some((lo, hi)) = room {
            d.set("box", Aabb::new(conv::v3(lo), conv::v3(hi - lo)));
        }
        if let Some(q) = &lying {
            d.set("item", q);
        }
        if let Some(q) = corners {
            d.set("corners", &q.iter().map(|v| conv::v3(*v)).collect::<PackedVector3Array>());
        }
        match &a {
            Aim::Block { cell, dist, normal, .. } => {
                d.set("cell", Vector3i::new(cell.0, cell.1, cell.2));
                d.set("piece", piece);
                d.set("frame", frame);
                d.set("dist", *dist);
                d.set("top", normal.y > 0.5);
            }
            Aim::Prop { prop, dist, .. } if bloom_core::life::stand::is_stand(prop.kind) => {
                d.set("dist", *dist);
                if *dist < 3.6 {
                    d.set("stand", prop.id as i64);
                    d.set("hand", "Settings");
                }
            }
            Aim::Prop { dist, .. } | Aim::Thing { dist, .. } | Aim::Beast { dist, .. } | Aim::Wheels { dist, .. } | Aim::Nest { dist, .. } => d.set("dist", *dist),
            Aim::Person { id, dist, .. } => {
                d.set("id", *id as i64);
                d.set("dist", *dist);
            }
            Aim::None => {}
        }
        if hung { d.set("works", true); }
        self.play.there = goes.map(|g| (g.0, g.1));
        (self.play.aimed, self.play.edges, self.play.peg) = (Some(a), boxes, peg);
        self.last_aim = Some(d.clone());
        d
    }

    /// Fight whatever has hold of one. True when free.
    #[func]
    fn struggle(&mut self) -> bool {
        if let Some(mut k) = self.play.hooked {
            // (one throws oneself about, and the whole frame with one)
            let strong = self.stage(|st| 0.16 + 0.16 * st.soc.p(PLAYER).muscle).unwrap_or(0.2);
            k.torn += strong;
            let side = self.play.look.cross(Vec3::Y).normalize_or(Vec3::X) * if (k.torn / strong) as i32 % 2 == 0 { 0.8 } else { -0.8 };
            self.works.tugs_at(&k, side);
            let free = k.meant || k.torn >= 1.0;
            self.play.hooked = (!free).then_some(k);
            if free { self.play.unhooked = 0.0; }
            return free;
        }
        let k = self.stage(|st| 0.05 + 0.10 * st.soc.p(PLAYER).muscle).unwrap_or(0.1);
        let free = self.stage(|st| st.struggle(k)).unwrap_or(true);
        if free {
            self.play.lifted = None;
        }
        free
    }

    /// Do the nth thing that can be done with what is under the crosshair.
    #[func]
    fn act(&mut self, n: i32) -> VarDictionary {
        let (Some(sim), Some(a)) = (self.sim.clone(), self.play.aimed.clone()) else { return VarDictionary::new() };
        if let Some((lot, tok)) = self.play.good { return self.with_goods(lot, tok, n.max(0) as usize); }
        let peg = self.play.peg.filter(|p| matches!(&a, Aim::Prop { prop, .. } if prop.id == p.0));
        let mut st = sim.stage.lock();
        let v = keys(&st, &a, peg.is_some());
        let Some(verb) = v.get(n.max(0) as usize).copied() else { return VarDictionary::new() };
        if let (Verb::Take | Verb::Steal, Some(_)) = (verb, peg) {
            drop(st);
            return self.take_part(&a);
        }
        let t = st.enact(verb, &a);
        let gone = matches!(&a, Aim::Prop { prop, .. } if !st.has_prop(prop));
        drop(st);
        if gone {
            self.play.stand_up_from(&a);
        }
        self.play.act = match verb {
            Verb::Back | Verb::Harness => Some((Act::PickUp, 0.6)),
            Verb::Mend | Verb::Strip => Some((Act::Hammer, 1.4)),
            Verb::Haul | Verb::Launch => Some((Act::Push, 0.5)),
            v => v.gesture(),
        };
        if matches!(verb, Verb::Mount | Verb::Shafts) {
            // (the simulation says at its next step where one sits)
            self.play.left = 0.0;
        }
        self.then(t)
    }

    #[func]
    fn belt(&mut self, slot: i32) {
        self.play.slot = slot.clamp(0, BELT as i32 - 1) as usize;
        (self.play.dig, self.play.again) = (None, 0.0);
    }
    #[func]
    fn set_form(&mut self, f: i32) -> GString {
        self.play.form = f.rem_euclid(FORMS.len() as i32) as u16;
        FORMS[self.play.form as usize].into()
    }

    /// Keep at whatever is under the crosshair: a block, a wardrobe, somebody's cart. Returns how far along, or -1 when there is
    /// nothing to break.
    #[func]
    fn dig(&mut self, dt: f32) -> f32 {
        let hit = self.play.aimed.clone().and_then(|a| work_of(&a).filter(|w| w.1 <= 4.6).map(|w| (a, w.0)));
        let (Some((a, what)), Some(sim)) = (hit, self.sim.clone()) else { self.play.dig = None; return -1.0 };
        let mut st = sim.stage.lock();
        let tool = st.soc.p(PLAYER).bag.slots.get(self.play.slot).cloned().flatten();
        let with = tool.as_ref().map_or(0, |t| t.id);
        let was = self.play.dig.filter(|d| d.what == what);
        // (what it takes is read off the thing itself, once for each)
        let need = match was { Some(d) if d.with == with => d.need, _ => match st.holds_out(&a, tool.as_ref()) { Some(n) => n, None => { self.play.dig = None; return -1.0 } } };
        let done = was.map_or(0.0, |d| d.done) + dt / need;
        // (a weapon has a stroke of its own: `trigger.rs`)
        if !self.play.trig.armed() {
            self.play.act = Some((match what { _ if with == PICKAXE => Act::Mine, Work::Cell(_) => Act::Swing, _ if with == 0 => Act::Punch, _ => Act::Swing }, 0.3));
        }
        if done >= 1.0 {
            st.undo(&a);
            self.play.stand_up_from(&a);
            (self.play.dig, self.play.aimed) = (None, None);
            return 1.0;
        }
        self.play.dig = Some(Dig { what, done, need, with, rest: 0.0 });
        done
    }
    /// The hand is taken away. What has been done stays done for a moment (`FORGET`).
    #[func]
    fn dig_stop(&mut self) {}
    /// What a blow at it sounds like.
    #[func]
    fn rings(&self) -> GString {
        let (Some(sim), Some(a)) = (&self.sim, &self.play.aimed) else { return "swish".into() };
        sim.stage.try_lock().map_or("wood", |st| st.rings(a)).into()
    }
    /// The edges of the block under the crosshair, as it is cut and joined to its neighbours: thin rods, from the corner of its
    /// cell.
    #[func]
    fn aim_frame(&self) -> Option<Gd<ArrayMesh>> {
        let Some(Aim::Block { .. }) = &self.play.aimed else { return None };
        const T: f32 = 0.007;
        let mut q = vec![];
        for [a, b] in block::edges(&self.play.edges) {
            let (lo, hi) = (Vec3::from(a) - T, Vec3::from(b) + T);
            let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
            for (n, r, u) in [
                (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Z, Vec3::Y),
                (Vec3::X, Vec3::NEG_Z, Vec3::Y), (Vec3::Y, Vec3::NEG_X, Vec3::Z), (Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z),
            ] {
                let (o, r, u) = (c + n * h, r * h, u * h);
                q.push(([o - r + u, o - r - u, o + r - u, o + r + u], n));
            }
        }
        conv::faces(&q, 0.0)
    }
    /// The faces of whatever is under the crosshair, a hair in front of it, for the cracks: the mesh, and where it belongs.
    #[func]
    fn aim_shell(&self) -> VarDictionary {
        let (Some(sim), Some(a)) = (&self.sim, &self.play.aimed) else { return VarDictionary::new() };
        let Some((at, q)) = sim.stage.lock().shell(a) else { return VarDictionary::new() };
        conv::faces(&q, 0.004).map_or_else(VarDictionary::new, |m| vdict! { "mesh" => &m, "at" => conv::v3(at) })
    }

    /// Use what is in the hand on what is under the crosshair: build, set down, sow, eat.
    #[func]
    fn place(&mut self, turn: f32) -> VarDictionary {
        let Some(sim) = self.sim.clone() else { return VarDictionary::new() };
        let a = self.play.aimed.clone().unwrap_or(Aim::None);
        let slot = self.play.slot;
        // (whatever is in the hand: on the plate of a display stand this button opens its dials)
        if let Aim::Prop { prop, dist, .. } = &a {
            if bloom_core::life::stand::is_stand(prop.kind) && *dist < 3.6 { return self.then(Then::OpenStand(prop.id)) }
        }
        let mut st = sim.stage.lock();
        st.you.slot = slot;
        if let Some((lot, at)) = self.play.there.take().filter(|_| st.has_something_for_it()) {
            // ---- on to a belt, into a cup or a frame, on to a peg (`life/mill/touch.rs`)
            let r = st.lets_go_there(lot, at);
            drop(st);
            return match r {
                Err(e) => vdict! { "say" => e.as_str() },
                Ok(()) => {
                    self.play.act = Some((Act::Place, 0.5));
                    self.play.aimed = None;
                    vdict! { "done" => true }
                }
            };
        }
        if st.part_in_hand().is_some() {
            // somebody, or a piece of somebody: down, into something, or onto whoever lacks it
            let r = st.hand_on(&a, turn);
            drop(st);
            return match r {
                None => VarDictionary::new(),
                Some(Err(e)) => vdict! { "say" => e.as_str() },
                Some(Ok(_)) => {
                    self.play.act = Some((Act::Place, 0.5));
                    self.play.aimed = None;
                    vdict! { "done" => true }
                }
            };
        }
        let Some(s) = st.soc.p(PLAYER).bag.slots.get(slot).cloned().flatten() else {
            drop(st);
            return self.take_up(&a);
        };
        // goods and food: set down where one looks, or used as they are meant to be
        if let Some(t) = st.by_hand(slot, &a, turn) {
            let less = st.soc.p(PLAYER).bag.slots.get(slot).cloned().flatten() != Some(s.clone());
            drop(st);
            self.play.act = match s.def().kind { What::Food { water, food, .. } if less => Some((if water > food { Act::Drink } else { Act::Eat }, 1.2)), _ => Some((Act::Place, 0.4)) };
            let mut out = self.then(t);
            if less {
                out.set("done", true);
            }
            return out;
        }
        let mut out = VarDictionary::new();
        // ---- something that somebody has been made into: that has a door of its own (`life/wrought/uses.rs`)
        if let Some(u) = st.uses_a_ware(slot, &a) {
            if !u.say.is_empty() { out.set("say", u.say.as_str()); }
            if u.worn { out.set("worn", true); }
            out.set("done", true);
            self.play.act = u.act.or(self.play.act);
            return out;
        }
        let mut used = false;
        match s.def().kind {
            What::Block => {
                // (what has been cut already goes down as it is)
                used = st.build_with(&a, &s, self.play.form, turn);
                if !used && sea_grown(s.id) && matches!(a, Aim::Block { .. }) {
                    out.set("say", "It wants water to stand in.");
                }
            }
            What::Material if s.id == FLOWER_SEED => {
                if let Aim::Block { at, normal, .. } = &a {
                    used = normal.y > 0.5 && st.bed_out(*at, s.data);
                    if !used {
                        out.set("say", "It wants open ground.");
                    }
                }
            }
            What::Heal(_) => {
                if let Some(m) = st.consume(slot) {
                    out.set("say", m.as_str());
                    self.play.act = Some((Act::Sew, 1.0));
                }
                return out;
            }
            What::Seed(crop) => {
                if let Aim::Block { cell, state, .. } = &a {
                    if id(*state) == FARMLAND && st.store.get(cell.0, cell.1 + 1, cell.2) == Some(AIR) {
                        space::put(&st.store, cell.0, cell.1 + 1, cell.2, st_of(crop, 0));
                        st.changed((cell.0, cell.1 + 1, cell.2));
                        st.sow((cell.0, cell.1 + 1, cell.2), 0);
                        st.me().practise(Skill::Farm, 0.1);
                        used = true;
                    } else {
                        out.set("say", "Seed wants tilled earth.");
                    }
                }
            }
            What::Use(Tool::Hoe) => {
                if let Aim::Block { cell, state, .. } = &a {
                    if fast()[id(*state) as usize].flags & block::f::SOIL != 0 && id(*state) != FARMLAND {
                        space::put(&st.store, cell.0, cell.1, cell.2, FARMLAND);
                        st.changed(*cell);
                        self.play.act = Some((Act::Hoe, 0.6));
                    }
                }
            }
            What::Use(Tool::Lighter) => {
                if let Aim::Block { next, .. } = &a {
                    if st.store.get(next.0, next.1, next.2) == Some(AIR) {
                        space::put(&st.store, next.0, next.1, next.2, FIRE);
                        st.changed(*next);
                    }
                }
            }
            What::Use(Tool::Collar) => {
                drop(st);
                return match &a {
                    Aim::Person { id, dist, .. } if *dist < 3.4 => self.close_on(*id),
                    _ => out,
                };
            }
            What::Use(Tool::Rod) => {
                out.set("say", st.angle().as_str());
                self.play.act = Some((Act::Fish, 1.0));
            }
            What::Use(Tool::Compass) => {
                out.set("say", st.by_compass().as_str());
                self.play.act = Some((Act::LookAround, 0.6));
            }
            What::Use(Tool::Needle) => {
                let (say, sewn) = st.sew_up();
                out.set("say", say.as_str());
                if sewn {
                    st.take_from(slot);
                    out.set("worn", true);
                    self.play.act = Some((Act::Sew, 2.0));
                }
            }
            What::Use(Tool::Map) => out.set("map", true),
            What::Use(Tool::Phone) => out.set("phone", true),
            What::Wear => {
                if let Some(g) = s.wear.clone() {
                    let old = st.me().wear.put(g);
                    st.me().bag.slots[slot] = old.map(Stack::garment);
                    out.set("worn", true);
                }
                return out;
            }
            _ => {}
        }
        if used {
            st.take_from(slot);
            self.play.act = Some((Act::Place, 0.4));
            out.set("done", true);
        } else if out.is_empty() {
            // (a hammer has nothing to do here. The hand that has it can do something else)
            drop(st);
            return self.take_up(&a);
        }
        out
    }

    /// Are they sitting on something?
    #[func]
    fn is_seated(&self) -> bool {
        self.play.seat.is_some()
    }

    /// Hit whatever thing is under the crosshair: cups break, cones fly, lamps bleed. `taken` when that is what the thing is there for.
    #[func]
    fn knock(&mut self) -> VarDictionary {
        let (Some(sim), Some(a)) = (self.sim.clone(), self.play.aimed.clone()) else { return VarDictionary::new() };
        let mut st = sim.stage.lock();
        let taken = st.absorbs(&a);
        let t = st.knock(&a);
        if matches!(&a, Aim::Prop { prop, .. } if !st.has_prop(prop)) {
            // (that was all it took)
            self.play.aimed = None;
        }
        drop(st);
        self.play.act = Some((Act::Punch, 0.4));
        let mut d = self.then(t);
        if taken {
            d.set("taken", true);
        }
        d
    }

    /// Hit out with a tool, or with one's fists. (`trigger` is for weapons.) Returns seconds until the next, or -1.
    #[func]
    fn attack(&mut self) -> f32 {
        if self.play.cool > 0.0 {
            return -1.0;
        }
        if self.play.trig.armed() {
            self.play.trig.nudge = true;
            return 0.0;
        }
        let Some(sim) = self.sim.clone() else { return -1.0 };
        let mut st = sim.stage.lock();
        let slot = self.play.slot;
        let held = st.soc.p(PLAYER).bag.slots.get(slot).cloned().flatten();
        let muscle = st.soc.p(PLAYER).muscle;
        let arm = match held.as_ref().map(|s| s.def().kind) {
            // what cuts wood cuts, and what digs is a club with an edge to it
            Some(What::Use(Tool::Axe | Tool::Sickle | Tool::Shears | Tool::Saw)) => Arm { how: How::Edge, damage: 20.0, reach: 1.7, pace: 0.75, ..Arm::BARE },
            Some(What::Use(Tool::Pick)) => Arm { how: How::Point, damage: 22.0, reach: 1.8, pace: 0.85, ..Arm::BARE },
            Some(What::Use(Tool::Hammer | Tool::Shovel | Tool::Hoe)) => Arm { how: How::Club, damage: 20.0, reach: 1.8, pace: 0.8, ..Arm::BARE },
            Some(What::Use(Tool::Cane)) => Arm { how: How::Club, damage: bloom_core::life::wrought::wares::ware("stick").map_or(12.0, |w| w.num("blow")), reach: 1.8, pace: 0.8, ..Arm::BARE },
            Some(What::Use(_)) => Arm { damage: 12.0, reach: 1.6, pace: 0.7, ..Arm::BARE },
            _ => Arm { damage: 7.0 + 8.0 * muscle, reach: 1.5, pace: 0.5, noise: 3.0, ..Arm::BARE },
        };
        let (eye, look) = (self.play.eye, self.play.look);
        let skill = st.soc.p(PLAYER).skill(Skill::Fight);
        let mut rng = self.play.rng.take().unwrap_or(Rng::new(9));
        self.play.act = Some((match arm.how { How::Edge => Act::Slash, _ if held.is_some() => Act::Swing, _ => if rng.chance(0.2) { Act::Kick } else { Act::Punch } }, arm.pace * 0.95));
        self.play.rng = Some(rng);
        match st.aim(eye, look, arm.reach + 0.5) {
            Aim::Person { id, h, side, dist, .. } if dist < arm.reach + 0.5 => {
                let k = 0.75 + 0.5 * muscle + 0.35 * skill;
                st.wound(id, PLAYER, h, side, &arm, k, look);
                st.me().practise(Skill::Fight, 0.2);
            }
            Aim::Beast { id, dist, .. } if dist < arm.reach + 0.8 => {
                let k = 0.75 + 0.5 * muscle + 0.35 * skill;
                st.wound(id, PLAYER, 0.5, 0.0, &arm, k, look);
                st.me().practise(Skill::Fight, 0.2);
            }
            _ => st.events.push(Event::Sound { name: "swish", at: eye, loud: 0.4 }),
        }
        let w = &mut st.me().body.wind;
        *w = (*w - 0.05).max(0.0);
        self.play.cool = arm.pace;
        arm.pace
    }

    /// Go for somebody one was talking to a moment ago, whatever is in the hand.
    #[func]
    fn lunge(&mut self, id: i64) -> f32 {
        if let Some((at, _)) = self.cast.as_ref().and_then(|c| c.at(id as Id)) {
            let d = Vec3::new(at.x - self.play.pos.x, 0.0, at.z - self.play.pos.z);
            // a stride closer, if there is a stride between
            if d.length() > 1.1 {
                self.play.pos += d.normalize_or_zero() * (d.length() - 1.0).min(1.6);
            }
            self.play.vel = d.normalize_or_zero() * 2.0;
            self.play.look = (at + Vec3::Y * 1.2 - self.play.eye).normalize_or(self.play.look);
        }
        self.play.cool = 0.0;
        self.attack()
    }

    /// Let go of what is in the hand.
    #[func]
    fn throw(&mut self, all: bool) {
        self.throw_from(self.play.slot as i64, if all { 9999 } else { 1 });
    }
    /// Throw some of what is in any pocket.
    #[func]
    fn throw_from(&mut self, slot: i64, n: i64) {
        let Some(sim) = self.sim.clone() else { return };
        let mut st = sim.stage.lock();
        let who = st.me().bag.slots.get(slot as usize).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_ref()).map_or(0, |l| l.limb.soul);
        if who != 0 {
            // somebody is thrown, and flies as somebody: they are not a thing
            if st.hurl(PLAYER, who, self.play.look * 5.5 + Vec3::Y * 1.2).is_ok() {
                self.play.act = Some((Act::Throw, 0.4));
            }
            return;
        }
        // what is locked round somebody's neck is not to be thrown away
        if st.me().bag.slots.get(slot as usize).and_then(|s| s.as_ref()).is_some_and(|s| s.locked()) {
            return;
        }
        let Some(s) = st.me().bag.slots.get_mut(slot as usize).and_then(|s| s.take()) else { return };
        let n = (n.clamp(1, 9999) as u16).min(s.n);
        if s.n > n {
            st.me().bag.slots[slot as usize] = Some(Stack { n: s.n - n, ..s.clone() });
        }
        st.drop_at(Stack { n, ..s }, self.play.eye - Vec3::Y * 0.25 + self.play.look * 0.4, self.play.look * 5.5 + Vec3::Y * 1.2);
        self.play.act = Some((Act::Throw, 0.4));
    }

    // ------------------------------------------------------------- the player's own body

    /// Three bodies in one: the arms one sees, the rest one sees looking down, and the
    /// whole of it for shadows, mirrors and the portrait. The caller finds them a parent.
    /// One's arms, the rest of one's body as one sees it, all of it as others do, and a double
    /// who sits for the portrait; and last, for when one sits in something and has one's own hands
    /// on the reins in front of one, all of it but the head.
    #[func]
    fn player_rigs(&mut self) -> Array<Gd<NpcRig>> {
        use godot::classes::geometry_instance_3d::ShadowCastingSetting as S;
        if self.play.rigs.is_empty() {
            for (layer, inset, shadow) in [(1, Vector2::new(ARM_LENS, 0.92), S::OFF), (1, Vector2::new(1.0, 0.0), S::OFF), (2, Vector2::new(1.0, 0.0), S::ON), (2, Vector2::new(1.0, 0.0), S::OFF), (1, Vector2::new(1.0, 0.0), S::OFF)] {
                let mut r = NpcRig::new_alloc();
                {
                    let mut r = r.bind_mut();
                    r.dress_defaults();
                    r.layer = layer;
                    r.inset = inset;
                    r.cast_shadow(shadow);
                }
                self.play.rigs.push(r);
            }
        }
        self.play.rigs.iter().cloned().collect()
    }

    /// Pose all of it. `raise` 0 relaxed .. 1 aiming down the sights; `third` when the
    /// camera stands outside the body.
    #[func]
    fn player_frame(&mut self, dt: f32, raise: f32, third: bool) -> VarDictionary {
        let (Some(sim), Some(terrain)) = (self.sim.clone(), self.terrain.clone()) else { return VarDictionary::new() };
        let q = &mut self.play;
        let [arms, low, full, sits, seated] = q.rigs.as_mut_slice() else { return VarDictionary::new() };
        q.cool = (q.cool - dt).max(0.0);
        q.again = (q.again - dt).max(0.0);
        q.kick *= (-dt * 9.0).exp();
        // (a blow that is on its way has not been forgotten, however heavy the thing is that it is struck with)
        let coming = matches!(q.trig.wield.what, bloom_core::anim::wield::Do::Charge | bloom_core::anim::wield::Do::Swing(_));
        if let Some(d) = q.dig.as_mut().filter(|_| !coming) { d.rest += dt }
        q.dig = q.dig.filter(|d| d.rest < FORGET);
        // (will it rain within ten minutes? Once a second, and only for whoever has a brolly in their hand)
        q.looked_up -= dt;
        if q.brolly.is_some() && q.looked_up <= 0.0 {
            q.looked_up = 1.0;
            let soon = bloom_core::time::Clock { t: self.clock.t + 600.0, ..self.clock };
            q.rains = self.weather.as_ref().is_some_and(|w| { let l = w.at(q.pos.x, q.pos.y, q.pos.z, &soon); l.rain > 0.05 && !l.snowing });
        }
        if let Some(mut st) = sim.stage.try_lock() {
            let clock = st.soc.clock;
            // whoever's ticket lies in the place that is chosen is in one's hands
            if st.soc.p(PLAYER).alive() {
                (q.palms.id, q.slot) = st.mind_the_hand(q.slot, q.palms.id);
                q.palms.yet = q.palms.id.is_some_and(|id| st.still_in(id).is_some());
                // (and the next step of the simulation goes by the same place)
                sim.you.lock().slot = q.slot;
            }
            let p = st.soc.p(PLAYER);
            q.palms.part = p.bag.slots.get(q.slot).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_deref().copied()).filter(|l| l.limb.soul == 0);
            q.gait = p.gait() * if p.body.wind < 0.03 { 0.8 } else { 1.0 };
            // (whoever leans on a stick that holds them goes no slower than that; and a brolly has them by the hand)
            if q.item.is_some_and(|i| i.0 == WALKING_STICK) { q.gait = q.gait.max(st.soc.helped(PLAYER, Does::Lean).map_or(0.0, |h| h.much)); }
            q.brolly = st.brolly_in_hand().map(|(no, up)| Brolly { no, up, fall: st.soc.helped(PLAYER, Does::Fall).map_or(4.5, |h| h.much) });
            if let Some(b) = q.brolly.as_mut().filter(|b| b.no != 0 && !b.up) {
                if std::mem::take(&mut q.falls) || q.rains { b.up = st.brolly(b.no, Some(true)); }
            }
            let p = st.soc.p(PLAYER);
            // (whoever one is by now may have been put together, and then the arms one sees of oneself are what they are)
            q.make = p.droid.as_deref().map(|d| Make::of(d, &Boards::of(&p.genome)));
            q.item = p.bag.slots.get(q.slot).and_then(|s| s.as_ref().map(|s| (s.id, s.data)));
            q.look_of = p.bag.slots.get(q.slot).and_then(|s| s.as_ref().map(|s| s.look())).unwrap_or(0);
            q.worn = if p.wear.items.iter().any(|g| g.wrought != 0) { crate::goods::worn_by(&st.soc, PLAYER) } else { vec![] };
            q.thing = p.bag.slots.get(q.slot).and_then(|s| s.as_ref()).filter(|s| crate::goods::maybe(s.id)).and_then(|s| crate::goods::drawn(&st.soc, s)).map(|d| crate::goods::in_use(&st.soc, d, st.you.pos.into())).and_then(|d| crate::goods::seen(crate::goods::note(&d)));
            q.spare = q.item.and_then(|i| class_of(i.0)).map_or(0, |c| p.bag.count(feed(c)));
            q.muscle = p.muscle;
            q.signs = signs(p, 1.0);
            q.mood = p.mood;
            q.hurt = p.body.harm();
            q.skill = [p.skill(Skill::Aim), p.skill(Skill::Fight)];
            (q.woe, q.shock) = (bloom_core::anim::reel::Woe::of(&p.body), p.body.shock);
            q.hung = bloom_core::life::stage::slung(p, q.trig.wield.piece);
            if st.blow.map(|b| b.n) != q.blow.map(|b| b.n) {
                q.blow = st.blow;
            }
            let free = q.ride.is_none() && q.lifted.is_none();
            let slot = q.slot;
            q.trig.sees(&mut st, slot, free);
            // (somebody has turned the realism mode on or off: everybody is measured anew, and one's own body made once more)
            if q.real != bloom_core::body::real::on() {
                (q.real, q.key) = (!q.real, 0);
                st.remeasure();
            }
            let p = st.soc.p(PLAYER);
            let key = p.look_key();
            if key != q.key {
                q.key = key;
                let look = st.me().look(&clock);
                if let Some(c) = &mut self.cast {
                    c.order(PLAYER, key, look);
                }
            }
        }
        if let Some((look, mut mesh)) = self.cast.as_mut().and_then(|c| c.mine.take()) {
            // (in the realism mode what they are painted on is large, and there is one of it for all five)
            let sheet = mesh.shape.smooth().then(|| conv::texture(&std::mem::replace(&mut mesh.atlas, bloom_core::color::Canvas::new(1, 1)), true));
            let arm = |b: B| [B::FArmL, B::FArmR, B::UArmL, B::UArmR].iter().any(|r| build::descends(b, *r));
            let (mut a, mut b) = ((*mesh).clone(), (*mesh).clone());
            NpcRig::trim(&mut a, arm);
            NpcRig::trim(&mut b, |x| !arm(x) && !build::descends(x, B::Neck));
            let mut c = (*mesh).clone();
            NpcRig::trim(&mut c, |x| !build::descends(x, B::Neck));
            seated.bind_mut().wear_in(c, (*look).clone(), sheet.clone());
            arms.bind_mut().wear_in(a, (*look).clone(), sheet.clone());
            low.bind_mut().wear_in(b, (*look).clone(), sheet.clone());
            sits.bind_mut().wear_in((*mesh).clone(), (*look).clone(), sheet.clone());
            full.bind_mut().wear_in(*mesh, *look, sheet);
        }
        let store = terrain.bind().store.clone();
        let mut r = Reader::new(&store);
        let air = self.sky.as_ref().map_or_else(Default::default, |s| s.bind().air);
        q.lit.feel(&mut r, q.pos + Vec3::Y * 1.2, dt, &air);
        let light = q.lit;
        let led = self.grip.holds().is_some();
        let on_chain = led && q.holding(COLLAR);
        self.grip.strain *= (-dt * 4.0).exp();
        if let Some(t) = self.grip.tethers.iter().find(|t| t.held) {
            self.grip.strain = self.grip.strain.max(((t.pull - 60.0) / 420.0).clamp(0.0, 1.0));
        }
        self.grip.reel_t += dt * if self.grip.reel { 4.2 } else { 0.0 };
        let (strain, haul) = (self.grip.strain, self.grip.reel.then_some(self.grip.reel_t));
        let perch = self.play.ride.and_then(|(v, s)| self.yard.perch(v, s));
        let q = &mut self.play;
        let [arms, low, full, sits, seated] = q.rigs.as_mut_slice() else { return VarDictionary::new() };
        // (a collar that is round somebody's neck is not also in the hand)
        let what = if on_chain { things::CHAIN_END } else { q.item.filter(|s| s.0 != COLLAR || s.1 == 0).map_or(0, |s| s.0) };
        let armed = q.trig.wield.grasp().filter(|_| !on_chain);
        // a weapon is held by the animator, and not by whoever holds cups
        let id = if armed.is_some() || class_of(what).is_some() || item::seat_of(what).is_some() { 0 } else { what };
        // (and somebody, or a piece of somebody, by `palms`)
        let (bears, full_hands) = (q.palms.busy() && !on_chain && armed.is_none(), q.palms.full());
        let look = if q.look_of as u16 == id { q.look_of } else { id as u32 };
        if let Some(b) = &mut q.blow {
            b.t += dt;
        }
        let idle = Act::None;
        if let Some((_, t)) = &mut q.act {
            *t -= dt;
            if *t <= 0.0 {
                q.act = None;
            }
        }
        let act = q.act.map_or(idle, |a| a.0);
        // (3: something that is over one's head)
        let grip = if on_chain { 1 } else if q.brolly.is_some_and(|b| b.up) { 3 } else { crate::cast::grip_of(id) };
        let flat = Vec3::new(q.vel.x, 0.0, q.vel.z);
        let (raised, facts) = (armed.is_some_and(|g| g.what.raised()), armed.map(|g| g.piece.facts()));
        let mut out = vdict! {
            "item" => what as i64, "load" => armed.map_or(0, |g| g.load) as i64, "room" => facts.as_ref().map_or(0, |f| f.load) as i64, "spare" => q.spare as i64, "kick" => q.kick, "busy" => q.act.is_some() || q.trig.wield.busy(),
            "gun" => facts.as_ref().is_some_and(|f| f.piece.class.flies()), "arm" => armed.is_some(), "fed" => facts.as_ref().is_some_and(|f| f.load > 0), "raised" => raised,
            "ammo" => facts.as_ref().map_or(0, |f| feed(f.piece.class)) as i64, "loading" => armed.is_some_and(|g| matches!(g.what, bloom_core::anim::wield::Do::Load | bloom_core::anim::wield::Do::Clear)),
            "bears" => q.palms.id.unwrap_or(0) as i64, "part" => q.palms.part.is_some(),
            "charge" => armed.map_or(0.0, |g| g.charge), "heat" => armed.map_or(0.0, |g| g.heat), "jammed" => q.trig.wield.jammed, "gait" => q.gait, "woe" => Vector4::new(q.woe.alight, q.woe.chill, q.woe.acid, q.woe.ring),
        };
        if let Some(g) = &armed {
            crate::cards::in_hand(g, q.spare, raise, flat.length(), q.skill[0], &mut out);
        }

        // ---- the arms, in a space of their own below the eye
        {
            let mut rig = arms.bind_mut();
            if let Some(a) = &mut rig.anim {
                let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
                let ahead = Vec3::new(0.0, a.shape.h / 32.0 * 0.86, -2.4);
                a.update(dt, &Drive {
                    pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::new(0.0, 0.0, -flat.length().min(2.4) * (1.0 - raise)), stance: Stance::Stand, act, rate: 1.0, tgt: Some(ahead), gaze: Some(ahead * Vec3::new(1.0, 1.0, 3.0)),
                    mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: q.shock * 0.6, seat: 0.0, wind: Vec3::ZERO, hold: [if grip == 2 { 2 } else { 0 }, grip],
                    arm: armed.as_ref(), view: Some(q.trig.view(Vec3::new(0.0, a.shape.outlook(), 0.0), flat.length())), reel: q.blow, woe: q.woe, make: q.make.as_ref(), ground: &ground,
                });
                // nothing going on: hold what one holds where it can be seen
                let free = q.act.is_none() && armed.is_none();
                q.carry += (if free { 1.0 } else { 0.0 } - q.carry) * (1.0 - (-dt * if free { 9.0 } else { 26.0 }).exp());
                if q.carry > 0.01 {
                    let h = a.shape.outlook();
                    let k = a.shape.h / 53.0;
                    let run = (flat.length() / 5.0).min(1.0);
                    let sw = (q.stride * 2.4).sin() * run * 2.0;
                    if on_chain {
                        // out in front and dragged at, or hand over hand
                        let shake = (self.grip.reel_t * 40.0).sin() * 0.25 * strain;
                        let at = |t: f32, side: f32| Vec3::new((6.2 - 2.4 * t) * side * k, h - (7.4 - 3.2 * t) * k + shake, -(14.5 + 6.5 * t + 1.5 * strain) * k);
                        match haul {
                            Some(t) => {
                                a.present(true, at(0.5 + 0.5 * t.sin(), 1.0), q.carry, 1.0);
                                a.present(false, at(0.5 - 0.5 * t.sin(), -1.0), q.carry, 1.0);
                            }
                            None => {
                                a.present(true, at(0.62 + 0.38 * strain, 1.45 - 0.45 * strain), q.carry, 1.0);
                                a.present(false, if strain > 0.35 { at(0.2 + 0.3 * strain, -0.6) } else { Vec3::new(-8.6 * k, h - (15.0 - 3.0 * run) * k, (-13.0 - sw) * k) }, q.carry, if strain > 0.35 { 1.0 } else { 0.35 });
                            }
                        }
                    } else if bears {
                        q.palms.reach(a, self.cast.as_mut(), dt, q.carry);
                    } else if id != 0 {
                        // (what somebody has been made into is held where one sees of whom)
                        let at = q.thing.as_deref().map_or(Vec3::new(9.4, -7.4, -19.5), bloom_core::droid::wrought::before_the_eye);
                        a.present(true, Vec3::new(at.x * k, h + at.y * k, at.z * k), q.carry, 1.0);
                    } else {
                        a.present(true, Vec3::new(8.6 * k, h - (14.5 - 3.0 * run) * k, (-13.0 + sw) * k), q.carry, 0.35);
                    }
                    if on_chain || bears {
                    } else if led {
                        // wound once round the other fist while the right is busy
                        a.present(false, Vec3::new(-8.2 * k, h - (11.5 - 2.0 * strain) * k, (-15.0 - 5.0 * strain - sw) * k), q.carry, 1.0);
                    } else if grip == 2 {
                        a.present(false, Vec3::new(1.0 * k, h - 8.5 * k, -20.0 * k), q.carry, 1.0);
                    } else {
                        a.present(false, Vec3::new(-8.6 * k, h - (15.0 - 3.0 * run) * k, (-13.0 - sw) * k), q.carry * 0.9, 0.35);
                    }
                }
                out.set("eye", a.shape.outlook() / 32.0);
            }
            rig.lit(&light);
            rig.wash(crate::blaze::wash(&q.woe, q.blow.as_ref()));
            rig.apply();
        }
        let (g, shown) = arms.bind().anim.as_ref().map_or((None, None), |a| (Some(a.grip(true)), a.weapon().cloned()));
        if let Some(g) = g {
            out.set("grip", conv::xf(&g, 1.0 / 32.0));
            let mut on = arms.clone().upcast::<Node3D>();
            let own = q.thing.as_deref().filter(|_| id != 0 && !third);
            let there = crate::goods::hold(&mut q.made[0], &mut on, own, &g, &light, Vector2::new(ARM_LENS, 0.92), 1);
            q.held[0].show(arms, if there { 0 } else { look }, &g, true, &terrain, &light, Vector2::new(ARM_LENS, 0.92), 1);
            q.arms[0].show(&mut on, shown.as_ref().filter(|_| !third), conv::cell(&light), Vector2::new(ARM_LENS, 0.92), 1, false);
            q.arms[0].lit(&light);
            if armed.is_some() && !third {
                // where the end of it is, in the space of the arms: what comes out of it comes out there
                out.set("muzzle", conv::v3(q.arms[0].muzzle));
                out.set("way", conv::v3(q.arms[0].way));
                out.set("eject", conv::v3(q.arms[0].eject));
                let v: VarArray = q.arms[0].prongs.iter().flat_map(|p| p.map(|v| conv::v3(v).to_variant())).collect();
                out.set("prongs", &v);
            }
        }

        // ---- the body in the world: it turns after the head, as anyone's does
        let turn = bloom_core::life::live::wrap(q.yaw - q.body);
        let ease = if flat.length() > 0.4 { 10.0 } else if turn.abs() > 0.75 { 5.0 } else { 0.0 };
        q.body = bloom_core::life::live::wrap(q.body + turn * (1.0 - (-dt * ease).exp()));
        let mut stance = if q.flies { Stance::Fall } else if q.touch.ladder && !q.touch.ground { Stance::Climb } else if q.touch.water > 0.9 { Stance::Swim } else if !q.touch.ground && q.vel.y < -6.0 { Stance::Fall } else if q.crouch { Stance::Crouch } else { Stance::Stand };
        let (mut yaw, mut seat) = (q.body, 0.0);
        if let Some((_, y, h)) = q.seat {
            (stance, yaw, seat) = (Stance::Sit, y, h);
        }
        let mut vel = q.vel;
        if let Some(p) = &perch {
            (stance, yaw, seat, q.body) = (p.stance, p.yaw, p.seat, p.yaw);
            if p.stance != Stance::Stand {
                vel = Vec3::ZERO;
            }
        }
        let back = if third || q.seat.is_some() || perch.is_some() { Vec3::ZERO } else { -dir_of(yaw) * 0.17 };
        let pos = q.pos + back;
        let cell = std::cell::RefCell::new(&mut r);
        let within = perch.as_ref().filter(|p| p.stance != Stance::Stand).map(|p| p.floor());
        let ground = |x: f32, z: f32, y: f32| within.unwrap_or_else(|| space::footing(&mut cell.borrow_mut(), x, y, z));
        let mut frames = None;
        {
            let mut rig = full.bind_mut();
            if let Some(a) = &mut rig.anim {
                a.update(dt, &Drive {
                    pos, yaw, vel, stance, act: if perch.is_some() { Act::None } else if act == Act::None && bears && full_hands { Act::Behold } else { act }, rate: 1.0, tgt: Some(q.eye + q.look * 2.4), gaze: Some(q.eye + q.look * 6.0), mood: q.mood, signs: q.signs, talk: 0.0, hurt: q.hurt, shock: q.shock, seat, wind: Vec3::ZERO,
                    hold: if bears { [0, !full_hands as u8] } else { [if grip == 2 { 2 } else { 0 }, grip] }, arm: armed.as_ref().filter(|_| perch.is_none()), view: None, reel: q.blow, woe: q.woe, make: q.make.as_ref(), ground: &ground,
                });
                if let Some(p) = &perch {
                    p.hold(a);
                }
                let hung = q.hung.map(|p| p.map(|p| {
                    let (b, at) = bloom_core::anim::wield::stowed(&a.shape, &a.rest, &p.frame(), false);
                    (p, glam::Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * a.frames.0[b.i()] * at)
                }));
                frames = Some((a.frames.clone(), a.grip(true), a.weapon().cloned(), hung));
            }
            if third { rig.lit(&light) } else { rig.light(Vector4::new(0.84, 0.82, 0.80, 0.55)) }
            rig.wash(crate::blaze::wash(&q.woe, q.blow.as_ref()));
            // (nobody sees their own face, but for whoever looks at themselves from behind)
            rig.show(third.then_some(0.06));
        }
        let at = perch.as_ref().map_or_else(|| Transform3D::new(Basis::from_axis_angle(Vector3::UP, yaw), conv::v3(pos)), |p| p.node);
        full.set_transform(at);
        low.set_transform(at);
        seated.set_transform(at);
        let rides = perch.is_some();
        low.set_visible(!third && !rides);
        seated.set_visible(!third && rides);
        out.set("riding", rides);
        let id = if rides { 0 } else { id };
        if let Some((fr, g, shown, hung)) = frames {
            let mut rig = if rides { seated.bind_mut() } else { low.bind_mut() };
            rig.lit(&light);
            rig.wash(crate::blaze::wash(&q.woe, q.blow.as_ref()));
            rig.mimic(&fr);
            drop(rig);
            out.set("head", at * conv::xf(&fr.0[B::Head.i()], 1.0 / 32.0));
            let mut on = full.clone().upcast::<Node3D>();
            let own = q.thing.as_deref().filter(|_| id != 0);
            let there = crate::goods::hold(&mut q.made[1], &mut on, own, &g, &light, Vector2::new(1.0, 0.0), 2);
            if !q.worn.is_empty() || !q.plates.is_empty() {
                let whole = full.clone();
                let whole = whole.bind();
                if let Some(a) = &whole.anim { crate::goods::wear(&mut q.plates, &mut on, &q.worn, a, &light, Vector2::new(1.0, 0.0), 2); }
            }
            q.held[1].show(full, if id == 0 || there { 0 } else { look }, &g, true, &terrain, &light, Vector2::new(1.0, 0.0), 2);
            q.arms[1].show(&mut on, shown.as_ref(), conv::cell(&light), Vector2::new(1.0, 0.0), 2, false);
            q.arms[1].lit(&light);
            for (i, h) in hung.into_iter().enumerate() {
                q.slung[i].rest(&mut on, h.map(|h| h.0), h.map_or(glam::Affine3A::IDENTITY, |h| h.1), conv::cell(&light), 2, false);
                q.slung[i].lit(&light);
            }
            if third && armed.is_some() {
                out.set("muzzle", at * conv::v3(q.arms[1].muzzle));
                out.set("way", at.basis * conv::v3(q.arms[1].way));
                out.set("eject", at * conv::v3(q.arms[1].eject));
                let v: VarArray = q.arms[1].prongs.iter().flat_map(|p| p.map(|v| (at * conv::v3(v)).to_variant())).collect();
                out.set("prongs", &v);
            }
        }

        // ---- whoever is between those hands, or whatever it is
        if let Some(c) = &mut self.cast {
            q.palms.show(dt, arms, full, c, q.look, q.vel, rides, &light);
        }

        // ---- the double: whatever the body is doing, it stands and faces whoever looks at it,
        // in the same clothes, with the same wounds and the same face
        {
            let turned = bloom_core::life::live::wrap(q.yaw - q.glance.2);
            q.glance.2 = q.yaw;
            let quick = |x: f32| (x / dt.max(1e-3) * 0.16).clamp(-0.7, 0.7);
            let ease = 1.0 - (-dt * 7.0).exp();
            q.glance.0 += (quick(-turned) - q.glance.0) * ease;
            q.glance.1 += ((q.look.y * 0.5).clamp(-0.45, 0.45) - q.glance.1) * ease;
            let mut rig = sits.bind_mut();
            let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
            let top = rig.top;
            if let Some(a) = &mut rig.anim {
                let eye = a.shape.outlook() / 32.0 - 0.02;
                a.update(dt, &Drive {
                    pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: Some(Vec3::new(q.glance.0 * 1.6, eye + q.glance.1, -2.2)), mood: q.mood, signs: q.signs, talk: 0.0,
                    hurt: [q.hurt[0], q.hurt[1], q.hurt[2], q.hurt[3], 0.0, 0.0], shock: 0.0, seat: 0.0, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: q.make.as_ref(), ground: &flat,
                });
                // from the crown of the hat to the waist, and how far to one side the face is
                out.set("bust", Vector2::new(top, a.shape.torso(10.5).y / 32.0));
                out.set("aside", (conv::xf(&a.frames.0[B::Head.i()], 1.0 / 32.0) * Vector3::new(0.0, 0.25, 0.0)).x);
            }
            rig.light(Vector4::new(0.80, 0.80, 0.82, 0.0));
            rig.show(Some(0.12));
        }
        out
    }

    /// A mesh for any item, for hands, floors and shop windows.
    #[func]
    fn item_mesh(&self, id: i64) -> Option<Gd<godot::classes::ArrayMesh>> {
        Some(self.terrain.as_ref()?.bind().item(id as u32))
    }
    /// The picture of an item. `look` picks out a particular garment, or a particular weapon: that one is drawn while one
    /// waits, and there is nothing to be had until it is ready.
    #[func]
    fn icon(&mut self, id: i64, look: i64) -> Option<Gd<ImageTexture>> {
        let id = id as u16;
        if !item::exists(id) {
            return None;
        }
        // as fine as the page they are shown on
        let px = (godot::classes::DisplayServer::singleton().window_get_size().y as f32 * 48.0 / 900.0).round().clamp(48.0, 96.0) as i32;
        if let Some(c) = class_of(id) {
            // (lists that only know what sort of thing they mean ask with 0, and get the plainest there is. There is more to
            // see on a weapon than on a loaf of bread: it is drawn a third larger)
            return crate::cards::icon(&crate::cards::seen(look).unwrap_or_else(|| Piece::plain(c)), px * 4 / 3);
        }
        if let Some(l) = crate::parts::seen(look).filter(|_| item::seat_of(id).is_some()) {
            // (that very one, as soon as it has been drawn)
            return crate::parts::icon(&l, px * 4 / 3);
        }
        if crate::goods::is_one(id) {
            // (the very one, as soon as it has been drawn, and a plain one for whoever only knows the sort; and until then what any of them is like)
            let t = match look { 0 => crate::goods::plain(id).map(|d| crate::goods::note(&d)), _ => Some(look) }.and_then(|l| crate::goods::icon(l, px * 4 / 3));
            if t.is_some() { return t; }
        }
        if px != self.play.icon_px || self.play.icons.len() > 4000 {
            self.play.icons.clear();
            self.play.icon_px = px;
        }
        let k = (id, look as u64);
        if let Some(t) = self.play.icons.get(&k) {
            return Some(t.clone());
        }
        let c = if id >= WEAR0 && look != 0 {
            // colours follow from the garment's own seed
            let g = self.sim.as_ref().and_then(|s| {
                let st = s.stage.lock();
                let hit = |g: &wardrobe::Garment| g.def == id - WEAR0 && (g.seed as u64 ^ (g.quality as u64) << 32 ^ (g.def as u64) << 40) == look as u64;
                let me = st.soc.p(PLAYER);
                let mine = me.wear.items.iter().chain(me.bag.iter().filter_map(|s| s.wear.as_ref())).find(|g| hit(g)).cloned();
                mine.or_else(|| st.live.iter().flatten().flat_map(|a| st.soc.p(a.id).wear.items.iter()).find(|g| hit(g)).cloned()).or_else(|| st.soc.lots.values().flat_map(|f| f.stock.iter().filter_map(|s| s.wear.as_ref())).find(|g| hit(g)).cloned())
            });
            g.map_or_else(|| things::icon(id, 1, px), |g| things::wear_icon(&g, px))
        } else if matches!(id, FLOWER_SEED | CUT_FLOWER) {
            let l = self.stage(|st| st.soc.strain(look as u32).map(|s| s.look)).flatten();
            things::flower_icon(id == FLOWER_SEED, l.unwrap_or(things::ANY_FLOWER), px)
        } else if id == block::SAPLING && look != 0 {
            things::sapling_icon(look as u32, px)
        } else if id < PROP0 && look != 0 {
            things::cut_icon(id, look as u8, px)
        } else if let Some(kind) = item::prop_of(id).filter(|_| look != 0) {
            let (culture, tier, copy) = as_made(look as u64);
            things::goods_icon(kind, culture, tier, copy, px)
        } else {
            things::icon(id, 1, px)
        };
        let t = conv::texture(&c, false);
        self.play.icons.insert(k, t.clone());
        Some(t)
    }

    // ------------------------------------------------------------- what the interface asks

    /// The player at a glance, cheap enough to ask every frame.
    #[func]
    fn me(&self) -> VarDictionary {
        let Some(sim) = &self.sim else { return VarDictionary::new() };
        let Some(st) = sim.stage.try_lock() else { return VarDictionary::new() };
        let p = st.soc.p(PLAYER);
        let b = &p.body;
        let needs: PackedFloat32Array = p.need.list().to_vec().into();
        let belt: VarArray = (0..BELT).map(|i| p.bag.slots.get(i).and_then(|s| s.as_ref()).map_or(Variant::nil(), |s| told(&st, s).to_variant())).collect();
        let town = st.soc.land.town_at(self.play.pos.x as i32, self.play.pos.z as i32).map_or("the wild", |t| st.soc.land.history.places[t.place as usize].name.as_str());
        let alarm = st.soc.land.town_at(self.play.pos.x as i32, self.play.pos.z as i32).map_or(0.0, |t| st.soc.towns[t.place as usize].alarm);
        // which part of it, and which street
        let part = st.soc.land.town_at(self.play.pos.x as i32, self.play.pos.z as i32).map(|t| (t.ward_at(self.play.pos.x as i32, self.play.pos.z as i32), t.street_name(self.play.pos.x, self.play.pos.z, 1.5)));
        let (ward, street) = part.map_or((None, ""), |p| (p.0, p.1.unwrap_or("")));
        let foes = st.live.iter().flatten().filter(|a| matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. })).count();
        let seen = st.live.iter().flatten().map(|a| a.seen.iter().find(|s| s.id == PLAYER && s.t < 0.6).map_or(0.0, |s| s.sure)).fold(0.0f32, f32::max);
        vdict! {
            "needs" => &needs, "belt" => &belt, "slot" => self.play.slot as i64, "coins" => p.coins, "blood" => b.blood, "pain" => b.pain, "wits" => b.wits, "wind" => b.wind, "shock" => b.shock, "drunk" => b.drunk, "heat" => b.heat,
            "ill" => b.ill, "toxin" => b.toxin, "nausea" => b.nausea, "bleeding" => b.bleeding(), "harm" => &b.harm().iter().map(|v| v.to_variant()).collect::<VarArray>(), "alive" => p.alive(), "awake" => b.conscious(), "eyes" => Vector2::new(b.eyes()[1], b.eyes()[0]), "wanted" => st.bounty(), "illness" => b.illness.as_str(), "feels" => st.keep.feels, "mood" => p.mood.top().0,
            "date" => st.soc.clock.date().as_str(), "t" => st.soc.clock.t, "time" => st.soc.clock.clock().as_str(), "hour" => st.soc.clock.hour(), "season" => st.soc.clock.season(), "town" => town, "ward" => ward.map_or("", |w| w.name.as_str()), "ward_is" => ward.map_or("", |w| w.kind.says()), "street" => street, "dress" => &vdict! { "shame" => st.yours.sits.shame, "cold" => st.yours.sits.cold, "pride" => st.yours.sits.pride, "eyes" => st.yours.eyes as i64, "wet" => p.soaked, "in" => bloom_core::life::attire::in_words(&st.yours.worn) }, "alarm" => alarm, "foes" => foes as i64, "seen" => seen, "lit" => sim.you.lock().lit, "crouch" => self.play.crouch,
            "name" => p.given.as_str(), "form" => FORMS[self.play.form as usize], "cause" => p.cause.as_str(), "creative" => st.creative, "god" => st.god, "health" => (b.health() * 0.01).clamp(0.0, 1.0), "chain" => self.grip.holds().map_or(String::new(), |i| st.soc.p(i).given.clone()).as_str(), "kept" => st.canister.len() as i64,
        }
    }
    #[func]
    fn person(&self, id: i64) -> VarDictionary {
        self.dossier(id as Id).unwrap_or_default()
    }
    /// What is said aloud and by whom, since last asked; and everything else that happened.
    #[func]
    fn happenings(&mut self) -> VarArray {
        // names and voices come from the living. If they are busy the words can wait a frame
        let talk = self.news.iter().any(|e| matches!(e, Event::Say { .. } | Event::Call { .. }));
        let mut heard: FxHashMap<Id, (String, f32, f32, Vec3, bool)> = FxHashMap::default();
        // (whoever speaks out of what somebody has made them into, and what that is called)
        let mut within: FxHashMap<Id, String> = FxHashMap::default();
        if talk {
            match self.sim.as_ref().and_then(|s| s.stage.try_lock()) {
                Some(mut st) => {
                    self.late = 0;
                    for e in &self.news {
                        if let Event::Say { who, .. } | Event::Call { whose: who, .. } = e {
                            if let Some(w) = st.soc.p(*who).droid.as_ref().and_then(|d| d.berth.wrought().or(d.into)).and_then(|n| st.soc.page(n)) {
                                let p = st.soc.p(*who);
                                within.insert(*who, if p.tie(PLAYER).is_some_and(|t| t.known > 0.0) { p.given.clone() } else { format!("The {}", w.ware().name) });
                            }
                            heard.entry(*who).or_insert_with(|| {
                                let pitch = voice_of(&mut st, *who);
                                let p = st.soc.p(*who);
                                // (whoever is in the bag has no head to be seen, and is heard from there)
                                let at = if p.droid.as_ref().is_some_and(|d| d.berth.bearer() == Some(PLAYER)) { st.you.pos + Vec3::Y * 0.9 } else { Vec3::ZERO };
                                (if p.tie(PLAYER).is_some_and(|t| t.known > 0.05) { p.given.clone() } else { p.stranger(&st.soc.clock).to_string() }, pitch, p.broken_up(), at, p.droid.as_ref().is_some_and(|d| d.pressed.is_some()))
                            });
                        }
                    }
                }
                None if self.late < 6 => {
                    self.late += 1;
                    return VarArray::new();
                }
                None => {}
            }
        }
        let v = std::mem::take(&mut self.news);
        let steps = self.cast.as_mut().map(|c| std::mem::take(&mut c.steps)).unwrap_or_default();
        let place = |c: &Option<Cast>, id: Id| c.as_ref().and_then(|c| c.at(id)).map_or(Vector3::ZERO, |(p, h)| conv::v3(p + Vec3::Y * h));
        let mut out: VarArray = v
            .into_iter()
            .filter_map(|e| {
                Some(match e {
                    Event::Say { who, to, text, secs, loud } => {
                        let (name, pitch, broken, bag, dull) = heard.get(&who).cloned().unwrap_or((String::new(), 1.0, 0.0, Vec3::ZERO, false));
                        let at = Some(place(&self.cast, who)).filter(|p| *p != Vector3::ZERO).unwrap_or(conv::v3(bag));
                        // (whoever hangs there and says a verse sings it, if there is a band to sing it with: that takes as long as it takes)
                        let sung = crate::mill_band::sings(who, &text);
                        let secs = if sung { secs.max(12.0) } else { secs };
                        vdict! { "kind" => "say", "pitch" => pitch, "broken" => broken, "dull" => dull, "who" => who as i64, "to" => to as i64, "name" => name.as_str(), "text" => text.as_str(), "secs" => secs, "loud" => loud, "at" => at, "sung" => sung }
                    }
                    Event::Call { whose, at, text, loud } => {
                        // (it is a voice that one may know, and there is nobody there)
                        let (_, pitch, broken, ..) = heard.get(&whose).cloned().unwrap_or((String::new(), 1.0, 0.0, Vec3::ZERO, false));
                        let own = within.get(&whose);
                        vdict! { "kind" => "say", "pitch" => pitch, "broken" => if own.is_some() { broken } else { 0.0 }, "dull" => true, "who" => 0, "to" => 0, "name" => own.map_or("A box on the wall", |n| n.as_str()), "text" => text.as_str(), "secs" => 2.6, "loud" => loud, "at" => conv::v3(at) }
                    }
                    Event::Sound { name, at, loud } => vdict! { "kind" => "sound", "name" => name, "at" => conv::v3(at), "loud" => loud },
                    Event::Blood { at, dir, amount } => vdict! { "kind" => "blood", "at" => conv::v3(at), "dir" => conv::v3(dir), "amount" => amount, "lands" => &drops(&self.terrain, at, dir, amount) },
                    Event::Leak { at, dir, amount, hue } => vdict! { "kind" => "leak", "at" => conv::v3(at), "dir" => conv::v3(dir), "amount" => amount, "hue" => crate::arms::hue(hue), "lands" => &drops(&self.terrain, at, dir, amount) },
                    Event::Rent { who, part, at, dir, force, how, skin, hue, gives, off } => vdict! { "kind" => "rent", "who" => who as i64, "part" => part.name(), "at" => conv::v3(at), "dir" => conv::v3(dir), "force" => force, "how" => how as i64, "skin" => skin as i64, "hue" => crate::arms::hue(hue), "gives" => gives, "off" => off },
                    Event::Shot { from, to, by } => vdict! { "kind" => "shot", "from" => conv::v3(from), "to" => conv::v3(to), "by" => by as i64 },
                    Event::Spark { at } => vdict! { "kind" => "spark", "at" => conv::v3(at) },
                    Event::Toast(tone, t) => vdict! { "kind" => "toast", "tone" => tone.name(), "text" => t.as_str() },
                    Event::Hurt { part, force, how } => vdict! { "kind" => "hurt", "part" => part.name(), "force" => force, "how" => how as i64 },
                    Event::Fired { by, piece, from, ends, charge } => {
                        let v: VarArray = ends.iter().map(|e| vdict! { "at" => conv::v3(e.at), "normal" => conv::v3(e.normal), "on" => e.on as i64, "who" => e.who as i64 }.to_variant()).collect();
                        vdict! { "kind" => "fired", "by" => by as i64, "from" => conv::v3(from), "ends" => &v, "charge" => charge, "weapon" => &crate::arms::brief(&piece) }
                    }
                    Event::Loosed { id, by, piece, from, vel, fall } => vdict! { "kind" => "loosed", "id" => id as i64, "by" => by as i64, "from" => conv::v3(from), "vel" => conv::v3(vel), "fall" => fall, "weapon" => &crate::arms::brief(&piece) },
                    Event::Bounced { id, at, vel } => vdict! { "kind" => "bounced", "id" => id as i64, "at" => conv::v3(at), "vel" => conv::v3(vel) },
                    Event::Landed { id, at, normal, on, who } => vdict! { "kind" => "landed", "id" => id as i64, "at" => conv::v3(at), "normal" => conv::v3(normal), "on" => on as i64, "who" => who as i64 },
                    Event::Arced { by, piece, path, force } => {
                        let v: PackedVector3Array = path.iter().map(|p| conv::v3(*p)).collect();
                        vdict! { "kind" => "arced", "by" => by as i64, "path" => &v, "force" => force, "weapon" => &crate::arms::brief(&piece) }
                    }
                    Event::Burst { at, how, size } => vdict! { "kind" => "burst", "at" => conv::v3(at), "how" => how as i64, "size" => size },
                    Event::Scar { at, normal, on, how, size } => vdict! { "kind" => "scar", "at" => conv::v3(at), "normal" => conv::v3(normal), "on" => on as i64, "how" => how as i64, "size" => size },
                    Event::Strike { who, part, dir, force, how, at } => vdict! { "kind" => "strike", "who" => who as i64, "part" => part.name(), "dir" => conv::v3(dir), "force" => force, "how" => how as i64, "at" => conv::v3(at) },
                    Event::Worked { by, cue, at } => {
                        let p = self.cast.as_ref().and_then(|c| c.weapon_of(by)).or(self.play.trig.wield.piece.filter(|_| by == PLAYER));
                        vdict! { "kind" => "worked", "by" => by as i64, "cue" => cue as i64, "name" => cue.sound(), "at" => conv::v3(at), "action" => p.map_or(0, |p| p.action() as i64), "weapon" => &p.map(|p| crate::arms::brief(&p)).unwrap_or_default() }
                    }
                    Event::Carried { at } => { self.play.lifted = Some((at, 0.2)); return None }
                    Event::Thrown { at, vel } => {
                        // off one's feet, and wherever that leads
                        let q = &mut self.play;
                        (q.ride, q.left) = (None, 0.5);
                        q.pos = at + Vec3::Y * 0.15;
                        q.vel = vel;
                        q.touch.ground = false;
                        vdict! { "kind" => "thrown", "force" => vel.length() }
                    }
                    Event::Jolt { force } => vdict! { "kind" => "jolt", "force" => force },
                    Event::Taken { works } => vdict! { "kind" => "taken", "works" => works as i64 },
                    Event::Jailed { hours } => vdict! { "kind" => "jailed", "hours" => hours },
                    Event::Died { who } => vdict! { "kind" => "died", "who" => who as i64 },
                    Event::Sucked { who, at } => vdict! { "kind" => "sucked", "who" => who as i64, "at" => conv::v3(at) },
                    Event::Popped { who, at } => vdict! { "kind" => "popped", "who" => who as i64, "at" => conv::v3(at) },
                    _ => return None,
                }.to_variant())
            })
            .collect();
        for (at, v, iron) in std::mem::take(&mut self.herd.steps).into_iter().take(10) {
            out.push(&vdict! { "kind" => "sound", "name" => if iron { "metal_step" } else { "soil_step" }, "at" => conv::v3(at), "loud" => v }.to_variant());
        }
        for (name, at, v) in std::mem::take(&mut self.engines.noise).into_iter().take(6) {
            out.push(&vdict! { "kind" => "sound", "name" => name, "at" => conv::v3(at), "loud" => v }.to_variant());
        }
        for (name, at, v) in std::mem::take(&mut self.iron.noise).into_iter().take(4) {
            out.push(&vdict! { "kind" => "sound", "name" => name, "at" => conv::v3(at), "loud" => v }.to_variant());
        }
        for (name, at, v) in std::mem::take(&mut self.yard.noise).into_iter().take(6) {
            out.push(&vdict! { "kind" => "sound", "name" => name, "at" => conv::v3(at), "loud" => v }.to_variant());
        }
        for (id, at, v, heavy) in steps.into_iter().take(12) {
            out.push(&vdict! { "kind" => "step", "who" => id as i64, "at" => conv::v3(at), "loud" => v, "heavy" => heavy }.to_variant());
        }
        out
    }
    /// Where the end of somebody's weapon is, which way it looks, and where spent cases come out of it: nothing, if
    /// they have none in their hands.
    #[func]
    fn muzzle_of(&self, id: i64) -> VarArray {
        self.cast.as_ref().and_then(|c| c.muzzle(id as Id)).map_or_else(VarArray::new, |m| varray![conv::v3(m.0), conv::v3(m.1), conv::v3(m.2)])
    }
    /// Wherever a weapon hums in somebody's hands: from where to where a spark may jump, how strongly, and whose it is.
    #[func]
    fn sparks(&self) -> VarArray {
        self.cast.as_ref().map_or_else(VarArray::new, |c| c.sparks().map(|(id, a, b, k)| varray![conv::v3(a), conv::v3(b), k, id as i64].to_variant()).collect())
    }
    /// Where someone's head is, for the words above it.
    #[func]
    fn head_of(&self, id: i64) -> Vector3 {
        self.cast.as_ref().and_then(|c| c.crown(id as Id)).map_or(Vector3::ZERO, conv::v3)
    }
    /// The middle of somebody's face, for a camera to find.
    #[func]
    fn face_of(&self, id: i64) -> Vector3 {
        self.cast.as_ref().and_then(|c| c.face(id as Id)).map_or(Vector3::ZERO, conv::v3)
    }
    /// Let the small window's camera see one person and nobody else.
    #[func]
    fn sitter(&mut self, id: i64) {
        if let Some(c) = &mut self.cast {
            c.sitter = id as Id;
        }
    }
    /// What lies about within forty metres, or round one's eye: `id item at age`; and of a weapon, or of a piece of somebody (`part`), `look`
    /// (which one), `pose` (how it lies) and `rest` (whether it still moves). Nothing at all when the simulation is in the middle of something: then
    /// everything lies where it did a moment ago.
    #[func]
    fn loose_things(&self) -> Variant {
        let Some(st) = self.sim.as_ref().and_then(|s| s.stage.try_lock()) else { return Variant::nil() };
        // (the overseer's eye has left the body, and what they lay down is to be seen as well)
        let eye = self.base().get_viewport().and_then(|v| v.get_camera_3d()).map_or(self.play.pos, |c| conv::g3(c.get_global_position()));
        let v: VarArray = st
            .things
            .iter()
            .filter(|t| (t.pos - self.play.pos).length() < 40.0 || (t.pos - eye).length() < 60.0)
            .map(|t| {
                let mut d = vdict! { "id" => t.id as i64, "item" => t.stack.look() as i64, "at" => conv::v3(t.pos), "age" => t.age };
                if let (Some((at, ..)), Some(p)) = (t.lies(), t.stack.arms()) {
                    d.set("look", crate::cards::note(&p));
                    d.set("pose", conv::xf(&at, 1.0));
                    d.set("rest", t.rest);
                } else if let Some((at, look)) = crate::parts::lying(t) {
                    d.set("part", true);
                    // (how much there is still going on in it: `restless.rs`)
                    d.set("quick", st.quick(t.id));
                    d.set("look", look);
                    d.set("pose", conv::xf(&at, 1.0));
                    d.set("rest", t.rest);
                } else if let Some((at, look)) = crate::goods::lying(&st.soc, t) {
                    d.set("part", true);
                    d.set("look", look);
                    d.set("pose", conv::xf(&at, 1.0));
                    d.set("rest", t.rest);
                }
                d.to_variant()
            })
            .collect();
        v.to_variant()
    }

    // ------------------------------------------------------------- bags and benches

    #[func]
    fn slots(&self, b: Variant) -> VarArray {
        let Some(sim) = &self.sim else { return VarArray::new() };
        let mut st = sim.stage.lock();
        let v = st.open_box(box_of(&b)).slots.clone();
        v.iter().map(|x| x.as_ref().map_or(Variant::nil(), |x| told(&st, x).to_variant())).collect()
    }
    /// The bench one is standing at: how good it is, what would make it better, and whose
    /// four walls it stands in.
    #[func]
    fn bench_info(&self) -> VarDictionary {
        self.stage(|st| {
            let Some(c) = st.at_bench else { return VarDictionary::new() };
            let g = st.grade(c);
            let need: VarArray = rooms::upgrade(g).unwrap_or(&[]).iter().map(|(i, n)| vdict! { "id" => *i as i64, "n" => *n as i64, "have" => st.soc.p(PLAYER).bag.count(*i) as i64, "name" => item::def(*i).name }.to_variant()).collect();
            let mut d = vdict! { "grade" => rooms::GRADES[g as usize], "need" => &need, "top" => rooms::upgrade(g).is_none() };
            if let Some(q) = st.soc.premises.iter().find(|q| q.owner == PLAYER && q.holds(c)) {
                let hands: PackedStringArray = q.hands.iter().map(|h| GString::from(&format!("{}, {}", st.soc.p(*h).given, st.soc.p(*h).role.title()))).collect::<Vec<_>>().into();
                let want = st.soc.want_hand().filter(|w| w.0 == q.id).map_or("", |w| w.2.title());
                d.extend_dictionary(&vdict! { "room" => q.id as i64, "name" => q.firm.name.as_str(), "till" => q.firm.coins, "earn" => q.firm.earn, "looks" => q.looks, "hands" => &hands, "want" => want, "stock" => q.firm.stock.iter().map(|s| s.n as i64).sum::<i64>(), "box" => &box_to(Box_::Room(q.id)) }, true);
            }
            d
        })
        .unwrap_or_default()
    }
    #[func]
    fn improve_bench(&self) -> GString {
        self.stage(|st| st.at_bench.map_or(Err("There is no bench here.".into()), |c| st.improve(c))).map_or(GString::new(), |r| GString::from(&r.err().unwrap_or_default()))
    }
    /// Coins into one's own till, or out of it.
    #[func]
    fn till(&self, room: i64, put: f32) -> f32 {
        self.stage(|st| st.till(room as u32, put)).unwrap_or(0.0)
    }

    #[func]
    fn box_name(&self, b: Variant) -> GString {
        let Some(sim) = &self.sim else { return GString::new() };
        let st = sim.stage.lock();
        let n = match box_of(&b) { Box_::Me => "Your things".to_string(), Box_::Lot(t, l) => st.soc.lots.get(&(t, l)).map_or("Stores".into(), |f| f.name.clone()), Box_::Chest(..) => "Chest".into(), Box_::Person(i) => format!("{}'s pockets", st.soc.p(i).given), Box_::Room(i) => st.soc.room(i).map_or("Stores".into(), |q| q.firm.name.clone()), Box_::Cart(i) => st.soc.fleet.get(i).map_or("The back".into(), |v| format!("In the back of the {}", v.title())) };
        GString::from(&n)
    }
    #[func]
    fn move_item(&self, from: Variant, i: i64, to: Variant, j: i64, n: i64) -> bool {
        self.sim.as_ref().is_some_and(|s| s.stage.lock().shift((box_of(&from), i as usize), (box_of(&to), j as usize), n.clamp(1, 9999) as u16))
    }
    /// Send a stack across to wherever it fits.
    #[func]
    fn send_item(&self, from: Variant, i: i64, to: Variant) -> bool {
        let Some(sim) = &self.sim else { return false };
        let mut st = sim.stage.lock();
        let (a, b) = (box_of(&from), box_of(&to));
        let Some(s) = st.open_box(a).slots.get(i as usize).cloned().flatten() else { return false };
        let j = st.open_box(b).place_for(&s);
        j.is_some_and(|j| st.shift((a, i as usize), (b, j), s.n))
    }
    /// The move and the send of the overseer's page: done from above, so nothing is anybody's to have taken.
    #[func]
    fn arrange_item(&self, from: Variant, i: i64, to: Variant, j: i64, n: i64) -> bool {
        self.sim.as_ref().is_some_and(|s| s.stage.lock().arrange((box_of(&from), i as usize), (box_of(&to), j as usize), n.clamp(1, 9999) as u16))
    }
    #[func]
    fn arrange_send(&self, from: Variant, i: i64, to: Variant) -> bool {
        let Some(sim) = &self.sim else { return false };
        let mut st = sim.stage.lock();
        let (a, b) = (box_of(&from), box_of(&to));
        let Some(s) = st.open_box(a).slots.get(i as usize).cloned().flatten() else { return false };
        let j = st.open_box(b).place_for(&s);
        j.is_some_and(|j| st.arrange((a, i as usize), (b, j), s.n))
    }
    /// A garment from any place in any of these, put on somebody; what they had on there takes its place.
    #[func]
    fn dress(&self, who: i64, from: Variant, i: i64) -> bool {
        self.sim.as_ref().is_some_and(|s| s.stage.lock().dress_them(who as Id, (box_of(&from), i.max(0) as usize)))
    }
    /// What somebody has on in a slot comes off them into a place in any of these.
    #[func]
    fn strip(&self, who: i64, slot: GString, to: Variant, j: i64) -> bool {
        let k = bloom_core::body::wardrobe::ALL_SLOTS.iter().copied().find(|k| format!("{k:?}") == slot.to_string());
        k.is_some_and(|k| self.sim.as_ref().is_some_and(|s| s.stage.lock().strip_worn(who as Id, k, (box_of(&to), j.max(0) as usize))))
    }
    /// Put on what is in a slot, or take off what is worn.
    #[func]
    fn wear(&self, who: i64, slot: GString, from: i64) -> bool {
        let Some(sim) = &self.sim else { return false };
        let mut st = sim.stage.lock();
        let id = who as Id;
        let clock = st.soc.clock;
        let k = wardrobe::ALL_SLOTS.iter().copied().find(|k| format!("{k:?}") == slot.to_string());
        let adult = st.soc.p(id).adult(&clock);
        let p = st.soc.p_mut(id);
        if from >= 0 {
            let Some(s) = p.bag.slots.get_mut(from as usize).and_then(|s| s.take()) else { return false };
            match s.wear.clone() {
                Some(g) if adult || g.def().for_minors() => {
                    let old = p.wear.put(g);
                    p.bag.slots[from as usize] = old.map(Stack::garment);
                }
                _ => {
                    p.bag.slots[from as usize] = Some(s);
                    return false;
                }
            }
        } else if let Some(k) = k {
            // only grown people's clothes come off, and never the last layer
            if !adult || matches!(k, Slot::InnerTop | Slot::InnerBottom) {
                return false;
            }
            if let Some(g) = p.wear.take(k) {
                if let Some(back) = p.bag.add(Stack::garment(g)) {
                    p.wear.put(back.wear.expect("just put in"));
                    return false;
                }
            }
        }
        let key = st.soc.p(id).look_key();
        if id == PLAYER {
            let p = st.me();
            p.dressed = p.outfit_key();
        }
        if let Some(a) = st.get_mut(id) {
            a.look_key = key;
        }
        true
    }
    #[func]
    fn recipes(&self, bench: i64) -> VarArray {
        let Some(sim) = &self.sim else { return VarArray::new() };
        let st = sim.stage.lock();
        let bag = &st.soc.p(PLAYER).bag;
        if bench as u16 == ST_SEWING {
            // (what the works sends its nandroids out in is sewn by whoever has one to put it on, and nobody else is asked)
            let has = st.creative || st.soc.p(PLAYER).made() || !st.soc.androids_of(PLAYER).is_empty();
            return wardrobe::DEFS
                .iter()
                .enumerate()
                .filter(|(_, d)| !d.tags.contains(&"stock") && (has || !d.tags.contains(&"nandroid")))
                .map(|(i, d)| {
                    let (c, l) = item::sewing_cost(i as u16);
                    let need: VarArray = [(CLOTH, c), (THREAD, 1), (LEATHER, l)].iter().filter(|x| x.1 > 0).map(|(i, n)| vdict! { "id" => *i as i64, "n" => *n as i64, "name" => item::def(*i).name, "have" => bag.count(*i) as i64 }.to_variant()).collect();
                    let can = bag.count(CLOTH) >= c as u32 && bag.count(LEATHER) >= l as u32 && bag.count(THREAD) > 0;
                    vdict! { "index" => -(i as i64) - 1, "id" => (WEAR0 + i as u16) as i64, "name" => d.name, "n" => 1, "need" => &need, "can" => can, "secs" => 6.0, "skill" => "craft" }.to_variant()
                })
                .collect();
        }
        let need = |v: &[(u16, u16)]| -> VarArray { v.iter().map(|(id, n)| vdict! { "id" => *id as i64, "n" => *n as i64, "name" => item::def(*id).name, "have" => bag.count(*id) as i64 }.to_variant()).collect() };
        let mends = st.mends(bench as u16);
        let mends = mends.iter().filter_map(|(i, slot, want, can)| {
            let s = bag.slots[*slot].as_ref()?;
            let mut d = vdict! { "index" => *i as i64, "id" => s.id as i64, "look" => s.arms().map_or(0, |p| crate::cards::note(&p)), "name" => format!("{}: {}", if bench > 0 { "put right" } else { "oil" }, s.name()).as_str(), "n" => 1, "need" => &need(want), "can" => *can, "secs" => if bench > 0 { 6.0 } else { 3.0 }, "skill" => "metalwork" };
            d.set("done", format!("The {} is the better for it.", s.name()).as_str());
            d.set("item", &stack_dict(s));
            Some(d.to_variant())
        });
        mends
            .chain(st.recipes(bench as u16).into_iter().map(|(i, can)| {
                let r = &RECIPES[i];
                let need: VarArray = r.take.iter().map(|(id, n)| vdict! { "id" => *id as i64, "n" => *n as i64, "name" => item::def(*id).name, "have" => bag.enough(*id) as i64 }.to_variant()).collect();
                vdict! { "index" => i as i64, "id" => r.make.0 as i64, "name" => item::def(r.make.0).name, "n" => r.make.1 as i64, "need" => &need, "can" => can, "secs" => r.secs, "skill" => r.skill.name() }.to_variant()
            }))
            .collect()
    }
    #[func]
    fn make(&self, index: i64) -> bool {
        self.sim.as_ref().is_some_and(|s| {
            let mut st = s.stage.lock();
            if index < 0 { st.sew((-index - 1) as u16) } else { st.make(index as usize) }
        })
    }
    /// What the four squares of the lap would make: a recipe index or -1.
    #[func]
    fn lap(&self, cells: VarArray) -> i64 {
        let g: Vec<Option<Stack>> = cells
            .iter_shared()
            .map(|c| c.try_to::<VarDictionary>().ok().and_then(|d| Some(Stack::new(d.get("id")?.try_to::<i64>().ok()? as u16, d.get("n")?.try_to::<i64>().ok()? as u16))))
            .collect();
        bloom_core::life::stage::Stage::lap(&g).map_or(-1, |i| i as i64)
    }

    // ------------------------------------------------------------- talk and trade

    #[func]
    fn talk_open(&mut self, id: i64, phone: bool) -> VarDictionary {
        let Some(sim) = self.sim.clone() else { return VarDictionary::new() };
        let mut st = sim.stage.lock();
        let id = id as Id;
        let hostile = st.get(id).is_some_and(|a| matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. }));
        let mut r = st.rng.fork("parley");
        // what either of them has on them for the other to see. (Not down a wire)
        let arms = if phone { Default::default() } else { st.carried(id) };
        let mut p = Parley::open_armed(&st.soc, id, hostile, arms, &mut r);
        p.phone = phone;
        let now = st.soc.clock.t;
        if let Some(a) = st.get_mut(id) {
            if !hostile {
                a.react = React::Held { by: PLAYER };
            }
            a.chat = None;
            a.busy_with_you = true;
            a.halt();
        }
        st.me().tie_mut(id, now).known += 0.03;
        st.jot(&mut p);
        drop(st);
        self.play.parley = Some(p);
        self.stage_scene(id, 0.0);
        self.talk_now()
    }
    /// The conversation as it stands.
    #[func]
    pub fn talk_now(&self) -> VarDictionary {
        let (Some(sim), Some(p)) = (&self.sim, &self.play.parley) else { return VarDictionary::new() };
        let st = sim.stage.lock();
        let q = st.soc.p(p.with);
        let t = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, 0.0));
        let ch: VarArray = p.choices(&st.soc).iter().map(|c| vdict! { "ask" => format!("{:?}", c.ask).as_str(), "chip" => p.chip(&st.soc, c), "text" => c.text.as_str(), "skill" => c.check.map_or("", |k| k.0.name()), "odds" => c.check.map_or(-1.0, |k| k.1) }.to_variant()).collect();
        let said: VarArray = p.said.iter().map(|(me, s)| vdict! { "me" => *me, "text" => s.as_str() }.to_variant()).collect();
        vdict! {
            "id" => p.with as i64, "name" => if t.known > 0.05 { q.name() } else { q.stranger(&st.soc.clock).to_string() }.as_str(), "role" => q.role.title(), "said" => &said, "choices" => &ch, "over" => p.over, "waiting" => p.waiting, "phone" => p.phone, "free" => st.brain.up(), "hostile" => p.hostile && !p.calmed,
            "like" => t.like, "trust" => t.trust, "love" => t.love, "fear" => t.fear, "known" => t.known, "mood" => q.mood.top().0,
        }
    }
    #[func]
    fn talk_say(&mut self, n: i64) -> VarDictionary {
        let Some(mut p) = self.play.parley.take() else { return VarDictionary::new() };
        if p.waiting {
            self.play.parley = Some(p);
            return self.talk_now();
        }
        let c = self.stage(|st| p.choices(&st.soc).into_iter().nth(n.max(0) as usize)).flatten();
        self.put(&mut p, c, None);
        self.after(p)
    }
    #[func]
    fn talk_close(&mut self) {
        let Some(p) = self.play.parley.take() else { return };
        let Some(sim) = &self.sim else { return };
        let mut st = sim.stage.lock();
        let follows = st.soc.p(p.with).follows == PLAYER;
        let still = p.hostile && !p.calmed;
        if let Some(a) = st.get_mut(p.with) {
            a.busy_with_you = false;
            a.act = Act::None;
            // (somebody who has taken to their heels meanwhile goes on running)
            a.react = if still { React::Fight { foe: PLAYER, t: 0.01 } } else if a.react.urgent() { a.react } else if follows { React::Follow { who: PLAYER } } else { React::None };
        }
        st.look_back(&p);
        // anything they made up their mind to while it lasted
        if st.soc.p(p.with).plan.first().is_some_and(|s| s.hour < 0.0) && !follows && !still {
            st.set_out(p.with);
        }
    }
    #[func]
    fn wares(&self, id: i64) -> VarDictionary {
        let Some(sim) = &self.sim else { return VarDictionary::new() };
        let mut st = sim.stage.lock();
        let id = id as Id;
        let b = st.wares(id);
        let v = st.open_box(b).slots.clone();
        let theirs: VarArray = v.iter().map(|x| x.as_ref().map_or(Variant::nil(), |x| { let mut d = told(&st, x); let price = st.price(id, x, false); d.set("price", price); d.set("click", st.clicks(x, price, false) as i64); d.to_variant() })).collect();
        let v = st.me().bag.slots.clone();
        let mine: VarArray = v.iter().map(|x| x.as_ref().map_or(Variant::nil(), |x| { let mut d = told(&st, x); let price = st.price(id, x, true); d.set("price", price); d.set("click", st.clicks(x, price, true) as i64); d.to_variant() })).collect();
        let purse = match b { Box_::Lot(t, l) => st.soc.lots.get(&(t, l)).map_or(0.0, |f| f.coins), _ => st.soc.p(id).coins };
        let name = match b { Box_::Lot(t, l) => st.soc.lots.get(&(t, l)).map_or(String::new(), |f| f.name.clone()), _ => st.soc.p(id).name() };
        vdict! { "theirs" => &theirs, "mine" => &mine, "purse" => purse, "coins" => st.soc.p(PLAYER).coins, "name" => name.as_str(), "who" => st.soc.p(id).given.as_str() }
    }
    #[func]
    fn deal(&self, id: i64, slot: i64, n: i64, selling: bool) -> GString {
        let Some(sim) = &self.sim else { return GString::new() };
        match sim.stage.lock().deal(id as Id, slot as usize, n as u16, selling) { Ok(_) => GString::new(), Err(e) => GString::from(&e) }
    }
    /// Why somebody cannot be given what is in that pocket.
    #[func]
    fn not_for(&self, id: i64, slot: i64) -> GString {
        let young = self.sim.as_ref().is_some_and(|s| { let mut st = s.stage.lock(); let item = st.me().bag.slots.get(slot as usize).and_then(|s| s.as_ref()).map(|s| s.id); item.is_some_and(|i| !st.may_have(id as Id, i)) });
        GString::from(if young { bloom_core::life::stage::Stage::TOO_YOUNG } else { "You cannot give that away." })
    }
    #[func]
    fn gift(&self, id: i64, slot: i64) -> GString {
        self.sim.as_ref().and_then(|s| s.stage.lock().gift(id as Id, slot as usize)).map_or(GString::new(), |s| GString::from(&s))
    }
    #[func]
    fn sleep(&mut self, hours: f32) {
        if let Some(s) = &self.sim {
            s.stage.lock().sleep(hours);
        }
    }
    /// So many hours behind bars, for whoever could not pay. Returns where they are let out.
    #[func]
    fn serve(&mut self, hours: f32) -> Vector3 {
        self.stage(|st| st.serve(hours)).map_or(conv::v3(self.play.pos), conv::v3)
    }
    /// How people speak of the player here, and at large.
    #[func]
    fn standing(&self, here: bool) -> VarArray {
        let Some(sim) = &self.sim else { return VarArray::new() };
        let st = sim.stage.lock();
        let t = here.then(|| st.soc.land.town_at(self.play.pos.x as i32, self.play.pos.z as i32).map(|t| t.place)).flatten();
        talk::standing(&st.soc, t).iter().map(|(n, v)| vdict! { "name" => *n, "v" => *v }.to_variant()).collect()
    }
    #[func]
    fn life(&mut self, on: bool) {
        if let Some(s) = &self.sim {
            s.paused.store(!on, Relaxed);
        }
        if let Some(c) = &mut self.cast {
            c.frozen = !on;
        }
    }
    /// Have somebody stop and attend to the player, or let them go again.
    #[func]
    fn hold(&mut self, id: i64, on: bool) {
        let id = id as Id;
        if on {
            self.stage_scene(id, 0.0);
        } else {
            let yaw = self.cast.as_ref().and_then(|c| c.yaw(id));
            if let Some(c) = &mut self.cast {
                c.scene = None;
            }
            self.stage(|st| {
                if let (Some(a), Some(y)) = (st.get_mut(id), yaw) {
                    if !a.anchored {
                        a.yaw = y;
                    }
                }
            });
        }
    }
    #[func]
    fn yaw_of(&self, id: i64) -> f32 {
        self.cast.as_ref().and_then(|c| c.yaw(id as Id)).unwrap_or(0.0)
    }
    /// What could be done to somebody standing within reach.
    #[func]
    fn verbs_for(&self, id: i64) -> PackedStringArray {
        self.stage(|st| {
            let a = Aim::Person { id: id as Id, at: self.play.pos, dist: 1.0, h: 0.5, side: 0.0 };
            st.verbs(&a).iter().map(|v| GString::from(v.text())).collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .into()
    }
    #[func]
    fn do_to(&mut self, id: i64, what: GString) -> VarDictionary {
        let w = what.to_string();
        let t = self.stage(|st| {
            let a = Aim::Person { id: id as Id, at: self.play.pos, dist: 1.0, h: 0.5, side: 0.0 };
            st.verbs(&a).into_iter().find(|v| v.text() == w).map(|v| st.enact(v, &a))
        });
        self.play.act = match w.as_str() { "Shove" => Some((Act::Push, 0.4)), "Tend wounds" | "Stop the leaks" => Some((Act::Sew, 1.6)), _ => Some((Act::PickUp, 0.5)) };
        t.flatten().map_or_else(VarDictionary::new, |t| self.then(t))
    }
    #[func]
    fn carries(&self, name: GString) -> bool {
        item::by_name(&name.to_string()).is_some_and(|i| self.stage(|st| st.soc.p(PLAYER).bag.count(i) > 0).unwrap_or(false))
    }
}

const fn st_of(i: block::Id, m: u16) -> State {
    block::st(i, m)
}
