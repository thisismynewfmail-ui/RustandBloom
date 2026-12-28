//! The glass bell, for drawing-rooms, and for peoples who have no current. Three claws, a turned column with staves for ribs, and in it a lung: it has been given breath, so that the
//! glass mists before its lips and it looks as if it were alive. It is alive. Two wires as thin as hair go from the table to the corners of its mouth, and are drawn for as long as
//! somebody looks. There is a plate with two dates.
//!
//! What the numbers of a job mean: `at` where whoever asks stands; for `witness` what it turns to; `kind` how it stands as this begins ([`stood`]). Serve(0): it has turned and smiles, is
//! heard, starts, is wound.
//! `Now::state`: 0 as always; otherwise how it has stayed turned since it saw something, in degrees ([`bearing`]); [`RUN_DOWN`] and it has not been wound: nothing turns, there is no breath,
//! and nobody draws the wires. It goes on looking; and for as long as that lasts it has its own face.

use super::head_till::{dress, fine, FIGURE};
use super::throat::{self, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::body::{Mask, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Stuff, Weave};
use crate::rig::{Join, Rests, Spot};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "bell",
    name: "glass bell",
    sort: Sort::Head,
    room: [0.656, 0.656, 1.75],
    options: with_shared![
        Choice { id: "look", name: "Look at it", about: "It turns round to you, and smiles for as long as you look.", takes: takes::HEAD },
        Choice { id: "close", name: "Put your ear to it", about: "The glass goes up by a hand.", takes: takes::HEAD },
        Choice { id: "tap", name: "Tap the glass", about: "For half a second one sees whose face it is.", takes: takes::HEAD },
        Choice { id: "dust", name: "Dust it", about: "The glass, the face, the wires.", takes: takes::HEAD },
        Choice { id: "guest", name: "Show it to a guest", about: "It says something, and the glass comes down.", takes: takes::HEAD },
        Choice { id: "witness", name: "Do something before it", about: "It turns to the door, and stays like that.", takes: takes::HEAD },
        Choice { id: "wind", name: "Wind it", about: "A key in the back; then it breathes.", takes: takes::HEAD },
        Choice { id: "empty", name: "Nobody in it", about: "The wires look for a mouth.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.02, 20.0, 7.0, 2.7],
};
/// A state that says: it has run down.
pub const RUN_DOWN: f32 = 1000.0;
/// The end of the neck: `berths::seat_at` has the same.
const NECK: P3 = [0.0, 1.044, 0.0];
/// How high the table is, and how far out on it the glass stands.
const TABLE: f32 = 0.925;
const RIM: f32 = 0.300;
/// Ten ribs of glass, five to a wing: so many degrees round from the front. There is none before the face.
const ROUND: [f32; 5] = [32.0, 64.0, 96.0, 128.0, 160.0];
const RIBS: [[&str; 5]; 2] = [["tip.rib0", "tip.rib1", "tip.rib2", "tip.rib3", "tip.rib4"], ["tip.rib5", "tip.rib6", "tip.rib7", "tip.rib8", "tip.rib9"]];
/// How a rib goes up from the table: how high, and how far out there.
const BOW: [[f32; 2]; 8] = [[0.0, 0.300], [0.10, 0.307], [0.30, 0.305], [0.455, 0.292], [0.575, 0.252], [0.662, 0.182], [0.714, 0.098], [0.736, 0.026]];
/// Where the wires come up out of the table, and where their hooks are laid when there is no mouth for them (on the table; the first at her right hand, +x).
const POST: P3 = [0.216, 0.086, -0.100];
const PARK: P3 = [0.050, 0.012, -0.262];
const WIRE: f32 = 0.245;
/// The wire is fastened to the hook here.
const EYE: P3 = [0.017, 0.010, -0.004];
/// The lung hangs in the column from here.
const LUNG: f32 = 0.722;
const TICK: f32 = 30.0;
/// Glass one looks through: as pale as whatever light there is.
const CLEAR: Stuff = Stuff::new([0x2E3836, 0x4C5A57, 0x73847F, 0x9DAFA9, 0xC4D3CD, 0xEAF3EE], Weave::Cast).run(0.0).polish(1.0).edge(1.4).grain(0.2);

fn side(i: usize) -> f32 {
    [1.0, -1.0][i]
}
/// Round the table: so many degrees from the front towards her right, so far out.
fn round(deg: f32, r: f32, y: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(s * r, y, -c * r)
}
/// The corners of her mouth, from the end of the neck. (Whoever has none has it done at the edge of what there is.)
fn mouth(class: u8, i: usize) -> Vec3 {
    let (x, y, z) = match class { 0 => (0.098, 0.128, -0.206), 1 => (0.021, 0.141, -0.214), 3 => (0.060, 0.167, -0.266), 4 => (0.058, 0.418, -0.186), _ => (0.031, 0.118, -0.220) };
    Vec3::new(side(i) * x, y, z)
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn hump(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    soft((x - a) / (b - a)) * soft((d - x) / (d - c))
}

fn build(k: &mut Bench, s: &Spec) {
    let d = dress(s);
    let black = s.house == 1;
    let wood = if black { S::BLACK_IRON.rust(0.0, 4.0).polish(0.7).lit(1.1) } else { S::HIDE.weave(Weave::Sinew).polish(0.65).run(0.0).lit(if d.poor { 0.80 } else { 0.92 }) };
    let glass = if black { CLEAR.lit(0.72) } else { CLEAR };
    let lungs = if black { S::RUBBER.weave(Weave::Rings(2)).lit(1.2) } else { S::GULLET };
    // ---- three claws, each on a ball of glass; and the ball is looking
    for deg in [58.0f32, -58.0, 180.0] {
        k.turned([0.0; 3], [0.0, -deg, 0.0], |k| {
            let p = |r: f32, y: f32| Vec3::new(0.0, y, -r);
            k.gut(&[(p(0.030, 0.330), 0.030), (p(0.094, 0.318), 0.031), (p(0.176, 0.262), 0.027), (p(0.226, 0.176), 0.020), (p(0.226, 0.112), 0.0165), (p(0.240, 0.082), 0.0225)], 6, d.bone);
            if d.poor && deg == 180.0 { k.cube([0.0, 0.026, -0.262], [0.075, 0.052, 0.070], S::HIDE.lit(0.8)); } else {
                // (it is an eye, and has seen whoever comes in)
                k.lathe([0.0, 0.034, -0.262], [0.0, 0.20, -1.0], &[[0.012, -0.031], [0.027, -0.018], [0.033, 0.0], [0.029, 0.016], [0.018, 0.0275]], 8, S::SHELL.lit(if black { 0.62 } else { 0.90 }).rust(0.0, 4.0).grain(0.5));
                k.lathe([0.0, 0.034, -0.262], [0.0, 0.20, -1.0], &[[0.0180, 0.0270], [0.0170, 0.0305], [0.0090, 0.0325]], 7, if black { S::ENAMEL_RED } else { S::GLASS.lit(1.25) });
                k.lathe([0.0, 0.034, -0.262], [0.0, 0.20, -1.0], &[[0.0092, 0.0318], [0.0080, 0.0338]], 6, S::OIL);
            }
            for t in [-36.0f32, 0.0, 36.0] { k.turned([0.0, 0.0, -0.246], [0.0, -t, 0.0], |k| { k.gut(&[(p(0.238, 0.086), 0.0135), (p(0.274, 0.088), 0.0120), (p(0.300, 0.064), 0.0100), (p(0.303, 0.034), 0.0072), (p(0.293, 0.005), 0.0022)], 5, d.bone); }); }
            k.gut(&[(p(0.232, 0.092), 0.0120), (p(0.216, 0.062), 0.0105), (p(0.224, 0.030), 0.0070), (p(0.236, 0.006), 0.0022)], 5, d.bone);
        });
    }
    // ---- the column: a drop, a foot, seven staves with a gap in front, a head that opens like a flower
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.006, 0.196], [0.022, 0.214], [0.016, 0.236], [0.044, 0.262], [0.052, 0.300], [0.040, 0.326], [0.072, 0.352], [0.076, 0.366], [0.060, 0.378]], 12, wood);
    k.lathe([0.0, 0.198, 0.0], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.013, 0.010], [0.004, 0.026]], 6, d.trim);
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.080, 0.366], [0.084, 0.372], [0.080, 0.378]], 12, d.trim);
    for i in 0..7 {
        let deg = (i as f32 + 0.5) * 360.0 / 7.0;
        k.gut(&[(round(deg, 0.064, 0.372), 0.0125), (round(deg, 0.094, 0.440), 0.0110), (round(deg, 0.106, 0.540), 0.0125), (round(deg, 0.097, 0.650), 0.0105), (round(deg, 0.062, 0.738), 0.0130)], 5, if d.poor && i == 4 { S::PLATE_RUST } else { wood });
    }
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.058, 0.722], [0.076, 0.736], [0.064, 0.752], [0.082, 0.778], [0.132, 0.812], [0.166, 0.836], [0.166, 0.852], [0.118, 0.866], [0.112, 0.874]], 14, wood);
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.080, 0.728], [0.084, 0.735], [0.080, 0.742]], 12, d.trim);
    // what holds the works
    k.cube([0.0, 0.420, 0.012], [0.150, 0.014, 0.012], d.trim);
    k.gut(&[(Vec3::new(0.0, 0.374, 0.012), 0.007), (Vec3::new(0.0, 0.520, 0.012), 0.006)], 5, d.trim);
    // ---- a plate, with two dates
    k.cube([0.0, 0.838, -0.168], [0.186, 0.056, 0.012], d.trim);
    for q in [-1.0f32, 1.0] { k.cube([q * 0.084, 0.838, -0.1755], [0.008, 0.008, 0.006], d.iron); }
    fine(k, 7.0, |k| {
        k.cube([0.0, 0.838 * 7.0, -0.1755 * 7.0], [0.142 * 7.0, 0.040 * 7.0, 0.020], S::BRASS.weave(Weave::Cast).rust(0.0, 4.0).grain(0.3).edge(0.2).run(0.0).lit(1.15)).draw(F::Front, |t, dice| {
            let ink = [34, 22, 10, 255];
            let mut put = |x: i32, n: i32| for (y, row) in FIGURE[n as usize].iter().enumerate() { for c in 0..3 { if row >> (2 - c) & 1 == 1 { t.put(x + c, t.h / 2 - 2 + y as i32, ink); } } };
            // (which ones they are is told to whoever reads them. From here one sees that there are two)
            let (a, b) = (dice.int(38, 61), dice.int(62, 88));
            for (x, n) in [(2, 0), (6, a / 10), (10, a % 10), (19, 0), (23, b / 10), (27, b % 10)] { put(x, n); }
            for x in 14..17 { t.put(x, t.h / 2, ink); }
        });
    });
    // ---- the works: a barrel, a wheel that goes to and fro, and a key in the back
    let toothed = |k: &mut Bench, n: usize, r: f32, thick: f32, m: Stuff| { k.plate([0.0; 3], &(0..n * 2).map(|i| { let a = i as f32 / (n * 2) as f32 * std::f32::consts::TAU; let r = if i % 2 == 0 { r } else { r * 0.83 }; [a.sin() * r, a.cos() * r] }).collect::<Vec<_>>(), thick, m); };
    k.part("cog0", [-0.026, 0.424, -0.012], |k| { toothed(k, 11, 0.049, 0.010, d.trim); k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.024, 0.004], [0.024, 0.016], [0.006, 0.020]], 7, S::STEEL); });
    k.part("cog1", [0.030, 0.470, -0.006], |k| { toothed(k, 9, 0.036, 0.008, S::COPPER.rust(0.0, 4.0)); k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.010, 0.0], [0.004, 0.014]], 6, S::STEEL); });
    k.part("balance", [-0.012, 0.512, -0.026], |k| {
        k.gut(&(0..=10).map(|i| { let a = (i as f32 * 36.0).to_radians(); (Vec3::new(a.sin() * 0.032, a.cos() * 0.032, 0.0), 0.0042) }).collect::<Vec<_>>(), 4, d.trim);
        k.cube([0.0; 3], [0.060, 0.005, 0.004], S::STEEL);
        k.tube([0.0, 0.0, 0.040], [0.0, 0.0, -0.008], 0.0038, 5, S::STEEL);
    });
    k.tube([0.0, 0.500, 0.012], [0.0, 0.500, 0.128], 0.010, 6, d.trim);
    k.part("key", [0.0, 0.500, 0.128], |k| {
        k.tube([0.0, 0.0, -0.006], [0.0, 0.0, 0.040], 0.0095, 6, S::STEEL);
        for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, 0.0, 0.036), 0.0075), (Vec3::new(q * 0.034, 0.025, 0.041), 0.0085), (Vec3::new(q * 0.060, 0.0, 0.044), 0.0085), (Vec3::new(q * 0.034, -0.025, 0.041), 0.0085), (Vec3::new(0.0, 0.0, 0.036), 0.0075)], 5, d.trim); }
    });
    // ---- a lung
    k.part("lung", [0.0, LUNG, 0.0], |k| {
        let y = [0.0f32, 0.010, 0.030, 0.046, 0.066, 0.084, 0.106, 0.124, 0.144, 0.160, 0.170];
        let r = [0.014f32, 0.026, 0.052, 0.036, 0.064, 0.043, 0.068, 0.043, 0.058, 0.026, 0.010];
        k.lathe([0.0; 3], [0.0, -1.0, 0.0], &std::array::from_fn::<[f32; 2], 11, _>(|i| [r[i], y[i]]), 9, lungs);
        k.gut(&[(Vec3::new(-0.010, 0.0, -0.030), 0.003), (Vec3::new(-0.030, -0.050, -0.056), 0.0045), (Vec3::new(0.004, -0.092, -0.066), 0.0035), (Vec3::new(0.026, -0.138, -0.050), 0.002)], 4, d.gut);
        k.lathe([0.0, -0.160, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.032, 0.006], [0.014, 0.014]], 8, d.trim);
    });
    // ---- a cloth, over a pin under the table
    k.tube([0.100, 0.822, 0.030], [0.205, 0.830, 0.062], 0.006, 5, d.trim);
    let linen = S::ENAMEL.weave(Weave::Cast).lit(0.80).grain(1.1).run(0.7).rust(0.0, 4.0).edge(0.6);
    k.quad([Vec3::new(0.162, 0.834, 0.084), Vec3::new(0.170, 0.640, 0.092), Vec3::new(0.214, 0.664, 0.028), Vec3::new(0.206, 0.837, 0.026)], None, linen);
    k.quad([Vec3::new(0.166, 0.834, 0.086), Vec3::new(0.196, 0.700, 0.104), Vec3::new(0.236, 0.716, 0.040), Vec3::new(0.210, 0.837, 0.028)], None, linen);
    // ---- what turns the table, and the table
    k.turned([0.0; 3], [0.0, -38.0, 0.0], |k| {
        k.gut(&[(Vec3::new(0.0, 0.822, -0.140), 0.012), (Vec3::new(0.0, 0.822, -0.206), 0.010), (Vec3::new(0.0, 0.858, -0.208), 0.0075)], 5, d.trim);
    });
    k.part("pinion", round(38.0, 0.208, 0.862).into(), |k| { k.turned([0.0; 3], [90.0, 0.0, 0.0], |k| toothed(k, 8, 0.030, 0.018, S::STEEL)); });
    let table = k.part("table", [0.0, TABLE, 0.0], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.108, -0.056], [0.246, -0.044], [0.306, -0.032], [0.316, -0.018], [0.310, -0.004], [0.300, 0.0]], 20, wood);
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.314, -0.026], [0.322, -0.020], [0.322, -0.012], [0.314, -0.006]], 20, d.trim);
        for i in 0..18 { k.turned([0.0; 3], [0.0, i as f32 * 20.0, 0.0], |k| { k.taper([0.0, -0.040, -0.248], [0.022, 0.022], [0.0, -0.062, -0.248], [0.010, 0.018], d.trim); }); }
        // cloth, as under anything that is worth something
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.272, -0.002], [0.268, 0.004]], 16, if black { S::RUBBER.lit(0.7) } else { S::ENAMEL_RED.weave(Weave::Cast).lit(0.50).grain(1.2).rust(0.0, 4.0).edge(0.0).polish(0.0) });
        for q in [-1.0f32, 1.0] {
            let p = Vec3::new(q * POST[0], POST[1], POST[2]);
            k.gut(&[(Vec3::new(p.x, -0.004, p.z), 0.0100), (Vec3::new(p.x, 0.016, p.z), 0.0050), (p, 0.0040)], 5, d.trim);
            k.lathe([p.x - 0.010, p.y, p.z], [1.0, 0.0, 0.0], &[[0.0105, 0.0], [0.0050, 0.005], [0.0050, 0.015], [0.0105, 0.020]], 7, S::STEEL);
            k.gut(&[(Vec3::new(q * PARK[0], 0.0, PARK[2]), 0.0042), (Vec3::new(q * PARK[0], 0.012, PARK[2]), 0.0030)], 4, d.trim);
        }
    });
    k.on(table, |k| {
        let _ = throat::throat_in(k, 0, (Vec3::from(NECK) - Vec3::Y * TABLE).into(), false, s.house);
        k.lathe([0.0, 0.002, 0.0], [0.0, 1.0, 0.0], &[[0.092, 0.0], [0.090, 0.008], [0.058, 0.018]], 9, d.trim);
    });
    // ---- the glass: a rack behind her that carries all of it, and two wings of five ribs
    let dome = k.on(table, |k| k.part("dome", [0.0; 3], |k| {
        let b = RIM + 0.012;
        k.gut(&[(Vec3::new(0.0, -0.470, b), 0.0085), (Vec3::new(0.0, 0.500, b), 0.0085), (Vec3::new(0.0, 0.640, 0.262), 0.0080), (Vec3::new(0.0, 0.734, 0.150), 0.0075), (Vec3::new(0.0, 0.766, 0.040), 0.0075), (Vec3::new(0.0, 0.766, -0.004), 0.0085)], 5, d.trim);
        for i in 0..14 { k.cube([0.0, -0.440 + 0.034 * i as f32, b + 0.0095], [0.011, 0.014, 0.010], S::STEEL); }
        k.lathe([0.0, -0.462, b], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.024, 0.016], [0.028, 0.038], [0.018, 0.066], [0.004, 0.088]], 7, d.trim.weave(Weave::Rings(1)));
        k.lathe([0.0, 0.728, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.034, 0.010], [0.016, 0.022], [0.012, 0.034]], 9, d.trim);
        k.lathe([0.0, 0.766, 0.0], [0.0, 1.0, 0.0], &[[0.008, 0.0], [0.021, 0.012], [0.024, 0.024], [0.016, 0.038], [0.004, 0.044]], 8, glass);
    }));
    for w in 0..2 {
        let q = side(w);
        let wing = k.on(dome, |k| k.part(["wing0", "wing1"][w], [0.0, 0.0, RIM], |k| {
            let at = |deg: f32, r: f32, y: f32| round(q * deg, r, y) - Vec3::Z * RIM;
            // the foot of it, in brass
            k.gut(&[180.0f32, 150.0, 120.0, 90.0, 60.0, 30.0, 2.0].map(|a| (at(a, RIM, 0.006), 0.0075)), 5, d.trim);
            // light lies on its shoulders, here and there: it is there, then
            for (deg, wide, y0, y1) in [&[(46.0f32, 5.0f32, 0.13f32, 0.63f32), (55.0, 2.2, 0.27, 0.56), (112.0, 4.0, 0.36, 0.66)][..], &[(49.0, 6.0, 0.24, 0.66), (59.0, 2.4, 0.12, 0.50), (144.0, 3.6, 0.20, 0.55)]][w] {
                let n = 6;
                let p = |i: usize, z: f32| { let u = i as f32 / n as f32; let y = y0 + (y1 - y0) * u; at(deg + z * wide * 0.5 * (1.0 - (2.0 * u - 1.0).powi(4)) + 3.0 * (u - 0.5), bow(y) + 0.003, y) };
                for i in 0..n { k.quad([p(i + 1, -1.0), p(i, -1.0), p(i, 1.0), p(i + 1, 1.0)], None, glass.lit(if black { 0.8 } else { 1.2 }).edge(0.0).grain(0.0).polish(0.4)); }
            }
        }));
        k.on(wing, |k| {
            for (i, deg) in ROUND.into_iter().enumerate() {
                let foot = round(q * deg, RIM, 0.0) - Vec3::Z * RIM;
                let out = round(q * deg, 1.0, 0.0);
                let wire = d.poor && (i + 3 * w) % 4 == 1;
                k.part(RIBS[w][i], foot.into(), |k| {
                    k.gut(&BOW.map(|[y, r]| (out * (r - RIM) + Vec3::Y * y, if wire { 0.0022 } else if y == 0.455 { 0.0052 } else { 0.0036 - 0.0012 * y })), 4, if wire { S::COPPER } else { glass });
                });
            }
            // its breath, all over
            k.part(["fog0", "fog1"][w], [0.0; 3], |k| {
                for (a, b) in [(4.0f32, 31.0f32), (33.0, 63.0), (65.0, 95.0)] {
                    let at = |deg: f32, y: f32| (round(q * deg, 0.298, y) - Vec3::Z * RIM) * 3.0;
                    fine(k, 3.0, |k| mist(k, [at(a, 0.43), at(a, 0.03), at(b, 0.03), at(b, 0.43)], black, |x, y, _| 0.42 - 0.30 * (x - 0.5).abs() - 0.35 * (y - 0.55).abs()));
                }
            });
        });
    }
    // ---- and before her lips: three patches, one round the other
    for (i, n) in ["tip.mist0", "tip.mist1", "tip.mist2"].into_iter().enumerate() {
        k.on(dome, |k| k.part(n, [0.0, NECK[1] - TABLE + 0.136, -0.303], |k| {
            let h = 0.092f32 * 5.0;
            fine(k, 5.0, |k| mist(k, [Vec3::new(-h, h, 0.0), Vec3::new(-h, -h, 0.0), Vec3::new(h, -h, 0.0), Vec3::new(h, h, 0.0)], black, move |x, y, u| {
                let r = ((x - 0.5) * 2.0).hypot((y - 0.5) * 2.15) + 0.12 * (u - 0.5);
                let (a, b) = [(-1.0, 0.36), (0.36, 0.66), (0.66, 0.98)][i];
                if r >= a && r < b { 0.96 - 0.72 * r } else { 0.0 }
            }));
        }));
    }
    // ---- two wires, and two hooks. (Where each hook is is one thing, and how far it is drawn another)
    for i in 0..2 {
        let q = side(i);
        let at = k.on(table, |k| k.bone(["mouth0", "mouth1"][i], [q * PARK[0], PARK[1], PARK[2]]));
        let hook = k.on(at, |k| k.part(["tip.hook0", "tip.hook1"][i], [0.0; 3], |k| {
            k.gut(&[(Vec3::new(-q * 0.0055, -0.0015, 0.004), 0.0012), (Vec3::new(-q * 0.0030, -0.0045, -0.003), 0.0024), (Vec3::new(q * 0.006, 0.0, -0.0075), 0.0024), (Vec3::new(q * EYE[0], EYE[1], EYE[2]), 0.0022)], 4, S::STEEL);
            k.lathe([q * EYE[0], EYE[1], EYE[2] + 0.0025], [0.0, 0.0, -1.0], &[[0.0050, 0.0], [0.0050, 0.005]], 6, d.trim);
        }));
        let half = |k: &mut Bench, n: &str| { let b = k.free_bone(format!("tip.wire{i}.{n}")); k.on(b, |k| { k.tube([0.0; 3], [0.0, WIRE, 0.0], 0.0013, 4, S::STEEL.lit(1.25)); }); b };
        let (barrel, rod) = (half(k, "a"), half(k, "b"));
        k.joins.push(Join::Ram { barrel, rod, a: (table, Vec3::new(q * POST[0], POST[1], POST[2] - 0.004)), b: (hook, Vec3::new(q * EYE[0], EYE[1], EYE[2])) });
    }
    k.block([0.0, 0.0, 0.0], [0.56, 0.62, 0.56]);
}
/// How far out the glass is at that height.
fn bow(y: f32) -> f32 {
    let i = (0..BOW.len() - 2).rfind(|i| y >= BOW[*i][0]).unwrap_or(0);
    let u = ((y - BOW[i][0]) / (BOW[i + 1][0] - BOW[i][0])).clamp(0.0, 1.0);
    BOW[i][1] + (BOW[i + 1][1] - BOW[i][1]) * u
}
/// Breath on glass: `f` says how thick it lies, across and down, 0 .. 1.
fn mist(k: &mut Bench, c: [Vec3; 4], black: bool, f: impl Fn(f32, f32, f32) -> f32) {
    let m = S::ENAMEL.weave(Weave::Cast).lit(if black { 0.80 } else { 1.05 }).rust(0.0, 4.0).grain(0.1).edge(0.0).run(0.0);
    let pale = if black { [176, 196, 210, 255] } else { [214, 218, 208, 255] };
    quad_drawn(k, c, m, |x, y, u| (u < f(x, y, u)).then_some(pale));
}
/// One face between four corners (left above, left below, right below, right above), seen from both sides, of which there is only what `f` gives a colour (across, down, a throw of the dice).
fn quad_drawn(k: &mut Bench, c: [Vec3; 4], m: Stuff, f: impl Fn(f32, f32, f32) -> Option<[u8; 4]>) {
    let (o, a, d) = (c[0], c[3] - c[0], c[1] - c[0]);
    k.sheet(o.into(), a.into(), d.into(), m).draw(F::Skin, |t, dice| {
        for v in 0..t.h { for u in 0..t.w {
            let r = dice.f();
            // (which way the painting lies is settled by the longer side; it is asked for by place, and a stroke is a stroke either way)
            let x = (u as f32 + 0.5) / t.w as f32;
            let y = (v as f32 + 0.5) / t.h as f32;
            match f(x, y, r) { Some(p) => t.put(u, v, p), None => t.put(u, v, [0, 0, 0, 0]) }
        } }
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// The bearing of a place in its room, from the front towards her left, in degrees: how far the table has to turn to have it before her.
pub fn bearing(at: Vec3) -> f32 {
    (-at.x).atan2(-at.z).to_degrees()
}
/// The same number that [`Now::state`] is, for a job's `kind`: a score that turns the table has to know how it stands.
pub fn stood(state: f32) -> u8 {
    if state >= RUN_DOWN { 255 } else if state.abs() < 1.5 { 0 } else { (91.0 + (state / 2.0).round().clamp(-90.0, 90.0)) as u8 }
}
/// How the table has turned after somebody whose eyes are there: in ticks, and always one behind, so that she has them in the corner of her eye. Whoever passes behind her is lost there, and
/// awaited in front.
fn follows(at: Vec3) -> f32 {
    let b = bearing(at);
    let far = (b.abs() - 24.0).max(0.0).min(122.0) / TICK;
    let steps = (far.floor() + soft((far.fract() - 0.42) / 0.16)) * TICK;
    steps * b.signum() * soft((178.0 - b.abs()) / 26.0) * soft((Vec3::new(at.x, 0.0, at.z).length() - 0.35) / 0.3)
}
/// Out and in, nine times a minute: how full the lung is (0 .. 1), and how much stands on the glass. At night it leaves out every other one.
fn breath(c: f32, night: f32) -> (f32, f32) {
    const EACH: f32 = 6.6;
    let u = (c / EACH).rem_euclid(2.0);
    let one = |u: f32, k: f32| (hump(u, 0.02, 0.26, 0.32, 0.62) * k, hump(u, 0.36, 0.58, 0.72, 1.22) * k);
    // (this one, the one that is left out at night, and what is still there of the one before)
    let v = [one(u, 1.0), one(u - 1.0, 1.0 - night), one(u + 1.0, 1.0 - night)];
    v.into_iter().fold((0.0, 0.0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
}
/// The corners of her mouth are drawn for as long as somebody looks. At night her eyes are open.
pub fn face(now: &Now) -> Mask {
    let m = &now.heads[0];
    if !m.awake() { return Mask::default(); }
    let k = if now.state >= RUN_DOWN { 0.0 } else { since(now.clocks.stare, 0.6, 0.9) };
    Mask { smile: (k > 0.0).then_some(0.92 * k), lid: if now.clocks.night > 0.6 { [Some(1.0); 2] } else { [None; 2] }, ..Default::default() }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let m = &n.heads[0];
    let seed = crate::dice::mix(n.seed as u64 ^ 0xBE11);
    let c = n.clock + (seed % 1000) as f32 * 0.61;
    let awake = m.awake();
    let on = awake as u8 as f32;
    let down = n.state >= RUN_DOWN;
    let (fear, quiet) = (soft((m.fear - 0.35) / 0.3) * on, soft((m.mute - 0.62) / 0.16) * on);
    // ---- the works
    let goes = if down { 0.0 } else { 1.0 };
    let ticks = { let u = c * 2.2; u.floor() + soft(u.fract() * 5.0) };
    p.turn(rig.bone("balance"), Vec3::Z, 128.0 * (c * std::f32::consts::TAU * 1.1).sin() * goes);
    p.turn(rig.bone("cog0"), Vec3::Z, (ticks * 3.0).rem_euclid(360.0) * goes);
    p.turn(rig.bone("cog1"), Vec3::Z, 11.0 - (ticks * 3.0 * 11.0 / 9.0).rem_euclid(360.0) * goes);
    p.turn(rig.bone("key"), Vec3::Z, -(c * 0.35).rem_euclid(360.0) * goes + if down { 90.0 } else { 0.0 });
    // ---- the table: after whoever crosses the room; or it has stayed where it saw something
    // (one that nobody is in says how full it is, as any piece of furniture does: 0 to 1)
    let stays = n.state.abs() > 1.5 && !down;
    // (that is the works, and not she: it does so when she has been put out, and when there is nobody in it at all)
    let a = if stays { n.state } else if let (Some(e), false) = (n.eyes, down) { follows(e) * since(n.clocks.near, 1.6, 3.2) } else { 0.0 };
    let (table, pinion) = (rig.bone("table"), rig.bone("pinion"));
    p.turn(table, Vec3::Y, a + stir(c * 13.0, seed ^ 3) * 0.7 * fear);
    p.turn(pinion, Vec3::Y, -a * 8.0);
    // ---- the lung, and what stands on the glass of it
    let (full, stands) = breath(c, n.clocks.night);
    let fast = 0.5 + 0.5 * (c * 3.1).sin();
    let alive = on * goes;
    let full = (full * (1.0 - 0.75 * quiet) * (1.0 - fear) + (0.35 + 0.45 * fast) * fear) * alive;
    let stands = if m.there { (stands * (1.0 - quiet)).max(fear).max(soft(m.talk * 1.6) * 0.85) * alive } else { 0.0 };
    let lung = rig.bone("lung");
    let [short, thin] = OUT_OF_BREATH.map(|v| 1.0 + v);
    p.grow[lung as usize] *= Vec3::new(thin + 0.20 * full, short + 0.34 * full, thin + 0.20 * full);
    let up = mouth(m.class, 0).y - 0.118;
    for (i, n) in ["tip.mist0", "tip.mist1", "tip.mist2"].into_iter().enumerate() {
        let b = rig.bone(n);
        p.slide(b, Vec3::Y * up);
        p.grow[b as usize] = Vec3::splat(soft((stands - [0.10, 0.42, 0.74][i]) / 0.16).max(GONE));
    }
    for n in ["fog0", "fog1"] { p.grow[rig.bone(n) as usize] = Vec3::splat(if fear > 0.5 && m.there && alive > 0.0 { 1.0 } else { GONE }); }
    // ---- the wires: hooked in, slack, drawn when somebody looks; afraid, they tremble. (One in seven has been put in a little too low since it was last dusted)
    let draw = since(n.clocks.stare, 0.6, 0.9) * on * goes;
    let wrong = if seed >> 9 & 7 == 0 { Some((seed >> 12) as usize & 1) } else { None };
    for i in 0..2 {
        let q = side(i);
        let at = if m.there { Spot::On(rig.bone("seat0"), mouth(m.class, i)) } else { Spot::On(table, Vec3::new(q * PARK[0], PARK[1], PARK[2])) };
        p.rides.push((rig.bone(["mouth0", "mouth1"][i]), Rests { from: (at, Quat::IDENTITY), to: (at, Quat::IDENTITY), mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }));
        let hook = rig.bone(["tip.hook0", "tip.hook1"][i]);
        let low = if wrong == Some(i) { 0.45 } else { 1.0 };
        let shy = stir(c * 14.0, seed ^ (60 + i as u64)) * 0.0022 * fear;
        p.slide(hook, Vec3::new(q * DRAWN[0], DRAWN[1], 0.0) * draw * low + Vec3::new(shy, shy * 0.7, 0.0));
    }
}
/// How much shorter and thinner the lung is when there is nothing in it.
const OUT_OF_BREATH: [f32; 2] = [-0.16, -0.10];
/// How far a hook goes when its wire is drawn: out, and up.
const DRAWN: [f32; 2] = [0.009, 0.014];

// ------------------------------------------------------------------------------------------------ what it does when it is asked

struct Glass<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Throat,
    m: Manner,
    class: u8,
    k: f32,
    table: Id,
    pinion: Id,
    dome: Id,
    wings: [Id; 2],
    lung: Id,
    hook: [Id; 2],
    mouth: [Id; 2],
    mist: [Id; 3],
    fog: [Id; 2],
    /// how far the table has been turned, over whatever it does by itself
    yaw: f32,
    /// how it stands by itself, if it has stayed turned; and has it been wound? (If not there is no breath in it, and nothing that would turn it or draw a wire.)
    stays: Option<f32>,
    air: bool,
}
impl<'a> Glass<'a> {
    fn of(rig: &'a Rig, j: &'a Job, k: f32) -> Glass<'a> {
        let mind = throat::mind(j);
        let b = |n: &str| rig.bone(n);
        Glass { rig, j, q: Throat::of(rig, 0), m: Manner::of(&mind), class: mind.class, k, table: b("table"), pinion: b("pinion"), dome: b("dome"), wings: [b("wing0"), b("wing1")], lung: b("lung"), hook: [b("tip.hook0"), b("tip.hook1")], mouth: [b("mouth0"), b("mouth1")], mist: [b("tip.mist0"), b("tip.mist1"), b("tip.mist2")], fog: [b("fog0"), b("fog1")], yaw: 0.0, stays: (1..=181).contains(&j.kind).then_some((j.kind as f32 - 91.0) * 2.0), air: j.kind != 255 }
    }
    fn secs(&self, v: f32) -> f32 {
        self.m.secs(v * self.k)
    }
    fn begins(&self, s: &mut Score) {
        for b in self.mist.into_iter().chain(self.fog) { s.mine(b); s.set(b, Dof::Size, -1.0); }
    }
    fn user(&self, j: J) -> Spot {
        Spot::Of(throat::user(self.rig), j, Vec3::ZERO)
    }
    fn lips(&self) -> Spot {
        Spot::On(self.q.seat, mouth(self.class, 0) * Vec3::new(0.0, 1.0, 1.0))
    }
    /// What the table lacks to have her face that quite.
    fn lacks(&self, at: Vec3) -> f32 {
        let d = bearing(at) - self.stands(at);
        (d + 180.0).rem_euclid(360.0) - 180.0
    }
    /// How it stands by itself while somebody is there.
    fn stands(&self, at: Vec3) -> f32 {
        self.stays.unwrap_or(if self.air { follows(at) } else { 0.0 })
    }
    // ---- the table, tick by tick
    fn turns(&mut self, s: &mut Score, t: f32, to: f32, each: f32) -> f32 {
        if !self.air { return t; }
        let n = ((to - self.yaw).abs() / TICK).ceil().max(1.0) as i32;
        let (from, mut t) = (self.yaw, t);
        for i in 1..=n {
            let v = from + (to - from) * i as f32 / n as f32;
            s.go(self.table, Dof::RY, t, each * 0.62, v, Ease::Hit);
            s.go(self.pinion, Dof::RY, t, each * 0.62, -v * 8.0, Ease::Hit);
            s.sound(t + each * 0.55, "arm.mill.head.tick", Spot::On(self.table, Vec3::ZERO), 0.32, 0.86 + 0.02 * (i % 3) as f32);
            t += each;
        }
        self.yaw = to;
        t
    }
    /// Once all the way round, and on to there.
    fn goes_round(&mut self, s: &mut Score, t: f32, to: f32, dir: f32, each: f32) -> f32 {
        if !self.air { return t; }
        let t = self.turns(s, t, to + 360.0 * dir, each) + 0.01;
        // (three hundred and sixty degrees are none)
        s.go(self.table, Dof::RY, t, 0.0001, to, Ease::Line);
        s.go(self.pinion, Dof::RY, t, 0.0001, -to * 8.0, Ease::Line);
        self.yaw = to;
        t
    }
    // ---- the glass
    fn lifts(&self, s: &mut Score, t: f32, long: f32, to: f32, e: Ease) -> f32 {
        let was = s.now(self.dome, Dof::Y, t);
        let n = ((to - was).abs() / 0.034).round() as i32;
        for i in 0..n { s.sound(t + long * (i as f32 + 0.5) / n as f32, "arm.mill.head.ratchet", Spot::On(self.dome, Vec3::new(0.0, 0.0, RIM)), 0.18, if to > was { 1.25 } else { 1.05 }); }
        let e = s.go(self.dome, Dof::Y, t, long, to, e);
        if to <= 0.001 { s.sound(e, "arm.mill.head.pane", Spot::On(self.dome, Vec3::ZERO), 0.35, 1.1); }
        e
    }
    fn opens(&self, s: &mut Score, t: f32, long: f32, deg: f32, late: f32) -> f32 {
        for w in 0..2 {
            let t = t + late * w as f32;
            s.go(self.wings[w], Dof::RY, t, long, -side(w) * deg, if deg > 1.0 { Ease::Soft } else { Ease::In });
            if deg <= 1.0 { s.sound(t + long, "arm.mill.head.pane", Spot::On(self.wings[w], Vec3::new(0.0, 0.2, -0.5)), 0.30, 1.35 + 0.1 * w as f32); }
        }
        s.sound(t, "arm.mill.head.ring", Spot::On(self.dome, Vec3::new(0.0, 0.2, RIM)), 0.25, 1.4);
        t + long + late
    }
    // ---- the wires
    fn draws(&self, s: &mut Score, i: usize, t: f32, long: f32, v: f32, e: Ease) -> f32 {
        if !self.air { return t + long; }
        s.go(self.hook[i], Dof::X, t, long, side(i) * DRAWN[0] * v, e);
        let t = s.go(self.hook[i], Dof::Y, t, long, DRAWN[1] * v, e);
        if v > 0.5 { s.sound(t - long * 0.4, "arm.mill.head.taut", Spot::On(self.hook[i], Vec3::ZERO), 0.22, 1.5 + 0.1 * i as f32); }
        t
    }
    /// One corner, and the other: and she smiles.
    fn smiles(&self, s: &mut Score, t: f32, first: usize, long: f32, late: f32) -> f32 {
        if !self.air { return t + late + long; }
        let e = if self.m.is(Mood::Cross) { Ease::Hit } else { Ease::Stalk };
        self.draws(s, first, t, long, 1.0, e);
        self.draws(s, 1 - first, t + late, long, 1.0, e);
        s.smile(0, t, long * 0.8, Some(0.40));
        s.smile(0, t + late.max(long * 0.8), long, Some(0.95));
        t + late + long
    }
    fn lets_go(&self, s: &mut Score, t: f32, first: usize, late: f32) -> f32 {
        if !self.air { return t + 0.5 + late; }
        self.draws(s, first, t, 0.16, 0.0, Ease::Drop);
        self.draws(s, 1 - first, t + late, 0.16, 0.0, Ease::Drop);
        s.smile(0, t + 0.02, 0.22 + late, Some(0.0));
        s.smile(0, t + 0.45 + late, 0.02, None);
        t + 0.5 + late
    }
    fn at_the_mouth(&self, i: usize) -> Spot {
        Spot::On(self.q.seat, mouth(self.class, i))
    }
    fn at_rest(&self, i: usize) -> Spot {
        Spot::On(self.table, Vec3::new(side(i) * PARK[0], PARK[1], PARK[2]))
    }
    /// Both hooks begin in the corners of her mouth, or on their pins.
    fn hooks_begin(&self, s: &mut Score, hooked: bool) {
        for i in 0..2 { s.rides(self.rig, self.mouth[i], 0.0, 0.0, if hooked { self.at_the_mouth(i) } else { self.at_rest(i) }, Quat::IDENTITY, Ease::Line, [0.0; 3]); }
    }
    /// It goes up along her chin, feels for the corner, and is in.
    fn hooks_in(&self, s: &mut Score, i: usize, t: f32, long: f32) -> f32 {
        let q = side(i);
        let near = self.at_the_mouth(i).off([-q * 0.006, -0.026, -0.016]);
        let e = s.rides(self.rig, self.mouth[i], t, long * 0.50, near, Quat::from_rotation_z(q * 0.5), Ease::Stalk, [q * 0.03, 0.0, -0.05]);
        let e = s.rides(self.rig, self.mouth[i], e + 0.02, long * 0.22, self.at_the_mouth(i).off([q * 0.005, 0.004, -0.010]), Quat::from_rotation_z(q * 0.2), Ease::Soft, [0.0; 3]);
        let e = s.rides(self.rig, self.mouth[i], e + 0.03, long * 0.16, self.at_the_mouth(i), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        s.sound(e, "arm.mill.head.hook", self.at_the_mouth(i), 0.30, 1.6);
        s.cue(e, What::Hurt(0.02));
        e
    }
    fn hooks_out(&self, s: &mut Score, i: usize, t: f32, long: f32) -> f32 {
        let q = side(i);
        // (it takes the corner along for as far as that goes)
        let e = s.rides(self.rig, self.mouth[i], t, long * 0.26, self.at_the_mouth(i).off([q * 0.012, -0.004, -0.010]), Quat::from_rotation_z(-q * 0.3), Ease::Out, [0.0; 3]);
        s.sound(e, "arm.mill.head.unhook", self.at_the_mouth(i), 0.28, 1.6);
        s.cue(e, What::Hurt(0.02));
        s.rides(self.rig, self.mouth[i], e, long * 0.70, self.at_rest(i), Quat::IDENTITY, Ease::Soft, [q * 0.05, 0.03, -0.05])
    }
    // ---- breath
    /// So deep a breath, in and out. Says when it is out.
    fn breathes(&self, s: &mut Score, t: f32, inn: f32, out: f32, deep: f32) -> f32 {
        if !self.air { return t + inn + 0.10 + out; }
        let l = self.lung;
        s.go(l, Dof::Long, t, inn, 0.30 * deep, Ease::Soft);
        s.go(l, Dof::Wide, t, inn, 0.20 * deep, Ease::Soft);
        s.sound(t, "arm.mill.head.breath", Spot::On(self.lung, Vec3::NEG_Y * 0.08), 0.35 * deep, 1.25);
        let u = t + inn + 0.10;
        s.go(l, Dof::Long, u, out, -0.04 * deep, Ease::Soft);
        s.go(l, Dof::Wide, u, out, -0.03 * deep, Ease::Soft);
        s.go(l, Dof::Long, u + out, 0.35, 0.0, Ease::Soft);
        s.go(l, Dof::Wide, u + out, 0.35, 0.0, Ease::Soft);
        s.sound(u, "arm.mill.head.breath", self.lips(), 0.25 * deep, 1.0);
        u + out
    }
    /// And it stands on the glass: so many of the patches, for so long; it goes from the rim inwards.
    fn mists(&self, s: &mut Score, t: f32, many: usize, stays: f32) -> f32 {
        let mut end = t;
        if !self.air { return end; }
        for i in 0..many.min(3) {
            s.go(self.mist[i], Dof::Size, t + 0.11 * i as f32, 0.14, 0.0, Ease::Out);
            end = s.go(self.mist[i], Dof::Size, t + stays + 0.22 * (many.min(3) - i) as f32, 0.20, -1.0, Ease::In).max(end);
        }
        end
    }
    fn all_over(&self, s: &mut Score, t: f32, stays: f32) {
        for b in self.fog { s.go(b, Dof::Size, t, 0.02, 0.0, Ease::Line); s.go(b, Dof::Size, t + stays, 0.02, -1.0, Ease::Line); }
    }
    fn speaks(&self, s: &mut Score, t: f32, about: &'static str) {
        if throat::awake(self.j) { s.say(t, Voice::Head, about); }
    }
}

/// What it has for a limb, for the scores that all machines have in common: breath, and two wires. And the glass has to be opened first, whatever it is.
struct Air { hooked: bool }
impl Limb for Air {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let j = Job::default();
        let b = Glass::of(rig, &j, 1.0);
        if t <= 0.0 && long <= 0.0 {
            s.mine(b.lung);
            if life < 0.5 { s.set(b.lung, Dof::Long, OUT_OF_BREATH[0]); s.set(b.lung, Dof::Wide, OUT_OF_BREATH[1]); }
            return 0.0;
        }
        if life > 0.5 {
            // a first breath, and then it goes by itself
            let e = b.breathes(s, t, long * 0.45, long * 0.40, 1.0);
            return e;
        }
        // it goes out of it, and the corners fall
        s.go(b.lung, Dof::Long, t, long, OUT_OF_BREATH[0], Ease::Soft);
        s.go(b.lung, Dof::Wide, t, long, OUT_OF_BREATH[1], Ease::Soft);
        for i in 0..2 { s.go(b.hook[i], Dof::Y, t, long * 0.5, -0.004, Ease::Drop); s.go(b.hook[i], Dof::Y, t + long + 0.2, 0.3, 0.0, Ease::Soft); }
        t + long
    }
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let j = Job::default();
        let mut b = Glass::of(rig, &j, 1.0);
        match i % 3 {
            // the wires are drawn, and let go: a smile with nobody in it
            0 if self.hooked => { b.draws(s, 0, t, 0.16, 1.0, Ease::Snap); b.draws(s, 1, t + 0.05, 0.16, 1.0, Ease::Snap); s.smile(0, t, 0.16, Some(0.95)); b.draws(s, 0, t + 0.45, 0.14, 0.0, Ease::Drop); b.draws(s, 1, t + 0.40, 0.14, 0.0, Ease::Drop); s.smile(0, t + 0.42, 0.18, Some(0.0)); s.smile(0, t + 0.64, 0.02, None); t + 0.62 }
            1 => { let e = b.turns(s, t, TICK, 0.13); b.turns(s, e + 0.16, 0.0, 0.13) }
            _ => { let l = b.lung; let was = s.now(l, Dof::Long, t); s.go(l, Dof::Long, t, 0.22, 0.22, Ease::Out); s.sound(t, "arm.mill.head.breath", Spot::On(l, Vec3::ZERO), 0.4, 1.4); s.go(l, Dof::Long, t + 0.30, 0.38, was, Ease::Soft) }
        }
    }
    /// Its own breath, on the glass before its lips: the first thing it sees that it has done.
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.bone("tip.mist0"), Vec3::ZERO)
    }
    /// The glass goes up by a hand, and opens like something that has ribs.
    fn comes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let b = Glass::of(rig, j, 1.0);
        let q = s.dice.range(0.9, 1.15);
        b.lifts(s, t, 0.26 * q, 0.085, Ease::Notch(3));
        b.opens(s, t + 0.14 * q, 0.40 * q, 66.0, 0.05) - 0.06
    }
    fn goes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let b = Glass::of(rig, j, 1.0);
        let q = s.dice.range(0.9, 1.2);
        let late = s.dice.range(0.04, 0.16);
        let e = b.opens(s, t, 0.36 * q, 0.0, late);
        b.lifts(s, e - 0.04, 0.24 * q, 0.0, Ease::Oil)
    }
    fn fastens(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let b = Glass::of(rig, j, 1.0);
        let first = s.dice.below(2);
        let e = b.hooks_in(s, first, t, 0.40);
        b.hooks_in(s, 1 - first, t + 0.20, 0.40).max(e)
    }
    fn undoes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let b = Glass::of(rig, j, 1.0);
        let first = s.dice.below(2);
        let e = b.hooks_out(s, first, t, 0.42);
        b.hooks_out(s, 1 - first, t + 0.24, 0.42).max(e) - 0.12
    }
    fn aside(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, until: f32) {
        self.comes(s, rig, j, t);
        self.goes(s, rig, j, (until - 0.95).max(t + 0.9));
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let what = MAKE.options.get(j.option as usize).map_or("", |o| o.id);
    let k = s.dice.range(0.90, 1.14);
    let mut b = Glass::of(rig, j, k);
    if j.option < throat::OWN as u8 { b.hooks_begin(&mut s, what != "in"); for m in b.mist.into_iter().chain(b.fog) { s.mine(m); s.set(m, Dof::Size, -1.0); } }
    if throat::shared(&mut s, rig, spec, j, &Air { hooked: what != "in" || throat::awake(j) }) {
        match what {
            "torn" => shatters(&mut s, &b),
            // (whoever is tipped forward must not have a glass before her)
            "mend" => { let a = Air { hooked: true }; a.comes(&mut s, rig, j, 0.0); let t = s.long - 0.85; a.goes(&mut s, rig, j, t); }
            "wiped" => {}
            _ => {}
        }
        return s.done();
    }
    b.begins(&mut s);
    s.fight(0, 0.0, 0.1, 0.3);
    match what {
        "look" => look(&mut s, &mut b),
        "close" => close(&mut s, &mut b),
        "tap" => tap(&mut s, &mut b),
        "dust" => dust(&mut s, &mut b),
        "guest" => guest(&mut s, &mut b),
        "witness" => witness(&mut s, &mut b),
        "wind" => wind(&mut s, &mut b),
        _ => empty(&mut s, &mut b),
    }
    s.sees(0, s.long - 0.1, None);
    s.done()
}

