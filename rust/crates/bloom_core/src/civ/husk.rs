//! The Husbandry's own works.
//!
//! Nothing here was designed for a person to like. Halls are ribcages laid on their
//! side: bone every fourth metre, sinew stretched between, a spine for a ridge beam,
//! and light only where something is ripening. They are laid out like farm buildings,
//! because that is what they are.

use super::arch::*;
use super::canvas::*;
use super::plan::{Bulk, Order};
use super::style::Style;
use crate::noise::fbm3;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::flora::{self, Tree};
use crate::world::props::p;
use crate::world::tex;

type Out = (Canvas, i32, Vec<Bulk>);

struct Hall {
    x0: i32,
    z0: i32,
    x1: i32,
    z1: i32,
    h: i32,
}

pub fn raise(o: &Order, _st: &Style, w: i32, d: i32, a: u16, r: &mut Rng) -> Out {
    let seed = r.next_u64();
    match a {
        HUSK_PEN => pens(o, w, d, r),
        HUSK_LINE => line(o, w, d, r),
        HUSK_VATS => vats(o, w, d, r),
        HUSK_RENDER => render(o, w, d, r),
        HUSK_ARCHIVE => archive(o, w, d, r),
        HUSK_SCRAP => scrap(o, w, d, r, seed),
        _ => heart(o, w, d, r, seed),
    }
}

fn put_prop(c: &mut Canvas, k: u16, x: f32, y: f32, z: f32, dir: f32, r: &mut Rng) {
    let s = r.next_u64() as u32;
    c.prop(k, x, y, z, dir, 9, 2, s);
}
fn bench(c: &mut Canvas, b: Id, x: i32, y: i32, z: i32, dir: usize) {
    c.put(x, y, z, st(b, dir as u16 | 9 << 2));
}
fn mass(lo: [i32; 3], hi: [i32; 3], taper: f32) -> Bulk {
    let col = |i: Id| tex::mean(fast()[i as usize].layers[1]);
    Bulk { lo, hi, taper, wall: col(BIO_PLATE), roof: col(BIO_RIB), windows: false, glow: false }
}

