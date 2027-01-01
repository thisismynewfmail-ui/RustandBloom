//! Grauholt: what it is known by.
//!
//! It was all begun by somebody who did not live to see it, and finished by somebody who did not know what for. Stone, as high as it will stand, and then something
//! leaning against it so that it can be higher. There is a stair in every wall. Whoever has the keys goes round at night and counts doors, and there has been one too many of
//! them since before the keys were made.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::own::kit::v;
use crate::civ::style::*;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::hearth::END, GRAU;
    HIGH_KEEP "the high keep" Mega (146, 150) 9 (3, 4) Grand 7 "one:throne" "", "ruler,guard*20,servant*8,cook*5,soldier*12,priest*2,scribe*3", MEGA_KEEP (0, 1) Crown high_keep;
    GREY_MINSTER "the grey minster" Mega (104, 164) 9 (2, 4) Grand 9 "one:nave" "", "ruler,priest*8,monk*10,minstrel*6,mason*5,gravedigger*2,caretaker*2", CATHEDRAL (0, 1) Crown grey_minster;
    RATHAUS "the rathaus" Civic (92, 78) 6 (1, 4) Grand 7 "one:council" "", "mayor,clerk*10,guard*6,scribe*4,cook*3,caretaker*2", TOWN_HALL (220, 3200) Centre rathaus;
    WACHT "the watch and the hole under it" Civic (82, 80) 5 (0, 4) Grand 5 "one:police" "", "captain,guard*18,warden,scribe*3,medic,groom*2", WATCH_HOUSE (170, 2600) Centre wacht;
    KLOSTER "the black friary" Faith (116, 104) 4 (1, 4) Grand 6 "one:chapel" "", "priest*3,monk*18,scribe*6,cook*2,gardener*2,brewer*2", MONASTERY (240, 3200) Outer kloster;
    SPITAL "hospital of the holy ghost" Civic (98, 92) 4 (0, 3) Grand 6 "one:ward" "", "surgeon*2,medic*6,nurse*12,priest,gravedigger*2,cook*2", HOSPITAL (200, 2600) Middle spital;
    COLLEGIUM "the collegium" Civic (102, 92) 5 (1, 4) Grand 6 "one:lecture" "", "teacher*8,scholar*12,librarian*4,scribe*4,medic*2", ACADEMY (260, 3400) Middle collegium;
    ZEUGHAUS "the zeughaus" Civic (106, 74) 5 (0, 4) Blank 6 "one:armoury" "", "captain*2,soldier*16,smith*3,guard*4,cook*2", BARRACKS (200, 2600) Outer zeughaus;
    CORN_HOUSE "the corn house" Farm (76, 48) 9 (0, 4) Bay 5 "one:granary" "", "porter*8,clerk*3,guard*2", GRANARY (170, 2000) Inner corn_house;
    HAMMERS "the iron hammers" Craft (104, 78) 4 (0, 3) Bay 8 "one:foundry" "", "smelter*8,smith*6,labourer*8,foreman*2", FOUNDRY (180, 2200) Outer iron_hammers;
    STEEP_HOUSES "the steep houses" Home (80, 70) 7 (0, 2) Blank 4 "hall:hall;flat" "", "landlord,caretaker*2", TENEMENT (160, 800) Middle steep_houses;
    BRAUHAUS "the brauhaus" Table (82, 74) 4 (0, 4) Grand 6 "one:tavern" "", "landlord,waiter*12,cook*6,brewer*4,minstrel*4", TAVERN (150, 1900) Inner brauhaus;
    TRADE_HALL "the trade hall" Shop (90, 76) 5 (1, 4) Shop 6 "one:market" "", "seller*14,porter*5,clerk*4,guard*3", MARKET_HALL (180, 2200) Centre trade_hall;
}

