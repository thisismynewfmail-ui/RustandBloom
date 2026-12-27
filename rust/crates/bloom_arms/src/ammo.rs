//! What goes into them, and what that is made of.
//!
//! Each is a little model about its own middle, lying along the bore with its point forward; whatever
//! stands by itself (a jar, a canister, a flask) stands upright. They are drawn a good deal larger
//! than life, or nobody could tell one from another in the slot of a bag: a square is as large here
//! as it is on a weapon.

use crate::class::Class;
use crate::kit::{Bench, Cut, F, P3};
use crate::look::*;
use crate::model::Model;
use crate::paint::{Mat, Weave, VOID};
use glam::Vec3;

macro_rules! ammo {
    ($($(#[$doc:meta])* $id:ident $name:literal $make:path;)*) => {
        /// (By name.)
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Ammo { $($(#[$doc])* $id),* }
        impl Ammo {
            pub const ALL: &'static [Ammo] = &[$(Ammo::$id),*];
            pub fn name(self) -> &'static str { match self { $(Ammo::$id => $name),* } }
            fn make(self) -> fn(&mut Bench) { match self { $(Ammo::$id => $make),* } }
        }
    };
}
ammo! {
    // ---- what is loaded
    /// pistols, and whatever fires too fast to be choosy
    Round "cartridge" round;
    /// rifles, and revolvers with opinions
    Heavy "heavy cartridge" heavy;
    Shell "shotgun shell" shell;
    /// for what is loaded from the front
    Ball "powder and shot" ball;
    Arrow "arrow" arrow;
    Quarrel "crossbow bolt" quarrel;
    /// current, in a box
    Cell "power cell" cell;
    /// what fell with the star runs on this, and nobody knows what this is
    Jar "star jar" jar;
    Slug "rail slug" slug;
    Fuel "fuel canister" fuel;
    Bomb "thumper bomb" bomb;
    // ---- what those are put together from, and what is left of them
    Case "brass case" case;
    HeavyCase "heavy brass case" heavy_case;
    Hull "spent shell" hull;
    Bullet "lead bullet" bullet;
    Shot "lead shot" shot;
    Primer "primer" primer;
    Powder "powder flask" powder;
    Wad "wadding" wad;
    Flint "flint" flint;
    Core "cell core" core;
    Spent "spent cell" spent;
    Glass "star glass splinter" glass;
    Fuse "fuse" fuse;
    Point "arrowhead" point;
    Fletching "fletching" fletching;
    Spring "spring" spring;
}

impl Ammo {
    /// What a kind of weapon is fed with.
    pub fn of(c: Class) -> Option<Ammo> {
        use Class::*;
        Some(match c {
            Pistol | Smg | Carbine | Rotary => Ammo::Round,
            Revolver | Rifle | Long => Ammo::Heavy,
            Shotgun => Ammo::Shell,
            Scatter => Ammo::Ball,
            Thumper => Ammo::Bomb,
            Ray | Rail => Ammo::Jar,
            Arc | Emitter | Baton | Prod | Stick => Ammo::Cell,
            Flamer => Ammo::Fuel,
            Bow => Ammo::Arrow,
            Crossbow => Ammo::Quarrel,
            Knife | Cleaver | Scalpel | Sword | Curved | Great | Hatchet | Mace | Cudgel | Board | Sledge | Spear | Bill | Whip => return None,
        })
    }
    pub fn model(self) -> Model {
        let mut b = Bench::new(LOOK, crate::dice::Dice::new(self as u64 + 11));
        self.make()(&mut b);
        Model::of(b)
    }
}

// ------------------------------------------------------------- what they are made of

/// Drawn brass, clean.
const CASE: Mat = Mat::new([0x6D4D29, 0x8A6331, 0xA57B3B, 0xBE954B, 0xD3B16C, 0xE6CE98]).fall(0.6).grain(0.6).belly(0.6).edge(0.5).sheen(0.75);
/// The same once it has been fired.
const FIRED: Mat = Mat::new([0x503D2D, 0x6A4F34, 0x84613A, 0x9B7643, 0xB08D57, 0xC0A676]).fall(0.6).grain(0.9).belly(0.6).fleck((0x3C3634, 0.22)).sheen(0.5);
const LEAD: Mat = Mat::new([0x3B3D41, 0x4D5055, 0x60646A, 0x747980, 0x898E95, 0xA0A4A9]).fall(0.6).grain(0.7).edge(0.7).sheen(0.6);
const JACKET: Mat = Mat::new([0x703C2A, 0x8C4E35, 0xA46343, 0xBA7B55, 0xCC9470, 0xDAB08E]).fall(0.6).grain(0.6).edge(0.6).sheen(0.65);
/// The red that shells are, so that one finds them again in the grass.
const PAPER_RED: Mat = Mat::new([0x4A1415, 0x6A1A1C, 0x8C2020, 0xAC2E29, 0xC24A3A, 0xC7715B]).fall(0.6).grain(0.6).weave(Weave::Ribs).sheen(0.3);
const PAPER: Mat = Mat::new([0x91805D, 0xA89570, 0xBDAB85, 0xD3C39F, 0xE6DABD, 0xF6F0DC]).fall(0.4).grain(0.8).sheen(0.1);
const FELT: Mat = Mat::new([0x787164, 0x8E8677, 0xA49C8C, 0xBAB2A2, 0xD0C9BA, 0xE6E1D6]).fall(0.3).grain(0.9).sheen(0.05);
const OLIVE: Mat = Mat::new([0x212516, 0x313720, 0x434A2D, 0x575F3B, 0x6B734C, 0x818861]).fall(0.6).grain(0.9).edge(0.5).sheen(0.25);
const HAZARD: Mat = Mat::new([0x8E6826, 0xA97C23, 0xC29220, 0xD8AA28, 0xEBC34C, 0xF6DE8B]).fall(0.4).grain(0.6).sheen(0.3);
const CAN_RED: Mat = Mat::new([0x3B1010, 0x5A1717, 0x7A1F1D, 0x982D27, 0xB04537, 0xBB6652]).fall(0.65).grain(0.9).edge(0.8).sheen(0.4);
/// Chipped out of chalk: black inside, and grey where it has been struck.
const FLINT_STONE: Mat = Mat::new([0x1B1E20, 0x2B2F33, 0x3C4247, 0x4F555B, 0x64696D, 0x7B7E7E]).fall(0.6).grain(0.9).clump(2.0).sheen(0.45);
const TUNGSTEN: Mat = Mat::new([0x1C1E25, 0x2C3039, 0x3E444E, 0x505864, 0x646D78, 0x7B838B]).fall(0.7).grain(0.7).edge(0.8).sheen(0.65);
/// What is in a cell, and what is in a jar.
const CHARGE: Mat = Mat::new([0x1E5CB0, 0x3C8CE4, 0x6CBCFC, 0xA4DEFF, 0xD2F2FF, 0xF8FEFF]).fall(0.3).grain(0.7).glow(0.9);
const STARLIGHT: Mat = Mat::new([0x00646A, 0x148A92, 0x22B0BA, 0x46D2D8, 0x80EAEC, 0xC4FAFA]).fall(0.5).grain(0.8).glow(0.85);
const DEAD: Mat = Mat::new([0x131519, 0x1D2127, 0x2B3139, 0x3B434D, 0x4D5762, 0x606B78]).fall(0.4).grain(0.9).sheen(0.35);
const EMBER: Mat = Mat::new([0x701806, 0xAE300A, 0xE65814, 0xFF8C2C, 0xFFBC58, 0xFFEAA8]).fall(0.2).grain(0.8).glow(0.95);
const FEATHER: Mat = Mat::new([0x7E7C7A, 0x94918D, 0xABA7A1, 0xC3BEB6, 0xD9D5CC, 0xF0EDE6]).fall(0.3).grain(0.8).sheen(0.05);

/// Ammunition has a look of its own, whoever fires it.
const LOOK: Look = Look { metal: TUNGSTEN, dark: RUBBER, trim: CASE, wood: ASH, wrap: LEATHER, blade: EDGE, accent: PAPER_RED, glow: CHARGE, ..BARE };

// ------------------------------------------------------------- tools

/// A square bar on its corner that is one size at the back and another at the front.
fn cone(b: &mut Bench, back: f32, front: f32, from: f32, to: f32, mat: Mat) {
    b.turned([0.0; 3], [0.0, 0.0, 45.0], |b| { b.taper([back, 0.0, from, from], [front, 0.0, to, to], mat); });
}
/// A ball, as near as one gets with squares: three boxes through one another, each long one way.
fn pellet(b: &mut Bench, at: P3, side: f32, mat: Mat) {
    // (no two of them quite the same size, or their sides would lie in one plane)
    let (a, c, d) = (side * 0.5, side * 0.35, side * 0.31);
    b.turned(at, [12.0, 28.0, 8.0], |b| {
        for s in [[a, c, d], [d, a, c], [c, d, a]] {
            b.cube(at, s.map(|v| v * 2.0), mat);
        }
    });
}
/// Eight corners about a point, `r` to the flats.
fn round8(c: [f32; 2], r: f32) -> [[f32; 2]; 8] {
    let q = r * 0.4142;
    [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + c[0], p[1] + c[1]])
}
/// A dark mouth: whatever looks forward is open.
fn open(c: Cut<'_>) {
    c.draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, VOID));
}

// ------------------------------------------------------------- what is loaded

/// Brass, with a round nose of copper.
fn round(b: &mut Bench) {
    b.bar([0.0, 0.0], 1.75, 2.0, 1.6, CASE.edge(0.0));
    b.bar([0.0, 0.0], 1.3, 1.6, 1.3, FIRED);
    b.bar([0.0, 0.0], 1.6, 1.3, -0.7, CASE);
    cone(b, -0.7, -1.4, 1.35, 1.2, JACKET);
    cone(b, -1.4, -2.0, 1.2, 0.5, JACKET);
}

/// Twice as long, with shoulders, and a point that has been thought about.
fn heavy(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.0, 3.2, 2.7, CASE.edge(0.0));
    b.bar([0.0, 0.0], 1.5, 2.7, 2.3, FIRED);
    b.bar([0.0, 0.0], 1.9, 2.3, -0.7, CASE);
    cone(b, -0.7, -1.3, 1.9, 1.2, CASE);
    b.bar([0.0, 0.0], 1.2, -1.3, -1.9, CASE);
    cone(b, -1.9, -2.7, 1.05, 0.95, JACKET);
    cone(b, -2.7, -3.8, 0.95, 0.3, LEAD);
}

/// Red paper in a brass cup, folded shut at the end like the end of a parcel.
fn shell(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.5, 2.3, 1.9, CASE.edge(0.0)).draw(F::Back, |t, _| { let c = JACKET.at(3); t.put(t.w / 2, t.h / 2, c) });
    b.bar([0.0, 0.0], 2.2, 1.9, 0.9, CASE);
    b.bar([0.0, 0.0], 2.1, 0.9, -2.0, PAPER_RED).draw(F::Flanks, |t, _| { let c = PAPER_RED.at(0); for v in 0..t.h { t.put(0, v, c) } });
    b.bar([0.0, 0.0], 1.8, -1.9, -2.4, PAPER_RED.weave(Weave::Plain)).draw(F::Front, |t, _| { let (a, c) = (PAPER_RED.at(4), PAPER_RED.at(1)); t.rect(0, 0, t.w, t.h, a); t.put(0, 0, c); t.put(t.w - 1, t.h - 1, c) });
    b.bar([0.0, 0.0], 0.7, -2.3, -2.5, PAPER_RED.toned_dark());
}

