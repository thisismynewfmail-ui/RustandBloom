//! The lamps that a house of the works hangs up for itself: what each of them looks like, what it gives, and how it burns. Where they hang and what for is a matter of the house; what they throw upon
//! things, and what one sees of that in the smoke, is one of whoever draws it (`bloom_godot/src/mill_lamps.rs`).
//!
//! There are few of them, and each is there for a reason: over whoever something is done to, so that one sees their face; before a door; and high up in the foundry, where the ladle goes by. A lamp is two
//! parts: what is screwed on (or stands), and what hangs from that ([`HEAD`]) and can tremble, swing, look about or come down. Its light comes out of the second, from [`Fixture::bulb`], along its own -y.

use crate::dice::{at, stir};
use crate::kit::Bench;
use crate::rig::Rig;
use crate::stuff as S;
use glam::Vec3;
use std::f32::consts::TAU;

/// The part of a lamp that hangs from the other.
pub const HEAD: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Fixture {
    /// a dish of enamel on a bent pipe, over somebody's work
    Shade,
    /// six small mirrors on a ring that hangs from a spine: where something is taken off somebody it is as light as day, and nowhere else
    Eyes,
    /// a bell as wide as a man's arms on two metres of chain: high up in the foundry
    Hood,
    /// behind bars, on a wall, beside a door
    Cage,
    /// the black house has never been given current for such things: water drips on carbide, and what comes off burns white
    Carbide,
    /// embers in a basket on three legs, where there is no ceiling to speak of: it stands, and shines all round
    Basket,
}
/// What a lamp gives when it burns as it should.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gives {
    pub hue: [f32; 3],
    /// how strong it is, against the others
    pub power: f32,
    /// how far one sees by it, metres
    pub reach: f32,
    /// half its cone, degrees: past that it is dark. (180: it shines all round)
    pub wide: f32,
}

impl Fixture {
    pub const ALL: [Fixture; 6] = [Fixture::Shade, Fixture::Eyes, Fixture::Hood, Fixture::Cage, Fixture::Carbide, Fixture::Basket];

