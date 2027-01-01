//! Crown: what it is known by.
//!
//! Everything here was decided by a committee, paid for by a lottery and opened by somebody in white gloves. It has an axis, a court of honour and a dome, and
//! from the middle of it one can see the middle of the next. Behind the second door on the left there are forty people copying something out.

use super::*;
use crate::civ::arch::*;

use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::metro::END, CROWN;
    PALACE "palace of the balance" Mega (150, 138) 5 (3, 4) Grand 7 "one:throne" "", "ruler,guard*14,servant*12,cook*6,clerk*8,minstrel*4,gardener*3", PALACE (0, 1) Crown palace;
    BASILICA "basilica of the counted" Mega (98, 158) 7 (2, 4) Grand 8 "one:nave" "", "priest*6,monk*10,choir*8,scribe*3,gardener*2,mason*3", CATHEDRAL (0, 1) Crown basilica;
    OPERA "imperial opera" Mega (102, 142) 7 (2, 4) Grand 8 "one:auditorium" "", "ruler,actor*10,minstrel*14,usher*8,tailor*4,painter*3,waiter*6,caretaker*4", MEGA_HALL (0, 1) Crown opera;
    TERMINUS "grand terminus" Works (112, 162) 5 (1, 4) Grand 7 "one:ticket" "", "stationmaster,porter*12,clerk*6,attendant*6,waiter*6,guard*4,caretaker*4", STATION (260, 4000) Inner terminus;
    MAGASIN "grand magasin" Shop (96, 88) 6 (1, 4) Shop 6 "one:department" "", "seller*18,guard*4,waiter*6,clerk*3,porter*3,caretaker*2", DEPARTMENT (300, 3000) Centre magasin;
    PREFECTURE "prefecture of police" Civic (92, 84) 5 (0, 4) Grand 6 "one:police" "", "captain,guard*16,clerk*8,scientist*2,groom*2,caretaker*2", WATCH_HOUSE (240, 3000) Centre prefecture;
    SISTERS "hospital of the sisters" Civic (134, 110) 4 (0, 4) Grand 5 "one:reception" "", "surgeon*2,medic*10,nurse*18,cook*3,priest,gardener*2,caretaker*3", HOSPITAL (280, 3200) Middle sisters;
    FACULTY "the faculties" Civic (118, 108) 5 (1, 4) Grand 6 "one:lecture" "", "teacher*10,scholar*12,librarian*4,scribe*3,caretaker*3", ACADEMY (320, 3600) Middle faculties;
    HALLES "iron market" Shop (110, 92) 2 (0, 4) Open 6 "one:market" "", "seller*20,porter*8,butcher*3,waiter*3,guard*2", MARKET_HALL (200, 2200) Inner halles;
    BOURSE "the bourse" Civic (84, 72) 4 (2, 4) Grand 7 "one:bankhall" "", "banker*6,clerk*12,guard*5,courier*4", BANK (300, 3400) Centre bourse;
    SCHOOL_OF_WAR "military school" Civic (132, 96) 4 (1, 4) Grand 5 "one:barracks" "", "captain*2,soldier*18,teacher*3,groom*3,cook*3", BARRACKS (300, 3600) Outer school_of_war;
    HOTHOUSES "botanical palace" Farm (124, 78) 3 (1, 4) House 6 "one:greenhouse" "", "gardener*8,scholar*3,waiter*2", GREENHOUSE (260, 3800) Outer hothouses;
    CORRECTION "house of correction" Civic (104, 100) 5 (0, 3) Blank 5 "one:cells" "", "warden,guard*14,clerk*3,medic,priest,cook*2", PRISON (320, 4200) Outer correction;
    CHATEAU "chateau" Home (88, 74) 3 (3, 4) Grand 5 "one:lobby" "", "servant*8,gardener*3,cook*2,guard*2", MANSION (240, 1400) Outer chateau;
    WATERWORKS "the waterworks" Works (80, 66) 3 (0, 4) Grand 6 "one:boiler" "", "engineer*5,labourer*4,clerk*2", GENERATOR (200, 2600) Outer waterworks;
}

const OFFICES: &str = "hall:lobby;office+offices+office+study";
const UPSTAIRS: &str = "hall:hall;office+offices+office+library+study";

