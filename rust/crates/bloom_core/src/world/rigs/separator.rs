//! What is left of them comes here, and is parted: what is iron, what is shell, and what is wire.
//!
//! It is a drum as long as a room, and it lies aslant. Half of it is shut and half of it is ribs, and they are fixed to a backbone, that goes round with
//! them. Inside it the gravel is lifted up and let fall, over and over. It sounds like rain on a roof, and people have been known to stand there and listen.
//!
//! Some things come round that are not gravel. Nobody has told it to do anything about those. It has a small arm, and a glass to look through, and when it
//! finds something that is still whole it takes it out, and looks at it from all sides, and puts it on the ledge with the others: in a row, as far from one
//! to the next as from that to the one after. There is a strip of red cloth under them. The eyes still have a little current in them, and turn.
//!
//! If one stays long enough one sees it take one of them, and look round, and put it back in. Then it can find it again.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const WAKE: u8 = 1;
const POUR: u8 = 2;
const HIDE: u8 = 3;
const TUMBLE: u8 = 4;
const ODD: u8 = 5;
const PART: u8 = 6;
const FISH: u8 = 7;
const LOOKS: u8 = 8;
const PLACE: u8 = 9;
const DRAW: u8 = 10;
const SHED: u8 = 11;
const SPILL: u8 = 12;
const TIP: u8 = 13;
const LAST: u8 = 14;
const FOLD: u8 = 15;
const BACK: u8 = 16;

// ---- the joints
const CRADLE: u8 = 1;
const DRUM: u8 = 2;
const ROLLER: u8 = 3;
const PINION: u8 = 7;
const TRAY: u8 = 8;
const LIFT: [[u8; 2]; 2] = [[9, 10], [11, 12]];
const PAN: [u8; 3] = [14, 15, 16];
const LINK: u8 = 20;
const CLUNG: u8 = 40;
const WHEEL: [u8; 2] = [34, 35];
const COMB: [u8; 3] = [60, 61, 62];
const HANK: u8 = 63;
const ARM: [u8; 3] = [64, 65, 66];
const NIP: [u8; 3] = [67, 68, 69];
const GLASS: [u8; 3] = [70, 71, 72];
/// the two it plays with; and two that only look
const THING: [u8; 2] = [73, 74];
const STARE: [u8; 2] = [75, 76];
const GRAIN: u8 = 80;
const BED: u8 = 95;

/// The middle of the high end of the drum, and of the low one; how far out its bars are; and what it is tilted about.
const HIGH: Vec3 = Vec3::new(-80.0, 98.0, 2.0);
const LOW: Vec3 = Vec3::new(56.0, 76.0, 2.0);
const R: f32 = 29.0;
const PIN: Vec3 = Vec3::new(-58.5, 53.3, 2.0);
/// Where it rolls, counted from the high end; where it is shut no longer; and the wheel that turns it.
const RINGS: [f32; 2] = [28.4, 107.0];
const SHUT: f32 = 64.0;
const GEAR: f32 = 58.0;
/// How far along there are gaps in it, wide enough for a hand; and how far round the drum is when one of the three of them is just in front.
const GAP: f32 = 92.0;
const HALT: f32 = 2.0;
const FRONT: f32 = 282.0;
/// The two wheels the magnets run round.
const RUNS: [Vec3; 2] = [Vec3::new(-6.0, 121.0, -42.0), Vec3::new(82.0, 106.0, -42.0)];
const LINKS: usize = 12;
const TURNS: f32 = 7.5;
/// So many handfuls of it are to be seen at a time.
const GRAINS: usize = 10;
/// Where the comb hangs, and the small arm; and the glass.
const HAIR: [Vec3; 3] = [Vec3::new(54.0, 119.0, 39.0), Vec3::new(74.0, 131.0, 14.0), Vec3::new(60.0, 112.0, 0.0)];
const FISHER: [Vec3; 3] = [Vec3::new(2.0, 50.0, -45.0), Vec3::new(24.0, 77.0, -49.0), Vec3::new(1.0, 95.0, -46.0)];
const LOUPE: [Vec3; 3] = [Vec3::new(-30.0, 66.0, -39.0), Vec3::new(-34.0, 86.0, -43.0), Vec3::new(-22.0, 80.0, -50.0)];
/// The ledge: how high, how far out, and where on it each of them has its place.
const LEDGE: f32 = 56.0;
const EDGE: f32 = -46.0;
fn stands(i: usize) -> Vec3 {
    Vec3::new(-14.0 - i as f32 * 6.6, LEDGE + 0.6, EDGE)
}
/// The places of the two it plays with.
const HOME: [usize; 2] = [3, 6];

/// Along it, from the high end down; what is up from there; and a place in it: so far along, so far round (from the top over to the back), and so far out.
fn along() -> (Vec3, Vec3) {
    let u = (LOW - HIGH).normalize();
    (u, Vec3::new(-u.y, u.x, 0.0))
}
fn spot(s: f32, a: f32, r: f32) -> Vec3 {
    let (u, up) = along();
    let (n, c) = a.to_radians().sin_cos();
    HIGH + u * s + up * c * r + Vec3::Z * n * r
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    under(m, &k);
    below(m, &k);
    m.joint(CRADLE, PIN.into(), |m| {
        cradle(m, &k);
        m.joint(DRUM, spot(60.0, 0.0, 0.0).into(), |m| drum(m, &k));
        for i in 0..GRAINS {
            handful(m, i);
        }
        // (and what lies there until it is lifted)
        m.joint(BED, spot(BEDDED, 190.0, R - 3.0).into(), |m| {
            let at = |s: f32, a: f32, r: f32| spot(BEDDED + s, a, r).into();
            m.taper(at(-26.0, 192.0, R - 2.6), at(6.0, 192.0, R - 3.4), [4.0, 12.0], [6.6, 21.0], 192.0, "shreds", W);
            m.taper(at(5.0, 192.0, R - 3.4), at(28.0, 192.0, R - 2.4), [6.6, 21.0], [3.0, 10.0], 192.0, "shreds", hx(0xF0E8E0));
        });
    });
    magnets(m, &k);
    comb(m, &k);
    pans(m, &k);
    fisher(m, &k);
    ledge(m, &k, on);
    left_there(m, &k, on);
}

/// A sheet of iron, half a texel thick. (Everything is drawn from both sides. If they lay in one plane they would fight for it.)
fn sheet(m: &mut M, p: [[f32; 3]; 4], t: &str, c: Rgb) {
    let [a, b, d, e] = p.map(Vec3::from);
    let mid = (a + b + d + e) * 0.25;
    let n = (d - a).cross(e - b).normalize_or(Vec3::Y) * 0.25;
    let half = [a, b, d, e].iter().map(|v| (*v - mid).abs()).fold(Vec3::splat(0.25), Vec3::max);
    m.faces(mid, half, Quat::IDENTITY, t, c, [([a + n, b + n, d + n, e + n], 0.0), ([e - n, d - n, b - n, a - n], 0.0)]);
}

/// What carries it: at the high end two pairs of legs with a pin through the top of them, at the low end two rams; and a trough between.
fn under(m: &mut M, k: &Skin) {
    m.b(-6.0, 0.0, 2.0, 150.0, 1.8, 54.0, if k.tier == 0 { "rust_plate" } else { "scorched" });
    for q in LR {
        let z = 2.0 + q * 33.0;
        m.b(-6.0, 0.0, z, 158.0, 2.4, 9.0, "steel_dark");
        m.b(-6.0, 2.4, z, 156.0, 3.6, 3.4, k.joint);
        m.b(-6.0, 6.0, z, 158.0, 2.2, 9.0, k.joint);
        for (x, top) in [(-77.0f32, -60.6f32), (-41.0, -56.4)] {
            let at = |t: f32, o: f32| [x + (top - x) * t + o, 8.0 + 45.0 * t, z - q * 3.0 * t];
            m.horn(&[at(0.0, 0.0), at(0.14, 0.0), at(0.5, 0.0), at(0.84, 0.0), at(1.0, 0.0)], &[5.0, 3.8, 2.9, 3.6, 4.8], 7, k.bone, k.tint);
            m.taper([x, 7.6, z], [x, 12.0, z], [11.0, 9.0], [7.0, 7.0], 0.0, k.plate, k.coat);
            m.bar(at(0.0, 1.0), at(1.0, 1.0), 4.4, "steel_dark", W);
        }
        m.round([PIN.x, PIN.y, 2.0 + q * 25.0], [PIN.x, PIN.y, 2.0 + q * 36.0], 5.4, 5.0, 9, k.joint, W);
        m.round([PIN.x, PIN.y, 2.0 + q * 35.0], [PIN.x, PIN.y, 2.0 + q * 38.4], 2.6, 2.2, 7, "brass", W);
        m.bar([-73.4, 20.0, z - q], [-44.6, 20.0, z - q], 2.4, k.joint, W);
        // what it rests on at the low end when it is not held up
        m.horn(&[[42.0, 8.0, z - q * 5.0], [42.0, 20.0, z - q * 6.0], [40.6, 31.0, z - q * 6.8]], &[5.4, 3.4, 4.0], 7, k.bone, k.tint);
        m.round([40.7, 30.4, z - q * 6.8], [40.0, 34.6, z - q * 7.0], 5.4, 4.8, 9, k.joint, W);
    }
    for (i, a) in [212.0f32, 148.0].into_iter().enumerate() {
        let top = spot(108.0, a, 45.0);
        let foot = Vec3::new(top.x + 3.0, 9.0, top.z);
        m.ram(LIFT[i][0], LIFT[i][1], foot.into(), top.into(), 3.0, k.plate, k.coat);
        m.b(foot.x, 1.8, foot.z, 9.0, 7.0, 7.0, k.joint);
    }
    // ---- a trough of sheet iron under the ribs, that runs down to the middle one of the pans
    let bright = hx(0x94897E);
    for q in LR {
        sheet(m, [[-16.0, 38.0, 2.0 + q * 24.0], [-16.0, 27.0, 2.0 + q * 7.0], [68.0, 21.0, 2.0 + q * 7.0], [62.0, 36.0, 2.0 + q * 24.0]], "brushed", bright);
        m.taper([-16.0, 38.0, 2.0 + q * 24.0], [62.0, 36.0, 2.0 + q * 24.0], [1.8, 1.8], [1.8, 1.8], 0.0, "steel_dark", W);
        for x in [-10.0f32, 10.0, 34.0, 56.0] {
            // (ribs, that hold it as one holds a bowl)
            m.horn(&[[x, 8.4, 2.0 + q * 29.0], [x, 18.0, 2.0 + q * 25.0], [x, 27.0, 2.0 + q * 24.6], [x, 37.6, 2.0 + q * 26.0]], &[2.6, 1.9, 1.7, 1.3], 6, k.bone, k.tint.scale(0.95));
            m.horn(&[[x, 19.0, 2.0 + q * 24.8], [x, 18.4, 2.0 + q * 14.0], [x, 21.0, 2.0 + q * 6.0]], &[1.5, 1.4, 1.2], 5, k.bone, k.tint.scale(0.9));
            m.bar([x, 8.0, 2.0 + q * 28.0], [x, 37.0, 2.0 + q * 25.4], 1.4, "steel_dark", W);
        }
    }
    sheet(m, [[-16.0, 27.0, 9.0], [-16.0, 27.0, -5.0], [68.0, 21.0, -5.0], [68.0, 21.0, 9.0]], "brushed", bright.scale(0.9));
    sheet(m, [[-16.0, 38.0, 26.0], [-16.0, 27.0, 9.0], [-16.0, 27.0, -5.0], [-16.0, 38.0, -22.0]], "brushed", bright.scale(0.8));
    m.taper([-8.0, 28.0, 2.0], [40.0, 24.6, 2.0], [2.6, 13.0], [1.4, 12.0], 0.0, "shreds", W);
    for x in [6.0f32, 44.0] {
        m.b(x, 1.8, 2.0, 4.0, 21.0, 10.0, k.joint);
    }
}

