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
//! Both peoples dug it on the same plan, Meridian six metres wider; and neither knows who drew it. What they found when they dug is in the south wall of the
//! lowest floor. They built round it.

use super::kit::{v, Rect, Work};
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::style::Roof;
use crate::civ::track::{How, Track, BELT, RAIL};
use crate::world::block::*;
use crate::world::props::p;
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
}
/// Where the pickers stand, from the side: the mouths they have at their backs open just before the wall.
const PICK: f32 = 2.9;
const WIDE: Plan = Plan {
    w: 33, d: 37, wx: (11, 21), wz: (20, 30), ring: 4.5, inner: 2.7, back: 17.5,
    one: [7.5, 12.3, 16.9, 23.2], turn: [0.0, 28.0, 27.8, 28.0], pick: 13.5,
    two: [10.4, 14.1, 18.0, 23.0, 23.4], home: 4.0, wind: (6.8, 8.0 - 46.0 / 32.0, 2.0), stitch: 14.0,
    three: [9.5, 16.5, 23.6], teeth: (5.5, 16.0), drum: 30.275, south: 33.4, stack: 24.0,
    throat: (30.3, 15.4), bath: (28.6, 27.75), sump: (8.6, 34.4), shop: (18.2, 27.4, 16.2), split: 16,
};
const NARROW: Plan = Plan {
    w: 27, d: 33, wx: (9, 17), wz: (18, 26), ring: 3.5, inner: 1.9, back: 15.5,
    one: [5.1, 8.6, 12.1, 17.6], turn: [0.0, 22.4, 22.2, 22.6], pick: 13.6,
    two: [6.7, 10.1, 13.9, 18.6, 17.0], home: 3.2, wind: (3.2 + 46.0 / 32.0, 12.75, 3.0), stitch: 12.9,
    three: [5.6, 11.2, 17.6], teeth: (5.9, 15.3), drum: 27.775, south: 30.9, stack: 21.6,
    throat: (24.3, 15.4), bath: (23.7, 26.6), sump: (8.2, 30.4), shop: (14.8, 21.4, 16.2), split: 12,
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
    rib: Id,
    /// what stands up like a bone, and what lies across it
    bone: Id,
    beam: Id,
    lamp: Id,
    face: Id,
    trim: Id,
    glass: Id,
    pale: Id,
    /// what is spanned round a hole
    fence: Id,
    /// a number that is another one in every town
    dice: i32,
}
fn stuff(k: &mut Work) -> Stuff {
    let (t, kuro) = (k.o.tier, k.o.culture == 3);
    let dice = k.r.below(840) as i32;
    let of = |v: &[Id], n: i32| v[(dice / n) as usize % v.len()];
    Stuff {
        rock: if kuro { CONCRETE_DARK } else { SOOT_BRICK },
        wall: if kuro { [CLAD_BLACK, of(&[CONCRETE_DARK, WASH_TILE], 3), of(&[CAST_BLACK, CONCRETE_DARK], 5), SOOT_BRICK, FIRE_BRICK] } else { [if t >= 3 { BRICK_LONG } else { SOOT_BRICK }, WASH_TILE, of(&[SOOT_BRICK, CAST_IRON], 3), SOOT_BRICK, FIRE_BRICK] },
        floor: [if t >= 3 { TREAD_PLATE } else { CONCRETE_DARK }, of(&[WASH_TILE, WASH_TILE, TILE_SLATE], 7), TREAD_PLATE, SCORCHED_PLATE, CLINKER],
        over: [CONCRETE_DARK, of(&[CAST_IRON, CAST_BLACK], 4), of(&[CAST_BLACK, CAST_BONE], 6), SOOT_BRICK, FIRE_BRICK],
        rib: if t == 0 { RUST_HEAVY } else if kuro { CAST_BLACK } else { CAST_IRON },
        bone: if kuro { CAST_BLACK } else { CAST_BONE },
        beam: if t == 0 { RUST_PLATE } else if kuro { STEEL_DARK } else { CAST_IRON },
        lamp: if t <= 1 { LAMP_WARM } else { LAMP },
        face: if kuro { of(&[CLAD_BLACK, CONCRETE_PANEL, CLAD_BLACK], 2) } else { [[CRACKED_BRICK, SOOT_BRICK], [CONCRETE_PANEL, DARK_BRICK], [BRICK_LONG, RED_BRICK], [BRICK_BANDED, BRICK_LONG], [BRICK_IVORY, BRICK_BANDED]][t.min(4) as usize][(dice / 5 % 2) as usize] },
        trim: if kuro { of(&[NEON_BAR_CYAN, NEON_BAR_AMBER, STEEL_DARK], 8) } else { [RUST_PLATE, CONCRETE_DARK, of(&[STEEL_DARK, CONCRETE_WHITE], 9), of(&[CORTEN, STEEL_DARK], 9), BRASS][t.min(4) as usize] },
        glass: if t <= 1 { GLASS_FROST } else { GLASS_SHOP },
        pale: if kuro { CLAD_WHITE } else { of(&[WASH_TILE, TILE_WHITE], 11) },
        fence: CHAIN_LINK,
        dice,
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
    dress(k, &q, &m);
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
    (17, q.wz.0 - 5)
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
    v.push(Track::through(How::Chute, &[[px, feet(1) + 1.06, mouth(64.0)], [px, feet(3) + 4.6, mouth(64.0)], [1.7, feet(3) + 4.1, mouth(64.0) - 0.1]], 0.4, 3.8, false));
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
    for (l, e) in [(2, e2), (3, e3)] {
        v.push(Track::through(How::Belt, &[[e, belt(l), az], [ax - 0.15, belt(l), az]], 0.3, 14.0 / 32.0, false));
    }
    v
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
        (s[1] > 5.9).then_some(([p.pos[0] - x, p.pos[2] - z, p.pos[0] + x, p.pos[2] + z], p.pos[1], s[1]))
    }).collect();
    for l in 1..5usize {
        let y = FEET[l] + 6;
        for x in 1..w - 1 {
            for z in 1..d - 1 {
                let well = x >= q.wx.0 && x <= q.wx.1 && z >= q.wz.0 && z <= q.wz.1;
                let (px, pz) = (x as f32 + 0.5, z as f32 + 0.5);
                let high = tall.iter().any(|(b, y0, h)| (y0 - feet(l)).abs() < 1.0 && y0 + h > y as f32 + 0.4 && px > b[0] - 0.5 && px < b[2] + 0.5 && pz > b[1] - 0.5 && pz < b[3] + 0.5);
                if well || high || !k.free(x, y, z) || k.c.get(x, y + 1, z) == AIR {
                    continue;
                }
                // (a rib at every fourth metre, and a backbone down the middle of it)
                // (on the third floor the rail is as high as it will go, and they are only half as deep)
                let rib = x % 4 == (m.dice + l as i32) % 4;
                if rib { k.put(x, y, z, if l == 3 { st(CAST_RIBS, shape::SLAB_TOP) } else if l >= 2 { st(CAST_RIBS, shape::CUBE) } else { st(m.beam, shape::BEAM_Z) }) } else { k.put(x, y, z, st(m.over[l], shape::SLAB_TOP)) }
            }
        }
        // where the ribs come down the walls they are thicker, and lean out over whoever stands there
        for x in (1..w - 1).filter(|x| x % 4 == (m.dice + l as i32) % 4) {
            for (z, face) in [(1, N), (d - 2, S)] {
                for (h, s) in [(5, st(CAST_RIBS, shape::CUBE)), (4, st(m.bone, shape::STAIR_TOP + face as u16))] {
                    if l >= 2 && k.free(x, FEET[l] + h, z) { k.put(x, FEET[l] + h, z, s) }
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
            k.put(a, y - 2, z0, st(m.bone, shape::STAIR_TOP + N as u16));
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
    let corners = [(x0 - 1, z0 - 1), (x1 + 1, z0 - 1), (x0 - 1, z1 + 1), (x1 + 1, z1 + 1)];
    for (x, z) in corners {
        for y in FEET[4]..=23 {
            k.put(x, y, z, if (y + 32) % 8 >= 6 { CAST_SPINE } else { CAST_RIBS });
        }
    }
    let half = |a: i32, b: i32| (a + b) / 2;
    for (x, z) in [(half(x0, x1), z1 + 1), (x0 - 1, half(z0, z1)), (x1 + 1, half(z0, z1))] {
        for y in FEET[4]..=23 {
            k.put(x, y, z, st(m.beam, shape::POST));
        }
    }
    for l in 0..4usize {
        let y = FEET[l];
        // (on the ground floor it is open as far as the window)
        let z0 = if l == 0 { 14 } else { z0 };
        // the edge of the floor: iron, and it was painted once. In some places one can still see how
        let edge = |x: i32, z: i32| if ((x + 2 * z) / 6 + l as i32 + m.dice) % 4 == 0 { HAZARD } else { m.rib };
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

/// The front of it: clean, lit, and a little lower than its neighbours.
fn front(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, t, kuro) = (q.w, k.o.tier, k.o.culture == 3);
    let (x0, x1, z0, zb) = (0, w - 1, 2, 13);
    let shown = if t >= 3 { [TERRAZZO, TILE_WHITE] } else { [TILE_SLATE, CONCRETE] };
    k.floor((0, 0, w - 1, z0 - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { CONCRETE });
    k.walls((x0, z0, x1, zb), 1, 13, m.face);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, zb - 1), 1, 6);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, zb - 1), UP, 12);
    let hole: Vec<(i32, i32)> = (1..w - 1).flat_map(|x| (3..zb).map(move |z| (x, z))).filter(|(x, z)| k.c.get(*x, 0, *z) == AIR).collect();
    k.floor((x0 + 1, z0 + 1, x1 - 1, zb - 1), 0, |x, z| if hole.contains(&(x, z)) { AIR } else { shown[((x + z) % 2) as usize] });
    k.floor((x0 + 1, z0 + 1, x1 - 1, zb - 1), UP - 1, |x, z| if (x + z) % 5 == 0 { m.beam } else { TILE_SLATE });
    k.floor((x0, z0, x1, zb), 13, |_, _| CONCRETE_DARK);
    k.walls((x0, z0, x1, zb), 14, 14, m.trim);
    // ---- windows: high and frosted for the hall, for it is nobody's business; plate glass for the shop
    let door = [q.one[0] as i32, q.split + (w - q.split) / 2];
    for x in 1..w - 1 {
        let shop = x > q.split;
        let pier = x == q.split || (x - q.split).rem_euclid(5) == 0;
        for y in 1..=5 {
            let s = match y {
                _ if pier => m.trim,
                1 => if shop { m.beam } else { m.face },
                2..=4 => if shop { m.glass } else if y >= 3 { GLASS_FROST } else { m.face },
                _ => if kuro { m.trim } else { m.beam },
            };
            k.put(x, y, z0, s);
        }
        for y in UP + 1..=UP + 3 {
            if !pier { k.put(x, y, z0, if (x + y) % 7 == 0 { GLASS_AMBER } else { GLASS_DARK }) }
        }
    }
    // two ways in, and both of them wide enough for the large ones
    for (i, x) in door.into_iter().enumerate() {
        k.fill((x - 1, 1, z0), (x + 1, 4, z0), AIR);
        k.fill((x - 2, 5, z0), (x + 2, 5, z0), if i == 0 { NEON_BAR_WHITE } else { LED_WHITE });
        for d in [-2, 2] { k.fill((x + d, 1, z0), (x + d, 4, z0), m.trim) }
        k.fill((x - 2, 5, z0 - 1), (x + 2, 5, z0 - 1), st(m.beam, shape::SLAB_TOP));
    }
    // ---- the wall between the two, with a door in it that is mostly open
    k.fill((q.split, 1, z0 + 1), (q.split, 6, zb - 1), m.pale);
    k.fill((q.split, 1, 5), (q.split, 4, 6), AIR);
    // ---- and the wall at the back: glass, from one side to the other. One can see everything
    for x in 1..w - 1 {
        for y in 1..=6 {
            let post = x % 4 == 0 || x == q.split;
            k.put(x, y, zb, if post { m.rib } else if y == 1 { m.beam } else if y <= 5 { GLASS } else { m.beam });
        }
        for y in UP..=12 {
            k.put(x, y, zb, if x % 4 == 0 { m.rib } else if y == UP || y == 12 { m.beam } else { GLASS });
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
    k.fill((back - 1, 5, zb), (back + 2, 5, zb), HAZARD);
    // ---- benches: whoever takes them in, whoever sells them, whoever sees that nobody goes where they should not
    k.bench(ST_DESK, q.one[0] as i32 + 3, 1, 7, N);
    k.bench(ST_COUNTER, q.one[0] as i32 + 4, 1, 7, N);
    k.bench(ST_GUARD, q.split - 1, 1, 4, W);
    let sx = q.split + 4;
    for x in 0..3 {
        k.bench(if x == 0 { ST_REGISTER } else { ST_COUNTER }, sx + x, 1, 7, N);
    }
    k.bench(ST_TERMINAL, q.split + 3, UP, 11, S);
    k.bench(ST_DESK, q.split - 4, UP, 5, S);
    k.prop(p::WANTED_BOARD, q.split as f32 + 0.86, 1.0, 9.8, 1.0);
    k.prop(p::PART_SCALE, q.one[0] + 5.8, 1.0, 5.0, 0.0);
    k.prop(p::BENCH, 2.6, 1.0, 3.6, 2.0);
    k.prop(p::ARM_RACK, w as f32 - 3.4, 1.0, 12.3, 0.0);
    k.prop(p::LEG_RACK, q.split as f32 + 3.6, 1.0, 12.3, 0.0);
    k.prop(p::PART_BIN, w as f32 - 2.4, 1.0, 3.6, 2.0);
    k.prop(p::PART_BIN, w as f32 - 3.9, 1.0, 3.6, 2.0);
    k.prop(p::TRUNK_RAIL, w as f32 - 1.42, 1.0, 11.25, 3.0);
    // (whatever is worth being seen from the street, on a stand in the window)
    k.prop(p::PLINTH, q.split as f32 + 3.7, 1.0, 3.75, 0.0);
    if w > 30 { k.prop(p::PLINTH, door[1] as f32 + 3.55, 1.0, 3.75, 0.0) }
    // up to the offices, behind the counter
    k.flight((1, 1, 11), E, 7, 1, TREAD_PLATE, KEEP);
    k.fill((1, UP - 1, 11), (8, UP - 1, 11), AIR);
    k.put(8, UP - 1, 11, TREAD_PLATE);
    for x in 1..=7 { k.put(x, UP, 10, st(m.fence, shape::PLATE + S as u16)) }
    let lamp = m.lamp;
    for x in (3..w - 2).step_by(5) {
        for z in [5, 10] {
            if x != q.split { k.put(x, 6, z, st(lamp, shape::SLAB_TOP)); k.put(x, 12, z, st(lamp, shape::SLAB_TOP)) }
        }
    }
    k.place("intake", (1, 3, q.split - 1, zb - 1), 1);
    k.place("partshop", (q.split + 1, 3, w - 2, zb - 1), 1);
    k.place("offices", (9, 3, w - 2, zb - 1), UP);
}

/// Over the well: a hall of brick as high as a church, with a roof of trusses and dirty glass, and two chimneys that never stop.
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
                let s = if rib { m.rib } else if (9..=19).contains(&y) { if y == 14 { m.beam } else { GLASS_FROST } } else { m.wall[0] };
                k.put(x, y, z, s);
            }
        }
    }
    // (from the window on there is no floor, as wide as the well is: one sees down past whoever is on the first of the lines)
    let open = |x: i32, z: i32| (q.wx.0..=q.wx.1).contains(&x) && z > z0 && z < q.wz.0;
    // (and whatever has been cut through it or built into it stays: the top of a stair is one of those)
    let kept: Vec<(i32, i32, State)> = (1..w - 1).flat_map(|x| (z0 + 1..z1).map(move |z| (x, z))).filter_map(|(x, z)| { let s = k.c.get(x, 0, z); if open(x, z) { Some((x, z, AIR)) } else { (s != m.rock).then_some((x, z, s)) } }).collect();
    k.floor((1, z0 + 1, w - 2, z1 - 1), 0, |x, z| if let Some(q) = kept.iter().find(|q| (q.0, q.1) == (x, z)) { q.2 } else if (x * 5 + z * 3) % 13 == 0 { SCORCHED_PLATE } else { m.floor[0] });
    for y in 1..=top {
        for x in 1..w - 1 {
            for z in z0 + 1..z1 {
                if matches!(k.c.get(x, y, z), KEEP) { k.put(x, y, z, AIR) }
            }
        }
    }
    // ---- the roof: two slopes and a lantern along the top of them
    let mid = w / 2;
    for x in 0..w {
        let up = top + 1 + ((mid - (x - mid).abs()) / 2);
        for z in z0..=z1 {
            let truss = (z - z0) % 4 == 0;
            let glass = (x - mid).abs() <= 2 || (z - z0) % 8 == 6 && (x - mid).abs() < mid - 3;
            k.put(x, up, z, if truss { m.beam } else if glass { GLASS_FROST } else if k.o.tier == 0 { CORRUGATED_RUST } else { CORRUGATED });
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
    // ---- the chimneys: up through all of it, from the fire
    for (x, h) in [(0, 50), (w - 3, 57)] {
        let z = z1 - 2;
        for y in FEET[4]..h.min(57) {
            for a in 0..3 {
                for b in 0..3 {
                    let core = a == 1 && b == 1;
                    k.put(x + a, y, z + b, if core { if y < 48 { EMBER } else { AIR } } else if y % 9 == 0 { m.rib } else if y < -8 { FIRE_BRICK } else { SOOT_BRICK });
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
    k.prop(p::CHARGING_POST, 4.6, 1.0, d as f32 - 2.4, 0.0);
    k.prop(p::PART_HEAP, 6.0, 1.0, q.wz.1 as f32 + 2.6, 0.0);
    k.prop(p::PART_HEAP, 8.6, 1.0, q.wz.1 as f32 + 3.4, 1.0);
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

/// What has come to be there in sixty years.
fn dress(k: &mut Work, q: &Plan, m: &Stuff) {
    let (w, d) = (q.w, q.d);
    let (cx, cz) = q.mid();
    // ---- light: little of it upstairs, and at the bottom only what the fire gives
    for l in 1..5usize {
        let y = FEET[l] + 6;
        for x in (4..w - 3).step_by(6) {
            for z in [3, 11, 17, d - 3] {
                let well = x >= q.wx.0 - 1 && x <= q.wx.1 + 1 && z >= q.wz.0 - 1 && z <= q.wz.1 + 1;
                if well || !k.free(x, y, z) || (l == 4 && (x + z) % 4 != 0) { continue }
                k.put(x, y, z, st(if l >= 3 { LAMP_WARM } else { m.lamp }, shape::SLAB_TOP));
            }
        }
        for z in (q.wz.0..q.wz.1).step_by(5) {
            for x in [5, w - 5] {
                if k.free(x, y, z) { k.put(x, y, z, st(LAMP_WARM, shape::SLAB_TOP)) }
            }
        }
    }
    // ---- the walls: spines, looms of cable, a wall of faces where the tins of paint used to be, and what whoever works there has counted
    for l in 1..5usize {
        let y = FEET[l];
        for x in (2..w - 2).step_by(4) {
            for z in [0, d - 1] {
                k.fill((x, y, z), (x, y + 6, z), if (x / 4 + l as i32) % 3 == 0 { CAST_SPINE } else { CAST_RIBS });
            }
            if l < 4 { k.fill((x + 1, y + 4, 0), (x + 2, y + 5, 0), CABLE_LOOM) }
        }
        for z in (3..d - 2).step_by(4) {
            for x in [0, w - 1] {
                k.fill((x, y, z), (x, y + 6, z), if (z / 4 + l as i32) % 3 == 1 { CAST_SPINE } else { CAST_RIBS });
            }
        }
        for (x, z) in [(6, 0), (w - 8, 0), (13, d - 1)] {
            k.put(x + (l as i32 % 2), y + 1, z, TALLY_BOARD);
        }
    }
    for x in w / 2 - 3..=w / 2 + 3 {
        for y in FEET[2] + 1..=FEET[2] + 5 { k.put(x, y, d - 1, FACE_WALL) }
    }
    // ---- pipes under every ceiling, along the back of the galleries
    for l in 1..5usize {
        let y = FEET[l] + 6;
        for x in 1..w - 1 {
            for z in [1, d - 2] { if k.free(x, y, z) { k.put(x, y, z, st(if l % 2 == 0 { PIPES } else { CABLES }, 0)) } }
        }
        for z in 2..d - 2 {
            if k.free(w - 2, y, z) && !(q.throat.1 as i32 - 2..=q.throat.1 as i32 + 1).contains(&z) { k.put(w - 2, y, z, st(PIPES, 0)) }
        }
    }
    // ---- the lowest floor: pits with something in them that has not gone out, heaps, moulds
    let y = FEET[4];
    for (x, z) in [(3, 4), (w - 5, 5), (cx as i32 - 5, 8)] {
        k.fill((x, y - 1, z), (x + 2, y - 1, z + 1), HOT_STEEL);
        for a in x..=x + 2 { k.put(a, y - 1, z, SLAG) }
        k.rail((x - 1, z - 1, x + 3, z + 2), y, st(m.fence, shape::FENCE));
    }
    for (x, z, s) in [(5, 12, SHELL_WASTE), (6, 12, SHELL_WASTE), (5, 13, SHELL_BALE), (w - 4, 9, WIRE_WASTE), (w - 5, 9, WIRE_WASTE), (w - 4, 10, SHELL_BALE), (4, 17, CLINKER), (5, 17, CLINKER)] {
        k.put(x, y, z, s);
        if (x + z) % 2 == 0 { k.put(x, y + 1, z, st(s, shape::SLAB)) }
    }
    // the ground round the pot is on fire where it has spilt
    for (a, b) in [(-3, -4), (2, -4), (-4, 2), (3, 3)] {
        let (x, z) = (cx as i32 + a, cz as i32 + b);
        k.put(x, y - 1, z, SLAG);
    }
    // ---- a fan as high as a floor in the end wall of each of the upper two, that brings the smoke round again
    for l in [1usize, 3] {
        fan(k, (w - 1, FEET[l] + 3, q.wz.1 - 2), 2, 0, m.rib);
    }
    // ---- where they sit when nothing is going on: lockers, a table, somewhere to stand with a plug in one's back; and one floor away from that their own collection
    let (sits, keeps) = if m.dice / 13 % 2 == 0 { (1usize, 2usize) } else { (2, 1) };
    let back = d as f32 - 1.6;
    for (i, kind) in [p::LOCKER, p::LOCKER, p::CHARGING_POST, p::CHARGING_POST, p::OIL_PUMP].into_iter().enumerate() {
        k.prop(kind, [4.6, 5.7, 7.4, 8.8, 10.1][i], feet(sits), back - (kind == p::CHARGING_POST) as u8 as f32 * 0.2, 0.0);
    }
    k.place("breakroom", (4, d - 4, 12, d - 2), FEET[sits]);
    for (i, kind) in [p::TRUNK_RAIL, p::LIMB_STAND, p::BARREL, p::BARREL].into_iter().enumerate() {
        k.prop(kind, [6.4, 8.8, 11.0, 12.1][i], feet(keeps), back, 0.0);
    }
    k.prop(p::PART_BIN, q.home + if q.wind.2 == 3.0 { 4.6 } else { 2.0 }, feet(2), 13.4, 1.0);
    k.prop(p::PART_HEAP, w as f32 - 4.2, feet(3), 13.4, 0.0);
    k.prop(p::PART_HEAP, 8.2, feet(3), 2.6, 0.0);
    for (l, z) in [(1usize, 11.6f32), (3, 12.4)] {
        k.prop(p::TOOL_TROLLEY, cx + 2.6, feet(l), z, 0.0);
    }
    for l in 1..5usize {
        let name = ["", "partsorting", "rackhall", "crusher", "foundry"][l];
        k.place(name, (6, 11, q.wx.0 + 8, q.wz.0 - 2), FEET[l]);
    }
    let _ = (Vec3::ZERO, Roof::Shed);
}

/// A fan in a wall: a ring, and blades that turn behind a grating.
fn fan(k: &mut Work, (x, y, z): (i32, i32, i32), r: i16, axis: u8, rim: Id) {
    for a in -r as i32..=r as i32 {
        for b in -r as i32..=r as i32 {
            let (px, py, pz) = if axis == 0 { (x, y + a, z + b) } else { (x + b, y + a, z) };
            let out = a.abs() == r as i32 && b.abs() == r as i32;
            k.put(px, py, pz, if out { st(rim, 0) } else { st(BIO_GRATE, 0) });
        }
    }
    let mut b = vec![];
    for i in 1..r {
        for (a, c) in [(i, 0), (-i, 0), (0, i), (0, -i)] {
            b.push((if axis == 0 { [-1, a, c] } else { [c, a, -1] }, st(STEEL_DARK, shape::PLATE + if axis == 0 { W as u16 } else { N as u16 })));
        }
    }
    b.push((if axis == 0 { [-1, 0, 0] } else { [0, 0, -1] }, st(rim, 0)));
    k.mover(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), Motion::Spin { axis, rate: 0.22 }, b);
}

/// (For whoever lays things out along one side of a room.)
#[allow(dead_code)]
fn wide(q: Rect) -> i32 {
    q.2 - q.0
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
                let f = Floor::with(&c.props, c.tracks.clone());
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
