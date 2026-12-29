//! Structures with a shape of their own: towers that turn, halls that vault,
//! holes in the ground, and the few things so large that a whole people built them.

use super::arch::*;
use super::canvas::*;
use super::plan::{bulk_of, Bulk, Order};
use super::rooms::{self, fit};
use super::shell::*;
use super::style::*;
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::flora::{self, Tree};
use crate::world::props::p;
use crate::world::tex;

pub(super) type Out = (Canvas, i32, Vec<Bulk>);
type Body = (i32, i32, i32, i32);

struct Job<'a> {
    o: &'a Order,
    st: &'a Style,
    w: i32,
    d: i32,
    b: Body,
    r: &'a mut Rng,
}

impl Job<'_> {
    fn canvas(&self, h: i32, below: i32) -> Canvas {
        Canvas::new(self.w, self.d, h, below)
    }
    fn mid(&self) -> (i32, i32) {
        (self.w / 2, self.d / 2)
    }
    #[allow(clippy::too_many_arguments)]
    fn prop(&mut self, c: &mut Canvas, k: u16, x: f32, y: f32, z: f32, dir: f32) {
        let s = self.r.next_u64() as u32;
        c.prop(k, x, y, z, dir, self.o.culture, self.o.tier, s);
    }
    fn station(&self, c: &mut Canvas, b: Id, x: i32, y: i32, z: i32, dir: usize) {
        c.put(x, y, z, st(b, dir as u16 | (self.o.culture as u16) << 2));
    }
    /// Trees native to these people.
    fn tree(&mut self, c: &mut Canvas, x: i32, z: i32, small: bool) {
        let t = match self.o.culture {
            YUKI => if self.r.chance(0.7) { Tree::Cherry } else { Tree::Spruce },
            OSSU => Tree::Palm,
            SALT => if self.r.chance(0.5) { Tree::Palm } else { Tree::Oak },
            GRAU => if self.r.chance(0.6) { Tree::Maple } else { Tree::Spruce },
            HUSK => Tree::BoneTree,
            KURO => Tree::Birch,
            _ => if self.r.chance(0.5) { Tree::Oak } else { Tree::Birch },
        };
        let t = if small && t == Tree::Spruce { Tree::Birch } else { t };
        let seed = self.r.next_u64();
        flora::grow(t, seed, false, &mut |dx, dy, dz, v| {
            let (x, y, z) = (x + dx, 1 + dy, z + dz);
            let g = c.get(x, y, z);
            let leaf = fast()[id(v) as usize].kind != Kind::Mat;
            if leaf && dy < 3 {
                return;
            }
            if g == KEEP || (!leaf && fast()[id(g) as usize].kind == Kind::Leaves) {
                c.put(x, y, z, v);
            }
        });
    }
    /// Paving over the whole lot, or a disc of it.
    fn pave(&self, c: &mut Canvas, m: Id, disc: Option<f32>) {
        let (cx, cz) = ((self.w - 1) as f32 * 0.5, (self.d - 1) as f32 * 0.5);
        for z in 0..self.d {
            for x in 0..self.w {
                if disc.is_none_or(|r| (x as f32 - cx).hypot(z as f32 - cz) <= r) {
                    c.put(x, 0, z, m);
                }
            }
        }
    }
    fn fence_round(&self, c: &mut Canvas, s: State, gate: i32) {
        let (w, d) = (self.w, self.d);
        for x in 0..w {
            for z in [0, d - 1] {
                if z != 0 || (x - w / 2).abs() > gate {
                    c.put(x, 1, z, s);
                }
            }
        }
        for z in 0..d {
            c.put(0, 1, z, s);
            c.put(w - 1, 1, z, s);
        }
    }
    fn entry(&self, c: &mut Canvas, x: i32, z: i32) {
        c.mark(MarkKind::Entry, x, 1, z, N);
    }
}

fn wash(i: Id) -> Rgb {
    tex::mean(fast()[i as usize].layers[1])
}
fn bulk(lo: [i32; 3], hi: [i32; 3], taper: f32, wall: Id, roof: Id, windows: bool) -> Bulk {
    Bulk { lo, hi, taper, wall: wash(wall), roof: wash(roof), windows, glow: false }
}

pub fn raise(o: &Order, st: &Style, w: i32, d: i32, b: Body, floors: i32, r: &mut Rng) -> Out {
    if let Some(q) = ARCHES[o.arch as usize].own {
        return super::own::raise(q.draw, o, st, w, d, r);
    }
    let mut j = Job { o, st, w, d, b, r };
    match o.arch {
        BANDSTAND => bandstand(&mut j),
        ARENA => arena(&mut j),
        PLAYGROUND => playground(&mut j),
        PARK => park(&mut j),
        CATHEDRAL => cathedral(&mut j),
        GRAVEYARD => graveyard(&mut j),
        PAGODA => pagoda(&mut j, floors),
        WINDMILL => windmill(&mut j),
        APIARY => apiary(&mut j),
        ORCHARD => orchard(&mut j),
        FIELD => field(&mut j),
        PASTURE => pasture(&mut j),
        GATEHOUSE => gatehouse(&mut j),
        LIGHTHOUSE => lighthouse(&mut j, floors),
        STATION => station(&mut j),
        BIKE_TOWER => bike_tower(&mut j, floors),
        RADIO_MAST => mast(&mut j),
        CLOCK_TOWER => clock_tower(&mut j, floors),
        WATER_TOWER => water_tower(&mut j),
        MINE_HEAD => mine_head(&mut j),
        QUARRY => quarry(&mut j),
        WELLHOUSE => well_square(&mut j),
        ARCH => memorial_arch(&mut j),
        MONUMENT => monument(&mut j),
        TRAM_STOP => tram_stop(&mut j),
        WHARF => wharf(&mut j),
        CAMP => camp(&mut j),
        RUIN => ruin(&mut j, floors),
        MEGA_KEEP => keep(&mut j),
        MEGA_DOME => dome(&mut j),
        MEGA_SPIRE => spire(&mut j),
        MEGA_HALL => great_hall(&mut j),
        MEGA_TEMPLE => mountain_temple(&mut j),
        MEGA_PIT => pit(&mut j),
        MEGA_HULK => hulk(&mut j),
        MEGA_ZIGGURAT => ziggurat(&mut j),
        a => super::husk::raise(o, st, w, d, a, j.r),
    }
}

/// Raise a shell with the usual fitting-out and hand back everything.
fn shell_out(j: &mut Job, mut sh: Shell, ground: &str, upper: &str, spare: i32, below: i32) -> (Canvas, Shell) {
    let top = *sh.ys.last().unwrap_or(&4);
    let mut c = Canvas::new(j.w, j.d, top + spare, below);
    super::shell::raise(&mut c, &mut sh, j.r);
    rooms::furnish(&mut c, &sh, ground, upper, j.r);
    (c, sh)
}

// ------------------------------------------------------------------ gardens

fn bandstand(j: &mut Job) -> Out {
    let mut c = j.canvas(16, 2);
    let (cx, cz) = j.mid();
    let r = (j.b.2 - j.b.0 + 1) as f32 * 0.5;
    let s = j.st;
    c.turn(cx as f32, 0, cz as f32, 1, 1.0, |_| r + 0.4, s.base, None);
    for z in 0..j.d {
        for x in 0..j.w {
            let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
            if q <= r - 0.6 {
                c.put(x, 0, z, s.base);
                // a kerb to step up by, then the platform
                c.put(x, 1, z, st(s.floor_up, if q > r - 1.7 { shape::SLAB } else { shape::CUBE }));
            }
        }
    }
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4 + 0.39;
        let (x, z) = ((cx as f32 + a.cos() * (r - 1.2)).round() as i32, (cz as f32 + a.sin() * (r - 1.2)).round() as i32);
        for y in 1..=4 {
            c.put(x, y, z, st(if s.culture == CROWN { COLUMN } else { s.frame }, shape::POST));
        }
    }
    c.turn(cx as f32, 5, cz as f32, 5, 1.0, move |y| (r + 0.6) * (1.0 - y / 5.6), s.roof, Some(st(GOLD, shape::THIN)));
    fit(&mut c, s, "concert", (cx - 2, cz - 2, cx + 2, cz + 2), 2, 5, j.r);
    j.entry(&mut c, cx, 0);
    let b = vec![bulk([cx - 4, 0, cz - 4], [cx + 5, 5, cz + 5], 0.0, s.wall, s.roof, false), bulk([cx - 5, 5, cz - 5], [cx + 6, 10, cz + 6], 0.8, s.roof, s.roof, false)];
    (c, 1, b)
}

