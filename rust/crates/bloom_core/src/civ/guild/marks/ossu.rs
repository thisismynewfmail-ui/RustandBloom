//! Ossuun: what it is known by.
//!
//! Brick, and brick, and then blue where the sun will strike it. It is cool inside and one hears water. All of it is turned toward one place, and the floors slope toward it, so little that one only sees it if something is
//! spilt. They measure everything here: grain, water, shadows, people. What they are measuring it against is not on show.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::salt::END, OSSU;
    STAIR_OF_HEAVEN "stair of heaven" Mega (156, 156) 4 (2, 4) Grand 7 "one:temple" "", "ruler,priest*14,acolyte*12,guard*12,scribe*6,cook*4,gardener*3", MEGA_ZIGGURAT (0, 1) Crown stair_of_heaven;
    SUN_PALACE "palace of the long shadow" Mega (146, 136) 4 (3, 4) Grand 7 "one:throne" "", "ruler,guard*18,servant*12,scribe*8,cook*6,gardener*6,minstrel*4", PALACE (0, 1) Crown sun_palace;
    BAZAAR "the covered bazaar" Shop (128, 102) 2 (0, 4) Open 6 "one:market" "", "seller*30,porter*10,guard*4,waiter*6", MARKET_HALL (170, 2000) Inner bazaar;
    WARDENS "house of the wardens" Civic (84, 78) 4 (0, 4) Grand 5 "one:police" "", "captain,guard*18,scribe*4,medic,groom*2", WATCH_HOUSE (160, 2400) Centre wardens;
    HEALING "house of healing" Civic (96, 84) 3 (0, 4) Grand 6 "one:ward" "", "surgeon*2,medic*9,nurse*12,scribe*2,gardener*2,cook*2", HOSPITAL (190, 2500) Middle healing;
    TABLETS "house of ten thousand tablets" Civic (102, 92) 4 (1, 4) Grand 6 "one:library" "", "librarian*6,scribe*14,scholar*8,teacher*6,guard*2", ACADEMY (220, 3000) Middle tablets;
    CARAVANSERAI "the caravanserai" Table (96, 96) 3 (0, 4) Bay 6 "one:stable" "", "landlord,groom*8,cook*6,waiter*8,porter*6,guard*4", INN (150, 1600) Outer caravanserai;
    GRANARIES "the seven granaries" Farm (104, 66) 2 (0, 4) Blank 6 "one:granary" "", "porter*12,scribe*4,guard*4", GRANARY (150, 1900) Outer granaries;
    HAMMAM "the blue hammam" Play (84, 76) 3 (0, 4) Grand 6 "one:bathhall" "", "attendant*12,waiter*3,engineer*2,minstrel*2", BATHHOUSE (150, 1900) Inner hammam;
    KILNS "the brick kilns" Craft (96, 78) 3 (0, 3) Bay 6 "one:kilnroom" "", "potter*8,labourer*12,foreman*2,porter*4", POTTERY (140, 1800) Outer kilns;
    BULL_RING "ring of the bulls" Play (118, 116) 4 (1, 4) Open 6 "one:arena" "", "gladiator*8,herder*6,guard*6,priest*2,waiter*4", ARENA (260, 3600) Outer bull_ring;
    INSULAE "the houses of the shade" Home (88, 84) 4 (0, 2) Blank 4 "hall:hall;flat" "", "landlord,caretaker*2", TENEMENT (150, 700) Middle insulae;
    PLEASANCE "the walled garden" Home (102, 94) 3 (3, 4) Grand 5 "one:lobby" "", "servant*8,gardener*6,cook*3,guard*3", MANSION (160, 1400) Outer pleasance;
}

