//! Every light there is in the two houses, out of one table: what it is, where, what colour, how strong, how far it reaches, and why it is there. Nothing else in either of them glows, apart from
//! machines and furniture, who bring their own.
//!
//! Three things are said about each. **What it is** ([`Make`]): that gives the block it is made of, by which one sees one's feet in the game's own light ([`Make::block`]), and what the picture makes of
//! it, colour, strength, reach, the width of its cone, how much it wavers ([`Make::shine`]). **Where**: in the room of whatever it belongs to, a machine, a stair, a street front, so that it moves with
//! that ([`OVER`], [`CORNERS`], [`BASKETS`], `front`). And **why**: whoever cannot say why a lamp is there takes it down. Few lamps, and black between them.
//!
//! [`lamps`] is the whole list for one house, in the house's own room, always the same; `hang` puts the blocks up when everything else has been drawn, and leaves out what has no room (a test says which).

use super::course::layout;
use super::numbers::*;
use super::{ends, landings};
use crate::civ::canvas::*;
use crate::civ::own::kit::Work;
use crate::rng::hash01;
use crate::world::block::*;
use glam::{IVec3, Vec3};
use std::sync::OnceLock;

/// What sort of light it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    /// under a ceiling, warm, and it looks straight down
    Down,
    /// the same, cold: where heads are kept
    Cold,
    /// at the door of a stair, and in the wall over its landings
    Stair,
    Landing,
    /// the number of the floor, in the wall beside the stair
    Number,
    /// embers in a basket on a foot of iron
    Brazier,
    /// the fire under the shaft
    Bed,
    /// what shows through the joints of the stack
    Crack,
    /// strips under the ceiling of the rooms people are let into; tubes on chains over a counter, that go out when the shop does; a bulb over a bench
    Strip,
    Tube,
    Bulb,
    /// over a door; a lip of light round an opening; letters
    Door,
    Lip,
    Letters,
    /// on a pole in the yard
    Pole,
    /// what burns down there, and shows in the front: an eye in the gable, or a slit from the ground to the roof
    Eye,
    /// out of the top of the stack; out of a flare
    Crown,
    Flare,
}
/// What the picture makes of one: its colour, how strong it is (one is a good bulb), how many metres it reaches, half the width of its cone a metre away from it (nought: it shines all round), and how much
/// it wavers (nought: electric, one: a fire in a draught).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shine {
    pub hue: [f32; 3],
    pub strong: f32,
    pub far: f32,
    pub wide: f32,
    pub wavers: f32,
}
const AMBER: [f32; 3] = [1.0, 0.46, 0.13];
const FIRES: [f32; 3] = [1.0, 0.36, 0.08];
const ICE: [f32; 3] = [0.45, 0.62, 1.0];
const CARBIDE: [f32; 3] = [0.86, 0.95, 1.0];

