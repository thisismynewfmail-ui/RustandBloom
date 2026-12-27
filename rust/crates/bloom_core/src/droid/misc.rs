//! Service machines: whatever is neither a man nor a woman and has a job. A vacuum cleaner, a street sweeper, a mule, a
//! kettle that comes when it is called. Each of them has a head, and somebody in it.
//!
//! No two of them have anything in common but their sockets, so each brings whatever draws it (`Art`). The first ten are
//! here, the other ten in `droid/trade.rs`.

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff, FINE};
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{Unwrap, V, W, WHITE};
use crate::body::paint::GLOW;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::civ::style::{DEEP, GRAU, HEARTH, KURO, METRO, SALT, YUKI};
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use crate::rng::hash01;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// What draws one: its parts, what is painted on them, and its face.
#[derive(Debug)]
pub struct Art {
    pub part: fn(&mut Kit),
    pub paint: fn(&mut Canvas, &Coat, Seat),
    pub face: fn(&Mask, &FaceState) -> Canvas,
}
fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { super::book::Art::Misc(a) => a, _ => match MODELS[0].art { super::book::Art::Misc(a) => a, _ => unreachable!("it is one of these") } }
}
pub fn draw(k: &mut Kit) {
    (art(&k.l).part)(k)
}
pub fn colour(c: &mut Canvas, q: &Coat, seat: Seat) {
    (art(q.l).paint)(c, q, seat)
}
pub fn mien(m: &Mask, st: &FaceState) -> Canvas {
    (art(&m.head).face)(m, st)
}

const fn both<const N: usize>(a: &[Model], b: &[Model]) -> [Model; N] {
    let mut all = [a[0]; N];
    let mut i = 0;
    while i < N {
        all[i] = if i < a.len() { a[i] } else { b[i - a.len()] };
        i += 1;
    }
    all
}
pub static MODELS: [Model; FIRST.len() + super::trade::SECOND.len()] = both(&FIRST, &super::trade::SECOND);

/// What none of them is any different in, unless it says so.
const PLAIN: Paint = Paint { shell: 0xC8C8C4, second: 0x5A6068, trim: 0xB83028, joint: 0x9AA2AC, rubber: 0x232326, glow: 0xFFD080, livery: Livery::Plain, badge: Badge::None };
macro_rules! rover {
    ($id:literal $name:literal $maker:literal $price:literal $common:literal $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] $gear:ident $arms:literal $voice:ident
        Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($m:tt)* } $part:ident $paint:ident $face:ident) => {
        Model {
            id: $id, name: $name, maker: $maker, blurb: $blurb, build: Build { $($b)* ..HIM }, paint: Paint { $($p)* ..PLAIN }, can: Can { $($c)* ..CAN }, mind: Mind { $($m)* ..MIND },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::$gear, arms: $arms, voice: Voice::$voice,
            art: super::book::Art::Misc(&Art { part: $part, paint: $paint, face: $face }),
        }
    };
}

/// Whoever is short of a name for it writes down what it does. These are the first ten.
pub const FIRST: [Model; 10] = [
    rover!("gutterbrush" "Gutterbrush" "Corporation Works" 1150.0 7.0 "Follows the kerb from the depot to the river and back again, and has done since before the kerb was there. It has asked where all the dirt comes from, and has been told."
        ["diligent" "steady" "daydreamer" "stubborn"] [Labourer Caretaker Servant] [METRO KURO SALT] Tracks false It
        Build { tall: 95.9, kilos: 74.0, mould: Some(&GUTTER_CAST), neck: 9.6 * 53.0 / GUTTER, } Paint { shell: 0xC6B048, second: 0xCFCEC8, trim: 0xB86A2C, joint: 0x7C8088, rubber: 0x232326, glow: 0xF8A838, }
        Can { speed: 0.72, lift: 0.5, guard: 0.5, sight: 0.9, } Mind { consc: 0.86, open: 0.44, extra: 0.36, neuro: 0.34, novelty: 0.22, }
        gutter gutter_paint gutter_face),
    rover!("skimmer" "Skimmer" "Halcyon Domestic" 210.0 9.0 "Goes under things. There is a wedding ring going round in its tank, and it has asked in every house in the street whose it is."
        ["tidy" "shy" "diligent" "anxious"] [Servant Caretaker Waiter] [METRO KURO YUKI] Skirt false It
        Build { tall: 26.9, kilos: 6.5, mould: Some(&SKIM_CAST), neck: 1.4 * 53.0 / SKIM, } Paint { shell: 0x86AFA0, second: 0xD8CDB4, trim: 0xD4623E, joint: 0xA8B0B8, rubber: 0x26282A, glow: 0x5CE6D2, }
        Can { speed: 0.62, lift: 0.08, guard: 0.1, hearing: 1.2, } Mind { consc: 0.88, extra: 0.22, neuro: 0.66, empathy: 0.62, agree: 0.72, novelty: 0.34, }
        skim skim_paint skim_face),
    rover!("pathfinder" "Pathfinder" "Meridian Survey" 1900.0 2.5 "Sent out to see what was on the other side of the plain, and to come back and say. It did come back. By then nobody had the job of being told."
        ["curious" "brave" "loner" "clever"] [Explorer Scientist Courier Miner] [METRO DEEP GRAU] Wheels false It
        Build { tall: 96.9, kilos: 58.0, mould: Some(&PATH_CAST), neck: 13.0 * 53.0 / PATH, } Paint { shell: 0xB9B4A6, second: 0xC88C30, trim: 0xC8502E, joint: 0x9AA2AC, rubber: 0x26272A, glow: 0xA8D4FF, }
        Can { speed: 0.58, lift: 0.35, guard: 0.22, sight: 1.9, } Mind { open: 0.90, novelty: 0.88, neuro: 0.38, extra: 0.30, learn: 0.86, bond: 0.72, stray: 0.7, }
        path path_paint path_face),
    rover!("topiary" "Topiary" "Verrall & Son, Seedsmen" 640.0 5.0 "Cuts hedges into birds. It was told birds, once, by somebody who has since moved away, and it has not been told anything else."
        ["gentle" "diligent" "dreamy" "loner"] [Gardener Caretaker Farmer Beekeeper] [METRO YUKI HEARTH] Wheels true It
        Build { tall: 137.5, kilos: 66.0, mould: Some(&TOPI_CAST), neck: 4.0 * 53.0 / TOPI, } Paint { shell: 0x3E6A44, second: 0x9AA4A2, trim: 0xB48A44, joint: 0x8E969A, rubber: 0x232326, glow: 0xDCF07A, }
        Can { speed: 0.66, lift: 0.55, deft: 1.25, hit: 1.6, guard: 0.12, } Mind { consc: 0.80, open: 0.72, extra: 0.20, agree: 0.70, aggro: 0.12, empathy: 0.66, passion: 0.62, novelty: 0.24, }
        topi topi_paint topi_face),
    rover!("pane" "Pane" "Clearview Ladderless" 390.0 6.0 "Does the outsides of windows, and so it has seen a good deal. People have taken to drawing the curtains. It does those panes twice."
        ["curious" "shy" "diligent" "daydreamer"] [Caretaker Servant Glazier Painter] [METRO KURO] Paws true It
        Build { tall: 103.1, kilos: 14.0, mould: Some(&PANE_CAST), neck: 2.6 * 53.0 / PANE, } Paint { shell: 0x4A90BE, second: 0xD6DBDC, trim: 0xE4BE48, joint: 0xB0B8C0, rubber: 0x93392E, glow: 0xBFF4FF, }
        Can { speed: 0.70, lift: 0.18, deft: 0.8, hit: 0.35, guard: 0.05, sight: 1.4, } Mind { consc: 0.78, open: 0.78, extra: 0.30, agree: 0.70, neuro: 0.72, empathy: 0.82, novelty: 0.62, aggro: 0.10, passion: 0.60, }
        pane pane_paint pane_face),
    rover!("mutt" "Mutt" "Ironside Kennels" 880.0 5.0 "Has guarded the same gate for eleven years. The yard behind it was sold, then cleared, then built over, and nobody has told it that it may stop."
        ["disciplined" "stubborn" "blunt" "loner"] [Guard Hunter Herder Soldier] [METRO KURO SALT DEEP] Paws true It
        Build { tall: 141.0, kilos: 62.0, mould: Some(&MUTT_CAST), neck: 4.4, } Paint { shell: 0x58626C, second: 0x33383E, trim: 0xA02C24, joint: 0x9AA0A6, rubber: 0x202124, glow: 0xFF6A3A, }
        Can { speed: 1.45, lift: 0.45, deft: 0.12, hit: 2.4, guard: 0.62, sight: 1.1, hearing: 2.4, } Mind { consc: 0.92, open: 0.22, extra: 0.26, agree: 0.26, neuro: 0.40, aggro: 0.78, bond: 0.92, self_control: 0.80, novelty: 0.12, empathy: 0.34, }
        mutt mutt_paint mutt_face),
    rover!("tetanus" "Tetanus" "Nobody" 95.0 6.0 "Put itself together out of what it was given to sort. It can tell iron from copper in the dark, and copper from tin. There is one drawer it will not open in front of people."
        ["clever" "messy" "sceptical" "joker"] [Labourer Smith Mechanic Trader] [SALT KURO DEEP GRAU] Tracks true It
        Build { tall: 115.6, kilos: 118.0, mould: Some(&TETA_CAST), neck: 2.6 * 53.0 / TETA, } Paint { shell: 0x72785A, second: 0xA4A8A8, trim: 0xB03A2C, joint: 0x9CA0A2, rubber: 0x242424, glow: 0xFFE49A, }
        Can { speed: 0.55, lift: 1.5, deft: 0.7, hit: 1.5, guard: 0.34, sight: 1.1, } Mind { consc: 0.48, open: 0.80, extra: 0.62, agree: 0.44, neuro: 0.48, learn: 0.78, bond: 0.74, novelty: 0.70, aggro: 0.42, stray: 1.0, }
        teta teta_paint teta_face),
    rover!("drain" "Drain" "Corporation Works" 720.0 5.0 "Was let down a manhole on the end of a line by two men who then went to lunch. It has done the whole of the north side since. It says one gets used to the dark, and that it is not really quiet."
        ["steady" "loner" "stubborn" "superstitious"] [Labourer Miner Caretaker Engineer] [METRO SALT KURO] Tracks false It
        Build { tall: 76.3, kilos: 88.0, mould: Some(&DRAIN_CAST), neck: 2.3 * 53.0 / DRAIN, } Paint { shell: 0xC65F24, second: 0x5A625E, trim: 0xD8B038, joint: 0x9AA29E, rubber: 0x1E201E, glow: 0xDCFFD4, }
        Can { speed: 0.50, lift: 0.7, guard: 0.72, sight: 0.8, hearing: 1.7, hit: 1.3, } Mind { consc: 0.80, open: 0.46, extra: 0.16, agree: 0.52, neuro: 0.42, self_control: 0.78, bond: 0.66, novelty: 0.40, }
        drain drain_paint drain_face),
    rover!("burro" "Burro" "Alforja Hermanos" 560.0 6.0 "Goes up over the pass with salt, and comes down with wool. It carries its own leading-rope, coiled, in case somebody should ever care to walk with it."
        ["steady" "gentle" "stubborn" "reserved"] [Porter Courier Trader Herder] [DEEP SALT YUKI HEARTH GRAU] Paws true It
        Build { tall: 158.0, kilos: 96.0, mould: Some(&BURRO_CAST), neck: 6.6, } Paint { shell: 0x7E6855, second: 0xD6C9AE, trim: 0x6E4228, joint: 0xBC9A56, rubber: 0x2A2420, glow: 0xF0A848, }
        Can { speed: 0.92, lift: 3.2, deft: 0.08, hit: 1.6, guard: 0.18, hearing: 2.6, sight: 1.05, } Mind { consc: 0.82, open: 0.40, extra: 0.28, agree: 0.80, neuro: 0.22, self_control: 0.92, bond: 0.90, empathy: 0.74, aggro: 0.10, novelty: 0.20, passion: 0.36, }
        burro burro_paint burro_face),
    rover!("pathlight" "Lantern" "Society of Lamplighters" 480.0 5.0 "Walks people home. There is a ring on the post to hold on to, and it is worn thin on one side. It always goes back by itself, and it does not hurry."
        ["kind" "steady" "night owl" "romantic"] [Guard Caretaker Porter Courier] [METRO KURO HEARTH YUKI] Wheels false It
        Build { tall: 159.4, kilos: 54.0, mould: Some(&PATHL_CAST), neck: 2.0 * 53.0 / PATHL, } Paint { shell: 0x2C3E36, second: 0x6A9A86, trim: 0xC09A48, joint: 0x9AA0A0, rubber: 0x222422, glow: 0xFFA034, }
        Can { speed: 0.80, lift: 0.12, guard: 0.30, sight: 1.3, } Mind { consc: 0.80, open: 0.66, extra: 0.52, agree: 0.88, neuro: 0.36, empathy: 0.92, bond: 0.80, passion: 0.72, novelty: 0.30, aggro: 0.06, }
        light light_paint light_face),
];

// ---------------------------------------------------------------- a bench of their own
// Whatever rolls has no legs, and the room they would have on the picture is its own: two more boxes of paint, and
// wider pieces of plate than a chest has. What goes on all fours has to make do with a chest's.

/// How large it came out, when it was drawn `high` texels high: a texel of the drawing.
pub fn unit(k: &Kit, high: f32) -> f32 {
    if k.seat == Seat::Head { k.s.head_h / high } else { k.k * 53.0 / high }
}
/// Whatever `f` draws about nought, set down at `at` and turned by `q`.
pub fn set(k: &mut Kit, at: Vec3, q: Quat, f: impl FnOnce(&mut Kit)) {
    let (n, m) = (k.b.v.len(), k.f.v.len());
    f(k);
    for v in k.b.v[n..].iter_mut().chain(k.f.v[m..].iter_mut()) {
        v.p = at + q * v.p;
    }
}
/// With another box of paints: the ones a leg would have had. Only for a torso that has no legs.
pub fn dipped(k: &mut Kit, box_: Seat, f: impl FnOnce(&mut Kit)) {
    let (was, n) = (std::mem::replace(&mut k.seat, box_), k.b.v.len());
    f(k);
    k.polish(n);
    k.seat = was;
}
/// Is piece `n` of it still on? `loose` is how far it stands out: what stands out goes first.
pub fn there(k: &Kit, n: i64, loose: f32) -> bool {
    hash01(k.l.seed as u64 ^ 0x1005E, &[n]) >= (((shell::age(&k.l) - 2.2) * 0.36).clamp(0.0, 0.78) * loose)
}

/// A piece of the picture that one shell has to itself: where its corner is, how many texels go to its front (and its
/// back) and to either side, and how many rows there are of it.
#[derive(Clone, Copy, Debug)]
pub struct Skin { pub x: i32, pub y: i32, pub front: i32, pub side: i32, pub rows: i32 }
/// A slice of such a shell: its row, how high it lies, half its width, how far it goes forward and back, and what is off
/// its corners.
pub type Cut = [f32; 6];
fn slice(c: &Cut) -> Sec {
    Sec { y: c[1], cx: 0.0, cz: 0.0, hw: c[2], hf: c[3], hb: c[4], ch: c[5], bu: 0.0 }
}
/// The slices of a drawing in texels brought to the size it came out.
pub fn cuts<const N: usize>(u: f32, p: [Cut; N]) -> [Cut; N] {
    p.map(|c| [c[0], c[1] * u, c[2] * u, c[3] * u, c[4] * u, c[5] * u])
}
/// Plate, bent round: one slice after another, from the top down, with a lid at either end if it is to have one.
pub fn wall(k: &mut Kit, s: Skin, p: &[Cut], lids: [Option<Dab>; 2], w: W) {
    let uv = Unwrap { x: s.x as f32, y: s.y as f32, front: s.front as f32, side: s.side as f32 };
    let sec = |r: f32| slice(p.iter().min_by(|a, b| (a[0] - r).abs().total_cmp(&(b[0] - r).abs())).expect("a slice"));
    let at: Vec<f32> = p.iter().map(|c| c[0]).collect();
    k.b.loft(&at, &sec, &|_| 0.0, &|_, _| w, uv, None);
    if shell::open(&k.l) {
        // (the same again, a little further in and dark)
        let (n, t) = (k.b.v.len(), 0.22 * k.k);
        k.b.loft(&at, &sec, &|_| -t, &|_, _| w, uv, None);
        k.b.v[n..].iter_mut().for_each(|v| v.c = [38, 35, 33, 255]);
    }
    // (toward the end there is nothing left for a lid to be fixed to)
    let whole = shell::age(&k.l) < 3.3;
    for (c, d, up) in [(p[0], lids[0], true), (p[p.len() - 1], lids[1], false)] {
        if let Some(d) = d.filter(|_| whole) {
            k.lid_of(&slice(&c), 0.0, up, d, w);
        }
    }
}

/// A flat piece of plate with a picture on one side of it: its middle, which way the picture runs (to the right of whoever
/// looks at it, and up), how wide, how high, how thick. The picture is all of `at`: a corner and a size, in texels.
#[allow(clippy::too_many_arguments)]
pub fn board(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, size: Vec2, thick: f32, at: (i32, i32, i32, i32), edge: Dab, w: W) {
    let (r, u) = (right.normalize_or(Vec3::X), up.normalize_or(Vec3::Y));
    let out = r.cross(u);
    let q = Quat::from_mat3(&Mat3::from_cols(r, u, out));
    // (of no thickness at all, it is cut out as it is painted, and dark behind)
    if thick > 0.0 { k.plate(c - out * thick * 0.5, Vec3::new(size.x, size.y, thick), q, edge, w); }
    let p = |x: f32, y: f32| c + r * x * size.x * 0.5 + u * y * size.y * 0.5 + out * 0.02 * k.k;
    let t = |x: f32, y: f32| Vec2::new(at.0 as f32 + 0.02 + x * (at.2 as f32 - 0.04), at.1 as f32 + 0.02 + y * (at.3 as f32 - 0.04));
    let v = [p(-1.0, 1.0), p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0)];
    k.flat(v, [t(0.0, 0.0), t(0.0, 1.0), t(1.0, 1.0), t(1.0, 0.0)], out, w, WHITE);
    if thick <= 0.0 { k.flat(v.map(|p| p - out * 0.07 * k.k), [t(0.0, 0.0), t(0.0, 1.0), t(1.0, 1.0), t(1.0, 0.0)], -out, w, [92, 92, 96, 255]); }
}
/// A ring of `n` flat pieces: a rim, a guard, a hoop round a barrel. `r` is its outer half width, `deep` how much of it
/// there is toward the middle, `wide` how long it is along its axis.
#[allow(clippy::too_many_arguments)]
pub fn hoop(k: &mut Kit, c: Vec3, axis: Vec3, r: f32, deep: f32, wide: f32, n: usize, d: Dab, w: W) {
    let (q, uv, h) = (along(axis), k.dab(d), wide * 0.5);
    for j in 0..n {
        let dir = |j: usize| { let t = j as f32 / n as f32 * TAU; q * Vec3::new(t.sin(), 0.0, -t.cos()) };
        let (a, b, up) = (dir(j), dir(j + 1), q * Vec3::Y);
        let p = |d: Vec3, r: f32, y: f32| c + d * r + up * y;
        let u = |a: f32, b: f32| [uv + Vec2::new(a, b), uv + Vec2::new(a, b + 2.0), uv + Vec2::new(a + 2.6, b + 2.0), uv + Vec2::new(a + 2.6, b)];
        let (i, x) = (r - deep, (j % 3) as f32 * 1.4);
        k.flat([p(a, r, h), p(a, r, -h), p(b, r, -h), p(b, r, h)], u(x, 1.0), a + b, w, WHITE);
        k.flat([p(a, i, h), p(a, i, -h), p(b, i, -h), p(b, i, h)], u(x, 4.0), -(a + b), w, [205, 205, 208, 255]);
        k.flat([p(a, r, h), p(a, i, h), p(b, i, h), p(b, r, h)], u(x, 0.0), up, w, WHITE);
        k.flat([p(a, r, -h), p(a, i, -h), p(b, i, -h), p(b, r, -h)], u(x, 3.0), -up, w, WHITE);
    }
}

/// Wire, along some points: three-sided, because it is thin. `round`: the last of them is joined to the first.
pub fn wire(k: &mut Kit, p: &[Vec3], r: f32, closed: bool, d: Dab, w: &dyn Fn(f32) -> W) {
    let (n, uv) = (p.len(), k.dab(d));
    let at = |i: i64| if closed { p[i.rem_euclid(n as i64) as usize] } else { p[i.clamp(0, n as i64 - 1) as usize] };
    let ring = |i: i64| -> [Vec3; 3] {
        let dir = (at(i + 1) - at(i - 1)).normalize_or(Vec3::Y);
        let side = dir.cross(if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize_or(Vec3::X);
        let up = side.cross(dir);
        [0.0f32, 1.0, 2.0].map(|j| { let a = (j / 3.0 + 0.25) * TAU; at(i) + (side * a.cos() + up * a.sin()) * r })
    };
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        let (a, b) = (ring(i as i64), ring(i as i64 + 1));
        let (ta, tb) = (i as f32 / last as f32, (i + 1) as f32 / last as f32);
        let m = (at(i as i64) + at(i as i64 + 1)) * 0.5;
        for j in 0..3 {
            let e = (j + 1) % 3;
            let q = [V { p: a[j], uv: uv + Vec2::new(j as f32 * 2.0 + 0.5, 1.0), w: w(ta), c: WHITE }, V { p: b[j], uv: uv + Vec2::new(j as f32 * 2.0 + 0.5, 5.0), w: w(tb), c: WHITE }, V { p: b[e], uv: uv + Vec2::new(j as f32 * 2.0 + 2.0, 5.0), w: w(tb), c: WHITE }, V { p: a[e], uv: uv + Vec2::new(j as f32 * 2.0 + 2.0, 1.0), w: w(ta), c: WHITE }];
            let out = (a[j] + a[e] + b[j] + b[e]) * 0.25 - m;
            if (q[2].p - q[0].p).cross(q[3].p - q[1].p).dot(out) >= 0.0 { k.b.quad(q[0], q[1], q[2], q[3]) } else { k.b.quad(q[3], q[2], q[1], q[0]) }
        }
    }
}
/// A spring, so thin that it is drawn as wire.
#[allow(clippy::too_many_arguments)]
pub fn spring(k: &mut Kit, a: Vec3, b: Vec3, r: f32, turns: f32, thick: f32, d: Dab, wa: W, wb: W) {
    let (q, n) = (along(a - b), (turns * 8.0) as usize);
    let p: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let g = t * turns * TAU; a.lerp(b, t) + q * Vec3::new(g.sin() * r, 0.0, g.cos() * r) }).collect();
    wire(k, &p, thick, false, d, &|t| if t < 0.5 { wa } else { wb });
}
/// A chain, link by link, hanging from the first of some points along the rest.
pub fn links(k: &mut Kit, p: &[Vec3], size: f32, d: Dab, w: W) {
    for (i, v) in p.windows(2).enumerate() {
        let q = along(v[1] - v[0]) * Quat::from_rotation_y(if i % 2 == 0 { 0.0 } else { TAU * 0.25 });
        let (c, h) = ((v[0] + v[1]) * 0.5, v[0].distance(v[1]) * 0.5 + size * 0.16);
        for (x, y, sx, sy) in [(-0.30f32, 0.0f32, 0.16f32, 1.0f32), (0.30, 0.0, 0.16, 1.0)] { k.plate(c + q * Vec3::new(x * size, y, 0.0), Vec3::new(sx * size, sy * h * 1.7, 0.18 * size), q, d, w); }
        for y in [-1.0f32, 1.0] { k.plate(c + q * Vec3::Y * y * h * 0.86, Vec3::new(0.62 * size, 0.17 * size, 0.18 * size), q, d, w); }
    }
}
/// The living face on something round, `r` its half width and half height: its corners fall off it. `deep` is how far the
/// middle of it stands out.
pub fn porthole(k: &mut Kit, c: Vec3, r: Vec2, deep: f32, n: usize) {
    let f = FACE as f32;
    let at = |i: usize, j: usize| { let (q, a) = (i as f32 / 3.0, j as f32 / n as f32 * TAU); let (x, y) = (a.sin() * q, a.cos() * q); V { p: c + Vec3::new(-x * r.x, y * r.y, -deep * (1.0 - q * q)), uv: Vec2::new(0.5 + x * 0.498, 0.5 - y * 0.498) * f, w: W::one(B::Head), c: WHITE } };
    for i in 0..3 {
        for j in 0..n {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            if (q[2].p - q[0].p).cross(q[3].p - q[1].p).z <= 0.0 { k.f.quad(q[0], q[1], q[2], q[3]) } else { k.f.quad(q[3], q[2], q[1], q[0]) }
        }
    }
}
/// A leaf, folded along the middle: where it hangs from, which way its tip points and its face looks, and how long it is.
pub fn leaf(k: &mut Kit, c: Vec3, tip: Vec3, face: Vec3, long: f32, d: Dab, w: W) {
    let t = tip.normalize_or(Vec3::NEG_Y);
    let f = (face - t * face.dot(t)).normalize_or(Vec3::Z);
    let s = t.cross(f);
    let uv = k.dab(d);
    for side in [-1.0f32, 1.0] {
        let p = [c, c + (t * 0.18 + s * side * 0.46 - f * 0.12) * long, c + (t * 0.62 + s * side * 0.34 - f * 0.14) * long, c + t * long + f * 0.04 * long];
        let u = if side < 0.0 { 0.5 } else { 4.0 };
        k.flat(p, [uv + Vec2::new(u, 0.5), uv + Vec2::new(u + 2.4, 1.6), uv + Vec2::new(u + 2.4, 4.0), uv + Vec2::new(u, 6.4)], f, w, if side < 0.0 { WHITE } else { [222, 222, 222, 255] });
    }
}
/// A wheel one can see through: a rim, `n` spokes that are bent on the way by `bend`, and a hub.
#[allow(clippy::too_many_arguments)]
pub fn spoked(k: &mut Kit, c: Vec3, out: f32, r: f32, wide: f32, n: usize, bend: f32, [rim, spoke, hub]: [Dab; 3], w: W) {
    hoop(k, c, Vec3::X, r, r * 0.13, wide, (r * 1.6).clamp(14.0, 22.0) as usize, rim, w);
    let t = (wide * 0.42).min(r * 0.11);
    for i in 0..n {
        let q = Quat::from_rotation_x(i as f32 / n as f32 * TAU);
        let p = [Vec3::Y * r * 0.14, Vec3::new(0.0, r * 0.50, r * bend), Vec3::Y * r * 0.90].map(|p| c + q * p);
        for v in p.windows(2) {
            k.plate((v[0] + v[1]) * 0.5, Vec3::new(t, v[0].distance(v[1]) + t * 0.5, t * 1.3), along(v[1] - v[0]), spoke, w);
        }
    }
    k.hub(c, Vec3::X, r * 0.19, wide * 1.5, 8, hub, hub, w);
    k.hub(c + Vec3::X * out * wide * 0.8, Vec3::X, r * 0.10, wide * 0.4, 6, Dab::JointDark, Dab::JointDark, w);
}

/// The line a belt takes round some wheels (how far back, how high, how large), all the way round in `n` steps of one
/// length.
fn round(wheels: &[[f32; 3]], n: usize) -> Vec<Vec2> {
    let mut p: Vec<Vec2> = wheels.iter().flat_map(|w| (0..28).map(move |i| { let a = i as f32 / 28.0 * TAU; Vec2::new(w[0] + a.cos() * w[2], w[1] + a.sin() * w[2]) })).collect();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut half = |it: &mut dyn Iterator<Item = Vec2>| {
        let mut h: Vec<Vec2> = vec![];
        for q in it {
            while h.len() > 1 && (h[h.len() - 1] - h[h.len() - 2]).perp_dot(q - h[h.len() - 1]) <= 1e-5 { h.pop(); }
            h.push(q);
        }
        h.pop();
        h
    };
    let (low, high) = (half(&mut p.iter().copied()), half(&mut p.iter().rev().copied()));
    let mut all: Vec<Vec2> = low.into_iter().chain(high).collect();
    all.push(all[0]);
    let long: f32 = all.windows(2).map(|v| v[0].distance(v[1])).sum();
    let (mut out, mut gone, mut i) = (vec![], 0.0, 0);
    for s in 0..n {
        let want = long * s as f32 / n as f32;
        while gone + all[i].distance(all[i + 1]) < want { gone += all[i].distance(all[i + 1]); i += 1; }
        out.push(all[i].lerp(all[i + 1], (want - gone) / all[i].distance(all[i + 1]).max(1e-4)));
    }
    out
}
/// A belt round its wheels, `wide` across, and every other link of it with a bar on: `x` is where the middle of it runs.
pub fn belt(k: &mut Kit, x: f32, wheels: &[[f32; 3]], wide: f32, thick: f32, links: usize, w: W) {
    let line = round(wheels, links);
    let mid = line.iter().copied().sum::<Vec2>() / links as f32;
    let (uv, h) = (k.dab(Dab::Rubber), wide * 0.5);
    for i in 0..links {
        let (a, b) = (line[i], line[(i + 1) % links]);
        let along_ = (b - a).normalize_or(Vec2::X);
        let nrm = |p: Vec2, q: Vec2| { let n = (q - p).perp().normalize_or(Vec2::Y); if n.dot((p + q) * 0.5 - mid) < 0.0 { -n } else { n } };
        let (n0, n1) = (nrm(line[(i + links - 1) % links], b), nrm(a, line[(i + 2) % links]));
        let p = |q: Vec2, n: Vec2, x: f32, t: f32| Vec3::new(x, q.y + n.y * t, q.x + n.x * t);
        let v = (i % 3) as f32 * 2.0;
        let u = [uv + Vec2::new(0.5, v), uv + Vec2::new(0.5, v + 1.6), uv + Vec2::new(6.4, v + 1.6), uv + Vec2::new(6.4, v)];
        let out = nrm(a, b);
        let o = Vec3::new(0.0, out.y, out.x);
        k.flat([p(a, n0, x - h, thick), p(b, n1, x - h, thick), p(b, n1, x + h, thick), p(a, n0, x + h, thick)], u, o, w, WHITE);
        k.flat([p(a, n0, x - h, 0.0), p(b, n1, x - h, 0.0), p(b, n1, x + h, 0.0), p(a, n0, x + h, 0.0)], u, -o, w, [140, 140, 144, 255]);
        for s in [-1.0f32, 1.0] {
            k.flat([p(a, n0, x + s * h, 0.0), p(b, n1, x + s * h, 0.0), p(b, n1, x + s * h, thick), p(a, n0, x + s * h, thick)], u, Vec3::X * s, w, WHITE);
        }
        if i % 2 == 0 {
            let m = (a + b) * 0.5 + out * (thick + 0.02);
            k.plate(Vec3::new(x, m.y, m.x), Vec3::new(wide * 0.94, 0.30 * thick, a.distance(b) * 0.56), Quat::from_rotation_x(out.x.atan2(out.y)), Dab::Black, w);
        }
        let _ = along_;
    }
}
/// A wheel: a plate with its rim broken and a hub on it, seen from the side `out` is on. `bolts` are what one sees it turn by.
#[allow(clippy::too_many_arguments)]
pub fn disc(k: &mut Kit, c: Vec3, out: f32, r: f32, wide: f32, face: Dab, bolts: usize, w: W) {
    let q = rz(-90.0 * out);
    k.lathe(c, q, &[(wide * 0.5, r * 0.84), (wide * 0.5 - r * 0.14, r), (-wide * 0.5, r)], 14, face, w);
    let e = c + Vec3::X * out * wide * 0.5;
    k.lathe(e, q, &[(r * 0.15, r * 0.22), (r * 0.10, r * 0.29), (-0.1, r * 0.29)], 10, Dab::Bone, w);
    for i in 0..bolts {
        let a = i as f32 / bolts as f32 * TAU;
        k.bolt(e + Vec3::new(0.0, a.cos(), a.sin()) * r * 0.56, Vec3::X * out, r * 0.085, Dab::JointDark, w);
    }
}

/// Something turned, with its picture on a shell's own piece of plate: the first column of that is at the front, and it goes
/// round by way of their left.
pub fn spun(k: &mut Kit, c: Vec3, q: Quat, s: Skin, p: &[(f32, f32)], n: usize, w: W) {
    let (at, wide, high) = ((s.x as f32, s.y as f32), 2.0 * (s.front + s.side) as f32, s.rows as f32);
    k.turned(c, q, p, n, at, wide, high, 1.0, w);
    if shell::open(&k.l) && p.iter().all(|v| v.1 > 0.4 * k.k) {
        let m = k.b.v.len();
        let t = 0.22 * k.k;
        k.turned(c, q, &p.iter().map(|v| (v.0, v.1 - t)).collect::<Vec<_>>(), n, at, wide, high, 1.0, w);
        k.b.v[m..].iter_mut().for_each(|v| v.c = [38, 35, 33, 255]);
    }
}

/// A round brush, standing on the ground at `c`: a cap, and bristles of two colours that spread. It takes its bristles
/// from `hair`.
pub fn mop(k: &mut Kit, c: Vec3, r: f32, high: f32, cap: Dab, hair: [Dab; 2], w: W) {
    const N: usize = 16;
    k.lathe(c, Quat::IDENTITY, &[(high, r * 0.22), (high * 0.95, r * 0.42), (high * 0.74, r * 0.62), (high * 0.60, r * 0.62)], N, cap, w);
    let dir = |j: usize| { let t = j as f32 / N as f32 * TAU; Vec3::new(t.sin(), 0.0, -t.cos()) };
    for j in 0..N {
        let (a, b) = (dir(j), dir(j + 1));
        let uv = k.dab(hair[j % 2]) + Vec2::new((j % 3) as f32 * 2.0, 0.5);
        let low = if j % 3 == 1 { 0.10 } else { 0.0 } * high;
        let (p, q) = (|d: Vec3| c + d * r * 0.58 + Vec3::Y * high * 0.70, |d: Vec3| c + d * r + Vec3::Y * low);
        k.flat([p(a), q(a), q(b), p(b)], [uv, uv + Vec2::new(0.0, 5.0), uv + Vec2::new(1.8, 5.0), uv + Vec2::new(1.8, 0.0)], a + b + Vec3::Y, w, WHITE);
    }
}

/// The way a neck bends: from whatever it stands on, `on`, to the bone it is named for.
pub fn nape(on: B, low: f32, high: f32) -> impl Fn(f32) -> W {
    move |y| { let t = ((y - low) / (high - low).max(0.1)).clamp(0.0, 1.0); W::mix(on, B::Neck, t * t * (3.0 - 2.0 * t)) }
}
/// Where an arm would go, on something that was sold without: a cap over the socket. With an arm in it, only the gasket.
pub fn shoulder(k: &mut Kit, side: f32, from: f32, r: f32, w: W) {
    let a = k.s.arm_at(side);
    let (o, c) = (Vec3::X * side, Vec3::new(side * a.x, a.joint, 0.0));
    let root = Vec3::new(side * from, a.joint, 0.0);
    k.hub((root + c) * 0.5, o, r * 0.36, (c - root).length() + 0.1, 8, Dab::Black, Dab::Black, w);
    if k.bare[1 + (side > 0.0) as usize] {
        k.lathe(c, rz(-90.0 * side), &[(r * 0.28, r * 0.80), (r * 0.10, r), (-r * 0.22, r), (-r * 0.36, r * 0.7)], 10, Dab::JointDark, w);
    }
}
/// The socket for a head, when there is none in it.
pub fn scruff(k: &mut Kit, r: f32) {
    if k.bare[0] {
        k.socket(Vec3::new(0.0, k.s.chin - 0.4 * r, 0.4 * k.k), Vec3::Y, r, W::one(B::Neck));
    }
}
/// The lower end of a head, that goes over whatever neck it finds: `r` its half width at the least.
pub fn cuff(k: &mut Kit, r: f32, high: f32, d: Dab) {
    let r = r.max(k.s.neck_r * 1.12);
    let c = Vec3::new(0.0, k.s.chin, 0.35 * k.k);
    k.lathe(c, Quat::IDENTITY, &[(high * 0.5, r * 0.90), (high * 0.28, r * 1.04), (-high * 0.28, r * 1.04), (-high * 0.5, r * 0.92)], 10, d, W::one(B::Head));
}

/// The lower end of a head that may come to its neck from behind as well as from above: a ball in a cup.
pub fn gimbal(k: &mut Kit, r: f32, cup: Dab) {
    let r = r.max(k.s.neck_r * 1.05);
    let c = Vec3::new(0.0, k.s.chin - r * 0.10, 0.35 * k.k);
    k.dome(c, Vec3::splat(r), Quat::IDENTITY, -0.96, 0.9, 4, 10, Dab::Rubber, W::one(B::Head));
    k.lathe(c, Quat::IDENTITY, &[(r * 0.95, r * 1.12), (r * 0.42, r * 1.24), (r * 0.30, r * 1.12)], 10, cup, W::one(B::Head));
}
/// A strap from one place to another, flat against whatever faces `out`.
#[allow(clippy::too_many_arguments)]
pub fn strap(k: &mut Kit, a: Vec3, b: Vec3, out: Vec3, wide: f32, thick: f32, d: Dab, w: W) {
    k.plate((a + b) * 0.5, Vec3::new(wide, a.distance(b), thick), facing(b - a, out), d, w);
}

/// What is under the plates of a machine, for whoever can see in: a rusty box of bars, a motor on its side, two batteries,
/// and cables nobody has tied up again. `size` is the room there is for it.
pub fn guts(k: &mut Kit, c: Vec3, size: Vec3, w: W) {
    let (x, y, z) = (size.x * 0.5, size.y * 0.5, size.z * 0.5);
    let t = size.min_element() * 0.075;
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            k.plate(c + Vec3::new(sx * x, 0.0, sz * z), Vec3::new(t, size.y, t), Quat::IDENTITY, Dab::Rust, w);
        }
        for sy in [-1.0f32, 1.0] {
            k.plate(c + Vec3::new(sx * x, sy * y, 0.0), Vec3::new(t, t, size.z), Quat::IDENTITY, Dab::Rust, w);
            k.plate(c + Vec3::new(0.0, sy * y, sx * z), Vec3::new(size.x, t, t), Quat::IDENTITY, Dab::Rust, w);
        }
        k.block(c + Vec3::new(sx * x * 0.50, -y * 0.42, z * 0.48), Vec3::new(x * 0.72, y * 0.92, z * 0.60), Quat::IDENTITY, t * 0.6, Dab::Black, w);
        k.plate(c + Vec3::new(sx * x * 0.50, y * 0.08, z * 0.48), Vec3::new(x * 0.60, t * 0.8, z * 0.40), Quat::IDENTITY, if sx > 0.0 { Dab::Trim } else { Dab::Wire }, w);
    }
    let r = (y * 0.62).min(z * 0.36);
    let m = c + Vec3::new(0.0, -y * 0.10, -z * 0.42);
    k.hub(m, Vec3::X, r, x * 1.10, 10, Dab::JointDark, Dab::Joint, w);
    for i in -2i32..=2 {
        k.hub(m + Vec3::X * i as f32 * x * 0.20, Vec3::X, r * 1.12, t * 0.7, 10, Dab::Bone, Dab::Bone, w);
    }
    k.hub(c + Vec3::new(0.0, y * 0.52, 0.0), Vec3::Z, r * 0.34, z * 0.62, 8, Dab::Glow, Dab::Joint, w);
    for (i, sx) in [-1.0f32, 1.0, 0.3].into_iter().enumerate() {
        let p = |a: f32, b: f32, d: f32| c + Vec3::new(sx * x * a, y * b, z * d);
        k.cable(&[p(0.5, 0.1, 0.5), p(0.75, 0.66, 0.2), p(0.35, 0.52, -0.25), p(0.6, -0.05, -0.5)], t * 0.55, i, &|_| w);
    }
}

/// What the works will fit to something that was sold without, if somebody insists: the plainest arm there is, and the
/// plainest leg.
pub fn stock(k: &mut Kit) {
    let (u, side) = (k.k * 53.0 / 48.0 * 0.86, k.side());
    if k.seat.arm() {
        let a = k.arm();
        let [_, up, fo, ha, ..] = a.upper;
        k.knuckle(a.shoulder, Vec3::X, 1.25 * u, 2.6 * u, W::one(up));
        for (p, q, w) in [(a.shoulder, a.elbow, up), (a.elbow, a.wrist, fo)] {
            let long = (p.y - q.y - 1.9 * u).max(0.6 * u);
            k.block((p + q) * 0.5, Vec3::new(2.0 * u, long, 2.2 * u), Quat::IDENTITY, 0.3 * u, Dab::Shell, W::one(w));
            k.slots((p + q) * 0.5 + Vec3::X * side * 1.02 * u, Vec3::Z * -side, Vec3::Y, 1.0 * u, long * 0.5, 3, Dab::Black, W::one(w));
        }
        k.knuckle(a.elbow, Vec3::X, 1.0 * u, 2.5 * u, W::one(fo));
        k.hub(a.wrist, Vec3::Y, 0.62 * u, 1.0 * u, 8, Dab::Joint, Dab::JointDark, W::one(ha));
        k.grip(a.wrist, a.hand, Dab::Rubber, None);
    } else {
        let l = k.leg();
        let [th, sh, ..] = l.bones;
        let x = |p: Vec3| Vec3::new(l.x * side.signum() * side, p.y, 0.0);
        k.knuckle(x(l.hip), Vec3::X, 1.35 * u, 3.0 * u, W::one(th));
        for (p, q, w) in [(x(l.hip), x(l.knee), th), (x(l.knee), x(l.ankle), sh)] {
            let long = (p.y - q.y - 2.2 * u).max(0.6 * u);
            k.block((p + q) * 0.5, Vec3::new(2.3 * u, long, 2.6 * u), Quat::IDENTITY, 0.34 * u, Dab::Shell, W::one(w));
        }
        k.knuckle(x(l.knee), Vec3::X, 1.2 * u, 2.9 * u, W::one(sh));
        k.sole(l.foot.abs().min(8.0 * u), l.wide.min(4.0 * u), 1.7 * u, Dab::Shell);
    }
}

// ---------------------------------------------------------------- what is painted on them
/// Where a point of a shell of its own is: 0 its front, 1 their left, 2 the back, 3 their right; how far it is from the
/// middle of that face, to the right of whoever looks at it, and how far down, both in texels; and the same counted in
/// points from the corner of it. `gx` is counted all the way round, from the front.
#[derive(Clone, Copy, Debug)]
pub struct On { pub face: u8, pub x: f32, pub y: f32, pub half: f32, pub px: i32, pub py: i32, pub gx: i32 }
/// Paint such a shell. Where there is no ink there is nothing: glass, a mesh, a hole that was meant.
pub fn plot(c: &mut Canvas, q: &Coat, s: Skin, strain: f32, ink: &dyn Fn(&On) -> Option<Ink>) {
    let f = FINE;
    for py in 0..s.rows * f {
        for px in 0..2 * (s.front + s.side) * f {
            let (a, b) = (s.front * f, s.side * f);
            let (face, ux, fw) = if px < a { (0, px, a) } else if px < a + b { (1, px - a, b) } else if px < 2 * a + b { (2, px - a - b, a) } else { (3, px - 2 * a - b, b) };
            let half = fw as f32 * 0.5 / f as f32;
            let o = On { face, x: (ux as f32 + 0.5) / f as f32 - half, y: (py as f32 + 0.5) / f as f32, half, px: ux, py, gx: px };
            let (x, y) = (s.x * f + px, s.y * f + py);
            c.put(x, y, ink(&o).map_or([0; 4], |i| q.weather(i, 0.35 - o.y / s.rows as f32 * 0.7 - if face == 2 { 0.2 } else { 0.0 }, strain, x, y)));
        }
    }
}
/// Paint the picture on a `board`: `ink` is told the column and the row, in points.
pub fn scene(c: &mut Canvas, q: &Coat, at: (i32, i32, i32, i32), strain: f32, ink: &dyn Fn(i32, i32) -> Option<Ink>) {
    for (px, py) in (0..at.3 * FINE).flat_map(|y| (0..at.2 * FINE).map(move |x| (x, y))) {
        let (x, y) = (at.0 * FINE + px, at.1 * FINE + py);
        c.put(x, y, ink(px, py).map_or([0; 4], |i| q.weather(i, 0.2, strain, x, y)));
    }
}
/// Dust of one colour that has settled on something, thickest toward `much` = 1.
pub fn dusty(q: &Coat, i: Ink, dust: Rgb, x: i32, y: i32, much: f32) -> Ink {
    let n = crate::noise::tile_value(q.seed ^ 0xD057, x as f32 / 5.0, y as f32 / 4.0, 64) * 0.7 + hash01(q.seed ^ 0xD0, &[x as i64, y as i64]) * 0.3;
    let k = ((much - n) * 3.0).clamp(0.0, 0.86);
    if k > 0.02 { Ink { c: i.c.mix(dust, k), s: if k > 0.5 { Stuff::Cloth } else { i.s }, ..i } } else { i }
}
/// Paint a piece of plate as glass: nothing at all but the light on it, that runs down it aslant in two broad streaks and a
/// narrow one, an edge above and below, and what the years have left; and from row `line` down (in points) a tide mark of
/// whatever has stood in it.
pub fn glass(c: &mut Canvas, q: &Coat, s: Skin, tint: u32, line: i32) {
    let old = shell::age(q.l);
    let g = |up: f32| Some(Ink::new(Rgb::hex(tint), Stuff::Glass).lit(up));
    plot(c, q, s, 0.5, &|o| {
        let n = hash01(q.seed ^ 0x6A, &[o.gx as i64 / 2, o.py as i64]);
        let k = (o.gx + o.py / 2).rem_euclid(16);
        if o.py == 0 || o.py == s.rows * FINE - 1 { return g(1.0) }
        if o.py >= line + 2 && n < 0.70 || o.py >= line && n < 0.16 + 0.10 * old { return Some(Ink::new(Rgb::hex(0x857F72), Stuff::Cloth)) }
        if n < 0.055 * old { return Some(Ink::new(Rgb::hex(0x6E6A5E), Stuff::Cloth)) }
        if (old >= 2.0) && (crate::noise::tile_value(q.seed ^ 0x5C, o.gx as f32 / 6.0, o.py as f32 / 5.0, 64) - 0.5).abs() < 0.016 { return g(2.0) }
        match k { 2 | 3 => g(1.6), 4 => g(0.2), 6 => g(0.8), 11 if (o.py / 3) % 2 == 0 => g(0.0), _ => None }
    });
}
impl On {
    /// How far inside a panel this is, that has its middle at `x`, `y` and is so many texels wide and high; less than nought
    /// outside.
    pub fn within(&self, x: f32, y: f32, wide: f32, high: f32) -> f32 {
        (wide * 0.5 - (self.x - x).abs()).min(high * 0.5 - (self.y - y).abs())
    }
    /// The same on the flank of something that goes on all fours: how far this is toward the tail, or the head, to the right of
    /// whoever reads it, from row `y`; and how far down from the middle of the flank. In points.
    pub fn flank(&self, y: f32) -> (i32, i32) {
        let f = FINE as f32;
        let (a, b) = (((self.y - y) * f).floor() as i32, (self.x * f).floor() as i32);
        if self.face == 3 { (-a, b) } else { (a, -b) }
    }
    /// Is there anything of a line of writing here, whose middle is at `x` and its top at `y`? The letters are five points high.
    pub fn says(&self, s: &str, x: f32, y: f32) -> bool {
        let f = FINE as f32;
        shell::written(s, ((self.x - x) * f).floor() as i32 + shell::long(s) / 2, ((self.y - y) * f).floor() as i32)
    }
}
/// One of the sixteen painted over with something else: `at` is its corner, in texels.
pub fn swatch(c: &mut Canvas, q: &Coat, at: (i32, i32), i: Ink) {
    for (dx, dy) in (0..8 * FINE).flat_map(|y| (0..8 * FINE).map(move |x| (x, y))) {
        let (x, y) = (at.0 * FINE + dx, at.1 * FINE + dy);
        let px = q.weather(i, 0.35 - dy as f32 / FINE as f32 * 0.10, 0.5, x, y);
        c.put(x, y, if px[3] == 0 { i.c.mix(Rgb::hex(0x3A2E26), 0.5).a(255) } else { px });
    }
}
/// The number of this very one, so many figures long.
pub fn number(seed: u32, digits: u32) -> String {
    format!("{:0w$}", crate::rng::splitmix(seed as u64 ^ 0x5E71) % 10u64.pow(digits), w = digits as usize)
}
/// The colours of an arm or a leg that came off the shelf.
pub fn stock_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    q.dabs(c, seat, Stuff::Enamel, q.t.trim);
}
/// A second box of paints: the sixteen colours a leg would have had.
pub fn paints(c: &mut Canvas, q: &Coat, box_: Seat, stuff: Stuff, p: Paint, own: u32) {
    Coat::of(q.l, &p).dabs(c, box_, stuff, Rgb::hex(own));
}

// ---------------------------------------------------------------- how they look at one
/// What there is to show, for whoever has not got a face to show it with.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    /// how far open each eye is, 0 shut .. 1.25 wide
    pub lid: [f32; 2],
    /// -1 their inner ends up, in sorrow .. 1 down, in anger
    pub slant: f32,
    pub squint: f32,
    pub brow: f32,
    /// to the right of whoever looks at them, and up
    pub gaze: [f32; 2],
    /// 0 a pinprick .. 1 as wide as it goes
    pub pupil: f32,
    pub smile: f32,
    pub open: f32,
    pub wide: f32,
    /// in pain, or showing them
    pub teeth: bool,
    /// eyes shut because it is glad
    pub merry: bool,
    pub tears: f32,
    pub blush: f32,
    /// how brightly whatever is lit in it burns: 0 off .. 1
    pub power: f32,
}
pub fn mood(m: &Mask, st: &FaceState) -> Mood {
    let (lid, slant, gaze) = visage::mien(st);
    let squint = (st.squint[0] + st.squint[1]) * 0.5;
    let a = m.age();
    // (an old one is not lit evenly: now and then it drops)
    let bad = if a > 2.5 { (0.16 * (a - 2.5)) * if (st.clock * 11.0).sin() > 0.2 { 1.0 } else { 0.4 } } else { 0.0 };
    let power = if m.on { (0.30 + 0.70 * (m.charge / 0.16).clamp(0.0, 1.0)) * (1.0 - 0.25 * st.tired) - bad } else { 0.0 };
    let own = |i: usize| if m.on { (st.lid[i] * (1.0 - 0.45 * st.squint[i]) * (1.0 - st.ruined[i])).clamp(0.0, 1.25) } else { 0.0 };
    Mood {
        lid: [own(0), own(1)], slant, squint, brow: (st.brow[0] + st.brow[1]) * 0.5, gaze: [gaze[0].clamp(-1.0, 1.0), gaze[1].clamp(-1.0, 1.0)], pupil: (st.pupil[0] + st.pupil[1]) * 0.5,
        smile: st.smile, open: st.open.clamp(0.0, 1.0), wide: st.wide, teeth: st.teeth > 0.45, merry: st.smile > 0.45 && lid < 0.35, tears: st.tears, blush: st.blush, power: power.clamp(0.0, 1.0),
    }
}
/// A texel that gives light: one can see it in the dark.
pub fn lit(c: &mut Canvas, x: i32, y: i32, col: Rgb) {
    c.put(x, y, [col.0, col.1, col.2, GLOW]);
}
/// Every texel of a face.
pub fn all(mut f: impl FnMut(i32, i32, f32, f32)) {
    for y in 0..FACE {
        for x in 0..FACE {
            f(x, y, x as f32 + 0.5, y as f32 + 0.5);
        }
    }
}

// ---------------------------------------------------------------- 1 Gutterbrush
// Measured off the picture: a yellow bonnet between two long low tracks, a hopper behind the neck, a post at either
// shoulder. Thirty texels and a half high, of which the head is nine.
const GUTTER: f32 = 30.7;
static GUTTER_CAST: Mould = { const G: f32 = 53.0 / GUTTER; Mould {
    torso: &[[0.0, 5.4 * G, 2.9 * G, 11.6 * G], [1.5, 6.3 * G, 4.1 * G, 12.6 * G], [12.0, 6.6 * G, 5.7 * G, 13.2 * G], [20.0, 6.4 * G, 6.5 * G, 13.1 * G]],
    arm: &[[0.0, 1.2 * G, 1.2 * G], [20.0, 0.9 * G, 0.9 * G]], leg: &[[0.0, 1.7 * G, 3.2 * G, 3.2 * G, 8.6 * G], [26.0, 1.7 * G, 3.2 * G, 3.2 * G, 8.6 * G]],
    head: [9.2 * G, 9.2 * G, 9.2 * G], shoulder: 11.9 * G, hip: 4.6 * G, crotch: 2.2 * G, knee: 3.2 * G, ankle: 10.67 * G,
    joint: 2.1 * G, elbow: 6.5 * G, wrist: 10.0 * G, hand: 2.4 * G, reach: 8.2 * G, foot: [-19.05 * G, 3.4 * G], neck: 1.3 * G,
} };
const HULL: Skin = Skin { x: 0, y: 0, front: 8, side: 14, rows: 11 };
const TUB: Skin = Skin { x: 0, y: 11, front: 10, side: 12, rows: 6 };
const LAMP: Skin = Skin { x: 0, y: 46, front: 14, side: 12, rows: 13 };

fn gutter(k: &mut Kit) {
    match k.seat { Seat::Head => gutter_head(k), Seat::Torso => gutter_body(k), _ => stock(k) }
}
fn gutter_body(k: &mut Kit) {
    let u = unit(k, GUTTER);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let on = W::one(B::Pelvis);
    let no = Quat::IDENTITY;
    // ---- what it goes on: two belts, and four wheels in each. The two at the ends are boxed in behind a white plate;
    // the two between are what one sees go round
    for side in [-1.0f32, 1.0] {
        let level = W::one(B::leg(side)[0]);
        // (what lies between two axles that go round alike goes round with a share of either)
        let turn = |z: f32| W::mix(B::leg(side)[1], B::leg(side)[3], z / 8.0);
        let x = side * 8.6;
        belt(k, x * u, &[[-5.2, 3.2, 2.65], [13.6, 3.2, 2.65]].map(|q| q.map(|n| n * u)), 3.35 * u, 0.5 * u, 48, level);
        for z in [-5.2f32, 13.6] {
            disc(k, v(x + side * 0.1, 3.2, z), side, 2.6 * u, 3.3 * u, Dab::Second, 0, level);
        }
        for (i, z) in [1.07f32, 7.33].into_iter().enumerate() {
            if there(k, 40 + i as i64 + if side > 0.0 { 5 } else { 0 }, 0.5) {
                disc(k, v(x - side * 0.05, 3.1, z), side, 2.55 * u, 2.7 * u, Dab::Rubber, 5, turn(z));
            }
        }
        // what holds them: a beam along the inside, and rusty links between one hub and the next
        k.plate(v(x - side * 1.2, 3.2, 4.2), v(0.5, 1.5, 19.0), no, Dab::Black, level);
        for (z, long) in [(-2.1f32, 2.4f32), (10.5, 2.4), (4.2, 1.4)] {
            k.block(v(x + side * 1.3, 3.1, z), v(0.4, 0.95, long), no, 0.12 * u, Dab::Rust, level);
        }
        k.block(v(x + side * 1.0, 3.2, 4.2), v(0.5, 3.9, 0.95), no, 0.12 * u, Dab::Rust, level);
    }
    for z in [-5.2f32, 13.6] {
        k.rod(v(-7.6, 3.2, z), v(7.6, 3.2, z), 0.6 * u, Dab::JointDark, W::one(B::ThighR));
    }
    // ---- the bonnet
    if shell::open(&k.l) {
        guts(k, v(0.0, 6.6, 3.8), v(9.6, 6.8, 14.0), on);
    }
    wall(k, HULL, &cuts(u, [[0.0, 11.9, 5.4, 2.9, 11.6, 0.8], [1.3, 11.2, 6.3, 4.1, 12.6, 1.1], [5.6, 7.4, 6.6, 5.7, 13.2, 1.1], [8.6, 4.4, 6.85, 7.0, 13.5, 1.1], [9.6, 3.4, 6.85, 7.2, 13.5, 1.1], [10.9, 2.4, 6.4, 6.5, 13.1, 1.0]]), [Some(Dab::ShellLight), Some(Dab::SecondDark)], on);
    let nose = |x: f32, y: f32, out: f32| v(x, y, -(5.6 + (7.4 - y) * 0.467) - out);
    for x in [-5.1f32, 5.1] {
        if there(k, 3 + (x > 0.0) as i64, 0.7) {
            let (c, out) = (nose(x, 6.0, 0.05), Vec3::new(0.0, 0.16, -1.0));
            k.hub(c, out, 0.98 * u, 1.0 * u, 12, Dab::JointDark, Dab::JointDark, on);
            k.hub(c + v(0.0, 0.05, -0.46), out, 0.70 * u, 0.3 * u, 10, Dab::Glow, Dab::Glow, on);
        }
    }
    // ---- a post at either shoulder, with a black cap on it, and the pins that arms would go on
    for side in [-1.0f32, 1.0] {
        k.hull(v(side * 6.4, 8.0, 0.4), no, &[[1.7, 1.0, 1.4, 0.0, 0.0], [1.0, 1.4, 2.0, 0.0, 0.0], [-0.9, 1.5, 2.2, 0.0, 0.0], [-1.6, 1.2, 1.9, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| on);
        k.cone(v(side * 5.9, 17.4, 0.4), v(side * 6.6, 6.6, 0.4), 1.42 * u, 1.46 * u, 8, Dab::Shell, Dab::ShellLight, on);
        if there(k, 7 + (side > 0.0) as i64, 0.6) {
            k.lathe(v(side * 5.88, 17.6, 0.4), ry(22.5), &[(1.45 * u, 0.32 * u), (1.18 * u, 0.98 * u), (0.44 * u, 1.54 * u), (-0.40 * u, 1.62 * u), (-0.90 * u, 1.46 * u)], 8, Dab::Black, on);
        }
        shoulder(k, side, 6.8 * u, 1.12 * u, on);
    }
    // ---- the hopper, which tips over backward, and the fork it is lifted by
    set(k, v(0.0, 0.0, 8.3), no, |k| {
        if shell::open(&k.l) {
            k.plate(v(0.0, 13.6, 0.0), v(8.2, 2.6, 7.4), no, Dab::Own, on);
        }
        wall(k, TUB, &cuts(u, [[0.0, 16.3, 5.0, 4.3, 4.0, 0.9], [0.8, 16.0, 5.8, 5.0, 4.7, 1.2], [1.6, 15.2, 6.0, 5.2, 4.9, 1.2], [4.9, 12.7, 5.4, 4.5, 4.3, 1.0], [5.9, 11.7, 4.9, 4.0, 3.9, 0.9]]), [Some(Dab::SecondDark), Some(Dab::SecondDark)], on);
    });
    for side in [-1.0f32, 1.0] {
        k.block(v(side * 2.3, 14.2, 1.2), v(1.4, 1.35, 5.0), no, 0.36 * u, Dab::Second, on);
        // two doors in the top of it, on hinges
        if !there(k, 9 + (side > 0.0) as i64, 0.9) { continue }
        k.block(v(side * 2.1, 16.42, 7.4), v(3.8, 0.36, 5.8), no, 0.14 * u, Dab::Second, on);
        for z in [5.6f32, 9.2] {
            k.hub(v(side * 4.05, 16.5, z), Vec3::Z, 0.26 * u, 0.9 * u, 6, Dab::JointDark, Dab::JointDark, on);
        }
        k.plate(v(side * 0.8, 16.72, 7.4), v(0.26, 0.34, 1.5), no, Dab::JointDark, on);
    }
    if there(k, 11, 0.8) {
        k.hub(v(4.3, 16.4, 11.6), Vec3::Y, 1.2 * u, 0.6 * u, 10, Dab::Black, Dab::Black, on);
        k.lathe(v(4.3, 16.7, 11.6), no, &[(1.95 * u, 0.46 * u), (1.66 * u, 0.90 * u), (0.0, 1.02 * u)], 8, Dab::Glow, on);
    }
    // ---- what it sweeps with: a brush at the end of either arm, and two brooms behind them that reach under the belts
    for side in [-1.0f32, 1.0] {
        let (a, b) = (v(side * 3.2, 3.3, -6.4), v(side * 4.8, 2.7, -11.6));
        k.cone(b, a, 0.58 * u, 0.62 * u, 8, Dab::Rubber, Dab::Black, on);
        if there(k, 14 + (side > 0.0) as i64, 0.9) {
            let c = v(side * 5.1, 0.05, -12.5);
            k.rod(v(side * 4.9, 2.7, -12.0), v(side * 5.1, 1.9, -12.5), 0.42 * u, Dab::JointDark, on);
            dipped(k, Seat::LegL, |k| mop(k, c, 3.3 * u, 2.2 * u, Dab::Glass, [Dab::Shell, Dab::Second], on));
        }
        if there(k, 16 + (side > 0.0) as i64, 0.6) {
            dipped(k, Seat::LegL, |k| {
                k.block(v(side * 5.0, 2.9, -6.0), v(0.76, 1.7, 0.76), no, 0.1 * u, Dab::Trim, on);
                k.block(v(side * 5.0, 1.95, -6.0), v(3.2, 0.62, 1.25), no, 0.14 * u, Dab::Trim, on);
                for i in -2i32..=2 {
                    k.wedge(v(side * 5.0 + i as f32 * 0.63, 0.92, -6.0 + 0.06 * (i % 2) as f32), v(0.60, 1.7, 0.95), no, Vec2::new(1.12, 1.25), if i % 2 == 0 { Dab::Own } else { Dab::SecondDark }, on);
                }
            });
        }
    }
    // ---- behind: the pipe that lifts the dirt, a step to stand on, two red lamps
    k.bellows(v(-3.4, 13.4, 14.0), v(-3.4, 3.4, 14.5), 1.15 * u, 0.24 * u, 11, &|_| on);
    k.hub(v(-3.4, 13.8, 13.4), Vec3::new(0.0, 0.5, 1.0), 1.3 * u, 1.4 * u, 10, Dab::Black, Dab::Black, on);
    k.block(v(-3.4, 2.9, 14.0), v(3.0, 1.4, 1.8), no, 0.3 * u, Dab::Black, on);
    for (x, w, h) in [(4.9f32, 1.9f32, 3.2f32)] {
        for (dx, dy, sx, sy) in [(-w * 0.5, 0.0, 0.42, h), (w * 0.5, 0.0, 0.42, h), (0.0, h * 0.5, w + 0.4, 0.42), (0.0, 0.0, w, 0.42), (0.0, -h * 0.5, w + 0.4, 0.42)] {
            k.plate(v(x + dx, 8.2 + dy, 14.3), v(sx, sy, 0.42), no, Dab::JointDark, on);
        }
        for dy in [-1.0f32, 1.0] {
            k.plate(v(x, 8.2 + dy * 1.2, 13.7), v(0.5, 0.42, 1.2), no, Dab::JointDark, on);
        }
    }
    // ---- the neck: a boot, a black pipe, pleats round the top of it, and two cables up the outside
    let (low, high) = (11.8 * u, k.s.chin);
    let w = nape(B::Pelvis, low, low + 0.7 * (high - low));
    let at = |t: f32, x: f32, z: f32| Vec3::new(x * u, low + (high - low) * t, (0.4 + 0.2 * (1.0 - t)) * u + z * u);
    k.cone2(at(0.15, 0.0, 0.0), at(0.0, 0.0, 0.0), 1.42 * u, 2.45 * u, 8, Dab::Black, Dab::Black, w(low), on);
    k.cone2(at(0.60, 0.0, 0.0), at(0.10, 0.0, 0.0), 1.36 * u, 1.44 * u, 8, Dab::Black, Dab::Black, w(low + 0.6 * (high - low)), w(low + 0.1 * (high - low)));
    let (a, b) = (at(0.97, 0.0, 0.0), at(0.58, 0.0, 0.0));
    k.bellows(a, b, 1.76 * u, 0.22 * u, 6, &|t| w(a.y + (b.y - a.y) * t));
    k.hub(at(0.98, 0.0, 0.0), Vec3::Y, 1.50 * u, 0.7 * u, 10, Dab::Black, Dab::Joint, W::one(B::Neck));
    for (n, x, z, t) in [(0usize, 0.30f32, -1.86f32, 0.28f32), (1, 0.80, -1.72, 0.56)] {
        let p = [at(0.90, x - 0.25, z + 0.30), at(0.84, x, z), at(0.62, x + 0.1, z - 0.05), at(t, x + 0.05, z + 0.40)];
        let (y0, y1) = (p[0].y, p[3].y);
        k.cable(&p, 0.19 * u, n, &|t| w(y0 + (y1 - y0) * t));
        k.plate(p[3], v(0.44, 0.40, 0.44), no, Dab::Trim, w(y1));
    }
    scruff(k, 1.6 * u);
}

/// A lamp in a box, with a hood over it and a guard before it, hung in a fork so that it can look up.
fn gutter_head(k: &mut Kit) {
    let u = unit(k, 9.2);
    let h = W::one(B::Head);
    let no = Quat::IDENTITY;
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    cuff(k, 1.62 * u, 0.9 * u, Dab::Joint);
    // the fork
    k.block(v(0.0, 0.62, 0.0), v(9.0, 0.7, 2.0) - o, no, 0.2 * u, Dab::Black, h);
    for side in [-1.0f32, 1.0] {
        k.block(v(side * 4.85, 2.6, 0.0), v(0.6, 4.6, 1.7) - o, no, 0.18 * u, Dab::Black, h);
        k.hub(v(side * 5.05, 4.1, 0.0), Vec3::X, 1.05 * u, 0.8 * u, 10, Dab::JointDark, Dab::Joint, h);
        k.plate(v(side * 5.5, 4.1, 0.0), v(0.14, 0.30, 1.5) - o, rx(35.0), Dab::Black, h);
    }
    // the box, lower behind than in front, and what lets the heat out
    let open = shell::open(&k.l);
    if open {
        k.block(v(0.0, 4.2, 0.4), v(5.0, 4.4, 3.6) - o, no, 0.5 * u, Dab::Black, h);
        k.hub(v(0.0, 4.2, -0.6), Vec3::Z, 1.9 * u, 2.6 * u, 10, Dab::JointDark, Dab::Joint, h);
        for (i, x) in [-1.4f32, 0.2, 1.6].into_iter().enumerate() {
            k.cable(&[v(x, 5.6, -0.6), v(x * 1.5, 6.4, 0.9), v(x * 0.8, 4.6, 2.4), v(x * 0.4, 2.0, 1.8)], 0.2 * u, i, &|_| h);
        }
    }
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, LAMP, &[cut(0.0, 7.7, 2.9, 2.4, 1.8, 0.5), cut(1.6, 7.1, 4.1, 3.2, 2.8, 0.8), cut(3.0, 6.3, 4.3, 3.3, 3.1, 0.8), cut(10.2, 2.0, 4.2, 3.3, 2.9, 0.8), cut(12.9, 1.1, 3.5, 2.7, 2.2, 0.7)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    k.lathe(v(0.0, 7.6, -0.2), no, &[(1.6 * u, 0.5 * u), (1.35 * u, 1.55 * u), (1.0 * u, 1.7 * u), (0.98 * u, 1.05 * u), (-0.1 * u, 1.15 * u)], 8, Dab::Black, h);
    // the glass, in a black frame
    let front = -3.32f32;
    k.hull(v(0.0, 4.15, front), rx(90.0), &[[0.30, 3.85, 2.95, 0.0, 0.0], [-0.30, 3.85, 2.95, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.34, Dab::Black, &|_| h);
    k.bulge(v(0.0, 4.15, front - 0.24), Vec2::new(7.0, 5.3) * u, 0.75 * u, 6);
    // the hood: deep over the glass, and cut away toward the ends
    let n = 9;
    for i in 0..n {
        let a = |j: f32| (j / n as f32 - 0.5) * 3.7;
        let rim = |t: f32| { let (s, c) = (t.sin(), t.cos()); Vec2::new((s.abs().powf(0.72) * s.signum()) * 4.25, 4.0 + c.abs().powf(0.72) * c.signum() * 3.35) };
        let deep = |t: f32| 1.0 + 2.9 * (0.5 + 0.5 * (t * 0.86).cos()).powf(0.8);
        let (t0, t1) = (a(i as f32), a(i as f32 + 1.0));
        let (p, q) = (rim(t0), rim(t1));
        let at = |p: Vec2, t: f32, f: f32| v(p.x, p.y - 0.10 * f * deep(t), front + 0.3 - f * deep(t));
        let out = |t: f32| { let d = (rim(t + 0.05) - rim(t - 0.05)).perp().normalize_or(Vec2::Y); let d = if d.dot(rim(t) - Vec2::new(0.0, 4.0)) < 0.0 { -d } else { d }; Vec3::new(d.x, d.y, 0.0) };
        let o3 = (out(t0) + out(t1)).normalize_or(Vec3::Y);
        let (e, f, uv, ub) = (out(t0) * 0.30 * u, out(t1) * 0.30 * u, k.dab(Dab::Shell), k.dab(Dab::Black));
        let c = [Vec2::new(0.5, 0.5), Vec2::new(0.5, 6.0), Vec2::new(4.0, 6.0), Vec2::new(4.0, 0.5)];
        let (a0, a1, b1, b0) = (at(p, t0, 0.0), at(p, t0, 1.0), at(q, t1, 1.0), at(q, t1, 0.0));
        k.flat([a0 + e, a1 + e, b1 + f, b0 + f], c.map(|q| uv + q), o3, h, WHITE);
        k.flat([a0, a1, b1, b0], c.map(|q| ub + q), -o3, h, WHITE);
        k.flat([a1, a1 + e, b1 + f, b1], c.map(|q| uv + q * 0.4), Vec3::NEG_Z, h, WHITE);
        if i == 0 || i == n - 1 {
            let (s, e, e0) = if i == 0 { ((a0, a1), e, -1.0) } else { ((b0, b1), f, 1.0) };
            k.flat([s.0, s.0 + e, s.1 + e, s.1], c.map(|q| uv + q * 0.4), Vec3::new(e0, -1.0, 0.0), h, WHITE);
        }
    }
    // the guard: wires that stand off the glass, held at top and bottom
    for x in [-2.55f32, 0.0, 2.55] {
        if there(k, 20 + x as i64, 0.8) {
            let d = 1.62 - 0.055 * x * x;
            k.hose(&[v(x, 6.8, front - 0.2), v(x, 6.2, front - d * 0.72), v(x, 4.1, front - d), v(x, 2.0, front - d * 0.72), v(x, 1.4, front - 0.2)], 0.12 * u, Dab::JointDark, &|_| h);
        }
    }
    k.hose(&[v(-3.7, 3.35, front - 0.2), v(-3.2, 3.35, front - 1.0), v(0.0, 3.35, front - 1.66), v(3.2, 3.35, front - 1.0), v(3.7, 3.35, front - 0.2)], 0.12 * u, Dab::JointDark, &|_| h);
}

fn gutter_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let yellow = |up: f32| Ink::new(t.shell, Stuff::Enamel).lit(up);
    let black = Ink::new(Rgb::hex(0x26241C), Stuff::Plastic);
    match seat {
        Seat::Head => {
            plot(c, q, LAMP, 0.35, &|o| {
                // slots at the sides, for the heat; a plate with its number on the back
                if o.face % 2 == 1 && o.within(1.2, 6.0, 5.0, 4.0) > 0.0 && o.py % 3 == 0 { return Some(black) }
                if o.face == 2 {
                    let d = o.within(0.0, 6.0, 7.0, 3.6);
                    if o.says(&number(q.l.seed, 4), 0.0, 4.8) { return Some(black) }
                    if d > 0.0 { return Some(Ink::new(t.second, Stuff::Enamel).seam(d + 0.4)) }
                }
                Some(yellow(0.0).seam((o.y - 1.6).abs() + 0.5).seam((o.y - 10.4).abs() + 0.5))
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, HULL, 0.45, &|o| {
                let side = o.face % 2 == 1;
                // (how far toward the front one is, along a side)
                let fore = if o.face == 3 { o.x } else { -o.x };
                if side && (-3.8..1.0).contains(&fore) && (2.5..7.5).contains(&o.y) && o.py % 2 == 1 { return Some(Ink::new(Rgb::hex(0x484022), Stuff::Enamel)) }
                // the strip along the front that something catches on
                if o.face == 0 && (8.6..9.6).contains(&o.y) { return Some(if (o.px / 2) % 2 == 0 { Ink::new(Rgb::hex(0x23473B), Stuff::Enamel) } else { black }) }
                let i = yellow(if o.y > 9.6 { -1.2 } else { 0.0 });
                let door = o.within(0.0, 5.0, 11.0, 6.6);
                Some(if o.face == 2 { i.seam(door.abs() + 0.2) } else if side { i.seam((fore - 2.6).abs() + 0.2) } else { i })
            });
            plot(c, q, TUB, 0.4, &|o| {
                let i = Ink::new(t.second, Stuff::Enamel).seam((o.y - 0.9).abs() + 0.5);
                if o.face == 2 {
                    // the flap it is emptied by
                    let d = o.within(0.0, 3.0, 7.4, 2.8);
                    if o.within(0.0, 3.0, 1.6, 0.8) > 0.0 { return Some(Ink::new(t.joint.scale(0.5), Stuff::Metal)) }
                    return Some(i.seam(d.abs() + 0.2));
                }
                Some(i)
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x5A4A3A));
            paints(c, q, Seat::LegL, Stuff::Cloth, Paint { shell: 0xDCD5BA, second: 0x9A8A78, trim: 0x8A5C3C, ..q.l.model().paint }, 0xB08A44);
            let (x0, y0) = bank(Seat::LegL);
            swatch(c, q, (x0 + 32, y0 + 8), Ink::new(Rgb::hex(0xE2E0DA), Stuff::Plastic));
        }
        _ => stock_paint(c, q, seat),
    }
}

/// Two coils stand up in the lamp and a wire lies under them, and they are what it looks at one with.
fn gutter_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let hot = m.tints().glow;
    // ribbed glass before a bowl of grey tin: lighter toward the middle, and warm with something burning in it
    let tin = Rgb::hex(0x34332F).lerp(Rgb::hex(0x7A4A1C), d.power * 0.70);
    all(|x, y, fx, fy| {
        let r = visage::oval(fx - 26.0, fy - 26.0, 28.0, 27.0, 2.6);
        let ring = [1.0f32, 0.86, 1.06, 0.92][((r * 9.0) as usize) % 4];
        c.set(x, y, tin.scale((1.12 - 0.72 * r * r).max(0.26) * ring));
    });
    let core = Rgb::hex(0xFFF2C8);
    let burn = |c: &mut Canvas, x: i32, y: i32, white: bool, k: f32| {
        if k < 0.05 { c.set(x, y, Rgb::hex(if white { 0x8A847A } else { 0x5E584E })) } else { lit(c, x, y, Rgb::hex(0xA83A18).lerp(if white { core } else { hot }, ((k - 0.2) * 1.4).clamp(0.0, 1.0))) }
    };
    let halo = |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, k: f32| {
        all(|x, y, fx, fy| {
            let e = (x0 - fx).max(fx - x1).max(0.0).hypot((y0 - fy).max(fy - y1).max(0.0));
            if e > 0.0 && e < 6.0 { c.over(x, y, hot, k * 0.50 * (1.0 - e / 6.0).powi(2)); }
        });
    };
    let dead = |i: usize| m.age() > 3.2 && i == (m.seed % 2) as usize;
    let post = Rgb::hex(0x9A9284);
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 11.0;
        let (cx, cy) = (home + d.gaze[0] * 3.0, 21.5 - d.gaze[1] * 2.6);
        let k = if dead(i) { 0.0 } else { d.power };
        let lid = d.lid[i];
        let (up, low) = (10.0 * lid.min(1.25) - 0.6, 7.4 * (1.0 - 0.8 * d.squint) * lid.min(1.0));
        // the pins that hold it
        for (x, y0, y1) in [(home - 6.5, 3, 12), (home + 5.5, 3, 12), (home, cy as i32 + 6, 33)] {
            for y in y0..y1 { c.over(x as i32, y, post, 0.55); }
        }
        let edge = |dx: i32| {
            let inn = -(dx as f32 + 0.5) * out / 5.0; // -1 the outer end .. 1 the inner
            if d.merry { let a = cy - 3.0 + (dx as f32 + 0.5).abs() * 1.15; return (a, a + 3.0); }
            if lid < 0.10 { return (cy + 2.0, cy + 4.0); }
            let a = (cy - up + d.slant * inn * 5.4 - d.brow * 1.6).min(cy + low - 1.5);
            (a + if dx.abs() == 5 || dx == 4 { 1.0 } else { 0.0 }, cy + low - if dx == -5 || dx == 4 { 1.0 } else { 0.0 })
        };
        if k > 0.05 { let (a, b) = edge(0); halo(&mut c, cx - 5.0, a, cx + 5.0, b, k); }
        for dx in -5i32..5 {
            let (a, b) = edge(dx);
            let (a, b) = (a.round() as i32, b.round() as i32);
            for y in a..b {
                // it is wound: every third turn of it is darker, and the ends of a turn are
                burn(&mut c, cx as i32 + dx, y, (-4..=3).contains(&dx) && (y - a) % 3 != 2 && b - a > 3, k);
            }
        }
    }
    // the one that lies: between two pins, and it sags or springs up
    let n = (9.0 + 4.0 * d.wide + 2.0 * d.smile.abs()) as i32;
    let open = (d.open * 5.0).round() as i32;
    let at = |x: i32| { let t = (x as f32 + 0.5) / n as f32; let y = 42.0 + d.smile * 5.6 * (0.42 - t * t); if d.teeth { y + if x.rem_euclid(4) < 2 { 1.6 } else { -1.6 } } else { y } };
    if d.power > 0.05 { halo(&mut c, 26.0 - n as f32, 42.0 - open as f32, 26.0 + n as f32, 43.0 + open as f32, d.power * 0.8); }
    for x in -n..n {
        let (y, next) = (at(x).round() as i32, at((x + 1).min(n - 1)).round() as i32);
        let t = (x as f32 + 0.5) / n as f32;
        let gap = ((1.0 - t * t).max(0.0).sqrt() * open as f32).round() as i32;
        for yy in y.min(next)..=y.max(next) + 1 {
            burn(&mut c, 26 + x, yy - gap, x.abs() < n - 2 && x % 3 != 0, d.power);
            if gap > 0 { burn(&mut c, 26 + x, yy + gap, x % 3 != 0, d.power); }
        }
    }
    for x in [25 - n, 26 + n] {
        for y in at(n).round() as i32 - 1..FACE { c.over(x, y, post, 0.8); }
    }
    // water gets into it, and runs down the inside of the glass
    if d.tears > 0.05 {
        for i in 0..2 {
            let (x, long) = (if i == 0 { 12 } else { 38 }, 5.0 + 16.0 * d.tears);
            for y in 0..long as i32 { c.over(x, 30 + y, Rgb::hex(0xBFE6F6), 0.80); c.over(x + 1, 30 + y, Rgb::hex(0xE8F8FF), 0.50); }
            let q = 30 + ((st.clock * 0.5 + i as f32 * 0.4).fract() * long) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, q + dy, Rgb::hex(0xE4FAFF)); }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.0 {
        // the glass has been put in, on one side
        let left = m.seed % 2 == 1;
        visage::within(&mut c, m, &|x, y| { let x = if left { x } else { 52.0 - x }; 9.0 + 5.0 * (m.age() - 3.0) - (x - 3.0).hypot(y - 46.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5 });
    }
    c
}

// ---------------------------------------------------------------- 2 Skimmer
// A disc one could put a dinner on, eight texels and a half to the top of its head. The dust goes round in a drum of glass
// behind the head on their right, a fan under a grating on their left; the wand is folded over the back of it like the tail
// of something that stings.
const SKIM: f32 = 8.6;
static SKIM_CAST: Mould = { const G: f32 = 53.0 / SKIM; Mould {
    torso: &[[0.0, 5.0 * G, 5.0 * G, 5.0 * G], [4.0, 6.2 * G, 6.2 * G, 6.2 * G], [20.0, 6.2 * G, 6.2 * G, 6.2 * G]], arm: &[[0.0, 0.8 * G, 0.8 * G], [20.0, 0.6 * G, 0.6 * G]],
    leg: &[[0.0, 0.6 * G, 1.6 * G, 1.6 * G, 5.6 * G], [24.0, 0.6 * G, 1.6 * G, 1.6 * G, 5.6 * G], [26.0, 0.6 * G, 1.6 * G, 1.6 * G, 3.3 * G]],
    head: [6.2 * G, 3.9 * G, 6.2 * G], shoulder: 3.3 * G, hip: 1.4 * G, crotch: 0.7 * G, knee: 1.6 * G, ankle: 5.0 * G,
    joint: 0.9 * G, elbow: 3.4 * G, wrist: 5.6 * G, hand: 1.6 * G, reach: 7.2 * G, foot: [-7.4 * G, 1.4 * G], neck: 0.9 * G,
} };
const DECK: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 10 };
const JAR: Skin = Skin { x: 0, y: 20, front: 4, side: 4, rows: 6 };
const TURRET: Skin = Skin { x: 0, y: 46, front: 8, side: 8, rows: 9 };

fn skim(k: &mut Kit) {
    match k.seat { Seat::Head => skim_head(k), Seat::Torso => skim_body(k), _ => stock(k) }
}
fn skim_body(k: &mut Kit) {
    let u = unit(k, SKIM);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    // ---- the deck, a plate with a rolled edge, and under it a skirt of bristles, two wheels and not much daylight
    if shell::open(&k.l) {
        guts(k, v(0.0, 2.0, -0.6), v(6.4, 1.9, 7.4), on);
        k.cone(v(0.0, 0.9, 0.0), v(0.0, 0.7, 0.0), 5.6 * u, 5.6 * u, 16, Dab::Black, Dab::Black, on);
    }
    spun(k, v(0.0, 0.0, 0.0), no, DECK, &r(&[(3.34, 0.05), (3.30, 4.6), (3.05, 5.6), (2.55, 6.15), (1.30, 6.2), (0.95, 5.9)]), 20, on);
    k.cone(v(0.0, 0.98, 0.0), v(0.0, 0.80, 0.0), 5.9 * u, 5.5 * u, 20, Dab::Black, Dab::Black, on);
    for j in 0..26 {
        let dir = |j: usize| { let t = j as f32 / 26.0 * TAU; Vec3::new(t.sin(), 0.0, -t.cos()) };
        let (a, b) = (dir(j), dir(j + 1));
        let uv = k.dab(if j % 2 == 0 { Dab::Own } else { Dab::Black });
        let low = v(0.0, if j % 3 == 1 { 0.16 } else { 0.03 }, 0.0);
        k.flat([a * 5.5 * u + v(0.0, 0.98, 0.0), a * 5.9 * u + low, b * 5.9 * u + low, b * 5.5 * u + v(0.0, 0.98, 0.0)], [uv, uv + Vec2::new(0.0, 5.0), uv + Vec2::new(2.0, 5.0), uv + Vec2::new(2.0, 0.0)], a + b, on, WHITE);
    }
    for side in [-1.0f32, 1.0] {
        disc(k, v(side * 5.6, 1.6, 0.0), side, 1.55 * u, 1.1 * u, Dab::Rubber, 6, W::one(B::leg(side)[1]));
        k.hull(v(side * 5.95, 2.3, 0.0), no, &[[1.05, 0.5, 1.4, 0.0, 0.0], [0.55, 0.85, 2.0, 0.0, 0.0], [-0.55, 0.9, 2.3, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Shell, &|_| on);
        shoulder(k, side, 6.2 * u, 0.62 * u, on);
    }
    // ---- the bumper: a rubber tyre all round, held off the body by springs, so that it can say sorry to the furniture
    let gone = !there(k, 30, 0.8);
    for i in 0..20 {
        let t = |j: usize| (j as f32 / 20.0) * TAU;
        let (a, b) = (t(i), t(i + 1));
        let mid = (a + b) * 0.5;
        if mid.cos() < -0.92 || gone && (2.6..4.4).contains(&mid) { continue }
        let c = Vec3::new(mid.sin(), 0.0, -mid.cos());
        let q = Quat::from_rotation_y(-mid);
        k.block(c * 7.0 * u + v(0.0, 1.62, 0.0), v(2.28, 0.95, 0.62), q, 0.2 * u, Dab::Rubber, on);
        k.plate(c * 7.31 * u + v(0.0, 1.66, 0.0), v(2.2, 0.26, 0.08), q, Dab::Trim, on);
        if i % 5 == 2 { k.coil(c * 6.1 * u + v(0.0, 1.7, 0.0), c * 6.8 * u + v(0.0, 1.7, 0.0), 0.30 * u, 2.0, 0.11 * u, Dab::JointDark, on); }
    }
    // ---- in front, the lip it eats with, and the bar it is picked up by
    k.hull(v(0.0, 1.0, -5.2), no, &[[0.45, 2.7, 0.7, 0.0, 0.0], [0.1, 3.1, 1.1, 0.0, 0.0], [-0.42, 3.3, 1.2, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.3, Dab::Joint, &|_| on);
    k.hose(&[v(-2.2, 3.2, -4.3), v(-1.9, 4.05, -4.9), v(0.0, 4.35, -5.2), v(1.9, 4.05, -4.9), v(2.2, 3.2, -4.3)], 0.20 * u, Dab::Joint, &|_| on);
    for side in [-1.0f32, 1.0] {
        k.hub(v(side * 2.2, 3.4, -4.35), Vec3::Y, 0.42 * u, 0.3 * u, 8, Dab::Black, Dab::Black, on);
    }
    // ---- the drum of glass, let into the deck, and what goes round in it. It slides down out of the way of a larger head
    // than it was sold with
    let large = k.s.head_w > 8.0 * u;
    let (jar, turn, tall) = (v(3.3, 3.3, 3.2), W::one(B::ToeR), if large { 1.3 } else { 3.3 });
    k.lathe(jar + v(0.0, tall, 0.0), no, &r(&[(0.72, 0.5), (0.64, 1.5), (0.34, 2.10), (-0.05, 2.14)]), 12, Dab::Joint, on);
    k.lathe(jar, no, &r(&[(0.32, 2.10), (0.12, 2.36), (-0.2, 2.36)]), 12, Dab::Joint, on);
    k.plate(jar + v(0.0, tall + 0.82, 0.0), v(0.5, 0.34, 2.0), ry(38.0), Dab::Trim, on);
    k.turned(jar, no, &r(&[(tall, 1.98), (0.3, 1.98)]), 12, (JAR.x as f32, JAR.y as f32), 16.0, JAR.rows as f32, 1.0, on);
    for i in 0..3 {
        let g = (i as f32 / 3.0 + 0.09) * TAU;
        k.rod(jar + v(g.sin() * 2.12, tall, g.cos() * 2.12), jar + v(g.sin() * 2.12, 0.1, g.cos() * 2.12), 0.10 * u, Dab::Joint, on);
    }
    k.cone(jar + v(0.0, tall, 0.0), jar + v(0.0, 0.2, 0.0), 0.42 * u, 0.20 * u, 6, Dab::JointDark, Dab::JointDark, on);
    dipped(k, Seat::LegL, |k| {
        // fluff, and what was in the fluff: a button, a key, and somebody's ring
        let up = tall / 3.3;
        for i in 0..13 {
            let (t, h) = (i as f32 * 2.17, (0.42 + (i as f32 * 0.19).powf(1.5) % 2.3) * up);
            let far = 1.45 - (i as f32 * 0.53) % 0.75;
            let s = 0.30 + (i as f32 * 0.29) % 0.24;
            k.block(jar + v(t.sin() * far, h, t.cos() * far), v(s * 1.5, s, s), Quat::from_rotation_y(t) * rz(t * 40.0), s * 0.25 * u, [Dab::Second, Dab::SecondDark, Dab::Own][i % 3], turn);
        }
        k.hub(jar + v(1.35, 1.7 * up, 0.5), Vec3::new(1.0, 0.3, 0.4), 0.36 * u, 0.14 * u, 8, Dab::Trim, Dab::Trim, turn);
        hoop(k, jar + v(-0.75, 2.05 * up, -1.25), Vec3::new(0.35, 0.5, -1.0), 0.46 * u, 0.13 * u, 0.17 * u, 10, Dab::Shell, turn);
        let q = ry(70.0) * rz(35.0);
        let key = jar + v(-1.0, 1.35 * up, 1.1);
        k.plate(key, v(1.1, 0.13, 0.13), q, Dab::Joint, turn);
        hoop(k, key + q * v(-0.7, 0.0, 0.0), q * Vec3::Z, 0.28 * u, 0.12 * u, 0.13 * u, 6, Dab::Joint, turn);
    });
    // ---- the fan, under a grating
    let (fan, spin) = (v(-3.3, 3.32, 3.1), W::one(B::ToeL));
    k.lathe(fan, no, &r(&[(0.34, 1.62), (0.30, 1.98), (-0.02, 2.12)]), 12, Dab::Joint, on);
    k.hub(fan + v(0.0, 0.32, 0.0), Vec3::Y, 1.60 * u, 0.06 * u, 12, Dab::Black, Dab::Black, on);
    for i in 0..5 {
        let q = Quat::from_rotation_y(i as f32 / 5.0 * TAU);
        k.plate(fan + q * v(0.0, 0.40, 0.85), v(0.72, 0.07, 1.3), q * rz(16.0), Dab::Trim, spin);
    }
    k.hub(fan + v(0.0, 0.46, 0.0), Vec3::Y, 0.36 * u, 0.2 * u, 8, Dab::Joint, Dab::Joint, spin);
    for i in 0..3 {
        k.plate(fan + v(0.0, 0.60, 0.0), v(3.5, 0.10, 0.16), ry(60.0 * i as f32), Dab::JointDark, on);
    }
    // ---- the wand: two lengths of pipe with a knuckle between them and a flat mouth at the end. Over a head of its own it
    // is folded; whoever has been given a larger one has it trailing behind
    if there(k, 33, 0.5) {
        let (sp, ch) = (W::one(B::Spine), W::one(B::Chest));
        let (a, b, c) = if large { (v(0.0, 3.9, 5.0), v(0.0, 5.0, 8.6), v(0.0, 1.9, 12.6)) } else { (v(0.0, 3.9, 5.2), v(0.0, 8.4, 8.0), v(0.0, 11.5, 3.0)) };
        k.hub(a - v(0.0, 0.45, 0.0), Vec3::Y, 0.95 * u, 0.6 * u, 10, Dab::Joint, Dab::Joint, on);
        k.ball(a, Vec3::splat(0.70 * u), Dab::Black, on);
        k.cone(b, a, 0.42 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, sp);
        k.collar(a.lerp(b, 0.5), b - a, 0.60 * u, 0.7 * u, Dab::Shell, sp);
        k.hub(b, Vec3::X, 0.78 * u, 1.3 * u, 10, Dab::Black, Dab::Trim, sp);
        k.cone(c, b, 0.36 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, ch);
        k.collar(b.lerp(c, 0.42), c - b, 0.54 * u, 1.1 * u, Dab::Shell, ch);
        // the flat mouth, with a strip of bristle to it
        let (d, tip) = if large { (Vec3::new(0.0, -1.0, 0.45).normalize(), c) } else { (Vec3::new(0.0, -0.40, -1.0).normalize(), c) };
        let q = facing(-d, if large { Vec3::Y } else { Vec3::new(0.0, 1.0, -0.4) });
        k.ball(tip, Vec3::splat(0.52 * u), Dab::Black, ch);
        set(k, tip + d * 1.05 * u, q, |k| {
            k.hull(Vec3::ZERO, no, &[[0.8, 0.6, 0.5, 0.0, 0.0], [0.3, 1.5, 0.62, 0.0, 0.0], [-0.5, 2.7, 0.56, 0.0, 0.0], [-0.8, 2.75, 0.46, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| ch);
            k.plate(v(0.0, -0.88, 0.0), v(5.2, 0.16, 0.6), no, Dab::Joint, ch);
            for i in 0..7 { k.plate(v(-2.25 + 0.75 * i as f32, -1.12, 0.0), v(0.62, 0.42, 0.34), no, if i % 2 == 0 { Dab::Own } else { Dab::Black }, ch); }
        });
        // the hose, from the foot of it to the drum
        k.hose(&[v(0.6, 3.6, 5.2), v(1.4, 4.7, 6.2), v(2.9, tall + 4.6, 5.3), v(3.3, tall + 4.0, 3.6)], 0.34 * u, Dab::Rubber, &|_| on);
    }
    // ---- a stalk with a ball on it for a neck, and the pedal it is switched off with, which it does not care for
    k.lathe(v(0.0, 3.3, 0.35), no, &r(&[(0.42, 1.0), (0.30, 1.75), (0.0, 1.95)]), 12, Dab::Joint, on);
    let w = nape(B::Pelvis, 3.4 * u, k.s.chin);
    let top = k.s.chin - 0.1 * u;
    k.bellows(Vec3::new(0.0, top, 0.4 * u), v(0.0, 3.5, 0.4), 0.95 * u, 0.16 * u, 3, &|t| w(top + (3.5 * u - top) * t));
    k.hub(v(-3.9, 3.35, -2.0), Vec3::Y, 0.95 * u, 0.4 * u, 10, Dab::Joint, Dab::Trim, on);
    scruff(k, 0.95 * u);
}

/// A turret with one wide lens in it, a lip over that, and a feeler on top by which it knows what it will go under.
fn skim_head(k: &mut Kit) {
    let u = unit(k, 3.9);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.2 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    cuff(k, 1.05 * u, 0.5 * u, Dab::Joint);
    if shell::open(&k.l) {
        k.hub(v(0.0, 1.9, 0.3), Vec3::Y, 1.6 * u, 2.2 * u, 10, Dab::Black, Dab::JointDark, h);
        k.cog(v(0.0, 2.9, 0.4), Vec3::Y, 1.8 * u, 0.24 * u, 10, Dab::Joint, h);
        k.cable(&[v(-1.6, 1.0, -0.6), v(-2.1, 2.4, 0.6), v(0.6, 2.9, 1.8), v(1.9, 1.2, 1.0)], 0.13 * u, 0, &|_| h);
        k.cable(&[v(1.6, 1.0, -0.8), v(2.0, 2.6, 0.2), v(-0.4, 2.7, 2.0), v(-1.7, 0.9, 1.4)], 0.13 * u, 1, &|_| h);
    }
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    spun(k, v(0.0, 0.0, 0.0), no, TURRET, &r(&[(3.72, 1.7), (3.40, 2.45), (2.35, 3.0), (1.05, 3.05), (0.45, 2.55), (0.10, 1.6)]), 16, h);
    if shell::age(&k.l) < 3.3 {
        k.hub(v(0.0, 3.70, 0.0), Vec3::Y, 1.72 * u, 0.12 * u, 16, Dab::ShellLight, Dab::ShellLight, h);
    }
    k.hub(v(0.0, 0.12, 0.0), Vec3::Y, 1.62 * u, 0.16 * u, 12, Dab::Black, Dab::Black, h);
    k.lathe(v(0.0, 3.76, 0.5), no, &r(&[(0.36, 0.5), (0.28, 0.9), (0.0, 1.0)]), 10, Dab::Trim, h);
    // the eye: a wide frame of bright metal, a black gasket, the glass, and a lip over it like the peak of a cap
    set(k, v(0.0, 1.98, -2.75), no, |k| {
        let stad = |w: f32, h_: f32, a: f32, b: f32| [[a * u, w * u, h_ * u, 0.0, 0.0], [b * u, w * u, h_ * u, 0.0, 0.0]];
        k.hull(Vec3::ZERO, rx(90.0), &stad(2.75, 1.36, 0.9, -0.42), 0.62, Dab::Joint, &|_| h);
        k.hull(d(0.0, 0.0, -0.06), rx(90.0), &stad(2.50, 1.14, 0.5, -0.44), 0.62, Dab::Black, &|_| h);
        k.bulge(d(0.0, 0.0, -0.51), Vec2::new(4.70, 2.06) * u, 0.34 * u, 6);
        k.hull(d(0.0, 1.22, -0.40), rx(-7.0), &[[0.16, 2.2, 0.5, 0.0, 0.0], [0.02, 2.65, 0.78, 0.0, 0.0], [-0.16, 2.75, 0.82, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.55, Dab::Shell, &|_| h);
    });
    for side in [-1.0f32, 1.0] {
        k.boss(v(side * 3.0, 1.9, 0.6), Vec3::X * side, 1.5 * u, 1.9 * u, 0.36 * u, 0.2 * u, Dab::Joint, h);
        k.slots(v(side * 3.2, 1.9, 0.6), Vec3::Z * -side, Vec3::Y, 1.2 * u, 1.0 * u, 3, Dab::Black, h);
    }
    // (it bends when something is lower than it thought)
    if there(k, 5, 0.9) {
        let w = W::one(B::Ahoge);
        let a = Vec3::new(o.x - 1.9 * u, v(0.0, 3.55, 0.0).y, v(0.0, 0.0, 0.9).z);
        k.coil(a + d(0.0, 0.75, 0.0), a, 0.17 * u, 3.0, 0.08 * u, Dab::Joint, h);
        k.hose(&[a + d(0.0, 0.6, 0.0), a + d(0.0, 1.7, 0.12), a + d(0.0, 2.7, 0.55)], 0.07 * u, Dab::Black, &|_| w);
        k.ball(a + d(0.0, 2.8, 0.6), Vec3::splat(0.24 * u), Dab::Trim, w);
    }
}

fn skim_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let mint = Ink::new(t.shell, Stuff::Enamel);
    let cream = Ink::new(t.second, Stuff::Enamel);
    match seat {
        Seat::Head => {
            plot(c, q, TURRET, 0.3, &|o| {
                // two tones, and a bright line between them
                Some(if (3.8..4.6).contains(&o.y) { Ink::new(t.joint, Stuff::Metal).lit(1.0) } else if o.y >= 4.6 { cream.seam(o.y - 4.4) } else { mint.seam((o.y - 1.6).abs() + 0.5) })
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, DECK, 0.35, &|o| {
                let a = o.gx as f32 / 88.0; // 0 the front .. 0.5 the back .. 1
                // the deck is divided like a cake: four seams, and a ring where the edge is rolled
                let rad = [0.13f32, 0.37, 0.63, 0.87].iter().map(|s| (a - s).abs() * 88.0 / 2.0).fold(9.0f32, f32::min);
                if o.y > 6.9 { return Some(cream.seam((o.y - 7.0).abs() + 0.3)) }
                if (6.2..=6.9).contains(&o.y) { return Some(Ink::new(t.joint, Stuff::Metal).lit(1.0)) }
                Some(mint.seam(if o.y > 1.6 && o.y < 5.4 { rad + 0.2 } else { 9.0 }).seam((o.y - 4.6).abs() + 0.45))
            });
            // glass: nothing at all, but for the light on it, and a tide mark where the dust has been
            glass(c, q, JAR, 0xC4E4DE, 9);
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xC8B98E));
            paints(c, q, Seat::LegL, Stuff::Metal, Paint { shell: 0xE0B040, second: 0x9C958A, trim: 0xC8483A, joint: 0xB8BEC4, ..q.l.model().paint }, 0x6E6258);
        }
        _ => stock_paint(c, q, seat),
    }
}

/// One wide eye behind one wide glass, with a shutter above it and another below, and a row of little lamps that say how
/// full it is and, when it forgets itself, how it feels.
fn skim_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let glow = t.glow;
    let lid = (d.lid[0] + d.lid[1]) * 0.5;
    let (cx, cy) = (26.0 + d.gaze[0] * 8.0, 23.0 - d.gaze[1] * 4.0);
    let shade = t.shell.mix(Rgb::hex(0x3A4A48), 0.25);
    let ring = glow.mix(Rgb::hex(0x0E3A40), 0.45);
    // (glad, the lower one comes up in a bow; sorry, the upper one hangs down at its ends; angry, in the middle)
    let top = |x: f32| { let v = ((x - 26.0) / 26.0).abs(); 1.5 + 41.5 * (1.0 - lid.min(1.0)).powf(1.25) + d.slant.max(0.0) * (1.0 - v) * 15.0 - d.slant.min(0.0) * v * v * 24.0 - d.brow * 2.0 };
    let low = |x: f32| { let v = ((x - 26.0) / 26.0).abs(); 42.0 - d.squint * 11.0 - if d.merry { 24.0 * (1.0 - v * v * 1.1) } else { d.smile.max(0.0) * 9.0 * (1.0 - v * v) } };
    all(|x, y, fx, fy| {
        let (tp, lw) = (if d.merry { 10.0 } else { top(fx) }, low(fx));
        let up = fy < tp;
        if (up || fy > lw) && m.on || !m.on && !(20.0..=24.0).contains(&fy) {
            if fy > 42.0 {
                c.set(x, y, Rgb::hex(0x14181A));
                return;
            }
            // the shutters: pressed out of the same plate as the rest, with a rib across and a lip of rubber
            let edge = if m.on { if up { tp - fy } else { fy - lw } } else if fy < 20.0 { 20.0 - fy } else { fy - 24.0 };
            let col = if edge < 1.3 { Rgb::hex(0x1E2224) } else if edge < 2.6 { shade.scale(1.22) } else if (edge as i32) % 6 == 5 { shade.scale(0.80) } else { shade };
            c.set(x, y, col);
            return;
        }
        // the glass, and what is a long way behind it
        let r = visage::oval(fx - 26.0, fy - 22.0, 27.0, 21.0, 2.2);
        c.set(x, y, Rgb::hex(0x0C1214).lerp(Rgb::hex(0x1E3034), (1.0 - r).clamp(0.0, 1.0) * (0.4 + 0.6 * d.power)));
        if !m.on { return }
        let e = visage::oval(fx - cx, fy - cy, 17.5 + 2.0 * (lid - 1.0).max(0.0) * 4.0, 15.0, 2.3);
        if e < 1.0 {
            let blade = ((fy - cy).atan2(fx - cx) * 9.0 / TAU + e * 0.6).rem_euclid(1.0) < 0.14;
            let mut col = if e > 0.88 { ring } else if e > 0.72 { glow.scale(0.74) } else { glow };
            if blade && e < 0.88 { col = col.scale(0.78) }
            // the pupil lies on its side, as wide as it is dark
            let p = visage::oval(fx - cx, fy - cy, 4.0 + 7.5 * d.pupil, 4.6 + 3.0 * d.pupil, 2.0);
            if p < 1.0 { col = Rgb::hex(0x061418) } else if p < 1.25 { col = glow.mix(Rgb::WHITE, 0.45) }
            let col = col.scale(0.25 + 0.75 * d.power);
            if p < 1.0 { c.set(x, y, col) } else { lit(&mut c, x, y, col) }
        }
        // light on the front of it
        if visage::oval(fx - 12.0, fy - 10.0, 5.0, 2.6, 2.0) < 1.0 || visage::oval(fx - cx - 5.0, fy - cy - 5.0, 2.4, 1.8, 2.0) < 1.0 && e < 0.9 { c.over(x, y, Rgb::hex(0xF4FFFE), 0.88) }
    });
    // the little lamps: nine of them under the glass
    for i in -4i32..=4 {
        let v = i as f32 / 4.0;
        let y = 47.0 + (d.smile * 5.6 * (0.45 - v * v)) + if d.teeth { if i % 2 == 0 { 1.5 } else { -1.5 } } else { 0.0 };
        let tall = 1 + (d.open * 3.0 * (1.0 - v * v)).round() as i32;
        for dy in -tall..=tall {
            for dx in 0..4 {
                let (px, py) = (24 + i * 5 + dx, y as i32 + dy);
                if d.power > 0.08 { lit(&mut c, px, py, t.trim.mix(Rgb::hex(0xFFD8A0), 0.35).scale(0.35 + 0.65 * d.power)) } else { c.set(px, py, Rgb::hex(0x3A3230)) }
            }
        }
    }
    if d.tears > 0.05 {
        // it has nothing to cry with but what it has mopped up
        for i in 0..2 {
            let x = if i == 0 { 9 } else { 41 };
            for y in 26..(27.0 + 15.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0xA8DCE8), 0.85); c.over(x + 1, y, Rgb::hex(0xE4FAFF), 0.65); }
            let y = 28 + ((st.clock * 0.5 + i as f32 * 0.45).fract() * 13.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, y + dy, Rgb::hex(0xE4FAFF)); }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.0 {
        visage::within(&mut c, m, &|x, y| 8.0 + 6.0 * (m.age() - 3.0) - (x - if m.seed % 2 == 0 { 46.0 } else { 5.0 }).hypot(y - 8.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5);
    }
    c
}

// ---------------------------------------------------------------- 3 Pathfinder
// Six wheels on two bent legs a side, a box in gold foil under a table of glass, and at the front of it a mast with two eyes
// on. It was built for a place where there is nobody, and it carries that place about with it in the treads.
const PATH: f32 = 31.0;
static PATH_CAST: Mould = { const G: f32 = 53.0 / PATH; Mould {
    torso: &[[0.0, 5.0 * G, 1.4 * G, 15.0 * G], [10.0, 4.8 * G, 1.4 * G, 14.6 * G], [20.0, 4.2 * G, 1.0 * G, 14.0 * G]], arm: &[[0.0, 1.0 * G, 1.0 * G], [20.0, 0.8 * G, 0.8 * G]],
    leg: &[[0.0, 1.3 * G, 2.9 * G, 2.9 * G, 7.5 * G], [26.0, 1.3 * G, 2.9 * G, 2.9 * G, 7.5 * G]],
    head: [11.0 * G, 6.4 * G, 6.6 * G], shoulder: 11.6 * G, hip: 6.4 * G, crotch: 5.6 * G, knee: 2.9 * G, ankle: 9.667 * G,
    joint: 2.6 * G, elbow: 7.0 * G, wrist: 11.0 * G, hand: 2.6 * G, reach: 6.2 * G, foot: [-35.0 * G, 2.6 * G], neck: 1.0 * G,
} };
const FOIL: Skin = Skin { x: 0, y: 0, front: 9, side: 13, rows: 8 };
const TABLE: (i32, i32, i32, i32) = (0, 20, 12, 16);
const WING: [(i32, i32, i32, i32); 2] = [(12, 20, 6, 13), (18, 20, 6, 13)];
const EYES: Skin = Skin { x: 0, y: 46, front: 14, side: 10, rows: 9 };
const RED: u32 = 0xA85A38;

fn path(k: &mut Kit) {
    match k.seat { Seat::Head => path_head(k), Seat::Torso => path_body(k), _ => stock(k) }
}
/// A wheel to go where there are no roads: a hoop of tin with bars across it, on bent spokes. One can see through it.
fn tin_wheel(k: &mut Kit, c: Vec3, out: f32, r: f32, wide: f32, w: W) {
    hoop(k, c, Vec3::X, r * 0.95, r * 0.12, wide, 16, Dab::Joint, w);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        let q = Quat::from_rotation_x(a);
        // (set aslant, one way on this half of it and the other way on that)
        for s in [-1.0f32, 1.0] {
            k.plate(c + q * Vec3::new(s * wide * 0.25, r * 0.965, 0.0), Vec3::new(wide * 0.52, r * 0.085, r * 0.085), q * Quat::from_rotation_y(s * 0.34), Dab::JointDark, w);
        }
    }
    for i in 0..5 {
        let q = Quat::from_rotation_x((i as f32 + 0.5) / 5.0 * TAU);
        let x = out * wide * 0.16;
        k.plate(c + q * Vec3::new(x, r * 0.36, r * 0.07), Vec3::new(wide * 0.30, r * 0.44, r * 0.11), q * Quat::from_rotation_x(0.30), Dab::Bone, w);
        k.plate(c + q * Vec3::new(x, r * 0.68, r * 0.02), Vec3::new(wide * 0.30, r * 0.42, r * 0.11), q * Quat::from_rotation_x(-0.34), Dab::Bone, w);
    }
    k.hub(c + Vec3::X * out * wide * 0.12, Vec3::X, r * 0.27, wide * 0.62, 8, Dab::Second, Dab::JointDark, w);
}
fn path_body(k: &mut Kit) {
    let u = unit(k, PATH);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    // ---- wheels, and the legs they stand on: a long one that rocks about the middle of the body, and a short one that
    // rocks about the end of that
    for side in [-1.0f32, 1.0] {
        let [thigh, shin, _, toe] = B::leg(side);
        let level = W::one(thigh);
        let x = side * 7.5;
        for (i, z) in [0.0f32, 7.35, 14.7].into_iter().enumerate() {
            if there(k, 40 + i as i64 + if side > 0.0 { 5 } else { 0 }, 0.35) {
                dipped(k, Seat::LegL, |k| tin_wheel(k, v(x, 2.9, z), side, 2.9 * u, 2.6 * u, W::mix(shin, toe, z / 14.7)));
            }
            // the fork that carries it, from the motor that steers it down the inside to the hub
            k.block(v(x - side * 1.55, 4.7, z), v(0.42, 4.4, 1.0), no, 0.1 * u, Dab::Shell, level);
            k.block(v(x - side * 0.8, 6.8, z), v(1.9, 0.44, 1.0), no, 0.1 * u, Dab::Shell, level);
            k.hub(v(x - side * 0.3, 7.4, z), Vec3::Y, 0.62 * u, 1.2 * u, 8, Dab::Rubber, Dab::Joint, level);
        }
        let rock = v(side * 5.6, 9.0, 4.4);
        let rear = v(side * 6.6, 7.9, 10.6);
        for (a, b, r) in [(v(x - side * 0.3, 7.9, 0.0), v(side * 6.4, 9.4, 2.2), 0.42f32), (v(side * 6.4, 9.4, 2.2), rock, 0.46), (rock, v(side * 6.4, 9.3, 7.4), 0.46), (v(side * 6.4, 9.3, 7.4), rear, 0.42), (rear, v(x - side * 0.3, 7.9, 7.35), 0.38), (rear, v(x - side * 0.3, 7.9, 14.7), 0.38)] {
            k.cone(a, b, r * u, r * u, 6, Dab::Shell, Dab::ShellDark, level);
        }
        k.knuckle(rock, Vec3::X, 0.95 * u, 1.9 * u, level);
        k.knuckle(rear, Vec3::X, 0.72 * u, 1.5 * u, level);
        k.ball(v(side * 6.4, 9.4, 2.2), Vec3::splat(0.56 * u), Dab::Joint, level);
        shoulder(k, side, 4.8 * u, 0.80 * u, on);
    }
    k.rod(v(-5.6, 9.0, 4.4), v(5.6, 9.0, 4.4), 0.45 * u, Dab::JointDark, W::one(B::ThighR));
    // ---- the box, wrapped against the cold
    if shell::open(&k.l) {
        guts(k, v(0.0, 8.6, 6.8), v(7.2, 3.8, 12.6), on);
    }
    wall(k, FOIL, &cuts(u, [[0.0, 10.9, 4.6, 0.8, 14.4, 0.5], [0.8, 10.7, 5.0, 1.2, 14.8, 0.7], [4.0, 8.6, 5.1, 1.5, 14.9, 0.8], [6.6, 7.0, 4.6, 1.2, 14.4, 0.9], [7.9, 6.3, 3.8, 0.4, 13.6, 0.8]]), [Some(Dab::SecondDark), Some(Dab::SecondDark)], on);
    // ---- the table: cells of blue glass in a frame, and a leaf at either side that stands up a little
    let far = Vec3::new(0.0, 0.0, -1.0);
    dipped(k, Seat::LegL, |k| {
        board(k, v(0.0, 11.75, 7.6), Vec3::X, far, Vec2::new(11.4, 14.4) * u, 0.5 * u, TABLE, Dab::Joint, on);
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            if !there(k, 50 + i as i64, 0.8) { continue }
            let lean = side * 14.0;
            let r = rz(lean) * Vec3::X;
            board(k, v(side * 5.95, 11.8, 7.9) + r * side * 2.1 * u, r, far, Vec2::new(4.2, 11.6) * u, 0.36 * u, WING[i], Dab::Joint, on);
            for z in [3.6f32, 8.0, 12.2] { k.hub(v(side * 5.85, 11.75, z), Vec3::Z, 0.30 * u, 1.1 * u, 6, Dab::JointDark, Dab::JointDark, on); }
        }
    });
    // ---- on it: a dish that looks for whoever sent it, a whip, a rack of what it has found, and a dial that tells the time by
    // the shadow of a pin
    if there(k, 52, 0.7) {
        let c = v(-3.2, 14.6, 11.6);
        k.cone(c, v(-3.2, 11.7, 11.6), 0.34 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, on);
        k.ball(c, Vec3::splat(0.52 * u), Dab::Rubber, on);
        let n = Vec3::new(-0.35, 0.80, 0.50).normalize();
        k.lathe(c + n * 0.55 * u, along(n), &[(0.62 * u, 2.5 * u), (0.42 * u, 2.55 * u), (0.0, 0.8 * u)], 6, Dab::Shell, on);
        k.lathe(c + n * 1.18 * u, along(n), &[(0.04 * u, 2.2 * u), (0.0, 2.2 * u)], 6, Dab::Second, on);
        k.rod(c + n * 2.6 * u, c + n * 1.0 * u, 0.14 * u, Dab::Joint, on);
        k.hub(c + n * 2.7 * u, n, 0.36 * u, 0.24 * u, 6, Dab::Trim, Dab::Trim, on);
    }
    if there(k, 53, 0.8) {
        let s = W::one(B::Chest);
        k.hub(v(4.6, 12.2, 13.8), Vec3::Y, 0.4 * u, 1.0 * u, 8, Dab::Rubber, Dab::Joint, on);
        k.hose(&[v(4.6, 12.6, 13.8), v(4.7, 17.0, 14.2), v(4.9, 21.4, 15.3)], 0.09 * u, Dab::Black, &|t| if t < 0.4 { on } else { s });
        k.wedge(v(4.86, 20.8, 15.9), v(0.10, 1.2, 1.9), rx(-8.0), Vec2::new(1.0, 0.8), Dab::Trim, s);
    }
    k.block(v(3.3, 12.3, 10.6), v(3.4, 0.9, 1.6), no, 0.16 * u, Dab::Shell, on);
    for i in 0..4 {
        let c = v(2.1 + 0.8 * i as f32, 13.2, 10.6);
        if i != 2 || there(k, 54, 0.9) {
            k.hub(c, Vec3::Y, 0.26 * u, 1.3 * u, 6, if i % 2 == 0 { Dab::Rust } else { Dab::Own }, Dab::Joint, on);
            k.hub(c + v(0.0, 0.75, 0.0), Vec3::Y, 0.32 * u, 0.3 * u, 6, Dab::Trim, Dab::Trim, on);
        }
    }
    k.hub(v(3.6, 11.95, 3.4), Vec3::Y, 0.95 * u, 0.3 * u, 10, Dab::ShellLight, Dab::ShellLight, on);
    k.wedge(v(3.6, 12.6, 3.4), v(0.12, 1.1, 0.8), no, Vec2::new(1.0, 1.7), Dab::Trim, on);
    // ---- the arm it picks things up with, held out in front as somebody holds out a hand to an animal
    let (a, b, c, d) = (v(-3.6, 8.4, -1.5), v(-4.6, 10.2, -6.2), v(-3.2, 6.0, -10.0), v(-3.0, 3.9, -10.3));
    k.block(v(-3.6, 8.4, -1.6), v(1.9, 1.9, 1.1), no, 0.3 * u, Dab::Shell, on);
    k.knuckle(a + v(0.0, 0.0, -0.7), Vec3::X, 0.72 * u, 1.7 * u, on);
    k.cone(b, a + v(0.0, 0.0, -0.7), 0.42 * u, 0.50 * u, 6, Dab::Shell, Dab::Shell, on);
    k.knuckle(b, Vec3::X, 0.66 * u, 1.5 * u, on);
    k.cone(c, b, 0.36 * u, 0.42 * u, 6, Dab::Shell, Dab::Shell, on);
    k.cable(&[a + v(0.7, 0.4, -0.8), a.lerp(b, 0.5) + v(0.5, 0.8, 0.0), b + v(0.6, 0.8, 0.0), b.lerp(c, 0.5) + v(0.5, 0.6, -0.4), c + v(0.3, 0.4, 0.0)], 0.14 * u, 2, &|_| on);
    if there(k, 55, 0.6) {
        k.hub(c.lerp(d, 0.45), Vec3::Y, 0.95 * u, 1.5 * u, 8, Dab::Second, Dab::JointDark, on);
        // four tools on it: a drill, a brush, a scoop, a glass to look through
        k.cone(d, d - v(0.0, 2.6, 0.0), 0.34 * u, 0.06 * u, 6, Dab::Joint, Dab::Joint, on);
        k.collar(d - v(0.0, 0.7, 0.0), Vec3::Y, 0.44 * u, 0.24 * u, Dab::JointDark, on);
        let e = c.lerp(d, 0.45);
        k.hub(e + v(1.2, 0.0, 0.0), Vec3::X, 0.46 * u, 0.9 * u, 8, Dab::Rubber, Dab::Own, on);
        k.hub(e + v(0.0, 0.0, -1.25), Vec3::Z, 0.52 * u, 1.0 * u, 8, Dab::JointDark, Dab::Glow, on);
        k.wedge(e + v(-1.4, -0.3, 0.0), v(1.1, 0.8, 1.2), rz(-30.0), Vec2::new(0.6, 1.0), Dab::Joint, on);
    }
    // ---- the mast, with its cables wound round it
    let (low, high) = (11.9 * u, k.s.chin);
    let w = nape(B::Pelvis, low, low + 0.8 * (high - low));
    let at = |t: f32, x: f32, z: f32| Vec3::new(x * u, low + (high - low) * t, (0.4 + 0.5 * (1.0 - t)) * u + z * u);
    k.hub(v(0.0, 12.2, 0.9), Vec3::Y, 1.7 * u, 0.7 * u, 10, Dab::Joint, Dab::JointDark, on);
    k.hub(at(0.12, 0.0, 0.0), Vec3::Y, 1.2 * u, 1.5 * u, 8, Dab::Rubber, Dab::Rubber, w(low));
    let n = 5;
    for i in 0..n {
        let t = |i: usize| 0.16 + 0.72 * i as f32 / n as f32;
        k.cone2(at(t(i + 1), 0.0, 0.0), at(t(i), 0.0, 0.0), 0.66 * u, 0.70 * u, 8, Dab::Shell, Dab::Shell, w(at(t(i + 1), 0.0, 0.0).y), w(at(t(i), 0.0, 0.0).y));
    }
    let wind: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; let g = t * 5.0 * TAU * 0.5; at(0.16 + 0.70 * t, g.sin() * 0.86, -g.cos() * 0.86) }).collect();
    k.cable(&wind, 0.15 * u, 0, &|t| w(low + (high - low) * (0.16 + 0.70 * t)));
    k.cable(&wind.iter().map(|p| Vec3::new(-p.x, p.y + 0.3 * u, 0.8 * u - p.z)).collect::<Vec<_>>(), 0.13 * u, 1, &|t| w(low + (high - low) * (0.16 + 0.70 * t)));
    k.knuckle(at(0.93, 0.0, 0.0), Vec3::X, 1.0 * u, 2.5 * u, W::one(B::Neck));
    scruff(k, 1.0 * u);
}

/// Two eyes on a bar, one for far and one for near, and under them a strip of glass with a line on it.
fn path_head(k: &mut Kit) {
    let u = unit(k, 6.4);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    cuff(k, 1.1 * u, 0.8 * u, Dab::Joint);
    k.hub(v(0.0, 0.75, 0.0), Vec3::Y, 1.5 * u, 0.7 * u, 10, Dab::Rubber, Dab::Rubber, h);
    if shell::open(&k.l) {
        k.block(v(0.0, 3.5, 0.8), d(6.6, 2.6, 2.6), no, 0.3 * u, Dab::Black, h);
        for (i, x) in [-2.6f32, 0.0, 2.6].into_iter().enumerate() {
            k.cog(v(x, 3.6, 1.0), Vec3::Z, 1.1 * u, 0.4 * u, 8, if i == 1 { Dab::Joint } else { Dab::Rust }, h);
            k.cable(&[v(x, 4.6, 0.0), v(x * 0.6, 5.0, 1.6), v(x * 1.2, 3.0, 2.3), v(x * 0.7, 1.7, 1.2)], 0.14 * u, i, &|_| h);
        }
    }
    // the bar: a flat box, wrapped at the back, with a plate over it to keep the sun off
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, EYES, &[cut(0.0, 5.4, 4.5, 1.2, 2.4, 0.5), cut(0.9, 5.1, 4.9, 1.6, 2.8, 0.6), cut(7.4, 1.7, 4.9, 1.6, 2.8, 0.6), cut(8.9, 1.1, 4.3, 1.1, 2.2, 0.6)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    k.block(v(0.0, 5.75, -0.5), d(10.4, 0.34, 5.0), rx(5.0), 0.12 * u, Dab::Shell, h);
    k.block(v(0.0, 6.2, 0.9), d(2.2, 0.9, 2.4), no, 0.24 * u, Dab::Second, h);
    k.hub(v(0.0, 6.2, -0.5), Vec3::Z, 0.40 * u, 0.7 * u, 8, Dab::JointDark, Dab::Trim, h);
    // an eye for far, long and narrow, and one for near, short and broad: a tube each, with a round glass at the end of it
    for (i, (x, y, wide, high, long)) in [(2.95f32, 4.05f32, 3.2f32, 3.0f32, 2.3f32), (-2.30, 3.75, 4.7, 4.1, 0.0)].into_iter().enumerate() {
        if i == 1 && !there(k, 3, 0.35) { continue }
        let front = -3.4 - long;
        k.block(v(x, y, -1.4), d(wide + 0.3, high + 0.2, 1.6), no, 0.3 * u, Dab::Shell, h);
        if long > 0.0 {
            k.cone(v(x, y, -1.8), v(x, y, front), 1.50 * u, 1.50 * u, 10, Dab::Shell, Dab::Shell, h);
            k.collar(v(x, y, front + 1.5), Vec3::Z, 1.66 * u, 0.5 * u, Dab::Trim, h);
        } else {
            k.block(v(x, y, -2.6), d(wide, high, 1.9), no, 0.5 * u, Dab::Shell, h);
        }
        let (gx, gy) = (wide * 0.5 - 0.42, high * 0.5 - 0.38);
        k.hull(v(x, y, front), rx(90.0), &[[0.5, gx + 0.30, gy + 0.26, 0.0, 0.0], [-0.16, gx + 0.40, gy + 0.34, 0.0, 0.0], [-0.34, gx + 0.20, gy + 0.16, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), if i == 0 { 0.56 } else { 0.40 }, Dab::Black, &|_| h);
        // (their right is the left of the picture)
        let (u0, u1) = if i == 0 { (0.0, 0.5) } else { (0.5, 1.0) };
        let n = 5;
        let at = |a: f32, b: f32| { let (p, q) = (a * 2.0 - 1.0, b * 2.0 - 1.0); v(x - p * gx, y - q * gy, front - 0.37 - 0.36 * (1.0 - p * p) * (1.0 - q * q)) };
        for a in 0..n {
            for b in 0..n {
                let (a0, a1, b0, b1) = (a as f32 / n as f32, (a + 1) as f32 / n as f32, b as f32 / n as f32, (b + 1) as f32 / n as f32);
                k.screen([at(a0, b0), at(a1, b0), at(a1, b1), at(a0, b1)], [u0 + (u1 - u0) * a0, u0 + (u1 - u0) * a1], [b0 * 0.62, b1 * 0.62]);
            }
        }
        // a flap over the broad one, that it was given against the light and has learnt to use
        if i == 1 { k.block(v(x, y + high * 0.5 + 0.12, front - 0.35), d(wide * 0.98, 0.26, 1.6), rx(-10.0), 0.08 * u, Dab::Second, h); }
    }
    // the strip
    k.block(v(0.0, 1.05, -1.75), d(7.6, 1.55, 0.8), no, 0.2 * u, Dab::Black, h);
    let p = |x: f32, y: f32| v(x, 1.05 + y, -2.18);
    k.screen([p(3.5, 0.60), p(-3.5, 0.60), p(-3.5, -0.60), p(3.5, -0.60)], [0.0, 1.0], [0.66, 1.0]);
    // what it hears with
    for side in [-1.0f32, 1.0] {
        k.hub(v(side * 5.05, 3.4, 0.5), Vec3::X, 0.85 * u, 0.5 * u, 8, Dab::JointDark, Dab::Joint, h);
        k.rod(v(side * 5.2, 3.4, 0.5), v(side * 6.0, 4.4, 1.2), 0.12 * u, Dab::Joint, h);
        k.ball(v(side * 6.0, 4.5, 1.2), Vec3::splat(0.30 * u), Dab::Rubber, h);
    }
}

fn path_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let red = Rgb::hex(RED);
    let old = shell::age(q.l);
    // foil, that has been crumpled once and will never lie flat again
    let foil = |x: i32, y: i32| {
        let (a, b) = ((x + y).div_euclid(3), (x - y).div_euclid(4));
        let n = hash01(q.seed ^ 0xF01, &[a as i64, b as i64]);
        Ink::new(t.second, Stuff::Metal).lit((n - 0.45) * 3.0 + if (x + y).rem_euclid(3) == 0 { 0.5 } else { 0.0 })
    };
    match seat {
        Seat::Head => {
            plot(c, q, EYES, 0.3, &|o| {
                let i = if o.face == 2 || o.y > 7.4 { foil(o.gx, o.py) } else { Ink::new(t.shell, Stuff::Enamel).seam((o.y - 0.9).abs() + 0.5) };
                if o.face % 2 == 1 && o.within(0.0, 4.0, 4.0, 1.0) > 0.0 { return Some(Ink::new(t.trim, Stuff::Enamel)) }
                Some(dusty(q, i, red, o.gx, o.py, 0.10 + 0.05 * old))
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, FOIL, 0.4, &|o| {
                // it has kept count, with the point of its own drill, along the side nobody looks at
                let (x, y) = (o.px - 3, o.py - 4);
                if o.face == 1 && (0..20).contains(&x) && (0..8).contains(&y) && y % 4 < 3 && x / 7 + y / 4 * 3 < 5 {
                    let (gx, gy) = (x % 7, y % 4);
                    if gx < 5 && (gx % 2 == 0 && gx < 7 || gy == 2 - gx / 2) { return Some(Ink::new(Rgb::hex(0x4A2E14), Stuff::Metal)) }
                }
                Some(dusty(q, foil(o.gx, o.py), red, o.gx, o.py, 0.14 + 0.05 * o.y + 0.05 * old))
            });
            // cells, with silver between them, and a gold line down each; the dust lies where the wind left it
            let cell = |x: i32, y: i32, w: i32, h: i32, k: f32| {
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                let i = if edge { Ink::new(t.joint, Stuff::Metal) } else if (x - 1) % 6 == 5 || (y - 1) % 6 == 5 { Ink::new(Rgb::hex(0x8E98AC), Stuff::Metal) } else {
                    let n = hash01(q.seed, &[(x as i64 - 1) / 6, (y as i64 - 1) / 6, w as i64]);
                    Ink::new(Rgb::hex(if (x - 1) % 6 == 2 { 0x4A6296 } else { 0x23346A }), Stuff::Glass).lit((n - 0.5) * 1.6)
                };
                dusty(q, i, red, x + w * 3, y, k + 0.30 * ((y as f32 / h as f32) - 0.35).max(0.0) + 0.05 * old)
            };
            scene(c, q, TABLE, 0.3, &|x, y| Some(cell(x, y, TABLE.2 * FINE, TABLE.3 * FINE, 0.16)));
            for r in WING { scene(c, q, r, 0.3, &|x, y| Some(cell(x, y, r.2 * FINE, r.3 * FINE, 0.12))) }
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xC8A070));
            paints(c, q, Seat::LegL, Stuff::Glass, Paint { shell: 0x23346A, second: 0xA85A38, trim: 0xD8D2C4, ..q.l.model().paint }, RED);
            // (the treads are the colour of where it has been)
            let (x, y) = bank(Seat::LegL);
            swatch(c, q, (x + 56, y), Ink::new(t.joint.scale(0.52).mix(red, 0.62), Stuff::Metal));
        }
        _ => stock_paint(c, q, seat),
    }
}

/// Two lenses with a leaf that comes down over each, and a line on a strip of glass: it goes along level when nothing is the
/// matter, as such lines do, and it is the only mouth it has.
fn path_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let glow = t.glow;
    let leaf = t.shell.mix(Rgb::hex(0x5A5A58), 0.35);
    all(|x, y, fx, fy| {
        if y >= 33 { c.set(x, y, Rgb::hex(0x10141A)); return }
        let i = (x >= 26) as usize;
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (hx, hy) = (13.0 + 26.0 * i as f32, 16.0);
        let (cx, cy) = (hx + d.gaze[0] * 3.4, hy - d.gaze[1] * 3.2);
        let r = visage::oval(fx - hx, fy - hy, 13.0, 16.0, 2.3);
        let lid = d.lid[i];
        let inn = -(fx - hx) * out / 13.0; // -1 the outer edge .. 1 the inner
        let top = 0.5 + 21.0 * (1.0 - lid.min(1.0)) * 1.35 + d.slant * (inn + 0.3 * d.slant.max(0.0)) * 7.0 - d.brow * 1.5;
        let low = 32.5 - d.squint * 9.0 - if d.merry { 15.0 - 0.09 * (fx - hx).powi(2) } else { d.smile.max(0.0) * 4.0 };
        let top = if d.merry { 2.0 } else { top };
        if m.on && (fy < top || fy > low) || !m.on && fy < 18.0 {
            let e = if fy > low { fy - low } else if m.on { top - fy } else { 18.0 - fy };
            c.set(x, y, if e < 1.2 { Rgb::hex(0x24262A) } else if e < 2.4 { leaf.scale(1.18) } else if (e as i32) % 5 == 4 { leaf.scale(0.84) } else { leaf });
            return;
        }
        // rings of brass and black, one inside the other, and coated glass at the bottom of them
        let mut col = if r > 1.0 { Rgb::hex(0x1A1C20) } else if r > 0.90 { t.second.scale(0.72) } else if r > 0.84 { Rgb::hex(0x16181C) } else { Rgb::hex(0x141A30).lerp(Rgb::hex(0x3A2A58), ((fy - 6.0) / 24.0).clamp(0.0, 1.0)) };
        let e = visage::oval(fx - cx, fy - cy, 7.6, 9.4, 2.1);
        let hole = 0.24 + 0.42 * d.pupil;
        if r <= 0.84 && e < 1.0 && m.on {
            let blade = ((fy - cy).atan2(fx - cx) * 6.0 / TAU + e * 0.8).rem_euclid(1.0);
            col = if e < hole { Rgb::hex(0x05070C) } else if e < hole + 0.13 { Rgb::WHITE.mix(glow, 0.3) } else if e > 0.90 { glow.scale(0.55) } else { glow.scale(if blade < 0.16 { 0.58 } else { 0.90 }) }.scale(0.25 + 0.75 * d.power);
            if e >= hole { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
        } else {
            c.set(x, y, col);
        }
        if r < 0.84 && ((fx - hx + 5.0).hypot((fy - hy + 7.0) * 0.8) < 2.1 || (fx - hx - 5.2).hypot((fy - hy - 7.4) * 0.8) < 1.2) { c.over(x, y, Rgb::hex(0xF2FAFF), 0.90) }
    });
    // the line
    let line = Rgb::hex(0xFF9A4A);
    for x in 0..FACE { if x % 6 == 0 { for y in (34..FACE).step_by(3) { c.over(x, y, Rgb::hex(0x3A4654), 0.6) } } }
    if m.on && m.charge < 0.10 {
        // what it said when it was last out there, and says again whenever it is
        visage::say(&mut c, "DARK", 27, 40, line.scale(0.55 + 4.0 * m.charge));
    } else if d.power > 0.0 {
        let mut was = None;
        for x in 2..FACE - 2 {
            let v = (x as f32 - 25.5) / 24.0;
            let env = (1.0 - v * v).max(0.0);
            let beat = if (x + 40) % 24 == 0 { -3.0 } else if (x + 40) % 24 == 1 { 2.0 } else { 0.0 };
            let y = 42.5 + d.smile * 8.0 * (0.42 - v * v) + if d.open > 0.08 { (x as f32 * 1.15).sin() * 7.0 * d.open * env } else if d.teeth { if x % 4 < 2 { 4.0 } else { -4.0 } } else { beat };
            let y = y.round().clamp(34.0, 50.0) as i32;
            let (a, b) = was.map_or((y, y), |w: i32| (w.min(y), w.max(y)));
            for yy in a..=b { lit(&mut c, x, yy, line.scale(0.35 + 0.65 * d.power)); c.over(x, yy + 1, line, 0.35); }
            was = Some(y);
        }
    }
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 6 } else { 45 };
            for y in 20..(21.0 + 11.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0xA8DCE8), 0.85); c.over(x + 1, y, Rgb::hex(0xE4FAFF), 0.65) }
            let y = 20 + ((st.clock * 0.5 + i as f32 * 0.45).fract() * 9.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, y + dy, Rgb::hex(0xE4FAFF)); }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.0 {
        visage::within(&mut c, m, &|x, y| 7.0 + 6.0 * (m.age() - 3.0) - (x - if m.seed % 2 == 0 { 48.0 } else { 3.0 }).hypot(y - 24.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5);
    }
    c
}

// ---------------------------------------------------------------- 4 Topiary
// A scarecrow's crossbeam on a mower. The handle is still on it that somebody used to push; the tank is full of rain; and
// what it thinks with is a flowerpot with a cage on, up which the ivy has gone.
const TOPI: f32 = 44.0;
static TOPI_CAST: Mould = { const G: f32 = 53.0 / TOPI; Mould {
    torso: &[[0.0, 2.6 * G, 2.0 * G, 2.0 * G], [2.0, 3.8 * G, 3.8 * G, 3.8 * G], [14.0, 4.2 * G, 4.2 * G, 4.2 * G], [20.0, 2.4 * G, 2.4 * G, 2.4 * G]],
    arm: &[[0.0, 1.0 * G, 1.0 * G], [9.5, 0.9 * G, 0.9 * G], [20.0, 0.8 * G, 0.8 * G]], leg: &[[0.0, 0.6 * G, 6.2 * G, 6.2 * G, 6.0 * G], [26.0, 0.6 * G, 6.2 * G, 6.2 * G, 6.0 * G]],
    head: [9.6 * G, 12.0 * G, 9.6 * G], shoulder: 27.0 * G, hip: 8.6 * G, crotch: 12.0 * G, knee: 6.2 * G, ankle: 10.0 * G,
    joint: 1.8 * G, elbow: 10.0 * G, wrist: 17.4 * G, hand: 7.6 * G, reach: 8.8 * G, foot: [9.3 * G, 1.2 * G], neck: 1.0 * G,
} };
const TANK: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 14 };
const POT: Skin = Skin { x: 0, y: 46, front: 8, side: 8, rows: 5 };

fn topi(k: &mut Kit) {
    match k.seat { Seat::Head => topi_head(k), Seat::Torso => topi_body(k), Seat::ArmL | Seat::ArmR => topi_arm(k), _ => stock(k) }
}
fn topi_body(k: &mut Kit) {
    let u = unit(k, TOPI);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, level, no) = (W::one(B::Pelvis), W::one(B::ThighR), Quat::IDENTITY);
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    // ---- the mower: two iron wheels, and a reel between them that goes round faster than they do
    for side in [-1.0f32, 1.0] {
        let w = W::one(B::leg(side)[1]);
        spoked(k, v(side * 6.0, 6.2, 0.0), side, 6.2 * u, 1.15 * u, 7, 0.16, [Dab::Shell, Dab::Shell, Dab::Trim], w);
        for i in 0..16 {
            let q = Quat::from_rotation_x((i as f32 + 0.5) / 16.0 * TAU);
            k.plate(v(side * 6.0, 6.2, 0.0) + q * v(0.0, 6.18, 0.0), v(1.1, 0.22, 0.5), q, Dab::ShellDark, w);
        }
        // the cheeks of it, cast in one with a name on them that has been painted over
        k.hull(v(side * 4.95, 4.6, -1.2), rz(90.0), &[[0.24, 2.6, 4.2, 0.0, 0.0], [-0.24, 2.6, 4.2, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.62, Dab::Shell, &|_| level);
        k.bolt(v(side * 5.25, 5.8, -1.2), Vec3::X * side, 0.36 * u, Dab::Trim, level);
    }
    k.rod(v(-6.0, 6.2, 0.0), v(6.0, 6.2, 0.0), 0.52 * u, Dab::JointDark, level);
    let (reel, turn) = (v(0.0, 3.0, -3.9), W::one(B::ToeR));
    for b in 0..5 {
        let at = |i: usize, r: f32| { let t = i as f32 / 7.0; let a = (b as f32 / 5.0 + t * 0.34) * TAU; reel + v((t - 0.5) * 9.2, a.cos() * r, a.sin() * r) };
        for i in 0..7 {
            let uv = k.dab(Dab::Joint) + Vec2::new(0.5, (i % 3) as f32 * 2.0);
            let c = [Vec2::ZERO, Vec2::new(0.0, 1.8), Vec2::new(5.8, 1.8), Vec2::new(5.8, 0.0)].map(|q| uv + q);
            let p = [at(i, 1.85), at(i + 1, 1.85), at(i + 1, 2.72), at(i, 2.72)];
            let out = (p[2] - p[0]).cross(p[3] - p[1]);
            k.flat(p, c, out, turn, WHITE);
        }
    }
    for x in [-4.5f32, -1.5, 1.5, 4.5] {
        k.hub(reel + v(x, 0.0, 0.0), Vec3::X, 0.62 * u, 0.42 * u, 8, Dab::ShellDark, Dab::ShellDark, turn);
        for i in 0..5 { let q = Quat::from_rotation_x((i as f32 / 5.0 + ((x / 9.2 + 0.5) * 0.34)) * TAU); k.plate(reel + v(x, 0.0, 0.0) + q * v(0.0, 1.2, 0.0), v(0.3, 1.7, 0.4), q, Dab::ShellDark, turn); }
    }
    k.rod(reel - v(4.9, 0.0, 0.0), reel + v(4.9, 0.0, 0.0), 0.28 * u, Dab::Joint, turn);
    k.plate(v(0.0, 0.62, -2.4), v(9.6, 0.24, 1.6), rx(10.0), Dab::Joint, level);
    // behind it a roller that lays the grass in stripes, and a basket for what comes off
    k.hub(v(0.0, 1.3, 5.6), Vec3::X, 1.25 * u, 8.8 * u, 10, Dab::Own, Dab::JointDark, level);
    for side in [-1.0f32, 1.0] { k.plate(v(side * 4.7, 2.7, 3.4), v(0.4, 0.7, 6.0), rx(-28.0), Dab::ShellDark, level); }
    if there(k, 9, 0.8) {
        k.hull(v(0.0, 4.6, 3.1), no, &[[1.9, 4.3, 2.2, 0.0, 0.0], [1.5, 4.5, 2.4, 0.0, 0.0], [-1.5, 3.9, 1.7, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.24, Dab::SecondDark, &|_| on);
        dipped(k, Seat::LegL, |k| for i in 0..12 { let t = i as f32; leaf(k, v((t * 2.7) % 7.4 - 3.7, 6.5, 1.4 + (t * 1.9) % 3.4), Vec3::new((t * 2.0).sin(), 0.5, (t * 3.1).cos()), Vec3::Y, 1.25 * u, if i % 3 == 0 { Dab::ShellLight } else { Dab::Shell }, on) });
    }
    // ---- the handle, for whoever it was: two rods, and a bar of ash that is worn thin in two places
    for side in [-1.0f32, 1.0] {
        k.cone(v(side * 3.4, 20.6, 13.0), v(side * 4.6, 6.8, 1.0), 0.30 * u, 0.36 * u, 6, Dab::Shell, Dab::Shell, on);
        k.cone(v(side * 5.6, 21.0, 13.4), v(side * 4.0, 21.0, 13.4), 0.52 * u, 0.40 * u, 8, Dab::Own, Dab::Own, on);
        k.cone(v(side * 4.0, 21.0, 13.4), v(side * 1.6, 21.0, 13.4), 0.40 * u, 0.56 * u, 8, Dab::Own, Dab::Own, on);
    }
    k.rod(v(-1.6, 21.0, 13.4), v(1.6, 21.0, 13.4), 0.56 * u, Dab::Own, on);
    k.rod(v(-3.7, 16.2, 9.2), v(3.7, 16.2, 9.2), 0.26 * u, Dab::Shell, on);
    // ---- the stem, with a scroll on either side of it
    k.cone(v(0.0, 13.2, 0.3), v(0.0, 5.6, 0.0), 0.82 * u, 1.05 * u, 8, Dab::Shell, Dab::Shell, on);
    for side in [-1.0f32, 1.0] {
        let p: Vec<Vec3> = (0..=13).map(|i| { let t = i as f32 / 13.0; let a = t * 1.45 * TAU; let q = 0.5 + 1.75 * (1.0 - t); v(side * (2.75 - a.cos() * q), 10.0 + a.sin() * q, 0.1) }).collect();
        wire(k, &p, 0.30 * u, false, Dab::Shell, &|_| on);
    }
    // ---- the tank: zinc, hooped, with a glass on the front that says how much rain there has been
    let dented = shell::open(&k.l);
    if dented {
        guts(k, v(0.0, 18.4, 0.3), v(4.6, 8.4, 4.6), on);
    }
    spun(k, v(0.0, 0.0, 0.3), no, TANK, &r(&[(25.6, 1.4), (25.0, 3.4), (24.2, 3.9), (14.2, 4.25), (13.3, 3.7), (13.0, 1.4)]), 14, on);
    for y in [23.6f32, 18.8, 14.8] { k.hub(v(0.0, y, 0.3), Vec3::Y, (4.02 + (24.2 - y) * 0.032) * u, 0.42 * u, 14, Dab::JointDark, Dab::JointDark, on); }
    dipped(k, Seat::LegL, |k| {
        k.hub(v(0.0, 18.9, -4.15), Vec3::Y, 0.34 * u, 6.0 * u, 6, Dab::Glass, Dab::Glass, on);
        k.hub(v(0.0, 17.8, -4.17), Vec3::Y, 0.36 * u, 3.6 * u, 6, Dab::Second, Dab::Second, on);
    });
    for y in [22.0f32, 15.8] { k.block(v(0.0, y, -4.1), v(1.1, 0.7, 1.0), no, 0.14 * u, Dab::Trim, on); }
    // the spout, that comes up from the foot of it and ends in a rose
    k.hose(&[v(2.2, 15.0, -2.8), v(3.0, 15.6, -5.2), v(3.2, 18.6, -7.6), v(3.3, 21.2, -9.4)], 0.46 * u, Dab::Second, &|_| on);
    k.cone(v(3.34, 22.3, -10.5), v(3.3, 21.0, -9.2), 1.25 * u, 0.5 * u, 10, Dab::Trim, Dab::Trim, on);
    k.wedge(v(2.8, 19.2, -5.6), v(0.3, 0.34, 4.6), rx(28.0), Vec2::ONE, Dab::Trim, on);
    // ---- the beam its arms hang from, tied on with wire
    k.block(v(0.0, 26.0, 0.0), v(16.4, 1.7, 1.9), rz(1.2), 0.3 * u, Dab::Own, W::one(B::Chest));
    for x in [-1.6f32, 1.6] { k.hub(v(x, 26.0, 0.0), Vec3::X, 1.32 * u, 0.5 * u, 8, Dab::Joint, Dab::Joint, W::one(B::Chest)); }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.hub(v(side * 7.5, 26.0 + side * 0.15, 0.0), Vec3::X, 1.24 * u, 0.9 * u, 8, Dab::JointDark, Dab::JointDark, W::one(B::Chest));
        if k.bare[1 + i] { let a = k.s.arm_at(side); k.socket(Vec3::new(side * (a.x - 0.4 * u), a.joint, 0.0), Vec3::new(side, -0.4, 0.0), 0.9 * u, W::one(B::Chest)); }
    }
    // ---- its own plant, that it is bringing on: a geranium in a pot, on a shelf behind, out of the wind
    if there(k, 12, 0.7) {
        k.block(v(0.0, 15.2, 6.2), v(3.6, 0.4, 3.6), no, 0.1 * u, Dab::Own, on);
        dipped(k, Seat::LegL, |k| {
            k.lathe(v(0.0, 15.4, 6.3), no, &r(&[(2.5, 1.0), (2.4, 1.4), (1.9, 1.42), (1.85, 1.18), (0.0, 0.85)]), 8, Dab::Trim, on);
            for i in 0..9 { let a = i as f32 * 2.4; let q = Vec3::new(a.sin(), 0.7 + 0.12 * i as f32, a.cos()); leaf(k, v(0.0, 17.7, 6.3) + q * 0.5 * u, q, Vec3::Y, 1.5 * u, if i % 2 == 0 { Dab::Shell } else { Dab::ShellLight }, on); }
            wire(k, &[v(0.0, 17.6, 6.3), v(0.3, 19.6, 6.5), v(0.2, 21.2, 6.6)], 0.10 * u, false, Dab::ShellDark, &|_| on);
            for i in 0..6 { let a = i as f32 * 1.05; k.block(v(0.2 + a.sin() * 0.55, 21.3 + (i % 2) as f32 * 0.4, 6.6 + a.cos() * 0.55), v(0.62, 0.55, 0.62), ry(i as f32 * 25.0), 0.1 * u, Dab::Wire, on); }
        });
    }
    // ---- the neck: a wooden stake
    let w = nape(B::Chest, 26.6 * u, k.s.chin);
    let top = Vec3::new(0.0, k.s.chin - 0.1 * u, 0.4 * u);
    k.cone2(top, v(0.0, 26.6, 0.2), 0.86 * u, 1.05 * u, 8, Dab::Own, Dab::Own, w(top.y), w(26.6 * u));
    k.collar(v(0.0, 27.2, 0.2), Vec3::Y, 1.25 * u, 0.5 * u, Dab::JointDark, w(27.2 * u));
    scruff(k, 1.0 * u);
}

/// On their right a pair of hedge shears, on their left a claw, and either of them hangs from two straps and a spring.
fn topi_arm(k: &mut Kit) {
    let a = k.arm();
    let u = unit(k, TOPI);
    let [_, up, fo, ha, fi, _] = a.upper;
    let side = k.side();
    let no = Quat::IDENTITY;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.knuckle(a.shoulder, Vec3::X, 1.05 * u, 2.4 * u, W::one(up));
    let long = a.shoulder.y - a.elbow.y;
    for x in [-0.62f32, 0.62] {
        if x < 0.0 || there(k, 3, 0.6) { k.block((a.shoulder + a.elbow) * 0.5 + d(x, 0.0, 0.0), Vec3::new(0.34 * u, long - 0.4 * u, 1.15 * u), no, 0.10 * u, Dab::Shell, W::one(up)); }
    }
    k.coil(a.shoulder - Vec3::Y * long * 0.20, a.shoulder - Vec3::Y * long * 0.72, 0.40 * u, 7.0, 0.14 * u, Dab::Joint, W::one(up));
    k.rod(a.shoulder - Vec3::Y * long * 0.70, a.elbow, 0.20 * u, Dab::Joint, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 0.92 * u, 2.2 * u, W::one(fo));
    // the lower half is a tool's handle, of ash, turned, with a ferrule at either end
    let fore = a.elbow.y - a.wrist.y;
    let at = |t: f32| a.elbow - Vec3::Y * fore * t;
    k.lathe(at(1.0), no, &[(fore * 0.86, 0.52 * u), (fore * 0.70, 0.80 * u), (fore * 0.45, 0.66 * u), (fore * 0.22, 0.86 * u), (fore * 0.10, 0.70 * u)], 8, Dab::Own, W::one(fo));
    k.collar(at(0.12), Vec3::Y, 0.66 * u, 0.7 * u, Dab::Trim, W::one(fo));
    k.collar(at(0.92), Vec3::Y, 0.80 * u, 0.9 * u, Dab::Trim, W::one(fo));
    k.ball(a.wrist, Vec3::splat(0.62 * u), Dab::JointDark, W::one(ha));
    let hinge = a.wrist - Vec3::Y * a.hand * 0.5; // where a hand's fingers begin, and so what a fist will shut
    if k.made() > 0.0 {
        // the blades are longer than a hand, and lie the way a hand shuts: one of them is the hand, the other the fingers
        for (w, lean, s) in [(W::one(ha), -9.0f32, 1.0f32), (W::one(fi), 15.0, -1.0)] {
            let q = rz(side * lean);
            let z = s * 0.16;
            k.rod(hinge + q * d(side * s * -0.5, 0.0, z), a.wrist + d(side * s * 0.35, -0.3, z), 0.30 * u, Dab::Shell, w);
            set(k, hinge + d(0.0, 0.0, z), q, |k| {
                k.hull(d(0.0, -3.4, 0.0), no, &[[4.0, 0.42, 0.11, side * s * 0.2, 0.0], [2.8, 0.78, 0.13, side * s * 0.25, 0.0], [-0.8, 0.62, 0.11, side * s * 0.05, 0.0], [-3.8, 0.10, 0.05, side * s * -0.35, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.3, Dab::Joint, &|_| w);
            });
        }
        k.bolt(hinge + d(0.0, 0.0, -0.36), Vec3::NEG_Z, 0.46 * u, Dab::Trim, W::one(ha));
        k.bolt(hinge + d(0.0, 0.0, 0.36), Vec3::Z, 0.46 * u, Dab::Trim, W::one(ha));
    } else {
        k.cone(a.wrist - d(0.0, 0.2, 0.0), hinge, 0.42 * u, 0.62 * u, 8, Dab::Joint, Dab::Joint, W::one(ha));
        k.block(hinge, d(0.9, 0.7, 2.9), no, 0.16 * u, Dab::Joint, W::one(ha));
        for z in [-1.15f32, 0.0, 1.15] {
            k.hose(&[hinge + d(0.0, -0.2, z * 0.9), hinge + d(side * 0.35, -2.2, z * 1.2), hinge + d(side * 0.05, -4.0, z * 1.3), hinge + d(-side * 1.5, -4.9, z * 1.35)], 0.20 * u, Dab::Joint, &|_| W::one(fi));
        }
        // string, for tying things up kindly
        k.hub(at(0.52), Vec3::Y, 1.12 * u, 1.5 * u, 8, Dab::Second, Dab::SecondDark, W::one(fo));
        wire(k, &[at(0.5) + d(side * 1.1, 0.0, 0.0), at(0.7) + d(side * 1.35, 0.0, 0.3), at(1.0) + d(side * 1.0, -1.2, 0.2)], 0.09 * u, false, Dab::Second, &|_| W::one(fo));
    }
}

/// A flowerpot with a cage on it, and what lives in the cage.
fn topi_head(k: &mut Kit) {
    let u = unit(k, 12.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 1.15 * u, 0.8 * u, Dab::JointDark);
    spun(k, o, no, POT, &r(&[(2.9, 3.25), (2.7, 3.5), (1.8, 3.5), (1.75, 3.05), (0.3, 2.35), (0.15, 1.2)]), 12, h);
    k.hub(v(0.0, 2.75, 0.0), Vec3::Y, 3.15 * u, 0.2 * u, 12, Dab::Black, Dab::Black, h);
    if shell::open(&k.l) {
        // (what is in a pot when the pot has gone)
        k.lathe(o, no, &r(&[(2.7, 2.7), (1.4, 2.5), (0.2, 1.5)]), 9, Dab::Rust, h);
        for i in 0..7 { let g = i as f32 * 2.4; k.hose(&[v(g.sin() * 2.5, 2.2, g.cos() * 2.5), v(g.sin() * 2.7, 1.2, g.cos() * 2.4), v((g + 0.7).sin() * 1.6, 0.1, (g + 0.7).cos() * 1.6)], 0.12 * u, Dab::Own, &|_| h); }
    }
    // ---- the cage: eight ribs, three hoops, and a knob on the top to lift it by
    let egg = |t: f32, g: f32, k_: f32| { let (s, c) = ((t * 0.5 * TAU).sin(), (t * 0.5 * TAU).cos()); v(g.sin() * 4.55 * k_ * s.max(0.0).powf(0.8), 7.0 + c * 4.55 * k_, -g.cos() * 4.55 * k_ * s.max(0.0).powf(0.8)) };
    for i in 0..8 {
        let g = i as f32 / 8.0 * TAU;
        if i > 1 && i != 7 && !there(k, 20 + i as i64, 0.5) { continue }
        wire(k, &(0..=9).map(|j| egg(0.02 + 0.84 * j as f32 / 9.0, g, 1.0)).collect::<Vec<_>>(), 0.13 * u, false, Dab::JointDark, &|_| h);
    }
    for t in [0.24f32, 0.585, 0.79] {
        wire(k, &(0..16).map(|j| egg(t, j as f32 / 16.0 * TAU, 1.012)).collect::<Vec<_>>(), 0.13 * u, true, Dab::JointDark, &|_| h);
    }
    k.lathe(v(0.0, 11.4, 0.0), no, &r(&[(0.75, 0.12), (0.5, 0.42), (0.2, 0.42), (0.0, 0.8), (-0.2, 0.8)]), 8, Dab::Trim, h);
    // ---- inside it, as dark as the inside of a hedge; and in front of that, looking out, whoever it is
    let old = shell::age(&k.l);
    k.dome(v(0.0, 6.9, 0.5), Vec3::new(3.3, 3.8, 3.1) * u, no, -0.98, 0.98, 4, 8, Dab::Black, h);
    k.bulge(v(0.0, 6.55, -2.55), Vec2::new(7.3, 7.3) * u, 1.0 * u, 6);
    // ---- the ivy: up the ribs and through them, thickest at the back, and hanging down where nobody has cut it
    let keep = 1.0 - ((old - 1.6) * 0.30).clamp(0.0, 0.84);
    let green = [Dab::Shell, Dab::ShellDark, Dab::Shell, Dab::ShellLight, Dab::ShellDark];
    let n = 92;
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let (y, g) = (1.0 - 2.0 * f * 0.92, i as f32 * 2.39996);
        let s = (1.0 - y * y).max(0.0).sqrt();
        let q = Vec3::new(g.sin() * s, y, -g.cos() * s);
        // (it leaves itself a window)
        if q.z < -0.30 && (q.x * 1.02).hypot((q.y + 0.10) * 1.06) < 0.80 || hash01(k.l.seed as u64, &[i as i64, 7]) > keep { continue }
        let j = |m: i64| hash01(k.l.seed as u64 ^ 0x1EAF, &[i as i64, m]) - 0.5;
        let c = v(0.0, 7.0, 0.0) + q * (4.45 + 0.7 * j(1)) * u;
        let tip = Vec3::new(q.x * 0.55 + j(2) * 1.1, -0.85, q.z * 0.55 + j(3) * 1.1);
        leaf(k, c + Vec3::Y * 0.5 * u, tip, q + Vec3::Y * 0.35, (1.75 + 0.8 * j(4)) * u, green[i % 5], h);
    }
    // trailers: one behind and one at either side, that swing as hair does
    let trail = |k: &mut Kit, p: &[Vec3], w: &dyn Fn(f32) -> W, m: usize, off: i64| {
        wire(k, p, 0.12 * u, false, Dab::Rust, w);
        for i in 0..m {
            if hash01(k.l.seed as u64, &[off, i as i64]) > keep { continue }
            let t = (i as f32 + 0.6) / m as f32;
            let x = t * (p.len() - 1) as f32;
            let j = (x as usize).min(p.len() - 2);
            let c = p[j].lerp(p[j + 1], x - j as f32);
            let g = i as f32 * 2.2 + off as f32;
            let out = Vec3::new(g.sin(), 0.25, g.cos());
            leaf(k, c, Vec3::new(g.sin() * 0.8, -0.7, g.cos() * 0.8), out, (1.75 - 0.65 * t) * u, green[(i + off as usize) % 5], w(t));
        }
    };
    let rest = |b: B| k.rest.at(b);
    let (t1, t4) = (rest(B::Tail1), rest(B::Tail4));
    trail(k, &[v(0.4, 4.4, 4.1), Vec3::new(0.3 * u, t1.y, t1.z), Vec3::new(-0.4 * u, (t1.y + t4.y) * 0.5, t4.z + 0.3 * u), Vec3::new(0.2 * u, t4.y, t4.z)], &|t| { let x = t * 3.0; let b = [B::Head, B::Tail1, B::Tail2, B::Tail3]; let i = (x as usize).min(2); W::mix(b[i], b[i + 1], x - i as f32) }, 9, 1);
    for side in [-1.0f32, 1.0] {
        let [a, b] = if side > 0.0 { [B::LockR1, B::LockR2] } else { [B::LockL1, B::LockL2] };
        let low = if side > 0.0 { -3.4 } else { -0.8 };
        trail(k, &[v(side * 4.2, 6.2, 0.6), v(side * 4.7, 3.4, 0.4), v(side * 4.5, 0.6, 0.7), v(side * 4.9, low, 0.5)], &|t| if t < 0.4 { W::mix(B::Head, a, t / 0.4) } else { W::mix(a, b, (t - 0.4) / 0.4) }, if side > 0.0 { 8 } else { 6 }, 3 + side as i64);
    }
}

fn topi_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let old = shell::age(q.l);
    let n = |x: i32, y: i32, k: i64| hash01(q.seed ^ 0x70B1, &[x as i64, y as i64, k]);
    let clay = Rgb::hex(0xA85C3C);
    match seat {
        Seat::Head => {
            plot(c, q, POT, 0.5, &|o| {
                // clay, with a white bloom on it, and moss on the side that is always wet
                let i = Ink::new(clay, Stuff::Plastic).seam((o.y - 1.9).abs() + 0.4);
                Some(if n(o.gx / 2, o.py / 2, 1) < 0.10 { Ink { c: clay.mix(Rgb::hex(0xD8CFC0), 0.45), ..i } } else if o.gx > 20 && o.gx < 42 && n(o.gx / 2, o.py, 2) < 0.28 { Ink { c: Rgb::hex(0x5E7238), s: Stuff::Cloth, ..i } } else { i })
            });
            q.dabs(c, seat, Stuff::Cloth, clay);
            // (the ivy turns as it is neglected: a leaf at a time, and then all of it)
            let (x, y) = bank(seat);
            for (i, (g, d)) in [(0x4E7A34u32, 0x8A8A34u32), (0x33562A, 0x7A5A28), (0x7AA04A, 0xA8883A)].into_iter().enumerate() {
                swatch(c, q, (x + 8 * i as i32, y), Ink::new(Rgb::hex(g).mix(Rgb::hex(d), ((old - 1.2) * 0.34).clamp(0.0, 0.92)), Stuff::Cloth));
            }
        }
        Seat::Torso => {
            plot(c, q, TANK, 0.35, &|o| {
                // zinc has a grain like frost on a window
                let (a, b) = (o.gx / 3 + (o.py / 4) % 2, o.py / 4);
                let i = Ink::new(t.second, Stuff::Metal).lit((n(a, b, 3) - 0.5) * 1.5 + if o.gx % 44 == 21 { -1.0 } else { 0.0 });
                let front = (o.gx + 44) % 88 - 44;
                if shell::written("RAIN", front + 7 - 17, o.py - 13) { return Some(Ink::new(t.shell.scale(0.8), Stuff::Enamel)) }
                // and where it has stood, green to a line
                Some(if o.y > 11.0 && n(o.gx / 2, o.py, 4) < 0.10 + 0.22 * (o.y - 11.0) { Ink::new(Rgb::hex(0x64783C), Stuff::Cloth) } else { i })
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x9A7448));
            q.own(c, seat, Rgb::hex(0x9A7448), Stuff::Timber);
            paints(c, q, Seat::LegL, Stuff::Cloth, Paint { shell: 0x5A8A38, second: 0x5E8E9A, trim: 0xB4643E, ..q.l.model().paint }, 0xB43A3A);
        }
        Seat::ArmL | Seat::ArmR => {
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x9A7448));
            q.own(c, seat, Rgb::hex(0xA47C4C), Stuff::Timber);
            // (string)
            let (x, y) = bank(seat);
            for (i, up) in [(3, 0.0f32), (4, -1.4)] { swatch(c, q, (x + 8 * i, y), Ink::new(Rgb::hex(0xB8A070), Stuff::Cloth).lit(up)); }
        }
        _ => stock_paint(c, q, seat),
    }
}

/// Two lamps a long way back in a hedge. The leaves are its lids and its brows; where they part it smiles; when it is glad
/// there are flowers on it, and when it is not they are brown at the edges.
fn topi_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let glow = m.tints().glow;
    let old = m.age();
    // how it is doing, 0 in full leaf .. 1 dead
    let sere = ((old - 1.4) * 0.26 + (0.5 - 2.6 * m.charge).max(0.0) + (-d.smile).max(0.0) * 0.30 + 0.25 * m.dread + if m.on { 0.0 } else { 0.35 }).clamp(0.0, 1.0);
    let rage = d.slant.max(0.0) * (0.4 + 0.6 * (-d.smile).max(0.0));
    let n = |x: i32, y: i32, k: i64| m.h(x as i64 * 64 + y as i64, 700 + k);
    let dark = Rgb::hex(0x0E140C);
    all(|x, y, fx, fy| {
        // (a hedge has no edge: a leaf sticks out here, and there one is missing)
        if visage::oval(fx - 26.0, fy - 26.0, 24.0, 24.0, 2.5) < 0.94 + 0.12 * (n(x / 4, y / 4, 5) - 0.3) { c.set(x, y, dark) } else { c.put(x, y, [16, 22, 12, 1]) }
    });
    // one leaf over another, from the ground up, each hanging as it will, with a rib down it and a shadow under it
    for row in (0..10).rev() {
        for col in 0..8 {
            let j = |k: i64| n(col, row, k) - 0.5;
            let (bx, by) = (col as f32 * 7.2 - 1.0 + 3.6 * (row % 2) as f32 + j(1) * 3.6, row as f32 * 5.6 - 3.0 + j(2) * 3.0);
            let (long, a) = (9.4 + 3.4 * j(3), 1.57 + j(4) * 1.5);
            if visage::oval(bx - 26.0, by + 3.0 - 26.0, 25.0, 25.0, 2.6) > 0.98 { continue }
            let (ca, sa) = (a.cos(), a.sin());
            let base = [Rgb::hex(0x47782F), Rgb::hex(0x34602A), Rgb::hex(0x5E9240), Rgb::hex(0x3C6A2C)][(n(col, row, 6) * 3.99) as usize];
            let base = base.mix([Rgb::hex(0xA88E34), Rgb::hex(0x80592A), Rgb::hex(0x614429)][(n(col, row, 7) * 2.99) as usize], if n(col, row, 8) < sere * 1.15 { 0.9 } else { 0.12 * sere }).mix(Rgb::hex(0x8E3222), rage * 0.66 * n(col, row, 9));
            for y in (by - 6.0) as i32..(by + 14.0) as i32 {
                for x in (bx - 11.0) as i32..(bx + 12.0) as i32 {
                    let shape = |px: f32, py: f32| {
                        let (dx, dy) = (px - bx, py - by);
                        let (u, v) = ((dx * ca + dy * sa) / long, (dy * ca - dx * sa) / long);
                        if !(0.0..1.0).contains(&u) { return (-1.0, v) }
                        // (broad where it hangs, with a lobe at either side, and then to a point)
                        let w = if u < 0.30 { 0.22 + 0.9 * u } else if u < 0.44 { 0.49 - 1.5 * (u - 0.30) } else { 0.36 * (1.0 - u) / 0.56 };
                        (w - v.abs(), v)
                    };
                    let (f, v) = shape(x as f32 + 0.5, y as f32 + 0.5);
                    if f > 0.0 {
                        let col = if v.abs() < 0.055 { base.scale(1.34) } else if f < 0.09 { base.scale(0.74) } else if v < 0.0 { base.scale(1.10) } else { base.scale(0.92) };
                        c.set(x, y, col);
                    } else if shape(x as f32 - 0.7, y as f32 - 0.9).0 > 0.0 && c.get(x, y)[3] > 1 {
                        c.over(x, y, dark, 0.62);
                    }
                }
            }
        }
    }
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 10.6;
        let (cx, cy) = (home + d.gaze[0] * 2.6, 21.5 - d.gaze[1] * 2.4);
        let lid = if m.on { d.lid[i] } else { 0.86 };
        for y in 6..38 {
            for x in (home - 11.0) as i32..(home + 11.0) as i32 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = visage::oval(fx - home, fy - 21.5, 9.6, 10.4, 2.1);
                if e > 1.0 { continue }
                let inn = -(fx - home) * out / 9.6;
                // (the leaves over it have a ragged edge, the same one always)
                let rag = [0.0f32, 1.6, 2.6, 1.4, 0.2, 1.0, 2.2, 0.8][(x.rem_euclid(8)) as usize];
                let top = 11.0 + 21.0 * (1.0 - lid.min(1.0)) - 2.5 * (lid - 1.0).max(0.0) * 4.0 + d.slant * inn * 6.4 - d.brow * 1.5 + rag * (0.4 + 0.6 * (1.0 - lid).clamp(0.0, 1.0));
                let low = 31.6 - d.squint * 7.5 - if d.merry { 9.5 - 0.10 * (fx - home).powi(2) } else { d.smile.max(0.0) * 2.4 } - rag * 0.5;
                if (if d.merry { fy < 12.0 } else { fy < top }) || fy > low || lid < 0.08 && !d.merry { continue }
                let p = visage::oval(fx - cx, fy - cy, 6.4, 7.6, 2.0);
                let hole = 0.22 + 0.40 * d.pupil;
                if p >= 1.0 { c.set(x, y, dark); continue }
                // (two bulbs of old glass, with nothing behind them)
                if !m.on { c.set(x, y, if (fx - cx + 2.4).hypot(fy - cy + 3.0) < 1.4 { Rgb::hex(0x8E978A) } else if p > 0.80 { Rgb::hex(0x4E564C) } else { Rgb::hex(0x343B32) }); continue }
                let col = if p < hole { Rgb::hex(0x121A0A) } else if p < hole + 0.16 { glow.mix(Rgb::WHITE, 0.55) } else if p > 0.82 { glow.scale(0.62) } else { glow };
                let col = col.scale(0.28 + 0.72 * d.power);
                if p < hole { c.set(x, y, col) } else { lit(&mut c, x, y, col) }
                if (fx - cx + 2.6).hypot(fy - cy + 3.2) < 1.3 { lit(&mut c, x, y, Rgb::hex(0xFBFFE8)) }
            }
        }
    }
    // where they part
    let half = 8.5 + 3.0 * d.wide + 1.5 * d.smile.abs();
    for x in (26.0 - half) as i32..(26.0 + half) as i32 {
        let v = (x as f32 + 0.5 - 26.0) / half;
        let y = 40.0 + d.smile * 8.0 * (0.42 - v * v) + [0.0f32, 0.6, -0.4][(x.rem_euclid(3)) as usize];
        let open = (1.0 - v * v).max(0.0).sqrt() * (1.0 + d.open * 4.6 + if d.teeth { 1.8 } else { 0.0 });
        for yy in (y - open).round() as i32..=(y + open * 0.8).round() as i32 { c.set(x, yy, dark) }
        for (e, k) in [((y - open).round() as i32 - 1, 0.55), ((y + open * 0.8).round() as i32 + 1, 0.80)] { c.over(x, e, Rgb::hex(0xA6D468).mix(Rgb::hex(0x9A7A3A), sere), k) }
        // thorns, that nobody sees until it is hurt
        if (d.teeth || rage > 0.5) && x % 4 == 1 { for dy in 0..2 { c.set(x, (y - open).round() as i32 + dy, Rgb::hex(0xD8CC9A)); c.set(x + 1, (y + open * 0.8).round() as i32 - dy, Rgb::hex(0xC8B884)) } }
    }
    // flowers
    let glad = if m.on { ((d.smile - 0.30) * 1.7).max(d.blush).clamp(0.0, 1.0) * (1.0 - sere) } else { 0.0 };
    for (i, (x, y)) in [(7i32, 34i32), (44, 36), (40, 7), (11, 9), (26, 6), (17, 46), (36, 47)].into_iter().enumerate() {
        if glad * 7.4 <= i as f32 { continue }
        for p in 0..5 { let a = (p as f32 / 5.0 + i as f32 * 0.13) * TAU; c.disc(x as f32 + 0.5 + a.sin() * 2.2, y as f32 + 0.5 - a.cos() * 2.2, 1.55, if p % 2 == 0 { Rgb::hex(0xF8F0F4) } else { Rgb::hex(0xF0D2E0) }) }
        c.disc(x as f32 + 0.5, y as f32 + 0.5, 1.2, Rgb::hex(0xF0C040));
    }
    // dew
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 13 } else { 38 };
            let q = ((st.clock * 0.5 + i as f32 * 0.45).fract() * 15.0) as i32;
            for y in 30..(31.0 + 13.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0xB4DCE4), 0.55) }
            for (dx, dy) in [(0, 0), (-1, 1), (0, 1), (1, 1), (-1, 2), (0, 2), (1, 2), (0, 3)] { lit(&mut c, x + dx, 30 + q + dy, if dx < 0 { Rgb::WHITE } else { Rgb::hex(0xC8EEF6) }) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ---------------------------------------------------------------- 5 Pane
// All legs, and a sink plunger at the end of every one. A pail on its back, a rope that is meant to be tied to something, and
// a globe of soapy water in front with two fishing floats in it.
const PANE: f32 = 33.0;
static PANE_CAST: Mould = { const G: f32 = 53.0 / PANE; Mould {
    torso: &[[0.0, 1.8 * G, 1.2 * G, 1.2 * G], [3.0, 2.7 * G, 1.7 * G, 1.6 * G], [10.0, 2.9 * G, 1.9 * G, 1.7 * G], [17.0, 2.6 * G, 1.7 * G, 1.6 * G], [20.0, 1.8 * G, 1.2 * G, 1.2 * G]],
    arm: &[[0.0, 0.8 * G, 0.8 * G], [20.0, 0.5 * G, 0.5 * G]], leg: &[[0.0, 0.8 * G, 0.8 * G, 0.8 * G, 3.3 * G], [26.0, 0.5 * G, 0.5 * G, 0.5 * G, 3.3 * G]],
    head: [7.6 * G, 8.0 * G, 7.6 * G], shoulder: 23.2 * G, hip: 13.6 * G, crotch: 12.6 * G, knee: 7.6 * G, ankle: 1.9 * G, joint: 1.3 * G, elbow: 7.2 * G, wrist: 12.9 * G, hand: 2.0 * G, reach: 3.6 * G, foot: [4.4 * G, 4.4 * G], neck: 0.7 * G,
} };
const SHELL5: Skin = Skin { x: 0, y: 0, front: 11, side: 7, rows: 12 };
const PAIL: Skin = Skin { x: 0, y: 12, front: 9, side: 9, rows: 6 };

fn pane(k: &mut Kit) {
    match k.seat { Seat::Head => pane_head(k), Seat::Torso => pane_body(k), Seat::ArmL | Seat::ArmR => pane_fore(k), _ => pane_hind(k) }
}
fn pane_body(k: &mut Kit) {
    let u = unit(k, PANE);
    let (y0, no) = (k.s.shoulder - 23.2 * u, Quat::IDENTITY);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let on = W::one(B::Spine);
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    if shell::open(&k.l) {
        guts(k, v(0.0, 17.9, -0.1), Vec3::new(3.8, 6.4, 2.0) * u, on);
    }
    // ---- a shell like a swimming float, with a white belly
    let lift = |c: [Cut; 6]| cuts(u, c).map(|mut c| { c[1] += y0; c });
    wall(k, SHELL5, &lift([[0.0, 23.4, 1.5, 1.0, 1.0, 0.4], [1.2, 22.6, 2.5, 1.7, 1.6, 0.7], [4.0, 20.4, 2.9, 2.0, 1.9, 0.8], [8.0, 15.6, 2.9, 2.0, 1.9, 0.8], [10.6, 13.2, 2.4, 1.6, 1.6, 0.7], [11.9, 12.4, 1.5, 1.0, 1.0, 0.4]]), [Some(Dab::ShellLight), Some(Dab::ShellDark)], on);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
        k.boss(v(side * 2.8, 21.9, 0.0), Vec3::X * side, 2.2 * u, 2.4 * u, 0.5 * u, 0.2 * u, Dab::Second, on);
        k.boss(v(side * 2.7, 13.9, 0.0), Vec3::X * side, 2.2 * u, 2.4 * u, 0.5 * u, 0.2 * u, Dab::Second, on);
        if k.bare[1 + i] { k.socket(Vec3::new(side * 3.0 * u, a.joint, 0.0), Vec3::X * side, 0.8 * u, on); }
        if k.bare[3 + i] { k.socket(Vec3::new(side * 2.9 * u, l.hip, 0.0), Vec3::X * side, 0.8 * u, on); }
    }
    // ---- the pail, standing on its back in a ring, with a cloth over the edge and the suds up over the brim
    set(k, v(0.0, 18.6, 1.8), rx(90.0), |k| {
        let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
        hoop(k, d(0.0, 1.1, 0.0), Vec3::Y, 2.95 * u, 0.4 * u, 0.5 * u, 14, Dab::Joint, on);
        for g in [45.0f32, 135.0, 225.0, 315.0] { let q = ry(g); k.rod(q * d(0.0, 1.0, -2.7), q * d(0.0, 0.0, -2.0), 0.18 * u, Dab::Joint, on); }
        spun(k, Vec3::ZERO, no, PAIL, &r(&[(4.3, 3.15), (4.0, 3.15), (0.2, 2.35), (0.0, 1.9)]), 14, on);
        hoop(k, d(0.0, 4.35, 0.0), Vec3::Y, 3.30 * u, 0.34 * u, 0.34 * u, 14, Dab::Shell, on);
        let whole = shell::age(&k.l) < 3.3;
        if whole { k.hub(d(0.0, 3.7, 0.0), Vec3::Y, 2.95 * u, 0.2 * u, 14, Dab::Glass, Dab::ShellLight, on); }
        if whole && there(k, 3, 0.9) {
            for i in 0..13 {
                let (g, f) = (i as f32 * 2.4, (i as f32 / 13.0).sqrt());
                let s = 0.62 + 0.34 * (i as f32 * 1.7).sin();
                k.dome(d(g.sin() * f * 2.3, 4.0 + 0.7 * (1.0 - f) + 0.25 * (i % 3) as f32, g.cos() * f * 2.3), Vec3::splat(s * u), ry(g * 30.0), -0.3, 1.0, 2, 6, Dab::Second, on);
            }
        }
        // the bail, that has dropped over to one side
        wire(k, &(0..=8).map(|i| { let g = i as f32 / 8.0 * TAU * 0.5; rx(62.0) * d(g.cos() * 3.3, g.sin() * 3.6, 0.0) + d(0.0, 4.0, 0.0) }).collect::<Vec<_>>(), 0.14 * u, false, Dab::Joint, &|_| on);
        if there(k, 4, 0.8) {
            k.wedge(d(3.05, 3.0, 0.6), d(0.28, 3.2, 2.6), rz(-7.0), Vec2::new(1.0, 1.15), Dab::Trim, on);
            k.wedge(d(2.4, 4.62, 0.6), d(1.7, 0.26, 2.5), rz(4.0), Vec2::ONE, Dab::Trim, on);
        }
    });
    // ---- the rope, coiled, and its hook. There is a ring in every roof for it
    if there(k, 5, 0.7) {
        for i in 0..4 {
            let c = v(-3.35 - 0.28 * i as f32, 17.4 + 0.1 * (i % 2) as f32, 0.2);
            wire(k, &(0..12).map(|j| { let g = j as f32 / 12.0 * TAU; c + Vec3::new(0.0, g.sin() * 1.75, g.cos() * (1.15 + 0.08 * i as f32)) * u }).collect::<Vec<_>>(), 0.19 * u, true, Dab::Own, &|_| on);
        }
        k.plate(v(-3.8, 17.4, 1.3), Vec3::new(1.5, 0.7, 0.5) * u, no, Dab::Rubber, on);
        links(k, &[v(-3.9, 16.0, -0.8), v(-4.0, 15.4, -1.5), v(-4.0, 14.6, -1.9)], 0.62 * u, Dab::Joint, on);
    }
    // ---- a bottle of blue, with a trigger to it
    k.lathe(v(3.5, 17.2, 0.6), no, &r(&[(2.0, 0.32), (1.4, 0.42), (1.0, 0.85), (-1.3, 0.9), (-1.5, 0.7)]), 8, Dab::ShellLight, on);
    k.block(v(3.5, 19.6, 0.4), Vec3::new(0.6, 0.7, 1.5) * u, no, 0.14 * u, Dab::Trim, on);
    k.wedge(v(3.5, 19.0, -0.1), Vec3::new(0.3, 1.0, 0.36) * u, rx(-20.0), Vec2::ONE, Dab::Rubber, on);
    // ---- a crooked neck of blue pipe
    let w = nape(B::Spine, 22.4 * u + y0, 24.4 * u + y0);
    let top = k.s.chin;
    let p = [v(0.0, 22.6, 0.0), v(0.0, 24.0, 0.1), Vec3::new(0.0, top - 0.2 * u, 0.3 * u)];
    let (a, b) = (p[0].y, p[2].y);
    k.hose(&p, 0.72 * u, Dab::Rubber, &|t| w(a + (b - a) * t));
    for t in [0.25f32, 0.55, 0.85] { k.collar(p[0].lerp(p[2], t), Vec3::Y, 0.92 * u, 0.26 * u, Dab::Joint, w(a + (b - a) * t)); }
    scruff(k, 0.8 * u);
}

/// A plunger, standing on the ground at `c`.
fn plunger(k: &mut Kit, c: Vec3, u: f32, w: W) {
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    k.lathe(c, Quat::IDENTITY, &r(&[(2.0, 0.42), (1.75, 0.95), (1.15, 1.15), (0.85, 1.75), (0.32, 2.15), (0.0, 2.20)]), 12, Dab::Rubber, w);
    k.hub(c + Vec3::Y * 1.95 * u, Vec3::Y, 0.55 * u, 0.4 * u, 8, Dab::Joint, Dab::Joint, w);
}
fn pane_fore(k: &mut Kit) {
    let a = k.arm();
    let (u, side, no) = (unit(k, PANE), k.side(), Quat::IDENTITY);
    let [_, up, fo, ha, fi, _] = a.upper;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.ball(a.shoulder, Vec3::splat(1.15 * u), Dab::Shell, W::one(up));
    k.cone(a.shoulder, a.elbow, 0.46 * u, 0.40 * u, 8, Dab::Second, Dab::Second, W::one(up));
    k.collar(a.shoulder.lerp(a.elbow, 0.34), Vec3::Y, 0.60 * u, 0.5 * u, Dab::Shell, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 0.66 * u, 1.6 * u, W::one(fo));
    k.cone(a.elbow, a.wrist, 0.40 * u, 0.34 * u, 8, Dab::Second, Dab::Second, W::one(fo));
    // the air is let in and out by this
    k.cable(&[a.shoulder + d(0.0, -0.8, 0.7), a.elbow + d(side * 0.3, 0.4, 1.3), a.elbow.lerp(a.wrist, 0.5) + d(0.0, 0.0, 0.7), a.wrist + d(0.0, 0.1, 0.5)], 0.13 * u, 1, &|t| if t < 0.45 { W::one(up) } else { W::one(fo) });
    k.ball(a.wrist, Vec3::splat(0.58 * u), Dab::Shell, W::one(ha));
    plunger(k, a.wrist - Vec3::Y * a.hand, u, W::one(ha));
    // on their right a blade of rubber in a brass channel, on their left a bar in a sleeve of wool, held up off the ground
    let bar = a.wrist + d(0.0, 1.5, -1.9);
    k.hose(&[a.wrist + d(0.0, 0.2, -0.3), a.wrist + d(0.0, 0.5, -1.4), bar], 0.24 * u, Dab::Joint, &|_| W::one(ha));
    if k.made() > 0.0 {
        k.block(bar, d(5.4, 0.72, 0.62), rx(-20.0), 0.14 * u, Dab::Trim, W::one(fi));
        k.plate(bar + d(0.0, 0.62, -0.24), d(5.6, 0.82, 0.16), rx(-20.0), Dab::Black, W::one(fi));
        k.block(bar + d(0.0, -0.1, 0.1), d(1.0, 1.0, 0.9), rx(-20.0), 0.2 * u, Dab::Joint, W::one(fi));
    } else {
        for i in -3i32..=3 { k.hub(bar + d(i as f32 * 0.74, 0.12 * (i % 2) as f32, 0.0), Vec3::X, (0.86 + 0.07 * (i % 2) as f32) * u, 0.78 * u, 8, Dab::Own, Dab::Own, W::one(fi)); }
        for x in [-2.75f32, 2.75] { k.hub(bar + d(x, 0.0, 0.0), Vec3::X, 0.5 * u, 0.3 * u, 8, Dab::Shell, Dab::Shell, W::one(fi)); }
    }
    let _ = no;
}
fn pane_hind(k: &mut Kit) {
    let l = k.leg();
    let (u, side) = (unit(k, PANE), k.side());
    let [th, sh, ft, _] = l.bones;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
    let (hip, knee, ankle) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
    k.ball(hip, Vec3::splat(1.15 * u), Dab::Shell, W::one(th));
    k.cone(hip, knee, 0.46 * u, 0.40 * u, 8, Dab::Second, Dab::Second, W::one(th));
    k.collar(hip.lerp(knee, 0.34), Vec3::Y, 0.60 * u, 0.5 * u, Dab::Shell, W::one(th));
    k.knuckle(knee, Vec3::X, 0.66 * u, 1.6 * u, W::one(sh));
    k.cone(knee, ankle, 0.40 * u, 0.34 * u, 8, Dab::Second, Dab::Second, W::one(sh));
    k.cable(&[hip + d(0.0, -0.8, -0.7), knee + d(side * 0.3, 0.4, -1.3), knee.lerp(ankle, 0.5) + d(0.0, 0.0, -0.7), ankle + d(0.0, 0.1, -0.5)], 0.13 * u, 1, &|t| if t < 0.45 { W::one(th) } else { W::one(sh) });
    k.ball(ankle, Vec3::splat(0.58 * u), Dab::Shell, W::one(ft));
    plunger(k, Vec3::new(ankle.x, l.sole, 0.0), u, W::one(ft));
}

/// A globe of glass in a blue ring, a cork in the top of it.
fn pane_head(k: &mut Kit) {
    let u = unit(k, 8.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.3 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 0.98 * u, 0.6 * u, Dab::Joint);
    k.lathe(o, no, &r(&[(1.5, 2.45), (1.15, 2.75), (0.75, 2.6), (0.3, 1.5), (0.1, 1.2)]), 12, Dab::Shell, h);
    for i in 0..4 { let g = (i as f32 + 0.5) / 4.0 * TAU; k.block(v(g.sin() * 2.62, 1.55, -g.cos() * 2.62), Vec3::new(0.7, 0.9, 0.3) * u, Quat::from_rotation_y(-g), 0.1 * u, Dab::Joint, h); }
    // (what is painted on the front of it is painted all through it: seen from behind there is as much water, and nobody)
    let (c, rad) = (v(0.0, 4.35, 0.0), 3.55f32);
    let (rows, cols) = (8usize, 14usize);
    let at = |i: usize, j: usize| { let (a, g) = (i as f32 / rows as f32 * 0.5 * TAU, (j as f32 / cols as f32 - 0.25) * TAU); Vec3::new(-a.sin() * g.cos(), a.cos(), a.sin() * g.sin()) };
    let n = crate::body::face::FACE as f32;
    for i in 0..rows {
        for j in 0..cols {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let m = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            let uv = q.map(|p| Vec2::new((if m.z < 0.05 { 0.5 - p.x * 0.5 } else { 0.062 + 0.058 * p.x }).clamp(0.002, 0.998) * n, (0.5 - p.y * 0.5).clamp(0.002, 0.998) * n));
            let p = q.map(|p| c + p * rad * u);
            let s = [0, 1, 2, 3].map(|e| V { p: p[e], uv: uv[e], w: h, c: WHITE });
            if (p[2] - p[0]).cross(p[3] - p[1]).dot(m) >= 0.0 { k.f.quad(s[0], s[1], s[2], s[3]) } else { k.f.quad(s[3], s[2], s[1], s[0]) }
        }
    }
    // the brass round its neck, the cork, and a hook to hang it up by, from when there was only the one
    hoop(k, v(0.0, 7.75, 0.0), Vec3::Y, 1.15 * u, 0.3 * u, 0.4 * u, 10, Dab::Trim, h);
    k.lathe(v(0.0, 7.75, 0.0), no, &r(&[(0.85, 0.75), (0.8, 0.82), (-0.2, 0.7)]), 8, Dab::Own, h);
    wire(k, &(0..=6).map(|i| { let g = i as f32 / 6.0 * TAU * 0.5; v(g.cos() * 0.62, 8.5 + g.sin() * 0.85, 0.0) }).collect::<Vec<_>>(), 0.10 * u, false, Dab::Joint, &|_| h);
}

fn pane_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let blue = Ink::new(t.shell, Stuff::Plastic);
    let white = Ink::new(t.second, Stuff::Plastic);
    match seat {
        Seat::Torso => {
            plot(c, q, SHELL5, 0.35, &|o| {
                if o.face == 0 { return Some(white.seam((o.y - 6.0).abs() + 0.4)) }
                if o.face == 2 { return Some(blue.seam((o.x.abs() - 3.6).abs() + 0.3)) }
                Some(blue.seam((o.half - o.x.abs()) + 0.4))
            });
            plot(c, q, PAIL, 0.5, &|o| {
                // enamel: white, a blue band, and chipped at the foot
                let i = if (1.0..2.0).contains(&o.y) { blue } else { white };
                Some(if o.y > 4.8 && hash01(q.seed ^ 0x9A, &[o.gx as i64 / 2, o.py as i64]) < 0.30 { Ink::new(Rgb::hex(0x3A3C40), Stuff::Metal) } else { i }.seam((o.y - 5.6).abs() + 0.3))
            });
            q.dabs(c, seat, Stuff::Plastic, Rgb::hex(0xD87830));
        }
        Seat::Head => {
            q.dabs(c, seat, Stuff::Plastic, Rgb::hex(0xB08A5E));
        }
        // (the wool)
        _ => q.dabs(c, seat, Stuff::Plastic, Rgb::hex(0xE4CF86)),
    }
}

/// Two floats, red above and white below, on the water; and how much water there is under them is how it is. Glad, it is
/// nearly up to the cork. It does not know that one can see this.
fn pane_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let old = m.age();
    let leak = if old > 3.0 { 6.0 * (old - 3.0) } else { 0.0 };
    let fear = ((d.lid[0] + d.lid[1]) * 0.5 - 1.05).max(0.0) * 5.0;
    let rage = d.slant.max(0.0);
    let level = (25.0 - d.smile * 10.5 - 4.0 * d.blush + fear * 6.0 + 3.0 * (1.0 - d.power) + leak).clamp(11.0, 39.0);
    let level = if m.on { level } else { 29.0 + leak };
    // how the top of it lies: up at the rim when it is glad, down when not; aslant in a temper, and it shivers
    let top = |x: f32| {
        let u = (x - 26.0) / 26.0;
        level - d.smile * 3.4 * u * u + if m.on { rage * u * 6.5 + fear * (x * 1.35).sin() * 1.6 } else { 0.0 }
    };
    let deep = Rgb::hex(0x2E6E9E);
    let pale = Rgb::hex(0xA8E2EE);
    let murk = Rgb::hex(0x5E6A62);
    let cloud = ((1.0 - d.power) * 0.75 + 0.10 * old).clamp(0.0, 0.85);
    all(|x, y, fx, fy| {
        let r = (fx - 26.0).hypot(fy - 26.0) / 26.0;
        let s = fy - top(fx);
        if s < 0.0 {
            // nothing, but for the light on the glass: a window in it, that is somebody else's
            let pane_ = (8.0..19.0).contains(&fx) && (7.0..19.0).contains(&fy) && (fx + fy * 0.22 - 15.4).abs() > 0.9 && (fy - 13.0).abs() > 0.8 && (0.62..0.93).contains(&r);
            if pane_ { c.put(x, y, [236, 250, 255, 255]) } else if r < 0.985 && r > 0.93 && fy < 13.0 && (y + x / 2) % 7 < 5 || r > 1.02 && (x == 2 || x == 3) { c.put(x, y, [198, 226, 234, 255]) } else { c.put(x, y, [200, 226, 232, 1]) }
            return;
        }
        // water, lighter where the lamp in the foot of it is, and a skin of soap on top
        let v = ((fy - level) / (50.0 - level).max(6.0)).clamp(0.0, 1.0);
        let col = pale.lerp(deep, (v * 1.5).min(1.0)).lerp(Rgb::hex(0x7CD0E8), ((v - 0.62) * 1.7 * d.power).clamp(0.0, 0.8));
        let col = col.lerp(murk, cloud).mix(Rgb::hex(0xB87A80), rage * 0.35);
        let col = if m.h(x as i64 / 3, y as i64 / 2) < 0.12 { col.scale(1.07) } else { col };
        if m.on && v > 0.72 { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
        if r > 0.93 { c.over(x, y, Rgb::hex(0x1E4A6A), 0.45) }
        if (fx - 41.0).hypot(fy - 39.0) < 2.2 && r < 0.9 { c.over(x, y, Rgb::hex(0xF0FCFF), 0.62) }
    });
    // the suds, more of them the more it is stirred
    let n = (7.0 + 9.0 * rage + 5.0 * d.smile.max(0.0)) as i64;
    for i in 0..n {
        let x = 3.0 + 46.0 * m.h(i, 801);
        let r = 1.1 + 1.7 * m.h(i, 802) + 1.2 * rage;
        let y = top(x) - r * 0.35 - 2.4 * rage * m.h(i, 803);
        if (x - 26.0).hypot(y - 26.0) < 24.6 { c.disc(x, y, r, Rgb::hex(0xEEF8FA)); c.disc(x + 0.5, y + 0.5, (r - 1.0).max(0.0), Rgb::hex(0xCDE6EE)); }
    }
    // the floats
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let cx = 26.0 + out * 10.4;
        let cy = (top(cx) + 0.8 - 1.2 * d.brow).clamp(13.0, 39.5);
        let rad = 8.2;
        let lid = d.lid[i];
        for y in (cy - rad - 1.0) as i32..=(cy + rad + 1.0) as i32 {
            for x in (cx - rad - 1.0) as i32..=(cx + rad + 1.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let r = px.hypot(py) / rad;
                if r > 1.0 || (px + cx - 26.0).hypot(py + cy - 26.0) > 25.0 { continue }
                let inn = -px * out / rad;
                // the red half of it comes down over the white; and off, it has rolled over
                let red = if m.on { py < -3.4 + 9.6 * (1.0 - lid.min(1.0)) * 1.05 - (lid - 1.0).max(0.0) * 9.0 + d.slant * inn * 4.0 } else { py + px * 0.5 * out > -1.0 };
                let red = if d.merry { py < -4.2 } else { red };
                let mut col = if red { Rgb::hex(0xD2402E) } else { Rgb::hex(0xF4F2EA) };
                if m.on && !red {
                    let (gx, gy) = (px - d.gaze[0] * 2.7, py - 0.9 + d.gaze[1] * 2.4);
                    let e = gx.hypot(gy);
                    // (the hole the line goes through, with a brass eye let into it)
                    let hole = 1.3 + 1.7 * d.pupil;
                    if d.merry { if (py - 0.4 - 0.085 * px * px + 1.6).abs() < 1.1 && px.abs() < 5.6 { col = Rgb::hex(0x16202A) } }
                    else if e < hole { col = Rgb::hex(0x0E1218) } else if e < hole + 1.25 { col = Rgb::hex(if gy < 0.0 { 0xD8B060 } else { 0x8E6A2E }) }
                    if py > 7.8 * (1.0 - d.squint) + 0.6 { col = deep.lerp(pale, 0.5) }
                }
                let shade = 1.0 - 0.34 * ((px * 0.5 + py) / rad).max(0.0).powi(2) + if (px + 3.2).hypot(py + 5.0) < 1.6 { 0.16 } else { 0.0 };
                let mut col = col.scale(shade.min(1.16));
                if r > 0.88 { col = col.scale(0.70) }
                // (half of it is under water)
                if py + cy > top(px + cx) + 5.6 { col = col.lerp(deep, 0.42) }
                c.set(x, y, col);
            }
        }
    }
    // a string of bubbles for a mouth, and when it speaks a large one
    let my = (top(26.0) + 13.0).min(45.0);
    let half = 7.0 + 2.6 * d.wide + 1.5 * d.smile.abs();
    if d.power > 0.0 {
        let open = d.open * 4.6;
        if open > 0.8 {
            for y in (my - open - 1.0) as i32..=(my + open + 1.0) as i32 {
                for x in (26.0 - half) as i32..=(26.0 + half) as i32 {
                    let e = visage::oval(x as f32 + 0.5 - 26.0, y as f32 + 0.5 - my, half * 0.72, open, 2.0);
                    if e < 0.72 { c.set(x, y, Rgb::hex(0x163A56)) } else if e < 1.0 { c.set(x, y, Rgb::hex(0xEAF9FC)) }
                }
            }
        } else {
            let n = 5;
            for i in 0..n {
                let v = (i as f32 / (n - 1) as f32) * 2.0 - 1.0;
                let y = my + d.smile * 6.0 * (0.42 - v * v) + if d.teeth { if i % 2 == 0 { 1.8 } else { -1.8 } } else { 0.0 };
                let (x, r) = (26.0 + v * (half + 1.0), 2.1 - 0.45 * v.abs());
                c.disc(x, y, r, Rgb::hex(0xDDF3F8));
                c.disc(x + 0.2, y + 0.2, r - 0.95, deep.lerp(pale, 0.45));
                c.set((x - 1.0) as i32, (y - 1.0) as i32, Rgb::WHITE);
            }
        }
        // and some that go up
        for i in 0..4i64 {
            let (x, y) = (8.0 + 36.0 * m.h(i, 811), level + 6.0 + (44.0 - level) * m.h(i, 812));
            if (x - 26.0).hypot(y - 26.0) < 22.0 { c.over(x as i32, y as i32, Rgb::hex(0xE4F8FC), 0.8); }
        }
    }
    // it comes out as damp, on the outside
    if d.tears > 0.05 {
        for i in 0..4 {
            let x = [9, 17, 34, 43][i];
            let q = ((st.clock * 0.4 + i as f32 * 0.27).fract() * 20.0) as i32;
            for y in 8..(9.0 + 26.0 * d.tears) as i32 { if y % 5 != 4 { c.over(x, y, Rgb::hex(0xDCF2F8), 0.70) } }
            for (dx, dy) in [(0, 0), (-1, 1), (0, 1), (1, 1), (-1, 2), (0, 2), (1, 2), (0, 3)] { c.set(x + dx, 10 + q + dy, Rgb::hex(if dx < 0 { 0xFFFFFF } else { 0xC4E8F2 })) }
        }
    }
    let clear: Vec<bool> = c.px.iter().map(|p| p[3] < 8).collect();
    visage::wear(&mut c, m, st, old > 1.4);
    // (nothing sticks to a place where there is nothing; but a crack is a crack)
    for (p, e) in c.px.iter_mut().zip(clear) { if e && old < 3.0 && p[3] > 8 && (p[0] as i32 + p[1] as i32 + p[2] as i32) > 200 { *p = [200, 226, 232, 1] } }
    c
}

// ---------------------------------------------------------------- 6 Mutt
// Boiler plate, and springs where a dog has muscle. It is drawn standing up, as they all are, so its back is behind it and
// its belly before; when it goes down on all fours the one is over it and the other under.
static MUTT_CAST: Mould = Mould {
    torso: &[[0.0, 2.8, 2.6, 2.6], [1.6, 4.0, 4.4, 3.5], [5.0, 4.4, 5.4, 3.8], [9.0, 3.9, 4.8, 3.6], [10.4, 3.0, 3.4, 3.0], [10.8, 2.2, 2.2, 2.2], [14.0, 2.2, 2.0, 2.2], [14.4, 3.0, 2.8, 3.0], [16.4, 3.6, 3.0, 3.6], [20.0, 2.8, 2.0, 2.9]],
    arm: &[[0.0, 1.7, 1.9], [4.0, 1.5, 1.7], [9.5, 1.1, 1.3], [13.0, 1.3, 1.5], [18.0, 1.0, 1.1], [20.0, 0.9, 1.0]],
    leg: &[[0.0, 1.8, 2.6, 2.8, 3.9], [5.0, 1.7, 2.3, 2.6, 3.9], [12.5, 1.2, 1.5, 1.5, 3.9], [18.0, 1.0, 1.2, 1.3, 3.9], [26.0, 0.8, 0.9, 0.9, 3.9]],
    head: [9.0, 10.5, 12.0], shoulder: 38.0, hip: 19.0, crotch: 17.4, knee: 12.6, ankle: 6.0, joint: 2.2, elbow: 10.4, wrist: 17.8, hand: 3.2, reach: 5.0, foot: [5.2, 3.2], neck: 2.0,
};
const HIDE: Skin = Skin { x: 0, y: 0, front: 7, side: 15, rows: 12 };
const RUMP: Skin = Skin { x: 0, y: 12, front: 7, side: 15, rows: 8 };
const SKULL: Skin = Skin { x: 0, y: 46, front: 12, side: 12, rows: 9 };

fn mutt(k: &mut Kit) {
    match k.seat { Seat::Head => mutt_head(k), Seat::Torso => mutt_body(k), Seat::ArmL | Seat::ArmR => mutt_fore(k), _ => mutt_hind(k) }
}
fn mutt_body(k: &mut Kit) {
    let u = k.k;
    let (y0, no) = (k.s.shoulder - 38.0 * u, Quat::IDENTITY);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let (ch, pe) = (W::one(B::Chest), W::one(B::Pelvis));
    let open = shell::open(&k.l);
    if open {
        guts(k, v(0.0, 32.4, -0.4), Vec3::new(5.4, 7.6, 5.4) * u, ch);
        guts(k, v(0.0, 20.0, 0.4), Vec3::new(4.4, 3.6, 3.6) * u, pe);
    }
    // ---- the chest, deep and riveted; and the rump, which is a smaller one of the same
    let lift = |c: [Cut; 6]| cuts(u, c).map(|mut c| { c[1] += y0; c });
    wall(k, HIDE, &lift([[0.0, 38.4, 2.4, 2.2, 2.2, 0.7], [1.0, 37.6, 3.6, 3.6, 3.2, 1.0], [3.4, 35.2, 4.3, 5.0, 3.8, 1.2], [6.6, 32.0, 4.5, 5.5, 3.9, 1.2], [10.6, 28.4, 3.9, 4.6, 3.6, 1.1], [11.9, 27.6, 3.0, 3.6, 3.0, 0.9]]), [Some(Dab::ShellLight), Some(Dab::Black)], ch);
    wall(k, RUMP, &lift([[0.0, 23.2, 2.5, 2.3, 2.6, 0.7], [1.0, 22.6, 3.3, 3.0, 3.4, 1.0], [3.2, 20.6, 3.7, 3.2, 3.8, 1.1], [5.6, 18.4, 3.6, 2.8, 3.7, 1.1], [7.0, 17.0, 3.0, 2.2, 3.2, 0.9], [7.9, 16.4, 2.0, 1.4, 2.4, 0.6]]), [Some(Dab::Black), Some(Dab::ShellDark)], pe);
    // ---- between them it bends: pleated rubber, a spring down either side, and the ridge of its back in five plates
    let (a, b) = (v(0.0, 28.4, 0.1), v(0.0, 22.4, 0.2));
    let mid = |t: f32| W::mix(B::Chest, B::Pelvis, t * t * (3.0 - 2.0 * t));
    k.bellows(a, b, 2.35 * u, 0.36 * u, 7, &|t| mid(t));
    for side in [-1.0f32, 1.0] {
        spring(k, v(side * 2.7, 28.6, -1.2), v(side * 2.5, 22.2, -0.6), 0.55 * u, 7.0, 0.15 * u, Dab::Bone, ch, pe);
    }
    for i in 0..6 {
        let (y, w) = (35.6 - 2.95 * i as f32, if i < 3 { ch } else if i == 3 { mid(0.55) } else { pe });
        let z = [4.0f32, 4.2, 4.0, 3.2, 3.7, 4.1][i];
        if !there(k, 10 + i as i64, 0.55) { continue }
        k.hull(v(0.0, y, z), rx(90.0) * rx(-9.0), &[[0.85, 0.24, 0.9, 0.0, 0.3], [0.2, 0.8, 1.45, 0.0, 0.0], [-0.4, 1.05, 1.55, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.4, if i == 3 { Dab::Second } else { Dab::ShellDark }, &|_| w);
    }
    // bolts along the seams, where a hand would stroke it
    for side in [-1.0f32, 1.0] {
        for y in [36.6f32, 34.0, 31.4, 28.9] { k.bolt(v(side * (4.05 - (y - 32.4).abs() * 0.10), y, 2.9), Vec3::new(side, 0.0, 0.5), 0.30 * u, Dab::Joint, ch); }
        k.boss(v(side * 3.9, 35.8, 0.2), Vec3::X * side, 4.4 * u, 4.6 * u, 0.7 * u, 0.3 * u, Dab::Second, ch);
        k.boss(v(side * 3.2, 19.2, 0.4), Vec3::X * side, 3.8 * u, 4.4 * u, 0.7 * u, 0.3 * u, Dab::Second, pe);
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
        if k.bare[1 + i] { k.socket(Vec3::new(side * 4.2 * u, a.joint, 0.0), Vec3::X * side, 1.2 * u, ch); }
        if k.bare[3 + i] { k.socket(Vec3::new(side * 3.5 * u, l.hip, 0.2 * u), Vec3::X * side, 1.2 * u, pe); }
    }
    // ---- what is left of a tail
    let p = [v(0.0, 17.2, 2.4), v(0.0, 15.4, 3.2), v(0.0, 14.4, 4.7), v(0.0, 14.2, 6.2)];
    k.hose(&p, 0.40 * u, Dab::Rubber, &|_| pe);
    k.hub(p[3], Vec3::Z, 0.56 * u, 0.7 * u, 8, Dab::Joint, Dab::Joint, pe);
    // ---- the neck: a spring round a hose; and the collar, with as much of its chain as was not cut
    let (low, high) = (37.4 * u + y0, k.s.chin);
    let w = nape(B::Chest, low - 1.2 * u, low + 2.4 * u);
    let top = Vec3::new(0.0, high + 0.2 * u, 0.4 * u);
    k.bellows(top, v(0.0, 37.2, 0.3), 1.75 * u, 0.30 * u, 6, &|t| w(top.y + (37.2 * u + y0 - top.y) * t));
    let (q, m) = (along(top - v(0.0, 37.2, 0.3)), 26);
    let s: Vec<Vec3> = (0..=m).map(|i| { let t = i as f32 / m as f32; let g = t * 3.2 * TAU; v(0.0, 37.6, 0.3).lerp(top, t) + q * Vec3::new(g.sin() * 2.2 * u, 0.0, g.cos() * 2.2 * u) }).collect();
    wire(k, &s, 0.26 * u, false, Dab::Bone, &|t| w(low + (top.y - low) * t));
    let c = v(0.0, 39.3, 0.3);
    hoop(k, c, Vec3::new(0.0, 1.0, -0.10), 3.0 * u, 0.42 * u, 1.3 * u, 14, Dab::Trim, W::one(B::Neck));
    for i in 0..7 { let g = (i as f32 + 0.5) / 7.0 * TAU; k.bolt(c + Vec3::new(g.sin() * 3.0, 0.0, -g.cos() * 3.0) * u, Vec3::new(g.sin(), 0.0, -g.cos()), 0.42 * u, Dab::Joint, W::one(B::Neck)); }
    k.block(c + Vec3::new(0.0, -0.1, -3.2) * u, Vec3::new(1.3, 1.5, 0.4) * u, no, 0.1 * u, Dab::Joint, W::one(B::Neck));
    links(k, &[c + Vec3::new(0.0, -0.4, -3.5) * u, c + Vec3::new(0.15, -1.4, -4.2) * u, c + Vec3::new(0.0, -2.0, -5.0) * u, c + Vec3::new(0.2, -2.3, -6.1) * u], 0.95 * u, Dab::JointDark, W::one(B::Neck));
    scruff(k, 1.5 * u);
}

/// A leg in front: a disc at the shoulder, a strut in a spring, a guard down the shin, and four claws.
fn mutt_fore(k: &mut Kit) {
    let a = k.arm();
    let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
    let [_, up, fo, ha, fi, _] = a.upper;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.lathe(a.shoulder + d(side * 0.2, 0.0, 0.0), rz(-90.0 * side), &[(1.0 * u, 1.5 * u), (0.7 * u, 2.3 * u), (-0.6 * u, 2.4 * u)], 10, Dab::Shell, W::one(up));
    k.hub(a.shoulder + d(side * 1.25, 0.0, 0.0), Vec3::X, 0.62 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, W::one(up));
    let (p, q) = (a.shoulder - d(0.0, 1.6, 0.0), a.elbow + d(0.0, 0.8, 0.0));
    k.piston(p, q, 0.62 * u, W::one(up), W::one(up));
    spring(k, p - d(0.0, 0.2, 0.0), q, 1.15 * u, 4.5, 0.22 * u, Dab::Bone, W::one(up), W::one(up));
    k.wedge(a.shoulder.lerp(a.elbow, 0.52) + d(side * 1.45, 0.0, 0.0), Vec3::new(0.34 * u, (p.y - q.y) * 0.92, 2.6 * u), no, Vec2::new(1.0, 0.66), Dab::Shell, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 1.05 * u, 2.5 * u, W::one(fo));
    k.hull(a.elbow + d(0.0, 0.1, 1.2), rx(-20.0), &[[0.9, 0.3, 0.3, 0.0, 0.0], [0.0, 0.7, 0.8, 0.0, 0.0], [-1.0, 0.5, 0.5, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.4, Dab::ShellDark, &|_| W::one(fo));
    let long = a.elbow.y - a.wrist.y;
    let m = a.wrist + d(0.0, 0.2, 0.0);
    k.cone(a.elbow - d(0.0, 0.7, 0.0), m, 0.52 * u, 0.46 * u, 8, Dab::JointDark, Dab::JointDark, W::one(fo));
    k.hull(m, no, &[[long * 0.78 / u, 1.05, 1.15, 0.0, -0.25], [long * 0.62 / u, 1.35, 1.40, 0.0, -0.35], [long * 0.16 / u, 1.10, 1.15, 0.0, -0.30], [0.35, 0.90, 0.95, 0.0, -0.20]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| W::one(fo));
    for y in [0.66f32, 0.24] { k.bolt(m + d(0.0, long * y / u, -1.55), Vec3::NEG_Z, 0.26 * u, Dab::Joint, W::one(fo)); }
    k.hub(a.wrist, Vec3::X, 0.78 * u, 1.9 * u, 8, Dab::Rubber, Dab::JointDark, W::one(ha));
    paw(k, a.wrist - Vec3::Y * a.hand, a.hand, W::one(ha), W::one(fi));
}
/// An iron foot, standing at `c`: a pad, a block over it, four toes and what is at the end of a toe.
fn paw(k: &mut Kit, c: Vec3, high: f32, w: W, toes: W) {
    let u = k.k;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.hull(c, Quat::IDENTITY, &[[high / u - 0.3, 0.8, 0.9, 0.0, 0.2], [1.5, 1.35, 1.6, 0.0, -0.3], [0.5, 1.5, 2.0, 0.0, -0.5]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| w);
    k.hull(c, Quat::IDENTITY, &[[0.5, 1.55, 2.0, 0.0, -0.5], [0.0, 1.45, 1.9, 0.0, -0.5]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Rubber, &|_| w);
    for x in [-1.08f32, -0.36, 0.36, 1.08] {
        let z = -2.6 + x.abs() * 0.35;
        k.block(c + d(x, 0.75, z), d(0.62, 1.2, 1.5), rx(8.0), 0.16 * u, Dab::ShellDark, toes);
        k.wedge(c + d(x, 0.42, z - 1.05), d(0.30, 1.0, 0.34), rx(58.0), Vec2::new(0.25, 0.25), Dab::Joint, toes);
    }
}
fn mutt_hind(k: &mut Kit) {
    let l = k.leg();
    let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
    let [th, sh, ft, to] = l.bones;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
    let (hip, knee, hock) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
    // the haunch, that everything it does when it goes for somebody comes out of
    k.lathe(hip + d(side * 0.4, 0.0, 0.0), rz(-90.0 * side), &[(1.0 * u, 1.7 * u), (0.7 * u, 2.6 * u), (-0.7 * u, 2.7 * u)], 10, Dab::Shell, W::one(th));
    k.hub(hip + d(side * 1.45, 0.0, 0.0), Vec3::X, 0.66 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, W::one(th));
    let long = hip.y - knee.y;
    k.hull(knee, no, &[[long * 0.92 / u, 1.0, 2.0, side * 0.2, 0.2], [long * 0.60 / u, 1.25, 2.1, side * 0.3, 0.1], [long * 0.22 / u, 1.0, 1.4, side * 0.1, -0.1], [0.5, 0.7, 0.9, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Shell, &|_| W::one(th));
    k.knuckle(knee, Vec3::X, 1.0 * u, 2.4 * u, W::one(sh));
    let low = knee.y - hock.y;
    k.piston(knee - d(0.0, 0.7, 0.0), hock, 0.56 * u, W::one(sh), W::one(sh));
    spring(k, knee + d(0.0, 0.2, 1.6), hock + d(0.0, 0.6, 1.1), 0.62 * u, 5.5, 0.18 * u, Dab::Bone, W::one(sh), W::one(sh));
    k.wedge(knee.lerp(hock, 0.48) + d(side * 0.85, 0.0, -0.2), Vec3::new(0.30 * u, low * 0.72, 2.0 * u), no, Vec2::new(1.0, 0.6), Dab::ShellDark, W::one(sh));
    k.hub(hock, Vec3::X, 0.86 * u, 1.8 * u, 10, Dab::Rubber, Dab::JointDark, W::one(ft));
    k.wedge(hock + d(0.0, 0.1, 1.1), d(0.7, 1.1, 1.2), rx(24.0), Vec2::new(1.0, 0.5), Dab::ShellDark, W::one(ft));
    let sole = Vec3::new(k.s.leg(side, 26.0).cx, l.sole, 0.0);
    let post = hock.y - l.sole;
    k.hull(sole, no, &[[post / u - 0.7, 0.75, 0.75, 0.0, 0.0], [2.4, 0.95, 0.95, 0.0, -0.1]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.4, Dab::Shell, &|_| W::one(ft));
    paw(k, sole, 2.9 * u, W::one(ft), W::one(to));
}

/// A skull of plate with a jaw on a hinge, two ears that somebody cropped, one of them twice, and a siren between them.
fn mutt_head(k: &mut Kit) {
    let u = unit(k, 10.5);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    gimbal(k, 1.75 * u, Dab::JointDark);
    if shell::open(&k.l) {
        k.block(v(0.0, 5.4, 0.8), d(5.0, 4.6, 4.4), no, 0.5 * u, Dab::Black, h);
        k.cog(v(1.8, 5.6, 1.4), Vec3::X, 1.7 * u, 0.4 * u, 9, Dab::Joint, h);
        k.cog(v(-1.8, 4.6, 0.4), Vec3::X, 1.5 * u, 0.4 * u, 8, Dab::Rust, h);
        for (i, x) in [-1.5f32, 0.2, 1.6].into_iter().enumerate() { k.cable(&[v(x, 7.2, -0.6), v(x * 1.4, 6.6, 2.2), v(x * 0.8, 4.0, 3.2), v(x * 0.4, 1.4, 1.4)], 0.18 * u, i, &|_| h); }
    }
    // ---- the box of the skull, and the brow, that leans out over the eyes
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, SKULL, &[cut(0.0, 9.0, 2.6, 1.0, 2.6, 0.8), cut(1.4, 8.4, 3.6, 2.2, 3.6, 1.0), cut(4.0, 6.2, 4.0, 2.6, 4.0, 1.0), cut(6.6, 3.6, 3.7, 2.6, 3.6, 1.0), cut(8.9, 1.2, 2.6, 1.6, 2.6, 0.8)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    let brow = [v(3.45, 8.75, -2.05), v(-3.45, 8.75, -2.05), v(-3.45, 5.0, -2.95), v(3.45, 5.0, -2.95)];
    k.hull(v(0.0, 6.85, -2.3), rx(13.5) * rx(90.0), &[[0.5, 3.75, 2.15, 0.0, 0.0], [-0.02, 3.75, 2.15, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.30, Dab::ShellDark, &|_| h);
    k.screen(brow.map(|p| p + d(0.0, 0.0, -0.10)), [0.0, 1.0], [0.0, 0.48]);
    for side in [-1.0f32, 1.0] {
        k.hull(v(side * 1.98, 8.95, -2.55), rz(side * 3.0) * rx(12.0), &[[0.36, 1.5, 0.5, 0.0, 0.3], [0.05, 1.9, 0.85, 0.0, 0.0], [-0.34, 1.85, 0.7, 0.0, 0.1]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.35, Dab::Shell, &|_| h);
    }
    // ---- the muzzle, open below; what is on the sides of it and at the end is alive
    k.hull(v(0.0, 4.35, -2.3), rx(-94.0), &[[6.3, 1.5, 0.60, 0.0, 0.0], [5.6, 2.05, 0.95, 0.0, 0.0], [0.0, 2.85, 1.35, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| h);
    k.hull(v(0.0, 3.2, -2.4), rx(-90.0), &[[5.7, 2.0, 1.35, 0.0, -0.1], [0.0, 2.7, 1.8, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.18, Dab::Black, &|_| h);
    let (r0, r1, f0) = (v(2.92, 4.6, -2.5), v(2.92, 1.0, -2.5), v(2.18, 4.15, -8.25));
    let f1 = v(2.18, 1.35, -8.25);
    let mir = |p: Vec3| Vec3::new(-p.x, p.y, p.z);
    k.screen([r0, f0, f1, r1], [0.0, 0.38], [0.5, 1.0]);
    k.screen([f0, mir(f0), mir(f1), f1], [0.38, 0.62], [0.5, 1.0]);
    k.screen([mir(f0), mir(r0), mir(r1), mir(f1)], [0.62, 1.0], [0.5, 1.0]);
    k.block(v(0.0, 4.75, -8.05), d(2.1, 1.1, 1.3), rx(6.0), 0.3 * u, Dab::Black, h);
    // the jaw, on its pin, and the springs that shut it
    set(k, v(0.0, 1.85, -0.9), rx(-6.0), |k| {
        k.hull(d(0.0, -0.75, -0.6), rx(-90.0), &[[6.9, 1.3, 0.40, 0.0, 0.25], [6.2, 1.95, 0.66, 0.0, 0.1], [1.4, 2.65, 0.75, 0.0, 0.0], [-0.4, 2.5, 0.6, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.34, Dab::Shell, &|_| h);
        for side in [-1.0f32, 1.0] {
            for i in 0..5 {
                if there(k, 40 + i + if side > 0.0 { 10 } else { 0 }, 0.7) { let t = i as f32 / 4.0; k.wedge(d(side * (2.35 - 0.62 * t), 0.35, -2.5 - 4.4 * t), d(0.26, if i == 4 { 1.7 } else { 1.0 }, 0.80), rx(180.0), Vec2::new(0.4, 0.15), Dab::Joint, h); }
            }
        }
        for x in [-0.7f32, 0.7] { k.wedge(d(x, 0.25, -7.2), d(0.6, 0.8, 0.24), rx(180.0), Vec2::new(0.2, 0.4), Dab::Joint, h); }
    });
    for side in [-1.0f32, 1.0] {
        k.hub(v(side * 3.75, 2.1, -0.7), Vec3::X, 0.95 * u, 0.6 * u, 8, Dab::JointDark, Dab::Joint, h);
        spring(k, v(side * 3.85, 5.4, 0.6), v(side * 3.2, 1.5, -3.4), 0.40 * u, 7.0, 0.13 * u, Dab::Bone, h, h);
        // ears: plate, folded once along the front edge
        let whole = side > 0.0;
        let tall = if whole { 3.6 } else { 2.4 };
        k.hull(v(side * 3.1, 8.7, 0.9), rz(-side * 14.0) * rx(10.0), &[[tall, if whole { 0.16 } else { 0.7 }, 0.12, side * if whole { 0.35 } else { 0.1 }, 0.3], [tall * 0.55, 0.85, 0.24, side * 0.1, 0.1], [-0.4, 1.25, 0.4, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.3, Dab::ShellDark, &|_| h);
    }
    // ---- the siren
    if there(k, 60, 0.6) {
        k.hub(v(0.0, 9.35, 1.0), Vec3::Y, 1.55 * u, 1.5 * u, 10, Dab::Second, Dab::JointDark, h);
        for i in 0..8 { let g = (i as f32 + 0.5) / 8.0 * TAU; k.plate(v(g.sin() * 1.50, 9.45, 1.0 - g.cos() * 1.50), d(0.62, 0.95, 0.12), Quat::from_rotation_y(-g), Dab::Black, h); }
        k.lathe(v(0.0, 10.15, 1.0), no, &[(1.5 * u, 0.45 * u), (1.2 * u, 0.9 * u), (0.0, 1.05 * u)], 8, Dab::Trim, h);
        for q in [0.0f32, 90.0] { wire(k, &(0..=8).map(|i| { let g = i as f32 / 8.0 * TAU * 0.5; v(0.0, 10.1, 1.0) + ry(q) * d(g.cos() * 1.3, g.sin() * 1.75, 0.0) }).collect::<Vec<_>>(), 0.10 * u, false, Dab::Joint, &|_| h); }
    }
}

fn mutt_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let plate = Ink::new(t.shell, Stuff::Metal).lit(0.2);
    let rivet = |x: i32, y: i32, i: Ink| if x.rem_euclid(5) == 2 && y == 0 { i.lit(1.6) } else if x.rem_euclid(5) == 2 && y == 1 { i.lit(-1.6) } else { i };
    let num = number(q.l.seed, 3);
    match seat {
        Seat::Head => {
            plot(c, q, SKULL, 0.4, &|o| {
                let i = plate.seam((o.y - 3.0).abs() + 0.3).seam(if o.face == 2 { o.x.abs() + 0.3 } else { 9.0 });
                Some(rivet(o.gx, o.py - 7, i))
            });
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        Seat::Torso => {
            for (s, body) in [(HIDE, true), (RUMP, false)] {
                plot(c, q, s, 0.55, &|o| {
                    // the number it was given instead of a name, on a patch of white so that it can be read from a car
                    if body && o.face % 2 == 1 {
                        let (x, y) = o.flank(8.3);
                        if (-6..7).contains(&x) && (-5..5).contains(&y) {
                            if shell::written(&num, x + 5, y + 3) { return Some(Ink::new(Rgb::hex(0x1C1B1A), Stuff::Enamel)) }
                            return Some(Ink::new(Rgb::hex(0xCFCBBE), Stuff::Enamel).seam((6.5 - (x as f32 + 0.5).abs()).min(5.0 - (y as f32 + 0.5).abs()) * 0.5 + 0.2));
                        }
                    }
                    let i = plate.lit(if o.face == 0 { -1.0 } else { 0.0 }).seam((o.y - if body { 2.2 } else { 1.6 }).abs() + 0.3).seam((o.y - if body { 10.6 } else { 6.2 }).abs() + 0.3);
                    let i = if body && o.face == 2 { i.seam(o.x.abs() + 0.2) } else { i };
                    Some(rivet(o.gx, o.py - if body { 5 } else { 4 }, rivet(o.gx + 2, o.py - if body { 22 } else { 13 }, i)))
                });
            }
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        _ => q.dabs(c, seat, Stuff::Metal, t.trim),
    }
}

/// Two slits in a plate, and along the muzzle a row of teeth behind a lip that lifts. There is very little to go by, and it
/// is enough.
fn mutt_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let glow = t.glow;
    let rage = d.slant.max(0.0);
    visage::ground(&mut c, m, t.shell.scale(0.94), 0.05);
    let edge = |c: &mut Canvas, x: i32, y: i32, k: f32| { let p = c.rgb(x, y); c.set(x, y, p.scale(k)) };
    for x in 0..FACE { for y in [0, 1, 24, 25] { edge(&mut c, x, y, if y % 24 == 0 { 0.6 } else { 0.82 }) } }
    for y in 0..25 { edge(&mut c, 25, y, 0.62); edge(&mut c, 26, y, 1.16) }
    for (x, y) in [(2, 3), (49, 3), (2, 20), (49, 20)] { c.set(x, y, t.joint); c.set(x, y + 1, t.shell.scale(0.5)) }
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 13.0;
        let (cx, cy) = (home + d.gaze[0] * 3.6, 9.6 - d.gaze[1] * 2.0);
        let lid = d.lid[i];
        for y in 2..24 {
            for x in (home - 10.0) as i32..(home + 10.0) as i32 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let inn = -(fx - home) * out / 9.0; // -1 the outer end .. 1 the inner
                if inn.abs() > 1.0 { continue }
                // it is cut slanting, and what is over it slants more
                let (hole0, hole1) = (2.6 + 0.8 * inn, 16.4 + 0.6 * inn - 3.0 * inn * inn);
                if fy < hole0 || fy > hole1 { if fy > hole0 - 1.1 && fy < hole1 + 1.1 { c.set(x, y, t.shell.scale(0.45)) } continue }
                let top = 4.6 + 0.8 * inn + 12.4 * (1.0 - lid.min(1.0)) + d.slant * inn * 6.4 + rage * 1.8 - d.brow - (lid - 1.0).max(0.0) * 8.0;
                let low = hole1 - d.squint * 5.0 - if d.merry { 0.0 } else { d.smile.max(0.0) * 2.0 };
                let (top, low) = if d.merry { (7.4 + 1.6 * inn * inn, 12.2 - 1.4 * inn * inn) } else { (top, low) };
                if m.on && (fy < top || fy > low) { c.set(x, y, t.shell.scale(if fy < top && fy > top - 1.2 { 1.25 } else { 0.74 })); continue }
                if !m.on { c.set(x, y, Rgb::hex(0x121214)); continue }
                let e = (fx - cx).hypot((fy - cy) * 1.15);
                let hot = glow.mix(Rgb::hex(0xFF2A18), rage * 0.6);
                let small = 1.5 + 2.4 * d.pupil;
                let col = if e < small { Rgb::hex(0xFFF0D8) } else if e < small + 1.6 { hot.mix(Rgb::hex(0xFFE0A0), 0.4) } else { hot.scale((1.02 - 0.075 * (e - small)).max(0.30)) };
                lit(&mut c, x, y, col.scale(0.30 + 0.70 * d.power));
            }
        }
    }
    // ---- the muzzle, unrolled: their right side of it, its end from 20 to 32, and their left
    let bare = (if d.teeth { 1.0 } else { 0.0f32 }).max(rage * 0.9).max((-d.smile - 0.55).max(0.0));
    let open = d.open * 9.0;
    let iron = Rgb::hex(0xD8D4C8);
    for x in 0..FACE {
        let fx = x as f32 + 0.5;
        let back = ((fx - 26.0).abs() - 6.0).max(0.0) / 20.0; // 0 the end of it .. 1 the corner of the jaw
        let y = 41.0 - d.smile * 6.5 * back * back + 1.2 * (1.0 - back);
        let lift = bare * (6.4 - 2.4 * back) + open * 0.45;
        let drop = bare * 3.2 + open * 0.75;
        let (a, b) = ((y - lift).round() as i32, (y + drop).round() as i32);
        for yy in a..=b.max(a) { c.set(x, yy, if m.on && (d.open > 0.2 || rage > 0.6) && yy > a + 3 && yy < b - 1 { glow.scale(0.34 * d.power) } else { Rgb::hex(0x100E0E) }) }
        c.over(x, a - 1, Rgb::hex(0xB8BEC2), 0.55);
        c.over(x, b + 1, Rgb::hex(0x1C1E20), 0.65);
        if lift + drop > 2.6 {
            // (a long one near the front on either side)
            let p = (x as i32 - 26).abs();
            let fang = (6..9).contains(&p);
            let n = if fang { [1, 0, 1][(p - 6) as usize] } else { [0, 1, 0, 2][(p % 4) as usize] };
            let long = (if fang { 6.0 } else { 3.4 }) * ((lift + drop) / 9.0).min(1.0);
            for j in 0..(long as i32 - n).max(0) { c.set(x, a + j, iron.scale(1.0 - 0.10 * j as f32)) }
            for j in 0..(long as i32 - 1 - (2 - n).abs()).max(0) { c.set(x, b - j, iron.scale(0.86 - 0.08 * j as f32)) }
        } else if p_mod(x, 6) == 3 {
            c.set(x, a - 3, t.joint);
        }
    }
    for x in [22, 23, 28, 29] { for y in 29..32 { c.set(x, y, Rgb::hex(0x0C0C0E)) } }
    // it has nothing to weep with but grease
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 8 } else { 43 };
            for y in 17..(18.0 + 7.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0x141210), 0.92); c.over(x + 1, y, Rgb::hex(0x141210), 0.75) }
            let q = 17 + ((st.clock * 0.5 + i as f32 * 0.4).fract() * 7.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { c.set(x + dx, q + dy, Rgb::hex(0x9AA8B0)) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}
fn p_mod(a: i32, b: i32) -> i32 {
    a.rem_euclid(b)
}

// ---------------------------------------------------------------- 7 Tetanus
// It was not made in a works. It is a card-index cabinet on two belts that do not match, with a wire crate on its back, a
// magnet, a tin-opener, and a biscuit tin for a head with a colander over it. All of it came over the same heap.
const TETA: f32 = 37.0;
static TETA_CAST: Mould = { const G: f32 = 53.0 / TETA; Mould {
    torso: &[[0.0, 4.4 * G, 1.0 * G, 6.0 * G], [2.0, 4.8 * G, 1.2 * G, 6.2 * G], [20.0, 4.8 * G, 1.2 * G, 6.2 * G]], arm: &[[0.0, 1.1 * G, 1.1 * G], [9.5, 0.9 * G, 0.9 * G], [20.0, 0.9 * G, 0.9 * G]],
    leg: &[[0.0, 1.5 * G, 2.6 * G, 2.6 * G, 6.2 * G], [26.0, 1.5 * G, 2.6 * G, 2.6 * G, 6.2 * G]],
    head: [9.4 * G, 10.6 * G, 8.4 * G], shoulder: 22.4 * G, hip: 6.4 * G, crotch: 8.4 * G, knee: 2.6 * G, ankle: 14.0 * G, joint: 1.5 * G, elbow: 8.0 * G, wrist: 12.8 * G, hand: 3.6 * G, reach: 7.6 * G, foot: [-20.0 * G, 3.0 * G], neck: 1.0 * G,
} };
const FILE: Skin = Skin { x: 0, y: 0, front: 13, side: 9, rows: 20 };
const SIEVE: Skin = Skin { x: 0, y: 46, front: 13, side: 13, rows: 8 };
const TIN: Skin = Skin { x: 78, y: 46, front: 13, side: 9, rows: 13 };
const SIGN: (i32, i32, i32, i32) = (68, 25, 12, 12);
const PLATE: (i32, i32, i32, i32) = (82, 25, 14, 5);
const DOOR: (i32, i32, i32, i32) = (68, 38, 18, 8);

fn teta(k: &mut Kit) {
    match k.seat { Seat::Head => teta_head(k), Seat::Torso => teta_body(k), Seat::ArmL | Seat::ArmR => teta_arm(k), _ => stock(k) }
}
fn teta_body(k: &mut Kit) {
    let u = unit(k, TETA);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, no) = (W::one(B::Chest), Quat::IDENTITY);
    // ---- belts: low in front and high behind, because of what there was to put in them. On their right a pram's wheel and
    // a pulley, on their left a car's and the lid of a saucepan
    for side in [-1.0f32, 1.0] {
        let [thigh, shin, _, toe] = B::leg(side).map(W::one);
        let x = side * 6.2;
        belt(k, x * u, &[[0.0, 2.6, 2.1], [8.4, 4.2, 3.7]].map(|q| q.map(|n| n * u)), 3.0 * u, 0.5 * u, 38, thigh);
        if side > 0.0 {
            dipped(k, Seat::LegL, |k| {
                spoked(k, v(x + 0.9, 4.2, 8.4), side, 3.66 * u, 0.9 * u, 12, 0.0, [Dab::Second, Dab::Joint, Dab::Joint], toe);
                hoop(k, v(x + 0.9, 4.2, 8.4), Vec3::X, 3.05 * u, 0.24 * u, 1.0 * u, 18, Dab::Joint, toe);
            });
            disc(k, v(x + 0.1, 2.6, 0.0), side, 2.06 * u, 2.6 * u, Dab::Rust, 6, shin);
        } else {
            disc(k, v(x - 0.1, 4.2, 8.4), side, 3.62 * u, 2.8 * u, Dab::JointDark, 5, toe);
            k.lathe(v(x - 1.4, 4.2, 8.4), rz(90.0), &[(0.7 * u, 0.5 * u), (0.55 * u, 1.3 * u), (0.0, 1.9 * u)], 10, Dab::Joint, toe);
            k.lathe(v(x - 1.0, 2.6, 0.0), rz(90.0), &[(0.6 * u, 0.6 * u), (0.42 * u, 1.5 * u), (0.0, 2.0 * u), (-1.6 * u, 2.0 * u)], 12, Dab::Second, shin);
            k.hub(v(x - 1.85, 2.6, 0.0), Vec3::X, 0.40 * u, 0.7 * u, 6, Dab::Black, Dab::Black, shin);
        }
        k.hub(v(x, 2.0, 4.3), Vec3::X, 1.4 * u, 2.4 * u, 10, Dab::Rubber, Dab::JointDark, thigh);
        k.plate(v(side * 4.5, 4.0, 4.2), v(0.4, 1.4, 9.0), rx(-11.0), Dab::Rust, thigh);
    }
    let level = W::one(B::ThighR);
    k.rod(v(-6.0, 2.6, 0.0), v(6.0, 2.6, 0.0), 0.5 * u, Dab::JointDark, level);
    k.rod(v(-6.0, 4.2, 8.4), v(6.0, 4.2, 8.4), 0.5 * u, Dab::JointDark, level);
    // a door off a blue car for a floor, and somebody's number for a bumper
    dipped(k, Seat::LegL, |k| {
        k.block(v(0.0, 6.6, 4.4), v(9.6, 1.1, 11.0), rx(-4.0), 0.3 * u, Dab::Trim, on);
        board(k, v(0.0, 4.0, -2.75), Vec3::NEG_X, Vec3::Y, Vec2::new(8.0, 2.5) * u, 0.3 * u, PLATE, Dab::Joint, on);
    });
    for x in [-3.0f32, 3.0] { k.cone(v(x, 4.1, -2.6), v(x, 6.2, 0.4), 0.30 * u, 0.30 * u, 6, Dab::JointDark, Dab::JointDark, on); }
    // ---- the cabinet
    let open = shell::open(&k.l);
    if open {
        guts(k, v(0.0, 14.8, 2.6), v(6.8, 11.0, 5.2), on);
    }
    set(k, v(0.0, 0.0, 2.6), no, |k| {
        wall(k, FILE, &cuts(u, [[0.0, 21.6, 4.5, 3.3, 3.3, 0.24], [0.9, 21.2, 4.8, 3.6, 3.5, 0.28], [19.0, 7.9, 4.8, 3.6, 3.5, 0.28], [19.9, 7.4, 4.5, 3.3, 3.3, 0.24]]), [Some(Dab::ShellLight), Some(Dab::ShellDark)], on);
        for (row, y) in [18.9f32, 15.7, 12.5, 9.4].into_iter().enumerate() {
            for (col, x) in [2.25f32, -2.25].into_iter().enumerate() {
                let n = row * 2 + col;
                // (one of them never quite shuts)
                if n == 7 { continue }
                if !there(k, 20 + n as i64, 0.7) { k.plate(v(x, y, -3.5), v(3.9, 2.7, 0.4), no, Dab::Black, on); continue }
                k.block(v(x, y - 0.75, -3.9), v(1.5, 0.42, 0.55), no, 0.12 * u, Dab::Joint, on);
            }
        }
        // and what is in it, he will not say
        let (x, y) = (-2.25f32, 9.4f32);
        k.block(v(x, y, -4.5), v(4.0, 2.75, 2.0), no, 0.14 * u, Dab::Shell, on);
        k.plate(v(x, y + 1.36, -4.45), v(3.5, 0.12, 1.5), no, Dab::Black, on);
        k.block(v(x, y - 0.55, -5.62), v(1.5, 0.42, 0.45), no, 0.12 * u, Dab::Joint, on);
        dipped(k, Seat::LegL, |k| {
            for (i, (dx, long)) in [(-0.75f32, 0.85f32), (-0.18, 1.02), (0.40, 0.94)].into_iter().enumerate() {
                let c = v(x + dx, y + 1.42, -5.25);
                let q = rx(-12.0 - 4.0 * i as f32);
                k.block(c, v(0.46, 0.48, 0.9), q, 0.12 * u, Dab::Shell, on);
                k.block(c + v(0.0, -long * 0.42, -0.46), v(0.42, long * 0.9, 0.42), q, 0.12 * u, Dab::Shell, on);
            }
        });
    });
    // ---- shoulders: a scaffolding pole, a road sign, and half a kettle
    k.rod(v(-7.2, 20.9, 0.2), v(7.2, 20.9, 0.2), 0.56 * u, Dab::Joint, on);
    for side in [-1.0f32, 1.0] { k.block(v(side * 5.1, 20.9, 0.2), v(1.0, 1.7, 1.7), no, 0.2 * u, Dab::Rust, on); }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        if k.bare[1 + i] { let a = k.s.arm_at(side); k.socket(Vec3::new(side * (a.x - 0.5 * u), a.joint, 0.0), Vec3::X * side, 0.8 * u, on); }
    }
    if there(k, 31, 0.6) {
        let out = Vec3::new(0.74, 0.58, -0.34).normalize();
        let r = Vec3::Y.cross(out).normalize();
        dipped(k, Seat::LegL, |k| board(k, v(7.6, 22.7, 0.0), r, out.cross(r), Vec2::new(6.8, 6.4) * u, 0.0, SIGN, Dab::Joint, on));
        k.block(v(6.7, 21.9, 0.1), v(1.6, 0.4, 0.9), rz(-36.0), 0.1 * u, Dab::Joint, on);
    }
    k.lathe(v(-7.0, 21.6, 0.1), rz(16.0), &[(1.5 * u, 0.6 * u), (1.2 * u, 1.7 * u), (0.4 * u, 2.4 * u), (-0.5 * u, 2.6 * u)], 10, Dab::Second, on);
    // ---- the crate on its back, and what it has not sorted yet: pipes, a spring, the handlebars of a bicycle
    let (cz, cy) = (9.4f32, 15.2f32);
    for y in [-4.2f32, -1.4, 1.4, 4.2] { let p = [v(-4.4, cy + y, cz - 2.8), v(4.4, cy + y, cz - 2.8), v(4.7, cy + y, cz + 2.8), v(-4.7, cy + y, cz + 2.8)]; wire(k, &p, if y > 4.0 { 0.24 } else { 0.13 } * u, true, Dab::Joint, &|_| on); }
    for i in 0..5 { let x = -4.4 + 2.2 * i as f32; wire(k, &[v(x, cy + 4.2, cz + 2.8), v(x * 0.96, cy - 4.2, cz + 2.7), v(x * 0.92, cy - 4.2, cz - 2.7)], 0.13 * u, false, Dab::Joint, &|_| on); }
    for side in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.rod(v(side * 4.6, cy + 4.2, cz + z * 1.4), v(side * 4.4, cy - 4.2, cz + z * 1.3), 0.12 * u, Dab::Joint, on); } }
    k.block(v(0.0, cy - 2.6, cz), v(8.0, 3.0, 4.6), no, 0.6 * u, Dab::Rust, on);
    dipped(k, Seat::LegL, |k| {
        k.cone(v(2.4, cy + 7.6, cz + 1.0), v(1.2, cy - 2.4, cz - 0.6), 0.52 * u, 0.52 * u, 8, Dab::Own, Dab::Black, on);
        k.cone(v(0.9, cy + 5.8, cz + 2.0), v(1.4, cy - 2.4, cz + 0.8), 0.40 * u, 0.40 * u, 8, Dab::Joint, Dab::Black, on);
        k.block(v(-2.4, cy + 0.4, cz + 0.6), v(3.0, 3.6, 2.6), rz(18.0) * ry(20.0), 0.3 * u, Dab::Trim, on);
    });
    spring(k, v(3.4, cy + 3.8, cz - 1.0), v(3.2, cy - 1.0, cz - 1.0), 0.9 * u, 4.0, 0.2 * u, Dab::JointDark, on, on);
    if there(k, 33, 0.7) {
        k.hose(&[v(-3.8, cy + 7.0, cz + 2.8), v(-4.4, cy + 7.9, cz + 0.6), v(-2.0, cy + 8.6, cz - 0.6), v(0.4, cy + 7.9, cz + 0.6), v(-0.2, cy + 7.0, cz + 2.8)], 0.30 * u, Dab::Joint, &|_| on);
        k.rod(v(-2.0, cy + 8.6, cz - 0.6), v(-1.6, cy - 1.0, cz), 0.30 * u, Dab::Joint, on);
        for x in [-3.7f32, -0.3] { k.cone(v(x, cy + 6.9, cz + 3.0), v(x, cy + 6.7, cz + 4.6), 0.44 * u, 0.40 * u, 8, Dab::Black, Dab::Black, on); }
    }
    // a length of stove pipe, with a hat on it against the rain
    let p = [v(4.9, 8.6, 6.6), v(5.3, 17.0, 6.8), v(5.0, 21.6, 7.4)];
    k.cone(p[1], p[0], 0.80 * u, 0.84 * u, 8, Dab::Black, Dab::Black, on);
    k.cone(p[2], p[1], 0.80 * u, 0.80 * u, 8, Dab::Rust, Dab::Black, on);
    k.collar(p[1], Vec3::Y, 0.98 * u, 0.5 * u, Dab::JointDark, on);
    if there(k, 34, 0.9) { k.cone(p[2] + v(0.0, 1.7, 0.1), p[2] + v(0.0, 0.8, 0.0), 0.12 * u, 1.35 * u, 8, Dab::Black, Dab::Black, on); k.rod(p[2] + v(0.5, 1.0, 0.0), p[2] + v(0.5, -0.4, 0.0), 0.10 * u, Dab::Joint, on); }
    // ---- a neck off a vacuum cleaner, with a jubilee clip at either end. It pokes forward
    let (a, b) = (Vec3::new(0.0, k.s.chin, 0.4 * u), v(0.0, 21.4, 2.4));
    let w = nape(B::Chest, b.y, a.y);
    k.bellows(a, b, 1.35 * u, 0.24 * u, 6, &|t| w(a.y + (b.y - a.y) * t));
    k.collar(b + v(0.0, 0.3, -0.1), a - b, 1.5 * u, 0.5 * u, Dab::Joint, on);
    k.cable(&[b + v(1.2, 0.4, 0.6), v(2.3, 23.6, 2.6), a + v(1.3, 0.4, 0.8)], 0.17 * u, 2, &|t| w(b.y + (a.y - b.y) * t));
    scruff(k, 1.2 * u);
}

/// On their right a magnet with what has stuck to it; on their left a tin-opener, that it has also used on itself.
fn teta_arm(k: &mut Kit) {
    let a = k.arm();
    let (u, side, no) = (unit(k, TETA), k.side(), Quat::IDENTITY);
    let [_, up, fo, ha, fi, _] = a.upper;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.knuckle(a.shoulder, Vec3::X, 1.05 * u, 2.4 * u, W::one(up));
    let fore = a.elbow.y - a.wrist.y;
    if k.made() > 0.0 {
        // a length of angle iron, and half a shock absorber
        k.block((a.shoulder + a.elbow) * 0.5 + d(side * 0.35, 0.0, 0.0), Vec3::new(0.4 * u, a.shoulder.y - a.elbow.y, 1.5 * u), no, 0.08 * u, Dab::Rust, W::one(up));
        k.block((a.shoulder + a.elbow) * 0.5 + d(0.0, 0.0, 0.6), Vec3::new(1.2 * u, a.shoulder.y - a.elbow.y, 0.36 * u), no, 0.08 * u, Dab::Rust, W::one(up));
        k.bolts(a.shoulder + d(side * 0.6, -1.8, -0.1), a.elbow + d(side * 0.6, 1.6, -0.1), 3, Vec3::X * side, 0.26 * u, Dab::Joint, W::one(up));
        k.knuckle(a.elbow, Vec3::X, 0.95 * u, 2.3 * u, W::one(fo));
        k.piston(a.elbow - d(0.0, 0.5, 0.0), a.wrist, 0.62 * u, W::one(fo), W::one(fo));
        spring(k, a.elbow - d(0.0, 0.7, 0.0), a.wrist + d(0.0, 0.5, 0.0), 1.0 * u, 3.5, 0.2 * u, Dab::JointDark, W::one(fo), W::one(fo));
        k.hub(a.wrist, Vec3::Y, 0.95 * u, 0.7 * u, 8, Dab::JointDark, Dab::Joint, W::one(ha));
        // the magnet: a horseshoe, with bright ends, and it is always on
        let c = a.wrist - d(0.0, 2.4, 0.0);
        let bend = |t: f32| c + d(0.0, t.sin() * 1.75, t.cos() * 1.75);
        let n = 7;
        for i in 0..n {
            let (p, q) = (bend(i as f32 / n as f32 * TAU * 0.5), bend((i + 1) as f32 / n as f32 * TAU * 0.5));
            k.block((p + q) * 0.5, Vec3::new(1.3 * u, p.distance(q) + 0.26 * u, 1.05 * u), facing(q - p, Vec3::X), 0.12 * u, Dab::Trim, W::one(ha));
        }
        for z in [-1.75f32, 1.75] {
            k.block(c + d(0.0, -0.55, z), d(1.3, 1.2, 1.05), no, 0.12 * u, Dab::Trim, W::one(ha));
            k.block(c + d(0.0, -1.65, z), d(1.34, 1.1, 1.09), no, 0.12 * u, Dab::Joint, W::one(ha));
        }
        for i in 0..9 {
            let j = |m: i64| hash01(k.l.seed as u64 ^ 0x4A11, &[i, m]) - 0.5;
            let z = if i % 2 == 0 { -1.75 } else { 1.75 };
            k.rod(c + d(j(1) * 0.9, -2.15, z + j(2) * 0.9), c + d(j(1) * 0.9 + j(3) * 1.4, -2.7 - 0.8 * (j(4) + 0.5), z + j(2) * 0.9 + j(5) * 1.4), 0.10 * u, if i % 3 == 0 { Dab::Rust } else { Dab::JointDark }, W::one(ha));
        }
        k.hub(c + d(0.3, -2.4, -1.7), Vec3::new(0.2, 1.0, 0.1), 0.48 * u, 0.2 * u, 8, Dab::Trim, Dab::Second, W::one(ha));
    } else {
        // the leg of a chair, and the two handles of the opener
        k.lathe(a.elbow, no, &[(a.shoulder.y - a.elbow.y, 0.66 * u), ((a.shoulder.y - a.elbow.y) * 0.72, 0.60 * u), ((a.shoulder.y - a.elbow.y) * 0.66, 0.92 * u), ((a.shoulder.y - a.elbow.y) * 0.56, 0.62 * u), (0.0, 0.50 * u)], 8, Dab::Own, W::one(up));
        k.knuckle(a.elbow, Vec3::X, 0.95 * u, 2.3 * u, W::one(fo));
        for z in [-0.78f32, 0.78] {
            k.block(a.elbow.lerp(a.wrist, 0.52) + d(0.0, 0.0, z), Vec3::new(0.62 * u, fore * 0.96, 0.95 * u), rx(z * 5.0), 0.2 * u, Dab::Joint, W::one(fo));
            k.block(a.elbow.lerp(a.wrist, 0.40) + d(0.0, 0.0, z * 1.18), Vec3::new(0.86 * u, fore * 0.56, 0.9 * u), rx(z * 5.0), 0.24 * u, Dab::Trim, W::one(fo));
        }
        k.hub(a.wrist, Vec3::X, 1.0 * u, 0.9 * u, 10, Dab::Joint, Dab::JointDark, W::one(ha));
        k.block(a.wrist - d(0.0, 1.3, 0.0), d(0.6, 2.2, 1.6), no, 0.16 * u, Dab::Joint, W::one(ha));
        // the wheel with teeth that turns the tin, the one with an edge that goes into it, and the key
        k.cog(a.wrist + d(-side * 0.55, -2.1, 0.0), Vec3::X, 1.25 * u, 0.42 * u, 11, Dab::Joint, W::one(fi));
        k.cone(a.wrist + d(side * 0.75, -2.6, 0.0), a.wrist + d(side * 0.35, -2.6, 0.0), 0.2 * u, 1.35 * u, 12, Dab::Joint, Dab::JointDark, W::one(fi));
        k.cone(a.wrist + d(side * 0.36, -2.6, 0.0), a.wrist + d(side * 0.10, -2.6, 0.0), 1.35 * u, 0.6 * u, 12, Dab::Joint, Dab::JointDark, W::one(fi));
        k.rod(a.wrist + d(0.0, -2.1, 0.0), a.wrist + d(side * 1.9, -1.9, 0.0), 0.24 * u, Dab::JointDark, W::one(ha));
        k.block(a.wrist + d(side * 2.0, -1.9, 0.0), d(0.3, 0.9, 2.6), rx(28.0), 0.12 * u, Dab::Joint, W::one(ha));
    }
}

/// A biscuit tin, a headlamp out of a car, a gauge off a boiler, and a colander.
fn teta_head(k: &mut Kit) {
    let u = unit(k, 10.6);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    cuff(k, 1.5 * u, 0.7 * u, Dab::Joint);
    if shell::open(&k.l) {
        k.block(v(0.0, 4.0, 0.6), d(5.6, 4.4, 3.6), no, 0.5 * u, Dab::Black, h);
        k.cog(v(-1.6, 4.4, 1.2), Vec3::X, 1.9 * u, 0.4 * u, 10, Dab::Rust, h);
        for (i, x) in [-2.0f32, 0.4, 2.2].into_iter().enumerate() { k.cable(&[v(x, 6.4, -1.0), v(x * 1.2, 5.8, 1.6), v(x * 0.7, 3.0, 2.6), v(x * 0.4, 0.6, 1.2)], 0.19 * u, i, &|_| h); }
    }
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| {
        wall(k, TIN, &[cut(0.0, 7.7, 4.2, 2.7, 2.7, 0.7), cut(1.0, 7.4, 4.5, 3.0, 3.0, 0.8), cut(12.0, 0.9, 4.5, 3.0, 3.0, 0.8), cut(12.9, 0.5, 4.2, 2.7, 2.7, 0.7)], [Some(Dab::Second), Some(Dab::SecondDark)], h);
    });
    // the front of it, and what has been let into the front of it
    let at = |x: f32, y: f32, z: f32| v(4.25 - x / 52.0 * 8.5, 7.25 - y / 52.0 * 6.2, z);
    k.screen([at(0.0, 0.0, -3.06), at(52.0, 0.0, -3.06), at(52.0, 52.0, -3.06), at(0.0, 52.0, -3.06)], [0.0, 1.0], [0.0, 1.0]);
    // (the lamp: a chrome bowl, the glass standing out of it)
    let (cx, cy, rx_, ry_) = (17.0f32, 18.0f32, 14.0f32, 16.5f32);
    let c = at(cx, cy, -3.1);
    let n = 5;
    for a in 0..n {
        for b in 0..n {
            let f = |a: usize, b: usize| {
                // (a square laid on a round: its corners are drawn in to the rim)
                let (p, q) = (a as f32 / n as f32 * 2.0 - 1.0, b as f32 / n as f32 * 2.0 - 1.0);
                let (x, y) = (p * (1.0 - q * q * 0.5).sqrt(), q * (1.0 - p * p * 0.5).sqrt());
                (at(cx + x * rx_, cy + y * ry_, -3.75 - 0.75 * (1.0 - x * x - y * y).max(0.0)), Vec2::new((cx + x * rx_) / 52.0, (cy + y * ry_) / 52.0) * crate::body::face::FACE as f32)
            };
            let q = [f(a, b), f(a, b + 1), f(a + 1, b + 1), f(a + 1, b)].map(|(p, uv)| V { p, uv, w: h, c: WHITE });
            if (q[2].p - q[0].p).cross(q[3].p - q[1].p).z <= 0.0 { k.f.quad(q[0], q[1], q[2], q[3]) } else { k.f.quad(q[3], q[2], q[1], q[0]) }
        }
    }
    let r = rx_ / 52.0 * 8.5;
    set(k, c, Quat::from_rotation_x(-TAU * 0.25), |k| {
        k.lathe(Vec3::ZERO, no, &[(0.7 * u, (r + 0.05) * u), (0.62 * u, (r + 0.42) * u), (0.1 * u, (r + 0.50) * u), (-0.2 * u, (r + 0.1) * u)].map(|q| q), 16, Dab::Joint, h);
    });
    // the gauge, that somebody screwed on
    let g = at(41.0, 15.5, -3.1);
    hoop(k, g + d(0.0, 0.0, -0.10), Vec3::Z, 1.62 * u, 0.30 * u, 0.46 * u, 14, Dab::Trim, h);
    // what it hears with, on their left a tap and on their right the bell of a telephone
    k.hub(v(-4.8, 4.0, 0.2), Vec3::X, 0.62 * u, 1.0 * u, 8, Dab::Trim, Dab::Trim, h);
    k.hose(&[v(-5.2, 4.0, 0.2), v(-6.3, 4.1, 0.0), v(-6.5, 3.0, -0.2)], 0.40 * u, Dab::Trim, &|_| h);
    k.rod(v(-5.4, 4.2, 0.2), v(-5.4, 5.6, 0.2), 0.20 * u, Dab::Trim, h);
    k.block(v(-5.4, 5.7, 0.2), d(0.44, 0.44, 1.9), no, 0.12 * u, Dab::Trim, h);
    k.lathe(v(4.4, 4.2, 0.3), rz(-90.0), &[(0.95 * u, 0.3 * u), (0.8 * u, 0.9 * u), (0.3 * u, 1.4 * u), (0.0, 1.55 * u)], 10, Dab::Joint, h);
    // ---- the colander, pushed back a little and over one ear
    if there(k, 9, 0.35) {
        set(k, v(0.25, 6.75, 0.35), rz(-7.0) * rx(7.0), |k| {
            spun(k, Vec3::ZERO, no, SIEVE, &[(3.7 * u, 1.3 * u), (3.3 * u, 2.6 * u), (2.2 * u, 3.9 * u), (0.75 * u, 4.75 * u), (0.2 * u, 4.95 * u)], 16, h);
            k.hub(d(0.0, 3.72, 0.0), Vec3::Y, 1.32 * u, 0.10 * u, 12, Dab::Second, Dab::Second, h);
            hoop(k, d(0.0, 0.12, 0.0), Vec3::Y, 5.35 * u, 0.62 * u, 0.24 * u, 18, Dab::Second, h);
            for side in [-1.0f32, 1.0] { wire(k, &(0..=6).map(|i| { let g = i as f32 / 6.0 * TAU * 0.5; d(side * (5.2 + g.sin() * 1.1), 0.12, g.cos() * 1.5) }).collect::<Vec<_>>(), 0.22 * u, false, Dab::Joint, &|_| h); }
            for g in [30.0f32, 150.0, 270.0] { k.rod(ry(g) * d(0.0, 3.6, 0.9), ry(g) * d(0.0, 4.2, 1.2), 0.24 * u, Dab::Joint, h); }
        });
    }
}

fn teta_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let old = shell::age(q.l);
    let ink = |h: u32, s: Stuff| Ink::new(Rgb::hex(h), s);
    // (nothing on it was new when it was put on)
    let tired = |x: i32, y: i32, i: Ink, k: f32| { let n = crate::noise::tile_value(q.seed ^ 0x7E7A, x as f32 / 7.0, y as f32 / 6.0, 64) * 0.75 + hash01(q.seed ^ 0x7E, &[x as i64, y as i64]) * 0.25; if n < k { Ink { c: Rgb::hex(if n < k * 0.6 { 0x6A3E26 } else { 0x8A5A38 }), s: Stuff::Metal, ..i } } else { i } };
    match seat {
        Seat::Head => {
            // holes, in rings, as a colander has them
            plot(c, q, SIEVE, 0.3, &|o| {
                let ring = o.py / 3;
                if (1..5).contains(&ring) && o.py % 3 == 1 && (o.gx + ring % 2 * 2) % 4 < 2 { return None }
                Some(tired(o.gx, o.py, Ink::new(t.second, Stuff::Metal).lit(0.3), 0.14 + 0.03 * old))
            });
            // what was printed on the tin: a border, and somebody's name for a biscuit
            plot(c, q, TIN, 0.5, &|o| {
                let i = if (1.2..2.2).contains(&o.y) || (10.8..11.8).contains(&o.y) { ink(0xC8A24A, Stuff::Enamel) } else { ink(0x2E5E62, Stuff::Enamel) };
                let i = if o.face % 2 == 1 && o.says("RICH", 0.0, 4.0) || o.face == 2 && (o.says("TEA", 0.0, 3.0) || o.says("ASSTD", 0.0, 6.4)) { ink(0xE6D8B0, Stuff::Enamel) } else { i };
                Some(tired(o.gx, o.py + 40, i, 0.22 + 0.04 * old))
            });
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        Seat::Torso => {
            plot(c, q, FILE, 0.5, &|o| {
                let mut i = Ink::new(t.shell, Stuff::Enamel);
                if o.face == 0 {
                    // eight little drawers, and a card in the front of each. There is none in the last
                    let (col, row) = ((o.x > 0.0) as usize, ((o.y - 1.5) / 4.55).floor() as i32);
                    let (x, y) = (o.x - if col == 1 { 3.1 } else { -3.1 }, o.y - 1.5 - 4.55 * (row as f32 + 0.5));
                    if (0..4).contains(&row) {
                        let e = (2.9 - x.abs()).min(2.05 - y.abs());
                        i = if e < 0.0 { i.lit(-1.6) } else { i.lit(0.3).seam(e + 0.3) };
                        let n = row as usize * 2 + col;
                        if n < 7 && x.abs() < 2.3 && (-1.6..1.1).contains(&y) {
                            let w = ["FE", "CU", "AL", "PB", "TI", "AG", "AU"][n];
                            i = ink(0xD8CCA4, Stuff::Cloth);
                            if shell::written(w, (x * 2.0).floor() as i32 + 4, (y * 2.0).floor() as i32 + 3) { i = ink(0x2A2420, Stuff::Cloth) }
                        }
                    }
                } else if o.face == 2 { i = i.seam((o.y - 10.0).abs() + 0.3) } else {
                    // stickers, as such things collect them: a mark for poison, half off
                    if o.within(0.6, 7.0, 4.4, 4.4) > 0.0 { i = ink(if (o.x - 0.6).abs() + (o.y - 7.0).abs() < 1.1 { 0x1E1C1A } else { 0xD8B038 }, Stuff::Cloth) }
                }
                let card = i.s == Stuff::Cloth;
                Some(tired(o.gx, o.py, i, (0.20 + 0.012 * o.y + 0.04 * old) * if card { 0.62 } else { 1.0 }))
            });
            // a triangle with a red edge, that used to mean something to somebody
            scene(c, q, SIGN, 0.5, &|x, y| {
                let (fx, fy) = ((x as f32 + 0.5) / 12.0 - 1.0, (y as f32 + 0.5) / 12.0 - 1.0);
                let e = (0.92 - fy).min((fy + 0.95 - 2.0 * (fx.abs() - 0.03)) * 0.47);
                if e < 0.0 { return None }
                let i = if e < 0.24 { ink(0xB8342A, Stuff::Enamel) } else if fx.abs() < 0.11 && (-0.22..0.36).contains(&fy) || fx.abs() < 0.11 && (0.48..0.66).contains(&fy) { ink(0x1E1C1A, Stuff::Enamel) } else { ink(0xDCD8CC, Stuff::Enamel) };
                Some(tired(x + 60, y, i, 0.16 + 0.04 * old))
            });
            let num = format!("{} TET", number(q.l.seed, 3));
            scene(c, q, PLATE, 0.5, &|x, y| Some(tired(x + 90, y, if x == 0 || y == 0 || x == 27 || y == 9 || shell::written(&num, x - 1, y - 2) { ink(0x1E1C1A, Stuff::Enamel) } else { ink(0xD8B038, Stuff::Enamel) }, 0.12)));
            q.dabs(c, seat, Stuff::Metal, Rgb::hex(0x7A5234));
            paints(c, q, Seat::LegL, Stuff::Enamel, Paint { shell: 0xD9D6D5, second: 0x3A3836, trim: 0x3E5E8A, ..q.l.model().paint }, 0xB06A44);
        }
        _ => { q.dabs(c, seat, Stuff::Metal, Rgb::hex(0x7A5234)); q.own(c, seat, Rgb::hex(0x7A5234), Stuff::Timber) }
    }
}

/// A lamp with a tin eyelid, a needle on a dial, and a mouth it has cut for itself, with the edges left as they were.
fn teta_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let tin = Rgb::hex(0x2E5E62);
    let old = m.age();
    visage::ground(&mut c, m, tin, 0.03);
    // the print on the tin, and the rust that is coming through it
    all(|x, y, fx, fy| {
        if (2..4).contains(&y) || (48..50).contains(&y) { c.set(x, y, Rgb::hex(0xC8A24A)) }
        let n = crate::noise::tile_value(m.seed ^ 0x7E7A, fx / 11.0, fy / 9.0, 64) * 0.75 + m.h(x as i64, y as i64) * 0.25;
        let k = 0.24 + 0.04 * old;
        if n < k { c.over(x, y, Rgb::hex(if n < k * 0.7 { 0x6A3E26 } else { 0x96633E }), 0.88) }
    });
    // ---- the lamp
    let (cx, cy, rx, ry) = (17.0f32, 18.0f32, 14.0f32, 16.5f32);
    let glow = t.glow;
    let lid = d.lid[0];
    all(|x, y, fx, fy| {
        let r = ((fx - cx) / rx).hypot((fy - cy) / ry);
        if r > 1.04 { return }
        let inn = (fx - cx) / rx;
        let top = cy - ry - 1.0 + 2.05 * ry * (1.0 - lid.min(1.0)) + if lid < 1.0 || d.slant != 0.0 { d.slant * inn * 7.5 + 2.0 * d.slant.max(0.0) } else { 0.0 } - d.brow * 1.2;
        let low = cy + ry + 1.0 - d.squint * 13.0 - if d.merry { 15.0 - 0.075 * (fx - cx).powi(2) } else { d.smile.max(0.0) * 3.5 };
        let top = if d.merry { cy - ry * 0.55 } else { top };
        let shut = if m.on { fy < top || fy > low } else { fy < cy + 1.0 };
        if shut {
            // half of a tin lid, with the rings pressed in it
            let e = if m.on && fy > low { fy - low } else if m.on { top - fy } else { cy + 1.0 - fy };
            let ring = ((r * 5.0) as i32) % 2 == 0;
            let col = t.second.scale(if e < 1.1 { 1.12 } else if ring { 0.72 } else { 0.84 });
            c.set(x, y, col);
            return;
        }
        // fluted glass before a bowl of silver, and the bulb in it, that looks about
        let flute = [1.0f32, 1.10, 0.92, 0.84][(x.rem_euclid(4)) as usize];
        let (bx, by) = (cx + d.gaze[0] * 5.0, cy - d.gaze[1] * 5.5);
        let e = (fx - bx).hypot((fy - by) * 0.90);
        let small = 2.2 + 2.8 * d.pupil;
        if d.power > 0.0 {
            let col = if e < small { Rgb::hex(0x2A2016) } else if e < small + 1.8 { Rgb::hex(0xFFFFF0) } else { glow.lerp(Rgb::hex(0xA8783A), ((e - small) / 17.0).clamp(0.0, 0.85)) };
            let col = col.scale((0.24 + 0.76 * d.power) * if e < small { 1.0 } else { flute });
            if e < small { c.set(x, y, col) } else { lit(&mut c, x, y, col) }
        } else {
            c.set(x, y, Rgb::hex(0x6E7274).scale(flute * (1.0 - 0.45 * r)));
            if e < 4.0 { c.set(x, y, Rgb::hex(0x3A3C3E)) }
        }
        if (fx - cx + 6.0).hypot(fy - cy + 8.0) < 2.2 { c.over(x, y, Rgb::WHITE, 0.8) }
    });
    // ---- the gauge. Nobody knows what it was a gauge of; it goes up when things are bad
    let (gx, gy, gr) = (41.0f32, 15.5f32, 9.0f32);
    let high = (0.30 - d.smile * 0.26 + d.slant.max(0.0) * 0.42 + (d.lid[1] - 1.0).max(0.0) * 1.6 + if d.teeth { 0.30 } else { 0.0 } + 0.15 * m.dread).clamp(0.02, 0.98);
    let high = if m.on { high } else { 0.0 };
    all(|x, y, fx, fy| {
        let (dx, dy) = ((fx - gx) / gr, (fy - gy) / (gr * 1.16));
        let r = dx.hypot(dy);
        if r > 1.0 { return }
        // from lower left round over the top to lower right
        let a = (dx.atan2(-dy) / TAU + 0.5).rem_euclid(1.0);
        let on = (a - 0.12) / 0.76;
        let mut col = Rgb::hex(0xE4DEC8).scale(1.04 - 0.16 * r);
        if (0.70..0.92).contains(&r) && (0.0..1.0).contains(&on) { col = if on > 0.74 { Rgb::hex(0xB8342A) } else if ((on * 14.0) as i32) % 2 == 0 { Rgb::hex(0x3A342C) } else { col } }
        c.set(x, y, col);
    });
    let a = (0.12 + 0.76 * high - 0.5) * TAU;
    for i in 0..14 { let q = i as f32 * 0.5 - 1.6; let (x, y) = (gx + a.sin() * q, gy - a.cos() * q * 1.16); c.set(x as i32, y as i32, Rgb::hex(0x14100C)); if i < 6 { c.set(x as i32 + 1, y as i32, Rgb::hex(0x14100C)) } }
    if d.lid[1] < 0.35 && m.on || d.merry { for y in 5..27 { for x in 32..50 { let (dx, dy) = ((x as f32 + 0.5 - gx) / gr, (y as f32 + 0.5 - gy) / (gr * 1.16)); if dx.hypot(dy) <= 1.0 && dy < if d.merry { -0.1 } else { 0.3 } { c.over(x, y, Rgb::hex(0x4A4438), 0.55) } } } }
    // ---- the mouth: it goes along under both, and wherever the wheel bit there is a tooth of tin
    let half = 15.0 + 3.0 * d.wide + 2.5 * d.smile.abs();
    let bite = if d.teeth { 5.0 } else { 3.6 };
    for x in (26.0 - half) as i32..(26.0 + half) as i32 {
        let v = (x as f32 + 0.5 - 26.0) / half;
        let y = 42.5 + d.smile * 7.0 * (0.42 - v * v);
        let open = (1.0 - v * v).max(0.0).powf(0.4) * (2.5 + d.open * 4.6 + if d.teeth { 1.4 } else { 0.0 });
        let saw = |o: i32| { let p = (x + o).rem_euclid(5) as f32; (2.5 - (p - 2.0).abs()) / 2.5 * bite };
        let (a, b) = ((y - open - 1.0 + saw(0) * 0.62).round() as i32, (y + open + 0.6 - saw(2) * 0.62).round() as i32);
        for yy in a..=b.max(a) { c.set(x, yy, Rgb::hex(0x0C0A09)) }
        c.over(x, a - 1, Rgb::hex(0xDCE4E4), 0.85);
        c.over(x, a - 2, Rgb::hex(0x1A2C2E), 0.45);
        c.over(x, b.max(a) + 1, Rgb::hex(0xC4CCCC), 0.80);
        if d.open > 0.35 && (a + 2..b - 1).contains(&(y as i32)) { c.set(x, y as i32, Rgb::hex(0x5A2A14)) }
    }
    if d.tears > 0.05 {
        // rust, in water
        for y in 33..(34.0 + 15.0 * d.tears) as i32 { c.over(16, y, Rgb::hex(0xA8602E), 0.85); c.over(17, y, Rgb::hex(0xC88850), 0.70) }
        let q = 33 + ((st.clock * 0.5).fract() * 14.0) as i32;
        for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { c.set(16 + dx, q + dy, Rgb::hex(0xE0A868)) }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ---------------------------------------------------------------- 8 Drain
// A length of pipe that goes down pipes. Its belts are set at a slant because where it works the floor is; its lamps stand
// in a ring round the one eye it needs; and it is a cleaner orange above a certain line than below it.
const DRAIN: f32 = 24.4;
static DRAIN_CAST: Mould = { const G: f32 = 53.0 / DRAIN; Mould {
    torso: &[[0.0, 3.4 * G, 4.0 * G, 19.0 * G], [10.0, 4.0 * G, 4.4 * G, 20.0 * G], [20.0, 3.0 * G, 4.0 * G, 19.0 * G]], arm: &[[0.0, 0.9 * G, 0.9 * G], [20.0, 0.7 * G, 0.7 * G]],
    leg: &[[0.0, 1.5 * G, 2.9 * G, 2.9 * G, 5.8 * G], [24.0, 1.5 * G, 2.9 * G, 2.9 * G, 5.8 * G], [26.0, 1.0 * G, 2.9 * G, 2.9 * G, 2.0 * G]],
    head: [9.4 * G, 9.8 * G, 8.0 * G], shoulder: 11.4 * G, hip: 4.0 * G, crotch: 3.0 * G, knee: 3.2 * G, ankle: 19.0 * G, joint: 2.8 * G, elbow: 6.6 * G, wrist: 10.0 * G, hand: 2.4 * G, reach: 5.6 * G, foot: [19.05 * G, 2.0 * G], neck: 1.1 * G,
} };
const PIPE: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 20 };
const DRUM: Skin = Skin { x: 0, y: 46, front: 13, side: 13, rows: 6 };
const SLIME: u32 = 0x5E7A26;

fn drain(k: &mut Kit) {
    match k.seat { Seat::Head => drain_head(k), Seat::Torso => drain_body(k), _ => stock(k) }
}
fn drain_body(k: &mut Kit) {
    let u = unit(k, DRAIN);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    // ---- the belts, each leaning on the wall of a pipe that is not there
    for side in [-1.0f32, 1.0] {
        let level = W::one(B::leg(side)[0]);
        set(k, v(side * 5.5, 3.3, 7.6), rz(side * 34.0), |k| {
            belt(k, 0.0, &[[-7.2, 0.0, 2.35], [7.2, 0.0, 2.35]].map(|q| q.map(|n| n * u)), 2.9 * u, 0.55 * u, 42, level);
            for s in [-1.0f32, 1.0] {
                // (boxed in: what gets into a chain down there does not come out)
                k.hull(v(s * 1.25, 0.0, 0.0), rz(90.0), &[[0.22, 2.0, 8.9, 0.0, 0.0], [-0.22, 2.0, 8.9, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.62, if s == side { Dab::Second } else { Dab::Black }, &|_| level);
            }
            for z in [-7.2f32, -2.4, 2.4, 7.2] {
                k.hub(v(side * 1.55, 0.0, z), Vec3::X, 0.92 * u, 0.36 * u, 8, Dab::JointDark, Dab::JointDark, level);
                k.bolt(v(side * 1.72, 0.0, z), Vec3::X * side, 0.34 * u, Dab::Joint, level);
            }
            k.block(v(side * 1.5, 2.15, 0.0), v(0.5, 0.5, 15.2), no, 0.12 * u, Dab::Shell, level);
        });
        // the struts it is held on by, and a spring that pushes it out
        for z in [2.4f32, 12.6] {
            k.cone(v(side * 5.4, 4.8, z), v(side * 2.6, 7.4, z), 0.55 * u, 0.7 * u, 6, Dab::Second, Dab::Second, on);
            k.knuckle(v(side * 5.1, 5.0, z), Vec3::Z, 0.66 * u, 1.7 * u, level);
        }
        spring(k, v(side * 5.6, 5.4, 7.6), v(side * 3.4, 8.4, 7.6), 0.62 * u, 4.5, 0.17 * u, Dab::Bone, level, on);
    }
    // ---- the pipe
    if shell::open(&k.l) {
        guts(k, v(0.0, 7.6, 8.0), v(4.8, 4.6, 16.0), on);
    }
    set(k, v(0.0, 7.6, 7.4), rx(90.0), |k| {
        spun(k, Vec3::ZERO, no, PIPE, &r(&[(12.6, 1.5), (12.0, 3.0), (11.0, 3.75), (10.4, 3.9), (-9.6, 3.9), (-10.2, 3.9)]), 14, on);
        k.lathe(v(0.0, -10.0, 0.0), no, &r(&[(0.35, 4.3), (0.0, 4.55), (-0.7, 4.55), (-1.0, 4.1)]), 14, Dab::Second, on);
        for y in [-3.6f32, 4.4, 10.2] { k.hub(v(0.0, y, 0.0), Vec3::Y, 4.12 * u, 0.62 * u, 14, Dab::Second, Dab::Second, on); }
        for i in 0..10 { let g = (i as f32 + 0.5) / 10.0 * TAU; k.bolt(v(g.sin() * 4.15, -10.75, -g.cos() * 4.15), Vec3::NEG_Y, 0.34 * u, Dab::Joint, on); }
        k.hub(v(0.0, -10.9, 0.0), Vec3::Y, 3.4 * u, 0.3 * u, 14, Dab::Black, Dab::Black, on);
    });
    // on top a hatch, with a wheel to it, that somebody has shut from outside
    k.lathe(v(0.0, 11.3, 6.6), no, &r(&[(0.75, 1.7), (0.55, 2.15), (-0.4, 2.3)]), 12, Dab::Shell, on);
    if there(k, 12, 0.6) {
        k.rod(v(0.0, 11.9, 6.6), v(0.0, 13.0, 6.6), 0.26 * u, Dab::Joint, on);
        hoop(k, v(0.0, 13.0, 6.6), Vec3::Y, 1.45 * u, 0.28 * u, 0.28 * u, 12, Dab::Trim, on);
        for g in [0.0f32, 60.0, 120.0] { k.plate(v(0.0, 13.0, 6.6), v(2.5, 0.2, 0.26), ry(g), Dab::Trim, on); }
    }
    for side in [-1.0f32, 1.0] {
        k.hose(&[v(side * 2.7, 10.4, 1.2), v(side * 3.0, 11.6, 1.8), v(side * 3.0, 11.7, 6.6), v(side * 3.0, 11.6, 11.2), v(side * 2.7, 10.4, 11.8)], 0.26 * u, Dab::Joint, &|_| on);
        shoulder(k, side, 3.6 * u, 0.92 * u, on);
    }
    // ---- the line it was let down on: a reel of it behind, and the end, which was cut
    let c = v(0.0, 12.6, 14.4);
    for x in [-2.0f32, 2.0] { k.lathe(c + v(x, 0.0, 0.0), rz(if x < 0.0 { 90.0 } else { -90.0 }), &r(&[(0.3, 1.2), (0.2, 2.9), (0.0, 3.0), (-0.1, 3.0)]), 14, Dab::Second, on); k.block(c + v(x * 1.05, -1.8, 0.0), v(0.5, 2.6, 1.2), no, 0.1 * u, Dab::Black, on); }
    dipped(k, Seat::LegL, |k| {
        for i in 0..5 { k.hub(c + v(-1.5 + 0.75 * i as f32, 0.0, 0.0), Vec3::X, (2.25 + 0.12 * (i % 2) as f32) * u, 0.76 * u, 12, Dab::Shell, Dab::Shell, on); }
        if there(k, 14, 0.5) {
            let p = [c + v(0.6, 0.4, 2.2), v(0.9, 9.6, 18.0), v(1.2, 5.0, 20.4), v(1.8, 1.0, 21.2), v(3.4, 0.4, 23.2)];
            k.hose(&p, 0.36 * u, Dab::Shell, &|_| on);
            for i in 0..4 { let g = i as f32 * 1.7; k.rod(p[4], p[4] + v(0.7 + g.sin() * 0.3, 0.1 + g.cos() * 0.3, 0.7 + g.cos() * 0.35), 0.10 * u, Dab::Trim, on); }
        }
    });
    // ---- before it, on two arms, a shaft with chains on, that goes round and says so
    let (shaft, spin) = (v(0.0, 5.7, -8.0), W::one(B::ToeR));
    for side in [-1.0f32, 1.0] {
        k.cone(shaft + v(side * 3.9, 0.0, 0.0), v(side * 3.1, 7.4, -2.6), 0.46 * u, 0.6 * u, 6, Dab::Second, Dab::Second, on);
        k.hub(shaft + v(side * 3.9, 0.0, 0.0), Vec3::X, 0.95 * u, 1.0 * u, 10, Dab::JointDark, Dab::Joint, on);
    }
    k.hub(shaft, Vec3::X, 0.72 * u, 7.2 * u, 8, Dab::Joint, Dab::Joint, spin);
    for i in 0..9 {
        if !there(k, 20 + i as i64, 0.6) { continue }
        let (x, g) = (-3.0 + 0.75 * i as f32, i as f32 * 2.39996);
        let at = |t: f32| { let a = g - t * 0.85; shaft + v(x + 0.12 * t * (g * 3.0).sin(), a.cos() * (0.7 + 3.1 * t), a.sin() * (0.7 + 3.1 * t)) };
        links(k, &[at(0.0), at(0.27), at(0.54), at(0.80)], 0.72 * u, if i % 3 == 0 { Dab::Rust } else { Dab::Joint }, spin);
        k.block(at(0.93), v(0.66, 0.66, 0.66), Quat::from_rotation_x(-g), 0.14 * u, Dab::JointDark, spin);
    }
    // ---- and what it has been in, that has not all dripped off yet
    dipped(k, Seat::LegL, |k| for i in 0..11 {
        let j = |m: i64| hash01(k.l.seed as u64 ^ 0x5117E, &[i, m]);
        let (x, z) = ((j(1) - 0.5) * 6.0, -1.8 + 19.0 * j(2));
        let y = 7.6 - (15.2 - x * x).max(0.5).sqrt();
        let long = 0.6 + 1.7 * j(3);
        k.cone(v(x, y + 0.3, z), v(x, y - long, z), 0.30 * u, 0.12 * u, 5, Dab::Own, Dab::Own, on);
        k.ball(v(x, y - long, z), Vec3::new(0.2, 0.3, 0.2) * u, Dab::Own, on);
    });
    // ---- a short crook of a neck
    let (a, b) = (Vec3::new(0.0, k.s.chin, 0.4 * u), v(0.0, 11.0, 1.4));
    let w = nape(B::Pelvis, b.y, a.y);
    k.lathe(v(0.0, 11.0, 1.4), no, &r(&[(0.6, 1.6), (0.3, 2.0), (-0.4, 2.2)]), 12, Dab::Second, on);
    k.bellows(a, b, 1.42 * u, 0.24 * u, 5, &|t| w(a.y + (b.y - a.y) * t));
    scruff(k, 1.2 * u);
}

/// A drum with one eye in the end of it, twelve lamps round that, and a bar to hold it by.
fn drain_head(k: &mut Kit) {
    let u = unit(k, 9.8);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 1.45 * u, 0.8 * u, Dab::Joint);
    k.block(v(0.0, 0.55, 0.3), d(5.0, 0.8, 3.0), no, 0.24 * u, Dab::Second, h);
    if shell::open(&k.l) {
        k.hub(v(0.0, 5.1, 0.6), Vec3::Z, 2.6 * u, 3.6 * u, 10, Dab::Black, Dab::JointDark, h);
        for (i, g) in [0.4f32, 2.3, 4.1].into_iter().enumerate() { k.cable(&[v(g.sin() * 2.4, 5.1 + g.cos() * 2.4, -1.6), v(g.sin() * 3.0, 5.1 + g.cos() * 3.0, 0.4), v((g + 0.8).sin() * 2.7, 5.1 + (g + 0.8).cos() * 2.7, 2.2), v(0.0, 5.1, 3.0)], 0.2 * u, i, &|_| h); }
    }
    set(k, v(0.0, 5.1, 0.0), rx(90.0), |k| {
        spun(k, Vec3::ZERO, no, DRUM, &r(&[(3.8, 1.4), (3.4, 2.9), (2.4, 3.9), (1.9, 4.1), (-2.2, 4.1)]), 14, h);
        if shell::age(&k.l) < 3.3 { k.hub(d(0.0, 3.8, 0.0), Vec3::Y, 1.42 * u, 0.1 * u, 10, Dab::Second, Dab::Black, h); }
        // a tyre round the front of it, for when it meets a wall
        k.lathe(d(0.0, -2.4, 0.0), no, &r(&[(0.6, 4.2), (0.3, 4.66), (-0.55, 4.66), (-0.95, 4.35), (-0.95, 3.95)]), 16, Dab::Black, h);
        k.hub(d(0.0, 1.2, 0.0), Vec3::Y, 4.28 * u, 0.5 * u, 14, Dab::Second, Dab::Second, h);
    });
    porthole(k, v(0.0, 5.1, -3.28), Vec2::splat(3.98 * u), 0.42 * u, 16);
    // three fingers of steel stand out before it
    for g in [0.0f32, 120.0, 240.0] {
        let q = rz(g);
        if g == 0.0 || there(k, 30 + g as i64, 0.7) { k.hose(&[v(0.0, 5.1, 0.0) + q * d(0.0, 4.55, -2.4), v(0.0, 5.1, 0.0) + q * d(0.0, 4.75, -4.0), v(0.0, 5.1, 0.0) + q * d(0.0, 4.0, -4.7)], 0.24 * u, Dab::Joint, &|_| h); }
    }
    k.hose(&[v(0.0, 9.3, -1.4), v(0.0, 10.4, -0.9), v(0.0, 10.5, 1.0), v(0.0, 9.2, 1.8)], 0.32 * u, Dab::Trim, &|_| h);
    for side in [-1.0f32, 1.0] {
        k.block(v(side * 2.3, 1.2, 0.3), d(0.6, 1.9, 1.8), rz(side * -18.0), 0.14 * u, Dab::Second, h);
        k.hub(v(side * 4.3, 5.1, 0.6), Vec3::X, 0.95 * u, 0.6 * u, 8, Dab::JointDark, Dab::Joint, h);
    }
}

fn drain_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let orange = Ink::new(t.shell, Stuff::Enamel);
    // (how high a point of something lying on its side is, 1 the top .. -1 the bottom; the first column is at the top)
    let slimed = |gx: i32, wide: i32, y: i32, line: f32, i: Ink| {
        let up = (gx as f32 / wide as f32 * TAU).cos();
        let n = crate::noise::tile_value(q.seed ^ 0x5117, gx as f32 / 4.0, y as f32 / 5.0, 64) - 0.5;
        let k = line - up + n * 0.42;
        if k > 0.34 { Ink { c: Rgb::hex(SLIME).mix(Rgb::hex(0x2E3818), (0.25 + 0.5 * hash01(q.seed, &[gx as i64 / 2, y as i64 / 2])).min(0.8)), s: Stuff::Plastic, up: 0.0, ..i } } else if k > 0.0 { Ink { c: i.c.mix(Rgb::hex(SLIME), 0.62), ..i } } else { i }
    };
    match seat {
        Seat::Head => {
            plot(c, q, DRUM, 0.4, &|o| Some(slimed(o.gx, 104, o.py, -0.72, if (o.y - 3.4).abs() < 0.5 { orange } else { orange.lit(0.2).seam((o.y - 2.2).abs() + 0.4) })));
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        Seat::Torso => {
            plot(c, q, PIPE, 0.5, &|o| {
                let mut i = orange.seam((o.y - 9.9).abs() + 0.3);
                // which round of the town it was given, on either side of it
                let (l, r) = ((28 - o.py, o.gx - 13), (o.py - 14, 75 - o.gx));
                if shell::written("N-14", l.0, l.1) || shell::written("N-14", r.0, r.1) { i = Ink::new(Rgb::hex(0xE8E2D0), Stuff::Enamel) }
                // two white bands, so that it may be seen by whoever is still looking
                if (3.4..4.6).contains(&o.y) || (15.6..16.8).contains(&o.y) { i = Ink::new(Rgb::hex(0xD8D6CC), Stuff::Enamel) }
                Some(slimed(o.gx, 88, o.py, -0.02, i))
            });
            q.dabs(c, seat, Stuff::Metal, t.trim);
            // (up to the line everything is the one colour)
            let (x, y) = bank(Seat::Torso);
            swatch(c, q, (x + 24, y), Ink::new(t.second.mix(Rgb::hex(SLIME), 0.35), Stuff::Metal));
            paints(c, q, Seat::LegL, Stuff::Rubber, Paint { shell: 0xD0A02C, second: 0x3A3836, trim: 0xB87040, ..q.l.model().paint }, SLIME);
            q.own(c, Seat::LegL, Rgb::hex(0x7A9A34), Stuff::Plastic);
        }
        _ => stock_paint(c, q, seat),
    }
}

/// One eye, and twelve lamps in a ring. It has worked out for itself which of them to put on: the lower ones when it is
/// glad, the upper ones when it is not, and all of them when it has heard something.
fn drain_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let glow = m.tints().glow;
    let lid = (d.lid[0] + d.lid[1]) * 0.5;
    let rage = d.slant.max(0.0);
    let fear = (lid - 1.05).max(0.0) * 5.0;
    all(|x, y, fx, fy| {
        let r = (fx - 26.0).hypot(fy - 26.0);
        let g = if r > 24.6 { 0.55 } else if r > 23.8 { 1.5 } else if r > 15.4 && r < 16.4 { 1.7 } else { 1.0 };
        c.set(x, y, Rgb::hex(0x1C211E).scale(g));
    });
    // ---- the lamps
    for i in 0..12 {
        let a = i as f32 / 12.0; // 0 at the top, and round by the right of whoever looks
        let down = 1.0 - ((a - 0.5).abs() * 2.0); // 1 at the foot of the ring .. 0 at the head of it
        let up = 1.0 - down;
        let brow = ((a - 0.12).abs() < 0.07 || (a - 0.88).abs() < 0.07) as u8 as f32;
        let mut b: f32 = 0.20;
        if d.smile > 0.05 { b = b.max((down - (0.80 - 0.62 * d.smile)).clamp(0.0, 0.16) / 0.16) }
        if d.smile < -0.05 { b = b.max((up - (0.86 + 0.46 * d.smile)).clamp(0.0, 0.16) / 0.16) * if down > 0.7 { 0.3 } else { 1.0 } }
        if d.open > 0.06 { b = if down > 1.0 - d.open * 1.05 { 1.0 } else { 0.16 } }
        if rage > 0.3 { b = brow.max(if down > 0.8 { 0.0 } else { 0.18 }) }
        if fear > 0.1 { b = 1.0 }
        if d.teeth { b = (i % 2) as f32 }
        let hue = if rage > 0.3 || d.teeth { Rgb::hex(0xFF3A22) } else if d.blush > 0.4 { Rgb::hex(0xFFD8A0) } else { glow };
        let (lx, ly) = (26.0 + (a * TAU).sin() * 20.0, 26.0 - (a * TAU).cos() * 20.0);
        // (nearly run down it keeps one, a red one, to be found by)
        let (hue, b) = if m.on && m.charge < 0.10 { (Rgb::hex(0xE03A24), if i == 6 { 0.9 } else { 0.0 }) } else { (hue, b * d.power) };
        let out = m.age() > 2.4 && m.h(i, 840) < 0.17 * (m.age() - 1.6);
        for y in (ly - 5.0) as i32..=(ly + 5.0) as i32 {
            for x in (lx - 5.0) as i32..=(lx + 5.0) as i32 {
                let e = (x as f32 + 0.5 - lx).hypot(y as f32 + 0.5 - ly);
                if e < 2.6 && b > 0.05 && !out { lit(&mut c, x, y, if e < 1.5 && b > 0.6 { Rgb::WHITE.mix(hue, if rage > 0.3 || d.teeth { 0.45 } else { 0.12 }) } else { hue.scale(0.30 + 0.70 * b) }) }
                else if e < 2.6 { c.set(x, y, if e < 1.2 { Rgb::hex(0x4A5450) } else { Rgb::hex(0x343B38) }) }
                else if e < 3.5 { c.set(x, y, Rgb::hex(0x6E7874).scale(if (y as f32) < ly { 1.0 } else { 0.6 })) }
                else if b > 0.6 && e < 5.0 && !out && c.inside(x, y) { c.over(x, y, hue, 0.26) }
            }
        }
    }
    // ---- the eye
    let (cx, cy) = (26.0 + d.gaze[0] * 4.4, 26.0 - d.gaze[1] * 4.4);
    all(|x, y, fx, fy| {
        let r = (fx - 26.0).hypot(fy - 26.0);
        if r > 14.6 { return }
        let v = (fx - 26.0) / 14.6;
        let top = 11.4 + 29.0 * (1.0 - lid.min(1.0)) + rage * (1.0 - v.abs()) * 9.0 - d.slant.min(0.0) * v * v * 11.0;
        let low = 40.6 - d.squint * 9.0 - if d.merry { 15.0 - 17.0 * v * v } else { d.smile.max(0.0) * 4.0 * (1.0 - v * v) };
        let top = if d.merry { 12.0 } else { top };
        if m.on && (fy < top || fy > low) || !m.on {
            let e = if !m.on { 9.0 } else if fy < top { top - fy } else { fy - low };
            // rubber, that wipes as it shuts
            let leaf = if m.on { if e < 1.2 { Rgb::hex(0x6A7470) } else if (e as i32) % 4 == 3 { Rgb::hex(0x2A302E) } else { Rgb::hex(0x3A4340) } } else { let s = ((fy - 26.0).atan2(fx - 26.0) * 6.0 / TAU + r * 0.03).rem_euclid(1.0); if s < 0.10 { Rgb::hex(0x141816) } else { Rgb::hex(0x2C3331) } };
            c.set(x, y, if r > 13.6 { leaf.scale(0.7) } else { leaf });
            return;
        }
        let e = (fx - cx).hypot(fy - cy);
        let hole = 2.2 + 4.2 * d.pupil - fear.min(1.0) * 0.9;
        let col = if e < hole { Rgb::hex(0x040605) } else if e < hole + 1.3 { Rgb::WHITE.mix(glow, 0.35) } else if e < 9.6 {
            let k = ((fy - cy).atan2(fx - cx) * 11.0 / TAU).rem_euclid(1.0);
            glow.mix(Rgb::hex(0x2E6A3A), 0.50).scale(if k < 0.22 { 0.66 } else { 0.94 })
        } else if e < 10.8 { Rgb::hex(0x16301C) } else { Rgb::hex(0x0E1512) };
        let col = col.scale(0.30 + 0.70 * d.power);
        if (hole..9.6).contains(&e) { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
        if (fx - 21.0).hypot(fy - 20.0) < 1.9 || (fx - 31.0).hypot(fy - 31.5) < 1.0 { c.over(x, y, Rgb::hex(0xF4FFF8), 0.9) }
    });
    // what runs off it
    if d.tears > 0.05 {
        for (i, x) in [18, 33].into_iter().enumerate() {
            for y in 35..(36.0 + 13.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0x9AC83E), 0.85); c.over(x + 1, y, Rgb::hex(0xC8EC78), 0.60) }
            let q = 35 + ((st.clock * 0.45 + i as f32 * 0.4).fract() * 12.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, q + dy, Rgb::hex(0xD4F48A)) }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.2 {
        visage::within(&mut c, m, &|x, y| 6.0 + 6.0 * (m.age() - 3.2) - (x - if m.seed % 2 == 0 { 40.0 } else { 12.0 }).hypot(y - 41.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5);
    }
    c
}

// ---------------------------------------------------------------- 9 Burro
// Everything on it is somebody else's. Two baskets, two cans, a roll of canvas over a pair of wooden crosses; and a long
// face between two loops of wire, by which it hears the weather before anybody else does.
static BURRO_CAST: Mould = Mould {
    torso: &[[0.0, 2.6, 2.4, 2.4], [2.0, 4.0, 4.4, 3.6], [8.0, 4.7, 5.2, 4.0], [14.0, 4.6, 4.9, 4.0], [18.0, 4.0, 3.8, 3.8], [20.0, 2.8, 2.6, 2.8]],
    arm: &[[0.0, 1.6, 1.8], [4.0, 1.4, 1.6], [9.5, 1.1, 1.2], [13.0, 0.9, 1.0], [20.0, 0.8, 0.9]],
    leg: &[[0.0, 1.8, 2.4, 2.8, 3.5], [5.0, 1.6, 2.0, 2.4, 3.5], [12.5, 1.1, 1.3, 1.4, 3.5], [18.0, 0.9, 1.0, 1.1, 3.5], [26.0, 0.8, 0.8, 0.8, 3.5]],
    head: [8.6, 11.0, 12.0], shoulder: 36.6, hip: 19.6, crotch: 18.0, knee: 12.4, ankle: 5.2, joint: 2.2, elbow: 9.8, wrist: 17.4, hand: 4.2, reach: 4.2, foot: [3.6, 3.0], neck: 2.2,
};
const BARREL: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 10 };
const BASKET: Skin = Skin { x: 0, y: 10, front: 12, side: 10, rows: 10 };
const ROLL: Skin = Skin { x: 68, y: 25, front: 5, side: 5, rows: 14 };
const JERRY: Skin = Skin { x: 88, y: 25, front: 6, side: 4, rows: 10 };
const RUG: (i32, i32, i32, i32) = (108, 25, 20, 14);

fn burro(k: &mut Kit) {
    match k.seat { Seat::Head => burro_head(k), Seat::Torso => burro_body(k), _ => burro_leg(k) }
}
fn burro_body(k: &mut Kit) {
    let u = k.k;
    let (y0, no) = (k.s.shoulder - 36.6 * u, Quat::IDENTITY);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let on = W::one(B::Spine);
    if shell::open(&k.l) {
        guts(k, v(0.0, 27.4, -0.4), Vec3::new(5.8, 11.0, 5.4) * u, on);
    }
    // ---- the barrel of it. (Up, when it is at work, is out of its back)
    wall(k, BARREL, &cuts(u, [[0.0, 37.0, 2.2, 2.0, 2.0, 0.7], [0.9, 36.2, 3.5, 3.4, 3.0, 1.2], [2.6, 33.6, 4.3, 4.6, 3.7, 1.5], [5.0, 28.0, 4.7, 5.1, 3.8, 1.6], [7.6, 21.8, 4.3, 4.2, 3.8, 1.5], [9.0, 18.6, 3.5, 3.0, 3.4, 1.2], [9.9, 17.6, 2.2, 1.8, 2.2, 0.7]]).map(|mut c| { c[1] += y0; c }), [Some(Dab::ShellLight), Some(Dab::ShellDark)], on);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
        if k.bare[1 + i] { k.socket(Vec3::new(side * 3.9 * u, a.joint, 0.0), Vec3::X * side, 1.0 * u, on); }
        if k.bare[3 + i] { k.socket(Vec3::new(side * 3.7 * u, l.hip, 0.0), Vec3::X * side, 1.0 * u, on); }
    }
    // a blanket under the load, that somebody wove
    let turn = [(-78.0f32, 4.55f32, -0.4f32, 3.6f32), (-38.0, 3.6, 3.1, 3.4), (0.0, 0.0, 4.35, 4.6), (38.0, -3.6, 3.1, 3.4), (78.0, -4.55, -0.4, 3.6)];
    for (i, (g, x, z, wide)) in turn.into_iter().enumerate() {
        let q = ry(-g);
        let at = (RUG.0 + 4 * i as i32, RUG.1, 4, RUG.3);
        board(k, v(x, 27.6, z) + q * d(0.0, 0.0, 0.25), q * Vec3::NEG_X * -1.0, Vec3::Y, Vec2::new(wide, 11.4) * u, 0.24 * u, at, Dab::Trim, on);
    }
    // ---- the saddle: two crosses of ash, a rail along either side, and a girth
    for y in [31.6f32, 23.8] {
        for side in [-1.0f32, 1.0] { k.block(v(side * 0.55, y, 5.6), d(0.95, 0.8, 6.4), ry(side * 33.0), 0.18 * u, Dab::Own, on); }
        k.bolt(v(0.0, y + 0.45, 6.4), Vec3::Y, 0.34 * u, Dab::Joint, on);
    }
    for side in [-1.0f32, 1.0] { k.rod(v(side * 2.5, 32.4, 3.9), v(side * 2.5, 23.0, 3.9), 0.46 * u, Dab::Own, on); }
    for y in [30.6f32, 24.6] {
        let p: Vec<Vec3> = (0..=8).map(|i| { let g = (i as f32 / 8.0 - 0.5) * 3.3; v(g.sin() * 5.0, y, -g.cos() * 5.4 + 0.2) }).collect();
        for w in p.windows(2) { k.plate((w[0] + w[1]) * 0.5, Vec3::new(0.16 * u, 0.95 * u, w[0].distance(w[1]) * 1.06), Quat::from_rotation_arc(Vec3::Z, (w[1] - w[0]).normalize_or(Vec3::Z)), Dab::Trim, on); }
    }
    // ---- a basket at either side, with a lid and two straps
    for side in [-1.0f32, 1.0] {
        if !there(k, 10 + side as i64, 0.35) { continue }
        set(k, v(side * 6.9, 27.7, -0.6), rx(90.0) * ry(0.0), |k| {
            // (stood on its own feet, as it was packed: up is up)
            let (x0, tilt) = (0.0, rz(-side * 3.0));
            set(k, d(x0, 0.0, 0.0), tilt, |k| {
                wall(k, BASKET, &cuts(u, [[0.0, 3.6, 1.7, 4.4, 4.4, 0.4], [0.9, 3.2, 1.95, 4.8, 4.8, 0.5], [8.6, -4.0, 1.65, 4.2, 4.2, 0.5], [9.9, -4.4, 1.4, 3.8, 3.8, 0.4]]), [Some(Dab::Own), Some(Dab::Trim)], on);
                k.block(d(0.0, 3.75, 0.0), d(4.3, 0.5, 10.0), no, 0.18 * u, Dab::Trim, on);
                for z in [-2.4f32, 2.4] {
                    k.plate(d(side * 1.02, 1.0, z) + d(side * 0.98, 0.0, 0.0), d(0.16, 6.4, 0.8), rz(side * 2.4), Dab::Trim, on);
                    k.plate(d(0.0, 4.06, z), d(4.0, 0.16, 0.8), no, Dab::Trim, on);
                    k.block(d(side * 2.14, 1.6, z), d(0.24, 0.9, 1.1), rz(side * 2.4), 0.06 * u, Dab::Glass, on);
                }
            });
        });
    }
    // ---- the canvas, rolled, across the two crosses, and strapped to them
    set(k, v(0.0, 27.7, 7.3), rz(90.0), |k| {
        spun(k, Vec3::ZERO, no, ROLL, &[(6.4 * u, 0.5 * u), (6.35 * u, 1.85 * u), (6.1 * u, 2.0 * u), (-6.1 * u, 2.05 * u), (-6.35 * u, 1.85 * u), (-6.4 * u, 0.5 * u)], 10, on);
        for y in [-3.4f32, 3.4] { k.hub(d(0.0, y, 0.0), Vec3::Y, 2.16 * u, 0.7 * u, 10, Dab::Trim, Dab::Trim, on); k.block(d(-2.2, y, 0.3), d(0.24, 1.0, 1.0), no, 0.06 * u, Dab::Glass, on); }
    });
    // ---- water, in two cans, behind; and a mug, that is the only thing on it that is its own
    for (i, x) in [-2.05f32, 2.05].into_iter().enumerate() {
        if !there(k, 14 + i as i64, 0.6) { continue }
        set(k, v(x, 20.4, 3.6), rx(90.0), |k| {
            wall(k, JERRY, &cuts(u, [[0.0, 6.4, 1.4, 0.7, 0.7, 0.3], [0.8, 6.0, 1.85, 1.0, 1.0, 0.35], [9.0, 0.6, 1.85, 1.0, 1.0, 0.35], [9.9, 0.2, 1.6, 0.8, 0.8, 0.3]]), [Some(Dab::Second), Some(Dab::SecondDark)], on);
            for z in [-0.4f32, 0.4] { k.hose(&[d(-1.1, 6.2, z), d(-0.9, 7.0, z), d(0.6, 7.0, z), d(0.8, 6.2, z)], 0.16 * u, Dab::JointDark, &|_| on); }
            k.hub(d(1.35, 6.6, 0.0), Vec3::new(0.35, 1.0, 0.0), 0.5 * u, 0.7 * u, 8, Dab::JointDark, Dab::Joint, on);
        });
    }
    if there(k, 17, 0.9) {
        let c = v(-4.6, 21.0, 1.7);
        k.rod(c + d(0.0, 0.0, 1.4), c + d(0.0, 0.0, 0.5), 0.10 * u, Dab::Joint, on);
        k.lathe(c, rx(68.0), &[(0.9 * u, 0.80 * u), (0.8 * u, 0.86 * u), (-0.8 * u, 0.70 * u)], 8, Dab::Second, on);
        hoop(k, c + d(-0.95, 0.0, 0.0), Vec3::Y, 0.52 * u, 0.16 * u, 0.2 * u, 8, Dab::Second, on);
    }
    // ---- a tail of rope
    let p = [v(0.0, 18.4, 2.6), v(0.2, 16.2, 3.6), v(0.4, 14.6, 2.0), v(0.3, 14.2, -1.6), v(0.6, 14.0, -4.4)];
    k.hose(&p, 0.34 * u, Dab::Own, &|_| on);
    k.lathe(p[4] + d(0.0, 0.0, 0.2), rx(90.0), &[(0.6 * u, 0.45 * u), (0.3 * u, 0.7 * u), (-1.6 * u, 0.9 * u), (-2.0 * u, 0.5 * u)], 7, Dab::Own, on);
    // ---- the neck: canvas in folds, a collar stuffed with straw, a bell; and a mane that is a brush
    let (low, high) = (36.0 * u + y0, k.s.chin);
    let w = nape(B::Chest, low - 0.6 * u, low + 3.4 * u);
    let top = Vec3::new(0.0, high + 0.3 * u, 0.5 * u);
    let base = v(0.0, 35.6, 0.4);
    k.bellows(top, base, 2.0 * u, 0.26 * u, 7, &|t| w(top.y + (base.y - top.y) * t));
    let n = 7;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = base.lerp(top, t) + d(0.0, 0.0, 2.3);
        k.wedge(c, d(0.75, (top.y - base.y) / u / n as f32 * 0.92, 1.9 - 0.4 * t), no, Vec2::new(1.0, 1.0), if i % 2 == 0 { Dab::Black } else { Dab::Rubber }, w(c.y));
    }
    let c = v(0.0, 37.2, 0.3);
    let q = rx(-14.0);
    for i in 0..12 {
        let g = (i as f32 + 0.5) / 12.0 * TAU;
        let r = 3.05 + 0.55 * g.cos().max(0.0) * 0.4;
        k.block(c + q * d(g.sin() * r, 0.0, -g.cos() * r), d(1.75, 1.5, 1.45), q * Quat::from_rotation_y(-g), 0.42 * u, Dab::Trim, w(c.y));
    }
    let b = c + q * d(0.0, -0.4, -4.3);
    k.block(b + d(0.0, 0.5, 0.2), d(0.5, 0.9, 0.4), no, 0.08 * u, Dab::Black, w(c.y));
    // (it hangs down out of its chest when it is at work, and so it is drawn hanging forward)
    k.lathe(b + d(0.0, 0.1, -0.5), rx(90.0), &[(0.6 * u, 0.35 * u), (0.4 * u, 0.7 * u), (-0.5 * u, 0.85 * u), (-1.0 * u, 1.2 * u)], 8, Dab::Glass, w(c.y));
    k.ball(b + d(0.0, 0.1, -1.6), Vec3::splat(0.32 * u), Dab::JointDark, w(c.y));
    // its own leading-rope, coiled, on a hook where anybody could reach it
    for i in 0..3 {
        let c = v(4.9 + 0.25 * i as f32, 34.6, 2.4 - 0.15 * i as f32);
        wire(k, &(0..11).map(|j| { let g = j as f32 / 11.0 * TAU; c + d(0.12 * g.sin(), g.sin() * 1.1, g.cos() * 1.75) }).collect::<Vec<_>>(), 0.20 * u, true, Dab::Second, &|_| on);
    }
    k.hub(v(4.8, 34.6, 4.1), Vec3::X, 0.3 * u, 1.4 * u, 6, Dab::Joint, Dab::Joint, on);
    scruff(k, 1.4 * u);
}

/// A leg, before or behind: brown tube, brass where it bends, a leather boot, and iron at the end of it.
fn burro_leg(k: &mut Kit) {
    let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let hoof = |k: &mut Kit, c: Vec3, w: W| {
        k.hull(c, no, &[[2.3, 0.85, 0.95, 0.0, 0.1], [0.55, 1.25, 1.45, 0.0, -0.15]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Black, &|_| w);
        k.hull(c, no, &[[0.55, 1.35, 1.55, 0.0, -0.15], [0.0, 1.35, 1.55, 0.0, -0.15]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Bone, &|_| w);
        k.hull(c, no, &[[3.1, 0.95, 1.05, 0.0, 0.1], [2.8, 1.15, 1.25, 0.0, 0.1], [2.2, 1.05, 1.15, 0.0, 0.1]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Trim, &|_| w);
    };
    if k.seat.arm() {
        let a = k.arm();
        let [_, up, fo, ha, ..] = a.upper;
        k.lathe(a.shoulder, rz(-90.0 * side), &[(0.9 * u, 1.3 * u), (0.6 * u, 2.0 * u), (-0.8 * u, 2.1 * u)], 10, Dab::Shell, W::one(up));
        k.bolt(a.shoulder + d(side * 0.95, 0.0, 0.0), Vec3::X * side, 0.55 * u, Dab::Glass, W::one(up));
        let long = a.shoulder.y - a.elbow.y;
        k.hull(a.elbow, no, &[[long * 0.92 / u, 1.15, 1.6, 0.0, 0.0], [long * 0.5 / u, 1.15, 1.35, 0.0, 0.0], [0.5, 0.8, 0.95, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| W::one(up));
        k.knuckle(a.elbow, Vec3::X, 1.05 * u, 2.2 * u, W::one(fo));
        let fore = a.elbow.y - a.wrist.y;
        k.cone(a.elbow - d(0.0, 0.6, 0.0), a.wrist, 0.66 * u, 0.56 * u, 8, Dab::Shell, Dab::Shell, W::one(fo));
        k.piston(a.elbow + d(0.0, -0.4, 1.0), a.wrist + d(0.0, 0.3, 0.75), 0.26 * u, W::one(fo), W::one(fo));
        k.lathe(a.wrist, no, &[(fore * 0.46, 0.80 * u), (fore * 0.40, 1.0 * u), (fore * 0.10, 0.95 * u), (0.2 * u, 0.80 * u)], 8, Dab::Trim, W::one(fo));
        for t in [0.34f32, 0.18] { k.collar(a.wrist + Vec3::Y * fore * t, Vec3::Y, 1.08 * u, 0.3 * u, Dab::Glass, W::one(fo)); }
        k.hub(a.wrist, Vec3::X, 0.80 * u, 1.7 * u, 8, Dab::JointDark, Dab::Glass, W::one(ha));
        k.cone(a.wrist, a.wrist - Vec3::Y * (a.hand - 2.6 * u), 0.62 * u, 0.80 * u, 8, Dab::Shell, Dab::Shell, W::one(ha));
        hoof(k, a.wrist - Vec3::Y * a.hand, W::one(ha));
    } else {
        let l = k.leg();
        let [th, sh, ft, _] = l.bones;
        let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
        let (hip, knee, hock) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
        let sole = Vec3::new(k.s.leg(side, 26.0).cx, l.sole, 0.0);
        k.lathe(hip + d(side * 0.3, 0.0, 0.0), rz(-90.0 * side), &[(0.9 * u, 1.5 * u), (0.6 * u, 2.3 * u), (-0.8 * u, 2.4 * u)], 10, Dab::Shell, W::one(th));
        k.bolt(hip + d(side * 1.25, 0.0, 0.0), Vec3::X * side, 0.55 * u, Dab::Glass, W::one(th));
        let long = hip.y - knee.y;
        k.hull(knee, no, &[[long * 0.90 / u, 1.15, 1.9, 0.0, 0.2], [long * 0.55 / u, 1.2, 1.7, 0.0, 0.1], [0.5, 0.85, 1.0, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| W::one(th));
        k.knuckle(knee, Vec3::X, 1.0 * u, 2.2 * u, W::one(sh));
        k.cone(knee - d(0.0, 0.6, 0.0), hock, 0.74 * u, 0.60 * u, 8, Dab::Shell, Dab::Shell, W::one(sh));
        k.piston(knee + d(0.0, -0.4, 1.1), hock + d(0.0, 0.3, 0.95), 0.26 * u, W::one(sh), W::one(sh));
        k.hub(hock, Vec3::X, 0.92 * u, 1.7 * u, 8, Dab::JointDark, Dab::Glass, W::one(ft));
        let post = hock.y - l.sole;
        k.lathe(sole, no, &[(post * 0.92, 0.70 * u), (post * 0.84, 0.95 * u), (post * 0.60, 0.92 * u), (post * 0.52, 0.72 * u)], 8, Dab::Trim, W::one(ft));
        hoof(k, sole, W::one(ft));
    }
}

/// A long face, two loops of wire on porcelain, and a dial between the eyes where some of them have a star.
fn burro_head(k: &mut Kit) {
    let u = unit(k, 11.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.5 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    gimbal(k, 1.7 * u, Dab::Trim);
    if shell::open(&k.l) {
        k.block(v(0.0, 6.0, 0.3), d(5.2, 5.0, 4.2), no, 0.5 * u, Dab::Black, h);
        for (i, x) in [-1.4f32, 0.3, 1.5].into_iter().enumerate() {
            k.hub(v(x, 5.6 + 0.7 * i as f32, 1.8), Vec3::Y, 0.55 * u, 2.2 * u, 8, Dab::Glow, Dab::Joint, h);
            k.cable(&[v(x, 8.0, -0.4), v(x * 1.5, 7.4, 2.2), v(x * 0.8, 4.4, 2.9), v(x * 0.4, 1.6, 1.4)], 0.18 * u, i, &|_| h);
        }
    }
    // the back of the skull, round; then all of the front of it one long slope, and a pale nose at the end of that
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, SKULL9, &[cut(0.0, 10.6, 2.6, 0.6, 2.2, 0.8), cut(1.2, 9.9, 3.5, 1.6, 3.2, 1.1), cut(4.2, 7.0, 3.8, 2.4, 3.6, 1.2), cut(7.0, 3.8, 3.3, 2.4, 3.2, 1.1), cut(8.9, 1.6, 2.2, 1.4, 2.4, 0.8)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    let face = [v(3.7, 10.1, -1.75), v(-3.7, 10.1, -1.75), v(-3.15, 4.6, -3.7), v(3.15, 4.6, -3.7)];
    k.hull(v(0.0, 7.35, -2.55), rx(19.5) * rx(90.0), &[[0.7, 3.7, 3.0, 0.0, 0.0], [-0.02, 3.75, 3.0, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.30, Dab::Shell, &|_| h);
    k.screen(face.map(|p| p + d(0.0, 0.05, -0.14)), [0.0, 1.0], [0.0, 0.62]);
    k.hull(v(0.0, 4.4, -2.4), rx(-118.0), &[[6.2, 1.95, 1.85, 0.0, 0.0], [3.4, 2.05, 1.75, 0.0, 0.0], [0.0, 2.75, 2.0, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| h);
    let q = rx(-14.0);
    let nose = v(0.0, 1.75, -8.0);
    k.hull(nose, q * rx(-90.0), &[[1.45, 2.05, 1.65, 0.0, 0.0], [0.9, 2.45, 2.0, 0.0, 0.0], [-1.2, 2.35, 1.95, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.38, Dab::Second, &|_| h);
    let p = |x: f32, y: f32| nose + q * d(x, y, -1.50);
    k.screen([p(2.1, 1.7), p(-2.1, 1.7), p(-2.1, -1.7), p(2.1, -1.7)], [0.10, 0.90], [0.64, 1.0]);
    // the harness: a band round the nose, one up each cheek, one over the brow, and rings for a rope to go through
    let (nq, nc) = (rx(-28.0), v(0.0, 3.35, -5.3));
    for side in [-1.0f32, 1.0] {
        strap(k, nc + nq * d(side * 2.42, -1.95, 0.0), nc + nq * d(side * 2.42, 1.95, 0.0), Vec3::X * side, 0.8 * u, 0.22 * u, Dab::Trim, h);
        strap(k, nc + nq * d(-2.45, side * 1.98, 0.0), nc + nq * d(2.45, side * 1.98, 0.0), nq * Vec3::Y * side, 0.8 * u, 0.22 * u, Dab::Trim, h);
        let (p, q) = (nc + d(side * 2.5, 0.3, 0.3), v(side * 3.95, 6.6, 0.4));
        strap(k, p, q, Vec3::new(side, 0.0, -0.25), 0.8 * u, 0.22 * u, Dab::Trim, h);
        strap(k, q, v(side * 3.62, 9.7, 0.7), Vec3::X * side, 0.7 * u, 0.22 * u, Dab::Trim, h);
        for c in [p, q] { k.hub(c, Vec3::X, 0.72 * u, 0.34 * u, 8, Dab::Glass, Dab::Glass, h); }
        hoop(k, nc + d(side * 2.75, -1.3, 0.2), Vec3::X, 0.72 * u, 0.18 * u, 0.22 * u, 8, Dab::Glass, h);
        // the ears
        k.lathe(v(side * 2.35, 10.2, 0.6), rz(-side * 14.0), &[(1.3 * u, 0.42 * u), (1.1 * u, 0.62 * u), (0.8 * u, 0.42 * u), (0.6 * u, 0.70 * u), (0.0, 0.85 * u)], 8, Dab::Second, h);
        let ear = [if side > 0.0 { B::LockR1 } else { B::LockL1 }, B::Head];
        let base = v(side * 2.65, 11.4, 0.6);
        let lean = rz(-side * if side > 0.0 { 13.0 } else { 24.0 }) * rx(if side > 0.0 { 6.0 } else { 16.0 });
        let long = 8.6;
        let loop_ = |g: f32| { let (s, c) = (g.sin(), g.cos()); base + lean * d(s * 1.35 * (1.0 - 0.35 * c) * (0.6 + 0.4 * (1.0 - c)), (1.0 - c) * 0.5 * long, -0.35 * s.abs()) };
        // (they give a little, as hair does, but they are wire)
        let sway = |p: Vec3| W::mix(ear[1], ear[0], 0.34 * ((p.y - base.y) / (long * u)).clamp(0.0, 1.0));
        let pts: Vec<Vec3> = (0..18).map(|i| loop_(i as f32 / 18.0 * TAU)).collect();
        for i in 0..18 { let (a, b) = (pts[i], pts[(i + 1) % 18]); wire(k, &[a, b], 0.20 * u, false, Dab::Joint, &|t| sway(a.lerp(b, t))); }
        for t in [0.22f32, 0.40, 0.58, 0.76] {
            if !there(k, 40 + (t * 10.0) as i64 + if side > 0.0 { 10 } else { 0 }, 0.9) { continue }
            let g = (1.0 - 2.0 * t).acos();
            let (a, b) = (loop_(g), loop_(TAU - g));
            wire(k, &[a, b], 0.09 * u, false, Dab::JointDark, &|t| sway(a.lerp(b, t)));
        }
        wire(k, &[base, loop_(TAU * 0.5)], 0.11 * u, false, Dab::JointDark, &|t| W::mix(ear[1], ear[0], 0.34 * t));
    }
    // a forelock, of the same brush as the mane
    for i in 0..3 { k.wedge(v(-0.9 + 0.9 * i as f32, 10.6, -1.5 - 0.15 * (i % 2) as f32), d(0.8, 1.9 - 0.4 * (i % 2) as f32, 0.7), rx(-24.0) * rz(-8.0 + 8.0 * i as f32), Vec2::new(0.6, 0.6), if i == 1 { Dab::Rubber } else { Dab::Black }, h); }
}
const SKULL9: Skin = Skin { x: 0, y: 46, front: 12, side: 12, rows: 9 };

fn burro_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let ink = |h: u32, s: Stuff| Ink::new(Rgb::hex(h), s);
    let n = |x: i32, y: i32, k: i64| hash01(q.seed ^ 0xB0A5, &[x as i64, y as i64, k]);
    match seat {
        Seat::Head => {
            plot(c, q, SKULL9, 0.3, &|o| Some(Ink::new(t.shell, Stuff::Enamel).seam((o.y - 4.2).abs() + 0.4)));
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, BARREL, 0.4, &|o| {
                // brown above, pale below, as they are; and a cross along the back, as they have
                let i = if o.face == 0 { Ink::new(t.second, Stuff::Enamel) } else if o.face == 2 && o.x.abs() < 0.8 || o.face != 0 && (1.6..2.6).contains(&o.y) { Ink::new(t.shell.scale(0.55), Stuff::Enamel) } else { Ink::new(t.shell, Stuff::Enamel) };
                Some(i.seam((o.y - 5.0).abs() + 0.4))
            });
            // wicker: over one and under the next
            plot(c, q, BASKET, 0.5, &|o| {
                let (a, b) = (o.gx.div_euclid(3), o.py.div_euclid(2));
                let up = if (a + b) % 2 == 0 { 0.7 } else { -0.9 } + if o.gx.rem_euclid(3) == 2 { -1.0 } else { 0.0 } + (n(a, b, 1) - 0.5) * 1.2;
                let i = ink(0xB08A52, Stuff::Cloth).lit(up);
                Some(if (3.6..4.6).contains(&o.y) { Ink { c: Rgb::hex(0x7E4A2E), ..i } } else { i })
            });
            // canvas; its ends show how often it has been rolled up
            plot(c, q, ROLL, 0.4, &|o| {
                let end = o.y < 1.3 || o.y > 12.7;
                let i = ink(0x5E6A42, Stuff::Cloth);
                Some(if end { i.lit(if o.py % 2 == 0 { -1.4 } else { 0.4 }) } else if o.gx == 9 { i.lit(-1.6) } else { i.lit((n(o.gx / 2, o.py / 5, 2) - 0.5) * 1.2) })
            });
            plot(c, q, JERRY, 0.6, &|o| {
                // pressed with a cross, so that it can bulge; and what is in it, in white
                let i = ink(0x33597E, Stuff::Enamel);
                if o.face % 2 == 0 && o.says("H2O", 0.0, 6.2) { return Some(ink(0xE4E0D4, Stuff::Enamel)) }
                let x = (o.x.abs() * 1.2 - (o.y - 4.0).abs() * 0.9).abs();
                Some(if o.face % 2 == 0 && x < 0.34 && (2.0..6.0).contains(&o.y) { i.lit(-1.5) } else { i }.seam((o.y - 0.8).abs() + 0.4))
            });
            scene(c, q, RUG, 0.4, &|x, y| {
                let bar = [0xA83E2A, 0xA83E2A, 0xD0A24A, 0x3E2E28, 0xD8C8A0, 0x3E2E28, 0xD0A24A, 0xA83E2A][(y.div_euclid(2) % 8) as usize];
                let i = ink(bar, Stuff::Cloth);
                Some(if y.div_euclid(2) % 8 == 4 && (x / 2) % 3 == 1 { ink(0x2E5A62, Stuff::Cloth) } else { i.lit(if x % 2 == 0 { 0.3 } else { -0.3 }) })
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xB09060));
        }
        _ => q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xB09060)),
    }
    // (straps are leather, wherever they are)
    let (x, y) = bank(seat);
    swatch(c, q, (x + 40, y), Ink::new(t.trim, Stuff::Cloth));
    // (and there is nothing about it that is made of glass; it has brass instead)
    swatch(c, q, (x + 32, y + 8), Ink::new(Rgb::hex(0xC29A48), Stuff::Metal));
}

/// Two dark eyes in pale rings, with lids that are never quite up. It is not asleep; it is waiting until one has finished.
fn burro_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    visage::ground(&mut c, m, t.shell, 0.022);
    let pale = t.second;
    // ---- down the front of it, and round the eyes, it is the colour of oatmeal
    all(|x, y, fx, fy| {
        if y >= 32 { c.set(x, y, pale.scale(1.02 - 0.16 * ((fx - 26.0).abs() / 26.0).powi(3) - if y == 32 { 0.12 } else { 0.0 })); return }
        for s in [-1.0f32, 1.0] {
            let e = visage::oval(fx - 26.0 - s * 15.2, fy - 17.6, 11.4, 11.8, 2.2);
            if e < 1.0 { c.set(x, y, if e > 0.88 && (x + y) % 2 == 0 { pale.lerp(t.shell, 0.5) } else { pale }) }
        }
    });
    let glow = t.glow;
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 15.2;
        let (cx, cy) = (home + d.gaze[0] * 2.4, 17.6 - d.gaze[1] * 2.2);
        // (as far open as it cares to have them)
        let lid = if m.on { (d.lid[i] * 0.70 + if d.lid[i] > 1.02 { 0.42 } else { 0.0 }).min(1.15) } else { 0.10 };
        for y in 5..31 {
            for x in (home - 10.0) as i32..(home + 10.0) as i32 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = visage::oval(fx - home, fy - 17.6, 8.6, 9.6, 2.2);
                if e > 1.0 { continue }
                let u = (fx - home) / 8.6;
                let inn = -u * out;
                let top = 8.0 + 18.6 * (1.0 - lid) + 1.8 * u * u + d.slant * inn * 4.6 - d.brow * 1.6;
                let low = 27.4 - d.squint * 6.5 - if d.merry { 9.0 - 8.0 * u * u } else { d.smile.max(0.0) * 2.6 };
                let top = if d.merry { 15.0 + 4.0 * u * u } else { top };
                if fy < top || fy > low {
                    let k = top - fy;
                    let col = t.shell.scale(0.92);
                    // the crease in the lid, and at the edge of it the lashes, which are bristle
                    c.set(x, y, if fy > low { pale.scale(0.88) } else if k < 1.3 { Rgb::hex(0x1E1814) } else if (3.6..4.8).contains(&k) { col.scale(0.74) } else { col });
                    continue;
                }
                let p = (fx - cx).hypot((fy - cy) * 0.94);
                let slot = visage::oval(fx - cx, fy - cy, 3.6 + 1.6 * d.pupil, 1.5 + 1.2 * d.pupil, 2.6);
                // brown, and very deep; what light there is in it lies along the bottom
                let v = ((fy - 9.0) / 18.0).clamp(0.0, 1.0);
                let mut col = Rgb::hex(0x2A170E).lerp(Rgb::hex(0x6E3E1C), v * v * 0.9);
                let mut live = false;
                if m.on && (5.0..7.4).contains(&p) && fy > cy { col = glow.scale((0.30 + 0.70 * d.power) * (0.70 + 0.05 * p)); live = true }
                if slot < 1.0 { col = Rgb::hex(0x0C0806); live = false }
                if m.on && (fx - cx + 2.8).hypot(fy - cy + 3.2) < 1.7 { col = Rgb::hex(0xFFF6E4); live = true }
                if m.on && (fx - cx - 2.6).hypot(fy - cy - 3.4) < 0.9 { col = Rgb::hex(0xF0D8B0) }
                if e > 0.90 { col = col.scale(0.55); live = false }
                if live { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
            }
        }
        // lashes, past the edge of it
        if !d.merry && lid > 0.05 {
            let y = (8.0 + 18.6 * (1.0 - lid) + 1.8 - d.slant * 4.0 * 1.0 - d.brow * 1.6).round() as i32;
            for j in 0..3 { let x = (home + out * (8.4 + j as f32)).floor() as i32; c.set(x, y + j / 2, Rgb::hex(0x1E1814)); }
        }
    }
    // ---- the dial: a wheel of figures behind glass, lit, and it is always tuned to something
    let (dx, dy, dr) = (26.0f32, 7.6f32, 5.8f32);
    let tone = (0.5 + d.smile * 0.36 - d.slant.max(0.0) * 0.3).clamp(0.06, 0.94);
    all(|x, y, fx, fy| {
        let r = (fx - dx).hypot(fy - dy) / dr;
        if r > 1.0 { return }
        let a = ((fx - dx).atan2(dy - fy) / TAU + 0.5).rem_euclid(1.0);
        if r > 0.80 { c.set(x, y, t.joint.scale(if fy < dy { 1.0 } else { 0.62 })); return }
        let hand = (a - (0.14 + 0.72 * tone)).abs() * r * 5.8 < 0.17;
        let tick = r > 0.52 && ((a * 16.0) as i32) % 2 == 0;
        let col = if hand { Rgb::hex(0x5A1E10) } else if tick { Rgb::hex(0x7A4A1C) } else { glow.mix(Rgb::hex(0xFFE8B0), 0.55) };
        if d.power > 0.0 { lit(&mut c, x, y, col.scale(0.30 + 0.70 * d.power)) } else { c.set(x, y, Rgb::hex(if hand || tick { 0x3A342C } else { 0x8A8472 })) }
    });
    // ---- the end of its nose
    for s in [-1.0f32, 1.0] {
        let flare = 1.0 + 0.35 * d.slant.max(0.0) + 0.25 * (d.lid[0] - 1.0).max(0.0) * 4.0;
        all(|x, y, fx, fy| {
            let e = visage::oval(fx - 26.0 - s * 9.5 - s * (fy - 38.0) * 0.35, fy - 38.6, 3.1 * flare, 2.3 * flare, 2.0);
            if y > 33 && e < 1.0 { c.set(x, y, Rgb::hex(0x2A1C16)) } else if y > 33 && e < 1.5 { c.over(x, y, Rgb::hex(0xB49A84), 0.6) }
        });
    }
    let half = 12.5 + 2.0 * d.wide;
    for x in (26.0 - half) as i32..(26.0 + half) as i32 {
        let v = (x as f32 + 0.5 - 26.0) / half;
        let y = 45.6 + d.smile * 4.2 * (0.45 - v * v);
        let open = (1.0 - v * v).max(0.0).sqrt() * d.open * 3.4;
        let (a, b) = ((y - open * 0.5).round() as i32, (y + open).round() as i32);
        for yy in a..=b { c.set(x, yy, Rgb::hex(0x2A1A16)) }
        // (large, square and yellow, and only when it cannot be helped)
        if d.teeth || open > 1.6 { for yy in a..=(a + if d.teeth { 2 } else { 1 }) { c.set(x, yy, if x % 4 == 0 { Rgb::hex(0x8A7248) } else { Rgb::hex(0xDCCB98) }) } if d.teeth { c.set(x, a + 3, Rgb::hex(0x2A1A16)) } }
        c.over(x, b + 1 + d.teeth as i32 * 3, Rgb::hex(0xA88E78), 0.55);
    }
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 14 } else { 37 };
            for y in 27..32 { c.over(x, y, Rgb::hex(0x9AD0E0), 0.75); c.over(x + 1, y, Rgb::hex(0xDCF4FA), 0.6) }
            let q = 24 + ((st.clock * 0.45 + i as f32 * 0.4).fract() * 7.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { if q + dy < 32 { c.set(x + dx, q + dy, Rgb::hex(0xE4FAFF)) } }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ---------------------------------------------------------------- 10 Pathlight, whom everybody calls Lantern
// Cast iron, from the time when the bar under a street lamp was for the lamplighter's ladder. There is a ring on the post
// at the height of a hand. What burns in it is who it is.
const PATHL: f32 = 51.0;
static PATHL_CAST: Mould = { const G: f32 = 53.0 / PATHL; Mould {
    torso: &[[0.0, 1.2 * G, 1.2 * G, 1.2 * G], [16.0, 1.4 * G, 1.4 * G, 1.4 * G], [18.0, 3.6 * G, 3.6 * G, 3.6 * G], [20.0, 4.4 * G, 4.4 * G, 4.4 * G]], arm: &[[0.0, 1.0 * G, 1.0 * G], [20.0, 0.8 * G, 0.8 * G]],
    leg: &[[0.0, 0.7 * G, 2.9 * G, 2.9 * G, 5.1 * G], [24.0, 0.7 * G, 2.9 * G, 2.9 * G, 5.1 * G], [26.0, 0.5 * G, 1.4 * G, 1.4 * G, 0.4 * G]],
    head: [10.6 * G, 14.0 * G, 10.6 * G], shoulder: 35.4 * G, hip: 4.0 * G, crotch: 2.0 * G, knee: 2.9 * G, ankle: 4.667 * G, joint: 1.7 * G, elbow: 9.6 * G, wrist: 16.0 * G, hand: 3.6 * G, reach: 5.6 * G, foot: [11.9 * G, 1.0 * G], neck: 0.9 * G,
} };
const PLINTH: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 8 };
const SHAFT: Skin = Skin { x: 0, y: 8, front: 4, side: 4, rows: 12 };
const ENAMEL: (i32, i32, i32, i32) = (68, 25, 10, 7);
const PANES: Skin = Skin { x: 0, y: 46, front: 12, side: 12, rows: 8 };
const ROOF: Skin = Skin { x: 0, y: 54, front: 12, side: 12, rows: 5 };

fn light(k: &mut Kit) {
    match k.seat { Seat::Head => light_head(k), Seat::Torso => light_body(k), _ => stock(k) }
}
/// A moth, at `c`, its head toward `up` and its back to `out`, with its wings so far open: it has come for the light, and
/// has no other business here.
fn moth(k: &mut Kit, c: Vec3, up: Vec3, out: Vec3, long: f32, open: f32, w: W) {
    let q = facing(up, out);
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z) * long;
    let (a, b) = (k.dab(Dab::Second), k.dab(Dab::SecondDark));
    for s in [-1.0f32, 1.0] {
        let (sn, cs) = (open.sin(), open.cos());
        let at = |x: f32, y: f32| p(s * x * cs, y, -x * sn - 0.04);
        k.flat([at(0.04, 0.30), at(0.04, -0.12), at(0.62, -0.06), at(0.74, 0.40)], [a + Vec2::new(0.5, 0.5), a + Vec2::new(0.5, 4.0), a + Vec2::new(5.0, 4.0), a + Vec2::new(6.0, 0.5)], q * Vec3::NEG_Z, w, WHITE);
        k.flat([at(0.04, -0.10), at(0.04, -0.44), at(0.34, -0.58), at(0.52, -0.08)], [b + Vec2::new(0.5, 0.5), b + Vec2::new(0.5, 4.0), b + Vec2::new(3.0, 5.0), b + Vec2::new(5.0, 0.5)], q * Vec3::NEG_Z, w, WHITE);
        k.plate(p(s * 0.42 * cs, 0.17, -0.42 * sn - 0.07), Vec3::new(0.13, 0.13, 0.03) * long, q, Dab::Black, w);
        wire(k, &[p(s * 0.03, 0.40, -0.06), p(s * 0.20, 0.66, -0.14)], 0.022 * long, false, Dab::Black, &|_| w);
    }
    k.block(p(0.0, 0.02, -0.07), Vec3::new(0.13, 0.80, 0.14) * long, q, 0.05 * long, Dab::Bone, w);
}
fn light_body(k: &mut Kit) {
    let u = unit(k, PATHL);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    // ---- two wheels off a perambulator's grandmother, a castor before and a castor behind
    for side in [-1.0f32, 1.0] {
        spoked(k, v(side * 5.1, 2.9, 0.0), side, 2.9 * u, 0.62 * u, 8, 0.10, [Dab::Shell, Dab::Shell, Dab::Trim], W::one(B::leg(side)[1]));
    }
    let level = W::one(B::ThighR);
    k.rod(v(-5.1, 2.9, 0.0), v(5.1, 2.9, 0.0), 0.42 * u, Dab::JointDark, level);
    for (z, w) in [(-5.0f32, W::one(B::ToeR)), (5.0, level)] {
        k.hub(v(0.0, 1.4, z), Vec3::X, 1.38 * u, 0.8 * u, 12, Dab::Rubber, Dab::ShellDark, w);
        k.hub(v(0.0, 1.4, z), Vec3::X, 0.62 * u, 0.98 * u, 8, Dab::Trim, Dab::Trim, w);
        for s in [-1.0f32, 1.0] { k.plate(v(s * 0.62, 2.2, z * 0.98), v(0.22, 2.2, 0.9), no, Dab::Shell, level); }
        k.hub(v(0.0, 3.4, z * 0.96), Vec3::Y, 0.9 * u, 0.5 * u, 8, Dab::Shell, Dab::ShellDark, level);
    }
    // ---- the foot of it: eight-sided, in three steps, with a little door that nobody has the key to
    if shell::open(&k.l) {
        guts(k, v(0.0, 6.4, 0.0), v(4.6, 3.6, 4.6), on);
        k.rod(v(0.0, 8.0, 0.0), v(0.0, 34.0, 0.0), 0.5 * u, Dab::Rust, on);
        for i in 0..2 { let s = if i == 0 { 0.5 } else { -0.5 }; k.cable(&[v(s, 8.0, 0.3), v(-s, 16.0, 0.4), v(s, 25.0, -0.3), v(-s, 33.0, 0.2)], 0.18 * u, i, &|_| on); }
    }
    let turn = ry(22.5);
    spun(k, Vec3::ZERO, turn, PLINTH, &r(&[(10.6, 1.9), (10.2, 2.3), (8.9, 2.6), (8.5, 3.7), (5.2, 4.1), (4.7, 5.0), (3.4, 5.2), (3.0, 4.6)]), 8, on);
    k.lathe(v(0.0, 3.05, 0.0), turn, &r(&[(0.0, 4.5), (-0.3, 3.8)]), 8, Dab::ShellDark, on);
    k.block(v(0.0, 6.8, -3.62), v(1.9, 2.5, 0.3), rx(7.0), 0.1 * u, Dab::ShellDark, on);
    k.hub(v(0.55, 6.8, -3.82), Vec3::NEG_Z, 0.26 * u, 0.2 * u, 6, Dab::Trim, Dab::Black, on);
    // ---- the post, fluted, with rings on it, and leaves where it comes out of its foot
    let (ch, sp) = (W::one(B::Chest), W::one(B::Spine));
    spun(k, Vec3::ZERO, turn, SHAFT, &r(&[(34.6, 0.86), (22.0, 1.06), (10.5, 1.34)]), 8, sp);
    k.lathe(v(0.0, 10.9, 0.0), turn, &r(&[(0.9, 1.35), (0.5, 1.9), (0.0, 2.0), (-0.5, 1.7)]), 8, Dab::Shell, on);
    for i in 0..8 { let g = i as f32 / 8.0 * TAU; let o = Vec3::new(g.sin(), 0.0, g.cos()); leaf(k, v(0.0, 11.5, 0.0) + o * 1.30 * u, Vec3::Y + o * 0.16, o, 3.0 * u, Dab::ShellLight, on); }
    for (y, r0) in [(22.0f32, 1.45f32), (31.6, 1.25)] { k.lathe(v(0.0, y, 0.0), turn, &r(&[(0.55, r0 * 0.8), (0.25, r0), (-0.25, r0), (-0.55, r0 * 0.8)]), 8, Dab::Shell, sp); }
    k.lathe(v(0.0, 34.6, 0.0), turn, &r(&[(1.0, 0.9), (0.7, 1.4), (0.2, 1.7), (-0.4, 1.0)]), 8, Dab::Shell, ch);
    // ---- its number, in blue enamel, as they all had
    board(k, v(0.0, 25.2, -1.24), Vec3::NEG_X, Vec3::Y, Vec2::new(3.8, 2.7) * u, 0.24 * u, ENAMEL, Dab::Joint, sp);
    // ---- the ring to hold on to, on a bracket at the side of the post that is toward the wall
    if there(k, 7, 0.4) {
        k.block(v(1.55, 20.6, 0.0), v(1.5, 0.7, 0.8), no, 0.14 * u, Dab::Trim, sp);
        k.hub(v(2.3, 20.6, 0.0), Vec3::X, 0.5 * u, 0.5 * u, 8, Dab::Trim, Dab::Trim, sp);
        // (worn thin on one side, and that is not a thing a works does)
        let n = 14;
        for i in 0..n {
            let g = |i: usize| i as f32 / n as f32 * TAU;
            let at = |g: f32| v(2.35, 19.2, 0.0) + v(0.0, g.cos() * 1.5, g.sin() * 1.5);
            let thin = 0.34 - 0.17 * (-(g(i) + 0.22 - TAU * 0.5).cos() * -1.0).max(0.0);
            k.rod(at(g(i)), at(g(i + 1)), thin * u, Dab::Trim, sp);
        }
    }
    // ---- the bar for the ladder. It is as good as a pair of shoulders
    k.cone(v(4.9, 33.7, 0.0), v(-4.9, 33.7, 0.0), 0.46 * u, 0.46 * u, 8, Dab::Shell, Dab::Shell, ch);
    k.lathe(v(0.0, 33.7, 0.0), rz(90.0), &r(&[(1.3, 0.5), (0.9, 0.85), (-0.9, 0.85), (-1.3, 0.5)]), 8, Dab::Shell, ch);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let a = k.s.arm_at(side);
        let c = Vec3::new(side * (a.x - 0.5 * u), a.joint, 0.0);
        if k.bare[1 + i] { k.ball(c, Vec3::new(0.80, 0.98, 0.98) * u, Dab::Trim, ch); k.hub(c - Vec3::X * side * 0.7 * u, Vec3::X, 0.72 * u, 0.34 * u, 8, Dab::Shell, Dab::Shell, ch); }
        let p: Vec<Vec3> = (0..=9).map(|i| { let t = i as f32 / 9.0; let a = t * 1.15 * TAU; let q = 0.35 + 1.15 * (1.0 - t); v(side * (2.3 + a.sin() * q), 32.0 - 0.15 * t + a.cos() * q, 0.0) }).collect();
        wire(k, &p, 0.22 * u, false, Dab::Shell, &|_| ch);
    }
    // ---- an umbrella that somebody left. It is offered to everybody it walks with
    if there(k, 8, 0.8) {
        let (a, b) = (v(-3.6, 33.0, -0.7), v(-3.0, 17.4, -1.2));
        let up = (a - b).normalize();
        k.rod(b - up * 1.4 * u, a - up * 0.6 * u, 0.13 * u, Dab::Joint, ch);
        k.lathe(b, along(up), &r(&[(11.4, 0.34), (10.6, 0.86), (5.0, 1.02), (0.4, 0.40), (0.0, 0.20)]), 8, Dab::Black, ch);
        k.collar(b + up * 6.6 * u, up, 1.06 * u, 0.5 * u, Dab::Rubber, ch);
        k.hose(&[a - up * 2.0 * u, a, a + v(0.1, 1.15, 0.2), a + v(0.1, 1.3, 1.5), a + v(0.0, 0.3, 1.8)], 0.30 * u, Dab::Own, &|_| ch);
    }
    moth(k, v(0.75, 28.6, -0.95), Vec3::new(0.25, 1.0, 0.0), Vec3::new(0.55, 0.0, -0.85), 2.0 * u, 0.12, sp);
    moth(k, v(3.4, 34.25, 0.0), Vec3::new(1.0, 0.0, -0.5), Vec3::Y, 1.7 * u, 0.9, ch);
    // ---- the socket the lantern turns in
    let w = nape(B::Chest, 34.8 * u, k.s.chin);
    let top = Vec3::new(0.0, k.s.chin - 0.1 * u, 0.4 * u);
    k.cone2(top, v(0.0, 35.0, 0.1), 0.78 * u, 0.90 * u, 8, Dab::Trim, Dab::Trim, w(top.y), w(35.0 * u));
    k.collar(top - v(0.0, 0.7, 0.0), Vec3::Y, 1.0 * u, 0.4 * u, Dab::JointDark, W::one(B::Neck));
    scruff(k, 0.9 * u);
}

/// Six panes and a copper roof, and in the middle of them a flame.
fn light_head(k: &mut Kit) {
    let u = unit(k, 14.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 1.05 * u, 0.7 * u, Dab::Trim);
    let hex = ry(30.0);
    let six = |i: usize, r: f32, y: f32| { let g = (i as f32 + 0.5) / 6.0 * TAU; v(g.sin() * r, y, -g.cos() * r) };
    // four crooked fingers hold it up
    for i in 0..4 { let g = (i as f32 + 0.5) / 4.0 * TAU; let d = |q: f32, y: f32| v(g.sin() * q, y, -g.cos() * q); k.hose(&[d(0.7, 0.2), d(1.9, 0.35), d(2.75, 1.0), d(2.7, 1.9)], 0.24 * u, Dab::Shell, &|_| h); }
    k.lathe(v(0.0, 1.9, 0.0), hex, &r(&[(0.5, 3.0), (0.3, 3.4), (-0.2, 3.4), (-0.5, 2.6)]), 6, Dab::Shell, h);
    // the glass, wider above than below, and a bar down every corner
    let (low, high) = ((2.4f32, 3.0f32), (9.4f32, 4.75f32));
    k.turned(o, hex, &r(&[(high.0, high.1), (low.0, low.1)]), 6, (PANES.x as f32, PANES.y as f32), 48.0, PANES.rows as f32, 1.0, h);
    for i in 0..6 {
        k.cone(six(i, high.1 + 0.05, high.0), six(i, low.1 + 0.05, low.0), 0.26 * u, 0.26 * u, 4, Dab::Shell, Dab::Shell, h);
        strap(k, (six(i, high.1, high.0 - 0.1) * 0.97) + (six(i + 1, high.1, high.0 - 0.1) * 0.03), six(i, high.1, high.0 - 0.1) * 0.03 + six(i + 1, high.1, high.0 - 0.1) * 0.97, (six(i, 1.0, 0.0) + six(i + 1, 1.0, 0.0) - o * 2.0) * Vec3::new(1.0, 0.0, 1.0), 0.55 * u, 0.3 * u, Dab::Shell, h);
        // a crown of little iron flames along the eaves
        let (a, b) = (six(i, 5.45, 9.95), six(i + 1, 5.45, 9.95));
        for t in [0.0f32, 0.5] { let c = a.lerp(b, t); let n = ((c - o) * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::X); if there(k, 20 + i as i64 * 2 + (t > 0.0) as i64, 0.8) { k.wedge(c + Vec3::Y * 0.62 * u, Vec3::new(if t > 0.0 { 0.8 } else { 0.6 }, if t > 0.0 { 1.2 } else { 1.7 }, 0.22) * u, facing(Vec3::Y, n) * rz(180.0), Vec2::new(0.15, 1.0), Dab::Shell, h); } }
    }
    // the roof: copper, that has gone the colour copper goes; a chimney; a ball on the top
    if shell::open(&k.l) { k.cone(v(0.0, 11.6, 0.0), v(0.0, 9.6, 0.0), 1.2 * u, 3.6 * u, 6, Dab::Black, Dab::Black, h); }
    spun(k, o, hex, ROOF, &r(&[(12.2, 1.3), (11.4, 2.4), (10.3, 5.0), (9.9, 5.55), (9.4, 5.45), (9.35, 4.7)]), 6, h);
    k.lathe(v(0.0, 12.1, 0.0), no, &r(&[(2.2, 0.12), (1.75, 0.46), (1.3, 0.46), (1.05, 0.24), (0.95, 0.9), (0.62, 1.45), (0.5, 1.2), (0.1, 1.05), (-0.2, 1.15)]), 8, Dab::Trim, h);
    // the burner
    k.lathe(v(0.0, 2.3, 0.0), no, &r(&[(1.25, 0.42), (1.0, 0.95), (0.5, 0.75), (0.3, 1.3), (0.0, 1.5)]), 8, Dab::Trim, h);
    // ---- and the flame, bent round the middle of it, so that one sees it from anywhere but behind; and from there one
    // sees that there is somebody in front of it
    let (n, wide, tall) = (10usize, 2.95f32, 6.9f32);
    let f = FACE as f32;
    for back in [false, true] {
        for i in 0..n {
            let g = |i: usize| (i as f32 / n as f32 - 0.5) * 3.5;
            let deep = if back { wide - 0.12 } else { wide };
            let p = |i: usize, y: f32| v(-g(i).sin() * deep, 2.95 + tall * y, -g(i).cos() * deep * 0.72);
            // (behind, it is the same flame with the middle of it, where they are, left out)
            let x = |i: usize| { let s = g(i).sin(); (if back { 0.5 - 0.5 * s.abs().max(0.60) } else { 0.5 + 0.5 * s }).clamp(0.002, 0.998) * f };
            let q = [(p(i, 1.0), x(i), 0.0), (p(i, 0.0), x(i), f - 0.02), (p(i + 1, 0.0), x(i + 1), f - 0.02), (p(i + 1, 1.0), x(i + 1), 0.0)].map(|(p, a, b)| V { p, uv: Vec2::new(a, b), w: h, c: WHITE });
            if back { k.f.quad(q[3], q[2], q[1], q[0]) } else { k.f.quad(q[0], q[1], q[2], q[3]) }
        }
    }
    // ---- moths. One has settled on the glass, two go round, and one is where moths end up
    moth(k, six(1, 4.35, 7.0).lerp(six(2, 4.35, 7.0), 0.45) * 1.0, Vec3::new(0.1, 1.0, 0.0), Vec3::new(1.0, -0.2, 0.0), 2.0 * u, 0.10, h);
    if there(k, 40, 0.8) { moth(k, v(6.8, 8.2, -3.2), Vec3::new(-0.75, 0.62, 0.2), Vec3::new(0.30, 0.42, -0.85), 2.3 * u, 0.42, W::one(B::LockR1)); }
    if there(k, 41, 0.8) { moth(k, v(-6.2, 11.6, -3.2), Vec3::new(0.85, 0.35, 0.2), Vec3::new(-0.20, 0.55, -0.80), 1.9 * u, 0.30, W::one(B::Ahoge)); }
    moth(k, v(1.5, 2.65, -1.7), Vec3::new(1.0, 0.0, 0.4), Vec3::Y, 1.3 * u, 0.05, h);
}

fn light_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let old = shell::age(q.l);
    let iron = Ink::new(t.shell, Stuff::Enamel);
    let n = |x: i32, y: i32, k: i64| hash01(q.seed ^ 0x1A17, &[x as i64, y as i64, k]);
    match seat {
        Seat::Head => {
            // soot above, a tide of dust below, and the light on it
            plot(c, q, PANES, 0.4, &|o| {
                let (px, py) = (o.gx.rem_euclid(16), o.py);
                let front = !(16..80).contains(&o.gx);
                let g = |up: f32| Some(Ink::new(Rgb::hex(0xF0E8CC), Stuff::Glass).lit(up));
                if n(px + o.gx / 16 * 20, py, 1) < (1.6 - py as f32) * 0.30 + 0.04 * old || py > 13 && n(o.gx, py, 2) < 0.14 + 0.08 * old { return Some(Ink::new(Rgb::hex(0x2E2A24), Stuff::Cloth)) }
                if old >= 2.0 && (crate::noise::tile_value(q.seed ^ 0x5C, o.gx as f32 / 6.0, py as f32 / 5.0, 64) - 0.5).abs() < 0.018 { return g(2.0) }
                // (one long light down every pane, and a short one beside it; in front only the short one)
                if front { if px == 3 && (3..8).contains(&py) { g(1.4) } else { None } } else if px == 4 && (2..12).contains(&py) || px == 5 && (2..8).contains(&py) { g(1.2) } else { None }
            });
            // (copper goes green where the rain stands, and stays brown where it runs)
            plot(c, q, ROOF, 0.4, &|o| {
                let v = crate::noise::tile_value(q.seed ^ 0xC0, o.gx as f32 / 5.0, o.py as f32 / 4.0, 64);
                Some(Ink::new(if v < 0.34 { Rgb::hex(0x7A5236) } else { t.second.mix(Rgb::hex(0x3E6A60), (v - 0.34) * 0.9) }, Stuff::Metal).seam(((o.gx.rem_euclid(16) as f32) * 0.5).min(8.0 - o.gx.rem_euclid(16) as f32 * 0.5) + 0.2))
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, PLINTH, 0.5, &|o| Some(iron.seam(((o.gx.rem_euclid(11) as f32) * 0.5).min(5.5 - o.gx.rem_euclid(11) as f32 * 0.5) + 0.3)));
            plot(c, q, SHAFT, 0.3, &|o| Some(iron.lit(if o.gx % 4 == 0 { -1.5 } else if o.gx % 4 == 2 { 0.7 } else { 0.0 })));
            let num = number(q.l.seed, 2);
            scene(c, q, ENAMEL, 0.3, &|x, y| {
                let edge = x.min(19 - x).min(y).min(13 - y);
                let big = shell::written(&num, (x - 3) / 2, (y - 2) / 2) && x >= 3 && y >= 2;
                Some(Ink::new(if big || edge == 0 { Rgb::hex(0xECEAE0) } else { Rgb::hex(0x24407A) }, Stuff::Enamel))
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x6E4A2C));
        }
        _ => stock_paint(c, q, seat),
    }
    if !seat.leg() && !seat.arm() {
        // (a moth is the colour of dust, and comes off on one's fingers)
        let (x, y) = bank(seat);
        for (i, h) in [(3, 0xCDBE9Cu32), (4, 0x9C8A6A)] { swatch(c, q, (x + 8 * i, y), Ink::new(Rgb::hex(h), Stuff::Cloth)); }
    }
}

/// A flame with two dark places in it and another under them. It is tall when it is glad and low and blue when it is not;
/// it has never learnt to hide anything, being lit from inside.
fn light_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let glow = m.tints().glow;
    let old = m.age();
    let rage = d.slant.max(0.0);
    let woe = (-d.smile).max(0.0) * (1.0 - rage);
    let fear = ((d.lid[0] + d.lid[1]) * 0.5 - 1.05).max(0.0) * 5.0;
    let sleep = 1.0 - ((d.lid[0] + d.lid[1]) * 0.5 / 0.25).clamp(0.0, 1.0);
    let sleep = if d.merry { 0.0 } else { sleep };
    all(|x, y, _, _| c.put(x, y, [40, 30, 18, 1]));
    if !m.on || d.power <= 0.0 {
        // out: a wick, a thread of smoke, and what one had taken for a face
        for y in 42..FACE { for x in 24..28 { c.set(x, y, Rgb::hex(if y == 42 { 0x6A2A14 } else { 0x1E1A16 })) } }
        for y in 4..41 { let x = 26.0 + (y as f32 * 0.32).sin() * (1.0 + (41 - y) as f32 * 0.10); if (y / 2) % 5 != 4 { c.set(x as i32, y, Rgb::hex(0x8A8880)); if y < 24 { c.set(x as i32 + 1, y, Rgb::hex(0x6E6C66)) } } }
        return c;
    }
    // how high it stands
    let tall = (39.0 + 11.0 * d.smile.max(0.0) + 7.0 * rage - 13.0 * woe - 7.0 * fear.min(1.0) - 21.0 * sleep) * (0.42 + 0.58 * d.power);
    let tall = tall.clamp(12.0, 50.0);
    let base = 50.5f32;
    let lean = d.gaze[0] * 5.0;
    let body = 18.0 - 3.0 * fear.min(1.0) + 1.0 * woe - 6.0 * sleep;
    let half = |y: f32| {
        let t = ((base - y) / tall).clamp(0.0, 1.0); // 0 the foot .. 1 the tip
        let w = if t < 0.30 { 0.62 + 0.38 * (t / 0.30 * 1.5708).sin() } else { (1.0 - ((t - 0.30) / 0.70).powf(1.55)).max(0.0) };
        // tongues: long ones in a temper, quick small ones in a fright
        let lick = (y * 0.55 + 1.0).sin() * (0.7 + 3.4 * rage) + (y * 1.9).sin() * (0.5 + 2.4 * fear.min(1.0) + 1.0 * rage);
        (body * w + lick * (t * 1.4).min(1.0) * if w > 0.12 { 1.0 } else { 0.0 }).max(0.0)
    };
    let mid = |y: f32| { let t = ((base - y) / tall).clamp(0.0, 1.0); 26.0 + lean * t * t + (t * 5.0 + 0.6).sin() * 2.0 * t };
    // orange outside, yellow in that, and white where it is hottest; blue at the foot, and more of that the lower it burns
    let outer = glow.mix(Rgb::hex(0xE0401A), 0.32 + 0.45 * rage).mix(Rgb::hex(0x4A6AD8), woe * 0.62 + fear.min(1.0) * 0.30);
    let inner = Rgb::hex(0xFFC858).mix(Rgb::hex(0xFF8A30), rage * 0.7).mix(Rgb::hex(0x9AB8F4), woe * 0.55 + fear.min(1.0) * 0.35);
    let white = Rgb::hex(0xFFF6D2).mix(Rgb::hex(0xE4F0FF), woe * 0.6);
    let (ey, my) = (base - (tall * 0.50).clamp(9.0, 21.0) - 1.5, base - (tall * 0.20).clamp(4.5, 9.0));
    all(|x, y, fx, fy| {
        let (w, cx) = (half(fy), mid(fy));
        let e = (fx - cx).abs() / w.max(0.01);
        if w < 0.6 || e > 1.0 || fy < base - tall {
            // sparks
            if (rage > 0.3 || d.smile > 0.5) && m.h(x as i64 / 2, y as i64 / 2 + 900) < 0.012 && (fx - 26.0).abs() < 20.0 { lit(&mut c, x, y, Rgb::hex(0xFFB84A)) }
            return;
        }
        let t = (base - fy) / tall;
        let mut col = if e > 0.80 || t > 0.90 { outer } else if e > 0.56 || t > 0.74 { outer.mix(inner, 0.62) } else if e > 0.34 { inner } else { inner.mix(white, 0.62) };
        if t < 0.13 { col = col.mix(Rgb::hex(0x3E62E0), 0.72 * (1.0 - t / 0.13) + 0.20) }
        lit(&mut c, x, y, col.scale(0.62 + 0.38 * d.power));
    });
    // ---- the dark places
    let soot = Rgb::hex(0x34160A).mix(Rgb::hex(0x141C44), woe * 0.7);
    for i in 0..2 {
        if old > 3.2 && i == (m.seed % 2) as usize { continue }
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (cx, cy) = (mid(ey) + out * 7.2 + d.gaze[0] * 1.6, ey - d.gaze[1] * 2.0);
        let lid = d.lid[i];
        let up = 6.2 * lid.min(1.25) + 1.6 * (lid - 1.0).max(0.0) * 4.0;
        let low = 5.2 * lid.min(1.0) * (1.0 - 0.6 * d.squint);
        for y in (cy - 11.0) as i32..=(cy + 9.0) as i32 {
            for x in (cx - 6.0) as i32..=(cx + 6.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let v = px / 4.8;
                if v.abs() > 1.0 || c.get(x, y)[3] < 8 { continue }
                let inn = -v * out;
                let on = if d.merry { (py - (v * v * 4.0 - 2.4)).abs() < 1.5 } else if lid < 0.12 { (py - 1.0).abs() < 1.0 } else {
                    let r = (1.0 - v * v).sqrt();
                    let top = -up * r + d.slant * inn * 4.6 - d.brow;
                    py > top && py < low * r
                };
                if on { c.set(x, y, soot) }
            }
        }
        // a spark in each, where it is looking
        if lid > 0.3 && !d.merry {
            let (sx, sy) = ((cx + d.gaze[0] * 1.4 - 0.2) as i32, (cy - d.gaze[1] * 1.6 - 1.2) as i32);
            let wide = if d.pupil > 0.3 { 2 } else { 1 };
            for dy in 0..wide { for dx in 0..wide { lit(&mut c, sx + dx, sy + dy, white) } }
        }
    }
    let hw = 5.8 + 2.4 * d.wide + 1.4 * d.smile.abs();
    for x in (mid(my) - hw) as i32..=(mid(my) + hw) as i32 {
        let v = (x as f32 + 0.5 - mid(my)) / hw;
        if v.abs() > 1.0 { continue }
        let y = my + d.smile * 5.0 * (0.42 - v * v) + if d.teeth { if x % 3 == 0 { 1.4 } else { -0.8 } } else { 0.0 };
        let open = (1.0 - v * v).sqrt() * (0.7 + d.open * 3.8);
        for yy in (y - open).round() as i32..=(y + open * 0.8).round() as i32 { if c.get(x, yy)[3] > 8 { c.set(x, yy, soot) } }
    }
    // it cannot weep: it gutters, and wax runs down
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = (mid(ey) + if i == 0 { -8.0 } else { 7.0 }) as i32;
            for y in ey as i32 + 5..(ey + 6.0 + 9.0 * d.tears) as i32 { c.set(x, y, Rgb::hex(0xF4E8CC)); c.set(x + 1, y, Rgb::hex(0xD8C49A)) }
            let q = ey as i32 + 6 + ((st.clock * 0.4 + i as f32 * 0.4).fract() * 8.0) as i32;
            for (dx, dy) in [(-1, 0), (0, 0), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { c.set(x + dx, q + dy, Rgb::hex(0xFFF8E4)) }
        }
    }
    // (there is nothing about a flame that wears; what does is the glass in front of it. An old one smokes)
    if old > 1.4 {
        for y in 0..FACE { for x in 0..FACE { if c.get(x, y)[3] < 8 && m.h(x as i64 / 2, y as i64 / 3 + 60) < 0.010 * old && (x - 26).abs() < 12 && (y as f32) < base - tall + 8.0 { c.set(x, y, Rgb::hex(0x3A3630)) } } }
    }
    c
}