    pub fn gives(self, house: u8) -> Gives {
        let black = house == 1;
        match self {
            Fixture::Shade => Gives { hue: [1.0, 0.60, 0.24], power: 1.0, reach: 9.5, wide: 41.0 },
            // (green, as things look that have been under glass for long; in the black house only white)
            Fixture::Eyes => if black { Gives { hue: [0.84, 0.93, 1.0], power: 1.7, reach: 8.5, wide: 30.0 } } else { Gives { hue: [0.62, 1.0, 0.66], power: 1.9, reach: 8.5, wide: 32.0 } },
            Fixture::Hood => if black { Gives { hue: [0.90, 0.95, 1.0], power: 2.6, reach: 19.0, wide: 27.0 } } else { Gives { hue: [1.0, 0.58, 0.20], power: 3.2, reach: 19.0, wide: 34.0 } },
            Fixture::Cage => if black { Gives { hue: [1.0, 0.10, 0.045], power: 0.42, reach: 5.0, wide: 78.0 } } else { Gives { hue: [1.0, 0.50, 0.15], power: 0.40, reach: 5.0, wide: 78.0 } },
            Fixture::Carbide => Gives { hue: [0.88, 0.95, 1.0], power: 1.15, reach: 10.0, wide: 33.0 },
            Fixture::Basket => Gives { hue: if black { [1.0, 0.17, 0.05] } else { [1.0, 0.36, 0.08] }, power: 0.9, reach: 6.5, wide: 180.0 },
        }
    }
    /// Does it stand on a floor, and not hang?
    pub fn stands(self) -> bool {
        self == Fixture::Basket
    }
    /// Where its light comes from, on its [`HEAD`].
    pub fn bulb(self) -> Vec3 {
        Vec3::Y * match self { Fixture::Shade => -0.17, Fixture::Eyes => -0.12, Fixture::Hood => -2.42, Fixture::Cage => -0.10, Fixture::Carbide => -0.12, Fixture::Basket => 0.62 }
    }
    /// How far down it comes from where it is screwed on, metres: nobody hangs a rail through that. (How high it stands, of one that does.)
    pub fn long(self) -> f32 {
        match self { Fixture::Shade => 0.55, Fixture::Eyes => 0.75, Fixture::Hood => 2.65, Fixture::Cage => 0.30, Fixture::Carbide => 0.50, Fixture::Basket => 1.65 }
    }
    /// And how far out it goes from there.
    pub fn broad(self) -> f32 {
        match self { Fixture::Hood => 0.48, Fixture::Eyes => 0.44, Fixture::Cage => 0.14, Fixture::Carbide => 0.22, _ => 0.35 }
    }
    /// It, by itself: made with whatever it hangs from over it, and whoever it is there for behind it (+z), down there. A cage stands out from its wall the same way: its wall is above it.
    pub fn rig(self, house: u8) -> Rig {
        let black = house == 1;
        let mut k = Bench::new(0x11A7 + self as u64 * 31 + house as u64 * 7);
        let iron = if black { S::BLACK_IRON } else { S::RUSTED };
        match self {
            Fixture::Shade => {
                k.flange([0.0, -0.035, 0.0], [0.0, 1.0, 0.0], 0.075, 4, iron);
                k.pipe(&[[0.0, 0.0, 0.0], [0.0, -0.20, 0.0], [0.0, -0.27, 0.03]], 0.021, 6, S::BLACK_IRON);
                k.part_r("head", [0.0, -0.27, 0.03], [-24.0, 0.0, 0.0], |k| {
                    k.tube([0.0, 0.015, 0.0], [0.0, -0.07, 0.0], 0.050, 8, S::BRASS);
                    // (it opens downwards: a bowl, turned over)
                    k.turned([0.0; 3], [180.0, 0.0, 0.0], |k| { k.vessel([0.0, 0.03, 0.0], &[[0.060, 0.0], [0.085, 0.035], [0.215, 0.090], [0.325, 0.165], [0.345, 0.200]], 0.010, 14, if black { S::BLACK_IRON } else { S::ENAMEL_GREEN }, S::ENAMEL.soot(-0.2)); });
                    bulb(k, [0.0, -0.06, 0.0], 0.050, S::LAMP_AMBER);
                    // wire over it: hooks have swung against it
                    for i in 0..3 { let a = i as f32 / 3.0 * TAU; let (c, s) = (a.cos(), a.sin()); k.beam([c * 0.33, -0.225, s * 0.33], [-c * 0.10, -0.262, -s * 0.10], 0.008, 0.008, S::IRON); }
                });
            }
            Fixture::Eyes => {
                let bone = if black { S::BLACK_IRON } else { S::BONE };
                k.flange([0.0, -0.04, 0.0], [0.0, 1.0, 0.0], 0.10, 6, iron);
                k.spine(&[[0.0, 0.0, 0.0], [0.0, -0.16, -0.05], [0.0, -0.32, -0.04], [0.0, -0.42, 0.02]], [0.0, 0.0, -1.0], 0.066, 0.050, bone);
                k.part_r("head", [0.0, -0.42, 0.02], [-28.0, 0.0, 0.0], |k| {
                    k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.035, 0.0], [0.085, 0.03], [0.095, 0.075], [0.055, 0.115]], 8, bone);
                    for i in 0..6 {
                        let a = (i as f32 + 0.5) / 6.0 * TAU;
                        let (c, s) = (a.cos(), a.sin());
                        // a rib out to it, a cable along that, and the mirror at the end, turned a little inward
                        k.gut(&[(Vec3::new(c * 0.06, -0.02, s * 0.06), 0.020), (Vec3::new(c * 0.20, 0.035, s * 0.20), 0.016), (Vec3::new(c * 0.33, 0.0, s * 0.33), 0.014)], 5, bone);
                        k.pipe(&[[c * 0.05, 0.02, s * 0.05], [c * 0.21 - s * 0.02, 0.060, s * 0.21 + c * 0.02], [c * 0.33, 0.01, s * 0.33]], 0.006, 4, S::RUBBER);
                        k.turned([c * 0.33, 0.0, s * 0.33], [180.0 - 13.0 * s, 0.0, 13.0 * c], |k| { k.vessel([c * 0.33, 0.0, s * 0.33], &[[0.030, 0.0], [0.060, 0.030], [0.098, 0.082]], 0.008, 8, iron, S::STEEL); });
                        k.lathe([c * 0.33, -0.012, s * 0.33], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.034, 0.018], [0.030, 0.040], [0.010, 0.054]], 6, S::LAMP_COLD);
                    }
                    // the ring that holds them
                    let ring: Vec<(Vec3, f32)> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; (Vec3::new(a.cos() * 0.335, 0.020, a.sin() * 0.335), 0.011) }).collect();
                    k.gut(&ring, 5, S::IRON);
                });
            }
            Fixture::Hood => {
                k.flange([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], 0.14, 6, iron);
                k.hook([0.0, -0.06, 0.0], 0.10, S::IRON);
                k.part("head", [0.0, -0.10, 0.0], |k| {
                    // the chain, link by link, one this way and one that; and the cable beside it
                    for i in 0..18 { let y = -0.05 - i as f32 * 0.095; if i % 2 == 0 { k.cube([0.0, y, 0.0], [0.052, 0.12, 0.016], S::RUSTED); } else { k.cube([0.0, y, 0.0], [0.016, 0.12, 0.052], S::RUSTED); } }
                    k.pipe(&[[0.03, 0.0, 0.02], [0.075, -0.6, 0.03], [0.05, -1.2, -0.03], [0.02, -1.80, 0.0]], 0.011, 5, S::RUBBER);
                    k.lathe([0.0, -1.76, 0.0], [0.0, -1.0, 0.0], &[[0.04, 0.0], [0.11, 0.03], [0.12, 0.16], [0.08, 0.19]], 10, S::BLACK_IRON);
                    k.turned([0.0, -1.95, 0.0], [180.0, 0.0, 0.0], |k| { k.vessel([0.0, -1.95, 0.0], &[[0.085, 0.0], [0.15, 0.10], [0.29, 0.26], [0.42, 0.46], [0.47, 0.56]], 0.014, 16, if black { S::BLACK_IRON } else { S::PLATE_RUST }, if black { S::STEEL } else { S::BRASS }); });
                    bulb(k, [0.0, -2.08, 0.0], 0.105, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
                    // ribs across its mouth, that whatever falls from up there does not fall into it
                    for i in 0..5 { let x = -0.36 + i as f32 * 0.18; let w = (0.47f32.powi(2) - x * x).sqrt(); k.beam([x, -2.52, -w], [x, -2.52, w], 0.016, 0.016, S::IRON); }
                });
            }
            Fixture::Cage => {
                k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.13, 0.0], [0.13, 0.03], [0.09, 0.05], [0.085, 0.075]], 10, iron);
                k.part("head", [0.0, -0.06, 0.0], |k| {
                    k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.060, 0.0], [0.072, 0.05], [0.066, 0.12], [0.036, 0.165]], 8, if black { S::LAMP_RED } else { S::LAMP_AMBER });
                    // fingers, that have closed round it
                    for i in 0..6 { let a = i as f32 / 6.0 * TAU; let (c, s) = (a.cos(), a.sin()); k.gut(&[(Vec3::new(c * 0.085, 0.01, s * 0.085), 0.013), (Vec3::new(c * 0.108, -0.075, s * 0.108), 0.012), (Vec3::new(c * 0.085, -0.150, s * 0.085), 0.011), (Vec3::new(c * 0.022, -0.198, s * 0.022), 0.008)], 5, if black { S::BLACK_IRON } else { S::BONE }); }
                });
            }
            Fixture::Carbide => {
                k.flange([0.0, -0.035, 0.0], [0.0, 1.0, 0.0], 0.065, 4, S::BLACK_IRON);
                k.pipe(&[[0.0, 0.0, 0.0], [0.0, -0.14, 0.0], [0.0, -0.20, 0.02]], 0.016, 6, S::BLACK_IRON);
                k.part_r("head", [0.0, -0.20, 0.02], [-26.0, 0.0, 0.0], |k| {
                    // the water over, the stone under it, the tap between; and it has run down the outside for years
                    k.tube([0.0, 0.10, -0.115], [0.0, -0.03, -0.115], 0.062, 9, S::COPPER);
                    k.tube([0.0, -0.03, -0.115], [0.0, -0.15, -0.115], 0.070, 9, S::BLACK_IRON);
                    k.tube([0.075, 0.0, -0.115], [0.115, 0.0, -0.115], 0.012, 5, S::BRASS);
                    k.pipe(&[[0.0, -0.09, -0.06], [0.0, -0.075, -0.02], [0.0, -0.10, 0.0]], 0.009, 5, S::BRASS);
                    k.turned([0.0; 3], [180.0, 0.0, 0.0], |k| { k.vessel([0.0, 0.03, 0.0], &[[0.030, 0.0], [0.075, 0.020], [0.150, 0.062], [0.185, 0.105]], 0.007, 14, S::BLACK_IRON, S::STEEL); });
                    // two jets that lean against one another
                    for s in [-1.0, 1.0] { k.cone([s * 0.018, -0.100, 0.0], [s * 0.004, -0.165, 0.0], 0.011, 0.003, 6, S::ARC); }
                });
            }
            Fixture::Basket => {
                // a pole, three legs that have been bent by what it carries, and a pan for the ash. (The pole is there in the house's own blocks as well: nobody walks through it)
                k.tube([0.0, 0.0, 0.0], [0.0, 0.96, 0.0], 0.030, 6, S::BLACK_IRON);
                for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.4; let (c, s) = (a.cos(), a.sin()); k.gut(&[(Vec3::new(c * 0.36, 0.012, s * 0.36), 0.030), (Vec3::new(c * 0.17, 0.34, s * 0.17), 0.024), (Vec3::new(c * 0.14, 0.70, s * 0.14), 0.021), (Vec3::new(c * 0.24, 1.04, s * 0.24), 0.022)], 5, if black { S::BLACK_IRON } else { S::BONE }); }
                k.lathe([0.0, 0.84, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.22, 0.03], [0.24, 0.07]], 10, S::SOOTED);
                k.part("head", [0.0, 0.94, 0.0], |k| {
                    // bands of iron, that have burnt through here and there
                    for i in 0..9 { let a = i as f32 / 9.0 * TAU; let (c, s) = (a.cos(), a.sin()); k.gut(&[(Vec3::new(c * 0.14, 0.0, s * 0.14), 0.015), (Vec3::new(c * 0.25, 0.10, s * 0.25), 0.014), (Vec3::new(c * 0.29, 0.30, s * 0.29), 0.013), (Vec3::new(c * 0.32, if i % 4 == 1 { 0.46 } else { 0.55 }, s * 0.32), 0.010)], 4, S::RUSTED); }
                    for (r, y) in [(0.245f32, 0.10f32), (0.295, 0.34)] { let ring: Vec<(Vec3, f32)> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; (Vec3::new(a.cos() * r, y, a.sin() * r), 0.012) }).collect(); k.gut(&ring, 4, S::RUSTED); }
                    // what burns in it: the lower the hotter
                    for i in 0..15 {
                        let (a, r, y) = (k.dice.f() * TAU, k.dice.f().sqrt() * 0.18, 0.06 + i as f32 * 0.021);
                        let s = 0.085 + 0.05 * k.dice.f();
                        let turn = [k.dice.f() * 90.0, k.dice.f() * 90.0, k.dice.f() * 90.0];
                        k.cube_r([a.cos() * r, y, a.sin() * r], [s, s * 0.8, s], turn, if i % 5 == 4 { S::FIREBRICK } else { S::EMBER });
                    }
                });
            }
        }
        Rig::of(k)
    }
}

