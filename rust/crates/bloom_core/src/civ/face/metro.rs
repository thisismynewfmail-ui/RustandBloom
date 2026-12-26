//! Meridian: glass hung on steel, brick lofts with iron stairs down the side, concrete with the grain of the
//! boards still in it, terraces that drip with green, coloured panels, and the estates nobody photographs.

use super::*;

pub const FAMILIES: &[&str] = &["curtain wall", "brick loft", "board-marked concrete", "green terraces", "coloured panels", "estate"];
pub const CURTAIN: u8 = 0;
pub const LOFT_F: u8 = 1;
pub const BOARDS: u8 = 2;
pub const TERRACE: u8 = 3;
pub const PANELS: u8 = 4;
pub const ESTATE: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[ESTATE, ESTATE, LOFT_F],
        1 => &[LOFT_F, ESTATE, PANELS, BOARDS],
        2 => &[LOFT_F, BOARDS, PANELS, TERRACE, LOFT_F],
        3 => &[CURTAIN, CURTAIN, TERRACE, BOARDS, LOFT_F],
        _ => &[CURTAIN, CURTAIN, TERRACE],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.shutter = AIR;
    match s.fam {
        CURTAIN => {
            s.upper = pick(&[GLASS_BLUE, GLASS_GREEN, GLASS_BRONZE, GLASS_BLUE, CURTAIN_WALL]);
            s.wall = pick(&[TRAVERTINE, BLACK_MARBLE, CLAD_WHITE, ASHLAR_GREY]);
            s.glass = s.upper;
            s.frame = pick(&[FIN_STEEL, STEEL, STEEL_DARK]);
            s.base = pick(&[BLACK_MARBLE, ASHLAR_GREY]);
            s.trim = pick(&[CLAD_WHITE, STEEL_DARK, CONCRETE_WHITE]);
            s.gable = s.trim;
        }
        LOFT_F => {
            let w = pick(&[RED_BRICK, BROWN_BRICK, BRICK_LONG, DARK_BRICK, BRICK_BANDED]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = pick(&[CONCRETE, ASHLAR_GREY]);
            s.frame = STEEL_DARK;
            s.trim = pick(&[CONCRETE_WHITE, ASHLAR, CONCRETE]);
            s.glass = GLASS;
        }
        BOARDS => {
            let w = pick(&[BOARD_CONCRETE, CONCRETE_RIB, BOARD_CONCRETE]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = CONCRETE_DARK;
            s.frame = pick(&[BOARD_CONCRETE, CORTEN]);
            s.trim = CONCRETE;
            s.glass = pick(&[GLASS_BRONZE, GLASS]);
        }
        TERRACE => {
            let w = pick(&[BRICK_IVORY, CLAD_WHITE, FIN_WOOD, BRICK_LONG]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = pick(&[ASHLAR_GREY, CONCRETE_DARK]);
            s.frame = FIN_WOOD;
            s.trim = CONCRETE_WHITE;
            s.glass = pick(&[GLASS, GLASS_CURTAINED]);
        }
        PANELS => {
            s.wall = pick(&[CLAD_WHITE, WHITE_BRICK, CONCRETE_WHITE]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.base = CONCRETE_DARK;
            s.frame = pick(&[CLAD_BLUE, CLAD_RED, SIDING_YELLOW, CORTEN]);
            s.trim = pick(&[STEEL_DARK, CONCRETE_WHITE]);
            s.glass = GLASS;
        }
        _ => {
            let w = pick(&[CONCRETE_PANEL, YELLOW_BRICK, BROWN_BRICK, SIDING_PEELING]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = CONCRETE_DARK;
            s.frame = CONCRETE;
            s.trim = CONCRETE;
            s.glass = pick(&[GLASS_CURTAINED, GLASS_DRAPE, WINDOW]);
        }
    }
    if s.tier >= 2 {
        s.floor = pick(&[TERRAZZO, HERRING_OAK, TILE_SLATE, MARBLE]);
        s.floor_up = pick(&[PARQUET, HERRING_OAK, CARPET_GREY]);
        s.inner = pick(&[PLASTER_WHITE, PLASTER_WHITE, PANEL_WHITE, WHITE_BRICK]);
    }
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (base, trim, frame, m) = (w.s.base, w.s.trim, w.s.frame, if f == 0 { w.s.wall } else { w.s.upper });
    if f == 0 {
        for i in w.round() {
            for k in -w.y..=0 {
                w.out(i, k, 1, st(base, if k == 0 && w.y == 0 { shape::SLAB_TOP } else { shape::CUBE }));
            }
        }
        if w.front {
            street(w, r);
            return cap(w, r);
        }
    }
    if w.sh.sealed {
        // a loading dock's worth of wall, with somebody's name on it
        for i in 1..l - 1 {
            if i % 5 == 2 {
                w.plate(i, ch, VENT);
            }
        }
        return cap(w, r);
    }
    let g = w.s.glass;
    match w.s.fam {
        CURTAIN if fast()[m as usize].kind == Kind::Glass => {
            for i in 0..l {
                for k in 1..=ch {
                    w.set(i, k, m);
                }
                if i % 3 == 0 || i == l - 1 {
                    for k in 0..=ch {
                        w.panel(i, k, frame);
                    }
                }
            }
            if f % 4 == 0 {
                w.band(0, 1, trim);
            }
        }
        CURTAIN | PANELS => {
            // ribbons, broken where the panels change colour
            let b = w.bays(if l >= 11 { 4 } else { 2 }, 1);
            for q in &b {
                w.glaze(*q, 2, ch, g);
                for i in q.0..=q.1 {
                    w.out(i, 1, 1, st(trim, shape::SLAB_TOP));
                }
                if w.s.fam == PANELS {
                    let c = [CLAD_BLUE, CLAD_RED, SIDING_YELLOW, SIDING_TEAL, CLAD_WHITE, frame][(q.0 as usize + f as usize * 3 + l as usize) % 6];
                    for i in q.0..=q.1 {
                        w.set(i, 1, c);
                    }
                    for k in 1..=ch {
                        w.plate(q.1 + 1, k, c);
                    }
                }
            }
        }
        LOFT_F => {
            // piers carried up through every floor, and as much window between them as the brick allows
            let b = w.bays(if l >= 10 { 3 } else { 2 }, 1);
            w.skin(&b, 1, ch, |_, k| if k == 0 && f > 0 { trim } else { m });
            for q in &b {
                w.glaze(*q, 1, ch, g);
                for i in q.0..=q.1 {
                    w.set(i, 1, m);
                    w.out(i, 1, 1, st(trim, shape::SLAB));
                    if (i - q.0) % 2 == 1 || q.1 == q.0 + 1 {
                        for k in 2..=ch {
                            w.over(i, k, 1, st(frame, shape::PLATE + w.inward()));
                        }
                    }
                }
                w.arch(*q, ch, m);
            }
        }
        BOARDS => {
            // an egg-crate: every window at the back of its own box
            let b = w.bays(2, 1);
            w.skin(&b, 1, ch, |i, k| if k == 0 { trim } else if i % 6 == 5 && f % 3 == 1 { CORTEN } else { m });
            for q in &b {
                w.glaze(*q, 1, ch, g);
                for i in q.0 - 1..=q.1 + 1 {
                    w.out(i, 0, 2, st(m, shape::SLAB_TOP));
                }
                for k in 1..=ch {
                    w.out(q.0 - 1, k, 2, st(m, shape::PANEL + w.inward()));
                }
                if r.chance(0.25) {
                    for i in q.0..=q.1 {
                        w.over(i, 1, 1, HEDGE);
                    }
                }
            }
        }
        TERRACE => {
            let b = w.bays(3, 1);
            for q in &b {
                w.glaze(*q, 1, ch, g);
                for k in 1..=ch {
                    w.plate(q.0 - 1, k, FIN_WOOD);
                }
            }
            if w.q.dir % 2 == 0 && l >= 6 && f > 0 {
                // a deck the width of the flat, planted by whoever lives there
                let from = if (f + w.q.dir as i32) % 2 == 0 { 0 } else { l / 3 };
                let to = if (f + w.q.dir as i32) % 2 == 0 { l * 2 / 3 } else { l - 1 };
                for i in from..=to {
                    for far in 1..=2 {
                        w.over(i, 0, far, st(trim, shape::SLAB_TOP));
                        w.over(i, 1, far, AIR);
                        w.over(i, 2, far, AIR);
                    }
                    let green = r.chance(0.4);
                    w.over(i, 1, 2, if green { HEDGE } else { st(GLASS_FROST, shape::PANE) });
                    if green && r.chance(0.6) {
                        w.over(i, 0, 3, st(VINE, w.inward()));
                    }
                }
                for i in [from, to] {
                    w.over(i, 1, 1, st(GLASS_FROST, shape::PANE));
                }
                let mid = (from + to) / 2;
                let (x, y, z) = w.spot(mid, 1, 0);
                w.c.put(x, y, z, st(DOOR_GLASS, w.q.dir as u16));
                w.c.put(x, y + 1, z, st(DOOR_GLASS, w.q.dir as u16 | 8));
            }
        }
        _ => {
            // an estate: the same window, again
            let b = w.bays(2, 2);
            for q in &b {
                w.glaze(*q, 2, ch.min(3), g);
                for i in q.0..=q.1 {
                    w.out(i, 1, 1, st(trim, shape::SLAB_TOP));
                }
                match r.below(6) {
                    0 | 1 => w.panel(q.1 + 1, 1, AC_UNIT),
                    2 if f > 0 => {
                        for i in q.0..=q.1 {
                            w.over(i, 0, 1, st(trim, shape::SLAB_TOP));
                            w.over(i, 1, 1, st(BARS, shape::PANE));
                        }
                    }
                    3 if w.s.tier == 0 => w.set(q.0, 2, st(GREY_WOOD, shape::PANEL + w.inward())),
                    _ => {}
                }
            }
            if f == 0 && w.s.tier == 0 {
                for i in 1..l - 1 {
                    if r.chance(0.12) {
                        w.set(i, 1, CRACKED_BRICK);
                    }
                }
            }
            w.band(0, 1, st(trim, shape::PLATE + w.inward()));
        }
    }
    cap(w, r);
}

/// The edge of the roof, and the line of light some of them wear.
fn cap(w: &mut Wall, _r: &mut Rng) {
    if !w.last {
        return;
    }
    let k = w.ch() + 1;
    let trim = w.s.trim;
    match w.s.fam {
        LOFT_F => {
            w.band(k, 1, trim);
            for i in w.round() {
                w.corbel(i, k, 2, trim);
                w.out(i, k + 1, 1, st(trim, shape::SLAB));
            }
        }
        CURTAIN => {
            w.band(k, 1, trim);
            w.band(k + 1, 1, st(NEON_BAR_WHITE, shape::PLATE + w.inward()));
        }
        BOARDS => {
            w.band(k, 1, w.s.wall);
            w.band(k + 1, 1, w.s.wall);
        }
        TERRACE => {
            for i in w.round() {
                w.out(i, k, 1, st(FIN_WOOD, shape::SLAB_TOP));
                w.out(i, k, 2, st(trim, shape::SLAB_TOP));
            }
        }
        _ => w.band(k, 1, st(trim, shape::PANEL + w.inward())),
    }
}

/// Ground floor on the pavement: all glass, with a band over it for the name, or a lobby one can see into.
fn street(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (m, frame, trim) = (w.s.wall, w.s.frame, w.s.trim);
    let shop = w.trades();
    let grand = w.sh.front == Front::Grand;
    let blank = w.sh.front == Front::Blank && w.sh.sealed;
    let two = l >= 8 && !blank;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    if !blank {
        for i in 1..l - 1 {
            let post = i % 5 == mid % 5 && (i < a - 1 || i > b + 1);
            for k in 1..=ch {
                w.set(i, k, if post { frame } else if k <= 3 || (grand || !shop) && k <= ch { if shop { GLASS_SHOP } else { GLASS } } else { m });
            }
        }
    } else {
        w.doorway((a, b), m, 2);
    }
    // the canopy
    let up = if grand { ch.min(4) } else { 3 };
    if grand || !shop {
        for i in a - 2..=b + 2 {
            for far in 1..=3 {
                w.out(i, up + 1, far, st(trim, shape::SLAB_TOP));
            }
            w.out(i, up + 1, 4, st(NEON_BAR_WHITE, shape::PLATE + w.inward()));
        }
        if grand {
            for i in [a - 2, b + 2] {
                for k in -w.y..=up {
                    w.over(i, k, 3, st(STEEL, shape::POST));
                }
            }
        }
    }
    for i in [a - 1, b + 1] {
        for k in 1..=ch {
            w.set(i, k, frame);
        }
    }
    for i in a..=b {
        for k in 3..=ch {
            w.set(i, k, if k == 3 { GLASS } else { m });
        }
    }
    let d = w.s.door;
    w.door(b, two, d, r);
    if shop {
        let c = [CLAD_RED, CLAD_BLUE, CLAD_BLACK, SIDING_GREEN, SIDING_YELLOW, FIN_WOOD, CLAD_WHITE][r.below(7)];
        let k = 4.min(ch);
        for i in 0..l {
            w.over(i, k, 1, c);
            if ch >= 5 {
                w.over(i, k + 1, 1, st(c, shape::SLAB));
            }
            w.over(i, k, 2, st(if (i - mid).abs() <= 3 { NEON_BAR_WHITE } else { c }, shape::PLATE + w.inward()));
        }
        w.sign(mid, k, 2);
        if w.s.tier <= 1 && l >= 9 {
            // one unit has been shut for a while
            let side = if r.chance(0.5) { 1..=mid - 3 } else { mid + 3..=l - 2 };
            for i in side {
                for kk in 1..=3 {
                    w.set(i, kk, ROLLER_TAGGED);
                }
            }
        } else {
            let m = w.s.awning;
            if r.chance(0.4) {
                w.awning((1, a - 2), 3, 2, m);
                w.awning((b + 2, l - 2), 3, 2, m);
            }
        }
    } else {
        w.sign(mid, up + 1, 4);
        if w.sh.board {
            for i in mid - 2..=mid + 2 {
                w.over(i, up + 2, 2, st(CLAD_BLACK, shape::PLATE + w.inward()));
            }
        }
    }
    let lamp = w.s.lamp;
    w.lamp(a - 1, 3);
    w.lamp(b + 1, 3);
    let _ = lamp;
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let Some(g) = sh.wings.iter().max_by_key(|g| (g.to, g.size().0 * g.size().1)) else { return };
    if !matches!(g.roof, Roof::Flat) || sh.sealed && s.tier == 0 {
        return;
    }
    let y = sh.ys[g.to as usize] + 1;
    let (gw, gd) = g.size();
    let (cx, cz) = ((g.x0 + g.x1) / 2, (g.z0 + g.z1) / 2);
    let clear = |c: &Canvas, x0: i32, z0: i32, x1: i32, z1: i32| (z0..=z1).all(|z| (x0..=x1).all(|x| c.get(x, y, z) == KEEP && g.covers(x, z)));
    let tall = sh.storeys() >= 10;
    if tall && gw >= 13 && gd >= 13 && clear(c, cx - 5, cz - 5, cx + 5, cz + 5) {
        // somewhere for the owner to land
        for z in cz - 5..=cz + 5 {
            for x in cx - 5..=cx + 5 {
                let d = ((x - cx) as f32).hypot((z - cz) as f32);
                if d < 5.4 {
                    c.put(x, y, z, st(CONCRETE_DARK, shape::STAIR + S as u16));
                    c.put(x, y, z, if d > 4.4 { SIDING_YELLOW } else { ASPHALT });
                }
            }
        }
        for a in -2..=2i32 {
            c.put(cx - 2, y, cz + a, CLAD_WHITE);
            c.put(cx + 2, y, cz + a, CLAD_WHITE);
            c.put(cx + a, y, cz, CLAD_WHITE);
        }
        for (a, b) in [(-5, -5), (5, -5), (-5, 5), (5, 5)] {
            c.put(cx + a, y, cz + b, st(LED_BLUE, shape::SLAB));
        }
    } else if s.tier >= 2 && gw >= 8 && gd >= 8 {
        // somebody grows tomatoes up here, and the sun pays for the lift
        let green = s.fam == TERRACE || r.chance(0.45);
        for z in g.z0 + 2..=g.z1 - 2 {
            for x in g.x0 + 2..=g.x1 - 2 {
                if c.get(x, y, z) != KEEP || !g.covers(x, z) || sh.mask(g.to, x, z) {
                    continue;
                }
                let half = (x - g.x0) * 2 < gw;
                if half && green {
                    c.put(x, y, z, st(ROOF_SEDUM, shape::SLAB));
                    if (x * 7 + z * 3) % 11 == 0 {
                        c.put(x, y, z, HEDGE);
                    }
                } else if !half && (z - g.z0) % 3 == 0 {
                    c.put(x, y, z, st(SOLAR, shape::STAIR + N as u16));
                }
            }
        }
    }
    if tall {
        // the mast, and the light that keeps aeroplanes off it
        let (x, z) = (g.x1 - 2, g.z1 - 2);
        let h = 6 + sh.storeys() / 3;
        for k in 0..h {
            c.put(x, y + k, z, st(STEEL_DARK, if k < h / 2 { shape::POST } else { shape::THIN }));
        }
        c.put(x, y + h, z, st(NEON_RED, shape::THIN));
    }
    if let Some(t) = letters::word(arch).filter(|t| s.tier >= 1 && letters::wide(t) <= gw && !sh.mask(g.to, cx, g.z0)) {
        let m = [LED_WHITE, LED_WHITE, NEON_RED, LED_BLUE][r.below(4)];
        letters::write(c, t, cx, y + 3, g.z0, N, m, Some((3, st(STEEL_DARK, shape::THIN))));
    }
}
