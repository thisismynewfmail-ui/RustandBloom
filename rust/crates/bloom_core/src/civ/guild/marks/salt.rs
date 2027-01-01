//! Saltmarch: what it is known by.
//!
//! Most of it has been something else. There is a keel in the roof of the customs house and a deck in the floor of the hospital; the harbour wall is hulls, filled with stones. All of it smells of tar, and all of it is
//! turned a little toward the water, like people who have heard their name. What is brought in is written down. What comes in by itself is not.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::deep::END, SALT;
    SEA_FORT "the sea fort" Mega (146, 132) 8 (2, 4) Grand 6 "one:barracks" "", "ruler,guard*18,sailor*20,cook*5,shipwright*4,captain*2,medic*2", MEGA_HULK (0, 1) Crown sea_fort;
    SHIPYARD "the great shipyard" Mega (138, 128) 4 (1, 4) Open 8 "one:boatshop" "", "ruler,shipwright*24,labourer*14,smith*4,porter*6,foreman*4,sailor*6", BOATYARD (0, 1) Crown shipyard;
    CUSTOMS "the custom house" Civic (84, 72) 5 (1, 4) Grand 6 "one:council" "", "mayor,clerk*12,guard*5,sailor*3,caretaker*2", TOWN_HALL (180, 2800) Centre customs;
    COASTGUARD "the coastguard" Civic (76, 72) 5 (0, 4) House 5 "one:police" "", "captain,guard*14,sailor*4,clerk*2,medic", WATCH_HOUSE (150, 2300) Centre coastguard;
    FISH_HALL "the fish hall" Shop (104, 74) 3 (0, 4) Open 6 "one:fishery" "", "seller*16,fisher*12,porter*8,cook*3", MARKET_HALL (140, 1700) Inner fish_hall;
    SEAMENS_HOSPITAL "the seamen's hospital" Civic (94, 84) 4 (0, 4) House 5 "one:ward" "", "surgeon*2,medic*7,nurse*12,priest,cook*2", HOSPITAL (180, 2400) Middle seamens_hospital;
    BONDED "the bonded stores" Craft (118, 66) 5 (0, 4) Bay 5 "one:warehouse" "", "porter*16,clerk*4,guard*4", WAREHOUSE (130, 1400) Outer bonded;
    LIGHT_FORT "the great light" Works (64, 62) 15 (0, 4) Blank 5 "one:keeper" "", "keeper*3,guard*4,sailor*2,engineer", LIGHTHOUSE (120, 2600) Outer light_fort;
    CANNERY_ROW "cannery row" Craft (112, 76) 3 (0, 3) Bay 6 "one:factory" "", "labourer*22,foreman*3,fisher*6,mechanic*2", FACTORY (160, 1700) Outer cannery_row;
    SAILORS_REST "sailors' rest" Table (78, 70) 4 (0, 3) House 5 "one:tavern" "", "landlord,waiter*12,cook*5,minstrel*4,dancer*4", INN (130, 1300) Inner sailors_rest;
    ROPEWALK "the long ropewalk" Craft (150, 40) 3 (0, 3) Bay 6 "one:weaving" "", "labourer*14,foreman*2,weaver*6", WEAVER (150, 1900) Outer ropewalk;
    PILOT_HOUSES "the pilots' rows" Home (86, 72) 4 (0, 2) House 4 "hall:hall;flat" "", "landlord,caretaker*2", TENEMENT (140, 700) Middle pilot_houses;
    CAPTAINS_ROW "the captains' house" Home (82, 74) 3 (3, 4) House 5 "one:lobby" "", "servant*6,cook*2,guard*2,gardener*2", MANSION (150, 1400) Outer captains_row;
}

