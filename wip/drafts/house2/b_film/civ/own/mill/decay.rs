//! What has become of the house. It is drawn as it was meant to be, in whole walls and whole floors, and this goes over it when all the rest stands: soot from the floor up and from the ceiling down, rust
//! under every rivet, scratches at the height of hands and most of them where somebody waits, tiles that have come off, the way along which they are dragged from the gate to the desk worn into the slabs;
//! and behind the plaster what has grown there since, which one sees by now. On every floor it is worse than on the one above.
//!
//! A wall is made of squares that belong together (`Wall`, `Upper`, `Floor`): the drawing uses the plain one, and here it is exchanged for whichever belongs in its place. Nothing here changes a shape, so
//! nobody has more or less room for it; and nothing but the seed of the house decides, so that it looks the same whenever one comes back.

use super::course::{busy, layout, Layout};
use super::numbers::*;
use super::{grow, within};
use crate::civ::canvas::*;
use crate::civ::own::kit::Work;
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use bloom_mill::station::dock;
use glam::{IVec3, Vec3};

/// A wall as high as a hose reaches.
struct Wall {
    plain: Id,
    foot: Id,
    /// at the height of hands
    hands: Id,
    /// something has run down it; some of it has come off
    run: Id,
    gone: Id,
    /// the topmost, under the soot
    top: Id,
    /// what somebody has painted on it
    marks: &'static [Id],
}
/// What is over it.
struct Upper {
    plain: Id,
    top: Id,
    run: Id,
    peel: Id,
    /// half a chest, as one sees it: the left half and the right one; a backbone; pipes
    ribs: [Id; 2],
    spine: Id,
    tubes: Id,
}
/// A floor: plain, trodden crosswise (along x), trodden along z, stained.
type Floor = [Id; 4];

const WALLS: [Wall; 5] = [
    Wall { plain: TEETH, foot: TEETH_FOOT, hands: TEETH_HANDS, run: TEETH_RUN, gone: TEETH_GONE, top: TEETH_TOP, marks: &[] },
    Wall { plain: BILE, foot: BILE_FOOT, hands: BILE_HANDS, run: BILE_RUN, gone: BILE_GONE, top: BILE_TOP, marks: &[] },
    Wall { plain: DRAWERS, foot: DRAWERS_FOOT, hands: DRAWERS, run: DRAWERS, gone: DRAWERS_OPEN, top: DRAWERS_TOP, marks: &[] },
    Wall { plain: IRON_WEEP, foot: IRON_FOOT, hands: IRON_HANDS, run: IRON_WEEP, gone: IRON_PATCH, top: IRON_WEEP, marks: &[IRON_NUMBER, IRON_NUMBER2, IRON_NUMBER3] },
    Wall { plain: JET, foot: JET_FOOT, hands: JET_HANDS, run: JET_RUN, gone: JET_GONE, top: JET, marks: &[] },
];
const UPPERS: [Upper; 2] = [
    Upper { plain: UMBER, top: UMBER_TOP, run: UMBER_RUN, peel: UMBER_PEEL, ribs: [UMBER_RIBS_L, UMBER_RIBS_R], spine: UMBER_SPINE, tubes: UMBER_TUBES },
    Upper { plain: HIDE_BLACK, top: HIDE_TOP, run: HIDE_BLACK, peel: HIDE_BLACK, ribs: [HIDE_RIBS_L, HIDE_RIBS_R], spine: HIDE_SPINE, tubes: HIDE_TUBES },
];
const FLOORS: [Floor; 4] = [[LUGS, LUGS_X, LUGS_Z, LUGS_POOL], [SLABS, SLABS_X, SLABS_Z, SLABS_POOL], [SLABS_DEEP, SLABS_DEEP_X, SLABS_DEEP_Z, SLABS_DEEP_POOL], [SLABS_BLACK, SLABS_BLACK_X, SLABS_BLACK_Z, SLABS_BLACK_POOL]];

