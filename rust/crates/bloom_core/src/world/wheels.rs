//! Bodies for everything in `life/drive/makes.rs`: boxes, like the furniture, on joints, like the
//! animals.
//!
//! A vehicle is a list of `Piece`s, each measured from its own joint: the shell, every wheel, every
//! door, what the driver has hold of. `bloom_godot/src/wheels.rs` hangs them on one another and
//! `godot/shaders/wheels.gdshader` paints them: the marks in a quad's flags say what is lacquer,
//! what is a lamp and which, what is glass. Motor bodies are here; bicycles, carts, steam and boats
//! are in `world/carts.rs`.

use super::props::{Quad, M, Q_BLEND, Q_GLOW, W};
use super::tex;
use crate::color::Rgb;
use crate::life::drive::makes::*;
use crate::rng::{hash, hash01};
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// What a piece does when something moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    Body,
    /// left front, right front, left rear, right rear. Rolls; the front ones turn as well
    Wheel(u8),
    /// what the driver holds, on its slanting column
    Steer,
    /// bars, fork and mudguard: all of the front of what one sits astride
    Fork,
    /// hinged at its front edge: left and right, then the pair behind them
    Door(u8),
    Boot,
    /// one of a pair of doors at the very back
    Leaf(u8),
    Hood,
    /// going round with the pedals, and the pedals, which stay level
    Crank,
    Pedal(u8),
    Oar(u8),
    /// needles on the dashboard
    Speed,
    Fuel,
    Beacon,
    /// the flywheel of an engine, and the rod that drives it
    Fly,
    Rod,
    /// the front axle of a cart, with the shafts on it
    Shafts,
    /// only there when somebody holds them and something is at the other end
    Reins,
}

/// One rigid piece. `at` is where its joint sits, `tilt` how far that leans, radians: a fork leans
/// back, a steering wheel forward.
pub struct Piece {
    pub joint: Joint,
    pub at: Vec3,
    pub tilt: f32,
    pub quads: Vec<Quad>,
}

/// Which circuit a lamp is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lamp { None, Head, Tail, Stop, Left, Right, Back, Beacon }

/// Marks beside those of `props`: three bits for the lamp, one for lacquer, one for indoors.
pub const LAMP: u8 = 3;
pub const PAINT: u8 = 64;
pub const INSIDE: u8 = 128;

/// How badly it has been used, place by place. 0 as it left the yard .. 1 there is not much left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Harm {
    pub front: f32,
    pub rear: f32,
    pub left: f32,
    pub right: f32,
    /// what makes it go
    pub works: f32,
    /// panes gone: windscreen, rear window, left, right
    pub glass: u8,
    /// lamps gone: two in front, two behind
    pub lamps: u8,
}

/// What one of them is to look like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dress {
    pub make: Make,
    pub culture: u8,
    pub tier: u8,
    pub seed: u32,
    pub harm: Harm,
    /// how full the back of it is, 0 .. 1, where that can be seen
    pub load: f32,
}
impl Dress {
    pub(super) fn h(&self, k: i64) -> f32 {
        hash01(self.seed as u64 ^ 0xCA2, &[k])
    }
    pub(super) fn pick<T: Copy>(&self, k: i64, v: &[T]) -> T {
        v[(self.h(k) * v.len() as f32) as usize % v.len()]
    }
    /// Rust, to be laid on by the shader: 0 none .. 1 more hole than iron.
    pub fn rust(&self) -> f32 {
        ([0.60, 0.30, 0.08, 0.02, 0.0][self.tier.min(4) as usize] * (0.6 + 0.8 * self.h(40))).min(1.0)
    }
}

/// People keep to the left in the east and to the right everywhere else, and drivers sit on the
/// side the middle of the road is on.
pub fn keeps_left(culture: u8) -> bool {
    matches!(culture, 3 | 5)
}

/// A letter or two and some figures, the same for the same vehicle.
pub fn plate(culture: u8, seed: u32) -> String {
    let h = hash(seed as u64 ^ 0x91A7E, &[]);
    let town = ["HV", "CR", "MD", "KG", "GR", "YK", "DW", "SM", "OS", "HX"][culture as usize % 10];
    if culture == 3 { format!("{town} {:02}-{:02}", h % 90 + 10, h / 97 % 100) } else { format!("{town} {:04}", h % 9000 + 1000) }
}

/// What its maker called it.
pub fn marque(make: Make, culture: u8, seed: u32) -> &'static str {
    let k = (hash(seed as u64 ^ 0x3A2, &[]) % 3) as usize;
    let east = culture == 3;
    match make {
        Make::City => if east { ["Tanuki", "Kaze", "Pixel"][k] } else { ["Halcyon", "Orbit", "Penny"][k] },
        Make::Estate => if east { ["Raijin", "Longboat", "Nagare"][k] } else { ["Orchard", "Ferryman", "Sunday"][k] },
        Make::Pickup => ["Drover", "Mule", "Badger"][k],
        Make::Taxi => if east { "Hail" } else { "Chequer" },
        Make::Cruiser => "Warden",
        Make::Ambulance => "Mercy",
        Make::FireEngine => "Salamander",
        Make::Lorry => ["Atlas", "Oxen", "Tonnage"][k],
        Make::Kei => ["Suzume", "Bento", "Mame"][k],
        Make::Motorbike => ["Hornet", "Oni", "Comet"][k],
        Make::Scooter => ["Wasp", "Bee", "Gnat"][k],
        Make::SteamWagon => ["Old Bess", "Colossus", "Grandmother"][k],
        Make::Coach => ["Nightingale", "Swan", "Duchess"][k],
        _ => "",
    }
}

// ------------------------------------------------------------- the kit

/// What the bodyshop does with a model under construction that a joiner does not.
pub(super) trait Kit {
    fn mark(&mut self, fl: u8, f: impl FnOnce(&mut Self));
    fn sheet(&mut self, p: [Vec3; 4], t: &str, c: Rgb, fl: u8);
    fn pane(&mut self, p: [Vec3; 4], c: Rgb, cracked: bool);
    fn disc(&mut self, r: f32, x: [f32; 2], n: usize, tread: &str, side: &str, c: Rgb);
    fn hoop(&mut self, r: [f32; 2], x: f32, n: usize, t: &str, c: Rgb);
    #[allow(clippy::too_many_arguments)]
    fn light(&mut self, l: Lamp, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb);
    fn write(&mut self, s: &str, at: Vec3, px: f32, dir: usize, c: Rgb, fl: u8);
    fn place(&mut self, from: usize, at: Vec3, turn: Quat);
    fn bar(&mut self, a: Vec3, b: Vec3, thick: f32, t: &str, c: Rgb);
}
impl Kit for M {
    /// Everything built meanwhile carries these marks.
    fn mark(&mut self, fl: u8, f: impl FnOnce(&mut Self)) {
        let n = self.q.len();
        f(self);
        self.q[n..].iter_mut().for_each(|q| q.flags |= fl);
    }
    /// One flat piece: its corners from the top left round by the bottom, seen from outside.
    fn sheet(&mut self, p: [Vec3; 4], t: &str, c: Rgb, fl: u8) {
        let (w, h) = ((p[3] - p[0]).length().max((p[2] - p[1]).length()), (p[1] - p[0]).length());
        let n = (p[1] - p[0]).cross(p[2] - p[1]).normalize_or(Vec3::Y);
        self.q.push(Quad { p, n, uv: [Vec2::ZERO, Vec2::new(0.0, h), Vec2::new(w, h), Vec2::new(w, 0.0)].map(|v| v / 32.0), layer: tex::id(t), tint: [c.0, c.1, c.2], flags: fl });
    }
    fn pane(&mut self, p: [Vec3; 4], c: Rgb, cracked: bool) {
        self.sheet(p, "glass", c, Q_BLEND | if cracked { INSIDE } else { 0 });
    }
    /// A solid roller about the x axis, from `x[0]` to `x[1]`.
    fn disc(&mut self, r: f32, x: [f32; 2], n: usize, tread: &str, side: &str, c: Rgb) {
        let at = |i: usize, x: f32| { let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU; Vec3::new(x, a.cos() * r, a.sin() * r) };
        for i in 0..n {
            self.sheet([at(i, x[1]), at(i, x[0]), at(i + 1, x[0]), at(i + 1, x[1])], tread, c, 0);
        }
        // the sides, in strips
        for k in 0..(n / 2 - 1) {
            let (a, b, u, v) = (k, k + 1, n - 1 - k, n - 2 - k);
            self.sheet([at(a, x[1]), at(b, x[1]), at(v, x[1]), at(u, x[1])], side, c, 0);
            self.sheet([at(u, x[0]), at(v, x[0]), at(b, x[0]), at(a, x[0])], side, c, 0);
        }
    }
    /// A tyre, or the rim of a cartwheel: from `r[0]` out to `r[1]`, `x` thick.
    fn hoop(&mut self, r: [f32; 2], x: f32, n: usize, t: &str, c: Rgb) {
        let h = x * 0.5;
        let at = |i: usize, r: f32, x: f32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; Vec3::new(x, a.cos() * r, a.sin() * r) };
        for i in 0..n {
            let j = i + 1;
            self.sheet([at(i, r[1], h), at(i, r[1], -h), at(j, r[1], -h), at(j, r[1], h)], t, c, 0);
            self.sheet([at(i, r[0], -h), at(i, r[0], h), at(j, r[0], h), at(j, r[0], -h)], t, c, 0);
            self.sheet([at(i, r[0], h), at(i, r[1], h), at(j, r[1], h), at(j, r[0], h)], t, c, 0);
            self.sheet([at(j, r[0], -h), at(j, r[1], -h), at(i, r[1], -h), at(i, r[0], -h)], t, c, 0);
        }
    }
    fn light(&mut self, l: Lamp, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb) {
        self.mark((l as u8) << LAMP, |m| m.t(x, y, z, w, h, d, t, c));
    }
    /// Take what was built since `from` and put it somewhere, turned.
    fn place(&mut self, from: usize, at: Vec3, turn: Quat) {
        for q in &mut self.q[from..] {
            q.p.iter_mut().for_each(|p| *p = at + turn * *p);
            q.n = turn * q.n;
        }
    }
    /// A square rod from one point to another.
    fn bar(&mut self, a: Vec3, b: Vec3, thick: f32, t: &str, c: Rgb) {
        let (n, long) = (self.q.len(), (b - a).length());
        self.t(0.0, -long * 0.5, 0.0, thick, long, thick, t, c);
        self.place(n, (a + b) * 0.5, Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)));
    }
    /// Letters `px` texels to a dot, their middle at `at`, facing front, right, back, left or up.
    fn write(&mut self, s: &str, at: Vec3, px: f32, dir: usize, c: Rgb, fl: u8) {
        let (r, u) = [(Vec3::NEG_X, Vec3::Y), (Vec3::NEG_Z, Vec3::Y), (Vec3::X, Vec3::Y), (Vec3::Z, Vec3::Y), (Vec3::X, Vec3::NEG_Z)][dir];
        let wide = s.chars().count() as f32 * 4.0 - 1.0;
        for (i, ch) in s.chars().enumerate() {
            let g = glyph(ch);
            for row in 0..5 {
                let bits = g >> (12 - row * 3) & 7;
                let mut x = 0;
                while x < 3 {
                    if bits >> (2 - x) & 1 == 0 { x += 1; continue }
                    let from = x;
                    while x < 3 && bits >> (2 - x) & 1 == 1 { x += 1 }
                    let (a, b) = ((i * 4 + from) as f32 - wide * 0.5, (i * 4 + x) as f32 - wide * 0.5);
                    let (hi, lo) = (2.5 - row as f32, 1.5 - row as f32);
                    let p = |x: f32, y: f32| at + (r * x + u * y) * px;
                    self.sheet([p(a, hi), p(a, lo), p(b, lo), p(b, hi)], "plastic", c, fl);
                }
            }
        }
    }
}