/// What lies about under it: a tank for the two rams, with the hoses; and what has fallen past the trough, over the years.
fn below(m: &mut M, k: &Skin) {
    let (y, z) = (11.6, 6.0);
    m.lathe([-40.0, y, z], [1.0, 0.0, 0.0], &[[0.4, -1.0], [6.0, 0.0], [9.0, 4.0], [9.4, 12.0], [9.0, 22.0], [6.4, 26.4], [0.4, 27.6]], 11, k.plate, k.coat);
    for x in [-35.0f32, -27.6, -20.0] {
        m.lathe([x, y, z], [1.0, 0.0, 0.0], &[[9.2, -1.0], [10.2, -0.7], [10.2, 0.7], [9.2, 1.0]], 11, k.bone, k.tint);
    }
    m.b(-28.0, 1.6, z, 20.0, 2.4, 13.0, k.joint);
    m.round([-28.0, y + 8.0, z], [-28.0, y + 12.6, z], 2.4, 2.0, 8, "brass", W);
    m.horn(&[[-28.0, y + 12.0, z], [-26.0, y + 15.0, z - 3.0], [-22.0, y + 12.0, z - 9.0]], &[1.1, 1.0, 0.9], 6, "copper", W);
    for q in LR {
        m.gut(&[[-13.6, y, z + q * 2.0], [-4.0, y - 3.0, z + q * 6.0], [6.0, 4.6, 4.0 + q * 15.0], [16.0, 5.0, 2.0 + q * 22.0], [23.0, 9.6, 2.0 + q * 24.0]], 1.7, k.hose, RUB);
        m.round([-13.8, y, z + q * 2.0], [-11.4, y - 0.4, z + q * 2.8], 2.4, 2.2, 7, "brass", OILED);
    }
    // a drift of it, and nobody sweeps there
    m.lathe([34.0, 1.6, 3.0], [0.0, 1.0, 0.0], &[[17.0, 0.0], [12.0, 2.4], [6.0, 5.4], [0.4, 7.0]], 11, "shreds", hx(0xD8D0C8));
    m.lathe([12.0, 1.6, -9.0], [0.0, 1.0, 0.0], &[[10.0, 0.0], [6.0, 1.8], [0.4, 3.6]], 9, "shreds", hx(0xC8C0B8));
    for n in 0..14 {
        let h = |j: i64| m.s.h(7800 + n * 6 + j);
        let (x, z) = (8.0 + 52.0 * h(0), -20.0 + 44.0 * h(1));
        m.r(x, 2.3, z, 1.6 + 1.6 * h(2), 1.0, 1.4 + 1.6 * h(3), [0.0, h(4) * 360.0, 0.0], ["ceramic", "brushed", "plastic"][n as usize % 3], hx([0xE8E0D0, 0x6AA8B0, 0xC05848, 0xE0B860, 0x4A6A92, 0xF0F0F0, 0xB07888][n as usize % 7]));
    }
}

/// What the drum lies in: two beams, four rollers, the end that is shut, and the tray. All of that can be tilted.
fn cradle(m: &mut M, k: &Skin) {
    for a in [148.0f32, 212.0] {
        let q = if a < 180.0 { 1.0 } else { -1.0 };
        m.taper(spot(12.0, a, 47.0).into(), spot(122.0, a, 47.0).into(), [7.0, 5.0], [7.0, 5.0], a, k.plate, k.coat);
        m.taper(spot(11.0, a, 43.6).into(), spot(123.0, a, 43.6).into(), [1.6, 8.0], [1.6, 8.0], a, k.joint, W);
        for (i, s) in RINGS.into_iter().enumerate() {
            let o = spot(s, a, 41.0);
            let (u, _) = along();
            for d in LR {
                m.taper(spot(s + d * 6.0, a, 45.0).into(), spot(s + d * 5.4, a, 39.0).into(), [2.0, 9.0], [2.0, 5.0], 0.0, k.joint, W);
            }
            m.joint(ROLLER + i as u8 * 2 + (q > 0.0) as u8, o.into(), |m| {
                m.round((o - u * 4.4).into(), (o + u * 4.4).into(), 6.6, 6.6, 12, "brushed", OILED);
                m.round((o - u * 7.4).into(), (o + u * 7.4).into(), 2.0, 2.0, 7, "steel_dark", W);
                // (a dent in the end of each, so that one sees it go round)
                for d in LR {
                    m.b(o.x + d * 4.9, o.y + 1.8, o.z, 0.8, 3.4, 2.2, "steel_dark");
                }
            });
        }
    }
    for s in RINGS {
        m.taper(spot(s, 214.0, 46.0).into(), spot(s, 146.0, 46.0).into(), [4.0, 8.0], [4.0, 8.0], 0.0, k.joint, W);
    }
    // ---- a motor under it, behind, and the small wheel that turns the large one
    let (u, _) = along();
    let o = spot(GEAR, 128.0, 41.6);
    m.taper(spot(GEAR + 1.0, 150.0, 46.0).into(), spot(GEAR + 1.0, 128.0, 45.0).into(), [6.0, 9.0], [6.0, 9.0], 0.0, k.joint, W);
    m.round((o + u * 5.0).into(), (o + u * 24.0).into(), 7.0, 6.4, 10, k.plate, k.coat);
    for n in 0..3 {
        let p = o + u * (8.5 + n as f32 * 5.4);
        m.round((p - u * 0.5).into(), (p + u * 0.5).into(), 7.9, 7.9, 10, "steel_dark", W);
    }
    m.joint(PINION, o.into(), |m| m.cog(o.into(), u.into(), 6.0, 4.4, 10, "brass", OILED));
    // ---- the high end: shut below, and above there is the tray, that things are laid on and then thrown in with. It is drawn standing up, as a lid does
    let (e, up) = (spot(-1.4, 0.0, 0.0), along().1);
    let face = |a: f32, r: f32| { let (n, c) = a.to_radians().sin_cos(); e + up * c * r + Vec3::Z * n * r };
    for n in 0..6 {
        let a = 90.0 + n as f32 * 30.0;
        sheet(m, [e.into(), face(a, 31.0).into(), face(a + 15.0, 31.6).into(), face(a + 30.0, 31.0).into()], k.plate, k.coat.scale(0.96 - 0.03 * (n % 3) as f32));
        m.taper(face(a, 4.0).into(), face(a, 31.0).into(), [2.2, 2.2], [1.6, 1.6], 0.0, k.bone, k.tint);
    }
    m.round((e - u * 1.6).into(), (e + u * 1.0).into(), 5.4, 5.0, 9, k.joint, W);
    for a in [104.0f32, 256.0] {
        m.taper(face(a, 33.0).into(), spot(12.0, a, 40.0).into(), [3.0, 5.0], [3.0, 5.0], 0.0, k.joint, W);
        m.taper(spot(11.0, a, 40.0).into(), spot(14.0, if a < 180.0 { 148.0 } else { 212.0 }, 45.0).into(), [3.0, 5.0], [4.0, 6.0], 0.0, k.joint, W);
    }
    let h = TIPS;
    m.round([h.x, h.y, h.z - 12.0], [h.x, h.y, h.z + 12.0], 1.9, 1.9, 8, k.joint, W);
    m.joint(TRAY, h.into(), |m| {
        // (a hand, more or less: a palm of sheet iron, and bones behind it)
        m.taper([h.x - 1.0, h.y, h.z], [h.x - 1.6, h.y + 21.0, h.z], [1.6, 21.0], [1.6, 17.0], 0.0, "brushed", hx(0xD8D0C8));
        for n in 0..5 {
            let z = h.z + (n as f32 - 2.0) * 4.6;
            m.horn(&[[h.x - 2.2, h.y - 0.6, z * 0.94], [h.x - 3.4, h.y + 10.0, z], [h.x - 2.6, h.y + 21.6, z * 0.86], [h.x + 0.4, h.y + 24.6, z * 0.80]], &[1.5, 1.3, 1.1, 0.4], 5, k.bone, k.tint);
        }
        for q in LR {
            m.taper([h.x + 0.4, h.y, h.z + q * 10.6], [h.x + 0.2, h.y + 20.0, h.z + q * 8.8], [4.0, 1.4], [3.0, 1.2], 0.0, "brushed", hx(0xC0B8B0));
        }
    });
}
/// The hinge of the tray, and where on it things lie, when it is down.
const TIPS: Vec3 = Vec3::new(-84.0, 95.4, 1.0);

/// The thing itself: a backbone, ribs all the way round from that, and staves between them for the first half of the way.
fn drum(m: &mut M, k: &Skin) {
    let (u, _) = along();
    let ring = |m: &mut M, s: f32, line: &[[f32; 2]], n: usize, t: &str, c| m.lathe(spot(s, 0.0, 0.0).into(), u.into(), line, n, t, c);
    // ---- where it is shut. They have been hammered on from the inside for years
    for n in 0..12 {
        let a = n as f32 * 30.0 + 15.0;
        let out = [0.0, 0.5, 0.2, 0.7][n % 4];
        m.taper(spot(1.0, a, R + out).into(), spot(SHUT, a, R + out).into(), [1.6, 15.8], [1.6, 15.8], a, if n % 5 == 2 { "rust_plate" } else { k.plate }, k.coat.scale(1.0 - 0.05 * (n % 3) as f32));
    }
    for (s, a, big) in [(12.0f32, 40.0f32, 3.4f32), (20.0, 300.0, 4.2), (47.0, 140.0, 4.0), (51.0, 330.0, 3.4), (36.0, 75.0, 2.8)] {
        m.horn(&[spot(s, a, R + 0.4).into(), spot(s, a, R + 2.0).into()], &[big, big * 0.45], 7, k.plate, k.coat.scale(1.06));
    }
    for s in [6.0f32, 17.0, 41.0, 51.0] {
        ring(m, s, &[[R + 0.4, -1.5], [R + 2.6, -1.0], [R + 2.6, 1.0], [R + 0.4, 1.5]], 15, k.bone, k.tint.scale(0.95));
    }
    // ---- and where it is not: ribs, and bars across them, far enough apart for nearly everything
    for i in 0..5 {
        let s = 71.0 + i as f32 * 12.6 + if i > 2 { 6.0 } else { 0.0 };
        for q in LR {
            let pts: Vec<[f32; 3]> = (0..=5).map(|n| spot(s + 1.6 * (n as f32 * 0.63).sin(), q * (6.0 + n as f32 * 33.0), R + 2.4).into()).collect();
            m.horn(&pts, &[2.5, 2.3, 2.1, 1.9, 1.6, 1.2], 5, k.bone, k.tint.scale(0.94 + 0.03 * (i % 3) as f32));
        }
    }
    for n in 0..18 {
        let a = 20.0 * n as f32 + 10.0;
        let bar = |m: &mut M, s0: f32, a0: f32, s1: f32, a1: f32| m.taper(spot(s0, a0, R).into(), spot(s1, a1, R).into(), [2.0, 2.4], [2.0, 2.4], a0, "brushed", hx([0xF0E8E0, 0xE4DCD4, 0xFFF8F0][n % 3]));
        // (in three places two of them have been bent apart. That is where the arm goes in)
        let bent = match n { 1 | 7 | 13 => -4.5, 2 | 8 | 14 => 4.5, _ => 0.0 };
        if bent == 0.0 {
            bar(m, SHUT - 1.0, a, 135.0, a);
        } else {
            bar(m, SHUT - 1.0, a, GAP, a + bent);
            bar(m, GAP - 0.6, a + bent, 135.0, a);
        }
    }
    m.taper(spot(SHUT, 180.0, R + 2.6).into(), spot(135.0, 180.0, R + 2.6).into(), [2.6, 5.0], [2.4, 4.0], 180.0, k.bone, k.tint);
    // ---- the backbone
    for i in 0..13 {
        let s = 5.0 + i as f32 * 10.4;
        if RINGS.iter().any(|r| (r - s).abs() < 6.0) || (GEAR - s).abs() < 5.0 {
            continue;
        }
        m.taper(spot(s - 4.4, 0.0, R + 3.0).into(), spot(s + 3.8, 0.0, R + 3.2).into(), [4.8, 5.6], [4.0, 4.6], 0.0, k.bone, k.tint);
        for q in LR {
            m.taper(spot(s, q * 4.0, R + 3.4).into(), spot(s - 2.0, q * 12.0, R + 3.2).into(), [2.6, 3.0], [1.2, 1.4], 0.0, k.bone, k.tint.scale(0.94));
        }
        m.taper(spot(s, 0.0, R + 4.4).into(), spot(s + 3.4, 0.0, R + 8.0).into(), [2.6, 2.4], [0.7, 0.9], 0.0, k.bone, k.tint.scale(0.9));
    }
    m.taper(spot(2.0, 0.0, R + 2.0).into(), spot(135.0, 0.0, R + 2.0).into(), [2.6, 3.0], [2.6, 3.0], 0.0, "rubber", RUB);
    // ---- what it rolls on, and what takes it round
    for s in RINGS {
        ring(m, s, &[[R + 1.0, -3.4], [R + 5.4, -3.4], [R + 5.4, 3.4], [R + 1.0, 3.4]], 20, "brushed", OILED);
    }
    ring(m, GEAR, &[[R + 0.6, -2.4], [R + 4.6, -2.4], [R + 4.6, 2.4], [R + 0.6, 2.4]], 16, k.joint, W);
    for n in 0..24 {
        let a = n as f32 * 15.0;
        m.taper(spot(GEAR, a, R + 2.6).into(), spot(GEAR, a, R + 7.4).into(), [4.4, 4.8], [4.0, 2.2], 0.0, k.joint, OILED);
    }
    ring(m, 1.4, &[[R - 3.0, -1.4], [R + 2.0, -1.4], [R + 2.0, 1.4], [R - 3.0, 1.4]], 14, "brushed", OILED);
    ring(m, 134.4, &[[R - 2.0, -1.8], [R + 2.8, -1.8], [R + 2.8, 1.8], [R - 2.0, 1.8]], 15, "brushed", OILED);
    // ---- what lifts it up: six shelves, all the way along on the inside
    for n in 0..6 {
        let a = n as f32 * 60.0 + 30.0;
        m.taper(spot(3.0, a, R - 4.0).into(), spot(133.0, a, R - 3.4).into(), [7.4, 1.3], [5.4, 1.2], a + 14.0, "cast_black", hx(0xC8B8B0));
    }
}

