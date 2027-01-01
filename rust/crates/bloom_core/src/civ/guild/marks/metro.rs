//! What Meridian has one of.
//!
//! Large things, and every one of them in use: trains come and go under glass, turbines turn, somebody is always being carried
//! in at the back of the hospital. They were built to do something for a great many people at once. It is not their fault what
//! that looks like after dark.

use super::floors::{self, Made, Rooms};
use super::{built, carriage, flags, lamps, marks, rolling, street_tree, track};
use crate::civ::canvas::*;
use crate::civ::guild::tongue::metro::Way;
use crate::civ::guild::wall::*;
use crate::civ::guild::{Build, Twist};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::own::Work;
use crate::civ::style::*;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::p;

marks! {
    super::START, METRO;
    CENTRAL "central station" Mega (72, 88) 2 (1, 4) Open 6 "one:ticket" "", "ruler,guard*6,porter*6,attendant*4,waiter*4,clerk*3,caretaker*3", STATION (0, 1) Crown central;
    EXCHANGE "the Exchange" Mega (52, 52) 30 (2, 4) Grand 7 "split:bankhall/9,lobby/5" "hall:hall;office", "ruler,guard*6,banker*4,clerk*10,caretaker*4", BANK (0, 1) Crown exchange;
    RECORDS "department of records" Mega (66, 58) 18 (1, 4) Grand 7 "split:lobby/6,offices/8,post/5" "hall:hall;offices", "ruler,guard*8,clerk*14,scribe*4,caretaker*3", LIBRARY (0, 1) Crown records;
    STADIUM "stadium" Mega (88, 92) 1 (1, 4) Open 6 "one:arena" "", "ruler,guard*6,gladiator*4,attendant*6,waiter*4,caretaker*4", ARENA (0, 1) Crown stadium;
    CITY_HALL "city hall" Civic (53, 45) 4 (2, 4) Grand 7 "split:lobby/7,council/8,offices/6" "hall:hall;offices", "mayor,clerk*5,guard*3,attendant,caretaker*2", TOWN_HALL (230, 2000) Height city_hall;
    HEADQUARTERS "police headquarters" Civic (49, 32) 5 (1, 4) Grand 5 "one:police" "", "guard*8,captain,clerk*3,scientist", WATCH_HOUSE (180, 2000) Centre headquarters;
    PRECINCT "police precinct" Civic (39, 30) 3 (0, 4) Grand 5 "one:police" "", "guard*4,captain", WATCH_HOUSE (24, 200) Inner precinct;
    GENERAL "general hospital" Civic (49, 45) 8 (1, 4) Grand 5 "split:reception/6,surgery/5,ward/7,apothecary/4" "hall:hall;ward", "surgeon,medic*4,nurse*6,clerk*2,caretaker*2", HOSPITAL (200, 2000) Middle general;
    POWER "power station" Works (57, 51) 1 (0, 4) Open 6 "one:boiler" "", "engineer*3,labourer*4,foreman", GENERATOR (120, 900) Outer power;
    ELEVATED "elevated station" Works (47, 17) 1 (0, 4) Open 5 "one:ticket" "", "attendant,porter", STATION (90, 420) Inner elevated;
    SUBWAY "subway station" Works (33, 23) 1 (0, 4) Open 4 "one:ticket" "", "attendant,guard", STATION (140, 480) Inner subway;
    DINER "diner" Table (25, 15) 1 (0, 4) Shop 5 "one:cafe" "", "waiter*2,cook", CAFE (24, 260) Inner diner;
    PICTURES "picture palace" Play (27, 43) 1 (1, 4) Grand 7 "one:auditorium" "", "seller,usher*2,actor", THEATRE (90, 700) Inner pictures;
    CAR_BARN "tram depot" Works (43, 43) 1 (0, 4) Bay 7 "one:enginebay" "", "mechanic*2,labourer*2,foreman", GARAGE (110, 900) Outer car_barn;
    GALLERIA "covered market" Shop (43, 39) 1 (0, 4) Open 7 "one:market" "", "seller*5,waiter*2,caretaker", MARKET_HALL (60, 600) Inner galleria;
    ESTATE "housing estate" Home (47, 41) 13 (0, 1) Blank 4 "hall:hall;flat" "hall:hall;flat", "caretaker*2", APARTMENTS (200, 700) Outer estate;
    TELEPHONES "telephone exchange" Civic (27, 27) 9 (0, 4) Blank 6 "split:reception/3,signal/8" "one:signal", "engineer*2,attendant*3", POST_OFFICE (160, 1600) Middle telephones;
    FERRIES "ferry terminal" Works (47, 58) 1 (0, 4) Open 5 "one:ticket" "", "clerk*2,sailor*4,porter*2,waiter", WHARF (60, 900) Quay ferries;
    SITE "tower under construction" Works (33, 33) 1 (0, 4) Open 4 "one:workshop" "", "labourer*4,foreman,engineer", WAREHOUSE (150, 700) Middle site;
    PACKING "packing house" Works (41, 37) 2 (0, 4) Bay 6 "split:butcher/7,coldroom/8" "split:offices/4,coldroom/6", "butcher*4,labourer*3,foreman", BUTCHER (110, 900) Outer packing;
    SILOS "grain elevator" Farm (37, 19) 1 (0, 4) Bay 6 "one:granary" "", "porter*2,farmhand*2", GRANARY (26, 400) Outer silos;
    MOTEL "motel" Table (41, 31) 2 (0, 3) House 4 "hall:lobby;guestroom" "hall:hall;guestroom", "landlord,waiter", INN (24, 600) Outer motel;
    TRAILERS "trailer court" Home (41, 35) 1 (0, 1) Blank 3 "one:flat" "", "", LODGING (22, 240) Outer trailers;
    BROADCAST "broadcasting tower" Works (29, 29) 2 (1, 4) Grand 5 "one:newsroom" "one:signal", "engineer*2,reporter*2,clerk", RADIO_MAST (150, 2000) Height broadcast;
}

/// Is a place inside an arch whose opening is so wide each way from its middle, whose sides go up so high and whose top is round?
fn arched(dx: i32, y: i32, half: i32, spring: i32) -> bool {
    dx.abs() <= half && (y <= spring || ((dx * dx) as f32 + ((y - spring) * (y - spring)) as f32).sqrt() <= half as f32 + 0.4)
}

// ------------------------------------------------------------------ trains

fn central(k: &mut Work) {
    k.sheet(52, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let stone = LIMESTONE_BRICK;
    k.footing((2, 7, w - 3, d - 2), -1, CONCRETE_DARK);
    flags(k, (0, 0, w - 1, 8), PAVER, PAVER_DARK, 6);
    // ---- the head of it: a hall, and a lower wing on either side
    let (hall, west, east) = ((13, 8, w - 14, 35), (2, 11, 13, 35), (w - 14, 11, w - 3, 35));
    for (q, top) in [(west, 13), (east, 13), (hall, 25)] {
        k.floor(q, 0, |x, z| if x % 6 == 0 || z % 6 == 0 { BLACK_MARBLE } else if (x / 6 + z / 6) % 2 == 0 { MARBLE } else { TRAVERTINE });
        k.walls(q, 1, top, stone);
        k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, top);
        k.walls(q, 1, 2, RUSTIC_GREY);
    }
    // the ceiling of the hall is the night sky, from when one could see it
    k.barrel_vault((14, 9, w - 15, 34), true, 17, 7.0, |i, _| if i % 8 == 3 { STONE_TRIM } else { COFFER_BLUE });
    k.floor(hall, 26, |_, _| STONE_TRIM);
    k.roof((hall.0 + 1, hall.1 + 1, hall.2 - 1, hall.3 - 1), 26, Roof::Low, ROOF_PATINA, 0);
    for q in [west, east] {
        k.floor(q, 14, |_, _| CONCRETE);
        k.walls(q, 15, 15, st(STONE_TRIM, shape::SLAB));
        k.walls(q, 13, 13, DENTIL);
    }
    // ---- its face: three arches higher than any train, pairs of columns between
    for c in [cx - 14, cx, cx + 14] {
        for x in c - 5..=c + 5 {
            for y in 1..=18 {
                if arched(x - c, y, 4, 13) {
                    let bar = (x - c) % 3 == 0 || y % 5 == 0;
                    let s = if y > 4 { if bar { st(STEEL_DARK, shape::PANEL + S as u16) } else { pane(GLASS) } } else if (x - c).abs() <= 2 { AIR } else { pane(GLASS_SHOP) };
                    k.put(x, y, 8, s);
                } else if arched(x - c, y, 5, 13) {
                    k.put(x, y, 8, STONE_TRIM);
                }
            }
        }
        for x in c - 2..=c + 2 { k.put(x, 5, 8, STEEL_DARK); k.put(x, 5, 7, st(STEEL_DARK, shape::SLAB)); k.put(x, 5, 6, st(STEEL_DARK, shape::SLAB)); }
        for x in [c - 1, c + 1] { k.hang(x, 18, 20, 3, LAMP_WARM); }
    }
    for x in [cx - 21, cx - 20, cx - 8, cx - 7, cx + 7, cx + 8, cx + 20, cx + 21] {
        k.column(x, 7, 1, 18, COLUMN, CAPITAL);
        k.put(x, 1, 7, RUSTIC_GREY);
    }
    for x in cx - 22..=cx + 22 {
        for (y, m) in [(19, STONE_TRIM), (20, FRIEZE), (21, DENTIL), (22, STONE_TRIM)] { k.put(x, y, 7, m); }
        k.put(x, 22, 6, st(STONE_TRIM, shape::SLAB));
        k.put(x, 26, 8, BALUSTER);
    }
    k.sign(cx, 20, 6, N);
    // the clock that everybody meets under, with somebody in stone at either side of it
    k.fill((cx - 5, 23, 7), (cx + 5, 28, 9), stone);
    k.fill((cx - 4, 29, 7), (cx + 4, 31, 9), stone);
    k.fill((cx - 2, 32, 7), (cx + 2, 32, 9), STONE_TRIM);
    k.fill((cx - 6, 23, 6), (cx + 6, 23, 9), STONE_TRIM);
    k.dial((cx, 27, 6), N, 3, CONCRETE_WHITE, BRASS, BLACK_MARBLE);
    k.hands(v(cx as f32 + 0.5, 27.5, 5.6), N, 2, IRON);
    for x in [cx - 8, cx + 8] { k.fill((x - 1, 23, 7), (x + 1, 24, 9), stone); k.prop(p::STATUE, x as f32 + 0.5, 25.0, 8.0, 0.0); }
    // windows of the wings, and of the ends of the hall
    for (x0, x1) in [(3, 12), (w - 13, w - 4)] {
        for x in (x0 + 1..x1).step_by(3) { for (a, b) in [(2, 5), (9, 11)] { for y in a..=b { k.put(x, y, 11, pane(WINDOW)); k.put(x + 1, y, 11, pane(WINDOW)); } } }
        for x in x0..=x1 { k.put(x, 7, 10, st(STONE_TRIM, shape::SLAB_TOP)); }
    }
    for x in [13, w - 14] { for z in 14..=30 { for y in 15..=23 { if arched(z - 22, y, 7, 16) { k.put(x, y, z, if z % 3 == 1 || y % 4 == 0 { STEEL_DARK } else { GLASS }); } } } }
    // ---- in the hall: a stair to a gallery at either end, a round desk in the middle with a clock on it, and the board
    let rail = st(BALUSTER, shape::CUBE);
    for west in [true, false] {
        let (a, b) = if west { (14, 20) } else { (w - 21, w - 15) };
        k.floor((a, 9, b, 34), 7, |_, _| MARBLE);
        for z in 9..=34 { k.put(if west { b } else { a }, 8, z, rail); }
        let x = if west { b + 7 } else { a - 7 };
        k.flight((x, 1, if west { 25 } else { 18 }), if west { W } else { E }, 7, 8, MARBLE, MARBLE);
        for z in 18..=25 { k.put(if west { b } else { a }, 8, z, AIR); }
        for i in 0..7 { for z in [17, 26] { let px = if west { x - i } else { x + i }; k.put(px, i + 1, z, MARBLE); k.put(px, i + 2, z, rail); } }
        // what is under it: coffee on one side, and whatever has been lost on the other
        let q = (a, 9, b, 34);
        let wall = if west { b } else { a };
        for z in q.1..=q.3 { for y in 1..=6 { if (17..=26).contains(&z) { continue } k.put(wall, y, z, if y > 1 && y < 5 && z % 4 != 1 { pane(GLASS_SHOP) } else { PANEL_DARK }); } }
        for z in [13, 30] { k.gap((wall, 1, z), E, 2, 3); k.gap((wall, 1, z + 1), E, 1, 3); }
        let inner = if west { (a, b - 1) } else { (a + 1, b) };
        k.room_from(if west { "cafe" } else { "newsroom" }, (inner.0, 9, inner.1, 16), 1, 6, &[(if west { inner.1 } else { inner.0 }, 13)]);
        k.room_from(if west { "florist" } else { "books" }, (inner.0, 27, inner.1, 34), 1, 6, &[(if west { inner.1 } else { inner.0 }, 30)]);
        // through the wall at the end of the gallery one comes to the offices
        let (g, r) = if west { (13, (3, 12, 12, 34)) } else { (w - 14, (w - 13, 12, w - 4, 34)) };
        k.floor(r, 7, |_, _| OAK);
        k.door(g, 8, 22, if west { E } else { W }, DOOR_PANE);
        k.room(if west { "offices" } else { "post" }, r, 8, 13);
        k.door(g, 1, 22, if west { E } else { W }, DOOR_PANE);
        k.put(g, 1, 23, stone);
        for z in 17..=26 { k.put(wall, 1, z, AIR); }
        k.room(if west { "lounge" } else { "store" }, r, 1, 6);
    }
    for (a, b) in [(-2, 0), (-1, -2), (0, -2), (1, -2), (2, 0), (2, -1), (-2, -1), (-2, 1), (2, 1), (1, 2), (-1, 2)] { k.put(cx + a, 1, 20 + b, st(PANEL_DARK, shape::CUBE)); k.put(cx + a, 2, 20 + b, st(MARBLE, shape::CARPET)); }
    k.bench(ST_DESK, cx, 1, 19, N);
    k.post(cx, 21, 1, 3, BRASS);
    k.put(cx, 4, 21, LAMP_WARM);
    for (d, (a, b)) in DIR.iter().enumerate() { k.prop(p::CLOCK, cx as f32 + 0.5 + *a as f32 * 0.55, 4.0, 21.5 + *b as f32 * 0.55, d as f32); }
    // the wall between the hall and the platforms: a way through to each of them, ticket windows between, the board over all
    let platforms = [(5, 12), (23, 30), (41, 48), (59, 66)];
    for c in [cx - 18, cx - 6, cx + 6, cx + 18] {
        for x in c - 2..=c + 2 { for y in 1..=7 { if arched(x - c, y, 2, 4) { k.put(x, y, 35, AIR); } } }
    }
    for c in [cx - 12, cx, cx + 12] {
        for x in c - 2..=c + 2 {
            k.put(x, 1, 34, PANEL_DARK);
            k.put(x, 2, 34, st(MARBLE, shape::CARPET));
            k.put(x, 2, 35, st(BARS, shape::PANE));
            k.put(x, 3, 35, st(BARS, shape::PANE));
            k.put(x, 4, 34, st(BRASS, shape::SLAB_TOP));
        }
        k.bench(ST_DESK, c, 1, 36, S);
        k.put(c, 4, 34, LAMP_TUBE);
    }
    for x in cx - 13..=cx + 13 { for y in 10..=15 { let edge = y == 10 || y == 15 || (x - cx).abs() == 13; k.put(x, y, 34, if edge { STEEL_DARK } else if x == cx { STEEL_DARK } else { SCREEN }); } }
    for x in (cx - 12..=cx + 12).step_by(8) { for z in [14, 27] { k.hang(x, 22, z, 7, LAMP_WARM); k.put(x - 1, 15, z, st(BRASS, shape::WALL)); k.put(x + 1, 15, z, st(BRASS, shape::WALL)); } }
    for x in [cx - 9, cx - 4, cx + 4, cx + 9] { k.prop(p::BENCH, x as f32 + 0.5, 1.0, 29.5, 0.0); k.prop(p::BENCH, x as f32 + 0.5, 1.0, 12.5, 2.0); }
    k.place("ticket", (21, 9, w - 22, 34), 1);
    // ---- and behind it the shed
    let (z0, z1) = (36, d - 3);
    k.floor((4, z0, w - 5, z1), 0, |x, z| if x % 8 == 0 && z % 4 == 0 { CONCRETE_DARK } else { CONCRETE });
    for z in z0..=z1 { for x in [3, w - 4] { for y in 1..=9 { k.put(x, y, z, if z % 6 == 0 { STEEL_DARK } else if (3..=7).contains(&y) { WINDOW } else { BROWN_BRICK }); } } }
    let up = |x: i32| { let (c, span) = ((x - 3) as f32, (w - 7) as f32); let t = (c * 2.0 - span) / (span + 1.0); (14.0 * (1.0 - t * t).max(0.0).sqrt()).round() as i32 };
    k.barrel_vault((3, z0, w - 4, z1), false, 9, 14.0, |i, c| if i % 6 == 0 { STEEL_DARK } else if c % 9 == 0 { STEEL } else if hash01(k_seed(i, c), &[0]) < 0.05 { CORRUGATED } else { GLASS });
    for x in 4..=w - 5 {
        for y in 9..9 + up(x) {
            // the far end is closed with glass, the near one stands against the hall
            k.put(x, y, z1, if x % 6 == 0 || y % 5 == 0 { STEEL_DARK } else { GLASS });
            if y > 25 { k.put(x, y, z0, if x % 6 == 0 { STEEL_DARK } else { GLASS }); }
        }
    }
    let tracks = [13, 18, 31, 36, 49, 54];
    for (i, x) in tracks.into_iter().enumerate() {
        track(k, (x, -1, z0 + 4), false, z1 - z0 - 4);
        // where a train would not stop otherwise
        for c in 0..5 { k.put(x + c, 0, z0 + 3, CONCRETE); k.put(x + c, 1, z0 + 3, if c == 2 { st(NEON_RED, shape::WALL) } else { st(HAZARD, shape::SLAB) }); }
        // the tunnel at the other end
        for c in -1..=5 { for y in 0..=8 { let open = (0..5).contains(&c) && y < 7; k.put(x + c, y, z1 + 1, if open { BLACK_MARBLE } else { RUSTIC_DARK }); k.put(x + c, y, z1, if open { AIR } else { RUSTIC_DARK }); } }
        match i {
            1 | 4 => carriage(k, (x, 0, z0 + 6), false, 30, STEEL, if i == 1 { CLAD_BLUE } else { CLAD_RED }, 4),
            2 => {
                let late = k.r.f32();
                let b = rolling(false, 17, STEEL, STEEL_DARK);
                k.mover(v(x as f32 + 2.5, 0.5, z0 as f32 + 6.5), Motion::Slide { axis: 2, far: (z1 - z0 - 24) as f32, every: 96.0, rest: 0.34, late }, b);
            }
            _ => {}
        }
    }
    for (a, b) in platforms {
        for z in z0 + 4..z1 {
            for x in [a, b] { if (5..w - 5).contains(&x) { k.put(x, 0, z, TACTILE); } }
            let c = (a + b) / 2;
            match z % 12 {
                2 => { k.post(c, z, 1, 8, st(STEEL_DARK, shape::WALL)); for x in c - 3..=c + 3 { k.put(x, 7, z, st(STEEL_DARK, shape::BEAM_X)); } k.put(c - 2, 6, z, LANTERN); k.put(c + 2, 6, z, LANTERN); }
                6 => k.prop(p::BENCH, c as f32 + 0.5, 1.0, z as f32 + 0.5, if z % 24 == 6 { 1.0 } else { 3.0 }),
                9 => k.prop(if z % 24 == 9 { p::TRASH } else { p::CART }, c as f32 + 1.0, 1.0, z as f32 + 0.5, 1.0),
                _ => {}
            }
        }
    }
    for c in [cx - 18, cx - 6, cx + 6, cx + 18] { for x in c - 1..=c + 1 { k.put(x, 1, 36, AIR); } }
    k.focus(cx, 1, 24, N);
    // before the doors
    for x in [6, 12, w - 13, w - 7] { street_tree(k, x, 4, CURB); }
    lamps(k, &[(cx - 21, 3), (cx - 7, 3), (cx + 7, 3), (cx + 21, 3)], 0.0);
    k.entry(cx, 0);
    k.far([13, 0, 8], [w - 13, 30, 36], 0.0, LIMESTONE_BRICK, ROOF_PATINA, true);
    k.far([2, 0, 11], [w - 2, 14, 36], 0.0, LIMESTONE_BRICK, CONCRETE, true);
    k.far([3, 0, 36], [w - 3, 22, d - 2], 0.35, GLASS, STEEL_DARK, true);
    k.storeys = 2;
}
fn k_seed(i: i32, c: i32) -> u64 {
    (i as u64) << 16 ^ c as u64
}