/// A mast with its yards and its ropes, and sails on them that fill.
fn mast(b: &mut crate::civ::guild::Build, (x, z): (i32, i32), y: i32, high: i32, sails: bool) {
    for h in 0..high { b.k.soft(x, y + h, z, if h < high / 2 { SPRUCE_LOG } else { st(SPRUCE_LOG, shape::WALL) }); }
    for (i, h) in [high * 2 / 5, high * 3 / 5, high * 4 / 5].into_iter().enumerate() {
        let w = 8 - i as i32 * 2;
        for a in -w..=w { b.k.soft(x + a, y + h, z, st(SPRUCE, shape::BEAM_X)); }
        if sails { let sheet = (-w + 1..w).flat_map(|a| (1..(high / 6)).map(move |d| ([a as i16, -d as i16, 0], st(SAILCLOTH, shape::PLATE)))).collect(); b.moves(v(x as f32 + 0.5, (y + h) as f32 + 0.5, z as f32 - 0.5), Motion::Swing { axis: 0, far: 0.13, every: 6.0 + i as f32, late: i as f32 * 0.2 }, sheet, false); }
    }
}
/// A crane with a long neck that turns.
fn derrick(b: &mut crate::civ::guild::Build, (x, z): (i32, i32), y: i32, high: i32, neck: i32) {
    for h in 0..high { for (a, c) in [(0, 0), (1, 0), (0, 1), (1, 1)] { b.k.put(x + a, y + h, z + c, if h % 4 == 3 { RIVETED } else { st(STEEL_DARK, shape::WALL) }); } }
    let mut j: Vec<([i16; 3], State)> = (-5..neck as i16).map(|a| ([a, a.max(0) / 3, 0], STEEL_DARK)).collect();
    j.extend((-5..-2i16).flat_map(|a| [([a, -1, 0], CONCRETE), ([a, 1, 0], CONCRETE)]));
    let tip = (neck - 1) as i16;
    j.extend((1..(high * 2 / 3) as i16).map(|h| ([tip, tip / 3 - h, 0], CHAIN)));
    j.push(([tip, tip / 3 - (high * 2 / 3) as i16, 0], st(IRON, shape::WALL)));
    let late = b.k.r.f32();
    b.moves(v(x as f32 + 1.0, (y + high) as f32 + 0.5, z as f32 + 1.0), Motion::Swing { axis: 1, far: 1.1, every: 52.0, late }, j, true);
}

const FORT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 28, 18, 28, 18, 20], rows: &[18, 34, 20, 30, 18], plan: &["TWWGWT", "W....W", "W.KK.W", "WWKKWW", "TWWWWT"] }],
    parts: &[('T', Tower(6, "one:armoury", "hall:hall;barracks+office", Teeth)), ('W', Rooms(3, "hall:hall;armoury+store+messhall+smithy+barracks", "hall:hall;barracks+office+dorm+bath", Teeth)), ('G', Gate(4, "one:guardpost", Teeth)), ('K', Tower(8, "one:guild", "hall:hall;office+bedroom+library+dining+study", Own)), ('.', Court(Parade))],
    high: (1, 5, 4),
    way: None,
};
fn sea_fort(k: &mut Work) {
    raise(k, &FORT_G, &|b, l| {
        let g = l.of('G');
        for z in [g.1 + 3, g.3 - 3] { b.portcullis(middle(g).0, 4, 1, 4, z); }
        let t = l.each('T');
        for q in &t { b.searchlight((middle(*q).0, b.level(6) + 2, middle(*q).1)); }
        // guns on the wall, every one of them looking out
        for w in l.each('W') { let y = b.level(3) + 1; if w.1 == l.all.1 { for x in (w.0 + 4..w.2 - 2).step_by(7) { for a in 0..4 { b.k.put(x, y + 1, w.1 - 1 + a, st(IRON, shape::BEAM_Z)); } b.k.put(x, y, w.1 + 2, DARK_OAK); } } }
        // a whole ship was put on the roof of the keep, to save timber
        let k0 = l.of('K');
        mast(b, (middle(k0).0, middle(k0).1 - 6), b.level(8) + 12, 30, true);
        mast(b, (middle(k0).0, middle(k0).1 + 9), b.level(8) + 12, 24, true);
    });
}

