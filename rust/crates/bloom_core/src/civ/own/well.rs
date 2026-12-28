//! Where they are taken apart, as it is and always was: a shop, a counter with a clean cloth on it, and behind the counter the well.
//!
//! To the street it is one more public building. There is a hall where one hands them over, and a shop where one buys what is left of other people's, and
//! at the back of both a long window; and behind the window the floor stops. The well is eleven metres across and goes down four floors, and round it on every
//! floor there is a gallery. They come down the inside of it on a rail, one behind another. At the bottom is the light.
//!
//! Everything in it hangs together, and nobody has written down how: the ports of the machines (`world::rig::Port`) lie on the tracks (`civ::track`), and
//! whoever runs the place sees that for themselves (`life::mill::floor`). So a machine cannot be moved here without its track, and there is a test that follows
//! somebody all the way through.
//!
//! Whoever works there has been there for years, and has settled in. So every floor has a light of its own, and something on it that one would tell somebody about afterwards: the coats
//! under the ceiling of the first, the wall of faces on the second, the game of cards on the third; and on the lowest the bed in the furnace that has gone out. What is too crooked for
//! blocks is drawn there by hand (`Pen`).
//!
//! Both peoples dug it on the same plan, Meridian six metres wider; and neither knows who drew it. What they found when they dug is in the south wall of the
//! lowest floor. They built round it.

use super::kit::{v, Rect, Work};
use crate::civ::canvas::*;
use crate::civ::face::letters;
use crate::civ::mover::{Motion, Mover};
use crate::civ::track::{How, Track, BELT, RAIL};
use crate::color::Rgb;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::goods::{hx, LR};
use crate::world::props::{self, p, DEFS, M};
use crate::world::rigs::shapes::{Skin, IVORY, RUB};
use glam::Vec3;

/// The floors, from the street down: where one's feet are.
pub const FEET: [i32; 5] = [1, -7, -15, -23, -31];
/// And upstairs, over the front.
const UP: i32 = 8;
/// The line on the first floor down, and on the two under it: how far from the front.
const LINE: [f32; 4] = [0.0, 6.5625, 8.0, 8.0];
/// How much higher the rail runs where they are let down into things, metres.
const HIGH: f32 = 50.0 / 32.0;

/// Where everything is. There are two of them, by how wide the lot is.
#[derive(Clone, Copy)]
struct Plan {
    w: i32,
    d: i32,
    /// the well: its first and last cell, across and deep; and how far from its middle the two rings of rail run in it
    wx: (i32, i32),
    wz: (i32, i32),
    ring: f32,
    inner: f32,
    /// how far back the rail goes along the edge of it
    back: f32,
    /// along the first floor down: hanger, valet, wash, assayer; and where the rail turns the corner, floor by floor
    one: [f32; 4],
    turn: [f32; 4],
    /// the pickers
    pick: f32,
    /// the second: crown, two that hold them, the choir and the library; and where the rail comes back
    two: [f32; 5],
    home: f32,
    /// the one who winds, and which way it looks
    wind: (f32, f32, f32),
    /// how far back the stitcher stands
    stitch: f32,
    /// the third: jaw, hammer, box; the teeth and the drum behind one another; the belt along the back
    three: [f32; 3],
    teeth: (f32, f32),
    drum: f32,
    south: f32,
    stack: f32,
    /// the chain that goes up through all of it
    throat: (f32, f32),
    /// the bath, and what is in the wall
    bath: (f32, f32),
    sump: (f32, f32),
    /// the rail in the shop: from, to, and how far back it goes
    shop: (f32, f32, f32),
    /// the wall between the hall and the shop
    split: i32,
    /// the cold room, at the foot of the stairs: how far east its rail goes, and where it comes back along the well; how far north; its two rows; and how near to the stairs it turns round
    cold: [f32; 6],
}
/// Where the pickers stand, from the side: the mouths they have at their backs open just before the wall.
const PICK: f32 = 2.9;
const WIDE: Plan = Plan {
    w: 33, d: 37, wx: (11, 21), wz: (20, 30), ring: 4.5, inner: 2.7, back: 17.5,
    one: [7.5, 12.3, 16.9, 23.2], turn: [0.0, 28.0, 27.8, 28.0], pick: 13.5,
    two: [10.4, 14.1, 18.0, 23.0, 23.4], home: 4.0, wind: (6.8, 8.0 - 46.0 / 32.0, 2.0), stitch: 14.0,
    three: [9.5, 16.5, 23.6], teeth: (5.5, 16.0), drum: 30.275, south: 33.4, stack: 24.0,
    throat: (30.3, 15.4), bath: (28.6, 27.75), sump: (8.6, 34.4), shop: (18.2, 27.4, 16.2), split: 16,
    cold: [28.9, 25.0, 20.4, 32.5, 34.1, 5.6],
};
const NARROW: Plan = Plan {
    w: 27, d: 33, wx: (9, 17), wz: (18, 26), ring: 3.5, inner: 1.9, back: 15.5,
    one: [5.1, 8.6, 12.1, 17.6], turn: [0.0, 22.4, 22.2, 22.6], pick: 13.6,
    two: [6.7, 10.1, 13.9, 18.6, 17.0], home: 3.2, wind: (3.2 + 46.0 / 32.0, 12.75, 3.0), stitch: 12.9,
    three: [5.6, 11.2, 17.6], teeth: (5.9, 15.3), drum: 27.775, south: 30.9, stack: 21.6,
    throat: (24.3, 15.4), bath: (23.7, 26.6), sump: (8.2, 30.4), shop: (14.8, 21.4, 16.2), split: 12,
    cold: [23.0, 20.2, 18.4, 28.6, 30.1, 5.4],
};
fn plan(k: &Work) -> Plan {
    if k.w >= WIDE.w { WIDE } else { NARROW }
}
impl Plan {
    fn mid(&self) -> (f32, f32) {
        ((self.wx.0 + self.wx.1 + 1) as f32 * 0.5, (self.wz.0 + self.wz.1 + 1) as f32 * 0.5)
    }
}
fn feet(l: usize) -> f32 {
    FEET[l] as f32
}
/// The surface of a belt on that floor, and the rail over it.
fn belt(l: usize) -> f32 {
    feet(l) + BELT
}
fn rail(l: usize) -> f32 {
    feet(l) + RAIL + if l == 3 { HIGH } else { 0.0 }
}

/// What it is all built of, for one purse or another; and by whoever happened to build this one.
struct Stuff {
    rock: Id,
    wall: [Id; 5],
    floor: [Id; 5],
    /// what is over one's head on every floor under the street
    over: [Id; 5],
    /// the edge of a floor; what stands up between two of them, and what lies across. All of it is black, and none of it is there to be looked at
    rib: Id,
    pier: Id,
    beam: Id,
    face: Id,
    trim: Id,
    pale: Id,
    /// what is spanned round a hole
    fence: Id,
    /// a number that is another one in every town, and what has happened in this one
    dice: i32,
    tale: Tale,
}
/// There are five things that might have happened in a yard: that they kept the faces, that there was a party, that somebody sits before the fifth oven, that they write up how many it were, and that
/// one of them has moved in with their washing. Every yard has three of the five, and they are not always in the same place.
#[derive(Clone, Copy)]
struct Tale {
    faces: bool,
    party: bool,
    five: bool,
    board: bool,
    line: bool,
    dice: i32,
}
impl Tale {
    fn of(dice: i32) -> Tale {
        let v = [0b01101, 0b11001, 0b10110, 0b11010, 0b10101, 0b11100, 0b01011, 0b01110, 0b00111, 0b10011][(dice % 10) as usize];
        let on = |n: u8| v >> n & 1 == 1;
        Tale { faces: on(0), party: on(1), five: on(2), board: on(3), line: on(4), dice }
    }
    /// At the one end or at the other.
    fn side(&self, n: i32) -> usize {
        (self.dice / 10 >> n & 1) as usize
    }
}
fn stuff(k: &mut Work) -> Stuff {
    let (t, kuro) = (k.o.tier, k.o.culture == 3);
    let dice = k.r.below(840) as i32;
    let of = |v: &[Id], n: i32| v[(dice / n) as usize % v.len()];
    // (the one sort of people build downwards in brick, as long as there is any; and the other in concrete with black tiles to it, right down to the fire)
    Stuff {
        rock: if kuro { CONCRETE_DARK } else { SOOT_BRICK },
        wall: if kuro { [CLAD_BLACK, CLAD_WHITE, BOARD_CONCRETE, CONCRETE_DARK, BOARD_CONCRETE] } else { [if t >= 3 { BRICK_LONG } else { SOOT_BRICK }, WASH_TILE, SOOT_BRICK, SOOT_BRICK, SOOT_BRICK] },
        floor: if kuro { [CONCRETE_DARK, TILE_SLATE, CONCRETE_DARK, STEEL_DARK, CONCRETE_DARK] } else { [CONCRETE_DARK, TILE_WHITE, RIVETED, RIVETED, CLINKER] },
        over: [CONCRETE_DARK, CAST_BLACK, CAST_BLACK, if kuro { CONCRETE_DARK } else { SOOT_BRICK }, if kuro { CONCRETE_DARK } else { CAST_BLACK }],
        rib: if t == 0 { CAST_IRON } else { CAST_BLACK },
        pier: if kuro { CLAD_BLACK } else { of(&[CABLE_LOOM, CAST_BLACK], 4) },
        beam: if t == 0 { CAST_IRON } else if kuro { STEEL_DARK } else { RIVETED },
        face: if kuro { of(&[CLAD_BLACK, CONCRETE_PANEL, CLAD_BLACK], 2) } else { [[CRACKED_BRICK, SOOT_BRICK], [CONCRETE_PANEL, DARK_BRICK], [BRICK_LONG, RED_BRICK], [BRICK_BANDED, BRICK_LONG], [BRICK_IVORY, BRICK_BANDED]][t.min(4) as usize][(dice / 5 % 2) as usize] },
        trim: if kuro { of(&[NEON_BAR_CYAN, NEON_BAR_AMBER, STEEL_DARK], 8) } else { [RUST_PLATE, CONCRETE_DARK, of(&[STEEL_DARK, CONCRETE_WHITE], 9), of(&[CORTEN, STEEL_DARK], 9), BRASS][t.min(4) as usize] },
        pale: if kuro { CLAD_WHITE } else { of(&[WASH_TILE, TILE_WHITE], 11) },
        fence: CHAIN_LINK,
        dice,
        tale: Tale::of(dice),
    }
}

/// All of it. Says where the board over the roofs goes.
pub fn draw(k: &mut Work) -> (i32, i32) {
    let q = plan(k);
    let m = stuff(k);
    k.sheet(58, 35);
    machines(k, &q);
    dig(k, &q, &m);
    let tracks = tracks(&q);
    clear(k, &tracks);
    galleries(k, &q, &m);
    pulpits(k, &q, &m);
    stairs(k, &q, &m);
    front(k, &q, &m);
    hall(k, &q, &m);
    paving(k, &q, &m);
    dress(k, &q, &m);
    street(k, &q, &m);
    intake(k, &q, &m);
    shop(k, &q, &m);
    receiving(k, &q, &m);
    breaking(k, &q, &m);
    fire(k, &q, &m);
    offices(k, &q, &m);
    court(k, &q, &m);
    let ways = Ways::of(k, &tracks);
    cord(k, &q, &m, &ways);
    shaft(k, &q, &m, &ways);
    stores(k, &q, &m, &ways);
    roofs(k, &q, &m);
    overhead(k, &q, &m);
    clear(k, &tracks);
    underfoot(k, &tracks);
    let (c, t) = (k.o.culture, k.o.tier);
    // (where the points lie they are the rail)
    let points = [glam::Vec3::new(q.mid().0 + q.inner, rail(1), q.back)];
    for (i, r) in tracks.iter().enumerate() {
        let v = r.drawn(&k.c, c, t, 11 + i as u32, &points);
        k.c.movers.extend(v);
    }
    k.c.tracks = tracks;
    k.storeys = 2;
    k.entry(q.one[0] as i32, 0);
    (16, 3)
}

// ---------------------------------------------------------------- what stands in it

/// First of all whatever has a place for a head, and then the machines, in the order one comes to them: they are known by their numbers.
fn machines(k: &mut Work, q: &Plan) {
    let (cx, cz) = q.mid();
    let shop = q.split as f32;
    // ---- in the shop: a rack along the wall, and somebody in the till; and one in a bell by the door
    let side = k.w as f32 - 1.0;
    for i in 0..3 {
        k.prop(p::HEAD_SHELF, side - 0.35, 1.0, 4.4 + 2.15 * i as f32, 3.0);
    }
    k.prop(p::HEAD_TILL, shop + 2.4, 1.0, 9.0, 0.0);
    k.prop(p::HEAD_BELL, shop + 1.8, 1.0, 4.2, 0.0);
    k.prop(p::HEAD_CRADLE, q.split as f32 - 1.0, 1.0, 10.9, 3.0);
    k.prop(p::CHOIR, q.two[3], feet(2), LINE[2] + 78.0 / 32.0, 0.0);
    k.prop(p::HEAD_HEAP, q.teeth.0 + 4.3, feet(3), q.teeth.1 - 0.2, 1.0);
    // ---- the hall, and the floor under it
    k.prop(p::WEIGH_CRADLE, q.one[0], feet(0), 8.5, 0.0);
    // (the marks they wait on, the first of them right before the scales: the others go off to the side, and face the same way)
    let toward = if q.w > 30 { -1.15 } else { 1.15 };
    for i in 0..if q.w > 30 { 5 } else { 4 } {
        k.prop(p::WAIT_MARK, q.one[0] + toward * i as f32, feet(0), if i == 0 { 5.75 } else { 4.9 }, 2.0);
    }
    k.prop(p::HATCH, 1.62, feet(0), 8.2, 1.0);
    k.prop(p::HANGER, q.one[0], feet(1), 8.5, 0.0);
    k.prop(p::VALET, q.one[1], feet(1), LINE[1] + 1.5, 0.0);
    k.prop(p::HOSE_CAGE, q.one[2], feet(1), LINE[1], 0.0);
    k.prop(p::ASSAYER, q.one[3], feet(1), LINE[1], 0.0);
    k.prop(p::PICKER, PICK, feet(1), q.pick, 1.0);
    // ---- to pieces: on this side of the line, and on that
    k.prop(p::SPREAD, q.two[2], feet(2), LINE[2] + 42.0 / 32.0, 0.0);
    k.prop(p::SPREAD, q.two[1], feet(2), LINE[2] - 42.0 / 32.0, 2.0);
    k.prop(p::CROWN_LIFT, q.two[0], feet(2), LINE[2] + 44.0 / 32.0, 0.0);
    k.prop(p::WINDER, q.wind.0, feet(2), q.wind.1, q.wind.2);
    k.prop(p::LIBRARY, q.two[4], feet(2), LINE[2] - 54.0 / 32.0, 2.0);
    k.prop(p::STITCHER, cx, feet(2), q.stitch, 2.0);
    // ---- down
    k.prop(p::BOX_PRESS, q.three[2], feet(3), LINE[3], 0.0);
    k.prop(p::HAMMER, q.three[1], feet(3), LINE[3] + 62.0 / 32.0, 0.0);
    k.prop(p::JAW, q.three[0], feet(3), LINE[3], 0.0);
    k.prop(p::TEETH, q.teeth.0, feet(3), q.teeth.1, 2.0);
    k.prop(p::MAGNET, q.teeth.0 + 70.0 / 32.0, feet(3) - 0.25, q.teeth.1, 2.0);
    k.prop(p::SEPARATOR, q.teeth.0, feet(3), q.drum, 1.0);
    k.prop(p::STACKER, q.turn[3] - 78.0 / 32.0, feet(3), q.stack, 1.0);
    // ---- the fire
    k.prop(p::CRUCIBLE, cx, feet(4), cz, 0.0);
    k.prop(p::LADLE, cx + 3.75, feet(4), cz - 3.0, 0.0);
    k.prop(p::CASTER, cx + 7.5, feet(4), cz - 3.0 + 60.0 / 32.0, 0.0);
    k.prop(p::QUENCH, q.bath.0, feet(4), q.bath.1, 3.0);
    k.prop(p::SUMP, q.sump.0, feet(4), q.sump.1, 0.0);
    // ---- and up through all of it
    for l in 0..5 {
        k.prop(p::THROAT, q.throat.0, feet(l), q.throat.1, 3.0);
    }
    k.prop(p::RAIL_FORK, cx + q.inner, rail(1) - 12.0 / 32.0, q.back, 2.0);
    k.prop(p::CONSOLE, q.split as f32 + 0.5, UP as f32, 11.4, 2.0);
    // one of those on every gallery, where somebody might get to it in time
    for (l, x, z) in [(1usize, q.one[1] + 2.4, 3.4), (2, q.two[0] + 2.0, 12.7), (3, q.three[1] - 2.9, 13.0), (4, cx - 4.2, cz - 3.6)] {
        k.prop(p::STOP_POST, x, feet(l), z, 0.0);
    }
}

/// Everything that carries anything: the rail first, from the hanger to the wall at the end of it.
fn tracks(q: &Plan) -> Vec<Track> {
    let (cx, cz) = q.mid();
    let (w0, w1) = (q.wz.0 as f32, q.wz.1 as f32 + 1.0);
    let (r, i, b) = (q.ring, q.inner, q.back);
    let mut v = vec![];
    // ---- once round every floor, and down the inside of the well to the next, along three sides of it
    let mut main: Vec<[f32; 3]> = vec![[q.one[0] - 1.3, rail(1), LINE[1]], [q.turn[1], rail(1), LINE[1]], [q.turn[1], rail(1), b]];
    for l in 1..3usize {
        let (from, to) = (rail(l), rail(l + 1));
        let (a, side) = (cz + r - (w0 - 1.0), 2.0 * r);
        let all = 2.0 * a + side;
        main.push([cx - r, from, b]);
        main.push([cx - r, from, w0 - 1.0]);
        main.push([cx - r, from + (to - from) * a / all, cz + r]);
        main.push([cx + r, from + (to - from) * (a + side) / all, cz + r]);
        main.push([cx + r, to, w0 - 1.0]);
        main.push([cx + r, to, b]);
        main.push([q.turn[l + 1], to, b]);
        main.push([q.turn[l + 1], to, LINE[l + 1]]);
        if l == 1 {
            main.push([q.home, to, LINE[2]]);
            main.push([q.home, to, b]);
        }
    }
    main.push([1.1, rail(3), LINE[3]]);
    v.push(Track::through(How::Rail, &main, 1.5, 0.5, false));
    // ---- whoever is worth it goes up again, on the inside of that; and round, through the shop
    let up = (cz + i - w0) * 2.0 + 2.0 * i;
    let (y0, y1) = (rail(1), rail(0));
    let y = |far: f32| y0 + (y1 - y0) * far / up;
    v.push(Track::through(How::Rail, &[[cx + i + 35.0 / 32.0, y0, b], [cx + i, y0, b], [cx + i, y0, w0], [cx + i, y(cz + i - w0), cz + i], [cx - i, y(cz + i - w0 + 2.0 * i), cz + i], [cx - i, y1, w0], [cx - i, y1, q.shop.2], [q.shop.0 + 1.9, y1, q.shop.2]], 1.2, 0.45, false));
    let low = feet(0) + 3.3;
    v.push(Track::through(How::Rail, &[[q.shop.0, y1, q.shop.2], [q.shop.1, y1, q.shop.2], [q.shop.1, low, 10.0], [q.shop.0, low, 10.0]], 1.4, 0.26, true));
    // ---- whoever has hung there for a week without anybody having wanted them goes along behind the window of the hall, and is let go of over the shaft
    let away = q.shop.2 - 1.4;
    v.push(Track::through(How::Rail, &[[q.shop.0, y1 - 0.32, away - 1.0], [q.shop.0, y1, away], [2.6, y1, away]], 0.7, 0.45, false));
    // ---- what is thrown down there: straight into the arms of the hanger
    v.push(Track::through(How::Chute, &[[2.6, 2.4, away], [2.65, 0.9, away - 0.1], [3.2, -0.55, 13.3], [q.one[0] - 0.9, -0.6, 9.8], [q.one[0], feet(1) + 196.0 / 32.0, 8.5]], 0.6, 3.2, false));
    // ---- and out of the mouth in the wall, onto the belt under it
    v.push(Track::through(How::Chute, &[[1.5, 1.9, 8.2], [1.6, -1.2, 8.2], [PICK, belt(1) + 0.35, 8.35]], 0.5, 3.4, false));
    // ---- heads and whatever is only a piece: along to the pickers, and from their three mouths down the wall
    let px = PICK - 46.0 / 32.0;
    let mouth = |x: f32| q.pick + x / 32.0;
    v.push(Track::through(How::Belt, &[[q.one[0] + 1.35, belt(1), LINE[1]], [PICK, belt(1), LINE[1]], [PICK, belt(1), q.pick - 104.0 / 32.0]], 0.7, 14.0 / 32.0, false));
    v.push(Track::through(How::Chute, &[[px, feet(1) + 1.06, mouth(-48.0)], [px, feet(1) - 3.4, mouth(-48.0)], [1.75, belt(2) + 0.3, LINE[2] + 0.1]], 0.6, 3.4, false));
    v.push(Track::through(How::Chute, &[[px, feet(1) + 1.06, mouth(8.0)], [px, feet(1) - 5.0, mouth(8.0)], [1.75, belt(2) + 0.2, LINE[2] + 0.2]], 0.6, 3.4, false));
    v.push(Track::through(How::Chute, &[[px, feet(1) + 1.06, mouth(64.0)], [px, feet(3) + 4.6, mouth(64.0)], [1.7, feet(3) + 4.1, (mouth(64.0) - 0.1).min(q.teeth.1 - 0.6)]], 0.4, 3.8, false));
    // ---- under the feet of those who wait: it goes the other way, past the stores, and what those do not want goes on down
    let (e2, e3) = (q.turn[2], q.turn[3]);
    let end = w0 - 1.4;
    v.push(Track::through(How::Belt, &[[1.45, belt(2), LINE[2]], [e2, belt(2), LINE[2]], [e2, belt(2), end]], 0.7, 14.0 / 32.0, false));
    if q.wind.2 == 3.0 {
        // (and what is taken out of them round the corner comes along from there)
        v.push(Track::through(How::Belt, &[[q.home, belt(2), q.wind.1 + 2.0], [q.home, belt(2), LINE[2]]], 0.4, 14.0 / 32.0, false));
    }
    let table = q.stitch + 40.0 / 32.0;
    v.push(Track::through(How::Belt, &[[e2, belt(2), table], [cx + 66.0 / 32.0, belt(2), table]], 0.5, 14.0 / 32.0, false));
    v.push(Track::through(How::Chute, &[[e2, belt(2), end], [e2, feet(2) - 1.6, end + 0.8], [e3, belt(3) + 0.3, end + 2.0]], 0.5, 3.2, false));
    // ---- cubes, all along the east side and the south, and over the edge
    v.push(Track::through(How::Belt, &[[q.three[2] + 98.0 / 32.0, belt(3), LINE[3]], [e3, belt(3), LINE[3]], [e3, belt(3), q.south], [cx, belt(3), q.south]], 0.7, 14.0 / 32.0, false));
    v.push(Track::through(How::Belt, &[[cx, belt(3), q.south], [cx, belt(3), w1 + 0.9]], 0.4, 14.0 / 32.0, false));
    // (what lets them down there opens a hand's breadth over the lip, and not in it)
    let pot = feet(4) + 196.0 / 32.0;
    v.push(Track::through(How::Chute, &[[cx, belt(3), w1 + 0.9], [cx, belt(3) - 0.5, w1 - 0.2], [cx, pot, cz]], 0.4, 3.0, false));
    // ---- slabs, along the edge of the well, and over to the cubes: on this side of it the ladle runs, and nothing can be let down through that
    let hx = q.three[1] + 78.0 / 32.0;
    let hz = LINE[3] + 62.0 / 32.0;
    v.push(Track::through(How::Belt, &[[hx, belt(3), hz], [hx, belt(3), w0 - 1.5], [e3, belt(3), w0 - 1.5]], 0.5, 14.0 / 32.0, false));
    // ---- out of the jaw, round behind it, and up over the rim of the teeth
    let (tx, tz) = q.teeth;
    let rim = feet(3) + 3.85;
    v.push(Track::through(How::Belt, &[[q.three[0], belt(3) - 0.1, LINE[3] - 73.0 / 32.0], [1.9, belt(3), LINE[3] - 73.0 / 32.0], [1.9, belt(3), LINE[3] - 0.6], [1.9, rim, tz], [tx, rim + 0.1, tz]], 0.7, 14.0 / 32.0, false));
    // (and another heap falls on the heap)
    v.push(Track::through(How::Chute, &[[tx + 4.375, feet(2) - 1.2, tz], [tx + 4.375, feet(3) + 1.7, tz]], 0.3, 4.4, false));
    // ---- gravel, up again to the drum; and from there metal and wire to the pot, and the rest to whatever will have it
    v.push(Track::through(How::Chute, &[[tx, feet(3) + 0.75, q.drum + 100.0 / 32.0], [tx, feet(3) - 2.0, q.drum + 100.0 / 32.0], [q.sump.0, feet(4) + 1.35, q.sump.1 - 54.0 / 32.0]], 0.6, 2.8, false));
    v.push(Track::through(How::Belt, &[[tx, belt(3) - 0.1, tz + 68.0 / 32.0], [tx, belt(3), tz + 3.2], [tx, feet(3) + 3.0, q.drum - 3.0]], 0.6, 14.0 / 32.0, false));
    v.push(Track::through(How::Belt, &[[tx - 1.9, belt(3), q.south + 0.24], [cx, belt(3), q.south + 0.24]], 0.4, 14.0 / 32.0, false));
    // ---- faces, out of the wheel into the bath, and out of the bath to the chain that goes up
    let (kx, kz) = (cx + 7.5, cz - 3.0 + 156.0 / 32.0);
    let (bx, bz) = q.bath;
    v.push(Track::through(How::Belt, &[[kx, belt(4), kz + 0.05], [kx, belt(4), bz + 72.0 / 32.0], [bx, belt(4), bz + 72.0 / 32.0]], 0.6, 14.0 / 32.0, false));
    let (ax, az) = (q.throat.0 - 14.0 / 32.0, q.throat.1);
    let by = bx.max(kx + 3.55);
    v.push(Track::through(How::Belt, &[[bx, belt(4), bz - 72.0 / 32.0], [by, belt(4), bz - 72.0 / 32.0 - 0.7], [by, belt(4), az + 1.5], [ax, belt(4), az + 0.3]], 0.6, 14.0 / 32.0, false));
    v.push(Track::through(How::Lift, &[[ax, feet(4) + 0.75, az], [ax, feet(0) + 7.4, az]], 0.1, 20.0 / 32.0, false));
    // ---- and whatever somebody upstairs has sent for goes over to that chain, off the belt from the stores and off the one the cubes are on
    v.push(Track::through(How::Belt, &[[e2, belt(2), az], [ax - 0.15, belt(2), az]], 0.3, 14.0 / 32.0, false));
    // (behind the stacker, and not before it: what that has taken down has to be able to get there)
    let past = q.stack + 1.6;
    v.push(Track::through(How::Belt, &[[e3, belt(3), past], [ax - 0.15, belt(3), past], [ax - 0.15, belt(3), az + 0.3]], 0.5, 14.0 / 32.0, false));
    // ---- and the cold room. There are always more of them than there are hands, so they wait: round and round, in two rows, through the hall at the foot of the stairs. Whoever comes down those
    // stairs stands before them. (What is put down there on the floor has to be lower than their feet: that is a good metre.)
    let [east, west, north, near, wall, stairs] = q.cold;
    let y = rail(1);
    v.push(Track::through(How::Rail, &[[east, y, north], [east, y, wall], [stairs, y, wall], [stairs, y, near], [west, y, near], [west, y, north]], 1.3, 0.3, true));
    v.push(Track::through(How::Rail, &[[q.turn[1], y, b - 1.9], [q.turn[1] + 0.1, y, b + 0.7], [east, y, north + 0.6], [east, y, north + 1.6]], 1.2, 0.5, false));
    v.push(Track::through(How::Rail, &[[west, y, north + 1.6], [west, y, north + 0.4], [west - 0.6, y, b + 1.0], [west - 1.5, y, b], [west - 2.4, y, b]], 1.0, 0.5, false));
    v
}

// ---------------------------------------------------------------- what is too crooked for blocks

/// As a thing is, with no paint on it.
const BARE: Rgb = Rgb(255, 255, 255);
/// Steam that has been dyed until it is as good as black: through that one still sees what it lies on, only darker. So it is wherever people walk, wherever it is wet, and wherever something has burned.
const GRIME: Rgb = Rgb(5, 4, 3);
/// A place, in the building's own metres.
type At = [f32; 3];

/// A pencil, for whatever is too crooked to be built of blocks: hoses, chains, ribs, figures on a wall. It takes places in metres and draws round one of them. (The light
/// that falls there falls on all of it. So that place had better be in the open, and the rest not too far from it.)
struct Pen<'a> {
    m: &'a mut M,
    o: Vec3,
    s: Skin,
}
/// Which way is right and which way is up for whoever stands before something that looks N, E, S or W; or before something on the floor, coming from the street (4) or going back there (5).
fn upright(look: usize) -> (Vec3, Vec3) {
    match look { 4 => (Vec3::NEG_X, Vec3::Z), 5 => (Vec3::X, Vec3::NEG_Z), d => (Vec3::new(-DIR[d].0 as f32, 0.0, -DIR[d].1 as f32).cross(Vec3::Y), Vec3::Y) }
}
/// Draw something round a place. It stays there, or goes as it is told to.
fn draws(k: &mut Work, o: At, how: Motion, f: impl FnOnce(&mut Pen)) {
    let seed = k.r.next_u64() as u32;
    let more = props::drawn(k.o.culture, k.o.tier, seed, |m, s| f(&mut Pen { m, o: o.into(), s: Skin::of(s) }));
    k.c.movers.push(Mover { at: o, motion: how, b: vec![], props: vec![], works: false, more });
}
/// What a light is put into. The light itself is always a block (and whoever likes can put it out); this is the iron round it. (One that is dead has no light in it at all, or somebody would go round
/// in the evening and put it on.)
#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    /// a tube under a bent sheet of tin, so many metres long from there, on two chains
    Tube(f32),
    /// something small and weak in a cage, on an arm that comes from there
    Bulb(At),
    /// a lantern with amber panes, hung on something so high over it
    Lantern(f32),
    /// under a shade that somebody has brought from home; the ceiling is so high over it
    Shade(f32),
    /// a large one under a pan of enamel, on a chain from so high up
    Pan(f32),
}
/// All that burn on one floor, set down and dressed at once: where each of them is, by its cell; what it is; and whether it is on.
fn lamps(k: &mut Work, of: &[((i32, i32, i32), Lamp, bool)]) {
    let kuro = k.o.culture == 3;
    for ((x, y, z), what, _) in of.iter().filter(|l| l.2) {
        match what {
            Lamp::Tube(long) => for i in 0..*long as i32 { k.put(x + i, *y, *z, st(NEON_BAR_WHITE, shape::BEAM_X)) },
            Lamp::Bulb(_) | Lamp::Shade(_) => k.put(*x, *y, *z, CANDLE),
            // (theirs burn white)
            Lamp::Lantern(_) => k.put(*x, *y, *z, if kuro { st(NEON_BAR_WHITE, shape::THIN) } else { LANTERN }),
            Lamp::Pan(_) => k.put(*x, *y, *z, st(LAMP_STREET, shape::THIN)),
        }
    }
    let Some(((x, y, z), ..)) = of.iter().find(|l| l.2).or(of.first()) else { return };
    let o = [*x as f32 + 0.5, *y as f32 + 0.3, *z as f32 + 0.5];
    draws(k, o, Motion::Still, |s| {
        for ((x, y, z), what, on) in of {
            let on = *on;
            let [x, y, z] = [*x as f32 + 0.5, *y as f32, *z as f32 + 0.5];
            match *what {
                Lamp::Tube(long) => {
                    let (a, b) = (x - 0.56, x - 0.44 + long);
                    let tin = if kuro { ("cladding_black", BARE) } else { ("tin", hx(0x9A9A90)) };
                    for e in LR { s.sheet([[a, y + 0.98, z], [a, y + 0.7, z + e * 0.5], [b, y + 0.7, z + e * 0.5], [b, y + 0.98, z]], tin.0, tin.1) }
                    for e in [a + 0.2, b - 0.2] { s.bar([e, y + 0.94, z], [e, y + 1.6, z], 0.03, "steel_dark", BARE) }
                    for e in [a, b] { s.slab([e - 0.03, y + 0.2, z - 0.3], [e + 0.03, y + 0.86, z + 0.3], "steel_dark", BARE) }
                    if !on { for e in LR { s.horn(&[[a, y + 0.5, z + e * 0.12], [b, y + 0.5, z + e * 0.12]], &[0.05], 6, "ceramic", hx(0x6A6A62)) } }
                }
                Lamp::Bulb(from) => {
                    if kuro {
                        // (a black box with a slit in it, to the metre where it has to be)
                        for e in LR { s.slab([x + e * 0.12 - 0.035, y - 0.04, z - 0.15], [x + e * 0.12 + 0.035, y + 0.7, z + 0.15], "cladding_black", BARE) }
                        s.slab([x - 0.155, y + 0.66, z - 0.15], [x + 0.155, y + 0.74, z + 0.15], "cladding_black", BARE);
                        s.bar([x, y + 0.7, z], from, 0.05, "cladding_black", BARE);
                    } else {
                        for i in 0..5 {
                            let (sn, cs) = (i as f32 / 5.0 * std::f32::consts::TAU).sin_cos();
                            s.horn(&[[x, y + 0.76, z], [x + sn * 0.15, y + 0.62, z + cs * 0.15], [x + sn * 0.17, y + 0.2, z + cs * 0.17], [x + sn * 0.08, y - 0.06, z + cs * 0.08]], &[0.012], 4, "steel_dark", BARE);
                        }
                        s.horn(&[[x, y - 0.01, z], [x, y + 0.1, z], [x, y + 0.5, z], [x, y + 0.64, z]], &[0.07, 0.105, 0.105, 0.05], 7, "lamp_warm", if on { hx(0xFFDCA8) } else { hx(0x4A4238) });
                        let c = s.at([x, y + 0.7, z]);
                        s.m.lathe(c, [0.0, 1.0, 0.0], &[[8.6, -1.6], [8.8, -0.8], [3.2, 2.6], [1.8, 5.0], [0.0, 5.2]], 9, "cast_black", BARE);
                        s.gut(&[[x, y + 0.84, z], [x, y + 1.02, z], [(x + from[0]) * 0.5, y + 1.12, (z + from[2]) * 0.5], from], 0.03, "cast_black", BARE);
                    }
                }
                Lamp::Lantern(up) => {
                    let c = s.at([x, y, z]);
                    s.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, 1.0], [8.0, 1.2], [8.4, 3.0], [7.4, 3.2]], 8, "cast_black", BARE);
                    s.m.lathe(c, [0.0, 1.0, 0.0], &[[7.6, 20.0], [10.6, 19.6], [10.4, 20.8], [4.0, 26.0], [2.2, 28.4], [0.0, 28.6]], 8, "cast_black", BARE);
                    for (i, (dx, dz)) in DIR.into_iter().enumerate() {
                        let (dx, dz) = (dx as f32 * 0.236, dz as f32 * 0.236);
                        s.card([x + dx, y + 0.35, z + dz], i, (0.47, 0.56), if kuro { "plaster_white" } else { "lamp_warm" }, if on { hx(if kuro { 0xE8ECF0 } else { 0xFFCC88 }) } else { hx(0x3A3430) });
                        s.bar([x + dx - dz, y + 0.05, z + dz + dx], [x + dx - dz, y + 0.66, z + dz + dx], 0.04, "cast_black", BARE);
                    }
                    if up > 0.0 { s.bar([x, y + 0.88, z], [x, y + up, z], 0.03, "chain", BARE) }
                }
                Lamp::Pan(up) => {
                    let c = s.at([x, y + 0.3, z]);
                    s.m.lathe(c, [0.0, 1.0, 0.0], &[[22.0, -1.0], [22.6, 0.0], [17.0, 8.0], [7.0, 14.0], [5.0, 24.0], [0.0, 25.0]], 14, if kuro { "cladding_black" } else { "riveted" }, BARE);
                    s.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, 13.0], [6.6, 13.0], [16.4, 7.2], [22.0, -1.0]], 14, "ceramic", if on { hx(0xF4E8D0) } else { hx(0x6A665E) });
                    for i in 0..4 { let (u, v) = (i as f32 * 1.571).sin_cos(); s.horn(&[[x + u * 0.62, y + 0.3, z + v * 0.62], [x + u * 0.3, y - 0.06, z + v * 0.3], [x, y - 0.12, z]], &[0.014], 4, "steel_dark", BARE) }
                    s.chain([x, y + 1.06, z], [x, y + 3.2, z], 0.13);
                    s.bar([x, y + 3.2, z], [x, up, z], 0.05, "chain", BARE);
                }
                Lamp::Shade(up) => {
                    let c = s.at([x, y + 0.2, z]);
                    let cloth = if kuro { ("cladding_black", BARE) } else { [("sackcloth", hx(0xC8B48A)), ("gingham", BARE), ("cloth", hx(0xC8703A))][s.s.tier.min(2) as usize] };
                    s.m.lathe(c, [0.0, 1.0, 0.0], &[[11.4, 0.0], [5.0, 13.0], [4.4, 13.0], [10.8, 0.0], [11.4, 0.0]], 12, cloth.0, cloth.1);
                    s.bar([x, y + 0.6, z], [x, y + up, z], 0.018, "rubber", RUB);
                }
            }
        }
    });
}
impl Pen<'_> {
    fn at(&self, p: At) -> At {
        ((Vec3::from(p) - self.o) * 32.0).to_array()
    }
    /// A hose, let hang between two places.
    fn hose(&mut self, a: At, b: At, sag: f32, r: f32) {
        let (a, b, t) = (self.at(a), self.at(b), self.s.hose);
        self.m.hose(a, b, sag * 32.0, r * 32.0, t, RUB);
    }
    /// One that goes where it is led.
    fn gut(&mut self, by: &[At], r: f32, t: &str, c: Rgb) {
        let v: Vec<At> = by.iter().map(|p| self.at(*p)).collect();
        self.m.gut(&v, r * 32.0, t, c);
    }
    fn chain(&mut self, a: At, b: At, big: f32) {
        let (a, b) = (self.at(a), self.at(b));
        self.m.chain(a, b, big * 32.0, IVORY);
    }
    /// Something round through so many points, so thick at each; and something square between two.
    fn horn(&mut self, by: &[At], r: &[f32], n: usize, t: &str, c: Rgb) {
        let (v, r): (Vec<At>, Vec<f32>) = (by.iter().map(|p| self.at(*p)).collect(), r.iter().map(|r| r * 32.0).collect());
        self.m.horn(&v, &r, n, t, c);
    }
    fn bar(&mut self, a: At, b: At, wide: f32, t: &str, c: Rgb) {
        let (a, b) = (self.at(a), self.at(b));
        self.m.bar(a, b, wide * 32.0, t, c);
    }
    /// A box, from one corner of it to the other.
    fn slab(&mut self, a: At, b: At, t: &str, c: Rgb) {
        let (a, b) = (Vec3::from(self.at(a)), Vec3::from(self.at(b)));
        self.m.raw((a + b) * 0.5, (b - a).abs(), glam::Quat::IDENTITY, [t; 3], c);
    }
    /// Cloth, or a sheet of anything, between four corners.
    fn sheet(&mut self, p: [At; 4], t: &str, c: Rgb) {
        let p = p.map(|p| self.at(p));
        self.m.film(p, t, c);
    }
    /// A picture flat on something, its middle at `at`: on a wall that looks N, E, S or W, or on the floor, for whoever comes from the street (4) or goes back there (5).
    fn card(&mut self, at: At, look: usize, (wide, high): (f32, f32), t: &str, c: Rgb) {
        let (r, u) = upright(look);
        let (o, r, u) = (Vec3::from(at), r * wide * 0.5, u * high * 0.5);
        let p = [o - r + u, o - r - u, o + r - u, o + r + u].map(|p| self.at(p.to_array()));
        self.m.decal(p, t, c);
    }
    /// Whatever is cut out of a stencil, row by row from the top, so many squares wide.
    fn stencil(&mut self, rows: &[u8], wide: usize, at: At, look: usize, square: f32, c: Rgb) {
        let (r, u) = upright(look);
        let (mut left, n) = (rows.to_vec(), rows.len());
        for y in 0..n {
            while left[y] != 0 {
                // as far across as it goes, and then as far down as it is as wide as that
                let on = |v: u8, i: usize| v >> (wide - 1 - i) & 1 == 1;
                let a = (0..wide).find(|i| on(left[y], *i)).unwrap_or(0);
                let b = (a..wide).take_while(|i| on(left[y], *i)).last().unwrap_or(a);
                let bits = (a..=b).fold(0u8, |v, i| v | 1 << (wide - 1 - i));
                let d = (y..n).take_while(|e| left[*e] & bits == bits).last().unwrap_or(y);
                left[y..=d].iter_mut().for_each(|v| *v &= !bits);
                let (w, h) = ((b - a + 1) as f32, (d - y + 1) as f32);
                let p = Vec3::from(at) + (r * (a as f32 + (w - wide as f32) * 0.5) + u * ((n as f32 - h) * 0.5 - y as f32)) * square;
                self.card(p.to_array(), look, (w * square, h * square), "plaster_white", c);
            }
        }
    }
    /// Something written, in capitals and figures so high.
    fn words(&mut self, t: &str, at: At, look: usize, high: f32, c: Rgb) {
        let r = upright(look).0;
        let q = high / 5.0;
        let n = t.chars().count() as f32;
        for (i, ch) in t.chars().enumerate() {
            let p = Vec3::from(at) + r * (i as f32 - (n - 1.0) * 0.5) * q * 4.0;
            self.stencil(&cut(ch), 3, p.to_array(), look, q, c);
        }
    }
    /// A number, or a word, as there is one on everything there: on enamel, and screwed to whatever it is.
    fn plate(&mut self, t: &str, at: At, look: usize, high: f32) {
        let (enamel, ink) = if self.s.kuro { (hx(0x30343C), hx(0xE8F0F8)) } else { (IVORY, hx(0x9A2A22)) };
        let (out, at) = (Vec3::new(DIR[look].0 as f32, 0.0, DIR[look].1 as f32), Vec3::from(at));
        let half = upright(look).0 * high * (0.4 * t.chars().count() as f32 + 0.25) + Vec3::Y * high * 0.75;
        self.slab((at - half).to_array(), (at + half + out * 0.05).to_array(), "ceramic", enamel);
        self.words(t, (at + out * 0.06).to_array(), look, high, ink);
    }
    /// A calendar with a picture to it: so many days of the month have been crossed off, and that is as far as anybody has got.
    fn calendar(&mut self, at: At, look: usize, gone: i32, of: &str) {
        let (r, at) = (upright(look).0, Vec3::from(at));
        let out = Vec3::new(DIR[look].0 as f32, 0.0, DIR[look].1 as f32);
        let p = |x: f32, y: f32, z: f32| (at + r * x + Vec3::Y * y + out * z).to_array();
        self.card(p(0.0, 0.3, 0.0), look, (0.62, 0.42), of, BARE);
        self.card(p(0.0, -0.18, 0.0), look, (0.62, 0.5), "plaster_white", hx(0xF0ECE0));
        for i in 0..31 {
            let (u, v) = (-0.24 + 0.08 * (i % 7) as f32, -0.02 - 0.085 * (i / 7) as f32);
            self.card(p(u, v, 0.01), look, (0.06, 0.062), "plaster_white", if i % 7 == 6 { hx(0xD89A90) } else { hx(0xC8C4B8) });
            if i < gone { self.bar(p(u - 0.03, v - 0.03, 0.016), p(u + 0.03, v + 0.03, 0.016), 0.01, "plaster_white", hx(0x9A2A22)) }
        }
    }
    /// Ground, or what has been tipped there until it was ground: in steps so long, as high as it is said to be at each place, if there is any of it there; and of that colour. One sees it from above only.
    fn hill(&mut self, [x0, z0, x1, z1]: [f32; 4], step: f32, t: &str, high: impl Fn(f32, f32) -> (f32, bool), c: impl Fn(f32, f32) -> Rgb) {
        for i in 0..((x1 - x0) / step).ceil() as i32 {
            for j in 0..((z1 - z0) / step).ceil() as i32 {
                let (x, z) = (x0 + step * i as f32, z0 + step * j as f32);
                let v = [(x, z), (x, z + step), (x + step, z + step), (x + step, z)].map(|(x, z)| { let h = high(x, z); (self.at([x, h.0, z]), h.1) });
                if !v.iter().any(|v| v.1) { continue }
                let p = v.map(|v| Vec3::from(v.0));
                let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
                let half = p.iter().fold(Vec3::splat(0.2), |a, q| a.max((*q - mid).abs()));
                self.m.faces(mid, half, glam::Quat::IDENTITY, t, c(x + step * 0.5, z + step * 0.5), [(p, 7.0 * ((i * 5 + j * 3) % 8) as f32)]);
            }
        }
    }
    /// What one works with, in a row along a wall, and round every piece of it the line that says where it goes; whether or not it is there.
    fn tools(&mut self, at: At, look: usize, n: usize, here: &dyn Fn(usize) -> bool) {
        // (each of them in two or three boards: how far along, how high, how wide and how long)
        const KINDS: [&[[f32; 4]]; 5] = [&[[0.0, 0.8, 0.05, 1.6], [0.0, 1.66, 0.4, 0.1]], &[[0.0, 0.65, 0.05, 1.3], [0.0, 1.46, 0.27, 0.36]], &[[-0.05, 0.75, 0.04, 1.5], [0.05, 0.75, 0.04, 1.5], [0.0, 1.52, 0.2, 0.05]], &[[0.0, 0.9, 0.045, 1.8], [0.08, 1.78, 0.16, 0.045]], &[[0.0, 0.45, 0.06, 0.9], [0.0, 0.98, 0.34, 0.17]]];
        let (r, at) = (upright(look).0, Vec3::from(at));
        let out = Vec3::new(DIR[look].0 as f32, 0.0, DIR[look].1 as f32);
        for i in 0..n {
            let kind = KINDS[i % 5];
            let p = |b: &[f32; 4], z: f32| (at + r * (0.62 * i as f32 + b[0]) + Vec3::Y * b[1] + out * z).to_array();
            for (more, z, c) in [(0.09, 0.004, hx(0xD8DCE0)), (0.05, 0.008, hx(0x24262C))] { for b in kind { self.card(p(b, z), look, (b[2] + more, b[3] + more), "plaster_white", c) } }
            if !here(i) { continue }
            for (j, b) in kind.iter().enumerate() {
                let half = r * b[2] * 0.5 + Vec3::Y * b[3] * 0.5;
                let mid = Vec3::from(p(b, 0.012));
                self.slab((mid - half).to_array(), (mid + half + out * 0.045).to_array(), if j == 0 && self.s.kuro { "steel_dark" } else if j == 0 { "oak_planks" } else { "brushed" }, BARE);
            }
        }
    }
    /// An arm that is nobody's, fixed by the elbow: from there up to the wrist, and the hand, that points `to`.
    fn arm(&mut self, elbow: At, wrist: At, to: At, c: Rgb) {
        let (a, b) = (Vec3::from(elbow), Vec3::from(wrist));
        let d = Vec3::from(to).normalize_or(Vec3::Y);
        let side = d.cross(b - a).normalize_or(d.any_orthonormal_vector());
        let l = |k: f32| a.lerp(b, k).to_array();
        self.horn(&[l(0.0), l(0.14), l(0.5), l(0.92)], &[0.05, 0.062, 0.05, 0.034], 8, "plastic", c);
        for k in [0.0, 0.95] { self.horn(&[l(k), l(k + 0.06)], &[0.042], 8, "steel_dark", BARE) }
        let palm = b + d * 0.09;
        self.horn(&[b.to_array(), (b + d * 0.04).to_array(), palm.to_array()], &[0.03, 0.045, 0.043], 6, "plastic", c);
        for i in 0..5 {
            // (four of them together, and the thumb by itself)
            let s = if i == 4 { -0.052 } else { -0.03 + 0.02 * i as f32 };
            let from = if i == 4 { b + d * 0.03 } else { palm } + side * s;
            let mid = from + d * 0.045 + Vec3::Y * 0.006;
            self.horn(&[from.to_array(), mid.to_array(), (mid + d * 0.02 - Vec3::Y * 0.035).to_array()], &[0.012, 0.011, 0.009], 5, "plastic", c.scale(0.96));
        }
    }
    /// A hand by itself, laid out as gloves are in a shop: the wrist there, the fingers that way, and one looks at the inside of it, that looks `out`. It is somewhat larger than a hand is. `e`: on which side of it the thumb is.
    fn hand(&mut self, wrist: At, to: At, out: At, e: f32, c: Rgb) {
        let (o, u, n) = (Vec3::from(wrist), Vec3::from(to).normalize_or(Vec3::Y), Vec3::from(out).normalize_or(Vec3::Z));
        let s = u.cross(n) * e;
        let p = |along: f32, side: f32, up: f32| (o + (u * along + s * side + n * up) * 1.35).to_array();
        self.horn(&[p(-0.05, 0.0, 0.0), p(-0.02, 0.0, 0.0), p(0.012, 0.0, 0.0)], &[0.04, 0.036, 0.04], 8, "ceramic", c);
        self.horn(&[p(-0.056, 0.0, 0.0), p(-0.046, 0.0, 0.0)], &[0.045], 8, "brass", BARE);
        // (the ball of it, the heel, and the row from which the fingers go)
        for (side, r) in [(-0.026, 0.026), (0.0, 0.028), (0.026, 0.03)] { self.horn(&[p(0.004, side * 0.8, 0.0), p(0.035, side, 0.004), p(0.075, side, 0.002), p(0.1, side * 1.05, 0.0)], &[r * 0.9, r * 1.2, r * 1.1, r * 0.72], 7, "ceramic", c) }
        for i in 0..4 {
            let (side, long) = (-0.036 + 0.024 * i as f32, [0.8f32, 1.0, 1.06, 0.94][i]);
            let q = |u: f32, up: f32| p(0.096 + u * long, side * (1.0 + 1.6 * u), up);
            self.horn(&[q(0.0, 0.0), q(0.034, 0.003), q(0.064, 0.011), q(0.086, 0.022)], &[0.0165, 0.0155, 0.014, 0.008], 6, "ceramic", c);
            for a in [0.002, 0.036] { self.horn(&[q(a, 0.0008), q(a + 0.004, 0.0012)], &[0.0172], 6, "steel_dark", BARE) }
        }
        self.horn(&[p(0.026, 0.03, 0.006), p(0.05, 0.062, 0.014), p(0.078, 0.08, 0.022), p(0.096, 0.086, 0.03)], &[0.024, 0.019, 0.016, 0.009], 6, "ceramic", c);
        // (where it was broken; and that has been mended with brass)
        for (a, b) in [((0.03, -0.03), (0.062, 0.02)), ((0.062, 0.02), (0.088, 0.012))] { self.bar(p(a.0, a.1, 0.031), p(b.0, b.1, 0.032), 0.009, "brass", BARE) }
    }
    /// A pane at which somebody has thrown something, and where that has struck it; and whatever was at hand to keep it together. (It looks at the street.)
    fn cracked(&mut self, at: At, n: i64) {
        let h = |k: i64| hash01(0x9A55, &[n, k]);
        let p = |a: f32, l: f32| [at[0] + a.sin() * l, at[1] + a.cos() * l, at[2]];
        for i in 0..7 {
            let (a, l) = ((i as f32 + 0.7 * h(i)) / 7.0 * std::f32::consts::TAU, 0.25 + 0.75 * h(10 + i));
            let knee = p(a + 0.3 * (h(20 + i) - 0.5), l * 0.5);
            self.bar(at, knee, 0.02, "plaster_white", hx(0xF0F4F8));
            self.bar(knee, p(a, l * 1.3), 0.012, "plaster_white", hx(0xE8F0F4));
        }
        for i in 0..3 {
            let (a, l) = ([0.9f32, 2.1, 0.5][i as usize] + 0.3 * h(30 + i), [0.95f32, 0.42, 0.36][i as usize]);
            let (o, (s, c)) = (p(0.9 + 0.3 * h(30), [0.0f32, 0.34, -0.42][i as usize]), a.sin_cos());
            let q = |u: f32, v: f32| [o[0] + s * l * u - c * 0.035 * v, o[1] + c * l * u + s * 0.035 * v, o[2] - 0.004 * (i + 1) as f32];
            self.sheet([q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0), q(-1.0, -1.0)], "plaster_cream", BARE);
        }
    }
    /// All of an arm, or of a leg, hung up by the end of it that nobody ever sees: from there down, so long, and turned so far.
    fn hung(&mut self, hook: At, turn: f32, long: f32, leg: bool, c: Rgb) {
        let [x, y, z] = hook;
        let (s, k) = turn.sin_cos();
        let p = |out: f32, down: f32| [x + s * out, y - long * down, z + k * out];
        let wide = if leg { 1.35 } else { 1.0 };
        self.bar([x, y + 0.1, z], [x, y - 0.02, z], 0.02, "brushed", BARE);
        self.horn(&[p(0.0, 0.0), p(0.0, 0.07)], &[0.05 * wide, 0.06 * wide], 7, "steel_dark", BARE);
        self.horn(&[p(0.0, 0.07), p(0.015, 0.2), p(0.02, 0.42), p(0.0, 0.47)], &[0.06 * wide, 0.07 * wide, 0.052 * wide, 0.045 * wide], 7, "plastic", c);
        self.horn(&[p(0.0, 0.46), p(0.0, 0.51)], &[0.05 * wide], 7, "steel_dark", BARE);
        if leg {
            self.horn(&[p(0.0, 0.5), p(-0.03, 0.62), p(-0.01, 0.92)], &[0.062, 0.075, 0.045], 7, "plastic", c);
            self.horn(&[p(-0.04, 0.95), p(0.06, 0.965), p(0.2, 0.985)], &[0.045, 0.05, 0.034], 6, "plastic", c.scale(0.94));
        } else {
            self.arm(p(0.0, 0.5), p(0.04, 0.84), [s * 0.2, -1.0, k * 0.2], c);
        }
    }
    /// A curtain on a rod, in folds, from one end of the rod to the other, so deep.
    fn drape(&mut self, a: At, b: At, down: f32, t: &str, c: Rgb) {
        let (p, q) = (Vec3::from(a), Vec3::from(b));
        let n = ((q - p).length() / 0.13).ceil().max(2.0) as usize;
        let out = (q - p).cross(Vec3::Y).normalize_or(Vec3::Z);
        let at = |i: usize, y: f32| (p.lerp(q, i as f32 / n as f32) + out * if i % 2 == 0 { 0.055 } else { -0.055 } * (1.0 + 0.5 * y) - Vec3::Y * down * y).to_array();
        for i in 0..n { self.sheet([at(i, 0.0), at(i, 1.0), at(i + 1, 1.0), at(i + 1, 0.0)], t, c.scale(if i % 2 == 0 { 1.0 } else { 0.8 })) }
    }
    /// Whatever has run out over the floor there: so large, and no two of them alike.
    fn pool(&mut self, at: At, r: f32, n: i64, t: &str, c: Rgb) {
        self.blot(at, 4, r, n, t, c)
    }
    /// The same on a wall, that looks that way: damp, or soot.
    fn blot(&mut self, at: At, look: usize, r: f32, n: i64, t: &str, c: Rgb) {
        const N: usize = 14;
        let (right, up) = upright(look);
        let turn = std::f32::consts::TAU;
        let h = |k: i64| turn * hash01(0x9001, &[n, k]);
        let rim: Vec<At> = (0..N).map(|i| {
            let a = i as f32 / N as f32 * turn;
            let far = r * (0.8 + 0.16 * (2.0 * a + h(0)).sin() + 0.1 * (3.0 * a + h(1)).sin() + 0.07 * (5.0 * a + h(2)).sin());
            self.at((Vec3::from(at) + right * a.sin() * far * 1.2 + up * a.cos() * far).to_array())
        }).collect();
        let o = self.at(at);
        for i in 0..N / 2 { self.m.decal([o, rim[(i * 2 + 2) % N], rim[i * 2 + 1], rim[i * 2]], t, c) }
    }
    /// Where they walk: along there, so wide on either side. It is no line. It is as many scuffs as there have been feet, all of them more or less that way, and most of them in the middle. (`deep`: on a dark
    /// floor they have run into one another, and on a pale one they are thin, and one sees every one of them.)
    fn worn(&mut self, way: &[[f32; 2]], y: f32, wide: f32, deep: bool, n: i64) {
        let mut i = 0i64;
        for v in way.windows(2) {
            let (dx, dz) = (v[1][0] - v[0][0], v[1][1] - v[0][1]);
            let far = dx.hypot(dz).max(0.01);
            for _ in 0..(far * wide * if deep { 46.0 } else { 60.0 }).ceil() as i32 {
                let h = |k: i64| hash01(0x7A0D, &[n, i, k]);
                let (u, off) = (h(0), (h(1) + h(2) + h(3) - 1.5) * wide * 1.5);
                let (sn, cs) = (dx.atan2(dz) + 0.7 * (h(4) - 0.5)).sin_cos();
                let (x, z) = (v[0][0] + dx * u + dz / far * off, v[0][1] + dz * u - dx / far * off);
                let (l, w) = if deep { (0.12 + 0.2 * h(5), 0.03 + 0.05 * h(6)) } else { (0.05 + 0.16 * h(5), 0.008 + 0.02 * h(6)) };
                let p = [(-w, l), (-w * 0.7, -l), (w, -l * 0.8), (w * 0.8, l * 0.9)].map(|(a, b)| self.at([x + a * cs + b * sn, y + 0.0009 * (i % 9) as f32, z - a * sn + b * cs]));
                self.m.decal(p, "steam", GRIME);
                i += 1;
            }
        }
    }
    /// Something that has run, or has been rolled along there: a band of it, so wide on either side.
    fn trod(&mut self, way: &[[f32; 2]], y: f32, wide: f32, n: i64) {
        let mut at = vec![];
        for v in way.windows(2) {
            let far = (v[1][0] - v[0][0]).hypot(v[1][1] - v[0][1]);
            let steps = (far / 0.45).ceil().max(1.0) as i32;
            for i in 0..steps { let u = i as f32 / steps as f32; at.push([v[0][0] + (v[1][0] - v[0][0]) * u, v[0][1] + (v[1][1] - v[0][1]) * u]) }
        }
        at.extend(way.last());
        let last = at.len().max(2) - 1;
        let edge: Vec<[At; 2]> = (0..at.len()).map(|i| {
            let (a, b) = (at[i.saturating_sub(1)], at[(i + 1).min(last)]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dz).max(0.01);
            // (it begins with nothing, and it ends so)
            let w = |k: i64| wide * (0.74 + 0.5 * hash01(0x7A0D, &[n, i as i64 / 2, k]) + 0.16 * hash01(0x7A0E, &[n, i as i64, k])) * if i == 0 || i == last { 0.45 } else if i == 1 || i + 1 == last { 0.8 } else { 1.0 };
            [[at[i][0] - dz / l * w(0), y, at[i][1] + dx / l * w(0)], [at[i][0] + dz / l * w(1), y, at[i][1] - dx / l * w(1)]]
        }).collect();
        for v in edge.windows(2) { let p = [v[1][0], v[1][1], v[0][1], v[0][0]].map(|p| self.at(p)); self.m.decal(p, "steam", GRIME) }
    }
    /// A coat that has been let lie where it came down: with its collar there, and so large; on its back, and the arms from it.
    fn fallen(&mut self, [x, y, z]: At, turn: f32, big: f32, t: &str, c: Rgb) {
        let (sn, cs) = turn.sin_cos();
        let p = |u: f32, v: f32, up: f32| [x + (u * sn + v * cs) * big, y + 0.012 + up * big, z + (u * cs - v * sn) * big];
        self.sheet([p(0.0, -0.13, 0.03), p(0.5, -0.3, 0.05), p(0.52, 0.03, 0.12), p(0.0, 0.0, 0.1)], t, c);
        self.sheet([p(0.0, 0.0, 0.1), p(0.52, 0.03, 0.12), p(0.48, 0.27, 0.03), p(0.0, 0.13, 0.03)], t, c.scale(0.84));
        self.sheet([p(0.5, -0.3, 0.05), p(1.0, -0.42, 0.0), p(1.04, 0.0, 0.05), p(0.52, 0.03, 0.12)], t, c.scale(0.92));
        // (the one side has come over)
        self.sheet([p(0.52, 0.03, 0.12), p(1.04, 0.0, 0.05), p(0.86, 0.14, 0.14), p(0.48, 0.27, 0.06)], t, c.scale(0.74));
        for (e, a, b) in [(-1.0f32, [0.34f32, 0.5f32], [0.72f32, 0.44f32]), (1.0, [0.1, 0.56], [-0.18, 0.78])] {
            self.sheet([p(0.03, e * 0.1, 0.06), p(0.24, e * 0.24, 0.05), p(a[0] + 0.1, e * (a[1] - 0.06), 0.03), p(a[0] - 0.06, e * (a[1] + 0.06), 0.05)], t, c.scale(0.88));
            self.sheet([p(a[0] - 0.06, e * (a[1] + 0.06), 0.05), p(a[0] + 0.1, e * (a[1] - 0.06), 0.03), p(b[0] + 0.05, e * (b[1] - 0.07), 0.0), p(b[0] - 0.05, e * (b[1] + 0.07), 0.02)], t, c.scale(0.78));
        }
    }
    /// A coat, or whatever else somebody had on, hung up by the neck of it: from the hook, turned so far; so long, and this broad.
    fn coat(&mut self, at: At, turn: f32, long: f32, broad: f32, t: &str, c: Rgb) {
        let (s, k) = turn.sin_cos();
        let p = |x: f32, y: f32, z: f32| [at[0] + x * k + z * s, at[1] - y, at[2] - x * s + z * k];
        let mut piece = |a: At, b: At, wa: [f32; 2], wb: [f32; 2], c: Rgb| { let (a, b) = (self.at(a), self.at(b)); self.m.taper(a, b, wa.map(|v| v * 32.0), wb.map(|v| v * 32.0), -turn.to_degrees(), t, c) };
        piece(p(0.0, long, 0.0), p(0.0, 0.1, 0.0), [broad * 1.16, 0.2], [broad * 0.92, 0.13], c);
        for e in LR { piece(p(e * broad * 0.78, long * 0.62 + 0.1, 0.03), p(e * broad * 0.42, 0.13, 0.0), [0.1, 0.12], [0.14, 0.14], c.scale(0.88)) }
        piece(p(0.0, 0.14, 0.0), p(0.0, 0.02, 0.0), [0.2, 0.12], [0.13, 0.1], c.scale(0.7));
    }
    /// A trolley, along the wall, with somebody on it under a sheet that was made for somebody shorter. Or there is nobody on it, and the sheet has been folded.
    fn trolley(&mut self, [x, f, z]: At, n: i64, dice: i32) {
        let h = |k: i64| hash01(0x7A06, &[n, k, dice as i64]);
        let (top, skin) = (f + 0.76, hide(h(4)));
        for e in LR {
            self.bar([x + e * 0.31, top, z - 0.94], [x + e * 0.31, top, z + 0.94], 0.04, "brushed", BARE);
            for u in [-0.74, 0.74] {
                self.bar([x + e * 0.31, top, z + u], [x + e * 0.27, f + 0.14, z + u], 0.035, "brushed", BARE);
                self.horn(&[[x + e * 0.27 - 0.02, f + 0.07, z + u], [x + e * 0.27 + 0.02, f + 0.07, z + u]], &[0.07], 8, "rubber", RUB);
            }
        }
        self.slab([x - 0.3, top - 0.01, z - 0.93], [x + 0.3, top + 0.03, z + 0.93], "tin", BARE);
        let c = hx([0x9A9C94, 0xA8A498, 0x8C9298][(h(1) * 3.0) as usize % 3]);
        if h(0) < 0.24 {
            for i in 0..3 { let u = 0.06 * i as f32; self.slab([x - 0.2, top + 0.03 + u, z - 0.7], [x + 0.18, top + 0.085 + u, z - 0.32], "cloth", c.scale(1.0 - 0.1 * i as f32)) }
            for u in [-0.1f32, 0.5] { self.sheet([[x - 0.31, top + 0.04, z + u], [x - 0.34, top - 0.4, z + u], [x - 0.34, top - 0.4, z + u + 0.07], [x - 0.31, top + 0.04, z + u + 0.07]], "leather", BARE) }
            return;
        }
        let p = |u: f32, up: f32| [x + 0.02, top + up, z + 0.78 - 1.62 * u];
        self.horn(&[p(0.0, 0.10), p(0.1, 0.14), p(0.3, 0.12), p(0.5, 0.15), p(0.7, 0.19), p(0.82, 0.15), p(0.87, 0.12), p(0.93, 0.15), p(1.0, 0.1)], &[0.07, 0.12, 0.13, 0.17, 0.21, 0.15, 0.09, 0.115, 0.04], 8, "cloth", c);
        for e in LR { self.sheet([[x + e * 0.12, top + 0.22, z - 0.84], [x + e * 0.36, top - 0.1 - 0.16 * h(6), z - 0.8], [x + e * 0.36, top - 0.12 - 0.2 * h(7), z + 0.56], [x + e * 0.1, top + 0.18, z + 0.6]], "cloth", c.scale(0.86)) }
        for e in LR { self.horn(&[[x + e * 0.08, top + 0.08, z + 0.7], [x + e * 0.08, top + 0.09, z + 0.86], [x + e * 0.1, top + 0.24, z + 0.9]], &[0.045, 0.045, 0.03], 6, "plastic", skin) }
        self.bar([x - 0.12, top + 0.2, z + 0.9], [x - 0.34, top - 0.02, z + 0.92], 0.007, "rope", BARE);
        self.card([x - 0.345, top - 0.1, z + 0.92], W, (0.12, 0.17), "paper", BARE);
        self.words(&(200 + (n as i32 * 37 + dice) % 700).to_string(), [x - 0.35, top - 0.1, z + 0.92], W, 0.042, hx(0x9A2A22));
        // (one of them has a hand down. It was put back, and it has come down again)
        if h(5) < 0.34 { self.arm([x - 0.27, top + 0.1, z - 0.18], [x - 0.4, top - 0.2, z - 0.1], [-0.1, -1.0, 0.1], skin) }
    }
    /// What somebody had on, gone up on its chain, that is so long; which of them it is; and here and there a hat, over it.
    fn garment(&mut self, [x, top, z]: At, up: f32, n: i64, dice: i32) {
        let h = |k: i64| hash01(0xC0A7, &[n, k, dice as i64]);
        self.bar([x, top + up, z], [x, top + 0.02, z], 0.018, "chain", BARE);
        let of = if self.s.kuro { [0x3A3C48, 0x5A2A4A, 0x2A4A54, 0x6A6E78, 0x24262C, 0x4A3A6A, 0x86888E, 0x30343C] } else { [0x5A4A3C, 0x3E4A5A, 0x6A6458, 0x7A3A34, 0x46543C, 0x8A8474, 0x2E2E36, 0x9A7A4A] };
        let c = |k: i64| hx(of[(h(k) * 8.0) as usize % 8]);
        self.coat([x, top, z], h(6) * std::f32::consts::TAU, 0.72 + 0.55 * h(5), 0.32 + 0.1 * h(7), ["cloth", "cloth_twill", "cloth_rib", "leather"][(h(8) * 4.0) as usize % 4], if h(8) < 0.75 { c(9).scale(0.66) } else { c(9) });
        if h(10) < 0.3 { let o = self.at([x, top + 0.1, z]); self.m.lathe(o, [0.0, 1.0, 0.0], &[[7.0, -1.0], [7.2, -0.4], [4.0, 0.2], [3.6, 3.4], [2.4, 4.2], [0.0, 4.4]], 9, "cloth", c(11).scale(0.35)) }
        self.card([x, top + 0.42, z - 0.02], N, (0.17, 0.11), "tin", IVORY);
        if n % 3 == 0 { self.words(&(100 + n * 7).to_string(), [x, top + 0.42, z - 0.03], N, 0.07, hx(0x20242C)) }
    }
    /// A stack of shelves so long, on both sides of a wire, and on them one sort of thing; and at the end that is towards the well what it is, and which one.
    fn stack(&mut self, what: &str, n: i32, [x, f, z]: At, long: f32, plate: Rgb) {
        let h = |i: i64, j: i64, k: i64| hash01(0xCA6E, &[n as i64, i, j, k]);
        for i in 0..=(long / 1.75) as i32 { let x = x + 0.04 + (long - 0.08) * i as f32 / (long / 1.75).floor(); for z in [z + 0.06, z + 0.94] { self.bar([x, f, z], [x, f + 5.0, z], 0.05, "steel_dark", BARE) } }
        for j in 0..5i64 {
            let y = f + 0.16 + 0.95 * j as f32;
            self.slab([x + 0.03, y - 0.04, z + 0.05], [x + long - 0.03, y, z + 0.95], "steel_dark", BARE);
            for e in [0.27, 0.73] {
                let face = if e < 0.5 { N } else { S };
                match what {
                    "ARMS" | "LEGS" => for i in 0..(long / 0.9) as i64 {
                        // a bundle of them, with a string round it
                        if h(i, j, 1) < 0.16 { continue }
                        let (c, u, leg) = (hide(h(i, j, 2 + (e * 4.0) as i64)), x + 0.12 + 0.9 * i as f32, what == "LEGS");
                        for (a, b) in [(-0.08, 0.075), (0.09, 0.075), (0.0, 0.21)] {
                            let (z, y, r) = (z + e + a, y + b, if leg { 1.2 } else { 1.0 });
                            self.horn(&[[u, y, z], [u + 0.2, y + 0.01, z], [u + 0.36, y, z], [u + 0.6, y + 0.005, z], [u + 0.68, y, z]], &[0.055 * r, 0.068 * r, 0.046 * r, 0.052 * r, 0.03 * r], 5, "plastic", c);
                            self.slab([u + 0.67, y - 0.03, z - 0.04], [u + if leg { 0.72 } else { 0.8 }, y + if leg { 0.14 } else { 0.012 }, z + 0.04], "plastic", c.scale(0.92));
                        }
                        self.horn(&[[u + 0.33, y + 0.12, z + e], [u + 0.36, y + 0.12, z + e]], &[0.19], 7, "rope", BARE);
                        self.card([u + 0.35, y + 0.1, z + if e < 0.5 { 0.05 } else { 0.95 }], face, (0.14, 0.1), "paper", BARE);
                    },
                    "VOICES" => for i in 0..(long / 0.3) as i64 {
                        if h(i, j, 3) < 0.12 { continue }
                        let (u, high) = (x + 0.1 + 0.3 * i as f32, 0.22 + 0.06 * h(i, j, 4).round());
                        self.slab([u, y, z + e - 0.16], [u + 0.23, y + high, z + e + 0.16], "tin", hide(h(i, j, 5)).scale(0.8));
                        self.card([u + 0.115, y + high * 0.55, z + if e < 0.5 { e - 0.165 } else { e + 0.165 }], face, (0.16, 0.14), "grate", BARE);
                    },
                    _ => {
                        // (they were all written down. It is only that nobody has ever been asked for one)
                        let mut u = x + 0.1;
                        let mut i = 0;
                        while u < x + long - 0.14 {
                            i += 1;
                            let (wide, high) = (0.045 + 0.05 * h(i, j, 6), 0.3 + 0.12 * h(i, j, 7));
                            if h(i, j, 8) > 0.07 { self.slab([u, y, z + e - 0.13], [u + wide, y + high, z + e + 0.13], "leather", hx([0x9A6A50, 0x5A6A60, 0x7A4A4A, 0x505868][(h(i, j, 9) * 4.0) as usize % 4])) }
                            u += wide + 0.008;
                        }
                    }
                }
            }
        }
        self.slab([x - 0.05, f + 2.0, z + 0.08], [x - 0.02, f + 2.95, z + 0.92], "ceramic", plate);
        let ink = if self.s.kuro { hx(0xE8F0F8) } else { hx(0x28303C) };
        self.words(&n.to_string(), [x - 0.055, f + 2.62, z + 0.5], W, 0.42, ink);
        self.words(what, [x - 0.055, f + 2.2, z + 0.5], W, 0.13, ink);
    }
    /// Files, over the whole of a wall: its foot at `at`, on the left as one stands before it; so far to the right, and up to the ceiling. One folder to a person, and as many boards as it takes. (With the
    /// others everybody has a drawer, and all of the drawers are shut.)
    fn files(&mut self, at: At, look: usize, long: f32, n: i64, exact: bool) {
        let (r, o) = (upright(look).0, Vec3::from(at));
        let out = Vec3::new(DIR[look].0 as f32, 0.0, DIR[look].1 as f32);
        let p = |u: f32, y: f32, z: f32| (o + r * u + Vec3::Y * y + out * z).to_array();
        let (wide, rows) = (if exact { 0.5 } else { 0.44 }, 8);
        let cols = (long / wide).round().max(1.0) as i32;
        let wide = long / cols as f32;
        let (board, tint) = if self.s.kuro { ("cladding_black", BARE) } else { [("grey_planks", BARE), ("spruce_planks", BARE), ("steel_dark", BARE), ("dark_planks", BARE), ("panel_dark", BARE)][self.s.tier.min(4) as usize] };
        if !exact { self.card(p(long * 0.5, 1.95, 0.004), look, (long, 3.9), "plaster_white", hx(0x1C1814)) }
        for i in 0..cols {
            let u = wide * (i as f32 + 0.5);
            for j in 0..rows {
                let h = |k: i64| hash01(0xF11E, &[n, i as i64, j as i64, k]);
                let y = 0.1 + 0.475 * j as f32;
                if exact {
                    self.card(p(u, y + 0.2, 0.006), look, (wide - 0.03, 0.44), if self.s.kuro { "cladding_white" } else { "panel_oak" }, if self.s.kuro { hx(0xB8BCC4) } else { BARE });
                    self.card(p(u, y + 0.3, 0.012), look, (0.16, 0.07), "plaster_white", BARE);
                    self.card(p(u, y + 0.12, 0.012), look, (0.12, 0.025), "steel_dark", BARE);
                    continue;
                }
                let high = 0.31 + 0.07 * h(1);
                if h(0) < 0.07 {
                    // (somebody has one of them out)
                    self.slab(p(u - wide * 0.4, y, 0.01), p(u + wide * 0.36, y + 0.05 + 0.1 * h(2), 0.07), "plaster_cream", hx(0xD8C8A8));
                } else if h(0) < 0.22 {
                    let c = hx([0x5A3A34, 0x3A4A44, 0x4A4438, 0x34404E][(h(3) * 4.0) as usize % 4]);
                    for e in [-0.25, 0.25] { self.slab(p(u + (e - 0.23) * wide, y, 0.01), p(u + (e + 0.23) * wide, y + 0.36, 0.05), "leather", c.scale(1.0 - 0.2 * h(4))); self.card(p(u + e * wide, y + 0.23, 0.056), look, (0.09, 0.12), "plaster_white", hx(0xE8E0CC)) }
                } else {
                    let c = hx([0xE8D4A4, 0xD8C090, 0xD0C8B8, 0xD8B8A0, 0xB8C0AC, 0xE0CC98][(h(3) * 6.0) as usize % 6]);
                    self.card(p(u, y + high * 0.5, 0.03 + 0.02 * h(5)), look, (wide, high), "cloth_rib", c);
                }
            }
        }
        if exact { return }
        for j in 0..=rows { let y = 0.1 + 0.475 * j as f32; self.slab(p(0.0, y - 0.035, 0.0), p(long, y, 0.09), board, tint) }
        for i in 0..=(long / 1.3).round() as i32 { let u = (long - 0.05) * i as f32 / (long / 1.3).round().max(1.0); self.slab(p(u, 0.0, 0.0), p(u + 0.05, 3.94, 0.1), board, tint) }
    }
    /// A row of them across the room, from both sides; and at the end of it which one it is.
    fn stand(&mut self, (x, z0, z1): (i32, i32, i32), y: f32, n: i64, exact: bool) {
        let (x, long) = (x as f32, (z1 - z0 + 1) as f32);
        self.files([x, y, z0 as f32], W, long, 30 + 2 * n, exact);
        self.files([x + 1.0, y, z1 as f32 + 1.0], E, long, 31 + 2 * n, exact);
        self.plate(&format!("{:02}", n + 1), [x + 0.5, y + 2.5, z1 as f32 + 1.0], S, 0.36);
    }
    /// What did not go onto the shelves any more: so many of them, one upon the other, and none of them quite straight.
    fn pile(&mut self, [x, y, z]: At, n: i32, seed: i64) {
        let mut up = y;
        let mut lean = [0.0f32; 2];
        for i in 0..n {
            let h = |k: i64| hash01(0x911E, &[seed, i as i64, k]);
            let thick = 0.02 + 0.035 * h(0);
            for (l, k) in lean.iter_mut().zip([1, 2]) { *l = (*l + 0.05 * (h(k) - 0.5)).clamp(-0.12, 0.12) }
            let (hx0, hz) = if h(3) < 0.2 { (0.12, 0.16) } else { (0.16, 0.12) };
            self.slab([x + lean[0] - hx0, up, z + lean[1] - hz], [x + lean[0] + hx0, up + thick, z + lean[1] + hz], "plaster_cream", hx([0xE8D4A8, 0xD0BC90, 0xE8E4DC, 0xD0B0A0, 0xB8C0B0][(h(4) * 5.0) as usize % 5]));
            up += thick + 0.003;
        }
    }
    /// The wax round a candle that burns there, and what has run down.
    fn candle(&mut self, [x, y, z]: At) {
        self.horn(&[[x, y, z], [x, y + 0.02, z], [x, y + 0.08, z], [x, y + 0.42, z], [x, y + 0.5, z]], &[0.15, 0.13, 0.095, 0.088, 0.07], 7, "ceramic", hx(0xE8D8A8));
        for (a, l) in [(0.4f32, 0.3f32), (2.3, 0.18), (4.4, 0.36)] { let (u, v) = a.sin_cos(); self.horn(&[[x + u * 0.08, y + 0.48, z + v * 0.08], [x + u * 0.1, y + 0.48 - l, z + v * 0.1]], &[0.03, 0.012], 4, "ceramic", hx(0xF0E0B0)) }
    }
    /// A ladder, from its foot to where it leans, so wide.
    fn steps(&mut self, foot: At, top: At, wide: f32) {
        let (a, b) = (Vec3::from(foot), Vec3::from(top));
        let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X) * wide * 0.5;
        for e in LR {
            self.bar((a + side * e + Vec3::Y * 0.05).to_array(), (b + side * e).to_array(), 0.05, "oak_planks", BARE);
            let c = a + side * e + Vec3::Y * 0.06;
            self.horn(&[(c - side * 0.1).to_array(), (c + side * 0.1).to_array()], &[0.06], 8, "steel_dark", BARE);
        }
        for i in 0..12 { let p = a.lerp(b, (i as f32 + 0.7) / 12.4); self.bar((p - side).to_array(), (p + side).to_array(), 0.035, "oak_planks", BARE) }
    }
    /// Shelves from the floor to the ceiling, with their back to something, that look east; so long, and a number to every bay. What is on them has been put where there was room.
    fn rack(&mut self, [x, f, z]: At, long: f32, n: i32, plate: Rgb) {
        let bays = (long / 1.7).round().max(1.0);
        let ink = if self.s.kuro { hx(0xE8F0F8) } else { hx(0x28303C) };
        for i in 0..=bays as i32 { for u in [0.04, 0.8] { let z = z + long * i as f32 / bays; self.bar([x + u, f, z], [x + u, f + 5.7, z], 0.05, "steel_dark", BARE) } }
        for j in 0..6i64 {
            let y = f + 0.16 + 0.92 * j as f32;
            self.slab([x, y - 0.04, z], [x + 0.84, y, z + long], "steel_dark", BARE);
            for i in 0..bays as i64 {
                let h = |k: i64| hash01(0x4ACC, &[n as i64, i, j, k]);
                let (a, wide) = (z + long * i as f32 / bays + 0.08, long / bays - 0.16);
                match if self.s.kuro { 0 } else { (h(0) * 4.0) as usize } {
                    // boxes. On every one of them there is what is in it, and it is not always so
                    0 | 3 => {
                        let mut u = 0.0;
                        let mut g = 10;
                        while u < wide - 0.26 {
                            let (b, high) = if self.s.kuro { (0.36, 0.5) } else { (0.26 + 0.2 * h(g), 0.26 + 0.36 * h(g + 1)) };
                            let b = b.min(wide - u);
                            let back = if self.s.kuro { 0.0 } else { 0.16 * h(g + 2) };
                            self.slab([x + 0.08, y, a + u], [x + 0.8 - back, y + high, a + u + b - 0.02], if self.s.kuro { "cladding_black" } else { "sackcloth" }, if self.s.kuro { BARE } else { hx([0xB89868, 0xA08858, 0x8A7A64][(h(g + 3) * 3.0) as usize % 3]) });
                            self.card([x + 0.806 - back, y + high * 0.55, a + u + b * 0.5], E, (0.15, 0.1), "paper", BARE);
                            u += b;
                            g += 4;
                        }
                    }
                    // hands, upright, as one keeps gloves
                    1 => for i in 0..(wide / 0.13) as i64 {
                        let g = |k: i64| hash01(0x4ACD, &[n as i64, i, j, k]);
                        if g(0) < 0.14 { continue }
                        let (c, u, lean) = (hide(g(1)), a + 0.07 + 0.13 * i as f32, 0.07 * (g(2) - 0.5));
                        for v in [0.62f32, 0.36] {
                            self.horn(&[[x + v, y, u], [x + v, y + 0.1, u], [x + v, y + 0.2, u + lean]], &[0.03, 0.034, 0.045], 5, "plastic", c);
                            for q in 0..4 { let w = -0.03 + 0.02 * q as f32; self.bar([x + v + w, y + 0.2, u + lean], [x + v + w * 1.3, y + 0.32 - 0.02 * (q == 0) as i32 as f32, u + lean * 1.6], 0.017, "plastic", c.scale(0.95)) }
                        }
                    },
                    // glasses, with something in them, and a cloth over the rest
                    _ => for i in 0..(wide / 0.24) as i64 {
                        let g = |k: i64| hash01(0x4ACE, &[n as i64, i, j, k]);
                        let c = self.at([x + 0.56 - 0.1 * g(0), y, a + 0.12 + 0.24 * i as f32]);
                        self.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, 0.0], [3.0, 0.0], [3.2, 1.0], [3.2, 7.0], [2.2, 8.4]], 7, "ceramic", hx([0x5A6A58, 0x6A5A40, 0x48545A][(g(1) * 3.0) as usize % 3]));
                        self.m.lathe(c, [0.0, 1.0, 0.0], &[[2.4, 8.4], [2.4, 9.6], [0.0, 9.6]], 7, "tin", BARE);
                    },
                }
            }
        }
        for i in 0..bays as i32 {
            let z = z + long * (i as f32 + 0.5) / bays;
            self.slab([x + 0.85, f + 1.96, z - 0.34], [x + 0.88, f + 2.62, z + 0.34], "ceramic", plate);
            self.words(&(n + i).to_string(), [x + 0.89, f + 2.29, z], E, 0.4, ink);
        }
    }
    /// What is drawn meanwhile shines by itself.
    fn lit(&mut self, f: impl FnOnce(&mut Self)) {
        self.m.glow = true;
        f(self);
        self.m.glow = false;
    }
}
/// How somebody cuts out a letter or a figure who has a small saw: three wide and five high. (The letters are those on the roofs, and those have not all of the figures.)
fn cut(ch: char) -> [u8; 5] {
    const FIGURES: [[u8; 5]; 10] = [[7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 3, 1, 7], [5, 5, 7, 1, 1], [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 1, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7]];
    if let Some(d) = ch.to_digit(10) {
        return FIGURES[d as usize];
    }
    let mut c = Canvas::new(3, 1, 5, 0);
    letters::write(&mut c, &ch.to_string(), 1, 0, 0, S, STONE, None);
    std::array::from_fn(|y| (0..3).fold(0, |v, x| v | ((c.get(x, 4 - y as i32, 0) == STONE) as u8) << (2 - x)))
}
/// Do such people have that, with so much money?
fn theirs(k: &Work, t: u16) -> bool {
    let d = &DEFS[t as usize];
    d.who >> k.o.culture & 1 == 1 && (d.tier.0..=d.tier.1).contains(&k.o.tier)
}
/// The first of these that they have, set down; or nothing.
fn set(k: &mut Work, of: &[u16], x: f32, y: f32, z: f32, dir: f32) {
    if let Some(t) = of.iter().copied().find(|t| theirs(k, *t)) { k.prop(t, x, y, z, dir) }
}

// ---------------------------------------------------------------- the street

/// What stops one in the street. There is a gate, and before it a porch of iron ribs, open at the sides, that one goes through as Jonah did. A spine runs along the ridge of it and
/// on up the wall, comes out again under the roof, and has a hook on the end. It is only a crane, and has been painted every other spring for sixty years.
fn street(k: &mut Work, q: &Plan, m: &Stuff) {
    let (t, kuro) = (k.o.tier, k.o.culture == 3);
    let [gate, _] = doors(q);
    let gx = gate as f32 + 0.5;
    let still = Motion::Still;
    // ---- iron up the wall behind it, and a light in that, to work by
    k.fill((gate - 1, 6, 2), (gate + 1, 13, 2), if kuro { STEEL_DARK } else if t == 0 { RUST_PLATE } else { RIVETED });
    for y in 7..=11 { k.put(gate, y, 2, if y % 2 == 1 { if kuro { NEON_BAR_WHITE } else { LAMP_WARM } } else if kuro { STEEL_DARK } else { RIVETED }) }
    // ---- at one's feet: a grating, and whatever comes up through it. The flue goes all the way down, and one sees the end of it; but not from below, for there it has been bricked up
    for x in gate - 2..=gate + 2 {
        for z in 0..=1 { k.put(x, 0, z, GRATE); k.put(x, -1, z, AIR) }
        k.put(x, -2, 0, HOT_STEEL);
        k.put(x, -2, 1, m.rib);
    }
    // ---- the porch
    let n = if t == 0 { 3 } else if t < 3 { 4 } else { 5 };
    let porch = |s: &mut Pen| {
        let (bone, tint, joint) = (s.s.bone, s.s.tint, s.s.joint);
        for i in 0..n {
            let z = 1.62 - 2.1 * i as f32 / (n - 1) as f32;
            for e in LR {
                // (somebody has backed a cart into one of them)
                let short = t == 0 && i == 1 && e > 0.0;
                let at = |x: f32, y: f32| [gx + e * x, y, z];
                if kuro {
                    s.horn(&[at(0.0, 6.55), at(1.75, 5.95), at(2.3, 4.6), at(2.3, 1.02)], &[0.10, 0.12, 0.12, 0.09], 4, "cladding_black", BARE);
                    s.lit(|s| s.bar(at(2.12, 4.4), at(2.12, 1.3), 0.035, "lamp_white", hx(0xD8E8F0)));
                } else {
                    let v = [at(0.0, 6.5), at(0.95, 6.5), at(1.85, 5.9), at(2.38, 4.7), at(2.42, 3.3), at(2.2, 2.0), at(2.02, 1.02)];
                    s.horn(if short { &v[..4] } else { &v }, &[0.15, 0.19, 0.20, 0.18, 0.15, 0.12, 0.09], 7, bone, tint);
                }
                if !short { s.slab([gx + e * 2.02 - 0.2, 1.0, z - 0.17], [gx + e * 2.02 + 0.2, 1.07, z + 0.17], joint, BARE) }
            }
        }
        let (a, b) = (s.at([gx, 6.62, 1.95]), s.at([gx, 6.78, -0.75]));
        s.m.spine(a, b, 6, 11.0, [0.0, 1.0, 0.0], 4.0, bone, tint);
        for e in LR { s.hose([gx + e * 0.3, 6.45, 1.9], [gx + e * 1.3, 5.9, -0.4], 0.35, 0.03) }
    };
    // ---- the crane
    draws(k, [gx, 10.4, 0.7], still, |s| {
        let (bone, tint) = (s.s.bone, s.s.tint);
        let (a, b, c) = (s.at([gx, 7.0, 1.72]), s.at([gx, 12.6, 1.66]), s.at([gx, 13.7, -1.45]));
        s.m.spine(a, b, 9, 14.0, [0.0, 0.0, -1.0], 3.0, bone, tint);
        s.m.spine(b, c, 7, 12.5, [0.0, 1.0, 0.0], 30.0, bone, tint);
        for e in LR {
            s.gut(&[[gx + e * 0.55, 7.4, 1.8], [gx + e * 0.7, 9.6, 1.55], [gx + e * 0.5, 12.2, 1.6], [gx + e * 0.34, 14.1, 0.5], [gx + e * 0.12, 13.9, -1.3]], 0.055, "windpipe", RUB);
            // what it is stayed with, from the wall
            s.bar([gx + e * 1.3, 12.9, 1.95], [gx + e * 0.2, 13.75, -1.2], 0.05, "steel_dark", BARE);
            s.slab([gx + e * 0.15 - 0.03, 13.15, -1.85], [gx + e * 0.15 + 0.03, 13.95, -1.25], "steel_dark", BARE);
        }
        let (a, b) = (s.at([gx - 0.1, 13.5, -1.55]), s.at([gx + 0.1, 13.5, -1.55]));
        s.m.round(a, b, 8.5, 8.5, 12, "brushed", BARE);
    });
    draws(k, [gx, 13.5, -1.8], Motion::Swing { axis: 0, far: 0.022, every: 8.5, late: 0.2 }, |s| {
        let y = 6.1;
        s.chain([gx, 13.5, -1.8], [gx, y, -1.8], 0.17);
        let c = s.at([gx, y - 0.1, -1.8]);
        s.m.lathe(c, [0.0, -1.0, 0.0], &[[0.0, -8.0], [6.0, -6.0], [8.0, 0.0], [6.0, 6.0], [2.6, 9.0]], 9, if kuro { "steel_dark" } else { "hazard" }, BARE);
        s.horn(&[[gx, y - 0.3, -1.8], [gx, y - 0.55, -1.8], [gx + 0.16, y - 0.86, -1.8], [gx + 0.02, y - 1.12, -1.8], [gx - 0.24, y - 1.02, -1.8], [gx - 0.31, y - 0.74, -1.8]], &[0.06, 0.06, 0.08, 0.08, 0.055, 0.012], 7, "brushed", BARE);
    });
    // ---- the gate. It is drawn up into the wall in the mornings, and one sees the ends of it; and there are teeth in the sill, that lie down for whoever goes in
    draws(k, [gx, 3.4, 0.8], still, |s| {
        porch(s);
        for i in 0..7 {
            let x = gx - 1.35 + i as f32 * 0.45;
            s.horn(&[[x, 5.0, 2.25], [x, 4.62, 2.25], [x, 4.32, 2.25]], &[0.05, 0.05, 0.004], 5, "steel_dark", BARE);
        }
        s.slab([gx - 1.5, 4.72, 2.2], [gx + 1.5, 4.8, 2.3], "steel_dark", BARE);
        let (a, b) = (s.at([gx - 1.45, 1.0, 1.98]), s.at([gx + 1.45, 1.0, 1.98]));
        s.m.teeth(a, b, 15, 4.6, 2.4, [0.0, 0.55, 1.0], "brushed", BARE);
        s.slab([gx - 0.62, 5.72, 1.9], [gx + 0.62, 6.24, 1.98], "ceramic", BARE);
        s.words(&format!("{:03}", 40 + m.dice), [gx, 5.98, 1.885], N, 0.34, hx(0x1C2430));
        // a ring in the wall on either side, as low as a hand hangs. (Over the one of them there will be the hours, and those are hung up by somebody else)
        for e in LR {
            let c = s.at([gx + e * 2.0, 1.86, 1.9]);
            for i in 0..8 {
                let a = [i, i + 1].map(|i| i as f32 * std::f32::consts::FRAC_PI_4).map(|a| [c[0] + a.sin() * 3.2, c[1] + a.cos() * 3.2, c[2]]);
                s.m.horn(&a, &[0.7], 5, "brushed", IVORY);
            }
        }
    });
    // (and the number has a lamp to itself, a step to the side of it, and that is on at noon as well. Who looks for the number does not have to look for anything else)
    if !kuro { lamps(k, &[((gate + 1, 5, 1), Lamp::Bulb([gx + 1.0, 6.42, 1.66]), true)]) }
    // ---- what one gets for them. That is the cleanest thing in the whole street
    let bx = q.split as f32 - 2.0;
    prices(k, bx, q, m);
    // ---- the lift for goods, up to a shutter on the first floor: with somebody for a counterweight
    let a = if q.w > 30 { 2 } else { 1 };
    let lx = a as f32 + 1.0;
    let wx = if q.w > 30 { 1.16 } else { 0.42 };
    k.fill((a - 1, UP, 1), (a + 2, UP, 1), AIR);
    k.fill((a, UP + 1, 2), (a + 1, UP + 3, 2), if t == 0 { ROLLER_TAGGED } else { ROLLER });
    k.fill((a, UP, 2), (a + 1, UP, 2), HAZARD);
    draws(k, [lx, 6.0, -0.2], still, |s| {
        let (plate, coat) = (s.s.joint, BARE);
        for e in LR {
            let (a, b) = (s.at([lx + e * 1.14, 1.0, 1.0]), s.at([lx + e * 1.14, 12.0, 1.0]));
            s.m.truss(a, b, 7.0, 1.7, plate, coat);
            s.slab([lx + e * 1.14 - 0.2, 1.0, 0.8], [lx + e * 1.14 + 0.2, 1.1, 1.2], "concrete", BARE);
            s.bar([lx + e * 1.14, 11.4, 1.0], [lx + e * 1.14, 12.2, 2.0], 0.07, plate, coat);
        }
        let (a, b) = (s.at([lx - 1.3, 12.0, 1.0]), s.at([lx + 1.3, 12.0, 1.0]));
        s.m.truss(a, b, 8.0, 1.7, plate, coat);
        let (a, b) = (s.at([lx - 0.07, 11.66, 1.0]), s.at([lx + 0.07, 11.66, 1.0]));
        s.m.round(a, b, 9.0, 9.0, 12, "brushed", BARE);
        s.card([lx, 11.99, 0.86], N, (1.0, 0.3), "ceramic", BARE);
        s.words("GOODS", [lx, 11.99, 0.85], N, 0.19, hx(0x1C2430));
        // (what holds the balance to it goes up and down beside it on a chain. One was at hand)
        s.bar([wx, 1.1, 1.15], [wx, 11.94, 1.15], 0.035, "steel_dark", BARE);
        s.bar([wx, 11.94, 1.15], [lx, 11.94, 1.0], 0.035, "steel_dark", BARE);
        s.slab([wx - 0.24, 1.0, 0.92], [wx + 0.24, 1.14, 1.38], "concrete", BARE);
    });
    let every = 52.0;
    let mut b = vec![];
    for x in 0..=1i16 {
        b.push(([x, 0, 0], st(TREAD_PLATE, shape::CARPET)));
        b.push(([x, 2, 0], st(m.beam, shape::SLAB)));
        for y in 0..=1i16 { b.push(([x, y, 0], st(BARS, shape::PLATE_L + if x == 0 { 2 } else { 1 }))) }
    }
    let goods: &[(u16, [f32; 3], f32)] = &[(p::PART_BIN, [-0.36, 0.08, 0.02], 0.0), (p::CRATE_S, [0.62, 0.08, 0.05], 0.3)];
    k.carry(v(lx, 1.02, 1.0), Motion::Slide { axis: 1, far: UP as f32 - 1.0, every, rest: 0.22, late: 0.35 }, b.into_iter().map(|([x, y, z], s)| ([x - 1, y, z], s)).collect(), goods);
    k.carry(v(wx, 10.4, 1.15), Motion::Slide { axis: 4, far: UP as f32 - 1.0, every, rest: 0.22, late: 0.35 }, vec![], &[(p::SCRAP_BALE, [0.0, -0.4, 0.0], 1.0)]);
    // ---- the name over it. (Whoever has the place writes that there themselves.) Under it what they do; over the other door what one gets there; and under the prices something to sit on, for whoever is
    // not sure yet, as long as anybody still troubled about those. Somebody has left their case
    let mid = q.split - 2;
    for x in mid - 2..=mid + 2 { for y in [6, 7] { k.put(x, y, 1, st(CLAD_BLACK, shape::PANEL + S as u16)) } }
    k.sign(mid, 7, 1, N);
    if !kuro && t < 4 { k.prop(p::BENCH, bx + 0.2, 1.0, 1.62, 0.0) }
    k.prop(p::TRUNK, bx + 1.62, 1.0, 1.6, 0.15);
    // (up over the abattoir somebody grows geraniums)
    if !kuro && t > 0 {
        let x = q.split + 7;
        for x in [x, x + 1] { k.put(x, UP + 1, 1, st(FLOWER_BOX, shape::PANEL + S as u16)) }
    }
}
/// The board with the prices: a figure to a line, so that nobody has to be able to read. It is wiped every morning.
fn prices(k: &mut Work, x: f32, q: &Plan, m: &Stuff) {
    const SHOWN: [[u8; 9]; 5] = [
        [0b0011100, 0b0011100, 0b0111110, 0b1011101, 0b1011101, 0b0011100, 0b0010100, 0b0010100, 0b0110110],
        [0b0111110, 0b1111111, 0b1011101, 0b1111111, 0b1111111, 0b1100011, 0b0111110, 0b0011100, 0b0011100],
        [0b1110000, 0b1111000, 0b0111000, 0b0011100, 0b0001110, 0b0000111, 0b0000111, 0b0001111, 0b0001010],
        [0b0111100, 0b0111100, 0b0111000, 0b0111000, 0b0011000, 0b0011000, 0b0011000, 0b0011110, 0b0011111],
        [0b0011100, 0b0100010, 0b0100010, 0b0111110, 0b1111111, 0b1111111, 0b1111111, 0b1111111, 0b1111111],
    ];
    let d = m.dice;
    let costs = [180 + d % 9 * 10, 60 + d % 5 * 5, 24 + d % 7, 28 + d % 7, 2];
    let kuro = k.o.culture == 3;
    draws(k, [x, 3.1, 1.2], Motion::Still, |s| {
        // (black letters on something that shines; or, with the others, letters that shine on something black)
        let ink = if kuro { hx(0xE8F0F8) } else { hx(0x141C2C) };
        s.slab([x - 1.8, 1.92, 1.93], [x + 1.8, 4.72, 2.0], "brushed", BARE);
        if kuro { s.card([x, 3.32, 1.925], N, (3.44, 2.64), "cladding_black", BARE) } else { s.lit(|s| s.card([x, 3.32, 1.925], N, (3.44, 2.64), "ceramic", hx(0xD8D8D0))) }
        s.m.glow = kuro;
        for (i, (f, n)) in SHOWN.iter().zip(costs).enumerate() {
            let y = 4.34 - 0.5 * i as f32;
            s.stencil(f, 7, [x + 1.3, y, 1.915], N, 0.046, ink);
            s.words(&n.to_string(), [x - 0.95, y, 1.915], N, 0.28, if i == 0 { hx(0xA02A20) } else { ink });
            // (dots, for the eye to go along)
            for k in 0..9 { s.card([x + 0.86 - k as f32 * 0.14, y - 0.12, 1.918], N, (0.028, 0.028), "plaster_white", ink) }
            if i > 0 { s.card([x, y + 0.25, 1.92], N, (3.2, 0.012), "plaster_white", ink) }
        }
        s.words("WE COLLECT", [x + 0.5, 6.5, 1.49], N, 0.42, if kuro { ink } else { hx(0xE8E0D0) });
        let door = doors(q)[1] as f32 + 0.5;
        // (with the others the light runs along over it, and so it hangs under that)
        let y = if kuro { 5.17 } else { 5.48 };
        s.slab([door - 2.4, y - if kuro { 0.3 } else { 0.36 }, 1.86], [door + 2.4, y + if kuro { 0.3 } else { 0.36 }, 1.98], if kuro { "cladding_black" } else { "dark_planks" }, BARE);
        s.words("SPARE PARTS", [door, y, 1.85], N, if kuro { 0.36 } else { 0.42 }, if kuro { ink } else { hx(0xE8D8B0) });
        s.m.glow = false;
        // (whoever has no money for a new pane has got tape. One of them has gone altogether)
        if s.s.tier == 0 {
            let (a, b) = (q.split as f32 + 1.0, q.split as f32 + 11.0);
            for (n, at) in [[a + 1.3, 3.5, 2.23], [b + 0.8, 4.2, 2.23]].into_iter().enumerate() { s.cracked(at, n as i64) }
            s.card([a + 3.5, 4.5, 2.235], N, (1.0, 1.0), "plaster_cream", hx(0xC8A880));
            for (x, y, w, h) in [(0.0, 0.49, 1.08, 0.07), (0.0, -0.49, 1.08, 0.07), (0.49, 0.0, 0.07, 1.04), (-0.49, 0.0, 0.07, 1.04)] { s.card([a + 3.5 + x, 4.5 + y, 2.23], N, (w, h), "plaster_cream", BARE) }
        }
    });
}

// ---------------------------------------------------------------- the hall

/// Where one hands them over. It is an office like any other: somebody has to sit in it all day, and has made the best of that. Whatever is said over that counter (`life::gloat`) is here to be
/// seen: the plant by which people say goodbye, a box for the reason, a line on the floor, the bell; the coats; and a shelf with what was in the pockets. And behind whoever sits there, and has long stopped
/// turning round, there is the window.
fn intake(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let gate = doors(q)[0];
    let (gx, cx, sx) = (gate as f32 + 0.5, gate as f32 + 3.0, q.split as f32);
    let still = Motion::Still;
    let Coat { wall: paint, laid, .. } = coat(k, m);
    let dark = matches!(laid, HERRING_DARK | TILE_TERRACOTTA);
    // ---- those who wait. One takes a seat, and puts one's hands in one's lap. No two of the chairs have come from the same place. (On the last of the purses nobody waits for long enough to sit down; and the others do not hold with sitting)
    let odd: [&[u16]; 5] = [&[p::LADDERBACK, p::THREE_LEGGED, p::LOG_SEAT, p::CARVED_CHAIR], &[p::CHAIR, p::STOOL], &[p::STOOL], &[p::OFFICE_CHAIR, p::CHAIR, p::STOOL], &[p::CHAIR, p::STOOL]];
    let seats: &[(f32, f32, f32)] = if big { &[(2.62, 3.44, 2.0), (3.26, 3.36, 2.1), (3.86, 3.42, 1.9), (4.6, 3.46, 2.04), (1.46, 6.16, 1.0)] } else { &[(2.42, 3.4, 2.0), (1.42, 6.9, 1.0), (1.37, 4.36, 1.0)] };
    if t < 4 && !kuro { for (i, (x, z, d)) in seats.iter().enumerate() { set(k, odd[i], *x, 1.0, *z, *d) } }
    if !kuro { k.prop(p::VENDING, 1.58, 1.0, 3.56, 2.0) }
    let (x, z, _) = seats[1];
    if t < 4 && !kuro { k.prop(p::NEWSPAPER, x, 1.0 + if big { 0.47 } else { 0.55 }, z, 0.7) }
    // ---- the plant. Those who come here for the last time stand about it, and so its leaves are worn on the one side
    // (and they put down what they have on them, and then go without it)
    let foot = if t >= 3 { 1.0 } else { 1.41 };
    if t < 3 { k.prop(p::LOW_TABLE, sx - 0.68, 1.0, 3.5, 0.0) }
    set(k, &[p::REED_URN, p::ORANGE_TREE, p::POT_PLANT], sx - 0.62, foot, 3.6, 2.0);
    let at = sx - if big { 2.5 } else { 2.02 };
    if t < 4 && !kuro { k.prop(p::BENCH, at, 1.0, 3.42, 2.0) }
    set(k, &[p::VASE, p::WEED_TIN], sx - 1.5, 1.0, 4.12, 0.4);
    set(k, &[p::LOCKET, p::LOCK_OF_HAIR, p::LUCKY_COIN, p::MINIATURE, p::MUSIC_BOX], sx - if t < 3 { 1.13 } else { 1.02 }, foot, if t < 3 { 3.36 } else { 4.2 }, 0.8);
    k.prop(p::LETTER, sx - 0.4, foot, if t < 3 { 3.7 } else { 4.35 }, 0.3);
    // ---- whatever is handed in without anybody round it is weighed over there, by the mouth it goes into
    k.prop(p::PART_SCALE, 1.72, 1.0, if big { 9.86 } else { 5.6 }, 1.0);
    // ---- the counter: two windows, and only the one of them is open
    let front = if kuro { CLAD_WHITE } else if t >= 3 { PANEL_OAK } else if t == 2 { BATTEN_DARK } else { SIDING_GREEN };
    for x in cx as i32 + 2..q.split { k.put(x, 1, 7, front) }
    k.prop(p::LEDGER, cx + 1.36, 1.95, 7.62, 0.08);
    set(k, &[p::HAND_BELL, p::WATERING_CAN], cx + 1.12, 1.95, 7.2, 0.0);
    k.prop(p::HOURS_CARD, cx + 1.72, 1.96, 7.06, 0.0);
    if t < 4 && !kuro { set(k, &[p::OFFICE_CHAIR, p::CHAIR, p::STOOL], cx + 2.75, 1.0, 8.4, 0.25) }
    // ---- behind it the window, and before the window a sill as deep as an arm is long, for the coffee, the wireless and the cups. They go by over the cups. (The files have been put against the side wall,
    // under the shelf. They stood before the glass until somebody came who would sooner see it than hear it)
    let sill = if big { cx as i32 } else { cx as i32 + 1 };
    for x in sill..q.split { k.put(x, 1, 12, st(front, shape::PANEL + S as u16)) }
    let s0 = sill as f32;
    set(k, &[p::COFFEE_MACHINE, p::KETTLE], sx - 1.62, 2.0, 12.74, 0.0);
    if t < 4 {
        let (a, b) = if big { (0.62, 1.3) } else { (0.3, 0.74) };
        set(k, &[p::MUG, p::TEACUP], s0 + a, 2.0, 12.72, 0.5);
        set(k, &[p::PAPER_CUP, p::BLACK_CAN, p::MUG, p::GILT_COFFEE], s0 + b, 2.0, 12.7, 2.2);
        k.prop(p::RADIO, sx - 0.78, 2.0, 12.76, 0.12);
    }
    for i in 0..3 { k.prop(p::FILES, sx - 0.54, 1.0, 8.3 + 0.55 * i as f32, 3.0) }
    set(k, &[p::COAT_RACK], sx - 0.42, 1.0, 11.82, 3.0);
    set(k, &[p::PAPER_BASKET, p::TRASH], cx + 1.9, 1.0, 8.75, 0.0);
    // ---- on the wall beside it: the clock, and a shelf with what they had in their pockets. All of it has a number, and can be asked for
    k.prop(p::CLOCK, sx - 0.2, 3.62, 8.75, 3.0);
    let wall = sx - 0.32;
    let kept: [&[u16]; 9] = [
        &[p::DIARY, p::ALMANAC, p::OLD_PAPERS, p::ATLAS, p::BOOK], &[p::LOCKET, p::LUCKY_COIN, p::LOCK_OF_HAIR, p::MINIATURE], &[p::RAG_DOLL, p::TIN_SOLDIERS, p::TOY], &[p::LETTER], &[p::RAZOR, p::COMB, p::HAIRBRUSH, p::SCENT],
        &[p::HANDHELD, p::KNUCKLEBONES], &[p::BRIAR, p::CLAY_PIPE, p::SNUFFBOX, p::CIGARS], &[p::CARDS, p::DICE_CUP, p::KNUCKLEBONES, p::MUSIC_BOX, p::DATA_SLATE], &[p::PHONE, p::LUCKY_COIN],
    ];
    let place = |i: usize| (if i < 5 { 2.45 } else { 3.06 }, if i < 5 { 7.98 + 0.38 * i as f32 } else { 8.06 + 0.46 * (i - 5) as f32 });
    for (i, of) in kept.into_iter().enumerate() {
        let (y, z) = place(i);
        set(k, of, wall, y, z, 3.0 + [0.1, -0.15, 0.0, 0.3, 0.0][i % 5]);
    }
    let shelf = |s: &mut Pen| {
        for y in [2.45, 3.06] {
            s.slab([sx - 0.5, y - 0.04, 7.72], [sx - 0.125, y, 9.72], "spruce_planks", BARE);
            for z in [7.9, 9.5] { s.bar([sx - 0.45, y - 0.04, z], [sx - 0.14, y - 0.24, z], 0.025, "steel_dark", BARE) }
        }
        for i in 0..9 {
            let (y, z) = place(i);
            // (a ticket to each of them, on a bit of string)
            s.bar([sx - 0.505, y + 0.01, z + 0.06], [sx - 0.515, y - 0.07, z + 0.06], 0.006, "rope", BARE);
            s.card([sx - 0.52, y - 0.12, z + 0.06], W, (0.15, 0.1), "paper", BARE);
            s.words(&format!("{}", 104 + i as i32 * 37 + m.dice % 90), [sx - 0.53, y - 0.12, z + 0.06], W, 0.05, hx(0x9A2A22));
        }
        // whoever sits here has a child, and the child has been told what she does. (With the others nothing may be hung up; and if one works for that sort of house, one does not say where)
        if kuro || t == 4 { return }
        let (y, z) = (3.36, 10.05);
        s.card([sx - 0.15, y, z], W, (0.72, 0.52), "milk", BARE);
        for (dz, high, c) in [(-0.2, 0.034, 0xC0503A), (0.03, 0.022, 0x3A5A9A), (0.21, 0.034, 0x6A6A72)] {
            s.stencil(&[0b0011100, 0b0011100, 0b0111110, 0b1011101, 0b0011100, 0b0010100, 0b0110110], 7, [sx - 0.16, y - 0.14 + high * 3.0, z + dz], W, high, hx(c));
        }
        s.stencil(&[0b010, 0b111, 0b010], 3, [sx - 0.16, y + 0.17, z - 0.27], W, 0.035, hx(0xE0B030));
    };
    // ---- the frame over the counter, and what is written on it. There is glass only as high as it takes to keep the papers from blowing off
    let plain = if kuro { "cladding_black" } else if t < 2 { "grey_planks" } else { "dark_planks" };
    draws(k, [(cx + sx) * 0.5, 2.9, 8.2], still, |s| {
        shelf(s);
        let iron = if s.s.tier >= 3 && !s.s.kuro { "brass" } else { "steel_dark" };
        for x in [cx + 0.04, cx + 2.0, sx - 0.17] { s.slab([x - 0.035, 1.9, 7.42], [x + 0.035, 4.1, 7.49], iron, BARE) }
        s.slab([cx, 3.5, 7.4], [sx - 0.13, 4.08, 7.52], plain, BARE);
        for (a, b) in [(cx + 0.08, cx + 0.72), (cx + 1.42, cx + 1.96)] {
            s.sheet([[b, 2.32, 7.45], [b, 2.0, 7.45], [a, 2.0, 7.45], [a, 2.32, 7.45]], "glass_frost", hx(0xB8C0B8));
            s.bar([a, 2.34, 7.45], [b, 2.34, 7.45], 0.025, iron, BARE);
        }
        // the other window. There used to be two of them on. Now a card stands there, and whoever waits can see past it
        let x = (cx + 2.0 + sx) * 0.5;
        s.sheet([[x + 0.24, 2.3, 7.3], [x + 0.24, 2.0, 7.18], [x - 0.24, 2.0, 7.18], [x - 0.24, 2.3, 7.3]], "paper", BARE);
        s.sheet([[x - 0.24, 2.3, 7.3], [x - 0.24, 2.0, 7.42], [x + 0.24, 2.0, 7.42], [x + 0.24, 2.3, 7.3]], "paper", hx(0xC8C4B8));
        s.words("CLOSED", [x, 2.15, 7.225], N, 0.085, hx(0x9A2A22));
        s.words("2", [(cx + 2.0 + sx) * 0.5, 3.79, 7.39], N, 0.3, if s.s.kuro { hx(0x586068) } else { hx(0xB8AC90) });
        // whose turn it is
        s.slab([cx + 0.42, 3.6, 7.3], [cx + 1.6, 3.99, 7.42], "cladding_black", BARE);
        let c = if s.s.kuro { hx(0x60F0FF) } else { hx(0xFF5030) };
        s.lit(|s| s.words(&format!("{:03}", 7 + m.dice % 60), [cx + 1.0, 3.795, 7.29], N, 0.25, c));
        for x in [cx + 0.7, cx + 1.3] { s.bar([x, 4.08, 7.46], [x, 6.8, 7.46], 0.03, "steel_dark", BARE) }
        // the bell goes when it is their turn. It is worked from behind
        let x = cx - 0.62;
        s.bar([x, 5.3, 7.3], [x, 6.8, 7.3], 0.05, "steel_dark", BARE);
        let c = s.at([x, 4.72, 7.3]);
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[9.4, -0.6], [10.6, 0.0], [8.6, 3.4], [7.0, 9.0], [6.2, 13.0], [3.6, 16.6], [0.0, 18.0]], 12, if s.s.kuro { "steel_dark" } else { "brass" }, BARE);
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, 14.0], [5.4, 12.0], [6.4, 8.0], [9.4, -0.6]], 12, "cast_black", BARE);
        s.horn(&[[x, 5.1, 7.3], [x, 4.8, 7.3], [x, 4.62, 7.3]], &[0.02, 0.05, 0.075], 6, "steel_dark", BARE);
        s.gut(&[[x, 4.62, 7.3], [x + 0.25, 4.1, 7.45], [x + 0.6, 3.1, 7.7], [x + 0.72, 2.2, 7.8]], 0.014, "rope", BARE);
        // what is let fall over the edge of a desk by somebody who writes all day: forms, and the last of them half off it
        for i in 0..5 { let d = i as f32 * 0.02; s.slab([cx + 0.34 + d, 1.95 + 0.012 * i as f32, 7.3 + d * 0.6], [cx + 0.62 + d, 1.96 + 0.012 * i as f32, 7.7 + d * 0.6], "paper", BARE) }
    });
    // ---- on the floor: where to stand, and for how many that is; and how they go. From the gate to the line, and from there to the counter; and past the scales to the door at the back there goes one as well,
    // and it does not come back
    let back = q.wx.0 as f32 - 2.0;
    let gone = |s: &mut Pen| {
        let ways: [&[[f32; 2]]; 3] = [&[[gx, 3.3], [gx - 0.1, 4.4], [gx + 0.1, 5.4], [gx, 6.0]], &[[gx + 0.4, 5.5], [cx - 0.6, 5.5], [cx + 0.7, 6.2], [cx + 0.8, 6.6]], &[[gx + 0.8, 6.0], [cx - 0.5, 7.4], [cx - 0.55, 9.4], [back + 1.0, 11.4], [back + 1.0, 12.8]]];
        for (n, way) in ways.into_iter().enumerate() {
            let wide = if n == 2 { 0.3 } else { 0.5 };
            // (with the others, and wherever there is somebody for it, it is wiped every evening, all but the last of it, for that does not come off)
            if !kuro && t < 4 { s.worn(way, 1.003 + 0.0012 * n as f32, wide, dark, n as i64) }
        }
        // (two lines go with the last of them, as heels make them)
        for e in LR { for v in ways[2].windows(2).skip(1) { s.bar([v[0][0] + e * 0.09, 1.012, v[0][1]], [v[1][0] + e * 0.09, 1.012, v[1][1]], 0.02, "rubber", RUB) } }
    };
    let line = |s: &mut Pen| {
        let ink = if s.s.kuro { hx(0xE8ECF0) } else { hx(0xD8A820) };
        for i in 0..14i32 {
            // (it is worn away in the middle, and has been painted again at the ends)
            let (x, off) = (gx - 1.63 + i as f32 * 0.25, (i - 6).abs() as f32 / 7.0);
            s.card([x, 1.012, 6.5], 4, (0.245, 0.05 + 0.05 * off), "plaster_white", ink.scale(0.72 + 0.28 * off));
        }
        // (beyond it, for before it there lies the first of the marks)
        s.words("ONE AT A TIME", [gx, 1.012, 6.86], 4, 0.21, ink.scale(if s.s.kuro { 0.9 } else { 0.7 }));
    };
    // ---- the wall to the street: a slope to write at, with a pencil on a chain; the box for the reason; and what one is asked not to do
    let (a, b) = (cx - 0.35, cx + if big { 1.35 } else { 0.55 });
    let slope = |s: &mut Pen| {
        let mid = (a + b) * 0.5;
        s.sheet([[b, 2.22, 3.14], [b, 2.0, 3.6], [a, 2.0, 3.6], [a, 2.22, 3.14]], if s.s.kuro { "steel_dark" } else { "oak_planks" }, BARE);
        s.slab([a, 1.96, 3.58], [b, 2.03, 3.63], if s.s.kuro { "steel_dark" } else { "oak_planks" }, BARE);
        for x in [a + 0.12, b - 0.12] { s.bar([x, 1.98, 3.5], [x, 1.55, 3.14], 0.04, "steel_dark", BARE) }
        for (i, x) in [mid - 0.32, mid + 0.18].into_iter().enumerate() {
            let y = |z: f32| 2.225 - (z - 3.14) * 0.478;
            for n in 0..3 { let d = n as f32 * 0.006; s.sheet([[x + 0.13 + d, y(3.2) + d, 3.2], [x + 0.13, y(3.52) + d, 3.52], [x - 0.13, y(3.52) + d, 3.52], [x - 0.13 + d, y(3.2) + d, 3.2]], if i == 0 { "ledger_page" } else { "paper" }, BARE) }
        }
        s.hose([mid + 0.5, 2.2, 3.17], [mid + 0.36, 2.08, 3.48], 0.07, 0.006);
        s.bar([mid + 0.36, 2.08, 3.48], [mid + 0.42, 2.1, 3.32], 0.014, "lamp_warm", hx(0xC89030));
        // no parcels: everybody would be only too glad to be rid of them
        s.slab([mid - 0.4, 2.75, 3.13], [mid + 0.4, 3.55, 3.15], "ceramic", BARE);
        s.stencil(&[0b0011100, 0b0101010, 0b1111111, 0b1001001, 0b1001001, 0b1111111, 0b1001001, 0b1111111], 7, [mid, 3.15, 3.16], S, 0.075, hx(0x28303C));
        for i in 0..7 { s.card([mid + 0.27 - 0.09 * i as f32, 2.88 + 0.09 * i as f32, 3.17], S, (0.1, 0.1), "plaster_white", hx(0xC03428)) }
    };
    k.prop(p::BILL, b + 0.42, 2.5, 3.15, 2.0);
    k.prop(p::MAILBOX, b + 0.4, 1.0, 3.34, 2.0);
    // ---- the coats, under the stairs. People do not think. And then they do not come back for them either. They have been pushed together at the one end, to make room, and there are two on the floor
    let coats = |s: &mut Pen| {
        let (a, b, z) = (3.1, 6.5, 12.36);
        for x in [a, b] { s.bar([x, 1.04, z], [x, 2.56, z], 0.045, "brushed", BARE); s.bar([x, 1.03, z - 0.24], [x, 1.03, z + 0.24], 0.05, "brushed", BARE) }
        s.bar([a, 2.56, z], [b, 2.56, z], 0.045, "brushed", BARE);
        let mut x = b - 0.16;
        for i in 0..13i64 {
            let h = |k: i64| hash01(0xC0A9, &[i, k, m.dice as i64]);
            let c = [0x5A6070, 0x6E6862, 0x84705C, 0x465068, 0x8A867E, 0x5E4E42, 0x666C74][(h(0) * 7.0) as usize % 7];
            // (one of them is quite small)
            let (long, broad) = if i == 5 { (0.56, 0.26) } else { (0.86 + 0.42 * h(1), 0.38 + 0.08 * h(2)) };
            s.coat([x, 2.5, z + 0.05 * (h(3) - 0.5)], 1.571 + 0.35 * (h(4) - 0.5), long, broad, ["cloth", "cloth_twill", "cloth_rib"][(h(5) * 3.0) as usize % 3], hx(if kuro { [0x44464E, 0x5A5C64, 0x3A3C42][i as usize % 3] } else { c }));
            x -= if kuro || t == 4 { 0.24 } else { 0.115 + 0.05 * h(6) + if i > 9 { 0.3 } else { 0.0 } };
        }
        for (i, x) in [a + 0.3, a + 0.52, a + 0.6].into_iter().enumerate() { let d = 0.03 * i as f32; s.gut(&[[x, 2.58, z], [x, 2.47, z], [x + 0.03, 2.38, z - 0.2 - d], [x, 2.37, z], [x + 0.03, 2.38, z + 0.2 + d]], 0.012, "steel_dark", BARE) }
        // (where it is swept every evening they have been picked up, and nobody has asked whose they were)
        if kuro || t == 4 { return }
        s.fallen([4.75, 1.0, 11.7], -1.9, 1.0, "cloth_twill", hx(0x7A7468));
        s.fallen([3.6, 1.0, 11.95], 0.7, 0.56, "cloth", hx(0x5A6A8A));
    };
    // ---- the upper half of the walls: where there was a picture; what came through in the one corner, the winter that the pipe went; and a thing that is hot, with a chair before it that has been sat through
    let walls = |s: &mut Pen| {
        if !kuro && t < 4 {
            let (paint, dust) = if paint == PLASTER_GREEN { ("plaster_green", 0x8A9070) } else { ("plaster_cream", 0xA89878) };
            for (z, w) in [(5.3f32, 0.9f32), (6.7, 0.6)] {
                s.card([1.13, 4.2, z], E, (w + 0.07, w * 1.2 + 0.07), paint, hx(dust));
                s.card([1.137, 4.2, z], E, (w, w * 1.2), paint, BARE);
                s.bar([1.13, 4.2 + w * 0.64, z], [1.17, 4.21 + w * 0.64, z], 0.02, "steel_dark", BARE);
            }
            // (water leaves a line where it has got to; and what is inside of that line dries)
            for (u, (r, c)) in [(1.0f32, hx(0x2E1E0A)), (0.92, hx(0xCCC0A0))].into_iter().enumerate() {
                let up = 0.006 * u as f32;
                for (i, (y, z, w)) in [(5.9f32, 11.5f32, 1.5f32), (4.6, 12.2, 0.9)].into_iter().enumerate() { s.blot([1.128 + up + 0.002 * i as f32, y, z], E, w * r, 7 + i as i64, "steam", c) }
                s.blot([1.7, 5.9, 12.872 - up], N, 1.05 * r, 17, "steam", c);
            }
        }
        let (z0, n) = (if big { 4.76 } else { 7.7 - 0.3 }, 9);
        if big {
            for i in 0..n { let z = z0 + 0.11 * i as f32; s.horn(&[[1.26, 1.16, z], [1.26, 1.2, z], [1.26, 1.72, z], [1.26, 1.76, z]], &[0.03, 0.05, 0.05, 0.03], 5, if kuro { "steel_dark" } else { "ceramic" }, if kuro { BARE } else { hx(0xB8B0A0) }) }
            s.gut(&[[1.26, 1.2, z0 + 0.95], [1.24, 1.14, z0 + 1.1], [1.2, 1.1, z0 + 1.2], [1.18, 6.6, z0 + 1.22]], 0.028, if kuro { "steel_dark" } else { "copper" }, BARE);
            if t < 4 && !kuro { s.blot([1.47, 1.5, 6.16], 4, 0.13, 3, "cladding_black", hx(0x3A302A)); for i in 0..3 { s.bar([1.42 + 0.05 * i as f32, 1.5, 6.1], [1.4 + 0.07 * i as f32, 1.4, 6.22], 0.012, "sackcloth", BARE) } }
        }
        // (whoever does not get a chair has got something to lean on)
        if t == 4 || kuro { s.bar([2.2, 1.9, 3.3], [5.2, 1.9, 3.3], 0.09, if kuro { "steel_dark" } else { "brass" }, BARE); for x in [2.5, 3.7, 4.9] { s.bar([x, 1.9, 3.3], [x, 1.9, 3.1], 0.05, "steel_dark", BARE) } }
    };
    // ---- over the gate, for whoever goes out by it; and a number, for whoever comes in
    draws(k, [gx - 2.4, 2.8, 5.4], still, |s| {
        gone(s); line(s); slope(s); coats(s); walls(s);
        s.slab([gx - 1.5, 5.12, 3.13], [gx + 1.5, 5.62, 3.17], if s.s.kuro { "cladding_black" } else { "ceramic" }, BARE);
        let ink = if s.s.kuro { hx(0xE8F0F8) } else { hx(0x28303C) };
        s.words("THANK YOU", [gx, 5.37, 3.18], S, 0.27, ink);
        let x = gx + 1.95;
        s.slab([x - 0.02, 1.0, 3.5], [x + 0.02, 2.0, 3.54], "steel_dark", BARE);
        s.slab([x - 0.14, 1.0, 3.38], [x + 0.14, 1.03, 3.66], "steel_dark", BARE);
        s.slab([x - 0.13, 2.0, 3.44], [x + 0.13, 2.3, 3.62], "plastic", hx(0xB83028));
        s.sheet([[x - 0.125, 2.06, 3.5], [x - 0.3, 2.0, 3.5], [x - 0.3, 2.0, 3.58], [x - 0.125, 2.06, 3.58]], "paper", BARE);
    });
    // ---- the glass itself. The blinds have been pulled up: nobody troubles to let them down any more. One of them hangs askew; and the cords are black, from hands. There is some dirt on the other side of it,
    // about as high as a hand is when somebody hangs there; and strips before the way through, for the smell
    let panes = if big { vec![(cx + 0.02, cx + 2.84, 0.0f32), (cx + 2.9, cx + 5.98, 0.5)] } else { vec![(cx + 1.02, cx + 3.98, 0.36)] };
    draws(k, [cx, 3.6, 11.4], still, |s| {
        for (a, b, skew) in &panes {
            let (a, b, skew) = (*a, *b, *skew);
            let tin = if s.s.kuro { hx(0x585E66) } else { hx(0xB8B098) };
            for i in 0..11 {
                let u = i as f32 / 10.0;
                let (l, r) = (5.9 - 0.36 * u, 5.9 - (0.36 + skew) * u);
                s.sheet([[b, l, 12.78 - 0.02 * (i % 2) as f32], [b, l - 0.035, 12.88], [a, r - 0.035, 12.88], [a, r, 12.78 - 0.02 * (i % 2) as f32]], "tin", tin.scale(0.86 + 0.14 * (i % 2) as f32));
            }
            s.slab([a, 5.9, 12.76], [b, 5.97, 12.9], if s.s.kuro { "steel_dark" } else { "grey_planks" }, BARE);
            s.bar([b - 0.12, 5.9, 12.75], [b - 0.12, 3.1, 12.75], 0.012, "rope", BARE);
            s.bar([b - 0.12, 3.6, 12.75], [b - 0.12, 3.0, 12.75], 0.018, "rubber", RUB);
            s.horn(&[[b - 0.12, 3.02, 12.75], [b - 0.12, 2.92, 12.75]], &[0.014, 0.03], 6, "rubber", RUB);
            // (what holds the panes; and as far up as they get, on the far side, the marks of it)
            for x in 0..=((b - a) as i32 + 1) { s.bar([a + x as f32 - 0.02, 2.0, 13.5], [a + x as f32 - 0.02, 6.0, 13.5], 0.05, "steel_dark", BARE) }
            for i in 0..((b - a) * 5.0) as i64 {
                let h = |k: i64| hash01(0x4A4D, &[i, k, m.dice as i64, a as i64]);
                let (x, y, l) = (a + 0.1 + (b - a - 0.4) * h(0), 2.5 + 0.62 * h(1), 0.1 + 0.34 * h(2));
                for j in 0..4 { s.bar([x + 0.028 * j as f32, y + 0.03 * (j == 1 || j == 2) as i32 as f32, 13.78], [x + 0.028 * j as f32 - 0.16 * (h(3) - 0.2), y - l * (0.6 + 0.4 * h(4 + j)), 13.78], 0.014, "steam", hx(0x6A5A48)) }
            }
        }
        let back = q.wx.0 as f32 - 3.0;
        for i in 0..9 {
            let x = back + 0.02 + i as f32 * 0.22;
            let (z, push) = (13.4 + 0.1 * (i % 2) as f32, if (3..=4).contains(&i) { 0.55 } else { 0.0 });
            let c = if s.s.kuro { hx(0xB8C4CC) } else { hx(0xD8CCAC) };
            s.sheet([[x + 0.25, 4.98, z], [x + 0.25, 3.0, z + push * 0.4], [x, 3.0, z + push * 0.4], [x, 4.98, z]], "glass_frost", c);
            s.sheet([[x + 0.25, 3.0, z + push * 0.4], [x + 0.25, 1.12, z + push], [x, 1.12, z + push], [x, 3.0, z + push * 0.4]], "glass_frost", c.scale(0.8));
        }
        s.words("STAFF", [back + 1.0, 5.5, 12.97], N, 0.42, if s.s.kuro { hx(0xC8D0D8) } else { hx(0xD8CCB0) });
    });
}

// ---------------------------------------------------------------- the shop

/// What is left of other people's. The butcher's part of it is by the door, where it smells least; the pawnbroker's is up on a shelf; and at the back there is a mirror, for trying things on.
fn shop(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let (s0, w, door) = (q.split as f32, q.w as f32, doors(q)[1] as f32 + 0.5);
    let still = Motion::Still;
    let (cx, dark) = (q.split + 2, matches!(coat(k, m).laid, HERRING_DARK | TILE_TERRACOTTA));
    let c0 = cx as f32;
    k.prop(p::WANTED_BOARD, s0 + 1.3, 1.0, 9.8, 1.0);
    k.prop(p::ARM_RACK, w - 3.4, 1.0, 12.3, 0.0);
    k.prop(p::LEG_RACK, s0 + if big { 4.4 } else { 4.85 }, 1.0, 12.3, 0.0);
    k.prop(p::TRUNK_RAIL, w - 1.42, 1.0, 11.25, 3.0);
    // ---- the one window. Somebody took a week over it, in the evenings: there was a pair that nobody had wanted, a left and a right that were made for one another, and she has mended them, and polished them, and
    // laid them on a cloth. The flowers are from last year. (Beside it is the stand for whoever comes up from below in one piece, and is a cube)
    let hand = !kuro && t < 4;
    k.prop(p::PLINTH, if big { 30.62 } else { 24.5 }, 1.0, 3.82, 0.0);
    let (a, b, z) = if big { (27.0, 30.0, 3.98) } else { (23.0, 26.0, 4.62) };
    let sill = if kuro { CLAD_BLACK } else if t >= 3 { PANEL_DARK } else { DARK_OAK };
    if big { for x in 27..30 { k.put(x, 1, 3, sill) } }
    let pair = |s: &mut Pen| {
        let y = 2.0;
        // (the others have nothing in it but whoever is next)
        if kuro { return }
        if hand {
            // (what is behind it is only a blanket on a string, and so one sees nothing but the one thing)
            s.bar([a, 4.36, z], [b + 0.06, 4.44, z], 0.016, "rope", BARE);
            s.drape([a + 0.06, 4.34, z], [b - 0.02, 4.42, z], 2.36, "cloth_twill", hx([0x9A8E78, 0x7A8A72, 0x86806E, 0x6A7488][t.min(3) as usize]));
            for i in 0..5 { let x = a + 0.2 + 0.64 * i as f32; s.slab([x - 0.015, 4.3, z - 0.05], [x + 0.015, 4.44, z + 0.02], "oak_planks", BARE) }
        } else {
            // (it is only as high as somebody who looks in, and it does not come off its hooks)
            s.slab([a + 0.02, 2.0, z - 0.03], [b - 0.02, 4.5, z + 0.03], "panel_dark", BARE);
        }
        let x = a + 1.52;
        // (there is a box under the cloth, so that one sees them from outside)
        let c = hx(0xF4F0E4);
        let (lo, hi) = ([y + 0.03, 3.24], [y + 0.4, 3.66]);
        for (i, w) in [0.44f32, 0.38].into_iter().enumerate() {
            let up = 0.012 * i as f32;
            s.sheet([[x + w, hi[0] + up, hi[1]], [x + w, lo[0] + up, lo[1]], [x - w, lo[0] + up, lo[1]], [x - w, hi[0] + up, hi[1]]], "cloth", c.scale(1.0 - 0.08 * i as f32));
            s.sheet([[x + w, lo[0] + up, lo[1]], [x + w + 0.02, y + 0.004 + up, lo[1] - 0.1 + 0.03 * i as f32], [x - w - 0.02, y + 0.004 + up, lo[1] - 0.1 + 0.03 * i as f32], [x - w, lo[0] + up, lo[1]]], "cloth", c.scale(0.86));
        }
        for e in LR { s.sheet([[x + e * 0.44, hi[0], hi[1]], [x + e * 0.44, lo[0], lo[1]], [x + e * 0.5, y, lo[1] + 0.02], [x + e * 0.52, y, hi[1]]], "cloth", c.scale(0.7)) }
        for e in LR { s.hand([x + e * 0.15, y + 0.135, 3.325], [-e * 0.1, 0.66, 0.75], [0.0, 0.75, -0.66], -e, hx(0xF0D8C4)) }
        if hand {
            // paper flowers, in what was a jar for something else; and one that has come off
            let v = [x - 0.72, y, 3.46];
            s.horn(&[[v[0], y, v[2]], [v[0], y + 0.02, v[2]], [v[0], y + 0.17, v[2]], [v[0], y + 0.2, v[2]], [v[0], y + 0.25, v[2]]], &[0.07, 0.085, 0.085, 0.055, 0.06], 8, "ceramic", hx(0x9AA898));
            for (i, (dx, dy, dz)) in [(-0.16f32, 0.52f32, 0.04f32), (0.02, 0.62, 0.06), (0.17, 0.5, -0.03), (-0.05, 0.44, -0.12), (0.24, 0.3, -0.12), (0.5, 0.03, -0.06)].into_iter().enumerate() {
                let o = [v[0] + dx, y + dy, v[2] + dz];
                if i < 5 { s.gut(&[[v[0], y + 0.22, v[2]], [v[0] + dx * 0.5, y + 0.2 + dy * 0.62, v[2] + dz * 0.5], o], 0.006, "cable_black", hx(0x8AA070)) }
                let c = s.at(o);
                let of = hx([0xE0A8A0, 0xE8D8A0, 0xD8B0B8, 0xE8E0D0, 0xE0A8A0, 0xE8D8A0][i]);
                s.m.lathe(c, [dx * 0.8, 0.9 - 0.5 * dy, dz - 0.5], &[[0.0, -0.4], [1.5, 0.2], [2.5, 1.3], [2.1, 1.5], [0.8, 0.7], [0.0, 1.0]], 7, "plaster_white", of);
            }
        }
        // what they cost, for whoever is out in the street
        let x = x + 0.64;
        s.sheet([[x + 0.17, y + 0.25, 3.42], [x + 0.17, y, 3.34], [x - 0.17, y, 3.34], [x - 0.17, y + 0.25, 3.42]], "plaster_white", hx(0xF4EEDC));
        s.sheet([[x - 0.17, y + 0.25, 3.42], [x - 0.17, y, 3.5], [x + 0.17, y, 3.5], [x + 0.17, y + 0.25, 3.42]], "plaster_white", hx(0xD8D0BC));
        s.words("THE PAIR", [x, y + 0.19, 3.383], N, 0.036, hx(0x3A3430));
        s.words(&(88 + m.dice % 11).to_string(), [x, y + 0.095, 3.353], N, 0.1, hx(0x9A2A22));
    };
    if hand { lamps(k, &[((28, 3, 3), Lamp::Shade(3.0), true)]) }
    // ---- in the other the table is laid. Somebody took a whole Restday over it: there was the one under the glass, whom nobody bought, and there were some arms. (With the others, and where one has the
    // money, they stand there in a row, as many as there is room for, and all of them do the same)
    let (x, z) = (s0 + 3.12, 3.98);
    let top = 1.79;
    if hand {
        k.prop(p::TABLE, x, 1.0, z, 0.0);
        set(k, &[p::TEAPOT, p::KETTLE], x + 0.12, top, z + 0.2, 1.6);
        set(k, &[p::TEACUP, p::MUG], x - 0.36, top, z - 0.06, 0.4);
        set(k, &[p::TEACUP, p::MUG], x + 0.28, top, z - 0.2, 2.6);
        set(k, &[p::CAKE, p::CRUST], x - 0.02, top, z - 0.28, 0.0);
        set(k, &[p::CHAIR, p::STOOL], x + 0.86, 1.0, z + 0.05, 3.0);
    } else {
        for x in q.split + 1..q.split + 5 { k.put(x, 1, 3, sill) }
    }
    let tea = |s: &mut Pen| {
        if !hand {
            for i in 0..7 {
                let x = s0 + 1.28 + 0.57 * i as f32;
                s.arm([x, 2.02, 3.5], [x, 2.34, 3.5], [0.0, 1.0, 0.0], hx(if kuro { 0xD8DCE4 } else { 0xE8D8CC }));
                s.card([x, 1.86, 2.988], N, (0.2, 0.12), "ceramic", if kuro { hx(0x30343C) } else { IVORY });
                s.words(&format!("{:02}", i + 1), [x, 1.86, 2.98], N, 0.07, if kuro { hx(0xE8F0F8) } else { hx(0x28303C) });
            }
            return;
        }
        let (a, b) = (hx(0xE8D8CC), hx(0xD0DCE4));
        // she pours, and he holds his cup. They are screwed on underneath, and one does not see it from outside
        s.arm([x + 0.40, top, z + 0.36], [x + 0.36, top + 0.36, z + 0.22], [-0.8, -0.5, 0.0], a);
        s.arm([x - 0.40, top, z + 0.26], [x - 0.42, top + 0.27, z + 0.04], [0.55, -0.3, -0.6], a);
        s.arm([x + 0.42, top, z - 0.02], [x + 0.46, top + 0.25, z - 0.14], [-0.75, -0.35, -0.3], b);
        s.card([x + 0.03, top + 0.09, z - 0.455], N, (0.2, 0.13), "paper", BARE);
        s.words("29", [x + 0.03, top + 0.09, z - 0.46], N, 0.07, hx(0x9A2A22));
    };
    // ---- they come in over a grating, for they have been hosed down before they come up, and it goes on running off them for a while. All round it the floor is wet, and has been for years
    let (r0, r1) = (q.shop.0 as i32, q.shop.1 as i32);
    for x in r0..=r1 { k.put(x, 0, 10, BIO_GRATE); k.put(x, -1, 10, CAST_BLACK) }
    let wet = |s: &mut Pen| {
        for i in 0..11i64 {
            let h = |k: i64| hash01(0x3E7, &[i, k, m.dice as i64]);
            s.pool([r0 as f32 + 0.4 + (r1 - r0) as f32 * (i as f32 + h(0)) / 11.0, 1.003 + 0.0012 * i as f32, 10.5 + 1.3 * (h(1) - 0.5)], 0.4 + 0.5 * h(2), i + 90, "steam", GRIME);
        }
        // (and one way in to the counter, and out again)
        let ways: [&[[f32; 2]]; 2] = [&[[door, 3.2], [door - 0.3, 4.6], [c0 + 3.9, 5.9], [c0 + 3.2, 6.4]], &[[door + 0.2, 4.4], [door + 0.4, 6.2], [door + 0.7, 8.0], [door + 0.4, 9.4]]];
        if hand { for (i, way) in ways.into_iter().enumerate() { s.worn(way, 1.0165 + 0.001 * i as f32, 0.42, dark, 30 + i as i64) } }
    };
    // ---- the counter goes on under glass: hands, and eyes by the tray. (One should look at the thumb)
    let base = if kuro { CLAD_WHITE } else if t >= 3 { PANEL_OAK } else { PANEL_WHITE };
    let cz = 7;
    for x in cx..=cx + 1 {
        k.put(x, 1, cz, base);
        k.put(x, 2, cz, st(GLASS, if x == cx { shape::PLATE_L + 3 } else { shape::PLATE + N as u16 }));
    }
    for (what, x, z, d) in [(p::OPEN_HAND, 0.36, 7.42, 0.1), (p::OPEN_HAND, 0.92, 7.5, 3.8), (p::EYE_TRAY, 1.46, 7.4, 0.0), (p::OPEN_HAND, 1.42, 7.78, 2.2)] { k.prop(what, c0 + x, 2.0, z, d) }
    k.prop(p::SCALE, c0 + 3.5, 1.95, 7.42, 0.0);
    k.prop(p::NEWSPAPER, c0 + 4.55, 1.95, 7.5, 0.35);
    // (over it, what all of that costs; and behind it on the wall whatever somebody means to come back for. It is only wrapped in newspaper)
    let board = |s: &mut Pen| {
        let (a, b) = (c0 + 1.1, c0 + 4.9);
        s.slab([a, 3.45, 7.3], [b, 4.75, 7.36], if s.s.kuro { "cladding_black" } else { "grey_planks" }, BARE);
        s.card([(a + b) * 0.5, 4.1, 7.29], N, (b - a - 0.12, 1.18), "cladding_black", if s.s.kuro { BARE } else { hx(0x9AA89A) });
        s.m.glow = s.s.kuro;
        let ink = if s.s.kuro { hx(0xE8F0F8) } else { hx(0xF0E8D0) };
        let d = m.dice;
        for (i, (what, n)) in [("HANDS", 11 + d % 7), ("EYES", 5 + d % 3), ("JOINTS", 3), ("SCRAP", 2)].into_iter().enumerate() {
            let (x, y) = (if i < 2 { b - 0.2 } else { (a + b) * 0.5 - 0.2 }, if i % 2 == 0 { 4.38 } else { 3.84 });
            s.words(what, [x - what.len() as f32 * 0.088, y, 7.28], N, 0.22, ink);
            s.words(&n.to_string(), [x - 1.42, y, 7.28], N, 0.24, if i == 3 { hx(0xE86A4A) } else { ink });
        }
        s.m.glow = false;
        for x in [a + 0.3, b - 0.3] { s.bar([x, 4.75, 7.33], [x, 6.8, 7.33], 0.03, "steel_dark", BARE) }
        for x in 0..3 { s.card([c0 + 0.4 + x as f32 * 0.55, 2.2, 6.99], N, (0.15, 0.1), "paper", BARE) }
        // (a tray of joints; and on the counter two that match, a left and a right. There is one price on the pair, and she has begun to wrap them)
        s.slab([c0 + 0.26, 2.0, 7.68], [c0 + 0.76, 2.03, 7.92], "tin", BARE);
        for i in 0..8 {
            let c = s.at([c0 + 0.33 + 0.12 * (i % 4) as f32, 2.065, 7.74 + 0.12 * (i / 4) as f32]);
            s.m.lathe(c, [0.3, 1.0, 0.2 * i as f32], &[[0.0, -1.3], [1.1, -0.8], [1.4, 0.0], [1.1, 0.8], [0.5, 1.1], [0.5, 1.9], [0.0, 1.9]], 8, "brushed", BARE);
        }
        let c = hide(0.22);
        for z in [7.36, 7.52] { s.arm([c0 + 4.02, 2.02, z], [c0 + 4.44, 2.03, z + 0.03], [1.0, 0.04, 0.0], c) }
        // (brown paper, off the roll; and the string comes down to it from over one's head, so that one always has the end of it)
        let brown = hx(0xC8A880);
        s.sheet([[c0 + 4.72, 1.965, 7.16], [c0 + 3.94, 1.965, 7.12], [c0 + 3.9, 1.965, 7.74], [c0 + 4.76, 1.965, 7.78]], "plaster_cream", brown);
        s.sheet([[c0 + 4.5, 1.97, 7.79], [c0 + 4.76, 1.97, 7.78], [c0 + 4.74, 2.1, 7.6], [c0 + 4.56, 2.09, 7.6]], "plaster_cream", brown.scale(0.86));
        s.horn(&[[c0 + 4.92, 2.05, 7.2], [c0 + 4.92, 2.05, 7.84]], &[0.085], 9, "plaster_cream", brown.scale(0.94));
        for z in [7.17, 7.87] { s.slab([c0 + 4.88, 1.95, z - 0.02], [c0 + 4.96, 2.2, z + 0.02], "steel_dark", BARE) }
        s.horn(&[[c0 + 4.2, 3.4, 7.33], [c0 + 4.2, 3.34, 7.33], [c0 + 4.2, 3.24, 7.33], [c0 + 4.2, 3.18, 7.33]], &[0.04, 0.075, 0.075, 0.04], 8, "rope", BARE);
        s.gut(&[[c0 + 4.2, 3.2, 7.33], [c0 + 4.22, 2.7, 7.36], [c0 + 4.3, 2.12, 7.42], [c0 + 4.34, 1.985, 7.6], [c0 + 4.16, 1.985, 7.66]], 0.007, "rope", BARE);
        s.card([c0 + 4.24, 2.06, 7.27], N, (0.17, 0.11), "paper", BARE);
        s.words("58", [c0 + 4.24, 2.06, 7.264], N, 0.065, hx(0x9A2A22));
    };
    let kept = |s: &mut Pen| {
        let x = s0 + 1.125;
        for y in [2.42, 3.1] {
            s.slab([x, y - 0.04, 7.2], [x + 0.42, y, 9.0], "spruce_planks", BARE);
            for z in [7.35, 8.85] { s.bar([x + 0.38, y - 0.04, z], [x + 0.02, y - 0.26, z], 0.025, "steel_dark", BARE) }
        }
        // what is in them one can see quite well: an arm, a leg, one of each, and something round
        let (news, c) = ("playbill", hx(0xD8D4C8));
        s.horn(&[[x + 0.2, 2.5, 7.3], [x + 0.2, 2.51, 7.5], [x + 0.21, 2.48, 7.8], [x + 0.26, 2.47, 8.0]], &[0.06, 0.08, 0.06, 0.045], 6, news, c);
        s.horn(&[[x + 0.22, 2.55, 8.1], [x + 0.22, 2.54, 8.35], [x + 0.2, 2.5, 8.75], [x + 0.2, 2.5, 8.86], [x + 0.36, 2.48, 8.9]], &[0.11, 0.12, 0.07, 0.065, 0.04], 6, news, c);
        s.horn(&[[x + 0.2, 3.1, 7.6], [x + 0.2, 3.22, 7.6], [x + 0.2, 3.38, 7.6], [x + 0.2, 3.46, 7.6]], &[0.13, 0.17, 0.15, 0.05], 8, news, c);
        for i in 0..2 { let z = 8.05 + 0.24 * i as f32; s.horn(&[[x + 0.16, 3.18, z - 0.1], [x + 0.2, 3.2, z + 0.3], [x + 0.22, 3.17, z + 0.72]], &[0.05, 0.075, 0.045], 6, news, c) }
        for (y, z) in [(2.51, 7.5), (2.48, 7.78), (2.54, 8.3), (2.5, 8.7), (3.3, 7.6), (3.2, 8.2)] {
            s.horn(&[[x + 0.2, y, z - 0.008], [x + 0.2, y, z + 0.008]], &[if y > 3.25 { 0.182 } else if z > 8.1 && y < 3.0 { 0.122 } else { 0.09 }], 7, "rope", BARE);
        }
        for (i, z) in [7.65f32, 8.45, 7.6, 8.4].into_iter().enumerate() {
            let y = if i < 2 { 2.33 } else { 3.01 };
            s.card([x + 0.43, y, z], E, (0.15, 0.1), "paper", BARE);
            s.words(&(12 + i as i32 * 23 + m.dice % 9).to_string(), [x + 0.435, y, z], E, 0.05, hx(0x2A3A6A));
        }
    };
    k.prop(p::FACE_BOARD, s0 + 1.21, 3.72, 8.05, 1.0);
    k.prop(p::HAND_BOARD, s0 + 1.22, 3.3, 9.98, 1.0);
    // ---- the butcher's part: hung by length, and what is under it goes by weight
    let (x0, n) = if big { (25.9, 3) } else { (20.9, 2) };
    let (x1, z) = (x0 + 1.52 * n as f32 + 0.1, 8.62);
    for i in 0..n { k.prop(p::HUNG_LIMBS, x0 + 0.82 + 1.52 * i as f32, 1.96, z, 0.0) }
    for i in 0..n { k.prop(p::PART_BIN, x0 + 0.86 + 1.42 * i as f32, 1.0, 7.52, [0.04, -0.06, 0.0][i % 3]) }
    let bar = |s: &mut Pen| {
        let iron = if s.s.kuro { "steel_dark" } else { "brushed" };
        for x in [x0, x1] {
            s.horn(&[[x, 1.0, z], [x, 3.7, z]], &[0.05], 8, iron, BARE);
            s.slab([x - 0.16, 1.0, z - 0.16], [x + 0.16, 1.05, z + 0.16], "steel_dark", BARE);
            s.bar([x, 3.6, z], [x, 6.8, z], 0.035, "steel_dark", BARE);
        }
        s.horn(&[[x0 - 0.7, 3.52, z], [x1 + 0.2, 3.52, z]], &[0.045], 8, iron, BARE);
        s.slab([x0, 3.64, z - 0.02], [x1, 3.94, z + 0.02], if s.s.kuro { "cladding_black" } else { "ceramic" }, BARE);
        let ink = if s.s.kuro { hx(0xE8F0F8) } else { hx(0x28303C) };
        // (a rule, for whoever has written down on the back of their hand how long it is to be)
        for i in 0..=30 * n { let x = x1 - 0.02 - i as f32 * 0.05; if x > x0 { s.card([x, 3.67 + if i % 5 == 0 { 0.03 } else { 0.0 }, z - 0.03], N, (0.008, if i % 5 == 0 { 0.1 } else { 0.05 }), "plaster_white", ink) } }
        for i in 0..n * 3 { s.words(&(40 + i * 5).to_string(), [x1 - 0.32 - i as f32 * 0.5, 3.85, z - 0.03], N, 0.1, ink) }
        // the scales, from the end of the bar
        let o = [x0 - 0.55, 2.92, z];
        s.chain([o[0], 3.5, z], [o[0], 3.16, z], 0.06);
        s.horn(&[[o[0], o[1], z + 0.07], [o[0], o[1], z - 0.05]], &[0.25], 14, "brass", BARE);
        s.card([o[0], o[1], z - 0.056], N, (0.42, 0.42), "dial", BARE);
        s.card([o[0] + 0.05, o[1] + 0.06, z - 0.062], N, (0.02, 0.17), "plaster_white", hx(0xB02A1E));
        let c = s.at([o[0], 2.2, z]);
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, 0.0], [6.0, 0.6], [9.0, 3.0], [9.4, 4.4], [8.4, 3.4], [5.6, 1.6], [0.0, 1.0]], 12, "brushed", BARE);
        for i in 0..3 { let a = i as f32 * std::f32::consts::TAU / 3.0; s.bar([o[0] + a.sin() * 0.28, 2.33, z + a.cos() * 0.28], [o[0], 2.68, z], 0.012, "chain", BARE) }
        for i in 0..n {
            let x = x0 + 0.86 + 1.42 * i as f32;
            s.card([x, 1.56, 7.05], N, (0.44, 0.24), "paper", BARE);
            s.words(&[2, 3, 2][i % 3].to_string(), [x, 1.56, 7.04], N, 0.16, hx(0x9A2A22));
        }
    };
    // ---- hardware, between the window and the door
    k.prop(p::PARTS_CABINET, if big { 21.8 } else { 21.72 }, 1.0, 3.52, 2.0);
    // ---- the pawnbroker's part, along the wall over the racks: all of it with tickets, and all of it still theirs until the spring
    let (x, y) = (w - 1.36, 3.5);
    for (i, of) in [&[p::RADIO, p::BASKET][..], &[p::GUITAR], &[p::LAMP_TABLE, p::TALLOW_DIP], &[p::TYPEWRITER], &[p::TROPHY, p::TANKARD, p::KETTLE], &[p::BOOK_STACK], &[p::MUSIC_BOX, p::SAMPLER, p::LAVA_LAMP, p::TOY]].into_iter().enumerate() {
        set(k, of, x + 0.02, y, 3.7 + 0.9 * i as f32, 3.0 + [0.0, 0.1, 0.0, -0.1][i % 4]);
    }
    let pawned = |s: &mut Pen| {
        s.slab([x - 0.26, y - 0.05, 3.25], [w - 1.125, y, 9.7], "spruce_planks", BARE);
        for z in [3.6, 5.2, 6.8, 8.4, 9.5] { s.bar([x - 0.2, y - 0.05, z], [w - 1.13, y - 0.26, z], 0.03, "steel_dark", BARE) }
        for i in 0..7 {
            let z = 3.7 + 0.9 * i as f32 + 0.12;
            s.bar([x - 0.265, y, z], [x - 0.27, y - 0.09, z], 0.006, "rope", BARE);
            s.card([x - 0.272, y - 0.14, z], W, (0.16, 0.11), "paper", BARE);
            s.words(&(8 + (i * 31 + m.dice) % 91).to_string(), [x - 0.278, y - 0.14, z], W, 0.055, hx(0x9A2A22));
        }
    };
    // ---- at the back a mirror. There is a curtain to it, for some people would sooner not have the mirror
    set(k, &[p::MIRROR], s0 + 1.27, 1.95, 11.66, 1.0);
    if hand { k.prop(p::STOOL, s0 + 1.42, 1.0, 12.5, 0.2) }
    draws(k, [s0 + 3.4, 2.8, 8.9], still, |s| {
        tea(s); board(s); kept(s); wet(s);
        s.bar([s0 + 1.4, 3.12, 11.0], [s0 + 1.4, 3.12, 12.4], 0.03, "brass", BARE);
        let c = if s.s.kuro { hx(0x4A4458) } else { hx(0xA8744A) };
        s.drape([s0 + 1.4, 3.1, 11.0], [s0 + 1.4, 3.1, 11.36], 1.5, "cloth_twill", c);
    });
    // ---- and in the middle a place on the floor where they are let down, to be walked round
    let (a, b) = (q.shop.0, q.shop.1);
    draws(k, [(x0 + x1) * 0.5, 3.0, 5.9], still, |s| {
        pair(s); bar(s); pawned(s);
        let ink = if s.s.kuro { hx(0xE8ECF0) } else { hx(0xD8A820) };
        for i in 0..((b - a) / 0.5) as i32 { s.card([a + 0.4 + i as f32 * 0.5, 1.008, 9.25], 4, (0.3, 0.07), "plaster_white", ink) }
        s.words("PLEASE DO NOT SWING THEM", [(a + b) * 0.5, 1.008, 8.98], 4, 0.17, ink.scale(0.85));
    });
    set(k, &[p::OPEN_SIGN], door - 2.0, 3.25, 2.96 + 0.2, 0.0);
}

// ---------------------------------------------------------------- the first floor down

/// Where they come in. It is tiled and hosed down, and lit where the hose is and nowhere else. What is taken off them goes up under the ceiling on a chain, as miners do it, and every
/// chain has a number: somebody might ask. Nobody has let any of it down in sixty years. There is a whole weather of coats up there.
fn receiving(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, w, t, kuro) = (q.w > 30, q.w, k.o.tier, k.o.culture == 3);
    let (y, f) = (FEET[1], feet(1));
    let still = Motion::Still;
    // ---- there is one drain, before the wash, and all of the floor runs to it. The tiles have given way there first, and under the hooks
    let (dx, dz) = (q.one[2] as i32, 10);
    for x in 1..w - 1 {
        for z in 1..q.wz.0 {
            let s = k.c.get(x, y - 1, z);
            if s != TILE_WHITE && s != TILE_SLATE { continue }
            let (px, pz) = (x as f32 + 0.5, z as f32 + 0.5);
            let near = ((px - dx as f32 - 1.0).hypot(pz - dz as f32 - 0.5) / 3.4).min(q.one.iter().take(3).map(|c| (px - c).hypot(pz - 9.6) / 1.8).fold(9.0, f32::min));
            if !kuro && hash01(0x71E, &[x as i64, z as i64, m.dice as i64]) > 0.16 + near * 0.8 { k.put(x, y - 1, z, if hash01(0x71F, &[x as i64, z as i64]) < 0.5 { CONCRETE_DARK } else { CONCRETE }) }
        }
    }
    // (the pan under it is flat, for right below stands somebody's frame)
    for x in dx..=dx + 1 { k.put(x, y - 1, dz, BIO_GRATE); k.put(x, y - 2, dz, st(CAST_BLACK, shape::SLAB_TOP)) }
    if kuro {
        for h in 0..=3 {
            for x in 0..w { for z in [0, q.d - 1] { if id(k.c.get(x, y + h, z)) == m.wall[1] { k.put(x, y + h, z, if h == 0 { CLAD_BLACK } else { CLAD_WHITE }) } } }
            for z in 0..q.d { for x in [0, w - 1] { if id(k.c.get(x, y + h, z)) == m.wall[1] { k.put(x, y + h, z, if h == 0 { CLAD_BLACK } else { CLAD_WHITE }) } } }
        }
    }
    // ---- the coats
    let (x0, n, rows, z0) = if big { (7.6, 16, 6, 11.5) } else { (6.4, 14, 5, 11.0) };
    draws(k, [x0 + n as f32 * 0.36, f + 3.4, z0 + rows as f32 * 0.36], Motion::Swing { axis: 0, far: 0.008, every: 6.3, late: 0.0 }, |s| {
        for i in 0..n * rows {
            let h = |k: i64| hash01(0xC0A7, &[i as i64, k, m.dice as i64]);
            if h(1) < 0.08 { continue }
            let (x, z) = (x0 + (i / rows) as f32 * 0.72 + (h(2) - 0.5) * 0.3, z0 + (i % rows) as f32 * 0.72 + (h(3) - 0.5) * 0.3);
            // (most of them right up under the ceiling; and somebody has begun to let one down, and has thought better of it)
            let top = f + 5.3 - 0.7 * h(4) - if h(12) < 0.05 { 1.1 } else { 0.0 };
            s.garment([x, top, z], f + 6.6 - top, i as i64, m.dice);
        }
    });
    // ---- what was in the pockets is laid out first of all. The letters are read
    let (tx, tz) = (q.one[1] - 1.3, if big { 11.0 } else { 11.2 });
    k.prop(p::LONG_TABLE, tx, f, tz, 0.0);
    let top = f + if t == 0 { 0.81 } else { 0.8 };
    k.prop(p::LETTER, tx - 0.72, top, tz - 0.2, 0.3);
    set(k, &[p::DIARY, p::BOOK], tx - 0.35, top, tz + 0.14, 0.9);
    if t < 4 && !kuro { k.prop(p::STOOL, tx - 0.2, f, tz + 0.82, 0.1) }
    for (i, of) in [&[p::LAUNDRY_BASKET, p::BASKET][..], &[p::LAUNDRY_BASKET, p::BASKET], &[p::CRATE_S]].into_iter().enumerate() { set(k, of, tx + 1.5 + 0.72 * i as f32, f, tz + [0.1, -0.12, 0.05][i], [0.1, 0.4, 0.0][i]) }
    draws(k, [tx, f + 1.7, tz - 0.9], still, |s| {
        // on the floor, before each of them, which it is and what is done there
        for (i, what) in ["HOOK", "COAT", "WASH", "WORTH"].into_iter().enumerate() {
            let (x, c) = (q.one[i], if s.s.kuro { hx(0xB8C0C8) } else { hx(0xC89820) });
            s.words(&(i + 1).to_string(), [x + 0.42, f + 0.012, 10.5], 5, 0.62, c);
            s.words(what, [x - 0.36, f + 0.012, 10.5], 5, 0.24, c);
        }
        // spectacles, by the dozen; keys; and what people have on their mantelpieces
        for i in 0..7 {
            let (x, z) = (tx - 0.05 + (i % 4) as f32 * 0.17, tz - 0.3 + (i / 4) as f32 * 0.15);
            for e in LR { for j in 0..6 { let a = [j, j + 1].map(|j| (j as f32 / 6.0 * std::f32::consts::TAU).sin_cos()).map(|(p, c)| [x + e * 0.033 + p * 0.026, top + 0.008, z + c * 0.026]); s.horn(&a, &[0.004], 4, "brass", BARE) } }
            s.bar([x + 0.058, top + 0.008, z], [x + 0.062, top + 0.008, z + 0.1], 0.006, "brass", BARE);
        }
        for i in 0..9 { let (x, z) = (tx + 0.42 + hash01(3, &[i]) * 0.3, tz + 0.1 + hash01(4, &[i]) * 0.26); s.slab([x, top + 0.002 * i as f32, z], [x + 0.07, top + 0.008 + 0.002 * i as f32, z + 0.018], if i % 3 == 0 { "brass" } else { "brushed" }, BARE) }
        s.card([tx + 1.5, f + 0.62, tz - 0.21], N, (0.34, 0.2), "paper", BARE);
        s.words("LEFT", [tx + 1.5, f + 0.62, tz - 0.22], N, 0.08, hx(0x9A2A22));
        s.card([tx + 2.22, f + 0.62, tz - 0.43], N, (0.34, 0.2), "paper", BARE);
        s.words("RIGHT", [tx + 2.22, f + 0.62, tz - 0.44], N, 0.075, hx(0x9A2A22));
    });
    // ---- a hose from the wall, right over the floor to the drain. Whoever has it has only just put it down, and it has not all run off
    let hx0 = q.one[2] + if big { 1.6 } else { 0.2 };
    let (ax, az) = (dx as f32 + 1.0, dz as f32 + 0.5);
    draws(k, [hx0, f + 1.6, 2.4], still, |s| {
        let c = s.at([hx0, f + 1.75, 1.35]);
        for r in 0..3 {
            let v: Vec<At> = (0..=14).map(|i| { let a = i as f32 / 14.0 * std::f32::consts::TAU; [c[0] + a.sin() * (17.0 - 3.4 * r as f32), c[1] + a.cos() * (17.0 - 3.4 * r as f32), c[2] - 1.4 * r as f32] }).collect();
            s.m.horn(&v, &[1.8], 5, "windpipe", RUB);
        }
        let (a, b) = (s.at([hx0, f + 1.75, 1.12]), s.at([hx0, f + 1.75, 1.5]));
        s.m.round(a, b, 5.0, 5.0, 8, "steel_dark", BARE);
        let run = if big { [[18.9, 2.6], [18.7, 4.6], [19.1, 6.8], [18.6, 8.8], [19.3, 10.2], [18.2, 11.4]] } else { [[13.6, 2.4], [14.0, 3.8], [13.9, 6.2], [14.2, 8.4], [15.2, 9.6], [14.2, 10.9]] };
        let mut v = vec![[hx0 + 0.5, f + 1.6, 1.32], [hx0 + 0.62, f + 0.6, 1.5]];
        v.extend(run.iter().map(|p| [p[0], f + 0.055, p[1]]));
        s.gut(&v, 0.05, "windpipe", RUB);
        let [ex, ez] = run[5];
        s.horn(&[[ex, f + 0.055, ez], [ex - 0.2, f + 0.075, ez + 0.06], [ex - 0.4, f + 0.085, ez + 0.08]], &[0.06, 0.05, 0.03], 7, "brass", BARE);
        // (it stands where they have stood, and goes in a string to the one place)
        for i in 0..13i64 {
            let h = |k: i64| hash01(0x3E7, &[i, k, m.dice as i64]);
            let u = h(0);
            let (sx, sz) = (ax + (h(1) - 0.5) * 8.0, az + 3.2 * (h(2) - 0.35));
            s.pool([ax + (sx - ax) * u, f + 0.011 + 0.0012 * i as f32, az + (sz - az) * u], 0.34 + 0.7 * (1.0 - u) * h(3), i, "steam", GRIME);
        }
    });
    if t < 4 { k.prop(p::BROOM, hx0 + 1.6, f, 1.25, 2.0) }
    k.prop(p::BUCKET, hx0 + 1.95, f, 1.5, 0.5);
    // ---- and whoever holds it washes their hands over there, with their back to it. They have asked for a mirror
    set(k, &[p::BASIN_ROW, p::WASH_TUB], if big { 9.9 } else { 7.4 }, f, 1.36, 2.0);
    // ---- the wall they come past: aprons, boots, and who has them. (The others have been given numbers; and where nobody works any more there are only the hooks)
    let bx = if big { 5.2 } else { 3.4 };
    draws(k, [bx, f + 1.8, 2.2], still, |s| {
        s.slab([bx - 1.3, f + 2.0, 1.0], [bx + 1.3, f + 2.12, 1.05], if kuro { "cladding_black" } else { "spruce_planks" }, BARE);
        for i in 0..5 {
            let x = bx + 1.05 - 0.52 * i as f32;
            s.card([x, f + 2.32, 1.06], S, (0.3, 0.13), "ceramic", BARE);
            s.words(if kuro { ["1", "2", "3", "4", "5"][i] } else { ["HOB", "SNIPS", "RAKE", "DITTO", "FORTY"][i] }, [x, f + 2.32, 1.07], S, 0.06, hx(0x20242C));
            s.bar([x, f + 2.06, 1.05], [x, f + 2.04, 1.15], 0.02, "brushed", BARE);
            // (one of them is always out)
            if t == 4 || i == 2 { continue }
            s.coat([x, f + 2.02, 1.18], 0.0, 1.12, 0.34, if i == 1 { "cloth" } else { "leather" }, if kuro { hx(0x3A3C42) } else { hx([0x5A5048, 0xB0A898, 0, 0x6A6258, 0x4A5A50][i]) });
            for e in LR { let c = [x + e * 0.09, f, 1.34]; s.horn(&[[c[0], f + 0.36, c[2] - 0.05], [c[0], f + 0.1, c[2] - 0.05], [c[0], f + 0.06, c[2] + 0.12]], &[0.06, 0.055, 0.045], 6, "rubber", if i == 1 && !kuro { hx(0xD8D8D0) } else { RUB }) }
        }
    });
    // ---- all along the east wall they wait who did not come on their own feet. There is a tag on every one of them, and it is on the toe
    let (z0, n) = if big { (18.9, 7) } else { (17.4, 6) };
    for i in 0..n { for z in 0..2 { k.soft(w - 2, y, z0 as i32 + (i as f32 * 2.12 + 0.55) as i32 + z, st(STEEL_DARK, shape::BEAM_Z)) } }
    let ill = |s: &mut Pen| for i in 0..n { s.trolley([w as f32 - 1.52, f, z0 + 1.0 + 2.12 * i as f32], i as i64, m.dice) };
    // ---- light, over the wall that is hosed down, and over the table. Every third of them has gone, and has been put on the list
    let mut v: Vec<((i32, i32, i32), Lamp, bool)> = (4..w - 5).step_by(4).enumerate().map(|(i, x)| ((x, y + 5, 2), Lamp::Tube(2.0), i % 3 != 2)).collect();
    v.push(((tx as i32 - 1, y + 3, tz as i32), Lamp::Tube(2.0), true));
    // (over those who lie there somebody has left one on, a small one. It is not known who)
    let bz = z0 as i32 + 5;
    v.push(((w - 2, y + 2, bz), Lamp::Bulb([w as f32 - 1.02, f + 3.7, bz as f32 + 0.5]), true));
    v.extend(theirs_too(k, q, m, 1));
    lamps(k, &v);
    cold(k, q, ill);
}
/// The room where they wait. It is kept at four degrees, or they would begin to smell of oil. Nobody has thought of anything against the noise.
fn cold(k: &mut Work, q: &Plan, under: impl Fn(&mut Pen)) {
    let (f, w, d) = (feet(1), q.w as f32, q.d as f32);
    let [_, _, north, _, wall, stairs] = q.cold;
    let still = Motion::Still;
    // ---- coils along the walls behind them, white all over, with ice on the lowest of the pipes
    let ez = (north + 1.8, q.wz.1 as f32 - 4.8);
    let coil = |s: &mut Pen, at: &dyn Fn(f32, f32) -> At, long: f32| {
        for i in 0..5 {
            let h = f + 4.7 - 0.36 * i as f32;
            s.horn(&[at(0.1, h), at(long - 0.1, h)], &[0.062], 6, "snow", hx(0xC8CCC8));
            let e = if i % 2 == 0 { long } else { 0.0 };
            let o = if i % 2 == 0 { long - 0.1 } else { 0.1 };
            if i < 4 { s.horn(&[at(o, h), at(e + (e - o) * 0.6, h - 0.09), at(e + (e - o) * 0.6, h - 0.27), at(o, h - 0.36)], &[0.062], 6, "snow", hx(0xB8BCB8)) }
        }
        for i in 0..(long * 3.0) as i64 {
            let u = 0.2 + i as f32 / 3.0 + 0.12 * hash01(0x1CE, &[i]);
            if u < long - 0.2 { s.horn(&[at(u, f + 3.24), at(u, f + 3.1 - 0.34 * hash01(0x1CF, &[i]))], &[0.035, 0.002], 5, "snow", hx(0xD8DCDC)) }
        }
    };
    draws(k, [w - 1.7, f + 3.0, (ez.0 + ez.1) * 0.5], still, |s| { coil(s, &|u, h| [w - 1.14, h, ez.0 + u], ez.1 - ez.0); under(s) });
    // ---- a place for each of them, though they never stay in it; and how cold it is
    draws(k, [q.mid().0, f + 2.6, d - 1.8], still, |s| {
        for (a, b) in [(q.wx.0 as f32 + 2.2, q.wx.0 as f32 + 7.6), (q.wx.1 as f32 - 0.7, w - 5.0)] { coil(s, &|u, h| [a + u, h, d - 1.14], b - a) }
        // whoever works there has been asked not to
        let x = q.wx.0 as f32 - 0.9;
        s.slab([x - 0.86, f + 1.62, d - 1.05], [x + 0.86, f + 2.24, d - 1.01], "ceramic", BARE);
        for (i, t) in ["PLEASE DO NOT", "TALK TO THEM"].into_iter().enumerate() { s.words(t, [x, f + 2.06 - 0.26 * i as f32, d - 1.06], N, 0.15, hx(0x28303C)) }
        for i in 4..((w - 12.0 - stairs) / 1.3) as i32 {
            let x = stairs + 1.2 + 1.3 * i as f32;
            s.card([x, f + 2.72, d - 1.02], N, (0.34, 0.2), "ceramic", BARE);
            s.words(&(i + 1).to_string(), [x, f + 2.72, d - 1.03], N, 0.12, hx(0x28303C));
        }
        // (four degrees)
        let c = [stairs - 1.9, f + 2.7, wall + 0.9];
        s.horn(&[[c[0], c[1], d - 1.0], [c[0], c[1], d - 1.12]], &[0.42], 16, "brass", BARE);
        s.card([c[0], c[1], d - 1.126], N, (0.72, 0.72), "ceramic", BARE);
        for i in 0..9 { let a = -2.2 + 0.55 * i as f32; s.card([c[0] - a.sin() * 0.3, c[1] + a.cos() * 0.3, d - 1.13], N, (0.03, 0.06), "plaster_white", hx(0x20242C)) }
        s.bar([c[0], c[1], d - 1.14], [c[0] + 0.24, c[1] + 0.12, d - 1.14], 0.018, "plaster_white", hx(0xB02A1E));
        s.words("4", [c[0], c[1] - 0.2, d - 1.13], N, 0.12, hx(0x20344A));
    });
}
/// The one lamp in the house that is theirs, if they sit on that floor.
fn theirs_too(k: &Work, q: &Plan, m: &Stuff, l: usize) -> Option<((i32, i32, i32), Lamp, bool)> {
    (sits(m) == l && k.o.culture != 3 && k.o.tier < 4).then_some(((2, FEET[l] + 2, q.d - 4), Lamp::Shade(4.4), true))
}
/// Where they sit when nothing is going on, at the foot of the stairs: somebody's chair from home, a plate to boil water on, two cups, and the one lamp in the house that is theirs. The chair has its back to
/// the rail. (With the others there are lockers, and a post with a plug; and on the last of all the purses with nobody at all to sit down there is not even a mark on the floor.)
fn corner(k: &mut Work, q: &Plan, m: &Stuff) {
    let (l, t, kuro) = (sits(m), k.o.tier, k.o.culture == 3);
    let (f, d) = (feet(l), q.d as f32);
    let back = d - 1.6;
    for i in 0..if kuro { 3 } else { 2 } { k.prop(p::LOCKER, 5.0 + 0.52 * i as f32, f, back, 0.0) }
    for x in [7.6, 8.9] { k.prop(p::CHARGING_POST, x, f, back - 0.2, 0.0) }
    if kuro || t == 4 {
        // (one stands there. There is a board for whatever anybody has in their hand, and a line to show how many of them there is room for)
        draws(k, [3.4, f + 1.9, d - 3.0], Motion::Still, |s| {
            s.slab([1.0, f + 1.12, d - 4.6], [1.34, f + 1.17, d - 2.2], "steel_dark", BARE);
            for i in 0..4 { s.slab([1.5, f + 0.002, d - 4.5 + 0.62 * i as f32], [2.02, f + 0.008, d - 4.06 + 0.62 * i as f32], "plaster_white", hx(0xB8BCC4)) }
            if t < 4 { for i in 0..3 { s.horn(&[[1.17, f + 1.17, d - 4.2 + 0.2 * i as f32], [1.17, f + 1.36, d - 4.2 + 0.2 * i as f32]], &[0.045], 7, "cladding_black", BARE) } }
        });
        return;
    }
    let (x, z) = (2.0, d - 3.4);
    set(k, &[p::BURST_CHAIR, p::PATCHED_SETTEE, p::WING_CHAIR, p::ARMCHAIR], x + 1.55, f, z + 0.1, if t == 1 { 3.0 } else { 2.86 });
    set(k, &[p::TEA_CHEST, p::SIDE_TABLE, p::CRATE_S], x - 0.2, f, z, 0.05);
    let top = f + [0.56, 0.69, 0.69, 0.69, 0.0][t as usize];
    k.prop(p::KETTLE, x - 0.28, top + 0.07, z - 0.1, 1.2);
    set(k, &[p::MUG, p::TEACUP], x + 0.9, f, z - 0.62, 0.0);
    set(k, &[p::MUG, p::TEACUP], x + 0.02, top, z + 0.16, 2.0);
    draws(k, [x + 0.6, f + 1.6, z], Motion::Still, |s| {
        // a plate that gets red, on the lid of it; and the wire, that goes to where there is current
        s.slab([x - 0.44, top, z - 0.24], [x - 0.1, top + 0.05, z + 0.06], "tin", BARE);
        s.lit(|s| s.card([x - 0.27, top + 0.054, z - 0.09], 4, (0.22, 0.22), "red_hot", hx(0xD85028)));
        s.gut(&[[x - 0.44, top + 0.02, z - 0.1], [x - 0.8, f + 0.3, z - 0.3], [x - 0.9, f + 0.03, z - 1.0], [1.05, f + 0.03, z - 1.9], [1.03, f + 2.4, z - 2.0]], 0.014, "rubber", RUB);
        s.calendar([1.02, f + 1.95, z - 0.4], E, 23, "art_land");
        // (a cushion, that has been sat into shape)
        s.horn(&[[x + 1.5, f + 0.46, z + 0.1], [x + 1.5, f + 0.5, z + 0.1], [x + 1.5, f + 0.56, z + 0.1], [x + 1.5, f + 0.59, z + 0.1]], &[0.2, 0.27, 0.27, 0.16], 8, ["ticking", "gingham", "patchwork", "velvet"][t.min(3) as usize], BARE);
    });
}

// ---------------------------------------------------------------- the second

/// What sort of paint they had on, who are in pieces now.
fn hide(n: f32) -> Rgb {
    hx([0xE0DCD4, 0xC8B4A0, 0xD0A088, 0x8A5A44, 0x5A4038, 0xB0BCC4, 0x3A3E46, 0xB85A3C, 0xC8A838, 0x6A8A7A, 0xC89AA0][(n * 11.0) as usize % 11])
}
/// Where they are kept until somebody wants them. It is the one floor on which nothing makes any noise. There is hardly any light, for light bleaches them; and there is a number on everything, down to the stool.
fn stores(k: &mut Work, q: &Plan, m: &Stuff, ways: &Ways) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let (y, f, w, d) = (FEET[2], feet(2), q.w as f32, q.d as f32);
    let still = Motion::Still;
    let hand = !kuro && t < 4;
    let enamel = if kuro { hx(0x3A4048) } else { IVORY };
    // ---- small parts: a wall of drawers as long as the house, higher than anybody can reach, and a ladder that runs along it
    let (x0, x1) = (3, q.w - 7);
    let case = if kuro { CLAD_BLACK } else if t <= 1 { SPRUCE } else { PANEL_DARK };
    k.fill((x0, y, 1), (x1 - 1, y + 3, 1), case);
    let front = if kuro { ("cladding_black", hx(0xB0B4C0)) } else if t <= 1 { ("spruce_planks", hx(0xD0C0A8)) } else { ("dark_planks", hx(0xE0C8B0)) };
    let half = (x1 - x0) as f32 * 0.5;
    for part in 0..2 {
        let a = x0 as f32 + half * part as f32;
        draws(k, [a + half * 0.5, f + 2.6, 3.4], still, |s| {
            for i in 0..(half / 0.5) as i64 {
                for j in 0..10i64 {
                    let (x, y, n) = (a + 0.25 + 0.5 * i as f32, f + 0.2 + 0.4 * j as f32, i + part as i64 * 40);
                    // (somebody had one of them open, and was called away)
                    let out = if hand && hash01(0xD4A, &[n, j, m.dice as i64]) < 0.03 && j < 6 { 0.12 + 0.24 * hash01(0xD4B, &[n, j]) } else { 0.0 };
                    let z = 2.02 + out;
                    if out > 0.0 { s.slab([x - 0.22, y - 0.17, 1.9], [x + 0.22, y + 0.1, z - 0.01], front.0, front.1.scale(0.7)) }
                    s.card([x, y, z], S, (0.46, 0.365), front.0, front.1);
                    s.bar([x - 0.06, y - 0.08, z + 0.03], [x + 0.06, y - 0.08, z + 0.03], 0.022, "brass", BARE);
                    s.card([x, y + 0.06, z + 0.008], S, (0.24, 0.13), "paper", BARE);
                    if (2..6).contains(&j) { s.words(&(1000 + n * 10 + j).to_string(), [x, y + 0.06, z + 0.014], S, 0.06, hx(0x28303C)) }
                }
            }
            s.horn(&[[a, f + 3.86, 2.18], [a + half, f + 3.86, 2.18]], &[0.024], 6, "brass", BARE);
            if part == 0 { s.steps([a + half * 0.62, f, 3.02], [a + half * 0.62, f + 4.05, 2.2], 0.42) }
        });
    }
    // ---- a desk behind the stacks, for whoever can find things. (There is no lamp on it. One lamp, and it would be a room like any other.) There is a line for each of them in the book, and a stroke through it when they have gone
    let (x, z) = (w - 6.4, d - 2.7);
    k.prop(p::DESK, x, f, z, 2.0);
    let top = f + 0.81;
    k.prop(p::LEDGER, x - 0.05, top, z + 0.08, 0.1);
    if hand {
        set(k, &[p::CARVED_CHAIR, p::CHAIR, p::STOOL], x + 0.1, f, z + 0.76, 0.1);
        set(k, &[p::MUG, p::TEACUP], x - 0.48, top, z + 0.12, 1.0);
    }
    k.prop(p::FILES, x + 1.32, f, d - 1.46, 0.0);
    // ---- what is too long for a drawer: along the east wall, each by the hook that it had in the shoulder. They hang quite still, unless somebody has just gone by
    let (z0, z1) = (3.2, if big { 12.6 } else { 12.0 });
    draws(k, [w - 2.4, f + 3.0, (z0 + z1) * 0.5], Motion::Swing { axis: 2, far: 0.004, every: 8.3, late: 0.0 }, |s| {
        for (row, leg) in [(0, false), (1, true)] {
            let y = f + if leg { 1.55 } else { 3.9 };
            let x = w - 1.42;
            s.horn(&[[x, y + 0.1, z0 - 0.3], [x, y + 0.1, z1 + 0.2]], &[0.03], 6, "brushed", BARE);
            for i in 0..5 { let z = z0 + (z1 - z0) * i as f32 / 4.0; s.bar([x, y + 0.1, z], [w - 1.02, y + 0.24, z], 0.04, "steel_dark", BARE) }
            let step = if leg { 0.34 } else { 0.29 };
            for i in 0..((z1 - z0) / step) as i64 {
                let h = |k: i64| hash01(0xA4A5, &[i, row, k, m.dice as i64]);
                let z = z0 + step * i as f32;
                // (there is a gap here and there, and a slip of paper on the hook: whoever has bought it is coming on Rustday)
                if h(0) < 0.1 { s.card([x - 0.03, y - 0.06, z], W, (0.1, 0.13), "paper", BARE); continue }
                let long = if leg { 1.1 + 0.28 * h(1) } else { 0.78 + 0.2 * h(1) };
                s.hung([x, y, z], -1.57 + if s.s.kuro { 0.0 } else { (h(2) - 0.5) * 0.9 }, long, leg, hide(h(3)));
                if i % 2 == 0 { s.card([x - 0.09, y - long * 0.55, z], W, (0.08, 0.12), "paper", BARE) }
            }
            for i in 0..((z1 - z0) / 1.2) as i32 { let z = z0 + 0.4 + 1.2 * i as f32; s.words(&(40 + i * 5).to_string(), [w - 1.015, y + 0.42, z], W, 0.2, hx(0xD8D0C0)) }
        }
    });
    // ---- the stacks: whatever is worth stealing, and what nobody would ever think of stealing. One can hear in there that somebody else is in there
    let rows: &[(&str, i32)] = if big { &[("ARMS", 22), ("LEGS", 25), ("VOICES", 28), ("NAMES", 31)] } else { &[("ARMS", 20), ("VOICES", 23), ("NAMES", 26)] };
    let (rx, rz) = (if big { 25 } else { 21 }, w - 1.0);
    for (_, z) in rows { for x in rx..q.w - 1 { for h in 0..5 { if k.free(x, y + h, *z) { k.put(x, y + h, *z, st(CHAIN_LINK, shape::PANE)) } } } }
    draws(k, [rx as f32 + 1.2, f + 2.4, rows[1].1 as f32 - 0.6], still, |s| {
        for (i, (what, z)) in rows.iter().enumerate() {
            let z = *z as f32;
            s.stack(what, 21 + i as i32, [rx as f32, f, z], rz - rx as f32, enamel);
            // (whatever has been led across since: over the tops of them, from one to the next)
            for (a, b, sag, r) in [(1.1, 1.7, 0.5, 0.05), (2.6, 2.2, 0.8, 0.035), (3.4, 3.7, 0.35, 0.06)] { s.hose([rx as f32 + a, f + 5.04, z + 0.6], [rx as f32 + b, f + 5.04, z + 3.4], sag, r) }
        }
    });
    // ---- and there was no end of it, and so they have gone on over there, up against the stairs, as high as the ceiling. The numbers go on as well
    let (z0, n) = (q.wz.0 + if big { 4 } else { 3 }, if big { 7 } else { 6 });
    for z in z0..z0 + n { for h in 0..5 { if k.free(4, y + h, z) { k.put(4, y + h, z, st(CHAIN_LINK, shape::PLATE + W as u16)); if h == 0 { k.put(4, y, z, st(m.beam, shape::BEAM_Z)) } } } }
    draws(k, [6.2, f + 2.4, z0 as f32 + n as f32 * 0.5], still, |s| {
        s.rack([4.12, f, z0 as f32 + 0.05], n as f32 - 0.1, 21 + rows.len() as i32, enamel);
        if hand { let z = z0 as f32 + n as f32 * 0.62; s.steps([6.0, f, z], [5.04, f + 4.6, z], 0.42) }
    });
    // ---- overhead, for there was room there
    larder(k, q, m, ways);
    // (one bulb to an aisle, at the head of it, over the number; and whoever goes in had better know what they have come for)
    let mut v: Vec<((i32, i32, i32), Lamp, bool)> = rows.iter().map(|(_, z)| ((rx - 1, y + 3, *z), Lamp::Bulb([rx as f32 - 0.02, f + 4.2, *z as f32 + 0.5]), true)).collect();
    v.push(((2, y + 3, 2), Lamp::Bulb([1.02, f + 4.2, 2.5]), true));
    v.push(((q.two[3] as i32, y + 3, 13), Lamp::Bulb([q.two[3], f + 5.5, 13.5]), true));
    v.push(((5, y + 3, z0 - 1), Lamp::Bulb([4.6, f + 4.4, z0 as f32 + 0.1]), true));
    v.extend(theirs_too(k, q, m, 2));
    lamps(k, &v);
    if hand {
        k.prop(p::STOOL, rz - 0.6, f, rows[1].1 as f32 - 0.5, 0.3);
        set(k, &[p::RADIO, p::BOOK], rz - 0.45, f, rows[1].1 as f32 - 1.3, 3.0);
    }
    if m.tale.faces { faces(k, q, m) }
    // ---- whoever sews has seen to it that it is like home over there
    if big {
        k.prop(p::DUMMY, 11.6, f, 15.6, 0.4);
        if hand {
            set(k, &[p::MENDING, p::BASKET], 12.5, f, 14.7, 0.6);
            set(k, &[p::SIDE_TABLE, p::STOOL], 11.4, f, 14.3, 0.0);
        }
    } else {
        k.prop(p::DUMMY, 10.1, f, 14.4, 0.4);
    }
}
/// What hangs under the ceiling there. It is let down as far as those who go by on the rail leave room for it, and that is not far enough: one has to stoop. With one sort of people it is in nets, for they
/// could never throw one away without looking at it first; the others have bars, and everything on them is as long as what hangs beside it.
fn larder(k: &mut Work, q: &Plan, m: &Stuff, ways: &Ways) {
    let (f, w, d) = (feet(2), q.w as f32, q.d as f32);
    let (west, east, south) = (q.wx.0 as f32 - 1.2, q.wx.1 as f32 + 2.2, q.wz.1 as f32 + 2.6);
    let over = q.mid().0 + faces_at(q, m);
    let kuro = k.o.culture == 3;
    // (over the western half, and along the south and the east; and not before the faces)
    let mut spots: Vec<([f32; 2], usize)> = vec![];
    for i in 0..6 { for x in [6.9, west - 0.9] { spots.push(([x, q.wz.0 as f32 + 0.6 + 2.5 * i as f32], 0)) } }
    for i in 0..((w - 12.0) / 2.6) as i32 { for z in [south, d - 2.2] { spots.push(([10.8 + 2.6 * i as f32, z], 1)) } }
    for i in 0..4 { spots.push(([east, q.wz.0 as f32 + 0.8 + 2.9 * i as f32], 1)) }
    let spots: Vec<([f32; 2], usize)> = spots.into_iter().filter(|([x, z], _)| !(m.tale.faces && *z > q.wz.1 as f32 + 1.0 && (x - over).abs() < 5.4) && *x > 5.2).collect();
    for side in 0..2usize {
        let here: Vec<[f32; 2]> = spots.iter().filter(|s| s.1 == side).map(|s| s.0).collect();
        let Some(o) = here.get(here.len() / 2) else { continue };
        draws(k, [o[0], f + 3.2, o[1]], Motion::Swing { axis: 0, far: 0.003, every: 9.7, late: 0.3 * side as f32 }, |s| {
            for (i, [x, z]) in here.iter().enumerate() {
                let h = |k: i64| hash01(0x1A4D, &[i as i64, side as i64, k, m.dice as i64]);
                let (x, z) = (x + if kuro { 0.0 } else { 0.7 * (h(0) - 0.5) }, z + if kuro { 0.0 } else { 0.6 * (h(1) - 0.5) });
                if !kuro && h(2) < 0.55 {
                    // a net, by its four corners, and as many in it as it will hold
                    let (a, b, low) = (0.95 + 0.25 * h(3), 0.72 + 0.2 * h(4), f + 2.15 + 0.3 * h(5));
                    if ![(-a, -b), (a, -b), (a, b), (-a, b), (0.0, 0.0)].iter().all(|(u, v)| [low, low + 1.0, low + 1.8].iter().all(|y| ways.free([x + u, *y, z + v], 0.12))) { continue }
                    let sag = |u: f32, v: f32| [x + a * u, low + 1.15 * u.abs().max(v.abs()).powf(1.8) + 0.06 * (h((u * 9.0 + v * 31.0) as i64) - 0.5), z + b * v];
                    let at = [-1.0f32, -0.55, 0.0, 0.55, 1.0];
                    for u in at.windows(2) { for v in at.windows(2) { s.sheet([sag(u[0], v[0]), sag(u[0], v[1]), sag(u[1], v[1]), sag(u[1], v[0])], "bio_grate", hx(0xB0A080)) } }
                    for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let c = sag(u, v); s.bar(c, [x + a * u * 0.8, f + 6.3, z + b * v * 0.8], 0.02, "rope", BARE) }
                    for j in 0..11i64 {
                        let g = |k: i64| hash01(0x1A4E, &[i as i64, side as i64, j, k, m.dice as i64]);
                        let (turn, c) = (g(0) * std::f32::consts::TAU, hide(g(1)));
                        let (px, pz) = (x + (g(2) - 0.5) * a * 1.2, z + (g(3) - 0.5) * b * 1.2);
                        let up = low + 0.12 + 0.05 * j as f32 + 0.5 * ((px - x) / a).abs().max(((pz - z) / b).abs()).powf(1.8);
                        let (dx, dz, leg) = (turn.sin(), turn.cos(), g(4) < 0.4);
                        let l = if leg { 0.44 } else { 0.32 };
                        let bow = 0.1 + 0.16 * g(5);
                        s.horn(&[[px - dx * l, up + 0.02, pz - dz * l], [px - dx * l * 0.4, up + bow, pz - dz * l * 0.4], [px + dx * l * 0.1, up + bow * 1.1, pz + dz * l * 0.1], [px + dx * l, up, pz + dz * l]], &[0.05, if leg { 0.09 } else { 0.065 }, 0.05, 0.035], 6, "plastic", c);
                        // (one of them has got its hand through)
                        if j == 3 || j == 7 { s.arm([px, low + 0.1, pz], [px + dx * 0.05, low - 0.24, pz + dz * 0.05], [0.1, -1.0, 0.0], c) }
                    }
                } else if !kuro && h(2) < 0.72 {
                    // backs. There is no call for them at all, and they are what lasts longest
                    for j in -1..=1 {
                        let (px, low) = (x + 0.42 * j as f32, f + 2.2 + 0.5 * h(10 + j as i64));
                        if ![low, low + 0.8, low + 1.4].iter().all(|y| ways.free([px, *y, z], 0.2)) { continue }
                        let (a, b) = (s.at([px, low + 1.25, z]), s.at([px, low, z]));
                        let (t, c) = (s.s.bone, s.s.tint);
                        s.m.spine(a, b, 8, 2.9, [0.3, 0.0, 1.0], 3.0, t, c);
                        s.bar([px, low + 1.2, z], [px, f + 6.3, z], 0.02, "chain", BARE);
                    }
                } else {
                    // a bar, and on it whatever has a hook
                    let (long, y) = (1.05, f + if kuro { 3.55 } else { 3.2 + 0.4 * h(6) });
                    if ![-1.0f32, 0.0, 1.0].iter().all(|u| [y - 1.3, y - 0.6, y].iter().all(|v| ways.free([x + long * u, *v, z], 0.16))) { continue }
                    s.horn(&[[x - long - 0.12, y + 0.1, z], [x + long + 0.12, y + 0.1, z]], &[0.028], 6, "brushed", BARE);
                    for e in LR { s.bar([x + e * long, y + 0.1, z], [x + e * long, f + 6.3, z], 0.03, "steel_dark", BARE) }
                    let leg = h(7) < 0.45;
                    for j in 0..5 {
                        let g = |k: i64| hash01(0x1A4F, &[i as i64, side as i64, j as i64, k, m.dice as i64]);
                        if !kuro && g(0) < 0.15 { continue }
                        let l = if leg { 1.14 } else { 0.86 } + if kuro { 0.0 } else { 0.2 * (g(1) - 0.5) };
                        s.hung([x - long + 0.2 + 0.425 * j as f32, y, z], if kuro { 0.0 } else { (g(2) - 0.5) * 2.4 }, l, leg, if kuro { hx(0x9AA0A8) } else { hide(g(3)) });
                    }
                }
            }
        });
    }
}
/// How far from the middle of the south wall they hang the faces.
fn faces_at(q: &Plan, m: &Stuff) -> f32 {
    if q.w > 30 && m.tale.side(0) == 1 && sits(m) == 1 { -2.0 } else { 0.0 }
}
/// Faces. They are the first thing that is taken off, and there is no call for them; and nobody has ever liked to throw one away. Somebody began to hang them up, quite neatly, with a name to each. That was a
/// long time ago. There have been more and more of them, and it has got away from them: closer, and one over the other, and round the corner; and the last of them stand on the floor, with a plate each on
/// which nobody has written anything yet. Somebody puts candles there, and nobody says who.
fn faces(k: &mut Work, q: &Plan, m: &Stuff) {
    let (y, f, d) = (FEET[2], feet(2), q.d as f32);
    let (t, kuro) = (k.o.tier, k.o.culture == 3);
    let cx = q.mid().0 + faces_at(q, m);
    k.fill((cx as i32 - 5, y, q.d - 1), (cx as i32 + 5, y + 5, q.d - 1), if kuro { CLAD_BLACK } else { m.wall[2] });
    if kuro || t == 4 {
        // one row, behind glass, all of them at one height. They have numbers. (Whoever has the money for it has learnt that from the others, only that there it is panelling and brass)
        let x0 = cx - 3.3;
        let (frame, rod) = if kuro { ("cladding_black", "steel_dark") } else { ("panel_dark", "brass") };
        k.put(cx as i32, y + 3, q.d - 2, st(if kuro { NEON_BAR_WHITE } else { NEON_BAR_AMBER }, shape::BEAM_X));
        draws(k, [cx, f + 1.8, d - 2.4], Motion::Still, |s| {
            s.slab([x0 - 0.3, f + 0.98, d - 1.5], [x0 + 6.9, f + 1.04, d - 1.0], frame, BARE);
            s.slab([x0 - 0.3, f + 2.02, d - 1.5], [x0 + 6.9, f + 2.08, d - 1.0], frame, BARE);
            for i in [0, 3, 6] { s.bar([x0 - 0.27 + 1.19 * i as f32, f + 1.0, d - 1.48], [x0 - 0.27 + 1.19 * i as f32, f + 2.06, d - 1.48], 0.03, rod, BARE) }
            for i in 0..12i32 {
                let x = x0 + 0.02 + 0.596 * i as f32;
                let c = s.at([x, f + 1.62, d - 1.12]);
                s.m.mask(c, glam::Quat::IDENTITY, 7.4, "plastic", hx(0xD8DCE0));
                s.words(&format!("{:04}", 400 + m.dice + i * 7), [x, f + 1.2, d - 1.03], N, 0.09, hx(0xC8D0D8));
            }
        });
        return;
    }
    let names: [&str; 16] = ["ADA", "JUNE", "BO", "IVY", "TOM", "NAN", "LOT 9", "ROSE", "UNA", "MAX", "KIT", "DOT", "SAL", "IDA", "GUS", "REX"];
    // (from the one end it goes wrong towards the other; and which that is, is another matter in every house)
    let e = if m.tale.side(3) == 1 { 1.0 } else { -1.0 };
    let pier = (cx - e * 4.0).floor() as i32;
    for h in 0..5 { k.put(pier, y + h, q.d - 2, st(m.pier, shape::PANEL + S as u16)) }
    let lit = (cx + e * 1.4).floor() as i32;
    k.put(lit, y + 1, q.d - 2, CANDLE);
    draws(k, [cx + e * 0.8, f + 1.7, d - 2.6], Motion::Still, |s| {
        let face = |s: &mut Pen, at: At, roll: f32, back: f32, n: f32| {
            let p = s.at(at);
            s.m.mask(p, glam::Quat::from_rotation_z(roll) * glam::Quat::from_rotation_x(back), 6.6, "plastic", hide(n));
        };
        let end = d - 1.09;
        for j in 0..7i64 {
            let mut u = 0.0f32;
            for i in 0..26i64 {
                let h = |k: i64| hash01(0xFACE, &[i, j, k, m.dice as i64]);
                let far = u / 7.2;
                // so far apart, and no nearer as long as somebody still measured it
                u += 0.47 - 0.2 * far.powi(2) + 0.09 * far * (h(8) - 0.5);
                if far > 1.0 { break }
                // (the upper rows have only been begun where the lower ones were full)
                if j > 4 && far < 0.42 + 0.13 * (j - 5) as f32 || j == 4 && far < 0.16 { continue }
                let (x, y) = (cx + e * (3.75 - u), f + 1.52 + 0.44 * j as f32 + far * far * 0.34 * (h(2) - 0.5) - 0.05 * far * j as f32);
                let written = far < 0.72;
                s.card([x, y - 0.2, d - 1.02], N, (0.3, 0.085), "brass", if written { BARE } else { hx(0xB8A888) });
                if written && j < 5 { s.words(names[((h(4) * 16.0) as usize + j as usize) % 16], [x, y - 0.2, d - 1.03], N, 0.052, hx(0x28241C)) }
                // (one of them has been fetched after all)
                if h(0) < 0.05 { s.bar([x, y + 0.1, d - 1.0], [x, y + 0.12, d - 1.06], 0.015, "brushed", BARE); continue }
                face(s, [x, y, end], (h(3) - 0.5) * (0.06 + 1.1 * far * far), 0.0, h(5));
                if far > 0.45 && h(6) < (far - 0.35) * 1.3 { face(s, [x + 0.13 * (h(7) - 0.5), y - 0.12 - 0.1 * h(9), end - 0.13], (h(10) - 0.5) * 1.3, -0.12, h(11)) }
            }
        }
        // round the corner
        let px = pier as f32 + if e > 0.0 { 1.0 } else { 0.0 };
        for j in 0..9i64 {
            let h = |k: i64| hash01(0xFACF, &[j, k, m.dice as i64]);
            let p = s.at([px + e * 0.07, f + 1.2 + 0.34 * j as f32, d - 1.27 + 0.1 * (h(0) - 0.5)]);
            s.m.mask(p, glam::Quat::from_rotation_y(-e * 1.571) * glam::Quat::from_rotation_z((h(1) - 0.5) * 0.9), 6.6, "plastic", hide(h(2)));
            face(s, [pier as f32 + 0.28 + 0.44 * h(3), f + 1.0 + 0.36 * j as f32, d - 1.6], (h(4) - 0.5) * 1.1, 0.0, h(5));
        }
        // over a pipe, by whatever they had for a string
        let (a, b) = (cx - e * 3.2, cx + e * 0.4);
        s.horn(&[[a, f + 4.72, d - 1.5], [b, f + 4.72, d - 1.5]], &[0.075], 7, "cast_black", BARE);
        for i in 0..9i64 {
            let h = |k: i64| hash01(0xFAD0, &[i, k, m.dice as i64]);
            let (x, down) = (a + (b - a) * (i as f32 + 0.3 + 0.4 * h(0)) / 9.4, 0.3 + 0.34 * h(1));
            s.bar([x, f + 4.74, d - 1.5], [x, f + 4.72 - down + 0.1, d - 1.5], 0.008, "rope", BARE);
            face(s, [x, f + 4.68 - down, d - 1.5], (h(2) - 0.5) * 0.5, 0.0, h(3));
        }
        // and on the floor, against the wall. Those are this year's
        for i in 0..7i64 {
            let h = |k: i64| hash01(0xFAD1, &[i, k, m.dice as i64]);
            let x = cx - e * (0.6 + 0.4 * i as f32 + 0.12 * h(0));
            face(s, [x, f + 0.2, d - 1.2 - 0.1 * h(1)], (h(2) - 0.5) * 0.7, 0.3, h(3));
            s.card([x + 0.05, f + 0.012, d - 1.52 - 0.08 * h(4)], 5, (0.3, 0.085), "brass", hx(0xB8A888));
        }
        // ---- a ledge, with what has run down over it in sixty years; and a bench. It has been sat hollow
        s.slab([cx - 3.4, f + 0.94, d - 1.62], [cx + 3.8 * e.max(0.0) + 3.4 * (-e).max(0.0), f + 1.0, d - 1.02], "tarred", BARE);
        for x in [-2.9, -0.9, 1.1, 3.0] { s.bar([cx + x, f + 0.94, d - 1.5], [cx + x, f + 0.6, d - 1.02], 0.05, "tarred", BARE) }
        for i in 0..24i64 {
            let h = |k: i64| hash01(0xCA4D, &[i, k, m.dice as i64]);
            let (x, z, high) = (cx + (h(0) - 0.5) * 6.2, d - 1.1 - 0.46 * h(1), 0.03 + 0.2 * h(2) * h(2));
            s.horn(&[[x, f + 1.0, z], [x, f + 1.02, z], [x, f + 1.0 + high, z]], &[0.06 + 0.05 * h(3), 0.026, 0.024], 6, "ceramic", hx(0xE8DCB8));
            if h(4) < 0.5 { let l = 0.1 + 0.36 * h(5); s.horn(&[[x, f + 1.01, d - 1.62], [x, f + 0.98, d - 1.64], [x + 0.02, f + 1.0 - l, d - 1.64]], &[0.045, 0.036, 0.008], 5, "ceramic", hx(0xE8DCB8)) }
        }
        s.candle([lit as f32 + 0.5, f + 1.0, d - 1.5]);
        if t < 4 {
            let z = d - 4.3;
            for i in 0..9 {
                // (nobody sits at the ends of it)
                let (u, x) = ((i as f32 - 4.0) / 4.5, cx + 0.2 * (i as f32 - 4.0));
                let top = f + 0.46 - 0.045 * (1.0 - u * u * 1.2).max(0.0);
                s.slab([x - 0.101, top - 0.055, z - 0.17], [x + 0.101, top, z + 0.17], "grey_planks", BARE);
            }
            for x in [-0.72f32, 0.72] { for v in LR { s.bar([cx + x, f + 0.42, z + v * 0.08], [cx + x * 1.08, f, z + v * 0.17], 0.06, "grey_planks", BARE) } }
        }
    });
}

// ---------------------------------------------------------------- the third

/// Where they are broken. One does not hear oneself speak there, and so everybody has got used to writing things up. There is iron on the walls as high as anything flies; and at noon they sit down,
/// in the middle of it, under the one lamp they have paid for themselves.
fn breaking(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let (y, f, w, d) = (FEET[3], feet(3), q.w as f32, q.d as f32);
    let still = Motion::Still;
    let (hand, neat) = (!kuro && t < 4, kuro || t == 4);
    let chalk = if kuro { hx(0xB8C0C8) } else { hx(0xD8D0C0) };
    // ---- iron plate, and none of it as it was put up
    for h in 0..3 {
        let sort = |a: i32| if kuro { STEEL_DARK } else if (a * 5 + h * 3 + m.dice) % 9 == 0 { if t < 2 { RUST_PLATE } else { STEEL_DARK } } else { RIVETED };
        for x in 1..q.w - 1 { k.soft(x, y + h, 1, st(sort(x), shape::PLATE + N as u16)) }
        for z in 2..q.wz.0 - 1 { k.soft(q.w - 2, y + h, z, st(sort(z), shape::PLATE + E as u16)) }
    }
    // ---- one shaft for all of them, along the wall under the ceiling, and a belt from it to each. It was never switched off since it was put in, for nobody is sure that it would start again
    let (sy, sz) = (f + 4.75, 3.3);
    let (a, b) = (q.three[0] - 2.4, q.three[2] + 2.6);
    let wheels = [(q.three[0] + 1.7, 0.42), (q.three[1] - 0.2, 0.62), (q.three[2] - 0.6, 0.5)];
    let mid = [(a + b) * 0.5, sy, sz];
    draws(k, mid, Motion::Spin { axis: 0, rate: 0.7 }, |s| {
        s.horn(&[[a, sy, sz], [b, sy, sz]], &[0.055], 8, "cast_black", BARE);
        for (x, r) in wheels { let c = s.at([x, sy, sz]); s.m.flywheel(c, [1.0, 0.0, 0.0], r * 32.0, 7.0, 5, if s.s.tier < 2 { "rust_heavy" } else { "cast_black" }, BARE) }
        for x in [a + 0.6, (a + b) * 0.5 + 1.4, b - 0.5] { s.horn(&[[x - 0.05, sy, sz], [x + 0.05, sy, sz]], &[0.11], 8, "steel_dark", BARE); s.bar([x, sy - 0.14, sz], [x, sy + 0.14, sz], 0.04, "brass", BARE) }
    });
    // (swept into the corner, and up against the wall, every evening; and never taken away)
    let (hx0, hz, r) = (w - 1.0, 1.0, 3.9);
    let high = |x: f32, z: f32| { let far = (x - hx0).hypot(z - hz) / r; if far >= 1.0 || neat { 0.0 } else { 2.7 * (1.0 - far).powf(1.25) + 0.24 * (hash01(0x5C49, &[(x * 2.0).round() as i64, (z * 2.0).round() as i64]) - 0.4) } };
    draws(k, [mid[0], sy - 0.9, sz + 0.4], still, |s| {
        for x in [a + 0.25, q.three[0] + 3.4, q.three[1] + 2.9, b - 0.2] {
            s.bar([x, sy + 0.1, sz], [x, f + 6.6, sz], 0.09, "cast_black", BARE);
            s.horn(&[[x - 0.09, sy, sz], [x + 0.09, sy, sz]], &[0.13], 8, "cast_black", BARE);
        }
        for (x, r) in wheels {
            // (leather, sewn, and sewn again)
            for (e, sag) in [(1.0, 0.0), (-1.0, -0.12)] {
                let v: Vec<[f32; 2]> = (0..=5).map(|i| { let u = i as f32 / 5.0; [sy + e * r + (-1.9 - e * r * 0.35) * u + sag * (u * std::f32::consts::PI).sin(), sz + 2.7 * u] }).collect();
                for p in v.windows(2) { s.sheet([[x - 0.1, p[0][0], p[0][1]], [x - 0.1, p[1][0], p[1][1]], [x + 0.1, p[1][0], p[1][1]], [x + 0.1, p[0][0], p[0][1]]], "leather", hx(0xB0A498)) }
            }
        }
        // ---- the hoses have been hung up on whatever there was; and what comes out of them has been let lie
        for (i, (x, z, r)) in [(q.three[0] - 1.2, 5.6, 0.07), (q.three[1] + 1.4, 6.7, 0.06), (q.three[2] - 1.6, 5.6, 0.08), (q.three[2] + 1.2, 5.6, 0.05)].into_iter().enumerate() {
            s.hose([x - 0.6, f + 5.7, 1.3], [x + 0.2, f + 4.3, z], 0.9, r);
            if !neat { s.pool([x + 0.3 - 0.4 * i as f32, f + 0.012, 3.0 + 0.4 * (i % 2) as f32], 0.5 + 0.12 * i as f32, 20 + i as i64, "steam", GRIME) }
        }
        s.hill([hx0 - r, hz, hx0, hz + r], 0.5, "cinder", |x, z| (f + high(x, z), high(x, z) > 0.03), |x, z| hx(0xB09A88).scale(0.8 + 0.4 * hash01(0x5C48, &[(x * 2.0) as i64, (z * 2.0) as i64])));
        // (and on top of that there lies some of it that was not worth breaking twice)
        // (all of that is with the one sort of people. The others have a chute for it)
        for i in 0..if neat { 0 } else { 9i64 } {
            let h = |k: i64| hash01(0x5C4A, &[i, k, m.dice as i64]);
            let (a, far) = (0.2 + 1.2 * h(0), 0.9 + 2.2 * h(1));
            let (x, z) = (hx0 - a.sin() * far, hz + a.cos() * far);
            let (sn, cs) = (h(2) * std::f32::consts::TAU).sin_cos();
            let y = f + high(x, z);
            s.arm([x, y - 0.03, z], [x + sn * 0.24, y + 0.05 + 0.26 * h(3), z + cs * 0.24], [sn, 0.2 - h(4), cs], hide(h(5)).scale(0.7));
        }
        for i in 0..if neat { 0 } else { 7i64 } {
            let h = |k: i64| hash01(0xD057, &[i, k]);
            let c = s.at([3.0 + (w - 9.0) * (i as f32 + 0.6 * h(0)) / 7.0, f, 1.5]);
            let r = 14.0 + 14.0 * h(1);
            s.m.lathe(c, [0.0, 1.0, 0.0], &[[r, 0.0], [r * 0.62, r * 0.16], [r * 0.2, r * 0.32], [0.0, r * 0.34]], 9, "cinder", hx(0xA08C7C));
        }
        // ---- what one reaches in with, so as not to have to reach in
        let x = if big { 6.2 } else { 1.9 };
        if !hand {
            s.tools([x, f + 0.4, 1.14], S, 5, &|i| t < 4 && i != 3);
        } else {
            for i in 0..5i64 {
                let (x, long) = (x + 0.24 * i as f32, [2.7, 2.4, 2.8, 2.2, 2.6][i as usize]);
                let lean = 0.1 * (hash01(0x4004, &[i]) - 0.5);
                s.bar([x, f + 0.02, 1.62], [x + lean, f + long, 1.2], 0.045, if i % 2 == 0 { "rust_heavy" } else { "spruce_planks" }, BARE);
                let o = [x + lean, f + long, 1.2];
                if i % 2 == 0 {
                    let hook = [[0.0, 0.0], [0.0, 0.16], [0.1, 0.26], [0.2, 0.18], [0.19, 0.06]].map(|p: [f32; 2]| [o[0] + p[0], o[1] + p[1], o[2]]);
                    s.horn(&hook, &[0.024, 0.024, 0.024, 0.02, 0.004], 5, "steel_dark", BARE);
                } else {
                    s.slab([o[0] - 0.13, o[1], o[2] - 0.02], [o[0] + 0.13, o[1] + 0.3, o[2] + 0.02], "steel_dark", BARE);
                }
            }
            // ---- and what they put over their ears, if they think of it
            for i in 0..3 {
                let x = (if big { 20.0 } else { 14.6 }) + 0.42 * i as f32;
                s.bar([x, f + 1.98, 1.1], [x, f + 1.96, 1.3], 0.02, "brushed", BARE);
                if i == 1 { continue }
                s.horn(&[[x - 0.09, f + 1.74, 1.24], [x - 0.08, f + 1.93, 1.24], [x, f + 1.985, 1.24], [x + 0.08, f + 1.93, 1.24], [x + 0.09, f + 1.74, 1.24]], &[0.013], 5, "steel_dark", BARE);
                for e in LR { s.horn(&[[x + e * 0.06, f + 1.72, 1.24], [x + e * 0.12, f + 1.72, 1.24]], &[0.055], 8, "plastic", hx(0xC87A28)) }
            }
        }
        for (x, z, n, what) in [(q.three[0], 11.0, "5", "JAW"), (q.three[1] - 1.0, 12.5, "6", "HAMMER"), (q.three[2], 10.9, "7", "BOX")] {
            s.words(n, [x + 0.5, f + 0.012, z], 5, 0.62, chalk);
            s.words(what, [x - 0.34, f + 0.012, z], 5, 0.24, chalk);
        }
        if m.tale.board { score(s, q, m) }
        for (i, (dx, dz, h)) in [(1, 0, 0), (1, 0, 1), (1, 1, 1), (1, 1, 2), (1, 1, 0)].into_iter().enumerate() {
            let at = [w - 2.02 - dx as f32, f + 0.5 + h as f32, d - 4.5 - dz as f32];
            s.words(&format!("{} KG", if kuro { 64 } else { 61 + (i as i32 * 17 + m.dice) % 40 }), at, W, 0.17, chalk);
        }
    });
    // ---- light, and all of it low, and behind something: they carry it to where they are, and so whatever they are at stands black before it
    let mut v = vec![];
    for (x, h) in [(q.three[0] + 2.8, 3), (q.three[1] + 2.6, 3), (q.three[2] - 3.4, 3)] { v.push(((x as i32, y + h, 1), Lamp::Lantern(2.6), true)) }
    v.push(((q.w - 2, y + 1, q.stack as i32 - 3), Lamp::Lantern(1.6), true));
    v.push(((q.teeth.0 as i32 + 3, y, q.teeth.1 as i32 + 3), Lamp::Lantern(0.0), true));
    v.push(((q.mid().0 as i32 + 4, y + if big { 1 } else { 3 }, q.d - 2), Lamp::Lantern(if big { 1.6 } else { 2.6 }), true));
    // ---- at noon. They sit on what they have made that morning; it is still warm. And they play for eyes
    if hand {
        let (tx, tz) = if big { (23.2, 13.7) } else { (18.8, 12.7) };
        let top = f + 0.84;
        k.prop(p::CARD_TABLE, tx, f, tz, 0.0);
        set(k, &[p::KNUCKLEBONES, p::DICE_CUP, p::CARDS, p::BACKGAMMON, p::IVORY_CHESS], tx, top, tz + 0.02, 0.2);
        set(k, &[p::MUG, p::TEACUP], tx + 0.66, top, tz - 0.3, 0.5);
        set(k, &[p::CRUST, p::BREAD], tx - 0.55, top, tz - 0.34, 1.0);
        set(k, &[p::CHAIR, p::STOOL], tx + 0.25, f, tz + 0.95, 0.1);
        let seats = [(-1.42f32, 0.06f32, 1.06f32), (1.4, -0.12, 2.9), (-0.2, -1.02, 2.05)];
        for (x, z, turn) in seats { k.prop(p::SCRAP_BALE, tx + x, f, tz + z, turn) }
        draws(k, [tx, f + 2.1, tz], still, |s| {
            for (i, (x, z, _)) in seats.into_iter().enumerate() {
                let (x, z, y) = (tx + x, tz + z, f + 0.72);
                s.horn(&[[x, y, z], [x, y + 0.03, z], [x, y + 0.09, z], [x, y + 0.13, z]], &[0.24, 0.31, 0.31, 0.2], 8, ["patchwork", "ticking", "gingham"][i], BARE);
            }
            for (n, (x, z)) in [(7i64, (-0.42f32, 0.06f32)), (4, (0.4, -0.14)), (9, (0.06, -0.3))] {
                for i in 0..n {
                    let h = |k: i64| hash01(0xE7E, &[n, i, k]);
                    let (x, z) = (tx + x + 0.14 * (h(0) - 0.5), tz + z + 0.12 * (h(1) - 0.5));
                    let r = 0.62;
                    let c = s.at([x, top + 0.02, z]);
                    s.m.lathe(c, [h(2) - 0.5, 0.8, h(3) - 0.5], &[[0.0, -r], [r * 0.8, -r * 0.55], [r, 0.0], [r * 0.8, r * 0.55], [r * 0.42, r * 0.9]], 7, "ceramic", BARE);
                    s.m.lathe(c, [h(2) - 0.5, 0.8, h(3) - 0.5], &[[r * 0.44, r * 0.9], [0.0, r * 1.06]], 7, "plastic", hx([0x2A5A9A, 0x3A7A3A, 0x6A4020, 0x282828][(h(4) * 4.0) as usize % 4]));
                }
            }
            // (somebody has written on the cloth whose cup that is)
            s.words(["HOB", "RAKE", "SNIPS"][m.dice as usize % 3], [tx + 0.55, top + 0.004, tz + 0.3], 5, 0.07, hx(0x3A2A1C));
        });
        v.push(((tx as i32, y + 2, tz as i32), Lamp::Shade(4.4), true));
    } else {
        v.push(((q.w - 8, y, 12), Lamp::Lantern(0.0), true));
    }
    lamps(k, &v);
    // (what has been swept there is as much in one's way as a wall is)
    for x in q.w - 5..q.w - 1 {
        for z in 1..5 {
            let low = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().map(|(a, b)| high(x as f32 + a, z as f32 + b)).fold(f32::MAX, f32::min);
            let n = ((low - 0.05) * 2.0).floor() as i32;
            for h in 0..n / 2 { k.put(x, y + h, z, CINDER) }
            if n > 0 && n % 2 == 1 { k.put(x, y + n / 2, z, st(CINDER, shape::SLAB)) }
        }
    }
    k.prop(p::BARROW, w - 7.7, f, 2.7, 0.25);
    if hand { k.prop(p::BROOM, w - 6.95, f, 1.3, 2.0) }
    // (and what has been pressed waits by the chimney, each with its weight)
    for (dx, dz, high) in [(0, 0, 4), (1, 0, 3), (0, 1, 2), (1, 1, 3)] {
        for h in 0..if kuro { 3 } else { high } { k.soft(q.w - 2 - dx, y + h, q.d - 5 - dz, SHELL_BALE) }
    }
}
/// How many it were. It is wiped in the evening, all but the last line. (With the others it wipes itself, and there is no last line. What has come in has gone out.)
fn score(s: &mut Pen, q: &Plan, m: &Stuff) {
    let (f, big, exact) = (feet(3), q.w > 30, s.s.kuro || s.s.tier == 4);
    let x = match (big, m.tale.side(4)) { (true, 0) => 12.9, (true, _) => 19.8, (false, 0) => 8.4, _ => 13.6 };
    s.slab([x - 1.0, f + 1.0, 1.13], [x + 1.0, f + 2.6, 1.18], if exact { "steel_dark" } else { "spruce_planks" }, BARE);
    s.card([x, f + 1.8, 1.19], S, (1.84, 1.44), "cladding_black", hx(0x8A9490));
    let n = 50 + m.dice % 14;
    let lines = if exact { [("IN", 400 + m.dice % 90), ("OUT", 400 + m.dice % 90), ("LEFT", 0)] } else { [("TODAY", n), ("YESTERDAY", n - 3), ("BEST", n + 19 + m.dice % 17)] };
    let ink = if exact { hx(0xD8E8F0) } else { hx(0xE8E4D8) };
    s.m.glow = exact;
    for (i, (what, n)) in lines.into_iter().enumerate() {
        let y = f + 2.3 - 0.42 * i as f32;
        s.words(what, [x - 0.8 + what.len() as f32 * 0.052, y, 1.2], S, 0.13, ink);
        let n = if exact { format!("{n:03}") } else { n.to_string() };
        s.words(&n, [x + 0.72 - 0.08 * n.len() as f32, y, 1.2], S, 0.2, ink);
    }
    s.m.glow = false;
    // (and a rag on a nail beside it, and a stump of chalk on a string)
    if !exact {
        s.sheet([[x + 1.12, f + 2.3, 1.16], [x + 1.1, f + 1.84, 1.2], [x + 1.34, f + 1.8, 1.2], [x + 1.26, f + 2.3, 1.16]], "cloth", hx(0x8A8478));
        s.bar([x - 1.08, f + 2.5, 1.16], [x - 1.1, f + 1.6, 1.17], 0.008, "rope", BARE);
        s.bar([x - 1.1, f + 1.6, 1.17], [x - 1.1, f + 1.53, 1.17], 0.022, "plaster_white", BARE);
    }
}

// ---------------------------------------------------------------- the lowest

/// The fire. It has no lamp of its own and has never needed one: there are the ovens, and the pot, and what runs from the ones to the other. Whoever has worked down there for long enough does not go
/// up any more in the evening, and one can see that.
fn fire(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let (y, f, d) = (FEET[4], feet(4), q.d as f32);
    let still = Motion::Still;
    // ---- three old ones in the north wall, from before there was a crucible. In one there is always something burning; one is shut; and the third has gone out, and somebody has moved into it
    let ovens = if big { [6, 14, 22] } else { [5, 12, 19] };
    let lives = t < 4;
    for (i, x) in ovens.into_iter().enumerate() {
        for a in -3..=3i32 {
            for z in 1..=2 {
                // (it is burnt as high as somebody can reach, and over that it is only black)
                for h in 0..=4 { k.put(x + a, y + h, z, if a.abs() == 3 { m.pier } else if h == 4 { m.wall[4] } else if kuro { CONCRETE_DARK } else { FIRE_BRICK }) }
            }
            if !kuro && a.abs() < 3 { k.put(x + a, y + 5, 0, FIRE_BRICK) }
        }
        for a in -1..=1 {
            for z in 1..=2 { for h in 0..=1 { k.put(x + a, y + h, z, AIR) } }
            if i == 0 {
                k.put(x + a, y, 1, EMBER);
                k.put(x + a, y + 1, 1, HOT_STEEL);
                k.put(x + a, y, 2, st(EMBER, shape::SLAB));
            }
            // (what is behind the doors of that one is not to be seen. It is only to be seen that it is there)
            if i == 1 { for h in 0..=1 { k.put(x + a, y + h, 1, CAST_BLACK); k.put(x + a, y + h, 2, SLAG) } }
        }
        for a in -1..=1 { for z in 1..=2 { k.put(x + a, y - 1, z, m.floor[4]) } }
        k.put(x, y + 2, 2, if i == 1 { m.wall[4] } else { AIR });
        k.put(x, y + 2, 1, SOOT_BRICK);
        let o = [x as f32 + 0.5, f + 1.6, 4.2];
        draws(k, o, still, |s| {
            let x = o[0];
            let bone = (s.s.bone, s.s.tint);
            // the mouth of it: cast in one piece, and whoever modelled it had seen something
            for e in LR {
                s.horn(&[[x + e * 1.72, f, 3.1], [x + e * 1.78, f + 1.2, 3.22], [x + e * 1.5, f + 2.3, 3.3], [x + e * 0.8, f + 2.95, 3.24], [x, f + 3.1, 3.2]], &[0.17, 0.14, 0.15, 0.12, 0.16], 7, bone.0, bone.1);
                for j in 0..4 {
                    let u = f + 0.35 + 0.62 * j as f32;
                    s.horn(&[[x + e * 1.74, u, 3.2], [x + e * 2.3, u + 0.24, 3.16], [x + e * 2.62, u + 0.02, 3.02]], &[0.07, 0.055, 0.02], 5, bone.0, bone.1);
                }
            }
            let (l, r) = (s.at([x - 1.35, f + 2.24, 3.12]), s.at([x + 1.35, f + 2.24, 3.12]));
            if i == 0 { s.m.teeth(l, r, 9, 13.0, 4.4, [0.0, -1.0, 0.12], bone.0, bone.1) }
            s.plate(&(i + 1).to_string(), [x, f + 3.5, 3.02], S, 0.4);
            // its two doors. One pair is shut, and one sees between them what is in there; one stands open, and has for years; and of the third one of the two is drawn to, by whoever sleeps behind it
            let shut = |s: &mut Pen, e: f32| {
                s.slab([x + e * 0.04, f + 0.02, 3.01], [x + e * 1.54, f + 2.1, 3.14], "cast_black", BARE);
                for j in 0..4 { let u = f + 0.3 + 0.5 * j as f32; s.bar([x + e * 0.2, u, 3.17], [x + e * 1.35, u, 3.17], 0.07, "rust_heavy", BARE) }
                s.horn(&[[x + e * 0.16, f + 1.05, 3.2], [x + e * 0.16, f + 1.05, 3.34]], &[0.05], 7, "brass", BARE);
            };
            let open = |s: &mut Pen, e: f32| {
                s.sheet([[x + e * 1.55, f + 2.1, 3.2], [x + e * 1.55, f + 0.06, 3.2], [x + e * 2.4, f + 0.06, 4.3], [x + e * 2.4, f + 2.1, 4.3]], "cast_black", BARE);
                for j in 0..4 { let u = f + 0.3 + 0.5 * j as f32; s.bar([x + e * 1.62, u, 3.24], [x + e * 2.36, u, 4.24], 0.07, "rust_heavy", BARE) }
            };
            match i {
                0 => open(s, -1.0),
                1 => {
                    for e in LR { shut(s, e) }
                    s.lit(|s| for j in 0..4 { let u = f + 0.55 + 0.5 * j as f32; s.card([x, u, 3.15], S, (0.1, 0.42), "red_hot", BARE); for e in LR { s.card([x + e * 0.8, u, 3.146], S, (0.9, 0.05), "red_hot", BARE) } });
                }
                _ if kuro && lives => { shut(s, 1.0); s.sheet([[x - 1.5, f + 2.05, 3.1], [x - 1.5, f + 0.05, 3.1], [x - 0.28, f + 0.05, 3.62], [x - 0.28, f + 2.05, 3.62]], "cast_black", BARE) }
                _ => open(s, 1.0),
            }
            if i == 2 && lives { s.candle([ovens[2] as f32 - 0.5, f, 2.5]) }
            if i == 2 {
                s.card([x - 1.0, f + 2.55, 3.02], S, (0.74, 0.3), "paper", BARE);
                s.words("OUT OF USE", [x - 1.0, f + 2.55, 3.03], S, 0.075, hx(0x9A2A22));
                // and a pair of shoes before it, side by side. (The others have been put where nobody sees them)
                if lives { for e in LR { let (x, z) = if kuro { (x + 0.9, 2.5) } else { (x + 0.75, 3.3) }; s.horn(&[[x + e * 0.07, f + 0.05, z], [x + e * 0.07, f + 0.05, z + 0.12], [x + e * 0.075, f + 0.035, z + 0.24]], &[0.045, 0.05, 0.035], 6, "leather", hx(0x7A5A48)) } }
            }
        });
    }
    if lives {
        let x = ovens[2] as f32 + 0.5;
        k.prop(p::BEDROLL, x + 0.25, f, 1.72, 1.0);
        set(k, &[p::PINNED_PRINTS, p::SAMPLER, p::PAINTING], x - 0.3, f + 0.62, 1.05, 2.0);
        set(k, &[p::TOY], x + 1.2, f, 2.5, 0.5);
        k.put(ovens[2] - 1, y, 2, CANDLE);
    }
    gutter(k, q, m, ovens);
    // (and what is in the pot shines as well, out of the mouth of it and up the shaft)
    k.put(q.mid().0 as i32, y + 2, q.mid().1 as i32, st(HOT_STEEL, shape::CARPET));
    // (between the one that burns and the one that is shut, for there it dries. Which way round is up to whoever has hung it up)
    if m.tale.line { washing(k, ovens[0], ovens[1], m.tale.side(1) == 1) }
    heap(k, q, m);
    if m.tale.five { fifth(k, q, m, if m.tale.side(2) == 0 { 7 } else { 13 }) }
    // ---- and behind the pot, before the foot of the chimney, there is a sitting room. The bricks have been taken out there, one stands closer that way; and it is theirs, and one knocks
    let x = q.w - 3;
    for z in q.d - 3..q.d - 1 {
        for h in 0..=1 { k.put(x, y + h, z, AIR) }
        k.put(x + 1, y, z, EMBER);
        k.put(x + 1, y + 1, z, if z == q.d - 2 { EMBER } else { SOOT_BRICK });
        k.put(x + 1, y + 2, z, SOOT_BRICK);
    }
    if kuro || t == 4 { hearth_tools(k, q) } else { parlour(k, q) }
    // ---- the water comes in along the south wall. It is black, and it is warm, and it does not go anywhere
    let (a, b) = (if big { 13 } else { 12 }, q.w - 9);
    for x in a..b {
        for z in q.d - 3..q.d - 1 {
            k.put(x, y - 1, z, WATER);
            k.put(x, y - 2, z, CAST_BLACK);
        }
        k.put(x, y - 1, q.d - 4, m.rib);
    }
    let (x0, x1) = (a as f32, b as f32);
    draws(k, [x1 - 2.0, f + 0.6, d - 3.2], still, |s| {
        // (there is oil on it, from one end to the other, and it only leaves a hand's breadth free along the edge; and in that one sees the fire)
        let ragged = |i: i32, e: f32| d - 2.0 + e * (0.72 + 0.22 * hash01(0x0117, &[i as i64, e as i64, m.dice as i64]));
        for i in 0..((x1 - x0) * 1.6) as i32 {
            let (u, v) = (x0 + 0.06 + i as f32 / 1.6, (x0 + 0.06 + (i + 1) as f32 / 1.6).min(x1 - 0.04));
            s.sheet([[u, f - 0.112, ragged(i, -1.0)], [u, f - 0.112, ragged(i, 1.0)], [v, f - 0.112, ragged(i + 1, 1.0)], [v, f - 0.112, ragged(i + 1, -1.0)]], "obsidian", hx(0xB0A8B4));
        }
        s.lit(|s| for i in 0..9i64 {
            let h = |k: i64| hash01(0x0118, &[i, k]);
            s.card([x1 - 0.5 - 3.6 * h(0), f - 0.104, d - 2.0 + 1.3 * (h(1) - 0.5)], 4, (0.3 + 0.7 * h(2), 0.022), "plaster_white", hx([0x7A2A08, 0x5A1C06, 0x9A3C10][i as usize % 3]));
        });
        // a plank over it, that gives; and what they skim it with, for something always comes up
        let x = x0 + 3.4;
        s.slab([x - 0.17, f + 0.01, d - 4.2], [x + 0.17, f + 0.07, d - 1.02], "tarred", BARE);
        for z in [d - 3.95, d - 1.3] { s.slab([x - 0.2, f + 0.07, z - 0.05], [x + 0.2, f + 0.1, z + 0.05], "rust_heavy", BARE) }
        let (p, e) = ([x1 - 2.6, f + 0.32, d - 3.6], [x1 - 1.1, f + 2.0, d - 1.06]);
        s.bar(p, e, 0.045, "oak_planks", BARE);
        for i in 0..10 {
            let a = [i, i + 1].map(|i| (i as f32 / 10.0 * std::f32::consts::TAU).sin_cos()).map(|(u, v)| [p[0] - 0.2 + u * 0.24, p[1] - 0.18 + v * 0.05, p[2] - 0.24 + v * 0.24]);
            s.horn(&a, &[0.018], 4, "steel_dark", BARE);
        }
        let c = [p[0] - 0.2, p[1] - 0.18, p[2] - 0.24];
        s.sheet([[c[0] - 0.2, c[1] + 0.04, c[2] + 0.2], [c[0] - 0.2, c[1] - 0.04, c[2] - 0.2], [c[0] + 0.2, c[1] - 0.04, c[2] - 0.2], [c[0] + 0.2, c[1] + 0.04, c[2] + 0.2]], "bio_grate", BARE);
    });
    if t == 0 { k.prop(p::DRIP_BUCKET, b as f32 - 0.5, f, d - 3.6, 0.3) }
}
/// What runs out of the ovens. It goes along a gutter to the pot, two metres wide and nearly white where it comes out, and by the time it gets there it is a red line with a skin on it. It is the only
/// thing in that floor that glows. There are plates over it to cross by, and in one place a grating, that lays bars of light on the vault.
fn gutter(k: &mut Work, q: &Plan, m: &Stuff, ovens: [i32; 3]) {
    let (y, f) = (FEET[4], feet(4));
    let (a, b, end) = (ovens[0], ovens[1], (q.mid().1 - 3.0) as i32);
    // cell by cell, and how far it has come by then: out of the one, across, and down to the pot; and a thread of it from under the doors of the other
    let turn = 5.0 + (b + 1 - a) as f32;
    let mut v: Vec<(i32, i32, f32)> = vec![];
    for z in 3..=8 { for x in [a, a + 1] { v.push((x, z, (z - 3) as f32)) } }
    for x in a + 2..=b + 1 { for z in [7, 8] { v.push((x, z, 5.0 + (x - a) as f32)) } }
    for z in 3..=6 { v.push((b, z, 1.0 + 2.5 * (z - 3) as f32)) }
    for z in 9..=end { for x in if z < 14 { b } else { b + 1 }..=b + 1 { v.push((x, z, turn + (z - 8) as f32)) } }
    let all = turn + (end - 8) as f32;
    let plate = |x: i32, z: i32| z == 10 || x == (a + b) / 2 && z > 6;
    let grid = |x: i32, z: i32| (11..=13).contains(&z) && x >= b;
    for (x, z, far) in &v {
        let (x, z, u) = (*x, *z, far / all);
        if grid(x, z) {
            k.put(x, y - 1, z, GRATE);
            k.put(x, y - 2, z, HOT_STEEL);
        } else {
            k.put(x, y - 1, z, if plate(x, z) { RIVETED } else { st(if u < 0.5 { HOT_STEEL } else if u < 0.8 { MAGMA } else { SLAG }, shape::SLAB) });
        }
    }
    let is = |x: i32, z: i32| v.iter().any(|c| (c.0, c.1) == (x, z));
    draws(k, [b as f32 + 1.0, f + 1.4, 8.6], Motion::Still, |s| {
        for (x, z, far) in &v {
            let (cx, cz, u) = (*x as f32 + 0.5, *z as f32 + 0.5, far / all);
            if !plate(*x, *z) && !grid(*x, *z) {
                // (yellow, orange, red; and none of it is as bright as the one before)
                let mix = |a: Rgb, b: Rgb, k: f32| Rgb((a.0 as f32 + (b.0 as f32 - a.0 as f32) * k) as u8, (a.1 as f32 + (b.1 as f32 - a.1 as f32) * k) as u8, (a.2 as f32 + (b.2 as f32 - a.2 as f32) * k) as u8);
                let c = if u < 0.45 { mix(hx(0xFFF0B0), hx(0xFF9A48), u / 0.45) } else { mix(hx(0xFF9A48), hx(0x7A1608), (u - 0.45) / 0.55) };
                s.lit(|s| s.card([cx, f - 0.488, cz], 4, (1.0, 1.0), "red_hot", c));
                // a skin on it, that gets thicker
                for i in 0..(u * 4.6) as i64 {
                    let h = |k: i64| hash01(0x5C1A, &[*x as i64, *z as i64, i, k]);
                    s.pool([cx + 0.6 * (h(0) - 0.5), f - 0.478 + 0.004 * i as f32, cz + 0.6 * (h(1) - 0.5)], 0.13 + 0.26 * h(2) * u, *x as i64 * 31 + *z as i64 + i, "cast_black", hx(0x5A4A48));
                }
            }
            for (n, (dx, dz)) in DIR.into_iter().enumerate() {
                if is(x + dx, z + dz) { continue }
                // its lip: cast in lengths of a metre, and worn hollow by everybody who has ever put a foot on it
                let (px, pz) = (cx + dx as f32 * 0.55, cz + dz as f32 * 0.55);
                let (wx, wz) = if n % 2 == 0 { (0.5, 0.09) } else { (0.09, 0.5) };
                s.slab([px - wx, f - 0.02, pz - wz], [px + wx, f + 0.07, pz + wz], "cast_black", BARE);
            }
        }
        // ---- what the grating does to the vault
        let rib = |x: i32| x % 4 == m.dice % 4;
        for i in 0..9 {
            let z = 9.6 + 0.62 * i as f32;
            for j in -1..4i32 {
                let x = b + j;
                let far = ((x as f32 - b as f32 - 0.5).abs() * 0.34 + (i as f32 - 4.0).abs() * 0.16).min(0.95);
                let h = f + if rib(x) { 5.98 } else { 6.48 };
                s.lit(|s| s.sheet([[x as f32, h, z], [x as f32, h, z + 0.2], [x as f32 + 1.0, h, z + 0.2], [x as f32 + 1.0, h, z]], "plaster_white", hx(0x7A2C08).scale(1.0 - far)));
            }
        }
    });
}
/// It is warm enough there to dry things on a line. (The others have four hooks for that, and what hangs on them is four times the same.)
fn washing(k: &mut Work, a: i32, b: i32, back: bool) {
    let (f, a, b, exact) = (feet(4), a as f32 + 3.6, b as f32 - 2.6, k.o.culture == 3 || k.o.tier == 4);
    draws(k, [(a + b) * 0.5, f + 2.0, 3.6], Motion::Swing { axis: 0, far: 0.03, every: 5.1, late: 0.2 }, |s| {
        let z = 3.0;
        let u = |k: f32| if back { b - (b - a) * k } else { a + (b - a) * k };
        if exact {
            s.bar([a - 0.1, f + 2.75, z], [b + 0.1, f + 2.75, z], 0.04, "steel_dark", BARE);
            for i in 0..4 { s.coat([u(0.14 + 0.24 * i as f32), f + 2.66, z], 1.57, 1.3, 0.4, "cloth_twill", hx(0x3A3E48)) }
            return;
        }
        s.hose([a - 0.1, f + 2.75, z], [b + 0.1, f + 2.75, z], 0.12, 0.014);
        s.coat([u(0.24), f + 2.62, z], 0.12, 0.95, 0.42, "cloth", hx(0x8A8C90));
        s.sheet([[u(0.46), f + 2.64, z], [u(0.46), f + 1.9, z + 0.03], [u(0.62), f + 1.92, z - 0.02], [u(0.62), f + 2.63, z]], "gingham", BARE);
        for (k, c) in [(0.7, 0xB0A890), (0.76, 0xB0A890), (0.86, 0x6A4A3A), (0.93, 0x6A4A3A)] { s.horn(&[[u(k), f + 2.64, z], [u(k), f + 2.44, z], [u(k), f + 2.34, z], [u(k) + 0.1, f + 2.3, z]], &[0.045, 0.05, 0.05, 0.03], 6, "knit", hx(c)) }
        for k in [0.12, 0.36, 0.47, 0.61, 0.7, 0.76, 0.86, 0.93] { s.slab([u(k) - 0.012, f + 2.58, z - 0.03], [u(k) + 0.012, f + 2.7, z + 0.03], "oak_planks", BARE) }
    });
}
/// What waits to be burnt. It has been waiting for longer than anybody has been there, and by now it is all of one colour, and has slopes, and a path goes over it. What is in it one only sees when one
/// has stood there for a while; and then one would sooner that it had been the other thing.
fn heap(k: &mut Work, q: &Plan, m: &Stuff) {
    let big = q.w > 30;
    let (y, f) = (FEET[4], feet(4));
    let (hx0, hz, rx, rz) = if big { (24.0f32, 11.4f32, 5.6f32, 4.5f32) } else { (20.0, 10.8, 4.6, 3.9) };
    let own = |x: f32, z: f32, n: i64| {
        // (it rises and falls by itself, about as far as one can step)
        let (x, z) = (x / 1.7, z / 1.7);
        let (a, b, u, v) = (x.floor(), z.floor(), x - x.floor(), z - z.floor());
        let h = |i: f32, j: f32| hash01(0x3EA9, &[(a + i) as i64, (b + j) as i64, n, m.dice as i64]);
        (h(0.0, 0.0) * (1.0 - u) + h(1.0, 0.0) * u) * (1.0 - v) + (h(0.0, 1.0) * (1.0 - u) + h(1.0, 1.0) * u) * v
    };
    let (from, to) = ([hx0 - rx, hz + 1.7], [hx0 + rx * 0.8, hz - 1.5]);
    let path = |x: f32, z: f32| {
        let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
        let u = (((x - from[0]) * dx + (z - from[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        (u, (x - from[0] - dx * u).hypot(z - from[1] - dz * u))
    };
    // ---- three things stand in it, on the floor. It has come up round them, about as far as to the middle of each, and there it has stopped. (There must be no bed among them: wherever there is a bed the
    // town puts somebody to live)
    let what: [(&[u16], [f32; 4]); 3] = [(&[p::SWING], [hx0 - rx * 0.3, hz + rz * 0.54, 0.17, -0.44]), (&[p::PIANO, p::BATH, p::CRADLE], [hx0 + rx * 0.58, hz + rz * 0.6, 2.28, 0.0]), (&[p::STATUE, p::DUMMY], [hx0 - rx * 0.7, hz - rz * 0.27, 2.7, 0.0])];
    let found: Vec<(u16, [f32; 4])> = what.into_iter().filter_map(|(of, at)| of.iter().copied().find(|t| theirs(k, *t)).map(|t| (t, at))).collect();
    let high = |x: f32, z: f32| {
        let r = ((x - hx0) / rx).hypot((z - hz) / rz);
        if r >= 1.0 { return 0.0 }
        let h = (3.5 * (1.0 - r.powf(1.6)) * (0.66 + 0.6 * own(x, z, 1)) - 0.1).max(0.0);
        let h = found.iter().fold(h, |h, (t, at)| h.min(DEFS[*t as usize].size[1] / 32.0 * 0.55 + at[3] + 0.95 * ((x - at[0]).hypot(z - at[1]) - 0.6).max(0.0)));
        // (somebody goes over it, always the same way, to get at whatever lies on top)
        let (u, off) = path(x, z);
        let k = ((off - 0.3) / 0.7).clamp(0.0, 1.0);
        let low = h.min(2.1 * (1.0 - (2.0 * u - 1.1).powi(2)).max(0.0));
        low + (h - low) * k * k * (3.0 - 2.0 * k)
    };
    let mut stands: Vec<[f32; 4]> = vec![];
    for (t, [x, z, turn, up]) in &found {
        k.prop(*t, *x, f + up, *z, *turn);
        let [w, _, d] = DEFS[*t as usize].size.map(|v| v / 64.0 + 0.2);
        if DEFS[*t as usize].solid { stands.push([*x, *z, w, d]) }
    }
    for x in 1..q.w - 1 {
        for z in 4..q.wz.0 - 2 {
            let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
            let far = |s: &[f32; 4]| { let r = s[2].max(s[3]); (cx - s[0]).abs() < r + 0.5 && (cz - s[1]).abs() < r + 0.5 };
            if stands.iter().any(far) { continue }
            let low = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.5, 0.5)].iter().map(|(a, b)| high(x as f32 + a, z as f32 + b)).fold(f32::MAX, f32::min);
            let n = ((low - 0.04) * 2.0).floor() as i32;
            for h in 0..n / 2 { k.soft(x, y + h, z, ASH) }
            if n > 0 && n % 2 == 1 { k.soft(x, y + n / 2, z, st(ASH, shape::SLAB)) }
        }
    }
    let kuro = k.o.culture == 3;
    draws(k, [hx0 - 2.6, f + 3.6, hz + 1.0], Motion::Still, |s| {
        s.hill([hx0 - rx, hz - rz, hx0 + rx, hz + rz], 0.62, "ash", |x, z| (f + high(x, z), high(x, z) > 0.02), |x, z| {
            let (n, (_, off)) = (own(x * 2.0, z * 2.0, 2), path(x, z));
            hx(0xEADCCC).scale((0.76 + 0.26 * n) * if off < 0.55 { 0.76 } else { 1.0 })
        });
        // ---- and they have been in there for as long as it has. They are the same grey as everything
        let ash = |n: f32| { let c = hide(n); Rgb((c.0 as u16 / 4 + 140) as u8, (c.1 as u16 / 4 + 130) as u8, (c.2 as u16 / 4 + 122) as u8) };
        for i in 0..30i64 {
            let h = |k: i64| hash01(0x3EA8, &[i, k, m.dice as i64]);
            let (a, r) = (h(0) * std::f32::consts::TAU, h(1).sqrt() * 0.9);
            let (x, z) = (hx0 + a.sin() * r * rx, hz + a.cos() * r * rz);
            let on = high(x, z);
            if on < 0.35 || path(x, z).1 < 0.6 { continue }
            let (p, c) = ([x, f + on, z], ash(h(2)));
            let turn = h(3) * std::f32::consts::TAU;
            let (dx, dz) = (turn.sin(), turn.cos());
            match i % 5 {
                0 | 1 => { let up = 0.16 + 0.42 * h(4); s.arm([p[0], p[1] - 0.12, p[2]], [p[0] + dx * 0.16, p[1] + up, p[2] + dz * 0.16], [dx * 0.6, 0.8 - h(5), dz * 0.6], c) }
                2 | 3 => {
                    // (a leg, from the thigh to somewhere below the knee)
                    let at = |out: f32, up: f32| [p[0] + dx * out, p[1] + up, p[2] + dz * out];
                    let knee = at(0.4, 0.1 + 0.2 * h(4));
                    s.horn(&[at(0.0, -0.08), at(0.2, 0.05), knee], &[0.06, 0.085, 0.05], 7, "plastic", c);
                    s.horn(&[knee, at(0.62, -0.08)], &[0.05, 0.035], 6, "plastic", c.scale(0.9));
                }
                _ => { let c0 = s.at([p[0], p[1] + 0.05, p[2]]); s.m.mask(c0, glam::Quat::from_rotation_y(turn) * glam::Quat::from_rotation_x(0.9 + 0.8 * h(4)), 6.4, "plastic", c) }
            }
        }
        // a shovel, where whoever had it left it
        let (x, z) = (from[0] + 1.3, from[1] - 0.7);
        let at = f + high(x, z);
        s.bar([x, at + 0.16, z], [x - 0.34, at + 1.36, z + 0.2], 0.04, "oak_planks", BARE);
        s.slab([x - 0.43, at + 1.34, z + 0.17], [x - 0.27, at + 1.39, z + 0.23], "oak_planks", BARE);
        s.sheet([[x - 0.12, at + 0.3, z - 0.02], [x - 0.04, at - 0.1, z - 0.02], [x + 0.18, at - 0.1, z + 0.06], [x + 0.12, at + 0.3, z + 0.04]], "steel_dark", BARE);
        // two that go from the wall to the pot, over everybody's heads, and have been getting longer
        let (cx, cz) = q.mid();
        for (a, b, sag, r) in [(8.0, 1.6, 0.7, 0.13), (9.4, 2.3, 1.1, 0.09)] { s.hose([q.w as f32 - 1.1, f + 5.7, a], [cx + b, f + 6.2, cz - 3.4], sag, r) }
        if kuro { s.words("UNSORTED", [hx0 - rx + 0.2, f + 0.012, hz + rz + 0.6], 5, 0.4, hx(0x9AA0A8)) }
    });
}
/// There is a fifth one, in the west wall. It has been bricked up, and not by anybody they know. It has a number like all the others, and the gutter goes there as well. Somebody comes and sits before it,
/// with a lamp of their own, and has been counting. (The others have a counter for that. Quite low down, where one would have to kneel to do it, there is one stroke that was made by hand.)
fn fifth(k: &mut Work, q: &Plan, m: &Stuff, at: i32) {
    let (y, f) = (FEET[4], feet(4));
    let (t, kuro) = (k.o.tier, k.o.culture == 3);
    let hand = !kuro && t < 4;
    // (there is nothing else on that wall, for a good way to either side)
    k.fill((0, y, at - 4), (0, y + 5, at + 5), m.wall[4]);
    if kuro { k.fill((0, y, at - 4), (0, y + 1, at + 5), CLAD_BLACK) }
    k.fill((0, y, at - 1), (0, y + 3, at + 2), if kuro { CLAD_BLACK } else { GOTHIC_BRICK });
    k.fill((0, y, at), (0, y + 2, at + 1), if kuro { BLACK_BRICK } else { CRACKED_BRICK });
    // the gutter: cold, and full of what was the last to come along it
    let a = if q.w > 30 { 6 } else { 5 };
    let mut v: Vec<(i32, i32)> = (1..=a).map(|x| (x, at + 1)).collect();
    v.extend(if at < 8 { at + 2..9 } else { 9..at + 1 }.map(|z| (a, z)));
    for (x, z) in &v { k.put(*x, y - 1, *z, st(CINDER, shape::SLAB)) }
    let z = at as f32 + 1.0;
    if hand {
        k.put(1, y, at - 1, CANDLE);
        set(k, &[p::CHAIR, p::STOOL], 2.7, f, z - 0.75, 2.86);
        set(k, &[p::MUG, p::TEACUP], 2.2, f, z - 1.62, 0.7);
    }
    draws(k, [1.7, f + 1.3, z - 1.0], Motion::Still, |s| {
        for e in LR { s.horn(&[[1.02, f, z + e * 1.12], [1.05, f + 1.9, z + e * 1.12], [1.05, f + 2.7, z + e * 0.8], [1.04, f + 3.1, z]], &[0.11, 0.1, 0.1, 0.13], 6, if s.s.kuro { "cladding_black" } else { "gothic_trim" }, BARE) }
        s.plate("5", [1.0, f + 3.74, z], E, 0.62);
        for (x, z) in &v {
            for (n, (dx, dz)) in DIR.into_iter().enumerate() {
                if v.contains(&(x + dx, z + dz)) || *x == 1 && dx < 0 || (*x, z + dz) == (a, 8) { continue }
                let (px, pz) = (*x as f32 + 0.5 + dx as f32 * 0.55, *z as f32 + 0.5 + dz as f32 * 0.55);
                let (wx, wz) = if n % 2 == 0 { (0.5, 0.09) } else { (0.09, 0.5) };
                s.slab([px - wx, f - 0.02, pz - wz], [px + wx, f + 0.07, pz + wz], "cast_black", BARE);
            }
        }
        if !hand {
            // six figures, and it goes on by itself; and a line one had better not step over
            s.slab([1.0, f + 1.36, z - 0.72], [1.12, f + 1.84, z + 0.72], "steel_dark", BARE);
            let n = format!("{:06}", 3104 + m.dice * 7);
            for (i, c) in n.chars().enumerate() {
                let u = z + 0.55 - 0.22 * i as f32;
                s.card([1.125, f + 1.6, u], E, (0.19, 0.34), "cladding_black", hx(0x808890));
                s.lit(|s| s.words(&c.to_string(), [1.13, f + 1.6, u], E, 0.24, hx(0xD8E8F0)));
            }
            s.slab([2.5, f + 0.002, z - 1.6], [2.58, f + 0.008, z + 1.6], "plaster_white", hx(0xB8BCC4));
            s.bar([1.03, f + 0.22, z - 0.4], [1.03, f + 0.36, z - 0.41], 0.016, "plaster_white", hx(0xE8E0D0));
            return;
        }
        // one of the bricks has been got out again
        s.card([1.012, f + 1.46, z + 0.3], E, (0.3, 0.15), "cladding_black", hx(0x080808));
        s.slab([1.1, f, z + 0.18], [1.24, f + 0.1, z + 0.48], "cracked_brick", BARE);
        // ---- what somebody has counted: over the bricks themselves, from the hand of whoever sits there; and what was done first has nearly gone
        for row in 0..7i64 {
            for i in 0..13i64 {
                let h = |k: i64| hash01(0x57A0, &[row, i, k, m.dice as i64]);
                let far = i as f32 / 12.0 + 0.2 * (row as f32 / 6.0 - 0.5).abs();
                if far > 0.5 && h(9) < (far - 0.5) * 1.5 { continue }
                let (u, v) = (z - 1.02 + 0.36 * i as f32 + 0.05 * h(0), f + 2.2 - 0.29 * row as f32 + 0.05 * h(1));
                if (v - f - 1.46).abs() < 0.2 && (u - z - 0.2).abs() < 0.3 { continue }
                let (long, ink) = (0.13 - 0.05 * far, hx(0xF4ECDC).scale((1.05 - 0.86 * far).clamp(0.16, 1.0)));
                let thick = 0.026 - 0.012 * far.min(1.0);
                for j in 0..4 { let (a, b) = (u + 0.058 * j as f32 + 0.012 * h(2 + j), 0.02 * (h(6 + j) - 0.5)); s.bar([1.022, v - long, a], [1.022, v + long, a + b], thick, "plaster_white", ink) }
                s.bar([1.034, v - long * 0.7, u - 0.05], [1.034, v + long * 0.7, u + 0.24], thick, "plaster_white", ink);
            }
        }
        // the lamp, that they bring down with them: a hoop, a foot, and a bit of glass
        let (x, z1) = (1.5, at as f32 - 0.5);
        let c = s.at([x, f, z1]);
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, 0.0], [6.6, 0.0], [6.8, 1.4], [3.0, 2.6], [2.6, 4.0], [0.0, 4.0]], 9, "brass", BARE);
        s.horn(&[[x, f + 0.12, z1], [x, f + 0.22, z1], [x, f + 0.48, z1], [x, f + 0.62, z1]], &[0.08, 0.115, 0.1, 0.06], 7, "lamp_warm", hx(0xFFDCA8));
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[4.2, 20.5], [5.4, 21.0], [2.2, 24.0], [0.0, 24.4]], 9, "brass", BARE);
        for i in 0..4 { let (u, v) = (i as f32 * 1.571 + 0.4).sin_cos(); s.bar([x + u * 0.13, f + 0.1, z1 + v * 0.13], [x + u * 0.12, f + 0.66, z1 + v * 0.12], 0.012, "brass", BARE) }
        // and their coat is on a nail
        let z = z - 1.95;
        s.bar([1.0, f + 1.98, z], [1.14, f + 2.0, z], 0.022, "brushed", BARE);
        s.coat([1.17, f + 1.98, z], 1.57, 1.02, 0.42, "cloth_twill", hx(0x5A4A40));
    });
}
/// The sitting room before the foot of the chimney: theirs, with a rug, and with a clock on the mantelpiece.
fn parlour(k: &mut Work, q: &Plan) {
    let (big, f, w, d) = (q.w > 30, feet(4), q.w as f32, q.d as f32);
    set(k, &[p::SACK_MAT, p::RAG_RUG, p::RUG, p::KNOTTED_CARPET], w - 4.6, f, d - 2.1, 1.0);
    // (where there is less room there is only room for one; whoever sees to the bath has to get past)
    let (seat, sz): (&[u16], f32) = if big { (&[p::BURST_CHAIR, p::PATCHED_SETTEE, p::WING_CHAIR, p::CHESTERFIELD, p::STATE_SETTEE], d - 2.1) } else { (&[p::BURST_CHAIR, p::WING_CHAIR, p::ARMCHAIR], d - 1.5) };
    set(k, seat, w - 6.2, f, sz, 1.0);
    let x = w - if big { 5.3 } else { 7.1 };
    set(k, &[p::CRATE_S], x, f, d - 1.36, 0.1);
    set(k, &[p::MUG, p::TEACUP], x - 0.12, f + 0.53, d - 1.22, 0.4);
    set(k, &[p::CLAY_PIPE, p::BRIAR, p::SNUFFBOX, p::CIGARS], x + 0.1, f + 0.53, d - 1.5, 2.0);
    k.prop(p::NEWSPAPER, w - 5.2, f, d - 2.75, 0.7);
    draws(k, [w - 5.0, f + 2.1, d - 3.0], Motion::Still, |s| {
        // what year it is by it, nobody has looked for some time
        s.calendar([w - 6.3, f + 1.95, d - 1.02], N, 19, "art_sea");
        // slippers
        for e in LR { s.horn(&[[w - 5.35, f + 0.06, sz + e * 0.1], [w - 5.24, f + 0.07, sz + e * 0.1], [w - 5.12, f + 0.045, sz + e * 0.11]], &[0.05, 0.055, 0.04], 6, "velvet", hx(0x6A2A34)) }
        // the mantelpiece, with what one has on a mantelpiece
        let x = w - 3.0;
        s.slab([x - 0.32, f + 2.16, d - 3.3], [x, f + 2.26, d - 1.0], "oak_planks", BARE);
        s.bar([x - 0.06, f + 2.05, d - 3.1], [x - 0.06, f + 2.05, d - 1.0], 0.12, s.s.bone, s.s.tint);
        for z in [d - 3.1, d - 1.12] { s.horn(&[[x - 0.1, f, z], [x - 0.12, f + 1.3, z], [x - 0.1, f + 2.1, z]], &[0.12, 0.08, 0.11], 6, s.s.bone, s.s.tint) }
        // (three ends of candles. They are never lit, for there is light enough)
        for (z, high) in [(d - 2.95, 0.2f32), (d - 2.86, 0.09), (d - 2.76, 0.14)] { s.horn(&[[x - 0.16, f + 2.26, z], [x - 0.16, f + 2.28, z], [x - 0.16, f + 2.26 + high, z]], &[0.045, 0.024, 0.022], 6, "ceramic", hx(0xE8DCB8)) }
        let c = s.at([x - 0.12, f + 2.42, d - 2.1]);
        s.m.mask(c, glam::Quat::from_rotation_y(1.57), 5.6, "plastic", hide(0.12));
    });
    set(k, &[p::CLOCK], w - 3.06, f + 2.85, d - 2.1, 3.0);
    set(k, &[p::MINIATURE, p::LOCKET, p::LUCKY_COIN, p::VASE], w - 3.16, f + 2.27, d - 1.35, 3.0);
}
/// With the others there is no sitting room there. There is what one stirs it with, and round every piece of it a line has been painted on the wall, so that one sees at once which of them is away.
fn hearth_tools(k: &mut Work, q: &Plan) {
    let (f, w, d) = (feet(4), q.w as f32, q.d as f32);
    let none = k.o.tier == 4;
    draws(k, [w - 6.0, f + 1.8, d - 2.4], Motion::Still, |s| {
        s.tools([w - 4.2, f + 0.5, d - 1.02], N, 5, &|i| !none && i != 1);
        s.slab([w - 8.2, f + 0.002, d - 3.06], [w - 3.2, f + 0.008, d - 2.98], "plaster_white", hx(0xB8BCC4));
    });
}

// ---------------------------------------------------------------- upstairs

/// The offices, over the hall and the shop: somebody has to write all of them down. There is one folder to a person, and there have been a good many, and so the walls are full up to the ceiling, and by now
/// it stands on the floor as well. Six of them sit there, with their desks pushed together, and share the one lamp that works; and one of the six does not come any more. When there is something to be
/// celebrated they do that at the glass. There they have the light from the well, and something to look at.
fn offices(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let (w, y, sx) = (q.w as f32, UP as f32, q.split as f32);
    let exact = kuro || t == 4;
    let still = Motion::Still;
    let c = coat(k, m);
    lined(k, (1, 3, q.w - 2, 12), (UP, 12), |h| match (h == UP, kuro) { (true, true) => c.dado, (true, false) => if t >= 3 { PANEL_OAK } else { WAINSCOT }, (_, true) => c.bath, _ => c.wall });
    if c.over != AIR {
        for x in 1..q.w - 1 { for z in 3..13 { k.soft(x, 12, z, st(if !kuro && t < 4 && (x < 4 || x > q.w - 5) { PLASTER_CREAM } else { c.over }, shape::CEIL)) } }
    }
    // ---- shelves, wherever there was a wall; and then across the room as well, one row after another, from the floor to the ceiling, and just far enough from one another
    let part = q.w - 10;
    let wood = if kuro { CLAD_BLACK } else { [GREY_WOOD, SPRUCE, STEEL_DARK, DARK_OAK, PANEL_DARK][t.min(4) as usize] };
    let west: &[(i32, i32, i32)] = if big { &[(4, 4, 7), (7, 4, 7)] } else { &[(4, 4, 7)] };
    let east: &[(i32, i32, i32)] = if big { &[(23, 3, 7), (26, 3, 7), (29, 3, 7)] } else { &[(17, 3, 7), (21, 3, 7)] };
    let north = if big { 7 } else { 5 };
    // (behind them, along the wall to the street, between the one row and the next)
    let between: Vec<(i32, i32)> = east.iter().enumerate().map(|(i, r)| (r.0 + 1, east.get(i + 1).map_or(q.w - 3, |n| n.0 - 1))).collect();
    for h in 0..4 {
        for z in 3..10 { k.put(1, UP + h, z, st(wood, shape::PANEL + W as u16)) }
        for z in 3..8 { k.put(q.w - 2, UP + h, z, st(wood, shape::PANEL + E as u16)) }
        for x in 2..=north { k.put(x, UP + h, 3, st(wood, shape::PANEL + N as u16)) }
        for (a, b) in &between { for x in *a..=*b { k.put(x, UP + h, 3, st(wood, shape::PANEL + N as u16)) } }
        for (x, z0, z1) in west.iter().chain(east) { for z in *z0..=*z1 { k.put(*x, UP + h, z, wood) } }
    }
    // ---- the desks. There is room for six; and in the winter it is warmer so
    let (d0, dz) = (sx - 3.5, 5.52);
    let gone = 1 + m.dice % if exact { 4 } else { 3 };
    let top = y + 0.81;
    if exact {
        for i in 1..5 {
            let x = d0 + 1.7 * i as f32;
            k.prop(p::DESK, x, y, dz, 2.0);
            if i != gone { k.prop(p::COMPUTER, x, top, dz - 0.06, 2.0) }
        }
    } else {
        for i in 1..4 {
            let x = d0 + 1.4 * i as f32;
            for (e, dir) in [(-1.0f32, 0.0f32), (1.0, 2.0)] {
                k.prop(p::DESK, x, y, dz + e * 0.35, dir);
                if e < 0.0 && i == gone { continue }
                set(k, &[p::OFFICE_CHAIR, p::CHAIR, p::STOOL], x + 0.12 * (i - 2) as f32, y, dz + e * [1.2, 1.06, 1.34][i as usize - 1], 2.0 - dir + 2.0 + [0.14, -0.1, 0.24][i as usize - 1] * e);
                let on = (i + (e > 0.0) as i32) % 3;
                if on < 2 { set(k, if on == 0 { &[p::TYPEWRITER] } else { &[p::COMPUTER] }, x + 0.04, top, dz + e * 0.32, dir) } else { k.prop(p::LEDGER, x, top, dz + e * 0.44, dir + 0.1) }
                if i != 2 || e > 0.0 { set(k, &[p::MUG, p::TEACUP, p::PAPER_CUP], x - e * 0.55, top, dz + e * 0.46, x) }
            }
        }
        set(k, &[p::PAPER_BASKET, p::TRASH], d0 + 5.4, y, dz + 0.9, 0.0);
        set(k, &[p::COAT_RACK, p::COAT_NAILS], if big { 9.2 } else { 6.7 }, y, 3.5, 0.0);
    }
    set(k, &[p::COPIER, p::CABINET], if big { 10.8 } else { 8.0 }, y, 3.72, 2.0);
    // ---- where everybody goes first in the morning, and then once every hour
    let kx = if big { 20 } else { 14 };
    for x in kx - 1..=kx { k.put(x, UP, 3, st(if kuro { CLAD_WHITE } else if t >= 3 { PANEL_OAK } else { PANEL_WHITE }, shape::PANEL + N as u16)) }
    let (kf, k1) = (kx as f32, y + 1.0);
    set(k, &[p::COFFEE_MACHINE, p::KETTLE], kf + 0.42, k1, 3.27, 2.0);
    if !exact { for (i, x) in [-0.7f32, -0.42, 0.02].into_iter().enumerate() { set(k, &[p::MUG, p::TEACUP], kf + x, k1, 3.24 + 0.05 * i as f32, i as f32) } }
    set(k, &[p::WATER_COOLER], kf + 1.42, y, 3.5, 2.0);
    // ---- and the glass
    let gz = 12.3;
    // (which end of it they celebrate at; and at the other there are always two chairs)
    let ends = if big { [w - 6.4, 11.4] } else { [w - 5.6; 2] };
    let (px, ox) = if m.tale.side(5) == 0 { (ends[0], ends[1]) } else { (ends[1], ends[0]) };
    if exact {
        // (one does not sit down to it. There is a cup for each of them, and all the cups look the same way)
        if m.tale.party {
            for x in px as i32 - 2..=px as i32 + 1 { k.put(x, UP, 12, st(if kuro { CLAD_WHITE } else { BLACK_MARBLE }, shape::PANEL + S as u16)) }
            for i in 0..6 { set(k, &[p::PAPER_CUP, p::GILT_COFFEE, p::MUG], px.floor() - 1.7 + 0.42 * i as f32, y + 1.0, 12.72, 0.0) }
            set(k, &[p::PARTY_CAKE, p::CAKE], px.floor() + 1.4, y + 1.0, 12.74, 0.0);
        }
    } else if m.tale.party {
        k.prop(p::LONG_TABLE, px, y, gz, 0.0);
        let top = y + 0.78;
        set(k, &[p::PARTY_CAKE, p::CAKE, p::CRUST], px + 0.16, top, gz + 0.08, 0.2);
        set(k, &[p::TROPHY, p::BOTTLE], px + 0.72, top, gz + 0.2, 0.0);
        for (i, (a, b)) in [(-0.62f32, -0.2f32), (-0.24, -0.3), (0.6, -0.24), (-0.74, 0.22)].into_iter().enumerate() { set(k, if i == 1 { &[p::PLATE] } else { &[p::PAPER_CUP, p::TEACUP, p::MUG] }, px + a, top, gz + b, i as f32 * 1.3) }
        for (a, z, dir) in [(-0.66f32, 11.42f32, 2.06f32), (0.06, 11.36, 1.94), (0.98, 11.0, 1.62), (-1.52, 12.02, 1.9), (1.56, 12.1, 2.2)] { set(k, &[p::CHAIR, p::STOOL], px + a, y, z, dir) }
        let pier = (px / 4.0).floor() * 4.0 + 0.5;
        for x in [pier, pier + 4.0] { set(k, &[p::GARLAND], x, y + 3.2, 12.84, 0.0) }
    }
    if !exact {
        // (that is where they have their dinner. They have turned everything round that one can sit on)
        for (a, dir) in [(-0.72f32, 2.1f32), (0.62, 1.86)] { set(k, &[p::CHAIR, p::STOOL], ox + a, y, 12.1, dir) }
        set(k, &[p::SIDE_TABLE, p::STOOL], ox - 0.04, y, 12.5, 0.0);
        set(k, &[p::MUG, p::TEACUP], ox - 0.1, y + if t == 0 { 0.47 } else { 0.69 }, 12.46, 0.6);
        let (a, dir) = if ox > sx { (2.7, 1.75) } else { (2.2, 1.8) };
        set(k, &[p::BURST_CHAIR, p::PATCHED_SETTEE, p::SOFA, p::CHESTERFIELD, p::STATE_SETTEE], ox + a, y, 11.9, dir);
    }
    // ---- what is on the shelves; and what is on the floor before them, and has a number as well
    let mid = d0 + 2.8;
    draws(k, [mid - 2.2, y + 2.4, 8.4], still, |s| {
        s.files([1.5, y, 10.0], E, 7.0, 1, exact);
        s.files([2.0, y, 3.5], S, (north - 1) as f32, 2, exact);
        for (i, r) in west.iter().enumerate() { s.stand(*r, y, i as i64, exact) }
        if exact { return }
        s.worn(&[[9.0, 11.5], [9.5, 9.9], [mid, 8.4], [kf - 1.0, 7.8], [kf + 0.3, 6.0], [kf + 0.4, 4.0]], y + 0.004, 0.42, false, 61);
        for (i, (x, z, n)) in [(2.0f32, 4.6f32, 16), (1.94, 5.6, 25), (3.6, 7.2, 9), (1.9, 8.7, 21), (4.5, 9.4, 31), (4.9, 9.7, 14), (part as f32 - 0.42, 4.2, 23), (part as f32 - 0.8, 5.5, 8), (part as f32 - 0.4, 6.6, 17), (d0 + 0.4, 7.7, 11)].into_iter().enumerate() { s.pile([x, y, z], n, i as i64 + 10 * m.dice as i64) }
        if big { for (i, (x, z, n)) in [(5.4f32, 5.1f32, 12), (6.6, 6.4, 24), (7.5, 9.4, 27), (8.4, 6.0, 9), (8.5, 8.2, 18)].into_iter().enumerate() { s.pile([x, y, z], n, i as i64 + 70 + 10 * m.dice as i64) } }
        for (i, (x, z)) in [(d0 + 5.1, 6.9), (d0 + 5.8, 6.5), (d0 + 5.5, 7.3), (d0 + 4.9, 6.4)].into_iter().enumerate() { let c = s.at([x, y + 0.03, z]); s.m.lathe(c, [0.3 * i as f32, 1.0, 0.4], &[[0.0, -1.0], [1.2, -0.7], [1.4, 0.3], [0.8, 1.1], [0.0, 1.2]], 5, "plaster_white", hx(0xE8E4D8)) }
        // ---- on the desks. A cardigan over the back of a chair, for it is always cold there; what one looks at; and what one takes
        let x = d0 + 1.4;
        s.coat([x - 0.12, y + 1.05, dz + 1.42], 0.14, 0.52, 0.36, "knit", hx(0xA87A8A));
        let f = [x + 0.5, top, dz + 0.3];
        s.sheet([[f[0] - 0.09, f[1] + 0.21, f[2] - 0.05], [f[0] - 0.09, f[1], f[2]], [f[0] + 0.09, f[1], f[2]], [f[0] + 0.09, f[1] + 0.21, f[2] - 0.05]], "dark_planks", BARE);
        s.sheet([[f[0] - 0.07, f[1] + 0.19, f[2] - 0.035], [f[0] - 0.07, f[1] + 0.02, f[2] + 0.006], [f[0] + 0.07, f[1] + 0.02, f[2] + 0.006], [f[0] + 0.07, f[1] + 0.19, f[2] - 0.035]], "art_face", BARE);
        let b = [d0 + 4.62, top, dz + 0.62];
        s.horn(&[[b[0], b[1], b[2]], [b[0], b[1] + 0.01, b[2]], [b[0], b[1] + 0.1, b[2]], [b[0], b[1] + 0.115, b[2]]], &[0.03, 0.036, 0.036, 0.022], 8, "plastic", hx(0xC87828));
        s.horn(&[[b[0], b[1] + 0.115, b[2]], [b[0], b[1] + 0.15, b[2]]], &[0.03], 8, "plastic", hx(0xF0F0EC));
        for i in 0..5 { let h = |k: i64| hash01(0x9117, &[i, k]); s.slab([b[0] - 0.12 - 0.1 * h(0), b[1], b[2] + 0.12 * (h(1) - 0.5)], [b[0] - 0.105 - 0.1 * h(0), b[1] + 0.01, b[2] + 0.02 + 0.12 * (h(1) - 0.5)], "plaster_white", BARE) }
        // ---- and one of them has been cleared, and wiped down; and somebody has put a plant there. It has been given water every day
        let o = [d0 + 1.4 * gone as f32, top, dz - 0.34];
        let c = s.at(o);
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[4.4, 0.0], [4.6, 0.5], [0.0, 0.5]], 10, "ceramic", BARE);
        s.m.lathe(c, [0.0, 1.0, 0.0], &[[2.2, 0.5], [3.0, 4.6], [3.4, 4.6], [3.4, 5.8], [2.8, 5.8], [0.0, 5.2]], 10, "terracotta", BARE);
        for i in 0..9 {
            let h = |k: i64| hash01(0x91A7, &[i, k]);
            let (sn, cs) = (i as f32 / 9.0 * std::f32::consts::TAU + h(0)).sin_cos();
            let (r, up) = (0.16 + 0.12 * h(1), 0.24 + 0.22 * h(2));
            s.horn(&[[o[0], o[1] + 0.16, o[2]], [o[0] + sn * r * 0.4, o[1] + 0.16 + up * 0.8, o[2] + cs * r * 0.4], [o[0] + sn * r, o[1] + 0.16 + up, o[2] + cs * r], [o[0] + sn * r * 1.5, o[1] + 0.12 + up * 0.8, o[2] + cs * r * 1.5]], &[0.008, 0.02, 0.026, 0.004], 4, "plastic", hx([0x5A8A4A, 0x4A7A3E, 0x6A9A58][i as usize % 3]));
        }
    });
    let party = m.tale.party;
    let dice = m.dice;
    draws(k, [px.max(part as f32 + 3.0), y + 2.4, 10.6], still, |s| {
        for (i, (a, b)) in between.iter().enumerate() { s.files([*a as f32, y, 3.5], S, (b - a + 1) as f32, 20 + i as i64, exact) }
        s.files([w - 1.5, y, 3.0], W, 5.0, 5, exact);
        for (i, r) in east.iter().enumerate() { s.stand(*r, y, (west.len() + i) as i64, exact) }
        if exact {
            // (as far as one may go; and what it has come to today, over it)
            for i in 0..12 { s.card([px - 2.75 + 0.5 * i as f32, y + 0.005, 12.1], 4, (0.32, 0.05), "plaster_white", if kuro { hx(0xE8ECF0) } else { hx(0xC8A040) }) }
            if party {
                s.slab([px - 1.5, y + 3.2, 12.8], [px + 1.5, y + 3.9, 12.9], "cladding_black", BARE);
                s.lit(|s| s.words("100000", [px, y + 3.55, 12.79], N, 0.4, if s.s.kuro { hx(0x60F0FF) } else { hx(0xF0D898) }));
            }
            return;
        }
        for (i, (x, z, n)) in [(part as f32 + 1.45, 3.9f32, 22), (part as f32 + 1.4, 5.6, 13), (part as f32 + 0.5, 8.4, 29), (w - 2.0, 3.9, 27), (w - 2.05, 6.1, 15), (w - 2.6, 8.3, 34), (w - 2.2, 8.7, 20)].into_iter().enumerate() { s.pile([x, y, z], n, i as i64 + 40 + 10 * dice as i64) }
        // (a blanket over the one, and a cushion that has got the shape of somebody)
        s.sheet([[ox - 0.94, y + 1.03, 11.86], [ox - 1.0, y + 0.52, 11.76], [ox - 0.5, y + 0.5, 11.76], [ox - 0.52, y + 1.03, 11.86]], "patchwork", BARE);
        s.horn(&[[ox + 0.62, y + 0.5, 12.12], [ox + 0.62, y + 0.54, 12.12], [ox + 0.62, y + 0.6, 12.12]], &[0.17, 0.21, 0.12], 7, "gingham", BARE);
        if !party { return }
        let (a, b) = (px - 3.0, px + 3.0);
        s.hose([a, y + 3.86, 12.62], [b, y + 3.86, 12.62], 0.1, 0.01);
        for (i, ch) in "100 000".chars().enumerate() {
            if ch == ' ' { continue }
            let x = b - 0.6 - (b - a - 1.2) * i as f32 / 6.0;
            let at = [x, y + 3.44, 12.6];
            s.card([x, at[1], 12.604], S, (0.52, 0.66), "plaster_cream", hx(0xD8D0C0));
            s.card([x, at[1], 12.596], N, (0.52, 0.66), "plaster_white", if i % 2 == 0 { hx(0xF0E8D8) } else { hx(0xE8D8B8) });
            s.words(&ch.to_string(), [x, at[1], 12.59], N, 0.44, hx(if i % 2 == 0 { 0xB02A28 } else { 0x2A4A7A }));
        }
        // (balloons. The one has got away, and the other has not got far)
        for (i, (x, y, z, r)) in [(px - 0.9, y + 3.6, 10.4, 6.0), (px + 1.62, y + 1.9, 11.9, 5.6), (px - 1.5, y + 1.75, 11.84, 5.2), (px - 2.4, y + 0.1, 10.2, 3.0)].into_iter().enumerate() {
            let c = s.at([x, y, z]);
            s.m.lathe(c, [0.0, 1.0, 0.0], &[[0.0, -r * 1.2], [r * 0.45, -r * 0.95], [r * 0.95, -r * 0.2], [r * 0.86, r * 0.5], [r * 0.4, r * 0.92], [0.0, r]], 9, "plastic", hx([0xC03A38, 0xE0B030, 0x3A6AA8, 0xC03A38][i]));
            if i < 3 { s.bar([x, y - 0.2, z], [x + 0.03, if i == 0 { y - 1.1 } else { UP as f32 + 1.0 }, z + 0.02], 0.008, "rope", BARE) }
        }
        // ---- how it has gone, month by month. The last one did not fit on the paper any more, and somebody has pasted a strip on at the top
        // (it hangs where they can see it from the table; and if there are files behind it, then nobody has wanted those)
        let (x, z, look) = if px > sx { (w - 1.14, 9.4, W) } else { (west[west.len() - 1].0 as f32 + 1.14, 6.5, E) };
        let (y, e) = (y + 2.35, if look == W { 1.0 } else { -1.0 });
        let at = |u: f32, v: f32, out: f32| [x - e * out, y + v, z + e * u];
        s.card(at(0.0, 0.0, 0.0), look, (1.9, 1.24), "plaster_white", hx(0xF4F0E4));
        s.card(at(0.72, 0.76, 0.004), look, (0.3, 0.34), "plaster_white", hx(0xE0E8E8));
        for i in 0..12 {
            let high = 0.2 + 0.06 * i as f32 + 0.1 * hash01(0x90A, &[i, dice as i64]) + if i == 11 { 0.42 } else { 0.0 };
            s.card(at(-0.78 + 0.137 * i as f32, -0.52 + high * 0.5, 0.01), look, (0.1, high), "plaster_white", if i == 11 { hx(0xB02A28) } else { hx(0x4A6A8A) });
        }
        s.card(at(0.0, -0.53, 0.01), look, (1.7, 0.02), "plaster_white", hx(0x28303C));
    });
}

// ---------------------------------------------------------------- round the well, and over it

/// The yard, where the carts come in. Whatever is not wanted there at the moment has been pushed into two corners, and there it has been piled up until it comes out again at the bottom. In between there is nothing at
/// all but the floor, and a hole in it; and over that the crane, that can reach everything in the house. From the tank to the gate one sees which way they go, for one of the carts drips.
fn court(k: &mut Work, q: &Plan, m: &Stuff) {
    let (big, t, kuro) = (q.w > 30, k.o.tier, k.o.culture == 3);
    let (w, d) = (q.w as f32, q.d as f32);
    let (cx, cz) = q.mid();
    let still = Motion::Still;
    // (the others have it pressed at once, and stack it. So has whoever has the money)
    let exact = kuro || t == 4;
    let sheet = if kuro { CLAD_BLACK } else if t == 0 { RUST_HEAVY } else { RIVETED };
    // ---- a tank. Whatever runs out of them is worth something, too
    let (tx, tz, r) = if big { (28, 20, 2.4) } else { (22, 19, 1.5) };
    let (fx, fz) = (tx as f32, tz as f32);
    k.drum(fx, fz, r, 3, 8, sheet);
    k.disc(fx, fz, r, 2, m.rib);
    k.cone(fx, 9, fz, r + 0.4, 2, 1.0, sheet, None);
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { k.put(tx + a, 1, tz + b, st(m.beam, shape::POST)) }
    // ---- the one corner, by the generator: the carts that have not been unloaded yet, side by side, and close to the wall; barrels; and lime, for the summer. One of the sacks has burst
    let (lx, lz) = (w - 1.96, if big { 29.3 } else { 25.4 });
    k.prop(p::TARPED, lx, 1.0, lz, if exact { 0.0 } else { 0.03 });
    if big { k.prop(p::TARPED, lx - 1.9, 1.0, lz + if exact { 0.0 } else { 0.34 }, if exact { 0.0 } else { -0.06 }) }
    let barrels: &[(f32, f32)] = if exact { &[(-0.1, 0.0), (-0.82, 0.0), (-1.54, 0.0)] } else { &[(-0.1, 0.0), (-0.9, 0.12), (-1.72, -0.1), (-0.42, -0.86), (-1.32, -0.94), (-2.7, 0.3)] };
    for (x, z) in barrels { k.prop(p::BARREL, lx + 0.4 + x, 1.0, lz - 2.16 + z, if exact { 0.0 } else { x * 2.0 }) }
    let sx = lx - if big { 3.5 } else { 1.7 };
    if !exact { for (x, y, z, dir) in [(0.0f32, 1.0, 0.5f32, 0.3f32), (-0.06, 1.0, 0.98, 1.1), (0.02, 1.57, 0.74, 0.7), (-0.5, 1.0, 1.5, 2.2)] { k.prop(p::SACK, sx + x, y, lz + z, dir) } }
    // ---- and the other, behind the stairs, where one does not see it from the gate
    let (hx0, half, zb) = if big { (5.6f32, 3.1f32, d - 1.0) } else { (5.4, 1.9, d - 1.0) };
    let high = |x: f32, z: f32| {
        let (u, v) = (1.0 - ((x - hx0) / half).powi(2), 1.0 - (zb - z) / 4.3);
        if u <= 0.0 || v <= 0.0 || exact { 0.0 } else { 3.5 * u.powf(0.6) * v.powf(1.35) + 0.34 * (hash01(0x5B11, &[(x * 2.0).round() as i64, (z * 2.0).round() as i64, m.dice as i64]) - 0.4) * u }
    };
    for x in 3..(hx0 + half).ceil() as i32 {
        for z in q.d - 3..q.d - 1 {
            if exact {
                // (four by two, and three high; and each of them has its number)
                if x < 8 { for h in 1..4 { k.soft(x, h, z, SHELL_BALE) } }
                continue;
            }
            let low = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().map(|(a, b)| high(x as f32 + a, z as f32 + b)).fold(f32::MAX, f32::min);
            let n = ((low - 0.05) * 2.0).floor() as i32;
            for h in 0..n / 2 { k.soft(x, 1 + h, z, SHELL_WASTE) }
            if n > 0 && n % 2 == 1 { k.soft(x, 1 + n / 2, z, st(SHELL_WASTE, shape::SLAB)) }
        }
    }
    k.prop(p::CART, if exact { 5.0 } else { hx0 + 1.1 }, 1.0, d - if exact { 7.0 } else { 6.9 }, if exact { 1.0 } else { 1.7 });
    // ---- for whoever comes by night there are three pens. They have had their doors taken off, for nobody has ever run away
    let (x0, wide) = (if big { 11 } else { 10 }, 4);
    let (z0, z1) = (q.d - 4, q.d - 1);
    for i in 0..=3 { k.fill((x0 + i * wide, 1, z0), (x0 + i * wide, 3, z1 - 1), st(BARS, shape::PANE)); k.fill((x0 + i * wide, 1, z0), (x0 + i * wide, 4, z0), st(m.beam, shape::POST)) }
    for i in 0..3 {
        for x in 1..wide { if x != 2 { k.fill((x0 + i * wide + x, 1, z0), (x0 + i * wide + x, 3, z0), st(BARS, shape::PANE)) } }
        k.fill((x0 + i * wide, 4, z0), (x0 + i * wide + wide, 4, z0), st(m.beam, shape::BEAM_X));
    }
    if !exact { k.prop(p::BENCH, x0 as f32 + 2.1, 1.0, z1 as f32 - 0.32, 0.0) }
    k.prop(p::BUCKET, (x0 + wide) as f32 + 1.0, 1.0, z1 as f32 - 0.6, 0.4);
    set(k, &[p::TOY], (x0 + 2 * wide) as f32 + 2.9, 1.0, z1 as f32 - 0.5, 0.7);
    draws(k, [(x0 + 6) as f32 + 0.5, 2.6, z0 as f32 - 0.8], still, |s| {
        let ink = if s.s.kuro { hx(0xE8F0F8) } else { hx(0x9A2A22) };
        for i in 0..3 {
            let x = (x0 + i * wide) as f32 + 2.5;
            s.slab([x - 0.34, 3.96, z0 as f32 + 0.16], [x + 0.34, 4.6, z0 as f32 + 0.22], "ceramic", if s.s.kuro { hx(0x30343C) } else { IVORY });
            s.words(["A", "B", "C"][i as usize], [x, 4.28, z0 as f32 + 0.15], N, 0.44, ink);
        }
        // ---- it goes round the well, along where they walk: a drop to a step, and a puddle wherever somebody has had to wait. There are the marks of two wheels to it
        let (west, east, south) = (q.wx.0 as f32 - 0.6, q.wx.1 as f32 + 2.6, q.wz.1 as f32 + 2.4);
        let way = [[fx - r - 2.0, fz + 0.9], [east, fz + 3.4], [east + 0.2, south - 1.6], [east - 1.6, south], [cx, south + 0.1], [west + 1.4, south], [west, south - 1.5], [west, q.wz.0 as f32 + 3.0], [west - 0.4, 18.4], [west - 2.6, 17.4], [1.3, 17.5]];
        if exact {
            // (nothing drips there. There is a line, and one keeps to it)
            for v in [[fx - r - 2.0, fz + 0.9], [east, fz + 0.9], [east, south], [west, south], [west, 17.5], [1.3, 17.5]].windows(2) { s.bar([v[0][0], 0.995, v[0][1]], [v[1][0], 0.995, v[1][1]], 0.06, "plaster_white", if kuro { hx(0xC8D0D8) } else { hx(0xC8A040) }) }
            for (x, z, h) in (3..8).flat_map(|x| (1..4).map(move |h| (x as f32 + 0.5, d - 3.0, h as f32))) { s.words(&format!("{:02}", (x as i32 * 7 + h as i32 * 31 + m.dice) % 90 + 10), [x, h + 0.5, z - 0.02], N, 0.2, if kuro { hx(0xE8F0F8) } else { hx(0xE8E0D0) }) }
            return;
        }
        for u in 0..2 { s.trod(&way, 1.006 + 0.004 * u as f32, [0.16, 0.09][u], 71 + 3 * u as i64) }
        for e in LR { let side: Vec<[f32; 2]> = way.iter().map(|p| [p[0] + e * 0.42, p[1] + e * 0.3]).collect(); s.trod(&side, 1.004 + 0.001 * e, 0.045, 72) }
        for (i, v) in way.windows(2).enumerate() {
            let h = |k: i64| hash01(0x011, &[i as i64, k, m.dice as i64]);
            for u in 0..2 { s.blot([v[0][0] + (v[1][0] - v[0][0]) * h(0), 1.014 + 0.004 * u as f32, v[0][1] + (v[1][1] - v[0][1]) * h(0)], 4, (0.3 + 0.4 * h(1)) * [1.0, 0.8][u], 80 + i as i64, "steam", GRIME) }
        }
        // ---- the heap: shell, and wire, and whatever had been hanging on that; it has slid, and lies as far as the way, and is trodden into the floor there
        s.hill([hx0 - half, zb - 4.5, hx0 + half, zb], 0.5, "shreds", |x, z| (1.0 + high(x, z), high(x, z) > 0.04), |x, z| hx(0xD8D0C8).scale(0.62 + 0.34 * hash01(0x5B12, &[(x * 2.0) as i64, (z * 2.0) as i64])));
        for i in 0..26i64 {
            let h = |k: i64| hash01(0x5B13, &[i, k, m.dice as i64]);
            // (the first half of them are in it, and the others have come out of it)
            let (x, z) = if i < 13 { (hx0 + half * 1.5 * (h(0) - 0.5), zb - 0.7 - 2.9 * h(1)) } else { (hx0 + half * (0.5 + 1.0 * h(0)), zb - 3.4 - 2.8 * h(1) * h(1)) };
            let y = 1.0 + high(x, z).max(0.0);
            let (sn, cs) = (h(2) * std::f32::consts::TAU).sin_cos();
            let up = if i < 13 { 0.3 * h(3) } else { 0.03 };
            match i % 3 {
                0 => s.arm([x, y + 0.02, z], [x + sn * 0.25, y + 0.05 + up, z + cs * 0.25], [sn, 0.3 * up - 0.1, cs], hide(h(4)).scale(0.86)),
                1 => s.horn(&[[x, y + 0.05, z], [x + sn * 0.3, y + 0.07 + up, z + cs * 0.3], [x + sn * 0.44, y + 0.05 + up * 0.5, z + cs * 0.44]], &[0.07, 0.085, 0.05], 7, "plastic", hide(h(4)).scale(0.86)),
                _ => s.sheet([[x - 0.16, y + 0.05 + up, z - 0.12], [x - 0.2, y + 0.02, z + 0.1], [x + 0.14, y + 0.09, z + 0.16], [x + 0.2, y + 0.03 + up, z - 0.1]], "plastic", hide(h(4)).scale(0.76)),
            }
        }
    });
    draws(k, [lx - 3.4, 2.4, lz - 2.2], still, |s| {
        if !exact {
            s.arm([lx - 0.5 - if big { 2.1 } else { 0.4 }, 1.24, lz - 0.5], [lx - 0.72 - if big { 2.1 } else { 0.4 }, 1.08, lz - 0.66], [-1.0, -0.15, -0.3], hide(0.32));
            // (lime; and whoever has gone through it)
            let c = s.at([sx - 0.62, 1.0, lz + 0.9]);
            s.m.lathe(c, [0.05, 1.0, 0.1], &[[23.0, 0.0], [16.0, 2.2], [7.0, 6.4], [0.0, 7.6]], 9, "chalk", BARE);
            for (i, (x, z, r)) in [(-1.0f32, 0.5f32, 0.6f32), (-0.4, 1.4, 0.5), (-1.3, 1.3, 0.4)].into_iter().enumerate() { s.pool([sx + x, 1.004 + 0.002 * i as f32, lz + z], r, 50 + i as i64, "steam", BARE) }
            for i in 0..7 { let (x, z) = (sx - 1.5 - 0.5 * i as f32, lz + 0.7 - 0.22 * i as f32 + if i % 2 == 0 { 0.11 } else { -0.11 }); s.blot([x, 1.01, z], 4, 0.11, 60 + i as i64, "steam", BARE) }
        }
        // what is in the tank, and how much of it; and the way up
        let x = tx as f32 - r - 0.24;
        s.slab([x, 4.4, fz - 0.8], [x + 0.05, 5.2, fz + 0.8], "ceramic", if s.s.kuro { hx(0x30343C) } else { IVORY });
        s.words("OIL", [x - 0.01, 4.8, fz], W, 0.52, if s.s.kuro { hx(0xE8F0F8) } else { hx(0x28303C) });
        for e in LR { s.bar([x + 0.02, 1.0, fz + 1.3 + e * 0.2], [x + 0.02, 9.2, fz + 1.3 + e * 0.2], 0.04, "steel_dark", BARE) }
        for i in 0..24 { s.bar([x + 0.02, 1.3 + 0.33 * i as f32, fz + 1.1], [x + 0.02, 1.3 + 0.33 * i as f32, fz + 1.5], 0.03, "steel_dark", BARE) }
        s.gut(&[[x + 0.2, 3.2, fz - 0.6], [x - 0.3, 3.0, fz - 0.8], [x - 0.6, 1.5, fz - 0.9], [x - 1.4, 1.08, fz - 0.4], [x - 2.0, 1.08, fz + 0.7]], 0.07, "windpipe", RUB);
        for u in 0..if exact { 0 } else { 2 } { s.blot([x - 1.5, 1.012 + 0.004 * u as f32, fz + 0.6], 4, [1.0, 0.8][u], 3, "steam", GRIME) }
    });
    // ---- the crane: two rails along the walls, a girder from the one to the other, and a trolley on it with half a dozen of something
    let (iron, gz) = (if t == 0 { RUST_PLATE } else { STEEL_DARK }, cz as i32);
    for z in 14..q.d - 4 { for x in [1, q.w - 2] { k.put(x, 16, z, st(iron, shape::BEAM_Z)); if z % 4 == 1 { k.put(x, 15, z, st(m.pier, shape::STAIR_TOP + if x == 1 { W } else { E } as u16)) } } }
    for x in 1..q.w - 1 {
        for y in [17, 19] { k.put(x, y, gz, st(iron, shape::BEAM_X)) }
        if x % 2 == 1 { k.put(x, 18, gz, st(iron, shape::POST)) }
    }
    let (a, gz) = (cx + if big { 3.6 } else { 3.0 }, gz as f32 + 0.5);
    draws(k, [a, 15.4, gz], Motion::Slide { axis: 0, far: w - 5.0 - a, every: 74.0, rest: 0.24, late: 0.1 }, |s| {
        s.slab([a - 0.7, 16.2, gz - 0.5], [a + 0.7, 17.1, gz + 0.5], "steel_dark", BARE);
        for e in LR { for x in [a - 0.5, a + 0.5] { s.horn(&[[x, 17.4, gz + e * 0.36], [x, 17.4, gz + e * 0.52]], &[0.26], 10, "brushed", BARE) } }
        s.slab([a - 0.72, 16.4, gz - 0.52], [a + 0.72, 16.6, gz + 0.52], "hazard", BARE);
        s.chain([a, 16.2, gz], [a, 11.4, gz], 0.16);
        s.horn(&[[a, 11.4, gz], [a, 11.1, gz], [a + 0.18, 10.75, gz], [a, 10.45, gz], [a - 0.24, 10.6, gz], [a - 0.28, 10.85, gz]], &[0.06, 0.07, 0.08, 0.08, 0.05, 0.012], 7, "brushed", BARE);
        // (tied in a bunch, as one hangs up onions)
        s.horn(&[[a, 10.62, gz], [a, 10.5, gz], [a, 10.38, gz]], &[0.04, 0.14, 0.17], 8, "rope", BARE);
        for i in 0..7 {
            let turn = i as f32 / 7.0 * std::f32::consts::TAU;
            s.hung([a + turn.sin() * 0.2, 10.42 - 0.05 * (i % 3) as f32, gz + turn.cos() * 0.2], turn, 1.12 + 0.12 * (i % 4) as f32, i % 3 != 0, hide(hash01(0xC4A, &[i as i64, m.dice as i64])));
        }
    });
    // (where the points of the rail are there is no ceiling, and they have to hang on something)
    for x in q.wx.0 - 1..=q.wx.1 + 1 { k.soft(x, -2, q.back as i32, st(m.beam, shape::BEAM_X)) }
}
/// Whatever is drawn near a rail had better know where they come by. So many places along every track, and what has to be free there: from so high to so high, and so far to every side.
struct Ways(Vec<([f32; 2], f32, f32, f32)>);
impl Ways {
    fn of(k: &Work, tracks: &[Track]) -> Ways {
        let mut v = vec![];
        for t in tracks {
            let (lo, hi, r) = match t.how { How::Rail => (-3.12, 0.55, 0.62), How::Belt => (-0.15, 0.95, 0.45), How::Lift => (0.0, 0.7, 0.45), How::Chute => (-0.45, 0.7, 0.55) };
            for i in 0..=(t.long() / 0.4) as i32 {
                let p = t.at(i as f32 * 0.4).0;
                v.push(([p.x, p.z], p.y + lo, p.y + hi, r));
            }
        }
        // (and the machines: as a ring round each, that is as good as a box)
        for q in k.c.props.iter().filter(|q| crate::world::rig::of(q.kind).is_some() && q.kind != p::RAIL_FORK) {
            let s = DEFS[q.kind as usize].size.map(|v| v / 32.0);
            let (a, b) = q.yaw.sin_cos();
            let (x, z) = ((s[0] * b.abs() + s[2] * a.abs()) * 0.5, (s[0] * a.abs() + s[2] * b.abs()) * 0.5);
            let (n, l) = ((x * 2.0) as i32 + 1, (z * 2.0) as i32 + 1);
            for i in 0..=n { for j in 0..=l { v.push(([q.pos[0] - x + 2.0 * x * i as f32 / n as f32, q.pos[2] - z + 2.0 * z * j as f32 / l as f32], q.pos[1], q.pos[1] + s[1], 0.6)) } }
        }
        Ways(v)
    }
    fn free(&self, p: At, r: f32) -> bool {
        !self.0.iter().any(|(q, lo, hi, far)| p[1] + r > *lo && p[1] - r < *hi && (q[0] - p[0]).hypot(q[1] - p[2]) < far + r)
    }
}
/// What has grown into the shaft on one floor. From each of its four legs ribs lean in over the hole, one to a side on the first floor down and more on every floor under that, so that whoever has got to the
/// bottom stands in the chest of something. Hoses have been hung over them; and on one of the legs it says which floor it is, for whoever has lost count.
fn ribs(s: &mut Pen, q: &Plan, m: &Stuff, ways: &Ways, l: usize) {
    let ((cx, cz), big, f, n) = (q.mid(), q.w > 30, feet(l), l);
    let ((x0, x1), (z0, z1)) = ((q.wx.0 as f32, q.wx.1 as f32 + 1.0), (q.wz.0 as f32, q.wz.1 as f32 + 1.0));
    let legs = [(x0 - 0.5, z0 - 0.5), (x1 + 0.5, z0 - 0.5), (x1 + 0.5, z1 + 0.5), (x0 - 0.5, z1 + 0.5)];
    s.plate(&l.to_string(), [x0 - 1.0, f + 2.3, z1 + 0.5], W, 0.66);
    let (bone, tint) = (s.s.bone, s.s.tint.scale(0.72));
    for (i, (px, pz)) in legs.into_iter().enumerate() {
        let way = (cx - px).atan2(cz - pz);
        for j in 0..n * 2 {
            // (two to a height, one to each side of the way to the middle; and none quite like the other)
            let e = if j % 2 == 0 { 1.0 } else { -1.0 };
            let h = |k: i64| hash01(0x51B5, &[l as i64, i as i64, j as i64, k, m.dice as i64]);
            let long = (if big { 4.3 } else { 3.3 }) * (0.8 + 0.07 * l as f32 + 0.16 * h(1));
            let want = 6.4 - 5.6 * ((j / 2) as f32 + 0.5) / n as f32;
            let rib = |up: f32, long: f32| -> Vec<At> {
                (0..=8).map(|i| {
                    let u = i as f32 / 8.0;
                    let a = way + e * (0.62 - 0.74 * u * u);
                    let y = 0.75 * (u * std::f32::consts::PI * 0.8).sin() - 1.15 * u * u * u;
                    [px + a.sin() * (0.3 + long * u), f + up + y, pz + a.cos() * (0.3 + long * u)]
                }).collect()
            };
            // it has come out where there was room for it: a little higher, or a little lower, or not so long
            let fits = |v: &Vec<At>| v.iter().skip(1).all(|p| ways.free(*p, 0.16));
            let found = [1.0f32, 0.72, 0.5].iter().flat_map(|k| [0.0f32, 0.35, -0.35, 0.7, -0.7, 1.05, -1.05, 1.4, -1.4].map(|d| (d, *k))).map(|(d, k)| rib(want + d, long * k)).find(fits);
            let Some(v) = found else { continue };
            s.horn(&v, &[0.25, 0.21, 0.2, 0.18, 0.165, 0.14, 0.11, 0.07, 0.015], 6, bone, tint.scale(0.86 + 0.2 * h(2)));
            // (and a knuckle, where it comes out)
            let b = v[0];
            s.horn(&[[b[0], b[1] - 0.22, b[2]], [b[0], b[1], b[2]], [b[0], b[1] + 0.2, b[2]]], &[0.12, 0.34, 0.1], 6, bone, tint.scale(0.7));
        }
    }
    // ---- hoses from the one leg to the next, under the edge of the floor over it, along the three sides where nobody comes in
    for (n, (a, b)) in [(0, 3), (3, 2), (2, 1)].into_iter().enumerate() {
        let (a, b) = (legs[a], legs[b]);
        let (sx, sz) = ((cx - (a.0 + b.0) * 0.5).signum() * if n == 1 { 0.0 } else { 0.62 }, (cz - (a.1 + b.1) * 0.5).signum() * if n == 1 { 0.62 } else { 0.0 });
        for (j, (sag, r)) in [(0.55f32, 0.085f32), (1.05, 0.055), (0.8, 0.07)].into_iter().enumerate().take(if l == 4 { 2 } else { 3 }) {
            let at = |p: (f32, f32), up: f32| [p.0 + sx, f + 6.9 - up, p.1 + sz];
            let (p, q) = (at(a, 0.1 * j as f32), at(b, 0.22 * ((j + n) % 3) as f32));
            let hang = |sag: f32| M::slack(p, q, sag, 9);
            let Some(sag) = [sag, sag * 0.6, sag * 0.3, 0.06].into_iter().find(|s| hang(*s).iter().all(|p| ways.free(*p, r))) else { continue };
            let v = hang(sag);
            s.gut(&v, r, if j == 1 { "cable_black" } else { "windpipe" }, RUB);
        }
    }
}
/// What hangs down through the mouth of it: whatever is taken off people, for there was no more room under the ceiling; and over that two lamps, on chains as long as the house is high. The one has gone out,
/// and nobody has a ladder like that.
fn shaft(k: &mut Work, q: &Plan, m: &Stuff, ways: &Ways) {
    let (cx, cz) = q.mid();
    let (big, (x0, x1), z1) = (q.w > 30, (q.wx.0 as f32, q.wx.1 as f32 + 1.0), q.wz.1 as f32 + 1.0);
    draws(k, [cx + 0.6, feet(4) + 3.2, z1 - 0.6], Motion::Still, |s| ribs(s, q, m, ways, 4));
    // ---- the clothes, down through the mouth, in the one place where nobody comes by: between those who go up again and the edge
    let (near, far) = (q.inner + 0.95, (x1 - x0) * 0.5 - 0.3);
    draws(k, [cx + near, 3.4, z1 - 0.9], Motion::Swing { axis: 2, far: 0.01, every: 7.9, late: 0.4 }, |s| {
        let mut n = 0;
        for i in 0..190i64 {
            let h = |k: i64| hash01(0xC0A8, &[i, k, m.dice as i64]);
            let (dx, dz) = ((h(1) - 0.5) * 2.0 * far, (h(2) - 0.5) * 2.0 * far);
            if dx.abs().max(dz.abs()) < near { continue }
            let (x, z, top) = (cx + dx, cz + dz, 6.0 - 7.4 * h(3) * h(4).max(0.25));
            if ![0.0, 0.6, 1.2].iter().all(|d| ways.free([x, top - d, z], 0.24)) { continue }
            n += 1;
            if n > 64 { break }
            s.garment([x, top, z], 17.2 - top, i, m.dice);
        }
    });
    // ---- the two lamps
    // (the one that burns is right behind those who go by, for whoever stands at the counter)
    let at = [(cx as i32, 3, q.wz.0 - 1), ((cx + if big { 1.6 } else { 0.9 }) as i32, -1, q.wz.0 - if big { 2 } else { 1 })];
    lamps(k, &[(at[0], Lamp::Pan(22.6), true), (at[1], Lamp::Pan(22.6), false)]);
}
/// Down the middle of the well, from the crane to the pot, there hangs what they are all fed by: the current, the water, the air. It was one cable, once. Whoever mended it has always added something, and
/// always after the same pattern; and it gets thinner towards the end, as such things do.
fn cord(k: &mut Work, q: &Plan, m: &Stuff, ways: &Ways) {
    let (cx, cz) = q.mid();
    let ends = [16.6f32, 8.8, 0.8, -7.2, -15.2, -21.4];
    for (i, y) in ends.windows(2).enumerate() {
        let (top, low, last) = (y[0], y[1], i == 4);
        let big = 13.5 * 0.76f32.powi(i as i32);
        draws(k, [cx + 0.9, (top + low) * 0.5, cz], Motion::Still, |s| {
            if i > 1 { ribs(s, q, m, ways, i - 1) }
            let (a, b) = (s.at([cx, top, cz]), s.at([cx, low, cz]));
            let (bone, tint) = (s.s.bone, s.s.tint);
            s.m.spine(a, b, ((top - low) / 0.42) as usize, big, [0.0, 0.0, -1.0], 0.0, bone, tint);
            let r = big / 32.0;
            for j in 0..((top - low) / 1.3) as i32 {
                let at = s.at([cx, top - 0.5 - 1.3 * j as f32, cz + r * 0.5]);
                s.m.rib(at, big * 1.9, big * 3.0, big * 1.1, big * 0.2, 24.0, bone, tint);
            }
            // and round it, whatever has been laid since
            for (n, thick) in [(0, 0.24f32), (1, 0.15), (2, 0.19)] {
                let v: Vec<At> = (0..=6).map(|j| {
                    let (u, turn) = (j as f32 / 6.0, (j as f32 * 0.9 + n as f32 * 2.1 + i as f32 * 5.4).sin_cos());
                    [cx + turn.0 * r * 1.15, top + (low - top) * u, cz + turn.1 * r * 1.15]
                }).collect();
                s.gut(&v, r * thick, ["windpipe", "copper", "rubber"][n as usize], if n == 1 { BARE } else { RUB });
            }
            // (beside it there is a chain with a hook, that goes down through all the floors. Nobody remembers what it was for, and somebody oils it)
            let (x, z) = (cx - 0.92 + 0.02 * i as f32, cz - 0.8);
            s.bar([x, top, z], [x, if last { low + 2.4 } else { low }, z], 0.085, "chain", BARE);
            if last {
                let y = low + 2.4;
                s.chain([x, y + 1.9, z], [x, y, z], 0.17);
                s.horn(&[[x, y, z], [x, y - 0.24, z], [x + 0.17, y - 0.56, z], [x + 0.02, y - 0.84, z], [x - 0.25, y - 0.74, z], [x - 0.32, y - 0.44, z]], &[0.07, 0.07, 0.09, 0.085, 0.06, 0.012], 7, "brushed", BARE);
            }
            if i == 0 {
                s.slab([cx - 0.5, top - 0.1, cz - 0.7], [cx + 0.5, top + 0.5, cz + 0.4], "steel_dark", BARE);
                for e in LR { s.bar([cx + e * 0.4, top + 0.4, cz - 0.3], [cx + e * 0.4, top + 1.2, cz - 0.3], 0.1, "steel_dark", BARE) }
            }
            // (it opens, right at the bottom, and there is something in it that drips)
            if last {
                for j in 0..5 {
                    let (sn, cs) = (j as f32 / 5.0 * std::f32::consts::TAU).sin_cos();
                    s.horn(&[[cx, low + 0.1, cz], [cx + sn * 0.24, low - 0.2, cz + cs * 0.24], [cx + sn * 0.34, low - 0.6, cz + cs * 0.34], [cx + sn * 0.16, low - 0.95, cz + cs * 0.16]], &[0.06, 0.06, 0.045, 0.006], 6, bone, tint);
                }
                s.gut(&[[cx, low + 0.1, cz], [cx + 0.04, low - 0.5, cz], [cx - 0.02, low - 1.1, cz]], 0.035, "windpipe", RUB);
            }
        });
    }
}
/// What one sees of it from the hill: a tank on legs, and one that lies; what has had to be put on the roof, for there was no more room for it below; a gantry over the ridge; and the flue from the
/// one chimney to the other.
fn roofs(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, d, t, kuro) = (q.w, q.d, k.o.tier, k.o.culture == 3);
    let mid = w / 2;
    let iron = if t == 0 { RUST_PLATE } else { STEEL_DARK };
    let sheet = if kuro { CLAD_BLACK } else if t <= 1 { RUST_HEAVY } else { RIVETED };
    // ---- what holds the letters up, that say what this is
    if kuro {
        for x in [1, 3] { k.post(x, 2, 14, 34, st(iron, shape::POST)); k.post(x, 5, 14, 24, st(iron, shape::POST)) }
        for y in (16..35).step_by(4) { k.fill((1, y, 2), (3, y, 2), st(iron, shape::BEAM_X)); if y < 26 { for x in [1, 3] { k.fill((x, y, 3), (x, y, 4), st(iron, shape::BEAM_Z)) } } }
        k.strut((2, 32, 3), (2, 14, 10), st(iron, shape::POST));
    } else {
        for x in (mid - 13..=mid + 13).step_by(6) {
            k.post(x, 4, 14, 21, st(iron, shape::POST));
            k.strut((x, 20, 5), (x, 14, 8), st(iron, shape::POST));
        }
        for y in [15, 21] { for x in mid - 14..=mid + 13 { k.soft(x, y, 4, st(iron, shape::BEAM_X)) } }
    }
    // ---- the tanks
    let (tx, tz, r) = (w - 6, 9, 2.4f32);
    let (fx, fz) = (tx as f32, tz as f32);
    for (a, b) in [(-2, -2), (1, -2), (-2, 1), (1, 1)] { k.post(tx + a, tz + b, 14, 17, st(iron, shape::POST)) }
    k.disc(fx, fz, r + 0.4, 17, st(iron, shape::SLAB_TOP));
    k.drum(fx, fz, r, 18, 23, sheet);
    k.cone(fx, 24, fz, r + 0.6, 3, 1.0, if kuro { CLAD_BLACK } else { CORRUGATED_RUST }, None);
    k.post(tx, tz, 14, 17, PIPES);
    if kuro && t > 0 { k.ring(fx, fz, r - 0.4, r, 22, m.trim) }
    let x = if kuro { 6.6 } else { 3.6 };
    k.limb(v(x, 16.4, 9.5), v(x + 6.4, 16.4, 9.5), 1.6, 1.6, sheet);
    for a in [x as i32 + 1, x as i32 + 5] { k.fill((a, 14, 8), (a, 14, 10), m.rib) }
    // ---- what they breathe through; and two small ones that smoke by themselves
    for a in 0..3 { k.put(mid - 1 + a * 2, 14, 12, AC_UNIT) }
    let duct = if kuro { GREEBLE_DARK } else { GREEBLE_LIGHT };
    k.fill((mid - 2, 15, 12), (mid + 5, 15, 12), duct);
    k.fill((mid + 5, 14, 10), (mid + 5, 15, 12), duct);
    for (x, z, high) in [(mid - 3, 6, 20), (mid - 2, 7, 18)] {
        k.post(x, z, 14, high, st(m.rib, shape::POST));
        k.smoke(x, high + 1, z);
    }
    // ---- a heap that there was no room for downstairs, with a sail over it; the wind has got under one end
    let (hx0, hz) = (mid as f32 + 3.4, 7.6f32);
    k.drape((mid, 5, mid + 7, 10), if kuro { AWNING_INDIGO } else { SAILCLOTH }, |x, z| {
        let far = ((x as f32 + 0.5 - hx0) / 3.6).hypot((z as f32 + 0.5 - hz) / 2.7);
        (far < 1.0).then(|| 14.5 + 2.6 * (1.0 - far * far) + 0.7 * hash01(0x5A11, &[x as i64, z as i64]))
    });
    // ---- the gantry. It lets things down through the roof, when they will not go in at the gate
    let gz = q.wz.0 + 2;
    for z in [gz, gz + 3] {
        for x in [0, w - 1] { k.post(x, z, 25, 38, st(iron, shape::POST)) }
        for x in 0..w { for y in [38, 40] { k.put(x, y, z, st(iron, shape::BEAM_X)) } if x % 3 == 0 { k.put(x, 39, z, st(iron, shape::POST)) } }
        for (x, e) in [(0, 1), (w - 1, -1)] { k.strut((x, 33, z), (x + e * 5, 37, z), st(iron, shape::POST)) }
    }
    for x in [0, w - 1] { for y in [31, 38] { k.fill((x, y, gz + 1), (x, y, gz + 2), st(iron, shape::BEAM_Z)) } }
    let x = mid + 5;
    k.fill((x - 1, 41, gz), (x + 1, 41, gz + 3), st(TREAD_PLATE, shape::SLAB));
    k.fill((x - 1, 42, gz + 1), (x + 1, 43, gz + 2), if kuro { GREEBLE_DARK } else { GREEBLE_RUST });
    k.fill((x, 36, gz + 1), (x, 41, gz + 1), CHAIN);
    k.fill((x - 1, 34, gz), (x + 1, 35, gz + 2), SHELL_BALE);
    // ---- the flue, and what carries it
    let (y, z) = (41.0, d as f32 - 1.5);
    k.limb(v(4.0, y, z), v(w as f32 - 4.0, y, z), 1.1, 1.1, if kuro { STEEL_DARK } else { CORTEN });
    for x in 3..w - 3 { k.put(x, 38, d - 2, st(iron, shape::BEAM_X)); if x % 3 == 0 { k.put(x, 39, d - 2, st(iron, shape::POST)) } }
    // ---- and along the ridge what lets the heat out
    for z in (18..d - 4).step_by(8) {
        let y = 25 + mid / 2;
        k.put(mid, y, z, st(m.rib, shape::POST));
        k.put(mid, y + 1, z, VENT);
        k.put(mid, y + 2, z, st(iron, shape::SLAB));
    }
    k.far([tx - 3, 14, tz - 3], [tx + 3, 27, tz + 3], 0.0, sheet, sheet, false);
    k.far([0, 38, gz], [w, 41, gz + 4], 0.0, iron, iron, false);
    for x in [0, w - 1] { k.far([x, 24, gz], [x + 1, 38, gz + 4], 0.0, iron, iron, false) }
    k.far([3, 40, d - 3], [w - 3, 42, d], 0.0, iron, iron, false);
}

// ---------------------------------------------------------------- what it stands in

/// The hole. All round it stays shut: there are caves out there, and other people's cellars.
fn dig(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, d) = (q.w, q.d);
    k.fill((0, -34, 0), (w - 1, 0, d - 1), m.rock);
    for l in 1..5usize {
        let y = FEET[l];
        k.hollow((1, 1, w - 2, d - 2), y, y + 6);
        // the walls of every floor are of something else, and ribs stand out of them
        for x in 0..w {
            for z in 0..d {
                if x > 0 && x < w - 1 && z > 0 && z < d - 1 {
                    continue;
                }
                for h in y..=y + 6 {
                    let band = h == y + 6 || l == 1 && h > y + 3;
                    k.put(x, h, z, if band { m.wall[(l + 1).min(4)] } else { m.wall[l] });
                }
            }
        }
        k.floor((1, 1, w - 2, d - 2), y - 1, |x, z| {
            // (worn along the way everybody goes, and burnt under what drips)
            let n = (x * 7 + z * 13 + l as i32 * 5) % 11;
            if n == 0 && l > 1 { SCORCHED_PLATE } else if l == 4 && n == 3 { SLAG } else { m.floor[l] }
        });
    }
    // the well, from the lowest floor to the roof
    k.fill((q.wx.0, FEET[4], q.wz.0), (q.wx.1, 24, q.wz.1), AIR);
}

/// Over one's head on every floor: ribs from wall to wall, plates between them, and nothing where something tall stands.
fn overhead(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, d) = (q.w, q.d);
    let tall: Vec<([f32; 4], f32, f32)> = k.c.props.iter().filter_map(|p| {
        let s = crate::world::props::DEFS[p.kind as usize].size.map(|v| v / 32.0);
        let (a, b) = p.yaw.sin_cos();
        let (x, z) = ((s[0] * b.abs() + s[2] * a.abs()) * 0.5, (s[0] * a.abs() + s[2] * b.abs()) * 0.5);
        (s[1] > 4.4).then_some(([p.pos[0] - x, p.pos[2] - z, p.pos[0] + x, p.pos[2] + z], p.pos[1], s[1]))
    }).collect();
    let within = |x: i32, y: f32, z: i32| {
        let (px, pz) = (x as f32 + 0.5, z as f32 + 0.5);
        tall.iter().any(|(b, y0, h)| *y0 < y && y0 + h > y + 0.3 && px > b[0] - 0.5 && px < b[2] + 0.5 && pz > b[1] - 0.5 && pz < b[3] + 0.5)
    };
    for l in 1..5usize {
        let y = FEET[l] + 6;
        for x in 1..w - 1 {
            for z in 1..d - 1 {
                let well = x >= q.wx.0 && x <= q.wx.1 && z >= q.wz.0 && z <= q.wz.1;
                if well || within(x, y as f32, z) || !k.free(x, y, z) || k.c.get(x, y + 1, z) == AIR {
                    continue;
                }
                // (a rib at every fourth metre)
                // (on the third floor the rail is as high as it will go, and they are only half as deep)
                let rib = x % 4 == (m.dice + l as i32) % 4;
                if rib { k.put(x, y, z, if l == 3 { st(m.pier, shape::SLAB_TOP) } else if l >= 2 { m.pier } else { st(m.beam, shape::BEAM_Z) }) } else { k.put(x, y, z, st(m.over[l], shape::SLAB_TOP)) }
            }
        }
        // where the ribs come down the walls they are thicker, and lean out over whoever stands there. (They have been cut away over the faces: whoever did that asked nobody)
        for x in (1..w - 1).filter(|x| x % 4 == (m.dice + l as i32) % 4) {
            for (z, face) in [(1, N), (d - 2, S)] {
                if l == 2 && m.tale.faces && face == S && (x as f32 + 0.5 - q.mid().0 - faces_at(q, m)).abs() < 5.5 { continue }
                for (h, s) in [(5, m.pier), (4, st(m.pier, shape::STAIR_TOP + face as u16))] {
                    if l >= 2 && k.free(x, FEET[l] + h, z) && !within(x, (FEET[l] + h) as f32, z) { k.put(x, FEET[l] + h, z, s) }
                }
            }
        }
    }
}

/// Out over the edge, on the one side where nobody comes down: three steps of grating, so that whoever works there can see how it is getting on.
fn pulpits(k: &mut Work, q: &Plan, m: &Stuff) {
    let x = (q.wx.0 + q.wx.1) / 2;
    for l in [1usize, 2] {
        let (y, z0) = (FEET[l], q.wz.0);
        for a in x - 1..=x + 1 {
            for z in z0..z0 + 3 {
                k.put(a, y - 1, z, st(GRATE, 0));
                k.put(a, y, z, AIR);
            }
            k.put(a, y, z0 - 1, AIR);
            k.put(a, y, z0 + 2, st(m.fence, shape::PLATE + S as u16));
            k.put(a, y - 2, z0, st(m.pier, shape::STAIR_TOP + N as u16));
        }
        for z in z0..z0 + 3 {
            k.put(x - 1, y, z, st(m.fence, if z == z0 + 2 { shape::PLATE_L + 2 } else { shape::PLATE + W as u16 }));
            k.put(x + 1, y, z, st(m.fence, if z == z0 + 2 { shape::PLATE_L + 1 } else { shape::PLATE + E as u16 }));
        }
    }
}

/// Wherever a chute goes there is a way through whatever is there; and where the cradle lets them down.
fn clear(k: &mut Work, tracks: &[Track]) {
    for t in tracks.iter().filter(|t| t.how == How::Chute) {
        let mut s = 0.0;
        while s < t.long() {
            let (p, _) = t.at(s);
            for (dx, dz) in [(-0.35, -0.35), (0.35, -0.35), (-0.35, 0.35), (0.35, 0.35)] {
                let (x, y, z) = ((p.x + dx).floor() as i32, p.y.floor() as i32, (p.z + dz).floor() as i32);
                if x > 0 && z > 0 && x < k.w - 1 && z < k.d - 1 {
                    k.put(x, y, z, AIR);
                }
            }
            s += 0.2;
        }
    }
    // the shaft under the scales
    let q = plan(k);
    let x = q.one[0].floor() as i32;
    k.fill((x - 1, 0, 7), (x + 1 - (q.one[0].fract() < 0.1) as i32, 0, 9), AIR);
    // and where the chain goes up
    let (tx, tz) = (q.throat.0.floor() as i32, q.throat.1.floor() as i32);
    for l in 0..4usize {
        k.fill((tx - 1, FEET[l] - 1, tz - 1), (tx + 1, FEET[l] - 1, tz + 1), AIR);
    }
}

/// Round the well on every floor: columns like the legs of something, a beam half way up between them, and a rail one can lean on.
fn galleries(k: &mut Work, q: &Plan, m: &Stuff) {
    let ((x0, x1), (z0, z1)) = (q.wx, q.wz);
    let corners = [(x0 - 1, z0 - 1), (x1 + 1, z0 - 1), (x1 + 1, z1 + 1), (x0 - 1, z1 + 1)];
    // (they are black, and one hardly sees them. On every floor there is one that has been cleaned, and shows what they were all cast after; and it is the next one every time one goes down)
    for (i, (x, z)) in corners.into_iter().enumerate() {
        for y in FEET[4]..=23 {
            let floor = (1 - y).div_euclid(8);
            k.put(x, y, z, if (floor + m.dice).rem_euclid(4) == i as i32 && (y + 7).rem_euclid(8) < 6 && y < 7 { CAST_SPINE } else { m.pier });
        }
    }
    let half = |a: i32, b: i32| (a + b) / 2;
    for (x, z) in [(half(x0, x1), z1 + 1), (x0 - 1, half(z0, z1)), (x1 + 1, half(z0, z1))] {
        for y in FEET[4]..=23 {
            k.put(x, y, z, st(m.beam, shape::POST));
        }
    }
    let (cx, cz) = (half(x0, x1), half(z0, z1));
    for l in 0..4usize {
        let y = FEET[l];
        // (on the ground floor it is open as far as the window)
        let z0 = if l == 0 { 14 } else { z0 };
        // the edge of the floor is iron. It has been painted where something comes over it, and nowhere else: by the hook, and by what is let down into the pot; and there it is worn through
        // again in the middle
        let edge = |x: i32, z: i32| {
            let off = if l == 0 && x == x1 + 1 { (z - cz).abs() } else if l == 3 && z == z1 + 1 { (x - cx).abs() } else { 9 };
            match off { 0 => STEEL, 1 => HAZARD, _ => m.rib }
        };
        for x in x0 - 1..=x1 + 1 {
            for z in [z0 - 1, z1 + 1] {
                if k.c.get(x, y - 1, z) != AIR { k.put(x, y - 1, z, edge(x, z)) }
            }
        }
        for z in z0 - 1..=z1 + 1 {
            for x in [x0 - 1, x1 + 1] {
                if k.c.get(x, y - 1, z) != AIR { k.put(x, y - 1, z, edge(x, z)) }
            }
        }
        // (nothing under the floor of the gallery but what holds it: brackets)
        for (x, z) in corners {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                k.soft(x + dx, y - 2, z + dz, st(m.beam, shape::BEAM_X + (dx == 0) as u16));
            }
        }
        // the beam that the rail hangs on where there is no ceiling over it
        let h = y + 4 - 8;
        if l < 3 || h > FEET[4] {
            for x in x0..=x1 { for z in [z0 - 1, z1 + 1] { k.soft(x, h, z, st(m.beam, shape::BEAM_X)) } }
            for z in z0..=z1 { for x in [x0 - 1, x1 + 1] { k.soft(x, h, z, st(m.beam, shape::BEAM_Z)) } }
        }
        // what one can lean on: open where the rail for them comes over the edge, for nobody thought of that until it was up
        let open = |x: i32, z: i32| l == 0 && z == z0 - 1 || z == z0 - 1 && ((x as f32 + 0.5 - (q.mid().0 - q.ring)).abs() < 1.1 || (x as f32 + 0.5 - (q.mid().0 + q.ring)).abs() < 1.1 || l < 2 && (x as f32 + 0.5 - (q.mid().0 + if l == 0 { -q.inner } else { q.inner })).abs() < 1.1 || l == 3 && (x as f32 + 0.5 - (q.three[1] + 78.0 / 32.0)).abs() < 0.8) || l == 3 && z == z1 + 1 && (x as f32 + 0.5 - q.mid().0).abs() < 0.8;
        for x in x0 - 1..=x1 + 1 {
            for (z, d) in [(z0 - 1, S), (z1 + 1, N)] {
                if !open(x, z) && k.free(x, y, z) { k.put(x, y, z, st(m.fence, shape::PLATE + d as u16)) }
            }
        }
        for z in z0..=z1 {
            for (x, d) in [(x0 - 1, E), (x1 + 1, W)] {
                if k.free(x, y, z) { k.put(x, y, z, st(m.fence, shape::PLATE + d as u16)) }
            }
        }
    }
}

/// For whoever works there: down the west wall, a floor to a flight. And for whoever does not like stairs, a chain with cabins on it that does not stop.
fn stairs(k: &mut Work, q: &Plan, m: &Stuff) {
    let z = q.wz.0 + 1 - (q.w < 30) as i32;
    k.switchback((2, z), S, 8, FEET[4] - 1, 0, TREAD_PLATE, m.fence);
    // somewhere to step off at each end of it, and nothing to fall over. (A flight ends at the back on the first and on the third floor down, and in front on the others)
    for l in 0..5usize {
        let y = FEET[l];
        let end = if l % 2 == 1 { z + 9 } else { z };
        if (1..4).contains(&l) { for x in 1..=2 { k.put(x, y, end, AIR) } }
        for x in 1..=3 {
            for h in y..=y + 3 {
                for z in [z - 1, z + 10] {
                    if z < q.d - 1 { k.put(x, h, z, AIR) }
                }
            }
        }
        if l < 4 {
            for zz in z..z + 10 {
                if k.c.get(3, y, zz) == AIR && k.c.get(2, y - 1, zz) == AIR { k.put(3, y, zz, st(m.fence, shape::PLATE + W as u16)) }
            }
        }
    }
    // ---- the cabins, where there is room for them: on the west gallery, half way along the well
    if q.w < 30 {
        return;
    }
    let (px, pz) = (q.wx.0 - 4, q.wz.0 + 1);
    for x in px..=px + 1 {
        for zz in pz..=pz + 1 {
            k.fill((x, FEET[4] - 2, zz), (x, 9, zz), AIR);
        }
    }
    for y in FEET[4] - 1..=9 {
        for (x, zz) in [(px - 1, pz), (px - 1, pz + 1), (px + 2, pz), (px + 2, pz + 1), (px, pz + 2), (px + 1, pz + 2)] {
            k.put(x, y, zz, if (y + 32) % 8 == 7 { m.beam } else { st(CHAIN_LINK, 0) });
        }
    }
    let n = 8;
    let far = 48.0;
    for i in 0..n {
        let mut b = vec![];
        for x in 0..=1i16 {
            for zz in 0..=1i16 {
                b.push(([x, 0, zz], st(TREAD_PLATE, shape::SLAB)));
                b.push(([x, 3, zz], st(m.beam, shape::SLAB)));
            }
        }
        b.push(([0, 2, 1], st(BARS, 0)));
        b.push(([1, 2, 1], st(BARS, 0)));
        k.mover(v(px as f32 + 0.5, FEET[4] as f32 - 3.0, pz as f32 + 0.5), Motion::Belt { axis: 1, far, every: far / 0.55, late: i as f32 / n as f32 }, b);
    }
}

/// What the two halves of the front are faced with, and what is behind that. They are one house, and might be two: a public bath, and a butcher's.
struct Coat {
    /// to the street: beside the gate, and beside the shop; and what keeps the sun off the goods
    bath: Id,
    meat: Id,
    shade: Id,
    /// within: as high as people lean, and over that; what is over one's head, if anybody has seen to that; and what one walks on
    dado: Id,
    wall: Id,
    over: Id,
    laid: Id,
    /// upstairs, underfoot
    office: Id,
}
fn coat(k: &Work, m: &Stuff) -> Coat {
    let t = k.o.tier.min(4) as usize;
    let of = |v: &[Id], n: i32| v[(m.dice / n) as usize % v.len()];
    if k.o.culture == 3 {
        return Coat {
            bath: [CONCRETE_PANEL, CONCRETE_WHITE, CLAD_WHITE, CLAD_WHITE, CLAD_WHITE][t], meat: [CONCRETE_DARK, CLAD_BLACK, CLAD_BLACK, CLAD_BLACK, BLACK_MARBLE][t], shade: if t == 0 { CORRUGATED } else { CLAD_BLACK },
            dado: [CONCRETE_DARK, CLAD_BLACK, CLAD_BLACK, CLAD_BLACK, BLACK_MARBLE][t], wall: [CONCRETE_PANEL, CONCRETE_PANEL, CLAD_WHITE, CLAD_WHITE, CLAD_WHITE][t], over: if t == 0 { AIR } else { CLAD_BLACK },
            laid: [CONCRETE_DARK, TILE_SLATE, TILE_SLATE, TILE_SLATE, BLACK_MARBLE][t], office: if t < 2 { CONCRETE_DARK } else { CARPET_GREY },
        };
    }
    let meat = [SIDING_PEELING, of(&[GLAZED_GREEN, GLAZED_OXBLOOD], 2), of(&[GLAZED_OXBLOOD, GLAZED_GREEN], 2), of(&[GLAZED_GREEN, GLAZED_LAPIS], 2), BLACK_MARBLE][t];
    Coat {
        bath: [WASH_TILE, TILE_WHITE, GLAZED_WHITE, GLAZED_WHITE, ASHLAR_WHITE][t],
        meat,
        shade: match meat { GLAZED_OXBLOOD => AWNING_RED, GLAZED_GREEN => AWNING_GREEN, SIDING_PEELING => CORRUGATED_RUST, _ => AWNING_INDIGO },
        dado: [SIDING_GREEN, GLAZED_GREEN, of(&[GLAZED_GREEN, SIDING_GREEN], 3), PANEL_OAK, PANEL_DARK][t],
        wall: [PLASTER_CREAM, PLASTER_CREAM, of(&[PLASTER_CREAM, PLASTER_GREEN], 7), PLASTER_CREAM, PAPER_STRIPE][t],
        over: if t == 0 { AIR } else { PLASTER_WHITE },
        laid: [GREY_WOOD, TILE_TERRACOTTA, of(&[TILE_TERRACOTTA, HERRING_DARK], 5), TERRAZZO, TERRAZZO][t],
        office: [GREY_WOOD, CONCRETE_DARK, CARPET_OFFICE, PARQUET, HERRING_DARK][t],
    }
}
/// The middle of the gate, and that of the door to the shop.
fn doors(q: &Plan) -> [i32; 2] {
    [q.one[0] as i32, q.split + (q.w - q.split) / 2]
}

/// The front of it: clean, lit, and a little lower than its neighbours.
fn front(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, t, kuro) = (q.w, k.o.tier, k.o.culture == 3);
    let (x0, x1, z0, zb) = (0, w - 1, 2, 13);
    let c = coat(k, m);
    let door = doors(q);
    let iron = if t >= 2 { STEEL_DARK } else { m.beam };
    k.floor((0, 0, w - 1, z0 - 1), 0, |_, z| if z == 0 { PAVER_DARK } else { PAVER });
    k.walls((x0, z0, x1, zb), 1, 13, m.face);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, zb - 1), 1, 6);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, zb - 1), UP, 12);
    let hole: Vec<(i32, i32)> = (1..w - 1).flat_map(|x| (3..zb).map(move |z| (x, z))).filter(|(x, z)| k.c.get(*x, 0, *z) == AIR).collect();
    k.floor((x0 + 1, z0 + 1, x1 - 1, zb - 1), 0, |x, z| if hole.contains(&(x, z)) { AIR } else { c.laid });
    k.floor((x0 + 1, z0 + 1, x1 - 1, zb - 1), UP - 1, |_, _| c.office);
    k.floor((x0, z0, x1, zb), 13, |_, _| CONCRETE_DARK);
    k.walls((x0, z0, x1, zb), 14, 14, if kuro { STEEL_DARK } else { m.trim });
    // ---- to the street: high windows and frosted for the hall, for it is nobody's business; and for the shop glass right down to the pavement
    // (it has been cleaned so often that one does not see it any more. It is half as thick as a wall, and there is nothing else in the way)
    let plate = st(GLASS_SHOP, shape::BEAM_X);
    for x in 1..w - 1 {
        let shop = x > q.split;
        let pier = x == q.split || (x - q.split).rem_euclid(5) == 0;
        // (and the last four metres before the shop are for what is written there)
        let blind = pier || !shop && !(door[0] - 5..q.split - 4).contains(&x);
        for y in 1..=5 {
            let s = if shop { if pier || y == 5 { c.meat } else { plate } } else if blind || y < 3 || y == 5 { c.bath } else if t == 0 { plate } else { GLASS_FROST };
            k.put(x, y, z0, s);
        }
        // upstairs every bay is somebody else's: one has the light on, one has drawn the curtains, and in one nobody has ever been seen
        let bay = (x - q.split).div_euclid(5);
        let pane = match (m.dice / 3 + bay * 5).rem_euclid(7) { 0 if !kuro => GLASS_AMBER, 1 if !kuro => GLASS_CURTAINED, 2 if t == 0 => CORRUGATED_RUST, _ => GLASS_DARK };
        for y in UP + 1..=UP + 3 {
            if !pier { k.put(x, y, z0, pane) }
        }
    }
    // two ways in, and both of them wide enough for the large ones
    for (i, x) in door.into_iter().enumerate() {
        k.fill((x - 1, 1, z0), (x + 1, 4, z0), AIR);
        k.fill((x - 2, 5, z0), (x + 2, 5, z0), if i == 1 { c.meat } else if kuro { NEON_BAR_WHITE } else { iron });
        for d in [-2, 2] { k.fill((x + d, 1, z0), (x + d, 4, z0), if i == 0 { iron } else { c.meat }) }
    }
    // ---- a ledge, so that it throws a shadow, as far as the iron over the gate; and over the shop something against the sun
    for x in 0..w {
        if x > door[0] + 1 { k.put(x, UP, z0 - 1, st(if kuro { STEEL_DARK } else { CONCRETE_WHITE }, shape::SLAB_TOP)) }
        k.put(x, 13, z0 - 1, st(if kuro { STEEL_DARK } else { m.trim }, shape::STAIR_TOP + S as u16));
        if x > q.split {
            // (some of it has been taken by the wind, and nobody has been up)
            let gone = t == 0 && hash01(0xA3, &[x as i64, m.dice as i64]) < 0.2;
            if kuro {
                k.put(x, 5, z0 - 1, st(c.shade, shape::SLAB_TOP));
                if t > 0 { k.put(x, 5, z0 - 2, st(if m.trim == STEEL_DARK { NEON_BAR_WHITE } else { m.trim }, shape::PLATE + S as u16)) }
            } else if !gone {
                k.put(x, 6, z0 - 1, st(c.shade, shape::SLAB));
                k.put(x, 5, z0 - 2, st(c.shade, shape::SLAB_TOP));
            }
        }
    }
    // ---- the wall between the two, with a door in it that is mostly open
    k.fill((q.split, 1, z0 + 1), (q.split, 6, zb - 1), m.pale);
    k.fill((q.split, 1, 5), (q.split, 4, 6), AIR);
    // ---- and the wall at the back: glass, from one side to the other. One can see everything. (Behind whoever sits at the counter there is no post in it)
    for x in 1..w - 1 {
        for y in 1..=6 {
            let post = x % 4 == 0 && !(door[0] + 3..q.split).contains(&x) || x == q.split;
            k.put(x, y, zb, if post { iron } else if y == 1 || y == 6 { iron } else { plate });
        }
        for y in UP - 1..=12 {
            // (up there it goes down to the floor. Whoever sits before it has the rail at their feet)
            k.put(x, y, zb, if x % 4 == 0 || y == 12 { iron } else { plate });
        }
    }
    // (the rail comes in to them here, and goes out again)
    for x in [q.shop.0, q.shop.1] {
        let a = x.floor() as i32;
        let b = if x.fract() < 0.5 { a - 1 } else { a + 1 };
        for x in [a, b] { k.fill((x, 1, zb), (x, 6, zb), AIR) }
    }
    // the way through for whoever works there: wide, high, and hung with strips
    let back = q.wx.0 - 3;
    k.fill((back, 1, zb), (back + 1, 4, zb), AIR);
    k.fill((back - 1, 5, zb), (back + 2, 5, zb), iron);
    // up to the offices, behind the counter
    k.flight((1, 1, 11), E, 7, 1, TREAD_PLATE, KEEP);
    k.fill((1, UP - 1, 11), (8, UP - 1, 11), AIR);
    k.put(8, UP - 1, 11, TREAD_PLATE);
    for x in 1..=7 { k.put(x, UP, 10, st(m.fence, shape::PLATE + S as u16)) }
    // ---- within: tiled as high as people lean, and painted over that as high as the ladder went; a false ceiling, with a square of it missing here and there
    lined(k, (1, 3, q.split - 1, zb - 1), (1, 6), |y| if y == 1 { c.dado } else if y < 5 { c.wall } else if kuro { c.bath } else if t < 4 { PLASTER_CREAM } else { PLASTER_WHITE });
    lined(k, (q.split + 1, 3, w - 2, zb - 1), (1, 6), |y| if y == 1 && !kuro { WASH_TILE } else if y < 5 { if kuro { m.pale } else { TILE_WHITE } } else if kuro { c.dado } else if t < 4 { PLASTER_CREAM } else { PLASTER_WHITE });
    if c.over != AIR {
        for x in 1..w - 1 {
            for z in 3..zb {
                let gone = t <= 2 && !kuro && hash01(0xCE1, &[x as i64, z as i64, m.dice as i64]) < 0.05;
                // (where the smoke goes when nobody lets it out, it has turned)
                let (a, b) = if x < q.split { (x - 1, q.split - 1 - x) } else { (x - q.split - 1, w - 2 - x) };
                let brown = !kuro && t < 4 && a.min(b) + (z - 3).min(zb - 1 - z) < 3 + (hash01(0xB0, &[x as i64, z as i64]) * 2.0) as i32;
                if x != q.split && !gone && k.c.get(x, UP - 1, z) != AIR && k.free(x, 6, z) { k.put(x, 6, z, st(if brown { PLASTER_CREAM } else { c.over }, shape::CEIL)) }
            }
        }
    }
    // (half of them are dead. It was meant to be for a month. There is one over whoever has just come in, and one over whoever sits there; and so it is in the shop. The others have only ever had as many
    // as they need)
    // (and no two of them are of one make: it is white where people wait, and yellow where somebody has to sit)
    let up = |k: &mut Work, x: i32, y: i32, z: i32, on: bool| {
        let lamp = if kuro { LAMP_TUBE } else if t < 4 && z == 10 { LAMP_WARM } else { LAMP };
        if on { k.put(x, y, z, st(lamp, shape::CEIL)) } else if !kuro { k.put(x, y, z, st(GRATE, shape::CEIL)) }
    };
    let at: Vec<i32> = (3..w - 2).step_by(5).collect();
    for (n, x) in at.iter().enumerate() {
        let shop = *x > q.split;
        let (first, last) = (n == 0 || shop && at[n - 1] < q.split, n + 1 == at.len() || !shop && at[n + 1] > q.split);
        for z in [5, 10] {
            for x in [*x, x + 1] {
                if x == q.split || x > w - 2 || k.c.get(x, UP - 1, z) == AIR { continue }
                let on = if shop { first && z == 10 || last && z == 5 } else { first && z == 5 || last && z == 10 };
                up(k, x, 6, z, on);
                up(k, x, 12, z, (n + (z / 5) as usize) % 2 == 0);
            }
        }
    }
    // ---- benches: whoever takes them in, whoever sells them, whoever sees that nobody goes where they should not
    k.bench(ST_DESK, door[0] + 3, 1, 7, N);
    k.bench(ST_COUNTER, door[0] + 4, 1, 7, N);
    k.bench(ST_GUARD, door[0] + 3, 1, 11, W);
    let sx = q.split + 4;
    for x in 0..3 {
        k.bench(if x == 0 { ST_REGISTER } else { ST_COUNTER }, sx + x, 1, 7, N);
    }
    k.bench(ST_TERMINAL, q.split + 3, UP, 11, S);
    k.bench(ST_DESK, q.split - 4, UP, 5, S);
    k.place("intake", (1, 3, q.split - 1, zb - 1), 1);
    k.place("partshop", (q.split + 1, 3, w - 2, zb - 1), 1);
    k.place("offices", (9, 3, w - 2, zb - 1), UP);
}
/// Boards, or tiles, or plaster on the inside of the walls of a room, wherever there is a wall: what of, by how high up it is.
fn lined(k: &mut Work, (x0, z0, x1, z1): Rect, (y0, y1): (i32, i32), of: impl Fn(i32) -> Id) {
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if !k.free(x, y, z) { continue }
                let edge = [z == z0, x == x1, z == z1, x == x0];
                let on: Vec<u16> = (0..4).filter(|d| edge[*d] && full_opaque(k.c.get(x + DIR[*d].0, y, z + DIR[*d].1))).map(|d| d as u16).collect();
                let s = match on[..] { [d] => shape::PLATE + d, [0, 3] => shape::PLATE_L + 3, [a, b] if b == a + 1 => shape::PLATE_L + a, _ => continue };
                k.put(x, y, z, st(of(y), s));
            }
        }
    }
}

/// Where there is a pane out of the roof: over the yard, and never over the well, or it would be day down there. One of the two sorts of people have left them where they fell out; the others have
/// cut theirs, all of a size, in a row.
fn panes(q: &Plan, kuro: bool) -> [(i32, i32); 4] {
    let mid = q.mid().0 as i32;
    if kuro { [15, 19, 23, 27].map(|z| (q.wx.0 - 4, z)) } else { [(q.wx.0 - 2, q.wz.0 + 6), (mid + 1, q.wz.1 + 4), (q.wx.1 + 3, q.wz.1), (q.wx.1 + 3, 15)] }
}
/// Over the well: a hall of brick as high as a church, with a roof of trusses and of whatever there was to mend it with, and two chimneys that never stop.
fn hall(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, d) = (q.w, q.d);
    let (z0, z1, top) = (13, d - 1, 23);
    // ---- walls, with a rib at every fourth metre and tall windows between
    for x in 0..w {
        for z in [z0, z1] {
            for y in 1..=top {
                if z == z0 && y < 14 { continue }
                let rib = x % 4 == 0;
                let s = if rib { m.rib } else if y >= 9 && y <= 19 && z == z1 { if y == 14 { m.beam } else { GLASS_AMBER } } else if z == z0 && y >= 16 && y <= 20 { GLASS_AMBER } else { m.wall[0] };
                k.put(x, y, z, s);
            }
        }
    }
    for z in z0..=z1 {
        for x in [0, w - 1] {
            for y in 1..=top {
                let rib = (z - z0) % 4 == 0;
                let s = if rib { m.rib } else if (9..=19).contains(&y) { if (14..=16).contains(&y) { m.beam } else { GLASS_FROST } } else { m.wall[0] };
                k.put(x, y, z, s);
            }
        }
    }
    // (from the window on there is no floor, as wide as the well is: one sees down past whoever is on the first of the lines)
    let open = |x: i32, z: i32| (q.wx.0..=q.wx.1).contains(&x) && z > z0 && z < q.wz.0;
    // (and whatever has been cut through it or built into it stays: the top of a stair is one of those)
    let kept: Vec<(i32, i32, State)> = (1..w - 1).flat_map(|x| (z0 + 1..z1).map(move |z| (x, z))).filter_map(|(x, z)| { let s = k.c.get(x, 0, z); if open(x, z) { Some((x, z, AIR)) } else { (s != m.rock).then_some((x, z, s)) } }).collect();
    k.floor((1, z0 + 1, w - 2, z1 - 1), 0, |x, z| if let Some(q) = kept.iter().find(|q| (q.0, q.1) == (x, z)) { q.2 } else { m.floor[0] });
    for y in 1..=top {
        for x in 1..w - 1 {
            for z in z0 + 1..z1 {
                if matches!(k.c.get(x, y, z), KEEP) { k.put(x, y, z, AIR) }
            }
        }
    }
    // ---- the roof: two slopes, and a lantern along the top of them that was glass once. Soot has seen to that, and sheet iron after it, and tarred boards; so that it is night in there. Where a pane has
    // gone at last it is day, as broad as a door, all the way down
    let (mid, t, kuro) = (w / 2, k.o.tier, k.o.culture == 3);
    let gone = panes(q, kuro);
    let mend: [Id; 5] = if kuro { [ROOF_ZINC, ROOF_ZINC, ROOF_ZINC, ROOF_ZINC, CLAD_BLACK] } else if t == 0 { [CORRUGATED_RUST, CORRUGATED_RUST, TARRED, CORRUGATED_RUST, BATTEN_TAR] } else { [TARRED, CORRUGATED, CORRUGATED_RUST, TARRED, BATTEN_TAR] };
    for x in 0..w {
        let up = top + 1 + ((mid - (x - mid).abs()) / 2);
        for z in z0..=z1 {
            let truss = (z - z0) % 4 == 0;
            let lot = hash01(0x2007, &[(x / 3) as i64, ((z + x / 3 * 2) / 3) as i64, m.dice as i64]);
            let sheet = if kuro { if (x - mid).abs() <= 2 { CLAD_BLACK } else { ROOF_ZINC } } else if (x - mid).abs() <= 2 { mend[3 + (z / 2 % 2) as usize] } else { mend[(lot * 5.0) as usize % 5] };
            k.put(x, up, z, if gone.contains(&(x, z)) { if kuro { GLASS_SHOP } else { AIR } } else if truss { m.beam } else { sheet });
            if z == z0 || z == z1 {
                for y in top + 1..up { k.put(x, y, z, m.wall[0]) }
            }
            if truss && x % 2 == 0 && x > 0 && x < w - 1 {
                k.put(x, top, z, st(m.beam, shape::BEAM_X));
                k.fill((x, top + 1, z), (x, up - 1, z), st(m.beam, shape::POST));
            } else if truss && x > 0 && x < w - 1 {
                k.put(x, top, z, st(m.beam, shape::BEAM_X));
            }
        }
    }
    // (and what windows there are have been boarded up from within, for nothing came in by them but dirt. Here and there a board has come off again)
    let boards = |x: i32, y: i32, z: i32| {
        if kuro { return CLAD_BLACK }
        // (tarred, nearly all of it; and only where nobody could get tar there is a sheet of iron)
        match hash01(0xB0A2, &[((x + z) / 3) as i64, (y / 5) as i64, m.dice as i64]) { v if v < 0.46 => BATTEN_TAR, v if v < 0.92 => TARRED, _ if t == 0 => CORRUGATED_RUST, _ => CORRUGATED }
    };
    let off = |x: i32, y: i32, z: i32| !kuro && hash01(0xB0A3, &[x as i64, y as i64, z as i64, m.dice as i64]) < 0.018;
    for y in 9..=20 {
        for z in z0 + 1..z1 { for (x, e) in [(1, W), (w - 2, E)] { if y < 20 && !off(x, y, z) { k.soft(x, y, z, st(boards(x, y, z), shape::PLATE + e as u16)) } } }
        for x in 1..w - 1 { for (z, e) in [(z0 + 1, N), (z1 - 1, S)] { if (e == S || y > 15) && !off(x, y, z) { k.soft(x, y, z, st(boards(x, y, z), shape::PLATE + e as u16)) } } }
    }
    // ---- the chimneys: up through all of it, from the fire
    for (x, h) in [(0, 50), (w - 3, 57)] {
        let z = z1 - 2;
        for y in FEET[4]..h.min(57) {
            for a in 0..3 {
                for b in 0..3 {
                    let core = a == 1 && b == 1;
                    k.put(x + a, y, z + b, if core { if y < 48 { EMBER } else { AIR } } else if y % 9 == 0 { m.rib } else if y < FEET[4] + 3 { FIRE_BRICK } else if kuro && y < 1 { m.wall[4] } else { SOOT_BRICK });
                }
            }
        }
        k.smoke(x + 1, h.min(57) - 1, z + 1);
    }
    // ---- receiving: a shutter that is only up at night, and the bin everything is thrown into
    k.fill((0, 1, 16), (0, 5, 18), ROLLER);
    k.fill((0, 6, 15), (0, 6, 19), HAZARD);
    k.walls((1, 14, 4, 16), 1, 2, m.rib);
    k.fill((2, 1, 14), (3, 2, 15), AIR);
    k.fill((4, 2, 14), (4, 2, 15), AIR);
    k.put(4, 1, 15, st(m.rib, shape::SLAB));
    let by = q.wz.0 + 4;
    k.bench(ST_WORKBENCH, q.wx.0 - 3, 1, by, W);
    k.bench(ST_WORKBENCH, q.wx.0 - 3, 1, by + 3, W);
    k.bench(ST_GENERATOR, w - 3, 1, d - 4, W);
    k.prop(p::TOOL_TROLLEY, q.wx.0 as f32 - 2.5, 1.0, by as f32 + 2.0, 1.0);
    // (whoever works there all day long is plugged in at the wall behind the tank; and what is not wanted lies at the foot of the heap, in the corner behind the stairs)
    k.prop(p::CHARGING_POST, w as f32 - 1.62, 1.0, if q.w > 30 { 25.0 } else { 18.9 }, 3.0);
    let (a, b) = if q.w > 30 { (4.7, 7.5) } else { (4.75, 6.92) };
    k.prop(p::PART_HEAP, a, 1.0, d as f32 - 4.5, 0.0);
    k.prop(p::PART_HEAP, b, 1.0, d as f32 - 4.15, 2.0);
    k.prop(p::OIL_PUMP, w as f32 - 2.0, 1.0, q.wz.0 as f32 + 3.0, 3.0);
    k.place("partsyard", (4, z0 + 1, q.wx.0 - 2, d - 4), 1);
    k.far([0, 0, 0], [w, 14, 13], 0.0, m.face, CONCRETE_DARK, true);
    k.far([0, 0, 13], [w, 28, d], 0.25, m.wall[0], CORRUGATED, false);
    k.far([w - 3, 0, d - 3], [w, 57, d], 0.0, SOOT_BRICK, SOOT_BRICK, false);
    k.far([0, 0, d - 3], [3, 50, d], 0.0, SOOT_BRICK, SOOT_BRICK, false);
}

/// Under every belt there is something it stands on: one walks round it, or climbs over it.
fn underfoot(k: &mut Work, tracks: &[Track]) {
    for t in tracks.iter().filter(|t| t.how == How::Belt) {
        let mut s = 0.0;
        while s <= t.long() {
            let (p, d) = t.at(s);
            let y = (p.y - BELT + 0.05).floor() as i32;
            let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
            let up = p.y - (y as f32 + BELT);
            let under = k.c.props.iter().any(|q| { let s = crate::world::props::DEFS[q.kind as usize].size; (s[0] > 60.0) && (q.pos[1] - y as f32).abs() < 1.0 && { let (a, b) = q.yaw.sin_cos(); let (w, d) = ((s[0] * b.abs() + s[2] * a.abs()) / 64.0, (s[0] * a.abs() + s[2] * b.abs()) / 64.0); (q.pos[0] - p.x).abs() < w && (q.pos[2] - p.z).abs() < d } });
            if d.y.abs() < 0.05 && up < 0.3 && !under && k.c.get(x, y, z) == AIR && k.c.get(x, y - 1, z) != AIR {
                k.put(x, y, z, st(STEEL_DARK, shape::SLAB));
            }
            s += 0.4;
        }
    }
}

/// What has come to be there in sixty years: what stands along the walls of every floor and runs under the ceilings, and the soot on all of it.
fn dress(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, d) = (q.w, q.d);
    let kuro = k.o.culture == 3;
    // ---- piers, as black as everything else that holds something up; and a loom of cable between them
    for l in 1..5usize {
        let y = FEET[l];
        for x in (2..w - 2).step_by(4) {
            for z in [0, d - 1] { k.fill((x, y, z), (x, y + 6, z), m.pier) }
            if l < 4 { k.fill((x + 1, y + 4, 0), (x + 2, y + 5, 0), CABLE_LOOM) }
        }
        for z in (3..d - 2).step_by(4) { for x in [0, w - 1] { k.fill((x, y, z), (x, y + 6, z), m.pier) } }
    }
    // ---- soot goes up, and so a wall is blacker the higher one looks. (And nobody has ever got the same brick twice.) The others tile theirs as high as one can reach, and wash it
    for x in 0..w {
        for z in 0..d {
            if x > 0 && z > 0 && x < w - 1 && z < d - 1 { continue }
            for y in FEET[4]..24 {
                let s = k.c.get(x, y, z);
                let floor = FEET.iter().rposition(|f| y < f + 7 && y >= *f).unwrap_or(0);
                let up = if y > 0 { (y - 1) as f32 / 14.0 } else { (y - FEET[floor]) as f32 / 7.0 };
                if kuro {
                    if floor > 1 && s == m.wall[floor] && y - FEET[floor] < 2 { k.put(x, y, z, CLAD_BLACK) }
                } else if s == SOOT_BRICK {
                    let (a, b) = ((x + z) as i64, y as i64);
                    let lot = hash01(0x5007, &[(a + b.div_euclid(2) * 3).div_euclid(4), b.div_euclid(2), m.dice as i64]);
                    let own = hash01(0x5008, &[a, b, (x * 3 + z) as i64]);
                    if up * 0.75 + own * 0.35 > 0.8 { k.put(x, y, z, BLACK_BRICK) } else if lot < 0.3 { k.put(x, y, z, DARK_BRICK) }
                }
            }
        }
    }
    // ---- pipes under every ceiling, along the back of the galleries
    for l in 1..5usize {
        let y = FEET[l] + 6;
        for x in 1..w - 1 {
            for z in [1, d - 2] { if k.free(x, y, z) { k.put(x, y, z, st(if l % 2 == 0 { PIPES } else { CABLE_LOOM }, 0)) } }
        }
        for z in 2..d - 2 {
            if k.free(w - 2, y, z) && !(q.throat.1 as i32 - 2..=q.throat.1 as i32 + 1).contains(&z) { k.put(w - 2, y, z, st(PIPES, 0)) }
        }
    }
    // ---- a fan as high as a floor in the end wall of each of the upper two, that brings the smoke round again
    for l in [1usize, 3] {
        fan(k, (w - 1, FEET[l] + 3, q.wz.1 - 2), m.rib, l == 3);
    }
    // ---- and what is pushed out of the way when anybody comes
    k.prop(p::PART_BIN, q.home + if q.wind.2 == 3.0 { 4.6 } else { 2.0 }, feet(2), 13.4, 1.0);
    k.prop(p::PART_HEAP, w as f32 - 2.1, feet(3), 11.4, 0.0);
    k.prop(p::PART_HEAP, w as f32 - 5.6, feet(3), 2.4, 0.0);
    let cx = q.mid().0;
    for (l, x, z) in [(1usize, 2.6f32, 11.6f32), (3, 3.6, 11.4)] {
        k.prop(p::TOOL_TROLLEY, cx + x, feet(l), z, 0.0);
    }
    corner(k, q, m);
    k.place("breakroom", (4, d - 4, 12, d - 2), FEET[sits(m)]);
    for l in 1..5usize {
        let name = ["", "partsorting", "rackhall", "crusher", "foundry"][l];
        k.place(name, (6, 11, q.wx.0 + 8, q.wz.0 - 2), FEET[l]);
    }
}
/// The floor on which they sit when nothing is going on.
fn sits(m: &Stuff) -> usize {
    1 + (m.dice / 13 % 2) as usize
}
/// The way everybody goes on that floor, there and back, as a line from place to place: from the foot of the stairs to the machines, and round the well.
fn beaten(q: &Plan, l: usize) -> Vec<[f32; 2]> {
    let (west, east, north, south) = (q.wx.0 as f32 - 2.0, q.wx.1 as f32 + 2.9, q.wz.0 as f32 - 2.4, q.wz.1 as f32 + 2.9);
    let foot = [3.4, if l % 2 == 1 { q.wz.0 as f32 + 11.4 } else { q.wz.0 as f32 - 0.4 }];
    match l {
        0 => vec![[1.2, 17.5], [west, 17.5], [west, south], [east, south], [east, 15.0]],
        1 => vec![foot, [west, south], [west, 11.4], [east, 11.4], [east, south], [west, south]],
        2 => vec![foot, [west, north], [west, 12.0], [east, 12.4], [east, south], [west, south], [west, north]],
        3 => vec![foot, [west, south], [west, 12.8], [east, 12.8], [east, south]],
        _ => vec![foot, [6.0, 5.0], [q.wx.1 as f32 - 2.0, 5.0], [q.wx.0 as f32 + 1.0, north], [west, south], [east, south]],
    }
}
/// What one walks on. Nobody ever laid a whole floor here: there was so much of the one sort of plate, and then so much of another, and a piece was let in wherever something had come down on
/// it. Along the walls it is black, for nobody sweeps there; and where everybody goes it is worn.
fn paving(k: &mut Work, q: &Plan, m: &Stuff) {
    let (t, kuro) = (k.o.tier, k.o.culture == 3);
    let far = |p: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let u = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz).max(0.01)).clamp(0.0, 1.0);
        (p[0] - a[0] - dx * u).hypot(p[1] - a[1] - dz * u)
    };
    for l in 0..5usize {
        let y = FEET[l] - 1;
        // (the others have a lane for it, two wide, laid in tiles, and it turns only at right angles)
        let way = if kuro { beaten(q, l).windows(2).flat_map(|v| [v[0], [v[1][0], v[0][1]], v[1]]).map(|p| p.map(|v| v.round())).collect() } else { beaten(q, l) };
        // two or three sorts, and what it is where they walk, and where nobody does
        let (of, worn, dirt): ([Id; 3], Id, Id) = match (l, kuro) {
            (0, false) => ([CONCRETE_DARK, CONCRETE_DARK, RIVETED], if t >= 3 { STEEL_DARK } else { ASH }, ASPHALT),
            (1, false) => ([TILE_WHITE, TILE_SLATE, CONCRETE_DARK], CONCRETE, ASPHALT),
            (2, false) => ([RIVETED, STEEL_DARK, CAST_BLACK], STEEL, ASPHALT),
            (3, false) => ([RIVETED, CAST_BLACK, STEEL_DARK], if t == 0 { RUST_PLATE } else { STEEL }, CINDER),
            (_, false) => ([CLINKER, CINDER, CLINKER], ASH, CINDER),
            (1, true) => ([TILE_SLATE; 3], CLAD_WHITE, CLAD_BLACK),
            (3, true) => ([STEEL_DARK; 3], CLAD_BLACK, CLAD_BLACK),
            (_, true) => ([CONCRETE_DARK; 3], CLAD_BLACK, CLAD_BLACK),
        };
        // (there are three lids to a floor, and each of them for a reason: under the chain, at the drain, and where one gets at the pipes)
        let lids = [(q.throat.0 as i32 - 3, q.throat.1 as i32 + 3), (q.mid().0 as i32 + 1, q.wz.1 + 2), (q.wx.0 - 3, q.wz.0 - 3)];
        for x in 1..q.w - 1 {
            for z in 1..q.d - 1 {
                let s = k.c.get(x, y, z);
                if s != m.floor[l] && s != SCORCHED_PLATE && s != SLAG { continue }
                let p = [x as f32 + 0.5, z as f32 + 0.5];
                let off = way.windows(2).map(|v| far(p, v[0], v[1])).fold(f32::MAX, f32::min);
                let edge = (x - 1).min(z - 1).min(q.w - 2 - x).min(q.d - 2 - z);
                let h = |k: i64| hash01(0x9A7E, &[l as i64, x as i64, z as i64, k]);
                // (pieces of four by three, and no seam that goes on for longer than that)
                let lot = hash01(0x9A7D, &[l as i64, (x + z.div_euclid(3) * 2).div_euclid(4) as i64, z.div_euclid(3) as i64, m.dice as i64]);
                let s = if lids.contains(&(x, z)) { SCORCHED_PLATE }
                    else if kuro { if off < 1.0 { worn } else if edge < 1 { dirt } else { of[0] } }
                    else if (off < 0.5 || off < 1.05 && h(1) < 0.45) && !(l == 1 && z > q.wz.0 - 4) { worn }
                    else if edge < 1 && h(2) < 0.85 || edge < 2 && h(2) < 0.3 { dirt }
                    // (tiled white as far as the hose gets, and slate from there on)
                    else if l == 1 { of[if z < q.wz.0 - 3 - (lot * 3.0) as i32 { 0 } else if lot < 0.84 { 1 } else { 2 }] }
                    else { of[if lot < 0.5 { 0 } else if lot < 0.8 { 1 } else { 2 }] };
                k.put(x, y, z, s);
                // (nobody underneath is to look up at the white of it)
                if matches!(s, TILE_WHITE | CLAD_WHITE) && k.c.get(x, y - 1, z) == AIR { k.put(x, y - 1, z, st(CAST_BLACK, shape::CEIL)) }
            }
        }
    }
}

/// A fan as high as a floor in the end wall: a grating, and before it five blades in a ring. It brings the smoke round again, and it has never been stopped to be oiled. (Over the fire it is the
/// flue that is behind it, and one sees that it is.)
fn fan(k: &mut Work, (x, y, z): (i32, i32, i32), rim: Id, hot: bool) {
    for a in -2..=2i32 {
        for b in -2..=2i32 {
            let far = a.abs() + b.abs();
            k.put(x, y + a, z + b, if a.abs() == 2 && b.abs() == 2 { rim } else if hot && far == 0 { HOT_STEEL } else { BIO_GRATE })
        }
    }
    let o = [x as f32 - 0.24, y as f32 + 0.5, z as f32 + 0.5];
    if hot { draws(k, [o[0] - 0.5, o[1], o[2]], Motion::Still, |s| {
        // (the flue, from the wall to the middle of it; and bars before the blades, for there was a time when somebody still put their hand in)
        let c = s.at([x as f32 - 0.02, o[1], o[2]]);
        s.lit(|s| for (i, t) in [0x3A0C04, 0x6A1A06, 0xA8380C, 0xE87020].into_iter().enumerate() { let r = [72.0, 54.0, 35.0, 17.0, 0.0]; s.m.lathe(c, [-1.0, 0.0, 0.0], &[[r[i], 0.1 * i as f32], [r[i + 1], 0.1 * i as f32]], 18, "plaster_white", hx(t)) });
        for i in -2..=2 { let c = i as f32 * 0.8; s.bar([o[0] - 0.36, o[1] + c, o[2] - 2.4], [o[0] - 0.36, o[1] + c, o[2] + 2.4], 0.06, "cast_black", BARE) }
        for e in LR { s.bar([o[0] - 0.36, o[1] - 2.4, o[2] + e * 1.3], [o[0] - 0.36, o[1] + 2.4, o[2] + e * 1.3], 0.06, "cast_black", BARE) }
    }) }
    draws(k, o, Motion::Spin { axis: 0, rate: 0.22 }, |s| {
        s.m.lathe([0.0; 3], [1.0, 0.0, 0.0], &[[73.0, -5.0], [79.0, -5.0], [79.0, 7.0], [73.0, 7.0], [73.0, -5.0]], 20, "cast_black", BARE);
        s.m.round([-8.0, 0.0, 0.0], [7.0, 0.0, 0.0], 10.0, 13.0, 10, "steel_dark", BARE);
        for i in 0..5 {
            let (sn, cs) = (i as f32 / 5.0 * std::f32::consts::TAU + 0.3).sin_cos();
            // (one of them has been bent, and bent back)
            s.m.taper([0.0, cs * 9.0, sn * 9.0], [if i == 2 { -3.0 } else { 0.0 }, cs * 71.0, sn * 71.0], [2.2, 16.0], [1.4, 31.0], if i == 2 { 48.0 } else { 36.0 }, if i == 2 { "rust_plate" } else { "cast_black" }, BARE);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::own::machina::{RECLAIM_YARD, RECYCLER};
    use crate::civ::place::Placed;
    use crate::civ::plan::{build, Order};
    use crate::life::mill::floor::{Floor, To};
    use crate::world::rig;

    pub fn house(arch: u16, culture: u8, tier: u8, seed: u64) -> Placed {
        let p = build(&Order { arch, culture, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None });
        Placed { stand: Stand { x: 100, y: 80, z: 200, rot: 0, w: p.c.w, d: p.c.d }, plan: std::sync::Arc::new(p) }
    }

    /// Every machine is fed, and whatever it hands on goes somewhere; and one gets from the cradle to the fire without being carried.
    #[test]
    fn everything_hangs_together() {
        for (arch, culture) in [(RECYCLER, 2u8), (RECLAIM_YARD, 3)] {
            let f = Floor::of(&house(arch, culture, 2, 5));
            assert!(f.stands.len() >= 24, "{} machines", f.stands.len());
            assert_eq!(f.all(p::RAIL_FORK).count(), 1, "where one rail goes off another there are points in it");
            // (somebody gets up from the one, a tray is lifted off the other, and those three take what comes to them by hand)
            let known = ["port 1 of the stitcher", "port 2 of the valet", "port 2 of the library", "port 2 of the wheel", "nothing comes to the cradle", "nothing comes to the hatch", "nothing comes to the claw"];
            let loose: Vec<&String> = f.loose.iter().filter(|l| !known.iter().any(|k| l.starts_with(k))).collect();
            assert!(loose.is_empty(), "in the yard of people {culture}:\n{}", loose.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
            for (i, l) in f.lines.iter().enumerate() {
                let dead = l.end == To::Nowhere && !l.t.round;
                eprintln!("{i:2} {:?} {:.0} m, stops {:?}, forks {:?}, ends {:?}", l.t.how, l.t.long(), l.stops.iter().map(|q| (f.stands[q.stand as usize].rig.calls, (q.s * 10.0).round() / 10.0)).collect::<Vec<_>>(), l.forks, l.end);
                let _ = dead;
            }
        }
    }

    /// The belts are as much in one's way as a table is. Whoever works there gets round them all the same, or over them, and to one side or the other of every machine.
    #[test]
    fn one_gets_round_the_belts() {
        let mut bad = vec![];
        for (arch, culture) in [(RECYCLER, 2u8), (RECLAIM_YARD, 3)] {
            for tier in [0, 2, 4] {
                let h = house(arch, culture, tier, 5);
                let c = &h.plan.c;
                let f = Floor::drawn(c);
                assert!(f.blocks.len() > 20 && f.beside.len() == f.stands.len());
                let k = crate::civ::ways::Walk::among(c, &f.blocks);
                for (s, b) in f.stands.iter().zip(&f.beside).filter(|s| !matches!(s.0.q.kind, p::THROAT | p::RAIL_FORK | p::MAGNET | p::LADLE | p::WAIT_MARK | p::HATCH)) {
                    if !b.iter().any(|p| k.near(p.x.floor() as i32, p.y.round() as i32, p.z.floor() as i32)) {
                        bad.push(format!("people {culture}, tier {tier}: nobody gets to {} at {:.1}: {:.1} or {:.1}", s.rig.calls, s.at.translation, b[0], b[1]));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Nothing is in the way of whoever hangs there: no wall, no post, no floor, all the way along.
    #[test]
    fn there_is_room_for_them_to_hang() {
        for (arch, culture) in [(RECYCLER, 2u8), (RECLAIM_YARD, 3)] {
            for tier in [0, 2, 4] {
                let h = house(arch, culture, tier, 5);
                let c = &h.plan.c;
                let mut bad = vec![];
                for (n, t) in c.tracks.iter().enumerate() {
                    let mut s = 0.3;
                    while s < t.long() - 0.3 {
                        let (p, _) = t.at(s);
                        let (lo, hi, r) = match t.how { How::Rail => (-3.0, 0.4, 0.42), How::Belt => (0.15, 0.7, 0.3), How::Lift => (0.0, 0.6, 0.3), How::Chute => (0.0, 0.2, 0.2) };
                        let mut y = p.y + lo;
                        while y <= p.y + hi {
                            for (dx, dz) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
                                let at = ((p.x + dx).floor() as i32, y.floor() as i32, (p.z + dz).floor() as i32);
                                let b = c.get(at.0, at.1, at.2);
                                if b != KEEP && b != AIR && !passable(b) && crate::world::block::meta(b) & 31 == 0 {
                                    bad.push(format!("track {n} ({:?}) at {s:.1} m runs into {} at {at:?}", t.how, block(b).name));
                                }
                            }
                            y += 0.45;
                        }
                        s += 0.25;
                    }
                }
                bad.sort();
                bad.dedup_by_key(|b| b.split(" runs into ").last().map(|s| s.to_string()));
                assert!(bad.is_empty(), "people {culture}, tier {tier}:\n{}", bad.join("\n"));
            }
        }
    }

    /// And the machines stand on the floor, and not in one another, and not in a wall.
    #[test]
    fn the_machines_stand_clear() {
        for (arch, culture) in [(RECYCLER, 2u8), (RECLAIM_YARD, 3)] {
            let h = house(arch, culture, 2, 5);
            let q: Vec<_> = h.plan.c.props.iter().filter(|q| rig::of(q.kind).is_some() && !matches!(q.kind, p::RAIL_FORK | p::MAGNET | p::LADLE)).collect();
            let bx = |q: &crate::world::props::Prop| { let [w, _, d] = q.def().size.map(|v| v / 32.0); let (s, c) = q.yaw.sin_cos(); let (x, z) = ((w * c.abs() + d * s.abs()) * 0.5, (w * s.abs() + d * c.abs()) * 0.5); (q.pos[0] - x, q.pos[2] - z, q.pos[0] + x, q.pos[2] + z) };
            let mut bad = vec![];
            for (i, a) in q.iter().enumerate() {
                let (x0, z0, x1, z1) = bx(a);
                if x0 < 0.7 || z0 < 0.7 || x1 > h.stand.w as f32 - 0.7 || z1 > h.stand.d as f32 - 0.7 {
                    bad.push(format!("the {} is in the wall: {x0:.1} {z0:.1} to {x1:.1} {z1:.1}", a.def().name));
                }
                for b in &q[i + 1..] {
                    let (u0, v0, u1, v1) = bx(b);
                    let (dx, dz) = (x1.min(u1) - x0.max(u0), z1.min(v1) - z0.max(v0));
                    if (a.pos[1] - b.pos[1]).abs() < 2.0 && dx > 0.12 && dz > 0.12 {
                        bad.push(format!("the {} stands {:.1} by {:.1} in the {}", a.def().name, dx, dz, b.def().name));
                    }
                }
            }
            assert!(bad.is_empty(), "people {culture}:\n{}", bad.join("\n"));
        }
    }
}
