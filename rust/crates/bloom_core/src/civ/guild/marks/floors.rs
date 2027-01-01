//! Floor plans, a letter to a block.
//!
//! Where it matters which room lies beside which (one is not brought to the cells through the waiting room), somebody has drawn
//! the floor, and it is built as it was drawn. A row of letters is a row of blocks, the street at the top:
//!
//! `#` wall, `=` a window in it, `h` a small one high up with bars, `D` a door, `A` a way through without one, `X` a door of
//! bars, `B` bars, `G` a wall of glass, `C` a counter with glass over it, `c` one without, `O` a pillar, `.` a passage, a blank
//! is out of doors. Any other small letter is a room, as far as the letter goes; `rooms` says what it is for, and it is
//! furnished for that. `s` is a stair, and is left for whoever builds the stair.

use crate::civ::canvas::KEEP;
use crate::civ::own::Work;
use crate::world::block::*;
use crate::world::props::p;

/// What such a floor is made of.
#[derive(Clone, Copy)]
pub struct Made {
    pub outer: State,
    /// under the windows and over them
    pub band: State,
    pub inner: State,
    pub floor: State,
    /// in passages
    pub hall: State,
    /// the slab over it
    pub slab: State,
    pub glass: Id,
    pub door: Id,
    pub front: Id,
}