/// Three dots by five.
fn glyph(c: char) -> u16 {
    const G: [u16; 38] = [
        0o75557, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71222, 0o75757, 0o75717, // 0 to 9
        0o25755, 0o65656, 0o34443, 0o65556, 0o74647, 0o74644, 0o34553, 0o55755, 0o72227, 0o11152, 0o55655, 0o44447, 0o57755, // A to M
        0o65555, 0o25552, 0o65644, 0o25573, 0o65655, 0o34216, 0o72222, 0o55557, 0o55552, 0o55775, 0o55255, 0o55222, 0o71247, // N to Z
        0o00700, 0,
    ];
    G[match c { '0'..='9' => c as usize - '0' as usize, 'A'..='Z' => c as usize - 'A' as usize + 10, '-' => 36, _ => 37 }]
}

/// Where the pieces are put as they are finished.
pub(super) struct Shop {
    pub seed: u32,
    pub out: Vec<Piece>,
}
impl Shop {
    pub fn part(&mut self, joint: Joint, at: [f32; 3], tilt: f32, f: impl FnOnce(&mut M)) {
        let mut m = M::fresh(0, 2, self.seed);
        f(&mut m);
        self.out.push(Piece { joint, at: at.into(), tilt, quads: m.q });
    }
    /// The same in the wood and iron of the people it belongs to.
    pub fn old(&mut self, d: &Dress, joint: Joint, at: [f32; 3], f: impl FnOnce(&mut M)) {
        let mut m = M::fresh(d.culture, d.tier, self.seed);
        f(&mut m);
        self.out.push(Piece { joint, at: at.into(), tilt: 0.0, quads: m.q });
    }
}

pub(super) const fn hue(v: u32) -> Rgb {
    Rgb::hex(v)
}
pub(super) const DARK: Rgb = hue(0x2A2C32);
const RUBBER: Rgb = hue(0x33343A);

