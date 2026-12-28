//! What stands in the room of a thing that runs on somebody's head: its foot.
//!
//! It was thought of as thrift. A head thinks, sees, hears and speaks, runs for a month on what a kettle uses in a
//! morning, and there were a great many of them left over; so they were put where one had wanted a clerk, a clock or a
//! pair of eyes. That was a shelf with a collar on it, and a lamp. Since then it has grown on to them: whoever is in one has been given back the one
//! limb that the work wants, and all that moves of it is a machine (`bloom_mill::station`, one for each of these: `world/berths.rs` says which), and is
//! drawn as one by whoever draws machines.
//!
//! What is here is all that never moves: the trunk, the back, the mast. It is built into the ground like any other piece of furniture, one walks into it,
//! and from the far end of a street, or before anybody has had the time to put the rest together, it is what there is to be seen. So it is
//! as large as the whole, in the same stuff (iron that has gone black, and what looks like bone), and everywhere a finger's breadth inside what the
//! machine has there itself: near by nothing of it shows. Where the necks end is in the tables beside the shapes, and `berths.rs` reads them.
//! Nothing here has a face.
//!
//! Round every collar there is room for a head and its hair: eighteen texels across and twenty high. Lengths here are metres, as the machines have them.

use super::limbs;
use super::*;

/// Where the end of a neck comes to rest, and which way whoever it is looks: texels, and degrees about x, y and z.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub at: [f32; 3],
    pub turn: [f32; 3],
}
const fn seat(x: f32, y: f32, z: f32) -> Seat {
    Seat { at: [x, y, z], turn: [0.0; 3] }
}

pub const SHELF: [Seat; 6] = [seat(-20.6, 25.2, -0.6), seat(0.0, 25.2, -0.6), seat(20.6, 25.2, -0.6), seat(-20.6, 48.6, -0.6), seat(0.0, 48.6, -0.6), seat(20.6, 48.6, -0.6)];
pub const WAKING: [Seat; 3] = [seat(-23.0, 34.0, 1.0), seat(0.0, 34.0, 1.0), seat(23.0, 34.0, 1.0)];
pub const CRADLE: [Seat; 1] = [seat(0.0, 35.0, 1.6)];
pub const LAMP: [Seat; 1] = [seat(0.0, 90.0, 0.0)];
pub const KIOSK: [Seat; 1] = [seat(0.0, 42.4, 0.4)];
pub const SIGNAL: [Seat; 1] = [seat(0.0, 80.0, 0.0)];
pub const BELL: [Seat; 1] = [seat(0.0, 33.4, 0.0)];
pub const TILL: [Seat; 1] = [seat(-5.4, 32.6, 2.6)];
pub const NICHE: [Seat; 1] = [seat(0.0, 4.0, 0.0)];
pub const FORTUNE: [Seat; 1] = [seat(0.0, 33.0, 0.6)];
/// Among the others, wherever somebody was thrown who was still switched on: on a cheek, on the crown, and upright.
pub const HEAP: [Seat; 3] = [Seat { at: [-13.0, 12.6, -20.0], turn: [0.0, 8.0, 78.0] }, Seat { at: [19.4, 13.4, -14.6], turn: [0.0, -24.0, -84.0] }, Seat { at: [2.0, 21.0, -7.0], turn: [-14.0, 12.0, 6.0] }];

// ---------------------------------------------------------------- what they are made of

