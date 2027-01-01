//! What has grown in.
//!
//! Nobody has asked for it and nobody talks about it. Behind a house, where the sun does not come, something has begun at the foot of the wall and is on its way
//! up, and by now the bricks over it are not bricks. In the cellar there is a rib too many. A window has closed over with something that lets the light through
//! all the same, and one of the stones on the landing is looking at whoever comes up the stairs. It holds the house up as well as anything else would; some say
//! better.
//!
//! It takes the place of what was there, block for block, and never stands where there was nothing: whoever lives there walks where they have always walked.
//! How far it has got is a gene like any other (`Of::Graft`), and so some streets have it and some have not, and where somebody builds after the
//! house next door, they get that too.

use super::*;

/// What it is made of, as it comes up through this or that.
fn flesh(culture: u8) -> ([State; 3], State, State) {
    match culture {
        // what creeps, what it sends before it, and what it puts across a window
        METRO => ([BIO_CONDUIT, BIO_PLATE, BIO_SINEW], BIO_VEIN, BIO_MEMBRANE),
        KURO | DEEP => ([BIO_CONDUIT, BIO_RIB, BIO_SINEW], BIO_VEIN, BIO_GRATE),
        GRAU => ([BIO_SPINE, BIO_BONE, BIO_RIB], BIO_VEIN, BIO_MEMBRANE),
        OSSU => ([BIO_BONE, BIO_RIB, BONE_BRICK], BIO_VEIN, BIO_MEMBRANE),
        _ => ([BIO_SINEW, BIO_VEIN, BIO_HIDE], BIO_VEIN, BIO_MEMBRANE),
    }
}

