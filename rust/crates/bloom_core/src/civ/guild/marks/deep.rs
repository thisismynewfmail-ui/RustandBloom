//! Deepworks: what it is known by.
//!
//! Everything comes up through one hole, and all of this stands round it. It was built by the yard out of what there was: plate, brick, old rail. It shakes, a very little, all the time, and people who
//! were born here cannot sleep anywhere else. Every shift is counted going down and coming up. The two numbers are kept in different books.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::kuro::END, DEEP;
    NUMBER_ONE "number one shaft" Mega (144, 142) 6 (1, 4) Bay 8 "one:minehead" "", "ruler,miner*30,engineer*10,labourer*12,foreman*6,clerk*4,medic*2", MEGA_PIT (0, 1) Crown number_one;
    SMELTER "the long smelter" Mega (150, 108) 6 (1, 4) Bay 9 "one:foundry" "", "ruler,smelter*20,labourer*18,engineer*8,foreman*4,porter*6", MEGA_PIT (0, 1) Crown smelter;
    INSTITUTE "miners' institute" Civic (88, 76) 5 (1, 4) Grand 6 "one:guild" "", "guildmaster,clerk*5,librarian*3,cook*6,waiter*6,teacher*4,caretaker*2", GUILDHALL (180, 2600) Centre institute;
    LAMP_ROOMS "baths and lamp rooms" Play (86, 70) 3 (0, 4) House 7 "one:bathhall" "", "attendant*12,engineer*3,clerk*3,caretaker*3", BATHHOUSE (140, 1700) Inner lamp_rooms;
    COMPANY_POLICE "company police" Civic (74, 68) 4 (0, 4) Blank 5 "one:police" "", "captain,guard*14,clerk*3,medic", WATCH_HOUSE (150, 2300) Inner company_police;
    INFIRMARY "the infirmary" Civic (92, 76) 4 (0, 4) Grand 5 "one:ward" "", "surgeon*3,medic*8,nurse*12,engineer,priest", HOSPITAL (180, 2400) Middle infirmary;
    BARRACK_ROWS "barrack rows" Home (106, 72) 4 (0, 2) Blank 3 "hall:hall;flat" "", "landlord,caretaker*3", TENEMENT (150, 700) Middle barrack_rows;
    STEAM_PLANT "the steam plant" Works (102, 86) 4 (0, 4) Blank 9 "one:boiler" "", "engineer*10,labourer*8,foreman*2", GENERATOR (160, 2200) Outer steam_plant;
    ORE_YARD "the ore yard" Works (128, 86) 3 (0, 3) Open 6 "one:warehouse" "", "porter*14,labourer*10,foreman*3,clerk*3", STATION (150, 2200) Outer ore_yard;
    COMPANY_STORE "the company store" Shop (74, 64) 4 (0, 4) Shop 6 "one:general" "", "seller*12,clerk*4,guard*3,porter*3", MARKET_HALL (130, 1600) Centre company_store;
    ROPE_WORKS "the wire and rope works" Craft (132, 56) 3 (0, 3) Bay 7 "one:factory" "", "labourer*14,engineer*3,foreman*2,mechanic*3", FACTORY (160, 1900) Outer rope_works;
    CANTEEN "canteen of the second shift" Table (78, 62) 3 (0, 4) House 6 "one:messhall" "", "cook*10,waiter*10,minstrel*3,brewer*2", TAVERN (130, 1500) Inner canteen;
    MANAGERS_HALL "the managers' hall" Home (88, 78) 3 (3, 4) Grand 5 "one:lobby" "", "servant*8,cook*2,guard*4,clerk*2", MANSION (170, 1500) Outer managers_hall;
}