fn playground(j: &mut Job) -> Out {
    let mut c = j.canvas(14, 2);
    j.pave(&mut c, if j.o.culture == OSSU { SAND } else { GRASS }, None);
    for z in 2..j.d - 2 {
        for x in 2..j.w - 2 {
            c.put(x, 0, z, if matches!(j.o.culture, METRO | KURO) { TILE_TEAL } else { SAND });
        }
    }
    j.fence_round(&mut c, j.st.fence, 1);
    let (w, d) = (j.w as f32, j.d as f32);
    j.prop(&mut c, p::SLIDE, 3.5, 1.0, d - 4.0, 0.0);
    j.prop(&mut c, p::SWING, w - 4.0, 1.0, d - 3.5, 0.0);
    j.prop(&mut c, p::BENCH, 3.0, 1.0, 1.7, 2.0);
    j.prop(&mut c, p::BENCH, w - 3.0, 1.0, 1.7, 2.0);
    j.prop(&mut c, p::TOY, w * 0.5, 1.0, d * 0.45, 0.6);
    // a little climbing castle
    let (cx, cz) = (j.w / 2, 4);
    c.walls((cx - 1, 1, cz - 1), (cx + 1, 2, cz + 1), j.st.accent());
    c.put(cx, 1, cz - 1, AIR);
    c.put(cx, 1, cz, AIR);
    c.put(cx, 2, cz, AIR);
    j.tree(&mut c, 1, j.d - 2, true);
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

impl Style {
    fn accent(&self) -> Id {
        match self.culture { METRO => CLAD_RED, KURO => CLAD_BLUE, CROWN => PLASTER_BLUE, OSSU => TILE_TEAL, YUKI => RED_LACQUER, DEEP => COPPER, _ => OAK }
    }
}

fn park(j: &mut Job) -> Out {
    let mut c = j.canvas(18, 3);
    j.pave(&mut c, if j.o.culture == OSSU { SANDSTONE } else { GRASS }, None);
    let (cx, cz) = j.mid();
    let path = j.st.path;
    for z in 0..j.d {
        for x in 0..j.w {
            let (dx, dz) = ((x - cx).abs(), (z - cz).abs());
            let q = ((dx * dx + dz * dz) as f32).sqrt();
            if dx <= 1 || dz <= 1 || (q > 4.5 && q < 6.6) {
                c.put(x, 0, z, path);
            } else if j.r.chance(0.12) && j.o.culture != OSSU {
                c.put(x, 1, z, [DAISY, TULIP, SHORT_GRASS, POPPY, CORNFLOWER][j.r.below(5)]);
            }
        }
    }
    if j.o.tier >= 2 {
        let centre = if j.r.f32() < 0.6 { p::FOUNTAIN } else { p::STATUE };
        j.prop(&mut c, centre, cx as f32 + 0.5, 1.0, cz as f32 + 0.5, 0.0);
    } else {
        // a pond
        for z in cz - 3..=cz + 3 {
            for x in cx - 3..=cx + 3 {
                if (x - cx).pow(2) + (z - cz).pow(2) <= 10 {
                    c.put(x, 0, z, WATER);
                    c.put(x, -1, z, WATER);
                    c.put(x, -2, z, CLAY);
                    if j.r.chance(0.15) {
                        c.put(x, 1, z, LILY);
                    }
                }
            }
        }
    }
    for i in 0..8 {
        let a = i as f32 * 0.785 + 0.39;
        let (x, z) = (cx + (a.cos() * j.w as f32 * 0.37) as i32, cz + (a.sin() * j.d as f32 * 0.37) as i32);
        if j.r.chance(0.8) {
            j.tree(&mut c, x, z, true);
        }
    }
    for (x, z, f) in [(cx - 3, cz - 7, 2.0), (cx + 3, cz - 7, 2.0), (cx - 3, cz + 7, 0.0), (cx + 3, cz + 7, 0.0)] {
        if c.inside(x, 1, z) {
            j.prop(&mut c, p::BENCH, x as f32 + 0.5, 1.0, z as f32 + 0.5, f);
        }
    }
    for (x, z) in [(cx - 2, 2), (cx + 2, 2), (cx - 2, j.d - 3), (cx + 2, j.d - 3)] {
        j.prop(&mut c, p::STREET_LAMP, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    }
    if j.o.tier >= 3 {
        for x in 0..j.w {
            for z in [0, j.d - 1] {
                if (x - cx).abs() > 1 {
                    c.put(x, 1, z, HEDGE);
                }
            }
        }
    }
    j.entry(&mut c, cx, 0);
    (c, 1, vec![])
}

fn graveyard(j: &mut Job) -> Out {
    let mut c = j.canvas(16, 5);
    let s = j.st;
    j.pave(&mut c, if j.o.culture == OSSU { SAND } else { GRASS }, None);
    let wall = st(s.wall_solid(), shape::WALL);
    j.fence_round(&mut c, if matches!(s.culture, METRO | KURO) { s.fence } else { wall }, 1);
    let (cx, _) = j.mid();
    for z in 0..j.d - 6 {
        c.put(cx, 0, z, s.path);
        c.put(cx - 1, 0, z, s.path);
    }
    for z in (3..j.d - 8).step_by(3) {
        for x in (2..j.w - 2).step_by(2) {
            if (x - cx).abs() < 2 || !j.r.chance(0.78) {
                continue;
            }
            match j.o.culture {
                OSSU => {
                    c.put(x, 1, z, st(SANDSTONE_GLYPH, shape::WALL));
                }
                GRAU if j.r.chance(0.2) => {
                    c.put(x, 1, z, GOTHIC_BRICK);
                    c.put(x, 2, z, st(GOTHIC_TRIM, shape::POST));
                    c.put(x, 3, z, st(GOTHIC_TRIM, shape::THIN));
                }
                _ => j.prop(&mut c, p::TOMBSTONE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0),
            }
            c.put(x, 0, z + 1, COARSE_DIRT);
        }
    }
    // the crypt: a small house over a flight of steps
    let (x0, x1, z0, z1) = (cx - 4, cx + 3, j.d - 8, j.d - 2);
    c.fill((x0, 0, z0), (x1, 0, z1), s.base);
    c.walls((x0, 1, z0), (x1, 4, z1), if s.culture == GRAU { GOTHIC_BRICK } else { s.wall_solid() });
    c.fill((x0 + 1, 1, z0 + 1), (x1 - 1, 4, z1 - 1), AIR);
    for y in 1..=2 {
        c.put(cx, y, z0, st(s.door, N as u16 | if y == 2 { 8 } else { 0 }));
        c.put(cx - 1, y, z0, st(s.door, N as u16 | if y == 2 { 8 } else { 0 }));
    }
    for x in x0 - 1..=x1 + 1 {
        for z in z0 - 1..=z1 + 1 {
            let t = (x - x0 + 1).min(x1 + 1 - x);
            c.put(x, 5 + t / 2, z, st(s.roof, if t % 2 == 0 { shape::SLAB } else { shape::CUBE }));
        }
    }
    for z in [z0, z1] {
        for x in x0..=x1 {
            let t = (x - x0 + 1).min(x1 + 1 - x);
            for y in 5..5 + t / 2 {
                c.put(x, y, z, s.gable);
            }
        }
    }
    fit(&mut c, s, "crypt", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, 5, j.r);
    j.tree(&mut c, 2, 2, true);
    let (w, d) = (j.w, j.d);
    j.tree(&mut c, w - 3, d - 4, true);
    j.entry(&mut c, cx, 0);
    (c, 1, vec![bulk([x0, 0, z0], [x1 + 1, 7, z1 + 1], 0.2, s.wall, s.roof, false)])
}

fn apiary(j: &mut Job) -> Out {
    let mut c = j.canvas(8, 2);
    j.pave(&mut c, GRASS, None);
    j.fence_round(&mut c, j.st.fence, 1);
    for z in 1..j.d - 1 {
        for x in 1..j.w - 1 {
            if j.r.chance(0.55) {
                c.put(x, 1, z, [LAVENDER, CORNFLOWER, GOLDENROD, DAISY, POPPY][j.r.below(5)]);
            }
        }
    }
    for z in (3..j.d - 2).step_by(3) {
        for x in (2..j.w - 2).step_by(3) {
            c.put(x, 1, z - 1, AIR);
            j.station(&mut c, ST_BEEHIVE, x, 1, z, N);
        }
    }
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

fn orchard(j: &mut Job) -> Out {
    let mut c = j.canvas(12, 2);
    let ground = if j.o.culture == OSSU { SANDSTONE } else { GRASS };
    j.pave(&mut c, ground, None);
    j.fence_round(&mut c, j.st.fence, 1);
    let leaf = match j.o.culture { YUKI => LEAVES_CHERRY, GRAU => LEAVES_MAPLE, OSSU => LEAVES_PALM, _ => LEAVES_OAK };
    let trunk = match j.o.culture { YUKI => CHERRY_LOG, OSSU => PALM_LOG, _ => OAK_LOG };
    for z in (3..j.d - 2).step_by(4) {
        for x in (3..j.w - 2).step_by(4) {
            for y in 1..=2 {
                c.put(x, y, z, trunk);
            }
            for (a, b, y) in (-1..=1).flat_map(|a| (-1..=1).flat_map(move |b| (3..=4).map(move |y| (a, b, y)))) {
                if y == 3 || a * b == 0 {
                    c.put(x + a, y, z + b, leaf);
                }
            }
            if j.r.chance(0.6) {
                j.prop(&mut c, p::APPLE, x as f32 + 1.2, 1.0, z as f32 + 1.0, 0.0);
            }
            if j.r.chance(0.2) {
                j.prop(&mut c, p::BASKET, x as f32 + 1.6, 1.0, z as f32 - 0.3, 0.0);
            }
        }
    }
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

fn field(j: &mut Job) -> Out {
    let mut c = j.canvas(7, 2);
    let crop = [WHEAT, CORN, CARROT, TOMATO, SUNFLOWER, LAVENDER][j.r.below(6)];
    let wild = matches!(crop, SUNFLOWER | LAVENDER);
    let grown = j.r.int(3, 7);
    for z in 0..j.d {
        for x in 0..j.w {
            let edge = x == 0 || z == 0 || x == j.w - 1 || z == j.d - 1;
            if edge {
                c.put(x, 0, z, PATH);
                continue;
            }
            // channels every seventh row carry water
            if x % 8 == 4 && !wild {
                c.put(x, 0, z, WATER);
                c.put(x, -1, z, CLAY);
                continue;
            }
            c.put(x, 0, z, if wild { GRASS } else { FARMLAND });
            if j.r.chance(0.94) {
                c.put(x, 1, z, if wild { crop } else { st(crop, (grown + j.r.int(-1, 1)).clamp(0, 7) as u16) });
            }
        }
    }
    let (x, z) = (j.w / 3, j.d / 2);
    c.put(x, 1, z, AIR);
    j.prop(&mut c, p::SCARECROW, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    j.prop(&mut c, p::BARROW, 1.0, 1.0, 1.0, 0.7);
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

fn pasture(j: &mut Job) -> Out {
    let mut c = j.canvas(9, 2);
    if j.o.culture != OSSU {
        for z in 0..j.d {
            for x in 0..j.w {
                c.put(x, 0, z, GRASS);
                if j.r.chance(0.25) {
                    c.put(x, 1, z, SHORT_GRASS);
                }
            }
        }
    }
    j.fence_round(&mut c, j.st.fence, 1);
    for i in 0..3 {
        let x = j.w / 2 - 2 + i * 2;
        let z = j.d - 3;
        j.station(&mut c, ST_TROUGH, x, 1, z, N);
    }
    // a lean-to against the weather
    let (x0, z0) = (2, j.d - 7);
    for (a, b) in [(0, 0), (5, 0), (0, 4), (5, 4)] {
        for y in 1..=if b == 0 { 4 } else { 3 } {
            c.put(x0 + a, y, z0 + b, st(j.st.frame, shape::POST));
        }
    }
    for a in -1..=6 {
        for b in -1..=5 {
            c.put(x0 + a, 5 - (b + 1) / 4, z0 + b, st(j.st.roof, if (b + 1) % 4 < 2 { shape::SLAB_TOP } else { shape::SLAB }));
        }
    }
    j.prop(&mut c, p::HAY_PILE, x0 as f32 + 3.0, 1.0, z0 as f32 + 3.0, 0.0);
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

fn well_square(j: &mut Job) -> Out {
    let mut c = j.canvas(9, 14);
    j.pave(&mut c, j.st.path, None);
    let (cx, cz) = j.mid();
    for y in -13..0 {
        c.walls((cx - 1, y, cz - 1), (cx + 1, y, cz + 1), COBBLE);
        c.put(cx, y, cz, if y < -5 { WATER } else { AIR });
    }
    c.put(cx, 0, cz, AIR);
    j.prop(&mut c, p::WELL, cx as f32 + 0.5, 1.0, cz as f32 + 0.5, 0.0);
    let (w, d) = (j.w as f32, j.d as f32);
    for (x, z, f) in [(1.6, d * 0.5, 1.0), (w - 1.6, d * 0.5, 3.0), (w * 0.5, d - 1.4, 0.0)] {
        j.prop(&mut c, p::BENCH, x, 1.0, z, f);
    }
    j.prop(&mut c, p::BUCKET, cx as f32 + 1.9, 1.0, cz as f32 - 0.4, 0.0);
    j.station(&mut c, ST_BOARD, 1, 1, 1, S);
    j.entry(&mut c, cx, 0);
    (c, 1, vec![])
}

fn monument(j: &mut Job) -> Out {
    let mut c = j.canvas(30, 2);
    let s = j.st;
    let (cx, cz) = j.mid();
    let r = j.w.min(j.d) as f32 * 0.5;
    j.pave(&mut c, s.path, Some(r));
    let k = j.r.below(3);
    let m = match s.culture { CROWN => MARBLE, OSSU => SANDSTONE_GLYPH, GRAU => GOTHIC_BRICK, METRO => STEEL, KURO => BLACK_MARBLE, YUKI => STONE_BRICK, DEEP => COPPER, SALT => VERDIGRIS, _ => FIELD_STONE };
    for i in 0..3 {
        c.fill((cx - 3 + i, 1 + i, cz - 3 + i), (cx + 3 - i, 1 + i, cz + 3 - i), s.base);
    }
    let mut h = 14;
    match k {
        0 => {
            // an obelisk
            h = 12 + j.o.tier as i32 * 2;
            c.turn(cx as f32, 4, cz as f32, h, 0.0, move |y| 1.4 - y / h as f32 * 0.9, m, Some(st(GOLD, shape::THIN)));
        }
        1 => {
            // rings one inside another
            for i in 0..56 {
                let a = i as f32 / 56.0 * std::f32::consts::TAU;
                for (rad, q) in [(5.0f32, 0), (3.2, 1)] {
                    let (x, y, z) = if q == 0 { (cx as f32 + a.cos() * rad, 9.5 + a.sin() * rad, cz as f32) } else { (cx as f32, 9.5 + a.sin() * rad, cz as f32 + a.cos() * rad) };
                    c.put(x.round() as i32, y.round() as i32, z.round() as i32, m);
                }
            }
            c.put(cx, 9, cz, if s.culture == KURO { CIRCUIT } else { GOLD });
        }
        _ => {
            j.prop(&mut c, p::STATUE, cx as f32 + 0.5, 4.0, cz as f32 + 0.5, 0.0);
            h = 4;
            for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
                for y in 1..=5 {
                    c.put(cx + a, y, cz + b, COLUMN);
                }
                c.put(cx + a, 6, cz + b, s.lamp);
            }
        }
    }
    for (x, z, f) in [(cx, 1, 2.0), (cx, j.d - 2, 0.0)] {
        j.prop(&mut c, p::BENCH, x as f32 + 0.5, 1.0, z as f32 + 0.5, f);
    }
    j.entry(&mut c, cx, 0);
    (c, 1, vec![bulk([cx - 1, 0, cz - 1], [cx + 2, 4 + h, cz + 2], 0.4, m, m, false)])
}

fn tram_stop(j: &mut Job) -> Out {
    let mut c = j.canvas(8, 1);
    j.pave(&mut c, j.st.path, None);
    for x in 0..j.w {
        c.put(x, 0, 0, TACTILE);
    }
    let (w, d) = (j.w as f32, j.d as f32);
    j.prop(&mut c, p::BUS_SHELTER, w * 0.5, 1.0, d * 0.5 + 0.4, 0.0);
    j.prop(&mut c, p::ROAD_SIGN, w - 0.8, 1.0, 1.4, 0.0);
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

fn camp(j: &mut Job) -> Out {
    let mut c = j.canvas(8, 1);
    let (cx, cz) = j.mid();
    for z in 0..j.d {
        for x in 0..j.w {
            let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
            if q < 4.5 + j.r.f32() * 2.0 {
                c.put(x, 0, z, COARSE_DIRT);
                c.put(x, 1, z, AIR);
            }
        }
    }
    j.prop(&mut c, p::CAMPFIRE, cx as f32 + 0.5, 1.0, cz as f32 + 0.5, 0.0);
    j.prop(&mut c, p::POT, cx as f32 + 0.5, 1.5, cz as f32 + 0.5, 0.0);
    for i in 0..4 {
        let a = i as f32 * 1.571 + 0.78;
        let (x, z) = (cx as f32 + 0.5 + a.cos() * 5.6, cz as f32 + 0.5 + a.sin() * 5.6);
        j.prop(&mut c, p::TENT, x, 1.0, z, a / 1.571 + 1.0);
        j.prop(&mut c, p::BEDROLL, x, 1.02, z, a / 1.571 + 1.0);
        let (x, z) = (cx as f32 + 0.5 + (a + 0.78).cos() * 2.2, cz as f32 + 0.5 + (a + 0.78).sin() * 2.2);
        j.prop(&mut c, p::STOOL, x, 1.0, z, 0.0);
    }
    j.station(&mut c, ST_CHEST, 2, 1, cz, E);
    j.prop(&mut c, p::LOG_PILE, cx as f32, 1.0, j.d as f32 - 1.0, 0.0);
    j.entry(&mut c, cx, 0);
    (c, 1, vec![])
}

// ------------------------------------------------------------------ towers

fn windmill(j: &mut Job) -> Out {
    let s = j.st;
    let (cx, cz) = j.mid();
    let r = (j.b.2 - j.b.0) as f32 * 0.5;
    let h = 15;
    let mut c = j.canvas(h + 12, 3);
    let stone = if s.culture == CROWN { PLASTER_WHITE } else { s.wall_solid() };
    let rad = move |y: f32| r - y * r * 0.036;
    for y in 0..h {
        for z in 0..j.d {
            for x in 0..j.w {
                let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
                let k = rad(y as f32) + 0.3;
                if q > k {
                    continue;
                }
                let floor = y % 5 == 0;
                let shell = q > k - 1.15;
                c.put(x, y, z, if shell { if y == 0 { s.base } else { stone } } else if floor { s.floor_up } else { AIR });
            }
        }
    }
    // windows, a door, and a gallery to turn the cap from
    for y in [7, 12] {
        for (dx, dz) in DIR {
            let k = (rad(y as f32) + 0.0).floor() as i32;
            c.put(cx + dx * k, y, cz + dz * k, s.glass);
        }
    }
    let dz = cz - r.floor() as i32;
    for y in 1..=2 {
        c.put(cx, y, dz, st(s.door, N as u16 | if y == 2 { 8 } else { 0 }));
        c.put(cx, y, dz - 1, AIR);
    }
    for z in 0..j.d {
        for x in 0..j.w {
            let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
            let k = rad(5.0);
            if q > k + 0.3 && q <= k + 1.5 {
                c.put(x, 5, z, st(s.floor_up, shape::SLAB_TOP));
                if q > k + 0.6 {
                    c.put(x, 6, z, s.fence);
                }
            }
        }
    }
    // ladder through the floors
    let lx = cx + rad(12.0).floor() as i32 - 2;
    for y in 1..12 {
        c.put(lx, y, cz, st(LADDER, E as u16));
        c.put(lx + 1, y, cz, if y % 5 == 0 { s.floor_up } else { s.inner });
    }
    let top = rad(h as f32);
    c.turn(cx as f32, h, cz as f32, 6, 1.0, move |y| (top + 1.0) * (1.0 - (y / 6.4).powi(2)).max(0.0).sqrt(), s.roof, None);
    c.mark(MarkKind::Machine(0), cx, h + 1, cz - top.ceil() as i32 - 1, N);
    fit(&mut c, s, "millroom", (cx - 2, cz - 2, cx + 1, cz + 2), 1, 5, j.r);
    fit(&mut c, s, "store", (cx - 2, cz - 2, cx + 1, cz + 2), 6, 10, j.r);
    for z in 0..dz {
        c.put(cx, 0, z, s.path);
    }
    j.entry(&mut c, cx, dz - 1);
    let b = vec![bulk([cx - 4, 0, cz - 4], [cx + 5, h, cz + 5], 0.3, stone, s.roof, true), bulk([cx - 4, h, cz - 4], [cx + 5, h + 5, cz + 5], 0.6, s.roof, s.roof, false)];
    (c, 3, b)
}

fn lighthouse(j: &mut Job, floors: i32) -> Out {
    let s = j.st;
    let (cx, cz) = j.mid();
    let h = floors * 5;
    let r0 = (j.b.2 - j.b.0) as f32 * 0.5;
    let mut c = j.canvas(h + 14, 4);
    let (a, b) = match s.culture { SALT => (PLASTER_WHITE, PLASTER_RED), CROWN => (PLASTER_WHITE, LIMESTONE_BRICK), METRO => (CONCRETE_WHITE, CLAD_RED), YUKI => (PLASTER_WHITE, STONE_BRICK), _ => (PLASTER_WHITE, RED_BRICK) };
    let rad = move |y: f32| r0 - y / h as f32 * (r0 - 2.7);
    for y in -3..h {
        for z in 0..j.d {
            for x in 0..j.w {
                let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
                let k = rad(y.max(0) as f32) + 0.3;
                if q > k {
                    continue;
                }
                let shell = q > k - 1.2;
                let v = if y <= 0 { s.base } else if shell { if (y / 5) % 2 == 0 { a } else { b } } else if y % 5 == 0 { s.floor_up } else { AIR };
                c.put(x, y, z, v);
            }
        }
    }
    for y in (3..h).step_by(5) {
        let d = (y as usize / 5) % 4;
        let k = rad(y as f32).floor() as i32;
        c.put(cx + DIR[d].0 * k, y, cz + DIR[d].1 * k, s.glass);
    }
    let dz = cz - r0.floor() as i32;
    for y in 1..=2 {
        c.put(cx, y, dz, st(s.door, N as u16 | if y == 2 { 8 } else { 0 }));
        c.put(cx, y, dz - 1, AIR);
    }
    for y in 1..=h {
        c.put(cx + 1, y, cz + 1, st(LADDER, E as u16));
        c.put(cx + 2, y, cz + 1, if y % 5 == 0 { s.floor_up } else { s.inner });
    }
    // gallery, lantern room and its light
    c.turn(cx as f32, h, cz as f32, 1, 1.0, |_| 4.3, s.trim_solid(), None);
    for z in cz - 4..=cz + 4 {
        for x in cx - 4..=cx + 4 {
            let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
            if q <= 4.3 && !(x == cx + 1 && z == cz + 1) {
                c.put(x, h, z, s.trim_solid());
            }
            if q > 3.4 && q <= 4.4 {
                c.put(x, h + 1, z, st(BARS, shape::PANE));
            } else if q > 1.7 && q <= 2.6 {
                for y in 1..=3 {
                    c.put(x, h + y, z, GLASS);
                }
            }
        }
    }
    for y in 1..=2 {
        c.put(cx, h + y, cz, LAMP);
    }
    c.mark(MarkKind::Machine(8), cx, h + 2, cz, N);
    c.turn(cx as f32, h + 4, cz as f32, 4, 1.0, |y| 3.3 * (1.0 - y / 4.4), if s.culture == METRO { STEEL_DARK } else { s.roof }, Some(st(GOLD, shape::THIN)));
    fit(&mut c, s, "keeper", (cx - 3, cz - 3, cx, cz + 3), 1, 5, j.r);
    for z in 0..dz {
        c.put(cx, 0, z, s.path);
    }
    j.entry(&mut c, cx, dz - 1);
    let k = r0 as i32;
    (c, floors, vec![bulk([cx - k, 0, cz - k], [cx + k + 1, h, cz + k + 1], 0.42, a, b, true), bulk([cx - 3, h, cz - 3], [cx + 4, h + 8, cz + 4], 0.5, LAMP, b, false)])
}

fn clock_tower(j: &mut Job, floors: i32) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let mut ys = vec![0, 5];
    for f in 1..floors {
        ys.push(ys[f as usize] + 5);
    }
    let mut s = j.st.clone();
    s.win = if s.culture == GRAU { Win::Lancet } else { Win::Slit };
    if matches!(s.culture, METRO | KURO) {
        s.roof = STEEL_DARK;
    }
    let sh = Shell::new(s.clone(), vec![Wing::new(x0, z0, x1, z1, floors, Roof::Spire)], ys.clone(), Front::House);
    let (mut c, sh) = shell_out(j, sh, "one:store", "one:store", 34, 3);
    let y = ys[floors as usize] - 4;
    let (cx, cz) = ((x0 + x1 + 1) as f32 * 0.5, (z0 + z1 + 1) as f32 * 0.5);
    let half = (x1 - x0 + 1) as f32 * 0.5 + 0.12;
    for d in 0..4 {
        let (dx, dz) = DIR[d];
        for a in -1..=1 {
            for k in 0..3 {
                let (px, pz) = ((cx + dx as f32 * (half + 0.4)) as i32, (cz + dz as f32 * (half + 0.4)) as i32);
                let (px, pz) = if dx == 0 { (cx as i32 + a, pz) } else { (px, cz as i32 + a) };
                if c.inside(px, y + k, pz) {
                    c.put(px, y + k, pz, AIR);
                    c.put(px - dx, y + k, pz - dz, s.upper_solid());
                }
            }
        }
        j.prop(&mut c, p::TOWER_CLOCK, cx + dx as f32 * half, y as f32, cz + dz as f32 * half, d as f32);
    }
    let b = bulk_of(&sh);
    (c, floors, b)
}

fn water_tower(j: &mut Job) -> Out {
    let s = j.st;
    let (cx, cz) = j.mid();
    let mut c = j.canvas(26, 2);
    let old = !matches!(s.culture, METRO | KURO);
    let (leg, tank) = if old { (st(s.frame, shape::POST), if s.culture == DEEP { COPPER } else { s.floor_up }) } else { (st(STEEL, shape::POST), STEEL) };
    let k = 3;
    for (a, b) in [(-k, -k), (k, -k), (-k, k), (k, k)] {
        c.put(cx + a, 0, cz + b, s.base);
        for y in 1..=11 {
            c.put(cx + a, y, cz + b, leg);
        }
    }
    for y in [4, 8] {
        for i in -k + 1..k {
            for (x, z, m) in [(cx + i, cz - k, shape::BEAM_X), (cx + i, cz + k, shape::BEAM_X), (cx - k, cz + i, shape::BEAM_Z), (cx + k, cz + i, shape::BEAM_Z)] {
                c.put(x, y, z, st(id(leg), m));
            }
        }
    }
    c.turn(cx as f32, 12, cz as f32, 1, 1.0, |_| 4.3, s.trim_solid(), None);
    for z in cz - 4..=cz + 4 {
        for x in cx - 4..=cx + 4 {
            let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
            for y in 12..19 {
                if q <= 4.3 {
                    c.put(x, y, z, if y == 12 || q > 3.2 { tank } else { WATER });
                }
            }
        }
    }
    c.turn(cx as f32, 19, cz as f32, 4, 1.0, |y| 4.9 * (1.0 - y / 4.3), if old { s.roof } else { STEEL_DARK }, None);
    for y in 1..12 {
        c.put(cx + 1, y, cz, st(PIPES, shape::POST));
        c.put(cx - k - 1, y, cz - k, st(LADDER, E as u16));
    }
    j.entry(&mut c, cx, 0);
    (c, 1, vec![bulk([cx - 4, 12, cz - 4], [cx + 5, 22, cz + 5], 0.2, tank, s.roof, false)])
}

fn mast(j: &mut Job) -> Out {
    let s = j.st;
    let (cx, cz) = j.mid();
    let h = 38 + j.o.tier as i32 * 5;
    let mut c = j.canvas(h + 8, 2);
    let (x0, z0, x1, z1) = j.b;
    c.fill((x0, 0, z0), (x1, 0, z1), s.base);
    c.walls((x0, 1, z0), (x1, 3, z1), s.wall_solid());
    c.fill((x0 + 1, 1, z0 + 1), (x1 - 1, 3, z1 - 1), AIR);
    c.fill((x0, 4, z0), (x1, 4, z1), s.trim_solid());
    for y in 1..=2 {
        c.put(cx, y, z0, st(s.door, N as u16 | if y == 2 { 8 } else { 0 }));
    }
    fit(&mut c, s, "signal", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, 4, j.r);
    // a lattice that narrows as it climbs
    let steel = if s.culture == SALT { RUST_PLATE } else { STEEL };
    for y in 5..h {
        let k = ((1.0 - (y - 5) as f32 / (h - 5) as f32) * 3.4).round() as i32;
        for (a, b) in [(-k, -k), (k, -k), (-k, k), (k, k)] {
            c.put(cx + a, y, cz + b, st(steel, shape::THIN));
        }
        if y % 4 == 0 && k > 0 {
            for i in -k..=k {
                for (x, z, m) in [(cx + i, cz - k, shape::BEAM_X), (cx + i, cz + k, shape::BEAM_X), (cx - k, cz + i, shape::BEAM_Z), (cx + k, cz + i, shape::BEAM_Z)] {
                    c.put(x, y, z, st(steel, m));
                }
            }
        }
    }
    for y in h..h + 6 {
        c.put(cx, y, cz, st(steel, shape::THIN));
    }
    for y in [h - 1, h * 2 / 3, h / 2] {
        c.put(cx, y, cz, NEON_RED);
    }
    for (y, d) in [(h - 6, 0.0), (h - 9, 1.0), (h - 12, 3.0)] {
        j.prop(&mut c, p::DISH, cx as f32 + 0.5, y as f32, cz as f32 - 0.6, d);
    }
    j.entry(&mut c, cx, z0 - 1);
    (c, 1, vec![bulk([cx - 2, 0, cz - 2], [cx + 3, h, cz + 3], 0.85, steel, steel, false)])
}

fn pagoda(j: &mut Job, floors: i32) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let s = j.st.clone();
    let floors = if floors % 2 == 0 { floors + 1 } else { floors };
    let mut ys = vec![2, 7];
    for f in 1..floors {
        ys.push(ys[f as usize] + 5);
    }
    // each tier steps in and wears its own skirt of roof
    let mut wings = vec![];
    for f in 0..floors {
        let i = f.min((x1 - x0) / 2 - 3);
        wings.push(Wing { from: f, ..Wing::new(x0 + i, z0 + i, x1 - i, z1 - i, f + 1, if f + 1 == floors { Roof::Spire } else { Roof::Swept }) });
    }
    let sh = Shell::new(s.clone(), wings, ys.clone(), Front::House);
    let (mut c, sh) = shell_out(j, sh, "one:shrine", "one:shrine", 34, 3);
    let (cx, cz) = ((x0 + x1) / 2, (z0 + z1) / 2);
    let top = (0..c.h).rev().find(|y| !matches!(c.get(cx, *y, cz), KEEP | AIR)).unwrap_or(0);
    // nine rings on the finial
    for k in 0..9 {
        c.put(cx, top + 1 + k, cz, if k % 2 == 0 { st(GOLD, shape::POST) } else { st(GOLD, shape::THIN) });
    }
    // lanterns under the lowest eaves, and a path of stones
    for z in 0..z0 {
        c.put(cx, 0, z, STONE_BRICK);
    }
    for (x, z) in [(x0 - 1, z0 - 1), (x1 + 1, z0 - 1), (x0 - 1, z1 + 1), (x1 + 1, z1 + 1)] {
        c.put(x, 5, z, st(PAPER_LANTERN, 1));
    }
    let b = bulk_of(&sh);
    (c, floors, b)
}

fn ruin(j: &mut Job, floors: i32) -> Out {
    // build it properly, then let time have it
    let (x0, z0, x1, z1) = j.b;
    let mut s = j.st.clone();
    s.lamp_in = AIR;
    let mut ys = vec![0, 5];
    for f in 1..floors {
        ys.push(ys[f as usize] + 4);
    }
    let sh = Shell::new(s.clone(), vec![Wing::new(x0 + 2, z0 + 2, x1 - 2, z1 - 2, floors, s.roofs[0])], ys.clone(), Front::House);
    let (mut c, _) = shell_out(j, sh, "split:living/5,store/4", "one:garret", 24, 4);
    let seed = j.r.next_u64();
    let n = |x: i32, z: i32| crate::noise::fbm2(seed as u32, x as f32 * 0.17, z as f32 * 0.17, 3) * 0.5 + 0.5;
    let top = ys[floors as usize] as f32;
    let mut fallen = vec![];
    for z in 0..j.d {
        for x in 0..j.w {
            let keep = 1.0 + n(x, z) * top * 1.35;
            for y in 1..c.h {
                let g = c.get(x, y, z);
                if g == KEEP || g == AIR {
                    continue;
                }
                let gone = y as f32 > keep || j.r.chance(0.10 + y as f32 * 0.006);
                if gone || matches!(fast()[id(g) as usize].kind, Kind::Glass | Kind::Door | Kind::Lantern | Kind::Model) {
                    if full_opaque(g) && j.r.chance(0.05) {
                        fallen.push((x, z, id(g)));
                    }
                    c.put(x, y, z, AIR);
                } else if full_opaque(g) && j.r.chance(0.4) && fast()[id(g) as usize].flags & f::ROCK != 0 {
                    c.put(x, y, z, if s.culture == OSSU { SANDSTONE } else if y < 4 { MOSSY_COBBLE } else { CRACKED_BRICK });
                }
            }
        }
    }
    let keep = std::mem::take(&mut c.props);
    c.props = keep.into_iter().filter(|p| p.pos[1] < 1.5 && (p.seed % 5) == 0).collect();
    for (x, z, m) in fallen {
        let (x, z) = (x + j.r.int(-2, 2), z + j.r.int(-2, 2));
        if matches!(c.get(x, 1, z), KEEP | AIR) {
            c.put(x, 1, z, st(m, if j.r.chance(0.5) { shape::SLAB } else { shape::CUBE }));
        }
    }
    for z in 0..j.d {
        for x in 0..j.w {
            if matches!(c.get(x, 1, z), KEEP | AIR) && j.r.chance(0.16) && s.culture != OSSU {
                if full_opaque(c.get(x, 0, z)) && c.get(x, 0, z) != KEEP {
                    c.put(x, 0, z, if j.r.chance(0.5) { MOSS } else { GRASS });
                }
                c.put(x, 1, z, if j.r.chance(0.5) { TALL_GRASS } else { FERN });
            }
        }
    }
    if j.r.chance(0.5) {
        j.tree(&mut c, x0 + 5, z0 + 5, false);
    }
    j.station(&mut c, ST_CHEST, x1 - 5, 1, z1 - 5, N);
    j.entry(&mut c, (x0 + x1) / 2, 0);
    (c, floors, vec![bulk([x0 + 2, 0, z0 + 2], [x1 - 1, 5, z1 - 1], 0.0, s.wall, s.wall, false)])
}

// ------------------------------------------------------------------ halls

fn arena(j: &mut Job) -> Out {
    let s = j.st;
    let (cx, cz) = ((j.w - 1) as f32 * 0.5, (j.d - 1) as f32 * 0.5);
    let r = (j.b.2 - j.b.0) as f32 * 0.5;
    let inner = r * 0.46;
    let mut c = j.canvas(22, 3);
    let tiers = ((r - inner) / 1.5) as i32;
    let wall = s.wall_solid();
    for z in 0..j.d {
        for x in 0..j.w {
            let (dx, dz) = (x as f32 - cx, z as f32 - cz);
            let q = dx.hypot(dz);
            if q > r + 0.4 {
                continue;
            }
            if q <= inner {
                c.put(x, 0, z, SAND);
                for y in 1..16 {
                    c.put(x, y, z, AIR);
                }
                continue;
            }
            // seats climb toward the rim; an arcade runs beneath
            let t = ((q - inner) / 1.5) as i32;
            let y = 2 + t;
            let gate = dx.abs() < 2.0;
            let up = if dx.abs() > dz.abs() { if dx > 0.0 { E } else { W } } else if dz > 0.0 { S } else { N };
            c.put(x, 0, z, s.base);
            if gate && q < r + 1.0 {
                for k in 1..=4 {
                    c.put(x, k, z, AIR);
                }
                for k in 5..=y {
                    c.put(x, k, z, s.trim_solid());
                }
                continue;
            }
            for k in 1..y {
                c.put(x, k, z, if q > inner + 3.0 && q < r - 2.0 && k < y - 1 && k <= 4 { AIR } else { wall });
            }
            c.put(x, y, z, st(s.trim_solid(), shape::STAIR + up as u16));
            if q > r - 1.0 {
                // the outer wall: two orders of arches and a parapet
                let a = (dz.atan2(dx) * r / 4.0).rem_euclid(1.0);
                for k in 1..tiers + 6 {
                    let hole = (0.28..0.78).contains(&a) && (k % 6 >= 1 && k % 6 <= 4) && k < tiers + 3;
                    c.put(x, k, z, if hole { AIR } else if k % 6 == 0 { s.trim_solid() } else { wall });
                }
                c.put(x, tiers + 6, z, if ((dz.atan2(dx) * r) as i32) % 2 == 0 { wall } else { st(wall, shape::SLAB) });
            }
        }
    }
    let (mx, mz) = j.mid();
    for i in 0..8 {
        let a = i as f32 * 0.785;
        let (x, z) = (cx + a.cos() * (r - 0.5) + 0.5, cz + a.sin() * (r - 0.5) + 0.5);
        j.prop(&mut c, p::FLAG, x, (tiers + 7) as f32, z, 0.0);
    }
    c.mark(MarkKind::Focus, mx, 1, mz, N);
    for (a, b) in [(-4, 0), (4, 0)] {
        j.prop(&mut c, p::WEAPON_RACK, (mx + a) as f32, 1.0, (mz + b) as f32, 1.0);
    }
    j.entry(&mut c, mx, 0);
    c.rooms.push(Room { kind: "arena", x0: mx - inner as i32, z0: mz - inner as i32, x1: mx + inner as i32, z1: mz + inner as i32, y: 1, unit: 0 });
    let k = r as i32;
    (c, 1, vec![bulk([mx - k, 0, mz - k + 6], [mx + k, tiers + 6, mz + k - 6], 0.0, wall, s.trim_solid(), true), bulk([mx - k + 6, 0, mz - k], [mx + k - 6, tiers + 6, mz + k], 0.0, wall, s.trim_solid(), true)])
}

fn cathedral(j: &mut Job) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let mut s = j.st.clone();
    s.win = Win::Lancet;
    s.edge = Edge::Buttress;
    if s.culture == CROWN {
        (s.wall, s.upper, s.gable, s.frame, s.trim) = (LIMESTONE_BRICK, LIMESTONE_BRICK, LIMESTONE_BRICK, LIMESTONE_BRICK, STONE_TRIM);
    }
    s.floor = if s.culture == CROWN { MARBLE } else { TILE_CHECK };
    s.inner = s.wall;
    let cx = (x0 + x1) / 2;
    let ys = vec![1, 9, 18, 25, 32];
    let nave = 6;
    let cross = z0 + (z1 - z0) * 3 / 5;
    let wings = vec![
        Wing::new(cx - nave, z0 + 1, cx + nave, z1 - 2, 2, Roof::Steep),
        Wing::new(x0 + 2, z0 + 6, x1 - 2, z1 - 6, 1, Roof::Low),
        Wing::new(x0, cross - 5, x1, cross + 5, 2, Roof::Steep),
        // twin western towers and a lantern over the crossing
        Wing::new(cx - nave - 3, z0, cx - nave + 3, z0 + 6, 4, Roof::Spire),
        Wing::new(cx + nave - 3, z0, cx + nave + 3, z0 + 6, 4, Roof::Spire),
        Wing::new(cx - 4, cross - 4, cx + 4, cross + 4, 3, if s.culture == CROWN { Roof::Dome } else { Roof::Spire }),
        Wing { round: true, ..Wing::new(cx - nave, z1 - 9, cx + nave, z1, 2, Roof::None) },
    ];
    let mut sh = Shell::new(s.clone(), wings, ys.clone(), Front::Grand);
    sh.special_glass = Some(STAINED);
    let top = ys[4];
    let mut c = Canvas::new(j.w, j.d, top + 44, 5);
    super::shell::raise(&mut c, &mut sh, j.r);
    // open the nave to its full height
    for z in z0 + 2..z1 - 1 {
        for x in cx - nave + 1..cx + nave {
            if sh.mask(1, x, z) {
                c.put(x, ys[1], z, AIR);
            }
        }
    }
    for x in x0 + 2..x1 - 1 {
        for z in cross - 4..=cross + 4 {
            c.put(x, ys[1], z, AIR);
        }
    }
    // piers, and ribs crossing the vault
    for z in (z0 + 8..z1 - 8).step_by(5) {
        if (z - cross).abs() < 5 {
            continue;
        }
        for q in [-1, 1] {
            let x = cx + q * (nave - 1);
            for y in ys[0] + 1..ys[2] {
                c.put(x, y, z, s.trim_solid());
            }
            for k in 0..nave {
                c.put(cx + q * (nave - 1 - k), ys[2] - 1 - (nave - 1 - k) / 3, z, st(s.trim_solid(), shape::SLAB_TOP));
            }
            // flying buttresses leap the aisle roofs
            for k in 0..6 {
                let bx = cx + q * (nave + 1 + k);
                c.put(bx, ys[2] - 2 - k, z, st(s.trim_solid(), shape::STAIR + if q < 0 { E as u16 } else { W as u16 }));
                c.put(bx, ys[2] - 3 - k, z, s.trim_solid());
            }
            for y in 1..ys[1] + 4 {
                c.put(cx + q * (nave + 7), y, z, s.trim_solid());
            }
            c.put(cx + q * (nave + 7), ys[1] + 4, z, st(s.trim_solid(), shape::POST));
            c.put(cx + q * (nave + 7), ys[1] + 5, z, st(s.trim_solid(), shape::THIN));
        }
    }
    // the rose window
    let ry = ys[1] + 4;
    for a in -3..=3i32 {
        for b in -3..=3i32 {
            let q = a * a + b * b;
            if q <= 11 {
                c.put(cx + a, ry + b, z0 + 1, if q >= 9 || (a == 0 || b == 0) && q > 0 && q < 9 && (a + b) % 2 == 0 { s.trim_solid() } else { STAINED });
                c.put(cx + a, ry + b, z0, if q >= 9 { st(s.trim_solid(), shape::PANEL + S as u16) } else { AIR });
            }
        }
    }
    for (sx, d) in [(cx - nave, 0), (cx + nave, 0)] {
        j.prop(&mut c, p::TOWER_CLOCK, sx as f32 + 0.5, (ys[3] + 2) as f32, z0 as f32 - 0.12, d as f32);
        j.prop(&mut c, p::BELL, sx as f32 + 0.5, (ys[3] + 1) as f32, z0 as f32 + 3.5, 0.0);
    }
    fit(&mut c, &s, "nave", (cx - nave + 1, z0 + 7, cx + nave - 1, z1 - 3), ys[0] + 1, ys[2] - 1, j.r);
    fit(&mut c, &s, "chapel", (x0 + 1, cross - 3, cx - nave - 1, cross + 3), ys[0] + 1, ys[1], j.r);
    fit(&mut c, &s, "crypt", (cx + nave + 1, cross - 3, x1 - 1, cross + 3), ys[0] + 1, ys[1], j.r);
    for z in 0..z0 {
        for x in cx - 3..=cx + 3 {
            if c.get(x, 0, z) == KEEP {
                c.put(x, 0, z, s.path);
            }
        }
    }
    let b = bulk_of(&sh);
    (c, 2, b)
}

fn station(j: &mut Job) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let s = j.st.clone();
    let ys = vec![0, 7, 12, 17];
    let cx = (x0 + x1) / 2;
    let hall = z0 + (z1 - z0) * 3 / 5;
    let wings = vec![Wing::new(x0, z0, x1, hall, 2, s.roofs[0]), Wing::new(cx - 4, z0 - 1, cx + 4, hall - 1, 3, if s.culture == CROWN { Roof::Dome } else if matches!(s.culture, METRO | KURO) { Roof::Flat } else { Roof::Hip })];
    let sh = Shell::new(s.clone(), wings, ys, Front::Grand);
    let (mut c, sh) = shell_out(j, sh, "split:ticket/7,cafe/4,offices/4", "hall:hall;office", 26, 3);
    // platforms under a glass shed
    let (pz, end) = (hall + 1, j.d - 1);
    for x in 0..j.w {
        for z in pz..=end {
            let rail = z >= end - 4 && z <= end - 2;
            c.put(x, 0, z, if rail { GRAVEL } else { s.path });
            if z == end - 3 {
                c.put(x, 1, z, st(RAIL, 1));
            } else if !rail && z < end - 4 {
                c.put(x, 0, z, if z == end - 5 { TACTILE } else { PAVER });
            }
        }
    }
    let span = end - pz;
    for x in (1..j.w - 1).step_by(5) {
        for y in 1..=6 {
            c.put(x, y, pz + 1, st(STEEL_DARK, shape::POST));
            c.put(x, y, end, st(STEEL_DARK, shape::POST));
        }
    }
    for x in 0..j.w {
        for k in 0..=span {
            let t = k as f32 / span as f32 * 2.0 - 1.0;
            let y = 7 + ((1.0 - t * t).max(0.0).sqrt() * 4.0) as i32;
            c.put(x, y, pz + k, if x % 5 == 1 { STEEL_DARK } else { GLASS });
        }
    }
    for x in (3..j.w - 3).step_by(6) {
        j.prop(&mut c, p::BENCH, x as f32, 1.0, pz as f32 + 1.6, 2.0);
    }
    j.prop(&mut c, p::TOWER_CLOCK, cx as f32 + 0.5, 13.0, z0 as f32 - 1.12, 0.0);
    let had = c.props.len();
    train(j, &mut c, end - 3);
    c.since = c.props.split_off(had);
    let mut b = bulk_of(&sh);
    b.push(bulk([0, 0, pz], [j.w, 10, end + 1], 0.2, GLASS, GLASS, false));
    (c, 3, b)
}

/// The train that has been about to leave for as long as anybody can remember: what pulls it, with its nose to the east, and the
/// carriages one gets into from the platform. It is three wide, its middle stands on the rail at `z`, and thin walls leave room inside.
fn train(j: &mut Job, c: &mut Canvas, z: i32) {
    let s = j.st.clone();
    // below the windows and above them, what holds it together, the roof, the floor, and what one sits on
    let (low, high, trim, roof, floor, seat) = match s.culture {
        CROWN => (RED_LACQUER, TEAK, GILT, ROOF_PATINA, HERRING_OAK, p::CHESTERFIELD),
        GRAU => (LACQUER_BLACK, DARK_OAK, STEEL, ROOF_SLATE, HERRING_DARK, p::PEW),
        DEEP => (RIVETED, COPPER, BRASS, ROOF_COPPER, TREAD_PLATE, p::BENCH),
        SALT => (SIDING_TEAL, SIDING_WHITE, TEAK, ROOF_ZINC, TEAK, p::BENCH),
        METRO => (CLAD_RED, CLAD_WHITE, STEEL, ROOF_ZINC, CARPET_GREY, p::BOOTH),
        KURO => (CLAD_BLACK, FIN_STEEL, NEON_BAR_CYAN, STEEL_DARK, CARPET_GREY, p::BOOTH),
        _ => (SIDING_GREEN, OAK, BRASS, ROOF_ZINC, OAK, p::BENCH),
    };
    let steam = !matches!(s.culture, METRO | KURO);
    let sheet = |m: Id, side: usize| st(m, shape::PLATE + side as u16);
    let (nose, tail) = (j.w - 2, 1);
    // one length of wall, window or corner, `y` from the floor up; `out` is what is behind it: 0 nothing, W or E the end of the carriage
    let wall = |c: &mut Canvas, x: i32, end: Option<usize>, open: bool, glass: Id| {
        for q in -1..=1i32 {
            for y in 2..=4 {
                let m = [low, glass, high][y as usize - 2];
                let side = if q < 0 { N } else { S };
                match (q, end) {
                    (0, None) => {}
                    (0, Some(e)) => c.put(x, y, z, sheet(m, e)),
                    // (two leaves in one: which corner it is)
                    (_, Some(e)) => c.put(x, y, z + q, st(if y == 3 { high } else { m }, shape::PLATE_L + match (side, e) { (N, E) => 0, (_, E) => 1, (S, _) => 2, _ => 3 })),
                    _ if open && q < 0 && y < 4 => {}
                    _ => c.put(x, y, z + q, sheet(m, side)),
                }
            }
            c.put(x, 5, z + q, st(roof, shape::SLAB));
        }
    };
    let step = |c: &mut Canvas, x: i32| c.put(x, 1, z - 1, st(TREAD_PLATE, shape::STAIR + S as u16));
    let glass = if s.culture == KURO { GLASS_BLUE } else { GLASS };

    let pull = if steam { 11 } else { 9 };
    if steam {
        let at = |k: i32| nose - k;
        for k in 0..pull {
            for q in -1..=1i32 {
                c.put(at(k), 1, z + q, if k == 0 { CLAD_RED } else if q == 0 { STEEL_DARK } else { GREEBLE_DARK });
            }
        }
        // the boiler, rounded off at its corners, with a band about it where the plates meet
        for k in 0..5 {
            let m = if k == 0 { STEEL_DARK } else if k == 2 { trim } else { RIVETED };
            for q in -1..=1i32 {
                for y in 2..=4 {
                    let to = if q < 0 { S } else { N } as u16;
                    c.put(at(k), y, z + q, if q == 0 || y == 3 { st(m, shape::CUBE) } else { st(m, if y == 4 { shape::STAIR } else { shape::STAIR_TOP } + to) });
                }
            }
        }
        // somebody has given it a face, and it has two lamps to see by
        c.put(nose, 3, z, if s.culture == GRAU || s.culture == CROWN { MEDALLION_DARK } else { GAUGES });
        c.put(nose, 5, z, st(LAMP_WARM, shape::SLAB));
        c.put(at(1), 5, z, st(STEEL_DARK, shape::POST));
        c.put(at(1), 6, z, st(trim, shape::SLAB));
        c.put(at(3), 5, z, st(trim, shape::SLAB));
        c.mark(MarkKind::Smoke, at(1), 7, z, N);
        // the back of the fire, where the driver stands
        for (q, y, m) in [(0, 2, EMBER), (0, 3, GAUGES), (-1, 3, PIPES_BRASS), (1, 3, PIPES_BRASS)] {
            c.put(at(4), y, z + q, m);
        }
        for k in 5..8 {
            c.put(at(k), 1, z, TREAD_PLATE);
            wall(c, at(k), None, k == 6, glass);
        }
        c.fill((at(5), 2, z), (at(7), 4, z), AIR);
        step(c, at(6));
        // and what it eats
        for k in 8..pull {
            for q in -1..=1i32 {
                for y in 2..=3 {
                    c.put(at(k), y, z + q, if q == 0 && k < pull - 1 { ORE_COAL } else if y == 2 { low } else { high });
                }
            }
            c.put(at(k), 4, z, st(if k < pull - 1 { ORE_COAL } else { trim }, shape::SLAB));
        }
        j.prop(c, p::SCUTTLE, at(7) as f32 + 0.5, 2.0, z as f32 + 1.5, 3.0);
    } else {
        // no fire and no smoke: a cab behind dark glass, and an arm on the roof
        let at = |k: i32| nose - k;
        for k in 0..pull {
            for q in -1..=1i32 {
                c.put(at(k), 1, z + q, if q == 0 { TREAD_PLATE } else if (1..=2).contains(&k) || k >= pull - 3 { GREEBLE_DARK } else { STEEL_DARK });
            }
            wall(c, at(k), if k == 0 { Some(E) } else if k == pull - 1 { Some(W) } else { None }, k == 3, glass);
        }
        for q in -1..=1i32 {
            c.put(nose, 1, z + q, if q == 0 { STEEL_DARK } else { LAMP });
            c.put(nose, 2, z + q, low);
            c.put(nose, 3, z + q, GLASS_DARK);
            c.put(nose, 4, z + q, st(high, shape::STAIR + W as u16));
            c.put(nose, 5, z + q, AIR);
            if q != 0 {
                c.put(at(2), 2, z + q, low);
                c.put(at(2), 3, z + q, GLASS_DARK);
            }
        }
        step(c, at(3));
        // (what the arm on the roof stands on)
        c.put(at(5), 5, z, roof);
        for (k, y, m) in [(5, 6, shape::POST), (4, 6, shape::BEAM_X), (6, 6, shape::BEAM_X)] {
            c.put(at(k), y, z, st(STEEL_DARK, m));
        }
        c.put(at(1), 2, z, st(GAUGES, shape::PANEL + E as u16));
        j.prop(c, p::STOOL, at(2) as f32 + 0.5, 2.0, z as f32 + 0.5, 1.0);
        c.put(at(5), 4, z, st(LAMP_WARM, shape::CEIL));
    }

    // one long carriage where the plot is short, or two
    let room = nose - pull - tail; // (and one between them for the coupling)
    let cars: &[i32] = &if room >= 15 { vec![(room - 1) / 2; 2] } else { vec![room.min(12)] };
    let mut x1 = nose - pull;
    for (i, n) in cars.iter().enumerate() {
        c.put(x1, 1, z, st(STEEL_DARK, shape::BEAM_X));
        let (a, b) = (x1 - n, x1 - 1);
        for x in a..=b {
            let far = (x - a).min(b - x);
            for q in -1..=1i32 {
                c.put(x, 1, z + q, if q == 0 { floor } else if (1..=2).contains(&far) { GREEBLE_DARK } else { STEEL_DARK });
            }
            let door = x == b - 1 || *n > 7 && x == a + 1;
            wall(c, x, if x == a { Some(W) } else if x == b { Some(E) } else { None }, door, if (x - a) % 3 == 2 { high } else { glass });
            if door {
                step(c, x);
            }
        }
        // a line of something bright under the windows, a light at either end of the ceiling, and seats along the far side
        for x in a + 1..b {
            c.put(x, 5, z, st(trim, shape::SLAB));
        }
        for x in [a + 2, b - 2] {
            c.put(x, 4, z, st(LAMP_WARM, shape::CEIL));
        }
        let seats = (n - 2) / 2;
        for k in 0..seats {
            j.prop(c, seat, a as f32 + 1.0 + (k as f32 + 0.5) * (n - 2) as f32 / seats as f32, 2.0, z as f32 + 1.52, 0.0);
        }
        if i == 0 {
            j.prop(c, p::NEWSPAPER, b as f32 - 0.6, 2.0, z as f32 + 0.5, 1.0);
        }
        x1 = a - 1;
    }
}

/// Decks round a drum, joined by one long ramp that goes round and round, with a bicycle on every hook.
fn bike_tower(j: &mut Job, floors: i32) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let mut c = j.canvas(floors * 4 + 9, 2);
    let s = j.st;
    let dark = s.culture == KURO;
    let (deck, post, glow) = if dark { (CONCRETE_DARK, STEEL_DARK, NEON_BAR_CYAN) } else { (CONCRETE_WHITE, OAK, LAMP_TUBE) };
    let (cx, cz) = ((x0 + x1) as f32 * 0.5, (z0 + z1) as f32 * 0.5);
    let r = ((x1 - x0).min(z1 - z0)) as f32 * 0.5;
    let core = 2.4;
    let top = floors * 4;
    // so far round the drum, 0..1, from the way in
    let round = |x: f32, z: f32| ((x - cx).atan2(-(z - cz)) / std::f32::consts::TAU + 1.0).fract();
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (px, pz) = (x as f32 - cx, z as f32 - cz);
            let d = px.hypot(pz);
            if d > r + 0.4 {
                continue;
            }
            let t = round(x as f32, z as f32);
            c.put(x, 0, z, if d > r - 1.0 { deck } else { PAVER_DARK });
            for f in 0..=floors {
                let y = f * 4;
                if d <= core {
                    // the drum itself, and a lift for whoever cannot face the ramp
                    if f < floors {
                        for k in 1..=4 {
                            c.put(x, y + k, z, if d > core - 1.0 { if t < 0.08 || t > 0.92 { AIR } else { GLASS_DARK } } else { AIR });
                        }
                    }
                    if d < 0.9 {
                        for k in 1..=4 {
                            c.put(x, y + k, z, if f < floors { st(LADDER, S as u16) } else { AIR });
                        }
                    }
                    continue;
                }
                if d < r - 3.4 {
                    // the ramp, half a step at a time
                    if f < floors {
                        let h = (t * 8.0) as i32;
                        let q = y + 1 + h / 2;
                        for k in y + 1..q {
                            c.put(x, k, z, if k + 1 == q { deck } else { AIR });
                        }
                        c.put(x, q, z, if h % 2 == 0 { st(deck, shape::SLAB) } else { deck });
                        for k in q + 1..q + 4 {
                            c.put(x, k, z, AIR);
                        }
                    }
                } else if f > 0 {
                    c.put(x, y, z, if d > r - 0.7 { glow } else { deck });
                    if f <= floors && d > r - 0.7 && f < floors {
                        c.put(x, y + 1, z, st(BARS, shape::PANE));
                    }
                }
            }
        }
    }
    // the frame that holds it all up, leaning in a little toward the top
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * std::f32::consts::TAU;
        for y in 1..=top + 4 {
            let q = r - 0.2 - (y as f32 / (top + 4) as f32).powi(3) * 1.6;
            c.put((cx + a.sin() * q).round() as i32, y, (cz - a.cos() * q).round() as i32, st(post, shape::POST));
        }
    }
    for f in 0..floors {
        for k in 0..16 {
            let a = (k as f32 + 0.5) / 16.0 * std::f32::consts::TAU;
            let (x, z) = (cx + a.sin() * (r - 1.7), cz - a.cos() * (r - 1.7));
            if f == 0 && !(0.12..0.88).contains(&(k as f32 / 16.0)) || !j.r.chance(0.72) {
                continue;
            }
            j.prop(&mut c, p::BICYCLE, x + 0.5, (f * 4 + 1) as f32, z + 0.5, -a);
        }
        let a = (f as f32 * 0.37 + 0.3) * std::f32::consts::TAU;
        c.put((cx + a.sin() * (r - 3.0)).round() as i32, f * 4 + 4, (cz - a.cos() * (r - 3.0)).round() as i32, st(LAMP_TUBE, shape::CEIL));
    }
    // and a hat, so that the saddles stay dry
    for z in z0..=z1 {
        for x in x0..=x1 {
            let d = (x as f32 - cx).hypot(z as f32 - cz);
            if d <= r - 0.6 {
                c.put(x, top + 4 + ((r - d) * 0.45) as i32, z, if dark { STEEL_DARK } else if d < core { GLASS } else { ROOF_WOOD });
            }
        }
    }
    j.entry(&mut c, (x0 + x1) / 2, 0);
    (c, floors, vec![bulk([x0 + 1, 0, z0 + 1], [x1, top + 6, z1], 0.2, deck, post, true)])
}

