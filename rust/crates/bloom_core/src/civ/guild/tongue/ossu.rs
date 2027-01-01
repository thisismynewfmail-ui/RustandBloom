//! Ossuun builds with the ground.
//!
//! Mud, straw, and the patience to let it dry. The walls lean in as they go up, as thick at the foot as a man is long, and the
//! ends of the beams stick out, because somebody will want to climb up and plaster it again next year. To the street there is a
//! door, a slit, and a band of glaze as blue as anything can be that one has never seen; the house itself looks inward, at a
//! court with a tree. On the roof stand towers that catch the wind and send it down to the cellars. It does not come up
//! again. Water is brought up by a wheel of jars, one jar after another, and nobody asks the wheel how deep that is.

use super::super::art::Art;
use super::super::deck::On;
use super::super::gene::Of;
use super::super::roof::Form;
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::plan::Order;
use crate::world::block::*;

pub struct Ossu;

/// foot, walls, walls above, band, trim
type Pal = (Id, Id, Id, Id, Id);
const PALS: [&[Pal]; 5] = [
    &[(SANDSTONE, ADOBE, ADOBE, ADOBE, PALM_LOG), (MESA_OCHRE, ADOBE, REED_MAT, ADOBE, PALM_LOG)],
    &[(SANDSTONE, ADOBE, ADOBE, SANDSTONE_BRICK, PALM_LOG), (SANDSTONE, ADOBE_WHITE, ADOBE_WHITE, ADOBE, PALM_LOG), (RED_SANDSTONE, ADOBE, ADOBE_WHITE, RED_SANDSTONE, PALM_LOG)],
    &[(SANDSTONE_BRICK, ADOBE, ADOBE, GLAZED_LAPIS, SANDSTONE_BRICK), (SANDSTONE_BRICK, ADOBE_WHITE, ADOBE_WHITE, GLAZE_ROSETTE, SANDSTONE_BRICK), (RED_SANDSTONE, ADOBE, ADOBE_WHITE, TILE_TEAL, SANDSTONE_BRICK), (SANDSTONE_BRICK, SANDSTONE_BRICK, ADOBE, SANDSTONE_GLYPH, SANDSTONE)],
    &[(SANDSTONE_BRICK, SANDSTONE_BRICK, ADOBE_WHITE, GLAZE_BEAST, GLAZED_LAPIS), (SANDSTONE_BRICK, GLAZED_LAPIS, SANDSTONE_BRICK, GLAZE_ROSETTE, GILT), (SANDSTONE_BRICK, ADOBE_WHITE, ADOBE_WHITE, HIERO, GLAZED_LAPIS)],
    &[(BLACK_MARBLE, GLAZED_LAPIS, SANDSTONE_BRICK, GLAZE_BEAST, GILT), (BLACK_MARBLE, SANDSTONE_GLYPH, ADOBE_WHITE, BONE_INLAY, GILT)],
];

const SLIT: Art = &["w", "s", "w"];
const SLIT_HIGH: Art = &["s", "w", "w"];
const LATTICE_W: Art = &["M/N", "M/N", "w/_"];
const NICHE: Art = &["<>", "x", "x"];
const SHOP: Art = &["w/~", ".", ".", "t/-"];
const SHOP_LOW: Art = &["./~", ".", "t/-"];
const ARCHED: Art = &["<>", "M", "w/_"];
const SHUT: Art = &["w", "s", "w"];