const PALACE_G: Grand = Grand {
    sheets: &[
        Sheet { cols: &[18, 22, 14, 28, 14, 22, 18], rows: &[16, 34, 28, 30, 16], plan: &["TWWGWWT", "W.....W", "WWWHWWW", "W,,a,,W", "TWWWWWT"] },
        Sheet { cols: &[18, 22, 14, 28, 14, 22, 18], rows: &[40, 16, 30, 24, 14], plan: &["E.....E", "TWWGWWT", "W,,H,,W", "W,,H,,W", "TWWWWWT"] },
    ],
    parts: &[
        ('T', Tower(5, "hall:lobby;office+study+guestroom", "hall:hall;bedroom+bath+study", Dome(1.25))),
        ('W', Rooms(4, "hall:lobby;offices+guild+gallery+dining+kitchen+servants", "hall:hall;bedroom+bath+lounge+study+library+gallery", Own)),
        ('E', Rooms(3, "hall:lobby;servants+kitchen+store+armoury", "hall:hall;guestroom+bath+guestroom", Own)),
        ('G', Gate(5, "one:council", Dome(0.9))),
        ('H', Hall(5, "one:throne", Dome(0.72))),
        ('a', Rooms(2, "one:gallery", "one:library", Flat)),
        ('.', Court(Paved)),
        (',', Court(Garden)),
    ],
    high: (2, 7, 4),
    way: None,
};
fn palace(k: &mut Work) {
    raise(k, &PALACE_G, &|b, l| {
        let (x, z) = middle(l.of('H'));
        let y = b.level(5);
        b.great_lamp((x, z), y - 9, 5, 9);
        let (cx, cz) = middle(l.of('.'));
        b.fountain(cx, cz, 5);
        for s in [-1, 1] { b.statue((cx + s * 14, cz), 1, 3); }
        let q = l.all;
        for x in [q.0 + 4, q.2 - 4] { b.pole(x, (q.1 - 2).max(0), 14); }
        b.clockwork((x, b.level(1) + 9, l.of('H').1 + 1), S, 3);
    });
}

const BASILICA_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 14, 32, 14, 14], rows: &[18, 54, 32, 24, 18], plan: &["tTNTt", " SNS ", "ACDCA", "q SKS", "q   Q"] }, Sheet { cols: &[14, 14, 32, 14, 14], rows: &[18, 54, 32, 24, 18], plan: &["tTNTt", "gSNSQ", "ACDCA", " SKSQ", "   RR"] }],
    parts: &[
        ('T', Tower(7, "one:shrine", "one:study", Dome(1.35))),
        ('t', Court(Paved)),
        ('N', Hall(5, "one:nave", Gable(0.9))),
        ('D', Hall(6, "one:temple", Dome(1.15))),
        ('K', Hall(4, "one:chapel", Dome(0.9))),
        ('S', Rooms(1, "one:shrine", "", Flat)),
        ('C', Hall(4, "one:chapel", Gable(0.8))),
        ('A', Rooms(3, "one:crypt", "one:library", Own)),
        ('Q', Rooms(3, "hall:hall;monkcell+study+dining+library", "hall:hall;monkcell+monkcell+study", Own)),
        ('R', Rooms(3, "hall:hall;kitchen+dining+store", "hall:hall;monkcell+monkcell", Own)),
        ('q', Court(Cloister)),
        ('g', Court(Graves)),
    ],
    high: (2, 7, 4),
    way: None,
};
fn basilica(k: &mut Work) {
    raise(k, &BASILICA_G, &|b, l| {
        let (x, z) = middle(l.of('D'));
        b.pendulum((x, z), b.level(0) + 1, b.level(6));
        for q in l.each('T') { let (x, z) = middle(q); let y = b.level(7) - 2; b.bells((x - 2, z), y, 1); }
        let q = l.of('N');
        let (cx, _) = middle(q);
        // a wheel of glass over the door
        let (y, r) = (b.level(3) + 2, 7);
        for a in -r..=r { for h in -r..=r { let d = (a as f32).hypot(h as f32); if d <= r as f32 + 0.3 { b.k.put(cx + a, y + h, q.1, if d > r as f32 - 0.8 || a == 0 || h == 0 || a.abs() == h.abs() || (d - 3.5).abs() < 0.5 { STONE_TRIM } else { [GLASS_AMBER, GLASS_LANCET, GLASS_DARK][((d as i32) + a.abs()) as usize % 3] }); } } }
        for x in [cx - 12, cx + 12] { b.statue((x, (q.1 - 4).max(1)), 1, 2); }
    });
}