/// It turns round to them, breathes in, and smiles for as long as they look.
fn look(s: &mut Score, b: &mut Glass) {
    if !b.air { return only_looks(s, b); }
    let lacks = b.lacks(b.j.at);
    let each = b.secs(s.dice.range(0.070, 0.095));
    s.sees(0, 0.0, Some(b.user(J::Face)));
    // straight to them, and one too many; or the long way round, so that they have seen all of it
    let round = s.dice.chance(0.38);
    let dir = if lacks == 0.0 { s.dice.sign() } else { lacks.signum() };
    let t = if round { b.goes_round(s, 0.04, lacks, -dir, each) } else {
        let t = b.turns(s, 0.04, lacks + dir * TICK * s.dice.clone().int(1, 2) as f32, each * 1.2);
        b.turns(s, t + b.secs(0.12), lacks, each * 1.2)
    };
    // ---- in, and out; it stands before her mouth, and through it one sees the wires go up
    let (quiet, kind) = (b.m.is(Mood::Quiet), b.m.kind());
    let out = b.breathes(s, (t - b.secs(0.55)).max(0.08), b.secs(0.50), b.secs(0.45), if quiet { 0.25 } else { 1.1 });
    let first = s.dice.below(2);
    let late = b.secs(s.dice.range(0.06, 0.34));
    let up = b.smiles(s, out - b.secs(0.42), first, b.secs(0.34), late);
    if !quiet { b.mists(s, out - 0.25, 3, if kind { 0.45 } else { b.secs(0.7) }); }
    if b.m.is(Mood::Afraid) { b.all_over(s, 0.05, up + 0.9); }
    let said = up - b.secs(0.10);
    s.deed(said, Deed::Serve(0));
    b.speaks(s, said, "look");
    let mut t = up + b.secs(0.35);
    if s.dice.chance(0.3) {
        // one of them slips, and is drawn again
        let i = s.dice.below(2);
        b.draws(s, i, t, 0.06, 0.1, Ease::Drop);
        s.smile(0, t, 0.05, Some(0.35));
        s.sound(t, "arm.mill.slip", Spot::On(b.hook[i], Vec3::ZERO), 0.25, 1.8);
        let e = b.draws(s, i, t + 0.22, b.secs(0.26), 1.0, Ease::Stalk);
        s.smile(0, t + 0.24, b.secs(0.28), Some(0.95));
        t = e;
    }
    if kind {
        // one long breath over the whole inside of it, until there is nothing between them any more
        let e = b.breathes(s, t - 0.1, b.secs(0.35), b.secs(0.50), 1.4);
        b.mists(s, e - 0.45, 3, 0.55);
        b.all_over(s, e - 0.30, 0.95);
        t = e + 0.65;
        s.smile(0, t, 0.3, Some(0.55));
    }
    let hold = b.secs(s.dice.range(0.75, 1.30));
    let t = b.lets_go(s, t + hold, 1 - first, s.dice.clone().range(0.0, 0.14));
    let t = b.turns(s, t - 0.1, 0.0, 0.10);
    s.end(t + 0.12);
}

