//! What goes over the streets on legs, and under them in a cut.
//!
//! An iron railway on columns, a beam of concrete for a train that hangs on both sides of it, arches with a road or a river on top, a bridge with its
//! cables, a roof from one row of houses to the other: each of them is a line in the plan of the town (`town::Run`), so wide and so high, and becomes here
//! what somebody can walk under, and on. So do the towers in the wall of a town, and the place where a street goes through that wall.

use super::ground::{fill, rail};
use super::style::*;
use super::town::*;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::chunk::{Column, CS, HEIGHT};
use crate::world::far::Mass;

/// What is near one column of a town.
pub(super) struct Patch<'t> {
    pub t: &'t Town,
    /// each with its place in `Town::runs`
    pub runs: Vec<(usize, &'t Run)>,
    /// is there a basin or a pond?
    pub ponds: bool,
}
impl<'t> Patch<'t> {
    pub fn of(t: &'t Town, cx: i32, cz: i32) -> Patch<'t> {
        let (x0, z0, x1, z1) = ((cx * CS) as f32, (cz * CS) as f32, ((cx + 1) * CS) as f32, ((cz + 1) * CS) as f32);
        let runs = t.runs.iter().enumerate().filter(|(_, r)| {
            let w = r.half + match r.sort { run::STOP => 16.0, run::ARCHES => 36.0, run::SPAN | run::AQUEDUCT => 5.0, _ => 3.0 };
            r.a[0].min(r.b[0]) - w < x1 && r.a[0].max(r.b[0]) + w > x0 && r.a[1].min(r.b[1]) - w < z1 && r.a[1].max(r.b[1]) + w > z0
        }).collect();
        let ponds = (0..=8).any(|a| (0..=8).any(|b| t.tile_at(cx * CS + a * 4 - 1, cz * CS + b * 4 - 1) == POND));
        Patch { t, runs, ponds }
    }
    /// Is this where something has to get through that goes over the street, or where somebody waits for it? Whoever looks after the line cuts back what grows there.
    pub fn cleared(&self, x: i32, y: i32, z: i32) -> bool {
        let p = (x as f32 + 0.5, z as f32 + 0.5);
        self.runs.iter().any(|(_, r)| {
            let wide = match r.sort { run::IRON | run::BEAM | run::ARCHES => r.half + 0.8, run::STOP => r.half + 4.2, _ => return false };
            let (u, _, d) = off(p, r);
            let deck = r.y[0] + (r.y[1] - r.y[0]) * (u / (r.b[0] - r.a[0]).hypot(r.b[1] - r.a[1]).max(0.01)).clamp(0.0, 1.0);
            d <= wide && (deck - 3.0..deck + 7.5).contains(&(y as f32))
        })
    }
    /// The cut a place lies in, if it lies in one: how far it is from the middle of that.
    pub fn cut(&self, x: i32, z: i32) -> Option<(f32, &'t Run)> {
        let p = (x as f32 + 0.5, z as f32 + 0.5);
        self.runs.iter().filter(|(_, r)| r.sort <= run::MOAT).map(|(_, r)| (off(p, r).2, *r)).filter(|(d, r)| *d <= r.half + 0.8).min_by(|a, b| a.0.total_cmp(&b.0))
    }
}
/// Where a place is beside a line: so far along it, so far to one side, and how far from the nearest of it.
fn off(p: (f32, f32), r: &Run) -> (f32, f32, f32) {
    let (dx, dz) = (r.b[0] - r.a[0], r.b[1] - r.a[1]);
    let len = dx.hypot(dz).max(0.01);
    let (ux, uz) = (dx / len, dz / len);
    let (px, pz) = (p.0 - r.a[0], p.1 - r.a[1]);
    let (u, v) = (px * ux + pz * uz, px * uz - pz * ux);
    let q = u.clamp(0.0, len);
    (u, v, (px - ux * q).hypot(pz - uz * q))
}
/// Every metre of a column beside a line, from so far before its beginning to so far beyond its end.
fn beside(col: &mut Column, r: &Run, before: f32, after: f32, wide: f32, mut f: impl FnMut(&mut Column, i32, i32, At)) {
    let (ox, oz) = (col.cx * CS, col.cz * CS);
    let (dx, dz) = (r.b[0] - r.a[0], r.b[1] - r.a[1]);
    let len = dx.hypot(dz).max(0.01);
    let (ux, uz) = (dx / len, dz / len);
    let ends = [(r.a[0] - ux * before, r.a[1] - uz * before), (r.b[0] + ux * after, r.b[1] + uz * after)];
    let span = |a: f32, b: f32, o: i32| ((a.min(b) - wide - 1.0).floor() as i32 - o).max(0)..((a.max(b) + wide + 2.0).ceil() as i32 - o).min(CS);
    for z in span(ends[0].1, ends[1].1, oz) {
        for x in span(ends[0].0, ends[1].0, ox) {
            let (wx, wz) = (ox + x, oz + z);
            let (u, v, d) = off((wx as f32 + 0.5, wz as f32 + 0.5), r);
            if u < -before || u > len + after || v.abs() > wide { continue }
            let y = r.y[0] + (r.y[1] - r.y[0]) * (u / len).clamp(0.0, 1.0);
            f(col, x, z, At { wx, wz, u, v, d, len, y, way: (ux, uz) });
        }
    }
}
#[derive(Clone, Copy)]
struct At {
    wx: i32,
    wz: i32,
    u: f32,
    v: f32,
    d: f32,
    len: f32,
    y: f32,
    way: (f32, f32),
}
impl At {
    /// Does the line go as walls do? Then one way is along it: 1 and 3 across the map, 0 and 2 up and down it.
    fn upright(&self) -> bool {
        self.way.0.abs() < 0.05 || self.way.1.abs() < 0.05
    }
    fn xway(&self) -> bool {
        self.way.0.abs() > self.way.1.abs()
    }
    fn beam(&self) -> u16 {
        if self.xway() { shape::BEAM_X } else { shape::BEAM_Z }
    }
    /// The direction in which one goes up if one goes on along it.
    fn on(&self) -> u16 {
        (if self.xway() { if self.way.0 > 0.0 { E } else { W } } else if self.way.1 > 0.0 { S } else { N }) as u16
    }
    /// A counted step, the same from one stretch to the next.
    fn step(&self) -> i32 {
        if self.xway() { self.wx } else { self.wz }
    }
}
/// From so high down to whatever is there already.
fn leg(col: &mut Column, x: i32, z: i32, from: i32, s: State) -> i32 {
    let mut q = from.min(HEIGHT - 2);
    while q > from - 90 && q > 1 && !full_opaque(col.get(x, q, z)) {
        col.set(x, q, z, s);
        q -= 1;
    }
    q
}
/// Only where there is nothing yet.
fn hang(col: &mut Column, x: i32, y: i32, z: i32, s: State) {
    if col.get(x, y, z) == AIR { col.set(x, y, z, s); }
}

/// What a people builds in stone where it has to hold: the stone, what goes along the edges of it, and what lies on top.
pub(super) fn masonry(c: u8) -> (State, State, State) {
    match c {
        CROWN => (LIMESTONE_BRICK, STONE_TRIM, ROOF_SLATE),
        METRO => (GRANITE, CONCRETE_WHITE, ROOF_PATINA),
        KURO => (CONCRETE_DARK, CONCRETE, ROOF_ZINC),
        GRAU => (STONE_BRICK, GOTHIC_TRIM, ROOF_SLATE),
        YUKI => (FIELD_STONE, PLASTER_WHITE, ROOF_BLACK),
        DEEP => (DEEP_COBBLE, RUST_PLATE, CORRUGATED_RUST),
        SALT => (COBBLE, GREY_WOOD, ROOF_WOOD),
        OSSU => (SANDSTONE_BRICK, SANDSTONE_GLYPH, GLAZED_LAPIS),
        HUSK => (BIO_PLATE, BIO_RIB, BIO_HIDE),
        _ => (FIELD_STONE, STONE_BRICK, ROOF_RED),
    }
}

/// All of it that is in this column.
pub(super) fn stamp(p: &Patch, col: &mut Column) {
    let c = p.t.culture;
    for (k, r) in &p.runs {
        match r.sort {
            run::IRON => iron(p, *k, r, col),
            run::BEAM => beam(p, *k, r, col),
            run::ARCHES => {
                arches(c, r, col, false, false);
                let lone = |k: Option<usize>| k.and_then(|k| p.t.runs.iter().nth(k)).is_none_or(|n| n.sort != run::ARCHES);
                if lone(k.checked_sub(1)) { ramp(c, &Run { a: r.b, b: r.a, y: [r.y[1], r.y[0]], ..**r }, col); }
                if lone(Some(k + 1)) { ramp(c, r, col); }
            }
            run::AQUEDUCT => arches(c, r, col, true, p.t.runs.iter().nth(k + 1).is_none_or(|n| n.sort != run::AQUEDUCT)),
            run::ROOF => {}
            run::TOWER => tower(p.t, r, col),
            run::FOUNT => fount(c, r, col),
            run::STOP => stop(c, r, col, p.t.runs.iter().any(|q| q.sort == run::BEAM)),
            run::SPAN => span(p.t, r, col),
            run::PORTAL => portal(p.t, r, col),
            _ => {}
        }
    }
    // a roof over a street, gates over a holy one
    for s in p.t.streets.iter().filter(|s| matches!(s.sort, sort::COVERED | sort::SACRED)) {
        let w = s.half + s.walk + 2.0;
        let (x0, z0) = ((col.cx * CS) as f32, (col.cz * CS) as f32);
        if s.a[0].min(s.b[0]) - w > x0 + CS as f32 || s.a[0].max(s.b[0]) + w < x0 || s.a[1].min(s.b[1]) - w > z0 + CS as f32 || s.a[1].max(s.b[1]) + w < z0 { continue }
        if s.sort == sort::COVERED { covered(p.t, s, col); } else { holy(p.t, s, col); }
    }
}

// ------------------------------------------------------------ on legs

/// Is this stretch of a line the nearest to a place, of all that there are of it? (Where one meets the next each draws its own half of the corner, and none puts a railing
/// across the way of the other.)
fn nearest(p: &Patch, k: usize, r: &Run, q: &At) -> bool {
    let at = (q.wx as f32 + 0.5, q.wz as f32 + 0.5);
    p.runs.iter().filter(|(n, o)| *n != k && o.sort == r.sort).all(|(n, o)| { let d = off(at, o).2; d > q.d + 1e-3 || d > q.d - 1e-3 && *n > k })
}

/// Rails on iron, two storeys up. The street under it never quite sees the sky, and everybody who lives beside it stops talking four times an hour.
fn iron(p: &Patch, k: usize, r: &Run, col: &mut Column) {
    let c = p.t.culture;
    let (bone, skin) = if c == DEEP { (RUST_HEAVY, RUST_PLATE) } else { (STEEL_DARK, RIVETED) };
    beside(col, r, 3.0, 3.0, r.half + 0.6, |col, x, z, q| {
        if q.d > r.half + 0.5 || !nearest(p, k, r, &q) { return }
        let y = q.y.round() as i32;
        let a = q.d;
        let edge = a > r.half - 0.5;
        // (in a curve, where the stretches are short, not every one of them has columns)
        let here = (0.0..1.0).contains(&q.u) && (q.len > 6.0 || k % 3 == 0);
        if edge {
            col.set(x, y, z, skin);
            col.set(x, y - 1, z, bone);
            if q.upright() { col.set(x, y + 1, z, st(RAILING_BLACK, shape::PANE)); }
        } else {
            col.set(x, y, z, if q.step().rem_euclid(2) == 0 { if c == DEEP { SPRUCE } else { GREY_WOOD } } else { GRATE });
            if here { col.set(x, y - 1, z, bone); }
            let near = a < 1.6 && a > 0.4;
            if near && q.upright() { col.set(x, y + 1, z, st(RAIL, q.xway() as u16)); } else if near { col.set(x, y + 1, z, st(STEEL, shape::CARPET)); }
            if a < 0.6 && (q.u - q.len * 0.5).abs() < 0.6 { col.set(x, y - 1, z, if c == DEEP { st(LANTERN, 1) } else { LAMP_TUBE }); }
        }
        // the columns stand at the kerb, and lean towards one another at the top as if they were tired
        if here && edge {
            let foot = leg(col, x, z, y - 2, bone);
            col.set(x, foot + 1, z, CONCRETE);
            col.set(x, foot + 2, z, HAZARD);
        } else if here && a > r.half - 1.5 {
            col.set(x, y - 2, z, st(bone, shape::BEAM_X + (q.xway() as u16)));
        } else if edge && (q.u < 2.0 || q.u > q.len - 1.0) && (0.0..q.len).contains(&q.u) {
            col.set(x, y - 2, z, st(bone, q.beam()));
        }
    });
}

/// Two beams on one leg, so smooth that nothing that goes along them makes a sound.
fn beam(p: &Patch, k: usize, r: &Run, col: &mut Column) {
    beside(col, r, 2.0, 2.0, r.half + 0.8, |col, x, z, q| {
        let y = q.y.round() as i32;
        let a = q.v.abs();
        if (1.0..2.1).contains(&q.d) && nearest(p, k, r, &q) {
            col.set(x, y, z, CONCRETE_WHITE);
            col.set(x, y - 1, z, if q.step().rem_euclid(9) == 0 { LED_BLUE } else { CONCRETE });
        }
        if !(0.0..2.0).contains(&q.u) { return }
        if k % 2 == 0 {
            if a <= 2.7 { col.set(x, y - 2, z, CONCRETE); }
            if a <= 1.7 { col.set(x, y - 3, z, CONCRETE); }
            if a <= 1.05 {
                let foot = leg(col, x, z, y - 4, CONCRETE);
                for s in [foot + 1, foot + 2] { col.set(x, s, z, if s == foot + 1 { CONCRETE_DARK } else { HAZARD }); }
                if y - foot > 7 { col.set(x, foot + 5, z, NEON_BAR_CYAN); }
            }
        } else if a < 1.0 && q.u < 1.0 {
            col.set(x, y - 1, z, st(STEEL, shape::SLAB_TOP));
        }
    });
}

/// Arches of stone, one beside the other, and on top of them a road, or a river in a trough.
fn arches(c: u8, r: &Run, col: &mut Column, wet: bool, last: bool) {
    let (stone, trim, _) = masonry(c);
    beside(col, r, 3.0, 3.0, r.half + 0.6, |col, x, z, q| {
        if q.d > r.half + 0.5 { return }
        let y = q.y.round() as i32;
        let a = q.v.abs();
        let face = a > r.half - 0.5;
        // the piers stand where one stretch meets the next, and the arch is as round as there is room for
        let t = (q.u.clamp(0.0, q.len) - q.len * 0.5).abs();
        let open = (q.len * 0.5 - 1.6).max(1.0);
        let from = y - 2 - open.ceil() as i32;
        if t >= open {
            leg(col, x, z, y - 1, stone);
            if face { col.set(x, from, z, trim); }
        } else {
            let up = (open * open - t * t).sqrt();
            let under = from + up as i32;
            for s in under + 1..y { col.set(x, s, z, if face && s == under + 1 { trim } else { stone }); }
            // where it stands high a second row of arches holds the first one up
            let low = from - open.ceil() as i32 - 5;
            let ground = (low - 40..=from).rev().find(|s| *s < 2 || full_opaque(col.get(x, *s, z))).unwrap_or(low);
            if from - ground > open as i32 * 2 + 6 {
                let under = from - 4 - open.ceil() as i32 + up as i32;
                for s in under + 1..=from - 2 { col.set(x, s, z, if face && s == under + 1 { trim } else { stone }); }
            }
        }
        if wet {
            if a < 1.0 { col.set(x, y, z, WATER); } else { col.set(x, y, z, stone); col.set(x, y + 1, z, if face { trim } else { stone }); }
        } else {
            col.set(x, y, z, if face { stone } else if c == OSSU { SANDSTONE } else { COBBLE });
            if face { col.set(x, y + 1, z, st(stone, shape::WALL)); } else { for s in 1..=3 { if !passable(col.get(x, y + s, z)) { col.set(x, y + s, z, AIR); } } }
        }
    });
    // where the water has got to, it comes down
    if last && wet {
        beside(col, r, -r.half, 4.0, 2.6, |col, x, z, q| {
            let k = q.u - q.len;
            if k < r.half + 0.3 { return }
            let y = q.y.round() as i32;
            let Some(g) = (1..y).rev().find(|s| full_opaque(col.get(x, *s, z))) else { return };
            if q.v.abs() < 1.0 && k < r.half + 1.4 { fill(col, x, z, g + 1, y, WATER); } else { col.set(x, g + 1, z, if q.v.abs() > 1.8 || k > 3.4 { trim } else { WATER }); }
        });
    }
}

/// Beyond the end of a line of arches the way down, half a step to a metre, as broad as the top of it.
fn ramp(c: u8, r: &Run, col: &mut Column) {
    let (stone, trim, _) = masonry(c);
    beside(col, r, -(r.b[0] - r.a[0]).hypot(r.b[1] - r.a[1]), 34.0, r.half + 0.5, |col, x, z, q| {
        let k = q.u - q.len;
        if k < r.half + 0.5 { return }
        let y2 = (r.y[1].round() * 2.0 - (k - r.half).floor()) as i32;
        let (y, half) = (y2.div_euclid(2), y2 & 1 == 1);
        if full_opaque(col.get(x, y, z)) && full_opaque(col.get(x, y - 1, z)) { return }
        leg(col, x, z, y - 1, stone);
        col.set(x, y, z, if q.v.abs() > r.half - 0.5 { stone } else { COBBLE });
        for g in 1..=3 { col.set(x, y + g, z, AIR); }
        if q.v.abs() > r.half - 0.5 { col.set(x, y + 1, z, st(stone, shape::WALL)); } else if half { col.set(x, y + 1, z, st(trim, shape::SLAB)); }
    });
}

/// Where the train stops: a platform to both sides of the line with a roof over it, and at one end of each the stairs, down to the pavement.
fn stop(c: u8, r: &Run, col: &mut Column, hung: bool) {
    let y = r.y[0].round() as i32;
    let (bone, floor, roof, light) = if c == KURO || hung { (STEEL, TERRAZZO, GLASS_BLUE, LED_WHITE) } else if c == DEEP { (RUST_HEAVY, GREY_WOOD, CORRUGATED_RUST, LANTERN) } else { (STEEL_DARK, GREY_WOOD, ROOF_PATINA, LAMP_TUBE) };
    // (the edge of it is so far from the middle of the line: as far as a train goes to the side)
    let (near, far) = (if hung { r.half + 0.4 } else { 1.6 }, r.half + 3.6);
    beside(col, r, 15.0, 0.0, far + 0.5, |col, x, z, q| {
        let a = q.v.abs();
        if a < near { return }
        let on = q.u >= 0.0 && q.u <= q.len;
        let edge = a > far - 0.5;
        if on && !hung && a < r.half + 0.5 { col.set(x, y + 1, z, TACTILE); for s in 2..=5 { col.set(x, y + s, z, AIR); } return }
        let post = edge && q.step().rem_euclid(6) == 0;
        if on {
            col.set(x, y + 1, z, if a < near + 1.0 { TACTILE } else { floor });
            col.set(x, y, z, if edge || q.step().rem_euclid(3) == 0 { bone } else { AIR });
            for s in 2..=5 { col.set(x, y + s, z, AIR); }
            if edge { col.set(x, y + 2, z, st(RAILING_BLACK, shape::PANE)); }
            if post { for s in 2..=5 { col.set(x, y + s, z, st(bone, shape::POST)); } leg(col, x, z, y - 1, bone); }
            // (the roof leans in over the line)
            col.set(x, y + 6, z, if a < near + 1.0 { st(roof, shape::SLAB) } else if edge { st(bone, q.beam()) } else { roof });
            if !edge && a > near + 1.0 && q.step().rem_euclid(5) == 2 { col.set(x, y + 5, z, if light == LANTERN { st(LANTERN, 1) } else { st(light, shape::CEIL) }); }
            if edge && q.step().rem_euclid(9) == 4 { col.set(x, y + 3, z, if c == KURO { AD_LOTUS } else { CLAD_BLUE }); col.set(x, y + 4, z, if c == KURO { AD_LOTUS } else { CLAD_BLUE }); }
        } else if a > far - 2.6 && q.upright() {
            // the stairs, one step to a metre
            let k = (-q.u).ceil() as i32;
            let s = y + 2 - k;
            let ground = (s - 30..s).rev().find(|g| full_opaque(col.get(x, *g, z)));
            if ground.is_some_and(|g| g >= s) || full_opaque(col.get(x, s, z)) { return }
            if edge || a < far - 1.9 {
                col.set(x, s, z, bone);
                col.set(x, s + 1, z, st(RAILING_BLACK, shape::PANE));
                if k % 5 == 0 { leg(col, x, z, s - 1, bone); }
            } else {
                col.set(x, s, z, st(if c == DEEP { GREY_WOOD } else { TREAD_PLATE }, shape::STAIR + q.on()));
                for g in 1..=3 { col.set(x, s + g, z, AIR); }
            }
        }
    });
}

// ------------------------------------------------------------ over water

/// What holds a bridge up, and what one sees of it from the bank. The way over it is there already: this stands beside it and under it.
fn span(t: &Town, r: &Run, col: &mut Column) {
    let c = t.culture;
    let (stone, trim, _) = masonry(c);
    let wide = r.half;
    let modern = matches!(c, METRO | KURO);
    let bed = |col: &Column, x: i32, z: i32, y: i32| (1..y).rev().find(|s| full_opaque(col.get(x, *s, z))).unwrap_or(1);
    beside(col, r, 2.0, 2.0, wide + 2.4, |col, x, z, q| {
        // (as high as the way over it is there, which rises to the middle)
        let u = q.u.clamp(0.0, q.len);
        let p = (r.a[0] + q.way.0 * u, r.a[1] + q.way.1 * u);
        let Some(y) = t.ix(p.0.floor() as i32, p.1.floor() as i32).map(|i| (t.h2.at(i) as i32).div_euclid(2)) else { return };
        let a = q.v.abs();
        let outer = (wide + 0.3..wide + 1.4).contains(&a);
        let inside = (0.0..=q.len).contains(&q.u);
        if modern && q.len >= 46.0 {
            // ---- two towers, and the road hangs between them
            let high = (q.len * 0.17 + 8.0).min(34.0);
            let (t0, t1) = (q.len * 0.2, q.len * 0.8);
            let tower = [t0, t1].iter().any(|t| (q.u - t).abs() < 1.1);
            let (leg_of, cable) = if c == KURO { (CONCRETE_WHITE, STEEL) } else { (STEEL_DARK, STEEL_DARK) };
            if tower {
                if outer { let b = bed(col, x, z, y); fill(col, x, z, b, y + high as i32, leg_of); col.set(x, y + high as i32 + 1, z, if c == KURO { LED_BLUE } else { LANTERN }); }
                if a <= wide + 1.4 && !outer { for s in [high as i32, high as i32 - 1, high as i32 / 2 + 3] { col.set(x, y + s, z, leg_of); } col.set(x, y - 2, z, leg_of); }
            } else if outer && a < wide + 1.0 && inside {
                let sag = if q.u < t0 { high * (q.u / t0) } else if q.u > t1 { high * ((q.len - q.u) / (q.len - t1)) } else { 2.0 + (high - 2.0) * ((q.u - q.len * 0.5) / (q.len * 0.3)).powi(2) };
                let s = sag.round() as i32;
                col.set(x, y + s.max(1), z, cable);
                if q.step().rem_euclid(3) == 0 { for g in 1..s { col.set(x, y + g, z, CHAIN); } }
                col.set(x, y, z, cable);
                col.set(x, y - 1, z, cable);
            }
        } else if modern || c == DEEP {
            // ---- a cage of iron, and the road goes through it
            let (bone, skin) = if c == DEEP { (RUST_HEAVY, RUST_PLATE) } else if c == KURO { (CLAD_RED, CLAD_RED) } else { (RIVETED, STEEL_DARK) };
            if outer && a < wide + 1.0 && inside {
                let (bay, up) = (q.step().rem_euclid(6), 6);
                col.set(x, y, z, bone);
                col.set(x, y + up, z, skin);
                if bay == 0 { for g in 1..up { col.set(x, y + g, z, skin); } } else { let g = if q.step().div_euclid(6) % 2 == 0 { bay } else { up - bay }; col.set(x, y + g, z, st(skin, shape::WALL)); }
            } else if a < wide + 0.4 && inside && q.step().rem_euclid(6) == 0 {
                col.set(x, y + 7, z, st(skin, if q.xway() { shape::BEAM_Z } else { shape::BEAM_X }));
            }
            if a <= wide + 0.4 && inside && q.step().rem_euclid(18) < 2 { leg(col, x, z, y - 1, if c == DEEP { RUST_HEAVY } else { CONCRETE }); }
        } else if matches!(c, YUKI | SALT) || q.len < 12.0 && c == HEARTH {
            // ---- posts and boards
            let post = if c == YUKI { RED_LACQUER } else if c == SALT { TARRED } else { SPRUCE_LOG };
            if a <= wide + 0.4 && a > wide - 0.7 && inside && q.step().rem_euclid(6) == 0 {
                leg(col, x, z, y - 1, post);
                col.set(x, y + 1, z, post);
                col.set(x, y + 2, z, if c == YUKI { st(GILT, shape::SLAB) } else { LANTERN });
            }
            if a < wide && inside && q.step().rem_euclid(6) == 0 { col.set(x, y - 1, z, st(post, if q.xway() { shape::BEAM_Z } else { shape::BEAM_X })); }
        } else if a <= wide + 0.5 && inside {
            // ---- arches of stone: the piers pointed against the stream, and a lamp over each
            let n = (q.len / 15.0).round().max(1.0);
            let bay = q.len / n;
            let t = (q.u.rem_euclid(bay) - bay * 0.5).abs();
            let open = bay * 0.5 - 1.5;
            let pier = t >= open;
            let b = bed(col, x, z, y);
            if pier { fill(col, x, z, b, y - 1, stone); } else {
                let water = (b..y).rev().find(|s| fast()[id(col.get(x, *s, z)) as usize].kind == Kind::Liquid).unwrap_or(b);
                let room = (y - 2 - water).max(0) as f32;
                let under = water + (room * (1.0 - (t / open).powi(2)).max(0.0).sqrt()) as i32;
                for s in under + 1..y { col.set(x, s, z, if a > wide - 0.6 && s == under + 1 { trim } else { stone }); }
            }
            if a > wide - 0.6 { col.set(x, y + 1, z, stone); if pier && t > bay * 0.5 - 0.6 { col.set(x, y + 2, z, st(stone, shape::WALL)); col.set(x, y + 3, z, LANTERN); } }
        } else if inside && a <= wide + 1.6 {
            let n = (q.len / 15.0).round().max(1.0);
            let bay = q.len / n;
            let t = (q.u.rem_euclid(bay) - bay * 0.5).abs();
            if t > bay * 0.5 - 0.7 && q.u > 2.0 && q.u < q.len - 2.0 { let b = bed(col, x, z, y); fill(col, x, z, b, y - 2, stone); col.set(x, y - 1, z, st(trim, shape::SLAB)); }
        }
    });
}

// ------------------------------------------------------------ in the wall

/// How high the wall round a town is.
pub(super) fn wall_high(t: &Town) -> i32 {
    if t.kind == super::history::Kind::Capital { 10 } else { 7 }
}

/// A tower one can go into: the door is toward the town, a ladder goes up to the wall and on to the top.
fn tower(t: &Town, r: &Run, col: &mut Column) {
    let (stone, trim, tiles) = masonry(t.culture);
    let (ox, oz) = (col.cx * CS, col.cz * CS);
    let base = r.y[0].round() as i32;
    let walk = base + wall_high(t);
    let top = walk + 5;
    let (dx, dz) = (r.b[0] - r.a[0], r.b[1] - r.a[1]);
    let l = dx.hypot(dz).max(0.1);
    // (the way in is to one of the four sides, or nobody could hang a door in it)
    let (ix, iz) = if dx.abs() > dz.abs() { (dx.signum() as i32, 0) } else { (0, dz.signum() as i32) };
    let _ = l;
    let (cx, cz) = (r.a[0].floor() as i32, r.a[1].floor() as i32);
    for z in (cz - 6 - oz).max(0)..=(cz + 6 - oz).min(CS - 1) {
        for x in (cx - 6 - ox).max(0)..=(cx + 6 - ox).min(CS - 1) {
            let (a, b) = (ox + x - cx, oz + z - cz);
            let d = (a as f32).hypot(b as f32);
            let round = d <= r.half;
            if round {
                let hollow = d <= r.half - 1.2;
                // along the line of the door, and along that of the wall
                let (fore, side) = (a * ix + b * iz, a * iz - b * ix);
                leg(col, x, z, base - 1, stone);
                if hollow {
                    col.set(x, base, z, PAVER_DARK);
                    fill(col, x, z, base + 1, top + 4, AIR);
                    // the ladder is at the back, and goes through every floor
                    let ladder = side == 0 && fore == -((r.half - 1.2).floor() as i32);
                    for f in [walk, top] { if !ladder { col.set(x, f, z, if t.culture == OSSU { SANDSTONE } else { SPRUCE }); } }
                    if ladder { let d = if ix != 0 { if ix > 0 { W } else { E } } else if iz > 0 { N } else { S }; for q in base + 1..=top { col.set(x, q, z, st(LADDER, d as u16)); } }
                    if (a, b) == (0, 0) { col.set(x, walk - 1, z, st(LANTERN, 1)); col.set(x, top - 1, z, st(LANTERN, 1)); }
                } else {
                    for q in base..=top + 1 {
                        let high = q - base;
                        let slit = (side == 0 || fore == 0) && (high % 5 == 3) && d > r.half - 1.0;
                        col.set(x, q, z, if q == top { trim } else if slit { BARS } else if t.culture == GRAU && hash01(12, &[(ox + x) as i64, q as i64, (oz + z) as i64]) < 0.06 { CRACKED_BRICK } else { stone });
                    }
                    if fore > 0 && side == 0 { for q in 1..=3 { col.set(x, base + q, z, AIR); } }
                    if fore == 0 && side != 0 { for q in 0..=3 { col.set(x, walk + q, z, if q == 0 { stone } else { AIR }); } }
                    if (a + b).rem_euclid(2) == 0 { col.set(x, top + 2, z, stone); }
                }
            }
            // ---- a hat, as they wear them here
            let cone = match t.culture { GRAU | CROWN => 2.0, HEARTH | YUKI | SALT => 1.1, _ => 0.0 };
            if cone > 0.0 && d <= r.half + 0.9 {
                let up = ((r.half + 0.9 - d) * cone).round() as i32;
                for q in (up - cone.ceil() as i32 + 1).max(0)..=up { col.set(x, top + 4 + q, z, tiles); }
                if round && d > r.half - 1.2 && (a + b).rem_euclid(2) == 0 { col.set(x, top + 3, z, st(stone, shape::WALL)); }
                if (a, b) == (0, 0) { for q in 1..=3 { col.set(x, top + 4 + up + q, z, if q == 3 { GOLD } else { st(if t.culture == YUKI { GILT } else { IRON }, shape::THIN) }); } }
            }
        }
    }
}

/// Where a street goes through the wall and nobody has built a gatehouse: an arch, and the wall goes on over it.
fn portal(t: &Town, r: &Run, col: &mut Column) {
    let (stone, trim, _) = masonry(t.culture);
    let h = wall_high(t);
    beside(col, r, 1.0, 1.0, 1.6, |col, x, z, q| {
        if q.v.abs() > 1.5 { return }
        let g = q.y.round() as i32;
        let half = q.len * 0.5;
        let t = ((q.u - half) / (half + 0.3)).abs();
        let under = 3.0 + ((h - 3) as f32 - 3.0) * (1.0 - t * t).max(0.0).sqrt();
        let jamb = q.u < 0.6 || q.u > q.len - 0.6;
        for s in 1..=h {
            if s as f32 > under || jamb { col.set(x, g + s, z, if s == h - 1 || s as f32 <= under + 1.0 { trim } else { stone }); }
        }
        if q.v.abs() > 0.9 { col.set(x, g + h + 1, z, stone); if q.step().rem_euclid(2) == 0 { col.set(x, g + h + 2, z, st(stone, shape::SLAB)); } }
    });
}

// ------------------------------------------------------------ in the square

/// A fountain: three bowls one above the other, each smaller than the last, and the water goes down by way of all of them.
fn fount(c: u8, r: &Run, col: &mut Column) {
    let (stone, trim, _) = masonry(c);
    let (ox, oz) = (col.cx * CS, col.cz * CS);
    let y = r.y[0].round() as i32;
    let (cx, cz) = (r.a[0].floor() as i32, r.a[1].floor() as i32);
    let n = r.half.ceil() as i32;
    let gold = match c { CROWN | OSSU => GOLD, METRO => BRASS, YUKI => STONE_BRICK, GRAU => VERDIGRIS, _ => COPPER };
    for z in (cz - n - oz).max(0)..=(cz + n - oz).min(CS - 1) {
        for x in (cx - n - ox).max(0)..=(cx + n - ox).min(CS - 1) {
            let (a, b) = ((ox + x - cx) as f32, (oz + z - cz) as f32);
            let d = a.hypot(b);
            // the stem, and two bowls on it
            if d < 1.5 { fill(col, x, z, y, y + 2, stone); }
            if d < 0.6 { fill(col, x, z, y + 3, y + 7, if c == GRAU { GOTHIC_TRIM } else { trim }); col.set(x, y + 8, z, gold); col.set(x, y + 9, z, st(gold, shape::THIN)); continue }
            for (high, rim) in [(3, 2.9f32), (6, 1.6)] {
                if r.half < 5.0 && high == 3 && rim > 2.0 && d > 2.2 { continue }
                if d <= rim { col.set(x, y + high, z, if d > rim - 1.0 { trim } else { stone }); if d <= rim - 0.9 || rim < 2.0 && d < 1.2 { col.set(x, y + high + 1, z, st(WATER, 0)); } else { col.set(x, y + high + 1, z, st(trim, shape::SLAB)); } }
            }
            // four spouts, and what comes out of them
            if (a == 0.0 || b == 0.0) && (d - 3.0).abs() < 0.5 && r.half >= 5.0 { fill(col, x, z, y, y + 3, WATER); }
        }
    }
}

// ------------------------------------------------------------ over the street itself

/// How high the ground is on the middle of a street at some point of it, and how far the roof goes at that height.
fn middle(t: &Town, s: &Street, u: f32, way: (f32, f32)) -> i32 {
    let p = (s.a[0] + way.0 * u, s.a[1] + way.1 * u);
    t.ix(p.0.floor() as i32, p.1.floor() as i32).map_or(0, |i| (t.h2.at(i) as i32).div_euclid(2))
}

/// A roof from one row of houses to the other. It does not rain in there, and the lamps are on all day.
fn covered(t: &Town, s: &Street, col: &mut Column) {
    let c = t.culture;
    let r = Run { a: s.a, b: s.b, half: s.half + s.walk, y: [0.0; 2], sort: run::ROOF };
    let wide = r.half;
    let (rib, skin, lamp) = match c { KURO => (STEEL_DARK, GLASS_BLUE, st(PAPER_LANTERN, 1)), METRO => (STEEL_DARK, GLASS, LAMP_TUBE), OSSU => (DARK_OAK, AWNING_OCHRE, st(LANTERN, 1)), CROWN => (STONE_TRIM, GLASS, st(LANTERN, 1)), YUKI => (DARK_OAK, ROOF_WOOD, st(PAPER_LANTERN, 1)), _ => (BEAM, ROOF_WOOD, st(LANTERN, 1)) };
    beside(col, &r, 0.0, 0.0, wide + 0.2, |col, x, z, q| {
        // (it goes down with the street, a bay at a time)
        let bay = (q.u / 8.0).floor();
        let y = (0..=8).map(|k| middle(t, s, (bay * 8.0 + k as f32).min(q.len), q.way)).max().unwrap_or(0);
        if y == 0 { return }
        let a = q.v.abs() / wide;
        let k = q.u.rem_euclid(8.0);
        let arch = k < 1.0;
        if c == OSSU {
            // beams from wall to wall, cloth over them, and the light comes through in stripes
            let h = y + 7;
            if k < 1.0 || (4.0..5.0).contains(&k) { col.set(x, h, z, st(rib, if q.xway() { shape::BEAM_Z } else { shape::BEAM_X })); }
            let strip = (q.u / 2.0) as i32 + (q.v.signum() as i32);
            if strip.rem_euclid(3) != 0 { hang(col, x, h + 1, z, st([AWNING_OCHRE, AWNING_RED, AWNING_INDIGO][(strip.div_euclid(3)).rem_euclid(3) as usize], shape::CARPET)); }
            if a < 0.25 && (2.0..3.0).contains(&k) { hang(col, x, h, z, lamp); }
            return;
        }
        // a barrel of glass on ribs, open along the ridge
        let up = ((1.0 - a * a).max(0.0).sqrt() * wide * 0.55).round() as i32;
        let h = y + 7 + up;
        let next = ((1.0 - ((q.v.abs() + 1.0) / wide).powi(2)).max(0.0).sqrt() * wide * 0.55).round() as i32;
        for g in next.min(up)..=up { let s = y + 7 + g; if arch { col.set(x, s, z, rib); } else if a > 0.12 || skin == ROOF_WOOD { col.set(x, s, z, skin); } else { col.set(x, s + 1, z, skin); } }
        if arch && a > 0.86 { let mut q = y + 6; while q > y - 4 && !full_opaque(col.get(x, q, z)) { col.set(x, q, z, rib); q -= 1; } }
        if arch && a < 0.9 && a > 0.5 { col.set(x, h - 1, z, st(rib, shape::SLAB_TOP)); }
        if a < 0.16 && (4.0..5.0).contains(&k) { hang(col, x, h - 1, z, CHAIN); hang(col, x, h - 2, z, lamp); }
        // and what somebody wants to sell, across it
        if c == KURO && (4.0..5.0).contains(&k) && (0.3..0.75).contains(&a) { hang(col, x, y + 6, z, [GLYPH_PINK, GLYPH_CYAN, GLYPH_AMBER, GLYPH_RED][(q.step().div_euclid(8)).rem_euclid(4) as usize]); }
    });
}

/// The way to something holy: one goes under gates, or between beasts that look at one another across the road.
fn holy(t: &Town, s: &Street, col: &mut Column) {
    let c = t.culture;
    let r = Run { a: s.a, b: s.b, half: s.half, y: [0.0; 2], sort: run::ROOF };
    let every = match c { YUKI | KURO => 9, OSSU => 13, _ => 17 };
    beside(col, &r, 0.0, 0.0, s.half + 2.4, |col, x, z, q| {
        let k = q.step().rem_euclid(every);
        if k > 3 || q.u < 2.0 || q.u > q.len - 2.0 { return }
        let Some(i) = t.ix(q.wx, q.wz) else { return };
        if !matches!(t.tile.at(i), ROAD | WALK) || t.wet.at(i) { return }
        let y = middle(t, s, q.u, q.way);
        let a = q.v.abs();
        if c == YUKI {
            // a red gate, and another, and another
            if k != 0 { return }
            let w = s.half + 0.4;
            if (w - 0.5..w + 0.5).contains(&a) { let g = leg(col, x, z, y + 6, RED_LACQUER); col.set(x, g + 1, z, BLACK_MARBLE); }
            if a <= w + 1.5 { col.set(x, y + 7, z, RED_LACQUER); col.set(x, y + 8, z, st(ROOF_BLACK, shape::SLAB)); }
            if a <= w { col.set(x, y + 5, z, st(RED_LACQUER, if q.xway() { shape::BEAM_Z } else { shape::BEAM_X })); }
            if a < 0.6 { col.set(x, y + 6, z, GILT); }
        } else if c == OSSU {
            // (a beast lies on a stone, its paws before it, and its face is that of somebody who has been dead for a long time)
            let w = s.half - 0.6;
            if !(w - 1.0..w + 1.0).contains(&a) { return }
            col.set(x, y + 1, z, SANDSTONE_GLYPH);
            match k { 0 => col.set(x, y + 2, z, st(GLAZE_BEAST, shape::SLAB)), 1 => { col.set(x, y + 2, z, GLAZE_BEAST); if a < w { col.set(x, y + 3, z, GILT); } } 2 => col.set(x, y + 2, z, GLAZE_BEAST), _ => col.set(x, y + 2, z, st(GLAZE_BEAST, shape::SLAB)) }
        } else if k == 0 {
            let w = s.half + 0.2;
            if (w - 0.5..w + 0.5).contains(&a) { for g in 1..=4 { col.set(x, y + g, z, if g == 1 || g == 4 { STONE_TRIM } else { st(masonry(c).0, shape::WALL) }); } col.set(x, y + 5, z, CANDLE); }
        }
    });
}

// ------------------------------------------------------------ from far away

/// What of all this stands out on the horizon.
pub(super) fn from_afar(t: &Town, r: &Run) -> Vec<Mass> {
    let rgb = |s: State| crate::world::far::shade(s);
    let (stone, _, tiles) = masonry(t.culture);
    let box_of = |w: f32, y0: f32, y1: f32| { let (x0, x1, z0, z1) = (r.a[0].min(r.b[0]) - w, r.a[0].max(r.b[0]) + w, r.a[1].min(r.b[1]) - w, r.a[1].max(r.b[1]) + w); ([x0, y0, z0], [x1, y1, z1]) };
    let one = |(lo, hi): ([f32; 3], [f32; 3]), wall: State, roof: State, taper: f32| Mass { lo, hi, wall: rgb(wall), roof: rgb(roof), taper, windows: false, glow: false };
    match r.sort {
        run::IRON => vec![one(box_of(r.half, r.y[0] - 1.0, r.y[0] + 1.0), STEEL_DARK, GREY_WOOD, 0.0)],
        run::BEAM => vec![one(box_of(r.half, r.y[0] - 1.0, r.y[0] + 1.0), CONCRETE_WHITE, CONCRETE_WHITE, 0.0)],
        run::ARCHES | run::AQUEDUCT => vec![one(box_of(r.half, r.y[0] - 3.0, r.y[0] + 1.0), stone, stone, 0.0), one(([r.a[0] - 1.6, r.y[0] - 24.0, r.a[1] - 1.6], [r.a[0] + 1.6, r.y[0] - 3.0, r.a[1] + 1.6]), stone, stone, 0.0)],
        run::TOWER => {
            let top = r.y[0] + wall_high(t) as f32 + 7.0;
            let w = r.half;
            let at = |w: f32, y0: f32, y1: f32| ([r.a[0] - w, y0, r.a[1] - w], [r.a[0] + w, y1, r.a[1] + w]);
            let mut v = vec![one(at(w * 0.88, r.y[0] - 4.0, top), stone, stone, 0.0)];
            if matches!(t.culture, GRAU | CROWN | HEARTH | YUKI | SALT) { v.push(one(at(w + 0.6, top, top + if matches!(t.culture, GRAU | CROWN) { 9.0 } else { 5.0 }), tiles, tiles, 1.0)); }
            v
        }
        run::SPAN if matches!(t.culture, METRO | KURO) => {
            let l = (r.b[0] - r.a[0]).hypot(r.b[1] - r.a[1]);
            if l < 46.0 { return vec![] }
            let high = (l * 0.17 + 8.0).min(34.0);
            [0.2f32, 0.8].iter().map(|k| { let c = (r.a[0] + (r.b[0] - r.a[0]) * k, r.a[1] + (r.b[1] - r.a[1]) * k); let w = r.half + 1.0; let x = (r.b[0] - r.a[0]).abs() > (r.b[1] - r.a[1]).abs(); let (wx, wz) = if x { (1.0, w) } else { (w, 1.0) }; one(([c.0 - wx, r.y[0] - 12.0, c.1 - wz], [c.0 + wx, r.y[0] + high, c.1 + wz]), if t.culture == KURO { CONCRETE_WHITE } else { STEEL_DARK }, STEEL_DARK, 0.0) }).collect()
        }
        _ => vec![],
    }
}