fn gatehouse(j: &mut Job) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let s = j.st.clone();
    let cx = (x0 + x1) / 2;
    let ys = vec![0, 7, 12, 17];
    let wings = vec![
        Wing { from: 1, ..Wing::new(cx - 3, z0 + 1, cx + 3, z1 - 1, 2, Roof::Crown) },
        Wing { round: s.culture != YUKI, ..Wing::new(x0, z0, cx - 3, z1, 3, if s.culture == GRAU { Roof::Spire } else { Roof::Crown }) },
        Wing { round: s.culture != YUKI, ..Wing::new(cx + 3, z0, x1, z1, 3, if s.culture == GRAU { Roof::Spire } else { Roof::Crown }) },
    ];
    let mut sh = Shell::new(s.clone(), wings, ys, Front::Blank);
    sh.sealed = true;
    sh.back_door = false;
    let (mut c, sh) = shell_out(j, sh, "one:guardpost", "one:guardpost", 30, 4);
    for z in 0..j.d {
        for x in cx - 2..=cx + 2 {
            c.put(x, 0, z, s.path);
            for y in 1..=6 {
                if !full_opaque(c.get(x, y, z)) || (x - cx).abs() <= 2 {
                    c.put(x, y, z, AIR);
                }
            }
        }
        for (x, d) in [(cx - 2, W), (cx + 2, E)] {
            c.put(x, 6, z, st(s.trim_solid(), shape::STAIR_TOP + d as u16));
        }
    }
    // each tower is entered from the passage
    let zm = (z0 + z1) / 2;
    for (x, d) in [(cx - 3, E), (cx + 3, W)] {
        for y in 1..=2 {
            c.put(x, y, zm, st(s.door, d as u16 | if y == 2 { 8 } else { 0 }));
            c.put(x - DIR[d].0, y, zm, AIR);
        }
        let (px, pz) = ((x - DIR[d].0) as f32 + 0.5, zm as f32 + 0.5);
        c.props.retain(|q| q.pos[1] > 3.5 || (q.pos[0] - px).abs() > 0.9 || (q.pos[2] - pz).abs() > 0.9);
    }
    // the portcullis, half raised
    for x in cx - 2..=cx + 2 {
        for y in 5..=6 {
            c.put(x, y, z0 + 2, st(BARS, shape::PANE));
        }
    }
    for x in [cx - 4, cx + 4] {
        j.prop(&mut c, p::BANNER, x as f32 + 0.5, 4.0, z0 as f32 - 0.3, 0.0);
    }
    c.marks.retain(|m| m.kind != MarkKind::Entry);
    j.entry(&mut c, cx, 0);
    let b = bulk_of(&sh);
    (c, 3, b)
}