/// A paper of powder twisted at both ends, and two balls that belong to it.
fn ball(b: &mut Bench) {
    b.moved([0.4, 0.9, 0.2], |b| {
        b.bar([0.0, 0.0], 2.2, 1.9, -1.9, PAPER).band(1, 1, PAPER.toned(0.72, 0.9));
        for m in [1.0, -1.0f32] {
            b.cube([0.0, 0.0, m * 2.2], [1.1, 1.1, 0.8], CAN_RED);
            cone(b, m * 2.5, m * 3.6, 0.9, 2.0, PAPER.toned(0.92, 1.0));
        }
    });
    pellet(b, [1.7, -1.3, -1.6], 2.2, LEAD);
    pellet(b, [1.1, -1.3, 1.1], 2.2, LEAD.toned_dark());
}

/// Ash and goose, two cubits long.
fn arrow(b: &mut Bench) {
    b.bar([0.0, 0.0], 0.95, 19.0, -15.0, ASH);
    b.bar([0.0, 0.0], 1.3, 19.6, 18.0, RUBBER);
    for (deg, m) in [(0.0f32, CAN_RED), (120.0, FEATHER), (240.0, FEATHER)] {
        let r = Vec3::new(deg.to_radians().sin(), deg.to_radians().cos(), 0.0);
        b.plate_at((Vec3::Z * 17.6 + r * 3.4).into(), [0.0, 0.0, -1.0], (-r).into(), &["333.....", "2333....", "33233...", "323333.."], m);
    }
    b.bar([0.0, 0.0], 1.3, -13.6, -15.6, IRON);
    b.plate(0.0, 3.5, -14.8, &["34.....", ".344...", "..3445.", "12334455", "..2334.", ".122...", "12....."], EDGE.toned(1.15, 1.0));
    b.plate_at([-2.5, 0.0, -14.8], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], &["34...", ".344.", "233445", ".344.", "34..."], EDGE.toned(1.15, 1.0));
}