/// The line on legs: what stands over the street is the platform, and a train that has just come in.
fn elevated(k: &mut Work) {
    k.sheet(24, 4);
    let (w, d) = (k.w, k.d);
    let deck = 8;
    flags(k, (0, 0, w - 1, d - 1), CONCRETE, PAVER_DARK, 5);
    // legs of riveted plate in pairs, braced, and girders along
    for x in (2..w - 1).step_by(6) {
        for z in [3, d - 4] {
            k.post(x, z, 1, deck - 2, STEEL_DARK);
            k.put(x, 1, z, CONCRETE);
            for s in [-1, 1] { k.put(x + s, deck - 2, z, st(STEEL_DARK, shape::STAIR_TOP + if s < 0 { E } else { W } as u16)); }
        }
        for z in 3..=d - 4 { k.put(x, deck - 1, z, STEEL_DARK); }
    }
    for x in 0..w { for z in [3, d - 4] { k.put(x, deck - 1, z, RIVETED); } }
    k.floor((0, 1, w - 1, d - 2), deck, |_, z| if (5..=d - 6).contains(&z) { st(GRATE, shape::SLAB_TOP) } else { GREY_WOOD });
    // two tracks in the middle, a platform on either side of them under a roof of its own
    for z in [5, 9] {
        for x in 0..w { for c in [1, 3] { k.put(x, deck + 1, z + c - 1, st(STEEL, shape::CARPET)); } if x % 3 == 0 { k.put(x, deck, z + 1, DARK_OAK); } }
    }
    for (z, edge, back) in [(1, 4, 1), (d - 5, d - 5, d - 2)] {
        for x in 0..w {
            for zz in z..=z + 3 { k.put(x, deck + 1, zz, if zz == edge { TACTILE } else { SPRUCE }); }
            // a wall of boards at the back of it, and a roof like a wing
            for y in deck + 2..=deck + 4 { k.put(x, y, back, if x % 6 == 2 { STEEL_DARK } else if y == deck + 2 { PANEL_DARK } else { pane(WINDOW) }); }
            for zz in z..=z + 3 { k.put(x, deck + 6, zz, st(CORRUGATED, if (zz + x) % 7 == 0 { shape::SLAB } else { shape::SLAB })); }
            if x % 6 == 2 { let q = if back == 1 { 2 } else { d - 3 }; for y in deck + 2..=deck + 5 { k.put(x, y, q, st(STEEL_DARK, shape::WALL)); } k.put(x, deck + 5, if back == 1 { 3 } else { d - 4 }, LANTERN); }
        }
        for x in (8..w - 4).step_by(13) { k.prop(p::BENCH, x as f32 + 0.5, deck as f32 + 2.0, (if back == 1 { 2 } else { d - 3 }) as f32 + 0.6, if back == 1 { 2.0 } else { 0.0 }); }
    }
    // the train: in, a while, and out again
    let b = rolling(true, 21, STEEL, CLAD_BLACK);
    k.mover(v(3.5, deck as f32 + 1.6, 6.5), Motion::Slide { axis: 0, far: (w - 26) as f32, every: 74.0, rest: 0.30, late: 0.1 }, b);
    // up from the street: one stair to either side, and a room with a window under it where one pays
    for (x, z, dir, landing) in [(6, 1, E, 1), (w - 7, d - 2, W, d - 2)] {
        for i in 0..deck + 1 {
            let px = if dir == E { x + i } else { x - i };
            for zz in [landing, if landing == 1 { 2 } else { d - 3 }] {
                k.put(px, 1 + i, zz, st(STEEL_DARK, shape::STAIR + dir as u16));
                if i > 0 { k.put(px, i, zz, st(STEEL_DARK, shape::STAIR_TOP + ((dir + 2) % 4) as u16)); }
                for h in 2..=4 { k.put(px, i + h, zz, AIR); }
            }
            k.put(px, 2 + i, landing, st(RAILING, shape::PLATE + if landing == 1 { N } else { S } as u16));
        }
    }
    let q = (w / 2 - 5, 5, w / 2 + 6, 11);
    k.walls(q, 1, 5, GLAZED_WHITE);
    k.floor(q, 0, |_, _| TILE_OCTAGON);
    k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, 5);
    k.floor(q, 6, |_, _| CONCRETE);
    for x in q.0 + 2..q.2 - 1 { if (x - w / 2).abs() > 1 { k.put(x, 2, q.1, pane(GLASS_SHOP)); k.put(x, 3, q.1, pane(GLASS_SHOP)); } }
    for x in q.0..=q.2 { k.put(x, 4, q.1 - 1, st(GLAZED_GREEN, shape::SLAB_TOP)); }
    k.door(w / 2, 1, q.1, N, DOOR_PANE);
    k.room("ticket", (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, 5);
    k.sign(w / 2, 4, q.1 - 1, N);
    lamps(k, &[(2, 1), (w - 3, 1)], 0.0);
    k.prop(p::MAILBOX, 20.5, 1.0, 1.5, 0.0);
    k.entry(w / 2, 1);
    k.far([0, 7, 1], [w, 15, d - 1], 0.0, STEEL_DARK, CORRUGATED, true);
}

/// Down under the street. There is always wind down there, and it always comes from the same side.
fn subway(k: &mut Work) {
    let deep = 15;
    k.sheet(9, deep + 3);
    let (w, d) = (k.w, k.d);
    flags(k, (0, 0, w - 1, d - 1), PAVER, PAVER_DARK, 5);
    // the hall under the pavement, and under that the platform between its two tracks
    let (a, b) = ((3, 3, w - 4, 13), (1, 2, w - 2, d - 3));
    let (y1, y2) = (-6, -deep);
    for (q, y, top) in [(b, y2, y2 + 7), (a, y1, -1)] {
        k.fill((q.0 - 1, y, q.1 - 1), (q.2 + 1, top, q.3 + 1), CONCRETE_DARK);
        k.hollow((q.0, q.1, q.2, q.3), y + 1, top - 1);
        k.walls((q.0 - 1, q.1 - 1, q.2 + 1, q.3 + 1), y + 1, top - 1, GLAZED_WHITE);
        k.walls((q.0 - 1, q.1 - 1, q.2 + 1, q.3 + 1), y + 4, y + 4, GLAZED_OXBLOOD);
    }
    k.floor(a, y1, |x, z| if (x + z) % 2 == 0 { TILE_OCTAGON } else { TILE_SLATE });
    k.floor(b, y2, |_, _| CONCRETE);
    for z in [b.1, b.3 - 4] { track(k, (b.0, y2 - 1, z), true, w - 2); for x in b.0..=b.2 { k.put(x, y2, if z == b.1 { z + 5 } else { z - 1 }, TACTILE); } }
    // the ends of it are black
    for x in [b.0 - 1, b.2 + 1] { for z in [b.1, b.3 - 4] { for c in 0..5 { for h in 0..=4 { k.put(x, y2 + h, z + c, BLACK_MARBLE); } } } }
    for x in (b.0 + 3..b.2).step_by(7) {
        for z in [b.1 + 6, b.3 - 6] { if b.1 + 6 < b.3 - 6 { k.post(x, z, y2 + 1, y2 + 6, st(GLAZED_GREEN, shape::WALL)); } }
        k.put(x + 3, y2 + 6, (b.1 + b.3) / 2, LAMP_TUBE);
        k.prop(p::BENCH, x as f32 + 3.5, y2 as f32 + 1.0, (b.1 + b.3) as f32 * 0.5 + 0.5, 0.0);
    }
    let t = rolling(true, 13, STEEL, CLAD_RED);
    k.mover(v(b.0 as f32 + 1.5, y2 as f32 + 0.2, b.1 as f32 + 2.5), Motion::Slide { axis: 0, far: (b.2 - b.0 - 14) as f32, every: 62.0, rest: 0.30, late: 0.0 }, t);
    // two kiosks on the pavement, a stair going down in each, and a broad one on from the hall
    for (x, dir) in [(4, E), (w - 5, W)] {
        let n = 6;
        for i in 0..n {
            let px = if dir == E { x + i } else { x - i };
            for z in 6..=8 {
                for h in 0..=3 { k.put(px, -i + h, z, AIR); }
                k.put(px, -i, z, st(CONCRETE, shape::STAIR + ((dir + 2) % 4) as u16));
                for h in y1..-i { k.put(px, h, z, CONCRETE); }
            }
            for z in [5, 9] { k.put(px, 1, z, st(GLAZED_GREEN, shape::CUBE)); k.put(px, 2, z, st(WROUGHT, shape::PANE)); k.put(px, 3, z, AIR); }
        }
        let end = if dir == E { x + n } else { x - n };
        for z in 5..=9 { k.put(end, 1, z, GLAZED_GREEN); k.put(end, 2, z, st(WROUGHT, shape::PANE)); }
        for i in 0..=n { let px = if dir == E { x + i } else { x - i }; for z in 5..=9 { k.put(px, 4, z, st(ROOF_PATINA, shape::SLAB)); } }
        for (px, z) in [(x, 5), (x, 9), (end, 5), (end, 9)] { k.post(px, z, 1, 3, st(STEEL_DARK, shape::WALL)); }
        for z in [4, 10] { k.post(x, z, 1, 2, st(STEEL_DARK, shape::THIN)); k.put(x, 3, z, st(LAMP, shape::WALL)); }
        // the hall is below the last step
        for z in 6..=8 { for h in y1 + 1..=-1 { if h <= -n + 3 { k.put(end, h, z, AIR); } } }
    }
    let (sx, sz) = (w / 2 - 2, a.3);
    for i in 0..(y1 - y2) {
        for c in 0..5 {
            let (px, pz) = (sx + c, sz - 1 - i);
            let y = y1 - i;
            if pz <= a.1 { break }
            for h in 1..=4 { if y + h <= y1 || i == 0 { k.put(px, y + h, pz, AIR); } }
            k.put(px, y, pz, st(CONCRETE, shape::STAIR + S as u16));
            for h in y2 + 1..y { if h < y - 1 { continue } k.put(px, h, pz, CONCRETE); }
        }
    }
    for c in [-1, 5] { for i in 0..(y1 - y2) { let pz = sz - 1 - i; if pz > a.1 { k.put(sx + c, y1 + 1, pz, st(BARS, shape::PANE)); } } }
    for c in -1..=5 { k.put(sx + c, y1 + 1, sz - (y1 - y2), st(BARS, shape::PANE)); }
    // gates, and somebody in a box of glass
    for z in a.1..=a.3 { if z % 2 == 0 { k.prop(p::ROPE_POST, 11.5, y1 as f32 + 1.0, z as f32 + 0.5, 1.0); } }
    k.bench(ST_DESK, w - 9, y1 + 1, a.1 + 1, S);
    k.put(w - 9, y1 + 4, a.1 + 1, LAMP_TUBE);
    for x in [8, w / 2, w - 9] { k.put(x, -2, 6, LAMP_TUBE); }
    k.place("ticket", a, y1 + 1);
    for x in [w / 2 - 6, w / 2 + 6] { street_tree(k, x, 17, CURB); k.prop(p::BENCH, x as f32 + 0.5, 1.0, 14.5, 0.0); }
    lamps(k, &[(w / 2, 2), (2, 19), (w - 3, 19)], 0.0);
    k.sign(w / 2, 3, 2, N);
    k.entry(w / 2, 1);
}

fn car_barn(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let body = (1, 6, w - 2, d - 2);
    built(k, Twist { body: Some(body), way: Some((Way::Mill as u8, 1)), plain: true, masses: Some(&|b: &mut Build| {
        b.levels(1, 0, 8, 3);
        b.wing(body, 0, 1);
        b.top(crate::civ::guild::roof::Form::Saw(6), body, 1, true, 0.0);
    }), ..Default::default() });
    // four doors, a track through each, a tram in most of them, and a pit under one
    let m = k.c.get(3, 3, 6);
    for (i, x) in [4, 13, 22, 31].into_iter().enumerate() {
        for c in 0..6 { for y in 1..=7 { k.put(x + c, y, 6, if arched(c - 2, y, 3, 5) && c < 6 { AIR } else { m }); k.put(x + c, y, 5, AIR); } }
        for z in 0..d - 3 { for c in [1, 3] { k.put(x + c, 0, z, TRAM_RAIL_Z); } }
        match i {
            0 | 3 => carriage(k, (x, 0, 14), false, 17, if i == 0 { CLAD_RED } else { GLAZED_GREEN }, PANEL_DARK, 4),
            1 => {
                for z in 14..30 { for c in 1..4 { for y in -2..=0 { k.put(x + c, y, z, AIR); } k.put(x + c, -3, z, CONCRETE); } }
                for s in 0..3 { for c in 1..4 { k.put(x + c, -s, 30 - 1 - s, st(CONCRETE, shape::STAIR + S as u16)); } }
                k.prop(p::TOOLBOX, x as f32 + 2.5, -2.0, 18.5, 1.0);
            }
            _ => {
                let b = rolling(false, 13, CLAD_WHITE, CLAD_RED);
                k.mover(v(x as f32 + 2.5, 0.5, 9.5), Motion::Slide { axis: 2, far: 18.0, every: 120.0, rest: 0.40, late: 0.2 }, b);
            }
        }
    }
    for (x, z) in [(11, 20), (11, 30), (w - 4, 12), (w - 4, 24)] { k.bench(ST_WORKBENCH, x, 1, z, if x < 20 { W } else { W }); }
    flags(k, (0, 0, w - 1, 5), PAVER_DARK, CONCRETE, 7);
    k.sign(w / 2 - 1, 7, 5, N);
    lamps(k, &[(1, 2), (w - 2, 2)], 0.0);
    k.entry(20, 0);
    k.place("enginebay", (2, 7, w - 3, d - 3), 1);
}

// ------------------------------------------------------------------ for the public

fn exchange(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let foot = (4, 8, w - 5, d - 3);
    built(k, Twist { body: Some(foot), way: Some((Way::Deco as u8, 30)), over: 62, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(30, 1, 7, 3);
        // the foot fills the plot, and then it goes back four times
        for (i, from, to) in [(0, 0, 5), (4, 5, 13), (7, 13, 20), (9, 20, 26), (12, 26, 30)] {
            b.wing((foot.0 + i, foot.1 + i, foot.2 - i, foot.3 - i), from, to);
        }
        // and at the corners of the lower part shafts stand up past it
        for (x, z) in [(foot.0 + 2, foot.1 + 2), (foot.2 - 8, foot.1 + 2), (foot.0 + 2, foot.3 - 8), (foot.2 - 8, foot.3 - 8)] { b.wing((x, z, x + 6, z + 6), 5, 8); }
    }), ..Default::default() });
    // a forecourt, with flags on it
    flags(k, (0, 0, w - 1, 7), PAVER, PAVER_DARK, 4);
    for x in [6, 14, w - 15, w - 7] { street_tree(k, x, 3, CURB); }
    for x in [w / 2 - 9, w / 2 + 9] {
        k.post(x, 5, 1, 12, st(STEEL, shape::THIN));
        k.mover(v(x as f32 + 0.5, 12.0, 5.5), Motion::Swing { axis: 1, far: 0.3, every: 3.7, late: x as f32 * 0.1 }, vec![([1, 0, 0], st(CLAD_BLUE, shape::PANE)), ([2, 0, 0], st(CLAD_BLUE, shape::PANE)), ([1, -1, 0], st(CLAD_RED, shape::PANE)), ([2, -1, 0], st(CLAD_RED, shape::PANE))]);
    }
    k.entry(w / 2, 0);
}

fn records(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let foot = (3, 9, w - 4, d - 3);
    let cx = w / 2;
    built(k, Twist { body: Some(foot), way: Some((Way::Hall as u8, 18)), over: 40, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(18, 2, 7, 3);
        // wide and low, then less, then a tower with shoulders; everything in it is in order
        b.wing(foot, 0, 4);
        b.wing((foot.0 + 6, foot.1 + 4, foot.2 - 6, foot.3 - 4), 4, 7);
        b.wing((foot.0 + 13, foot.1 + 8, foot.2 - 13, foot.3 - 8), 7, 10);
        b.wing((cx - 10, foot.1 + 11, cx + 10, foot.3 - 11), 10, 16);
        b.wing((cx - 7, foot.1 + 14, cx + 7, foot.3 - 14), 16, 18);
        for x in [foot.0, foot.2 - 6] { b.wing((x, foot.1, x + 6, foot.1 + 6), 4, 6); }
    }), ..Default::default() });
    flags(k, (0, 0, w - 1, 8), CONCRETE, CONCRETE_DARK, 5);
    for x in (6..w - 4).step_by(9) { if (x - cx).abs() > 7 { k.fill((x, 1, 3), (x + 1, 1, 4), BLACK_MARBLE); k.put(x, 2, 3, LAMP); } }
    // nobody has ever been seen to sit here
    for x in [cx - 12, cx + 12] { k.prop(p::BENCH, x as f32 + 0.5, 1.0, 6.5, 0.0); k.prop(p::TRASH, x as f32 + 2.5, 1.0, 6.5, 0.0); }
    k.entry(cx, 0);
}