const YARD_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 30, 20, 30, 28], rows: &[18, 70, 28], plan: &["WWGWW", "SDDDB", "SDDDB"] }],
    parts: &[('W', Rooms(3, "hall:lobby;offices+workshop+messhall+store", "hall:hall;office+dorm+studio", Own)), ('G', Gate(4, "one:control", Own)), ('S', Rooms(3, "one:joinery", "one:weaving", Own)), ('B', Hall(4, "one:boatshop", Own)), ('D', Court(Open))],
    high: (0, 7, 4),
    way: None,
};
fn shipyard(k: &mut Work) {
    raise(k, &YARD_G, &|b, l| {
        let q = l.each('D').into_iter().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("a dock");
        for z in q.1..=q.3 { for x in q.0..=q.2 { b.k.put(x, 0, z, if (x + z) % 9 == 0 { GREY_WOOD } else { COBBLE }); } }
        // a ship on the slip: ribs first, and planks as far up as they have got
        let (cx, z0, z1) = (q.0 + 22, q.1 + 8, q.3 - 10);
        let long = (z1 - z0) as f32;
        for z in z0..=z1 {
            let t = (z - z0) as f32 / long;
            let w = 11.0 * (1.0 - (2.0 * t - 0.9).abs().powf(2.6)).max(0.05);
            let sheer = 9.0 + (2.0 * t - 1.0).powi(2) * 6.0;
            b.k.put(cx, 1, z, DARK_OAK);
            for h in 1..=sheer as i32 { let s = (w * (h as f32 / sheer).powf(0.55)).round() as i32; let rib = (z - z0) % 4 == 0; let planked = (h as f32) < sheer * (0.55 + 0.35 * t); if rib || planked { for x in [cx - s, cx + s] { b.k.put(x, h + 1, z, if rib { DARK_OAK } else { SPRUCE }); } } if h as f32 >= sheer - 1.0 && rib { for x in cx - s..=cx + s { b.k.soft(x, h + 1, z, st(SPRUCE, shape::SLAB_TOP)); } } }
        }
        for z in (z0 + 4..z1).step_by(9) { for s in [-1, 1] { for h in 1..14 { b.k.soft(cx + s * 14, h, z, st(SPRUCE, shape::POST)); } for a in 0..3 { for dz in 0..9 { b.k.soft(cx + s * (12 + a), 7, z + dz, st(SPRUCE, shape::SLAB)); b.k.soft(cx + s * (12 + a), 12, z + dz, st(SPRUCE, shape::SLAB)); } } } }
        mast(b, (cx, z0 + 22), 12, 34, false);
        mast(b, (cx, z0 + 54), 12, 30, false);
        for (x, z) in [(q.2 - 20, q.1 + 14), (q.2 - 20, q.1 + 56)] { derrick(b, (x, z), 1, 26, 22); }
        // what has just come out of the saw
        for z in (q.1 + 30..q.1 + 48).step_by(6) { for x in q.2 - 14..q.2 - 3 { for h in 1..4 { b.k.put(x, h, z, st(SPRUCE_LOG, shape::BEAM_X)); b.k.put(x, h, z + 1, st(SPRUCE_LOG, shape::BEAM_X)); } } }
    });
}

const CUSTOMS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 16, 14, 16, 14], rows: &[18, 28, 18], plan: &["WWTWW", "W...W", "WHHHW"] }],
    parts: &[('T', Tower(7, "one:lobby", "hall:hall;office+study", Cap)), ('W', Rooms(4, "hall:lobby;offices+strongroom+library+store", "hall:hall;office+offices+study+guestroom", Own)), ('H', Hall(3, "one:council", Own)), ('.', Court(Yard))],
    high: (1, 6, 4),
    way: None,
};
fn customs(k: &mut Work) {
    raise(k, &CUSTOMS_G, &|b, l| {
        let t = l.of('T');
        b.k.dial((middle(t).0, b.level(6) + 1, t.1 - 1), N, 3, CONCRETE_WHITE, BRASS, IRON);
        b.k.hands(v(middle(t).0 as f32 + 0.5, b.level(6) as f32 + 1.5, t.1 as f32 - 1.4), N, 2, IRON);
        b.great_lamp(middle(l.of('H')), b.level(3) - 6, 4, 6);
        for s in [-10, 10] { b.pole(middle(t).0 + s, (t.1 - 3).max(1), 13); }
    });
}