const STAIR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 108, 18], rows: &[18, 108, 18], plan: &["WGW", "WZW", "WWW"] }],
    parts: &[('W', Rooms(2, "hall:hall;shrine+store+monkcell+kitchen+study", "hall:hall;monkcell+study+office", Teeth)), ('G', Gate(3, "one:shrine", Teeth)), ('Z', Court(Open))],
    high: (0, 6, 4),
    way: None,
};
fn stair_of_heaven(k: &mut Work) {
    raise(k, &STAIR_G, &|b, l| {
        let q = l.of('Z');
        let (cx, cz) = middle(q);
        for z in q.1..=q.3 { for x in q.0..=q.2 { b.k.put(x, 0, z, if (x - cx).abs() < 6 { TILE_TEAL } else if (x + z) % 11 == 0 { SANDSTONE_GLYPH } else { SANDSTONE_BRICK }); } }
        // six steps, every one of them as high as a house and of another colour, and his own house on the top of it for the seventh
        let of = [SANDSTONE_BRICK, RED_SANDSTONE, GLAZED_LAPIS, SANDSTONE_BRICK, TILE_TEAL, GLAZED_WHITE];
        let (r0, up, back) = (46, 7, 7);
        for (i, m) in of.into_iter().enumerate() {
            let i = i as i32;
            let r = r0 - i * back;
            let (y0, y1) = (1 + i * up, (i + 1) * up);
            for y in y0..=y1 {
                let r = r - (y - y0) / 4;
                for a in -r..=r { for c in -r..=r {
                    let e = (a as i32).abs().max((c as i32).abs());
                    if y < y1 && e < r - 2 { continue }
                    let nook = e == r && ((a + c) as i32).rem_euclid(5) == 0 && y > y0 + 1 && y < y1 - 1;
                    b.k.put(cx + a, y, cz + c, if nook { SANDSTONE_GLYPH } else if y == y1 { SANDSTONE_BRICK } else { m });
                } }
            }
            // a wall along the edge that one can lean on, and something green behind it
            let r = r - (up - 1) / 4;
            for a in -r..=r { for c in -r..=r { let e = (a as i32).abs().max((c as i32).abs()); if e == r && (a as i32).abs() > 9 { b.k.soft(cx + a, y1 + 1, cz + c, if (a + c) % 3 == 0 { st(m, shape::CUBE) } else { st(m, shape::SLAB) }); } else if e == r && c > 0 { b.k.soft(cx + a, y1 + 1, cz + c, st(m, shape::SLAB)); } } }
            if i < 5 { for a in (-r + 4..r - 3).step_by(8) { if (a as i32).abs() > 11 { for c in [-r + 2, r - 2] { b.k.put(cx + a, y1, cz + c, GRASS); b.small_tree(cx + a, y1 + 1, cz + c); } } } }
        }
        // rooms in the lowest of them round a hall in the middle, and a way in on every side but the front, where the stair is
        let y = 1;
        for a in -36..=36 { for c in -36..=36 {
            let e = (a as i32).abs().max((c as i32).abs());
            let wall = e == 36 || e == 20 || ((a as i32).abs() == 12 || (c as i32).abs() == 12) && e > 20;
            for h in y..up { b.k.put(cx + a, h, cz + c, if wall { SANDSTONE_BRICK } else { AIR }); }
            b.k.put(cx + a, 0, cz + c, if e <= 20 { TILE_TEAL } else { SANDSTONE_BRICK });
        } }
        for (dx, dz) in DIR { for w in -1..=1 { for h in y..=4 { for e in [20, 36] { b.k.put(cx + dx * e + if dx == 0 { w } else { 0 }, h, cz + dz * e + if dz == 0 { w } else { 0 }, AIR); } } } }
        for (dx, dz) in [DIR[1], DIR[2], DIR[3]] { for e in 37..=r0 + 1 { for w in -2..=2i32 { for h in y..=5 { b.k.put(cx + dx * e + if dx == 0 { w } else { 0 }, h, cz + dz * e + if dz == 0 { w } else { 0 }, if w.abs() == 2 && e < r0 { GLAZED_LAPIS } else if h == 5 && e < r0 { LAMP_WARM } else { AIR }); } } } }
        for (a0, c0, a1, c1, what) in [(-35, -11, -21, 11, "library"), (21, -11, 35, 11, "strongroom"), (-11, 21, 11, 35, "shrine"), (-11, -35, 11, -21, "chapel"), (-35, -35, -13, -21, "store"), (13, -35, 35, -21, "monkcell"), (-35, 21, -13, 35, "crypt"), (13, 21, 35, 35, "study")] {
            // a door from the ring into each
            let (mx, mz) = ((a0 + a1) / 2, (c0 + c1) / 2);
            if (mx as i32).abs() > 20 && (mz as i32).abs() > 20 { for h in y..=3 { for d in 0..2 { b.k.put(cx + if mx < 0 { -12 } else { 12 }, h, cz + mz + d, AIR); } } }
            b.k.room(what, (cx + a0, cz + c0, cx + a1, cz + c1), y, up);
        }
        b.k.room("temple", (cx - 19, cz - 19, cx + 19, cz + 19), y, up);
        for (a, c) in [(-12, -12), (12, -12), (-12, 12), (12, 12)] { for h in y..up { b.k.put(cx + a, h, cz + c, SANDSTONE_GLYPH); } }
        // up the front of it a stair for the god, and one on either side for whoever carries him
        let top = up * of.len() as i32;
        for h in 0..top {
            let z = cz - r0 - 7 + h;
            for w in -8..=8i32 {
                let rail = w.abs() == 8 || w.abs() == 3;
                for y in 1..=h { let s = b.k.c.get(cx + w, y, z); if s == KEEP || s == AIR { b.k.put(cx + w, y, z, if w.abs() == 8 && y % 4 == 0 { GLAZED_LAPIS } else { SANDSTONE_BRICK }); } }
                for a in 2..6 { b.k.put(cx + w, h + a, z, AIR); }
                b.k.put(cx + w, h + 1, z, if rail { GLAZED_LAPIS } else { st(SANDSTONE_BRICK, shape::STAIR + S as u16) });
                if rail && h % 7 == 3 { b.k.put(cx + w, h + 2, z, BRASS); b.k.flame(v((cx + w) as f32 + 0.5, h as f32 + 3.4, z as f32 + 0.5), 1); }
            }
        }
        // at the top of it his house, with a light in it, and the eye of the sun that is turned after the sun
        let y = top + 1;
        for a in -7..=7i32 { for c in -7..=7i32 { let e = a.abs().max(c.abs()); for h in 0..8 { let wall = e == 7; let door = c == -7 && a.abs() <= 1 && h < 4; b.k.put(cx + a, y + h, cz + c, if wall && !door { if h == 7 || a.abs() == c.abs() { ROOF_GOLD } else if h % 3 == 2 { GLAZE_BEAST } else { GLAZED_LAPIS } } else { AIR }); } b.k.put(cx + a, y + 8, cz + c, ROOF_GOLD); } }
        b.k.room("shrine", (cx - 6, cz - 6, cx + 6, cz + 6), y, y + 8);
        let mut eye = crate::civ::guild::works::cog(6, 2, ROOF_GOLD, LAMP_WARM);
        eye.extend((-2..=2i16).flat_map(|a| (-2..=2i16).filter(move |h| a * a + h * h <= 5).map(move |h| ([a, h, 0], if a == 0 && h == 0 { LAMP_WARM } else { BRASS }))));
        b.moves(v(cx as f32 + 0.5, (y + 17) as f32 + 0.5, cz as f32 + 0.5), Motion::Hand { axis: 1, minutes: false }, eye, false);
        for h in 9..11 { b.k.put(cx, y + h, cz, ROOF_GOLD); }
    });
}