fn memorial_arch(j: &mut Job) -> Out {
    let (x0, z0, x1, z1) = j.b;
    let s = j.st;
    let h = 17;
    let mut c = j.canvas(h + 8, 2);
    let m = match s.culture { CROWN => LIMESTONE_BRICK, METRO => CONCRETE_WHITE, KURO => STEEL_DARK, OSSU => SANDSTONE_BRICK, GRAU => GOTHIC_BRICK, YUKI => RED_LACQUER, SALT => LIMESTONE_BRICK, _ => STONE_BRICK };
    let t = s.trim_solid();
    let cx = (x0 + x1) / 2;
    c.fill((x0, 0, z0), (x1, 0, z1), s.path);
    c.fill((x0, 1, z0), (x1, h, z1), m);
    for z in z0..=z1 {
        for x in cx - 3..=cx + 3 {
            let a = (x - cx).abs();
            let top = 8 + [3, 3, 2, 0][a as usize];
            for y in 1..=top {
                c.put(x, y, z, AIR);
            }
            if z == z0 || z == z1 {
                c.put(x, top + 1, z, t);
            }
        }
    }
    // paired columns, a cornice, an attic with an inscription
    for x in [x0 + 1, cx - 5, cx + 5, x1 - 1] {
        for y in 1..=11 {
            for z in [z0 - 1, z1 + 1] {
                c.put(x, y, z, if y == 1 || y == 11 { t } else { COLUMN });
            }
        }
    }
    for x in x0 - 1..=x1 + 1 {
        for (z, d) in [(z0 - 1, S), (z1 + 1, N)] {
            for y in [12, h] {
                c.put(x, y, z, st(t, shape::STAIR_TOP + d as u16));
            }
        }
    }
    c.fill((x0 + 1, h + 1, z0 + 1), (x1 - 1, h + 1, z1 - 1), t);
    c.mark(MarkKind::Sign, cx, 14, z0 - 1, N);
    for x in [cx - 5, cx, cx + 5] {
        j.prop(&mut c, p::STATUE, x as f32 + 0.5, (h + 2) as f32, (z0 + z1 + 1) as f32 * 0.5, 0.0);
    }
    for x in x0..=x1 {
        if (x - cx).abs() > 4 {
            j.station(&mut c, ST_BOARD, x, 1, z0 - 1, N);
            break;
        }
    }
    j.entry(&mut c, cx, 0);
    (c, 1, vec![bulk([x0, 0, z0], [cx - 3, h, z1 + 1], 0.0, m, t, false), bulk([cx + 4, 0, z0], [x1 + 1, h, z1 + 1], 0.0, m, t, false), bulk([x0, 11, z0], [x1 + 1, h + 1, z1 + 1], 0.0, m, t, false)])
}