/// How bad it is on a floor: 0 nothing yet, 1 at the bottom.
fn worse(h: &House, i: usize) -> f32 {
    0.30 + 0.70 * (i as f32 - 1.0) / (h.decks.len() as f32 - 2.0)
}
/// The same shape, of something else.
fn becomes(k: &mut Work, x: i32, y: i32, z: i32, to: Id) {
    let s = k.c.get(x, y, z);
    k.put(x, y, z, st(to, meta(s)));
}
/// Which way a wall looks that somebody can see: the side on which there is room to stand before it.
fn looks(k: &Work, x: i32, y: i32, z: i32) -> Option<usize> {
    (0..4).find(|d| { let s = k.c.get(x + DIR[*d].0, y, z + DIR[*d].1); if s == KEEP { y > 0 } else { !full_opaque(s) } })
}

/// All of it.
pub(super) fn age(k: &mut Work, h: &House, seed: u32) {
    let l = layout(h.number());
    let busy = busy(h.number());
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        let bad = worse(h, i);
        grown(k, h, seed, *f, bad, busy);
        walls(k, h, l, seed, *f, bad);
        trodden(k, h, l, seed, *f, bad);
    }
    bottom(k, h, l, seed);
    // (and what stands in the street has had the weather besides)
    walls(k, h, l, seed, 0, 0.55);
    trodden(k, h, l, seed, 0, 0.45);
}

// ---------------------------------------------------------------- walls

fn walls(k: &mut Work, h: &House, l: &Layout, seed: u32, f: i32, bad: f32) {
    // where somebody is made to wait, and holds on to what there is: before every gate, beside every dock, and where they come off a stair
    let mut waits: Vec<Vec3> = l.machines.iter().filter(|m| m.floor as i32 == f && !m.make.is_empty()).flat_map(|m| [m.spot(dock::GATE), m.spot([-2.6, 0.0, -1.0]), m.desk()]).collect();
    for i in 0..2 { waits.extend(super::landings(h, i).into_iter().filter(|d| d.0 == f).map(|(_, x, z)| Vec3::new(x as f32 + 0.5, 0.0, z[0] as f32 + 0.5))); }
    for y in f + 1..=f + 6 { for z in 0..h.d { for x in 0..h.w {
        let s = k.c.get(x, y, z);
        if s == KEEP || s == AIR { continue; }
        let up = y - f;
        let n = |q: i64| hash01(seed as u64 ^ 0xDECA, &[x as i64, y as i64, z as i64, q]);
        // (what goes on from one square to the next is said by the wall, not by the square)
        let along = (x + z) as f32;
        let patch = fbm2(seed ^ 0x51, along * 0.23 + f as f32, y as f32 * 0.31, 3);
        if let Some(w) = WALLS.iter().find(|w| w.plain == id(s)) {
            if looks(k, x, y, z).is_none() { continue; }
            let near = waits.iter().map(|p| (p.x - x as f32 - 0.5).hypot(p.z - z as f32 - 0.5)).fold(99.0f32, f32::min);
            let to = match up {
                1 => if n(1) < 0.72 + 0.28 * bad { w.foot } else { w.run },
                _ if patch > 0.34 - 0.16 * bad && n(2) < 0.75 => w.gone,
                2 => if near < 2.6 && n(3) < 0.80 || n(3) < 0.10 * bad { w.hands } else if n(4) < 0.22 + 0.25 * bad { w.run } else { w.plain },
                _ if !w.marks.is_empty() && n(5) < 0.12 => w.marks[(n(6) * w.marks.len() as f32) as usize % w.marks.len()],
                6 => w.top,
                _ => if n(4) < 0.20 + 0.40 * bad { w.run } else { w.plain },
            };
            becomes(k, x, y, z, to);
        } else if let Some(w) = UPPERS.iter().find(|w| w.plain == id(s)) {
            let to = if up == 6 { w.top } else if patch > 0.24 - 0.14 * bad { w.peel } else if n(4) < 0.18 + 0.35 * bad { w.run } else { w.plain };
            becomes(k, x, y, z, to);
        }
    } } }
}
/// What has grown behind it: chests two metres wide that stand out under the plaster, backbones, bundles of pipe. Higher up here and there one; at the bottom there is hardly a wall without.
fn grown(k: &mut Work, h: &House, seed: u32, f: i32, bad: f32, busy: &rustc_hash::FxHashSet<IVec3>) {
    // along every wall somebody can see: the outer ones, and those between the bays from both sides
    let of = |k: &Work, x: i32, y: i32, z: i32| { let s = k.c.get(x, y, z); if s == KEEP { None } else { UPPERS.iter().find(|w| w.plain == id(s)) } };
    let lower = |k: &Work, x: i32, y: i32, z: i32| { let s = k.c.get(x, y, z); s != KEEP && meta(s) == 0 && WALLS.iter().any(|w| w.plain == id(s) && id(s) != DRAWERS) };
    // (how far down it reaches: over the tiles upstairs, through them farther down)
    let from = if bad > 0.95 { 1 } else if bad > 0.6 { 2 } else { 4 };
    for z in 0..h.d { for x in 0..h.w {
        let Some(w) = of(k, x, f + 5, z) else { continue };
        let Some(side) = looks(k, x, f + 5, z) else { continue };
        // (nobody sees what is right behind a machine)
        let (a, b) = (x + DIR[side].0, z + DIR[side].1);
        if busy.contains(&IVec3::new(a, f + 4, b)) && busy.contains(&IVec3::new(a, f + 2, b)) { continue; }
        let n = |q: i64| hash01(seed as u64 ^ 0x6120, &[x as i64, f as i64, z as i64, q]);
        // which way the next square lies, to the right hand of whoever looks at it
        let (rx, rz) = DIR[(side + 3) % 4];
        let whole = |k: &Work, x: i32, z: i32| meta(k.c.get(x, f + 5, z)) == 0;
        let every = 0.05 + 0.17 * bad;
        let up = |k: &mut Work, x: i32, z: i32, to: Id| for y in f + from..=f + 5 { if of(k, x, y, z).is_some() || lower(k, x, y, z) { becomes(k, x, y, z, to); } };
        let thing = n(1);
        if thing < every * 0.45 && whole(k, x, z) && of(k, x + rx, f + 5, z + rz).is_some() && whole(k, x + rx, z + rz) && looks(k, x + rx, f + 5, z + rz) == Some(side) {
            up(k, x, z, w.ribs[0]);
            up(k, x + rx, z + rz, w.ribs[1]);
        } else if thing < every * 0.72 { up(k, x, z, w.spine); } else if thing < every { up(k, x, z, w.tubes); }
    } }
}

