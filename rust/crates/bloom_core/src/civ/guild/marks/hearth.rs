//! Hearthvale: what it is known by.
//!
//! None of it was ever planned to be as large as it is. A barn was full, and somebody built on; the year after it was full again. Everything here has to do with what is brought in, counted, dried, salted, brewed or
//! sung over, and by whom, and there is always a second door, low down, through which a part of it goes that nobody has in the book.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::crown::END, HEARTH;
    TITHE_BARNS "the tithe barns" Mega (136, 112) 4 (1, 4) Bay 7 "one:barn" "", "ruler,farmhand*18,porter*10,clerk*6,guard*4,cook*4", MEGA_HALL (0, 1) Crown tithe_barns;
    MOTHER_ABBEY "the mother abbey" Mega (116, 150) 6 (1, 4) Grand 7 "one:nave" "", "ruler,priest*5,monk*16,scribe*4,farmhand*4,cook*3,beekeeper", MEGA_HALL (0, 1) Crown mother_abbey;
    CLOTH_HALL "cloth hall" Shop (92, 82) 5 (1, 4) Shop 6 "one:market" "", "seller*14,weaver*6,clerk*4,porter*4,guard*2", MARKET_HALL (180, 2200) Centre cloth_hall;
    MOOT_HALL "moot hall" Civic (86, 70) 5 (1, 4) Grand 6 "one:council" "", "mayor,clerk*8,guard*4,cook*2,caretaker*2", TOWN_HALL (200, 3000) Centre moot_hall;
    CONSTABLES "constables' yard" Civic (78, 72) 4 (0, 4) House 5 "one:police" "", "captain,guard*12,groom*3,clerk*3,medic", WATCH_HOUSE (150, 2400) Centre constables;
    COACHING_INN "great coaching inn" Table (76, 88) 4 (0, 4) House 5 "one:tavern" "", "landlord,waiter*8,cook*4,groom*4,porter*3,minstrel*2", INN (140, 1500) Inner coaching_inn;
    ALMSHOUSES "hospital of saint oda" Civic (96, 92) 3 (0, 3) House 5 "one:ward" "", "medic*5,nurse*10,surgeon,priest,cook*2,gardener*2", HOSPITAL (200, 2600) Middle almshouses;
    MALTINGS "the great maltings" Farm (104, 80) 5 (0, 4) Bay 6 "one:brewhouse" "", "brewer*8,farmhand*4,porter*5,clerk*2", BREWERY (160, 1900) Outer maltings;
    GRAMMAR_SCHOOL "grammar school" Civic (84, 80) 4 (1, 4) House 5 "one:classroom" "", "teacher*8,scholar*3,librarian*2,caretaker*2", SCHOOL (170, 2200) Middle grammar_school;
    MANOR "the manor" Home (104, 96) 3 (3, 4) House 5 "one:lobby" "", "servant*8,cook*3,gardener*4,groom*3,guard*2", MANSION (150, 1300) Outer manor;
    MILL_ROW "the long mill" Farm (98, 60) 5 (0, 3) House 5 "one:millroom" "", "miller*5,porter*5,weaver*6,clerk", WATERMILL (150, 2400) Outer mill_row;
    HIRING_FAIR "the stock market" Farm (96, 84) 2 (0, 3) Open 5 "one:stable" "", "herder*6,groom*6,butcher*3,clerk*2,seller*3", STABLE (120, 1700) Outer hiring_fair;
    GALLERIED_ROWS "the galleried rows" Home (84, 72) 4 (0, 2) Blank 4 "hall:hall;flat" "", "landlord,caretaker*2", TENEMENT (160, 900) Middle galleried_rows;
}

