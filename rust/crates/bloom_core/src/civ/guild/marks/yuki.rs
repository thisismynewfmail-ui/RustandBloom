//! Yukimori: what it is known by.
//!
//! Roofs, one over the other, and under them a great deal of very quiet wood. Paper lets the light through and lets the voices through, and so nobody says anything. Everything is where it has always been. In the
//! innermost room there is usually nothing at all, and a person whose duty it is to see that it stays there.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::grau::END, YUKI;
    CRANE_CASTLE "castle of nine roofs" Mega (152, 146) 9 (3, 4) Grand 6 "one:throne" "", "ruler,guard*18,servant*8,soldier*14,cook*4,scribe*4,gardener*3", MEGA_KEEP (0, 1) Crown crane_castle;
    BELL_TEMPLE "temple of the great bell" Mega (120, 138) 7 (2, 4) Grand 8 "one:temple" "", "ruler,priest*6,monk*18,acolyte*8,gardener*4,cook*2", MEGA_TEMPLE (0, 1) Crown bell_temple;
    MAGISTRATE "the magistrate's house" Civic (88, 82) 3 (0, 4) Grand 5 "one:court" "", "judge,guard*14,captain,clerk*6,servant*3,gardener", WATCH_HOUSE (170, 2600) Centre magistrate;
    HONJIN "the great inn" Table (84, 82) 3 (1, 4) House 5 "one:lobby" "", "landlord,hostess*8,cook*5,porter*4,servant*6,gardener*2", INN (150, 1700) Inner honjin;
    BATH_PALACE "palace of hot water" Play (104, 92) 4 (0, 4) House 6 "one:bathhall" "", "attendant*12,hostess*6,cook*3,gardener*3,caretaker*3", BATHHOUSE (160, 2000) Inner bath_palace;
    SAKE_HOUSES "the white storehouses" Farm (100, 74) 3 (0, 4) House 6 "one:brewhouse" "", "brewer*10,porter*6,clerk*2,seller*2", BREWERY (160, 2000) Outer sake_houses;
    PLAYHOUSE "the red playhouse" Play (74, 96) 4 (1, 4) Grand 7 "one:auditorium" "", "actor*12,minstrel*6,usher*6,tailor*3,cook*3", THEATRE (190, 2600) Inner playhouse;
    CLAN_SCHOOL "school of the brush and the sword" Civic (100, 88) 3 (1, 4) House 5 "one:classroom" "", "teacher*9,scholar*8,trainer*3,librarian*2,gardener*2", SCHOOL (180, 2400) Middle clan_school;
    RICE_STORES "the rice stores" Farm (98, 58) 3 (0, 4) Blank 5 "one:granary" "", "porter*8,guard*4,clerk*3", GRANARY (160, 2000) Outer rice_stores;
    HEALING_GARDEN "house of the healing garden" Civic (92, 88) 3 (0, 4) House 5 "one:ward" "", "medic*7,nurse*8,surgeon,scholar*2,gardener*5", HOSPITAL (180, 2400) Middle healing_garden;
    SILK_MILLS "the silk mills" Craft (98, 70) 4 (0, 3) House 5 "one:weaving" "", "weaver*16,tailor*3,clerk*2,foreman", WEAVER (150, 1800) Outer silk_mills;
    DYERS_ROWS "the dyers' rows" Home (82, 74) 3 (0, 2) House 4 "hall:hall;flat" "", "landlord,caretaker", TENEMENT (150, 800) Middle dyers_rows;
    LORDS_GARDEN "the lord's garden" Home (108, 100) 3 (3, 4) House 5 "one:lobby" "", "servant*8,gardener*6,cook*2,guard*3", MANSION (160, 1400) Outer lords_garden;
}

