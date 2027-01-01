//! Kurogane: what it is known by.
//!
//! Nobody has ever pulled anything down here. It is built on, and round, and through; and when a tower has been finished for a week there is a noodle bar in the duct between it and the next. The lifts talk. In
//! every one of these there is a floor that the lift does not mention.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, steps, Grand, Ground, Lid, Part, Sheet};
use crate::civ::guild::skin::{Crown, Skin};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::yuki::END, KURO;
    SPINE "the spine" Mega (122, 122) 52 (2, 4) Grand 7 "one:lobby" "", "ruler,guard*18,engineer*10,clerk*20,caretaker*8,waiter*8,medic*3", MEGA_SPIRE (0, 1) Crown spine;
    TERMINAL_ONE "terminal one" Mega (142, 138) 26 (1, 4) Grand 7 "one:ticket" "", "ruler,stationmaster,porter*10,guard*8,seller*16,waiter*12,caretaker*6,engineer*4", STATION (0, 1) Crown terminal_one;
    WARD_SECURITY "ward security" Civic (82, 72) 15 (0, 4) Blank 6 "one:police" "", "captain*2,guard*22,clerk*6,scientist*4,engineer*3,medic", WATCH_HOUSE (200, 2600) Inner ward_security;
    DANCHI "danchi nine" Home (132, 82) 15 (0, 1) Blank 4 "hall:hall;flat" "", "caretaker*6,guard*2", APARTMENTS (200, 900) Outer danchi;
    NIGHT_MARKET "the night fish market" Shop (112, 84) 3 (0, 3) Open 6 "one:market" "", "seller*22,fisher*6,porter*8,cook*6,guard*2", MARKET_HALL (170, 2000) Inner night_market;
    KIKAN "the ward hospital" Civic (92, 84) 20 (0, 4) Grand 5 "one:reception" "", "surgeon*4,medic*14,nurse*20,scientist*4,engineer*2,caretaker*4", HOSPITAL (240, 3200) Middle kikan;
    PARLOUR_TOWER "nine floors of luck" Play (56, 56) 11 (0, 4) Shop 6 "one:casino" "", "dealer*8,guard*6,waiter*6,attendant*6,minstrel*3", ARCADE (160, 1500) Inner parlour_tower;
    CAPSULE_STACKS "the capsule stacks" Home (64, 62) 19 (0, 2) Blank 4 "hall:lobby;pod" "", "caretaker*4", CAPSULE (170, 700) Inner capsule_stacks;
    DATA_PLANT "the cold plant" Works (102, 84) 9 (0, 4) Blank 7 "one:control" "", "engineer*10,scientist*4,guard*6,labourer*4", GENERATOR (180, 2400) Outer data_plant;
    INCENSE_COURT "the court of incense" Faith (92, 102) 7 (1, 4) Grand 6 "one:shrine" "", "priest*4,monk*8,acolyte*6,gardener*2,seller*4", PAGODA (160, 2200) Middle incense_court;
    GAKUEN "gakuen" Civic (92, 82) 6 (1, 4) Grand 5 "one:classroom" "", "teacher*14,scholar*10,trainer*3,librarian*3,caretaker*3", SCHOOL (180, 2200) Middle gakuen;
    KOMBINAT "the kombinat" Craft (132, 92) 6 (0, 3) Bay 8 "one:factory" "", "labourer*20,engineer*6,foreman*4,mechanic*6,porter*5", FACTORY (190, 1900) Outer kombinat;
    DEPARTMENT_EIGHT "depart eight" Shop (84, 76) 12 (1, 4) Shop 6 "one:department" "", "seller*20,waiter*8,guard*4,caretaker*3,clerk*3", DEPARTMENT (220, 2400) Centre department_eight;
}

/// The glyphs they write everything with.
const WORDS: [Id; 4] = [GLYPH_PINK, GLYPH_CYAN, GLYPH_AMBER, GLYPH_RED];
const WORDS2: [Id; 4] = [GLYPH_CYAN2, GLYPH_GREEN, GLYPH_PINK2, GLYPH_AMBER2];
const BLACK_GLASS: Skin = Skin::Braced { glass: GLASS_DARK, steel: STEEL_DARK, over: 7, light: NEON_BAR_CYAN };
const BRONZE: Skin = Skin::Curtain { glass: GLASS_BRONZE, post: LACQUER_BLACK, band: BLACK_MARBLE, every: 4 };
const FLATS: Skin = Skin::Homes { wall: CONCRETE_PANEL, slab: CONCRETE, rail: BARS, hue: [CLAD_RED, CONCRETE_DARK, GLAZED_GREEN] };
const FLATS_OLD: Skin = Skin::Homes { wall: CONCRETE, slab: CONCRETE_DARK, rail: RAILING, hue: [CORTEN, SIDING_TEAL, CONCRETE_PANEL] };
const PODS: Skin = Skin::Pods { shell: CONCRETE_WHITE, glass: GLASS_DARK };
const PODS_RUST: Skin = Skin::Pods { shell: GREEBLE_LIGHT, glass: GLASS_FROST };
const SHOPS: Skin = Skin::Tenants { signs: WORDS, glass: GLASS_DARK };
const BARS_UP: Skin = Skin::Tenants { signs: WORDS2, glass: GLASS_FROST };
const MACHINES: Skin = Skin::Plant { wall: GREEBLE_DARK };
const RUSTING: Skin = Skin::Plant { wall: GREEBLE_RUST };
const NET: Skin = Skin::Net { frame: CONCRETE_DARK, glass: GLASS_DARK };

