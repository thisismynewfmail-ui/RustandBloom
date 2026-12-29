//! One of the great houses (2 the one of Meridian, 3 that of Kurogane), for whoever draws it: what stands where, which ways go through it, where it is solid, what hangs there and shines, and what it is to the
//! air. Whoever knows the building says all of that once ([`tells`]); from then on it is known ([`known`]), and `works.rs`, `works_ways.rs`, `mill_lamps.rs` and `mill_air.rs` ask here where they ask the tables of a
//! town house otherwise. The number of a house has two halves: `n & 1` is what it looks like ([`black`]), and `n >> 1` is whether it is one of the great ones ([`is`]).
//!
//! And how far one sees in there ([`Sight`]). In a town the works is a shaft with floors round it, and what is sixty metres off has a floor before it, or two. A great house is one hall, sixty-four metres long and
//! eighty high, with everything there is on its two walls: it is seen to its end, and what is far off costs little because it is drawn coarsely, and not because it is not drawn.

use crate::mill_air::Works;
use crate::mill_lamps::Lamp;
use crate::great_shade::Place;
use bloom_core::civ::own::mill::Layout;
use bloom_mill::fall::Stroke;
use bloom_mill::ride::Net;
use glam::Vec3;
use std::sync::OnceLock;

/// Is it one of the great ones?
pub fn is(house: u8) -> bool {
    house > 1
}
/// What a house looks like: 0 pale and brown, 1 black. (Whoever makes a machine, a lamp or a rail for it is told that, and not which house it is: they are the same as in the towns.)
pub fn black(house: u8) -> u8 {
    house & 1
}

/// How far one sees what there is in a house, metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// machines; the ways, and whoever is on them; and the places on the ways that are looked for, to know whether there is anything to be seen of them
    pub machines: f32,
    pub ways: f32,
    pub marks: f32,
    /// what a lamp of the house throws upon things, and the cone of it in the smoke
    pub lamps: f32,
    pub cones: f32,
    /// what flies: sparks and drops; flames, embers and whatever is poured; smoke and steam
    pub sparks: f32,
    pub flames: f32,
    pub smoke: f32,
    /// the lamps on machines
    pub small: f32,
    /// and how far the floor is looked for under something that falls
    pub deep: i32,
}
impl Sight {
    pub const TOWN: Sight = Sight { machines: 62.0, ways: 58.0, marks: 60.0, lamps: 44.0, cones: 60.0, sparks: 46.0, flames: 46.0, smoke: 46.0, small: 46.0, deep: 20 };
    pub const GREAT: Sight = Sight { machines: 120.0, ways: 120.0, marks: 124.0, lamps: 120.0, cones: 124.0, sparks: 60.0, flames: 120.0, smoke: 80.0, small: 60.0, deep: 64 };
    pub fn of(house: u8) -> &'static Sight {
        if is(house) { &Sight::GREAT } else { &Sight::TOWN }
    }
}

impl Default for Sight {
    fn default() -> Sight { Sight::TOWN }
}

/// All there is to be known of one of them.
pub struct Great {
    pub house: u8,
    /// how wide and how deep the ground is on which it stands, metres: its own room begins at the corner of that
    pub wide: [f32; 2],
    /// what stands in it. (Its courses are in `net`, by their numbers, and so are those that are not drawn)
    pub plan: Layout,
    pub net: Net,
    pub drawn: Vec<bool>,
    /// is there anything of the house at a place in its own room?
    pub solid: Box<dyn Fn(Vec3) -> bool + Send + Sync>,
    pub lamps: Vec<Lamp>,
    /// what it is to the air, in its own room
    pub air: Works,
    /// which of its fires burns behind which door: a station by its name, and the number of the fire. (Of one that carries its fire about, a ladle, the same: it says where that is)
    pub doors: Vec<(&'static str, usize)>,
    /// its walls move once in so many beats, and in what times (`bloom_mill/src/fall.rs`)
    pub every: u32,
    pub stroke: Stroke,
    /// the two places at which its one great lamp hangs (`great_shade.rs`): beside her neck, and in her mouth
    pub shade: [Place; 2],
}
impl Great {
    /// The whole of it as far as there is light in it, corner to corner in its own room: from its floor to the roof of the hall.
    pub fn inside(&self) -> (Vec3, Vec3) {
        let (a, b) = (self.air.lo.min(self.air.hi), self.air.lo.max(self.air.hi));
        (a, b.with_y(b.y.max(self.air.lid)))
    }
    /// One of the two, by its number.
    pub fn shade(&self, i: usize) -> &Place {
        &self.shade[i.min(1)]
    }
}
static BOTH: [OnceLock<Great>; 2] = [const { OnceLock::new() }; 2];
/// Whoever knows the building says so. (The first who says it is believed.)
pub fn tells(g: Great) {
    if is(g.house) { let _ = BOTH[black(g.house) as usize].set(g); }
}
/// What has been said of it; nothing, of a house in a town, or as long as nobody has.
pub fn known(house: u8) -> Option<&'static Great> {
    BOTH[black(house) as usize].get().filter(|_| is(house))
}
/// The floor something in its room belongs to: seven metres to each, from the pavement up and down.
pub fn storey(y: f32) -> i32 {
    (y / 7.0).floor() as i32 * 7
}