const PALACE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 24, 18, 20, 18, 24, 12], rows: &[18, 32, 20, 36, 20], plan: &["TWWGWWT", "W.....W", "WWWHWWW", "W,WHW,W", "TWWWWWT"] }],
    parts: &[('T', Tower(4, "one:guardpost", "one:guardpost", Teeth)), ('W', Rooms(3, "hall:hall;offices+gallery+kitchen+store+servants", "hall:hall;bedroom+bath+lounge+study+guestroom", Teeth)), ('G', Gate(4, "one:council", Dome(0.9))), ('H', Hall(4, "one:throne", Dome(0.9))), ('.', Court(Pool)), (',', Court(Garden))],
    high: (1, 6, 4),
    way: None,
};
fn sun_palace(k: &mut Work) {
    raise(k, &PALACE_G, &|b, l| {
        let g = l.of('G');
        // glazed from the foot to the teeth on both sides of the gate, with beasts on it in relief
        for x in g.0 - 8..=g.2 + 8 { for y in 1..b.level(3) { let z = g.1 - 1; if b.outside(x, y, z) && ((x - middle(g).0) as i32).abs() > 6 { b.k.put(x, y, z, st(if y % 6 == 0 { ROOF_GOLD } else if (x / 3 + y / 3) % 4 == 0 { TILE_TEAL } else { BLUE_BRICK }, shape::PANEL + S as u16)); } } }
        b.great_lamp(middle(l.of('H')), b.level(4) - 7, 5, 8);
        for s in [-16, 16] { b.statue((middle(g).0 + s, (g.1 - 4).max(2)), 1, 4); }
        b.portcullis(middle(g).0, 4, 1, 5, g.1 + 4);
    });
}

