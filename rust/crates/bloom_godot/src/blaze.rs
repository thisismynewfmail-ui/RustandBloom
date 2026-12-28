//! What weapons throw about: sparks, splinters, spent cases, smoke and flame, current that jumps, things on their way,
//! and what is left on walls.
//!
//! Everything is a handful of numbers in a pool of a fixed size, and a place in one of a few MultiMeshes: a shot makes
//! nothing and frees nothing. The script (`godot/scripts/blaze.gd`) knows what a shot or a blow of each kind is mixed
//! from. It says so once, at the start ([`BloomBlaze::learn`]), and after that only which mixture, where, and which
//! way. What becomes of each grain from then on is worked out here once a frame: the wind has its share, things fall,
//! come off blocks and lie there. Looks at the blocks are counted, and when there are none left for this frame a grain
//! waits for the next.
//!
//! All of it is square. Grains are cubes, flashes are plates with a picture of a few squares each, and current goes
//! along and aside, never aslant.

use crate::cast::{self, Cast};
use crate::conv;
use crate::play::ARM_LENS;
use crate::rig::NpcRig;
use crate::world::BloomWorld;
use bloom_arms::kit::Bone;
use bloom_arms::Piece;
use bloom_core::anim::links::Round;
use bloom_core::anim::reel::{Reel, Woe};
use bloom_core::body::skeleton::B;
use bloom_core::life::item::How;
use bloom_core::life::med::Part;
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::space;
use bloom_core::rng::Rng;
use bloom_core::world::block::{self, boxes, f, fast, Kind};
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::tex;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, BoxMesh, Mesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, OmniLight3D, QuadMesh, RenderingServer, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

// How many of each there are at most.
const GRAINS: usize = 1400;
const CASES: usize = 300;
const PLATES: usize = 420;
const PUFFS: usize = 800;
const LINKS: usize = 1800;
const SCARS: usize = 700;
const SHAFTS: usize = 120;
const LAMPS: usize = 8;
/// Magazines, cells and drums lying about.
const MAGS: usize = 10;
/// How often in one frame a grain may ask what it has run into.
const LOOKS: i32 = 320;
/// Added to the last number of an instance: drawn in front of everything, as one's own hands are (`inset` in
/// `arms.gdshader`), because it belongs to what is in them.
const NEAR: f32 = 64.0;
/// Corners in one bolt of current.
const JOINTS: usize = 30;
/// Nobody has looked yet how light it is there.
const UNLIT: u32 = u32::MAX;

// ------------------------------------------------------------- what there is

/// What a grain is, and so how it flies and lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Stuff { Spark, Ember, Chip, Case, Hull, Shard, Drop, Flake }
struct Habit {
    /// metres a second a second
    fall: f32,
    drag: f32,
    /// how much of its speed it has after it has come off something, and after it has slid along it
    keep: f32,
    rub: f32,
    /// how much of the wind it takes
    sail: f32,
    /// seconds of its way that it is drawn out over
    drawn: f32,
    turns: f32,
    clings: bool,
}
impl Stuff {
    fn named(s: &str) -> Option<Stuff> {
        Some(match s { "spark" => Stuff::Spark, "ember" => Stuff::Ember, "chip" => Stuff::Chip, "case" => Stuff::Case, "hull" => Stuff::Hull, "shard" => Stuff::Shard, "drop" => Stuff::Drop, "flake" => Stuff::Flake, _ => return None })
    }
    const fn habit(self) -> Habit {
        match self {
            Stuff::Spark => Habit { fall: 12.0, drag: 1.1, keep: 0.40, rub: 0.72, sail: 0.05, drawn: 0.018, turns: 0.0, clings: false },
            Stuff::Ember => Habit { fall: -0.7, drag: 2.4, keep: 0.10, rub: 0.40, sail: 0.7, drawn: 0.0, turns: 4.0, clings: false },
            Stuff::Chip => Habit { fall: 15.0, drag: 0.5, keep: 0.28, rub: 0.55, sail: 0.0, drawn: 0.0, turns: 15.0, clings: false },
            Stuff::Case => Habit { fall: 13.0, drag: 0.1, keep: 0.42, rub: 0.62, sail: 0.0, drawn: 0.0, turns: 22.0, clings: false },
            Stuff::Hull => Habit { fall: 12.0, drag: 0.3, keep: 0.26, rub: 0.55, sail: 0.0, drawn: 0.0, turns: 15.0, clings: false },
            Stuff::Shard => Habit { fall: 14.0, drag: 0.3, keep: 0.22, rub: 0.50, sail: 0.0, drawn: 0.0, turns: 11.0, clings: false },
            Stuff::Drop => Habit { fall: 14.0, drag: 0.4, keep: 0.0, rub: 0.0, sail: 0.05, drawn: 0.014, turns: 0.0, clings: true },
            Stuff::Flake => Habit { fall: 1.5, drag: 3.2, keep: 0.0, rub: 0.0, sail: 1.0, drawn: 0.0, turns: 5.0, clings: true },
        }
    }
}

/// A small hard thing.
#[derive(Clone, Copy)]
struct Grain {
    stuff: Stuff,
    at: Vec3,
    vel: Vec3,
    q: Quat,
    spin: Vec3,
    size: Vec3,
    hue: [f32; 3],
    glow: f32,
    age: f32,
    life: f32,
    fall: f32,
    drag: f32,
    sail: f32,
    seed: f32,
    lit: u32,
    near: bool,
    hits: u8,
    rest: bool,
}

/// A breath of something, or a tongue of flame before it is smoke.
#[derive(Clone, Copy)]
struct Puff {
    at: Vec3,
    vel: Vec3,
    size: [f32; 2],
    hue: [f32; 3],
    thick: f32,
    heat: f32,
    age: f32,
    life: f32,
    drag: f32,
    rise: f32,
    sail: f32,
    spin: f32,
    seed: f32,
    lit: u32,
    near: bool,
}

/// The pictures on plates, by their place here; `plate.gdshader` draws them.
const PICTURES: [&str; 16] = ["star", "tongue", "ring", "petal", "sun", "cross", "glyph", "bow", "crystal", "flame", "splat", "wave", "slab", "slash", "smoke", "dark"];
/// How a plate stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    /// broad side to whoever looks
    Eye,
    /// across the way things are going
    Across,
    /// lying along its own way, broad side to whoever looks
    Along,
    /// flat on the ground
    Down,
}
#[derive(Clone, Copy)]
struct Plate {
    picture: u8,
    face: Face,
    at: Vec3,
    vel: Vec3,
    way: Vec3,
    /// along and across
    size: Vec2,
    grow: f32,
    turn: f32,
    spin: f32,
    drag: f32,
    hue: [f32; 3],
    glow: f32,
    age: f32,
    life: f32,
    seed: f32,
    near: bool,
    tie: Tie,
    /// where that was when it was thrown, in case it is not there any more
    home: Vec3,
}

/// What something hangs on, when that moves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tie {
    Loose,
    /// the end of somebody's weapon
    End(Id),
    /// between the points of it: whose, and which pair
    Prongs(Id, u8),
}

/// One bolt of current: how far along, how far aside and how far up each corner of it is.
#[derive(Clone, Copy)]
struct Bolt {
    tie: Tie,
    a: Vec3,
    b: Vec3,
    j: [Vec3; JOINTS],
    n: u8,
    wide: f32,
    hue: [f32; 3],
    bright: f32,
    age: f32,
    life: f32,
    near: bool,
}
/// The same over somebody's skin: on which of the rounds of them, how far along that, how far round it, how far off it.
#[derive(Clone, Copy)]
struct Crawl {
    who: Id,
    j: [(u8, f32, f32, f32); JOINTS],
    n: u8,
    wide: f32,
    hue: [f32; 3],
    bright: f32,
    age: f32,
    life: f32,
}
/// Something straight: a bullet's way through the air, a beam.
#[derive(Clone, Copy)]
struct Line {
    tie: Tie,
    /// 1 a dash on its way, 2 all of it at once, 3 with something running along it
    kind: u8,
    a: Vec3,
    b: Vec3,
    wide: f32,
    hue: [f32; 3],
    bright: f32,
    age: f32,
    life: f32,
    run: f32,
    dash: f32,
    seed: f32,
    by: Id,
    near: bool,
}
#[derive(Clone, Copy)]
struct Lamp {
    tie: Tie,
    home: Vec3,
    at: Vec3,
    hue: [f32; 3],
    power: f32,
    range: f32,
    age: f32,
    life: f32,
    /// how unsteadily it burns
    flicker: f32,
}
/// A light somebody would like to have this frame.
struct Glim { at: Vec3, hue: [f32; 3], power: f32, range: f32 }

/// The pictures on walls, by their place here; `scar.gdshader` draws them.
const LEFT: [&str; 16] = ["hole", "pit", "dent", "star", "crater", "scorch", "frost", "acid", "cut", "burns", "seared", "crack", "lash", "rings", "stain", "soak"];
/// One face of one block's share of something left on a wall.
#[derive(Clone, Copy)]
struct Scar {
    /// the middle of this piece, and half of it to either side
    at: Vec3,
    u: Vec3,
    v: Vec3,
    /// where the middle of the whole is from there, and how far that goes
    off: [f32; 2],
    size: f32,
    kind: u8,
    hue: [f32; 3],
    born: f32,
    life: f32,
    seed: f32,
    lit: u32,
    cell: (i32, i32, i32),
    on: u16,
    live: bool,
}

/// What something on its way looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look { Arrow, Quarrel, Bomb, Ball, Shard, Glob, None }
#[derive(Clone, Copy)]
struct Flight {
    id: u32,
    by: Id,
    look: Look,
    at: Vec3,
    vel: Vec3,
    fall: f32,
    hue: [f32; 3],
    size: f32,
    age: f32,
    life: f32,
    /// from where it is reckoned to be to where it was seen to come out: soon nothing
    aside: Vec3,
    trail: Option<u16>,
    every: f32,
    owed: f32,
    seed: f32,
    /// it has run into something, and the word on that is on its way
    held: f32,
    lit: u32,
}
/// An arrow that has got there.
#[derive(Clone, Copy)]
struct Stuck { who: Id, bone: B, local: Affine3A, q: Quat, at: Vec3, look: Look, hue: [f32; 3], age: f32, life: f32, lit: u32, shake: f32, cell: (i32, i32, i32) }

/// Something that goes on being thrown out for a while.
#[derive(Clone, Copy)]
struct Chore {
    mix: u16,
    who: Id,
    place: Place,
    at: Vec3,
    way: Vec3,
    hue: [f32; 3],
    on: [f32; 3],
    k: f32,
    rate: f32,
    age: f32,
    life: f32,
    owed: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Here,
    End,
    /// so far along one of the rounds of somebody, on this side of it
    Limb(u8, f32, f32),
}
/// Current between several, one after another, or over one.
#[derive(Clone, Copy)]
struct Surge {
    who: Id,
    pts: [Vec3; 6],
    n: u8,
    /// over somebody: from which round of them it spreads
    limb: u8,
    hue: [f32; 3],
    k: f32,
    age: f32,
    life: f32,
    owed: f32,
}
/// The magazine itself, fallen out: the same mesh as the weapon, with everything but that folded away.
struct Mag { node: Gd<MeshInstance3D>, skel: Rid, mid: Vec3, half: Vec3, at: Vec3, q: Quat, vel: Vec3, spin: Vec3, age: f32, hits: u8, rest: bool, lit: u32 }

/// The player's own, as they see it.
#[derive(Clone, Default)]
struct Mine { on: bool, end: Vec3, way: Vec3, port: Vec3, prongs: Vec<[Vec3; 2]>, charge: f32, near: bool, cam: Transform3D, hand: Transform3D, third: bool }

/// A pair of points between which sparks jump, this frame.
#[derive(Clone, Copy)]
struct Gap { who: Id, k: u8, a: Vec3, b: Vec3, charge: f32, hue: [f32; 3], near: bool }

// ------------------------------------------------------------- mixtures

/// Whose colour a grain has: the weapon's own, so far toward white; one of its own; that of the block.
#[derive(Clone, Copy, Debug)]
enum Tint { Own(f32), Set([f32; 3]), Block(f32) }
#[derive(Clone, Copy, Debug)]
enum Sort { Grain(Stuff), Plate(u8), Puff, Lamp }
/// One ingredient. Two numbers are from .. to.
#[derive(Clone, Copy, Debug)]
struct Item {
    sort: Sort,
    n: f32,
    size: [f32; 2],
    shape: Vec3,
    grow: f32,
    speed: [f32; 2],
    /// degrees away from the way it is thrown, and whether they are spread evenly round it
    lean: [f32; 2],
    even: bool,
    /// metres ahead of the point it is thrown from, and to all sides of it
    off: [f32; 2],
    wide: f32,
    life: [f32; 2],
    late: [f32; 2],
    tint: Tint,
    /// lighter and darker than that by so much
    shade: f32,
    glow: f32,
    heat: f32,
    thick: f32,
    fall: Option<f32>,
    drag: Option<f32>,
    sail: Option<f32>,
    rise: f32,
    face: Face,
    spin: f32,
    /// goes with the end of the weapon it came out of
    tied: bool,
    range: f32,
    /// what more force does: how many, how large, how fast
    more: [f32; 3],
}

fn lin(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b].map(|v| v.max(0.0).powf(2.2))
}
fn hex(h: u32) -> [f32; 3] {
    lin(Color::from_rgba8((h >> 16) as u8, (h >> 8) as u8, h as u8, 255))
}
/// The same colour with less white in it: what is pale and shines is white in the end.
fn deep(c: [f32; 3]) -> [f32; 3] {
    let most = c[0].max(c[1]).max(c[2]).max(1e-3);
    c.map(|v| v * v / most)
}
/// The colour of what jumps between the prongs of one: that of what it is loaded with, or that of current.
fn crackles(p: &Piece) -> [f32; 3] {
    if p.load == bloom_arms::Load::Plain { hex([0x8FD0FF, 0xA4BCFF, 0x90E8FF][(p.seed >> 5) as usize % 3]) } else { hex(p.facts().hue) }
}

impl Item {
    fn read(d: &VarDictionary) -> Option<Item> {
        let num = |k: &str| d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).map(|v| v as f32);
        let two = |k: &str, e: [f32; 2]| match d.get(k).and_then(|v| v.try_to::<VarArray>().ok()) {
            Some(a) if a.len() == 2 => [0, 1].map(|i| a.at(i).try_to::<f64>().ok().or_else(|| a.at(i).try_to::<i64>().ok().map(|i| i as f64)).unwrap_or(0.0) as f32),
            _ => num(k).map_or(e, |v| [v, v]),
        };
        let three = |k: &str, e: Vec3| match d.get(k) {
            Some(v) => v.try_to::<Vector3>().map(conv::g3).unwrap_or(e),
            None => e,
        };
        let name = d.get("of").map(|v| v.to_string()).unwrap_or_default();
        let sort = if let Some(s) = Stuff::named(&name) { Sort::Grain(s) } else if let Some(i) = PICTURES.iter().position(|p| *p == name) { Sort::Plate(i as u8) } else if name == "puff" { Sort::Puff } else if name == "lamp" { Sort::Lamp } else { return None };
        let tint = match d.get("hue") {
            Some(v) => match v.try_to::<Color>() {
                Ok(c) => Tint::Set(lin(c)),
                Err(_) if v.to_string() == "block" => Tint::Block(num("pale").unwrap_or(0.0)),
                Err(_) => Tint::Own(num("pale").unwrap_or(0.0)),
            },
            None => Tint::Own(num("pale").unwrap_or(0.0)),
        };
        let face = match d.get("face").map(|v| v.to_string()).unwrap_or_default().as_str() { "across" => Face::Across, "along" => Face::Along, "down" => Face::Down, _ => Face::Eye };
        Some(Item {
            sort,
            n: num("n").unwrap_or(1.0),
            size: two("size", [0.02, 0.02]),
            shape: three("shape", Vec3::ONE),
            grow: num("grow").unwrap_or(1.0),
            speed: two("speed", [0.0, 0.0]),
            lean: two("lean", [0.0, 0.0]),
            even: num("even").unwrap_or(0.0) > 0.5,
            off: two("off", [0.0, 0.0]),
            wide: num("wide").unwrap_or(0.0),
            life: two("life", [0.5, 0.5]),
            late: two("late", [0.0, 0.0]),
            tint,
            shade: num("shade").unwrap_or(0.12),
            glow: num("glow").unwrap_or(0.0),
            heat: num("heat").unwrap_or(0.0),
            thick: num("thick").unwrap_or(0.5),
            fall: num("fall"),
            drag: num("drag"),
            sail: num("sail"),
            rise: num("rise").unwrap_or(0.0),
            face,
            spin: num("spin").unwrap_or(0.0),
            tied: num("tied").unwrap_or(0.0) > 0.5,
            range: num("range").unwrap_or(6.0),
            more: { let m = three("more", Vec3::new(1.0, 0.4, 0.3)); [m.x, m.y, m.z] },
        })
    }
}