/// Short and thick, with vanes of leather and four corners to its head.
fn quarrel(b: &mut Bench) {
    b.bar([0.0, 0.0], 1.4, 7.6, -4.6, ASH);
    b.bar([0.0, 0.0], 1.7, 7.9, 6.9, RUBBER);
    for r in [Vec3::new(1.0, 0.3, 0.0).normalize(), Vec3::new(-1.0, 0.3, 0.0).normalize()] {
        b.plate_at((Vec3::Z * 6.6 + r * 3.5).into(), [0.0, 0.0, -1.0], (-r).into(), &["333...", "2333..", "32333."], LEATHER);
    }
    b.bar([0.0, 0.0], 1.9, -3.6, -5.2, IRON);
    b.taper([-5.2, 0.0, 2.6, 2.6], [-9.0, 0.0, 0.5, 0.5], EDGE.toned(1.1, 1.0));
}

/// Two rubber ends, four posts, and between them something that hums.
fn cell(b: &mut Bench) {
    b.bar([0.0, 0.0], 3.0, 2.8, -2.8, CHARGE);
    b.bar([0.0, 0.0], 3.4, 0.4, -0.4, COIL.weave(Weave::Plain));
    for m in [1.0, -1.0f32] {
        b.cube([0.0, 0.0, m * 2.9], [4.4, 4.4, 1.6], RUBBER.weave(Weave::Plain));
        b.cube([0.0, 0.0, m * 3.8], [3.0, 3.0, 0.7], KHAKI);
    }
    for (x, y) in [(1.9, 1.9), (-1.9, 1.9), (1.9, -1.9), (-1.9, -1.9)] {
        b.cube([x, y, 0.0], [0.55, 0.55, 5.0], KHAKI);
    }
    // it matters which way round it goes in
    b.cube([0.0, 0.0, -4.5], [1.2, 1.2, 0.9], COPPER.toned(1.1, 1.0));
    b.cube([0.0, 2.35, 2.9], [1.2, 0.4, 1.0], HAZARD);
}