impl Make {
    pub fn shine(self, kuro: bool) -> Shine {
        let s = |hue, strong, far, wide, wavers| Shine { hue, strong, far, wide, wavers };
        match self {
            Make::Down => s(AMBER, 0.8, 5.5, 0.45, 0.0),
            Make::Cold => s(ICE, 0.8, 5.5, 0.45, 0.0),
            Make::Stair => s(CARBIDE, 0.6, 5.0, 0.5, 0.0),
            Make::Landing => s(CARBIDE, 0.45, 4.0, 0.0, 0.0),
            Make::Number => s(AMBER, 0.35, 4.0, 0.0, 0.0),
            Make::Brazier => s(FIRES, 0.9, 7.0, 0.0, 0.8),
            Make::Bed => s(FIRES, 2.4, 42.0, 0.0, 1.0),
            Make::Crack => s(FIRES, 0.3, 3.5, 0.0, 0.6),
            Make::Strip => s(CARBIDE, 0.7, 6.0, 0.9, 0.0),
            Make::Tube => s(CARBIDE, 0.7, 6.0, 0.7, 0.0),
            Make::Bulb => s(AMBER, 0.9, 6.0, 0.6, 0.0),
            Make::Door => s(CARBIDE, 0.6, 5.0, 0.6, 0.0),
            Make::Lip => s(AMBER, 0.5, 4.0, 0.0, 0.0),
            Make::Letters => s(if kuro { AMBER } else { CARBIDE }, 0.7, 9.0, 0.0, 0.0),
            Make::Pole => s(AMBER, 1.0, 9.0, 0.0, 0.2),
            Make::Eye => s(FIRES, 1.6, 24.0, 0.0, 0.7),
            Make::Crown => s(FIRES, 2.6, 40.0, 0.0, 1.0),
            Make::Flare => s(FIRES, 1.8, 30.0, 0.0, 1.0),
        }
    }
    /// What it is made of. (What it throws into the room in the game's own light stands with the block: `world/block.rs`.)
    pub fn block(self, kuro: bool) -> State {
        match self {
            Make::Down => st(EMBER, shape::CEIL),
            Make::Cold => st(LED_BLUE, shape::CEIL),
            Make::Stair | Make::Strip => st(LED_WHITE, shape::CEIL),
            Make::Landing | Make::Door => LED_WHITE,
            Make::Number | Make::Lip => NEON_BAR_AMBER,
            Make::Brazier => st(EMBER, shape::POST),
            Make::Bed | Make::Pole | Make::Eye | Make::Crown | Make::Flare => EMBER,
            Make::Crack => MAGMA,
            Make::Tube => st(LAMP_TUBE, shape::SLAB_TOP),
            Make::Bulb => st(LAMP_WARM, shape::SLAB_TOP),
            Make::Letters => if kuro { NEON_BAR_AMBER } else { LAMP_WARM },
        }
    }
}

/// One light. (A word, a number, a pit full of embers is one, of many blocks.)
#[derive(Clone, Debug)]
pub struct Lamp {
    pub make: Make,
    /// the floor it lights; and which machine it belongs to, if it belongs to one
    pub floor: i32,
    pub of: &'static str,
    /// the middle of what glows, in the house's own room, and which way it looks (nought: all round)
    pub at: Vec3,
    pub way: Vec3,
    pub shine: Shine,
    pub blocks: Vec<(IVec3, State)>,
    pub why: &'static str,
}

/// The lamps of a machine, in its own room: to the right hand of whoever looks at it, how high, and how far out from its middle (-) to the gallery. `""` stands for every machine in a bay that is not named here.
const OVER: &[(&str, &[(Make, [f32; 3], &str)])] = &[
    ("", &[(Make::Down, [0.0, 5.4, -2.0], "whoever hangs at the dock is to be seen"), (Make::Down, [0.0, 5.4, -4.6], "whoever stands at the rail is to see it")]),
];
/// Where heads are kept, all of it is cold.
const HEADS: i32 = -21;
/// The corners between the bays, where whoever is waiting stands about: on every floor.
const CORNERS: [&[(i32, i32)]; 2] = [&[(5, 6), (26, 8), (26, 31)], &[(5, 5), (22, 25), (5, 27)]];
/// The baskets of embers in the foundry, and why each of them stands where it does: the floor, x and z.
const BASKETS: [&[(i32, i32, i32, &str)]; 2] = [
    &[
        (-40, 8, 15, "the lever of the jaws"), (-40, 8, 23, "the lever of the shredder"), (-40, 13, 8, "the lever of the book"), (-40, 21, 8, "the lever of the mangle"), (-40, 26, 16, "the lever of the cuber"),
        (-40, 5, 2, "the end of the deck, by the stair"), (-40, 23, 2, "the end of the deck"), (-40, 29, 8, "the way to the hoist"), (-40, 27, 28, "the way to the far stair"),
        (-47, 8, 27, "the lever of the furnace"), (-47, 22, 26, "the lever of the ladle"), (-47, 16, 28, "the lever of the wheel"), (-47, 28, 28, "the lever of the forge"), (-47, 22, 10, "the lever of the mason"),
        (-47, 15, 13, "the lever of the magnet"), (-47, 10, 4, "the way in from the stair"), (-47, 4, 34, "behind the furnace"), (-47, 16, 34, "the way along the south side"), (-47, 22, 34, "the way along the south side"),
        (-47, 28, 34, "the way in from the far stair"),
    ],
    &[
        (-35, 5, 2, "the end of the deck, by the stair"), (-35, 22, 24, "the way in from the far stair"),
        (-41, 6, 13, "the lever of the jaws"), (-41, 6, 20, "the lever of the shredder"), (-41, 14, 8, "the lever of the mangle"), (-41, 20, 10, "the way to the hoist"), (-41, 20, 19, "the lever of the cuber"),
        (-41, 5, 2, "the end of the deck, by the stair"), (-41, 22, 30, "the way in from the far stair"),
        (-47, 4, 4, "the way in from the stair"), (-47, 12, 11, "the lever of the magnet"), (-47, 18, 19, "the lever of the wheel"), (-47, 16, 23, "the lever of the ladle"), (-47, 8, 25, "the lever of the furnace"),
        (-47, 16, 25, "the lever of the forge"),
    ],
];