fn wharf(j: &mut Job) -> Out {
    let mut c = j.canvas(14, 8);
    let s = j.st;
    let m = match s.culture { METRO | KURO => CONCRETE, CROWN => STONE_BRICK, _ => s.floor_up };
    // a quay across the front, then fingers out over the water
    for z in 0..j.d {
        for x in 0..j.w {
            let quay = z < 6;
            let finger = x < 4 || x >= j.w - 4;
            if quay || finger {
                c.put(x, 0, z, m);
                if (x % 4 == 0 || x == j.w - 1) && z % 4 == 0 {
                    for y in -7..0 {
                        c.put(x, y, z, st(s.frame, shape::POST));
                    }
                }
            }
        }
    }
    let (w, d) = (j.w as f32, j.d as f32);
    for i in 0..5 {
        let (x, z) = (1.5 + (i % 2) as f32 * 1.3, 2.0 + i as f32 * 0.9);
        j.prop(&mut c, if i % 2 == 0 { p::CRATE_S } else { p::BARREL }, x, 1.0, z, 0.0);
    }
    j.prop(&mut c, p::NET, w - 3.0, 1.0, 3.0, 0.0);
    j.prop(&mut c, p::ANCHOR, w * 0.5, 1.0, 1.5, 0.3);
    j.prop(&mut c, p::BOAT, w * 0.5 - 2.4, 0.4, d * 0.6, 0.0);
    j.prop(&mut c, p::BOAT, w * 0.5 + 2.4, 0.4, d * 0.72, 0.0);
    // a jib crane
    for y in 1..=9 {
        c.put(3, y, 5, s.frame);
    }
    for k in 0..6 {
        c.put(3 + k, 10, 5, st(s.frame, shape::BEAM_X));
    }
    for y in 4..10 {
        c.put(8, y, 5, CHAIN);
    }
    c.put(8, 3, 5, CRATE);
    for z in (2..j.d).step_by(6) {
        for x in [0, j.w - 1] {
            c.put(x, 1, z, st(s.frame, shape::POST));
            c.put(x, 2, z, id(s.lamp));
        }
    }
    j.entry(&mut c, j.w / 2, 0);
    (c, 1, vec![])
}

// ------------------------------------------------------------------ digging

fn mine_head(j: &mut Job) -> Out {
    let s = j.st;
    let (cx, cz) = j.mid();
    let deep = 34;
    let mut c = j.canvas(28, deep + 6);
    let f = if s.culture == METRO || s.culture == KURO || s.tier >= 2 && s.culture == DEEP { STEEL_DARK } else { s.frame };
    j.pave(&mut c, GRAVEL, None);
    // the shaft, with a landing and a gallery at the bottom
    for y in -deep..=0 {
        for a in -2..=2i32 {
            for b in -2..=2i32 {
                let edge = a.abs() == 2 || b.abs() == 2;
                c.put(cx + a, y, cz + b, if edge { if y % 6 == 0 { s.trim_solid() } else { s.wall_solid() } } else { AIR });
            }
        }
        c.put(cx - 1, y, cz - 1, st(LADDER, N as u16));
        if y % 8 == 0 && y < 0 {
            for b in 0..2 {
                c.put(cx + 1, y, cz + b, st(GRATE, shape::SLAB_TOP));
            }
            c.put(cx + 1, y + 2, cz + 1, st(LANTERN, 0));
        }
    }
    for k in 2..j.w / 2 {
        for d in 0..4usize {
            let (dx, dz) = DIR[d];
            for side in -1..=1 {
                for y in 1..=3 {
                    let (x, z) = (cx + dx * k + if dx == 0 { side } else { 0 }, cz + dz * k + if dz == 0 { side } else { 0 });
                    c.put(x, -deep + y, z, AIR);
                }
            }
            let (x, z) = (cx + dx * k, cz + dz * k);
            c.put(x, -deep + 1, z, st(RAIL, (dx != 0) as u16));
            if k % 4 == 0 {
                for side in [-1, 1] {
                    let (x, z) = (x + if dx == 0 { side } else { 0 }, z + if dz == 0 { side } else { 0 });
                    c.put(x, -deep + 1, z, st(s.frame, shape::POST));
                    c.put(x, -deep + 2, z, st(s.frame, shape::POST));
                }
                c.put(x, -deep + 3, z, st(s.frame, if dx == 0 { shape::BEAM_X } else { shape::BEAM_Z }));
            }
        }
    }
    c.fill((cx - 1, -deep, cz - 1), (cx + 1, -deep, cz + 1), s.base);
    // headframe: raked legs, a platform, the winding wheel
    let h = 18;
    for q in [-1, 1] {
        for p in [-1, 1] {
            c.strut((cx + q * 5, 1, cz + p * 4), (cx + q * 2, h, cz + p), f);
        }
    }
    for y in [6, 11] {
        let k = 5 - y / 5;
        for i in -k..=k {
            for z in [cz - k, cz + k] {
                if matches!(c.get(cx + i, y, z), KEEP | AIR) {
                    c.put(cx + i, y, z, st(f, shape::BEAM_X));
                }
            }
        }
    }
    c.fill((cx - 2, h, cz - 2), (cx + 2, h, cz + 2), st(GRATE, shape::SLAB_TOP));
    c.mark(MarkKind::Machine(2), cx, h + 3, cz, N);
    for y in -4..h {
        c.put(cx, y, cz, CHAIN);
    }
    c.put(cx, 1, cz, AIR);
    // sheds and spoil
    let (x0, z1) = (1, j.d - 2);
    c.fill((x0, 0, z1 - 5), (x0 + 6, 0, z1), s.floor_up);
    c.walls((x0, 1, z1 - 5), (x0 + 6, 3, z1), s.wall);
    c.fill((x0 + 1, 1, z1 - 4), (x0 + 5, 3, z1 - 1), AIR);
    for y in 1..=2 {
        c.put(x0 + 3, y, z1 - 5, st(s.door, N as u16 | if y == 2 { 8 } else { 0 }));
    }
    for x in x0 - 1..=x0 + 7 {
        for z in z1 - 6..=z1 + 1 {
            c.put(x, 4, z, st(s.roof, shape::SLAB));
        }
    }
    fit(&mut c, s, "offices", (x0 + 1, z1 - 4, x0 + 5, z1 - 1), 1, 4, j.r);
    for z in 0..j.d {
        if z < cz - 2 {
            c.put(cx + 4, 1, z, st(RAIL, 0));
        }
    }
    let w = j.w as f32;
    j.prop(&mut c, p::ORE_CART, cx as f32 + 4.5, 1.1, 3.0, 0.0);
    j.prop(&mut c, p::ORE_CART, cx as f32 + 4.5, 1.1, 5.0, 0.0);
    j.prop(&mut c, p::LOG_PILE, w - 2.5, 1.0, j.d as f32 - 2.0, 0.0);
    j.entry(&mut c, cx, 0);
    (c, 1, vec![bulk([cx - 5, 0, cz - 4], [cx + 6, h, cz + 5], 0.7, f, f, false), bulk([x0, 0, z1 - 5], [x0 + 7, 5, z1 + 1], 0.0, s.wall, s.roof, true)])
}

fn quarry(j: &mut Job) -> Out {
    let steps = 7;
    let mut c = j.canvas(12, steps * 3 + 4);
    let (w, d) = (j.w, j.d);
    // terraces three deep, each a step in, with a ramp winding down
    for z in 0..d {
        for x in 0..w {
            let e = (x.min(w - 1 - x)).min(z.min(d - 1 - z));
            let k = ((e - 1) / 2).clamp(0, steps);
            let floor = -k * 3;
            for y in floor + 1..=2 {
                c.put(x, y, z, AIR);
            }
            if k > 0 {
                c.put(x, floor, z, if j.r.chance(0.12) { GRAVEL } else { [STONE, GRANITE, LIMESTONE][(k % 3) as usize] });
            }
        }
    }
    for k in 0..steps {
        // each ramp hugs one side
        let i = 1 + k * 2;
        for a in 0..6 {
            let (x, z) = match k % 4 { 0 => (i + 4 + a, i + 1), 1 => (w - 2 - i, i + 4 + a), 2 => (w - 6 - i - a, d - 2 - i), _ => (i + 1, d - 6 - i - a) };
            let y = -k * 3 - a / 2;
            if a / 2 < 3 {
                c.put(x, y, z, if a % 2 == 0 { STONE } else { st(STONE, shape::SLAB) });
                c.put(x, y - 1, z, STONE);
                c.put(x, y - 2, z, STONE);
            }
        }
    }
    j.prop(&mut c, p::CART, 3.0, 1.0, 1.5, 1.0);
    j.prop(&mut c, p::BARROW, 6.0, 1.0, 1.5, 1.2);
    let f = j.st.frame;
    for y in 1..=8 {
        c.put(w - 2, y, 1, f);
    }
    for k in 0..6 {
        c.put(w - 2 - k, 9, 1, st(f, shape::BEAM_X));
    }
    for y in 3..9 {
        c.put(w - 7, y, 1, CHAIN);
    }
    j.entry(&mut c, w / 2, 0);
    (c, 1, vec![])
}

// ------------------------------------------------------------------ megastructures

