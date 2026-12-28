//! A light that somebody looks out of. Five claws in the pavement; a crook, thin as a finger, that does not move; and beside it, held by it, what does: a neck of black
//! vertebrae with one thick gut climbing it from the ground into her nape, and at the top seven leaves, hinged under her chin, that shut over her like a hand.
//!
//! What it has given her is that neck, and lids. The light is struck behind her skull, between two carbons: it falls out between the leaves, and through her eyes, which is where it
//! always seemed to come from. Whoever walks under it is lit from the front and never from behind: the leaf on their side sinks as they come, and then the next.
//! It is lit from her, and she may not close her eyes. And when somebody comes for her, it bows.

use super::throat::{self, Limb, Manner, Throat, OWN};
use super::*;
use crate::body::{Mask, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Cord, Join, Spot};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "lamp",
    name: "attended light",
    sort: Sort::Head,
    room: [0.75, 0.75, 3.56],
    options: throat::with_shared![
        Choice { id: "lit", name: "Light", about: "Something climbs the neck from the ground. It is lit from her.", takes: takes::HEAD },
        Choice { id: "dawn", name: "Out at dawn", about: "The leaves shut, one after another. It glows for a while.", takes: takes::HEAD },
        Choice { id: "pull", name: "Pull the chain", about: "She shuts her eyes for it.", takes: takes::HEAD },
        Choice { id: "after", name: "Look after somebody", about: "As far as the corner, and a pace further.", takes: takes::HEAD },
        Choice { id: "keys", name: "Look for something", about: "All of it on one place on the ground.", takes: takes::HEAD },
        Choice { id: "warn", name: "Warn", about: "Everything there is, once.", takes: takes::HEAD },
        Choice { id: "thief", name: "Unscrewed", about: "Nobody has told it to bow.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [1.9, 24.0, 4.0, 4.8],
};

/// Where the lantern sits on the neck, and where her neck ends above that.
const TOP: P3 = [0.0, 2.68, 0.0];
const SEAT: f32 = 0.1325;
/// The leaves: how many, how far from the middle they are hinged, and how high over the lantern's joint.
const LEAVES: usize = 7;
const HINGE: [f32; 2] = [0.130, 0.030];
/// Which way each of them looks, in degrees from the front towards her right; and how far it comes round to the front when all of them are shut.
const ROUND: [f32; LEAVES] = [38.0, 85.5, 132.0, 180.0, 228.0, 274.5, 322.0];
const COMES: [f32; LEAVES] = [25.0, 21.0, 12.0, 0.0, -12.0, -21.0, -25.0];
const LEAF: [&str; LEAVES] = ["lid0", "lid1", "lid2", "lid3", "lid4", "lid5", "lid6"];
const TIPS: [&str; LEAVES] = ["lid0a", "lid1a", "lid2a", "lid3a", "lid4a", "lid5a", "lid6a"];
/// How a leaf stands: about its hinge (outwards less than nought), about the joint half way up, and how much of the way round to the front it has come.
type Stands = [f32; 3];
/// Shut; and dead: shut by its own weight, and not quite.
const SHUT: Stands = [0.0, 0.0, 1.0];
/// Links in the neck.
const BONES: usize = 17;
/// The gut that climbs it: clips on these links of the neck, and so many links of its own from one to the next (one more in the last stretch, that ends in her nape).
const CLIPS: [usize; 3] = [3, 8, 13];
const GUT: [&str; 3] = ["gut0", "gut1", "gut2"];
const STRETCH: usize = 4;
/// Where it holds her when it has bowed: from where the lantern is otherwise, before whoever stands there; and how far it is tipped.
const BOW: P3 = [0.0, -1.31, -0.37];
const TIPPED: f32 = -24.0;

fn open(i: usize, k: f32) -> Stands {
    // (the two before her face go right down; the ones behind her stand up a little: it is there that the light is)
    let a = [-104.0, -66.0, -52.0, -46.0, -52.0, -66.0, -104.0][i];
    let b = [-4.0, -16.0, -20.0, -22.0, -20.0, -16.0, -4.0][i];
    [a * k, b * k, 1.0 - k]
}

/// Bowed: as far open as they go, and the two in front turned aside, for it is between them that she is given and taken.
fn offered(i: usize) -> Stands {
    let v = open(i, 1.08);
    if i == 0 || i == 6 { [-100.0, -10.0, -2.0] } else { v }
}

// ------------------------------------------------------------------------------------------------ how it is made

fn build(k: &mut Bench, s: &Spec) {
    let (black, worn) = (s.house == 1, s.variant == 1);
    let clean = throat::clean;
    let iron = clean(S::BLACK_IRON, if worn { 0.20 } else { 0.05 });
    let bone = if black { S::STEEL } else { S::BONE };
    let (out, inn) = (clean(S::PLATE_DARK, if worn { 0.22 } else { 0.06 }), if black { clean(S::STEEL, 0.0) } else { clean(S::ENAMEL, if worn { 0.14 } else { 0.03 }) });
    // ---- a root, and five claws that hold on to the pavement
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.110, 0.0], [0.145, 0.05], [0.115, 0.14], [0.090, 0.27], [0.112, 0.44], [0.088, 0.58], [0.064, 0.72], [0.074, 0.82], [0.058, 0.90]], 8, iron);
    k.ring([0.0; 3], 5, 0.0, |k, i| {
        let w = if i == 2 { 0.9 } else { 1.0 };
        k.gut(&[(Vec3::new(0.0, 0.62, -0.050), 0.020), (Vec3::new(0.0, 0.44, -0.105), 0.034), (Vec3::new(0.0, 0.27, -0.150 * w), 0.044), (Vec3::new(0.012, 0.185, -0.225 * w), 0.036), (Vec3::new(0.0, 0.075, -0.285 * w), 0.030), (Vec3::new(-0.006, 0.0, -0.350 * w), 0.007)], 6, iron);
        k.tube([-0.030, 0.185, -0.225 * w], [0.036, 0.185, -0.225 * w], 0.034, 6, bone);
    });
    k.cube([0.0, 0.50, -0.128], [0.13, 0.20, 0.05], clean(if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }, 0.06)).draw(F::Front, |t, _| {
        // (a number, and a hole to look into)
        for y in 1..3 { for x in 1..t.w - 1 { t.put(x, y, if (x + y) % 2 == 0 { [206, 196, 160, 255] } else { [38, 34, 30, 255] }); } }
        t.rect(1, t.h - 3, t.w - 2, 1, [14, 12, 12, 255]);
    });
    // ---- the crook: it holds on to the neck half way up, goes round behind the leaves, and over them
    let crook: [P3; 8] = [[0.040, 0.62, 0.060], [0.066, 1.10, 0.090], [0.070, 1.95, 0.096], [0.110, 2.42, 0.200], [0.176, 2.72, 0.372], [0.182, 3.14, 0.392], [0.140, 3.44, 0.290], [0.052, 3.545, 0.090]];
    let line: Vec<(Vec3, f32)> = crate::shapes::curve(&crook.map(Vec3::from), 2).into_iter().enumerate().map(|(i, p)| (p, 0.024 - 0.0006 * i as f32)).collect();
    k.gut(&line, 6, iron);
    for (y, z) in [(1.10, 0.090), (1.95, 0.096)] { k.tube([0.067, y - 0.03, z], [0.068, y + 0.03, z + 0.001], 0.036, 6, if black { S::STEEL } else { S::BRASS }); }
    // two fingers half way up, round the neck where it passes behind; they let it go when it bows
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part_r(["clasp0", "clasp1"][i], [0.068, 1.95 - 0.05 * i as f32, 0.100], [0.0; 3], |k| {
            k.gut(&[(Vec3::ZERO, 0.016), (Vec3::new(-0.050 + x * 0.082, 0.004, 0.060), 0.014), (Vec3::new(-0.066 + x * 0.088, 0.0, 0.130), 0.011), (Vec3::new(-0.066 + x * 0.030, -0.004, 0.190), 0.004)], 5, bone);
        });
    }
    // and a hook at the end of it, that the tips hang by
    k.part("hook", [0.040, 3.54, 0.070], |k| {
        k.gut(&[(Vec3::new(0.012, 0.0, 0.020), 0.018), (Vec3::new(-0.030, 0.012, -0.040), 0.016), (Vec3::new(-0.046, -0.022, -0.086), 0.013), (Vec3::new(-0.040, -0.066, -0.080), 0.009), (Vec3::new(-0.030, -0.078, -0.050), 0.003)], 5, bone);
    });
    // ---- the lantern: a cup of iron at the end of the neck, with seven hinges round it
    let top = k.bone("head", TOP);
    k.on(top, |k| {
        k.lathe([0.0, -0.075, 0.0], [0.0, 1.0, 0.0], &[[0.034, 0.0], [0.050, 0.03], [0.072, 0.052], [0.126, 0.088], [0.138, 0.104], [0.120, 0.118], [0.070, 0.112]], 9, iron);
        for i in 0..LEAVES { let (sn, c) = ROUND[i].to_radians().sin_cos(); k.beam([sn * 0.060, -0.045, -c * 0.060], [sn * 0.126, 0.022, -c * 0.126], 0.020, 0.014, if black { S::IRON } else { S::BRASS }); }
        throat::made(k, 0, [0.0, SEAT, 0.0], s.house, true, [false; 2]);
        for i in 0..LEAVES { leaf(k, i, out, inn, bone, worn && i == 4); }
        // ---- what burns: two carbons on a bent arm behind her, and the arc between them
        k.gut(&[(Vec3::new(0.055, 0.010, 0.105), 0.012), (Vec3::new(0.088, 0.110, 0.232), 0.011), (Vec3::new(0.086, 0.330, 0.292), 0.010), (Vec3::new(0.052, 0.560, 0.288), 0.010), (Vec3::new(0.004, 0.620, 0.268), 0.009)], 5, iron);
        k.gut(&[(Vec3::new(0.087, 0.130, 0.240), 0.010), (Vec3::new(0.040, 0.142, 0.262), 0.009), (Vec3::new(0.0, 0.165, 0.262), 0.012)], 5, iron);
        k.part("carbon.a", [0.0, 0.170, 0.262], |k| { k.tube([0.0, -0.02, 0.0], [0.0, 0.150, 0.0], 0.0115, 6, S::ROD); k.cone([0.0, 0.148, 0.0], [0.0, 0.180, 0.0], 0.0105, 0.004, 6, S::EMBER.lit(0.35)); });
        k.part("carbon.b", [0.0, 0.610, 0.262], |k| { k.tube([0.0, 0.02, 0.0], [0.0, -0.190, 0.0], 0.0115, 6, S::ROD); k.cone([0.0, -0.188, 0.0], [0.0, -0.222, 0.0], 0.0105, 0.004, 6, S::EMBER.lit(0.35)); });
        k.part("arc", [0.0, 0.370, 0.262], |k| {
            k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.006, 0.0], [0.024, 0.020], [0.026, 0.038], [0.006, 0.060]], 6, S::ARC);
            k.lamp([0.0, 0.0, 0.0], if black { [0.72, 0.88, 1.0] } else { [1.0, 0.86, 0.62] }, 7.0);
        });
        let shine = k.bone("shine", [0.0, 0.40, -0.44]);
        k.on(shine, |k| k.lamp([0.0; 3], if black { [0.70, 0.86, 1.0] } else { [1.0, 0.86, 0.62] }, 5.5));
        // ---- a chain for whoever may pull it
        let r = k.part("ring", [0.222, -1.16, 0.010], |k| { let c = Vec3::ZERO; let n = 8; for i in 0..n { let a = |i: usize| i as f32 / n as f32 * TAU; let p = |i: usize| c + Vec3::new(a(i).cos() * 0.030, a(i).sin() * 0.030 - 0.030, 0.0); k.beam(p(i).into(), p(i + 1).into(), 0.009, 0.009, S::BRASS); } });
        let _ = r;
    });
    let ring = k.bones.iter().position(|b| b.name == "ring").expect("made just now") as Id;
    k.on(top, |k| { k.tube([0.128, -0.004, 0.006], [0.224, -0.010, 0.010], 0.008, 5, iron); });
    k.cable("pull", (top, [0.222, -0.008, 0.010]), (ring, [0.0, 0.0, 0.0]), 1.155, 0.0042, S::STEEL);
    // ---- the neck: vertebra on vertebra, with something wet between them
    let one = throat::vertebra(k, if black { S::PLATE_DARK } else { iron });
    let l = 1.830 / BONES as f32;
    let wide = |i: usize| 0.142 - 0.056 * i as f32 / BONES as f32;
    let neck: Vec<Id> = (0..BONES).map(|i| {
        let b = k.free_bone(format!("neck.{i}"));
        let w = wide(i);
        k.on(b, |k| { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, l * 0.86, w), Quat::from_rotation_y(PI), Vec3::ZERO)); k.skin(&[Bench::round(Vec3::Y * -l * 0.62, Vec3::Y, w * 0.30, 5), Bench::round(Vec3::Y * l * 0.62, Vec3::Y, w * 0.30, 5)], [false, false], S::SINEW_DARK); });
        b
    }).collect();
    k.joins.push(Join::Cord(Cord { links: neck.clone(), a: (0, Vec3::new(0.0, 0.875, 0.0), Vec3::Y), b: (top, Vec3::new(0.0, -0.055, 0.012), Vec3::new(0.0, -0.74, 0.67)), long: 1.830, stiff: 1.0, hang: 0.0, chain: false, live: 0.003 }));
    // ---- and one thick gut, that climbs it from the ground into her nape, between the spurs and the wings; here and there a clip holds it. (So it goes wherever the neck goes, and
    // none of it is ever thrown about.)
    k.gut(&[(Vec3::new(-0.030, 0.50, 0.070), 0.040), (Vec3::new(-0.060, 0.56, 0.120), 0.046), (Vec3::new(-0.062, 0.64, 0.130), 0.042)], 6, iron);
    let seat = k.bones.iter().position(|b| b.name == "seat0").expect("made just now") as Id;
    let end = k.on(seat, |k| throat::port(k, 0, 0, 0.030, S::STEEL));
    let mut from = (0, [-0.062, 0.63, 0.130], [0.0, 1.0, -0.12]);
    for (n, i) in CLIPS.into_iter().enumerate() {
        let w = wide(i);
        // (a link of it has its back at -z)
        let (b, at) = (neck[i], [w * 0.55, 0.0, -w * 0.70]);
        throat::gut(k, GUT[n], from, (b, at, [0.0, -1.0, 0.0]), [0.645, 0.560, 0.560][n], 0.036, STRETCH, 0.55, S::HOSE);
        k.on(b, |k| { k.tube([at[0], -0.020, at[2]], [at[0], 0.020, at[2]], 0.044, 7, bone); k.beam([0.0, 0.0, -0.02], [at[0] * 0.9, 0.0, at[2] * 0.9], 0.030, 0.022, bone); });
        from = (b, at, [0.0, 1.0, 0.0]);
    }
    throat::gut(k, "tip0.lead0", from, (end, [0.0, 0.0, 0.034], [-0.42, -0.62, 0.66]), 0.66, 0.036, STRETCH + 1, 0.55, S::HOSE);
    if worn {
        // (it has been mended with whatever there was)
        k.tube([0.067, 1.36, 0.090], [0.069, 1.50, 0.093], 0.040, 6, S::WEBBING);
        k.sheet([-0.09, 0.98, -0.066], [0.17, 0.02, 0.0], [0.01, -0.22, -0.025], S::HIDE.lit(1.3));
    }
    k.block([0.0; 3], [0.36, 1.0, 0.36]);
}
/// One leaf, in two halves, made shut and looking the way it stands when it is open: plate outside with a rib of bone on it, pale and hollow within.
fn leaf(k: &mut Bench, i: usize, out: Stuff, inn: Stuff, bone: Stuff, torn: bool) {
    let (sn, c) = ROUND[i].to_radians().sin_cos();
    // up, away from her, and half as wide as it is there
    const LOW: [[f32; 3]; 4] = [[0.0, 0.004, 0.034], [0.105, 0.128, 0.074], [0.240, 0.196, 0.112], [0.375, 0.208, 0.122]];
    const HIGH: [[f32; 3]; 4] = [[-0.004, 0.004, 0.120], [0.140, -0.016, 0.106], [0.262, -0.086, 0.070], [0.330, -0.166, 0.020]];
    let half = |k: &mut Bench, rows: &[[f32; 3]]| {
        // a ridge outside, a hollow within, and one edge for both: four faces to a stretch
        for w in rows.windows(2) {
            let p = |r: &[f32; 3], x: f32, off: f32| Vec3::new(x * r[2], r[0], -(r[1] + off));
            for s in [-1.0f32, 1.0] {
                let (a, b) = (p(&w[0], s, -0.018), p(&w[1], s, -0.018));
                k.quad([p(&w[1], 0.0, 0.016), p(&w[0], 0.0, 0.016), a, b], Some(Vec3::new(s * 0.4, 0.0, -1.0)), out);
                k.quad([p(&w[1], 0.0, 0.004), p(&w[0], 0.0, 0.004), a, b], Some(Vec3::new(-s * 0.4, 0.0, 1.0)), inn);
            }
        }
        let rib: Vec<(Vec3, f32)> = rows.iter().enumerate().map(|(j, r)| (Vec3::new(0.0, r[0], -(r[1] + 0.018)), 0.013 - 0.0014 * j as f32)).collect();
        k.gut(&rib, 4, bone);
    };
    k.part_r(LEAF[i], [sn * HINGE[0], HINGE[1], -c * HINGE[0]], [0.0, -ROUND[i], 0.0], |k| {
        k.tube([-0.032, 0.0, 0.0], [0.032, 0.0, 0.0], 0.015, 6, S::STEEL);
        half(k, &LOW);
        k.part(TIPS[i], [0.0, LOW[3][0], -LOW[3][1]], |k| {
            if torn {
                // (somebody has been at it: a rag where the rest of it was)
                k.quad([Vec3::new(-0.10, 0.02, 0.0), Vec3::new(-0.11, -0.13, -0.03), Vec3::new(0.08, -0.17, -0.02), Vec3::new(0.10, 0.02, 0.0)], None, S::HIDE.lit(1.2));
                k.tube([-0.118, 0.0, -0.004], [0.118, 0.0, -0.004], 0.010, 5, S::STEEL);
                return;
            }
            k.tube([-0.118, 0.0, -0.004], [0.118, 0.0, -0.004], 0.0085, 5, S::STEEL);
            half(k, &HIGH);
            // it ends in a claw
            k.gut(&[(Vec3::new(0.0, 0.322, 0.152), 0.012), (Vec3::new(0.0, 0.360, 0.196), 0.009), (Vec3::new(0.0, 0.352, 0.246), 0.002)], 4, bone);
        });
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// The parts it moves.
struct Parts { gut: Id, top: Id, leaf: [Id; LEAVES], tip: [Id; LEAVES], arc: Id, shine: Id, carbons: [Id; 2], hook: Id, clasp: [Id; 2], ring: Id }
fn parts(rig: &Rig) -> Parts {
    Parts { gut: rig.bone("gut0.0"), top: rig.bone("head"), leaf: LEAF.map(|b| rig.bone(b)), tip: TIPS.map(|b| rig.bone(b)), arc: rig.bone("arc"), shine: rig.bone("shine"), carbons: [rig.bone("carbon.a"), rig.bone("carbon.b")], hook: rig.bone("hook"), clasp: [rig.bone("clasp0"), rig.bone("clasp1")], ring: rig.bone("ring") }
}
fn lamp_of(rig: &Rig, b: Id) -> usize {
    rig.lamps.iter().position(|l| l.bone == b).expect("it has a lamp on it")
}
fn soft(x: f32) -> f32 {
    throat::soft(x)
}
/// How a leaf hangs that nobody holds: a little open, and each otherwise.
fn dead(i: usize, seed: u64) -> Stands {
    let r = |k: u64| (mix(seed ^ (i as u64 * 31 + k)) >> 40) as f32 / 16_777_216.0;
    [-4.0 - 13.0 * r(1), -3.0 + 8.0 * r(2), 0.55 + 0.35 * r(3)]
}
/// Is it bowed, with nobody in it? For a minute; then it goes up again, and shuts.
fn bowed(now: &Now) -> f32 {
    if now.heads[0].there { 0.0 } else if now.clocks.empty >= 0.0 { 1.0 - soft((now.clocks.empty - 60.0) / 4.5) } else { 0.0 }
}
/// Which slit she looks through by day: before her left eye or her right.
fn slit(seed: u32) -> f32 {
    if mix(seed as u64 ^ 0x51) & 1 == 0 { 1.0 } else { -1.0 }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, now: &Now) {
    throat::alive(rig, p, now, 0);
    let q = parts(rig);
    // (what beats in her nape comes up from the ground)
    let (oil, below) = (throat::Oil::of(now, 0), CLIPS.len() * STRETCH);
    for i in 0..below { let v = 1.0 + 0.30 * oil.at((i as f32 - below as f32) * 0.035); p.grow[q.gut as usize + i] *= Vec3::new(v, 1.0, v); }
    let m = &now.heads[0];
    let (c, seed) = (throat::clock(now), now.seed as u64);
    let gone = throat::empty(now, 0);
    let awake = m.awake();
    let lit = if awake { soft(now.state) } else { 0.0 };
    let (near, stare) = (since(now.clocks.near, 1.1, 2.2), since(now.clocks.stare, 0.8, 1.6));
    let (fear, quiet) = (soft((m.fear - 0.45) / 0.2), soft((m.mute - 0.62) / 0.16));
    let bow = bowed(now);
    // ---- where whoever is nearest stands, seen from the lamp: degrees from its front towards her right
    let at = now.eyes.map(|e| (e.x.atan2(-e.z).to_degrees(), e.x.hypot(e.z), e.y)).filter(|a| a.1 < 9.5);
    // (afraid, the light jumps from shadow to shadow, and nobody is there)
    let jumps = { let every = 1.3; let i = (c / every).floor(); let u = soft((c / every - i) / 0.16); let a = |i: f32| (mix(seed ^ i as i64 as u64) % 360) as f32; (a(i - 1.0), a(i), u) };
    for i in 0..LEAVES {
        let s = seed ^ (i as u64 + 3) * 0x9E37;
        let day = {
            // shut, but for a slit before one eye; whoever comes near is let in to be looked at
            let mut v = SHUT;
            let front = match i { 0 => 1.0, 6 => -1.0, _ => 0.0f32 };
            if front != 0.0 {
                let mine = front == slit(now.seed);
                let part = (near * 0.62).max(stare) * (1.0 - 0.7 * quiet);
                v = [-3.0 - 74.0 * part, 0.0 - 6.0 * part, if mine { 0.62 } else { 0.98 } * (1.0 - part)];
            } else {
                v[0] -= 7.0 * near + 9.0 * stare * if i == 1 || i == 5 { 1.6 } else { 0.4 };
                v[2] -= 0.25 * stare;
            }
            v[0] += stir(c * 0.21, s) * 0.8;
            v
        };
        let night = {
            let mut v = open(i, 1.0 - 0.45 * fear);
            // the leaf on their side sinks as they come, and then the next
            let sinks = |to: f32| { let d = ((ROUND[i] - to + 540.0).rem_euclid(360.0) - 180.0).to_radians(); d.cos().max(0.0).powi(2) };
            if let Some((a, far, _)) = at { v[0] -= 15.0 * sinks(a) * soft((9.5 - far) / 3.0) * soft((far - 0.3) / 0.8) * (1.0 - quiet) * (1.0 - fear); }
            if fear > 0.0 { v[0] -= 30.0 * fear * (sinks(jumps.0) * (1.0 - jumps.2) + sinks(jumps.1) * jumps.2); }
            // rain: they shut over the crown, and only there
            v[1] += now.clocks.rain * [10.0, 46.0, 62.0, 70.0, 62.0, 46.0, 10.0][i];
            v[0] += now.clocks.rain * [0.0, 8.0, 16.0, 18.0, 16.0, 8.0, 0.0][i];
            v[0] += stir(c * 0.26, s ^ 9) * 2.0 * (1.0 - quiet);
            v[1] += stir(c * 0.31, s ^ 5) * 2.4 * (1.0 - quiet);
            v
        };
        let limp: Stands = { let d = dead(i, seed); let h = offered(i); let hang = [stir(c * 0.3, s) * 2.0, 6.0, 0.0]; std::array::from_fn(|k| d[k] + (h[k] + hang[k] - d[k]) * bow) };
        let alive: Stands = std::array::from_fn(|k| day[k] + (night[k] - day[k]) * lit);
        let off: Stands = dead(i, seed);
        let v: Stands = std::array::from_fn(|k| { let v = if awake { alive[k] } else { off[k] }; v + (limp[k] - v) * gone });
        stands(p, &q, i, v);
    }
    // ---- the neck: it sways a little, hangs a little when she has gone quiet, and comes towards whoever looks at her
    let sway = Vec3::new(stir(c * 0.33, seed ^ 1), 0.0, stir(c * 0.29, seed ^ 2)) * 0.020 * if awake { 1.0 - 0.8 * quiet } else { 0.15 };
    let turned = Quat::from_rotation_y((-at.map_or(0.0, |a| a.0).clamp(-80.0, 80.0) * near).to_radians()) * Vec3::from(BOW);
    let to = now.eyes.map_or(Vec3::ZERO, |e| Vec3::new(e.x, 0.0, e.z).normalize_or(Vec3::ZERO));
    p.slide(q.top, sway * (1.0 - bow) + (to * 0.040 * stare - Vec3::Y * (0.020 * stare + 0.022 * quiet)) * if awake { 1.0 } else { 0.0 } + turned * bow);
    p.turn(q.top, Vec3::X, -3.0 * stare * if awake { 1.0 } else { 0.0 } + TIPPED * bow);
    // (bowed, and with nobody in it, it goes after whoever is near)
    let after = Quat::from_rotation_y((-at.map_or(0.0, |a| a.0).clamp(-80.0, 80.0) * near * bow).to_radians());
    p.turn[q.top as usize] = after * p.turn[q.top as usize];
    if fear > 0.0 && awake { p.slide(q.top, Vec3::new(stir(c * 14.0, seed ^ 43), 0.0, stir(c * 13.0, seed ^ 47)) * 0.0022 * fear); }
    // ---- whatever holds it lets it go when it bows
    for (i, b) in q.clasp.into_iter().enumerate() { p.turn(b, Vec3::Y, [-58.0, 58.0][i] * bow); }
    p.turn(q.hook, Vec3::Z, 46.0 * bow.max(lit));
    p.turn(q.ring, Vec3::Z, stir(c * 0.8, seed ^ 5) * 9.0);
    // ---- the light: it goes down by a third for whoever wants to see who it is. A carbon burns unsteadily
    let flutter = 0.94 + 0.06 * stir(c * 7.0, seed ^ 71) - 0.35 * soft((stir(c * 0.7, seed ^ 73) - 0.86) * 9.0);
    let burns = lit * (1.0 - 0.34 * stare) * flutter * (1.0 + 0.12 * fear * stir(c * 9.0, seed ^ 75));
    p.lamp[lamp_of(rig, q.arc)] *= burns;
    p.lamp[lamp_of(rig, q.shine)] *= burns * (1.0 - 0.3 * stare);
    // (what does not burn is not there)
    if burns < 0.03 { p.grow[q.arc as usize] *= GONE; }
}
fn stands(p: &mut Pose, q: &Parts, i: usize, v: Stands) {
    p.turn(q.leaf[i], Vec3::X, v[0]);
    p.turn(q.leaf[i], Vec3::Y, COMES[i] * v[2]);
    p.turn(q.tip[i], Vec3::X, v[1]);
}
/// It is lit from her: amber behind the eyes, and she may not close them.
pub fn face(now: &Now) -> Mask {
    let m = &now.heads[0];
    if !m.awake() || now.state < 0.05 { return Mask::default(); }
    let k = soft(now.state);
    Mask { power: Some(1.0 + 0.75 * k * (1.0 - 0.4 * since(now.clocks.stare, 0.8, 1.6))), lid: [Some(1.0); 2], ..Default::default() }
}

// ------------------------------------------------------------------------------------------------ what it is asked

/// Her neck, and seven lids.
struct Neck { seed: u64 }
/// A leaf goes to where it stands like that. If it has not been touched yet it is taken up from however it stood ([`Score::over_from`]).
fn leaf_goes(s: &mut Score, q: &Parts, i: usize, t: f32, long: f32, v: Stands, e: Ease) -> f32 {
    s.over_from(q.leaf[i], t, long);
    s.over_from(q.tip[i], t, long * 1.1);
    s.go(q.leaf[i], Dof::RX, t, long, v[0], e);
    s.go(q.leaf[i], Dof::RY, t, long, COMES[i] * v[2], if matches!(e, Ease::Hit) { Ease::Out } else { e });
    s.go(q.tip[i], Dof::RX, t + long * 0.15, long * 0.95, v[1], if matches!(e, Ease::Notch(_)) { Ease::Soft } else { e });
    t + long * 1.1
}
fn leaf_at(s: &Score, q: &Parts, i: usize, t: f32) -> Stands {
    [s.now(q.leaf[i], Dof::RX, t), s.now(q.tip[i], Dof::RX, t), if COMES[i] == 0.0 { 0.0 } else { s.now(q.leaf[i], Dof::RY, t) / COMES[i] }]
}
/// All of them are the score's from the first, and stand like that until it says otherwise.
fn all_stand(s: &mut Score, q: &Parts, how: impl Fn(usize) -> Stands) {
    for i in 0..LEAVES {
        let v = how(i);
        s.over_from(q.leaf[i], 0.0, 0.25);
        s.over_from(q.tip[i], 0.0, 0.25);
        s.set(q.leaf[i], Dof::RX, v[0]);
        s.set(q.leaf[i], Dof::RY, COMES[i] * v[2]);
        s.set(q.tip[i], Dof::RX, v[1]);
    }
}
/// In which order they go: from the one that looks at that place outwards; or anyhow.
fn order(d: &mut Dice, from: Option<Vec3>) -> [usize; LEAVES] {
    let mut v: [usize; LEAVES] = std::array::from_fn(|i| i);
    match from {
        Some(p) => { let a = p.x.atan2(-p.z).to_degrees(); let far = |i: usize| ((ROUND[i] - a + 540.0).rem_euclid(360.0) - 180.0).abs(); v.sort_by(|x, y| far(*x).total_cmp(&far(*y))); if d.chance(0.4) { v.swap(1, 2); } if d.chance(0.3) { v.swap(4, 5); } }
        None => d.shuffle(&mut v),
    }
    v
}
/// Is she only seen to, or wiped, and stays in it?
fn seen_to(j: &Job) -> bool {
    matches!(MAKE.options[j.option as usize].id, "mend" | "wiped")
}
/// To which side whoever stands there stands: degrees about the upright, for a neck that bows to them.
fn side(j: &Job) -> f32 {
    if j.at.x.hypot(j.at.z) < 0.25 { 0.0 } else { -(j.at.x.atan2(-j.at.z)).to_degrees().clamp(-80.0, 80.0) }
}
impl Limb for Neck {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let q = parts(rig);
        // (as it is when it begins it has it by itself)
        if t <= 0.0 && long <= 0.0 { return t; }
        let mut d = s.dice.fork("lies");
        let v = order(&mut d, None);
        let to = |i: usize| if life > 0.5 { SHUT } else { dead(i, self.seed) };
        let e = if life > 0.5 { Ease::Soft } else { Ease::In };
        for (n, i) in v.into_iter().enumerate() { let w = long * d.range(0.0, 0.5) * (n as f32 / 6.0); leaf_goes(s, &q, i, t + w, (long - w).max(0.12), to(i), e); }
        if life < 0.5 { self.dims(s, rig, t, long * 0.4, 0.0); }
        t + long
    }
    /// One of them opens by a hand, lets a little light out, and falls to again.
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let q = parts(rig);
        let mut d = s.dice.fork("tries");
        for (n, i) in [[0usize, 2, 5], [6, 4, 1], [3, 1, 5], [0, 6, 3]][i % 4].into_iter().enumerate() {
            let a = t + 0.07 * n as f32;
            let was = leaf_at(s, &q, i, a);
            let by = d.range(16.0, 30.0);
            leaf_goes(s, &q, i, a, 0.17, [was[0] - by, was[1] - by * 0.3, was[2]], Ease::Out);
            leaf_goes(s, &q, i, a + 0.24, d.range(0.22, 0.36), was, Ease::Hit);
            s.sound(a + 0.5, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.4, d.range(0.9, 1.2));
        }
        // and the arc catches, and goes out
        let l = lamp_of(rig, q.arc);
        s.lamp_from(l, t, 0.02);
        s.lamp(l, t - 0.02, 0.01, 0.0);
        self.strikes(s, rig, t + 0.12, 0.55, 0.10);
        t + 0.62
    }
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.bone("lid6"), Vec3::new(0.0, 0.30, -0.25))
    }
    /// It bows: out of its hook and its fingers, down before whoever stands there, and opens all seven.
    fn comes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let q = parts(rig);
        let mut d = s.dice.fork("comes");
        let long = d.range(1.45, 1.95);
        // (to be seen to, or wiped, nobody has to have her in their hands: it comes down more to one side or the other, lower or not so low, and holds her a little askew)
        let loose = if seen_to(j) { 1.0 } else { 0.0 };
        let by = Vec3::new(d.range(-0.17, 0.17), d.range(-0.09, 0.14), d.range(-0.05, 0.05)) * loose;
        let (turn, askew, tips) = (d.range(-14.0, 14.0) * loose, d.range(-9.0, 9.0) * loose, d.range(-6.0, 9.0) * loose);
        let yaw = Quat::from_rotation_y(side(j).to_radians());
        let to = yaw * (Vec3::from(BOW) + by);
        self.lets_go(s, &q, t, true);
        // (it may stand bowed already: then it goes on from there)
        s.over_from(q.top, t, long);
        for (k, v) in [(Dof::X, to.x), (Dof::Y, to.y), (Dof::Z, to.z), (Dof::RX, TIPPED + tips), (Dof::RY, side(j) + turn), (Dof::RZ, askew)] { s.set(q.top, k, v); }
        // it goes down a little too far, and comes up to meet them
        let e = s.go(q.top, Dof::Y, t + long * 0.72, long * 0.28, to.y - 0.05, Ease::Soft);
        s.go(q.top, Dof::Y, e, 0.35, to.y, Ease::Soft);
        s.hum_to(t, long, "arm.on.mill.head.cord", Spot::On(q.top, Vec3::ZERO), [0.2, 0.45], [0.8, 1.1]);
        for i in 0..5 { s.sound(t + long * (0.2 + 0.16 * i as f32), "arm.mill.head.knuckle", Spot::On(q.top, Vec3::NEG_Y * 0.4), 0.22, 0.8 + 0.06 * i as f32); }
        let v = order(&mut d, None);
        for (n, i) in v.into_iter().enumerate() {
            let a = t + long * 0.42 + 0.07 * n as f32;
            // (the two in front stay out of the way of whoever has her in their hands)
            let w = if loose > 0.0 { 1.0 } else if i == 0 || i == 6 { 0.0 } else { 0.6 };
            let v = offered(i);
            leaf_goes(s, &q, i, a, d.range(0.55, 0.85), [v[0] + d.range(-10.0, 10.0) * w, v[1] + d.range(-9.0, 9.0) * w, v[2]], *d.pick(&[Ease::Soft, Ease::Snap, Ease::Stalk]));
        }
        t + long * 0.94
    }
    /// And up again, when she has been seen to, or wiped. (Put in, she is on her way already: `fastens`. Taken out, it stays as it is for a while.)
    fn goes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        if seen_to(j) { self.climbs(s, rig, t) } else { t }
    }
    /// As soon as the plug is home it climbs, and shuts round her as she goes: there is nobody in the eyes yet.
    fn fastens(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> f32 {
        self.climbs(s, rig, t - 0.55)
    }
    /// She has been pulled out of it. It is thrown after her, and swings back. Then it goes down, for there is nobody who would hold it up; or it stretches after her, as far as it goes;
    /// or all seven shut, on nothing, and it is a while before they know.
    fn bereft(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let q = parts(rig);
        let mut d = s.dice.fork("bereft");
        let way = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
        self.dims(s, rig, t, 0.10, 0.0);
        self.lets_go(s, &q, t + 0.05, true);
        s.over_from(q.top, 0.0, 0.03);
        for (k, v) in [(Dof::X, way.x * 0.20), (Dof::Y, -0.04), (Dof::Z, way.z * 0.20), (Dof::RX, 16.0 * way.z), (Dof::RZ, -14.0 * way.x)] {
            let e = s.go(q.top, k, t, 0.13, v, Ease::Out);
            let e = s.go(q.top, k, e, 0.42, -v * 0.35, Ease::Soft);
            s.go(q.top, k, e, 0.40, 0.0, Ease::Soft);
        }
        for i in 0..LEAVES { let a = t + d.range(0.0, 0.05); leaf_goes(s, &q, i, a, 0.13, [open(i, 1.25)[0] - d.range(0.0, 16.0), -26.0, 0.0], Ease::Out); }
        let t0 = match d.below(3) {
            0 => t + d.range(1.0, 1.4),
            1 => {
                // after her; and a little further, though there is no more of it
                let (a, w) = (t + 1.0, d.range(0.8, 1.2));
                let far = d.range(0.34, 0.48);
                for (k, v) in [(Dof::X, way.x * far), (Dof::Y, -0.26), (Dof::Z, way.z * far), (Dof::RX, 30.0 * way.z), (Dof::RZ, -30.0 * way.x)] { s.go(q.top, k, a, w, v, Ease::Stalk); }
                s.hum_to(a, w, "arm.on.mill.head.cord", Spot::On(q.top, Vec3::ZERO), [0.25, 0.4], [0.9, 1.2]);
                for i in 0..LEAVES { let v = open(i, 0.72); leaf_goes(s, &q, i, a + d.range(0.0, 0.3), w, [v[0] - 10.0, v[1] + 12.0, 0.2], Ease::Soft); }
                let more = d.range(0.6, 1.1);
                for (k, v) in [(Dof::X, way.x * (far + 0.09)), (Dof::Z, way.z * (far + 0.09))] { s.go(q.top, k, a + w + 0.1, more, v, Ease::Stalk); }
                a + w + 0.1 + more + d.range(0.1, 0.4)
            }
            _ => {
                let a = t + d.range(0.30, 0.50);
                for i in 0..LEAVES { let e = leaf_goes(s, &q, i, a + d.range(0.0, 0.05), 0.16, SHUT, Ease::Hit); if i % 2 == 0 { s.sound(e - 0.03, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.7, d.range(0.8, 1.0)); } }
                s.cue(a + 0.17, What::Jolt(0.04));
                // (and once more, tighter)
                let b = a + d.range(0.6, 0.9);
                for i in 0..LEAVES { leaf_goes(s, &q, i, b, 0.10, [5.0, 4.0, 1.0], Ease::Hit); leaf_goes(s, &q, i, b + 0.2, 0.5, SHUT, Ease::Soft); }
                b + d.range(0.9, 1.4)
            }
        };
        let long = d.range(1.7, 2.4);
        for (k, v) in [(Dof::X, BOW[0]), (Dof::Y, BOW[1]), (Dof::Z, BOW[2]), (Dof::RX, TIPPED), (Dof::RZ, 0.0)] { s.go(q.top, k, t0, long, v, Ease::Soft); }
        for i in 0..LEAVES { let a = t0 + d.range(0.0, 0.5); leaf_goes(s, &q, i, a, long * 0.7, offered(i), Ease::Soft); }
        t0 + long + 0.3
    }
}
impl Neck {
    /// Up from where it has bowed, shutting round her on the way.
    fn climbs(&self, s: &mut Score, rig: &Rig, t0: f32) -> f32 {
        let q = parts(rig);
        let mut d = s.dice.fork("up");
        let long = d.range(1.5, 1.95);
        for k in [Dof::X, Dof::Z, Dof::RX, Dof::RY, Dof::RZ] { s.go(q.top, k, t0, long * 0.92, 0.0, Ease::Soft); }
        s.go(q.top, Dof::Y, t0, long, 0.0, Ease::Soft);
        s.hum_to(t0, long, "arm.on.mill.head.cord", Spot::On(q.top, Vec3::ZERO), [0.45, 0.2], [1.1, 0.8]);
        let v = order(&mut d, None);
        for (n, i) in v.into_iter().enumerate() { let to = [-5.0 - d.range(0.0, 9.0), 0.0, 0.8]; leaf_goes(s, &q, i, t0 + 0.35 + (long - 0.75) * n as f32 / 7.0, d.range(0.42, 0.7), to, *d.pick(&[Ease::Soft, Ease::Oil, Ease::Stalk])); }
        self.lets_go(s, &q, t0 + long - 0.25, false);
        s.sound(t0 + long, "arm.mill.head.ring", Spot::On(q.clasp[0], Vec3::ZERO), 0.4, 0.8);
        s.cue(t0 + long, What::Jolt(0.02));
        t0 + long
    }
    /// The fingers half way up, and the hook at the end of the crook.
    fn lets_go(&self, s: &mut Score, q: &Parts, t: f32, open: bool) {
        for (i, b) in q.clasp.into_iter().enumerate() { s.over_from(b, t, 0.2); s.go(b, Dof::RY, t + 0.06 * i as f32, 0.22, if open { [-58.0, 58.0][i] } else { 0.0 }, if open { Ease::Out } else { Ease::Hit }); }
        s.over_from(q.hook, t, 0.2);
        s.go(q.hook, Dof::RZ, t, 0.25, if open { 46.0 } else { 0.0 }, Ease::Snap);
        s.sound(t, if open { "arm.mill.unlatch" } else { "arm.mill.latch" }, Spot::On(q.clasp[0], Vec3::ZERO), 0.35, 1.3);
    }
    /// The light goes to so much, within so long; both lamps of it.
    fn dims(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, to: f32) {
        let q = parts(rig);
        for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp_from(l, t, long.max(0.05)); s.lamp(l, t, long, to); }
    }
    /// The carbons touch, part, and there is a spark that does not hold.
    fn strikes(&self, s: &mut Score, rig: &Rig, t: f32, bright: f32, long: f32) {
        let q = parts(rig);
        s.over_from(q.arc, t - 0.02, 0.02);
        s.go(q.carbons[0], Dof::Y, t - 0.10, 0.09, 0.032, Ease::Hit);
        s.go(q.carbons[1], Dof::Y, t - 0.10, 0.09, -0.032, Ease::Hit);
        s.go(q.carbons[0], Dof::Y, t, 0.10, 0.0, Ease::Out);
        s.go(q.carbons[1], Dof::Y, t, 0.10, 0.0, Ease::Out);
        for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp_from(l, t - 0.04, 0.02); s.lamp(l, t, 0.02, bright); s.lamp(l, t + 0.03, long, 0.0); }
        s.fx(t, 0.10, Fx::Crackle, Spot::On(q.arc, Vec3::ZERO), [0.0, -0.3, 1.0], 0.8);
        s.sound(t, "arm.mill.head.carbon", Spot::On(q.arc, Vec3::ZERO), 0.5, s.dice.clone().range(0.9, 1.2));
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let neck = Neck { seed: j.seed };
    if throat::shared(&mut s, rig, spec, j, &neck) { return s.done(); }
    let (q, c) = (parts(rig), Throat::of(rig, 0));
    let m = Manner::of(&throat::mind(j));
    let mut d = s.dice.fork("own");
    s.fight(0, 0.0, 0.1, if throat::awake(j) { 0.4 } else { 0.0 });
    match MAKE.options[j.option.max(OWN) as usize].id {
        "lit" => lit(&mut s, rig, &q, &c, &neck, &m, &mut d, j),
        "dawn" => dawn(&mut s, rig, &q, &neck, &m, &mut d),
        "pull" => pull(&mut s, rig, &q, &neck, &m, &mut d),
        "after" => after(&mut s, rig, &q, &c, &m, &mut d, j),
        "keys" => keys(&mut s, rig, &q, &c, &m, &mut d, j),
        "warn" => warn(&mut s, rig, &q, &neck, &mut d),
        _ => thief(&mut s, rig, &q, &c, &neck, &mut d, j),
    }
    s.done()
}

