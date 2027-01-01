//! Every light there is in the two houses, out of one table: what it is, where, what colour, how strong, how far it reaches, and why it is there. Nothing else in either of them glows, apart from
//! machines and furniture, who bring their own.
//!
//! Three things are said about each. **What it is** ([`Make`]): that gives the block it is made of, by which one sees one's feet in the game's own light ([`Make::block`]), and what the picture makes of
//! it, colour, strength, reach, the width of its cone, how much it wavers ([`Make::shine`]). **Where**: in the room of whatever it belongs to, a machine, a stair, a street front, so that it moves with
//! that ([`OVER`], [`CORNERS`], [`BASKETS`], `front`). And **why**: whoever cannot say why a lamp is there takes it down. Few lamps, and black between them.
//!
//! Below the street no block glows but the fire itself and the numbers of the floors. What hangs there are lamps as things ([`Lamp::fixture`], `bloom_mill/src/lights.rs`): the picture draws them, lets them
//! swing, turns them up when somebody is brought and down again afterwards. Of such a one there is only its light in the blocks ([`LAMPLIGHT`]), so that whoever walks about there sees by it.
//!
//! [`lamps`] is the whole list for one house, in the house's own room, always the same; `hang` puts the blocks up when everything else has been drawn, and leaves out what has no room (a test says which).

use super::course::{busy, layout, Machine};
use super::numbers::*;
use super::{ends, grow, landings, platforms, within};
use crate::civ::canvas::*;
use crate::civ::own::kit::Work;
use crate::rng::hash01;
use crate::world::block::*;
use bloom_mill::lights::Fixture;
use glam::{Affine3A, IVec3, Quat, Vec3};
use rustc_hash::FxHashSet;
use std::sync::OnceLock;

/// What sort of light it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    /// over whoever is worked on in a machine: which lamp that is says the machine ([`over`])
    Over,
    /// at the door of a stair, and in the wall over its landings: behind bars
    Stair,
    Landing,
    /// under the ceiling over the head of the staff's stair, in the yard
    Watch,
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
    /// what burns down there, and shows in the front: an eye in the gable, or a slit from the ground to the roof; and in the tall windows of the hall
    Eye,
    Panes,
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
const CARBIDE: [f32; 3] = [0.86, 0.95, 1.0];

