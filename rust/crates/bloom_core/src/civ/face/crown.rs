//! The Crownlands: boulevards of pale stone under zinc, merchants' gables in every colour of plaster, red
//! brick laced with stone, arcades one can walk under in the rain, green tile and iron, and behind all of
//! it the old town, still leaning.

use super::*;

pub const FAMILIES: &[&str] = &["boulevard", "merchants' row", "brick and stone", "arcade", "tile and iron", "old town"];
pub const BOULEVARD: u8 = 0;
pub const MERCHANT: u8 = 1;
pub const BRICK: u8 = 2;
pub const ARCADE_F: u8 = 3;
pub const TILED: u8 = 4;
pub const OLD_TOWN: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[OLD_TOWN, OLD_TOWN, MERCHANT],
        1 => &[OLD_TOWN, MERCHANT, MERCHANT, BRICK],
        2 => &[MERCHANT, MERCHANT, BRICK, BOULEVARD, ARCADE_F, TILED],
        3 => &[BOULEVARD, BOULEVARD, BRICK, ARCADE_F, TILED, MERCHANT],
        _ => &[BOULEVARD, BOULEVARD, ARCADE_F, TILED, BRICK],
    };
    let any = ok[r.below(ok.len())];
    // a quarter has its taste, as far as the purse allows
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.cornice = false;
    s.edge = Edge::None;
    s.shutter = AIR;
    match s.fam {
        BOULEVARD | ARCADE_F => {
            (s.wall, s.base) = match pick(&[0, 0, 1, 2, 3]) { 0 => (ASHLAR, RUSTIC), 1 => (ASHLAR_WHITE, RUSTIC), 2 => (TRAVERTINE, RUSTIC), _ => (ASHLAR_ROSE, RUSTIC) };
            s.upper = s.wall;
            s.gable = s.wall;
            s.frame = s.wall;
            s.trim = if s.wall == ASHLAR_WHITE { ASHLAR } else { ASHLAR_WHITE };
            s.roof = pick(&[ROOF_ZINC, ROOF_SLATE, ROOF_ZINC, ROOF_ASH]);
            s.roofs = [Roof::Mansard; 3];
            s.eave = 0;
            s.glass = GLASS_DRAPE;
            s.floor = pick(&[HERRING_OAK, PARQUET, HERRING_DARK]);
            s.floor_up = COFFER_WHITE;
        }
        MERCHANT => {
            let w = if s.tier == 0 { pick(&[PLASTER_CREAM, PLASTER_YELLOW]) } else { pick(&[PLASTER_YELLOW, PLASTER_PINK, PLASTER_BLUE, PLASTER_CREAM, PLASTER_WHITE, PLASTER_GREEN, PLASTER_TEAL, PLASTER_RED]) };
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = pick(&[ASHLAR_GREY, STONE_BRICK, RED_BRICK]);
            s.trim = ASHLAR_WHITE;
            s.frame = ASHLAR_WHITE;
            s.roof = pick(&[ROOF_BARREL, ROOF_RED, ROOF_SCALE_RED, ROOF_BARREL_OLD]);
            s.roofs = [Roof::Gable; 3];
            s.eave = 1;
            s.shutter = pick(&[SHUTTER_GREEN, SHUTTER_BLUE, SHUTTER_WHITE, AIR, SHUTTER_RED]);
            s.glass = pick(&[GLASS_CURTAINED, WINDOW]);
        }
        BRICK => {
            let w = pick(&[RED_BRICK, BRICK_DIAPER, BRICK_BANDED, RED_BRICK, BROWN_BRICK]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = pick(&[RUSTIC, ASHLAR_GREY]);
            s.trim = pick(&[ASHLAR, ASHLAR_WHITE]);
            s.frame = s.trim;
            s.roof = pick(&[ROOF_SLATE, ROOF_SCALE, ROOF_SLATE]);
            s.roofs = [Roof::Mansard, Roof::Hip, Roof::Mansard];
            s.eave = 0;
            s.glass = pick(&[GLASS_CURTAINED, WINDOW, GLASS_DRAPE]);
        }
        TILED => {
            s.base = pick(&[GLAZED_GREEN, GLAZED_OXBLOOD, GLAZED_LAPIS]);
            s.wall = pick(&[GLAZED_WHITE, BRICK_IVORY, ASHLAR_WHITE]);
            s.upper = s.wall;
            s.gable = s.wall;
            s.trim = s.base;
            s.frame = s.base;
            s.roof = pick(&[ROOF_PATINA, ROOF_COPPER, ROOF_HARLEQUIN]);
            s.roofs = [Roof::Mansard; 3];
            s.eave = 0;
            s.glass = GLASS_CURTAINED;
            s.floor = pick(&[TILE_AZUL, TILE_CEMENT, TILE_OCTAGON]);
        }
        _ => {
            s.base = pick(&[FIELD_STONE, COBBLE, STONE_BRICK]);
            s.wall = if s.tier == 0 { CRACKED_BRICK } else { pick(&[PLASTER_CREAM, FIELD_STONE, FRAME_BRICK]) };
            s.upper = pick(&[FRAME, FRAME_CROSS, FRAME_DIAG, FRAME_CURVED, FRAME_BRICK]);
            s.gable = s.upper;
            s.frame = BEAM;
            s.trim = DARK_OAK;
            s.roof = pick(&[ROOF_BARREL_OLD, ROOF_RUST, ROOF_MOSS, ROOF_BARREL_OLD]);
            s.roofs = [Roof::Gable, Roof::Steep, Roof::Gable];
            s.eave = 1;
            s.edge = Edge::Log;
            s.glass = LATTICE;
            s.shutter = pick(&[AIR, DARK_OAK, SHUTTER_GREEN]);
            s.vines = 0.14;
        }
    }
    if s.tier >= 2 {
        s.inner = pick(&[DAMASK_RED, DAMASK_GREEN, DAMASK_BLUE, DAMASK_GOLD, PAPER_STRIPE, PANEL_WHITE]);
    }
    s.fence = if s.tier >= 2 { st(WROUGHT, shape::PANE) } else { s.fence };
    s.awning = pick(&[AWNING_RED, AWNING_GREEN, AWNING_OCHRE]);
}