/// A headframe: four legs leaning on one another, two wheels at the top that turn, a cage that goes down a hole and comes up again. `q`: where it may stand.
fn headframe(b: &mut crate::civ::guild::Build, (x, z): (i32, i32), y: i32, high: i32, deep: i32) {
    for (a, c) in [(-6, -6), (6, -6), (-6, 6), (6, 6)] { b.k.strut((x + a, y, z + c), (x + a / 3, y + high, z + c / 3), STEEL_DARK); }
    for h in (y + 6..y + high).step_by(8) { let t = 1.0 - (h - y) as f32 / high as f32 * 0.66; let r = (6.0 * t).round() as i32; for a in -r..=r { for (p, q) in [(a, -r), (a, r), (-r, a), (r, a)] { b.k.soft(x + p, h, z + q, st(STEEL_DARK, if q.abs() == r && p.abs() != r { shape::BEAM_X } else { shape::BEAM_Z })); } } }
    for s in [-1, 1] { b.k.mover(v(x as f32 + 0.5 + s as f32 * 1.5, (y + high + 3) as f32 + 0.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.22 * s as f32 }, crate::civ::guild::works::cog(4, 0, IRON, BRASS)); }
    // the hole, with a rail, and the cage in it
    for a in -2..=2 { for c in -2..=2 { let rim = (a as i32).abs() == 2 || (c as i32).abs() == 2; for h in y - deep..y { b.k.put(x + a, h, z + c, if rim { RIVETED } else { AIR }); } } }
    b.fence((x - 3, z - 3, x + 3, z + 3), y);
    let cage = (-1..=1i16).flat_map(|a| (-1..=1i16).flat_map(move |c| (0..4i16).filter_map(move |h| { let edge = a.abs() == 1 && c.abs() == 1; if h == 0 || h == 3 { Some(([a, h, c], st(GRATE, shape::CUBE))) } else if edge { Some(([a, h, c], st(STEEL, shape::POST))) } else { None } }))).collect();
    b.k.mover(v(x as f32 + 0.5, (y - deep + 1) as f32 + 0.5, z as f32 + 0.5), Motion::Slide { axis: 1, far: (deep + high - 6) as f32, every: 46.0, rest: 0.2, late: 0.0 }, cage);
}
fn chimney(b: &mut crate::civ::guild::Build, (x, z): (i32, i32), y: i32, high: i32, r: f32) {
    for h in 0..high { let q = r - h as f32 * r * 0.28 / high as f32; b.k.ring(x as f32 + 0.5, z as f32 + 0.5, q - 1.2, q, y + h, if h % 9 == 8 { st(IRON, shape::CUBE) } else { st(BROWN_BRICK, shape::CUBE) }); }
    b.k.smoke(x, y + high + 1, z);
}

const SHAFT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 26, 38, 26, 20], rows: &[20, 24, 42, 24, 20], plan: &["WWGWW", "W...W", "E.H.B", "WrrrW", "WWWWW"] }],
    parts: &[('H', Hall(4, "one:minehead", Vault)), ('E', Hall(4, "one:boiler", Own)), ('B', Rooms(4, "one:armoury", "hall:hall;office+barracks+lab", Own)), ('W', Rooms(3, "hall:lobby;workshop+messhall+store+offices+smithy", "hall:hall;office+barracks+bath+dorm", Own)), ('G', Gate(4, "one:control", Own)), ('.', Court(Yard)), ('r', Court(Rails))],
    high: (0, 8, 4),
    way: None,
};
fn number_one(k: &mut Work) {
    raise(k, &SHAFT_G, &|b, l| {
        let q = l.of('H');
        let (x, z) = middle(q);
        // the frame stands in the hall and goes out through the roof
        for h in b.level(4) - 1..(b.level(4) + 30).min(b.k.c.h) { for a in -7..=7 { for c in -7..=7 { if b.k.c.get(x + a, h, z + c) != KEEP { b.k.put(x + a, h, z + c, AIR); } } } }
        headframe(b, (x, z), b.level(0) + 1, 66, 3);
        let e = l.of('E');
        b.beam_engine((e.0 + 2, e.1 + 5), b.level(0) + 1);
        b.beam_engine((e.0 + 2, e.1 + 17), b.level(0) + 1);
        b.beam_engine((e.0 + 2, e.1 + 29), b.level(0) + 1);
        for s in [l.all.0 + 8, l.all.2 - 8] { chimney(b, (s, l.all.3 - 9), b.level(3) + 1, 34, 4.2); }
        for c in l.each('.').into_iter().take(1) { b.pole(c.0 + 5, c.1 + 4, 12); }
    });
}