/// A tower that steps back: a wall to each of its steps, machines on the last storey of each, light up its corners.
fn tower(b: &mut crate::civ::guild::Build, q: (i32, i32, i32, i32), v: &[(i32, i32)], skins: &[Skin], light: Id, crown: Crown) {
    let parts = steps(q, v);
    for (i, (f0, f1, r)) in parts.iter().enumerate() {
        b.clothe(*r, (*f0).max(1), f1 - 1, skins[i % skins.len()]);
        b.clothe(*r, f1 - 1, *f1, if i + 1 == parts.len() { skins[i % skins.len()] } else { MACHINES });
        b.lit(*r, (*f0).max(1), *f1, light);
    }
    let (_, n, r) = parts[parts.len() - 1];
    b.crown(r, n, crown);
}

const SPINE_S: &[(i32, i32)] = &[(8, 0), (22, 3), (13, 5), (9, 8)];
const SPINE_A: &[(i32, i32)] = &[(20, 0), (10, 2), (6, 4)];
const SPINE_B: &[(i32, i32)] = &[(24, 0), (12, 3)];
const SPINE_C: &[(i32, i32)] = &[(18, 0), (9, 3)];
const SPINE_D: &[(i32, i32)] = &[(16, 0), (16, 2), (4, 5)];
const SPINE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[24, 16, 34, 16, 24], rows: &[24, 16, 34, 16, 24], plan: &["AWWWB", "W,.,W", "W.S.W", "W,.,W", "CWWWD"] }, Sheet { cols: &[24, 16, 34, 16, 24], rows: &[24, 16, 34, 16, 24], plan: &["AWGWB", "W...W", "WWSWW", "W...W", "CWWWD"] }],
    parts: &[
        ('S', Steps(SPINE_S, "hall:lobby;offices+cafe", "hall:hall;flat+office+flat+lounge", Flat)),
        ('A', Steps(SPINE_A, "hall:lobby;mart+noodle", "hall:hall;flat", Flat)),
        ('B', Steps(SPINE_B, "hall:lobby;electronics+offices", "hall:hall;office+offices+lab", Flat)),
        ('C', Steps(SPINE_C, "hall:lobby;mart+store", "hall:hall;pod", Flat)),
        ('D', Steps(SPINE_D, "hall:lobby;arcade+store", "hall:hall;flat", Flat)),
        ('W', Rooms(6, "one:foodcourt", "hall:hall;offices+noodle+mart+gym+ward+arcade", Flat)),
        ('G', Gate(6, "hall:hall;offices+lounge", Flat)),
        ('.', Court(Stalls)),
        (',', Court(Grove)),
    ],
    high: (0, 6, 3),
    way: None,
};
fn spine(k: &mut Work) {
    raise(k, &SPINE_G, &|b, l| {
        for q in l.each('W') { b.clothe(q, 1, 6, if (q.0 + q.1) % 2 == 0 { SHOPS } else { BARS_UP }); }
        for (c, v, skins, m, top) in [
            ('S', SPINE_S, &[BLACK_GLASS, BLACK_GLASS, BLACK_GLASS, BRONZE][..], NEON_BAR_CYAN, Crown::Mast(30)),
            ('A', SPINE_A, &[FLATS, FLATS, BRONZE][..], NEON_BAR_PINK, Crown::Tanks),
            ('B', SPINE_B, &[BRONZE, BLACK_GLASS][..], NEON_BAR_CYAN, Crown::Halo(NEON_BAR_CYAN)),
            ('C', SPINE_C, &[PODS, PODS_RUST][..], NEON_BAR_AMBER, Crown::Mast(16)),
            ('D', SPINE_D, &[SHOPS, FLATS_OLD, NET][..], NEON_BAR_PINK, Crown::Pad),
        ] { tower(b, l.of(c), v, skins, m, top); }
        b.hoard(l.of('A'), 3, 4, 2, 12, &[GLYPH_PINK2, AD_BOWL, GLYPH_AMBER2, AD_LOTUS], STEEL_DARK);
        b.hoard(l.of('B'), 14, 6, 3, 14, &[AD_EYE, GLYPH_CYAN, AD_CARP, GLYPH_CYAN2], STEEL_DARK);
        // bridges of glass between the towers, high up
        let s = l.of('S');
        for (c, f) in [('A', 14), ('B', 18), ('C', 12), ('D', 13)] {
            let t = l.of(c);
            let y = b.level(f);
            let (w0, w1) = (t.0 < s.0, t.1 < s.1);
            // out of the near side of the corner tower, along to the middle of the great one, and into it
            let x = if w0 { t.2 - 6 } else { t.0 + 6 };
            let z = if w1 { s.1 + 8 } else { s.3 - 8 };
            let (za, zb) = if w1 { (t.3, z + 2) } else { (z - 2, t.1) };
            let (xa, xb) = if w0 { (x - 2, s.0 + 4) } else { (s.2 - 4, x + 2) };
            let mut tube = |x0: i32, z0: i32, x1: i32, z1: i32| for px in x0..=x1 { for pz in z0..=z1 { for h in 0..=4 { if !b.outside(px, y + h, pz) { continue } let edge = px == x0 || px == x1 || pz == z0 || pz == z1; let now = b.k.c.get(px, y + h, pz); if h == 0 || h == 4 { b.k.put(px, y + h, pz, if (px + pz) % 7 == 0 { LAMP_TUBE } else { STEEL_DARK }); } else if !edge { b.k.put(px, y + h, pz, AIR); } else if now == KEEP || now == AIR { b.k.put(px, y + h, pz, GLASS_BLUE); } } } };
            tube(x - 2, za, x + 2, zb);
            tube(xa, z - 2, xb, z + 2);
        }
        b.searchlight((middle(s).0 + 7, b.level(52) + 2, middle(s).1));
    });
}
use crate::civ::canvas::KEEP;