const BAZAAR_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 12, 18, 20, 18, 12, 18], rows: &[18, 12, 16, 14, 16, 16], plan: &["SaSGSaS", "bbbdbbb", "SaSDSaS", "bbbdbbb", "SaSkSaS", "SaSkSaS"] }],
    parts: &[('S', Rooms(1, "one:market", "", Dome(0.5))), ('a', Hall(1, "one:market", Vault)), ('b', Hall(1, "one:market", Vault)), ('d', Hall(1, "one:market", Dome(0.8))), ('D', Hall(2, "one:cafe", Dome(1.0))), ('k', Rooms(1, "one:tearoom", "", Dome(0.5))), ('G', Gate(2, "one:offices", Teeth))],
    high: (0, 6, 4),
    way: None,
};
fn bazaar(k: &mut Work) {
    raise(k, &BAZAAR_G, &|b, l| {
        let (x, z) = middle(l.of('D'));
        b.fountain(x, z, 2);
        b.great_lamp((x, z), b.level(2) - 3, 4, 5);
        // carpets hung from the roof of every street
        for c in ['a', 'b'] { for q in l.each(c) { let (x, z) = middle(q); let along_x = q.2 - q.0 > q.3 - q.1; for i in (-6..=6).step_by(4) { let (px, pz) = if along_x { (x + i, z) } else { (x, z + i) }; for w in -2..=2i32 { for h in 0..2 { let (a, d) = if along_x { (0, w) } else { (w, 0) }; b.k.soft(px + a, b.level(1) - 1 - h, pz + d, st([CARPET_RED, CARPET_WEAVE, AWNING_INDIGO, AWNING_OCHRE][((i + 8) / 4) as usize % 4], if along_x { shape::PLATE + E as u16 } else { shape::PLATE + S as u16 })); } } } } }
    });
}

const WARDEN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 18, 14, 16, 14], rows: &[16, 34, 20], plan: &["TWGWT", "B...C", "BWWCC"] }],
    parts: &[('T', Tower(5, "one:guardpost", "hall:hall;office+interrogation", Teeth)), ('W', Rooms(3, "hall:lobby;police+offices+armoury", "hall:hall;office+messhall+study", Teeth)), ('G', Gate(4, "one:guardpost", Teeth)), ('B', Rooms(2, "hall:hall;stable+bath+store", "hall:hall;barracks", Teeth)), ('C', Rooms(3, "hall:hall;cells+interrogation", "hall:hall;cells", Teeth)), ('.', Court(Parade))],
    high: (0, 6, 4),
    way: None,
};
fn wardens(k: &mut Work) {
    raise(k, &WARDEN_G, &|b, l| {
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 5, g.1 + 3);
        for q in l.each('C') { super::crown::bars_on(b, q); }
        for q in l.each('T') { let (x, z) = middle(q); b.k.flame(v(x as f32 + 0.5, b.level(5) as f32 + 2.5, z as f32 + 0.5), 1); b.k.put(x, b.level(5) + 1, z, BRASS); }
    });
}