fn city_hall(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let (body, cx) = ((3, 7, w - 4, d - 4), w / 2);
    built(k, Twist { body: Some(body), way: Some((Way::Hall as u8, 4)), over: 64, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(4, 2, 7, 4);
        b.wing(body, 0, 3);
        b.wing((cx - 13, body.1, cx + 13, body.3), 0, 4);
        // the tower over the middle of it, with a clock to every side
        let y = *b.sh.ys.last().expect("a floor");
        for i in 1..=7 { b.sh.ys.push(y + i * 5); }
        b.wing((cx - 5, body.1 + 8, cx + 5, body.1 + 18), 4, 9);
        b.wing((cx - 4, body.1 + 9, cx + 4, body.1 + 17), 9, 11);
    }), more: Some(&|b: &mut Build| {
        let m = b.m;
        let y = b.sh.ys[8] + 2;
        for (x, z, dir) in [(cx, body.1 + 7, N), (cx + 6, body.1 + 13, E), (cx, body.1 + 19, S), (cx - 6, body.1 + 13, W)] {
            let (dx, dz) = DIR[dir];
            b.k.dial((x - dx, y, z - dz), dir, 3, CONCRETE_WHITE, BRASS, BLACK_MARBLE);
            b.k.hands(v(x as f32 + 0.5 - dx as f32 * 0.4, y as f32 + 0.5, z as f32 + 0.5 - dz as f32 * 0.4), dir, 2, IRON);
        }
        // and what is on top of that is of copper, and green
        let top = b.sh.ys[11] + 1;
        b.k.dome(cx as f32, top, (body.1 + 13) as f32, 4.0, 5, ROOF_PATINA, None);
        b.k.drum(cx as f32, (body.1 + 13) as f32, 1.4, top + 5, top + 7, m.trim);
        b.k.cone(cx as f32, top + 8, (body.1 + 13) as f32, 2.0, 4, 1.0, ROOF_PATINA, Some(st(BRASS, shape::WALL)));
        for i in 0..6 { b.k.put(cx, top + 12 + i, body.1 + 13, st(BRASS, shape::THIN)); }
    }), ..Default::default() });
    flags(k, (0, 0, w - 1, 6), PAVER, PAVER_DARK, 5);
    for x in [5, 11, w - 12, w - 6] { street_tree(k, x, 3, CURB); }
    lamps(k, &[(cx - 6, 2), (cx + 6, 2)], 0.0);
    for x in [cx - 9, cx + 9] { k.fill((x - 1, 1, 4), (x + 1, 2, 5), RUSTIC_GREY); k.prop(p::STATUE, x as f32 + 0.5, 3.0, 5.0, 0.0); }
    k.entry(cx, 0);
}

// Nobody is brought to the cells through the waiting room: from the yard one comes to the booking desk, from there to the bars,
// and whoever works here goes round by the stairs. The public sees a hall, a counter with glass over it, and two doors.
const PRECINCT_0: &[&str] = &[
    "###==###==##DD##==###==####",
    "#rrrrrr#lllllllllll#iiiiii#",
    "=rrrrrr#lllllllllll#iiiiii=",
    "=rrrrrrDlllllllllllDiiiiii=",
    "#rrrrrr#lllllllllll#iiiiii#",
    "########CCCCCDCCCCC########",
    "#ss....#qqqqqqqqqqq#kkkkkk#",
    "#ss....#qqqqqqqqqqq#kkkkkk#",
    "#ss....Dqqqqqqqqqqq#kkkkkkD",
    "#ss....#qqqqqqqqqqqDkkkkkkD",
    "#ss....#qqqqqqqqqqq#kkkkkk#",
    "######D###############D####",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "#.........................#",
    "##h###h###h###h###h########",
];
const PRECINCT_1: &[&str] = &[
    "##==###==###==###==###==###",
    "#oooooo#pppppppppppppppppp#",
    "=oooooo#pppppppppppppppppp=",
    "=ooooooDpppppppppppppppppp=",
    "#oooooo#pppppppppppppppppp#",
    "########pppppppppppppppppp#",
    "#ss....Dpppppppppppppppppp#",
    "#ss....#pppppppppppppppppp=",
    "#ss....#pppppppppppppppppp=",
    "#ss....#########GG##GG#####",
    "#......#eeeeeee#uuuu#vvvvv#",
    "#......Xeeeeeee#uuuu#vvvvv#",
    "=......#eeeeeee#uuuu#vvvvv=",
    "=......#eeeeeee#uuuu#vvvvv=",
    "#......##########D#####D###",
    "#.........................#",
    "##==###==###==###==###==###",
];
const PRECINCT_2: &[&str] = &[
    "##==###==###==###==###==###",
    "#nnnnnnnnnnnn#aaaaaaaaaaaa#",
    "=nnnnnnnnnnnn#aaaaaaaaaaaa=",
    "=nnnnnnnnnnnn#aaaaaaaaaaaa=",
    "#nnnnnnnnnnnn#aaaaaaaaaaaa#",
    "####D############D#########",
    "#ss.......................#",
    "#ss.......................=",
    "#ss....#######X####D#######",
    "#ss....#wwwwwwwwww#mmmmmmm#",
    "#......#wwwwwwwwww#mmmmmmm=",
    "#......#wwwwwwwwww#mmmmmmm=",
    "#......####################",
    "=......Dzzzzzzzzzzzzzzzzzz#",
    "=......#zzzzzzzzzzzzzzzzzz=",
    "#......#zzzzzzzzzzzzzzzzzz#",
    "##==###==###==###==###==###",
];
const HQ_0: &[&str] = &[
    "###==##==###==##DDD##==###==##==###",
    "#rrrrr#rrrrr#lllllllllll#wwwwwwwww#",
    "=rrrrr#rrrrr#lllllllllll#wwwwwwwww=",
    "=rrrrr#rrrrr#lllllllllll#wwwwwwwww=",
    "#rrrrr#rrrrr#lllllllllll#wwwwwwwww#",
    "###D####D####lllllllllllDwwwwwwwww#",
    "#...........Dlllllllllll#wwwwwwwww#",
    "#...........#CCCCCDCCCCC###########",
    "#ss.........#qqqqqqqqqqq#kkkkkkkkk#",
    "#ss.........Dqqqqqqqqqqq#kkkkkkkkk#",
    "#ss.........#qqqqqqqqqqqDkkkkkkkkkD",
    "#ss.........#qqqqqqqqqqq#kkkkkkkkkD",
    "#ss.........#qqqqqqqqqqq#kkkkkkkkk#",
    "#######X###################X#######",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "#.................................#",
    "##h###h###h###h###h###h###h###h####",
];
const HQ_1: &[&str] = &[
    "##==###==###==###==###==###==###=##",
    "#pppppppppppppppp#pppppppppppppppp#",
    "=pppppppppppppppp#pppppppppppppppp=",
    "=pppppppppppppppp#pppppppppppppppp=",
    "#pppppppppppppppp#pppppppppppppppp#",
    "#pppppppppppppppp#pppppppppppppppp#",
    "#####D###############D#############",
    "#.................................#",
    "#ss...............................=",
    "#ss....########################...=",
    "#ss....#eeeeeeeee#uuuuu#vvvvvv#...#",
    "#ss....#eeeeeeeee#uuuuu#vvvvvv#...#",
    "#......Xeeeeeeeee#uuuuuDvvvvvvD...#",
    "=......#eeeeeeeee#uuuuu#vvvvvv#...=",
    "=......###########################=",
    "#.................................#",
    "#######D########D########D#########",
    "#ooooooooo#ooooooooo#ooooooooooooo#",
    "=ooooooooo#ooooooooo#ooooooooooooo=",
    "=ooooooooo#ooooooooo#ooooooooooooo=",
    "#ooooooooo#ooooooooo#ooooooooooooo#",
    "##==###==###==###==###==###==###=##",
];
const HQ_2: &[&str] = &[
    "##==###==###==###==###==###==###=##",
    "#bbbbbbbbbbbbbbbb#bbbbbbbbbbbbbbbb#",
    "=bbbbbbbbbbbbbbbb#bbbbbbbbbbbbbbbb=",
    "=bbbbbbbbbbbbbbbb#bbbbbbbbbbbbbbbb=",
    "#bbbbbbbbbbbbbbbb#bbbbbbbbbbbbbbbb#",
    "#bbbbbbbbbbbbbbbb#bbbbbbbbbbbbbbbb#",
    "#####D###############D#############",
    "#.................................#",
    "#ss...............................=",
    "#ss....#####X####X#######D#####...=",
    "#ss....#wwwwwwwww#fffff#mmmmmm#...#",
    "#ss....#wwwwwwwww#fffff#mmmmmm#...#",
    "#......#wwwwwwwww#fffff#mmmmmm#...#",
    "=......#wwwwwwwww#fffff#mmmmmm#...=",
    "=......###########################=",
    "#.................................#",
    "########D################D#########",
    "#zzzzzzzzzzzzzzzzz#nnnnnnnnnnnnnnn#",
    "=zzzzzzzzzzzzzzzzz#nnnnnnnnnnnnnnn=",
    "=zzzzzzzzzzzzzzzzz#nnnnnnnnnnnnnnn=",
    "#zzzzzzzzzzzzzzzzz#nnnnnnnnnnnnnnn#",
    "##==###==###==###==###==###==###=##",
];

/// What the letters in them are for.
const WATCH: &Rooms = &[
    ('r', "office"), ('i', "office"), ('q', "police"), ('k', "police"), ('p', "desks"), ('o', "office"), ('e', "strongroom"), ('u', "interrogation"), ('v', "interrogation"),
    ('n', "classroom"), ('a', "changing"), ('w', "armoury"), ('m', "messhall"), ('z', "signal"), ('b', "desks"), ('f', "gym"), ('l', "lobby"),
];

/// A house for the police: brick and concrete, glass where the public is, bars where it is not.
struct Station {
    /// where its plans begin, and how large the largest is
    at: (i32, i32),
    size: (i32, i32),
    /// how far back the upper storeys go
    deep: i32,
    plans: &'static [&'static [&'static str]],
    /// the middle of the door
    door: i32,
    stairs: (i32, i32),
    /// the doors to the yard, from the top of the plan
    gate: i32,
}
fn station(k: &mut Work, s: &Station) {
    let brick = [BRICK_LONG, BROWN_BRICK, DARK_BRICK, BRICK_LONG][(k.o.seed % 4) as usize];
    let m = Made { outer: brick, band: CONCRETE, inner: PLASTER_CREAM, floor: TILE_SLATE, hall: TILE_OCTAGON, slab: CONCRETE, glass: GLASS_DARK, door: DOOR_STEEL, front: DOOR_PANE };
    let ((x0, z0), (w, d)) = (s.at, s.size);
    let n = s.plans.len() as i32;
    k.footing((x0, z0, x0 + w - 1, z0 + d - 1), -1, CONCRETE_DARK);
    let ys: Vec<i32> = (0..=n).map(|f| if f == 0 { 0 } else { 6 + (f - 1) * 4 }).collect();
    for (f, p) in s.plans.iter().enumerate() {
        floors::storey(k, (x0, z0), ys[f], ys[f + 1] - ys[f] - 1, p, &m, WATCH);
    }
    for f in 0..n as usize - 1 {
        floors::stairs(k, (x0 + s.stairs.0 + 1, z0 + s.stairs.1), S, ys[f], ys[f + 1], CONCRETE, RAILING);
    }
    let top = ys[n as usize];
    // ---- outside: a stripe as wide as a hand is long round the whole of it, in the colour they wear
    for x in x0..x0 + w { for (z, far) in [(z0, true), (z0 + d - 1, false)] { if far { k.put(x, 5, z, CLAD_BLUE); } else { k.put(x, 7, z, st(CONCRETE, shape::SLAB)); } } }
    for z in z0..z0 + d { for x in [x0, x0 + w - 1] { k.put(x, 5, z, CLAD_BLUE); if z >= z0 + s.deep { k.put(x, 7, z, st(CONCRETE, shape::SLAB)); } } }
    // piers of brick between the windows, from the stripe to the roof, and a coping
    for x in (x0..x0 + w).step_by(5) { for y in 7..top { k.soft(x, y, z0 - 1, half(brick)); } }
    for x in x0..x0 + w { for z in [z0, z0 + s.deep - 1] { k.put(x, top + 1, z, brick); k.put(x, top + 2, z, st(CONCRETE, shape::SLAB)); } }
    for z in z0..z0 + s.deep { for x in [x0, x0 + w - 1] { k.put(x, top + 1, z, brick); k.put(x, top + 2, z, st(CONCRETE, shape::SLAB)); } }
    // the windows that somebody could reach from the street have bars before them
    for (b, row) in s.plans[0].iter().enumerate() {
        for (a, c) in row.chars().enumerate() {
            let (x, z) = (x0 + a as i32, z0 + b as i32);
            if c != '=' { continue }
            let (o, dir) = if b == 0 { ((0, -1), N) } else if a == 0 { ((-1, 0), W) } else { ((1, 0), E) };
            for y in 2..=3 { k.soft(x + o.0, y, z + o.1, st(BARS, shape::PLATE + ((dir + 2) % 4) as u16)); }
        }
    }
    // the way in: a slab on two posts, a board with what it is, a blue lamp to either side, and somebody looking down from each corner
    let c = s.door;
    for x in c - 4..=c + 4 { for z in z0 - 3..z0 { k.put(x, 4, z, CONCRETE); k.put(x, 5, z, if z == z0 - 3 { CLAD_BLUE } else { st(CONCRETE, shape::SLAB) }); } }
    for x in [c - 4, c + 4] { k.post(x, z0 - 3, 1, 3, st(STEEL_DARK, shape::WALL)); k.put(x + if x < c { -1 } else { 1 }, 3, z0 - 1, st(POLICE_LAMP, shape::WALL)); k.put(x, 1, z0 - 4, st(CONCRETE, shape::POST)); }
    for x in [c - 2, c + 2] { k.put(x, 3, z0 - 2, st(LAMP_TUBE, shape::CEIL)); }
    k.sign(c, 5, z0 - 4, N);
    for x in [x0, x0 + w - 1] { k.put(x, 4, z0 - 1, st(STEEL_DARK, shape::WALL)); }
    // ---- where whoever has been caught is kept: a row of cells on each side of a passage that can be seen from one end to the other
    let wall = GLAZED_WHITE;
    let (a, b) = (z0 + s.gate + 3, z0 + d - 2);
    let mid = (a + b) / 2;
    let long = x0 + w - 8;
    k.cells((x0 + 1, a, long, mid - 1), (1, 6), S, 3, wall);
    for z in a..=mid - 1 { for y in 1..=5 { k.put(long + 1, y, z, if z == mid - 1 { wall } else { wall }); } }
    k.cells((x0 + 1, mid + 2, x0 + w - 2, b), (1, 6), N, 3, wall);
    for x in (x0 + 4..x0 + w - 2).step_by(6) { k.put(x, 5, mid, st(LAMP_TUBE, shape::CEIL)); }
    k.prop(p::CHAIR, long as f32 + 2.5, 1.0, mid as f32 + 0.5, 3.0);
    // on the low roof over them, wire
    for z in z0 + s.deep..z0 + d { for x in [x0, x0 + w - 1] { k.put(x, 8, z, st(NETTING, shape::PANE)); } }
    for x in x0..x0 + w { k.put(x, 8, z0 + d - 1, st(NETTING, shape::PANE)); }
    // ---- on the roof: what cools it, and who it talks to
    for (x, z) in [(x0 + w / 3, z0 + 6), (x0 + w * 2 / 3, z0 + 9)] { k.fill((x, top + 1, z), (x + 2, top + 2, z + 1), VENT); k.put(x + 1, top + 3, z, st(STEEL_DARK, shape::SLAB)); }
    let (mx, mz) = (x0 + w - 5, z0 + 5);
    for h in 1..=14 { k.put(mx, top + h, mz, st(STEEL_DARK, if h < 6 { shape::WALL } else { shape::THIN })); if h % 4 == 0 { k.put(mx - 1, top + h, mz, st(STEEL_DARK, shape::BEAM_X)); k.put(mx + 1, top + h, mz, st(STEEL_DARK, shape::BEAM_X)); } }
    k.put(mx, top + 15, mz, st(NEON_RED, shape::WALL));
    k.prop(p::DISH, mx as f32 - 3.5, top as f32 + 1.0, mz as f32 + 2.5, 2.0);
    // ---- the yard: a wall with wire on it, a gate that runs on a rail, a roof before the door of the booking desk
    let (yx0, yx1, yz0, yz1) = (x0 + w, k.w - 2, z0, z0 + d - 1);
    k.floor((yx0, yz0, yx1, yz1), 0, |x, z| if z == yz0 + 1 { HAZARD } else if (x * 3 + z) % 13 == 0 { CONCRETE_DARK } else { ASPHALT });
    let fence = |k: &mut Work, x: i32, z: i32| { for y in 1..=4 { k.put(x, y, z, if y == 4 { CONCRETE } else { brick }); } k.put(x, 5, z, st(NETTING, shape::PANE)); };
    for z in yz0..=yz1 { fence(k, yx1, z); }
    for x in yx0..=yx1 { fence(k, x, yz1); if !(yx0 + 1..yx0 + 7).contains(&x) { fence(k, x, yz0); } }
    k.mover(v(yx0 as f32 + 1.5, 1.5, yz0 as f32 + 0.5), Motion::Slide { axis: 0, far: 3.0, every: 140.0, rest: 0.44, late: 0.0 }, (0i16..6).flat_map(|x| (0i16..4).map(move |h| ([x, h, 0], if h == 0 || h == 3 { st(STEEL_DARK, shape::BEAM_X) } else { st(BARS, shape::PANE) }))).collect());
    let gz = z0 + s.gate;
    for z in gz - 3..=gz + 3 { for x in yx0..yx0 + 6 { k.put(x, 5, z, if x == yx0 + 5 { CONCRETE } else { st(CORRUGATED, shape::SLAB) }); } }
    for z in [gz - 3, gz + 3] { k.post(yx0 + 5, z, 1, 4, st(STEEL_DARK, shape::WALL)); }
    k.put(yx0 + 2, 4, gz, LAMP_TUBE);
    k.put(yx0, 3, gz - 2, st(POLICE_LAMP, shape::WALL));
    for i in 0..3 { k.prop(p::BICYCLE, yx1 as f32 - 1.0, 1.0, (gz + 6 + i * 2) as f32, 1.0); }
    k.prop(p::CART, yx0 as f32 + 3.5, 1.0, yz1 as f32 - 3.5, 1.0);
    // two dogs, and nobody has ever seen them asleep
    for z in [yz1 - 4, yz1 - 2] { for y in 1..=2 { for x in yx1 - 3..yx1 { k.put(x, y, z + 1, if y == 1 { CONCRETE } else { AIR }); } } for x in yx1 - 3..yx1 { k.put(x, 2, z + 1, AIR); k.put(x, 1, z + 1, if x == yx1 - 3 { st(NETTING, shape::PANE) } else { AIR }); } }
    for (x, z) in [(yx1 - 1, yz0 + 3)] { k.post(x, z, 1, 9, st(STEEL_DARK, shape::WALL)); for a in -1..=1 { k.put(x + a, 10, z, if a == 0 { STEEL_DARK } else { LAMP }); } }
    // ---- and the pavement: posts that no cart gets past, a bench, a flag
    flags(k, (0, 0, k.w - 1, z0 - 1), CONCRETE, PAVER_DARK, 6);
    for x in (x0 + 1..x0 + w).step_by(4) { if (x - c).abs() > 5 { k.soft(x, 1, 1, st(CONCRETE, shape::POST)); } }
    let fx = x0 + 3;
    k.post(fx, 2, 1, 11, st(STEEL, shape::THIN));
    k.mover(v(fx as f32 + 0.5, 11.0, 2.5), Motion::Swing { axis: 1, far: 0.3, every: 3.9, late: 0.0 }, vec![([1, 0, 0], st(CLAD_BLUE, shape::PANE)), ([2, 0, 0], st(CLAD_BLUE, shape::PANE)), ([1, -1, 0], st(CONCRETE_WHITE, shape::PANE)), ([2, -1, 0], st(CONCRETE_WHITE, shape::PANE))]);
    k.prop(p::BENCH, x0 as f32 + w as f32 - 4.0, 1.0, z0 as f32 - 1.5, 0.0);
    k.prop(p::TRASH, x0 as f32 + w as f32 - 2.0, 1.0, z0 as f32 - 1.4, 0.0);
    lamps(k, &[(c - 7, 1), (c + 7, 1)], 0.0);
    // at the counter, and at the desk where one's pockets are emptied
    k.bench(ST_GUARD, c + 2, 1, z0 + s.plans[0].iter().position(|r| r.contains("CCC")).unwrap_or(5) as i32 + 1, N);
    k.entry(c, 0);
    k.storeys = n;
    k.far([x0, 0, z0], [x0 + w, top + 2, z0 + s.deep], 0.0, brick, CONCRETE, true);
    k.far([x0, 0, z0 + s.deep], [x0 + w, 8, z0 + d], 0.0, brick, CONCRETE, false);
}
fn precinct(k: &mut Work) {
    k.sheet(36, 4);
    station(k, &Station { at: (1, 5), size: (27, 23), deep: 17, plans: &[PRECINCT_0, PRECINCT_1, PRECINCT_2], door: 13, stairs: (1, 6), gate: 9 });
}
fn headquarters(k: &mut Work) {
    k.sheet(44, 4);
    station(k, &Station { at: (1, 5), size: (35, 25), deep: 22, plans: &[HQ_0, HQ_1, HQ_2, HQ_1, HQ_2], door: 18, stairs: (1, 8), gate: 11 });
}

fn general(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let body = (2, 6, w - 3, d - 3);
    built(k, Twist { body: Some(body), way: Some((Way::Prewar as u8, 8)), over: 30, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(8, 1, 5, 3);
        // a cross, so that every ward has light from two sides
        b.wing((body.0, body.1 + 12, body.2, body.1 + 23), 0, 6);
        b.wing((cx - 7, body.1, cx + 7, body.3), 0, 8);
        b.wing((body.0 + 4, body.1 + 4, body.2 - 4, body.3 - 4), 0, 1);
    }), more: Some(&|b: &mut Build| {
        // a white field with a cross on it, lit from inside, over the door and again on the roof
        let y = b.sh.ys[8] + 1;
        for a in -3..=3i32 { for h in 0..7 { let on = a.abs() <= 1 || (2..=4).contains(&h); b.k.put(cx + a, y + h, body.1, if on { CLAD_RED } else { LAMP }); b.k.put(cx + a, y + h, body.1 + 1, STEEL_DARK); } }
        for a in [-3, 3] { for h in 0..3 { b.k.put(cx + a, y + h, body.1 + 2, st(STEEL_DARK, shape::BEAM_Z)); } }
    }), ..Default::default() });
    flags(k, (0, 0, w - 1, 5), PAVER, PAVER_DARK, 5);
    // where they are brought in: a roof on posts that a wagon fits under, doors that open by themselves, lights
    let (x0, x1) = (w - 15, w - 3);
    k.floor((x0 - 1, 0, w - 1, 9), 0, |x, z| if z == 0 || x == x0 - 1 { CURB } else if (x + z) % 6 == 0 && z > 5 { HAZARD } else { ASPHALT });
    for (x, z) in [(x0, 2), (x1, 2), (x0, 7), (x1, 7)] { k.post(x, z, 1, 4, CONCRETE); }
    k.floor((x0 - 1, 1, x1 + 1, 8), 5, |_, _| CONCRETE);
    for x in x0 - 1..=x1 + 1 { k.put(x, 6, 1, CLAD_RED); k.put(x, 6, 8, st(CONCRETE, shape::SLAB)); }
    for x in (x0 + 2..x1).step_by(4) { k.put(x, 4, 4, LAMP_TUBE); }
    k.prop(p::STRETCHER, x0 as f32 + 3.5, 1.0, 6.0, 1.0);
    k.prop(p::IV_STAND, x0 as f32 + 5.5, 1.0, 7.0, 0.0);
    for x in [5, 11] { street_tree(k, x, 3, CURB); k.prop(p::BENCH, x as f32 + 3.0, 1.0, 4.5, 0.0); }
    lamps(k, &[(cx - 5, 2), (cx + 5, 2)], 0.0);
    k.entry(cx, 0);
}