const TERM_A: &[(i32, i32)] = &[(12, 0), (10, 2), (4, 4)];
const TERM_B: &[(i32, i32)] = &[(14, 0), (8, 3)];
const TERMINAL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[24, 24, 36, 24, 24], rows: &[24, 30, 50, 24], plan: &["AWGWB", "WHHHW", "OSSSO", "CWWWD"] }],
    parts: &[
        ('A', Steps(TERM_A, "hall:lobby;mart+offices", "hall:hall;guestroom+bath+guestroom", Flat)),
        ('B', Steps(TERM_B, "hall:lobby;electronics+store", "hall:hall;office+offices", Flat)),
        ('C', Tower(16, "hall:lobby;store", "hall:hall;pod", Flat)),
        ('D', Tower(19, "hall:lobby;store", "hall:hall;flat", Flat)),
        ('W', Rooms(8, "one:department", "one:department", Flat)),
        ('G', Hall(6, "one:lobby", Glass)),
        ('H', Hall(5, "one:ticket", Flat)),
        ('O', Rooms(4, "hall:hall;sorting+store+messhall+office", "hall:hall;office+guestroom+store", Flat)),
        ('S', Court(Open)),
    ],
    high: (0, 7, 4),
    way: None,
};
fn terminal_one(k: &mut Work) {
    raise(k, &TERMINAL_G, &|b, l| {
        let q = l.each('S').into_iter().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("a shed");
        for z in q.1..=q.3 { for x in q.0..=q.2 { b.k.put(x, 0, z, CONCRETE_DARK); b.k.put(x, 1, z, CONCRETE); } }
        // lines across under a roof of steel, and a train on most of them
        let n = 4;
        let pitch = (q.3 - q.1 + 1) / n;
        for i in 0..n {
            let z = q.1 + i * pitch + 2;
            track(&mut b.k, (q.0, 0, z), true, q.2 - q.0 + 1);
            let late = b.k.r.f32();
            if i % 2 == 0 { carriage(&mut b.k, (q.0 + 8, 1, z), true, 40, STEEL, CLAD_BLUE, 4); } else { let body = rolling(true, 30, STEEL, CLAD_BLACK); b.k.mover(v(q.0 as f32 + 3.5, 1.5, z as f32 + 2.5), Motion::Slide { axis: 0, far: (q.2 - q.0 - 36) as f32, every: 84.0, rest: 0.3, late }, body); }
            for x in (q.0 + 6..q.2 - 4).step_by(12) { b.k.prop(p::BENCH, x as f32 + 0.5, 2.0, z as f32 + 7.6, 0.0); b.k.post(x + 5, z + 8, 2, b.level(3), st(STEEL_DARK, shape::WALL)); }
        }
        let y = b.level(3) + 1;
        for z in q.1..=q.3 { for x in q.0..=q.2 { let rib = (x - q.0) % 8 == 0 || (z - q.1) % 8 == 0; b.k.put(x, y + ((x - q.0) % 16 - 8).abs() / 4, z, if rib { STEEL_DARK } else { GLASS }); } }
        for q in l.each('W') { b.clothe(q, 1, 8, if (q.0 / 7) % 2 == 0 { SHOPS } else { Skin::Curtain { glass: GLASS_BLUE, post: STEEL, band: CLAD_WHITE, every: 6 } }); }
        for q in l.each('O') { b.clothe(q, 1, 4, MACHINES); }
        tower(b, l.of('A'), TERM_A, &[Skin::Fins { fin: CLAD_WHITE, glass: GLASS_BLUE, band: CLAD_WHITE }, BRONZE], NEON_BAR_CYAN, Crown::Pad);
        tower(b, l.of('B'), TERM_B, &[BLACK_GLASS], NEON_BAR_PINK, Crown::Mast(24));
        b.clothe(l.of('C'), 1, 16, PODS);
        b.crown(l.of('C'), 16, Crown::Tanks);
        b.clothe(l.of('D'), 1, 19, FLATS_OLD);
        b.crown(l.of('D'), 19, Crown::Mast(12));
        b.hoard(l.of('A'), 9, 7, 2, 9, &[AD_CARP, GLYPH_CYAN, AD_EYE], STEEL_DARK);
        b.hoard(l.of('B'), 3, 4, 2, 11, &[GLYPH_RED, AD_CAN, GLYPH_AMBER2], STEEL_DARK);
        let g = l.of('G');
        b.k.dial((middle(g).0, b.level(4) + 1, g.1 - 1), N, 4, BLACK_MARBLE, NEON_CYAN, CONCRETE_WHITE);
        b.k.hands(v(middle(g).0 as f32 + 0.5, b.level(4) as f32 + 1.5, g.1 as f32 - 1.4), N, 3, NEON_CYAN);
    });
}

