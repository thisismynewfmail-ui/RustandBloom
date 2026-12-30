//! Which hall one is in: in a great house out of where one stands, in the works of a town out of what one stands beside.
//!
//! A great house has one set of letters for its places: *a*, metres from its left wall as one comes in, *b*, metres from the street, *y*, metres over the pavement (the floor of a storey is a metre over its number). On the
//! left everything comes down a wall, storey by storey, and has a hall for each; on the right everything goes up it along seven slanting roads, and there it is the road that counts.

use super::halls::Hall::{self, *};

/// By how much the walls of the black house stand farther in, storey by storey from the street down.
const IN: [f32; 8] = [8.0, 8.0, 8.0, 6.0, 4.0, 2.0, 0.0, 0.0];
/// How deep the lowest floor lies, metres.
pub const BOTTOM: f32 = 56.0;

/// Where one is in a great house, whose feet are there.
pub fn in_a_great_house(black: bool, a: f32, b: f32, y: f32) -> Hall {
    // (whoever is on the stairs is still where they have come from)
    let storey = ((y + 0.5) / 7.0).floor() as i32;
    let i = if black { IN[(-storey).clamp(0, 7) as usize] } else { 0.0 };
    // ---- outside, and under the pavement
    if !(0.0..=92.0).contains(&a) || !(0.0..=92.0).contains(&b) { return Street; }
    if y < -51.0 { return Under; }
    if b < 12.0 { return if y < -1.0 { Loop } else { Street }; }
    // ---- the house in front
    if b < 25.5 { return if y < -1.0 { Loop } else if y > 6.0 { Nave } else if a > if black { 62.0 } else { 53.0 } { Pickup } else { Intake }; }
    // ---- the two walls, each with its gallery, and an alley behind it
    let (left, right) = (a < 26.0 + i, a > 66.0 - i);
    if left || right {
        let off = if left { a } else { 92.0 - a };
        if off < 14.4 + i { return Alley; }
        if storey > 0 { return Wheels; }
        if left { return match -storey { 0 => Row, 1 => Letters, 2 => Limbs, 3 => if b > 67.0 { Copy } else { Necks }, 4 => Veins, 5 => Lights, 6 => Wires, _ => Teeth }; }
        if storey == 0 { return Tried; }
        if storey <= -7 { return Teeth; }
        // (the roads: with every storey a box farther towards the fire)
        let box_ = ((b - 26.0) / 8.0).floor().clamp(0.0, 6.0) as i32;
        return match box_ + storey { i32::MIN..=-3 => Mews, -2 => Parlour, -1 => Plates, 0 => Kennels, 1 => Proof, 2 => Lamps, _ => Gloves };
    }
    // ---- the hall between them
    if y > 9.0 { return Wheels; }
    if (39.0..53.0).contains(&a) && (47.0..61.0).contains(&b) && (-29.5..-20.4).contains(&y) { return Desk; }
    if (34.5..58.0).contains(&a) && (69.8..80.5).contains(&b) && (-7.6..-0.5).contains(&y) { return Knife; }
    if y < -43.0 { return if b > 71.0 { Fires } else { Teeth }; }
    if y < -34.0 && b > 66.0 { return Fires; }
    Nave
}
/// How deep one is: 0 in the street .. 1 on the lowest floor.
pub fn deep(y: f32) -> f32 {
    ((1.0 - y) / BOTTOM).clamp(0.0, 1.0)
}