fn rail() -> State {
    st(WROUGHT, shape::PANE)
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    match w.s.fam {
        BOULEVARD | ARCADE_F => stone(w, r),
        TILED => tiled(w, r),
        BRICK => brick(w, r),
        MERCHANT => merchant(w, r),
        _ => old(w, r),
    }
}

/// A skin of masonry one block in front of the wall, open where the windows are.
fn skin(w: &mut Wall, b: &[(i32, i32)], sill: i32, head: i32, m: impl Fn(i32, i32) -> State) {
    let ch = w.ch();
    let inside = |i: i32| b.iter().any(|q| i >= q.0 && i <= q.1);
    let foot = if w.q.f == 0 { -w.y } else { 0 };
    for i in w.round() {
        for k in foot..=ch {
            if !(inside(i) && k >= sill && k <= head) {
                let v = m(i, k);
                w.out(i, k, 1, v);
            }
        }
    }
}

/// The great cornice that closes a stone front at the top, and the balustrade on it.
fn cornice(w: &mut Wall, dentil: Id, m: Id, balus: Option<Id>) {
    let k = w.ch() + 1;
    for i in w.round() {
        w.out(i, k, 1, dentil);
        w.corbel(i, k, 2, m);
        w.out(i, k + 1, 1, st(m, shape::SLAB));
        w.out(i, k + 1, 2, st(m, shape::SLAB));
        if let Some(b) = balus {
            if i.rem_euclid(5) == 2 {
                w.over(i, k + 1, 1, m);
            } else {
                w.over(i, k + 1, 1, b);
            }
        }
    }
    for i in [-1, w.len()] {
        // the turned corner of the overhang
        if w.round().contains(&i) {
            let j = if i < 0 { -2 } else { i + 1 };
            w.out(j, k, 2, st(m, shape::SLAB_TOP));
            w.out(j, k + 1, 2, st(m, shape::SLAB));
        }
    }
}