/// What it is painted, and what it can be seen to have been through.
struct Livery {
    a: Rgb,
    b: Rgb,
    trim: (&'static str, Rgb),
    seat: Rgb,
    /// a door off some other car
    odd: Option<(usize, Rgb)>,
    caps: bool,
}

fn livery(d: &Dress) -> Livery {
    let east = d.culture == 3;
    let t = d.tier.min(4) as usize;
    let coats: &[u32] = if east { &[0x1C1E24, 0xE8EAEC, 0x3A4048, 0xD8387A, 0x2FB4C0, 0x6A46B8, 0x8A2430, 0xE09A2A] } else { &[0xE0972C, 0xE8E4DA, 0xA6ACB2, 0x3E454E, 0x3A6A9A, 0xB8443A, 0x3A8480, 0x4A7446, 0xD8C49A] };
    let mut a = hue(d.pick(1, coats));
    let mut b = if t >= 2 && d.h(2) < 0.35 { hue(if d.h(3) < 0.7 { 0xEEEAE0 } else { 0x2C2F36 }) } else { a };
    match d.make {
        Make::Taxi => (a, b) = if east { (hue(0x1F5E44), hue(0xE8B62C)) } else { (hue(0xE8B62C), hue(0xE8B62C)) },
        Make::Cruiser => (a, b) = if east { (hue(0x1E2230), hue(0xE8EAEE)) } else { (hue(0xE8EAEE), hue(0x24407C)) },
        Make::Ambulance => (a, b) = (hue(0xF0EEE8), hue(0xF0EEE8)),
        Make::FireEngine => (a, b) = (hue(0xC02A20), hue(0xEEEAE0)),
        _ => {}
    }
    // sun and salt take the colour out of what nobody polishes
    let tired = [0.42, 0.24, 0.06, 0.0, 0.0][t];
    let faded = hue(0x9A9080);
    (a, b) = (a.mix(faded, tired), b.mix(faded, tired));
    let old = matches!(d.make, Make::Taxi | Make::Cruiser | Make::Ambulance | Make::FireEngine);
    Livery {
        a,
        b,
        trim: if t >= 2 && !east || t == 4 { ("brushed", hue(0xE6E8EA)) } else if t == 0 { ("rust_plate", W) } else { ("plastic", hue(0x4A4D54)) },
        seat: hue(d.pick(5, &[0x6A4430, 0x33353C, 0x7A2A30, 0xB8A888, 0x4A5A6A])),
        odd: (t == 0 && !old).then(|| ((d.h(7) * 2.0) as usize, hue(d.pick(8, coats)).mix(faded, tired))),
        caps: t >= 1,
    }
}

// ------------------------------------------------------------- motor bodies

#[derive(Clone, Copy, PartialEq)]
enum Rear {
    /// a slanting door with the window in it
    Hatch,
    /// a boot with a lid
    Lid,
    Bed,
    /// two doors that open like a cupboard
    Van,
}

/// How a body is cut: where the glass begins and ends, and what comes after the cab.
struct Cut {
    hood: f32,
    /// where hood and windscreen meet, and where the glass meets the roof
    cowl: f32,
    screen: f32,
    belt: f32,
    roof: f32,
    /// what one steps over
    sill: f32,
    doors: &'static [(f32, f32)],
    /// where the roof stops, and where the rear glass comes down to the belt
    back: f32,
    end: f32,
    rear: Rear,
    /// windows all the way along
    airy: bool,
}

fn cut(m: Make) -> Cut {
    let c = |hood, cowl, screen, belt, roof, sill, doors, back, end, rear, airy| Cut { hood, cowl, screen, belt, roof, sill, doors, back, end, rear, airy };
    match m {
        Make::City => c(28.0, -25.0, -13.0, 30.0, 53.0, 8.0, &[(-24.5, 12.0)], 42.0, 55.0, Rear::Hatch, true),
        Make::Estate => c(29.0, -33.0, -21.0, 31.0, 55.0, 8.0, &[(-33.0, -6.5), (-6.0, 22.0)], 63.0, 70.0, Rear::Hatch, true),
        Make::Taxi | Make::Cruiser => c(28.0, -30.0, -18.0, 30.0, 54.0, 8.0, &[(-30.0, -3.0), (-2.5, 25.0)], 32.0, 44.0, Rear::Lid, true),
        Make::Pickup => c(33.0, -32.0, -21.0, 34.0, 58.0, 11.0, &[(-32.0, 5.0)], 10.0, 12.0, Rear::Bed, false),
        Make::Ambulance => c(40.0, -58.0, -46.0, 41.0, 70.0, 11.0, &[(-40.5, -15.0)], 82.0, 82.0, Rear::Van, false),
        Make::Kei => c(30.0, -46.0, -39.0, 31.0, 60.0, 9.0, &[(-27.0, -1.0)], 53.0, 53.0, Rear::Van, false),
        Make::FireEngine => c(44.0, -87.0, -81.0, 46.0, 76.0, 31.0, &[(-82.0, -57.0), (-55.0, -33.0)], -31.0, -31.0, Rear::Van, true),
        _ => c(46.0, -99.0, -93.0, 48.0, 78.0, 32.5, &[(-94.0, -64.0)], -52.0, -52.0, Rear::Van, false),
    }
}

/// What is left of a stretch once some others are taken out of it.
fn without(from: (f32, f32), gone: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut v = vec![from];
    for g in gone {
        v = v.into_iter().flat_map(|s| [(s.0, s.1.min(g.0)), (s.0.max(g.1), s.1)]).filter(|s| s.1 - s.0 > 0.3).collect();
    }
    v
}

fn car(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let c = cut(d.make);
    let l = livery(d);
    let [w, _, len] = s.size;
    let (hw, hl) = (w * 0.5, len * 0.5);
    let [zf, zr, _, rf, rr, _] = s.axle;
    let floor = s.seats[0].at[1];
    // which side the driver is on
    let drv = if keeps_left(d.culture) { 1.0 } else { -1.0 };
    let arches = [(zf - rf - 2.2, zf + rf + 2.2), (zr - rr - 2.2, zr + rr + 2.2)];
    let top = 2.0 * rf + 2.4;
    let (big, boxy) = (matches!(d.make, Make::Lorry | Make::FireEngine), matches!(d.make, Make::Lorry | Make::FireEngine | Make::Ambulance));
    // the shell stops where the load begins
    let shell = if big { c.end } else { hl };
    let glass = if d.make == Make::Cruiser || d.culture == 3 && d.h(12) < 0.5 { hue(0x5A6A78) } else { hue(0xB8CCD4) };
    let gone = |i: u8| d.harm.glass >> i & 1 == 1;
    let hit = |i: u8| d.tier == 0 && d.h(50 + i as i64) < 0.4 || match i { 0 => d.harm.front > 0.25, 1 => d.harm.rear > 0.25, 2 => d.harm.left > 0.3, _ => d.harm.right > 0.3 };
    let (cab, wide) = (shell - c.cowl, w - 5.0);
    let coat = "plastic";

    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        // ---- the frame, and everything one is not meant to see
        m.t(0.0, floor - 3.0, 0.0, w - 9.0, 2.6, len - 8.0, "steel_dark", DARK);
        for (z, r) in [(zf, rf), (zr, rr)] {
            m.b(0.0, r - 1.6, z, s.axle[2] - 4.0, 3.2, 3.2, "steel_dark");
        }
        m.t(0.0, floor - 0.5, (-hl + c.cowl) * 0.5 + 2.0, w - 21.0, c.hood - floor - 2.0, c.cowl + hl - 5.0, "steel_dark", DARK);
        m.b(w * 0.26, 4.0, hl * 0.35, 3.0, 2.4, hl * 1.2, "steel");
        let n = m.q.len();
        m.disc(2.6, [-7.0, 7.0], 8, "steel", "steel", hue(0xA8ACB2));
        m.place(n, Vec3::new(w * 0.26, 5.2, hl * 0.55), Quat::from_rotation_y(1.5708));
        if !big {
            m.t(0.0, floor, zr + 2.0, w - 21.0, top - floor - 1.0, 2.0 * rr + 6.0, "steel_dark", DARK);
        }
        // ---- the sides, less the wheels and the doors
        m.mark(PAINT, |m| {
            for q in [-1.0f32, 1.0] {
                let x = q * (hw - 1.5);
                let own: Vec<(f32, f32)> = c.doors.to_vec();
                let mut low: Vec<(f32, f32)> = arches.to_vec();
                if c.sill < top { low.extend(&own) }
                for (a, b) in without((-hl + 1.0, shell), &low) {
                    m.t(x, c.sill.min(10.0), (a + b) * 0.5, 3.0, top - c.sill.min(10.0), b - a, coat, l.a);
                }
                for (a, b) in without((-hl + 1.0, c.cowl), &own) {
                    m.t(x, top, (a + b) * 0.5, 3.0, c.hood - top, b - a, coat, l.a);
                }
                for (a, b) in without((c.cowl, shell), &own) {
                    m.t(x, top, (a + b) * 0.5, 3.0, c.belt - top, b - a, coat, l.a);
                }
                // flared where the wheels are
                for (a, b) in arches.iter().filter(|a| a.0 < shell) {
                    m.t(q * (hw - 0.8), top - 0.2, (a + b) * 0.5, 2.6, 2.0, b - a + 2.4, coat, l.a.scale(0.86));
                    for z in [*a - 0.4, *b + 0.4] {
                        m.t(q * (hw - 0.8), 9.0, z, 2.4, top - 9.0, 1.6, coat, l.a.scale(0.86));
                    }
                }
            }
            // ---- nose
            m.t(0.0, 12.0, -hl + 1.5, w - 3.0, c.hood - 12.5, 3.0, coat, l.a);
        });
        m.t(0.0, c.hood - 11.0, -hl - 0.2, w - 13.0, 8.4, 1.4, "plastic", DARK);
        let bars = if d.h(20) < 0.5 { 9 } else { 0 };
        for i in 0..bars {
            m.t((i as f32 - 4.0) * (w - 26.0) / 9.0, c.hood - 10.2, -hl - 1.0, 1.5, 6.8, 0.8, l.trim.0, l.trim.1);
        }
        if bars == 0 {
            for y in [2.0, 5.0] {
                m.t(0.0, c.hood - 11.0 + y, -hl - 0.8, w - 27.0, 1.2, 0.8, l.trim.0, l.trim.1);
            }
        }
        for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
            m.t(q * (hw - 9.6), c.hood - 11.4, -hl - 0.6, 10.4, 9.2, 1.6, l.trim.0, l.trim.1);
            if d.harm.lamps >> i & 1 == 0 {
                m.light(Lamp::Head, q * (hw - 9.6), c.hood - 10.2, -hl - 1.1, 7.6, 6.8, 1.6, "ceramic", hue(0xFFF8E4));
            } else {
                m.t(q * (hw - 9.6), c.hood - 10.2, -hl - 0.8, 7.6, 6.8, 1.2, "steel_dark", DARK);
            }
            let side = if q < 0.0 { Lamp::Left } else { Lamp::Right };
            m.light(side, q * (hw - 2.4), c.hood - 10.4, -hl - 0.2, 3.6, 6.6, 2.0, "plastic", hue(0xF0922A));
        }
        // ---- bumpers. The poor ones hang by a wire
        let droop = if d.tier == 0 { (d.h(22) - 0.5) * 9.0 } else { 0.0 } + d.harm.front * 7.0;
        m.r(0.0, 11.0, -hl - 2.0, w + 1.0, 4.6, 3.6, [0.0, 0.0, droop], l.trim.0, l.trim.1);
        m.r(0.0, 11.0, -hl - 3.6, w * 0.8, 1.2, 0.8, [0.0, 0.0, droop], "plastic", DARK);
        plates(m, d, -hl - 4.1, 11.2, 0);
        // ---- windscreen, its pillars and its wipers
        let (dy, dz) = (c.roof - 2.2 - c.belt, c.screen - c.cowl);
        let (rake, tall) = (dz.atan2(dy).to_degrees(), dz.hypot(dy));
        for q in [-1.0f32, 1.0] {
            m.mark(PAINT, |m| m.r(q * (hw - 3.4), c.belt + dy * 0.5, c.cowl + dz * 0.5, 2.6, tall + 1.0, 2.6, [rake, 0.0, 0.0], coat, l.b));
            m.r(q * wide * 0.2 - 4.0, c.belt + 2.0, c.cowl - 0.6 + dz * 0.1, w * 0.3, 0.7, 0.6, [rake, 0.0, 14.0], "plastic", DARK);
        }
        m.t(0.0, c.hood - 0.6, c.cowl - 1.4, w - 6.0, c.belt - c.hood + 0.8, 3.4, "plastic", DARK);
        if !gone(0) {
            let (x, y0, y1) = (wide * 0.5 - 0.6, c.belt + 0.4, c.roof - 2.4);
            m.pane([Vec3::new(x, y1, c.screen), Vec3::new(x, y0, c.cowl), Vec3::new(-x, y0, c.cowl), Vec3::new(-x, y1, c.screen)], glass, hit(0));
        }
        // ---- the roof, lined with cloth
        let back = if boxy { c.doors[c.doors.len() - 1].1 + 1.5 } else { c.back };
        m.mark(PAINT, |m| m.t(0.0, c.roof - 2.4, (c.screen + back) * 0.5, w - 5.0, 2.6, back - c.screen + 1.2, coat, l.b));
        m.mark(INSIDE, |m| m.t(0.0, c.roof - 3.0, (c.screen + back) * 0.5, w - 9.0, 0.6, back - c.screen - 1.0, "cloth", hue(0xC8C0B0)));
        // ---- pillars, and whatever window comes after the last door
        for q in [-1.0f32, 1.0] {
            let x = q * (hw - 3.4);
            let h = c.roof - c.belt - 2.0;
            for (a, b) in c.doors {
                m.mark(PAINT, |m| m.t(x, c.belt, b + 0.2, 2.4, h, 2.2, coat, l.b));
                m.mark(INSIDE, |m| m.t(q * (hw - 3.8), floor, (a + b) * 0.5, 1.0, c.sill + 1.0 - floor + 2.0, b - a, "plastic", DARK));
            }
            let from = c.doors[c.doors.len() - 1].1 + 1.4;
            if !boxy && c.back - from > 3.0 {
                if c.airy {
                    let i = if q < 0.0 { 2 } else { 3 };
                    if !gone(i) {
                        let (z0, z1) = if q < 0.0 { (from, c.back - 1.2) } else { (c.back - 1.2, from) };
                        m.pane([Vec3::new(x, c.roof - 2.4, z0), Vec3::new(x, c.belt, z0), Vec3::new(x, c.belt, z1), Vec3::new(x, c.roof - 2.4, z1)], glass, hit(i));
                    }
                } else if c.rear == Rear::Van {
                    m.mark(PAINT, |m| {
                        m.t(x, c.belt, (from + c.back) * 0.5, 2.4, h, c.back - from, coat, l.a);
                        // the line of a door that slides
                        m.t(q * (hw - 0.2), 10.0, from + (c.back - from) * 0.42, 0.5, c.roof - 13.0, 0.6, coat, l.a.scale(0.6));
                        m.t(q * (hw - 0.1), c.belt - 1.0, (from + c.back) * 0.5, 0.6, 1.0, c.back - from - 3.0, coat, l.a.scale(0.7));
                    });
                }
            }
            if !boxy && c.rear != Rear::Bed && c.rear != Rear::Van {
                // down to the tail
                let (dy, dz) = (h, c.end - c.back);
                m.mark(PAINT, |m| m.r(x, c.belt + dy * 0.5, c.back + dz * 0.5, 2.6, dz.hypot(dy) + 1.0, 3.0, [-dz.atan2(dy).to_degrees(), 0.0, 0.0], coat, l.b));
            }
        }
        // ---- tail
        if !big {
            tail(m, d, s, &c, &l);
        }
        // ---- inside
        m.mark(INSIDE, |m| cabin(m, d, s, &c, &l, drv, cab));
        match d.make {
            Make::Pickup => { bed(m, s, &c, &l); super::carts::goods(m, d, 19.0, [-25.0, 25.0], [c.end + 4.0, hl - 5.0]) }
            Make::Ambulance => ward(m, d, s, &l),
            Make::Lorry => load(m, d, s, &l),
            Make::FireEngine => pump(m, s, &l),
            _ => {}
        }
        badges(m, d, s, &c);
    });

    // ---- what opens
    let hood = c.cowl + hl - 1.0;
    k.part(Joint::Hood, [0.0, c.hood, c.cowl - 1.0], 0.0, |m| {
        m.mark(PAINT, |m| {
            m.t(0.0, -2.2, -hood * 0.5, w - 5.4, 2.2, hood, coat, l.a);
            if d.tier >= 3 || d.h(23) < 0.4 {
                m.t(0.0, 0.0, -hood * 0.5, w * 0.34, 0.9, hood * 0.86, coat, l.a.scale(1.04));
            }
        });
        if !boxy {
            m.t(0.0, 0.0, -hood + 2.0, 1.4, 1.6, 2.4, l.trim.0, l.trim.1);
        }
    });
    for (n, (a, b)) in c.doors.iter().enumerate() {
        for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
            let paint = l.odd.filter(|o| o.0 == i && n == 0).map_or(l.a, |o| o.1);
            let pane = !gone(2 + i as u8);
            k.part(Joint::Door((n * 2 + i) as u8), [q * (hw - 1.5), 0.0, *a], 0.0, |m| door(m, &c, &l, q, b - a, floor, paint, n == 0 && !(d.tier == 0 && d.h(60 + i as i64) < 0.4), pane, glass, hit(2 + i as u8)));
        }
    }
    match c.rear {
        Rear::Hatch => k.part(Joint::Boot, [0.0, c.roof - 1.6, c.back], 0.0, |m| {
            let (dy, dz) = (c.belt - c.roof + 1.6, c.end - c.back);
            let far = hl - c.back;
            m.mark(PAINT, |m| {
                m.t(0.0, dy - (c.belt - 16.0), far - 1.4, w - 7.0, c.belt - 16.0, 2.8, coat, l.a);
                m.t(0.0, dy - 1.0, (dz + far) * 0.5 - 0.6, w - 7.0, 2.0, far - dz + 1.4, coat, l.a);
                m.t(0.0, -0.8, 0.4, w - 6.0, 2.2, 3.0, coat, l.b);
            });
            if !gone(1) {
                let x = wide * 0.5 - 1.4;
                m.pane([Vec3::new(-x, -0.6, 0.8), Vec3::new(-x, dy + 0.6, dz), Vec3::new(x, dy + 0.6, dz), Vec3::new(x, -0.6, 0.8)], glass, hit(1));
            }
            m.t(0.0, dy - 5.0, far + 0.2, 7.0, 1.6, 0.8, l.trim.0, l.trim.1);
            plates(m, d, far + 0.5, dy - 11.0, 2);
            m.write(&marque(d.make, d.culture, d.seed).to_uppercase(), Vec3::new(-w * 0.26, dy - 4.2, far + 0.3), 0.55, 2, l.trim.1, 0);
        }),
        Rear::Lid => k.part(Joint::Boot, [0.0, c.belt - 1.0, c.end + 1.0], 0.0, |m| {
            let far = hl - c.end - 1.0;
            m.mark(PAINT, |m| {
                m.t(0.0, -1.2, far * 0.5, w - 6.0, 2.2, far, coat, l.a);
                m.t(0.0, -12.0, far - 1.4, w - 24.0, 11.0, 2.8, coat, l.a);
            });
            plates(m, d, far + 0.5, -8.0, 2);
            m.write(&marque(d.make, d.culture, d.seed).to_uppercase(), Vec3::new(0.0, -2.2, far + 0.3), 0.55, 2, l.trim.1, 0);
        }),
        Rear::Bed => k.part(Joint::Boot, [0.0, 18.0, hl - 1.5], 0.0, |m| {
            m.mark(PAINT, |m| m.t(0.0, 0.0, 0.0, w - 6.4, c.belt - 18.0, 2.4, coat, l.a));
            m.t(0.0, 9.0, 1.4, 9.0, 1.8, 0.8, l.trim.0, l.trim.1);
            m.write(&marque(d.make, d.culture, d.seed).to_uppercase(), Vec3::new(0.0, 5.0, 1.4), 1.1, 2, l.a.scale(0.62), 0);
        }),
        Rear::Van => {
            let (y, h) = match d.make { Make::Kei => (12.0, c.roof - 15.0), Make::Ambulance => (13.0, 60.0), Make::Lorry => (19.0, 70.0), _ => (0.0, 0.0) };
            let half = match d.make { Make::Lorry => 33.0, Make::Ambulance => 29.4, _ => hw - 3.2 };
            for (i, q) in [-1.0f32, 1.0].into_iter().enumerate().filter(|_| h > 0.0) {
                k.part(Joint::Leaf(i as u8), [q * half, y, hl - 1.4], 0.0, |m| {
                    let x = -q * half * 0.5;
                    let paint = if d.make == Make::Lorry { hue(0xD8DADC).mix(hue(0x9A9080), [0.4, 0.2, 0.05, 0.0, 0.0][d.tier.min(4) as usize]) } else { l.a };
                    m.mark(PAINT, |m| {
                        if d.make == Make::Lorry { m.t(x, 0.0, 0.0, half - 0.4, h, 2.2, coat, paint) } else {
                            m.t(x, 0.0, 0.0, half - 0.4, h * 0.52, 2.4, coat, paint);
                            m.t(x, h - 3.0, 0.0, half - 0.4, 3.0, 2.4, coat, paint);
                            for e in [0.06, 0.94] {
                                m.t(-q * half * e, h * 0.5, 0.0, 3.0, h * 0.5, 2.4, coat, paint);
                            }
                        }
                    });
                    if d.make != Make::Lorry && !gone(1) {
                        let (a, b) = (-half * 0.94, -half * 0.06);
                        let (a, b) = if q < 0.0 { (-b, -a) } else { (a, b) };
                        m.pane([Vec3::new(a, h - 3.0, 0.6), Vec3::new(a, h * 0.52, 0.6), Vec3::new(b, h * 0.52, 0.6), Vec3::new(b, h - 3.0, 0.6)], glass, hit(1));
                    }
                    // a long bolt from top to bottom
                    m.b(-q * (half - 3.0), 2.0, 1.6, 1.2, h - 5.0, 1.2, l.trim.0);
                    m.b(-q * (half - 5.0), h * 0.36, 2.0, 5.0, 1.4, 1.2, l.trim.0);
                });
            }
        }
    }
    // ---- the wheel, and the needles behind it
    let (x, z) = (drv * s.seats[0].at[0].abs(), s.seats[0].at[2]);
    if let Some((at, tilt, r)) = helm_at(d.make, d.culture) {
        k.part(Joint::Steer, at.into(), tilt, |m| helm(m, r, d));
    }
    let face = z - 20.5;
    for (j, dx) in [(Joint::Speed, -3.4), (Joint::Fuel, 3.6)] {
        k.part(j, [x + dx, floor + 23.6, face + 0.55], 0.0, |m| m.mark(INSIDE | Q_GLOW, |m| m.t(0.0, -0.3, 0.0, 0.34, if j == Joint::Speed { 2.5 } else { 1.7 }, 0.2, "plastic", hue(0xFF5A2A))));
    }
    if matches!(d.make, Make::Cruiser | Make::Ambulance | Make::FireEngine) {
        let (y, z) = match d.make { Make::Ambulance => (c.roof + 0.4, -34.0), Make::FireEngine => (c.roof + 0.4, -72.0), _ => (c.roof + 0.4, 4.0) };
        k.part(Joint::Beacon, [0.0, y, z], 0.0, |m| {
            m.t(0.0, 0.0, 0.0, w * 0.62, 1.4, 7.0, "plastic", DARK);
            m.t(0.0, 1.4, 0.0, 6.0, 3.6, 5.0, "brushed", W);
            for q in [-1.0, 1.0] {
                let blue = d.make != Make::FireEngine && (q < 0.0 || d.make == Make::Ambulance);
                m.light(Lamp::Beacon, q * w * 0.185, 1.4, 0.0, w * 0.24, 4.4, 5.6, "ceramic", if blue { hue(0x3A7AFF) } else { hue(0xFF3A2A) });
            }
        });
    }
    // ---- what it stands on
    let rim = if !l.caps { Rim::Bare } else if d.tier >= 4 { Rim::Spokes } else if d.make == Make::City || d.h(30) < 0.3 { Rim::White } else { Rim::Cap };
    for i in 0..4u8 {
        let [x, z] = s.wheel(i as usize);
        let r = if i < 2 { rf } else { rr };
        // (one hub cap has gone its own way)
        let own = if rim != Rim::Bare && d.tier <= 1 && (d.h(31) * 4.0) as u8 == i { Rim::Bare } else { rim };
        k.part(Joint::Wheel(i), [x, r, z], 0.0, |m| wheel(m, r, s.axle[5], own, if x < 0.0 { -1.0 } else { 1.0 }, big && i > 1));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rim { Bare, Cap, White, Spokes }

/// A tyre with something in the middle of it. `out` is the side people look at.
pub(super) fn wheel(m: &mut M, r: f32, wide: f32, rim: Rim, out: f32, twin: bool) {
    let h = wide * 0.5;
    m.disc(r, [-h, h], 14, "tyre", "plastic", RUBBER);
    if twin {
        let x = -out * (wide + 1.0);
        m.disc(r, if x < 0.0 { [x - h, x + h] } else { [x - h, x + h] }, 14, "tyre", "plastic", RUBBER);
    }
    let o = |a: f32| if out < 0.0 { [-h - a, -h + 0.5] } else { [h - 0.5, h + a] };
    if rim == Rim::White {
        m.disc(r * 0.80, o(0.12), 14, "ceramic", "ceramic", hue(0xF2EEE4));
    }
    let (t, c) = if rim == Rim::Bare { ("rust_plate", hue(0xB0A498)) } else { ("brushed", hue(0xE2E4E8)) };
    m.disc(r * 0.60, o(0.25), 10, t, t, c);
    if rim == Rim::Spokes {
        m.disc(r * 0.54, o(0.32), 10, "plastic", "plastic", DARK);
        for i in 0..5 {
            m.r(out * (h + 0.3), 0.0, 0.0, 0.8, r * 1.12, 1.5, [i as f32 * 36.0, 0.0, 0.0], "brushed", W);
        }
    } else {
        // holes, so that one can see it turn
        for i in 0..4 {
            let a = (i as f32 * 90.0f32).to_radians();
            m.r(out * (h + 0.22), a.cos() * r * 0.40, a.sin() * r * 0.40, 0.3, r * 0.16, r * 0.2, [i as f32 * 90.0, 0.0, 0.0], "plastic", DARK);
        }
    }
    m.disc(r * 0.2, o(0.8), 8, t, t, c);
}

/// Where that is: its middle, how far it leans, how big it is.
pub fn helm_at(make: Make, culture: u8) -> Option<(Vec3, f32, f32)> {
    let s = make.spec();
    let q = s.seat(0, culture).at;
    match s.power {
        Power::Steam => Some((Vec3::new(q[0], 50.0, -13.0), -0.80, 9.0)),
        Power::Motor if !s.leans() => {
            let big = matches!(make, Make::Lorry | Make::FireEngine);
            Some((Vec3::new(q[0], q[1] + 22.0, q[2] - 16.2), if big { -0.85 } else { -0.50 }, if big { 8.0 } else { 6.4 }))
        }
        _ => None,
    }
}

/// What the driver has in their hands: twelve short pieces and three spokes.
pub(super) fn helm(m: &mut M, r: f32, d: &Dress) {
    let c = if d.tier >= 3 { hue(0xC09878) } else { hue(0x5A5C66) };
    m.mark(INSIDE, |m| {
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::TAU / 12.0;
            m.r(a.sin() * r, a.cos() * r, 0.0, r * 0.56, 1.1, 1.1, [0.0, 0.0, -a.to_degrees()], "leather", c);
        }
        for a in [0.0f32, 125.0, 235.0] {
            let q = (a + 180.0).to_radians();
            m.r(q.sin() * r * 0.5, q.cos() * r * 0.5, 0.0, 1.3, r, 0.7, [0.0, 0.0, -(a + 180.0)], "brushed", hue(0xB8BCC2));
        }
        m.t(0.0, -1.4, 0.0, 3.0, 2.8, 1.6, "plastic", DARK);
        m.t(0.0, -0.9, -4.4, 1.8, 1.8, 8.0, "plastic", DARK);
    });
}

