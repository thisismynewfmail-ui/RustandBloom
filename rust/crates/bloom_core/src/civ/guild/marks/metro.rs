//! What Meridian has one of.
//!
//! Large things, and every one of them in use: trains come and go under glass, turbines turn, somebody is always being carried in at the back of the
//! hospital. They were built to do something for a great many people at once, by people who counted in millions, and nobody has ever counted again.
//! Stone as far as one can reach, glass as far as one can see. It is not their fault what that looks like after dark.

use super::*;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::guild::grand::{middle, raise, steps, Grand, Ground, Lid, Part, Sheet};
use crate::civ::guild::skin::{Crown, Skin};
use crate::civ::guild::Build;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use crate::rng::hash01;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::START, METRO;
    CENTRAL "central station" Mega (140, 168) 14 (1, 4) Open 7 "one:ticket" "", "ruler,stationmaster,guard*10,porter*14,attendant*10,waiter*12,clerk*12,seller*10,caretaker*6", STATION (0, 1) Crown central;
    EXCHANGE "the Exchange" Mega (98, 98) 58 (2, 4) Grand 8 "one:bankhall" "", "ruler,guard*14,banker*16,clerk*40,waiter*6,caretaker*8", BANK (0, 1) Crown exchange;
    RECORDS "department of records" Mega (122, 108) 30 (1, 4) Grand 7 "one:lobby" "", "ruler,guard*14,clerk*34,scribe*12,librarian*6,caretaker*8", LIBRARY (0, 1) Crown records;
    STADIUM "stadium" Mega (158, 164) 3 (1, 4) Open 6 "one:arena" "", "ruler,guard*12,gladiator*12,attendant*14,waiter*12,caretaker*8,medic*2", ARENA (0, 1) Crown stadium;
    CITY_HALL "city hall" Civic (112, 92) 15 (2, 4) Grand 7 "one:council" "", "mayor,clerk*14,guard*6,attendant*3,caretaker*5,librarian*2", TOWN_HALL (230, 3200) Centre city_hall;
    HEADQUARTERS "police headquarters" Civic (98, 86) 14 (1, 4) Grand 5 "one:police" "", "captain*3,guard*28,clerk*10,scientist*4,medic*2,caretaker*3", WATCH_HOUSE (420, 4200) Centre headquarters;
    PRECINCT "police precinct" Civic (66, 58) 5 (0, 4) Grand 5 "one:police" "", "captain,guard*12,clerk*3,medic", WATCH_HOUSE (120, 620) Inner precinct;
    GENERAL "general hospital" Civic (114, 100) 18 (1, 4) Grand 5 "one:reception" "", "surgeon*5,medic*16,nurse*24,scientist*3,clerk*5,caretaker*6,cook*3", HOSPITAL (220, 2800) Middle general;
    POWER "power station" Works (118, 104) 5 (0, 4) Open 8 "one:boiler" "", "engineer*12,labourer*14,foreman*3,mechanic*4", GENERATOR (180, 1900) Outer power;
    ELEVATED "elevated station" Works (74, 38) 3 (0, 4) Open 7 "one:ticket" "", "attendant*3,porter*2,seller*2", STATION (140, 620) Inner elevated;
    SUBWAY "subway station" Works (56, 42) 1 (0, 4) Open 4 "one:ticket" "", "attendant*3,guard*2", STATION (160, 560) Inner subway;
    DINER "diner" Table (48, 34) 1 (0, 4) Shop 6 "one:cafe" "", "waiter*5,cook*3", CAFE (60, 520) Inner diner;
    PICTURES "picture palace" Play (60, 90) 6 (1, 4) Grand 7 "one:auditorium" "", "seller*3,usher*6,actor*2,waiter*3", THEATRE (140, 1400) Inner pictures;
    CAR_BARN "tram depot" Works (104, 84) 3 (0, 4) Bay 8 "one:enginebay" "", "mechanic*8,labourer*6,foreman*2,clerk*2", GARAGE (160, 2000) Outer car_barn;
    GALLERIA "covered market" Shop (98, 88) 4 (0, 4) Open 7 "one:market" "", "seller*22,waiter*8,caretaker*3,guard*2", MARKET_HALL (150, 1500) Inner galleria;
    ESTATE "housing estate" Home (116, 98) 24 (0, 1) Blank 4 "hall:hall;flat" "", "caretaker*6", APARTMENTS (240, 900) Outer estate;
    TELEPHONES "telephone exchange" Civic (62, 60) 19 (0, 4) Blank 6 "one:signal" "", "engineer*8,attendant*12,guard*2", POST_OFFICE (200, 2600) Middle telephones;
    FERRIES "ferry terminal" Works (100, 130) 4 (0, 4) Open 7 "one:ticket" "", "clerk*6,sailor*12,porter*6,waiter*5,seller*4", WHARF (120, 1900) Quay ferries;
    SITE "tower under construction" Works (72, 68) 1 (0, 4) Open 4 "one:workshop" "", "labourer*14,foreman*3,engineer*2", WAREHOUSE (240, 1500) Middle site;
    PACKING "packing house" Works (98, 86) 5 (0, 4) Bay 7 "one:butcher" "", "butcher*14,labourer*12,foreman*3,clerk*2,guard*2", BUTCHER (160, 2000) Outer packing;
    SILOS "grain elevator" Farm (96, 50) 2 (0, 4) Bay 6 "one:granary" "", "porter*8,farmhand*6,foreman", GRANARY (110, 1500) Outer silos;
    MOTEL "motel" Table (88, 70) 2 (0, 3) House 4 "one:lobby" "", "landlord,waiter*5,cook*2,caretaker*2", INN (90, 1400) Outer motel;
    TRAILERS "trailer court" Home (92, 78) 1 (0, 1) Blank 3 "one:flat" "", "landlord,caretaker", LODGING (80, 620) Outer trailers;
    BROADCAST "broadcasting tower" Works (70, 66) 5 (1, 4) Grand 5 "one:newsroom" "", "engineer*6,reporter*8,clerk*3,minstrel*3,guard*2", RADIO_MAST (200, 3000) Middle broadcast;
}

// ---- what they build walls of
const LIME: Skin = Skin::Piers { stone: LIMESTONE_BRICK, panel: VERDIGRIS, glass: GLASS_DARK };
const GREY: Skin = Skin::Piers { stone: ASHLAR_GREY, panel: STEEL_DARK, glass: GLASS_DARK };
const WHITE: Skin = Skin::Piers { stone: GLAZED_WHITE, panel: GLAZED_GREEN, glass: GLASS_BLUE };
const REDBRICK: Skin = Skin::Brick { wall: RED_BRICK, stone: LIMESTONE_BRICK, glass: WINDOW };
const DARKBRICK: Skin = Skin::Brick { wall: DARK_BRICK, stone: CONCRETE, glass: PANES };
const BROWNBRICK: Skin = Skin::Brick { wall: BROWN_BRICK, stone: LIMESTONE_BRICK, glass: WINDOW };
const RAW: Skin = Skin::Net { frame: BOARD_CONCRETE, glass: GLASS_DARK };
const BLUE: Skin = Skin::Curtain { glass: GLASS_BLUE, post: STEEL, band: CLAD_WHITE, every: 4 };
const SICKROOMS: Skin = Skin::Ribbon { wall: CLAD_WHITE, glass: GLASS_BLUE };
const LOUVRES: Skin = Skin::Plant { wall: GREEBLE_LIGHT };

/// A wall to each step of a tower that steps back, louvres under each step, and something on the top of it.
fn tower(b: &mut Build, q: (i32, i32, i32, i32), v: &[(i32, i32)], skins: &[Skin], top: Crown) {
    let parts = steps(q, v);
    for (i, (f0, f1, r)) in parts.iter().enumerate() {
        b.clothe(*r, (*f0).max(1), *f1, skins[i % skins.len()]);
        // a course of something paler where it steps
        let y = b.level(*f1);
        for x in r.0 - 1..=r.2 + 1 { for z in [r.1 - 1, r.3 + 1] { if b.k.c.inside(x, y, z) && b.outside(x, y, z) { b.k.put(x, y, z, LIMESTONE_BRICK); } } }
        for z in r.1 - 1..=r.3 + 1 { for x in [r.0 - 1, r.2 + 1] { if b.k.c.inside(x, y, z) && b.outside(x, y, z) { b.k.put(x, y, z, LIMESTONE_BRICK); } } }
    }
    let (_, n, r) = parts[parts.len() - 1];
    b.crown(r, n, top);
}
fn all(b: &mut Build, of: Vec<(i32, i32, i32, i32)>, f0: i32, n: i32, s: Skin) { for q in of { b.clothe(q, f0, n, s); } }

// ------------------------------------------------------------------ trains