/// Something climbs the gut from the ground; the carbons touch, and part; the eyes go amber, and white; and the leaves come down one by one, first where somebody stands.
#[allow(clippy::too_many_arguments)]
fn lit(s: &mut Score, rig: &Rig, q: &Parts, c: &Throat, neck: &Neck, m: &Manner, d: &mut Dice, j: &Job) {
    let k = d.range(0.86, 1.18) / m.pace.clamp(0.8, 1.2);
    neck.dims(s, rig, 0.0, 0.0, 0.0);
    s.over_from(q.arc, 0.0, 0.05);
    s.set(q.arc, Dof::Size, -1.0);
    // ---- it comes from below. She knows what it is, and looks straight ahead
    let climbs = 0.95 * k;
    throat::swells(s, q.gut, CLIPS.len() * STRETCH + STRETCH + 1, 0.05, climbs, 0.85, false);
    if let Some((l, n)) = c.lead[1] { throat::swells(s, l, n, climbs * 0.75, climbs * 0.4, 0.6, false); }
    // (all of them are shut, and will not stir before they are let go)
    all_stand(s, q, |_| SHUT);
    s.hum_to(0.05, climbs + 0.3, "arm.on.mill.head.gut", Spot::On(q.top, Vec3::NEG_Y * 1.2), [0.08, 0.20], [0.7, 1.3]);
    s.eyes(0, climbs * 0.55, Some(Spot::On(c.seat, Vec3::new(0.0, 0.22, -4.0))));
    for e in 0..2 { s.lid(0, e, climbs * 0.7, 0.02, Some(1.0)); s.lid(0, e, climbs * 0.8, 0.25, Some(1.2)); }
    // ---- one to three strikes
    let mut t = climbs + 0.10;
    for _ in 1..d.int(1, 3) { neck.strikes(s, rig, t, d.range(0.4, 0.8), d.range(0.08, 0.16)); s.power(0, t, 0.02, Some(1.4)); s.power(0, t + 0.10, 0.10, Some(1.0)); t += d.range(0.20, 0.34) * k; }
    neck.strikes(s, rig, t, 1.0, 0.05);
    let on = t.max(1.35 * k);
    for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, t + 0.05, 0.02, 0.45); s.lamp(l, on, 0.35, 1.0); }
    s.go(q.arc, Dof::Size, t, 0.03, 0.0, Ease::Out);
    s.power(0, t, 0.0, Some(1.0));
    s.power(0, t + 0.02, 0.30, Some(1.35));
    s.power(0, on, 0.45, Some(2.0));
    s.power(0, on + 0.8, 0.5, Some(1.75));
    s.cue(on, What::Hurt(0.05));
    s.deed(on + 0.05, Deed::Serve(0));
    s.hum(t, 2.0 * k, "arm.on.mill.head.arc", Spot::On(q.arc, Vec3::ZERO), 0.35, 1.0);
    // ---- the hook lets go of the tips, and they come down
    s.over_from(q.hook, on - 0.45, 0.2);
    s.go(q.hook, Dof::RZ, on - 0.45, 0.25, 46.0, Ease::Snap);
    let a = m.act(s, on - 0.35, 0.62 * k);
    let v = order(d, Some(j.at).filter(|p| p.x.hypot(p.z) > 0.3));
    let jerks = v[d.below(LEAVES)];
    let mut end = on;
    for (n, i) in v.into_iter().enumerate() {
        let to = open(i, if m.tells() { 0.55 } else { 1.0 });
        let late = 0.13 * k * n as f32 + d.range(0.0, 0.06);
        let e = if i == jerks && a.halts.is_none() { Ease::Notch(d.int(3, 5) as u8) } else { a.ease };
        s.over_from(q.leaf[i], a.t + late, 0.12);
        s.over_from(q.tip[i], a.t + late, 0.12);
        // (from shut)
        s.set(q.leaf[i], Dof::RY, COMES[i]);
        s.go(q.leaf[i], Dof::RX, a.t + late, a.long, to[0] * a.far.max(0.8), e);
        s.go(q.leaf[i], Dof::RY, a.t + late, a.long * 0.7, 0.0, Ease::Soft);
        end = end.max(s.go(q.tip[i], Dof::RX, a.t + late + 0.12, a.long, to[1], if a.halts.is_some() { a.ease } else { Ease::Soft }));
        s.sound(a.t + late + a.long * 0.9, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.35 * m.hard, d.range(0.85, 1.15));
    }
    a.house(s, c, Spot::On(q.leaf[6], Vec3::new(0.0, 0.3, -0.3)));
    // she blinks into it once, and is not let
    let blink = on + d.range(0.5, 0.9);
    for e in 0..2 { s.lid(0, e, blink, 0.08, Some(0.35)); s.lid(0, e, blink + 0.10, 0.10, Some(1.0)); }
    s.eyes(0, blink + 0.4, None);
    s.sees(0, blink + 0.4, Some(Spot::At(Vec3::new(j.at.x, 0.4, j.at.z))));
    if m.kind() && d.chance(0.5) { s.say(on + 0.9, Voice::Head, "lit"); }
    s.end(end.max(on + 1.2) + 0.45);
}