/// Let it into a house that is finished. Says how much of it there is.
pub(super) fn grown_in(c: &mut Canvas, o: &Order, g: Gene, below: i32, top: i32) -> usize {
    let much = g.much(Of::Graft);
    let mut r = Rng::new(hash(o.seed, &[0x6AF7]));
    // (most houses have nothing at all, and then a whole street has it)
    if o.culture > 8 || !r.chance((much - 0.12) * 1.15) {
        return 0;
    }
    let ([a, b, d], first, skin) = flesh(o.culture);
    let (w, z1) = (c.w, c.d);
    let whole = |s: State| s != KEEP && full_opaque(s) && meta(s) == 0 && fast()[id(s) as usize].kind == Kind::Mat;
    // the outside of a wall: something whole with nothing before it
    let bare = |c: &Canvas, x: i32, y: i32, z: i32| whole(c.get(x, y, z)) && DIR.iter().any(|(p, q)| { let s = c.get(x + p, y, z + q); s == KEEP || s == AIR || s != KEEP && passable(s) });
    let mut n = 0;
    // ---- up the back of it, from the foot, never quite straight
    let roots = 1 + (much * 3.0) as i32;
    for _ in 0..roots {
        let side = r.below(4);
        let at = match side { 0 | 1 => (r.int(1, w - 2), z1 - 1), 2 => (0, r.int(z1 / 3, z1 - 2)), _ => (w - 1, r.int(z1 / 3, z1 - 2)) };
        // (in from the edge of the plot until there is a wall)
        let (ix, iz) = match side { 0 | 1 => (0, -1), 2 => (1, 0), _ => (-1, 0) };
        let Some(k) = (0..z1.max(w) / 2).find(|k| bare(c, at.0 + ix * k, 1, at.1 + iz * k)) else { continue };
        let (fx, fz) = (at.0 + ix * k, at.1 + iz * k);
        let along = if ix == 0 { (1, 0) } else { (0, 1) };
        let mut tips = vec![((fx, 1, fz), ((top - 1) as f32 * (0.4 + much * 1.3) * r.range(0.6, 1.2)) as i32 + 4)];
        while let Some(((mut x, mut y, mut z), mut left)) = tips.pop() {
            while left > 0 && n < 420 {
                if y >= c.h - 1 { break }
                if !whole(c.get(x, y, z)) {
                    // (round a window it goes as water would, if water went up)
                    let q = if r.chance(0.5) { 1 } else { -1 };
                    let Some(k) = [1, -1, 2, -2, 3, -3, 4, -4].into_iter().find(|k| whole(c.get(x + along.0 * k * q, y, z + along.1 * k * q)) && whole(c.get(x + along.0 * k * q, y + 1, z + along.1 * k * q))) else { break };
                    (x, z) = (x + along.0 * k * q, z + along.1 * k * q);
                }
                let what = if left < 3 { first } else if r.chance(0.55) { a } else if r.chance(0.6) { b } else { d };
                c.put(x, y, z, what);
                // (and over whatever sticks out of the wall there)
                let (ox, oz) = (x - ix, z - iz);
                if whole(c.get(ox, y, oz)) { c.put(ox, y, oz, what); }
                n += 1;
                left -= 1;
                // (and as broad at the foot as somebody is at the hips)
                let broad = if y < 5 { 0.9 } else { much * 0.75 * (1.0 - y as f32 / (top + 4) as f32) };
                for q in [1, -1] { if r.chance(broad * if q == 1 { 1.0 } else { 0.55 }) { let (p, e) = (x + along.0 * q, z + along.1 * q); if bare(c, p, y, e) { c.put(p, y, e, if y < 5 { d } else { first }); n += 1; } } }
                if r.chance(0.10 + much * 0.12) && left > 5 && tips.len() < 6 { let q = if r.chance(0.5) { 1 } else { -1 }; tips.push(((x + along.0 * q * 2, y, z + along.1 * q * 2), left * 2 / 3)); }
                if r.chance(0.34) { let q = if r.chance(0.5) { 1 } else { -1 }; if bare(c, x + along.0 * q, y, z + along.1 * q) { x += along.0 * q; z += along.1 * q; continue } }
                y += 1;
            }
        }
    }
    // ---- below, where nobody has a lamp: every third stone of the wall is a rib
    if below > 2 && r.chance(much) {
        for z in 0..z1 { for x in 0..w { if (x + z) % 3 != 0 { continue } for y in -below..0 { if bare(c, x, y, z) && n < 620 { c.put(x, y, z, if y == -1 { BIO_BONE } else { BIO_RIB }); n += 1; } } } }
    }
    // ---- one window that has closed over
    if r.chance(much * 0.8) {
        let v: Vec<(i32, i32, i32)> = (2..top).flat_map(|y| (z1 / 3..z1).flat_map(move |z| (0..w).map(move |x| (x, y, z)))).filter(|(x, y, z)| { let s = c.get(*x, *y, *z); s != KEEP && fast()[id(s) as usize].kind == Kind::Glass }).collect();
        if !v.is_empty() {
            let (x, y, z) = v[r.below(v.len())];
            for (p, q, e) in v { if (p - x).abs() + (e - z).abs() <= 1 && (q - y).abs() <= 1 { let s = c.get(p, q, e); c.put(p, q, e, st(skin, meta(s))); n += 1; } }
        }
    }
    // ---- and something in the wall at the height of one's face, that was a stone yesterday
    if r.chance((much - 0.3) * 0.9) {
        let v: Vec<(i32, i32, i32)> = (1..z1 - 1).flat_map(|z| (1..w - 1).map(move |x| (x, 2, z))).filter(|(x, y, z)| whole(c.get(*x, *y, *z)) && DIR.iter().any(|(p, q)| c.get(x + p, *y, z + q) == AIR && c.get(x + p, 1, z + q) == AIR)).collect();
        if !v.is_empty() { let (x, y, z) = v[r.below(v.len())]; c.put(x, y, z, BIO_EYE); n += 1; }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::{plan::build, ways};

    /// Where there is a great deal of it one sees it, and nobody is shut in by it, and nothing that one walks on or through has changed.
    #[test]
    fn it_takes_the_place_of_what_was_there() {
        let (mut with, mut all, mut blocks) = (0, 0, 0);
        for c in 0..9u8 {
            for (k, a) in [COTTAGE, TOWNHOUSE, TENEMENT, INN, WAREHOUSE].into_iter().enumerate().filter(|a| builds(c, a.1)) {
                for seed in 0..3u64 {
                    let g = Gene::of(c, seed * 7 + k as u64);
                    let o = Order { arch: a, culture: c, tier: ARCHES[a as usize].tier.0, seed: seed * 31 + 5, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: g.with(Of::Graft, 15).0, face: 0, high: 0 };
                    let q = build(&Order { form: g.with(Of::Graft, 0).0, ..o });
                    let mut c2 = q.c.clone();
                    let n = grown_in(&mut c2, &o, g.with(Of::Graft, 15), q.c.below, q.storeys * 5);
                    (with, all, blocks) = (with + (n > 0) as usize, all + 1, blocks + n);
                    assert!(c2.b.iter().zip(&q.c.b).all(|(s, t)| s == t || *s != KEEP && *t != KEEP && passable(*s) == passable(*t)), "{} of {c}", ARCHES[a as usize].name);
                    assert!(ways::lost(&c2).len() <= ways::lost(&q.c).len());
                }
            }
        }
        eprintln!("{with} of {all} houses have it, {blocks} blocks");
        assert!(with * 10 > all * 7 && blocks > all * 12);
    }
}