const HEALING_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 20, 16, 20, 14], rows: &[18, 40, 18], plan: &["WWGWW", "P,,,P", "PWSWP"] }],
    parts: &[('W', Rooms(2, "hall:lobby;reception+surgery+apothecary+bath", "hall:hall;office+guestroom+study", Teeth)), ('G', Gate(3, "one:council", Dome(1.0))), ('P', Rooms(2, "one:ward", "one:ward", Flat)), ('S', Hall(3, "one:surgery", Dome(0.9))), (',', Court(Garden))],
    high: (0, 6, 4),
    way: None,
};
fn healing(k: &mut Work) {
    raise(k, &HEALING_G, &|b, l| { let (x, z) = middle(l.of('S')); b.arms_over((x - 4, z), b.level(1), 5); });
}

const TABLET_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 22, 20, 16], rows: &[18, 30, 34], plan: &["WWGWW", "W,,,W", "LLDLL"] }],
    parts: &[('W', Rooms(3, "hall:lobby;classroom+office+lab", "hall:hall;classroom+study+office", Teeth)), ('G', Gate(4, "one:observatory", Dome(1.0))), ('L', Rooms(3, "one:library", "one:library", Teeth)), ('D', Hall(4, "one:library", Dome(1.0))), (',', Court(Pool))],
    high: (1, 6, 4),
    way: None,
};
fn tablets(k: &mut Work) {
    raise(k, &TABLET_G, &|b, l| { b.orrery(middle(l.of('D')), b.level(4) - 4, 8); let g = l.of('G'); b.clockwork((middle(g).0, b.level(3), g.1), N, 3); });
}

const CARAVAN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 18, 16, 18, 18], rows: &[18, 52, 18], plan: &["TWGWT", "W...W", "TWWWT"] }],
    parts: &[('T', Tower(3, "one:store", "hall:hall;guestroom+bath", Teeth)), ('W', Rooms(2, "hall:hall;stable+store+kitchen+tavern", "hall:hall;guestroom+guestroom+bath", Teeth)), ('G', Gate(3, "one:lounge", Dome(0.9))), ('.', Court(Open))],
    high: (0, 6, 4),
    way: None,
};
fn caravanserai(k: &mut Work) {
    raise(k, &CARAVAN_G, &|b, l| {
        let q = l.of('.');
        for z in q.1..=q.3 { for x in q.0..=q.2 { let r = b.k.r.f32(); b.k.put(x, 0, z, if r < 0.2 { GRAVEL } else { SAND }); } }
        let (x, z) = middle(q);
        // a raised place in the middle for prayers, water under it, and lines for the beasts round about
        for a in -6..=6 { for c in -6..=6 { b.k.put(x + a, 1, z + c, st(SANDSTONE_BRICK, if (a as i32).abs().max((c as i32).abs()) == 6 { shape::SLAB } else { shape::CUBE })); } }
        for (a, c) in [(-5, -5), (5, -5), (-5, 5), (5, 5)] { for h in 2..=6 { b.k.put(x + a, h, z + c, st(SANDSTONE_BRICK, shape::WALL)); } }
        b.k.dome(x as f32 + 0.5, 7, z as f32 + 0.5, 7.2, 5, TILE_TEAL, Some(st(BRASS, shape::THIN)));
        for z in [q.1 + 7, q.3 - 7] { for x in (q.0 + 3..q.2 - 2).step_by(4) { b.k.put(x, 1, z, st(OAK, shape::POST)); b.k.put(x + 1, 1, z, st(OAK, shape::BEAM_X)); if x % 8 < 4 { b.k.put(x, 1, z + 1, HAY); } } }
        super::hearth::balconies(b, q, 1..2);
    });
}