const SMELT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 40, 40, 22, 16], rows: &[20, 30, 30, 18], plan: &["WWWGW", "FHHHC", "FHHHC", "rrrrr"] }],
    parts: &[('H', Hall(4, "one:foundry", Saw)), ('F', Hall(6, "one:foundry", Vault)), ('C', Rooms(4, "one:warehouse", "one:store", Own)), ('W', Rooms(3, "hall:lobby;offices+workshop+messhall+bath", "hall:hall;office+barracks+lab", Own)), ('G', Gate(3, "one:control", Own)), ('r', Court(Rails))],
    high: (0, 8, 4),
    way: None,
};
fn smelter(k: &mut Work) {
    raise(k, &SMELT_G, &|b, l| {
        let (q, y) = (l.of('H'), b.level(0) + 1);
        for x in (q.0 + 10..q.2 - 8).step_by(18) { b.vat((x, q.1 + 12), y, 5, RIVETED, LAVA); }
        b.crane(q, b.level(4) - 1, Some(st(LAMP_WARM, shape::CUBE)));
        b.hammers((q.0 + 10, q.3 - 10), y, 14);
        b.hooks((q.0 + 3, middle(q).1 + 3), (q.2 - 3, middle(q).1 + 3), b.level(2), &[IRON, COPPER, RUST_PLATE]);
        // three blast furnaces in a row, each a tower of iron with a skip that climbs its back
        let f = l.of('F');
        for (i, z) in [f.1 + 10, f.1 + 30, f.1 + 50].into_iter().enumerate() {
            let x = middle(f).0;
            if z + 6 > f.3 { continue }
            for h in 0..38 { let r = if h < 8 { 4.6 } else if h < 20 { 5.4 - (h - 8) as f32 * 0.06 } else { 4.6 - (h - 20) as f32 * 0.07 }; b.k.ring(x as f32 + 0.5, z as f32 + 0.5, r - 1.3, r, y + h, if h % 6 == 5 { st(BRASS, shape::CUBE) } else { st(RIVETED, shape::CUBE) }); }
            for h in 0..3 { b.k.disc(x as f32 + 0.5, z as f32 + 0.5, 3.2, y + h, LAVA); }
            b.k.mover(v(x as f32 + 7.5, y as f32 + 1.5, z as f32 + 0.5), Motion::Slide { axis: 1, far: 36.0, every: 30.0, rest: 0.1, late: i as f32 * 0.33 }, vec![([0, 0, 0], RUST_PLATE), ([0, 1, 0], ORE_COAL), ([0, 0, 1], RUST_PLATE), ([0, 1, 1], ORE_COAL)]);
            for h in 0..40 { b.k.soft(x + 8, y + h, z, st(STEEL_DARK, shape::POST)); }
            b.k.smoke(x, y + 40, z);
        }
        for s in [l.of('C').0 + 7] { for z in [l.of('C').1 + 10, l.of('C').1 + 34] { chimney(b, (s, z), b.level(4) + 1, 40, 4.0); } }
    });
}

const INSTITUTE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 18, 14, 18, 14], rows: &[18, 28, 22], plan: &["WWTWW", "LHHHC", "WWWWC"] }],
    parts: &[('T', Tower(6, "one:lobby", "hall:hall;office+study", Cap)), ('W', Rooms(4, "hall:lobby;classroom+offices+kitchen+lounge", "hall:hall;classroom+office+guestroom+study", Own)), ('L', Rooms(3, "one:library", "one:library", Own)), ('H', Hall(4, "one:guild", Vault)), ('C', Rooms(3, "one:messhall", "one:concert", Own))],
    high: (1, 6, 4),
    way: None,
};
fn institute(k: &mut Work) {
    raise(k, &INSTITUTE_G, &|b, l| {
        let t = l.of('T');
        b.k.dial((middle(t).0, b.level(5) + 2, t.1 - 1), N, 4, CONCRETE_WHITE, BRASS, IRON);
        b.k.hands(v(middle(t).0 as f32 + 0.5, b.level(5) as f32 + 2.5, t.1 as f32 - 1.4), N, 3, IRON);
        b.great_lamp(middle(l.of('H')), b.level(4) - 8, 5, 8);
    });
}