/// How the pots hang on their chain: so far apart are its two runs, one up and one down; so far before it they hang; so long is a pair of its links.
pub const RUNS: f32 = 1.7;
pub const BEFORE: f32 = 0.66;
pub const LINKS: f32 = 0.56;
/// A pot on the chain in the shaft: slag from the furnaces goes up in it alight, past every gallery, and it comes down again empty and black. Its own room begins where it hangs on the chain, that is behind
/// it (-z). What burns in it and what flies out of it is there where it says so (`air.*`), and so is its light.
pub fn pot(house: u8) -> Rig {
    let mut k = Bench::new(0x907 + house as u64);
    let band = if house == 1 { S::BLACK_IRON } else { S::PLATE_RUST };
    // ---- an arm from the chain, a hook, and the bail
    k.beam([0.0, 0.0, -BEFORE], [0.0, 0.0, 0.03], 0.07, 0.10, S::RUSTED);
    k.beam([0.0, -0.32, -BEFORE], [0.0, -0.03, -0.12], 0.045, 0.05, S::RUSTED);
    k.hook([0.0, -0.02, 0.0], 0.13, S::IRON);
    for s in [-1.0f32, 1.0] {
        k.gut(&[(Vec3::new(0.0, -0.24, 0.0), 0.040), (Vec3::new(s * 0.26, -0.34, 0.0), 0.036), (Vec3::new(s * 0.52, -0.62, 0.0), 0.036), (Vec3::new(s * 0.56, -1.00, 0.0), 0.042)], 6, if house == 1 { S::BLACK_IRON } else { S::BONE });
        k.tube([s * 0.44, -1.02, 0.0], [s * 0.62, -1.02, 0.0], 0.075, 8, S::IRON);
    }
    // ---- the pot: plate, riveted, burnt black, with what has run over its lip and set there
    k.vessel([0.0, -1.78, 0.0], &[[0.30, 0.0], [0.41, 0.06], [0.45, 0.50], [0.47, 0.86], [0.51, 0.93]], 0.055, 14, S::SOOTED, S::FIREBRICK);
    for (y, r) in [(-1.62f32, 0.44f32), (-1.26, 0.462), (-0.93, 0.49)] { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[r, 0.0], [r + 0.022, 0.012], [r + 0.022, 0.066], [r, 0.078]], 14, band); }
    for i in 0..9 { let a = (i as f32 + 0.3 * k.dice.f()) / 9.0 * TAU; let (c, s) = (a.cos(), a.sin()); let l = 0.10 + 0.24 * k.dice.f(); k.cone([c * 0.50, -0.87, s * 0.50], [c * 0.505, -0.87 - l, s * 0.505], 0.040, 0.010, 5, S::SOOTED); if i % 4 == 0 { k.tube([c * 0.505, -0.862 - l, s * 0.505], [c * 0.505, -0.892 - l, s * 0.505], 0.013, 5, S::EMBER); } }
    // (its bottom has been red too often: it glows through)
    k.lathe([0.0, -1.79, 0.0], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.24, 0.006], [0.27, 0.02]], 9, S::EMBER);
    k.lathe([0.0, -1.00, 0.0], [0.0, 1.0, 0.0], &[[0.42, 0.0], [0.40, 0.03], [0.10, 0.05]], 14, S::MOLTEN);
    k.lamp([0.0, -0.66, 0.0], if house == 1 { [1.0, 0.20, 0.05] } else { [1.0, 0.40, 0.09] }, 9.0);
    k.socket("air.fire", [0.0, -0.96, 0.0], [0.0, 1.0, 0.0]);
    k.socket("air.embers", [0.0, -0.90, 0.0], [0.0, 1.0, 0.0]);
    k.socket("air.smoke", [0.0, -0.60, 0.0], [0.0, 1.0, 0.0]);
    Rig::of(k)
}
/// The chain itself, `long` metres from one wheel to the other: its parts are the bearer under the roof, the two runs (`up`, at -x, and `down`), the wheel over which it goes and the one that hangs in its loop
/// below with a weight on it. A run looks as it did when it has gone on by [`LINKS`].
pub fn chain(house: u8, long: f32) -> Rig {
    let mut k = Bench::new(0xC4A1 + house as u64);
    let half = RUNS * 0.5;
    k.ibeam([-1.9, 1.22, 0.0], [1.9, 1.22, 0.0], 0.20, 0.30, S::RUSTED);
    // (from somewhere up in the smoke)
    for s in [-1.0f32, 1.0] { k.beam([s * 1.62, 1.30, 0.0], [s * 1.62, 5.6, 0.0], 0.035, 0.035, S::BLACK_IRON); }
    for s in [-1.0f32, 1.0] { k.beam([s * 0.34, 1.10, 0.16 * s], [0.0, 0.0, 0.16 * s], 0.09, 0.05, S::IRON); }
    let links = (long / (LINKS * 0.5)).ceil() as i32 + 2;
    for (name, x) in [("up", -half), ("down", half)] {
        k.part(name, [x, 0.0, 0.0], |k| for i in 0..links { let y = LINKS * 0.5 - i as f32 * LINKS * 0.5; if i % 2 == 0 { k.cube([0.0, y, 0.0], [0.115, 0.34, 0.030], S::RUSTED); } else { k.cube([0.0, y, 0.0], [0.030, 0.34, 0.115], S::BLACK_IRON); } });
    }
    for (name, y) in [("over", 0.0f32), ("under", -long)] {
        k.part(name, [0.0, y, 0.0], |k| { k.gear([0.0; 3], [0.0, 0.0, 1.0], half - 0.03, 18, 0.06, 0.11, S::IRON); for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.beam([a.cos() * 0.12, a.sin() * 0.12, 0.0], [a.cos() * 0.74, a.sin() * 0.74, 0.0], 0.08, 0.13, S::RUSTED); } });
    }
    // what keeps it taut: cast iron, on two rods from the lower axle
    for s in [-1.0f32, 1.0] { k.beam([0.0, -long, 0.13 * s], [0.0, -long - 1.35, 0.13 * s], 0.06, 0.03, S::IRON); }
    k.stand([0.0, -long - 2.05, 0.0], [0.95, 0.70, 0.50], S::BLACK_IRON);
    Rig::of(k)
}