/// A black neck, and under it a light that is not from here.
fn jar(b: &mut Bench) {
    b.cube([0.0, -0.8, 0.0], [4.4, 5.0, 4.4], STARLIGHT).print(F::Flanks, 0, 0, &["5544", "5443"]);
    b.cube([0.0, 1.9, 0.0], [3.4, 0.8, 3.4], ALIEN_GOLD);
    b.cube([0.0, 2.9, 0.0], [2.6, 1.6, 2.6], PITCH);
    b.cube([0.0, -3.4, 0.0], [3.6, 0.7, 3.6], PITCH);
}

/// Nothing but weight, with two rings on it that the coils take hold of.
fn slug(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.0, 3.6, -1.4, TUNGSTEN);
    b.bar([0.0, 0.0], 1.4, 4.1, 3.5, COPPER);
    for z in [2.4, 0.4] {
        b.bar([0.0, 0.0], 2.3, z, z - 0.7, STARLIGHT);
    }
    cone(b, -1.4, -4.6, 2.0, 0.3, TUNGSTEN.toned(1.25, 1.0));
}

/// Pressed tin, a cross in the side to keep it stiff, and a cap on a chain. It smells even when it is empty.
fn fuel(b: &mut Bench) {
    b.cube([0.0, -0.8, 0.0], [2.8, 5.8, 5.0], CAN_RED.grain(0.35)).print(F::Sides, 0, 1, &["4...4", ".4.4.", "..5..", ".4.4.", "4...4"]);
    b.cube([0.0, 2.4, 0.4], [2.4, 0.9, 4.0], CAN_RED);
    // three bars to carry it by, as they always have
    for x in [-0.9, 0.0, 0.9] {
        b.cube([x, 3.9, 1.0], [0.5, 0.6, 3.2], CAN_RED.toned(0.85, 1.0));
    }
    for z in [2.4, -0.4] {
        b.cube([0.0, 3.3, z], [2.2, 1.2, 0.6], CAN_RED.toned(0.85, 1.0));
    }
    b.cube_r([0.0, 3.2, -1.9], [1.5, 1.8, 1.5], [28.0, 0.0, 0.0], TUNGSTEN);
    b.cube_r([0.0, 4.2, -2.4], [1.9, 0.8, 1.9], [28.0, 0.0, 0.0], CASE);
    b.cube([0.0, 1.5, 0.0], [2.9, 0.6, 5.1], HAZARD);
}