const KEEP_G: Grand = Grand {
    sheets: &[
        Sheet { cols: &[18, 24, 16, 24, 16, 24, 18], rows: &[18, 32, 20, 36, 20, 16], plan: &["TWWGWWT", "W.....W", "W..K..W", "WWKKKWW", "W,,K,,W", "TWWWWWT"] },
        Sheet { cols: &[18, 24, 16, 24, 16, 24, 18], rows: &[18, 40, 18, 34, 16, 16], plan: &["TWWGWWT", "W.....W", "WTWHWTW", "W,,K,,W", "W,,K,,W", "TWWWWWT"] },
    ],
    parts: &[
        ('T', Tower(6, "one:guardpost", "hall:hall;office+barracks", Spire(2.9))),
        ('W', Rooms(3, "hall:hall;armoury+store+stable+kitchen+barracks", "hall:hall;barracks+office+guestroom+messhall", Teeth)),
        ('G', Gate(5, "one:guardpost", Teeth)),
        ('K', Tower(9, "one:armoury", "hall:hall;office+bedroom+library+study+gallery", Teeth)),
        ('H', Hall(5, "one:throne", Own)),
        ('.', Court(Parade)),
        (',', Court(Yard)),
    ],
    high: (1, 6, 4),
    way: None,
};
fn high_keep(k: &mut Work) {
    raise(k, &KEEP_G, &|b, l| {
        let g = l.of('G');
        for z in [g.1 + 3, g.3 - 3] { b.portcullis(middle(g).0, 4, 1, 5, z); }
        // four turrets on the keep, and a fire on the highest of them
        for q in l.each('K') {
            let y = b.level(9);
            for (x, z) in [(q.0 + 2, q.1 + 2), (q.2 - 2, q.1 + 2), (q.0 + 2, q.3 - 2), (q.2 - 2, q.3 - 2)] { b.k.drum(x as f32 + 0.5, z as f32 + 0.5, 2.4, y + 1, y + 6, GOTHIC_BRICK); b.k.cone(x as f32 + 0.5, y + 7, z as f32 + 0.5, 3.2, 8, 0.0, ROOF_SLATE, Some(st(IRON, shape::THIN))); }
        }
        let k0 = l.of('K');
        b.searchlight((middle(k0).0, b.level(9) + 2, middle(k0).1));
        b.clockwork((middle(g).0, b.level(4) + 2, g.1), N, 3);
        for s in [-14, 14] { b.pole(middle(g).0 + s, (g.1 - 4).max(1), 15); }
    });
}