const LAMPS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 24, 24, 14], rows: &[16, 30, 14], plan: &["WWWT", "LBBP", "LWWW"] }],
    parts: &[('B', Hall(3, "one:bathhall", Saw)), ('L', Rooms(2, "one:changing", "one:changing", Own)), ('W', Rooms(2, "hall:lobby;changing+office+store+bath", "hall:hall;office+lounge+ward", Own)), ('P', Hall(3, "one:boiler", Own)), ('T', Tower(4, "one:lobby", "one:store", Cap))],
    high: (0, 7, 4),
    way: None,
};
fn lamp_rooms(k: &mut Work) {
    raise(k, &LAMPS_G, &|b, l| {
        let q = l.of('B');
        let (w, d, y) = ((q.2 - q.0) / 2 - 7, (q.3 - q.1) / 2 - 7, b.level(0));
        let (x, z) = middle(q);
        for a in -w..=w { for c in -d..=d { b.k.put(x + a, y, z + c, WATER); } }
        // clothes drawn up to the roof on chains, a whole shift of them
        for px in (q.0 + 4..q.2 - 3).step_by(3) { for pz in [q.1 + 3, q.3 - 3] { let h = b.level(3) - 3; for k in 0..3 { b.k.soft(px, h - k, pz, if k < 2 { CHAIN } else { st(CARPET_GREY, shape::PLATE) }); } } }
        for px in (l.all.0 + 3..l.all.2 - 2).step_by(5) { b.k.soft(px, b.level(1) - 2, l.all.1 - 1, LAMP_WARM); }
        chimney(b, (middle(l.of('P')).0, middle(l.of('P')).1), b.level(3) + 1, 26, 3.0);
    });
}

const COMPANY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 14, 18], rows: &[16, 26, 18], plan: &["TWGW", "B..C", "BWCC"] }],
    parts: &[('T', Tower(6, "one:guardpost", "hall:hall;office+interrogation", Teeth)), ('W', Rooms(3, "hall:lobby;police+office+armoury", "hall:hall;office+offices+messhall", Own)), ('G', Gate(3, "one:armoury", Own)), ('B', Rooms(3, "hall:hall;stable+bath+store", "hall:hall;barracks", Own)), ('C', Rooms(4, "hall:hall;cells+interrogation", "hall:hall;cells", Flat)), ('.', Court(Yard))],
    high: (0, 5, 4),
    way: None,
};
fn company_police(k: &mut Work) {
    raise(k, &COMPANY_G, &|b, l| {
        let t = l.of('T');
        b.searchlight((middle(t).0, b.level(6) + 2, middle(t).1));
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        for s in [-6, 6] { b.k.put(middle(g).0 + s, 4, g.1 - 1, st(POLICE_LAMP, shape::POST)); }
        for q in l.each('C') { super::crown::bars_on(b, q); }
    });
}

const INFIRM_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 16, 16, 16, 18], rows: &[16, 30, 20], plan: &["WWGWW", "P.S.P", "PWWWP"] }],
    parts: &[('W', Rooms(3, "hall:lobby;reception+surgery+apothecary", "hall:hall;office+guestroom+lab", Own)), ('G', Gate(3, "one:council", Own)), ('P', Rooms(2, "one:ward", "one:ward", Own)), ('S', Hall(3, "one:surgery", Saw)), ('.', Court(Garden))],
    high: (0, 6, 4),
    way: None,
};
fn infirmary(k: &mut Work) {
    raise(k, &INFIRM_G, &|b, l| {
        let (x, z) = middle(l.of('S'));
        b.arms_over((x - 4, z - 6), b.level(1), 5);
        b.arms_over((x - 4, z + 6), b.level(1), 5);
        let g = l.of('G');
        for a in -3..=3 { for h in -3..=3 { if (a as i32).abs() <= 1 || (h as i32).abs() <= 1 { b.k.put(middle(g).0 + a, b.level(2) + 1 + h, g.1 - 1, st(if a == 0 || h == 0 { NEON_RED } else { CONCRETE_WHITE }, shape::PANEL + S as u16)); } } }
    });
}