/// As thick as a fist, green, with a yellow ring that means what yellow rings mean.
fn bomb(b: &mut Bench) {
    b.bar([0.0, 0.0], 3.1, 3.4, 2.8, CASE.edge(0.0));
    b.bar([0.0, 0.0], 2.7, 2.8, 1.2, CASE);
    b.bar([0.0, 0.0], 3.2, 1.2, -1.0, OLIVE);
    b.bar([0.0, 0.0], 3.35, 0.2, -0.6, HAZARD);
    cone(b, -1.0, -2.4, 3.1, 2.0, OLIVE);
    cone(b, -2.4, -3.4, 1.6, 1.1, TUNGSTEN);
}

// ------------------------------------------------------------- what they are put together from

fn case(b: &mut Bench) {
    b.bar([0.0, 0.0], 1.75, 1.7, 1.3, FIRED.edge(0.0));
    b.bar([0.0, 0.0], 1.3, 1.3, 1.0, FIRED.toned_dark());
    open(b.bar([0.0, 0.0], 1.6, 1.0, -1.5, CASE));
}

fn heavy_case(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.0, 2.6, 2.1, FIRED.edge(0.0));
    b.bar([0.0, 0.0], 1.5, 2.1, 1.7, FIRED.toned_dark());
    b.bar([0.0, 0.0], 1.9, 1.7, -1.2, CASE);
    cone(b, -1.2, -1.8, 1.9, 1.25, CASE);
    open(b.bar([0.0, 0.0], 1.25, -1.8, -2.6, CASE));
}

/// It has been through it: the end has opened like a flower, and it is black inside.
fn hull(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.5, 2.3, 1.9, FIRED.edge(0.0));
    b.bar([0.0, 0.0], 2.2, 1.9, 0.9, FIRED);
    open(b.bar([0.0, 0.0], 2.1, 0.9, -1.6, PAPER_RED.grain(1.2)).band(2, 1, PAPER_RED.toned(0.6, 0.9)));
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, 45.0 + 90.0 * i as f32], |b| {
            b.cube_r([0.0, 1.35, -2.0], [1.4, 0.3, 1.1], [-34.0, 0.0, 0.0], PAPER_RED.toned(0.85, 1.0).weave(Weave::Plain));
        });
    }
}

/// Lead, with two grooves for the grease.
fn bullet(b: &mut Bench) {
    b.bar([0.0, 0.0], 1.9, 1.7, 1.0, LEAD);
    b.bar([0.0, 0.0], 1.6, 1.0, 0.6, LEAD.toned_dark());
    b.bar([0.0, 0.0], 1.9, 0.6, -0.2, LEAD);
    cone(b, -0.2, -1.1, 1.85, 1.5, LEAD);
    cone(b, -1.1, -1.9, 1.5, 0.6, LEAD);
}

