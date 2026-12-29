//! What lies under the floor of the hall: the pit with the fire in it, the tunnels in which bricks and bars go up to the hoist, and the cellar into which she lets her slag run. Nobody has any business there; and so whoever wants
//! to get away goes that way.

use super::{worn, Pen};
use crate::world::block::*;

/// The lowest floor of all.
const LOW: i32 = -56;

pub(super) fn draw(p: &mut Pen) {
    p.side(true);
    // ---- the tunnel right across, with the belt on one side of it and somebody's head's breadth of room on the other; and up to the hoist
    room(p, [14, 88], [45, 50], 4);
    room(p, [82, 88], [27, 50], 4);
    // ---- past the hopper and past the tank, from one stair to the other
    room(p, [14, 17], [34, 90], 4);
    room(p, [86, 88], [50, 90], 3);
    room(p, [2, 14], [84, 90], 4);
    // ---- the slag's cellar, and the lock through which it leaves
    room(p, [17, 49], [70, 75], 3);
    room(p, [24, 28], [75, 85], 3);
    room(p, [2, 14], [76, 84], 4);
    pit(p);
}
/// A vault of brick that has been left to itself.
fn room(p: &mut Pen, a: [i32; 2], b: [i32; 2], high: i32) {
    let (seed, hall, rock) = (p.seed, p.q.hall, p.q.rock);
    // (its skin first, one block thick; what is hollow already stays so)
    for y in LOW - 1..=LOW + high + 1 { for v in b[0] - 1..=b[1] { for u in a[0] - 1..=a[1] {
        if (0..92).contains(&u) && (0..92).contains(&v) && p.get(u, y, v) == rock { let m = if y == LOW { if worn(seed, u, y, v, 0.6) { SLAG } else { CONCRETE_DARK } } else if (u + v).rem_euclid(6) == 0 { IRON_WEEP } else if worn(seed, u, y, v, 0.7) { BURNT_RUN } else { hall }; p.put(u, y, v, m); }
    } } }
    p.fill(a, [LOW + 1, LOW + 1 + high], b, AIR);
}
/// The fire that never goes out, under the middle of it: a pit with embers in it, and over that a dome of ribs and mesh, no higher than somebody reaches with a rake.
fn pit(p: &mut Pen) {
    let hall = p.q.hall;
    let (a, b) = ([42, 50], [49, 60]);
    p.fill([a[0] - 1, a[1] + 1], [-55, -49], [b[0] - 1, b[1] + 1], hall);
    p.each(a, [-54, -52], b, |a, _, b| if (a * 7 + b * 3) % 5 < 2 { EMBER } else { MAGMA });
    p.fill(a, [-52, -48], b, AIR);
}
/// What is over it: put up last of all, for it stands on the floor.
pub(super) fn dome(p: &mut Pen) {
    let (a, b) = ([42, 50], [49, 60]);
    let (ca, cb, wa, wb) = (46.0f32, 54.5f32, 5.0f32, 6.5f32);
    let up = |u: i32, v: i32| { let t = ((u as f32 + 0.5 - ca) / wa).abs().max(((v as f32 + 0.5 - cb) / wb).abs()); -48.0 + 2.4 * (1.0 - t * t).max(0.0).sqrt() };
    for v in b[0] - 1..=b[1] { for u in a[0] - 1..=a[1] {
        let y = up(u, v);
        let bar = (u - a[0] + 1) % 3 == 0 || (v - b[0] + 1) % 3 == 0;
        if u < a[0] || u >= a[1] || v < b[0] || v >= b[1] { p.put(u, -48, v, st(WARNED, shape::SLAB)); continue; }
        p.put(u, y.floor() as i32, v, st(if bar { IRON_WEEP } else { NETTING }, if y.fract() > 0.5 { shape::CEIL } else { shape::CARPET }));
        for (d, (x, z)) in DIR.into_iter().enumerate() {
            let to = up(u - x, v + z).floor() as i32;
            for w in to..y.floor() as i32 { if p.get(u, w, v) == AIR { p.put(u, w, v, st(NETTING, shape::PLATE + d as u16)); } }
        }
    } }
}