const MINSTER_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 12, 30, 12, 18], rows: &[20, 62, 28, 26, 12], plan: &["T N T", "gSNSc", "CCDCC", "aPAPw", "  P  "] }, Sheet { cols: &[18, 12, 30, 12, 18], rows: &[20, 62, 28, 26, 12], plan: &["T N T", "cSNSg", "CCDCC", "wPAPa", "www  "] }],
    parts: &[
        ('T', Tower(9, "one:shrine", "one:study", Spire(3.2))),
        ('N', Hall(6, "one:nave", Gable(1.9))),
        ('S', Hall(2, "one:shrine", Flat)),
        ('D', Tower(8, "one:chapel", "one:study", Spire(2.6))),
        ('C', Hall(5, "one:chapel", Gable(1.8))),
        ('A', Hall(5, "one:temple", Gable(1.9))),
        ('P', Rooms(2, "one:crypt", "one:library", Flat)),
        ('w', Rooms(3, "hall:hall;dining+kitchen+store", "hall:hall;monkcell+study+monkcell", Own)),
        ('c', Court(Cloister)),
        ('g', Court(Graves)),
        ('a', Court(Graves)),
    ],
    high: (2, 7, 4),
    way: None,
};
fn grey_minster(k: &mut Work) {
    raise(k, &MINSTER_G, &|b, l| {
        for q in l.each('T') { b.bells((middle(q).0, middle(q).1), b.level(9) - 2, 1); }
        let n = l.of('N');
        let (cx, y, r) = (middle(n).0, b.level(4), 8);
        for a in -r..=r { for h in -r..=r { let d = (a as f32).hypot(h as f32); if d <= r as f32 + 0.3 { b.k.put(cx + a, y + h, n.1, if d > r as f32 - 0.8 || a == 0 || h == 0 || a.abs() == h.abs() || (d - 4.0).abs() < 0.5 { GOTHIC_TRIM } else { [GLASS_DARK, GLASS_LANCET, GLASS_AMBER][((d as i32) + a.abs()) as usize % 3] }); } } }
        // what leans against it: an arch from every pier of the nave out over the aisle
        for s in l.each('S') {
            let out = if s.0 < n.0 { -1 } else { 1 };
            for z in (s.1 + 5..s.3 - 2).step_by(7) {
                let (x0, x1) = if out < 0 { (n.0 - 1, s.0) } else { (n.2 + 1, s.2) };
                let (top, foot) = (b.level(6) - 2, b.level(2) + 1);
                let len = (x1 - x0).abs();
                for i in 0..=len { let x = x0 + out * i; let y = top - (top - foot) * i / len.max(1) + ((len - i) * i / len.max(1)) / 2; for h in 0..3 { b.k.soft(x, y - h, z, if h == 0 { GOTHIC_TRIM } else { GOTHIC_BRICK }); } }
                for y in b.level(2)..top + 3 { b.k.soft(x1 + out, y, z, GOTHIC_BRICK); }
                b.k.soft(x1 + out, top + 3, z, st(GOTHIC_TRIM, shape::WALL));
                b.k.soft(x1 + out, top + 4, z, st(GOTHIC_TRIM, shape::THIN));
            }
        }
        b.great_lamp(middle(l.of('D')), b.level(4), 6, 14);
    });
}

const RATHAUS_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 14, 20, 14, 18], rows: &[18, 28, 20], plan: &["WWTWW", "W...W", "WHHHW"] }, Sheet { cols: &[18, 14, 20, 14, 18], rows: &[20, 28, 18], plan: &["WHHHT", "W...W", "WWGWW"] }],
    parts: &[('T', Tower(9, "one:lobby", "hall:hall;office+study", Spire(3.0))), ('W', Rooms(4, "hall:lobby;offices+library+cellar+kitchen", "hall:hall;office+study+library+offices", Own)), ('H', Hall(4, "one:council", Gable(1.8))), ('G', Gate(4, "one:offices", Own)), ('.', Court(Cloister))],
    high: (1, 6, 4),
    way: None,
};
fn rathaus(k: &mut Work) {
    raise(k, &RATHAUS_G, &|b, l| {
        let t = l.of('T');
        let (x, y) = (middle(t).0, b.level(7) + 1);
        b.k.dial((x, y, t.1 - 1), N, 4, BLACK_MARBLE, BRASS, CONCRETE_WHITE);
        b.k.hands(v(x as f32 + 0.5, y as f32 + 0.5, t.1 as f32 - 1.4), N, 3, BRASS);
        b.bells(middle(t), b.level(9) - 2, 1);
        b.great_lamp(middle(l.of('H')), b.level(4) - 8, 5, 8);
    });
}