const GUARD_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 14, 20], rows: &[16, 30, 18], plan: &["TWGW", "B..C", "BSCC"] }],
    parts: &[('T', Tower(7, "one:guardpost", "hall:hall;office+interrogation", Teeth)), ('W', Rooms(3, "hall:lobby;police+office+armoury", "hall:hall;office+messhall+study", Own)), ('G', Gate(3, "one:armoury", Own)), ('B', Rooms(3, "one:enginebay", "hall:hall;barracks+bath", Own)), ('S', Rooms(2, "one:boatshop", "hall:hall;barracks+store", Own)), ('C', Rooms(4, "hall:hall;cells+interrogation", "hall:hall;cells", Own)), ('.', Court(Yard))],
    high: (0, 5, 4),
    way: None,
};
fn coastguard(k: &mut Work) {
    raise(k, &GUARD_G, &|b, l| {
        let t = l.of('T');
        b.searchlight((middle(t).0, b.level(7) + 2, middle(t).1));
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        for s in [-6, 6] { b.k.put(middle(g).0 + s, 4, g.1 - 1, st(POLICE_LAMP, shape::POST)); }
        for q in l.each('C') { super::crown::bars_on(b, q); }
        mast(b, (middle(l.of('.')).0 + 8, middle(l.of('.')).1), 1, 24, false);
    });
}

const FISH_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 26, 26, 26], rows: &[14, 34, 16], plan: &["WWGW", "CHHH", "CIII"] }],
    parts: &[('H', Hall(3, "one:fishery", Own)), ('I', Rooms(2, "one:coldroom", "one:store", Own)), ('C', Rooms(3, "hall:hall;offices+smokehouse+scullery", "hall:hall;office+flat+store", Own)), ('W', Rooms(2, "one:restaurant", "hall:hall;guestroom+lounge", Own)), ('G', Gate(3, "one:offices", Own))],
    high: (0, 6, 4),
    way: None,
};
fn fish_hall(k: &mut Work) {
    raise(k, &FISH_G, &|b, l| {
        let q = l.of('H');
        for z in [q.1 + 9, q.1 + 24] { b.hooks((q.0 + 3, z), (q.2 - 3, z), b.level(2), &[st(CLAD_BLUE, shape::WALL), st(CONCRETE_WHITE, shape::WALL), st(IRON, shape::THIN)]); }
        b.crane(q, b.level(3) - 1, Some(st(SPRUCE, shape::CUBE)));
    });
}

const SEAMEN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 16, 18, 16, 18], rows: &[16, 34, 26], plan: &["WWGWW", "P.K.P", "P,W,P"] }],
    parts: &[('W', Rooms(3, "hall:lobby;reception+surgery+apothecary+kitchen", "hall:hall;office+guestroom+study", Own)), ('G', Gate(3, "one:council", Own)), ('P', Rooms(3, "one:ward", "one:ward", Own)), ('K', Hall(3, "one:chapel", Own)), ('.', Court(Garden)), (',', Court(Beds))],
    high: (0, 5, 4),
    way: None,
};
fn seamens_hospital(k: &mut Work) {
    raise(k, &SEAMEN_G, &|b, l| { for q in l.each('P') { let (x, z) = middle(q); b.arms_over((x - 2, z), b.level(1) - 1, 3); } });
}

const BOND_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 18, 18, 18, 18, 18], rows: &[38, 16], plan: &["SSSSST", "yyyyyT"] }],
    parts: &[('S', Rooms(5, "one:warehouse", "one:warehouse", Gable(1.1))), ('T', Tower(6, "one:offices", "hall:hall;office+strongroom+store", Teeth)), ('y', Court(Yard))],
    high: (0, 5, 4),
    way: None,
};
fn bonded(k: &mut Work) {
    raise(k, &BOND_G, &|b, l| {
        let q = l.of('S');
        // one gable to every eighteen paces, and a beam with a rope in each
        for x in (q.0 + 9..q.2 - 5).step_by(18) { for f in b.faces(0).into_iter().filter(|f| f.dir == N && { let p = f.at(0, 0).0; p <= x && x < p + f.len }) { b.hoist(&f, x - f.at(0, 0).0, b.level(5) - 1, 2, SAILCLOTH); } for h in 1..b.level(5) { for z in [q.1 - 1] { if b.outside(x + 9, h, z) { b.k.soft(x + 9, h, z, st(SPRUCE, shape::POST)); } } } }
    });
}