const GRAIN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[24, 24, 24, 24], rows: &[16, 24, 18], plan: &["WWWG", "abcd", "efgw"] }],
    parts: &[('W', Rooms(1, "hall:lobby;offices+store+store", "", Teeth)), ('w', Court(Yard)), ('G', Gate(2, "one:offices", Teeth)), ('a', Hall(2, "one:granary", Dome(1.15))), ('b', Hall(2, "one:granary", Dome(1.15))), ('c', Hall(2, "one:granary", Dome(1.15))), ('d', Hall(2, "one:granary", Dome(1.15))), ('e', Hall(2, "one:granary", Dome(1.15))), ('f', Hall(2, "one:granary", Dome(1.15))), ('g', Hall(2, "one:granary", Dome(1.15)))],
    high: (0, 6, 4),
    way: None,
};
fn granaries(k: &mut Work) {
    raise(k, &GRAIN_G, &|b, l| {
        // (each of them is filled from the top: a stair goes up the back of it, and baskets on a rope)
        for c in ['a', 'c', 'e', 'g'] { let q = l.of(c); b.paternoster((q.0 + 4, q.3 - 4), 2, b.level(2)); }
    });
}

const HAMMAM_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 20, 18], rows: &[16, 24, 26], plan: &["WWGW", "WHHB", "WDDB"] }],
    parts: &[('W', Rooms(2, "hall:lobby;changing+tearoom+lounge", "hall:hall;lounge+guestroom+tearoom", Teeth)), ('G', Gate(3, "one:tearoom", Dome(1.0))), ('H', Hall(2, "one:bathhall", Dome(0.7))), ('D', Hall(3, "one:bathhall", Dome(0.9))), ('B', Rooms(2, "one:boiler", "one:store", Flat))],
    high: (0, 6, 4),
    way: None,
};
fn hammam(k: &mut Work) {
    raise(k, &HAMMAM_G, &|b, l| {
        for c in ['H', 'D'] { let q = l.of(c); let (x, z) = middle(q); let y = b.level(0); for a in -9..=9i32 { for e in -6..=6i32 { if a.abs() + e.abs() < 13 { b.k.put(x + a, y, z + e, WATER); } else if a.abs() + e.abs() == 13 { b.k.put(x + a, y, z + e, TILE_TEAL); } } } }
        let e = l.of('B');
        for h in 0..20 { b.k.ring(middle(e).0 as f32 + 0.5, e.3 as f32 - 6.0, 1.4, 2.6, b.level(2) + 1 + h, SANDSTONE_BRICK); }
        b.k.smoke(middle(e).0, b.level(2) + 22, e.3 - 6);
    });
}

const KILN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[20, 24, 24, 20], rows: &[16, 28, 26], plan: &["WWGW", "K..K", "KYYK"] }],
    parts: &[('W', Rooms(2, "hall:lobby;offices+store+messhall", "hall:hall;office+dorm+store", Teeth)), ('G', Gate(2, "one:offices", Teeth)), ('K', Hall(3, "one:kilnroom", Dome(1.2))), ('Y', Hall(2, "one:pottery", Vault)), ('.', Court(Yard))],
    high: (0, 6, 4),
    way: None,
};
fn kilns(k: &mut Work) {
    raise(k, &KILN_G, &|b, l| {
        for q in l.each('K') { let (x, z) = middle(q); for h in 0..18 { b.k.ring(x as f32 + 0.5, z as f32 + 0.5, 1.4, 2.5, b.level(3) + 6 + h, if h % 6 == 5 { SANDSTONE_GLYPH } else { SANDSTONE_BRICK }); } b.k.smoke(x, b.level(3) + 25, z); }
        // bricks, by the thousand
        for q in l.each('.') { for z in (q.1 + 4..q.3 - 3).step_by(5) { for x in q.0 + 3..q.2 - 3 { for h in 1..=3 { if (x + h) % 7 != 0 { b.k.put(x, h, z, if h == 3 { st(SANDSTONE_BRICK, shape::SLAB) } else { SANDSTONE_BRICK }); } } } } }
        let y = l.of('Y');
        b.line_shaft((y.0 + 4, middle(y).1), b.level(2) - 2, y.2 - y.0 - 8);
    });
}