const WACHT_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 16, 14, 16, 14], rows: &[16, 32, 14, 12], plan: &["TWGWT", "B...C", "BWWWC", "yyyCC"] }],
    parts: &[
        ('T', Tower(6, "one:guardpost", "hall:hall;office+interrogation", Spire(2.8))),
        ('W', Rooms(4, "hall:lobby;police+office+interrogation+armoury", "hall:hall;office+study+messhall", Own)),
        ('G', Gate(4, "one:offices", Teeth)),
        ('B', Rooms(3, "one:stable", "hall:hall;barracks+messhall+bath", Own)),
        ('C', Rooms(4, "hall:hall;cells+interrogation", "hall:hall;cells", Teeth)),
        ('.', Court(Yard)),
        ('y', Court(Graves)),
    ],
    high: (1, 5, 4),
    way: None,
};
fn wacht(k: &mut Work) {
    raise(k, &WACHT_G, &|b, l| {
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        for q in l.each('T') { b.searchlight((middle(q).0, b.level(5), q.1 - 2)); }
        for q in l.each('C') { super::crown::bars_on(b, q); }
        // the hole: a shaft in the yard with a grating over it, and a winch
        let (x, z) = middle(l.of('.'));
        for a in -3..=3 { for c in -3..=3 { let q = (a as f32).hypot(c as f32); if q <= 3.3 { b.k.put(x + a, 0, z + c, if q > 2.5 { GOTHIC_BRICK } else { GRATE }); if q > 2.5 { b.k.put(x + a, 1, z + c, st(GOTHIC_BRICK, shape::SLAB)); } } } }
        for a in [-3, 3] { for h in 1..5 { b.k.put(x + a, h, z, st(DARK_OAK, shape::POST)); } }
        b.moves(v(x as f32 + 0.5, 5.5, z as f32 + 0.5), crate::civ::mover::Motion::Spin { axis: 0, rate: 0.05 }, (-3..=3i16).map(|a| ([a, 0, 0], st(DARK_OAK, shape::BEAM_X))).chain([([3, 1, 0], st(IRON, shape::POST)), ([0, -1, 0], CHAIN)]).collect(), true);
    });
}

const KLOSTER_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 26, 20, 26, 16], rows: &[20, 34, 16, 26], plan: &["NNNTW", "W,,,W", "WWWWW", "gg bb"] }, Sheet { cols: &[16, 26, 20, 26, 16], rows: &[26, 20, 34, 16], plan: &["bb gg", "WTNNN", "W,,,W", "WWWWW"] }],
    parts: &[('N', Hall(4, "one:nave", Gable(1.9))), ('T', Tower(7, "one:shrine", "one:study", Spire(3.0))), ('W', Rooms(3, "hall:hall;dining+kitchen+library+brewhouse+apothecary", "hall:hall;monkcell+monkcell+study", Own)), (',', Court(Cloister)), ('g', Court(Graves)), ('b', Court(Beds))],
    high: (1, 5, 4),
    way: None,
};
fn kloster(k: &mut Work) {
    raise(k, &KLOSTER_G, &|b, l| { let t = l.of('T'); b.bells(middle(t), b.level(7) - 2, 1); });
}

const SPITAL_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 18, 18, 18, 18], rows: &[16, 36, 16, 14], plan: &["WWGWW", "P.K.P", "PWWWP", "ggggg"] }],
    parts: &[('W', Rooms(3, "hall:lobby;reception+surgery+apothecary+kitchen", "hall:hall;office+guestroom+lab+study", Own)), ('G', Gate(4, "one:council", Own)), ('P', Rooms(2, "one:ward", "one:ward", Gable(1.6))), ('K', Hall(4, "one:chapel", Gable(2.0))), ('.', Court(Garden)), ('g', Court(Graves))],
    high: (1, 5, 4),
    way: None,
};
fn spital(k: &mut Work) {
    raise(k, &SPITAL_G, &|b, l| { for q in l.each('P') { let (x, z) = middle(q); b.arms_over((x - 2, z), b.level(1) - 1, 3); } });
}