/// A handful of what is in it: bits of somebody, none of them larger than a coin.
fn handful(m: &mut M, i: usize) {
    let o = Vec3::from(drawn_at(i));
    m.joint(GRAIN + i as u8, o.into(), |m| {
        for n in 0..6 {
            let h = |j: i64| m.s.h(8100 + i as i64 * 41 + n * 7 + j);
            let (d, a, b) = (Vec3::new(h(0) - 0.5, h(1) - 0.5, h(2) - 0.5) * Vec3::new(12.0, 7.0, 7.0), h(3), h(4));
            m.r(o.x + d.x, o.y + d.y, o.z + d.z, 2.2 + 2.2 * a, 1.3 + 1.0 * b, 2.0 + 2.2 * b, [a * 180.0, b * 360.0, a * 90.0], ["ceramic", "ceramic", "brushed", "plastic"][n as usize % 4], hx([0xE8E0D0, 0x6AA8B0, 0xC05848, 0xE0B860, 0x4A6A92, 0xF0F0F0, 0xB07888][(n as usize + i * 3) % 7]));
        }
    });
}
/// How far along the bed of it is drawn.
const BEDDED: f32 = 90.0;
/// (Drawn, they lie along the bottom of it.)
fn drawn_at(i: usize) -> [f32; 3] {
    spot(BEDDED - 20.0 + 4.4 * i as f32, 190.0, R - 6.0).into()
}

/// Where on their way round one of the magnets is, `d` along it from under the first wheel; which way it goes there; and which way is out.
fn track(d: f32) -> (Vec3, Vec3, Vec3) {
    let e = (RUNS[1] - RUNS[0]).normalize();
    let n = Vec3::new(-e.y, e.x, 0.0);
    let (l, half) = ((RUNS[1] - RUNS[0]).length(), std::f32::consts::PI * TURNS);
    let d = d.rem_euclid(2.0 * (l + half));
    if d < l {
        (RUNS[0] - n * TURNS + e * d, e, -n)
    } else if d < l + half {
        let (s, c) = ((d - l) / TURNS).sin_cos();
        let o = e * s - n * c;
        (RUNS[1] + o * TURNS, e * c + n * s, o)
    } else if d < 2.0 * l + half {
        (RUNS[1] + n * TURNS - e * (d - l - half), -e, n)
    } else {
        let (s, c) = ((d - 2.0 * l - half) / TURNS).sin_cos();
        let o = n * c - e * s;
        (RUNS[0] + o * TURNS, -e * c - n * s, o)
    }
}
fn round_trip() -> f32 {
    2.0 * ((RUNS[1] - RUNS[0]).length() + std::f32::consts::PI * TURNS)
}
/// Magnets, on a belt that is made like a backbone, and goes along beside the ribs. (Every link is drawn lying along x, with its magnet down.)
fn magnets(m: &mut M, k: &Skin) {
    for (i, w) in RUNS.into_iter().enumerate() {
        m.joint(WHEEL[i], w.into(), |m| {
            m.cog(w.into(), [0.0, 0.0, 1.0], 5.6, 3.0, 6, k.joint, W);
            m.round([w.x, w.y, w.z - 4.6], [w.x, w.y, w.z + 4.6], 1.8, 1.8, 7, "brass", W);
        });
    }
    // ---- a cord goes through all of them, once round
    let whole = round_trip();
    let (l, half) = ((RUNS[1] - RUNS[0]).length(), std::f32::consts::PI * TURNS);
    let stops = [0.0, l, l + half * 0.33, l + half * 0.67, l + half, 2.0 * l + half, 2.0 * l + half * 1.33, 2.0 * l + half * 1.67, whole];
    for w in stops.windows(2) {
        m.bar(track(w[0]).0.into(), track(w[1] - 0.001).0.into(), 1.5, "cable_black", W);
    }
    // ---- what the wheels are on: a boom, a post in front, and an arch over the whole of it
    let e = (RUNS[1] - RUNS[0]).normalize();
    for z in LR {
        m.taper((RUNS[0] - e * 3.0 + Vec3::Z * z * 4.6).into(), (RUNS[1] + e * 3.0 + Vec3::Z * z * 4.6).into(), [3.4, 1.4], [3.0, 1.4], 0.0, k.joint, W);
    }
    m.horn(&[[62.0, 3.0, -47.0], [62.0, 12.0, -47.4], [62.4, 50.0, -48.8], [62.0, 92.0, -48.6], [61.0, 110.0, -47.6]], &[4.8, 3.6, 2.6, 3.0, 4.0], 7, k.bone, k.tint);
    m.taper([62.0, 0.0, -46.0], [62.0, 6.0, -46.0], [13.0, 10.0], [9.0, 8.0], 0.0, k.plate, k.coat);
    m.taper([64.4, 5.0, -47.0], [63.6, 106.0, -47.4], [1.8, 1.8], [1.6, 1.6], 0.0, "copper", W);
    m.horn(&[[61.0, 108.0, -47.6], [61.0, 122.0, -44.0], [61.0, 133.0, -30.0], [61.0, 138.0, -8.0], [60.0, 136.0, 16.0], [58.0, 127.0, 34.0], [56.0, 113.0, 42.0]], &[3.8, 3.4, 3.0, 3.0, 3.2, 3.6, 4.2], 7, k.bone, k.tint);
    m.spine([61.0, 132.0, -30.0], [60.0, 131.0, 28.0], 6, 4.0, [0.0, 1.0, 0.0], 6.6, k.bone, k.tint.scale(0.92));
    // (and the other end of the boom hangs from the leg behind it)
    m.horn(&[[-8.0, 121.0, -37.0], [-10.0, 131.0, -20.0], [-6.0, 134.0, 8.0], [10.0, 130.0, 34.0], [30.0, 124.0, 41.0], [55.0, 116.0, 42.0]], &[2.6, 2.4, 2.2, 2.2, 2.4, 2.8], 6, k.bone, k.tint.scale(0.94));
    // (it is held off the drum there, and a scraper takes off what it has brought)
    m.taper([77.0, 85.0, -42.0], [84.0, 89.4, -42.0], [1.4, 12.0], [0.8, 12.0], 0.0, "brushed", W);
    m.horn(&[[79.0, 86.0, -47.4], [71.0, 82.0, -49.0], [62.0, 80.0, -48.8]], &[1.5], 6, k.joint, W);
    sheet(m, [[75.0, 84.4, -35.0], [70.4, 34.0, -29.0], [70.4, 34.0, -41.0], [75.0, 84.4, -49.0]], "brushed", hx(0xC8C0B8));
    m.taper([70.4, 34.6, -41.6], [75.0, 84.4, -49.6], [1.4, 1.4], [1.4, 1.4], 0.0, "steel_dark", W);
    m.taper([70.4, 34.6, -28.4], [75.0, 84.4, -34.4], [1.4, 1.4], [1.4, 1.4], 0.0, "steel_dark", W);
    m.horn(&[[70.4, 38.0, -42.0], [66.0, 37.0, -46.0], [62.4, 37.0, -48.4]], &[1.2], 5, k.joint, W);
    let step = round_trip() / LINKS as f32;
    for i in 0..LINKS {
        let o = track(i as f32 * step).0;
        let at = |x: f32, y: f32, z: f32| [o.x + x, o.y + y, o.z + z];
        m.joint(LINK + i as u8, o.into(), |m| {
            m.taper(at(-5.6, 0.6, 0.0), at(5.0, 0.6, 0.0), [4.4, 4.6], [3.6, 3.8], 0.0, k.bone, k.tint.scale(0.94 + 0.03 * (i % 3) as f32));
            for q in LR {
                m.taper(at(0.0, 0.6, q * 1.6), at(-2.4, 1.8, q * 6.6), [2.4, 2.4], [1.0, 1.0], 0.0, k.bone, k.tint.scale(0.9));
                // a horseshoe, red, with bright ends
                m.t(o.x + q * 2.3, o.y - 5.6, o.z, 2.0, 4.6, 3.4, "cast_iron", hx(0xE06050));
                m.b(o.x + q * 2.3, o.y - 7.0, o.z, 2.1, 1.5, 3.5, "brushed");
            }
            m.t(o.x, o.y - 2.4, o.z, 6.4, 1.9, 3.3, "cast_iron", hx(0xD05848));
            m.joint(CLUNG + i as u8, at(0.0, -7.2, 0.0), |m| {
                for n in 0..3 {
                    let h = |j: i64| m.s.h(6200 + i as i64 * 31 + n * 5 + j) - 0.5;
                    let (x, z) = (if n % 2 == 0 { -2.3 } else { 2.3 } + h(0), h(1) * 2.4);
                    m.taper(at(x, -6.4, z), at(x * 1.4 + h(2) * 5.0, -9.2 - 2.4 * (h(3) + 0.5), z + h(4) * 4.0), [1.3, 0.9], [0.7, 0.5], 40.0 * n as f32, ["brushed", "steel", "rust_plate"][n as usize % 3], W);
                }
            });
        });
    }
}

