//! Trees and undergrowth, and the things that lie about under them.
//!
//! Every kind has a few looks, each worked out once and then only set down, turned a quarter at a
//! time: a redwood is four thousand blocks and a wood of them has to come up in a frame or two.

use super::block::*;
use super::map::Biome;
use crate::rng::{hash, hash01, Rng};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

macro_rules! kinds {
    ($($id:ident $half:literal $low:literal $top:literal $leaf:literal $log:literal $far:ident;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum Tree { $($id),* }
        pub const ALL: &[Tree] = &[$(Tree::$id),*];
        /// How it looks from far away.
        pub const OUTLINE: &[Outline] = &[$(Outline { half: $half, low: $low, top: $top, leaf: $leaf, log: $log, far: Far::$far }),*];
    };
}

/// What stands in for a tree on the horizon.
#[derive(Clone, Copy, Debug)]
pub struct Outline {
    /// half its width, where the crown starts, and how high it ends
    pub half: f32,
    pub low: f32,
    pub top: f32,
    pub leaf: &'static str,
    pub log: &'static str,
    pub far: Far,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Far {
    /// a block of leaves on a trunk
    Round,
    /// narrowing upward
    Spire,
    /// a flat roof on a trunk
    Flat,
    /// no crown to speak of
    Bare,
    /// too small to see
    Not,
}

// half width, foot of the crown, top, leaf, trunk, shape on the horizon
kinds! {
    Oak 2.8 3.0 9.5 "leaves_oak" "oak_log" Round;
    GreatOak 6.0 5.0 17.0 "leaves_oak" "oak_log" Round;
    Birch 2.0 4.0 13.0 "leaves_birch" "birch_log" Round;
    Spruce 2.8 2.0 14.0 "leaves_spruce" "spruce_log" Spire;
    GiantSpruce 4.6 6.0 30.0 "leaves_spruce" "spruce_log" Spire;
    Cherry 4.4 4.0 9.5 "leaves_cherry" "cherry_log" Flat;
    Maple 3.2 3.0 10.5 "leaves_maple" "oak_log" Round;
    DarkOak 4.6 5.0 11.0 "leaves_oak" "dark_log" Round;
    Palm 3.0 8.0 11.0 "leaves_palm" "palm_log" Flat;
    Dead 0.6 0.0 7.0 "dead_log" "dead_log" Bare;
    BoneTree 1.4 0.0 10.0 "bio_bone" "bio_bone" Bare;
    Redwood 5.0 18.0 52.0 "leaves_redwood" "redwood_log" Spire;
    Pine 3.4 9.0 16.0 "leaves_pine" "pine_log" Flat;
    Willow 5.0 2.0 10.0 "leaves_willow" "willow_log" Round;
    Kapok 9.0 20.0 33.0 "leaves_jungle" "jungle_log" Flat;
    JungleTree 3.4 6.0 14.0 "leaves_jungle" "jungle_log" Round;
    Mangrove 4.0 5.0 10.0 "leaves_mangrove" "mangrove_log" Round;
    Acacia 5.0 6.0 9.0 "leaves_acacia" "acacia_log" Flat;
    Jacaranda 4.8 4.5 10.0 "leaves_jacaranda" "jacaranda_log" Flat;
    Baobab 5.4 9.0 14.0 "leaves_acacia" "acacia_log" Flat;
    Olive 2.8 2.5 6.5 "leaves_olive" "oak_log" Round;
    Cypress 1.3 1.0 13.0 "leaves_pine" "pine_log" Round;
    Ginkgo 3.2 4.0 15.0 "leaves_gold" "birch_log" Round;
    Crimson 3.6 3.5 9.0 "leaves_crimson" "cherry_log" Flat;
    Bamboo 2.2 3.0 15.0 "leaves_bamboo" "bamboo" Round;
    Cactus 0.7 0.0 6.0 "cactus" "cactus" Bare;
    Shroom 3.6 5.0 8.0 "shroom_red" "shroom_stem" Flat;
    BlueShroom 3.0 6.0 9.5 "shroom_blue" "shroom_stem" Flat;
    Bloom 2.4 1.6 5.0 "leaves_bloom" "oak_log" Round;
    EyeTree 1.2 0.0 8.0 "bio_flesh" "bio_spine" Bare;
    WombTree 2.6 0.0 9.0 "bio_flesh" "bio_flesh" Bare;
    IceSpire 1.4 0.0 9.0 "glacier" "glacier" Bare;
    Basalt 2.0 0.0 6.0 "basalt" "basalt" Bare;
    Bush 1.4 0.0 1.6 "leaves_oak" "oak_log" Not;
    DryBush 1.2 0.0 1.4 "leaves_olive" "oak_log" Not;
    Fallen 2.6 0.0 1.0 "oak_log" "oak_log" Not;
    Boulder 2.0 0.0 1.8 "moss_rock" "moss_rock" Not;
    BareRock 1.8 0.0 1.8 "lichen_rock" "lichen_rock" Not;
    Sandrock 2.0 0.0 2.0 "sandstone" "sandstone" Not;
    Mound 0.8 0.0 3.0 "mesa_ochre" "mesa_ochre" Not;
    Bones 2.0 0.0 3.0 "bone_brick" "bone_brick" Not;
    Wreck 2.4 0.0 3.0 "rust_plate" "rust_plate" Not;
    Stump 1.0 0.0 1.0 "oak_log" "oak_log" Not;
    Larch 2.4 2.0 17.0 "leaves_gold" "spruce_log" Spire;
}
impl Tree {
    pub fn outline(self) -> &'static Outline {
        &OUTLINE[self as usize]
    }
    /// Only a tree takes a sapling and a lifetime; the rest just lies there.
    pub fn lives(self) -> bool {
        !matches!(self, Tree::IceSpire | Tree::Basalt | Tree::Fallen | Tree::Boulder | Tree::BareRock | Tree::Sandrock | Tree::Mound | Tree::Bones | Tree::Wreck | Tree::Stump)
    }
    /// Stands with its feet in water.
    pub fn wades(self) -> bool {
        self == Tree::Mangrove
    }
    /// How many cells of the lattice it wants to itself.
    fn elbow(self) -> i32 {
        match self {
            Tree::Kapok | Tree::Baobab => 3,
            Tree::Redwood | Tree::GreatOak | Tree::GiantSpruce | Tree::Willow | Tree::Acacia | Tree::Jacaranda | Tree::Shroom | Tree::BlueShroom | Tree::WombTree => 2,
            _ => 1,
        }
    }
}

/// What grows at one crossing of the lattice when something does.
pub fn tree_for(b: Biome, gx: i32, gz: i32, r: &mut Rng) -> Tree {
    use Tree::*;
    let t = pick(b, r);
    let n = t.elbow();
    if gx.rem_euclid(n) == 0 && gz.rem_euclid(n) == 0 {
        return t;
    }
    // no room for a second giant here: something that lives under them
    match t {
        Redwood => if r.chance(0.18) { Spruce } else if r.chance(0.3) { Fallen } else { Bush },
        Kapok => if r.chance(0.6) { JungleTree } else { Bush },
        GiantSpruce => Spruce,
        GreatOak => Oak,
        Willow => if r.chance(0.3) { DarkOak } else { Bush },
        Baobab | Acacia => if r.chance(0.3) { Mound } else { DryBush },
        Jacaranda => Bloom,
        Shroom | BlueShroom => if r.chance(0.5) { Fallen } else { DarkOak },
        WombTree => EyeTree,
        _ => Bush,
    }
}
fn pick(b: Biome, r: &mut Rng) -> Tree {
    use Biome as B;
    use Tree::*;
    let k = r.f32();
    let of = |v: &[(f32, Tree)]| {
        let mut a = 0.0;
        for (w, t) in v {
            a += w;
            if k < a {
                return *t;
            }
        }
        v[0].1
    };
    match b {
        B::Birchwood => of(&[(0.74, Birch), (0.08, Oak), (0.09, Bush), (0.05, Fallen), (0.04, Boulder)]),
        B::Darkwood => of(&[(0.56, DarkOak), (0.14, GreatOak), (0.05, Shroom), (0.10, Bush), (0.09, Fallen), (0.06, Boulder)]),
        B::CherryGrove => of(&[(0.72, Cherry), (0.08, Birch), (0.12, Bloom), (0.05, Boulder), (0.03, Fallen)]),
        B::MapleWood => of(&[(0.46, Maple), (0.24, Crimson), (0.10, Oak), (0.09, Bush), (0.06, Fallen), (0.05, Boulder)]),
        B::Taiga | B::Alpine => of(&[(0.66, Spruce), (0.12, GiantSpruce), (0.05, Pine), (0.04, Larch), (0.07, BareRock), (0.04, Fallen), (0.02, Dead)]),
        B::SnowTaiga => of(&[(0.74, Spruce), (0.14, GiantSpruce), (0.06, BareRock), (0.04, Dead), (0.02, Fallen)]),
        B::Tundra => of(&[(0.30, Spruce), (0.44, BareRock), (0.26, Dead)]),
        B::PalmCoast | B::Beach => of(&[(0.86, Palm), (0.06, DryBush), (0.08, Sandrock)]),
        B::Marsh => of(&[(0.38, Willow), (0.22, Dead), (0.20, DarkOak), (0.12, Bush), (0.08, Fallen)]),
        B::Steppe => of(&[(0.22, Dead), (0.24, Oak), (0.30, DryBush), (0.24, BareRock)]),
        B::Meadow | B::FlowerSea => of(&[(0.42, Oak), (0.10, GreatOak), (0.22, Bush), (0.14, Bloom), (0.12, Boulder)]),
        B::Lavender => of(&[(0.40, Cypress), (0.24, Olive), (0.20, Bloom), (0.16, Boulder)]),
        B::Blight => of(&[(0.44, BoneTree), (0.30, EyeTree), (0.26, WombTree)]),
        B::Redwood => of(&[(0.80, Redwood), (0.06, Spruce), (0.08, Fallen), (0.06, Boulder)]),
        B::Jungle => of(&[(0.44, JungleTree), (0.24, Kapok), (0.06, Palm), (0.18, Bush), (0.04, Fallen), (0.04, Boulder)]),
        B::Mangrove => of(&[(0.88, Mangrove), (0.08, Palm), (0.04, Dead)]),
        B::Bamboo => of(&[(0.86, Bamboo), (0.03, Crimson), (0.03, Pine), (0.08, Boulder)]),
        B::Savanna => of(&[(0.42, Acacia), (0.10, Baobab), (0.28, DryBush), (0.12, Mound), (0.08, Sandrock)]),
        B::Jacaranda => of(&[(0.72, Jacaranda), (0.06, Acacia), (0.14, Bloom), (0.08, Boulder)]),
        B::GoldenWood => of(&[(0.44, Larch), (0.24, Ginkgo), (0.08, Birch), (0.08, Maple), (0.08, Bush), (0.04, Fallen), (0.04, Boulder)]),
        B::Desert => of(&[(0.62, Cactus), (0.16, DryBush), (0.22, Sandrock)]),
        B::Badlands => of(&[(0.36, Cactus), (0.30, Dead), (0.34, DryBush)]),
        B::Volcanic => of(&[(0.62, Basalt), (0.38, Dead)]),
        B::Heath => of(&[(0.26, Pine), (0.50, BareRock), (0.24, DryBush)]),
        B::BoneWaste => of(&[(0.72, Bones), (0.28, Dead)]),
        B::Rustfields => of(&[(0.60, Wreck), (0.40, Dead)]),
        B::Pinewood => of(&[(0.78, Pine), (0.08, Spruce), (0.06, Fallen), (0.08, BareRock)]),
        B::OliveHills => of(&[(0.46, Olive), (0.28, Cypress), (0.14, DryBush), (0.12, Sandrock)]),
        B::Glacier | B::Peaks => IceSpire,
        _ => of(&[(0.62, Oak), (0.14, GreatOak), (0.12, Bush), (0.06, Fallen), (0.06, Boulder)]),
    }
}

/// One block of a tree, from its root.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub x: i8,
    pub y: i8,
    pub z: i8,
    pub s: State,
}