const OPERA_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 14, 40, 14, 16], rows: &[24, 16, 44, 30, 20], plan: &["pFFFp", "RSLSR", "RGAGR", "RGXGR", "RWWWR"] }],
    parts: &[
        ('F', Hall(4, "one:lounge", Hip(0.5))),
        ('p', Tower(4, "one:cafe", "one:lounge", Dome(1.2))),
        ('L', Hall(4, "one:lobby", Flat)),
        ('S', Rooms(4, "one:lobby", "one:lounge", Flat)),
        ('A', Hall(6, "one:auditorium", Dome(0.62))),
        ('X', Hall(7, "one:backstage", Hip(0.45))),
        ('G', Rooms(5, "hall:hall;lounge", "hall:hall;lounge+office", Flat)),
        ('R', Rooms(4, "hall:lobby;cafe+lounge+office", "hall:hall;sewing+studio+office+lounge", Own)),
        ('W', Rooms(4, "hall:hall;workshop+backstage+store", "hall:hall;sewing+studio+changing", Own)),
    ],
    high: (2, 7, 4),
    way: None,
};
fn opera(k: &mut Work) {
    raise(k, &OPERA_G, &|b, l| {
        let (x, z) = middle(l.of('A'));
        b.great_lamp((x, z), b.level(6) - 11, 7, 12);
        // behind the stage: cloths that are let down and drawn up, and the wheels for that
        let q = l.of('X');
        let (cx, cz) = middle(q);
        for (i, m) in [CARPET_RED, SAILCLOTH, CARPET_BLUE].into_iter().enumerate() {
            let w = (q.2 - q.0) / 2 - 4;
            let sheet = (-w..=w).flat_map(|a| (0..7).map(move |h| ([a as i16, -h as i16, 0], st(m, shape::PLATE)))).collect();
            b.k.mover(v(cx as f32 + 0.5, b.level(7) as f32 - 3.5, (cz - 8 + i as i32 * 6) as f32 + 0.5), Motion::Slide { axis: 4, far: 9.0, every: 46.0, rest: 0.3, late: i as f32 * 0.31 }, sheet);
        }
        b.line_shaft((q.0 + 3, cz + 10), b.level(7) - 5, q.2 - q.0 - 6);
        let q = l.of('F');
        for x in (q.0 + 4..q.2 - 2).step_by(6) { b.k.column(x, q.1 - 1, 1, b.level(3), COLUMN, CAPITAL); }
        for s in [-1, 1] { b.statue((middle(q).0 + s * 16, 2), 1, 2); }
    });
}