/// The whole list for one house, 0 the municipal one, 1 the black one.
pub fn lamps(house: u8) -> &'static [Lamp] {
    static BOTH: [OnceLock<Vec<Lamp>>; 2] = [const { OnceLock::new() }; 2];
    let n = house.min(1);
    BOTH[n as usize].get_or_init(|| { let mut l = List { h: super::house(n), v: vec![] }; l.below(); l.fires(); l.front(); l.v })
}
struct List {
    h: &'static House,
    v: Vec<Lamp>,
}
impl List {
    fn add(&mut self, make: Make, floor: i32, of: &'static str, way: Vec3, cells: impl IntoIterator<Item = (i32, i32, i32, State)>, why: &'static str) {
        let blocks: Vec<(IVec3, State)> = cells.into_iter().map(|(x, y, z, s)| (IVec3::new(x, y, z), s)).collect();
        if blocks.is_empty() { return; }
        // (a plate under a ceiling glows at the top of its cell)
        let mid = |s: State| if matches!(meta(s) & 31, shape::CEIL) { 0.8 } else if meta(s) & 31 == shape::SLAB_TOP { 0.6 } else { 0.5 };
        let at = blocks.iter().map(|(c, s)| c.as_vec3() + Vec3::new(0.5, mid(*s), 0.5)).sum::<Vec3>() / blocks.len() as f32;
        self.v.push(Lamp { make, floor, of, at, way, shine: make.shine(self.h.kuro), blocks, why });
    }
    /// One that is one block, as its make has it.
    fn one(&mut self, make: Make, floor: i32, of: &'static str, (x, y, z): (i32, i32, i32), why: &'static str) {
        let b = make.block(self.h.kuro);
        let way = if matches!(meta(b) & 31, shape::CEIL | shape::SLAB_TOP) { Vec3::NEG_Y } else { Vec3::ZERO };
        self.add(make, floor, of, way, [(x, y, z, b)], why);
    }

    // ---------------------------------------------------------------- under the ground