const LIGHT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 16], rows: &[16, 20, 14], plan: &["WGW", "WLW", "TWT"] }],
    parts: &[('L', Tower(15, "one:keeper", "hall:hall;store+office+guardpost", Flat)), ('W', Rooms(2, "hall:hall;boiler+store+messhall", "hall:hall;barracks+office+bedroom", Teeth)), ('T', Tower(4, "one:armoury", "one:guardpost", Teeth)), ('G', Gate(2, "one:guardpost", Teeth))],
    high: (1, 5, 4),
    way: None,
};
fn light_fort(k: &mut Work) {
    raise(k, &LIGHT_G, &|b, l| {
        // the lantern: a room of glass as high as a house, and in it a light that goes round
        let (x, z) = middle(l.of('L'));
        let y = b.level(15) + 1;
        let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
        for h in 0..10 { b.k.ring(cx, cz, 6.0, 7.2, y + h, if h < 1 || h == 9 { st(IRON, shape::CUBE) } else { st(GLASS, shape::CUBE) }); }
        b.k.cone(cx, y + 10, cz, 8.0, 7, 0.0, ROOF_COPPER, Some(st(IRON, shape::THIN)));
        for h in 0..3 { b.k.disc(cx, cz, 1.6, y + h, IRON); }
        let mut lamp: Vec<([i16; 3], State)> = (-1..=1i16).flat_map(|a| (0..4i16).flat_map(move |h| (-1..=1i16).map(move |c| ([a, h, c], LAMP_WARM)))).collect();
        lamp.extend((0..4i16).flat_map(|h| [-3i16, 3].into_iter().map(move |c| ([0, h, c], BRASS))));
        b.moves(v(cx, y as f32 + 3.5, cz), Motion::Spin { axis: 1, rate: 0.10 }, lamp, false);
        // white and red, as one sees from a long way out
        let t = l.of('L');
        for f in 2..15 { if f % 4 < 2 { continue } for y in b.level(f) + 1..b.level(f + 1) { for px in t.0..=t.2 { for pz in t.1..=t.3 { if px != t.0 && px != t.2 && pz != t.1 && pz != t.3 { continue } let s = b.k.c.get(px, y, pz); if s != KEEP && full_opaque(s) { b.k.put(px, y, pz, CLAD_RED); } } } } }
    });
}

const CANNERY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 40, 24, 18], rows: &[16, 34, 16], plan: &["WWGW", "BHHC", "BWWC"] }],
    parts: &[('H', Hall(2, "one:factory", Saw)), ('B', Hall(3, "one:boiler", Own)), ('C', Rooms(3, "one:coldroom", "one:warehouse", Own)), ('W', Rooms(2, "hall:lobby;offices+messhall+store", "hall:hall;dorm+office+store", Own)), ('G', Gate(3, "one:control", Own))],
    high: (0, 7, 4),
    way: None,
};
fn cannery_row(k: &mut Work) {
    raise(k, &CANNERY_G, &|b, l| {
        let q = l.of('H');
        b.hooks((q.0 + 3, q.1 + 9), (q.2 - 3, q.1 + 9), b.level(1), &[st(CONCRETE_WHITE, shape::WALL), st(CLAD_BLUE, shape::WALL)]);
        b.line_shaft((q.0 + 4, middle(q).1 + 4), b.level(2) - 2, q.2 - q.0 - 8);
        for x in (q.0 + 10..q.2 - 8).step_by(13) { b.press((x, q.3 - 6), b.level(0) + 1); }
        let e = l.of('B');
        for z in [e.1 + 10, e.1 + 28] { for h in 0..28 { b.k.ring(middle(e).0 as f32 + 0.5, z as f32 + 0.5, 1.6, 2.8, b.level(3) + 1 + h, if h % 7 == 6 { st(IRON, shape::CUBE) } else { st(BROWN_BRICK, shape::CUBE) }); } b.k.smoke(middle(e).0, b.level(3) + 30, z); }
    });
}