const TERMINUS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 30, 20, 14], rows: &[18, 20, 104, 12], plan: &["TWGWT", "WHHHW", "OSSSO", "OSSSO"] }],
    parts: &[
        ('T', Tower(5, "hall:lobby;office+store", "hall:hall;office+guestroom", Cap)),
        ('W', Rooms(4, "hall:lobby;cafe+offices+post+restaurant", "hall:hall;office+guestroom+offices", Own)),
        ('G', Hall(5, "one:lobby", Dome(0.55))),
        ('H', Hall(4, "one:ticket", Vault)),
        ('S', Court(Open)),
        ('O', Rooms(2, "hall:hall;sorting+warehouse+office+store+messhall", "hall:hall;office+guestroom+store", Flat)),
    ],
    high: (1, 7, 4),
    way: None,
};
fn terminus(k: &mut Work) {
    raise(k, &TERMINUS_G, &|b, l| {
        // ---- the shed: seven tracks under one roof, and trains that come and go
        let q = l.each('S').into_iter().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("a shed");
        let (x0, z0, x1, z1) = q;
        b.k.floor(q, 1, |x, z| if x % 8 == 0 && z % 4 == 0 { CONCRETE_DARK } else { PAVER });
        for z in z0..=z1 { for x in x0..=x1 { b.k.put(x, 0, z, CONCRETE_DARK); } }
        let foot = b.level(2) + 2;
        b.k.barrel_vault((x0 - 1, z0, x1 + 1, z1), false, foot, 17.0, |i, c| if i % 8 == 0 { STEEL_DARK } else if c % 9 == 0 { STEEL } else if (i * 7 + c * 3) % 41 == 0 { CORRUGATED } else { GLASS });
        let n = 5;
        let pitch = (x1 - x0 + 1) / n;
        for i in 0..n {
            let x = x0 + i * pitch + (pitch - 5) / 2;
            track(&mut b.k, (x, 0, z0 + 6), false, z1 - z0 - 6);
            for c in 0..5 { b.k.put(x + c, 1, z0 + 5, CONCRETE); b.k.put(x + c, 2, z0 + 5, if c == 2 { st(NEON_RED, shape::WALL) } else { st(HAZARD, shape::SLAB) }); }
            for c in -1..=5 { for y in 0..=9 { let open = (0..5).contains(&c) && y > 0 && y < 7; b.k.put(x + c, y, z1, if open { AIR } else { LIMESTONE_BRICK }); } }
            match i % 3 {
                0 => carriage(&mut b.k, (x, 1, z0 + 8), false, 46, STEEL_DARK, CLAD_RED, 4),
                1 => { let body = rolling(false, 30, STEEL_DARK, CARPET_GREEN); let late = b.k.r.f32(); b.k.mover(v(x as f32 + 2.5, 1.5, z0 as f32 + 9.5), Motion::Slide { axis: 2, far: (z1 - z0 - 44) as f32, every: 120.0, rest: 0.34, late }, body); }
                _ => {}
            }
            let p0 = x + 6;
            for z in (z0 + 8..z1 - 4).step_by(14) { if p0 + 1 < x1 { b.k.prop(p::BENCH, p0 as f32 + 0.8, 2.0, z as f32 + 0.5, 1.0); for y in 2..=foot + 1 { b.k.put(p0, y, z + 6, st(WROUGHT, shape::WALL)); } b.k.put(p0, 7, z + 7, LANTERN); } }
        }
        // the clock that everybody meets under
        let (x, z) = middle(l.of('H'));
        b.k.post(x, z, b.level(0) + 1, b.level(0) + 6, BRASS);
        for d in 0..4 { let (a, c) = DIR[d]; b.k.prop(p::TOWER_CLOCK, x as f32 + 0.5 + a as f32 * 0.6, b.level(0) as f32 + 7.0, z as f32 + 0.5 + c as f32 * 0.6, d as f32); }
        let g = l.of('G');
        let cx = middle(g).0;
        b.k.dial((cx, b.level(4) + 1, g.1 - 1), N, 4, CONCRETE_WHITE, BRASS, BLACK_MARBLE);
        b.k.hands(v(cx as f32 + 0.5, b.level(4) as f32 + 1.5, g.1 as f32 - 1.4), N, 3, IRON);
    });
}

