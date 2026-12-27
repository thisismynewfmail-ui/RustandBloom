//! What only Kurogane builds: an alley one stove wide, a tower with a light for each of its dead, shops for
//! new hands, a shrine that ended up on a roof, a city block that never stopped, a pyramid full of offices.

use super::kit::{v, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::p;

own! {
    super::metro::END, KURO;
    LANTERN_ALLEY "lantern alley" Table (19, 19) (24, 29) (2, 2) (0, 3) "one:noodle", "waiter*2", "", STREETFOOD (40, 130) Inner alley;
    LIGHT_TOWER "tower of lights" Faith (17, 17) (18, 18) (10, 10) (1, 4) "one:crypt", "gravedigger,priest", "", GRAVEYARD (70, 400) Middle columbarium;
    BODY_SHOP "body shop" Civic (17, 17) (18, 20) (3, 3) (1, 4) "one:reception", "medic,nurse", "", CLINIC (60, 240) Inner body_shop;
    BALL_PARLOUR "ball parlour" Play (20, 20) (19, 21) (2, 2) (0, 3) "one:casino", "dealer,guard,attendant", "", CASINO (56, 220) Inner parlour;
    ROOF_SHRINE "shrine on the roof" Faith (18, 18) (19, 19) (5, 5) (0, 3) "one:shrine", "priest", "", SHRINE (30, 260) Inner roof_shrine;
    PLUG_TOWER "plug-in flats" Home (19, 19) (20, 20) (9, 9) (0, 3) "one:pod", "caretaker", "", CAPSULE (90, 200) Middle plug_in;
    MEMORY_TEMPLE "memory temple" Craft (26, 26) (34, 34) (1, 1) (2, 4) "one:lab", "engineer*3,guard", "", LABORATORY (110, 500) Middle memory;
    SINGING_BOXES "singing boxes" Play (17, 17) (18, 18) (3, 3) (1, 4) "one:lounge", "attendant,minstrel", "", MUSIC_HALL (70, 260) Inner singing;
    RAIL_MARKET "market under the rails" Shop (44, 44) (16, 16) (1, 1) (0, 3) "one:market", "seller*3", "", MARKET_HALL (80, 420) Middle under_rail;
    EYE_TOWER "eye tower" Civic (17, 17) (18, 18) (5, 5) (1, 4) "one:police", "guard*4,captain", "", WATCH_HOUSE (90, 500) Inner eye;
    EEL_HOUSE "eel house" Table (17, 17) (18, 20) (2, 2) (1, 4) "one:restaurant", "waiter*2", "", RESTAURANT (60, 240) Inner eel;
    SIGNAL_TOWER "hoarding tower" Works (13, 13) (13, 13) (1, 1) (0, 4) "one:signal", "", "", MONUMENT (110, 600) Inner hoarding;
    SUNKEN_GARDEN "sunken garden" Play (25, 25) (25, 25) (1, 1) (1, 4) "one:park", "gardener", "", PARK (90, 500) Middle sunken;
    PARTS_EXCHANGE "parts exchange" Shop (13, 13) (18, 18) (2, 2) (0, 2) "one:pawn", "guard", "", PAWN (80, 420) Outer parts;
    THE_STACK "the Stack" Mega (66, 66) (66, 66) (14, 14) (1, 3) "one:lobby", "caretaker*4,cook*4,seller*4,guard*2", "", CAPSULE (0, 1) Crown stack;
    BLACK_PYRAMID "the Black Pyramid" Mega (72, 72) (74, 74) (12, 12) (4, 4) "one:lobby", "ruler,guard*8,clerk*8,engineer*4", "", MEGA_SPIRE (0, 1) Crown pyramid;
}

const GLYPHS: [Id; 9] = [GLYPH_PINK, GLYPH_CYAN, GLYPH_AMBER, GLYPH_RED, GLYPH_GREEN, GLYPH_PAPER, GLYPH_PINK2, GLYPH_CYAN2, GLYPH_AMBER2];
const ADS: [Id; 6] = [AD_BOWL, AD_EYE, AD_CAN, AD_CARP, AD_LOTUS, AD_CROSS];
const TUBES: [Id; 6] = [NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_VIOLET, NEON_BAR_AMBER, NEON_BAR_GREEN, NEON_BAR_WHITE];
const GRIME: [Id; 6] = [CONCRETE_DARK, CORRUGATED, CORRUGATED_RUST, CLAD_BLACK, GREEBLE_DARK, SIDING_PEELING];

/// A board sticking out over the street with a different trade on every square of it.
fn blade(k: &mut Work, x: i32, z: i32, y0: i32, y1: i32) {
    let mut j = k.r.below(9);
    for y in y0..=y1 {
        if (y - y0) % 3 != 2 {
            k.soft(x, y, z, GLYPHS[j % 9]);
        } else {
            j += 4;
        }
    }
}

fn alley(k: &mut Work) {
    k.sheet(20, 4);
    let (cx, d) = (k.w / 2, k.d);
    k.floor((cx - 7, 0, cx + 7, d - 1), 0, |x, z| if (x - cx).abs() <= 2 { if (x + z) % 5 == 0 { PAVER_DARK } else { TILE_SLATE } } else { CONCRETE_DARK });
    let n = (d - 2) / 5;
    for i in 0..n {
        let z0 = 2 + i * 5;
        for s in [-1i32, 1] {
            let at = |q: i32| cx + s * q;
            let (inward, outward) = if s > 0 { (W, E) } else { (E, W) };
            let up = k.r.int(0, 2);
            let m = k.pick(&GRIME);
            let m2 = k.pick(&GRIME);
            let top = 9 + up;
            // the box: a kitchen one can touch both sides of, and a bed over it
            let (a, b) = (at(3).min(at(7)), at(3).max(at(7)));
            for y in 1..=top {
                for z in z0 - 1..=z0 + 3 {
                    for x in a..=b {
                        let edge = x == at(7) || z == z0 - 1 || z == z0 + 3 || x == at(3) && y > 4;
                        k.put(x, y, z, if edge { if y <= 4 { m } else { m2 } } else { AIR });
                    }
                }
            }
            for z in z0..=z0 + 2 {
                for q in 4..=6 {
                    k.put(at(q), 5, z, OAK);
                    k.put(at(q), 0, z, TILE_CHECK);
                }
                k.put(at(7), 7, z, if z == z0 + 1 { GLASS_AMBER } else { m2 });
                k.put(at(3), 7, z, if z == z0 + 1 { GLASS_AMBER } else { m2 });
            }
            for x in a..=b {
                for z in z0 - 1..=z0 + 3 {
                    k.put(x, top + 1, z, st(CORRUGATED_RUST, if (x + z) % 4 == 0 { shape::SLAB } else { shape::CARPET }));
                }
            }
            // counter to the alley, stove behind, stools in front, and the way in at the end
            k.bench(ST_COUNTER, at(3), 1, z0, outward);
            k.put(at(3), 1, z0 + 1, st(DARK_OAK, shape::SLAB_TOP));
            k.bench(ST_STOVE, at(6), 1, z0, inward);
            k.prop(p::FRIDGE, at(6) as f32 + 0.5, 1.0, z0 as f32 + 1.5, if s > 0 { 3.0 } else { 1.0 });
            for z in [z0, z0 + 1] {
                k.prop(p::STOOL, at(2) as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
                let cloth = k.pick(&[AWNING_INDIGO, AWNING_RED, AWNING_OCHRE]);
                k.put(at(3), 4, z, cloth);
            }
            k.put(at(3), 4, z0 + 2, CLAD_BLACK);
            for (q, t) in [(0.3, p::NOODLES), (1.2, p::TEACUP)] {
                k.prop(t, at(3) as f32 + 0.5, 2.0, z0 as f32 + q + 0.3, 0.0);
            }
            k.ladder(at(6), z0 + 2, 1, 6, outward);
            k.room("garret", (at(4).min(at(6)), z0, at(4).max(at(6)), z0 + 2), 6, top);
            k.place("noodle", (at(4).min(at(6)), z0, at(4).max(at(6)), z0 + 2), 1);
            // over the alley: boards, lamps, whatever hums
            let t = k.r.below(9);
            for z in z0..=z0 + 1 {
                k.put(at(2), 5, z, st(GLYPHS[t], 0));
                k.put(at(2), 6, z, GLYPHS[(t + 4) % 9]);
            }
            k.put(at(2), 3, z0 + 3, st(PAPER_LANTERN, 1));
            if k.r.chance(0.6) {
                k.put(at(2), 8, z0 + 1, st(AC_UNIT, shape::PANEL + outward as u16));
            }
        }
        // wires, and lanterns on the wires
        let z = z0 as f32 + 1.5;
        k.garland(v(cx as f32 - 2.0, 8.5, z), v(cx as f32 + 3.0, 8.5, z + 0.4), 1.0, STEEL_DARK, 2, st(PAPER_LANTERN, 1));
    }
    // the outside of it is all pipes, with a tank or two on top
    for s in [-1i32, 1] {
        let x = cx + s * 8;
        let dir = if s > 0 { W } else { E } as u16;
        for i in 0..n {
            let z = 2 + i * 5;
            let what = [PIPES, CABLES, VENT, AC_UNIT, ROLLER_TAGGED][k.r.below(5)];
            for y in 1..=8 {
                k.put(x, y, z + 1, st(if y % 4 == 3 { STEEL_DARK } else { what }, shape::PANEL + dir));
            }
            if k.r.chance(0.5) {
                k.put(x, 3, z + 2, st(AC_UNIT, shape::PANEL + dir));
            }
            if k.r.chance(0.4) {
                let (tx, y) = (cx + s * 5, 12);
                k.turned(tx as f32, y, z as f32 + 1.0, 3, GREEBLE_RUST, |_| 1.4);
            }
        }
    }
    // the gate one goes in by
    for x in [cx - 3, cx + 3] {
        k.post(x, 1, 1, 6, st(RED_LACQUER, shape::POST));
    }
    for x in cx - 5..=cx + 5 {
        k.put(x, 7, 1, GLYPHS[(x - cx + 5) as usize % 3]);
        k.put(x, 8, 1, st(ROOF_BLACK, if (x - cx).abs() == 5 { shape::CUBE } else { shape::SLAB }));
        k.put(x, 7, 0, st(NEON_BAR_AMBER, shape::PLATE + S as u16));
    }
    let end = 2 + n * 5;
    if end < d {
        // a vending machine at the blind end, as there always is
        k.walls((cx - 3, end, cx + 3, end), 1, 5, ROLLER_TAGGED);
        k.prop(p::VENDING, cx as f32 + 0.5, 1.0, end as f32 - 0.5, 0.0);
    }
    k.entry(cx, 0);
}

fn columbarium(k: &mut Work) {
    k.sheet(66, 4);
    let (cx, cz) = (k.w / 2, 9);
    let (x0, z0, x1, z1) = (cx - 6, cz - 6, cx + 6, cz + 6);
    let lights = [LED_ROSE, LED_BLUE, LED_WHITE, GLASS_AMBER];
    let tint = k.r.below(3);
    k.footing((x0, z0, x1, z1), 0, BLACK_MARBLE);
    for f in 0..10 {
        let y = f * 5;
        k.floor((x0, z0, x1, z1), y, |x, z| if (x + z) % 2 == 0 { BLACK_MARBLE } else { TILE_SLATE });
        for h in 1..=4 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let edge = x == x0 || x == x1 || z == z0 || z == z1;
                    let post = (x == x0 || x == x1) && (z == z0 || z == z1);
                    // a drawer to each of them; lit, while anybody still pays
                    let lit = k.r.chance(0.42);
                    let s = if !edge { AIR } else if post { CLAD_BLACK } else if lit { lights[if k.r.chance(0.8) { tint } else { 3 }] } else { GREEBLE_DARK };
                    k.put(x, y + h, z, s);
                }
            }
        }
    }
    k.floor((x0, z0, x1, z1), 50, |_, _| BLACK_MARBLE);
    // the shaft down the middle, railed on every floor, and the stair going round against the walls
    for f in 1..=10 {
        for z in cz - 1..=cz + 1 {
            for x in cx - 1..=cx + 1 {
                k.put(x, f * 5, z, AIR);
            }
        }
        if f < 10 {
            for (a, b) in [(-2, -2), (-1, -2), (0, -2), (1, -2), (2, -2), (-2, 2), (-1, 2), (0, 2), (1, 2), (2, 2), (-2, -1), (-2, 0), (-2, 1), (2, -1), (2, 0), (2, 1)] {
                k.put(cx + a, f * 5 + 1, cz + b, st(BARS, shape::PANE));
            }
        }
    }
    for f in 0..9 {
        let (x, z, dir) = if f % 2 == 0 { (x1 - 1, z0 + 3, S) } else { (x0 + 1, z1 - 3, N) };
        k.flight((x, f * 5 + 1, z), dir, 5, 1, CLAD_BLACK, KEEP);
    }
    // the ground floor is open to whoever comes, day or night
    for x in cx - 1..=cx + 1 {
        for y in 1..=3 {
            k.put(x, y, z0, AIR);
            k.put(x, y, z0 - 1, AIR);
        }
        k.put(x, 4, z0, LED_WHITE);
    }
    k.floor((cx - 2, 0, cx + 2, z0 - 1), 0, |_, _| BLACK_MARBLE);
    k.bench(ST_ALTAR, cx, 1, z1 - 1, N);
    for q in [-1.0, 1.0] {
        k.prop(p::CANDLES, cx as f32 + 0.5 + q * 1.4, 1.0, z1 as f32 - 0.4, 0.0);
        k.prop(p::CUSHION, cx as f32 + 0.5 + q, 1.0, z1 as f32 - 2.4, 0.0);
        k.prop(p::VASE, cx as f32 + 0.5 + q * 2.4, 1.0, z1 as f32 - 0.4, 0.0);
    }
    k.prop(p::COFFIN, cx as f32 - 3.5, 1.0, cz as f32 + 2.5, 1.0);
    k.place("crypt", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    // an urn going up to its place
    let urn = vec![([0, 0, 0], st(STEEL_DARK, shape::SLAB)), ([0, 1, 0], st(GILT, shape::POST)), ([0, 2, 0], st(LED_WHITE, shape::SLAB))];
    k.mover(v(cx as f32 + 0.5, 1.5, cz as f32 + 0.5), Motion::Slide { axis: 1, far: 44.0, every: 70.0, rest: 0.08, late: 0.0 }, urn);
    // fins at the corners, and above the roof the lamp that is left on for those nobody claimed
    for (x, z) in [(x0 - 1, z0 - 1), (x1 + 1, z0 - 1), (x0 - 1, z1 + 1), (x1 + 1, z1 + 1)] {
        k.post(x, z, 0, 56, st(CLAD_BLACK, shape::CUBE));
        k.put(x, 57, z, st(LED_ROSE, shape::POST));
    }
    for (a, b) in [((x0 - 1, z0 - 1), (x1 + 1, z0 - 1)), ((x1 + 1, z0 - 1), (x1 + 1, z1 + 1)), ((x1 + 1, z1 + 1), (x0 - 1, z1 + 1)), ((x0 - 1, z1 + 1), (x0 - 1, z0 - 1))] {
        k.strut((a.0, 56, a.1), (b.0, 56, b.1), st(STEEL_DARK, shape::CUBE));
    }
    let mut cube = vec![];
    for y in -2..=2i16 {
        for z in -2..=2i16 {
            for x in -2..=2i16 {
                let on = (x.abs() == 2) as u8 + (y.abs() == 2) as u8 + (z.abs() == 2) as u8;
                if on >= 2 { cube.push(([x, y, z], STEEL_DARK)) } else if on == 1 { cube.push(([x, y, z], [LED_ROSE, LED_BLUE, LED_WHITE][tint])) }
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, 54.5, cz as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.02 }, cube);
    k.entry(cx, 0);
    k.storeys = 10;
    k.far([x0, 0, z0], [x1 + 1, 50, z1 + 1], 0.0, GREEBLE_DARK, BLACK_MARBLE, true);
}

fn body_shop(k: &mut Work) {
    let d = k.d;
    k.sheet(34, 4);
    k.family(3);
    (k.s.wall, k.s.trim) = (CLAD_WHITE, NEON_BAR_CYAN);
    let cx = k.w / 2;
    let ys = vec![0, 5, 10, 14];
    k.house(vec![Wing::new(2, 3, k.w - 3, d - 3, 3, Roof::Flat)], ys, Front::Shop, "split:reception/5,lab/4", "split:surgery/6,ward/5");
    // the hand over the door: they fit those, and most other things
    let palm = v(cx as f32 + 0.5, 11.5, 1.0);
    k.carve(palm - v(3.0, 3.0, 1.0), palm + v(3.0, 3.0, 1.0), |q| (q.x - palm.x).abs() < 2.6 && (q.y - palm.y).abs() < 2.6 && (q.z - palm.z).abs() < 1.1, |q| if (q.x - palm.x).abs() < 0.6 && (q.y - palm.y).abs() < 0.6 { NEON_BAR_CYAN } else { GREEBLE_LIGHT });
    for (i, long) in [3.0f32, 4.0, 4.4, 3.8].into_iter().enumerate() {
        // fingers that never quite stop
        let mut b = vec![];
        for y in 0..long as i16 + 1 {
            b.push(([0, y, 0], if y == 2 { st(COPPER, shape::POST) } else { st(GREEBLE_LIGHT, 0) }));
        }
        b.push(([0, long as i16 + 1, 0], st(LED_BLUE, shape::SLAB)));
        k.mover(v(cx as f32 - 1.5 + i as f32 * 1.35, 14.5, 1.0), Motion::Swing { axis: 0, far: 0.22, every: 5.0 + i as f32 * 0.7, late: i as f32 * 0.21 }, b);
    }
    k.mover(v(cx as f32 + 3.5, 11.5, 1.0), Motion::Swing { axis: 2, far: 0.3, every: 6.0, late: 0.4 }, vec![([0, 0, 0], GREEBLE_LIGHT), ([1, 1, 0], GREEBLE_LIGHT), ([2, 2, 0], GREEBLE_LIGHT)]);
    // where it is done, behind glass, so that people can see how little it hurts
    for x in 4..=k.w - 5 {
        for y in 7..=9 {
            if (x - cx).abs() > 3 {
                k.put(x, y, 3, GLASS_BLUE);
            }
        }
    }
    for x in [cx - 3, cx + 3] {
        k.c.mark(MarkKind::Machine(3), x, 9, 7, S);
    }
    k.prop(p::LIMB_CRATE, 4.0, 1.0, d as f32 - 4.5, 0.0);
    k.prop(p::SPECIMEN, 5.6, 1.0, d as f32 - 4.5, 0.0);
    for x in [3, k.w - 4] {
        blade(k, x, 2, 5, 12);
    }
}

fn parlour(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    k.sheet(36, 4);
    k.family(0);
    (k.s.wall, k.s.upper) = (CLAD_BLACK, CLAD_BLACK);
    k.house_with(vec![Wing::new(2, 4, w - 3, d - 3, 2, Roof::Flat)], vec![0, 6, 12], Front::Grand, "one:casino", "split:casino/7,office/3", |s| s.sealed = true);
    // the sun comes up over the door, all night
    let mid = v(cx as f32 + 0.5, 6.0, 3.0);
    for y in 6..=18 {
        for x in 1..w - 1 {
            let (dx, dy) = (x as f32 + 0.5 - mid.x, y as f32 + 0.5 - mid.y);
            let q = dx.hypot(dy);
            if q > 11.8 || y < 6 {
                continue;
            }
            let ray = ((dy.atan2(dx) / std::f32::consts::PI * 11.0) as i32).rem_euclid(3);
            let s = if q < 3.0 { NEON_YELLOW } else if q > 11.0 { NEON_BAR_WHITE } else { [LED_ROSE, NEON_BAR_AMBER, CLAD_RED][ray as usize] };
            k.put(x, y, 3, s);
        }
    }
    for x in 2..w - 2 {
        k.put(x, 5, 2, st(GLYPHS[(x / 3) as usize % 9], 0));
        k.put(x, 4, 2, st(NEON_BAR_PINK, shape::SLAB_TOP));
        k.put(x, 5, 3, CLAD_BLACK);
    }
    // the great ball in the machine on the roof, going round and round
    let hub = v(cx as f32 + 0.5, 20.5, 5.5);
    let mut b = vec![];
    for a in -7..=7i16 {
        for c in -7..=7i16 {
            let q = (a as f32).hypot(c as f32);
            let t = ((c as f32).atan2(a as f32) / std::f32::consts::TAU * 16.0).rem_euclid(2.0) < 1.0;
            if (5.6..7.4).contains(&q) {
                b.push(([a, c, 0], if t { NEON_BAR_AMBER } else { NEON_BAR_PINK }));
            } else if q < 1.6 {
                b.push(([a, c, 0], NEON_YELLOW));
            } else if q < 5.6 && (a == 0 || c == 0 || a.abs() == c.abs()) {
                b.push(([a, c, 0], st(STEEL, 0)));
            }
        }
    }
    k.mover(hub, Motion::Spin { axis: 2, rate: -0.05 }, b);
    for x in [cx - 1, cx + 1] {
        k.strut((x + (x - cx) * 5, 13, 7), (x, 20, 7), STEEL_DARK);
    }
    k.fill((cx - 1, 20, 6), (cx + 1, 21, 7), STEEL_DARK);
}

fn roof_shrine(k: &mut Work) {
    k.sheet(44, 4);
    let (w, d) = (k.w, k.d);
    let (x0, x1, z0, z1) = (2, w - 6, 3, d - 3);
    k.family(if k.o.tier < 2 { 4 } else { 0 });
    let ys = vec![0, 5, 9, 13, 17, 21];
    k.house(vec![Wing::new(x0, z0, x1, z1, 5, Roof::None)], ys, Front::Shop, "split:noodle/5,store/3", "hall:hall;flat");
    // up the side of it in iron, past everybody's windows
    k.floor((x1 + 1, 0, w - 1, z1), 0, |_, _| CONCRETE_DARK);
    let top = 21;
    k.floor((x0, z0, x1, z1), top, |x, z| if (x * 5 + z * 3) % 7 == 0 { GRAVEL } else { MOSS });
    k.switchback((x1 + 1, z0 + 5), N, 3, 0, top, TREAD_PLATE, BARS);
    // (it arrives heading for the street, a step from the parapet)
    k.rail((x0, z0, x1, z1), top + 1, st(RED_LACQUER, shape::FENCE));
    for z in z0..=z0 + 6 {
        k.put(x1, top + 1, z, AIR);
        k.put(x1, top + 2, z, AIR);
    }
    let (cx, sz) = ((x0 + x1) / 2, z1 - 4);
    // the shrine itself was here first; the building is what was put under it
    k.fill((cx - 2, top + 1, sz - 1), (cx + 2, top + 1, sz + 2), st(DARK_OAK, 0));
    k.floor((cx - 2, sz - 2, cx + 2, sz - 2), top + 1, |_, _| st(DARK_OAK, shape::STAIR + S as u16));
    for (x, z) in [(cx - 2, sz - 1), (cx + 2, sz - 1), (cx - 2, sz + 2), (cx + 2, sz + 2)] {
        k.post(x, z, top + 2, top + 5, RED_LACQUER);
    }
    for x in cx - 1..=cx + 1 {
        for y in top + 2..=top + 5 {
            k.put(x, y, sz + 2, SCREEN_CRANE);
        }
    }
    for z in sz..=sz + 1 {
        for y in top + 2..=top + 5 {
            k.put(cx - 2, y, z, KUMIKO);
            k.put(cx + 2, y, z, KUMIKO);
        }
    }
    k.roof((cx - 2, sz - 1, cx + 2, sz + 2), top + 5, Roof::Swept, ROOF_TEAL, 2);
    k.bench(ST_ALTAR, cx, top + 2, sz + 1, N);
    k.place("shrine", (cx - 1, sz, cx + 1, sz + 1), top + 2);
    k.hang(cx, top + 5, sz - 1, 1, st(PAPER_LANTERN, 1));
    // a gate, stone lamps, a tree that has seen the street change
    for x in [cx - 2, cx + 2] {
        k.post(x, z0 + 2, top + 1, top + 4, RED_LACQUER);
        k.put(x, top + 1, z0 + 4, st(STONE_BRICK, shape::WALL));
        k.put(x, top + 2, z0 + 4, PAPER_LANTERN);
    }
    for x in cx - 3..=cx + 3 {
        k.put(x, top + 5, z0 + 2, RED_LACQUER);
        k.put(x, top + 6, z0 + 2, st(ROOF_BLACK, shape::SLAB));
    }
    k.tree(Tree::Cherry, x0 + 2, top + 1, z1 - 2);
    k.garland(v(x0 as f32 + 1.0, top as f32 + 5.0, z0 as f32 + 1.0), v(cx as f32 - 1.0, top as f32 + 6.0, sz as f32 - 2.0), 1.2, ROPE_BALE, 3, st(PAPER_LANTERN, 1));
}

fn plug_in(k: &mut Work) {
    k.sheet(58, 4);
    let (cx, cz) = (k.w / 2, k.d / 2);
    let floors = 9;
    let coat = [CLAD_WHITE, GREEBLE_LIGHT, CLAD_RED, CLAD_BLACK, SIDING_YELLOW, SIDING_TEAL];
    k.disc(cx as f32, cz as f32, 8.0, 0, CONCRETE_DARK);
    let top = floors * 4 + 1;
    for f in 0..=floors {
        // a walkway round the stair on every level
        let y = f * 4;
        if f > 0 {
            for z in cz - 3..=cz + 3 {
                for x in cx - 3..=cx + 3 {
                    if (x - cx).abs().max((z - cz).abs()) == 3 {
                        k.put(x, y, z, GRATE);
                    }
                }
            }
        }
        if f == floors {
            break;
        }
        for dir in 0..4usize {
            let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
            if f == 0 && dir == N {
                continue; // the way in
            }
            let gone = f > 0 && k.r.chance(0.12);
            let off = k.r.int(-1, 1);
            let m = if k.r.chance(0.5) { k.s.upper } else { k.pick(&coat) };
            let cell = |a: i32, b: i32| (cx + dx * a + sx * (b + off), cz + dz * a + sz * (b + off));
            if gone {
                // somebody took theirs with them
                for b in [-2, 2] {
                    let (x, z) = cell(4, b);
                    k.put(x, y + 1, z, st(CABLES, shape::THIN));
                    k.put(x, y, z, st(STEEL_DARK, 0));
                }
                continue;
            }
            let deep = 8;
            for a in 4..=deep {
                for b in -2..=2 {
                    let (x, z) = cell(a, b);
                    for h in 0..=4 {
                        let edge = a == 4 || a == deep || b.abs() == 2 || h == 0 || h == 4;
                        let corner = (a == 4 || a == deep) as u8 + (b.abs() == 2) as u8 + (h == 0 || h == 4) as u8 >= 2;
                        let s = if !edge { AIR } else if corner { STEEL_DARK } else if a == deep && b == 0 && h == 2 { GLASS_AMBER } else { m };
                        // (the ceiling of one is not the floor of the next: there is a gap for the pipes)
                        k.put(x, y + h, z, if h == 4 { st(m, shape::SLAB) } else { s });
                    }
                }
            }
            for (a, b) in [(4, 0)] {
                let (x, z) = cell(a, b);
                k.door(x, y + 1, z, (dir + 2) % 4, DOOR_STEEL);
            }
            let ((ax, az), (bx, bz)) = (cell(5, -1), cell(7, 1));
            k.room("pod", (ax.min(bx), az.min(bz), ax.max(bx), az.max(bz)), y + 1, y + 4);
            if k.r.chance(0.5) {
                let (x, z) = cell(deep + 1, 1);
                k.put(x, y + 2, z, st(AC_UNIT, shape::PANEL + (dir as u16 + 2) % 4));
            }
            if k.r.chance(0.3) {
                let g = GLYPHS[k.r.below(9)];
                let (x, z) = cell(deep + 1, -2);
                k.put(x, y + 1, z, g);
                k.put(x, y + 2, z, g);
            }
        }
    }
    // the stair everything is plugged into
    k.winding((cx, cz), 1, 0, top + 2, TREAD_PLATE, GREEBLE_DARK);
    for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        k.post(cx + a, cz + b, 0, top + 4, STEEL_DARK);
    }
    // the crane that put them there, and could take them out again
    k.fill((cx - 1, top + 3, cz - 1), (cx + 1, top + 5, cz + 1), GREEBLE_DARK);
    k.c.mark(MarkKind::Machine(7), cx, top + 6, cz, N);
    k.floor((cx - 1, 0, cx + 1, cz - 4), 0, |_, _| PAVER_DARK);
    for x in [cx - 2, cx + 2] {
        k.post(x, cz - 4, 1, 4, st(STEEL_DARK, shape::POST));
    }
    k.floor((cx - 3, cz - 5, cx + 3, cz - 3), 5, |_, _| st(STEEL_DARK, shape::SLAB));
    k.prop(p::MAILBOX, cx as f32 + 3.5, 1.0, cz as f32 - 4.5, 0.0);
    k.entry(cx, 0);
    k.storeys = floors;
}

