//! Hearthvale: timber leaning out over stone, cottages with roses up the wall and grass on the roof, log
//! houses, whitewash under a hat of thatch, brick farms, and the painted galleries of those who have done well.

use super::*;

pub const FAMILIES: &[&str] = &["timber frame", "stone and roses", "log house", "whitewash and thatch", "brick farm", "painted gallery"];
pub const TIMBER: u8 = 0;
pub const ROSES: u8 = 1;
pub const LOGS: u8 = 2;
pub const THATCHED: u8 = 3;
pub const BRICKS: u8 = 4;
pub const GALLERY: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[THATCHED, LOGS, ROSES],
        1 => &[TIMBER, ROSES, LOGS, THATCHED, THATCHED],
        2 => &[TIMBER, TIMBER, ROSES, LOGS, BRICKS, GALLERY],
        3 => &[TIMBER, BRICKS, GALLERY, GALLERY, ROSES],
        _ => &[GALLERY, TIMBER, BRICKS],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let t = s.tier as usize;
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.eave = 1;
    s.glass = pick(&[GLASS_CURTAINED, WINDOW, LATTICE]);
    s.shutter = pick(&[SHUTTER_GREEN, SHUTTER_BLUE, SHUTTER_RED, SHUTTER_WHITE]);
    match s.fam {
        TIMBER => {
            s.base = pick(&[FIELD_STONE, COBBLE, ASHLAR_GREY]);
            s.wall = if t >= 3 { pick(&[ASHLAR, FIELD_STONE]) } else { pick(&[FIELD_STONE, PLASTER_CREAM, PLASTER_WHITE]) };
            s.upper = pick(&[FRAME, FRAME_CROSS, FRAME_DIAG, FRAME_CURVED, FRAME_BRICK]);
            s.gable = pick(&[FRAME_DIAG, FRAME_CROSS, s.upper]);
            s.frame = if t >= 2 { DARK_LOG } else { OAK_LOG };
            s.trim = DARK_OAK;
            s.roof = pick(&[ROOF_BROWN, ROOF_RED, ROOF_BARREL, ROOF_SCALE, ROOF_WOOD]);
            s.roofs = [Roof::Steep, Roof::Gable, Roof::Steep];
        }
        ROSES => {
            (s.base, s.wall) = (FIELD_STONE, pick(&[FIELD_STONE, LIMESTONE_BRICK, ASHLAR]));
            s.upper = s.wall;
            s.gable = s.wall;
            s.frame = OAK_LOG;
            s.trim = OAK;
            s.roof = pick(&[THATCH, ROOF_MOSS, ROOF_SEDUM, THATCH, ROOF_BARREL_OLD]);
            s.roofs = [Roof::Gable, Roof::Barn, Roof::Steep];
            s.vines = 0.40;
        }
        LOGS => {
            s.base = COBBLE;
            s.wall = pick(&[SPRUCE, OAK, BATTEN_DARK]);
            s.upper = s.wall;
            s.gable = pick(&[SPRUCE, BATTEN_DARK]);
            s.frame = pick(&[SPRUCE_LOG, OAK_LOG]);
            s.trim = s.frame;
            s.roof = pick(&[ROOF_WOOD, ROOF_MOSS, ROOF_WOOD, THATCH]);
            s.roofs = [Roof::Gable, Roof::Low, Roof::Gable];
            s.inner = if t >= 1 { SPRUCE } else { s.inner };
        }
        THATCHED => {
            s.base = pick(&[TARRED, COBBLE]);
            s.wall = if t == 0 { PLASTER_CREAM } else { PLASTER_WHITE };
            (s.upper, s.gable) = (s.wall, s.wall);
            s.frame = GREY_WOOD;
            s.trim = GREY_WOOD;
            s.roof = THATCH;
            s.roofs = [Roof::Steep, Roof::Gable, Roof::Hip];
            s.shutter = pick(&[SHUTTER_BLUE, SHUTTER_GREEN, SHUTTER_BLUE]);
        }
        BRICKS => {
            s.base = pick(&[ASHLAR_GREY, FIELD_STONE]);
            s.wall = pick(&[RED_BRICK, BRICK_DIAPER, BRICK_BANDED]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.frame = ASHLAR;
            s.trim = ASHLAR;
            s.roof = pick(&[ROOF_RED, ROOF_BARREL, ROOF_SLATE]);
            s.roofs = [Roof::Barn, Roof::Gable, Roof::Hip];
        }
        _ => {
            s.base = pick(&[FIELD_STONE, ASHLAR_GREY]);
            s.wall = pick(&[PLASTER_WHITE, PLASTER_CREAM, PLASTER_YELLOW, PLASTER_GREEN, PLASTER_PINK]);
            s.upper = pick(&[BATTEN_DARK, FRAME_CURVED, SPRUCE]);
            s.gable = pick(&[BATTEN_DARK, FRAME_CURVED]);
            s.frame = DARK_LOG;
            s.trim = pick(&[CHERRY, TEAK, OAK]);
            s.roof = pick(&[ROOF_BROWN, ROOF_SCALE_RED, ROOF_WOOD, ROOF_SCALE]);
            s.roofs = [Roof::Low, Roof::Gable, Roof::Low];
            s.eave = 2;
        }
    }
    if t >= 2 {
        s.floor = pick(&[OAK, HERRING_OAK, TILE_TERRACOTTA]);
        s.floor_up = pick(&[OAK, COFFER_WOOD, DARK_OAK]);
        s.inner = pick(&[PLASTER_CREAM, PANEL_OAK, PLASTER_WHITE, PAPER_STRIPE]);
    }
}