// ------------------------------------------------------------------ works

/// Four stacks that one sees from everywhere, and under them what the lights are on for.
fn power(k: &mut Work) {
    k.sheet(64, 5);
    let (w, d) = (k.w, k.d);
    let brick = [DARK_BRICK, BROWN_BRICK, RED_BRICK][k.r.below(3)];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 7 + z * 3) % 11 == 0 { GRAVEL } else { CONCRETE_DARK });
    let (house, hall) = ((10, 15, 42, 43), (4, 4, 48, 15));
    // the boiler house: no windows but slits, piers from the ground to the top
    k.footing((house.0, house.1, house.2, house.3), 0, CONCRETE_DARK);
    k.walls(house, 1, 27, brick);
    k.hollow((house.0 + 1, house.1 + 1, house.2 - 1, house.3 - 1), 1, 27);
    k.floor(house, 28, |_, _| CONCRETE_DARK);
    k.walls(house, 29, 29, brick);
    for x in (house.0..=house.2).step_by(4) { for z in [house.1 - 1, house.3 + 1] { for y in 1..=27 { k.soft(x, y, z, st(brick, shape::CUBE)); } k.soft(x, 28, z, STONE_TRIM); } }
    for z in (house.1..=house.3).step_by(4) { for x in [house.0 - 1, house.2 + 1] { for y in 1..=27 { k.soft(x, y, z, brick); } k.soft(x, 28, z, STONE_TRIM); } }
    for (x, z) in (house.0 + 2..house.2).step_by(4).flat_map(|x| [(x, house.1), (x, house.3)]).chain((house.1 + 2..house.3).step_by(4).flat_map(|z| [(house.0, z), (house.2, z)])) { for y in 17..=25 { k.put(x, y, z, pane(WINDOW)); } }
    k.walls(house, 26, 26, DENTIL_DARK);
    // the stacks
    for (x, z) in [(house.0 - 3, house.1 + 1), (house.2 + 3, house.1 + 1), (house.0 - 3, house.3 - 1), (house.2 + 3, house.3 - 1)] {
        let (fx, fz) = (x as f32, z as f32);
        k.fill((x - 4, 1, z - 4), (x + 4, 21, z + 4), brick);
        k.walls((x - 4, z - 4, x + 4, z + 4), 22, 22, STONE_TRIM);
        for y in 22..=56 {
            let r = 3.3 - (y - 22) as f32 * 0.028;
            k.drum(fx, fz, r, y, y, if y > 52 { CONCRETE_DARK } else if (y - 22) % 11 == 10 { STONE_TRIM } else { LIMESTONE_BRICK });
        }
        k.ring(fx, fz, 1.2, 2.9, 57, STEEL_DARK);
        k.smoke(x, 58, z);
    }
    // the hall in front, where it is made: tall windows, three machines in a row, a crane over them
    k.footing(hall, 0, CONCRETE_DARK);
    k.floor(hall, 0, |x, z| if (x + z) % 2 == 0 { TILE_OCTAGON } else { TILE_SLATE });
    k.walls(hall, 1, 15, brick);
    k.hollow((hall.0 + 1, hall.1 + 1, hall.2 - 1, hall.3 - 1), 1, 15);
    k.walls(hall, 15, 15, DENTIL_DARK);
    k.roof(hall, 15, Roof::Saw, ROOF_ZINC, 0);
    let cx = (hall.0 + hall.2) / 2;
    for x in (hall.0 + 3..hall.2 - 2).step_by(6) {
        for a in 0..4 { for y in 3..=12 { if arched(a * 2 - 3, y, 4, 10) { k.put(x + a, y, hall.1, if a == 0 || a == 3 || y % 3 == 0 { pane(WINDOW) } else { pane(WINDOW) }); } } k.put(x + a, 2, hall.1 - 1, st(STONE_TRIM, shape::CEIL)); }
    }
    for x in cx - 2..=cx + 2 { for y in 1..=5 { k.put(x, y, hall.1, if y == 5 { STONE_TRIM } else { AIR }); } }
    for (x, l) in [(cx - 4, W), (cx + 3, E)] { for y in 1..=4 { for c in 0..2 { k.put(x + c, y, hall.1 - 1, st(STEEL_DARK, shape::PLATE + S as u16)); } } let _ = l; }
    for (i, x) in [hall.0 + 5, hall.0 + 19, hall.0 + 33].into_iter().enumerate() {
        // a cylinder on a bed of concrete, a smaller one behind it, pipes as thick as a man going under the floor
        let z = (hall.1 + hall.3) / 2 + 1;
        k.fill((x - 1, 1, z - 2), (x + 8, 1, z + 2), CONCRETE);
        for a in 0..9 {
            let r = [2.2, 2.2, 1.6, 2.4, 2.4, 2.4, 1.4, 1.9, 1.9][a as usize];
            for c in -3..=3 { for h in -3..=3 { if (c as f32).hypot(h as f32) <= r + 0.2 { let y = 3 + h; if y >= 2 { k.put(x + a, y, z + c, if a == 2 || a == 6 { STEEL_DARK } else if a < 2 { GLAZED_GREEN } else if h.abs() == 0 && c.abs() == 2 { GAUGES } else { GREEBLE_DARK }); } } } }
        }
        let at = v((x + 9) as f32 + 0.5, 3.5, z as f32 + 0.5);
        k.gear(at, 1, 0, 1.4, BRASS, STEEL_DARK);
        k.post(x + 4, z + 2, 5, 14, PIPES);
        k.bench(ST_GENERATOR, x + 3, 1, z - 3, N);
        if i == 1 { k.bench(ST_LEVER, x + 6, 1, z - 3, N); }
    }
    let crane = (hall.1 + 1..hall.3).flat_map(|z| [([0i16, 0i16, (z - hall.1 - 1) as i16], STEEL_DARK), ([1, 0, (z - hall.1 - 1) as i16], st(HAZARD, shape::SLAB))]).chain([([0, -1, 5], CHAIN), ([0, -2, 5], CHAIN), ([0, -3, 5], st(IRON, shape::WALL))]).collect();
    k.mover(v(hall.0 as f32 + 2.5, 13.5, hall.1 as f32 + 1.5), Motion::Slide { axis: 0, far: (hall.2 - hall.0 - 5) as f32, every: 110.0, rest: 0.22, late: 0.0 }, crane);
    for x in hall.0 + 1..hall.2 { for z in [hall.1 + 1, hall.3 - 1] { k.put(x, 12, z, st(RIVETED, shape::SLAB_TOP)); } }
    // through an arch into the house: two rows of fires, each as high as a house itself, a gallery along them
    for x in cx - 3..=cx + 3 { for y in 1..=7 { if arched(x - cx, y, 3, 4) { for z in [hall.3, house.1] { k.put(x, y, z, AIR); } } } }
    k.floor((house.0 + 1, house.1 + 1, house.2 - 1, house.3 - 1), 0, |x, z| if x % 4 == 0 || z % 4 == 0 { STEEL_DARK } else { TREAD_PLATE });
    for side in [W, E] {
        for z in [house.1 + 4, house.1 + 12, house.1 + 20] {
            let (a, b) = if side == W { (house.0 + 1, house.0 + 9) } else { (house.2 - 9, house.2 - 1) };
            k.fill((a, 1, z), (b, 15, z + 5), RIVETED);
            k.walls((a, z, b, z + 5), 8, 8, STEEL_DARK);
            k.fill((a + 2, 16, z + 1), (b - 2, 27, z + 4), GREEBLE_DARK);
            let f = if side == W { b } else { a };
            for c in [1, 4] { for y in 1..=3 { k.put(f, y, z + c, if y < 3 { EMBER } else { STEEL_DARK }); } k.put(f, 5, z + c, GAUGES); }
            for c in 0..6 { k.put(f, 12, z + c, PIPES); }
            k.bench(ST_LEVER, if side == W { f + 1 } else { f - 1 }, 1, z + 2, if side == W { E } else { W });
        }
    }
    let (ga, gb) = (house.0 + 10, house.2 - 10);
    for z in house.1 + 1..house.3 { for x in [ga, ga + 1, gb - 1, gb] { k.put(x, 7, z, st(GRATE, shape::SLAB_TOP)); } k.put(ga + 1, 8, z, st(RAILING, shape::PLATE + E as u16)); k.put(gb - 1, 8, z, st(RAILING, shape::PLATE + W as u16)); }
    for x in ga..=gb { k.put(x, 7, house.3 - 1, st(GRATE, shape::SLAB_TOP)); k.put(x, 8, house.3 - 1, AIR); if x > ga + 1 && x < gb - 1 { k.put(x, 8, house.3 - 2, st(RAILING, shape::PLATE + N as u16)); k.put(x, 7, house.3 - 2, st(GRATE, shape::SLAB_TOP)); } }
    k.ladder(cx, house.3 - 1, 1, 7, S);
    k.put(cx, 8, house.3 - 1, AIR);
    for z in [house.1 + 7, house.1 + 16] { k.hang(cx, 27, z, 9, LAMP_WARM); }
    // coal: a heap behind, a belt in a tin tunnel up to the top of the house
    for z in house.3 + 2..d { for x in 8..w - 14 { let h = (3.4 - ((x - 18) as f32 * 0.16).powi(2) - ((z - d + 2) as f32 * 0.5).powi(2)).max(0.0) as i32; for y in 1..=h { k.put(x, y, z, CINDER); } } }
    // and at the side what sends it away: coils in a row behind a fence, and a mast of lattice with the wires
    let x0 = w - 8;
    for z in (17..d - 6).step_by(7) {
        k.fill((x0 + 1, 1, z), (x0 + 4, 4, z + 3), GREEBLE_LIGHT);
        k.fill((x0 + 1, 5, z), (x0 + 4, 5, z + 3), st(STEEL, shape::SLAB));
        for c in 0..3 { k.put(x0 + 1 + c, 5, z + 1, st(BROWN_BRICK, shape::WALL)); k.put(x0 + 1 + c, 6, z + 1, st(COPPER, shape::THIN)); }
        for y in 1..=4 { for c in 0..4 { k.put(x0, y, z + c, st(FIN_STEEL, shape::CUBE)); } }
    }
    for z in 14..d - 1 { for x in [x0 - 1, w - 1] { if x == w - 1 || z % 1 == 0 && x != x0 - 1 { k.put(x, 1, z, st(NETTING, shape::PANE)); k.put(x, 2, z, st(NETTING, shape::PANE)); } } }
    for (x, z) in [(w - 4, 8)] {
        for (a, b) in [((x - 2, z - 2), (x + 2, z - 2)), ((x + 2, z - 2), (x + 2, z + 2)), ((x + 2, z + 2), (x - 2, z + 2)), ((x - 2, z + 2), (x - 2, z - 2))] { k.lattice(a, b, 1, 26, 5, st(STEEL_DARK, shape::WALL)); }
        for y in [18, 23] { for a in -3..=3 { k.put(x + a, y, z, STEEL_DARK); } for a in [-3, 3] { k.put(x + a, y - 1, z, st(BROWN_BRICK, shape::WALL)); } }
    }
    k.sign(cx, 7, hall.1 - 1, N);
    lamps(k, &[(cx - 7, 2), (cx + 7, 2)], 0.0);
    k.place("boiler", (hall.0 + 1, hall.1 + 1, hall.2 - 1, hall.3 - 1), 1);
    k.entry(cx, 0);
    k.far([10, 0, 15], [43, 29, 44], 0.0, brick, CONCRETE_DARK, false);
    k.far([4, 0, 4], [49, 18, 16], 0.0, brick, ROOF_ZINC, true);
    for (x, z) in [(house.0 - 3, house.1 + 1), (house.2 + 3, house.1 + 1), (house.0 - 3, house.3 - 1), (house.2 + 3, house.3 - 1)] { k.far([x - 4, 0, z - 4], [x + 5, 22, z + 5], 0.0, brick, STONE_TRIM, false); k.far([x - 3, 22, z - 3], [x + 4, 57, z + 4], 0.2, LIMESTONE_BRICK, CONCRETE_DARK, false); }
}