const COLLEGIUM_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 20, 24, 20, 14], rows: &[16, 38, 28], plan: &["WWTWW", "W,,,W", "LLAOW"] }],
    parts: &[('W', Rooms(4, "hall:lobby;classroom+office+lab", "hall:hall;classroom+study+office+dorm", Own)), ('T', Tower(7, "one:lobby", "hall:hall;office+study", Spire(2.9))), ('L', Hall(4, "one:library", Gable(1.7))), ('A', Hall(4, "one:lecture", Dome(0.9))), ('O', Tower(6, "one:observatory", "one:lab", Dome(1.1))), (',', Court(Cloister))],
    high: (1, 5, 4),
    way: None,
};
fn collegium(k: &mut Work) {
    raise(k, &COLLEGIUM_G, &|b, l| {
        b.orrery(middle(l.of('A')), b.level(4) - 4, 9);
        let t = l.of('T');
        b.clockwork((middle(t).0, b.level(6), t.1), N, 3);
    });
}

const ZEUG_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 22, 20, 22, 16], rows: &[18, 30, 18], plan: &["TAGAT", "B...B", "BSSSB"] }],
    parts: &[('T', Tower(6, "one:armoury", "hall:hall;office+barracks", Teeth)), ('A', Rooms(4, "one:armoury", "one:armoury", Own)), ('G', Gate(5, "one:council", Teeth)), ('B', Rooms(4, "hall:hall;messhall+smithy+store+bath", "hall:hall;barracks", Own)), ('S', Rooms(2, "one:stable", "hall:hall;barracks+office", Own)), ('.', Court(Parade))],
    high: (0, 6, 4),
    way: None,
};
fn zeughaus(k: &mut Work) {
    raise(k, &ZEUG_G, &|b, l| {
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 5, g.1 + 3);
        // guns, in two rows, as somebody has left them
        let q = l.of('.');
        for x in (q.0 + 5..q.2 - 4).step_by(7) { for a in 0..4 { b.k.put(x, 2, q.1 + 6 + a, st(IRON, shape::BEAM_Z)); } for a in [-1, 1] { b.k.put(x + a, 1, q.1 + 8, st(DARK_OAK, shape::PANEL + E as u16)); b.k.put(x + a, 2, q.1 + 8, st(DARK_OAK, shape::PANEL + E as u16)); } b.k.put(x, 1, q.1 + 8, DARK_OAK); }
    });
}

const CORN_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 20, 14], rows: &[34], plan: &["SCCS"] }],
    parts: &[('C', Rooms(6, "one:granary", "one:granary", Gable(1.9))), ('S', Tower(8, "one:warehouse", "one:granary", Spire(2.0)))],
    high: (0, 5, 3),
    way: None,
};
fn corn_house(k: &mut Work) {
    raise(k, &CORN_G, &|b, l| {
        let c = l.of('C');
        for x in [c.0 + 8, c.0 + 20, c.0 + 32] { for q in b.faces(0).into_iter().filter(|q| q.dir == N && { let (px, _) = q.at(0, 0); px <= x && x < px + q.len }) { let u = x - q.at(0, 0).0; b.hoist(&q, u, b.level(6) - 1, 2, SAILCLOTH); } }
        b.paternoster((middle(c).0, c.3 - 3), 2, b.level(6));
    });
}

const HAMMER_G: Grand = Grand {
    sheets: &[Sheet { cols: &[18, 34, 30, 14], rows: &[18, 32, 18], plan: &["WWWT", "FHH.", "FWW."] }],
    parts: &[('H', Hall(3, "one:foundry", Gable(1.1))), ('F', Hall(4, "one:smithy", Gable(1.4))), ('W', Rooms(2, "hall:hall;workshop+warehouse+office+messhall", "hall:hall;office+barracks+store", Own)), ('T', Tower(6, "one:boiler", "one:store", Flat)), ('.', Court(Yard))],
    high: (0, 7, 4),
    way: None,
};
fn iron_hammers(k: &mut Work) {
    raise(k, &HAMMER_G, &|b, l| {
        let q = l.of('H');
        b.hammers((q.0 + 6, q.1 + 6), b.level(0) + 1, 7);
        b.hammers((q.0 + 6, q.3 - 6), b.level(0) + 1, 7);
        b.crane(q, b.level(3) - 1, Some(IRON));
        let f = l.of('F');
        for z in [f.1 + 9, f.1 + 22] { b.vat((middle(f).0, z), b.level(0) + 1, 4, RIVETED, LAVA); }
        // chimneys
        for z in [f.1 + 4, f.3 - 4] { for h in b.level(4)..b.level(4) + 22 { b.k.disc(f.0 as f32 + 3.5, z as f32 + 0.5, 2.3 - (h - b.level(4)) as f32 * 0.03, h, if h % 7 == 0 { st(IRON, shape::CUBE) } else { st(BROWN_BRICK, shape::CUBE) }); } b.k.smoke(f.0 + 3, b.level(4) + 23, z); }
    });
}