pub fn wall(w: &mut Wall, r: &mut Rng) {
    if w.sh.attached[w.q.dir] {
        return;
    }
    let (l, ch, f) = (w.len(), w.ch(), w.q.f);
    let fam = w.s.fam;
    let (frame, base) = (w.s.frame, w.s.base);
    // ---- the bones: what stands at the corners, and what the wall stands on
    for i in [0, l - 1] {
        for k in 1..=ch {
            match fam {
                TIMBER if f == 0 => w.set(i, k, base),
                TIMBER | GALLERY if f > 0 => w.set(i, k, frame),
                LOGS => w.set(i, k, frame),
                BRICKS => {
                    if k % 2 == 1 { w.set(i, k, frame) }
                }
                ROSES if k % 2 == 1 => w.set(i, k, ASHLAR),
                _ => {}
            }
        }
    }
    if f == 0 {
        for i in 0..l {
            w.set(i, 1, base);
        }
        if matches!(fam, ROSES | THATCHED) {
            // the foot of the wall spreads
            for i in w.round() {
                if i % 3 == 0 || i < 1 || i >= l - 1 {
                    w.out(i, 1 - w.y, 1, st(base, shape::STAIR + w.inward()));
                }
            }
        }
    }
    if fam == LOGS {
        // each log runs a little past the one it lies on
        for (i, side) in [(-1, false), (l, true)] {
            if w.turns(side) {
                for k in (0..=ch).filter(|k| (k + w.q.dir as i32) % 2 == 0) {
                    let (x, y, z) = w.spot(i, k, 0);
                    if matches!(w.c.get(x, y, z), KEEP | AIR) {
                        w.c.put(x, y, z, st(frame, if w.q.dir % 2 == 0 { shape::BEAM_X } else { shape::BEAM_Z }));
                    }
                }
            }
        }
    }
    if f > 0 && matches!(fam, TIMBER | GALLERY) && w.q.dir == N {
        for i in (0..l).step_by(2) {
            // carved ends of the joists
            w.corbel(i, 0, 1, w.s.trim);
        }
    }

    // ---- openings
    if w.front && f == 0 && w.trades() {
        shop(w, r);
        return finish(w, r);
    }
    if w.sh.sealed {
        for i in (2..l - 2).step_by(4) {
            w.set(i, ch, st(WROUGHT, shape::PANE));
        }
        if w.front {
            entrance(w, r);
        }
        return finish(w, r);
    }
    let wide = if w.s.tier >= 2 && l >= 8 { 2 } else { 1 };
    let b = w.bays(wide, if w.s.tier == 0 { 3 } else { 2 });
    let mid = l / 2;
    let head = ch.min(3);
    let g = w.s.glass;
    // one of the upper rooms has a window one can sit in
    let oriel = f > 0 && w.q.dir == N && w.s.tier >= 2 && l >= 7 && fam != GALLERY && r.chance(0.6);
    for q in &b {
        let (a, z) = *q;
        if w.front && f == 0 && a <= mid + 1 && z >= mid - 1 || oriel && a <= mid + 2 && z >= mid - 2 {
            continue;
        }
        w.glaze(*q, 2, head, g);
        // a beam over it, a sill under it, shutters, and something in flower
        for i in a - 1..=z + 1 {
            if matches!(fam, ROSES | BRICKS | THATCHED) && head + 1 <= ch {
                w.set(i, head + 1, if fam == BRICKS { frame } else { w.s.trim });
            }
        }
        for k in 2..=head {
            w.plate(a - 1, k, w.s.shutter);
            w.plate(z + 1, k, w.s.shutter);
        }
        for i in a..=z {
            let v = if r.chance(0.30 + 0.12 * w.s.tier as f32) { st(FLOWER_BOX, shape::SLAB_TOP) } else { st(w.s.trim, shape::SLAB_TOP) };
            w.out(i, 1, 1, v);
        }
    }
    if oriel {
        bay_window(w, mid, r);
    }
    if fam == GALLERY && f > 0 && w.q.dir == N && l >= 6 {
        gallery(w, r);
    }
    if w.front && f == 0 {
        entrance(w, r);
    }
    finish(w, r);
}