fn telephones(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let body = (4, 5, w - 5, d - 5);
    built(k, Twist { body: Some(body), way: Some((Way::Raw as u8, 9)), over: 40, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(9, 0, 6, 5);
        b.sh.sealed = true;
        b.wing(body, 0, 9);
        // six shafts on the outside of it, for what goes up and what comes down
        for (x, z) in [(body.0 + 2, body.1 - 2), (body.2 - 6, body.1 - 2), (body.0 + 2, body.3 - 1), (body.2 - 6, body.3 - 1)] { b.wing((x, z, x + 4, z + 3), if z < body.1 { 1 } else { 0 }, 9); }
    }), more: Some(&|b: &mut Build| {
        // there is not one window in it. In two places there are holes as high as a house, and behind them fans
        for f in 1..9 {
            for q in b.faces(f) {
                for u in 0..q.len {
                    for y in q.lo + 1..=q.hi { b.wall(&q, u, y, if f == 4 || f == 7 { if u % 2 == 0 { CONCRETE } else { VENT } } else if u % 3 == 1 { CONCRETE_RIB } else { BOARD_CONCRETE }); }
                    if u % 3 == 0 && f != 4 && f != 7 { for y in q.lo..=q.hi { b.bare(&q, u, y, 1); b.on(&q, u, y, half(CONCRETE)); } } else { for y in q.lo..=q.hi { b.bare(&q, u, y, 1); } }
                }
            }
        }
        let y = b.sh.ys[9] + 1;
        for (x, z, dir) in [(body.0 + 5, body.1 + 4, 0.0), (body.2 - 5, body.1 + 4, 1.0), (body.0 + 5, body.3 - 5, 2.0), (body.2 - 5, body.3 - 5, 3.0)] { b.k.fill((x - 1, y, z - 1), (x + 1, y, z + 1), CONCRETE_DARK); b.k.prop(p::DISH, x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5, dir); }
        let (cx, cz) = ((body.0 + body.2) / 2, (body.1 + body.3) / 2);
        for h in 0..22 { b.k.put(cx, y + h, cz, st(if h % 8 < 4 { CLAD_RED } else { CONCRETE_WHITE }, if h < 12 { shape::WALL } else { shape::POST })); }
        b.k.put(cx, y + 22, cz, st(NEON_RED, shape::WALL));
    }), ..Default::default() });
    flags(k, (0, 0, w - 1, 4), CONCRETE, CONCRETE_DARK, 6);
    for z in [1, 3] { for x in [2, w - 3] { k.put(x, 1, z, st(CONCRETE, shape::SLAB)); } }
    k.entry(w / 2, 0);
}

/// A skeleton of steel with floors in the lower half of it, and over it an arm that goes round.
fn site(k: &mut Work) {
    k.sheet(74, 5);
    let (w, d) = (k.w, k.d);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if hash01(x as u64 * 977 + z as u64, &[1]) < 0.3 { MUD } else { COARSE_DIRT });
    // a fence of boards with a gate in it
    for x in 0..w { for z in [0, d - 1] { if z == 0 && (x - 24).abs() <= 2 { continue } for y in 1..=3 { k.put(x, y, z, if x % 5 == 0 { st(STEEL_DARK, shape::CUBE) } else { CONCRETE }); } } }
    for z in 0..d { for x in [0, w - 1] { for y in 1..=3 { k.put(x, y, z, if z % 5 == 0 { st(STEEL_DARK, shape::CUBE) } else { CONCRETE }); } } }
    for x in 3..20 { if x % 5 != 0 { k.put(x, 2, 0, if (x / 5) % 2 == 0 { ROLLER_TAGGED } else { CONCRETE }); } }
    let (x0, z0, x1, z1) = (4, 8, 24, 28);
    let (slabs, top) = (6, 12);
    for f in 0..=top {
        let y = f * 4;
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (gx, gz) = ((x - x0) % 5 == 0, (z - z0) % 5 == 0);
                if gx && gz && f < top { for h in 1..=4 { k.put(x, y + h, z, if f < slabs - 1 { CONCRETE } else { RUST_PLATE }); } }
                if f == 0 { continue }
                let well = (x0 + 11..=x0 + 14).contains(&x) && (z0 + 6..=z0 + 14).contains(&z);
                if f <= slabs && !well { k.put(x, y, z, CONCRETE); } else if gx || gz { if !(well && !(gx && gz)) || f > slabs { k.put(x, y, z, if f <= slabs { CONCRETE } else { st(RUST_PLATE, if gx && gz { shape::CUBE } else if gx { shape::BEAM_Z } else { shape::BEAM_X }) }); } }
            }
        }
        // nets round the floors that are there, and steel sticking up out of the last
        if (1..=slabs).contains(&f) { k.rail((x0, z0, x1, z1), y + 1, st(NETTING, shape::PANE)); }
        if f == slabs { for (x, z) in [(x0 + 2, z0 + 2), (x1 - 3, z0 + 3), (x0 + 3, z1 - 2), (x1 - 2, z1 - 3)] { for a in 0..3 { k.put(x + a, y + 1, z, st(RUST_PLATE, shape::THIN)); k.put(x + a, y + 2, z, st(RUST_PLATE, shape::THIN)); } } }
    }
    // stairs of scaffolding up through the hole
    k.switchback((x0 + 12, z0 + 7), S, 4, 0, slabs * 4, GREY_WOOD, RAILING);
    // the crane stands beside it, and its arm goes round slowly over everything
    let (cx, cz) = (28, 15);
    k.fill((cx - 2, 0, cz - 2), (cx + 2, 1, cz + 2), CONCRETE);
    for (a, b) in [((cx - 1, cz - 1), (cx + 1, cz - 1)), ((cx + 1, cz - 1), (cx + 1, cz + 1)), ((cx + 1, cz + 1), (cx - 1, cz + 1)), ((cx - 1, cz + 1), (cx - 1, cz - 1))] { k.lattice(a, b, 2, 60, 3, st(PLASTER_YELLOW, shape::WALL)); }
    k.ladder(cx, cz, 2, 59, N);
    for z in cz - 1..=cz + 1 { for x in cx - 1..=cx + 1 { if (x, z) != (cx, cz) { k.put(x, 60, z, st(GRATE, shape::CUBE)); } } }
    let mut arm: Vec<([i16; 3], State)> = vec![];
    for a in -8i16..=24 {
        arm.push(([a, 0, 0], st(PLASTER_YELLOW, shape::CUBE)));
        if a % 2 == 0 { arm.push(([a, 1, 0], st(PLASTER_YELLOW, shape::WALL))); }
        arm.push(([a, 2, 0], st(PLASTER_YELLOW, shape::BEAM_X)));
    }
    for (a, h) in [(-8i16, -1i16), (-7, -1), (-6, -1), (-8, -2), (-7, -2), (-6, -2)] { arm.push(([a, h, 0], CONCRETE_DARK)); }
    for h in 3i16..=6 { arm.push(([0, h, 0], st(PLASTER_YELLOW, shape::WALL))); }
    arm.extend([([1, -1, 1], st(GLASS_DARK, shape::CUBE)), ([1, 0, 1], st(PLASTER_YELLOW, shape::SLAB))]);
    for h in 1i16..=14 { arm.push(([17, -h, 0], CHAIN)); }
    for a in 15i16..=19 { arm.push(([a, -15, 0], st(RUST_PLATE, shape::CUBE))); }
    k.mover(v(cx as f32 + 0.5, 62.5, cz as f32 + 0.5), Motion::Swing { axis: 1, far: 1.45, every: 150.0, late: 0.3 }, arm);
    k.put(cx, 61, cz, STEEL_DARK);
    // what stands about: two huts, one on the other, a drum that turns, sand, pipes, a bench
    for (y, m) in [(0, CLAD_BLUE), (4, CORRUGATED)] {
        let q = (w - 8, 20, w - 2, 30);
        k.walls(q, y + 1, y + 3, m);
        k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), y + 1, y + 3);
        k.floor(q, y, |_, _| GREY_WOOD);
        k.floor(q, y + 4, |_, _| m);
        for z in [q.1 + 2, q.3 - 3] { for c in 0..2 { k.put(q.0, y + 2, z + c, pane(WINDOW)); } }
        k.door(q.0, y + 1, (q.1 + q.3) / 2, W, DOOR_STEEL);
        k.room(if y == 0 { "workshop" } else { "office" }, (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), y + 1, y + 4);
    }
    k.flight((w - 9, 1, 30), N, 4, 1, GREY_WOOD, KEEP);
    for z in 24..=26 { k.put(w - 9, 4, z, st(GREY_WOOD, shape::SLAB_TOP)); k.put(w - 9, 5, z, AIR); k.put(w - 9, 6, z, AIR); }
    let drum: Vec<([i16; 3], State)> = (-1i16..=1).flat_map(|a| (-1i16..=1).flat_map(move |h| (-1i16..=1).map(move |c| ([a, h, c], if h.abs() == 1 && c.abs() == 1 { st(CONCRETE, shape::WALL) } else if (h + c) % 2 == 0 { PLASTER_YELLOW } else { CONCRETE })))).collect();
    k.mover(v(8.5, 2.5, 4.5), Motion::Spin { axis: 0, rate: 0.25 }, drum);
    for (x, z) in [(6, 4), (11, 4)] { k.put(x, 1, z, STEEL_DARK); k.put(x, 2, z, STEEL_DARK); }
    for z in 3..=6 { for x in 13..=17 { let h = 2 - (x - 15i32).abs().max((z - 4i32).abs()); for y in 1..=h { k.put(x, y, z, SAND); } } }
    for i in 0..3 { for x in 2..8 { k.put(x, 1, 31 - i, st(PIPES, shape::BEAM_X)); } }
    k.bench(ST_WORKBENCH, 20, 1, 3, N);
    k.bench(ST_SAW, 22, 1, 4, N);
    k.prop(p::CONE, 21.5, 1.0, 1.5, 0.0);
    k.prop(p::CONE, 27.5, 1.0, 1.5, 0.0);
    k.place("workshop", (2, 2, 22, 7), 1);
    k.sign(12, 3, 0, N);
    k.entry(24, 0);
    k.far([x0, 0, z0], [x1 + 1, 25, z1 + 1], 0.0, CONCRETE, CONCRETE, false);
    k.far([x0, 25, z0], [x1 + 1, 46, z1 + 1], 0.0, RUST_PLATE, RUST_PLATE, false);
    k.far([cx - 1, 0, cz - 1], [cx + 2, 62, cz + 2], 0.0, PLASTER_YELLOW, PLASTER_YELLOW, false);
    k.storeys = slabs;
}

/// Where the town ends and the boats begin: a hall on piles, three slips behind it, a boat in one of them and another on its way.
fn ferries(k: &mut Work) {
    k.sheet(40, 10);
    let (w, d) = (k.w, k.d);
    let c = w / 2;
    let q = (2, 6, w - 3, 23);
    let metal = [VERDIGRIS, STEEL_DARK, GLAZED_GREEN][k.r.below(3)];
    k.floor((0, 0, w - 1, 5), 0, |x, z| if z == 0 || x % 6 == 0 { PAVER_DARK } else { PAVER });
    // ---- the hall: on piles, a floor of boards, iron posts, glass from the sill to the eaves
    for z in (6..25).step_by(4) { for x in (3..w - 2).step_by(5) { for y in -10..0 { k.put(x, y, z, SPRUCE_LOG); } } }
    k.floor((0, 6, w - 1, 25), 0, |x, _| if x % 7 == 0 { DARK_OAK } else { GREY_WOOD });
    k.floor((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_OCTAGON } else { TILE_SLATE });
    for y in 1..=9 {
        for x in q.0..=q.2 { for z in [q.1, q.3] { let post = (x - c).rem_euclid(5) == 0; k.put(x, y, z, if post { metal } else if y == 1 { PANEL_DARK } else if y == 6 || y == 9 { metal } else { pane_to(WINDOW, if z == q.1 { N } else { S }) }); } }
        for z in q.1..=q.3 { for x in [q.0, q.2] { k.put(x, y, z, if (z - q.1) % 5 == 0 { metal } else if y == 1 { PANEL_DARK } else if y == 6 || y == 9 { metal } else { pane_to(WINDOW, if x == q.0 { W } else { E }) }); } }
    }
    k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, 9);
    k.barrel_vault((q.0, q.1, q.2, q.3), true, 9, 6.0, |i, e| if i % 5 == 2 { metal } else if (6..12).contains(&e) { GLASS } else { ROOF_PATINA });
    for x in [q.0, q.2] { for z in q.1 + 1..q.3 { let t = (z - q.1) as f32 * 2.0 / 17.0 - 1.0; for h in 1..(6.0 * (1.0 - t * t).max(0.0).sqrt()) as i32 { k.soft(x, 9 + h, z, if (z - q.1) % 4 == 0 { metal } else { GLASS }); } } }
    // the middle of it goes up: a gate one can see from the far bank, with a clock to both sides
    for z in [q.1 - 1, q.3 + 1] {
        for x in c - 6..=c + 6 { for y in 1..=15 { let a = (x - c).abs(); if a >= 4 && y < 15 - (a - 4) || y > 9 && a < 4 { k.put(x, y, z, if a == 4 || y == 10 || y == 15 { metal } else { ROOF_PATINA }); } } }
    }
    k.fill((c - 4, 16, q.1), (c + 4, 16, q.3), ROOF_PATINA);
    k.walls((c - 3, 12, c + 3, 18), 17, 25, metal);
    for y in 18..=20 { for (x, z) in [(c - 2, 12), (c, 12), (c + 2, 12), (c - 2, 18), (c, 18), (c + 2, 18)] { k.put(x, y, z, pane(WINDOW)); } }
    for (x, z, dir) in [(0.5, 11.9, 0.0), (0.5, 19.1, 2.0), (4.1, 15.5, 1.0), (-3.1, 15.5, 3.0)] { k.prop(p::TOWER_CLOCK, c as f32 + x, 21.6, z, dir); }
    k.roof((c - 3, 12, c + 3, 18), 25, Roof::Spire, ROOF_PATINA, 1);
    // in from the street by five doors, out to the boats by three
    for x in c - 2..=c + 2 { for y in 1..=3 { k.put(x, y, q.1 - 1, AIR); } if (x - c) % 2 == 0 { k.door(x, 1, q.1, N, DOOR_PANE); k.put(x, 3, q.1, pane(WINDOW)); } else { for y in 1..=3 { k.put(x, y, q.1, metal); } } }
    let slips = [c - 15, c, c + 15];
    for x in slips { for a in -2..=2 { for y in 1..=4 { k.put(x + a, y, q.3, if y == 4 || a.abs() == 2 { metal } else { AIR }); k.put(x + a, y, q.3 + 1, AIR); } } for a in -1..=1 { k.put(x + a, 5, q.3 + 1, st(LED_WHITE, shape::PANEL + N as u16)); } }
    // inside: pews back to back, a counter for the tickets with a window to each clerk, coffee, a board with the next boat
    for x in [c - 15, c - 10, c - 5, c + 5, c + 10, c + 15] { if (x - c).abs() > 3 { for z in [12, 13] { k.prop(p::PEW, x as f32 + 0.5, 1.0, z as f32 * 1.2 - 1.6, if z == 12 { 0.0 } else { 2.0 }); } } }
    for x in c + 9..=q.2 - 2 { if (x - c) % 3 == 1 { k.bench(ST_DESK, x, 1, q.1 + 3, S); } else { k.put(x, 1, q.1 + 3, PANEL_DARK); k.put(x, 2, q.1 + 3, st(BARS, shape::PANE)); k.put(x, 3, q.1 + 3, st(BARS, shape::PANE)); } k.put(x, 4, q.1 + 3, st(BRASS, shape::SLAB_TOP)); }
    for z in q.1 + 1..=q.1 + 2 { k.put(c + 8, 1, z, if z == q.1 + 1 { AIR } else { PANEL_DARK }); }
    k.room_from("cafe", (q.0 + 1, q.1 + 1, q.0 + 9, q.1 + 6), 1, 9, &[(q.0 + 9, q.1 + 6)]);
    for x in c - 5..=c + 5 { for y in 6..=8 { k.put(x, y, q.3 - 1, if (x - c).abs() == 5 { STEEL_DARK } else { SCREEN }); } }
    for x in [c - 12, c - 6, c + 6, c + 12] { k.hang(x, 14, 15, 5, LAMP_WARM); }
    k.place("ticket", (q.0 + 10, q.1 + 1, c + 7, q.3 - 1), 1);
    // ---- the slips: piers of planks between rows of piles, and at the head of each a bridge that is let down when a boat is in
    for x in [0, c - 8, c + 8, w - 1] {
        for z in 26..d {
            for a in -1..=1 { if (0..w).contains(&(x + a)) { k.put(x + a, 0, z, GREY_WOOD); } }
            if z % 4 == 0 { for a in [-2, 2] { if (0..w).contains(&(x + a)) { for y in -10..=2 { k.put(x + a, y, z, SPRUCE_LOG); } k.put(x + a, 3, z, st(CONCRETE_WHITE, shape::SLAB)); } } }
        }
        if (1..w - 1).contains(&x) { k.prop(p::STREET_LAMP, x as f32 + 0.5, 1.0, 40.5, 1.0); }
        k.put(x.clamp(1, w - 2), 1, d - 1, LANTERN);
    }
    for x in slips {
        for a in [-5, 5] { k.post(x + a, 26, 1, 10, STEEL_DARK); k.put(x + a, 11, 26, st(CONCRETE, shape::CUBE)); }
        for a in -5..=5 { k.put(x + a, 10, 26, STEEL_DARK); }
        for a in [-3, 3] { for y in 2..10 { k.put(x + a, y, 27, CHAIN); } }
        for z in 26..=29 { for a in -3..=3 { k.put(x + a, 0, z, if a.abs() == 3 { HAZARD } else { TREAD_PLATE }); } for a in [-3, 3] { k.put(x + a, 1, z, st(RAILING, shape::PLATE + if a < 0 { W } else { E } as u16)); } }
        for a in [-3, 3] { k.put(x + a, 1, 27, CHAIN); }
    }
    // ---- one boat lies in the middle slip, and one may go aboard
    ferry(k, c, 30, d - 31);
    let b = afloat(d - 38);
    k.mover(v(slips[2] as f32 + 0.5, 0.5, 31.5), Motion::Slide { axis: 2, far: 6.0, every: 130.0, rest: 0.30, late: 0.4 }, b);
    for x in [6, w - 7] { street_tree(k, x, 2, CURB); }
    lamps(k, &[(c - 6, 1), (c + 6, 1)], 0.0);
    k.prop(p::MAILBOX, c as f32 + 8.5, 1.0, 4.5, 0.0);
    k.sign(c, 11, q.1 - 2, N);
    k.entry(c, 0);
    k.far([q.0, 0, q.1], [q.2 + 1, 15, q.3 + 1], 0.25, GLASS, ROOF_PATINA, true);
    k.far([c - 3, 15, 12], [c + 4, 34, 19], 0.5, metal, ROOF_PATINA, false);
    k.far([c - 5, -1, 30], [c + 6, 9, d - 1], 0.0, CONCRETE_WHITE, CORTEN, true);
}
/// A boat with a bow at each end: nobody turns it round. `c` its middle, from `z0` on, so long.
fn ferry(k: &mut Work, c: i32, z0: i32, long: i32) {
    let half_ = |i: i32| -> i32 { let e = i.min(long - 1 - i); if e < 1 { 2 } else if e < 3 { 3 } else if e < 5 { 4 } else { 5 } };
    for i in 0..long {
        let (z, h) = (z0 + i, half_(i));
        for a in -h..=h {
            let side = a.abs() == h || i == 0 || i == long - 1;
            for y in -4..=-1 { if y > -4 || a.abs() < h { k.put(c + a, y, z, if y < -2 { PAINTED_RED } else if side { CLAD_BLACK } else { STEEL_DARK }); } }
            k.put(c + a, 0, z, if side { STEEL_DARK } else { SPRUCE });
        }
        let cabin = (5..long - 5).contains(&i);
        // the lower deck is a hall with benches along it, the upper one is open behind a rail, and has a wheel at either end
        for a in -h..=h {
            let wall = a.abs() == h;
            let end = i == 5 || i == long - 6;
            for y in 1..=3 {
                if cabin && (wall || end && a.abs() > 1) { k.put(c + a, y, z, if y == 2 && (i + a) % 4 != 0 { st(WINDOW, shape::PANE) } else { CLAD_WHITE }); } else if y == 1 && wall && !(i < 2 || i > long - 3) { k.put(c + a, 1, z, st(RAILING, shape::PANE)); } else if k.c.get(c + a, y, z) != KEEP { k.put(c + a, y, z, AIR); }
            }
            if cabin { k.put(c + a, 4, z, if wall { CONCRETE_WHITE } else { GREY_WOOD }); if wall || end { k.put(c + a, 5, z, st(RAILING, shape::PANE)); } }
        }
        if cabin && i % 4 == 2 { for a in [-3, 3] { k.prop(p::BENCH, (c + a) as f32 + 0.5, 1.0, z as f32 + 0.5, if a < 0 { 1.0 } else { 3.0 }); } }
        if cabin && i % 5 == 3 { k.put(c, 3, z, st(LAMP_WARM, shape::SLAB_TOP)); }
    }
    let mid = z0 + long / 2;
    k.flight((c + 2, 1, mid - 2), S, 4, 1, SPRUCE, KEEP);
    for z in mid - 2..=mid + 1 { k.put(c + 2, 4, z, AIR); k.put(c + 3, 5, z, st(RAILING, shape::PLATE + W as u16)); }
    k.put(c + 2, 4, mid + 1, st(SPRUCE, shape::STAIR + S as u16));
    for (z, dir) in [(z0 + 8, N), (z0 + long - 11, S)] {
        k.walls((c - 2, z, c + 2, z + 2), 5, 7, CLAD_WHITE);
        k.hollow((c - 1, z + 1, c + 1, z + 1), 5, 7);
        k.floor((c - 2, z, c + 2, z + 2), 8, |_, _| CORTEN);
        for a in -1..=1 { k.put(c + a, 6, if dir == N { z } else { z + 2 }, pane_to(GLASS_DARK, dir)); }
        k.door(c - 2, 5, z + 1, W, DOOR_WHITE);
        k.bench(ST_LEVER, c + 1, 5, z + 1, W);
    }
    for y in 5..=11 { for (a, b) in [(0, 0), (0, 1), (-1, 0), (-1, 1)] { k.put(c + a, y, mid + 3 + b, if y > 9 { CLAD_BLACK } else { CORTEN }); } }
    k.smoke(c, 12, mid + 3);
}
/// One that is under way: only what one sees of it.
fn afloat(long: i32) -> Vec<([i16; 3], State)> {
    let mut b = vec![];
    for i in 0..long {
        let e = i.min(long - 1 - i);
        let h: i32 = if e < 1 { 2 } else if e < 3 { 3 } else { 4 };
        for a in -h..=h {
            let side = a.abs() == h || e == 0;
            for y in -3i16..=0 { if side { b.push(([a as i16, y, i as i16], if y < -1 { PAINTED_RED } else { CLAD_BLACK })); } }
            b.push(([a as i16, 1, i as i16], if side { st(RAILING, shape::PANE) } else { st(SPRUCE, shape::CARPET) }));
            if e > 3 && a.abs() <= 3 {
                let wall = a.abs() == 3 || e == 4;
                for y in 1i16..=3 { if wall { b.push(([a as i16, y, i as i16], if y == 2 && (i + a) % 3 != 0 { GLASS_DARK } else { CLAD_WHITE })); } }
                b.push(([a as i16, 4, i as i16], CONCRETE_WHITE));
            }
        }
    }
    b.retain({ let mut seen = std::collections::HashSet::new(); move |q| seen.insert(q.0) });
    for a in -1i16..=1 { for y in 5i16..=6 { b.push(([a, y, 7], if y == 6 { GLASS_DARK } else { CLAD_WHITE })); } b.push(([a, 7, 7], CORTEN)); }
    for y in 5i16..=10 { b.push(([0, y, long as i16 / 2], if y > 8 { CLAD_BLACK } else { CORTEN })); }
    b
}