const CASTLE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 30, 14, 26, 14, 30, 16], rows: &[16, 30, 16, 36, 30, 14], plan: &["tWWGWWt", "W.....W", "W.tWt.W", "W.WKW.W", "W,tWt,W", "tWWWWWt"] }],
    parts: &[
        ('K', Tower(9, "one:armoury", "hall:hall;office+barracks+study+library", Swept(0.9))),
        ('t', Tower(4, "one:guardpost", "one:guardpost", Swept(0.9))),
        ('W', Rooms(2, "hall:hall;armoury+store+barracks+stable", "hall:hall;barracks+office+guestroom", Own)),
        ('G', Gate(3, "one:guardpost", Swept(0.8))),
        ('.', Court(Parade)),
        (',', Court(Garden)),
    ],
    high: (1, 6, 4),
    way: None,
};
/// Roofs round a tower at every storey or second storey, each a little smaller than the one under it.
fn skirts(b: &mut crate::civ::guild::Build, q: (i32, i32, i32, i32), on: &[i32], far: i32) {
    let (m, r) = (b.m.roof, b.m.ridge);
    for (k, f) in on.iter().enumerate() {
        let y = b.level(*f) + 1;
        let out = far - (k as i32).min(far - 2);
        for e in 1..=out {
            let h = y + (out - e) / 2;
            for x in q.0 - e..=q.2 + e { for z in [q.1 - e, q.3 + e] { if b.k.c.inside(x, h, z) { b.k.soft(x, h, z, st(if (x + e) % 4 == 0 { r } else { m }, if (out - e) % 2 == 0 { shape::SLAB } else { shape::CUBE })); } } }
            for z in q.1 - e..=q.3 + e { for x in [q.0 - e, q.2 + e] { if b.k.c.inside(x, h, z) { b.k.soft(x, h, z, st(if (z + e) % 4 == 0 { r } else { m }, if (out - e) % 2 == 0 { shape::SLAB } else { shape::CUBE })); } } }
        }
        // the corners are turned up
        for (x, z) in [(q.0 - out, q.1 - out), (q.2 + out, q.1 - out), (q.0 - out, q.3 + out), (q.2 + out, q.3 + out)] { b.k.soft(x, y + 1, z, st(r, shape::SLAB)); b.k.soft(x, y - 1, z, LANTERN); }
    }
}
fn crane_castle(k: &mut Work) {
    raise(k, &CASTLE_G, &|b, l| {
        let q = l.of('K');
        skirts(b, q, &[3, 4, 5, 6, 7, 8], 5);
        for t in l.each('t') { skirts(b, t, &[2, 3], 3); }
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.3 - 3);
        for s in [-12, 12] { b.pole(middle(g).0 + s, (g.1 - 4).max(1), 14); }
    });
}

const BELL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 20, 36, 20, 18], rows: &[16, 34, 42, 30], plan: &["cWGWc", "W...W", "W.H.P", "gCCCg"] }],
    parts: &[('H', Hall(7, "one:temple", Own)), ('P', Tower(7, "one:shrine", "one:shrine", Swept(1.0))), ('W', Rooms(1, "one:shrine", "", Own)), ('G', Gate(3, "one:study", Swept(0.9))), ('C', Rooms(2, "hall:hall;dining+kitchen+library+tearoom", "hall:hall;monkcell+monkcell+study", Own)), ('c', Court(Grove)), ('.', Court(Paved)), ('g', Court(Garden))],
    high: (2, 5, 4),
    way: None,
};
fn bell_temple(k: &mut Work) {
    raise(k, &BELL_G, &|b, l| {
        let p = l.of('P');
        skirts(b, p, &[1, 2, 3, 4, 5, 6], 4);
        let h = l.of('H');
        skirts(b, h, &[2], 5);
        b.great_lamp(middle(h), b.level(7) - 9, 5, 9);
        // the bell: as high as two men, in a frame of its own, and a beam on ropes to strike it with
        let c = l.of('.');
        let (x, z) = (c.0 + 9, c.1 + 9);
        for a in [-4, 4] { for d in [-4, 4] { for y in 1..=8 { b.k.put(x + a, y, z + d, st(CHERRY, shape::CUBE)); } } }
        for a in -6..=6 { for d in -6..=6 { let e = (a as i32).abs().max((d as i32).abs()); b.k.put(x + a, 9 + (6 - e) / 2, z + d, st(b.m.roof, if e % 2 == 0 { shape::SLAB } else { shape::CUBE })); } }
        b.bells((x, z), 8, 1);
        b.moves(crate::civ::own::kit::v(x as f32 - 2.5, 5.5, z as f32 + 0.5), crate::civ::mover::Motion::Slide { axis: 0, far: 1.2, every: 9.0, rest: 0.4, late: 0.0 }, (-3..=0i16).map(|a| ([a, 0, 0], st(CHERRY_LOG, shape::BEAM_X))).collect(), true);
    });
}