impl Make {
    pub fn shine(self, kuro: bool) -> Shine {
        let s = |hue, strong, far, wide, wavers| Shine { hue, strong, far, wide, wavers };
        match self {
            Make::Over => s(if kuro { CARBIDE } else { AMBER }, 1.0, 9.0, 0.7, 0.0),
            Make::Stair | Make::Landing => s(if kuro { [1.0, 0.10, 0.045] } else { AMBER }, 0.45, 5.0, 0.0, 0.0),
            Make::Watch => s(CARBIDE, 0.6, 5.0, 0.5, 0.0),
            Make::Number => s(if kuro { CARBIDE } else { AMBER }, 0.35, 4.0, 0.0, 0.0),
            Make::Brazier => s(FIRES, 0.9, 7.0, 0.0, 0.8),
            Make::Bed => s(FIRES, 2.4, 42.0, 0.0, 1.0),
            Make::Crack => s(FIRES, 0.3, 3.5, 0.0, 0.6),
            Make::Strip => s(CARBIDE, 0.7, 6.0, 0.9, 0.0),
            Make::Tube => s(CARBIDE, 0.7, 6.0, 0.7, 0.0),
            Make::Bulb => s(AMBER, 0.9, 6.0, 0.6, 0.0),
            Make::Door => s(CARBIDE, 0.6, 5.0, 0.6, 0.0),
            Make::Lip => s(AMBER, 0.5, 4.0, 0.0, 0.0),
            Make::Letters => s([1.0, 0.16, 0.06], 0.8, 9.0, 0.0, 0.1),
            Make::Pole => s(AMBER, 1.0, 9.0, 0.0, 0.2),
            Make::Eye => s(FIRES, 1.6, 24.0, 0.0, 0.7),
            Make::Panes => s(FIRES, 0.5, 9.0, 0.0, 0.5),
            Make::Crown => s(FIRES, 2.6, 40.0, 0.0, 1.0),
            Make::Flare => s(FIRES, 1.8, 30.0, 0.0, 1.0),
        }
    }
    /// What it is made of. (What it throws into the room in the game's own light stands with the block: `world/block.rs`.)
    pub fn block(self, kuro: bool) -> State {
        match self {
            Make::Over | Make::Stair | Make::Landing | Make::Brazier => LAMPLIGHT,
            Make::Watch | Make::Strip => st(LED_WHITE, shape::CEIL),
            Make::Door => LED_WHITE,
            Make::Number => if kuro { NEON_BAR_WHITE } else { NEON_BAR_AMBER },
            Make::Lip => NEON_BAR_AMBER,
            Make::Bed | Make::Pole | Make::Eye | Make::Crown | Make::Flare => EMBER,
            Make::Crack => MAGMA,
            Make::Tube => st(LAMP_TUBE, shape::SLAB_TOP),
            Make::Bulb => st(LAMP_WARM, shape::SLAB_TOP),
            Make::Letters => TUBE_I,
            Make::Panes => PANES_LIT,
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
    /// a lamp as a thing: which, and where it is screwed on (that is over it; what it is there for is behind it, down there), or where it stands
    pub fixture: Option<(Fixture, Affine3A)>,
}

/// Which lamp hangs over a machine, and why.
pub(in crate::civ::own) fn over(make: &str, kuro: bool) -> (Fixture, &'static str) {
    let plain = if kuro { Fixture::Carbide } else { Fixture::Shade };
    match make {
        // (here something is taken off somebody, or out of them: as light as day, and there without mercy)
        "undoer" | "header" => (Fixture::Eyes, "whoever takes somebody apart has to see what they are doing"),
        "exam" | "wipe" => (Fixture::Eyes, "whoever looks into somebody's head wants light for it"),
        "interview" => (Fixture::Eyes, "whoever is asked has the light in their face"),
        // (these two have light of their own, more than enough: only the lever has a lamp)
        "lamps" | "copyist" => (Fixture::Cage, "the lever"),
        "receive" => (plain, "whoever comes off the plate is to be seen coming"),
        "vault" => (plain, "the faces in the wall"),
        "hopper" => (plain, "whoever goes over the rim"),
        "porter" | "magpie" | "locks" => (plain, "whoever has something taken off them is to be seen, by those who come after them as well"),
        "broker" => (plain, "whoever says what a thing is worth holds it to the light"),
        _ => (plain, "whoever hangs there is to be seen"),
    }
}
/// Those of the row behind the Intake that have no light of their own (whoever stands in the tremble is lit by it); and where in its own room the lamp hangs over each of them: before whoever stands there, higher than
/// anybody reaches.
const ROW: [&str; 4] = ["porter", "magpie", "locks", "broker"];
const UNDER: [f32; 3] = [0.0, 5.35, -1.75];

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
        (-41, 6, 13, "where the throat of the hopper comes down"), (-41, 19, 13, "the lever of the jaws"), (-41, 6, 20, "the lever of the shredder"), (-41, 14, 8, "the lever of the mangle"), (-41, 20, 10, "the way to the hoist"), (-41, 20, 19, "the lever of the cuber"),
        (-41, 5, 2, "the end of the deck, by the stair"), (-41, 24, 21, "the way in from the far stair"),
        (-47, 4, 4, "the way in from the stair"), (-47, 12, 11, "the lever of the magnet"), (-47, 18, 19, "the lever of the wheel"), (-47, 16, 23, "the lever of the ladle"), (-47, 8, 25, "the lever of the furnace"),
        (-47, 16, 25, "the lever of the forge"),
    ],
];

/// Where a lamp hangs in the rooms down there that belong to no machine ([`List::rooms`]): the floor, about where on it, is it a bulb over a bench, and why.
const ROOMS: [&[(i32, f32, f32, bool, &str)]; 2] = [
    &[
        (-7, 13.5, 32.5, true, "here the staff hang up their coats"), (-14, 13.5, 33.2, true, "here they mend one another"), (-14, 11.3, 33.2, true, "and here they look what is the matter with one of them"),
        (-21, 13.5, 33.0, true, "here heads are read to"),
    ],
    &[(-21, 14.5, 4.4, false, "the hatch where heads come in that come alone")],
];