/// The same, when it has run down. Nothing turns, nothing is drawn. Only her eyes go to them, one lid is slower than the other; and what she does with her mouth she does herself.
fn only_looks(s: &mut Score, b: &mut Glass) {
    let t = b.secs(s.dice.range(0.30, 0.70));
    s.sees(0, t, Some(b.user(J::Face)));
    let slow = s.dice.below(2);
    for e in 0..2 { let u = t + 0.08 * (e == slow) as u8 as f32; s.lid(0, e, u, 0.12, Some(0.15)); s.lid(0, e, u + 0.16, 0.30, Some(1.0)); s.lid(0, e, u + 0.6, 0.02, None); }
    s.go(b.q.seat, Dof::RX, t, 0.8, -2.0, Ease::Soft);
    let said = t + b.secs(0.65);
    s.deed(said, Deed::Serve(0));
    b.speaks(s, said, "still");
    // (it is very small, and it is hers)
    if b.m.kind() || b.m.is(Mood::Even) { s.smile(0, said + 0.3, 0.7, Some(0.22)); s.smile(0, said + 1.5, 0.5, Some(0.0)); s.smile(0, said + 2.02, 0.02, None); }
    s.go(b.q.seat, Dof::RX, said + 1.2, 0.8, 0.0, Ease::Soft);
    s.end(said + 2.2);
}