const SECURITY_T: &[(i32, i32)] = &[(5, 0), (7, 2), (3, 4)];
const SECURITY_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 18, 18, 18], rows: &[18, 28, 18], plan: &["WGTT", "C.TT", "CCWW"] }],
    parts: &[('T', Steps(SECURITY_T, "hall:lobby;police+office+interrogation", "hall:hall;office+offices+interrogation+barracks", Flat)), ('W', Rooms(6, "hall:lobby;offices+police+armoury", "hall:hall;offices+messhall+gym+lab", Flat)), ('G', Gate(6, "one:control", Flat)), ('C', Rooms(8, "hall:hall;cells+interrogation", "hall:hall;cells", Flat)), ('.', Court(Yard))],
    high: (0, 6, 3),
    way: None,
};
fn ward_security(k: &mut Work) {
    raise(k, &SECURITY_G, &|b, l| {
        let t = l.of('T');
        tower(b, t, SECURITY_T, &[Skin::Fins { fin: CONCRETE_DARK, glass: GLASS_DARK, band: CONCRETE_DARK }, NET, NET], NEON_BAR_CYAN, Crown::Pad);
        for q in l.each('W') { b.clothe(q, 1, 6, NET); }
        for q in l.each('G') { b.clothe(q, 1, 6, Skin::Curtain { glass: GLASS_DARK, post: STEEL_DARK, band: NEON_BAR_CYAN, every: 3 }); }
        for q in l.each('C') { b.clothe(q, 1, 8, Skin::Blank { wall: BOARD_CONCRETE, joint: CONCRETE_DARK, every: 6 }); super::crown::bars_on(b, q); b.teeth(q, 8); }
        for (x, z) in [(t.0 + 6, t.1 + 6), (t.2 - 6, t.3 - 6)] { b.searchlight((x, b.level(15) + 2, z)); }
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        for s in [-7, 7] { for h in 2..5 { b.k.put(middle(g).0 + s, h, g.1 - 1, st(POLICE_LAMP, shape::PANEL + S as u16)); } }
    });
}

const DANCHI_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 32, 18, 32, 18], rows: &[16, 22, 16, 14], plan: &["SSSSS", "L...L", "SSSSS", "yygyy"] }, Sheet { cols: &[18, 32, 18, 32, 18], rows: &[16, 22, 16, 14], plan: &["SSLSS", "..S..", "SSLSS", "yygyy"] }],
    parts: &[('S', Rooms(13, "hall:lobby;flat+store", "hall:hall;flat", Flat)), ('L', Tower(15, "hall:lobby;mart+noodle", "hall:hall;flat", Flat)), ('.', Court(Grove)), ('y', Court(Yard)), ('g', Court(Stalls))],
    high: (0, 4, 3),
    way: None,
};
fn danchi(k: &mut Work) {
    raise(k, &DANCHI_G, &|b, l| {
        for q in l.each('S') { b.clothe(q, 1, 13, FLATS); }
        for q in l.each('L') { b.clothe(q, 1, 15, Skin::Brick { wall: CLAD_RED, stone: CONCRETE, glass: GLASS_FROST }); b.crown(q, 15, Crown::Tanks); }
        // the number of the block, three storeys high, on its end
        let q = l.all;
        for y in b.level(9)..b.level(12) { for a in 0..7 { let on = [0b0111110, 0b1100011, 0b1100011, 0b0111111, 0b0000011, 0b0000011, 0b0111110u32][((b.level(12) - 1 - y) * 7 / (b.level(12) - b.level(9)).max(1)) as usize % 7] >> (6 - a) & 1 == 1; let z = q.1 + 4 + a; let x = q.0 - 1; if b.k.c.inside(x, y, z) && b.outside(x, y, z) { b.k.put(x, y, z, if on { st(CONCRETE_WHITE, shape::PLATE + E as u16) } else { AIR }); } } }
    });
}