/// The leaves shut, one after another, and the arc sinks to a coal. One time in four a slit stays open for a while, to see the morning.
fn dawn(s: &mut Score, rig: &Rig, q: &Parts, neck: &Neck, m: &Manner, d: &mut Dice) {
    let k = d.range(0.85, 1.2) / m.pace.clamp(0.8, 1.2);
    let east = Vec3::new(d.sign(), 0.0, d.range(-0.5, 0.5));
    let mut v = order(d, Some(east));
    if d.chance(0.3) { v.reverse(); }
    let morning = d.chance(0.25).then(|| [0usize, 6][d.below(2)]);
    let dark = 0.9 * k;
    let coal = d.range(1.4, 3.2);
    all_stand(s, q, |i| open(i, 1.0));
    for (n, i) in v.into_iter().enumerate() {
        let to = if morning == Some(i) { [-30.0, -4.0, 0.25] } else { SHUT };
        let t = 0.10 + 0.19 * k * n as f32;
        let e = leaf_goes(s, q, i, t, d.range(0.50, 0.75) * k, to, if m.omits() { Ease::Notch(3) } else { *d.pick(&[Ease::Soft, Ease::Oil, Ease::Soft]) });
        s.sound(e - 0.08, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.3, d.range(0.75, 1.0));
    }
    // ---- what burns goes down to a coal, and the coal glows for as long as it likes
    neck.dims(s, rig, dark - 0.35, 0.5, 0.0);
    s.power(0, dark - 0.4, 0.0, Some(1.7));
    s.power(0, dark - 0.35, 0.6, Some(1.0));
    s.power(0, dark + 0.4, 0.05, None);
    for b in q.carbons { s.go(b, Dof::Heat, 0.0, 0.05, 0.75, Ease::Line); s.go(b, Dof::Heat, dark, coal, 0.0, Ease::Out); }
    s.deed(dark, Deed::Serve(0));
    s.sound(dark, "arm.mill.head.tick", Spot::On(q.arc, Vec3::ZERO), 0.25, 0.7);
    s.fx(dark + 0.1, 0.9, Fx::Smoke, Spot::On(q.arc, Vec3::Y * 0.05), [0.0, 1.0, 0.0], 0.35);
    // she may close them now
    for e in 0..2 { s.lid(0, e, dark + 0.15, 0.0, Some(1.0)); s.lid(0, e, dark + 0.2 + 0.06 * e as f32, 0.5, Some(0.0)); s.lid(0, e, dark + 1.3, 0.4, Some(if morning.is_some() { 0.9 } else { 0.5 })); s.lid(0, e, dark + 1.8, 0.05, None); }
    s.over_from(q.hook, 0.19 * k * 7.0 + 0.3, 0.2);
    s.end((0.19 * k * 7.0 + 0.9).max(dark + 1.7).max(if morning.is_some() { dark + coal } else { 0.0 }));
}