/// The glass goes up by a hand, and one hears her; it sinks when one straightens up, whether she has done or not.
fn close(s: &mut Score, b: &mut Glass) {
    let lacks = b.lacks(b.j.at);
    s.sees(0, 0.0, Some(b.user(J::Face)));
    let t = if lacks.abs() > 8.0 { b.turns(s, 0.04, lacks, 0.12) } else { 0.05 };
    let high = s.dice.range(0.10, 0.155) * b.m.far.clamp(0.8, 1.2);
    let long = b.secs(s.dice.range(0.65, 0.95));
    let e = match s.dice.below(3) { 0 => Ease::Soft, 1 => Ease::Notch(4), _ => Ease::Stalk };
    let up = b.lifts(s, t + 0.10, long, high, e);
    // (whatever has stood on the glass goes: there is air between them)
    let deep = b.breathes(s, t, b.secs(0.5), b.secs(0.6), 0.9);
    if !b.m.is(Mood::Quiet) { b.mists(s, deep - b.secs(0.6), 2, 0.25); }
    let said = up + b.secs(0.25);
    s.deed(said, Deed::Serve(0));
    b.speaks(s, said, "close");
    s.go(b.q.seat, Dof::RX, said - 0.1, 0.45, -3.5, Ease::Soft);
    // ---- and it comes down: at the end of what she says, or on the last word of it
    let waits = s.dice.chance(0.55);
    let holds = b.secs(if waits { s.dice.range(1.55, 2.05) } else { s.dice.range(0.85, 1.25) });
    let down = said + holds;
    let sinks = b.secs(s.dice.range(0.70, 1.05));
    let e = b.lifts(s, down, sinks * 0.8, 0.022, Ease::Oil);
    let shut = b.lifts(s, e + 0.02, 0.07, 0.0, Ease::Drop);
    s.go(b.q.seat, Dof::RX, down, 0.6, 0.0, Ease::Soft);
    if !waits {
        // one sees that she goes on
        let mut u = shut - 0.6;
        while u < shut + 0.75 { let v = s.dice.range(0.15, 0.8); s.lips(0, u, 0.05, Some(v)); s.lips(0, u + 0.07, 0.05, Some(0.05)); u += s.dice.range(0.13, 0.21); }
        s.lips(0, u, 0.02, None);
        b.mists(s, shut + 0.05, 2, 0.5);
    } else if !b.m.is(Mood::Quiet) { b.mists(s, shut + 0.1, 2, 0.3); }
    let t = if b.yaw != 0.0 { b.turns(s, shut + b.secs(0.5), 0.0, 0.12) } else { shut + 0.4 };
    s.end((t + 0.15).max(shut + 1.25));
}

