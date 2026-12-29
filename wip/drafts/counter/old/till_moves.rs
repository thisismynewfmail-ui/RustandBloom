
// ------------------------------------------------------------------------------------------------ how the hand moves

/// How its fingers are, against how they were made: the first, the middle and the ring finger, each at the root, at the second joint, and spread; the thumb about x, y and z, and at its second joint.
type Shape = [f32; 13];
const RESTS: Shape = [0.0; 13];
const PINCHES: Shape = [15.2, -78.5, 0.0, 4.0, -40.0, 0.0, 12.0, -28.0, 5.0, -8.3, 12.5, 36.6, -12.9];
const READY: Shape = [24.0, -50.0, -3.0, 12.0, -30.0, 0.0, 18.0, -18.0, 6.0, 4.0, 4.0, 6.0, 0.0];
const FLAT: Shape = [12.0, 20.0, -4.0, 12.0, 20.0, 0.0, 12.0, 20.0, 4.0, 6.0, 0.0, -8.0, 10.0];
const POINTS: Shape = [14.0, 22.0, 0.0, -64.0, -80.0, 0.0, -66.0, -82.0, 0.0, -36.0, 18.0, 52.0, -42.0];
const FIST: Shape = [-66.0, -82.0, 0.0, -64.0, -80.0, 0.0, -66.0, -82.0, 0.0, -36.0, 18.0, 52.0, -42.0];
const OFFERS: Shape = [8.0, 4.0, 4.0, 5.0, 0.0, 0.0, 5.0, 2.0, -4.0, -2.0, 0.0, -4.0, 0.0];
const TRAP: Shape = [26.0, -46.0, -16.0, 28.0, -44.0, 0.0, 26.0, -46.0, 16.0, -4.0, -6.0, -22.0, -26.0];
const HOOKS: Shape = [2.0, -66.0, 0.0, 2.0, -66.0, 0.0, 2.0, -66.0, 0.0, -14.0, 8.0, 0.0, -20.0];
const LIMP: Shape = [-12.0, -20.0, -2.0, -18.0, -26.0, 1.0, -24.0, -32.0, 3.0, -8.0, 8.0, 12.0, -16.0];
const COVERS: Shape = [6.0, 12.0, 0.0, 26.0, 6.0, 0.0, 28.0, 8.0, 6.0, 4.0, 0.0, -10.0, 0.0];
/// Where hooked fingers have hold.
const CROOK: Vec3 = Vec3::new(0.0, -0.200, 0.100);

/// The parts and the ways they turn that a [`Shape`] is written for.
const JOINTS: [(usize, Dof); 13] = [(0, Dof::RX), (1, Dof::RX), (0, Dof::RZ), (2, Dof::RX), (3, Dof::RX), (2, Dof::RZ), (4, Dof::RX), (5, Dof::RX), (4, Dof::RZ), (6, Dof::RX), (6, Dof::RY), (6, Dof::RZ), (7, Dof::RX)];
fn fingers(rig: &Rig) -> [Id; 8] {
    [FINGERS[0].0, FINGERS[0].1, FINGERS[1].0, FINGERS[1].1, FINGERS[2].0, FINGERS[2].1, THUMB[0], THUMB[1]].map(|n| rig.bone(n))
}