const TITHE_BARNS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 30, 14, 20, 14, 30], rows: &[46, 14, 40], plan: &["B..T.C", "WWWGWW", "B,,h,C"] }, Sheet { cols: &[30, 14, 34, 14, 30], rows: &[16, 40, 40], plan: &["WWTWW", "B...C", "B.h.C"] }],
    parts: &[
        ('B', Hall(3, "one:barn", Gable(1.3))),
        ('C', Hall(3, "one:granary", Gable(1.3))),
        ('T', Tower(6, "one:guild", "hall:hall;office+guestroom", Cap)),
        ('W', Rooms(3, "hall:hall;store+offices+stable+kitchen", "hall:hall;dorm+office+store", Own)),
        ('G', Gate(4, "one:council", Cap)),
        ('h', Hall(3, "one:guild", Gable(1.4))),
        ('.', Court(Yard)),
        (',', Court(Yard)),
    ],
    high: (0, 6, 4),
    way: None,
};
fn tithe_barns(k: &mut Work) {
    raise(k, &TITHE_BARNS_G, &|b, l| {
        for c in ['B', 'C'] { for q in l.each(c) { if q.3 - q.1 > 20 { b.crane(q, b.level(3) - 1, Some(st(SAILCLOTH, shape::CUBE))); } } }
        let q = l.of('h');
        let (x, z) = middle(q);
        b.great_lamp((x, z), b.level(3) - 6, 4, 6);
        let t = l.of('T');
        b.clockwork((middle(t).0, b.level(5), t.1), N, 3);
        wheel_scales(b, middle(l.of('.')));
    });
}
/// A pair of scales for carts, and the beam of it going up and down.
fn wheel_scales(b: &mut crate::civ::guild::Build, (x, z): (i32, i32)) {
    for h in 1..=6 { b.k.put(x, h, z, OAK_LOG); }
    let beam = (-5..=5i16).map(|a| ([a, 0, 0], st(OAK, shape::BEAM_X))).chain([-5i16, 5].into_iter().flat_map(|a| (1..4i16).map(move |h| ([a, -h, 0], if h == 3 { st(OAK, shape::SLAB) } else { CHAIN })))).collect();
    b.moves(v(x as f32 + 0.5, 7.5, z as f32 + 0.5), Motion::Swing { axis: 2, far: 0.12, every: 6.5, late: 0.0 }, beam, true);
}

const ABBEY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 24, 28, 12, 24], rows: &[18, 50, 24, 30, 16], plan: &["  T  ", "gwNww", "KKDKw", "gaPcw", " wwww"] }],
    parts: &[
        ('T', Tower(6, "one:shrine", "one:study", Spire(2.6))),
        ('N', Hall(4, "one:nave", Gable(1.5))),
        ('D', Tower(6, "one:chapel", "one:study", Spire(1.9))),
        ('P', Hall(4, "one:chapel", Gable(1.5))),
        ('K', Hall(3, "one:chapel", Gable(1.4))),
        ('w', Rooms(3, "hall:hall;dining+kitchen+library+store+apothecary", "hall:hall;monkcell+study+monkcell", Own)),
        ('c', Court(Cloister)),
        ('g', Court(Graves)),
        ('a', Court(Beds)),
    ],
    high: (1, 6, 4),
    way: None,
};
fn mother_abbey(k: &mut Work) {
    raise(k, &ABBEY_G, &|b, l| {
        let q = l.of('T');
        b.bells((middle(q).0 - 5, middle(q).1), b.level(6) - 2, 3);
        let n = l.of('N');
        b.great_lamp(middle(n), b.level(4) - 6, 4, 6);
    });
}

const CLOTH_HALL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 16, 20, 14], rows: &[18, 38, 16], plan: &["AAGAA", "H...H", "WWTWW"] }, Sheet { cols: &[14, 20, 16, 20, 14], rows: &[18, 38, 16], plan: &["AATAA", "H...H", "WWGWW"] }],
    parts: &[
        ('A', Rooms(4, "one:market", "hall:hall;tailor+sewing+office", Own)),
        ('G', Gate(5, "one:council", Cap)),
        ('T', Tower(8, "one:lobby", "hall:hall;office+study", Spire(2.4))),
        ('H', Rooms(3, "one:weaving", "one:weaving", Own)),
        ('W', Rooms(3, "hall:hall;tailor+general+furniture+store", "hall:hall;sewing+flat+office", Own)),
        ('.', Court(Stalls)),
    ],
    high: (0, 6, 4),
    way: None,
};
fn cloth_hall(k: &mut Work) {
    raise(k, &CLOTH_HALL_G, &|b, l| {
        let t = l.of('T');
        let x = middle(t).0;
        let y = b.level(6) + 2;
        b.k.dial((x, y, t.1 - 1), N, 3, CONCRETE_WHITE, BRASS, IRON);
        b.k.hands(v(x as f32 + 0.5, y as f32 + 0.5, t.1 as f32 - 1.4), N, 2, IRON);
        for q in l.each('H') { b.line_shaft((q.0 + 2, middle(q).1), b.level(1) - 2, (q.2 - q.0 - 3).max(4)); }
    });
}