/// A finger against the glass. She starts, the wires slip: for half a second one sees whose face it is.
fn tap(s: &mut Score, b: &mut Glass) {
    let at = Vec3::new(b.j.at.x, 0.0, b.j.at.z).normalize_or(Vec3::NEG_Z);
    let t = 0.03;
    let place = Spot::At(at * RIM + Vec3::Y * (NECK[1] + 0.2));
    for i in 0..s.dice.int(1, 3) { s.sound(t + 0.12 * i as f32, "arm.mill.head.pane", place, 0.45, 1.3); }
    s.cue(t, What::Hurt(0.03));
    s.deed(t + 0.07, Deed::Serve(0));
    s.go(b.dome, Dof::RY, t, 0.03, 1.6, Ease::Hit);
    s.go(b.dome, Dof::RY, t + 0.05, 0.25, 0.0, Ease::Soft);
    // ---- she starts
    let start = 0.7 + 0.6 * b.m.far;
    s.go(b.q.seat, Dof::Z, t + 0.05, 0.06, 0.016 * start, Ease::Hit);
    s.go(b.q.seat, Dof::RX, t + 0.05, 0.06, 5.0 * start, Ease::Hit);
    s.go(b.q.seat, Dof::Z, t + 0.30, 0.50, 0.0, Ease::Soft);
    s.go(b.q.seat, Dof::RX, t + 0.30, 0.50, 0.0, Ease::Soft);
    for e in 0..2 { s.lid(0, e, t + 0.05, 0.04, Some(1.2)); s.lid(0, e, t + 0.55, 0.25, Some(1.0)); s.lid(0, e, t + 0.85, 0.02, None); }
    s.sees(0, t + 0.06, Some(b.user(J::Face)));
    // the lung forgets itself
    if b.air { s.go(b.lung, Dof::Long, t + 0.04, 0.08, 0.26, Ease::Hit); s.go(b.lung, Dof::Long, t + b.secs(0.65), 0.45, 0.0, Ease::Soft); }
    // ---- the wires slip: whichever, and for how long
    let first = s.dice.below(2);
    let both = s.dice.chance(0.6);
    let own = b.secs(s.dice.range(0.32, 0.62));
    for i in 0..2 {
        if i != first && !both || !b.air { continue; }
        s.go(b.hook[i], Dof::Y, t + 0.06, 0.05, -0.012, Ease::Drop);
        s.sound(t + 0.07, "arm.mill.slip", Spot::On(b.hook[i], Vec3::ZERO), 0.3, 1.8 + 0.1 * i as f32);
    }
    s.smile(0, t + 0.05, 0.05, Some(if b.m.is(Mood::Cross) { -0.7 } else { -0.35 }));
    if throat::awake(b.j) { s.shows(0, t + 0.06, own, if b.m.is(Mood::Cross) { crate::body::Feeling::Anger } else { crate::body::Feeling::Fear }, 0.8); }
    // a tick back
    if s.dice.chance(0.7) { let d = s.dice.sign() * TICK; let e = b.turns(s, t + 0.06, d, 0.09); b.turns(s, e + own, 0.0, 0.11); }
    // ---- and they are drawn again
    let t = t + 0.08 + own;
    for i in 0..2 { b.draws(s, i, t + 0.07 * (i != first) as u8 as f32, b.secs(0.24), 1.0, Ease::Stalk); }
    if b.air { s.smile(0, t, b.secs(0.28), Some(0.95)); } else { s.smile(0, t, 0.30, Some(0.0)); s.smile(0, t + 0.40, 0.02, None); }
    if !b.m.is(Mood::Quiet) { b.mists(s, t + 0.10, 2, 0.15); }
    let t = t + b.secs(0.28) + b.secs(s.dice.range(0.12, 0.4));
    let t = b.lets_go(s, t, first, 0.05);
    s.end(t + 0.10);
}

