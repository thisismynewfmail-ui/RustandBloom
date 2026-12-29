//! Where androids come from and where they go: a factory and a recycling centre, as Meridian builds them and as
//! Kurogane does.
//!
//! These two stand in every town and capital of both peoples. The factory has a window on the street with people in it
//! on round lights, and behind the window whatever it takes to make them; the centre has a wall that is a little too
//! high, and what is behind it can be seen over the top. They are drawn for people of three metres as well as for the
//! rest: every way in on the ground floor is four high somewhere, and four wide.
//!
//! Two things to know when changing a drawing here. Whoever is in a rack, a frame or a till is remembered by the number
//! of that piece of furniture, which comes of where it stands and of how many were set down before it: so all that has
//! a place for a head is set down before anything else, and new ones go after the last of them. And a benchful of
//! people work here: the first bench on the ground floor has to be one that means something to somebody (`role_at`).

use super::kit::{v, Rect, Work};
use super::own;
use crate::civ::arch::Arch;
use crate::civ::canvas::*;
use crate::civ::face::letters;
use crate::civ::lately::{self, At};
use crate::civ::mover::Motion;
use crate::civ::shell::Front;
use crate::civ::style::*;
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::props::{p, DEFS};

own! {
    super::ossu::END, METRO;
    ANDROID_FACTORY "android factory" Shop (33, 33) (35, 35) (2, 2) (0, 4) "one:showroom", "seller,mechanic*2,porter", "", ANDROID_FACTORY (60, 900) Middle factory;
    RECYCLER "recycling centre" Works (33, 33) (37, 37) (2, 2) (0, 4) "one:partsyard", "labourer*2,foreman,guard", "", RECYCLER (60, 900) Outer recycler;
    ANDROID_WORKS "android works" Shop (27, 27) (33, 33) (4, 4) (0, 4) "one:showroom", "seller,mechanic*2,porter", "", ANDROID_FACTORY (60, 900) Middle works;
    RECLAIM_YARD "reclamation yard" Works (27, 27) (33, 33) (3, 3) (0, 4) "one:partsyard", "labourer*2,foreman,guard", "", RECYCLER (60, 900) Outer reclaim;
}
/// The table as it stands: the last two are Kurogane's, and all of them have a door with the hours on it.
pub const LINES: [Arch; SIZE] = {
    let mut v = TABLE;
    v[(ANDROID_WORKS - ANDROID_FACTORY) as usize].who = 1 << KURO;
    v[(RECLAIM_YARD - ANDROID_FACTORY) as usize].who = 1 << KURO;
    let mut n = 0;
    while n < SIZE {
        v[n].front = Front::Shop;
        n += 1;
    }
    v
};
/// Is it one of these, whoever built it: is it where they are made?
pub fn makes(a: u16) -> bool {
    matches!(a, ANDROID_FACTORY | ANDROID_WORKS)
}
/// Is it where they are taken apart?
pub fn unmakes(a: u16) -> bool {
    matches!(a, RECYCLER | RECLAIM_YARD)
}
/// What a town of a modern people is not to be without.
pub fn both(who: u8) -> [u16; 2] {
    if who == KURO { [ANDROID_WORKS, RECLAIM_YARD] } else { [ANDROID_FACTORY, RECYCLER] }
}

// ---------------------------------------------------------------- the same from behind the paper

/// A block as it is in a mirror that stands on the street and looks at the side of the house.
fn turned_over(s: State) -> State {
    if s == KEEP {
        return s;
    }
    let (i, m) = (id(s), meta(s));
    let over = |base: u16, v: u16| base + (4 - (v - base)) % 4;
    match fast()[i as usize].kind {
        Kind::Mat | Kind::Glass => {
            let v = match m & 31 {
                v @ 3..=6 => over(3, v),
                v @ 7..=10 => over(7, v),
                v @ 11..=14 => over(11, v),
                v @ 22..=25 => over(22, v),
                v @ 28..=31 => 59 - v,
                v => v,
            };
            st(i, m & 32 | v)
        }
        Kind::Door | Kind::Ladder | Kind::Vine | Kind::Model => st(i, m & !3 | (4 - (m & 3)) % 4),
        Kind::Torch if m & 7 > 0 => st(i, m & !7 | (4 - ((m & 7) - 1)) % 4 + 1),
        _ => s,
    }
}
/// Every other one of them is built the other way round. (What is written on it is written afterwards.)
fn turn_over(k: &mut Work) {
    let (w, d, h, below) = (k.w, k.d, k.c.h, k.c.below);
    let was = k.c.clone();
    for y in -below..h {
        for z in 0..d {
            for x in 0..w {
                k.c.put(x, y, z, turned_over(was.get(w - 1 - x, y, z)));
            }
        }
    }
    let wide = w as f32;
    for q in &mut k.c.props {
        (q.pos[0], q.yaw) = (wide - q.pos[0], -q.yaw);
        if matches!(q.kind, p::CONVEYOR | p::CLIMBING_BELT) {
            // (a belt has no other hand: what ran up to the press is to go on running up to it, and not away)
            q.yaw += std::f32::consts::PI;
        }
    }
    for m in &mut k.c.marks {
        (m.at.0, m.dir) = (w - 1 - m.at.0, (4 - m.dir) % 4);
    }
    for r in &mut k.c.rooms {
        (r.x0, r.x1) = (w - 1 - r.x1, w - 1 - r.x0);
    }
    for b in &mut k.bulk {
        (b.lo[0], b.hi[0]) = (w - b.hi[0], w - b.lo[0]);
    }
    for m in &mut k.c.movers {
        m.at[0] = wide - m.at[0];
        let across = |a: u8| match a { 0 => 3, 3 => 0, a => a };
        let back = |a: u8, v: f32| if a % 3 == 0 { v } else { -v };
        m.motion = match m.motion {
            Motion::Spin { axis, rate } => Motion::Spin { axis, rate: back(axis, rate) },
            Motion::Wind { axis, rate } => Motion::Wind { axis, rate: back(axis, rate) },
            Motion::Swing { axis, far, every, late } => Motion::Swing { axis, far: back(axis, far), every, late },
            Motion::Slide { axis, far, every, rest, late } => Motion::Slide { axis: across(axis), far, every, rest, late },
            Motion::Belt { axis, far, every, late } => Motion::Belt { axis: across(axis), far, every, late },
            Motion::Ring { axis, r, rate, late } => Motion::Ring { axis, r, rate: back(axis, rate), late: back(axis, late) },
            m => m,
        };
        for (p, s) in &mut m.b {
            (p[0], *s) = (-p[0], turned_over(*s));
        }
        for q in &mut m.props {
            (q.pos[0], q.yaw) = (-q.pos[0], -q.yaw);
        }
    }
}

// ---------------------------------------------------------------- setting things down

/// A lamp on a chain over every place where somebody is lain down and seen to. What burns under the roof of a hall does not reach as far
/// as that, and whoever has the screwdriver would like to see what they are doing.
fn over_the_benches(k: &mut Work, lamp: Id) {
    let v: Vec<(i32, i32, i32)> = k.c.props.iter().filter(|q| matches!(q.kind, p::ASSEMBLY_BENCH | p::DIAGNOSTIC_FRAME)).map(|q| (q.pos[0].floor() as i32, q.pos[1].floor() as i32 + 4, q.pos[2].floor() as i32)).collect();
    for (x, y, z) in v {
        // (a room with a ceiling has lamps enough)
        let Some(roof) = (y..y + 12).find(|h| k.c.get(x, *h, z) != AIR).filter(|h| *h > y + 2) else { continue };
        for h in y + 1..roof {
            k.put(x, h, z, CHAIN);
        }
        k.put(x, y, z, st(lamp, shape::SLAB_TOP));
    }
}

/// Things side by side, their backs to the wall behind `face`, along x or along z from a corner of the room, with so
/// much between them.
fn row(k: &mut Work, what: &[u16], (x, z): (f32, f32), y: f32, face: usize, gap: f32) {
    let mut q = 0.0;
    for t in what {
        let [w, _, d] = DEFS[*t as usize].size.map(|v| v / 32.0);
        let (a, b) = (q + w * 0.5, d * 0.5 + 0.03);
        let (px, pz) = match face { N => (x + a, z - b), S => (x + a, z + b), E => (x + b, z + a), _ => (x - b, z + a) };
        k.prop(*t, px, y, pz, face as f32);
        q += w + gap;
    }
}
/// Three metres of belt and three more, and so on, from the edge of a cell along x or along z.
fn belt(k: &mut Work, n: i32, (x, z): (f32, f32), y: f32, along_x: bool) {
    for i in 0..n {
        let q = 1.5 + i as f32 * 3.0;
        // (all of them run the same way, or things would be sent back)
        if along_x { k.prop(p::CONVEYOR, x + q, y, z, 0.0) } else { k.prop(p::CONVEYOR, x, y, z + q, 1.0) }
    }
}
/// Bodies on their way from one end of a rail to the other, over everybody's heads: where it begins, along which axis,
/// how far it is, how many of them there are at once and how long one is about it.
fn procession(k: &mut Work, at: (f32, f32, f32), axis: u8, far: f32, n: i32, every: f32) {
    for i in 0..n {
        let what = [p::HUNG_TRUNK, p::HUNG_TRUNK, p::HUNG_TRUNK, p::HUNG_LIMBS][k.r.below(4)];
        let drop = DEFS[what as usize].size[1] / 32.0;
        let turn = if matches!(axis % 3, 0) { 1.0 } else { 0.0 } + k.r.below(2) as f32 * 2.0;
        k.carry(v(at.0, at.1, at.2), Motion::Belt { axis, far, every, late: i as f32 / n as f32 }, vec![], &[(what, [0.0, -drop, 0.0], turn)]);
    }
}
/// A flight that fills a rectangle, climbing toward `dir` from the floor whose feet stand at `y`.
fn steps(k: &mut Work, (x0, z0, x1, z1): Rect, y: i32, dir: usize, m: Id, under: State) {
    let (x, z, n, wide) = match dir { N => (x0, z1, z1 - z0 + 1, x1 - x0 + 1), S => (x1, z0, z1 - z0 + 1, x1 - x0 + 1), E => (x0, z0, x1 - x0 + 1, z1 - z0 + 1), _ => (x1, z1, x1 - x0 + 1, z1 - z0 + 1) };
    k.flight((x, y, z), dir, n, wide, m, under);
}
/// Flat lamps on the underside of a ceiling at `y`, so many apart.
fn lights(k: &mut Work, (x0, z0, x1, z1): Rect, y: i32, (a, b): (i32, i32), lamp: Id) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            if (x - x0) % a == a / 2 && (z - z0) % b == b / 2 && k.free(x, y - 1, z) && full_opaque(k.c.get(x, y, z)) {
                k.put(x, y - 1, z, st(lamp, shape::CEIL));
            }
        }
    }
}
/// What else there is in such a room, wherever it goes.
fn clutter(k: &mut Work, what: &[(u16, At, u8)]) {
    let r = k.c.rooms.last().expect("a room that has just been named").clone();
    lately::among(&mut k.c, &k.o, &r, what, k.r);
}
/// A line on the floor that one is not to stand on.
fn stripe(k: &mut Work, (x0, z0, x1, z1): Rect, y: i32) {
    k.floor((x0, z0, x1, z1), y, |_, _| HAZARD);
}
/// A word over a door or along a roof, letter by letter, because not all of them light up any longer.
#[allow(clippy::too_many_arguments)]
fn lettering(k: &mut Work, t: &str, x: i32, y: i32, z: i32, on: Id, off: Id, gone: f32) {
    let half = letters::wide(t) / 2;
    for (n, ch) in t.chars().enumerate() {
        let m = if k.r.chance(gone) { off } else { on };
        letters::write(&mut k.c, &ch.to_string(), x - (n as i32 * 4 + 1 - half), y, z, N, m, None);
    }
}

/// What has been tipped against a wall, trodden down and tipped on again: pressed flat below, and arms and legs still on
/// top of it, a step at a time. `up` is the side it is highest at; there have to be six squares from there to the front.
fn heap(k: &mut Work, (x0, z0, x1, z1): Rect, high: i32, up: usize) {
    let seed = k.r.next_u64();
    let wide = if up % 2 == 1 { z1 - z0 + 1 } else { x1 - x0 + 1 };
    let of = [GREEBLE_RUST, GREEBLE_DARK, RUST_PLATE, GREEBLE_RUST, RUST_HEAVY, GREEBLE_DARK, GREEBLE_RUST, STEEL_DARK];
    // two squares to a step, from the wall outward
    let step = |a: i32| (high - (a / 2) * ((high + 1) / 3).max(1)).max(0);
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (a, b) = match up { W => (x - x0, z - z0), E => (x1 - x, z - z0), N => (z - z0, x - x0), _ => (z1 - z, x - x0) };
            let rough = hash01(seed, &[x as i64, z as i64]);
            // (at its two ends it has slid)
            let end = b.min(wide - 1 - b);
            let half = step(a) * 2 - if end == 0 { 1 + (rough * 3.4) as i32 } else { 0 } - if a % 2 == 1 && rough > 0.72 && end == 0 { 1 } else { 0 };
            for y in 1..=(half + 1) / 2 {
                let m = of[(hash01(seed, &[(x / 2) as i64, y as i64, (z / 2) as i64, 3]) * of.len() as f32) as usize % of.len()];
                k.put(x, y, z, if y * 2 > half { st(m, shape::SLAB) } else { m });
            }
        }
    }
    let mid = (wide as f32) * 0.5;
    for a in 0..3 {
        let y = step(a * 2) as f32 + 1.0;
        let (u, v) = (a as f32 * 2.0 + 1.0, mid + (hash01(seed, &[a as i64, 9]) - 0.5) * (wide as f32 - 4.4).max(0.0));
        let (x, z) = match up { W => (x0 as f32 + u, z0 as f32 + v), E => (x1 as f32 + 1.0 - u, z0 as f32 + v), N => (x0 as f32 + v, z0 as f32 + u), _ => (x0 as f32 + v, z1 as f32 + 1.0 - u) };
        k.prop(p::PART_HEAP, x, y, z, [1.0, 0.0, 3.0, 2.0][(hash01(seed, &[a as i64, 8]) * 4.0) as usize % 4]);
    }
}
/// The ground of a yard: asphalt once, and what the carts have made of it since.
fn yard(seed: u64, x: i32, z: i32) -> Id {
    let n = fbm2(seed as u32, x as f32 * 0.21, z as f32 * 0.21, 3) * 1.6;
    let g = hash01(seed, &[x as i64, z as i64]);
    if n < -0.34 { MUD } else if n > 0.40 { CONCRETE_DARK } else if g < 0.03 { GRATE } else if g < 0.09 { GRAVEL } else { ASPHALT }
}
/// A wheel in a hole in the wall that moves the air about: its middle, how far out, which wall it is in (its axis).
fn fan(k: &mut Work, (x, y, z): (i32, i32, i32), r: i32, axis: u8, rib: Id) {
    for a in -r..=r {
        for b in -r..=r {
            let q = if axis == 0 { (x, y + b, z + a) } else { (x + a, y + b, z) };
            k.put(q.0, q.1, q.2, if a.abs() == r || b.abs() == r { rib } else { AIR });
        }
    }
    let mut v = vec![([0i16, 0i16, 0i16], STEEL_DARK)];
    for q in 1..r as i16 {
        for s in [-1i16, 1] {
            for p in if axis == 0 { [[0, q * s, 0], [0, 0, q * s]] } else { [[0, q * s, 0], [q * s, 0, 0]] } {
                v.push((p, st(STEEL, 0)));
            }
        }
    }
    let rate = k.r.range(0.14, 0.3);
    k.mover(v3(x, y, z), Motion::Spin { axis, rate }, v);
}
fn v3(x: i32, y: i32, z: i32) -> glam::Vec3 {
    v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)
}
/// A claw on a rope, open, as the blocks of something that moves: how long the rope is above it.
fn claw(b: &mut Vec<([i16; 3], State)>, (x, y, z): (i16, i16, i16), rope: i16) {
    for q in 0..rope {
        b.push(([x, y + 2 + q, z], CHAIN));
    }
    b.push(([x, y + 1, z], st(HAZARD, 0)));
    b.push(([x, y, z], st(STEEL_DARK, 0)));
    for (d, (a, c)) in DIR.iter().enumerate() {
        b.push(([x + *a as i16, y, z + *c as i16], st(STEEL_DARK, shape::STAIR_TOP + (d as u16 + 2) % 4)));
        b.push(([x + *a as i16, y - 1, z + *c as i16], st(STEEL, shape::PANEL + d as u16)));
    }
}