/// What the arm has to be told so that the hand lies as it is wanted: where the grip goes, which way the arm points there, and how far it is rolled about that.
#[derive(Clone, Copy, Debug)]
struct Aim { tip: Vec3, way: Vec3, roll: f32 }
/// The hand's own directions when its fingers point along `f` and its back looks to `b`.
fn axes(f: Vec3, b: Vec3) -> Mat3 {
    let f = f.normalize_or(Vec3::NEG_Z);
    let b = (b - f * b.dot(f)).normalize_or(Vec3::Y);
    Mat3::from_cols(f.cross(b), -f, -b)
}
/// A place of the hand (`what`, in its own measure) comes to lie at `at`.
fn aim(at: Vec3, what: Vec3, f: Vec3, b: Vec3) -> Aim {
    let m = axes(f, b);
    let tool = m * Mat3::from_quat(crate::kit::turn([BACK, 0.0, ASIDE])).transpose();
    let way = tool * Vec3::NEG_Y;
    let wrist = at - m * what;
    // (by itself it stands as the arm does; what is wanting is rolled. A wrist goes round from flat to open by the thumb, and never the other way)
    let arm = Vec3::new(wrist.x - ROOT[0], 0.0, wrist.z - ROOT[2]).normalize_or(Vec3::NEG_Z);
    let own = (arm - way * arm.dot(way)).normalize_or(crate::kit::across(way).1);
    let want = tool * Vec3::NEG_Z;
    let roll = own.cross(want).dot(way).atan2(own.dot(want)).to_degrees();
    Aim { tip: wrist + way * GRIP, way, roll: if roll < -110.0 { roll + 360.0 } else { roll } }
}
/// How the hand is, all of it.
#[derive(Clone, Copy, Debug)]
struct Stand { aim: Aim, shape: Shape }
/// On the tips of its fingers, over the hollows they have made: it waits.
fn waits() -> Stand {
    Stand { aim: aim(Vec3::new(0.250, TOP + 0.004, -0.336), TIPS, Vec3::new(-0.10, -0.22, -0.97), Vec3::Y), shape: RESTS }
}
/// Flat, drawn back beside the gullet: somebody is looking at it.
fn ducks() -> Stand {
    Stand { aim: aim(Vec3::new(0.268, TOP + 0.003, -0.135), PALM, Vec3::new(0.04, 0.0, -1.0), Vec3::Y), shape: FLAT }
}
/// Open, on its back: it has given up asking.
fn open() -> Stand {
    Stand { aim: aim(Vec3::new(0.236, TOP + 0.003, -0.215), Vec3::new(0.0, -0.09, -0.030), Vec3::new(-0.20, 0.03, -1.0), Vec3::NEG_Y), shape: OFFERS }
}
/// As it falls when nobody moves it; and shut, when whoever moved it has only been switched off.
fn limp(off: bool) -> Stand {
    Stand { aim: aim(Vec3::new(0.255, TOP + 0.003, -0.190), Vec3::new(0.0, -0.09, -0.030), Vec3::new(0.10, 0.02, -1.0), Vec3::new(-0.22, -1.0, 0.0)), shape: if off { FIST } else { LIMP } }
}
/// Under its strap, for the night.
fn strapped() -> Stand {
    Stand { aim: aim(Vec3::new(0.262, TOP + 0.003, -0.180), PALM, Vec3::new(-0.04, -0.02, -1.0), Vec3::Y), shape: FLAT }
}
fn between(a: Stand, b: Stand, k: f32, hump: f32) -> Stand {
    if k <= 0.0 { return a; }
    let q = Quat::IDENTITY.slerp(Quat::from_rotation_arc(a.aim.way.normalize(), b.aim.way.normalize()), k);
    let mut shape = a.shape;
    for (s, t) in shape.iter_mut().zip(b.shape) { *s += (t - *s) * k; }
    Stand { aim: Aim { tip: a.aim.tip.lerp(b.aim.tip, k) + Vec3::Y * hump * 4.0 * k * (1.0 - k), way: q * a.aim.way, roll: a.aim.roll + (b.aim.roll - a.aim.roll) * k }, shape }
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Up between `a` and `b`, and down again between `c` and `d`.
fn hump(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    soft((x - a) / (b - a)) * soft((d - x) / (d - c))
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let m = &n.heads[0];
    let seed = crate::dice::mix(n.seed as u64 ^ 0x7111);
    let c = n.clock + (seed % 1000) as f32 * 0.31;
    let awake = m.awake();
    let shut = soft((n.state - 0.6) * 4.0);
    let (fear, quiet) = (soft((m.fear - 0.35) / 0.3) * awake as u8 as f32, soft((m.mute - 0.62) / 0.16) * awake as u8 as f32);
    let stare = since(n.clocks.stare, 0.30, 1.6) * (1.0 - shut);
    // ---- where the hand is: it waits; it ducks when it is looked at; it lies open once it has given up; it is strapped down at night; and with nobody to move it, it lies as it fell
    let mut h = waits();
    let mut coin = 0.0;
    let mut drum = 1.0 - stare;
    // somebody passes: it squares the dish
    let near = n.clocks.near;
    let square = if near >= 0.0 { hump(near, 0.25, 0.85, 1.75, 2.5) } else { 0.0 } * (1.0 - quiet) * (1.0 - shut) * (1.0 - stare);
    if square > 0.0 {
        let to = Vec3::from(DISH) + Vec3::new(0.060 - 0.012 * soft((near - 0.95) / 0.25) + 0.010 * soft((near - 1.35) / 0.2), 0.012, 0.004);
        h = between(h, Stand { aim: aim(to, PINCH, Vec3::new(-0.75, -0.45, -0.55), Vec3::new(0.1, 0.8, -0.5)), shape: PINCHES }, square, 0.05);
        drum = 0.0;
        let d = rig.bone("dish");
        p.slide(d, Vec3::new(-0.012 * soft((near - 0.95) / 0.25) + 0.010 * soft((near - 1.35) / 0.2), 0.0, 0.0));
        p.turn(d, Vec3::Y, 14.0 * soft((near - 1.05) / 0.3) * soft((6.0 - near) / 3.0));
    }
    // now and then it takes a coin between two fingers, and turns it over, and over
    let every = 23.0 + (seed >> 12) as f32 % 9.0;
    let x = c.rem_euclid(every);
    let plays = hump(x, 0.0, 0.8, 5.6, 6.4) * (1.0 - quiet) * (1.0 - stare) * (1.0 - square) * (1.0 - fear) * (1.0 - shut);
    if plays > 0.0 && awake {
        let turn = (0..5).map(|i| soft((x - 1.2 - i as f32 * 0.85) / 0.34)).sum::<f32>();
        let a = aim(Vec3::new(0.232, TOP + 0.085, -0.300), PINCH, Vec3::new(-0.45, -0.52, -0.72), Vec3::new(-0.1, 0.75, -0.65));
        h = between(h, Stand { aim: a, shape: PINCHES }, plays, 0.0);
        coin = (plays > 0.75) as u8 as f32;
        p.turn(rig.bone("coin"), Vec3::X, turn * 180.0);
        drum *= 1.0 - plays;
    }
    // afraid it holds on to the edge
    if fear > 0.0 { h = between(h, Stand { aim: aim(Vec3::new(0.300, TOP - 0.030, -0.440), CROOK, Vec3::new(-0.05, -0.12, -1.0), Vec3::Y), shape: HOOKS }, fear * (1.0 - shut), 0.05); drum *= 1.0 - fear; }
    if stare > 0.0 { h = between(h, ducks(), stare, 0.0); }
    if quiet > 0.0 { h = between(h, open(), quiet, 0.07); drum *= 1.0 - quiet; }
    if shut > 0.0 { h = between(h, strapped(), shut, 0.03); }
    if !awake { h = between(h, limp(m.there), 1.0, 0.0); drum = 0.0; coin = 0.0; }
    let r = waits().aim;
    let lap = rig.bone("lap");
    // (it lives: a hair to and fro)
    let stir_ = Vec3::new(stir(c * 0.6, seed), stir(c * 0.8, seed ^ 3) * 0.5, stir(c * 0.5, seed ^ 5)) * 0.0022 * awake as u8 as f32;
    p.slide(lap, h.aim.tip - r.tip);
    p.turn[lap as usize] = Quat::from_rotation_arc(r.way.normalize(), h.aim.way.normalize());
    let (at, way) = (Spot::On(lap, Vec3::ZERO), Way::With(lap, r.way));
    p.reach[rig.arm("hand")] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: h.aim.roll, open: 0.0, shake: stir_ });
    // ---- the fingers: they drum, one after another, three times or four, and wait, and drum
    let f = fingers(rig);
    let tempo = 1.0 + 0.4 * m.glad.max(0.0) - 0.45 * shut;
    let bar = (c * 0.42 * tempo).rem_euclid(1.0);
    let burst = if stir((c * 0.42 * tempo).floor() * 1.7 + 0.5, seed ^ 9) > -0.25 { hump(bar, 0.0, 0.04, 0.62, 0.70) } else { 0.0 };
    let tap = |i: f32| { let u = (bar * 6.4 + i * 0.17).rem_euclid(1.0); let u = if u < 0.30 { soft(u / 0.30) } else if u < 0.44 { 1.0 - (u - 0.30) / 0.14 } else { 0.0 }; u * burst * drum * 21.0 };
    let mut shape = h.shape;
    for (i, k) in [(0usize, 0.0), (3, 1.0), (6, 2.0)] { let v = tap(k); shape[i] += v; shape[i + 1] -= v * 0.35; }
    for ((b, d), v) in JOINTS.iter().zip(shape) { let axis = match d { Dof::RX => Vec3::X, Dof::RY => Vec3::Y, _ => Vec3::Z }; p.turn(f[*b], axis, v); }
    // ---- what is not there just now
    let gone = |on: f32| Vec3::splat(on.max(GONE));
    p.grow[rig.bone("coin") as usize] = gone(coin);
    for n in COINS { p.grow[rig.bone(n) as usize] = gone(0.0); }
    p.grow[rig.bone("strap") as usize] = gone(if shut > 0.02 { 1.0 } else { 0.0 });
    p.slide(rig.bone("strap"), Vec3::NEG_Y * 0.10 * (1.0 - shut));
    // ---- the figures creep up when there is something to be had; and tremble
    let creep = hump(n.state, 0.03, 0.16, 0.36, 0.5) * awake as u8 as f32;
    let step = |x: f32| x.floor() + soft((x.fract() - 0.55) / 0.45);
    for (i, d) in DRUMS.into_iter().enumerate() {
        let v = [0.0, 0.0, 0.5, 1.7, 5.5][i] * (1.0 + (c * [0.0, 0.0, 0.13, 0.21, 0.34][i]).sin());
        p.turn(rig.bone(d), Vec3::X, step(v) * 36.0 * creep + stir(c * 9.0, seed ^ (60 + i as u64)) * (0.6 + 4.0 * fear) * awake as u8 as f32);
    }
    // ---- the drawer chatters with fear; the thing in her chest beats; the back leans over her
    if fear > 0.0 { p.slide(rig.bone("drawer"), Vec3::NEG_Z * 0.0045 * fear * (0.5 + 0.5 * stir(c * 17.0, seed ^ 70)).powi(2) * soft(stir(c * 0.7, seed ^ 71) * 3.0 + 0.8)); }
    let beat = { let x = (c * throat::beats(m) / 60.0).rem_euclid(1.0); hump(x, 0.0, 0.10, 0.12, 0.34) + 0.55 * hump(x, 0.30, 0.38, 0.40, 0.62) };
    let heart = rig.bone("heart");
    p.grow[heart as usize] = Vec3::splat(1.0 + 0.10 * beat);
    let b = rig.bone("back");
    p.turn(b, Vec3::X, stir(c * 0.21, seed ^ 81) * 1.2 - 2.6 * fear - 1.6 * shut);
    p.turn(b, Vec3::Z, stir(c * 0.17, seed ^ 83) * 0.9);
    for (l, lamp) in rig.lamps.iter().enumerate() {
        if lamp.bone == heart { p.lamp[l] = if m.there { 0.16 + 0.84 * beat * if awake { 1.0 } else { 0.35 } } else { 0.05 }; }
        if lamp.bone == b { p.lamp[l] = (0.55 + 0.45 * soft(n.clocks.night * 2.0)) * (1.0 - 0.88 * shut) * if awake { 1.0 } else { 0.55 } * if stir(c * 3.1, seed ^ 85) > 0.93 { 0.6 } else { 1.0 }; }
    }
}