const CENTRAL_T: &[(i32, i32)] = &[(8, 0), (6, 3)];
const CENTRAL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[26, 18, 44, 18, 26], rows: &[24, 40, 16, 78], plan: &["TWGWT", "WWHWW", "OCCCO", "OSSSO"] }],
    parts: &[
        ('T', Steps(CENTRAL_T, "hall:lobby;offices+store", "hall:hall;guestroom+bath+guestroom+office", Flat)),
        ('G', Hall(6, "one:lobby", Flat)),
        ('H', Hall(6, "one:ticket", Vault)),
        ('W', Rooms(6, "one:general", "hall:hall;offices+lounge+office", Flat)),
        ('C', Hall(3, "one:foodcourt", Flat)),
        ('O', Rooms(3, "hall:hall;sorting+store+messhall+toilets+workshop", "hall:hall;office+dorm+store", Flat)),
        ('S', Court(Open)),
    ],
    high: (1, 7, 4),
    way: Some(5),
};
fn central(k: &mut Work) {
    raise(k, &CENTRAL_G, &|b, l| {
        for q in l.each('T') { tower(b, q, CENTRAL_T, &[LIME], Crown::Steps(LIMESTONE_BRICK, GLASS_AMBER)); }
        all(b, l.each('W'), 1, 6, LIME);
        all(b, l.each('O'), 0, 3, Skin::Brick { wall: BROWN_BRICK, stone: LIMESTONE_BRICK, glass: PANES });
        // over the doors a clock as high as two men, with somebody carved on either side who has been waiting longest
        let g = l.of('G');
        let (x, y) = (middle(g).0, b.level(4) + 2);
        for a in -9..=9i32 { for h in -6..=7i32 { if a.abs() + h.max(0) < 12 && b.outside(x + a, y + h, g.1 - 1) { b.k.put(x + a, y + h, g.1 - 1, if a.abs() > 5 { st(ASHLAR_WHITE, shape::CUBE) } else { half_n(FRIEZE) }); } } }
        b.k.dial((x, y, g.1 - 2), N, 4, MARBLE, BRASS, BLACK_MARBLE);
        b.k.hands(v(x as f32 + 0.5, y as f32 + 0.5, g.1 as f32 - 2.4), N, 3, BRASS);
        // the ceiling of the hall is the night sky, from when one could see it
        let h = l.of('H');
        let top = b.level(6);
        for z in h.1 + 1..h.3 { for x in h.0 + 1..h.2 { b.k.put(x, top, z, COFFER_BLUE); } }
        for i in 0..40 { let (a, c) = (hash01(77, &[i, 1]), hash01(77, &[i, 2])); b.k.put(h.0 + 2 + (a * (h.2 - h.0 - 4) as f32) as i32, top, h.1 + 2 + (c * (h.3 - h.1 - 4) as f32) as i32, LAMP); }
        for s in [-1, 1] { b.great_lamp((middle(h).0 + s * 12, middle(h).1), top - 6, 4, 6); }
        let (cx, cz) = middle(h);
        b.k.drum(cx as f32 + 0.5, cz as f32 + 0.5, 2.6, b.level(0) + 1, b.level(0) + 2, BRASS);
        for s in 0..4 { b.k.put(cx + DIR[s].0, b.level(0) + 4, cz + DIR[s].1, LAMP_WARM); b.k.put(cx, b.level(0) + 3 + s as i32 / 2, cz, BRASS); }
        // the shed: six lines under five roofs of glass, a train on nearly every one of them
        let q = l.each('S').into_iter().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("a shed");
        for z in q.1..=q.3 { for x in q.0..=q.2 { b.k.put(x, 0, z, CONCRETE_DARK); b.k.put(x, 1, z, if (x + z) % 9 == 0 { PAVER_DARK } else { CONCRETE }); } }
        let n = 6;
        let pitch = (q.2 - q.0 + 1) / n;
        for i in 0..n {
            let x = q.0 + i * pitch + 1;
            track(&mut b.k, (x, 0, q.1), false, q.3 - q.1 + 1);
            for z in q.1..=q.3 { b.k.put(x + 5, 1, z, TACTILE); }
            for z in q.1..q.1 + 3 { for c in 0..5 { b.k.put(x + c, 1, z, CONCRETE); b.k.put(x + c, 2, z, if z == q.1 + 2 { HAZARD } else { AIR }); } }
            let late = b.k.r.f32();
            let (body, band) = [(STEEL, CLAD_BLUE), (CLAD_RED, PANEL_DARK), (STEEL, GLAZED_GREEN)][i as usize % 3];
            if i % 3 != 2 { carriage(&mut b.k, (x, 1, q.1 + 5), false, 52, body, band, 4); } else { let t = rolling(false, 40, body, band); b.k.mover(v(x as f32 + 2.5, 1.5, q.1 as f32 + 4.5), Motion::Slide { axis: 2, far: (q.3 - q.1 - 46) as f32, every: 96.0, rest: 0.35, late }, t); }
            for z in (q.1 + 8..q.3 - 6).step_by(14) { b.k.prop(p::BENCH, x as f32 + 7.6, 2.0, z as f32 + 0.5, 1.0); b.k.post(x + 9, z + 6, 2, b.level(2), st(STEEL_DARK, shape::WALL)); b.k.put(x + 9, b.level(1) - 1, z + 6, LAMP_TUBE); }
        }
        let (y, wide) = (b.level(2), (q.2 - q.0 + 1) / 4);
        for z in q.1..=q.3 { for x in q.0..=q.2 { let a = (x - q.0) % wide; let t = (a as f32 + 0.5) / wide as f32 * 2.0 - 1.0; let h = y + ((1.0 - t * t).max(0.0).sqrt() * wide as f32 * 0.36) as i32; b.k.put(x, h, z, if (z - q.1) % 8 == 0 || a == 0 { VERDIGRIS } else { GLASS }); if a == 0 || a == wide - 1 { for g in y..h { b.k.put(x, g, z, VERDIGRIS); } } } }
        // the far end of it is closed above the trains by a fan of glass
        for x in q.0..=q.2 { for h in y - 6..y + wide / 2 { let s = b.k.c.get(x, h, q.3); if s == KEEP || s == AIR { let a = (x - q.0) % wide; let t = (a as f32 + 0.5) / wide as f32 * 2.0 - 1.0; if h < y + ((1.0 - t * t).max(0.0).sqrt() * wide as f32 * 0.36) as i32 { b.k.put(x, h, q.3, if a % 5 == 0 || h % 6 == 0 { VERDIGRIS } else { GLASS }); } } } }
    });
}
/// Half a block thick on a wall that looks to the street.
fn half_n(m: Id) -> State { st(m, shape::PANEL + S as u16) }

const ELEVATED_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 28, 20], rows: &[15, 19], plan: &["WGW", "ddd"] }],
    parts: &[('W', Rooms(3, "hall:lobby;store+toilets", "one:lounge", Cap)), ('G', Gate(3, "one:ticket", Gable(0.9))), ('d', Court(Open))],
    high: (0, 7, 4),
    way: Some(5),
};
/// The line on legs: the house is for getting up to it, and what stands over the yard behind is the platforms, and a train that has just come in.
fn elevated(k: &mut Work) {
    raise(k, &ELEVATED_G, &|b, l| {
        let q = l.of('d');
        let (x0, x1) = (q.0 - 1, q.2 + 1);
        let deck = b.level(1);
        all(b, l.each('W').into_iter().chain(l.each('G')).collect(), 1, 3, Skin::Brick { wall: GLAZED_GREEN, stone: CONCRETE_WHITE, glass: WINDOW });
        for z in q.1..=q.3 { for x in x0..=x1 { b.k.put(x, 0, z, if (x + z) % 7 == 0 { PAVER_DARK } else { CONCRETE }); } }
        for x in (x0 + 2..x1).step_by(8) { for z in [q.1 + 4, q.1 + 12] { b.k.post(x, z, 1, deck - 2, STEEL_DARK); for s in [-1, 1] { b.k.put(x + s, deck - 2, z, st(STEEL_DARK, shape::STAIR_TOP + if s < 0 { E } else { W } as u16)); } } for z in q.1..=q.3 { b.k.put(x, deck - 1, z, RIVETED); } }
        for x in x0..=x1 { for z in [q.1 + 4, q.1 + 12] { b.k.put(x, deck - 1, z, RIVETED); } for z in q.1..=q.3 { b.k.put(x, deck, z, if (q.1 + 4..=q.1 + 12).contains(&z) { st(GRATE, shape::SLAB_TOP) } else if z == q.1 + 3 || z == q.1 + 13 { TACTILE } else { SPRUCE }); } }
        for z in [q.1 + 4, q.1 + 9] { for x in x0..=x1 { for c in [0, 2] { b.k.put(x, deck + 1, z + c + 1, st(STEEL, shape::CARPET)); } if x % 3 == 0 { for c in 0..4 { b.k.put(x, deck, z + c, DARK_OAK); } } } }
        // a roof like a wing over each platform, and boards at the back of the far one
        for (z0, z1, post) in [(q.1, q.1 + 3, q.1 + 1), (q.1 + 13, q.3, q.3 - 1)] { for x in x0..=x1 { for z in z0..=z1 { b.k.put(x, deck + 6, z, st(CORRUGATED, shape::SLAB)); } if (x - x0) % 8 == 4 { for y in deck + 1..=deck + 5 { b.k.put(x, y, post, st(STEEL_DARK, shape::WALL)); } b.k.put(x + 1, deck + 5, post, LAMP_TUBE); } } }
        for x in x0..=x1 { for y in deck + 1..=deck + 4 { b.k.put(x, y, q.3, if x % 6 == 2 { STEEL_DARK } else if y == deck + 1 { PANEL_DARK } else { pane_to(WINDOW, S) }); } }
        for x in (x0 + 6..x1 - 4).step_by(11) { b.k.prop(p::BENCH, x as f32 + 0.5, deck as f32 + 1.0, q.3 as f32 - 0.4, 0.0); b.k.prop(p::BENCH, x as f32 + 0.5, deck as f32 + 1.0, q.1 as f32 + 0.9, 2.0); }
        // over the line to the other side: a bridge with a stair at either end
        let bx = x1 - 9;
        for i in 0..6 { for z in 0..2 { b.k.put(bx - 6 + i, deck + 1 + i, q.1 + 1 + z, st(STEEL_DARK, shape::STAIR + E as u16)); for h in 2..5 { b.k.put(bx - 6 + i, deck + i + h, q.1 + 1 + z, AIR); } b.k.put(bx - 6 + i, deck + 1 + i, q.3 - 2 + z, st(STEEL_DARK, shape::STAIR + E as u16)); for h in 2..5 { b.k.put(bx - 6 + i, deck + i + h, q.3 - 2 + z, AIR); } } }
        for z in q.1 + 1..q.3 { for a in 0..3 { b.k.put(bx + a, deck + 6, z, GRATE); for h in 7..10 { b.k.put(bx + a, deck + h, z, AIR); } } for a in [-1, 3] { b.k.put(bx + a, deck + 7, z, st(RAILING, shape::PANE)); } }
        for z in [q.1 + 1, q.1 + 2, q.3 - 2, q.3 - 1] { b.k.put(bx - 1, deck + 7, z, AIR); }
        let t = rolling(true, 32, STEEL, CLAD_BLACK);
        b.k.mover(v(x0 as f32 + 2.5, deck as f32 + 0.6, q.1 as f32 + 6.5), Motion::Slide { axis: 0, far: (x1 - x0 - 36) as f32, every: 74.0, rest: 0.30, late: 0.1 }, t);
        // out of the upper floor of the house on to the platform, by as many doors as there are parts
        for w in l.each('W').into_iter().chain(l.each('G')) { let x = middle(w).0; for h in 1..=2 { for z in w.3 - 2..=w.3 { b.k.put(x, deck + h, z, AIR); } } for h in 1..=2 { b.k.put(x, deck + h, w.3, if h == 1 { st(DOOR_PANE, S as u16) } else { st(DOOR_PANE, S as u16 | 8) }); } }
    });
}