const MAGISTRATE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 16, 14, 16, 16], rows: &[14, 26, 18, 14], plan: &["WWGWW", "B...C", "BHHHC", "B,,CC"] }],
    parts: &[('W', Rooms(2, "hall:lobby;police+office+armoury", "hall:hall;office+study", Own)), ('G', Gate(3, "one:guardpost", Swept(0.8))), ('H', Hall(2, "one:court", Own)), ('B', Rooms(2, "hall:hall;stable+messhall+bath", "hall:hall;barracks", Own)), ('C', Rooms(3, "hall:hall;cells+interrogation", "hall:hall;cells", Own)), ('.', Court(Paved)), (',', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn magistrate(k: &mut Work) {
    raise(k, &MAGISTRATE_G, &|b, l| {
        let g = l.of('G');
        for s in [-7, 7] { b.k.put(middle(g).0 + s, 1, g.1 - 2, st(STONE_BRICK, shape::WALL)); b.k.put(middle(g).0 + s, 2, g.1 - 2, st(POLICE_LAMP, shape::POST)); }
        for q in l.each('C') { super::crown::bars_on(b, q); }
        // white sand, and a mat for whoever is asked
        let c = l.of('.');
        for z in c.1 + 4..=c.3 - 1 { for x in c.0 + 6..=c.2 - 6 { b.k.put(x, 0, z, if z % 2 == 0 { SAND } else { GRAVEL }); } }
    });
}

const HONJIN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 18, 14, 18, 14], rows: &[16, 24, 14, 18], plan: &["WWGWW", "W,,,W", "WWBWW", "sW,Ws"] }],
    parts: &[('W', Rooms(3, "hall:lobby;tearoom+lounge+dining+kitchen", "hall:hall;guestroom+bath+guestroom+tearoom", Own)), ('G', Gate(3, "one:tearoom", Own)), ('B', Hall(2, "one:bathhall", Own)), ('s', Rooms(1, "one:stable", "", Own)), (',', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn honjin(k: &mut Work) {
    raise(k, &HONJIN_G, &|b, l| { for q in l.each(',') { let (x, z) = middle(q); b.k.pool((x - 4, z - 3, x + 4, z + 3), 0, 1, STONE_BRICK); } });
}

const BATHS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 24, 16, 24, 14], rows: &[18, 28, 16, 22], plan: &["WWTWW", "BBBCC", "WWLWW", "ppppp"] }],
    parts: &[('W', Rooms(3, "hall:lobby;changing+tearoom+lounge", "hall:hall;guestroom+tearoom+lounge", Own)), ('T', Tower(4, "one:lobby", "hall:hall;lounge+tearoom", Swept(0.9))), ('B', Hall(3, "one:bathhall", Own)), ('C', Hall(3, "one:bathhall", Own)), ('L', Rooms(2, "one:boiler", "one:lounge", Own)), ('p', Court(Pool))],
    high: (1, 5, 4),
    way: None,
};
fn bath_palace(k: &mut Work) {
    raise(k, &BATHS_G, &|b, l| {
        skirts(b, l.of('T'), &[2, 3], 4);
        for c in ['B', 'C'] { for q in l.each(c) { let (x, z) = middle(q); let (w, d) = ((q.2 - q.0) / 2 - 5, (q.3 - q.1) / 2 - 5); let y = b.level(0); for a in -w..=w { for e in -d..=d { b.k.put(x + a, y, z + e, WATER); b.k.put(x + a, y - 1, z + e, STONE_BRICK); } } for a in -w - 1..=w + 1 { for e in -d - 1..=d + 1 { if (a as i32).abs() == w + 1 || (e as i32).abs() == d + 1 { b.k.put(x + a, y, z + e, CHERRY); } } } } }
    });
}