pub type Rooms = [(char, &'static str)];

/// Build one: the corner of the plan, the height of its floor, how high it is inside.
pub fn storey(k: &mut Work, (x0, z0): (i32, i32), y: i32, high: i32, rows: &[&str], m: &Made, rooms: &Rooms) {
    let g: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    let (w, d) = (g[0].len() as i32, g.len() as i32);
    debug_assert!(g.iter().all(|r| r.len() as i32 == w), "{:?}", rows.iter().map(|r| r.len()).collect::<Vec<_>>());
    let at = |a: i32, b: i32| if a < 0 || b < 0 || a >= w || b >= d { ' ' } else { g[b as usize].get(a as usize).copied().unwrap_or(' ') };
    let solid = |c: char| matches!(c, '#' | '=' | 'h' | 'D' | 'A' | 'X' | 'B' | 'G' | 'C' | 'c');
    for b in 0..d {
        for a in 0..w {
            let c = at(a, b);
            if c == ' ' {
                continue;
            }
            let (x, z) = (x0 + a, z0 + b);
            // which side of it is out of doors, if any
            let out = DIR.iter().position(|(p, q)| at(a + p, b + q) == ' ');
            // a wall that goes from left to right has walls on both sides of it
            let along_x = solid(at(a - 1, b)) && solid(at(a + 1, b)) || !(solid(at(a, b - 1)) && solid(at(a, b + 1)));
            let dir = out.unwrap_or(if along_x { N } else { E });
            let wall = if out.is_some() { m.outer } else { m.inner };
            let passage = matches!(c, '.' | 'A' | 'D' | 'X' | 'C' | 'c' | 'B');
            k.put(x, y, z, if matches!(c, '#' | '=' | 'h') { if out.is_some() { m.band } else { m.slab } } else if passage { m.hall } else { m.floor });
            k.put(x, y + high + 1, z, if out.is_some() { m.band } else { m.slab });
            for h in 1..=high {
                let s = match c {
                    '#' | 'O' => wall,
                    '=' => if h >= 2 && h < high.max(4) { st(m.glass, shape::PANEL + ((dir + 2) % 4) as u16) } else { wall },
                    'h' => if h == high { st(BARS, shape::PANE) } else { wall },
                    'D' | 'X' | 'A' => if h < 3 { AIR } else if h == 3 && out.is_some() { st(m.glass, shape::PANEL + ((dir + 2) % 4) as u16) } else { wall },
                    'B' => st(BARS, shape::PANE),
                    'G' => if h == 1 { m.inner } else { st(GLASS_DARK, shape::PANE) },
                    'C' | 'c' => if h == 1 { PANEL_DARK } else if c == 'C' && h < 4 { st(GLASS_SHOP, shape::PANE) } else { AIR },
                    _ => AIR,
                };
                k.put(x, y + h, z, s);
            }
            match c {
                'D' => k.door(x, y + 1, z, dir, if out.is_some() { m.front } else { m.door }),
                'X' => k.door(x, y + 1, z, dir, DOOR_BARS),
                'C' | 'c' => k.put(x, y + 2, z, if c == 'C' && (a + b) % 4 != 1 { st(GLASS_SHOP, shape::PANE) } else { st(MARBLE, shape::CARPET) }),
                _ => {}
            }
        }
    }
    // ---- and what is in the rooms
    let mut seen = vec![false; (w * d) as usize];
    for b in 0..d {
        for a in 0..w {
            let c = at(a, b);
            if seen[(b * w + a) as usize] || !c.is_ascii_lowercase() || matches!(c, 's' | 'c' | 'h') {
                continue;
            }
            let mut r = (a, b, a, b);
            let mut open = vec![(a, b)];
            seen[(b * w + a) as usize] = true;
            while let Some((p, q)) = open.pop() {
                r = (r.0.min(p), r.1.min(q), r.2.max(p), r.3.max(q));
                for (i, j) in DIR {
                    let (p, q) = (p + i, q + j);
                    if at(p, q) == c && !seen[(q * w + p) as usize] {
                        seen[(q * w + p) as usize] = true;
                        open.push((p, q));
                    }
                }
            }
            let Some((_, what)) = rooms.iter().find(|r| r.0 == c) else { continue };
            let q = (x0 + r.0, z0 + r.1, x0 + r.2, z0 + r.3);
            match *what {
                "desks" => desks(k, q, y + 1),
                what => k.room(what, q, y + 1, y + high + 1),
            }
        }
    }
    let _ = KEEP;
}

/// A room full of desks: in pairs, face to face, lanes between that two people can pass in; files along the walls, a map, a board.
pub fn desks(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32) {
    let on = [p::TYPEWRITER, p::COMPUTER, p::PHONE, p::LAMP_TABLE, p::LETTER, p::MUG];
    let high = y as f32 + 26.0 / 32.0;
    let mut n = 0;
    let mut z = z0 + 2;
    while z + 2 <= z1 {
        let mut x = x0 + 1;
        while x + 2 < x1 {
            for (row, dir) in [(z, 0.0f32), (z + 1, 2.0)] {
                n += 1;
                let (px, pz) = (x as f32 + 1.0, row as f32 + 0.5);
                if n % 5 == 2 {
                    // (somebody has to sit here all day)
                    k.bench(ST_DESK, x + 1, y, row, if dir == 0.0 { N } else { S });
                    continue;
                }
                k.prop(p::DESK, px, y as f32, pz, dir);
                k.prop(p::CHAIR, px, y as f32, pz + if dir == 0.0 { -0.85 } else { 0.85 }, dir + 2.0);
                let a = on[n % 2];
                k.prop(a, px - 0.25, high, pz, dir);
                k.prop(on[2 + n % 4], px + 0.45, high, pz, dir);
            }
            x += 4;
        }
        z += 5;
    }
    for x in (x0 + 1..x1).step_by(3) { if k.free(x, y, z0) && k.r.chance(0.6) { k.prop(p::FILES, x as f32 + 0.5, y as f32, z0 as f32 + 0.45, 2.0); } }
    k.prop(p::CLOCK, (x0 + x1 + 1) as f32 * 0.5, y as f32 + 1.9, z1 as f32 + 0.93, 0.0);
    k.prop(p::COAT_RACK, x1 as f32 + 0.5, y as f32, z1 as f32 + 0.5, 0.0);
    for x in (x0 + 3..x1).step_by(6) { k.soft(x, y + 2, (z0 + z1) / 2, st(LAMP_TUBE, shape::CEIL)); }
    k.place("offices", (x0, z0, x1, z1), y);
}

/// Stairs in two flights within a well two across and `run + 2` long, whose corner is at (x, z): from a floor to the next.
pub fn stairs(k: &mut Work, (x, z): (i32, i32), dir: usize, y0: i32, y1: i32, m: Id, rail: Id) {
    let run = (y1 - y0) / 2;
    k.switchback((x, z), dir, run, y0, y1, m, rail);
}