fn stone(w: &mut Wall, r: &mut Rng) {
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    if l < 4 {
        return thin(w);
    }
    let (m, base, trim) = (w.s.wall, w.s.base, w.s.trim);
    let street = w.q.dir == N;
    let rich = w.s.tier >= 3;
    let two = if l >= 10 || l % 2 == 0 { 2 } else { 1 };
    let mut b = w.bays(two, 2);
    if w.sh.sealed {
        b.clear();
    }
    if f == 0 {
        if w.front && w.trades() {
            shopfront(w, base, r);
        } else {
            let g = w.s.glass;
            let head = ch;
            skin(w, &b, 2, head, |i, k| if k <= 0 && i % 2 == 0 { base } else { base });
            for q in &b {
                w.glaze(*q, 2, head, g);
                w.arch(*q, head, base);
                w.out(q.0, 1, 2, AIR);
                for i in q.0..=q.1 {
                    w.out(i, 1, 2, st(trim, shape::SLAB_TOP));
                }
            }
            if w.front {
                portal(w, r);
            }
        }
    } else {
        let head = ch.min(if ch >= 4 { 4 } else { 3 });
        let g = w.s.glass;
        skin(w, &b, 1, head, |_, k| if k == 0 { trim } else { m });
        for q in &b {
            w.glaze(*q, 1, head, g);
            for i in q.0..=q.1 {
                w.out(i, 1, 1, rail());
            }
            // a flat arch over it, or a small gable
            if street && rich && head < ch + 1 && f % 2 == 1 && q.1 > q.0 {
                w.out(q.0 - 1, head + 1, 2, st(trim, shape::STAIR + w.along(true)));
                w.out(q.1 + 1, head + 1, 2, st(trim, shape::STAIR + w.along(false)));
                for i in q.0..=q.1 {
                    w.out(i, head + 1, 2, st(trim, shape::SLAB));
                }
            } else {
                for i in q.0 - 1..=q.1 + 1 {
                    w.out(i, head + 1, 2, st(trim, shape::SLAB_TOP));
                }
            }
        }
        // the order: half columns from the first floor to the cornice
        if street && w.s.tier >= 2 {
            let mut edge: Vec<i32> = vec![];
            let mut p = 0;
            for q in b.iter().chain([&(l, l)]) {
                edge.push((p + q.0 - 1).div_euclid(2));
                p = q.1 + 1;
            }
            for i in edge {
                if (0..l).contains(&i) {
                    for k in 0..=ch {
                        let v = if w.last && k == ch { CAPITAL } else if f == 1 && k == 0 { trim } else { COLUMN };
                        w.over(i, k, 2, st(v, shape::PANEL + w.inward()));
                    }
                }
            }
        }
        // the good floor has a balcony from end to end, and so has the one under the roof
        if street && w.s.tier >= 2 && (f == 1 || w.last && f >= 3) && l >= 7 {
            for i in 0..l {
                w.over(i, 0, 2, st(trim, shape::SLAB_TOP));
                w.over(i, 1, 2, rail());
                if i % 4 == 1 {
                    w.corbel(i, -1, 2, trim);
                }
            }
        }
    }
    if w.last {
        let bal = if matches!(w.s.roofs[0], Roof::Mansard) && rich { Some(BALUSTER) } else { None };
        cornice(w, if m == ASHLAR_WHITE { DENTIL_WHITE } else { DENTIL }, m, bal);
    } else if f == 0 {
        for i in w.round() {
            w.out(i, ch + 1, 1, FRIEZE);
            w.out(i, ch + 1, 2, st(trim, shape::SLAB_TOP));
        }
    }
}