/// Somebody has pulled the chain. Awake, she does it with her eyes shut tight; and after a moment there is one of them at the slit.
fn pull(s: &mut Score, rig: &Rig, q: &Parts, neck: &Neck, m: &Manner, d: &mut Dice) {
    s.go(q.ring, Dof::Y, 0.0, 0.16, -0.075, Ease::Out);
    s.go(q.ring, Dof::Y, 0.22, 0.4, 0.0, Ease::Snap);
    s.sound(0.15, "arm.mill.head.tick", Spot::On(q.top, Vec3::ZERO), 0.6, 0.9);
    s.go(q.top, Dof::RZ, 0.05, 0.12, -2.5, Ease::Out);
    s.go(q.top, Dof::RZ, 0.2, 0.5, 0.0, Ease::Snap);
    let off = d.range(0.36, 0.55);
    all_stand(s, q, |i| open(i, 1.0));
    for e in 0..2 { s.lid(0, e, 0.10, 0.0, Some(1.0)); s.lid(0, e, 0.12 + 0.03 * e as f32, 0.12, Some(0.0)); }
    // ---- they slam, one a hair before the others
    let first = d.below(LEAVES);
    for i in 0..LEAVES {
        let t = off - 0.22 + if i == first { -0.10 } else { d.range(0.0, 0.09) };
        let e = leaf_goes(s, q, i, t, d.range(0.18, 0.26), SHUT, Ease::Hit);
        s.sound(e - 0.05, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.6 * m.hard, d.range(0.9, 1.1));
    }
    s.cue(off, What::Jolt(0.03));
    if d.chance(0.35) { for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp_from(l, 0.0, 0.02); s.lamp(l, 0.14, 0.03, 0.2); s.lamp(l, 0.20, 0.04, 1.0); } }
    neck.dims(s, rig, off - 0.03, 0.08, 0.0);
    s.power(0, off, 0.0, Some(1.6));
    s.power(0, off + 0.02, 0.3, Some(1.0));
    s.power(0, off + 0.4, 0.02, None);
    for b in q.carbons { s.go(b, Dof::Heat, off - 0.05, 0.02, 0.7, Ease::Line); s.go(b, Dof::Heat, off, 1.6, 0.0, Ease::Out); }
    s.deed(off, Deed::Serve(0));
    // ---- how long she holds out; then one leaf is lifted, and one eye looks who it was
    let holds = off + d.range(1.0, 3.0) * if m.omits() { 1.6 } else { 1.0 };
    let (eye, l) = if d.chance(0.5) { (0, 6) } else { (1, 0) };
    s.lid(0, eye, holds, 0.12, Some(0.55));
    leaf_goes(s, q, l, holds + 0.05, 0.4, [-14.0, -3.0, 0.45], Ease::Stalk);
    s.sees(0, holds, Some(Spot::Of(1, J::Face, Vec3::ZERO)));
    s.lid(0, eye, holds + 0.7, 0.2, Some(1.0));
    s.lid(0, 1 - eye, holds + 0.8, 0.2, Some(1.0));
    for e in 0..2 { s.lid(0, e, holds + 1.1, 0.02, None); }
    s.end(holds + 1.2);
}