/// A handful, in a heap.
fn shot(b: &mut Bench) {
    for (i, p) in [[-2.0, -1.0, -1.0], [0.1, -1.0, -2.0], [2.1, -1.0, -0.7], [-1.1, -1.0, 1.1], [1.1, -1.0, 1.3], [-0.6, 0.6, -0.6], [1.1, 0.6, -0.2], [0.1, 0.7, 1.0], [0.3, 2.1, 0.0]].into_iter().enumerate() {
        pellet(b, p, 1.7, LEAD.toned_by(i));
    }
}

/// A cup of copper no bigger than a lentil, with an anvil in it the shape of a clover leaf. Here is another, face down.
fn primer(b: &mut Bench) {
    b.oct([0.0, 0.0], 1.9, 0.9, -0.7, COPPER.edge(0.6)).draw(F::Front, |t, _| {
        for v in 0..t.h {
            for u in 0..t.w {
                let rim = u == 0 || v == 0 || u == t.w - 1 || v == t.h - 1;
                t.put(u, v, if rim { COPPER.at(4) } else if (u + v) % 2 == 0 { CASE.at(4) } else { COPPER.at(0) });
            }
        }
    });
    b.oct([0.0, 0.0], 2.1, 1.0, 0.3, COPPER.toned_dark());
    b.turned([2.6, -1.2, 1.4], [0.0, 64.0, 0.0], |b| {
        b.oct([2.6, -0.9], 1.3, 2.3, 1.1, COPPER.edge(0.6));
        b.oct([2.6, -0.9], 1.45, 2.4, 1.9, COPPER.toned_dark());
    });
}

/// Copper, beaten to the shape of a pear, with a spout that lets out just enough.
fn powder(b: &mut Bench) {
    let c = COPPER;
    let v = [(-3.6, 2.0, 1.4), (-2.6, 4.2, 2.4), (-0.6, 4.6, 2.6), (1.4, 3.0, 2.0), (2.4, 1.7, 1.6f32)];
    for w in v.windows(2) {
        let ((y0, z0, x0), (y1, z1, x1)) = (w[0], w[1]);
        let q = |y: f32, z: f32, x: f32| [[-x * 0.5, y, z * 0.5], [x * 0.5, y, z * 0.5], [x * 0.5, y, -z * 0.5], [-x * 0.5, y, -z * 0.5]];
        let (p, r) = (q(y0, z0, x0), q(y1, z1, x1));
        // stood up: foot below, neck above
        b.hull([p[0], p[1], r[1], r[0], p[3], p[2], r[2], r[3]], c);
    }
    b.cube([0.0, 2.7, 0.0], [2.0, 0.8, 2.2], CASE);
    b.cube([0.0, 3.6, 0.0], [1.1, 1.4, 1.1], CASE);
    b.cube([0.0, 4.4, 0.0], [1.4, 0.5, 1.4], CASE.toned_dark());
    // a lever, and two rings for the cord
    b.cube_r([0.0, 3.3, 1.5], [0.5, 0.5, 2.0], [28.0, 0.0, 0.0], TUNGSTEN);
    for m in [1.0, -1.0f32] {
        b.plate_at([0.0, 0.4, m * 2.0], [0.0, 0.0, m], [0.0, -1.0, 0.0], &["33", ".3", "33"], CASE);
    }
    b.cube_r([1.35, -1.2, 0.0], [0.3, 1.7, 1.7], [45.0, 0.0, 0.0], CASE);
    b.cube_r([-1.35, -1.2, 0.0], [0.3, 1.7, 1.7], [45.0, 0.0, 0.0], CASE);
}

/// Felt, cut in rounds.
fn wad(b: &mut Bench) {
    for (i, (x, y, z)) in [(-0.2, -1.1, 0.2), (0.3, -0.1, -0.1), (-0.1, 0.9, 0.3f32)].into_iter().enumerate() {
        b.post(&round8([x, z], 2.1), y - 0.42, y + 0.42, if i == 1 { FELT.toned_dark() } else { FELT });
    }
    b.turned([1.8, -1.0, -2.2], [62.0, 24.0, 0.0], |b| { b.post(&round8([1.8, -2.2], 1.7), -1.4, -0.6, FELT); });
}