// ------------------------------------------------------------- what is in the way

/// The blocks, or in the studio a few boxes.
struct Ground<'a> {
    r: Option<Reader<'a>>,
    boxes: &'a [[f32; 6]],
    looks: i32,
    bs: Vec<[f32; 6]>,
    /// water counts as ground
    wade: bool,
}
struct Met { at: Vec3, normal: Vec3, on: u16 }

fn cell(p: Vec3) -> (i32, i32, i32) {
    (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)
}
/// Nothing that a spark or a cartridge would come off.
fn airy(k: Kind) -> bool {
    matches!(k, Kind::Air | Kind::Plant | Kind::Crop | Kind::Liquid | Kind::Torch | Kind::Vine | Kind::Flat | Kind::Rail | Kind::Lantern | Kind::Chain | Kind::Ladder)
}

impl Ground<'_> {
    /// Might there be something here?
    fn thick(&mut self, p: Vec3) -> bool {
        match &mut self.r {
            Some(r) => { let c = cell(p); !airy(fast()[block::id(r.get(c.0, c.1, c.2)) as usize].kind) }
            None => self.boxes.iter().any(|b| p.x > b[0] && p.x < b[3] && p.y > b[1] && p.y < b[4] && p.z > b[2] && p.z < b[5]),
        }
    }
    fn wet(&mut self, p: Vec3) -> bool {
        let c = cell(p);
        self.r.as_mut().is_some_and(|r| fast()[block::id(r.get(c.0, c.1, c.2)) as usize].kind == Kind::Liquid)
    }
    /// What is first met between two points not far from one another.
    fn meet(&mut self, from: Vec3, to: Vec3) -> Option<Met> {
        self.looks -= 1;
        let d = to - from;
        let most = d.length();
        let dir = d / most.max(1e-6);
        let inv = dir.map(|v| if v.abs() < 1e-8 { 1e8 } else { 1.0 / v });
        let mut best: Option<(f32, Vec3, u16)> = None;
        let mut try_box = |lo: Vec3, hi: Vec3, on: u16| {
            if let Some((t, n)) = space::ray_box(from, inv, lo, hi) {
                if t <= most && best.is_none_or(|b| t < b.0) {
                    best = Some((t, n, on));
                }
            }
        };
        match &mut self.r {
            None => for b in self.boxes {
                try_box(Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]), block::STONE);
            },
            Some(r) => {
                let (a, b) = (from.min(to).floor().as_ivec3(), from.max(to).floor().as_ivec3());
                for y in a.y..=b.y {
                    for z in a.z..=b.z {
                        for x in a.x..=b.x {
                            let s = r.get(x, y, z);
                            let o = Vec3::new(x as f32, y as f32, z as f32);
                            let k = fast()[block::id(s) as usize].kind;
                            if self.wade && k == Kind::Liquid {
                                try_box(o, o + Vec3::new(1.0, 0.9, 1.0), block::id(s));
                            }
                            if airy(k) {
                                continue;
                            }
                            let l = space::links(s, r, x, y, z);
                            boxes(s, l, &mut self.bs);
                            for q in &self.bs {
                                try_box(o + Vec3::new(q[0], q[1], q[2]), o + Vec3::new(q[3], q[4], q[5]), block::id(s));
                            }
                        }
                    }
                }
            }
        }
        best.map(|(t, normal, on)| Met { at: from + dir * t, normal, on })
    }
    /// Sky, red, green, blue: four bits each.
    fn light(&mut self, p: Vec3) -> u32 {
        let c = cell(p);
        self.r.as_mut().map_or(0xF000, |r| r.light(c.0, c.1, c.2) as u32)
    }
}

// ------------------------------------------------------------- handing it over

/// Numbers to an instance: where it is, its colour, and four of its own.
const WIDE: usize = 20;
struct Flock { node: Gd<MultiMeshInstance3D>, mesh: Gd<MultiMesh>, buf: PackedFloat32Array, shown: usize }
struct Pen<'a> { s: &'a mut [f32], n: usize }
impl Pen<'_> {
    #[inline]
    fn put(&mut self, x: Vec3, y: Vec3, z: Vec3, at: Vec3, c: [f32; 4], d: [f32; 4]) {
        let i = self.n * WIDE;
        if let Some(q) = self.s.get_mut(i..i + WIDE) {
            q.copy_from_slice(&[x.x, y.x, z.x, at.x, x.y, y.y, z.y, at.y, x.z, y.z, z.z, at.z, c[0], c[1], c[2], c[3], d[0], d[1], d[2], d[3]]);
            self.n += 1;
        }
    }
}
fn everywhere() -> Aabb {
    Aabb { position: Vector3::new(-1e5, -1e3, -1e5), size: Vector3::new(2e5, 3e3, 2e5) }
}
impl Flock {
    fn new(on: &mut Gd<Node3D>, shape: &Gd<Mesh>, mat: &Gd<ShaderMaterial>, most: usize) -> Flock {
        let mut mesh = MultiMesh::new_gd();
        mesh.set_transform_format(TransformFormat::TRANSFORM_3D);
        mesh.set_use_colors(true);
        mesh.set_use_custom_data(true);
        mesh.set_mesh(shape);
        mesh.set_instance_count(most as i32);
        mesh.set_visible_instance_count(0);
        // (or the engine goes through all of them every time to see how far they reach)
        mesh.set_custom_aabb(everywhere());
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&mesh);
        node.set_material_override(mat);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        node.set_custom_aabb(everywhere());
        node.set_visible(false);
        on.add_child(&node);
        let mut buf = PackedFloat32Array::new();
        buf.resize(most * WIDE);
        Flock { node, mesh, buf, shown: 0 }
    }
    fn fill(&mut self, f: impl FnOnce(&mut Pen)) {
        let mut p = Pen { s: self.buf.as_mut_slice(), n: 0 };
        f(&mut p);
        let n = p.n;
        if n > 0 {
            self.mesh.set_buffer(&self.buf);
        }
        if n != self.shown {
            self.mesh.set_visible_instance_count(n as i32);
            if (n == 0) != (self.shown == 0) {
                self.node.set_visible(n > 0);
            }
            self.shown = n;
        }
    }
}

/// A mesh from its corners. `uv` is whatever the shader wants to know of each.
fn shape(pos: Vec<Vec3>, nrm: Vec<Vec3>, uv: Vec<Vec2>, col: Vec<[f32; 3]>, idx: Vec<i32>) -> Gd<Mesh> {
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let v3 = |v: Vec<Vec3>| PackedVector3Array::from(v.into_iter().map(conv::v3).collect::<Vec<_>>());
    a.set(ArrayType::VERTEX.ord() as usize, &v3(pos).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &v3(nrm).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv.into_iter().map(|v| Vector2::new(v.x, v.y)).collect::<Vec<_>>()).to_variant());
    a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(col.into_iter().map(|c| Color::from_rgba(c[0], c[1], c[2], 1.0)).collect::<Vec<_>>()).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(idx).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    m.upcast()
}
/// Boxes, each in its own colour, as one mesh.
fn carpentry(v: &[(Vec3, Vec3, u32)]) -> Gd<Mesh> {
    let (mut p, mut n, mut uv, mut c, mut ix) = (vec![], vec![], vec![], vec![], vec![]);
    for (lo, hi, h) in v {
        for axis in 0..3 {
            for side in [-1.0f32, 1.0] {
                let mut nrm = Vec3::ZERO;
                nrm[axis] = side;
                let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
                let i = p.len() as i32;
                for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                    let mut q = if side < 0.0 { *lo } else { *hi };
                    q[a] = lo[a] + (hi[a] - lo[a]) * x;
                    q[b] = lo[b] + (hi[b] - lo[b]) * y;
                    p.push(q);
                    n.push(nrm);
                    uv.push(Vec2::new(x, y));
                    c.push(hex(*h));
                }
                // (seen from outside they run clockwise)
                ix.extend(if side > 0.0 { [i, i + 2, i + 1, i, i + 3, i + 2] } else { [i, i + 1, i + 2, i, i + 2, i + 3] });
            }
        }
    }
    shape(p, n, uv, c, ix)
}
/// One piece of current: a rod, and a sheet of light through the middle of it that is turned to whoever looks.
fn rod() -> Gd<Mesh> {
    let (mut p, mut uv, mut ix) = (vec![], vec![], vec![]);
    for axis in [1, 2] {
        for side in [-0.5f32, 0.5] {
            let i = p.len() as i32;
            for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                let mut q = Vec3::new(x, 0.0, 0.0);
                q[axis] = side;
                q[3 - axis] = y;
                p.push(q);
                uv.push(Vec2::new(x + 0.5, y + 0.5));
            }
            ix.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        }
    }
    let i = p.len() as i32;
    for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
        p.push(Vec3::new(x, y, 0.0));
        uv.push(Vec2::new(x + 2.5, y + 0.5));
    }
    ix.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    let n = p.len();
    shape(p, vec![Vec3::Z; n], uv, vec![[1.0; 3]; n], ix)
}

struct Nodes {
    grains: Flock,
    plates: Flock,
    puffs: Flock,
    links: Flock,
    scars: Flock,
    arrows: Flock,
    bombs: Flock,
    lamps: Vec<(Gd<OmniLight3D>, bool)>,
    scar_mat: Gd<ShaderMaterial>,
    link_mat: Gd<ShaderMaterial>,
}
impl Nodes {
    fn new(on: &mut Gd<Node3D>) -> Nodes {
        let m = crate::kept::materials("blaze", || ["grit", "plate", "puff", "current", "scar"].map(|n| crate::world::shader(&format!("res://shaders/{n}.gdshader"))).to_vec());
        let mut m = m;
        // what lies on a wall goes under water and smoke, and current over everything
        m[4].set_render_priority(-8);
        m[2].set_render_priority(4);
        m[3].set_render_priority(8);
        let mut cube = BoxMesh::new_gd();
        cube.set_size(Vector3::ONE);
        let cube: Gd<Mesh> = cube.upcast();
        let mut card = QuadMesh::new_gd();
        card.set_size(Vector2::ONE);
        let card: Gd<Mesh> = card.upcast();
        // a shaft as long as one: the point ahead (-z), and three feathers
        let t = 1.0 / 48.0;
        let arrow = carpentry(&[
            (Vec3::new(-0.25 * t, -0.25 * t, -0.40), Vec3::new(0.25 * t, 0.25 * t, 0.34), 0x9C7A4A),
            (Vec3::new(-0.55 * t, -0.25 * t, -0.455), Vec3::new(0.55 * t, 0.25 * t, -0.40), 0x8A8E96),
            (Vec3::new(-0.30 * t, -0.20 * t, -0.485), Vec3::new(0.30 * t, 0.20 * t, -0.455), 0xC2C8D0),
            (Vec3::new(-0.1 * t, 0.25 * t, 0.20), Vec3::new(0.1 * t, 1.5 * t, 0.33), 0xD8D0C0),
            (Vec3::new(0.25 * t, -0.1 * t, 0.20), Vec3::new(1.4 * t, 0.1 * t, 0.33), 0xB04038),
            (Vec3::new(-1.4 * t, -0.1 * t, 0.20), Vec3::new(-0.25 * t, 0.1 * t, 0.33), 0xD8D0C0),
        ]);
        let bomb = carpentry(&[
            (Vec3::new(-1.5 * t, -1.5 * t, -2.6 * t), Vec3::new(1.5 * t, 1.5 * t, 2.2 * t), 0x3C4038),
            (Vec3::new(-1.0 * t, -1.0 * t, -3.6 * t), Vec3::new(1.0 * t, 1.0 * t, -2.6 * t), 0xB08A3A),
            (Vec3::new(-1.6 * t, -1.6 * t, -1.0 * t), Vec3::new(1.6 * t, 1.6 * t, -0.2 * t), 0xA83C2C),
            (Vec3::new(-1.7 * t, -1.7 * t, 2.2 * t), Vec3::new(1.7 * t, 1.7 * t, 3.0 * t), 0x7A6A3C),
        ]);
        let lamps = (0..LAMPS).map(|_| {
            let mut l = OmniLight3D::new_alloc();
            l.set_visible(false);
            l.set_param(Param::SPECULAR, 0.2);
            l.set_param(Param::ATTENUATION, 1.4);
            on.add_child(&l);
            (l, false)
        }).collect();
        Nodes {
            grains: Flock::new(on, &cube, &m[0], GRAINS + CASES + 200),
            arrows: Flock::new(on, &arrow, &m[0], SHAFTS + 24),
            bombs: Flock::new(on, &bomb, &m[0], 24),
            scars: Flock::new(on, &card, &m[4], SCARS),
            plates: Flock::new(on, &card, &m[1], PLATES),
            puffs: Flock::new(on, &cube, &m[2], PUFFS),
            links: Flock::new(on, &rod(), &m[3], LINKS),
            lamps,
            scar_mat: m[4].clone(),
            link_mat: m[3].clone(),
        }
    }
}

// ------------------------------------------------------------- bodies

/// Which of the rounds of somebody (`cast::rounds`) one can go on to from the near and from the far end of each.
const NEXT: [(&[u8], &[u8]); 15] = [
    (&[9], &[2]), (&[13], &[3]), (&[0], &[4, 7]), (&[1], &[5, 11]), (&[2], &[6, 7]), (&[3], &[6, 11]), (&[4, 5], &[]),
    (&[4, 2], &[8]), (&[7], &[]), (&[0], &[10]), (&[9], &[]), (&[5, 3], &[12]), (&[11], &[]), (&[1], &[14]), (&[13], &[]),
];
/// The round a part of the body is, and how far along it.
fn round_of(p: Part, left: bool) -> (u8, f32) {
    let s = left as u8;
    match p {
        Part::Head | Part::EyeR | Part::EyeL => (6, 0.5),
        Part::Neck => (5 - s, 0.95),
        Part::Chest => (5 - s, 0.3),
        Part::Belly => (3 - s, 0.4),
        Part::Hips => (1 - s, 0.3),
        Part::UpArmL => (7, 0.5),
        Part::ForeArmL => (8, 0.4),
        Part::HandL => (8, 0.95),
        Part::ThighL => (9, 0.5),
        Part::ShinL => (10, 0.45),
        Part::FootL => (10, 0.95),
        Part::UpArmR => (11, 0.5),
        Part::ForeArmR => (12, 0.4),
        Part::HandR => (12, 0.95),
        Part::ThighR => (13, 0.5),
        Part::ShinR => (14, 0.45),
        Part::FootR => (14, 0.95),
    }
}
/// Two directions square to this one: with it they make a turn, and not a mirror.
fn square(d: Vec3) -> (Vec3, Vec3) {
    let u = d.cross(if d.y.abs() < 0.94 { Vec3::Y } else { Vec3::X }).normalize_or(Vec3::X);
    (u, d.cross(u))
}
/// A point on the skin of one of them, and which way is out.
fn on_skin(q: &Round, u: f32, turn: f32, lift: f32) -> (Vec3, Vec3) {
    let (x, y) = square((q.b - q.a).normalize_or(Vec3::Y));
    let n = x * turn.cos() + y * turn.sin();
    (q.a + (q.b - q.a) * u + n * (q.r * 1.06 + lift), n)
}
/// Which way round it somebody at `eye` sees.
fn facing(q: &Round, eye: Vec3) -> f32 {
    let (x, y) = square((q.b - q.a).normalize_or(Vec3::Y));
    let d = eye - (q.a + q.b) * 0.5;
    d.dot(y).atan2(d.dot(x))
}