/// Down under the street. There is always wind down there, and it always comes from the same side.
fn subway(k: &mut Work) {
    let deep = 15;
    k.sheet(20, deep + 3);
    let (w, d) = (k.w, k.d);
    flags(k, (0, 0, w - 1, d - 1), PAVER, PAVER_DARK, 5);
    // the hall under the pavement, and under that the platform between its two tracks
    let (a, b) = ((3, 3, w - 4, 22), (1, 2, w - 2, d - 3));
    let (y1, y2) = (-6, -deep);
    for (q, y, top) in [(b, y2, y2 + 7), (a, y1, -1)] {
        k.fill((q.0 - 1, y, q.1 - 1), (q.2 + 1, top, q.3 + 1), CONCRETE_DARK);
        k.hollow(q, y + 1, top - 1);
        k.walls((q.0 - 1, q.1 - 1, q.2 + 1, q.3 + 1), y + 1, top - 1, GLAZED_WHITE);
        k.walls((q.0 - 1, q.1 - 1, q.2 + 1, q.3 + 1), y + 4, y + 4, GLAZED_OXBLOOD);
    }
    k.floor(a, y1, |x, z| if (x + z) % 2 == 0 { TILE_OCTAGON } else { TILE_SLATE });
    k.floor(b, y2, |x, z| if x % 6 == 0 || z % 6 == 0 { TILE_SLATE } else { CONCRETE });
    for (i, z) in [b.1, b.3 - 4].into_iter().enumerate() {
        track(k, (b.0, y2 - 1, z), true, w - 2);
        for x in b.0..=b.2 { k.put(x, y2, if i == 0 { z + 5 } else { z - 1 }, TACTILE); }
        let t = rolling(true, 30, STEEL, [CLAD_RED, CLAD_BLUE][i]);
        k.mover(v(b.0 as f32 + 1.5, y2 as f32 + 0.2, z as f32 + 2.5), Motion::Slide { axis: 0, far: (b.2 - b.0 - 32) as f32, every: [62.0, 71.0][i], rest: 0.34, late: [0.0, 0.45][i] }, t);
        // the ends of it are black
        for x in [b.0 - 1, b.2 + 1] { for c in 0..5 { for h in 0..=4 { k.put(x, y2 + h, z + c, BLACK_MARBLE); } } }
    }
    for x in (b.0 + 4..b.2 - 1).step_by(8) {
        for z in [b.1 + 8, b.3 - 8] { k.post(x, z, y2 + 1, y2 + 6, st(GLAZED_GREEN, shape::WALL)); k.put(x + 3, y2 + 6, z, LAMP_TUBE); }
        k.prop(p::BENCH, x as f32 + 3.5, y2 as f32 + 1.0, b.1 as f32 + 9.5, 0.0);
        k.prop(p::BENCH, x as f32 + 3.5, y2 as f32 + 1.0, b.3 as f32 - 8.5, 2.0);
    }
    // a house of glass over the way down: two broad stairs in it, one to either side, and light that comes up between them
    let h = (5, 4, w - 6, 20);
    let ends = [(h.0 + 6, E), (h.2 - 6, W)];
    for (x, dir) in ends {
        let n = 6;
        for i in 0..n {
            let px = if dir == E { x + i } else { x - i };
            for z in 9..=15 { for g in 0..=3 { k.put(px, -i + g, z, AIR); } k.put(px, -i, z, st(CONCRETE, shape::STAIR + ((dir + 2) % 4) as u16)); for g in y1..-i { k.put(px, g, z, CONCRETE); } }
            for z in [8, 16] { k.put(px, 1, z, st(WROUGHT, shape::PANE)); }
        }
        let end = if dir == E { x + n } else { x - n };
        for z in 8..=16 { k.put(end, 1, z, st(WROUGHT, shape::PANE)); }
        for z in 9..=15 { for g in y1 + 1..=-1 { if g <= -n + 3 { k.put(end, g, z, AIR); } } }
    }
    for x in h.0..=h.2 { for z in h.1..=h.3 {
        let edge = x == h.0 || x == h.2 || z == h.1 || z == h.3;
        let t = (z - h.1) as f32 / (h.3 - h.1) as f32 * 2.0 - 1.0;
        let top = 6 + ((1.0 - t * t).max(0.0).sqrt() * 6.0) as i32;
        let rib = (x - h.0) % 7 == 0;
        k.put(x, top, z, if rib || z == h.1 || z == h.3 { VERDIGRIS } else { GLASS });
        let door = (x - w / 2).abs() <= 3 && z == h.1 || (z - 12).abs() <= 2 && (x == h.0 || x == h.2);
        if edge { for y in 1..top { if door && y < 4 { continue } k.put(x, y, z, if rib && (z == h.1 || z == h.3) || (x == h.0 || x == h.2) && (z - h.1) % 4 == 0 { st(VERDIGRIS, shape::WALL) } else if y == 1 { st(GLAZED_GREEN, shape::CUBE) } else if y == 5 || y == 4 && door { VERDIGRIS } else { st(GLASS, shape::PANE) }); } }
    } }
    for x in (h.0 + 7..h.2).step_by(7) { k.hang(x, 10, 12, 3, LAMP_WARM); }
    for (x, z) in [(w / 2, 7), (w / 2 - 6, 18), (w / 2 + 6, 18)] { k.prop(p::BENCH, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0); }
    // on from the hall to the trains, two stairs side by side
    for sx in [w / 2 - 9, w / 2 + 4] {
        for i in 0..(y1 - y2) {
            for c in 0..5 {
                let (px, pz) = (sx + c, a.3 - 1 - i);
                let y = y1 - i;
                for g in 1..=4 { if y + g <= y1 || i == 0 { k.put(px, y + g, pz, AIR); } }
                k.put(px, y, pz, st(CONCRETE, shape::STAIR + S as u16));
                if y - 1 > y2 { k.put(px, y - 1, pz, CONCRETE); }
            }
            for c in [-1, 5] { k.put(sx + c, y1 + 1, a.3 - 1 - i, st(BARS, shape::PANE)); }
        }
        for c in -1..=5 { k.put(sx + c, y1 + 1, a.3 - (y1 - y2) - 1, st(BARS, shape::PANE)); }
    }
    // somebody in a box of glass, and gates
    for (x, s) in [(w - 9, S), (w - 12, S), (9, S)] { k.bench(ST_DESK, x, y1 + 1, a.1 + 1, s); k.put(x, y1 + 4, a.1 + 1, LAMP_TUBE); }
    for x in (8..w - 6).step_by(9) { k.put(x, -2, 6, LAMP_TUBE); k.put(x, -2, 18, LAMP_TUBE); }
    for z in (a.1 + 6..a.3 - 2).step_by(2) { k.prop(p::ROPE_POST, w as f32 / 2.0, y1 as f32 + 1.0, z as f32 + 0.5, 1.0); }
    k.place("ticket", a, y1 + 1);
    for x in [6, w / 2, w - 7] { street_tree(k, x, 30, CURB); k.prop(p::BENCH, x as f32 + 3.5, 1.0, 30.5, 0.0); }
    lamps(k, &[(4, 2), (w - 5, 2), (4, d - 4), (w - 5, d - 4)], 0.0);
    k.sign(w / 2, 5, 3, N);
    k.entry(w / 2, 1);
    k.far([h.0, 0, h.1], [h.2 + 1, 12, h.3 + 1], 0.2, GLASS, VERDIGRIS, true);
}

const BARN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[76, 20], rows: &[60, 16], plan: &["SW", "WW"] }],
    parts: &[('S', Hall(2, "one:enginebay", Saw)), ('W', Rooms(3, "hall:lobby;workshop+store+messhall+bath", "hall:hall;office+dorm+store", Flat))],
    high: (0, 8, 4),
    way: Some(12),
};
fn car_barn(k: &mut Work) {
    raise(k, &BARN_G, &|b, l| {
        let q = l.of('S');
        all(b, l.each('W'), 0, 3, BROWNBRICK);
        // six doors, a track through each, a tram in most of them, and a pit under two
        for (i, x) in (q.0 + 4..q.2 - 8).step_by(12).enumerate() {
            for c in -1..7 { for y in 1..=8 { let arch = c > 0 && c < 6 && y < 8 && !(y == 7 && (c == 1 || c == 5)); b.k.put(x + c, y, q.1, if arch { AIR } else { st(if y == 8 { LIMESTONE_BRICK } else { RED_BRICK }, shape::CUBE) }); } }
            for z in 0..q.3 - 2 { for c in [2, 4] { b.k.put(x + c, 0, z, TRAM_RAIL_Z); } }
            match i % 3 {
                0 => carriage(&mut b.k, (x + 1, 0, q.1 + 8), false, 26, [CLAD_RED, GLAZED_GREEN][i / 3 % 2], PANEL_DARK, 4),
                1 => {
                    for z in q.1 + 14..q.1 + 34 { for c in 2..5 { for y in -2..=0 { b.k.put(x + c, y, z, AIR); } b.k.put(x + c, -3, z, CONCRETE); } }
                    for s in 0..3 { for c in 2..5 { b.k.put(x + c, -s, q.1 + 33 - s, st(CONCRETE, shape::STAIR + S as u16)); } }
                    b.k.prop(p::TOOLBOX, x as f32 + 3.5, -2.0, q.1 as f32 + 18.5, 1.0);
                }
                _ => { let late = b.k.r.f32(); let t = rolling(false, 18, CLAD_WHITE, CLAD_RED); b.k.mover(v(x as f32 + 3.5, 0.5, q.1 as f32 + 3.5), Motion::Slide { axis: 2, far: 32.0, every: 120.0, rest: 0.40, late }, t); }
            }
        }
        b.crane(q, b.level(2) - 1, Some(RIVETED));
    });
}

// ------------------------------------------------------------------ money, paper, the law

const EXCHANGE_T: &[(i32, i32)] = &[(16, 0), (20, 4), (14, 8), (8, 13)];
const EXCHANGE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 50, 20], rows: &[20, 50, 20], plan: &["cPc", "PTP", "cPc"] }, Sheet { cols: &[20, 50, 20], rows: &[20, 50, 20], plan: &["PPP", "PTP", "PPP"] }],
    parts: &[('T', Steps(EXCHANGE_T, "one:bankhall", "hall:hall;offices+office+offices+lounge", Flat)), ('P', Rooms(7, "one:bankhall", "hall:hall;offices+library+office", Flat)), ('c', Court(Garden))],
    high: (1, 8, 3),
    way: Some(5),
};
fn exchange(k: &mut Work) {
    raise(k, &EXCHANGE_G, &|b, l| {
        all(b, l.each('P'), 1, 7, LIME);
        let t = l.of('T');
        tower(b, t, EXCHANGE_T, &[LIME, LIME, LIME, GREY], Crown::Steps(VERDIGRIS, LAMP_WARM));
        // prices: a line of light that goes round the house over the doors and never comes to an end
        let y = b.level(1) + 1;
        for q in l.each('P') { for x in q.0..=q.2 { if b.outside(x, y, q.1 - 1) && b.k.c.inside(x, y, q.1 - 1) { b.k.put(x, y, q.1 - 1, half_n(if x % 3 == 0 { GLYPH_AMBER2 } else { GLYPH_AMBER })); } } }
        for (x, z) in [(t.0 - 2, t.1 - 2), (t.2 + 2, t.1 - 2)] { b.statue((x, z), b.level(7) + 1, 5); }
        for s in [-1, 1] { b.pole(middle(t).0 + s * 14, (l.all.1 - 3).max(1), 14); }
        b.paternoster((t.0 + 5, t.3 - 5), 2, b.level(16));
    });
}

const RECORDS_T: &[(i32, i32)] = &[(18, 0), (8, 5), (4, 10)];
const RECORDS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[28, 56, 28], rows: &[24, 46, 28], plan: &["WWGWW", "STS", "WWW"] }, Sheet { cols: &[28, 56, 28], rows: &[24, 46, 28], plan: &["WGW", "STS", "WWW"] }],
    parts: &[('T', Steps(RECORDS_T, "one:library", "hall:hall;offices+library+office+store", Flat)), ('S', Tower(21, "one:sorting", "one:library", Flat)), ('W', Rooms(6, "hall:lobby;offices+sorting+store", "hall:hall;offices+library+office", Flat)), ('G', Gate(6, "one:council", Flat))],
    high: (1, 7, 3),
    way: Some(6),
};
fn records(k: &mut Work) {
    raise(k, &RECORDS_G, &|b, l| {
        all(b, l.each('W'), 0, 6, RAW);
        all(b, l.each('G'), 1, 6, Skin::Fins { fin: BOARD_CONCRETE, glass: GLASS_DARK, band: CONCRETE_DARK });
        for q in l.each('S') { b.clothe(q, 1, 21, Skin::Blank { wall: CONCRETE_RIB, joint: CONCRETE_DARK, every: 7 }); }
        tower(b, l.of('T'), RECORDS_T, &[RAW, RAW, Skin::Blank { wall: CONCRETE_PANEL, joint: CONCRETE_DARK, every: 4 }], Crown::Screen(6, CONCRETE_DARK));
        // what is written goes up in baskets and comes down in tubes
        let t = l.of('T');
        for s in [t.0 + 6, t.2 - 6] { b.paternoster((s, t.3 - 5), 2, b.level(17)); }
        // an eye over the door, which is only the number of the department
        let g = l.of('G');
        let (x, y) = (middle(g).0, b.level(4));
        for a in -5..=5i32 { for h in -4..=4i32 { let d = (a as f32).hypot(h as f32); if d < 4.6 { b.k.put(x + a, y + h, g.1 - 1, if d > 3.6 { STEEL_DARK } else if d < 1.3 { BLACK_MARBLE } else { CONCRETE_WHITE }); } } }
    });
}