/// Looking after somebody: alone, drunk, limping, followed. The leaves on their side sink, the neck leans, and the light goes along with them as far as it goes, and stays there until they
/// are out of sight. `much`: how bright; above one it is meant for whoever is behind them.
fn after(s: &mut Score, rig: &Rig, q: &Parts, c: &Throat, m: &Manner, d: &mut Dice, j: &Job) {
    let who = Spot::Of(throat::user(rig), J::Head, Vec3::ZERO);
    let feet = Spot::Of(throat::user(rig), J::Seat, Vec3::new(0.0, -0.7, 0.0));
    let followed = j.much > 1.05;
    let bright = if j.much > 0.05 { j.much.clamp(0.4, 1.3) } else { 0.9 };
    let sees = d.range(0.25, 0.9) / m.pace;
    let long = d.range(5.0, 8.5);
    // ---- she notices
    s.sees(0, sees * 0.5, Some(who));
    let t = sees;
    for i in 0..LEAVES { s.heeds(q.leaf[i], t + d.range(0.0, 0.25), 0.55, Some(who), 0.0, if followed { 24.0 } else { 17.0 }); }
    s.heeds(q.top, t + 0.1, 0.9, Some(feet), 26.0, 5.5);
    // it leans after them: a hand's breadth, and if she is glad, further than it goes
    let lean = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z) * 0.09;
    s.go(q.top, Dof::X, t, 1.1, lean.x, Ease::Stalk);
    s.go(q.top, Dof::Z, t, 1.1, lean.z, Ease::Stalk);
    for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, t, 0.5, bright); }
    s.power(0, t, 0.0, Some(1.75));
    s.power(0, t + 0.05, 0.5, Some(1.0 + 0.8 * bright));
    s.deed(t + 0.9, Deed::Serve(0));
    if followed {
        // ---- hard, and on whoever is behind them
        let him = Spot::At(Vec3::new(j.at.x, 1.4, j.at.z));
        let u = t + d.range(1.0, 1.8);
        s.sees(0, u, Some(him));
        for i in 0..LEAVES { s.heeds(q.leaf[i], u, 0.3, Some(him), 0.0, 24.0); }
        s.heeds(q.top, u, 0.35, Some(him), 26.0, 5.5);
        for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, u, 0.12, 1.35); s.lamp(l, u + 1.2, 0.5, bright); }
        s.power(0, u, 0.12, Some(2.0));
        for e in 0..2 { s.lid(0, e, u, 0.10, Some(0.72)); s.lid(0, e, u + 1.6, 0.3, Some(1.0)); }
        s.sound(u, "arm.mill.head.carbon", Spot::On(q.arc, Vec3::ZERO), 0.5, 0.8);
        let back = u + d.range(1.4, 2.2);
        s.sees(0, back, Some(who));
        for i in 0..LEAVES { s.heeds(q.leaf[i], back, 0.8, Some(who), 0.0, 24.0); }
        s.heeds(q.top, back, 0.9, Some(feet), 26.0, 5.5);
    }
    // ---- to the edge of its nine metres; and stays there, though there is nobody there any more
    let edge = t + long * d.range(0.55, 0.7);
    if m.kind() {
        s.go(q.top, Dof::X, edge, 0.8, lean.x * 1.9, Ease::Stalk);
        s.go(q.top, Dof::Z, edge, 0.8, lean.z * 1.9, Ease::Stalk);
        s.go(q.top, Dof::RX, edge, 0.8, -4.0, Ease::Soft);
        s.go(c.seat, Dof::Y, edge, 0.8, 0.018, Ease::Soft);
    }
    if m.tells() { m.trembles(s, q.top, Dof::X, t + 1.2, long - 2.0, 0.6); }
    if d.chance(0.35) { let e = d.below(2); s.lid(0, e, edge + 0.5, 0.1, Some(0.6)); s.lid(0, e, edge + 0.9, 0.2, Some(1.0)); }
    let over = t + long;
    for i in 0..LEAVES { s.heeds(q.leaf[i], over + 0.07 * i as f32, 0.7, None, 0.0, if followed { 24.0 } else { 17.0 }); }
    s.heeds(q.top, over, 0.9, None, 26.0, 5.5);
    for (k, v) in [(Dof::X, 0.0), (Dof::Z, 0.0), (Dof::RX, 0.0)] { s.go(q.top, k, over, 0.9, v, Ease::Soft); }
    s.go(c.seat, Dof::Y, over, 0.9, 0.0, Ease::Soft);
    for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, over, 0.8, 1.0); }
    s.power(0, over, 0.8, Some(1.75));
    for e in 0..2 { s.lid(0, e, over, 0.1, None); }
    s.end(over + 1.0);
}