/// The whole list for one house, 0 the municipal one, 1 the black one. (Those of the two great ones are written down elsewhere: `civ/own/great/lamps.rs`.)
pub fn lamps(house: u8) -> &'static [Lamp] {
    if bloom_mill::plan::is_great(house) { return crate::civ::own::great::lamps::lamps(house); }
    static BOTH: [OnceLock<Vec<Lamp>>; 2] = [const { OnceLock::new() }; 2];
    let n = house.min(1);
    BOTH[n as usize].get_or_init(|| { let (h, walls) = (super::house(n), walls(n)); let walked = super::course::on_foot(h, &walls, layout(n)).into_iter().collect(); let mut l = List { h, v: vec![], walls, walked }; l.below(); l.fires(); l.rooms(); l.gloom(); l.front(); l.row(); l.v })
}
/// Where the chain goes up through the shaft on which pots of slag hang (`bloom_mill::lights::pot`): the middle of the wheel at its top, and how many metres under that the other one is. So much goes to and fro in
/// a shaft that there is hardly a place in it where nothing crosses from the pit to the lid: it goes up where there is the longest way up without anything in it, as near to the middle as that is. Nothing, if
/// no way is long enough to be worth a chain.
pub fn slag(house: u8) -> Option<(Vec3, f32)> {
    if bloom_mill::plan::is_great(house) { return None; }
    static BOTH: [OnceLock<Option<(Vec3, f32)>>; 2] = [const { OnceLock::new() }; 2];
    let n = house.min(1);
    *BOTH[n as usize].get_or_init(|| {
        use bloom_mill::lights::{BEFORE, RUNS};
        let h = super::house(n);
        let full = busy(n);
        let (low, top) = (h.hall + 3, h.lid - 2);
        let mid = Vec3::new((h.sh.0 + h.sh.2 + 1) as f32 * 0.5, 0.0, (h.sh.1 + h.sh.3 + 1) as f32 * 0.5);
        // (as wide as two pots beside one another, and a hand's breadth)
        let wide = RUNS * 0.5 + 0.62;
        let mut best: Option<(f32, Vec3, f32)> = None;
        for i in -14..=14 { for j in -18..=18 {
            let c = mid + Vec3::new(i as f32 * 0.25, 0.0, j as f32 * 0.25);
            let (x0, x1, z0, z1) = ((c.x - wide).floor() as i32, (c.x + wide).floor() as i32, (c.z - 0.30).floor() as i32, (c.z + BEFORE + 0.62).floor() as i32);
            if x0 <= h.sh.0 || x1 >= h.sh.2 || z0 <= h.sh.1 || z1 >= h.sh.3 { continue; }
            let clear = |y: i32| (z0..=z1).all(|z| (x0..=x1).all(|x| !full.contains(&IVec3::new(x, y, z))));
            let mut from = low;
            for y in low..=top + 1 {
                if y <= top && clear(y) { continue; }
                // (from here down to there; and what it is worth: how long it is, less a little for how far it is from the middle)
                let long = (y - from) as f32 - 3.4;
                let worth = long - c.distance(mid) * 0.5;
                if long > 9.0 && best.is_none_or(|b| worth > b.0) { best = Some((worth, c.with_y(y as f32 - 1.3), long)); }
                from = y + 1;
            }
        } }
        best.map(|b| (b.1, b.2))
    })
}
/// The house before anything has been cut and before any lamp hangs in it: for whoever wants to know where there is a wall.
fn walls(n: u8) -> Canvas {
    use crate::civ::own::machina::{RECLAIM_YARD, RECYCLER};
    use crate::civ::style::{style_as, KURO, METRO};
    let h = super::house(n);
    let (arch, culture) = if n == 1 { (RECLAIM_YARD, KURO) } else { (RECYCLER, METRO) };
    let o = crate::civ::plan::Order { arch, culture, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
    let mut r = crate::rng::Rng::new(5);
    let style = style_as(culture, 2, 0, 3);
    let mut k = Work::new(&o, &style, h.w, h.d, &mut r);
    super::bare(&mut k, h, layout(n));
    std::mem::replace(&mut k.c, Canvas::new(1, 1, 1, 1))
}
struct List {
    h: &'static House,
    v: Vec<Lamp>,
    walls: Canvas,
    /// where people go by on their way from the street to a desk
    walked: FxHashSet<(i32, i32, i32)>,
}
impl List {
    fn add(&mut self, make: Make, floor: i32, of: &'static str, way: Vec3, cells: impl IntoIterator<Item = (i32, i32, i32, State)>, why: &'static str) {
        let blocks: Vec<(IVec3, State)> = cells.into_iter().map(|(x, y, z, s)| (IVec3::new(x, y, z), s)).collect();
        if blocks.is_empty() { return; }
        // (a plate under a ceiling glows at the top of its cell)
        let mid = |s: State| if matches!(meta(s) & 31, shape::CEIL) { 0.8 } else if meta(s) & 31 == shape::SLAB_TOP { 0.6 } else { 0.5 };
        let at = blocks.iter().map(|(c, s)| c.as_vec3() + Vec3::new(0.5, mid(*s), 0.5)).sum::<Vec3>() / blocks.len() as f32;
        self.v.push(Lamp { make, floor, of, at, way, shine: make.shine(self.h.kuro), blocks, why, fixture: None });
    }
    /// A lamp as a thing, screwed on there (or standing there): its light is in the cell in which it burns.
    fn thing(&mut self, make: Make, floor: i32, of: &'static str, is: Fixture, hook: Affine3A, why: &'static str) {
        let deep = match is { Fixture::Hood => -2.3, Fixture::Basket => 1.5, Fixture::Cage => -0.22, _ => -0.42 };
        let at = hook.transform_point3(Vec3::Y * deep);
        let way = if is == Fixture::Basket { Vec3::ZERO } else { hook.transform_vector3(Vec3::NEG_Y) };
        self.v.push(Lamp { make, floor, of, at, way, shine: make.shine(self.h.kuro), blocks: vec![(at.floor().as_ivec3(), LAMPLIGHT)], why, fixture: Some((is, hook)) });
    }
    /// One that hangs from a ceiling at that height, over the middle of that cell; `turn` degrees round, with whoever it is there for behind it.
    fn hangs(&mut self, make: Make, floor: i32, of: &'static str, is: Fixture, (x, top, z): (i32, i32, i32), turn: f32, why: &'static str) {
        self.thing(make, floor, of, is, Affine3A::from_rotation_translation(Quat::from_rotation_y(turn.to_radians()), Vec3::new(x as f32 + 0.5, top as f32, z as f32 + 0.5)), why);
    }
    /// How high the ceiling is over a place under the ground, if there is one to screw something to: the floor above, or a deck that hangs in the foundry.
    fn ceiling(&self, p: Vec3) -> Option<f32> {
        let h = self.h;
        let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
        let hole = |r: crate::civ::own::kit::Rect| within(r, x, z);
        let stack = (p.x - h.fire.0).hypot(p.z - h.fire.1) < h.fire.2 + 0.6;
        if x < 1 || z < 1 || x > h.w - 2 || z > h.d - 2 || hole(h.hoist) || hole(h.riser) || h.stairs.iter().any(|(r, _)| hole((r.0 - 1, r.1 - 1, r.2 + 1, r.3 + 1))) { return None; }
        let low = *h.decks.last().unwrap();
        if p.y > low as f32 { return h.decks.iter().map(|d| *d as f32).filter(|d| *d > p.y).reduce(f32::min).filter(|_| !hole(h.sh) && !stack); }
        h.hung.iter().filter(|d| **d as f32 > p.y + 2.0 && platforms(h, **d).iter().any(|r| hole(*r))).map(|d| *d as f32).reduce(f32::min).or((!hole(h.sh) && !stack).then_some(low as f32))
    }
    /// Is there room for it, hanging from there? (Nothing that goes by, and nobody who stands somewhere, has to look out for it.)
    fn room(&self, is: Fixture, q: Vec3) -> bool {
        let full = busy(self.h.number());
        let n = (is.long() / 0.5).ceil() as i32;
        [(0.0f32, 0.0f32), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(x, z)| {
            let e = q + Vec3::new(x * is.broad(), 0.0, z * is.broad());
            self.ceiling(e - Vec3::Y * 0.5) == Some(q.y) && (0..=n).all(|i| { let c = (e - Vec3::Y * (0.05 + (i as f32 * 0.5).min(is.long()))).floor().as_ivec3(); !full.contains(&c) && matches!(self.walls.get(c.x, c.y, c.z), AIR) })
        })
    }
    /// The lamp over a machine: as near as may be to where one stands who sees the face of whoever is in it, and turned to them.
    fn over_it(&mut self, m: &Machine) {
        let kuro = self.h.kuro;
        let (is, why) = over(m.make, kuro);
        let down = (m.floor as i32) < *self.h.decks.last().unwrap();
        let tries: &[(f32, f32)] = if is == Fixture::Cage { &[(-2.7, -3.0), (-2.4, -3.2), (-2.0, -3.0), (-1.6, -3.0), (-2.7, -2.2), (2.7, -3.0)] }
            else if down { &[(0.0, -1.7), (0.0, -2.6), (-1.2, -2.2), (1.2, -2.2), (-2.2, -2.4), (2.2, -2.4), (0.0, -3.6), (-1.8, -3.6), (1.8, -3.6), (-3.0, -1.4), (3.0, -1.4), (-3.4, -3.4), (3.4, -3.4), (0.0, 1.6), (0.0, -5.0)] }
            else { &[(0.0, -2.5), (-0.7, -2.5), (0.7, -2.5), (-1.3, -2.6), (1.3, -2.6), (0.0, -3.2), (-1.0, -3.3), (1.0, -3.3), (0.0, -1.9), (-1.9, -2.7), (1.9, -2.7), (0.0, -3.9), (-2.4, -3.4), (2.4, -3.4)] };
        // (the wall of heads is as long as two bays, and has two)
        let shift: &[f32] = if m.make == "vault" { &[-2.8, 2.8] } else { &[0.0] };
        for s in shift {
            // (and if there is something in the way at all of these, wherever there is nothing, the nearest to where it ought to hang)
            let (x0, z0) = tries[0];
            let mut more: Vec<(f32, f32)> = (-11..=11).flat_map(|i| (-14..=3).map(move |j| (i as f32 * 0.3, j as f32 * 0.3 - 0.6))).collect();
            more.sort_by(|a, b| (a.0 - x0).hypot(a.1 - z0).total_cmp(&(b.0 - x0).hypot(b.1 - z0)));
            let found = tries.iter().chain(&more).find_map(|(x, z)| {
                let q = m.spot([x + s, 0.5, *z]);
                let top = self.ceiling(q)?;
                // (far over it a bell on a chain, that sends its light down there)
                let is = if down && top - q.y > 6.7 { Fixture::Hood } else { is };
                self.room(is, q.with_y(top)).then_some((is, q.with_y(top), *x))
            });
            if let Some((is, q, x)) = found {
                let turn = if is == Fixture::Hood { Quat::IDENTITY } else { Quat::from_rotation_y((-x / 2.4f32).atan().clamp(-0.6, 0.6)) };
                self.thing(Make::Over, m.floor as i32, m.id, is, Affine3A { translation: q.into(), ..m.at } * Affine3A::from_quat(turn), why);
            }
        }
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
        // ---- over whoever is worked on
        for m in l.machines.iter().filter(|m| !m.make.is_empty() && m.floor < 0) { self.over_it(m); }
        // ---- where the stairs come up: over the head of whoever comes out
        for i in 0..2 { for (y, x, z) in landings(h, i) {
            if y >= 0 { continue; }
            let out = if x > h.w / 2 { -1 } else { 1 };
            let mid = (z[0] + z[1] + 1) as f32 * 0.5;
            let hook = if h.decks.contains(&y) { Affine3A::from_translation(Vec3::new((x + out) as f32 + 0.5, y as f32 + 7.0, z[0] as f32 + 0.5)) } else {
                // (in the wall, where there is no ceiling)
                Affine3A::from_rotation_translation(Quat::from_rotation_z(out as f32 * 1.32), Vec3::new(if out > 0 { x as f32 + 1.0 } else { x as f32 }, y as f32 + 5.55, mid))
            };
            self.thing(Make::Stair, y, "", Fixture::Cage, hook, "here is the stair");
        } }
        for f in &h.decks[1..] {
            // ---- which floor it is
            for i in 0..2 {
                let (r, from) = h.stairs[i];
                let x = if from == N { r.2 + 1 } else { r.0 - 1 };
                let door = landings(h, i).into_iter().find(|d| d.0 == *f).map_or(r.1, |d| d.2[0]);
                let m = Make::Number.block(h.kuro);
                self.add(Make::Number, *f, "", way(if from == N { E } else { W }), super::figures(*f, (x, f + 1, if door < (r.1 + r.3) / 2 { r.3 - 3 } else { r.1 + 3 }), if from == N { E } else { W }).into_iter().map(|(x, y, z)| (x, y, z, m)), "one is to know how deep one is");
            }
        }
        for i in 0..2 { for (y, z) in ends(h.stairs[i].0, h.stairs[i].1, &h.rests()) {
            // on the wall behind the landing, a little over one's head: never over the flight, where it would hang before somebody's eyes
            let r = h.stairs[i].0;
            if y >= 0 { continue; }
            let first = z * 2 < r.1 + r.3;
            let hook = Affine3A::from_rotation_translation(Quat::from_rotation_x(if first { -1.30 } else { 1.30 }), Vec3::new((r.0 + r.2 + 1) as f32 * 0.5, y as f32 + 3.75, if first { z as f32 } else { z as f32 + 1.0 }));
            self.thing(Make::Landing, y, "", Fixture::Cage, hook, "nobody is to break their neck");
        } }
    }
    /// The row behind the Intake stands in a hall fifteen metres high, and there is no ceiling to hang anything from: over each of the five hangs a lamp on a chain that comes out of the dark ([`chains`]).
    fn row(&mut self) {
        let h = self.h;
        for m in layout(h.number()).machines.iter().filter(|m| ROW.contains(&m.id)) {
            let (is, why) = over(m.make, h.kuro);
            let q = m.spot(UNDER);
            self.thing(Make::Over, m.floor as i32, m.id, is, Affine3A { translation: q.into(), ..m.at }, why);
        }
    }
    /// The square nearest to one down there on which something can stand and be in nobody's way: a whole floor under it, nothing that goes by, no machine and nobody's desk there or right beside it.
    fn ground(&self, f: i32, x: i32, z: i32) -> Option<(i32, i32)> {
        let h = self.h;
        let full = busy(h.number());
        let floor = |x: i32, z: i32| x > 0 && z > 0 && x < h.w - 1 && z < h.d - 1 && !full.contains(&IVec3::new(x, f, z)) && !h.stairs.iter().any(|(r, _)| within((r.0 - 2, r.1 - 1, r.2 + 2, r.3 + 1), x, z))
            && if f == h.hall { !within(grow(h.pit(), 1), x, z) } else { platforms(h, f).iter().any(|r| within(*r, x, z)) && !within(h.hoist, x, z) && !within(h.riser, x, z) };
        let air = |x: i32, y: i32, z: i32| self.walls.get(x, y, z) == AIR;
        let ok = |x: i32, z: i32| floor(x, z) && (1..=3).all(|y| !full.contains(&IVec3::new(x, f + y, z)) && air(x, f + y, z)) && DIR.iter().all(|(a, b)| floor(x + a, z + b)) && DIR.iter().filter(|(a, b)| (1..=2).all(|y| !full.contains(&IVec3::new(x + a, f + y, z + b)))).count() >= 2;
        let mut near: Vec<(i32, i32)> = (-7..=7).flat_map(|a| (-7..=7).map(move |b| (a, b))).collect();
        near.sort_by_key(|(a, b)| a * a + b * b);
        // (nor does it stand where people have to go by, or beside another)
        let alone = |x: i32, z: i32| self.v.iter().all(|l| l.make != Make::Brazier || l.floor != f || (l.at.x - x as f32 - 0.5).hypot(l.at.z - z as f32 - 0.5) > 1.6);
        // (if there is nothing else, where they do go by, but have room to go round it)
        let round = |x: i32, z: i32| (-1..=1).flat_map(|a| (-1..=1).map(move |b| (x + a, z + b))).filter(|(x, z)| floor(*x, *z) && (1..=2).all(|y| !full.contains(&IVec3::new(*x, f + y, *z)) && air(*x, f + y, *z))).count() >= 7;
        let near: Vec<(i32, i32)> = near.into_iter().map(|(a, b)| (x + a, z + b)).filter(|(x, z)| ok(*x, *z) && alone(*x, *z)).collect();
        near.iter().find(|(x, z)| !self.walked.contains(&(*x, f, *z))).or_else(|| near.iter().find(|(x, z)| round(*x, *z))).copied()
    }
    /// As near as may be to a place under a ceiling where there is room for such a lamp.
    fn by(&self, is: Fixture, p: Vec3) -> Option<Vec3> {
        let mut near: Vec<Vec3> = (-9..=9).flat_map(|a| (-9..=9).map(move |b| p + Vec3::new(a as f32 * 0.45, 0.0, b as f32 * 0.45))).collect();
        near.sort_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));
        near.into_iter().find(|q| self.room(is, *q))
    }
    /// The rooms where the staff see to themselves and to one another, and where heads are taken in and read to: a bulb over every bench.
    fn rooms(&mut self) {
        let k = self.h.kuro;
        let own = if k { Fixture::Carbide } else { Fixture::Shade };
        for (f, x, z, bulb, why) in ROOMS[k as usize] {
            let p = Vec3::new(*x, *f as f32 + 2.0, *z);
            let (make, is) = if *bulb { (Make::Bulb, own) } else { (Make::Stair, Fixture::Cage) };
            let Some(q) = self.ceiling(p).and_then(|top| self.by(is, p.with_y(top))) else { continue };
            self.thing(make, *f, "", is, Affine3A::from_translation(q), why);
        }
    }
    /// Whoever works a lever, and whoever looks on, has some light at least: where nothing else is near enough there stands another basket, or under a ceiling there hangs another lamp behind bars.
    fn gloom(&mut self) {
        let h = self.h;
        let l = layout(h.number());
        for m in l.machines.iter().filter(|m| !m.make.is_empty() && m.floor < 0) { for (p, why) in [(m.hand(), "whoever works it sees what they do"), (m.watch(), "whoever comes to look on sees where they stand")] {
            let p = p + Vec3::Y;
            if self.v.iter().flat_map(|l| &l.blocks).any(|(c, s)| { let q = c.as_vec3() + 0.5; let d = (q - p).abs(); d.y < 4.0 && d.x + d.y + d.z < crate::world::block::block(*s).light.0 as f32 - 4.5 }) { continue; }
            if (m.floor as i32) < *h.decks.last().unwrap() {
                let Some((x, z)) = self.ground(m.floor as i32, p.x.floor() as i32, p.z.floor() as i32) else { continue };
                self.thing(Make::Brazier, m.floor as i32, m.id, Fixture::Basket, Affine3A::from_translation(Vec3::new(x as f32 + 0.5, m.floor as f32 + 1.0, z as f32 + 0.5)), why);
                continue;
            }
            let Some(top) = self.ceiling(p) else { continue };
            if let Some(q) = self.by(Fixture::Cage, p.with_y(top)) { self.thing(Make::Stair, m.floor as i32, m.id, Fixture::Cage, Affine3A::from_translation(q), why); }
        } }
    }
    fn fires(&mut self) {
        let h = self.h;
        for (f, x, z, why) in BASKETS[h.number() as usize] {
            let Some((x, z)) = self.ground(*f, *x, *z) else { continue };
            self.thing(Make::Brazier, *f, "", Fixture::Basket, Affine3A::from_rotation_translation(Quat::from_rotation_y((x * 7 + z) as f32), Vec3::new(x as f32 + 0.5, *f as f32 + 1.0, z as f32 + 0.5)), why);
        }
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
        let n = way(N);
        let ((x0, z0, x1, z1), l) = (h.intake, h.lane);
        // (what hangs over the street: enamel in the municipal one, carbide in the other)
        let own = if k { Fixture::Carbide } else { Fixture::Shade };
        // ================ the Intake
        for x in [l.0 - 1, l.2 + 1] { self.hangs(Make::Strip, 0, "", own, (x, 6, z0 + 2), if x < l.0 { -90.0 } else { 90.0 }, "the lane, and whoever is brought along it"); }
        self.hangs(Make::Strip, 0, "weigh", own, (if k { x0 + 3 } else { x1 - 4 }, 6, z0 + 3), 0.0, "the scales, and the counter");
        if k { for z in [z0, z1] { self.add(Make::Lip, 0, "weigh", Vec3::ZERO, (l.0 - 1..=l.2 + 1).map(|x| (x, 5, z, NEON_BAR_AMBER)), if z == z0 { "here they are brought in" } else { "here they go through the wall" }); } }
        self.add(Make::Door, 0, "", n, [h.door, h.door + 1].map(|x| (x, 4, z0, LED_WHITE)), "the door for people");
        // (what it says over the opening and over the shop: tubes, or plates of enamel that need a lamp)
        let words = super::street::written(h);
        if k { self.add(Make::Letters, 0, "weigh", n, words[..6].iter().copied(), "it says so"); self.add(Make::Letters, 0, "store", n, words[6..].iter().copied(), "it says so"); }
        else { for (x, y, z, _) in [words[1], words[4], words[7], words[9]] { self.one(Make::Strip, 0, "", (x, y + 1, z - 1), "it says so, and one is to be able to read it"); } }
        for x in [x0 + 3, x1 - 3] { self.hangs(Make::Strip, 6, "", own, (x, 11, z0 + 3), 0.0, "one window of the office is lit all night"); }
        // ================ the Store
        let (x0, z0, x1, z1) = h.store;
        for z in (z0 + 4..=z1 - 2).step_by(4) { self.hangs(Make::Strip, 0, "store", own, (x0 + 3, 10, z), 90.0, "the faces in the racks along the wall"); }
        for x in (x0 + if k { 6 } else { 5 }..x1 - 1).step_by(4) { self.hangs(Make::Strip, 0, "store", own, (x, 10, z1 - 3), 180.0, "the faces in the racks behind the counter"); }
        for (x, z) in [if k { (x0 + 4, z0 + 5) } else { (x0 + 3, z0 + 3) }, (x1 - 3, z0 + 7)] { self.hangs(Make::Tube, 0, "store", own, (x, 6, z), 0.0, "the shop is open"); }
        // ================ the yard: the head of the staff's stair, whoever watches it, the gate
        self.hangs(Make::Watch, 0, "", Fixture::Cage, (1, 5, 9), 0.0, "here is the stair");
        if k {
            self.hangs(Make::Strip, 10, "", own, (2, 13, 5), 0.0, "whoever is on watch");
            self.add(Make::Lip, 0, "yard", n, (1..h.intake.0).filter(|x| x % 2 == 0).map(|x| (x, 6, 2, NEON_BAR_AMBER)), "here is the gate");
        } else {
            self.hangs(Make::Watch, 0, "", own, (3, 5, 7), 0.0, "whoever is on watch");
        }
        self.one(Make::Pole, 0, "yard", (h.hut.0 - 1, 7, (h.fire.1 - h.fire.2) as i32 - 1), "the hole in the yard");
        // ================ behind the shop, over the benches
        let x = h.w - 4;
        for z in if k { [14, 17, 20] } else { [15, 18, 22] } { self.hangs(Make::Bulb, 0, "", own, (x, 6, z), 0.0, "somebody goes through what is left over by hand"); }
        // ================ what burns
        self.add(Make::Eye, 20, "", n, super::street::pupil(h), "what burns down there shows in the front");
        for d in 0..4 {
            let (x0, z0, x1, z1) = h.hut;
            let of = |x: i32, z: i32| if z == z0 { N } else if z == z1 { S } else if x == x1 { E } else { W };
            debug_assert!(x0 < x1);
            self.add(Make::Panes, 12, "", way(d), super::street::windows(h).into_iter().filter(|q| q.3 && of(q.0, q.2) == d).map(|(x, y, z, _)| (x, y, z, PANES_LIT)), "and in the windows: they never go home in there");
        }
        self.add(Make::Crown, 40, "furnace", Vec3::Y, super::street::crown(h), "the stack");
        for (x, z, _, y) in super::street::flares(h) { self.add(Make::Flare, *y, "", Vec3::Y, [(*x, y + 1, *z, EMBER)], "gas that nobody pays for"); }
    }
}