// ---------------------------------------------------------------- the large ones

/// A head nine blocks across, in the manner of the better sort of android: `put` is given how far a block is to the side
/// of the middle, how far above the chin, and how far behind the face. The one half of it can have come to grief.
fn great_head(mut put: impl FnMut(i32, i32, i32, State), hair: Option<Id>, eye: Id, hurt: bool, seed: u64) {
    // from under the chin up; the eyes are taller than they are wide, or nobody would feel sorry for it
    const FACE: [&str; 9] = ["wwwwwwwww", "wwwmmmwww", "wpwwwwwpw", "weewwweew", "wkewwwkew", "wkkwwwkkw", "wwwwwwwww", "wwwwwwwww", "wwwwwwwww"];
    let shell = |i: i32, j: i32, l: i32| -> State {
        let n = hash01(seed, &[i as i64, j as i64, l as i64]);
        if !hurt || i < 1 || n < 0.30 { CLAD_WHITE } else if n < 0.62 { GREEBLE_DARK } else if n < 0.84 { STEEL_DARK } else { RUST_PLATE }
    };
    for j in 0..9i32 {
        for l in 0..8i32 {
            for i in -4..=4i32 {
                let ends = (i.abs() == 4) as i32 + (j == 0 || j == 8) as i32 + (l == 0 || l == 7) as i32;
                if ends == 0 || ends == 3 {
                    continue;
                }
                let s = if l == 0 {
                    match FACE[j as usize].as_bytes()[(i + 4) as usize] {
                        b'k' if hurt && i > 0 => STEEL_DARK,
                        b'e' if hurt && i > 0 => if j == 4 { NEON_BAR_AMBER } else { STEEL_DARK },
                        b'k' => CLAD_BLACK,
                        b'e' => eye,
                        b'p' => PLASTER_PINK,
                        b'm' => CLAD_RED,
                        _ => shell(i, j, l),
                    }
                } else {
                    shell(i, j, l)
                };
                put(i, j, l, s);
            }
        }
    }
    let Some(h) = hair else {
        // two plates where ears would be, and an aerial
        for i in [-5, 5] {
            for (j, l) in [(3, 3), (3, 4), (4, 2), (4, 3), (4, 4), (4, 5), (5, 3), (5, 4)] {
                put(i, j, l, if (j, l) == (4, 3) || (j, l) == (4, 4) { eye } else { STEEL_DARK });
            }
        }
        for j in 9..12 {
            put(0, j, 4, st(STEEL_DARK, shape::POST));
        }
        return put(0, 12, 4, NEON_BAR_AMBER);
    };
    // cut straight across, and straight down at the sides. It was the cheapest way
    for l in 0..8i32 {
        for i in -4..=4i32 {
            put(i, 9, l, if l == 0 || l == 7 || i.abs() == 4 { st(h, shape::SLAB) } else { h });
        }
        for j in (if l < 2 { 5 } else { 0 })..9 {
            put(5, j, l, h);
            put(-5, j, l, h);
        }
    }
    for i in -5..=5i32 {
        for j in 7..9 {
            put(i, j, -1, h);
        }
        for j in 0..9 {
            put(i, j, 8, h);
        }
    }
    for i in [-5, 5] {
        for j in 1..7 {
            put(i, j, -1, if j < 5 { AIR } else { h });
        }
    }
}

/// The hair they come with this year.
fn wig(k: &mut Work) -> Option<Id> {
    [Some(BATTEN_TAR), Some(BATTEN_RED), Some(HAY), None, Some(BATTEN_DARK)][k.r.below(5)]
}

// ---------------------------------------------------------------- Meridian: where they are made

/// What such a place is put up in, by what there was to spend.
#[derive(Clone, Copy)]
struct Coat {
    wall: Id,
    rib: Id,
    pale: Id,
    /// the floor people are shown over, the floor of the works, and the deck of whatever is upstairs
    shown: [Id; 2],
    floor: Id,
    deck: Id,
    roof: Id,
    glass: Id,
    lamp: Id,
}
#[derive(Clone, Copy, PartialEq)]
enum Sort { Mill, Glass, Yard }
fn coat(k: &mut Work, sort: Sort) -> Coat {
    let t = k.o.tier;
    let wall = if k.o.culture == KURO {
        match t { 0 => k.pick(&[CORRUGATED_RUST, SIDING_PEELING]), 1 => k.pick(&[CONCRETE_DARK, GREEBLE_DARK]), _ => CLAD_BLACK }
    } else if sort == Sort::Mill {
        match t { 0 => BROWN_BRICK, 1 => k.pick(&[BROWN_BRICK, BRICK_LONG]), 2 => DARK_BRICK, _ => BLACK_BRICK }
    } else if sort == Sort::Yard {
        match t { 0 => CORRUGATED_RUST, 1 => k.pick(&[CORRUGATED, CONCRETE_DARK]), 2 => k.pick(&[CORTEN, BOARD_CONCRETE]), 3 => CONCRETE_RIB, _ => CLAD_BLACK }
    } else {
        match t { 0 => CORRUGATED_RUST, 1 => k.pick(&[CORRUGATED, CONCRETE_DARK]), 2 => k.pick(&[CONCRETE_RIB, STEEL_DARK]), _ => CLAD_BLACK }
    };
    Coat {
        wall,
        rib: if t == 0 { RUST_PLATE } else { STEEL_DARK },
        pale: match t { 0 => CONCRETE, 1 => CONCRETE_PANEL, _ => CLAD_WHITE },
        shown: match t { 0 => [CONCRETE, CONCRETE_DARK], 1 => [TILE_SLATE, CONCRETE_DARK], 2 => [TILE_SLATE, TILE_SLATE], 3 => [TILE_WHITE, BLACK_MARBLE], _ => [BLACK_MARBLE, BLACK_MARBLE] },
        floor: CONCRETE_DARK,
        deck: match t { 0 => GREY_WOOD, 1 => CONCRETE_DARK, 2 => CARPET_GREY, _ => CARPET_OFFICE },
        roof: match t { 0 => CORRUGATED_RUST, 1 => CORRUGATED, _ => ROOF_ZINC },
        glass: if t == 0 { GLASS } else { GLASS_SHOP },
        lamp: if t == 0 { LAMP_WARM } else { LAMP },
    }
}

/// The first of the two in Meridian: a private firm. Either an old mill with a window let into it, or a glass hall.
fn factory(k: &mut Work) {
    let (hall, over) = (k.r.chance(0.5), k.r.chance(0.5));
    let word = if hall { glass_hall(k) } else { mill(k) };
    let lamp = if k.o.tier == 0 { LAMP_WARM } else { LAMP };
    over_the_benches(k, lamp);
    if over {
        turn_over(k);
    }
    let (y, z) = word;
    let (on, off) = if k.o.tier == 0 { (LAMP_WARM, CONCRETE) } else { (LAMP, CLAD_WHITE) };
    let gone = [0.45, 0.22, 0.04, 0.0, 0.0][k.o.tier.min(4) as usize];
    let cx = k.w / 2;
    lettering(k, "ANDROIDS", cx, y, z, on, off, gone);
}

/// Three frames in which they are woken, a wall of shelves for the ones who are waiting, and the thing that keeps the
/// list. Before anything else in the building: see at the top.
fn shelves(k: &mut Work, n: usize, (x, z): (f32, f32), y: f32, face: usize) {
    row(k, &vec![p::HEAD_SHELF; n], (x, z), y, face, 0.02);
}

/// The old mill: brick, iron windows, a roof like a saw, and in front, where the carters used to stand, a glass box with
/// people in it. One of them was too large for anybody, and has been put on the roof to look over the sign.
fn mill(k: &mut Work) -> (i32, i32) {
    let (w, d, t) = (k.w, k.d, k.o.tier);
    k.sheet(40, 5);
    let q = coat(k, Sort::Mill);
    let (x0, x1, z0, zp, z1) = (1, w - 2, 2, 12, d - 2);
    let (up, top) = (6, 11);
    // ---- who is in the racks: upstairs, at the back of a window, where one can see them from the street
    row(k, &[p::WAKING_FRAME, p::WAKING_FRAME, p::WAKING_FRAME], (2.0, 3.1), 7.0, E, 0.06);
    shelves(k, 7, (3.4, 12.0), 7.0, N);
    k.prop(p::HEAD_CRADLE, 11.5, 7.0, 6.2, 0.0);
    k.prop(p::HEAD_TILL, 15.5, 1.0, 9.5, 0.0);
    k.prop(p::HEAD_BELL, 2.6, 1.0, 9.6, 1.0);
    k.prop(p::HEAD_KIOSK, 29.4, 1.0, 1.1, 0.0);
    // ---- the shell of it
    k.footing((x0, z0, x1, z1), -1, CONCRETE_DARK);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < z0 { if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK } } else if x < 20 && z < zp { q.shown[((x + z) % 2) as usize] } else { q.floor });
    k.walls((x0, z0, x1, zp), 1, top, q.wall);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, zp - 1), 1, top - 1);
    k.floor((x0 + 1, z0 + 1, x1 - 1, zp - 1), up, |x, _| if x < 19 { TILE_SLATE } else { q.deck });
    k.floor((x0, z0, x1, zp), top, |x, z| if x == x0 || x == x1 || z == zp { q.wall } else { CONCRETE_DARK });
    k.walls((x0, z0, x1, zp), top + 1, top + 1, q.wall);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, zp - 1), top + 1, top + 1);
    k.walls((x0, zp, x1, z1), 1, 10, q.wall);
    k.hollow((x0 + 1, zp + 1, x1 - 1, z1 - 1), 1, 13);
    // the front, bay by bay: window, door, window, and a way in for whatever cannot come in by the door
    let piers = [1, 9, 13, 20, 23, 28, 31];
    for x in x0..=x1 {
        let pier = piers.contains(&x);
        for y in 1..=10 {
            let s = match (x, y) {
                (_, 6) => if t >= 2 && !pier { LED_WHITE } else { q.rib },
                _ if pier => q.wall,
                (24..=27, 1..=4) => AIR,
                (24..=27, 5) => ROLLER,
                (21..=22 | 29..=30, 1..=5) => if (2..=3).contains(&y) { GLASS } else { q.wall },
                (10..=12, 1..=5) => if y <= 3 { q.glass } else { q.rib },
                (_, 1) => q.rib,
                (_, 2..=5) => q.glass,
                (_, 10) => q.wall,
                (_, 7) => if x < 20 { GLASS } else { q.wall },
                _ => if x % 3 == 0 && x > 20 { st(q.rib, shape::POST) } else { GLASS },
            };
            k.put(x, y, z0, s);
        }
        if pier {
            k.post(x, z0 - 1, 1, 10, q.wall);
            k.put(x, 11, z0 - 1, st(q.wall, shape::SLAB));
        }
    }
    k.door(11, 1, z0, N, if t == 0 { DOOR_STEEL } else { DOOR_GLASS });
    for x in 9..=13 {
        k.put(x, 5, 1, if x == 11 { q.lamp } else { q.rib });
        k.put(x, 5, 0, st(q.rib, shape::SLAB));
    }
    for x in 24..=27 {
        k.put(x, 0, z0, HAZARD);
        k.put(x, 5, z0 - 1, st(HAZARD, shape::SLAB_TOP));
    }
    // the sides of the hall, between piers, up to where the saw begins
    for z in z0 + 2..z1 {
        for x in [x0, x1] {
            if z > zp && (z - zp) % 4 != 0 {
                for y in 3..=8 {
                    k.put(x, y, z, if y == 5 || (z + y) % 7 == 0 && t <= 1 { q.rib } else { GLASS });
                }
            } else if z < zp && z % 3 != 0 {
                k.put(x, 8, z, GLASS);
                k.put(x, 9, z, GLASS);
            }
        }
    }
    for i in 0..4 {
        let z = zp + 1 + i * 5;
        for x in x0 + 1..x1 {
            k.put(x, 10, z, if x % 6 == 3 { q.lamp } else { q.rib });
            for y in 11..=13 {
                k.put(x, y, z, if x % 5 == 1 { q.rib } else { GLASS });
            }
        }
        let slope = move |z1: i32| 14.0 - (z1 - z) as f32 * 0.76;
        k.drape((x0, z, x1, (z + 4).min(z1)), q.roof, move |_, b| Some(slope(b) + 0.5));
        for b in z..=(z + 4).min(z1) {
            for x in [x0, x1] {
                for y in 11..slope(b) as i32 {
                    k.put(x, y, b, q.wall);
                }
            }
        }
    }
    for y in 11..=14 {
        for x in x0..=x1 {
            k.soft(x, y, z1, if y < 12 { q.wall } else { AIR });
        }
    }
    // ---- the works: a line from a hole in one wall to a hole in another, and benches on both sides of it
    let line = 21;
    for (a, b) in [(2, 4), (20, 22)] {
        k.fill((a, 1, line - 2), (b, 9, line + 2), GREEBLE_LIGHT);
        for y in 1..=9 {
            for z in line - 1..=line + 1 {
                k.fill((a + if a == 2 { 1 } else { 0 }, y, z), (b - if a == 2 { 0 } else { 1 }, y, z), AIR);
            }
        }
        let mouth = if a == 2 { b } else { a };
        for z in line - 1..=line + 1 {
            k.put(mouth, 5, z, HAZARD);
            k.put(mouth, 4, z, GREEBLE_LIGHT);
            k.put(mouth, 1, z, if z == line { AIR } else { GREEBLE_LIGHT });
            k.put(mouth, 9, z, st(q.rib, shape::SLAB_TOP));
            k.put(if a == 2 { 2 } else { 22 }, 3, z, if z == line { EMBER } else { GREEBLE_DARK });
        }
    }
    for x in 3..=21 {
        k.put(x, 9, line, st(STEEL, shape::BEAM_X));
        if x % 4 == 1 && x > 4 && x < 20 {
            k.put(x, 10, line, q.rib);
        }
    }
    procession(k, (3.0, 9.2, line as f32 + 0.5), 0, 18.6, 7, 63.0);
    belt(k, 5, (5.0, line as f32 + 0.5), 1.0, true);
    stripe(k, (5, line - 2, 19, line - 2), 0);
    stripe(k, (5, line + 2, 19, line + 2), 0);
    for (i, x) in [7.2f32, 12.5, 17.8].into_iter().enumerate() {
        k.prop(p::ASSEMBLY_BENCH, x, 1.0, line as f32 - 3.3, 2.0);
        k.prop(p::ASSEMBLY_BENCH, x, 1.0, line as f32 + 4.3, 0.0);
        if i < 2 {
            k.prop(p::GANTRY, x + 2.65, 1.0, line as f32 + 0.5, 1.0);
            k.bench(ST_WORKBENCH, x as i32 + 3 - i as i32, 1, line - 5, S);
            k.bench(ST_WORKBENCH, x as i32 + 3 - i as i32, 1, line + 6, N);
        }
    }
    k.prop(p::TOOL_TROLLEY, 4.6, 1.0, line as f32 - 3.4, 1.0);
    k.prop(p::TOOL_TROLLEY, 5.0, 1.0, line as f32 + 4.6, 1.0);
    // what they are made up out of, against the back wall, and the booth where they get their colour
    let back = z1 as f32;
    row(k, &[p::ARM_RACK, p::ARM_RACK, p::LEG_RACK, p::LEG_RACK], (2.1, back), 1.0, N, 0.1);
    k.prop(p::TRUNK_RAIL, 2.6, 1.0, 28.6, 1.0);
    k.prop(p::PAINT_BOOTH, 13.0, 1.0, back - 0.85, 0.0);
    k.floor((11, z1 - 3, 15, z1 - 1), 0, |x, z| if hash01(spot(t, x, z), &[1]) < 0.3 { TILE_MOSAIC } else { TILE_WHITE });
    row(k, &[p::PARTS_CABINET, p::CELL_RACK], (15.0, back), 1.0, N, 0.1);
    // the dock: they go out standing up, in boxes, and come back in anything
    for x in 24..=27 {
        for y in 1..=5 {
            k.put(x, y, z1, if y == 5 { ROLLER } else { AIR });
        }
        k.put(x, 0, z1, HAZARD);
    }
    for x in [23, 28] {
        k.post(x, z1, 1, 5, HAZARD);
    }
    row(k, &[p::PACKING_CASE, p::PACKING_CASE, p::PACKING_CASE, p::PACKING_CASE], (x1 as f32, 25.4), 1.0, W, 0.24);
    k.prop(p::STRAPPED_RIG, 22.4, 1.0, back - 1.0, 0.0);
    k.prop(p::STRAPPED_RIG, 20.8, 1.0, back - 1.0, 0.0);
    k.prop(p::PART_BIN, 19.0, 1.0, back - 0.6, 0.0);
    // where those are looked at who are somebody's already
    row(k, &[p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST, p::DIAGNOSTIC_FRAME, p::OIL_PUMP], (x1 as f32, 15.6), 1.0, W, 0.5);
    for x in [6, 12, 18] {
        k.post(x, 14, 1, 5, st(q.rib, shape::POST));
    }
    k.floor((2, 13, 30, 14), up, |_, _| TREAD_PLATE);
    k.hem((2, 13, 30, 14), up, STEEL);
    // ---- in front: the shop, and the bay for repairs
    for y in 1..=5 {
        k.fill((20, y, z0 + 1), (20, y, zp - 1), q.pale);
        k.fill((x0 + 1, y, zp), (19, y, zp), q.pale);
    }
    k.gap((20, 1, 6), S, 1, 4);
    k.gap((20, 1, 7), S, 1, 4);
    k.gap((20, 1, 8), S, 1, 4);
    k.gap((24, 1, zp), N, 4, 4);
    steps(k, (21, 5, 22, 10), 1, S, STEEL_DARK, CONCRETE_DARK);
    k.hem((20, 3, 30, 11), up, STEEL);
    for (i, x) in [3.6f32, 6.6, 15.4, 18.0].into_iter().enumerate() {
        k.prop(p::PLINTH, x, 1.0, 4.2 + (i % 2) as f32 * 0.4, 0.0);
    }
    k.prop(p::SHOWPIECE, 5.2, 1.0, 7.8, 0.0);
    for x in 11..=13 {
        k.bench(if x == 11 { ST_REGISTER } else { ST_COUNTER }, x, 1, 9, S);
    }
    row(k, &[p::LIMB_STAND, p::LIMB_STAND, p::PARTS_CABINET], (15.4, 12.0), 1.0, N, 0.3);
    k.prop(p::LIMB_STAND, 2.6, 1.0, 11.3, 1.0);
    k.prop(p::ASSEMBLY_BENCH, x1 as f32 - 0.7, 1.0, 8.0, 3.0);
    k.bench(ST_WORKBENCH, x1 - 1, 1, 10, W);
    k.prop(p::DIAGNOSTIC_FRAME, x1 as f32 - 0.8, 1.0, 4.6, 3.0);
    k.prop(p::STRAPPED_RIG, 21.9, 1.0, 3.7, 1.0);
    // ---- upstairs: the room at the window, and the one who signs for them
    for y in 7..=10 {
        k.fill((19, y, z0 + 1), (19, y, zp - 1), GLASS_FROST);
    }
    k.door(19, 7, 4, E, DOOR_GLASS);
    k.bench(ST_TERMINAL, 8, 7, 6, N);
    k.bench(ST_LAB, 14, 7, 6, N);
    k.bench(ST_DESK, 26, 7, 6, S);
    k.door(26, 7, zp, S, DOOR_STEEL);
    lights(k, (2, 3, 19, 11), up, (4, 4), if t >= 3 { LAMP_TUBE } else { q.lamp });
    lights(k, (21, 3, 30, 11), up, (5, 4), q.lamp);
    lights(k, (2, 3, 18, 11), top, (6, 9), LED_BLUE);
    k.room_from("office", (24, 3, 30, 11), 7, top, &[(23, 11), (26, 11)]);
    k.place("showroom", (2, 3, 19, 11), 1);
    clutter(k, &[(p::FACE_BOARD, At::Hung, 1), (p::HAND_BOARD, At::Hung, 1), (p::SOFA, At::Wall, 1), (p::POT_PLANT, At::Wall, 2), (p::WALL_CHART, At::Hung, 1), (p::CLOCK, At::Hung, 1)]);
    k.place("fitters", (21, 3, 30, 11), 1);
    clutter(k, &[(p::TOOL_TROLLEY, At::Wall, 1), (p::OIL_PUMP, At::Wall, 1), (p::WALL_CHART, At::Hung, 2), (p::LOCKER, At::Wall, 2), (p::BENCH, At::Wall, 1), (p::CLOCK, At::Hung, 1)]);
    k.place("headroom", (2, 3, 18, 11), 7);
    clutter(k, &[(p::WALL_CHART, At::Hung, 1), (p::CLOCK, At::Hung, 1), (p::FILES, At::Wall, 2)]);
    k.place("partstore", (2, 27, 12, z1 - 1), 1);
    k.place("assembly", (2, 13, 30, z1 - 1), 1);
    clutter(k, &[(p::LOCKER, At::Wall, 3), (p::CRATE_S, At::Wall, 4), (p::BARREL, At::Wall, 2), (p::PART_BIN, At::Wall, 2), (p::WALL_CHART, At::Hung, 2), (p::CLOCK, At::Hung, 1)]);
    fan(k, (18, 8, z1), 2, 2, q.rib);
    for z in zp + 3..z1 {
        k.soft(x0 + 1, 9, z, st(PIPES, shape::BEAM_Z));
        k.soft(x1 - 1, 9, z, st(CABLES, shape::BEAM_Z));
    }
    // ---- on the roof, behind the board, the large one
    k.fill((x0, 12, z0), (x1, 18, z0), CLAD_BLACK);
    k.fill((x0, 19, z0), (x1, 19, z0), st(q.rib, shape::SLAB));
    for x in (x0 + 2..x1).step_by(7) {
        k.strut((x, 12, z0 + 4), (x, 17, z0 + 1), st(STEEL_DARK, 0));
    }
    leaning(k, w / 2);
    k.smoke(x1 - 3, 15, z1 - 2);
    k.fill((x1 - 3, 11, z1 - 2), (x1 - 3, 19, z1 - 2), q.wall);
    k.put(x1 - 3, 20, z1 - 2, st(q.wall, shape::SLAB));
    for (x, z) in [(4, 5), (6, 5), (26, 6), (28, 6)] {
        k.put(x, 12, z, AC_UNIT);
    }
    k.drum(5.0, 9.0, 1.5, 13, 16, if t == 0 { RUST_HEAVY } else { GREY_WOOD });
    k.cone(5.5, 17, 9.5, 2.0, 2, 1.0, q.rib, None);
    for (a, b) in [(4, 8), (6, 8), (4, 10), (6, 10)] {
        k.put(a, 12, b, q.rib);
    }
    k.sign(11, 6, z0 - 1, N);
    k.storeys = 2;
    k.entry(11, 0);
    (13, z0 - 1)
}
/// Something that is the same for a square of floor whenever one asks.
fn spot(t: u8, x: i32, z: i32) -> u64 {
    (t as u64) << 40 ^ (x as u64) << 20 ^ z as u64
}