impl Tongue for Ossu {
    fn room(&self, _: &Order) -> [i32; 4] {
        [1, 1, 1, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let p = b.g.pick(Of::Hue, PALS[t]);
        let m = &mut b.m;
        (m.base, m.wall, m.upper, m.accent, m.trim) = p;
        m.frame = PALM_LOG;
        m.cornice = m.upper;
        m.sill = PALM_LOG;
        m.roof = b.g.pick(Of::Crown, &[GLAZED_LAPIS, TILE_TEAL, GLAZED_WHITE]);
        if t >= 4 { m.roof = GILT; }
        m.ridge = m.roof;
        m.verge = m.trim;
        m.gable = m.upper;
        m.glass = if t >= 2 { MASHRAB } else { BARS };
        m.shop = MASHRAB;
        m.shutter = AIR;
        m.door = b.g.pick(Of::Whim, &[DOOR_PLANK, DOOR_BLUE, DOOR_DARK]);
        if t >= 3 { m.door = DOOR_GILT; }
        m.awning = b.g.pick(Of::Hue, &[AWNING_OCHRE, AWNING_RED, AWNING_INDIGO]);
        m.stripe = m.awning;
        m.rail = MASHRAB;
        m.metal = BRASS;
        m.lamp = LANTERN;
        m.chimney = m.upper;
        m.pave = if t >= 3 { TILE_STAR } else { SANDSTONE };
        let s = &mut b.sh.st;
        s.inner = [ADOBE, ADOBE_WHITE, ADOBE_WHITE, SANDSTONE_BRICK, HIERO][t];
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        b.levels(n, 0, b.a.tall.clamp(3, 7), 3);
        let body = (x0, z0, x1, z1);
        // round a court, if there is the room for one; otherwise a heap, the upper rooms standing back on the lower
        if w >= 15 && d >= 15 {
            let t = (w.min(d) / 3).clamp(5, 7);
            b.wing((x0, z0, x1, z0 + t - 1), 0, n);
            b.wing((x0, z1 - t + 1, x1, z1), 0, n);
            b.wing((x0, z0 + 1, x0 + t - 1, z1 - 1), 0, (n - 1).max(1));
            b.wing((x1 - t + 1, z0 + 1, x1, z1 - 1), 0, (n - 1).max(1));
        } else {
            b.wing(body, 0, 1);
            let mut q = body;
            for f in 1..n {
                let (a, c) = (b.g.coin(f as i64 * 3, 0.5), b.g.coin(f as i64 * 3 + 1, 0.5));
                let cut = (w / 4).clamp(0, 3);
                if q.2 - q.0 - cut >= 5 { if a { q.0 += cut } else { q.2 -= cut } }
                if q.3 - q.1 - 2 >= 5 { if c { q.3 -= 2 } }
                b.wing(q, f, f + 1);
            }
        }
        // a dome, where somebody wanted to be seen from the gate
        if b.tier() >= 2 && (b.a.cat == Cat::Faith || b.a.front == crate::civ::shell::Front::Grand || b.g.get(Of::Crown) >= 12) {
            let top = b.sh.wings.iter().max_by_key(|w| w.to).copied().expect("a wing");
            let size = ((top.x1 - top.x0).min(top.z1 - top.z0) - 1).clamp(4, 12);
            let (cx, cz) = ((top.x0 + top.x1) / 2, (top.z0 + top.z1) / 2);
            let q = (cx - size / 2, cz - size / 2, cx - size / 2 + size - 1, cz - size / 2 + size - 1);
            b.top(Form::Dome(1.15), q, top.to, true, 0.0);
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let t = b.tier();
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] {
                    continue;
                }
                let v = rhythm(q.len, b.g.pick(Of::Rhythm, &[1, 2, 2]), 3, 2);
                if f == 0 && q.front {
                    b.way_in(&q, &rhythm(q.len, 3, 2, 1), &Fronts { shop: if q.high() >= 4 { SHOP } else { SHOP_LOW }, house: SLIT_HIGH, shut: SHUT });
                } else {
                    for (i, (u, w)) in v.iter().enumerate() {
                        let art = if b.sh.sealed { SHUT } else if f == 0 { if t >= 3 && i % 2 == 0 { NICHE } else { SLIT_HIGH } } else if t >= 2 && q.dir == N { [LATTICE_W, ARCHED, LATTICE_W, SLIT][(i + b.g.get(Of::Window) as usize) % 4] } else { SLIT };
                        b.bay(&q, *u, *w, art);
                    }
                }
                self.batter(b, &q);
            }
        }
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        // teeth along the top, or only a round edge
        let teeth = b.tier() >= 2 && b.g.get(Of::Corner) >= 5;
        for q in b.faces_last() {
            for u in 0..q.len {
                b.put(&q, u, q.hi + 1, 0, m.upper);
                if teeth && u % 2 == 0 {
                    b.put(&q, u, q.hi + 2, 0, if b.tier() >= 3 { st(m.trim, shape::WALL) } else { st(m.upper, shape::WALL) });
                } else if !teeth {
                    b.put(&q, u, q.hi + 2, 0, low(m.upper));
                }
            }
        }
        for t in b.tops.clone() {
            if matches!(t.form, Form::Dome(_)) {
                b.crest(&t, GILT, t.x1 - t.x0 >= 7);
            }
        }
        for f in 0..n {
            let k = b.roof_cells(f, 1).len() as i32;
            if k > 8 {
                let of: &[On] = if b.tier() >= 2 { &[On::Catcher, On::Life, On::Garden] } else { &[On::Life, On::Catcher, On::Life] };
                b.clutter(f, (k / 22).clamp(1, 4), of);
            }
        }
        // cloth over a part of the roof, on four poles
        if let Some((x, z)) = b.roof_cells(0, 2).first().copied() {
            let y = b.sh.ys[1] + 1;
            if b.g.get(Of::Eyes) >= 7 && n > 1 {
                for (a, c) in [(0, 0), (3, 0), (0, 2), (3, 2)] {
                    for k in 0..3 { b.k.soft(x + a, y + k, z + c, st(PALM_LOG, shape::THIN)); }
                }
                for a in 0..4 { for c in 0..3 { b.k.soft(x + a, y + 3, z + c, st(m.awning, shape::CARPET)); } }
            }
        }
    }

    /// The wheel of jars, at the corner of the house; or, over the door, a disc that looks at the sun.
    fn heart(&self, b: &mut Build) {
        let Some(q) = b.faces(0).into_iter().find(|q| q.front) else { return };
        if b.tier() == 0 || b.g.get(Of::Heart) < 6 || q.len < 7 {
            return;
        }
        let top = b.sh.ys[b.sh.storeys() as usize] + 2;
        let (x, z) = q.at(if b.g.get(Of::Whim) & 1 == 0 { 1 } else { q.len - 2 }, 0);
        let Some(y) = (1..b.k.c.h - 6).rev().find(|y| !matches!(b.k.c.get(x, *y, z), KEEP | AIR)) else { return };
        b.k.put(x, y + 1, z, st(PALM_LOG, shape::POST));
        b.k.put(x, y + 2, z, st(PALM_LOG, shape::THIN));
        let mut c: Vec<([i16; 3], State)> = vec![];
        for a in -1i16..=1 {
            for k in -1i16..=1 {
                c.push(([a, k, 0], st(if a == 0 && k == 0 { GILT } else { GOLD }, if a != 0 && k != 0 { shape::THIN } else { shape::PANE })));
            }
        }
        let _ = top;
        b.moves(v(x as f32 + 0.5, y as f32 + 4.0, z as f32 + 0.5), Motion::Hand { axis: 1, minutes: false }, c, false);
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, m.wall);
            }
        }
        b.wall(q, d, q.lo + 3, m.accent);
        b.door(q, d, m.door);
        // two pylons, and a beam from one to the other
        for s in [d - 1, d + 1] {
            for y in q.lo + 1..=q.lo + 4.min(q.high()) {
                b.on(q, s, y, half(m.accent));
            }
        }
        for s in d - 1..=d + 1 {
            b.on(q, s, q.lo + 4.min(q.high()) + 1, shelf(m.trim));
        }
        b.on(q, if d + 2 < q.len { d + 2 } else { d - 2 }, q.lo + 3, m.lamp);
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi + 1, z, q.dir);
    }

    /// A gate that gets narrower upward, in blue.
    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        let mid = q.mid();
        let half_w = if q.len >= 13 { 4 } else { 3 };
        let top = q.hi + 2;
        for u in mid - half_w..=mid + half_w {
            let a = (u - mid).abs();
            for y in q.lo + 1..=top {
                b.bare(q, u, y, 1);
                let arch = a <= 1 && y <= q.lo + 4 - (a == 1) as i32;
                if arch {
                    b.wall(q, u, y, if y > q.lo + 2 { pane(MASHRAB) } else { m.accent });
                } else {
                    b.off(q, u, y, 1, if y == top || a == half_w { m.trim } else { m.accent });
                }
            }
            if a % 2 == 0 {
                b.off(q, u, top + 1, 1, st(m.trim, shape::WALL));
            }
        }
        b.door(q, mid, m.door);
        b.door(q, mid - 1, m.door);
        for u in [mid - 2, mid + 1] {
            b.off(q, u, q.lo + 3, 1, m.lamp);
        }
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Dome(1.2), q, floor, true, 0.0);
    }

    fn ink(&self, b: &Build, c: u8, _: i32, _: i32) -> Option<State> {
        let m = &b.m;
        Some(match c {
            b's' => pane(BARS),
            b'M' => pane(MASHRAB),
            b'N' => half_lattice(),
            b'x' => m.accent,
            b'<' => under(m.trim, W),
            b'>' => under(m.trim, E),
            _ => return None,
        })
    }
}
/// A bay of lattice that stands out over the street, for looking out of without being seen.
fn half_lattice() -> State {
    half(MASHRAB)
}

impl Ossu {
    /// The wall is thicker at the foot, and the ends of the beams stick out of it.
    fn batter(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        if q.f == 0 {
            for u in 0..q.len {
                let (x, z) = q.at(u, 1);
                if b.sh.doors.iter().any(|d| (d.0 - x).abs() + (d.1 - z).abs() <= 2) {
                    continue;
                }
                b.on(q, u, 1, slope(m.base));
            }
        }
        for u in (1..q.len - 1).step_by(3) {
            b.on(q, u, q.hi, joist(m.frame));
        }
        if b.tier() >= 2 {
            // the band of blue
            let y = if q.last { q.hi } else { q.hi };
            for u in 0..q.len {
                b.wall(q, u, y, m.accent);
            }
        }
    }
}