/// A barrel of ribs over a drained floor.
fn vault(c: &mut Canvas, q: &Hall, r: &mut Rng) {
    let cx = (q.x0 + q.x1) as f32 * 0.5;
    let hw = (q.x1 - q.x0) as f32 * 0.5;
    let h = q.h as f32;
    let seed = r.next_u64() as u32;
    for z in q.z0..=q.z1 {
        let rib = (z - q.z0) % 4 == 0;
        // the ends draw in, like something with a neck
        let e = ((z - q.z0).min(q.z1 - z) as f32 / 5.0).min(1.0);
        let k = 0.80 + 0.20 * e;
        for x in q.x0 - 2..=q.x1 + 2 {
            for y in 0..=q.h + 3 {
                let dx = (x as f32 - cx) / (hw * k);
                let dy = y as f32 / (h * k);
                let v = dx.abs().powf(2.3) + dy.powf(2.1);
                let shell = 1.0 - 2.4 / h;
                if y == 0 {
                    if dx.abs() <= 1.0 {
                        let gutter = (x as f32 - cx).abs() as i32 % 6 == 4;
                        c.put(x, 0, z, if gutter { BIO_GRATE } else if (x + z) % 7 == 0 { BIO_CONDUIT } else { BIO_PLATE });
                        c.put(x, -1, z, if gutter { ICHOR } else { BIO_PLATE });
                        c.put(x, -2, z, BIO_PLATE);
                    }
                    continue;
                }
                if v <= shell {
                    c.put(x, y, z, AIR);
                } else if v <= 1.0 {
                    let n = fbm3(seed, x as f32 * 0.14, y as f32 * 0.14, z as f32 * 0.14, 2);
                    c.put(x, y, z, if rib { BIO_RIB } else if n > 0.34 { BIO_MEMBRANE } else if n > 0.12 { BIO_VEIN } else if n > -0.2 { BIO_SINEW } else { BIO_PLATE });
                } else if rib && v <= 1.0 + 3.0 / h {
                    c.put(x, y, z, BIO_BONE);
                }
            }
        }
        // the ridge
        let top = (h * k).round() as i32;
        c.put(cx as i32, top + 1, z, BIO_SPINE);
        if rib {
            c.put(cx as i32, top + 2, z, st(BIO_BONE, shape::POST));
            c.put(cx as i32, top + 3, z, st(BIO_BONE, shape::THIN));
            // something ripening where rib meets wall
            for s in [-1.0f32, 1.0] {
                let x = cx + s * hw * k * 0.86;
                c.put(x.round() as i32, (h * k * 0.42) as i32, z, if (z / 4) % 3 == 0 { BIO_EYE } else { BIO_SAC });
            }
        }
        // conduits along the haunches
        for s in [-1.0f32, 1.0] {
            let x = (cx + s * hw * k * 0.70).round() as i32;
            c.soft(x, (h * k * 0.66) as i32, z, BIO_CONDUIT);
        }
    }
    // close both ends; the front keeps a mouth
    for (z, open) in [(q.z0, true), (q.z1, false)] {
        for x in q.x0..=q.x1 {
            for y in 1..=q.h {
                let dx = (x as f32 - cx) / (hw * 0.8);
                let dy = y as f32 / (h * 0.8);
                if dx.abs().powf(2.3) + dy.powf(2.1) > 1.0 {
                    continue;
                }
                let m = open && (x as f32 - cx).abs() <= 2.6 && y <= 6 - ((x as f32 - cx).abs() * 0.7) as i32;
                let lip = open && !m && (x as f32 - cx).abs() <= 3.8 && y <= 8;
                c.put(x, y, z, if m { AIR } else if lip { BIO_TEETH } else if (x + y) % 5 == 0 { BIO_BONE } else { BIO_SINEW });
            }
        }
    }
    let mx = cx as i32;
    for z in 0..q.z0 {
        for x in mx - 2..=mx + 2 {
            c.put(x, 0, z, if (x + z) % 3 == 0 { BIO_GRATE } else { BIO_PLATE });
        }
    }
    c.mark(MarkKind::Entry, mx, 1, 0, N);
}

fn hall(w: i32, d: i32, h: i32) -> (Canvas, Hall) {
    (Canvas::new(w, d, h + 26, 6), Hall { x0: 3, z0: 3, x1: w - 4, z1: d - 4, h })
}

fn pens(_o: &Order, w: i32, d: i32, r: &mut Rng) -> Out {
    let (mut c, q) = hall(w, d, 13);
    vault(&mut c, &q, r);
    let cx = w / 2;
    // cages in ranks with a walk between, each under a feeder
    for z in (q.z0 + 4..q.z1 - 2).step_by(3) {
        for x in [cx - 7, cx - 4, cx + 4, cx + 7] {
            put_prop(&mut c, p::CAGE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0, r);
            if r.chance(0.5) {
                put_prop(&mut c, p::COT, x as f32 + 0.5, 1.08, z as f32 + 0.5, 0.0, r);
            }
        }
        for s in [-1, 1] {
            put_prop(&mut c, p::FEEDER, (cx + s * 9) as f32 + 0.5, 1.8, z as f32 + 0.5, if s < 0 { 1.0 } else { 3.0 }, r);
        }
        bench(&mut c, ST_HOOKRAIL, cx, 7, z, N);
        bench(&mut c, ST_HOOKRAIL, cx, 7, z + 1, N);
        bench(&mut c, ST_HOOKRAIL, cx, 7, z + 2, N);
    }
    put_prop(&mut c, p::TAG_BIN, cx as f32 - 2.0, 1.0, q.z0 as f32 + 2.0, 0.0, r);
    put_prop(&mut c, p::ALARM, cx as f32 + 3.0, 1.0, q.z0 as f32 + 2.0, 0.0, r);
    c.mark(MarkKind::Machine(4), cx, 7, (q.z0 + q.z1) / 2, N);
    // what they are moved along with hangs by the way in, on both sides, where it is to hand
    for s in [-1, 1] {
        put_prop(&mut c, p::GOAD_RAIL, (cx + s * 5) as f32 + 0.5, 1.0, q.z0 as f32 + 3.0, if s < 0 { 1.0 } else { 3.0 }, r);
    }
    c.rooms.push(Room { kind: "pens", x0: q.x0 + 2, z0: q.z0 + 2, x1: q.x1 - 2, z1: q.z1 - 2, y: 1, unit: 0 });
    (c, 1, vec![mass([q.x0, 0, q.z0], [q.x1 + 1, 13, q.z1 + 1], 0.5)])
}

