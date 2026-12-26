//! Kurogane: a bar on every floor and a sign for each of them, balconies hung with washing, capsules,
//! screens the size of houses, and under it all the tin and tarpaulin that holds it up.

use super::*;

pub const FAMILIES: &[&str] = &["tenants", "machinery", "capsules", "black glass", "tiled flats", "tin"];
pub const TENANTS: u8 = 0;
pub const MACHINERY: u8 = 1;
pub const CAPSULES: u8 = 2;
pub const BLACK_GLASS: u8 = 3;
pub const FLATS: u8 = 4;
pub const TIN: u8 = 5;

const GLYPHS: [Id; 9] = [GLYPH_PINK, GLYPH_CYAN, GLYPH_AMBER, GLYPH_RED, GLYPH_GREEN, GLYPH_PAPER, GLYPH_PINK2, GLYPH_CYAN2, GLYPH_AMBER2];
const ADS: [Id; 6] = [AD_BOWL, AD_EYE, AD_CAN, AD_CARP, AD_LOTUS, AD_CROSS];
const BARS_LIT: [Id; 5] = [NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_VIOLET, NEON_BAR_AMBER, NEON_BAR_GREEN];

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[TIN, TIN, MACHINERY],
        1 => &[TENANTS, FLATS, MACHINERY, TIN],
        2 => &[TENANTS, TENANTS, FLATS, CAPSULES, MACHINERY],
        3 => &[BLACK_GLASS, CAPSULES, TENANTS, BLACK_GLASS],
        _ => &[BLACK_GLASS, BLACK_GLASS, CAPSULES],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.shutter = AIR;
    // the trim is a line of light where they can pay for one
    s.trim = if s.tier >= 2 { pick(&BARS_LIT) } else { pick(&[STEEL_DARK, PIPES, CONCRETE_DARK]) };
    match s.fam {
        TENANTS => {
            let w = pick(&[CONCRETE_DARK, CLAD_BLACK, GLAZED_WHITE, CONCRETE_PANEL, DARK_BRICK]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = CONCRETE_DARK;
            s.frame = STEEL_DARK;
            s.glass = pick(&[GLASS_DARK, GLASS_AMBER, GLASS_CURTAINED]);
        }
        MACHINERY => {
            let w = if s.tier == 0 { GREEBLE_RUST } else { pick(&[GREEBLE_DARK, GREEBLE_LIGHT, GREEBLE_DARK]) };
            (s.upper, s.gable) = (w, w);
            s.wall = pick(&[CONCRETE_DARK, STEEL_DARK]);
            s.base = CONCRETE_DARK;
            s.frame = pick(&[STEEL_DARK, HAZARD]);
            s.glass = GLASS_AMBER;
        }
        CAPSULES => {
            s.wall = pick(&[CONCRETE_DARK, BOARD_CONCRETE]);
            s.upper = pick(&[CLAD_WHITE, GREEBLE_LIGHT, CLAD_BLACK]);
            s.gable = s.upper;
            s.base = CONCRETE_DARK;
            s.frame = STEEL;
            s.glass = pick(&[GLASS_FROST, GLASS_AMBER]);
        }
        BLACK_GLASS => {
            s.wall = pick(&[BLACK_MARBLE, CLAD_BLACK]);
            (s.upper, s.gable) = (GLASS_DARK, CLAD_BLACK);
            s.base = BLACK_MARBLE;
            s.frame = STEEL_DARK;
            s.glass = GLASS_DARK;
        }
        FLATS => {
            let w = pick(&[GLAZED_WHITE, WHITE_BRICK, CONCRETE_PANEL, YELLOW_BRICK]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = pick(&[CONCRETE_DARK, SIDING_BLUE]);
            s.frame = CONCRETE;
            s.glass = pick(&[GLASS_CURTAINED, GLASS_DRAPE]);
        }
        _ => {
            s.wall = pick(&[CORRUGATED, CORRUGATED_RUST, RUST_PLATE]);
            s.upper = pick(&[CORRUGATED_RUST, SIDING_PEELING, CORRUGATED, RUST_PLATE]);
            s.gable = CORRUGATED;
            s.base = CONCRETE_DARK;
            s.frame = RUST_HEAVY;
            s.glass = pick(&[GLASS_AMBER, GLASS_FROST]);
        }
    }
    s.sign = pick(&GLYPHS);
    s.fence = st(BARS, shape::PANE);
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (base, trim, frame) = (w.s.base, w.s.trim, w.s.frame);
    let lit = fast()[trim as usize].flags & f::GLOW != 0;
    if f == 0 {
        for i in 0..l {
            w.set(i, 1, base);
        }
        if w.front {
            street(w, r);
            return cap(w, r);
        }
    }
    let side = w.q.dir != N;
    if side || w.sh.sealed {
        services(w, r);
    }
    if w.sh.sealed {
        return cap(w, r);
    }
    let g = w.s.glass;
    match w.s.fam {
        TENANTS if !side && f > 0 => {
            // whoever has this floor has the board under its window, and the light over it
            let c = GLYPHS[(f as usize * 5 + l as usize + w.s.sign as usize) % GLYPHS.len()];
            let pane = [GLASS_AMBER, g, GLASS_DARK, GLASS_CURTAINED][(f as usize + l as usize) % 4];
            for i in 1..l - 1 {
                w.set(i, 1, frame);
                for k in 2..=ch {
                    w.set(i, k, if i % 4 == 0 && l > 6 { frame } else { pane });
                }
                w.panel(i, 0, CLAD_BLACK);
                if (2..l - 2).contains(&i) {
                    w.over(i, 1, 1, st(c, shape::PANEL + w.inward()));
                }
            }
            if lit {
                w.band(ch + 1, 1, st(trim, shape::PLATE + w.inward()));
            }
        }
        FLATS if !side && f > 0 && l >= 5 => {
            // a balcony the width of the building, and everybody's things on it
            for i in 1..l - 1 {
                for k in 1..=ch.min(3) {
                    w.set(i, k, if i % 4 == 0 { w.s.upper } else { g });
                }
            }
            for i in 0..l {
                for far in 1..=2 {
                    w.over(i, 0, far, st(frame, shape::SLAB_TOP));
                    for k in 1..=2 {
                        w.over(i, k, far, AIR);
                    }
                }
                w.over(i, 1, 2, if i % 4 == 0 || r.chance(0.55) { st(GLAZED_WHITE, shape::PANEL + w.inward()) } else { st(BARS, shape::PANE) });
                if i % 4 == 0 {
                    for k in 1..=ch {
                        w.over(i, k, 1, st(w.s.upper, if w.q.dir % 2 == 0 { shape::PLATE + E as u16 } else { shape::PLATE + S as u16 }));
                    }
                } else if r.chance(0.22) {
                    w.over(i, 1, 1, AC_UNIT);
                } else if r.chance(0.18) {
                    // washing
                    w.over(i, 2, 2, st([SAILCLOTH, AWNING_INDIGO, AWNING_RED, GINGHAM][r.below(4)], shape::PLATE + w.inward()));
                }
            }
            let (x, y, z) = w.spot(1 + (l > 6) as i32, 1, 0);
            w.c.put(x, y, z, st(DOOR_GLASS, w.q.dir as u16));
            w.c.put(x, y + 1, z, st(DOOR_GLASS, w.q.dir as u16 | 8));
        }
        CAPSULES => {
            // one person to a box, one round eye to a person
            let b = w.bays(3, 1);
            for q in &b {
                for i in q.0..=q.1 {
                    for k in 1..=ch.min(3) {
                        let mid = i == q.0 + 1 && k == 2;
                        w.over(i, k, 1, if mid { g } else { w.s.upper });
                        if mid {
                            w.set(i, k, AIR);
                        }
                    }
                    w.over(i, 0, 1, st(CONCRETE_DARK, shape::SLAB_TOP));
                }
                if r.chance(0.3) {
                    w.over(q.1, 4.min(ch), 1, st(AC_UNIT, shape::SLAB));
                }
                if lit && r.chance(0.35) {
                    for k in 1..=3 {
                        w.over(q.1 + 1, k, 1, st(trim, shape::PLATE + w.inward()));
                    }
                }
            }
        }
        BLACK_GLASS => {
            for i in 0..l {
                for k in 1..=ch {
                    w.set(i, k, if f == 0 { w.s.wall } else { g });
                }
                if f == 0 && i > 0 && i < l - 1 && i % 3 != 0 {
                    for k in 2..=ch {
                        w.set(i, k, g);
                    }
                }
                if i % 5 == 0 || i == l - 1 {
                    for k in 0..=ch {
                        w.panel(i, k, frame);
                    }
                }
            }
            if lit && (f % 3 == 0 || w.last) {
                w.band(0, 1, st(trim, shape::PLATE + w.inward()));
            }
            // a screen three floors high says something nobody asked
            if !side && f > 0 && f % 5 == 2 && l >= 9 {
                let ad = ADS[r.below(ADS.len())];
                for i in l / 2 - 2..=l / 2 + 2 {
                    for k in 1..=ch {
                        w.over(i, k, 1, ad);
                    }
                }
            }
        }
        MACHINERY => {
            let b = w.bays(1, 3);
            for q in &b {
                w.glaze(*q, 2, 2, g);
                w.over(q.0, 3, 1, st(frame, shape::STAIR + w.inward()));
                w.over(q.0, 1, 1, st(frame, shape::SLAB_TOP));
            }
            for i in (0..l).step_by(4) {
                for k in 0..=ch {
                    w.panel(i, k, if k % 4 == 3 { HAZARD } else { PIPES });
                }
            }
        }
        _ => {
            let b = w.bays(if w.s.fam == TIN { 1 } else { 2 }, 2);
            for q in &b {
                w.glaze(*q, 2, ch.min(3), g);
                match r.below(4) {
                    0 => w.panel(q.1 + 1, 1, AC_UNIT),
                    1 if w.s.fam == TIN => {
                        for i in q.0 - 1..=q.1 + 1 {
                            w.out(i, 3.min(ch), 1, st([SAILCLOTH, CORRUGATED_RUST, AWNING_INDIGO][r.below(3)], shape::STAIR + w.inward()));
                        }
                    }
                    _ => {
                        for i in q.0..=q.1 {
                            w.out(i, 1, 1, st(frame, shape::SLAB_TOP));
                        }
                    }
                }
            }
            if w.s.fam == TIN {
                for i in 0..l {
                    for k in 1..=ch {
                        if r.chance(0.10) {
                            w.plate(i, k, [CORRUGATED, RUST_PLATE, SIDING_PEELING, GREY_WOOD][r.below(4)]);
                        }
                    }
                }
            }
        }
    }
    cap(w, r);
}

/// What runs up a wall nobody was meant to look at.
fn services(w: &mut Wall, r: &mut Rng) {
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    if l < 5 {
        return;
    }
    let a = 1 + (l as usize * 7 + w.q.dir * 3) as i32 % (l - 2);
    for k in 0..=ch {
        w.panel(a, k, CABLES);
        if (a + 2) < l {
            w.panel(a + 1, k, if (f * 5 + k) % 7 == 3 { VENT } else { PIPES });
        }
    }
    for i in (1..l - 1).step_by(3) {
        if (i - a).abs() > 2 && r.chance(0.5) {
            w.panel(i, 1, AC_UNIT);
        }
    }
}

fn cap(w: &mut Wall, _r: &mut Rng) {
    if !w.last {
        return;
    }
    let k = w.ch() + 1;
    let trim = w.s.trim;
    w.band(k, 1, st(w.s.frame, shape::PANEL + w.inward()));
    if fast()[trim as usize].flags & f::GLOW != 0 {
        w.band(k + 1, 1, st(trim, shape::PLATE + w.inward()));
    }
}

/// Shutters, a board of light, cloth at the door, and a menu one cannot read.
fn street(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (frame, m) = (w.s.frame, w.s.wall);
    let shop = w.trades();
    let blank = w.sh.sealed;
    let two = l >= 9 && w.sh.front == Front::Grand;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    for i in 1..l - 1 {
        for k in 1..=ch {
            w.set(i, k, if blank { m } else if (i - mid).abs() % 4 == 2 { frame } else if k <= 3 { if shop { GLASS_SHOP } else { w.s.glass } } else { m });
        }
    }
    for i in a - 1..=b + 1 {
        for k in 1..=ch {
            w.set(i, k, if (a..=b).contains(&i) { if k == 3 { frame } else { m } } else { frame });
        }
    }
    w.clear((a - 1, b + 1), 1, 2, 2);
    if shop && l >= 8 {
        // half of it is down already, or has not gone up yet
        let side = if r.chance(0.5) { 1..=mid - 3 } else { mid + 3..=l - 2 };
        let s = if w.s.tier <= 1 { ROLLER_TAGGED } else { ROLLER };
        if r.chance(0.35) {
            for i in side {
                for k in 1..=3 {
                    w.set(i, k, s);
                }
            }
        }
    }
    let d = [DOOR_GLASS, DOOR_STEEL, DOOR_SHOJI][if w.s.tier >= 3 { 0 } else { r.below(3) }];
    w.door(b, two, d, r);
    let k = 4.min(ch.max(4));
    let c = GLYPHS[(w.s.sign as usize + l as usize) % GLYPHS.len()];
    if shop || w.sh.board || w.sh.front == Front::Grand {
        for i in 0..l {
            w.over(i, k, 1, CLAD_BLACK);
            w.over(i, k, 2, st(if (i - mid).abs() <= 1 + l / 4 { c } else { CLAD_BLACK }, shape::PLATE + w.inward()));
        }
        w.sign(mid, k, 3);
        if shop {
            // cloth over the door, lanterns either side of it
            for i in a..=b {
                w.over(i, 3, 1, st(AWNING_INDIGO, shape::PLATE + w.inward()));
            }
            for i in [a - 1, b + 1] {
                w.over(i, 3, 1, st(PAPER_LANTERN, 1));
            }
        }
        if fast()[w.s.trim as usize].flags & f::GLOW != 0 {
            for i in 0..l {
                w.over(i, k + 1, 1, st(w.s.trim, shape::CARPET));
            }
        }
    } else {
        w.lamp(b + 1, 3);
        w.over(b, 3, 1, st(frame, shape::STAIR + w.inward()));
        w.sign(mid, 4, 1);
    }
    if w.s.fam == TENANTS && l >= 7 {
        // the board at the foot of the stairs lists everybody upstairs
        for k in 1..=3 {
            w.over(l - 1, k, 1, st(GLYPHS[(k as usize * 4 + l as usize) % 9], shape::PLATE + w.inward()));
        }
    }
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let Some(g) = sh.wings.iter().max_by_key(|g| (g.to, g.size().0)) else { return };
    let (gw, gd) = g.size();
    let y = sh.ys[g.to as usize] + 1;
    let n = sh.storeys();
    // a blade of signs climbs the corner that looks down the street
    if s.tier >= 1 && n >= 3 && s.fam != FLATS && !matches!(ARCHES[arch as usize].cat, Cat::Farm | Cat::Craft) {
        let low = sh.ys[1] + 2;
        let x = if sh.attached[E] { g.x0 } else { g.x1 };
        let z = g.z0 - 1;
        let word = letters::word(arch).filter(|t| y - low >= t.len() as i32 * 6 + 1);
        if let (Some(t), true) = (word, gw >= 7) {
            let m = [NEON_PINK, NEON_CYAN, NEON_YELLOW, NEON_RED][r.below(4)];
            let mx = if sh.attached[E] { x + 1 } else { x - 1 };
            letters::climb(c, t, mx, y - 2, z, N, st(m, 0), CLAD_BLACK);
        } else {
            let mut k = low;
            let mut j = r.below(9);
            while k + 2 < y + 2 {
                for q in 0..2 {
                    for far in 0..2 {
                        if matches!(c.get(x, k + q, z - far), KEEP | AIR) {
                            c.put(x, k + q, z - far, GLYPHS[j % 9]);
                        }
                    }
                }
                j += 4;
                k += 3;
            }
        }
    }
    if !matches!(g.roof, Roof::Flat) {
        return;
    }
    // a hoarding on the roof, lit from below, held up by whatever was lying about
    if gw >= 8 && s.tier >= 1 && r.chance(0.7) && !sh.mask(g.to, (g.x0 + g.x1) / 2, g.z0) {
        let ad = ADS[r.below(6)];
        let h = r.int(3, 5);
        for x in g.x0 + 1..=g.x1 - 1 {
            for k in 0..h {
                c.put(x, y + 3 + k, g.z0 + 1, ad);
                c.put(x, y + 3 + k, g.z0 + 2, st(STEEL_DARK, shape::PLATE + N as u16));
            }
            if x % 3 == 0 {
                for k in 0..3 {
                    c.put(x, y + k, g.z0 + 1, st(STEEL_DARK, shape::POST));
                }
                c.put(x, y, g.z0 + 2, st(STEEL_DARK, shape::STAIR + N as u16));
            }
        }
    }
    // somebody lives up here
    if s.tier <= 2 && gw >= 8 && gd >= 9 && r.chance(0.6) {
        let (x, z) = (g.x0 + 2, g.z1 - 5);
        if (0..4).all(|b| (0..4).all(|a| c.get(x + a, y, z + b) == KEEP)) {
            let m = [CORRUGATED, CORRUGATED_RUST, GREY_WOOD][r.below(3)];
            for b in 0..4 {
                for a in 0..4 {
                    let edge = a == 0 || b == 0 || a == 3 || b == 3;
                    for k in 0..3 {
                        c.put(x + a, y + k, z + b, if edge { if k == 1 && a == 2 && b == 0 { GLASS_AMBER } else { m } } else { AIR });
                    }
                    c.put(x + a, y + 3, z + b, st(CORRUGATED_RUST, shape::SLAB));
                }
            }
            c.put(x + 3, y, z + 1, st(DOOR_STEEL, E as u16));
            c.put(x + 3, y + 1, z + 1, st(DOOR_STEEL, E as u16 | 8));
            c.put(x + 1, y + 4, z + 1, st(STEEL_DARK, shape::THIN));
            c.put(x + 1, y + 5, z + 1, st(STEEL_DARK, shape::THIN));
        }
    }
    for _ in 0..gw / 5 {
        let (x, z) = (r.int(g.x0 + 1, g.x1 - 1), r.int(g.z0 + 3, (g.z1 - 1).max(g.z0 + 3)));
        if c.get(x, y, z) == KEEP && g.covers(x, z) && !sh.mask(g.to, x, z) {
            c.put(x, y, z, AC_UNIT);
        }
    }
}