/// What draws out the wire: a comb, with teeth as long as a finger, and what hangs from it when it has been through.
fn comb(m: &mut M, k: &Skin) {
    let [a, _, c] = HAIR;
    m.horn(&[[58.0, 3.0, 46.0], [58.0, 14.0, 46.0], [57.0, 60.0, 47.0], [55.6, 100.0, 43.0], [a.x + 0.6, a.y - 3.0, a.z + 1.0]], &[5.0, 3.8, 2.8, 3.4, 4.6], 7, k.bone, k.tint);
    m.taper([58.0, 0.0, 45.0], [58.0, 6.0, 45.0], [12.0, 12.0], [9.0, 9.0], 0.0, k.plate, k.coat);
    m.taper([57.8, 5.0, 48.6], [56.0, 110.0, 46.0], [1.8, 1.8], [1.6, 1.6], 0.0, "copper", W);
    thin(m, k, COMB, HAIR, 3.0, |m| {
        let [x, y, z] = c.to_array();
        m.taper([x, y - 1.0, z], [x, y - 4.6, z], [3.4, 4.0], [3.0, 9.0], 0.0, k.joint, W);
        m.taper([x, y - 5.4, z - 9.4], [x, y - 5.4, z + 9.4], [2.4, 2.6], [2.4, 2.6], 0.0, k.bone, k.tint);
        for n in 0..9 {
            let z = z + (n as f32 - 4.0) * 2.2;
            m.taper([x, y - 6.0, z], [x + 0.6, y - 16.4, z], [1.2, 1.2], [0.4, 0.5], 0.0, "brushed", IVORY);
        }
        // (drawn as long as it ever is; it is the length of what it has been drawn out of)
        m.joint(HANK, [x, y - 9.0, z], |m| {
            for n in 0..7 {
                let h = |j: i64| m.s.h(6900 + n * 9 + j) - 0.5;
                let z = z + (n as f32 - 3.0) * 2.5;
                let y = |t: f32| y - 9.0 - 40.0 * t;
                let long = 0.82 + 0.36 * (h(0) + 0.5);
                let (t, c) = (["cable_red", "copper", "cable_black", "pipes_brass", "cable_red"][n as usize % 5], if n % 4 == 3 { hx(0x8098D0) } else { W });
                let p = [[x, y(-0.02), z], [x + h(1) * 5.0, y(0.3 * long), z + h(2) * 5.0], [x + h(3) * 7.0, y(0.66 * long), z * 0.96 + h(4) * 6.0], [x + h(5) * 8.0, y(long), z * 0.92 + h(6) * 8.0]];
                for i in 0..3 {
                    m.taper(p[i], p[i + 1], [1.2 - 0.1 * i as f32; 2], [1.1 - 0.25 * i as f32; 2], 45.0, t, c);
                }
            }
        });
    });
}
/// An arm of two lengths, as thin as that can be; `hand` is built where the wrist is.
fn thin(m: &mut M, k: &Skin, [a, b, c]: [u8; 3], [p, q, r]: [Vec3; 3], big: f32, hand: impl FnOnce(&mut M)) {
    let side = (q - p).cross(r - q).normalize_or(Vec3::Z);
    let at = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t).to_array();
    let pin = |m: &mut M, o: Vec3, w: f32, r: f32, t: &str| m.horn(&[(o - side * w).into(), (o + side * w).into()], &[r], 7, t, W);
    m.joint(a, p.into(), |m| {
        pin(m, p, big * 1.2, big * 1.1, k.joint);
        m.horn(&[at(p, q, 0.0), at(p, q, 0.12), at(p, q, 0.5), at(p, q, 0.88), at(p, q, 1.0)], &[big, big * 1.1, big * 0.62, big * 0.84, big * 0.8], 6, k.bone, k.tint);
        m.hose((p + side * big).into(), (q + side * big * 0.8).into(), big * 1.3, big * 0.26, k.hose, RUB);
        m.joint(b, q.into(), |m| {
            pin(m, q, big, big * 0.88, k.joint);
            pin(m, q, big * 1.3, big * 0.4, "brass");
            m.horn(&[at(q, r, 0.0), at(q, r, 0.12), at(q, r, 0.5), at(q, r, 0.9), at(q, r, 1.0)], &[big * 0.7, big * 0.8, big * 0.44, big * 0.52, big * 0.5], 6, k.bone, k.tint.scale(1.04));
            m.horn(&[(Vec3::from(at(q, r, 0.1)) - side * big * 0.7).into(), (Vec3::from(at(q, r, 0.9)) - side * big * 0.5).into()], &[big * 0.18], 5, "copper", W);
            m.joint(c, r.into(), |m| {
                pin(m, r, big * 0.7, big * 0.66, k.joint);
                hand(m);
            });
        });
    });
}

/// The three of them, side by side: iron in front, wire behind, and in the middle what they were to look at.
fn pans(m: &mut M, k: &Skin) {
    for (i, id) in PAN.into_iter().enumerate() {
        let z = PANS[i];
        m.b(72.0, 0.0, z, 9.0, 3.0, 12.0, k.joint);
        m.taper([72.0, 2.6, z], [73.0, 13.4, z], [5.0, 7.0], [4.0, 12.6], 0.0, k.bone, k.tint);
        for q in LR {
            m.b(80.0, 13.0, z + q * 5.0, 22.0, 2.0, 1.8, k.joint);
        }
        m.joint(id, [90.0, 16.0, z], |m| {
            m.b(82.0, 16.0, z, 19.0, 1.4, 21.0, "brushed");
            for q in LR {
                m.taper([82.0, 16.6, z + q * 10.6], [82.0, 23.0, z + q * 12.0], [19.4, 1.3], [21.0, 1.2], 0.0, "brushed", hx(0xD0C8C0));
                m.b(82.0, 14.6, z + q * 5.0, 17.0, 1.6, 2.6, "steel_dark");
            }
            m.taper([72.4, 16.6, z], [71.4, 23.0, z], [1.3, 21.0], [1.2, 24.0], 0.0, "brushed", hx(0xC0B8B0));
            // (and a little that stays in each)
            for n in 0..7 {
                let h = |j: i64| m.s.h(7400 + i as i64 * 91 + n * 6 + j);
                let (x, z) = (75.0 + 13.0 * h(0), z + (h(1) - 0.5) * 17.0);
                match i {
                    0 => m.r(x, 18.2, z, 1.2 + h(2), 1.0, 2.4 + 1.6 * h(3), [h(4) * 60.0, h(5) * 360.0, 0.0], ["brushed", "rust_plate", "steel"][n as usize % 3], W),
                    1 => m.r(x, 18.2, z, 1.6 + 1.4 * h(2), 1.0, 1.4 + 1.6 * h(3), [h(4) * 40.0, h(5) * 360.0, 0.0], "ceramic", hx([0xE8E0D0, 0x6AA8B0, 0xC05848, 0xE0B860, 0x4A6A92, 0xF0F0F0, 0xB07888][n as usize])),
                    _ => m.horn(&[[x - 3.0, 17.8, z], [x - 1.0, 19.6 + h(2), z + 2.0 * h(3)], [x + 2.0, 18.6, z - 2.0 * h(4)], [x + 4.0, 17.8, z + 1.0]], &[0.4], 4, ["cable_red", "copper", "cable_black"][n as usize % 3], W),
                }
            }
        });
    }
}
const PANS: [f32; 3] = [-34.0, 0.0, 34.0];

/// The small arm, and the glass it looks through.
fn fisher(m: &mut M, k: &Skin) {
    let [a, _, c] = FISHER;
    m.taper([a.x, 7.6, -34.0], [a.x, 44.0, -43.0], [6.0, 5.0], [4.0, 4.0], 0.0, k.joint, W);
    m.horn(&[[a.x, 42.0, -42.6], [a.x, a.y - 1.4, a.z]], &[3.6, 2.8], 7, k.joint, W);
    thin(m, k, ARM, FISHER, 2.3, |m| {
        let [x, y, z] = c.to_array();
        m.round([x, y - 0.6, z], [x, y - 3.0, z], 1.5, 1.9, 7, k.plate, k.coat);
        for (i, id) in NIP.into_iter().enumerate() {
            let (n, q) = (i as f32 * std::f32::consts::TAU / 3.0 + 0.5).sin_cos();
            let at = |r: f32, d: f32| [x + n * r, y - d, z + q * r];
            m.joint(id, at(1.3, 2.8), |m| {
                m.horn(&[at(1.3, 2.6), at(2.6, 5.2), at(2.2, 8.2), at(0.5, 10.6)], &[0.62, 0.55, 0.42, 0.2], 5, "brushed", OILED);
                m.taper(at(1.9, 8.6), at(0.6, 10.7), [1.0, 0.8], [0.6, 0.5], 0.0, "leather", hx(0xD8B8A0));
            });
        }
    });
    let [a, b, c] = LOUPE;
    m.horn(&[[a.x, 52.0, -38.0], [a.x, a.y - 1.0, a.z]], &[2.6, 2.0], 6, k.joint, W);
    m.joint(GLASS[0], a.into(), |m| {
        m.horn(&[[a.x - 2.0, a.y, a.z], [a.x + 2.0, a.y, a.z]], &[1.7], 7, k.joint, W);
        m.spine(a.into(), b.into(), 4, 2.0, [0.0, 0.2, 1.0], 1.0, k.bone, k.tint);
        m.joint(GLASS[1], b.into(), |m| {
            m.horn(&[[b.x - 1.6, b.y, b.z], [b.x + 1.6, b.y, b.z]], &[1.5], 7, k.joint, W);
            m.spine(b.into(), c.into(), 3, 1.8, [0.0, 1.0, 0.2], 1.0, k.bone, k.tint);
            m.joint(GLASS[2], c.into(), |m| {
                // (it looks to the front, as it is drawn)
                let [x, y, z] = [c.x, c.y - 8.6, c.z - 1.0];
                m.horn(&[c.into(), [x, y + 7.6, z]], &[1.3, 1.0], 6, k.joint, W);
                m.lathe([x, y, z], [0.0, 0.0, -1.0], &[[7.0, -1.2], [8.2, -1.2], [8.6, 0.0], [8.2, 1.2], [7.0, 1.2], [6.7, 0.0], [7.0, -1.2]], 14, "brass", OILED);
                m.decal([[x + 6.6, y + 6.6, z - 0.3], [x + 6.6, y - 6.6, z - 0.3], [x - 6.6, y - 6.6, z - 0.3], [x - 6.6, y + 6.6, z - 0.3]], "lens", W);
                m.round([x, y, z + 0.9], [x, y, z + 3.4], 6.6, 3.0, 12, "cast_black", W);
            });
        });
    });
}

/// An eye, by itself. It is glass, and nothing shines in it. It looks to the front.
fn eyeball(m: &mut M, o: Vec3, r: f32, c: u32) {
    m.lathe(o.into(), [0.0, 0.0, -1.0], &[[0.1, -r], [r * 0.72, -r * 0.7], [r, 0.0], [r * 0.72, r * 0.7], [r * 0.5, r * 0.86]], 9, "ceramic", hx(0xF0ECE4));
    m.round([o.x, o.y, o.z - r * 0.80], [o.x, o.y, o.z - r * 0.94], r * 0.54, r * 0.46, 9, "ceramic", hx(c));
    m.round([o.x, o.y, o.z - r * 0.90], [o.x, o.y, o.z - r * 1.0], r * 0.24, r * 0.2, 7, "asphalt", hx(0x181414));
    m.horn(&[[o.x, o.y, o.z + r * 0.8], [o.x + r * 0.3, o.y - r * 0.5, o.z + r * 1.6], [o.x - r * 0.2, o.y - r * 0.9, o.z + r * 2.2]], &[r * 0.22, r * 0.16, r * 0.1], 4, "cable_red", W);
}
/// And a hand. It stands on its wrist.
fn hand(m: &mut M, o: Vec3, c: u32) {
    let c = hx(c);
    let at = |x: f32, y: f32, z: f32| [o.x + x, o.y + y, o.z + z];
    m.taper(at(0.0, -2.6, 0.2), at(0.0, 1.6, 0.0), [2.6, 1.9], [4.4, 1.7], 0.0, "ceramic", c);
    m.round(at(0.0, -3.6, 0.2), at(0.0, -2.4, 0.2), 1.5, 1.4, 7, "steel_dark", W);
    for f in 0..4 {
        let x = f as f32 * 1.2 - 1.8;
        let l = [2.8, 3.5, 3.3, 2.4][f];
        m.horn(&[at(x, 1.4, 0.0), at(x * 1.12, 1.6 + l * 0.5, -0.4), at(x * 1.16, 1.6 + l * 0.9, -1.5), at(x * 1.12, 1.5 + l * 0.86, -2.7)], &[0.68, 0.62, 0.56, 0.38], 5, "ceramic", c.scale(0.98));
        m.b(o.x + x * 1.12, o.y + 1.3 + l * 0.5, o.z - 0.4, 1.4, 0.5, 1.4, "steel_dark");
        m.t(o.x + x * 1.12, o.y + 1.0 + l * 0.86, o.z - 2.5, 0.9, 1.0, 0.8, "rubber", hx(0x5C5256));
    }
    m.horn(&[at(2.0, -0.6, -0.2), at(3.6, 0.8, -1.0), at(3.7, 2.4, -1.8)], &[0.78, 0.66, 0.42], 5, "ceramic", c);
    // (what it held things with. It is worn through in the middle)
    m.taper(at(0.0, -1.6, -0.9), at(0.0, 1.1, -0.9), [2.2, 0.4], [3.4, 0.4], 0.0, "rubber", hx(0x7A7074));
}

