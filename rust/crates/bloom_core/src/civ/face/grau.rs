//! Grauholt: everything reaches. Buttresses with needles on them, windows that end in a point, black
//! timber leaning over the lane, brick gables pierced like lace, towers for looking down out of.

use super::*;

pub const FAMILIES: &[&str] = &["gothic stone", "black timber", "strong house", "basalt and iron", "pierced brick", "hovel"];
pub const GOTHIC: u8 = 0;
pub const TIMBERS: u8 = 1;
pub const STRONG: u8 = 2;
pub const BASALT_F: u8 = 3;
pub const PIERCED: u8 = 4;
pub const HOVEL: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[HOVEL, HOVEL, TIMBERS],
        1 => &[TIMBERS, TIMBERS, STRONG, HOVEL],
        2 => &[TIMBERS, PIERCED, GOTHIC, STRONG, BASALT_F],
        3 => &[GOTHIC, GOTHIC, PIERCED, BASALT_F, STRONG],
        _ => &[GOTHIC, GOTHIC, BASALT_F],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let t = s.tier;
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.shutter = AIR;
    s.eave = 1;
    match s.fam {
        GOTHIC => {
            s.wall = pick(&[GOTHIC_BRICK, ASHLAR_GREY, STONE_BRICK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = pick(&[RUSTIC_GREY, BASALT]);
            s.frame = GOTHIC_TRIM;
            s.trim = GOTHIC_TRIM;
            s.roof = pick(&[ROOF_SLATE, ROOF_SCALE, ROOF_ASH]);
            s.roofs = [Roof::Steep; 3];
            s.glass = if t >= 3 { GLASS_LANCET } else { LATTICE };
        }
        TIMBERS => {
            s.base = pick(&[DEEP_COBBLE, STONE_BRICK, FIELD_STONE]);
            s.wall = pick(&[STONE_BRICK, PLASTER_CREAM, BATTEN_DARK]);
            s.upper = pick(&[FRAME_CROSS, FRAME_DIAG, BATTEN_DARK, FRAME_BRICK]);
            s.gable = s.upper;
            s.frame = DARK_LOG;
            s.trim = DARK_OAK;
            s.roof = pick(&[ROOF_SLATE, ROOF_BROWN, ROOF_SCALE, ROOF_WOOD]);
            s.roofs = [Roof::Steep; 3];
            s.glass = LATTICE;
            s.shutter = pick(&[DARK_OAK, SHUTTER_RED, AIR]);
        }
        STRONG => {
            s.wall = pick(&[DEEP_COBBLE, STONE_BRICK, MOSSY_BRICK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = RUSTIC_DARK;
            s.frame = ASHLAR_GREY;
            s.trim = ASHLAR_GREY;
            s.roof = pick(&[ROOF_SLATE, ROOF_BLACK]);
            s.roofs = [Roof::Crown, Roof::Steep, Roof::Crown];
            s.glass = pick(&[LATTICE, GLASS_AMBER]);
        }
        BASALT_F => {
            s.wall = pick(&[BASALT, BLACK_BRICK, SLATE_ROCK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = RUSTIC_DARK;
            s.frame = GOTHIC_TRIM;
            s.trim = ASHLAR_GREY;
            s.roof = pick(&[ROOF_SCALE, ROOF_ZINC, ROOF_BLACK]);
            s.roofs = [Roof::Mansard, Roof::Steep, Roof::Mansard];
            s.eave = 0;
            s.glass = pick(&[GLASS_CURTAINED, GLASS_DRAPE]);
        }
        PIERCED => {
            s.wall = pick(&[DARK_BRICK, BROWN_BRICK, RED_BRICK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = pick(&[RUSTIC_DARK, RUSTIC_GREY]);
            s.frame = GLAZED_OXBLOOD;
            s.trim = pick(&[ASHLAR_GREY, BLACK_BRICK]);
            s.roof = pick(&[ROOF_SLATE, ROOF_SCALE_RED, ROOF_BLACK]);
            s.roofs = [Roof::Steep; 3];
            s.glass = LATTICE;
        }
        _ => {
            s.base = MOSSY_COBBLE;
            s.wall = pick(&[COBBLE, MOSSY_COBBLE, GREY_WOOD]);
            s.upper = GREY_WOOD;
            s.gable = GREY_WOOD;
            s.frame = DARK_LOG;
            s.trim = DARK_OAK;
            s.roof = pick(&[THATCH, ROOF_WOOD, ROOF_MOSS]);
            s.roofs = [Roof::Steep, Roof::Gable, Roof::Steep];
            s.vines = 0.2;
        }
    }
    if t >= 2 {
        s.floor = pick(&[HERRING_STONE, TILE_CHECK, TILE_SLATE, MARBLE]);
        s.floor_up = pick(&[COFFER_WOOD, DARK_OAK, HERRING_DARK]);
        s.inner = pick(&[PANEL_DARK, DAMASK_RED, DAMASK_GREEN, STONE_BRICK]);
    }
}

/// A pier with its feet apart and a needle on its head.
fn buttress(w: &mut Wall, i: i32, m: Id, trim: Id) {
    let ch = w.ch();
    if w.q.f == 0 {
        for k in -w.y..=ch + 1 {
            w.over(i, k, 1, m);
            w.over(i, k, 2, if k >= ch { st(trim, shape::STAIR + w.inward()) } else { m });
        }
        w.over(i, -w.y, 3, st(m, shape::STAIR + w.inward()));
    } else {
        for k in 0..=ch + 1 {
            w.over(i, k, 1, m);
        }
    }
    if w.last {
        let k = ch + 2;
        w.over(i, k, 1, trim);
        w.over(i, k + 1, 1, st(trim, shape::POST));
        w.over(i, k + 2, 1, st(trim, shape::THIN));
    }
}

/// Two lights under one point.
fn lancet(w: &mut Wall, q: (i32, i32), lo: i32, hi: i32, g: Id, trim: Id) {
    w.glaze(q, lo, hi, g);
    let (l, rr) = (w.along(false), w.along(true));
    if q.1 > q.0 {
        w.over(q.0, hi, 1, st(trim, shape::STAIR_TOP + l));
        w.over(q.1, hi, 1, st(trim, shape::STAIR_TOP + rr));
        w.over(q.0, hi + 1, 1, st(trim, shape::STAIR + rr));
        w.over(q.1, hi + 1, 1, st(trim, shape::STAIR + l));
    } else {
        w.over(q.0, hi + 1, 1, st(trim, shape::SLAB));
    }
    for i in q.0..=q.1 {
        w.out(i, lo - 1, 1, st(trim, shape::STAIR + w.inward()));
    }
    for k in lo..hi {
        w.plate(q.0 - 1, k, trim);
        w.plate(q.1 + 1, k, trim);
    }
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (base, trim, frame, g) = (w.s.base, w.s.trim, w.s.frame, w.s.glass);
    let fam = w.s.fam;
    if f == 0 {
        for i in 0..l {
            w.set(i, 1, base);
        }
        for i in w.round() {
            w.out(i, -w.y, 1, st(base, shape::STAIR + w.inward()));
        }
    }
    let street = f == 0 && w.front;
    let shop = street && w.trades();
    if shop {
        shopfront(w, r);
    } else {
        match fam {
            GOTHIC | PIERCED | BASALT_F => {
                let two = if l >= 8 { 2 } else { 1 };
                let b = if w.sh.sealed { vec![] } else { w.bays(two, 2) };
                let mid = l / 2;
                let hi = if f == 0 { ch.min(4) } else { ch.min(if ch >= 4 { 4 } else { 3 }) };
                let lo = if f == 0 { 2 } else { 1 + (fam != BASALT_F) as i32 };
                for q in &b {
                    if street && q.0 <= mid + 2 && q.1 >= mid - 3 {
                        continue;
                    }
                    if fam == BASALT_F {
                        // tall and thin, with iron up to the knee
                        w.glaze(*q, lo, hi, g);
                        for i in q.0 - 1..=q.1 + 1 {
                            w.out(i, hi + 1, 1, st(trim, shape::STAIR_TOP + w.inward()));
                        }
                        for i in q.0..=q.1 {
                            w.out(i, lo, 1, st(WROUGHT, shape::PANE));
                            w.out(i, lo - 1, 1, st(trim, shape::SLAB_TOP));
                        }
                    } else {
                        lancet(w, *q, lo, hi, g, trim);
                    }
                }
                if w.s.tier >= 2 && fam != BASALT_F && l >= 6 {
                    // a buttress between every two windows, and at the corners
                    let mut at = vec![0, l - 1];
                    for p in b.windows(2) {
                        at.push((p[0].1 + p[1].0) / 2);
                    }
                    for i in at {
                        if !(street && (i - mid).abs() <= 3) {
                            buttress(w, i, if fam == PIERCED { w.s.wall } else { w.s.wall }, trim);
                        }
                    }
                }
                if fam == PIERCED && f > 0 {
                    for i in 1..l - 1 {
                        let v = w.c.get(w.spot(i, ch, 0).0, w.spot(i, ch, 0).1, w.spot(i, ch, 0).2);
                        if v == w.s.upper {
                            w.set(i, ch, if i % 2 == 0 { BLIND_ARCH } else { QUATREFOIL });
                        }
                    }
                }
                w.band(ch + 1, 1, st(trim, if w.last { shape::STAIR_TOP + w.inward() } else { shape::SLAB_TOP }));
                if w.last && fam == GOTHIC && l >= 8 && w.s.tier >= 3 {
                    // something with its mouth open, to throw the rain clear
                    for i in [l / 4, l * 3 / 4] {
                        w.over(i, ch + 1, 2, st(trim, shape::STAIR_TOP + w.inward()));
                        w.over(i, ch + 1, 3, st(trim, shape::SLAB_TOP));
                    }
                }
            }
            STRONG => {
                for i in [0, l - 1] {
                    for k in 1..=ch {
                        if k % 2 == 1 {
                            w.set(i, k, frame);
                        }
                    }
                }
                let b = if w.sh.sealed { vec![] } else { w.bays(1, 3) };
                let mid = l / 2;
                for q in &b {
                    if street && (q.0 - mid).abs() <= 2 {
                        continue;
                    }
                    w.glaze(*q, 2, if f == 0 { 2 } else { ch.min(3) }, if f == 0 { st(BARS, shape::PANE) } else { g });
                    for i in [q.0 - 1, q.0 + 1] {
                        w.set(i, 2, frame);
                    }
                    w.set(q.0, ch.min(if f == 0 { 3 } else { 4 }), frame);
                }
                if w.last {
                    w.band(ch + 1, 1, st(trim, shape::STAIR_TOP + w.inward()));
                }
            }
            _ => {
                for i in [0, l - 1] {
                    for k in 1..=ch {
                        w.set(i, k, if f == 0 && fam == TIMBERS { base } else { frame });
                    }
                }
                if f > 0 && w.q.dir == N {
                    for i in (0..l).step_by(2) {
                        w.corbel(i, 0, 1, trim);
                    }
                }
                let b = if w.sh.sealed { vec![] } else { w.bays(if l >= 9 { 3 } else { 1 }, 2) };
                let mid = l / 2;
                for q in &b {
                    if street && q.0 <= mid + 1 && q.1 >= mid - 1 {
                        continue;
                    }
                    w.glaze(*q, 2, ch.min(3), g);
                    for i in q.0 - 1..=q.1 + 1 {
                        w.out(i, ch.min(3) + 1, 1, st(trim, shape::SLAB));
                        if (q.0..=q.1).contains(&i) {
                            w.out(i, 1, 1, st(trim, shape::SLAB_TOP));
                        }
                    }
                    if w.s.shutter != AIR {
                        for k in 2..=ch.min(3) {
                            w.plate(q.0 - 1, k, w.s.shutter);
                            w.plate(q.1 + 1, k, w.s.shutter);
                        }
                    }
                }
            }
        }
        if street {
            portal(w, r);
        }
    }
    if w.s.vines > 0.0 && r.chance(0.5) {
        let i = r.int(0, l - 1);
        for k in 1..=r.int(1, ch) {
            let (x, y, z) = w.spot(i, k, 0);
            if w.c.is_solid(x, y, z) {
                w.out(i, k, 1, st(VINE, w.inward()));
            }
        }
    }
}

/// A door that gets smaller as you go in: arch behind arch.
fn portal(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (base, trim) = (w.s.base, w.s.trim);
    let grand = w.sh.front == Front::Grand || w.s.tier >= 3 && l >= 9;
    let two = l >= 9 && grand;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    let m = if matches!(w.s.fam, TIMBERS | HOVEL) { w.s.frame } else { base };
    w.doorway((a, b), m, 3);
    if grand {
        for (far, wide, tall) in [(1, 1, 4), (2, 2, 5)] {
            for i in a - wide..=b + wide {
                let edge = i == a - wide || i == b + wide;
                for k in -w.y..=tall.min(ch) {
                    if edge {
                        w.over(i, k, far, if k == tall.min(ch) { trim } else { w.s.wall });
                    }
                }
            }
            let k = tall.min(ch);
            for i in a - wide + 1..b + wide {
                w.over(i, k + 1, far, w.s.wall);
            }
            w.over(a - wide + 1, k, far, st(trim, shape::STAIR_TOP + w.along(false)));
            w.over(b + wide - 1, k, far, st(trim, shape::STAIR_TOP + w.along(true)));
        }
        // the gable over it, and the eye in the gable
        let half = (b - a) / 2 + 3;
        for i in a - 2..=b + 2 {
            let up = half - ((2 * i - a - b).abs() + 1) / 2;
            for k in 0..=up * 2 {
                w.over(i, ch.min(5) + 1 + k, 2, if k == up * 2 { st(trim, if up >= half - 1 { shape::THIN } else { shape::STAIR + w.along(2 * i < a + b) }) } else if k == 1 && (2 * i - a - b).abs() <= 1 { QUATREFOIL } else { w.s.wall });
            }
        }
    } else {
        for i in [a - 1, b + 1] {
            for k in 1..=2 {
                w.plate(i, k, trim);
            }
        }
        for i in a - 1..=b + 1 {
            w.out(i, 3, 1, st(w.s.roof, shape::STAIR + w.inward()));
        }
    }
    let d = w.s.door;
    w.door(b, two, d, r);
    let lamp = w.s.lamp;
    for i in if grand { vec![a - 3, b + 3] } else { vec![b + 2] } {
        w.over(i, 3, 1, lamp);
        w.over(i, 4, 1, CHAIN);
    }
    if w.sh.board || grand {
        w.sign(b, if grand { ch.min(5) + 1 } else { 4 }, if grand { 3 } else { 1 });
        if w.sh.board && !grand {
            for i in mid - 2..=mid + 2 {
                w.plate(i, 4, DARK_OAK);
            }
        }
    }
}

fn shopfront(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let wood = [DARK_OAK, PANEL_DARK, BATTEN_DARK, TEAK][r.below(4)];
    let trim = w.s.trim;
    for i in 1..l - 1 {
        let post = (i - mid).abs() % 3 == 2;
        for k in 1..=ch {
            w.set(i, k, if post { wood } else if k == 1 { wood } else if k <= 3 { [LATTICE, GLASS_AMBER][(l % 2) as usize] } else { w.s.wall });
        }
        if post {
            for k in 1..=3 {
                w.panel(i, k, wood);
            }
        } else if (i - mid).abs() > 1 {
            // a pointed head to each light
            w.panel(i, 1, wood);
            let up = (i - mid).abs() % 3 == 0;
            w.out(i, 3, 1, st(wood, shape::STAIR_TOP + w.along(up == (i > mid))));
        }
    }
    let d = w.s.door;
    w.set(mid, 3, wood);
    w.door(mid, false, d, r);
    for i in 0..l {
        w.over(i, 4.min(ch), 1, st(w.s.roof, shape::STAIR + w.inward()));
        w.over(i, 5.min(ch + 1), 1, st(wood, shape::PLATE + w.inward()));
    }
    let _ = trim;
    w.sign(mid, 5.min(ch + 1), 1);
    let lamp = w.s.lamp;
    for i in [mid - 2, mid + 2] {
        w.over(i, 3, 2, lamp);
    }
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let home = !matches!(ARCHES[arch as usize].cat, Cat::Farm | Cat::Works);
    for (n, g) in sh.wings.iter().enumerate() {
        let (gw, gd) = g.size();
        if g.round || g.cut > 0 || sh.sealed || !home {
            continue;
        }
        let y = sh.ys[g.to as usize] + 1;
        if matches!(g.roof, Roof::Steep | Roof::Mansard) && s.tier >= 1 {
            // rows of little hooded eyes, one above another
            let sides: Vec<(usize, i32)> = if g.roof == Roof::Mansard { vec![(N, gw), (S, gw), (E, gd), (W, gd)] } else if gw >= gd { vec![(N, gw), (S, gw)] } else { vec![(E, gd), (W, gd)] };
            for (dir, len) in sides {
                if sh.attached[dir] || len < 7 {
                    continue;
                }
                let k = (len / 5).max(1);
                for j in 0..k {
                    let a = len / 2 + (j * 2 - k + 1) * 5 / 2;
                    let (x, z) = match dir { N => (g.x0 + a, g.z0), S => (g.x0 + a, g.z1), E => (g.x1, g.z0 + a), _ => (g.x0, g.z0 + a) };
                    if a >= 2 && a <= len - 3 && !sh.mask(g.to, x, z) {
                        let i = if g.roof == Roof::Steep { 1 } else { 0 };
                        dormer(c, x - DIR[dir].0 * i, y + 2 * i, z - DIR[dir].1 * i, dir, 1, 2, s.gable, s.roof, st(s.glass, 0), true);
                    }
                }
            }
        }
        if matches!(g.roof, Roof::Steep) && n == 0 && s.tier >= 2 {
            // iron down the ridge
            let along_x = gw >= gd;
            let (a, b) = if along_x { (g.x0, g.x1) } else { (g.z0, g.z1) };
            for q in a..=b {
                let (x, z) = if along_x { (q, (g.z0 + g.z1) / 2) } else { ((g.x0 + g.x1) / 2, q) };
                if let Some(p) = seat(c, x, z).filter(|p| *p > y + 3) {
                    c.put(x, p, z, if q == a || q == b { st(s.trim, shape::THIN) } else { st(WROUGHT, shape::PANE) });
                }
            }
        }
        // a turret hung on the corner, for the draughts and the view
        if n == 0 && s.tier >= 2 && matches!(s.fam, GOTHIC | STRONG | BASALT_F) && gw >= 9 && sh.storeys() >= 2 && r.chance(0.55) {
            let right = r.chance(0.5);
            if !sh.attached[if right { E } else { W }] {
                let (x, z) = (if right { g.x1 } else { g.x0 }, g.z0);
                bartizan(c, sh, x, z, sh.ys[1] + 2, y + 3);
            }
        }
    }
}

fn bartizan(c: &mut Canvas, sh: &Shell, x: i32, z: i32, from: i32, to: i32) {
    let s = &sh.st;
    for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
        let (px, pz) = (x + a, z + b);
        if sh.mask(0, px, pz) && sh.mask(1, px, pz) {
            for y in to - 3..=to + 1 {
                c.soft(px, y, pz, s.wall);
            }
            continue;
        }
        for y in from..=to {
            let v = if y == from { st(s.trim, shape::SLAB_TOP) } else if (a == 0 || b == 0) && (y - from) % 4 == 2 { s.glass } else { s.wall };
            c.put(px, y, pz, v);
        }
    }
    c.put(x - 1, from - 1, z - 1, KEEP);
    c.turn(x as f32, to + 1, z as f32, 8, 0.6, |y| 2.5 * (1.0 - y / 8.4), s.roof, Some(st(s.trim, shape::THIN)));
}