const CITY_T: &[(i32, i32)] = &[(7, 0), (5, 3), (3, 6)];
const CITY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 22, 24, 22, 18], rows: &[20, 42, 22], plan: &["WWTWW", "W.H.W", "WWWWW"] }],
    parts: &[('T', Steps(CITY_T, "one:lobby", "hall:hall;offices+office", Dome(1.1))), ('H', Hall(4, "one:council", Flat)), ('W', Rooms(5, "hall:lobby;offices+library+sorting", "hall:hall;offices+office+lounge", Flat)), ('.', Court(Garden))],
    high: (2, 7, 4),
    way: Some(5),
};
fn city_hall(k: &mut Work) {
    raise(k, &CITY_G, &|b, l| {
        let stone = Skin::Piers { stone: ASHLAR_WHITE, panel: VERDIGRIS, glass: WINDOW };
        all(b, l.each('W'), 1, 5, stone);
        let t = l.of('T');
        for (i, (f0, f1, r)) in steps(t, CITY_T).into_iter().enumerate() { b.clothe(r, f0.max(1), f1, stone); if i == 1 { let y = b.level(f1) - 7; b.k.dial((middle(r).0, y, r.1 - 1), N, 4, MARBLE, BRASS, BLACK_MARBLE); b.k.hands(v(middle(r).0 as f32 + 0.5, y as f32 + 0.5, r.1 as f32 - 1.4), N, 3, BRASS); } }
        b.great_lamp(middle(l.of('H')), b.level(4) - 8, 5, 8);
        for s in [-20, 20] { b.pole(middle(t).0 + s, (l.all.1 - 3).max(1), 15); }
        for s in [-14, 14] { b.statue((middle(t).0 + s, (l.all.1 - 3).max(2)), 1, 5); }
    });
}

const HQ_T: &[(i32, i32)] = &[(5, 0), (9, 2)];
const HQ_G: Grand = Grand {
    sheets: &[Sheet { cols: &[22, 24, 22, 22], rows: &[20, 30, 28], plan: &["WGTT", "W.TT", "CCYW"] }],
    parts: &[('T', Steps(HQ_T, "hall:lobby;police+office+interrogation", "hall:hall;offices+office+interrogation+lab+offices", Flat)), ('W', Rooms(5, "hall:lobby;police+armoury+office+ward", "hall:hall;offices+messhall+lab+classroom", Flat)), ('G', Gate(5, "one:control", Flat)), ('C', Rooms(7, "hall:hall;cells+interrogation+cells", "hall:hall;cells", Flat)), ('Y', Hall(3, "one:gym", Flat)), ('.', Court(Yard))],
    high: (1, 5, 3),
    way: Some(6),
};
fn headquarters(k: &mut Work) {
    raise(k, &HQ_G, &|b, l| {
        let t = l.of('T');
        tower(b, t, HQ_T, &[RAW, Skin::Fins { fin: CONCRETE, glass: GLASS_DARK, band: CONCRETE_DARK }], Crown::Pad);
        all(b, l.each('W').into_iter().chain(l.each('G')).collect(), 1, 5, RAW);
        for q in l.each('C') { b.clothe(q, 0, 7, Skin::Blank { wall: CONCRETE_PANEL, joint: CONCRETE_DARK, every: 5 }); super::crown::bars_on(b, q); b.edge_wire(q, 7); }
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        for s in [-7, 7] { for h in 2..5 { b.k.put(middle(g).0 + s, h, g.1 - 1, st(POLICE_LAMP, shape::PANEL + S as u16)); } }
        // the badge over the door, as large as the door
        let (x, y) = (middle(t).0, b.level(2) + 3);
        b.k.shield((x, y, t.1 - 1), BRASS, CLAD_BLUE, GILT);
        for (sx, sz) in [(t.0 + 4, t.1 + 4), (t.2 - 4, t.3 - 4)] { b.searchlight((sx, b.level(14) + 2, sz)); }
        for h in 0..16 { b.k.soft(t.2 - 7, b.level(14) + 1 + h, t.1 + 7, if h == 15 { NEON_RED } else { st(STEEL, shape::WALL) }); }
        b.pole((l.all.0 + 3).max(1), 2, 13);
    });
}

const PRECINCT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 22, 18], rows: &[16, 20, 14], plan: &["WTG", "W.C", "WCC"] }, Sheet { cols: &[18, 22, 18], rows: &[16, 20, 14], plan: &["GTW", "C.W", "CCW"] }],
    parts: &[('T', Tower(5, "hall:lobby;police+office", "hall:hall;offices+office+interrogation", Flat)), ('W', Rooms(4, "hall:hall;armoury+office+interrogation+ward", "hall:hall;barracks+messhall+offices+bath", Flat)), ('G', Gate(3, "one:armoury", Flat)), ('C', Rooms(3, "hall:hall;cells+interrogation", "hall:hall;cells", Flat)), ('.', Court(Yard))],
    high: (1, 5, 3),
    way: Some(5),
};
fn precinct(k: &mut Work) {
    raise(k, &PRECINCT_G, &|b, l| {
        all(b, l.each('W'), 1, 4, REDBRICK);
        let t = l.of('T');
        b.clothe(t, 1, 5, Skin::Piers { stone: LIMESTONE_BRICK, panel: BRASS, glass: WINDOW });
        for q in l.each('C') { b.clothe(q, 0, 3, Skin::Brick { wall: DARK_BRICK, stone: CONCRETE, glass: GLASS_FROST }); super::crown::bars_on(b, q); b.edge_wire(q, 3); }
        let g = l.of('G');
        b.clothe(g, 1, 3, REDBRICK);
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        // two green lamps, as there have always been
        for s in [-4, 4] { let x = middle(t).0 + s; for h in 1..4 { b.k.soft(x, h, t.1 - 2, st(STEEL_DARK, shape::WALL)); } b.k.soft(x, 4, t.1 - 2, GLAZED_GREEN); b.k.soft(x, 5, t.1 - 2, st(LAMP, shape::SLAB)); }
        b.k.shield((middle(t).0, b.level(3) + 1, t.1 - 1), BRASS, CLAD_BLUE, GILT);
        b.searchlight((middle(t).0, b.level(5) + 2, middle(t).1));
        b.pole(t.0 - 2, 2, 11);
    });
}

const GENERAL_T: &[(i32, i32)] = &[(10, 0), (8, 3)];
const GENERAL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[22, 20, 24, 20, 20], rows: &[18, 26, 24, 24], plan: &["WWGWW", "WTTTE", "WTTTP", "PPPPP"] }],
    parts: &[('T', Steps(GENERAL_T, "hall:lobby;reception+surgery+lab", "hall:hall;ward+surgery+ward+office", Flat)), ('W', Rooms(5, "hall:lobby;reception+apothecary+office", "hall:hall;ward+office+lab", Flat)), ('G', Gate(5, "one:council", Flat)), ('E', Hall(2, "one:reception", Flat)), ('P', Rooms(7, "hall:hall;surgery+lab+kitchen+store", "hall:hall;ward+lab+ward+nursery", Flat))],
    high: (0, 5, 4),
    way: Some(7),
};
fn general(k: &mut Work) {
    raise(k, &GENERAL_G, &|b, l| {
        let t = l.of('T');
        tower(b, t, GENERAL_T, &[SICKROOMS], Crown::Pad);
        all(b, l.each('W').into_iter().chain(l.each('G')).collect(), 1, 5, Skin::Net { frame: CLAD_WHITE, glass: GLASS_BLUE });
        all(b, l.each('P'), 1, 7, BROWNBRICK);
        for q in l.each('E') { b.clothe(q, 1, 2, Skin::Blank { wall: CLAD_RED, joint: CLAD_WHITE, every: 8 }); for x in q.0 - 1..=q.2 + 3 { for z in q.1 + 3..q.1 + 12 { if b.outside(x, 5, z) && b.k.c.inside(x, 5, z) { b.k.soft(x, 5, z, st(CLAD_RED, shape::SLAB_TOP)); } } } }
        let y = b.level(14);
        for a in -5..=5i32 { for h in -5..=5i32 { if a.abs() <= 1 || h.abs() <= 1 { b.k.put(middle(t).0 + a, y + h, t.1 + 2, NEON_RED); } } }
        for q in l.each('P') { let (x, z) = middle(q); b.arms_over((x - 2, z), b.level(1) - 1, 3); }
    });
}

// ------------------------------------------------------------------ what keeps it going

const POWER_G: Grand = Grand {
    sheets: &[Sheet { cols: &[22, 66, 22], rows: &[20, 52, 24], plan: &["SGS", "HHH", "SBS"] }],
    parts: &[('S', Tower(5, "one:boiler", "one:control", Flat)), ('G', Rooms(4, "hall:lobby;offices+workshop+messhall", "hall:hall;offices+control+lab", Flat)), ('H', Hall(4, "one:control", Glass)), ('B', Hall(5, "one:boiler", Flat))],
    high: (0, 9, 5),
    way: Some(12),
};
fn power(k: &mut Work) {
    raise(k, &POWER_G, &|b, l| {
        let brick = Skin::Piers { stone: BROWN_BRICK, panel: LIMESTONE_BRICK, glass: PANES };
        for c in ['S', 'G'] { all(b, l.each(c), 0, 5, brick); }
        all(b, l.each('B'), 1, 5, Skin::Brick { wall: BROWN_BRICK, stone: LIMESTONE_BRICK, glass: PANES_LIT });
        // four stacks, one to a corner, fluted like something from a temple
        for q in l.each('S') {
            let (x, z) = middle(q);
            let y = b.level(5) + 1;
            for (k, r) in [(0, 8.6f32), (1, 8.6), (2, 7.6), (3, 7.6)] { b.k.drum(x as f32 + 0.5, z as f32 + 0.5, r, y + k, y + k, BROWN_BRICK); }
            for h in 4..62 { let r = 6.2 - h as f32 * 0.03; b.k.ring(x as f32 + 0.5, z as f32 + 0.5, r - 1.5, r, y + h, if h > 52 && h < 58 { st(GLAZED_OXBLOOD, shape::CUBE) } else if h % 14 == 13 { st(CONCRETE_DARK, shape::CUBE) } else { st(CONCRETE_RIB, shape::CUBE) }); }
            b.k.smoke(x, y + 63, z);
            b.k.put(x + 5, y + 61, z, NEON_RED);
        }
        let (q, y) = (l.of('H'), b.level(0) + 1);
        for x in (q.0 + 10..q.2 - 8).step_by(17) { b.turbine((x, q.1 + 10), y); b.turbine((x, q.1 + 34), y); }
        b.crane(q, b.level(4) - 1, Some(STEEL));
        // gauges from wall to wall, and a gallery before them
        for x in q.0 + 2..q.2 - 1 { for h in 0..3 { if x % 9 < 7 { b.k.put(x, b.level(1) + 2 + h, q.1 + 1, GAUGES); } } }
        // the yard: what goes out of it goes out on three wires
        for x in [l.all.0 - 2, l.all.2 + 2] { if b.k.c.inside(x, 1, l.all.1) { for h in 1..18 { b.k.soft(x, h, l.all.1 + 30, st(STEEL_DARK, shape::WALL)); } } }
    });
}

const PHONE_T: &[(i32, i32)] = &[(5, 0), (10, 2), (4, 6)];
const PHONE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[54], rows: &[50], plan: &["T"] }],
    parts: &[('T', Steps(PHONE_T, "one:signal", "one:signal", Flat))],
    high: (1, 6, 4),
    way: Some(6),
};
/// No windows: nobody who works there is to look out, and nobody outside is to ask what hums.
fn telephones(k: &mut Work) {
    raise(k, &PHONE_G, &|b, l| {
        let t = l.of('T');
        let granite = Skin::Blank { wall: CONCRETE_PANEL, joint: CONCRETE_DARK, every: 6 };
        for (i, (f0, f1, r)) in steps(t, PHONE_T).into_iter().enumerate() { b.clothe(r, f0.max(1), f1, granite); b.clothe(r, f1 - 2, f1, LOUVRES); if i == 2 { b.crown(r, f1, Crown::Mast(26)); } }
        // shafts up the outside of it, one in the middle of every side
        for (x, z, dx, dz) in [(middle(t).0, t.1 - 1, 1, 0), (middle(t).0, t.3 + 1, 1, 0), (t.0 - 1, middle(t).1, 0, 1), (t.2 + 1, middle(t).1, 0, 1)] { for a in [-9, 9] { for h in b.level(1)..b.level(5) { for w in -1..=1 { let (px, pz) = (x + dx * (a + w), z + dz * (a + w)); if b.k.c.inside(px, h, pz) && b.outside(px, h, pz) { b.k.put(px, h, pz, CONCRETE_RIB); } } } } }
        for (a, c) in [(-8, -8), (8, 8)] { b.k.prop(p::DISH, (middle(t).0 + a) as f32 + 0.5, b.level(19) as f32 + 1.0, (middle(t).1 + c) as f32 + 0.5, 0.0); }
    });
}