/// It has its arms on top of the sign and its chin on its arms, and it watches who goes in.
fn leaning(k: &mut Work, cx: i32) {
    let hurt = k.o.tier <= 1;
    let hair = wig(k);
    let seed = k.r.next_u64();
    let eye = if k.o.tier == 0 { NEON_BAR_AMBER } else { k.pick(&[LED_BLUE, NEON_CYAN, NEON_BAR_GREEN]) };
    // the body of it, that nobody sees who is not on a roof: a chest, and under it what it was hung up by
    for y in 12..=18 {
        for z in 6..=10 {
            for x in cx - 5..=cx + 5 {
                let ends = (x == cx - 5 || x == cx + 5) as i32 + (z == 6 || z == 10) as i32 + (y == 18) as i32;
                if ends > 0 && ends < 3 {
                    k.put(x, y, z, if y == 12 { STEEL_DARK } else if z == 10 && (x - cx).abs() <= 1 { GREEBLE_DARK } else if y == 15 { CLAD_BLUE } else { CLAD_WHITE });
                }
            }
        }
    }
    k.fill((cx - 1, 18, 6), (cx + 1, 20, 8), STEEL_DARK);
    for s in [-1i32, 1] {
        let bare = hurt && s > 0;
        let (plate, joint) = (if bare { STEEL } else { CLAD_WHITE }, STEEL_DARK);
        k.ball(v((cx + s * 7) as f32 + 0.5, 17.5, 8.5), v(2.0, 2.0, 2.0), joint);
        k.fill((cx + s * 7, 19, 7), (cx + s * 8, 19, 9), plate);
        // down to the elbow, and then along the top of the board to the middle
        k.strut((cx + s * 9, 18, 7), (cx + s * 11, 19, 4), plate);
        if !bare {
            k.strut((cx + s * 9, 19, 7), (cx + s * 11, 20, 4), plate);
            k.strut((cx + s * 10, 18, 7), (cx + s * 12, 19, 4), plate);
        }
        k.ball(v((cx + s * 11) as f32 + 0.5, 20.0, 3.0), v(1.5, 1.5, 1.5), joint);
        for a in 2..=9 {
            let x = cx + s * a;
            for z in 1..=3 {
                for y in 19..=20 {
                    if bare && ((y + z) % 2 == 0 || a % 3 == 0) {
                        continue;
                    }
                    k.put(x, y, z, if a == 4 { joint } else if a < 4 || !bare { if a == 7 && y == 20 { CLAD_BLUE } else { CLAD_WHITE } } else { plate });
                }
            }
        }
        // the ends of its fingers, over the edge
        for a in [1, 2, 3] {
            k.put(cx + s * a, 20, 0, st(CLAD_WHITE, 0));
            k.put(cx + s * a, 19, 0, if bare { STEEL } else { CLAD_WHITE });
            k.put(cx + s * a, 18, 0, if a == 2 { st(CLAD_WHITE, 0) } else { st(CLAD_WHITE, shape::SLAB_TOP) });
        }
    }
    let c = &mut k.c;
    great_head(|i, j, l, s| if s != AIR { c.put(cx + i, 21 + j, 2 + l, s) }, hair, eye, hurt, seed);
}

