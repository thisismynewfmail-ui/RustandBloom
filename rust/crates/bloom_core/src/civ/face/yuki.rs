//! Yukimori: roof over roof with the snow in mind. Town houses behind lattice, white storehouses with
//! black feet, halls with a veranda all the way round, red lacquer where it can be afforded, steep thatch
//! up the valley, inns with a lantern to every room.

use super::*;

pub const FAMILIES: &[&str] = &["lattice town house", "storehouse", "veranda", "red lacquer", "praying hands", "lantern inn"];
pub const MACHIYA: u8 = 0;
pub const KURA: u8 = 1;
pub const VERANDA: u8 = 2;
pub const LACQUER: u8 = 3;
pub const GASSHO: u8 = 4;
pub const LANTERNS: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[GASSHO, MACHIYA],
        1 => &[MACHIYA, MACHIYA, GASSHO, KURA],
        2 => &[MACHIYA, KURA, VERANDA, LANTERNS, MACHIYA],
        3 => &[VERANDA, LACQUER, LANTERNS, KURA],
        _ => &[LACQUER, LACQUER, VERANDA],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let t = s.tier;
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.eave = 2;
    s.base = pick(&[STONE_BRICK, FIELD_STONE, ASHLAR_GREY]);
    s.frame = DARK_LOG;
    s.trim = DARK_OAK;
    s.roof = pick(&[ROOF_BLACK, ROOF_ASH, ROOF_BLACK, ROOF_TEAL]);
    s.roofs = [Roof::Swept, Roof::Swept, Roof::Swept];
    s.glass = SHOJI;
    match s.fam {
        MACHIYA => {
            s.wall = pick(&[BATTEN_DARK, BATTEN_TAR, SPRUCE]);
            s.upper = pick(&[PLASTER_WHITE, PLASTER_CREAM, BATTEN_DARK]);
            s.gable = s.upper;
            s.roofs = [Roof::Gable, Roof::Swept, Roof::Gable];
        }
        KURA => {
            s.wall = NAMAKO;
            s.upper = PLASTER_WHITE;
            s.gable = PLASTER_WHITE;
            s.frame = PLASTER_WHITE;
            s.trim = LACQUER_BLACK;
            s.roofs = [Roof::Gable, Roof::Gable, Roof::Swept];
            s.glass = GLASS_AMBER;
        }
        VERANDA => {
            s.wall = PLASTER_WHITE;
            s.upper = PLASTER_WHITE;
            s.gable = pick(&[PLASTER_WHITE, SPRUCE]);
        }
        LACQUER => {
            s.wall = PLASTER_WHITE;
            s.upper = PLASTER_WHITE;
            s.gable = RED_LACQUER;
            s.frame = RED_LACQUER;
            s.trim = if t >= 4 { GILT } else { LACQUER_BLACK };
            s.roof = pick(&[ROOF_TEAL, ROOF_BLACK, ROOF_BLUE]);
        }
        GASSHO => {
            s.wall = pick(&[GREY_WOOD, SPRUCE, BATTEN_DARK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.roof = THATCH;
            s.roofs = [Roof::Steep; 3];
            s.glass = KUMIKO;
        }
        _ => {
            s.wall = pick(&[SPRUCE, BATTEN_DARK]);
            s.upper = pick(&[PLASTER_CREAM, SPRUCE]);
            s.gable = s.upper;
            s.frame = pick(&[DARK_LOG, RED_LACQUER]);
        }
    }
    if t >= 2 {
        s.inner = pick(&[PLASTER_WHITE, SCREEN_CRANE, PLASTER_CREAM]);
        s.floor_up = TATAMI;
    }
}

/// A skirt of roof along the front between two storeys, so that the snow has somewhere to go.
fn skirt(w: &mut Wall, k: i32, deep: i32) {
    let m = w.s.roof;
    for i in w.round() {
        for far in 1..=deep {
            w.out(i, k + 1 - far, far, st(m, shape::STAIR + w.inward()));
            if far > 1 {
                w.out(i, k + 2 - far, far - 1, m);
            }
        }
    }
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (base, trim, frame, g, fam) = (w.s.base, w.s.trim, w.s.frame, w.s.glass, w.s.fam);
    let street = f == 0 && w.front;
    let mid = l / 2;
    // posts and rails first: the walls are only what hangs between them
    let step = if l % 4 == 1 { 4 } else { 3 };
    let posts: Vec<i32> = (0..l).filter(|i| (i - mid).rem_euclid(step) == if step == 4 { 2 } else { 1 } || *i == 0 || *i == l - 1).collect();
    if fam != KURA {
        for &i in &posts {
            for k in 1..=ch {
                w.set(i, k, frame);
            }
            if matches!(fam, LACQUER | VERANDA | LANTERNS) {
                // the bracket under the eaves
                w.corbel(i, ch, 1, trim);
                w.out(i, ch - 1, 1, st(trim, shape::SLAB_TOP));
            }
        }
    }
    if f == 0 {
        for i in 0..l {
            for k in -w.y..=0 {
                w.set(i, k, base);
            }
        }
    }
    if !w.sh.sealed {
        for i in 1..l - 1 {
            if posts.contains(&i) && fam != KURA {
                continue;
            }
            match fam {
                MACHIYA if f == 0 => {
                    // lattice from knee to lintel, light behind it
                    for k in 2..=ch.min(3) {
                        w.set(i, k, KUMIKO);
                    }
                }
                MACHIYA => {
                    // upstairs the ceiling is low, and the windows are what a beetle would need
                    w.set(i, 2, KUMIKO);
                }
                KURA => {
                    if (i - mid).abs() % 4 == 2 {
                        for k in 2..=3.min(ch) {
                            w.set(i, k, if f == 0 { st(BARS, shape::PANE) } else { g });
                            w.plate(i - 1, k, trim);
                            w.plate(i + 1, k, trim);
                        }
                        w.out(i, 4.min(ch), 1, st(w.s.roof, shape::STAIR + w.inward()));
                    }
                }
                GASSHO => {
                    if i % 2 == 0 {
                        w.set(i, 2, g);
                    }
                }
                _ => {
                    for k in 1..=ch.min(3) {
                        w.set(i, k, if (i / step) % 4 == 1 && f > 0 && fam != LANTERNS { SCREEN_CRANE } else if k == 1 && fam == LANTERNS { w.s.upper } else { g });
                    }
                    if ch >= 4 {
                        w.set(i, 4, KUMIKO);
                    }
                }
            }
        }
    }
    if f > 0 && matches!(fam, LACQUER | LANTERNS | VERANDA) && w.q.dir % 2 == 0 && l >= 6 {
        // a gallery behind a low red rail
        let rail = st(if fam == VERANDA { DARK_OAK } else { RED_LACQUER }, shape::FENCE);
        for i in 0..l {
            for far in 1..=2 {
                w.over(i, 0, far, if far == 2 { st(trim, shape::SLAB_TOP) } else { st(w.s.stair, shape::SLAB_TOP) });
            }
            w.over(i, 1, 2, rail);
            w.over(i, 1, 1, AIR);
            w.over(i, 2, 2, AIR);
            if fam == LANTERNS && posts.contains(&i) {
                w.over(i, ch, 2, st(PAPER_LANTERN, 1));
            }
        }
        for i in posts.iter().take(1) {
            let (x, y, z) = w.spot(i + 1, 1, 0);
            w.c.put(x, y, z, st(DOOR_SHOJI, w.q.dir as u16));
            w.c.put(x, y + 1, z, st(DOOR_SHOJI, w.q.dir as u16 | 8));
        }
    }
    if street {
        entrance(w, r);
    } else if f == 0 && matches!(fam, VERANDA | LACQUER) && l >= 7 && w.q.dir != S {
        porch(w, &posts, 0..0);
    }
    if !w.last && w.q.dir != S {
        skirt(w, ch + 1, 2);
    }
}

/// The boards that run round under the eaves, a step above the garden.
fn porch(w: &mut Wall, posts: &[i32], gap: std::ops::Range<i32>) {
    let (l, frame) = (w.len(), w.s.frame);
    for i in 0..l {
        if gap.contains(&i) {
            continue;
        }
        w.over(i, 0, 1, w.s.stair);
        w.over(i, 0, 2, st(w.s.stair, shape::SLAB_TOP));
        if posts.contains(&i) {
            for k in 1..w.ch() {
                w.over(i, k, 2, st(frame, shape::THIN));
            }
        }
    }
}

fn entrance(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (frame, trim, fam) = (w.s.frame, w.s.trim, w.s.fam);
    let shop = w.trades() || w.sh.board;
    let grand = w.sh.front == Front::Grand;
    let two = l >= 9;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    if matches!(fam, VERANDA | LACQUER) && !shop {
        let posts: Vec<i32> = (0..l).filter(|i| i % 3 == 0 || *i == l - 1).collect();
        porch(w, &posts, a - 1..b + 2);
    }
    for i in a - 1..=b + 1 {
        for k in 1..=ch {
            w.set(i, k, if (a..=b).contains(&i) { if k <= 2 { AIR } else if k == 3 { KUMIKO } else { w.s.wall } } else { frame });
        }
    }
    w.clear((a - 1, b + 1), 1, 3, 2);
    let d = if fam == KURA { DOOR_BLACK } else { DOOR_SHOJI };
    w.door(b, two, d, r);
    // cloth with the house's mark on it
    if shop {
        for i in a..=b {
            w.over(i, 3, 1, st([AWNING_INDIGO, AWNING_RED, AWNING_INDIGO][r.below(3)], shape::PLATE + w.inward()));
        }
        for i in [a - 2, b + 2] {
            if (1..l - 1).contains(&i) {
                w.over(i, 3, 1, st(PAPER_LANTERN, 1));
            }
        }
        let k = ch.max(4);
        for i in a - 2..=b + 2 {
            w.over(i, k, 1, st(trim, shape::PLATE + w.inward()));
        }
        w.sign(b, k, 2);
    } else {
        w.over(a - 1, 3, 1, st(PAPER_LANTERN, 1));
        w.over(b + 1, 3, 1, st(PAPER_LANTERN, 1));
        w.sign(b, 4, 1);
    }
    if grand || w.s.tier >= 3 {
        // a roof of its own over the step, curled at the ends
        let m = w.s.roof;
        let half = (b - a) / 2 + 3;
        for i in a - 2..=b + 2 {
            let e = (2 * i - a - b).abs() / 2;
            for far in 1..=3 {
                w.over(i, ch + 1 + (half - e) / 2, far, if e >= half - 1 { st(m, shape::SLAB) } else { m });
                if (half - e) / 2 > 0 {
                    w.over(i, ch + 1, far, if far == 3 { w.s.gable } else { m });
                }
            }
            w.over(i, ch + 2 + (half - e) / 2, 3, st(m, if e == half - 1 { shape::STAIR + w.along(2 * i > a + b) } else { shape::SLAB }));
        }
        for i in [a - 2, b + 2] {
            for k in -w.y..=ch {
                w.over(i, k, 3, st(frame, shape::POST));
            }
        }
    }
}

pub fn top(c: &mut Canvas, sh: &Shell, _arch: u16, _r: &mut Rng) {
    let s = &sh.st;
    for (n, g) in sh.wings.iter().enumerate() {
        let (gw, gd) = g.size();
        if g.round || g.cut > 0 || !matches!(g.roof, Roof::Swept | Roof::Gable | Roof::Steep) {
            continue;
        }
        let y = sh.ys[g.to as usize] + 1;
        let along_x = gw >= gd;
        let (a, b) = if along_x { (g.x0 - s.eave, g.x1 + s.eave) } else { (g.z0 - s.eave, g.z1 + s.eave) };
        let mid = if along_x { (g.z0 + g.z1) / 2 } else { (g.x0 + g.x1) / 2 };
        let ridge = if s.fam == GASSHO { DARK_LOG } else if s.tier >= 4 { GILT } else { s.roof };
        for q in a..=b {
            let (x, z) = if along_x { (q, mid) } else { (mid, q) };
            let Some(p) = peak(c, x, z).filter(|p| *p > y + 1) else { continue };
            if fast()[id(c.get(x, p, z)) as usize].flags & f::ROOF == 0 && id(c.get(x, p, z)) != THATCH {
                continue;
            }
            // the ridge is a course of its own, and its ends look up
            seat(c, x, z);
            c.put(x, p + 1, z, st(ridge, shape::SLAB));
            if n == 0 && (q == a || q == b) && s.tier >= 1 {
                c.put(x, p + 1, z, ridge);
                c.put(x, p + 2, z, st(ridge, shape::SLAB));
            }
            if s.fam == GASSHO && (q - a) % 3 == 1 {
                // poles tied across, to hold the thatch down
                let (dx, dz) = if along_x { (0, 1) } else { (1, 0) };
                c.put(x + dx, p + 1, z + dz, st(DARK_LOG, if along_x { shape::BEAM_Z } else { shape::BEAM_X }));
                c.put(x - dx, p + 1, z - dz, st(DARK_LOG, if along_x { shape::BEAM_Z } else { shape::BEAM_X }));
            }
        }
    }
}
