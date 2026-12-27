//! Ossuun: mud and shade. Thick walls that lean back, beams that stick out, screens to look through
//! without being looked at, blue tile with bulls on it, temples like cliffs, and houses cut out of cliffs.

use super::*;

pub const FAMILIES: &[&str] = &["mud brick", "screened", "blue tile", "temple stone", "cut rock", "reed and cloth"];
pub const MUDDY: u8 = 0;
pub const SCREENS: u8 = 1;
pub const BLUE: u8 = 2;
pub const PYLON: u8 = 3;
pub const ROCK: u8 = 4;
pub const REEDS: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[REEDS, REEDS, MUDDY],
        1 => &[MUDDY, MUDDY, ROCK, REEDS],
        2 => &[MUDDY, SCREENS, ROCK, SCREENS],
        3 => &[BLUE, SCREENS, PYLON, ROCK],
        _ => &[BLUE, PYLON, BLUE],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let t = s.tier;
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.shutter = AIR;
    s.glass = MASHRAB;
    match s.fam {
        MUDDY => {
            s.wall = pick(&[ADOBE, ADOBE, ADOBE_WHITE]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = pick(&[SANDSTONE, ADOBE]);
            s.frame = PALM_LOG;
            s.trim = s.wall;
            s.roof = s.wall;
            s.roofs = [Roof::Flat; 3];
        }
        SCREENS => {
            s.wall = pick(&[ADOBE_WHITE, PLASTER_WHITE, SANDSTONE_BRICK, PLASTER_CREAM]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = SANDSTONE_BRICK;
            s.frame = TEAK;
            s.trim = pick(&[GLAZE_ROSETTE, TILE_STAR, SANDSTONE_GLYPH]);
            s.roof = s.wall;
            s.roofs = [Roof::Flat, Roof::Flat, Roof::Dome];
        }
        BLUE => {
            s.wall = pick(&[GLAZED_LAPIS, BLUE_BRICK, SANDSTONE_BRICK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = SANDSTONE_BRICK;
            s.frame = SANDSTONE_BRICK;
            s.trim = GLAZE_ROSETTE;
            s.roof = pick(&[TILE_TEAL, ROOF_GOLD, GLAZED_LAPIS]);
            s.roofs = [Roof::Flat, Roof::Dome, Roof::Flat];
        }
        PYLON => {
            s.wall = pick(&[SANDSTONE_BRICK, LIMESTONE_BRICK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = SANDSTONE;
            s.frame = HIERO;
            s.trim = if t >= 4 { GOLD } else { SANDSTONE_GLYPH };
            s.roof = s.wall;
            s.roofs = [Roof::Flat; 3];
        }
        ROCK => {
            s.wall = pick(&[RED_SANDSTONE, MESA_RED, MESA_OCHRE]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = RED_SANDSTONE;
            s.frame = RED_SANDSTONE;
            s.trim = pick(&[MESA_CREAM, SANDSTONE_BRICK]);
            s.roof = s.wall;
            s.roofs = [Roof::Flat; 3];
        }
        _ => {
            s.wall = pick(&[REED_MAT, ADOBE, SAILCLOTH]);
            (s.upper, s.gable) = (REED_MAT, REED_MAT);
            s.base = ADOBE;
            s.frame = PALM_LOG;
            s.trim = PALM_LOG;
            s.roof = pick(&[REED_MAT, THATCH]);
            s.roofs = [Roof::Flat, Roof::Low, Roof::Shed];
            s.glass = st(BARS, shape::PANE);
        }
    }
    if t >= 2 {
        s.inner = pick(&[PLASTER_CREAM, ADOBE_WHITE, BONE_INLAY, SANDSTONE_BRICK]);
        s.floor = pick(&[TILE_STAR, TILE_TERRACOTTA, TILE_MOSAIC, TILE_AZUL]);
        s.floor_up = pick(&[TILE_TERRACOTTA, COFFER_BLUE, SANDSTONE_BRICK]);
    }
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (base, trim, frame, m, fam) = (w.s.base, w.s.trim, w.s.frame, w.s.wall, w.s.fam);
    let street = f == 0 && w.front;
    let mid = l / 2;
    if f == 0 {
        for i in 0..l {
            w.set(i, 1, base);
        }
        if matches!(fam, MUDDY | PYLON | BLUE) {
            // it leans back: thick at the foot, thinner as it goes
            for i in w.round() {
                let up = if fam == MUDDY { 1 } else { ch };
                for k in -w.y..=up {
                    w.out(i, k, 1, if k <= 0 { base } else { m });
                }
                w.out(i, up + 1, 1, st(if fam == MUDDY { base } else { m }, shape::STAIR + w.inward()));
                if fam == PYLON {
                    w.out(i, -w.y, 2, st(base, shape::STAIR + w.inward()));
                }
            }
        }
    }
    let shop = street && w.trades();
    if !w.sh.sealed && !shop {
        let g = w.s.glass;
        match fam {
            SCREENS if f > 0 => {
                // a room in the air behind a wooden veil
                let b = w.bays(3, 2);
                for q in &b {
                    let deep = w.q.dir % 2 == 0;
                    for i in q.0..=q.1 {
                        for k in 1..=ch.min(3) {
                            if deep {
                                w.set(i, k, if k == 1 { TEAK } else { AIR });
                                w.over(i, k, 1, if k == 1 { TEAK } else { MASHRAB });
                            } else {
                                w.set(i, k, if k == 1 { m } else { MASHRAB });
                            }
                        }
                        if deep {
                            w.over(i, 0, 1, st(TEAK, shape::STAIR_TOP + w.inward()));
                            w.over(i, ch.min(3) + 1, 1, st(TEAK, shape::STAIR + w.inward()));
                        }
                    }
                }
            }
            BLUE | PYLON => {
                let b = w.bays(1, 3);
                for q in &b {
                    if street && (q.0 - mid).abs() <= 3 {
                        continue;
                    }
                    if f == 0 {
                        w.clear(*q, 3, ch, 1);
                    }
                    w.glaze(*q, 3.min(ch), ch, g);
                }
                if fam == BLUE && w.q.dir == N {
                    // bulls and dragons, all walking the same way
                    let k = if f == 0 { 2 } else { 2 };
                    for i in 0..l {
                        if (i - mid).abs() > 2 || !street {
                            let far = if f == 0 { 1 } else { 0 };
                            if far == 1 { w.over(i, k, 1, if i % 2 == 0 { GLAZE_BEAST } else { m }) } else if i % 3 == 1 { w.set(i, k, GLAZE_BEAST) }
                        }
                    }
                }
                if fam == PYLON && f == 0 {
                    for i in 0..l {
                        if i % 4 == 1 && (i - mid).abs() > 2 {
                            for k in 1..=3.min(ch) {
                                w.over(i, k, 1, HIERO);
                            }
                        }
                    }
                }
                w.band(ch + 1, 1, if fam == BLUE { st(trim, shape::PLATE + w.inward()) } else { st(trim, shape::STAIR_TOP + w.inward()) });
            }
            ROCK => {
                // half columns left standing in the rock, a cornice cut over them
                let b = w.bays(1, 2);
                for q in &b {
                    if street && (q.0 - mid).abs() <= 2 {
                        continue;
                    }
                    w.glaze(*q, 2, ch.min(3), g);
                    w.out(q.0, ch.min(3) + 1, 1, st(trim, shape::SLAB));
                }
                for i in 0..l {
                    if !b.iter().any(|q| (i - q.0).abs() < 1) && (i % 3 == 0 || i == l - 1) && !(street && (i - mid).abs() <= 1) {
                        for k in 0..=ch {
                            w.panel(i, k, if k == ch { trim } else { m });
                        }
                    }
                }
                w.band(ch + 1, 1, st(trim, shape::STAIR_TOP + w.inward()));
            }
            _ => {
                let b = w.bays(1, 3);
                for q in &b {
                    if street && (q.0 - mid).abs() <= 1 {
                        continue;
                    }
                    w.glaze(*q, 2, if w.s.tier >= 1 { ch.min(3) } else { 2 }, g);
                    if r.chance(0.5) {
                        w.out(q.0, 1, 1, st(frame, shape::SLAB_TOP));
                    } else {
                        let c = [AWNING_OCHRE, AWNING_INDIGO, AWNING_RED, REED_MAT][r.below(4)];
                        for i in q.0 - 1..=q.0 + 1 {
                            w.out(i, ch.min(3) + 1, 1, st(c, shape::STAIR + w.inward()));
                        }
                    }
                }
            }
        }
    }
    if matches!(fam, MUDDY | REEDS) || fam == SCREENS && w.last {
        // the beams of the ceiling go right through and stop when they feel like it
        for i in (1..l - 1).step_by(2) {
            w.out(i, ch + 1, 1, st(PALM_LOG, if w.q.dir % 2 == 0 { shape::BEAM_Z } else { shape::BEAM_X }));
        }
    }
    if fam == SCREENS && f == 0 {
        w.band(ch + 1, 1, st(trim, shape::PLATE + w.inward()));
    }
    if street {
        if shop { stall(w, r) } else { gate(w, r) }
    }
    if w.last && fam != REEDS {
        crown_of(w);
    }
}

/// Along the top: steps, horns, or a plain rim for the plain.
fn crown_of(w: &mut Wall) {
    let k = w.ch() + 2;
    let (m, trim, fam) = (w.s.wall, w.s.trim, w.s.fam);
    for i in w.round() {
        match fam {
            BLUE => {
                w.out(i, k, 1, m);
                match i.rem_euclid(4) { 1 => { w.out(i, k + 1, 1, m); w.out(i, k + 2, 1, st(trim, shape::SLAB)) } 0 | 2 => w.out(i, k + 1, 1, st(m, shape::SLAB)), _ => {} }
            }
            PYLON => w.out(i, k, 1, st(trim, shape::SLAB)),
            _ => {}
        }
    }
}

fn gate(w: &mut Wall, r: &mut Rng) {
    let (l, ch, fam) = (w.len(), w.ch(), w.s.fam);
    let mid = l / 2;
    let (m, trim, frame) = (w.s.wall, w.s.trim, w.s.frame);
    let grand = w.sh.front == Front::Grand || matches!(fam, BLUE | PYLON) && l >= 9;
    let two = l >= 9 && grand;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    w.doorway((a, b), if grand { trim } else { m }, 2);
    if grand {
        // two towers and a deep way in between them
        let up = ch + 2 + w.s.tier as i32 / 2;
        for (i0, i1) in [(a - 4, a - 2), (b + 2, b + 4)] {
            for i in i0.max(0)..=i1.min(l - 1) {
                for k in -w.y..=up {
                    for far in 1..=2 {
                        w.over(i, k, far, if far == 2 && k == 2 && fam == BLUE { GLAZE_BEAST } else if far == 2 && k == 3 && fam == PYLON { HIERO } else { m });
                    }
                }
                w.over(i, up + 1, 2, st(trim, shape::STAIR_TOP + w.inward()));
                w.over(i, up + 1, 1, m);
                w.over(i, up + 2, 1, st(trim, shape::SLAB));
                w.over(i, up + 2, 2, st(trim, shape::SLAB));
            }
        }
        for i in a - 1..=b + 1 {
            for far in 1..=2 {
                for k in 4..=ch + 1 {
                    w.over(i, k, far, if far == 2 && k == ch + 1 { trim } else { m });
                }
            }
        }
        w.over(a - 1, 3, 1, st(m, shape::STAIR_TOP + w.along(false)));
        w.over(b + 1, 3, 1, st(m, shape::STAIR_TOP + w.along(true)));
        w.sign(b, ch, 3);
    } else {
        for i in a - 1..=b + 1 {
            w.out(i, 3, 1, st(frame, shape::SLAB));
        }
        w.sign(b, 4.min(ch), 1);
        if w.sh.board {
            for i in a - 2..=b + 2 {
                w.over(i, 4.min(ch), 1, st(TEAK, shape::PLATE + w.inward()));
            }
        }
    }
    let d = [DOOR_BLUE, DOOR_PLANK, DOOR_OAK, DOOR_GILT][if w.s.tier >= 4 { 3 } else { r.below(3) }];
    w.door(b, two, d, r);
    let lamp = w.s.lamp;
    w.over(b + 1, 2, if grand { 2 } else { 1 }, lamp);
}

/// A shop here is a hole in the wall with a roof of cloth over the street.
fn stall(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (m, frame) = (w.s.wall, w.s.frame);
    let c = [AWNING_OCHRE, AWNING_RED, AWNING_INDIGO, AWNING_GREEN];
    let k0 = r.below(4);
    w.clear((0, l - 1), 1, ch, 1);
    for i in 1..l - 1 {
        let post = (i - mid).abs() % 4 == 2;
        for k in 1..=ch {
            w.set(i, k, if post { m } else if k == 1 { frame } else if k <= 3 { if w.s.tier >= 2 { WINDOW } else { MASHRAB } } else { m });
        }
        if !post && (i - mid).abs() > 1 {
            w.over(i, 1, 1, st(frame, shape::SLAB_TOP));
        }
    }
    w.doorway((mid, mid), m, 1);
    let d = [DOOR_BLUE, DOOR_PLANK, DOOR_GREEN][r.below(3)];
    w.door(mid, false, d, r);
    for i in 0..l {
        let v = c[(k0 + (i / 2) as usize % 2) % 4];
        w.over(i, 4.min(ch), 1, st(v, shape::STAIR + w.inward()));
        w.over(i, 3, 2, st(v, shape::STAIR + w.inward()));
    }
    for i in [0, l - 1] {
        for k in -w.y..=2 {
            w.over(i, k, 2, st(PALM_LOG, shape::THIN));
        }
    }
    for i in mid - 2..=mid + 2 {
        w.over(i, 5.min(ch + 1), 1, st(TEAK, shape::PLATE + w.inward()));
    }
    w.sign(mid, 5.min(ch + 1), 1);
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let Some(g) = sh.wings.iter().max_by_key(|g| (g.to, g.size().0 * g.size().1)) else { return };
    let (gw, gd) = g.size();
    let y = sh.ys[g.to as usize] + 1;
    if !matches!(g.roof, Roof::Flat) || gw < 7 || gd < 7 || s.fam == REEDS {
        return;
    }
    let cat = ARCHES[arch as usize].cat;
    // a tower to catch the wind and send it downstairs
    if s.tier >= 1 && !matches!(cat, Cat::Farm) && r.chance(0.7) {
        let (x, z) = (g.x1 - 3, g.z1 - 3);
        let h = 4 + s.tier as i32;
        for k in 0..=h {
            for b in 0..3 {
                for a in 0..3 {
                    let edge = a != 1 || b != 1;
                    let vent = k >= h - 3 && k < h && (a == 1 || b == 1);
                    if edge {
                        c.put(x + a, y + k, z + b, if k == h { s.trim } else if vent { MASHRAB } else { s.wall });
                    } else if k == h {
                        c.put(x + a, y + k, z + b, s.trim);
                    }
                }
            }
        }
        for (a, b, d) in [(-1, 1, E), (3, 1, W), (1, -1, S), (1, 3, N)] {
            // the poles the plasterers stand on
            c.put(x + a, y + h - 4, z + b, st(PALM_LOG, if d % 2 == 0 { shape::BEAM_Z } else { shape::BEAM_X }));
        }
    }
    if s.tier >= 3 && gw >= 11 && matches!(s.fam, SCREENS | BLUE) {
        let (x, z) = (g.x0 + 4, g.z0 + 4);
        if !sh.mask(g.to, x, z) {
            c.turn(x as f32, y, z as f32, 2, 1.0, |_| 2.6, s.wall, None);
            c.turn(x as f32, y + 1, z as f32, 4, 1.0, |k| (9.0 - k * k * 0.62).max(0.0).sqrt(), if s.fam == BLUE { TILE_TEAL } else { ADOBE_WHITE }, Some(st(GILT, shape::THIN)));
        }
    }
    // jars, and somebody's bed for the hot months
    for _ in 0..3 {
        let (x, z) = (r.int(g.x0 + 1, g.x1 - 1), r.int(g.z0 + 1, g.z1 - 1));
        if c.get(x, y, z) == KEEP && g.covers(x, z) {
            c.put(x, y, z, st([TILE_TERRACOTTA, REED_MAT][r.below(2)], if r.chance(0.5) { shape::POST } else { shape::SLAB }));
        }
    }
}