const LOOKS: usize = 14;
/// No tree spreads farther from its root than this.
pub const REACH: i32 = 13;

/// Emit a tree around its root. Logs win over leaves; callers skip leaves where
/// something already stands.
pub fn grow(t: Tree, seed: u64, snowy: bool, put: &mut dyn FnMut(i32, i32, i32, State)) {
    static BOOK: OnceLock<Vec<OnceLock<Vec<Bit>>>> = OnceLock::new();
    let book = BOOK.get_or_init(|| (0..ALL.len() * LOOKS * 2).map(|_| OnceLock::new()).collect());
    let look = (seed >> 7) as usize % LOOKS;
    let bits = book[(t as usize * LOOKS + look) * 2 + snowy as usize].get_or_init(|| form(t, hash(0x7EE, &[t as i64, look as i64]), snowy));
    let turn = seed & 3;
    for b in bits {
        let (x, z) = (b.x as i32, b.z as i32);
        let (x, z) = match turn { 0 => (x, z), 1 => (-z, x), 2 => (-x, -z), _ => (z, -x) };
        put(x, b.y as i32, z, b.s);
    }
}

type P = (f32, f32, f32);
const TAU: f32 = std::f32::consts::TAU;

/// A tree while it is being thought out.
struct Form {
    at: FxHashMap<(i32, i32, i32), State>,
    r: Rng,
    seed: u64,
}
fn leafy(s: State) -> bool {
    matches!(fast()[id(s) as usize].kind, Kind::Leaves | Kind::Plant | Kind::Vine | Kind::Layer)
}
fn cell(p: P) -> (i32, i32, i32) {
    (p.0.round() as i32, p.1.round() as i32, p.2.round() as i32)
}
fn round(a: f32, l: f32) -> (f32, f32) {
    (a.cos() * l, a.sin() * l)
}

impl Form {
    fn put(&mut self, c: (i32, i32, i32), s: State) {
        let e = self.at.entry(c).or_insert(s);
        if !leafy(s) || *e == s {
            *e = s;
        }
    }
    fn grain(&self, c: (i32, i32, i32)) -> f32 {
        hash01(self.seed ^ 0x6A, &[c.0 as i64, c.1 as i64, c.2 as i64])
    }
    /// A ragged ball of leaves.
    fn blob(&mut self, c: P, rx: f32, ry: f32, leaf: Id) {
        let (ax, ay) = (rx.ceil() as i32 + 1, ry.ceil() as i32 + 1);
        for y in -ay..=ay {
            for z in -ax..=ax {
                for x in -ax..=ax {
                    let d = (x as f32 / rx).powi(2) + (y as f32 / ry).powi(2) + (z as f32 / rx).powi(2);
                    let q = cell((c.0 + x as f32, c.1 + y as f32, c.2 + z as f32));
                    if d < 0.72 + 0.42 * self.grain(q) {
                        self.put(q, leaf);
                    }
                }
            }
        }
    }
    /// A cloud of leaves: flat underneath, domed on top.
    fn pad(&mut self, c: P, r: f32, h: f32, leaf: Id) {
        let n = r.ceil() as i32 + 1;
        for z in -n..=n {
            for x in -n..=n {
                let d = (x as f32).hypot(z as f32) / r;
                let q = cell((c.0 + x as f32, c.1, c.2 + z as f32));
                let j = self.grain((q.0, 7, q.2));
                if d < 0.84 + 0.30 * j {
                    let up = ((1.0 - d * d).max(0.0).sqrt() * h + j * 0.7 - 0.2).floor() as i32;
                    for y in 0..=up.max(0) {
                        self.put((q.0, q.1 + y, q.2), leaf);
                    }
                }
            }
        }
    }
    /// A bough, bending upward by `lift` in the middle.
    fn limb(&mut self, a: P, b: P, lift: f32, log: State) {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).max((b.2 - a.2).abs()) * 1.6 + lift.abs()).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let arch = lift * 4.0 * t * (1.0 - t);
            self.put(cell((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + arch, a.2 + (b.2 - a.2) * t)), log);
        }
    }
    /// A square stem of `w` blocks, from just under the ground.
    fn stem(&mut self, w: i32, h: i32, log: State) {
        for y in if w > 1 { -2 } else { 0 }..=h {
            for z in 0..w {
                for x in 0..w {
                    self.put((x, y, z), log);
                }
            }
        }
    }
    /// Feet spreading from a stem of `w` blocks.
    fn feet(&mut self, w: i32, n: i32, out: f32, up: f32, log: State) {
        let c = (w - 1) as f32 * 0.5;
        let a0 = self.r.f32() * TAU;
        for i in 0..n {
            let a = a0 + i as f32 / n as f32 * TAU + self.r.range(-0.25, 0.25);
            let l = c + 0.6 + out * self.r.range(0.75, 1.15);
            for k in 0..=(l * 2.0) as i32 {
                let t = k as f32 / (l * 2.0);
                let (x, z) = round(a, l * t);
                let top = (up * (1.0 - t).powf(1.7)).round() as i32;
                for y in -2..=top {
                    self.put(((c + x).round() as i32, y, (c + z).round() as i32), log);
                }
            }
        }
    }
    /// Something trailing down from `p`.
    fn hang(&mut self, p: (i32, i32, i32), n: i32, s: State) {
        for y in 0..n {
            let q = (p.0, p.1 - y, p.2);
            if self.at.contains_key(&q) && y > 0 {
                return;
            }
            self.put(q, s);
        }
    }
    /// The lowest leaves, seen from below.
    fn hem(&self, leaf: Id) -> Vec<(i32, i32, i32)> {
        let mut v: Vec<_> = self.at.iter().filter(|(c, s)| **s == leaf && !self.at.contains_key(&(c.0, c.1 - 1, c.2))).map(|(c, _)| *c).collect();
        v.sort_unstable();
        v
    }
    fn rock(&mut self, c: P, r: f32, h: f32, of: &[Id]) {
        let n = r.ceil() as i32 + 1;
        for z in -n..=n {
            for x in -n..=n {
                for y in -2..=h.ceil() as i32 {
                    let q = cell((c.0 + x as f32, c.1 + y as f32, c.2 + z as f32));
                    let d = (x as f32 / r).powi(2) + (z as f32 / r).powi(2) + (y as f32 / h).powi(2);
                    if d < 0.70 + 0.36 * hash01(self.seed, &[q.0 as i64 / 2, q.1 as i64 / 2, q.2 as i64 / 2]) {
                        let s = of[(self.grain((q.0 / 2, q.1, q.2 / 2)) * of.len() as f32) as usize % of.len()];
                        self.put(q, s);
                    }
                }
            }
        }
    }
}