const RING_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 76, 16], rows: &[16, 74, 16], plan: &["TGT", "WaW", "TWT"] }],
    parts: &[('T', Tower(4, "one:store", "one:lounge", Teeth)), ('W', Rooms(2, "one:stable", "one:lounge", Flat)), ('G', Gate(3, "one:council", Teeth)), ('a', Court(Open))],
    high: (0, 6, 4),
    way: None,
};
fn bull_ring(k: &mut Work) {
    raise(k, &RING_G, &|b, l| {
        let q = l.of('a');
        let (cx, cz) = (middle(q).0 as f32 + 0.5, middle(q).1 as f32 + 0.5);
        // sand, a wall round it, and row over row of seats
        for z in q.1..=q.3 { for x in q.0..=q.2 {
            let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
            if d < 20.0 { b.k.put(x, 0, z, SAND); continue }
            let gate = (x as f32 + 0.5 - cx).abs() < 2.6 || (z as f32 + 0.5 - cz).abs() < 2.6;
            if gate { b.k.put(x, 0, z, SANDSTONE_BRICK); continue }
            let step = ((d - 21.0) / 1.5).floor() as i32;
            if d < 21.0 { for h in 0..=3 { b.k.put(x, h, z, if h == 3 { st(SANDSTONE_GLYPH, shape::SLAB) } else { SANDSTONE_BRICK }); } } else { let h = (step + 2).min(13); for y in 0..=h { b.k.put(x, y, z, if y == h && step % 3 == 2 { BLUE_BRICK } else { SANDSTONE_BRICK }); } }
        } }
        b.k.place("arena", (middle(q).0 - 14, middle(q).1 - 14, middle(q).0 + 14, middle(q).1 + 14), 1);
        for (a, c) in [(-22, -22), (22, -22), (-22, 22), (22, 22)] { b.pole(middle(q).0 + a * 3 / 2, middle(q).1 + c * 3 / 2, 22); }
    });
}

const INSULA_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 14, 12, 14, 14, 10], rows: &[14, 14, 12, 14, 14, 8], plan: &["WWWWWW", "W.W.W.", "WWWWWW", ".W.W.W", "WWWWWW", "      "] }],
    parts: &[('W', Rooms(4, "hall:hall;flat", "hall:hall;flat", Teeth)), ('.', Court(Garden))],
    high: (0, 4, 3),
    way: None,
};
fn insulae(k: &mut Work) {
    raise(k, &INSULA_G, &|b, l| {
        // cloth from roof to roof over every court, against the sun
        for (i, q) in l.each('.').into_iter().enumerate() { let y = b.level(4) + 1; for z in q.1..=q.3 { for x in q.0..=q.2 { if (x + z) % 7 < 4 { let sag = ((x - middle(q).0) as i32).abs().max(((z - middle(q).1) as i32).abs()); b.k.soft(x, y - if sag < 3 { 1 } else { 0 }, z, st([AWNING_OCHRE, AWNING_RED, SAILCLOTH, AWNING_INDIGO][i % 4], shape::CARPET)); } } } }
    });
}

const GARDEN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 24, 18, 24, 14], rows: &[14, 44, 20], plan: &["WWGWW", "W,,,W", "TMHMT"] }],
    parts: &[('W', Rooms(1, "hall:hall;store+kitchen+stable", "", Teeth)), ('G', Gate(2, "one:guardpost", Teeth)), ('M', Rooms(3, "split:living/6,dining/5,kitchen/4,study/4", "hall:hall;bedroom+bath+bedroom+study", Teeth)), ('H', Hall(3, "one:lobby", Dome(1.0))), ('T', Tower(4, "one:library", "hall:hall;bedroom+bath", Dome(1.1))), (',', Court(Garden))],
    high: (1, 5, 4),
    way: None,
};
fn pleasance(k: &mut Work) {
    raise(k, &GARDEN_G, &|b, l| { b.great_lamp(middle(l.of('H')), b.level(3) - 5, 3, 5); let q = l.of(','); let (x, z) = middle(q); for a in q.0 + 2..=q.2 - 2 { if (a - x).abs() > 5 { b.k.put(a, 0, z, WATER); } } });
}