/// The ledge, and who is on it. There is a place free, and it has been wiped.
fn ledge(m: &mut M, k: &Skin, on: bool) {
    let (from, to) = (stands(8).x - 6.0, -8.0);
    let (mid, wide) = ((from + to) * 0.5, to - from);
    m.b(mid, LEDGE - 2.0, EDGE + 0.6, wide, 1.6, 10.0, if k.tier < 3 { "dark_planks" } else { "teak_planks" });
    m.t(mid, LEDGE - 0.4, EDGE + 0.2, wide - 1.6, 0.5, 9.2, "velvet", hx(0xA82A30));
    m.t(mid, LEDGE - 3.4, EDGE - 4.6, wide - 2.0, 3.2, 0.5, "velvet", hx(0x9A2428));
    m.b(mid, LEDGE - 6.0, EDGE + 3.6, wide + 2.0, 4.0, 2.6, k.joint);
    for x in [-66.0f32, -40.0, -14.0] {
        m.taper([x, 8.0, -33.0], [x, LEDGE - 5.0, EDGE + 4.6], [4.6, 4.0], [3.4, 3.0], 0.0, k.joint, W);
        m.horn(&[[x, LEDGE - 14.0, EDGE + 6.6], [x, LEDGE - 7.0, EDGE + 1.0], [x, LEDGE - 2.2, EDGE - 3.0]], &[1.5, 1.2, 0.8], 5, k.bone, k.tint);
    }
    // a strip of light over them, on two stalks
    for x in [from + 4.0, to - 4.0] {
        m.horn(&[[x, LEDGE - 2.0, EDGE + 5.0], [x, LEDGE + 11.0, EDGE + 5.6], [x, LEDGE + 14.6, EDGE + 2.6]], &[0.7], 5, "brass", OILED);
    }
    m.b(mid, LEDGE + 14.4, EDGE + 2.0, wide - 6.0, 1.4, 2.4, "steel_dark");
    if on { m.glow(mid, LEDGE + 13.9, EDGE + 1.7, wide - 8.0, 0.6, 1.4, "lamp_warm", hx(0xFFE0B0)) } else { m.b(mid, LEDGE + 13.9, EDGE + 1.7, wide - 8.0, 0.6, 1.4, "glass_dark") }
    // ---- in the order it has found them. All of them look to the front
    let y = LEDGE + 0.1;
    let at = |i: usize| stands(i).x;
    // half of somebody's face
    m.mask([at(8), y + 5.4, EDGE + 1.0], turned(-12.0, 0.0, 0.0), 8.4, "ceramic", hx(0xD8C8B8));
    // three fingers, by their length
    for (n, l) in [3.4f32, 4.4, 5.4].into_iter().enumerate() {
        let x = at(7) + (n as f32 - 1.0) * 1.7;
        m.horn(&[[x, y, EDGE], [x, y + l * 0.55, EDGE], [x, y + l, EDGE - 0.4]], &[0.72, 0.66, 0.44], 6, "ceramic", hx([0xE8DCCC, 0x8A6A58, 0xC8D8E0][n]));
        m.b(x, y + l * 0.44, EDGE, 1.5, 0.5, 1.5, "steel_dark");
    }
    // (the second of the two it plays with is at the seventh place, the first at the fourth)
    m.joint(THING[1], (stands(HOME[1]) + Vec3::Y * 2.0).into(), |m| eyeball(m, stands(HOME[1]) + Vec3::Y * 2.0, 2.3, 0x3A78B8));
    for (n, i) in [5usize, 4].into_iter().enumerate() {
        let o = stands(i) + Vec3::Y * 2.0;
        m.b(o.x, y, o.z, 2.6, 0.6, 2.6, "brass");
        m.joint(STARE[n], o.into(), |m| eyeball(m, o, [2.2, 2.0][n], [0x6A4A28, 0x4A8A58][n]));
    }
    m.joint(THING[0], (stands(HOME[0]) + Vec3::Y * 3.0).into(), |m| hand(m, stands(HOME[0]) + Vec3::Y * 3.0, 0xE8B090));
    // teeth, all of them; an ear; and the place that is free
    for q in LR {
        for n in 0..5 {
            let a = (n as f32 - 2.0) * 0.52;
            m.b(at(2) + a.sin() * 2.2, y + 0.9 + q * 0.75 - 0.6, EDGE - a.cos() * 1.6 + 1.0, 0.8, 1.2, 0.7, "bone_brick");
        }
        m.t(at(2), y + 0.9 + q * 1.5 - 0.6, EDGE + 0.8, 4.4, 0.9, 2.4, "plastic", hx(0xA05858));
    }
    m.horn(&[[at(1) - 0.6, y, EDGE], [at(1) + 0.9, y + 1.0, EDGE], [at(1) + 1.3, y + 3.0, EDGE], [at(1) + 0.2, y + 4.4, EDGE], [at(1) - 1.2, y + 3.6, EDGE + 0.2]], &[0.9, 0.75, 0.7, 0.65, 0.5], 5, "ceramic", hx(0xE0B8A0));
    m.round([at(1), y + 2.2, EDGE + 0.6], [at(1), y + 2.2, EDGE - 0.2], 1.5, 1.2, 7, "ceramic", hx(0xC89880));
    m.t(at(0), y, EDGE, 4.4, 0.12, 4.4, "velvet", hx(0xD0484C));
}

/// Whatever else there is about it.
fn left_there(m: &mut M, k: &Skin, on: bool) {
    // somebody comes here to listen. There is a box to sit on, turned to it
    m.b(-30.0, 0.0, -45.0, 13.0, 11.0, 10.0, "crate");
    m.t(-30.0, 11.0, -45.0, 11.0, 1.2, 9.0, "cloth", hx(0x6A7A62));
    m.lathe([-20.0, 0.0, -46.0], [0.0, 1.0, 0.0], &[[2.0, 0.0], [2.3, 4.6], [1.9, 4.6], [1.7, 1.0], [0.1, 1.0]], 8, "tin", hx(0xC8C0B0));
    // a sieve, and a shovel
    m.r(-87.0, 11.9, -30.0, 1.6, 22.0, 17.0, [0.0, 0.0, -12.0], "bio_grate", W);
    for q in LR {
        m.r(-87.0, 11.9, -30.0 + q * 8.4, 2.6, 23.0, 1.6, [0.0, 0.0, -12.0], "grey_planks", W);
        m.r(-87.0 + q * 2.3, 11.9 + q * 11.0, -30.0, 2.6, 1.6, 18.0, [0.0, 0.0, -12.0], "grey_planks", W);
    }
    // sacks of it, for whoever has a use for that. They are filled by colour
    for (i, (x, z, w, c)) in [(-88.0f32, -4.0f32, 8.0f32, 0x6AA8B0u32), (-89.0, 6.0, 7.4, 0xC05848), (-86.0, 15.4, 8.4, 0xE8E0D0)].into_iter().enumerate() {
        m.horn(&[[x, 0.0, z], [x + 0.4, 5.0, z], [x, 11.0, z + 0.4], [x - 0.3, 14.6, z]], &[w * 0.52, w * 0.62, w * 0.56, w * 0.44], 8, "sackcloth", hx(0xD8C8A8).scale(1.0 - 0.06 * i as f32));
        m.round([x - 0.3, 13.4, z], [x - 0.3, 15.4, z], w * 0.40, w * 0.18, 8, "ceramic", hx(c));
    }
    m.bar([-76.0, 1.0, 44.0], [-68.0, 62.0, 39.0], 1.3, "grey_planks", W);
    m.taper([-76.6, 0.2, 44.4], [-74.4, 13.0, 43.2], [1.0, 9.0], [1.4, 10.0], 0.0, "rust_plate", W);
    if on {
        m.caged([PIN.x, 62.0, 40.0], 2.6, hx(0xFFB060), true);
        m.quick(Motion::Fall { by: 26.0, every: 1.9, at: 0.3 }, [18.0, 30.0, 27.0], |m| m.t(18.0, 30.0, 27.0, 0.8, 0.8, 0.8, "ceramic", hx(0x6AA8B0)));
    } else {
        m.caged([PIN.x, 62.0, 40.0], 2.6, W, false);
    }
    m.horn(&[[PIN.x, 57.0, 38.0], [PIN.x, 60.0, 40.0]], &[1.4], 6, k.joint, W);
}

// ---------------------------------------------------------------------------------------- what it does

/// In every beat it is said which of the two it plays with is out (or neither), and from how far to how far the gravel has got: nought at the high end, seven at the low one.
fn says(odd: u8, a: u8, b: u8) -> u8 {
    odd << 6 | a << 3 | b
}
/// Which of the two.
fn odd(c: &Cue) -> Option<usize> {
    match c.beat.what { IDLE | TIP | LAST | FOLD => None, _ => ((c.beat.arg >> 6) as usize).checked_sub(1) }
}
/// How far the gravel has got.
fn gone(c: &Cue) -> f32 {
    let (a, b) = ((c.beat.arg >> 3 & 7) as f32, (c.beat.arg & 7) as f32);
    match c.beat.what { IDLE | WAKE => 0.0, TIP | LAST | FOLD => 7.0, POUR => c.from(0.40, 1.0), _ => a + (b - a) * c.from(0.0, 1.0) }
}

/// Once along the whole of it, or twice.
fn parting(l: &Cargo, r: &mut Rng, rounds: usize) -> Vec<Beat> {
    if l.sort != Sort::Loose {
        return vec![];
    }
    let mut v = vec![Beat::of(WAKE, says(0, 0, 0), r.range(3.4, 4.4)), Beat::of(POUR, says(0, 0, 1), r.range(2.8, 3.6))];
    // (it does not find anything every time. When it does it is because it has put it there)
    let mut o = if r.chance(0.7) { 1 + r.below(2) as u8 } else { 0 };
    if o > 0 {
        v.push(Beat::of(HIDE, says(o, 1, 1), WHOLE));
    }
    for i in 0..rounds {
        v.push(Beat::of(TUMBLE, says(o, 1, 2), r.range(2.8, 4.2)));
        if r.chance(0.5) {
            v.push(Beat::of(TUMBLE, says(o, 2, 2), r.range(2.4, 3.6)));
        }
        if o > 0 && r.chance(0.6) {
            v.push(Beat::of(ODD, says(o, 2, 3), WHOLE));
        } else {
            v.push(Beat::of(TUMBLE, says(o, 2, 3), r.range(2.6, 3.8)));
        }
        v.push(Beat::of(TUMBLE, says(o, 3, 4), r.range(2.8, 4.0)));
        if i + 1 < rounds {
            // the low end is lifted, and all of it runs back to where it began
            v.push(Beat::of(BACK, says(o, 4, 1), r.range(5.4, 6.8)));
        }
    }
    let fish = |v: &mut Vec<Beat>, r: &mut Rng, o: &mut u8, q: u8| if *o > 0 {
        v.push(Beat::of(FISH, says(*o, q, q), WHOLE));
        v.push(Beat::of(LOOKS, says(*o, q, q), r.range(3.4, 5.4)));
        v.push(Beat::of(PLACE, says(*o, q, q), r.range(3.6, 4.8)));
        *o = 0;
    };
    let first = r.chance(0.5);
    if first {
        fish(&mut v, r, &mut o, 4);
    }
    v.push(Beat::of(PART, says(o, 4, 6), r.range(3.6, 5.0)).does(Does::Own(1)).at(0.7));
    if r.chance(0.4) {
        fish(&mut v, r, &mut o, 6);
    }
    // ---- the wire, the iron and the shell, in whatever order they come
    let mut three = [DRAW, SHED, SPILL];
    r.shuffle(&mut three);
    for (i, what) in three.into_iter().enumerate() {
        let q = if i == 2 { 7 } else { 6 };
        let (does, secs) = match what { DRAW => (3, r.range(4.0, 5.2)), SHED => (1, r.range(2.6, 3.4)), _ => (2, r.range(2.6, 3.4)) };
        if what == DRAW && r.chance(0.7) {
            // it goes through it once first, only to have it smooth
            v.push(Beat::of(DRAW, says(o, 6, 6), r.range(3.4, 4.4)));
        }
        v.push(Beat::of(what, says(o, 6, q), secs).does(Does::Copies(does)).at(0.80));
    }
    fish(&mut v, r, &mut o, 7);
    let mut pans = [1u8, 2, 3];
    r.shuffle(&mut pans);
    for h in pans {
        v.push(Beat::of(TIP, h, r.range(1.8, 2.6)).does(Does::Gives(h, h)).at(0.56));
    }
    // (and what there was at first has become of all three: that goes with the iron)
    v.push(Beat::of(LAST, r.below(3) as u8, r.range(1.8, 2.4)).does(Does::Gives(0, 1)).at(0.56));
    v.push(Beat::of(FOLD, r.below(3) as u8, r.range(3.4, 4.4)));
    v
}
fn once(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    parting(l, r, 1)
}
fn twice(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    parting(l, r, 2)
}

