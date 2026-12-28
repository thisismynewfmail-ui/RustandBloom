//! What can be seen from where.
//!
//! A section, thirty-two metres a side, is open or shut from each of its six sides to every other: through air, glass, leaves
//! and whatever else does not fill its cell. One sees what a straight look could reach through sections that let it pass, and a
//! look never turns back on itself. So the caves under a town, which are more to draw than the town, are left out until
//! somebody goes down into them, and so is what lies behind a hill.

use super::block::{full_opaque, State, AIR};
use super::chunk::{ix, Sec, HEIGHT, SECTIONS};
use rustc_hash::FxHashMap;

/// Sides: 0 and 1 toward less and more x, 2 and 3 down and up, 4 and 5 toward less and more z. One bit for every two of them
/// between which there is a way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ways(u16);

fn bit(a: usize, b: usize) -> u16 {
    let (a, b) = (a.min(b), a.max(b));
    1 << (a * 5 - a * (a.max(1) - 1) / 2 + b - a - 1)
}

impl Ways {
    pub const OPEN: Ways = Ways(0x7FFF);
    pub const SHUT: Ways = Ways(0);
    pub fn through(self, a: usize, b: usize) -> bool {
        a != b && self.0 & bit(a, b) != 0
    }
    /// Poured full of water from every opening in its sides: which others does it come out of?
    pub fn of(s: &Sec) -> Ways {
        let cells = match s {
            Sec::Same(v) => return if full_opaque(*v) { Ways::SHUT } else { Ways::OPEN },
            Sec::Full(c) => c,
        };
        let shut = |v: State| v != AIR && full_opaque(v);
        let mut seen = vec![false; 32 * 32 * 32];
        let mut out = 0u16;
        let mut todo: Vec<(i8, i8, i8)> = Vec::with_capacity(512);
        for a in 0..32 {
            for b in 0..32 {
                for (x, y, z) in [(0, a, b), (31, a, b), (a, 0, b), (a, 31, b), (a, b, 0), (a, b, 31)] {
                    let i = ix(x, y, z);
                    if seen[i] || shut(cells[i]) {
                        continue;
                    }
                    seen[i] = true;
                    todo.push((x as i8, y as i8, z as i8));
                    let mut sides = 0u8;
                    while let Some((x, y, z)) = todo.pop() {
                        sides |= (x == 0) as u8 | ((x == 31) as u8) << 1 | ((y == 0) as u8) << 2 | ((y == 31) as u8) << 3 | ((z == 0) as u8) << 4 | ((z == 31) as u8) << 5;
                        for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                            let (x, y, z) = (x + dx, y + dy, z + dz);
                            if (x | y | z) & !31 != 0 {
                                continue;
                            }
                            let i = ix(x as i32, y as i32, z as i32);
                            if !seen[i] && !shut(cells[i]) {
                                seen[i] = true;
                                todo.push((x, y, z));
                            }
                        }
                    }
                    for a in 0..6 {
                        for b in a + 1..6 {
                            if sides >> a & sides >> b & 1 == 1 {
                                out |= bit(a, b);
                            }
                        }
                    }
                    if out == Ways::OPEN.0 {
                        return Ways::OPEN;
                    }
                }
            }
        }
        Ways(out)
    }
}