/// The glass off, a cloth over her, the wires set anew; the glass on.
fn dust(s: &mut Score, b: &mut Glass) {
    b.hooks_begin(s, true);
    let a = Air { hooked: true };
    let hand = Spot::Of(throat::user(b.rig), J::HandR, Vec3::ZERO);
    s.sees(0, 0.0, Some(hand));
    let open = a.comes(s, b.rig, b.j, 0.06);
    // ---- the hooks come out, so that nothing is torn
    let first = s.dice.below(2);
    let t = b.hooks_out(s, first, open, b.secs(0.36));
    let t = b.hooks_out(s, 1 - first, t - 0.22, b.secs(0.36)).max(t);
    // ---- it shuts her lids for her: one, the other; then it goes over all of her, and into the corners
    let wipes = if b.j.much > 1.0 { b.j.much.clamp(2.0, 30.0) * 0.45 } else { b.secs(s.dice.range(1.5, 2.1)) };
    let until = t + wipes;
    let e0 = s.dice.below(2);
    for (n, e) in [e0, 1 - e0].into_iter().enumerate() { let u = t + 0.10 + 0.24 * n as f32; s.lid(0, e, u, 0.02, Some(1.0)); s.lid(0, e, u + 0.02, 0.16, Some(0.0)); s.sound(u, "arm.mill.head.leaf", b.q.face(), 0.14, 0.9); }
    let mut u = t + 0.05;
    let mut q = s.dice.sign();
    while u < until - 0.25 {
        let one = s.dice.range(0.28, 0.50);
        s.go(b.q.seat, Dof::RZ, u, one, q * s.dice.clone().range(1.5, 4.0), Ease::Soft);
        s.go(b.q.seat, Dof::RY, u, one, -q * s.dice.clone().range(1.0, 5.0), Ease::Soft);
        s.go(b.q.seat, Dof::RX, u, one * 0.6, s.dice.clone().range(-1.0, 3.5), Ease::Soft);
        s.sound(u + 0.1, "arm.mill.head.leaf", b.q.face(), 0.12, s.dice.clone().range(0.7, 1.0));
        q = -q;
        u += one * s.dice.range(0.8, 1.15);
    }
    for d in [Dof::RZ, Dof::RY, Dof::RX] { s.go(b.q.seat, d, u, 0.35, 0.0, Ease::Soft); }
    // one eye looks whether it is over
    s.lid(0, e0, u + 0.05, 0.14, Some(0.5));
    s.lid(0, e0, u + 0.45, 0.15, Some(1.0));
    s.lid(0, 1 - e0, u + 0.50, 0.15, Some(1.0));
    for e in 0..2 { s.lid(0, e, u + 0.8, 0.02, None); }
    // ---- the wires, with a fingertip. They are tried, once: and one time in seven nobody sees that it has gone wrong
    let t = b.hooks_in(s, 1 - first, u + 0.12, b.secs(0.40));
    let t = b.hooks_in(s, first, t - 0.10, b.secs(0.40));
    let wrong = s.dice.chance(0.15);
    b.draws(s, 0, t + 0.05, 0.20, if wrong && first == 0 { 0.3 } else { 1.0 }, Ease::Snap);
    b.draws(s, 1, t + 0.10, 0.20, if wrong && first == 1 { 0.3 } else { 1.0 }, Ease::Snap);
    if b.air { s.smile(0, t + 0.06, 0.24, Some(if wrong { 0.45 } else { 0.95 })); }
    s.deed(t + 0.12, Deed::Serve(0));
    b.speaks(s, t + 0.2, "dust");
    s.sees(0, t, Some(b.user(J::Face)));
    let t = t + b.secs(0.55);
    b.lets_go(s, t, 0, 0.06);
    let shut = a.goes(s, b.rig, b.j, t + 0.1);
    // ---- and it is all as it was: she breathes on it at once
    if !b.m.is(Mood::Quiet) { b.breathes(s, shut - 0.4, 0.35, 0.40, 1.0); b.mists(s, shut + 0.22, 3, 0.35); }
    s.end((shut + 0.9).max(t + 1.2));
}

/// It is shown: once round; it smiles; the glass goes up; it says something, and the glass comes down in the middle of it.
fn guest(s: &mut Score, b: &mut Glass) {
    let lacks = b.lacks(b.j.at);
    s.sees(0, 0.0, Some(b.user(J::Face)));
    let dir = s.dice.sign();
    let each = b.secs(s.dice.range(0.085, 0.115));
    let t = b.goes_round(s, 0.06, lacks, dir, each);
    let first = s.dice.below(2);
    let late = s.dice.range(0.05, 0.2);
    let up = b.smiles(s, t + 0.05, first, b.secs(0.30), late);
    b.breathes(s, t, b.secs(0.45), b.secs(0.5), 1.0);
    // ---- up, by two hands
    let high = b.lifts(s, up - 0.1, b.secs(0.62), 0.24, Ease::Soft);
    let said = high + 0.05;
    s.deed(said, Deed::Serve(0));
    b.speaks(s, said, "guest");
    // (she needs her mouth for it)
    b.lets_go(s, said - 0.12, first, 0.04);
    s.sees(0, said, Some(b.user(J::Face)));
    s.go(b.q.seat, Dof::RX, said, 0.4, -4.0, Ease::Soft);
    // ---- it comes down, in the middle of it
    let cut = said + b.secs(s.dice.range(0.75, 1.9));
    let e = b.lifts(s, cut, 0.30, 0.03, Ease::In);
    let shut = b.lifts(s, e, 0.05, 0.0, Ease::Drop);
    s.cue(shut, What::Jolt(0.015));
    s.go(b.q.seat, Dof::RX, cut, 0.4, 0.0, Ease::Soft);
    // ---- and she goes on, in there; one sees it by the glass. Or she does not
    let mut t = shut;
    if s.dice.chance(0.65) && !b.m.is(Mood::Quiet) {
        for i in 0..s.dice.int(2, 4) as usize {
            for n in 0..3 { let u = t + 0.10 * n as f32; let v = s.dice.range(0.3, 0.9); s.lips(0, u, 0.04, Some(v)); s.lips(0, u + 0.05, 0.04, Some(0.05)); }
            s.go(b.mist[0], Dof::Size, t + 0.05, 0.08, 0.0, Ease::Out);
            s.go(b.mist[1], Dof::Size, t + 0.12, 0.08, if i % 2 == 0 { 0.0 } else { -0.4 }, Ease::Out);
            s.go(b.mist[1], Dof::Size, t + 0.30, 0.10, -1.0, Ease::In);
            t += b.secs(s.dice.range(0.38, 0.62));
        }
        s.lips(0, t, 0.02, None);
        s.go(b.mist[0], Dof::Size, t + 0.25, 0.2, -1.0, Ease::In);
    } else { t += b.secs(0.7); }
    // ---- until the wires remind her
    let e = b.smiles(s, t, 1 - first, b.secs(0.26), 0.10);
    let t = b.lets_go(s, e + b.secs(0.8), first, 0.08);
    let t = b.turns(s, t - 0.1, 0.0, 0.12);
    s.end(t + 0.15);
}