/// Struck off a larger one with three blows, and there is a thumb-mark of leather to hold it by.
fn flint(b: &mut Bench) {
    let p = |x: f32, y: f32, z: f32| [x, y, z];
    // a wedge: thick behind, an edge in front, no two corners alike
    b.hull([p(-1.6, -1.0, 1.8), p(1.7, -0.9, 2.0), p(1.3, 1.1, 1.7), p(-1.2, 1.2, 1.5), p(-1.9, -0.7, -0.6), p(2.0, -0.6, -0.4), p(1.7, 0.8, -0.6), p(-1.5, 0.9, -0.7)], FLINT_STONE);
    b.hull([p(-1.9, -0.7, -0.6), p(2.0, -0.6, -0.4), p(1.7, 0.8, -0.6), p(-1.5, 0.9, -0.7), p(-1.5, -0.45, -2.3), p(1.6, -0.4, -2.6), p(1.5, -0.2, -2.6), p(-1.4, -0.2, -2.3)], FLINT_STONE.toned_light());
    b.cube([0.05, 0.05, 1.7], [2.6, 2.7, 1.4], LEATHER);
}

/// The inside of a cell: a rod that would rather not be looked at, and the wire that keeps it quiet.
fn core(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.0, 2.7, -2.7, CHARGE);
    for z in [1.4, 0.0, -1.4] {
        b.bar([0.0, 0.0], 2.4, z + 0.28, z - 0.28, COIL.weave(Weave::Plain));
    }
    for m in [2.8, -2.8] {
        b.bar([0.0, 0.0], 1.0, m + 1.0, m - 1.0, COPPER);
        b.bar([0.0, 0.0], 2.2, m + 0.4, m - 0.4, KHAKI);
    }
}

/// The same box, dark. One of the ends has worked loose.
fn spent(b: &mut Bench) {
    b.bar([0.0, 0.0], 2.4, 2.8, -2.6, DEAD);
    for z in [1.5, 0.0] {
        b.bar([0.0, 0.0], 2.9, z + 0.35, z - 0.35, COPPER.toned_dark());
    }
    b.cube([0.0, 0.0, 2.9], [4.4, 4.4, 1.6], RUBBER.weave(Weave::Plain));
    b.cube([0.0, 0.0, 3.8], [3.0, 3.0, 0.7], KHAKI.toned_dark());
    b.turned([0.0, 0.0, -2.6], [14.0, 10.0, 0.0], |b| {
        b.cube([0.4, 0.4, -3.3], [4.4, 4.4, 1.6], RUBBER.weave(Weave::Plain));
        b.cube([0.4, 0.4, -4.2], [3.0, 3.0, 0.7], KHAKI.toned_dark());
        b.cube([0.4, 0.4, -4.9], [1.2, 1.2, 0.9], COPPER.toned_dark());
    });
    for (x, y) in [(1.8, 1.8), (-1.8, 1.8), (1.8, -1.8)] {
        b.cube([x, y, 0.4], [0.7, 0.7, 4.4], KHAKI.toned_dark());
    }
    // what has come out of it
    b.plate(1.3, 0.6, 1.6, &["3.2", "332", ".2.", ".3.", "..2"], NEON_GREEN.toned_dark());
}

/// Two splinters. They are always warm on one side.
fn glass(b: &mut Bench) {
    let shard = STARGLASS.glow(0.25).edge(1.0);
    b.turned([0.0; 3], [18.0, 14.0, 0.0], |b| {
        b.hull([[-0.6, -0.9, 2.6], [0.7, -1.0, 2.4], [0.5, 0.7, 2.0], [-0.5, 0.6, 2.2], [-0.9, -1.2, 0.2], [1.0, -1.0, 0.0], [0.7, 1.2, 0.3], [-0.7, 1.1, 0.1]], shard);
        b.hull([[-0.9, -1.2, 0.2], [1.0, -1.0, 0.0], [0.7, 1.2, 0.3], [-0.7, 1.1, 0.1], [-0.2, 0.2, -3.8], [0.2, 0.2, -3.8], [0.15, 0.5, -3.8], [-0.15, 0.5, -3.8]], shard);
    });
    b.turned([0.0; 3], [-24.0, -30.0, 20.0], |b| {
        b.hull([[0.8, -2.0, 1.9], [2.0, -2.0, 1.7], [1.8, -0.9, 1.4], [0.9, -0.9, 1.5], [1.3, -1.5, -1.8], [1.6, -1.5, -1.8], [1.5, -1.3, -1.8], [1.35, -1.3, -1.8]], shard.toned_light());
    });
}

