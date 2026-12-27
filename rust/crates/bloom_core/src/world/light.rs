//! Sky and coloured lamp light, flood-filled per column.
//!
//! Light travels at most 15 blocks, so a column's light depends only on itself and
//! a 15-block rim of its neighbours. Each column is solved whole on a worker with
//! no bookkeeping shared between chunks: an edit simply re-solves what it touches.

use super::block::*;
use super::chunk::*;
use super::props;

const R: i32 = 15;
const S: i32 = CS + 2 * R;

pub struct Scratch {
    cell: Vec<u16>,
    lit: Vec<u16>,
    q: Vec<u32>,
    next: Vec<u32>,
}
impl Default for Scratch {
    fn default() -> Self {
        Scratch { cell: vec![], lit: vec![], q: vec![], next: vec![] }
    }
}

/// `near` holds the 3x3 neighbourhood, row by row, centre at 4.
pub fn solve(near: &[ColRef; 9], sc: &mut Scratch) -> [Sec; SECTIONS] {
    let g: Vec<_> = near.iter().map(|c| c.read()).collect();
    let top = g.iter().map(|c| c.max_top()).max().unwrap_or(0).min(HEIGHT - 1) + 2;
    let h = top.clamp(2, HEIGHT);
    let n = (S * S * h) as usize;
    let at = |x: i32, y: i32, z: i32| ((y * S + z) * S + x) as usize;
    sc.cell.clear();
    sc.cell.resize(n, 0);
    sc.lit.clear();
    sc.lit.resize(n, 0);
    sc.q.clear();

    // copy the neighbourhood: attenuation in the low nibble, closed sides above it
    let ft = fast();
    let mut emit: Vec<(u32, u16)> = vec![];
    for z in 0..S {
        for x in 0..S {
            let (wx, wz) = (x - R + CS, z - R + CS);
            let c = &g[((wz >> 5) * 3 + (wx >> 5)) as usize];
            let (lx, lz) = (wx & 31, wz & 31);
            let t = c.top[(lz << 5 | lx) as usize] as i32;
            for s in 0..=((h - 1) >> 5) {
                let sec = &c.sec[s as usize];
                let (y0, y1) = (s * 32, ((s + 1) * 32).min(h));
                if let Sec::Same(v) = sec {
                    let d = dims(*v);
                    let e = ft[id(*v) as usize].light;
                    if d == 0 && e == 0 && closes(*v) == 0 {
                        continue;
                    }
                    for y in y0..y1 {
                        sc.cell[at(x, y, z)] = d | (closes(*v) as u16) << 8;
                    }
                    continue;
                }
                for y in y0..y1 {
                    let v = sec.get(ix(lx, y, lz));
                    if v == AIR {
                        continue;
                    }
                    let i = at(x, y, z);
                    sc.cell[i] = dims(v) | (closes(v) as u16) << 8;
                    let e = ft[id(v) as usize].light;
                    if e != 0 && !unlit(v) {
                        emit.push((i as u32, e));
                    }
                }
            }
            for y in t..h {
                sc.lit[at(x, y, z)] = 0xF000;
            }
        }
    }
    // lamps, candles and fires that are furniture rather than blocks
    for c in &g {
        for p in &c.props {
            if p.fill <= 0.5 {
                continue;
            }
            let def = &props::DEFS[p.kind as usize];
            let e = match def.what {
                props::Use::Light if matches!(p.culture, 2 | 3) => (14, 14, 13),
                props::Use::Light => (14, 11, 6),
                props::Use::Warm(_) => (14, 9, 4),
                _ => continue,
            };
            let (x, z) = (p.pos[0].floor() as i32 - g[4].cx * CS + R, p.pos[2].floor() as i32 - g[4].cz * CS + R);
            let y = (p.pos[1] + def.size[1] / 32.0 * 0.86) as i32;
            if (0..S).contains(&x) && (0..S).contains(&z) && (0..h).contains(&y) {
                let i = at(x, y, z);
                if sc.cell[i] & 15 < 15 {
                    emit.push((i as u32, pack_light(e)));
                }
            }
        }
    }
    // sky seeds: lit cells beside something the sky does not reach directly
    let topat = |x: i32, z: i32| {
        let (wx, wz) = (x - R + CS, z - R + CS);
        g[((wz >> 5) * 3 + (wx >> 5)) as usize].top[((wz & 31) << 5 | (wx & 31)) as usize] as i32
    };
    for z in 0..S {
        for x in 0..S {
            let t = topat(x, z);
            let mut hi = t;
            for (dx, dz) in DIR {
                let (nx, nz) = (x + dx, z + dz);
                if (0..S).contains(&nx) && (0..S).contains(&nz) {
                    hi = hi.max(topat(nx, nz));
                }
            }
            for y in t..(hi + 1).min(h) {
                sc.q.push(at(x, y, z) as u32);
            }
        }
    }
    for (i, e) in emit {
        sc.lit[i as usize] |= e;
        sc.q.push(i);
    }
    // breadth-first, one ring at a time; channels travel together
    // (with the side it leaves by, and the one it comes in by, as `closes` counts them)
    let steps: [((i32, i32, i32), u16, u16); 6] = [((1, 0, 0), 1, 3), ((-1, 0, 0), 3, 1), ((0, 1, 0), 4, 5), ((0, -1, 0), 5, 4), ((0, 0, 1), 2, 0), ((0, 0, -1), 0, 2)];
    let mut ring = 0;
    while !sc.q.is_empty() && ring < 64 {
        ring += 1;
        sc.next.clear();
        for &i in &sc.q {
            let v = sc.lit[i as usize];
            let shut = sc.cell[i as usize] >> 8;
            // (a block that shines does so out of every side it has)
            let shut = if shut == 63 { 0 } else { shut };
            let i = i as i32;
            let (x, z, y) = (i % S, (i / S) % S, i / (S * S));
            for ((dx, dy, dz), out_by, in_by) in steps {
                if shut >> out_by & 1 != 0 {
                    continue;
                }
                let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                if !(0..S).contains(&nx) || !(0..S).contains(&nz) || !(0..h).contains(&ny) {
                    continue;
                }
                let j = at(nx, ny, nz);
                let a = sc.cell[j] & 15;
                if a >= 15 || sc.cell[j] >> (8 + in_by) & 1 != 0 {
                    continue;
                }
                let have = sc.lit[j];
                let mut out = have;
                for sh in [12u16, 8, 4, 0] {
                    let mut l = v >> sh & 15;
                    // open sky falls without fading
                    if !(sh == 12 && l == 15 && dy == -1 && a == 0) {
                        l = l.saturating_sub(1 + a);
                    }
                    if l > (out >> sh & 15) {
                        out = out & !(15 << sh) | l << sh;
                    }
                }
                if out != have {
                    sc.lit[j] = out;
                    sc.next.push(j as u32);
                }
            }
        }
        std::mem::swap(&mut sc.q, &mut sc.next);
    }
    std::array::from_fn(|s| {
        let y0 = s as i32 * 32;
        if y0 >= h {
            return Sec::Same(0xF000);
        }
        let mut v = vec![0xF000u16; 32 * 32 * 32];
        for y in y0..(y0 + 32).min(h) {
            for z in 0..32 {
                let a = at(R, y, z + R);
                let b = ix(0, y, z);
                v[b..b + 32].copy_from_slice(&sc.lit[a..a + 32]);
            }
        }
        Sec::from_vec(v)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use parking_lot::RwLock;
    use std::sync::Arc;

    #[test]
    fn lamps_and_sky() {
        let near: [ColRef; 9] = std::array::from_fn(|i| {
            let mut c = Column::empty(i as i32 % 3 - 1, i as i32 / 3 - 1);
            for z in 0..32 {
                for x in 0..32 {
                    for y in 0..40 {
                        c.set(x, y, z, STONE);
                    }
                    c.set(x, 50, z, STONE); // a lid
                }
            }
            if i == 4 {
                c.set(16, 45, 16, NEON_PINK);
                c.set(4, 50, 4, AIR); // a skylight
            }
            c.rebuild_top();
            Arc::new(RwLock::new(c))
        });
        let t = std::time::Instant::now();
        let l = solve(&near, &mut Scratch::default());
        let at = |x: i32, y: i32, z: i32| l[(y >> 5) as usize].get(ix(x, y, z));
        assert_eq!(at(18, 45, 16) >> 8 & 15, 13, "red falls off by one per block");
        assert!(at(18, 45, 16) >> 8 & 15 > at(18, 45, 16) & 15, "light keeps its colour");
        assert_eq!(at(4, 41, 4) >> 12, 15, "sky falls straight down the shaft");
        assert_eq!(at(6, 41, 4) >> 12, 13);
        assert_eq!(at(4, 20, 4), 0, "rock is dark");
        assert_eq!(at(4, 60, 4) >> 12, 15);
        eprintln!("light: {:.1} ms", t.elapsed().as_secs_f32() * 1000.0);
    }

    #[test]
    fn thin_walls_and_stair_roofs_keep_light_in_and_out() {
        // two rooms side by side under a roof of stairs, with a board between them and a lamp in one
        let build = |roof: State, wall: State| -> [ColRef; 9] {
            // A slab that hangs from the top of its cell, or a ceiling, leaves half a metre open over a wall that
            // ends below it, and light is right to come in there: under those the walls go all the way up. Whatever
            // is closed underneath has to keep it out by itself, over the walls as well.
            let hangs = super::super::block::closes(roof) & 32 == 0;
            std::array::from_fn(|i| {
                let mut c = Column::empty(i as i32 % 3 - 1, i as i32 / 3 - 1);
                for z in 0..32 {
                    for x in 0..32 {
                        c.set(x, 0, z, STONE);
                    }
                }
                if i == 4 {
                    for z in 4..20 {
                        for x in 4..20 {
                            let over_a_wall = x == 4 || x == 12 || x == 19 || z == 4 || z == 19;
                            c.set(x, 6, z, if hangs && over_a_wall { STONE } else { roof });
                            for y in 1..6 {
                                if x == 4 || x == 19 || z == 4 || z == 19 {
                                    c.set(x, y, z, STONE);
                                } else if x == 12 {
                                    c.set(x, y, z, wall);
                                }
                            }
                        }
                    }
                    c.set(8, 3, 10, NEON_PINK);
                }
                c.rebuild_top();
                Arc::new(RwLock::new(c))
            })
        };
        for roof in [st(OAK, shape::STAIR), st(OAK, shape::STAIR + 1), st(OAK, shape::STAIR + 2), st(OAK, shape::STAIR + 3), st(OAK, shape::SLAB), st(OAK, shape::SLAB_TOP), st(OAK, shape::CEIL)] {
            for wall in [st(OAK, shape::PLATE + 1), st(OAK, shape::PANEL + 3), STONE] {
                let l = solve(&build(roof, wall), &mut Scratch::default());
                let at = |x: i32, y: i32, z: i32| l[(y >> 5) as usize].get(ix(x, y, z));
                assert_eq!(at(9, 3, 10) >> 8 & 15, 14, "the lamp lights its own room");
                assert_eq!(at(9, 2, 10) >> 12, 0, "no daylight through the roof (shape {})", meta(roof));
                assert_eq!(at(14, 3, 10), 0, "and nothing next door (shape {} over {})", meta(roof), meta(wall));
                assert_eq!(at(9, 7, 10) >> 12, 15);
            }
        }
        // glass is another matter
        let l = solve(&build(GLASS, st(GLASS, shape::PLATE + 1)), &mut Scratch::default());
        assert!(l[0].get(ix(9, 2, 10)) >> 12 == 15 && l[0].get(ix(14, 3, 10)) >> 8 & 15 > 6);
    }
}