const MAGASIN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 18, 16, 18, 20], rows: &[18, 48, 16], plan: &["CWWWC", "W...W", "CWWWC"] }],
    parts: &[
        ('C', Tower(6, "one:department", "one:department", Dome(1.1))),
        ('W', Rooms(5, "one:department", "one:department", Own)),
        ('.', Court(Atrium)),
    ],
    high: (0, 6, 4),
    way: None,
};
fn magasin(k: &mut Work) {
    raise(k, &MAGASIN_G, &|b, l| {
        let q = l.of('.');
        let (x, z) = middle(q);
        // galleries round the light: every floor has a balcony over the one below
        for f in 1..5 { let y = b.level(f); for e in 0..3 { for x in q.0 + e..=q.2 - e { for z in [q.1 + e, q.3 - e] { b.k.put(x, y, z, if e == 2 { st(MARBLE, shape::SLAB_TOP) } else { MARBLE }); if e == 2 { b.k.put(x, y + 1, z, st(WROUGHT, shape::PANE)); } } } for z in q.1 + e..=q.3 - e { for x in [q.0 + e, q.2 - e] { b.k.put(x, y, z, if e == 2 { st(MARBLE, shape::SLAB_TOP) } else { MARBLE }); if e == 2 { b.k.put(x, y + 1, z, st(WROUGHT, shape::PANE)); } } } } }
        for f in 1..5 { gallery_doors(b, q, f); }
        b.great_lamp((x, z), b.level(4), 6, 14);
        b.paternoster((q.0 + 6, q.1 + 6), 2, b.level(4));
        b.paternoster((q.2 - 7, q.3 - 6), 2, b.level(4));
    });
}
/// Out of the rooms on to a balcony round a court, on an upper floor.
pub(super) fn gallery_doors(b: &mut crate::civ::guild::Build, q: (i32, i32, i32, i32), f: i32) {
    for w in b.faces(f) {
        let v: Vec<i32> = (2..w.len - 2).filter(|u| { let (x, z) = w.at(*u, 1); x >= q.0 && x <= q.2 && z >= q.1 && z <= q.3 }).collect();
        if v.len() < 5 { continue }
        for k in [v.len() / 4, v.len() * 3 / 4] {
            let u = v[k];
            let d = b.m.door;
            b.wall(&w, u, w.lo + 1, st(d, N as u16));
            b.wall(&w, u, w.lo + 2, st(d, N as u16 | 8));
            for y in w.lo + 1..=w.lo + 3 { for o in 1..=2 { if y > w.lo + 1 || o == 1 { let (x, z) = w.at(u, o); b.k.put(x, y, z, AIR); } } }
        }
    }
}

const PREFECTURE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 16, 22, 16, 16], rows: &[16, 36, 16, 10], plan: &["TWGWT", "S...C", "SWWWC", "yyyyy"] }, Sheet { cols: &[16, 20, 14, 20, 16], rows: &[16, 24, 14, 24], plan: &["TWGWT", "S.P.C", "SWWWC", "SyyyC"] }],
    parts: &[
        ('T', Tower(6, "hall:lobby;office+interrogation", "hall:hall;office+study", Cap)),
        ('G', Gate(5, "one:council", Own)),
        ('W', Rooms(4, "hall:lobby;offices+police+office", UPSTAIRS, Own)),
        ('P', Rooms(4, "one:police", "one:offices", Own)),
        ('S', Rooms(4, "hall:hall;enginebay+armoury+stable+store", "hall:hall;barracks+messhall+bath+office", Own)),
        ('C', Rooms(3, "hall:hall;cells+interrogation+cells+ward", "hall:hall;cells", Flat)),
        ('.', Court(Yard)),
        ('y', Court(Parade)),
    ],
    high: (1, 6, 4),
    way: None,
};
fn prefecture(k: &mut Work) {
    raise(k, &PREFECTURE_G, &|b, l| {
        for q in l.each('T') { b.searchlight((middle(q).0, b.level(6) + 12, middle(q).1)); }
        let g = l.of('G');
        let (x, _) = middle(g);
        b.portcullis(x, 4, 1, 5, g.1 + 4);
        for s in [-6, 6] { b.k.put(x + s, 4, g.1 - 1, st(POLICE_LAMP, shape::POST)); b.k.put(x + s, 1, g.1 - 2, st(IRON, shape::WALL)); }
        bars_on(b, l.of('C'));
        b.pole(x - 9, 2, 13);
    });
}
/// Bars before every window of a part.
pub(super) fn bars_on(b: &mut crate::civ::guild::Build, q: (i32, i32, i32, i32)) {
    for y in 1..b.level(9).min(b.k.c.h - 1) {
        for z in q.1..=q.3 {
            for x in q.0..=q.2 {
                if x != q.0 && x != q.2 && z != q.1 && z != q.3 { continue }
                let s = b.k.c.get(x, y, z);
                if s == KEEP || !matches!(fast()[id(s) as usize].kind, Kind::Glass) { continue }
                for (a, c) in DIR { if b.outside(x + a, y, z + c) && b.k.c.inside(x + a, y, z + c) && matches!(b.k.c.get(x + a, y, z + c), KEEP | AIR) { b.k.put(x + a, y, z + c, st(BARS, shape::PANE)); } }
            }
        }
    }
}