// ---------------------------------------------------------------------------------------- how it stands

/// How fast it goes round, degrees a second: by itself, and when there is anything in it.
const SLOW: f32 = 9.0;
const FAST: f32 = 90.0;
/// How long it is about it when it stops for something, seconds; and between which moments of that it stands still.
const WHOLE: f32 = 7.0;
const STILL: [f32; 2] = [0.36, 0.66];

fn soft(k: f32, a: f32, b: f32) -> f32 {
    ease(((k - a) / (b - a)).clamp(0.0, 1.0))
}
/// How far round the drum is, degrees. When it works that goes by the clock, and by nothing else, so that nobody sees where a beat ends. When something is
/// to be put in or taken out it comes to rest with one of the three gaps just in front, and is then where it would have been in any case.
fn spun(c: &Cue) -> f32 {
    let at = |w: f32, t: f32| ((w as f64 * t as f64).rem_euclid(360.0)) as f32;
    let run = |a: f32, b: f32, v0: f32, v1: f32, secs: f32, k: f32| a + (b - a) * k * k * (3.0 - 2.0 * k) + secs * (v0 * k * (1.0 - k) * (1.0 - k) - v1 * k * k * (1.0 - k));
    let (t, secs, k) = (c.t - c.since(), c.beat.secs, c.k);
    match c.beat.what {
        IDLE => at(SLOW, c.t),
        WAKE => { let a = at(SLOW, t); run(a, a + 70.0 + (at(FAST, t + secs) - a - 70.0).rem_euclid(360.0), SLOW, FAST, secs, k) }
        FOLD => { let a = at(FAST, t); run(a, a + 70.0 + (at(SLOW, t + secs) - a - 70.0).rem_euclid(360.0), FAST, SLOW, secs, k) }
        HIDE | ODD | FISH => {
            let (a, m) = halts(c);
            if k < STILL[0] {
                run(a, m, FAST, 0.0, secs * STILL[0], k / STILL[0])
            } else if k < STILL[1] {
                m
            } else {
                run(m, a + (FAST * secs).rem_euclid(360.0), 0.0, FAST, secs * (1.0 - STILL[1]), (k - STILL[1]) / (1.0 - STILL[1]))
            }
        }
        _ => at(FAST, c.t),
    }
}
/// Where it was when it began to stop, and where it stops.
fn halts(c: &Cue) -> (f32, f32) {
    let a = ((FAST as f64 * (c.t - c.since()) as f64).rem_euclid(360.0)) as f32;
    (a, a + 92.0 + (HALT - a - 92.0).rem_euclid(120.0))
}
/// How far the low end of it has been lifted, degrees.
fn lifted(c: &Cue) -> f32 {
    if c.is(BACK) { 12.0 * c.over(0.04, 0.36, 0.66, 0.96) } else { 0.0 }
}
/// How much there is in it, 0..1.
fn holds(c: &Cue) -> f32 {
    match c.beat.what { IDLE | WAKE | FOLD => 0.0, POUR => c.from(0.50, 1.0), TIP | LAST => 0.0, _ => 1.0 - soft(gone(c), 4.5, 7.0) }
}

/// Where a handful of it is: it is lifted by one of the shelves, and lets go half way up, and falls, and lies there until the next one comes.
fn grain(c: &Cue, i: usize) -> Vec3 {
    let a = (spun(c) + 60.0 * (i % 6) as f32 + 30.0 - 180.0).rem_euclid(360.0);
    let s = (10.0 + 15.2 * gone(c) + ((i * 37) % 31) as f32 - 15.0).clamp(7.0, 130.0);
    falls(s, a)
}
/// The same for anything that is so far round from the bottom of it.
fn falls(s: f32, a: f32) -> Vec3 {
    const UP: f32 = 104.0;
    const DOWN: f32 = 140.0;
    let r = R - 6.0;
    if a < UP {
        spot(s, 180.0 + a, r)
    } else if a < DOWN {
        let k = (a - UP) / (DOWN - UP);
        let (from, to) = (spot(s, 180.0 + UP, r), spot(s, 192.0, r));
        Vec3::new(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k * k, from.z + (to.z - from.z) * k)
    } else {
        spot(s, 192.0 - 12.0 * (a - DOWN) / (360.0 - DOWN), r)
    }
}

/// How far below the wrist the tips of the small arm are.
const TIPS_AT: f32 = 10.2;
/// Where it holds something up to look at it.
const SHOWN: Vec3 = Vec3::new(-5.0, 80.0, -58.0);

/// Where one of the two is, and how it is turned: on the ledge, in the drum, or between the tips of the arm.
fn thing(c: &Cue, i: usize) -> (Vec3, Quat) {
    let home = stands(HOME[i]) + Vec3::Y * [3.0, 2.0][i];
    if odd(c) != Some(i) {
        return (home, looks_round(c, home, i));
    }
    let (u, _) = along();
    // looking out: the eye straight, and the hand as one lays it against a window
    let out = if i == 0 { Quat::from_rotation_x(-0.22) } else { looks_round(c, spot(GAP, FRONT, R), i) };
    let gap = spot(GAP, FRONT, if i == 0 { R + 0.6 } else { R - 1.4 });
    // (so far round it lies, when it lies at the bottom)
    const LIES: f32 = 190.0;
    let lying = |a: f32| (spot(GAP, a, R - 3.6), Quat::from_axis_angle(u, (a - FRONT).to_radians()) * out);
    let rides = || {
        let (_, m) = halts(c);
        let a = FRONT - (m - spun(c));
        if a <= LIES {
            lying(LIES)
        } else if a <= FRONT {
            let k = soft(a, 230.0, FRONT);
            let (p, q) = lying(a);
            (p.lerp(gap, k), q)
        } else {
            // on a little, and it lets go, and falls back
            let d = a - FRONT;
            let k = ((d - 20.0) / 34.0).clamp(0.0, 1.0);
            let from = spot(GAP, FRONT + d.min(20.0), R - 1.4);
            let to = spot(GAP, LIES, R - 3.6);
            let p = Vec3::new(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k * k, from.z + (to.z - from.z) * k);
            (p, Quat::from_axis_angle(u, (d.min(20.0) + (LIES - FRONT - 20.0) * k).to_radians()) * out)
        }
    };
    match c.beat.what {
        HIDE => {
            // up from its place, past the glass, to the gap; and in
            let up = home + Vec3::new(4.0, 15.0, -8.0);
            let front = spot(GAP, FRONT, R + 13.0);
            let k = c.k;
            if k < 0.60 {
                let p = home.lerp(up, soft(k, 0.13, 0.24)).lerp(front, soft(k, 0.22, 0.42)).lerp(spot(GAP, FRONT, R - 6.0), soft(k, 0.44, 0.55));
                (p, Quat::IDENTITY.slerp(out, soft(k, 0.20, 0.44)))
            } else {
                let f = ((k - 0.60) / 0.07).clamp(0.0, 1.0);
                let (from, (to, lies)) = (spot(GAP, FRONT, R - 6.0), lying(LIES));
                (Vec3::new(from.x + (to.x - from.x) * f, from.y + (to.y - from.y) * f * f, from.z + (to.z - from.z) * f), out.slerp(lies, f))
            }
        }
        ODD => rides(),
        FISH => {
            let (p, q) = if c.k < 0.5 { rides() } else { (gap, out) };
            let front = spot(GAP, FRONT, R + 13.0);
            let p = p.lerp(front, c.from(0.52, 0.64)).lerp(SHOWN, c.from(0.66, 0.94));
            (p, q.slerp(Quat::IDENTITY, c.from(0.64, 0.92)))
        }
        LOOKS => {
            // once all the way round; and then it is held out to whoever is there, so that they can see it too
            let show = c.over(0.62, 0.76, 0.88, 1.0);
            let to = c.eye.map_or(Vec3::NEG_Z, |e| (e - SHOWN).normalize_or(Vec3::NEG_Z));
            (SHOWN + Vec3::new(0.0, 0.7 * c.sway(0.4, 0.0) * hump(c.k), 0.0) + to * 11.0 * show, Quat::from_rotation_y(std::f32::consts::TAU * c.from(0.08, 0.62)) * Quat::IDENTITY.slerp(Quat::from_rotation_y((-to.x).atan2(-to.z)), show))
        }
        PLACE => {
            let up = home + Vec3::new(3.0, 13.0, -9.0);
            (SHOWN.lerp(up, c.from(0.04, 0.32)).lerp(home, c.from(0.30, 0.48)), Quat::from_rotation_y(0.26 * (1.0 - c.from(0.56, 0.68))) )
        }
        _ => {
            // it rocks there, among the rest
            let (p, q) = lying(LIES + 5.0 * c.sway(0.5, 0.2 * i as f32) * hump(c.k));
            (p, q)
        }
    }
}
/// An eye turns to whoever is there, as far as it can. (There is a little current in it yet. Nobody is behind it.) A hand does not.
fn looks_round(c: &Cue, from: Vec3, i: usize) -> Quat {
    if i == 0 {
        return Quat::IDENTITY;
    }
    let to = c.eye.unwrap_or(Vec3::new(40.0 * c.sway(0.033, 0.2 * i as f32) - 30.0, 60.0 + 16.0 * c.sway(0.047, 0.0), -140.0));
    let w = (to - from).normalize_or(Vec3::NEG_Z);
    let yaw = (-w.x).atan2(-w.z).clamp(-1.1, 1.1);
    // (it goes by little steps)
    let late = 0.05 * (c.now * 2.3 + i as f32).sin().max(0.0).powi(8);
    Quat::from_rotation_y(yaw + late) * Quat::from_rotation_x(w.y.clamp(-0.6, 0.6).asin())
}