/// What time and the gardener add.
fn finish(w: &mut Wall, r: &mut Rng) {
    let l = w.len();
    if w.s.vines <= 0.0 || w.s.fam == GALLERY {
        return;
    }
    let mut i = r.int(0, 3);
    while i < l {
        if r.chance(w.s.vines) {
            let up = r.int(2, w.ch() + 1);
            let bloom = w.s.fam == ROSES && w.q.f == 0;
            for a in 0..r.int(1, 3) {
                for k in 1..=up - a {
                    let (x, y, z) = w.spot(i + a, k, 0);
                    if i + a < l && w.free(i + a, k, 1) && w.c.is_solid(x, y, z) {
                        let v = if bloom && r.chance(0.34) { LEAVES_BLOOM } else { st(VINE, w.inward()) };
                        w.out(i + a, k, 1, v);
                    }
                }
            }
        }
        i += r.int(3, 6);
    }
}

/// A window that leans out over the street with room for a cushion in it.
fn bay_window(w: &mut Wall, mid: i32, r: &mut Rng) {
    let (a, b) = (mid - 1, mid + 1);
    let head = w.ch().min(3);
    let (m, t, g) = (w.s.frame, w.s.trim, w.s.glass);
    for i in a..=b {
        for k in 2..=head {
            w.set(i, k, AIR);
        }
        w.set(i, 1, t);
        w.over(i, 1, 1, w.s.upper);
        for k in 2..=head {
            w.over(i, k, 1, g);
        }
        w.corbel(i, 0, 1, t);
        w.over(i, head + 1, 1, st(w.s.roof, shape::STAIR + w.inward()));
    }
    for i in [a - 1, b + 1] {
        w.set(i, 2, m);
        w.set(i, 3.min(head), m);
    }
    if r.chance(0.6) {
        for i in a..=b {
            w.out(i, 1, 2, st(FLOWER_BOX, shape::SLAB_TOP));
        }
    }
}