const ROWS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 12, 20, 12, 20, 12], rows: &[14, 16, 14, 16], plan: &["RRRRRR", "......", "RRRRRR", "yyyyyy"] }],
    parts: &[('R', Rooms(4, "hall:hall;flat", "hall:hall;flat", Own)), ('.', Court(Yard)), ('y', Court(Yard))],
    high: (0, 4, 3),
    way: None,
};
fn barrack_rows(k: &mut Work) {
    raise(k, &ROWS_G, &|b, l| { let q = l.of('.'); for x in (q.0 + 6..q.2 - 4).step_by(12) { for h in 1..=7 { b.k.soft(x, h, middle(q).1, st(IRON, shape::POST)); } b.k.soft(x, 8, middle(q).1, LAMP_WARM); } });
}

const STEAM_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 32, 24, 18], rows: &[16, 34, 24], plan: &["WWWT", "BHHC", "BWWC"] }],
    parts: &[('H', Hall(3, "one:boiler", Vault)), ('B', Hall(4, "one:boiler", Own)), ('C', Rooms(3, "one:warehouse", "one:store", Flat)), ('W', Rooms(2, "hall:lobby;control+workshop+offices+messhall", "hall:hall;office+lab+barracks", Own)), ('T', Tower(5, "one:control", "one:control", Cap))],
    high: (0, 9, 5),
    way: None,
};
fn steam_plant(k: &mut Work) {
    raise(k, &STEAM_G, &|b, l| {
        let (q, y) = (l.of('H'), b.level(0) + 1);
        for x in (q.0 + 8..q.2 - 4).step_by(13) { b.turbine((x, q.1 + 6), y); }
        b.crane(q, b.level(3) - 1, None);
        b.line_shaft((q.0 + 3, q.3 - 4), b.level(1) + 1, q.2 - q.0 - 6);
        for z in [l.of('B').1 + 8, l.of('B').1 + 24, l.of('B').1 + 42] { chimney(b, (middle(l.of('B')).0, z), b.level(4) + 1, 44, 4.4); }
    });
}

const ORE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 34, 30, 34], rows: &[16, 44, 16], plan: &["WWGW", "Brrr", "BSSS"] }],
    parts: &[('W', Rooms(2, "hall:lobby;offices+workshop+messhall+store", "hall:hall;office+barracks", Own)), ('G', Gate(3, "one:control", Own)), ('B', Hall(4, "one:warehouse", Own)), ('S', Hall(2, "one:warehouse", Saw)), ('r', Court(Rails))],
    high: (0, 6, 4),
    way: None,
};
fn ore_yard(k: &mut Work) {
    raise(k, &ORE_G, &|b, l| {
        let q = l.of('r');
        // a bridge on legs over all the lines, and a bucket that goes along it
        let y = 17;
        for x in [q.0 + 16, q.2 - 16] { for z in [q.1 + 1, q.3 - 1] { for a in [-3, 3] { b.k.strut((x + a, 1, z), (x, y, z), STEEL_DARK); } } for z in q.1..=q.3 { for a in [-1, 1] { b.k.put(x + a, y, z, STEEL_DARK); } if z % 3 == 0 { b.k.put(x, y, z, RIVETED); } } let late = b.k.r.f32(); b.k.mover(v(x as f32 + 0.5, y as f32 - 0.5, q.1 as f32 + 3.5), Motion::Slide { axis: 2, far: (q.3 - q.1 - 7) as f32, every: 38.0, rest: 0.18, late }, vec![([0, 0, 0], HAZARD), ([0, -1, 0], CHAIN), ([0, -2, 0], CHAIN), ([0, -3, 0], RUST_PLATE), ([1, -3, 0], RUST_PLATE), ([-1, -3, 0], RUST_PLATE), ([0, -3, 1], RUST_PLATE), ([0, -3, -1], RUST_PLATE)]); }
    });
}