/// A side of a round tower, or a corner: one tall light if there is room for it, and the bands carried round.
fn thin(w: &mut Wall) {
    let (m, ch, f) = (if w.q.f == 0 { w.s.base } else { w.s.upper }, w.ch(), w.q.f);
    let b: Vec<(i32, i32)> = if w.len() == 3 && !w.sh.sealed { vec![(1, 1)] } else { vec![] };
    let lo = if f == 0 { 2 } else { 1 };
    skin(w, &b, lo, ch.min(4), |_, _| m);
    let g = w.s.glass;
    for q in &b {
        w.glaze(*q, lo, ch.min(4), g);
        if f > 0 {
            w.out(q.0, 1, 1, rail());
        }
    }
    if w.last {
        cornice(w, DENTIL, m, None);
    } else {
        for i in w.round() {
            w.out(i, ch + 1, 1, m);
        }
    }
}

/// A street door worth the name: columns, an arch over it, lamps.
fn portal(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let two = l >= 9;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    let (base, trim) = (w.s.base, w.s.trim);
    let grand = w.sh.front == Front::Grand;
    let tall = ch.min(4);
    for i in a - 1..=b + 1 {
        for k in 1..=ch {
            w.set(i, k, if (a..=b).contains(&i) && k <= 2 { AIR } else if (a..=b).contains(&i) && k <= tall { w.s.glass } else { base });
        }
    }
    w.clear((a - 1, b + 1), 1, ch, 2);
    for i in [a - 1, b + 1] {
        for k in 1..=ch {
            w.out(i, k, 1, base);
        }
    }
    for i in a..=b {
        for k in tall..=ch {
            if k > tall || tall < 4 {
                w.out(i, k, 1, base);
            }
        }
    }
    if tall >= 4 {
        w.arch((a, b), tall, trim);
    }
    if grand || w.s.tier >= 3 {
        for i in [a - 2, b + 2] {
            for k in -w.y..=ch {
                w.over(i, k, 2, if k == ch { CAPITAL } else if k <= 0 { base } else { COLUMN });
            }
        }
        for i in a - 2..=b + 2 {
            w.over(i, ch + 1, 1, trim);
            w.over(i, ch + 1, 2, if grand { FRIEZE } else { trim });
            w.over(i, ch + 1, 3, st(trim, shape::STAIR_TOP + w.inward()));
        }
        if grand {
            // a pediment, with somebody important in it
            let half = (b - a + 5) / 2;
            for i in a - 2..=b + 2 {
                let up = half - ((2 * i - a - b).abs() + 1) / 2;
                for k in 0..=up {
                    w.over(i, ch + 2 + k, 2, if k == up { st(trim, if (2 * i - a - b).abs() <= 1 { shape::SLAB } else { shape::STAIR + w.along(2 * i < a + b) }) } else if k == 0 && (2 * i - a - b).abs() <= 1 { MEDALLION } else { trim });
                }
            }
        }
    }
    for i in [a - 1, b + 1] {
        w.over(i, 3, if grand || w.s.tier >= 3 { 2 } else { 2 }, w.s.lamp);
    }
    let d = w.s.door;
    w.door(b, two, d, r);
    w.sign(b, ch, 3);
}

