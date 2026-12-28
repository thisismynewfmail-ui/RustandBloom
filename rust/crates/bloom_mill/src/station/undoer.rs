//! The bay where somebody is taken apart who is worth it: slowly, in order, and everything is laid out. A spine as thick as a tree with ribs bent forward
//! round a ring; whoever is in it stands in the ring with their arms held out. Two hands take hold, one undoes, one looks on.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "undoer",
    name: "the careful bay",
    sort: Sort::Station,
    room: [6.6, 4.6, 5.4],
    options: &[
        Choice { id: "whole", name: "Take everything apart", about: "Arms, then legs. Nothing is cut that can be undone.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "quick", name: "Cut", about: "The same, with the saw. Half the time and one grade more.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "one", name: "One limb", about: "Whatever has been ordered, and back on the line.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.75, 24.0, 7.0, 6.6],
};
/// Where the bottom of their spine is while the ring has them.
const SEAT: P3 = [0.0, 1.42, 0.10];
/// They are let down before it, and it takes them back into itself so far.
const BACK: f32 = 0.85;

fn build(k: &mut Bench, s: &Spec) {
    let bone = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    let ribs = if s.house == 1 { S::PLATE_DARK } else { S::BONE };
    // ---- the floor of it: a tray with a drain, and grating over it
    k.stand([0.0, 0.0, 0.3], [2.6, 0.10, 2.4], S::PLATE_DARK);
    k.sheet([-1.2, 0.17, 1.4], [2.4, 0.0, 0.0], [0.0, 0.0, -2.2], S::GRATE);
    k.both(|k| { k.beam([1.24, 0.13, -0.86], [1.24, 0.13, 1.46], 0.08, 0.14, S::STEEL); });
    k.beam([-1.2, 0.13, -0.84], [1.2, 0.13, -0.84], 0.14, 0.08, S::HAZARD);
    k.beam([-1.2, 0.13, 1.44], [1.2, 0.13, 1.44], 0.14, 0.08, S::STEEL);
    // ---- the spine it all hangs on
    k.stand([0.0, 0.0, 1.95], [1.5, 0.55, 0.9], S::PLATE_RUST).panel(F::Sides, 0.08);
    k.spine(&[[0.0, 0.5, 1.95], [0.0, 1.7, 1.86], [0.0, 3.0, 1.90], [0.0, 4.4, 1.62], [0.0, 5.1, 1.15]], [0.0, 0.0, 1.0], 0.52, 0.36, bone);
    k.ribs([0.0, 2.1, 1.62], [0.0, 3.9, 1.58], [0.0, 0.0, 1.0], 5, 3.1, 1.25, 0.065, ribs);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.5, 0.4, 1.95), 0.16), (Vec3::new(0.72, 1.3, 1.80), 0.13), (Vec3::new(0.62, 2.6, 1.95), 0.15), (Vec3::new(0.46, 3.8, 1.85), 0.12), (Vec3::new(0.2, 4.7, 1.55), 0.08)], 8, S::SINEW_DARK);
        k.hose_still(&[[0.34, 0.5, 2.20], [0.52, 1.6, 2.24], [0.40, 2.9, 2.28], [0.30, 4.1, 2.1], [0.14, 4.9, 1.6]], 0.07, S::HOSE);
    });
    k.gut(&[(Vec3::new(0.0, 4.95, 1.3), 0.30), (Vec3::new(0.0, 5.2, 0.5), 0.26), (Vec3::new(0.0, 5.2, -0.4), 0.16)], 8, bone);
    // ---- the ring round their middle, and where neck and hips are held
    let ring = k.part("ring", [0.0, 2.02, 0.12], |k| {
        for i in 0..14 {
            let a = (i as f32 + 0.5) / 14.0 * std::f32::consts::TAU;
            if i == 6 || i == 7 { continue; }
            let b = a + std::f32::consts::TAU / 14.0;
            let q = |a: f32| [a.sin() * 0.54, 0.0, a.cos() * 0.54];
            k.beam(q(a - 0.02), q(b - 0.42 / 14.0), 0.10, 0.15, S::STEEL);
        }
        k.beam([0.0, 0.0, 0.52], [0.0, -0.05, 1.70], 0.18, 0.14, S::IRON);
        k.tendons([0.0, 0.05, 1.6], [-0.3, 0.05, 0.46], [0.3, 0.05, 0.46], 4, 0.022, S::SINEW);
        k.socket("seat", [0.0, SEAT[1] - 2.02, SEAT[2] - 0.12], [0.0, 1.0, 0.0]);
    });
    let _ = ring;
    k.part("collar", [0.0, 2.62, 0.62], |k| {
        k.beam([0.0, 0.0, 0.0], [0.0, 0.06, 1.15], 0.10, 0.12, S::IRON);
        k.both(|k| { k.gut(&[(Vec3::new(0.0, 0.0, 0.02), 0.05), (Vec3::new(0.16, 0.0, -0.10), 0.045), (Vec3::new(0.19, 0.0, -0.32), 0.040), (Vec3::new(0.12, 0.0, -0.50), 0.028)], 6, S::RUBBER); });
    });
    // ---- two posts that take the wrists, two bars for the ankles
    for (n, x) in [("post.l", -1.0f32), ("post.r", 1.0)] {
        k.part(n, [x * 1.16, 2.40, 0.34], |k| {
            k.gut(&[(Vec3::new(x * 0.30, -2.28, 0.5), 0.10), (Vec3::new(x * 0.34, -1.3, 0.44), 0.07), (Vec3::new(x * 0.20, -0.3, 0.16), 0.06), (Vec3::new(0.0, 0.0, 0.05), 0.05)], 7, bone);
            k.tube([x * 0.02, 0.0, 0.05], [-x * 0.16, 0.0, 0.0], 0.040, 6, S::ROD);
            k.lathe([-x * 0.10, 0.0, 0.0], [-x, 0.0, 0.0], &[[0.06, 0.0], [0.085, 0.02], [0.085, 0.10], [0.06, 0.12]], 8, S::STEEL);
        });
    }
    for (n, x) in [("ankle.l", -0.17f32), ("ankle.r", 0.17)] {
        k.part(n, [x, 0.72, 0.12], |k| { k.beam([0.0, 0.0, 0.06], [0.0, -0.10, 1.4], 0.06, 0.06, S::IRON); k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.07, 0.0], [0.09, 0.02], [0.09, 0.08], [0.07, 0.10]], 8, S::STEEL); });
    }
    // ---- a lamp with a hood
    k.beam([0.75, 5.10, -0.30], [0.30, 5.10, 0.9], 0.08, 0.10, S::IRON);
    let hood = k.part("hood", [0.75, 4.55, -0.35], |k| {
        k.lathe([0.0, 0.20, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.10, 0.10], [0.34, 0.26], [0.36, 0.34]], 12, S::ENAMEL_GREEN);
        k.tube([0.0, -0.06, 0.0], [0.0, -0.13, 0.0], 0.24, 10, S::LAMP_AMBER.lit(1.1));
        k.lamp([0.0, -0.25, 0.0], [1.0, 0.82, 0.55], 5.2);
    });
    k.cable("hood.cable", (0, [0.62, 5.15, 0.05]), (hood, [0.0, 0.2, 0.0]), 0.7, 0.018, S::HOSE);
    // ---- two tables at its sides: pegs for arms, a trough for legs; they slide out to the belt behind
    for (n, x) in [("table.l", -1.0f32), ("table.r", 1.0)] {
        k.part(n, [x * 2.35, 0.95, 0.55], |k| {
            k.cube([0.0, -0.03, 0.0], [1.05, 0.06, 1.75], S::STEEL);
            k.both(|k| { k.cube([0.50, 0.03, 0.0], [0.05, 0.09, 1.75], S::IRON); });
            for z in [-0.45, 0.0, 0.45] { k.gut(&[(Vec3::new(-0.42, 0.0, z), 0.020), (Vec3::new(-0.46, 0.12, z), 0.016), (Vec3::new(-0.42, 0.20, z), 0.006)], 5, S::BONE); k.gut(&[(Vec3::new(0.42, 0.0, z), 0.020), (Vec3::new(0.46, 0.12, z), 0.016), (Vec3::new(0.42, 0.20, z), 0.006)], 5, S::BONE); }
            k.socket(if x < 0.0 { "lay.l0" } else { "lay.r0" }, [0.0, 0.06, -0.42], [0.0, 1.0, 0.0]);
            k.socket(if x < 0.0 { "lay.l1" } else { "lay.r1" }, [0.0, 0.06, 0.38], [0.0, 1.0, 0.0]);
        });
        for z in [-0.2, 1.3] { k.taper([x * 2.35, 0.0, z], [0.5, 0.22], [x * 2.35, 0.88, z], [0.22, 0.14], S::PLATE_DARK); }
    }
    // ---- the hands
    k.arm("left", [-1.55, 0.10, -0.75], [0.0, -30.0, 0.0], Size { upper: 1.25, fore: 1.20, heft: 0.21 }, Look::Bone, Tool::Tongs(0.40));
    k.arm("right", [1.55, 0.10, -0.75], [0.0, 30.0, 0.0], Size { upper: 1.25, fore: 1.20, heft: 0.21 }, Look::Bone, Tool::Tongs(0.40));
    k.arm("key", [-0.62, 5.0, 0.55], [180.0, 0.0, 0.0], Size { upper: 1.62, fore: 1.60, heft: 0.17 }, Look::Insect, Tool::Key(0.30));
    k.arm("saw", [0.62, 5.0, 0.55], [180.0, 0.0, 0.0], Size { upper: 1.62, fore: 1.58, heft: 0.19 }, Look::Mill, Tool::Saw(0.24));
    k.arm("eye", [-0.85, 5.02, -0.35], [180.0, 0.0, 0.0], Size { upper: 1.45, fore: 1.35, heft: 0.11 }, Look::Spine, Tool::Eye(0.20));
    k.block([0.0, 0.0, 1.9], [1.6, 2.2, 1.0]);
    k.both(|k| k.block([2.35, 0.0, 0.55], [1.05, 1.0, 1.75]));
    // what comes off leaves by the tables, to the belt behind
    k.socket("out.1", [2.35, 0.95, 2.6], [0.0, 0.0, 1.0]);
    k.socket("out.2", [-2.35, 0.95, 2.6], [0.0, 0.0, 1.0]);
    dock::build(k, s);
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let h = rig.bone("hood");
    p.turn(h, Vec3::X, stir(n.clock * 0.3, s) * 3.0);
    p.turn(h, Vec3::Z, stir(n.clock * 0.26, s ^ 2) * 3.0);
    p.lamp[0] = if stir(n.clock * 5.0, s ^ 4) > 0.86 { 0.4 } else { 1.0 };
    // the ring breathes
    p.slide(rig.bone("ring"), Vec3::Y * (n.clock * 0.9).sin() * 0.006 * n.rate);
    dock::habit(rig, p, n);
}

