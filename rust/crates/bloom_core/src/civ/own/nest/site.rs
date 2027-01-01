//! Where a nest is, and how it lies there. They look for somewhere near enough to a town to carry somebody home on foot in one night, and just far enough that nobody who lives there sees it from their window: behind a
//! hill, or a wood ([`look_for`]). The ground has to be dry, for all of it lies under the ground, and level enough for a wall round it.

use super::*;
use crate::civ::canvas::Stand;
use crate::civ::grow::Field;
use crate::civ::history::Settlement;
use crate::civ::land::Land;
use crate::civ::plan::{self, Order};
use crate::civ::style::HUSK;
use crate::civ::town::{self, Planner, Town, GREEN, WILD};
use crate::noise::fbm2;
use crate::rng::Rng;
use crate::world::map::{Map, SEA};

/// How far from its middle the ground is theirs.
pub const AROUND: f32 = 66.0;
/// How far beyond the last houses of a town.
pub const OFF: (f32, f32) = (110.0, 420.0);

pub fn order(s: &Settlement) -> Order {
    Order { arch: NEST, culture: HUSK, tier: 2, seed: s.seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
}

/// The ground of one, with the house on it. Its gate looks to where the land lies most level.
pub fn plan_nest(map: &Map, s: &Settlement) -> Town {
    let n = (AROUND as i32 + 36) * 2 + 1;
    let cells = (n * n) as usize;
    let t = Town {
        place: s.id, culture: s.culture, wealth: s.wealth, kind: s.kind, x0: s.x - n / 2, z0: s.z - n / 2, n, tile: Field::all(WILD, cells), h2: Field::all(0, cells),
        hold: Field::all(0, cells), wet: Field::all(false, cells), lots: Default::default(), streets: Default::default(), kit: Default::default(), trees: Default::default(),
        radius: town::radius(s, map.set.plans), seed: s.seed, wards: Default::default(), chart: Field::all(0, 0), ways: Default::default(), runs: Default::default(),
    };
    let mut p = Planner { map, s, t, r: Rng::new(s.seed), good: (1.0, 0.0), squares: vec![], lanes: vec![], later: false, marked: false };
    p.survey();
    let o = order(s);
    let (w, d) = plan::footprint(&o);
    let y = (p.i(s.x, s.z).map_or(160, |i| p.t.h2.at(i)) as i32).div_euclid(2);
    // (what one would have to climb or go down, a few steps from the gate)
    let climb = |rot: u8| {
        let (dx, dz) = DIR[rot as usize];
        (1..5).map(|k| { let far = d as f32 * 0.5 + k as f32 * 7.0; (map.ground(s.x as f32 + dx as f32 * far, s.z as f32 + dz as f32 * far).0 - y as f32).abs() }).sum::<f32>()
    };
    let rot = (0..4u8).min_by(|a, b| climb(*a).total_cmp(&climb(*b))).unwrap_or(0);
    let (sw, sd) = if rot & 1 == 1 { (d, w) } else { (w, d) };
    let stand = Stand { x: s.x - sw / 2, y, z: s.z - sd / 2, rot, w, d };
    p.claim(&o, stand);
    let (a, b) = (stand.point(GATE.0, -1.0), stand.point(GATE.0, -24.0));
    p.street(a, b, 2.0, 0.0);
    // what grows round about it is not what grew there
    for k in 0..(n * n) as usize {
        let (x, z) = (p.t.x0 + k as i32 % n, p.t.z0 + k as i32 / n);
        let far = p.dist(x as f32, z as f32) + fbm2(9, x as f32 * 0.06, z as f32 * 0.06, 2) * 14.0;
        if p.t.tile.at(k) == WILD && far < AROUND && !p.t.wet.at(k) { p.t.tile.set(k, GREEN); }
    }
    p.settle_edges();
    p.t.streets = p.lanes.into();
    p.t
}

/// From the house's own room into the world, for the nest on such a lot.
pub fn in_the_world(s: &Stand) -> glam::Affine3A {
    let (x, z) = s.point(0.0, 0.0);
    glam::Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(-(s.rot as f32) * std::f32::consts::FRAC_PI_2), Vec3::new(x, s.y as f32, z))
}