fn packing(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let body = (2, 7, w - 10, d - 3);
    built(k, Twist { body: Some(body), way: Some((Way::Mill as u8, 2)), over: 26, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(2, 1, 6, 4);
        b.sh.sealed = true;
        b.wing(body, 0, 2);
    }), ..Default::default() });
    // a platform as high as the bed of a wagon, doors that come down, a roof over all of it
    k.floor((0, 0, w - 1, 6), 0, |_, _| ASPHALT);
    for x in body.0..=body.2 { for z in 4..=6 { k.put(x, 1, z, CONCRETE); } k.put(x, 1, 4, HAZARD); k.put(x, 7, 5, st(CORRUGATED, shape::SLAB)); k.put(x, 7, 6, st(CORRUGATED, shape::SLAB)); k.put(x, 7, 4, st(CORRUGATED, shape::SLAB)); }
    for s in 0..1 { for x in body.0 + 1..=body.0 + 3 { k.put(x, 1 - s, 3, st(CONCRETE, shape::STAIR + S as u16)); } }
    for x in (body.0 + 7..body.2 - 3).step_by(7) { for c in 0..4 { for y in 2..=5 { k.put(x + c, y, body.1, if (x / 7) % 3 == 1 && y < 5 { st(GLASS_FROST, shape::PANEL + S as u16) } else { ROLLER }); } k.put(x + c, 6, body.1, STEEL_DARK); } k.put(x + 1, 6, 6, LAMP_TUBE); }
    // what is hung up goes along the wall on a rail, in at one end and out at the other
    let n = 6;
    for x in body.0..=body.2 { k.put(x, 6, 5, st(STEEL_DARK, shape::BEAM_X)); }
    for i in 0..n {
        k.carry(v(body.0 as f32 + 0.5, 5.4, 5.5), Motion::Belt { axis: 0, far: (body.2 - body.0) as f32, every: 54.0, late: i as f32 / n as f32 }, vec![([0, 0, 0], st(IRON, shape::THIN))], &[(p::HAM, [0.0, -1.0, 0.0], 1.0)]);
    }
    // it has to be cold inside: what it takes to do that stands beside it, and steams
    let (tx, tz) = (w - 5, 18);
    k.fill((tx - 4, 0, tz - 5), (tx + 4, 0, tz + 12), CONCRETE);
    for (z, r) in [(tz - 1, 3.4), (tz + 8, 3.4)] {
        for y in 1..=15 { let q = r - 0.9 * ((y as f32 / 15.0) * std::f32::consts::PI * 0.8).sin(); k.drum(tx as f32, z as f32, q, y, y, if y < 3 { STEEL_DARK } else { GREY_WOOD }); }
        k.smoke(tx, 16, z);
    }
    for y in 1..=10 { k.put(body.2 + 1, y, 30, PIPES); k.put(body.2 + 1, y, 32, PIPES); }
    for x in body.2 + 1..tx { k.put(x, 10, 30, st(PIPES, shape::BEAM_X)); }
    k.sign(body.0 + 2, 6, body.1 - 1, N);
    lamps(k, &[(1, 2), (w - 3, 2)], 0.0);
    k.prop(p::CART, w as f32 - 7.5, 1.0, 4.5, 1.0);
    k.entry(body.0 + 2, 0);
}

/// Twelve tubes of concrete full of wheat, and what lifts it.
fn silos(k: &mut Work) {
    k.sheet(54, 4);
    let (w, d) = (k.w, k.d);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z * 3) % 7 == 0 { GRAVEL } else { COARSE_DIRT });
    let high = 30;
    for i in 0..5 {
        for j in 0..2 {
            let (x, z) = (12 + i * 5, 6 + j * 6);
            for y in 0..=high { k.drum(x as f32, z as f32, 2.9, y, y, if (y + i * 7) % 13 == 5 { CONCRETE } else { CONCRETE_RIB }); }
            k.disc(x as f32, z as f32, 2.9, high + 1, CONCRETE);
        }
    }
    // the long house on top, where a belt goes from one to the next
    let q = (9, 6, 35, 12);
    k.walls(q, high + 2, high + 6, CORRUGATED);
    k.roof(q, high + 7, Roof::Gable, CORRUGATED, 0);
    for x in (q.0 + 2..q.2).step_by(4) { k.put(x, high + 4, q.1, pane(WINDOW)); k.put(x, high + 4, q.3, pane(WINDOW)); }
    // and the tower with the buckets
    let t = (1, 4, 9, 14);
    k.walls(t, 1, 44, CONCRETE);
    k.hollow((t.0 + 1, t.1 + 1, t.2 - 1, t.3 - 1), 1, 44);
    for z in [t.1, t.3] { for y in 1..=44 { for x in [t.0, t.2] { k.put(x, y, z, CONCRETE_DARK); } } }
    for y in (6..44).step_by(6) { k.floor((t.0 + 1, t.1 + 1, t.2 - 1, t.3 - 1), y, |_, _| GREY_WOOD); for z in [6, 12] { k.put(t.0, y + 3, z, pane(WINDOW)); } k.put(5, y + 3, t.1, pane(WINDOW)); }
    k.roof(t, 45, Roof::Gable, CORRUGATED, 0);
    k.ladder(t.2 - 1, 8, 1, 42, E);
    for y in (6..43).step_by(6) { k.put(t.2 - 1, y, 8, st(LADDER, E as u16)); }
    for i in 0..9 { let late = i as f32 / 9.0; k.mover(v(3.5, 1.5, 9.5), Motion::Belt { axis: 1, far: 40.0, every: 30.0, late }, vec![([0, 0, 0], st(IRON, shape::SLAB))]); }
    for y in (6..43).step_by(6) { k.put(3, y, 9, AIR); }
    k.strut((9, 44, 9), (12, 37, 9), st(PIPES, shape::WALL));
    for c in 0..3 { for y in 1..=4 { k.put(4 + c, y, t.1, AIR); } }
    k.door(4, 1, t.1, N, DOOR_STEEL);
    for y in 1..=4 { for x in [5, 6] { k.put(x, y, t.1, if y < 4 { ROLLER } else { CONCRETE_DARK }); } }
    k.put(4, 3, t.1, CONCRETE_DARK);
    k.put(4, 4, t.1, CONCRETE_DARK);
    k.room("granary", (t.0 + 1, t.1 + 1, t.2 - 1, t.3 - 1), 1, 5);
    k.bench(ST_LEVER, t.2 - 1, 1, t.3 - 2, W);
    k.hollow((3, 9, 3, 9), 1, 5);
    // a roof to load under, and a siding
    for x in 12..30 { for z in 0..3 { k.put(x, 6, z, st(CORRUGATED, shape::SLAB)); } }
    for x in [12, 20, 29] { k.post(x, 0, 1, 5, st(STEEL_DARK, shape::WALL)); }
    k.prop(p::CART, 15.5, 1.0, 1.5, 1.0);
    k.prop(p::SACK, 18.5, 1.0, 1.5, 0.0);
    k.prop(p::SACK, 19.3, 1.0, 1.8, 1.0);
    k.sign(5, 5, t.1 - 1, N);
    k.entry(4, 0);
    k.far([9, 0, 3], [36, high + 8, 16], 0.05, CONCRETE, CORRUGATED, false);
    k.far([1, 0, 4], [10, 48, 15], 0.0, CONCRETE, CORRUGATED, false);
}

// ------------------------------------------------------------------ for an evening

/// A bowl for everybody at once.
fn stadium(k: &mut Work) {
    k.sheet(44, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = ((w - 1) as f32 * 0.5, (d - 1) as f32 * 0.5);
    let far = |x: i32, z: i32| ((x as f32 - cx).abs() - 15.0).max(0.0).hypot(((z as f32 - cz).abs() - 19.0).max(0.0));
    let inside = |x: i32, z: i32| (x as f32 - cx).abs() <= 15.5 && (z as f32 - cz).abs() <= 19.5;
    for z in 0..d {
        for x in 0..w {
            let t = far(x, z);
            let turn = (z as f32 - cz).atan2(x as f32 - cx) / std::f32::consts::TAU;
            // four ways in, on the level, straight through under the seats
            let gate = (x as f32 - cx).abs() < 3.0 || (z as f32 - cz).abs() < 3.0;
            if inside(x, z) || t < 1.0 {
                let line = ((x as f32 - cx).abs() - 15.0).abs() < 0.6 && (z as f32 - cz).abs() < 19.6 || ((z as f32 - cz).abs() - 19.0).abs() < 0.6 && (x as f32 - cx).abs() < 15.6 || (z as f32 - cz).abs() < 0.6 || ((x as f32 - cx).hypot(z as f32 - cz) - 5.0).abs() < 0.5;
                k.put(x, 0, z, if line { CONCRETE_WHITE } else { GRASS });
                continue;
            }
            if t < 4.0 { k.put(x, 0, z, CINDER_RED); continue }
            if t > 25.5 { k.put(x, 0, z, if (x + z) % 7 == 0 { PAVER_DARK } else { PAVER }); continue }
            k.put(x, 0, z, CONCRETE);
            // lower seats, a walk all the way round, upper seats
            let (row, high) = if t < 12.0 { ((t - 4.0) as i32, 1.0 + (t - 4.0) * 0.62) } else if t < 15.0 { (-1, 6.0) } else { ((t - 15.0) as i32, 10.0 + (t - 15.0) * 1.0) };
            let (h, half_) = ((high * 2.0).round() as i32 / 2, (high * 2.0).round() as i32 % 2 == 1);
            let aisle = (turn * 28.0).rem_euclid(1.0) < 0.11;
            let wall = t > 24.4;
            if wall {
                // a skin of ribs, and light behind it
                let rib = (turn * 120.0).rem_euclid(1.0) < 0.4;
                for y in 1..=24 { k.put(x, y, z, if gate && y < 7 { AIR } else if rib { CONCRETE } else if y % 8 == 0 { CONCRETE_DARK } else if y > 8 { GLASS_DARK } else { CONCRETE_DARK }); }
                continue;
            }
            for y in 1..=h { k.put(x, y, z, if gate && y < 7 && (t < 24.5) { AIR } else if (14.9..17.0).contains(&t) && y < 10 && y > 6 { if t < 15.9 { CONCRETE_DARK } else { CONCRETE } } else if t > 12.0 && y < h - 1 && y > 1 { passage(t, y) } else { CONCRETE }); }
            if gate && h >= 7 { k.put(x, 7, z, CONCRETE); }
            if h > 0 && !(gate && h < 7) {
                if half_ { k.put(x, h + 1, z, st(CONCRETE, shape::SLAB)); }
                if row >= 0 && row % 2 == 0 && !aisle {
                    let up = h + 1 + half_ as i32;
                    let seat = [CLAD_BLUE, CLAD_BLUE, CLAD_RED, CLAD_WHITE][((turn * 8.0).floor() as i32).rem_euclid(4) as usize];
                    k.put(x, up, z, st(seat, shape::SLAB));
                }
            }
            if (14.9..15.9).contains(&t) { k.put(x, 11, z, st(RAILING, shape::PANE)); }
        }
    }
    // the roof: a ring of cloth on masts, open over the grass
    for z in 0..d { for x in 0..w { let t = far(x, z); if (13.0..25.2).contains(&t) && !inside(x, z) { let y = 25 + ((25.2 - t) * 0.22) as i32; k.put(x, y, z, st(if (t as i32) % 4 == 0 { STEEL } else { SAILCLOTH }, shape::SLAB)); } } }
    // lights at the four corners, a board at the far end
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, z) = ((cx + sx * 32.0) as i32, (cz + sz * 36.0) as i32);
        for (a, b) in [((x - 1, z - 1), (x + 1, z - 1)), ((x + 1, z - 1), (x + 1, z + 1)), ((x + 1, z + 1), (x - 1, z + 1)), ((x - 1, z + 1), (x - 1, z - 1))] { k.lattice(a, b, 1, 34, 4, st(STEEL, shape::WALL)); }
        for a in -3..=3 { for h in 0..4 { k.put(x + a, 35 + h, z, if h % 3 == 0 || a.abs() == 3 { STEEL_DARK } else { LAMP }); } }
    }
    let bz = d - 21;
    for x in cx as i32 - 9..=cx as i32 + 10 { for y in 15..=23 { let edge = y == 15 || y == 23 || x == cx as i32 - 9 || x == cx as i32 + 10; k.put(x, y, bz, if edge { STEEL_DARK } else { LED_WHITE }); k.put(x, y, bz + 1, STEEL_DARK); } }
    for x in [cx as i32 - 6, cx as i32 + 7] { for y in 8..15 { k.put(x, y, bz + 1, STEEL_DARK); } }
    for s in [-1, 1] { let z = (cz + s as f32 * 18.6).round() as i32; for x in [cx as i32 - 3, cx as i32 + 4] { k.post(x, z, 1, 3, st(CONCRETE_WHITE, shape::THIN)); } for x in cx as i32 - 3..=cx as i32 + 4 { k.put(x, 3, z, st(CONCRETE_WHITE, shape::BEAM_X)); } }
    // at the gates somebody tears tickets, and somebody sells what one eats
    let c = cx as i32;
    for x in [c - 2, c + 3] { k.prop(p::ROPE_POST, x as f32 + 0.5, 1.0, 3.5, 0.0); }
    for (x, b) in [(c - 6, ST_DESK), (c + 7, ST_STALL), (c - 9, ST_STALL)] { k.bench(b, x, 1, 1, N); k.put(x, 3, 1, st(AWNING_RED, shape::SLAB_TOP)); k.put(x, 1, 2, AIR); }
    k.sign(c, 9, 0, N);
    k.place("arena", (c - 14, cz as i32 - 18, c + 15, cz as i32 + 18), 1);
    k.focus(c, 1, cz as i32, N);
    k.entry(c, 0);
    k.far([4, 0, 4], [w - 4, 25, d - 4], 0.0, CONCRETE, SAILCLOTH, true);
}