const NIGHT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 24, 24, 24, 14], rows: &[14, 40, 18], plan: &["NNGNN", "FMMMF", "WWWWW"] }],
    parts: &[('M', Hall(2, "one:fishery", Saw)), ('F', Rooms(2, "one:coldroom", "hall:hall;office+guestroom", Flat)), ('N', Rooms(2, "one:noodle", "hall:hall;flat", Flat)), ('G', Gate(3, "one:offices", Flat)), ('W', Rooms(3, "one:coldroom", "hall:hall;office+dorm+store", Flat))],
    high: (0, 6, 4),
    way: None,
};
fn night_market(k: &mut Work) {
    raise(k, &NIGHT_G, &|b, l| {
        let q = l.of('M');
        for z in [q.1 + 8, q.1 + 20, q.1 + 32] { b.hooks((q.0 + 3, z), (q.2 - 3, z), b.level(2) - 2, &[st(CLAD_BLUE, shape::WALL), st(STEEL, shape::THIN), st(CONCRETE_WHITE, shape::WALL)]); }
        for q in l.each('N') { b.clothe(q, 1, 2, FLATS_OLD); }
        for q in l.each('W').into_iter().chain(l.each('F')) { b.clothe(q, 1, 3, Skin::Plant { wall: CORRUGATED }); }
        // a roof of cloth and lanterns right along the front, and the word for fish on it
        let (x0, x1, z) = (l.all.0, l.all.2, l.all.1);
        for x in x0..=x1 { for o in 1..4 { b.k.soft(x, 6 - o / 2, z - o, st(if (x / 3) % 2 == 0 { AWNING_INDIGO } else { AWNING_RED }, shape::CARPET)); } if x % 3 == 0 { b.k.soft(x, 4, z - 3, PAPER_LANTERN); } }
        let g = l.of('G');
        for a in 0..3 { let gx = middle(g).0 - 7 + a * 5; for h in 0..4 { for c in 0..4 { b.k.put(gx + c, b.level(3) + 2 + h, g.1 + 1, [AD_CARP, GLYPH_CYAN, GLYPH_RED][a as usize % 3]); } } }
    });
}

const KIKAN_T: &[(i32, i32)] = &[(10, 0), (7, 2), (3, 5)];
const KIKAN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 20, 18, 18], rows: &[16, 24, 16, 16], plan: &["WWGW", "WTTP", "WTTP", " WWW"] }],
    parts: &[('T', Steps(KIKAN_T, "hall:lobby;reception+surgery+lab", "hall:hall;ward+surgery+office+ward", Flat)), ('W', Rooms(6, "hall:lobby;reception+surgery+apothecary", "hall:hall;ward+lab+office+surgery", Flat)), ('G', Gate(6, "one:offices", Flat)), ('P', Rooms(4, "one:enginebay", "hall:hall;ward+lab", Flat))],
    high: (0, 6, 3),
    way: None,
};
fn kikan(k: &mut Work) {
    raise(k, &KIKAN_G, &|b, l| {
        let t = l.of('T');
        let white = Skin::Ribbon { wall: CLAD_WHITE, glass: GLASS_BLUE };
        tower(b, t, KIKAN_T, &[white], NEON_BAR_CYAN, Crown::Pad);
        for c in ['W', 'G'] { for q in l.each(c) { b.clothe(q, 1, 6, Skin::Net { frame: CLAD_WHITE, glass: GLASS_BLUE }); } }
        for q in l.each('P') { b.clothe(q, 1, 4, MACHINES); }
        let y = b.level(8);
        for a in -4..=4 { for h in -4..=4 { if (a as i32).abs() <= 1 || (h as i32).abs() <= 1 { b.k.put(middle(t).0 + a, y + h, t.1 - 1, NEON_RED); } } }
    });
}