/// A number at each end.
fn plates(m: &mut M, d: &Dress, z: f32, y: f32, dir: usize) {
    let (bg, fg) = if d.culture == 3 { (hue(0xF2F0E8), hue(0x1E6A4A)) } else { (hue(0xF0D25A), hue(0x24262C)) };
    let q = if dir == 0 { -1.0 } else { 1.0 };
    m.t(0.0, y - 2.4, z, 17.6, 4.8, 0.6, "plastic", bg);
    m.write(&plate(d.culture, d.seed), Vec3::new(0.0, y, z + q * 0.36), 0.60, dir, fg, 0);
}

#[allow(clippy::too_many_arguments)]
fn door(m: &mut M, c: &Cut, l: &Livery, q: f32, long: f32, floor: f32, paint: Rgb, mirror: bool, pane: bool, glass: Rgb, cracked: bool) {
    let h = c.roof - 2.6 - c.belt;
    m.mark(PAINT, |m| {
        m.t(0.0, c.sill + 0.4, long * 0.5, 3.0, c.belt - c.sill - 0.4, long - 0.7, "plastic", paint);
        // the frame of the window
        m.t(-q * 1.2, c.belt + h - 1.6, long * 0.5 + 2.0, 1.8, 1.8, long - 4.0, "plastic", paint);
        m.t(-q * 1.2, c.belt, long - 1.2, 1.8, h, 1.8, "plastic", paint);
        m.t(q * 1.2, c.belt - 9.0, long * 0.5, 1.0, 1.2, long - 1.2, "plastic", paint.scale(0.84));
    });
    m.t(q * 1.9, c.belt - 5.4, long - 6.0, 0.8, 1.4, 5.0, l.trim.0, l.trim.1);
    m.mark(INSIDE, |m| {
        m.t(-q * 1.9, floor + 2.0, long * 0.5, 0.8, c.belt - floor - 3.0, long - 2.6, "cloth_twill", l.seat);
        m.t(-q * 2.8, c.belt - 9.0, long * 0.55, 1.6, 1.4, long * 0.44, "plastic", DARK);
        m.t(-q * 2.6, c.belt - 14.0, long * 0.36, 0.8, 1.8, 1.8, "brushed", W);
    });
    // the front corner of the glass follows the pillar
    let lean = (c.screen - c.doors[0].0).max(0.0);
    if pane {
        let (y0, y1) = (c.belt + 0.2, c.belt + h);
        let (a, b, e) = (1.0, if long > 20.0 && lean > 2.0 { lean + 1.0 } else { 1.0 }, long - 1.8);
        let x = -q * 1.1;
        m.pane(if q < 0.0 { [Vec3::new(x, y1, b), Vec3::new(x, y0, a), Vec3::new(x, y0, e), Vec3::new(x, y1, e)] } else { [Vec3::new(x, y1, e), Vec3::new(x, y0, e), Vec3::new(x, y0, a), Vec3::new(x, y1, b)] }, glass, cracked);
    }
    if mirror {
        m.t(q * 3.2, c.belt + 0.6, 3.6, 3.4, 1.0, 1.2, "plastic", DARK);
        m.mark(PAINT, |m| m.t(q * 5.4, c.belt + 0.2, 3.8, 5.0, 4.6, 2.0, "plastic", paint));
        m.t(q * 5.4, c.belt + 0.8, 5.0, 4.2, 3.4, 0.4, "brushed", hue(0xC8DCEA));
    }
}