const SAKE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 16, 20, 18], rows: &[18, 28, 18], plan: &["WWGWT", "B.B.B", "WWWWW"] }],
    parts: &[('W', Rooms(2, "hall:lobby;cellar+store+office", "one:store", Own)), ('G', Gate(2, "one:tearoom", Own)), ('T', Tower(3, "one:tavern", "hall:hall;office+guestroom", Swept(0.9))), ('B', Hall(3, "one:brewhouse", Own)), ('.', Court(Yard))],
    high: (0, 6, 4),
    way: None,
};
fn sake_houses(k: &mut Work) {
    raise(k, &SAKE_G, &|b, l| { for q in l.each('B') { for z in [q.1 + 8, q.1 + 19] { b.vat((middle(q).0, z), b.level(0) + 1, 4, CHERRY, WATER); } } });
}

const PLAY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 38, 14], rows: &[16, 42, 16, 14], plan: &["WTW", "RAR", "RXR", "WWW"] }],
    parts: &[('T', Tower(4, "one:lobby", "one:tearoom", Swept(0.8))), ('W', Rooms(3, "hall:hall;tearoom+kitchen+store", "hall:hall;sewing+studio+lounge", Own)), ('A', Hall(4, "one:auditorium", Own)), ('R', Rooms(3, "one:tearoom", "one:lounge", Flat)), ('X', Hall(4, "one:backstage", Own))],
    high: (1, 5, 4),
    way: None,
};
fn playhouse(k: &mut Work) {
    raise(k, &PLAY_G, &|b, l| {
        let t = l.of('T');
        skirts(b, t, &[1, 2, 3], 3);
        for x in (t.0 + 3..t.2 - 2).step_by(4) { b.k.put(x, 5, (t.1 - 2).max(0), LANTERN); }
        let x = l.of('X');
        // the stage turns
        b.k.gear(crate::civ::own::kit::v(middle(x).0 as f32 + 0.5, b.level(4) as f32 - 2.5, middle(x).1 as f32 + 0.5), 6, 1, 0.02, CHERRY, IRON);
    });
}

const CLAN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 22, 16, 22, 16], rows: &[14, 34, 16, 16], plan: &["WWGWW", "W...D", "WWLWD", "ggggg"] }],
    parts: &[('W', Rooms(2, "hall:lobby;classroom+office+classroom", "hall:hall;classroom+dorm+study", Own)), ('G', Gate(3, "one:offices", Own)), ('D', Hall(2, "one:gym", Own)), ('L', Tower(3, "one:library", "one:library", Swept(0.9))), ('.', Court(Parade)), ('g', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn clan_school(k: &mut Work) {
    raise(k, &CLAN_G, &|b, l| { skirts(b, l.of('L'), &[1, 2], 3); });
}

const RICE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 8, 16, 8, 16, 8, 16], rows: &[22, 8, 20], plan: &["S.S.S.S", ".......", "S.S.S.S"] }],
    parts: &[('S', Rooms(3, "one:granary", "one:store", Own)), ('.', Court(Paved))],
    high: (1, 5, 3),
    way: None,
};
fn rice_stores(k: &mut Work) {
    raise(k, &RICE_G, &|b, l| { for q in l.each('S') { for f in b.faces(2).into_iter().filter(|f| f.dir == N && f.at(0, 0).0 >= q.0 && f.at(0, 0).0 <= q.2 && f.at(0, 0).1 == q.1) { b.hoist(&f, f.mid(), b.level(3) - 1, 2, SAILCLOTH); } } });
}