/// Wood and plate glass along the whole front, a board for the name, awnings, a door in the middle.
fn shopfront(w: &mut Wall, stone: Id, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let wood = [SIDING_GREEN, SIDING_BLACK, SIDING_RED, SIDING_BLUE, PANEL_DARK, SIDING_TEAL, GLAZED_GREEN][r.below(7)];
    let top = ch.max(4);
    let foot = -w.y;
    for i in w.round() {
        let end = i <= 0 || i >= l - 1;
        for k in foot..=ch {
            let v = if end { stone } else if k <= 0 { stone } else if k == top { continue } else { continue };
            w.out(i, k, 1, v);
        }
    }
    for i in 1..l - 1 {
        let post = (i - mid).abs() % 4 == 3 && i > 1 && i < l - 2;
        for k in 1..=ch {
            w.set(i, k, if post { wood } else if k <= 3 { GLASS_SHOP } else if k == 4 && ch >= 5 { WINDOW } else { wood });
        }
        // the stall-riser, and the posts that carry the board
        if (i - mid).abs() > 1 {
            w.panel(i, 1, wood);
        }
        if post {
            for k in 2..=3 {
                w.panel(i, k, wood);
            }
        }
        w.panel(i, top, wood);
        if top + 1 <= w.top - w.y {
            w.out(i, top + 1, 1, st(w.s.trim, shape::SLAB));
        }
    }
    w.set(mid, 3, WINDOW);
    let d = [DOOR_PANE, DOOR_GREEN, DOOR_BLUE, DOOR_PANE][r.below(4)];
    w.door(mid, false, d, r);
    let m = w.s.awning;
    w.awning((1, mid - 2), 3, 2, m);
    w.awning((mid + 2, l - 2), 3, 2, m);
    for i in [mid - 1, mid + 1] {
        w.out(i, 3, 1, w.s.lamp);
    }
    w.sign(mid, top, 2);
}

fn brick(w: &mut Wall, r: &mut Rng) {
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    if l < 4 {
        return thin(w);
    }
    let (trim, base, m) = (w.s.trim, w.s.base, w.s.upper);
    let mut b = w.bays(if l >= 9 { 2 } else { 1 }, 2);
    if w.sh.sealed {
        b.clear();
    }
    let shop = f == 0 && w.front && w.trades();
    if shop {
        shopfront(w, base, r);
    } else {
        let g = w.s.glass;
        let head = ch.min(if f == 0 { 4 } else { 3 });
        let near = |i: i32| b.iter().any(|q| i == q.0 - 1 || i == q.1 + 1);
        // brick, laced with stone at the corners and round every opening
        let quoin = |i: i32, k: i32| (i <= 0 || i >= l - 1) && (k.rem_euclid(3) != 1 || i < 0 || i >= l);
        skin(w, &b, if f == 0 { 2 } else { 1 }, head, |i, k| if f == 0 && k <= 1 { base } else if quoin(i, k) || near(i) && k <= head && k % 2 == 1 || k == 0 { trim } else { m });
        for q in &b {
            w.glaze(*q, if f == 0 { 2 } else { 1 }, head, g);
            for i in q.0 - 1..=q.1 + 1 {
                w.over(i, head + 1, 1, trim);
            }
            for i in q.0..=q.1 {
                if f > 0 {
                    w.out(i, 1, 1, rail());
                }
                w.out(i, if f == 0 { 1 } else { 0 }, 2, st(trim, shape::SLAB_TOP));
            }
        }
        if w.front {
            portal(w, r);
        }
    }
    if w.last {
        cornice(w, DENTIL, trim, None);
    } else {
        for i in w.round() {
            w.out(i, ch + 1, 1, trim);
        }
    }
}

fn tiled(w: &mut Wall, r: &mut Rng) {
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    if l < 4 {
        return thin(w);
    }
    let (m, base) = (w.s.upper, w.s.base);
    let mut b = w.bays(if l >= 11 { 3 } else { 2 }, 1);
    if w.sh.sealed {
        b.clear();
    }
    if f == 0 {
        if w.front && w.trades() {
            shopfront(w, base, r);
        } else {
            let g = w.s.glass;
            skin(w, &b, 2, ch, |_, _| base);
            for q in &b {
                w.glaze(*q, 2, ch, g);
                w.arch(*q, ch, base);
            }
            if w.front {
                portal(w, r);
            }
        }
        for i in w.round() {
            w.out(i, ch + 1, 1, FRIEZE_GOLD);
        }
    } else {
        let head = ch;
        skin(w, &b, 1, head, |i, k| if k == 0 { base } else if (i + k) % 7 == 0 { base } else { m });
        let g = w.s.glass;
        for q in &b {
            w.glaze(*q, 1, head, g);
            w.arch(*q, head, m);
            // iron that remembers being a plant
            for i in q.0..=q.1 {
                w.out(i, 1, 1, rail());
            }
            if w.q.dir == N && f % 2 == 1 && q.1 > q.0 {
                for i in q.0 - 1..=q.1 + 1 {
                    w.over(i, 0, 2, st(base, shape::SLAB_TOP));
                    w.over(i, 1, 2, rail());
                }
                for i in q.0..=q.1 {
                    w.over(i, 1, 1, AIR);
                }
            }
        }
        if !w.last {
            return;
        }
        for i in w.round() {
            w.out(i, ch + 1, 1, FRIEZE_GOLD);
            w.corbel(i, ch + 1, 2, base);
            w.out(i, ch + 2, 1, st(base, shape::SLAB));
        }
    }
}