/// The back of anything whose back is its own.
fn tail(m: &mut M, d: &Dress, s: &Spec, c: &Cut, l: &Livery) {
    let [w, _, len] = s.size;
    let (hw, hl) = (w * 0.5, len * 0.5);
    let y = if c.rear == Rear::Bed { 18.0 } else { 16.0 };
    m.mark(PAINT, |m| {
        m.t(0.0, 9.0, hl - 1.5, w - 3.0, y - 9.0, 3.0, "plastic", l.a);
        for q in [-1.0f32, 1.0] {
            m.t(q * (hw - 3.4), y, hl - 1.5, 6.2, c.belt - y, 3.0, "plastic", l.a);
        }
        if c.rear == Rear::Lid {
            for q in [-1.0f32, 1.0] {
                m.t(q * (hw - 7.5), y, hl - 1.5, 9.0, c.belt - y - 1.0, 2.8, "plastic", l.a);
            }
            m.t(0.0, c.belt - 1.6, c.end + 0.2, w - 6.0, 1.6, 2.0, "plastic", l.a);
        }
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (x, z) = (q * (hw - 4.0), hl + 0.3);
        let base = c.belt - 13.5;
        m.t(x, base - 0.6, hl, 6.4, 13.0, 1.0, "plastic", DARK);
        let ok = d.harm.lamps >> (2 + i) & 1 == 0;
        let side = if q < 0.0 { Lamp::Left } else { Lamp::Right };
        let glow = |l| if ok { l } else { Lamp::None };
        m.light(glow(Lamp::Tail), x, base + 3.4, z, 5.0, 4.6, 1.2, "ceramic", if ok { hue(0xE8281E) } else { hue(0x5A2422) });
        m.light(glow(side), x, base + 8.4, z, 5.0, 3.0, 1.2, "ceramic", if ok { hue(0xF0922A) } else { hue(0x5A4022) });
        m.light(glow(Lamp::Back), x, base + 0.2, z, 5.0, 2.8, 1.2, "ceramic", hue(0xE8E6DE));
    }
    let droop = if d.tier == 0 { (d.h(24) - 0.5) * 8.0 } else { 0.0 } - d.harm.rear * 7.0;
    m.r(0.0, 11.0, hl + 1.8, w + 1.0, 4.6, 3.2, [0.0, 0.0, droop], l.trim.0, l.trim.1);
    if c.rear == Rear::Bed || c.rear == Rear::Van {
        plates(m, d, hl + 3.7, 11.2, 2);
    }
    if matches!(c.rear, Rear::Lid) && d.harm.glass >> 1 & 1 == 0 {
        let x = w * 0.5 - 4.6;
        m.pane([Vec3::new(-x, c.roof - 2.4, c.back), Vec3::new(-x, c.belt + 0.4, c.end), Vec3::new(x, c.belt + 0.4, c.end), Vec3::new(x, c.roof - 2.4, c.back)], hue(0xB8CCD4), d.harm.rear > 0.25);
    }
}

/// Seats, dashboard, and everything else one looks at while waiting for the light to change.
fn cabin(m: &mut M, d: &Dress, s: &Spec, c: &Cut, l: &Livery, drv: f32, _cab: f32) {
    let w = s.size[0];
    let floor = s.seats[0].at[1];
    let front = s.seats[0].at[2];
    let end = if c.rear == Rear::Bed || matches!(d.make, Make::Lorry | Make::FireEngine | Make::Ambulance) { c.doors[c.doors.len() - 1].1 + 1.0 } else { c.end.min(s.size[2] * 0.5 - 4.0) };
    m.t(0.0, floor - 0.6, (c.cowl + end) * 0.5, w - 8.0, 0.8, end - c.cowl, "carpet_office", hue(0x8A8A92));
    if matches!(c.rear, Rear::Lid | Rear::Hatch) {
        // a shelf under the rear window, and carpet in the back
        let from = s.seats[2].at[2] + 11.0;
        m.t(0.0, c.belt - 1.6, (from + c.end) * 0.5, w - 7.0, 1.2, c.end - from, "cloth", DARK.mix(W, 0.25));
        m.t(0.0, floor + 0.4, (from + s.size[2] * 0.5 - 4.0) * 0.5, w - 8.0, 6.0, s.size[2] * 0.5 - 4.0 - from, "carpet_office", hue(0x6A6A72));
    }
    // ---- dashboard
    let dash = c.cowl.max(front - 27.0);
    m.t(0.0, floor + 11.0, (dash + front - 20.0) * 0.5 - 1.0, w - 8.5, 13.0, front - 20.0 - dash + 1.0, "plastic", DARK.mix(l.seat, 0.25));
    m.t(0.0, floor + 23.6, (dash + front - 21.0) * 0.5 - 1.0, w - 8.5, 1.4, front - 21.0 - dash + 2.0, "leather", hue(0x8A8488));
    let x = drv * s.seats[0].at[0].abs();
    m.t(x, floor + 20.0, front - 21.9, 15.0, 7.0, 3.0, "plastic", DARK);
    m.t(x, floor + 26.6, front - 22.2, 15.6, 0.9, 4.0, "plastic", DARK.mix(W, 0.06));
    // two dials, read by their own light
    for (dx, r) in [(-3.4, 3.0), (3.6, 2.2)] {
        m.mark(Q_GLOW, |m| m.t(x + dx, floor + 23.6 - r, front - 20.3, r * 2.0, r * 2.0, 0.3, "plastic", hue(0x1E3A34)));
        for i in 0..7 {
            let a = (-120.0 + i as f32 * 40.0f32).to_radians();
            m.mark(Q_GLOW, |m| m.r(x + dx + a.sin() * r * 0.82, floor + 23.6 + a.cos() * r * 0.82, front - 20.05, 0.3, 0.7, 0.2, [0.0, 0.0, -a.to_degrees()], "plastic", hue(0xBFF8DC)));
        }
    }
    // the wireless, the heater, a cubby hole
    m.t(-x * 0.1, floor + 15.0, front - 20.4, 9.0, 6.4, 1.2, "plastic", hue(0x3A3D44));
    m.mark(Q_GLOW, |m| m.t(-x * 0.1, floor + 18.4, front - 19.7, 6.6, 1.8, 0.3, "plastic", hue(0xE88A3A)));
    for i in 0..3 {
        m.t(-x * 0.1 - 2.6 + i as f32 * 2.6, floor + 15.8, front - 19.6, 1.3, 1.3, 0.6, "brushed", W);
    }
    m.t(-x, floor + 14.0, front - 20.0, 13.0, 5.6, 0.6, "plastic", DARK.mix(W, 0.12));
    m.t(-x, floor + 18.2, front - 19.6, 2.4, 0.8, 0.6, "brushed", W);
    // pedals, a lever, a brake
    for (i, dx) in [-3.4, 0.0, 3.4].into_iter().enumerate().skip((d.culture == 3) as usize) {
        m.r(x + dx, floor + 3.6, front - 20.6, 2.4, 3.4, 0.7, [-38.0, 0.0, 0.0], if i == 2 { "brushed" } else { "plastic" }, if i == 2 { W } else { DARK });
    }
    m.r(0.0, floor + 6.0, front - 9.0, 0.9, 10.0, 0.9, [-12.0, 0.0, 0.0], "brushed", W);
    m.t(0.0, floor + 10.4, front - 11.0, 2.2, 2.2, 2.2, "plastic", hue(0x24262C));
    m.r(0.0, floor + 6.4, front + 3.0, 1.4, 1.4, 9.0, [22.0, 0.0, 0.0], "plastic", DARK);
    // a mirror up in the middle, and whatever they hang from it
    m.t(0.0, c.roof - 7.0, c.screen + 2.6, 9.0, 2.8, 0.8, "plastic", DARK);
    m.t(0.0, c.roof - 6.6, c.screen + 3.1, 8.2, 2.0, 0.3, "brushed", hue(0xC8DCEA));
    if d.h(33) < 0.45 {
        m.b(0.0, c.roof - 9.4, c.screen + 2.9, 0.2, 2.6, 0.2, "plastic");
        let k = hue(d.pick(34, &[0xE8D040, 0xD8387A, 0x4AA86A, 0xF0F0F0]));
        m.r(0.0, c.roof - 10.3, c.screen + 2.9, 1.3, 1.7, 0.5, [0.0, 20.0, if d.h(35) < 0.5 { 45.0 } else { 0.0 }], "plastic", k);
    }
    // ---- seats
    for q in s.seats.iter().filter(|q| matches!(q.how, How::Wheel | How::Along)) {
        let [x, y, z] = q.at;
        let f = if q.back { -1.0 } else { 1.0 };
        m.t(x, y, z - 1.0 * f, 13.0, q.h - 5.0, 12.0, "plastic", DARK);
        m.t(x, y + q.h - 5.0, z - 1.5 * f, 17.0, 4.6, 16.0, "cloth_rib", l.seat);
        m.r(x, y + q.h + 9.5, z + 8.4 * f, 17.0, 21.0, 4.0, [9.0 * f, 0.0, 0.0], "cloth_rib", l.seat);
        m.r(x, y + q.h + 22.6, z + 10.4 * f, 9.0, 6.0, 3.0, [9.0 * f, 0.0, 0.0], "cloth_rib", l.seat.scale(0.9));
        if d.tier == 0 && d.h(70 + x as i64) < 0.5 {
            // tape over the split
            m.t(x + 2.0, y + q.h - 0.35, z - 3.0, 9.0, 0.3, 3.0, "plastic", hue(0x9A9EA4));
        }
    }
}

/// An open bed with a wooden floor.
fn bed(m: &mut M, s: &Spec, c: &Cut, l: &Livery) {
    let (hw, hl) = (s.size[0] * 0.5, s.size[2] * 0.5);
    let (a, b) = (c.end + 1.0, hl - 3.0);
    m.b(0.0, 17.4, (a + b) * 0.5, s.size[0] - 6.0, 1.6, b - a, "grey_planks");
    m.mark(PAINT, |m| {
        // the back of the cab, with a window in it
        m.t(0.0, 12.0, c.end - 1.0, s.size[0] - 5.0, c.belt - 12.0, 2.6, "plastic", l.a);
        for q in [-1.0f32, 1.0] {
            m.t(q * (hw - 7.0), c.belt, c.end - 1.0, 9.0, c.roof - c.belt - 1.0, 2.6, "plastic", l.b);
        }
        m.t(0.0, c.belt - 1.4, (a + b) * 0.5 + 1.0, s.size[0] - 2.0, 0.1, 0.1, "plastic", l.a);
        for q in [-1.0f32, 1.0] {
            m.t(q * (hw - 1.7), c.belt - 0.4, (a + b) * 0.5 + 1.5, 3.8, 1.4, b - a + 3.0, "plastic", l.a.scale(1.05));
        }
    });
    m.pane([Vec3::new(-hw + 11.0, c.roof - 3.0, c.end), Vec3::new(-hw + 11.0, c.belt, c.end), Vec3::new(hw - 11.0, c.belt, c.end), Vec3::new(hw - 11.0, c.roof - 3.0, c.end)], hue(0xB8CCD4), false);
    // a bar to tie things to
    for q in [-1.0f32, 1.0] {
        m.b(q * (hw - 4.0), c.belt, c.end + 3.0, 2.0, c.roof - c.belt + 1.0, 2.0, "steel_dark");
    }
    m.b(0.0, c.roof, c.end + 3.0, s.size[0] - 6.0, 2.0, 2.0, "steel_dark");
}

/// The box of an ambulance: a stretcher, a seat beside it, shelves.
fn ward(m: &mut M, d: &Dress, s: &Spec, l: &Livery) {
    let (hw, hl) = (s.size[0] * 0.5, s.size[2] * 0.5);
    let (a, b, y0, y1) = (-15.0, hl - 0.6, 24.0, 76.0);
    let mid = (a + b) * 0.5;
    m.mark(PAINT, |m| {
        m.t(0.0, y1 - 2.6, mid, s.size[0] - 2.0, 2.6, b - a, "plastic", l.a);
        for q in [-1.0f32, 1.0] {
            m.t(q * (hw - 2.0), 40.0, mid, 2.6, y1 - 42.0, b - a, "plastic", l.a);
            // a stripe of blocks, in two colours turn about
            for i in 0..12 {
                let z = a + 3.0 + i as f32 * 7.9;
                for r in 0..2 {
                    m.t(q * (hw - 0.5), 41.0 + r as f32 * 5.0, z, 0.6, 5.0, 7.9, "plastic", if (i + r) % 2 == 0 { hue(0x2E8A4A) } else { hue(0xF0D23A) });
                }
            }
            cross(m, Vec3::new(q * (hw - 0.3), 62.0, 34.0), 11.0, if q < 0.0 { 3 } else { 1 });
        }
        m.t(0.0, 41.0, a + 1.0, s.size[0] - 4.0, y1 - 43.0, 2.4, "plastic", l.a);
    });
    m.write("AMBULANCE", Vec3::new(0.0, 36.4, -hl - 0.2), 1.0, 0, hue(0xC02A20), 0);
    m.mark(INSIDE, |m| {
        m.b(0.0, 13.0, mid, s.size[0] - 8.0, 1.0, b - a - 4.0, "tile_white");
        m.t(0.0, y1 - 3.4, mid, s.size[0] - 8.0, 0.8, b - a - 4.0, "ceramic", W);
        m.mark(Q_GLOW, |m| m.t(0.0, y1 - 3.9, mid, 5.0, 0.5, 40.0, "plastic", hue(0xE8F4FF)));
        // the stretcher
        m.b(9.0, 14.0, 34.0, 14.0, 7.0, 40.0, "steel");
        m.t(9.0, 21.0, 34.0, 17.0, 4.6, 54.0, "leather", hue(0xFFB070));
        m.t(9.0, 25.6, 56.0, 14.0, 3.0, 9.0, "cloth", hue(0xF4F4F0));
        m.t(9.0, 25.6, 28.0, 17.4, 0.8, 26.0, "cloth", hue(0x9AC8C0));
        // cupboards, and what is in them
        m.t(-24.6, 44.0, mid + 12.0, 8.0, 22.0, 56.0, "ceramic", hue(0xE8ECEE));
        for i in 0..5 {
            m.t(-20.3, 48.0 + (i % 2) as f32 * 8.0, 6.0 + i as f32 * 11.0, 0.6, 6.0, 8.0, "plastic", hue([0x9AC8C0, 0xF0F0EC, 0xC8D8E0][i % 3]));
        }
        m.b(24.0, 50.0, 60.0, 5.0, 14.0, 5.0, "brushed");
        m.mark(Q_GLOW, |m| m.t(25.6, 46.0, 14.0, 0.8, 8.0, 12.0, "screen", W));
    });
    let _ = (y0, d);
}

fn cross(m: &mut M, at: Vec3, s: f32, dir: usize) {
    let (w, d) = if dir % 2 == 1 { (0.6, s) } else { (s, 0.6) };
    m.t(at.x, at.y - s * 0.16, at.z, w, s * 0.32, d, "plastic", hue(0xC82A2A));
    let (w, d) = if dir % 2 == 1 { (0.6, s * 0.32) } else { (s * 0.32, 0.6) };
    m.t(at.x, at.y - s * 0.5, at.z, w, s, d, "plastic", hue(0xC82A2A));
}

/// The box of a box lorry.
fn load(m: &mut M, d: &Dress, s: &Spec, l: &Livery) {
    let (hw, hl) = (s.size[0] * 0.5, s.size[2] * 0.5);
    let (a, b) = (-50.0, hl - 0.4);
    let mid = (a + b) * 0.5;
    let skin = hue(0xD8DADC).mix(hue(0x9A9080), [0.4, 0.2, 0.05, 0.0, 0.0][d.tier.min(4) as usize]);
    // frame and flaps
    for q in [-1.0f32, 1.0] {
        m.b(q * 14.0, 13.0, 25.0, 4.0, 4.0, 150.0, "steel_dark");
        m.t(q * (hw - 5.0), 4.0, s.axle[1] + 17.0, 11.0, 10.0, 0.8, "plastic", DARK);
        m.b(q * (hw - 4.0), 8.0, 2.0, 1.4, 1.4, 60.0, "brushed");
        m.b(q * (hw - 4.0), 12.0, 2.0, 1.4, 1.4, 60.0, "brushed");
    }
    let n = m.q.len();
    m.disc(5.0, [-9.0, 9.0], 8, "steel", "steel", hue(0x9AA0A8));
    m.place(n, Vec3::new(-hw + 15.0, 11.0, -30.0), Quat::IDENTITY);
    m.mark(PAINT, |m| {
        // the back wall of the cab
        m.t(0.0, 18.0, -53.0, s.size[0] - 4.0, 58.0, 2.4, "plastic", l.a);
        m.t(0.0, 17.0, mid, s.size[0] - 0.4, 2.0, b - a, "plastic", skin.scale(0.8));
        m.t(0.0, 89.6, mid, s.size[0] - 0.4, 2.4, b - a, "plastic", skin);
        m.t(0.0, 19.0, a + 1.0, s.size[0] - 0.4, 71.0, 2.0, "plastic", skin);
        for q in [-1.0f32, 1.0] {
            m.t(q * (hw - 1.2), 19.0, mid, 2.0, 71.0, b - a, "plastic", skin);
            for i in 0..8 {
                m.t(q * hw, 20.0, a + 9.0 + i as f32 * 19.2, 0.6, 69.0, 1.2, "plastic", skin.scale(0.86));
            }
            for y in [19.0, 88.0] {
                m.t(q * hw, y, mid, 0.8, 2.0, b - a, "plastic", skin.scale(0.72));
            }
        }
    });
    let name = marque(d.make, d.culture, d.seed).to_uppercase();
    let firm = ["COAL AND FEED", "FRESH FISH", "REMOVALS", "DAY AND NIGHT", "BREAD DAILY", "PARTS"][(d.h(44) * 6.0) as usize % 6];
    for dir in [1usize, 3] {
        let x = if dir == 1 { hw + 0.5 } else { -hw - 0.5 };
        m.write(firm, Vec3::new(x, 60.0, mid), 2.3, dir, l.a.mix(DARK, 0.2), 0);
        m.write(&name, Vec3::new(x, 40.0, mid), 1.2, dir, hue(0x5A5E66), 0);
    }
    // lamps for the back, which the cab has not got
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        let ok = d.harm.lamps >> (2 + i) & 1 == 0;
        let side = if q < 0.0 { Lamp::Left } else { Lamp::Right };
        m.b(q * (hw - 10.0), 10.0, hl - 0.6, 16.0, 5.0, 2.0, "steel_dark");
        m.light(if ok { Lamp::Tail } else { Lamp::None }, q * (hw - 6.0), 10.6, hl + 0.7, 5.0, 3.8, 1.0, "ceramic", hue(0xE8281E));
        m.light(if ok { side } else { Lamp::None }, q * (hw - 11.4), 10.6, hl + 0.7, 4.0, 3.8, 1.0, "ceramic", hue(0xF0922A));
        m.light(if ok { Lamp::Back } else { Lamp::None }, q * (hw - 15.6), 10.6, hl + 0.7, 3.0, 3.8, 1.0, "ceramic", hue(0xE8E6DE));
    }
    m.b(0.0, 5.0, hl - 2.0, s.size[0] - 10.0, 3.4, 2.4, "hazard");
    plates(m, d, hl + 0.6, 12.4, 2);
}