fn bulb(k: &mut Bench, at: [f32; 3], r: f32, m: crate::paint::Stuff) {
    k.lathe(at, [0.0, -1.0, 0.0], &[[r * 0.45, 0.0], [r * 0.62, r * 0.5], [r, r * 1.3], [r * 0.92, r * 2.1], [r * 0.45, r * 2.7]], 9, m);
}

/// How one of them burns just now, against how it should: nought, it is out. `seed`: which one it is. None is as steady as the next; now and then there is one that is about to give up, and buzzes, and
/// goes out for the blink of an eye. `calm`: for whoever cannot do with things that flicker.
pub fn burns(f: Fixture, seed: u32, clock: f32, calm: bool) -> f32 {
    let s = seed as u64;
    if calm { return 1.0; }
    match f {
        // a flame in a draught: it never stands quite still, and ducks when the water drips
        Fixture::Carbide => { let duck = { let t = clock * 0.31 + at(seed as i32, 1, 5) * 7.0; let u = t.fract(); if u < 0.04 { 1.0 - 0.35 * (u / 0.04 * std::f32::consts::PI).sin() } else { 1.0 } }; (0.97 + 0.05 * stir(clock * 7.0, s) + 0.03 * stir(clock * 17.0, s ^ 3)) * duck }
        Fixture::Hood => 0.98 + 0.03 * stir(clock * 0.8, s),
        // (a fire in a draught)
        Fixture::Basket => 0.86 + 0.10 * stir(clock * 2.1, s) + 0.09 * stir(clock * 5.3, s ^ 11) + 0.04 * stir(clock * 13.0, s ^ 23),
        _ => {
            let slow = 0.985 + 0.02 * stir(clock * 1.3, s);
            // (one in five is a bad one)
            if at(seed as i32, 7, 9) > 0.2 { return slow; }
            let t = clock * 0.23 + at(seed as i32, 2, 9) * 11.0;
            let (n, u) = (t.floor() as i32, t.fract());
            if at(n, seed as i32, 21) > 0.45 || u > 0.22 { return slow; }
            let k = stir(clock * 31.0, s ^ 77);
            slow * if k > 0.25 { 1.0 } else if k > -0.35 { 0.45 } else { 0.06 }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each of them hangs down from where it is screwed on, no lower than it says, and its light comes out of the middle of its mouth and not out of its back.
    #[test]
    fn a_lamp_hangs_from_the_ceiling_and_shines_downwards() {
        for house in [0, 1] { for f in Fixture::ALL {
            let r = f.rig(house);
            assert_eq!(r.bones.len(), 2, "{f:?} is what is screwed on and what hangs from that");
            let (lo, hi) = r.bounds();
            if f.stands() { assert!(lo.y > -0.05 && hi.y < f.long() && f.bulb().y > 0.0, "{f:?} stands"); continue; }
            assert!(hi.y < 0.12, "{f:?} goes {:.2} m into the ceiling", hi.y);
            assert!(lo.y > -f.long() - 0.12, "{f:?} comes down {:.2} m and says {:.2}", -lo.y, f.long());
            let head = r.solve(&r.still(), &[]).bones[HEAD];
            let at = head.transform_point3(f.bulb());
            assert!(at.y < 0.0 && at.y > lo.y - 0.05 && head.transform_vector3(Vec3::NEG_Y).y < -0.8, "{f:?} shines from {at} and not downwards");
            assert!(r.triangles() < 3000, "{f:?} has {} triangles", r.triangles());
        } }
    }
    /// One that is well burns steadily; there are some that are not; and whoever cannot bear it sees none of that.
    #[test]
    fn some_of_them_flicker_and_most_do_not() {
        let worst = |seed: u32, f: Fixture| (0..4000).map(|i| burns(f, seed, i as f32 / 30.0, false)).fold(f32::MAX, f32::min);
        let bad = (0..60).filter(|s| worst(*s, Fixture::Shade) < 0.5).count();
        assert!((4..26).contains(&bad), "{bad} of sixty are bad");
        assert!((0..60).all(|s| worst(s, Fixture::Hood) > 0.9 && worst(s, Fixture::Carbide) > 0.5));
        assert!((0..500).all(|i| burns(Fixture::Shade, 3, i as f32 / 30.0, true) == 1.0));
    }
}