fn memory(k: &mut Work) {
    k.sheet(34, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (x0, x1, z0, z1) = (3, w - 4, 14, d - 3);
    // black water either side of the way in, so that nobody arrives in a hurry
    k.floor((1, 0, w - 2, d - 1), 0, |_, _| BLACK_MARBLE);
    k.pool((3, 3, cx - 4, 11), 0, 2, BLACK_MARBLE);
    k.pool((cx + 4, 3, w - 4, 11), 0, 2, BLACK_MARBLE);
    for (i, z) in [2, 6, 10].into_iter().enumerate() {
        let h = 7 - i as i32 / 2;
        for x in [cx - 3, cx + 3] {
            k.post(x, z, 1, h, CLAD_BLACK);
            k.put(x, 1, z, st(LED_WHITE, 0));
        }
        for x in cx - 5..=cx + 5 {
            k.put(x, h + 1, z, if (x - cx).abs() == 5 { st(LED_WHITE, 0) } else { CLAD_BLACK });
            if (x - cx).abs() < 3 {
                k.put(x, h - 1, z, st(NEON_BAR_WHITE, shape::BEAM_X));
            }
        }
    }
    // the hall: a skin of ribs, and behind it everything anybody ever said into a telephone
    for z in z0..=z1 {
        for x in x0..=x1 {
            let edge = x == x0 || x == x1 || z == z0 || z == z1;
            for y in 1..=11 {
                let rib = (x + z) % 2 == 0;
                k.put(x, y, z, if !edge { AIR } else if y == 9 { LED_WHITE } else if rib { CONCRETE_RIB } else { CLAD_BLACK });
            }
            k.put(x, 0, z, if (x - cx).abs() <= 1 { TILE_WHITE } else { TREAD_PLATE });
            if !edge {
                k.put(x, 12, z, CLAD_BLACK);
            }
        }
    }
    k.roof((x0, z0, x1, z1), 12, Roof::Swept, ROOF_BLACK, 3);
    for q in [-1i32, 1] {
        for i in 0..3 {
            // the tablets: two rows of them, humming
            let (x, z) = (cx + q * 5, z0 + 4 + i * 4);
            for y in 1..=7 {
                for a in 0..2 {
                    for b in 0..2 {
                        k.put(x + q * a, y, z + b, if y % 2 == 0 && a == 0 { LED_BLUE } else { GREEBLE_DARK });
                    }
                }
            }
            for a in 0..2 {
                for b in 0..2 {
                    k.put(x + q * a, 8, z + b, st(CABLES, shape::THIN));
                    for y in 9..=11 {
                        k.put(x + q * a, y, z + b, st(CABLES, shape::THIN));
                    }
                }
            }
        }
    }
    for (i, b) in [ST_TERMINAL, ST_LAB, ST_TERMINAL].into_iter().enumerate() {
        k.bench(b, cx - 3 + i as i32 * 3, 1, z1 - 1, N);
        k.prop(p::STOOL, (cx - 3 + i as i32 * 3) as f32 + 0.5, 1.0, z1 as f32 - 1.6, 0.0);
    }
    k.bench(ST_DESK, cx - 4, 1, z0 + 2, E);
    k.prop(p::BRAZIER, cx as f32 - 1.5, 1.0, z1 as f32 - 3.5, 0.0);
    k.prop(p::BRAZIER, cx as f32 + 2.5, 1.0, z1 as f32 - 3.5, 0.0);
    k.place("lab", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    for x in cx - 1..=cx + 1 {
        for y in 1..=4 {
            k.put(x, y, z0, AIR);
        }
        k.put(x, 5, z0, NEON_BAR_WHITE);
    }
    // it has to be kept cold
    for (x, z) in [(x0 - 1, z0 + 5), (x0 - 1, z1 - 5), (x1 + 1, z0 + 5), (x1 + 1, z1 - 5)] {
        k.fill((x, 1, z - 2), (x, 5, z + 2), GREEBLE_DARK);
        let q = if x < cx { -1.0 } else { 1.0 };
        let fan = (-2..=2i16).flat_map(|a| (-2..=2i16).map(move |c| (a, c))).filter(|(a, c)| *a == 0 || *c == 0).map(|(a, c)| ([0, a, c], if a == 0 && c == 0 { STEEL } else { st(STEEL_DARK, if a == 0 { shape::BEAM_Z } else { shape::THIN }) })).collect();
        k.mover(v(x as f32 + 0.5 + q * 0.9, 3.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.9 }, fan);
    }
    k.entry(cx, 0);
    k.far([x0, 0, z0], [x1 + 1, 12, z1 + 1], 0.0, CLAD_BLACK, ROOF_BLACK, false);
    k.far([x0 - 3, 12, z0 - 3], [x1 + 4, 20, z1 + 4], 0.8, ROOF_BLACK, ROOF_BLACK, false);
}

fn singing(k: &mut Work) {
    k.sheet(28, 4);
    let cx = k.w / 2;
    let hue = [GLASS_BLUE, GLASS_GREEN, GLASS_AMBER, GLASS_FROST];
    let glow = [LED_ROSE, LED_BLUE, NEON_BAR_AMBER, NEON_BAR_GREEN, NEON_BAR_VIOLET, LED_WHITE];
    let back = 10; // the corridor everybody meets in between songs
    k.footing((1, 2, 15, 14), 0, CONCRETE_DARK);
    for f in 0..3 {
        let y = f * 5;
        k.floor((1, back, 15, 11), y, |_, _| CARPET_WEAVE);
        for i in 0..3 {
            let x0 = 1 + i * 5;
            let out = if f == 0 { 0 } else { k.r.int(0, 2) };
            let z0 = 4 - out;
            let g = glow[k.r.below(6)];
            let gl = hue[k.r.below(4)];
            for y1 in y..=y + 4 {
                for z in z0..=back - 1 {
                    for x in x0..=x0 + 4 {
                        let on = (x == x0 || x == x0 + 4) as u8 + (z == z0 || z == back - 1) as u8 + (y1 == y || y1 == y + 4) as u8;
                        let s = if on >= 2 { if z == z0 { g } else { CLAD_BLACK } } else if on == 0 { AIR } else if z == z0 { gl } else if y1 == y { CARPET_BLUE } else { DAMASK_BLUE };
                        if y1 < y + 4 || f == 2 || on > 0 {
                            k.put(x, y1, z, s);
                        }
                    }
                }
            }
            if f == 0 && i == 1 {
                // the desk where one pays by the hour
                for y1 in 1..=3 {
                    for x in x0 + 1..=x0 + 3 {
                        k.put(x, y1, z0, AIR);
                        k.put(x, y1, back - 1, AIR);
                    }
                }
                k.bench(ST_REGISTER, x0 + 1, 1, z0 + 2, W);
                k.put(x0 + 1, 1, z0 + 2, st(ST_REGISTER, E as u16 | (KURO as u16) << 2));
                k.place("lobby", (x0 + 1, z0 + 1, x0 + 3, back - 2), 1);
                continue;
            }
            k.door(x0 + 2, y + 1, back - 1, S, DOOR_GLASS);
            let mid = x0 as f32 + 2.5;
            k.prop(p::SOFA, mid, y as f32 + 1.0, z0 as f32 + 1.6, 2.0);
            k.prop(p::LOW_TABLE, mid + 0.8, y as f32 + 1.0, z0 as f32 + 3.0, 0.0);
            k.prop(p::BOTTLE, mid + 0.8, y as f32 + 1.45, z0 as f32 + 3.0, 0.0);
            k.prop(p::TV, x0 as f32 + 1.5, y as f32 + 1.0, back as f32 - 1.6, 0.0);
            k.prop(p::SPEAKER, x0 as f32 + 3.6, y as f32 + 1.0, z0 as f32 + 1.4, 2.0);
            if f == 0 && i == 2 {
                k.bench(ST_STAGE, x0 + 1, 1, z0 + 3, E);
            }
            k.place("lounge", (x0 + 1, z0 + 1, x0 + 3, back - 2), y + 1);
        }
        // the back wall, the passage, the stair at the end of it
        for x in 1..=15 {
            for h in 1..=4 {
                k.put(x, y + h, back, AIR);
                k.put(x, y + h, 11, AIR);
                k.put(x, y + h, 14, CLAD_BLACK);
            }
        }
        for h in 0..=4 {
            for z in back..=14 {
                k.put(0, y + h, z, CLAD_BLACK);
                k.put(16, y + h, z, CLAD_BLACK);
            }
            for x in 1..=15 {
                if h > 0 && !(2..=8).contains(&x) {
                    k.put(x, y + h, 12, CLAD_BLACK);
                }
            }
        }
        k.floor((1, 12, 15, 13), y, |_, _| TREAD_PLATE);
        for x in [4, 8, 12] {
            k.put(x, y + 4, back + 1, st(LED_ROSE, shape::CEIL));
        }
    }
    k.floor((0, back, 16, 14), 15, |_, _| CLAD_BLACK);
    k.switchback((2, 13), E, 5, 0, 10, TREAD_PLATE, AIR);
    let word = k.trade_word().unwrap_or("SING");
    k.word(word, cx, 17, 5, N, NEON_PINK);
    for x in [2, 14] {
        k.post(x, 5, 15, 17, st(STEEL_DARK, shape::POST));
    }
    k.floor((cx - 1, 0, cx + 1, 3), 0, |_, _| PAVER_DARK);
    k.entry(cx, 0);
    k.storeys = 3;
}

fn under_rail(k: &mut Work) {
    k.sheet(24, 4);
    let w = k.w;
    let (z0, z1) = (4, 11);
    k.floor((0, 1, w - 1, z1 + 2), 0, |x, z| if (x + z) % 6 == 0 { PAVER_DARK } else { CONCRETE_DARK });
    // brick arches, a trade in each, and the line over the top
    let brick = if k.o.tier > 1 { DARK_BRICK } else { CRACKED_BRICK };
    for x in 0..w {
        for z in z0..=z1 {
            for y in 1..=9 {
                k.put(x, y, z, brick);
            }
            k.put(x, 10, z, if z == z0 || z == z1 { STEEL_DARK } else { GRAVEL });
        }
    }
    let bays = (w - 2) / 7;
    for i in 0..bays {
        let x0 = 2 + i * 7;
        let mid = x0 + 2;
        for x in x0..=x0 + 4 {
            let rise = [4, 6, 6, 6, 4][(x - x0) as usize];
            for z in z0..z1 {
                for y in 1..=rise {
                    k.put(x, y, z, AIR);
                }
                k.put(x, 0, z, TILE_CHECK);
            }
            k.put(x, rise + 1, z0, if (x - x0) % 4 == 0 { brick } else { NEON_BAR_AMBER });
        }
        let kind = i % 3;
        if kind == 0 {
            k.bench(ST_STALL, mid - 1, 1, z0 + 2, S);
            k.bench(ST_STOVE, mid + 1, 1, z1 - 1, N);
            k.prop(p::NOODLES, mid as f32 + 0.6, 1.0, z0 as f32 + 2.5, 0.0);
        } else if kind == 1 {
            k.bench(ST_STALL, mid, 1, z0 + 2, S);
            for q in [-1.6f32, 1.6] {
                k.prop(p::GOODS, mid as f32 + 0.5 + q, 1.0, z1 as f32 - 0.6, 0.0);
            }
            k.prop(p::BASKET, mid as f32 - 1.4, 1.0, z0 as f32 + 0.6, 0.0);
        } else {
            k.bench(ST_REGISTER, mid + 1, 1, z0 + 3, S);
            k.prop(p::ARCADE, mid as f32 - 1.4, 1.0, z1 as f32 - 0.6, 0.0);
            k.prop(p::VENDING, mid as f32 + 2.4, 1.0, z1 as f32 - 0.6, 0.0);
            k.prop(p::STOOL, mid as f32 + 0.5, 1.0, z0 as f32 + 1.4, 0.0);
        }
        k.hang(mid, 6, z0 + 3, 1, st(PAPER_LANTERN, 1));
        k.place("market", (x0, z0, x0 + 4, z1 - 1), 1);
        let g = GLYPHS[k.r.below(9)];
        for x in x0..=x0 + 4 {
            k.put(x, 8, z0 - 1, st(g, shape::PANEL + S as u16));
            k.put(x, 4, z0 - 1, st([AWNING_RED, AWNING_INDIGO, AWNING_OCHRE][i as usize % 3], shape::STAIR + S as u16));
        }
        for x in [x0 - 1, x0 + 5] {
            k.put(x, 3, z0 - 1, st(PAPER_LANTERN, 1));
        }
        blade(k, x0 - 1, z0 - 2, 5, 9);
    }
    // the train: out of one shed and into the other, about once a minute
    let mid = (z0 + z1) / 2;
    for x in 0..w {
        k.put(x, 11, mid, st(RAIL, 1));
        for z in [z0, z1] {
            if !(9..w - 9).contains(&x) {
                for y in 11..=17 {
                    k.put(x, y, z, if y == 14 { GLASS_AMBER } else { GREEBLE_DARK });
                }
            } else {
                k.put(x, 11, z, st(BARS, shape::PANE));
            }
        }
        if !(9..w - 9).contains(&x) {
            for z in z0..=z1 {
                k.put(x, 18, z, st(CORRUGATED, 0));
            }
        }
        if x == 0 || x == w - 1 {
            k.fill((x, 11, z0), (x, 17, z1), GREEBLE_DARK);
        }
    }
    let mut train = vec![];
    for x in -4..=3i16 {
        for z in -1..=2i16 {
            for y in 0..=4i16 {
                let side = z == -1 || z == 2;
                let end = x == -4 || x == 3;
                let s = if y == 4 { st(STEEL, shape::SLAB) } else if y == 0 { STEEL_DARK } else if side || end { if y == 2 || y == 3 { if x % 4 == 0 { CLAD_WHITE } else { GLASS_AMBER } } else { CLAD_RED } } else { continue };
                train.push(([x, y, z], s));
            }
        }
    }
    k.mover(v(4.5, 12.0, mid as f32 + 0.5), Motion::Slide { axis: 0, far: w as f32 - 9.0, every: 46.0, rest: 0.34, late: 0.0 }, train);
    k.entry(4, 1);
    k.far([0, 0, z0], [w, 11, z1 + 1], 0.0, brick, GRAVEL, false);
}

fn eye(k: &mut Work) {
    k.sheet(46, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d / 2);
    k.family(3);
    (k.s.wall, k.s.trim) = (CLAD_WHITE, LED_BLUE);
    let ys = vec![1, 6, 10, 14, 18, 22];
    let sh = k.house_with(vec![Wing { cut: 3, ..Wing::new(2, 3, w - 3, d - 3, 2, Roof::Flat) }, Wing { cut: 2, ..Wing::new(4, 5, w - 5, d - 5, 5, Roof::Flat) }], ys, Front::Grand, "split:police/6,cells/5", "split:offices/5,armoury/4", |s| s.back_door = false);
    // blue all night, and the thing on top that looks at everybody in turn
    for f in [2usize, 5] {
        let y = sh.ys[f] + 1;
        for (a, b) in [(-7, -6), (6, -6), (-7, 5), (6, 5)] {
            if k.free(cx + a, y, cz + b) && f == 2 {
                k.put(cx + a, y, cz + b, st(POLICE_LAMP, shape::POST));
            }
        }
    }
    let y = 23;
    k.fill((cx - 1, y, cz - 1), (cx + 1, y + 2, cz + 1), GREEBLE_LIGHT);
    k.post(cx, cz, y + 3, y + 5, STEEL_DARK);
    let mut ball = vec![];
    let r = 4.3f32;
    for a in -5..=5i16 {
        for b in -5..=5i16 {
            for c in -5..=5i16 {
                let q = v(a as f32, b as f32, c as f32);
                let l = q.length();
                if l > r || l < r - 1.5 {
                    continue;
                }
                let face = v(q.x, q.y, 0.0).length();
                let s = if q.z < -2.0 && face < 1.2 { NEON_RED } else if q.z < -1.0 && face < 2.3 { GLASS_DARK } else if q.z < 0.0 && face < 3.2 { CLAD_BLACK } else if b == 0 { LED_BLUE } else { GREEBLE_LIGHT };
                ball.push(([a, b, c], s));
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, y as f32 + 9.5, cz as f32 + 0.5), Motion::Swing { axis: 1, far: 2.3, every: 26.0, late: 0.0 }, ball);
    for q in [-1, 1] {
        k.post(cx + q * 5, cz, y, y + 9, st(STEEL_DARK, shape::POST));
        k.strut((cx + q * 5, y + 9, cz), (cx + q * 5, y + 9, cz), STEEL_DARK);
        k.prop(p::SPEAKER, (cx + q * 4) as f32 + 0.5, y as f32, cz as f32 - 2.5, 0.0);
    }
}

fn eel(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    k.sheet(26, 4);
    let cx = w / 2;
    k.family(0);
    k.house(vec![Wing::new(2, 5, w - 3, d - 3, 2, Roof::Low)], vec![0, 5, 10], Front::Shop, "split:restaurant/7,scullery/4", "one:tearoom");
    // dinner, going round and round over the door
    let (y0, y1) = (6, 9);
    for x in 1..w - 1 {
        for z in 1..=4 {
            for y in y0 - 1..=y1 + 1 {
                let edge = (x == 1 || x == w - 2) as u8 + (z == 1 || z == 4) as u8 + (y == y0 - 1 || y == y1 + 1) as u8;
                let s = if edge >= 2 { if y == y0 - 1 { NEON_BAR_CYAN } else { STEEL_DARK } } else if y == y0 - 1 { SAND } else if y == y1 + 1 { AIR } else if edge == 1 { GLASS } else { WATER };
                k.put(x, y, z, s);
            }
        }
    }
    for x in 2..w - 2 {
        let r = k.r.f32();
        if r < 0.3 {
            let c = k.pick(&[CORAL_ROSE, CORAL_FLAME, CORAL_VIOLET]);
            k.put(x, y0, 3, c);
        } else if r < 0.5 {
            k.put(x, y0, 2, SEAGRASS);
        }
    }
    for (i, m) in [(0, SLATE_ROCK), (1, BIO_HIDE)] {
        let b = (0..5i16).map(|a| ([a - 2, 0, 0], if a == 4 { st(m, shape::POST) } else { st(m, shape::BEAM_X) })).collect();
        k.mover(v(4.5, y0 as f32 + 0.9 + i as f32 * 1.4, 2.4 + i as f32 * 0.5), Motion::Slide { axis: 0, far: w as f32 - 9.0, every: 13.0 + i as f32 * 6.0, rest: 0.03, late: i as f32 * 0.3 }, b);
    }
    for x in [2, w - 3] {
        for y in 1..=y0 - 2 {
            k.put(x, y, 1, st(STEEL_DARK, shape::POST));
        }
    }
    let g = GLYPHS[1];
    for x in cx - 3..=cx + 3 {
        k.put(x, y1 + 2, 1, st(g, 0));
    }
    k.put(cx - 4, 3, 3, st(PAPER_LANTERN, 1));
    k.put(cx + 4, 3, 3, st(PAPER_LANTERN, 1));
}

fn hoarding(k: &mut Work) {
    k.sheet(56, 4);
    let (cx, cz) = k.mid();
    let top = 42;
    k.floor((1, 1, k.w - 2, k.d - 2), 0, |_, _| CONCRETE_DARK);
    // four legs that lean together, a ladder up the middle
    for (a, b) in [(-5, -5), (5, -5), (-5, 5), (5, 5)] {
        k.strut((cx + a, 0, cz + b), (cx + a * 2 / 5, top, cz + b * 2 / 5), STEEL_DARK);
    }
    for i in 0..5 {
        let y = 6 + i * 8;
        let e = 5 - i * 3 / 5;
        for (p, q) in [((-e, -e), (e, -e)), ((e, -e), (e, e)), ((e, e), (-e, e)), ((-e, e), (-e, -e))] {
            k.strut((cx + p.0, y, cz + p.1), (cx + q.0, y, cz + q.1), STEEL_DARK);
            k.strut((cx + p.0, y, cz + p.1), (cx + q.0, y + 7, cz + q.1), st(STEEL_DARK, 0));
        }
    }
    k.post(cx, cz, 0, top, STEEL_DARK);
    k.ladder(cx, cz - 1, 1, top, S);
    // three things one has to have, on every side of it
    for (i, y) in [(0, 12), (1, 22), (2, 32)] {
        let ad = ADS[(k.r.below(6) + i) % 6];
        for dir in 0..4usize {
            let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
            for h in 0..6 {
                for a in -4..=4 {
                    let edge = a == -4 || a == 4 || h == 0 || h == 5;
                    k.put(cx + dx * 6 + sx * a, y + h, cz + dz * 6 + sz * a, if edge { TUBES[(i * 2 + dir) % 6] } else { ad });
                }
            }
        }
    }
    k.floor((cx - 3, cz - 3, cx + 3, cz + 3), top, |_, _| GRATE);
    k.put(cx, top, cz - 1, st(LADDER, S as u16));
    k.rail((cx - 3, cz - 3, cx + 3, cz + 3), top + 1, st(BARS, shape::PANE));
    k.place("signal", (cx - 2, cz - 2, cx + 2, cz + 2), top + 1);
    k.post(cx, cz, top + 1, top + 5, st(STEEL_DARK, shape::POST));
    let ad = ADS[k.r.below(6)];
    let mut b = vec![];
    for a in -4..=4i16 {
        for h in 0..=4i16 {
            let edge = a.abs() == 4 || h == 0 || h == 4;
            b.push(([a, h, 0], if edge { NEON_BAR_WHITE } else { ad }));
        }
    }
    k.mover(v(cx as f32 + 0.5, top as f32 + 5.5, cz as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.06 }, b);
    k.focus(cx, 1, 1, N);
    k.entry(cx, 0);
}

fn sunken(k: &mut Work) {
    k.sheet(22, 11);
    let (cx, cz) = k.mid();
    let deep = 8;
    let (a, b) = (3, k.w - 4);
    k.floor((0, 0, k.w - 1, k.d - 1), 0, |x, z| if (x + z) % 7 == 0 { PAVER_DARK } else { CONCRETE_DARK });
    // the city is up there; down here it drips
    for z in a..=b {
        for x in a..=b {
            let edge = x == a || x == b || z == a || z == b;
            for y in -deep..=0 {
                k.put(x, y, z, if edge { if y == 0 { BOARD_CONCRETE } else if (x * 3 + z * 5 + y) % 9 < 2 { MOSSY_COBBLE } else { BOARD_CONCRETE } } else { AIR });
            }
            k.put(x, -deep - 1, z, CONCRETE_DARK);
            if !edge {
                let q = ((x - cx - 2) as f32).hypot((z - cz - 2) as f32);
                k.put(x, -deep, z, if q < 3.6 { WATER } else if q < 4.6 { MOSS_ROCK } else if (x + z * 2) % 11 == 0 { st(STONE_BRICK, 0) } else { MOSS });
            }
        }
    }
    k.rail((a, a, b, b), 1, st(BARS, shape::PANE));
    // down along the west side: two long flights and a landing in the corner
    for i in 0..4 {
        k.put(a, 1, a + 1 + i.min(1), AIR);
    }
    let m = CONCRETE;
    for i in 0..deep / 2 {
        // from the ground at the north-west corner, going south
        let z = a + 3 + i;
        let y = -i;
        k.put(a + 1, y, z, st(m, shape::STAIR + N as u16));
        k.fill((a + 1, -deep, z), (a + 1, y - 1, z), m);
        for h in 1..=3 {
            k.put(a + 1, y + h, z, AIR);
        }
    }
    k.fill((a + 1, -deep, a + 1), (a + 1, 0, a + 2), m);
    k.fill((a + 1, 1, a + 1), (a + 1, 3, a + 2), AIR);
    let z = a + 3 + deep / 2;
    k.fill((a + 1, -deep, z), (a + 1, -deep / 2, z), m);
    for i in 0..deep / 2 {
        let z = z + 1 + i;
        let y = -deep / 2 - i;
        k.put(a + 1, y, z, st(m, shape::STAIR + N as u16));
        if y > -deep {
            k.fill((a + 1, -deep, z), (a + 1, y - 1, z), m);
        }
        for h in 1..=3 {
            k.put(a + 1, y + h, z, AIR);
        }
    }
    // water comes over the edge from somewhere
    for x in cx + 1..=cx + 3 {
        k.put(x, 0, b, WATER);
        k.put(x, 1, b, AIR);
        for y in -deep..=0 {
            k.put(x, y, b - 1, WATER);
        }
        k.put(x, 0, b + 1, st(BOARD_CONCRETE, 0));
        k.put(x, 1, b + 1, st(BARS, shape::PANE));
    }
    k.tree(Tree::Cherry, cx - 3, -deep + 1, cz + 4);
    k.tree(Tree::Bamboo, b - 2, -deep + 1, a + 3);
    k.meadow((a + 1, a + 1, b - 1, b - 1), -deep + 1, 0.14, &[FERN, SPIDER_LILY, SHORT_GRASS, GLOWCAP]);
    for (x, z, f) in [(cx - 1, a + 2, 2.0), (cx + 3, a + 2, 2.0), (b - 2, cz - 1, 3.0)] {
        k.put(x, -deep + 1, z, AIR);
        k.prop(p::BENCH, x as f32 + 0.5, -deep as f32 + 1.0, z as f32 + 0.5, f);
    }
    for (x, z) in [(a + 4, b - 2), (cx + 1, a + 4), (b - 2, b - 5)] {
        k.put(x, -deep + 1, z, st(STONE_BRICK, shape::WALL));
        k.put(x, -deep + 2, z, PAPER_LANTERN);
    }
    for i in 0..10 {
        let t = k.r.int(a + 1, b - 1);
        let (x, z, d) = [(a + 1, t, W), (b - 1, t, E), (t, a + 1, N), (t, b - 1, S)][i % 4];
        for y in 0..k.r.int(2, 6) {
            if k.c.get(x, -1 - y, z) == AIR {
                k.put(x, -1 - y, z, st(VINE, d as u16));
            }
        }
    }
    k.garland(v(a as f32 + 1.0, 0.5, a as f32 + 1.0), v(b as f32, 0.5, b as f32), 2.0, STEEL_DARK, 4, st(PAPER_LANTERN, 1));
    k.place("park", (a + 2, a + 1, b - 1, b - 1), -deep + 1);
    k.focus(cx, 1, 1, N);
    k.entry(cx, 0);
    k.far([a, 0, a], [b, 1, b], 0.0, CONCRETE_DARK, MOSS, false);
}

fn parts(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    k.sheet(24, 9);
    k.family(5);
    let cx = w / 2;
    k.house_with(vec![Wing::new(2, 3, w - 3, d - 3, 2, Roof::Low)], vec![0, 5, 9], Front::Shop, "split:pawn/6,store/3", "split:garret/5,store/3", |s| s.sealed = true);
    // what is upstairs is for show. The stock is kept cold
    let (x0, x1, z0, z1) = (3, w - 4, 7, d - 4);
    k.fill((x0 - 1, -7, z0 - 1), (x1 + 1, -1, z1 + 1), CONCRETE_DARK);
    k.fill((x0, -5, z0), (x1, -1, z1), AIR);
    k.floor((x0, z0, x1, z1), -6, |x, z| if (x + z) % 2 == 0 { TILE_WHITE } else { TILE_CHECK });
    k.floor((x0, z0, x1, z1), 0, |_, _| CONCRETE_DARK);
    k.ladder(x1, z1, -5, 1, E);
    for y in 1..=3 {
        k.put(x1, y, z1, if y == 1 { st(LADDER, E as u16) } else { AIR });
    }
    for (i, t) in [p::SPECIMEN, p::LIMB_CRATE, p::SPECIMEN, p::LIMB_CRATE, p::SPECIMEN].into_iter().enumerate() {
        k.prop(t, x0 as f32 + 0.6, -5.0, z0 as f32 + 0.8 + i as f32 * 1.4, 1.0);
    }
    for i in 0..4 {
        k.prop(p::HOOK, cx as f32 + 0.5, -2.2, z0 as f32 + 1.2 + i as f32 * 1.6, 0.0);
    }
    k.prop(p::STRETCHER, x1 as f32 - 0.6, -5.0, z0 as f32 + 1.4, 1.0);
    k.prop(p::RESTRAINT, x1 as f32 - 0.4, -5.0, z0 as f32 + 3.6, 3.0);
    k.prop(p::FRIDGE, cx as f32 + 0.5, -5.0, z1 as f32 + 0.4, 0.0);
    k.put(cx, -1, (z0 + z1) / 2, st(LED_BLUE, shape::CEIL));
    k.place("cellar", (x0, z0, x1, z1), -5);
    blade(k, w - 3, 2, 5, 9);
}

fn stack(k: &mut Work) {
    // nobody planned it. Sixteen landlords, one block, and the sky between them bought up last
    k.sheet(96, 5);
    let (w, d) = (k.w, k.d);
    k.floor((1, 1, w - 2, d - 2), 0, |x, z| if (x * 7 + z * 11) % 13 == 0 { PAVER_DARK } else { ASPHALT });
    let mut tops = [[0i32; 4]; 4];
    let ground = ["split:noodle/5,store/3", "split:mart/6,store/3", "split:pawn/5,store/3", "split:barber/5,store/3", "split:electronics/5,store/3", "split:apothecary/5,store/3", "split:tavern/6,scullery/3", "split:arcade/6,store/2"];
    for j in 0..4i32 {
        for i in 0..4i32 {
            let (x0, z0) = (3 + i * 15, 3 + j * 15);
            let inner = (1..3).contains(&i) && (1..3).contains(&j);
            let n = k.r.int(6, 10) + if inner { 4 } else { 0 };
            let lean = k.r.below(3) as i32;
            let fam = [0u8, 1, 4, 5, 0, 4][k.r.below(6)];
            k.family(fam);
            let coat = k.pick(&[CONCRETE_DARK, CONCRETE_PANEL, GLAZED_WHITE, DARK_BRICK, CLAD_BLACK, YELLOW_BRICK, GREEBLE_DARK, SIDING_PEELING]);
            (k.s.wall, k.s.upper, k.s.gable) = (coat, coat, coat);
            k.s.trim = k.pick(&TUBES);
            let mut ys = vec![0, 5];
            for f in 1..n {
                ys.push(ys[f as usize] + 4);
            }
            let mut wings = vec![Wing::new(x0, z0, x0 + 11, z0 + 11, n, Roof::Flat)];
            if lean == 1 {
                // an extra room or two that the ground floor does not know about
                wings.push(Wing { from: 3, ..Wing::new(x0 + 2, z0 - 1, x0 + 8, z0 + 4, (n - 1).min(6), Roof::Shed) });
            }
            let plan = ground[k.r.below(ground.len())];
            let up = if k.r.chance(0.6) { "hall:hall;flat" } else { "hall:hall;pod" };
            k.house(wings, ys.clone(), if j == 0 { Front::Shop } else { Front::House }, plan, up);
            tops[j as usize][i as usize] = ys[n as usize];
        }
    }
    // the alleys between: pipes, wires, washing, a strip of light at the bottom
    for j in 0..4i32 {
        for i in 0..3i32 {
            let (x, z) = (3 + i * 15 + 12, 3 + j * 15 + 5);
            let low = tops[j as usize][i as usize].min(tops[j as usize][i as usize + 1]);
            for f in 1..(low / 4 - 1) {
                let y = 5 + f * 4;
                if y + 3 < low && k.r.chance(0.34) {
                    // a bridge, because it is a long way down and up again
                    bridge(k, (x, z), E, y);
                } else if k.r.chance(0.5) {
                    let wash = k.pick(&[SAILCLOTH, AWNING_RED, GINGHAM, AWNING_INDIGO]);
                    k.garland(v(x as f32, y as f32 + 2.0, z as f32 + 2.0), v(x as f32 + 3.0, y as f32 + 2.0, z as f32 + 2.5), 0.5, CABLES, 2, st(wash, shape::PLATE + N as u16));
                }
            }
            let t = k.pick(&TUBES);
            k.put(x + 1, 6, z - 2, st(t, shape::BEAM_X));
            k.put(x + 1, 5, z + 4, st(PAPER_LANTERN, 1));
        }
    }
    for j in 0..3i32 {
        for i in 0..4i32 {
            let (x, z) = (3 + i * 15 + 5, 3 + j * 15 + 12);
            let low = tops[j as usize][i as usize].min(tops[j as usize + 1][i as usize]);
            for f in 1..(low / 4 - 1) {
                let y = 5 + f * 4;
                if y + 3 < low && k.r.chance(0.34) {
                    bridge(k, (x, z), S, y);
                }
            }
            let t = k.pick(&TUBES);
            k.put(x - 2, 6, z + 1, st(t, shape::BEAM_Z));
        }
    }
    // signs up every corner that shows, masts and a garden or two on the roofs
    for j in 0..4i32 {
        for i in 0..4i32 {
            let (x0, z0, top) = (3 + i * 15, 3 + j * 15, tops[j as usize][i as usize]);
            if j == 0 {
                blade(k, x0 - 1, z0 - 1, 6, (top - 4).min(30));
                blade(k, x0 + 11, z0 - 2, 8, (top - 2).min(24));
            }
            for q in 0..3 {
                let (x, z) = (x0 + 2 + k.r.int(0, 8), z0 + 2 + k.r.int(0, 8));
                if k.free(x, top + 1, z) {
                    let h = k.r.int(3, 9);
                    if q == 0 { k.post(x, z, top + 1, top + h, st(STEEL_DARK, shape::THIN)) } else { k.put(x, top + 1, z, AC_UNIT) }
                }
            }
            if k.r.chance(0.3) {
                k.meadow((x0 + 1, z0 + 1, x0 + 10, z0 + 10), top + 1, 0.0, &[FERN]);
                for a in 0..4 {
                    k.soft(x0 + 2 + a, top + 1, z0 + 9, HEDGE);
                }
            }
        }
    }
    // the way in, under everybody's floor
    let cx = 3 + 15 + 12 + 1;
    for y in 5..=9 {
        for x in cx - 1..=cx + 1 {
            k.put(x, y, 1, if y == 5 { NEON_BAR_PINK } else { GLYPHS[(x + y) as usize % 9] });
        }
    }
    k.entry(cx, 0);
    k.storeys = 14;
}

/// A covered way from one house to the next, at the level of a floor `y`.
fn bridge(k: &mut Work, (x, z): (i32, i32), dir: usize, y: i32) {
    let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
    let m = k.pick(&[CORRUGATED_RUST, CORRUGATED, GREEBLE_RUST, GREY_WOOD]);
    for a in -1..=3 {
        for b in -1..=1 {
            let (px, pz) = (x + dx * a + sx * b, z + dz * a + sz * b);
            let inside = a == -1 || a == 3;
            if inside {
                if b == 0 {
                    k.put(px, y + 1, pz, AIR);
                    k.put(px, y + 2, pz, AIR);
                }
                continue;
            }
            k.put(px, y, pz, GRATE);
            for h in 1..=3 {
                k.put(px, y + h, pz, if b == 0 { AIR } else if h == 2 { st(BARS, shape::PANE) } else { m });
            }
            k.put(px, y + 4, pz, st(m, shape::SLAB));
        }
    }
}

fn pyramid(k: &mut Work) {
    // it was going to be a ministry. It is still going to be a ministry
    k.sheet(92, 6);
    let (cx, cz) = (k.w / 2, k.d / 2 + 1);
    let half = |y: i32| 33 - y * 6 / 11;
    let floors = 9;
    let step = 6;
    let top = floors * step;
    // the shaft ends under the last floor, which is one room right up into the point
    let last = 7;
    for y in 0..=top {
        let h = half(y);
        for z in cz - h..=cz + h {
            for x in cx - h..=cx + h {
                let e = (x - cx).abs().max((z - cz).abs());
                let along = if (x - cx).abs() > (z - cz).abs() { z - cz } else { x - cx };
                // the light shaft goes right up through it
                let core = (x - cx).abs().max((z - cz).abs()) <= 7;
                let s = if e >= h - 1 {
                    // the skin: black, ribbed, with ten thousand small windows
                    let rib = along.rem_euclid(8) == 0 || (h - along.abs()) <= 1;
                    if rib { if e == h && along.rem_euclid(16) == 0 { NEON_BAR_AMBER } else { CLAD_BLACK } } else if y % step == 0 { STEEL_DARK } else if y > last * step && y < top - 2 { GLASS_DARK } else if e == h && y % step == 3 && k.r.chance(0.5) { GLASS_AMBER } else if y % step == 3 && e == h - 1 { AIR } else { GREEBLE_DARK }
                } else if y % step == 0 {
                    if core && y > 0 && y < last * step || y > last * step && y < top { AIR } else if y == last * step { if (x + z) % 2 == 0 { TERRAZZO } else { BLACK_MARBLE } } else if y == 0 { if (x + z) % 6 == 0 { TERRAZZO } else { BLACK_MARBLE } } else { CONCRETE_DARK }
                } else {
                    AIR
                };
                k.put(x, y, z, s);
            }
        }
    }
    // terraces round the shaft, railed, with something green trailing off every one
    for f in 1..last {
        let y = f * step;
        for z in cz - 8..=cz + 8 {
            for x in cx - 8..=cx + 8 {
                if (x - cx).abs().max((z - cz).abs()) == 8 {
                    k.put(x, y + 1, z, st(GLASS_FROST, shape::PANE));
                    if (x * 3 + z) % 9 == 0 {
                        k.put(x, y, z, HEDGE);
                    }
                }
            }
        }
        for (x, z, d) in [(cx - 7, cz - 3, W), (cx + 7, cz + 2, E), (cx + 3, cz - 7, N), (cx - 2, cz + 7, S)] {
            for q in 0..k.r.int(2, 5) {
                k.put(x, y - q, z, st(VINE, d as u16));
            }
        }
        // rooms against the four slopes
        let h = half(y + 5) - 2;
        let q = 12;
        if h > q + 5 {
            let kinds = ["offices", "lab", "offices", "library", "lounge", "council", "control", "archive"];
            for (n, (x0, z0, x1, z1)) in [(cx - h, cz - q, cx - q, cz + q), (cx + q, cz - q, cx + h, cz + q), (cx - q, cz - h, cx + q, cz - q), (cx - q, cz + q, cx + q, cz + h)].into_iter().enumerate() {
                k.walls((x0, z0, x1, z1), y + 1, y + step - 1, CLAD_BLACK);
                let (dx, dz) = [(x1, (z0 + z1) / 2), (x0, (z0 + z1) / 2), ((x0 + x1) / 2, z1), ((x0 + x1) / 2, z0)][n];
                k.door(dx, y + 1, dz, [E, W, S, N][n], DOOR_GLASS);
                for t in 1..=3 {
                    let g = [(dx, dz + t + 1), (dx, dz - t - 1), (dx + t + 1, dz), (dx - t - 1, dz)][n];
                    k.put(g.0, y + 2, g.1, GLASS_DARK);
                    k.put(g.0, y + 3, g.1, GLASS_DARK);
                }
                let kind = kinds[(n + f as usize * 3) % 7];
                k.room(kind, (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1, y + step);
            }
        }
    }
    // the stairs, one flight to a floor, turning about the shaft
    for f in 0..last {
        let y = f * step + 1;
        let out = 10.min(half(y + step) - 3);
        let (x, z, dir) = [(cx - out, cz - 5, S), (cx + out, cz + 5, N)][f as usize % 2];
        k.flight((x, y, z), dir, step, 2, STEEL_DARK, KEEP);
    }
    // the hall at the foot of it: water, a tree under the light, and the longest desk in the world
    k.pool((cx - 5, cz - 5, cx + 5, cz + 5), 0, 2, BLACK_MARBLE);
    k.fill((cx - 1, -2, cz - 1), (cx + 1, 0, cz + 1), MOSS_ROCK);
    k.put(cx, 1, cz, MOSS);
    k.tree(Tree::Cherry, cx, 2, cz);
    let front = cz - half(0);
    for i in 0..5 {
        k.bench(if i % 2 == 0 { ST_DESK } else { ST_REGISTER }, cx - 6 + i * 3, 1, cz - 14, N);
        k.prop(p::STOOL, (cx - 6 + i * 3) as f32 + 0.5, 1.0, cz as f32 - 12.4, 2.0);
    }
    for q in [-1, 1] {
        for i in 0..4 {
            k.column(cx + q * 14, cz - 22 + i * 9, 1, step - 1, CLAD_BLACK, NEON_BAR_AMBER);
            k.prop(p::STATUE, (cx + q * 17) as f32 + 0.5, 1.0, (cz - 20 + i * 9) as f32, if q < 0 { 1.0 } else { 3.0 });
        }
        k.prop(p::SOFA, (cx + q * 10) as f32 + 0.5, 1.0, cz as f32 + 14.0, 0.0);
    }
    k.bench(ST_GUARD, cx - 5, 1, front + 4, N);
    k.bench(ST_GUARD, cx + 5, 1, front + 4, N);
    k.place("lobby", (cx - 20, front + 3, cx + 20, cz + 20), 1);
    // a door for processions
    for x in cx - 3..=cx + 3 {
        for y in 1..=5 {
            for z in front - 1..=front + 3 {
                k.put(x, y, z, AIR);
            }
        }
    }
    for x in [cx - 4, cx + 4] {
        for y in 1..=8 {
            k.put(x, y, front - 1, if y % 2 == 0 { NEON_BAR_AMBER } else { CLAD_BLACK });
        }
    }
    for x in cx - 4..=cx + 4 {
        k.put(x, 6, front - 1, CLAD_BLACK);
        k.put(x, 7, front - 1, AD_EYE);
        k.put(x, 8, front - 1, CLAD_BLACK);
    }
    k.floor((cx - 4, 0, cx + 4, front), 0, |_, _| BLACK_MARBLE);
    // the last floor belongs to one person
    let y = last * step + 1;
    let h = half(y) - 2;
    let back = cz + h - 1;
    k.prop(p::THRONE, cx as f32 + 0.5, y as f32, back as f32 + 0.3, 0.0);
    k.prop(p::DESK, cx as f32 + 0.5, y as f32, back as f32 - 1.8, 0.0);
    k.prop(p::GLOBE, cx as f32 + 3.5, y as f32, back as f32, 0.0);
    k.prop(p::BONSAI, cx as f32 - 2.5, y as f32, back as f32, 0.0);
    for q in [-1, 1] {
        for i in 0..3 {
            k.post(cx + q * 4, cz - 5 + i * 5, y, y + 4, st(CLAD_BLACK, 0));
            k.put(cx + q * 4, y + 4, cz - 5 + i * 5, NEON_BAR_AMBER);
        }
        k.prop(p::BRAZIER, (cx + q * 2) as f32 + 0.5, y as f32, back as f32 - 4.5, 0.0);
    }
    k.floor((cx - 1, cz - h, cx + 1, back - 2), y - 1, |_, _| CARPET_RED);
    k.focus(cx, y, back - 3, N);
    k.place("throne", (cx - h, cz - h, cx + h, cz + h), y);
    // somewhere to land, and the beams that go round over the city
    k.disc(cx as f32, cz as f32, 8.0, top + 8, ASPHALT);
    k.ring(cx as f32, cz as f32, 6.0, 7.0, top + 8, SIDING_YELLOW);
    for (a, b) in [(-9, -9), (9, -9), (-9, 9), (9, 9)] {
        k.post(cx + a, cz + b, top + 7, top + 13, STEEL_DARK);
        let beam = (0..9i16).map(|t| ([0, t, 0], st(LED_WHITE, shape::THIN))).collect();
        k.mover(v((cx + a) as f32 + 0.5, top as f32 + 14.0, (cz + b) as f32 + 0.5), Motion::Swing { axis: if a == b { 0 } else { 2 }, far: 0.7, every: 17.0 + a as f32 * 0.3, late: b as f32 * 0.07 }, beam);
    }
    k.entry(cx, 0);
    k.storeys = last + 1;
    k.far([cx - 33, 0, cz - 33], [cx + 34, top, cz + 34], 0.55, GREEBLE_DARK, CLAD_BLACK, true);
}