const SISTERS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 14, 26, 14, 20, 14], rows: &[18, 36, 14, 34], plan: &["ARRGRRA", "P,P.P,P", "SSSSSSS", "P,PKP,P"] }],
    parts: &[
        ('A', Tower(4, "one:apothecary", "hall:hall;office+lab", Cap)),
        ('R', Rooms(3, "hall:lobby;reception+office+surgery+apothecary", "hall:hall;office+guestroom+library+study", Own)),
        ('G', Gate(4, "one:council", Dome(0.8))),
        ('P', Rooms(2, "one:ward", "one:ward", Own)),
        ('S', Rooms(2, "hall:hall;surgery+lab+store+bath+kitchen", "hall:hall;office+surgery+dorm+store", Flat)),
        ('K', Hall(4, "one:chapel", Gable(1.3))),
        ('.', Court(Paved)),
        (',', Court(Garden)),
    ],
    high: (1, 6, 4),
    way: None,
};
fn sisters(k: &mut Work) {
    raise(k, &SISTERS_G, &|b, l| {
        let g = l.of('G');
        let (x, z) = middle(g);
        let y = b.level(4) + 15;
        // white with a red cross, on both sides of the dome
        for a in -3..=3 { for h in -3..=3 { if (a as i32).abs() <= 1 || (h as i32).abs() <= 1 { b.k.put(x + a, b.level(3) + 1 + h, g.1 - 1, st(if a == 0 || h == 0 { NEON_RED } else { CONCRETE_WHITE }, shape::PANEL + S as u16)); } } }
        b.k.soft(x, y, z, LAMP_WARM);
        for q in l.each('P') { let (x, z) = middle(q); b.arms_over((x - 2, z), b.level(1) - 1, 3); }
    });
}

const FACULTY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 24, 30, 24, 16], rows: &[16, 34, 30, 18], plan: &["TWGWT", "W,,,W", "LWDWB", "LWWWB"] }],
    parts: &[
        ('T', Tower(5, "one:museum", "hall:hall;office+study", Cap)),
        ('W', Rooms(4, "hall:lobby;classroom+office+lecture", "hall:hall;classroom+lab+office+study", Own)),
        ('G', Gate(5, "one:council", Cap)),
        ('D', Hall(5, "one:lecture", Dome(0.85))),
        ('B', Hall(4, "one:library", Vault)),
        ('L', Rooms(4, "one:lab", "hall:hall;lab+office+lab", Own)),
        (',', Court(Cloister)),
    ],
    high: (1, 6, 4),
    way: None,
};
fn faculties(k: &mut Work) {
    raise(k, &FACULTY_G, &|b, l| {
        let (x, z) = middle(l.of('D'));
        b.orrery((x, z), b.level(5) - 5, 11);
        let g = l.of('G');
        let (cx, _) = middle(g);
        b.k.dial((cx, b.level(4) + 1, g.1 - 1), N, 3, CONCRETE_WHITE, BRASS, BLACK_MARBLE);
        b.k.hands(v(cx as f32 + 0.5, b.level(4) as f32 + 1.5, g.1 as f32 - 1.4), N, 2, IRON);
    });
}

const HALLES_G: Grand = Grand {
    sheets: &[Sheet { cols: &[32, 10, 20, 10, 32], rows: &[36, 10, 36], plan: &["M.N.M", ".....", "M.N.M"] }],
    parts: &[('M', Hall(2, "one:market", Glass)), ('N', Hall(2, "one:fishery", Glass)), ('.', Court(Stalls))],
    high: (0, 6, 4),
    way: None,
};
fn halles(k: &mut Work) {
    raise(k, &HALLES_G, &|b, l| {
        for (i, q) in l.each('M').into_iter().enumerate() {
            let (_, z) = middle(q);
            b.hooks((q.0 + 2, z), (q.2 - 2, z), b.level(2) - 2, &[if i % 2 == 0 { st(CARPET_RED, shape::WALL) } else { st(SAILCLOTH, shape::WALL) }, st(IRON, shape::THIN)]);
            b.crane(q, b.level(2) - 1, None);
        }
    });
}