const PARLOUR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 14], rows: &[18, 16, 12], plan: &["TTT", "TCT", "TTT"] }],
    parts: &[('T', Rooms(9, "one:casino", "one:arcade", Flat)), ('C', Tower(11, "one:lounge", "hall:hall;office+lounge", Flat))],
    high: (0, 6, 4),
    way: None,
};
fn parlour_tower(k: &mut Work) {
    raise(k, &PARLOUR_G, &|b, l| {
        let q = l.all;
        b.clothe(q, 1, 9, SHOPS);
        b.lit(q, 1, 9, NEON_BAR_PINK);
        for (i, x) in (3..q.2 - q.0 - 5).step_by(11).enumerate() { b.hoard(q, x, 5, 2, 9, &[[GLYPH_PINK, AD_LOTUS], [GLYPH_AMBER, AD_BOWL], [GLYPH_CYAN2, AD_CAN], [GLYPH_RED, AD_EYE]][i % 4], STEEL_DARK); }
        // a ball of steel as large as a room rolls in a dish on the roof
        let (x, z) = (middle(q).0, middle(q).1);
        let ball = (-3..=3i16).flat_map(|a| (-3..=3i16).flat_map(move |h| (-3..=3i16).filter(move |c| (6..=11).contains(&(a * a + h * h + c * c))).map(move |c| ([a, h, c], STEEL)))).collect();
        b.k.ring(x as f32 + 0.5, z as f32 + 0.5, 8.0, 9.2, b.level(11) + 2, st(NEON_BAR_AMBER, shape::CUBE));
        b.k.ring(x as f32 + 0.5, z as f32 + 0.5, 4.0, 8.0, b.level(11) + 1, st(STEEL_DARK, shape::CUBE));
        b.k.mover(v(x as f32 + 0.5, b.level(11) as f32 + 5.5, z as f32 + 0.5), Motion::Ring { axis: 1, r: 4.5, rate: 0.12, late: 0.0 }, ball);
    });
}

const CAPSULE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 16], rows: &[16, 18, 16], plan: &["AWB", "W.W", "CWD"] }],
    parts: &[('A', Tower(19, "hall:lobby;pod", "hall:hall;pod", Flat)), ('B', Tower(15, "hall:lobby;mart", "hall:hall;pod", Flat)), ('C', Tower(13, "hall:lobby;noodle", "hall:hall;pod", Flat)), ('D', Tower(17, "hall:lobby;bath", "hall:hall;pod", Flat)), ('W', Rooms(4, "one:bathhall", "hall:hall;pod", Flat)), ('.', Court(Yard))],
    high: (0, 5, 3),
    way: None,
};
fn capsule_stacks(k: &mut Work) {
    raise(k, &CAPSULE_G, &|b, l| {
        for (c, n, s) in [('A', 19, PODS), ('B', 15, PODS_RUST), ('C', 13, PODS_RUST), ('D', 17, PODS)] { let q = l.of(c); b.clothe(q, 1, n, s); b.crown(q, n, if n % 4 == 3 { Crown::Mast(14) } else { Crown::Tanks }); }
        for q in l.each('W') { b.clothe(q, 1, 4, BARS_UP); }
        // the crane that brought them is still up there
        let q = l.of('A');
        let (x, z, y) = (middle(q).0, middle(q).1 + 3, b.level(19));
        for h in 1..12 { b.k.soft(x, y + h, z, st(HAZARD, shape::WALL)); }
        let late = b.k.r.f32();
        b.k.mover(v(x as f32 + 0.5, y as f32 + 12.5, z as f32 + 0.5), Motion::Swing { axis: 1, far: 1.4, every: 70.0, late }, (-6..22i16).map(|a| ([a, 0, 0], if a < -3 { CONCRETE } else { HAZARD })).chain((1..8i16).map(|h| ([20, -h, 0], CHAIN))).chain((-1..=1i16).flat_map(|a| (0..3i16).flat_map(move |h| (-1..=1i16).map(move |c| ([20 + a, -8 - h, c], if h == 1 && c == -1 && a == 0 { GLASS_DARK } else { CONCRETE_WHITE }))))).collect());
    });
}

const DATA_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 30, 24, 18], rows: &[18, 34, 20], plan: &["WWGW", "RHHT", "RWWT"] }],
    parts: &[('H', Hall(4, "one:control", Flat)), ('R', Rooms(9, "one:signal", "one:signal", Flat)), ('T', Tower(7, "one:boiler", "one:control", Flat)), ('W', Rooms(4, "hall:lobby;offices+lab+workshop+coldroom", "hall:hall;office+lab+dorm", Flat)), ('G', Gate(4, "one:guardpost", Flat))],
    high: (0, 7, 4),
    way: None,
};
fn data_plant(k: &mut Work) {
    raise(k, &DATA_G, &|b, l| {
        let q = l.of('H');
        let y = b.level(0) + 1;
        for q in l.each('R') { b.clothe(q, 1, 9, Skin::Fins { fin: STEEL_DARK, glass: GREEBLE_DARK, band: NEON_BAR_CYAN }); }
        for q in l.each('T') { b.clothe(q, 1, 7, MACHINES); }
        for q in l.each('W').into_iter().chain(l.each('G')) { b.clothe(q, 1, 4, Skin::Ribbon { wall: CONCRETE_DARK, glass: GLASS_DARK }); }
        for x in (q.0 + 8..q.2 - 6).step_by(12) { b.turbine((x, q.1 + 6), y); }
        b.crane(q, b.level(4) - 1, None);
        // fans on the roof, as many as there is room for
        let r = l.of('R');
        for z in (r.1 + 6..r.3 - 4).step_by(11) { let y = b.level(9) + 2; b.k.ring(middle(r).0 as f32 + 0.5, z as f32 + 0.5, 4.2, 5.2, y - 1, CONCRETE); b.k.ring(middle(r).0 as f32 + 0.5, z as f32 + 0.5, 4.2, 5.2, y, CONCRETE); b.fan(v(middle(r).0 as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), 4, 1, 0.5, STEEL); }
        for t in l.each('T') { for h in 0..26 { let y = b.level(7) + 1 + h; b.k.ring(middle(t).0 as f32 + 0.5, middle(t).1 as f32 + 0.5, 4.0 - h as f32 * 0.04, 5.6 - h as f32 * 0.05, y, if h % 8 == 7 { st(HAZARD, shape::CUBE) } else { st(CONCRETE, shape::CUBE) }); } b.k.smoke(middle(t).0, b.level(7) + 27, middle(t).1); }
    });
}