const MOOT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 14, 18, 14, 16], rows: &[18, 26, 16], plan: &["WWTWW", "WHHHW", "WWWWW"] }, Sheet { cols: &[16, 14, 18, 14, 16], rows: &[26, 18, 16], plan: &["W.T.W", "WWHWW", " WWW "] }],
    parts: &[('T', Tower(7, "one:lobby", "hall:hall;office+study", Spire(2.3))), ('H', Hall(3, "one:council", Gable(1.4))), ('W', Rooms(3, "hall:lobby;offices+library+kitchen+guild", "hall:hall;office+study+guestroom+library", Own)), ('.', Court(Paved))],
    high: (1, 5, 4),
    way: None,
};
fn moot_hall(k: &mut Work) {
    raise(k, &MOOT_G, &|b, l| {
        let q = l.of('H');
        b.great_lamp(middle(q), b.level(3) - 6, 5, 6);
        let t = l.of('T');
        b.bells((middle(t).0, middle(t).1), b.level(7) - 2, 1);
        b.pole(l.all.0 + 3, 2, 12);
    });
}

const CONSTABLES_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 16, 12, 14, 14], rows: &[16, 30, 16], plan: &["TWGWW", "S...C", "SSWCC"] }],
    parts: &[
        ('T', Tower(5, "one:office", "hall:hall;office+interrogation", Cap)),
        ('W', Rooms(3, "hall:lobby;police+office+interrogation", "hall:hall;office+barracks+messhall", Own)),
        ('G', Gate(3, "one:armoury", Own)),
        ('S', Rooms(2, "one:stable", "hall:hall;barracks+bath", Own)),
        ('C', Rooms(3, "hall:hall;cells+interrogation+cells", "hall:hall;cells", Own)),
        ('.', Court(Yard)),
    ],
    high: (0, 5, 4),
    way: None,
};
fn constables(k: &mut Work) {
    raise(k, &CONSTABLES_G, &|b, l| {
        let t = l.of('T');
        b.searchlight((middle(t).0, b.level(5) + 12, middle(t).1));
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        for s in [-6, 6] { b.k.put(middle(g).0 + s, 4, g.1 - 1, st(POLICE_LAMP, shape::POST)); }
        for q in l.each('C') { super::crown::bars_on(b, q); }
        // stocks, for whoever gives short weight
        let (x, z) = middle(l.of('.'));
        for a in [-2, 2] { b.k.put(x + a, 1, z, st(OAK, shape::POST)); b.k.put(x + a, 2, z, st(OAK, shape::POST)); }
        for a in -2..=2 { b.k.put(x + a, 3, z, st(OAK, shape::SLAB)); }
    });
}

const INN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 14, 12, 14, 14], rows: &[18, 30, 14, 16], plan: &["TTGKK", "W...W", "WWWWW", "sssss"] }],
    parts: &[
        ('T', Rooms(3, "one:tavern", "hall:hall;guestroom+bath+guestroom", Own)),
        ('K', Rooms(3, "split:dining/6,scullery/5,cellar/4", "hall:hall;guestroom+guestroom+bath", Own)),
        ('G', Gate(3, "one:lounge", Own)),
        ('W', Rooms(3, "hall:hall;lounge+dining+store+tavern", "hall:hall;guestroom+bath+guestroom", Own)),
        ('s', Rooms(1, "one:stable", "", Own)),
        ('.', Court(Paved)),
    ],
    high: (0, 5, 4),
    way: None,
};
fn coaching_inn(k: &mut Work) {
    raise(k, &INN_G, &|b, l| {
        // galleries round the court on every floor, as it has to be in a play
        let q = l.of('.');
        balconies(b, q, 1..3);
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.3 - 2);
    });
}
/// A balcony of boards round a court on so many floors, with posts under it and doors on to it.
pub(super) fn balconies(b: &mut crate::civ::guild::Build, q: (i32, i32, i32, i32), on: std::ops::Range<i32>) {
    let m = b.m;
    for f in on.clone() {
        let y = b.level(f);
        for z in q.1..=q.3 { for x in q.0..=q.2 {
            let e = (x - q.0).min(q.2 - x).min(z - q.1).min(q.3 - z);
            if e > 2 { continue }
            b.k.put(x, y, z, st(m.frame, shape::SLAB_TOP));
            if e == 2 { b.k.put(x, y + 1, z, st(m.rail, shape::PANE)); } else { for h in 1..=3 { if b.k.c.get(x, y + h, z) != KEEP { b.k.put(x, y + h, z, AIR); } } }
        } }
        for (x, z) in [(q.0 + 2, q.1 + 2), (q.2 - 2, q.1 + 2), (q.0 + 2, q.3 - 2), (q.2 - 2, q.3 - 2)] { for h in b.level(f - 1) + 1..y { b.k.put(x, h, z, st(m.frame, shape::POST)); } }
        for x in (q.0 + 8..q.2 - 6).step_by(6) { for z in [q.1 + 2, q.3 - 2] { for h in b.level(f - 1) + 1..y { b.k.put(x, h, z, st(m.frame, shape::POST)); } } }
    }
    for f in on { super::crown::gallery_doors(b, q, f); }
}