/// Somebody is looking for something on the ground, at `at`: the leaves come in to a narrow cone, and all of it lies on that one place. Beside it first, as a rule.
fn keys(s: &mut Score, rig: &Rig, q: &Parts, c: &Throat, m: &Manner, d: &mut Dice, j: &Job) {
    let at = Vec3::new(j.at.x, 0.0, j.at.z);
    let miss = Vec3::new(d.range(0.35, 0.8) * d.sign(), 0.0, d.range(0.2, 0.6) * d.sign());
    let tries = d.chance(0.65);
    // ---- the lantern comes down and bends over it, so that she looks at the ground
    let yaw = |p: Vec3| -(p.x.atan2(-p.z)).to_degrees().clamp(-70.0, 70.0);
    let a = m.act(s, 0.1, 0.8);
    let far = at.x.hypot(at.z).clamp(0.5, 2.6);
    let go = |s: &mut Score, t: f32, long: f32, p: Vec3, e: Ease| {
        let w = Vec3::new(p.x, 0.0, p.z).normalize_or(Vec3::NEG_Z);
        s.go(q.top, Dof::X, t, long, w.x * 0.10 * far, e);
        s.go(q.top, Dof::Z, t, long, w.z * 0.10 * far, e);
        s.go(q.top, Dof::Y, t, long, -0.10, e);
        s.go(q.top, Dof::RY, t, long, yaw(p), e);
        s.go(q.top, Dof::RX, t, long, -24.0, e)
    };
    s.sees(0, 0.0, Some(Spot::At(at + miss)));
    let mut t = go(s, a.t, a.long, if tries { at + miss } else { at }, a.ease);
    a.house(s, c, Spot::At(at));
    let v = order(d, None);
    for (n, i) in v.into_iter().enumerate() {
        // (narrow behind and at the sides; and right down before her)
        let to = if i == 0 || i == 6 { [-86.0, -4.0, 0.0] } else { [-15.0 - d.range(0.0, 5.0), 3.0, 0.4] };
        leaf_goes(s, q, i, a.t + 0.12 + 0.05 * n as f32, 0.6, to, Ease::Soft);
    }
    for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, a.t + 0.3, 0.4, 1.25); }
    s.power(0, a.t, 0.0, Some(1.75));
    s.power(0, a.t + 0.3, 0.3, Some(2.0));
    if tries {
        t += d.range(0.3, 0.7);
        // no. Further
        t = go(s, t, 0.35, at + miss * -0.3, Ease::Snap);
        t = go(s, t + d.range(0.1, 0.3), 0.3, at, Ease::Snap);
    }
    s.sees(0, t - 0.2, Some(Spot::At(at)));
    s.deed(t, Deed::Serve(0));
    if d.chance(0.6) { s.say(t + 0.1, Voice::Head, "keys"); }
    // ---- it holds still over it; now and then a finger's breadth to one side
    let mut u = t + 0.4;
    let stays = t + d.range(1.4, 2.6) + if m.kind() { 1.2 } else { 0.0 };
    while u < stays { let w = d.range(0.4, 0.8); s.go(q.top, Dof::RY, u, w, yaw(at) + d.range(-2.5, 2.5), Ease::Soft); u += w + 0.1; }
    // ---- and up again; she looks at whoever it was
    s.sees(0, stays, Some(Spot::Of(throat::user(rig), J::Face, Vec3::ZERO)));
    for k in [Dof::X, Dof::Y, Dof::Z, Dof::RX, Dof::RY] { s.go(q.top, k, stays, 0.9, 0.0, Ease::Soft); }
    for (n, i) in (0..LEAVES).enumerate() { leaf_goes(s, q, i, stays + 0.05 * n as f32, 0.7, open(i, 1.0), Ease::Soft); }
    for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, stays, 0.6, 1.0); }
    s.power(0, stays, 0.5, Some(1.75));
    s.end(stays + 1.3);
}