/// Nothing is to go on and off several times a second: somebody has asked for that in the settings.
static CALM: AtomicBool = AtomicBool::new(false);

/// What has been done to somebody, as a colour laid over all of them: `person.gdshader` takes what is above one in it
/// for light, and an amount above one for so much of them in patches.
pub fn wash(w: &Woe, reel: Option<&Reel>) -> Vector4 {
    if let Some(r) = reel.filter(|r| r.t < 0.55) {
        let k = 0.45 + 0.55 * r.force.min(1.0);
        match r.how {
            // on and off, and weaker each time: between two of them one sees what runs over them
            How::Shock if CALM.load(Relaxed) => { let a = k * (1.0 - r.t / 0.5).max(0.0) * 0.40; if a > 0.02 { return Vector4::new(0.62, 0.95, 1.5, a) } }
            How::Shock => {
                const BEATS: [f32; 12] = [0.95, 0.80, 0.0, 0.62, 0.0, 0.0, 0.46, 0.0, 0.0, 0.30, 0.0, 0.16];
                let a = k * BEATS.get((r.t / 0.042) as usize).copied().unwrap_or(0.0);
                if a > 0.02 {
                    return Vector4::new(0.62, 0.95, 2.1, a * 0.80);
                }
            }
            How::Beam | How::Plasma if r.t < 0.18 => return Vector4::new(1.6, 1.0, 0.7, k * (1.0 - r.t / 0.18) * 0.55),
            How::Force | How::Sonic if r.t < 0.14 => return Vector4::new(1.05, 1.05, 1.2, k * (1.0 - r.t / 0.14) * 0.35),
            _ => {}
        }
    }
    // patches, whichever there is most of
    let v = [(w.alight, Vector4::new(0.028, 0.018, 0.014, 0.56)), (w.chill, Vector4::new(0.58, 0.77, 0.95, 0.54)), (w.acid, Vector4::new(0.21, 0.32, 0.035, 0.44))];
    let (a, c) = v.into_iter().fold((0.05, Vector4::ZERO), |b, q| if q.0 > b.0 { q } else { b });
    if c == Vector4::ZERO { return c }
    Vector4::new(c.x, c.y, c.z, 1.0 + (c.w * a.min(1.0).sqrt()).min(0.95))
}

// ------------------------------------------------------------- the thing itself

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomBlaze {
    base: Base<Node3D>,
    nodes: Option<Nodes>,
    mixes: Vec<Vec<Item>>,
    names: FxHashMap<String, u16>,
    grains: Vec<Grain>,
    cases: Vec<Grain>,
    plates: Vec<Plate>,
    puffs: Vec<Puff>,
    order: Vec<(f32, u32)>,
    bolts: Vec<Bolt>,
    crawls: Vec<Crawl>,
    lines: Vec<Line>,
    lamps: Vec<Lamp>,
    glims: Vec<Glim>,
    scars: Vec<Scar>,
    scar_next: usize,
    scar_look: usize,
    scars_new: bool,
    flights: Vec<Flight>,
    stuck: Vec<Stuck>,
    chores: Vec<Chore>,
    surges: Vec<Surge>,
    mags: Vec<Mag>,
    due: Vec<(Id, f32, u8)>,
    mine: Mine,
    gaps: Vec<Gap>,
    given: Vec<Gap>,
    /// whose hum has been running for how long: for the next spark of each pair
    hum: f32,
    /// what fell, where, and how hard, since anybody asked
    heard: Vec<(u8, Vec3, f32, u16)>,
    /// who is on fire or being eaten through, where, and how much of each: that is heard, too
    /// who is on fire, or is being eaten through, or has current in them that will not let go, or a cable that spits
    ill: Vec<(Id, Vec3, [f32; 4])>,
    /// for the studio: people who are not in any world, and walls that are not made of blocks
    guests: Vec<(Id, Gd<NpcRig>, Woe)>,
    walls: Vec<[f32; 6]>,
    clock: f32,
    next: usize,
    #[init(val = Rng::new(0xB1A2E))]
    rng: Rng,
    wind: Vec3,
    rain: f32,
    eye: Vec3,
    /// milliseconds an ordinary frame of this takes, for whoever is counting
    ms: f32,
}

/// Put one more in a pool; when it is full it takes the place of another.
fn add<T>(v: &mut Vec<T>, most: usize, next: &mut usize, q: T) {
    if v.len() < most {
        v.push(q);
    } else {
        *next = (*next + 1) % most;
        v[*next] = q;
    }
}

impl BloomBlaze {
    fn roll(&mut self, a: [f32; 2]) -> f32 {
        if a[0] == a[1] { a[0] } else { self.rng.range(a[0], a[1]) }
    }
    /// How bright something is that wavers by so much, in this frame; for whoever cannot do with that, it does not.
    fn waver(&mut self, by: f32) -> f32 {
        1.0 - by * if CALM.load(Relaxed) { 0.5 } else { self.rng.f32() }
    }