fn line(_o: &Order, w: i32, d: i32, r: &mut Rng) -> Out {
    let (mut c, q) = hall(w, d, 15);
    vault(&mut c, &q, r);
    let cx = w / 2;
    // the line runs the whole length; work is done along it in order
    for z in q.z0 + 2..q.z1 - 2 {
        bench(&mut c, ST_HOOKRAIL, cx, 6, z, N);
        c.put(cx, 0, z, BIO_GRATE);
        c.put(cx, -1, z, ICHOR);
        if z % 6 == 0 {
            c.put(cx, 7, z, st(CHAIN, 0));
            c.put(cx, 8, z, st(CHAIN, 0));
            c.put(cx, 9, z, BIO_CONDUIT);
        }
    }
    let n = (q.z1 - q.z0 - 8) / 5;
    for i in 0..n {
        let z = q.z0 + 5 + i * 5;
        for s in [-1, 1] {
            let x = cx + s * 4;
            match (i + (s > 0) as i32) % 4 {
                0 => {
                    put_prop(&mut c, p::RESTRAINT, x as f32 + 0.5, 1.0, z as f32 + 0.5, if s < 0 { 1.0 } else { 3.0 }, r);
                    c.mark(MarkKind::Machine(3), x, 6, z, if s < 0 { E } else { W });
                }
                1 => bench(&mut c, ST_GRAFTER, x, 1, z, if s < 0 { E } else { W }),
                2 => {
                    put_prop(&mut c, p::LIMB_CRATE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 1.0, r);
                    put_prop(&mut c, p::TAG_BIN, x as f32 + 0.5, 1.0, z as f32 + 2.0, 0.0, r);
                }
                _ => {
                    c.fill((x - 1, 1, z), (x + 1, 1, z), BIO_PLATE);
                    c.put(x, 2, z, BIO_GRATE);
                    c.mark(MarkKind::Machine(3), x, 6, z, if s < 0 { E } else { W });
                }
            }
        }
        for s in [-1, 1] {
            put_prop(&mut c, p::HOOK, cx as f32 + 0.5 + s as f32 * 6.5, 3.0, z as f32 + 2.5, 0.0, r);
        }
    }
    // at the end everything that was not kept goes into the wall
    for x in cx - 3..=cx + 3 {
        for y in 1..=5 {
            c.put(x, y, q.z1 - 2, if (x - cx).abs() <= 1 && y <= 3 { AIR } else { BIO_TEETH });
        }
    }
    c.mark(MarkKind::Machine(5), cx, 2, q.z1 - 2, N);
    c.mark(MarkKind::Machine(4), cx, 6, (q.z0 + q.z1) / 2, N);
    put_prop(&mut c, p::GOAD_RAIL, (cx - 5) as f32 + 0.5, 1.0, q.z0 as f32 + 3.0, 1.0, r);
    c.rooms.push(Room { kind: "line", x0: q.x0 + 2, z0: q.z0 + 2, x1: q.x1 - 2, z1: q.z1 - 3, y: 1, unit: 0 });
    (c, 1, vec![mass([q.x0, 0, q.z0], [q.x1 + 1, 15, q.z1 + 1], 0.5)])
}