/// Steel, as far up as they have got. There are floors in the lower half of it already, and somebody has hung out washing.
fn site(k: &mut Work) {
    k.sheet(136, 5);
    let (w, d) = (k.w, k.d);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if hash01(x as u64 * 977 + z as u64, &[1]) < 0.3 { MUD } else { COARSE_DIRT });
    let gate = w - 14;
    for x in 0..w { for z in [0, d - 1] { if z == 0 && (x - gate).abs() <= 3 { continue } for y in 1..=3 { k.put(x, y, z, if x % 5 == 0 { st(STEEL_DARK, shape::CUBE) } else if z == 0 && y == 2 { if (x / 5) % 2 == 0 { ROLLER_TAGGED } else { CONCRETE } } else { CONCRETE }); } } }
    for z in 0..d { for x in [0, w - 1] { for y in 1..=3 { k.put(x, y, z, if z % 5 == 0 { st(STEEL_DARK, shape::CUBE) } else { CONCRETE }); } } }
    let (x0, z0) = (5, 9);
    let (x1, z1) = (x0 + 42, z0 + 48);
    let (slabs, top) = (11, 24);
    for f in 0..=top {
        let y = f * 4;
        // (it steps back, as it will when it is done)
        let by = if f > 16 { 6 } else { 0 };
        for z in z0 + by..=z1 - by {
            for x in x0 + by..=x1 - by {
                let (gx, gz) = ((x - x0) % 6 == 0, (z - z0) % 6 == 0);
                if gx && gz && f < top { for h in 1..=4 { k.put(x, y + h, z, if f < slabs - 1 { CONCRETE } else { RUST_PLATE }); } }
                if f == 0 { continue }
                let well = (x0 + 19..=x0 + 22).contains(&x) && (z0 + 19..=z0 + 27).contains(&z);
                if f <= slabs && !well { k.put(x, y, z, if f < slabs { CONCRETE } else { st(CONCRETE, shape::CUBE) }); } else if (gx || gz) && !(well && !(gx && gz) && f <= slabs) { k.put(x, y, z, if f <= slabs { CONCRETE } else { st(RUST_PLATE, if gx && gz { shape::CUBE } else if gx { shape::BEAM_Z } else { shape::BEAM_X }) }); }
            }
        }
        if (1..=slabs).contains(&f) { k.rail((x0, z0, x1, z1), y + 1, st(NETTING, shape::PANE)); }
        // the lowest floors have walls already, and glass on the street
        if f < 4 { for x in x0..=x1 { if (x - x0) % 6 != 0 && f > 0 { for h in 1..=3 { k.put(x, y + h, z0, if h == 1 { CLAD_WHITE } else { st(GLASS_BLUE, shape::PANEL + S as u16) }); } } } }
    }
    k.switchback((x0 + 20, z0 + 20), S, 4, 0, slabs * 4, GREY_WOOD, RAILING);
    // the crane stands beside it, and its arm goes round slowly over everything
    let (cx, cz) = (x1 + 7, z0 + 22);
    k.fill((cx - 3, 0, cz - 3), (cx + 3, 1, cz + 3), CONCRETE);
    for (a, b) in [((cx - 1, cz - 1), (cx + 1, cz - 1)), ((cx + 1, cz - 1), (cx + 1, cz + 1)), ((cx + 1, cz + 1), (cx - 1, cz + 1)), ((cx - 1, cz + 1), (cx - 1, cz - 1))] { k.lattice(a, b, 2, 116, 3, st(PLASTER_YELLOW, shape::WALL)); }
    k.ladder(cx, cz, 2, 115, N);
    for z in cz - 1..=cz + 1 { for x in cx - 1..=cx + 1 { if (x, z) != (cx, cz) { k.put(x, 116, z, st(GRATE, shape::CUBE)); } } }
    let mut arm: Vec<([i16; 3], State)> = vec![];
    for a in -14i16..=44 { arm.push(([a, 0, 0], st(PLASTER_YELLOW, shape::CUBE))); if a % 2 == 0 { arm.push(([a, 1, 0], st(PLASTER_YELLOW, shape::WALL))); } arm.push(([a, 2, 0], st(PLASTER_YELLOW, shape::BEAM_X))); }
    for a in -14i16..=-10 { for h in [-1i16, -2] { arm.push(([a, h, 0], CONCRETE_DARK)); } }
    for h in 3i16..=8 { arm.push(([0, h, 0], st(PLASTER_YELLOW, shape::WALL))); }
    arm.extend([([1, -1, 1], st(GLASS_DARK, shape::CUBE)), ([1, 0, 1], st(PLASTER_YELLOW, shape::SLAB))]);
    for h in 1i16..=15 { arm.push(([30, -h, 0], CHAIN)); }
    for a in 26i16..=34 { arm.push(([a, -16, 0], st(RUST_PLATE, shape::CUBE))); }
    k.mover(v(cx as f32 + 0.5, 118.5, cz as f32 + 0.5), Motion::Swing { axis: 1, far: 1.45, every: 150.0, late: 0.3 }, arm);
    k.put(cx, 117, cz, STEEL_DARK);
    // huts, two and two, a stair up to the upper ones; drums that turn; sand; pipes; benches under a roof of sheet
    let hx = w - 10;
    for (i, z) in [38, 50].into_iter().enumerate() {
        for (y, m) in [(0, [CLAD_BLUE, CLAD_WHITE][i]), (4, CORRUGATED)] {
            let q = (hx, z, w - 3, z + 10);
            k.walls(q, y + 1, y + 3, m);
            k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), y + 1, y + 3);
            k.floor(q, y, |_, _| GREY_WOOD);
            k.floor(q, y + 4, |_, _| m);
            for c in 0..2 { for zz in [q.1 + 2, q.3 - 3] { k.put(q.0, y + 2, zz + c, pane_to(WINDOW, W)); } }
            k.door(q.0, y + 1, (q.1 + q.3) / 2, W, DOOR_STEEL);
            k.room(if y == 0 { ["workshop", "messhall"][i] } else { ["office", "dorm"][i] }, (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), y + 1, y + 4);
        }
        k.flight((hx - 1, 1, z + 10), N, 4, 1, GREY_WOOD, KEEP);
        for zz in z + 4..=z + 6 { k.put(hx - 1, 4, zz, st(GREY_WOOD, shape::SLAB_TOP)); for h in 5..=6 { k.put(hx - 1, h, zz, AIR); } }
    }
    for x in [10, 20] {
        let drum: Vec<([i16; 3], State)> = (-1i16..=1).flat_map(|a| (-1i16..=1).flat_map(move |h| (-1i16..=1).map(move |c| ([a, h, c], if h.abs() == 1 && c.abs() == 1 { st(CONCRETE, shape::WALL) } else if (h + c) % 2 == 0 { PLASTER_YELLOW } else { CONCRETE })))).collect();
        k.mover(v(x as f32 + 0.5, 2.5, 4.5), Motion::Spin { axis: 0, rate: 0.25 }, drum);
        for s in [-3, 3] { k.put(x + s, 1, 4, STEEL_DARK); k.put(x + s, 2, 4, STEEL_DARK); }
    }
    for (x, z) in [(28, 5), (34, 5)] { for a in -2..=2i32 { for c in -2..=2i32 { let h = 3 - a.abs().max(c.abs()); for y in 1..=h { k.put(x + a, y, z + c, if x < 30 { SAND } else { GRAVEL }); } } } }
    for i in 0..4 { for x in x1 + 2..x1 + 12 { k.put(x, 1 + i / 3, z0 + 6 + i % 3, st(PIPES, shape::BEAM_X)); } }
    for (i, x) in (40..50).step_by(3).enumerate() { k.bench([ST_WORKBENCH, ST_SAW, ST_WORKBENCH, ST_SAW][i % 4], x, 1, 6, N); }
    for x in [gate - 4, gate + 4] { k.prop(p::CONE, x as f32 + 0.5, 1.0, 1.5, 0.0); }
    k.place("workshop", (38, 3, 50, 8), 1);
    k.sign(gate - 6, 3, 0, N);
    k.entry(gate, 0);
    k.far([x0, 0, z0], [x1 + 1, slabs * 4 + 1, z1 + 1], 0.0, CONCRETE, CONCRETE, false);
    k.far([x0, slabs * 4, z0], [x1 + 1, 96, z1 + 1], 0.1, RUST_PLATE, RUST_PLATE, false);
    k.far([cx - 1, 0, cz - 1], [cx + 2, 118, cz + 2], 0.0, PLASTER_YELLOW, PLASTER_YELLOW, false);
    k.storeys = slabs;
}