/// Where the tips of the small arm are, which way they point, and how far they are open: nought is shut on something.
#[derive(Clone, Copy)]
struct Tips {
    at: Vec3,
    way: Vec3,
    open: f32,
}
impl Tips {
    fn new(at: Vec3, way: Vec3, open: f32) -> Tips {
        Tips { at, way, open }
    }
    fn to(self, o: Tips, k: f32) -> Tips {
        Tips { at: self.at.lerp(o.at, k), way: self.way.lerp(o.way, k).normalize_or(o.way), open: self.open + (o.open - self.open) * k }
    }
}
fn fishes(c: &Cue) -> Tips {
    let down = Vec3::new(0.0, -0.80, 0.60);
    let into = -(spot(GAP, FRONT, 1.0) - spot(GAP, 0.0, 0.0)).normalize();
    // along the row, slowly, and every now and then down to one of them, to put it a hair further to the left
    let dips = hump(((c.t / 9.0).fract() * 9.0 / 2.6).min(1.0));
    let idle = Tips::new(Vec3::new(-36.0 + 24.0 * c.sway(0.021, 0.1), LEDGE + 17.0 - 8.4 * dips, EDGE - 5.0 + 2.6 * dips), down, 0.6 - 0.3 * dips);
    let Some(i) = odd(c) else { return idle };
    let k = c.k;
    let at = thing(c, i).0;
    let home = stands(HOME[i]) + Vec3::Y * [3.8, 2.0][i];
    match c.beat.what {
        // it takes hold of it; and before it does anything with it, it waits a moment
        HIDE if k < 0.13 => idle.to(Tips::new(home + Vec3::Y * 0.4, down, 0.9), soft(k, 0.0, 0.10)).to(Tips::new(home + Vec3::Y * 0.4, down, 0.0), soft(k, 0.10, 0.13)),
        HIDE if k < 0.60 => Tips::new(at + Vec3::Y * 1.2 * (1.0 - soft(k, 0.2, 0.4)) * [1.0, 0.3][i], down.lerp(into, soft(k, 0.24, 0.42)).normalize(), 0.9 * soft(k, 0.56, 0.60)),
        HIDE => Tips::new(spot(GAP, FRONT, R - 6.0), into, 0.9).to(Tips::new(spot(GAP, FRONT, R + 14.0), into, 0.7), soft(k, 0.60, 0.70)).to(idle, soft(k, 0.72, 1.0)),
        // it is there before the other is, and waits for it with its fingers open
        FISH if k < 0.47 => idle.to(Tips::new(spot(GAP, FRONT, R + 12.0), into, 1.0), c.from(0.04, 0.34)).to(Tips::new(at, into, 1.0), c.from(0.38, 0.47)),
        FISH => Tips::new(at, into.lerp(down, c.from(0.64, 0.92)).normalize(), 1.0 - c.from(0.47, 0.51)),
        LOOKS => Tips::new(at, down, 0.0),
        PLACE if k < 0.50 => Tips::new(at + Vec3::Y * 0.6, down, 0.8 * c.from(0.46, 0.50)),
        // it is not quite straight; and now it is
        PLACE => Tips::new(home + Vec3::Y * 0.6, down, 0.8).to(Tips::new(home + Vec3::new(2.2 - 2.0 * c.from(0.56, 0.68), 1.6 + 5.0 * c.from(0.70, 0.80), -1.6), down, 0.5), c.from(0.50, 0.56)).to(idle, c.from(0.78, 1.0)),
        _ => idle,
    }
}

/// Where the middle of the glass is, and what it is held to.
fn peers(c: &Cue) -> (Vec3, Vec3) {
    let there = c.eye.unwrap_or(Vec3::new(-30.0 + 70.0 * c.sway(0.031, 0.0), 58.0, -140.0));
    let tip = fishes(c).at;
    // most of the time it looks at whoever is there; and then again at what the arm is doing
    let row = soft(c.sway(0.045, 0.3), 0.35, 0.75);
    let by = Vec3::new(tip.x.clamp(-54.0, -14.0) * 0.5 - 17.0, LEDGE + 19.0 + 1.2 * c.sway(0.14, 0.0), EDGE - 7.0);
    let idle = (by, there.lerp(Vec3::new(tip.x, LEDGE + 3.0, EDGE), row));
    let mix = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k));
    match c.beat.what {
        // it looks at them before it does it, as if it mattered whether anybody sees
        HIDE => mix(idle, (Vec3::new(-24.0, LEDGE + 22.0, EDGE - 9.0), there), c.over(0.0, 0.08, 0.24, 0.34)),
        ODD => mix(idle, (Vec3::new(-14.0, LEDGE + 24.0, EDGE - 5.0), spot(GAP, FRONT, R)), c.over(0.20, 0.36, 0.66, 0.80)),
        FISH => mix(idle, (Vec3::new(-20.0, 80.0, -57.0), SHOWN), c.from(0.60, 0.92)),
        LOOKS => {
            let near = (Vec3::new(-19.0 + 1.6 * hump(c.k), 80.0, -57.0), thing(c, odd(c).unwrap_or(0)).0);
            mix(near, (Vec3::new(-20.0, 81.0, -57.0), there), c.over(0.68, 0.80, 0.90, 1.0))
        }
        PLACE => {
            // and then along the whole row, from one end to the other
            let x = -10.0 - 50.0 * c.from(0.54, 0.96);
            let along = (Vec3::new((x + 6.0).max(-52.0), LEDGE + 17.0, EDGE - 11.0), Vec3::new(x, LEDGE + 3.0, EDGE));
            mix((Vec3::new(-20.0, 80.0, -57.0), SHOWN.lerp(stands(4), c.from(0.0, 0.4))), along, c.from(0.40, 0.56))
        }
        _ => idle,
    }
}

/// The comb: where the wrist of that is, how it is turned, how long what hangs from it is, and how far that has fallen.
fn combs(c: &Cue) -> (Vec3, Quat, f32, f32) {
    let rest = Vec3::new(66.0 + 1.0 * c.sway(0.08, 0.0), 116.0 + 1.4 * c.sway(0.11, 0.3), 20.0);
    if !c.is(DRAW) {
        return (rest, Quat::from_rotation_z(0.10 * c.sway(0.07, 0.0)), 0.02, 0.0);
    }
    let last = c.beat.does != Does::Nothing;
    let (_, up) = along();
    // in through the bars, high up and a little behind; and then slowly up and over, as with somebody's hair
    let root = spot(112.0, 32.0, R - 2.0);
    let (over, deep) = (root + up * 26.0, root + up * 15.0);
    let high = Vec3::new(66.0, 137.0, 24.0);
    let lean = Quat::from_rotation_x(0.36);
    let k = c.k;
    let drawn = soft(k, 0.34, if last { 0.60 } else { 0.72 });
    let at = rest.lerp(over, soft(k, 0.10, 0.25)).lerp(deep, soft(k, 0.24, 0.32)).lerp(high, drawn);
    let turn = Quat::IDENTITY.slerp(lean, soft(k, 0.10, 0.25)).slerp(Quat::from_rotation_z(-0.5), drawn);
    let long = 0.05 + 0.95 * soft(k, 0.33, 0.60);
    if last {
        // over the pan behind with it, and there it is let go, all at once
        let pan = Vec3::new(82.0, 92.0, 34.0);
        let falls = ((k - 0.74) / 0.07).clamp(0.0, 1.0);
        (at.lerp(pan, soft(k, 0.56, 0.72)).lerp(rest, soft(k, 0.84, 1.0)), turn.slerp(Quat::IDENTITY, soft(k, 0.56, 0.70)), long * (1.0 - 0.96 * soft(k, 0.80, 0.84)), falls * falls)
    } else {
        // it is let slide back in. It was only to have it smooth
        (at.lerp(rest, soft(k, 0.80, 1.0)), turn.slerp(Quat::IDENTITY, soft(k, 0.8, 1.0)), long * (1.0 - 0.96 * soft(k, 0.74, 0.86)), 0.0)
    }
}

/// How far one of the pans has come out, 0..1, and how far it is tipped over then.
fn tips(c: &Cue, i: usize) -> (f32, f32) {
    let mine = c.is(TIP) && c.beat.arg as usize == i + 1 || c.is(LAST) && i == 0;
    if mine { (c.over(0.04, 0.44, 0.84, 1.0), c.over(0.60, 0.76, 0.84, 0.96)) } else { (0.0, 0.0) }
}
/// Where in a pan it lies.
fn bed(j: &Joints, i: usize) -> Vec3 {
    j.point(PAN[i], [83.0, 21.2, PANS[i]])
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let (u, _) = along();
    // ---- the drum, and what it lies on
    let a = spun(c);
    j.turn(CRADLE, Vec3::Z, lifted(c));
    j.turn(DRUM, u, a);
    for i in 0..4 {
        j.turn(ROLLER + i, u, -a * 5.0);
    }
    j.turn(PINION, u, -a * 6.0 + 9.0);
    for (i, a) in [212.0f32, 148.0].into_iter().enumerate() {
        let top = spot(108.0, a, 45.0);
        let foot = Vec3::new(top.x + 3.0, 9.0, top.z);
        j.ram(LIFT[i][0], LIFT[i][1], (top - foot).normalize(), foot, j.point(CRADLE, top.to_array()));
    }
    // ---- the tray lies there and waits; and what is laid on it, it throws in
    let up = match b.what { POUR => c.over(0.06, 0.52, 0.72, 1.0), _ => 0.0 };
    j.turn(TRAY, Vec3::Z, 86.0 - 108.0 * up + 0.5 * c.sway(0.17, 0.0) + if c.is(POUR) { 3.0 * (c.t * 40.0).sin() * hump((c.k - 0.5) / 0.2) } else { 0.0 });
    // ---- what is in the drum
    let full = holds(c);
    for i in 0..GRAINS {
        let id = GRAIN + i as u8;
        let there = Vec3::from(drawn_at(i));
        // (two or three of them always stay behind)
        let some = if i < 3 { 0.55 } else { 0.0 };
        let big = soft(full * GRAINS as f32 - i as f32, 0.0, 1.0).max(some);
        j.slide(id, grain(c, i) - there).size(id, Vec3::splat(big.max(0.02)));
        j.turn(id, Vec3::new(0.6, 0.3, 0.7), a * (1.0 + 0.2 * i as f32));
    }
    {
        let s = (12.0 + 14.6 * gone(c)).clamp(30.0, 104.0);
        let big = full.max(0.12);
        // (dragged up a little at the side, and slipping back)
        let up = 5.0 * full * (1.0 + 0.5 * c.sway(0.7, 0.0));
        j.slide(BED, spot(s, 190.0 + up, R - 3.0) - spot(BEDDED, 190.0, R - 3.0)).turn(BED, u, up);
        j.size(BED, Vec3::new(0.4 + 0.6 * big, big, big));
    }
    // ---- the magnets go round for ever. What sticks to them has been picked up beside the ribs, and is scraped off at the end
    let takes = match b.what { PART => c.from(0.10, 0.5), FISH | LOOKS | PLACE | DRAW | SHED | SPILL if (b.arg & 7) >= 6 => 1.0, TIP | LAST => 1.0 - soft(c.k, 0.0, 1.0) * if c.is(LAST) { 1.0 } else { 0.0 }, _ => 0.0 };
    let l = (RUNS[1] - RUNS[0]).length();
    for i in 0..LINKS {
        let id = LINK + i as u8;
        let d = i as f32 * round_trip() / LINKS as f32;
        let went = (d + c.t * 8.0).rem_euclid(round_trip());
        let ((from, ..), (p, e, o)) = (track(d), track(went));
        j.slide(id, p - from);
        j.face(id, both(Vec3::X, Vec3::NEG_Y, e, o), 1.0);
        let on = soft(went, 8.0, l * 0.75) * (1.0 - soft(went, l - 3.0, l + 3.0));
        let on = on * (0.25 + 0.75 * takes) * (0.8 + 0.4 * (i as f32 * 2.3).sin().abs());
        j.size(CLUNG + i as u8, Vec3::splat(on.max(0.02)));
    }
    for w in WHEEL {
        j.turn(w, Vec3::Z, (c.t * 8.0 / TURNS).to_degrees());
    }
    // ---- the comb
    let (at, turn, long, fell) = combs(c);
    j.reach(COMB, at, Vec3::new(0.25, 0.9, 0.35));
    j.face(COMB[2], turn, 1.0);
    let root = if c.is(DRAW) && c.k < 0.62 { spot(112.0, 32.0, R - 2.0) } else { j.pivot(HANK) - Vec3::Y * 40.0 + Vec3::new(4.0 * c.sway(0.8, 0.0), 0.0, 3.0 * c.sway(0.7, 0.3)) };
    let taut = if c.is(DRAW) && c.k < 0.62 { ((root - j.pivot(HANK)).length() / 40.0).max(0.05).min(long.max(0.05)) } else { long };
    j.aim(HANK, Vec3::NEG_Y, root, 1.0).size(HANK, Vec3::new(long.max(0.05).sqrt(), taut, long.max(0.05).sqrt()));
    if fell > 0.0 {
        let turn = Quat::from_mat3a(&j.at(COMB[2]).matrix3).normalize();
        j.slide(HANK, turn.inverse() * Vec3::NEG_Y * 34.0 * fell);
    }
    // ---- the pans
    for (i, id) in PAN.into_iter().enumerate() {
        let (out, over) = tips(c, i);
        let shakes = match b.what { SHED if i == 0 => 1.0, SPILL if i == 1 => 1.0, _ => 0.0 } * hump(c.k);
        j.slide(id, Vec3::new(17.0 * out, 2.8 * out + 0.3 * shakes * (c.t * 63.0).sin(), 0.0)).turn(id, Vec3::Z, -34.0 * over);
    }
    // ---- the small arm, the glass, and those on the ledge
    let Tips { at: tip, way, open } = fishes(c);
    j.reach(ARM, tip - way * TIPS_AT, Vec3::new(0.62, 0.30, -0.70));
    j.face(ARM[2], both(Vec3::NEG_Y, Vec3::NEG_Z, way, Vec3::new(0.0, -way.z, way.y).normalize_or(Vec3::NEG_Z)), 1.0);
    for (i, id) in NIP.into_iter().enumerate() {
        let (n, q) = (i as f32 * std::f32::consts::TAU / 3.0 + 0.5).sin_cos();
        j.turn(id, Vec3::new(q, 0.0, -n), 2.0 + 17.0 * open + 0.8 * c.sway(0.6, i as f32 * 0.3));
    }
    let (at, onto) = peers(c);
    j.reach(GLASS, at + Vec3::Y * 8.6, Vec3::new(-0.3, 0.8, 0.5));
    let w = (onto - at).normalize_or(Vec3::NEG_Z);
    j.face(GLASS[2], Quat::from_rotation_y((-w.x).atan2(-w.z)) * Quat::from_rotation_x(w.y.clamp(-0.94, 0.94).asin() * 0.8) * Quat::from_rotation_z(0.12 * c.sway(0.09, 0.2)), 1.0);
    for i in 0..2 {
        let (p, q) = thing(c, i);
        let home = stands(HOME[i]) + Vec3::Y * [3.0, 2.0][i];
        j.slide(THING[i], p - home).face(THING[i], q, 1.0);
        let o = stands([5, 4][i]) + Vec3::Y * 2.0;
        j.face(STARE[i], looks_round(c, o, i + 1), 1.0);
    }
}