const STORE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 28, 18], rows: &[20, 20, 14], plan: &["SSS", "SAS", "WWW"] }],
    parts: &[('S', Rooms(3, "one:general", "one:furniture", Own)), ('A', Hall(4, "one:market", Glass)), ('W', Rooms(4, "hall:hall;coldroom+store+office", "hall:hall;office+flat+store", Flat))],
    high: (0, 6, 4),
    way: None,
};
fn company_store(k: &mut Work) {
    raise(k, &STORE_G, &|b, l| { let q = l.of('A'); b.paternoster((q.0 + 4, q.1 + 4), 2, b.level(3)); b.crane(q, b.level(4) - 1, Some(OAK)); });
}

const ROPE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 84, 20], rows: &[14, 30], plan: &["WWT", "BHT"] }],
    parts: &[('H', Hall(2, "one:factory", Saw)), ('W', Rooms(2, "hall:lobby;offices+workshop+store+messhall", "hall:hall;office+dorm+store", Own)), ('B', Hall(3, "one:boiler", Own)), ('T', Rooms(3, "one:warehouse", "one:store", Own))],
    high: (0, 7, 4),
    way: None,
};
fn rope_works(k: &mut Work) {
    raise(k, &ROPE_G, &|b, l| {
        let q = l.of('H');
        let y = b.level(0) + 1;
        // drums as high as a man, all turning at once, with a strand from every one of them to the next
        for z in [q.1 + 8, q.1 + 20] { for x in (q.0 + 6..q.2 - 6).step_by(10) { b.k.mover(v(x as f32 + 0.5, y as f32 + 2.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.35 }, { let mut w = crate::civ::guild::works::cog(2, 0, IRON, BRASS); w.extend(crate::civ::guild::works::cog(2, 0, IRON, BRASS).into_iter().map(|(p, s)| ([p[0] + 3, p[1], p[2]], s))); w.extend((1..3).map(|a| ([a as i16, 0, 0], COPPER))); w }); for a in 4..10 { b.k.soft(x + a, y + 4, z, st(STEEL, shape::BEAM_X)); } } b.fence((q.0 + 3, z - 4, q.2 - 3, z + 4), y); }
        b.line_shaft((q.0 + 4, middle(q).1), b.level(2) - 2, q.2 - q.0 - 8);
        chimney(b, middle(l.of('B')), b.level(3) + 1, 36, 3.6);
    });
}

const CANTEEN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 36, 16], rows: &[16, 24, 14], plan: &["WWW", "KHL", "KWL"] }],
    parts: &[('H', Hall(3, "one:messhall", Vault)), ('K', Rooms(2, "one:scullery", "one:store", Own)), ('L', Rooms(3, "one:tavern", "one:lounge", Own)), ('W', Rooms(3, "one:tavern", "hall:hall;guestroom+lounge+office", Own))],
    high: (0, 6, 4),
    way: None,
};
fn canteen(k: &mut Work) {
    raise(k, &CANTEEN_G, &|b, l| { let q = l.of('H'); for x in [q.0 + 10, q.2 - 10] { b.great_lamp((x, middle(q).1), b.level(3) - 6, 4, 6); } });
}

const MANAGE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 16, 18, 14], rows: &[18, 18, 32], plan: &["g.P.g", "TMHMT", "M,,,M"] }],
    parts: &[('T', Tower(4, "one:study", "hall:hall;bedroom+bath", Cap)), ('M', Rooms(3, "split:living/6,dining/5,kitchen/4,study/4", "hall:hall;bedroom+bath+bedroom+study", Own)), ('H', Hall(3, "one:lobby", Dome(0.9))), ('P', Rooms(2, "one:lobby", "one:study", Flat)), ('.', Court(Paved)), ('g', Court(Garden)), (',', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn managers_hall(k: &mut Work) {
    raise(k, &MANAGE_G, &|b, l| { b.great_lamp(middle(l.of('H')), b.level(3) - 5, 3, 5); });
}