fn vats(_o: &Order, w: i32, d: i32, r: &mut Rng) -> Out {
    let (mut c, q) = hall(w, d, 16);
    vault(&mut c, &q, r);
    let cx = w / 2;
    for z in (q.z0 + 4..q.z1 - 2).step_by(3) {
        for x in [cx - 7, cx - 4, cx + 4, cx + 7] {
            c.put(x, 1, z, BIO_PLATE);
            bench(&mut c, ST_VAT, x, 2, z, if x < cx { E } else { W });
            for y in 4..9 {
                c.put(x, y, z, if y == 4 { BIO_CONDUIT } else { st(BIO_CONDUIT, shape::THIN) });
            }
        }
        for x in cx - 7..=cx + 7 {
            c.soft(x, 9, z, st(BIO_CONDUIT, shape::BEAM_X));
        }
        for x in [cx - 1, cx + 1] {
            c.put(x, 0, z, BIO_VEIN);
        }
    }
    put_prop(&mut c, p::SPECIMEN, cx as f32 - 2.5, 1.0, q.z1 as f32 - 2.0, 0.0, r);
    put_prop(&mut c, p::SPECIMEN, cx as f32 + 3.5, 1.0, q.z1 as f32 - 2.0, 0.0, r);
    for x in cx - 2..=cx + 2 {
        for y in 2..=6 {
            c.put(x, y, q.z1 - 1, BIO_CHOIR);
        }
    }
    c.rooms.push(Room { kind: "vats", x0: q.x0 + 2, z0: q.z0 + 2, x1: q.x1 - 2, z1: q.z1 - 2, y: 1, unit: 0 });
    (c, 1, vec![mass([q.x0, 0, q.z0], [q.x1 + 1, 16, q.z1 + 1], 0.5)])
}

fn render(_o: &Order, w: i32, d: i32, r: &mut Rng) -> Out {
    let (mut c, q) = hall(w, d, 14);
    vault(&mut c, &q, r);
    let cx = w / 2;
    for (i, z) in (q.z0 + 5..q.z1 - 2).step_by(4).enumerate() {
        for s in [-1, 1] {
            bench(&mut c, ST_RENDERER, cx + s * 5, 1, z, if s < 0 { E } else { W });
            for y in 3..11 {
                c.put(cx + s * 5, y, z, st(BIO_CONDUIT, shape::POST));
            }
            if i % 2 == 0 {
                put_prop(&mut c, p::BONE_PILE, (cx + s * 3) as f32 + 0.5, 1.0, z as f32 + 2.0, 0.0, r);
            }
        }
        for x in cx - 4..=cx + 4 {
            c.put(x, 0, z, ICHOR);
            c.put(x, -1, z, BIO_PLATE);
        }
    }
    for s in [-1, 1] {
        let (x, z) = (cx + s * 5, q.z1 - 5);
        c.turn(x as f32, 11, z as f32, 17, 1.0, |y| 1.9 - y * 0.03 + (y * 0.9).sin() * 0.25, BIO_SPINE, None);
        c.mark(MarkKind::Smoke, x, 29, z, 0);
    }
    c.mark(MarkKind::Machine(5), cx, 2, q.z1 - 3, N);
    put_prop(&mut c, p::GOAD_RAIL, (cx + 5) as f32 + 0.5, 1.0, q.z0 as f32 + 2.5, 3.0, r);
    c.rooms.push(Room { kind: "render", x0: q.x0 + 2, z0: q.z0 + 2, x1: q.x1 - 2, z1: q.z1 - 2, y: 1, unit: 0 });
    (c, 1, vec![mass([q.x0, 0, q.z0], [q.x1 + 1, 14, q.z1 + 1], 0.5), mass([cx - 7, 12, q.z1 - 7], [cx - 3, 28, q.z1 - 3], 0.2), mass([cx + 3, 12, q.z1 - 7], [cx + 7, 28, q.z1 - 3], 0.2)])
}