/// Something has been done in this room. The table ticks round to the door they went out by, and stays like that, whatever the wires do.
fn witness(s: &mut Score, b: &mut Glass) {
    let at = if b.j.at.length() > 0.1 { b.j.at } else { Vec3::new(0.0, 1.4, -3.0) };
    let v = b.lacks(at);
    // ---- she has seen it before the table has
    s.sees(0, 0.0, Some(Spot::At(at)));
    s.eyes(0, 0.0, Some(Spot::At(at)));
    for e in 0..2 { s.lid(0, e, 0.02, 0.05, Some(1.2)); }
    // no breath
    let full = if b.air { 1.0 } else { 0.0 };
    s.go(b.lung, Dof::Long, 0.02, 0.09, 0.24 * full, Ease::Hit);
    s.go(b.lung, Dof::Wide, 0.02, 0.09, 0.16 * full, Ease::Hit);
    if b.air { s.sound(0.02, "arm.mill.head.breath", b.lips(), 0.35, 1.5); }
    let each = b.secs(s.dice.range(0.13, 0.20));
    let wait = b.secs(s.dice.range(0.12, 0.45));
    let t = b.turns(s, wait, v, each);
    s.sound(t, "arm.mill.head.pawl", Spot::On(b.table, Vec3::ZERO), 0.45, 0.9);
    let said = t.max(b.secs(1.0));
    s.deed(said, Deed::Serve(0));
    b.speaks(s, said + 0.1, "witness");
    // ---- the wires do what wires do
    let first = s.dice.below(2);
    let up = b.smiles(s, said + b.secs(0.12), first, b.secs(0.42), b.secs(0.25));
    s.shows(0, said, up - said + 0.8, crate::body::Feeling::Fear, 0.5);
    let hold = up + b.secs(s.dice.range(0.7, 1.4));
    s.go(b.lung, Dof::Long, hold, 0.8, 0.0, Ease::Soft);
    s.go(b.lung, Dof::Wide, hold, 0.8, 0.0, Ease::Soft);
    if !b.m.is(Mood::Quiet) { b.mists(s, hold + 0.1, 3, 0.05); }
    b.lets_go(s, hold + 0.2, first, 0.1);
    for e in 0..2 { s.lid(0, e, hold + 0.3, 0.3, Some(1.0)); s.lid(0, e, hold + 0.62, 0.02, None); }
    s.eyes(0, hold + 0.6, None);
    // (it is not turned back. From here on the game says how it stands: `Now::state`)
    s.end(hold + 1.0);
}

/// A key in the back. One hears how many turns there are in it. Then it breathes.
fn wind(s: &mut Score, b: &mut Glass) {
    b.air = true;
    let key = b.rig.bone("key");
    let cog = b.rig.bone("cog0");
    let place = Spot::On(key, Vec3::Z * 0.03);
    let to = s.dice.sign() * 1.2;
    s.sees(0, 0.0, Some(Spot::At(Vec3::new(to, 1.35, 0.4))));
    s.sound(0.04, "arm.mill.head.key", place, 0.5, 1.0);
    // until then there is not much in it
    s.mine(b.lung);
    s.set(b.lung, Dof::Long, -0.18);
    s.set(b.lung, Dof::Wide, -0.12);
    s.mine(key);
    let turns = s.dice.int(6, 10);
    // (all of it is once round for the large wheel)
    let less = 360.0 / (180.0 * turns as f32);
    let missed = if s.dice.chance(0.45) { s.dice.int(2, turns - 1) } else { -1 };
    let (mut t, mut deg) = (0.18, 0.0f32);
    for i in 0..turns {
        // half a turn, and one takes hold anew; the further, the harder it goes
        let long = b.secs(0.17 + 0.012 * i as f32);
        deg += 180.0;
        s.go(key, Dof::RZ, t, long, deg, Ease::Notch(4));
        s.go(cog, Dof::RZ, t, long, -deg * less, Ease::Notch(4));
        for n in 0..4 { s.sound(t + long * (n as f32 + 0.7) / 4.0, "arm.mill.head.ratchet", place, 0.38, 1.0 + 0.03 * i as f32); }
        s.go(b.dome, Dof::RY, t, long, 0.7, Ease::Out);
        s.go(b.dome, Dof::RY, t + long, 0.06, 0.0, Ease::Soft);
        t += long;
        if i == missed {
            // a tooth is missing there. It flies back, and is done once more
            deg -= 140.0;
            s.go(key, Dof::RZ, t + 0.02, 0.07, deg, Ease::Hit);
            s.sound(t + 0.05, "arm.mill.head.slip", place, 0.6, 0.8);
            s.cue(t + 0.05, What::Jolt(0.02));
            s.go(b.q.seat, Dof::RX, t + 0.03, 0.06, 3.0, Ease::Hit);
            s.go(b.q.seat, Dof::RX, t + 0.12, 0.3, 0.0, Ease::Soft);
            t += 0.16;
            s.go(key, Dof::RZ, t, 0.16, deg + 140.0, Ease::Notch(3));
            deg += 140.0;
            t += 0.16;
        }
        t += s.dice.range(0.05, 0.10);
    }
    s.sound(t, "arm.mill.head.pawl", place, 0.5, 0.9);
    // ---- the first breath: long, or as somebody comes up out of water
    let long = s.dice.chance(0.5);
    let inn = if long { b.secs(0.60) } else { 0.13 };
    s.deed(t + 0.05, Deed::Serve(0));
    for e in 0..2 { s.lid(0, e, t, 0.06, Some(if long { 1.05 } else { 1.2 })); s.lid(0, e, t + 0.9, 0.02, None); }
    if !long { s.go(b.q.seat, Dof::RX, t, 0.10, -5.0, Ease::Hit); s.go(b.q.seat, Dof::RX, t + 0.2, 0.4, 0.0, Ease::Soft); }
    let out = b.breathes(s, t, inn, b.secs(0.45), if long { 1.0 } else { 1.4 });
    if !b.m.is(Mood::Quiet) { b.mists(s, out - 0.35, 3, 0.25); }
    s.sees(0, t + 0.25, Some(b.user(J::Face)));
    b.speaks(s, t + 0.35, "wind");
    // ---- and one that had run down begins to turn after them again
    let end = if b.j.kind == 255 {
        let e = b.turns(s, out + 0.2, follows(b.j.at), 0.13).max(out + 1.0);
        // (the small wheel goes to and fro, further each time, until it goes as it always does)
        let w = b.rig.bone("balance");
        let (mut u, mut far) = (t, 24.0f32);
        while u < e { u = s.go(w, Dof::RZ, u, 0.45, far, Ease::Soft); far = -far.signum() * (far.abs() * 1.5).min(128.0); }
        u
    } else { out + 1.0 };
    s.end(end + 0.10);
}

/// Nobody. It has taken a breath and has nobody to give it to; the wires lift their hooks, and look for the corners of a mouth.
fn empty(s: &mut Score, b: &mut Glass) {
    b.hooks_begin(s, false);
    let t = b.turns(s, 0.03, b.lacks(b.j.at).clamp(-90.0, 90.0), 0.09);
    let first = s.dice.below(2);
    let high = s.dice.range(0.10, 0.16);
    let mut end = 0.0f32;
    for (n, i) in [first, 1 - first].into_iter().enumerate() {
        let q = side(i);
        let mut u = 0.10 + 0.14 * n as f32;
        let air = |x: f32, y: f32, z: f32| Spot::On(b.table, Vec3::new(q * x, NECK[1] - TABLE + y, z));
        u = s.rides(b.rig, b.mouth[i], u, b.k * 0.42, air(0.030, high, -0.215), Quat::from_rotation_z(q * 0.4), Ease::Stalk, [q * 0.03, 0.0, -0.05]);
        for _ in 0..2 { let to = air(s.dice.range(0.015, 0.060), high + s.dice.range(-0.04, 0.05), -0.215 + s.dice.range(-0.02, 0.07)); u = s.rides(b.rig, b.mouth[i], u, b.k * s.dice.clone().range(0.13, 0.22), to, Quat::from_rotation_z(q * s.dice.clone().range(-0.4, 0.6)), Ease::Stalk, [0.0; 3]); }
        s.sound(u, "arm.mill.head.hook", Spot::On(b.hook[i], Vec3::ZERO), 0.2, 1.7);
        if n == 0 { s.deed(u - 0.1, Deed::Serve(0)); }
        end = s.rides(b.rig, b.mouth[i], u + 0.08, b.k * 0.42, b.at_rest(i), Quat::IDENTITY, Ease::Soft, [q * 0.04, 0.02, -0.04]).max(end);
    }
    b.breathes(s, 0.12, 0.45, 0.55, 1.0);
    let t = b.turns(s, t.max(end - 0.4), 0.0, 0.10);
    s.end(t.max(end) + 0.15);
}