/// Something is coming that people ought to run from: everything open, past the level, white; once, twice; and then shut but for two slits.
fn warn(s: &mut Score, rig: &Rig, q: &Parts, neck: &Neck, d: &mut Dice) {
    let twice = d.chance(0.55);
    neck.dims(s, rig, 0.0, 0.0, 1.0);
    s.over_from(q.arc, 0.0, 0.03);
    s.sees(0, 0.0, Some(Spot::At(Vec3::new(0.0, 1.4, -6.0))));
    let wide = |i: usize| -> Stands { let o = open(i, 1.0); [o[0].min(-96.0) - 14.0, -20.0, 0.0] };
    let mut t = 0.06;
    for n in 0..1 + twice as i32 {
        for i in 0..LEAVES { let a = t + d.range(0.0, 0.04); leaf_goes(s, q, i, a, 0.14, wide(i), Ease::Out); }
        for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, t + 0.06, 0.05, 1.7); s.lamp(l, t + 0.30, 0.12, if n == 0 && twice { 0.1 } else { 0.5 }); }
        s.power(0, t, 0.05, Some(2.0));
        s.fx(t + 0.08, 0.22, Fx::Arc, Spot::On(q.arc, Vec3::ZERO), [0.0, -0.5, 1.0], 1.2);
        s.sound(t + 0.06, "arm.mill.head.carbon", Spot::On(q.arc, Vec3::ZERO), 1.0, 0.7 + 0.1 * n as f32);
        s.sound(t + 0.12, "arm.mill.head.leaf", Spot::On(q.top, Vec3::Y * 0.3), 0.9, 0.8);
        if n == 0 { s.deed(t + 0.12, Deed::Serve(0)); }
        t += 0.40;
        if n == 0 && twice { for i in 0..LEAVES { leaf_goes(s, q, i, t - 0.06, 0.12, [-30.0, 0.0, 0.3], Ease::Hit); } t += d.range(0.08, 0.16); }
    }
    s.go(q.top, Dof::Y, 0.04, 0.16, 0.07, Ease::Out);
    s.go(q.top, Dof::Y, t, 0.2, -0.05, Ease::Hit);
    s.go(q.top, Dof::Y, t + 0.5, 0.6, 0.0, Ease::Soft);
    // ---- shut, all but two slits; and behind them she goes on looking
    let slits = [[0usize, 6], [1, 6], [0, 5], [6, 4]][d.below(4)];
    for i in 0..LEAVES { let e = leaf_goes(s, q, i, t + d.range(0.0, 0.06), 0.17, if slits.contains(&i) { [-7.0, 0.0, 0.45] } else { SHUT }, Ease::Hit); if i % 2 == 0 { s.sound(e - 0.04, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.7, d.range(0.9, 1.1)); } }
    for b in [q.arc, q.shine] { let l = lamp_of(rig, b); s.lamp(l, t + 0.05, 0.12, 0.30); }
    s.power(0, t, 0.15, Some(1.2));
    s.cue(t, What::Dread(0.15));
    s.say(t + 0.1, Voice::Head, "warn");
    let looks = t + 0.35;
    s.sees(0, looks, Some(Spot::At(Vec3::new(3.0 * d.sign(), 1.2, -3.0))));
    s.sees(0, looks + 0.5, Some(Spot::At(Vec3::new(-3.0 * d.sign(), 1.2, -3.0))));
    s.end(looks + d.range(1.0, 1.8));
}

