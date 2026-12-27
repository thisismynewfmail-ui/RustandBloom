//! Letters a block thick, for standing on roofs and climbing up corners.

use crate::civ::canvas::*;
use crate::world::block::*;

/// Three wide and five high, row by row from the top.
const FONT: &[(char, [u8; 5])] = &[
    ('A', [0b010, 0b101, 0b111, 0b101, 0b101]), ('B', [0b110, 0b101, 0b110, 0b101, 0b110]), ('C', [0b111, 0b100, 0b100, 0b100, 0b111]), ('D', [0b110, 0b101, 0b101, 0b101, 0b110]),
    ('E', [0b111, 0b100, 0b110, 0b100, 0b111]), ('F', [0b111, 0b100, 0b110, 0b100, 0b100]), ('G', [0b111, 0b100, 0b101, 0b101, 0b111]), ('H', [0b101, 0b101, 0b111, 0b101, 0b101]),
    ('I', [0b111, 0b010, 0b010, 0b010, 0b111]), ('J', [0b001, 0b001, 0b001, 0b101, 0b111]), ('K', [0b101, 0b101, 0b110, 0b101, 0b101]), ('L', [0b100, 0b100, 0b100, 0b100, 0b111]),
    ('M', [0b101, 0b111, 0b111, 0b101, 0b101]), ('N', [0b110, 0b101, 0b101, 0b101, 0b101]), ('O', [0b111, 0b101, 0b101, 0b101, 0b111]), ('P', [0b111, 0b101, 0b111, 0b100, 0b100]),
    ('Q', [0b111, 0b101, 0b101, 0b111, 0b001]), ('R', [0b110, 0b101, 0b110, 0b101, 0b101]), ('S', [0b111, 0b100, 0b111, 0b001, 0b111]), ('T', [0b111, 0b010, 0b010, 0b010, 0b010]),
    ('U', [0b101, 0b101, 0b101, 0b101, 0b111]), ('V', [0b101, 0b101, 0b101, 0b101, 0b010]), ('W', [0b101, 0b101, 0b111, 0b111, 0b101]), ('X', [0b101, 0b101, 0b010, 0b101, 0b101]),
    ('Y', [0b101, 0b101, 0b010, 0b010, 0b010]), ('Z', [0b111, 0b001, 0b010, 0b100, 0b111]), ('0', [0b111, 0b101, 0b101, 0b101, 0b111]), ('1', [0b010, 0b110, 0b010, 0b010, 0b111]),
    ('2', [0b111, 0b001, 0b111, 0b100, 0b111]), ('3', [0b111, 0b001, 0b011, 0b001, 0b111]), ('4', [0b101, 0b101, 0b111, 0b001, 0b001]), ('7', [0b111, 0b001, 0b001, 0b010, 0b010]),
    ('9', [0b111, 0b101, 0b111, 0b001, 0b111]), ('+', [0b000, 0b010, 0b111, 0b010, 0b000]), ('!', [0b010, 0b010, 0b010, 0b000, 0b010]), ('&', [0b010, 0b101, 0b010, 0b101, 0b011]),
];

pub fn wide(t: &str) -> i32 {
    t.chars().count() as i32 * 4 - 1
}

/// Write `t` in the plane that faces `dir`, its middle at `(x, z)`, its foot at `y`. Read from in front, that is from the
/// side `dir` points to. `legs` puts it on posts so tall.
#[allow(clippy::too_many_arguments)]
pub fn write(c: &mut Canvas, t: &str, x: i32, y: i32, z: i32, dir: usize, m: State, legs: Option<(i32, State)>) {
    // reading order runs to the reader's right: for someone looking south at a wall that faces north, that is west
    let (rx, rz) = match dir { N => (-1, 0), S => (1, 0), E => (0, -1), _ => (0, 1) };
    let half = wide(t) / 2;
    for (n, ch) in t.chars().enumerate() {
        let Some((_, rows)) = FONT.iter().find(|f| f.0 == ch.to_ascii_uppercase()) else { continue };
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..3 {
                if bits >> (2 - col) & 1 == 1 {
                    let a = n as i32 * 4 + col - half;
                    c.put(x + rx * a, y + 4 - row as i32, z + rz * a, m);
                }
            }
        }
        if let Some((tall, leg)) = legs {
            for k in 1..=tall {
                let a = n as i32 * 4 + 1 - half;
                c.put(x + rx * a, y - k, z + rz * a, leg);
            }
        }
    }
}

/// The same from top to bottom, one letter to a square.
pub fn climb(c: &mut Canvas, t: &str, x: i32, top: i32, z: i32, dir: usize, m: State, back: State) {
    let (rx, rz) = match dir { N => (-1, 0), S => (1, 0), E => (0, -1), _ => (0, 1) };
    let (ox, oz) = DIR[dir];
    for (n, ch) in t.chars().enumerate() {
        let y = top - n as i32 * 6;
        for row in -1..=5i32 {
            for col in -1..=3i32 {
                c.put(x + rx * (col - 1), y - row, z + rz * (col - 1), back);
                let on = (0..5).contains(&row) && (0..3).contains(&col) && FONT.iter().find(|f| f.0 == ch.to_ascii_uppercase()).is_some_and(|f| f.1[row as usize] >> (2 - col) & 1 == 1);
                if on {
                    c.put(x + rx * (col - 1) + ox, y - row, z + rz * (col - 1) + oz, m);
                }
            }
        }
    }
}

/// The one word a place would put on its roof, if it is a place that would.
pub fn word(arch: u16) -> Option<&'static str> {
    use crate::civ::arch::*;
    Some(match arch {
        CAFE => "CAFE",
        TAVERN => "PUB",
        INN => "INN",
        HOTEL => "HOTEL",
        RESTAURANT => "GRILL",
        NOODLES => "RAMEN",
        TEAHOUSE => "TEA",
        CLUB => "CLUB",
        CASINO => "CASINO",
        THEATRE => "CINEMA",
        MUSIC_HALL => "MUSIC",
        ARCADE => "ARCADE",
        BATHHOUSE => "BATHS",
        GYM => "GYM",
        BAKERY => "BREAD",
        BUTCHER => "MEAT",
        GROCER => "FOOD",
        MART => "MART",
        ELECTRONICS => "RADIO",
        DEPARTMENT => "STORE",
        PHARMACY => "DRUGS",
        BOOKSHOP => "BOOKS",
        TOYSHOP => "TOYS",
        FURNITURE => "HOME",
        PAWN => "PAWN",
        ARMS => "ARMS",
        BANK => "BANK",
        POST_OFFICE => "POST",
        HOSPITAL => "HOSPITAL",
        FIRE_STATION => "FIRE",
        WATCH_HOUSE => "POLICE",
        PRESS_HOUSE => "NEWS",
        MUSEUM => "MUSEUM",
        STATION => "STATION",
        GARAGE => "REPAIRS",
        BREWERY => "BEER",
        FACTORY => "WORKS",
        LABORATORY => "LAB",
        _ => return None,
    })
}