    /// Throw a mixture: from `at` along `way`. `hue` is the weapon's colour and `on` that of the block, `vel` how fast
    /// whatever it comes from is going, `k` how hard.
    #[allow(clippy::too_many_arguments)]
    fn toss(&mut self, no: u16, at: Vec3, way: Vec3, hue: [f32; 3], k: f32, vel: Vec3, tie: Tie, on: [f32; 3], near: bool, late: f32) {
        let Some(m) = self.mixes.get_mut(no as usize).map(std::mem::take) else { return };
        let way = way.normalize_or(Vec3::Y);
        let (u, v) = square(way);
        let phase = self.rng.f32() * TAU;
        // (one's own arms are seen through a longer lens, and so is what comes out of what they hold)
        let lens = if near { ARM_LENS } else { 1.0 };
        for q in &m {
            let by = |i: usize| (1.0 + (k - 1.0) * q.more[i]).max(0.0) * if i == 0 { 1.0 } else { lens };
            // (large ones right before one's eyes would be panes of glass: more of them, and smaller)
            let close = near && matches!(q.sort, Sort::Puff);
            let want = q.n * by(0) * if close { 1.8 } else { 1.0 };
            let n = want as usize + self.rng.chance(want.fract()) as usize;
            for i in 0..n {
                let turn = if q.even { phase + TAU * i as f32 / n as f32 } else { self.rng.f32() * TAU };
                let lean = if q.lean[0] == q.lean[1] { q.lean[0] } else { q.lean[0] + (q.lean[1] - q.lean[0]) * self.rng.f32().sqrt() }.to_radians();
                let dir = way * lean.cos() + (u * turn.cos() + v * turn.sin()) * lean.sin();
                let mut from = at + dir * self.roll(q.off) * lens;
                if q.wide > 0.0 {
                    from += Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)) * q.wide;
                }
                let speed = self.roll(q.speed) * by(2);
                let size = self.roll(q.size) * by(1) * if close { 0.62 } else { 1.0 };
                let life = self.roll(q.life).max(0.01);
                let age = -self.roll(q.late) - late;
                let light = 1.0 + self.rng.range(-q.shade, q.shade);
                let c = match q.tint {
                    Tint::Own(w) => hue.map(|h| h + (1.0 - h) * w),
                    Tint::Set(c) => c,
                    Tint::Block(w) => on.map(|h| h + (1.0 - h) * w),
                }.map(|c| c * light);
                let seed = self.rng.f32();
                match q.sort {
                    Sort::Grain(stuff) => {
                        let h = stuff.habit();
                        let spin = Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)) * h.turns;
                        let q0 = if matches!(stuff, Stuff::Case | Stuff::Hull) { Quat::from_rotation_arc(Vec3::Z, way) } else { Quat::from_euler(glam::EulerRot::XYZ, self.rng.f32() * 6.0, self.rng.f32() * 6.0, 0.0) };
                        let j = |r: &mut Rng| if stuff == Stuff::Chip { r.range(0.55, 1.5) } else { 1.0 };
                        let shape = q.shape * Vec3::new(j(&mut self.rng), j(&mut self.rng), j(&mut self.rng));
                        let g = Grain { stuff, at: from, vel: dir * speed + vel, q: q0, spin, size: shape * size, hue: c, glow: q.glow, age, life, fall: q.fall.unwrap_or(h.fall), drag: q.drag.unwrap_or(h.drag), sail: q.sail.unwrap_or(h.sail), seed, lit: UNLIT, near, hits: 0, rest: false };
                        if matches!(stuff, Stuff::Case | Stuff::Hull) { add(&mut self.cases, CASES, &mut self.next, g) } else { add(&mut self.grains, GRAINS, &mut self.next, g) }
                    }
                    Sort::Plate(picture) => {
                        let size = if near { size * 1.3 } else { size };
                        let tie = if q.tied { tie } else { Tie::Loose };
                        let from = if tie == Tie::Loose { from } else { from - at };
                        let p = Plate { picture, face: q.face, at: from, vel: dir * speed + if q.tied { Vec3::ZERO } else { vel }, way: if q.face == Face::Along { dir } else { way }, size: Vec2::new(q.shape.x, q.shape.y) * size, grow: q.grow, turn: if q.even || q.face == Face::Along { 0.0 } else { turn }, spin: q.spin * self.rng.range(-1.0, 1.0), drag: q.drag.unwrap_or(0.0), hue: c, glow: q.glow, age, life, seed, near, tie, home: at };
                        add(&mut self.plates, PLATES, &mut self.next, p);
                    }
                    Sort::Puff => {
                        let p = Puff { at: from, vel: dir * speed + vel, size: [size, size * q.grow], hue: c, thick: q.thick, heat: q.heat, age, life, drag: q.drag.unwrap_or(2.5), rise: q.rise, sail: q.sail.unwrap_or(0.8), spin: q.spin * self.rng.range(0.4, 1.0) * if seed > 0.5 { 1.0 } else { -1.0 }, seed, lit: UNLIT, near };
                        add(&mut self.puffs, PUFFS, &mut self.next, p);
                    }
                    Sort::Lamp => {
                        let tie = if q.tied { tie } else { Tie::Loose };
                        let l = Lamp { tie, home: at, at: if tie == Tie::Loose { from } else { from - at }, hue: c, power: q.glow * by(1) / lens, range: q.range * (by(1) / lens).min(2.0), age, life, flicker: q.heat };
                        add(&mut self.lamps, 40, &mut self.next, l);
                    }
                }
            }
        }
        self.mixes[no as usize] = m;
    }

    /// The end of somebody's weapon, which way it looks, where cases come out, and whether it is right before one's eyes.
    fn end_of(&self, who: Id, c: Option<&Cast>) -> Option<(Vec3, Vec3, Vec3, bool)> {
        if who == PLAYER {
            return self.mine.on.then_some((self.mine.end, self.mine.way, self.mine.port, self.mine.near));
        }
        if let Some((_, r, _)) = self.guests.iter().find(|g| g.0 == who) {
            let (t, r) = (r.get_global_transform(), r.bind());
            let a = &r.arm;
            a.piece()?;
            return Some((conv::g3(t * conv::v3(a.muzzle)), conv::g3(t.basis * conv::v3(a.way)).normalize_or(Vec3::NEG_Z), conv::g3(t * conv::v3(a.eject)), false));
        }
        c?.muzzle(who).map(|m| (m.0, m.1, m.2, false))
    }
    /// The solid parts of somebody.
    fn rounds(&self, who: Id, w: Option<&BloomWorld>) -> Vec<Round> {
        if let Some((_, r, _)) = self.guests.iter().find(|g| g.0 == who) {
            let t = r.get_global_transform();
            let r = r.bind();
            return r.anim.as_ref().map_or(vec![], |a| cast::rounds(a, conv::g3(t.origin), t.basis.get_euler().y, Vec3::ZERO));
        }
        let Some(w) = w else { return vec![] };
        if who == PLAYER {
            return w.play.rounds(self.mine.cam, self.mine.hand, self.mine.third);
        }
        let v = w.cast.as_ref().map_or(vec![], |c| c.limbs(who));
        // (animals and machines have no limbs that anybody has counted: one barrel, lying down)
        if v.is_empty() { w.herd.barrel(who).into_iter().collect() } else { v }
    }

    // ------------------------------------------------------------- current

    /// One bolt from here to there. `rough`: how far it strays, as a share of its length.
    #[allow(clippy::too_many_arguments)]
    fn strike(&mut self, tie: Tie, a: Vec3, b: Vec3, hue: [f32; 3], wide: f32, bright: f32, rough: f32, life: f32, near: bool) {
        let far = (b - a).length();
        if far < 1e-3 {
            return;
        }
        // along, then aside, then along again: it wanders off by a little each time, and has to be back at the end
        let steps = (5.0 + far * 2.4).min(far / (wide * 2.2)).clamp(2.0, (JOINTS / 2 - 1) as f32) as usize;
        let mut j = [Vec3::ZERO; JOINTS];
        let (mut n, mut s, mut o) = (1, 0.0f32, Vec2::ZERO);
        let grid = wide * 0.75;
        for i in 0..steps {
            s = if i + 1 == steps { 1.0 } else { ((i as f32 + self.rng.range(0.55, 1.45)) / steps as f32).clamp(s, 1.0) };
            j[n] = Vec3::new(s, o.x, o.y);
            n += 1;
            if i + 1 == steps {
                break;
            }
            let room = (s * (1.0 - s) * 4.0).sqrt() * rough * far;
            let hop = self.rng.range(-1.0, 1.0) * rough * far * if steps > 5 { 0.75 } else { 1.0 };
            let next = if self.rng.chance(0.5) { Vec2::new((o.x + hop).clamp(-room, room), o.y) } else { Vec2::new(o.x, (o.y + hop).clamp(-room, room)) };
            o = (next / grid).round() * grid;
            j[n] = Vec3::new(s, o.x, o.y);
            n += 1;
        }
        if o != Vec2::ZERO && n < JOINTS {
            j[n] = Vec3::new(1.0, 0.0, 0.0);
            n += 1;
        }
        let q = Bolt { tie, a, b, j, n: n as u8, wide, hue, bright, age: 0.0, life, near };
        add(&mut self.bolts, 90, &mut self.next, q);
    }

    /// Over the skin of somebody, from one of the rounds of them on.
    fn creep(&mut self, who: Id, v: &[Round], from: u8, u: f32, hue: [f32; 3], wide: f32, bright: f32, life: f32) {
        let has = |i: u8| v.get(i as usize).is_some_and(|q| q.r > 0.0);
        if !has(from) {
            return;
        }
        let (mut at, mut u, mut on) = (from, u.clamp(0.02, 0.98), if self.rng.chance(0.5) { 1.0f32 } else { -1.0 });
        // (what goes on behind them nobody sees)
        let mut turn = facing(&v[at as usize], self.eye) + self.rng.range(-1.3, 1.3);
        let mut j = [(0u8, 0.0f32, 0.0f32, 0.0f32); JOINTS];
        let n = self.rng.int(5, 11) as usize;
        for (i, k) in j.iter_mut().enumerate().take(n) {
            *k = (at, u, turn, if i == 0 || i + 1 == n { 0.0 } else { self.rng.range(0.0, 0.035) });
            let q = v[at as usize];
            if i % 2 == 1 {
                turn += self.rng.range(-0.9, 0.9);
                continue;
            }
            u += on * self.rng.range(0.035, 0.11) / (q.b - q.a).length().max(0.05);
            if !(0.0..=1.0).contains(&u) {
                let on_to = NEXT.get(at as usize).map_or(&[][..], |e| if u > 1.0 { e.1 } else { e.0 });
                let to = on_to.get(self.rng.below(on_to.len().max(1))).copied().filter(|t| has(*t));
                match to {
                    Some(t) => {
                        // out of the near end of one one comes in at whichever end of the next is closer
                        let (p, r) = (if u > 1.0 { q.b } else { q.a }, v[t as usize]);
                        let head = (r.a - p).length_squared() < (r.b - p).length_squared();
                        (at, u, on) = (t, if head { 0.04 } else { 0.96 }, if head { 1.0 } else { -1.0 });
                        turn = facing(&r, self.eye) + self.rng.range(-1.2, 1.2);
                    }
                    None => (u, on) = (u.clamp(0.02, 0.98), -on),
                }
            }
        }
        let q = Crawl { who, j, n: n as u8, wide, hue, bright, age: 0.0, life };
        add(&mut self.crawls, 90, &mut self.next, q);
    }

    /// Between prongs, from one to the next, over whoever has been touched: everything that crackles.
    fn crackle(&mut self, dt: f32, w: Option<&BloomWorld>, g: &mut Ground) {
        self.hum += dt;
        let gaps = std::mem::take(&mut self.gaps);
        for q in &gaps {
            let far = (q.b - q.a).length();
            let away = (q.a - self.eye).length();
            if far < 0.004 || away > 45.0 {
                continue;
            }
            let c = q.charge.clamp(0.0, 1.2);
            // (thin enough for the gap to be one, and not so thin that from across the street there is nothing)
            let wide = (0.0026 + 0.0022 * c).min(far * 0.055) * if q.near { 1.0 } else { 1.0 + away * 0.20 };
            // more and more at a time, until it does not stop at all
            if self.rng.chance((3.0 + 34.0 * c * c + 8.0 * c) * dt) {
                let life = self.rng.range(0.045, 0.10);
                self.strike(Tie::Prongs(q.who, q.k), q.a, q.b, q.hue, wide, 1.2 + 0.9 * c, 0.20 + 0.18 * c, life, q.near);
            }
            // out to one side and back into nothing
            if self.rng.chance((1.0 + 15.0 * c * c) * dt) {
                let (d, at) = ((q.b - q.a) / far, if self.rng.chance(0.5) { q.a } else { q.b });
                let (x, y) = square(d);
                let t = self.rng.f32() * TAU;
                let out = (x * t.cos() + y * t.sin()) * far * self.rng.range(0.4, 0.8 + 0.7 * c) + d * far * self.rng.range(-0.5, 0.5);
                let life = self.rng.range(0.03, 0.06);
                self.strike(Tie::Loose, at, at + out, q.hue, wide * 0.7, 1.0 + 0.6 * c, 0.25, life, q.near);
            }
            if self.rng.chance((0.4 + 7.0 * c * c) * dt) {
                if let Some(m) = self.names.get("prong").copied() {
                    let at = q.a.lerp(q.b, self.rng.f32());
                    self.toss(m, at, Vec3::Y, q.hue, 0.6 + c, Vec3::ZERO, Tie::Loose, [1.0; 3], q.near, 0.0);
                }
            }
            let f = self.waver(0.55);
            self.glims.push(Glim { at: (q.a + q.b) * 0.5 + Vec3::Y * 0.05, hue: q.hue, power: (0.10 + 1.1 * c * c) * f, range: 2.0 + 3.0 * c });
        }
        self.gaps = gaps;
        // ---- from one to the next
        let mut v = std::mem::take(&mut self.surges);
        for q in &mut v {
            q.age += dt;
            q.owed += dt * if q.n == 0 { 16.0 + 58.0 * q.k } else { 34.0 };
            let left = (1.0 - q.age / q.life).max(0.0);
            if q.n > 0 {
                while q.owed >= 1.0 {
                    q.owed -= 1.0;
                    for i in 0..q.n as usize - 1 {
                        let (a, b) = (q.pts[i], q.pts[i + 1]);
                        let tie = if i == 0 && q.who != 0 { Tie::End(q.who) } else { Tie::Loose };
                        let far = (b - a).length();
                        let life = self.rng.range(0.05, 0.10);
                        let wide = 0.010 + 0.012 * q.k * self.rng.f32();
                        self.strike(tie, a, b, q.hue, wide, 1.5 + 1.5 * left, (0.30 / far.max(0.6)).clamp(0.06, 0.16), life, false);
                        if far > 0.8 && self.rng.chance(0.55) {
                            // a branch that comes to nothing
                            let s = a.lerp(b, self.rng.range(0.2, 0.8));
                            let d = Vec3::new(self.rng.gauss(), self.rng.gauss() * 0.6, self.rng.gauss()) * far * 0.10 + (b - a) * 0.12;
                            self.strike(Tie::Loose, s, s + d, q.hue, wide * 0.6, 1.2, 0.2, life, false);
                        }
                    }
                }
                let mid = (q.pts[0] + q.pts[1]) * 0.5;
                let f = self.waver(0.5);
                self.glims.push(Glim { at: mid, hue: q.hue, power: 1.8 * left * f, range: 7.0 });
                continue;
            }
            // over somebody, thinning out as it goes: first where they were touched, and then everywhere
            let rounds = self.rounds(q.who, w);
            let Some(r) = rounds.get(q.limb as usize).or(rounds.first()).copied() else { continue };
            let k = q.k * left.powf(0.7);
            while q.owed >= 1.0 {
                q.owed -= 1.0 / (0.15 + 0.85 * left);
                let spread = (q.age * 3.0).min(0.8);
                let limb = if self.rng.chance(spread) { self.rng.below(rounds.len().min(15)) as u8 } else { q.limb.min(rounds.len() as u8 - 1) };
                let u = self.rng.f32();
                let life = self.rng.range(0.05, 0.13);
                let away = 1.0 + (r.a - self.eye).length() * 0.045;
                let wide = (0.0045 + 0.0055 * k * self.rng.f32()) * away;
                self.creep(q.who, &rounds, limb, u, q.hue, wide, 1.2 + 1.4 * k, life);
                // and off them into the ground
                if k > 0.35 && self.rng.chance(0.10) {
                    let foot = rounds.get(if self.rng.chance(0.5) { 10 } else { 14 }).copied().unwrap_or(r);
                    let to = foot.b + Vec3::new(self.rng.range(-0.5, 0.5), -foot.r - 0.3, self.rng.range(-0.5, 0.5));
                    if let Some(m) = g.meet(foot.b, to) {
                        self.strike(Tie::Loose, foot.b, m.at, q.hue, 0.007, 1.5, 0.2, 0.07, false);
                    }
                }
            }
            let f = self.waver(0.75);
            self.glims.push(Glim { at: (r.a + r.b) * 0.5 + (self.eye - r.a).normalize_or_zero() * 0.7 + Vec3::Y * 0.2, hue: q.hue, power: 0.75 * k * f, range: 4.5 });
        }
        v.retain(|q| q.age < q.life);
        self.surges = v;
    }

    /// Along the top of the ground: a few crooked legs out from a point, as far as it conducts.
    fn earth(&mut self, g: &mut Ground, at: Vec3, normal: Vec3, hue: [f32; 3], k: f32) {
        let (u, v) = square(normal);
        for _ in 0..(2.0 + 4.0 * k) as i32 {
            let t = self.rng.f32() * TAU;
            let mut d = u * t.cos() + v * t.sin();
            let mut p = at + normal * 0.02;
            for i in 0..self.rng.int(2, 3 + (3.0 * k) as i32) {
                let to = p + d * self.rng.range(0.16, 0.42);
                // it does not go through walls, nor over edges
                if g.meet(p + normal * 0.03, to + normal * 0.03).is_some() || g.meet(to + normal * 0.06, to - normal * 0.12).is_none() {
                    break;
                }
                let life = self.rng.range(0.06, 0.14) + i as f32 * 0.02;
                self.strike(Tie::Loose, p, to, hue, 0.008, 1.8, 0.16, life, false);
                p = to;
                d = (d + (u * self.rng.range(-0.9, 0.9) + v * self.rng.range(-0.9, 0.9))).normalize_or(d);
            }
        }
    }

    // ------------------------------------------------------------- what goes on for a while

    /// Smoke from a burn, flames on a wall, whatever drips: a mixture thrown again and again.
    fn work(&mut self, dt: f32, w: Option<&BloomWorld>) {
        let c = w.and_then(|w| w.cast.as_ref());
        let mut v = std::mem::take(&mut self.chores);
        v.retain_mut(|q| {
            q.age += dt;
            if q.age < 0.0 {
                return true;
            }
            if q.age > q.life {
                return false;
            }
            let left = 1.0 - q.age / q.life;
            q.owed += dt * q.rate * (0.25 + 0.75 * left);
            if q.owed < 1.0 {
                return true;
            }
            let (mut at, mut way, mut tie, mut near) = (q.at, q.way, Tie::Loose, false);
            match q.place {
                Place::Here => {}
                Place::End => {
                    let Some(e) = self.end_of(q.who, c) else { return false };
                    (at, way, tie, near) = (e.0, e.1, Tie::End(q.who), e.3);
                }
                Place::Limb(i, u, t) => {
                    let r = self.rounds(q.who, w);
                    let Some(r) = r.get(i as usize).filter(|r| r.r > 0.0) else { return false };
                    (at, way) = on_skin(r, u, t, 0.0);
                }
            }
            while q.owed >= 1.0 {
                q.owed -= 1.0;
                self.toss(q.mix, at, way, q.hue, q.k * (0.4 + 0.6 * left), Vec3::ZERO, tie, q.on, near, 0.0);
            }
            true
        });
        // (whoever had something thrown meanwhile that goes on by itself)
        v.append(&mut self.chores);
        self.chores = v;
    }

    /// Whoever burns, freezes or is being eaten through does so for everybody to see.
    /// What flies off the machines of a plant while they go, and what light they give. Each of them is asked once a frame what comes off it just now, and how much of it
    /// (`mills.rs`); here it is only thrown.
    fn forge(&mut self, dt: f32, w: Option<&BloomWorld>) {
        use bloom_core::world::rig::Stuff;
        let Some(w) = w else { return };
        for s in &w.mills.spills {
            let far = (s.at - self.eye).length();
            // (what is far off is a good deal less of it, and nobody can tell)
            let near = (1.15 - far / 46.0).clamp(0.12, 1.0);
            let much = s.much.clamp(0.0, 3.0);
            let hue = [16, 8, 0].map(|k| ((s.hue >> k & 255) as f32 / 255.0).powf(2.2));
            let long = s.way.length();
            let (name, rate) = match s.what {
                Stuff::Sparks => ("mill_sparks", 95.0),
                Stuff::Steam => ("mill_steam", 26.0),
                Stuff::Smoke => ("mill_smoke", 9.0),
                Stuff::Embers => ("mill_embers", 22.0),
                Stuff::Flame => ("mill_flame", 26.0),
                Stuff::Molten => ("mill_slag", 34.0),
                Stuff::Drip => ("mill_drip", 7.0),
                Stuff::Jet => ("mill_jet", 80.0),
                Stuff::Dust => ("mill_dust", 14.0),
                Stuff::Shards => ("mill_shards", 26.0),
                Stuff::Arc => ("", 24.0),
                Stuff::Glow => ("", 0.0),
            };
            match s.what {
                Stuff::Glow => {
                    let f = self.waver(0.16);
                    self.glims.push(Glim { at: s.at, hue, power: 1.6 * much * f, range: long.clamp(1.5, 16.0) });
                    continue;
                }
                Stuff::Arc => {
                    if self.rng.chance(rate * much * dt) {
                        let bright = 1.6 + self.rng.f32();
                        self.strike(Tie::Loose, s.at, s.at + s.way, hue, 0.014, bright, 0.32, 0.05, false);
                        self.glims.push(Glim { at: s.at + s.way * 0.5 + (self.eye - s.at).normalize_or_zero() * 0.3, hue, power: 1.3 * much, range: 4.5 });
                    }
                    continue;
                }
                // a stream of it: one rope from the lip to where it comes down, and what it throws up there
                Stuff::Molten => {
                    let wide = 0.03 + 0.05 * much;
                    self.strike(Tie::Loose, s.at, s.at + s.way, hue, wide, 3.2, 0.025, (dt * 1.6).max(0.02), false);
                    let f = self.waver(0.2);
                    self.glims.push(Glim { at: s.at + s.way * 0.6 + (self.eye - s.at).normalize_or_zero() * 0.5, hue, power: 2.2 * much * f, range: 9.0 });
                }
                Stuff::Flame if far < 30.0 => {
                    let f = self.waver(0.25);
                    self.glims.push(Glim { at: s.at + Vec3::Y * 0.3, hue, power: 0.8 * much * f, range: 5.0 });
                }
                _ => {}
            }
            let Some(m) = self.names.get(name).copied() else { continue };
            let want = rate * much * near * dt;
            let (at, way) = if matches!(s.what, Stuff::Molten) { (s.at + s.way, Vec3::Y) } else { (s.at, s.way) };
            for _ in 0..(want as usize + self.rng.chance(want.fract()) as usize).min(14) {
                let off = Vec3::new(self.rng.range(-0.02, 0.02), self.rng.range(-0.02, 0.02), self.rng.range(-0.02, 0.02));
                // (how hard: a jet that is to reach a metre is thrown harder than one that is to reach a hand's breadth)
                self.toss(m, at + off, way, hue, (0.45 + 0.6 * long).clamp(0.4, 1.7), Vec3::ZERO, Tie::Loose, hue, false, 0.0);
            }
        }
    }

    fn suffer(&mut self, dt: f32, w: Option<&BloomWorld>) {
        let mut v: Vec<(Id, Woe)> = self.guests.iter().filter(|g| g.2 != Woe::default()).map(|g| (g.0, g.2)).collect();
        if let Some(c) = w.and_then(|w| w.cast.as_ref()) {
            let eye = self.eye;
            v.extend(c.troubled().filter(|t| (t.1 - eye).length() < 60.0).map(|t| (t.0, t.2)));
        }
        if let Some(w) = w {
            v.push((PLAYER, w.play.woe()));
        }
        self.ill.clear();
        for (who, e) in v {
            let sore = [e.alight, e.chill, e.acid];
            let numb = e.limp.iter().fold(0.0f32, |a, b| a.max(*b));
            let torn = e.torn.iter().fold(0.0f32, |a, b| a.max(*b));
            if sore.iter().all(|s| *s < 0.05) && numb < 0.3 && e.fit <= 0.0 && torn < 0.03 && e.smoke < 0.03 {
                continue;
            }
            let r = self.rounds(who, w);
            if r.is_empty() {
                continue;
            }
            let near = who == PLAYER && !self.mine.third;
            // (whoever burns is heard before whoever only spits)
            if (e.alight > 0.05 || e.acid > 0.05) && self.ill.len() < 8 || (e.fit > 0.0 || torn > 0.05) && self.ill.len() < 10 {
                self.ill.push((who, r[r.len().min(5) - 1].a, [e.alight, e.acid, e.fit, torn]));
            }
            if e.fit > 0.0 || torn > 0.03 || e.smoke > 0.03 {
                self.shorts(who, &r, &e, dt, near);
            }
            for (i, (k, name, rate)) in [(sore[0], "burning", 150.0), (sore[1], "frozen", 16.0), (sore[2], "eaten", 22.0)].into_iter().enumerate() {
                let Some(m) = self.names.get(name).copied().filter(|_| k > 0.05) else { continue };
                let want = rate * k.sqrt() * dt * if near { 0.35 } else { 1.0 };
                for _ in 0..want as usize + self.rng.chance(want.fract()) as usize {
                    let q = r[self.rng.below(r.len())];
                    if q.r <= 0.0 {
                        continue;
                    }
                    let t = facing(&q, self.eye) + self.rng.range(-2.2, 2.2);
                    let u = self.rng.f32();
                    let (at, n) = on_skin(&q, u, t, 0.0);
                    // (fire goes up, whichever way the skin looks)
                    let way = if i == 0 { n * 0.5 + Vec3::Y } else { n };
                    self.toss(m, at, way, [1.0; 3], if near { 0.30 } else { 0.55 + 0.6 * k }, q.vel * 0.55, Tie::Loose, [1.0; 3], near, 0.0);
                }
            }
            if e.alight > 0.05 {
                let (mid, f) = (r[r.len().min(5) - 1].a, self.waver(0.35));
                self.glims.push(Glim { at: mid + (self.eye - mid).normalize_or_zero() * 0.8 + Vec3::Y * 0.35, hue: [1.0, 0.34, 0.07], power: 1.1 * e.alight.sqrt() * f, range: 7.0 });
            }
            // what is left of the current jumps about in a limb that has gone dead
            for (i, l) in e.limp.iter().enumerate() {
                if *l > 0.3 && self.rng.chance(dt * 2.6 * l) {
                    let limb = [7, 11, 9, 13][i] + self.rng.chance(0.6) as u8;
                    let (u, life) = (self.rng.f32(), self.rng.range(0.05, 0.10));
                    self.creep(who, &r, limb, u, [0.42, 0.72, 1.0], 0.006, 1.5, life);
                }
            }
        }
    }

    /// Somebody who runs on current, and it has got loose: it goes over every joint there is, and off the end of whatever has
    /// been torn; there is smoke at the neck, where all of it goes through.
    fn shorts(&mut self, who: Id, r: &[Round], e: &Woe, dt: f32, near: bool) {
        // (for whoever cannot do with things that flash there are a third as many of them, and they stay longer)
        let calm = CALM.load(Relaxed);
        let (often, stay) = if calm { (0.34, 2.6) } else { (1.0, 1.0) };
        const BLUE: [f32; 3] = [0.42, 0.72, 1.0];
        let neck = r.get(6).or(r.last()).map_or(Vec3::ZERO, |q| q.a);
        let away = 1.0 + (neck - self.eye).length() * 0.045;
        if e.fit > 0.0 {
            // the places where one part goes into another: shoulders, elbows, hips, knees, and the neck
            const JOINTS_: [(u8, f32); 9] = [(7, 0.05), (8, 0.05), (11, 0.05), (12, 0.05), (9, 0.05), (10, 0.05), (13, 0.05), (14, 0.05), (6, 0.1)];
            let want = (10.0 + 26.0 * e.fit) * dt * often;
            for _ in 0..want as usize + self.rng.chance(want.fract()) as usize {
                let (limb, u) = JOINTS_[self.rng.below(JOINTS_.len())];
                if r.get(limb as usize).is_none_or(|q| q.r <= 0.0) {
                    continue;
                }
                let life = self.rng.range(0.05, 0.11) * stay;
                let far = (0.004 + 0.005 * e.fit * self.rng.f32()) * away;
                self.creep(who, r, limb, u, BLUE, far, 1.2 + 1.2 * e.fit, life);
            }
            let f = self.waver(0.7);
            self.glims.push(Glim { at: neck + (self.eye - neck).normalize_or_zero() * 0.6 + Vec3::Y * 0.1, hue: BLUE, power: (0.35 + 0.6 * e.fit) * f, range: 4.0 });
            // eyes: there is nothing in front of the lamps now
            self.glims.push(Glim { at: neck + Vec3::Y * 0.2, hue: [0.95, 0.97, 1.0], power: 0.30 + 0.25 * e.fit, range: 1.6 });
        }
        let smoke = (0.7 * e.fit).max(e.smoke);
        if let Some(m) = self.names.get("smoulder").copied().filter(|_| smoke > 0.03) {
            let want = 13.0 * smoke.sqrt() * dt;
            if self.rng.chance(want) {
                let at = neck + Vec3::new(self.rng.range(-0.06, 0.06), self.rng.range(-0.02, 0.05), self.rng.range(-0.06, 0.06));
                self.toss(m, at, Vec3::Y, [1.0; 3], 0.6 + 0.7 * smoke, Vec3::ZERO, Tie::Loose, [1.0; 3], near, 0.0);
            }
        }
        // ---- where something has been, and is not any more: the end of it, in the order of `droid::Seat`
        for (i, k) in e.torn.into_iter().enumerate().filter(|t| t.1 > 0.03) {
            let Some(q) = r.get([6, 4, 7, 11, 9, 13][i]) else { continue };
            let at = q.a;
            let out = (at - r[2].a.lerp(r[3].a, 0.5)).normalize_or(Vec3::Y);
            if self.rng.chance((1.5 + 8.0 * k * k) * dt * often) {
                let d = (out + Vec3::new(self.rng.range(-0.9, 0.9), self.rng.range(-0.9, 0.6), self.rng.range(-0.9, 0.9))).normalize_or(out);
                let (long, life) = (self.rng.range(0.05, 0.17), self.rng.range(0.04, 0.09) * stay);
                self.strike(Tie::Loose, at, at + d * long, BLUE, 0.0045 * away, 1.5, 0.28, life, near);
                let f = self.waver(0.6);
                self.glims.push(Glim { at: at + out * 0.1, hue: BLUE, power: 0.45 * k * f, range: 2.6 });
            }
            if let Some(m) = self.names.get("cable").copied().filter(|_| self.rng.chance((0.5 + 2.2 * k) * dt)) {
                self.toss(m, at, out, BLUE, 0.5 + 0.6 * k, Vec3::ZERO, Tie::Loose, [1.0; 3], near, 0.0);
            }
        }
    }

    // ------------------------------------------------------------- one frame of each

    fn grains_go(v: &mut Vec<Grain>, dt: f32, wind: Vec3, g: &mut Ground, r: &mut Rng, heard: &mut Vec<(u8, Vec3, f32, u16)>) {
        let mut i = 0;
        while i < v.len() {
            let q = &mut v[i];
            let was = q.age;
            q.age += dt;
            if q.age >= q.life {
                v.swap_remove(i);
                continue;
            }
            i += 1;
            if q.age < 0.0 {
                continue;
            }
            if q.lit == UNLIT {
                q.lit = g.light(q.at);
            }
            if q.rest {
                // (now and then: is it still light here, and is the floor still there?)
                if (was * 0.7) as i32 != (q.age * 0.7) as i32 {
                    q.lit = g.light(q.at);
                    q.rest = g.thick(q.at - Vec3::Y * 0.06) || q.stuff.habit().clings;
                }
                continue;
            }
            let h = q.stuff.habit();
            q.vel.y -= q.fall * dt;
            let blow = wind * q.sail;
            q.vel = blow + (q.vel - blow) * (-q.drag * dt).exp();
            if h.drawn == 0.0 {
                q.q = (Quat::from_scaled_axis(q.spin * dt) * q.q).normalize();
            }
            let to = q.at + q.vel * dt;
            if !g.thick(to) {
                if cell(to) != cell(q.at) {
                    q.lit = g.light(to);
                    if q.fall > 0.0 && g.wet(to) {
                        // into the water, and that is the last one sees of it
                        q.vel *= 0.3;
                        q.life = q.life.min(q.age + if q.glow > 0.0 { 0.04 } else { 0.5 });
                        q.glow = 0.0;
                    }
                }
                q.at = to;
                continue;
            }
            if g.looks <= 0 {
                continue;
            }
            let Some(m) = g.meet(q.at - q.vel.normalize_or_zero() * 0.002, to) else {
                q.at = to;
                continue;
            };
            let fat = q.size.min_element() * 0.5;
            q.at = m.at + m.normal * (fat + 0.001);
            let into = q.vel.dot(m.normal);
            if into < 0.0 {
                let n = m.normal * into;
                if matches!(q.stuff, Stuff::Case | Stuff::Hull) && q.hits < 3 && into < -0.5 && heard.len() < 12 {
                    heard.push((q.stuff as u8, q.at, (-into * 0.16).min(1.0) * if q.hits == 0 { 1.0 } else { 0.45 }, m.on));
                }
                q.hits = q.hits.saturating_add(1);
                q.vel = (q.vel - n) * h.rub - n * h.keep;
                q.spin = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * h.turns * (q.vel.length() * 0.35).min(1.0);
            }
            if h.clings {
                // it stays where it has landed, a good deal flatter
                q.rest = true;
                let wide = q.size.max_element() * r.range(1.2, 2.4);
                q.size = Vec3::new(wide, 0.004, wide);
                q.q = Quat::from_rotation_arc(Vec3::Y, m.normal);
                q.at = m.at + m.normal * 0.003;
                q.glow *= 0.6;
                q.life = q.life.min(q.age + r.range(0.8, 2.6));
            } else if m.normal.y > 0.5 && (q.vel.length_squared() < 0.22 || q.hits > 7) {
                q.rest = true;
                // flat on its side
                let z = q.q * Vec3::Z;
                let z = Vec3::new(z.x, 0.0, z.z).normalize_or(Vec3::Z);
                if h.drawn == 0.0 {
                    q.q = Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(z), Vec3::Y, z));
                }
                q.at = m.at + Vec3::Y * (q.size.y * 0.5 + 0.001);
            }
        }
    }

    fn puffs_go(v: &mut Vec<Puff>, dt: f32, wind: Vec3, g: &mut Ground) {
        let mut i = 0;
        while i < v.len() {
            let q = &mut v[i];
            q.age += dt;
            if q.age >= q.life {
                v.swap_remove(i);
                continue;
            }
            i += 1;
            if q.age < 0.0 {
                continue;
            }
            if q.lit == UNLIT {
                q.lit = g.light(q.at);
            }
            let t = q.age / q.life;
            q.vel.y += q.rise * dt;
            // it is thrown first, and belongs to the air after that
            let blow = wind * q.sail * (t * 3.0).min(1.0);
            q.vel = blow + (q.vel - blow) * (-q.drag * dt).exp();
            let to = q.at + q.vel * dt;
            if g.thick(to) {
                // along the wall, then, or along the ceiling
                for a in 0..3 {
                    let mut p = q.at;
                    p[a] = to[a];
                    if g.thick(p) { q.vel[a] *= -0.1 } else { q.at = p }
                }
                continue;
            }
            if cell(to) != cell(q.at) {
                q.lit = g.light(to);
            }
            q.at = to;
        }
    }

    /// What is on its way goes on, as the simulation reckons it, until the simulation says that it has got there.
    fn flights_go(&mut self, dt: f32, w: Option<&BloomWorld>, g: &mut Ground) {
        let c = w.and_then(|w| w.cast.as_ref());
        let mut v = std::mem::take(&mut self.flights);
        v.retain_mut(|q| {
            q.age += dt;
            if q.age > q.life || q.held > 0.22 {
                return false;
            }
            if q.held > 0.0 {
                q.held += dt;
                return true;
            }
            q.vel.y -= q.fall * dt;
            q.aside *= (-dt * 9.0).exp();
            let to = q.at + q.vel * dt;
            if q.look != Look::None || q.vel.length() * dt < 1.0 {
                if let Some(m) = (g.thick(to) || (to - q.at).length() > 0.7).then(|| g.meet(q.at, to)).flatten() {
                    (q.at, q.held) = (m.at, dt.max(0.001));
                    return true;
                }
            }
            // (nobody is drawn with an arrow going on behind them for a moment)
            let hit = c.is_some_and(|c| q.age > 0.03 && c.meets(to, q.by));
            q.at = to;
            if hit {
                q.held = dt.max(0.001);
                return true;
            }
            q.lit = g.light(q.at);
            if let Some(m) = q.trail {
                q.owed += dt * q.every;
                let n = (q.owed as usize).min(8);
                for i in 0..n {
                    q.owed -= 1.0;
                    let back = q.vel * dt * (i as f32 / n as f32);
                    let k = 0.6 + 0.4 * (q.age * 5.0).min(1.0);
                    self.toss(m, q.at + q.aside - back, q.vel, deep(q.hue), k * q.size, Vec3::ZERO, Tie::Loose, [1.0; 3], false, 0.0);
                }
            }
            if matches!(q.look, Look::Ball) {
                self.glims.push(Glim { at: q.at + q.aside, hue: q.hue, power: 2.2 * q.size, range: 5.5 });
            }
            true
        });
        v.append(&mut self.flights);
        self.flights = v;
    }

    /// Arrows in walls stay there; arrows in people go where they go.
    fn stuck_go(&mut self, dt: f32, w: Option<&BloomWorld>, g: &mut Ground) {
        let c = w.and_then(|w| w.cast.as_ref());
        let guests = &self.guests;
        self.stuck.retain_mut(|q| {
            let was = q.age;
            q.age += dt;
            q.shake *= (-dt * 11.0).exp();
            if q.age > q.life {
                return false;
            }
            if q.who != 0 {
                let b = match guests.iter().find(|e| e.0 == q.who) {
                    Some((_, r, _)) => { let t = r.get_global_transform(); r.bind().anim.as_ref().map(|a| cast::bone(a, q.bone, conv::g3(t.origin), t.basis.get_euler().y)) }
                    None => c.and_then(|c| c.bone(q.who, q.bone)),
                };
                let Some(m) = b else { return false };
                let m = m * q.local;
                let (_, r, t) = m.to_scale_rotation_translation();
                (q.q, q.at) = (r, t);
            } else if (was * 0.8) as i32 != (q.age * 0.8) as i32 && g.r.is_some() {
                // (has somebody taken the wall away?)
                let c = q.cell;
                if g.r.as_mut().is_some_and(|r| airy(fast()[block::id(r.get(c.0, c.1, c.2)) as usize].kind)) {
                    return false;
                }
                q.lit = g.light(q.at);
            }
            if q.lit == UNLIT || q.who != 0 {
                q.lit = g.light(q.at);
            }
            true
        });
    }

    /// Magazines on their way to the floor, and on it.
    fn mags_go(&mut self, dt: f32, w: Option<&BloomWorld>, g: &mut Ground) {
        let mut due = std::mem::take(&mut self.due);
        due.retain_mut(|q| {
            q.1 -= dt;
            if q.1 <= 0.0 {
                self.mag_falls(q.0, w);
            }
            q.1 > 0.0
        });
        self.due = due;
        let mut rs = RenderingServer::singleton();
        let (rng, heard) = (&mut self.rng, &mut self.heard);
        self.mags.retain_mut(|q| {
            let was = q.age;
            q.age += dt;
            if q.age > 45.0 {
                rs.free_rid(q.skel);
                q.node.queue_free();
                return false;
            }
            if q.lit == UNLIT || (was * 0.7) as i32 != (q.age * 0.7) as i32 {
                q.lit = g.light(q.at + Vec3::Y * 0.05);
                let l = |s: u32| (q.lit >> s & 15) as f32 / 15.0;
                q.node.set_instance_shader_parameter("cell_light", &Vector4::new(l(8), l(4), l(0), l(12)).to_variant());
            }
            if q.rest {
                return true;
            }
            q.vel.y -= 11.0 * dt;
            q.q = (Quat::from_scaled_axis(q.spin * dt) * q.q).normalize();
            let to = q.at + q.vel * dt;
            // (as thick as it is the way it happens to be turned)
            let m = Mat3::from_quat(q.q);
            let low = (m.x_axis.y * q.half.x).abs() + (m.y_axis.y * q.half.y).abs() + (m.z_axis.y * q.half.z).abs();
            match g.thick(to - Vec3::Y * low).then(|| g.meet(q.at + Vec3::Y * 0.1, to - Vec3::Y * low)).flatten() {
                Some(m) if m.normal.y > 0.5 => {
                    if q.hits < 3 {
                        heard.push((100, m.at, (-q.vel.y * 0.2).clamp(0.1, 1.0), m.on));
                    }
                    q.hits += 1;
                    let up = -q.vel.y * 0.24;
                    q.vel = Vec3::new(q.vel.x * 0.5, up, q.vel.z * 0.5);
                    q.spin = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * up * 3.0;
                    q.at = Vec3::new(to.x, m.at.y + low + 0.002, to.z);
                    if up < 0.45 || q.hits > 4 {
                        // over on to its flattest side
                        let k = [q.half.x, q.half.y, q.half.z];
                        let a = (0..3).min_by(|a, b| k[*a].total_cmp(&k[*b])).unwrap_or(0);
                        let mut n = Vec3::ZERO;
                        n[a] = 1.0;
                        let now = q.q * n;
                        q.q = Quat::from_rotation_arc(now, if now.y < 0.0 { Vec3::NEG_Y } else { Vec3::Y }) * q.q;
                        q.at.y = m.at.y + k[a] + 0.002;
                        q.rest = true;
                    }
                }
                Some(m) => q.vel = q.vel * 0.4 + m.normal * 0.4,
                None => q.at = to,
            }
            let t = Affine3A::from_rotation_translation(q.q, q.at) * Affine3A::from_translation(-q.mid);
            q.node.set_transform(conv::xf(&t, 1.0));
            true
        });
    }

    /// One comes out of the weapon somebody has in their hands.
    fn mag_falls(&mut self, who: Id, w: Option<&BloomWorld>) {
        let held: Option<(Piece, Affine3A)> = if let Some((_, r, _)) = self.guests.iter().find(|g| g.0 == who) {
            let t = r.get_global_transform();
            let r = r.bind();
            r.arm.piece().map(|p| (p, Affine3A::from_rotation_translation(Quat::from_rotation_y(t.basis.get_euler().y), conv::g3(t.origin)) * r.arm.at))
        } else if who == PLAYER {
            w.and_then(|w| w.play.weapon_at(self.mine.cam, self.mine.hand, self.mine.third))
        } else {
            w.and_then(|w| w.cast.as_ref()).and_then(|c| c.weapon_at(who))
        };
        let Some((p, at)) = held else { return };
        let Some(look) = crate::arms::look(&p, w.is_none()) else { return };
        let Some((lo, hi)) = look.mag else { return };
        let m = crate::arms::M;
        let (mid, half) = ((lo + hi) * 0.5 * m, (hi - lo) * 0.5 * m);
        let (_, q, t) = at.to_scale_rotation_translation();
        let mut rs = RenderingServer::singleton();
        let skel = rs.skeleton_create();
        rs.skeleton_allocate_data(skel, Bone::ALL.len() as i32);
        for (i, b) in Bone::ALL.iter().enumerate() {
            let s = if *b == Bone::Mag { 1.0 } else { 1e-5 };
            rs.skeleton_bone_set_transform(skel, i as i32, conv::xf(&(Affine3A::from_translation(mid * (1.0 - s)) * Affine3A::from_scale(Vec3::splat(s))), 1.0));
        }
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&look.mesh);
        node.set_instance_shader_parameter("pulse", &Vector4::new(0.0, 0.0, 0.0, 1.0).to_variant());
        node.set_instance_shader_parameter("soil", &Vector4::new(0.0, 0.0, 0.0, (p.seed % 97) as f32 / 97.0).to_variant());
        node.set_custom_aabb(Aabb::new(Vector3::new(-1.0, -1.0, -1.0), Vector3::new(2.0, 2.0, 2.0)));
        node.set_as_top_level(true);
        self.base_mut().add_child(&node);
        rs.instance_attach_skeleton(node.get_instance(), skel);
        let spin = Vec3::new(self.rng.range(-3.0, 3.0), self.rng.range(-3.0, 3.0), self.rng.range(-3.0, 3.0));
        let vel = q * Vec3::NEG_Y * 0.9 + Vec3::new(self.rng.range(-0.3, 0.3), 0.0, self.rng.range(-0.3, 0.3));
        if self.mags.len() >= MAGS {
            let mut old = self.mags.remove(0);
            rs.free_rid(old.skel);
            old.node.queue_free();
        }
        self.mags.push(Mag { node, skel, mid, half, at: t + q * mid, q, vel, spin, age: 0.0, hits: 0, rest: false, lit: UNLIT });
    }

    /// Everything as it is now, to the engine.
    fn draw(&mut self, eye: Transform3D, w: Option<&BloomWorld>) {
        let c = w.and_then(|w| w.cast.as_ref());
        let Some(mut nodes) = self.nodes.take() else { return };
        let (right, up, look) = (conv::g3(eye.basis.col_a()), conv::g3(eye.basis.col_b()), self.eye);
        // ---- light: the strongest few, as they are seen from here
        for l in &self.lamps {
            if l.age < 0.0 {
                continue;
            }
            let at = match l.tie { Tie::End(who) => self.end_of(who, c).map_or(l.home, |e| e.0) + l.at, _ => l.at };
            let left = 1.0 - l.age / l.life;
            self.glims.push(Glim { at, hue: l.hue, power: l.power * left * (1.0 - l.flicker * if CALM.load(Relaxed) { 0.5 } else { self.rng.f32() }), range: l.range });
        }
        let worth = |g: &Glim| g.power * g.range / (1.0 + (g.at - look).length() * 0.25);
        self.glims.sort_unstable_by(|a, b| worth(b).total_cmp(&worth(a)));
        // ---- hard things
        let flights = &self.flights;
        nodes.grains.fill(|pen| {
            for q in self.grains.iter().chain(&self.cases).filter(|q| q.age >= 0.0) {
                let t = q.age / q.life;
                let left = 1.0 - t;
                let h = q.stuff.habit();
                // hot ones burn out, the rest go all at once and late
                let k = match q.stuff { Stuff::Spark | Stuff::Ember => (left * 2.5).min(1.0), Stuff::Case | Stuff::Hull => (left * q.life * 2.0).min(1.0), _ => (left * 5.0).min(1.0) };
                let mut size = q.size * k;
                let m = if h.drawn > 0.0 && !q.rest {
                    let far = q.vel.length();
                    size.z = size.z.max(far * h.drawn * k);
                    let d = q.vel / far.max(1e-4);
                    let (x, y) = square(d);
                    Mat3::from_cols(x, y, d)
                } else {
                    Mat3::from_quat(q.q)
                };
                let glow = q.glow * if q.stuff == Stuff::Spark { left } else { left.sqrt() };
                pen.put(m.x_axis * size.x, m.y_axis * size.y, m.z_axis * size.z, q.at, [q.hue[0], q.hue[1], q.hue[2], left], [if q.lit == UNLIT { 61440.0 } else { q.lit as f32 }, glow, q.seed, q.stuff as u8 as f32 + if q.near { NEAR } else { 0.0 }]);
            }
            // a ball of something bright is two cubes that turn against each other
            for q in flights.iter().filter(|q| matches!(q.look, Look::Ball | Look::Glob | Look::Shard)) {
                let at = q.at + q.aside;
                let beat = 1.0 + 0.18 * (q.age * 40.0 + q.seed * 9.0).sin();
                let ice = q.look == Look::Shard;
                for (i, (k, white)) in [(1.0f32, 0.0f32), (0.62, if q.look == Look::Glob { 0.25 } else { 0.75 })].into_iter().enumerate() {
                    let turn = (q.age * 11.0 + q.seed * 6.0) * if i == 0 { 1.0 } else { -1.6 };
                    let m = if ice { let (x, y) = square(q.vel.normalize_or(Vec3::Z)); Mat3::from_cols(x, y, q.vel.normalize_or(Vec3::Z)) * Mat3::from_rotation_z(turn) } else { Mat3::from_rotation_y(turn) * Mat3::from_rotation_x(turn * 0.7) };
                    let s = Vec3::new(1.0, 1.0, if ice { 3.4 } else { 1.0 }) * q.size * k * if i == 1 { beat * 1.35 } else { 1.0 } * if ice { 0.055 } else { 0.15 };
                    let c = q.hue.map(|h| h + (1.0 - h) * white);
                    pen.put(m.x_axis * s.x, m.y_axis * s.y, m.z_axis * s.z, at, [c[0], c[1], c[2], 1.0], [if q.lit == UNLIT { 61440.0 } else { q.lit as f32 }, match q.look { Look::Glob => 0.4, Look::Shard => 0.35, _ => 1.25 + white * 2.4 }, q.seed, Stuff::Shard as u8 as f32]);
                }
                // and what it draws behind it, smaller and smaller, but not back into the weapon
                let (far, each) = (q.vel.length(), 0.085 * q.size);
                let tail = if ice { 0 } else { (if q.look == Look::Ball { 8 } else { 4 }).min((q.age * far / each) as i32) };
                for i in 1..=tail {
                    let left = 1.0 - i as f32 / (tail + 1) as f32;
                    let turn = q.age * 9.0 - i as f32 * 0.8 + q.seed * 6.0;
                    let m = Mat3::from_rotation_z(turn) * Mat3::from_rotation_y(turn * 0.8);
                    let wag = Vec3::new(0.0, (turn * 1.7).sin(), (turn * 1.3).cos()) * 0.022 * (1.0 - left);
                    let s = 0.125 * q.size * left;
                    let c = deep(q.hue).map(|h| h * (0.35 + 0.65 * left));
                    pen.put(m.x_axis * s, m.y_axis * s, m.z_axis * s, at - q.vel / far.max(0.01) * each * i as f32 + wag, [c[0], c[1], c[2], 1.0], [if q.lit == UNLIT { 61440.0 } else { q.lit as f32 }, if q.look == Look::Glob { 0.3 } else { 0.4 + 1.5 * left }, q.seed + i as f32 * 0.07, Stuff::Shard as u8 as f32]);
                }
            }
        });
        let shaft = |look: Look| if look == Look::Quarrel { Vec3::new(1.5, 1.5, 0.52) } else { Vec3::new(1.15, 1.15, 0.92) };
        nodes.arrows.fill(|pen| {
            for q in self.stuck.iter() {
                let left = ((q.life - q.age) * 2.0).min(1.0);
                // it sings for a moment
                let m = Mat3::from_quat(q.q * Quat::from_rotation_x(q.shake * (q.age * 95.0).sin() * 0.10));
                let s = shaft(q.look) * left;
                // (part of it is inside)
                let at = q.at + m.z_axis * 0.30 * s.z;
                pen.put(m.x_axis * s.x, m.y_axis * s.y, m.z_axis * s.z, at, [q.hue[0], q.hue[1], q.hue[2], 1.0], [q.lit as f32, 0.0, 0.5, 20.0]);
            }
            for q in flights.iter().filter(|q| matches!(q.look, Look::Arrow | Look::Quarrel)) {
                let z = -q.vel.normalize_or(Vec3::NEG_Z);
                let (x, y) = square(z);
                let m = Mat3::from_cols(x, y, z) * Mat3::from_rotation_z(q.age * 14.0 + q.seed * 6.0);
                let s = shaft(q.look);
                pen.put(m.x_axis * s.x, m.y_axis * s.y, m.z_axis * s.z, q.at + q.aside, [1.0, 1.0, 1.0, 1.0], [if q.lit == UNLIT { 61440.0 } else { q.lit as f32 }, 0.0, 0.5, 20.0]);
            }
        });
        nodes.bombs.fill(|pen| for q in flights.iter().filter(|q| q.look == Look::Bomb) {
            let m = Mat3::from_quat(Quat::from_rotation_arc(Vec3::NEG_Z, q.vel.normalize_or(Vec3::NEG_Z)) * Quat::from_rotation_x(q.age * 17.0 + q.seed * 6.0));
            pen.put(m.x_axis * q.size, m.y_axis * q.size, m.z_axis * q.size, q.at + q.aside, [1.0, 1.0, 1.0, 1.0], [if q.lit == UNLIT { 61440.0 } else { q.lit as f32 }, if (q.age * 9.0) as i32 % 2 == 0 { 0.5 } else { 0.0 }, 0.5, 20.0]);
        });
        // ---- plates
        nodes.plates.fill(|pen| {
            // (what is round a ball of star fire is never the same twice)
            for q in flights.iter().filter(|q| q.look == Look::Ball) {
                let beat = (q.age * 24.0).floor();
                let (a, n) = (beat * 2.4 + q.seed * 6.0, (beat * 0.37 + q.seed).fract());
                let s = q.size * (0.42 + 0.20 * n);
                pen.put((right * a.cos() + up * a.sin()) * s, (up * a.cos() - right * a.sin()) * s, look.normalize_or_zero() * 0.01, q.at + q.aside, [q.hue[0], q.hue[1], q.hue[2], 1.5], [0.25, n, 0.0, 0.0]);
            }
            for q in self.plates.iter().filter(|q| q.age >= 0.0) {
                let t = q.age / q.life;
                let grown = 1.0 + (q.grow - 1.0) * (1.0 - (1.0 - t).powi(3));
                let (at, way) = match q.tie {
                    Tie::End(who) => (self.end_of(who, c).map_or(q.home, |e| e.0) + q.at, q.way),
                    _ => (q.at, q.way),
                };
                let (x, y) = match q.face {
                    Face::Eye => (right, up),
                    Face::Across => square(way),
                    Face::Down => (Vec3::X, Vec3::Z),
                    Face::Along => {
                        let y = way.cross(look - at).normalize_or(square(way).0);
                        (way, y)
                    }
                };
                let turn = q.turn + q.spin * q.age;
                let (x, y) = (x * turn.cos() + y * turn.sin(), y * turn.cos() - x * turn.sin());
                let s = q.size * grown;
                // (tongues are rooted where they come from)
                let at = if q.face == Face::Along { at + x * s.x * 0.5 } else { at };
                pen.put(x * s.x, y * s.y, x.cross(y) * 0.01, at, [q.hue[0], q.hue[1], q.hue[2], q.glow], [t, q.seed, 0.0, q.picture as f32 + if q.near { NEAR } else { 0.0 }]);
            }
        });
        // ---- smoke, the farthest first
        self.order.clear();
        self.order.extend(self.puffs.iter().enumerate().filter(|q| q.1.age >= 0.0).map(|(i, q)| (-(q.at - look).length_squared(), i as u32)));
        self.order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        nodes.puffs.fill(|pen| for (_, i) in &self.order {
            let q = &self.puffs[*i as usize];
            let t = q.age / q.life;
            let s = q.size[0] + (q.size[1] - q.size[0]) * t.powf(0.6);
            let a = q.seed * 40.0 + q.spin * q.age;
            let m = Mat3::from_rotation_y(a) * Mat3::from_rotation_z(a * 0.6) * s;
            // smoke is not lit by anything but its cell, so what flashes beside it is reckoned in here
            let mut lit = if q.lit == UNLIT { 0xF000 } else { q.lit };
            if q.heat <= 0.0 {
                let mut l = [0.0f32; 3];
                for g in self.glims.iter().take(LAMPS) {
                    let d = (g.at - q.at).length_squared();
                    if d < g.range * g.range {
                        let k = g.power * 0.55 / (0.35 + d) * (1.0 - d / (g.range * g.range));
                        (0..3).for_each(|i| l[i] += g.hue[i] * k);
                    }
                }
                for (i, s) in [8, 4, 0].into_iter().enumerate() {
                    let v = ((lit >> s & 15) + (l[i] * 15.0) as u32).min(15);
                    lit = lit & !(15 << s) | v << s;
                }
            }
            pen.put(m.x_axis, m.y_axis, m.z_axis, q.at, [q.hue[0], q.hue[1], q.hue[2], q.thick], [lit as f32, t, q.heat, (q.seed * 0.99).floor() + (q.seed * 0.98) + if q.near { NEAR } else { 0.0 }]);
        });
        // ---- current and beams
        let piece = |pen: &mut Pen, p: Vec3, q: Vec3, wide: f32, hue: [f32; 3], bright: f32, kind: f32, seed: f32, gone: f32, near: bool| {
            let d = q - p;
            let far = d.length();
            if far < 1e-5 {
                return;
            }
            let dir = d / far;
            let y = dir.cross(look - (p + q) * 0.5).normalize_or(square(dir).0);
            // (a little over at both ends, so that corners are filled)
            pen.put(dir * (far + if kind == 0.0 { wide } else { 0.0 }), y * wide, dir.cross(y) * wide, (p + q) * 0.5, [hue[0], hue[1], hue[2], bright], [far, seed, gone, kind + if near { NEAR } else { 0.0 }]);
        };
        nodes.links.fill(|pen| {
            for q in self.lines.iter().filter(|q| q.age >= 0.0) {
                let a = match q.tie { Tie::End(who) => self.end_of(who, c).map_or(q.a, |e| e.0), _ => q.a };
                let d = q.b - a;
                let far = d.length();
                let (mut p, mut e) = (a, q.b);
                let gone = q.age / q.life;
                let mut bright = q.bright * (1.0 - gone * gone);
                if q.kind == 1 {
                    let head = (q.age * q.run).min(far);
                    let tail = (q.age * q.run - q.dash).clamp(0.0, far);
                    if head - tail < 0.02 {
                        continue;
                    }
                    (p, e) = (a + d / far * tail, a + d / far * head);
                    bright = q.bright;
                }
                piece(pen, p, e, q.wide * (1.0 - 0.5 * gone * (q.kind == 2) as u8 as f32), q.hue, bright, q.kind as f32, q.seed, gone, q.near);
            }
            for q in &self.bolts {
                let (a, b) = match q.tie {
                    Tie::Loose => (q.a, q.b),
                    Tie::End(who) => (self.end_of(who, c).map_or(q.a, |e| e.0), q.b),
                    Tie::Prongs(who, k) => match self.gaps.iter().find(|g| g.who == who && g.k == k) { Some(g) => (g.a, g.b), None => continue },
                };
                let d = b - a;
                let (u, v) = square(d.normalize_or(Vec3::X));
                let p = |j: Vec3| a + d * j.x + u * j.y + v * j.z;
                let left = 1.0 - q.age / q.life;
                for i in 1..q.n as usize {
                    piece(pen, p(q.j[i - 1]), p(q.j[i]), q.wide, q.hue, q.bright * (0.35 + 0.65 * left), 0.0, 0.0, 0.0, q.near);
                }
            }
            let mut last: (Id, Vec<Round>) = (Id::MAX, vec![]);
            for q in &self.crawls {
                if last.0 != q.who {
                    last = (q.who, self.rounds(q.who, w));
                }
                let left = 1.0 - q.age / q.life;
                let near = q.who == PLAYER && self.mine.near;
                let at = |j: (u8, f32, f32, f32)| last.1.get(j.0 as usize).map(|r| on_skin(r, j.1, j.2, j.3).0);
                for i in 1..q.n as usize {
                    if let (Some(a), Some(b)) = (at(q.j[i - 1]), at(q.j[i])) {
                        piece(pen, a, b, q.wide, q.hue, q.bright * (0.35 + 0.65 * left), 0.0, 0.0, 0.0, near);
                    }
                }
            }
        });
        nodes.link_mat.set_shader_parameter("clock", &(self.clock % 64.0).to_variant());
        // ---- marks
        if self.scars_new {
            self.scars_new = false;
            nodes.scars.fill(|pen| for q in self.scars.iter().filter(|q| q.live) {
                pen.put(q.u, q.v, Vec3::new(q.off[0], q.off[1], q.size), q.at, [q.hue[0], q.hue[1], q.hue[2], q.life], [q.born, q.seed, if q.lit == UNLIT { 61440.0 } else { q.lit as f32 }, q.kind as f32]);
            });
        }
        nodes.scar_mat.set_shader_parameter("clock", &self.clock.to_variant());
        for (i, (l, on)) in nodes.lamps.iter_mut().enumerate() {
            let q = self.glims.get(i).filter(|q| q.power > 0.03);
            if q.is_some() != *on {
                *on = q.is_some();
                l.set_visible(*on);
            }
            if let Some(q) = q {
                l.set_position(conv::v3(q.at));
                l.set_color(Color::from_rgb(q.hue[0].powf(1.0 / 2.2), q.hue[1].powf(1.0 / 2.2), q.hue[2].powf(1.0 / 2.2)));
                l.set_param(Param::ENERGY, q.power);
                l.set_param(Param::RANGE, q.range);
            }
        }
        self.glims.clear();
        self.nodes = Some(nodes);
    }

    /// A few of the marks each frame: is what they are on still there?
    fn scars_go(&mut self, g: &mut Ground) {
        if self.scars.is_empty() {
            return;
        }
        for _ in 0..12 {
            self.scar_look = (self.scar_look + 1) % self.scars.len();
            let q = &mut self.scars[self.scar_look];
            if !q.live {
                continue;
            }
            let gone = self.clock - q.born > q.life || g.r.as_mut().is_some_and(|r| block::id(r.get(q.cell.0, q.cell.1, q.cell.2)) != q.on);
            let lit = g.light(q.at + q.v.cross(q.u).normalize_or_zero() * -0.4);
            if gone || lit != q.lit {
                (q.live, q.lit) = (!gone, lit);
                self.scars_new = true;
            }
        }
    }
}