fn keep(j: &mut Job) -> Out {
    let s = j.st.clone();
    let (w, d) = (j.w, j.d);
    let (cx, cz) = j.mid();
    let mut ys = vec![3, 13];
    for f in 1..12 {
        ys.push(ys[f] + 6);
    }
    let sq = |r: i32, from: i32, to: i32, roof: Roof| Wing { from, ..Wing::new(cx - r, cz - r, cx + r, cz + r, to, roof) };
    let mut wings = vec![sq(19, 0, 3, Roof::Crown), sq(14, 3, 6, Roof::Crown), sq(8, 6, 10, Roof::Crown), sq(5, 10, 12, Roof::Spire)];
    for (q, p) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        let tower = |r: i32, h: i32, to: i32| Wing::new(cx + q * r - h, cz + p * r - h, cx + q * r + h, cz + p * r + h, to, Roof::Spire);
        wings.push(tower(19, 4, 5));
        wings.push(Wing { from: 3, ..tower(14, 3, 8) });
        wings.push(Wing { from: 6, ..tower(8, 2, 11) });
    }
    // chapel and great hall shoulder the keep east and west; a porch faces the gate
    wings.push(Wing::new(cx - 27, cz - 7, cx - 18, cz + 7, 2, Roof::Steep));
    wings.push(Wing::new(cx + 18, cz - 7, cx + 27, cz + 7, 2, Roof::Steep));
    wings.push(Wing::new(cx - 6, cz - 24, cx + 6, cz - 18, 2, Roof::Steep));
    let mut sh = Shell::new(s.clone(), wings, ys.clone(), Front::Grand);
    sh.special_glass = Some(STAINED);
    sh.back_door = false;
    let top = ys[12];
    let mut c = Canvas::new(w, d, top + 34, 14);
    // rock under everything
    for z in 0..d {
        for x in 0..w {
            c.put(x, 0, z, STONE_BRICK);
            for y in -13..0 {
                if x < 5 || z < 5 || x >= w - 5 || z >= d - 5 {
                    c.put(x, y, z, if (x + z + y) % 7 == 0 { GRANITE } else { STONE });
                }
            }
        }
    }
    super::shell::raise(&mut c, &mut sh, j.r);
    rooms::furnish(&mut c, &sh, "split:throne/9,guild/5,library/5,armoury/3,chapel/5,kitchen/3", "split:bedroom/6,study/4,gallery/5,barracks/5,council/5", j.r);
    curtain_wall(&mut c, &s, j, 12);
    let (tx, tz) = (cx as f32 + 0.5, cz as f32);
    j.prop(&mut c, p::TOWER_CLOCK, tx, (ys[8] + 2) as f32, tz - 8.12, 0.0);
    let b = {
        let mut b = bulk_of(&sh);
        b.push(bulk([2, 0, 2], [w - 2, 12, 6], 0.0, s.wall, s.trim, false));
        b.push(bulk([2, 0, d - 6], [w - 2, 12, d - 2], 0.0, s.wall, s.trim, false));
        b.push(bulk([2, 0, 2], [6, 12, d - 2], 0.0, s.wall, s.trim, false));
        b.push(bulk([w - 6, 0, 2], [w - 2, 12, d - 2], 0.0, s.wall, s.trim, false));
        for (x, z) in [(1, 1), (w - 9, 1), (1, d - 9), (w - 9, d - 9)] {
            b.push(bulk([x, 0, z], [x + 8, 18, z + 8], 0.0, s.wall, s.trim, true));
            b.push(bulk([x - 1, 18, z - 1], [x + 9, 34, z + 9], 1.0, s.roof, s.roof, false));
        }
        b
    };
    (c, 12, b)
}

/// A walled court: wall-walk, battlements, corner towers and a gate.
fn curtain_wall(c: &mut Canvas, s: &Style, j: &mut Job, h: i32) {
    let (w, d) = (j.w, j.d);
    let m = s.wall_solid();
    let on = |x: i32, z: i32| {
        let e = (x - 2).min(w - 3 - x).min((z - 2).min(d - 3 - z));
        (0..4).contains(&e).then_some(e)
    };
    let cx = w / 2;
    for z in 0..d {
        for x in 0..w {
            let Some(e) = on(x, z) else { continue };
            let gate = z < 7 && (x - cx).abs() <= 3;
            for y in 0..h {
                c.put(x, y, z, if gate && (1..8).contains(&y) { AIR } else if y == h - 1 { s.trim_solid() } else { m });
            }
            if e == 0 {
                c.put(x, h, z, m);
                if (x + z) % 2 == 0 {
                    c.put(x, h + 1, z, m);
                }
            } else if e == 3 {
                c.put(x, h, z, st(m, shape::WALL));
            }
            // buttresses outside
            if e == 0 && (x + z) % 7 == 0 && !gate {
                let (ox, oz) = if x == 2 { (-1, 0) } else if x == w - 3 { (1, 0) } else if z == 2 { (0, -1) } else { (0, 1) };
                for y in 0..h - 3 {
                    c.put(x + ox, y, z + oz, m);
                }
                c.put(x + ox, h - 3, z + oz, st(m, shape::SLAB));
            }
        }
    }
    for (x, z) in [(5, 5), (w - 6, 5), (5, d - 6), (w - 6, d - 6), (cx - 6, 4), (cx + 6, 4)] {
        let r = 4.3;
        for y in 0..h + 6 {
            for a in -5..=5i32 {
                for b in -5..=5i32 {
                    let q = (a as f32).hypot(b as f32);
                    if q <= r {
                        let shell = q > r - 1.4;
                        let passage = (h..h + 3).contains(&y) && (a == 0 || b == 0);
                        c.put(x + a, y, z + b, if shell && !passage { m } else if y % 6 == 0 && !(a == 1 && b == 1) { s.floor_up } else { AIR });
                    }
                }
            }
            c.put(x + 1, y, z + 1, st(LADDER, E as u16));
        }
        c.turn(x as f32, h + 6, z as f32, 1, 1.0, |_| 5.2, s.trim_solid(), None);
        c.turn(x as f32, h + 7, z as f32, 15, 1.0, |y| 5.0 * (1.0 - y / 15.5), s.roof, Some(st(s.trim_solid(), shape::THIN)));
    }
    // steps up to the wall-walk, inside the gate
    for k in 0..h {
        for a in 0..2 {
            c.put(cx + 12 + k, k + 1, 6 + a, st(s.stair, shape::STAIR + E as u16));
            for y in 1..=k {
                c.put(cx + 12 + k, y, 6 + a, m);
            }
        }
    }
    for z in 0..12 {
        for x in cx - 3..=cx + 3 {
            c.put(x, 0, z, s.path);
        }
    }
    for x in cx - 3..=cx + 3 {
        c.put(x, 7, 3, st(BARS, shape::PANE));
        c.put(x, 6, 3, st(BARS, shape::PANE));
    }
    j.entry(c, cx, 0);
    for x in [cx - 9, cx + 9] {
        j.prop(c, p::BRAZIER, x as f32 + 0.5, 1.0, 9.5, 0.0);
    }
}

fn dome(j: &mut Job) -> Out {
    let mut s = j.st.clone();
    s.roof = ROOF_COPPER;
    let (cx, cz) = j.mid();
    let ys = vec![4, 14, 21, 28, 34];
    let round = |r: i32, from: i32, to: i32, roof: Roof| Wing { from, round: true, ..Wing::new(cx - r, cz - r, cx + r, cz + r, to, roof) };
    let mut wings = vec![Wing::new(5, 9, j.w - 6, j.d - 10, 2, Roof::Flat), round(18, 0, 3, Roof::None), round(17, 3, 4, Roof::Dome)];
    for (x, z) in [(3, 6), (j.w - 14, 6), (3, j.d - 17), (j.w - 14, j.d - 17)] {
        wings.push(Wing::new(x, z, x + 10, z + 10, 3, Roof::Dome));
    }
    let mut sh = Shell::new(s.clone(), wings, ys.clone(), Front::Grand);
    sh.back_door = false;
    let mut c = Canvas::new(j.w, j.d, ys[4] + 44, 6);
    super::shell::raise(&mut c, &mut sh, j.r);
    rooms::furnish(&mut c, &sh, "split:lobby/5,offices/5,library/5,gallery/5,council/5", "hall:hall;office", j.r);
    // the chamber: one great round room, open to the dome
    let r = 16.0;
    for z in 0..j.d {
        for x in 0..j.w {
            let q = (x as f32 - cx as f32).hypot(z as f32 - cz as f32);
            if q > r + 0.5 {
                continue;
            }
            for y in ys[0] + 1..ys[4] + 1 {
                c.put(x, y, z, AIR);
            }
            c.put(x, ys[0], z, if (q as i32) % 4 == 0 { BLACK_MARBLE } else { MARBLE });
            // tiers of benches facing the middle, broken by an aisle toward the doors
            let aisle = (x - cx).abs() <= 1;
            if q > 7.0 && !aisle {
                let t = ((q - 7.0) / 2.0) as i32;
                let up = if (x - cx).abs() > (z - cz).abs() { if x > cx { E } else { W } } else if z > cz { S } else { N };
                for k in 1..=t {
                    c.put(x, ys[0] + k, z, s.floor_up);
                }
                c.put(x, ys[0] + t + 1, z, st(PANEL_DARK, shape::STAIR + up as u16));
            }
        }
    }
    for y in ys[0] + 1..=ys[0] + 5 {
        for a in -1..=1 {
            for z in [cz - 17, cz - 16] {
                c.put(cx + a, y, z, AIR);
            }
        }
    }
    c.fill((cx - 2, ys[0] + 1, cz - 1), (cx + 2, ys[0] + 1, cz + 2), st(CARPET_RED, 0));
    j.station(&mut c, ST_LECTERN, cx, ys[0] + 2, cz, N);
    c.mark(MarkKind::Focus, cx, ys[0] + 2, cz - 1, N);
    c.rooms.push(Room { kind: "council", x0: cx - 15, z0: cz - 15, x1: cx + 15, z1: cz + 15, y: ys[0] + 1, unit: 0 });
    for i in 0..12 {
        let a = i as f32 * 0.5236;
        let (x, z) = (cx as f32 + 0.5 + a.cos() * 15.2, cz as f32 + 0.5 + a.sin() * 15.2);
        j.prop(&mut c, p::BANNER, x, (ys[2]) as f32, z, 1.0 - a / 1.571);
    }
    j.prop(&mut c, p::CHANDELIER, cx as f32 + 0.5, (ys[3] + 2) as f32, cz as f32 + 0.5, 0.0);
    // processional steps
    for z in 0..9 {
        for x in cx - 11..=cx + 11 {
            let y = (z - 3).clamp(0, 4);
            if (x - cx).abs() > 6 && c.get(x, 1, z) != KEEP {
                continue;
            }
            for k in 0..y {
                c.put(x, k, z, s.base);
            }
            c.put(x, y, z, if z > 3 && z < 8 { st(s.trim_solid(), shape::STAIR + S as u16) } else { s.path });
        }
    }
    j.entry(&mut c, cx, 1);
    let b = bulk_of(&sh);
    (c, 4, b)
}

fn spire(j: &mut Job) -> Out {
    let mut s = j.st.clone();
    let kuro = s.culture == KURO;
    s.win = Win::Curtain;
    s.upper = if kuro { GLASS_DARK } else { CURTAIN_WALL };
    let (cx, cz) = j.mid();
    let n = 30usize;
    let mut ys = vec![1, 11, 17, 23];
    for f in 3..n {
        ys.push(ys[f] + 4);
    }
    let oct = |r: i32, from: i32, to: i32| Wing { from, cut: r / 2, ..Wing::new(cx - r, cz - r, cx + r, cz + r, to, Roof::Flat) };
    let wings = vec![oct(25, 0, 3), oct(16, 3, 13), oct(13, 13, 22), oct(9, 22, 28), oct(5, 28, 30)];
    let mut sh = Shell::new(s.clone(), wings, ys.clone(), Front::Grand);
    sh.back_door = false;
    let top = ys[n];
    let mut c = Canvas::new(j.w, j.d, top + 34, 6);
    super::shell::raise(&mut c, &mut sh, j.r);
    rooms::furnish(&mut c, &sh, "split:lobby/9,cafe/5,mart/5,offices/5", "hall:hall;office", j.r);
    // light bars running the full height, bands at the setbacks
    let bar = if kuro { [NEON_BAR_VIOLET, NEON_BAR_CYAN] } else { [LAMP_TUBE, STEEL] };
    for (r, a, b) in [(16, ys[3], ys[13]), (13, ys[13], ys[22]), (9, ys[22], ys[28])] {
        for y in a + 1..b {
            for (x, z, d) in [(cx, cz - r - 1, S), (cx, cz + r + 1, N), (cx - r - 1, cz, E), (cx + r + 1, cz, W)] {
                for k in [-r / 3, r / 3] {
                    let (x, z) = if d % 2 == 0 { (x + k, z) } else { (x, z + k) };
                    c.put(x, y, z, st(bar[(y / 40 % 2) as usize], shape::PANEL + d as u16));
                }
            }
        }
    }
    // gardens where the tower steps back
    for (f, r0, r1) in [(3usize, 17, 24), (13, 14, 15), (22, 10, 12)] {
        let y = ys[f] + 1;
        for z in cz - r1..=cz + r1 {
            for x in cx - r1..=cx + r1 {
                let e = (x - cx).abs().max((z - cz).abs());
                if e > r0 && e < r1 && sh.mask(f as i32 - 1, x, z) && !sh.mask(f as i32, x, z) && matches!(c.get(x, y, z), KEEP | AIR) {
                    c.put(x, y - 1, z, GRASS);
                    if (x * 7 + z * 13) % 11 == 0 {
                        c.put(x, y, z, HEDGE);
                    } else if (x * 5 + z * 3) % 7 == 0 {
                        c.put(x, y, z, [LAVENDER, TULIP, DAISY][((x + z) % 3).unsigned_abs() as usize]);
                    }
                }
            }
        }
        if f == 3 {
            for (a, b) in [(-20, -20), (20, -20), (-20, 20), (20, 20), (-21, 0), (21, 0), (0, 21)] {
                let (x, z) = (cx + a, cz + b);
                if sh.mask(2, x, z) {
                    let seed = j.r.next_u64();
                    flora::grow(if kuro { Tree::Cherry } else { Tree::Birch }, seed, false, &mut |dx, dy, dz, v| {
                        if matches!(c.get(x + dx, y + dy, z + dz), KEEP | AIR) {
                            c.put(x + dx, y + dy, z + dz, v);
                        }
                    });
                }
            }
        }
    }
    // the crown: a ring, a beacon, a needle
    for i in 0..64 {
        let a = i as f32 * std::f32::consts::TAU / 64.0;
        let (x, z) = ((cx as f32 + a.cos() * 9.0).round() as i32, (cz as f32 + a.sin() * 9.0).round() as i32);
        c.put(x, top + 3, z, if kuro { NEON_BAR_CYAN } else { STEEL });
        if i % 16 == 0 {
            c.line((x, top + 3, z), (cx, top + 2, cz), st(STEEL_DARK, shape::CUBE));
        }
    }
    for y in top + 1..top + 28 {
        let k = if y < top + 10 { STEEL_DARK } else { st(STEEL, shape::POST) };
        c.put(cx, y, cz, k);
    }
    for y in [top + 28, top + 18] {
        c.put(cx, y, cz, NEON_RED);
    }
    if kuro {
        // display walls on the podium
        for x in cx - 8..=cx + 8 {
            for y in ys[1] + 3..ys[2] + 4 {
                c.put(x, y, cz - 26, if (x + y) % 9 == 0 { CIRCUIT } else { SCREEN });
            }
        }
    }
    let b = bulk_of(&sh);
    (c, n as i32, b)
}