// ---------------------------------------------------------------- floors

/// Where they are dragged: from the gate to the dock, from there to the desk; along the gallery under the rail, off which it drips; and to the stairs.
fn trodden(k: &mut Work, h: &House, l: &Layout, seed: u32, f: i32, bad: f32) {
    let n = |x: i32, z: i32, q: i64| hash01(seed as u64 ^ 0xF100, &[x as i64, f as i64, z as i64, q]);
    let kind = |k: &Work, x: i32, z: i32| { let s = k.c.get(x, f, z); if s == KEEP || meta(s) != 0 { None } else { FLOORS.iter().find(|v| v[0] == id(s)) } };
    let mut way = |k: &mut Work, a: Vec3, b: Vec3| {
        let m = (a.distance(b) / 0.5).ceil().max(1.0) as i32;
        let long_x = (b.x - a.x).abs() > (b.z - a.z).abs();
        for i in 0..=m { let p = a.lerp(b, i as f32 / m as f32); let (x, z) = (p.x.floor() as i32, p.z.floor() as i32); if let Some(v) = kind(k, x, z) { k.put(x, f, z, if long_x { v[1] } else { v[2] }); } }
    };
    for m in l.machines.iter().filter(|m| m.floor as i32 == f && !m.make.is_empty()) {
        let (gate, under) = (m.spot([dock::GATE[0], 0.0, dock::GATE[2]]), m.spot([dock::DOCK[0], 0.0, dock::DOCK[2]]));
        let front = m.spot([dock::GATE[0], 0.0, -4.6]);
        way(k, front, gate);
        way(k, gate, under);
        way(k, under, m.desk());
    }
    // ---- what has run out of them
    for m in l.machines.iter().filter(|m| m.floor as i32 == f && !m.make.is_empty()) { for (a, b) in [(0.0f32, -0.7f32), (0.9, -1.4), (-0.8, -1.6), (0.2, -2.2)] {
        let p = m.spot([a, 0.0, b]);
        let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
        if n(x, z, 2) < 0.35 + 0.45 * bad { if let Some(v) = kind(k, x, z).or_else(|| FLOORS.iter().find(|v| { let s = k.c.get(x, f, z); s != KEEP && meta(s) == 0 && v.contains(&id(s)) })) { k.put(x, f, z, v[3]); } }
    } }
    // ---- the gallery: round and round it goes, and it drips
    let r = (h.sh.0 - 4, h.sh.1 - 4, h.sh.2 + 4, h.sh.3 + 4);
    for z in 1..h.d - 1 { for x in 1..h.w - 1 {
        if !within(r, x, z) || within(grow(h.sh, 0), x, z) { continue; }
        let Some(v) = kind(k, x, z) else { continue };
        let along_x = z < h.sh.1 || z > h.sh.3;
        let worn = fbm2(seed ^ 0x77, if along_x { x as f32 * 0.16 } else { x as f32 * 0.7 } + f as f32, if along_x { z as f32 * 0.7 } else { z as f32 * 0.16 }, 2);
        if n(x, z, 3) < 0.05 + 0.10 * bad { k.put(x, f, z, v[3]); } else if worn > 0.02 { k.put(x, f, z, if along_x { v[1] } else { v[2] }); }
    } }
}