fn material_of(on: u16) -> &'static str {
    let q = &fast()[on as usize % 1024];
    if q.kind == Kind::Liquid { "water" } else if q.kind == Kind::Glass { "glass" } else if q.flags & f::METAL != 0 { "metal" } else if q.flags & f::WOOD != 0 { "wood" } else if q.flags & f::BIO != 0 { "flesh" } else if q.flags & (f::SOIL | f::SAND | f::SOFT) != 0 { "soil" } else if q.flags & f::ROCK != 0 { "stone" } else if matches!(q.kind, Kind::Leaves | Kind::Plant | Kind::Crop | Kind::Vine) { "leaves" } else { "stone" }
}

#[godot_api]
impl INode3D for BloomBlaze {
    fn exit_tree(&mut self) {
        let mut rs = RenderingServer::singleton();
        for m in self.mags.drain(..) {
            rs.free_rid(m.skel);
        }
    }
}

#[godot_api]
impl BloomBlaze {
    /// A mixture: a list of what is in it. Every ingredient is a dictionary; `of` says what it is (`spark ember chip
    /// case hull shard drop flake`, `puff`, `lamp`, or one of the pictures on a plate) and the rest is as in [`Item`].
    #[func]
    fn learn(&mut self, name: GString, items: VarArray) -> i64 {
        let v: Vec<Item> = items.iter_shared().filter_map(|d| {
            let d = d.try_to::<VarDictionary>().ok()?;
            let q = Item::read(&d);
            if q.is_none() {
                godot_warn!("{name}: there is no such thing as {d}");
            }
            q
        }).collect();
        let no = self.names.get(&name.to_string()).copied();
        match no {
            Some(i) => { self.mixes[i as usize] = v; i as i64 }
            None => { self.mixes.push(v); let i = self.mixes.len() as u16 - 1; self.names.insert(name.to_string(), i); i as i64 }
        }
    }