fn great_hall(j: &mut Job) -> Out {
    let s = j.st.clone();
    let (w, d) = (j.w, j.d);
    let cx = w / 2;
    let (x0, x1, z0, z1) = (5, w - 6, 8, d - 8);
    let mut c = Canvas::new(w, d, 56, 4);
    let eave = 7;
    let half = (x1 - x0) / 2;
    c.fill((x0, 0, z0), (x1, 0, z1), s.floor_up);
    for x in x0..=x1 {
        for z in z0..=z1 {
            for y in 1..46 {
                c.put(x, y, z, AIR);
            }
            if (x - cx).abs() <= 2 {
                c.put(x, 0, z, STONE_BRICK);
            }
        }
    }
    // low side walls with a roof that climbs like a hillside
    for z in z0..=z1 {
        for x in [x0, x1] {
            for y in 1..=eave {
                let win = z % 5 == 2 && (3..=5).contains(&y);
                c.put(x, y, z, if win { s.glass } else if z % 5 == 0 { s.frame } else if y == 1 { s.base } else { s.upper });
            }
        }
    }
    let rise = |t: i32| -> i32 { t + t * t / 26 };
    for z in z0 - 3..=z1 + 3 {
        for t in -2..=half {
            let (lo, hi) = (eave + 1 + rise(t.max(0)) + t.min(0), eave + 1 + rise(t.max(0) + 1) + t.min(0) + if t < 0 { 0 } else { -1 });
            for (x, up) in [(x0 + t, E), (x1 - t, W)] {
                for y in lo..hi {
                    c.put(x, y, z, s.roof);
                }
                c.put(x, hi.max(lo), z, st(s.roof, shape::STAIR + up as u16));
            }
        }
    }
    // gable ends: timber and glass, with crossed beams breaking the ridge
    for z in [z0, z1] {
        for x in x0..=x1 {
            let t = (x - x0).min(x1 - x);
            let top = eave + rise(t);
            for y in 1..=top {
                let frame = (x - cx) % 5 == 0 || y % 6 == 0;
                let lit = y > 9 && y % 6 != 0 && (x - cx).abs() < half - 5 && (x - cx).abs() % 5 != 0;
                c.put(x, y, z, if frame { s.frame } else if lit { LATTICE } else if y == 1 { s.base } else { s.gable });
            }
        }
    }
    let ridge = eave + 1 + rise(half);
    for z in [z0 - 3, z1 + 3] {
        for q in [-1, 1] {
            c.strut((cx + q * 6, ridge - 7, z), (cx - q * 4, ridge + 5, z), s.frame);
        }
    }
    for z in z0 - 3..=z1 + 3 {
        c.put(cx, ridge + 1, z, st(s.frame, shape::BEAM_Z));
    }
    // two ranks of pillars, tie beams, lanterns
    for z in (z0 + 5..z1 - 3).step_by(6) {
        for q in [-1, 1] {
            let x = cx + q * 7;
            for y in 1..=22 {
                c.put(x, y, z, s.frame);
            }
            c.strut((x, 18, z), (cx + q * 2, 23, z), s.frame);
            c.strut((x, 14, z), (cx + q * 12, 17, z), s.frame);
        }
        for x in cx - 7..=cx + 7 {
            c.put(x, 13, z, st(s.frame, shape::BEAM_X));
        }
        for q in [-4, 4] {
            c.put(cx + q, 12, z, st(LANTERN, 1));
        }
    }
    // hearth trench down the middle, and a high table
    for z in (z0 + 8..z1 - 14).step_by(9) {
        for a in 0..5 {
            c.put(cx, 0, z + a, EMBER);
            for q in [-1, 1] {
                c.put(cx + q, 1, z + a, st(COBBLE, shape::SLAB));
            }
        }
        c.mark(MarkKind::Smoke, cx, ridge + 2, z + 2, 0);
    }
    for z in z1 - 9..z1 {
        for x in cx - 9..=cx + 9 {
            c.put(x, 1, z, if z == z1 - 9 { st(s.floor_up, shape::STAIR + S as u16) } else { s.floor_up });
        }
    }
    j.prop(&mut c, p::THRONE, cx as f32 + 0.5, 2.0, z1 as f32 - 1.6, 0.0);
    c.mark(MarkKind::Focus, cx, 2, z1 - 5, N);
    for q in [-1.0, 1.0] {
        for i in 0..6 {
            let z = z0 as f32 + 8.0 + i as f32 * 6.0;
            let x = cx as f32 + 0.5 + q * 4.6;
            j.prop(&mut c, p::LONG_TABLE, x, 1.0, z, 1.0);
            for (dx, f) in [(-1.0, 1.0), (1.0, 3.0)] {
                for dz in [-0.5, 0.6] {
                    j.prop(&mut c, p::CHAIR, x + dx, 1.0, z + dz, f);
                }
            }
            for k in 0..3 {
                let t = [p::MEAL, p::TANKARD, p::BREAD, p::CANDLES][(i + k) % 4];
                j.prop(&mut c, t, x + (k as f32 - 1.0) * 0.2, 1.8, z + (k as f32 - 1.0) * 0.6, k as f32);
            }
        }
        for i in 0..5 {
            let z = z0 as f32 + 6.0 + i as f32 * 9.0;
            j.prop(&mut c, p::BANNER, cx as f32 + 0.5 + q * 7.0, 5.0, z + 5.6, 0.0);
        }
    }
    fit(&mut c, &s, "scullery", (x0 + 1, z1 - 8, cx - 10, z1 - 1), 1, 6, j.r);
    fit(&mut c, &s, "cellar", (cx + 10, z1 - 8, x1 - 1, z1 - 1), 1, 6, j.r);
    c.rooms.push(Room { kind: "guild", x0: x0 + 1, z0: z0 + 1, x1: x1 - 1, z1: z1 - 10, y: 1, unit: 0 });
    // doors tall enough for a harvest cart
    for x in cx - 2..=cx + 2 {
        for y in 1..=6 {
            c.put(x, y, z0, AIR);
        }
        c.put(x, 7, z0, s.trim_solid());
    }
    for x in cx - 3..=cx + 3 {
        for z in 0..z0 {
            c.put(x, 0, z, s.path);
        }
    }
    for x in [cx - 5, cx + 5] {
        j.prop(&mut c, p::BRAZIER, x as f32 + 0.5, 1.0, z0 as f32 - 2.0, 0.0);
    }
    j.entry(&mut c, cx, z0 - 1);
    (c, 1, vec![bulk([x0, 0, z0], [x1 + 1, eave + 1, z1 + 1], 0.0, s.upper, s.roof, true), bulk([x0 - 2, eave, z0 - 3], [x1 + 3, ridge + 1, z1 + 4], 0.82, s.roof, s.roof, false)])
}

fn mountain_temple(j: &mut Job) -> Out {
    let s = j.st.clone();
    let (w, d) = (j.w, j.d);
    let cx = w / 2;
    let mut c = Canvas::new(w, d, 78, 6);
    // three terraces of dressed stone, each with a flight up the middle
    let terraces = [(2, 14, 4), (6, 24, 8), (10, 34, 12)];
    let mut floor_at = vec![0; (w * d) as usize];
    for (i, (e, z0, h)) in terraces.iter().enumerate() {
        for z in *z0..d - e / 2 {
            for x in *e..w - e {
                floor_at[(z * w + x) as usize] = *h;
                let edge = x == *e || x == w - e - 1 || z == *z0;
                for y in 0..*h {
                    c.put(x, y, z, if edge { STONE_BRICK } else { s.base });
                }
                c.put(x, *h, z, if edge { s.trim_solid() } else { GRAVEL });
                for y in h + 1..h + 4 {
                    c.put(x, y, z, AIR);
                }
                if edge && (x - cx).abs() > 5 {
                    c.put(x, h + 1, z, s.fence);
                }
            }
        }
        let base = if i == 0 { 0 } else { terraces[i - 1].2 };
        for k in 0..4 {
            for x in cx - 4..=cx + 4 {
                let z = z0 - 4 + k;
                c.put(x, base + 1 + k, z, st(STONE_BRICK, shape::STAIR + S as u16));
                for y in base..=base + k {
                    c.put(x, y, z, STONE_BRICK);
                }
            }
        }
        for x in [cx - 6, cx + 6] {
            c.put(x, h + 1, z0 + 1, st(STONE_BRICK, shape::WALL));
            c.put(x, h + 2, z0 + 1, PAPER_LANTERN);
        }
    }
    // the great hall on the top terrace: two roofs, one over the other
    let y0 = 12;
    let sub = |c: &mut Canvas, j: &mut Job, x0: i32, z0: i32, x1: i32, z1: i32, y0: i32, storeys: &[i32], inset: i32, ground: &str| -> Vec<Bulk> {
        let mut ys = vec![y0 + 1];
        for h in storeys {
            ys.push(ys[ys.len() - 1] + h);
        }
        let n = storeys.len() as i32;
        let mut wings = vec![];
        for f in 0..n {
            let i = f * inset;
            wings.push(Wing { from: f, ..Wing::new(x0 + i, z0 + i, x1 - i, z1 - i, f + 1, Roof::Swept) });
        }
        let mut sh = Shell::new(s.clone(), wings, ys, Front::Grand);
        sh.back_door = false;
        super::shell::raise(c, &mut sh, j.r);
        rooms::furnish(c, &sh, ground, "one:study", j.r);
        bulk_of(&sh)
    };
    let mut b = vec![bulk([2, 0, 14], [w - 2, 4, d - 1], 0.0, STONE_BRICK, GRAVEL, false), bulk([6, 0, 24], [w - 6, 8, d - 3], 0.0, STONE_BRICK, GRAVEL, false), bulk([10, 0, 34], [w - 10, 12, d - 5], 0.0, STONE_BRICK, GRAVEL, false)];
    b.extend(sub(&mut c, j, cx - 15, 42, cx + 15, 62, y0, &[10, 7], 4, "one:temple"));
    b.extend(sub(&mut c, j, 9, 28, 17, 36, 8, &[5, 5, 5, 5, 5], 0, "one:shrine"));
    // bell pavilion opposite the pagoda
    let (bx, bz) = (w - 13, 30);
    for (a, q) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        for y in 9..=14 {
            c.put(bx + a, y, bz + q, s.frame);
        }
    }
    c.turn(bx as f32, 15, bz as f32, 5, 0.0, |y| 5.4 * (1.0 - y / 5.6), s.roof, Some(st(GOLD, shape::THIN)));
    j.prop(&mut c, p::BELL, bx as f32 + 0.5, 12.0, bz as f32 + 0.5, 0.0);
    // the gate below, and trees along the climb
    for q in [-1, 1] {
        for y in 1..=9 {
            c.put(cx + q * 5, y, 4, RED_LACQUER);
        }
    }
    for x in cx - 8..=cx + 8 {
        c.put(x, 10, 4, RED_LACQUER);
        c.put(x, 11, 4, st(s.roof, if (x - cx).abs() == 8 { shape::CUBE } else { shape::SLAB }));
        if (x - cx).abs() < 5 {
            c.put(x, 7, 4, st(RED_LACQUER, shape::BEAM_X));
        }
    }
    for (x, z) in [(6, 18), (w - 8, 18), (12, 26), (w - 20, 27), (14, 40), (w - 15, 40), (6, 6), (w - 7, 6)] {
        let y = floor_at[(z * w + x) as usize];
        let seed = j.r.next_u64();
        flora::grow(if j.r.chance(0.7) { Tree::Cherry } else { Tree::Spruce }, seed, false, &mut |dx, dy, dz, v| {
            if matches!(c.get(x + dx, y + 1 + dy, z + dz), KEEP | AIR) {
                c.put(x + dx, y + 1 + dy, z + dz, v);
            }
        });
    }
    for z in 0..10 {
        for x in cx - 3..=cx + 3 {
            c.put(x, 0, z, STONE_BRICK);
        }
    }
    c.marks.retain(|m| m.kind != MarkKind::Entry);
    j.entry(&mut c, cx, 1);
    (c, 2, b)
}

fn pit(j: &mut Job) -> Out {
    let s = j.st.clone();
    let (w, d) = (j.w, j.d);
    let (cx, cz) = j.mid();
    let deep = 46;
    let mut c = Canvas::new(w, d, 50, deep + 8);
    let r0 = 30.0f32;
    let m = s.wall_solid();
    j.pave(&mut c, PAVER_DARK, None);
    for z in 0..d {
        for x in 0..w {
            let (dx, dz) = (x as f32 - cx as f32, z as f32 - cz as f32);
            let q = dx.hypot(dz);
            if q > r0 + 1.0 {
                continue;
            }
            // a helical road, once round for every twenty-four metres down
            let turn = (dz.atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0);
            for y in -deep..=0 {
                let r = r0 - 0.10 * (-y) as f32;
                if q > r + 1.0 {
                    continue;
                }
                let rim = q > r - 0.4;
                c.put(x, y, z, if rim { if y % 8 == 0 { COPPER } else { m } } else { AIR });
                if !rim && q > r - 5.4 {
                    for t in 0..3 {
                        let road = -((t as f32 + turn) * 24.0);
                        let ry = road.floor() as i32;
                        if y == ry {
                            let frac = road - ry as f32;
                            c.put(x, y, z, if frac > 0.5 { STEEL_DARK } else { st(STEEL_DARK, shape::SLAB) });
                            if q < r - 4.5 {
                                c.put(x, y + 1, z, st(BARS, shape::PANE));
                            }
                        } else if y == ry - 1 {
                            c.put(x, y, z, if q > r - 1.6 { m } else { st(s.frame, shape::SLAB_TOP) });
                        }
                    }
                }
            }
            if q <= r0 - 5.0 {
                c.put(x, -deep, z, if (x + z) % 5 == 0 { ORE_COPPER } else { DEEP_COBBLE });
            }
        }
    }
    // doorways into the rock, lit, with something behind each
    let shops = ["tavern", "smithy", "barracks", "general", "offices", "foundry", "chapel", "store", "armoury"];
    for (i, k) in shops.iter().enumerate() {
        let turn = i as f32 / shops.len() as f32 * 1.7 + 0.12;
        let y = -(turn * 24.0).floor() as i32 - 1;
        let a = turn.fract() * std::f32::consts::TAU;
        let r = r0 - 0.10 * (-y) as f32;
        let (ux, uz) = (a.cos(), a.sin());
        let d4 = if ux.abs() > uz.abs() { if ux > 0.0 { E } else { W } } else if uz > 0.0 { S } else { N };
        let (dx, dz) = DIR[d4];
        let (px, pz) = ((cx as f32 + ux * r) as i32, (cz as f32 + uz * r) as i32);
        let (mx, mz) = (px + dx * 5, pz + dz * 5);
        c.fill((mx - 4, y, mz - 4), (mx + 4, y + 5, mz + 4), m);
        c.fill((mx - 3, y + 1, mz - 3), (mx + 3, y + 4, mz + 3), AIR);
        c.fill((mx - 3, y, mz - 3), (mx + 3, y, mz + 3), s.floor);
        for t in 0..4 {
            for side in -1..=1 {
                for h in 1..=3 {
                    let (x, z) = (px - dx + dx * t + if dx == 0 { side } else { 0 }, pz - dz + dz * t + if dz == 0 { side } else { 0 });
                    c.put(x, y + h, z, AIR);
                }
            }
        }
        fit(&mut c, &s, k, (mx - 3, mz - 3, mx + 3, mz + 3), y + 1, y + 5, j.r);
        c.put(px, y + 4, pz, LAMP_WARM);
    }
    // the headframe straddles the mouth
    let h = 34;
    for q in [-1, 1] {
        for p in [-1, 1] {
            for k in 0..3 {
                c.strut((cx + q * 27, 1 + k, cz + p * 18), (cx + q * 5, h - 2 + k, cz + p * 4), STEEL_DARK);
            }
        }
        for y in [10, 18, 26] {
            let k = 27 - y * 22 / 34;
            let kz = 18 - y * 14 / 34;
            c.line((cx - k, y, cz + q * kz), (cx + k, y, cz + q * kz), RUST_PLATE);
            c.line((cx + q * k, y, cz - kz), (cx + q * k, y, cz + kz), RUST_PLATE);
        }
    }
    c.fill((cx - 6, h, cz - 5), (cx + 6, h, cz + 5), STEEL);
    c.walls((cx - 6, h + 1, cz - 5), (cx + 6, h + 4, cz + 5), CORRUGATED);
    for x in (cx - 5..=cx + 5).step_by(2) {
        c.put(x, h + 3, cz - 5, LAMP_WARM);
        c.put(x, h + 3, cz + 5, LAMP_WARM);
    }
    c.fill((cx - 7, h + 5, cz - 6), (cx + 7, h + 5, cz + 6), st(s.roof, shape::SLAB));
    c.mark(MarkKind::Machine(2), cx, h + 9, cz, E);
    c.mark(MarkKind::Machine(10), cx, h - 1, cz, N);
    // engine houses and stacks at the four corners
    for (i, (x, z)) in [(2, 2), (w - 12, 2), (2, d - 12), (w - 12, d - 12)].into_iter().enumerate() {
        c.fill((x, 0, z), (x + 9, 0, z + 9), s.base);
        c.walls((x, 1, z), (x + 9, 7, z + 9), s.wall);
        c.fill((x + 1, 1, z + 1), (x + 8, 7, z + 8), AIR);
        c.fill((x - 1, 8, z - 1), (x + 10, 8, z + 10), s.roof);
        for y in 3..=5 {
            for k in [2, 3, 6, 7] {
                c.put(x + k, y, z, s.glass);
                c.put(x + k, y, z + 9, s.glass);
            }
        }
        let side = if z < cz { z + 9 } else { z };
        for y in 1..=3 {
            for k in 4..=5 {
                c.put(x + k, y, side, AIR);
            }
        }
        c.turn(x as f32 + 7.0, 9, z as f32 + 5.0, 18, 1.0, |y| 1.8 - y * 0.02, DARK_BRICK, None);
        c.mark(MarkKind::Smoke, x + 7, 28, z + 5, 0);
        fit(&mut c, &s, ["boiler", "foundry", "control", "warehouse"][i], (x + 1, z + 1, x + 8, z + 8), 1, 8, j.r);
    }
    j.entry(&mut c, cx, 0);
    let mut b = vec![bulk([cx - 14, 0, cz - 9], [cx + 15, h, cz + 10], 0.6, STEEL_DARK, STEEL, false), bulk([cx - 7, h, cz - 6], [cx + 8, h + 6, cz + 7], 0.0, CORRUGATED, s.roof, true)];
    for (x, z) in [(2, 2), (w - 12, 2), (2, d - 12), (w - 12, d - 12)] {
        b.push(bulk([x, 0, z], [x + 10, 9, z + 10], 0.0, s.wall, s.roof, true));
        b.push(bulk([x + 5, 9, z + 3], [x + 9, 27, z + 7], 0.1, DARK_BRICK, DARK_BRICK, false));
    }
    (c, 1, b)
}

