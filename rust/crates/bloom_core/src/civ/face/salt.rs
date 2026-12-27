//! The Saltmarch: painted boards and white corners, houses on legs, sheds black with tar, boats turned
//! over and lived under, stone quays, and the captains' houses with a walk on the roof to watch from.

use super::*;

pub const FAMILIES: &[&str] = &["painted boards", "on stilts", "net loft", "upturned hull", "harbour stone", "captain's house"];
pub const BOARDS: u8 = 0;
pub const STILTS: u8 = 1;
pub const TAR: u8 = 2;
pub const HULL: u8 = 3;
pub const QUAY: u8 = 4;
pub const CAPTAIN: u8 = 5;

const PAINT: [Id; 6] = [SIDING_BLUE, SIDING_RED, SIDING_YELLOW, SIDING_TEAL, SIDING_GREEN, SIDING_WHITE];

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[STILTS, STILTS, TAR, HULL],
        1 => &[BOARDS, STILTS, TAR, HULL],
        2 => &[BOARDS, BOARDS, STILTS, QUAY, TAR, HULL],
        3 => &[CAPTAIN, BOARDS, QUAY, CAPTAIN],
        _ => &[CAPTAIN],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let t = s.tier;
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.eave = 1;
    s.shutter = pick(&[SHUTTER_WHITE, SHUTTER_BLUE, AIR, SHUTTER_GREEN]);
    s.glass = pick(&[WINDOW, GLASS_CURTAINED]);
    match s.fam {
        BOARDS => {
            s.wall = pick(&PAINT);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = pick(&[FIELD_STONE, COBBLE]);
            s.frame = SIDING_WHITE;
            s.trim = SIDING_WHITE;
            s.roof = pick(&[ROOF_ASH, ROOF_SLATE, ROOF_WOOD, ROOF_RED]);
            s.roofs = [Roof::Gable, Roof::Barn, Roof::Steep];
        }
        STILTS => {
            s.wall = if t == 0 { pick(&[SIDING_PEELING, DRIFTWOOD, GREY_WOOD]) } else { pick(&[SIDING_TEAL, SIDING_PEELING, SIDING_BLUE, DRIFTWOOD]) };
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = DRIFTWOOD;
            s.frame = if t == 0 { DRIFTWOOD } else { SIDING_WHITE };
            s.trim = DRIFTWOOD;
            s.roof = pick(&[CORRUGATED, ROOF_WOOD, THATCH, ROOF_ASH]);
            s.roofs = [Roof::Gable, Roof::Low, Roof::Hip];
            s.eave = 2;
            s.floor = GREY_WOOD;
        }
        TAR => {
            s.wall = TARRED;
            (s.upper, s.gable) = (TARRED, TARRED);
            s.base = pick(&[COBBLE, BARNACLES]);
            s.frame = SIDING_WHITE;
            s.trim = SIDING_WHITE;
            s.roof = pick(&[ROOF_BLACK, ROOF_RED, ROOF_WOOD]);
            s.roofs = [Roof::Steep, Roof::Gable, Roof::Steep];
            s.shutter = pick(&[SHUTTER_RED, AIR, SHUTTER_WHITE]);
        }
        HULL => {
            s.wall = pick(&[DRIFTWOOD, SIDING_WHITE, FIELD_STONE]);
            s.upper = s.wall;
            s.gable = pick(&[HULL_RED, HULL_GREEN]);
            s.base = pick(&[FIELD_STONE, BARNACLES]);
            s.frame = GREY_WOOD;
            s.trim = GREY_WOOD;
            s.roof = s.gable;
            s.roofs = [Roof::Vault; 3];
            s.shutter = AIR;
        }
        QUAY => {
            s.wall = pick(&[FIELD_STONE, ASHLAR_GREY, STONE_BRICK]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = RUSTIC_GREY;
            s.frame = ASHLAR;
            s.trim = ASHLAR;
            s.roof = pick(&[ROOF_SLATE, ROOF_BARREL_OLD]);
            s.roofs = [Roof::Gable, Roof::Steep, Roof::Gable];
        }
        _ => {
            s.wall = pick(&[SIDING_WHITE, SIDING_YELLOW, SIDING_WHITE]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = pick(&[ASHLAR, RED_BRICK]);
            s.frame = if s.wall == SIDING_WHITE { SIDING_BLACK } else { SIDING_WHITE };
            s.trim = SIDING_WHITE;
            s.roof = pick(&[ROOF_ASH, ROOF_SLATE, ROOF_PATINA]);
            s.roofs = [Roof::Hip, Roof::Mansard, Roof::Hip];
            s.shutter = pick(&[SHUTTER_GREEN, SHUTTER_BLUE, SIDING_BLACK]);
        }
    }
    if t >= 2 {
        s.inner = pick(&[SIDING_WHITE, PLASTER_WHITE, BIRCH, PAPER_STRIPE]);
        s.floor = if s.fam == STILTS { GREY_WOOD } else { pick(&[OAK, BIRCH, TILE_AZUL]) };
    }
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (base, trim, frame, fam) = (w.s.base, w.s.trim, w.s.frame, w.s.fam);
    let street = f == 0 && w.front;
    let mid = l / 2;
    // white boards at every corner, and a white line under every floor
    for i in [0, l - 1] {
        for k in 1..=ch {
            if fam == QUAY {
                if k % 2 == 1 { w.set(i, k, frame) }
            } else {
                w.plate(i, k, frame);
            }
        }
    }
    if f == 0 {
        for i in 0..l {
            if fam == STILTS {
                w.set(i, 1, w.s.wall);
            } else {
                w.set(i, 1, base);
            }
        }
        if fam == STILTS && w.y >= 3 {
            legs(w);
        }
    } else {
        w.band(0, 1, st(trim, if fam == CAPTAIN { shape::SLAB_TOP } else { shape::PLATE + w.inward() }));
    }
    let shop = street && w.trades();
    if !w.sh.sealed && !shop {
        let b = w.bays(if fam == CAPTAIN || l < 8 { 1 } else { 2 }, 2);
        let head = ch.min(3);
        let g = w.s.glass;
        for q in &b {
            if street && q.0 <= mid + 1 && q.1 >= mid - 1 {
                continue;
            }
            if fam == HULL && f > 0 {
                w.glaze((q.0, q.0), 2, 2, g);
                w.over(q.0, 3, 1, st(BRASS, shape::SLAB));
                w.over(q.0, 1, 1, st(BRASS, shape::SLAB_TOP));
                continue;
            }
            let lo = if fam == CAPTAIN && f > 0 { 1 } else { 2 };
            w.glaze(*q, lo, head, g);
            for i in q.0 - 1..=q.1 + 1 {
                w.out(i, head + 1, 1, st(trim, shape::SLAB));
            }
            for k in lo..=head {
                let v = if w.s.shutter != AIR { w.s.shutter } else { trim };
                w.plate(q.0 - 1, k, v);
                w.plate(q.1 + 1, k, v);
            }
            for i in q.0..=q.1 {
                w.out(i, lo - 1, 1, if r.chance(0.3) { st(FLOWER_BOX, shape::SLAB_TOP) } else { st(trim, shape::SLAB_TOP) });
            }
        }
    }
    // a deck to sit on, on whichever side looks at the water
    let deck = !w.sh.sealed && l >= 6 && w.q.dir % 2 == 0 && (fam == STILTS && f == 0 && !shop || matches!(fam, BOARDS | CAPTAIN) && f > 0 && w.q.dir == N);
    if deck {
        let rail = st(if fam == STILTS { DRIFTWOOD } else { SIDING_WHITE }, shape::FENCE);
        for i in 0..l {
            for far in 1..=2 {
                w.over(i, 0, far, st(w.s.stair, shape::SLAB_TOP));
                w.over(i, 1, far, AIR);
                w.over(i, 2, far, AIR);
            }
            if !(street && (i - mid).abs() <= 1) {
                w.over(i, 1, 2, rail);
            }
        }
        for i in [0, l - 1] {
            for k in 1..=ch {
                w.over(i, k, 2, st(frame, shape::THIN));
            }
        }
        if f > 0 {
            let (x, y, z) = w.spot(mid, 1, 0);
            w.c.put(x, y, z, st(DOOR_PANE, w.q.dir as u16));
            w.c.put(x, y + 1, z, st(DOOR_PANE, w.q.dir as u16 | 8));
            for i in 0..l {
                if i % 4 == mid % 4 {
                    for k in 0..w.y - w.sh.ys[f as usize - 1] {
                        w.over(i, -k, 2, st(frame, shape::THIN));
                    }
                }
            }
        }
    }
    if street {
        if shop { shopfront(w, r) } else { entrance(w, r) }
    }
    if matches!(fam, TAR | QUAY | HULL) && w.q.dir != N && r.chance(0.6) && l >= 6 {
        // whatever was hung up to dry in spring
        let i = r.int(1, l - 3);
        w.over(i, 2, 1, st(ROPE_BALE, shape::PANEL + w.inward()));
        w.over(i + 1, 3.min(ch), 1, st(SAILCLOTH, shape::PLATE + w.inward()));
        w.over(i + 1, 2, 1, st(SAILCLOTH, shape::PLATE + w.inward()));
    }
}

/// Posts down into the mud, crossed where the tide pulls hardest.
fn legs(w: &mut Wall) {
    let l = w.len();
    for i in 0..l {
        let post = i % 3 == 0 || i == l - 1;
        for k in 1 - w.y..0 {
            w.set(i, k, if post { st(DEAD_LOG, shape::POST) } else { AIR });
        }
        w.set(i, 0, if post { DEAD_LOG } else { st(DEAD_LOG, if w.q.dir % 2 == 0 { shape::BEAM_X } else { shape::BEAM_Z }) });
        w.set(i, -w.y, if post { BARNACLES } else { KEEP });
    }
}

fn entrance(w: &mut Wall, r: &mut Rng) {
    let (l, ch, fam) = (w.len(), w.ch(), w.s.fam);
    let mid = l / 2;
    let trim = w.s.trim;
    let grand = w.sh.front == Front::Grand;
    w.doorway((mid, mid), if fam == QUAY { ASHLAR } else { w.s.wall }, 2);
    for i in [mid - 1, mid + 1] {
        for k in 1..=3 {
            w.plate(i, k, trim);
        }
    }
    let d = [DOOR_RED, DOOR_BLUE, DOOR_GREEN, DOOR_WHITE, DOOR_PLANK][if w.s.tier == 0 { 4 } else { r.below(4) }];
    w.door(mid, false, d, r);
    if fam == CAPTAIN || grand {
        // a small temple front, in planks
        for i in [mid - 2, mid + 2] {
            for k in -w.y..=ch {
                w.over(i, k, 2, st(SIDING_WHITE, shape::POST));
            }
        }
        for i in mid - 3..=mid + 3 {
            let up = 3 - (i - mid).abs();
            for far in 1..=2 {
                w.over(i, ch + 1, far, SIDING_WHITE);
                for k in 0..up {
                    w.over(i, ch + 2 + k, far, if k + 1 == up { st(w.s.roof, if up == 3 { shape::SLAB } else { shape::STAIR + w.along(i < mid) }) } else { SIDING_WHITE });
                }
            }
        }
    } else {
        for i in mid - 1..=mid + 1 {
            w.out(i, 3, 1, st(w.s.roof, shape::STAIR + w.inward()));
        }
    }
    w.over(mid + 1, 2, 1, w.s.lamp);
    w.sign(mid, if grand { ch + 1 } else { 4 }, if grand { 3 } else { 1 });
    if w.sh.board {
        for i in mid - 2..=mid + 2 {
            w.over(i, 4, 1, st(HULL_RED, shape::PLATE + w.inward()));
        }
    }
}

fn shopfront(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let c = PAINT[r.below(5)];
    for i in 1..l - 1 {
        let post = (i - mid).abs() % 4 == 1;
        for k in 1..=ch {
            w.set(i, k, if post { SIDING_WHITE } else if k == 1 { c } else if k <= 3 { WINDOW } else { w.s.wall });
        }
        if !post && (i - mid).abs() > 1 {
            w.out(i, 1, 1, st(SIDING_WHITE, shape::SLAB_TOP));
        }
        // sailcloth, striped by whoever had paint left
        if (i - mid).abs() > 1 {
            w.hood(i, 4.min(ch), 1, if i % 2 == 0 { SAILCLOTH } else { c });
            w.hood(i, 3, 2, if i % 2 == 0 { SAILCLOTH } else { c });
        }
    }
    w.set(mid, 3, WINDOW);
    w.door(mid, false, DOOR_PANE, r);
    for i in mid - 2..=mid + 2 {
        w.over(i, ch.max(4) + 1, 1, st(c, shape::PLATE + w.inward()));
    }
    w.sign(mid, ch.max(4) + 1, 1);
    w.over(mid - 1, 3, 1, w.s.lamp);
    w.over(mid + 1, 3, 1, w.s.lamp);
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let g = sh.wings[0];
    let (gw, gd) = g.size();
    let y = sh.ys[g.to as usize] + 1;
    let (cx, cz) = ((g.x0 + g.x1) / 2, (g.z0 + g.z1) / 2);
    if sh.sealed || sh.mask(g.to, cx, cz) {
        return;
    }
    if s.fam == CAPTAIN && gw >= 9 && gd >= 9 && matches!(g.roof, Roof::Hip | Roof::Mansard) {
        // the widow's walk, and the glass room it goes round
        if let Some(p) = seat(c, cx, cz) {
            let p = p - 1;
            for z in cz - 3..=cz + 3 {
                for x in cx - 3..=cx + 3 {
                    let e = (x - cx).abs().max((z - cz).abs());
                    for k in p + 1..p + 6 {
                        c.put(x, k, z, AIR);
                    }
                    c.put(x, p, z, s.floor_up);
                    if e == 3 {
                        c.put(x, p + 1, z, st(SIDING_WHITE, shape::FENCE));
                    } else if e == 1 {
                        for k in 1..=3 {
                            c.put(x, p + k, z, if (x - cx).abs() == 1 && (z - cz).abs() == 1 { SIDING_WHITE } else { GLASS_AMBER });
                        }
                    }
                    if e <= 2 {
                        c.put(x, p + 4, z, if e == 2 { st(s.roof, shape::SLAB) } else { s.roof });
                    }
                }
            }
            c.put(cx, p + 5, cz, st(BRASS, shape::POST));
            c.put(cx, p + 6, cz, st(BRASS, shape::THIN));
        }
    } else if matches!(g.roof, Roof::Gable | Roof::Steep | Roof::Barn) && s.tier >= 1 {
        let sides: [(usize, i32); 2] = if gw >= gd { [(N, gw), (S, gw)] } else { [(E, gd), (W, gd)] };
        for (dir, len) in sides {
            if sh.attached[dir] || len < 8 {
                continue;
            }
            let a = len / 2;
            let (x, z) = match dir { N => (g.x0 + a, g.z0 + 1), S => (g.x0 + a, g.z1 - 1), E => (g.x1 - 1, g.z0 + a), _ => (g.x0 + 1, g.z0 + a) };
            dormer(c, x, y + 1, z, dir, if len >= 12 { 3 } else { 1 }, 2, s.wall, s.roof, s.glass, true);
        }
    }
    if s.fam == TAR && gd > gw && !matches!(ARCHES[arch as usize].cat, Cat::Civic) {
        // the beam the catch goes up by
        let z = g.z0 - 1;
        let k = y + gw / 2 - 1;
        c.put(cx, k, z, st(DARK_OAK, shape::BEAM_Z));
        c.put(cx, k, z - 1, st(DARK_OAK, shape::BEAM_Z));
        for q in 1..=r.int(2, 4) {
            c.put(cx, k - q, z - 1, CHAIN);
        }
    }
}