/// A yard of cord in a coil, one end of it already alight.
fn fuse(b: &mut Bench) {
    let cord = CORD.weave(Weave::Plain);
    // round and round, a little lower and wider each time
    let mut last: Option<Vec3> = None;
    let turns = 17;
    for i in 0..turns {
        let a = (i as f32 * 45.0).to_radians();
        let r = 2.5 - 0.02 * i as f32;
        let p = Vec3::new(a.cos() * r, -1.4 + i as f32 * 0.17, a.sin() * r);
        if let Some(q) = last {
            b.rod(q.into(), p.into(), 0.95, false, if i % 2 == 0 { cord } else { cord.toned_dark() });
        }
        last = Some(p);
    }
    if let Some(q) = last {
        let (m, e) = (q + Vec3::new(0.6, 1.2, -1.2), q + Vec3::new(1.2, 2.8, -1.8));
        b.rod(q.into(), m.into(), 0.9, false, cord);
        b.rod(m.into(), e.into(), 0.9, false, cord.toned_dark());
        b.cube([e.x, e.y + 0.4, e.z], [1.3, 1.3, 1.3], EMBER);
        b.plate(e.x, e.y + 2.8, e.z + 1.5, &[".4.", "4.5", ".3."], EMBER);
    }
}

/// A socket and two wings, ground on a doorstep.
fn point(b: &mut Bench) {
    b.bar([0.0, 0.0], 1.5, 3.6, 0.2, IRON);
    b.bar([0.0, 0.0], 1.9, 3.8, 3.0, IRON.toned_light());
    let e = EDGE.toned_light();
    for m in [1.0, -1.0f32] {
        // thick along the middle, thin at the edge
        b.hull([[-0.45, 0.0, 0.8], [0.45, 0.0, 0.8], [0.14, m * 3.2, 2.2], [-0.14, m * 3.2, 2.2], [-0.12, 0.0, -4.6], [0.12, 0.0, -4.6], [0.06, m * 0.2, -4.6], [-0.06, m * 0.2, -4.6]], e);
    }
}

/// Two white and one red: that is how one knows which way up it goes. Tied at the quills.
fn fletching(b: &mut Bench) {
    let vane = ["...3343....", ".33433443..", "22222222222", ".23323323..", "...2332...."];
    for (i, (deg, m)) in [(24.0f32, FEATHER.toned_dark()), (-24.0, FEATHER), (0.0, CAN_RED)].into_iter().enumerate() {
        let x = i as f32 * 0.5 - 0.5;
        b.turned([x, 0.0, 5.0], [deg, 0.0, 0.0], |b| {
            b.plate(x, 2.5, 3.6, &vane, m);
            b.cube([x, 0.0, 4.4], [0.4, 0.5, 2.4], PAPER);
        });
    }
    b.cube([0.0, 0.0, 4.6], [1.8, 1.6, 1.0], CORD);
}

/// A square wire wound round nothing.
fn spring(b: &mut Bench) {
    let at = |i: i32| {
        let a = i as f32 * 90.0f32;
        let (s, c) = (a + 45.0).to_radians().sin_cos();
        Vec3::new(c * 2.0, s * 2.0, 4.0 - i as f32 * 0.42)
    };
    for i in 0..19 {
        b.rod(at(i).into(), at(i + 1).into(), 0.74, false, if i % 4 < 2 { SILVER } else { SILVER.toned_dark() });
    }
}

/// Small changes of tone, for things of one stuff that lie on one another.
trait Shade {
    fn toned_dark(self) -> Mat;
    fn toned_light(self) -> Mat;
    fn toned_by(self, i: usize) -> Mat;
}
impl Shade for Mat {
    fn toned_dark(self) -> Mat {
        self.toned(0.76, 1.0)
    }
    fn toned_light(self) -> Mat {
        self.toned(1.18, 0.95)
    }
    fn toned_by(self, i: usize) -> Mat {
        self.toned([1.0, 0.86, 1.1, 0.94][i % 4], 1.0)
    }
}