/// A tall narrow house in coloured plaster with everything round the windows in white.
fn merchant(w: &mut Wall, r: &mut Rng) {
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let (trim, base) = (w.s.trim, w.s.base);
    // white corners, block and block about
    for i in [0, l - 1] {
        for k in 1..=ch {
            if l > 3 {
                w.set(i, k, if k % 2 == 0 || f == 0 && k == 1 { trim } else { w.s.wall });
                if k % 2 == 0 {
                    w.plate(i, k, trim);
                }
            }
        }
    }
    if f == 0 {
        for i in 0..l {
            for k in -w.y..=1 {
                if k <= 0 { w.set(i, k, base) }
            }
            w.set(i, 1, base);
        }
        if w.front && w.trades() {
            return shopfront(w, base, r);
        }
    }
    let mut b = w.bays(if l >= 11 { 2 } else { 1 }, 2);
    if w.sh.sealed {
        b.clear();
    }
    let g = w.s.glass;
    let head = ch.min(3);
    let mid = l / 2;
    for q in b {
        if w.front && f == 0 && q.0 <= mid + 1 && q.1 >= mid - 1 {
            continue;
        }
        w.glaze(q, 1.max(if f == 0 { 2 } else { 1 }), head, g);
        let (lo, sh) = (if f == 0 { 2 } else { 1 }, w.s.shutter);
        for k in lo..=head {
            for i in [q.0 - 1, q.1 + 1] {
                w.plate(i, k, if sh != AIR { sh } else { trim });
            }
        }
        for i in q.0 - 1..=q.1 + 1 {
            w.out(i, head + 1, 1, st(trim, shape::SLAB));
        }
        for i in q.0..=q.1 {
            w.out(i, lo - 1, 1, st(trim, shape::SLAB_TOP));
            if f > 0 {
                w.out(i, lo, 1, rail());
            } else if r.chance(0.4) {
                w.over(i, lo - 1, 1, st(FLOWER_BOX, shape::SLAB_TOP));
            }
        }
    }
    for i in 0..l {
        w.out(i, ch + 1, 1, st(trim, if w.last { shape::STAIR_TOP + w.inward() } else { shape::SLAB_TOP }));
    }
    if w.front && f == 0 {
        // up a few steps, a painted door under a fanlight
        let d = [DOOR_GREEN, DOOR_BLUE, DOOR_RED, DOOR_BLACK, DOOR_WHITE][r.below(5)];
        for k in 1..=ch {
            for i in mid - 1..=mid + 1 {
                w.set(i, k, if i == mid { if k == 3 { w.s.glass } else { trim } } else { trim });
            }
        }
        for i in mid - 1..=mid + 1 {
            w.out(i, 4.min(ch), 1, st(trim, shape::STAIR + w.inward()));
        }
        w.door(mid, false, d, r);
        w.out(mid + 1, 2, 1, w.s.lamp);
        w.sign(mid, 4.min(ch) + 1, 1);
        if w.sh.board {
            for i in mid - 2..=mid + 2 {
                w.plate(i, 4.min(ch) + 1, DARK_OAK);
            }
        }
    }
}

