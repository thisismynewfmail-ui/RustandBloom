//! The Deepworks: pit timber and stone, boiler plate with the rivets showing, houses with their backs in
//! the hill, brick rows put up by the company, tin and catwalks, and the guild halls, which are brass.

use super::*;

pub const FAMILIES: &[&str] = &["pit timber", "boiler plate", "dug in", "company brick", "tin and catwalk", "guild brass"];
pub const PIT: u8 = 0;
pub const PLATE_F: u8 = 1;
pub const DUG: u8 = 2;
pub const COMPANY: u8 = 3;
pub const CATWALK: u8 = 4;
pub const BRASSY: u8 = 5;

pub fn kit(s: &mut Style, want: Option<usize>, r: &mut Rng) {
    let ok: &[u8] = match s.tier {
        0 => &[CATWALK, CATWALK, DUG],
        1 => &[PIT, DUG, CATWALK, COMPANY],
        2 => &[PIT, PLATE_F, COMPANY, DUG, PLATE_F],
        3 => &[PLATE_F, BRASSY, COMPANY, PIT],
        _ => &[BRASSY],
    };
    let any = ok[r.below(ok.len())];
    s.fam = want.map(|w| w as u8).filter(|w| ok.contains(w)).unwrap_or(any);
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.edge = Edge::None;
    s.cornice = false;
    s.shutter = AIR;
    s.eave = 1;
    match s.fam {
        PIT => {
            s.base = pick(&[DEEP_COBBLE, COBBLE, SLATE_ROCK]);
            s.wall = pick(&[COBBLE, SPRUCE, FIELD_STONE]);
            s.upper = pick(&[SPRUCE, BATTEN_DARK, DARK_OAK]);
            s.gable = s.upper;
            s.frame = MINE_TIMBER;
            s.trim = MINE_TIMBER;
            s.roof = pick(&[ROOF_WOOD, ROOF_SLATE, CORRUGATED, ROOF_BROWN]);
            s.roofs = [Roof::Gable, Roof::Barn, Roof::Low];
            s.glass = pick(&[GLASS_AMBER, WINDOW]);
        }
        PLATE_F => {
            s.base = pick(&[RUSTIC_DARK, BASALT]);
            s.wall = pick(&[RIVETED, COPPER, RIVETED]);
            s.upper = pick(&[RIVETED, DARK_BRICK, BROWN_BRICK]);
            s.gable = s.upper;
            s.frame = STEEL_DARK;
            s.trim = pick(&[BRASS, COPPER]);
            s.roof = pick(&[VERDIGRIS, CORRUGATED, ROOF_COPPER]);
            s.roofs = [Roof::Vault, Roof::Barn, Roof::Vault];
            s.glass = GLASS_AMBER;
        }
        DUG => {
            s.base = DEEP_COBBLE;
            s.wall = pick(&[SLATE_ROCK, DEEP_COBBLE, GNEISS]);
            (s.upper, s.gable) = (s.wall, s.wall);
            s.frame = ASHLAR_GREY;
            s.trim = ASHLAR_GREY;
            s.roof = pick(&[ROOF_MOSS, ROOF_SEDUM, ROOF_SLATE]);
            s.roofs = [Roof::Low, Roof::Low, Roof::Gable];
            s.glass = pick(&[GLASS_AMBER, LATTICE]);
        }
        COMPANY => {
            let w = pick(&[DARK_BRICK, BROWN_BRICK, BRICK_BANDED]);
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.base = RUSTIC_DARK;
            s.frame = CORTEN;
            s.trim = pick(&[CORTEN, ASHLAR_GREY]);
            s.roof = pick(&[ROOF_SLATE, ROOF_RUST]);
            s.roofs = [Roof::Gable, Roof::Gable, Roof::Hip];
            s.glass = pick(&[WINDOW, GLASS_CURTAINED]);
        }
        CATWALK => {
            s.base = DEEP_COBBLE;
            s.wall = pick(&[CORRUGATED_RUST, GREY_WOOD, RUST_PLATE]);
            s.upper = pick(&[CORRUGATED_RUST, SIDING_PEELING, RUST_PLATE]);
            s.gable = CORRUGATED_RUST;
            s.frame = RUST_HEAVY;
            s.trim = RUST_HEAVY;
            s.roof = pick(&[CORRUGATED_RUST, CORRUGATED]);
            s.roofs = [Roof::Shed, Roof::Low, Roof::Shed];
            s.glass = GLASS_AMBER;
        }
        _ => {
            s.base = BASALT;
            s.wall = pick(&[BLACK_BRICK, ASHLAR_GREY, TEAK]);
            s.upper = pick(&[TEAK, BLACK_BRICK]);
            s.gable = s.upper;
            s.frame = BRASS;
            s.trim = BRASS;
            s.roof = pick(&[ROOF_COPPER, VERDIGRIS, ROOF_PATINA]);
            s.roofs = [Roof::Mansard, Roof::Barn, Roof::Hip];
            s.glass = GLASS_AMBER;
        }
    }
    if s.tier >= 2 {
        s.inner = pick(&[PANEL_DARK, SPRUCE, DARK_BRICK, RIVETED]);
        s.floor = pick(&[TREAD_PLATE, DARK_OAK, HERRING_STONE, TILE_SLATE]);
        s.floor_up = pick(&[DARK_OAK, COFFER_WOOD]);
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
    if f == 0 {
        for i in 0..l {
            w.set(i, 1, base);
        }
        if fam == DUG {
            // walls as thick at the bottom as the hill wants them
            for i in w.round() {
                for k in -w.y..=1 {
                    w.out(i, k, 1, base);
                }
                w.out(i, 2, 1, st(base, shape::STAIR + w.inward()));
            }
        } else {
            w.band(-w.y, 1, st(base, shape::STAIR + w.inward()));
        }
    }
    // the frame that holds it: square sets, as they are underground
    let every = if fam == PIT { 4 } else { 5 };
    let posts: Vec<i32> = (0..l).filter(|i| (i - mid).rem_euclid(every) == every / 2 || *i == 0 || *i == l - 1).collect();
    if matches!(fam, PIT | PLATE_F | BRASSY | CATWALK) {
        for &i in &posts {
            for k in 0..=ch {
                if fam == PIT {
                    w.panel(i, k, frame);
                } else {
                    w.plate(i, k, frame);
                }
            }
        }
        if fam == PIT {
            for i in 0..l {
                w.panel(i, ch, frame);
                // a brace either side of every post
                if posts.contains(&(i - 1)) && i < l - 1 {
                    w.over(i, ch - 1, 1, st(frame, shape::STAIR_TOP + w.along(false)));
                } else if posts.contains(&(i + 1)) && i > 0 {
                    w.over(i, ch - 1, 1, st(frame, shape::STAIR_TOP + w.along(true)));
                }
            }
        } else {
            w.band(ch + 1, 1, st(trim, shape::PLATE + w.inward()));
        }
    }
    if street {
        front(w, r);
    } else if !w.sh.sealed {
        let wide = match fam { COMPANY => 2, BRASSY => 3, DUG => 1, _ => 2 };
        let b = w.bays(if l >= 7 { wide } else { 1 }, 2);
        let head = ch.min(3);
        for q in &b {
            match fam {
                PLATE_F => {
                    // portholes
                    let m = (q.0 + q.1) / 2;
                    w.glaze((m, m), 2, 2, g);
                    for (a, k, v) in [(-1, 2, shape::PLATE + w.inward()), (1, 2, shape::PLATE + w.inward()), (0, 1, shape::SLAB_TOP), (0, 3, shape::SLAB)] {
                        w.over(m + a, k, 1, st(trim, v));
                    }
                }
                DUG => {
                    w.glaze(*q, 2, 2, g);
                    w.over(q.0, 2, 1, AIR);
                    w.over(q.0, 3, 1, st(trim, shape::SLAB));
                }
                _ => {
                    w.glaze(*q, 2, head, g);
                    for i in q.0..=q.1 {
                        w.out(i, 1, 1, st(trim, shape::SLAB_TOP));
                    }
                    for i in q.0 - 1..=q.1 + 1 {
                        w.out(i, head + 1, 1, st(trim, if fam == COMPANY { shape::SLAB } else { shape::SLAB_TOP }));
                    }
                    if fam == BRASSY {
                        w.arch(*q, head, trim);
                    }
                }
            }
        }
    }
    if matches!(fam, PLATE_F | BRASSY) && w.q.dir != N && l >= 6 {
        // the works: pipes up one side, and what they are doing written on dials
        let a = 1 + (l as usize * 5 + w.q.dir) as i32 % (l - 3);
        for k in 0..=ch {
            w.over(a, k, 1, st(PIPES_BRASS, shape::PANEL + w.inward()));
        }
        w.over(a + 1, 2, 1, st(GAUGES, shape::PANEL + w.inward()));
    }
    if fam == CATWALK && f > 0 && w.q.dir % 2 == 0 && l >= 6 {
        for i in 0..l {
            w.over(i, 0, 1, st(TREAD_PLATE, shape::SLAB_TOP));
            w.over(i, 0, 2, st(TREAD_PLATE, shape::SLAB_TOP));
            w.over(i, 1, 1, AIR);
            w.over(i, 2, 1, AIR);
            w.over(i, 1, 2, if r.chance(0.85) { st(BARS, shape::PANE) } else { AIR });
        }
        let (x, y, z) = w.spot(mid, 1, 0);
        w.c.put(x, y, z, st(DOOR_STEEL, w.q.dir as u16));
        w.c.put(x, y + 1, z, st(DOOR_STEEL, w.q.dir as u16 | 8));
        for i in [0, l - 1] {
            for k in 1..=ch {
                w.over(i, k, 2, st(frame, shape::THIN));
            }
        }
    }
    if w.last && matches!(fam, COMPANY | BRASSY) {
        w.band(ch + 1, 1, st(trim, shape::STAIR_TOP + w.inward()));
    }
}

fn front(w: &mut Wall, r: &mut Rng) {
    let (l, ch, fam) = (w.len(), w.ch(), w.s.fam);
    let mid = l / 2;
    let (frame, trim, g) = (w.s.frame, w.s.trim, w.s.glass);
    let shop = w.trades();
    let grand = w.sh.front == Front::Grand;
    let two = l >= 9 && grand;
    let (a, b) = if two { (mid - 1, mid) } else { (mid, mid) };
    if !w.sh.sealed {
        for i in 1..l - 1 {
            if (i - mid).abs() > 1 && (i - mid).abs() % 4 != 1 {
                for k in if shop { 1 } else { 2 }..=3.min(ch) {
                    w.set(i, k, if shop && k == 1 { frame } else { g });
                }
                w.over(i, if shop { 1 } else { 1 }, 1, st(trim, shape::SLAB_TOP));
            }
        }
    }
    w.doorway((a, b), if fam == DUG { ASHLAR_GREY } else { frame }, 2);
    // a pithead over the door: two legs, a cap, and a lamp hung from it
    let k = ch.clamp(3, 4);
    for i in [a - 2, b + 2] {
        for q in -w.y..=k {
            w.over(i, q, 2, if fam == BRASSY { st(BRASS, shape::POST) } else { st(MINE_TIMBER, shape::POST) });
        }
    }
    for i in a - 2..=b + 2 {
        w.over(i, k + 1, 2, if fam == BRASSY { GAUGES } else { MINE_TIMBER });
        w.over(i, k + 1, 1, st(w.s.roof, shape::SLAB_TOP));
        w.over(i, k + 2, 2, st(w.s.roof, shape::STAIR + w.inward()));
        w.over(i, k + 2, 1, w.s.roof);
    }
    let lamp = w.s.lamp;
    w.over(a - 1, k, 2, lamp);
    let d = [DOOR_OAK, DOOR_STEEL, DOOR_PLANK, DOOR_DARK][if fam == PLATE_F { 1 } else { r.below(4) }];
    w.door(b, two, d, r);
    if shop || w.sh.board || grand {
        for i in a - 2..=b + 2 {
            w.over(i, k + 1, 3, st(if w.s.tier >= 2 { COPPER } else { RUST_PLATE }, shape::PLATE + w.inward()));
        }
    }
    w.sign(b, k + 1, 3);
}

pub fn top(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let s = &sh.st;
    let g = sh.wings[0];
    let (gw, gd) = g.size();
    let y = sh.ys[g.to as usize] + 1;
    if sh.sealed && s.tier == 0 {
        return;
    }
    if matches!(s.fam, PLATE_F | BRASSY) && gw >= 8 && !sh.mask(g.to, g.x1 - 2, g.z1 - 2) {
        // a boiler on the roof, sighing
        let (x, z) = (g.x1 - 2, g.z1 - 3);
        if let Some(p) = seat(c, x, z) {
            let p = p.min(y + 5);
            for k in y..p + 3 {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    c.put(x + a, k, z + b, if k == p + 1 { BRASS } else { COPPER });
                }
            }
            c.put(x, p + 3, z, st(PIPES_BRASS, shape::POST));
            c.put(x, p + 4, z, st(PIPES_BRASS, shape::POST));
            c.mark(MarkKind::Smoke, x, p + 5, z, 0);
        }
    }
    if s.fam == PIT && matches!(g.roof, Roof::Gable | Roof::Barn) && gw >= 9 && !matches!(ARCHES[arch as usize].cat, Cat::Home) && r.chance(0.7) {
        // a hoist over the ridge, for whatever comes up
        let (x, z) = ((g.x0 + g.x1) / 2, g.z0 + 2);
        if let Some(p) = seat(c, x, z) {
            for k in 0..3 {
                c.put(x, p + k, z, st(MINE_TIMBER, shape::POST));
            }
            for q in 0..4 {
                c.put(x, p + 3, z - q, st(MINE_TIMBER, shape::BEAM_Z));
            }
            for k in 0..3 {
                c.put(x, p + 2 - k, z - 3, CHAIN);
            }
        }
    }
    let _ = gd;
}
