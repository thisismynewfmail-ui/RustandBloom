//! What only the Crownlands builds: streets with a glass sky, a lift that goes up to a bridge that goes nowhere, a
//! theatre held up by its strings, a bar among the bones, and iron, iron, iron. Everybody here wears a face.

use super::kit::{cast_model, lumps, v, Lump, Rect, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::{p, DEFS};
use glam::Vec3;
use std::f32::consts::TAU;

own! {
    super::hearth::END, CROWN;
    GLASS_PASSAGE "glass passage" Shop (23, 23) (44, 44) (2, 2) (1, 4) "one:department", "seller*4,caretaker", "", DEPARTMENT (90, 480) Inner passage;
    CAROUSEL "carousel" Play (23, 23) (23, 23) (1, 1) (0, 4) "one:arcade", "attendant,minstrel", "", ARCADE (28, 520) Inner carousel;
    IRON_LIFT "iron lift" Works (17, 17) (20, 20) (5, 5) (1, 4) "one:cafe", "attendant,waiter", "", OBSERVATORY (130, 800) Middle iron_lift;
    PUPPET_THEATRE "puppet theatre" Play (19, 19) (25, 25) (2, 2) (0, 4) "split:auditorium/8,backstage/3", "actor*2,usher", "", THEATRE (26, 520) Inner puppets;
    CATACOMB_BAR "catacomb bar" Table (19, 19) (30, 30) (1, 1) (0, 4) "one:tavern", "waiter*2,minstrel", "", TAVERN (27, 360) Inner catacomb;
    HOUSE_OF_CLOCKS "house of clocks" Craft (17, 17) (21, 21) (3, 3) (1, 4) "one:jeweller", "seller", "", JEWELLER (75, 700) Inner clocks;
    THE_HIVE "painters hive" Home (27, 27) (27, 27) (4, 4) (0, 3) "one:garret", "painter*2", "", LOFT (29, 140) Middle hive;
    GLASS_CHAPEL "chapel of glass" Faith (23, 23) (29, 29) (2, 2) (1, 4) "one:chapel", "priest,choir*2", "", CHAPEL (45, 560) Centre glass_chapel;
    WHITE_ELEPHANT "white elephant" Table (39, 39) (35, 35) (3, 3) (0, 4) "one:tavern", "waiter*3,minstrel*3,actor*2", "", MUSIC_HALL (120, 900) Inner elephant;
    GAMING_BOAT "gaming boat" Play (47, 47) (30, 30) (3, 3) (1, 4) "one:casino", "attendant*3,waiter*2,labourer,captain", "", CASINO (100, 900) Quay gaming_boat;
    PALM_HOUSE "palm house" Farm (25, 25) (43, 43) (1, 1) (1, 4) "one:greenhouse", "gardener*2", "", GREENHOUSE (65, 560) Outer palm_house;
    PERFUME_WORKS "perfume works" Craft (25, 25) (23, 23) (4, 4) (0, 4) "one:perfumer", "seller,apprentice", "", SOAPWORKS (40, 640) Middle perfume;
    PANORAMA "panorama" Play (33, 33) (34, 34) (2, 2) (1, 4) "one:gallery", "attendant", "", MUSEUM (170, 900) Middle panorama;
    THE_BALANCE "house of the balance" Civic (33, 33) (33, 33) (3, 3) (2, 4) "one:bankhall", "clerk*4,guard*2", "", BANK (150, 900) Centre balance;
    TALKING_TOWER "talking tower" Civic (25, 25) (27, 27) (6, 6) (0, 4) "one:post", "seller,courier*2", "", POST_OFFICE (50, 900) Middle talking_tower;
    IRON_TOWER "the Iron Tower" Mega (71, 71) (71, 71) (12, 12) (2, 4) "one:ticket", "ruler,attendant*6,waiter*5,cook*3,guard*4,painter", "", MEGA_HALL (0, 1) Crown iron_tower;
    GRAND_OPERA "the Grand Opera" Mega (61, 61) (91, 91) (7, 7) (2, 4) "one:auditorium", "ruler,actor*6,minstrel*6,usher*4,tailor*2,painter*2,attendant*3,caretaker*2", "", MEGA_HALL (0, 1) Crown grand_opera;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::hearth::since::END, CROWN;
        GENDARMES_POST "gendarmes' post" Civic (21, 21) (21, 21) (3, 3) (0, 4) "one:police", "guard*2", "", WATCH_HOUSE (26, 220) Inner gendarmes;
        GENDARMES_COURT "gendarmes' court" Civic (41, 41) (45, 45) (4, 4) (1, 4) "one:police", "guard*7,captain,clerk*2,groom", "", WATCH_HOUSE (180, 2000) Height gendarmes;
        CROWN_PALACE "palace of the crown" Civic (61, 61) (51, 51) (3, 3) (2, 4) "one:council", "mayor,clerk*2,scribe*2,guard*4,usher,caretaker", "", TOWN_HALL (250, 2000) Height crown_palace;
    }
}

/// Where one comes to by going so much of the way round from the front, sunwise, and so far out.
pub(super) fn out(cx: f32, cz: f32, share: f32, r: f32) -> (f32, f32) {
    let (s, c) = (share * TAU).sin_cos();
    (cx + s * r, cz - c * r)
}
pub(super) fn spot(cx: f32, cz: f32, share: f32, r: f32) -> (i32, i32) {
    let (x, z) = out(cx, cz, share, r);
    (x.round() as i32, z.round() as i32)
}
/// A round roof of any profile, as high as `h` says at so much of the way in from the edge.
pub(super) fn cap(k: &mut Work, fx: f32, fz: f32, r: f32, m: Id, h: impl Fn(f32) -> f32) {
    let n = r.ceil() as i32 + 1;
    let (cx, cz) = (fx.round() as i32, fz.round() as i32);
    let at = |x: i32, z: i32| 1.0 - (x as f32 - fx).hypot(z as f32 - fz) / (r + 0.35);
    k.drape((cx - n, cz - n, cx + n, cz + n), m, |x, z| (at(x, z) >= 0.0).then(|| h(at(x, z))));
    // where it starts steeply the edge comes right down to the wall
    for z in cz - n..=cz + n {
        for x in cx - n..=cx + n {
            if at(x, z) >= 0.0 && DIR.iter().any(|(a, b)| at(x + a, z + b) < 0.0) {
                for y in h(0.0) as i32..h(at(x, z)) as i32 {
                    k.soft(x, y, z, m);
                }
            }
        }
    }
}
/// Take away the furniture that reaches into so much of a room, so that a stair can stand there.
fn clear_out(k: &mut Work, lo: Vec3, hi: Vec3) {
    k.c.props.retain(|q| {
        let [w, h, d] = DEFS[q.kind as usize].size.map(|v| v / 32.0);
        let (at, far) = (Vec3::from(q.pos), w.max(d) * 0.5);
        at.x + far <= lo.x || at.x - far >= hi.x || at.z + far <= lo.z || at.z - far >= hi.z || at.y + h <= lo.y || at.y >= hi.y
    });
}
/// The three stones these people build with, by what they can pay.
fn stone(k: &mut Work) -> (Id, Id, Id) {
    match k.o.tier {
        0 => (CRACKED_BRICK, BROWN_BRICK, ASHLAR_GREY),
        1 => (k.pick(&[PLASTER_CREAM, BRICK_IVORY, RED_BRICK]), STONE_BRICK, ASHLAR),
        2 => (k.pick(&[ASHLAR, TRAVERTINE, BRICK_IVORY]), RUSTIC, ASHLAR_WHITE),
        _ => (k.pick(&[ASHLAR, ASHLAR_WHITE, ASHLAR_ROSE]), RUSTIC, k.pick(&[ASHLAR_WHITE, MARBLE])),
    }
}

fn passage(k: &mut Work) {
    k.sheet(34, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (wall, base, trim) = stone(k);
    let iron = k.pick(&[ROOF_PATINA, STEEL_DARK, STEEL_DARK]);
    let floor = k.pick(&[TILE_CHECK, TILE_CEMENT, TILE_OCTAGON]);
    let (deck, eave) = (5, 11);
    let end = d - 6;
    k.floor((cx - 3, 0, cx + 3, d - 1), 0, |x, z| if (x - cx).abs() == 3 { BLACK_MARBLE } else if x == cx && z % 7 == 1 { TILE_MOSAIC } else { floor });
    let shops = ["jeweller", "books", "toys", "perfumer", "florist", "tailor", "barber", "grocer", "pawn", "apothecary"];
    let first = k.r.below(shops.len());
    let paint = [(GLAZED_GREEN, DOOR_GREEN), (GLAZED_OXBLOOD, DOOR_RED), (GLAZED_LAPIS, DOOR_BLUE), (PANEL_DARK, DOOR_BLACK), (PANEL_WHITE, DOOR_WHITE)];
    for (side, q) in [(0i32, -1i32), (1, 1)] {
        let at = |a: i32| cx + q * a; // so far out from the middle
        let span = |a: i32, b: i32| (at(a).min(at(b)), at(a).max(at(b)));
        // the outside, plain, for the yards behind to look at
        let (x0, x1) = span(4, 10);
        k.fill((x0, 0, 4), (x1, 0, end), OAK);
        k.fill((at(10), 1, 4), (at(10), eave, end), wall);
        for z in (4..=end).step_by(7) {
            k.fill((x0, 1, z), (x1, deck - 1, z), k.s.inner);
            k.fill((span(7, 10).0, deck + 1, z), (span(7, 10).1, eave - 1, z), k.s.inner);
        }
        k.fill((x0, deck, 4), (x1, deck, end + 3), HERRING_OAK);
        for (i, z) in (4..end).step_by(7).enumerate() {
            let last = i == 4 && side == 1;
            let (pane, leaf) = paint[(i * 2 + side as usize + first) % 5];
            for a in 0..=7 {
                let pier = a % 7 == 0;
                for y in 1..deck {
                    let s = if pier { if y == 1 { base } else if y == deck - 1 { CAPITAL_GOLD } else { trim } } else if y == 4 { pane } else if a == 3 && y < 3 && !last { AIR } else if y == 1 || (a == 2 || a == 4) && y < 4 { pane } else { GLASS_SHOP };
                    k.put(at(4), y, z + a, s);
                }
                if !pier {
                    k.put(at(3), 4, z + a, st(if (2..6).contains(&a) { FRIEZE_GOLD } else { pane }, shape::PLATE + if q > 0 { E } else { W } as u16));
                }
            }
            if !last {
                k.door(at(4), 1, z + 3, if q > 0 { W } else { E }, leaf);
            }
            let (a, b) = span(5, 9);
            if last {
                // it has been shut for years. Whoever dresses the window comes at night
                for (n, (x, zz)) in [(5.6, 1.6), (5.6, 3.6), (6.8, 2.7), (5.7, 5.4)].into_iter().enumerate() {
                    k.prop(p::DUMMY, cx as f32 + 0.5 + q as f32 * x, 1.0, z as f32 + zz, if q > 0 { 3.0 } else { 1.0 } + (n as f32 - 1.5) * 0.12);
                }
                k.put(at(6), 4, z + 3, LAMP_WARM);
                k.put(at(4), 1, z + 3, pane);
                k.put(at(4), 2, z + 3, GLASS_SHOP);
            } else {
                k.room(shops[(first + i + side as usize * 5) % shops.len()], (a, z + 1, b, z + 6), 1, deck);
            }
            // over the shop, a gallery, and behind the gallery whoever could not afford the street
            let (a, b) = span(8, 9);
            k.walls((span(7, 7).0, z, span(7, 7).0, z + 7), deck + 1, eave - 1, wall);
            k.fill((at(7), deck + 1, z + 5), (at(7), deck + 3, z + 6), GLASS_CURTAINED);
            k.door(at(7), deck + 1, z + 3, if q > 0 { W } else { E }, DOOR_OAK);
            let rooms = k.c.rooms.len();
            // (the last one stops short of the head of the stairs)
            k.room(["study", "garret", "sewing", "garret", "workshop"][(i + side as usize * 2) % 5], (a, z + 1, b, if i == 4 { z + 5 } else { z + 6 }), deck + 1, eave);
            for r in &mut k.c.rooms[rooms..] {
                r.unit = 64 + i as u16 * 2 + side as u16;
            }
            k.put(at(10), deck + 2, z + 3, WINDOW);
            k.put(at(10), deck + 3, z + 3, WINDOW);
            // a board on a bracket, that creaks
            let b = vec![([0, 0, 0], st(iron, shape::BEAM_X)), ([0, -1, 0], st([GLAZED_OXBLOOD, GILT, GLAZED_GREEN][i % 3], shape::PLATE + N as u16))];
            k.mover(v(at(3) as f32 + 0.5, deck as f32 - 1.5 + 0.4, z as f32 + 0.5), Motion::Swing { axis: 0, far: 0.14, every: 3.7 + i as f32 * 0.6, late: side as f32 * 0.4 }, b);
        }
        for z in 5..end {
            k.put(at(4), deck + 1, z, st(WROUGHT, shape::PLATE + if q > 0 { W } else { E } as u16));
            if z % 7 == 4 {
                k.post(at(4), z, deck + 1, eave - 1, st(iron, shape::POST));
                k.put(at(4), eave - 1, z, CAPITAL_GOLD);
                k.put(at(3), eave - 1, z, st(iron, shape::STAIR_TOP + if q > 0 { E } else { W } as u16));
            }
        }
        // zinc over the back rooms, up to where the glass begins
        k.fill((x0, eave, 4), (x1, eave, end + 3), trim);
        k.drape((span(7, 11).0, 3, span(7, 11).1, end + 4), ROOF_ZINC, |x, _| Some(eave as f32 + 1.5 + (11 - (x - cx).abs()) as f32 * 0.5));
        // the stairs, at the far end
        k.fill((at(10), 1, end), (at(10), eave, end + 3), wall);
        k.fill((x0, 1, end + 3), (x1, eave, end + 3), wall);
        let foot = if q > 0 { at(4) } else { at(4) };
        k.flight((foot, 1, end + if q > 0 { 1 } else { 2 }), if q > 0 { E } else { W }, deck, 2, trim, trim);
        k.fill((span(8, 9).0, deck, end + 1), (span(8, 9).1, deck, end + 2), HERRING_OAK);
        for y in 1..=3 {
            k.fill((at(5), deck + y, end), (at(9), deck + y, end + 2), AIR);
            k.fill((at(4), y, end + 1), (at(4), y, end + 2), if y == 1 { k.c.get(at(4), 1, end + 1) } else { AIR });
        }
        k.fill((at(7), deck + 1, end), (at(7), eave - 1, end), AIR);
        k.fill((at(10), deck + 1, end), (at(10), eave - 1, end), wall);
        for a in 5..=7 {
            k.put(at(a), deck + 1, end, st(WROUGHT, shape::PLATE + S as u16));
        }
    }
    // the sky: iron ribs, glass, and a lamp for every shop
    k.barrel_vault((cx - 6, 4, cx + 6, end + 3), false, eave, 6.4, |i, c| if i % 7 == 0 || c == 0 || c == 12 { iron } else if i % 7 == 3 && c % 4 == 2 { iron } else { GLASS });
    for z in (7..end).step_by(7) {
        k.hang(cx, eave + 5, z, 5, LAMP);
        for (a, b) in DIR {
            k.put(cx + a, eave, z + b, st(GILT, shape::SLAB));
        }
    }
    // both ends: an arch to walk through, and over it a fan of glass as wide as the sky behind it
    for (z, dir) in [(3, N), (d - 3, S)] {
        let face = z + DIR[dir].1;
        // the ribs of the fan come out of the clock
        let hub = if dir == N { 14.0 } else { 11.0 };
        for x in 0..w {
            let a = (x - cx).abs();
            for y in 1..=20 {
                let hole = a <= 3 && y <= 7 + [2, 2, 1, 0][a.min(3) as usize];
                let shop = dir == N && (6..=9).contains(&a) && (2..=4).contains(&y);
                let above = dir == N && (6..=9).contains(&a) && (7..=9).contains(&y) && a != 7;
                let q = (a as f32).hypot(y as f32 - 11.0);
                let s = if y > 11 {
                    let (u, h) = (a as f32, y as f32 - hub);
                    let turn = u.atan2(h) / TAU * 12.0;
                    let rib = (turn - turn.round()).abs() / 12.0 * TAU * u.hypot(h) < 0.55;
                    if q <= 8.3 {
                        if rib || q > 7.4 || (q - 5.2).abs() < 0.35 && dir == S { iron } else { GLASS }
                    } else if q <= 9.6 {
                        trim
                    } else if a >= 9 && y <= 15 {
                        wall
                    } else {
                        continue;
                    }
                } else if hole { AIR } else if shop { GLASS_SHOP } else if above { GLASS_DRAPE } else if y <= 1 { base } else if y == deck || y == 11 { trim } else { wall };
                k.put(x, y, z, s);
                // piers in front of it, paired
                if (a == 4 || a == 5 || a == 10 || a == 11) && y <= 10 && !hole {
                    k.put(x, y, face, if y == 1 { base } else if y == 10 { CAPITAL } else { COLUMN });
                }
                if y == 11 {
                    k.put(x, y, face, FRIEZE);
                    k.put(x, y, face + DIR[dir].1, st(trim, shape::SLAB_TOP));
                }
                // the arch over the fan stands out, and is all bulbs
                if y > 11 && q > 8.3 && q <= 9.6 {
                    k.put(x, y, face, if (x + y) % 2 == 0 { LAMP_WARM } else { trim });
                }
            }
        }
        for q in [-1, 1] {
            for a in [3, 2] {
                k.put(cx + q * a, 8 + (3 - a), face, st(trim, shape::STAIR_TOP + if q > 0 { E } else { W } as u16));
            }
            // a turret at either side to hold it up, with somebody standing in front of it
            let (x, zz) = (cx + q * 10, z - DIR[dir].1);
            k.walls((x - 1, z.min(zz), x + 1, z.max(zz)), 12, 15, wall);
            k.put(x, 13, z, LAMP_WARM);
            k.put(x, 14, z, st(trim, shape::SLAB_TOP));
            cap(k, x as f32, (z + zz) as f32 * 0.5, 2.0, ROOF_ZINC, |t| 16.0 + 4.0 * t.powf(0.55));
            k.put(x, 19, z.min(zz) + 1, st(GOLD, shape::THIN));
            if dir == N {
                k.prop(p::STATUE, x as f32 + 0.5, 12.0, face as f32 + 0.5, 0.0);
            }
        }
        k.put(cx, 10, face, MEDALLION);
    }
    k.dial((cx, 14, 3), N, 3, iron, iron, iron);
    k.dial((cx, 14, 2), N, 3, ASHLAR_WHITE, GILT, BLACK_MARBLE);
    k.hands(v(cx as f32 + 0.5, 14.5, 1.5), N, 2, STEEL_DARK);
    k.about(cx as f32, 0.0, 3.0, 12, 0.0417, |c, x, z, _| if c.get(x, 14 + z, 2) == GILT { c.put(x, 14 + z, 2, LAMP_WARM) });
    k.put(cx, 9, 3, st(LAMP_WARM, shape::SLAB_TOP));
    // on top of it what the street really runs by. It has wings, and very little left in it
    for (i, r) in [2.4f32, 1.5, 1.5, 0.5, 1.5, 1.5, 2.4].into_iter().enumerate() {
        let y = 21 + i as i32;
        for a in -2..=2i32 {
            for b in -2..=2i32 {
                if (a as f32).hypot(b as f32) > r {
                    continue;
                }
                let core = a == 0 && b == 0;
                k.put(cx + a, y, 3 + b, match i { 0 | 6 | 3 => GILT, 1 => if a.abs() + b.abs() < 2 { SAND } else { GLASS }, 2 if core => st(SAND, shape::SLAB), 4 if core => st(SAND, shape::SLAB), 2 | 4 | 5 if core => AIR, _ => GLASS });
            }
        }
    }
    for q in [-1, 1] {
        k.post(cx + q * 2, 3, 22, 26, st(GILT, shape::POST));
        for (i, (low, top)) in [(24, 25), (23, 26), (24, 27), (22, 28), (24, 29), (23, 29), (25, 29), (24, 28), (27, 27)].into_iter().enumerate() {
            let x = cx + q * (3 + i as i32);
            k.post(x, 3, low, top, if i % 2 == 0 { GOLD } else { GILT });
            if top - low > 2 {
                k.post(x, 2, top - 1, top, GILT);
            }
        }
    }
    for q in [-1.0, 1.0] {
        for z in [12.0, 26.0] {
            k.prop(p::BENCH, cx as f32 + 0.5 + q * 2.6, 1.0, z, if q > 0.0 { 3.0 } else { 1.0 });
        }
        k.prop(p::STREET_LAMP, cx as f32 + 0.5 + q * 5.0, 1.0, 0.6, 0.0);
    }
    k.bench(ST_BOARD, cx - 2, 1, end + 2, N);
    k.place("department", (cx - 3, 4, cx + 3, end), 1);
    k.sign(cx, 11, 1, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([1, 0, 2], [w - 1, 12, d - 2], 0.0, wall, ROOF_ZINC, true);
    k.far([cx - 6, 12, 4], [cx + 7, 17, end + 3], 0.4, GLASS, GLASS, false);
    k.far([cx - 9, 12, 2], [cx + 10, 20, 4], 0.5, trim, trim, false);
}

fn carousel(k: &mut Work) {
    k.sheet(24, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let rich = k.o.tier >= 2;
    k.disc(fx, fz, 11.4, 0, if rich { PLAZA } else { PAVER_WARM });
    k.disc(fx, fz, 8.4, 0, BLACK_MARBLE);
    for i in 0..60 {
        let (x, z) = spot(fx, fz, i as f32 / 60.0, 8.9);
        k.soft(x, 1, z, st(WROUGHT, shape::PANE));
        if i % 6 == 3 {
            k.soft(x, 2, z, st(LAMP_WARM, shape::POST));
        }
    }
    // all of it goes round: the boards, the glass, the roof, and what one sits on
    let (red, white) = [(AWNING_RED, SAILCLOTH), (AWNING_GREEN, SAILCLOTH), (AWNING_INDIGO, SAILCLOTH)][k.r.below(3)];
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -8..=8i16 {
        for z in -8..=8i16 {
            let q = (x as f32).hypot(z as f32);
            if q > 8.3 {
                continue;
            }
            let slice = ((z as f32).atan2(x as f32) / TAU * 16.0).floor() as i32;
            let m = if slice.rem_euclid(2) == 0 { red } else { white };
            if q <= 7.6 {
                b.push(([x, 0, z], st(if q > 6.8 { GILT } else { HERRING_OAK }, shape::SLAB)));
            }
            // the tent, up to its point
            let h = 7.5 + 4.2 * (1.0 - q / 8.4).powf(0.8);
            let (y, half) = (h.floor() as i16, h.fract() >= 0.5);
            let low = (7.5 + 4.2 * (1.0 - (q + 1.0).min(8.4) / 8.4).powf(0.8)).floor() as i16;
            for yy in low.min(y - 1).max(6)..y {
                // (a string of bulbs up every other seam)
                let seam = (x == 0 || z == 0 || x.abs() == z.abs()) && q > 1.0;
                b.push(([x, yy, z], if seam && yy == y - 1 && (q as i32) % 2 == 0 { LAMP_WARM } else { m }));
            }
            if half {
                b.push(([x, y, z], st(m, shape::SLAB)));
            }
            if q > 7.4 {
                b.push(([x, 6, z], if slice.rem_euclid(2) == 0 { FRIEZE_GOLD } else { MEDALLION }));
                b.push(([x, 5, z], if (x + z) % 2 == 0 { st(LAMP_WARM, shape::SLAB_TOP) } else { st(m, shape::SLAB_TOP) }));
            }
            // glass round the engine, so that everybody can see themselves going by
            if q <= 1.9 {
                for y in 1..=6 {
                    b.push(([x, y, z], if q < 1.0 { PIPES_BRASS } else if y == 1 || y == 6 { GILT } else if (x + z) % 2 == 0 { MEDALLION } else { GLASS_FROST }));
                }
            }
        }
    }
    b.push(([0, 11, 0], GOLD));
    b.push(([0, 12, 0], st(GOLD, shape::THIN)));
    let coats = [ASHLAR_WHITE, BLACK_MARBLE, SIDING_BLUE, CHERRY, SIDING_RED, GILT, SIDING_TEAL];
    for i in 0..8 {
        let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
        let (x, z) = ((s * 5.4).round() as i16, (-c * 5.4).round() as i16);
        for y in 1..=6 {
            b.push(([x, y, z], st(BRASS, shape::THIN)));
        }
        // they face the way they are going. The eighth has been covered with a cloth
        let (fx, fz) = ((c * 1.2).round() as i16, (s * 1.2).round() as i16);
        let up = 1 + (i % 2) as i16;
        let m = if i == 5 { BIO_HIDE } else { coats[i % 7] };
        let along = if fx.abs() >= fz.abs() { (fx.signum(), 0) } else { (0, fz.signum()) };
        let dir = match along { (1, _) => E, (-1, _) => W, (_, 1) => S, _ => N } as u16;
        b.push(([x, up + 1, z], m));
        b.push(([x - along.0, up + 1, z - along.1], st(m, shape::STAIR_TOP + dir)));
        b.push(([x + along.0, up + 1, z + along.1], st(m, shape::STAIR_TOP + (dir + 2) % 4)));
        b.push(([x + along.0, up + 2, z + along.1], if i == 5 { st(SAILCLOTH, 0) } else { m }));
        b.push(([x + along.0 * 2, up + 2, z + along.1 * 2], st(if i == 5 { SAILCLOTH } else { m }, shape::SLAB)));
        b.push(([x, up + 2, z], st([CARPET_RED, CARPET_BLUE][i % 2], shape::CARPET)));
        for t in [-1i16, 1] {
            b.push(([x + along.0 * t, up, z + along.1 * t], st(m, shape::THIN)));
        }
    }
    k.mover(v(fx + 0.5, 1.02, fz + 0.5), Motion::Spin { axis: 1, rate: 0.035 }, b);
    // where one pays, and the organ that plays when nobody has
    let (bx, bz) = (cx - 8, cz - 8);
    k.fill((bx - 1, 0, bz - 1), (bx + 1, 0, bz + 1), TILE_CHECK);
    for (a, c) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.post(bx + a, bz + c, 1, 3, st(BRASS, shape::THIN));
    }
    k.bench(ST_REGISTER, bx, 1, bz - 1, N);
    k.prop(p::BAR_STOOL, bx as f32 + 0.5, 1.0, bz as f32 + 0.6, 0.0);
    // a small tent of the same cloth over it
    for (y, e) in [(4, 2), (5, 1), (6, 0)] {
        for x in -e..=e {
            for z in -e..=e {
                let m = if (x + z) % 2 == 0 { red } else { white };
                k.put(bx + x, y, bz + z, if e == 2 && (i32::abs(x) == 2 || i32::abs(z) == 2) { st(m, shape::SLAB_TOP) } else { m });
            }
        }
    }
    k.put(bx, 7, bz, st(GOLD, shape::THIN));
    k.put(bx, 3, bz, st(LANTERN, 1));
    let (ox, oz) = (cx + 8, cz + 8);
    k.fill((ox - 1, 1, oz + 1), (ox + 1, 4, oz + 1), PANEL_WHITE);
    for x in ox - 1..=ox + 1 {
        for y in 2..=4 + (x == ox) as i32 {
            k.put(x, y, oz + 1, PIPES_BRASS);
        }
    }
    k.put(ox, 6, oz + 1, st(GILT, shape::SLAB));
    k.bench(ST_STAGE, ox, 1, oz, N);
    for (i, a) in [0.05f32, 0.25, 0.32, 0.5, 0.68, 0.75, 0.95].into_iter().enumerate() {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 10.6);
        if i % 2 == 1 || i == 2 || i == 4 {
            k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
        } else {
            k.prop(p::STREET_LAMP, x, 1.0, z, 0.0);
        }
    }
    for (x, z) in [(1, 21), (21, 1)] {
        k.put(x, 0, z, GRASS);
        k.put(x, 1, z, HEDGE);
        k.tree(Tree::Bloom, x, 2, z);
    }
    k.place("arcade", (cx - 10, cz - 10, cx + 10, cz + 10), 1);
    k.entry(cx, 0);
    k.far([cx - 7, 0, cz - 7], [cx + 8, 7, cz + 8], 0.0, red, white, false);
    k.far([cx - 8, 7, cz - 8], [cx + 9, 12, cz + 9], 0.9, red, red, false);
}

fn iron_lift(k: &mut Work) {
    // it was built to reach a street on the hill. The street is not there any more
    k.sheet(66, 4);
    let (cx, cz) = (k.w / 2, 9);
    let top = 40;
    let (iron, gold) = (if k.o.tier >= 2 { ROOF_PATINA } else { k.pick(&[STEEL_DARK, RIVETED]) }, if k.o.tier >= 2 { GILT } else { BRASS });
    let (_, base, trim) = stone(k);
    let r = 4;
    k.floor((0, 0, k.w - 1, k.d - 1), 0, |x, z| if (x - cx).abs().max((z - cz).abs()) == 6 { BLACK_MARBLE } else { PAVER_WARM });
    k.floor((cx - r, cz - r, cx + r, cz + r), 0, |x, z| if (x + z) % 2 == 0 { TILE_CHECK } else { MARBLE });
    // four stages of iron arches, each a little finer than the last
    for f in 0..4 {
        let y = f * 10;
        for (a, b) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
            k.post(cx + a, cz + b, y, y + 9, iron);
            k.put(cx + a, y + 1, cz + b, if f == 0 { base } else { iron });
            k.put(cx + a, y + 8, cz + b, LAMP_WARM);
            // a finial at every corner, standing out
            for (ox, oz) in [(a.signum(), 0), (0, b.signum())] {
                k.post(cx + a + ox, cz + b + oz, y, y + 7, st(iron, shape::POST));
                k.put(cx + a + ox, y + 8, cz + b + oz, st(iron, shape::STAIR_TOP + if ox != 0 { if ox > 0 { W } else { E } } else if oz > 0 { N } else { S } as u16));
                k.put(cx + a + ox, y + 9, cz + b + oz, st(gold, shape::THIN));
            }
        }
        for dir in 0..4usize {
            let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
            let at = |s: i32, h: i32| (cx + dx * r + sx * s, y + h, cz + dz * r + sz * s);
            for s in -r + 1..r {
                // two lancets to a side and a round light over them
                let t = ((s.abs() - 2).abs()).min(2);
                let head = [8, 7, 0][t as usize];
                for h in 1..=9 {
                    let q = at(s, h);
                    let m = if s == 0 && h < 8 { if f == 0 && dir == N { AIR } else { st(iron, shape::POST) } } else if h == 9 { iron } else if h > head.max(1) && t < 2 || h == 8 { st(WROUGHT, shape::PANE) } else { AIR };
                    k.put(q.0, q.1, q.2, m);
                }
                if f > 0 {
                    let q = at(s, 1);
                    k.put(q.0, q.1, q.2, st(WROUGHT, shape::PANE));
                }
                let q = at(s, 9);
                k.put(q.0 + dx, q.1, q.2 + dz, st(gold, shape::PLATE + (dir as u16 + 2) % 4));
            }
        }
        if f > 0 {
            // a landing outside the stair on every stage
            k.ring(cx as f32, cz as f32, 2.4, 6.0, y, AIR);
            for z in cz - r..=cz + r {
                for x in cx - r..=cx + r {
                    if (x - cx).abs().max((z - cz).abs()) >= 3 {
                        k.put(x, y, z, if (x - cx).abs().max((z - cz).abs()) == r { iron } else { GRATE });
                    }
                }
            }
        }
    }
    // it stands on four feet set wide, and an arch from each to the next
    let foot = |a: f32, b: f32, y: f32| v(cx as f32 + 0.5 + a, y, cz as f32 + 0.5 + b);
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        k.curve(&[(foot(a * 7.0, b * 7.0, 0.5), 0.95), (foot(a * 6.2, b * 6.2, 3.0), 0.8), (foot(a * 5.4, b * 5.4, 6.5), 0.7), (foot(a * 4.8, b * 4.8, 11.0), 0.6)], iron);
        k.fill((cx + (a * 7.0) as i32 - 1, 0, cz + (b * 7.0) as i32 - 1), (cx + (a * 7.0) as i32 + 1, 0, cz + (b * 7.0) as i32 + 1), base);
        k.put(cx + (a * 7.0) as i32, 1, cz + (b * 7.0) as i32, base);
        // (from this foot to the one sunwise of it)
        let (c, d) = (-b, a);
        let arch: Vec<(Vec3, f32)> = (0..=8).map(|i| {
            let t = i as f32 / 4.0 - 1.0;
            let far = 5.0 + 1.6 * t * t;
            let (m, s) = (((a + c) * 0.5, (b + d) * 0.5), ((c - a) * 0.5, (d - b) * 0.5));
            (foot(m.0 * far + s.0 * t * 6.4, m.1 * far + s.1 * t * 6.4, 9.2 - 6.0 * t * t), 0.5)
        }).collect();
        k.curve(&arch, gold);
    }
    // the café at the top of it
    let e = 6;
    k.floor((cx - e, cz - e, cx + e, cz + e), top, |x, z| if (x - cx).abs().max((z - cz).abs()) == e { iron } else { HERRING_OAK });
    for dir in 0..4usize {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        for s in -e..=e {
            for i in 1..=2 {
                // brackets under the overhang
                if s % 2 == 0 {
                    k.put(cx + dx * (r + i) + sx * s.clamp(-r, r), top - 3 + i, cz + dz * (r + i) + sz * s.clamp(-r, r), st(iron, shape::STAIR_TOP + (dir as u16 + 2) % 4));
                }
            }
            for h in 1..=4 {
                let q = (cx + dx * e + sx * s, top + h, cz + dz * e + sz * s);
                k.put(q.0, q.1, q.2, if s % 3 == 0 { st(iron, if s.abs() == e { shape::CUBE } else { shape::POST }) } else if h == 1 { st(WROUGHT, shape::PANE) } else if h == 4 { GLASS_AMBER } else { GLASS });
            }
            k.put(cx + dx * (e + 1) + sx * s, top + 5, cz + dz * (e + 1) + sz * s, st(gold, shape::STAIR_TOP + (dir as u16 + 2) % 4));
        }
    }
    k.floor((cx - e, cz - e, cx + e, cz + e), top + 5, |x, z| if (x - cx).abs().max((z - cz).abs()) < 3 { GLASS } else { COFFER_WHITE });
    k.drape((cx - e - 1, cz - e - 1, cx + e + 1, cz + e + 1), ROOF_ZINC, |x, z| {
        let m = (x - cx).abs().max((z - cz).abs());
        (m > 2).then(|| top as f32 + 6.0 + 9.0 * (1.0 - m as f32 / 7.6).powf(1.9))
    });
    k.put(cx, top + 7, cz, LAMP);
    // the wheel it all hangs from, in a frame of its own over the roof. It goes one way when the lift goes up, and back
    let hub = top + 17;
    for z in [-1.0f32, 1.0] {
        for x in [-1.0f32, 1.0] {
            k.limb(foot(x * 4.6, z * 3.0, top as f32 + 6.5), foot(0.0, z * 2.0, hub as f32 + 0.5), 0.75, 0.6, iron);
        }
        k.put(cx, hub, cz + z as i32 * 2, gold);
        k.put(cx, hub, cz + z as i32, st(iron, shape::BEAM_Z));
        k.post(cx, cz + z as i32 * 2, hub + 1, hub + 3, st(gold, shape::THIN));
    }
    let (every, rest, late) = (52.0, 0.14, 0.2);
    let mut b = vec![];
    for x in -7..=7i16 {
        for y in -7..=7i16 {
            let q = (x as f32).hypot(y as f32);
            let a = (x as f32).atan2(y as f32) / TAU * 8.0;
            let off = (a - a.round()).abs() / 8.0 * TAU * q;
            if (6.4..7.45).contains(&q) {
                b.push(([x, y, 0], if off < 0.5 { LAMP_WARM } else { gold }));
            } else if q < 1.5 {
                b.push(([x, y, 0], gold));
            } else if q < 6.4 && off < 0.5 {
                b.push(([x, y, 0], st(iron, shape::PANEL + S as u16)));
            }
        }
    }
    k.mover(foot(0.0, 0.0, hub as f32 + 0.5), Motion::Swing { axis: 2, far: 2.5, every, late: late + 0.75 }, b);
    // and what hangs at the other end of the ropes. One of the two weights has been let
    for q in [-1, 1] {
        let x = cx + q * 7;
        k.post(x, cz, 1, hub, CHAIN);
        k.floor((x - 1, cz - 1, x + 1, cz + 1), 0, |_, _| BLACK_MARBLE);
        for (a, c) in (-1..=1).flat_map(|t| [(-q * 2, t), (t, -2), (t, 2)]) {
            k.put(x + a, 1, cz + c, st(WROUGHT, shape::PANE));
        }
        let mut b = vec![];
        for a in -1..=1i16 {
            for c in -1..=1i16 {
                for y in 0..=4i16 {
                    let room = q > 0 && (1..=3).contains(&y);
                    // (a room with a way out on two sides: it comes down on whoever is under it, and they find themselves in it)
                    let m = if y == 0 || y == 4 { gold } else if !room { STEEL_DARK } else if a != 0 && c == 0 && y < 3 { AIR } else if a == 0 && c == 0 { if y == 3 { LAMP_WARM } else { AIR } } else if a == 0 || c == 0 { if y == 2 { GLASS_CURTAINED } else { PANEL_DARK } } else { PANEL_DARK };
                    b.push(([a, y, c], m));
                }
            }
        }
        b.push(([0, 5, 0], st(gold, shape::POST)));
        k.mover(foot(q as f32 * 7.0, 0.0, top as f32 - 8.0), Motion::Slide { axis: 4, far: top as f32 - 9.0, every, rest, late }, b);
    }
    // the stair round the shaft, and in the shaft the lift
    k.winding((cx, cz), 1, 0, top, iron, KEEP);
    for y in 1..top {
        for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            k.put(cx + a, y, cz + b, st(iron, shape::THIN));
        }
    }
    for (a, b) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        for y in [top + 1, top + 2] {
            k.put(cx + a, y, cz + b, st(WROUGHT, shape::PANE));
        }
    }
    k.floor((cx - 1, cz - 1, cx + 1, cz + 1), top + 4, |_, _| iron);
    let mut b = vec![];
    for x in -1..=1i16 {
        for z in -1..=1i16 {
            b.push(([x, 0, z], st(TEAK, shape::SLAB)));
            b.push(([x, 3, z], st(gold, shape::SLAB)));
            // (and open to the west, where one gets in, and at the top has the stair beside one)
            if (x == 0) != (z == 0) && x >= 0 {
                b.push(([x, 1, z], PANEL_DARK));
                b.push(([x, 2, z], GLASS_AMBER));
            }
        }
    }
    b.push(([0, 2, 0], st(LAMP_WARM, shape::CEIL)));
    for y in 4..=9 {
        b.push(([0, y, 0], CHAIN));
    }
    k.mover(v(cx as f32 + 0.5, 1.0, cz as f32 + 0.5), Motion::Slide { axis: 1, far: top as f32 - 5.0, every, rest, late }, b);
    // tables with a view, coffee, somebody to take the money
    let y = top + 1;
    k.bench(ST_ESPRESSO, cx + 3, y, cz + 5, N);
    k.bench(ST_REGISTER, cx + 1, y, cz + 5, N);
    k.put(cx + 2, y, cz + 5, st(DARK_OAK, shape::SLAB_TOP));
    for (x, z) in [(-4.4, -4.2), (4.4, -4.2), (-4.4, 0.0), (4.6, 0.4), (-4.4, 4.0)] {
        k.laid(p::TABLE, cx as f32 + 0.5 + x, y as f32, cz as f32 + 0.5 + z, 0.0, p::CHAIR, &[N, S], &[p::MUG, p::PASTRY]);
    }
    k.place("cafe", (cx - 5, cz - 5, cx + 5, cz + 5), y);
    // the footbridge, as far as it goes
    for z in cz + e..k.d {
        for x in cx - 1..=cx + 1 {
            k.put(x, top, z, iron);
            for h in 1..=3 {
                k.put(x, top + h, z, AIR);
            }
            if x != cx {
                k.put(x, top + 1, z, st(WROUGHT, shape::PLATE + if x > cx { E } else { W } as u16));
            }
        }
    }
    k.put(cx, top + 1, k.d - 1, st(BARS, shape::PLATE + S as u16));
    for q in [-1, 1] {
        k.put(cx + q * 2, top + 1, cz + 5, if q < 0 { AIR } else { st(DARK_OAK, shape::SLAB_TOP) });
        k.prop(p::STREET_LAMP, cx as f32 + 0.5 + q as f32 * 3.4, 1.0, 0.8, 0.0);
    }
    k.prop(p::TELESCOPE, cx as f32 - 3.4, y as f32, cz as f32 + 5.0, 2.0);
    k.put(cx, 8, cz - r - 1, st(gold, 0));
    let _ = trim;
    k.sign(cx, 9, cz - r - 1, N);
    k.entry(cx, 0);
    k.storeys = 5;
    k.far([cx - 5, 0, cz - 5], [cx + 6, 40, cz + 6], 0.0, iron, iron, true);
    k.far([cx - 6, 40, cz - 6], [cx + 7, 55, cz + 7], 0.6, iron, ROOF_ZINC, true);
}

fn puppets(k: &mut Work) {
    k.sheet(40, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (z0, z1) = (6, d - 3);
    let (x0, x1) = (cx - 7, cx + 7);
    let (red, white) = [(AWNING_RED, DAMASK_RED), (AWNING_INDIGO, DAMASK_BLUE), (AWNING_GREEN, DAMASK_GREEN)][k.r.below(3)];
    let eave = 14;
    k.floor((0, 0, w - 1, z0 - 1), 0, |x, z| if (x - cx).abs() < 2 { CARPET_RED } else if (x + z) % 2 == 0 { PAVER_WARM } else { PAVER });
    // a booth like the ones on the sands, only as big as a house
    k.fill((x0, 0, z0), (x1, 0, z1), HERRING_DARK);
    for y in 1..=eave {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let edge = x == x0 || x == x1 || z == z0 || z == z1;
                if edge {
                    k.put(x, y, z, if y == 1 { PANEL_DARK } else if y == eave { FRIEZE_GOLD } else { red });
                } else {
                    k.put(x, y, z, AIR);
                }
            }
        }
    }
    let _ = white;
    // the way in, under the little stage
    k.fill((cx - 2, 1, z0), (cx + 2, 4, z0), PANEL_DARK);
    k.fill((cx - 1, 1, z0), (cx, 2, z0), AIR);
    k.door(cx - 1, 1, z0, N, DOOR_GILT);
    k.door(cx, 1, z0, N, DOOR_GILT);
    k.fill((x0 + 1, 5, z0 - 2), (x1 - 1, 5, z0 - 1), HERRING_OAK);
    k.fill((x0, 5, z0 - 2), (x0, 13, z0), PANEL_WHITE);
    k.fill((x1, 5, z0 - 2), (x1, 13, z0), PANEL_WHITE);
    for x in x0..=x1 {
        k.put(x, 4, z0 - 2, st(GILT, shape::STAIR_TOP + S as u16));
        k.put(x, 13, z0 - 2, if (x - cx) % 2 == 0 { LAMP_WARM } else { FRIEZE_GOLD });
        k.put(x, 13, z0 - 1, GILT);
        k.put(x, 14, z0 - 2, st(GILT, shape::SLAB));
        // curtains, drawn back
        let a = (x - cx).abs();
        for y in 6..=12 {
            let drawn = a >= 6 || a >= 4 && y >= 9 || y >= 12 || a == 5 && y >= 7;
            if x > x0 && x < x1 {
                k.put(x, y, z0, BLACK_MARBLE);
                k.put(x, y, z0 - 1, if drawn { CARPET_RED } else { AIR });
            }
        }
    }
    for x in x0 + 2..=x1 - 2 {
        if (x - cx) % 3 == 0 {
            k.put(x, 6, z0 - 2, st(LAMP_WARM, shape::SLAB));
        }
    }
    // the roof, striped, with a point and a flag
    for z in z0 - 1..=z1 + 1 {
        for x in x0 - 1..=x1 + 1 {
            let t = (x - x0 + 1).min(x1 + 1 - x);
            let y = eave + 1 + t * 2 / 3;
            let m = if (z / 2) % 2 == 0 { DAMASK_RED } else { SAILCLOTH };
            let m = if red == AWNING_RED { m } else if m == DAMASK_RED { white } else { m };
            k.put(x, y, z, if t * 2 % 3 == 1 { st(m, shape::SLAB) } else { m });
            if (z == z0 || z == z1) && t > 0 {
                k.fill((x, eave + 1, z), (x, y - 1, z), red);
            } else if t * 2 % 3 != 1 {
                k.put(x, y - 1, z, m);
            }
        }
    }
    // whoever is working them
    for q in [-1.0f32, 1.0] {
        let palm = v(cx as f32 + 0.5 + q * 4.2, 26.4, z0 as f32 - 1.2);
        let skin = if k.o.tier >= 2 { ASHLAR_ROSE } else { PLASTER_PINK };
        k.ball(palm, v(2.3, 1.7, 2.0), skin);
        k.limb(palm + v(q * 1.0, 2.0, 1.6), palm + v(q * 2.6, 5.4, 4.0), 1.7, 2.3, BLACK_MARBLE);
        k.limb(palm + v(q * 0.8, 1.6, 1.2), palm + v(q * 1.1, 2.2, 1.6), 2.0, 2.0, ASHLAR_WHITE);
        for (i, a) in [-1.5f32, -0.5, 0.5, 1.5].into_iter().enumerate() {
            // fingers, each with a string on it
            let root = palm + v(a * 1.05, -0.9, -0.9);
            let tip = root + v(a * 0.15, -2.3 + (i % 2) as f32 * 0.6, -1.0);
            k.limb(root, root.lerp(tip, 0.55) + v(0.0, 0.2, -0.7), 0.62, 0.55, skin);
            k.limb(root.lerp(tip, 0.55) + v(0.0, 0.2, -0.7), tip, 0.55, 0.42, skin);
        }
        k.limb(palm + v(-q * 1.6, -0.3, -0.4), palm + v(-q * 2.9, -1.3, -1.0), 0.7, 0.5, skin);
        // the cross-bar, the strings, and who hangs on them
        let harl = if q < 0.0 { ROOF_HARLEQUIN } else { [DAMASK_GREEN, DAMASK_BLUE, DAMASK_GOLD][k.r.below(3)] };
        let mut b: Vec<([i16; 3], State)> = (-2..=2i16).map(|x| ([x, 0, 0], st(DARK_OAK, shape::BEAM_X))).collect();
        for (x, y1) in [(-2i16, -13i16), (0, -10), (2, -13)] {
            for y in y1..0 {
                b.push(([x, y, 0], st(SAILCLOTH, shape::THIN)));
            }
        }
        // hat, face, ruff, coat, hands, legs: one of them has been given a real one
        b.extend([([0, -10, 0], st(harl, shape::POST)), ([0, -11, 0], if q < 0.0 { MEDALLION } else { MEDALLION_DARK }), ([0, -12, 0], st(ASHLAR_WHITE, shape::SLAB_TOP)), ([0, -13, 0], harl), ([0, -14, 0], harl)]);
        b.extend([([-1, -13, 0], st(harl, shape::BEAM_X)), ([1, -13, 0], st(harl, shape::BEAM_X)), ([-2, -13, 0], st(PLASTER_PINK, shape::POST)), ([2, -13, 0], st(PLASTER_PINK, shape::POST))]);
        b.extend([([0, -15, 0], st(harl, shape::SLAB_TOP)), ([-1, -15, 0], st(harl, shape::POST)), ([1, -15, 0], st(harl, shape::POST)), ([-1, -16, 0], st(BLACK_MARBLE, shape::SLAB_TOP)), ([1, -16, 0], st(BLACK_MARBLE, shape::SLAB_TOP))]);
        k.mover(v(cx as f32 + 0.5 + q * 3.4, 23.2, z0 as f32 - 1.5), Motion::Swing { axis: 2, far: 0.13, every: 4.6 + q * 0.7, late: 0.2 + q * 0.2 }, b);
    }
    // the house: a stage at the end, chairs, and a front row that has been taken for years
    let y = 6;
    k.fill((x0 + 1, 1, z1 - 6), (x1 - 1, 1, z1 - 1), HERRING_OAK);
    for x in x0 + 1..=x1 - 1 {
        k.put(x, 1, z1 - 6, st(HERRING_OAK, shape::STAIR + S as u16));
        let a = (x - cx).abs();
        for h in 2..=9 {
            if a >= 5 || h >= 8 {
                k.put(x, h, z1 - 5, CARPET_RED);
            }
        }
        k.put(x, 10, z1 - 5, FRIEZE_GOLD);
        for h in 2..=9 {
            // a town by the sea, at night, and one window lit in it
            let roof = [5, 4, 6, 6, 4, 3, 5, 7, 5, 4, 4, 6, 5, 3][(x - x0) as usize % 14];
            let moon = ((x - cx - 2) as f32).hypot(h as f32 - 8.0) < 1.2;
            k.put(x, h, z1 - 1, if h < roof { if h == roof - 1 { ROOF_BLUE } else if x == cx + 3 && h == 3 { LAMP_WARM } else { PLASTER_TEAL } } else if moon { SNOW } else { DAMASK_BLUE });
        }
    }
    k.bench(ST_STAGE, cx - 2, 2, z1 - 3, N);
    k.bench(ST_STAGE, cx + 2, 2, z1 - 3, N);
    k.focus(cx, 2, z1 - 4, N);
    for (i, x) in (x0 + 2..=x1 - 2).enumerate() {
        if x == cx {
            continue;
        }
        k.prop(if i % 4 == 1 { p::DUMMY } else { p::STATUE }, x as f32 + 0.5, 1.0, z1 as f32 - 7.4, 2.0);
    }
    for (r, z) in (z0 + 2..z1 - 9).step_by(2).enumerate() {
        for x in x0 + 2..=x1 - 2 {
            if (x - cx).abs() > 0 && (x + r as i32) % 7 != 0 {
                k.prop(p::CHAIR, x as f32 + 0.5, 1.0, z as f32 + 0.6, 2.0);
                // there are strings over the seats, too. They stop well above one's head
                if (x + r as i32 * 2) % 3 == 0 {
                    k.fill((x, 5 + (x + z) % 3, z), (x, 14, z), st(SAILCLOTH, shape::THIN));
                }
            }
        }
    }
    // a gallery over the door for those with sixpence more
    k.fill((x0 + 1, y, z0 + 1), (x1 - 1, y, z0 + 3), HERRING_OAK);
    for x in x0 + 1..=x1 - 3 {
        k.put(x, y + 1, z0 + 3, st(WROUGHT, shape::PLATE + S as u16));
    }
    k.flight((x1 - 1, 1, z0 + 9), N, y, 1, DARK_OAK, KEEP);
    k.fill((x1 - 2, y + 1, z0 + 3), (x1 - 1, y + 3, z0 + 3), AIR);
    for x in (x0 + 2..x1 - 2).step_by(2) {
        k.prop(p::STOOL, x as f32 + 0.5, y as f32 + 1.0, z0 as f32 + 2.4, 2.0);
    }
    for z in [z0 + 6, z0 + 11] {
        k.prop(p::CHANDELIER, cx as f32 + 0.5, 11.4, z as f32 + 0.5, 0.0);
        k.put(cx, 13, z, CHAIN);
        k.put(cx, 14, z, CHAIN);
    }
    k.bench(ST_REGISTER, x0 + 1, 1, z0 + 2, E);
    k.place("auditorium", (x0 + 1, z0 + 1, x1 - 1, z1 - 7), 1);
    k.place("backstage", (x0 + 1, z1 - 5, x1 - 1, z1 - 1), 2);
    for x in [cx - 5, cx + 5] {
        k.prop(p::STREET_LAMP, x as f32 + 0.5, 1.0, 1.5, 0.0);
        k.prop(p::BENCH, x as f32 + 0.5 + if x < cx { -2.4 } else { 2.4 }, 1.0, 2.6, 0.0);
    }
    k.sign(cx, 4, z0 - 1, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([x0, 0, z0 - 1], [x1 + 1, eave, z1 + 1], 0.0, red, white, false);
    k.far([x0, eave, z0 - 1], [x1 + 1, eave + 6, z1 + 1], 0.7, white, white, false);
}

fn catacomb(k: &mut Work) {
    k.sheet(18, 14);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let deep = 10; // how many steps down
    let (_, base, trim) = stone(k);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if x == 0 || x == w - 1 || z == d - 1 { base } else if (x - cx).abs() < 3 { if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK } } else { GRAVEL });
    // above ground there is a little garden nobody has died of, with a railing
    for x in 0..w {
        for z in [0, d - 1] {
            if (x - cx).abs() > 2 || z > 0 {
                k.put(x, 1, z, st(WROUGHT, shape::PANE));
            }
        }
    }
    for z in 0..d {
        k.put(0, 1, z, st(WROUGHT, shape::PANE));
        k.put(w - 1, 1, z, st(WROUGHT, shape::PANE));
    }
    let (s0, s1) = (4, 4 + deep); // the steps
    // ribs over the steps, one behind another, each bigger than the last, and glass stretched between them
    let bone = if k.o.tier >= 1 { BIO_BONE } else { DEAD_LOG };
    for i in 0..5 {
        let z = s0 - 1 + i * 3;
        let big = 4.6 + i as f32 * 0.55;
        let c = v(cx as f32 + 0.5, 1.2, z as f32 + 0.5);
        for q in [-1.0f32, 1.0] {
            k.curve(&[(c + v(q * 2.6, 0.0, 0.0), 0.62), (c + v(q * (2.9 + i as f32 * 0.5), big * 0.55, 0.0), 0.55), (c + v(q * 1.9, big * 1.05, -0.2), 0.5), (c + v(q * 0.2, big * 1.18, -0.5), 0.45)], bone);
        }
    }
    let spine: Vec<(Vec3, f32)> = (0..6).map(|i| (v(cx as f32 + 0.5, 6.6 + i as f32 * 0.72 - if i == 5 { 2.2 } else { 0.0 }, s0 as f32 - 2.4 + i as f32 * 3.0), 0.75)).collect();
    k.curve(&spine, BIO_SPINE);
    for z in s0..s1 {
        for x in cx - 6..=cx + 6 {
            for y in 3..=9 {
                let i = (z - s0 + 1) as f32 / 3.0;
                let big = 4.6 + i * 0.55;
                let (a, b) = ((x as f32 - cx as f32) / (3.1 + i * 0.45), (y as f32 - 1.0) / (big * 1.16));
                let q = a.hypot(b);
                if (0.86..1.08).contains(&q) && k.free(x, y, z) && y > 3 {
                    k.put(x, y, z, GLASS_AMBER);
                }
            }
        }
    }
    // two lamps on stalks, that look at whoever is thinking about it
    for q in [-1, 1] {
        let x = cx + q * 4;
        k.fill((x, 1, 1), (x, 2, 1), ROOF_PATINA);
        k.put(x + q, 1, 1, st(ROOF_PATINA, shape::STAIR + if q > 0 { W } else { E } as u16));
        k.put(x, 1, 2, st(ROOF_PATINA, shape::STAIR + N as u16));
        k.post(x, 1, 3, 5, st(ROOF_PATINA, shape::POST));
        k.put(x, 6, 1, st(ROOF_PATINA, shape::STAIR_TOP + if q > 0 { E } else { W } as u16));
        k.put(x + q, 6, 1, st(ROOF_PATINA, shape::SLAB));
        k.put(x + q, 7, 1, st(ROOF_PATINA, shape::POST));
        k.put(x + q, 8, 1, st(ROOF_PATINA, shape::STAIR + if q > 0 { W } else { E } as u16));
        k.put(x, 8, 1, st(ROOF_PATINA, shape::SLAB_TOP));
        k.put(x, 7, 1, EMBER);
        k.put(x, 7, 0, st(LAMP_WARM, shape::PANEL + S as u16));
    }
    let (x0, x1, z0, z1) = (2, w - 3, s1, d - 3);
    // three vaults of them, laid like firewood, and between them people enjoying themselves
    let (floor, high) = (1 - deep, 6);
    k.fill((x0 - 1, floor - 1, z0 - 1), (x1 + 1, floor + high + 1, z1 + 1), BONE_BRICK);
    k.floor((x0, z0, x1, z1), floor - 1, |x, z| if (x + z) % 3 == 0 { TILE_SLATE } else { TILE_CHECK });
    for x in x0..=x1 {
        let bay = (x - x0) % 5;
        let up = high - 1 + [-1, 0, 1, 0, -1][bay as usize].min(0);
        for z in z0..=z1 {
            for y in 0..=up {
                k.put(x, floor + y, z, AIR);
            }
        }
    }
    let wall = |x: i32, y: i32, z: i32| if (y - floor) % 3 == 1 { SKULLS } else if (x + z) % 7 == 0 && (y - floor) % 3 == 2 { LAMP_WARM } else { BONE_BRICK };
    for y in floor..=floor + 4 {
        for z in z0 - 1..=z1 + 1 {
            for x in [x0 - 1, x1 + 1] {
                k.put(x, y, z, wall(x, y, z));
            }
        }
        for x in x0..=x1 {
            for z in [z0 - 1, z1 + 1] {
                if (x - cx).abs() > 2 || z > z0 {
                    k.put(x, y, z, wall(x, y, z));
                }
            }
        }
    }
    for x in [x0 + 5, x1 - 4] {
        // piers, and an arch from each to the next
        for z in (z0 + 1..z1).step_by(5) {
            for y in 0..=high - 2 {
                k.put(x - 1, floor + y, z, if y % 2 == 1 { SKULLS } else { BONE_BRICK });
            }
        }
    }
    // the way down
    k.fill((cx - 3, -deep, s0 - 1), (cx + 3, -1, s1 - 1), BONE_BRICK);
    for i in 0..deep {
        let z = s0 + i;
        for x in cx - 2..=cx + 2 {
            k.fill((x, -i + 1, z), (x, 0.max(-i + 4).min(2), z), AIR);
            for h in 1..=4 {
                k.put(x, -i + h, z, AIR);
            }
            k.put(x, -i, z, st(trim, shape::STAIR + N as u16));
        }
        if i % 3 == 1 {
            k.put(cx - 3, -i + 2, z, if i % 2 == 0 { LAMP_WARM } else { SKULLS });
            k.put(cx + 3, -i + 2, z, if i % 2 == 0 { SKULLS } else { LAMP_WARM });
        }
    }
    for z in s0..s1 {
        for x in cx - 2..=cx + 2 {
            if z < s0 + 6 {
                k.put(x, 0, z, if z == s0 { st(trim, shape::STAIR + N as u16) } else { AIR });
            }
        }
        for x in [cx - 3, cx + 3] {
            if z < s0 + 7 {
                k.put(x, 0, z, trim);
                k.soft(x, 1, z, BALUSTER);
            }
        }
    }
    for x in cx - 2..=cx + 2 {
        k.put(x, 1, s0 + 7, BALUSTER);
    }
    // the last grille is locked. There is a table laid on the other side of it
    k.fill((cx - 1, floor, z1 + 1), (cx + 1, floor + 2, z1 + 1), st(BARS, shape::PANE));
    k.fill((cx - 2, floor - 1, z1 + 2), (cx + 2, floor + 4, z1 + 2), SLATE_ROCK);
    k.fill((cx - 1, floor, z1 + 2), (cx + 1, floor + 2, z1 + 2), AIR);
    k.laid(p::SIDE_TABLE, cx as f32 + 0.5, floor as f32, z1 as f32 + 2.5, 0.0, p::STOOL, &[], &[p::GOBLET, p::CANDLES]);
    // the bar is along the west side
    for (i, b) in [ST_TAP, ST_TAP, ST_REGISTER].into_iter().enumerate() {
        let z = z0 + 2 + i as i32 * 3;
        k.bench(b, x0 + 2, floor, z, E);
        k.put(x0 + 2, floor, z + 1, st(DARK_OAK, shape::SLAB_TOP));
        k.put(x0 + 2, floor, z + 2, st(DARK_OAK, shape::SLAB_TOP));
        k.prop(p::BAR_STOOL, x0 as f32 + 4.2, floor as f32, z as f32 + 0.5, 3.0);
        k.prop(p::WINE_RACK, x0 as f32 + 0.3, floor as f32, z as f32 + 1.0, 1.0);
    }
    k.bench(ST_STOVE, x0, floor, z1, N);
    for (i, (x, z)) in [(cx, z0 + 3), (cx, z0 + 8), (cx, z1 - 2), (x1 - 2, z0 + 3), (x1 - 2, z0 + 8), (x1 - 2, z1 - 2)].into_iter().enumerate() {
        let on = [[p::GOBLET, p::CANDLES], [p::BOTTLE, p::GOBLET], [p::CANDLES, p::CHESS]][i % 3];
        k.laid(p::TABLE, x as f32 + 0.5, floor as f32, z as f32 + 0.5, 0.0, p::CHAIR, if i % 2 == 0 { &[N, S, E] } else { &[E, W, N] }, &on[..if i % 3 == 2 { 1 } else { 2 }]);
    }
    k.prop(p::PIANO, x1 as f32 - 0.4, floor as f32, z0 as f32 + 0.6, 2.0);
    // a chandelier made of what was to hand
    let mut b = vec![([0, 0, 0], st(BIO_BONE, shape::POST)), ([0, -1, 0], SKULLS), ([0, 1, 0], CHAIN)];
    for (a, c) in DIR {
        b.push(([a as i16, 0, c as i16], st(BIO_BONE, if a == 0 { shape::BEAM_Z } else { shape::BEAM_X })));
        b.push(([a as i16, 1, c as i16], st(LAMP_WARM, shape::THIN)));
    }
    k.mover(v(cx as f32 + 0.5, (floor + 4) as f32 + 0.6, (z0 + z1) as f32 * 0.5 + 0.5), Motion::Swing { axis: 0, far: 0.09, every: 5.5, late: 0.0 }, b);
    for (x, z) in [(x0 + 7, z0 + 5), (x1 - 2, z0 + 5), (x0 + 1, z0 + 6), (x0 + 7, z1 - 3), (x1 - 2, z1 - 3)] {
        k.put(x, floor + 4, z, st(LANTERN, 1));
    }
    k.place("tavern", (x0, z0, x1, z1), floor);
    // back upstairs: seats, two clipped trees, and a grating that sounds of music
    for q in [-1, 1] {
        k.put(cx + q * 7, 0, d - 6, GRASS);
        k.tree(Tree::Cypress, cx + q * 7, 1, d - 6);
        k.prop(p::BENCH, cx as f32 + 0.5 + q as f32 * 6.4, 1.0, 9.5, if q > 0 { 3.0 } else { 1.0 });
        k.put(cx + q * 7, 0, 3, GRASS);
        k.tree(Tree::Bloom, cx + q * 7, 1, 3);
    }
    k.fill((cx - 1, 0, d - 6), (cx + 1, 0, d - 5), GRATE);
    k.ring(cx as f32, d as f32 - 5.5, 1.6, 2.6, 1, st(trim, shape::SLAB));
    k.bench(ST_BOARD, cx + 3, 1, 1, N);
    k.sign(cx, 5, 1, N);
    k.entry(cx, 0);
    k.far([cx - 4, 0, 3], [cx + 5, 9, 14], 0.4, bone, GLASS_AMBER, false);
}

fn clocks(k: &mut Work) {
    k.sheet(46, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (wall, base, trim) = stone(k);
    let (x0, x1, z0, z1) = (cx - 6, cx + 6, 5, d - 3);
    k.family(if k.o.tier >= 2 { 0 } else { 1 });
    (k.s.wall, k.s.upper, k.s.gable, k.s.base) = (wall, wall, wall, base);
    k.floor((0, 0, w - 1, z0 - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { PAVER_WARM });
    let ys = vec![0, 6, 13, 19];
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 3, Roof::None)], ys, Front::Shop, "split:jeweller/6,workshop/4", "split:study/5,workshop/5", |s| s.sealed = true);
    let face = z0 - 1;
    // the front is a clock with a house behind it
    k.fill((x0, 6, face - 1), (x1, 22, z0), AIR);
    for y in 6..=22 {
        for x in x0..=x1 {
            let a = (x - cx).abs();
            let s = if a >= 5 { if y % 6 == 0 { trim } else { wall } } else if y < 11 { if a >= 4 { trim } else { AIR } } else if y == 11 || y == 22 { FRIEZE_GOLD } else { wall };
            k.put(x, y, z0, s);
            if a == 6 || a == 5 {
                k.put(x, y, face, if y == 6 { base } else if y == 21 { CAPITAL_GOLD } else if a == 6 { COLUMN } else { st(trim, shape::PANEL + S as u16) });
            }
        }
    }
    k.dial((cx, 17, face), N, 5, ASHLAR_WHITE, GILT, BLACK_MARBLE);
    k.about(cx as f32, 0.0, 5.0, 12, 0.0417, |c, x, z, _| if c.get(x, 17 + z, face) == GILT { c.put(x, 17 + z, face, LAMP_WARM) });
    k.put(cx, 17, face, GOLD);
    k.hands(v(cx as f32 + 0.5, 17.5, face as f32 - 0.4), N, 4, STEEL_DARK);
    for q in [-1, 1] {
        for (a, y) in [(5, 22), (4, 22), (3, 23), (2, 23), (1, 24), (0, 24)] {
            k.put(cx + q * a, y, face, trim);
            k.put(cx + q * a, y + 1, face, st(GILT, shape::SLAB));
        }
    }
    // below it a stage, two doors, and a turntable that goes through both
    k.fill((x0 + 1, 6, face - 1), (x1 - 1, 6, face), trim);
    for x in x0 + 1..=x1 - 1 {
        k.put(x, 5, face - 1, st(trim, shape::STAIR_TOP + S as u16));
        k.put(x, 7, face - 1, st(WROUGHT, shape::PANE));
        k.put(x, 11, face, st(GILT, shape::SLAB_TOP));
    }
    let zs = z0 + 1;
    k.fill((x0 + 2, 6, zs), (x1 - 2, 6, zs + 4), HERRING_DARK);
    k.fill((x0 + 2, 7, z0), (x1 - 2, 10, zs + 4), AIR);
    for x in x0 + 1..=x1 - 1 {
        for y in 7..=12 {
            k.put(x, y, zs + 5, DAMASK_RED);
            if y > 10 {
                k.fill((x, y, zs), (x, y, zs + 4), COFFER_BLUE);
            }
        }
    }
    for (x, c) in [(x0 + 1, W), (x1 - 1, E)] {
        let _ = c;
        k.fill((x, 7, zs), (x, 10, zs + 4), DAMASK_RED);
    }
    k.put(cx, 10, zs + 2, st(LAMP_WARM, shape::CEIL));
    let stage = |x: f32, y: f32, z: f32| x > x0 as f32 && x < x1 as f32 + 1.0 && (7.0..12.0).contains(&y) && z < zs as f32 + 6.0;
    k.c.rooms.retain(|r| !stage((r.x0 + r.x1) as f32 * 0.5, r.y as f32 + 0.1, (r.z0 + r.z1) as f32 * 0.5));
    k.c.props.retain(|q| !stage(q.pos[0], q.pos[1], q.pos[2]));
    // king, queen, soldier, bishop, thief, and the one who comes last and has no face on it
    let mut b = vec![];
    for x in -4..=4i16 {
        for z in -3..=3i16 {
            if (x as f32 / 4.3).hypot(z as f32 / 3.4) <= 1.0 {
                b.push(([x, 0, z], st(GILT, shape::CARPET)));
            }
        }
    }
    let coats = [DAMASK_GOLD, DAMASK_RED, DAMASK_BLUE, PANEL_WHITE, DAMASK_GREEN, BLACK_MARBLE];
    for (i, m) in coats.into_iter().enumerate() {
        let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
        let (x, z) = ((s * 3.0).round() as i16, (-c * 2.4).round() as i16);
        b.push(([x, 0, z], st(m, shape::POST)));
        b.push(([x, 1, z], st(m, if i == 5 { shape::POST } else { shape::WALL })));
        b.push(([x, 2, z], st(if i == 5 { STEEL_DARK } else { MEDALLION }, shape::POST)));
        b.push(([x, 3, z], if i == 5 { st(BLACK_MARBLE, shape::SLAB) } else if i < 2 { st(GOLD, shape::SLAB) } else { st(m, shape::THIN) }));
    }
    k.mover(v(cx as f32 + 0.5, 7.02, zs as f32 + 2.5), Motion::Spin { axis: 1, rate: 0.012 }, b);
    // the works behind the dial, where the customers can see what they are paying for
    // (and nobody has to climb through them to their chair)
    clear_out(k, v(x0 as f32 + 1.0, 14.0, zs as f32), v(x1 as f32, 19.0, zs as f32 + 5.0));
    k.fill((x0 + 1, 14, zs), (x1 - 1, 18, zs + 4), AIR);
    for (x, yy, z, r, rate, m) in [(cx - 3, 16, zs + 1, 2, 0.05, BRASS), (cx + 2, 16, zs + 1, 2, -0.05, COPPER), (cx - 3, 16, zs + 3, 1, 0.1, STEEL)] {
        k.gear(v(x as f32 + 0.5, yy as f32 + 0.5, z as f32 + 0.5), r, 2, rate, m, STEEL_DARK);
    }
    let bob: Vec<([i16; 3], State)> = (0..7i16).map(|q| ([0, -q, 0], st(BRASS, shape::THIN))).chain([([0, -7, 0], st(GOLD, shape::POST)), ([-1, -7, 0], st(GOLD, shape::PANEL + N as u16)), ([1, -7, 0], st(GOLD, shape::PANEL + N as u16)), ([0, -8, 0], st(GOLD, shape::SLAB_TOP))]).collect();
    k.mover(v(cx as f32 + 0.5, 25.5, z1 as f32 - 3.5), Motion::Swing { axis: 2, far: 0.3, every: 4.0, late: 0.0 }, bob);
    // light for people who work with a glass in one eye (the wall is two deep up there)
    for (y, high) in [(8, 3), (15, 3)] {
        for z in (z0 + 6..z1 - 1).step_by(3) {
            for (x, side) in [(x0, W), (x1, E)] {
                let o = x + DIR[side].0;
                k.fill((x, y, z), (x, y + high - 1, z), GLASS_AMBER);
                k.fill((o, y, z), (o, y + high - 1, z), AIR);
                k.put(o, y - 1, z, trim);
                k.put(o, y + high, z, FRIEZE);
            }
        }
        for x in [cx - 4, cx - 3, cx - 1, cx, cx + 1, cx + 3, cx + 4] {
            k.fill((x, y, z1), (x, y + high - 1, z1), GLASS_AMBER);
            k.fill((x, y, z1 + 1), (x, y + high - 1, z1 + 1), AIR);
            k.put(x, y - 1, z1 + 1, trim);
            k.put(x, y + high, z1 + 1, FRIEZE);
        }
    }
    // a second dial at the back, for the creditors
    k.dial((cx, 21, z1 + 1), S, 2, ASHLAR_WHITE, BRASS, BLACK_MARBLE);
    k.hands(v(cx as f32 + 0.5, 21.5, z1 as f32 + 2.2), S, 1, STEEL_DARK);
    // a green cap on it like the lid of a pocket watch, and somebody up there with a hammer
    let (rx, rz) = (cx as f32, (z0 + z1) as f32 * 0.5);
    k.fill((x0, 19, z0), (x1, 19, z1), HERRING_DARK);
    k.fill((cx - 1, 19, z1 - 5), (cx + 1, 19, z1 - 3), AIR);
    k.walls((x0, z0, x1, z1), 20, 22, wall);
    k.fill((x0 + 1, 20, z0 + 1), (x1 - 1, 22, z1 - 1), AIR);
    k.fill((x0, 23, z0), (x1, 23, z1), trim);
    for z in (z0 + 2..z1).step_by(3) {
        for x in [x0, x1] {
            k.put(x, 21, z, WINDOW);
        }
    }
    k.dome(rx, 24, rz, 6.4, 6, ROOF_PATINA, None);
    k.fill((cx - 2, 30, rz as i32 - 2), (cx + 2, 30, rz as i32 + 2), trim);
    for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        k.post(cx + a, rz as i32 + b, 31, 34, st(ROOF_PATINA, shape::POST));
    }
    cap(k, rx, rz, 3.4, ROOF_PATINA, |t| 35.0 + 4.6 * t.powf(1.6));
    k.put(cx, 39, rz as i32, st(GOLD, shape::THIN));
    k.put(cx, 34, rz as i32, LAMP_WARM);
    k.put(cx, 33, rz as i32, BRASS);
    k.put(cx, 32, rz as i32, st(BRASS, shape::STAIR_TOP + N as u16));
    let jack = vec![([0, 0, 0], st(STEEL_DARK, shape::POST)), ([0, 1, 0], st(DAMASK_RED, shape::POST)), ([0, 2, 0], st(MEDALLION, shape::POST)), ([1, 1, 0], st(STEEL_DARK, shape::BEAM_X)), ([1, 2, 0], st(IRON, shape::SLAB))];
    k.mover(v(cx as f32 - 1.0, 31.0, rz + 0.5), Motion::Swing { axis: 1, far: 0.5, every: 8.0, late: 0.0 }, jack);
    // tea is laid upstairs for four of his. One chair is always kept free
    k.laid(p::TABLE, cx as f32 + 0.5, 20.0, z0 as f32 + 4.0, 0.0, p::CHAIR, &[S], &[p::TEAPOT, p::TEACUP]);
    for (x, z, t) in [(-1.3, 4.0, 1.0), (1.4, 4.0, 3.0), (0.0, 2.7, 2.0)] {
        k.prop(p::DUMMY, cx as f32 + 0.5 + x, 20.0, z0 as f32 + z, t);
    }
    k.bench(ST_JEWELER, x1 - 1, 20, z1 - 2, W);
    k.prop(p::LONGCASE, x0 as f32 + 1.4, 20.0, z1 as f32 - 2.0, 1.0);
    k.prop(p::LONGCASE, x0 as f32 + 1.4, 20.0, z1 as f32 - 4.0, 1.0);
    // his stair goes over the door of the workshop below, and whatever stood at the foot of it has been moved
    let (sx, sz) = (x1 - 1, z0 + 6);
    clear_out(k, v(sx as f32 - 5.0, 14.0, sz as f32 - 1.0), v(sx as f32 + 1.0, 19.0, sz as f32 + 1.0));
    k.fill((sx - 5, 14, sz - 1), (sx, 18, sz), AIR);
    k.flight((sx, 14, sz), W, 6, 1, trim, KEEP);
    k.verge((sx - 5, sz - 1, sx, sz + 1), 20, WROUGHT);
    k.put(cx - 2, 22, z0 + 4, st(LANTERN, 1));
    k.place("workshop", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 20);
    k.prop(p::STREET_LAMP, x0 as f32 + 0.5, 1.0, 1.4, 0.0);
    k.prop(p::STREET_LAMP, x1 as f32 + 0.5, 1.0, 1.4, 0.0);
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([x0, 23, z0], [x1 + 1, 39, z1 + 1], 0.8, ROOF_PATINA, ROOF_PATINA, false);
}

fn hive(k: &mut Work) {
    k.sheet(42, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let (wall, base, trim) = match k.o.tier { 0 => (CRACKED_BRICK, BROWN_BRICK, BEAM), 1 => (PLASTER_CREAM, RED_BRICK, ASHLAR), _ => (BRICK_IVORY, RUSTIC, ASHLAR_WHITE) };
    let (storey, r, hall) = (5, 11.4f32, 4.7f32);
    k.disc(fx, fz, 13.4, 0, GRASS);
    k.floor((cx - 1, 0, cx + 1, cz - 11), 0, |_, _| PAVER_WARM);
    for f in 0..3 {
        let y = f * storey;
        k.disc(fx, fz, r, y, if f == 0 { TILE_CEMENT } else { OAK });
        k.drum(fx, fz, r, y + 1, y + storey - 1, wall);
        if f == 0 {
            k.ring(fx, fz, r - 1.0, r, 1, base);
        }
        // eight slices of cake round one stair
        for i in 0..8 {
            for step in 9..=22 {
                let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 8.0, step as f32 * 0.5);
                k.fill((x, y + 1, z), (x, y + storey - 1, z), k.s.inner);
            }
        }
        for z in cz - 6..=cz + 6 {
            for x in cx - 6..=cx + 6 {
                let q = ((x - cx) as f32).hypot((z - cz) as f32);
                if q <= hall + 1.0 {
                    k.fill((x, y + 1, z), (x, y + storey - 1, z), if q <= hall { AIR } else { k.s.inner });
                }
            }
        }
        for i in 0..8 {
            let a = i as f32 / 8.0;
            let (dx, dz) = out(0.0, 0.0, a, 1.0);
            // a way in, broad enough to be gone through on the slant
            for z in cz - 7..=cz + 7 {
                for x in cx - 7..=cx + 7 {
                    let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
                    if (4.0..=6.6).contains(&(px * dx + pz * dz)) && (px * dz - pz * dx).abs() < if i % 2 == 0 { 0.8 } else { 1.1 } {
                        k.fill((x, y + 1, z), (x, y + 3, z), AIR);
                    }
                }
            }
            if f == 0 && i == 0 {
                k.fill((cx - 1, 1, cz - 12), (cx + 1, 4, cz - 4), AIR);
                k.fill((cx - 1, 0, cz - 11), (cx + 1, 0, cz - 4), TILE_CHECK);
                continue;
            }
            // a window as wide as the slice, to the north if they are lucky
            for w1 in -5..=5i32 {
                let (x, z) = spot(fx, fz, a + w1 as f32 * 0.0095, r - 0.2);
                for h in 2..=storey - 1 {
                    if k.c.is_solid(x, y + h, z) {
                        k.put(x, y + h, z, if w1.abs() == 5 || h == storey - 1 && w1.abs() > 3 { trim } else { WINDOW });
                    }
                }
            }
            // a bed, an easel, something to keep the wine in. Somebody has turned all the easels to the wall
            let rooms = k.c.rooms.len();
            let yy = y as f32 + 1.0;
            let (sx, sz) = (dx.signum(), dz.signum());
            let far = |u: f32, v: f32| if i % 2 == 0 { (fx + 0.5 + dx * u - dz * v, fz + 0.5 + dz * u + dx * v) } else { (fx + 0.5 + sx * u, fz + 0.5 + sz * v) };
            let stuff = [p::SIDE_TABLE, p::TRUNK, p::BUCKET, p::BARREL][(i + f as usize) % 4];
            let set: [(u16, f32, f32, f32); 4] = if i % 2 == 0 {
                [(p::BED, 8.5, 1.9, a * 4.0), (p::EASEL, 9.2, -1.6, a * 4.0), (p::STOOL, 7.9, -1.6, a * 4.0), (stuff, 9.4, 0.4, a * 4.0)]
            } else {
                [(p::BED, 8.5, 5.0, if sx > 0.0 { 1.0 } else { 3.0 }), (p::EASEL, 5.0, 8.9, if sz > 0.0 { 2.0 } else { 0.0 }), (p::STOOL, 5.0, 7.8, if sz > 0.0 { 2.0 } else { 0.0 }), (stuff, 8.0, 7.0, 0.0)]
            };
            for (kind, u, v, dir) in set {
                let (x, z) = far(u, v);
                k.prop(kind, x, yy, z, dir);
            }
            let (lx, lz) = spot(fx, fz, a, 8.0);
            k.put(lx, y + storey - 1, lz, st(LANTERN, 1));
            k.place("studio", (lx - 2, lz - 2, lx + 2, lz + 2), y + 1);
            for q in &mut k.c.rooms[rooms..] {
                q.unit = 64 + (f as u16) * 8 + i as u16;
            }
        }
        k.ring(fx, fz, r, r + 0.8, y + storey, st(trim, shape::SLAB_TOP));
    }
    // and over them all one more, as high as a church, where they work when they are sure of nothing
    let top = storey * 3;
    k.disc(fx, fz, r, top, HERRING_OAK);
    let skep = |t: f32| top as f32 + 1.0 + 13.0 * t.powf(0.62);
    cap(k, fx, fz, 12.2, ROOF_ZINC, skep);
    for z in 0..k.d {
        for x in 0..k.w {
            for y in top + 1..top + 14 {
                // coiled, the way straw is
                if k.c.get(x, y, z) == ROOF_ZINC && (y - top) % 3 == 0 {
                    k.put(x, y, z, ROOF_PATINA);
                }
            }
        }
    }
    k.ring(fx, fz, r - 1.0, r, top + 1, base);
    for i in 0..8 {
        // eyes in it, all the way round
        let (sx, sz) = out(fx, fz, i as f32 / 8.0, 10.6);
        for (y, wide) in [(top + 2, 1.6), (top + 3, 1.9), (top + 4, 1.9), (top + 5, 1.3)] {
            for z in 0..k.d {
                for x in 0..k.w {
                    let far = (x as f32 - fx).hypot(z as f32 - fz);
                    if (x as f32 - sx).hypot(z as f32 - sz) <= wide && k.c.is_solid(x, y, z) {
                        k.put(x, y, z, if far > 7.6 { WINDOW } else { AIR });
                    }
                }
            }
        }
    }
    k.snail((fx, fz), (0.8, 2.4), (0, top), 0.5, 6.0, if k.o.tier == 0 { SPRUCE } else { DARK_OAK }, WROUGHT);
    k.post(cx, cz, 1, top + 1, st(trim, shape::POST));
    for y in top + 10..=top + 14 {
        k.disc(fx, fz, 1.7, y, AIR);
    }
    for y in top + 11..=top + 15 {
        k.ring(fx, fz, 1.7, 2.7, y, if y == top + 15 || y == top + 11 { trim } else { WINDOW });
    }
    cap(k, fx, fz, 3.4, ROOF_ZINC, |t| top as f32 + 16.0 + 3.6 * t.powf(1.3));
    k.post(cx, cz, top + 19, top + 21, st(GILT, shape::THIN));
    k.hang(cx, top + 15, cz, 4, st(LANTERN, 1));
    // twelve of them round one chair. All twelve have painted somebody sitting in it, and it is the same person
    for i in 0..12 {
        let (x, z) = out(fx + 0.5, fz + 0.5, (i as f32 + 0.5) / 12.0, 8.4);
        k.prop(if i % 4 == 3 { p::PAINTING } else { p::EASEL }, x, top as f32 + if i % 4 == 3 { 1.6 } else { 1.0 }, z, (i as f32 + 0.5) / 3.0 + if i % 4 == 3 { 2.0 } else { 0.0 });
        let (x, z) = out(fx + 0.5, fz + 0.5, (i as f32 + 0.5) / 12.0, 6.6);
        if i % 4 != 3 && i % 3 != 1 {
            k.prop(p::STOOL, x, top as f32 + 1.0, z, (i as f32 + 0.5) / 3.0);
        }
    }
    k.place("studio", (cx - 7, cz - 7, cx + 7, cz + 7), top + 1);
    // two stone women hold up the door. Neither of them was finished
    for q in [-1, 1] {
        let x = cx + q * 2;
        k.fill((x, 1, cz - 12), (x, 4, cz - 11), base);
        k.put(x, 2, cz - 12, st(ASHLAR_WHITE, shape::POST));
        k.put(x, 3, cz - 12, if q < 0 { MEDALLION } else { ASHLAR_WHITE });
        k.put(x, 1, cz - 12, ASHLAR_WHITE);
    }
    k.fill((cx - 2, 5, cz - 12), (cx + 2, 5, cz - 11), trim);
    k.put(cx, 6, cz - 12, st(trim, shape::SLAB));
    k.put(cx, 4, cz - 11, st(LANTERN, 1));
    // a figurehead over it: a bird, or it was going to be one
    k.limb(v(fx + 0.5, 6.6, fz - 11.2), v(fx + 0.5, 9.4, fz - 12.2), 0.9, 0.7, ASHLAR_WHITE);
    k.put(cx, 9, cz - 13, st(GILT, shape::STAIR_TOP + S as u16));
    for q in [-1, 1] {
        for i in 1..=3 {
            k.fill((cx + q * i, 7 + i, cz - 11), (cx + q * i, 8 + i + (i > 1) as i32, cz - 11), st(ASHLAR_WHITE, shape::PANEL + S as u16));
        }
    }
    // the garden: things that did not work
    let (w, d) = (k.w as f32, k.d as f32);
    for (kind, x, z, dir) in [(p::BUST, w - 2.0, 2.0, 0.5), (p::STATUE, w - 2.0, d - 2.0, 1.6), (p::STATUE, 2.0, d - 2.0, 3.1), (p::BENCH, w - 4.5, d - 1.5, 0.0), (p::BENCH, 4.5, d - 1.5, 0.0), (p::BUST, w - 4.6, 1.5, 0.0)] {
        k.prop(kind, x, 1.0, z, dir);
    }
    let b = vec![([0, 0, 0], st(STEEL_DARK, shape::THIN)), ([1, 0, 0], st(SIDING_RED, shape::PLATE + N as u16)), ([-1, 0, 0], st(SIDING_BLUE, shape::PLATE + N as u16)), ([0, 1, 0], st(SIDING_YELLOW, shape::SLAB)), ([0, 1, 1], st(SIDING_TEAL, shape::PLATE + W as u16))];
    k.post(3, 3, 1, 4, st(STEEL_DARK, shape::THIN));
    k.mover(v(3.5, 5.0, 3.5), Motion::Wind { axis: 1, rate: 0.18 }, b);
    k.meadow((0, 0, k.w - 1, k.d - 1), 1, 0.25, &[SHORT_GRASS, TALL_GRASS, POPPY, DAISY, THISTLE]);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 10, 0, cz - 10], [cx + 11, top, cz + 11], 0.0, wall, ROOF_ZINC, true);
    k.far([cx - 11, top, cz - 11], [cx + 12, top + 14, cz + 12], 0.6, ROOF_ZINC, ROOF_ZINC, true);
}

fn glass_chapel(k: &mut Work) {
    k.sheet(58, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (wall, base, trim) = if k.o.tier >= 2 { (ASHLAR, RUSTIC, ASHLAR_WHITE) } else { (LIMESTONE_BRICK, STONE_BRICK, ASHLAR) };
    let half = 5;
    let (z0, z1) = (5, d - 9); // the straight part; after it the wall goes round
    let (up, eave) = (6, 21);
    let inside = |x: i32, z: i32, r: f32| if z <= z1 { ((x - cx).abs() as f32) <= r } else { ((x - cx) as f32).hypot((z - z1) as f32) <= r + 0.3 };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 5 == 0 { PAVER_DARK } else { PAVER });
    let (outer, inner) = (half as f32 + 1.0, half as f32);
    // below, a low blue room for the household. Above, only windows
    for z in z0..d - 1 {
        for x in 0..w {
            if !inside(x, z, outer) {
                continue;
            }
            let skin = !inside(x, z, inner) || z == z0;
            // where one is along the wall
            let along = if z <= z1 { z - z0 } else { ((((x - cx) as f32).atan2((z - z1) as f32).abs() / TAU * 4.0) * 9.0) as i32 + 1 };
            let pier = along % 3 == 0;
            for y in 0..=eave {
                let s = if y == 0 { if skin { base } else { TILE_STAR } } else if y == up { if skin { trim } else if (x + z) % 2 == 0 { TILE_CEMENT } else { MARBLE } } else if skin {
                    if z == z0 { wall } else if y < up { if pier { wall } else if y == 3 { STAINED } else { base } } else if y == eave || y == up + 1 { trim } else if pier { wall } else { STAINED }
                } else if y == up - 1 { COFFER_BLUE } else if y < up && y > 0 || y > up { AIR } else { continue };
                k.put(x, y, z, s);
            }
            // piers stand out from the wall, and climb past the roof
            if skin && pier && z > z0 {
                let (ox, oz) = if z <= z1 { ((x - cx).signum(), 0) } else { let (a, b) = ((x - cx) as f32, (z - z1) as f32); if a.abs() > b.abs() { (a.signum() as i32, 0) } else { (0, 1) } };
                let edge = !inside(x + ox, z + oz, outer);
                if edge {
                    for y in 0..=eave + 1 {
                        k.put(x + ox, y, z + oz, if y == up || y == eave - 4 { trim } else { wall });
                    }
                    k.put(x + ox, eave + 2, z + oz, st(trim, shape::POST));
                    k.put(x + ox, eave + 3, z + oz, st(GILT, shape::THIN));
                }
            }
        }
    }
    // every window tells a year. The one nearest the altar is still blank
    for z in z0 + 1..=z1 {
        if (z - z0) % 3 != 0 {
            for x in [cx - 6, cx + 6] {
                k.put(x, eave - 1, z, GLASS_LANCET);
                k.put(x, up + 2, z, GLASS_LANCET);
            }
        }
    }
    for x in cx - 1..=cx + 1 {
        for y in up + 2..eave {
            for z in z1 + 5..=z1 + 7 {
                if k.c.get(x, y, z) == STAINED {
                    k.put(x, y, z, GLASS_FROST);
                }
            }
        }
    }
    // the front: a porch on two levels, and a rose
    for x in cx - 6..=cx + 6 {
        for y in eave..eave + 10 {
            if (x - cx).abs() <= 6 - (y - eave) * 2 / 3 {
                k.put(x, y, z0, wall);
            }
        }
    }
    // crockets up both slopes, a little rose, and a row of kings under it with their heads left off
    for i in 0..10 {
        let a = 6 - i * 2 / 3;
        for q in [-1, 1] {
            k.put(cx + q * a, eave + i, z0 - 1, st(if i % 3 == 0 { GILT } else { trim }, shape::PANEL + S as u16));
            if i % 3 == 1 {
                k.put(cx + q * (a + 1), eave + i, z0, st(trim, shape::STAIR + if q > 0 { W } else { E } as u16));
            }
        }
    }
    k.put(cx, eave + 10, z0, st(GILT, shape::POST));
    k.put(cx, eave + 11, z0, st(GILT, shape::THIN));
    for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        k.put(cx + a, eave + 5 + b, z0, if a == 0 && b == 0 { GLASS_ROSE } else { GLASS_AMBER });
    }
    for x in cx - 5..=cx + 5 {
        let a = (x - cx).abs();
        k.put(x, eave, z0 - 1, st(trim, shape::SLAB_TOP));
        k.put(x, eave + 1, z0 - 1, if a % 2 == 0 { st(ASHLAR_WHITE, shape::POST) } else { st(trim, shape::PANEL + S as u16) });
        k.put(x, eave + 2, z0 - 1, if a % 2 == 0 && a != 4 { st(ASHLAR_WHITE, shape::POST) } else { AIR });
    }
    for a in -4..=4i32 {
        for b in -4..=4i32 {
            let q = (a as f32).hypot(b as f32);
            if q <= 4.3 {
                k.put(cx + a, 16 + b, z0, if q > 3.5 { trim } else if q < 0.8 { GLASS_ROSE } else if (a == 0 || b == 0 || a.abs() == b.abs()) && q > 1.2 { GLASS_AMBER } else { STAINED });
                if q > 3.5 {
                    k.put(cx + a, 16 + b, z0 - 1, st(trim, shape::PANEL + S as u16));
                }
            }
        }
    }
    for x in cx - 5..=cx + 5 {
        for z in z0 - 3..z0 {
            k.put(x, up, z, trim);
            if (x - cx).abs() % 5 == 0 && z == z0 - 3 || (x - cx).abs() == 2 && z == z0 - 3 {
                k.post(x, z, 1, up - 1, COLUMN);
                k.put(x, up - 1, z, CAPITAL);
                k.post(x, z, up + 1, up + 4, st(trim, shape::POST));
            }
            k.put(x, up + 5, z, if z == z0 - 3 { FRIEZE } else { COFFER_BLUE });
        }
        k.put(x, up + 1, z0 - 3, if (x - cx).abs() % 5 == 0 || (x - cx).abs() == 2 { k.c.get(x, up + 1, z0 - 3) } else { BALUSTER });
        k.put(x, up + 6, z0 - 3, st(GILT, shape::SLAB));
    }
    for y in [0, up] {
        for x in [cx - 1, cx] {
            k.gap((x, y + 1, z0), N, 1, 2);
            k.door(x, y + 1, z0, N, if y == 0 { DOOR_DARK } else { DOOR_GILT });
            k.put(x, y + 3, z0, MEDALLION);
        }
    }
    // a stair in a turret on either side
    for q in [-1, 1] {
        let (tx, tz) = (cx + q * 8, z0 - 1);
        let (fx, fz) = (tx as f32, tz as f32);
        k.drum(fx, fz, 3.2, 1, up + 7, wall);
        k.disc(fx, fz, 3.2, 0, base);
        k.ring(fx, fz, 2.6, 3.2, up, trim);
        k.snail((fx, fz), (0.8, 2.0), (0, up), if q > 0 { 0.75 } else { 0.25 }, 6.0, trim, AIR);
        k.post(tx, tz, 1, up + 6, trim);
        k.disc(fx, fz, 2.4, up + 6, COFFER_BLUE);
        k.put(tx - 1, up + 5, tz - 1, st(LANTERN, 1));
        cap(k, fx, fz, 3.7, ROOF_SLATE, |t| up as f32 + 8.0 + 10.0 * t.powf(1.15));
        k.post(tx, tz, up + 18, up + 19, st(GILT, shape::THIN));
        for y in [3, 9] {
            k.put(tx, y, tz - 3, WINDOW);
            k.put(tx, y + 1, tz - 3, WINDOW);
            k.put(tx + q * 3, y, tz, WINDOW);
        }
        // in from the porch below, and out to it above
        for y in [1, up + 1] {
            k.fill((tx - q * 3, y, tz), (tx - q * 3, y + 2, tz), AIR);
            k.fill((tx - q * 2, y, tz), (tx - q * 2, y + 2, tz), AIR);
        }
    }
    // the roof, and on the roof a needle
    for z in z0 - 1..=z1 + 6 {
        for x in cx - 7..=cx + 7 {
            let a = (x - cx).abs() as f32;
            let far = if z <= z1 { a } else { a.hypot((z - z1) as f32) };
            if far > 7.2 || z < z0 {
                continue;
            }
            let h = eave as f32 + 1.0 + (7.2 - far) * 1.5;
            for y in eave + 1..=h as i32 {
                let low = eave as f32 + 1.0 + (6.0 - far) * 1.5;
                if (y as f32) > low - 1.6 {
                    k.put(x, y, z, if z == z0 { wall } else { ROOF_SLATE });
                }
            }
        }
    }
    for z in z0..=z1 {
        k.put(cx, eave + 12, z, st(GILT, if z % 2 == 0 { shape::POST } else { shape::SLAB }));
    }
    let sz = (z0 + z1) / 2 + 1;
    for y in eave + 9..eave + 18 {
        k.ring(cx as f32, sz as f32, 0.9, 2.3, y, if y < eave + 12 { ROOF_SLATE } else if y % 3 == 0 { GILT } else { AIR });
        for (a, b) in [(-1, -2), (1, -2), (-2, -1), (-2, 1), (2, -1), (2, 1), (-1, 2), (1, 2)] {
            if y >= eave + 12 && y % 3 != 0 {
                k.put(cx + a, y, sz + b, trim);
            }
        }
    }
    k.put(cx, eave + 14, sz, st(BRASS, shape::POST));
    k.put(cx, eave + 13, sz, BRASS);
    cap(k, cx as f32, sz as f32, 2.9, ROOF_SLATE, |t| eave as f32 + 18.0 + 13.0 * t.powf(1.2));
    k.post(cx, sz, eave + 31, eave + 33, st(GOLD, shape::THIN));
    // inside
    k.room("crypt", (cx - 4, z0 + 2, cx + 4, z1 + 3), 1, up - 1);
    k.room("chapel", (cx - 4, z0 + 1, cx + 4, z1 + 3), up + 1, eave);
    for (i, z) in (z0 + 2..z1 + 2).step_by(2).enumerate() {
        // a lamp for every year, hung at the height it reached
        for q in [-3, 3] {
            k.hang(cx + q, eave, z, [8, 3, 10, 5, 2, 9][(i * 2 + (q > 0) as usize * 3) % 6], if i % 2 == 0 { LAMP_WARM } else { st(LAMP_WARM, shape::POST) });
        }
    }
    for y in [up + 3, eave - 2] {
        for z in (z0 + 3..z1).step_by(6) {
            for q in [-5, 5] {
                k.put(cx + q, y, z, st(LAMP_WARM, shape::PLATE + if q < 0 { W } else { E } as u16));
            }
        }
    }
    k.fill((cx - 5, eave, z0 + 1), (cx + 5, eave, z1), COFFER_BLUE);
    // what it was built to keep, turning in its case. It is a hand
    k.disc(cx as f32, z1 as f32 + 3.5, 1.2, up + 5, st(GILT, shape::SLAB_TOP));
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.post(cx + a, z1 + 3 + b, up + 6, up + 8, st(GILT, shape::THIN));
        k.put(cx + a, up + 5, z1 + 3 + b, CAPITAL_GOLD);
    }
    k.hang(cx, eave, z1 + 3, 5, st(LANTERN, 1));
    let hand = vec![([0, 0, 0], st(GOLD, shape::POST)), ([0, 1, 0], st(BIO_BONE, shape::POST)), ([0, 2, 0], st(BIO_BONE, shape::THIN))];
    k.mover(v(cx as f32 + 0.5, up as f32 + 5.6, z1 as f32 + 3.5), Motion::Spin { axis: 1, rate: 0.05 }, hand);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 7, 0, z0], [cx + 8, eave, z1 + 6], 0.0, wall, ROOF_SLATE, true);
    k.far([cx - 11, 0, 1], [cx + 12, 20, 7], 0.0, wall, ROOF_SLATE, true);
    k.far([cx - 7, eave, z0], [cx + 8, eave + 12, z1 + 6], 0.8, ROOF_SLATE, ROOF_SLATE, false);
    k.far([cx - 2, eave + 12, sz - 2], [cx + 3, eave + 33, sz + 3], 0.9, ROOF_SLATE, ROOF_SLATE, false);
}

/// How far outside an egg a point is; below nothing is inside.
pub(super) fn egg(q: Vec3, c: Vec3, r: Vec3) -> f32 {
    (((q - c) / r).length() - 1.0) * r.min_element()
}
/// The same for a pipe from one place to another, as wide as `ra` at one end and `rb` at the other.
pub(super) fn pipe(q: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let t = ((q - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
    (q - a.lerp(b, t)).length() - (ra + (rb - ra) * t)
}

fn elephant(k: &mut Work) {
    k.sheet(40, 5);
    let (w, d, ex) = (k.w, k.d, 9);
    let e = |x: f32, y: f32, z: f32| v(ex as f32 + 0.5 + x, y, z);
    let rich = k.o.tier >= 2;
    let skin = if k.o.tier == 0 { PLASTER_CREAM } else { PLASTER_WHITE };
    let (cloth, red, scale) = [(DAMASK_RED, SIDING_RED, ROOF_SCALE_RED), (DAMASK_BLUE, SIDING_RED, ROOF_SCALE), (DAMASK_GREEN, SIDING_RED, ROOF_SCALE_RED)][k.r.below(3)];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if x < 19 { if (x + z) % 9 == 0 { MOSS } else { GRAVEL } } else if (x + z) % 2 == 0 { PAVER_DARK } else { PAVER });
    // ---- the elephant. It was made for an exhibition and nobody would pay to have it taken away
    let (belly, girth) = (e(0.0, 12.0, 18.0), v(6.6, 5.8, 9.2));
    let feet = [(-3.8f32, 11.5f32, 2.6f32), (3.8, 11.5, 2.6), (-3.8, 24.5, 3.35), (3.8, 24.5, 3.1)];
    let (lx, lz) = (ex - 4, 24);
    let body = |q: Vec3| {
        let mut s = egg(q, belly, girth).min(egg(q, e(0.0, 14.4, 7.4), v(4.1, 4.5, 4.3)));
        for (x, z, r) in feet {
            s = s.min(pipe(q, e(x, 0.0, z), e(x * 0.86, 11.0, z), r, r + 0.3));
        }
        s
    };
    let (sx, sz) = (lx as f32 + 0.5, lz as f32 + 0.5);
    let room = |q: Vec3| {
        let hall = if q.y < 10.0 { 9.0 } else { egg(q, e(0.0, 12.2, 18.0), v(5.5, 5.0, 8.2)) };
        let shaft = if (1.0..13.0).contains(&q.y) { (q.x - sx).hypot(q.z - sz) - 2.42 } else { 9.0 };
        hall.min(shaft)
    };
    let (lo, hi) = (v(0.0, 0.0, 2.0), v(19.0, 20.0, 29.0));
    k.carve(lo, hi, |q| body(q) <= 0.0 && room(q) > 0.0, |q| {
        // a cloth over its back, with a border
        let on = (12.6..24.0).contains(&q.z) && q.y > 9.6;
        let edge = !(13.7..22.8).contains(&q.z) || q.y < 10.8;
        if q.y < 1.0 { ASHLAR_GREY } else if on && edge { FRIEZE_GOLD } else if on { cloth } else if q.y > 17.0 && q.z < 9.0 && (q.x - ex as f32 - 0.5).abs() < 1.6 { GILT } else { skin }
    });
    k.carve(lo, hi, |q| room(q) <= 0.0, |_| AIR);
    // ears, held out: it is listening
    for q in [-1.0f32, 1.0] {
        let (c, s) = (0.94f32, 0.34f32 * q);
        for (big, thick, back, m) in [(1.0f32, 0.8f32, 0.0f32, skin), (0.66, 0.5, -1.1, ASHLAR_ROSE)] {
            k.carve(v(0.0, 6.0, 4.0), v(19.0, 21.0, 15.0), |p0| {
                let t = p0 - e(q * 5.9, 13.6, 10.2 + back);
                let (u, n) = (t.x * c - t.z * s, t.x * s + t.z * c);
                (u / (3.6 * big)).powi(2) + ((t.y + u * q * 0.3) / (5.4 * big)).powi(2) <= 1.0 && n.abs() <= thick
            }, |_| m);
        }
        // tusks, and eyes that came from somewhere else
        for i in 0..3 {
            let a = [e(q * 2.4, 12.4, 4.6), e(q * 3.3, 10.2, 2.6), e(q * 3.4, 9.6, 0.9), e(q * 3.0, 10.4, 0.2)];
            k.limb(a[i], a[i + 1], [1.0, 0.8, 0.6][i], [0.8, 0.6, 0.5][i], GILT);
        }
        let x = ex + (q * 3.0) as i32;
        k.fill((x, 15, 3), (x, 15, 4), if rich { BIO_EYE } else { BLACK_MARBLE });
        k.fill((x, 16, 3), (x, 16, 4), st(ASHLAR_GREY, shape::CUBE));
    }
    // the trunk goes up, because it is the chimney
    let trunk = [(e(0.0, 13.0, 4.0), 1.9f32), (e(0.0, 10.6, 2.6), 1.6), (e(0.0, 10.4, 1.3), 1.4), (e(0.0, 13.6, 0.8), 1.15), (e(0.0, 17.6, 1.0), 1.0), (e(0.0, 20.4, 2.2), 0.95), (e(0.0, 21.4, 3.9), 0.85)];
    for i in 1..trunk.len() {
        k.limb_of(trunk[i - 1].0, trunk[i].0, trunk[i - 1].1, trunk[i].1, |q| if (q.y * 2.0 - q.z * 1.2).rem_euclid(5.0) < 1.7 { ASHLAR_GREY } else { skin });
    }
    k.put(ex, 21, 4, EMBER);
    k.smoke(ex, 22, 4);
    k.curve(&[(e(0.0, 13.6, 26.4), 0.8), (e(0.0, 10.0, 28.2), 0.6), (e(0.0, 5.6, 28.5), 0.5)], skin);
    k.put(ex, 4, 28, BLACK_MARBLE);
    for (x, z, r) in feet {
        // nails, and a gold band
        for a in 0..24 {
            let (px, pz) = out(ex as f32 + 0.5 + x, z, a as f32 / 24.0, r - 0.3);
            let (px, pz) = (px.floor() as i32, pz.floor() as i32);
            if k.c.is_solid(px, 1, pz) {
                k.put(px, 1, pz, if a % 4 < 2 && pz as f32 <= z { ASHLAR_ROSE } else { ASHLAR_GREY });
                k.put(px, 3, pz, FRIEZE_GOLD);
            }
        }
    }
    if !rich {
        // where the rats got in one can see what it is made of
        k.carve(e(2.0, 6.0, 15.0), e(8.0, 12.0, 22.0), |q| (q - e(5.8, 9.0, 19.5)).length() < 2.0 && body(q) <= 0.0 && room(q) > 0.0, |q| if (q.z as i32) % 2 == 0 { DEAD_LOG } else { st(DEAD_LOG, shape::POST) });
    }
    // a forehead cloth with a stone in it
    k.carve(e(-2.2, 14.5, 2.0), e(2.2, 20.0, 8.0), |q| body(q) <= 0.0 && body(q) > -1.3 && (q.x - ex as f32 - 0.5).abs() < (q.y - 13.6) * 0.5, |q| if q.y > 16.0 { cloth } else { GILT });
    k.put(ex, 16, 3, GILT);
    // up the left hind leg
    k.floor((lx - 2, lz - 2, lx + 2, lz + 2), 0, |_, _| HERRING_DARK);
    k.snail((lx as f32, lz as f32), (0.8, 2.0), (0, 9), 0.75, 6.0, DARK_OAK, WROUGHT);
    k.post(lx, lz, 1, 11, st(DARK_OAK, shape::POST));
    k.fill((lx - 3, 1, lz), (lx - 2, 3, lz), AIR);
    k.put(lx - 3, 3, lz, st(LAMP_WARM, shape::SLAB_TOP));
    k.door(lx - 3, 1, lz, W, DOOR_RED);
    k.put(lx - 4, 1, lz, AIR);
    for z in 10..=26 {
        for x in ex - 6..=ex + 6 {
            if k.free(x, 10, z) && k.c.is_solid(x, 9, z) && id(k.c.get(x, 9, z)) != DARK_OAK {
                k.put(x, 9, z, if (x - ex).abs() < 2 { CARPET_RED } else { HERRING_DARK });
            }
        }
    }
    // the band lives in it, and plays in it, and cannot get the big drum out again
    k.bench(ST_STAGE, ex - 1, 10, 13, S);
    k.bench(ST_STAGE, ex - 3, 10, 15, E);
    k.bench(ST_STOVE, ex, 10, 11, S);
    k.prop(p::DRUM, ex as f32 - 2.4, 10.0, 18.4, 1.0);
    k.prop(p::PIANO, ex as f32 + 4.6, 10.0, 20.4, 3.0);
    k.prop(p::STOOL, ex as f32 + 3.4, 10.0, 20.4, 1.0);
    k.prop(p::HARP, ex as f32 - 1.6, 10.0, 24.2, 0.0);
    k.prop(p::BEDROLL, ex as f32 + 1.4, 10.0, 24.3, 0.0);
    k.prop(p::CUSHION, ex as f32 - 2.6, 10.0, 21.4, 1.0);
    for z in [14, 22] {
        k.put(ex - 1, 15, z, st(LANTERN, 1));
    }
    k.place("backstage", (ex - 4, 12, ex + 4, 24), 10);
    // the seat on its back, for whoever has paid most
    k.floor((ex - 3, 14, ex + 3, 22), 17, |x, z| if (x - ex).abs() == 3 || z == 14 || z == 22 { GILT } else { CARPET_RED });
    k.flight((ex + 2, 10, 12), S, 8, 1, DARK_OAK, KEEP);
    k.fill((ex + 2, 18, 14), (ex + 2, 20, 19), AIR);
    for z in 14..=18 {
        k.put(ex + 1, 18, z, st(WROUGHT, shape::PLATE + E as u16));
    }
    for z in 14..=22 {
        for x in [ex - 3, ex + 3] {
            k.put(x, 18, z, if z % 4 == 2 { GILT } else { st(WROUGHT, shape::PANE) });
            if z % 4 == 2 {
                k.post(x, z, 19, 22, st(GILT, shape::POST));
            }
        }
    }
    for x in ex - 2..=ex + 2 {
        k.put(x, 18, 14, st(WROUGHT, shape::PANE));
        k.put(x, 18, 22, st(WROUGHT, shape::PANE));
    }
    k.floor((ex - 3, 14, ex + 3, 22), 23, |x, z| if (x - ex).abs() == 3 || z == 14 || z == 22 { FRIEZE_GOLD } else { cloth });
    cap(k, ex as f32, 18.0, 5.2, cloth, |t| 24.0 + 6.4 * (t * std::f32::consts::FRAC_PI_2).sin().powf(1.4) + 1.6 * t.powi(8));
    k.post(ex, 18, 32, 33, st(GOLD, shape::POST));
    k.mover(v(ex as f32 + 0.5, 34.0, 18.5), Motion::Wind { axis: 1, rate: 0.12 }, vec![([0, 0, 0], st(GOLD, shape::THIN)), ([1, 0, 0], st(cloth, shape::PLATE + N as u16)), ([2, 0, 0], st(cloth, shape::PLATE + N as u16)), ([0, 1, 0], st(GOLD, shape::THIN))]);
    k.prop(p::ARMCHAIR, ex as f32 - 0.4, 18.0, 20.6, 0.0);
    k.prop(p::TELESCOPE, ex as f32 - 0.6, 18.0, 16.4, 0.0);
    k.put(ex, 22, 18, st(LANTERN, 1));

    // ---- the hall, and the red mill on it
    let (x0, x1, z0, z1) = (19, w - 2, 7, d - 2);
    let (hx, up, eave) = ((x0 + x1) / 2, 6, 12);
    k.floor((x0, z0, x1, z1), 0, |x, z| if (x - x0) % 6 == 0 || (z - z0) % 6 == 0 { HERRING_DARK } else { HERRING_OAK });
    for y in 1..eave {
        k.walls((x0, z0, x1, z1), y, y, if y == 1 { RUSTIC_DARK } else if y == up { FRIEZE_GOLD } else { red });
    }
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, eave - 1);
    k.floor((x0, z0, x1, z1), eave, |x, z| if z < z0 + 8 { ROOF_ZINC } else if (x + z) % 5 == 0 { LAMP_WARM } else { COFFER_WOOD });
    for z in (z0 + 3..z1 - 1).step_by(4) {
        for x in [x0, x1] {
            k.fill((x, 2, z), (x, 4, z + 1), GLASS_DRAPE);
            k.fill((x, up + 2, z), (x, up + 4, z + 1), GLASS_DRAPE);
        }
    }
    // the front: lamps, posters, and doors that are held open
    for x in x0..=x1 {
        let a = (x - hx).abs();
        for y in 1..=eave {
            let s = if a <= 1 && y <= 3 { AIR } else if a <= 2 && y <= 4 { GILT } else if y == up - 1 { continue } else if (4..=7).contains(&a) && (2..=4).contains(&y) { if a == 4 || a == 7 { GILT } else { [cloth, MEDALLION, DAMASK_GOLD][(y as usize + a as usize) % 3] } } else if y > up && y < eave && a % 3 == 1 { GLASS_AMBER } else { continue };
            k.put(x, y, z0, s);
        }
        for (y, z) in [(up - 1, z0 - 1), (up - 1, z0 - 2)] {
            k.put(x, y, z, if z == z0 - 2 { if a % 2 == 0 { LAMP_WARM } else { GILT } } else { red });
        }
        k.put(x, up, z0 - 2, st(GILT, shape::SLAB));
        k.put(x, up, z0 - 1, st(red, shape::SLAB));
    }
    for x in [x0, x1, hx - 3, hx + 3] {
        k.post(x, z0 - 2, 1, up - 2, st(GILT, shape::POST));
    }
    k.sign(hx, up + 1, z0 - 1, N);
    // a gallery on three sides, a stage on the fourth
    let stage = z1 - 5;
    for z in z0 + 1..stage {
        for x in x0 + 1..x1 {
            if x <= x0 + 3 || x >= x1 - 3 || z <= z0 + 5 {
                k.put(x, up, z, HERRING_OAK);
                let (a, b) = (x == x0 + 3 && z > z0 + 5, x == x1 - 3 && z > z0 + 5);
                if a || b {
                    k.put(x, up + 1, z, st(WROUGHT, shape::PLATE + if a { E } else { W } as u16));
                } else if z == z0 + 5 && x > x0 + 3 && x < x1 - 3 {
                    k.put(x, up + 1, z, st(WROUGHT, shape::PLATE + S as u16));
                }
                if (a || b) && (z - z0) % 5 == 1 || z == z0 + 5 && (x - hx).abs() == 3 {
                    k.post(x, z, 1, up - 1, st(GILT, shape::POST));
                }
            }
        }
    }
    k.flight((x0 + 1, 1, stage - 9), N, up, 1, DARK_OAK, DARK_OAK);
    k.fill((x0 + 1, up + 1, stage - 9 - up), (x0 + 1, up + 3, stage - 9), AIR);
    for z in stage - 13..=stage - 9 {
        k.put(x0 + 2, up + 1, z, st(WROUGHT, shape::PLATE + W as u16));
    }
    k.fill((x0 + 1, 1, stage), (x1 - 1, 1, z1 - 1), HERRING_OAK);
    for x in x0 + 1..x1 {
        let a = (x - hx).abs();
        k.put(x, 1, stage, if a < 2 { st(HERRING_OAK, shape::STAIR + S as u16) } else if a % 2 == 0 { st(LAMP_WARM, shape::SLAB) } else { st(HERRING_OAK, shape::SLAB) });
        for y in 2..eave {
            k.put(x, y, stage + 1, if a >= 7 || y >= eave - 2 || a == 6 && y > 5 { CARPET_RED } else { AIR });
            // painted at the back: this street, and this mill, and no people in it
            let (mx, my) = ((x - hx) as f32, y as f32 - 6.0);
            let sail = (mx.abs() - my.abs()).abs() < 0.6 && mx.abs() < 4.5;
            k.put(x, y, z1 - 1, if sail { SAILCLOTH } else if mx.abs() < 2.0 && y < 7 { red } else if y < 4 { PLASTER_TEAL } else { DAMASK_BLUE });
        }
    }
    k.bench(ST_STAGE, hx - 3, 2, z1 - 3, N);
    k.bench(ST_STAGE, hx + 3, 2, z1 - 3, N);
    k.focus(hx, 2, stage + 2, N);
    // the bar is under the gallery, with everybody's back to it
    for (i, b) in [ST_TAP, ST_REGISTER, ST_TAP].into_iter().enumerate() {
        let z = z0 + 7 + i as i32 * 3;
        k.bench(b, x1 - 2, 1, z, W);
        for j in 1..3 {
            k.put(x1 - 2, 1, z + j, st(DARK_OAK, shape::SLAB_TOP));
        }
        k.prop(p::BAR_STOOL, x1 as f32 - 3.1, 1.0, z as f32 + 1.5, 1.0);
        k.prop(p::WINE_RACK, x1 as f32 - 0.4, 1.0, z as f32 + 1.0, 3.0);
    }
    for (i, (x, z)) in [(hx - 4, z0 + 8), (hx + 1, z0 + 8), (hx - 4, z0 + 12), (hx + 1, z0 + 12), (hx - 1, z0 + 16), (hx + 3, z0 + 16)].into_iter().enumerate() {
        k.laid(p::TABLE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0, p::CHAIR, if i % 2 == 0 { &[N, W, E] } else { &[N, E] }, &[p::GOBLET, [p::CANDLES, p::BOTTLE][i % 2]]);
    }
    for z in (z0 + 8..stage - 1).step_by(3) {
        k.prop(p::CHAIR, x1 as f32 - 1.6, up as f32 + 1.0, z as f32, 3.0);
        if z < stage - 14 || z > stage - 8 {
            k.prop(p::CHAIR, x0 as f32 + 2.6, up as f32 + 1.0, z as f32, 1.0);
        }
    }
    for z in [z0 + 9, z0 + 15] {
        k.prop(p::CHANDELIER, hx as f32 + 0.5, eave as f32 - 2.4, z as f32 + 0.5, 0.0);
        k.put(hx, eave - 1, z, CHAIN);
    }
    k.place("tavern", (x0 + 1, z0 + 1, x1 - 1, stage - 1), 1);
    // zinc over it, with a lantern along the ridge, and a parapet for the cats
    k.barrel_vault((x0, z0 + 8, x1, z1), false, eave + 1, 3.6, |i, c| if i % 5 == 2 && (7..=11).contains(&c) { GLASS_AMBER } else { ROOF_ZINC });
    for x in x0..=x1 {
        let a = (x - hx).abs();
        let top = eave as f32 + 1.0 + 3.6 * (1.0 - ((x - hx) as f32 / 9.5).powi(2)).max(0.0).sqrt();
        for z in [z0 + 8, z1] {
            k.fill((x, eave + 1, z), (x, top as i32, z), red);
        }
        k.put(x, eave + 1, z0, if a % 3 == 0 { GILT } else { BALUSTER });
        // round the back it is painted too, with the elephant as it was meant to look
        let y0 = 2;
        for (r, row) in ["......#####........", "....##ooooo##......", "...#ooooooooo#.##..", "...#ooooooooo####..", "...#ooooooooo##.#..", "...##o#####o##..#..", "....#o#...#o#...##.", "....###...###......"].iter().enumerate() {
            match row.as_bytes().get((x - x0) as usize) {
                Some(b'#') => k.put(x, y0 + 7 - r as i32, z1, GILT),
                Some(b'o') => k.put(x, y0 + 7 - r as i32, z1, cloth),
                _ => {}
            }
        }
    }
    for z in z0 + 1..z0 + 8 {
        for x in [x0, x1] {
            k.put(x, eave + 1, z, if z % 3 == 0 { GILT } else { BALUSTER });
        }
    }
    // the mill. It has never ground anything
    let (mx, mz) = (hx, z0 + 3);
    let (fx, fz) = (mx as f32, mz as f32);
    for y in eave..eave + 13 {
        let r = 4.6 - (y - eave) as f32 * 0.1;
        k.ring(fx, fz, r - 1.0, r, y, if y == eave || y == eave + 12 { GILT } else { red });
        if y > eave {
            k.disc(fx, fz, r - 1.0, y, AIR);
        }
    }
    k.disc(fx, fz, 4.6, eave, HERRING_OAK);
    k.disc(fx, fz, 3.4, eave + 6, HERRING_OAK);
    for (y, dirs) in [(eave + 2, [E, S, W]), (eave + 8, [E, S, W])] {
        for dir in dirs {
            let (dx, dz) = DIR[dir];
            k.fill((mx + dx * 4, y, mz + dz * 4), (mx + dx * 4, y + 1, mz + dz * 4), GLASS_AMBER);
            k.fill((mx + dx * 3, y, mz + dz * 3), (mx + dx * 3, y + 1, mz + dz * 3), if y > eave + 6 { GLASS_AMBER } else { AIR });
        }
    }
    cap(k, fx, fz, 5.2, scale, |t| eave as f32 + 13.0 + 6.4 * t.powf(0.75));
    k.post(mx, mz, eave + 19, eave + 20, st(GILT, shape::THIN));
    k.snail((fx, fz), (0.8, 2.0), (up, eave), 0.0, 6.0, DARK_OAK, WROUGHT);
    k.post(mx, mz, up + 1, eave + 1, st(DARK_OAK, shape::POST));
    // whoever keeps the lamps sleeps up there, and the shaft goes round over the bed
    k.prop(p::BED, fx + 2.6, eave as f32 + 1.0, fz + 1.4, 0.0);
    k.prop(p::DESK, fx - 1.5, eave as f32 + 1.0, fz + 2.6, 2.0);
    k.prop(p::STOOL, fx - 2.5, eave as f32 + 1.0, fz + 1.5, 2.0);
    k.put(mx, eave + 5, mz + 2, st(LANTERN, 1));
    k.place("garret", (mx - 2, mz - 2, mx + 2, mz + 2), eave + 1);
    let hub = v(fx + 0.5, eave as f32 + 9.5, fz - 4.4);
    let turn = Motion::Wind { axis: 5, rate: 0.09 };
    k.arms(hub, 2, 4, (2.4, 8.4), 2.0, turn, BEAM, SAILCLOTH);
    let mut b = vec![([0, 0, 0], GILT), ([0, 0, 1], BEAM), ([0, 0, 2], BEAM), ([0, 0, 3], BEAM)];
    for i in 1..=8i16 {
        for (a, c) in [(i, 0), (-i, 0), (0, i), (0, -i)] {
            if i % 2 == 0 {
                b.push(([a, c, -1], st(LAMP_WARM, shape::THIN)));
            }
        }
    }
    k.mover(hub, turn, b);
    // the garden
    for (x, z, dir) in [(16.5, 6.5, 3.0), (16.5, 9.5, 3.0), (2.0, 32.5, 1.0), (12.5, 32.5, 0.0)] {
        k.prop(p::BENCH, x, 1.0, z, dir);
    }
    for (x, z) in [(17, 3), (1, 3), (17, 30), (hx - 6, 2), (hx + 6, 2)] {
        k.prop(p::STREET_LAMP, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    }
    k.bench(ST_BOARD, 14, 1, 3, N);
    k.garland(v(17.5, 9.0, 8.0), v(e(3.0, 0.0, 0.0).x, 16.0, 13.0), 1.2, CHAIN, 2, st(LAMP_WARM, shape::THIN));
    k.entry(hx, 0);
    k.storeys = 3;
    k.far([x0, 0, z0], [x1 + 1, eave + 1, z1 + 1], 0.0, red, ROOF_ZINC, true);
    k.far([mx - 4, eave, mz - 4], [mx + 5, eave + 19, mz + 5], 0.5, red, scale, false);
    k.far([ex - 6, 6, 9], [ex + 7, 18, 28], 0.0, skin, cloth, false);
    k.far([ex - 6, 0, 9], [ex + 7, 6, 28], 0.0, skin, skin, false);
    k.far([ex - 4, 10, 3], [ex + 5, 19, 12], 0.0, skin, skin, false);
}

fn gaming_boat(k: &mut Work) {
    k.sheet(34, 9);
    let (w, d) = (k.w, k.d);
    // she lies along the quay with her bow to the east, and has not been further than this since the engine was paid for
    let (zc, half) = (17.5f32, 6.6f32);
    let (white, trim, gold) = (SIDING_WHITE, if k.o.tier >= 2 { GILT } else { BRASS }, k.pick(&[HULL_RED, HULL_GREEN, GLAZED_LAPIS]));
    k.floor((0, 0, w - 1, 5), 0, |x, z| if z == 5 { ASHLAR_GREY } else if (x + z) % 2 == 0 { PAVER } else { PAVER_WARM });
    k.fill((0, -6, 5), (w - 1, -1, 5), ASHLAR_GREY);
    let (stern, bow) = (3.0f32, w as f32 - 2.0);
    // how wide she is at so much of the way along
    let beam = |x: f32| {
        let t = ((x - stern) / (bow - stern)).clamp(0.0, 1.0);
        half * (1.0 - ((t - 0.6).max(0.0) / 0.4).powf(2.2)).max(0.0) * (1.0 - ((0.12 - t).max(0.0) / 0.12).powi(2) * 0.45)
    };
    let within = |x: i32, z: i32, less: f32| {
        let (px, pz) = (x as f32 + 0.5, z as f32 + 0.5);
        px > stern && px < bow && (pz - zc).abs() <= beam(px) - less
    };
    for x in 0..w {
        for z in 6..d {
            for y in -4..=0 {
                let tuck = if y == -4 { 1.8 } else if y == -3 { 0.8 } else { 0.0 };
                if within(x, z, tuck) {
                    let skin = !within(x, z, tuck + 1.0) || y == -4;
                    k.put(x, y, z, if y == 0 { if (x + z) % 2 == 0 { TEAK } else { TEAK } } else if skin { if y <= -2 { gold } else { STEEL_DARK } } else { AIR });
                }
            }
            // bulwarks, three decks of them, each a little shorter than the one below
            for (y, less, a, b) in [(1, 0.0, 0.0, 1.0), (6, 0.0, 0.0, 0.93), (11, 1.2, 0.05, 0.84)] {
                let t = (x as f32 + 0.5 - stern) / (bow - stern);
                if y > 1 && within(x, z, less) && (a..=b).contains(&t) {
                    k.put(x, y - 1, z, if y == 6 { HERRING_OAK } else { TEAK });
                }
                let ends = |t: f32| (a..=b).contains(&t);
                let step = 1.0 / (bow - stern);
                if within(x, z, less) && ends(t) && (!within(x, z, less + 1.0) || !ends(t + step) || !ends(t - step)) {
                    k.put(x, y, z, st(if y == 1 { WROUGHT } else { trim }, if y == 1 { shape::PANE } else { shape::PANE }));
                    if (x + z) % 4 == 0 && y < 11 {
                        k.post(x, z, y + 1, y + 3, st(white, shape::POST));
                        k.put(x, y + 3, z, st(if (x + z) % 8 == 0 { LAMP_WARM } else { trim }, shape::POST));
                    }
                }
            }
        }
    }
    // the houses on her: engine and saloon below, the long room above, and the pilot on top of everything
    let (h0, h1, a0, a1) = (8, w - 13, 13, 21); // from stern to bow, and across
    for (y, x1) in [(1, h1), (6, h1 - 2)] {
        for x in h0..=x1 {
            for z in a0..=a1 {
                let (end, side) = (x == h0 || x == x1, z == a0 || z == a1);
                for q in 0..4 {
                    let s = if !(end || side) { AIR } else if end && side || q == 3 { white } else if side && x % 4 == 1 { white } else if q == 0 { PANEL_WHITE } else if side { if y == 6 { GLASS_DRAPE } else { GLASS_AMBER } } else { white };
                    k.put(x, y + q, z, s);
                }
            }
        }
    }
    let cut = 24; // where the engine is, amidships
    k.fill((cut - 6, 1, a0), (cut - 6, 4, a1), PANEL_DARK);
    k.fill((cut + 6, 1, a0), (cut + 6, 4, a1), PANEL_DARK);
    // the paddle boxes, with the sun coming up on them
    for (z, dir) in [(8, N), (26, S)] {
        let inward = -DIR[dir].1;
        for x in cut - 6..=cut + 6 {
            for y in -2..=8 {
                let q = ((x - cut) as f32).hypot(y as f32 - 1.0);
                if q > 6.7 || y < 1 && q < 5.8 {
                    continue;
                }
                for t in 0..4 {
                    let zz = z + inward * t;
                    if q > 5.7 {
                        k.put(x, y, zz, if t == 0 { trim } else { white });
                    } else if y > 0 {
                        k.put(x, y, zz, AIR);
                    }
                }
                if y >= 1 && q <= 5.7 {
                    let ray = ((y as f32 - 0.6).atan2((x - cut) as f32 + 0.01) / std::f32::consts::PI * 9.0) as i32;
                    k.put(x, y, z, if q < 2.0 { trim } else if ray % 2 == 0 { gold } else { white });
                }
            }
        }
        k.paddles(v(cut as f32 + 0.5, 0.5, (z + inward) as f32 + 0.5 + inward as f32 * 0.5), 2, 5, 2, 0.045, STEEL_DARK, gold);
    }
    // between the box and the house one goes through, on both decks
    for z in [a0 - 1, a1 + 1] {
        for x in cut - 7..=cut + 7 {
            for y in 1..=3 {
                k.put(x, y, z, AIR);
                k.put(x, y + 5, z, AIR);
            }
            k.put(x, 0, z, TEAK);
            k.put(x, 5, z, HERRING_OAK);
        }
    }
    // funnels with crowns on them
    for z in [14, 20] {
        let fx = cut + 9;
        for y in 11..=26 {
            k.ring(fx as f32, z as f32, 0.6, 1.5, y, if y >= 25 { trim } else if y == 23 { gold } else { STEEL_DARK });
        }
        k.ring(fx as f32, z as f32, 1.5, 2.4, 26, st(trim, shape::SLAB_TOP));
        k.about(fx as f32, z as f32, 2.2, 8, 0.0, |c, x, z, _| c.soft(x, 27, z, st(GOLD, shape::POST)));
        k.smoke(fx, 27, z);
    }
    k.garland(v(cut as f32 + 9.5, 22.0, 16.0), v(cut as f32 + 9.5, 22.0, 20.0), 0.6, CHAIN, 2, st(LAMP_WARM, shape::THIN));
    // the pilot house: glass all round, and a wheel nobody is holding
    let (p0, p1) = (cut - 3, cut + 3);
    k.floor((p0 - 1, a0, p1 + 1, a1), 10, |_, _| TEAK);
    for x in p0..=p1 {
        for z in a0 + 1..=a1 - 1 {
            let edge = x == p0 || x == p1 || z == a0 + 1 || z == a1 - 1;
            let corner = (x == p0 || x == p1) && (z == a0 + 1 || z == a1 - 1);
            for y in 11..=14 {
                k.put(x, y, z, if !edge { AIR } else if corner || y == 14 { white } else if y == 11 { PANEL_WHITE } else { GLASS });
            }
            k.put(x, 15, z, COFFER_WOOD);
        }
    }
    k.drape((p0 - 1, a0, p1 + 1, a1), ROOF_SCALE_RED, |x, z| Some(16.0 + 2.4 * (1.0 - (((x - cut) as f32 / 4.6).abs()).max(((z - 17) as f32 / 4.6).abs())).max(0.0).powf(0.6)));
    k.put(cut, 18, 17, st(GOLD, shape::POST));
    k.put(cut, 19, 17, GOLD);
    k.door(p0, 11, 17, W, DOOR_WHITE);
    let wheel: Vec<([i16; 3], State)> = (-1..=1i16).flat_map(|a| (-1..=1i16).map(move |b| ([0, a, b], if a == 0 && b == 0 { st(BRASS, 0) } else { st(TEAK, shape::PLATE + E as u16) }))).collect();
    k.mover(v(p1 as f32 - 0.9, 12.4, 17.5), Motion::Swing { axis: 0, far: 1.4, every: 26.0, late: 0.1 }, wheel);
    k.prop(p::ARMCHAIR, cut as f32 - 0.6, 11.0, 17.5, 1.0);
    k.bench(ST_DESK, cut - 1, 11, a0 + 2, S);
    k.prop(p::TELESCOPE, cut as f32 + 1.0, 11.0, a1 as f32 - 1.4, 1.0);
    k.place("keeper", (p0 + 1, a0 + 2, p1 - 1, a1 - 2), 11);
    // doors: from the side deck into everything
    for (x, z, dir) in [(h0 + 3, a0, N), (h0 + 3, a1, S), (h1 - 3, a0, N), (h1 - 3, a1, S)] {
        for y in [1, 6] {
            k.fill((x, y, z), (x, y + 1, z), AIR);
            k.door(x, y, z, dir, if y == 6 { DOOR_GILT } else { DOOR_WHITE });
        }
    }
    k.door(cut - 6, 1, 17, W, DOOR_DARK);
    k.door(cut + 6, 1, 17, E, DOOR_STEEL);
    // below: the engine, still warm, and a man who oils it
    k.floor((cut - 5, a0 + 1, cut + 5, a1 - 1), 0, |x, z| if (x + z) % 3 == 0 { GRATE } else { TREAD_PLATE });
    k.bench(ST_GENERATOR, cut, 1, 17, N);
    for x in [cut - 4, cut + 4] {
        k.fill((x, 1, a0 + 1), (x, 3, a0 + 2), RIVETED);
        k.put(x, 2, a0 + 3, st(EMBER, shape::PANEL + N as u16));
        k.fill((x, 4, a0 + 1), (x, 4, a0 + 2), st(PIPES_BRASS, 0));
    }
    k.gear(v(cut as f32 + 0.5, 2.5, a1 as f32 - 0.5), 1, 2, 0.12, BRASS, STEEL);
    k.place("boiler", (cut - 5, a0 + 1, cut + 5, a1 - 1), 1);
    k.room("tavern", (cut + 7, a0 + 1, h1 - 1, a1 - 1), 1, 5);
    k.room("scullery", (h0 + 1, a0 + 1, cut - 7, a1 - 3), 1, 5);
    // above: the long room
    for x in (h0 + 5..h1 - 4).step_by(6) {
        k.prop(p::CHANDELIER, x as f32 + 0.5, 8.0, 17.5, 0.0);
    }
    k.floor((h0 + 1, a0 + 1, h1 - 3, a1 - 1), 5, |_, z| if (z - 17).abs() == 3 { CARPET_GREEN } else { CARPET_RED });
    k.floor((h0, a0, h1 - 2, a1), 10, |x, z| if (x + z) % 4 == 0 { COFFER_WHITE } else { TEAK });
    for (i, x) in (h0 + 4..h1 - 5).step_by(5).enumerate() {
        match i % 3 {
            0 => k.laid(p::CARD_TABLE, x as f32 + 0.5, 6.0, 17.5, 0.0, p::CHAIR, &[N, S, E, W], &[]),
            1 => {
                k.prop(p::POOL_TABLE, x as f32 + 0.5, 6.0, 17.5, 1.0);
            }
            _ => k.laid(p::CARD_TABLE, x as f32 + 0.5, 6.0, 17.5, 0.0, p::CHAIR, &[N, S, W], &[p::GOBLET]),
        }
        k.prop(p::SLOTS, x as f32 + 0.5, 6.0, a0 as f32 + 1.4, 2.0);
        k.prop(p::SLOTS, x as f32 + 2.0, 6.0, a1 as f32 - 0.4, 0.0);
    }
    k.bench(ST_REGISTER, h0 + 1, 6, 16, E);
    k.bench(ST_TAP, h0 + 1, 6, 18, E);
    k.place("casino", (h0 + 1, a0 + 1, h1 - 3, a1 - 1), 6);
    // and in the hold what people put on the table when they had nothing else
    k.fill((h0 + 1, -3, a0 + 1), (h0 + 11, -1, a1 - 1), AIR);
    k.floor((h0 + 1, a0 + 1, h0 + 11, a1 - 1), -4, |_, _| TARRED);
    k.flight((h0 + 6, -3, a1 - 1), W, 4, 1, DARK_OAK, DARK_OAK);
    k.fill((h0 + 3, 0, a1 - 1), (h0 + 6, 0, a1 - 1), AIR);
    for x in h0 + 3..=h0 + 6 {
        k.put(x, 1, a1 - 2, st(WROUGHT, shape::PLATE + S as u16));
    }
    k.put(h0 + 7, 1, a1 - 1, st(WROUGHT, shape::PLATE + W as u16));
    k.place("pawn", (h0 + 1, a0 + 1, h0 + 11, a1 - 3), -3);
    k.bench(ST_DESK, h0 + 9, -3, a0 + 3, W);
    for (i, (kind, x, z, dir)) in [(p::CLOTHES_RAIL, 2.4, 1.5, 2.0), (p::TRUNK, 4.6, 1.5, 2.0), (p::CAGE, 11.0, 1.8, 3.0), (p::SAFE, 11.4, 5.4, 3.0), (p::CRADLE, 6.6, 1.6, 2.0), (p::PAINTING, 8.4, 1.2, 2.0), (p::SPECIMEN, 11.3, 4.0, 3.0)].into_iter().enumerate() {
        let _ = i;
        k.prop(kind, h0 as f32 + x, -3.0 + if kind == p::PAINTING { 0.6 } else { 0.0 }, a0 as f32 + z, dir);
    }
    k.put(h0 + 5, -1, 17, st(LANTERN, 1));
    // stairs between the decks, at the stern, in the open
    k.flight((6, 1, 20), N, 5, 1, TEAK, KEEP);
    k.fill((6, 5, 16), (6, 5, 20), AIR);
    k.put(6, 5, 16, st(TEAK, shape::STAIR + N as u16));
    for z in 16..=20 {
        k.put(5, 6, z, st(trim, shape::PLATE + E as u16));
        k.put(7, 6, z, st(trim, shape::PLATE + W as u16));
    }
    k.put(6, 6, 21, st(trim, shape::PLATE + N as u16));
    k.flight((h1 - 1, 6, 20), N, 5, 1, TEAK, KEEP);
    for y in [10] {
        k.fill((h1 - 1, y, 17), (h1 - 1, y, 20), AIR);
    }
    // the plank, with a carpet on it, and lamps to see who is coming
    let gx = h1 - 3;
    for z in 6..=a0 - 1 {
        if !within(gx, z, 0.0) {
            for x in gx - 1..=gx + 1 {
                k.put(x, 0, z, if x == gx { CARPET_RED } else { DARK_OAK });
                if x != gx {
                    k.put(x, 1, z, st(WROUGHT, shape::PLATE + if x > gx { E } else { W } as u16));
                }
            }
        }
    }
    for z in 6..=a0 - 1 {
        if within(gx, z, 0.0) {
            k.fill((gx - 1, 1, z), (gx + 1, 3, z), AIR);
        }
    }
    for x in [gx - 2, gx + 2, 4, cut] {
        k.prop(p::STREET_LAMP, x as f32 + 0.5, 1.0, 4.5, 0.0);
    }
    for x in [gx - 5, 9] {
        k.prop(p::BENCH, x as f32 + 0.5, 1.0, 3.5, 2.0);
    }
    for x in [6, w - 5] {
        k.put(x, 1, 5, STEEL_DARK);
        k.put(x, 2, 5, st(STEEL_DARK, shape::SLAB));
    }
    // a figurehead at the bow: a lady with a blindfold, and dice
    let (bx, by) = (bow, 2.0);
    k.limb(v(bx - 2.6, by - 0.6, zc), v(bx - 0.4, by + 2.2, zc), 0.9, 0.7, ASHLAR_WHITE);
    k.ball(v(bx + 0.1, by + 3.4, zc), v(0.9, 1.0, 0.9), ASHLAR_WHITE);
    k.put(bx as i32, by as i32 + 3, zc as i32, st(BLACK_MARBLE, shape::PANEL + W as u16));
    k.put(bx as i32, 2, zc as i32, GILT);
    k.post(w - 7, 17, 6, 12, st(white, shape::POST));
    k.mover(v(w as f32 - 6.5, 11.5, 17.5), Motion::Wind { axis: 1, rate: 0.1 }, vec![([0, 0, 0], st(white, shape::THIN)), ([1, 0, 0], st(CARPET_RED, shape::PLATE + N as u16)), ([2, 0, 0], st(CARPET_RED, shape::PLATE + N as u16)), ([1, -1, 0], st(gold, shape::PLATE + N as u16)), ([2, -1, 0], st(gold, shape::PLATE + N as u16))]);
    k.sign(gx, 4, a0 - 1, N);
    k.entry(gx, 0);
    k.storeys = 3;
    k.far([4, -3, 11], [w - 8, 1, 25], 0.0, STEEL_DARK, TEAK, false);
    k.far([h0, 1, a0], [h1, 11, a1 + 1], 0.0, white, TEAK, true);
    k.far([cut + 8, 11, 13], [cut + 11, 27, 22], 0.0, STEEL_DARK, STEEL_DARK, false);
    k.far([cut - 6, 0, 8], [cut + 7, 8, 27], 0.0, white, gold, false);
}

fn palm_house(k: &mut Work) {
    k.sheet(34, 6);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, 24);
    let (_, base, trim) = stone(k);
    let iron = k.pick(&[ROOF_PATINA, ROOF_PATINA, STEEL_DARK]);
    // a ship of glass, keel up. Both ends are round
    let (za, zb, r) = (16.0f32, d as f32 - 14.0, 10.4f32);
    let far = |x: i32, z: i32| ((x - cx) as f32).hypot((za - z as f32).max(z as f32 - zb).max(0.0));
    let mid = |x: i32, z: i32| ((x - cx) as f32).hypot((z - cz) as f32);
    let roof = |x: i32, z: i32| {
        let t = far(x, z) / (r + 0.4);
        (t <= 1.0).then(|| 3.5 + 10.5 * (1.0 - t * t).sqrt() + 6.0 * (1.0 - (mid(x, z) / 7.6).powi(2)).max(0.0).sqrt())
    };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if far(x, z) > r + 0.4 { if (x + z) % 6 == 0 && z < 6 { PAVER_WARM } else if z < 5 && (x - cx).abs() < 4 { PAVER } else { GRASS } } else { PODZOL });
    k.drape((0, 1, w - 1, d - 1), GLASS, roof);
    for z in 1..d - 1 {
        for x in 1..w - 1 {
            let Some(h) = roof(x, z) else { continue };
            if DIR.iter().any(|(a, b)| roof(x + a, z + b).is_none()) {
                k.fill((x, 2, z), (x, h as i32 - 1, z), GLASS);
                k.put(x, 0, z, base);
                k.put(x, 1, z, base);
            }
            // ribs: straight across the nave, and fanwise round the ends
            let turn = (x - cx) as f32;
            let dz = (z as f32 - za).min(0.0) + (z as f32 - zb).max(0.0);
            let a = turn.atan2(dz.abs() + 0.001) / TAU * 12.0;
            let rib = if dz == 0.0 { (z - cz) % 6 == 0 } else { (a - a.round()).abs() / 12.0 * TAU * far(x, z) < 0.55 };
            for y in 2..=h as i32 + 1 {
                let s = k.c.get(x, y, z);
                if id(s) == GLASS && (rib || x == cx) {
                    k.put(x, y, z, st(if rib && (x - cx).abs() % 4 == 2 && dz == 0.0 { LAMP_WARM } else { iron }, meta(s)));
                }
            }
        }
    }
    // a crown on it, and four panes that open and shut as if the whole thing were breathing
    for y in 18..=22 {
        k.disc(cx as f32, cz as f32, 1.4, y, AIR);
        k.ring(cx as f32, cz as f32, 1.8, 2.6, y, if y == 22 || y == 18 { iron } else { GLASS });
    }
    cap(k, cx as f32, cz as f32, 3.2, if iron == ROOF_PATINA { ROOF_PATINA } else { ROOF_ZINC }, |t| 23.0 + 4.4 * t.powf(1.6) + 1.4 * (t * 3.0).min(1.0));
    k.post(cx, cz, 28, 30, st(GILT, shape::THIN));
    k.put(cx, 21, cz, LAMP);
    for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
        let b = (-1..=1i16).flat_map(|a| (0..3i16).map(move |o| (a, o))).map(|(a, o)| {
            let s = st(if a == 0 && o == 1 { GLASS } else { iron }, shape::CARPET);
            (if dx == 0 { [a, 0, dz as i16 * o] } else { [dx as i16 * o, 0, a] }, s)
        }).collect();
        let axis = [0, 5, 3, 2][dir];
        k.mover(v(cx as f32 + 0.5 + dx as f32 * 3.6, 19.4, cz as f32 + 0.5 + dz as f32 * 3.6), Motion::Swing { axis, far: 0.32, every: 11.0, late: 0.0 }, b);
    }
    // warm gratings to walk on, and everything else has been let grow
    for z in 4..d - 2 {
        for x in 1..w - 1 {
            let t = far(x, z);
            if t > r - 1.0 {
                continue;
            }
            let path = (4.4..=6.7).contains(&t) || (x - cx).abs() <= 1 && z < 12;
            let shelf = (x - cx).abs() >= 7 && (z - cz).abs() <= 4;
            k.fill((x, 1, z), (x, 3, z), AIR);
            if path || shelf {
                k.put(x, 0, z, if (x + z) % 4 == 0 || shelf { TILE_OCTAGON } else { GRATE });
            } else if mid(x, z) > 4.0 && (zb + 4.0 - z as f32).abs() > 3.0 {
                let n = k.r.below(12);
                let of = [FERN, FERN, TALL_GRASS, LILY_FLOWER, HYDRANGEA, AGAVE, BONE_FLOWER, FERN, GLOWCAP, SPIDER_LILY];
                k.put(x, 0, z, if n % 3 == 0 { MOSS } else { PODZOL });
                if n < 10 {
                    k.put(x, 1, z, of[n]);
                } else if t > 7.6 {
                    let high = 1 + k.r.below(3) as i32;
                    k.fill((x, 1, z), (x, high, z), LEAVES_JUNGLE);
                }
            }
        }
    }
    for (x, z, t) in [(cx, cz - 7, Tree::Palm), (cx - 2, cz + 5, Tree::Palm), (cx - 7, cz - 8, Tree::Bloom), (cx + 7, cz - 9, Tree::Olive), (cx + 7, cz + 8, Tree::Bloom), (cx - 7, cz + 9, Tree::Olive)] {
        k.put(x, 1, z, AIR);
        k.tree(t, x, 1, z);
    }
    // a lily pool just inside, so that one has to go round
    k.disc(cx as f32, 13.0, 2.3, 0, trim);
    k.ring(cx as f32, 13.0, 1.8, 2.3, 1, st(trim, shape::SLAB));
    k.disc(cx as f32, 13.0, 1.4, 0, WATER);
    k.put(cx - 1, 1, 13, LILY);
    k.put(cx + 1, 1, 14, LILY);
    // under the dome, where the great palm used to be, is what the great palm was cut down to make room for
    let what = [Tree::WombTree, Tree::EyeTree, Tree::BoneTree][k.r.below(3)];
    k.disc(cx as f32, cz as f32, 3.6, 0, BIO_VEIN);
    k.disc(cx as f32, cz as f32, 2.4, 0, MUD);
    k.ring(cx as f32, cz as f32, 3.1, 3.6, 1, st(WROUGHT, shape::PANE));
    k.tree(what, cx, 1, cz);
    k.bench(ST_LEVER, cx + 4, 1, cz, E);
    k.prop(p::BUCKET, cx as f32 + 4.6, 1.0, cz as f32 + 2.4, 0.0);
    // a gallery to look down on it from
    k.ring(cx as f32, cz as f32, 5.2, 6.7, 8, GRATE);
    k.snail((cx as f32, cz as f32 + 9.0), (0.8, 1.8), (0, 8), 0.5, 5.33, iron, WROUGHT);
    k.post(cx, cz + 9, 1, 10, st(iron, shape::POST));
    k.verge((cx - 7, cz - 7, cx + 7, cz + 7), 9, WROUGHT);
    k.about(cx as f32, cz as f32, 6.2, 8, 0.0625, |c, x, z, _| c.fill((x, 1, z), (x, 7, z), st(iron, shape::POST)));
    for z in cz - 7..=cz + 7 {
        for x in cx - 7..=cx + 7 {
            if (4.6..7.3).contains(&mid(x, z)) {
                for y in 10..=11 {
                    k.put(x, y, z, AIR);
                }
                if id(k.c.get(x, 9, z)) != WROUGHT && k.c.is_solid(x, 8, z) {
                    k.put(x, 9, z, AIR);
                }
            }
        }
    }
    for z in [-3.0f32, 0.0, 3.0] {
        k.prop(p::BENCH, cx as f32 - 7.9, 1.0, cz as f32 + 0.5 + z, 1.0);
    }
    // the bench where one plant is persuaded that it is another
    k.bench(ST_GRAFTER, cx + 9, 1, cz - 2, W);
    k.bench(ST_COMPOST, cx + 9, 1, cz + 3, W);
    k.bench(ST_LAB, cx + 9, 1, cz + 1, W);
    k.prop(p::SPECIMEN, cx as f32 + 9.2, 1.0, cz as f32 - 3.4, 3.0);
    k.prop(p::WATERING_CAN, cx as f32 + 8.0, 1.0, cz as f32 + 4.2, 0.4);
    k.place("greenhouse", (cx - 9, 8, cx + 9, d - 6), 1);
    // a door made of stone, or nobody would find it
    k.fill((cx - 4, 0, 3), (cx + 4, 8, 6), trim);
    for x in cx - 4..=cx + 4 {
        let a = (x - cx).abs();
        k.put(x, 1, 2, st(base, shape::STAIR + S as u16));
        k.put(x, 1, 3, base);
        k.put(x, 7, 2, st(trim, shape::SLAB_TOP));
        k.put(x, 8, 2, if a % 2 == 0 { MEDALLION } else { FRIEZE });
        if a <= 3 {
            k.put(x, 9 + (3 - a) / 2, 3, trim);
            k.fill((x, 9, 3), (x, 9 + (3 - a) / 2, 4), trim);
        }
        for y in 2..=6 {
            if a == 4 || a == 2 {
                k.put(x, y, 2, if y == 6 { CAPITAL } else { COLUMN });
            }
        }
    }
    k.fill((cx - 1, 1, 2), (cx + 1, 1, 2), AIR);
    k.fill((cx - 1, 1, 3), (cx + 1, 4, 7), AIR);
    k.fill((cx - 1, 0, 2), (cx + 1, 0, 7), TILE_OCTAGON);
    k.put(cx, 5, 3, MEDALLION);
    k.put(cx - 1, 1, 5, st(iron, 0));
    k.fill((cx - 1, 2, 5), (cx - 1, 4, 5), GLASS);
    k.fill((cx - 1, 3, 5), (cx + 1, 4, 5), GLASS);
    for x in [cx, cx + 1] {
        k.door(x, 1, 5, N, DOOR_PANE);
    }
    for q in [-1.0f32, 1.0] {
        k.prop(p::STATUE, cx as f32 + 0.5 + q * 6.0, 1.0, 3.5, 0.0);
        k.prop(p::POT_PLANT, cx as f32 + 0.5 + q * 2.6, 1.0, 1.4, 0.0);
        k.prop(p::BENCH, cx as f32 + 0.5 + q * 8.6, 1.0, 2.5, 0.0);
    }
    k.meadow((0, 5, w - 1, d - 1), 1, 0.2, &[SHORT_GRASS, IRIS, PEONY, FOXGLOVE]);
    // the furnace is behind, and never goes out
    let (hx, hz) = (cx + 9, d - 4);
    k.fill((hx - 2, 0, hz - 1), (hx + 2, 3, hz + 2), RED_BRICK);
    k.put(hx - 1, 1, hz + 2, EMBER);
    k.put(hx + 1, 1, hz + 2, EMBER);
    for y in 4..=22 {
        k.put(hx, y, hz, if y % 6 == 3 { trim } else { RED_BRICK });
        for (a, b) in DIR {
            k.put(hx + a, y, hz + b, if y > 20 { trim } else if y < 12 { RED_BRICK } else { st(RED_BRICK, shape::PANEL + ((if a == 0 { if b < 0 { N } else { S } } else if a > 0 { E } else { W }) as u16 + 2) % 4) });
        }
    }
    k.smoke(hx, 23, hz);
    k.sign(cx, 6, 2, N);
    k.entry(cx, 0);
    k.far([cx - 10, 0, 7], [cx + 11, 5, d - 4], 0.0, GLASS, GLASS, false);
    k.far([cx - 10, 5, 7], [cx + 11, 14, d - 4], 0.6, GLASS, iron, false);
    k.far([cx - 6, 12, cz - 6], [cx + 7, 27, cz + 7], 0.8, GLASS, iron, false);
    k.far([cx - 4, 0, 2], [cx + 5, 9, 7], 0.0, trim, trim, false);
}

fn perfume(k: &mut Work) {
    k.sheet(44, 8);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (10, 10);
    let c = v(cx as f32 + 0.5, 9.5, cz as f32 + 0.5);
    let (_, base, trim) = stone(k);
    let (scent, tint) = [(GLASS_GREEN, GLASS), (GLASS_BLUE, GLASS), (GLASS_BRONZE, GLASS)][k.r.below(3)];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x - cx).abs() < 2 && z < 6 { TILE_CHECK } else if (x + z) % 7 == 0 { MOSS } else { GRASS });
    // a flask as high as a church, flat in front and behind, with the level of what is in it to be seen from the street
    let level = [9.0f32, 12.0, 15.0][k.r.below(3)];
    let flask = |q: Vec3, less: f32| {
        let (a, b, t) = ((q.x - c.x).abs() / (9.4 - less), (q.y - c.y).abs() / (10.6 - less), (q.z - c.z).abs() / (5.4 - less));
        a.powf(2.3) + b.powf(2.3) + t.powf(4.0) <= 1.0
    };
    let (lo, hi) = (v(0.0, 0.0, 3.0), v(w as f32, 22.0, 18.0));
    k.carve(lo, hi, |q| q.y >= 0.0 && flask(q, 0.0) && (q.y < 1.0 || !flask(q, 1.0)), |q| {
        let edge = (q.z - c.z).abs() < 1.1;
        if edge { GILT } else if q.y < 1.0 { base } else if q.y < 3.0 { trim } else if q.y < level { scent } else { tint }
    });
    k.carve(lo, hi, |q| q.y >= 1.0 && flask(q, 1.0), |_| AIR);
    // the label, with a face on it. She was real; the scent was named after her, and then she could not be found
    for x in cx - 4..=cx + 4 {
        for y in 7..=14i32 {
            let (a, b) = ((x - cx).abs(), (y - 10).abs().max(y - 11));
            for z in 4..=6 {
                if flask(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), 0.0) || z == 5 {
                    k.put(x, y, z, if a == 4 || y == 7 || y == 14 { GILT } else if a < 2 && (10..12).contains(&y) { MEDALLION } else if b == 3 || y == 8 { FRIEZE_GOLD } else { PANEL_WHITE });
                    break;
                }
            }
        }
    }
    // collar, neck, and a stopper cut like a fan
    let z = cz as f32;
    for y in 19..=24 {
        k.ring(cx as f32, z, 1.2, if y == 19 || y == 24 { 3.2 } else { 2.2 }, y, if y == 21 || y == 22 { tint } else { GILT });
        k.disc(cx as f32, z, 1.0, y, AIR);
    }
    k.disc(cx as f32, z, 2.0, 24, GILT);
    for x in cx - 7..=cx + 7 {
        for y in 25..=33 {
            let (a, b) = ((x - cx) as f32, y as f32 - 24.6);
            let q = a.hypot(b);
            let ray = (a.atan2(b) / 0.262).round() as i32;
            if q <= 8.6 && b > a.abs() * 0.42 - 0.4 {
                for t in -1..=1 {
                    if t == 0 || q < 7.4 {
                        k.put(x, y, cz + t, if q > 7.7 { GILT } else if q < 1.6 { GILT } else if ray % 2 == 0 { GLASS_FROST } else if t == 0 { LAMP } else { scent });
                    }
                }
            }
        }
    }
    // the bulb and its hose. When somebody leans on it the whole street smells of her
    k.curve(&[(v(c.x + 2.5, 21.5, c.z), 0.8), (v(c.x + 7.0, 23.0, c.z), 0.7), (v(c.x + 11.0, 20.0, c.z), 0.65), (v(c.x + 11.6, 13.0, c.z), 0.65)], GILT);
    let puff = cx + 12;
    for (y, r) in [(5, 0.0f32), (6, 1.6), (7, 2.4), (8, 2.7), (9, 2.7), (10, 2.4), (11, 1.6), (12, 0.8)] {
        k.disc(puff as f32, cz as f32, r, y, if y % 3 == 0 { DAMASK_GOLD } else { DAMASK_RED });
    }
    k.post(puff, cz, 1, 4, st(GILT, shape::POST));
    for (a, b) in DIR {
        k.put(puff + a, 1, cz + b, st(GILT, shape::STAIR + if a != 0 { if a > 0 { W } else { E } } else if b > 0 { N } else { S } as u16));
        k.post(puff + a, cz + b, 3, 5, st(DAMASK_GOLD, shape::THIN));
    }
    // floors in it, and the stair in a tube of its own at the back
    let (tx, tz) = (cx, cz + 7);
    k.drum(tx as f32, tz as f32, 3.4, 1, 20, ASHLAR_ROSE);
    k.disc(tx as f32, tz as f32, 3.4, 0, TILE_CHECK);
    for y in (3..20).step_by(5) {
        for (dir, (a, b)) in DIR.into_iter().enumerate() {
            if dir != N {
                k.fill((tx + a * 3, y, tz + b * 3), (tx + a * 3, y + 1, tz + b * 3), GLASS_AMBER);
            }
        }
    }
    cap(k, tx as f32, tz as f32, 4.0, ROOF_PATINA, |t| 21.0 + 5.0 * t.powf(1.2));
    k.put(tx, 26, tz, st(GILT, shape::THIN));
    k.put(tx + 2, 19, tz, st(LANTERN, 1));
    for y in [5, 10, 15] {
        for z in cz - 5..=cz + 5 {
            for x in cx - 9..=cx + 9 {
                if flask(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), 1.0) {
                    k.put(x, y, z, if y == 15 { CARPET_RED } else { HERRING_OAK });
                }
            }
        }
        for x in [cx - 4, cx + 4] {
            k.put(x, y - 1, cz, st(LANTERN, 1));
        }
    }
    // the cellar goes with it: fat, cloth, frames, and jars with only first names on them
    k.fill((cx - 7, -6, cz - 4), (cx + 7, -1, cz + 3), BLACK_BRICK);
    k.hollow((cx - 6, cz - 3, cx + 6, cz + 2), -5, -1);
    k.floor((cx - 7, cz - 4, cx + 7, cz + 3), 0, |x, z| if (x + z) % 2 == 0 { MARBLE } else { BLACK_MARBLE });
    k.ring(tx as f32, tz as f32, 2.4, 3.4, -5, BLACK_BRICK);
    for y in -6..=-1 {
        k.ring(tx as f32, tz as f32, 2.4, 3.4, y, BLACK_BRICK);
        k.disc(tx as f32, tz as f32, 2.0, y, if y == -6 { TILE_CHECK } else { AIR });
    }
    k.snail((tx as f32, tz as f32), (0.8, 2.0), (-6, 15), 0.0, 5.0, trim, WROUGHT);
    k.post(tx, tz, -5, 18, st(GILT, shape::POST));
    k.floor((cx - 6, cz - 3, cx + 6, cz + 2), -6, |x, z| if (x * z) % 5 == 0 { SKULLS } else { TILE_SLATE });
    for y in [-5, 1, 6, 11, 16] {
        k.fill((tx, y, tz - 3), (tx, y + 2, tz - 3), AIR);
        k.fill((tx, y, tz - 4), (tx, y + 2, tz - 4), AIR);
        if y > 0 {
            k.door(tx, y, tz - 3, N, DOOR_GILT);
        } else {
            k.fill((tx, y, tz - 5), (tx, y + 2, tz - 5), AIR);
        }
    }
    for i in 0..6 {
        k.prop(if i % 3 == 2 { p::JAR } else { p::SPECIMEN }, cx as f32 - 5.4 + i as f32 * 2.1, -5.0, cz as f32 - 2.4, 2.0);
    }
    k.bench(ST_VAT, cx - 5, -5, cz + 1, E);
    k.bench(ST_APOTHECARY, cx + 5, -5, cz + 1, W);
    k.prop(p::RESTRAINT, cx as f32 + 3.4, -5.0, cz as f32 - 0.4, 3.0);
    k.put(cx, -1, cz, st(LANTERN, 1));
    k.place("store", (cx - 6, cz - 3, cx + 6, cz + 2), -5);
    // the shop
    k.fill((cx - 1, 1, 4), (cx, 4, 7), AIR);
    k.fill((cx - 2, 1, 5), (cx + 1, 4, 5), GILT);
    k.fill((cx - 1, 1, 5), (cx, 3, 5), AIR);
    k.fill((cx - 1, 3, 5), (cx, 3, 5), GLASS_AMBER);
    k.door(cx - 1, 1, 5, N, DOOR_GILT);
    k.door(cx, 1, 5, N, DOOR_GILT);
    k.room("perfumer", (cx - 4, cz - 3, cx + 4, cz + 3), 1, 5);
    // the stills
    for (x, m) in [(cx - 5, COPPER), (cx + 5, COPPER)] {
        k.turned(x as f32, 6, cz as f32 - 1.0, 3, m, |t| 1.7 - 1.2 * t * t);
        k.put(x, 9, cz - 1, st(m, shape::SLAB));
        k.put(x, 6, cz + 1, st(EMBER, shape::PANEL + N as u16));
        let q = if x < cx { 1 } else { -1 };
        k.put(x + q, 9, cz - 1, st(PIPES_BRASS, shape::SLAB));
        k.fill((x + q * 2, 7, cz - 1), (x + q * 2, 9, cz - 1), st(PIPES_BRASS, shape::POST));
        k.put(x + q * 2, 6, cz - 1, st(GLASS_AMBER, shape::SLAB));
    }
    k.bench(ST_LAB, cx - 1, 6, cz - 3, S);
    k.bench(ST_APOTHECARY, cx + 1, 6, cz - 3, S);
    k.bench(ST_VAT, cx - 7, 6, cz + 1, E);
    k.prop(p::BASKET, cx as f32 + 6.6, 6.0, cz as f32 + 2.4, 0.0);
    k.prop(p::BASKET, cx as f32 + 7.6, 6.0, cz as f32 + 1.4, 0.0);
    k.place("lab", (cx - 7, cz - 3, cx + 7, cz + 3), 6);
    // the organ: a hundred and forty-four bottles in a horseshoe, and one stool
    for a in -5..=5i32 {
        let z = cz - 3 + (a.abs() / 3) - (a.abs() > 4) as i32;
        k.put(cx + a, 11, z, DARK_OAK);
        k.put(cx + a, 12, z, st([GLASS_GREEN, GLASS_AMBER, GLASS_BLUE][(a.rem_euclid(3)) as usize], shape::SLAB));
        k.put(cx + a, 13, z - 1, st(DARK_OAK, shape::SLAB_TOP));
        k.put(cx + a, 14, z - 1, st([GLASS_BRONZE, GLASS_FROST, GLASS_GREEN][(a.rem_euclid(3)) as usize], shape::POST));
    }
    k.bench(ST_APOTHECARY, cx, 11, cz - 2, S);
    k.prop(p::STOOL, cx as f32 + 0.5, 11.0, cz as f32 - 0.4, 0.0);
    k.prop(p::BOOKCASE, cx as f32 - 6.4, 11.0, cz as f32 + 3.0, 0.0);
    k.prop(p::BOOKCASE, cx as f32 + 7.4, 11.0, cz as f32 + 3.0, 0.0);
    k.prop(p::DUMMY, cx as f32 + 3.6, 11.0, cz as f32 + 2.0, 3.4);
    k.place("study", (cx - 6, cz - 2, cx + 6, cz + 3), 11);
    // and the nose, who sleeps at the top with the windows shut
    k.prop(p::BED, cx as f32 - 3.4, 16.0, cz as f32 - 1.6, 0.0);
    k.prop(p::WARDROBE, cx as f32 + 4.6, 16.0, cz as f32 - 2.0, 3.0);
    k.prop(p::ARMCHAIR, cx as f32 + 1.8, 16.0, cz as f32 - 2.4, 2.0);
    k.prop(p::RUG, cx as f32 + 0.5, 16.0, cz as f32 + 0.5, 0.0);
    k.prop(p::VASE, cx as f32 + 4.4, 16.0, cz as f32 + 1.6, 0.0);
    k.place("bedroom", (cx - 5, cz - 3, cx + 5, cz + 3), 16);
    // petals come up in a basket
    for y in 1..=11 {
        k.put(0, y, cz, st(trim, shape::POST));
    }
    k.put(0, 12, cz, trim);
    k.put(1, 12, cz, st(trim, shape::BEAM_X));
    k.put(2, 12, cz, st(trim, shape::BEAM_X));
    let mut b: Vec<([i16; 3], State)> = (1..=9i16).map(|y| ([0, y, 0], st(ROPE_BALE, shape::THIN))).collect();
    b.extend([([0, 0, 0], st(REED_MAT, shape::SLAB)), ([0, 1, 0], st(LEAVES_BLOOM, shape::SLAB))]);
    k.mover(v(2.5, 1.0, cz as f32 + 0.5), Motion::Slide { axis: 1, far: 5.0, every: 34.0, rest: 0.18, late: 0.0 }, b);
    k.smoke(cx + 12, 13, cz);
    // the garden it is made of
    k.meadow((0, 0, w - 1, 4), 1, 0.8, &[LAVENDER, WILD_ROSE, PEONY, LILY_FLOWER, TULIP]);
    k.meadow((0, 5, w - 1, d - 1), 1, 0.45, &[LAVENDER, WILD_ROSE, PEONY, HYDRANGEA]);
    for z in 0..5 {
        k.put(cx - 2, 1, z, st(HEDGE, shape::SLAB));
        k.put(cx + 1, 1, z, st(HEDGE, shape::SLAB));
        k.fill((cx - 1, 1, z), (cx, 1, z), AIR);
    }
    k.floor((cx - 1, 0, cx, 4), 0, |_, _| TILE_CHECK);
    k.floor((14, 2, 18, 4), 0, |_, _| TILE_CHECK);
    k.fill((14, 1, 0), (18, 1, 4), AIR);
    k.prop(p::BENCH, 16.5, 1.0, 3.6, 0.0);
    k.prop(p::STREET_LAMP, 3.5, 1.0, 1.0, 0.0);
    k.sign(cx - 1, 6, 4, N);
    k.entry(cx - 1, 0);
    k.storeys = 4;
    k.far([cx - 6, 0, cz - 4], [cx + 7, 4, cz + 5], 0.0, scent, scent, false);
    k.far([cx - 9, 3, cz - 5], [cx + 10, 16, cz + 6], 0.0, scent, GILT, false);
    k.far([cx - 6, 16, cz - 4], [cx + 7, 20, cz + 5], 0.4, tint, GILT, false);
    k.far([cx - 6, 24, cz - 1], [cx + 7, 33, cz + 2], 0.0, GLASS_FROST, GILT, false);
}

fn panorama(k: &mut Work) {
    k.sheet(58, 4);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2 + 1);
    let (fx, fz) = (cx as f32, cz as f32);
    let (wall, base, trim) = stone(k);
    let r = 14.4f32;
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { PAVER_WARM });
    // outside: a drum with sixteen sides' worth of pilasters
    for y in 0..=14 {
        k.ring(fx, fz, r - 1.0, r, y, if y <= 1 { base } else if y == 13 { FRIEZE } else if y == 14 { trim } else if y == 6 { DENTIL } else { wall });
    }
    k.disc(fx, fz, r - 1.0, 0, DIRT);
    k.about(fx, fz, r + 0.6, 24, 0.0, |c, x, z, _| {
        for y in 1..=12 {
            c.soft(x, y, z, if y == 1 { base } else if y == 12 { CAPITAL } else { trim });
        }
    });
    k.ring(fx, fz, r, r + 1.0, 14, st(trim, shape::SLAB_TOP));
    k.about(fx, fz, r + 0.7, 24, 0.0208, |c, x, z, _| c.soft(x, 12, z, LAMP_WARM));
    // the colours of every regiment that was in it, and between them the faces of those who paid for the painting
    let hues = [CARPET_RED, DAMASK_BLUE, DAMASK_GOLD, DAMASK_GREEN];
    for z in 0..d {
        for x in 0..w {
            let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
            let q = px.hypot(pz);
            if !(r - 0.65..=r + 0.36).contains(&q) {
                continue;
            }
            let bay = (px.atan2(-pz) / TAU).rem_euclid(1.0) * 24.0;
            if (bay.fract() - 0.5).abs() < 0.27 {
                for y in 3..=11 {
                    let m = match y { 3 | 5 => trim, 4 => MEDALLION, 7 => hues[bay as usize % 4], 8..=10 => hues[bay as usize % 4], 11 => GILT, _ => continue };
                    k.put(x, y, z, m);
                }
            }
        }
    }
    // the roof, with a ring of glass that lets in light and no view
    cap(k, fx, fz, r + 0.6, ROOF_ZINC, |t| 15.0 + 8.0 * t.powf(0.9));
    for z in 0..d {
        for x in 0..w {
            let q = ((x - cx) as f32).hypot((z - cz) as f32);
            if (8.0..10.4).contains(&q) {
                for y in 15..=22 {
                    let s = k.c.get(x, y, z);
                    if id(s) == ROOF_ZINC {
                        k.put(x, y, z, st(GLASS_FROST, meta(s)));
                    }
                }
            }
        }
    }
    for y in 21..=25 {
        k.ring(fx, fz, 1.6, 2.4, y, if y == 25 || y == 21 { trim } else { GLASS_AMBER });
    }
    cap(k, fx, fz, 3.2, ROOF_ZINC, |t| 26.0 + 2.6 * t);
    k.post(cx, cz, 28, 29, st(GILT, shape::THIN));
    // he went up in it to make his sketches. Nobody has wound him down
    let (c0, c1) = ([CARPET_RED, DAMASK_BLUE, DAMASK_GREEN][k.r.below(3)], DAMASK_GOLD);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -7..=7i16 {
        for y in -8..=7i16 {
            for z in -7..=7i16 {
                let round = |x: i16, y: i16, z: i16| {
                    let t = if y < 0 { 1.0 + (y as f32 / 8.0).powi(2) * 0.9 } else { 1.0 };
                    ((x as f32).hypot(z as f32) * t).hypot(y as f32) <= 6.7
                };
                if round(x, y, z) && !(round(x + 1, y, z) && round(x - 1, y, z) && round(x, y + 1, z) && round(x, y - 1, z) && round(x, y, z + 1) && round(x, y, z - 1)) {
                    let slice = ((x as f32).atan2(z as f32) / TAU * 12.0).floor() as i32;
                    b.push(([x, y, z], if y.abs() < 1 { FRIEZE_GOLD } else if slice % 2 == 0 { c0 } else { c1 }));
                }
            }
        }
    }
    b.extend([([0, -9, 0], EMBER), ([0, -10, 0], st(STEEL_DARK, shape::SLAB_TOP))]);
    for (x, z) in [(1i16, 1i16), (-1, 1), (1, -1), (-1, -1)] {
        b.extend((-12..=-7i16).map(|y| ([x, y, z], st(ROPE_BALE, shape::THIN))));
    }
    for x in -1..=1i16 {
        for z in -1..=1i16 {
            b.push(([x, -14, z], st(REED_MAT, shape::SLAB_TOP)));
            if x != 0 || z != 0 {
                b.push(([x, -13, z], st(REED_MAT, if x != 0 && z != 0 { shape::CUBE } else if x != 0 { shape::PANEL + if x > 0 { E } else { W } as u16 } else { shape::PANEL + if z > 0 { S } else { N } as u16 })));
            }
        }
    }
    b.extend((-19..=-15i16).map(|y| ([0, y, 0], st(ROPE_BALE, shape::THIN))));
    k.carry(v(fx + 0.5, 48.0, fz + 0.5), Motion::Slide { axis: 1, far: 1.6, every: 17.0, rest: 0.0, late: 0.0 }, b, &[(p::DUMMY, [0.0, -13.4, 0.1], 0.4)]);
    k.post(cx, cz, 30, 31, st(ROPE_BALE, shape::THIN));
    // ---- inside: an evening, a city, and an army going home from it
    let hot = 0.52f32; // where the city burns
    let coats = [HULL_RED, GLAZED_LAPIS, SIDING_WHITE, HULL_GREEN];
    let coat = coats[k.r.below(4)];
    let seed = k.r.below(1000) as i32;
    let bump = |a: f32, n: f32| ((a * TAU * n + seed as f32).sin() * 0.6 + (a * TAU * (n * 2.0 + 1.0)).sin() * 0.4) * 0.5 + 0.5;
    for z in cz - 13..=cz + 13 {
        for x in cx - 13..=cx + 13 {
            let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
            let q = px.hypot(pz);
            if !(12.0..13.45).contains(&q) {
                continue;
            }
            let a = (px.atan2(-pz) / TAU).rem_euclid(1.0);
            let heat = (1.0 - (a - hot).abs() * 6.0).max(0.0);
            let hill = 9.0 + bump(a, 3.0) * 1.8 * (1.0 - heat);
            let step = (a * 82.0) as i32;
            for y in 4..=14 {
                let h = y as f32;
                let tower = heat > 0.1 && h < 8.6 + ((step * 7 + seed) % 5) as f32 * 0.9 * heat.max(0.5);
                let m = if h < 7.0 && y >= 6 && step % 2 == 0 && heat < 0.4 && !(0.94..0.98).contains(&a) {
                    // they are walking away, and every one of them has turned to look at whoever is standing in the middle
                    if y == 6 { coat } else { MEDALLION }
                } else if y == 7 && step % 2 == 0 && heat < 0.4 {
                    MEDALLION
                } else if y == 8 && step % 6 == 0 && heat < 0.4 {
                    CARPET_RED
                } else if h < 8.0 {
                    if (step + y) % 5 == 0 { MOSS } else { PLASTER_GREEN }
                } else if tower {
                    if (step * 3 + y) % 4 == 0 { EMBER } else { BLACK_BRICK }
                } else if h < hill {
                    PLASTER_TEAL
                } else if y <= 10 {
                    if heat > 0.0 { PLASTER_RED } else { PLASTER_YELLOW }
                } else if y == 11 {
                    if heat > 0.3 { PLASTER_YELLOW } else { PLASTER_PINK }
                } else {
                    if heat > 0.55 && (step + y) % 3 == 0 { CONCRETE_DARK } else { PLASTER_BLUE }
                };
                k.put(x, y, z, m);
            }
        }
    }
    // the ground between, which is real, and comes up to the painted ground so neatly that nobody finds the place
    let up = |x: i32, z: i32| {
        let q = ((x - cx) as f32).hypot((z - cz) as f32);
        5.0 + bump((x as f32 * 0.03 + z as f32 * 0.05).fract(), 1.0) * 0.8 - (6.5 - q).max(0.0) * 0.4 + ((q - 10.0).max(0.0) * 0.3)
    };
    for z in cz - 12..=cz + 12 {
        for x in cx - 12..=cx + 12 {
            let q = ((x - cx) as f32).hypot((z - cz) as f32);
            if q < 12.0 && q > 3.0 {
                let h = up(x, z);
                let m = [COARSE_DIRT, MOSS, DIRT, GRASS][((x * 7 + z * 13).rem_euclid(9) / 3 + (q > 9.0) as i32) as usize % 4];
                k.fill((x, 1, z), (x, h as i32 - 1, z), DIRT);
                k.put(x, h as i32, z, m);
                k.fill((x, h as i32 + 1, z), (x, 14, z), AIR);
            }
        }
    }
    let on = |a: f32, q: f32| { let (x, z) = out(fx + 0.5, fz + 0.5, a, q); (x, up(x.floor() as i32, z.floor() as i32).floor() + 1.0, z) };
    for (kind, a, q, dir) in [(p::CART, 0.12f32, 8.6f32, 0.4f32), (p::BONE_PILE, 0.2, 7.4, 1.0), (p::BARREL, 0.24, 9.8, 0.0), (p::BONE_PILE, 0.44, 9.4, 2.0), (p::TRUNK, 0.6, 8.2, 2.3), (p::CART, 0.7, 9.2, 2.9), (p::BARROW, 0.86, 7.8, 1.2)] {
        let (x, y, z) = on(a, q);
        k.prop(kind, x, y, z, dir);
    }
    for (a, q) in [(0.3f32, 9.6f32), (0.66, 10.2), (0.9, 9.6)] {
        let (x, y, z) = on(a, q);
        k.tree(Tree::Dead, x as i32, y as i32, z as i32);
    }
    // two guns
    for (a, q) in [(0.38f32, 8.4f32), (0.78, 8.0)] {
        let (x, y, z) = on(a, q);
        let (x, y, z) = (x as i32, y as i32, z as i32);
        k.put(x, y, z, st(DARK_OAK, shape::SLAB));
        k.put(x, y + 1, z, BRASS);
        k.put(x + if x > cx { 1 } else { -1 }, y + 1, z, st(BRASS, shape::BEAM_X));
        for t in [-1, 1] {
            k.put(x, y, z + t, st(DARK_OAK, shape::PANEL + if t < 0 { S } else { N } as u16));
        }
    }
    // one of them is on this side of the canvas
    let (x, y, z) = on(0.955, 10.6);
    let (x, y, z) = (x as i32, y as i32, z as i32);
    k.put(x, y, z, coat);
    k.put(x, y + 1, z, st(MEDALLION, shape::CUBE));
    // the sun goes all the way round, and never sets
    let ball = (-1..=1i16).flat_map(|a| (-1..=1i16).flat_map(move |b| (-1..=1i16).map(move |c| [a, b, c]))).filter(|q| q.iter().map(|v| v.abs()).sum::<i16>() < 3).map(|q| (q, if q.iter().map(|v| v.abs()).sum::<i16>() < 2 { LAMP_WARM } else { st(LAMP_WARM, shape::POST) })).collect();
    k.mover(v(fx + 0.5, 12.0, fz + 0.5), Motion::Ring { axis: 1, r: 10.4, rate: 0.0016, late: 0.3 }, ball);
    // one comes in under the hill, in the dark, and up into the middle of it
    k.fill((cx - 2, 0, 3), (cx + 2, 4, cz), BLACK_MARBLE);
    k.fill((cx - 1, 1, 3), (cx + 1, 3, cz - 1), AIR);
    k.fill((cx - 1, 0, 0), (cx + 1, 0, cz), CARPET_RED);
    for z in (6..cz - 3).step_by(4) {
        k.put(cx - 2, 2, z, CANDLE);
        k.put(cx - 2, 2, z, st(LAMP_WARM, shape::CUBE));
    }
    k.drum(fx, fz, 3.3, 1, 7, BLACK_MARBLE);
    k.fill((cx - 1, 1, cz - 4), (cx + 1, 3, cz - 2), AIR);
    k.disc(fx, fz, 4.4, 8, HERRING_DARK);
    k.fill((cx - 2, 9, cz - 2), (cx + 2, 12, cz + 2), AIR);
    k.snail((fx, fz), (0.8, 2.0), (0, 8), 0.0, 5.33, DARK_OAK, WROUGHT);
    k.post(cx, cz, 1, 14, st(GILT, shape::POST));
    k.verge((cx - 5, cz - 5, cx + 5, cz + 5), 9, WROUGHT);
    // a parasol over it, so that nobody can see where the light comes from
    cap(k, fx, fz, 5.4, DAMASK_RED, |t| 13.0 + 2.0 * t);
    k.ring(fx, fz, 4.8, 5.4, 12, st(DAMASK_GOLD, shape::SLAB_TOP));
    k.about(fx, fz, 4.4, 8, 0.0625, |c, x, z, _| c.fill((x, 9, z), (x, 12, z), st(GILT, shape::THIN)));
    k.put(cx, 12, cz - 1, st(LANTERN, 1));
    for a in [0.25f32, 0.75] {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 3.2);
        k.prop(p::BENCH, x, 9.0, z, a * 4.0);
    }
    k.prop(p::TELESCOPE, fx + 0.5, 9.0, fz + 3.6, 2.0);
    k.place("gallery", (cx - 3, cz - 3, cx + 3, cz + 3), 9);
    // the front
    for x in cx - 5..=cx + 5 {
        let a = (x - cx).abs();
        for z in 1..=3 {
            k.put(x, 8, z, if z == 1 { FRIEZE } else { trim });
            for h in 0..=(5 - a) / 2 {
                k.put(x, 9 + h, z, if a == 5 || h == (5 - a) / 2 { trim } else if z == 1 && a < 2 && h == 1 { MEDALLION } else { wall });
            }
        }
        if a == 5 || a == 2 {
            k.column(x, 1, 1, 7, COLUMN, CAPITAL);
        }
        for y in 1..=7 {
            if a >= 2 {
                k.soft(x, y, 3, wall);
            } else if y > 3 {
                k.put(x, y, 3, if y == 4 { GILT } else { wall });
            }
        }
    }
    k.fill((cx - 1, 1, 0), (cx + 1, 3, 2), AIR);
    for x in [cx - 1, cx, cx + 1] {
        k.door(x, 1, 3, N, DOOR_GILT);
    }
    k.bench(ST_REGISTER, cx + 4, 1, 2, W);
    k.prop(p::STOOL, cx as f32 + 5.6, 1.0, 2.5, 3.0);
    for q in [-1.0f32, 1.0] {
        k.prop(p::STREET_LAMP, fx + 0.5 + q * 7.4, 1.0, 1.0, 0.0);
        k.prop(p::BENCH, fx + 0.5 + q * 10.4, 1.0, 1.6, 0.0);
    }
    k.sign(cx, 6, 2, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 14, 0, cz - 14], [cx + 15, 15, cz + 15], 0.0, wall, ROOF_ZINC, false);
    k.far([cx - 14, 15, cz - 14], [cx + 15, 23, cz + 15], 0.8, ROOF_ZINC, ROOF_ZINC, false);
    k.far([cx - 6, 42, cz - 6], [cx + 7, 55, cz + 7], 0.3, c0, c1, false);
}

fn balance(k: &mut Work) {
    k.sheet(54, 10);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2);
    let (fx, fz) = (cx as f32, cz as f32);
    let (wall, base, trim) = stone(k);
    let iron = if k.o.tier >= 3 { GILT } else { ROOF_PATINA };
    let (r, eave) = (11.4f32, 13);
    // three steps up all the way round, and columns nobody can count
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PLAZA } else { PAVER });
    k.disc(fx, fz, 15.4, 0, base);
    k.ring(fx, fz, 14.6, 15.4, 1, st(trim, shape::SLAB));
    k.disc(fx, fz, 14.4, 1, trim);
    k.disc(fx, fz, r - 1.0, 1, MARBLE);
    k.drum(fx, fz, r, 2, eave, wall);
    k.disc(fx, fz, r - 1.0, 1, MARBLE);
    k.ring(fx, fz, r - 1.0, r, 2, base);
    k.about(fx, fz, 13.6, 24, 0.0208, |c, x, z, _| {
        for y in 2..=11 {
            c.put(x, y, z, if y == 2 { base } else if y == 11 { CAPITAL } else { COLUMN });
        }
    });
    k.ring(fx, fz, r - 1.0, 14.4, 12, FRIEZE);
    k.ring(fx, fz, r, 15.0, 13, st(trim, shape::CUBE));
    k.ring(fx, fz, 14.4, 15.2, 14, BALUSTER);
    k.ring(fx, fz, r, 14.0, 13, ROOF_ZINC);
    k.about(fx, fz, 12.5, 24, 0.0, |c, x, z, _| c.soft(x, 11, z, st(LAMP_WARM, shape::SLAB_TOP)));
    k.about(fx, fz, 13.0, 16, 0.0312, |c, x, z, _| c.soft(x, 14, z, LAMP_WARM));
    // tall windows between them
    for i in 0..12 {
        let a = i as f32 / 12.0;
        if i == 0 {
            continue;
        }
        for t in -1..=1 {
            let (x, z) = spot(fx, fz, a + t as f32 * 0.013, r - 0.4);
            for y in 4..=10 {
                if k.c.is_solid(x, y, z) {
                    k.put(x, y, z, if y == 4 || y == 10 { trim } else { GLASS_BRONZE });
                }
            }
        }
    }
    // the dome: iron ribs, glass between, and what stands on it weighs forty tons
    let dome = |t: f32| 14.0 + 11.0 * (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt();
    cap(k, fx, fz, r, GLASS, dome);
    for z in 0..d {
        for x in 0..w {
            let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
            let (q, a) = (px.hypot(pz), px.atan2(pz) / TAU * 16.0);
            for y in 14..=26 {
                let s = k.c.get(x, y, z);
                if id(s) == GLASS && ((a - a.round()).abs() / 16.0 * TAU * q < 0.6 || q > r - 0.7 || y == 20) {
                    k.put(x, y, z, st(iron, meta(s)));
                }
            }
        }
    }
    k.disc(fx, fz, 3.4, 24, iron);
    k.about(fx, fz, 4.4, 8, 0.0, |c, x, z, _| c.put(x, 23, z, LAMP));
    k.disc(fx, fz, 3.0, 25, trim);
    k.disc(fx, fz, 2.2, 26, trim);
    for y in 27..=43 {
        let q = if y == 27 { 1.6 } else if y % 6 == 0 { 1.2 } else { 0.8 };
        k.disc(fx, fz, q, y, if y % 6 == 0 || y == 27 { GILT } else { iron });
    }
    // Justice sold the blindfold. She holds nothing: it all hangs from her head
    k.ball(v(fx + 0.5, 46.4, fz + 0.5), v(1.5, 1.7, 1.5), ASHLAR_WHITE);
    k.put(cx, 46, cz - 1, MEDALLION);
    k.put(cx, 46, cz - 2, st(ASHLAR_WHITE, shape::PANEL + S as u16));
    k.about(fx, fz, 1.8, 8, 0.0, |c, x, z, _| c.put(x, 48, z, st(GOLD, shape::POST)));
    let beat = Motion::Swing { axis: 2, far: 0.16, every: 19.0, late: 0.0 };
    let long = 12i16;
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -long..=long {
        let a = x.abs();
        let m = if a % 4 == 0 { GILT } else { iron };
        b.push(([x, 0, 0], if a > 9 { st(m, shape::BEAM_X) } else { m }));
        if a < 7 && a > 0 {
            b.push(([x, 1, 0], st(m, shape::SLAB)));
        }
        if a < 4 {
            b.push(([x, -1, 0], st(m, shape::SLAB_TOP)));
        }
    }
    for s in [-long, long] {
        b.push(([s, 1, 0], st(GOLD, shape::POST)));
    }
    k.mover(v(fx + 0.5, 44.5, fz - 0.9), beat, b);
    let throw = 2.0 * long as f32 * 0.16f32.sin();
    for (s, late) in [(-1.0f32, 0.75f32), (1.0, 0.25)] {
        let mut b: Vec<([i16; 3], State)> = vec![];
        for x in -3..=3i16 {
            for z in -3..=3i16 {
                let q = (x as f32).hypot(z as f32);
                if q <= 3.4 {
                    b.push(([x, -10, z], if q > 2.6 { st(if (x + z) % 3 == 0 { LAMP_WARM } else { GILT }, shape::SLAB) } else { st(BRASS, shape::CARPET) }));
                }
                // in one pan is what the town is worth. The other is empty, and just as heavy
                if s < 0.0 && q < 2.2 {
                    b.push(([x, -9, z], if (x + z) % 2 == 0 { GOLD } else { st(GOLD, shape::SLAB) }));
                }
            }
        }
        for (ox, oz) in [(2i16, 2i16), (-2, 2), (2, -2), (-2, -2)] {
            for y in -9..=-1i16 {
                let t = -(y as f32) / 9.0;
                b.push(([(ox as f32 * t).round() as i16, y, (oz as f32 * t).round() as i16], CHAIN));
            }
        }
        b.push(([0, 0, 0], CHAIN));
        k.mover(v(fx + 0.5 + s * long as f32, 43.8 - throw * 0.5, fz - 0.9), Motion::Slide { axis: 1, far: throw, every: 19.0, rest: 0.0, late }, b);
    }
    // ---- inside: a pit in rings, each a little lower than the one before
    let hall = 2;
    for (i, q) in [8.2f32, 6.6, 5.0].into_iter().enumerate() {
        let y = 1 - i as i32;
        k.disc(fx, fz, q, y, AIR);
        k.disc(fx, fz, q, y - 1, if i == 2 { TILE_STAR } else { CARPET_GREEN });
        k.ring(fx, fz, q - 0.6, q, y, AIR);
        for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
            for t in -1..=1i32 {
                let far = (q + 0.35).floor() as i32;
                let (x, z) = (cx + dx * far + dz.abs() * t, cz + dz * far + dx.abs() * t);
                if k.free(x, y, z) {
                    k.put(x, y, z, st(trim, shape::STAIR + dir as u16));
                }
            }
        }
    }
    let pit = -1;
    // in the middle a rail with sand in it, where a price is what the last man to lose his voice said it was
    k.ring(fx, fz, 1.6, 2.3, pit, st(trim, shape::SLAB));
    k.disc(fx, fz, 1.0, pit, SAND);
    k.put(cx, pit + 1, cz, st(BRASS, shape::POST));
    k.put(cx, pit + 2, cz, BRASS);
    for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
        k.bench(ST_LECTERN, cx + dx * 3, pit, cz + dz * 3, dir);
    }
    // desks round the top, and boards over them with everybody's name and what they would fetch
    for i in 0..12 {
        let a = i as f32 / 12.0;
        if i % 3 == 0 {
            continue;
        }
        let (x, z) = spot(fx, fz, a, 9.4);
        let dir = ((a * 4.0).round() as usize) % 4;
        k.bench(if i % 4 == 1 { ST_REGISTER } else { ST_DESK }, x, hall, z, (dir + 2) % 4);
    }
    for z in cz - 11..=cz + 11 {
        for x in cx - 11..=cx + 11 {
            let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
            let q = px.hypot(pz);
            if !(r - 1.9..r - 0.9).contains(&q) {
                continue;
            }
            let a = (px.atan2(-pz) / TAU * 12.0).rem_euclid(1.0);
            if (0.32..0.68).contains(&a) {
                for y in 5..=9 {
                    if k.free(x, y, z) {
                        k.put(x, y, z, if y == 5 || y == 9 { DARK_OAK } else { BIO_TAG });
                    }
                }
            }
        }
    }
    k.place("bankhall", (cx - 3, cz - 3, cx + 3, cz + 3), pit);
    k.focus(cx, pit, cz + 2, N);
    // a gallery for the people it is about
    let up = 8;
    k.ring(fx, fz, 8.6, r - 1.0, up + 2, iron);
    k.ring(fx, fz, 8.6, r - 1.0, up + 2, HERRING_DARK);
    let turret = |k: &mut Work, a: f32, q: f32| {
        // where the ring is widest a stair goes up through it
        let (x, z) = spot(fx, fz, a, q);
        k.snail((x as f32, z as f32), (0.8, 1.6), (1, up + 2), a + 0.5, 6.0, iron, WROUGHT);
        k.post(x, z, 2, up + 4, st(GILT, shape::POST));
    };
    turret(k, 0.625, 8.2);
    turret(k, 0.375, 8.2);
    k.verge((cx - 11, cz - 11, cx + 11, cz + 11), up + 3, WROUGHT);
    for i in 0..8 {
        let a = i as f32 / 8.0;
        if i % 4 != 0 && i != 3 && i != 5 {
            let (x, z) = out(fx + 0.5, fz + 0.5, a, 9.8);
            k.prop(p::BENCH, x, up as f32 + 3.0, z, (a + 0.5) * 4.0);
        }
    }
    // the bell that begins it, and the bell that ends it, are the same bell
    k.carry(v(fx + 0.5, 23.5, fz + 0.5), Motion::Swing { axis: 0, far: 0.1, every: 7.0, late: 0.0 }, (0..6i16).map(|y| ([0, -y, 0], CHAIN)).collect(), &[(p::BELL, [0.0, -6.8, 0.0], 0.0)]);
    for a in [0.125f32, 0.375, 0.625, 0.875] {
        let (x, z) = spot(fx, fz, a, 7.0);
        k.put(x, up + 1, z, AIR);
        let (x, z) = spot(fx, fz, a, 9.0);
        k.soft(x, up + 1, z, st(LANTERN, 1));
    }
    // and under the sand the strongroom, which one comes down to from behind
    let deep = -8;
    k.fill((cx - 6, deep - 1, cz - 6), (cx + 6, pit - 2, cz + 6), RUSTIC_DARK);
    k.hollow((cx - 5, cz - 5, cx + 5, cz + 5), deep, deep + 3);
    k.floor((cx - 5, cz - 5, cx + 5, cz + 5), deep - 1, |x, z| if (x + z) % 2 == 0 { BLACK_MARBLE } else { STEEL_DARK });
    let (sx, sz) = (cx, cz + 9);
    for y in deep - 1..=1 {
        k.ring(sx as f32, sz as f32, 1.6, 2.4, y, if y == 1 { MARBLE } else { RUSTIC_DARK });
        k.disc(sx as f32, sz as f32, 1.4, y, AIR);
    }
    k.disc(sx as f32, sz as f32, 1.4, deep - 1, STEEL_DARK);
    k.snail((sx as f32, sz as f32), (0.8, 1.4), (deep - 1, 1), 0.0, 4.0, STEEL_DARK, AIR);
    k.post(sx, sz, deep, 1, st(BRASS, shape::POST));
    k.fill((sx, deep, sz - 4), (sx, deep + 2, sz - 2), AIR);
    k.door(sx, deep, sz - 3, N, DOOR_STEEL);
    k.verge((sx - 3, sz - 3, sx + 3, sz + 3), 2, WROUGHT);
    k.bench(ST_VAULT, cx - 3, deep, cz - 4, S);
    k.bench(ST_VAULT, cx + 3, deep, cz - 4, S);
    k.bench(ST_DESK, cx + 3, deep, cz + 3, N);
    for (i, (x, z)) in [(-4.0f32, 0.0f32), (-4.0, 2.0), (4.5, 0.0), (-2.0, -0.5), (1.6, -0.5)].into_iter().enumerate() {
        k.prop([p::GOLD_BARS, p::SAFE, p::GOLD_BARS, p::TAG_BIN, p::GOLD_BARS][i], fx + 0.5 + x, deep as f32, fz + 0.5 + z, if x < 0.0 { 1.0 } else { 3.0 });
    }
    k.put(cx, deep + 3, cz, st(LANTERN, 1));
    k.put(cx - 4, deep + 3, cz + 4, st(LANTERN, 1));
    k.place("strongroom", (cx - 5, cz - 5, cx + 5, cz + 5), deep);
    // the way in
    k.fill((cx - 2, 0, 0), (cx + 2, 1, 4), AIR);
    for x in cx - 3..=cx + 3 {
        k.put(x, 0, 0, trim);
        k.put(x, 0, 1, trim);
        k.fill((x, 0, 1), (x, 0, 4), trim);
        k.put(x, 1, 1, st(trim, shape::STAIR + S as u16));
        k.fill((x, 1, 2), (x, 1, 5), trim);
        k.fill((x, 2, 0), (x, 5, 3), AIR);
    }
    for x in cx - 2..=cx + 2 {
        let a = (x - cx).abs();
        for y in 2..=8 {
            for z in 3..=5 {
                if k.c.is_solid(x, y, z) && z >= 4 {
                    k.put(x, y, z, if a == 2 || y > 5 { GILT } else { AIR });
                }
            }
        }
        k.put(x, 7, 4, if a == 0 { MEDALLION } else { FRIEZE_GOLD });
    }
    for x in cx - 1..=cx + 1 {
        k.fill((x, 2, 4), (x, 4, 7), AIR);
        k.door(x, 2, 5, N, DOOR_GILT);
        k.put(x, 4, 5, GLASS_AMBER);
    }
    for q in [-1.0f32, 1.0] {
        // a bull and a bear were ordered. What came was two of the same thing
        let c = v(fx + 0.5 + q * 11.0, 1.0, 3.2);
        k.fill((c.x as i32 - 1, 1, 2), (c.x as i32 + 1, 2, 4), base);
        k.ball(c + v(0.0, 3.6, 0.6), v(1.5, 1.4, 2.0), BRASS);
        k.ball(c + v(0.0, 4.6, -1.4), v(1.0, 1.1, 1.0), BRASS);
        for t in [-1.0f32, 1.0] {
            k.limb(c + v(t * 0.8, 5.4, -1.4), c + v(t * 1.7, 6.6, -1.9), 0.5, 0.4, GOLD);
            k.limb(c + v(t * 0.9, 1.6, -0.6), c + v(t * 0.8, 3.0, 0.0), 0.5, 0.5, BRASS);
        }
        k.prop(p::STREET_LAMP, fx + 0.5 + q * 7.4, 1.0, 0.8, 0.0);
    }
    k.sign(cx, 8, 3, N);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 14, 0, cz - 14], [cx + 15, 14, cz + 15], 0.0, wall, ROOF_ZINC, true);
    k.far([cx - 11, 14, cz - 11], [cx + 12, 26, cz + 12], 0.7, GLASS, iron, false);
    k.far([cx - 1, 26, cz - 1], [cx + 2, 48, cz + 2], 0.0, iron, GOLD, false);
    k.far([cx - 12, 44, cz - 1], [cx + 13, 46, cz + 1], 0.0, iron, GOLD, false);
}

/// A gramophone's horn from `a` by way of `b`, with its mouth at `c`: brass outside, `lining` within, eight petals, and
/// one can look right down it.
fn horn(k: &mut Work, a: Vec3, b: Vec3, c: Vec3, wide: f32, lining: Id) {
    let n = 18;
    let at = |t: f32| { let u = 1.0 - t; a * u * u + b * 2.0 * u * t + c * t * t };
    let lo = (a.min(b).min(c) - Vec3::splat(wide + 1.0)).max(Vec3::ZERO);
    let hi = (a.max(b).max(c) + Vec3::splat(wide + 1.0)).min(v(k.w as f32, 200.0, k.d as f32));
    let out = (at(1.0) - at(0.97)).normalize();
    // how far along it a point is, how far from the middle of it, how wide it is there, and at which petal
    let on = |q: Vec3| {
        let (mut far, mut t) = (f32::MAX, 0.0f32);
        for i in 0..n {
            let (p0, p1) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
            let u = ((q - p0).dot(p1 - p0) / (p1 - p0).length_squared()).clamp(0.0, 1.0);
            let l = (q - p0.lerp(p1, u)).length();
            if l < far {
                (far, t) = (l, (i as f32 + u) / n as f32);
            }
        }
        let side = out.cross(Vec3::Y).normalize();
        let petal = (q - at(t)).dot(side).atan2((q - at(t)).dot(side.cross(out))) / TAU * 8.0;
        let edge = (petal - petal.floor() - 0.5).abs() * 2.0;
        (far, t, (0.8 + (wide - 0.8) * t.powf(3.4)) * (1.0 - 0.1 * edge * edge * t * t), edge)
    };
    k.carve(lo, hi, |q| { let (far, _, size, _) = on(q); far <= size && (q - c).dot(out) <= 0.4 }, |q| {
        let (far, t, size, edge) = on(q);
        if t > 0.6 && far < size - 1.3 { AIR } else if t > 0.965 && edge < 0.2 { LAMP_WARM } else if t > 0.965 || t > 0.6 && edge > 0.74 { GILT } else if t > 0.6 && (q - at(t)).dot(out) > -0.2 * size && far < size { lining } else { BRASS }
    });
}

fn talking_tower(k: &mut Work) {
    k.sheet(60, 8);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2);
    let (fx, fz) = (cx as f32, cz as f32);
    let (wall, base, trim) = stone(k);
    let lining = k.pick(&[GLAZED_OXBLOOD, DAMASK_RED, GLAZED_LAPIS]);
    let (wood, panel) = if k.o.tier >= 2 { (CHERRY, PANEL_DARK) } else { (DARK_OAK, PANEL_OAK) };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 2 + z) % 5 == 0 { PAVER_DARK } else { PAVER });
    // below, the hall; above, the shaft everything is blown up
    let (r0, eave, r1) = (9.4f32, 7, 4.4f32);
    let (room, top) = (28, 34);
    k.drum(fx, fz, r0, 1, eave, wall);
    k.disc(fx, fz, r0, 0, TILE_OCTAGON);
    k.ring(fx, fz, r0 - 1.0, r0, 1, base);
    k.ring(fx, fz, r0 - 1.0, r0 + 0.8, eave, FRIEZE);
    k.disc(fx, fz, r0 - 1.0, eave, COFFER_WHITE);
    k.about(fx, fz, r0 + 0.4, 16, 0.03125, |c, x, z, _| {
        for y in 1..eave {
            c.soft(x, y, z, if y == eave - 1 { CAPITAL_GOLD } else { trim });
        }
    });
    for i in 1..16 {
        for t in [-0.012f32, 0.0, 0.012] {
            let (x, z) = spot(fx, fz, i as f32 / 16.0 + t, r0 - 0.4);
            for y in 2..=5 {
                if k.c.is_solid(x, y, z) {
                    k.put(x, y, z, GLASS_AMBER);
                }
            }
        }
    }
    cap(k, fx, fz, r0 + 0.8, ROOF_PATINA, |t| eave as f32 + 1.0 + 3.6 * (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt());
    for y in eave + 1..room {
        k.ring(fx, fz, r1 - 1.0, r1, y, if y % 8 == 7 { trim } else if y % 8 == 0 { BRICK_BANDED } else { wall });
        k.disc(fx, fz, r1 - 1.0, y, AIR);
    }
    for y in [11, 19] {
        for (a, b) in DIR {
            k.fill((cx + a * 4, y, cz + b * 4), (cx + a * 4, y + 2, cz + b * 4), GLASS_AMBER);
        }
    }
    // tubes up the outside in glass, with somebody's news going up and somebody else's coming down
    for (i, a) in [0.125f32, 0.375, 0.625, 0.875].into_iter().enumerate() {
        let (x, z) = spot(fx, fz, a, r1 + 1.6);
        for y in 1..room - 1 {
            k.put(x, y, z, if y % 8 == 7 || y < 2 { BRASS } else { st(GLASS, shape::WALL) });
        }
        for y in (15..room).step_by(8) {
            k.soft(x + (cx - x).signum(), y, z, st(BRASS, shape::BEAM_X));
            k.soft(x, y, z + (cz - z).signum(), st(BRASS, shape::BEAM_Z));
        }
        let b = vec![([0, 0, 0], st(COPPER, shape::POST)), ([0, 1, 0], st(CARPET_RED, shape::POST))];
        k.mover(v(x as f32 + 0.5, 12.0, z as f32 + 0.5), Motion::Slide { axis: 1, far: room as f32 - 16.0, every: 9.0 + i as f32 * 3.1, rest: 0.12, late: i as f32 * 0.23 }, b);
    }
    // at the head of it, the machine. It hears everything, and says it again at four in the morning
    for (y, e) in [(room - 3, 5), (room - 2, 6), (room - 1, 7), (room, 8)] {
        for z in -e..=e {
            for x in -e..=e {
                if y == room || k.free(cx + x, y, cz + z) && (x as f32).hypot(z as f32) > 3.6 {
                    k.put(cx + x, y, cz + z, if y == room { if x.abs() == 8 || z.abs() == 8 { if (x + z) % 4 == 0 { LAMP_WARM } else { GILT } } else { HERRING_DARK } } else { wood });
                }
            }
        }
    }
    for y in room + 1..=top {
        for z in -7..=7i32 {
            for x in -7..=7i32 {
                let (a, b) = (x.abs(), z.abs());
                let along = if a == 7 { b } else { a };
                let s = if y == top { if a == 7 || b == 7 { GILT } else { COFFER_WOOD } } else if a < 7 && b < 7 { AIR } else if a == 7 && b == 7 || along == 6 { GILT } else if y == room + 1 || y == top - 1 { wood } else if along % 4 == 2 { wood } else if y == room + 2 { panel } else { GLASS_AMBER };
                k.put(cx + x, y, cz + z, s);
            }
        }
    }
    for x in -8..=8 {
        for z in -8..=8i32 {
            if i32::abs(x) == 8 || z.abs() == 8 {
                k.put(cx + x, top, cz + z, st(wood, shape::SLAB_TOP));
            }
        }
    }
    // the record is as big as a threshing floor. Everybody in the town is on it
    let mut b: Vec<([i16; 3], State)> = vec![([0, 1, 0], st(GOLD, shape::POST))];
    for x in -7..=7i16 {
        for z in -7..=7i16 {
            let q = (x as f32).hypot(z as f32);
            if q <= 6.6 {
                b.push(([x, 0, z], st(if q < 2.3 { if x < 0 { lining } else { GILT } } else if (q as i32) % 2 == 0 { CLAD_BLACK } else { BLACK_MARBLE }, shape::SLAB)));
            }
        }
    }
    k.mover(v(fx + 0.5, top as f32 + 1.05, fz + 0.5), Motion::Spin { axis: 1, rate: 0.11 }, b);
    // the arm, with a needle like a harpoon
    let (tf, back) = (top as f32, fz + 9.4);
    k.fill((cx - 1, room, cz + 8), (cx + 1, top + 1, cz + 10), wood);
    k.fill((cx - 1, top + 1, cz + 8), (cx + 1, top + 1, cz + 10), GILT);
    k.limb(v(fx + 0.5, tf + 3.6, back), v(fx + 4.6, tf + 4.2, fz + 3.0), 0.8, 0.7, BRASS);
    k.ball(v(fx + 4.8, tf + 4.0, fz + 2.2), v(1.3, 1.3, 1.1), GILT);
    k.put(cx + 4, top + 2, cz + 1, st(STEEL_DARK, shape::POST));
    horn(k, v(fx + 0.5, tf + 1.6, back), v(fx + 0.5, tf + 19.0, back + 3.0), v(fx + 0.5, tf + 12.6, fz - 9.8), 8.6, lining);
    // a crank, which nobody turns
    let mut b: Vec<([i16; 3], State)> = vec![([0, 0, 0], GILT), ([1, 0, 0], st(BRASS, shape::BEAM_X))];
    b.extend((0..4i16).map(|y| ([2, y, 0], st(BRASS, shape::POST))));
    b.extend([([3, 3, 0], st(wood, shape::BEAM_X)), ([4, 3, 0], st(wood, shape::BEAM_X))]);
    k.mover(v(fx + 8.6, room as f32 + 3.5, fz + 0.5), Motion::Spin { axis: 0, rate: 0.13 }, b);
    // a stair inside the shaft, right up to where they listen
    k.fill((cx - 3, room, cz - 3), (cx + 3, room, cz + 3), HERRING_DARK);
    k.snail((fx, fz), (0.8, 2.2), (0, room), 0.5, 6.0, if k.o.tier >= 2 { trim } else { DARK_OAK }, WROUGHT);
    k.post(cx, cz, 1, room + 1, st(BRASS, shape::POST));
    for y in (eave + 4..room - 2).step_by(6) {
        k.put(cx + 3, y, cz, st(LAMP_WARM, shape::SLAB_TOP));
    }
    k.verge((cx - 3, cz - 3, cx + 3, cz + 3), room + 1, WROUGHT);
    // they sit all round it with trumpets to their ears, and write
    for (i, (x, z, dir)) in [(-4, -5, S), (0, -5, S), (4, -5, S), (-5, 0, E), (5, 0, W), (-4, 5, N), (4, 5, N)].into_iter().enumerate() {
        k.bench([ST_DESK, ST_LECTERN, ST_DESK][i % 3], cx + x, room + 1, cz + z, dir);
        k.prop(p::STOOL, fx + 0.5 + x as f32 + DIR[dir].0 as f32 * 1.1, room as f32 + 1.0, fz + 0.5 + z as f32 + DIR[dir].1 as f32 * 1.1, (dir as f32 + 2.0) % 4.0);
    }
    for (kind, x, z, dir) in [(p::FILES, -5.6f32, 3.0f32, 1.0f32), (p::RADIO, 5.6, 3.0, 3.0), (p::BOOK_STACK, -5.6, -3.0, 1.0), (p::FILES, 0.0, 5.6, 0.0), (p::PHONE, 5.6, -3.0, 3.0)] {
        k.prop(kind, fx + 0.5 + x, room as f32 + 1.0, fz + 0.5 + z, dir);
    }
    for (x, z) in [(3, 3), (-3, -3), (3, -3), (-3, 3)] {
        k.put(cx + x, top - 1, cz + z, st(LANTERN, 1));
    }
    k.place("office", (cx - 6, cz - 6, cx + 6, cz + 6), room + 1);
    // the hall
    for (i, x) in (cx - 5..=cx + 5).step_by(5).enumerate() {
        let z = cz + if i == 1 { 6 } else { 5 };
        k.bench([ST_REGISTER, ST_DESK, ST_COUNTER][i], x, 1, z, N);
    }
    for q in [-1.0f32, 1.0] {
        k.prop(p::BENCH, fx + 0.5 + q * 7.4, 1.0, fz + 0.5, if q > 0.0 { 3.0 } else { 1.0 });
        k.prop(p::MAILBOX, fx + 0.5 + q * 5.4, 1.0, fz - 5.0, 2.0);
    }
    k.place("post", (cx - 6, cz - 6, cx + 6, cz + 6), 1);
    for (x, z) in [(cx - 5, cz - 3), (cx + 5, cz - 3), (cx - 5, cz + 3), (cx + 5, cz + 3)] {
        k.put(x, eave - 1, z, st(LANTERN, 1));
    }
    // below, the letters nobody came for. They are read out too
    k.fill((cx - 7, -6, cz - 5), (cx + 7, -1, cz + 5), BROWN_BRICK);
    k.hollow((cx - 6, cz - 4, cx + 6, cz + 4), -5, -1);
    k.floor((cx - 6, cz - 4, cx + 6, cz + 4), -6, |_, _| PAVER_DARK);
    k.flight((cx + 6, -5, cz + 4), W, 6, 1, STONE_BRICK, STONE_BRICK);
    k.fill((cx + 1, 0, cz + 4), (cx + 4, 0, cz + 4), AIR);
    for x in cx + 1..=cx + 4 {
        k.put(x, 1, cz + 3, st(WROUGHT, shape::PLATE + S as u16));
    }
    k.put(cx + 5, 1, cz + 4, AIR);
    for i in 0..5 {
        k.prop([p::FILES, p::BOOK_STACK, p::FILES, p::TRUNK, p::FILES][i], fx - 4.6 + i as f32 * 2.3, -5.0, fz - 3.2, 2.0);
    }
    k.bench(ST_DESK, cx - 5, -5, cz + 1, E);
    k.prop(p::STOOL, fx - 3.0, -5.0, fz + 1.5, 3.0);
    k.prop(p::PHONE, fx - 3.4, -5.0, fz + 4.0, 0.0);
    k.put(cx, -1, cz - 2, st(LANTERN, 1));
    k.place("sorting", (cx - 6, cz - 4, cx + 6, cz + 2), -5);
    // the door
    k.fill((cx - 2, 1, cz - 11), (cx + 2, 6, cz - 9), trim);
    k.fill((cx - 1, 1, cz - 11), (cx + 1, 4, cz - 8), AIR);
    for x in cx - 1..=cx + 1 {
        k.put(x, 4, cz - 9, GLASS_AMBER);
        k.door(x, 1, cz - 9, N, DOOR_GREEN);
        k.put(x, 7, cz - 11, st(trim, shape::STAIR + S as u16));
        k.put(x, 7, cz - 10, trim);
    }
    k.put(cx, 5, cz - 11, MEDALLION);
    for q in [-1, 1] {
        k.prop(p::STREET_LAMP, fx + 0.5 + q as f32 * 5.0, 1.0, 0.8, 0.0);
        k.prop(p::BENCH, fx + 0.5 + q as f32 * 8.4, 1.0, 1.6, 0.0);
    }
    k.sign(cx, 6, cz - 12, N);
    k.entry(cx, 0);
    k.storeys = 5;
    k.far([cx - 9, 0, cz - 9], [cx + 10, 10, cz + 10], 0.0, wall, ROOF_PATINA, true);
    k.far([cx - 4, 10, cz - 4], [cx + 5, room, cz + 5], 0.0, wall, BRASS, true);
    k.far([cx - 8, room, cz - 8], [cx + 9, top + 1, cz + 9], 0.0, wood, BLACK_MARBLE, true);
    k.far([cx - 8, top + 4, cz - 9], [cx + 9, top + 21, cz - 3], 0.0, BRASS, lining, false);
    k.far([cx - 2, top + 2, cz - 3], [cx + 3, top + 14, cz + 11], 0.0, BRASS, BRASS, false);
}

/// A stair in steps of half a block, winding up inside something that leans: `mid` says where its middle is at a height.
#[allow(clippy::too_many_arguments)]
pub(super) fn coil(k: &mut Work, mid: impl Fn(f32) -> (f32, f32), (r0, r1): (f32, f32), (y0, y1): (i32, i32), from: f32, rise: f32, m: Id, rail: Id) {
    let lap = (rise * 2.0).round() as i32;
    let mut treads = vec![];
    for t in 0..=(y1 - y0) * 2 {
        let (cx, cz) = mid(y0 as f32 + t as f32 * 0.5);
        let n = r1.ceil() as i32 + 1;
        for z in cz.round() as i32 - n..=cz.round() as i32 + n {
            for x in cx.round() as i32 - n..=cx.round() as i32 + n {
                let (px, pz) = (x as f32 - cx, z as f32 - cz);
                let q = px.hypot(pz);
                if q < r0 - 0.35 || q > r1 + 0.35 {
                    continue;
                }
                let at = ((px.atan2(-pz) / TAU - from).rem_euclid(1.0) * lap as f32).round() as i32;
                // (a cell and a half to each step, so that no step is missing where the middle has moved on)
                let off = (t - at).rem_euclid(lap);
                if off == 0 || off == 1 && t > 0 {
                    treads.push((x, (y0 + 1) * 2 + t, z));
                }
            }
        }
    }
    treads.sort_by_key(|(x, t, z)| (*t, *x, *z));
    treads.dedup_by_key(|(x, t, z)| (*x, *z, t.div_euclid(2)));
    let foot = (y0 + 1) * 2;
    for (x, t, z) in &treads {
        let y = t.div_euclid(2);
        for h in 0..3 {
            k.put(*x, (t + 1).div_euclid(2) + h, *z, AIR);
        }
        if *t > foot {
            if t & 1 == 1 {
                k.put(*x, y - 1, *z, st(m, shape::SLAB_TOP));
                k.put(*x, y, *z, st(m, shape::SLAB));
            } else {
                k.put(*x, y - 1, *z, m);
            }
        }
    }
    let on: std::collections::HashSet<(i32, i32, i32)> = treads.iter().map(|(x, t, z)| (*x, (t + 1).div_euclid(2), *z)).collect();
    for (x, t, z) in &treads {
        let y = (t + 1).div_euclid(2);
        if !k.free(*x, y, *z) {
            continue;
        }
        let open: Vec<u16> = (0..4).filter(|d| {
            let (a, b) = (x + DIR[*d].0, z + DIR[*d].1);
            !(-1..=1).any(|h| on.contains(&(a, y + h, b))) && (0..=2).all(|h| k.free(a, y - h, b))
        }).map(|d| d as u16).collect();
        match open[..] {
            [a] => k.put(*x, y, *z, st(rail, shape::PLATE + a)),
            [a, b] if b == a + 1 => k.put(*x, y, *z, st(rail, shape::PLATE_L + a)),
            [0, 3] => k.put(*x, y, *z, st(rail, shape::PLATE_L + 3)),
            _ => {}
        }
    }
}

fn iron_tower(k: &mut Work) {
    // it was to be taken down after twenty years. Nobody will say who decided that it should not be
    k.sheet(168, 8);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let (wall, base, trim) = stone(k);
    let (iron, lace) = [(CORTEN, RUST_PLATE), (RIVETED, STEEL_DARK), (ROOF_PATINA, VERDIGRIS)][k.r.below(3)];
    // half its width at a height, and how wide each of the four legs is there
    let wide = |y: f32| (33.6 * (-y / 51.0).exp()).max(3.7);
    let leg = |y: f32| 12.4 * (-y / 78.0).exp();
    let (p1, p2, p3) = (30, 58, 128);
    let corners = [(-1i32, -1i32), (1, -1), (1, 1), (-1, 1)];
    let sides = |k: &mut Work, u: i32, y: i32, r: i32, s: State| {
        for (dx, dz) in DIR {
            k.put(cx + dx * r + dz.abs() * u, y, cz + dz * r + dx.abs() * u, s);
        }
    };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| {
        let (a, b) = ((x - cx).abs(), (z - cz).abs());
        let q = a.max(b);
        if a < 5 || b < 5 || q > 32 { if (x + z) % 2 == 0 { PLAZA } else { PAVER_WARM } } else if q == 12 || a == 5 || b == 5 { trim } else if q < 12 { GRAVEL } else { GRASS }
    });

    // ---- four legs, each on a house of its own
    for y in 6..=64 {
        let yf = y as f32;
        let (a1, a0) = (wide(yf).round() as i32, (wide(yf) - leg(yf)).round() as i32);
        let (b1, b0) = (wide(yf - 1.0).round() as i32, (wide(yf - 1.0) - leg(yf - 1.0)).round() as i32);
        // braced in crosses as high as they are wide, so they grow smaller as they go up
        let run = |y: f32| 6.29 * ((y / 78.0).exp() - 1.0);
        let (s, belt) = (run(yf), run(yf).floor() != run(yf - 1.0).floor());
        let v0 = s.rem_euclid(1.0);
        let door = (p1 + 1..=p1 + 3).contains(&y) || (p2 + 1..=p2 + 3).contains(&y);
        let size = (a1 - a0) as f32;
        for (sx, sz) in corners {
            for u in a0..=a1 {
                let t = (u - a0) as f32 / size;
                let near = 0.8 / size;
                if door || !(belt || (t - v0).abs() < near || (t + v0 - 1.0).abs() < near) {
                    continue;
                }
                let m = if belt { iron } else { lace };
                for (a, b) in [(a1, u), (a0, u), (u, a1), (u, a0)] {
                    k.put(cx + sx * a, y, cz + sz * b, m);
                }
            }
            for (a, b) in [(a1, b1), (a0, b0)] {
                for (c, e) in [(a1, b1), (a0, b0)] {
                    for p in a.min(b)..=a.max(b) {
                        for q in c.min(e)..=c.max(e) {
                            k.put(cx + sx * p, y, cz + sz * q, iron);
                        }
                    }
                }
            }
            if y < p1 {
                k.put(cx + sx * (a1 - 1), y, cz + sz * a1, iron);
                k.put(cx + sx * a1, y, cz + sz * (a1 - 1), iron);
            }
            // lamps on every joint: at night it glitters
            if y % 5 == 2 {
                k.put(cx + sx * a1, y, cz + sz * a1, LAMP_WARM);
                k.put(cx + sx * a0, y, cz + sz * a0, LAMP_WARM);
            }
        }
        // an arch from leg to leg on every side, hung with ironwork
        if (9..=28).contains(&y) {
            let r = a1 - 1;
            for u in -a0..=a0 {
                let e = (u as f32 / 20.0).powi(2) + ((yf - 7.0) / 19.0).powi(2);
                let turn = (u as f32).atan2(yf - 7.0) / TAU * 40.0;
                let m = if (0.86..1.0).contains(&e) { iron } else if (1.13..1.27).contains(&e) { iron } else if (1.0..1.13).contains(&e) { if turn.rem_euclid(1.0) < 0.45 { lace } else { continue } } else { continue };
                sides(k, u, y, r, m);
            }
        }
    }
    // the houses under the legs
    for (i, (sx, sz)) in corners.into_iter().enumerate() {
        let (hx, hz) = (cx + sx * 27, cz + sz * 27);
        k.fill((hx - 7, 0, hz - 7), (hx + 7, 5, hz + 7), wall);
        for y in 0..=6 {
            let e = if y < 2 { 8 } else if y == 6 { 8 } else { 7 };
            k.walls((hx - e, hz - e, hx + e, hz + e), y, y, if y < 2 { base } else if y == 6 { trim } else if y == 5 { FRIEZE } else { wall });
        }
        k.fill((hx - 7, 6, hz - 7), (hx + 7, 6, hz + 7), trim);
        k.hollow((hx - 6, hz - 6, hx + 6, hz + 6), 1, 5);
        k.floor((hx - 6, hz - 6, hx + 6, hz + 6), 0, |x, z| if (x + z) % 2 == 0 { TILE_OCTAGON } else { TILE_CEMENT });
        // doors toward the middle, windows elsewhere
        for (dx, dz, dir) in [(-sx, 0, if sx < 0 { E } else { W }), (0, -sz, if sz < 0 { S } else { N })] {
            for t in -5..=5i32 {
                let (x, z) = (hx + dx * 7 + dz.abs() * t, hz + dz * 7 + dx.abs() * t);
                let (ox, oz) = (x + dx, z + dz);
                if t.abs() <= 1 {
                    k.fill((x, 1, z), (x, 3, z), AIR);
                    k.fill((ox, 0, oz), (ox, 3, oz), AIR);
                    k.put(ox, 0, oz, trim);
                    k.put(x, 4, z, MEDALLION);
                    if i != 3 {
                        k.door(x, 1, z, dir, if t == 0 { DOOR_GILT } else { DOOR_BLACK });
                        k.put(x, 3, z, GLASS_AMBER);
                    } else {
                        k.fill((x, 1, z), (x, 3, z), st(BARS, shape::PANE));
                    }
                } else if t.abs() > 2 {
                    k.fill((x, 2, z), (x, 4, z), if t.abs() == 4 { GLASS_AMBER } else { wall });
                }
            }
        }
        for (a, b) in [(-4, -4), (4, 4)] {
            k.put(hx + a, 5, hz + b, st(LANTERN, 1));
        }
        for t in -6..=6i32 {
            for (x, z) in [(hx + sx * 7, hz + t), (hx + t, hz + sz * 7)] {
                if t.abs() % 4 == 2 {
                    k.fill((x, 2, z), (x, 4, z), GLASS_AMBER);
                }
            }
        }
    }

    // ---- the first floor: a boulevard in the air round a square hole
    let e = 22;
    for z in -e..=e {
        for x in -e..=e {
            let q = i32::max(i32::abs(x), i32::abs(z));
            if q >= 7 {
                k.put(cx + x, p1, cz + z, if q == e { FRIEZE_GOLD } else if q == 7 { iron } else if (x + z) % 2 == 0 { TILE_CHECK } else { TILE_CEMENT });
                k.put(cx + x, p1 - 1, cz + z, if q == e || q == 7 { iron } else if x % 4 == 0 || z % 4 == 0 { lace } else { continue });
            }
        }
    }
    for u in -e..=e {
        if u % 4 == 0 {
            sides(k, u, p1 - 2, e - 1, iron);
            for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
                k.put(cx + dx * e + dz.abs() * u, p1 - 2, cz + dz * e + dx.abs() * u, st(iron, shape::STAIR_TOP + (dir as u16 + 2) % 4));
                k.post(cx + dx * e + dz.abs() * u, cz + dz * e + dx.abs() * u, p1 + 1, p1 + 5, st(iron, shape::POST));
            }
        }
        sides(k, u, p1 + 5, e, if u % 4 == 0 { LAMP_WARM } else { st(iron, shape::SLAB_TOP) });
        sides(k, u, p1 + 6, e, st(GILT, shape::SLAB));
    }
    // ---- the second, and a roof over it that the rest stands on
    let e2 = 14;
    for z in -e2..=e2 {
        for x in -e2..=e2 {
            let q = i32::max(i32::abs(x), i32::abs(z));
            k.put(cx + x, p2, cz + z, if q == e2 { FRIEZE_GOLD } else if (x + z) % 2 == 0 { HERRING_DARK } else { HERRING_OAK });
            if q == e2 || x % 5 == 0 || z % 5 == 0 {
                k.put(cx + x, p2 - 1, cz + z, if q == e2 { st(iron, shape::SLAB_TOP) } else { lace });
            }
            if q <= 11 {
                k.put(cx + x, p2 + 7, cz + z, if q == 11 { iron } else { ROOF_ZINC });
                k.put(cx + x, p2 + 6, cz + z, if q == 11 { FRIEZE_GOLD } else { COFFER_WOOD });
            }
        }
    }

    // ---- one shaft, from there to the top
    for y in p2 + 7..p3 {
        let yf = y as f32;
        let (a, b) = (wide(yf).round() as i32, wide(yf - 1.0).round() as i32);
        let run = |y: f32| if y < 112.0 { 0.759 * (y / 51.0).exp() * 1.5 } else { 0.759 * (112.0f32 / 51.0).exp() * 1.5 + (y - 112.0) / 7.4 };
        let (v0, belt) = (run(yf).rem_euclid(1.0), run(yf).floor() != run(yf - 1.0).floor());
        for u in -a..=a {
            let t = (u + a) as f32 / (2 * a) as f32;
            let near = 0.62 / a as f32;
            if belt || (t - v0).abs() < near || (t + v0 - 1.0).abs() < near {
                sides(k, u, y, a, if belt { iron } else { lace });
            }
        }
        for (sx, sz) in corners {
            for p in a.min(b)..=a.max(b) {
                for q in a.min(b)..=a.max(b) {
                    k.put(cx + sx * p, y, cz + sz * q, iron);
                }
            }
            if y < 100 {
                k.put(cx + sx * (a - 1), y, cz + sz * a, iron);
                k.put(cx + sx * a, y, cz + sz * (a - 1), iron);
            }
            if y % 5 == 2 {
                k.put(cx + sx * a, y, cz + sz * a, LAMP_WARM);
            }
        }
    }
    // half way there is a landing, and a seat for those who have thought better of it
    let half = 94;
    for z in -8..=8i32 {
        for x in -8..=8i32 {
            let q = x.abs().max(z.abs());
            k.put(cx + x, half, cz + z, if q == 8 { iron } else if q < 3 { TREAD_PLATE } else { TEAK });
            for y in half + 1..=half + 3 {
                let a = wide(y as f32).round() as i32;
                if q == a && x.abs() != z.abs() {
                    k.put(cx + x, y, cz + z, AIR);
                }
            }
        }
    }
    // and at the top a room with a view of everybody
    for (y, e) in [(p3 - 3, 5), (p3 - 2, 6), (p3 - 1, 7), (p3, 9), (p3 + 6, 9)] {
        for z in -e..=e {
            for x in -e..=e {
                let q = i32::max(i32::abs(x), i32::abs(z));
                let m = if y < p3 { if q >= 4 { iron } else { continue } } else if y == p3 { if q == 9 { GILT } else { HERRING_OAK } } else if q >= 8 { FRIEZE_GOLD } else { TEAK };
                k.put(cx + x, y, cz + z, m);
            }
        }
    }
    for y in p3 + 1..=p3 + 5 {
        for u in -8..=8i32 {
            sides(k, u, y, 8, if u.abs() == 8 { iron } else if u % 4 == 0 { st(iron, shape::CUBE) } else if y == p3 + 1 { PANEL_DARK } else if y == p3 + 5 { iron } else { GLASS });
        }
        k.fill((cx - 7, y, cz - 7), (cx + 7, y, cz + 7), AIR);
    }

    // ---- ways up. Two of the legs have a stair in them to the first floor, the other two from there to the second
    let lean = |sx: i32, sz: i32| move |y: f32| { let o = wide(y) - leg(y) * 0.5; (fx + sx as f32 * o, fz + sz as f32 * o) };
    for (sx, sz, a) in [(-1, -1, 0.375f32), (1, -1, 0.625)] {
        coil(k, lean(sx, sz), (1.0, 2.9), (0, p1), a, 8.0, iron, WROUGHT);
    }
    for (sx, sz, a) in [(1, 1, 0.875f32), (-1, 1, 0.125)] {
        coil(k, lean(sx, sz), (0.6, 1.9), (p1, p2), a, 6.0, iron, WROUGHT);
    }
    k.snail((fx, fz), (0.8, 1.9), (p2, p3 + 6), 0.0, 5.5, STEEL_DARK, WROUGHT);
    for y in p2 + 1..p3 + 7 {
        k.put(cx, y, cz, st(iron, shape::POST));
        if y % 9 == 0 {
            // (tied to the walls now and then, and lit)
            let a = wide(y as f32).round() as i32;
            if y > p2 + 8 && y < p3 - 3 {
                k.put(cx + 2, y, cz + 2, st(LAMP_WARM, shape::THIN));
                for t in 3..a {
                    k.soft(cx + t, y, cz + 2, st(iron, shape::BEAM_X));
                }
            }
        }
    }
    // the lift goes up through the hole. It has never been seen to stop
    for (a, b) in corners {
        for y in 1..p2 - 1 {
            k.put(cx + a * 3, y, cz + b * 3, st(iron, if y % 6 == 0 { shape::CUBE } else { shape::POST }));
        }
    }
    for y in (6..p2 - 1).step_by(6) {
        for t in -2..=2 {
            sides(k, t, y, 3, st(lace, shape::PANE));
        }
    }
    for t in -2..=2 {
        // (as high as a chest: nobody is to hop in there and have it come down on their head)
        sides(k, t, 1, 3, st(iron, shape::FENCE));
        sides(k, t, 0, 3, iron);
    }
    // where one gets in, when it is there
    k.put(cx, 1, cz - 3, AIR);
    k.floor((cx - 2, cz - 2, cx + 2, cz + 2), 0, |_, _| BLACK_MARBLE);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -2..=2i16 {
        for z in -2..=2i16 {
            let q = x.abs().max(z.abs());
            b.push(([x, 0, z], if q == 2 { st(GILT, shape::SLAB) } else { st(CARPET_RED, shape::SLAB) }));
            b.push(([x, 4, z], if q == 2 { FRIEZE_GOLD } else { st(ROOF_ZINC, shape::SLAB) }));
            if q == 2 {
                let c = x.abs() == z.abs();
                if (x, z) != (0, -2) {
                    b.push(([x, 1, z], if c { st(GILT, shape::POST) } else { PANEL_DARK }));
                    b.push(([x, 2, z], if c { st(GILT, shape::POST) } else { GLASS }));
                }
                b.push(([x, 3, z], if c { st(GILT, shape::POST) } else { GLASS_AMBER }));
            }
        }
    }
    b.push(([0, 3, 0], st(LAMP_WARM, shape::CEIL)));
    // somebody is in it
    k.carry(v(fx + 0.5, 1.0, fz + 0.5), Motion::Slide { axis: 1, far: p2 as f32 - 8.0, every: 84.0, rest: 0.08, late: 0.31 }, b, &[(p::DUMMY, [0.6, 0.5, 0.4], 0.2), (p::DUMMY, [-0.7, 0.5, 0.2], 3.6)]);

    // ---- what goes on in it
    let (y, q) = (p1 + 1, 9);
    for (i, (dx, dz)) in DIR.into_iter().enumerate() {
        // a glass house between each two legs, with its back to the hole
        let (lo, hi) = (12, 20);
        let r = if dx == 0 { (cx - q, (cz + dz * lo).min(cz + dz * hi), cx + q, (cz + dz * lo).max(cz + dz * hi)) } else { ((cx + dx * lo).min(cx + dx * hi), cz - q, (cx + dx * lo).max(cx + dx * hi), cz + q) };
        let floor = [CARPET_RED, HERRING_OAK, TILE_CHECK, CARPET_GREEN][i];
        for z in r.1..=r.3 {
            for x in r.0..=r.2 {
                let edge = x == r.0 || x == r.2 || z == r.1 || z == r.3;
                let post = (x - r.0) % 3 == 0 && (z == r.1 || z == r.3) || (z - r.1) % 3 == 0 && (x == r.0 || x == r.2);
                k.put(x, p1, z, if edge { trim } else { floor });
                for h in 1..=4 {
                    k.put(x, p1 + h, z, if !edge { AIR } else if post { iron } else if h == 1 { PANEL_DARK } else if h == 4 { GLASS_AMBER } else { GLASS_DRAPE });
                }
            }
        }
        k.barrel_vault(r, dx == 0, p1 + 5, 3.0, |a, c| if a % 3 == 0 || c == 0 || c == hi - lo { iron } else { GLASS });
        // (its two gables)
        for (x, z, t) in if dx == 0 { (0..=hi - lo).flat_map(|t| [(r.0, r.1 + t, t), (r.2, r.1 + t, t)]).collect::<Vec<_>>() } else { (0..=hi - lo).flat_map(|t| [(r.0 + t, r.1, t), (r.0 + t, r.3, t)]).collect() } {
            let up = 3.0 * (1.0 - ((t as f32 - 4.0) / 4.5).powi(2)).max(0.0).sqrt();
            for h in 0..up.round() as i32 {
                k.soft(x, p1 + 5 + h, z, GLASS_AMBER);
            }
        }
        for (far, dir) in [(lo, (i + 2) % 4), (hi, i)] {
            for t in [-4, 4] {
                let (x, z) = (cx + dx * far + dz.abs() * t, cz + dz * far + dx.abs() * t);
                k.fill((x, y, z), (x, y + 1, z), AIR);
                k.door(x, y, z, dir, DOOR_GILT);
            }
        }
        k.room(["restaurant", "museum", "kitchen", "concert"][i], (r.0 + 1, r.1 + 1, r.2 - 1, r.3 - 1), y, p1 + 5);
    }
    k.verge((cx - e, cz - e, cx + e, cz + e), p1 + 1, WROUGHT);
    for (sx, sz) in corners {
        k.prop(p::TELESCOPE, fx + 0.5 + sx as f32 * 20.0, y as f32, fz + 0.5 + sz as f32 * 20.0, if sz < 0 { 0.0 } else { 2.0 });
        for t in [8.6f32] {
            k.prop(p::BENCH, fx + 0.5 + sx as f32 * t, y as f32, fz + 0.5 + sz as f32 * 4.0, if sx < 0 { 3.0 } else { 1.0 });
        }
    }
    // the second floor: coffee, spirits, and somebody who will take one's likeness
    let y = p2 + 1;
    for (i, (dx, dz)) in DIR.into_iter().enumerate() {
        if dx != 0 {
            for t in [-2.0f32, 2.0] {
                k.prop(p::BENCH, fx + 0.5 + dx as f32 * 8.0, y as f32, fz + 0.5 + t, if dx < 0 { 3.0 } else { 1.0 });
            }
            continue;
        }
        let r = (cx - 4, (cz + dz * 5).min(cz + dz * 10), cx + 4, (cz + dz * 5).max(cz + dz * 10));
        for z in r.1..=r.3 {
            for x in r.0..=r.2 {
                let edge = x == r.0 || x == r.2 || z == r.1 || z == r.3;
                for h in 0..5 {
                    k.put(x, y + h, z, if !edge { AIR } else if (x - r.0) % 4 == 0 { iron } else if h == 0 || h == 4 { PANEL_DARK } else { GLASS_DRAPE });
                }
            }
        }
        for z in [r.1, r.3] {
            k.fill((cx + 1, y, z), (cx + 1, y + 1, z), AIR);
            k.door(cx + 1, y, z, if z == r.1 { N } else { S }, DOOR_GLASS);
        }
        k.room(["cafe", "", "tavern"][i], (r.0 + 1, r.1 + 1, r.2 - 1, r.3 - 1), y, p2 + 6);
    }
    k.verge((cx - e2, cz - e2, cx + e2, cz + e2), y, WROUGHT);
    k.prop(p::TELESCOPE, fx + 0.5, y as f32, fz - 12.0, 0.0);
    k.prop(p::TELESCOPE, fx + 0.5, y as f32, fz + 13.0, 2.0);
    k.prop(p::EASEL, fx + 12.4, y as f32, fz - 1.4, 1.0);
    k.prop(p::STOOL, fx + 12.4, y as f32, fz + 1.6, 1.0);
    // the landing
    k.verge((cx - 8, cz - 8, cx + 8, cz + 8), half + 1, WROUGHT);
    for q in [-1.0f32, 1.0] {
        k.prop(p::BENCH, fx + 0.5 + q * 4.0, half as f32 + 1.0, fz + 0.5, if q < 0.0 { 1.0 } else { 3.0 });
        k.prop(p::TELESCOPE, fx + 0.5, half as f32 + 1.0, fz + 0.5 + q * 6.6, if q < 0.0 { 0.0 } else { 2.0 });
    }
    // the top. He lived up here with his instruments, and after him somebody else has. Supper is laid for the two of
    // them every night, and in the morning it has been eaten; and they are made of wax
    let (y, t) = (p3 as f32 + 1.0, p3 + 1);
    k.laid(p::TABLE, fx + 5.4, y, fz + 5.4, 0.0, p::ARMCHAIR, &[], &[p::GOBLET, p::CANDLES, p::PIE]);
    k.prop(p::DUMMY, fx + 4.0, y, fz + 5.4, 1.0);
    k.prop(p::DUMMY, fx + 6.9, y, fz + 5.4, 3.0);
    k.prop(p::BED, fx + 5.8, y, fz - 5.4, 0.0);
    k.prop(p::WARDROBE, fx + 3.4, y, fz - 6.3, 2.0);
    k.prop(p::DESK, fx - 5.4, y, fz + 6.6, 0.0);
    k.prop(p::CHAIR, fx - 5.4, y, fz + 5.4, 2.0);
    k.prop(p::GLOBE, fx - 3.4, y, fz + 6.6, 0.0);
    k.prop(p::PIANO, fx - 6.4, y, fz + 1.0, 1.0);
    k.prop(p::PHONE, fx - 6.4, y, fz + 3.4, 1.0);
    k.prop(p::RADIO, fx - 3.0, y, fz - 6.6, 2.0);
    k.prop(p::BOOKCASE, fx + 7.0, y, fz + 1.4, 3.0);
    k.bench(ST_LAB, cx - 5, t, cz - 6, S);
    k.bench(ST_DESK, cx - 6, t, cz - 3, E);
    for (a, b) in [(-5, -4), (5, -4), (5, 4), (-5, 4)] {
        k.put(cx + a, p3 + 5, cz + b, st(LANTERN, 1));
    }
    k.place("observatory", (cx - 7, cz - 7, cx - 3, cz - 2), t);
    k.place("bedroom", (cx + 3, cz - 7, cx + 7, cz - 2), t);
    k.place("dining", (cx + 3, cz + 3, cx + 7, cz + 7), t);
    k.place("study", (cx - 7, cz + 3, cx - 3, cz + 7), t);
    // over that the wind, a light, and an iron needle that hums
    let top = p3 + 6;
    k.verge((cx - 9, cz - 9, cx + 9, cz + 9), top + 1, WROUGHT);
    for (a, b) in corners {
        k.post(cx + a * 4, cz + b * 4, top + 1, top + 4, iron);
        k.prop(p::TELESCOPE, fx + 0.5 + a as f32 * 7.0, top as f32 + 1.0, fz + 0.5 + b as f32 * 7.0, if b < 0 { 0.0 } else { 2.0 });
    }
    for (y, e) in [(top + 5, 5), (top + 6, 4)] {
        k.floor((cx - e, cz - e, cx + e, cz + e), y, |x, z| if (x - cx).abs().max((z - cz).abs()) == e { GILT } else { iron });
    }
    for y in top + 7..=top + 10 {
        k.ring(fx, fz, 1.8, 2.7, y, GLASS);
    }
    k.fill((cx, top + 7, cz), (cx, top + 9, cz), LAMP);
    k.c.mark(MarkKind::Machine(8), cx, top + 9, cz, N);
    cap(k, fx, fz, 3.4, if iron == ROOF_PATINA { ROOF_GOLD } else { ROOF_COPPER }, |t| top as f32 + 11.0 + 3.6 * (t * 1.57).sin());
    k.post(cx, cz, top + 14, top + 20, iron);
    k.post(cx, cz, top + 21, top + 28, st(iron, shape::POST));
    k.post(cx, cz, top + 29, top + 31, st(GOLD, shape::THIN));
    for y in [top + 18, top + 22, top + 25] {
        for (a, b) in DIR {
            k.put(cx + a, y, cz + b, st(iron, if a == 0 { shape::BEAM_Z } else { shape::BEAM_X }));
        }
    }
    let flag = k.pick(&[CARPET_RED, DAMASK_BLUE, DAMASK_GOLD]);
    let b = (0..5i16).flat_map(|x| (0..3i16).map(move |y| (x, y))).map(|(x, y)| ([x + 1, y, 0], st(if x < 2 { flag } else { GILT }, shape::PLATE + N as u16))).collect();
    k.mover(v(fx + 0.5, top as f32 + 25.5, fz + 0.5), Motion::Wind { axis: 1, rate: 0.07 }, b);
    for (a, b) in corners {
        k.garland(v(fx + 0.5 + a as f32 * 0.6, top as f32 + 19.5, fz + 0.5 + b as f32 * 0.6), v(fx + 0.5 + a as f32 * 8.6, top as f32 + 2.5, fz + 0.5 + b as f32 * 8.6), 0.0, CHAIN, 0, KEEP);
    }

    // ---- below: tickets, a museum of what was found when they dug, the engines, and one house that is not talked about
    let at = |i: usize| { let (sx, sz) = corners[i]; (cx + sx * 27, cz + sz * 27) };
    let (hx, hz) = at(0);
    k.bench(ST_REGISTER, hx + 5, 1, hz - 5, W);
    k.bench(ST_REGISTER, hx - 5, 1, hz + 5, N);
    k.prop(p::BENCH, hx as f32 - 4.0, 1.0, hz as f32 - 5.4, 2.0);
    k.prop(p::SIGNPOST, hx as f32 + 5.4, 1.0, hz as f32 + 5.0, 0.0);
    k.place("ticket", (hx - 6, hz - 6, hx + 6, hz + 6), 1);
    let (hx, hz) = at(1);
    for (i, kind) in [p::DISPLAY_CASE, p::BONE_PILE, p::DISPLAY_CASE, p::SPECIMEN].into_iter().enumerate() {
        k.prop(kind, hx as f32 + 5.4, 1.0, hz as f32 - 5.0 + i as f32 * 3.0, 3.0);
    }
    k.bench(ST_REGISTER, hx - 5, 1, hz - 5, E);
    k.prop(p::BENCH, hx as f32 - 3.0, 1.0, hz as f32 + 5.6, 0.0);
    k.place("gallery", (hx - 6, hz - 6, hx + 6, hz + 6), 1);
    let (hx, hz) = at(2);
    k.bench(ST_GENERATOR, hx + 3, 1, hz + 3, N);
    k.bench(ST_GENERATOR, hx - 3, 1, hz + 3, N);
    k.bench(ST_LEVER, hx, 1, hz - 4, S);
    k.gear(v(hx as f32 + 5.6, 3.2, hz as f32 - 1.0), 2, 0, 0.05, BRASS, STEEL);
    k.gear(v(hx as f32 + 5.6, 3.2, hz as f32 + 4.0), 2, 0, -0.05, COPPER, STEEL);
    k.fill((hx - 6, 1, hz + 6), (hx + 6, 4, hz + 6), PIPES_BRASS);
    k.place("boiler", (hx - 6, hz - 6, hx + 6, hz + 5), 1);
    let (hx, hz) = at(3);
    k.prop(p::TABLE, hx as f32 + 0.5, 1.0, hz as f32 + 0.5, 0.0);
    k.put(hx, 2, hz, AIR);
    for i in 0..9 {
        k.prop(p::DUMMY, hx as f32 - 3.5 + (i % 3) as f32 * 4.0, 1.0, hz as f32 - 3.5 + (i / 3) as f32 * 4.0, 0.0 + i as f32);
    }
    // and the garden
    for (sx, sz) in corners {
        for (a, b) in [(8, 15), (15, 8)] {
            let (x, z) = (cx + sx * a, cz + sz * b);
            k.tree(if (a + sx + sz) % 2 == 0 { Tree::Bloom } else { Tree::Cypress }, x, 1, z);
        }
        k.prop(p::FOUNTAIN, fx + 0.5 + sx as f32 * 8.6, 1.0, fz + 0.5 + sz as f32 * 8.6, 0.0);
        k.prop(p::BENCH, fx + 0.5 + sx as f32 * 5.6, 1.0, fz + 0.5 + sz as f32 * 9.6, if sx < 0 { 1.0 } else { 3.0 });
        for (a, b) in [(4, 14), (4, 24), (14, 4), (24, 4)] {
            k.prop(p::STREET_LAMP, fx + 0.5 + (sx * a) as f32, 1.0, fz + 0.5 + (sz * b) as f32, 0.0);
        }
    }
    k.meadow((13, 13, w - 14, d - 14), 1, 0.3, &[TULIP, WILD_ROSE, SHORT_GRASS, LILY_FLOWER]);
    k.sign(cx - 20, 5, cz - 27, E);
    k.entry(cx, 0);
    k.storeys = 12;
    let g = |y: f32| wide(y) as i32;
    for (sx, sz) in corners {
        k.far([cx + if sx < 0 { -33 } else { 18 }, 0, cz + if sz < 0 { -33 } else { 18 }], [cx + if sx < 0 { -17 } else { 34 }, 12, cz + if sz < 0 { -17 } else { 34 }], 0.0, iron, iron, false);
        k.far([cx + if sx < 0 { -26 } else { 12 }, 12, cz + if sz < 0 { -26 } else { 12 }], [cx + if sx < 0 { -11 } else { 27 }, p1, cz + if sz < 0 { -11 } else { 27 }], 0.0, iron, iron, false);
        k.far([cx + if sx < 0 { -17 } else { 6 }, p1, cz + if sz < 0 { -17 } else { 6 }], [cx + if sx < 0 { -5 } else { 18 }, p2, cz + if sz < 0 { -5 } else { 18 }], 0.0, iron, iron, false);
    }
    k.far([cx - e, p1 - 1, cz - e], [cx + e + 1, p1 + 6, cz + e + 1], 0.0, iron, GILT, true);
    k.far([cx - e2, p2 - 1, cz - e2], [cx + e2 + 1, p2 + 7, cz + e2 + 1], 0.0, iron, GILT, true);
    k.far([cx - g(66.0), p2 + 7, cz - g(66.0)], [cx + g(66.0) + 1, p3, cz + g(66.0) + 1], 0.62, iron, iron, false);
    k.far([cx - 9, p3, cz - 9], [cx + 10, p3 + 7, cz + 10], 0.0, GLASS, GILT, true);
    k.far([cx - 2, p3 + 7, cz - 2], [cx + 3, top + 28, cz + 3], 0.9, iron, GOLD, false);
}

fn grand_opera(k: &mut Work) {
    k.sheet(72, 17);
    let (w, d, cx, hz) = (k.w, k.d, k.w / 2, 47); // (the middle of the house itself)
    let (fx, fz) = (cx as f32, hz as f32);
    let (wall, base, trim) = (k.pick(&[ASHLAR, TRAVERTINE, ASHLAR_ROSE]), RUSTIC, ASHLAR_WHITE);
    let (green, plush, silk) = (ROOF_PATINA, CARPET_RED, k.pick(&[DAMASK_RED, DAMASK_RED, DAMASK_GREEN]));
    let r = |x: i32, z: i32| ((x - cx) as f32).hypot((z - hz) as f32);
    let ground = 2; // everything stands on two steps
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PLAZA } else { PAVER });

    // ---- the lump of it: front, house, stage and back, in bays of five with a half column between
    let bays = |k: &mut Work, (x0, z0, x1, z1): Rect, top: i32| {
        for y in 0..=top {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let (ex, ez) = (x == x0 || x == x1, z == z0 || z == z1);
                    if !ex && !ez {
                        continue;
                    }
                    let u = if ez { (x - (x0 + x1) / 2).abs() } else { (z - (z0 + z1) / 2).abs() };
                    let (m, corner) = (u % 5, ex && ez);
                    let window = !corner && (m == 2 || m == 3);
                    let s = if y <= 2 || y == 3 && !window { base } else if y == top || y == 10 { trim } else if y == top - 1 { FRIEZE_GOLD } else if y == top - 2 { DENTIL } else if y == 9 { FRIEZE } else {
                        match y {
                            4..=6 | 12..=16 if window => GLASS_DRAPE,
                            7 | 17 if window => GLASS_AMBER,
                            20 | 21 if window && top > 25 => GLASS_AMBER,
                            8 if window => MEDALLION,
                            8 | 18 => trim,
                            _ => wall,
                        }
                    };
                    k.put(x, y, z, s);
                    if m == 0 || corner {
                        for (dx, dz) in DIR {
                            let (a, b) = (x + dx, z + dz);
                            if (a < x0 || a > x1 || b < z0 || b > z1) && y <= top - 2 {
                                k.soft(a, y, b, if y <= 2 { base } else if y == 9 || y == 10 { trim } else if y == 8 || y == top - 2 { CAPITAL } else { COLUMN });
                            }
                        }
                    }
                }
            }
        }
        for z in z0 - 1..=z1 + 1 {
            for x in x0 - 1..=x1 + 1 {
                if x < x0 || x > x1 || z < z0 || z > z1 {
                    k.put(x, top, z, trim);
                    k.soft(x, top + 1, z, st(trim, shape::SLAB));
                }
            }
        }
    };
    let (a0, a1, b0, b1) = (cx - 20, cx + 20, 5, 28); // front
    let (h0, h1) = (cx - 21, cx + 21); // house and stage
    bays(k, (cx - 18, 80, cx + 18, 89), 28);
    bays(k, (h0, 28, h1, 80), 28);
    bays(k, (a0, b0, a1, b1), 24);
    k.hollow((cx - 17, 81, cx + 17, 88), 1, 28);
    k.hollow((h0 + 1, 29, h1 - 1, 79), 1, 28);
    k.hollow((a0 + 1, b0 + 1, a1 - 1, b1 - 1), 1, 30);
    k.fill((a0, 0, b0), (a1, ground, b1), base);
    k.fill((h0, 0, 28), (h1, ground, 60), base);
    k.fill((h0, 28, 28), (h1, 28, 80), ROOF_ZINC);
    k.fill((cx - 17, 28, 81), (cx + 17, 28, 88), ROOF_ZINC);
    k.fill((a0 + 1, 22, b0 + 1), (a1 - 1, 22, b1 - 1), PAVER_WARM);
    for y in 3..=21 {
        k.fill((a0 + 1, y, 28), (a1 - 1, y, 28), if y == 10 { trim } else if y == 9 || y == 20 { FRIEZE_GOLD } else { MARBLE_BRICK });
    }

    // ---- the front: five arches below, five windows as high as a house above, and over each somebody in a round frame
    for x in cx - 21..=cx + 21 {
        k.put(x, 1, 1, st(trim, shape::STAIR + S as u16));
        k.put(x, 1, 2, trim);
        k.put(x, 2, 2, st(trim, shape::STAIR + S as u16));
        k.fill((x, 0, 3), (x, 2, 4), trim);
        let u = (x - cx).abs();
        let m = (u % 6).min(6 - u % 6); // how far from the middle of an arch
        if u > 20 {
            continue;
        }
        let bay = u <= 15;
        for y in 3..=23 {
            let s = match y {
                3..=8 if bay => if m <= 1 { if y == 8 && m == 1 { trim } else { AIR } } else if m == 2 { trim } else { wall },
                9 => FRIEZE,
                10 | 21 | 23 => trim,
                11 if m <= 1 && bay => trim,
                12..=16 if bay && m <= 1 => GLASS_DRAPE,
                17 if bay && m <= 1 => GLASS_AMBER,
                18 if bay && m <= 1 => trim,
                19 if bay && m == 0 => MEDALLION,
                20 => FRIEZE_GOLD,
                22 => if m == 0 { MEDALLION } else { DENTIL },
                _ => wall,
            };
            k.put(x, y, 5, s);
        }
        // columns in pairs in front of it, and a balcony between them
        let pair = u <= 16 && m == 2 || u >= 18 && u % 2 == 0;
        for y in 11..=19 {
            k.put(x, y, 4, if pair { if y == 11 { base } else if y == 19 { CAPITAL_GOLD } else { COLUMN } } else if y == 11 && u < 17 { BALUSTER } else { AIR });
        }
        k.hollow((x, 4, x, 4), 3, 8);
        if (17..=19).contains(&u) {
            // at each end a niche, and in it one of those who sang here and did not stop
            k.fill((x, 4, 5), (x, 7, 5), if u == 18 { BLACK_MARBLE } else { trim });
            k.put(x, 8, 5, if u == 18 { MEDALLION } else { FRIEZE_GOLD });
            k.put(x, 3, 4, base);
            if u == 18 {
                k.prop(p::STATUE, x as f32 + 0.5, 4.0, 4.5, 0.0);
                k.put(x, 7, 4, st(LAMP_WARM, shape::SLAB_TOP));
            } else {
                k.put(x, 4, 4, st(LAMP_WARM, shape::POST));
            }
        }
        k.put(x, 9, 4, st(trim, shape::STAIR_TOP + S as u16));
        k.put(x, 10, 4, trim);
        k.put(x, 20, 4, FRIEZE_GOLD);
        k.put(x, 21, 4, trim);
        k.put(x, 21, 3, st(trim, shape::SLAB_TOP));
        k.put(x, 22, 4, st(GILT, shape::SLAB));
        k.put(x, 25, b0, if m == 3 { trim } else { BALUSTER });
        if m == 0 && bay {
            k.put(x, 19, 4, st(LANTERN, 1));
            k.put(x, 8, 5, st(LAMP_WARM, shape::SLAB_TOP));
        } else if m == 3 {
            k.put(x, 26, b0, st(LAMP_WARM, shape::POST));
        }
        // behind the arches the doors
        if x > a0 && x < a1 {
            for y in 3..=9 {
                k.put(x, y, 6, if m == 2 && bay { trim } else { wall });
            }
            if m <= 1 && bay {
                k.door(x, 3, 6, N, DOOR_GILT);
                k.put(x, 5, 6, GLASS_AMBER);
            }
        }
    }
    for z in b0..b1 {
        for x in [a0, a1] {
            k.put(x, 25, z, if z % 5 == 0 { trim } else { BALUSTER });
        }
    }

    // ---- inside the front: the vestibule, the foyer over it, and the staircase that is the reason most people come
    let first = 10;
    let hall = (cx - 14, 13, cx + 14, 27);
    k.floor((a0 + 1, 7, a1 - 1, 27), ground, |x, z| if (x - cx) % 6 == 0 || z % 6 == 0 { BLACK_MARBLE } else if (x + z) % 2 == 0 { MARBLE } else { TILE_STAR });
    for z in 6..=27 {
        for x in a0 + 1..a1 {
            if x < hall.0 || x > hall.2 || z < 13 || (x - cx).abs() >= 11 || z >= 22 {
                k.put(x, first, z, if (x + z) % 2 == 0 { HERRING_OAK } else { HERRING_DARK });
            }
        }
    }
    for y in 3..=21 {
        let m = if y == first { trim } else if y == 9 || y == 20 { FRIEZE_GOLD } else { MARBLE_BRICK };
        k.fill((a0 + 1, y, 12), (a1 - 1, y, 12), m);
        k.fill((hall.0 - 1, y, 12), (hall.0 - 1, y, 27), m);
        k.fill((hall.2 + 1, y, 12), (hall.2 + 1, y, 27), m);
    }
    for x in a0 + 1..a1 {
        for z in 6..=11 {
            k.put(x, 21, z, if (x + z) % 3 == 0 { COFFER_BLUE } else { GILT });
        }
        // mirrors all down the back of the foyer, and what is in them is not always the foyer
        let u = (x - cx).abs();
        if u % 6 != 0 && u < 18 {
            for y in 12..=17 {
                k.put(x, y, 12, if u % 6 == 3 { GILT } else { GLASS_FROST });
            }
        }
    }
    k.hollow((cx - 5, 12, cx + 5, 12), 3, 8);
    for q in [-1, 1] {
        k.column(cx + q * 3, 12, 3, 8, BLACK_MARBLE, CAPITAL_GOLD);
        k.hollow((cx + q * 10 - 1, 12, cx + q * 10 + 1, 12), 3, 7);
        k.put(cx + q * 10, 8, 12, MEDALLION);
    }
    for x in [cx - 12, cx + 12] {
        k.hollow((x, 12, x, 12), 11, 13);
        k.door(x, 11, 12, N, DOOR_GILT);
    }
    for x in (cx - 15..=cx + 15).step_by(10) {
        k.prop(p::CHANDELIER, x as f32 + 0.5, 17.6, 9.5, 0.0);
        k.put(x, 20, 9, CHAIN);
        k.put(x, 19, 9, CHAIN);
    }
    for i in 0..6 {
        let x = cx as f32 - 14.5 + i as f32 * 6.0;
        k.prop(if i % 2 == 0 { p::SOFA } else { p::BUST }, x, 11.0, if i % 2 == 0 { 11.3 } else { 11.0 }, 0.0);
    }
    k.place("lounge", (a0 + 2, 7, a1 - 2, 11), 11);
    for (x, dir) in [(cx - 17, E), (cx + 17, W)] {
        k.bench(ST_REGISTER, x, 3, 9, dir);
    }
    k.prop(p::COAT_RACK, fx - 18.0, 3.0, 11.2, 0.0);
    k.place("ticket", (a0 + 2, 7, a1 - 2, 11), 3);
    k.flight((cx + 4, 3, 14), S, 8, 9, MARBLE, MARBLE_BRICK);
    for q in [-1, 1] {
        for i in 0..8 {
            k.fill((cx + q * 5, 3, 14 + i), (cx + q * 5, 2 + i, 14 + i), MARBLE_BRICK);
            k.put(cx + q * 5, 3 + i, 14 + i, if i % 3 == 0 { trim } else { BALUSTER });
        }
        // women holding up lamps. One has let hers go out
        k.fill((cx + q * 6, 3, 14), (cx + q * 6, 4, 14), trim);
        k.fill((cx + q * 6, 5, 14), (cx + q * 6, 6, 14), st(BRASS, shape::POST));
        k.put(cx + q * 6, 7, 14, st(BRASS, shape::WALL));
        k.put(cx + q * 6, 8, 14, if q > 0 { LAMP_WARM } else { st(BRASS, shape::POST) });
    }
    for (x, z) in [(cx - 11, 16), (cx + 11, 16), (cx - 11, 21), (cx + 11, 21), (cx - 6, 22), (cx + 6, 22)] {
        k.column(x, z, 3, 9, BLACK_MARBLE, CAPITAL_GOLD);
        k.column(x, z, 11, 21, ASHLAR_ROSE, CAPITAL_GOLD);
    }
    k.verge((hall.0, hall.1, hall.2, hall.3), 11, WROUGHT);
    // a glass sky for it, standing out of the roof
    let sky = (hall.0 - 1, 12, hall.2 + 1, 25);
    k.hollow((hall.0, 13, hall.2, 24), 22, 24);
    k.walls(sky, 22, 24, trim);
    k.barrel_vault(sky, false, 25, 6.0, |i, c| if i % 4 == 0 || c % 6 == 0 { green } else { GLASS });
    for x in sky.0..=sky.2 {
        let up = 6.0 * (1.0 - ((x - cx) as f32 / 15.6).powi(2)).max(0.0).sqrt();
        for z in [sky.1, sky.3] {
            for y in 25..25 + up.round() as i32 {
                k.soft(x, y, z, if (x - cx) % 3 == 0 { green } else { GLASS_AMBER });
            }
        }
    }
    // rooms either side of it: the cloaks nobody fetched, coffee, the library, and the subscribers
    for (x0, x1, f, kind) in [(a0 + 1, cx - 16, 3, "store"), (cx + 16, a1 - 1, 3, "cafe"), (a0 + 1, cx - 16, 11, "library"), (cx + 16, a1 - 1, 11, "lounge")] {
        let (inner, dir) = if x0 < cx { (cx - 15, E) } else { (cx + 15, W) };
        k.door(inner, f, 18, dir, DOOR_DARK);
        k.room(kind, (x0, 13, x1, 27), f, f + 7);
    }
    for q in [-1, 1] {
        k.hang(cx + q * 12, 21, 25, 4, st(LANTERN, 1));
    }

    // ---- the house. A drum with five tiers of boxes in it, and round the drum on every floor somewhere to be seen
    let tiers = [6, 10, 14, 18, 22];
    let (rim, back, sw) = (12.6f32, 15.9f32, 60); // (and the wall of the stage)
    for z in 29..sw {
        for x in h0 + 1..h1 {
            let q = r(x, z);
            if (back..back + 1.0).contains(&q) {
                k.fill((x, ground + 1, z), (x, 27, z), silk);
            }
            k.put(x, ground, z, if q > back { if (x + z) % 2 == 0 { MARBLE } else { BLACK_MARBLE } } else { plush });
            for y in tiers {
                if q >= rim - 0.4 {
                    k.put(x, y, z, if q < rim + 0.5 { FRIEZE_GOLD } else if q > back { HERRING_OAK } else { plush });
                }
            }
        }
    }
    // a way through the drum: at so much of the way round, so wide, from this height to that
    let through = |k: &mut Work, a: f32, half: f32, y0: i32, y1: i32| {
        let (dx, dz) = out(0.0, 0.0, a, 1.0);
        for z in hz - 18..sw {
            for x in cx - 18..=cx + 18 {
                let (px, pz) = ((x - cx) as f32, (z - hz) as f32);
                if px * dx + pz * dz > 0.0 && (back - 0.2..back + 1.2).contains(&px.hypot(pz)) && (px * dz - pz * dx).abs() < half {
                    k.fill((x, y0, z), (x, y1, z), AIR);
                }
            }
        }
    };
    let boxes = 26; // the stage takes up the place of some of them
    for (n, y) in tiers.into_iter().enumerate() {
        for z in hz - 14..sw {
            for x in cx - 14..=cx + 14 {
                // a ledge to put one's gloves on
                if (rim - 0.4..rim + 0.5).contains(&r(x, z)) {
                    k.put(x, y + 1, z, st(if n % 2 == 0 { GILT } else { FRIEZE_GOLD }, shape::SLAB));
                }
            }
        }
        for i in 0..boxes {
            let a = i as f32 / boxes as f32;
            if ((a + 0.5).rem_euclid(1.0) - 0.5).abs() > 0.36 {
                continue;
            }
            // between one box and the next a wall of plush, and in front of it a gilded post with a light on it
            let part = a + 0.5 / boxes as f32;
            for t in 0..8 {
                let (x, z) = spot(fx, fz, part, rim + 0.6 + t as f32 * 0.45);
                if z < sw && r(x, z) < back {
                    k.fill((x, y + 1, z), (x, y + 3, z), if t == 0 { GILT } else { silk });
                }
            }
            let (x, z) = spot(fx, fz, part, rim - 0.1);
            if z < sw {
                k.put(x, y + 1, z, GILT);
                k.put(x, y + 2, z, st(LAMP_WARM, shape::THIN));
            }
            through(k, a, 0.75, y + 1, y + 2);
            // two chairs. The fifth box on the left is always sold, and always empty
            let taken = n == 1 && i == boxes - 5;
            for t in [-0.8f32, 0.8] {
                let (ox, oz) = out(0.0, 0.0, a + 0.25, t);
                let (x, z) = out(fx + 0.5, fz + 0.5, a, rim + 1.4);
                if z + oz < sw as f32 - 1.0 && k.free((x + ox).floor() as i32, y + 1, (z + oz).floor() as i32) {
                    k.prop(if taken { p::ARMCHAIR } else { p::CHAIR }, x + ox, y as f32 + 1.0, z + oz, (a + 0.5) * 4.0);
                }
                if taken {
                    break;
                }
            }
        }
    }
    // stalls. The middle row was under the lamp when it fell. It was covered over, and nobody sits there
    for z in (37..=51).step_by(2) {
        for x in cx - 11..=cx + 11 {
            let u = (x - cx).abs();
            if r(x, z) < 11.4 && u > 0 && u % 6 != 5 && !(z == 47 && u < 4) {
                k.prop(p::CHAIR, x as f32 + 0.5, 3.0, z as f32 + 0.5, 2.0);
            }
        }
    }
    k.fill((cx - 3, ground, 47), (cx + 3, ground, 47), BLACK_MARBLE);
    for (a, half) in [(0.0f32, 1.6f32), (0.2, 1.2), (0.8, 1.2)] {
        through(k, a, half, 3, 5);
    }
    // doors from the staircase, below and above
    for x in [cx - 9, cx - 8, cx + 8, cx + 9] {
        k.door(x, 3, 28, S, DOOR_GILT);
        k.put(x, 5, 28, GLASS_AMBER);
    }
    for x in cx - 2..=cx + 2 {
        k.fill((x, 11, 28), (x, 14, 28), GILT);
        if (x - cx).abs() < 2 {
            k.door(x, 11, 28, S, DOOR_GILT);
            k.put(x, 13, 28, GLASS_AMBER);
        }
    }
    // the ceiling, with the gods on it
    for z in 29..=sw {
        for x in h0 + 1..h1 {
            let q = r(x, z);
            if q > back + 1.0 {
                k.put(x, 26, z, COFFER_WHITE);
                continue;
            }
            let y = 26 + (2.2 * (1.0 - (q / 16.5).powi(2)).max(0.0)) as i32;
            let turn = (((x - cx) as f32).atan2((z - hz) as f32) / TAU * 16.0).floor() as i32;
            k.put(x, y, z, if q < 2.4 { GILT } else if q < 3.4 { FRIEZE_GOLD } else if (7.0..8.0).contains(&q) || q > 15.0 { GILT } else if (10.0..12.0).contains(&q) && turn % 2 == 0 { MEDALLION } else if turn % 2 == 0 { COFFER_BLUE } else { DAMASK_BLUE });
            k.fill((x, y + 1, z), (x, 28, z), ROOF_ZINC);
        }
    }
    let mut b: Vec<([i16; 3], State)> = (-6..=0i16).map(|y| ([0, y, 0], CHAIN)).collect();
    for x in -5..=5i16 {
        for y in -13..=-7i16 {
            for z in -5..=5i16 {
                let q = (x as f32).hypot(z as f32);
                let ring = |r: f32, h: i16| y == h && (r - 0.6..r + 0.45).contains(&q);
                if ring(4.8, -11) || ring(3.2, -9) || ring(1.6, -7) || ring(1.8, -13) {
                    b.push(([x, y, z], if (x + z) % 2 == 0 { LAMP_WARM } else { GILT }));
                } else if y == -10 && ((q - 4.8).abs() < 0.5 || (q - 3.2).abs() < 0.4) || y == -12 && (q - 3.3).abs() < 0.5 {
                    b.push(([x, y, z], st(GLASS, shape::POST)));
                } else if (x == 0 || z == 0) && y == -11 && q < 4.8 || x == 0 && z == 0 {
                    b.push(([x, y, z], GILT));
                }
            }
        }
    }
    k.mover(v(fx + 0.5, 27.6, fz + 0.5), Motion::Swing { axis: 0, far: 0.05, every: 8.6, late: 0.0 }, b);

    // ---- over that a room under the dome, where they dance to a drum all day
    let (floor, drum) = (30, 12.8f32);
    for y in 29..=35 {
        k.disc(fx, fz, drum - 1.0, y, if y == 29 { wall } else if y == floor { HERRING_OAK } else { AIR });
        k.ring(fx, fz, drum - 1.0, drum, y, if y == 35 { FRIEZE_GOLD } else if y == 34 { DENTIL } else { wall });
    }
    k.about(fx, fz, drum + 0.9, 16, 0.0312, |c, x, z, _| c.soft(x, 35, z, LAMP_WARM));
    let slice = |x: i32, z: i32| ((x - cx) as f32).atan2((z - hz) as f32) / TAU * 16.0;
    for z in hz - 14..=hz + 14 {
        for x in cx - 14..=cx + 14 {
            if (drum - 1.0..=drum + 0.36).contains(&r(x, z)) && (slice(x, z).rem_euclid(1.0) - 0.5).abs() < 0.26 {
                k.fill((x, 31, z), (x, 33, z), GLASS_AMBER);
            }
        }
    }
    cap(k, fx, fz, 13.6, green, |t| 36.0 + 11.0 * (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt());
    for z in hz - 14..=hz + 14 {
        for x in cx - 14..=cx + 14 {
            let a = slice(x, z);
            for y in 36..=49 {
                let s = k.c.get(x, y, z);
                if id(s) == green && (a - a.round()).abs() / 16.0 * TAU * r(x, z) < 0.55 {
                    k.put(x, y, z, st(GILT, meta(s)));
                }
            }
        }
    }
    for y in 45..=52 {
        k.disc(fx, fz, 1.7, y, AIR);
        k.ring(fx, fz, 1.7, 2.7, y, if y == 46 || y == 52 { GILT } else if y == 45 { green } else { GLASS_AMBER });
    }
    cap(k, fx, fz, 3.6, green, |t| 53.0 + 3.4 * (t * 1.57).sin());
    k.post(cx, hz, 57, 59, st(GOLD, shape::THIN));
    k.hang(cx, 52, hz, 3, LAMP_WARM);
    for i in 0..12 {
        let a = (i as f32 + 0.5) / 12.0;
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 10.4);
        if i != 1 && i != 10 {
            k.prop(if i % 3 == 0 { p::MIRROR } else { p::BENCH }, x, floor as f32 + 1.0, z, (a + 0.5) * 4.0);
        }
    }
    k.prop(p::PIANO, fx + 6.0, floor as f32 + 1.0, fz + 4.0, 3.0);
    k.bench(ST_STAGE, cx, floor + 1, hz - 7, S);
    for i in 0..5 {
        // five who are practising still
        let (x, z) = out(fx + 0.5, fz + 0.5, i as f32 / 5.0 + 0.05, 4.4);
        k.prop(p::DUMMY, x, floor as f32 + 1.0, z, i as f32 * 0.8 + 1.0);
    }
    for (a, b) in DIR {
        k.hang(cx + a * 7, 43, hz + b * 7, 6, st(LANTERN, 1));
    }
    k.place("gym", (cx - 8, hz - 8, cx + 8, hz + 8), floor + 1);

    // ---- stairs in the corners, from the ground to the leads
    for q in [-1, 1] {
        let (x, z) = (cx + q * 15, 33);
        k.snail((x as f32, z as f32), (0.8, 2.2), (ground, 28), if q < 0 { 0.25 } else { 0.75 }, 4.0, trim, WROUGHT);
        k.post(x, z, 3, 32, st(BRASS, shape::POST));
        // a turret over the last of them, and steps from there into the dome
        for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
            k.post(x + a, z + b, 29, 32, trim);
        }
        k.floor((x - 3, z - 3, x + 3, z + 3), 33, |_, _| trim);
        cap(k, x as f32, z as f32, 4.2, green, |t| 34.0 + 5.0 * t.powf(1.3));
        k.verge((x - 3, z - 3, x + 3, z + 3), 29, WROUGHT);
        let (dx, dz) = ((x - cx) as f32 / 20.5, (z - hz) as f32 / 20.5);
        for zz in hz - 16..hz {
            for xx in cx - 16..=cx + 16 {
                let (px, pz) = ((xx - cx) as f32, (zz - hz) as f32);
                let (along, off) = (px * dx + pz * dz, (px * dz - pz * dx).abs());
                if off < 1.3 && (11.6..15.8).contains(&along) {
                    // so many half blocks above the leads
                    let up = ((15.8 - along) + 1.0).floor().clamp(1.0, 4.0) as i32;
                    k.fill((xx, 29, zz), (xx, 33, zz), AIR);
                    k.fill((xx, 28, zz), (xx, 28 + up / 2, zz), trim);
                    if up % 2 == 1 {
                        k.put(xx, 29 + up / 2, zz, st(trim, shape::SLAB));
                    }
                }
            }
        }
        for y in tiers {
            // on every floor a bar in the corner by the stage, and a sofa for those who are not talking
            k.bench(if y % 8 == 6 { ST_TAP } else { ST_ESPRESSO }, cx + q * 18, y + 1, 57, N);
            k.prop(p::SOFA, fx + 0.5 + q as f32 * 19.4, y as f32 + 1.0, 43.5, if q < 0 { 1.0 } else { 3.0 });
            k.prop(p::BUST, fx + 0.5 + q as f32 * 19.6, y as f32 + 1.0, 51.5, if q < 0 { 1.0 } else { 3.0 });
            for (x, z) in [(18, 40), (18, 54), (9, 30)] {
                k.put(cx + q * x, y - 1, z, st(LANTERN, 1));
            }
        }
    }
    // out on the roof of the front they keep bees. The honey is sold in the foyer, and tastes of applause
    for x in cx - 1..=cx + 1 {
        k.door(x, 23, 28, S, DOOR_GLASS);
        k.put(x, 25, 28, GLASS_AMBER);
    }
    for i in 0..4 {
        for q in [-1, 1] {
            k.bench(ST_BEEHIVE, cx + q * 18, 23, 13 + i * 3, if q < 0 { E } else { W });
        }
    }
    // two gilded women at the corners, all wings. They had faces until the sculptor was not paid
    let wings = ["##.......##", "###..#..###", "####.#.####", "####...####", ".#########.", ".#########.", "..#######..", "...#####...", "....###....", "....###....", "...#####...", "...#####..."];
    for q in [-1, 1] {
        let c = cx + q * 16;
        k.fill((c - 3, 23, 6), (c + 3, 26, 9), trim);
        k.fill((c - 2, 27, 6), (c + 2, 27, 8), base);
        for (i, row) in wings.iter().enumerate() {
            for (j, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                let (x, y) = (c - 5 + j as i32, 39 - i as i32);
                let body = (j as i32 - 5).abs() < 2 + (i > 8) as i32;
                k.put(x, y, 7, if body { GOLD } else { GILT });
                if body && i > 3 {
                    k.put(x, y, 6, GOLD);
                }
            }
        }
        k.put(c, 38, 6, st(GOLD, shape::PANEL + S as u16));
        for t in [-3, 3] {
            k.put(c + t, 27, 6, LAMP_WARM);
            k.put(c + t, 27, 9, LAMP_WARM);
        }
        k.limb(v(c as f32 + 0.5 + q as f32, 35.6, 5.6), v(c as f32 + 0.5 + q as f32 * 2.0, 38.6, 3.6), 0.4, 0.7, BRASS);
    }

    // ---- the stage, and the tower over it that the scenes go up into
    let deck = 4;
    let (t0, t1, s0, s1) = (cx - 16, cx + 16, 61, 79);
    k.fill((h0 + 1, 1, sw), (h1 - 1, 27, sw), wall);
    for y in 1..=41 {
        k.walls((t0, sw, t1, 80), y, y, if y == 40 { FRIEZE_GOLD } else if y == 41 { trim } else if y > 28 { wall } else { BROWN_BRICK });
        if y >= 28 {
            k.hollow((t0 + 1, s0, t1 - 1, s1), y, y);
            for z in (64..80).step_by(4) {
                if (31..=37).contains(&y) {
                    k.put(t0, y, z, GLASS_AMBER);
                    k.put(t1, y, z, GLASS_AMBER);
                }
            }
        }
    }
    k.floor((h0 + 1, s0, h1 - 1, s1), 0, |_, _| COBBLE);
    k.floor((h0 + 1, s0, h1 - 1, s1), deck, |x, _| if x % 5 == 0 { HERRING_DARK } else { HERRING_OAK });
    // a roof with a gable, and on the gable the lyre
    for z in sw - 1..=81 {
        for x in t0 - 1..=t1 + 1 {
            let u = (x - cx).abs();
            let y = 42 + (17 - u) * 2 / 5;
            k.put(x, y, z, if (17 - u) * 2 % 5 >= 3 { green } else { st(green, shape::SLAB) });
            k.put(x, y - 1, z, green);
            if z == sw || z == 80 {
                k.fill((x, 42, z), (x, y - 2, z), if u % 4 == 0 { trim } else { wall });
            }
        }
    }
    k.fill((cx - 4, 46, sw - 1), (cx + 4, 48, sw + 1), trim);
    let lyre = ["GG.......GG", "GGG.....GGG", ".GG.B.B.GG.", ".GGGGGGGGG.", ".GG.B.B.GG.", "..GGB.BGG..", "..GGB.BGG..", ".GG.B.B.GG.", ".GG.B.B.GG.", ".GGGGGGGGG.", "..GGGGGGG..", "....GGG....", "...GGGGG..."];
    for (i, row) in lyre.iter().enumerate() {
        for (j, c) in row.bytes().enumerate() {
            let (x, y) = (cx - 5 + j as i32, 48 + lyre.len() as i32 - i as i32);
            match c {
                b'G' => k.fill((x, y, sw - 1), (x, y, sw), GOLD),
                b'B' => k.put(x, y, sw - 1, st(BRASS, shape::THIN)),
                _ => {}
            }
        }
    }
    for t in [-7, -5, 5, 7] {
        k.put(cx + t, 48, sw - 1, LAMP_WARM);
        k.put(cx + t, 47, sw - 1, trim);
    }
    // the frame, which is worth more than the town, and the curtain, which is up
    for x in cx - 15..=cx + 15 {
        let u = (x - cx).abs();
        for y in deck + 1..=26 {
            let open = u <= 8 && y <= 17 - (u > 6) as i32 - (u > 7) as i32;
            for z in sw - 1..=sw {
                if (r(x, z) < back + 1.0 || z == sw) && (u <= 11 || y > 20) {
                    k.put(x, y, z, if open { AIR } else if y == 21 || y == 26 { GILT } else if y > 21 { silk } else if u == 11 || y == 20 { trim } else if u == 9 || y == 18 { GILT } else if y == 19 { MEDALLION } else { FRIEZE_GOLD });
                }
            }
            if open && (y >= 15 || u >= 7 && y > 7 || u == 8) {
                k.put(x, y, s0, if y == 15 { FRIEZE_GOLD } else { CARPET_RED });
            }
        }
    }
    for x in cx - 15..=cx + 15 {
        for z in sw - 1..=sw {
            if r(x, z) < back {
                k.fill((x, ground + 1, z), (x, deck, z), if (x - cx).abs() > 8 { silk } else { GILT });
            }
        }
    }
    // an apron over the pit, with footlights
    for x in cx - 8..=cx + 8 {
        for z in 57..sw {
            if r(x, z) < rim {
                k.fill((x, ground + 1, z), (x, deck, z), if z == 57 { GILT } else { HERRING_OAK });
                k.hollow((x, z, x, z), deck + 1, deck + 4);
            }
        }
        k.put(x, deck + 1, 57, if x % 2 == 0 { st(LAMP_WARM, shape::SLAB) } else { AIR });
    }
    // the pit. They come in from under the stage, and are never seen to leave
    for x in cx - 7..=cx + 7 {
        for z in 54..=61 {
            if z <= 56 || (x - cx).abs() <= 1 {
                k.hollow((x, z, x, z), 1, if z <= 56 { ground + 1 } else { 3 });
                k.put(x, 0, z, HERRING_DARK);
            }
        }
        k.put(x, ground + 1, 53, st(DARK_OAK, shape::SLAB));
    }
    for x in [cx - 8, cx + 8] {
        for z in 53..=56 {
            k.put(x, ground + 1, z, st(DARK_OAK, shape::SLAB));
        }
    }
    for x in [cx - 5, cx - 2, cx + 2, cx + 5] {
        k.bench(ST_STAGE, x, 1, 55, S);
        k.prop(p::STOOL, x as f32 + 0.5, 1.0, 54.5, 2.0);
    }
    k.prop(p::HARP, fx - 6.4, 1.0, 56.2, 0.6);
    k.prop(p::DRUM, fx + 7.0, 1.0, 56.2, 3.6);
    // the sea, in four rows that pass each other, a ship on it that has never arrived, and a painted storm
    k.hollow((cx - 14, 65, cx + 14, 73), 1, deck);
    k.floor((cx - 14, 65, cx + 14, 73), 0, |_, _| BLACK_MARBLE);
    k.walls((cx - 15, 64, cx + 15, 74), 1, 3, OAK);
    for x in cx - 14..=cx + 14 {
        k.put(x, deck + 1, 64, st(LAMP_WARM, shape::SLAB));
        k.put(x, deck + 1, 74, st(OAK, shape::SLAB));
    }
    for z in 65..=73 {
        k.put(cx - 15, deck + 1, z, st(OAK, shape::SLAB));
        k.put(cx + 15, deck + 1, z, st(OAK, shape::SLAB));
    }
    for (i, z) in [66, 68, 70, 72].into_iter().enumerate() {
        let m = [PLASTER_TEAL, GLAZED_LAPIS, DAMASK_BLUE, BLUE_BRICK][i];
        let mut b: Vec<([i16; 3], State)> = vec![];
        for x in -12..=12i16 {
            let h = 2.4 + i as f32 * 0.5 + ((x as f32 + i as f32 * 2.0) / 6.0 * TAU).sin() * 1.1;
            for y in 0..=h as i16 {
                b.push(([x, y, 0], if y == h as i16 { st(SNOW, if h.fract() > 0.5 { shape::CUBE } else { shape::SLAB }) } else { m }));
            }
        }
        k.mover(v(fx - 1.0, 1.6, z as f32 + 0.5), Motion::Slide { axis: 0, far: 3.0, every: 7.0 + i as f32 * 1.7, rest: 0.0, late: i as f32 * 0.3 }, b);
    }
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -5..=5i16 {
        for (y, m) in [(0i16, HULL_RED), (1, HULL_RED), (2, SIDING_WHITE)] {
            if x.abs() <= 3 + y {
                b.push(([x, y, 0], m));
            }
        }
    }
    b.extend((3..=11i16).map(|y| ([0, y, 0], st(DARK_OAK, shape::POST))));
    for y in 4..=10i16 {
        for x in -4..=4i16 {
            if x != 0 && x.abs() <= 4 - (y - 7).abs() / 2 {
                b.push(([x, y, 0], st(SAILCLOTH, shape::PANEL + N as u16)));
            }
        }
    }
    k.mover(v(fx + 3.5, 5.6, 71.5), Motion::Swing { axis: 2, far: 0.16, every: 5.4, late: 0.2 }, b);
    for x in cx - 14..=cx + 14 {
        for y in deck + 1..=24 {
            let (a, h) = ((x - cx) as f32, y as f32);
            let moon = (a + 7.0).hypot(h - 17.0);
            let bolt = [(6, 23), (6, 22), (5, 21), (5, 20), (6, 19), (7, 19), (6, 18), (6, 17), (5, 16)].contains(&(x - cx, y));
            k.put(x, y, 78, if bolt || moon < 2.4 { SNOW } else if moon < 3.3 { PLASTER_BLUE } else if ((a * 0.35).sin() * 2.0 + h * 0.8).sin() > 0.45 { CONCRETE_DARK } else if h < 9.0 { GLAZED_LAPIS } else { DAMASK_BLUE });
        }
    }
    k.bench(ST_STAGE, cx - 5, deck + 1, 62, N);
    k.focus(cx, deck + 1, 62, N);
    k.place("backstage", (cx - 13, 61, cx + 13, 63), deck + 1);
    // scenes hung up out of sight, one of them always on its way down
    for (i, z) in [63, 75, 76].into_iter().enumerate() {
        let m = [DAMASK_GREEN, PLASTER_YELLOW, SIDING_RED][i];
        let cloth = (-9..=9i16).flat_map(|x| (0..=6i16).map(move |y| (x, y))).map(|(x, y)| ([x, y, 0], st(if y == 6 { DARK_OAK } else if (x + y) % 5 == 0 { SNOW } else { m }, shape::PANEL + S as u16)));
        let ropes = (-9..=9i16).step_by(6).flat_map(|x| (7..=12i16).map(move |y| ([x, y, 0], st(ROPE_BALE, shape::THIN))));
        k.mover(v(fx + 0.5, 21.0, z as f32 + 0.5), Motion::Slide { axis: 1, far: 5.0, every: 40.0 + i as f32 * 13.0, rest: 0.25, late: i as f32 * 0.35 }, cloth.chain(ropes).collect());
    }
    // galleries for those who pull the ropes, reached from the workshops
    for y in [16, 22] {
        for q in [-1, 1] {
            k.fill((cx + q * 13, y, s0), (cx + q * 15, y, s1), GREY_WOOD);
            k.hollow(((cx + q * 13).min(cx + q * 15), s0, (cx + q * 13).max(cx + q * 15), s1), y + 1, y + 4);
        }
        k.fill((t0 + 1, y, s1), (t1 - 1, y, s1), GREY_WOOD);
        k.hollow((t0 + 1, s1, t1 - 1, s1), y + 1, y + 3);
        k.verge((t0 + 1, s0, t1 - 1, s1), y + 1, WROUGHT);
        k.bench(ST_LEVER, cx - 15, y + 1, 66, E);
        k.bench(ST_LEVER, cx + 15, y + 1, 72, W);
    }
    // the wings, and stairs from them down among the machines
    for q in [-1, 1] {
        for z in 62..s1 {
            if (z - 62) % 5 < 3 {
                k.hollow((cx + q * 16, z, cx + q * 16, z), deck + 1, deck + 4);
            }
        }
        k.flight((cx + q * 19, 1, 66), S, 4, 1, OAK, KEEP);
        for z in 66..=69 {
            k.put(cx + q * 18, deck + 1, z, st(WROUGHT, shape::PLATE + if q > 0 { E } else { W } as u16));
        }
        for z in [62, 63, 76, 77] {
            k.hollow(((cx + q * 15).min(cx + q * 16), z, (cx + q * 15).max(cx + q * 16), z), 1, 3);
        }
        // up from the corridor of the stalls
        k.hollow(((cx + q * 18).min(cx + q * 19), sw, (cx + q * 18).max(cx + q * 19), sw), 3, 7);
        for x in 18..=19 {
            k.put(cx + q * x, 3, sw - 1, st(trim, shape::STAIR + S as u16));
            k.put(cx + q * x, 3, sw, trim);
            k.put(cx + q * x, 4, sw, st(trim, shape::STAIR + S as u16));
        }
        k.prop(p::CLOTHES_RAIL, fx + 0.5 + q as f32 * 19.4, deck as f32 + 1.0, 74.5, if q < 0 { 1.0 } else { 3.0 });
        k.prop(p::TRUNK, fx + 0.5 + q as f32 * 19.2, deck as f32 + 1.0, 77.0, 0.0);
        k.put(cx + q * 18, 3, 72, st(LANTERN, 1));
        k.put(cx + q * 18, 9, 72, st(LANTERN, 1));
    }
    k.place("workshop", (cx - 13, 61, cx + 13, 63), 1);
    k.bench(ST_WORKBENCH, cx - 10, 1, 62, S);
    k.bench(ST_LEVER, cx + 10, 1, 62, S);

    // ---- behind it: four floors of people getting ready
    let rooms = [["changing", "tailor", "changing"], ["joinery", "store", "office"], ["changing", "sewing", "classroom"], ["dorm", "messhall", "bedroom"]];
    k.fill((cx - 17, 0, 81), (cx + 17, deck - 1, 88), base);
    for (f, y) in [deck, 10, 16, 22].into_iter().enumerate() {
        k.floor((cx - 17, 81, cx + 17, 88), y, |x, z| if z < 84 { if (x + z) % 2 == 0 { TILE_SLATE } else { PAVER_DARK } } else { HERRING_OAK });
        for h in 1..=5 {
            k.fill((cx - 8, y + h, 84), (cx + 17, y + h, 84), PANEL_WHITE);
            for x in [cx - 8, cx + 1, cx + 10] {
                k.fill((x, y + h, 84), (x, y + h, 88), PANEL_WHITE);
            }
        }
        for (i, x0) in [cx - 7, cx + 2, cx + 11].into_iter().enumerate() {
            k.door(x0 + 3, y + 1, 84, N, [DOOR_OAK, DOOR_GREEN, DOOR_RED][i]);
            k.room(rooms[f][i], (x0, 85, (x0 + 7).min(cx + 17), 88), y + 1, y + 6);
        }
        for x in [cx - 12, cx - 4, cx + 6, cx + 14] {
            k.put(x, y + 5, 82, st(LANTERN, 1));
        }
        // a door through to the stage, or to the galleries over it
        if f != 1 {
            for x in [cx - 10, cx + 10] {
                k.hollow((x, 79, x, 80), y + 1, y + 2);
                k.door(x, y + 1, 80, N, DOOR_STEEL);
            }
        }
    }
    k.switchback((cx - 17, 86), E, 6, deck, 22, OAK, WROUGHT);
    for (x, y) in [(cx - 10, 11), (cx - 17, 17), (cx - 10, 23)] {
        k.put(x, y, 86, AIR);
    }

    // ---- a round pavilion on either side, one for whoever rules and one for whoever pays
    for (q, kind) in [(-1, "throne"), (1, "restaurant")] {
        let px = cx + q * 23;
        let near = |x: i32, z: i32| ((x - px) as f32).hypot((z - hz) as f32);
        for z in hz - 8..=hz + 8 {
            for x in px - 8..=px + 8 {
                let far = near(x, z);
                if (x - cx) * q <= 21 || far > 7.35 || x < 0 || x >= w {
                    continue;
                }
                if far > 6.7 {
                    k.put(x, 9, z, st(trim, shape::SLAB_TOP));
                    k.put(x, 16, z, st(trim, shape::SLAB_TOP));
                    continue;
                }
                let skin = far > 5.6;
                let bay = (((x - px) as f32).atan2((z - hz) as f32) / TAU * 12.0).rem_euclid(1.0);
                for y in 0..=16 {
                    k.put(x, y, z, if y <= 1 || skin && y <= 3 { base } else if y == 9 || y == 16 { if skin { FRIEZE_GOLD } else { COFFER_BLUE } } else if skin { if (bay - 0.5).abs() < 0.27 && ((5..=7).contains(&y) || (12..=14).contains(&y)) { GLASS_AMBER } else if y == 10 { trim } else { wall } } else if y == 2 { if q < 0 { CARPET_RED } else { TILE_CHECK } } else if y == 10 { HERRING_OAK } else { AIR });
                }
            }
        }
        k.drape((px - 8, hz - 8, px + 8, hz + 8), green, |x, z| ((x - cx) * q > 21 && near(x, z) <= 7.0).then(|| 17.0 + 6.0 * (1.0 - (near(x, z) / 7.2).powi(2)).max(0.0).sqrt()));
        k.post(px, hz, 23, 25, st(GOLD, shape::POST));
        // joined to the house on two floors
        for y in [3, 11] {
            for z in hz - 1..=hz + 1 {
                k.hollow(((cx + q * 21).min(cx + q * 22), z, (cx + q * 21).max(cx + q * 22), z), y, y + 2);
                k.put(cx + q * 21, y - 1, z, trim);
                k.put(cx + q * 22, y - 1, z, trim);
                k.door(cx + q * 21, y, z, if q < 0 { W } else { E }, DOOR_GILT);
                k.put(cx + q * 21, y + 2, z, GLASS_AMBER);
            }
        }
        let (lo, hi) = if q < 0 { (px - 3, px) } else { (px, px + 3) };
        k.room(kind, (lo, hz - 3, hi, hz + 3), 3, 9);
        k.room(if q < 0 { "study" } else { "tearoom" }, (lo, hz - 3, hi, hz + 3), 11, 16);
        k.put(px, 8, hz - 2, st(LANTERN, 1));
        k.put(px, 15, hz - 2, st(LANTERN, 1));
    }

    // ---- and under all of it the lake
    let (wy, l0, l1, m0, m1, iz) = (-13, cx - 18, cx + 18, 31i32, 78, 54);
    let isle = |x: i32, z: i32| ((x - cx) as f32).hypot((z - iz) as f32);
    for z in m0..=m1 {
        for x in l0..=l1 {
            let (a, b): (i32, i32) = ((x - cx - 4).rem_euclid(9), (z - m0 - 4).rem_euclid(9));
            let pier = a < 2 && b < 2 && isle(x, z) > 7.5;
            let arch = |t: i32| ((t as f32 - 5.0) / 4.5).abs().min(1.0);
            let roof = -4 - (2.8 * arch(a).max(arch(b)).powi(2)) as i32;
            let shut = x == l0 || x == l1 || z == m0 || z == m1 || pier;
            // (stones lie just under the water, if one knows where)
            let (t, u) = ((z - 37) as f32 / 12.0, (z - 58) as f32 / 8.0);
            let ford = (0.0..=1.0).contains(&t) && (x as f32 - (fx - 9.0 + 9.0 * t + (t * TAU).sin() * 4.0)).abs() < 1.6 || (0.0..=1.0).contains(&u) && (x as f32 - (fx + 10.0 * u)).abs() < 1.5;
            k.put(x, wy - 1, z, STONE_BRICK);
            for y in wy..=-3 {
                k.put(x, y, z, if shut || y > roof { if y == wy + 1 { MOSSY_BRICK } else { STONE_BRICK } } else if y > wy { AIR } else if isle(x, z) < 6.2 { TILE_SLATE } else if ford { MOSSY_COBBLE } else if z <= 37 || z >= 66 { COBBLE } else { WATER });
            }
        }
    }
    let y = wy + 1;
    // he has an organ, a bed that shuts, and a wax head in a wig that he combs
    for x in cx - 5..=cx + 5 {
        let u = (x - cx).abs();
        k.fill((x, y, iz + 5), (x, y + 6 - u % 3 - u / 3, iz + 5), PIPES_BRASS);
    }
    k.fill((cx - 2, y, iz + 4), (cx + 2, y + 1, iz + 4), PANEL_DARK);
    k.bench(ST_STAGE, cx, y, iz + 2, S);
    k.prop(p::BED, fx - 3.4, y as f32, iz as f32 - 0.6, 0.0);
    k.prop(p::COFFIN, fx - 4.8, y as f32, iz as f32 + 1.4, 0.0);
    k.prop(p::DESK, fx + 4.6, y as f32, iz as f32 - 0.4, 3.0);
    k.prop(p::CHAIR, fx + 3.6, y as f32, iz as f32 - 0.4, 1.0);
    k.prop(p::BUST, fx + 3.2, y as f32, iz as f32 - 3.2, 0.6);
    k.prop(p::MIRROR, fx - 2.6, y as f32, iz as f32 - 4.2, 2.0);
    for (x, z) in [(-2.4f32, 3.0f32), (3.6, 2.8), (2.4, -4.2), (-4.6, -2.4), (5.0, 1.4)] {
        k.prop(p::CANDLES, fx + 0.5 + x, y as f32, iz as f32 + 0.5 + z, 0.0);
    }
    k.place("concert", (cx - 4, iz - 4, cx + 4, iz + 3), y);
    // and a boat, which comes over by itself
    k.carry(v(fx + 8.0, wy as f32 + 0.9, 41.5), Motion::Slide { axis: 2, far: 7.0, every: 47.0, rest: 0.2, late: 0.0 }, vec![([0, 0, -2], st(DARK_OAK, shape::THIN)), ([0, 1, -2], st(DARK_OAK, shape::THIN)), ([0, 2, -2], st(LANTERN, 0))], &[(p::BOAT, [0.5, 0.0, 0.0], 0.0), (p::DUMMY, [0.5, 0.2, 0.9], 0.0)]);
    for (x, z) in [(cx - 9, 33), (cx + 9, 33), (cx + 16, 70), (cx - 9, 70), (cx, 33), (cx + 2, 68)] {
        k.put(x, y, z, st(DARK_OAK, shape::POST));
        k.put(x, y + 1, z, LAMP_WARM);
    }
    // down to it from behind the great stair, and up from it among the machines
    for (x0, x1, z0, dir, n) in [(cx - 13, cx - 12, 33, N, 15), (cx + 12, cx + 12, 66, S, 13)] {
        for i in 0..n {
            let (yy, z) = (wy + 1 + i, z0 + DIR[dir].1 * i);
            for y in yy - 1..=(yy + 4).min(-1) {
                k.fill((x0 - 1, y, z), (x1 + 1, y, z), if y == yy + 2 { MOSSY_BRICK } else { STONE_BRICK });
            }
        }
        k.flight((x0, wy + 1, z0), dir, n, x1 - x0 + 1, STONE_BRICK, STONE_BRICK);
        for i in (2..n - 3).step_by(4) {
            k.put(x0 - 1, wy + 3 + i, z0 + DIR[dir].1 * i, st(LAMP_WARM, shape::CUBE));
        }
    }
    for z in 31..=36 {
        // (the foot of each stair is open to the water)
        k.hollow((cx - 14, z, cx - 11, z), y, y + 2);
    }
    k.flight((cx - 13, wy + 1, 33), N, 3, 2, STONE_BRICK, STONE_BRICK);
    k.verge((cx - 14, 13, cx - 9, 27), ground + 1, WROUGHT);
    k.verge((cx + 9, 74, cx + 14, 79), 1, WROUGHT);

    k.sign(cx, 8, 4, N);
    for q in [-1.0f32, 1.0] {
        for (x, z) in [(6.0f32, 0.7f32), (18.0, 0.7), (26.0, 14.0), (26.0, 30.0)] {
            k.prop(p::STREET_LAMP, fx + 0.5 + q * x, 1.0, z, 0.0);
        }
        for z in [10.0f32, 20.0] {
            k.prop(p::BENCH, fx + 0.5 + q * 25.0, 1.0, z, if q < 0.0 { 3.0 } else { 1.0 });
        }
        for z in [62, 70, 78] {
            k.put(cx + q as i32 * 26, 0, z, GRASS);
            k.tree(Tree::Cypress, cx + q as i32 * 26, 1, z);
        }
    }
    k.entry(cx, 0);
    k.storeys = 7;
    k.far([a0, 0, 4], [a1 + 1, 25, 28], 0.0, wall, ROOF_ZINC, true);
    k.far([h0, 0, 28], [h1 + 1, 29, 80], 0.0, wall, ROOF_ZINC, true);
    k.far([cx - 18, 0, 80], [cx + 19, 29, 90], 0.0, wall, ROOF_ZINC, true);
    k.far([cx - 13, 29, hz - 13], [cx + 14, 47, hz + 14], 0.55, wall, green, false);
    k.far([t0, 28, sw], [t1 + 1, 46, 81], 0.0, wall, green, true);
    for q in [-1, 1] {
        k.far([cx + q * 23 - 6, 0, hz - 6], [cx + q * 23 + 7, 20, hz + 7], 0.2, wall, green, true);
    }
}

/// The first thing one would walk into from the street, at this height.
fn front_at(k: &Work, x: i32, y: i32) -> Option<i32> {
    (0..k.d).find(|z| !k.free(x, y, *z))
}
/// A hat of the sort that is worn from side to side: the middle of its brim, half its span, how high and how thick it is, what
/// it is made of and what it is trimmed with. It is hollow, and the brim is a floor.
fn bicorne(k: &mut Work, (cx, y0, cz): (i32, i32, i32), (a, h, t): (f32, f32, f32), felt: Id, braid: Id) {
    // the lower edge droops toward the points, and the upper one comes down to meet it
    let low = |u: f32| y0 as f32 - a * 0.17 * u.abs().powi(3);
    let high = |u: f32| low(u) + 0.6 + h * (1.0 - u.abs().powf(2.2)).max(0.0).powf(0.75);
    let inside = |x: i32, y: i32, z: i32| {
        let (u, y) = ((x - cx) as f32 / a, y as f32);
        let (l, g) = (low(u), high(u));
        let up = ((y - l) / (g - l)).clamp(0.0, 1.0);
        u.abs() <= 1.0 && y >= l - 0.5 && y <= g && (z - cz).abs() as f32 <= t * (1.0 - u * u).max(0.0).sqrt() * (1.0 - up.powf(2.6)) + 0.6
    };
    let (n, m) = (a.ceil() as i32, t.ceil() as i32 + 1);
    k.hull((cx - n, y0 - 4, cz - m), (cx + n, y0 + h as i32 + 1, cz + m), inside, |x, y, _| {
        let u = (x - cx) as f32 / a;
        let edge = (-1..=1).any(|q| y as f32 + 1.2 > high((x + q - cx) as f32 / a));
        if edge || u.abs() > 0.94 { braid } else { felt }
    });
    k.soften((cx - n - 1, y0 - 4, cz - m - 1), (cx + n + 1, y0 + h as i32 + 2, cz + m + 1));
    for q in [-1, 1] {
        // a tassel at either end
        let (x, y) = (cx + q * (n - 1), low(1.0) as i32 - 1);
        k.post(x, cz, y - 2, y, st(braid, shape::THIN));
        k.put(x, y - 3, cz, st(braid, shape::POST));
    }
}
/// What a hat has on it so that one knows whose side it is on: three rings of colour and a loop of braid up to the edge.
fn cockade(k: &mut Work, x: i32, y: i32, r: i32, braid: Id) {
    for b in -r..=r {
        for a in -r..=r {
            let q = (a as f32).hypot(b as f32);
            if q <= r as f32 + 0.3 {
                if let Some(z) = front_at(k, x + a, y + b).filter(|z| *z > 0) {
                    k.put(x + a, y + b, z - 1, if q < r as f32 * 0.4 { CLAD_BLUE } else if q < r as f32 * 0.75 { PLASTER_WHITE } else { CLAD_RED });
                }
            }
        }
    }
    for b in r + 1..r + 5 {
        if let Some(z) = front_at(k, x, y + b).filter(|z| *z > 0 && id(k.c.get(x, y + b, *z)) != braid) {
            k.put(x, y + b, z - 1, st(braid, shape::PANEL + S as u16));
        }
    }
}
/// A box for somebody who has to stand there whatever the weather: its middle, its open side, painted in slanting stripes.
fn sentry_box(k: &mut Work, x: i32, z: i32, roof: Id) {
    let stripe = [CLAD_BLUE, PLASTER_WHITE, CLAD_RED];
    k.fill((x - 1, 0, z), (x + 1, 0, z + 2), PAVER_DARK);
    for y in 1..=4 {
        for b in 0..3 {
            for a in -1..=1i32 {
                let open = a == 0 && b < 2 && y < 4;
                k.put(x + a, y, z + b, if open { AIR } else { stripe[(y + a.abs() + 2 - b).rem_euclid(3) as usize] });
            }
        }
    }
    k.cone(x as f32, 5, z as f32 + 1.0, 2.4, 3, 0.0, roof, Some(st(GILT, shape::POST)));
    k.put(x, 3, z + 1, st(LANTERN, 1));
}

fn gendarmes(k: &mut Work) {
    // whoever wears a hat like that has been told that somebody is watching over him. Nobody has ever been seen up there
    let big = k.w > 30;
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (wall, base, trim) = stone(k);
    k.family(if k.o.tier >= 2 { 0 } else { 5 });
    let slate = k.pick(&[ROOF_SLATE, ROOF_ZINC, ROOF_SCALE]);
    let felt = k.pick(&[ROOF_BLACK, BASALT, CLAD_BLACK]);
    let braid = if k.o.tier >= 2 { GILT } else { BRASS };
    (k.s.wall, k.s.upper, k.s.base, k.s.roof, k.s.gable) = (wall, wall, base, slate, slate);
    // ---- the house in the middle
    let (hw, z0, z1) = if big { (9, 7, 18) } else { (7, 6, 15) };
    let ys: Vec<i32> = if big { vec![0, 7, 12, 17] } else { vec![0, 6, 11] };
    let brim = ys[ys.len() - 1];
    k.sheet(brim + if big { 24 } else { 18 }, 8);
    k.floor((0, 0, w - 1, z0), 0, |x, z| if (x - cx).abs() <= 2 { PAVER } else if (x + z) % 2 == 0 { PLAZA } else { PAVER });
    let (x0, x1) = (cx - hw, cx + hw);
    if big {
        // two long houses behind it on either hand, and across the end the house one is not shown
        for q in [-1, 1] {
            let (a, b) = if q < 0 { (2, 10) } else { (w - 11, w - 3) };
            let rooms = if q < 0 { ("split:messhall/7,scullery/4,store/3", "one:barracks") } else { ("split:stable/7,armoury/5", "split:offices/7,office/4") };
            k.house(vec![Wing::new(a, 10, b, 35, 2, Roof::Mansard)], vec![0, 6, 11], Front::House, rooms.0, rooms.1);
        }
    }
    k.house_with(vec![Wing::new(x0, z0, x1, z1, ys.len() as i32 - 1, Roof::None)], ys.clone(), Front::Blank, "", "", |s| s.back_door = false);
    for y in &ys[1..] {
        k.level((x0, z0, x1, z1), *y, HERRING_OAK);
    }
    k.level((x0, z0, x1, z1), 0, TILE_CHECK);
    // ---- the gate, or if it is a small one, the door: banded stone, and an arch
    let half = if big { 2 } else { 1 };
    let tall = if big { 5 } else { 3 };
    for x in cx - half - 2..=cx + half + 2 {
        let a = (x - cx).abs();
        for y in 1..ys[1] {
            for z in 0..z0 {
                if !k.free(x, y, z) {
                    k.put(x, y, z, AIR);
                }
            }
            let arch = a <= half && y <= tall + (a < half) as i32;
            k.put(x, y, z0, if arch { AIR } else if a == half + 2 || y % 2 == 1 { base } else { trim });
            if !arch {
                k.put(x, y, z0 - 1, st(if y % 2 == 1 { base } else { trim }, shape::PANEL + S as u16));
            }
        }
    }
    k.put(cx, tall + 2 - (!big) as i32, z0 - 1, MEDALLION);
    // ---- the hat
    let cz = (z0 + z1) / 2;
    let (a, h, t) = if big { (18.0, 12.5, 6.2) } else { (10.2, 9.6, 5.0) };
    k.fill((x0, brim, z0), (x1, brim, z1), trim);
    bicorne(k, (cx, brim, cz), (a, h, t), felt, braid);
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), brim, |_, _| OAK);
    let side = if k.r.chance(0.5) { 1 } else { -1 };
    // the badge of it in front, where a hat has one
    let zz = cz - t as i32 - 1;
    if big {
        k.badge((cx, brim + 2, zz), 1, false);
    } else {
        k.shield((cx, brim + 1, zz), CLAD_BLACK, GLAZED_LAPIS, braid);
    }
    for y in brim + 1..brim + 14 {
        for x in cx - 6..=cx + 6 {
            if !k.free(x, y, zz) {
                // (sewn on, where there is hat behind it)
                let back = (zz + 1..cz).find(|z| !k.free(x, y, *z)).unwrap_or(zz + 1);
                k.fill((x, y, zz + 1), (x, y, back), felt);
            }
        }
    }
    let off = side * if big { 9 } else { 7 };
    cockade(k, cx + off, brim + if big { 5 } else { 3 }, 2, braid);
    // and the feathers, which nod
    let (px, py) = (cx + off, brim as f32 + if big { 8.0 } else { 5.6 });
    let s = if big { 1.0 } else { 0.7 };
    let mut plume: Vec<Lump> = vec![];
    for (i, m) in [CLAD_BLUE, PLASTER_WHITE, CLAD_RED].into_iter().enumerate() {
        let q = i as f32;
        plume.extend(lumps(&[(v(0.0, q * 3.0, -q * 0.2) * s, 0.7 + q * 0.35), (v(0.0, q * 3.0 + 1.6, -q * 0.5) * s, 0.9 + q * 0.35), (v(0.0, q * 3.0 + 3.0, -q * 1.0) * s, if i == 2 { 0.7 } else { 1.05 + q * 0.35 })], m));
    }
    k.mover(v(px as f32 + 0.5, py, (cz - 2) as f32 + 0.5), Motion::Swing { axis: 0, far: 0.09, every: 4.4, late: 0.0 }, cast_model(&plume, 0.5));
    // round windows in it, for whoever is under it
    for q in [-1, 1] {
        for off in if big { vec![5, 12] } else { vec![6] } {
            for (fz, dz) in [(true, -1), (false, 1)] {
                let x = cx + q * off;
                let Some(z) = (if fz { front_at(k, x, brim + 3) } else { (0..d).rev().find(|z| !k.free(x, brim + 3, *z)) }) else { continue };
                if big && fz && off == 5 || !big && fz {
                    continue;
                }
                k.put(x, brim + 3, z, GLASS_AMBER);
                k.put(x, brim + 3, z + dz, st(braid, shape::PLATE + if fz { S } else { N } as u16));
                k.put(x, brim + 3, z + dz, AIR);
            }
        }
    }
    // ---- a balcony to say things from, with a drum at either end of it for before and after
    let (by, bw) = (ys[1], if big { 6 } else { 4 });
    let out = if big { 3 } else { 2 };
    for x in cx - bw..=cx + bw {
        for z in z0 - out..z0 {
            k.put(x, by, z, if z == z0 - out || (x - cx).abs() == bw { FRIEZE } else { trim });
            k.fill((x, by + 1, z), (x, by + 3, z), AIR);
        }
        if (x - cx).abs() == bw || (x - cx).abs() == half + 2 {
            k.put(x, by - 1, z0 - 1, st(trim, shape::STAIR_TOP + S as u16));
            k.put(x, by - 1, z0 - 2, st(trim, shape::STAIR_TOP + S as u16));
        }
        k.put(x, by + 1, z0 - out, st(WROUGHT, shape::PLATE + N as u16));
    }
    for z in z0 - out..z0 {
        for (x, e) in [(cx - bw, W), (cx + bw, E)] {
            k.put(x, by + 1, z, st(WROUGHT, if z == z0 - out { shape::PLATE_L + if e == W { 3 } else { 0 } } else { shape::PLATE + e as u16 }));
        }
    }
    for x in cx - 1..=cx + 1 {
        k.fill((x, by + 1, z0), (x, by + 3, z0), if x == cx { AIR } else { GLASS_DRAPE });
        k.put(x, by + 4, z0, FRIEZE_GOLD);
    }
    k.door(cx, by + 1, z0, N, DOOR_WHITE);
    k.put(cx, by + 3, z0, GLASS_DRAPE);
    for q in [-1.0f32, 1.0] {
        k.prop(p::DRUM, cx as f32 + 0.5 + q * (bw as f32 - 0.9), by as f32 + 1.0, z0 as f32 - 1.0, 0.0);
    }
    for (i, m) in [DAMASK_BLUE, SAILCLOTH, DAMASK_RED].into_iter().enumerate() {
        for q in [-1, 1] {
            // the colours, over the edge of it
            for y in 1..=if big { 3 } else { 2 } {
                k.soft(cx + q * (half + 1 + i as i32) + if big { q } else { 0 }, by - y, z0 - out, st(m, shape::PLATE + S as u16));
            }
        }
    }
    k.focus(cx, by + 1, z0 - out + 1, N);
    // ---- in front: a box on each side, a lamp, a rail with gilt points
    for q in [-1, 1] {
        sentry_box(k, cx + q * if big { 7 } else { 6 }, 1, slate);
        for x in 1..cx - if big { 9 } else { 8 } {
            let x = if q < 0 { x } else { w - 1 - x };
            k.put(x, 1, 1, st(WROUGHT, shape::PANE));
            k.put(x, 2, 1, if x % 3 == 1 { st(braid, shape::THIN) } else { st(WROUGHT, shape::PANE) });
        }
        k.prop(p::STREET_LAMP, cx as f32 + 0.5 + q as f32 * if big { 4.0 } else { 3.6 }, 1.0, 0.9, 0.0);
    }
    if big { court_of_gendarmes(k, (x0, z0, x1, z1), &ys, base, trim, slate) } else { post_of_gendarmes(k, (x0, z0, x1, z1), &ys, base) }
    k.entry(cx, 0);
    k.storeys = ys.len() as i32;
    k.far([cx - a as i32, brim, cz - 4], [cx + a as i32 + 1, brim + h as i32 + 1, cz + 5], 0.55, felt, felt, false);
}

/// Inside the small one.
fn post_of_gendarmes(k: &mut Work, (x0, z0, x1, z1): Rect, ys: &[i32], base: Id) {
    let cx = (x0 + x1) / 2;
    let (a, b) = (x0 + 1, x1 - 1);
    k.door(cx, 1, z0, N, DOOR_BLUE);
    k.put(cx, 3, z0, GLASS_AMBER);
    k.fill((cx - 1, 1, z0), (cx - 1, 3, z0), GLASS_DRAPE);
    k.fill((cx + 1, 1, z0), (cx + 1, 3, z0), GLASS_DRAPE);
    // the desk faces the door; behind it, two doors that open from this side only
    k.flight((a, 1, z1 - 2), N, 6, 1, OAK, OAK);
    k.fill((a + 2, 1, z1 - 4), (a + 2, 5, z1 - 1), base);
    k.cells((a + 3, z1 - 4, b, z1 - 1), (1, 6), N, 4, base);
    k.bench(ST_GUARD, cx + 3, 1, z0 + 2, E);
    k.prop(p::COUNTER_S, cx as f32 + 3.5, 1.0, z0 as f32 + 3.5, 3.0);
    k.prop(p::BENCH, cx as f32 - 2.6, 1.0, z0 as f32 + 1.4, 2.0);
    k.prop(p::WEAPON_RACK, b as f32 + 0.8, 1.0, z0 as f32 + 2.4, 3.0);
    k.bench(ST_BOARD, a + 2, 1, z0 + 1, S);
    k.put(cx, 5, z0 + 2, st(LANTERN, 1));
    k.place("police", (a + 1, z0 + 1, b, z1 - 5), 1);
    k.brink((a, z0 + 1, b, z1 - 1), ys[1], st(WROUGHT, shape::PANE));
    k.ladder(b, z0 + 5, ys[1] + 1, ys[2], E);
    k.room("barracks", (a + 1, z0 + 1, b, z1 - 1), ys[1] + 1, ys[2]);
    k.room_from("store", (a + 2, z0 + 3, b, z1 - 1), ys[2] + 1, ys[2] + 6, &[(b - 1, z0 + 5)]);
}

/// The large one: a passage through the house in the middle, a court, and what stands round it.
fn court_of_gendarmes(k: &mut Work, (x0, z0, x1, z1): Rect, ys: &[i32], base: Id, trim: Id, slate: Id) {
    let (w, d) = (k.w, k.d);
    let cx = (x0 + x1) / 2;
    // ---- through it
    for z in z0..=z1 {
        for x in cx - 3..=cx + 3 {
            let a = (x - cx).abs();
            for y in 1..ys[1] {
                let open = a <= 2 && y <= 5 + (a < 2) as i32;
                k.put(x, y, z, if open { AIR } else if y % 2 == 1 { base } else { trim });
            }
            k.put(x, 0, z, if a == 3 { base } else if (x + z) % 2 == 0 { PAVER_DARK } else { PAVER });
        }
    }
    for z in [z0 + 1, z1 - 1] {
        for q in [-1, 1] {
            for y in 1..=4 {
                k.put(cx + q * 2, y, z, st(WROUGHT, shape::PLATE + if q < 0 { W } else { E } as u16));
                k.put(cx + q * 2, y, z + if z < z1 - 1 { 1 } else { -1 }, st(WROUGHT, shape::PLATE + if q < 0 { W } else { E } as u16));
            }
        }
    }
    k.put(cx, 6, (z0 + z1) / 2, st(LANTERN, 1));
    // to the right the desk, which looks out into the passage; to the left the stairs
    let (ra, rb) = (cx + 4, x1 - 1);
    k.fill((cx + 3, 2, z0 + 3), (cx + 3, 3, z0 + 6), AIR);
    k.fill((cx + 3, 1, z0 + 3), (cx + 3, 1, z0 + 6), st(DARK_OAK, shape::CUBE));
    k.bench(ST_GUARD, cx + 4, 1, z0 + 4, E);
    k.prop(p::COUNTER_S, cx as f32 + 4.5, 1.0, z0 as f32 + 5.5, 3.0);
    k.prop(p::LEDGER, cx as f32 + 4.5, 2.0, z0 as f32 + 5.4, 1.0);
    k.door(cx + 3, 1, z1 - 3, E, DOOR_BLUE);
    k.prop(p::FILES, rb as f32 + 0.3, 1.0, z0 as f32 + 1.6, 3.0);
    k.prop(p::FILES, rb as f32 + 0.3, 1.0, z0 as f32 + 2.3, 3.0);
    k.prop(p::WEAPON_RACK, rb as f32 + 0.8, 1.0, z0 as f32 + 5.0, 3.0);
    k.prop(p::STOOL, ra as f32 + 1.7, 1.0, z0 as f32 + 3.4, 3.0);
    k.prop(p::BENCH, ra as f32 + 2.4, 1.0, z1 as f32 - 0.5, 0.0);
    k.prop(p::WATCH_ORDERS, rb as f32 + 0.9, 2.4, z0 as f32 + 7.5, 3.0);
    k.place("police", (ra, z0 + 1, rb, z1 - 1), 1);
    k.put(ra + 2, 6, z0 + 5, st(LANTERN, 1));
    let lb = x0 + 1;
    k.door(cx - 3, 1, z1 - 3, W, DOOR_BLUE);
    k.flight((lb, 1, z1 - 2), N, 7, 2, OAK, OAK);
    k.prop(p::BENCH, cx as f32 - 4.6, 1.0, z0 as f32 + 1.4, 2.0);
    k.put(cx - 5, 6, z1 - 2, st(LANTERN, 1));
    // over it the captain, over him what he has written down, and in the hat a row of beds
    k.brink((x0 + 1, z0 + 1, x1 - 1, z1 - 1), ys[1], st(WROUGHT, shape::PANE));
    k.flight((x1 - 1, ys[1] + 1, z0 + 2), S, 5, 2, OAK, OAK);
    k.room("office", (cx - 4, z0 + 1, cx + 5, z1 - 1), ys[1] + 1, ys[2]);
    k.brink((x0 + 1, z0 + 1, x1 - 1, z1 - 1), ys[2], st(WROUGHT, shape::PANE));
    k.flight((x0 + 1, ys[2] + 1, z1 - 3), N, 5, 2, OAK, OAK);
    for x in (cx - 3..=cx + 4).step_by(3) {
        for z in [z0 + 3, z0 + 4, z1 - 4, z1 - 3] {
            k.fill((x, ys[2] + 1, z), (x, ys[2] + 3, z), BOOKSHELF);
        }
    }
    k.bench(ST_DESK, cx, ys[2] + 1, z0 + 1, S);
    k.prop(p::CHAIR, cx as f32 + 0.5, ys[2] as f32 + 1.0, z0 as f32 + 2.6, 0.0);
    k.prop(p::FILES, cx as f32 + 3.4, ys[2] as f32 + 1.0, z0 as f32 + 1.8, 2.0);
    k.put(cx, ys[3] - 1, (z0 + z1) / 2, st(LANTERN, 1));
    k.place("library", (cx - 4, z0 + 1, cx + 5, z1 - 1), ys[2] + 1);
    k.brink((x0 + 1, z0 + 1, x1 - 1, z1 - 1), ys[3], st(WROUGHT, shape::PANE));
    let mid = (z0 + z1) / 2;
    for i in 0..4 {
        k.prop(p::BUNK, cx as f32 - 2.6 + i as f32 * 3.0, ys[3] as f32 + 1.0, mid as f32 + 2.0, 0.0);
    }
    k.supper(p::TABLE, cx as f32 + 7.0, ys[3] as f32 + 1.0, mid as f32 - 1.6, true, p::STOOL, &[p::BOTTLE, p::CARDS]);
    k.put(cx + 3, ys[3] + 5, mid, st(LANTERN, 1));
    k.place("barracks", (cx - 4, mid - 3, cx + 8, mid + 3), ys[3] + 1);
    // ---- the court
    let (a0, a1, b0, b1) = (11, w - 12, z1 + 1, d - 11);
    k.floor((a0, b0, a1, b1), 0, |x, z| if (x - cx).abs() <= 1 { PAVER } else if (x * 3 + z * 5) % 7 < 2 { PAVER_DARK } else { COBBLE });
    for z in b0..=b1 {
        for (x, e) in [(10, E), (w - 11, W)] {
            if (z - b0) % 8 == 5 {
                k.fill((x + DIR[e].0, 1, z), (x + DIR[e].0, 2, z), AIR);
                k.door(x, 1, z, e, DOOR_BLUE);
                k.put(x - DIR[e].0, 1, z, AIR);
                k.put(x - DIR[e].0, 2, z, AIR);
                k.put(x + DIR[e].0, 3, z, st(LANTERN, 0));
            }
        }
    }
    for q in [-1.0f32, 1.0] {
        k.prop(p::STREET_LAMP, cx as f32 + 0.5 + q * 5.0, 1.0, b0 as f32 + 2.0, 0.0);
        k.prop(p::BENCH, cx as f32 + 0.5 + q * 7.6, 1.0, b0 as f32 + 5.0, if q < 0.0 { 1.0 } else { 3.0 });
    }
    // it is let down and drawn up again all day long, so that the rope does not set. There is no other reason
    let (gx, gz) = (cx, b1 - 5);
    k.fill((gx - 2, 1, gz - 2), (gx + 2, 1, gz + 2), DARK_OAK);
    k.fill((gx - 2, 1, gz - 3), (gx + 2, 1, gz - 3), st(DARK_OAK, shape::STAIR + S as u16));
    for q in [-1, 1] {
        k.fill((gx + q, 2, gz), (gx + q, 10, gz), st(BATTEN_RED, shape::POST));
        k.put(gx + q, 2, gz + 1, st(BATTEN_RED, shape::STAIR + N as u16));
    }
    k.fill((gx - 1, 11, gz), (gx + 1, 11, gz), BATTEN_RED);
    k.put(gx, 2, gz, st(BATTEN_RED, shape::PANEL + S as u16));
    k.put(gx, 2, gz + 1, st(BATTEN_RED, shape::SLAB));
    k.put(gx, 2, gz + 2, st(BATTEN_RED, shape::SLAB));
    k.prop(p::BASKET, gx as f32 + 0.5, 2.0, gz as f32 - 0.7, 0.0);
    k.mover(v(gx as f32 + 0.5, 4.5, gz as f32 + 0.5), Motion::Slide { axis: 1, far: 5.0, every: 34.0, rest: 0.3, late: 0.0 }, vec![([0, 0, 0], st(STEEL, shape::PLATE + S as u16)), ([0, 1, 0], st(STEEL_DARK, shape::PANEL + S as u16))]);
    // ---- the house at the end of it: two floors of doors
    let (c0, c1) = (2, w - 3);
    let (e0, e1) = (d - 10, d - 3);
    k.fill((c0, 0, e0), (c1, 10, e1), base);
    for f in 0..2 {
        let y = f * 5;
        k.fill((c0 + 1, y + 1, e0 + 1), (c1 - 1, y + 4, e1 - 1), AIR);
        k.floor((c0 + 1, e0 + 1, c1 - 1, e1 - 1), y, |_, _| PAVER_DARK);
        k.fill((c0 + 7, y + 1, e0 + 3), (c0 + 7, y + 4, e1 - 1), base);
        k.cells((c0 + 8, e0 + 3, c1 - 1, e1 - 1), (y + 1, y + 5), N, 3, base);
        for x in c0 + 8..c1 - 1 {
            // a hole each, too high to see out of
            if (x - c0 - 8) % 4 == 1 {
                k.put(x, y + 4, e1, st(BARS, shape::PANE));
            }
            if (x - c0) % 6 == 4 && !(x > a1 || x < a0) && (x - cx).abs() > 2 {
                k.put(x, y + 3, e0, st(BARS, shape::PANE));
            }
        }
        for x in [c0 + 5, cx - 6, cx + 6, c1 - 3] {
            k.put(x, y + 4, e0 + 1, st(LANTERN, 1));
        }
    }
    k.flight((c0 + 1, 1, e0 + 6), N, 5, 2, STONE_BRICK, base);
    k.floor((c0 + 1, e0 + 1, c0 + 2, e0 + 1), 5, |_, _| PAVER_DARK);
    k.brink((c0 + 1, e0 + 1, c0 + 6, e1 - 1), 5, st(WROUGHT, shape::PANE));
    k.prop(p::RESTRAINT, c0 as f32 + 5.4, 6.0, e1 as f32 - 1.2, 0.0);
    k.prop(p::TABLE, c0 as f32 + 5.4, 6.0, e1 as f32 - 3.4, 0.0);
    k.prop(p::STOOL, c0 as f32 + 4.2, 6.0, e1 as f32 - 3.4, 1.0);
    k.place("interrogation", (c0 + 3, e0 + 3, c0 + 6, e1 - 1), 6);
    for x in cx - 2..=cx + 2 {
        let a = (x - cx).abs();
        for y in 1..=6 {
            k.put(x, y, e0 - 1, st(if y % 2 == 1 { base } else { trim }, if a == 2 || y > 4 { shape::PANEL + S as u16 } else { shape::CUBE }));
            if a < 2 && y < 5 {
                k.put(x, y, e0 - 1, AIR);
                k.put(x, y, e0, if a == 1 || y > 2 { DARK_OAK } else { AIR });
            }
        }
    }
    k.door(cx, 1, e0, N, DOOR_BARS);
    k.put(cx, 6, e0 - 1, MEDALLION_DARK);
    k.roof((c0, e0, c1, e1), 11, Roof::Mansard, slate, 1);
    k.fill((c0, 10, e0), (c1, 10, e1), trim);
    k.level((c0, e0, c1, e1), 10, trim);
    k.far([2, 0, 10], [11, 15, 36], 0.1, k.s.wall, slate, true);
    k.far([w - 11, 0, 10], [w - 2, 15, 36], 0.1, k.s.wall, slate, true);
    k.far([2, 0, e0], [w - 2, 14, e1 + 1], 0.1, base, slate, false);
    k.far([x0, 0, z0], [x1 + 1, ys[3], z1 + 1], 0.0, k.s.wall, slate, true);
}

/// Which way a thing faces that looks along (dx, dz), in quarter turns.
fn facing(dx: f32, dz: f32) -> f32 {
    dx.atan2(-dz) / TAU * 4.0
}

fn crown_palace(k: &mut Work) {
    // there has been no king for longer than anybody can prove. The crown was made to measure all the same, and what it was
    // measured on stands in the cellar. They go down and measure it again every spring. Every spring they have to let it out
    k.sheet(66, 12);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 30);
    let (fx, fz) = (cx as f32, cz as f32);
    let mid = v(fx + 0.5, 0.0, fz + 0.5);
    let (wall, base, trim) = stone(k);
    k.family(0);
    let slate = k.pick(&[ROOF_SLATE, ROOF_ZINC, ROOF_PATINA]);
    (k.s.wall, k.s.upper, k.s.base, k.s.roof, k.s.gable) = (wall, wall, base, slate, slate);
    let velvet = k.pick(&[DAMASK_RED, DAMASK_RED, DAMASK_BLUE, DAMASK_GREEN]);
    const F: i32 = 4;
    const UP: i32 = 10;
    // ---- a square to be addressed in, and steps as wide as a street
    k.floor((0, 0, w - 1, 17), 0, |x, z| { let q = (x - cx).abs(); if q <= 2 { PAVER } else if (q - z) % 6 == 0 { PAVER_WARM } else { PLAZA } });
    k.fill((2, 0, 17), (w - 3, F, d - 4), base);
    k.fill((cx - 18, 0, 13), (cx + 18, F, 17), base);
    k.floor((cx - 18, 13, cx + 18, 17), F, |x, z| if (x + z) % 2 == 0 { MARBLE } else { PLAZA });
    k.floor((2, 17, w - 3, 18), F, |_, _| PLAZA);
    k.flight((cx + 15, 1, 9), S, F, 31, trim, base);
    for x in 2..w - 2 {
        if (x - cx).abs() > 18 {
            k.put(x, F + 1, 17, if x % 5 == 2 { trim } else { st(BALUSTER, shape::PANE) });
        }
    }
    for q in [-1, 1] {
        k.fill((cx + q * 16, 0, 9), (cx + q * 18, F, 12), base);
        k.fill((cx + q * 16, F + 1, 9), (cx + q * 18, F + 1, 11), trim);
        k.prop(p::STATUE, (cx + q * 17) as f32 + 0.5, F as f32 + 2.0, 10.4, 0.0);
        for x in 1..cx - 11 {
            // a rail along the street, with a lamp on every pier of it
            let (n, x) = (x % 6, if q < 0 { x } else { w - 1 - x });
            k.put(x, 1, 1, if n == 1 { trim } else { st(BALUSTER, shape::PANE) });
            if n == 1 {
                k.put(x, 2, 1, st(trim, shape::POST));
                k.put(x, 3, 1, LAMP_WARM);
            }
        }
        k.prop(p::FLAG, (cx + q * 21) as f32 + 0.5, 1.0, 5.5, 0.0);
        k.prop(p::BENCH, (cx + q * 24) as f32 + 0.5, 1.0, 9.0, 0.0);
    }
    // ---- a wing to either hand, for writing and for having written
    for (a, b, down, up) in [(3, 16, "split:offices/7,offices/6", "split:council/8,office/3,office/3"), (w - 17, w - 4, "split:library/8,study/4", "split:restaurant/8,scullery/3,lounge/4")] {
        k.house(vec![Wing::new(a, 19, b, 45, 2, Roof::Mansard)], vec![F, UP, UP + 5], Front::House, down, up);
    }
    // ---- the hall in front: a wall with three doors, a floor over it with a window to appear in
    let (v0, v1, vz) = (cx - 14, cx + 14, 18);
    k.fill((v0, F, vz), (v1, UP + 7, cz - 6), wall);
    for (y, top) in [(F, UP), (UP, UP + 7)] {
        k.fill((v0 + 1, y + 1, vz + 1), (v1 - 1, top - 1, cz - 6), AIR);
        k.floor((v0 + 1, vz + 1, v1 - 1, cz - 6), y, |x, z| if y == F { if (x + z) % 2 == 0 { MARBLE } else { BLACK_MARBLE } } else { HERRING_DARK });
    }
    // ---- the round room behind it
    let r = 12.0f32;
    k.disc(fx, fz, r, F, base);
    k.drum(fx, fz, r, F + 1, 28, wall);
    k.disc(fx, fz, r - 1.0, F, HERRING_DARK);
    for y in [27, 28] {
        // (weasel, and every black spot the end of a tail)
        k.ring(fx, fz, r - 1.0, r + 1.0, y, SAILCLOTH);
    }
    k.about(fx, fz, r + 1.0, 36, 0.0, |c, x, z, _| c.put(x, 27, z, LACQUER_BLACK));
    k.about(fx, fz, r + 1.0, 36, 0.0139, |c, x, z, _| c.put(x, 28, z, LACQUER_BLACK));
    k.about(fx, fz, r + 0.8, 24, 0.0, |c, x, z, _| for y in UP + 8..=26 { c.soft(x, y, z, if y == 26 { CAPITAL } else { COLUMN }) });
    k.about(fx, fz, r, 24, 0.0208, |c, x, z, _| for y in UP + 9..=24 { if c.is_solid(x, y, z) { c.put(x, y, z, if y == UP + 9 || y == 24 { trim } else { GLASS_BRONZE }) } });
    // ---- and on it the crown: a band with stones in it, eight flowers, eight arches, and a cap of velvet
    let y0 = 29;
    let at = |a: f32, r: f32, y: f32| { let (x, z) = out(mid.x, mid.z, a, r); v(x, y, z) };
    for y in y0..=y0 + 4 {
        k.ring(fx, fz, r - 1.2, r + if y == y0 || y == y0 + 4 { 1.4 } else { 0.8 }, y, if y == y0 || y == y0 + 4 { GOLD } else { GILT });
    }
    for i in 0..48 {
        let (x, z) = spot(fx, fz, i as f32 / 48.0, r + 1.6);
        for y in [y0, y0 + 4] {
            if i % 2 == 0 {
                k.soft(x, y, z, st(PLASTER_WHITE, shape::CUBE));
            }
        }
        if i % 3 == 1 {
            let (x, z) = spot(fx, fz, i as f32 / 48.0, r + 1.0);
            let m = [CLAD_RED, GLAZED_LAPIS, GLAZED_GREEN][(i / 3) as usize % 3];
            k.fill((x, y0 + 1, z), (x, y0 + 3, z), m);
        }
    }
    // (it swells between the arches, as if there were something under it)
    let top = 44.0f32;
    k.hull((cx - 14, y0, cz - 14), (cx + 14, top as i32, cz + 14), |x, y, z| {
        let (dx, dz) = ((x - cx) as f32, (z - cz) as f32);
        let t = ((y as f32 - y0 as f32) / (top - y0 as f32)).clamp(0.0, 1.0);
        let puff = 1.0 - ((dx.atan2(dz) * 4.0).cos()).abs().powi(3) * 0.09;
        y >= y0 && dx.hypot(dz) <= 11.4 * (1.0 - t.powf(2.6)).max(0.0).sqrt() * puff * (1.0 + 0.07 * (t * 5.0).min(1.0))
    }, |_, y, _| if y < y0 + 6 { GLASS_AMBER } else { velvet });
    k.soften((cx - 14, y0 + 6, cz - 14), (cx + 14, top as i32 + 1, cz + 14));
    let mut gold: Vec<Lump> = vec![];
    let mut pearls: Vec<Lump> = vec![];
    for i in 0..8 {
        let a = i as f32 / 8.0;
        let arch = [(at(a, 12.6, 33.5), 1.0), (at(a, 13.4, 38.0), 0.95), (at(a, 12.0, 42.6), 0.95), (at(a, 8.0, 46.4), 0.9), (at(a, 3.4, 47.2), 0.9), (at(a, 0.8, 45.6), 0.9)];
        gold.extend(lumps(&arch, GOLD));
        for (r, y) in [(13.9, 36.0), (14.2, 38.6), (13.8, 41.2), (12.0, 43.8), (9.6, 46.2), (6.6, 47.8), (3.8, 48.2)] {
            pearls.push(Lump::egg(at(a, r, y), v(0.85, 0.85, 0.85), PLASTER_WHITE));
        }
        // between two arches a flower, and at the foot of each a cross
        let f = |a: f32, side: f32, r: f32, y: f32| { let (s, c) = (a * TAU).sin_cos(); at(a, r, y) + v(c * side, 0.0, s * side) };
        let b = a + 1.0 / 16.0;
        gold.push(Lump::limb(f(b, 0.0, 13.0, 33.0), f(b, 0.0, 13.6, 39.0), 1.1, 0.5, GILT));
        for q in [-1.0f32, 1.0] {
            gold.extend(lumps(&[(f(b, 0.0, 13.0, 34.0), 0.7), (f(b, q * 1.6, 13.2, 36.6), 0.75), (f(b, q * 2.8, 13.4, 36.0), 0.6)], GILT));
        }
        pearls.push(Lump::egg(f(b, 0.0, 13.7, 39.8), v(0.8, 0.8, 0.8), CLAD_RED));
    }
    k.model(&gold, 0.3);
    k.model(&pearls, 0.0);
    k.ball(v(mid.x, 49.6, mid.z), v(2.7, 2.7, 2.7), GOLD);
    k.ring(fx, fz, 2.0, 2.8, 49, GLAZED_LAPIS);
    k.fill((cx, 52, cz), (cx, 57, cz), GOLD);
    k.fill((cx - 2, 55, cz), (cx + 2, 55, cz), GOLD);
    for (x, y) in [(cx - 2, 54), (cx - 2, 56), (cx + 2, 54), (cx + 2, 56), (cx - 1, 57), (cx + 1, 57)] {
        k.put(x, y, cz, st(GOLD, shape::POST));
    }
    // ---- six columns, and over them a gable with the arms of the place in it
    for x in [-15, -9, -3, 3, 9, 15] {
        for y in F + 1..=F + 12 {
            let foot = y == F + 1 || y == F + 12;
            for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                if foot || a == 0 || b == 0 {
                    k.put(cx + x + a, y, 14 + b, if y == F + 1 { trim } else if foot { CAPITAL_GOLD } else { COLUMN });
                }
            }
        }
    }
    let gy = F + 13;
    k.fill((cx - 18, gy, 13), (cx + 18, gy, vz), COFFER_WHITE);
    k.fill((cx - 18, gy, 12), (cx + 18, gy, 12), FRIEZE_GOLD);
    k.fill((cx - 18, gy + 1, 12), (cx + 18, gy + 1, vz), trim);
    for x in cx - 18..=cx + 18 {
        k.put(x, gy + 1, 11, st(DENTIL_WHITE, shape::SLAB_TOP));
    }
    for y in 0..12 {
        let half = 18 - y * 3 / 2;
        if half < 0 {
            break;
        }
        for a in -half..=half {
            let rake = i32::abs(a) > half - 2;
            for z in 12..cz - 6 {
                k.put(cx + a, gy + 2 + y, z, if rake { if z == 12 { trim } else { slate } } else if z < 14 { AIR } else { wall });
            }
        }
    }
    k.badge((cx, gy + 2, 13), 1, false);
    for q in [-1.0f32, 1.0] {
        // two who lean on the arms. They have no faces yet; there was some question whose they should be
        let g = |a: f32, y: f32| v(mid.x + q * a, gy as f32 + y, 13.6);
        let body = [Lump::limb(g(6.0, 4.6), g(8.6, 3.2), 1.1, 1.0, trim), Lump::limb(g(8.6, 3.2), g(12.6, 2.8), 0.9, 0.55, trim), Lump::limb(g(6.0, 5.4), g(4.8, 6.6), 0.5, 0.4, trim), Lump::egg(g(6.4, 6.8), v(0.95, 1.1, 0.9), trim)];
        k.model(&body, 0.5);
    }
    // ---- three doors under the columns, and the window over the middle one
    for (x, h) in [(cx - 6, 1), (cx, 1), (cx + 6, 1)] {
        for a in -h - 1..=h + 1 {
            for y in F + 1..=F + 5 {
                k.put(x + a, y, vz, if a.abs() > h || y == F + 5 { GILT } else if y > F + 2 { GLASS_AMBER } else { AIR });
            }
            if a.abs() <= h {
                k.door(x + a, F + 1, vz, N, DOOR_GILT);
            }
        }
    }
    for x in cx - 5..=cx + 5 {
        for z in vz - 3..vz {
            k.put(x, UP, z, if z == vz - 3 { FRIEZE_GOLD } else { trim });
        }
        k.put(x, UP + 1, vz - 3, st(BALUSTER, shape::PANE));
        if (x - cx).abs() == 5 {
            k.put(x, UP + 1, vz - 2, st(BALUSTER, shape::PANE));
            k.put(x, UP + 1, vz - 1, st(BALUSTER, shape::PANE));
            k.put(x, UP - 1, vz - 1, st(trim, shape::STAIR_TOP + S as u16));
        }
    }
    for x in v0 + 1..v1 {
        let a = (x - cx).abs();
        if a % 4 == 0 || a <= 1 {
            for y in UP + 1..=UP + 4 {
                k.put(x, y, vz, if a <= 1 && y == UP + 4 { FRIEZE_GOLD } else { GLASS_DRAPE });
            }
        }
    }
    k.door(cx, UP + 1, vz, N, DOOR_GILT);
    k.focus(cx, UP + 1, vz - 2, N);
    // ---- the chamber: whoever speaks stands with the door behind him; the rest go up in rings to the far wall
    let c0 = (fx, fz - 6.0);
    let ring = |x: i32, z: i32| (((x as f32 - c0.0).hypot(z as f32 - c0.1) - 4.6) / 2.2).floor() as i32;
    for z in cz - 5..=cz + 11 {
        for x in cx - 11..=cx + 11 {
            if (x as f32 - fx).hypot(z as f32 - fz) > r - 0.65 {
                continue;
            }
            let i = ring(x, z).clamp(0, 6);
            let bearing = (x as f32 - c0.0).atan2(z as f32 - c0.1);
            let aisle = bearing.abs() < 0.13 || (bearing.abs() - 0.72).abs() < 0.10;
            let m = if aisle { CARPET_RED } else { HERRING_DARK };
            for y in 0..i / 2 {
                k.put(x, F + 1 + y, z, m);
            }
            if i % 2 == 1 {
                k.put(x, F + 1 + i / 2, z, st(m, shape::SLAB));
            }
            if i == 0 {
                k.put(x, F, z, m);
            }
        }
    }
    let seat = match k.o.tier { 4 => p::GILT_CHAIR, 3 => p::CARVED_CHAIR, _ => p::CHAIR };
    for j in 0..6 {
        let q = 6.0 + j as f32 * 2.2;
        let n = (q * 2.6 / 1.25) as i32;
        for i in 0..=n {
            let b = (i as f32 / n as f32 - 0.5) * 2.6;
            let (x, z) = (mid.x + b.sin() * q, c0.1 + 0.5 + b.cos() * q);
            if (x - mid.x).hypot(z - mid.z) > 10.2 || b.abs() < 0.2 || (b.abs() - 0.72).abs() < 0.16 || z < fz - 4.0 {
                continue;
            }
            let up = ring(x.floor() as i32, z.floor() as i32).clamp(0, 6);
            k.prop(seat, x, F as f32 + 1.0 + up as f32 * 0.5, z, facing(mid.x - x, c0.1 + 0.5 - z));
        }
    }
    k.fill((cx - 2, F + 1, cz - 10), (cx + 2, F + 1, cz - 8), PANEL_DARK);
    k.fill((cx - 2, F + 1, cz - 11), (cx - 2, F + 1, cz - 11), st(PANEL_DARK, shape::STAIR + S as u16));
    k.fill((cx + 2, F + 1, cz - 11), (cx + 2, F + 1, cz - 11), st(PANEL_DARK, shape::STAIR + S as u16));
    k.prop(p::THRONE, mid.x, F as f32 + 2.0, cz as f32 - 9.4, 2.0);
    k.prop(p::DESK, mid.x, F as f32 + 2.0, cz as f32 - 7.6, 0.0);
    k.prop(p::HAND_BELL, mid.x + 0.4, F as f32 + 2.0 + 26.0 / 32.0, cz as f32 - 7.6, 0.0);
    for x in [cx - 3, cx, cx + 3] {
        k.bench(ST_DESK, x, F + 1, cz - 5, N);
    }
    k.place("council", (cx - 8, cz - 10, cx + 8, cz + 9), F + 1);
    // ---- a gallery round it for the public, on a level with the floor over the hall
    k.ring(fx, fz, 7.0, r - 1.0, UP, HERRING_DARK);
    k.ring(fx, fz, 7.0, 7.7, UP, GILT);
    for i in 0..56 {
        let (x, z) = spot(fx, fz, i as f32 / 56.0, 7.4);
        k.soft(x, UP + 1, z, st(WROUGHT, shape::PANE));
    }
    for i in 0..12 {
        let a = (i as f32 + 0.5) / 12.0;
        let (x, z) = spot(fx, fz, a, 7.4);
        k.put(x, UP - 1, z, st(LAMP_WARM, shape::SLAB_TOP));
        k.put(x, UP + 1, z, st(GILT, shape::POST));
        k.put(x, UP + 2, z, LAMP_WARM);
        if (3..9).contains(&i) {
            let (x, z) = out(mid.x, mid.z, a, 10.5);
            k.prop(seat, x, UP as f32 + 1.0, z, (a + 0.5) * 4.0);
        }
    }
    // the ways into it: from the hall, below and above, and on both floors out of the wings
    for q in [-1, 1] {
        for x in 7..=8 {
            // (upstairs the wall of it cuts the room in front into three)
            k.fill((cx + q * x, UP + 1, 20), (cx + q * x, UP + 3, 22), AIR);
            k.fill((cx + q * x, UP + 4, 20), (cx + q * x, UP + 4, 22), GILT);
            k.fill((cx + q * x, UP, 20), (cx + q * x, UP, 22), HERRING_DARK);
        }
    }
    for y in [F, UP] {
        for z in cz - 13..=cz - 9 {
            for x in cx - 2..=cx + 2 {
                let high = if y == F { 4 } else { 3 };
                if (x as f32 - fx).hypot(z as f32 - fz) > 10.6 {
                    k.fill((x, y + 1, z), (x, y + high, z), if (x - cx).abs() == 2 && !(z > cz - 11) { GILT } else { AIR });
                    k.put(x, y, z, if y == F { MARBLE } else { HERRING_DARK });
                }
            }
        }
        for q in [-1, 1] {
            let (a, b) = (cx + q * 11, cx + q * 14);
            for x in a.min(b)..=a.max(b) {
                for z in cz - 2..=cz + 2 {
                    let edge = (z - cz).abs() == 2;
                    for h in 0..=4 {
                        if (x - cx).abs() > 11 || !edge {
                            k.put(x, y + h, z, if h == 0 { HERRING_DARK } else if edge || h == 4 { wall } else { AIR });
                        }
                    }
                }
            }
            k.door(b, y + 1, cz, if q < 0 { W } else { E }, DOOR_WHITE);
            for h in 1..=3 {
                for z in [cz - 1, cz, cz + 1] {
                    if !(z == cz && h < 3) { k.put(b, y + h, z, wall) }
                }
                k.put(b + q, y + h, cz, if h < 3 { AIR } else { k.s.inner });
            }
        }
    }
    // a light over it all that has never been quite still
    let mut b: Vec<([i16; 3], State)> = (0..18i16).map(|y| ([0, y, 0], CHAIN)).collect();
    for a in -4..=4i16 {
        for c in -4..=4i16 {
            let q = (a as f32).hypot(c as f32);
            if (3.4..4.4).contains(&q) || (a == 0 || c == 0) && q < 4.0 {
                b.push(([a, 0, c], st(GILT, shape::SLAB)));
                if q > 3.4 && (a + c) % 2 == 0 {
                    b.push(([a, 1, c], st(LAMP_WARM, shape::POST)));
                }
            }
        }
    }
    k.mover(v(mid.x, 22.5, mid.z), Motion::Swing { axis: 2, far: 0.03, every: 8.0, late: 0.0 }, b);
    k.put(cx, 42, cz, LAMP_WARM);
    // ---- the hall and the room over it
    let left = (v0 + 1, vz + 1, cx - 9, cz - 9);
    k.bench(ST_GUARD, cx - 6, F + 1, vz + 2, N);
    k.prop(p::BENCH, cx as f32 + 6.5, F as f32 + 1.0, vz as f32 + 3.6, 0.0);
    k.prop(p::STATUE, cx as f32 - 2.6, F as f32 + 1.0, vz as f32 + 3.4, 0.0);
    k.prop(p::STATUE, cx as f32 + 3.6, F as f32 + 1.0, vz as f32 + 3.4, 0.0);
    k.prop(p::COAT_RACK, left.0 as f32 + 0.8, F as f32 + 1.0, left.1 as f32 + 0.8, 0.0);
    k.prop(p::BENCH, left.0 as f32 + 0.6, F as f32 + 1.0, left.1 as f32 + 3.0, 1.0);
    for x in [cx - 9, cx - 3, cx + 3, cx + 9] {
        k.put(x, UP - 1, vz + 2, st(LAMP_WARM, shape::CEIL));
        k.put(x, UP + 6, vz + 2, st(LAMP_WARM, shape::CEIL));
    }
    k.place("lobby", (v0 + 1, vz + 1, v1 - 1, vz + 4), F + 1);
    for q in [-1.0f32, 1.0] {
        k.prop(p::SOFA, mid.x + q * 5.4, UP as f32 + 1.0, vz as f32 + 3.4, 0.0);
        k.prop(p::SOFA, mid.x + q * 10.6, UP as f32 + 1.0, vz as f32 + 1.7, 2.0);
        k.prop(p::LOW_TABLE, mid.x + q * 10.6, UP as f32 + 1.0, vz as f32 + 3.2, 0.0);
    }
    k.place("lounge", (v0 + 1, vz + 1, v1 - 1, vz + 4), UP + 1);
    // ---- the cellar, and what stands in it
    let deep = -9;
    k.fill((cx - 13, deep - 1, cz - 13), (cx + 15, -1, cz + 13), RUSTIC_DARK);
    for y in deep + 1..F {
        k.disc(fx, fz, 10.0, y, AIR);
    }
    k.disc(fx, fz, 10.4, deep, BLACK_MARBLE);
    k.ring(fx, fz, 7.0, 7.8, deep, GILT);
    let head = v(mid.x, -3.4, mid.z);
    let stone = MARBLE;
    k.model(&[Lump::egg(head, v(4.6, 5.6, 5.2), stone), Lump::egg(head + v(0.0, -2.6, -1.8), v(3.2, 3.4, 3.4), stone), Lump::limb(head + v(0.0, 0.6, -4.7), head + v(0.0, -1.8, -5.6), 0.5, 0.95, stone), Lump::limb(head + v(0.0, -3.4, 0.6), v(mid.x, deep as f32 + 0.6, mid.z + 0.6), 2.4, 3.0, stone)], 0.9);
    k.ring(fx, fz, 4.8, 6.0, -2, st(BRASS, shape::SLAB));
    for i in 0..10 {
        let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 10.0, 9.2);
        k.fill((x, deep + 1, z), (x, F - 1, z), if i % 2 == 0 { COLUMN } else { AIR });
        if i % 2 == 1 {
            k.put(x, F - 1, z, st(LANTERN, 1));
        }
    }
    k.prop(p::STOOL, mid.x - 3.0, deep as f32 + 1.0, mid.z - 7.6, 2.0);
    k.prop(p::LEDGER, mid.x - 1.8, deep as f32 + 1.0, mid.z - 7.8, 0.0);
    k.place("crypt", (cx - 6, cz - 9, cx + 6, cz - 6), deep + 1);
    let (tx, tz) = (cx + 11, vz + 3);
    for y in deep..=F {
        k.disc(tx as f32, tz as f32, 1.9, y, if y == deep { BLACK_MARBLE } else { AIR });
    }
    k.snail((tx as f32, tz as f32), (0.8, 1.9), (deep, F), 0.75, 4.6, trim, AIR);
    k.fill((tx, deep + 1, tz), (tx, F + 2, tz), st(trim, shape::POST));
    k.fill((tx, deep + 1, tz + 2), (tx, deep + 3, cz - 4), AIR);
    k.fill((cx + 8, deep + 1, cz - 4), (tx, deep + 3, cz - 4), AIR);
    k.verge((tx - 3, tz - 3, tx + 3, tz + 3), F + 1, WROUGHT);
    k.put(tx, deep + 3, tz + 3, st(LANTERN, 1));
    k.sign(cx, gy, 11, N);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 18, F, 12], [cx + 19, gy + 2, cz], 0.0, trim, trim, false);
    k.far([cx - 18, gy + 2, 12], [cx + 19, gy + 13, cz - 6], 0.9, trim, slate, false);
    k.far([cx - 13, F, cz - 13], [cx + 14, 34, cz + 14], 0.0, wall, GOLD, true);
    k.far([cx - 13, 34, cz - 13], [cx + 14, 47, cz + 14], 0.45, velvet, GOLD, false);
    k.far([cx - 2, 47, cz - 2], [cx + 3, 57, cz + 3], 0.7, GOLD, GOLD, false);
}