/// The chains on which the lamps of the row hang, up to the roof of the hall.
fn chains(k: &mut Work, h: &House) {
    for l in lamps(h.number()).iter().filter(|l| ROW.contains(&l.of)) {
        let Some((_, hook)) = &l.fixture else { continue };
        let c = hook.translation.floor().as_ivec3();
        for y in c.y + 1..h.eaves + 12 { if !k.free(c.x, y, c.z) { break; } k.put(c.x, y, c.z, CHAIN); }
    }
}
/// Put them up, where there is room for them.
pub(super) fn hang(k: &mut Work, h: &House) {
    chains(k, h);
    for l in lamps(h.number()) { for (c, s) in &l.blocks {
        let room = match l.make {
            // (it stands on a foot that nobody walks through)
            Make::Brazier => { let free = stand_height(k.c.get(c.x, c.y - 2, c.z)).is_some_and(|v| v >= 0.94) && (-1..=1).all(|y| k.free(c.x, c.y + y, c.z)); if free { k.put(c.x, c.y - 1, c.z, st(STEEL_DARK, shape::THIN)); } free }
            _ => l.fixture.is_none() || k.free(c.x, c.y, c.z),
        };
        if room { k.put(c.x, c.y, c.z, *s); }
    } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There is a place in the middle of either shaft where nothing else goes by, from under the lid down to the pit: there the pots go up.
    #[test]
    fn pots_of_slag_have_a_way_up_the_shaft() {
        for house in 0..2u8 {
            let q = slag(house);
            println!("{house}: {q:?}, the shaft {:?}", super::super::house(house).sh);
            assert!(q.is_some(), "no chain goes up in house {house}");
        }
    }
    /// Whoever is worked on is seen: over every machine under the street there is a lamp; or it stands down there by the fires, or by a basket of embers, where cranes go to and fro and nothing can hang.
    #[test]
    fn over_every_machine_there_is_a_lamp() {
        let mut bad = vec![];
        for house in 0..2u8 {
            let all = lamps(house);
            for m in layout(house).machines.iter().filter(|m| !m.make.is_empty() && m.floor < 0) {
                let own: Vec<String> = all.iter().filter(|l| l.of == m.id && l.make == Make::Over).map(|l| format!("{:?} at {:.1}", l.fixture.map(|f| f.0), l.at)).collect();
                println!("{house} {:12} {:?}: {}", m.id, m.floor, own.join(", "));
                let near = |q: &Lamp| matches!(q.make, Make::Brazier | Make::Bed) && q.at.distance(m.spot([0.0, 1.0, -1.5])) < 7.0;
                if own.is_empty() && !all.iter().any(near) && !matches!(m.make, "furnace" | "cast" | "forge" | "ladle") { bad.push(format!("{} of house {house}", m.id)); }
            }
        }
        assert!(bad.is_empty(), "there is no lamp over {}", bad.join(", "));
    }
}