const FERRY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 22, 14, 22, 18], rows: &[18, 24, 80], plan: &["WWTWW", "HHHHH", "sssss"] }],
    parts: &[('T', Tower(7, "one:lobby", "hall:hall;office+office", Spire(2.2))), ('W', Rooms(3, "one:general", "hall:hall;offices+lounge+messhall", Flat)), ('H', Hall(3, "one:ticket", Glass)), ('s', Court(Open))],
    high: (0, 7, 4),
    way: Some(5),
};
/// Where the town ends and the boats begin: a long hall on piles, four slips behind it, boats in two of them and another on its way.
fn ferries(k: &mut Work) {
    raise(k, &FERRY_G, &|b, l| {
        let (w, d) = (b.k.w, b.k.d);
        let t = l.of('T');
        all(b, l.each('W'), 1, 3, Skin::Piers { stone: LIMESTONE_BRICK, panel: VERDIGRIS, glass: WINDOW });
        b.clothe(t, 1, 7, LIME);
        for (z, dir) in [(t.1 - 1, N), (t.3 + 1, S)] { let y = b.level(6) + 1; b.k.dial((middle(t).0, y, z), dir, 4, MARBLE, BRASS, BLACK_MARBLE); b.k.hands(v(middle(t).0 as f32 + 0.5, y as f32 + 0.5, z as f32 + if dir == N { -0.4 } else { 1.4 }), dir, 3, BRASS); }
        let h = l.of('H');
        for z in (h.1..=h.3).step_by(4) { for x in (h.0..=h.2).step_by(5) { for y in -4..0 { b.k.put(x, y, z, SPRUCE_LOG); } } }
        let q = l.of('s');
        let (z0, z1) = (q.1 - 1, (q.3 + 1).min(d - 1));
        let k = &mut b.k;
        for z in z0..z0 + 6 { for x in 1..w - 1 { k.put(x, 0, z, if x % 7 == 0 { DARK_OAK } else { GREY_WOOD }); } }
        let slips: Vec<i32> = (0..4).map(|i| 14 + i * (w - 28) / 3).collect();
        // piers of planks between rows of piles, and at the head of each slip a bridge that is let down when a boat is in
        for x in [1, (slips[0] + slips[1]) / 2, (slips[1] + slips[2]) / 2, (slips[2] + slips[3]) / 2, w - 2] {
            for z in z0 + 6..=z1 {
                for a in -2..=2i32 { if (0..w).contains(&(x + a)) { k.put(x + a, 0, z, GREY_WOOD); } }
                if z % 5 == 0 { for a in [-3, 3] { if (0..w).contains(&(x + a)) { for y in -4..=2 { k.put(x + a, y, z, SPRUCE_LOG); } k.put(x + a, 3, z, st(CONCRETE_WHITE, shape::SLAB)); } } }
                if z % 16 == 8 { k.prop(p::STREET_LAMP, x.clamp(1, w - 2) as f32 + 0.5, 1.0, z as f32 + 0.5, 1.0); }
            }
            k.put(x.clamp(1, w - 2), 1, z1, LANTERN);
        }
        for (i, x) in slips.iter().copied().enumerate() {
            for a in [-6, 6] { k.post(x + a, z0 + 5, 1, 12, STEEL_DARK); k.put(x + a, 13, z0 + 5, CONCRETE); }
            for a in -6..=6 { k.put(x + a, 12, z0 + 5, STEEL_DARK); }
            for a in [-3, 3] { for y in 1..12 { k.put(x + a, y, z0 + 7, CHAIN); } }
            for z in z0 + 6..=z0 + 10 { for a in -3..=3i32 { k.put(x + a, 0, z, if a.abs() == 3 { HAZARD } else { TREAD_PLATE }); } }
            if i % 2 == 0 { ferry(k, x, z0 + 11, (z1 - z0 - 14).min(58)); } else { let long = 40; let far = (z1 - z0 - 14 - long).max(4) as f32; let m = afloat(long); k.mover(v(x as f32 + 0.5, 0.5, z0 as f32 + 11.5), Motion::Slide { axis: 2, far, every: 130.0, rest: 0.30, late: 0.3 * i as f32 }, m); }
        }
        // out to the boats by five doors
        for x in slips.iter().copied().chain([w / 2]) { for a in -1..=1 { for y in 1..=4 { b.k.put(x + a, y, h.3, if y == 4 { VERDIGRIS } else { AIR }); } } }
    });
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


// ------------------------------------------------------------------ what it eats

const PACKING_G: Grand = Grand {
    sheets: &[Sheet { cols: &[24, 42, 24], rows: &[18, 36, 24], plan: &["WWG", "CHH", "Crr"] }],
    parts: &[('H', Hall(3, "one:butcher", Saw)), ('C', Rooms(5, "one:coldroom", "one:coldroom", Flat)), ('W', Rooms(4, "hall:lobby;offices+bath+messhall+store", "hall:hall;offices+coldroom+dorm", Flat)), ('G', Gate(4, "one:control", Flat)), ('r', Court(Rails))],
    high: (0, 7, 4),
    way: Some(12),
};
fn packing(k: &mut Work) {
    raise(k, &PACKING_G, &|b, l| {
        all(b, l.each('W').into_iter().chain(l.each('G')).collect(), 0, 4, REDBRICK);
        all(b, l.each('C'), 0, 5, Skin::Blank { wall: GLAZED_WHITE, joint: DARK_BRICK, every: 9 });
        let q = l.of('H');
        for z in [q.1 + 8, q.1 + 18, q.1 + 28] { b.hooks((q.0 + 3, z), (q.2 - 3, z), b.level(2) - 1, &[st(CONCRETE_WHITE, shape::WALL), st(GLAZED_OXBLOOD, shape::WALL), st(IRON, shape::THIN)]); }
        b.line_shaft((q.0 + 4, q.3 - 4), b.level(2) - 2, q.2 - q.0 - 8);
        for x in (q.0 + 8..q.2 - 6).step_by(11) { b.vat((x, q.3 - 6), b.level(0) + 1, 3, IRON, st(GLAZED_OXBLOOD, shape::CUBE)); }
        // up the outside of it a ramp with high sides. It goes one way
        let g = l.of('C');
        for i in 0..34 { let z = g.3 - i; let y = 1 + i * b.level(3) / 34; for a in 1..4 { let x = g.0 - a; if b.k.c.inside(x, y, z) { b.k.put(x, y, z, GREY_WOOD); if a != 2 { for h in 1..=3 { b.k.put(x, y + h, z, st(SPRUCE, shape::PANE)); } } if i % 6 == 0 { for h in 1..y { b.k.soft(x, h, z, st(SPRUCE_LOG, shape::WALL)); } } } } }
        for (x, z) in [(g.0 + 7, g.1 + 9), (g.0 + 16, g.1 + 9)] { for h in 0..26 { b.k.ring(x as f32 + 0.5, z as f32 + 0.5, 1.5, 2.8, b.level(5) + 1 + h, if h % 8 == 7 { st(IRON, shape::CUBE) } else { st(DARK_BRICK, shape::CUBE) }); } b.k.smoke(x, b.level(5) + 28, z); }
    });
}

/// Fourteen pipes as high as a church and full to the top, a long house on them in which belts run, and a tower with the buckets.
fn silos(k: &mut Work) {
    k.sheet(84, 4);
    let (w, d) = (k.w, k.d);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z * 3) % 7 == 0 { GRAVEL } else { COARSE_DIRT });
    let high = 46;
    let (x0, r) = (28, 4.9);
    for i in 0..7 { for j in 0..2 {
        let (x, z) = (x0 + i * 9, 18 + j * 11);
        for y in 0..=high { k.drum(x as f32, z as f32, r, y, y, if (y + i * 7) % 15 == 5 { CONCRETE } else { CONCRETE_RIB }); }
        k.disc(x as f32, z as f32, r, high + 1, CONCRETE);
    } }
    let q = (x0 - 7, 16, x0 + 58, 31);
    k.walls(q, high + 2, high + 7, CORRUGATED);
    k.floor((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), high + 1, |_, _| GREY_WOOD);
    k.roof(q, high + 8, Roof::Gable, CORRUGATED, 0);
    for x in (q.0 + 2..q.2).step_by(4) { for z in [q.1, q.3] { k.put(x, high + 4, z, pane_to(WINDOW, if z == q.1 { N } else { S })); k.put(x + 1, high + 4, z, pane_to(WINDOW, if z == q.1 { N } else { S })); } }
    // the tower with the buckets
    let t = (4, 12, 22, 34);
    let top = 68;
    k.walls(t, 1, top, CONCRETE);
    k.hollow((t.0 + 1, t.1 + 1, t.2 - 1, t.3 - 1), 1, top);
    for y in 1..=top { for x in [t.0, t.0 + 6, t.0 + 12, t.2] { for z in [t.1, t.3] { k.put(x, y, z, CONCRETE_RIB); } } }
    k.floor(t, 0, |_, _| CONCRETE);
    k.switchback((t.2 - 7, t.1 + 3), S, 5, 0, 60, GREY_WOOD, RAILING);
    for y in (6..top - 4).step_by(6) {
        k.floor((t.0 + 1, t.1 + 1, t.2 - 8, t.3 - 1), y, |_, _| GREY_WOOD);
        for z in t.1 + 11..t.3 { for x in t.2 - 7..t.2 { k.put(x, y, z, GREY_WOOD); } }
        for z in [t.1 + 4, t.1 + 5, t.1 + 15, t.1 + 16] { k.put(t.0, y + 3, z, pane_to(WINDOW, W)); k.put(t.2, y + 3, z, pane_to(WINDOW, E)); }
        for x in [t.0 + 4, t.0 + 9] { k.put(x, y + 3, t.1, pane_to(WINDOW, N)); k.put(x + 1, y + 3, t.1, pane_to(WINDOW, N)); }
    }
    k.roof(t, top + 1, Roof::Gable, CORRUGATED, 0);
    for s in 0..2 { for i in 0..10 { let late = i as f32 / 10.0; k.mover(v((t.0 + 4) as f32 + 0.5, 1.5, (t.1 + 8 + s * 6) as f32 + 0.5), Motion::Belt { axis: 1, far: 60.0, every: 34.0, late }, vec![([0, 0, 0], st(IRON, shape::SLAB))]); } for y in (6..top - 4).step_by(6) { k.put(t.0 + 4, y, t.1 + 8 + s * 6, AIR); } }
    k.strut((t.2, top - 4, 23), (q.0 + 6, high + 9, 23), st(PIPES, shape::WALL));
    // a shed below it for the wagons, and an office
    let s = (x0 - 6, 1, w - 6, 9);
    for x in s.0..=s.2 { for z in s.1..=s.3 { k.put(x, 9, z, st(CORRUGATED, shape::SLAB)); } if (x - s.0) % 8 == 0 { for z in [s.1, s.3] { k.post(x, z, 1, 8, st(STEEL_DARK, shape::WALL)); } } }
    track(k, (s.0, 0, 3), true, s.2 - s.0 + 1);
    for x in (s.0 + 3..s.2 - 14).step_by(15) { for a in 0..11 { for c in 0..5 { let rim = a == 0 || a == 10 || c == 0 || c == 4; k.put(x + a, 1, 3 + c, if a % 8 == 1 { STEEL_DARK } else { st(STEEL_DARK, shape::SLAB_TOP) }); if rim { for y in 2..5 { k.put(x + a, y, 3 + c, [RUST_PLATE, CORTEN, CLAD_BLUE][(x / 15) as usize % 3]); } } else { k.put(x + a, 4, 3 + c, st(HAY, shape::CUBE)); } } } }
    for (x, z) in [(t.0 + 2, t.3 - 2), (t.0 + 6, t.3 - 2), (t.0 + 9, t.3 - 2)] { k.bench(ST_WORKBENCH, x, 1, z, N); }
    for c in 0..5 { for y in 1..=5 { k.put(t.0 + 4 + c, y, t.1, if c < 1 { CONCRETE } else if y < 5 { if c == 2 && y < 3 { AIR } else { ROLLER } } else { CONCRETE_DARK }); } }
    k.door(t.0 + 6, 1, t.1, N, DOOR_STEEL);
    k.place("granary", (t.0 + 1, t.1 + 1, t.2 - 8, t.3 - 1), 1);
    k.sign(t.0 + 6, 6, t.1 - 1, N);
    k.entry(t.0 + 6, t.1 - 2);
    k.far([t.0, 0, t.1], [t.2 + 1, top + 6, t.3 + 1], 0.1, CONCRETE, CORRUGATED, false);
    k.far([q.0, 0, 13], [q.2 + 1, high + 12, 35], 0.1, CONCRETE_RIB, CORRUGATED, false);
}