const INCENSE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 18, 18, 18, 16], rows: &[12, 30, 30, 18], plan: &["ggGgg", "W...P", "W.H.W", "WWWWg"] }],
    parts: &[('H', Hall(3, "one:temple", Swept(0.9))), ('P', Tower(7, "one:shrine", "one:shrine", Swept(1.0))), ('G', Gate(2, "one:study", Swept(0.8))), ('W', Rooms(2, "one:shrine", "hall:hall;monkcell+study", Gable(0.7))), ('.', Court(Stalls)), ('g', Court(Grove))],
    high: (1, 5, 4),
    way: None,
};
fn incense_court(k: &mut Work) {
    raise(k, &INCENSE_G, &|b, l| {
        let p = l.of('P');
        for c in ['H', 'P', 'W', 'G'] { for q in l.each(c) { let n = match c { 'P' => 7, 'H' => 3, _ => 2 }; b.clothe(q, 0, n, Skin::Piers { stone: RED_LACQUER, panel: LACQUER_BLACK, glass: SHOJI }); } }
        for f in 1..7 { let y = b.level(f) + 1; for e in 1..=4 { for x in p.0 - e..=p.2 + e { for z in [p.1 - e, p.3 + e] { b.k.soft(x, y + (4 - e) / 2, z, st(ROOF_BLACK, if e % 2 == 0 { shape::SLAB } else { shape::CUBE })); } } for z in p.1 - e..=p.3 + e { for x in [p.0 - e, p.2 + e] { b.k.soft(x, y + (4 - e) / 2, z, st(ROOF_BLACK, if e % 2 == 0 { shape::SLAB } else { shape::CUBE })); } } } for (x, z) in [(p.0 - 4, p.1 - 4), (p.2 + 4, p.1 - 4), (p.0 - 4, p.3 + 4), (p.2 + 4, p.3 + 4)] { b.k.soft(x, y - 1, z, NEON_RED); } }
        b.great_lamp(middle(l.of('H')), b.level(3) - 5, 4, 5);
        // a bowl of ash as wide as a cart
        let (x, z) = (middle(l.of('H')).0, l.of('H').1 - 9);
        b.k.ring(x as f32 + 0.5, z as f32 + 0.5, 1.6, 2.8, 1, BRASS); b.k.disc(x as f32 + 0.5, z as f32 + 0.5, 1.7, 1, GRAVEL); b.k.smoke(x, 3, z);
    });
}

const GAKUEN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 14, 20, 14], rows: &[16, 38, 20], plan: &["WWTWW", "W...L", "WWWDD"] }],
    parts: &[('W', Rooms(5, "hall:lobby;classroom+office+lab", "hall:hall;classroom+lab+classroom+office", Flat)), ('T', Tower(6, "one:lobby", "hall:hall;offices+study", Flat)), ('L', Rooms(4, "one:library", "one:library", Flat)), ('D', Hall(3, "one:gym", Vault)), ('.', Court(Parade))],
    high: (0, 5, 4),
    way: None,
};
fn gakuen(k: &mut Work) {
    raise(k, &GAKUEN_G, &|b, l| {
        for q in l.each('W') { b.clothe(q, 1, 5, Skin::Ribbon { wall: CONCRETE, glass: WINDOW }); }
        for q in l.each('L') { b.clothe(q, 1, 4, Skin::Fins { fin: FIN_WOOD, glass: GLASS_DARK, band: CONCRETE_WHITE }); }
        let t = l.of('T');
        b.clothe(t, 1, 6, Skin::Blank { wall: RED_BRICK, joint: CONCRETE, every: 5 });
        b.crown(t, 6, Crown::Screen(5, STEEL_DARK));
        b.k.dial((middle(t).0, b.level(4) + 2, t.1 - 1), N, 3, CONCRETE_WHITE, STEEL_DARK, BLACK_MARBLE);
        b.k.hands(v(middle(t).0 as f32 + 0.5, b.level(4) as f32 + 2.5, t.1 as f32 - 1.4), N, 2, IRON);
    });
}