    fn below(&mut self) {
        let h = self.h;
        let l = layout(h.number());
        for f in &h.decks[1..] {
            let warm = |m: Make| if m == Make::Down && *f == HEADS { Make::Cold } else { m };
            // ---- over the bays: what is in them says what it wants
            for b in h.bays {
                let m = l.machines.iter().find(|m| m.floor as i32 == *f && m.bay == b.n && !m.make.is_empty());
                let id = m.map_or("", |m| m.id);
                let list = OVER.iter().find(|o| !id.is_empty() && o.0 == id).or(OVER.iter().find(|o| o.0.is_empty())).map_or(&[][..], |o| o.1);
                let at = stands(b.mid, *f as f32 + 1.0, b.dir);
                for (make, q, why) in list { let p = at.transform_point3(Vec3::from(*q)).floor().as_ivec3(); self.one(warm(*make), *f, id, (p.x, p.y, p.z), why); }
            }
            for (x, z) in CORNERS[h.number() as usize] { self.one(warm(Make::Down), *f, "", (*x, f + 6, *z), "whoever is waiting stands about here"); }
            // ---- where the stairs come up
            for i in 0..2 { for (y, x, z) in landings(h, i) { if y == *f { self.one(Make::Stair, y, "", (if x > h.w / 2 { x - 1 } else { x + 1 }, y + 6, z[0]), "here is the stair"); } } }
            // ---- which floor it is
            for i in 0..2 {
                let (r, from) = h.stairs[i];
                let x = if from == N { r.2 + 1 } else { r.0 - 1 };
                let door = landings(h, i).into_iter().find(|d| d.0 == *f).map_or(r.1, |d| d.2[0]);
                let m = if *f == HEADS { LED_BLUE } else { Make::Number.block(h.kuro) };
                self.add(Make::Number, *f, "", way(if from == N { E } else { W }), super::figures(*f, (x, f + 1, if door < (r.1 + r.3) / 2 { r.3 - 3 } else { r.1 + 3 }), if from == N { E } else { W }).into_iter().map(|(x, y, z)| (x, y, z, m)), "one is to know how deep one is");
            }
        }
        for i in 0..2 { for (y, z) in ends(h.stairs[i].0, h.stairs[i].1, &h.heights()) {
            // on the landing itself, in the wall behind it
            let (r, zb) = (h.stairs[i].0, if z == h.stairs[i].0.1 { z - 1 } else { z + 1 });
            if y >= 0 { continue; }
            let (z, s) = if zb > 0 && zb < h.d - 1 { (zb, Make::Landing.block(h.kuro)) } else { (z, st(Make::Landing.block(h.kuro), shape::PLATE + if zb <= 0 { N } else { S } as u16)) };
            self.add(Make::Landing, y, "", Vec3::ZERO, [(r.0, y + 3, z, s)], "nobody is to break their neck");
        } }
    }
    fn fires(&mut self) {
        let h = self.h;
        for (f, x, z, why) in BASKETS[h.number() as usize] { self.one(Make::Brazier, *f, "", (*x, f + 2, *z), why); }
        // ---- the pit
        let r = h.pit();
        let f = h.hall;
        self.add(Make::Bed, f, "", Vec3::Y, (r.1..=r.3).flat_map(|z| (r.0..=r.2).map(move |x| (x, f - 3, z, if hash01(4, &[x as i64, z as i64]) < 0.55 { EMBER } else { MAGMA }))), "the fire that never goes out");
        // ---- the stack: where it has cracked one sees that it is alight, floor by floor
        for f in h.decks {
            let v: Vec<_> = super::cracks(h, *f).into_iter().map(|(x, y, z)| (x, y, z, Make::Crack.block(h.kuro))).collect();
            self.add(Make::Crack, *f, "furnace", Vec3::ZERO, v, "the stack has cracked");
        }
    }

    // ---------------------------------------------------------------- what one sees from the street