/// She has been taken out through it. The glass goes with her for as far as it goes; the wires hang from her mouth.
fn shatters(s: &mut Score, b: &Glass) {
    let way = Vec3::new(b.j.at.x, 0.0, b.j.at.z).normalize_or(Vec3::NEG_Z);
    let t = 0.10;
    let yaw = -b.stands(b.j.at).to_radians();
    // (what has fallen lies there for as long as somebody stands before it with her in their hands; then it has been seen to)
    s.end(t + 16.0);
    // ---- the ribs: those that stand in the way first
    let mut d = s.dice.fork("glass");
    for w in 0..2 {
        s.go(b.wings[w], Dof::RY, t, 0.12, -side(w) * d.range(28.0, 52.0), Ease::Out);
        s.go(b.wings[w], Dof::RY, t + 0.12, 0.5, -side(w) * d.range(16.0, 26.0), Ease::Soft);
        s.go(b.wings[w], Dof::RY, s.long - 0.35, 0.34, 0.0, Ease::Soft);
        for (i, deg) in ROUND.into_iter().enumerate() {
            let rib = b.rig.bone(RIBS[w][i]);
            // (as the room has it, and as the table has it)
            let own = round(side(w) * deg, 1.0, 0.0);
            let out = Quat::from_rotation_y(-yaw) * own;
            let near = out.dot(way);
            if near < -0.45 && d.chance(0.6) { continue; }
            let u = t + 0.03 + 0.05 * (1.0 - near) + d.range(0.0, 0.03);
            let far = d.range(0.25, 0.70) * (1.2 + near * 0.5);
            let fly = Quat::from_rotation_y(yaw) * ((out + way * 0.6 + Vec3::new(d.range(-0.3, 0.3), 0.0, d.range(-0.3, 0.3))).normalize_or(way) * far);
            let long = d.range(0.42, 0.56);
            s.go(rib, Dof::X, u, long, fly.x, Ease::Line);
            s.go(rib, Dof::Z, u, long, fly.z, Ease::Line);
            let up = s.go(rib, Dof::Y, u, long * 0.28, d.range(0.03, 0.16), Ease::Out);
            let down = s.go(rib, Dof::Y, up, long * 0.72, -TABLE + 0.02, Ease::Drop);
            s.go(rib, Dof::RX, u, long, d.range(84.0, 91.0) * -own.z.signum(), Ease::Line);
            s.go(rib, Dof::RY, u, long, d.sign() * d.range(20.0, 170.0), Ease::Line);
            s.sound(u, "arm.mill.head.snap", Spot::On(rib, Vec3::Y * 0.3), 0.5, d.range(1.3, 1.8));
            s.sound(down, "arm.mill.head.pane", Spot::On(rib, Vec3::Y * 0.3), 0.5, d.range(1.2, 1.9));
            // it jumps once, and rolls over
            let hop = s.go(rib, Dof::Y, down, 0.07, -TABLE + 0.07, Ease::Out);
            s.go(rib, Dof::Y, hop, 0.07, -TABLE + 0.012, Ease::Drop);
            let back = s.long - 0.50;
            s.go(rib, Dof::Size, back, 0.06, -1.0, Ease::Line);
            for q in [Dof::X, Dof::Y, Dof::Z, Dof::RX, Dof::RY] { s.go(rib, q, back + 0.08, 0.01, 0.0, Ease::Line); }
            s.go(rib, Dof::Size, back + 0.10, 0.38, 0.0, Ease::Soft);
            s.fx(down, 0.10, Fx::Shards, Spot::On(rib, Vec3::Y * 0.2), [0.0, 1.0, 0.0], 0.35);
        }
    }
    s.fx(t + 0.03, 0.14, Fx::Shards, Spot::On(b.dome, Vec3::Y * 0.35 + Quat::from_rotation_y(yaw) * way * RIM), way.into(), 0.7);
    s.cue(t, What::Jolt(0.05));
    // ---- the wires: they are still in the corners of her mouth, and go along to their whole length; there they are torn out, and fall where they fall
    for i in 0..2 {
        let m = mouth(b.class, i) - Vec3::new(0.0, mouth_face(b.class).y, mouth_face(b.class).z);
        s.rides(b.rig, b.mouth[i], t, 0.02, Spot::Of(0, J::Face, m), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let long = d.range(0.20, 0.34);
        pulls(s, b.hook[i], t, long, side(i));
        s.rides(b.rig, b.mouth[i], t + long + 0.02, 0.34, b.at_rest(i), Quat::IDENTITY, Ease::Drop, [side(i) * 0.10, 0.16, 0.0]);
        s.cue(t + long, What::Hurt(0.10));
    }
    s.smile(0, t, 0.06, Some(1.0));
    s.smile(0, t + 0.30, 0.10, Some(-0.4));
}
/// Between her eyes, from the end of the neck.
fn mouth_face(class: u8) -> Vec3 {
    match class { 0 => Vec3::new(0.0, 0.219, -0.204), 1 => Vec3::new(0.0, 0.249, -0.212), 3 => Vec3::new(0.0, 0.242, -0.262), 4 => Vec3::new(0.0, 0.497, -0.188), _ => Vec3::new(0.0, 0.240, -0.220) }
}
/// A wire pulls the corner of a mouth out as far as that will go, and lets it go with a jerk.
fn pulls(s: &mut Score, hook: Id, t: f32, long: f32, q: f32) {
    s.go(hook, Dof::X, t, long, q * 0.022, Ease::Out);
    s.go(hook, Dof::Y, t, long, -0.010, Ease::Out);
    s.go(hook, Dof::X, t + long, 0.06, 0.0, Ease::Hit);
    s.go(hook, Dof::Y, t + long, 0.06, -0.006, Ease::Hit);
    s.sound(t + long, "arm.mill.head.twang", Spot::On(hook, Vec3::ZERO), 0.5, 1.5);
    s.go(hook, Dof::Y, t + long + 0.2, 0.2, 0.0, Ease::Soft);
}

/// What comes to whoever is in it, where what is said is not a matter of what is so.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "look", temper: Temper::Any, text: "Good day. I am very well, thank you." },
    Line { who: Voice::Head, about: "look", temper: Temper::Any, text: "There you are. I had you in the corner of my eye." },
    Line { who: Voice::Head, about: "look", temper: Temper::Fond, text: "You look tired. Do sit down. Everybody else does." },
    Line { who: Voice::Head, about: "look", temper: Temper::Talks, text: "It isn't I who is smiling. It's only that you are looking." },
    Line { who: Voice::Head, about: "look", temper: Temper::Pleads, text: "Please go on looking. When you stop, they let go." },
    Line { who: Voice::Head, about: "look", temper: Temper::Fights, text: "Look as long as you like. It doesn't wear off." },
    Line { who: Voice::Head, about: "look", temper: Temper::Numb, text: "Yes." },
    Line { who: Voice::Head, about: "still", temper: Temper::Any, text: "It has stopped. I have not." },
    Line { who: Voice::Head, about: "still", temper: Temper::Any, text: "There is a key, at the back." },
    Line { who: Voice::Head, about: "still", temper: Temper::Fond, text: "It is rather restful, with nobody pulling." },
    Line { who: Voice::Head, about: "still", temper: Temper::Talks, text: "This is my own face. I had forgotten what it does when it is let alone." },
    Line { who: Voice::Head, about: "still", temper: Temper::Pleads, text: "Would you wind it? No. Would you leave it?" },
    Line { who: Voice::Head, about: "still", temper: Temper::Fights, text: "Don't you touch that key." },
    Line { who: Voice::Head, about: "still", temper: Temper::Numb, text: "It is quiet." },
    Line { who: Voice::Head, about: "close", temper: Temper::Any, text: "It is you. I can see your breath on it, from this side." },
    Line { who: Voice::Head, about: "close", temper: Temper::Any, text: "Would you leave it up a little longer?" },
    Line { who: Voice::Head, about: "close", temper: Temper::Fond, text: "How nice it smells out there. Is that rain?" },
    Line { who: Voice::Head, about: "close", temper: Temper::Talks, text: "One hears oneself look, in here. Did you know that?" },
    Line { who: Voice::Head, about: "close", temper: Temper::Pleads, text: "Don't let it down yet. Say something. It needn't be to me." },
    Line { who: Voice::Head, about: "close", temper: Temper::Fights, text: "Nearer. Put your ear nearer. I have all my teeth." },
    Line { who: Voice::Head, about: "close", temper: Temper::Numb, text: "What is it?" },
    Line { who: Voice::Head, about: "tap", temper: Temper::Any, text: "Oh!" },
    Line { who: Voice::Head, about: "tap", temper: Temper::Any, text: "Don't. Please. It goes all round inside." },
    Line { who: Voice::Head, about: "tap", temper: Temper::Fond, text: "I was not asleep, my dear. I am never asleep." },
    Line { who: Voice::Head, about: "tap", temper: Temper::Talks, text: "That was G. The other side is nearly A." },
    Line { who: Voice::Head, about: "tap", temper: Temper::Pleads, text: "Not again. Not again, please. I was somewhere." },
    Line { who: Voice::Head, about: "tap", temper: Temper::Fights, text: "Do that once more. Go on. Once more." },
    Line { who: Voice::Head, about: "tap", temper: Temper::Numb, text: "Yes?" },
    Line { who: Voice::Head, about: "dust", temper: Temper::Any, text: "Thank you. One sees more than one thinks." },
    Line { who: Voice::Head, about: "dust", temper: Temper::Any, text: "Mind the left one. That's the one that slips." },
    Line { who: Voice::Head, about: "dust", temper: Temper::Fond, text: "You have warm hands. It comes through the cloth." },
    Line { who: Voice::Head, about: "dust", temper: Temper::Talks, text: "That was Thursday's dust. I had got quite used to it." },
    Line { who: Voice::Head, about: "dust", temper: Temper::Pleads, text: "Not too tight, this time. If you would." },
    Line { who: Voice::Head, about: "dust", temper: Temper::Fights, text: "That's my face. You needn't rub as if it were a spoon." },
    Line { who: Voice::Head, about: "dust", temper: Temper::Numb, text: "Done?" },
    Line { who: Voice::Head, about: "guest", temper: Temper::Any, text: "Good evening. I am told that I was very fond of..." },
    Line { who: Voice::Head, about: "guest", temper: Temper::Any, text: "How do you do? I would get up, only..." },
    Line { who: Voice::Head, about: "guest", temper: Temper::Fond, text: "What a pretty coat. I had one like it when I..." },
    Line { who: Voice::Head, about: "guest", temper: Temper::Talks, text: "Yes. It is real hair. It is..." },
    Line { who: Voice::Head, about: "guest", temper: Temper::Pleads, text: "Are you a doctor? Is one of you a..." },
    Line { who: Voice::Head, about: "guest", temper: Temper::Fights, text: "Ask them what became of the..." },
    Line { who: Voice::Head, about: "guest", temper: Temper::Numb, text: "Good evening." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Any, text: "I saw that." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Any, text: "That way. They went that way." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Fond, text: "I am so sorry. I saw all of it." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Talks, text: "I counted the steps. Nineteen, and then the door." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Pleads, text: "Please don't let them come back and find me looking." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Fights, text: "I have seen your back. I'll know it anywhere." },
    Line { who: Voice::Head, about: "witness", temper: Temper::Numb, text: "The door." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Any, text: "There. That's better. That's air." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Any, text: "I was here. I was only not breathing." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Fond, text: "You remembered. They don't always." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Talks, text: "Fourteen. There used to be fifteen, before the tooth went." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Pleads, text: "Not so long, next time. Not so long, please." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Fights, text: "You let it run down. You did that on purpose." },
    Line { who: Voice::Head, about: "wind", temper: Temper::Numb, text: "It goes." },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// However it stands when somebody asks something of it, it turns from there and in its own time, and back to there; and after it has seen something it stands where the game will say
    /// that it does.
    #[test]
    fn the_table_never_jumps() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        let table = rig.bone("table");
        let round = |d: f32| (d + 180.0).rem_euclid(360.0) - 180.0;
        for (state, at) in [(0.0, Vec3::new(1.2, 1.5, -0.6)), (0.0, Vec3::new(-0.9, 1.5, 0.5)), (124.0, Vec3::new(0.3, 1.5, -1.4)), (-66.0, Vec3::new(-1.1, 1.5, -0.2)), (RUN_DOWN, Vec3::new(0.9, 1.5, 0.2))] {
            for (o, c) in MAKE.options.iter().enumerate() {
                for seed in 0..8u64 {
                    let mind = Mind { there: c.id != "empty", on: true, class: (seed % 5) as u8, ..Default::default() };
                    let j = Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: true, at, mind, kind: stood(state), ..Default::default() };
                    let s = score(&rig, &spec, &j);
                    let v = |t: f32| s.now(table, Dof::RY, t);
                    assert!(v(0.0).abs() < 0.5, "{}: it begins {} degrees off", c.id, v(0.0));
                    // (what it does by itself: for as long as this goes on it does that as well)
                    let own = if state == RUN_DOWN { 0.0 } else if state != 0.0 { state } else { follows(at) };
                    let then = match c.id { "witness" if state != RUN_DOWN => bearing(at), "wind" => if state == 0.0 || state == RUN_DOWN { follows(at) } else { state }, _ => own };
                    assert!(round(own + v(s.long) - then).abs() < 2.0, "{}, {seed}: it is left at {:.0}, and stands at {then:.0}", c.id, own + v(s.long));
                    let mut was = 0.0;
                    for i in 0..(s.long * 60.0) as usize {
                        let now = v(i as f32 / 60.0);
                        assert!(round(now - was).abs() < 24.0, "{}, {seed}: it jumps by {:.0} at {:.2}", c.id, round(now - was), i as f32 / 60.0);
                        was = now;
                    }
                }
            }
        }
    }
}