const REST_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 14, 16], rows: &[18, 26, 16], plan: &["TTGW", "W..W", "WWWW"] }],
    parts: &[('T', Rooms(4, "one:tavern", "hall:hall;guestroom+lounge+guestroom", Own)), ('G', Gate(3, "one:lounge", Own)), ('W', Rooms(3, "hall:hall;tavern+dining+scullery+store", "hall:hall;dorm+guestroom+bath", Own)), ('.', Court(Paved))],
    high: (0, 5, 4),
    way: None,
};
fn sailors_rest(k: &mut Work) {
    raise(k, &REST_G, &|b, l| { let q = l.of('.'); super::hearth::balconies(b, q, 1..3); mast(b, middle(q), 1, 26, true); });
}

const ROPE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 104, 18], rows: &[28], plan: &["WRT"] }],
    parts: &[('R', Hall(2, "one:weaving", Gable(0.9))), ('W', Rooms(3, "hall:lobby;offices+store", "hall:hall;office+dorm", Own)), ('T', Rooms(3, "one:warehouse", "one:store", Own))],
    high: (0, 5, 4),
    way: None,
};
fn ropewalk(k: &mut Work) {
    raise(k, &ROPE_G, &|b, l| {
        let q = l.of('R');
        let y = b.level(0) + 1;
        for z in [q.1 + 8, q.1 + 20] { for x in (q.0 + 4..q.2 - 4).step_by(8) { b.k.put(x, y, z, st(SPRUCE, shape::POST)); b.k.put(x, y + 1, z, st(SPRUCE, shape::BEAM_Z)); } for x in q.0 + 4..q.2 - 3 { b.k.soft(x, y + 2, z, st(SAILCLOTH, shape::BEAM_X)); } b.moves(v(q.0 as f32 + 3.5, y as f32 + 2.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.5 }, crate::civ::guild::works::cog(2, 0, SPRUCE, IRON), true); let late = b.k.r.f32(); b.moves(v(q.0 as f32 + 8.5, y as f32 + 1.5, z as f32 + 1.5), Motion::Slide { axis: 0, far: (q.2 - q.0 - 16) as f32, every: 70.0, rest: 0.1, late }, vec![([0, 0, 0], SPRUCE), ([1, 0, 0], SPRUCE), ([0, 1, 0], st(IRON, shape::WALL))], true); }
    });
}

const PILOT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 12, 16, 14], rows: &[14, 20, 14, 14], plan: &["RRRRR", "R...R", "RRRRR", "yyyyy"] }],
    parts: &[('R', Rooms(4, "hall:hall;flat", "hall:hall;flat", Own)), ('.', Court(Yard)), ('y', Court(Yard))],
    high: (0, 4, 3),
    way: None,
};
fn pilot_houses(k: &mut Work) {
    raise(k, &PILOT_G, &|b, l| { let q = l.of('.'); super::hearth::balconies(b, q, 1..4); });
}

const CAPTAIN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 14, 16, 12], rows: &[16, 20, 28], plan: &["g.P.g", "TMHMT", "M,,,M"] }],
    parts: &[('T', Tower(4, "one:study", "hall:hall;bedroom+bath", Cap)), ('M', Rooms(3, "split:living/6,dining/5,kitchen/4,study/4", "hall:hall;bedroom+bath+bedroom+nursery", Own)), ('H', Hall(3, "one:lobby", Own)), ('P', Rooms(2, "one:lobby", "one:study", Own)), ('.', Court(Paved)), ('g', Court(Garden)), (',', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn captains_row(k: &mut Work) {
    raise(k, &CAPTAIN_G, &|b, l| { b.great_lamp(middle(l.of('H')), b.level(3) - 5, 3, 5); mast(b, (l.all.0 + 6, l.all.1 + 5), 1, 22, true); });
}