    fn front(&mut self) {
        let h = self.h;
        let k = h.kuro;
        let (n, down) = (way(N), Vec3::NEG_Y);
        let ((x0, z0, x1, z1), l) = (h.intake, h.lane);
        // ================ the Intake
        for (z, why) in [(z0 + 2, "the lane, and whoever is brought along it"), (z0 + 4, "the scales, and the counter")] { self.add(Make::Strip, 0, "weigh", down, (x0 + 2..x1 - 1).filter(|x| x % 4 != 1).map(|x| (x, 5, z, Make::Strip.block(k))), why); }
        if k { for z in [z0, z1] { self.add(Make::Lip, 0, "weigh", Vec3::ZERO, (l.0 - 1..=l.2 + 1).map(|x| (x, 5, z, NEON_BAR_AMBER)), if z == z0 { "here they are brought in" } else { "here they go through the wall" }); } }
        self.add(Make::Door, 0, "", n, [h.door, h.door + 1].map(|x| (x, 4, z0, LED_WHITE)), "the door for people");
        self.add(Make::Letters, 0, "weigh", n, super::street::written(h, "IN").into_iter().map(|(x, y, z)| (x, y, z, LED_WHITE)), "it says so");
        for x in [x0 + 3, x1 - 3] { self.one(Make::Strip, 6, "", (x, 10, z0 + 3), "one window of the office is lit all night"); }
        // ================ the Store
        let (x0, z0, x1, z1) = h.store;
        self.add(Make::Strip, 0, "store", down, (z0 + 2..=z1 - 2).step_by(3).map(|z| (x0 + 3, 9, z, Make::Strip.block(k))), "the faces in the racks along the wall");
        self.add(Make::Strip, 0, "store", down, (x0 + 3..x1 - 1).step_by(3).map(|x| (x, 9, z1 - 3, Make::Strip.block(k))), "the faces in the racks behind the counter");
        for (x, z) in [(x0 + 3, z0 + 3), (x0 + 5, z0 + 6), (x1 - 3, z0 + 7)] { self.one(Make::Tube, 0, "store", (x, 5, z), "the shop is open"); }
        self.add(Make::Letters, 0, "store", n, super::street::written(h, if k { "USED" } else { "BUY" }).into_iter().map(|(x, y, z)| (x, y, z, Make::Letters.block(k))), "it says so");
        // ================ the yard: the head of the staff's stair, whoever watches it, the gate
        self.one(Make::Stair, 0, "", (1, 4, 9), "here is the stair");
        if k {
            self.one(Make::Strip, 10, "", (2, 12, 5), "whoever is on watch");
            self.add(Make::Lip, 0, "yard", n, (1..h.intake.0).filter(|x| x % 2 == 0).map(|x| (x, 6, 2, NEON_BAR_AMBER)), "here is the gate");
        } else {
            self.one(Make::Stair, 0, "", (3, 4, 7), "whoever is on watch");
        }
        self.one(Make::Pole, 0, "yard", (h.hut.0 - 1, 7, (h.fire.1 - h.fire.2) as i32 - 1), "the hole in the yard");
        // ================ behind the shop, over the benches
        let x = h.w - 4;
        for z in if k { [14, 17, 20] } else { [15, 18, 22] } { self.one(Make::Bulb, 0, "", (x, 5, z), "somebody goes through what is left over by hand"); }
        // ================ what burns
        self.add(Make::Eye, 20, "", n, super::street::pupil(h), "what burns down there shows in the front");
        self.add(Make::Crown, 40, "furnace", Vec3::Y, super::street::crown(h), "the stack");
        for (x, z, _, y) in super::street::flares(h) { self.add(Make::Flare, *y, "", Vec3::Y, [(*x, y + 1, *z, EMBER)], "gas that nobody pays for"); }
    }
}

/// Put them up, where there is room for them.
pub(super) fn hang(k: &mut Work, h: &House) {
    for l in lamps(h.number()) { for (c, s) in &l.blocks {
        let over = |k: &Work| full_opaque(k.c.get(c.x, c.y + 1, c.z));
        let room = match l.make {
            Make::Down | Make::Cold => k.free(c.x, c.y, c.z) && over(k),
            Make::Stair if l.floor < 0 => k.free(c.x, c.y, c.z),
            // (on a foot)
            Make::Brazier => { let free = full_opaque(k.c.get(c.x, c.y - 2, c.z)) && (-1..=1).all(|y| k.free(c.x, c.y + y, c.z)); if free { k.put(c.x, c.y - 1, c.z, st(STEEL_DARK, shape::POST)); } free }
            _ => true,
        };
        if room { k.put(c.x, c.y, c.z, *s); }
    } }
}