/// The ring comes forward for them, shuts, and takes them back into itself; the posts have their wrists before the cuffs let go. Says when it has them.
fn hold(s: &mut Score, rig: &Rig, d: &dock::Dock, j: &Job, t: f32) -> f32 {
    let (ring, collar) = (rig.bone("ring"), rig.bone("collar"));
    let on = |b: &str, p: P3| Spot::on(rig.bone(b), p);
    let reach = (j.tall / 1.65 - 1.0) * 0.3;
    // ---- out it comes, and round them
    let out = -BACK;
    for b in [ring, collar] { s.go(b, Dof::Z, (t - 1.5).max(0.0), 1.5, out, Ease::Stalk); }
    s.hum((t - 1.5).max(0.0), 1.5, "arm.on.mill.ram", Spot::On(ring, Vec3::ZERO), 0.5, 1.0);
    s.sound(t + 0.1, "arm.mill.collar", Spot::On(ring, Vec3::ZERO), 0.8, 1.0);
    let t = s.seat(0, t + 0.15, 0.45, rig.at("seat"), Quat::IDENTITY, Ease::Soft);
    // ---- the frame lets go of them, and for a moment their hands are their own
    let mut end = t;
    let mut order = [J::WristL, J::WristR, J::AnkleL, J::AnkleR];
    s.dice.shuffle(&mut order);
    for (i, w) in order.into_iter().enumerate() {
        let t0 = t + i as f32 * s.dice.range(0.10, 0.28);
        d.lets_go(s, w, t0);
        let was = Spot::On(match w { J::WristL => d.cuffs[0], J::WristR => d.cuffs[1], J::AnkleL => d.loops[0], _ => d.loops[1] }, Vec3::ZERO);
        s.pin(0, w, t0, 0.2, was, 0.0, Ease::Out);
        end = f32::max(end, t0 + 0.2);
    }
    // ---- back it goes, with them, and the frame goes up and waits over it
    let back = s.dice.range(0.8, 1.3);
    for b in [ring, collar] { s.go(b, Dof::Z, end - 0.2, back, 0.0, Ease::Oil); }
    d.lowers(s, end + 0.3, 1.5, 0.0);
    let t = end - 0.2 + back;
    // ---- the bars have their ankles, and the posts come to whatever length their arms are
    let feet = s.dice.chance(0.5);
    for (i, (b, x, w)) in [("post.l", -1.0f32, J::WristL), ("post.r", 1.0, J::WristR)].into_iter().enumerate() {
        let b0 = rig.bone(b);
        s.set(b0, Dof::X, x * 0.55);
        let t0 = t + if feet { 0.5 } else { -0.1 } + i as f32 * s.dice.range(0.15, 0.9);
        s.go(b0, Dof::X, t0, 0.7, x * (reach - 0.40), Ease::Snap);
        s.go(b0, Dof::Y, t0, 0.7, -0.52, Ease::Soft);
        // (somebody's hand is not where it ought to be: it is looked for)
        let at = t0 + 0.55 + if s.dice.chance(0.2 + 0.4 * j.fight) { s.dice.range(0.2, 0.7) } else { 0.0 };
        s.pin(0, w, at, 0.32, on(b, [-x * 0.16, 0.0, 0.0]), 1.0, Ease::Snap);
        s.sound(at + 0.32, "arm.mill.clamp", on(b, [0.0; 3]), 0.7, 1.0);
        end = f32::max(end, at + 0.32);
    }
    for (i, (b, w)) in [("ankle.l", J::AnkleL), ("ankle.r", J::AnkleR)].into_iter().enumerate() {
        let t0 = t + if feet { -0.1 } else { 0.7 } + i as f32 * 0.25;
        s.pin(0, w, t0, 0.3, on(b, [0.0; 3]), 1.0, Ease::Snap);
        s.sound(t0 + 0.3, "arm.mill.clamp", on(b, [0.0; 3]), 0.5, 1.2);
        end = f32::max(end, t0 + 0.3);
    }
    end
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let t = d.comes(&mut s, rig, j);
    let t = d.lowers(&mut s, t + 0.2, 2.2, dock::DROP);
    let held = hold(&mut s, rig, &d, j, t);
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(j.cruel, worn, 1.15 - 0.35 * j.cruel);
    let (mut l, mut r, mut key, mut saw, mut eye) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")), s.hand(rig.arm("key")), s.hand(rig.arm("saw")), s.hand(rig.arm("eye")));
    // ---- it looks at what it has got
    eye.t = held - 1.6;
    s.sees(0, 0.0, Some(Spot::On(rig.arms[eye.arm].tool, Vec3::ZERO)));
    s.point(&eye, Way::To(Spot::Limb(J::Face, Vec3::ZERO)), 0.5);
    s.comes_near(&mut eye, &m, Spot::limb(J::Face, [0.0; 3]), Vec3::NEG_Z, 0.42);
    if j.awake { s.say(eye.t, Voice::Head, "looks"); }
    s.looks_over(&mut eye, &m, &[J::ShoulderL, J::ShoulderR, J::KneeL, J::Face], 0.45);
    let t0 = eye.t - 0.6;
    for h in [&mut l, &mut r, &mut key, &mut saw] { h.t = held + (t0 - held) * 0.6; }
    // ---- limb by limb
    let mut parts: Vec<Part> = Part::LIMBS.into_iter().filter(|p| j.has & p.bit() != 0).collect();
    if s.dice.chance(0.5) { parts.reverse(); }
    if s.dice.chance(0.5) { parts.sort_by_key(|p| !p.arm()); }
    if j.option == 2 { let one = (j.much * 3.99) as usize; parts.retain(|p| *p == Part::LIMBS[one.min(3)]); }
    let mut laid = [0u8; 2];
    for p in parts {
        let left = p.side() < 0.0;
        let thing = s.thing(Spot::Limb(p.root(), Vec3::ZERO), Quat::IDENTITY);
        let h = if left { &mut l } else { &mut r };
        // the hand takes hold at the middle of it
        let mid = Spot::limb(p.mid(), [0.0; 3]);
        let out = Vec3::new(p.side(), -0.1, if p.arm() { -0.5 } else { -0.8 });
        s.sees(0, h.t, Some(Spot::On(rig.arms[h.arm].tool, Vec3::ZERO)));
        s.point(h, Way::To(mid), 0.5);
        s.comes_near(h, &m, mid, out, 0.40);
        if s.dice.chance(0.5) { s.makes_sure(h, &m, mid, out); }
        s.grips(h, &m, mid);
        // and the other tool sees to the joint
        let joint = Spot::limb(p.root(), [0.0; 3]);
        let from = Vec3::new(p.side() * 0.55, 0.5, -0.65);
        let tool: &mut Hand = if j.option == 1 { &mut saw } else { &mut key };
        tool.t = tool.t.max(h.t - 0.9);
        s.point(tool, Way::To(joint), 0.5);
        s.comes_near(tool, &m, joint, from, 0.32);
        s.makes_sure(tool, &m, joint, from);
        if j.option == 1 { s.cuts(rig, tool, &m, joint, from, 0.10, 2.4); } else { let n = s.dice.int(3, 5) as usize; s.undoes(rig, tool, &m, joint, from, n, 0.075); }
        let (mut a, mut b) = (*tool, *h);
        s.meet(&mut [&mut a, &mut b]);
        s.home(&mut a, 0.7);
        *(if j.option == 1 { &mut saw } else { &mut key }) = a;
        // the eye comes to see it come off
        eye.t = eye.t.max(b.t - 0.7);
        s.point(&eye, Way::To(joint), 0.4);
        s.to(&mut eye, joint.off([p.side() * 0.18, 0.22, -0.46]), 0.6, Ease::Snap);
        // (what holds the wrist goes on holding it, though there will be nobody there: hands still measure from that)
        s.tears(rig, &mut b, &m, p, thing, if p.arm() { Vec3::new(p.side(), -0.4, -0.2) } else { Vec3::new(p.side() * 0.4, -1.0, -0.2) });
        if j.awake { s.say(b.t - 0.3, Voice::Victim, "limb"); }
        s.fight(0, b.t, 1.2, (j.fight * 0.75).max(0.15));
        // and it is laid out with the others
        let i = laid[!left as usize].min(1);
        laid[!left as usize] += 1;
        let lay = rig.at(match (left, i) { (true, 0) => "lay.l0", (true, _) => "lay.l1", (false, 0) => "lay.r0", _ => "lay.r1" });
        s.point(&b, Way::DOWN, 0.8);
        s.sets_down(&mut b, &m, thing, lay, Quat::from_rotation_y(s.dice.clone().range(-0.15, 0.15)) * Quat::from_rotation_z(p.side() * std::f32::consts::FRAC_PI_2), 0.45);
        s.home(&mut b, 0.9);
        *(if left { &mut l } else { &mut r }) = b;
        // it wipes its hands of it: the next one begins when the tool is back
        let gap = m.cruel * s.dice.range(0.2, 1.6);
        let t = b.t - 1.4 + gap;
        l.t = l.t.max(t);
        r.t = r.t.max(t);
    }
    // ---- a last look, and the tables go out to the belt
    let t = l.t.max(r.t).max(eye.t);
    eye.t = eye.t.max(t - 1.0);
    s.point(&eye, Way::To(Spot::Limb(J::Face, Vec3::ZERO)), 0.5);
    s.comes_near(&mut eye, &m, Spot::limb(J::Face, [0.0; 3]), Vec3::NEG_Z, 0.36);
    let look = 0.6 + j.cruel * 1.4;
    s.wait(&mut eye, look);
    s.cue(eye.t - 0.3, What::Dread(0.3));
    s.home(&mut eye, 1.0);
    let t = s.meet(&mut [&mut l, &mut r, &mut key, &mut saw, &mut eye]);
    for (n, x) in [("table.l", -1.0f32), ("table.r", 1.0)] { let _ = x; s.go(rig.bone(n), Dof::Z, t + 0.2, 1.4, 1.9, Ease::Oil); }
    s.fx(t + 0.2, 0.8, Fx::Steam, Spot::at([0.0, 0.5, 2.3]), [0.0, 1.0, 0.0], 0.8);
    s.sound(t + 0.2, "arm.mill.vent", Spot::at([0.0, 0.5, 2.0]), 0.6, 1.0);
    for i in 0..s.things() as u8 { let left = s.part_of(i, 1e9).is_some_and(|p| p.side() < 0.0); s.deed(t + 1.6, Deed::Out(i, if left { 2 } else { 1 })); }
    // ---- the posts let go, and the frame comes down again for what is left
    for w in [J::AnkleL, J::AnkleR, J::WristL, J::WristR] {
        if let Some(at) = s.pinned(0, w) { let t0 = t + s.dice.range(0.0, 0.25); s.pin(0, w, t0, 0.15, at, 0.0, Ease::Out); s.sound(t0, "arm.mill.unlatch", at, 0.4, 1.0); }
    }
    for b in ["ring", "collar"] { s.go(rig.bone(b), Dof::Z, t + 0.4, 1.3, -BACK, Ease::Oil); }
    let t = d.lowers(&mut s, t + 0.6, 1.7, dock::DROP);
    let t = d.takes_back(&mut s, rig, j, t + 0.1, 0.6);
    for b in ["ring", "collar"] { s.go(rig.bone(b), Dof::Z, t + 0.2, 1.0, 0.0, Ease::Oil); }
    d.goes(&mut s, t + 0.9);
    s.done()
}