/// In the works of a town, where there is no great hall: what one hears beside a machine of that make. Nothing, if it has no hall of its own.
pub fn beside(make: &str) -> Option<Hall> {
    Some(match make {
        "weigh" | "tally" => Intake,
        "porter" | "magpie" | "rattle" | "locks" | "broker" | "receive" | "hang" | "matron" => Row,
        "strip" | "sorter" | "interview" | "gills" | "scullery" => Letters,
        "undoer" | "pull" | "rebuild" => Limbs,
        "header" | "headline" | "exam" | "vault" | "book" => Necks,
        "drain" | "quiet" => Veins,
        "lamps" | "wipe" => Lights,
        "unwind" => Wires,
        "cuber" | "mangle" | "jaws" | "shredder" | "hopper" | "stacker" | "press" | "stand" => Teeth,
        "furnace" | "ladle" | "cast" | "forge" | "magnet" | "old" => Fires,
        "copyist" => Copy,
        "table" | "two" => Knife,
        "graft" => Lamps,
        "saddler" | "rasp" => Kennels,
        "husk" => Plates,
        "parlour" => Parlour,
        "harp" => Mews,
        "proof" | "crossing" | "round" | "graver" => Tried,
        "clasp" | "last" | "tailor" => Gloves,
        "pickup" => Pickup,
        "points" | "control" => Desk,
        "regulator" | "tower" | "tuner" => Nave,
        "hat" => Wheels,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the street down to the bottom and out again by the other wall: one hears what one sees.
    #[test]
    fn one_hears_where_one_is() {
        for black in [false, true] {
            let i = |s: usize| if black { IN[s] } else { 0.0 };
            let at = |a: f32, b: f32, y: f32| in_a_great_house(black, a, b, y);
            assert_eq!(at(46.0, 2.0, 1.0), Street);
            assert_eq!((at(-3.0, 40.0, 1.0), at(40.0, 97.0, 1.0)), (Street, Street));
            assert_eq!(at(31.0, 19.0, 1.0), Intake);
            assert_eq!(at(67.4, 20.0, 1.0), Pickup);
            assert_eq!(at(46.0, 7.0, -6.0), Loop);
            assert_eq!(at(46.0, 25.0, 8.5), Nave);
            assert_eq!(at(46.0, 40.0, 16.0), Wheels);
            // down the left wall, on the gallery, storey by storey
            for (s, h) in [Row, Letters, Limbs, Necks, Veins, Lights, Wires, Teeth].into_iter().enumerate() { assert_eq!(at(23.0 + i(s), 54.0, 1.0 - 7.0 * s as f32), h, "storey {s}"); assert_eq!(at(12.0, 54.0, 1.0 - 7.0 * s as f32), Alley); }
            assert_eq!(at(18.0 + i(3), 74.0, -20.0), Copy);
            // the floor, and the fires at the end of it
            assert_eq!(at(46.0, 40.0, -48.0), Teeth);
            assert_eq!(at(46.0, 80.0, -48.0), Fires);
            assert_eq!(at(20.0, 40.0, -55.0), Under);
            // in the middle of the air
            assert_eq!(at(46.0, 54.0, -27.0), Desk);
            assert_eq!(at(46.0, 75.0, -6.0), Knife);
            assert_eq!(at(46.0, 46.0, -13.0), Nave);
            // up the right wall, along the roads: whoever goes up by a storey and back by a box hears the same
            let door = |c: usize, s: usize| at(69.0 - i(s), 30.0 + 8.0 * c as f32, 1.0 - 7.0 * s as f32);
            for (road, from, to) in [(Kennels, (6, 6), (1, 1)), (Plates, (5, 6), (0, 1)), (Parlour, (4, 6), (0, 2)), (Mews, (3, 6), (0, 3)), (Proof, (6, 5), (2, 1)), (Lamps, (6, 4), (3, 1)), (Gloves, (6, 3), (4, 1))] {
                let (mut c, mut s): (usize, usize) = from;
                loop { assert_eq!(door(c, s), road, "box {c}, storey {s}"); if (c, s) == to { break; } c -= 1; s -= 1; }
            }
            assert_eq!(at(69.0 - i(0), 60.0, 1.0), Tried);
        }
        assert_eq!((deep(1.0), deep(-55.0)), (0.0, 1.0));
    }
    /// Every machine there is belongs to some hall, or to nobody's in particular: but none of the stations is forgotten.
    #[test]
    fn every_station_belongs_somewhere() {
        let lost: Vec<&str> = bloom_mill::station::ALL.iter().filter(|m| m.sort == bloom_mill::station::Sort::Station && beside(m.id).is_none()).map(|m| m.id).collect();
        assert!(lost.is_empty(), "{lost:?}");
    }
}