/// A balcony of turned wood the whole width of the house, geraniums from end to end.
fn gallery(w: &mut Wall, r: &mut Rng) {
    let (l, t) = (w.len(), w.s.trim);
    for i in 0..l {
        for far in 1..=2 {
            w.over(i, 0, far, st(t, shape::SLAB_TOP));
            for k in 1..=w.ch() {
                w.over(i, k, far, AIR);
            }
        }
        w.over(i, 1, 2, if i == 0 || i == l - 1 || i % 4 == l / 2 % 4 { st(w.s.frame, shape::POST) } else { st(t, shape::FENCE) });
        if i > 0 && i < l - 1 && r.chance(0.7) {
            w.over(i, 0, 3, st(FLOWER_BOX, shape::SLAB_TOP));
        }
        if i % 4 == l / 2 % 4 || i == 0 || i == l - 1 {
            for k in 2..=w.ch() {
                w.over(i, k, 2, st(w.s.frame, shape::THIN));
            }
            w.corbel(i, -1, 1, t);
        }
    }
    // somebody has to be able to get out onto it
    let mid = l / 2;
    let (x, y, z) = w.spot(mid, 1, 0);
    let d = w.s.door;
    w.c.put(x, y, z, st(d, w.q.dir as u16));
    w.c.put(x, y + 1, z, st(d, w.q.dir as u16 | 8));
}

/// The door, under whatever this family puts over a door.
fn entrance(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (base, frame) = (w.s.base, w.s.frame);
    let round = matches!(w.s.fam, TIMBER | ROSES | BRICKS);
    for k in 1..=ch {
        for i in mid - 1..=mid + 1 {
            w.set(i, k, if i == mid && k <= 2 { AIR } else if round { if k == 3 && i == mid || (k < 3 && i != mid) { ASHLAR } else { base } } else { frame });
        }
    }
    w.clear((mid - 1, mid + 1), 1, 3, 2);
    let d = [DOOR_OAK, DOOR_PLANK, DOOR_GREEN, DOOR_BLUE, DOOR_RED][r.below(5)];
    w.door(mid, false, d, r);
    let grand = w.sh.front == Front::Grand;
    let porch = !grand && w.y == 0 && w.s.tier >= 1 && l >= 6 && w.s.fam != GALLERY && r.chance(0.6);
    if grand {
        // two trees either side, a gable of their own, and the parish's shield
        for i in [mid - 2, mid + 2] {
            for k in -w.y..=ch {
                w.over(i, k, 2, frame);
            }
        }
        for i in mid - 3..=mid + 3 {
            let up = 3 - (i - mid).abs();
            for far in 1..=2 {
                for k in 0..up {
                    w.over(i, ch + 1 + k, far, if far == 2 { w.s.gable } else { w.s.roof });
                }
                w.over(i, ch + 1 + up, far, st(w.s.roof, if up == 3 { shape::SLAB } else { shape::STAIR + w.along(i < mid) }));
            }
        }
        w.over(mid, ch + 2, 3, st(MEDALLION, shape::PLATE + w.inward()));
    } else if porch {
        let roof = w.s.roof;
        for i in mid - 2..=mid + 2 {
            for far in 1..=2 {
                w.over(i, 0, far, w.s.floor_up);
                let up = 2 - (i - mid).abs();
                for k in 0..up {
                    w.over(i, 4 + k, far, if far == 2 { w.s.gable } else { roof });
                }
                w.over(i, 4 + up, far, st(roof, if up == 2 { shape::SLAB } else { shape::STAIR + w.along(i < mid) }));
            }
            if (i - mid).abs() == 2 {
                for k in 1..=3 {
                    w.over(i, k, 2, st(frame, shape::POST));
                }
            }
        }
        // a bench on one side for the evenings
        let side = if r.chance(0.5) { mid + 2 } else { mid - 2 };
        w.over(side, 1, 1, st(w.s.trim, shape::STAIR + w.inward()));
        w.over(mid, 0, 3, st(base, shape::SLAB));
    } else {
        w.awning((mid - 1, mid + 1), 3, 1, w.s.roof);
    }
    let lamp = w.s.lamp;
    w.over(mid + 1, 2, 1, lamp);
    if w.sh.board {
        let far = if porch { 3 } else { 1 };
        for i in mid - 2..=mid + 2 {
            w.over(i, 4, far, st(DARK_OAK, shape::PLATE + w.inward()));
        }
        w.sign(mid, 4, far);
    } else if grand {
        w.sign(mid, ch + 1, 3);
    }
}