const HEAL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 24, 14, 20, 12], rows: &[14, 32, 14, 20], plan: &["WWGWW", "P,,,P", "WWWWP", "bbbbb"] }],
    parts: &[('W', Rooms(2, "hall:lobby;reception+surgery+apothecary+lab", "hall:hall;office+guestroom+study", Own)), ('G', Gate(2, "one:council", Own)), ('P', Rooms(2, "one:ward", "one:ward", Own)), (',', Court(Garden)), ('b', Court(Beds))],
    high: (1, 5, 4),
    way: None,
};
fn healing_garden(k: &mut Work) {
    raise(k, &HEAL_G, &|b, l| { for q in l.each('P') { let (x, z) = middle(q); b.arms_over((x - 2, z), b.level(1) - 1, 2); } });
}

const SILK_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 18, 14, 18, 20], rows: &[16, 28, 16], plan: &["WWGWW", "M...M", "MWWWM"] }],
    parts: &[('W', Rooms(3, "hall:lobby;sewing+office+store+tailor", "hall:hall;dorm+office+sewing", Own)), ('G', Gate(3, "one:offices", Own)), ('M', Rooms(4, "one:weaving", "one:weaving", Own)), ('.', Court(Beds))],
    high: (0, 5, 4),
    way: None,
};
fn silk_mills(k: &mut Work) {
    raise(k, &SILK_G, &|b, l| { for q in l.each('M') { for f in 1..4 { b.line_shaft((q.0 + 2, middle(q).1), b.level(f) - 2, q.2 - q.0 - 3); } } });
}

const DYERS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 10, 14, 10, 14, 10], rows: &[16, 36, 14], plan: &["WWWWWW", "W.W.W.", "WWWWWW"] }],
    parts: &[('W', Rooms(2, "hall:hall;flat", "hall:hall;flat", Own)), ('.', Court(Yard))],
    high: (0, 4, 3),
    way: None,
};
fn dyers_rows(k: &mut Work) {
    raise(k, &DYERS_G, &|b, l| {
        for q in l.each('.') { for z in (q.1 + 3..q.3 - 2).step_by(4) { for h in 1..=6 { b.k.soft(q.0 + 1, h, z, st(CHERRY, shape::POST)); } for x in q.0 + 1..=q.2 - 1 { b.k.soft(x, 6, z, st(CHERRY, shape::BEAM_X)); let c = [CARPET_RED, AWNING_INDIGO, CARPET_GREEN, AWNING_OCHRE][(z / 4) as usize % 4]; for h in 3..6 { b.k.soft(x, h, z, st(c, shape::PLATE)); } } } }
    });
}

const LORD_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 26, 20, 26, 14], rows: &[12, 20, 18, 42], plan: &["WWGWW", "W...W", "MMHMM", "M,,,T"] }],
    parts: &[('W', Rooms(1, "hall:hall;store+kitchen+stable", "", Own)), ('G', Gate(2, "one:guardpost", Swept(0.8))), ('M', Rooms(2, "split:living/6,dining/5,kitchen/4,study/4,tearoom/4", "hall:hall;bedroom+bath+bedroom+study", Own)), ('H', Hall(3, "one:lobby", Own)), ('T', Tower(3, "one:tearoom", "one:tearoom", Swept(0.9))), ('.', Court(Paved)), (',', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn lords_garden(k: &mut Work) {
    raise(k, &LORD_G, &|b, l| {
        let q = l.of(',');
        let (x, z) = middle(q);
        // a lake, and a bridge over it that one has to climb
        for a in -16..=16 { for c in -11..=11 { let e = (a as f32 / 16.0).hypot(c as f32 / 11.0) + ((a * 3 + c * 5) % 7) as f32 * 0.02; if e < 1.0 { b.k.put(x + a, 0, z + c, WATER); b.k.put(x + a, -1, z + c, STONE_BRICK); for h in 1..4 { b.k.put(x + a, h, z + c, AIR); } } } }
        for c in -12..=12 { let h = 1 + ((1.0 - (c as f32 / 12.0).powi(2)) * 3.0).round() as i32; for a in -1..=1 { b.k.put(x + a, h, z + c, st(CHERRY, shape::SLAB_TOP)); } for a in [-2, 2] { b.k.put(x + a, h + 1, z + c, st(CHERRY, shape::FENCE)); b.k.put(x + a, h, z + c, CHERRY); } }
        skirts(b, l.of('T'), &[1, 2], 3);
    });
}