/// The other one: all glass and light, so that one sees the line from across the road, and a head on a pole over it that
/// goes round.
fn glass_hall(k: &mut Work) -> (i32, i32) {
    let (w, d, t) = (k.w, k.d, k.o.tier);
    k.sheet(44, 5);
    let q = coat(k, Sort::Glass);
    let (x0, x1, z0, zp, z1) = (1, w - 2, 3, 12, d - 2);
    let (up, top) = (5, 10);
    // ---- who is in the racks: along a gallery over the shop, all of them looking out
    shelves(k, 8, (5.2, zp as f32), 6.0, N);
    row(k, &[p::WAKING_FRAME], (22.8, zp as f32), 6.0, N, 0.0);
    k.prop(p::HEAD_TILL, 13.5, 1.0, 9.5, 0.0);
    k.prop(p::HEAD_CRADLE, 9.0, 1.0, 11.4, 0.0);
    k.prop(p::HEAD_BELL, 20.0, 1.0, 4.6, 0.0);
    k.prop(p::HEAD_KIOSK, 1.6, 1.0, 1.4, 0.0);
    // ---- the shell of it
    k.footing((x0, z0, x1, z1), -1, CONCRETE_DARK);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < z0 { if x % 4 == 0 { PAVER_DARK } else { PAVER } } else if x < 26 && z < zp { q.shown[((x + z) % 2) as usize] } else { q.floor });
    k.walls((x0, z0, x1, z1), 1, top, q.wall);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, top - 1);
    k.floor((x0, z0, x1, z1), top, |_, _| q.roof);
    // a lid, that comes out over the pavement and has a light along the edge of it
    k.floor((0, 0, w - 1, zp), top, |x, z| if z == 0 { if t == 0 && x % 5 == 2 { STEEL_DARK } else { LED_WHITE } } else if (1..z0).contains(&z) && x % 5 == 1 { q.lamp } else { q.pale });
    let fins = [1, 6, 11, 14, 18, 21, 26, 31];
    for x in x0..=x1 {
        let fin = fins.contains(&x);
        for y in 1..top {
            let s = match (x, y) {
                _ if fin => q.rib,
                (27..=30, 1..=4) => AIR,
                (27..=30, 5) => ROLLER,
                (15..=17, 5) => LED_WHITE,
                (12..=13 | 19..=20, _) if y <= 5 => if y == 1 { q.pale } else { CONCRETE_WHITE },
                (_, 5) => q.rib,
                _ => q.glass,
            };
            k.put(x, y, z0, s);
        }
        if fin {
            k.post(x, z0 - 1, 1, top - 1, st(q.rib, shape::POST));
        }
    }
    k.door(16, 1, z0, N, if t == 0 { DOOR_STEEL } else { DOOR_GLASS });
    for x in 27..=30 {
        k.put(x, 0, z0, HAZARD);
    }
    for z in zp + 1..z1 {
        for x in [x0, x1] {
            if (z - zp) % 5 != 0 {
                k.put(x, 8, z, GLASS);
                k.put(x, 7, z, GLASS);
            } else {
                k.post(x, z, 1, top - 1, q.rib);
            }
        }
    }
    // three lanterns along the roof of the works
    for x in [5, 15, 24] {
        for z in zp + 2..z1 - 1 {
            for a in x..=x + 2 {
                k.put(a, top, z, if a == x + 1 { AIR } else { q.rib });
                k.put(a, top + 1, z, if a == x + 1 { if z % 5 == 0 { q.lamp } else { AIR } } else { GLASS });
                k.put(a, top + 2, z, if a == x + 1 { q.roof } else { st(q.roof, shape::SLAB) });
            }
        }
        for z in [zp + 2, z1 - 2] {
            k.fill((x, top + 1, z), (x + 2, top + 2, z), q.rib);
            k.put(x + 1, top, z, q.rib);
        }
    }
    // ---- the works, seen from the end
    let line = 16;
    k.fill((line - 2, 1, z1 - 4), (line + 2, top - 1, z1 - 1), GREEBLE_LIGHT);
    k.fill((line - 1, 1, z1 - 4), (line + 1, top - 1, z1 - 2), AIR);
    k.fill((line - 2, 6, zp + 1), (line + 2, top - 1, zp + 3), GREEBLE_LIGHT);
    k.fill((line - 1, 6, zp + 2), (line + 1, top - 2, zp + 3), AIR);
    for x in line - 1..=line + 1 {
        k.put(x, 5, zp + 3, st(HAZARD, shape::SLAB_TOP));
        k.put(x, 5, zp + 2, AIR);
        k.put(x, 5, zp + 1, st(GREEBLE_LIGHT, shape::SLAB_TOP));
        k.put(x, 4, z1 - 4, HAZARD);
        k.put(x, 3, z1 - 4, GREEBLE_LIGHT);
        k.put(x, 2, z1 - 1, if x == line { EMBER } else { GREEBLE_DARK });
        if x != line {
            k.put(x, 1, z1 - 4, GREEBLE_LIGHT);
            k.put(x, 2, z1 - 4, GREEBLE_LIGHT);
        }
    }
    for z in zp + 2..z1 - 1 {
        k.put(line, top - 1, z, st(STEEL, shape::BEAM_Z));
    }
    procession(k, (line as f32 + 0.5, 9.2, z1 as f32 - 2.6), 5, 15.6, 6, 54.0);
    belt(k, 5, (line as f32 + 0.5, zp as f32 + 1.6), 1.0, false);
    stripe(k, (line - 2, zp + 2, line - 2, z1 - 5), 0);
    stripe(k, (line + 2, zp + 2, line + 2, z1 - 5), 0);
    for (i, z) in [16.6f32, 21.6, 26.6].into_iter().enumerate() {
        k.prop(p::ASSEMBLY_BENCH, line as f32 - 3.3, 1.0, z, 1.0);
        k.prop(p::ASSEMBLY_BENCH, line as f32 + 4.3, 1.0, z, 3.0);
        if i < 2 {
            k.prop(p::GANTRY, line as f32 + 0.5, 1.0, z + 2.5, 0.0);
            k.bench(ST_WORKBENCH, line - 5, 1, z as i32 + 2, E);
            k.bench(ST_WORKBENCH, line + 6, 1, z as i32 + 2, W);
        }
    }
    k.prop(p::TOOL_TROLLEY, line as f32 - 3.4, 1.0, 13.9, 1.0);
    k.prop(p::TOOL_TROLLEY, line as f32 + 4.6, 1.0, 13.9, 3.0);
    row(k, &[p::ARM_RACK, p::ARM_RACK, p::LEG_RACK, p::LEG_RACK, p::PARTS_CABINET, p::CELL_RACK], (2.0, 13.6), 1.0, E, 0.12);
    k.prop(p::TRUNK_RAIL, 6.6, 1.0, 18.2, 1.0);
    k.prop(p::TRUNK_RAIL, 6.6, 1.0, 22.6, 1.0);
    k.prop(p::PAINT_BOOTH, 3.4, 1.0, z1 as f32 - 1.0, 0.0);
    k.floor((2, z1 - 3, 6, z1 - 1), 0, |x, z| if hash01(spot(t, x, z), &[1]) < 0.3 { TILE_MOSAIC } else { TILE_WHITE });
    for x in 24..=27 {
        for y in 1..=5 {
            k.put(x, y, z1, if y == 5 { ROLLER } else { AIR });
        }
        k.put(x, 0, z1, HAZARD);
    }
    k.prop(p::STRAPPED_RIG, 21.4, 1.0, z1 as f32 - 1.0, 0.0);
    k.prop(p::PART_BIN, 19.7, 1.0, z1 as f32 - 0.7, 0.0);
    row(k, &[p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST, p::DIAGNOSTIC_FRAME, p::ASSEMBLY_BENCH], (x1 as f32, 13.4), 1.0, W, 0.3);
    k.bench(ST_WORKBENCH, x1 - 1, 1, 23, W);
    row(k, &[p::PACKING_CASE, p::PACKING_CASE, p::PACKING_CASE, p::PACKING_CASE], (x1 as f32, 25.2), 1.0, W, 0.24);
    k.prop(p::OIL_PUMP, 28.8, 1.0, z1 as f32 - 0.7, 0.0);
    // ---- in front: the shop two storeys high, and the way round the side of it for repairs
    k.fill((26, 1, z0 + 1), (26, top - 1, zp), GLASS);
    for z in [z0 + 1, 8, zp] {
        k.post(26, z, 1, top - 1, q.rib);
    }
    k.gap((26, 1, 6), S, 1, 4);
    k.gap((26, 1, 7), S, 1, 4);
    k.put(26, 5, 6, LED_WHITE);
    k.put(26, 5, 7, LED_WHITE);
    k.fill((x0 + 1, 1, zp), (25, 4, zp), q.glass);
    for x in [6, 11, 21] {
        k.post(x, zp, 1, top - 1, q.rib);
    }
    k.fill((x0 + 1, 6, zp), (25, top - 1, zp), q.pale);
    k.fill((27, 5, zp), (30, top - 1, zp), q.pale);
    k.floor((2, 9, 25, 11), up, |_, z| if z == 9 { q.rib } else { TREAD_PLATE });
    lights(k, (4, 9, 25, 11), up, (5, 3), q.lamp);
    steps(k, (2, 4, 3, 8), 1, S, STEEL_DARK, KEEP);
    k.hem((2, 9, 25, 11), up, STEEL);
    for x in [9, 17] {
        k.post(x, 9, 1, 4, st(q.rib, shape::POST));
    }
    for (x, z) in [(5.4f32, 5.2f32), (8.6, 5.0), (12.4, 6.0), (23.6, 5.0), (21.8, 7.4)] {
        k.prop(p::PLINTH, x, 1.0, z, 0.0);
    }
    k.prop(p::SHOWPIECE, 18.0, 1.0, 7.0, 0.0);
    for x in 15..=18 {
        k.bench(if x == 15 { ST_REGISTER } else { ST_COUNTER }, x, 1, 10, S);
    }
    row(k, &[p::LIMB_STAND, p::LIMB_STAND], (21.8, zp as f32), 1.0, N, 0.5);
    k.prop(p::LIMB_STAND, 5.0, 1.0, 9.6, 1.0);
    k.bench(ST_TERMINAL, 4, 1, 11, N);
    k.bench(ST_DESK, 7, 1, 11, N);
    lights(k, (2, 4, 25, 11), top, (6, 4), if t >= 3 { LAMP_TUBE } else { q.lamp });
    lights(k, (27, 4, 30, 11), top, (4, 4), q.lamp);
    k.place("showroom", (2, 4, 25, 11), 1);
    clutter(k, &[(p::SOFA, At::Open, 1), (p::POT_PLANT, At::Open, 2), (p::WATER_COOLER, At::Wall, 1)]);
    k.place("headroom", (2, 9, 25, 11), 6);
    k.place("partstore", (2, 14, 8, 28), 1);
    k.place("fitters", (27, 4, 30, 11), 1);
    clutter(k, &[(p::WALL_CHART, At::Hung, 2), (p::OIL_PUMP, At::Wall, 1), (p::LOCKER, At::Wall, 2), (p::CLOCK, At::Hung, 1)]);
    k.place("assembly", (2, 13, 30, z1 - 1), 1);
    clutter(k, &[(p::LOCKER, At::Wall, 3), (p::CRATE_S, At::Wall, 4), (p::BARREL, At::Wall, 2), (p::PART_BIN, At::Wall, 1), (p::WALL_CHART, At::Hung, 2), (p::HAND_BOARD, At::Hung, 1), (p::FACE_BOARD, At::Hung, 1), (p::CLOCK, At::Hung, 1)]);
    for z in zp + 1..z1 {
        k.soft(x0 + 1, 9, z, st(PIPES, shape::BEAM_Z));
        k.soft(x1 - 1, 9, z, st(CABLES, shape::BEAM_Z));
    }
    fan(k, (10, 7, z1), 2, 2, q.rib);
    fan(k, (21, 7, z1), 2, 2, q.rib);
    // the board for the letters, and what holds it up
    k.fill((x0, top + 1, 2), (x1, top + 7, 2), CLAD_BLACK);
    k.fill((x0, top + 8, 2), (x1, top + 8, 2), LED_WHITE);
    for x in (x0 + 2..x1).step_by(7) {
        k.strut((x, top + 1, 5), (x, top + 6, 3), STEEL_DARK);
    }
    for (x, z) in [(6, 8), (12, 7), (18, 9)] {
        k.put(x, top + 1, z, AC_UNIT);
    }
    // ---- and on the roof, on a pole, somebody to be seen from the ring road
    let hurt = t <= 1;
    let hair = wig(k);
    let eye = if t == 0 { NEON_BAR_AMBER } else { k.pick(&[LED_BLUE, NEON_CYAN, NEON_BAR_GREEN]) };
    k.fill((24, top + 1, 6), (26, top + 1, 8), q.rib);
    k.fill((25, top + 2, 7), (25, top + 12, 7), STEEL_DARK);
    for y in (top + 3..top + 12).step_by(3) {
        for (a, b) in DIR {
            k.put(25 + a, y, 7 + b, NEON_BAR_WHITE);
        }
    }
    k.fill((24, top + 12, 6), (26, top + 12, 8), STEEL_DARK);
    let mut b = vec![];
    let seed = k.r.next_u64();
    great_head(|i, j, l, s| if s != AIR { b.push(([i as i16, j as i16, l as i16 - 4], s)) }, hair, eye, hurt, seed);
    b.push(([0, -1, 0], STEEL_DARK));
    if hurt {
        // it stuck, years ago, and looks at one house
        k.mover(v(25.5, top as f32 + 14.5, 7.5), Motion::Swing { axis: 1, far: 0.05, every: 7.0, late: 0.0 }, b);
    } else {
        k.mover(v(25.5, top as f32 + 14.5, 7.5), Motion::Spin { axis: 1, rate: 0.021 }, b);
    }
    k.sign(16, 6, z0 - 1, N);
    k.storeys = 2;
    k.entry(16, 0);
    (top + 2, 1)
}

// ---------------------------------------------------------------- Meridian: where they are taken apart