/// The working end of a fire engine: lockers, hoses, a pump panel, ladders over the top.
fn pump(m: &mut M, s: &Spec, l: &Livery) {
    let (hw, hl) = (s.size[0] * 0.5, s.size[2] * 0.5);
    let (a, b) = (-30.0, hl - 1.0);
    let mid = (a + b) * 0.5;
    let zr = s.axle[1];
    m.t(0.0, 14.0, mid, s.size[0] - 22.0, 40.0, b - a - 2.0, "steel_dark", DARK);
    m.mark(PAINT, |m| {
        m.t(0.0, 60.0, mid, s.size[0], 2.2, b - a, "plastic", l.a);
        m.t(0.0, 14.0, a, s.size[0] - 4.0, 62.0, 2.0, "plastic", l.a);
        for q in [-1.0f32, 1.0] {
            let x = q * (hw - 1.5);
            for (z0, z1, y) in [(a, zr - 16.5, 13.0), (zr - 16.5, zr + 16.5, 31.0), (zr + 16.5, b, 13.0)] {
                m.t(x, y, (z0 + z1) * 0.5, 3.0, 61.0 - y, z1 - z0, "plastic", l.a);
            }
            m.t(q * (hw + 0.1), 28.0, mid - 2.0, 0.5, 5.0, b - a, "plastic", l.b);
            m.t(q * (hw + 0.1), 28.0, -56.0, 0.5, 5.0, 50.0, "plastic", l.b);
        }
        m.t(0.0, 14.0, b - 0.6, s.size[0] - 2.0, 47.0, 2.0, "plastic", l.a);
    });
    for q in [-1.0f32, 1.0] {
        // shutters over the lockers
        for i in 0..2 {
            let z = -13.0 + i as f32 * 24.0;
            m.t(q * (hw + 0.2), 34.0, z, 0.8, 24.0, 21.0, "corrugated", hue(0xE8EAEE));
            m.b(q * (hw + 0.8), 35.0, z, 0.8, 1.2, 7.0, "brushed");
        }
        // the pump: brass mouths and dials
        m.t(q * (hw + 0.2), 14.0, -16.0, 0.8, 15.0, 22.0, "brushed", W);
        for i in 0..2 {
            let n = m.q.len();
            m.disc(3.4, [-2.0, 2.0], 8, "brass", "brass", W);
            m.place(n, Vec3::new(q * (hw + 1.0), 19.0, -22.0 + i as f32 * 9.0), Quat::IDENTITY);
        }
        for i in 0..3 {
            m.t(q * (hw + 0.7), 24.0, -9.0 + i as f32 * 0.1, 0.4, 3.0, 3.0, "ceramic", W);
        }
        // hoses, rolled
        m.t(q * (hw - 14.0), 62.0, 30.0, 12.0, 5.0, 46.0, "cloth_rib", hue(0xD8CDB0));
        m.t(q * (hw - 14.0), 66.0, 30.0, 9.0, 3.0, 42.0, "cloth_rib", hue(0xC8483A));
    }
    // two ladders, one upon the other
    for (n, y) in [70.0f32, 74.0].into_iter().enumerate() {
        let half = 9.0 - n as f32 * 1.6;
        for q in [-1.0, 1.0] {
            m.b(q * half, y, 22.0, 1.8, 2.6, 128.0, "brushed");
        }
        for i in 0..14 {
            m.b(0.0, y + 0.6, -36.0 + i as f32 * 9.0, half * 2.0, 1.2, 1.4, "brushed");
        }
    }
    for z in [-20.0, 72.0] {
        m.b(0.0, 62.0, z, 26.0, 8.0, 3.0, "steel_dark");
    }
    m.write("FIRE", Vec3::new(0.0, 48.0, b + 0.6), 2.4, 2, l.b, 0);
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        let _ = i;
        m.light(Lamp::Tail, q * (hw - 6.0), 18.0, b + 0.8, 5.0, 5.0, 1.0, "ceramic", hue(0xE8281E));
        m.light(if q < 0.0 { Lamp::Left } else { Lamp::Right }, q * (hw - 6.0), 24.0, b + 0.8, 5.0, 4.0, 1.0, "ceramic", hue(0xF0922A));
        m.light(Lamp::Back, q * (hw - 6.0), 14.0, b + 0.8, 5.0, 3.0, 1.0, "ceramic", hue(0xE8E6DE));
    }
    m.b(0.0, 9.0, hl + 0.4, s.size[0], 4.0, 3.0, "hazard");
    m.b(0.0, 5.0, hl + 3.0, s.size[0] - 18.0, 1.4, 7.0, "grate");
}