/// Timber over stone, nothing quite square.
fn old(w: &mut Wall, r: &mut Rng) {
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let beam = w.s.frame;
    for i in [0, l - 1] {
        for k in 1..=ch {
            w.set(i, k, if f == 0 { w.s.base } else { beam });
        }
    }
    if f > 0 {
        // the ends of the joists show under every storey that leans out
        for i in (0..l).step_by(2) {
            let v = st(beam, if w.q.dir % 2 == 0 { shape::BEAM_Z } else { shape::BEAM_X });
            w.out(i, 0, 1, v);
        }
    }
    if f == 0 && w.front && w.trades() {
        return shopfront(w, w.s.base, r);
    }
    let mut b = w.bays(if l >= 8 { 2 } else { 1 }, 2);
    if w.sh.sealed {
        b.clear();
    }
    let g = w.s.glass;
    let mid = l / 2;
    for q in b {
        if w.front && f == 0 && q.0 <= mid + 1 && q.1 >= mid - 1 {
            continue;
        }
        w.glaze(q, 2, ch.min(3), g);
        let s = w.s.shutter;
        for k in 2..=ch.min(3) {
            if s != AIR {
                w.plate(q.0 - 1, k, s);
                w.plate(q.1 + 1, k, s);
            }
        }
        for i in q.0..=q.1 {
            w.out(i, 1, 1, if r.chance(0.35) { st(FLOWER_BOX, shape::SLAB_TOP) } else { st(beam, shape::SLAB_TOP) });
        }
    }
    if w.front && f == 0 {
        for k in 1..=ch {
            for i in mid - 1..=mid + 1 {
                w.set(i, k, if k <= 3 && i == mid { AIR } else { w.s.base });
            }
        }
        w.set(mid, 3, w.s.base);
        let d = w.s.door;
        w.door(mid, false, d, r);
        w.awning((mid - 1, mid + 1), 3, 1, w.s.roof);
        w.out(mid + 2, 2, 1, w.s.lamp);
        w.sign(mid, 4, 1);
        if w.sh.board {
            for i in mid - 2..=mid + 2 {
                w.plate(i, 4, DARK_OAK);
            }
        }
    }
}

/// Dormers, stepped gables, iron along the ridge, and a name in gold for those who want to be seen.
pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    for (n, g) in sh.wings.iter().enumerate() {
        let y = sh.ys[g.to as usize] + 1;
        let (gw, gd) = g.size();
        if g.round || g.cut > 0 {
            continue;
        }
        match g.roof {
            Roof::Mansard | Roof::Hip | Roof::Steep => {
                let every = if gw >= 14 { 4 } else { 3 };
                let mut at = vec![];
                let tall = if g.roof == Roof::Mansard { 2 } else { 2 };
                for (dir, len) in [(N, gw), (S, gw), (E, gd), (W, gd)] {
                    if sh.attached[dir] || len < 7 {
                        continue;
                    }
                    let k = ((len - 3) / every).max(1);
                    for j in 0..k {
                        let a = len / 2 + (j * 2 - k + 1) * every / 2;
                        let (x, z) = match dir { N => (g.x0 + a, g.z0), S => (g.x0 + a, g.z1), E => (g.x1, g.z0 + a), _ => (g.x0, g.z0 + a) };
                        if a >= 2 && a <= len - 3 && !sh.mask(g.to, x, z) && !sh.mask(g.to, x + DIR[dir].0, z + DIR[dir].1) {
                            at.push((x, z, dir));
                        }
                    }
                }
                let wall = if s.fam == BRICK { s.trim } else { s.wall };
                for (x, z, dir) in at {
                    dormer(c, x, y, z, dir, 1, tall, wall, s.roof, st(GLASS_CURTAINED, 0), s.fam != TILED);
                }
                if g.roof == Roof::Mansard && s.tier >= 2 {
                    crest(c, sh, g.x0, g.z0, g.x1, g.z1);
                }
            }
            Roof::Gable if s.fam == MERCHANT && n == 0 && gd > gw && !sh.mask(g.to, g.x0, g.z0) => stepped(c, sh, g.x0, g.x1, g.z0, y, r),
            _ => {}
        }
    }
    if let Some(t) = letters::word(arch).filter(|_| s.tier >= 2 && matches!(ARCHES[arch as usize].cat, Cat::Play | Cat::Table | Cat::Works) || arch == DEPARTMENT) {
        // on legs above the parapet of the widest wing that has the room
        if let Some(g) = sh.wings.iter().filter(|g| g.size().0 >= letters::wide(t) && !sh.mask(g.to, (g.x0 + g.x1) / 2, g.z0)).min_by_key(|g| (g.z0, -g.to)) {
            let y = sh.ys[g.to as usize] + 2;
            letters::write(c, t, (g.x0 + g.x1) / 2, y + 1, g.z0 - 1, N, GILT, Some((2, st(IRON, shape::THIN))));
        }
    }
}