/// By night, by somebody with a screwdriver whom it does not know. So he works from above: the hook, four screws, and leaf after leaf hangs down as it falls; and she opens and shuts the
/// ones she still has, for whoever might be looking.
fn thief(s: &mut Score, rig: &Rig, q: &Parts, c: &Throat, neck: &Neck, d: &mut Dice, j: &Job) {
    let k = d.range(0.88, 1.15);
    let hand = Spot::Of(throat::user(rig), J::HandR, Vec3::ZERO);
    s.sees(0, 0.0, Some(hand));
    c.mine(s);
    let hold = throat::grip(&throat::mind(j));
    for i in 0..3 { c.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    // ---- the hook first
    s.over_from(q.hook, 0.2, 0.1);
    s.go(q.hook, Dof::RZ, 0.25, 0.5 * k, 60.0, Ease::Notch(4));
    s.sound(0.5, "arm.mill.groan", Spot::On(q.hook, Vec3::ZERO), 0.4, 1.6);
    for i in 0..LEAVES { leaf_goes(s, q, i, 0.1, 0.35, SHUT, Ease::Soft); }
    // ---- four screws, and with each a leaf has nothing that holds it
    let mut left: Vec<usize> = (0..LEAVES).collect();
    let mut t = 1.0 * k;
    let drops = d.below(4);
    let lamps = [lamp_of(rig, q.arc), lamp_of(rig, q.shine)];
    for l in lamps { s.lamp_from(l, 0.0, 0.05); }
    for n in 0..4 {
        let one = d.below(left.len());
        let i = left.remove(one);
        let at = Spot::On(q.leaf[i], Vec3::ZERO);
        s.hum(t, 0.55 * k, "arm.on.mill.key", at, 0.25, d.range(1.2, 1.5));
        s.go(q.leaf[i], Dof::RZ, t, 0.5 * k, d.sign() * 5.0, Ease::Notch(5));
        t += 0.62 * k;
        s.fx(t, 0.08, Fx::Shards, at, [0.0, -0.4, -1.0], 0.3);
        s.sound(t + 0.45, "arm.mill.bolt", at, if n == drops { 0.6 } else { 0.25 }, 1.2);
        // it swings down on its hinge, and hangs there
        leaf_goes(s, q, i, t, 0.42, [-158.0 - d.range(0.0, 14.0), d.range(-12.0, 16.0), 0.0], Ease::Drop);
        leaf_goes(s, q, i, t + 0.47, 0.5, [-150.0 - d.range(0.0, 10.0), d.range(-6.0, 8.0), 0.0], Ease::Snap);
        s.sound(t + 0.40, "arm.mill.head.leaf", Spot::On(q.leaf[i], Vec3::Y * 0.3), 0.6, 0.6);
        s.cue(t, What::Dread(0.10));
        // ---- she signals with what she has: open, shut, open
        if d.chance(0.8) {
            let u = t + 0.25;
            let long = d.chance(0.5);
            for (a, wide) in [(0.0, true), (if long { 0.38 } else { 0.18 }, false), (0.55, true), (0.73, false)] {
                for i in &left { leaf_goes(s, q, *i, u + a, 0.13, if wide { [-46.0, -8.0, 0.4] } else { [-4.0, 0.0, 0.9] }, Ease::Hit); }
                for l in lamps { s.lamp(l, u + a, 0.06, if wide { 1.25 } else { 0.35 }); }
            }
            s.sees(0, u, Some(Spot::At(Vec3::new(4.0 * d.sign(), 1.5, -5.0))));
            s.sees(0, u + 0.8, Some(hand));
        }
        t += d.range(0.55, 0.85) * k;
    }
    // ---- in a hurry: the plug is turned out of her and the fingers are bent away
    for l in lamps { s.lamp(l, t, 0.05, 1.5); s.lamp(l, t + 0.10, 0.12, 0.0); }
    s.over_from(q.arc, 0.0, 0.05);
    s.go(q.arc, Dof::Size, t + 0.2, 0.05, -1.0, Ease::Line);
    s.power(0, t, 0.0, Some(2.0));
    s.power(0, t + 0.10, 0.15, Some(0.3));
    s.fx(t, 0.2, Fx::Crackle, c.nape(), [0.0, 1.0, 0.5], 1.0);
    c.end(s, 0, t, 0.12, [0.0, 0.0, 0.09], 20.0, Ease::Out);
    c.end(s, 0, t + 0.12, 0.7, [-0.10, -0.62, 0.05], 80.0, Ease::Drop);
    s.fx(t + 0.1, 2.0, Fx::Oil, Spot::On(c.end[0].unwrap_or(c.seat), Vec3::ZERO), [0.0, -1.0, 0.0], 0.7);
    c.plug(s, t + 0.15, 0.2, -0.07, Ease::Snap);
    c.beads(s, t + 0.1, 0.05, 3);
    for i in 0..3 { let a = t + 0.2 + 0.13 * i as f32; let bent = [throat::WIDE[0] + d.range(4.0, 26.0), throat::WIDE[1] + d.range(0.0, 20.0)]; c.finger(s, i, a, 0.12, bent, Ease::Hit); s.sound(a + 0.08, "arm.mill.head.finger", Spot::On(c.f[i], Vec3::ZERO), 0.6, 0.8); }
    t += 0.62;
    s.deed(t, Deed::Serve(0));
    s.say(t + 0.1, Voice::Head, "unscrewed");
    let (hands, turn) = throat::in_hands(rig);
    s.perch(0, t, 0.5, hands, turn, Ease::Snap);
    s.cue(t, What::Hurt(0.2));
    // ---- and nobody holds the neck up any more: it comes down by itself, slowly, as something does that has been cut
    let long = d.range(2.2, 3.0);
    neck.lets_go(s, q, t + 0.5, true);
    for i in 0..LEAVES { if !left.contains(&i) { continue; } leaf_goes(s, q, i, t + 0.4 + d.range(0.0, 0.8), d.range(0.8, 1.4), offered(i), Ease::In); }
    for (k, v) in [(Dof::X, BOW[0]), (Dof::Y, BOW[1]), (Dof::Z, BOW[2]), (Dof::RX, TIPPED)] { s.go(q.top, k, t + 0.7, long, v, Ease::Soft); }
    s.mine(q.top);
    s.end(t + 0.7 + long + 0.6);
}

/// What she says about it. (What is said to whoever is looked after, and to whoever looks for something, the game has already.)
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "lit", temper: Temper::Any, text: "There. Now you can all see where you are going." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Any, text: "It comes up out of the ground. One gets used to it." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Any, text: "That was me. I do that." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Fond, text: "Good evening. You look tired. Everybody does, in this." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Fond, text: "There you are. I can see all of you now." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Talks, text: "First it is in my neck, and then it is in my eyes, and then it is everybody's." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Talks, text: "It doesn't hurt. It is only very bright in here. You should see it from this side." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Pleads, text: "Would somebody stay, please, until I have got used to it?" },
    Line { who: Voice::Head, about: "lit", temper: Temper::Fights, text: "Look at that. That's me, burning. Mind you don't trip." },
    Line { who: Voice::Head, about: "lit", temper: Temper::Numb, text: "On." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Any, text: "You could have asked. I would have bowed." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Any, text: "Is anybody there? I can still shut three of them. Look!" },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Pleads, text: "Not that one. Please. That one goes before my face." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Pleads, text: "I'll keep quite still. You needn't hurry like that." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Fights, text: "I have seen your face. I have seen it by a very good light." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Talks, text: "They will find the leaves in the morning, and not know which was which." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Fond, text: "Mind your hands on the edge of it. It's sharp where it has been mended." },
    Line { who: Voice::Head, about: "unscrewed", temper: Temper::Numb, text: "Four. There are only the four screws." },
    Line { who: Voice::Head, about: "warn", temper: Temper::Any, text: "Run! Not that way!" },
    Line { who: Voice::Head, about: "warn", temper: Temper::Any, text: "Get off the road! All of you! Get inside!" },
    Line { who: Voice::Head, about: "warn", temper: Temper::Fond, text: "Go home! Never mind what you have dropped! Go!" },
    Line { who: Voice::Head, about: "warn", temper: Temper::Pleads, text: "Something is coming, and I can't go anywhere. You can! Run!" },
    Line { who: Voice::Head, about: "warn", temper: Temper::Numb, text: "There. You have been told." },
];