fn archive(_o: &Order, w: i32, d: i32, r: &mut Rng) -> Out {
    // a tower of names: every plate on the walls is somebody
    let (cx, cz) = ((w - 1) as f32 * 0.5, (d - 1) as f32 * 0.5);
    let rad = (w.min(d) - 6) as f32 * 0.5;
    let h = 30;
    let mut c = Canvas::new(w, d, h + 22, 6);
    for z in 0..d {
        for x in 0..w {
            let (dx, dz) = (x as f32 - cx, z as f32 - cz);
            let q = dx.hypot(dz);
            let a = dz.atan2(dx);
            for y in 0..h {
                let k = rad * (1.0 - (y as f32 / h as f32).powi(2) * 0.42);
                let fin = ((a * 4.0).cos().abs() > 0.93) && q <= k + 2.2;
                if q <= k {
                    let shell = q > k - 1.5;
                    let v = if y == 0 { BIO_PLATE } else if shell { if y % 7 == 0 { BIO_RIB } else { BIO_TAG } } else if y % 7 == 0 && q > 2.2 { BIO_GRATE } else { AIR };
                    c.put(x, y, z, v);
                } else if fin {
                    c.put(x, y, z, BIO_BONE);
                }
            }
        }
    }
    let (mx, mz) = (w / 2, d / 2);
    for y in 1..h - 2 {
        c.put(mx, y, mz + 1, st(LADDER, S as u16));
        c.put(mx, y, mz + 2, BIO_SPINE);
    }
    for f in 0..4 {
        let y = f * 7 + 1;
        for (a, b) in [(-3, 0), (3, 0), (0, -3)] {
            let (x, z) = (mx + a, mz + b);
            match (f + a + b + 6) % 3 {
                0 => bench(&mut c, ST_LECTERN, x, y, z, N),
                1 => put_prop(&mut c, p::SPECIMEN, x as f32 + 0.5, y as f32, z as f32 + 0.5, 0.0, r),
                _ => put_prop(&mut c, p::TAG_BIN, x as f32 + 0.5, y as f32, z as f32 + 0.5, 0.0, r),
            }
        }
        c.put(mx - 4, y + 3, mz, BIO_SAC);
        c.put(mx + 4, y + 3, mz, BIO_EYE);
    }
    c.turn(cx, h, cz, 14, 1.0, move |y| rad * 0.62 * (1.0 - y / 14.5), BIO_RIB, Some(st(BIO_SPINE, shape::THIN)));
    for y in 1..=4 {
        for x in mx - 1..=mx + 1 {
            for z in 0..=(cz - rad + 2.0) as i32 {
                c.put(x, y, z, AIR);
            }
        }
    }
    for z in 0..(cz - rad) as i32 {
        for x in mx - 1..=mx + 1 {
            c.put(x, 0, z, BIO_PLATE);
        }
    }
    c.mark(MarkKind::Entry, mx, 1, 0, N);
    // whatever had a name scratched on it is up here with the names
    put_prop(&mut c, p::STRONGBOX, mx as f32 + 3.0, 1.0, mz as f32 + 2.5, 0.0, r);
    c.rooms.push(Room { kind: "ledger", x0: mx - 4, z0: mz - 4, x1: mx + 4, z1: mz + 4, y: 1, unit: 0 });
    let k = rad as i32;
    (c, 4, vec![mass([mx - k, 0, mz - k], [mx + k + 1, h, mz + k + 1], 0.35), mass([mx - k / 2, h, mz - k / 2], [mx + k / 2 + 1, h + 14, mz + k / 2 + 1], 1.0)])
}