/// Does anything of the land stand between two places in the air?
fn hides(map: &Map, a: Vec3, b: Vec3) -> bool {
    let n = ((a.x - b.x).hypot(a.z - b.z) / 12.0) as i32;
    (1..n).any(|i| { let q = a.lerp(b, i as f32 / n as f32); map.ground(q.x, q.z).0 > q.y })
}
/// How much of one is hidden from a town: 0 it stands there for all to see .. 1 nobody knows of it.
pub fn hidden(land: &Land, x: i32, z: i32, town: u16) -> f32 {
    let (map, t) = (&land.map, &land.towns[town as usize]);
    let (cx, cz) = (t.x0 as f32 + t.n as f32 * 0.5, t.z0 as f32 + t.n as f32 * 0.5);
    let to = Vec3::new(x as f32, map.ground(x as f32, z as f32).0 + 11.0, z as f32);
    let eyes = (0..12).map(|i| { let a = i as f32 / 12.0 * std::f32::consts::TAU; let (ex, ez) = (cx + a.sin() * t.radius * 0.8, cz + a.cos() * t.radius * 0.8); Vec3::new(ex, map.ground(ex, ez).0 + 2.4, ez) });
    eyes.map(|e| hides(map, e, to) as i32 as f32).sum::<f32>() / 12.0
}

/// Somewhere near a town for one; nothing, if there is nowhere. `off`: how far beyond the last houses, `not`: a place that somebody stands at who is not to see it come up, and how far that has to be away.
pub fn look_for(land: &Land, town: u16, off: (f32, f32), not: Option<(f32, f32, f32)>, r: &mut Rng) -> Option<(i32, i32)> {
    let map = &land.map;
    let t = &land.towns[town as usize];
    let (cx, cz) = (t.x0 as f32 + t.n as f32 * 0.5, t.z0 as f32 + t.n as f32 * 0.5);
    let mut best: Option<(f32, (i32, i32))> = None;
    // (not at the very edge of the world; a small one has less of an edge)
    let wide = map.metres() as i32;
    let rim = (wide / 40).clamp(100, 400);
    for _ in 0..260 {
        let (a, far) = (r.f32() * std::f32::consts::TAU, t.radius + AROUND + r.range(off.0, off.1));
        let (x, z) = ((cx + a.sin() * far) as i32, (cz + a.cos() * far) as i32);
        if !(rim..wide - rim).contains(&x) || !(rim..wide - rim).contains(&z) { continue }
        if not.is_some_and(|q| (q.0 - x as f32).hypot(q.1 - z as f32) < q.2) { continue }
        if land.history.places.iter().any(|p| (p.x as f32 - x as f32).hypot(p.z as f32 - z as f32) < land.towns[p.id as usize].radius + AROUND + 40.0) { continue }
        // ---- the ground: dry, high enough over the sea for all that is under it, and as level as may be
        let (mut lo, mut hi, mut wet) = (f32::MAX, f32::MIN, false);
        for b in -4..=4 { for a in -4..=4 {
            let (h, w) = map.ground((x + a * 16) as f32, (z + b * 16) as f32);
            wet |= w > 0.0 && h < w;
            (lo, hi) = (lo.min(h), hi.max(h));
        } }
        if wet || lo < SEA + 3.0 || hi - lo > 26.0 { continue }
        if (-3..=3).any(|b| (-3..=3).any(|a| land.roads.by(map, x + a * 22, z + b * 22).is_some_and(|d| d < 14.0) || map.sight_at(x + a * 22, z + b * 22, 12).is_some())) { continue }
        let wood = map.biome_at(x as f32, z as f32).trees();
        let worth = hidden(land, x, z, town) * 2.0 + wood * 0.4 - (hi - lo) * 0.045 - far / 1400.0 + r.f32() * 0.15;
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, (x, z))); }
    }
    best.map(|b| b.1)
}