const KOMBINAT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 36, 30, 20, 16], rows: &[18, 40, 22], plan: &["WWWGW", "FHHHB", "FWrrB"] }],
    parts: &[('H', Hall(3, "one:factory", Saw)), ('F', Hall(4, "one:foundry", Vault)), ('B', Rooms(6, "one:boiler", "one:store", Flat)), ('W', Rooms(4, "hall:lobby;offices+workshop+messhall+store", "hall:hall;office+barracks+lab", Flat)), ('G', Gate(4, "one:control", Flat)), ('r', Court(Rails))],
    high: (0, 7, 4),
    way: None,
};
fn kombinat(k: &mut Work) {
    raise(k, &KOMBINAT_G, &|b, l| {
        let q = l.of('H');
        for q in l.each('W').into_iter().chain(l.each('G')) { b.clothe(q, 1, 4, Skin::Brick { wall: DARK_BRICK, stone: CONCRETE_DARK, glass: PANES }); }
        for q in l.each('B') { b.clothe(q, 1, 6, RUSTING); }
        b.crane(q, b.level(3) - 1, Some(STEEL));
        b.hooks((q.0 + 3, q.1 + 9), (q.2 - 3, q.1 + 9), b.level(2), &[RIVETED, STEEL, RUST_PLATE]);
        b.hammers((q.0 + 8, q.3 - 7), b.level(0) + 1, 8);
        for x in (q.0 + 12..q.2 - 8).step_by(14) { b.press((x, q.1 + 18), b.level(0) + 1); }
        for z in [l.of('F').1 + 10, l.of('F').1 + 26] { b.vat((middle(l.of('F')).0, z), b.level(0) + 1, 5, RIVETED, LAVA); }
        let f = l.of('B');
        for z in [f.1 + 8, f.1 + 24, f.1 + 40] { for h in 0..34 { b.k.disc(middle(f).0 as f32 + 0.5, z as f32 + 0.5, 2.9 - h as f32 * 0.02, b.level(6) + 1 + h, if h % 9 < 2 { st(HAZARD, shape::CUBE) } else { st(CONCRETE, shape::CUBE) }); } b.k.smoke(middle(f).0, b.level(6) + 36, z); }
    });
}

const DEPART_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 14, 16, 14, 14], rows: &[18, 30, 20], plan: &["DDDDD", "D...T", "DDDTT"] }],
    parts: &[('D', Rooms(9, "one:department", "one:department", Flat)), ('T', Tower(12, "one:foodcourt", "one:restaurant", Flat)), ('.', Court(Atrium))],
    high: (0, 6, 4),
    way: None,
};
fn department_eight(k: &mut Work) {
    raise(k, &DEPART_G, &|b, l| {
        let q = l.all;
        for p in l.each('D') { b.clothe(p, 1, 3, SHOPS); b.clothe(p, 3, 8, Skin::Blank { wall: CLAD_WHITE, joint: STEEL_DARK, every: 8 }); b.clothe(p, 8, 9, Skin::Curtain { glass: GLASS_BRONZE, post: STEEL_DARK, band: NEON_BAR_PINK, every: 4 }); }
        for p in l.each('T') { b.clothe(p, 1, 12, BRONZE); }
        b.hoard(q, 4, 6, 3, 8, &[GLYPH_RED, GLYPH_PINK], STEEL_DARK);
        b.hoard(q, 20, 14, 4, 8, &[AD_EYE, AD_CAN], STEEL_DARK);
        b.hoard(q, 42, 14, 4, 8, &[AD_LOTUS, AD_BOWL], STEEL_DARK);
        b.hoard(q, 64, 6, 3, 8, &[GLYPH_CYAN2, GLYPH_AMBER2], STEEL_DARK);
        // a wheel on the roof, with seats in it, that goes round all night
        let t = l.of('D');
        let (x, z, y) = (middle(t).0 + 12, t.1 + 9, b.level(9) + 15);
        let mut w = crate::civ::guild::works::cog(12, 2, STEEL, NEON_PINK);
        w.extend((0..12).map(|i| { let a = i as f32 / 12.0 * std::f32::consts::TAU; ([(a.cos() * 12.0).round() as i16, (a.sin() * 12.0).round() as i16, 1], [NEON_PINK, NEON_CYAN, NEON_YELLOW][i % 3]) }));
        b.k.mover(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), Motion::Spin { axis: 2, rate: 0.012 }, w);
        for s in [-5, 5] { b.k.strut((x + s, b.level(9) + 1, z + 1), (x, y, z + 1), STEEL_DARK); }
    });
}