/// Floodlights, a board with the score, and a bowl of seats for nine thousand, who can all see the same spot.
const STADIUM_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 114, 18], rows: &[18, 118, 18], plan: &["TGT", "WaW", "TWT"] }],
    parts: &[('T', Tower(3, "one:store", "one:lounge", Flat)), ('W', Rooms(2, "one:general", "one:tavern", Flat)), ('G', Gate(3, "one:council", Flat)), ('a', Court(Open))],
    high: (0, 6, 4),
    way: Some(6),
};
fn stadium(k: &mut Work) {
    raise(k, &STADIUM_G, &|b, l| {
        for c in ['T', 'G'] { all(b, l.each(c), 1, 3, Skin::Fins { fin: CONCRETE, glass: GLASS_DARK, band: CONCRETE_DARK }); }
        all(b, l.each('W'), 1, 2, Skin::Net { frame: CONCRETE, glass: GLASS_DARK });
        let q = l.of('a');
        let (cx, cz) = (middle(q).0 as f32 + 0.5, middle(q).1 as f32 + 0.5);
        // the field, and how far out a place is: a rectangle whose corners are round
        let far = |x: i32, z: i32| { let (a, c) = (((x as f32 + 0.5 - cx).abs() - 14.0).max(0.0), ((z as f32 + 0.5 - cz).abs() - 20.0).max(0.0)); a.hypot(c) };
        for z in q.1..=q.3 { for x in q.0..=q.2 {
            let e = far(x, z);
            let way = ((x as f32 + 0.5 - cx).abs() < 2.6 || (z as f32 + 0.5 - cz).abs() < 2.6) && e > 14.0;
            if e < 14.0 {
                let (a, c) = ((x as f32 - cx).abs() as i32, (z as f32 - cz).abs() as i32);
                let line = a == 24 && c <= 30 || c == 30 && a <= 24 || c == 0 && a <= 24 || ((a as f32).hypot(c as f32) - 8.0).abs() < 0.6;
                b.k.put(x, 0, z, if line { CONCRETE_WHITE } else if (z / 6) % 2 == 0 { GRASS } else { LITTER });
                continue;
            }
            if e < 18.0 || way { b.k.put(x, 0, z, if e < 18.0 { CORTEN } else { CONCRETE }); if way && e > 24.0 { for h in 1..=4 { b.k.put(x, h, z, AIR); } } if !way || e < 24.0 { if e < 18.0 { continue } } }
            let row = ((e - 18.0) / 1.45) as i32;
            let h = (row + 2).min(26);
            let roofed = way && h > 6;
            if way && !roofed { continue }
            for y in if roofed { 5 } else { 0 }..=h { b.k.put(x, y, z, if y < h { CONCRETE } else if row % 9 == 8 { CONCRETE_DARK } else { [CLAD_BLUE, CLAD_WHITE, CLAD_BLUE][(row / 9) as usize % 3] }); }
            // steps down between the blocks of seats
            let t = (z as f32 - cz).atan2(x as f32 - cx) * 24.0 / std::f32::consts::TAU;
            if (t - t.round()).abs() * e < 0.9 && !roofed { b.k.put(x, h, z, CONCRETE); b.k.put(x, h + 1, z, st(CONCRETE, shape::SLAB)); }
        } }
        b.k.place("arena", (middle(q).0 - 22, middle(q).1 - 28, middle(q).0 + 22, middle(q).1 + 28), 1);
        // a ring of roof over the last rows, held by masts that lean out
        for z in q.1..=q.3 { for x in q.0..=q.2 { let e = far(x, z); if (30.0..46.0).contains(&e) { let y = 32 + ((e - 30.0) * 0.25) as i32; b.k.put(x, y, z, if e as i32 % 6 == 0 { STEEL_DARK } else { st(CORRUGATED, shape::SLAB) }); } } }
        for c in l.each('T') {
            let (x, z) = middle(c);
            let y = b.level(3);
            for a in [-2, 2] { for e in [-2, 2] { for h in 1..44 { b.k.put(x + a, y + h, z + e, st(STEEL_DARK, shape::WALL)); if h % 6 == 0 { for s in -1..=1 { b.k.put(x + s, y + h, z + e, st(STEEL_DARK, shape::BEAM_X)); b.k.put(x + a, y + h, z + s, st(STEEL_DARK, shape::BEAM_Z)); } } } } }
            for a in -5..=5 { for h in 0..6 { b.k.put(x + a, y + 44 + h, z, if (a + h) % 2 == 0 { LAMP } else { STEEL_DARK }); } }
        }
        let y = 34;
        for a in -12..=12 { for h in 0..9 { b.k.put(middle(q).0 + a, y + h, q.3 - 3, if a == -12 || a == 12 || h == 0 || h == 8 { STEEL_DARK } else if h == 4 { GLYPH_AMBER } else { SCREEN }); } }
        for a in [-10, 10] { for h in 20..y { b.k.soft(middle(q).0 + a, h, q.3 - 2, st(STEEL_DARK, shape::WALL)); } }
    });
}

// ------------------------------------------------------------------ for the evening

const DINER_G: Grand = Grand {
    sheets: &[Sheet { cols: &[32, 10], rows: &[14, 10], plan: &["DD", "KK"] }],
    parts: &[('D', Hall(1, "one:cafe", Flat)), ('K', Rooms(1, "split:scullery/6,coldroom/3,toilets/2", "", Flat))],
    high: (1, 6, 3),
    way: Some(11),
};
fn diner(k: &mut Work) {
    raise(k, &DINER_G, &|b, l| {
        let q = l.of('D');
        b.clothe(l.all, 0, 1, Skin::Ribbon { wall: STEEL, glass: GLASS });
        let y = b.level(1);
        // a band of red round it, a band of light over that, and the corner is a tower with the word on it
        for x in l.all.0 - 1..=l.all.2 + 1 { for z in [l.all.1 - 1, l.all.3 + 1] { if b.outside(x, y, z) { b.k.put(x, y, z, CLAD_RED); b.k.put(x, y - 1, z, st(NEON_BAR_PINK, shape::CARPET)); } } }
        for z in l.all.1..=l.all.3 { for x in [l.all.0 - 1, l.all.2 + 1] { if b.outside(x, y, z) { b.k.put(x, y, z, CLAD_RED); b.k.put(x, y - 1, z, st(NEON_BAR_PINK, shape::CARPET)); } } }
        let (sx, sz) = (q.0 + 5, q.1 + 3);
        for h in 1..13 { for a in -2..=2i32 { for c in -1..=1i32 { b.k.put(sx + a, y + h, sz + c, if c == -1 && a.abs() < 2 && h > 2 && h < 11 { [TUBE_E, TUBE_A, TUBE_T, TUBE_S][((10 - h) / 2) as usize % 4] } else if a.abs() == 2 { st(NEON_BAR_CYAN, shape::CUBE) } else { STEEL }); } } }
        for x in (q.0 + 4..q.2 - 3).step_by(4) { let f = b.level(0) + 1; if (x - middle(q).0).abs() > 3 { b.k.prop(p::BOOTH, x as f32 - 0.55, f as f32, q.1 as f32 + 2.4, 1.0); b.k.prop(p::BOOTH, x as f32 + 1.55, f as f32, q.1 as f32 + 2.4, 3.0); b.k.prop(p::TABLE, x as f32 + 0.5, f as f32, q.1 as f32 + 2.4, 1.0); } }
        b.k.prop(p::JUKEBOX, q.2 as f32 - 0.6, b.level(0) as f32 + 1.0, q.1 as f32 + 5.5, 3.0);
    });
}

const PICTURES_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 26, 14], rows: &[18, 48, 16], plan: &["LTL", "AAA", "XXX"] }],
    parts: &[('T', Tower(6, "one:lobby", "one:lounge", Flat)), ('L', Rooms(4, "one:lounge", "hall:hall;office+lounge", Flat)), ('A', Hall(4, "one:auditorium", Flat)), ('X', Hall(4, "one:backstage", Flat))],
    high: (0, 6, 4),
    way: Some(4),
};
fn pictures(k: &mut Work) {
    raise(k, &PICTURES_G, &|b, l| {
        let t = l.of('T');
        b.clothe(t, 1, 6, Skin::Piers { stone: GLAZED_OXBLOOD, panel: BRASS, glass: GLASS_AMBER });
        all(b, l.each('L'), 1, 4, Skin::Blank { wall: GLAZED_WHITE, joint: GLAZED_OXBLOOD, every: 5 });
        all(b, l.each('A').into_iter().chain(l.each('X')).collect(), 0, 4, Skin::Blank { wall: DARK_BRICK, joint: BROWN_BRICK, every: 9 });
        // a roof over the pavement with a hundred bulbs under it, tonight's picture along its edge, and the name up the front as high as the house and half as high again
        let (x0, x1, y) = (t.0 - 6, t.2 + 6, b.level(1) - 1);
        for x in x0..=x1 { for z in (t.1 - 4).max(0)..t.1 { b.k.put(x, y, z, if (x + z) % 2 == 0 { BULBS } else { GILT }); b.k.put(x, y + 1, z, if z == (t.1 - 4).max(0) || x == x0 || x == x1 { if x % 2 == 0 { GLYPH_AMBER } else { LAMP_TUBE } } else { STEEL_DARK }); } }
        let (bx, top) = (middle(t).0, b.level(6) + 14);
        for h in y + 3..top { for c in 1..4 { let z = t.1 - c; if b.k.c.inside(bx, h, z) { b.k.put(bx, h, z, if c == 3 || h == top - 1 { BULBS } else { GLYPH_RED }); } } }
        for h in b.level(6) + 1..top - 1 { for a in -1..=1 { b.k.put(bx + a, h, t.1, if a == 0 { GILT } else { st(GILT, shape::WALL) }); } }
        b.k.mover(v(bx as f32 + 0.5, top as f32 + 2.5, t.1 as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.06 }, (-2..=2i16).flat_map(|a| (-2..=2i16).filter(move |h| a.abs() + h.abs() < 3).map(move |h| ([a, h, 0], if a == 0 && h == 0 { LAMP_WARM } else { st(GILT, shape::PANE) }))).collect());
    });
}

const GALLERIA_G: Grand = Grand {
    sheets: &[Sheet { cols: &[34, 20, 34], rows: &[30, 20, 30], plan: &["SaS", "bDb", "SaS"] }],
    parts: &[('S', Rooms(4, "one:department", "hall:hall;tailor+books+offices+gym+flat", Flat)), ('a', Hall(3, "one:market", Glass)), ('b', Hall(3, "one:market", Glass)), ('D', Hall(4, "one:cafe", Dome(1.0)))],
    high: (0, 7, 4),
    way: Some(5),
};
fn galleria(k: &mut Work) {
    raise(k, &GALLERIA_G, &|b, l| {
        all(b, l.each('S'), 1, 4, WHITE);
        let d = l.of('D');
        b.fountain(middle(d).0, middle(d).1, 2);
        // the dome is of glass, on ribs
        let y = b.level(4) + 1;
        let (x, z) = middle(d);
        for h in 0..14 { let r = (100.0 - (h * h) as f32 * 0.62).max(0.0).sqrt(); b.k.ring(x as f32 + 0.5, z as f32 + 0.5, r - 1.2, r, y + h, if h % 5 == 0 { st(VERDIGRIS, shape::CUBE) } else { st(GLASS, shape::CUBE) }); }
        for c in ['a', 'b'] { for q in l.each(c) { let (x, z) = middle(q); b.great_lamp((x, z), b.level(3) - 4, 3, 4); } }
        // galleries along the arcades, one over the other, with shops behind them
        for c in ['a', 'b'] { for q in l.each(c) {
            let along_x = c == 'b';
            for f in 1..3 { let y = b.level(f); let (n, w) = if along_x { (q.2 - q.0 - 1, q.3 - q.1 - 1) } else { (q.3 - q.1 - 1, q.2 - q.0 - 1) }; for i in 0..n { for s in [0, 1, 2, w - 3, w - 2, w - 1] { let (px, pz) = if along_x { (q.0 + 1 + i, q.1 + 1 + s) } else { (q.0 + 1 + s, q.1 + 1 + i) }; b.k.put(px, y, pz, TERRAZZO); if s == 2 || s == w - 3 { b.k.put(px, y + 1, pz, st(WROUGHT, shape::PANE)); } } } }
        } }
    });
}

// ------------------------------------------------------------------ where people live