const BOURSE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 46, 14], rows: &[14, 34, 14], plan: &["WWW", "WHW", "WWW"] }],
    parts: &[('W', Rooms(3, OFFICES, UPSTAIRS, Flat)), ('H', Hall(4, "one:bankhall", Glass))],
    high: (3, 7, 4),
    way: None,
};
fn bourse(k: &mut Work) {
    raise(k, &BOURSE_G, &|b, l| {
        // columns all round, as high as the house: nobody is to think that it could fall
        let q = l.all;
        let top = b.level(3);
        for x in (q.0 - 3..=q.2 + 3).step_by(5) { for z in [q.1 - 3, q.3 + 3] { b.k.column(x, z, 1, top, COLUMN, CAPITAL); } }
        for z in (q.1 - 3..=q.3 + 3).step_by(5) { for x in [q.0 - 3, q.2 + 3] { b.k.column(x, z, 1, top, COLUMN, CAPITAL); } }
        for x in q.0 - 4..=q.2 + 4 { for z in q.1 - 4..=q.3 + 4 { let out = x < q.0 || x > q.2 || z < q.1 || z > q.3; if out { b.k.put(x, top + 1, z, STONE_TRIM); b.k.put(x, top + 2, z, st(STONE_TRIM, shape::SLAB)); if b.k.free(x, 0, z) { b.k.put(x, 0, z, PLAZA); } } } }
        let (x, z) = middle(l.of('H'));
        b.great_lamp((x, z), b.level(4) - 8, 5, 8);
        b.paternoster((x - 9, z - 9), b.level(0) + 1, b.level(3));
    });
}

const SCHOOL_OF_WAR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 34, 24, 34, 16], rows: &[16, 50, 18], plan: &["TWDWT", "B...B", "BSSSB"] }],
    parts: &[
        ('T', Tower(4, "one:armoury", "hall:hall;office+study", Cap)),
        ('W', Rooms(3, "hall:lobby;offices+classroom+armoury", "hall:hall;classroom+office+study", Own)),
        ('D', Gate(4, "one:council", Dome(0.9))),
        ('B', Rooms(3, "hall:hall;barracks+messhall+bath", "hall:hall;barracks+barracks+office", Own)),
        ('S', Rooms(1, "one:stable", "", Own)),
        ('.', Court(Parade)),
    ],
    high: (1, 5, 4),
    way: None,
};
fn school_of_war(k: &mut Work) {
    raise(k, &SCHOOL_OF_WAR_G, &|b, l| { let q = l.of('.'); let (x, z) = middle(q); b.statue((x, z), 1, 4); for s in [-1, 1] { for i in 0..3 { b.pole(x + s * (12 + i * 8), q.1 + 2, 13); } } });
}

const HOTHOUSES_G: Grand = Grand {
    sheets: &[Sheet { cols: &[22, 24, 28, 24, 22], rows: &[18, 30, 18], plan: &["  P  ", "EGDGE", " ,,, "] }],
    parts: &[('P', Rooms(2, "one:lobby", "hall:hall;office+study+library", Own)), ('E', Hall(3, "one:greenhouse", Dome(0.9))), ('G', Hall(2, "one:greenhouse", Glass)), ('D', Hall(4, "one:greenhouse", Dome(0.95))), (',', Court(Beds))],
    high: (1, 6, 5),
    way: None,
};
fn hothouses(k: &mut Work) {
    raise(k, &HOTHOUSES_G, &|b, l| {
        // the domes are of glass too, and the trees go up into them
        let y0 = b.level(0) + 1;
        for c in ['E', 'D', 'G'] { for q in l.each(c) {
            let (x0, z0, x1, z1) = q;
            for y in y0 + 1..b.k.c.h { for z in z0 - 1..=z1 + 1 { for x in x0 - 1..=x1 + 1 { let s = b.k.c.get(x, y, z); if s == KEEP || s == AIR { continue } let k = fast()[id(s) as usize].kind; if matches!(k, Kind::Mat) && full_opaque(s) && !matches!(id(s), COLUMN | CAPITAL) { let rib = (x - x0) % 5 == 0 && (z - z0) % 5 == 0 || (x - x0) % 7 == 0 || y % 6 == 0; b.k.put(x, y, z, if rib { IRON } else { GLASS }); } } } }
            let t = b.k.native();
            let (cx, cz) = middle(q);
            for (a, d) in [(-5, -4), (5, 4), (0, 0), (-5, 5), (6, -5)] { b.k.put(cx + a, y0 - 1, cz + d, DIRT); b.k.tree(t, cx + a, y0, cz + d); }
        } }
    });
}