/// The town's: a yard with a wall round it, a machine at the end of the yard, and behind the machine a long quiet room.
fn recycler(k: &mut Work) {
    let over = k.r.chance(0.5);
    let (y, z) = town_yard(k);
    if over {
        turn_over(k);
    }
    let t = k.o.tier;
    let (on, off) = match t { 0 => (LAMP_WARM, SIDING_PEELING), 1 => (LAMP_WARM, SIDING_YELLOW), _ => (LAMP, SIDING_GREEN) };
    let cx = k.w / 2;
    lettering(k, "RECYCLE", cx, y, z, on, off, [0.5, 0.25, 0.05, 0.0, 0.0][t.min(4) as usize]);
    let door = k.c.marks.iter().find(|m| m.kind == MarkKind::Entry).map_or(cx, |m| m.at.0);
    lettering(k, "BUY", door, 11, 1, if t == 0 { CLAD_WHITE } else { LAMP_WARM }, CLAD_WHITE, 0.0);
}
fn town_yard(k: &mut Work) -> (i32, i32) {
    let (w, d, t) = (k.w, k.d, k.o.tier);
    k.sheet(40, 5);
    let q = coat(k, Sort::Yard);
    let (x0, x1, z0, zb, z1) = (1, w - 2, 2, 21, d - 2);
    let shop = (20, 12);
    let split = 13;
    let brick = match t { 0 => CRACKED_BRICK, 1 => CONCRETE_PANEL, 2 => BOARD_CONCRETE, _ => BRICK_LONG };
    // ---- the long room first: they face one another across the gangways, because the shelves came like that
    let far = z1 as f32;
    shelves(k, 6, (15.4, zb as f32 + 1.0), 1.0, S);
    for z in [26.0, 30.4] {
        shelves(k, 5, (16.4, z), 1.0, N);
        shelves(k, 5, (16.4, z + 0.06), 1.0, S);
    }
    shelves(k, 6, (15.4, far), 1.0, N);
    k.prop(p::HEAD_CRADLE, 30.4, 1.0, 27.4, 3.0);
    k.prop(p::HEAD_TILL, 28.5, 1.0, 8.5, 0.0);
    k.prop(p::HEAD_SIGNAL, 14.4, 1.0, 7.4, 0.0);
    k.prop(p::HEAD_HEAP, 9.2, 1.0, 17.0, 1.0);
    // ---- the ground, and the wall to the street
    k.footing((x0, z0, x1, z1), -1, CONCRETE_DARK);
    let mud = k.r.next_u64();
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| {
        if z < z0 { if (x + z) % 2 == 0 { PAVER } else { CONCRETE } } else if x < shop.0 && z < zb { yard(mud, x, z) } else { q.floor }
    });
    k.fill((x0, 1, z0), (shop.0, 4, z0), brick);
    k.fill((x0, 1, z0), (x0, 4, zb), brick);
    k.fill((x0, 5, z0), (shop.0, 5, z0), st(CONCRETE_DARK, shape::SLAB));
    k.fill((x0, 5, z0), (x0, 5, zb), st(CONCRETE_DARK, shape::SLAB));
    for x in (x0..shop.0).step_by(4) {
        k.post(x, z0, 1, 5, CONCRETE_DARK);
        k.put(x, 6, z0, st(STEEL_DARK, shape::POST));
    }
    k.garland(v(1.5, 6.9, 2.5), v(8.5, 6.9, 2.5), 0.0, CABLES, 0, KEEP);
    k.garland(v(14.5, 6.9, 2.5), v(20.5, 6.9, 2.5), 0.0, CABLES, 0, KEEP);
    // the gate, that has not been shut since they lost the key
    for x in [8, 14] {
        k.post(x, z0, 1, 8, q.rib);
        k.put(x, 9, z0, if t == 0 { CLAD_BLACK } else { q.lamp });
    }
    k.fill((9, 1, z0), (13, 6, z0), AIR);
    k.fill((9, 7, z0), (13, 8, z0), HAZARD);
    k.fill((9, 6, z0), (13, 6, z0), st(q.rib, shape::SLAB_TOP));
    k.floor((9, 3, 13, 6), 0, |_, _| TREAD_PLATE);
    stripe(k, (9, z0, 13, z0), 0);
    // whoever sees that nothing goes out that has not been weighed
    k.floor((15, 3, 18, 6), 4, |_, _| q.roof);
    k.walls((15, 3, 18, 6), 1, 3, q.wall);
    k.hollow((16, 4, 17, 5), 1, 3);
    for (x, z) in [(16, 6), (17, 6), (18, 4), (18, 5), (15, 4)] {
        k.put(x, 2, z, GLASS);
        k.put(x, 3, z, GLASS);
    }
    k.gap((15, 1, 5), S, 1, 3);
    k.bench(ST_GUARD, 17, 1, 4, S);
    k.put(16, 4, 4, q.lamp);
    // ---- three bays along the wall: arms, legs, and whatever else there is of anybody
    let high = [6, 5, 5, 4, 4][t.min(4) as usize];
    for (i, (a, b)) in [(3, 7), (9, 13), (15, 20)].into_iter().enumerate() {
        if i > 0 {
            k.fill((2, 1, a - 1), (7, 3, a - 1), CONCRETE_PANEL);
            k.fill((2, 4, a - 1), (7, 4, a - 1), st(CONCRETE_DARK, shape::SLAB));
            k.put(7, 3, a - 1, HAZARD);
        }
        // (whoever is only a head goes to the end of the row)
        heap(k, (2, a, 7, if i == 2 { b - 1 } else { b }), high - (i == 2) as i32, W);
    }
    row(k, &[p::SCRAP_BALE, p::SCRAP_BALE, p::SCRAP_BALE], (12.2, 20.9), 1.0, N, 0.05);
    row(k, &[p::SCRAP_BALE, p::SCRAP_BALE], (12.6, 20.9), 1.72, N, 0.05);
    // the crane: it has somebody's number on its arm
    let mast = (16, 13);
    k.fill((mast.0 - 1, 1, mast.1 - 1), (mast.0 + 1, 1, mast.1 + 1), HAZARD);
    k.fill((mast.0, 2, mast.1), (mast.0, 9, mast.1), if t == 0 { RUST_HEAVY } else { STEEL_DARK });
    let mut b = vec![];
    let paint = if t == 0 { RUST_PLATE } else { SIDING_YELLOW };
    for x in -1..=1i16 {
        for z in -1..=1i16 {
            for y in 0..=2i16 {
                let edge = x == -1 && y == 1;
                b.push(([x, y, z], if edge { GLASS } else if y == 2 && (x, z) != (0, 0) { st(paint, shape::SLAB) } else { paint }));
            }
        }
    }
    for a in 2..=8i16 {
        b.push(([-a, 2 + a / 3, 0], st(paint, 0)));
        if a % 3 == 2 {
            b.push(([-a, 1 + a / 3, 0], st(STEEL_DARK, shape::BEAM_X)));
        }
    }
    for a in 2..=3i16 {
        b.push(([a, 1, 0], st(CONCRETE_DARK, 0)));
    }
    claw(&mut b, (-8, -2, 0), 5);
    k.carry(v(mast.0 as f32 + 0.5, 10.5, mast.1 as f32 + 0.5), Motion::Swing { axis: 1, far: 0.92, every: 34.0, late: 0.1 }, b, &[(p::HUNG_LIMBS, [-8.0, -4.6, 0.0], 0.0)]);
    // ---- the machine: a tall shed at the end of the yard, with a hole in it for the belt
    let roof_b = 12;
    k.walls((x0, zb, split, z1), 1, roof_b, q.wall);
    k.hollow((x0 + 1, zb + 1, split - 1, z1 - 1), 1, roof_b);
    k.walls((split, zb, x1, z1), 1, 7, q.wall);
    k.hollow((split + 1, zb + 1, x1 - 1, z1 - 1), 1, 6);
    k.roof((x0, zb, split, z1), roof_b, Roof::Shed, q.roof, 0);
    // (and the walls go up to the underside of it, all the way round)
    for x in x0..=split {
        for z in zb..=z1 {
            if x > x0 && x < split && z > zb && z < z1 {
                continue;
            }
            if let Some(top) = (roof_b + 1..roof_b + 12).find(|y| !k.free(x, *y, z)).filter(|y| *y > roof_b + 1) {
                k.fill((x, roof_b + 1, z), (x, top - 1, z), if (x + z) % 4 == 0 { GLASS_FROST } else { q.wall });
            }
        }
    }
    k.floor((split + 1, zb, x1, z1), 7, |_, _| CONCRETE_DARK);
    k.walls((split, zb, x1, z1), 8, 8, q.wall);
    k.fill((split + 1, 8, zb + 1), (x1 - 1, 8, z1 - 1), AIR);
    for y in 4..=roof_b - 1 {
        for z in (zb + 2..z1).step_by(3) {
            if (5..=9).contains(&y) {
                k.put(x0, y, z, if y == 7 { q.rib } else { GLASS_FROST });
            }
        }
    }
    // (its mouth, seen from the gate)
    for x in 4..=11 {
        for y in 1..=6 {
            let s = if y == 6 || x == 4 || x == 11 { HAZARD } else if y <= 5 { AIR } else { q.wall };
            k.put(x, y, zb, s);
        }
    }
    for x in 5..=10 {
        k.put(x, 5, zb, st(STEEL, if x % 2 == 0 { shape::STAIR_TOP + S as u16 } else { shape::SLAB_TOP }));
    }
    // (up to the very edge of the hopper, or it would only be thrown at it; and its upper legs stand on a pier that was left for them)
    k.prop(p::CLIMBING_BELT, 7.5, 1.0, 22.1, 1.0);
    k.fill((5, 0, 23), (10, 0, 26), AIR);
    k.floor((5, 23, 10, 26), -1, |_, _| RUST_PLATE);
    k.put(7, 0, 23, CONCRETE_DARK);
    k.prop(p::CRUSHER, 7.5, 0.0, 24.7, 2.0);
    k.rail((4, 22, 11, 27), 1, st(STEEL_DARK, shape::FENCE));
    for x in 5..=10 {
        k.put(x, 1, 22, AIR);
    }
    k.put(4, 1, 24, AIR);
    k.put(4, 1, 25, AIR);
    for x in 11..=12 {
        k.put(x, 1, 24, AIR);
    }
    // and the fire, for what the machine would not have
    let (fx, fz) = (3, 31);
    k.fill((fx - 1, 1, fz - 1), (fx + 2, 5, fz + 2), DARK_BRICK);
    k.fill((fx, 1, fz), (fx + 1, 3, fz + 1), EMBER);
    k.fill((fx, 2, fz - 1), (fx + 1, 3, fz - 1), FIRE);
    k.put(fx, 1, fz - 1, st(STEEL_DARK, 0));
    k.put(fx + 1, 1, fz - 1, st(STEEL_DARK, 0));
    k.fill((fx, 4, fz), (fx + 1, 24, fz + 1), DARK_BRICK);
    for y in [9, 15, 21, 24] {
        k.walls((fx - 1, fz - 1, fx + 2, fz + 2), y, y, st(RUST_PLATE, shape::SLAB));
    }
    k.smoke(fx, 25, fz);
    k.prop(p::MELTER, 10.6, 1.0, 33.6, 0.0);
    row(k, &[p::SCRAP_BALE, p::SCRAP_BALE], (6.0, 34.9), 1.0, N, 0.1);
    k.prop(p::PART_BIN, 6.2, 1.0, 29.4, 1.0);
    k.prop(p::GANTRY, 7.4, 1.0, 28.6, 0.0);
    k.bench(ST_GENERATOR, 12, 1, 28, W);
    k.prop(p::OIL_PUMP, 12.4, 1.0, 30.0, 3.0);
    for (x, z) in [(4, 24), (10, 24), (7, 30)] {
        k.hang(x, roof_b, z, 3, q.lamp);
    }
    // what drives it, high up on the wall, where nobody can put a hand in
    k.gear(v3(split - 1, 8, 25), 2, 0, 0.05, RUST_HEAVY, STEEL_DARK);
    k.gear(v3(split - 1, 9, 30), 1, 0, -0.083, STEEL_DARK, BRASS);
    k.fill((x0 + 1, 10, zb + 2), (x0 + 1, 10, 28), st(PIPES, 0));
    fan(k, (8, 8, z1), 2, 2, q.rib);
    // ---- the shop on the corner, where they are bought by the kilo and sold by the piece
    k.walls((shop.0, z0, x1, shop.1), 1, 10, q.wall);
    k.hollow((shop.0 + 1, z0 + 1, x1 - 1, shop.1 - 1), 1, 9);
    k.floor((shop.0 + 1, z0 + 1, x1 - 1, shop.1 - 1), 0, |x, z| q.shown[((x + z) % 2) as usize]);
    k.floor((shop.0 + 1, z0 + 1, x1 - 1, shop.1 - 1), 5, |_, _| q.deck);
    k.floor((shop.0, z0, x1, shop.1), 10, |_, _| CONCRETE_DARK);
    for x in shop.0..=x1 {
        for y in 1..=9 {
            let s = match (x, y) {
                (20 | 24 | 28 | 31, _) => q.rib,
                (25..=27, 1..=3) => q.pale,
                (_, 5) => q.rib,
                (_, 4) => if (25..=27).contains(&x) { LED_WHITE } else { q.rib },
                (_, 2..=3) => if t <= 1 { GLASS_FROST } else { q.glass },
                (_, 7..=8) => GLASS,
                _ => q.wall,
            };
            k.put(x, y, z0, s);
        }
        k.put(x, 5, z0 - 1, st(if x % 2 == 0 { AWNING_GREEN } else { SAILCLOTH }, shape::SLAB_TOP));
    }
    k.door(26, 1, z0, N, if t <= 1 { DOOR_STEEL } else { DOOR_GLASS });
    if t <= 1 {
        for x in [21, 22, 23, 29, 30] {
            k.put(x, 2, z0 - 1, st(BARS, 0));
            k.put(x, 3, z0 - 1, st(BARS, 0));
        }
    }
    k.fill((shop.0, 11, z0), (x1, 16, z0), CLAD_BLACK);
    k.fill((shop.0, 11, z0 + 1), (x1, 11, z0 + 1), st(q.rib, 0));
    for x in 23..=27 {
        k.bench(if x == 23 { ST_REGISTER } else { ST_COUNTER }, x, 1, 8, S);
    }
    k.put(22, 1, 8, st(q.pale, 0));
    k.put(29, 1, 8, AIR);
    k.prop(p::WANTED_BOARD, 21.3, 1.0, 5.4, 1.0);
    k.prop(p::PART_SCALE, 22.9, 1.0, 4.0, 1.0);
    row(k, &[p::PART_BIN, p::PART_BIN], (x1 as f32, 3.3), 1.0, W, 0.25);
    k.door(21, 1, shop.1, S, DOOR_STEEL);
    k.gap((shop.0, 1, 10), S, 1, 3);
    row(k, &[p::PARTS_CABINET, p::ARM_RACK], (22.4, 12.0), 1.0, N, 0.15);
    steps(k, (30, 7, 30, 11), 1, N, STEEL_DARK, KEEP);
    k.hem((21, 3, 30, 11), 5, STEEL);
    for z in 4..=10 {
        k.put(shop.0, 7, z, GLASS);
        k.put(shop.0, 8, z, GLASS);
    }
    lights(k, (21, 3, 30, 11), 5, (4, 4), q.lamp);
    lights(k, (21, 3, 30, 11), 10, (5, 5), q.lamp);
    k.room_from("offices", (21, 3, 29, 11), 6, 10, &[(30, 6), (29, 6)]);
    // ---- behind the shop: where it is gone through by hand
    k.walls((shop.0, shop.1, x1, zb), 1, 7, q.wall);
    k.hollow((shop.0 + 1, shop.1 + 1, x1 - 1, zb - 1), 1, 6);
    k.floor((shop.0, shop.1 + 1, x1, zb), 7, |_, _| q.roof);
    k.door(21, 1, shop.1, S, DOOR_STEEL);
    for z in 15..=18 {
        for y in 1..=5 {
            k.put(shop.0, y, z, if y == 5 { ROLLER_TAGGED } else { AIR });
        }
    }
    belt(k, 2, (23.4, 16.9), 1.0, true);
    row(k, &[p::PART_BIN, p::PART_BIN, p::PART_BIN, p::PART_BIN], (24.6, 13.0), 1.0, S, 0.3);
    row(k, &[p::PART_BIN, p::PART_BIN, p::PART_BIN], (22.4, 20.9), 1.0, N, 0.3);
    k.bench(ST_WORKBENCH, 24, 1, 15, S);
    k.bench(ST_WORKBENCH, 27, 1, 19, N);
    k.prop(p::TOOL_TROLLEY, 30.4, 1.0, 16.9, 3.0);
    lights(k, (21, 13, 30, 20), 7, (4, 4), q.lamp);
    // ---- the way from there into the long room, and from there to the machine
    k.gap((29, 1, zb), N, 1, 3);
    k.gap((30, 1, zb), N, 1, 3);
    k.gap((split, 1, 31), S, 1, 4);
    k.gap((split, 1, 32), S, 1, 4);
    k.floor((split + 1, zb + 1, x1 - 1, z1 - 1), 0, |_, _| TILE_SLATE);
    // (tubes, that hum; and they go out when the last of those goes home who can)
    lights(k, (split + 1, zb + 1, x1 - 1, z1 - 1), 7, (6, 4), if t == 0 { LAMP_WARM } else { LAMP_TUBE });
    k.bench(ST_DESK, 29, 1, 33, W);
    for z in (zb + 3..z1).step_by(4) {
        k.put(x1, 4, z, GLASS_FROST);
        k.put(x1, 5, z, GLASS_FROST);
    }
    k.place("partsyard", (2, 3, 19, 20), 1);
    k.place("crusher", (2, 22, 12, z1 - 1), 1);
    clutter(k, &[(p::BARREL, At::Wall, 2), (p::LOCKER, At::Wall, 2), (p::WALL_CHART, At::Hung, 1)]);
    k.place("rackhall", (14, 22, 30, z1 - 1), 1);
    clutter(k, &[(p::FILES, At::Wall, 2), (p::CLOCK, At::Hung, 1), (p::WALL_CHART, At::Hung, 1)]);
    k.place("partsorting", (21, 13, 30, 20), 1);
    clutter(k, &[(p::LOCKER, At::Wall, 2), (p::BARREL, At::Wall, 1), (p::CLOCK, At::Hung, 1), (p::WALL_CHART, At::Hung, 1)]);
    k.place("partshop", (21, 3, 30, 11), 1);
    clutter(k, &[(p::HAND_BOARD, At::Hung, 1), (p::FACE_BOARD, At::Hung, 1), (p::BENCH, At::Wall, 1), (p::CLOCK, At::Hung, 1), (p::LIMB_STAND, At::Wall, 1)]);
    // (tiled as high as a hose reaches)
    k.paper((split + 1, zb + 1, x1 - 1, z1 - 1), 1, 3, GLAZED_WHITE);
    // the board on the roofs, across the lot
    k.fill((2, 13, zb - 1), (30, 13, zb - 1), st(q.rib, 0));
    for x in [4, 12, 20, 28] {
        k.fill((x, 8, zb), (x, 19, zb), st(q.rib, shape::POST));
    }
    k.sign(26, 5, z0 - 1, N);
    k.storeys = 2;
    k.entry(26, 0);
    (14, zb - 1)
}

// ---------------------------------------------------------------- Kurogane: where they are made