    /// Throw a mixture. `who`: whose weapon it comes out of, so that what is tied to that goes with it; `on`: which
    /// block it comes off.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn toss_out(&mut self, mix: i64, at: Vector3, way: Vector3, hue: Color, k: f32, who: i64, on: i64) {
        let near = who == PLAYER as i64 && self.mine.near;
        let tie = if who > 0 { Tie::End(who as Id) } else { Tie::Loose };
        self.toss(mix as u16, conv::g3(at), conv::g3(way), lin(hue), k, Vec3::ZERO, tie, tone_of(on as u16), near, 0.0);
    }
    /// The same all along a line, one every `gap` metres, as something gets there that does `run` metres a second.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn string(&mut self, mix: i64, a: Vector3, b: Vector3, gap: f32, run: f32, hue: Color, k: f32) {
        let (a, b, hue) = (conv::g3(a), conv::g3(b), lin(hue));
        let far = (b - a).length();
        let n = ((far / gap.max(0.05)) as usize).min(60);
        for i in 0..n {
            let s = (i as f32 + 0.5) / n as f32;
            self.toss(mix as u16, a.lerp(b, s), b - a, hue, k, Vec3::ZERO, Tie::Loose, [1.0; 3], false, if run > 0.0 { far * s / run } else { 0.0 });
        }
    }
    /// Go on throwing it for a while, `rate` times a second and less and less often: from a point, from the end of
    /// somebody's weapon (`part` "end"), or from a part of them. Asked for again it begins again.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn keep_on(&mut self, mix: i64, who: i64, part: GString, at: Vector3, way: Vector3, hue: Color, k: f32, rate: f32, secs: f32, late: f32, on: i64) {
        let part = part.to_string();
        let place = if who == 0 { Place::Here } else if part == "end" { Place::End } else {
            let p = Part::ALL.iter().copied().find(|p| p.name() == part).unwrap_or(Part::Chest);
            let (i, u) = round_of(p, self.rng.chance(0.5));
            let t = self.rng.range(-0.8, 0.8);
            Place::Limb(i, (u + self.rng.range(-0.2, 0.2)).clamp(0.05, 0.95), t)
        };
        let q = Chore { mix: mix as u16, who: who as Id, place, at: conv::g3(at), way: conv::g3(way), hue: lin(hue), on: tone_of(on as u16), k, rate, age: -late, life: secs, owed: 1.0 };
        if place == Place::End {
            if let Some(o) = self.chores.iter_mut().find(|o| o.mix == q.mix && o.who == q.who && o.place == place) {
                let owed = o.owed;
                *o = Chore { owed, ..q };
                return;
            }
        }
        add(&mut self.chores, 72, &mut self.next, q);
    }

    /// Current from each of these to the next, for so long. The first is the end of the weapon of `by`, if somebody's.
    #[func]
    fn leap(&mut self, path: PackedVector3Array, by: i64, hue: Color, k: f32, secs: f32) {
        let mut q = Surge { who: by as Id, pts: [Vec3::ZERO; 6], n: path.len().min(6) as u8, limb: 0, hue: lin(hue), k, age: 0.0, life: secs, owed: 1.0 };
        if q.n < 2 {
            return;
        }
        for (i, p) in path.as_slice().iter().take(6).enumerate() {
            q.pts[i] = conv::g3(*p);
        }
        add(&mut self.surges, 24, &mut self.next, q);
    }
    /// Current all over somebody, from the part of them that was touched.
    #[func]
    fn crawl(&mut self, who: i64, part: GString, hue: Color, k: f32, secs: f32) {
        let part = part.to_string();
        let p = Part::ALL.iter().copied().find(|p| p.name() == part).unwrap_or(Part::Chest);
        let (limb, _) = round_of(p, self.rng.chance(0.5));
        let (who, hue) = (who as Id, lin(hue));
        if let Some(q) = self.surges.iter_mut().find(|q| q.n == 0 && q.who == who) {
            (q.k, q.age, q.life, q.limb) = (k.max(q.k * 0.7), 0.0, secs.max(q.life - q.age), limb);
            return;
        }
        add(&mut self.surges, 24, &mut self.next, Surge { who, pts: [Vec3::ZERO; 6], n: 0, limb, hue, k, age: 0.0, life: secs, owed: 3.0 });
    }
    /// And along the ground, where that is iron or water, or where `wet` says that it conducts anyway. Without a `normal`
    /// it looks for the ground below `at`. True if it did.
    #[func]
    fn along_ground(&mut self, world: Option<Gd<BloomWorld>>, at: Vector3, normal: Vector3, hue: Color, k: f32, wet: bool) -> bool {
        let store = store_of(&world);
        let walls = std::mem::take(&mut self.walls);
        let mut g = Ground { r: store.as_deref().map(Reader::new), boxes: &walls, looks: 60, bs: vec![], wade: true };
        let (mut p, mut n) = (conv::g3(at), conv::g3(normal));
        let mut on = 0;
        if n == Vec3::ZERO {
            // (one block at a time: what is met first is what one stands on)
            for _ in 0..4 {
                if let Some(m) = g.meet(p, p - Vec3::Y * 0.8) {
                    (p, n, on) = (m.at, m.normal, m.on);
                    break;
                }
                p.y -= 0.8;
            }
        }
        let yes = n != Vec3::ZERO && (wet || matches!(material_of(on), "metal" | "water"));
        if yes {
            self.earth(&mut g, p, n, lin(hue), k);
        }
        drop(g);
        self.walls = walls;
        yes
    }
    /// Which block is under a point, and how far under it, if there is one near.
    #[func]
    fn under(&self, world: Option<Gd<BloomWorld>>, at: Vector3) -> Vector2 {
        let store = store_of(&world);
        let mut g = Ground { r: store.as_deref().map(Reader::new), boxes: &self.walls, looks: 9, bs: vec![], wade: true };
        let p = conv::g3(at) + Vec3::Y * 0.3;
        (0..4).find_map(|i| g.meet(p - Vec3::Y * 0.8 * i as f32, p - Vec3::Y * 0.8 * (i + 1) as f32)).map_or(Vector2::ZERO, |m| Vector2::new(m.on as f32, p.y - 0.3 - m.at.y))
    }
    /// How much may flicker, 0 .. 1: `Prefs`.
    #[func]
    fn flicker(&self, k: f32) {
        bloom_core::anim::reel::CALM.store(k < 0.5, Relaxed);
        CALM.store(k < 0.5, Relaxed);
    }
    /// How hard it rains.
    #[func]
    fn wet(&self) -> f32 {
        self.rain
    }

    /// Something straight. `kind` 1: a dash `dash` metres long on its way at `run` metres a second; 2: all there at once;
    /// 3: with something running along it. One of the last two from the same weapon is drawn on, not twice.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn line(&mut self, kind: i64, a: Vector3, b: Vector3, hue: Color, wide: f32, bright: f32, run: f32, dash: f32, secs: f32, by: i64) {
        let (a, b) = (conv::g3(a), conv::g3(b));
        let far = (b - a).length();
        if far < 0.3 {
            return;
        }
        let tie = if by > 0 && kind > 1 { Tie::End(by as Id) } else { Tie::Loose };
        let life = if kind == 1 { (far + dash) / run.max(1.0) } else { secs };
        let q = Line { tie, kind: kind as u8, a, b, wide, hue: lin(hue), bright, age: 0.0, life, run, dash, seed: self.rng.f32(), by: by as Id, near: false };
        if kind > 1 && by > 0 {
            if let Some(o) = self.lines.iter_mut().find(|o| o.by == q.by && o.kind == q.kind) {
                // (its far end is dragged after it, not thrown about)
                let b = if (o.b - q.b).length() < 2.5 { o.b.lerp(q.b, 0.6) } else { q.b };
                *o = Line { seed: o.seed, b, ..q };
                return;
            }
        }
        add(&mut self.lines, 120, &mut self.next, q);
    }

    // ------------------------------------------------------------- what is on its way

    /// Something has left a weapon. `look`: `arrow quarrel bomb ball shard glob`, or anything else for what is only
    /// seen by its trail. `aside`: where it was seen to come out.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn fly(&mut self, id: i64, by: i64, look: GString, from: Vector3, vel: Vector3, fall: f32, aside: Vector3, hue: Color, size: f32, trail: i64, every: f32) {
        let look = match look.to_string().as_str() { "arrow" => Look::Arrow, "quarrel" => Look::Quarrel, "bomb" => Look::Bomb, "ball" => Look::Ball, "shard" => Look::Shard, "glob" => Look::Glob, _ => Look::None };
        let from = conv::g3(from);
        let q = Flight { id: id as u32, by: by as Id, look, at: from, vel: conv::g3(vel), fall, hue: lin(hue), size, age: 0.0, life: 4.0, aside: conv::g3(aside) - from, trail: (trail >= 0).then_some(trail as u16), every, owed: 1.0, seed: self.rng.f32(), held: 0.0, lit: UNLIT };
        add(&mut self.flights, 64, &mut self.next, q);
    }
    #[func]
    fn bounce(&mut self, id: i64, at: Vector3, vel: Vector3) {
        if let Some(q) = self.flights.iter_mut().find(|q| q.id == id as u32) {
            (q.at, q.vel, q.held, q.aside) = (conv::g3(at), conv::g3(vel), 0.0, Vec3::ZERO);
        }
    }
    /// It has got there. An arrow stays, in the wall or in whoever it has hit. Which way it was going.
    #[func]
    fn land(&mut self, world: Option<Gd<BloomWorld>>, id: i64, at: Vector3, normal: Vector3, who: i64) -> Vector3 {
        let Some(i) = self.flights.iter().position(|q| q.id == id as u32) else { return -normal };
        let q = self.flights.swap_remove(i);
        let (at, who) = (conv::g3(at), who as Id);
        if matches!(q.look, Look::Arrow | Look::Quarrel) {
            let z = -q.vel.normalize_or(-conv::g3(normal));
            let (x, y) = square(z);
            let m = Quat::from_mat3(&(Mat3::from_cols(x, y, z) * Mat3::from_rotation_z(q.seed * 6.0)));
            let mut s = Stuck { who, bone: B::Chest, local: Affine3A::IDENTITY, q: m, at, look: q.look, hue: [1.0; 3], age: 0.0, life: if who != 0 { 240.0 } else { 90.0 }, lit: UNLIT, shake: 1.0, cell: cell(at - conv::g3(normal) * 0.05) };
            if who != 0 {
                let b = match self.guests.iter().find(|g| g.0 == who) {
                    Some((_, r, _)) => { let t = r.get_global_transform(); r.bind().anim.as_ref().map(|a| cast::nearest_bone(a, conv::g3(t.origin), t.basis.get_euler().y, at)) }
                    None => world.as_ref().and_then(|w| w.bind().cast.as_ref().and_then(|c| c.bone_near(who, at))),
                };
                // (the simulation hits a box; an arrow has to be in somebody)
                let Some((b, whole, skin)) = b else { return conv::v3(q.vel) };
                (s.bone, s.local) = (b, whole.inverse() * Affine3A::from_rotation_translation(m, skin));
            }
            if self.stuck.len() >= SHAFTS {
                self.stuck.remove(0);
            }
            self.stuck.push(s);
        }
        conv::v3(q.vel)
    }

    // ------------------------------------------------------------- what comes out of the side

    /// A spent case, out of the port of somebody's weapon; `down`: all of them at once, shaken out.
    #[func]
    fn eject(&mut self, world: Option<Gd<BloomWorld>>, mix: i64, who: i64, k: f32, down: bool) {
        let w = world.as_ref().map(|w| w.bind());
        let c = w.as_deref().and_then(|w| w.cast.as_ref());
        let Some((_, way, port, _)) = self.end_of(who as Id, c) else { return };
        let up = (Vec3::Y - way * way.y).normalize_or(Vec3::Y);
        let side = way.cross(up).normalize_or(Vec3::X);
        let out = if down { Vec3::NEG_Y + side * 0.25 } else { side + up * 0.75 - way * 0.18 };
        self.toss(mix as u16, port, out, [1.0; 3], k, Vec3::ZERO, Tie::Loose, [1.0; 3], false, 0.0);
    }
    /// The magazine, a moment after it has been let go of.
    #[func]
    fn drop_mag(&mut self, who: i64, secs: f32) {
        if self.due.len() < 8 {
            self.due.push((who as Id, secs, 0));
        }
    }

    // ------------------------------------------------------------- what is left

    /// A mark on a wall or a floor: one of [`LEFT`], `size` metres across, for `secs`.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn mark(&mut self, world: Option<Gd<BloomWorld>>, kind: GString, at: Vector3, normal: Vector3, on: i64, size: f32, hue: Color, secs: f32) {
        let name = kind.to_string();
        let Some(kind) = LEFT.iter().position(|k| *k == name) else { return };
        let store = store_of(&world);
        let (at, n) = (conv::g3(at), conv::g3(normal));
        // (blocks have their faces square to the world, and so have marks)
        let a = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap_or(1);
        let mut nrm = Vec3::ZERO;
        nrm[a] = if n[a] < 0.0 { -1.0 } else { 1.0 };
        let (iu, iv) = match a { 0 => (2, 1), 1 => (0, 2), _ => (0, 1) };
        let half = size * 0.5;
        let (hue, seed) = (lin(hue), self.rng.f32());
        let lift = 0.004 + 0.004 * self.rng.f32();
        let mut put = |lo: [f32; 2], hi: [f32; 2], c: (i32, i32, i32), on: u16, plane: f32| {
            let (lo, hi) = ([lo[0].max(at[iu] - half), lo[1].max(at[iv] - half)], [hi[0].min(at[iu] + half), hi[1].min(at[iv] + half)]);
            if hi[0] - lo[0] < 0.01 || hi[1] - lo[1] < 0.01 {
                return;
            }
            let mut p = Vec3::ZERO;
            p[a] = plane + nrm[a] * lift;
            (p[iu], p[iv]) = ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5);
            let (mut u, mut v) = (Vec3::ZERO, Vec3::ZERO);
            (u[iu], v[iv]) = (hi[0] - lo[0], hi[1] - lo[1]);
            let q = Scar { at: p, u, v, off: [at[iu] - p[iu], at[iv] - p[iv]], size, kind: kind as u8, hue, born: self.clock, life: secs, seed, lit: UNLIT, cell: c, on, live: true };
            // the place of the oldest, or of one that has gone
            if self.scars.len() < SCARS {
                self.scars.push(q);
            } else {
                self.scar_next = (self.scar_next + 1) % SCARS;
                self.scars[self.scar_next] = q;
            }
            self.scars_new = true;
        };
        let Some(store) = store else {
            let inside = at - nrm * 0.02;
            for b in self.walls.iter().filter(|b| (0..3).all(|i| inside[i] >= b[i] - 0.03 && inside[i] <= b[i + 3] + 0.03)) {
                put([b[iu], b[iv]], [b[iu + 3], b[iv + 3]], cell(inside), on as u16, if nrm[a] > 0.0 { b[a + 3] } else { b[a] });
                break;
            }
            return;
        };
        let mut r = Reader::new(&store);
        let mut bs = vec![];
        let c = cell(at - nrm * 0.02);
        let c = [c.0, c.1, c.2];
        let lo = [(at[iu] - half).floor() as i32, (at[iv] - half).floor() as i32];
        let hi = [(at[iu] + half).floor() as i32, (at[iv] + half).floor() as i32];
        for x in lo[0]..=hi[0].min(lo[0] + 4) {
            for y in lo[1]..=hi[1].min(lo[1] + 4) {
                let mut q = c;
                (q[iu], q[iv]) = (x, y);
                let s = r.get(q[0], q[1], q[2]);
                if airy(fast()[block::id(s) as usize].kind) {
                    continue;
                }
                let over = { let mut o = q; o[a] += nrm[a] as i32; r.get(o[0], o[1], o[2]) };
                let l = space::links(s, &mut r, q[0], q[1], q[2]);
                boxes(s, l, &mut bs);
                for b in &bs {
                    let plane = q[a] as f32 + if nrm[a] > 0.0 { b[a + 3] } else { b[a] };
                    // the same face, and nothing standing against it
                    if (plane - at[a]).abs() > 0.03 || block::full_opaque(over) && (plane - plane.round()).abs() < 1e-3 {
                        continue;
                    }
                    put([x as f32 + b[iu], y as f32 + b[iv]], [x as f32 + b[iu + 3], y as f32 + b[iv + 3]], (q[0], q[1], q[2]), block::id(s), plane);
                }
            }
        }
    }

    // ------------------------------------------------------------- asking

    /// Where the end of somebody's weapon is, which way it looks, and where cases come out of it. Nothing, if they have
    /// none in their hands.
    #[func]
    fn ends(&self, world: Option<Gd<BloomWorld>>, who: i64) -> VarArray {
        let w = world.as_ref().map(|w| w.bind());
        self.end_of(who as Id, w.as_deref().and_then(|w| w.cast.as_ref())).map_or_else(VarArray::new, |e| varray![conv::v3(e.0), conv::v3(e.1), conv::v3(e.2)])
    }
    /// What a block is made of: `stone wood metal glass soil leaves flesh water`.
    #[func]
    fn made_of(on: i64) -> GString {
        GString::from(material_of(on as u16))
    }
    /// And its colour, taken all together.
    #[func]
    fn tone(on: i64) -> Color {
        let c = tone_of(on as u16).map(|v| v.powf(1.0 / 2.2));
        Color::from_rgb(c[0], c[1], c[2])
    }
    /// What has fallen since anybody asked: what it was, where, how hard. Nothing, mostly.
    #[func]
    fn fallen(&mut self) -> Variant {
        if self.heard.is_empty() {
            return Variant::nil();
        }
        let v: VarArray = self.heard.drain(..).map(|(k, at, v, on)| varray![if k == 100 { "mag" } else if k == Stuff::Hull as u8 { "paper" } else { "brass" }, conv::v3(at), v, on as i64].to_variant()).collect();
        v.to_variant()
    }
    /// Who is on fire or being eaten through near by, or has current in them that will not let go, or a cable that spits:
    /// `[who, where, how much of the first, of the second, the third and the fourth]`, or nothing.
    #[func]
    fn ailing(&self) -> Variant {
        if self.ill.is_empty() {
            return Variant::nil();
        }
        let v: VarArray = self.ill.iter().map(|(who, at, k)| varray![*who as i64, conv::v3(*at), k[0], k[1], k[2], k[3]].to_variant()).collect();
        v.to_variant()
    }
    /// Milliseconds an ordinary frame of this takes; and how many of each there are.
    #[func]
    fn count(&self) -> VarDictionary {
        vdict! { "ms" => self.ms, "grains" => self.grains.len() as i64, "cases" => self.cases.len() as i64, "plates" => self.plates.len() as i64, "puffs" => self.puffs.len() as i64, "bolts" => (self.bolts.len() + self.crawls.len()) as i64, "scars" => self.scars.iter().filter(|s| s.live).count() as i64 }
    }

    // ------------------------------------------------------------- the player's own, and the studio

    /// Where the player's weapon is as they see it: `hold` is what `player_frame` said, `hand` how the arms hang under
    /// the camera.
    #[func]
    fn own(&mut self, cam: Transform3D, hand: Transform3D, third: bool, hold: VarDictionary) {
        let v = |k: &str| hold.get(k).and_then(|v| v.try_to::<Vector3>().ok());
        let seen = |p: Vector3| if third { conv::g3(p) } else { let q = hand * p; conv::g3(cam * Vector3::new(q.x * ARM_LENS, q.y * ARM_LENS, q.z)) };
        let m = &mut self.mine;
        (m.cam, m.hand, m.third, m.near) = (cam, hand, third, !third);
        m.on = false;
        m.prongs.clear();
        let Some(e) = v("muzzle") else { return };
        m.on = true;
        m.end = seen(e);
        m.port = v("eject").map_or(m.end, seen);
        let way = v("way").unwrap_or(Vector3::FORWARD);
        m.way = conv::g3(if third { way } else { cam.basis * (hand.basis * way) }).normalize_or(Vec3::NEG_Z);
        m.charge = hold.get("charge").and_then(|v| v.try_to::<f64>().ok()).unwrap_or(0.0) as f32;
        if hold.get("load").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0) <= 0 {
            return;
        }
        if let Some(a) = hold.get("prongs").and_then(|v| v.try_to::<VarArray>().ok()) {
            let p: Vec<Vec3> = a.iter_shared().filter_map(|v| v.try_to::<Vector3>().ok()).map(seen).collect();
            m.prongs.extend(p.chunks_exact(2).map(|p| [p[0], p[1]]));
        }
    }
    /// Somebody who is not in any world, for the studio, and what is the matter with them: `alight chill acid limp`, and of an
    /// android `fit smoke torn_neck torn_al torn_ar torn_ll torn_lr`.
    #[func]
    fn guest(&mut self, id: i64, rig: Gd<NpcRig>, woe: VarDictionary) {
        let f = |k: &str| woe.get(k).and_then(|v| v.try_to::<f64>().ok()).unwrap_or(0.0) as f32;
        let e = Woe { alight: f("alight"), chill: f("chill"), acid: f("acid"), limp: [f("limp"), 0.0, 0.0, f("limp")], fit: f("fit"), smoke: f("smoke"), torn: [f("torn_neck"), 0.0, f("torn_al"), f("torn_ar"), f("torn_ll"), f("torn_lr")], ..Default::default() };
        self.guests.retain(|g| g.0 != id as Id);
        self.guests.push((id as Id, rig, e));
    }
    /// Two points between which it crackles, for the next frame.
    #[func]
    fn gap(&mut self, who: i64, a: Vector3, b: Vector3, charge: f32, hue: Color) {
        self.given.push(Gap { who: who as Id, k: 0, a: conv::g3(a), b: conv::g3(b), charge, hue: lin(hue), near: false });
    }
    /// And the walls round them: corner to corner.
    #[func]
    fn wall(&mut self, a: Vector3, b: Vector3) {
        self.walls.push([a.x.min(b.x), a.y.min(b.y), a.z.min(b.z), a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)]);
    }
    #[func]
    fn weather(&mut self, wind: Vector3, rain: f32) {
        (self.wind, self.rain) = (conv::g3(wind), rain);
    }

    /// One frame of all of it, once everybody has been posed. `eye` is the camera.
    #[func]
    fn step(&mut self, dt: f32, world: Option<Gd<BloomWorld>>, eye: Transform3D) {
        let t0 = std::time::Instant::now();
        if self.nodes.is_none() {
            let mut me = self.to_gd().upcast::<Node3D>();
            let _guard = self.base_mut();
            let n = Nodes::new(&mut me);
            drop(_guard);
            self.nodes = Some(n);
        }
        let bound = world.as_ref().map(|w| w.bind());
        let w = bound.as_deref();
        let store = store_of(&world);
        let c = w.and_then(|w| w.cast.as_ref());
        let dt = if c.is_some_and(|c| c.frozen) { 0.0 } else { dt.min(0.05) };
        if let (Some(c), Some(w)) = (c, w) {
            self.wind = c.wind;
            self.rain = w.play.sky.rain;
        }
        self.eye = conv::g3(eye.origin);
        self.clock += dt;
        // ---- whatever hums
        self.gaps.clear();
        self.gaps.append(&mut self.given);
        if let Some(c) = c {
            let mut k = 0u8;
            for (who, a, b, charge) in c.sparks() {
                k = k.wrapping_add(1);
                let hue = c.weapon_of(who).map_or([0.3, 0.6, 1.0], |p| crackles(&p));
                self.gaps.push(Gap { who, k, a, b, charge, hue, near: false });
            }
        }
        for (id, r, _) in &self.guests {
            let (t, r) = (r.get_global_transform(), r.bind());
            let Some(q) = r.armed.filter(|q| q.load > 0 && q.charge > 0.05) else { continue };
            for (k, p) in r.arm.prongs.iter().enumerate() {
                self.gaps.push(Gap { who: *id, k: k as u8, a: conv::g3(t * conv::v3(p[0])), b: conv::g3(t * conv::v3(p[1])), charge: q.charge, hue: crackles(&q.piece), near: false });
            }
        }
        if self.mine.on && self.mine.charge > 0.03 {
            let hue = w.and_then(|w| w.play.trig.wield.piece).map_or([0.3, 0.6, 1.0], |p| crackles(&p));
            for (k, p) in self.mine.prongs.iter().enumerate() {
                self.gaps.push(Gap { who: PLAYER, k: k as u8, a: p[0], b: p[1], charge: self.mine.charge, hue, near: self.mine.near });
            }
        }
        let walls = std::mem::take(&mut self.walls);
        let mut g = Ground { r: store.as_deref().map(Reader::new), boxes: &walls, looks: LOOKS, bs: Vec::with_capacity(8), wade: false };
        if dt > 0.0 {
            self.crackle(dt, w, &mut g);
            self.suffer(dt, w);
            self.forge(dt, w);
            self.work(dt, w);
            self.flights_go(dt, w, &mut g);
            self.mags_go(dt, w, &mut g);
            let wind = self.wind;
            let mut v = std::mem::take(&mut self.grains);
            Self::grains_go(&mut v, dt, wind, &mut g, &mut self.rng, &mut self.heard);
            v.append(&mut self.grains);
            self.grains = v;
            Self::grains_go(&mut self.cases, dt, wind, &mut g, &mut self.rng, &mut self.heard);
            Self::puffs_go(&mut self.puffs, dt, wind, &mut g);
            self.plates.retain_mut(|q| {
                q.age += dt;
                if q.age > 0.0 {
                    q.vel *= (-q.drag * dt).exp();
                    q.at += q.vel * dt;
                }
                q.age < q.life
            });
            self.bolts.retain_mut(|q| { q.age += dt; q.age < q.life });
            self.crawls.retain_mut(|q| { q.age += dt; q.age < q.life });
            self.lines.retain_mut(|q| { q.age += dt; q.age < q.life });
            self.lamps.retain_mut(|q| { q.age += dt; q.age < q.life });
        }
        self.stuck_go(dt, w, &mut g);
        self.scars_go(&mut g);
        drop(g);
        self.walls = walls;
        self.draw(eye, w);
        // (creeps after what an ordinary frame takes, and one that was held up does not count)
        self.ms += (t0.elapsed().as_secs_f32() * 1e3 - self.ms).clamp(-0.03, 0.03);
    }
}

fn store_of(w: &Option<Gd<BloomWorld>>) -> Option<std::sync::Arc<Store>> {
    let w = w.as_ref()?.bind();
    let t = w.terrain.as_ref()?;
    let s = t.bind().store.clone();
    Some(s)
}
fn tone_of(on: u16) -> [f32; 3] {
    if on == 0 {
        return [0.30, 0.29, 0.28];
    }
    let c = tex::mean(fast()[on as usize % 1024].layers[1]);
    let c = lin(Color::from_rgba8(c.0, c.1, c.2, 255));
    // (leaves and grass are painted grey, and get their green from the weather)
    if fast()[on as usize % 1024].flags & (f::GRASS | f::FOLIAGE) != 0 { [c[0] * 0.45, c[1] * 0.62, c[2] * 0.22] } else { c }
}