const CORRECTION_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 18, 20, 18, 20], rows: &[14, 16, 20, 16, 20], plan: &["bWWWb", ".. ..", "CCRCC", ".. ..", "..C.."] }, Sheet { cols: &[20, 18, 20, 18, 20], rows: &[14, 16, 20, 16, 20], plan: &["bWGWb", "..C..", "CCRCC", "..C..", "..C.."] }],
    parts: &[
        ('W', Rooms(3, "hall:lobby;police+office+armoury+ward", "hall:hall;office+barracks+messhall", Flat)),
        ('G', Gate(3, "one:offices", Teeth)),
        ('b', Tower(4, "one:guardpost", "one:guardpost", Teeth)),
        ('C', Rooms(4, "hall:hall;cells", "hall:hall;cells", Gable(0.5))),
        ('R', Hall(5, "one:guardpost", Cap)),
        ('.', Court(Yard)),
    ],
    high: (0, 5, 4),
    way: None,
};
fn correction(k: &mut Work) {
    raise(k, &CORRECTION_G, &|b, l| {
        let q = l.all;
        // the wall round it, twice as high as a man can jump who has been practising
        for x in q.0 - 1..=q.2 + 1 { for z in [q.3 + 1] { for y in 0..=8 { if b.k.c.inside(x, y, z) { b.k.soft(x, y, z, if y == 8 { st(LIMESTONE_BRICK, shape::SLAB) } else { LIMESTONE_BRICK }); } } } }
        for z in q.1 + 4..=q.3 + 1 { for x in [q.0 - 1, q.2 + 1] { for y in 0..=8 { if b.k.c.inside(x, y, z) { b.k.soft(x, y, z, if y == 8 { st(LIMESTONE_BRICK, shape::SLAB) } else { LIMESTONE_BRICK }); } } } }
        for q in l.each('b') { let (x, z) = middle(q); b.searchlight((x, b.level(4) + 2, z)); }
        for q in l.each('C') { bars_on(b, q); }
    });
}

const CHATEAU_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 16, 18, 14], rows: &[16, 30, 20], plan: &["W...W", "W...W", "TMHMT"] }, Sheet { cols: &[14, 18, 16, 18, 14], rows: &[20, 16, 30], plan: &["TMHMT", "M,,,M", "  ,  "] }],
    parts: &[
        ('T', Tower(4, "one:library", "hall:hall;bedroom+bath", Spire(1.8))),
        ('M', Rooms(3, "split:living/6,dining/5,kitchen/4,study/3", "hall:hall;bedroom+bath+bedroom+nursery", Own)),
        ('H', Hall(3, "one:lobby", Dome(0.9))),
        ('W', Rooms(2, "hall:hall;servants+kitchen+store+stable", "hall:hall;garret+garret+bath", Own)),
        ('.', Court(Garden)),
        (',', Court(Garden)),
    ],
    high: (1, 5, 4),
    way: None,
};
fn chateau(k: &mut Work) {
    raise(k, &CHATEAU_G, &|b, l| { let (x, z) = middle(l.of('H')); b.great_lamp((x, z), b.level(3) - 5, 3, 5); });
}

const WATERWORKS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 46, 14], rows: &[14, 28, 16], plan: &["TWT", "oEo", "ppp"] }],
    parts: &[('T', Tower(4, "one:control", "hall:hall;office+study", Cap)), ('W', Rooms(2, "hall:lobby;offices+lab+office", UPSTAIRS, Own)), ('E', Hall(3, "one:boiler", Vault)), ('o', Rooms(2, "one:workshop", "one:store", Own)), ('p', Court(Pool))],
    high: (1, 6, 4),
    way: None,
};
fn waterworks(k: &mut Work) {
    raise(k, &WATERWORKS_G, &|b, l| {
        let q = l.of('E');
        let y = b.level(0) + 1;
        b.beam_engine((q.0 + 4, q.1 + 5), y);
        b.beam_engine((q.0 + 25, q.1 + 5), y);
        b.beam_engine((q.0 + 4, q.1 + 17), y);
        b.beam_engine((q.0 + 25, q.1 + 17), y);
    });
}