/// A stuff, and a colour over it.
type Of = (&'static str, Rgb);
struct Dress {
    /// what carries it, what covers it, and what it has for bones
    iron: Of,
    case: Of,
    bone: Of,
    /// what somebody has polished
    trim: Of,
}
/// The pale house's, and the black one's; and rust, where nobody has paid for anything else.
fn dress(s: &Look) -> Dress {
    let (kuro, poor) = (s.culture == 3, s.tier <= 1);
    Dress {
        iron: ("steel_dark", if kuro { hx(0x8A8A96) } else { hx(0x9C948C) }),
        case: if poor { ("rust_plate", hx(0x8C7668)) } else if kuro { ("cladding_black", W) } else { ("steel_dark", hx(0xBEB8AE)) },
        bone: ("porcelain", if kuro { hx(0x3A3840) } else { hx(0xAC9E80) }),
        trim: if kuro { ("steel_dark", W) } else if poor { ("rust_plate", W) } else { ("brass", hx(0xB89C66)) },
    }
}
const K: f32 = 32.0;
/// A box on its foot.
fn stand(m: &mut M, at: [f32; 3], s: [f32; 3], of: Of) {
    m.t(at[0] * K, at[1] * K, at[2] * K, s[0] * K, s[1] * K, s[2] * K, of.0, of.1);
}
/// Something round on its foot, so far from its middle to its side.
fn round(m: &mut M, at: [f32; 3], r: f32, h: f32, of: Of) {
    m.drum(at[0] * K, at[1] * K, at[2] * K, r * K, h * K, of.0, of.0, of.1);
}
/// From one point to the next: a rib, a mast, whatever holds the rest.
fn along(m: &mut M, v: &[[f32; 3]], w: f32, of: Of) {
    for p in v.windows(2) { m.bar(p[0].map(|c| c * K), p[1].map(|c| c * K), w * K, of.0, of.1); }
}
/// The same on either side.
fn both(m: &mut M, v: &[[f32; 3]], w: f32, of: Of) {
    for q in LR { along(m, &v.iter().map(|p| [p[0] * q, p[1], p[2]]).collect::<Vec<_>>(), w, of); }
}

// ---------------------------------------------------------------- the eleven of them

/// The rack: a chest, open in front, for six. Its drawers, its ribs and its places are the machine's; here are the box they stand on, the back, and the bones that
/// carry the two rows.
pub fn head_shelf(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    stand(m, [0.0, 0.0, 0.02], [1.99, 0.04, 0.51], w.iron);
    stand(m, [0.0, 0.04, 0.035], [1.87, 0.045, 0.42], w.case);
    stand(m, [0.0, 0.46, 0.035], [1.87, 0.040, 0.42], w.case);
    stand(m, [0.0, 0.085, 0.175], [1.84, 0.375, 0.09], w.iron);
    for q in LR { stand(m, [q * 0.925, 0.085, 0.035], [0.03, 0.375, 0.40], w.case); }
    along(m, &[[0.0, 0.48, 0.235], [0.0, 0.95, 0.262], [0.0, 1.45, 0.240], [0.0, 1.85, 0.250], [0.0, 2.10, 0.165]], 0.055, w.bone);
    for y in [0.632f32, 1.363] {
        along(m, &[[-0.95, y - 0.02, 0.10], [-0.60, y - 0.005, 0.115], [-0.14, y + 0.01, 0.175], [0.14, y + 0.01, 0.175], [0.60, y - 0.005, 0.115], [0.95, y - 0.02, 0.10]], 0.032, w.bone);
        along(m, &[[0.0, y + 0.01, 0.170], [0.0, y + 0.02, 0.250]], 0.030, w.bone);
    }
    both(m, &[[0.985, 0.49, -0.215], [0.985, 2.10, -0.262]], 0.014, w.iron);
    both(m, &[[0.90, 0.49, 0.225], [0.90, 2.09, 0.13], [0.985, 2.09, -0.262]], 0.016, w.iron);
    both(m, &[[0.0, 2.085, 0.170], [0.20, 2.120, 0.120], [0.52, 2.165, 0.035], [0.82, 2.185, -0.070], [0.985, 2.145, -0.278]], 0.034, w.bone);
    along(m, &[[-1.01, 2.135, -0.285], [1.01, 2.135, -0.285]], 0.030, w.iron);
}

/// The table at which they are switched on for the first time, three at once, on three windpipes. What bends over them is not here; behind it all is a rail with what has
/// been written down already.
pub fn waking_frame(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    stand(m, [0.0, 0.0, 0.03], [2.08, 0.04, 0.58], w.iron);
    for q in WAKING {
        let x = q.at[0] / K;
        round(m, [x, 0.04, 0.06], 0.112, 0.50, w.bone);
        round(m, [x, 0.54, 0.06], 0.145, 0.13, w.bone);
        round(m, [x, 0.67, 0.06], 0.180, 0.125, w.bone);
        // the forms that have been filled in, one on another
        stand(m, [x, 1.985, 0.375], [0.44, 0.25, 0.065], w.case);
        stand(m, [x, 2.06, 0.340], [0.35, 0.10, 0.010], ("paper", hx(0xC8BC9C)));
        stand(m, [x + 0.05, 2.010, 0.341], [0.20, 0.03, 0.010], w.trim);
    }
    stand(m, [0.0, 0.795, 0.02], [2.15, 0.072, 0.66], ("brushed", hx(0x8E9294)));
    stand(m, [0.0, 0.866, 0.305], [2.10, 0.056, 0.10], w.iron);
    both(m, &[[1.04, 0.86, 0.330], [1.06, 1.60, 0.385], [1.06, 2.28, 0.385]], 0.040, w.iron);
    along(m, &[[-1.09, 2.262, 0.385], [1.09, 2.262, 0.385]], 0.046, w.iron);
    along(m, &[[-1.07, 1.972, 0.385], [1.07, 1.972, 0.385]], 0.026, w.iron);
}

/// A desk on a windpipe, and a back to it. Its lungs, its jaw and its drawers are not here.
pub fn head_cradle(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let top: Of = ("brushed", if s.culture == 3 { hx(0x6A6E74) } else { hx(0x8E9294) });
    stand(m, [0.0, 0.0, 0.05], [0.96, 0.046, 0.56], w.iron);
    round(m, [0.0, 0.04, 0.02], 0.080, 0.48, w.bone);
    round(m, [0.0, 0.52, 0.02], 0.118, 0.11, w.bone);
    round(m, [0.0, 0.63, 0.02], 0.170, 0.130, w.bone);
    stand(m, [0.0, 0.754, 0.11], [1.24, 0.038, 0.54], top);
    stand(m, [0.0, 0.754, -0.275], [0.86, 0.038, 0.23], top);
    stand(m, [0.0, 0.040, 0.365], [0.36, 0.76, 0.085], w.iron);
    stand(m, [0.0, 0.785, 0.397], [0.58, 0.81, 0.050], w.iron);
    stand(m, [0.0, 1.590, 0.395], [0.36, 0.22, 0.044], w.iron);
    stand(m, [0.0, 1.805, 0.382], [0.14, 0.080, 0.036], w.iron);
}

/// The lamp: a root with five claws that hold on to the pavement, and a crook that stays upright whatever the neck does, and goes round behind and over. The neck is not here,
/// and neither is what shuts over the head.
pub fn head_lamp(m: &mut M, s: &Look, f: f32) {
    let w = dress(s);
    round(m, [0.0, 0.0, 0.0], 0.088, 0.12, w.iron);
    round(m, [0.0, 0.12, 0.0], 0.072, 0.46, w.iron);
    round(m, [0.0, 0.58, 0.0], 0.046, 0.31, w.iron);
    m.ring(5, 1.0, |m, x, z, _| {
        let at = |r: f32, y: f32| [-x * r, y, -z * r];
        along(m, &[at(0.055, 0.60), at(0.105, 0.44), at(0.150, 0.27), at(0.225, 0.185), at(0.285, 0.075)], 0.036, w.iron);
        along(m, &[at(0.280, 0.080), at(0.342, 0.008)], 0.018, w.iron);
    });
    let crook = [[0.040, 0.62, 0.060], [0.066, 1.10, 0.090], [0.070, 1.95, 0.096], [0.110, 2.42, 0.200], [0.176, 2.72, 0.372], [0.182, 3.14, 0.392], [0.140, 3.44, 0.290], [0.052, 3.545, 0.090]];
    let bent: Vec<[f32; 3]> = bloom_mill::shapes::curve(&crook.map(Vec3::from), 2).into_iter().map(|p| p.into()).collect();
    along(m, &bent, 0.026, w.iron);
    // the arc behind the skull is the machine's. From far off this is all that one sees of it
    if f > 0.5 {
        along(m, &[[0.180, 3.06, 0.390], [0.060, 3.05, 0.285]], 0.012, w.iron);
        along(m, &[[0.062, 3.05, 0.285], [0.0, 3.05, 0.270]], 0.012, w.iron);
        m.glow(0.0, 3.020 * K, 0.262 * K, 1.3, 2.0, 1.3, "lamp_white", if s.culture == 3 { hx(0xC0E8FF) } else { hx(0xFFE8C0) });
    }
}

/// The post on the corner: a case that grows narrower the higher it gets, the edges that go up past its shoulders, and at the back the wire that it is fed by. What is folded over its
/// roof, and what one sees of it by night, are not here.
pub fn head_kiosk(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    stand(m, [0.0, 0.0, 0.01], [0.83, 0.045, 0.67], w.iron);
    stand(m, [0.0, 0.045, 0.02], [0.68, 0.060, 0.54], w.case);
    stand(m, [0.0, 0.105, 0.035], [0.48, 0.32, 0.39], w.case);
    stand(m, [0.0, 0.425, 0.042], [0.40, 0.32, 0.34], w.case);
    stand(m, [0.0, 0.745, 0.050], [0.33, 0.29, 0.29], w.case);
    both(m, &[[0.350, 0.05, -0.250], [0.300, 0.48, -0.225], [0.200, 1.02, -0.130], [0.300, 1.28, -0.075], [0.345, 1.55, -0.045], [0.265, 1.86, -0.020]], 0.030, w.iron);
    both(m, &[[0.200, 1.00, -0.130], [0.130, 0.98, -0.060]], 0.026, w.iron);
    along(m, &[[0.0, 0.92, 0.190], [0.0, 0.95, 0.250], [0.0, 1.15, 0.300], [0.0, 1.42, 0.390], [0.0, 1.66, 0.392], [0.0, 1.90, 0.325]], 0.036, w.bone);
    along(m, &[[0.0, 1.89, 0.330], [0.105, 1.99, 0.385], [0.120, 2.385, 0.385]], 0.013, w.iron);
}

/// The signal: a boot of iron, a shin, the bar across on which its blades are laid down by night, and a chest.
pub fn head_signal(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    round(m, [0.0, 0.0, 0.0], 0.180, 0.036, w.iron);
    round(m, [0.0, 0.036, 0.0], 0.084, 0.19, w.iron);
    stand(m, [0.0, 0.22, 0.0], [0.070, 0.62, 0.064], w.bone);
    stand(m, [0.0, 0.84, -0.005], [0.062, 0.62, 0.070], w.bone);
    stand(m, [0.0, 1.46, 0.0], [0.075, 0.33, 0.080], w.bone);
    both(m, &[[0.0, 1.165, -0.070], [0.30, 1.165, -0.080], [0.86, 1.185, -0.095]], 0.023, w.iron);
    both(m, &[[0.855, 1.183, -0.094], [0.900, 1.235, -0.105]], 0.014, w.iron);
    along(m, &[[0.0, 1.165, -0.070], [0.0, 1.165, 0.0]], 0.030, w.iron);
    stand(m, [0.0, 1.785, 0.0], [0.140, 0.10, 0.120], w.case);
    stand(m, [0.0, 1.880, 0.0], [0.230, 0.17, 0.180], w.case);
    stand(m, [0.0, 2.045, 0.0], [0.330, 0.22, 0.225], w.case);
    stand(m, [0.0, 2.260, 0.0], [0.170, 0.10, 0.140], w.case);
}
/// The bell: three claws, a column that is open in the middle, so that one sees it breathe, and a table. Behind it a staff goes up with a small looking-glass on it, for the back of
/// her head. (The glass, the lung, and the table that turns are the machine's.)
pub fn head_bell(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let wood: Of = if s.culture == 3 { w.iron } else { ("hide", hx(0x8A6A54)) };
    let at = |deg: f32, r: f32, y: f32| { let (s, c) = deg.to_radians().sin_cos(); [s * r, y, -c * r] };
    for deg in [58.0f32, -58.0, 180.0] {
        along(m, &[at(deg, 0.030, 0.328), at(deg, 0.094, 0.317), at(deg, 0.176, 0.261), at(deg, 0.225, 0.178)], 0.026, w.bone);
        along(m, &[at(deg, 0.226, 0.182), at(deg, 0.226, 0.112), at(deg, 0.242, 0.076), at(deg, 0.262, 0.036), at(deg, 0.262, 0.003)], 0.018, w.bone);
    }
    for (y, r, h) in [(0.262f32, 0.030f32, 0.088f32), (0.349, 0.052, 0.027), (0.734, 0.048, 0.068), (0.801, 0.088, 0.085), (0.885, 0.200, 0.030)] { round(m, [0.0, y, 0.0], r, h, wood); }
    for deg in [25.7f32, 128.6, 282.9] {
        along(m, &[at(deg, 0.064, 0.366), at(deg, 0.094, 0.440), at(deg, 0.106, 0.540), at(deg, 0.097, 0.650), at(deg, 0.062, 0.745)], 0.013, wood);
    }
    round(m, [0.0, 0.902, 0.0], 0.255, 0.014, w.trim);
    for (y, h, x, z) in [(0.903f32, 0.0125f32, 0.600f32, 0.090f32), (0.9035, 0.0115, 0.090, 0.600)] { stand(m, [0.0, y, 0.0], [x, h, z], w.trim); }
    // (it stands behind all that turns)
    along(m, &[[0.0, 0.180, 0.226], [0.0, 0.310, 0.330], [0.0, 0.400, 0.358], [0.0, 1.560, 0.358]], 0.012, w.trim);
    for (x, h) in [(0.116f32, 0.110f32), (0.080, 0.158)] { m.r(0.0, 1.632 * K, 0.356 * K, x * K, h * K, 0.010 * K, [9.0, 0.0, 0.0], w.trim.0, w.trim.1); }
    for (x, h) in [(0.096f32, 0.092f32), (0.066, 0.138)] { m.r(0.0, 1.632 * K, 0.350 * K, x * K, h * K, 0.006 * K, [9.0, 0.0, 0.0], "packed_ice", hx(0x8E9CA0)); }
}

/// A length of counter on something dark, with ribs round it that are not here; and behind whoever keeps the till, what goes on up and over them.
pub fn head_till(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let top: Of = ("brushed", if s.culture == 3 { hx(0x6A6E74) } else { hx(0x7E9086) });
    stand(m, [0.0, 0.0, 0.03], [0.80, 0.058, 0.62], w.iron);
    stand(m, [0.0, 0.058, 0.07], [0.27, 0.33, 0.23], w.iron);
    stand(m, [0.0, 0.388, 0.075], [0.35, 0.32, 0.30], w.iron);
    stand(m, [-0.20, 0.708, 0.06], [0.515, 0.157, 0.675], w.iron);
    stand(m, [0.28, 0.706, 0.06], [0.42, 0.018, 0.675], w.iron);
    stand(m, [0.476, 0.724, 0.06], [0.018, 0.141, 0.675], w.iron);
    stand(m, [0.26, 0.724, 0.400], [0.41, 0.141, 0.010], w.iron);
    stand(m, [0.0, 0.865, 0.02], [0.965, 0.044, 0.79], top);
    along(m, &[[-0.06, 0.89, 0.372], [-0.13, 1.06, 0.405], [-0.169, 1.26, 0.415], [-0.16, 1.46, 0.370], [-0.12, 1.59, 0.245]], 0.050, w.bone);
}

/// Beside a front door: a plate on the wall, a sill, and the arch over it, like something's collar bones. The ribs before it are not here.
pub fn door_niche(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    stand(m, [0.0, 0.005, 0.267], [0.665, 0.80, 0.022], w.case);
    stand(m, [0.0, 0.003, 0.03], [0.50, 0.012, 0.46], w.iron);
    stand(m, [0.0, 0.004, -0.205], [0.545, 0.013, 0.070], w.iron);
    stand(m, [0.0, 0.010, -0.176], [0.520, 0.074, 0.012], w.iron);
    both(m, &[[0.255, 0.045, -0.170], [0.265, 0.045, 0.262]], 0.040, w.iron);
    both(m, &[[0.280, 0.012, -0.190], [0.325, 0.16, -0.050], [0.330, 0.42, -0.020], [0.275, 0.65, -0.020], [0.135, 0.775, -0.030], [0.0, 0.812, -0.040]], 0.036, w.iron);
}

/// A pulpit the colour of old blood with a table of brass, and the bone that goes up behind it and bends over. The hands that hold it, and what turns behind her head like the glory
/// behind a saint, are not here.
pub fn fortune_box(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let red: Of = ("red_lacquer", if s.culture == 3 { hx(0x5A3A48) } else { hx(0x9A5A50) });
    stand(m, [0.0, 0.0, 0.02], [0.75, 0.055, 0.63], w.iron);
    stand(m, [0.0, 0.05, 0.02], [0.350, 0.25, 0.290], red);
    stand(m, [0.0, 0.30, 0.02], [0.335, 0.46, 0.278], red);
    stand(m, [0.0, 0.76, 0.02], [0.405, 0.10, 0.338], red);
    stand(m, [0.0, 0.848, -0.004], [0.62, 0.032, 0.74], w.trim);
    stand(m, [0.0, 0.848, 0.018], [0.83, 0.032, 0.50], w.trim);
    along(m, &[[0.0, 0.80, 0.340], [0.0, 1.06, 0.362], [0.0, 1.30, 0.366], [0.0, 1.62, 0.366], [0.0, 1.80, 0.350], [0.0, 1.98, 0.240], [0.0, 2.075, 0.050], [0.0, 2.060, -0.085]], 0.034, w.bone);
}

/// Nobody meant this for a machine. A mound of rust with what is left of a great many people in it who are not there any more, and four legs with their knees out, put up over it by
/// somebody who could not listen to it, or who sold the current. Those who are still somebody, those who are not, and all that has hold of them, are not here.
pub fn head_heap(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let rust: Of = ("rust_heavy", hx(0xB0A090));
    round(m, [0.02, 0.0, -0.06], 0.70, 0.036, rust);
    round(m, [0.02, 0.0, -0.06], 0.47, 0.096, rust);
    round(m, [0.02, 0.0, -0.06], 0.24, 0.150, rust);
    // those that have lain at the bottom of it for longest
    for (at, e) in [([-0.520f32, -0.030f32, -0.560f32], [38.0f32, 30.0, 20.0]), ([0.830, -0.060, -0.320], [70.0, -40.0, 10.0]), ([0.760, -0.050, 0.420], [30.0, -120.0, 34.0]), ([-0.560, -0.040, 0.420], [-20.0, 118.0, -30.0]), ([0.060, -0.020, 0.080], [16.0, 14.0, 70.0]), ([0.080, 0.020, 0.760], [44.0, 184.0, 8.0])] {
        let c = limbs::Bit::at(at.map(|v| v * K), e).p([0.0, 6.0, 0.0]);
        m.r(c[0], 3.4, c[2], 4.8, 4.8, 4.8, e, w.case.0, w.case.1);
    }
    for (x, z, bent) in [(0.84f32, -0.66f32, 1.0f32), (-0.86, -0.60, 0.86), (0.80, 0.68, 1.0), (-0.80, 0.70, 1.0)] {
        let hub = 0.230;
        along(m, &[[x + 0.060 * x.signum(), 0.010, z + 0.060 * z.signum()], [x, 0.050, z], [x * 1.02, 0.30, z], [x * 0.98 * bent, 0.78, z * 0.80], [x * 0.86 * bent, 0.888, hub + (z - hub) * 0.68]], 0.030, w.iron);
    }
}