/// Black, narrow, four floors to the street, and up the middle of it a shaft of light with somebody in it on the way up.
fn works(k: &mut Work) {
    let over = k.r.chance(0.5);
    black_works(k);
    let lamp = if k.o.tier == 0 { LAMP_WARM } else { LAMP };
    over_the_benches(k, lamp);
    if over {
        turn_over(k);
    }
    // four letters up the corner. It means what it says on the brochure
    let lit = k.pick(&[NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_AMBER]);
    let x = if over { 2 } else { k.w - 3 };
    letters::climb(&mut k.c, "HELP", x, 27, 1, N, if k.o.tier == 0 { NEON_BAR_AMBER } else { lit }, CLAD_BLACK);
}
fn black_works(k: &mut Work) {
    let (w, d, t) = (k.w, k.d, k.o.tier);
    k.sheet(46, 5);
    let q = coat(k, Sort::Glass);
    let tubes = [NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_VIOLET, NEON_BAR_GREEN];
    let glow = k.pick(&tubes);
    let (x0, x1, z0, zp, z1) = (1, 23, 2, 13, d - 2);
    let (sx0, sx1) = (10, 14);
    let floors = [0, 6, 12, 18, 24];
    // ---- who is in the racks: the whole of the second floor, and a row in the window
    shelves(k, 7, (5.2, zp as f32), 7.0, N);
    row(k, &[p::WAKING_FRAME, p::WAKING_FRAME, p::WAKING_FRAME], (15.2, 5.3), 7.0, N, 0.06);
    row(k, &[p::WAKING_FRAME, p::WAKING_FRAME], (4.0, 5.3), 7.0, N, 0.06);
    k.prop(p::HEAD_TILL, 21.5, 1.0, 9.5, 0.0);
    k.prop(p::HEAD_CRADLE, 6.8, 19.0, 12.2, 0.0);
    k.prop(p::HEAD_BELL, 16.0, 1.0, 11.8, 0.0);
    k.prop(p::HEAD_KIOSK, 8.6, 1.0, 1.0, 0.0);
    // ---- the shell of it
    k.footing((x0, z0, x1, z1), -1, CONCRETE_DARK);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < z0 { if (x + z) % 3 == 0 { PAVER_DARK } else { ASPHALT } } else if x > sx1 && z < zp { q.shown[((x + z) % 2) as usize] } else { q.floor });
    k.walls((x0, z0, x1, zp), 1, 25, q.wall);
    for f in 0..4 {
        let y = floors[f];
        k.hollow((x0 + 1, z0 + 1, x1 - 1, zp - 1), y + 1, y + 5);
        k.floor((x0 + 1, z0 + 1, x1 - 1, zp - 1), y + 6, |x, z| if f == 3 { CONCRETE_DARK } else if (sx0 - 1..=sx1 + 1).contains(&x) && z <= 6 { TREAD_PLATE } else { q.shown[((x + z) % 2) as usize] });
        // the light runs round every floor
        for x in x0..=x1 {
            k.put(x, y + 6, z0, if t == 0 && x % 4 == 1 { STEEL_DARK } else { glow });
        }
        for z in z0..=zp {
            k.put(x0, y + 6, z, if z % 6 == 1 { glow } else { q.rib });
            k.put(x1, y + 6, z, if z % 6 == 1 { glow } else { q.rib });
        }
    }
    for f in 1..4 {
        let y = floors[f];
        for x in x0 + 1..x1 {
            for a in y + 1..=y + 5 {
                let post = matches!(x, 5 | 9 | 15 | 19);
                k.put(x, a, z0, if post { q.rib } else if a == y + 5 { q.wall } else { GLASS });
            }
        }
        for z in z0 + 2..zp - 1 {
            for x in [x0, x1] {
                if z % 3 != 0 { k.put(x, y + 3, z, GLASS_DARK) } else { k.fill((x, y + 2, z), (x, y + 4, z), glow) }
            }
        }
    }
    // ---- the shaft: they come up out of the floor, one after another, and at the top there is a wheel
    let light = if t == 0 { LED_ROSE } else { k.pick(&[LED_ROSE, LED_BLUE, LED_WHITE]) };
    for y in 1..=26 {
        for x in sx0..=sx1 {
            let side = x == sx0 || x == sx1;
            k.put(x, y, 1, if side { q.rib } else { GLASS });
            for z in 2..=5 {
                k.put(x, y, z, if side { if z == 5 { q.rib } else { GLASS } } else if z == 5 { if (y + x) % 5 == 0 { CLAD_WHITE } else { light } } else { AIR });
            }
        }
        for x in [sx0 - 1, sx1 + 1] {
            k.put(x, y, 1, if y % 6 == 0 { q.rib } else { glow });
        }
    }
    k.fill((sx0, 23, 1), (sx1, 28, 6), CLAD_BLACK);
    k.fill((sx0 + 1, 23, 2), (sx1 - 1, 27, 4), AIR);
    k.fill((sx0, 0, 1), (sx1, 0, 5), GRATE);
    k.fill((sx0 + 1, -1, 2), (sx1 - 1, -3, 4), CLAD_BLACK);
    k.fill((sx0 + 1, -2, 2), (sx1 - 1, -1, 4), AIR);
    for x in sx0..=sx1 {
        k.put(x, 24, 1, glow);
        k.put(x, 22, 1, q.rib);
    }
    let every = 48.0;
    for i in 0..6 {
        let what = if i % 3 == 2 { p::HUNG_LIMBS } else { p::HUNG_TRUNK };
        k.carry(v(12.5, -0.4, 3.4), Motion::Belt { axis: 1, far: 23.6, every, late: i as f32 / 6.0 }, vec![([0, 2, 0], st(STEEL, shape::BEAM_X)), ([1, 2, 0], st(STEEL, shape::BEAM_X)), ([-1, 2, 0], st(STEEL, shape::BEAM_X))], &[(what, [0.0, 0.2, 0.0], 0.0)]);
    }
    for x in [sx0 + 1, sx1 - 1] {
        k.fill((x, 1, 4), (x, 26, 4), st(STEEL_DARK, shape::POST));
    }
    // ---- the street: a shop to one side of it, and to the other a way in for carts and for the large
    for x in x0..=x1 {
        for y in 1..=5 {
            let s = match (x, y) {
                (1 | 2 | 7 | 23, _) => q.wall,
                (3..=6, 1..=4) => AIR,
                (3..=6, 5) => ROLLER,
                (8..=9, _) => if y < 4 { [AD_EYE, GLYPH_RED, GLYPH_AMBER][(y - 1) as usize] } else { q.wall },
                (10..=14, _) => continue,
                (15 | 17, _) => q.rib,
                (16, 1..=2) => AIR,
                (_, 1) => q.rib,
                _ => q.glass,
            };
            k.put(x, y, z0, s);
        }
    }
    k.door(16, 1, z0, N, if t == 0 { DOOR_STEEL } else { DOOR_GLASS });
    stripe(k, (3, z0, 6, z0), 0);
    for x in 3..=6 {
        k.put(x, 5, 1, st(HAZARD, shape::SLAB_TOP));
    }
    for x in 15..=22 {
        k.put(x, 6, 1, if x == 16 { q.lamp } else { st(q.rib, shape::SLAB) });
    }
    // ---- the works behind it: two floors high, and the line runs away from the street
    k.walls((x0, zp, x1, z1), 1, 11, q.wall);
    k.hollow((x0 + 1, zp + 1, x1 - 1, z1 - 1), 1, 10);
    k.floor((x0, zp + 1, x1, z1), 11, |x, z| if (x % 6 == 2 || x % 6 == 3) && (z - zp) % 5 > 1 && z < z1 - 1 { GLASS_FROST } else { q.roof });
    k.fill((x0, 1, zp), (x1, 25, zp), q.wall);
    for z in zp + 2..z1 {
        for x in [x0, x1] {
            if z % 4 == 1 {
                k.fill((x, 1, z), (x, 11, z), q.rib);
                k.put(x, 8, z, glow);
            }
        }
    }
    let line = 14;
    k.fill((line - 2, 6, zp + 1), (line + 2, 10, zp + 3), GREEBLE_DARK);
    k.fill((line - 1, 6, zp + 2), (line + 1, 9, zp + 3), AIR);
    k.fill((line - 2, 1, z1 - 4), (line + 2, 10, z1 - 1), GREEBLE_DARK);
    k.fill((line - 1, 1, z1 - 4), (line + 1, 9, z1 - 2), AIR);
    for x in line - 1..=line + 1 {
        k.put(x, 5, zp + 1, st(GREEBLE_DARK, shape::SLAB_TOP));
        k.put(x, 5, zp + 3, st(HAZARD, shape::SLAB_TOP));
        k.put(x, 4, z1 - 4, HAZARD);
        k.put(x, 3, z1 - 4, GREEBLE_DARK);
        k.put(x, 2, z1 - 1, if x == line { EMBER } else { GREEBLE_DARK });
        if x != line {
            k.put(x, 1, z1 - 4, GREEBLE_DARK);
            k.put(x, 2, z1 - 4, GREEBLE_DARK);
        }
    }
    for z in zp + 2..z1 - 1 {
        k.put(line, 10, z, st(STEEL, shape::BEAM_Z));
    }
    procession(k, (line as f32 + 0.5, 10.2, z1 as f32 - 2.6), 5, 13.6, 5, 47.0);
    belt(k, 4, (line as f32 + 0.5, zp as f32 + 1.8), 1.0, false);
    stripe(k, (line - 2, zp + 2, line - 2, z1 - 5), 0);
    stripe(k, (line + 2, zp + 2, line + 2, z1 - 5), 0);
    for (i, z) in [16.6f32, 21.4, 26.0].into_iter().enumerate() {
        k.prop(p::ASSEMBLY_BENCH, line as f32 + 4.4, 1.0, z, 3.0);
        if i < 2 {
            k.prop(p::ASSEMBLY_BENCH, line as f32 - 3.4, 1.0, z, 1.0);
            k.prop(p::GANTRY, line as f32 + 0.5, 1.0, z + 2.4, 0.0);
            k.bench(ST_WORKBENCH, line + 6, 1, z as i32 + 2, W);
            k.bench(ST_WORKBENCH, line - 5, 1, z as i32 + 2, E);
        }
    }
    k.prop(p::PAINT_BOOTH, 20.6, 1.0, z1 as f32 - 1.0, 0.0);
    row(k, &[p::CHARGING_POST, p::CHARGING_POST, p::CELL_RACK, p::OIL_PUMP], (2.0, 14.4), 1.0, E, 0.2);
    k.prop(p::DIAGNOSTIC_FRAME, 2.8, 1.0, 21.4, 1.0);
    row(k, &[p::PACKING_CASE, p::PACKING_CASE, p::PACKING_CASE], (2.0, 23.0), 1.0, E, 0.2);
    k.prop(p::STRAPPED_RIG, 8.8, 1.0, z1 as f32 - 1.0, 0.0);
    for x in 4..=7 {
        for y in 1..=5 {
            k.put(x, y, z1, if y == 5 { ROLLER_TAGGED } else { AIR });
        }
        k.put(x, 0, z1, HAZARD);
    }
    // ---- the ground floor to the street
    k.fill((9, 1, z0 + 1), (9, 5, zp - 1), q.wall);
    k.fill((10, 1, 6), (14, 5, 6), q.wall);
    k.fill((10, 1, 7), (10, 5, zp - 1), AIR);
    for y in 1..=5 {
        k.put(15, y, 3, q.rib);
        k.put(15, y, 4, q.glass);
        k.put(15, y, 5, q.rib);
    }
    k.gap((4, 1, zp), N, 4, 4);
    for x in 4..=7 {
        for y in 1..=4 {
            k.put(x, y, zp, AIR);
        }
    }
    k.gap((9, 1, 9), S, 1, 4);
    k.gap((9, 1, 10), S, 1, 4);
    k.switchback((3, 8), S, 3, 0, 18, STEEL_DARK, STEEL);
    for y in [6, 12, 18] {
        k.hem((2, 3, 22, 12), y, STEEL);
    }
    for x in [18.6f32, 21.2] {
        k.prop(p::PLINTH, x, 1.0, 4.3, 0.0);
    }
    k.prop(p::SHOWPIECE, 12.4, 1.0, 10.4, 0.0);
    for x in 17..=20 {
        k.bench(if x == 17 { ST_REGISTER } else { ST_COUNTER }, x, 1, 9, S);
    }
    row(k, &[p::LIMB_STAND, p::LIMB_STAND, p::PARTS_CABINET], (17.6, zp as f32), 1.0, N, 0.3);
    k.prop(p::STRAPPED_RIG, 2.9, 1.0, 4.4, 1.0);
    // ---- the first floor: the rows, in a blue light; the second: arms and legs in the window, lefts to the left
    k.bench(ST_TERMINAL, 7, 7, 8, N);
    k.bench(ST_LAB, 18, 7, 9, N);
    row(k, &[p::ARM_RACK, p::ARM_RACK, p::ARM_RACK], (15.6, 4.4), 13.0, N, 0.1);
    row(k, &[p::LEG_RACK, p::LEG_RACK], (4.0, 4.4), 13.0, N, 0.1);
    row(k, &[p::PARTS_CABINET, p::PARTS_CABINET, p::PART_BIN, p::PART_BIN, p::PARTS_CABINET, p::PART_BIN], (6.0, zp as f32), 13.0, N, 0.2);
    k.prop(p::TRUNK_RAIL, 8.0, 13.0, 8.4, 0.0);
    k.prop(p::TRUNK_RAIL, 13.4, 13.0, 8.4, 0.0);
    k.prop(p::TRUNK_RAIL, 18.8, 13.0, 8.4, 0.0);
    // the third: where they stand at night, looking out, and whoever writes down which of them is which
    row(k, &[p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST], (15.9, 4.6), 19.0, N, 0.4);
    row(k, &[p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST, p::CHARGING_POST], (3.4, 4.6), 19.0, N, 0.4);
    k.bench(ST_DESK, 20, 19, 9, S);
    k.bench(ST_DESK, 16, 19, 9, S);
    row(k, &[p::FILES, p::FILES, p::CELL_RACK, p::CELL_RACK], (14.0, zp as f32), 19.0, N, 0.1);
    for (f, m) in [(1, q.lamp), (2, LED_BLUE), (3, q.lamp), (4, LED_ROSE)] {
        lights(k, (4, 3, 22, 12), floors[f], (5, 4), if t == 0 && f > 1 { LAMP_WARM } else { m });
        // and a line along the back of it, in the colour of the house
        for x in 4..=22 {
            if f > 1 && (t > 0 || x % 5 != 2) {
                k.soft(x, floors[f] - 1, zp - 1, st(glow, shape::BEAM_X));
            }
        }
    }
    for z in zp + 1..z1 {
        k.soft(x0 + 1, 10, z, st(PIPES, shape::BEAM_Z));
        k.soft(x1 - 1, 10, z, st(CABLES, shape::BEAM_Z));
    }
    lights(k, (2, zp + 1, 22, z1 - 1), 11, (8, 5), q.lamp);
    k.place("showroom", (10, 3, 22, 12), 1);
    clutter(k, &[(p::FACE_BOARD, At::Hung, 1), (p::HAND_BOARD, At::Hung, 1), (p::SCREEN_WALL, At::Hung, 1), (p::POT_PLANT, At::Wall, 1), (p::SOFA, At::Wall, 1)]);
    k.place("fitters", (2, 3, 8, 12), 1);
    clutter(k, &[(p::WALL_CHART, At::Hung, 2), (p::OIL_PUMP, At::Wall, 1), (p::BENCH, At::Wall, 1), (p::CLOCK, At::Hung, 1)]);
    k.place("headroom", (4, 3, 22, 12), 7);
    clutter(k, &[(p::WALL_CHART, At::Hung, 1), (p::CLOCK, At::Hung, 1), (p::TOOL_TROLLEY, At::Wall, 1), (p::CELL_RACK, At::Wall, 1)]);
    k.place("partstore", (4, 3, 22, 12), 13);
    clutter(k, &[(p::CRATE_S, At::Wall, 3), (p::HAND_BOARD, At::Hung, 1), (p::CLOCK, At::Hung, 1), (p::PART_BIN, At::Wall, 1)]);
    k.place("charging", (4, 3, 22, 12), 19);
    clutter(k, &[(p::WATER_COOLER, At::Wall, 1), (p::TRASH, At::Wall, 1), (p::SCREEN_WALL, At::Hung, 1), (p::CLOCK, At::Hung, 1)]);
    k.place("assembly", (2, zp + 1, 22, z1 - 1), 1);
    clutter(k, &[(p::LOCKER, At::Wall, 3), (p::CRATE_S, At::Wall, 3), (p::BARREL, At::Wall, 2), (p::PART_BIN, At::Wall, 2), (p::WALL_CHART, At::Hung, 2), (p::CLOCK, At::Hung, 1)]);
    fan(k, (19, 7, z1), 2, 2, q.rib);
    // ---- on the roof: a face, in tubes, with its eyes shut
    let (cx, y0) = (12, 29);
    k.fill((cx - 8, y0, 4), (cx + 8, y0 + 13, 4), CLAD_BLACK);
    for x in [cx - 6, cx, cx + 6] {
        k.strut((x, 25, 10), (x, y0 + 8, 5), STEEL_DARK);
        k.fill((x, 25, 4), (x, y0, 4), STEEL_DARK);
    }
    for (row, line) in FACE_ASLEEP.iter().enumerate() {
        for (col, c) in line.bytes().enumerate() {
            let m = match c { b'#' => glow, b'*' => if t == 0 { STEEL_DARK } else { NEON_BAR_WHITE }, b'o' => NEON_PINK, _ => continue };
            k.put(cx + 8 - col as i32, y0 + 13 - row as i32, 3, m);
        }
    }
    k.walls((x0, z0, x1, zp), 25, 25, q.rib);
    for (x, z) in [(4, 9), (6, 9), (19, 10)] {
        k.put(x, 25, z, AC_UNIT);
    }
    k.post(20, 11, 25, 31, st(STEEL_DARK, shape::THIN));
    k.put(20, 32, 11, NEON_BAR_PINK);
    k.sign(16, 5, z0 - 1, N);
    k.storeys = 4;
    k.entry(16, 0);
}
/// Seventeen by fourteen: a fringe, two lids, a mouth that is nearly a smile.
const FACE_ASLEEP: [&str; 14] = [
    "...###########...",
    ".##...........##.",
    ".#..##.....##..#.",
    "#..##..###..##..#",
    "#.....#####.....#",
    "#...............#",
    "#.*...*...*...*.#",
    "#..***.....***..#",
    "#...............#",
    "#.oo.........oo.#",
    ".#.....***.....#.",
    ".#.............#.",
    "..##.........##..",
    "....#########....",
];

// ---------------------------------------------------------------- Kurogane: where they are taken apart