/// Iron along the edge of the flat top of a mansard.
fn crest(c: &mut Canvas, sh: &Shell, x0: i32, z0: i32, x1: i32, z1: i32) {
    const IN: i32 = 3;
    if x1 - x0 < IN * 2 + 2 || z1 - z0 < IN * 2 + 2 {
        return;
    }
    for z in z0 + IN..=z1 - IN {
        for x in x0 + IN..=x1 - IN {
            if x == x0 + IN || x == x1 - IN || z == z0 + IN || z == z1 - IN {
                if let Some(p) = peak(c, x, z) {
                    if !sh.mask(sh.storeys(), x, z) && fast()[id(c.get(x, p, z)) as usize].flags & f::ROOF != 0 {
                        c.put(x, p + 1, z, st(WROUGHT, shape::PANE));
                    }
                }
            }
        }
    }
}

/// The gable goes up in steps past the tiles, or curls over like a bell, with a beam to haul things up by.
fn stepped(c: &mut Canvas, sh: &Shell, x0: i32, x1: i32, z: i32, y: i32, r: &mut Rng) {
    let s = &sh.st;
    let w = x1 - x0 + 1;
    let half = (w - 1) / 2;
    let bell = r.chance(0.4);
    let mid = (x0 + x1) / 2;
    // the tiles stop behind it
    for zz in (z - 3).max(0)..z {
        for x in x0 - 2..=x1 + 2 {
            for yy in y - 2..y + half + 6 {
                let v = c.get(x, yy, zz);
                if v != KEEP && id(v) == s.roof {
                    c.put(x, yy, zz, KEEP);
                }
            }
        }
    }
    for x in x0..=x1 {
        let t = (x - x0).min(x1 - x);
        // how high the front stands above the eaves here
        let h = if bell { if t == 0 { 2 } else { ((t as f32 / half.max(1) as f32).powf(0.55) * (half as f32 + 3.0)).round() as i32 } } else { t / 2 * 2 + if t / 2 == half / 2 { 4 } else { 3 } };
        for k in 0..h {
            c.put(x, y + k, z, if k == h - 1 || t % 2 == 0 && k >= h - 2 { s.trim } else { s.wall });
        }
        c.put(x, y + h, z, st(s.trim, shape::SLAB));
        c.put(x, y + h - 1, z - 1, st(s.trim, shape::PLATE + S as u16));
    }
    // two lights and the loft door under the beam
    if w >= 7 {
        for k in 0..2 {
            for a in if w % 2 == 0 { vec![0, 1] } else { vec![0] } {
                c.put(mid + a, y + 1 + k, z, s.glass);
            }
        }
        let p = y + half + 2;
        c.put(mid, p, z - 1, st(DARK_OAK, shape::BEAM_Z));
        c.put(mid, p, z - 2, st(DARK_OAK, shape::BEAM_Z));
        for k in 1..=2 {
            c.put(mid, p - k, z - 2, CHAIN);
        }
        let t = peak(c, mid, z).unwrap_or(p);
        c.put(mid, t + 1, z, st(GILT, shape::THIN));
    }
}
