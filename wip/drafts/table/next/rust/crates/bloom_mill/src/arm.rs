//! Arms, tools, hoses, chains and rams: what reaches, holds, feeds and pushes. One says how large, in which manner, and what is at the end
//! of it; how it gets there it finds out by itself (`rig.rs`).

use crate::kit::{v, Bench, Id, P3};
use crate::paint::Stuff;
use crate::rig::{Arm, Cord, Join};
use crate::stuff as S;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

/// How an arm is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Make {
    /// Black iron and warning yellow, drums for joints, a ram along the upper arm.
    Mill,
    /// Castings like the long bones of something, with tendons over them.
    Bone,
    /// Thin, plated, with spurs: it has too many joints to look at for long.
    Insect,
    /// Cream enamel, for work at the public's end of the house. Stained.
    Clinic,
    /// No elbow at all: a spine as long as it has to be.
    Spine,
}

#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub upper: f32,
    pub fore: f32,
    /// how thick it is at the shoulder
    pub heft: f32,
}

/// What is at the end of an arm. How long each is, from the wrist to the business end, is said by [`Tool::long`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    /// So many talons round a palm, for heads and whatever is round.
    Claw(u8, f32),
    /// Two jaws, for limbs.
    Tongs(f32),
    /// A disc. Its bone (`<arm>.turns`) is made to spin.
    Saw(f32),
    Drill(f32),
    /// A socket that takes bolts out: it spins too.
    Key(f32),
    /// A burner: fire comes out of its end.
    Torch(f32),
    /// A rod with an arc at its end.
    Rod(f32),
    /// A hollow needle with a hose.
    Needle(f32),
    /// A number, backwards, in relief.
    Stamp(f32),
    Hook(f32),
    /// A cup that sucks itself fast to shell.
    Cup(f32),
    /// Two blades and a lever.
    Shears(f32),
    /// A lens in a lid, that looks where it is pointed.
    Eye(f32),
    /// A flat hand with a brush of wires.
    Brush(f32),
    /// A nozzle, for steam, for water, for paint.
    Jet(f32),
    /// Nothing but a stump, for whoever makes his own.
    Bare(f32),
    /// A hand: a palm, four fingers in front of what it holds and a thumb behind, with two joints each (`<arm>.f0` .. `f4`, and `<arm>.f0a` ..). It is laid round a limb that lies
    /// across it ([`crate::phrases::across_palm`] says how it has to be turned for that).
    Hand(f32),
}
impl Tool {
    pub fn long(self) -> f32 {
        match self {
            Tool::Claw(_, s) => s * 1.15, Tool::Tongs(s) => s * 1.1, Tool::Saw(s) => s * 1.5, Tool::Drill(s) => s * 1.4, Tool::Key(s) => s, Tool::Torch(s) => s, Tool::Rod(s) => s,
            Tool::Needle(s) => s, Tool::Stamp(s) => s, Tool::Hook(s) => s, Tool::Cup(s) => s, Tool::Shears(s) => s * 1.2, Tool::Eye(s) => s, Tool::Brush(s) => s, Tool::Jet(s) => s, Tool::Bare(s) => s, Tool::Hand(s) => s,
        }
    }
}