fn hulk(j: &mut Job) -> Out {
    let s = j.st.clone();
    let (w, d) = (j.w, j.d);
    let cx = w as f32 * 0.5 - 0.5;
    let mut c = Canvas::new(w, d, 66, 8);
    let (bow, stern) = (6, d - 6);
    let len = (stern - bow) as f32;
    // hull lines: fine at the bow, full amidships, square at the stern
    let half = |z: i32, y: i32| -> f32 {
        let t = (z - bow) as f32 / len;
        let plan = if t < 0.34 { (t / 0.34).powf(0.62) } else if t > 0.9 { 1.0 - (t - 0.9) * 1.6 } else { 1.0 };
        let flare = 0.52 + 0.48 * ((y + 4) as f32 / 14.0).clamp(0.0, 1.0).powf(0.6);
        15.5 * plan * flare
    };
    let sheer = |z: i32| -> i32 {
        let t = (z - bow) as f32 / len;
        14 + (((0.30 - t).max(0.0) * 18.0) + ((t - 0.86).max(0.0) * 14.0)) as i32
    };
    let decks = [0, 5, 10];
    for z in bow..=stern {
        let top = sheer(z);
        for y in -4..=top {
            let k = half(z, y);
            for x in 0..w {
                let q = (x as f32 - cx).abs();
                if q > k {
                    continue;
                }
                let skin = q > k - 1.3 || z == stern || half(z - 1, y) < q || y == -4;
                let v = if skin {
                    // rust, patches, and holes where the plates gave way
                    let n = crate::noise::fbm3(91, x as f32 * 0.12, y as f32 * 0.16, z as f32 * 0.09, 2);
                    if n > 0.44 && y > 0 { AIR } else if n > 0.22 { RUST_HEAVY } else if y < 2 { RUST_PLATE } else if (y + z / 7) % 5 == 0 { STEEL_DARK } else { RUST_PLATE }
                } else if decks.contains(&y) {
                    if y == 0 { GREY_WOOD } else { SPRUCE }
                } else if y == top {
                    GREY_WOOD
                } else {
                    AIR
                };
                c.put(x, y, z, v);
            }
        }
        // bulwark
        let k = half(z, top);
        for x in 0..w {
            let q = (x as f32 - cx).abs();
            if q <= k && q > k - 1.1 {
                c.put(x, top + 1, z, st(RUST_PLATE, shape::WALL));
            }
        }
    }
    let mid = cx as i32;
    // companionways between decks
    for (i, y) in decks.iter().enumerate() {
        let z = bow + 36 + i as i32 * 8;
        let rise = if i + 1 < decks.len() { 5 } else { sheer(z + 3) - y };
        for k in 0..rise {
            c.put(mid + 6, y + 1 + k, z + k, st(SPRUCE, shape::STAIR + S as u16));
            for h in 1..=3 {
                c.put(mid + 6, y + 1 + k + h, z + k, AIR);
            }
        }
    }
    // the breach that serves as a gate
    let gz = bow + 30;
    for z in gz - 3..=gz + 3 {
        for y in 1..=4 {
            for x in 0..mid - 4 {
                if (x as f32 - cx).abs() > half(z, y) - 3.0 {
                    c.put(x, y, z, AIR);
                }
            }
        }
    }
    for x in 0..mid - 4 {
        for z in gz - 2..=gz + 2 {
            if c.get(x, 0, z) == KEEP {
                c.put(x, 0, z, GREY_WOOD);
            }
        }
    }
    // what they made of the holds
    let holds = [("market", 0, 16, 34), ("tavern", 0, 44, 58), ("warehouse", 0, 62, 78), ("barracks", 5, 20, 34), ("dorm", 5, 44, 58), ("messhall", 5, 62, 76), ("council", 10, 62, 76), ("workshop", 10, 22, 34), ("guild", 10, 44, 58)];
    for (k, y, a, b) in holds {
        let r = (half(bow + a, y) - 2.5) as i32;
        // bulkheads between them
        for x in mid - 14..=mid + 15 {
            for h in 1..5 {
                if (x as f32 - cx).abs() < half(bow + b + 1, y + h) - 1.0 && (x - mid).abs() > 1 {
                    c.put(x, y + h, bow + b + 1, s.inner);
                }
            }
        }
        fit(&mut c, &s, k, (mid - r + 1, bow + a, mid + r - 1, bow + b), y + 1, y + 5, j.r);
    }
    // bridge house at the stern, masts forward, a crane made of one of them
    let hz = stern - 18;
    let base = sheer(hz);
    for f in 0..4 {
        let i = f;
        let y = base + f * 4;
        c.fill((mid - 9 + i, y, hz + i), (mid + 10 - i, y, hz + 13 - i), STEEL_DARK);
        c.walls((mid - 9 + i, y + 1, hz + i), (mid + 10 - i, y + 3, hz + 13 - i), if f % 2 == 0 { PLASTER_WHITE } else { RUST_PLATE });
        c.fill((mid - 8 + i, y + 1, hz + 1 + i), (mid + 9 - i, y + 3, hz + 12 - i), AIR);
        for x in mid - 7 + i..=mid + 8 - i {
            if (x - mid) % 3 != 0 {
                c.put(x, y + 2, hz + i, GLASS_DARK);
            }
        }
        for h in 1..=2 {
            c.put(mid, y + h, hz + i, st(DOOR_STEEL, N as u16 | if h == 2 { 8 } else { 0 }));
        }
    }
    // ladders between the decks, one rung past each hatch, then what the decks are for
    for f in 0..3 {
        for h in 1..=5 {
            c.put(mid + 7 - f, base + f * 4 + h, hz + 11 - f, st(LADDER, E as u16));
        }
    }
    for (f, kind) in (0..).zip(["control", "study", "bedroom", "signal"]) {
        let y = base + f * 4;
        fit(&mut c, &s, kind, (mid - 8 + f, hz + 2 + f, mid + 8 - f, hz + 11 - f), y + 1, y + 4, j.r);
    }
    c.fill((mid - 5, base + 16, hz + 4), (mid + 6, base + 16, hz + 9), STEEL_DARK);
    c.turn(mid as f32, base + 17, hz as f32 + 7.0, 9, 1.0, |_| 2.4, RUST_PLATE, None);
    c.mark(MarkKind::Smoke, mid, base + 27, hz + 7, 0);
    for (z, h) in [(bow + 20, 32), (bow + 42, 26)] {
        let y0 = sheer(z);
        for y in y0..y0 + h {
            c.put(mid, y, z, st(RUST_PLATE, shape::POST));
        }
        for k in 1..9 {
            c.put(mid - k, y0 + h - 8, z, st(DEAD_LOG, shape::BEAM_X));
            c.put(mid + k, y0 + h - 8, z, st(DEAD_LOG, shape::BEAM_X));
        }
        c.line((mid, y0 + h - 1, z), (mid - 13, y0 + 1, z + 6), CHAIN);
        c.line((mid, y0 + h - 1, z), (mid + 13, y0 + 1, z + 6), CHAIN);
        c.put(mid, y0 + h, z, LAMP_WARM);
        for k in [-6, 6] {
            for y in 0..5 {
                c.put(mid + k, y0 + h - 9 - y, z, st(if y % 2 == 0 { AWNING_RED } else { AWNING_GREEN }, shape::PLATE + N as u16));
            }
        }
    }
    c.mark(MarkKind::Machine(7), mid, sheer(bow + 30) + 1, bow + 30, W);
    for z in bow + 8..stern - 20 {
        if z % 7 == 0 {
            c.put(mid - 8, sheer(z) + 1, z, st(LANTERN, 0));
            c.put(mid + 9, sheer(z) + 1, z, st(LANTERN, 0));
        }
    }
    c.mark(MarkKind::Entry, 1, 1, gz, W);
    let b = vec![
        bulk([mid - 13, 0, bow + 16], [mid + 15, 15, stern], 0.0, RUST_PLATE, GREY_WOOD, false),
        bulk([mid - 7, 0, bow], [mid + 9, 18, bow + 16], 0.0, RUST_PLATE, GREY_WOOD, false),
        bulk([mid - 9, base, hz], [mid + 11, base + 16, hz + 14], 0.2, PLASTER_WHITE, STEEL_DARK, true),
        bulk([mid - 1, 14, bow + 20], [mid + 2, 50, bow + 22], 0.5, RUST_PLATE, RUST_PLATE, false),
    ];
    (c, 3, b)
}

fn ziggurat(j: &mut Job) -> Out {
    let s = j.st.clone();
    let (w, d) = (j.w, j.d);
    let (cx, cz) = j.mid();
    let steps = 6;
    let rise = 8;
    let mut c = Canvas::new(w, d, steps * rise + 34, 6);
    j.pave(&mut c, SANDSTONE_BRICK, None);
    for k in 0..steps {
        let e = 4 + k * 5;
        let (y0, y1) = (k * rise, (k + 1) * rise);
        for z in e..d - e {
            for x in e..w - e {
                let q = (x - e).min(w - 1 - e - x).min(z - e).min(d - 1 - e - z);
                for y in y0..y1 {
                    // the face leans in as it climbs
                    let lean = (y - y0) / 4;
                    if q < lean {
                        continue;
                    }
                    let face = q < lean + 2;
                    if !face && y > y0 && y < y1 - 1 {
                        c.put(x, y, z, SANDSTONE);
                        continue;
                    }
                    let pier = (x + z) % 6 == 0;
                    let band = y == y1 - 2;
                    c.put(x, y, z, if !face { SANDSTONE } else if band { SANDSTONE_GLYPH } else if pier { SANDSTONE_BRICK } else if k % 2 == 0 { SANDSTONE } else { RED_SANDSTONE });
                }
                if q >= 1 {
                    c.put(x, y1, z, if q == 1 { s.trim_solid() } else { SANDSTONE_BRICK });
                }
                if q == 1 && (x + z) % 2 == 0 {
                    c.put(x, y1 + 1, z, st(SANDSTONE_BRICK, shape::SLAB));
                }
            }
        }
        // hanging gardens on every step
        let y = y1 + 1;
        for i in 0..14 {
            let a = i as f32 / 14.0;
            for (x, z) in [(e + 3 + (a * (w - 2 * e - 6) as f32) as i32, e + 3), (e + 3 + (a * (w - 2 * e - 6) as f32) as i32, d - e - 4), (e + 3, e + 3 + (a * (d - 2 * e - 6) as f32) as i32), (w - e - 4, e + 3 + (a * (d - 2 * e - 6) as f32) as i32)] {
                if (x - cx).abs() < 17 && z < cz || k + 1 >= steps {
                    continue;
                }
                if i % 5 == 2 {
                    let seed = j.r.next_u64();
                    c.put(x, y - 1, z, GRASS);
                    flora::grow(Tree::Palm, seed, false, &mut |dx, dy, dz, v| {
                        if matches!(c.get(x + dx, y + dy, z + dz), KEEP | AIR) {
                            c.put(x + dx, y + dy, z + dz, v);
                        }
                    });
                } else {
                    c.put(x, y - 1, z, MOSS);
                    c.put(x, y, z, if i % 2 == 0 { HEDGE } else { POPPY });
                }
            }
        }
    }
    // twin flights climb to a pier before each terrace, as they did at Ur
    let top = steps * rise;
    for k in 0..steps {
        let (e, y0) = (4 + k * 5, k * rise);
        for z in e - 2..e {
            for x in cx - 5..=cx + 5 {
                for y in y0 + 1..=y0 + rise {
                    let edge = (x - cx).abs() == 5 || z == e - 2 && (x - cx).abs() == 2;
                    c.put(x, y, z, if edge { SANDSTONE_GLYPH } else { SANDSTONE_BRICK });
                }
                for y in 1..5 {
                    c.put(x, y0 + rise + y, z, AIR);
                }
            }
            for i in 0..rise {
                for (x, up) in [(cx - 5 - rise + i, E), (cx + 5 + rise - i, W)] {
                    for y in y0 + 1..y0 + 1 + i {
                        c.put(x, y, z, SANDSTONE_BRICK);
                    }
                    c.put(x, y0 + 1 + i, z, st(SANDSTONE_BRICK, shape::STAIR + up as u16));
                    for y in 2..6 {
                        c.put(x, y0 + i + y, z, AIR);
                    }
                }
            }
        }
        // through the parapet onto the terrace
        for z in e..e + 5 {
            for x in cx - 4..=cx + 4 {
                c.put(x, y0 + rise, z, SANDSTONE_BRICK);
                for y in 1..5 {
                    c.put(x, y0 + rise + y, z, AIR);
                }
            }
        }
        // the landing at the foot of the next pair
        for x in cx - 7 - rise..=cx + 7 + rise {
            for z in e + 1..e + 5 {
                if k + 1 < steps && !full_opaque(c.get(x, y0 + rise + 1, z)) {
                    c.put(x, y0 + rise + 1, z, AIR);
                    c.put(x, y0 + rise + 2, z, AIR);
                }
            }
        }
        for x in [cx - 5, cx + 5] {
            j.prop(&mut c, p::BRAZIER, x as f32 + 0.5, (y0 + rise + 1) as f32, e as f32 - 1.5, 0.0);
        }
    }
    // on the summit, the house of the god
    let r = 8;
    let mut st2 = s.clone();
    st2.roof = ROOF_GOLD;
    let ys = vec![top + 1, top + 8];
    let mut sh = Shell::new(st2, vec![Wing::new(cx - r, cz - r + 2, cx + r, cz + r, 1, Roof::Dome)], ys, Front::Grand);
    sh.back_door = false;
    super::shell::raise(&mut c, &mut sh, j.r);
    rooms::furnish(&mut c, &sh, "one:temple", "", j.r);
    // inside: a columned hall, reached by a passage under the stair
    let hall = (cx - 13, cz - 12, cx + 13, cz + 14);
    c.fill((hall.0, 1, hall.1), (hall.2, 7, hall.3), AIR);
    c.fill((hall.0, 0, hall.1), (hall.2, 0, hall.3), TILE_MOSAIC);
    for z in 1..hall.1 {
        for x in cx - 1..=cx + 1 {
            for y in 1..=4 {
                c.put(x, y, z, AIR);
            }
            c.put(x, 0, z, SANDSTONE_BRICK);
        }
        if z % 6 == 3 {
            c.put(cx - 2, 3, z, LAMP_WARM);
            c.put(cx + 2, 3, z, LAMP_WARM);
        }
    }
    for x in (hall.0 + 2..hall.2).step_by(5) {
        for z in (hall.1 + 3..hall.3).step_by(5) {
            for y in 1..=7 {
                c.put(x, y, z, SANDSTONE_GLYPH);
            }
        }
    }
    for x in [hall.0, hall.2] {
        for z in (hall.1 + 1..hall.3).step_by(5) {
            c.put(x, 4, z, LAMP_WARM);
        }
    }
    fit(&mut c, &s, "throne", (hall.0 + 1, hall.1 + 1, hall.2 - 1, hall.3 - 1), 1, 8, j.r);
    for (a, b) in [(-20, 8), (20, 8), (-12, 4), (12, 4)] {
        let (x, z) = (cx + a, b);
        c.turn(x as f32, 1, z as f32, 13, 0.0, |y| 1.5 - y * 0.075, SANDSTONE_GLYPH, Some(st(GOLD, shape::THIN)));
    }
    c.marks.retain(|m| m.kind != MarkKind::Entry);
    j.entry(&mut c, cx, 0);
    let mut b: Vec<Bulk> = (0..steps)
        .map(|k| {
            let e = 4 + k * 5;
            bulk([e, k * rise, e], [w - e, (k + 1) * rise, d - e], 0.03, SANDSTONE, SANDSTONE_BRICK, false)
        })
        .collect();
    b.extend(bulk_of(&sh));
    (c, 1, b)
}