/// A shop looks like a house that has taken its shutters down: small panes, a counter to the street, cloth.
fn shop(w: &mut Wall, r: &mut Rng) {
    let (l, ch) = (w.len(), w.ch());
    let mid = l / 2;
    let (frame, base, trim) = (w.s.frame, w.s.base, w.s.trim);
    for i in 1..l - 1 {
        let post = (i - mid).abs() == 1 || (i - mid).abs() % 4 == 1 && i > 1 && i < l - 2;
        for k in 1..=ch {
            w.set(i, k, if post { frame } else if k == 1 { base } else if k <= 3 { [WINDOW, LATTICE][(w.s.fam % 2) as usize] } else { w.s.wall });
        }
        if !post && (i - mid).abs() > 1 {
            // the goods go out on the sill in the morning
            w.out(i, 1, 1, st(trim, shape::SLAB_TOP));
        }
    }
    let d = [DOOR_GREEN, DOOR_OAK, DOOR_PANE, DOOR_BLUE][r.below(4)];
    w.set(mid, 3, WINDOW);
    w.door(mid, false, d, r);
    let m = w.s.awning;
    w.awning((1, mid - 2), 4.min(ch), 2, m);
    w.awning((mid + 2, l - 2), 4.min(ch), 2, m);
    for i in mid - 2..=mid + 2 {
        w.over(i, ch.max(4) + 1, 1, st(DARK_OAK, shape::PLATE + w.inward()));
    }
    w.sign(mid, ch.max(4) + 1, 1);
    let lamp = w.s.lamp;
    w.over(mid - 1, 3, 1, lamp);
    w.over(mid + 1, 3, 1, lamp);
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let home = matches!(ARCHES[arch as usize].cat, Cat::Home | Cat::Shop | Cat::Table | Cat::Civic);
    for (n, g) in sh.wings.iter().enumerate() {
        let (gw, gd) = g.size();
        if g.round || g.cut > 0 || !matches!(g.roof, Roof::Gable | Roof::Steep | Roof::Hip | Roof::Barn) || sh.sealed || !home {
            continue;
        }
        let y = sh.ys[g.to as usize] + 1;
        // windows in the slope, on the sides that have one
        let sides: Vec<(usize, i32)> = if gw >= gd { vec![(N, gw), (S, gw)] } else { vec![(E, gd), (W, gd)] };
        for (dir, len) in sides {
            if sh.attached[dir] || len < 8 || s.tier == 0 {
                continue;
            }
            let k = (len / 7).max(1);
            for j in 0..k {
                let a = len / 2 + (j * 2 - k + 1) * 3;
                let (x, z) = match dir { N => (g.x0 + a, g.z0 + 1), S => (g.x0 + a, g.z1 - 1), E => (g.x1 - 1, g.z0 + a), _ => (g.x0 + 1, g.z0 + a) };
                if a >= 2 && a <= len - 3 && !sh.mask(g.to, x, z) && r.chance(0.75) {
                    dormer(c, x, y + 1, z, dir, 1, 2, s.gable, s.roof, s.glass, true);
                }
            }
        }
        // the crossed boards at the peak of the gable
        if n == 0 {
            let (a, b) = if gw >= gd { ((g.x0 - s.eave, (g.z0 + g.z1) / 2), (g.x1 + s.eave, (g.z0 + g.z1) / 2)) } else { (((g.x0 + g.x1) / 2, g.z0 - s.eave), ((g.x0 + g.x1) / 2, g.z1 + s.eave)) };
            for (x, z) in [a, b] {
                if let Some(p) = peak(c, x, z).filter(|p| *p > y + 1) {
                    c.put(x, p + 1, z, st(s.trim, shape::THIN));
                }
            }
        }
    }
}