/// Under the upper seats there is a passage all the way round.
fn passage(t: f32, y: i32) -> State {
    if y > 5 && t > 17.0 { CONCRETE_DARK } else { AIR }
}

/// Booths along the window, a counter along the other side, coffee.
fn diner(k: &mut Work) {
    k.sheet(14, 4);
    let (w, d) = (k.w, k.d);
    flags(k, (0, 0, w - 1, 3), CONCRETE, PAVER_DARK, 6);
    k.floor((0, 4, w - 1, d - 1), 0, |_, _| ASPHALT);
    let q = (2, 4, w - 3, 12);
    let on = |x: i32, z: i32| { let (a, b) = ((x - q.0).min(q.2 - x), (z - q.1).min(q.3 - z)); a >= 0 && b >= 0 && a + b >= 2 };
    for z in q.1..=q.3 {
        for x in q.0..=q.2 {
            if !on(x, z) { continue }
            let wall = DIR.iter().any(|(a, b)| !on(x + a, z + b));
            for y in -2..=0 { k.put(x, y, z, CONCRETE); }
            k.put(x, 1, z, if wall { STEEL } else { TILE_CHECK });
            for y in 2..=5 {
                // steel in flutes, a band of red, glass all round
                let s = if !wall { AIR } else if y == 2 { FIN_STEEL } else if y <= 4 { if (x - q.0) % 5 == 0 || z > q.1 + 5 && x != q.0 && x != q.2 { STEEL } else { st(GLASS, shape::PANE) } } else { CLAD_RED };
                k.put(x, y, z, s);
            }
            k.put(x, 6, z, if wall { STEEL } else { COFFER_WHITE });
            k.put(x, 7, z, if wall { st(STEEL, shape::SLAB) } else { st(STEEL, shape::CUBE) });
            if !wall && on(x - 1, z) && on(x + 1, z) && (z - q.1) > 1 && (q.3 - z) > 1 { k.put(x, 8, z, st(STEEL, shape::SLAB)); }
        }
    }
    for x in q.0 + 2..=q.2 - 2 { k.put(x, 6, q.1 - 1, st(NEON_BAR_AMBER, shape::CARPET)); }
    // in by the middle, two steps up
    let c = w / 2;
    for y in 2..=3 { k.put(c, y, q.1, AIR); }
    k.door(c, 2, q.1, N, DOOR_PANE);
    k.put(c, 4, q.1, CLAD_RED);
    for s in [-1, 1] { for y in 2..=5 { k.put(c + s, y, q.1, STEEL); } }
    k.put(c, 1, q.1 - 1, st(CONCRETE, shape::STAIR + S as u16));
    k.put(c, 5, q.1 - 1, st(STEEL, shape::SLAB_TOP));
    // booths by the window, the cloth on the tables red and white
    for x in [q.0 + 3, q.0 + 7, q.2 - 7, q.2 - 3] {
        if (x - c).abs() < 2 { continue }
        k.prop(p::BOOTH, x as f32 - 0.55, 2.0, q.1 as f32 + 1.9, 1.0);
        k.prop(p::BOOTH, x as f32 + 1.55, 2.0, q.1 as f32 + 1.9, 3.0);
        k.prop(p::TABLE, x as f32 + 0.5, 2.0, q.1 as f32 + 1.9, 1.0);
        for (a, t) in [(-0.1, p::MEAL), (0.2, p::MUG)] { k.prop(t, x as f32 + 0.5 + a, 2.0 + 25.0 / 32.0, q.1 as f32 + 1.8 + a, 0.0); }
    }
    // the counter, stools before it, and behind it everything that hisses
    let z = q.1 + 5;
    for x in q.0 + 3..=q.2 - 3 {
        if x == q.2 - 3 { continue }
        if x % 5 == 2 { k.bench(ST_ESPRESSO, x, 2, z, S); } else { k.put(x, 2, z, CLAD_RED); }
        if x % 5 != 2 { k.put(x, 3, z, st(STEEL, shape::CARPET)); }
        if x % 2 == 0 && x != c { k.prop(p::BAR_STOOL, x as f32 + 0.5, 2.0, z as f32 - 0.5, 2.0); }
    }
    k.bench(ST_REGISTER, c + 1, 2, z, N);
    for (i, x) in (q.0 + 3..q.2 - 2).enumerate() { let t = [p::COOKER, p::KITCHEN, p::SINK, p::FRIDGE, p::KITCHEN, p::KITCHEN][i % 6]; if i % 1 == 0 { k.prop(t, x as f32 + 0.5, 2.0, q.3 as f32 - 0.45, 0.0); } }
    k.bench(ST_STOVE, q.0 + 2, 2, q.3 - 1, N);
    for x in (q.0 + 4..q.2 - 2).step_by(5) { k.put(x, 5, z, st(LAMP_WARM, shape::SLAB_TOP)); k.put(x, 5, q.1 + 2, st(LAMP_WARM, shape::SLAB_TOP)); }
    k.prop(p::JUKEBOX, q.0 as f32 + 1.6, 2.0, q.1 as f32 + 3.6, 1.0);
    k.place("cafe", (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 2);
    // the sign: four letters on a post
    for y in 1..=11 { k.put(1, y, 2, st(STEEL_DARK, if y < 7 { shape::WALL } else { shape::CUBE })); }
    for (i, t) in [TUBE_E, TUBE_A, TUBE_T, TUBE_S].into_iter().enumerate() { k.put(1, 11 - i as i32, 1, st(t, shape::PANEL + S as u16)); }
    k.prop(p::TRASH, w as f32 - 1.5, 1.0, 3.5, 0.0);
    k.prop(p::BICYCLE, w as f32 - 4.0, 1.0, 2.5, 0.0);
    k.sign(c, 6, q.1 - 1, N);
    k.entry(c, 0);
}

fn pictures(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let body = (2, 4, w - 3, d - 3);
    let c = w / 2;
    k.sheet(34, 4);
    flags(k, (0, 0, w - 1, 3), PAVER_DARK, PAVER, 4);
    let skin = [GLAZED_OXBLOOD, LIMESTONE_BRICK, GLAZED_GREEN, BLACK_MARBLE][k.r.below(4)];
    // a box without windows, and a face put before it
    k.footing(body, 0, CONCRETE_DARK);
    k.walls(body, 1, 15, BROWN_BRICK);
    k.hollow((body.0 + 1, body.1 + 1, body.2 - 1, body.3 - 1), 1, 15);
    k.floor((body.0 + 1, body.1 + 1, body.2 - 1, body.3 - 1), 16, |_, _| CONCRETE_DARK);
    for z in (body.1 + 6..body.3).step_by(5) { for x in [body.0 - 1, body.2 + 1] { for y in 1..=15 { k.put(x, y, z, BROWN_BRICK); } } }
    for x in body.0..=body.2 {
        let a = (x - c).abs();
        let top = 20 - (a / 4) * 2;
        for y in 1..=top { k.put(x, y, body.1, if y < 5 { skin } else if a % 4 == 2 { STONE_TRIM } else if y > 7 && a % 4 != 2 && a < 8 { if y % 5 == 0 { skin } else { GLASS_AMBER } } else { skin }); }
        k.put(x, top + 1, body.1, st(STONE_TRIM, shape::SLAB));
        if a % 4 == 2 && a < 11 { for y in 8..=top { k.soft(x, y, body.1 - 1, half(STONE_TRIM)); } }
    }
    // the roof over the pavement with the name of what is on, and a thousand bulbs under it
    for x in body.0 + 1..=body.2 - 1 { for z in 1..=3 { k.put(x, 6, z, CLAD_BLACK); k.put(x, 5, z, if (x + z) % 2 == 0 { BULBS } else { LAMP_WARM }); k.put(x, 7, z, st(STEEL_DARK, shape::SLAB)); } }
    let on = [[PLATE_S, PLATE_I, PLATE_N, PLATE_N, PLATE_E, PLATE_R, PLATE_S], [PLATE_R, PLATE_E, PLATE_T, PLATE_A, PLATE_K, PLATE_E, PLATE_N], [PLATE_N, PLATE_O, PLATE_T, PLATE_S, PLATE_A, PLATE_N, PLATE_E], [PLATE_R, PLATE_A, PLATE_I, PLATE_N, PLATE_I, PLATE_N, PLATE_K]][k.r.below(4)];
    for (i, t) in on.into_iter().enumerate() { k.put(c + 3 - i as i32, 6, 0, st(t, shape::PANEL + S as u16)); }
    for x in body.0 + 1..=body.2 - 1 { k.put(x, 7, 0, st(NEON_BAR_AMBER, shape::CARPET)); }
    // the blade, and its name on that
    let name: &[Id] = [&[TUBE_A, TUBE_S, TUBE_T, TUBE_O, TUBE_R][..], &[TUBE_O, TUBE_R, TUBE_I, TUBE_O, TUBE_N], &[TUBE_K, TUBE_I, TUBE_N, TUBE_O], &[TUBE_S, TUBE_T, TUBE_A, TUBE_R]][k.r.below(4)];
    for y in 9..=10 + name.len() as i32 * 2 { for z in 1..=3 { k.put(c, y, z, if z == 1 { STEEL_DARK } else { CLAD_BLACK }); } k.put(c, y, 0, if y % 2 == 0 { st(BULBS, shape::PANEL + S as u16) } else { st(NEON_BAR_AMBER, shape::PANEL + S as u16) }); }
    for (i, t) in name.iter().enumerate() { let y = 9 + name.len() as i32 * 2 - i as i32 * 2; for (x, s) in [(c - 1, E), (c + 1, W)] { k.put(x, y, 2, st(*t, shape::PANEL + s as u16)); } }
    // a box of glass for whoever sells the tickets, doors on both sides of that
    for x in c - 1..=c + 1 { for y in 1..=3 { k.put(x, y, body.1, if y == 1 { PANEL_DARK } else { pane(GLASS_SHOP) }); } }
    k.bench(ST_DESK, c, 1, body.1 + 1, N);
    for x in [c - 4, c - 3, c + 3, c + 4] { k.door(x, 1, body.1, N, DOOR_PANE); k.put(x, 3, body.1, pane(GLASS_AMBER)); }
    for x in [body.0 + 2, body.2 - 2] { for y in 1..=3 { k.put(x, y, body.1, if y == 2 { AD_CAN } else { skin }); } }
    // the foyer, sweets, stairs up to the balcony; and the dark
    let fz = body.1 + 9;
    k.floor((body.0 + 1, body.1 + 1, body.2 - 1, fz - 1), 0, |x, z| if (x + z) % 2 == 0 { CARPET_RED } else { CARPET_RED });
    for x in body.0 + 1..body.2 { for y in 1..=15 { k.put(x, y, fz, if y < 5 { DAMASK_RED } else { DARK_BRICK }); } k.put(x, 6, fz - 1, AIR); }
    k.floor((body.0 + 1, body.1 + 1, body.2 - 1, fz - 1), 7, |_, _| COFFER_WHITE);
    for x in [c - 5, c + 5] { for y in 1..=3 { for a in 0..2 { k.put(x + a, y, fz, AIR); } } }
    for x in c - 2..=c + 2 { if x != c { k.put(x, 1, fz - 2, CLAD_RED); k.put(x, 2, fz - 2, st(GLASS, shape::PANE)); } }
    k.bench(ST_STALL, c, 1, fz - 2, N);
    for x in (body.0 + 4..body.2).step_by(6) { k.put(x, 6, body.1 + 4, LAMP_WARM); }
    let (a0, a1) = (fz + 1, body.3 - 1);
    k.floor((body.0 + 1, a0, body.2 - 1, a1), 0, |_, _| CARPET_RED);
    for z in a0..=a1 { for (x, s) in [(body.0 + 1, E), (body.2 - 1, W)] { for y in 1..=8 { if k.free(x, y, z) { k.put(x, y, z, st(DAMASK_RED, shape::PLATE + ((s + 2) % 4) as u16)); } } } if z % 6 == 0 { k.put(body.0 + 1, 5, z, LANTERN); k.put(body.2 - 1, 5, z, LANTERN); } }
    // rows of seats, each half a step higher than the one before it, two ways between
    for (i, z) in (a0 + 1..a1 - 7).rev().step_by(2).enumerate() {
        let h = (i as i32 / 2).min(3);
        for x in body.0 + 2..=body.2 - 2 {
            for y in 1..=h { for zz in z - 1..=z { k.put(x, y, zz, CARPET_BROWN); } }
            if (x - c).abs() != 5 && (x - c).abs() != 4 && x % 1 == 0 { k.prop(p::CHAIR, x as f32 + 0.5, h as f32 + 1.0, z as f32 + 0.5, 2.0); }
        }
    }
    for x in c - 8..=c + 8 { for y in 3..=12 { let edge = (x - c).abs() == 8 || y == 3 || y == 12; k.put(x, y, a1, if edge { BLACK_MARBLE } else { LED_WHITE }); } }
    for (x, s) in [(c - 9, 0), (c - 10, 1), (c + 9, 0), (c + 10, 1)] { for y in 1..=13 { let _ = s; if x > body.0 && x < body.2 { k.put(x, y, a1, st(DAMASK_RED, shape::CUBE)); } } }
    // somebody is up there with a lamp
    k.fill((c - 2, 9, fz + 1), (c + 2, 9, fz + 3), DARK_BRICK);
    k.put(c, 11, fz, pane(GLASS_AMBER));
    k.place("auditorium", (body.0 + 1, a0, body.2 - 1, a1), 1);
    k.focus(c, 1, a1 - 3, N);
    k.sign(c, 8, 0, N);
    k.entry(c - 3, 0);
    k.far([body.0, 0, body.1], [body.2 + 1, 17, body.3 + 1], 0.0, BROWN_BRICK, CONCRETE_DARK, false);
    k.far([c - 4, 0, 1], [c + 5, 22, body.1 + 1], 0.0, skin, STONE_TRIM, true);
}

/// Iron and glass over forty stalls.
fn galleria(k: &mut Work) {
    k.sheet(30, 4);
    let (w, d) = (k.w, k.d);
    let q = (2, 4, w - 3, d - 3);
    let c = w / 2;
    flags(k, (0, 0, w - 1, d - 1), PAVER_DARK, PAVER, 4);
    let brick = [RED_BRICK, BROWN_BRICK, BRICK_LONG][k.r.below(3)];
    k.floor((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 0, |x, z| if (x / 2 + z / 2) % 2 == 0 { TILE_SLATE } else { TILE_OCTAGON });
    // a wall of brick with an arch in every bay, and a door in every other one
    k.walls(q, 1, 9, brick);
    k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, 9);
    for (len, at) in [(q.2 - q.0, 0), (q.2 - q.0, 1), (q.3 - q.1, 2), (q.3 - q.1, 3)] {
        for i in 0..=len {
            let (x, z) = match at { 0 => (q.0 + i, q.1), 1 => (q.0 + i, q.3), 2 => (q.0, q.1 + i), _ => (q.2, q.1 + i) };
            let m = len / 2;
            let (bay, a) = ((i - m + 300 + 3) / 6 - 50, (i - m + 300 + 3) % 6 - 3);
            for y in 1..=7 { if arched(a, y, 2, 5) && i > 1 && i < len - 1 { k.put(x, y, z, if bay == 0 { if y > 4 { pane(GLASS_AMBER) } else { AIR } } else if y > 1 { st(WINDOW, shape::PANE) } else { brick }); } }
            if a == -3 { let (o, e) = match at { 0 => (0, -1), 1 => (0, 1), 2 => (-1, 0), _ => (1, 0) }; for y in 1..=9 { k.put(x + o, y, z + e, if y == 9 { STONE_TRIM } else { brick }); } }
            k.put(x, 10, z, STONE_TRIM);
        }
    }
    // three naves on thin columns, the middle one higher, all of it glass
    let (a, b) = (q.0 + 12, q.2 - 12);
    for z in (q.1 + 3..q.3).step_by(5) {
        for x in [a, b] { k.post(x, z, 1, 14, st(VERDIGRIS, shape::POST)); k.put(x, 1, z, STEEL_DARK); for s in [-1, 1] { k.put(x + s, 9, z, st(VERDIGRIS, shape::STAIR_TOP + if s < 0 { E } else { W } as u16)); } k.put(x, 7, z + 1, LANTERN); }
    }
    for z in q.1..=q.3 { for x in [a, b] { for y in 10..=14 { k.put(x, y, z, if y == 10 || y == 14 || (z - q.1) % 5 == 3 { VERDIGRIS } else { WINDOW }); } } }
    for (x0, x1, y, rise) in [(q.0, a, 10, 4.0), (b, q.2, 10, 4.0), (a, b, 14, 7.0)] {
        k.barrel_vault((x0, q.1, x1, q.3), false, y, rise, |i, e| if i % 5 == 3 || e % 6 == 0 { VERDIGRIS } else { GLASS });
        for z in [q.1, q.3] { let span = (x1 - x0) as f32; for x in x0 + 1..x1 { let t = ((x - x0) as f32 * 2.0 - span) / (span + 1.0); for h in 0..(rise * (1.0 - t * t).sqrt()).round() as i32 { k.soft(x, y + h, z, if (x - x0) % 4 == 0 { VERDIGRIS } else { GLASS }); } } }
    }
    // a clock over the way in
    for y in 11..=17 { for x in c - 3..=c + 3 { if arched(x - c, y, 3, 14) { k.put(x, y, q.1 - 1, STONE_TRIM); } } }
    k.prop(p::TOWER_CLOCK, c as f32 + 0.5, 12.5, q.1 as f32 - 1.1, 0.0);
    // stalls back to back in rows, each under a cloth of its own; between them room for two people with baskets
    let cloth = [AWNING_RED, AWNING_GREEN, AWNING_OCHRE, AWNING_INDIGO, SAILCLOTH];
    let wares: [&[u16]; 6] = [&[p::APPLE, p::FRUIT_BOWL, p::BASKET], &[p::FISH, p::FISH, p::FISH], &[p::BREAD, p::PIE, p::PASTRY], &[p::CHEESE, p::HAM, p::JAR], &[p::VASE, p::VASE, p::POT_PLANT], &[p::BOOK, p::CANDLES, p::TEAPOT]];
    for (i, x) in [q.0 + 4, q.0 + 9, a + 3, b - 6, b + 3, b + 8].into_iter().enumerate() {
        for (j, z) in (q.1 + 4..q.3 - 5).step_by(7).enumerate() {
            if (x - c).abs() < 3 { continue }
            let dir = if i % 2 == 0 { W } else { E };
            let (front, m, goods) = (if dir == W { x } else { x + 1 }, cloth[(i * 3 + j) % 5], wares[(i + j * 2) % 6]);
            for zz in z..z + 4 {
                if zz == z + 1 { k.bench(ST_STALL, front, 1, zz, dir); } else { k.put(front, 1, zz, SPRUCE); k.prop(goods[(zz - z) as usize % 3], front as f32 + 0.5, 2.0, zz as f32 + 0.5, k_turn(zz)); }
                for o in -1..=1 { k.put(front + if dir == W { o } else { -o }, 4, zz, st(m, if o < 0 { shape::SLAB } else { shape::SLAB_TOP })); }
            }
            for zz in [z, z + 3] { k.post(front, zz, 2, 3, st(STEEL_DARK, shape::THIN)); }
            k.prop(p::CRATE_S, (if dir == W { x + 2 } else { x - 1 }) as f32 + 0.5, 1.0, z as f32 + 2.5, 0.0);
        }
    }
    // tables down the middle, for whoever cannot wait
    for z in (q.1 + 8..q.3 - 5).step_by(6) { k.laid(p::TABLE, c as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0, p::CHAIR, &[N, S], &[p::MUG, p::PASTRY]); }
    k.place("market", (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1);
    lamps(k, &[(4, 2), (w - 5, 2)], 0.0);
    k.sign(c, 9, q.1 - 1, N);
    k.entry(c, 0);
    k.far([q.0, 0, q.1], [q.2 + 1, 12, q.3 + 1], 0.1, brick, GLASS, true);
    k.far([a, 12, q.1], [b + 1, 20, q.3 + 1], 0.4, GLASS, VERDIGRIS, true);
}
fn k_turn(z: i32) -> f32 {
    (z % 4) as f32
}

/// Three slabs round a yard, every door on a gallery, every gallery like the next.
fn estate(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let c = w / 2;
    let (x0, z0, x1, z1) = (2, 3, w - 3, d - 3);
    built(k, Twist { body: Some((x0, z0, x1, z1)), way: Some((Way::Raw as u8, 13)), over: 24, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(13, 0, 4, 3);
        b.wing((x0, z0, x1, z0 + 9), 0, 13);
        b.wing((x0, z0 + 9, x0 + 9, z1), 0, 9);
        b.wing((x1 - 9, z0 + 9, x1, z1), 0, 9);
        // the stairs, in towers that have no windows
        let y = b.sh.ys[13];
        b.sh.ys.push(y + 4);
        for x in [x0 + 10, x1 - 14] { b.wing((x, z0 + 9, x + 4, z0 + 13), 0, 14); }
    }), ..Default::default() });
    // the yard: what is left of a lawn, two swings, lines with washing on them, somebody's bench
    for z in z0 + 14..d { for x in x0 + 11..x1 - 10 { if k.free(x, 0, z) || k.c.get(x, 0, z) == GRASS { k.put(x, 0, z, if hash01(x as u64 * 131 + z as u64, &[7]) < 0.4 { COARSE_DIRT } else if (x - c).abs() < 2 { PAVER } else { GRASS }); } } }
    let z = z0 + 20;
    for x in [c - 6, c - 1] { k.post(x, z, 1, 3, st(STEEL_DARK, shape::WALL)); }
    for x in c - 6..=c - 1 { k.put(x, 4, z, st(STEEL_DARK, shape::BEAM_X)); }
    for x in [c - 5, c - 3] { k.mover(v(x as f32 + 0.5, 4.3, z as f32 + 0.5), Motion::Swing { axis: 0, far: 0.16, every: 2.7, late: x as f32 * 0.3 }, vec![([0, -1, 0], st(STEEL_DARK, shape::THIN)), ([0, -2, 0], st(STEEL_DARK, shape::THIN)), ([0, -3, 0], st(CLAD_RED, shape::SLAB))]); }
    for (x, z) in [(c + 3, z), (c + 3, z + 4), (c - 4, z + 7)] { k.prop(p::LAUNDRY, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0); }
    k.prop(p::BENCH, c as f32 + 5.5, 1.0, z as f32 + 9.5, 3.0);
    for x in [x0 + 12, x0 + 13, x1 - 12] { k.prop(p::TRASH, x as f32 + 0.5, 1.0, d as f32 - 4.5, 2.0); }
    flags(k, (0, 0, w - 1, 2), CONCRETE, PAVER_DARK, 6);
    lamps(k, &[(5, 1), (w - 6, 1)], 0.0);
}