/// Words, stripes and signs: whatever says what it is for.
fn badges(m: &mut M, d: &Dress, s: &Spec, c: &Cut) {
    let hw = s.size[0] * 0.5;
    match d.make {
        Make::Taxi => {
            m.t(0.0, c.roof + 0.2, 4.0, 20.0, 1.0, 7.0, "plastic", DARK);
            m.mark(Q_GLOW, |m| m.t(0.0, c.roof + 1.2, 4.0, 18.0, 6.0, 5.0, "plastic", hue(0xFFE9A0)));
            for dir in [0usize, 2] {
                m.write("TAXI", Vec3::new(0.0, c.roof + 4.2, if dir == 0 { 1.3 } else { 6.7 }), 0.95, dir, hue(0x1E2024), 0);
            }
            if d.culture != 3 {
                // squares along the side
                for q in [-1.0f32, 1.0] {
                    for i in 0..19 {
                        for r in 0..2 {
                            if (i + r) % 2 == 0 {
                                m.t(q * (hw + 0.25), 19.0 + r as f32 * 2.4, -28.0 + i as f32 * 2.8, 0.4, 2.4, 2.8, "plastic", hue(0x1E2024));
                            }
                        }
                    }
                }
            }
        }
        Make::Cruiser => {
            for dir in [1usize, 3] {
                let x = if dir == 1 { hw + 0.35 } else { -hw - 0.35 };
                m.write("WATCH", Vec3::new(x, 22.0, -3.0), 1.5, dir, if d.culture == 3 { hue(0xE8EAEE) } else { hue(0x24407C) }, 0);
            }
            m.write("WATCH", Vec3::new(0.0, c.hood + 0.1, -hw - 22.0), 1.6, 4, if d.culture == 3 { hue(0xE8EAEE) } else { hue(0x24407C) }, 0);
        }
        Make::FireEngine => m.write("FIRE", Vec3::new(0.0, c.belt - 7.0, -s.size[2] * 0.5 - 1.2), 1.2, 0, hue(0xF0D25A), 0),
        // the rich of the neon city like to be seen coming
        _ if d.culture == 3 && d.tier >= 3 => {
            let k = hue(d.pick(45, &[0x2AE8E0, 0xFF3D91, 0x9A5AFF]));
            for q in [-1.0f32, 1.0] {
                m.mark(Q_GLOW, |m| m.t(q * (hw - 5.0), 5.4, 0.0, 0.9, 0.9, s.size[2] * 0.42, "plastic", k));
            }
        }
        _ => {}
    }
}