/// A slot between two walls with a crane over it. One of the walls is shelves, three floors of them, behind glass.
fn reclaim(k: &mut Work) {
    let over = k.r.chance(0.5);
    head_wall(k);
    if over {
        turn_over(k);
    }
    let x = if over { k.w - 3 } else { 2 };
    let lit = k.pick(&[NEON_BAR_AMBER, NEON_BAR_PINK, NEON_BAR_GREEN]);
    letters::climb(&mut k.c, "USED", x, 27, 1, N, lit, CLAD_BLACK);
}
fn head_wall(k: &mut Work) {
    let (w, d, t) = (k.w, k.d, k.o.tier);
    k.sheet(44, 5);
    let q = coat(k, Sort::Yard);
    let glow = k.pick(&[NEON_BAR_CYAN, NEON_BAR_VIOLET, NEON_BAR_GREEN]);
    let (x0, x1, z0, z1) = (1, w - 2, 2, d - 2);
    let (hall, core) = (15, 19);
    // ---- the wall: three galleries, a shelf's depth of them each, and all of them look into the yard
    for (f, (n, z)) in [(7, 14.6), (9, 9.6), (11, 6.2)].into_iter().enumerate() {
        shelves(k, n, (core as f32, z), 1.0 + f as f32 * 6.0, W);
    }
    k.prop(p::HEAD_TILL, 23.5, 1.0, 7.5, 0.0);
    k.prop(p::HEAD_CRADLE, 21.4, 7.0, 13.0, 2.0);
    k.prop(p::HEAD_SIGNAL, 12.4, 1.0, 9.0, 0.0);
    k.prop(p::HEAD_HEAP, 3.6, 1.0, 25.2, 1.0);
    // ---- the ground, and round the yard whatever was to hand
    k.footing((x0, z0, x1, z1), -1, CONCRETE_DARK);
    let mud = k.r.next_u64();
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| {
        if z < z0 { if (x + z) % 3 == 0 { PAVER_DARK } else { ASPHALT } } else if x < hall { yard(mud, x, z) } else { q.floor }
    });
    let junk = [CORRUGATED_RUST, GREEBLE_RUST, CORRUGATED, GREEBLE_DARK, RUST_PLATE, CONCRETE_DARK];
    for z in z0..=z1 {
        for y in 1..=8 {
            k.put(x0, y, z, junk[(hash01(mud, &[(z / 3) as i64, (y / 3) as i64, 5]) * 6.0) as usize % 6]);
        }
        k.put(x0, 9, z, st(STEEL_DARK, shape::FENCE));
    }
    for x in x0..hall {
        for y in 1..=8 {
            k.put(x, y, z1, junk[(hash01(mud, &[(x / 3) as i64, (y / 3) as i64, 6]) * 6.0) as usize % 6]);
            let gate = (6..=10).contains(&x);
            let post = matches!(x, 1 | 5 | 11 | 14);
            let s = if post { q.rib } else if gate { if y <= 5 { AIR } else { HAZARD } } else if y == 1 { CONCRETE_DARK } else if y == 8 { q.rib } else { st(BARS, 0) };
            k.put(x, y, z0, s);
        }
        k.put(x, 9, z0, if x % 3 == 0 && t == 0 { STEEL_DARK } else { glow });
    }
    stripe(k, (6, z0, 10, z0), 0);
    // whoever minds the gate sits over it, and has a hatch to look down through
    k.fill((5, 9, z0), (11, 12, z0 + 4), q.wall);
    k.fill((6, 10, z0 + 1), (10, 12, z0 + 3), AIR);
    k.floor((5, z0, 11, z0 + 4), 13, |_, _| q.roof);
    k.fill((5, 9, z0), (11, 9, z0 + 4), q.rib);
    for x in 6..=10 {
        k.put(x, 11, z0, GLASS);
        k.put(x, 11, z0 + 4, GLASS);
        k.put(x, 13, z0, glow);
    }
    k.put(8, 9, z0 + 2, GRATE);
    k.bench(ST_GUARD, 9, 10, z0 + 1, S);
    k.put(7, 13, z0 + 2, q.lamp);
    k.door(11, 10, z0 + 2, E, DOOR_STEEL);
    k.floor((12, z0 + 1, 14, z0 + 3), 9, |_, _| GRATE);
    k.ladder(12, z0 + 3, 1, 9, N);
    k.fill((12, 1, z0 + 4), (12, 8, z0 + 4), st(q.rib, 0));
    k.gap((12, 10, z0 + 3), S, 1, 3);
    k.hem((12, z0 + 1, 14, z0 + 3), 9, STEEL);
    // ---- what has come in: against the wall, as high as it will stay
    let high = [6, 5, 5, 4, 4][t.min(4) as usize];
    for (i, (a, b)) in [(4, 9), (11, 16), (18, 22)].into_iter().enumerate() {
        if i > 0 {
            k.fill((2, 1, a - 1), (6, 4, a - 1), CONCRETE_DARK);
            k.put(6, 4, a - 1, HAZARD);
        }
        heap(k, (2, a, 7, b), high - (i == 2) as i32, W);
    }
    // ---- the machine at the end, and the belt up to it
    k.prop(p::CLIMBING_BELT, 9.5, 1.0, 22.3, 1.0);
    k.fill((7, 0, 23), (12, 0, 26), AIR);
    k.floor((7, 23, 12, 26), -1, |_, _| RUST_PLATE);
    k.put(9, 0, 23, CONCRETE_DARK);
    k.prop(p::CRUSHER, 9.5, 0.0, 24.9, 2.0);
    k.rail((6, 22, 13, 27), 1, st(STEEL_DARK, shape::FENCE));
    for x in 7..=12 {
        k.put(x, 1, 22, AIR);
    }
    k.put(6, 1, 24, AIR);
    k.put(6, 1, 25, AIR);
    k.put(13, 1, 24, AIR);
    for x in [6, 13] {
        k.post(x, 27, 1, 10, q.rib);
        k.post(x, 22, 1, 10, q.rib);
    }
    k.floor((6, 22, 13, 27), 11, |x, z| if (x + z) % 5 == 0 { GRATE } else { q.roof });
    for x in 6..=13 {
        k.put(x, 10, 22, if x % 2 == 0 { NEON_BAR_AMBER } else { HAZARD });
    }
    k.put(9, 10, 25, q.lamp);
    // the fire behind it, that is never let out
    let (fx, fz) = (4, 29);
    k.fill((fx - 2, 1, fz - 1), (fx + 2, 5, fz + 1), GREEBLE_DARK);
    k.fill((fx - 1, 1, fz), (fx + 1, 3, fz), EMBER);
    k.fill((fx - 1, 2, fz - 1), (fx + 1, 3, fz - 1), FIRE);
    k.fill((fx - 1, 1, fz - 1), (fx + 1, 1, fz - 1), STEEL_DARK);
    k.fill((fx - 1, 6, fz), (fx, 26, fz + 1), if t == 0 { RUST_HEAVY } else { STEEL_DARK });
    for y in [10, 16, 22] {
        k.walls((fx - 2, fz - 1, fx + 1, fz + 1), y, y, st(q.rib, shape::SLAB));
        k.put(fx - 1, y + 1, fz - 1, NEON_BAR_AMBER);
    }
    k.smoke(fx - 1, 27, fz);
    k.prop(p::MELTER, 11.4, 1.0, 29.6, 0.0);
    row(k, &[p::SCRAP_BALE, p::SCRAP_BALE], (7.0, z1 as f32), 1.0, N, 0.1);
    k.bench(ST_GENERATOR, 13, 1, 29, W);
    // ---- the crane goes from the gate to the fire and back, on two rails, with something in its hand
    for x in [2, 14] {
        for z in [4, 13, 22] {
            k.post(x, z, 1, 16, if x == 2 { q.rib } else { st(q.rib, 0) });
        }
        for z in 3..=28 {
            k.put(x, 17, z, st(STEEL_DARK, 0));
            k.put(x, 18, z, st(STEEL, shape::BEAM_Z));
        }
    }
    let mut b = vec![];
    for x in -6..=6i16 {
        b.push(([x, 0, 0], if x % 3 == 0 { HAZARD } else { SIDING_YELLOW }));
        b.push(([x, 0, 1], st(STEEL_DARK, shape::SLAB)));
    }
    b.push(([1, -1, 0], STEEL_DARK));
    b.push(([1, -1, 1], st(GREEBLE_DARK, 0)));
    claw(&mut b, (1, -9, 0), 6);
    k.carry(v(8.5, 19.5, 5.5), Motion::Slide { axis: 2, far: 16.0, every: 46.0, rest: 0.12, late: 0.2 }, b, &[(p::HUNG_LIMBS, [1.0, -11.6, 0.0], 1.0)]);
    // ---- the house with the shelves in it
    let tops = [6, 12, 18];
    k.walls((hall, z0, x1, z1), 1, 19, q.wall);
    for (f, y) in [0, 6, 12].into_iter().enumerate() {
        k.hollow((hall + 1, z0 + 1, x1 - 1, z1 - 1), y + 1, y + 5);
        k.floor((hall + 1, z0 + 1, x1 - 1, z1 - 1), tops[f], |x, z| if f == 2 { CONCRETE_DARK } else if x < core { q.shown[((x + z) % 2) as usize] } else { q.deck });
        k.fill((core, y + 1, z0 + 1), (core, y + 5, z1 - 1), if t == 0 { CONCRETE_DARK } else { GLAZED_WHITE });
        k.fill((core, y + 4, z0 + 1), (core, y + 4, z1 - 1), if t == 0 { q.rib } else { LED_WHITE });
        // its whole side is glass, so that it can be seen what there is
        for z in z0 + 1..z1 {
            for a in y + 1..=y + 5 {
                let bay = (z - z0) % 5 == 0;
                k.put(hall, a, z, if bay { q.rib } else if a == y + 5 { q.wall } else { GLASS });
            }
            k.put(hall, y + 6, z, if t == 0 && z % 4 == 0 { STEEL_DARK } else { glow });
        }
        for x in hall..=x1 {
            k.put(x, y + 6, z0, if t == 0 && x % 4 == 0 { STEEL_DARK } else { glow });
        }
        lights(k, (hall + 1, z0 + 2, core - 1, z1 - 2), y + 6, (3, 6), LED_BLUE);
    }
    // to the street: a shop below, and over it a window with the ends of the rows in it
    for x in hall..=x1 {
        for y in 1..=5 {
            let s = match (x, y) {
                (15 | 19 | 25, _) => q.rib,
                (16..=18, 1..=5) => if y == 1 { q.rib } else { [GLYPH_PINK, GLYPH_CYAN, GLYPH_AMBER, GLYPH_RED][((x + y) % 4) as usize] },
                (21, 1..=2) => AIR,
                (_, 1) => q.rib,
                (_, 5) => q.rib,
                (20..=22, 3..=4) => LED_WHITE,
                (20 | 22, _) => q.pale,
                _ => if t <= 1 { GLASS_FROST } else { q.glass },
            };
            k.put(x, y, z0, s);
        }
        for f in 1..3 {
            for y in 1..=5 {
                let a = f * 6 + y;
                k.put(x, a, z0, if x == hall || x == core || x == x1 { q.rib } else if y == 5 || x > core && y != 3 { q.wall } else { GLASS });
            }
        }
    }
    k.door(21, 1, z0, N, if t <= 1 { DOOR_STEEL } else { DOOR_GLASS });
    for x in 19..=x1 {
        k.put(x, 6, 1, if x == 21 { q.lamp } else { st(q.rib, shape::SLAB) });
    }
    // ---- the shop, and behind it where it is gone through by hand
    for x in 20..=22 {
        k.bench(if x == 20 { ST_REGISTER } else { ST_COUNTER }, x, 1, 7, S);
    }
    k.fill((core + 1, 1, 11), (x1 - 1, 5, 11), q.wall);
    k.prop(p::WANTED_BOARD, 24.6, 1.0, 5.2, 3.0);
    k.prop(p::PART_SCALE, 20.6, 1.0, 5.2, 1.0);
    row(k, &[p::PARTS_CABINET, p::CELL_RACK], (20.2, 11.0), 1.0, N, 0.1);
    k.gap((core, 1, 9), S, 1, 3);
    k.gap((23, 1, 11), N, 1, 3);
    k.gap((core, 1, 12), S, 1, 3);
    for z in 12..=z1 - 1 {
        k.put(core, 5, z, q.wall);
    }
    belt(k, 3, (22.4, 14.6), 1.0, false);
    row(k, &[p::PART_BIN, p::PART_BIN, p::PART_BIN, p::PART_BIN, p::PART_BIN], (x1 as f32, 14.0), 1.0, W, 0.4);
    k.bench(ST_WORKBENCH, 20, 1, 16, E);
    k.bench(ST_WORKBENCH, 20, 1, 21, E);
    row(k, &[p::ARM_RACK, p::LEG_RACK], (20.4, z1 as f32), 1.0, N, 0.1);
    k.gap((hall, 1, 11), S, 1, 4);
    k.gap((hall, 1, 12), S, 1, 4);
    k.gap((hall, 1, 13), S, 1, 4);
    // ---- up: a stair at the back of the core, and doors through to the rows
    k.switchback((24, 5), S, 3, 6, 12, STEEL_DARK, STEEL);
    k.switchback((18, 4), S, 3, 0, 6, STEEL_DARK, STEEL);
    k.gap((core, 7, 4), S, 1, 3);
    k.gap((core, 13, 4), S, 1, 3);
    k.gap((core, 7, 28), S, 1, 3);
    for y in [6, 12] {
        k.hem((hall + 1, z0 + 1, x1 - 1, z1 - 1), y, STEEL);
    }
    k.bench(ST_DESK, 22, 7, 16, S);
    k.bench(ST_TERMINAL, 22, 7, 20, S);
    row(k, &[p::FILES, p::FILES, p::FILES, p::PARTS_CABINET], (x1 as f32, 14.0), 7.0, W, 0.1);
    row(k, &[p::TRUNK_RAIL, p::TRUNK_RAIL], (x1 as f32, 14.0), 13.0, W, 0.6);
    row(k, &[p::PART_BIN, p::PART_BIN, p::PART_BIN], (core as f32 + 1.0, 14.0), 13.0, E, 0.5);
    for (f, y) in tops.into_iter().enumerate() {
        lights(k, (core + 1, z0 + 1, x1 - 1, z1 - 1), y, (5, 6), if f == 0 { q.lamp } else { LAMP_TUBE });
    }
    k.place("partsyard", (2, 3, 14, z1 - 1), 1);
    clutter(k, &[(p::BARREL, At::Wall, 2), (p::SCRAP_BALE, At::Wall, 3), (p::PART_BIN, At::Wall, 1)]);
    k.place("crusher", (6, 21, 13, z1 - 1), 1);
    k.place("rackhall", (hall + 1, 3, core - 1, z1 - 1), 1);
    k.place("rackhall", (hall + 1, 3, core - 1, z1 - 1), 7);
    k.place("rackhall", (hall + 1, 3, core - 1, z1 - 1), 13);
    k.place("partshop", (core + 1, 3, x1 - 1, 10), 1);
    clutter(k, &[(p::HAND_BOARD, At::Hung, 1), (p::FACE_BOARD, At::Hung, 1), (p::LIMB_STAND, At::Wall, 1), (p::CLOCK, At::Hung, 1)]);
    k.place("partsorting", (core + 1, 12, x1 - 1, z1 - 1), 1);
    clutter(k, &[(p::LOCKER, At::Wall, 3), (p::WALL_CHART, At::Hung, 2), (p::CLOCK, At::Hung, 1), (p::BARREL, At::Wall, 2), (p::CRATE_S, At::Wall, 2), (p::TOOL_TROLLEY, At::Wall, 1), (p::OIL_PUMP, At::Wall, 1)]);
    k.place("office", (core + 1, 12, x1 - 1, z1 - 1), 7);
    clutter(k, &[(p::WATER_COOLER, At::Wall, 1), (p::FILES, At::Wall, 2), (p::SCREEN_WALL, At::Hung, 1), (p::CLOCK, At::Hung, 1), (p::BENCH, At::Wall, 1), (p::TRASH, At::Wall, 1), (p::POT_PLANT, At::Wall, 1), (p::PARTS_CABINET, At::Wall, 2), (p::WALL_CHART, At::Hung, 1), (p::SOFA, At::Wall, 1)]);
    k.place("partstore", (core + 1, 12, x1 - 1, z1 - 1), 13);
    clutter(k, &[(p::CRATE_S, At::Wall, 4), (p::ARM_RACK, At::Wall, 1), (p::LEG_RACK, At::Wall, 1), (p::PARTS_CABINET, At::Wall, 2), (p::BARREL, At::Wall, 1)]);
    k.walls((hall, z0, x1, z1), 19, 19, q.rib);
    for (x, z) in [(18, 8), (21, 12), (18, 20)] {
        k.put(x, 19, z, AC_UNIT);
    }
    k.sign(21, 5, z0 - 1, N);
    k.storeys = 3;
    k.entry(21, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::arch::{builds, kin, ARCHES};
    use crate::civ::history::{History, Kind as Size};
    use crate::civ::plan::{build, Order, Plan};
    use crate::civ::style::style_as;
    use crate::civ::town::{plan_town, ROAD, WALK};
    use crate::civ::ways::Walk;
    use crate::life::folk::role_at;
    use crate::life::person::Role;
    use crate::life::space::prop_box;
    use crate::rng::Rng;
    use crate::world::berths;
    use std::collections::{BTreeSet, VecDeque};

    const ALL: [u16; 4] = [ANDROID_FACTORY, RECYCLER, ANDROID_WORKS, RECLAIM_YARD];
    fn order(a: u16, tier: u8, seed: u64) -> Order {
        Order { arch: a, culture: if ARCHES[a as usize].who == 1 << KURO { KURO } else { METRO }, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None }
    }
    /// Each of them as five purses would have it, and three times over.
    fn some() -> Vec<Plan> {
        let mut v = vec![];
        for a in ALL {
            for tier in 0..5u8 {
                for seed in 0..3u64 {
                    v.push(build(&order(a, tier, 40 + seed * 17 + tier as u64)));
                }
            }
        }
        v
    }
    fn name(p: &Plan) -> String {
        format!("{} (class {}, seed {})", ARCHES[p.order.arch as usize].name, p.order.tier, p.order.seed)
    }

    /// The numbers of everybody else are what they were, and each of the two peoples has its own two.
    #[test]
    fn they_stand_at_the_end_of_the_table() {
        assert_eq!(ANDROID_FACTORY, 298, "something has been put in before them, and every saved world takes one house for another now");
        // (and what has come since stands behind them: `ledger/buildings.txt`)
        assert!(END as usize <= ARCHES.len());
        for c in 0..10u8 {
            assert_eq!(ALL.into_iter().filter(|a| builds(c, *a)).count(), if matches!(c, METRO | KURO) { 2 } else { 0 });
        }
        for c in [METRO, KURO] {
            let [a, b] = both(c);
            assert!(builds(c, a) && builds(c, b) && makes(a) && unmakes(b) && kin(a) == ANDROID_FACTORY && kin(b) == RECYCLER);
        }
    }

    /// Whoever settles in a modern town finds both of them there, on a street, with the door to it.
    #[test]
    fn both_stand_in_every_town_and_capital_of_the_modern_peoples() {
        let mut n = 0;
        let mut poor = 0;
        for seed in [3u64, 5, 21] {
            let map = crate::world::map::Map::generate(seed);
            let h = History::write(&map);
            let v: Vec<_> = h.living().filter(|s| matches!(s.culture, METRO | KURO) && matches!(s.kind, Size::Town | Size::Capital)).collect();
            let next = std::sync::atomic::AtomicUsize::new(0);
            let seen = parking_lot::Mutex::new(vec![]);
            std::thread::scope(|sc| {
                for _ in 0..4 {
                    sc.spawn(|| loop {
                        let Some(s) = v.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                        let t = plan_town(&map, s, &[]);
                        for a in both(s.culture) {
                            let l = t.lots.iter().find(|l| l.order.arch == a && l.plot == 0);
                            let l = l.unwrap_or_else(|| panic!("{} (seed {seed}, {:?}, {} people) has no {}", s.name, s.kind, s.people, ARCHES[a as usize].name));
                            let near = (-5..=5).any(|p| (-5..=5).any(|q| matches!(t.tile_at(l.entry[0] + p, l.entry[2] + q), ROAD | WALK)));
                            assert!(near, "there is no street before the {} of {}", ARCHES[a as usize].name, s.name);
                            seen.lock().push((s.name.clone(), a, l.order.tier));
                        }
                    });
                }
            });
            let seen = seen.into_inner();
            assert_eq!(seen.len(), v.len() * 2);
            poor += seen.iter().filter(|q| q.2 <= 1).count();
            n += v.len();
        }
        eprintln!("{n} modern towns and capitals, {poor} of the houses in poor quarters");
        assert!(n >= 6, "only {n} modern towns in three worlds");
    }

    /// Everything that is wrong with any of them, at once: one learns more from the list than from the first of it.
    fn held(bad: Vec<String>) {
        let n = bad.len();
        assert!(bad.is_empty(), "{n} things are wrong:\n  {}", bad.into_iter().take(40).collect::<Vec<_>>().join("\n  "));
    }

    /// One of them on open ground, and what light there is in it with every lamp on: red, green, blue, and the sky.
    fn lit(q: &Plan) -> impl Fn(i32, i32, i32) -> [u8; 4] {
        use crate::world::chunk::{ix, ColRef, Column};
        const UP: i32 = 40;
        let v: Vec<ColRef> = (0..16)
            .map(|i| {
                let (cx, cz) = (i % 4 - 1, i / 4 - 1);
                let mut c = Column::empty(cx, cz);
                for z in 0..32 {
                    for x in 0..32 {
                        for y in 0..=UP {
                            c.set(x, y, z, STONE);
                        }
                        for y in -q.c.below..q.c.h {
                            let s = q.c.get(cx * 32 + x, y, cz * 32 + z);
                            if s != KEEP {
                                c.set(x, UP + y, z, s);
                            }
                        }
                    }
                }
                c.rebuild_top();
                std::sync::Arc::new(parking_lot::RwLock::new(c))
            })
            .collect();
        let l: Vec<_> = (0..4).map(|i| crate::world::light::solve(&std::array::from_fn(|k| v[(i / 2 + k / 3) * 4 + i % 2 + k % 3].clone()), &mut Default::default())).collect();
        move |x, y, z| {
            let v = l[((z >> 5) * 2 + (x >> 5)) as usize][((UP + y) >> 5) as usize].get(ix(x & 31, UP + y, z & 31));
            [8, 4, 0, 12].map(|s| (v >> s & 15) as u8)
        }
    }

    /// Somebody lies there and is seen to, and somebody else stands on a shelf and looks out: one ought to be able to see them. So there is a
    /// light over every bench, and the lamps of a hall of racks reach the faces in them.
    #[test]
    fn it_is_not_done_in_the_dark() {
        let (mut bad, mut least, mut n) = (vec![], [15u8; 2], [0; 2]);
        for q in some() {
            let l = lit(&q);
            for t in &q.c.props {
                let bench = matches!(t.kind, p::ASSEMBLY_BENCH | p::DIAGNOSTIC_FRAME);
                if !bench && berths::sockets(t.kind) == 0 {
                    continue;
                }
                let [x, y, z] = t.pos.map(|v| v.floor() as i32);
                // (whoever lies out in the yard has the sky)
                if !bench && l(x, y + 1, z)[3] >= 12 {
                    continue;
                }
                // (whatever is over it, or before it)
                let k = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(|(a, b)| l(x + a, y + 1, z + b)).map(|c| c[0].max(c[1]).max(c[2])).max().unwrap_or(0);
                let i = !bench as usize;
                (least[i], n[i]) = (least[i].min(k), n[i] + 1);
                if k < [9, 5][i] {
                    bad.push(format!("{}: {} at {:?} has {k}", name(&q), DEFS[t.kind as usize].name, t.pos));
                }
            }
        }
        eprintln!("{} benches with at least {} on them, {} places for a head with {}", n[0], least[0], n[1], least[1]);
        held(bad);
    }

    /// A bench nobody has a word for is a table: all of these have somebody who works at them, the one nearest the street
    /// first of all, and there is somebody to sell, somebody to mend, somebody to write it down.
    #[test]
    fn every_bench_in_them_is_somebodys() {
        let mut bad = vec![];
        for p in some() {
            let mut v = vec![];
            for y in 1..p.c.h {
                for z in 0..p.c.d {
                    for x in 0..p.c.w {
                        let s = p.c.get(x, y, z);
                        if s != KEEP && fast()[id(s) as usize].kind == Kind::Model {
                            v.push(role_at(id(s), p.order.arch));
                        }
                    }
                }
            }
            let has = |r: Role, n: usize| v.iter().filter(|q| **q == r).count() >= n;
            let known = v.iter().all(|r| *r != Role::None) && has(Role::Keeper, 2) && has(Role::Mechanic, 2) && has(Role::Clerk, 1) && has(Role::Engineer, 1) && (makes(p.order.arch) || has(Role::Guard, 1));
            if !known || !(7..=18).contains(&v.len()) {
                bad.push(format!("{}: {v:?}", name(&p)));
            }
        }
        held(bad);
    }

    /// One can walk to every room of them, on every floor, and to nearly all of the floor of each.
    #[test]
    fn every_room_can_be_walked_to() {
        let mut bad = vec![];
        for p in some() {
            let k = Walk::of(&p.c);
            for r in &p.c.rooms {
                let (mut all, mut got) = (0, 0);
                for z in r.z0..=r.z1 {
                    for x in r.x0..=r.x1 {
                        let open = (0..2).all(|q| matches!(p.c.get(x, r.y + q, z), AIR | KEEP)) && full_opaque(p.c.get(x, r.y - 1, z));
                        let under = p.c.props.iter().any(|q| DEFS[q.kind as usize].solid && { let b = prop_box(q); (b[1] - r.y as f32).abs() < 1.0 && x as f32 + 0.5 > b[0] - 0.3 && (x as f32 + 0.5) < b[3] + 0.3 && z as f32 + 0.5 > b[2] - 0.3 && (z as f32 + 0.5) < b[5] + 0.3 });
                        if open && !under {
                            all += 1;
                            got += k.near(x, r.y, z) as i32;
                        }
                    }
                }
                if all < 7 || got * 100 < all * 86 {
                    bad.push(format!("{} of {}: one gets to {got} squares of {all}", r.kind, name(&p)));
                }
            }
            if p.c.rooms.len() < 5 {
                bad.push(format!("{} has only {} rooms", name(&p), p.c.rooms.len()));
            }
        }
        held(bad);
    }

    /// Somebody three metres tall and a metre across comes in from the street, is mended, and goes out again.
    #[test]
    fn the_large_ones_fit_in() {
        let mut bad = vec![];
        for p in some() {
            let c = &p.c;
            let furn: Vec<[f32; 6]> = c.props.iter().filter(|q| DEFS[q.kind as usize].solid && q.pos[1] < 2.0).map(prop_box).collect();
            let free = |x: i32, z: i32| {
                x >= 0 && z >= 0 && x < c.w && z < c.d
                    && (1..=3).all(|y| { let s = c.get(x, y, z); matches!(s, AIR | KEEP) || passable(s) && fast()[id(s) as usize].kind != Kind::Door })
                    && !furn.iter().any(|b| x as f32 + 0.95 > b[0] && (x as f32 + 0.05) < b[3] && z as f32 + 0.95 > b[2] && (z as f32 + 0.05) < b[5])
            };
            let mut seen = BTreeSet::new();
            let mut open: VecDeque<(i32, i32)> = (0..c.w).filter(|x| free(*x, 0)).map(|x| (x, 0)).collect();
            while let Some((x, z)) = open.pop_front() {
                for (a, b) in DIR {
                    if free(x + a, z + b) && seen.insert((x + a, z + b)) {
                        open.push_back((x + a, z + b));
                    }
                }
            }
            for kind in if makes(p.order.arch) { ["fitters", "assembly"] } else { ["partsyard", "crusher"] } {
                let n = c.rooms.iter().find(|r| r.kind == kind).map_or(0, |r| seen.iter().filter(|q| (r.x0..=r.x1).contains(&q.0) && (r.z0..=r.z1).contains(&q.1)).count());
                if n < 16 {
                    bad.push(format!("a labour robot gets to {n} squares of the {kind} of {}", name(&p)));
                }
            }
        }
        held(bad);
    }

    /// Whatever has a place for a head is set down first, so that its number never depends on the chairs.
    #[test]
    fn whoever_is_in_a_rack_was_set_down_first() {
        for p in some() {
            let n = p.c.props.iter().take_while(|q| berths::sockets(q.kind) > 0).count();
            assert!(p.c.props[n..].iter().all(|q| berths::sockets(q.kind) == 0), "{}", name(&p));
            let places: usize = p.c.props.iter().map(|q| berths::sockets(q.kind)).sum();
            assert!(places >= 40, "{} has room for {places}", name(&p));
            let stands = p.c.props.iter().filter(|q| berths::holds_body(q.kind)).count();
            let pegs: usize = p.c.props.iter().map(|q| berths::pegs(q.kind)).sum();
            if makes(p.order.arch) {
                assert!(stands >= 8 && pegs >= 12, "{}: {stands} {pegs}", name(&p));
            } else {
                assert!(pegs >= 4 && p.c.props.iter().filter(|q| matches!(q.kind, p::PART_HEAP | p::HEAD_HEAP)).count() >= 4);
            }
        }
    }

    /// Everything stands on something, and nothing stands in anything else.
    #[test]
    fn nothing_floats_and_nothing_is_walled_in() {
        let mut bad = vec![];
        for p in some() {
            for (i, q) in p.c.props.iter().enumerate() {
                let d = &DEFS[q.kind as usize];
                let [x, y, z] = q.pos;
                // (what hangs on a wall has been looked at by whoever hung it: `lately`, and `plan` for the hours beside the door)
                if q.kind == p::DOOR_BOARD || !d.solid && (y - y.round()).abs() > 0.02 {
                    continue;
                }
                let foot = |a: f32, b: f32| {
                    let s = p.c.get((x + a).floor() as i32, (y - 0.01).floor() as i32, (z + b).floor() as i32);
                    s == KEEP && y <= 1.01 || s != KEEP && !passable(s)
                };
                let on = p.c.props.iter().any(|k| { let b = prop_box(k); (b[4] - y).abs() < 0.12 && x > b[0] - 0.1 && x < b[3] + 0.1 && z > b[2] - 0.1 && z < b[5] + 0.1 });
                if !on && ![(0.0, 0.0), (0.2, 0.2), (-0.2, -0.2)].iter().all(|(a, b)| foot(*a, *b)) {
                    bad.push(format!("the {} at {:?} of {} has nothing under it", d.name, q.pos, name(&p)));
                }
                // its middle is in the open, from the floor up
                for k in 0..((d.size[1] / 32.0).min(3.0).ceil() as i32) {
                    let s = p.c.get(x.floor() as i32, y.floor() as i32 + k, z.floor() as i32);
                    if s != KEEP && !passable(s) && !(shape::PLATE..=shape::CEIL).contains(&(meta(s) & 31)) && meta(s) & 31 < shape::PLATE_L {
                        bad.push(format!("the {} at {:?} of {} stands in {}", d.name, q.pos, name(&p), BLOCKS[id(s) as usize].name));
                    }
                }
                // and no two solid things are in one place
                if d.solid {
                    let a = prop_box(q);
                    for k in p.c.props[..i].iter().filter(|k| DEFS[k.kind as usize].solid) {
                        let b = prop_box(k);
                        let deep = |n: usize| (a[n + 3].min(b[n + 3]) - a[n].max(b[n])).max(0.0);
                        // (the belt is meant to reach over the edge of the machine, and heaps lie against one another)
                        let meant = matches!((q.kind, k.kind), (p::CRUSHER, p::CLIMBING_BELT) | (p::CLIMBING_BELT, p::CRUSHER) | (p::PART_HEAP, p::PART_HEAP));
                        if !meant && deep(0).min(deep(2)) > 0.25 && deep(1) > 0.2 {
                            bad.push(format!("the {} and the {} of {} are in one place, at {:?}", d.name, DEFS[k.kind as usize].name, name(&p), q.pos));
                        }
                    }
                }
            }
        }
        held(bad);
    }

    /// They are not all one house: another plan, or the other way round, or another colour.
    #[test]
    fn no_two_towns_have_the_same_one() {
        for a in ALL {
            let mut plans = BTreeSet::new();
            let mut looks = BTreeSet::new();
            for seed in 0..12u64 {
                let p = build(&order(a, 2, 700 + seed));
                plans.insert(p.c.rooms.iter().map(|r| (r.kind, r.x0, r.z0, r.y)).collect::<Vec<_>>());
                looks.insert(p.c.b.iter().fold(7u64, |h, s| crate::rng::splitmix(h ^ *s as u64)));
            }
            assert!(plans.len() >= if a == ANDROID_FACTORY { 4 } else { 2 }, "{} ground plans of {}", plans.len(), ARCHES[a as usize].name);
            assert!(looks.len() >= 10);
        }
    }

    /// Turned over twice it is what it was, moving parts and all.
    #[test]
    fn the_back_of_the_paper_has_a_back() {
        for a in ALL {
            let o = order(a, 2, 9);
            let mut r = Rng::new(5);
            let s = style_as(o.culture, 2, 0, 3);
            let (w, d) = (ARCHES[a as usize].w.0, ARCHES[a as usize].d.0);
            let mut k = Work::new(&o, &s, w, d, &mut r);
            match a { ANDROID_FACTORY => { mill(&mut k); } RECYCLER => { town_yard(&mut k); } ANDROID_WORKS => black_works(&mut k), _ => head_wall(&mut k) }
            let was = k.c.clone();
            turn_over(&mut k);
            assert!(k.c.b != was.b);
            // (somebody on a mover passes the same spots, seen in a mirror)
            for (m, q) in k.c.movers.iter().zip(&was.movers) {
                let ((a, _), (b, _)) = (m.pose(3.7, 2.0, 5.0), q.pose(3.7, 2.0, 5.0));
                assert!((m.at[0] + a.x + q.at[0] + b.x - w as f32).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3 && (a.z - b.z).abs() < 1e-3);
            }
            turn_over(&mut k);
            // (a belt has gone round by half a turn twice over: that is the same way again, to the last digit but one)
            let same = |a: f32, b: f32| (a - b).sin().abs() < 1e-4 && (a - b).cos() > 0.0;
            assert!(k.c.b == was.b && k.c.props.iter().zip(&was.props).all(|(a, b)| (a.pos[0] - b.pos[0]).abs() < 1e-4 && same(a.yaw, b.yaw)) && k.c.marks.iter().zip(&was.marks).all(|(a, b)| a.at == b.at && a.dir == b.dir));
        }
    }
}