/// How large a heap of each of them there is, halves.
fn heap(l: &Cargo, hand: u8) -> Vec3 {
    [Vec3::new(8.0, 4.0, 8.0), Vec3::new(6.6, 3.2, 7.4), Vec3::new(8.0, 3.8, 8.0), Vec3::new(7.4, 3.6, 7.0)][hand.min(3) as usize] * (l.kilos / 62.0).cbrt().clamp(0.6, 1.15)
}
/// Where it lies when it is brought.
const BROUGHT: Vec3 = Vec3::new(-96.0, 100.0, 0.0);

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if hand > 3 || hand > 0 && !c.has(hand) {
        return None;
    }
    let whole = heap(&l, hand) / l.half.max(Vec3::splat(0.5));
    let (at, big) = if hand > 0 {
        // ---- it has been running in for a while, and there is more and more of it
        let i = hand as usize - 1;
        let big = if matches!(c.beat.what, DRAW | SHED | SPILL) && c.beat.does == Does::Copies(hand) { 0.4 + 0.6 * c.from(0.80, 1.0) } else { 1.0 };
        (bed(j, i), big)
    } else {
        match c.beat.what {
            IDLE | WAKE => (BROUGHT, 1.0),
            POUR => {
                // up with the tray, over the edge, and in
                let on = j.at(TRAY) * glam::Affine3A::from_translation(TIPS) * glam::Affine3A::from_rotation_z(-86.0f32.to_radians());
                let lies = on.transform_point3(BROUGHT - TIPS);
                let k = c.from(0.34, 0.62);
                (lies.lerp(Vec3::new(-68.0, 86.0, 1.0), k), 1.0 - 0.98 * c.from(0.44, 0.66))
            }
            // (from then on it is all over the drum, and not in any one place)
            _ => {
                let k = ((gone(c) - 1.0) / 6.0).clamp(0.0, 1.0);
                (Vec3::new(-68.0, 86.0, 1.0).lerp(bed(j, 0), k), 0.02)
            }
        }
    };
    Some(Grip { at: place(at, Quat::IDENTITY), held: Held { size: whole * big, ..Held::default() } })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let mut add = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| if much > 0.02 { out.push(Fx { what, at, way, much, hue }) };
    let b = c.beat;
    // ---- the light over the ledge, and the lamp at the side
    add(Stuff::Glow, Vec3::new(-38.0, LEDGE + 11.0, EDGE - 6.0), Vec3::X * 62.0, 0.9, 0xFFE0B0);
    add(Stuff::Glow, Vec3::new(PIN.x, 62.0, 46.0), Vec3::X * 90.0, 0.6, 0xFFB060);
    add(Stuff::Glow, spot(100.0, 0.0, 0.0), Vec3::X * 60.0, 0.35, 0xFFD8A8);
    // ---- rain
    let full = holds(c);
    let s = (14.0 + 15.2 * gone(c)).min(126.0);
    let by = j.at(CRADLE);
    for (i, hue) in [0xE8E0D0, 0x6AA8B0, 0xC05848, 0xE0B860].into_iter().enumerate() {
        let from = spot((s + (i as f32 - 1.5) * 11.0).clamp(8.0, 130.0), 276.0 + 9.0 * (c.t * 1.9 + i as f32 * 1.7).sin(), R - 9.0);
        add(Stuff::Shards, by.transform_point3(from), Vec3::new(2.0, -34.0, 13.0), full, hue);
    }
    add(Stuff::Dust, by.transform_point3(spot(s, 180.0, R - 8.0)), Vec3::new(4.0, 14.0, -6.0), 0.5 * full, 0xA89C90);
    // ---- and through between the ribs, when it has got so far
    let through = match b.what { PART => c.over(0.1, 0.4, 0.8, 1.0).max(0.4 * c.k), DRAW | SHED | SPILL => 0.6 * full, _ => 0.25 * full * soft(gone(c), 3.0, 4.5) };
    for (i, hue) in [0xE8E0D0, 0x6AA8B0, 0xC05848].into_iter().enumerate() {
        add(Stuff::Shards, spot(82.0 + 20.0 * i as f32, 186.0, R + 2.0), Vec3::new(3.0, -18.0, 2.0), through, hue);
    }
    match b.what {
        POUR => {
            add(Stuff::Dust, Vec3::new(-76.0, 96.0, 0.0), Vec3::new(-8.0, 16.0, -4.0), c.over(0.36, 0.5, 0.8, 1.0), 0xA89C90);
            add(Stuff::Shards, Vec3::new(-80.0, 98.0, 0.0), Vec3::new(10.0, -10.0, 0.0), c.over(0.36, 0.44, 0.6, 0.72), 0xD8D0C4);
        }
        PART => for q in 0..3 {
            // the iron jumps up to the magnets by itself
            let x = 10.0 + 18.0 * q as f32;
            add(Stuff::Shards, Vec3::new(x, 92.0 - 0.16 * x, -30.0), Vec3::new(2.0, 11.0, -11.0), c.over(0.1, 0.4, 0.8, 1.0), 0xC8CCD0);
        },
        SHED => {
            add(Stuff::Shards, Vec3::new(75.0, 82.0, -42.0), Vec3::new(-4.0, -46.0, 6.0), 1.2 * c.over(0.0, 0.2, 0.8, 1.0), 0xC8CCD0);
            add(Stuff::Dust, bed(j, 0), Vec3::new(4.0, 9.0, -4.0), 0.5 * c.over(0.1, 0.3, 0.8, 1.0), 0x9A8E80);
        }
        SPILL => for hue in [0xE8E0D0, 0x6AA8B0, 0xC05848] {
            add(Stuff::Shards, Vec3::new(67.0, 23.0, 1.0), Vec3::new(13.0, -3.0, 0.0), c.over(0.0, 0.2, 0.8, 1.0), hue);
        },
        TIP | LAST => {
            let i = if c.is(LAST) { 0 } else { (b.arg as usize).saturating_sub(1).min(2) };
            add(Stuff::Dust, bed(j, i), Vec3::new(12.0, 6.0, 0.0), 0.7 * c.over(0.5, 0.62, 0.8, 0.96), 0xA89C90);
        }
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        WAKE => &[Heard(0.02, "clamp", 0.6), Heard(0.10, "groan", 0.4), Heard(0.50, "rumble", 0.5)],
        POUR => &[Heard(0.06, "servo", 0.5), Heard(0.40, "gravel", 0.9), Heard(0.50, "metal_pour", 0.4), Heard(0.94, "clamp", 0.4)],
        HIDE => &[Heard(0.03, "servo", 0.3), Heard(0.12, "click", 0.4), Heard(0.24, "servo", 0.3), Heard(0.36, "groan", 0.4), Heard(0.57, "click", 0.4), Heard(0.67, "drop_in", 0.5)],
        TUMBLE => &[Heard(0.10, "gravel", 0.5), Heard(0.45, "gravel", 0.4), Heard(0.80, "gravel", 0.5)],
        ODD => &[Heard(0.10, "bump", 0.4), Heard(0.34, "groan", 0.5), Heard(0.44, "tick", 0.4), Heard(0.80, "bump", 0.6)],
        PART => &[Heard(0.05, "gravel", 0.7), Heard(0.20, "rattle", 0.5), Heard(0.40, "metal", 0.4), Heard(0.60, "gravel", 0.7)],
        FISH => &[Heard(0.05, "servo", 0.4), Heard(0.34, "groan", 0.5), Heard(0.49, "click", 0.5), Heard(0.66, "servo", 0.4)],
        LOOKS => &[Heard(0.08, "aperture", 0.5), Heard(0.30, "servo", 0.3), Heard(0.64, "servo", 0.3), Heard(0.78, "aperture", 0.4)],
        PLACE => &[Heard(0.05, "servo", 0.3), Heard(0.47, "tick", 0.5), Heard(0.60, "tick", 0.4), Heard(0.80, "aperture", 0.3)],
        DRAW => &[Heard(0.10, "servo", 0.4), Heard(0.30, "needle", 0.4), Heard(0.36, "tape", 0.5), Heard(0.60, "cloth", 0.4), Heard(0.80, "rattle", 0.4)],
        SHED => &[Heard(0.10, "screech", 0.4), Heard(0.20, "metal", 0.6), Heard(0.45, "rattle", 0.7), Heard(0.70, "metal", 0.5)],
        SPILL => &[Heard(0.05, "gravel", 0.8), Heard(0.40, "gravel", 0.7), Heard(0.75, "gravel", 0.5)],
        TIP | LAST => &[Heard(0.05, "servo", 0.4), Heard(0.44, "clamp", 0.5), Heard(0.60, "gravel", 0.6)],
        BACK => &[Heard(0.04, "hydraulic", 0.7), Heard(0.30, "gravel", 0.8), Heard(0.50, "rumble", 0.6), Heard(0.68, "hydraulic", 0.6), Heard(0.95, "thud", 0.6)],
        FOLD => &[Heard(0.20, "groan", 0.3), Heard(0.70, "tick", 0.3), Heard(0.94, "tick", 0.3)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::SEPARATOR,
    draw: frame,
    calls: "the drum",
    says: "It parts what is left of them into iron, shell and wire. What it finds in there that is still whole it keeps.",
    ways: &[
        Way { calls: "part it", says: "Once through, and out into the three pans.", plan: once },
        Way { calls: "once more", says: "It is tilted back when it is through, and goes the whole way again. Hardly anything is found that way.", plan: twice },
    ],
    pose,
    hold,
    fx,
    feels: unfelt,
    heard,
    hum: Some(("drum_turn", 0.6)),
    places: 0,
    ports: &[Port { at: [-96.0, 100.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [100.0, 24.0, -34.0], way: [1.0, 0.0, 0.0] }, Port { at: [100.0, 24.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [100.0, 24.0, 34.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-84.0, 0.0, -38.0, 70.0, 128.0, 42.0], [-72.0, 40.0, -52.0, -6.0, 72.0, -38.0], [56.0, 0.0, -52.0, 68.0, 140.0, 52.0], [66.0, 0.0, -46.0, 92.0, 26.0, 46.0], [-37.0, 0.0, -51.0, -23.0, 12.0, -40.0], [-94.0, 0.0, -10.0, -82.0, 15.0, 20.0]],
}];