fn scrap(_o: &Order, w: i32, d: i32, r: &mut Rng, seed: u64) -> Out {
    let mut c = Canvas::new(w, d, 34, 4);
    let sd = seed as u32;
    for z in 0..d {
        for x in 0..w {
            let n = fbm3(sd, x as f32 * 0.09, 0.0, z as f32 * 0.09, 3);
            c.put(x, 0, z, if n > 0.2 { RUST_PLATE } else if n > -0.1 { COARSE_DIRT } else { BIO_SINEW });
            // heaps sorted by kind: wood, iron, bone
            let lane = (x * 3 / w) as usize;
            let row = z % 9;
            if (2..7).contains(&row) && x % (w / 3) > 2 && x % (w / 3) < w / 3 - 2 {
                let hgt = ((1.0 - ((row - 4) as f32 / 2.6).powi(2)).max(0.0) * (2.4 + n * 5.0)) as i32;
                for y in 1..=hgt {
                    let k = fbm3(sd ^ 5, x as f32 * 0.5, y as f32 * 0.5, z as f32 * 0.5, 1);
                    c.put(x, y, z, [[RUST_HEAVY, RUST_PLATE, CORRUGATED_RUST], [GREY_WOOD, CRATE, DEAD_LOG], [BIO_BONE, SKULLS, BIO_BONE]][lane][if k > 0.15 { 0 } else if k > -0.15 { 1 } else { 2 }]);
                }
            }
        }
    }
    // pylons strung with conduit, bone trees between the rows
    for (x, z) in [(3, 3), (w - 4, 3), (3, d - 4), (w - 4, d - 4)] {
        c.turn(x as f32, 1, z as f32, 22, 1.0, |y| 1.5 - y * 0.05 + (y * 1.3).sin() * 0.3, BIO_SPINE, Some(BIO_EYE));
    }
    c.line((3, 20, 3), (w - 4, 20, 3), st(BIO_CONDUIT, shape::BEAM_X));
    c.line((3, 20, d - 4), (w - 4, 20, d - 4), st(BIO_CONDUIT, shape::BEAM_X));
    for _ in 0..3 {
        let (x, z) = (r.int(6, w - 7), r.int(6, d - 7));
        let s = r.next_u64();
        flora::grow(Tree::BoneTree, s, false, &mut |dx, dy, dz, v| {
            if matches!(c.get(x + dx, 1 + dy, z + dz), KEEP | AIR) {
                c.put(x + dx, 1 + dy, z + dz, v);
            }
        });
    }
    c.mark(MarkKind::Machine(7), w / 2, 1, d / 2, N);
    for _ in 0..5 {
        put_prop(&mut c, p::BONE_PILE, r.range(3.0, w as f32 - 3.0), 1.0, (r.int(0, d / 9 - 1) * 9) as f32 + 0.8, 0.0, r);
    }
    put_prop(&mut c, p::LIMB_CRATE, w as f32 * 0.5 + 2.0, 1.0, 1.4, 0.3, r);
    put_prop(&mut c, p::STRONGBOX, w as f32 * 0.5 - 2.4, 1.0, 1.4, 0.0, r);
    c.mark(MarkKind::Entry, w / 2, 1, 0, N);
    c.rooms.push(Room { kind: "scrap", x0: 1, z0: 1, x1: w - 2, z1: d - 2, y: 1, unit: 0 });
    (c, 1, vec![mass([2, 0, 2], [5, 22, 5], 0.5), mass([w - 5, 0, 2], [w - 2, 22, 5], 0.5), mass([2, 0, d - 5], [5, 22, d - 2], 0.5), mass([w - 5, 0, d - 5], [w - 2, 22, d - 2], 0.5)])
}