impl Bench {
    /// An arm whose foot is here, standing on whatever is being made, turned by so many degrees (upside down on a ceiling: `[180, 0, 0]`).
    /// Its parts are called `name.foot`, `.upper`, `.fore`, `.wrist`, `.tool`, and `.turns` if its tool spins. Says which arm it is.
    pub fn arm(&mut self, name: &str, at: P3, deg: P3, size: Size, make: Make, tool: Tool) -> usize {
        let (l1, l2, h) = (size.upper, size.fore, size.heft);
        let (lift, lead) = if make == Make::Spine { (0.0, 0.0) } else { (h * 1.5, h * 0.25) };
        let foot = self.bone_r(&format!("{name}.foot"), at, deg);
        let part = |k: &mut Bench, on: Id, what: &str, at: [f32; 3]| k.on(on, |k| k.bone(&format!("{name}.{what}"), at));
        let upper = part(self, foot, "upper", [0.0, lift, -lead]);
        let fore = part(self, upper, "fore", [0.0, l1, 0.0]);
        let wrist = part(self, fore, "wrist", [0.0, l2, 0.0]);
        let hand = part(self, wrist, "tool", [0.0; 3]);
        let cast = match make { Make::Mill => S::BLACK_IRON, Make::Bone => S::BONE, Make::Insect => S::PLATE_DARK, Make::Clinic => S::ENAMEL, Make::Spine => S::BONE };
        let joint = match make { Make::Clinic => S::STEEL, Make::Bone => S::IRON, _ => S::BLACK_IRON };
        match make {
            Make::Spine => {
                self.on(foot, |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[h * 1.1, -0.02], [h * 1.1, h * 0.5], [h * 0.7, h * 0.9], [h * 0.5, h * 1.0]], 8, S::IRON); k.ring([0.0, h * 0.3, 0.0], 6, h * 1.12, |k, _| k.bolt([0.0; 3], [0.0, 0.0, -1.0], h * 0.14, S::STEEL)); });
                let n = ((l1 + l2) / (h * 0.62)).round().max(4.0) as usize;
                let one = self.vertebra(cast);
                let links = (0..n).map(|i| {
                    let b = self.free_bone(format!("{name}.{i}"));
                    let w = h * (1.15 - 0.55 * i as f32 / n as f32);
                    self.on(b, |k| {
                        k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, h * 0.66, w), Quat::from_rotation_y(std::f32::consts::PI), Vec3::ZERO));
                        k.tube([0.0, -h * 0.40, 0.0], [0.0, h * 0.40, 0.0], w * 0.24, 6, S::SINEW_DARK);
                    });
                    b
                }).collect();
                self.joins.push(Join::Cord(Cord { links, a: (foot, Vec3::Y * h * 0.8, Vec3::Y), b: (hand, Vec3::Y * h * 0.2, Vec3::Y), long: l1 + l2, stiff: 1.0, hang: 0.25, chain: false, live: 0.012 }));
            }
            _ => {
                let clinic = make == Make::Clinic;
                self.on(foot, |k| {
                    // a turntable, and two cheeks that hold the shoulder
                    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[h * 1.25, -0.03], [h * 1.25, h * 0.32], [h * 0.95, h * 0.55], [h * 0.95, h * 0.75]], 10, cast);
                    k.ring([0.0, h * 0.15, 0.0], 8, h * 1.23, |k, _| k.bolt([0.0; 3], [0.0, 0.0, -1.0], h * 0.12, S::STEEL));
                    for s in [-1.0, 1.0] {
                        k.taper([s * h * 0.66, h * 0.6, -lead * 0.5], [h * 0.26, h * 1.1], [s * h * 0.66, lift + h * 0.35, -lead], [h * 0.26, h * 0.7], cast);
                    }
                    if !clinic { k.hose_still(&[[h * 0.2, h * 0.5, h * 0.8], [h * 0.3, h * 1.1, h * 1.0], [0.0, lift * 0.9, h * 0.4]], h * 0.11, S::HOSE); }
                });
                self.on(upper, |k| k.long_bone(l1, h, make, cast, joint, 1.0));
                self.on(fore, |k| k.long_bone(l2, h * 0.76, make, cast, joint, 0.86));
                self.on(wrist, |k| {
                    k.lathe([0.0, h * 0.26, 0.0], [0.0, -1.0, 0.0], &[[h * 0.14, 0.0], [h * 0.30, h * 0.12], [h * 0.30, h * 0.40], [h * 0.16, h * 0.52]], 8, joint);
                    k.tube([-h * 0.36, 0.0, 0.0], [h * 0.36, 0.0, 0.0], h * 0.15, 6, S::STEEL);
                });
                if matches!(make, Make::Mill | Make::Clinic) {
                    // a ram along the upper arm, from the foot to the elbow
                    let r = h * 0.13;
                    self.ram_between(&format!("{name}.ram"), foot, [0.0, lift * 0.55, h * 0.72], upper, [0.0, l1 * 0.62, h * 0.46], r, l1 * 0.52);
                }
                // what feeds it hangs from joint to joint
                if !self.bare {
                self.hose(&format!("{name}.feed"), (upper, [h * 0.42, l1 * 0.30, h * 0.1], [0.6, 0.5, 0.6]), (fore, [h * 0.34, l2 * 0.42, h * 0.1], [0.7, -0.5, 0.6]), l1 * 0.70 + l2 * 0.42 + h * 0.6, h * 0.085, S::HOSE);
                self.hose(&format!("{name}.nerve"), (fore, [-h * 0.30, l2 * 0.55, h * 0.12], [-0.7, 0.5, 0.5]), (hand, [-h * 0.16, h * 0.06, h * 0.14], [-0.5, 0.6, 0.6]), l2 * 0.45 + h * 0.8, h * 0.055, S::SINEW);
                }
            }
        }
        let l3 = tool.long();
        let fingers = self.on(hand, |k| k.tool(name, tool, h * 0.5, make));
        // at rest it hangs half folded before its own foot, its tool down, whichever way up the foot is
        let all = l1 + l2;
        let hangs = self.rest_of(foot).transform_vector3(Vec3::Y).y < -0.5;
        let home = if hangs { (Vec3::new(0.0, all * 0.52 + lift + l3, -all * 0.34), Vec3::new(0.0, 1.0, -0.2).normalize()) } else { (Vec3::new(0.0, all * 0.42 + lift, -all * if make == Make::Spine { 0.46 } else { 0.45 }), Vec3::new(0.0, -1.0, -0.25).normalize()) };
        self.arms.push(Arm { name: name.into(), foot, upper, fore, wrist, tool: hand, lift, lead, l1, l2, l3, bend: 1.0, fingers, home, free: make == Make::Spine });
        self.arms.len() - 1
    }
    /// The same, for one as long as a person or longer: what feeds it hangs from joint to joint in a few long pieces. (A hose has a link for every hand's breadth; on two arms like that it would weigh more than
    /// the rest of the machine.)
    pub fn long_arm(&mut self, name: &str, at: P3, deg: P3, size: Size, make: Make, tool: Tool) -> usize {
        let was = std::mem::replace(&mut self.bare, true);
        let a = self.arm(name, at, deg, size, make, tool);
        self.bare = was;
        let (upper, fore, hand) = (self.arms[a].upper, self.arms[a].fore, self.arms[a].tool);
        let (l1, l2, h) = (size.upper, size.fore, size.heft);
        self.strand(&format!("{name}.feed"), (upper, [h * 0.42, l1 * 0.30, h * 0.1], [0.6, 0.5, 0.6]), (fore, [h * 0.34, l2 * 0.42, h * 0.1], [0.7, -0.5, 0.6]), l1 * 0.70 + l2 * 0.42 + h * 0.6, 8, h * 0.085, 6, true, [0.55, 1.0, 0.008], S::HOSE);
        self.strand(&format!("{name}.nerve"), (fore, [-h * 0.30, l2 * 0.55, h * 0.12], [-0.7, 0.5, 0.5]), (hand, [-h * 0.16, h * 0.06, h * 0.14], [-0.5, 0.6, 0.6]), l2 * 0.45 + h * 0.8, 5, h * 0.055, 5, false, [0.55, 1.0, 0.008], S::SINEW);
        a
    }
    /// Where it is when nobody asks anything of it, measured from its foot, and which way it points there.
    pub fn at_home(&mut self, arm: usize, at: P3, way: P3) {
        self.arms[arm].home = (v(at), v(way).normalize_or(Vec3::NEG_Y));
    }

    /// One link of an arm, along +y.
    fn long_bone(&mut self, l: f32, h: f32, make: Make, cast: Stuff, joint: Stuff, thin: f32) {
        self.tube([-h * 0.62, 0.0, 0.0], [h * 0.62, 0.0, 0.0], h * 0.46, 8, joint);
        self.tube([-h * 0.68, 0.0, 0.0], [h * 0.68, 0.0, 0.0], h * 0.18, 6, S::STEEL);
        let w = h * thin;
        match make {
            Make::Mill => {
                self.taper([0.0, h * 0.2, 0.0], [w * 0.86, w * 0.92], [0.0, l - h * 0.15, 0.0], [w * 0.58, w * 0.60], cast).panel(crate::kit::F::Sides, 0.05);
                self.taper([0.0, l * 0.30, 0.0], [w * 0.88, w * 1.0], [0.0, l * 0.42, 0.0], [w * 0.84, w * 0.94], S::HAZARD);
                self.beam([w * 0.46, h * 0.4, -w * 0.30], [w * 0.34, l - h * 0.5, -w * 0.20], w * 0.10, w * 0.14, S::STEEL);
            }
            Make::Bone => {
                self.gut(&[(Vec3::new(0.0, 0.0, 0.0), w * 0.52), (Vec3::new(0.0, l * 0.12, 0.0), w * 0.40), (Vec3::new(0.0, l * 0.32, w * 0.05), w * 0.25), (Vec3::new(0.0, l * 0.62, w * 0.04), w * 0.23), (Vec3::new(0.0, l * 0.86, 0.0), w * 0.32), (Vec3::new(0.0, l * 0.98, 0.0), w * 0.40)], 7, cast);
                for (x, z) in [(0.30, 0.24), (-0.32, 0.18), (0.05, -0.34)] {
                    self.gut(&[(Vec3::new(x * w * 1.1, l * 0.06, z * w), w * 0.06), (Vec3::new(x * w * 1.25, l * 0.42, z * w * 1.5), w * 0.13), (Vec3::new(x * w * 0.9, l * 0.90, z * w), w * 0.05)], 5, S::SINEW);
                }
            }
            Make::Insect => {
                self.loft(&[([0.0, h * 0.1, 0.0], [w * 0.60, w * 0.70], 2.6), ([0.0, l * 0.22, w * 0.05], [w * 0.80, w * 1.0], 2.8), ([0.0, l * 0.55, 0.0], [w * 0.50, w * 0.60], 2.6), ([0.0, l * 0.98, 0.0], [w * 0.34, w * 0.40], 2.4)], [0.0, 1.0, 0.0], 8, cast);
                for i in 0..3 {
                    let y = l * (0.28 + 0.22 * i as f32);
                    self.talon([0.0, y, w * 0.32], [0.0, 0.5, 1.0], [0.0, 1.0, 0.1], w * 0.55, w * 0.10, S::BONE);
                }
            }
            Make::Clinic => {
                self.loft(&[([0.0, h * 0.1, 0.0], [w * 0.92, w * 0.80], 3.6), ([0.0, l * 0.5, 0.0], [w * 0.74, w * 0.66], 3.6), ([0.0, l - h * 0.1, 0.0], [w * 0.62, w * 0.56], 3.6)], [0.0, 1.0, 0.0], 10, cast);
                self.tube([0.0, l * 0.47, 0.0], [0.0, l * 0.53, 0.0], w * 0.44, 10, S::STEEL);
            }
            Make::Spine => {}
        }
        self.tube([-h * 0.44, l, 0.0], [h * 0.44, l, 0.0], h * 0.34, 8, joint);
    }

    /// What is at the end of an arm, from the wrist along -y. Says which of its parts are fingers.
    fn tool(&mut self, name: &str, tool: Tool, h: f32, make: Make) -> Vec<(Id, f32, f32)> {
        let l = tool.long();
        let turns = format!("{name}.turns");
        let shell = if make == Make::Clinic { S::STEEL } else { S::IRON };
        let mut fingers = vec![];
        match tool {
            Tool::Claw(n, s) => {
                self.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[h * 0.5, 0.0], [s * 0.36, s * 0.10], [s * 0.42, s * 0.24], [s * 0.26, s * 0.34]], 8, shell);
                self.tube([0.0, -s * 0.30, 0.0], [0.0, -s * 0.42, 0.0], s * 0.15, 6, S::RUBBER);
                for i in 0..n {
                    let q = i as f32 / n as f32 * 360.0;
                    let (sn, c) = q.to_radians().sin_cos();
                    let b = self.bone_r(&format!("{name}.f{i}"), [-sn * s * 0.34, -s * 0.26, -c * s * 0.34], [0.0, q, 0.0]);
                    self.on(b, |k| {
                        k.tube([-s * 0.07, 0.0, 0.0], [s * 0.07, 0.0, 0.0], s * 0.07, 6, S::STEEL);
                        k.gut(&[(Vec3::ZERO, s * 0.062), (Vec3::new(0.0, -s * 0.30, -s * 0.12), s * 0.058), (Vec3::new(0.0, -s * 0.62, -s * 0.04), s * 0.046), (Vec3::new(0.0, -s * 0.86, s * 0.20), s * 0.014)], 5, if make == Make::Clinic { S::STEEL } else { S::BONE });
                    });
                    fingers.push((b, 46.0, 0.0));
                }
            }
            Tool::Tongs(s) => {
                self.stand([0.0, -s * 0.34, 0.0], [s * 0.56, s * 0.34, s * 0.26], shell);
                for q in [-1.0f32, 1.0] {
                    let b = self.bone_r(&format!("{name}.f{}", (q > 0.0) as u8), [0.0, -s * 0.30, q * s * 0.10], [0.0, if q > 0.0 { 180.0 } else { 0.0 }, 0.0]);
                    self.on(b, |k| {
                        k.tube([-s * 0.24, 0.0, 0.0], [s * 0.24, 0.0, 0.0], s * 0.06, 6, S::STEEL);
                        for x in [-0.16f32, 0.16] {
                            k.gut(&[(Vec3::new(x * s, 0.0, 0.0), s * 0.055), (Vec3::new(x * s, -s * 0.30, -s * 0.16), s * 0.060), (Vec3::new(x * s, -s * 0.62, -s * 0.10), s * 0.050), (Vec3::new(x * s, -s * 0.80, s * 0.05), s * 0.035)], 5, S::IRON);
                        }
                        k.cube([0.0, -s * 0.66, -s * 0.055], [s * 0.42, s * 0.22, s * 0.05], S::RUBBER);
                        k.teeth([-s * 0.18, -s * 0.70, -s * 0.02], [s * 0.18, -s * 0.70, -s * 0.02], [0.0, 0.0, 1.0], 4, s * 0.05, S::STEEL);
                    });
                    fingers.push((b, 30.0, 0.0));
                }
            }
            Tool::Saw(r) => {
                self.stand([0.0, -r * 0.55, 0.0], [r * 0.36, r * 0.55, r * 0.42], shell);
                self.tube([-r * 0.30, -r * 0.55, 0.0], [r * 0.20, -r * 0.55, 0.0], r * 0.24, 8, S::IRON);
                // a guard over the upper half of it
                let g: Vec<[f32; 2]> = (0..9).map(|i| { let a = i as f32 / 8.0 * std::f32::consts::PI; [a.cos() * r * 1.05, a.sin() * r * 1.05] }).collect();
                self.turned([0.0, -r * 0.5, 0.0], [0.0, 90.0, 0.0], |k| { k.plate([0.0, -r * 0.5, r * 0.10], &g, r * 0.05, S::WARNING); });
                let b = self.bone(&turns, [0.0, -r * 0.5, 0.0]);
                self.on(b, |k| k.saw([0.0; 3], [1.0, 0.0, 0.0], r, 18, 0.018, S::BLADE));
            }
            Tool::Drill(s) => {
                self.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[h * 0.6, 0.0], [s * 0.26, s * 0.10], [s * 0.26, s * 0.52], [s * 0.15, s * 0.62]], 8, shell);
                let b = self.bone(&turns, [0.0, -s * 0.60, 0.0]);
                self.on(b, |k| { k.tube([0.0; 3], [0.0, -s * 0.12, 0.0], s * 0.12, 6, S::STEEL); k.worm([0.0, -s * 0.10, 0.0], [0.0, -s * 0.72, 0.0], s * 0.075, 4.0, S::BLADE); k.cone([0.0, -s * 0.70, 0.0], [0.0, -s * 0.80, 0.0], s * 0.05, 0.004, 5, S::BLADE); });
            }
            Tool::Key(s) => {
                self.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[h * 0.6, 0.0], [s * 0.34, s * 0.14], [s * 0.34, s * 0.46], [s * 0.20, s * 0.56]], 8, shell);
                self.coil([0.0, -s * 0.2, 0.0], [0.0, -s * 0.42, 0.0], s * 0.36, 8);
                let b = self.bone(&turns, [0.0, -s * 0.54, 0.0]);
                self.on(b, |k| { k.tube([0.0; 3], [0.0, -s * 0.30, 0.0], s * 0.10, 6, S::ROD); k.tube([0.0, -s * 0.26, 0.0], [0.0, -s * 0.46, 0.0], s * 0.17, 6, S::STEEL); for i in 0..3 { let a = i as f32 / 3.0 * TAU; k.beam([a.cos() * s * 0.12, -s * 0.2, a.sin() * s * 0.12], [a.cos() * s * 0.2, -s * 0.36, a.sin() * s * 0.2], s * 0.05, s * 0.05, S::IRON); } });
            }
            Tool::Torch(s) => {
                self.gut(&[(Vec3::ZERO, h * 0.40), (Vec3::new(0.0, -s * 0.40, 0.0), s * 0.13), (Vec3::new(0.0, -s * 0.72, -s * 0.05), s * 0.09), (Vec3::new(0.0, -s * 0.94, 0.0), s * 0.07)], 6, S::BRASS);
                for x in [-0.12, 0.12] { self.pipe(&[[x * s, -s * 0.04, s * 0.10], [x * s * 1.3, -s * 0.38, s * 0.14], [x * s * 0.4, -s * 0.80, s * 0.02]], s * 0.035, 5, S::COPPER_PIPE); }
                self.tube([0.0, -s * 0.90, 0.0], [0.0, -s * 1.0, 0.0], s * 0.055, 6, S::EMBER);
                self.socket(&format!("{name}.end"), [0.0, -s, 0.0], [0.0, -1.0, 0.0]);
            }
            Tool::Rod(s) => {
                self.stand([0.0, -s * 0.42, 0.0], [s * 0.20, s * 0.42, s * 0.20], shell);
                self.coil([0.0, -s * 0.08, 0.0], [0.0, -s * 0.36, 0.0], s * 0.16, 6);
                self.tube([0.0, -s * 0.40, 0.0], [0.0, -s * 0.94, 0.0], s * 0.035, 5, S::STEEL);
                self.tube([0.0, -s * 0.92, 0.0], [0.0, -s, 0.0], s * 0.045, 5, S::ARC);
                self.socket(&format!("{name}.end"), [0.0, -s, 0.0], [0.0, -1.0, 0.0]);
            }
            Tool::Needle(s) => {
                self.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[h * 0.5, 0.0], [s * 0.16, s * 0.10], [s * 0.16, s * 0.44], [s * 0.06, s * 0.54]], 8, S::GLASS);
                self.tube([0.0, -s * 0.12, 0.0], [0.0, -s * 0.40, 0.0], s * 0.10, 6, S::OIL);
                self.cone([0.0, -s * 0.50, 0.0], [0.0, -s, 0.0], s * 0.032, 0.005, 5, S::BLADE);
                self.socket(&format!("{name}.end"), [0.0, -s, 0.0], [0.0, -1.0, 0.0]);
            }
            Tool::Stamp(s) => {
                self.stand([0.0, -s * 0.70, 0.0], [s * 0.34, s * 0.70, s * 0.34], shell);
                self.stand([0.0, -s, 0.0], [s * 0.62, s * 0.32, s * 0.46], S::STEEL);
            }
            Tool::Hook(s) => {
                self.tube([0.0, h * 0.1, 0.0], [0.0, -s * 0.16, 0.0], s * 0.12, 6, shell);
                self.hook([0.0, -s * 0.08, 0.0], s * 0.62, S::STEEL);
            }
            Tool::Cup(s) => {
                self.gut(&[(Vec3::ZERO, h * 0.4), (Vec3::new(0.0, -s * 0.40, 0.0), s * 0.14), (Vec3::new(0.0, -s * 0.62, 0.0), s * 0.16)], 8, S::HOSE);
                self.lathe([0.0, -s * 0.58, 0.0], [0.0, -1.0, 0.0], &[[s * 0.18, 0.0], [s * 0.30, s * 0.12], [s * 0.46, s * 0.42]], 10, S::RUBBER);
            }
            Tool::Shears(s) => {
                self.stand([0.0, -s * 0.32, 0.0], [s * 0.30, s * 0.32, s * 0.30], shell);
                for q in [-1.0f32, 1.0] {
                    let b = self.bone_r(&format!("{name}.f{}", (q > 0.0) as u8), [q * s * 0.02, -s * 0.36, 0.0], [0.0, if q > 0.0 { 180.0 } else { 0.0 }, 0.0]);
                    self.on(b, |k| {
                        k.tube([-s * 0.10, 0.0, 0.0], [s * 0.06, 0.0, 0.0], s * 0.10, 8, S::STEEL);
                        k.turned([0.0; 3], [0.0, 90.0, 0.0], |k| { k.plate([0.0; 3], &[[-s * 0.10, s * 0.10], [s * 0.10, s * 0.12], [s * 0.20, -s * 0.30], [s * 0.05, -s * 0.84], [-s * 0.02, -s * 0.60], [-s * 0.10, -s * 0.20]], s * 0.05, S::BLADE); });
                    });
                    fingers.push((b, -34.0, 0.0));
                }
            }
            Tool::Eye(s) => {
                self.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[h * 0.4, 0.0], [s * 0.28, s * 0.12], [s * 0.34, s * 0.50], [s * 0.30, s * 0.80]], 10, shell);
                self.lathe([0.0, -s * 0.74, 0.0], [0.0, -1.0, 0.0], &[[s * 0.26, 0.0], [s * 0.22, s * 0.14], [s * 0.10, s * 0.22]], 10, S::GLASS);
                self.tube([0.0, -s * 0.90, 0.0], [0.0, -s * 0.98, 0.0], s * 0.07, 8, S::LAMP_RED);
                self.lamp([0.0, -s * 1.02, 0.0], [1.0, 0.18, 0.08], 1.6);
                for i in 0..2 {
                    let b = self.bone_r(&format!("{name}.f{i}"), [0.0, -s * 0.62, 0.0], [0.0, i as f32 * 180.0, 0.0]);
                    self.on(b, |k| { k.loft(&[([0.0, 0.0, -s * 0.36], [s * 0.76, 0.06 * s], 2.4), ([0.0, -s * 0.30, -s * 0.30], [s * 0.60, 0.07 * s], 2.4), ([0.0, -s * 0.46, -s * 0.06], [s * 0.20, 0.05 * s], 2.2)], [0.0, -1.0, 0.0], 8, shell); });
                    fingers.push((b, 52.0, 0.0));
                }
            }
            Tool::Brush(s) => {
                self.stand([0.0, -s * 0.5, 0.0], [s * 0.2, s * 0.5, s * 0.2], shell);
                let b = self.bone(&turns, [0.0, -s * 0.5, 0.0]);
                self.on(b, |k| { k.tube([0.0; 3], [0.0, -s * 0.16, 0.0], s * 0.46, 10, S::IRON); for i in 0..10 { let a = i as f32 / 10.0 * TAU; for r in [0.18, 0.38] { k.beam([a.cos() * s * r, -s * 0.12, a.sin() * s * r], [a.cos() * s * (r + 0.04), -s * 0.5, a.sin() * s * (r + 0.04)], s * 0.03, s * 0.03, S::COPPER); } } });
            }
            Tool::Jet(s) => {
                self.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[h * 0.4, 0.0], [s * 0.18, s * 0.14], [s * 0.18, s * 0.60], [s * 0.08, s * 0.80], [s * 0.13, s]], 8, S::BRASS);
                self.tube([s * 0.14, -s * 0.36, 0.0], [s * 0.34, -s * 0.36, 0.0], s * 0.06, 6, S::ENAMEL_RED);
                self.socket(&format!("{name}.end"), [0.0, -s, 0.0], [0.0, -1.0, 0.0]);
            }
            Tool::Bare(s) => { self.tube([0.0; 3], [0.0, -s, 0.0], h * 0.4, 8, shell); }
            Tool::Hand(s) => {
                let clinic = make == Make::Clinic;
                let bone = if clinic { S::ENAMEL } else { S::BONE };
                self.loft(&[([0.0, s * 0.06, 0.0], [h * 0.62, h * 0.62], 2.2), ([0.0, -s * 0.16, 0.0], [s * 0.24, s * 0.21], 2.4), ([0.0, -s * 0.42, 0.0], [s * 0.50, s * 0.25], 2.8), ([0.0, -s * 0.70, 0.0], [s * 0.56, s * 0.22], 3.2)], [0.0, -1.0, 0.0], 8, shell);
                self.cube([0.0, -s * 0.715, 0.0], [s * 0.46, s * 0.07, s * 0.15], S::RUBBER);
                self.tube([-s * 0.31, -s * 0.66, -s * 0.10], [s * 0.31, -s * 0.66, -s * 0.10], s * 0.050, 6, S::STEEL);
                for i in 0..5 {
                    let thumb = i == 4;
                    let x = if thumb { s * 0.10 } else { s * (-0.225 + 0.15 * i as f32) };
                    let (l, r) = if thumb { (s * 0.40, s * 0.062) } else { (s * [0.36, 0.41, 0.40, 0.33][i], s * 0.048) };
                    // what draws it, over the back of the hand
                    if !thumb { self.gut(&[(Vec3::new(x * 0.3, -s * 0.06, -s * 0.10), s * 0.012), (Vec3::new(x * 0.8, -s * 0.38, -s * 0.145), s * 0.022), (Vec3::new(x, -s * 0.66, -s * 0.13), s * 0.014)], 4, if clinic { S::STEEL } else { S::SINEW }); }
                    let b = self.bone_r(&format!("{name}.f{i}"), [x, if thumb { -s * 0.58 } else { -s * 0.66 }, if thumb { s * 0.11 } else { -s * 0.10 }], [0.0, if thumb { 180.0 } else { 0.0 }, 0.0]);
                    let c = self.on(b, |k| {
                        k.tube([-r * 0.95, 0.0, 0.0], [r * 0.95, 0.0, 0.0], r * 1.0, 6, S::IRON);
                        k.gut(&[(Vec3::ZERO, r * 0.95), (Vec3::new(0.0, -l * 0.45, -l * 0.24), r * 0.82), (Vec3::new(0.0, -l * 0.90, -l * 0.30), r * 0.92)], 5, bone);
                        k.bone(&format!("{name}.f{i}a"), [0.0, -l * 0.92, -l * 0.30])
                    });
                    self.on(c, |k| {
                        k.tube([-r * 0.85, 0.0, 0.0], [r * 0.85, 0.0, 0.0], r * 0.88, 6, S::IRON);
                        k.gut(&[(Vec3::ZERO, r * 0.80), (Vec3::new(0.0, -l * 0.34, l * 0.10), r * 0.78), (Vec3::new(0.0, -l * 0.62, l * 0.42), r * 0.62), (Vec3::new(0.0, -l * 0.68, l * 0.60), r * 0.22)], 5, bone);
                        k.cube_r([0.0, -l * 0.42, l * 0.30], [r * 1.3, l * 0.40, r * 0.7], [-42.0, 0.0, 0.0], S::RUBBER);
                    });
                    fingers.push((b, if thumb { 40.0 } else { 50.0 }, 0.0));
                    fingers.push((c, 34.0, 0.0));
                }
            }
        }
        let _ = l;
        fingers
    }
    /// Wire wound round something between two points.
    pub fn coil(&mut self, a: P3, b: P3, r: f32, turns: usize) {
        let (p, q) = (v(a), v(b));
        self.tube(a, b, r * 0.90, 8, S::COIL);
        for i in 0..turns {
            let (s, e) = ((i as f32 + 0.1) / turns as f32, (i as f32 + 0.75) / turns as f32);
            if i & 1 == 0 { self.tube(p.lerp(q, s).into(), p.lerp(q, e).into(), r, 8, S::COPPER); }
        }
    }

    // ------------------------------------------------------------- what follows

    /// A hose from one place to another: which part, where on it, which way it leaves. It is `long` metres from end to end, and hangs.
    pub fn hose(&mut self, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, r: f32, m: Stuff) {
        let step = (r * 1.25).max(0.045);
        let n = ((long / step).round() as usize).clamp(4, 40);
        let l = long / n as f32;
        let one = self.cast(|k| { k.lathe([0.0, -l * 0.56, 0.0], [0.0, 1.0, 0.0], &[[r * 0.74, 0.0], [r * 0.74, l * 0.22], [r, l * 0.30], [r, l * 0.80], [r * 0.74, l * 0.88], [r * 0.74, l * 1.12]], 6, m); });
        self.follow(name, a, b, long, n, &one, 0.55, 1.0, false, 0.008);
    }
    /// A chain, link by link.
    pub fn chain(&mut self, name: &str, a: (Id, P3), b: (Id, P3), long: f32, r: f32, m: Stuff) {
        let n = ((long / (r * 3.1)).round() as usize).clamp(2, 60);
        let l = long / n as f32;
        let one = self.cast(|k| {
            let (w, t) = (r, r * 0.34);
            for s in [-1.0, 1.0] { k.beam([s * w * 0.72, -l * 0.42, 0.0], [s * w * 0.72, l * 0.42, 0.0], t, t, m); k.beam([-w * 0.72, s * l * 0.58, 0.0], [w * 0.72, s * l * 0.58, 0.0], t, t, m); for x in [-1.0, 1.0] { k.beam([x * w * 0.72, s * l * 0.40, 0.0], [x * w * 0.40, s * l * 0.60, 0.0], t, t, m); } }
        });
        self.follow(name, (a.0, a.1, [0.0, -1.0, 0.0]), (b.0, b.1, [0.0, 1.0, 0.0]), long, n, &one, 0.0, 0.8, true, 0.004);
    }
    /// A hose, a wire, a nerve, of no more pieces than one says: for where there are many, or where one is only seen from afar. `way`: how stiff it is, how much it hangs, how much it
    /// trembles ([`Cord`]). `rings`: is it ribbed?
    #[allow(clippy::too_many_arguments)]
    pub fn strand(&mut self, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, links: usize, r: f32, sides: usize, rings: bool, way: [f32; 3], m: Stuff) {
        let l = long / links.max(1) as f32;
        let one = self.cast(|k| {
            let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, sides);
            if rings { k.skin(&[ring(-l * 0.56, r * 0.76), ring(-l * 0.10, r), ring(l * 0.24, r), ring(l * 0.56, r * 0.76)], [false, false], m); } else { k.skin(&[ring(-l * 0.54, r), ring(l * 0.54, r)], [false, false], m); }
        });
        let links = (0..links.max(1)).map(|i| { let q = self.free_bone(format!("{name}.{i}")); self.on(q, |k| k.put(&one, Affine3A::IDENTITY)); q }).collect();
        self.joins.push(Join::Cord(Cord { links, a: (a.0, v(a.1), v(a.2)), b: (b.0, v(b.1), v(b.2)), long, stiff: way[0], hang: way[1], chain: false, live: way[2] }));
    }
    /// A cable that is always tight.
    pub fn cable(&mut self, name: &str, a: (Id, P3), b: (Id, P3), long: f32, r: f32, m: Stuff) {
        let n = ((long / 0.5).round() as usize).clamp(1, 24);
        let l = long / n as f32;
        let one = self.cast(|k| { k.tube([0.0, -l * 0.52, 0.0], [0.0, l * 0.52, 0.0], r, 5, m); });
        self.follow(name, (a.0, a.1, [0.0, -1.0, 0.0]), (b.0, b.1, [0.0, 1.0, 0.0]), long, n, &one, 0.0, 0.2, false, 0.003);
    }
    #[allow(clippy::too_many_arguments)]
    fn follow(&mut self, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, n: usize, one: &crate::kit::Cast, stiff: f32, hang: f32, chain: bool, live: f32) {
        let links = (0..n).map(|i| { let q = self.free_bone(format!("{name}.{i}")); self.on(q, |k| k.put(one, Affine3A::IDENTITY)); q }).collect();
        self.joins.push(Join::Cord(Cord { links, a: (a.0, v(a.1), v(a.2)), b: (b.0, v(b.1), v(b.2)), long, stiff, hang, chain, live }));
    }
    /// A ram between two parts: the barrel is `long`, and so is the rod in it.
    #[allow(clippy::too_many_arguments)]
    pub fn ram_between(&mut self, name: &str, a: Id, pa: P3, b: Id, pb: P3, r: f32, long: f32) {
        let barrel = self.free_bone(format!("{name}.barrel"));
        let rod = self.free_bone(format!("{name}.rod"));
        self.on(barrel, |k| {
            k.tube([0.0, r * 0.4, 0.0], [0.0, long, 0.0], r, 8, S::IRON);
            k.tube([0.0, long - r * 0.5, 0.0], [0.0, long + r * 0.3, 0.0], r * 1.18, 8, S::STEEL);
            k.tube([-r * 0.9, 0.0, 0.0], [r * 0.9, 0.0, 0.0], r * 0.62, 6, S::IRON);
        });
        self.on(rod, |k| {
            k.tube([0.0, 0.0, 0.0], [0.0, long, 0.0], r * 0.56, 8, S::ROD);
            k.tube([-r * 0.9, 0.0, 0.0], [r * 0.9, 0.0, 0.0], r * 0.62, 6, S::IRON);
        });
        self.joins.push(Join::Ram { barrel, rod, a: (a, v(pa)), b: (b, v(pb)) });
    }
}