const ESTATE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 22, 14, 22, 28], rows: &[18, 20, 18, 32], plan: &["AAgBB", "....p", "CC.DD", "..y.."] }, Sheet { cols: &[20, 22, 14, 22, 28], rows: &[18, 20, 18, 32], plan: &["AAgBB", "p....", "..CC.", "DD..y"] }],
    parts: &[
        ('A', Tower(20, "hall:lobby;flat", "hall:hall;flat", Flat)),
        ('B', Tower(24, "hall:lobby;flat", "hall:hall;flat", Flat)),
        ('C', Tower(16, "hall:lobby;flat", "hall:hall;flat", Flat)),
        ('D', Tower(22, "hall:lobby;flat", "hall:hall;flat", Flat)),
        ('.', Court(Grove)),
        ('g', Court(Paved)),
        ('p', Court(Parade)),
        ('y', Court(Yard)),
    ],
    high: (0, 4, 3),
    way: Some(6),
};
fn estate(k: &mut Work) {
    raise(k, &ESTATE_G, &|b, l| {
        for (c, n, s) in [
            ('A', 20, Skin::Homes { wall: RED_BRICK, slab: CONCRETE, rail: RAILING, hue: [RED_BRICK, BROWN_BRICK, CONCRETE] }),
            ('B', 24, BROWNBRICK),
            ('C', 16, Skin::Homes { wall: CONCRETE_PANEL, slab: CONCRETE_DARK, rail: RAILING, hue: [CLAD_BLUE, CONCRETE, CORTEN] }),
            ('D', 22, RAW),
        ] { let q = l.of(c); b.clothe(q, 1, n, s); b.crown(q, n, if n % 4 == 0 { Crown::Tanks } else { Crown::Mast(10) }); }
        // a letter on each, so that one finds one's way home
        for (c, n, m) in [('A', 20, TUBE_A), ('B', 24, TUBE_E), ('C', 16, TUBE_K), ('D', 22, TUBE_S)] { let q = l.of(c); for a in 0..3 { for h in 0..3 { b.k.put(q.0 + 3 + a, b.level(n) - 7 + h, q.1 - 1, if a == 1 && h == 1 { st(m, shape::PANEL + S as u16) } else { half_n(STEEL_DARK) }); } } }
    });
}

const MOTEL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[22, 38, 18], rows: &[18, 28, 16], plan: &["L.W", "W.W", "WWW"] }],
    parts: &[('L', Rooms(2, "one:lobby", "hall:hall;office+flat", Flat)), ('W', Rooms(2, "hall:hall;guestroom+bath+guestroom", "hall:hall;guestroom+bath+guestroom", Flat)), ('.', Court(Open))],
    high: (0, 4, 3),
    way: Some(11),
};
fn motel(k: &mut Work) {
    raise(k, &MOTEL_G, &|b, l| {
        all(b, l.each('W'), 0, 2, Skin::Blank { wall: PLASTER_TEAL, joint: CONCRETE_WHITE, every: 6 });
        for q in l.each('L') { b.clothe(q, 1, 2, Skin::Ribbon { wall: CONCRETE_WHITE, glass: GLASS }); }
        let q = l.each('.').into_iter().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("a court");
        for z in q.1 - 1..=q.3 { for x in q.0..=q.2 { b.k.put(x, 0, z, if (x + z) % 8 == 0 { PAVER_DARK } else { PAVER_WARM }); } }
        // a pool nobody has been seen in, with a light in it
        let (x, z) = (middle(q).0, q.3 - 14);
        b.k.pool((x - 9, z - 5, x + 9, z + 5), 0, 2, TILE_TEAL);
        for a in [-10, 10] { for c in [-6, 6] { b.k.soft(x + a, 1, z + c, st(LAMP_WARM, shape::WALL)); } }
        for a in (-8..=8).step_by(4) { b.k.prop(p::BENCH, (x + a) as f32 + 0.5, 1.0, z as f32 + 7.6, 0.0); }
        super::hearth::balconies(b, q, 1..2);
        // the sign, which can be seen from the other side of the plain
        let sx = q.0 + 2;
        for h in 1..26 { for a in [0, 3] { b.k.put(sx + a, h, 1, st(STEEL_DARK, shape::WALL)); } }
        for h in 12..26 { for a in -1..=4 { b.k.put(sx + a, h, 1, if h == 12 || h == 25 || a == -1 || a == 4 { st(NEON_BAR_PINK, shape::CUBE) } else if h > 20 { GLYPH_CYAN } else { [GLYPH_RED, GLYPH_AMBER][(h / 3) as usize % 2] }); } }
    });
}

fn trailers(k: &mut Work) {
    k.sheet(14, 3);
    let (w, d) = (k.w, k.d);
    let c = w / 2;
    // two lanes, and one across
    let lanes = [w / 4, w * 3 / 4];
    for z in 0..d { for x in 0..w { let lane = lanes.iter().any(|l| (x - l).abs() <= 2) || z < 3 || (z - d / 2).abs() <= 2; k.put(x, 0, z, if lane { GRAVEL } else if hash01(x as u64 * 313 + z as u64, &[3]) < 0.25 { COARSE_DIRT } else { GRASS }); } }
    let paint = [(CORRUGATED, CLAD_BLUE), (SIDING_WHITE, GLAZED_GREEN), (STEEL, CORTEN), (SIDING_PEELING, CLAD_RED), (CLAD_WHITE, BROWN_BRICK), (CORRUGATED_RUST, STEEL_DARK), (SIDING_TEAL, CLAD_WHITE), (SIDING_YELLOW, CORTEN)];
    let mut i = 0usize;
    for lane in lanes {
        for left in [true, false] {
            for z in [5, 17, 29, 44, 56, 67] {
                if z + 6 >= d { continue }
                i += 1;
                // (somebody left, and there are only the blocks)
                let (x0, x1) = if left { ((lane - 19).max(2), lane - 5) } else { (lane + 5, (lane + 19).min(w - 3)) };
                if (i + k.o.seed as usize) % 11 == 4 { for x in [x0 + 2, x1 - 2] { k.put(x, 1, z + 2, CONCRETE); } continue }
                let (m, band) = paint[(i + k.o.seed as usize) % paint.len()];
                let q = (x0, z, x1, z + 5);
                k.walls(q, 1, 1, band);
                k.floor((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 1, |_, _| GREY_WOOD);
                k.walls(q, 2, 4, m);
                k.hollow((q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 2, 4);
                k.floor((q.0 + 1, q.1, q.2 - 1, q.3), 5, |_, _| m);
                for zz in q.1..=q.3 { for x in [q.0, q.2] { k.put(x, 5, zz, st(m, shape::SLAB)); } }
                let (face, dir) = if left { (x1, E) } else { (x0, W) };
                let out = if left { 1 } else { -1 };
                k.door(face, 2, z + 2, dir, DOOR_STEEL);
                for zz in z + 1..=z + 3 { k.put(face + out, 1, zz, GREY_WOOD); k.put(face + out * 2, 1, zz, st(GREY_WOOD, shape::STAIR + ((dir + 2) % 4) as u16)); }
                for zz in [z + 1, z + 3] { k.put(face + out, 2, zz, st(SPRUCE, shape::FENCE)); }
                k.put(face, 3, z + 4, pane_to(WINDOW, dir));
                for x in [x0 + 3, x0 + 4, x1 - 4, x1 - 3] { k.put(x, 3, q.1, pane_to(WINDOW, N)); k.put(x, 3, q.3, pane_to(WINDOW, S)); }
                k.room("flat", (q.0 + 1, q.1 + 1, q.2 - 1, q.3 - 1), 2, 5);
                k.fill((x0 + 1, 1, q.3 + 1), (x0 + 2, 1, q.3 + 1), st(STEEL, shape::WALL));
                k.prop([p::CHAIR, p::BICYCLE, p::BARREL, p::TRASH, p::LAUNDRY, p::CRATE_S][i % 6], (x0 + x1) as f32 * 0.5, 1.0, q.3 as f32 + 2.5, 2.0);
            }
        }
    }
    // the gate is two posts and a lamp; post boxes in a row; a tap in the middle for everybody
    for x in [c - 6, c + 6] { k.post(x, 0, 1, 6, st(SPRUCE_LOG, shape::WALL)); }
    for x in c - 6..=c + 6 { k.put(x, 7, 0, st(SPRUCE_LOG, shape::BEAM_X)); }
    for a in [-3, 0, 3] { k.put(c + a, 6, 0, LANTERN); }
    k.sign(c, 7, 0, N);
    for x in 0..6 { k.prop(p::MAILBOX, (c + 8 + x) as f32 + 0.5, 1.0, 1.0, 0.0); }
    for z in [d / 2 - 1, d / 2 + 1] { k.put(c, 1, z, st(CONCRETE, shape::SLAB)); }
    k.put(c, 1, d / 2, st(STEEL, shape::POST));
    let t = k.native();
    for (x, z) in [(c, d - 5), (c - 2, 12), (c + 1, 26), (c, 52)] { k.tree(t, x, 1, z); }
    k.entry(c, 0);
    for lane in lanes { k.far([(lane - 19).max(2), 0, 3], [lane - 4, 6, d - 4], 0.0, CORRUGATED, CORRUGATED, true); k.far([lane + 5, 0, 3], [(lane + 20).min(w - 2), 6, d - 4], 0.0, SIDING_WHITE, CORRUGATED, true); }
}
/// A window set in a wall that looks to that side.
fn pane_to(m: Id, dir: usize) -> State {
    st(m, shape::PANEL + ((dir + 2) % 4) as u16)
}

const BROADCAST_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 24, 20], rows: &[18, 24, 16], plan: &["WGW", "WTW", "WWW"] }],
    parts: &[('T', Tower(9, "one:control", "hall:hall;office+signal", Flat)), ('W', Rooms(4, "hall:lobby;newsroom+office+studio", "hall:hall;studio+offices+lounge", Flat)), ('G', Hall(3, "one:concert", Flat))],
    high: (0, 6, 4),
    way: Some(4),
};
/// Everybody in the country has heard what goes on in here. The red lamp over the door means that somebody is talking; it has not gone out for years.
fn broadcast(k: &mut Work) {
    raise(k, &BROADCAST_G, &|b, l| {
        all(b, l.each('W').into_iter().chain(l.each('G')).collect(), 1, 4, Skin::Ribbon { wall: TRAVERTINE, glass: GLASS_DARK });
        let t = l.of('T');
        b.clothe(t, 1, 9, Skin::Piers { stone: TRAVERTINE, panel: BRASS, glass: GLASS_DARK });
        // the mast: lattice, in red and white, as high again as everything under it, with a bowl half way up
        let (x, z) = middle(t);
        let (y, high) = (b.level(9) + 1, 110);
        for h in 0..high.min(b.k.c.h - y - 4) {
            let r = if h < 20 { 5 } else if h < 48 { 3 } else if h < 80 { 1 } else { 0 };
            let m = if (h / 10) % 2 == 0 { CLAD_RED } else { CONCRETE_WHITE };
            if r == 0 { b.k.put(x, y + h, z, st(m, shape::WALL)); continue }
            for (a, c) in [(-r, -r), (r, -r), (-r, r), (r, r)] { b.k.put(x + a, y + h, z + c, st(m, if r > 1 { shape::CUBE } else { shape::WALL })); }
            if h % (r * 2) == 0 { for a in -r + 1..r { b.k.put(x + a, y + h, z - r, st(m, shape::BEAM_X)); b.k.put(x + a, y + h, z + r, st(m, shape::BEAM_X)); b.k.put(x - r, y + h, z + a, st(m, shape::BEAM_Z)); b.k.put(x + r, y + h, z + a, st(m, shape::BEAM_Z)); } }
        }
        for (h, r) in [(46, 6.5f32), (47, 7.5), (48, 7.5)] { b.k.ring(x as f32 + 0.5, z as f32 + 0.5, if h == 46 { 0.0 } else { 6.2 }, r, y + h, if h == 46 { st(STEEL_DARK, shape::CUBE) } else { st(GLASS_DARK, shape::CUBE) }); }
        for s in 0..8 { let a = s as f32 / 8.0 * std::f32::consts::TAU; b.k.prop(p::DISH, x as f32 + 0.5 + a.cos() * 7.0, (y + 49) as f32, z as f32 + 0.5 + a.sin() * 7.0, (s % 4) as f32); }
        b.k.put(x, (y + high).min(b.k.c.h - 3), z, NEON_RED);
        let g = l.of('G');
        for a in -6..=6 { b.k.put(middle(g).0 + a, b.level(1) + 1, g.1 - 1, half_n(if a % 3 == 0 { NEON_RED } else { GLYPH_RED })); }
    });
}