/// Work out one look of a kind.
fn form(t: Tree, seed: u64, snowy: bool) -> Vec<Bit> {
    use Tree::*;
    let mut f = Form { at: FxHashMap::default(), r: Rng::new(seed), seed };
    match t {
        Oak | Maple => {
            let leaf = if t == Maple { LEAVES_MAPLE } else { LEAVES_OAK };
            let h = f.r.int(5, 8);
            let n = f.r.int(4, 6);
            f.blob((0.0, h as f32 + 0.8, 0.0), 2.7, 2.2, leaf);
            let a0 = f.r.f32() * TAU;
            for i in 0..n {
                let a = a0 + i as f32 / n as f32 * TAU + f.r.range(-0.3, 0.3);
                let (x, z) = round(a, f.r.range(1.6, 2.7));
                let y = h as f32 - f.r.range(-0.2, 2.0);
                f.limb((0.0, y - 1.6, 0.0), (x * 0.8, y, z * 0.8), 0.0, OAK_LOG);
                let (rx, ry) = (f.r.range(1.7, 2.4), f.r.range(1.3, 1.9));
                f.blob((x, y + 0.3, z), rx, ry, leaf);
            }
            f.stem(1, h, OAK_LOG);
            f.feet(1, 3, 0.7, 0.4, OAK_LOG);
        }
        GreatOak | DarkOak => {
            let dark = t == DarkOak;
            let log = if dark { DARK_LOG } else { OAK_LOG };
            let h = if dark { f.r.int(6, 9) } else { f.r.int(8, 12) };
            let n = if dark { f.r.int(5, 6) } else { f.r.int(6, 9) };
            let a0 = f.r.f32() * TAU;
            for i in 0..n {
                let a = a0 + i as f32 / n as f32 * TAU + f.r.range(-0.35, 0.35);
                let l = if dark { f.r.range(3.0, 4.4) } else { f.r.range(4.0, 6.4) };
                let y = h as f32 - if dark { f.r.range(0.0, 1.6) } else { f.r.range(0.0, 5.0) };
                let (x, z) = round(a, l);
                let e = (0.5 + x, y + f.r.range(1.0, 3.2), 0.5 + z);
                f.limb((0.5, y - 2.0, 0.5), e, if dark { 0.0 } else { 0.5 }, log);
                // the bough forks before it ends
                let (fx, fz) = round(a + f.r.range(0.5, 0.9) * if i % 2 == 0 { 1.0 } else { -1.0 }, l * 0.55);
                let k = (0.5 + x * 0.55 + fx * 0.6, e.1 + 0.6, 0.5 + z * 0.55 + fz * 0.6);
                f.limb((0.5 + x * 0.5, (y - 2.0 + e.1) * 0.5 + 0.5, 0.5 + z * 0.5), k, 0.0, log);
                let (ra, rb) = (f.r.range(2.3, 3.1), f.r.range(1.9, 2.5));
                f.blob((e.0, e.1 + 0.4, e.2), ra, if dark { 1.6 } else { 1.9 }, LEAVES_OAK);
                f.blob((k.0, k.1 + 0.5, k.2), rb, 1.6, LEAVES_OAK);
            }
            f.blob((0.5, h as f32 + 2.4, 0.5), if dark { 3.4 } else { 3.9 }, 2.4, LEAVES_OAK);
            f.stem(2, h + 1, log);
            f.feet(2, 5, if dark { 1.2 } else { 1.8 }, 1.8, log);
            if dark {
                for (i, c) in f.hem(LEAVES_OAK).into_iter().enumerate() {
                    if i % 9 == 0 && c.1 > 4 {
                        let n = f.r.int(1, 3);
                        f.hang((c.0, c.1 - 1, c.2), n, HANGING_MOSS);
                    }
                }
            }
        }
        Birch => {
            // often two or three from one root
            let n = [1, 1, 2, 3][f.r.below(4)];
            for i in 0..n {
                let h = f.r.int(9, 14) - i;
                let a = f.r.f32() * TAU;
                let lean = if n > 1 { f.r.range(1.4, 2.6) } else { f.r.range(0.0, 0.9) };
                let (x, z) = round(a, lean);
                f.limb((0.0, 0.0, 0.0), (x, h as f32, z), 0.0, BIRCH_LOG);
                f.blob((x, h as f32 - 0.2, z), 1.7, 2.8, LEAVES_BIRCH);
                for k in 0..3 {
                    let y = h as f32 - 2.2 - k as f32 * 1.5;
                    let u = y / h as f32;
                    let (dx, dz) = round(a + k as f32 * 2.2, 1.0);
                    let ra = f.r.range(1.5, 2.1);
                    f.blob((x * u + dx, y, z * u + dz), ra, 1.1, LEAVES_BIRCH);
                }
            }
        }
        Spruce | GiantSpruce | Larch => {
            let giant = t == GiantSpruce;
            let leaf = if t == Larch { LEAVES_GOLD } else { LEAVES_SPRUCE };
            let wide = if giant { 5.6 } else if t == Larch { 2.9 } else { 3.7 };
            let h = if giant { f.r.int(22, 34) } else if t == Larch { f.r.int(12, 21) } else { f.r.int(8, 17) };
            let base = if giant { f.r.int(5, 9) } else { f.r.int(1, 3) };
            let c = if giant { 0.5 } else { 0.0 };
            let every = if giant { 5 } else { 4 };
            for y in base..=h + 1 {
                // skirts: each widens downward, then the next begins narrow beneath it
                let up = ((y - base) as f32 / (h - base) as f32).min(1.0);
                let tier = (every - 1 - (h + 1 - y) % every) as f32;
                let rad = ((1.0 - up).powf(0.85) * wide + 1.0 - tier * if giant { 0.62 } else { 0.50 }).max(if y > h { 0.4 } else { 1.05 });
                let ri = rad.ceil() as i32 + 1;
                for z in -ri..=ri + 1 {
                    for x in -ri..=ri + 1 {
                        let d = (x as f32 - c).hypot(z as f32 - c);
                        let j = f.grain((x, y, z));
                        if d < rad - 0.25 + 0.5 * j {
                            f.put((x, y, z), leaf);
                            // the tips of a skirt droop
                            if tier == 0.0 && d > rad - 1.0 && j > 0.45 && y > base {
                                f.put((x, y - 1, z), leaf);
                            }
                        }
                    }
                }
            }
            f.stem(if giant { 2 } else { 1 }, if giant { h - 8 } else { h - 1 }, SPRUCE_LOG);
            if giant {
                f.feet(2, 4, 1.0, 1.2, SPRUCE_LOG);
                for k in 0..4 {
                    // dead snags under the crown
                    let (x, z) = round(k as f32 * 1.7 + 0.4, 2.0);
                    let y = f.r.range(2.0, base as f32);
                    f.limb((0.5, y, 0.5), (0.5 + x, y - 0.3, 0.5 + z), 0.0, st(SPRUCE_LOG, shape::THIN));
                }
            }
        }
        Cherry | Crimson => {
            let (log, leaf) = if t == Cherry { (CHERRY_LOG, LEAVES_CHERRY) } else { (CHERRY_LOG, LEAVES_CRIMSON) };
            // a leaning stem that changes its mind, then boughs in storeys
            let h = f.r.range(4.0, 6.5);
            let lean = f.r.f32() * TAU;
            let (kx, kz) = round(lean, 1.5);
            let knee = (kx, h * 0.55, kz);
            let (tx, tz) = round(lean + 2.3, 1.0);
            let top = (kx + tx, h, kz + tz);
            f.limb((0.0, -1.0, 0.0), knee, 0.0, log);
            f.limb(knee, top, 0.0, log);
            f.feet(1, 4, 1.1, 0.8, log);
            for i in 0..f.r.int(5, 7) {
                let a = i as f32 * 1.18 + lean;
                let l = f.r.range(2.4, 4.4);
                let from = if i % 3 == 0 { knee } else { top };
                let (x, z) = round(a, l);
                let e = (from.0 + x, from.1 + f.r.range(0.6, 2.4), from.2 + z);
                f.limb(from, e, 0.4, log);
                let (ra, h) = (f.r.range(2.2, 3.1), f.r.range(1.1, 1.9));
                f.pad((e.0, e.1, e.2), ra, h, leaf);
            }
            f.pad((top.0, h + 1.6, top.2), 3.0, 2.2, leaf);
            // trailing blossom
            for (i, c) in f.hem(leaf).into_iter().enumerate() {
                if i % 4 == 0 && c.1 as f32 > h * 0.5 {
                    let n = f.r.int(1, if t == Cherry { 3 } else { 1 });
                    f.hang((c.0, c.1 - 1, c.2), n, leaf);
                }
            }
        }
        Palm => {
            let h = f.r.int(7, 13);
            let a = f.r.f32() * TAU;
            let b = f.r.range(1.2, 4.0);
            let mut e = (0, 0, 0);
            for y in 0..=h {
                let u = (y as f32 / h as f32).powi(2) * b;
                let (x, z) = round(a, u);
                e = (x.round() as i32, y, z.round() as i32);
                f.put(e, PALM_LOG);
            }
            f.put((1, 0, 0), PALM_LOG);
            f.put((0, 0, 1), PALM_LOG);
            // fronds: up, out, and over
            for i in 0..9 {
                let q = i as f32 * TAU / 9.0 + f.r.range(-0.12, 0.12);
                let l = f.r.int(4, 6);
                for k in 1..=l {
                    let u = k as f32 / l as f32;
                    let y = 1.4 * (u * 2.6).sin() - u * u * 3.0;
                    let (x, z) = round(q, k as f32);
                    let c = (e.0 + x.round() as i32, e.1 + 1 + y.round() as i32, e.2 + z.round() as i32);
                    f.put(c, LEAVES_PALM);
                    if k > 1 && k < l {
                        let (sx, sz) = round(q + 1.57, 0.8);
                        f.put((c.0 + sx.round() as i32, c.1, c.2 + sz.round() as i32), LEAVES_PALM);
                    }
                }
            }
            f.put((e.0, e.1 + 1, e.2), LEAVES_PALM);
            for (x, z) in [(1, 0), (0, 1), (-1, 0)] {
                if f.r.chance(0.6) {
                    f.put((e.0 + x, e.1, e.2 + z), st(BROWN_BRICK, shape::THIN));
                }
            }
        }
        Dead => {
            let h = f.r.range(4.0, 8.0);
            let a = f.r.f32() * TAU;
            let (x, z) = round(a, f.r.range(0.4, 1.8));
            let top = (x, h, z);
            f.limb((0.0, -1.0, 0.0), top, 0.0, DEAD_LOG);
            f.feet(1, 3, 1.0, 0.7, DEAD_LOG);
            for i in 0..f.r.int(3, 5) {
                let b = a + i as f32 * 2.1 + f.r.f32();
                let u = f.r.range(0.45, 0.98);
                let from = (x * u, h * u, z * u);
                let (dx, dz) = round(b, f.r.range(1.8, 3.4));
                let e = (from.0 + dx, from.1 + f.r.range(0.8, 2.6), from.2 + dz);
                f.limb(from, e, 0.0, DEAD_LOG);
                // what is left of it above that: straight up, for anything so thin only holds on to what is under it
                let e = cell(e);
                for k in 1..=f.r.int(1, 2) {
                    f.put((e.0, e.1 + k, e.2), st(DEAD_LOG, shape::THIN));
                }
            }
        }
        BoneTree => {
            // vertebrae for a trunk, ribs for boughs, something ripening on them
            let h = f.r.int(7, 14);
            let a = f.r.f32() * TAU;
            let mut top = (0.0, 0.0, 0.0);
            for y in -1..=h {
                let u = (y.max(0) as f32 / h as f32 * 2.6).sin() * 1.4;
                top = (a.cos() * u, y as f32, a.sin() * u);
                f.put(cell(top), BIO_SPINE);
            }
            f.feet(1, 4, 1.4, 1.0, BIO_SINEW);
            for i in 0..f.r.int(5, 8) {
                let q = a + i as f32 * 1.1;
                let y0 = h as f32 - 0.8 - i as f32 * 0.9;
                let mut p = (top.0, y0, top.2);
                for k in 0..6 {
                    let u = k as f32 / 5.0;
                    let n = (top.0 + q.cos() * 3.6 * (u * 1.9).sin(), y0 + 1.5 * (u * 3.1).sin() - u * 2.0, top.2 + q.sin() * 3.6 * (u * 1.9).sin());
                    f.limb(p, n, 0.0, BIO_BONE);
                    p = n;
                }
                let e = cell(p);
                f.put((e.0, e.1 - 1, e.2), BIO_SINEW | shape::THIN << 10);
                let sac = f.r.chance(0.7);
                f.put((e.0, e.1 - 2, e.2), if sac { BIO_SAC } else { BIO_EYE });
            }
        }
        EyeTree => {
            // a bundle of nerves come up out of the ground to have a look
            let n = f.r.int(3, 6);
            for i in 0..n {
                let a = i as f32 / n as f32 * TAU + f.r.f32();
                let h = f.r.range(3.0, 9.0);
                let (x, z) = round(a, f.r.range(0.8, 2.6));
                f.limb((x * 0.2, -1.0, z * 0.2), (x, h, z), 0.6, if i % 2 == 0 { BIO_SINEW } else { st(BIO_VEIN, shape::THIN) });
                let c = cell((x, h + 1.0, z));
                f.put(c, BIO_EYE);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if f.r.chance(0.6) {
                        f.put((c.0 + dx, c.1, c.2 + dz), st(BIO_FLESH, shape::THIN));
                    }
                }
            }
        }
        WombTree => {
            // it carries
            let h = f.r.int(6, 9);
            f.rock((0.0, h as f32 * 0.45, 0.0), 2.4, 3.0, &[BIO_FLESH, BIO_FLESH, BIO_VEIN, BIO_HIDE]);
            f.feet(1, 6, 2.6, 2.4, BIO_SINEW);
            f.stem(1, h, BIO_SPINE);
            for i in 0..5 {
                let (x, z) = round(i as f32 * 1.26, f.r.range(2.2, 3.4));
                let e = (x, h as f32 + f.r.range(-0.6, 1.2), z);
                f.limb((0.0, h as f32 - 0.5, 0.0), e, 1.2, BIO_BONE);
                let c = cell(e);
                f.put((c.0, c.1 - 1, c.2), st(BIO_SINEW, shape::THIN));
                f.put((c.0, c.1 - 2, c.2), BIO_SAC);
                f.put((c.0, c.1 - 3, c.2), BIO_MEMBRANE);
            }
            f.put((0, h + 1, 0), BIO_TEETH);
        }
        Redwood => {
            let h = f.r.int(38, 62);
            let bare = (h as f32 * f.r.range(0.34, 0.46)) as i32;
            // tiers of short flat boughs, longest a third of the way up the crown
            let mut y = bare;
            let mut turn = 0.0f32;
            while y < h {
                let u = (y - bare) as f32 / (h - bare) as f32;
                let l = (0.55 + 4.6 * (1.0 - u).powf(0.8) * (0.55 + 0.45 * (u * 6.0).min(1.0))).max(1.2);
                for i in 0..5 {
                    let a = turn + i as f32 * TAU / 5.0 + f.r.range(-0.2, 0.2);
                    let (x, z) = round(a, l * f.r.range(0.7, 1.05));
                    let e = (1.0 + x, y as f32 + f.r.range(-1.2, 0.2), 1.0 + z);
                    f.limb((1.0, y as f32, 1.0), e, 0.3, st(REDWOOD_LOG, shape::THIN));
                    f.pad((1.0 + x * 0.72, e.1, 1.0 + z * 0.72), 1.5 + l * 0.18, 0.9, LEAVES_REDWOOD);
                }
                turn += 0.63;
                y += if u < 0.6 { 3 } else { 2 };
            }
            f.blob((1.0, h as f32, 1.0), 1.5, 3.0, LEAVES_REDWOOD);
            let thin = h * 7 / 10;
            f.stem(3, thin, REDWOOD_LOG);
            for y in thin..h {
                f.put((1, y, 1), REDWOOD_LOG);
                if y < h - 5 {
                    f.put((2, y, 1), REDWOOD_LOG);
                    f.put((1, y, 2), REDWOOD_LOG);
                }
            }
            f.feet(3, 7, 1.6, 4.0, REDWOOD_LOG);
            if f.r.chance(0.3) {
                // a fire once went through here: you can stand inside it
                for y in 0..3 {
                    for z in 0..2 {
                        f.at.remove(&(1, y, z));
                        f.at.remove(&(1, y, -1 - z));
                    }
                }
            }
        }
        Pine => {
            let h = f.r.range(10.0, 17.0);
            let a = f.r.f32() * TAU;
            let (x, z) = round(a, f.r.range(0.6, 2.4));
            f.limb((0.0, -1.0, 0.0), (x, h, z), 0.0, PINE_LOG);
            f.feet(1, 3, 0.9, 0.8, PINE_LOG);
            f.pad((x, h, z), 2.9, 1.9, LEAVES_PINE);
            for i in 0..f.r.int(4, 6) {
                let u = 0.60 + i as f32 * 0.075;
                let b = a + i as f32 * 2.4;
                let l = f.r.range(2.0, 3.8);
                let (dx, dz) = round(b, l);
                let from = (x * u, h * u, z * u);
                let e = (from.0 + dx, from.1 + f.r.range(0.2, 1.2), from.2 + dz);
                f.limb(from, e, 0.2, PINE_LOG);
                let ra = f.r.range(1.8, 2.6);
                f.pad(e, ra, 1.2, LEAVES_PINE);
            }
        }
        Willow => {
            let h = f.r.int(5, 8);
            let a0 = f.r.f32() * TAU;
            for i in 0..6 {
                let (x, z) = round(a0 + i as f32 * TAU / 6.0, f.r.range(2.4, 3.6));
                let e = (0.5 + x, h as f32 + f.r.range(1.0, 2.6), 0.5 + z);
                f.limb((0.5, h as f32 - 1.0, 0.5), e, 0.8, WILLOW_LOG);
                f.pad(e, 2.2, 1.5, LEAVES_WILLOW);
            }
            f.pad((0.5, h as f32 + 2.0, 0.5), 3.4, 2.2, LEAVES_WILLOW);
            f.stem(2, h, WILLOW_LOG);
            f.feet(2, 5, 1.5, 1.4, WILLOW_LOG);
            // curtains
            for c in f.hem(LEAVES_WILLOW) {
                let d = (c.0 as f32 - 0.5).hypot(c.2 as f32 - 0.5);
                let j = f.grain((c.0, 99, c.2));
                if d > 3.0 && j > 0.35 {
                    let n = (c.1 - 1).min(2 + (j * 7.0) as i32).max(0);
                    f.hang((c.0, c.1 - 1, c.2), n, LEAVES_WILLOW);
                }
            }
        }
        Kapok => {
            let h = f.r.int(23, 34);
            f.stem(3, h, JUNGLE_LOG);
            f.feet(3, 6, 4.4, 7.5, JUNGLE_LOG);
            let a0 = f.r.f32() * TAU;
            for i in 0..8 {
                let y = h as f32 - f.r.range(0.0, 5.0);
                let (x, z) = round(a0 + i as f32 * TAU / 8.0 + f.r.range(-0.2, 0.2), f.r.range(4.5, 7.5));
                let e = (1.0 + x, y + f.r.range(1.0, 3.4), 1.0 + z);
                f.limb((1.0, y - 2.0, 1.0), e, 1.0, JUNGLE_LOG);
                let ra = f.r.range(3.0, 4.2);
                f.pad(e, ra, 1.8, LEAVES_JUNGLE);
            }
            f.pad((1.0, h as f32 + 1.5, 1.0), 5.0, 2.6, LEAVES_JUNGLE);
            lianas(&mut f, LEAVES_JUNGLE, 7, 4, 13);
        }
        JungleTree => {
            let h = f.r.int(8, 16);
            let a = f.r.f32() * TAU;
            let (x, z) = round(a, f.r.range(0.3, 1.8));
            f.limb((0.0, -1.0, 0.0), (x, h as f32, z), 0.0, JUNGLE_LOG);
            f.feet(1, 4, 1.4, 1.6, JUNGLE_LOG);
            f.pad((x, h as f32, z), 3.2, 2.0, LEAVES_JUNGLE);
            for i in 0..3 {
                let (dx, dz) = round(a + 1.0 + i as f32 * 2.1, f.r.range(1.6, 2.8));
                let y = h as f32 - f.r.range(1.0, 4.0);
                f.limb((x * 0.7, y - 1.0, z * 0.7), (x + dx, y, z + dz), 0.0, JUNGLE_LOG);
                f.pad((x + dx, y, z + dz), 2.2, 1.3, LEAVES_JUNGLE);
            }
            lianas(&mut f, LEAVES_JUNGLE, 11, 2, 6);
        }
        Mangrove => {
            // the tree stands on its own legs, over the tide
            let foot = f.r.int(3, 4);
            let h = f.r.int(4, 6) + foot;
            let a0 = f.r.f32() * TAU;
            for i in 0..7 {
                let a = a0 + i as f32 * TAU / 7.0;
                let (x, z) = round(a, f.r.range(2.0, 3.4));
                f.limb((x, -3.0, z), (x * 0.92, 0.0, z * 0.92), 0.0, MANGROVE_LOG);
                let knee = foot as f32 + f.r.range(0.0, 1.5);
                f.limb((x * 0.92, 0.0, z * 0.92), (0.0, knee, 0.0), 0.9, MANGROVE_LOG);
            }
            f.limb((0.0, foot as f32, 0.0), (0.0, h as f32, 0.0), 0.0, MANGROVE_LOG);
            f.pad((0.0, h as f32, 0.0), 3.3, 2.1, LEAVES_MANGROVE);
            for i in 0..4 {
                let (x, z) = round(a0 + i as f32 * 1.57, f.r.range(2.2, 3.4));
                let y = h as f32 - f.r.range(0.0, 1.6);
                f.limb((0.0, y - 1.0, 0.0), (x, y, z), 0.2, MANGROVE_LOG);
                f.pad((x, y, z), 2.1, 1.3, LEAVES_MANGROVE);
            }
            for (i, c) in f.hem(LEAVES_MANGROVE).into_iter().enumerate() {
                if i % 10 == 0 {
                    let n = f.r.int(1, 4);
                    f.hang((c.0, c.1 - 1, c.2), n, HANGING_MOSS);
                }
            }
        }
        Acacia => {
            let h = f.r.range(4.0, 6.5);
            let a = f.r.f32() * TAU;
            let (x, z) = round(a, f.r.range(0.6, 1.8));
            let fork = (x, h * 0.62, z);
            f.limb((0.0, -1.0, 0.0), fork, 0.0, ACACIA_LOG);
            f.feet(1, 3, 0.8, 0.6, ACACIA_LOG);
            for i in 0..f.r.int(2, 4) {
                let (dx, dz) = round(a + i as f32 * 2.2 + 0.4, f.r.range(2.2, 4.0));
                let e = (fork.0 + dx, h + f.r.range(0.0, 2.6), fork.2 + dz);
                f.limb(fork, e, 0.3, ACACIA_LOG);
                let ra = f.r.range(2.8, 4.0);
                f.pad(e, ra, 0.9, LEAVES_ACACIA);
            }
        }
        Jacaranda => {
            let h = f.r.range(4.0, 6.0);
            let a0 = f.r.f32() * TAU;
            f.stem(1, h as i32, JACARANDA_LOG);
            f.feet(1, 5, 1.2, 1.0, JACARANDA_LOG);
            for i in 0..7 {
                let (x, z) = round(a0 + i as f32 * TAU / 7.0, f.r.range(2.8, 4.8));
                let e = (x, h + f.r.range(1.2, 3.0), z);
                let from = h - f.r.range(0.0, 1.8);
                f.limb((0.0, from, 0.0), e, 0.7, JACARANDA_LOG);
                let ra = f.r.range(2.0, 2.9);
                f.pad(e, ra, 1.5, LEAVES_JACARANDA);
            }
            f.pad((0.0, h + 2.8, 0.0), 3.2, 1.8, LEAVES_JACARANDA);
            for (i, c) in f.hem(LEAVES_JACARANDA).into_iter().enumerate() {
                if i % 6 == 0 {
                    f.hang((c.0, c.1 - 1, c.2), 1, LEAVES_JACARANDA);
                }
            }
        }
        Baobab => {
            let h = f.r.int(8, 12);
            for y in -2..=h {
                // a bottle: swollen low down, drawn in under the crown
                let u = y.max(0) as f32 / h as f32;
                let r = 2.5 + 0.9 * (u * 2.4).sin() - u * 1.4;
                for z in -4..=4 {
                    for x in -4..=4 {
                        if (x as f32).hypot(z as f32) < r + 0.25 * f.grain((x, y / 3, z)) {
                            f.put((x, y, z), ACACIA_LOG);
                        }
                    }
                }
            }
            f.feet(3, 7, 2.2, 1.6, ACACIA_LOG);
            let a0 = f.r.f32() * TAU;
            for i in 0..8 {
                let a = a0 + i as f32 * TAU / 8.0;
                let (x, z) = round(a, f.r.range(3.0, 5.4));
                let e = (x, h as f32 + f.r.range(0.6, 3.4), z);
                f.limb((x * 0.2, h as f32 - 1.0, z * 0.2), e, 0.6, ACACIA_LOG);
                let ra = f.r.range(1.4, 2.2);
                f.pad(e, ra, 1.0, LEAVES_ACACIA);
            }
        }
        Olive => {
            let h = f.r.range(2.4, 3.8);
            let a = f.r.f32() * TAU;
            for k in 0..2 {
                // the trunk has split and twisted round itself
                let (x, z) = round(a + k as f32 * 2.6, 1.0);
                f.limb((0.0, -1.0, 0.0), (x, h, z), 0.4, OAK_LOG);
                let (ra, rb) = (f.r.range(1.8, 2.4), f.r.range(1.3, 1.7));
                f.blob((x * 1.4, h + 1.0, z * 1.4), ra, rb, LEAVES_OLIVE);
            }
            f.blob((0.0, h + 1.6, 0.0), 1.8, 1.3, LEAVES_OLIVE);
            f.feet(1, 4, 0.9, 0.8, OAK_LOG);
        }
        Cypress => {
            let h = f.r.int(9, 16);
            for y in 1..=h {
                let u = y as f32 / h as f32;
                let r = 0.55 + 1.0 * (u * 2.7 + 0.3).sin().max(0.0);
                for z in -2..=2 {
                    for x in -2..=2 {
                        if (x as f32).hypot(z as f32) < r + 0.35 * f.grain((x, y, z)) {
                            f.put((x, y, z), LEAVES_PINE);
                        }
                    }
                }
            }
            f.stem(1, h - 2, PINE_LOG);
        }
        Ginkgo => {
            let h = f.r.int(9, 15);
            f.stem(1, h, BIRCH_LOG);
            f.feet(1, 4, 0.9, 0.9, BIRCH_LOG);
            let mut y = 4.0;
            let mut a = f.r.f32() * TAU;
            while y < h as f32 {
                let u = (y - 4.0) / (h as f32 - 4.0);
                let l = 2.9 * (1.0 - u * 0.55);
                let (x, z) = round(a, l);
                f.limb((0.0, y - 0.8, 0.0), (x, y + 1.6, z), 0.0, BIRCH_LOG);
                f.blob((x, y + 1.8, z), 1.7 - u * 0.4, 1.4, LEAVES_GOLD);
                a += 2.4;
                y += 1.1;
            }
            f.blob((0.0, h as f32 + 1.0, 0.0), 1.9, 2.2, LEAVES_GOLD);
        }
        Bamboo => {
            for i in 0..f.r.int(5, 9) {
                let a = i as f32 * 2.4;
                let (x, z) = round(a, (i as f32).sqrt() * 1.0);
                let h = f.r.range(9.0, 17.0);
                let (bx, bz) = round(a, f.r.range(0.4, 1.9));
                let foot = (x.round(), z.round());
                let n = h as i32;
                for y in -1..=n {
                    let u = y.max(0) as f32 / h;
                    f.put(cell((foot.0 + bx * u * u, y as f32, foot.1 + bz * u * u)), BAMBOO);
                    if y > n / 3 && y % 2 == i % 2 {
                        let (lx, lz) = round(a + y as f32 * 1.9, 1.0);
                        let c = cell((foot.0 + bx * u * u + lx, y as f32, foot.1 + bz * u * u + lz));
                        f.put(c, LEAVES_BAMBOO);
                        if f.r.chance(0.5) {
                            f.put((c.0 + lx.round() as i32, c.1 - 1, c.2 + lz.round() as i32), LEAVES_BAMBOO);
                        }
                    }
                }
                let c = cell((foot.0 + bx, h, foot.1 + bz));
                for d in [(0, 1, 0), (0, 0, 1), (1, 0, 0), (-1, 0, 0), (0, 0, -1)] {
                    f.put((c.0 + d.0, c.1 + d.1, c.2 + d.2), LEAVES_BAMBOO);
                }
            }
        }
        Cactus => {
            let h = f.r.int(3, 8);
            f.stem(1, h, CACTUS);
            for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if h > 4 && f.r.chance(0.42) {
                    let y = f.r.int(2, h - 2);
                    let up = f.r.int(1, 3);
                    f.put((x, y, z), CACTUS);
                    for k in 0..=up {
                        f.put((x * 2, y + k, z * 2), CACTUS);
                    }
                }
            }
            if f.r.chance(0.3) {
                f.put((0, h + 1, 0), ALOE_BLOOM);
            }
        }
        Shroom | BlueShroom => {
            let red = t == Shroom;
            let h = if red { f.r.int(5, 8) } else { f.r.int(7, 11) };
            let a = f.r.f32() * TAU;
            let (x, z) = round(a, f.r.range(0.0, 1.6));
            f.limb((0.0, -1.0, 0.0), (x, h as f32, z), 0.0, SHROOM_STEM);
            f.feet(1, 4, 0.6, 0.6, SHROOM_STEM);
            let (cap, r) = if red { (SHROOM_RED, 3.6) } else { (SHROOM_BLUE, 2.8) };
            let c = cell((x, h as f32, z));
            for dz in -5i32..=5 {
                for dx in -5i32..=5 {
                    let d = (dx as f32).hypot(dz as f32);
                    if d > r + 0.3 {
                        continue;
                    }
                    // a dome with its rim turned down
                    let y = if red { ((1.0 - (d / r).powi(2)).max(0.0).sqrt() * 2.4) as i32 } else { (3.4 * (1.0 - d / r)).round() as i32 };
                    f.put((c.0 + dx, c.1 + y, c.2 + dz), cap);
                    if d > r - 1.0 {
                        f.put((c.0 + dx, c.1 + y - 1, c.2 + dz), cap);
                    }
                }
            }
            if !red {
                for i in 0..5 {
                    let (dx, dz) = round(i as f32 * 1.3, 2.0);
                    let n = f.r.int(1, 3);
                    f.hang((c.0 + dx.round() as i32, c.1 - 1, c.2 + dz.round() as i32), n, GLOW_VINE);
                }
            }
        }
        Bloom => {
            let h = f.r.range(1.4, 3.0);
            f.limb((0.0, -1.0, 0.0), (0.0, h, 0.0), 0.0, st(OAK_LOG, shape::THIN));
            f.blob((0.0, h + 0.7, 0.0), 2.1, 1.6, LEAVES_BLOOM);
            let (x, z) = round(f.r.f32() * TAU, 1.3);
            f.blob((x, h, z), 1.5, 1.1, LEAVES_BLOOM);
        }
        IceSpire => {
            let n = f.r.int(1, 4);
            for i in 0..n {
                let h = f.r.range(4.0, 13.0) / (1.0 + i as f32 * 0.4);
                let (x, z) = round(i as f32 * 2.1, if i == 0 { 0.0 } else { 2.0 });
                let (lx, lz) = round(i as f32 * 2.1, h * 0.16);
                for y in -2..=h as i32 {
                    let u = y.max(0) as f32 / h;
                    let r = (1.7 / (1.0 + i as f32 * 0.4)) * (1.0 - u) + 0.35;
                    for dz in -2..=2 {
                        for dx in -2..=2 {
                            if (dx as f32).hypot(dz as f32) < r {
                                f.put(cell((x + lx * u + dx as f32, y as f32, z + lz * u + dz as f32)), if u > 0.72 { PACKED_ICE } else { GLACIER });
                            }
                        }
                    }
                }
            }
        }
        Basalt => {
            // columns cooled into step
            for z in -3i32..=3 {
                for x in -3i32..=3 {
                    let q = (x.div_euclid(2), (z + x.div_euclid(2)).div_euclid(2));
                    let j = hash01(seed, &[q.0 as i64, q.1 as i64]);
                    let d = (x as f32).hypot(z as f32);
                    let h = ((1.0 - d / 3.9) * 7.0 * (0.35 + j)).round() as i32;
                    for y in -2..h {
                        f.put((x, y, z), if j > 0.86 && y == h - 1 { OBSIDIAN } else { BASALT });
                    }
                }
            }
        }
        Bush | DryBush => {
            let leaf = if t == DryBush { LEAVES_OLIVE } else { [LEAVES_OAK, LEAVES_BIRCH, LEAVES_OAK][f.r.below(3)] };
            let (ra, rb) = (f.r.range(1.4, 2.2), f.r.range(1.3, 1.9));
            f.blob((0.0, 0.4, 0.0), ra, rb, leaf);
            for _ in 0..f.r.int(1, 2) {
                let (x, z) = round(f.r.f32() * TAU, 1.8);
                f.blob((x, 0.2, z), 1.4, 1.1, leaf);
            }
            f.at.retain(|c, _| c.1 >= 0);
            f.put((0, 0, 0), OAK_LOG);
        }
        Fallen => {
            let l = f.r.int(4, 8);
            let log = [OAK_LOG, SPRUCE_LOG, DEAD_LOG, OAK_LOG][f.r.below(4)];
            for x in 0..l {
                f.put((x - l / 2, 0, 0), log);
                let j = f.r.f32();
                if j < 0.30 {
                    f.put((x - l / 2, 1, 0), st(MOSS, shape::CARPET));
                } else if j < 0.48 {
                    f.put((x - l / 2, 1, 0), if j < 0.40 { MUSHROOM_BROWN } else { FERN });
                }
            }
            // its roots came up with it
            for (y, z) in [(1, 0), (0, 1), (0, -1), (1, 1), (2, 0)] {
                if f.r.chance(0.75) {
                    f.put((l - l / 2, y, z), log);
                }
            }
        }
        Boulder | BareRock | Sandrock => {
            let of: &[Id] = match t { Boulder => &[MOSS_ROCK, MOSS_ROCK, STONE, MOSS], BareRock => &[LICHEN_ROCK, STONE, GNEISS], _ => &[SANDSTONE, SANDSTONE, LIMESTONE] };
            let (ra, h) = (f.r.range(1.2, 2.8), f.r.range(1.0, 2.4));
            f.rock((0.0, 0.0, 0.0), ra, h, of);
            if f.r.chance(0.5) {
                let (x, z) = round(f.r.f32() * TAU, ra + 0.4);
                f.rock((x, 0.0, z), 1.1, 0.9, of);
            }
        }
        Mound => {
            let h = f.r.int(2, 5);
            for y in -1..=h {
                let r = 1.3 * (1.0 - y.max(0) as f32 / (h as f32 + 0.6));
                for z in -1..=1 {
                    for x in -1..=1 {
                        if (x as f32).hypot(z as f32) <= r {
                            f.put((x, y, z), if (y + x) % 2 == 0 { MESA_OCHRE } else { COARSE_DIRT });
                        }
                    }
                }
            }
        }
        Bones => {
            if f.r.chance(0.5) {
                // a chest, open to the sky
                let n = f.r.int(4, 7);
                for i in 0..n {
                    let u = (i as f32 / (n - 1) as f32 * 2.6 + 0.4).sin();
                    let (h, w) = (2.0 + u * 3.4, 1.4 + u * 1.7);
                    let x = i * 2 - n;
                    for s in [-1.0, 1.0] {
                        f.limb((x as f32, -1.0, w * 0.8 * s), (x as f32, h * 0.62, w * s), 0.0, BIO_BONE);
                        f.limb((x as f32, h * 0.62, w * s), (x as f32 + 0.4, h, w * 0.25 * s), 0.3, BIO_BONE);
                    }
                    f.put((x, 0, 0), BIO_SPINE);
                    f.put((x + 1, 0, 0), BIO_SPINE);
                }
                f.rock((n as f32 + 2.0, 0.6, 0.0), 1.7, 1.6, &[BIO_BONE]);
                f.put((n + 3, 1, 1), BLACK_MARBLE);
                f.put((n + 3, 1, -1), BLACK_MARBLE);
            } else {
                f.rock((0.0, 0.0, 0.0), 1.6, 1.2, &[SKULLS, BIO_BONE, CRACKED_EARTH]);
                f.limb((1.0, 0.0, 0.0), (2.6, 2.4, 1.0), 0.8, BIO_BONE);
                f.limb((-1.0, 0.0, 0.0), (-2.4, 1.8, -1.2), 0.8, BIO_BONE);
            }
        }
        Wreck => {
            // whatever it was, it was driven here and left
            f.rock((0.0, 0.0, 0.0), 2.4, 1.6, &[RUST_PLATE, RUST_HEAVY, CORRUGATED_RUST, GRAVEL, PIPES]);
            for i in 0..f.r.int(2, 4) {
                let (x, z) = round(i as f32 * 1.9 + f.r.f32(), f.r.range(0.8, 2.2));
                let (hx, hz) = round(i as f32 * 2.6, f.r.range(0.4, 1.6));
                let h = f.r.range(2.0, 5.0);
                f.limb((x, 0.0, z), (x + hx, h, z + hz), 0.0, [BEAM, RUST_HEAVY, st(IRON, shape::THIN), CORTEN][i as usize % 4]);
            }
            f.put((0, 2, 0), GREEBLE_RUST);
        }
        Stump => {
            f.stem(2, 0, OAK_LOG);
            f.feet(2, 5, 1.0, 0.4, OAK_LOG);
            f.put((0, 1, 1), MUSHROOM_BROWN);
        }
    }
    let mut v: Vec<Bit> = f.at.iter().map(|(c, s)| Bit { x: c.0 as i8, y: c.1 as i8, z: c.2 as i8, s: *s }).collect();
    if snowy {
        // snow lies on whatever is open to the sky
        let on: Vec<Bit> = v
            .iter()
            .filter(|b| (fast()[id(b.s) as usize].kind == Kind::Leaves || t == IceSpire) && !f.at.contains_key(&(b.x as i32, b.y as i32 + 1, b.z as i32)))
            .filter_map(|b| {
                let j = f.grain((b.x as i32, 3, b.z as i32));
                (j < 0.72).then(|| Bit { y: b.y + 1, s: st(SNOW_LAYER, (j * 3.2) as u16), ..*b })
            })
            .collect();
        v.extend(on);
    }
    // wood before leaves, from the ground up, so callers can stop early
    v.sort_unstable_by_key(|b| (leafy(b.s), b.y, b.x, b.z));
    v
}