const STEEP_G: Grand = Grand {
    sheets: &[Sheet { cols: &[12, 14, 12, 14, 12, 8], rows: &[14, 20, 14, 12], plan: &["AWBWA ", "W.W.W ", "BWAWB ", " W W  "] }],
    parts: &[('W', Rooms(5, "hall:hall;flat", "hall:hall;flat", Gable(1.9))), ('A', Rooms(7, "hall:hall;flat", "hall:hall;flat", Gable(2.0))), ('B', Rooms(6, "hall:hall;flat", "hall:hall;flat", Gable(2.0))), ('.', Court(Yard))],
    high: (0, 4, 3),
    way: None,
};
fn steep_houses(k: &mut Work) {
    raise(k, &STEEP_G, &|b, l| {
        // washing from wall to wall, and a light
        for q in l.each('.') { for (i, z) in (q.1 + 4..q.3 - 2).step_by(6).enumerate() { let y = b.level(2 + i as i32 % 3) + 2; for x in q.0..=q.2 { b.k.soft(x, y, z, st(CHAIN, shape::BEAM_X)); if x % 2 == 0 { b.k.soft(x, y - 1, z, st(if x % 4 == 0 { SAILCLOTH } else { CARPET_GREY }, shape::PLATE)); } } } }
    });
}

const BRAU_G: Grand = Grand {
    sheets: &[Sheet { cols: &[16, 18, 16, 14, 12], rows: &[18, 26, 20], plan: &["WWTWW", "H...B", "HHHBB"] }, Sheet { cols: &[16, 18, 16, 14, 12], rows: &[26, 18, 20], plan: &["H...B", "HWTWB", "HHHBB"] }],
    parts: &[('W', Rooms(3, "one:tavern", "hall:hall;guestroom+lounge+guestroom", Own)), ('T', Tower(5, "one:tavern", "hall:hall;guestroom+office", Spire(2.4))), ('H', Hall(3, "one:tavern", Gable(1.7))), ('B', Hall(3, "one:brewhouse", Gable(1.6))), ('.', Court(Grove))],
    high: (0, 6, 4),
    way: None,
};
fn brauhaus(k: &mut Work) {
    raise(k, &BRAU_G, &|b, l| {
        for q in l.each('B') { let (x, z) = middle(q); b.vat((x, z), b.level(0) + 1, 4, COPPER, WATER); }
        for q in l.each('H') { let (x, z) = middle(q); b.great_lamp((x, z), b.level(3) - 6, 4, 6); }
    });
}

const TRADE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 20, 16, 20, 14], rows: &[18, 34, 14], plan: &["AAGAA", "A...A", "TAAAT"] }],
    parts: &[('A', Rooms(4, "one:market", "hall:hall;tailor+arms+books+office", Own)), ('G', Gate(5, "one:council", Gable(2.0))), ('T', Tower(6, "one:strongroom", "hall:hall;office+study", Spire(2.8))), ('.', Court(Stalls))],
    high: (0, 6, 4),
    way: None,
};
fn trade_hall(k: &mut Work) {
    raise(k, &TRADE_G, &|b, l| { let g = l.of('G'); b.clockwork((middle(g).0, b.level(4), g.1), N, 3); });
}
