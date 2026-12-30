//! Service machines: whatever is neither a man nor a woman and has a job. A vacuum cleaner, a street sweeper, a mule, a
//! kettle that comes when it is called. Each of them has a head, and somebody in it.
//!
//! No two of them have anything in common but their sockets, so each brings whatever draws it (`Art`). The first ten are
//! listed here, and drawn in `droid/rovers.rs`, `droid/crawlers.rs` and `droid/paws.rs`; the other ten are in
//! `droid/trade.rs`. What the ten have between them, wheels, belts, wire, glass and panels off something else, is below.

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff, FINE};
use super::visage::{self, Mask};
use super::labor::NOBODYS;
use super::staff::{barrow, barrow_face, barrow_paint, fetch, fetch_face, fetch_paint, BARROW, BARROW_CAST, HOUND};
use super::{crawlers::*, paws::*, rovers::*, Seat};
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
const SOLD: [Model; FIRST.len() + super::trade::SECOND.len()] = both(&FIRST, &super::trade::SECOND);
pub static MODELS: [Model; SOLD.len() + THEIRS.len()] = both(&SOLD, &THEIRS);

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
    rover!("pane" "Pane" "Pell & Daughters, Ladderless" 390.0 6.0 "Does the outsides of windows, and so it has seen a good deal. People have taken to drawing the curtains. It does those panes twice."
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
        Build { tall: 73.1, kilos: 88.0, mould: Some(&DRAIN_CAST), neck: 2.3 * 53.0 / DRAIN, } Paint { shell: 0xC65F24, second: 0x5A625E, trim: 0xD8B038, joint: 0x9AA29E, rubber: 0x1E201E, glow: 0xDCFFD4, }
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

/// And two that nobody can buy: they go about in the great works of the two capitals, and are found nowhere else (`staff`).
pub const THEIRS: [Model; 2] = [
    rover!("barrow" "Barrow" "Drawn for the great works" 2100.0 0.000000001 "Not in the catalogue. It fetches whoever cannot hang any more, and shows them round on the way. When it is asked how far it is it says: nearly."
        ["cheerful" "polite" "patient" "cruel"] [Porter Servant Caretaker] [NOBODYS] Wheels true It
        Build { tall: 188.0, kilos: 118.0, mould: Some(&BARROW_CAST), neck: 1.0 * 53.0 / BARROW, } Paint { shell: 0xDCD3BE, second: 0x6E4C30, trim: 0xA88A42, joint: 0xB4B0A4, rubber: 0x1E1C1B, glow: 0xFFC25A, }
        Can { speed: 0.86, lift: 3.4, deft: 0.9, hit: 1.4, guard: 0.30, } Mind { aggro: 0.52, empathy: 0.05, agree: 0.80, extra: 0.86, neuro: 0.12, passion: 0.62, self_control: 0.88, open: 0.50, consc: 0.80, novelty: 0.40, stray: 0.7, }
        barrow barrow_paint barrow_face),
    rover!("fetch" "Fetch" "Drawn for the great works" 6400.0 0.000000001 "Not in the catalogue. It lies across the top step. It opens a cuff itself, when nobody has run for a day, and counts the metres to the door."
        ["quiet" "patient" "watchful" "cruel"] [Guard Hunter] [NOBODYS] Paws true It
        Build { tall: 168.0, kilos: 88.0, mould: Some(&HOUND), neck: 5.0, } Paint { shell: 0xD2C8B2, second: 0x4A3024, trim: 0xA88A42, joint: 0xC4B48E, rubber: 0x1C1A1A, glow: 0xFF8A2E, }
        Can { speed: 1.45, lift: 1.4, deft: 0.10, hit: 1.2, guard: 0.60, sight: 1.4, hearing: 2.8, } Mind { aggro: 0.70, empathy: 0.05, agree: 0.20, extra: 0.06, neuro: 0.08, passion: 0.80, self_control: 0.94, open: 0.24, bond: 0.40, consc: 0.90, novelty: 0.30, stray: 0.5, }
        fetch fetch_paint fetch_face),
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
    let half = |it: &mut dyn Iterator<Item = Vec2>| {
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
        let x = |p: Vec3| Vec3::new(l.x, p.y, 0.0);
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
/// From the third grade down a panel of it is off something else, and by the first two are; nobody has painted them to match.
/// `rows` is how many the shell has.
pub fn patched(q: &Coat, o: &On, rows: i32, i: Ink) -> Ink {
    // (sweepers, ambulances, post, the army, and whatever was nearest)
    const OFF: [u32; 8] = [0xC6B048, 0xC9CCC8, 0xA8382C, 0x5E6A42, 0x86AFA0, 0xC65F24, 0x3A5E8A, 0x3A3E46];
    let old = shell::age(q.l);
    for n in 0..if old < 1.6 { 0 } else if old < 2.6 { 1 } else { 2 } {
        let h = |k: i64| hash01(q.seed ^ 0x9A7C, &[n, k]);
        let (wide, high) = ((o.half * (0.7 + 0.7 * h(1))).max(2.0), (rows as f32 * (0.24 + 0.20 * h(2))).max(2.0));
        let (x, y) = ((h(3) - 0.5) * (2.0 * o.half - wide), 1.0 + high * 0.5 + h(4) * (rows as f32 - 2.0 - high));
        let d = o.within(x, y, wide, high);
        if h(0) > 0.80 || o.face != (h(5) * 3.99) as u8 || d < 0.0 { continue }
        let rivet = (wide * 0.5 - (o.x - x).abs() - 0.9).abs() < 0.3 && (high * 0.5 - (o.y - y).abs() - 0.9).abs() < 0.3;
        // (never quite the colour of what is round it: then somebody would have taken trouble)
        let far = |c: Rgb| { let (p, r) = (c.lab(), i.c.lab()); (p[0] - r[0]).abs() + 2.0 * ((p[1] - r[1]).abs() + (p[2] - r[2]).abs()) };
        let m = (h(6) * 7.99) as usize;
        let c = (0..8).map(|j| Rgb::hex(OFF[(m + j) % 8])).find(|c| far(*c) > 0.24).unwrap_or(q.t.primer);
        let c = Ink::new(c, Stuff::Enamel).seam(d + 0.1);
        return if rivet { c.lit(2.0) } else { c };
    }
    i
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