fn lianas(f: &mut Form, leaf: Id, every: usize, lo: i32, hi: i32) {
    for (i, c) in f.hem(leaf).into_iter().enumerate() {
        if i % every == 0 {
            let n = f.r.int(lo, hi).min(c.1 - 1);
            f.hang((c.0, c.1 - 1, c.2), n, if (i / every) % 3 == 1 { leaf } else { HANGING_MOSS });
        }
    }
}

/// Which flower a stretch of ground favours: they grow in drifts, not in confetti.
fn drift(of: &[Id], which: u32, r: &mut Rng) -> State {
    let n = of.len();
    if r.chance(0.86) { of[which as usize % n] } else { of[r.below(n)] }
}

/// Ground cover for one column, or air. `patch` 0..1 is how thickly things stand hereabouts, `which`
/// tells one drift of flowers from the next.
pub fn cover(b: Biome, r: &mut Rng, patch: f32, which: u32) -> State {
    use Biome as B;
    // what grows where hardly anything does
    match b {
        B::Desert => return if r.chance(0.014) { [DEAD_BUSH, DEAD_BUSH, AGAVE, ALOE_BLOOM][r.below(4)] } else { AIR },
        B::Badlands => return if r.chance(0.018) { [DEAD_BUSH, AGAVE, DRY_GRASS][r.below(3)] } else { AIR },
        B::Blight => return if r.chance(0.05) { [BONE_FLOWER, EYE_STALK, GLOWCAP, BONE_FLOWER][r.below(4)] } else { AIR },
        B::BoneWaste => return if r.chance(0.03) { [BONE_FLOWER, DEAD_BUSH, DRY_GRASS][r.below(3)] } else { AIR },
        B::Volcanic => return if r.chance(0.012) { [DEAD_BUSH, SPIDER_LILY][r.below(2)] } else { AIR },
        B::PalmCoast => return if r.chance(0.05) { [DRY_GRASS, AGAVE, PAMPAS][r.below(3)] } else { AIR },
        _ => {}
    }
    if !r.chance((b.grass() * (0.55 + 0.9 * patch)).min(0.97)) {
        return AIR;
    }
    let thick = patch > 0.60;
    let k = r.f32();
    let grass = |r: &mut Rng, tall: f32| if r.chance(tall) { TALL_GRASS } else { SHORT_GRASS };
    match b {
        B::Lavender => if thick && k < 0.70 { LAVENDER } else if k < 0.06 { GOLDENROD } else if k < 0.10 { WILD_ROSE } else { grass(r, 0.12) },
        B::FlowerSea => if k < 0.30 + 0.62 * patch { drift(&[TULIP, POPPY, CORNFLOWER, SPIDER_LILY, BLUEBELL, DAISY, LAVENDER, PEONY, GOLDENROD], which, r) } else { grass(r, 0.2) },
        B::Steppe => if thick && k < 0.10 { drift(&[THISTLE, GOLDENROD, POPPY], which, r) } else if k < 0.46 { DRY_GRASS } else { grass(r, 0.42) },
        B::Savanna => if k < 0.52 { DRY_GRASS } else if k < 0.56 { PAMPAS } else { grass(r, 0.6) },
        B::Meadow => if thick && k < 0.26 { drift(&[DAISY, CORNFLOWER, POPPY, GOLDENROD, TULIP, CLOVER, IRIS, FOXGLOVE], which, r) } else if k < 0.32 { DRY_GRASS } else { grass(r, 0.42) },
        B::Heath => if k < 0.24 + 0.55 * patch { drift(&[HEATHER, HEATHER, HEATHER, THISTLE], which, r) } else if k < 0.90 { SHORT_GRASS } else { FERN },
        B::Darkwood => if k < 0.08 { MUSHROOM } else if k < 0.14 { MUSHROOM_BROWN } else if k < 0.44 { FERN } else if thick && k < 0.64 { BLUEBELL } else { SHORT_GRASS },
        B::Taiga | B::Pinewood => if k < 0.46 { FERN } else if k < 0.52 { BERRY_BUSH } else if k < 0.57 { MUSHROOM_BROWN } else { SHORT_GRASS },
        B::SnowTaiga => if k < 0.30 { FERN } else if k < 0.44 { SNOWDROP } else if k < 0.50 { BERRY_BUSH } else { SHORT_GRASS },
        B::Tundra => if thick && k < 0.30 { drift(&[CROCUS, SNOWDROP, HEATHER], which, r) } else { SHORT_GRASS },
        B::Redwood => if k < 0.62 { FERN } else if k < 0.70 { FOXGLOVE } else if k < 0.75 { MUSHROOM_BROWN } else { CLOVER },
        B::Marsh => if k < 0.34 { REED } else if k < 0.40 { MUSHROOM } else if thick && k < 0.56 { IRIS } else { grass(r, 0.7) },
        B::Mangrove => if k < 0.6 { REED } else { FERN },
        B::Jungle => if k < 0.40 { FERN } else if k < 0.52 { drift(&[HYDRANGEA, LILY_FLOWER, PEONY, IRIS], which, r) } else { grass(r, 0.7) },
        B::Bamboo => if k < 0.4 { FERN } else if k < 0.5 { drift(&[HYDRANGEA, IRIS, SPIDER_LILY], which, r) } else { SHORT_GRASS },
        B::CherryGrove => if thick && k < 0.34 { drift(&[DAISY, PEONY, TULIP, IRIS], which, r) } else { grass(r, 0.12) },
        B::Jacaranda => if thick && k < 0.36 { drift(&[HYDRANGEA, LAVENDER, IRIS, DAISY], which, r) } else { grass(r, 0.3) },
        B::MapleWood | B::GoldenWood => if k < 0.16 { FERN } else if k < 0.22 { MUSHROOM_BROWN } else if thick && k < 0.34 { drift(&[SPIDER_LILY, GOLDENROD, DAISY], which, r) } else { SHORT_GRASS },
        B::Oakwood | B::Birchwood => if k < 0.16 { FERN } else if k < 0.20 { BERRY_BUSH } else if thick && k < 0.52 { drift(&[BLUEBELL, DAISY, FOXGLOVE, WILD_ROSE, LILY_FLOWER], which, r) } else { grass(r, 0.3) },
        B::OliveHills => if thick && k < 0.22 { drift(&[POPPY, LAVENDER, GOLDENROD, DAISY], which, r) } else if k < 0.5 { DRY_GRASS } else { grass(r, 0.3) },
        B::Alpine => if thick && k < 0.36 { drift(&[CROCUS, BLUEBELL, DAISY], which, r) } else { SHORT_GRASS },
        B::Rustfields => if k < 0.6 { DRY_GRASS } else { THISTLE },
        _ => SHORT_GRASS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_kind_stands_up() {
        let t0 = std::time::Instant::now();
        for t in ALL {
            for look in 0..LOOKS as u64 {
                for snowy in [false, true] {
                    let mut n = 0;
                    let (mut lo, mut hi, mut out) = (i32::MAX, i32::MIN, 0);
                    grow(*t, look << 7, snowy, &mut |x, y, z, s| {
                        assert!((id(s) as usize) < COUNT && s != AIR);
                        n += 1;
                        (lo, hi, out) = (lo.min(y), hi.max(y), out.max(x.abs()).max(z.abs()));
                    });
                    assert!(n >= 3, "{t:?} is {n} blocks");
                    assert!(lo >= -4 && hi < 80, "{t:?} runs from {lo} to {hi}");
                    assert!(out <= REACH, "{t:?} spreads {out}");
                }
            }
        }
        eprintln!("{} kinds, every look worked out in {:.0} ms", ALL.len(), t0.elapsed().as_secs_f32() * 1e3);
    }
}
