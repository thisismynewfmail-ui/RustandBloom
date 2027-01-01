//! Bays, drawn by hand.
//!
//! What is between two posts is a little picture: rows from the top down, a letter to a block. After a stroke comes what
//! stands before the wall, after another what stands before that. A letter says what something is there for, and not what it is
//! of, so that the same window is of oak in one house and of brass in the next (`ink`; a people has letters of its own). A
//! picture is as wide as it is drawn; in a wider bay its middle is repeated, in a narrower one left out. Where a storey is
//! higher than the picture, its topmost row goes on up.

use super::wall::*;
use super::Build;
use crate::world::block::*;

pub type Art = &'static [&'static str];

/// Which letter of `n` stands in a place of a bay `w` wide.
fn letter(n: usize, w: usize, i: usize) -> usize {
    let k = n.saturating_sub(1) / 2;
    if w <= k * 2 {
        // (too narrow for the middle of it, but one block is all middle)
        return if w == 1 { k } else if i < w.div_ceil(2) { i } else { n - (w - i) };
    }
    if i < k { i } else if i + k >= w { n - (w - i) } else { k }
}

impl Build<'_> {
    /// Draw a bay from `u` on, `w` wide, standing on the floor of a storey.
    pub fn bay(&mut self, q: &Face, u: i32, w: i32, art: Art) {
        self.bay_at(q, u, w, q.lo, q.high(), art);
    }
    /// The same, `high` blocks of it over the block at `y`.
    pub fn bay_at(&mut self, q: &Face, u: i32, w: i32, y: i32, high: i32, art: Art) {
        let tongue = super::tongue_of(self.k.o.culture);
        for h in 1..=high {
            let row = art[(art.len() as i32 - h).max(0) as usize];
            for (out, text) in row.split('/').enumerate() {
                let text = text.as_bytes();
                if text.is_empty() {
                    continue;
                }
                for i in 0..w {
                    let c = text[letter(text.len(), w as usize, i as usize)];
                    if c == b' ' {
                        continue;
                    }
                    let Some(s) = tongue.ink(self, c, u + i, q.f).or_else(|| self.ink(c, u + i, q.f)) else { continue };
                    if out == 0 {
                        self.wall(q, u + i, y + h, s);
                    } else if self.off(q, u + i, y + h, out as i32, s) && c == b'-' && q.f == 0 && out == 1 && h == 1 {
                        let (x, z) = q.at(u + i, 1);
                        self.shelves.push((x, y + h + 1, z, q.dir));
                    }
                }
            }
        }
    }

    /// What every letter means that means the same to everybody.
    fn ink(&self, c: u8, u: i32, f: i32) -> Option<State> {
        let m = &self.m;
        Some(match c {
            b'.' => AIR,
            // ---- in the wall
            b'w' => if f == 0 { m.wall } else { m.upper },
            b'a' => m.accent,
            b'f' => m.frame,
            b't' => m.trim,
            b'b' => m.base,
            b'c' => m.cornice,
            b'g' => pane(m.glass),
            b'G' => pane(m.shop),
            b'B' => pane(BARS),
            // ---- and before it: boards, posts, sills, brackets
            b'|' => flat(m.frame),
            b'!' => half(m.frame),
            b'i' => flat(m.trim),
            b'I' => half(m.trim),
            b'x' => flat(m.accent),
            b'q' => half(m.base),
            b's' => flat(if m.shutter == AIR { return None } else { m.shutter }),
            b'_' => sill(m.sill),
            b'-' => shelf(m.trim),
            b'n' => low(m.trim),
            b'=' => shelf(FLOWER_BOX),
            b'v' => corbel(m.trim),
            b'V' => corbel(m.frame),
            b'/' => return None,
            b'^' => slope(m.roof),
            b'~' => slope(if u % 2 == 0 { m.awning } else { m.stripe }),
            b'r' => lip(m.rail),
            b'+' => flat(m.rail),
            b'p' => post(m.frame),
            b'o' => post(m.trim),
            b'l' => m.lamp,
            b'y' => flat(m.metal),
            b'Y' => half(m.metal),
            b'z' => half(m.pipe),
            b'h' => beam(m.frame),
            b'j' => joist(m.frame),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fits_every_bay() {
        // three letters: an edge, a middle, an edge
        let line = |n: usize, w: usize| (0..w).map(|i| letter(n, w, i)).collect::<Vec<_>>();
        assert_eq!(line(3, 5), [0, 1, 1, 1, 2]);
        assert_eq!(line(3, 3), [0, 1, 2]);
        assert_eq!(line(3, 2), [0, 2]);
        assert_eq!(line(3, 1), [1]);
        assert_eq!(line(1, 4), [0; 4]);
        assert_eq!(line(5, 5), [0, 1, 2, 3, 4]);
        assert_eq!(line(5, 3), [0, 1, 4]);
        for n in 1..8 {
            for w in 1..12 {
                assert!(line(n, w).iter().all(|i| *i < n), "{n} {w}");
            }
        }
    }
}