// ---------------------------------------------------------------- the foundry

/// Down there everything is black that does not glow. Brick that has run, the more the nearer it is to the fire; slag underfoot, and round the furnace it has not gone out.
fn bottom(k: &mut Work, h: &House, l: &Layout, seed: u32) {
    let low = *h.decks.last().unwrap();
    let fires: Vec<Vec3> = ["furnace", "cast", "forge"].iter().filter_map(|m| l.machine(m)).map(|m| m.spot([0.0, 0.0, -1.0])).collect();
    let near = |x: i32, z: i32| fires.iter().map(|p| (p.x - x as f32 - 0.5).hypot(p.z - z as f32 - 0.5)).fold(99.0f32, f32::min);
    for y in h.hall - 1..low { for z in 0..h.d { for x in 0..h.w {
        let s = k.c.get(x, y, z);
        if s == KEEP { continue; }
        let n = hash01(seed as u64 ^ 0xB077, &[x as i64, y as i64, z as i64]);
        match id(s) {
            BURNT if near(x, z) < 9.0 && n < 0.55 || fbm2(seed ^ 9, (x + z) as f32 * 0.27, y as f32 * 0.12, 2) > 0.16 => becomes(k, x, y, z, BURNT_RUN),
            SLAG if meta(s) == 0 && near(x, z) < 4.6 && n < 0.5 => k.put(x, y, z, SLAG_HOT),
            IRON_WEEP if n < 0.10 => becomes(k, x, y, z, IRON_PATCH),
            IRON_WEEP if y > h.hall && n > 0.95 => becomes(k, x, y, z, [IRON_NUMBER, IRON_NUMBER2, IRON_NUMBER3][(n * 971.0) as usize % 3]),
            _ => {}
        }
    } } }
}

/// What a column is made of at some height: iron holds it together at the top of the shaft; farther down it is what it has always been, and at the bottom it is wet.
pub(super) fn column(h: &House, y: i32) -> Id {
    let deep = -y as f32 / -h.hall as f32;
    match (h.kuro, deep) {
        (false, d) if d < 0.26 => BACKBONE,
        (false, d) if d < 0.62 => BACKBONE_OLD,
        (false, _) => BACKBONE_WET,
        (true, d) if d < 0.50 => BACKBONE_BLACK,
        _ => BACKBONE_BLACK_WET,
    }
}