const ALMS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 16, 20, 16], rows: &[16, 34, 16, 14], plan: &["WWGWW", "P,,,P", "PWKWP", "bbbbb"] }],
    parts: &[('W', Rooms(2, "hall:lobby;reception+surgery+apothecary+kitchen", "hall:hall;office+guestroom+study", Own)), ('G', Gate(3, "one:council", Cap)), ('P', Rooms(2, "one:ward", "one:ward", Own)), ('K', Hall(3, "one:chapel", Gable(1.5))), (',', Court(Cloister)), ('b', Court(Beds))],
    high: (0, 5, 4),
    way: None,
};
fn almshouses(k: &mut Work) {
    raise(k, &ALMS_G, &|b, l| { for q in l.each('P') { let (x, z) = middle(q); b.arms_over((x - 2, z), b.level(1) - 1, 2); } });
}

const MALT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 16, 24, 16, 20], rows: &[18, 32, 18], plan: &["OWGWO", "BB.CC", "WWWWW"] }],
    parts: &[('O', Tower(5, "one:kilnroom", "one:store", Spire(1.7))), ('W', Rooms(3, "hall:hall;offices+cellar+tavern+store", "one:granary", Own)), ('G', Gate(3, "one:offices", Own)), ('B', Hall(3, "one:brewhouse", Gable(1.1))), ('C', Hall(3, "one:cellar", Gable(1.1))), ('.', Court(Yard))],
    high: (0, 6, 4),
    way: None,
};
fn maltings(k: &mut Work) {
    raise(k, &MALT_G, &|b, l| {
        let q = l.of('B');
        for (a, c) in [(8, 8), (8, 20), (20, 14)] { b.vat((q.0 + a, q.1 + c), b.level(0) + 1, 4, OAK, WATER); }
        let c = l.of('C');
        b.line_shaft((c.0 + 3, middle(c).1), b.level(3) - 4, c.2 - c.0 - 6);
        // the cowls that turn with the wind
        for o in l.each('O') { let (x, z) = middle(o); let top = (b.level(5)..b.k.c.h).rev().find(|y| !matches!(b.k.c.get(x, *y, z), KEEP | AIR)).unwrap_or(b.level(5)) + 1; let cowl = vec![([0, 0, 0], CONCRETE_WHITE), ([0, 1, 0], CONCRETE_WHITE), ([0, 2, 0], st(CONCRETE_WHITE, shape::SLAB)), ([0, 1, -1], st(OAK, shape::BEAM_Z)), ([0, 1, -2], st(OAK, shape::BEAM_Z))]; b.moves(v(x as f32 + 0.5, top as f32 + 0.5, z as f32 + 0.5), Motion::Wind { axis: 1, rate: 0.03 }, cowl, false); }
    });
}

const GRAMMAR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 18, 12, 18, 14], rows: &[16, 34, 18], plan: &["WWTWW", "W,,,L", "WWHHL"] }],
    parts: &[('W', Rooms(3, "hall:lobby;classroom+office+classroom", "hall:hall;classroom+dorm+study", Own)), ('T', Tower(6, "one:lobby", "hall:hall;office+study", Spire(2.2))), ('L', Rooms(2, "one:library", "one:library", Own)), ('H', Hall(3, "one:dining", Gable(1.4))), (',', Court(Cloister))],
    high: (1, 5, 4),
    way: None,
};
fn grammar_school(k: &mut Work) {
    raise(k, &GRAMMAR_G, &|b, l| { let t = l.of('T'); b.bells(middle(t), b.level(6) - 2, 1); b.great_lamp(middle(l.of('H')), b.level(3) - 6, 3, 6); });
}

