//! One of the great houses (2 the one of Meridian, 3 that of Kurogane), for whoever draws it: what stands where, which ways go through it, where it is solid, what hangs there and shines, and what it is to the
//! air. Whoever knows the building says all of that once ([`tells`]); from then on it is known ([`known`]), and `works.rs`, `works_ways.rs`, `mill_lamps.rs` and `mill_air.rs` ask here where they ask the tables of a
//! town house otherwise. The number of a house has two halves: `n & 1` is what it looks like ([`black`]), and `n >> 1` is whether it is one of the great ones ([`is`]).
//!
//! And how far one sees in there ([`Sight`]). In a town the works is a shaft with floors round it, and what is sixty metres off has a floor before it, or two. A great house is one hall, sixty-four metres long and
//! eighty high, with everything there is on its two walls: it is seen to its end, and what is far off costs little because it is drawn coarsely, and not because it is not drawn.

use crate::mill_air::Works;
use crate::mill_lamps::Lamp;
use crate::great_shade::Place;
use crate::great_window::Window;
use bloom_core::civ::own::mill::Layout;
use bloom_mill::fall::Stroke;
use bloom_mill::ride::Net;
use glam::{Affine3A, Vec3};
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
    /// whoever hangs in a frame farther off than that is one of a dozen, and whoever is nearer than that somebody with a doll again (`works_many.rs`)
    pub dolls: [f32; 2],
    /// so many machines are worked out in one picture at the most (nought: as many as there are), and so much of all lamps that are not bells is lit
    pub turns: usize,
    pub lit: f32,
}
impl Sight {
    pub const TOWN: Sight = Sight { machines: 62.0, ways: 58.0, marks: 60.0, lamps: 44.0, cones: 60.0, sparks: 46.0, flames: 46.0, smoke: 46.0, small: 46.0, deep: 20, dolls: [17.0, 14.5], turns: 0, lit: 1.0 };
    pub const GREAT: Sight = Sight { machines: 120.0, ways: 120.0, marks: 124.0, lamps: 120.0, cones: 124.0, sparks: 60.0, flames: 120.0, smoke: 80.0, small: 60.0, deep: 64, dolls: [17.0, 14.5], turns: 14, lit: 1.0 };
    /// A great hall for whoever has too slow a machine for it: nothing of it is gone, but what is far off moves in larger steps, and fewer have a doll (`godot/scripts/smooth.gd`).
    pub const EASY: Sight = Sight { dolls: [11.0, 9.0], turns: 8, lit: 0.5, sparks: 40.0, small: 40.0, smoke: 60.0, ..Sight::GREAT };
    pub fn of(house: u8, easy: bool) -> &'static Sight {
        if !is(house) { &Sight::TOWN } else if easy { &Sight::EASY } else { &Sight::GREAT }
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
    /// which of its machines stand somewhere in it once more, small, in a glass case, and do there what the great ones do: a station by its name; where, in the house's own room; and how large
    pub cases: Vec<(&'static str, Affine3A, f32)>,
    /// in what times those of its walls move on which somebody falls (`bloom_mill/src/fall.rs`). With which beat each of them sets out is said by `Look::walls`
    pub stroke: Stroke,
    /// what the street sees of whoever goes by up there, if it has such a window (`great_window.rs`)
    pub window: Option<Window>,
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
/// How many of those machines that count most are worked out in every picture, if there is room, and how many after them in every other.
const FIRST: usize = 10;
const NEXT: usize = 14;
/// Which of them are worked out in this picture, `most` of them. Of each: how much it counts (the less the more: metres), every how many pictures it has to be at the least if there is time, and in how many pictures it has not been.
/// Half a hundred of them are in the picture at once, and all of them move. The ten that count most have a turn in every picture, the next in every other, the rest in every sixth; and if that is too many, three in seven
/// of all there is time for are the nearest all the same, and among the others whoever has waited longest comes first. (What stays a picture longer as it was is far off: there a hand's breadth is a dot.)
pub fn dues(all: &[(f32, u32, u32)], most: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..all.len()).filter(|i| all[*i].1 > 0).collect();
    v.sort_by(|a, b| all[*a].0.total_cmp(&all[*b].0));
    let mut due: Vec<(f32, usize)> = v.iter().enumerate().filter_map(|(n, i)| {
        let every = all[*i].1.max(if n < FIRST { 1 } else if n < FIRST + NEXT { 2 } else { 6 });
        let late = all[*i].2 as f32 / every as f32;
        (late >= 1.0).then_some((if n < most * 3 / 7 { f32::INFINITY } else { late }, *i))
    }).collect();
    due.sort_by(|a, b| b.0.total_cmp(&a.0));
    due.into_iter().take(most).map(|d| d.1).collect()
}
/// The floor something in its room belongs to: seven metres to each, from the pavement up and down.
pub fn storey(y: f32) -> i32 {
    (y / 7.0).floor() as i32 * 7
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hundred and twenty machines, all of them in sight: never more than fourteen in a picture, the nearest is never left out, and nobody waits for longer than two fifths of a second.
    #[test]
    fn in_a_great_hall_every_machine_has_its_turn() {
        let mut waits = vec![1u32; 120];
        let mut longest = vec![0u32; 120];
        for picture in 0..600 {
            let all: Vec<(f32, u32, u32)> = waits.iter().enumerate().map(|(i, w)| (6.0 + i as f32 * 0.7, 1, *w)).collect();
            let now = dues(&all, Sight::GREAT.turns);
            assert!(now.len() <= Sight::GREAT.turns);
            for (i, w) in waits.iter_mut().enumerate() {
                if picture > 60 { longest[i] = longest[i].max(*w); }
                *w = if now.contains(&i) { 1 } else { *w + 1 };
            }
        }
        assert!(longest[..6].iter().all(|w| *w == 1), "the nearest are worked out in every picture: {longest:?}");
        assert!(*longest.iter().max().unwrap() <= 24, "{longest:?}");
    }
    /// What is not to be worked out at all is not, however long it has waited.
    #[test]
    fn a_machine_that_nobody_sees_has_no_turn() {
        assert_eq!(dues(&[(3.0, 0, 900), (8.0, 1, 1)], 14), vec![1]);
    }
}