/// Every piece of a vehicle, the bent ones bent.
pub fn build(d: &Dress) -> Vec<Piece> {
    let mut k = Shop { seed: d.seed, out: vec![] };
    if d.make.spec().power == Power::Motor && !d.make.spec().leans() { car(&mut k, d) } else { super::carts::build(&mut k, d) }
    crumple(&mut k.out, d);
    k.out
}

/// Push in what has been hit. Whole panels go, each a little differently from the next.
fn crumple(v: &mut [Piece], d: &Dress) {
    let h = d.harm;
    if h.front.max(h.rear).max(h.left).max(h.right) < 0.05 {
        return;
    }
    let half = d.make.spec().half() * 32.0;
    let mut n = 0i64;
    for p in v.iter_mut().filter(|p| !matches!(p.joint, Joint::Wheel(_) | Joint::Steer | Joint::Speed | Joint::Fuel)) {
        for q in p.quads.chunks_mut(6) {
            n += 1;
            let mid = q.iter().flat_map(|q| q.p).sum::<Vec3>() / (q.len() * 4) as f32 + p.at;
            let k = |i: i64| d.h(900 + n * 3 + i) * 1.3;
            // how near each end or side it is
            let near = |far: f32, reach: f32| (1.0 - far / reach).clamp(0.0, 1.0);
            let by = Vec3::new(
                (h.left * near(mid.x + half.x, 9.0) - h.right * near(half.x - mid.x, 9.0)) * 5.0 * k(0),
                -(h.front * near(mid.z + half.z, 26.0) + h.rear * near(half.z - mid.z, 26.0)) * 3.0 * (k(1) - 0.4),
                (h.front * near(mid.z + half.z, 30.0) - h.rear * near(half.z - mid.z, 30.0)) * 11.0 * (0.5 + 0.5 * k(2)),
            );
            let turn = Quat::from_euler(glam::EulerRot::YXZ, (k(0) - 0.65) * 0.16, (k(1) - 0.65) * 0.16, (k(2) - 0.65) * 0.16);
            let w = (by.length() / 6.0).min(1.0);
            let turn = Quat::IDENTITY.slerp(turn, w);
            for q in q.iter_mut() {
                q.p.iter_mut().for_each(|v| *v = mid - p.at + turn * (*v + p.at - mid) + by);
                q.n = turn * q.n;
            }
        }
    }
}

/// All of it in one piece, standing still: for the bag, the shop window and the drawing board.
pub fn still(d: &Dress) -> Vec<Quad> {
    build(d)
        .into_iter()
        .flat_map(|p| {
            let t = Quat::from_rotation_x(p.tilt);
            p.quads.into_iter().map(move |mut q| {
                q.p.iter_mut().for_each(|v| *v = p.at + t * *v);
                q.n = t * q.n;
                q.flags &= Q_BLEND | Q_GLOW;
                q
            })
        })
        .collect()
}

/// What a car, cart, bicycle or boat among the furniture is a picture of, when there is no yard to
/// stand it in.
pub fn kerbside(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<Quad> {
    still(&Dress { make: crate::life::drive::make_of(kind, culture, tier, seed), culture, tier, seed, harm: Harm::default(), load: fill * 0.5 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_make_has_a_body_with_all_its_pieces() {
        for make in Make::ALL {
            let s = make.spec();
            for (tier, culture, bad) in [(0, 2, 0.0), (2, 3, 0.0), (4, 2, 0.0), (1, 3, 0.9), (3, 6, 0.4)] {
                let d = Dress { make: *make, culture, tier, seed: 77 + tier as u32, harm: Harm { front: bad, rear: bad * 0.5, left: bad, ..Default::default() }, load: 0.7 };
                let v = build(&d);
                let n: usize = v.iter().map(|p| p.quads.len()).sum();
                assert!((60..4200).contains(&n), "{}: {n} faces", s.name);
                for p in &v {
                    assert!(!p.quads.is_empty(), "{}: nothing on {:?}", s.name, p.joint);
                    for q in &p.quads {
                        assert!(q.p.iter().all(|v| v.is_finite() && (*v + p.at).length() < 190.0) && q.n.is_finite(), "{} {:?}", s.name, p.joint);
                    }
                }
                let has = |j: Joint| v.iter().any(|p| p.joint == j);
                assert!(has(Joint::Body));
                if s.axle[3] > 0.0 && s.power != Power::Hands {
                    // (a cart with one axle has a horse where the other would be)
                    assert!((has(Joint::Wheel(0)) || s.team == 1) && has(Joint::Wheel(2)), "{} has no wheels", s.name);
                }
                if s.power == Power::Motor {
                    let lit = |l: Lamp| v.iter().flat_map(|p| &p.quads).any(|q| q.flags >> LAMP & 7 == l as u8 && q.flags & Q_BLEND == 0);
                    assert!(lit(Lamp::Head) && lit(Lamp::Tail) && lit(Lamp::Left) && lit(Lamp::Right), "{} would drive about in the dark", s.name);
                }
            }
        }
    }

    #[test]
    fn numbers_and_names() {
        let mut seen = std::collections::HashSet::new();
        for s in 0..400 {
            seen.insert(plate(2, s * 7919));
        }
        assert!(seen.len() > 380);
        assert!("AZ09-".chars().all(|c| glyph(c) != 0) && glyph('0') == 0b111_101_101_101_111);
    }
}