const MANOR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 20, 20, 16], rows: &[28, 18, 16, 28], plan: &["sg.gs", "TMHMT", "M,,,M", "bbbbb"] }, Sheet { cols: &[16, 20, 20, 20, 16], rows: &[28, 18, 16, 28], plan: &[" ggg ", "TMHMT", "M   M", "sbbbs"] }],
    parts: &[
        ('T', Tower(4, "one:library", "hall:hall;bedroom+bath", Cap)),
        ('M', Rooms(3, "split:living/6,dining/6,kitchen/5,study/4", "hall:hall;bedroom+bath+bedroom+nursery+study", Own)),
        ('H', Hall(3, "one:lobby", Gable(1.5))),
        ('s', Rooms(2, "one:stable", "hall:hall;garret+garret+bath", Own)),
        ('g', Court(Garden)),
        ('.', Court(Paved)),
        (',', Court(Paved)),
        ('b', Court(Beds)),
    ],
    high: (1, 5, 4),
    way: None,
};
fn manor(k: &mut Work) {
    raise(k, &MANOR_G, &|b, l| { b.great_lamp(middle(l.of('H')), b.level(3) - 6, 4, 6); });
}

const MILL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 46, 14, 16], rows: &[18, 18, 16], plan: &["TMMW", "ppMW", "ppWW"] }],
    parts: &[('T', Tower(5, "one:millroom", "one:store", Cap)), ('M', Rooms(5, "one:millroom", "one:weaving", Own)), ('W', Rooms(3, "one:granary", "one:store", Own)), ('p', Court(Pool))],
    high: (0, 6, 4),
    way: None,
};
fn mill_row(k: &mut Work) {
    raise(k, &MILL_G, &|b, l| {
        let q = l.of('p');
        let z = q.1 + 3;
        for x in [q.0 + 10, q.0 + 24, q.2 - 10] { b.k.paddles(v(x as f32 + 0.5, 4.5, z as f32 + 0.5), 0, 6, 4, 0.10, IRON, OAK); }
        let m = l.of('M');
        for f in 1..4 { b.line_shaft((m.0 + 4, middle(m).1), b.level(f + 1) - 2, m.2 - m.0 - 8); }
    });
}

const FAIR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 26, 12, 26, 12], rows: &[14, 26, 12, 26], plan: &["WWGWW", "S...S", "SSRSS", "S...S"] }],
    parts: &[('W', Rooms(2, "hall:lobby;offices+tavern+store", "hall:hall;office+guestroom", Own)), ('G', Gate(2, "one:offices", Own)), ('S', Rooms(1, "one:stable", "", Own)), ('R', Hall(2, "one:barn", Cap)), ('.', Court(Yard))],
    high: (0, 5, 4),
    way: None,
};
fn hiring_fair(k: &mut Work) {
    raise(k, &FAIR_G, &|b, l| {
        for q in l.each('.') {
            // pens, with a lane between every two of them
            for x in (q.0 + 3..q.2 - 6).step_by(9) { for z in (q.1 + 4..q.3 - 6).step_by(8) { for a in 0..=6 { for c in 0..=5 { if (a == 0 || a == 6 || c == 0 || c == 5) && a != 3 { b.k.put(x + a, 1, z + c, st(OAK, shape::FENCE)); } } } b.k.soft(x + 1, 1, z + 1, HAY); } }
        }
    });
}

const ROWS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 12, 20, 12], rows: &[14, 32, 14], plan: &["WWGWW", "W...W", "WWWWW"] }],
    parts: &[('W', Rooms(4, "hall:hall;flat", "hall:hall;flat", Own)), ('G', Gate(4, "hall:hall;flat", Own)), ('.', Court(Yard))],
    high: (0, 4, 3),
    way: None,
};
fn galleried_rows(k: &mut Work) {
    raise(k, &ROWS_G, &|b, l| { let q = l.of('.'); balconies(b, q, 1..4); let (x, z) = middle(q); b.fountain(x, z, 2); });
}