/// Twelve rooms on two floors, every door on the gallery, and a light that says whether there is one left.
fn motel(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let long = (3, d - 12, w - 4, d - 4);
    let side = (w - 12, 8, w - 4, d - 4);
    built(k, Twist { body: Some((long.0, side.1, long.2, long.3)), way: Some((Way::Strip as u8, 2)), over: 16, plain: true, masses: Some(&|b: &mut Build| {
        b.levels(2, 0, 4, 3);
        b.wing(long, 0, 2);
        b.wing(side, 0, 2);
    }), more: Some(&|b: &mut Build| {
        let m = b.m;
        let y = b.sh.ys[1];
        // the gallery: a slab on posts along both wings, a rail, a roof
        for x in long.0..side.0 { for z in [long.1 - 2, long.1 - 1] { b.k.soft(x, y, z, CONCRETE); b.k.soft(x, y + 4, z, st(m.accent, shape::SLAB)); } if b.k.free(x, y + 1, long.1 - 2) { b.k.put(x, y + 1, long.1 - 2, st(RAILING, shape::PLATE + N as u16)); } }
        for x in (long.0..side.0).step_by(6) { for h in (1..y).chain(y + 1..y + 4) { b.k.put(x, h, long.1 - 2, st(STEEL_DARK, shape::WALL)); } }
        for i in 0..y { for z in [long.1 - 4, long.1 - 3] { b.k.put(long.0 + 2 + i, 1 + i, z, st(CONCRETE, shape::STAIR + E as u16)); for h in 2..=4 { if b.k.free(long.0 + 2 + i, i + h, z) { b.k.put(long.0 + 2 + i, i + h, z, AIR); } } } }
        for z in [long.1 - 4, long.1 - 3] { b.k.put(long.0 + 2 + y, y, z, CONCRETE); b.k.put(long.0 + 3 + y, y, z, CONCRETE); }
        b.k.put(long.0 + 2 + y, y + 1, long.1 - 2, AIR);
        b.k.put(long.0 + 3 + y, y + 1, long.1 - 2, AIR);
    }), ..Default::default() });
    // the yard: nobody drives in any more, and somebody has painted the bays again all the same
    for z in 0..long.1 { for x in 0..side.0 { if k.free(x, 0, z) || k.c.get(x, 0, z) == GRASS { k.put(x, 0, z, if z > long.1 - 8 && x % 5 == 0 { CONCRETE } else { ASPHALT }); } } }
    // a pool, with a little water in it
    let q = (8, 6, 16, 10);
    for z in q.1 - 1..=q.3 + 1 { for x in q.0 - 1..=q.2 + 1 { k.put(x, 0, z, CONCRETE); } }
    k.pool(q, 0, 2, TILE_TEAL);
    for x in [q.0 - 1, q.2 + 1] { k.prop(p::BENCH, x as f32 + 0.5, 1.0, 8.5, if x < q.0 { 1.0 } else { 3.0 }); }
    // the sign at the road
    for y in 1..=12 { k.put(3, y, 2, st(STEEL_DARK, if y < 8 { shape::WALL } else { shape::CUBE })); }
    for (i, t) in [TUBE_I, TUBE_N, TUBE_N].into_iter().enumerate() { k.put(3, 12 - i as i32, 1, st(t, shape::PANEL + S as u16)); }
    k.put(3, 9, 1, st(NEON_BAR_AMBER, shape::PANEL + S as u16));
    k.prop(p::VENDING, side.0 as f32 - 0.5, 1.0, 12.5, 3.0);
}

/// Six homes that came here on wheels.
fn trailers(k: &mut Work) {
    k.sheet(12, 3);
    let (w, d) = (k.w, k.d);
    let c = w / 2;
    for z in 0..d { for x in 0..w { let lane = (x - c).abs() <= 2; k.put(x, 0, z, if lane { GRAVEL } else if hash01(x as u64 * 313 + z as u64, &[3]) < 0.25 { COARSE_DIRT } else { GRASS }); } }
    let paint = [(CORRUGATED, CLAD_BLUE), (SIDING_WHITE, GLAZED_GREEN), (STEEL, CORTEN), (SIDING_PEELING, CLAD_RED), (CLAD_WHITE, BROWN_BRICK), (CORRUGATED_RUST, STEEL_DARK)];
    for i in 0..6 {
        let left = i % 2 == 0;
        let z = 3 + (i / 2) * 11;
        let (x0, x1) = if left { (3, c - 5) } else { (c + 5, w - 4) };
        let (m, band) = paint[(i as usize + k.o.seed as usize) % 6];
        let q = (x0, z, x1, z + 5);
        // on blocks, with a skirt of boards
        k.walls(q, 1, 1, band);
        k.floor((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, |_, _| GREY_WOOD);
        k.walls(q, 2, 4, m);
        k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 2, 4);
        k.floor((q.0 + 1, q.1, q.2 - 1, q.3), 5, |_, _| m);
        for zz in q.1..=q.3 { for x in [q.0, q.2] { k.put(x, 5, zz, st(m, shape::SLAB)); } }
        // the door is on the side of the lane, up two steps; a window in the end, two in the long wall
        let (face, dir) = if left { (x1, E) } else { (x0, W) };
        let out = if left { 1 } else { -1 };
        k.door(face, 2, z + 2, dir, DOOR_STEEL);
        for zz in z + 1..=z + 3 { k.put(face + out, 1, zz, GREY_WOOD); k.put(face + out * 2, 1, zz, st(GREY_WOOD, shape::STAIR + ((dir + 2) % 4) as u16)); }
        for zz in [z + 1, z + 3] { k.put(face + out, 2, zz, st(SPRUCE, shape::FENCE)); }
        k.put(face, 3, z + 4, pane_to(WINDOW, dir));
        for x in [x0 + 3, x0 + 4, x1 - 4, x1 - 3] { k.put(x, 3, q.1, pane(WINDOW)); k.put(x, 3, q.3, pane_to(WINDOW, S)); }
        k.room("flat", (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 2, 5);
        // round about it: a bottle of gas, a chair, what there is no room for inside
        k.fill((x0 + 1, 1, q.3 + 1), (x0 + 2, 1, q.3 + 1), st(STEEL, shape::WALL));
        k.prop([p::CHAIR, p::BICYCLE, p::BARREL, p::TRASH, p::LAUNDRY, p::CRATE_S][i as usize], (x0 + x1) as f32 * 0.5, 1.0, q.3 as f32 + 2.5, 2.0);
        if i == 3 { k.prop(p::LAUNDRY, x1 as f32 - 2.5, 1.0, q.3 as f32 + 2.5, 0.0); }
    }
    // the gate is two posts and a lamp; post boxes in a row
    for x in [c - 4, c + 4] { k.post(x, 0, 1, 4, st(SPRUCE_LOG, shape::WALL)); }
    for x in c - 4..=c + 4 { k.put(x, 5, 0, st(SPRUCE_LOG, shape::BEAM_X)); }
    k.put(c, 4, 0, LANTERN);
    k.sign(c, 5, 0, N);
    for x in [c + 5, c + 6] { k.prop(p::MAILBOX, x as f32 + 0.5, 1.0, 1.0, 0.0); }
    let t = k.native();
    k.tree(t, 4, 1, d - 3);
    k.entry(c, 0);
    k.far([3, 0, 3], [c - 4, 6, d - 4], 0.0, CORRUGATED, CORRUGATED, true);
    k.far([c + 5, 0, 3], [w - 3, 6, d - 4], 0.0, SIDING_WHITE, CORRUGATED, true);
}
/// A window set in a wall that looks to that side.
fn pane_to(m: Id, dir: usize) -> State {
    st(m, shape::PANEL + ((dir + 2) % 4) as u16)
}

/// A stalk of concrete with a room at the top of it, and over that what it is for.
fn broadcast(k: &mut Work) {
    k.sheet(138, 5);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d / 2 + 2);
    let (fx, fz) = (cx as f32, cz as f32);
    flags(k, (0, 0, w - 1, d - 1), PAVER, PAVER_DARK, 5);
    // at its foot a round house, all window
    for y in -3..=0 { k.disc(fx, fz, 10.0, y, CONCRETE); }
    k.disc(fx, fz, 9.0, 0, TERRAZZO);
    k.drum(fx, fz, 10.0, 1, 5, GLASS_DARK);
    k.about(fx, fz, 10.0, 20, 0.02, |c, x, z, _| for y in 1..=5 { c.put(x, y, z, CONCRETE); });
    k.disc(fx, fz, 11.0, 6, CONCRETE);
    k.ring(fx, fz, 9.6, 11.0, 7, st(CONCRETE, shape::SLAB));
    for z in cz - 9..=cz + 9 { for x in cx - 9..=cx + 9 { let q = (x as f32 - fx).hypot(z as f32 - fz); if q <= 8.6 { for y in 1..=5 { k.put(x, y, z, AIR); } } } }
    // the stalk: thicker where it stands, and hollow, with a stair in it
    let pod = 82;
    let r = |y: i32| 3.4 + 1.9 * (1.0 - y as f32 / 34.0).clamp(0.0, 1.0).powi(2);
    for y in 1..pod { k.drum(fx, fz, r(y), y, y, if y % 16 == 15 { CONCRETE_DARK } else { CONCRETE }); }
    for y in 1..=3 { for x in cx - 1..=cx + 1 { for z in cz - 6..=cz - 4 { if (x as f32 - fx).hypot(z as f32 - fz) >= r(y) - 1.4 { k.put(x, y, z, AIR); } } } }
    k.snail((fx, fz), (0.6, 2.4), (0, pod), 0.5, 6.0, CONCRETE, AIR);
    k.post(cx, cz, 1, pod, STEEL_DARK);
    for y in (8..pod - 4).step_by(8) { k.put(cx, y, cz, LAMP_TUBE); k.put(cx, y, cz - r(y).round() as i32, pane(GLASS_DARK)); }
    // the pod: a bowl, a round of windows that lean out, a deck over it
    for (i, q) in [4.2, 5.6, 7.0, 8.2].into_iter().enumerate() { k.disc(fx, fz, q, pod - 4 + i as i32, CONCRETE_DARK); k.drum(fx, fz, 3.0, pod - 4 + i as i32, pod - 4 + i as i32, CONCRETE); }
    k.disc(fx, fz, 8.8, pod, CONCRETE);
    for y in pod + 1..=pod + 4 { k.drum(fx, fz, 8.8 + (y - pod) as f32 * 0.25, y, y, if y == pod + 1 { STEEL_DARK } else { GLASS_DARK }); }
    k.disc(fx, fz, 9.8, pod + 5, STEEL_DARK);
    for z in cz - 2..=cz + 2 { for x in cx - 2..=cx + 2 { let q = (x as f32 - fx).hypot(z as f32 - fz); if q > 0.4 && q <= 2.5 { for y in pod - 4..=pod { if k.c.get(x, y, z) == CONCRETE_DARK || k.c.get(x, y, z) == CONCRETE && q < 2.4 { k.put(x, y, z, AIR); } } } } }
    k.snail((fx, fz), (0.6, 2.4), (pod - 6, pod), 0.5, 6.0, CONCRETE, AIR);
    for a in 0..10 { let t = a as f32 / 10.0 * std::f32::consts::TAU + 0.3; let (x, z) = (fx + t.cos() * 6.6, fz + t.sin() * 6.6); k.prop(if a % 2 == 0 { p::DESK } else { p::CHAIR }, x + 0.5, pod as f32 + 1.0, z + 0.5, ((a * 4 / 10) % 4) as f32); }
    for (x, z, s) in [(cx - 5, cz, E), (cx + 5, cz, W), (cx, cz + 5, N)] { k.bench(ST_TERMINAL, x, pod + 1, z, s); }
    k.put(cx, pod + 5, cz - 5, LAMP_TUBE);
    k.put(cx, pod + 5, cz + 4, LAMP_TUBE);
    for (q, y) in [(8.0, 6), (6.4, 7)] { k.disc(fx, fz, q, pod + y, CONCRETE_DARK); }
    for i in 0..6 { let t = i as f32 / 6.0 * std::f32::consts::TAU; k.prop(p::DISH, fx + t.cos() * 7.2 + 0.5, pod as f32 + 7.0, fz + t.sin() * 7.2 + 0.5, (i % 4) as f32); }
    // and the mast, in red and white, for as long as the sky lasts
    for y in pod + 8..135 {
        let h = y - pod - 8;
        let m = if (h / 7) % 2 == 0 { CLAD_RED } else { CONCRETE_WHITE };
        if h < 14 { k.drum(fx, fz, 1.4, y, y, m); } else { k.put(cx, y, cz, st(m, if h < 32 { shape::CUBE } else if h < 40 { shape::WALL } else { shape::POST })); }
        if h == 22 || h == 30 { for (a, b) in DIR { k.put(cx + a, y, cz + b, st(STEEL_DARK, shape::WALL)); } }
    }
    k.put(cx, 135, cz, st(NEON_RED, shape::CUBE));
    // the way in, a desk, whoever reads the news
    for x in cx - 1..=cx + 1 { for y in 1..=3 { k.put(x, y, cz - 10, if y == 3 || x != cx { pane(GLASS_SHOP) } else { AIR }); } }
    k.door(cx, 1, cz - 10, N, DOOR_GLASS);
    k.room_from("newsroom", (cx - 8, cz - 3, cx - 5, cz + 4), 1, 6, &[(cx - 5, cz - 3)]);
    k.room_from("signal", (cx + 5, cz - 3, cx + 8, cz + 4), 1, 6, &[(cx + 5, cz - 3)]);
    k.bench(ST_DESK, cx + 2, 1, cz - 7, N);
    k.sign(cx, 5, cz - 11, N);
    for x in [3, w - 4] { street_tree(k, x, 3, CURB); }
    lamps(k, &[(cx - 4, 1), (cx + 4, 1)], 0.0);
    k.entry(cx, 0);
    k.far([cx - 10, 0, cz - 10], [cx + 11, 7, cz + 11], 0.0, GLASS_DARK, CONCRETE, true);
    k.far([cx - 3, 0, cz - 3], [cx + 4, pod, cz + 4], 0.0, CONCRETE, CONCRETE, false);
    k.far([cx - 9, pod - 2, cz - 9], [cx + 10, pod + 7, cz + 10], 0.1, GLASS_DARK, CONCRETE_DARK, true);
    k.far([cx - 1, pod + 7, cz - 1], [cx + 2, 135, cz + 2], 0.4, CLAD_RED, CONCRETE_WHITE, false);
}