/// For every column as far as `r` away, which of its sections a look from `at` may reach: a bit each. `ways` says how open one
/// is; what nobody knows of yet counts as open.
pub fn seen(at: [f32; 3], r: i32, ways: &dyn Fn((i32, i32), usize) -> Ways) -> FxHashMap<(i32, i32), u16> {
    let (cx, cz) = ((at[0].floor() as i32) >> 5, (at[2].floor() as i32) >> 5);
    let cy = (at[1].floor() as i32).clamp(0, HEIGHT - 1) >> 5;
    let mut out: FxHashMap<(i32, i32), u16> = FxHashMap::default();
    let n = (r + 1) as usize;
    // one eighth of the world after another; in each, looks only go outward, and what comes first is done first
    let mut came = vec![0u8; n * SECTIONS * n];
    for eighth in 0..8 {
        let (dx, dy, dz) = (if eighth & 1 == 0 { 1 } else { -1 }, if eighth & 2 == 0 { 1 } else { -1 }, if eighth & 4 == 0 { 1 } else { -1 });
        let high = if dy > 0 { SECTIONS as i32 - cy } else { cy + 1 } as usize;
        // the side a look goes out by, and the one it comes in by, along each axis
        let to = [(dx > 0) as usize, 2 + (dy > 0) as usize, 4 + (dz > 0) as usize];
        came.fill(0);
        let i = |a: usize, b: usize, c: usize| (a * SECTIONS + b) * n + c;
        came[0] = 7;
        for a in 0..n {
            for b in 0..high {
                for c in 0..n {
                    let m = came[i(a, b, c)];
                    if m == 0 || (a * a + c * c) as i32 > r * r {
                        continue;
                    }
                    let (k, sy) = ((cx + dx * a as i32, cz + dz * c as i32), (cy + dy * b as i32) as usize);
                    *out.entry(k).or_insert(0) |= 1 << sy;
                    let w = if a + b + c == 0 { Ways::OPEN } else { ways(k, sy) };
                    for (axis, (p, q, s)) in [(a + 1, b, c), (a, b + 1, c), (a, b, c + 1)].into_iter().enumerate() {
                        if p < n && q < high && s < n && (0..3).any(|e| m >> e & 1 == 1 && w.through(to[e] ^ 1, to[axis])) {
                            came[i(p, q, s)] |= 1 << axis;
                        }
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::block::{GLASS, STONE};
    use super::*;

    fn filled(f: impl Fn(i32, i32, i32) -> State) -> Sec {
        let mut v = vec![AIR; 32 * 32 * 32];
        for y in 0..32 {
            for z in 0..32 {
                for x in 0..32 {
                    v[ix(x, y, z)] = f(x, y, z);
                }
            }
        }
        Sec::Full(v.into_boxed_slice())
    }

    #[test]
    fn every_two_sides_have_a_bit_of_their_own() {
        let mut all = 0;
        for a in 0..6 {
            for b in a + 1..6 {
                assert!(all & bit(a, b) == 0 && bit(a, b) == bit(b, a));
                all |= bit(a, b);
            }
        }
        assert_eq!(all, Ways::OPEN.0);
    }

    #[test]
    fn a_tunnel_is_open_at_its_ends() {
        let w = Ways::of(&filled(|_, y, z| if (10..13).contains(&y) && (10..13).contains(&z) { AIR } else { STONE }));
        assert!(w.through(0, 1) && w.through(1, 0));
        assert!((0..6).all(|a| (a + 1..6).all(|b| (a, b) == (0, 1) || !w.through(a, b))));
        // a room with no door leads nowhere, and a pane of glass hides nothing
        assert_eq!(Ways::of(&filled(|x, y, z| if [x, y, z].iter().all(|v| (3..20).contains(v)) { AIR } else { STONE })), Ways::SHUT);
        assert_eq!(Ways::of(&filled(|x, _, _| if x == 7 { GLASS } else { AIR })), Ways::OPEN);
        let half = Ways::of(&filled(|_, y, _| if y < 9 { STONE } else { AIR }));
        assert!(half.through(0, 5) && half.through(3, 4) && !half.through(2, 3) && !half.through(0, 2));
    }

    /// Solid ground up to the third section with one shaft in it, and a gallery at the bottom that runs away to one side.
    #[test]
    fn nobody_sees_the_caves_from_the_meadow() {
        let ground = Ways::of(&filled(|_, y, _| if y < 9 { STONE } else { AIR }));
        let ways = |(x, z): (i32, i32), sy: usize| match (x, sy, z) {
            (_, 3.., _) => Ways::OPEN,
            (4, 2, 0) => Ways::OPEN,                      // a pit in the meadow
            (_, 2, _) => ground,
            (_, 1, 0) if x >= 4 => Ways::OPEN,            // the gallery it leads to
            _ => Ways::SHUT,
        };
        let v = seen([16.0, 80.0, 16.0], 8, &ways);
        let has = |x: i32, sy: usize, z: i32| v.get(&(x, z)).is_some_and(|b| b >> sy & 1 == 1);
        assert!(has(8, 2, 0) && has(-8, 2, 0) && has(0, 11, 0) && has(3, 3, -5));
        assert!(has(4, 1, 0) && has(5, 1, 0), "down the pit, and on along the gallery");
        // (what is right under one's feet is not asked about: one may stand in a hole)
        assert!(!has(3, 1, 0) && !has(-4, 1, 0) && !has(5, 1, 2), "but not back the way one came, nor through the rock");
        // from down there one sees along it, and up the pit
        let v = seen([4.0 * 32.0 + 9.0, 40.0, 9.0], 8, &ways);
        assert!(v[&(7, 0)] >> 1 & 1 == 1 && v[&(4, 0)] >> 5 & 1 == 1 && v.get(&(4, 3)).is_none_or(|b| b >> 1 & 1 == 0));
    }
}