/// The place the whole orchard is for.
fn heart(_o: &Order, w: i32, d: i32, r: &mut Rng, seed: u64) -> Out {
    let (cx, cz) = ((w - 1) as f32 * 0.5, (d - 1) as f32 * 0.5);
    let rad = 36.0f32;
    let h = 58.0f32;
    let sd = seed as u32;
    let mut c = Canvas::new(w, d, 104, 14);
    for z in 0..d {
        for x in 0..w {
            let (dx, dz) = (x as f32 - cx, z as f32 - cz);
            let q = dx.hypot(dz);
            if q > rad + 4.5 {
                continue;
            }
            let a = dz.atan2(dx);
            // sixteen ribs meet overhead
            let rib = (a * 8.0).cos();
            for y in 0..=(h as i32 + 6) {
                let t = y as f32 / h;
                let girth = |t: f32| if t >= 1.0 { 0.0 } else { rad * (1.0 - t.powf(2.4)).powf(0.46) };
                let k = girth(t);
                // near the crown each course closes in on the next, until there is no sky left
                let next = girth((y + 1) as f32 / h);
                if y == 0 {
                    if q <= rad {
                        let ring = (q as i32) % 9 == 0;
                        c.put(x, 0, z, if ring { ICHOR } else if (a * 16.0).cos() > 0.9 { BIO_VEIN } else { BIO_PLATE });
                        c.put(x, -1, z, BIO_PLATE);
                        c.put(x, -2, z, BIO_PLATE);
                    }
                    continue;
                }
                if k <= 0.0 {
                    continue;
                }
                if q <= (k - 2.2).min(next - 0.6) {
                    c.put(x, y, z, AIR);
                } else if q <= k {
                    let n = fbm3(sd, x as f32 * 0.09, y as f32 * 0.09, z as f32 * 0.09, 3);
                    c.put(x, y, z, if rib > 0.90 { BIO_RIB } else if y % 12 < 3 && n > 0.0 { BIO_CHOIR } else if n > 0.30 { BIO_MEMBRANE } else if n > 0.06 { BIO_VEIN } else if n > -0.2 { BIO_SINEW } else { BIO_PLATE });
                } else if rib > 0.93 && q <= k + 3.4 {
                    c.put(x, y, z, BIO_BONE);
                }
            }
        }
    }
    // spires where the ribs come to ground
    for i in 0..8 {
        let a = i as f32 * 0.785 + 0.39;
        let (x, z) = (cx + a.cos() * (rad + 1.0), cz + a.sin() * (rad + 1.0));
        let hh = 34 + (i % 3) * 12;
        c.turn(x, 0, z, hh, 1.0, move |y| 2.9 * (1.0 - y / hh as f32) + (y * 0.8).sin() * 0.35, BIO_SPINE, Some(BIO_EYE));
    }
    c.turn(cx, h as i32 + 1, cz, 34, 1.0, |y| 5.2 * (1.0 - y / 35.0) + (y * 0.7).sin() * 0.5, BIO_BONE, Some(BIO_EYE));
    // the way in is a throat
    let mx = w / 2;
    for z in 0..12 {
        let k = 4.4 - z as f32 * 0.07;
        for x in mx - 7..=mx + 7 {
            for y in 1..=9 {
                let v = ((x as f32 - mx as f32) / k).powi(2) + ((y as f32 - 1.0) / (k * 1.7)).powi(2);
                if v <= 1.0 {
                    c.put(x, y, z, AIR);
                } else if v <= 2.1 {
                    c.put(x, y, z, if z % 3 == 0 { BIO_BONE } else if v > 1.6 { BIO_SINEW } else { BIO_TEETH });
                }
            }
            if (x - mx).abs() <= 4 {
                c.put(x, 0, z, BIO_VEIN);
            }
        }
    }
    // a pit in the middle, and the engine over it
    for z in 0..d {
        for x in 0..w {
            let q = (x as f32 - cx).hypot(z as f32 - cz);
            if q <= 9.0 {
                for y in -12..=0 {
                    c.put(x, y, z, if q > 7.8 { BIO_RIB } else if y == -12 { BIO_PLATE } else if y < -8 { ICHOR } else { AIR });
                }
                if q > 7.8 {
                    c.put(x, 1, z, st(BIO_BONE, shape::FENCE));
                }
            }
        }
    }
    for i in 0..4 {
        let a = i as f32 * 1.571 + 0.785;
        let (x, z) = ((cx + a.cos() * 8.4) as i32, (cz + a.sin() * 8.4) as i32);
        c.strut((x, 1, z), ((cx + a.cos() * 3.0) as i32, 26, (cz + a.sin() * 3.0) as i32), BIO_CONDUIT);
        c.strut((x + 1, 1, z), ((cx + a.cos() * 3.0) as i32, 25, (cz + a.sin() * 3.0) as i32), BIO_SPINE);
    }
    c.mark(MarkKind::Machine(6), cx as i32, 14, cz as i32, N);
    // around it, in rings: vats, cradles, cages
    for (ring, n, k) in [(14.0f32, 16, 0), (20.0, 20, 1), (26.0, 28, 2)] {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (fx, fz) = (cx + a.cos() * ring, cz + a.sin() * ring);
            if fz < cz && (fx - cx).abs() < 4.0 {
                continue; // the aisle
            }
            let (x, z) = (fx.round() as i32, fz.round() as i32);
            let face = if a.cos().abs() > a.sin().abs() { if a.cos() > 0.0 { W } else { E } } else if a.sin() > 0.0 { N } else { S };
            match k {
                0 => {
                    c.put(x, 1, z, BIO_PLATE);
                    bench(&mut c, ST_VAT, x, 2, z, face);
                    for y in 4..30 {
                        c.put(x, y, z, st(BIO_CONDUIT, shape::THIN));
                    }
                }
                1 => {
                    if i % 2 == 0 {
                        bench(&mut c, ST_GRAFTER, x, 1, z, face);
                        c.mark(MarkKind::Machine(3), x, 7, z, face);
                    } else {
                        put_prop(&mut c, p::RESTRAINT, fx + 0.5, 1.0, fz + 0.5, face as f32, r);
                    }
                }
                _ => put_prop(&mut c, if i % 4 == 0 { p::SPECIMEN } else { p::CAGE }, fx + 0.5, 1.0, fz + 0.5, face as f32, r),
            }
        }
    }
    // galleries round the wall, reached by ramps of bone
    for y in [12, 24] {
        let k = rad * (1.0 - (y as f32 / h).powf(2.4)).powf(0.46) - 2.0;
        for z in 0..d {
            for x in 0..w {
                let q = (x as f32 - cx).hypot(z as f32 - cz);
                if q <= k && q > k - 3.4 {
                    c.put(x, y, z, st(BIO_GRATE, shape::SLAB_TOP));
                    if q <= k - 2.6 {
                        c.put(x, y + 1, z, st(BIO_BONE, shape::FENCE));
                    }
                }
            }
        }
        for i in 0..12 {
            let a = i as f32 * 0.5236 + 0.2;
            let (x, z) = ((cx + a.cos() * (k - 0.8)) as i32, (cz + a.sin() * (k - 0.8)) as i32);
            c.put(x, y + 3, z, if i % 3 == 0 { BIO_EYE } else { BIO_SAC });
        }
    }
    for t in 0..150 {
        let f = t as f32 / 150.0;
        let a = 0.9 + f * 4.4;
        let y = 1 + (f * 24.0) as i32;
        let k = rad - 4.0 - f * 3.0;
        for g in 0..3 {
            let (x, z) = ((cx + a.cos() * (k - g as f32)).round() as i32, (cz + a.sin() * (k - g as f32)).round() as i32);
            c.put(x, y, z, if (f * 48.0) as i32 % 2 == 0 { st(BIO_BONE, shape::SLAB) } else { BIO_BONE });
            for q in 1..4 {
                if c.get(x, y + q, z) != KEEP {
                    c.put(x, y + q, z, AIR);
                }
            }
        }
    }
    // by the way in, for whoever is still able to turn round
    for s in [-1.0f32, 1.0] {
        put_prop(&mut c, p::GOAD_RAIL, cx + 0.5 + s * 5.5, 1.0, cz - 29.5, if s < 0.0 { 1.0 } else { 3.0 }, r);
    }
    c.rooms.push(Room { kind: "heart", x0: 12, z0: 12, x1: w - 13, z1: d - 13, y: 1, unit: 0 });
    c.mark(MarkKind::Entry, mx, 1, 0, N);
    c.mark(MarkKind::Focus, mx, 1, d / 2 - 12, N);
    let k = rad as i32;
    let (ix, iz) = (cx as i32, cz as i32);
    (c, 3, vec![mass([ix - k, 0, iz - k], [ix + k, 34, iz + k], 0.12), mass([ix - k + 4, 34, iz - k + 4], [ix + k - 4, 58, iz + k - 4], 0.7), mass([ix - 5, 58, iz - 5], [ix + 6, 94, iz + 6], 1.0)])
}
